#![cfg(target_os = "linux")]

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};
use wispx::{
    hotkey::Hotkey,
    hotkey_machine::HotkeyEvent,
    platform::linux::hotkey::{HookMessage, x11::Hook},
};
use x11rb::{
    connection::Connection,
    protocol::{
        xinput::{self, ConnectionExt as _, DeviceType},
        xproto::{
            BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT, ConnectionExt as _, ImageFormat, InputFocus,
            MOTION_NOTIFY_EVENT,
        },
        xtest::ConnectionExt as _,
    },
    rust_connection::RustConnection,
};

const CONTROL: u32 = 0xffe3;
const SHIFT: u32 = 0xffe1;
const F8: u32 = 0xffc5;
const META: u32 = 0xffeb;
const ALT: u32 = 0xffe9;
const D: u32 = 0x64;
const K: u32 = 0x6b;
const SPACE: u32 = 0x20;
const TAB: u32 = 0xff09;
const ESCAPE: u32 = 0xff1b;
const LIMIT: Duration = Duration::from_secs(8);

fn wait_for(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + LIMIT;
    while !done() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        thread::sleep(Duration::from_millis(50));
    }
}
fn required(name: &str) -> PathBuf {
    let value = std::env::var_os(name).unwrap_or_else(|| panic!("set {name}"));
    fs::canonicalize(value).expect(name)
}

fn wispx_exe() -> PathBuf {
    std::env::var_os("WISPX_TEST_EXE")
        .map_or_else(|| env!("CARGO_BIN_EXE_WispX").into(), PathBuf::from)
}

struct Stage {
    root: PathBuf,
    children: Vec<Child>,
}
impl Drop for Stage {
    fn drop(&mut self) {
        if thread::panicking() {
            for log in ["app.log", "pulse.log"] {
                eprintln!("{log}:\n{}", self.read(log));
            }
        }
        for child in self.children.iter_mut().rev() {
            let _ = child.kill();
            let _ = child.wait();
        }
        let _ = fs::remove_dir_all(&self.root);
    }
}
impl Stage {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("wispx-local-{}", std::process::id()));
        for folder in [
            "home/.codex",
            "bin",
            "config/WispX",
            "data/WispX/models",
            "cache",
            "run",
        ] {
            fs::create_dir_all(root.join(folder)).expect("scratch folder");
        }
        fs::set_permissions(root.join("run"), fs::Permissions::from_mode(0o700)).expect("mode");
        Self {
            root,
            children: Vec::new(),
        }
    }
    fn command(&self, program: impl AsRef<std::ffi::OsStr>) -> Command {
        let mut command = Command::new(program);
        command.env_clear();
        for name in [
            "PATH",
            "DISPLAY",
            "XAUTHORITY",
            "LD_LIBRARY_PATH",
            "ALSA_PLUGIN_DIR",
            "FONTCONFIG_FILE",
        ] {
            if let Some(value) = std::env::var_os(name) {
                command.env(name, value);
            }
        }
        let path = std::env::var_os("PATH").unwrap_or_default();
        let folders = std::iter::once(self.root.join("bin")).chain(std::env::split_paths(&path));
        command
            .env("PATH", std::env::join_paths(folders).expect("PATH"))
            .env("HOME", self.root.join("home"))
            .env("XDG_CONFIG_HOME", self.root.join("config"))
            .env("XDG_DATA_HOME", self.root.join("data"))
            .env("XDG_CACHE_HOME", self.root.join("cache"))
            .env("XDG_RUNTIME_DIR", self.root.join("run"))
            .env("ALSA_CONFIG_PATH", self.root.join("asound.conf"))
            .env("PULSE_SERVER", self.pulse());
        command
    }
    fn pulse(&self) -> String {
        format!("unix:{}", self.root.join("run/pulse.sock").display())
    }
    fn spawn(&mut self, mut command: Command, log: &str) {
        let log = fs::File::create(self.root.join(log)).expect("log");
        let child = command
            .stdin(Stdio::null())
            .stdout(log.try_clone().expect("log"))
            .stderr(log)
            .spawn()
            .expect("start");
        self.children.push(child);
    }
    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.root.join(path)).unwrap_or_default()
    }
    fn program(&self, name: &str, body: &str) {
        let path = self.root.join("bin").join(name);
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).expect("program");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("mode");
    }
    fn sound(&mut self) {
        fs::write(
            self.root.join("asound.conf"),
            "pcm.!default { type pulse }\nctl.!default { type pulse }\n",
        )
        .expect("sound settings");
        let mut pulse = self.command("pulseaudio");
        pulse.env_remove("PULSE_SERVER").args([
            "-n",
            "--daemonize=no",
            "--use-pid-file=no",
            "--exit-idle-time=-1",
            "--resample-method=speex-float-10",
            "--load=module-null-sink sink_name=speech rate=48000",
        ]);
        pulse.arg(format!(
            "--load=module-native-protocol-unix auth-anonymous=1 socket={}",
            self.root.join("run/pulse.sock").display()
        ));
        self.spawn(pulse, "pulse.log");
        for args in [
            ["set-default-sink", "speech"],
            ["set-default-source", "speech.monitor"],
        ] {
            wait_for("the sound server", || {
                let mut pactl = self.command("pactl");
                pactl.args(args).stderr(Stdio::null());
                pactl.status().is_ok_and(|status| status.success())
            });
        }
    }
    fn start(&mut self) -> Keys {
        let mut app = self.command(wispx_exe());
        app.arg("--background");
        self.spawn(app, "app.log");
        wait_for("WispX", || {
            self.root.join("run/WispX/instance.sock").exists()
        });
        let keys = Keys::connect();
        thread::sleep(Duration::from_secs(2));
        keys
    }
}

struct Keys {
    conn: RustConnection,
    root: u32,
    size: (u16, u16),
    codes: Vec<(u32, u8)>,
    keyboard: u8,
    events: u8,
}
impl Keys {
    fn connect() -> Self {
        let (conn, screen) = x11rb::connect(None).expect("private X server");
        let setup = conn.setup();
        let (first, count) = (setup.min_keycode, setup.max_keycode - setup.min_keycode + 1);
        let root = &setup.roots[screen];
        let (size, root) = ((root.width_in_pixels, root.height_in_pixels), root.root);
        let map = conn
            .get_keyboard_mapping(first, count)
            .expect("mapping")
            .reply()
            .expect("mapping");
        let codes = map
            .keysyms
            .chunks(usize::from(map.keysyms_per_keycode))
            .zip(first..=u8::MAX)
            .flat_map(|(syms, code)| syms.iter().map(move |&sym| (sym, code)))
            .collect();
        let keyboard = conn
            .xinput_xi_query_device(0_u16)
            .expect("devices")
            .reply()
            .expect("devices")
            .infos
            .iter()
            .find(|found| {
                found.type_ == DeviceType::SLAVE_KEYBOARD
                    && !String::from_utf8_lossy(&found.name).contains("XTEST")
            })
            .expect("the server's keyboard")
            .deviceid as u8;
        let events = conn
            .query_extension(xinput::X11_EXTENSION_NAME.as_bytes())
            .expect("XInput")
            .reply()
            .expect("XInput")
            .first_event;
        Self {
            conn,
            root,
            size,
            codes,
            keyboard,
            events,
        }
    }
    fn send(&self, kind: u8, keys: &[u32]) {
        for key in keys {
            let code = self
                .codes
                .iter()
                .find(|(sym, _)| sym == key)
                .expect("key")
                .1;
            self.conn
                .xtest_fake_input(self.events + kind, code, 0, self.root, 0, 0, self.keyboard)
                .expect("key event")
                .check()
                .expect("key event");
        }
        self.conn.flush().expect("flush");
        thread::sleep(Duration::from_millis(40));
    }
    fn press(&self, keys: &[u32]) {
        self.send(xinput::DEVICE_KEY_PRESS_EVENT, keys);
    }
    fn release(&self, keys: &[u32]) {
        self.send(xinput::DEVICE_KEY_RELEASE_EVENT, keys);
    }
    fn click(&self, x: i16, y: i16) {
        for (kind, detail) in [
            (MOTION_NOTIFY_EVENT, 0),
            (BUTTON_PRESS_EVENT, 1),
            (BUTTON_RELEASE_EVENT, 1),
        ] {
            self.conn
                .xtest_fake_input(kind, detail, x11rb::CURRENT_TIME, self.root, x, y, 0)
                .expect("pointer event");
            self.conn.flush().expect("flush");
            thread::sleep(Duration::from_millis(250));
        }
    }
    fn window(&self) -> Option<u32> {
        let children = self.conn.query_tree(self.root).ok()?.reply().ok()?.children;
        children.into_iter().find(|&window| {
            let found = self.conn.get_geometry(window).map(|found| found.reply());
            matches!(found, Ok(Ok(found)) if (found.width, found.height) == (980, 700))
        })
    }
    fn focus(&self, window: u32) {
        self.conn
            .set_input_focus(InputFocus::PARENT, window, x11rb::CURRENT_TIME)
            .expect("focus")
            .check()
            .expect("focus");
    }
    fn copied(&self) -> bool {
        let clipboard = self.conn.intern_atom(false, b"CLIPBOARD").expect("atom");
        let clipboard = clipboard.reply().expect("atom").atom;
        let owner = self.conn.get_selection_owner(clipboard).expect("owner");
        owner.reply().expect("owner").owner != x11rb::NONE
    }
    fn tap(&self, keys: &[u32]) {
        self.press(keys);
        self.release(keys);
    }
    fn shoot(&self, path: &Path) {
        let (width, height) = self.size;
        let image = self
            .conn
            .get_image(
                ImageFormat::Z_PIXMAP,
                self.root,
                0,
                0,
                width,
                height,
                u32::MAX,
            )
            .expect("image")
            .reply()
            .expect("image");
        let pixels: Vec<u8> = image
            .data
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[2], p[1], p[0]])
            .collect();
        let file = fs::File::create(path).expect("screenshot");
        let mut encoder = png::Encoder::new(file, u32::from(width), u32::from(height));
        encoder.set_color(png::ColorType::Rgb);
        let mut writer = encoder.write_header().expect("screenshot");
        writer.write_image_data(&pixels).expect("screenshot");
    }
}

#[test]
#[ignore = "needs a private X server; run scripts/linux-local.sh"]
fn x11_shortcuts_see_every_press_and_release() {
    assert!(
        std::env::var_os("WISPX_PRIVATE_DISPLAY").is_some(),
        "run this on a private display"
    );
    let (send, seen) = mpsc::channel();
    let send = Mutex::new(send);
    let hook = Hook::start(
        Hotkey::default(),
        Hotkey::listen_default(),
        Arc::new(move |message| {
            let _ = send.lock().expect("sink").send(message);
        }),
    )
    .expect("hook");
    let keys = Keys::connect();
    let expect = |expected: &[HotkeyEvent]| {
        for expected in expected {
            match seen.recv_timeout(LIMIT) {
                Ok(HookMessage::Dictation(event)) => assert_eq!(event, *expected),
                Ok(_) => panic!("something else arrived before {expected:?}"),
                Err(_) => panic!("{expected:?} never arrived"),
            }
        }
        if let Ok(HookMessage::Dictation(event)) = seen.recv_timeout(Duration::from_millis(150)) {
            panic!("{event:?} wasn't expected");
        }
    };
    use HotkeyEvent::{Cancel, ListenToggle, Lock, Release, Start, StopLocked};

    keys.press(&[CONTROL, META]);
    expect(&[Start]);
    keys.release(&[CONTROL, META]);
    expect(&[Release]);
    for _ in 0..3 {
        keys.tap(&[CONTROL, SHIFT, F8]);
        expect(&[ListenToggle]);
    }

    hook.set_hotkeys(
        "Ctrl+Shift+D".parse().expect("chord"),
        Hotkey::listen_default(),
    );
    for _ in 0..2 {
        keys.press(&[CONTROL, SHIFT, D]);
        expect(&[Start]);
        thread::sleep(Duration::from_millis(1500));
        expect(&[]);
        keys.release(&[D]);
        expect(&[Release]);
        keys.release(&[SHIFT, CONTROL]);
        expect(&[]);
    }
    keys.press(&[CONTROL, SHIFT, D]);
    keys.tap(&[SPACE]);
    keys.release(&[D, SHIFT, CONTROL]);
    expect(&[Start, Lock]);
    keys.tap(&[CONTROL, SHIFT, D]);
    expect(&[StopLocked]);
    keys.press(&[CONTROL, SHIFT, D]);
    keys.tap(&[ESCAPE]);
    keys.release(&[D, SHIFT, CONTROL]);
    expect(&[Start, Cancel]);

    for _ in 0..2 {
        let generation = hook.begin_capture();
        keys.tap(&[CONTROL, ALT, K]);
        match seen.recv_timeout(LIMIT) {
            Ok(HookMessage::Captured {
                generation: captured,
                key: Some(key),
            }) => {
                assert_eq!(captured, generation);
                assert_eq!(key, "Ctrl+Alt+K".parse().expect("chord"));
            }
            _ => panic!("the shortcut wasn't captured"),
        }
        keys.tap(&[CONTROL, SHIFT, F8]);
        expect(&[ListenToggle]);
    }
}

#[test]
#[ignore = "needs a private X server and sound server; run scripts/linux-local.sh"]
fn dictation_and_listen_work_without_a_network() {
    assert!(
        std::env::var_os("WISPX_PRIVATE_DISPLAY").is_some(),
        "run scripts/linux-local.sh, which keeps this off the real desktop"
    );
    let routes = fs::read_to_string("/proc/net/route").expect("routes");
    assert!(
        routes.lines().count() <= 1,
        "this must run without a network"
    );
    let (model, speech) = (required("WISPX_TEST_MODEL"), required("WISPX_TEST_SPEECH"));
    let entry = wispx::local::catalog::CATALOG
        .iter()
        .find(|entry| model.ends_with(entry.file))
        .expect("a model from the catalog, under its own name");
    let shots = std::env::var_os("WISPX_TEST_SHOTS").map(PathBuf::from);

    let mut stage = Stage::new();
    fs::copy(
        &model,
        stage.root.join("data/WispX/models").join(entry.file),
    )
    .expect("model");
    fs::write(
        stage.root.join("home/.codex/auth.json"),
        r#"{"auth_mode":"chatgpt","tokens":{"access_token":"decoy","account_id":"decoy"}}"#,
    )
    .expect("decoy login");
    fs::write(
        stage.root.join("config/WispX/settings.json"),
        format!(
            r#"{{"Model":"{}","SaveHistory":true,"LowerAudio":false,"Dictionary":["MyComputer"]}}"#,
            entry.id
        ),
    )
    .expect("settings");
    let notes = stage.root.join("notes.md");
    stage.program("kdialog", &format!("echo '{}'", notes.display()));

    stage.sound();
    let speak = |stage: &Stage| {
        let mut play = stage.command("paplay");
        play.args(["--device=speech", "--latency-msec=50"])
            .arg(&speech);
        assert!(play.status().expect("paplay").success());
    };

    let keys = stage.start();

    let shoot = |name: &str| {
        if let Some(folder) = &shots {
            fs::create_dir_all(folder).expect("folder");
            keys.shoot(&folder.join(name));
        }
    };

    keys.press(&[CONTROL, META]);
    thread::sleep(Duration::from_millis(400));
    thread::scope(|scope| {
        let speaking = scope.spawn(|| speak(&stage));
        thread::sleep(Duration::from_secs(2));
        shoot("dictating-offline.png");
        speaking.join().expect("paplay");
    });
    keys.release(&[CONTROL, META]);
    thread::sleep(Duration::from_millis(300));
    shoot("transcribing-offline.png");
    wait_for("the dictation", || {
        !stage.read("data/WispX/history.json").is_empty()
    });
    let heard = stage.read("data/WispX/history.json");
    assert!(heard.contains("running on MyComputer."), "{heard}");

    let listen = [CONTROL, SHIFT, F8];
    keys.tap(&listen);
    thread::sleep(Duration::from_secs(1));
    speak(&stage);
    keys.tap(&listen);
    thread::sleep(Duration::from_secs(5));
    shoot("listen-offline.png");
    keys.click(123, 666);
    wait_for("the saved notes", || !stage.read("notes.md").is_empty());
    let notes = stage.read("notes.md");
    for spoken in ["quick brown fox", "on MyComputer."] {
        assert!(notes.contains(spoken), "{notes}");
    }
    thread::sleep(Duration::from_secs(1));
    shoot("listen-saved-offline.png");
    let log = stage.read("app.log");
    for private in ["panicked", "brown fox", "MyComputer"] {
        assert!(!log.contains(private), "{log}");
    }
}

#[test]
#[ignore = "needs a private X server and sound server; run scripts/linux-local.sh"]
fn local_transcriptions_can_be_cancelled_from_the_window() {
    assert!(
        std::env::var_os("WISPX_PRIVATE_DISPLAY").is_some(),
        "run scripts/linux-local.sh, which keeps this off the real desktop"
    );
    let speech = required("WISPX_TEST_SPEECH");
    let shots = std::env::var_os("WISPX_TEST_SHOTS").map(PathBuf::from);
    let mut stage = Stage::new();
    let imported = stage.root.join("data/WispX/models/imported");
    fs::create_dir_all(&imported).expect("folder");
    let model = [0x6767_6d6c_u32.to_le_bytes(), 51_865_u32.to_le_bytes()].concat();
    fs::write(imported.join("Mine.bin"), model).expect("model");
    fs::write(
        stage.root.join("config/WispX/settings.json"),
        r#"{"Model":"imported/Mine","SaveHistory":true,"LowerAudio":false,"IdlePill":true}"#,
    )
    .expect("settings");
    let root = stage.root.display();
    stage.program(
        "whisper-cli",
        &format!(
            r#"case "$*" in *--help*) echo --no-timestamps --no-prints --no-gpu --suppress-nst --threads --language; exit;; esac
cat > /dev/null
echo run >> '{root}/runs'
until mv '{root}/go' '{root}/gone' 2> /dev/null; do sleep 0.05; done
echo 'Only this one was kept.'"#
        ),
    );
    stage.program(
        "talk",
        &format!(
            "while paplay --device=speech --latency-msec=50 '{}'; do :; done",
            speech.display()
        ),
    );
    stage.sound();
    stage.spawn(stage.command(stage.root.join("bin/talk")), "talk.log");
    let keys = stage.start();
    let mut wake = stage.command(wispx_exe());
    assert!(wake.status().expect("wake").success());
    wait_for("the window", || keys.window().is_some());
    thread::sleep(Duration::from_secs(1));
    keys.focus(keys.window().expect("a window"));

    let shoot = |name: &str| {
        thread::sleep(Duration::from_millis(700));
        if let Some(folder) = &shots {
            fs::create_dir_all(folder).expect("folder");
            keys.shoot(&folder.join(name));
        }
    };
    let runs = || stage.read("runs").lines().count();
    let history = || stage.read("data/WispX/history.json");
    let dictate = || {
        keys.press(&[CONTROL, META]);
        thread::sleep(Duration::from_millis(1500));
        keys.release(&[CONTROL, META]);
        thread::sleep(Duration::from_millis(300));
    };

    dictate();
    shoot("cancel-single.png");
    wait_for("the first transcription", || runs() == 1);
    dictate();
    shoot("cancel-queued.png");
    for _ in 0..3 {
        keys.tap(&[TAB]);
    }
    shoot("cancel-focused.png");
    keys.tap(&[SPACE]);
    shoot("cancel-done.png");
    fs::write(stage.root.join("go"), "").expect("go");
    thread::sleep(Duration::from_secs(1));
    assert!(stage.root.join("go").exists(), "the engine was stopped");
    fs::remove_file(stage.root.join("go")).expect("go");
    assert_eq!(runs(), 1, "the queued recording never reached the engine");
    assert!(history().is_empty() && !keys.copied());
    assert_eq!(stage.read("config/WispX/stats.json"), "");

    dictate();
    dictate();
    fs::write(stage.root.join("go"), "").expect("go");
    wait_for("the kept dictation", || !history().is_empty());
    wait_for("the next transcription", || runs() == 3);
    shoot("cancel-after-one-finished.png");
    keys.click(140, 386);
    shoot("cancel-clicked.png");
    fs::write(stage.root.join("go"), "").expect("go");
    thread::sleep(Duration::from_secs(1));
    assert!(stage.root.join("go").exists(), "the engine was stopped");
    assert_eq!(history().matches("Only this one was kept.").count(), 1);

    dictate();
    shoot("cancel-next.png");
    wait_for("dictation after cancelling", || {
        history().matches("Only this one was kept.").count() == 2
    });
    assert!(!stage.read("app.log").contains("panicked"));
}

#[test]
#[ignore = "needs a private X server, and downloads 190 MB from Hugging Face"]
fn a_new_install_downloads_its_first_model() {
    assert!(
        std::env::var_os("WISPX_PRIVATE_DISPLAY").is_some(),
        "run this on a private display"
    );
    let shots = PathBuf::from(std::env::var_os("WISPX_TEST_SHOTS").expect("WISPX_TEST_SHOTS"));
    fs::create_dir_all(&shots).expect("folder");
    let mut stage = Stage::new();
    fs::write(stage.root.join("asound.conf"), "").expect("sound settings");
    let app = stage.command(wispx_exe());
    stage.spawn(app, "app.log");
    wait_for("WispX", || {
        stage.root.join("run/WispX/instance.sock").exists()
    });
    let keys = Keys::connect();
    thread::sleep(Duration::from_secs(3));
    keys.shoot(&shots.join("first-run.png"));
    let small = wispx::local::catalog::RECOMMENDED;
    let models = stage.root.join("data/WispX/models");
    keys.click(175, 409);
    let part = models.join(format!("{}.part", small.file));
    wait_for("the download", || {
        fs::metadata(&part).is_ok_and(|found| found.len() > 0)
    });
    thread::sleep(Duration::from_millis(400));
    keys.shoot(&shots.join("first-run-downloading.png"));
    wait_for("the model", || models.join(small.file).exists());
    wait_for("the saved choice", || {
        stage
            .read("config/WispX/settings.json")
            .contains(r#""Model": "small""#)
    });
    thread::sleep(Duration::from_secs(1));
    keys.shoot(&shots.join("first-run-ready.png"));
    thread::sleep(Duration::from_secs(4));
    keys.shoot(&shots.join("first-run-settled.png"));
    assert!(!stage.read("app.log").contains("panicked"));
}
