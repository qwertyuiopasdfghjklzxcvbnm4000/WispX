//! Real endpoint exercise with a timed tour of every pill state, without hooks/tray/install.
mod context_fixture;
use super::overlay::Overlay;
use crate::{
    app::{MessageKind, Pill},
    audio::{opus, wav},
    local,
    settings::{Mode, Settings},
    transcribe::{
        ChatGpt,
        auth::{self, AuthMode},
    },
};
use context_fixture::{ContextField, ContextWindow};
use iced::{
    Task,
    futures::channel::mpsc::{UnboundedSender, unbounded},
};
use std::{
    cell::RefCell,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Arc, OnceLock, atomic::AtomicBool, mpsc::SyncSender},
    thread,
    time::{Duration, Instant},
};
static STEPS: OnceLock<UnboundedSender<Message>> = OnceLock::new();
enum Step {
    Show(Pill),
    Preview,
    Snapshot(PathBuf),
    ContextOpen(ContextField, std::sync::mpsc::SyncSender<isize>),
    ContextClose,
}
enum Message {
    Step(Step, SyncSender<Result<(), String>>),
    Finished,
}
struct State {
    overlay: Overlay,
    context: Option<ContextWindow>,
}
impl State {
    fn update(&mut self, message: Message) -> Task<Message> {
        let Message::Step(step, reply) = message else {
            return iced::exit();
        };
        let result = match step {
            Step::Show(pill) => self.overlay.show(pill).map_err(|e| e.to_string()),
            Step::Preview => self.overlay.preview_recording().map_err(|e| e.to_string()),
            Step::Snapshot(path) => self.overlay.snapshot(&path).map_err(|e| e.to_string()),
            Step::ContextOpen(field, sender) => ContextWindow::open(field)
                .map(|(window, edit)| {
                    self.context = Some(window);
                    let _ = sender.send(edit);
                })
                .map_err(|e| e.to_string()),
            Step::ContextClose => {
                self.context = None;
                Ok(())
            }
        };
        let _ = reply.send(result);
        Task::none()
    }
    fn view(&self, _: iced::window::Id) -> iced::Element<'_, Message> {
        iced::widget::space().into()
    }
}
fn step(step: Step) -> Result<(), Box<dyn std::error::Error>> {
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    STEPS
        .get()
        .ok_or("the selftest isn't running")?
        .unbounded_send(Message::Step(step, tx))?;
    rx.recv()?.map_err(io::Error::other)?;
    Ok(())
}
fn finale(
    mark: &dyn Fn(&str) -> io::Result<()>,
    frames: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    thread::sleep(Duration::from_millis(1200));
    step(Step::Show(Pill::Done))?;
    mark("done")?;
    thread::sleep(Duration::from_millis(80));
    step(Step::Snapshot(frames.join("5-done.png")))?;
    thread::sleep(Duration::from_millis(1420));
    step(Step::Show(Pill::message(
        "Copied. You switched windows, so press Ctrl + V",
        MessageKind::Info,
        3.0,
    )))?;
    mark("message")?;
    thread::sleep(Duration::from_millis(2500));
    step(Step::Snapshot(frames.join("6-message.png")))?;
    step(Step::Show(Pill::message(
        "Sign in to the Codex app first",
        MessageKind::Warn,
        3.0,
    )))?;
    mark("warn")?;
    thread::sleep(Duration::from_millis(2500));
    step(Step::Snapshot(frames.join("7-warn.png")))?;
    step(Step::Show(Pill::message(
        "Transcription failed",
        MessageKind::Error,
        2.6,
    )))?;
    mark("error")?;
    thread::sleep(Duration::from_millis(1500));
    step(Step::Snapshot(frames.join("8-error.png")))?;
    mark("end")?;
    Ok(())
}
pub fn run(
    wav: PathBuf,
    out: PathBuf,
    settings: Settings,
) -> Result<(), Box<dyn std::error::Error>> {
    let upload_path = out.with_extension("webm");
    let overlay = Overlay::new(true)?;
    let (steps, receiver) = unbounded();
    let _ = STEPS.set(steps.clone());
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent)?;
    }
    let frames = out.parent().unwrap_or(Path::new(".")).join("pill");
    fs::create_dir_all(&frames)?;
    let log = Arc::new(std::sync::Mutex::new(fs::File::create(out)?));
    let worker_log = log.clone();
    let (finished, result) = std::sync::mpsc::sync_channel(1);
    thread::spawn(move || {
        let log = worker_log;
        let mark = |message: &str| -> io::Result<()> {
            let mut log = log.lock().expect("log writer does not panic");
            writeln!(log, "{} {message}", time::OffsetDateTime::now_utc())?;
            log.flush()
        };
        let run = || -> Result<(), Box<dyn std::error::Error>> {
            thread::sleep(Duration::from_millis(1500));
            mark("idle")?;
            step(Step::Snapshot(frames.join("1-idle.png")))?;
            thread::sleep(Duration::from_millis(1500));
            step(Step::Preview)?;
            mark("recording")?;
            thread::sleep(Duration::from_secs(2));
            step(Step::Snapshot(frames.join("2-recording.png")))?;
            step(Step::Show(Pill::Locked))?;
            mark("locked")?;
            thread::sleep(Duration::from_secs(2));
            step(Step::Snapshot(frames.join("3-locked.png")))?;
            step(Step::Show(Pill::Transcribing))?;
            mark("transcribing")?;
            let start = Instant::now();
            let pcm = wav::read(&wav).map_err(|error| error.to_string())?;
            let duration_ms = pcm.len() as u64 * 1000 / 16_000;
            if settings.mode == Mode::Local {
                let whisper = local::offline(&settings)?;
                let text = whisper.transcribe(&pcm, &settings.language, &AtomicBool::new(false))?;
                mark(&format!(
                    "TRANSCRIPT ({} ms, on this computer): {text}",
                    start.elapsed().as_millis()
                ))?;
                step(Step::Snapshot(frames.join("4-transcribing.png")))?;
                context_fixture::verify(&mark)?;
                finale(&mark, &frames)?;
                return if text.is_empty() {
                    Err("The local transcript is empty".into())
                } else {
                    Ok(())
                };
            }
            let bytes = opus::encode(&pcm)?;
            fs::write(&upload_path, &bytes)?;
            mark(&format!(
                "UPLOAD: {} bytes WebM vs {} bytes equivalent WAV; {duration_ms} ms; {}",
                bytes.len(),
                44 + pcm.len() * 2,
                upload_path.display()
            ))?;
            let client = ChatGpt::default();
            client.warmup();
            let transcription = client.transcribe(&bytes, duration_ms, &settings.language);
            match &transcription {
                Ok(text) => mark(&format!(
                    "TRANSCRIPT ({} ms): {text}",
                    start.elapsed().as_millis()
                ))?,
                Err(error) => mark(&format!("ERROR: {error}"))?,
            }
            step(Step::Snapshot(frames.join("4-transcribing.png")))?;
            let raw = transcription
                .as_ref()
                .map_err(|error| io::Error::other(error.to_string()))?;
            if !auth::login().is_some_and(|login| login.mode == AuthMode::ChatGpt) {
                return Err("Cleanup E2E needs a ChatGPT Codex login".into());
            }
            let context = "WispX is a Windows dictation app.\n[cursor]\nThis is a repeatable test.";
            let dictionary = ["WispX".to_owned()];
            let cleanup_start = Instant::now();
            let cleaned = client.cleanup(raw.clone(), true, context, &dictionary);
            mark(&format!(
                "CLEANUP ({} ms): raw={raw:?}; cleaned={cleaned:?}",
                cleanup_start.elapsed().as_millis()
            ))?;
            if !cleaned.contains("WispX") {
                return Err("Cleanup did not preserve the canonical WispX spelling".into());
            }
            // A deliberate historical recognition error proves the response wasn't a silent fallback.
            let cleanup_start = Instant::now();
            let corrected = client.cleanup(
                "Wispecs is a dictation app.".into(),
                true,
                context,
                &dictionary,
            );
            mark(&format!(
                "DICTIONARY ({} ms): raw=\"Wispecs is a dictation app.\"; cleaned={corrected:?}",
                cleanup_start.elapsed().as_millis()
            ))?;
            if !corrected.contains("WispX") {
                return Err("Cleanup dictionary correction failed or fell back".into());
            }
            context_fixture::verify(&mark)?;
            for surrounding in [
                "Basically, we're testing the[cursor]",
                "Basically, we're testing the [cursor]",
            ] {
                let cleaned = client.cleanup(
                    "System of the desires of the world.".into(),
                    true,
                    surrounding,
                    &[],
                );
                let joined = crate::transcribe::cleanup::join_context(cleaned, surrounding);
                let expected = if surrounding.contains("the [cursor]") {
                    "system of the desires of the world."
                } else {
                    " system of the desires of the world."
                };
                mark(&format!(
                    "CONTINUATION: surrounding={surrounding:?}; cleaned={joined:?}"
                ))?;
                if joined != expected {
                    return Err(
                        "Cleanup did not continue the existing sentence with correct spacing"
                            .into(),
                    );
                }
            }
            finale(&mark, &frames)?;
            transcription?;
            Ok(())
        };
        let outcome = run().map_err(|error| error.to_string());
        if let Err(error) = &outcome {
            let _ = mark(&format!("SELFTEST FAILED: {error}"));
        }
        let _ = finished.send(outcome);
        let _ = steps.unbounded_send(Message::Finished);
    });
    let boot = RefCell::new(Some((overlay, receiver)));
    iced::daemon(
        move || {
            let (overlay, receiver) = boot.take().expect("the selftest boots once");
            (
                State {
                    overlay,
                    context: None,
                },
                Task::stream(receiver),
            )
        },
        State::update,
        State::view,
    )
    .run()?;
    result.recv()?.map_err(io::Error::other)?;
    Ok(())
}
