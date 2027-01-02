#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(not(any(windows, target_os = "linux")))]
fn main() {
    eprintln!("WispX supports Windows and Linux.");
    std::process::exit(1);
}

#[cfg(target_os = "linux")]
const HELP: &str = "\
WispX: hold a shortcut, talk, let go, and the text is typed where your cursor is.

Usage: WispX [OPTION]

  (none)               start, or open the running WispX's window
  --background         start without the welcome pill (used at sign-in)
  --quit               ask the running WispX to quit
  --uninstall          quit, then remove the launcher entry, icon and sign-in entry
  --transcribe WAV     print a 16 kHz mono recording as text, without leaving this computer
  --diagnose           report what this desktop supports, without starting WispX
  --export-sounds DIR  write the cue sounds as WAV files
  --export-licenses DIR  write WispX's license and every third-party notice
  --options-tour DIR   save screenshots of each window page
  --pill-tour DIR      paint the pill's states to PNG files, without a display
  --help, --version
";

#[cfg(target_os = "linux")]
fn main() {
    match linux() {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            eprintln!("WispX: {error}");
            std::process::exit(1);
        }
    }
}

#[cfg(target_os = "linux")]
fn linux() -> Result<i32, Box<dyn std::error::Error>> {
    wispx::stats::init_local_offset();
    use std::{
        path::PathBuf,
        sync::{Arc, atomic::AtomicBool},
    };
    use wispx::{
        audio::{sounds, wav},
        licenses, local,
        platform::linux::{
            desktop, diagnose,
            instance::{self, Instance, InstanceEvent},
            overlay,
            runtime::{self, Event, Runtime},
        },
        settings::SettingsStore,
        ui,
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |flag: &str| -> Result<Option<PathBuf>, String> {
        match args.iter().position(|a| a == flag) {
            None => Ok(None),
            Some(i) => args
                .get(i + 1)
                .map(|v| Some(PathBuf::from(v)))
                .ok_or_else(|| format!("{flag} needs a path")),
        }
    };
    const FLAGS: [&str; 6] = [
        "--background",
        "--quit",
        "--uninstall",
        "--diagnose",
        "--help",
        "--version",
    ];
    const VALUES: [&str; 5] = [
        "--export-licenses",
        "--export-sounds",
        "--options-tour",
        "--pill-tour",
        "--transcribe",
    ];
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if VALUES.contains(&arg.as_str()) {
            rest.next();
        } else if !FLAGS.contains(&arg.as_str()) && arg != "-h" && arg != "-V" {
            eprint!("WispX: unknown option {arg}\n\n{HELP}");
            return Ok(2);
        }
    }
    let has = |flag: &str| args.iter().any(|a| a == flag);
    if has("--help") || has("-h") {
        print!("{HELP}");
        return Ok(0);
    }
    if has("--version") || has("-V") {
        println!("WispX {}", env!("CARGO_PKG_VERSION"));
        println!("{}\n{}", licenses::NOTICE, licenses::SOURCE);
        return Ok(0);
    }
    if has("--diagnose") {
        return Ok(diagnose::run());
    }
    if let Some(dir) = value("--export-sounds")? {
        sounds::export(&dir)?;
        return Ok(0);
    }
    if let Some(dir) = value("--export-licenses")? {
        licenses::export(&dir)?;
        return Ok(0);
    }
    if let Some(file) = value("--transcribe")? {
        let settings = SettingsStore::load()?.value;
        let pcm = wav::read(&file).map_err(|error| error.to_string())?;
        let whisper = local::offline(&settings)?;
        let text = whisper.transcribe(&pcm, &settings.language, &AtomicBool::new(false))?;
        println!("{text}");
        return Ok(0);
    }
    if let Some(dir) = value("--pill-tour")? {
        overlay::tour(&dir)?;
        return Ok(0);
    }
    if has("--quit") || has("--uninstall") {
        let running = instance::quit_running(&instance::runtime_dir()?)?;
        if has("--uninstall") {
            for path in desktop::remove()? {
                println!("removed {}", path.display());
            }
            println!(
                "Settings in ~/.config/WispX, speech models in ~/.local/share/WispX/models and your Codex login are untouched."
            );
        } else if !running {
            println!("WispX isn't running.");
        }
        return Ok(0);
    }
    if let Some(dir) = value("--options-tour")? {
        ui::tour::run(dir)?;
        return Ok(0);
    }
    let events = runtime::events();
    let Some(_instance) = Instance::acquire(
        &instance::runtime_dir()?,
        InstanceEvent::Wake,
        Arc::new(|event| runtime::post(Event::Instance(event))),
    )?
    else {
        return Ok(0);
    };
    // Portals identify WispX by this entry, so Wayland shortcuts depend on it.
    if let Err(error) = desktop::integrate() {
        eprintln!("Desktop entry: {error}");
    }
    let app = Runtime::start(SettingsStore::load()?, has("--background"))?;
    ui::run(app, events)?;
    Ok(0)
}

#[cfg(windows)]
fn main() {
    if let Err(error) = run() {
        eprintln!("WispX: {error}");
        std::process::exit(1);
    }
}

#[cfg(windows)]
fn run() -> Result<(), Box<dyn std::error::Error>> {
    wispx::stats::init_local_offset();
    use std::{path::PathBuf, sync::Arc};
    use wispx::{
        audio::sounds,
        licenses,
        platform::windows::{
            installer,
            instance::Instance,
            runtime::{self, Event, Runtime},
            selftest,
        },
        settings::SettingsStore,
        ui,
    };
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let value = |flag: &str| -> Option<PathBuf> {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .map(PathBuf::from)
    };
    if let Some(dir) = value("--export-sounds") {
        sounds::export(&dir)?;
        return Ok(());
    }
    if let Some(dir) = value("--export-licenses") {
        licenses::export(&dir)?;
        return Ok(());
    }
    if let Some(request) = value("--context-probe") {
        return wispx::platform::windows::context_probe::run(&request);
    }
    if let Some(out) = value("--cleanup-probe") {
        return wispx::platform::windows::context_probe::cleanup(&out);
    }
    if let Some(dir) = value("--options-tour") {
        return ui::tour::run(dir);
    }
    if let Some(wav) = value("--selftest") {
        let index = args
            .iter()
            .position(|a| a == "--selftest")
            .expect("flag found");
        let out = args
            .get(index + 2)
            .ok_or("--selftest requires a WAV and log path")?;
        return selftest::run(wav, PathBuf::from(out), SettingsStore::load()?.value);
    }
    let portable = args.iter().any(|a| a == "--portable");
    if installer::ensure_installed(portable)? {
        return Ok(());
    }
    let events = runtime::events();
    let Some(_instance) =
        Instance::acquire(Arc::new(|event| runtime::post(Event::Instance(event))))?
    else {
        return Ok(());
    };
    let app = Runtime::start(
        SettingsStore::load()?,
        args.iter()
            .any(|a| a.to_string_lossy().eq_ignore_ascii_case("--background")),
    )?;
    ui::run(app, events)?;
    Ok(())
}
