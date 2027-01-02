use super::{download, packed};
use crate::audio::{recorder::RATE, wav};
use std::{
    ffi::{OsStr, OsString},
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex, TryLockError,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

#[cfg(windows)]
pub const PROGRAM: &str = "whisper-cli.exe";
#[cfg(not(windows))]
pub const PROGRAM: &str = "whisper-cli";

const POLL: Duration = Duration::from_millis(15);
const MAX_TEXT: u64 = 1024 * 1024;
const MAX_LOG: u64 = 16 * 1024;
const OPTIONS: [&str; 6] = [
    "--no-timestamps",
    "--no-prints",
    "--no-gpu",
    "--suppress-nst",
    "--threads",
    "--language",
];

static RUNNING: Mutex<()> = Mutex::new(());
static CLOSING: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum EngineError {
    #[error("Stopped")]
    Cancelled,
    #[error("The speech engine couldn't start. Open WispX → Preferences → Models")]
    Start(String),
    #[error("Transcribing took too long. Try a smaller model")]
    Timeout,
    #[error("The speech engine couldn't transcribe this. Try again or pick another model")]
    Failed(String),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Origin {
    Bundled,
    System,
}

#[derive(Clone, Debug)]
pub struct Engine {
    program: PathBuf,
    origin: Origin,
    processor_only: Arc<AtomicBool>,
}

pub struct Request<'a> {
    pub model: &'a Path,
    pub pcm: &'a [i16],
    pub language: &'a str,
}

struct Output {
    success: bool,
    text: Vec<u8>,
    log: String,
}

impl Engine {
    pub fn new(program: PathBuf, origin: Origin) -> Self {
        Self {
            program,
            origin,
            processor_only: Arc::default(),
        }
    }
    pub fn find(data: &Path) -> Option<Self> {
        let beside = std::env::current_exe()
            .and_then(fs::canonicalize)
            .ok()
            .and_then(|exe| Some(exe.parent()?.join("engine").join(PROGRAM)))
            .filter(|program| runnable(program));
        let unpacked = packed::unpack(&data.join("engine")).unwrap_or_else(|error| {
            eprintln!("Speech engine: {error}");
            None
        });
        unpacked
            .map(|folder| folder.join(PROGRAM))
            .into_iter()
            .chain(beside)
            .find(|program| compatible(program))
            .map(|program| Self::new(program, Origin::Bundled))
            .or_else(|| {
                on_path(std::env::var_os("PATH").as_deref())
                    .find(|program| compatible(program))
                    .map(|program| Self::new(program, Origin::System))
            })
    }
    pub fn origin(&self) -> Origin {
        self.origin
    }
    pub fn program(&self) -> &Path {
        &self.program
    }
    pub fn transcribe(
        &self,
        request: &Request,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<String, EngineError> {
        let cancelled = || CLOSING.load(Ordering::Acquire) || cancelled();
        let _turn = turn(&RUNNING, &cancelled)?;
        if !self.processor_only.load(Ordering::Acquire) {
            match self.attempt(request, false, &cancelled) {
                Err(EngineError::Cancelled) => return Err(EngineError::Cancelled),
                Err(error) => eprintln!("Speech engine: {error}. Trying the processor alone"),
                text => return text,
            }
        }
        let text = self.attempt(request, true, &cancelled)?;
        self.processor_only.store(true, Ordering::Release);
        Ok(text)
    }
    fn attempt(
        &self,
        request: &Request,
        processor: bool,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<String, EngineError> {
        let folder = request.model.parent().unwrap_or(Path::new("."));
        let model = request.model.file_name().unwrap_or_default();
        let mut command = command(&self.program);
        command
            .current_dir(folder)
            .arg("--model")
            .arg(Path::new(".").join(model))
            .args(["--no-timestamps", "--no-prints", "--suppress-nst"])
            .args(["--output-file", "unused"])
            .args(["--threads", &threads().to_string()])
            .args(["--language", language(request.language)]);
        if processor {
            command.arg("--no-gpu");
        }
        command.args(["--file", "-"]);
        let spoken = Duration::from_millis(request.pcm.len() as u64 * 1000 / u64::from(RATE));
        let limit = Duration::from_secs(60) + spoken * if processor { 12 } else { 4 };
        let output = run(
            command,
            wav::encode(request.pcm, RATE),
            Instant::now() + limit,
            cancelled,
        )?;
        if !output.success || output.log.contains("usage:") {
            return Err(EngineError::Failed(output.log));
        }
        Ok(clean(&String::from_utf8_lossy(&output.text)))
    }
}

pub fn close() {
    CLOSING.store(true, Ordering::Release);
    let until = Instant::now() + Duration::from_secs(2);
    while matches!(RUNNING.try_lock(), Err(TryLockError::WouldBlock)) && Instant::now() < until {
        thread::sleep(POLL);
    }
}

fn turn<'a>(
    slot: &'a Mutex<()>,
    cancelled: &dyn Fn() -> bool,
) -> Result<std::sync::MutexGuard<'a, ()>, EngineError> {
    loop {
        if cancelled() {
            return Err(EngineError::Cancelled);
        }
        match slot.try_lock() {
            Ok(turn) => return Ok(turn),
            Err(TryLockError::Poisoned(turn)) => return Ok(turn.into_inner()),
            Err(TryLockError::WouldBlock) => thread::sleep(POLL),
        }
    }
}

fn threads() -> usize {
    thread::available_parallelism().map_or(4, |count| (count.get() / 2).clamp(1, 8))
}

fn language(code: &str) -> &str {
    if (2..=3).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_lowercase()) {
        code
    } else {
        "auto"
    }
}

fn clean(text: &str) -> String {
    let mut spoken = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('[') {
        let Some((_, after)) = after.split_once(']') else {
            break;
        };
        spoken.push_str(before);
        rest = after;
    }
    spoken.push_str(rest);
    let spoken = spoken.split_whitespace().collect::<Vec<_>>().join(" ");
    let described = spoken.starts_with('(') && spoken.find(')') == Some(spoken.len() - 1);
    if described || !spoken.chars().any(char::is_alphanumeric) {
        String::new()
    } else {
        spoken
    }
}

fn command(program: &Path) -> Command {
    let mut command = Command::new(program);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(windows::Win32::System::Threading::CREATE_NO_WINDOW.0);
    }
    command
}

struct Running(Child);
impl Running {
    fn kill(&mut self) {
        #[cfg(unix)]
        if let Some(group) = i32::try_from(self.0.id())
            .ok()
            .and_then(rustix::process::Pid::from_raw)
        {
            let _ = rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
        }
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
impl Drop for Running {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            self.kill();
        }
    }
}

fn run(
    mut command: Command,
    input: Vec<u8>,
    deadline: Instant,
    cancelled: &dyn Fn() -> bool,
) -> Result<Output, EngineError> {
    let child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| EngineError::Start(error.to_string()))?;
    let mut child = Running(child);
    let mut stdin = child.0.stdin.take().expect("piped");
    thread::spawn(move || {
        let _ = stdin.write_all(&input);
    });
    let text = collect(child.0.stdout.take().expect("piped"), MAX_TEXT);
    let log = collect(child.0.stderr.take().expect("piped"), MAX_LOG);
    let status = loop {
        if cancelled() {
            return Err(EngineError::Cancelled);
        }
        match child.0.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() >= deadline => return Err(EngineError::Timeout),
            Ok(None) => thread::sleep(POLL),
            Err(error) => return Err(EngineError::Failed(error.to_string())),
        }
    };
    let rest = Duration::from_secs(5);
    let log = log.recv_timeout(rest).unwrap_or_default();
    Ok(Output {
        success: status.success(),
        text: text
            .recv_timeout(rest)
            .map_err(|_| EngineError::Failed("its output never ended".into()))?,
        log: format!("{status}: {}", String::from_utf8_lossy(&log).trim()),
    })
}

fn collect(pipe: impl Read + Send + 'static, limit: u64) -> mpsc::Receiver<Vec<u8>> {
    let (send, receive) = mpsc::sync_channel(1);
    thread::spawn(move || {
        let mut kept = Vec::new();
        let mut pipe = pipe;
        let _ = pipe.by_ref().take(limit).read_to_end(&mut kept);
        let _ = io::copy(&mut pipe, &mut io::sink());
        let _ = send.send(kept);
    });
    receive
}

fn runnable(program: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(program)
            .is_ok_and(|found| found.is_file() && found.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    {
        program.is_file()
    }
}

fn on_path(path: Option<&OsStr>) -> impl Iterator<Item = PathBuf> {
    let folders: Vec<OsString> = path
        .iter()
        .flat_map(std::env::split_paths)
        .filter(|folder| folder.is_absolute())
        .map(Into::into)
        .collect();
    folders
        .into_iter()
        .map(|folder| PathBuf::from(folder).join(PROGRAM))
        .filter(|program| runnable(program))
}

fn compatible(program: &Path) -> bool {
    let mut command = command(program);
    command.arg("--help");
    if let Some(folder) = program.parent() {
        command.current_dir(folder);
    }
    let deadline = Instant::now() + Duration::from_secs(20);
    run(command, Vec::new(), deadline, &|| {
        CLOSING.load(Ordering::Acquire)
    })
    .is_ok_and(|output| {
        let help = format!("{}{}", String::from_utf8_lossy(&output.text), output.log);
        output.success && OPTIONS.iter().all(|option| help.contains(option))
    })
}

pub fn inspect(head: &[u8]) -> Option<bool> {
    const MAGIC: u32 = 0x6767_6d6c;
    const ENGLISH_WORDS: i32 = 51_864;
    let magic = u32::from_le_bytes(*head.first_chunk()?);
    let words = i32::from_le_bytes(*head.get(4..)?.first_chunk()?);
    (magic == MAGIC && (ENGLISH_WORDS..=ENGLISH_WORDS + 64).contains(&words))
        .then_some(words == ENGLISH_WORDS)
}

pub fn try_model(
    engine: &Engine,
    model: &Path,
    control: &download::Control,
) -> Result<(), download::Failure> {
    let request = Request {
        model,
        pcm: &[0; RATE as usize * 2],
        language: "en",
    };
    match engine.transcribe(&request, &|| control.cancelled()) {
        Ok(_) => Ok(()),
        Err(EngineError::Cancelled) => Err(download::Failure::Cancelled),
        Err(EngineError::Start(reason)) => Err(download::Failure::Error(format!(
            "The speech engine couldn't start ({reason})"
        ))),
        Err(_) => Err(download::Failure::Error(
            "The speech engine couldn't read that file. Pick a whisper.cpp model in GGML format"
                .into(),
        )),
    }
}

#[cfg(all(test, unix))]
pub(crate) mod tests {
    use super::*;
    use crate::local::download::tests::Folder;
    use std::os::unix::fs::PermissionsExt;

    pub fn script(folder: &Path, body: &str) -> PathBuf {
        let program = folder.join(PROGRAM);
        fs::write(&program, format!("#!/bin/sh\n{body}\n")).expect("script");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("mode");
        program
    }
    fn request(model: &Path) -> Request<'_> {
        Request {
            model,
            pcm: &[100; 1600],
            language: "de",
        }
    }
    fn engine(folder: &Folder, body: &str) -> Engine {
        Engine::new(script(&folder.0, body), Origin::System)
    }

    #[test]
    fn audio_arrives_on_stdin_and_only_speech_comes_back() {
        let folder = Folder::new();
        let engine = engine(
            &folder,
            r#"echo "$PWD $*" > args; wc -c | tr -d ' ' > bytes; printf '\n Hello [BLANK_AUDIO]\n there. '; echo noise >&2"#,
        );
        let model = folder.0.join("my model.bin");
        let text = engine.transcribe(&request(&model), &|| false);
        assert_eq!(text.as_deref(), Ok("Hello there."));
        let bytes = fs::read_to_string(folder.0.join("bytes")).expect("bytes");
        assert_eq!(bytes.trim(), (44 + 3200).to_string());
        let args = fs::read_to_string(folder.0.join("args")).expect("args");
        assert!(
            args.starts_with(folder.0.to_str().expect("utf-8")),
            "{args}"
        );
        for part in ["--model ./my model.bin", "--language de", "--file -"] {
            assert!(args.contains(part), "{args}");
        }
        assert!(
            !args.contains("--no-gpu") && !args.contains("--prompt"),
            "{args}"
        );
    }

    #[test]
    fn a_crash_falls_back_to_the_processor_and_stays_there() {
        let folder = Folder::new();
        let engine = engine(
            &folder,
            r#"cat > /dev/null; echo "$*" >> calls; case "$*" in *--no-gpu*) echo ok;; *) kill -SEGV $$;; esac"#,
        );
        let model = folder.0.join("m.bin");
        for _ in 0..2 {
            let text = engine.transcribe(&request(&model), &|| false);
            assert_eq!(text.as_deref(), Ok("ok"));
        }
        let calls = fs::read_to_string(folder.0.join("calls")).expect("calls");
        let gpu: Vec<bool> = calls
            .lines()
            .map(|line| !line.contains("--no-gpu"))
            .collect();
        assert_eq!(gpu, [true, false, false]);
    }

    #[test]
    fn failures_are_reported_and_do_not_blame_the_graphics_card() {
        let folder = Folder::new();
        let engine = engine(&folder, "cat > /dev/null; echo broken >&2; exit 3");
        let model = folder.0.join("m.bin");
        let result = engine.transcribe(&request(&model), &|| false);
        assert!(matches!(result, Err(EngineError::Failed(log)) if log.contains("broken")));
        assert!(!engine.processor_only.load(Ordering::Acquire));

        script(&folder.0, "cat > /dev/null; echo 'usage: whisper-cli' >&2");
        let result = engine.transcribe(&request(&model), &|| false);
        assert!(matches!(result, Err(EngineError::Failed(_))), "{result:?}");

        fs::remove_file(folder.0.join(PROGRAM)).expect("remove");
        let result = engine.transcribe(&request(&model), &|| false);
        assert!(matches!(result, Err(EngineError::Start(_))));
    }

    #[test]
    fn cancelling_or_timing_out_kills_the_engine_and_its_children() {
        let folder = Folder::new();
        let body = "sh -c 'echo $$ > child; exec sleep 60' &\nwait";
        let engine = engine(&folder, body);
        let child = folder.0.join("child");
        let started = || fs::read_to_string(&child).is_ok_and(|pid| pid.ends_with('\n'));
        let model = folder.0.join("m.bin");
        let begun = Instant::now();
        assert_eq!(
            engine.transcribe(&request(&model), &started),
            Err(EngineError::Cancelled)
        );
        let gone = |pid: &str| {
            let stat = fs::read_to_string(format!("/proc/{pid}/stat"));
            stat.is_err() || stat.is_ok_and(|stat| stat.contains(") Z "))
        };
        let pid = fs::read_to_string(&child).expect("pid");
        while !gone(pid.trim()) {
            assert!(begun.elapsed() < Duration::from_secs(20), "left running");
            thread::sleep(POLL);
        }
        let mut slow = command(engine.program());
        slow.current_dir(&folder.0);
        let result = run(
            slow,
            Vec::new(),
            Instant::now() + Duration::from_millis(50),
            &|| false,
        );
        assert!(matches!(result, Err(EngineError::Timeout)));
        assert!(begun.elapsed() < Duration::from_secs(20));
    }

    #[test]
    fn endless_output_is_bounded() {
        let folder = Folder::new();
        let program = script(&folder.0, "head -c 3000000 /dev/zero | tr '\\0' a");
        let output = run(
            command(&program),
            Vec::new(),
            Instant::now() + Duration::from_secs(30),
            &|| false,
        )
        .expect("output");
        assert_eq!(output.text.len() as u64, MAX_TEXT);
    }

    #[test]
    fn only_absolute_path_folders_with_a_compatible_engine_count() {
        let (old, new) = (Folder::new(), Folder::new());
        script(&old.0, "echo '--no-timestamps --no-prints'");
        script(&new.0, &format!("echo '{}' >&2", OPTIONS.join(" ")));
        let path = std::env::join_paths([
            Path::new(""),
            Path::new("."),
            Path::new("relative"),
            &old.0,
            &new.0,
        ])
        .expect("path");
        let found: Vec<_> = on_path(Some(&path)).collect();
        assert_eq!(found, [old.0.join(PROGRAM), new.0.join(PROGRAM)]);
        assert!(!compatible(&found[0]) && compatible(&found[1]));
        assert_eq!(on_path(None).count(), 0);
    }

    #[test]
    fn waiting_for_another_transcription_can_be_cancelled() {
        let slot = Mutex::new(());
        let _busy = slot.lock().expect("slot");
        let begun = Instant::now();
        let cancelled = || begun.elapsed() > Duration::from_millis(40);
        assert!(matches!(
            turn(&slot, &cancelled),
            Err(EngineError::Cancelled)
        ));
    }
}

#[cfg(test)]
mod text_tests {
    use super::*;

    #[test]
    #[ignore = "runs the real engine on WISPX_TEST_MODEL and WISPX_TEST_SPEECH"]
    fn the_real_engine_transcribes() {
        let path = |name| PathBuf::from(std::env::var_os(name).expect(name));
        let data = std::env::temp_dir().join(format!("wispx-engine-{}", std::process::id()));
        let engine = Engine::find(&data).expect("an engine");
        println!("{:?} {}", engine.origin(), engine.program().display());
        let pcm = wav::read(&path("WISPX_TEST_SPEECH")).expect("speech");
        let model = path("WISPX_TEST_MODEL");
        let request = Request {
            model: &model,
            pcm: &pcm,
            language: "en",
        };
        for _ in 0..2 {
            let text = engine.transcribe(&request, &|| false).expect("text");
            println!("{text}");
            assert!(text.contains("running on my computer"), "{text}");
        }
        let _ = fs::remove_dir_all(data);
    }

    #[test]
    fn annotations_are_not_speech() {
        for (raw, expected) in [
            ("\n Hello there.", "Hello there."),
            (" [BLANK_AUDIO]", ""),
            (" (wind blowing)", ""),
            (" ♪ ♪", ""),
            (" One [MUSIC] two (really)", "One two (really)"),
            (" An [open bracket", "An [open bracket"),
            (" (a) and (b)", "(a) and (b)"),
            ("こんにちは。", "こんにちは。"),
        ] {
            assert_eq!(clean(raw), expected, "{raw:?}");
        }
    }

    #[test]
    fn languages_are_checked() {
        for (code, expected) in [
            ("de", "de"),
            ("", "auto"),
            ("--help", "auto"),
            ("EN", "auto"),
        ] {
            assert_eq!(language(code), expected);
        }
    }

    #[test]
    fn model_headers_are_recognized() {
        let head = |magic: u32, words: i32| [magic.to_le_bytes(), words.to_le_bytes()].concat();
        assert_eq!(inspect(&head(0x6767_6d6c, 51_865)), Some(false));
        assert_eq!(inspect(&head(0x6767_6d6c, 51_864)), Some(true));
        assert_eq!(inspect(&head(0x6767_6d6c, 32_000)), None);
        assert_eq!(inspect(b"GGUF\x03\0\0\0"), None);
        assert_eq!(inspect(b"lmgg"), None);
    }
}
