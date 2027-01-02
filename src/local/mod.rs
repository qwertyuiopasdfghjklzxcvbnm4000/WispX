pub mod catalog;
pub mod disk;
pub mod download;
pub mod engine;
pub mod highlights;
pub mod library;
mod packed;
pub mod spelling;

use crate::settings::{Mode, Settings};
use catalog::Entry;
use download::{Control, Failure, Step};
use engine::{Engine, EngineError};
use library::{Contents, Installed, Library};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, atomic::AtomicBool, atomic::Ordering},
    thread,
};

#[derive(Clone, Debug)]
pub struct Whisper {
    pub engine: Engine,
    pub model: PathBuf,
    pub english: bool,
    pub dictionary: Vec<String>,
}
impl Whisper {
    pub fn transcribe(
        &self,
        pcm: &[i16],
        language: &str,
        cancelled: &AtomicBool,
    ) -> Result<String, EngineError> {
        let request = engine::Request {
            model: &self.model,
            pcm,
            language: if self.english { "en" } else { language },
        };
        let text = self
            .engine
            .transcribe(&request, &|| cancelled.load(Ordering::Acquire))?;
        Ok(spelling::apply(&text, &self.dictionary))
    }
}

pub fn offline(settings: &Settings) -> Result<Whisper, String> {
    if settings.mode != Mode::Local {
        return Err("WispX is set to ChatGPT. Switch to On this computer in Preferences".into());
    }
    let data = crate::settings::data_dir().map_err(|error| error.to_string())?;
    let contents = Library::at(data.join("models")).scan();
    let model = library::selected(&contents.installed, &settings.model)
        .ok_or("No speech model is selected. Choose one in Preferences")?;
    let engine = Engine::find(&data).ok_or("The speech engine is missing")?;
    Ok(Whisper {
        engine,
        model: model.file.clone(),
        english: model.english,
        dictionary: settings.dictionary.clone(),
    })
}

pub fn uninstall(data: &Path) -> std::io::Result<()> {
    Library::at(data.join("models")).clear()?;
    packed::clear(&data.join("engine"))
}

#[derive(Clone, Debug)]
pub enum EngineState {
    Looking,
    Ready(Engine),
    Missing,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stage {
    Downloading,
    Checking,
    Copying,
    Testing,
}

#[derive(Clone, Debug)]
pub struct Job {
    pub entry: Option<&'static Entry>,
    pub name: String,
    pub stage: Stage,
    pub done: u64,
    pub total: u64,
    pub(crate) control: Control,
}
impl Job {
    pub fn progress(&self) -> f32 {
        self.done as f32 / self.total.max(1) as f32
    }
    pub fn stopping(&self) -> bool {
        self.control.check().is_err()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Problem {
    pub id: Option<&'static str>,
    pub text: String,
}

#[derive(Debug)]
pub enum Update {
    Engine(Option<Engine>),
    Progress(Stage, u64),
    Picked(Result<Option<PathBuf>, String>),
    Finished(Result<String, Failure>, Contents),
}
pub type Sink = Arc<dyn Fn(u64, Update) + Send + Sync>;
pub type Picker = fn() -> Result<Option<PathBuf>, String>;

pub struct Models {
    library: Library,
    picker: Picker,
    sink: Sink,
    generation: u64,
    pub contents: Contents,
    pub engine: EngineState,
    pub job: Option<Job>,
    pub picking: bool,
    pub problem: Option<Problem>,
}
impl Models {
    pub fn new(library: Library, picker: Picker, sink: Sink) -> Self {
        if let Err(error) = library.tidy() {
            eprintln!("Models: {error}");
        }
        Self {
            contents: library.scan(),
            library,
            picker,
            sink,
            generation: 0,
            engine: EngineState::Looking,
            job: None,
            picking: false,
            problem: None,
        }
    }
    pub fn load(picker: Picker, sink: Sink) -> std::io::Result<Self> {
        let root = crate::settings::data_dir()?.join("models");
        Ok(Self::new(Library::at(root), picker, sink))
    }
    pub fn folder(&self) -> &Path {
        self.library.root()
    }
    pub fn look_for_engine(&mut self) {
        self.engine = EngineState::Looking;
        let (sink, root) = (self.sink.clone(), self.library.root().to_owned());
        thread::spawn(move || {
            let data = root.parent().unwrap_or(&root);
            sink(0, Update::Engine(Engine::find(data)));
        });
    }
    pub fn refresh(&mut self) {
        if self.job.is_none() {
            self.contents = self.library.scan();
        }
    }
    pub fn selected(&self, settings: &Settings) -> Option<&Installed> {
        library::selected(&self.contents.installed, &settings.model)
    }
    pub fn whisper(&self, settings: &Settings) -> Option<Whisper> {
        let EngineState::Ready(engine) = &self.engine else {
            return None;
        };
        let model = self.selected(settings)?;
        Some(Whisper {
            engine: engine.clone(),
            model: model.file.clone(),
            english: model.english,
            dictionary: settings.dictionary.clone(),
        })
    }
    pub fn idle(&self) -> bool {
        self.job.is_none() && !self.picking
    }
    fn begin(
        &mut self,
        job: Job,
        work: impl FnOnce(&Library, &Control, &dyn Fn(Stage, u64)) -> Result<String, Failure>
        + Send
        + 'static,
    ) {
        self.generation += 1;
        self.problem = None;
        let (generation, sink, library) =
            (self.generation, self.sink.clone(), self.library.clone());
        let control = job.control.clone();
        self.job = Some(job);
        thread::spawn(move || {
            let report = |stage, done| sink(generation, Update::Progress(stage, done));
            let result = work(&library, &control, &report);
            sink(generation, Update::Finished(result, library.scan()));
        });
    }
    pub fn download(&mut self, id: &str) {
        let installed = self.contents.installed.iter().any(|model| model.id == id);
        let Some(entry) = catalog::find(id).filter(|_| self.idle() && !installed) else {
            return;
        };
        let job = Job {
            entry: Some(entry),
            name: entry.name.into(),
            stage: Stage::Downloading,
            done: self.contents.partial.get(entry.id).copied().unwrap_or(0),
            total: entry.size,
            control: Control::default(),
        };
        self.begin(job, move |library, control, report| {
            library.download(entry, control, &|step, done| {
                let stage = match step {
                    Step::Receiving => Stage::Downloading,
                    Step::Checking => Stage::Checking,
                };
                report(stage, done);
            })
        });
    }
    pub fn pause(&self) {
        if let Some(job) = self.job.as_ref().filter(|job| job.entry.is_some()) {
            job.control.pause();
        }
    }
    pub fn cancel(&mut self, id: Option<&str>) {
        let running = self.job.as_ref().map(|job| job.entry.map(|entry| entry.id));
        if running == Some(id) {
            self.stop();
        } else if let Some(entry) = id.and_then(catalog::find) {
            match self.library.forget(entry) {
                Ok(()) => {
                    self.contents.partial.remove(entry.id);
                    self.problem = None;
                }
                Err(error) => self.fail(Some(entry.id), format!("Couldn't remove it: {error}")),
            }
        }
    }
    fn stop(&self) {
        if let Some(job) = &self.job {
            job.control.cancel();
        }
    }
    pub fn pick(&mut self) {
        if !self.idle() {
            return;
        }
        self.picking = true;
        self.problem = None;
        let (picker, sink) = (self.picker, self.sink.clone());
        thread::spawn(move || sink(0, Update::Picked(picker())));
    }
    fn import(&mut self, source: PathBuf) {
        let EngineState::Ready(engine) = &self.engine else {
            self.fail(None, "The speech engine has to work before you can import");
            return;
        };
        let engine = engine.clone();
        let job = Job {
            entry: None,
            name: source
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            stage: Stage::Copying,
            done: 0,
            total: std::fs::metadata(&source).map_or(0, |found| found.len()),
            control: Control::default(),
        };
        self.begin(job, move |library, control, report| {
            library.import(&source, &engine, control, &disk::free, &|step, done| {
                let stage = match step {
                    Step::Receiving => Stage::Copying,
                    Step::Checking => Stage::Testing,
                };
                report(stage, done);
            })
        });
    }
    pub fn delete(&mut self, id: &str) {
        self.problem = None;
        if let Err(error) = self.library.delete(id) {
            self.fail(None, format!("Couldn't delete that model: {error}"));
        }
        let partial = std::mem::take(&mut self.contents.partial);
        self.contents = Contents {
            partial,
            ..self.library.scan()
        };
    }
    fn fail(&mut self, id: Option<&'static str>, text: impl Into<String>) {
        self.problem = Some(Problem {
            id,
            text: text.into(),
        });
    }
    pub fn update(&mut self, generation: u64, update: Update) -> Option<String> {
        match update {
            Update::Engine(engine) => {
                self.engine = engine.map_or(EngineState::Missing, EngineState::Ready);
            }
            Update::Picked(picked) => {
                self.picking = false;
                match picked {
                    Ok(Some(source)) if self.job.is_none() => self.import(source),
                    Ok(_) => {}
                    Err(error) => self.fail(None, error),
                }
            }
            Update::Progress(stage, done) => {
                if let Some(job) = self.job.as_mut().filter(|_| generation == self.generation) {
                    job.stage = stage;
                    job.done = done;
                }
            }
            Update::Finished(result, contents) => {
                if generation != self.generation {
                    return None;
                }
                let entry = self.job.take().and_then(|job| job.entry);
                self.contents = contents;
                match result {
                    Ok(id) => return Some(id),
                    Err(Failure::Error(text)) => self.fail(entry.map(|entry| entry.id), text),
                    Err(Failure::Paused | Failure::Cancelled) => {}
                }
            }
        }
        None
    }
}
impl Drop for Models {
    fn drop(&mut self) {
        match &self.job {
            Some(job) if job.entry.is_some() => job.control.pause(),
            _ => self.stop(),
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use download::tests::Folder;
    use engine::{Origin, tests::script};
    use std::{
        fs,
        sync::{Mutex, mpsc},
        time::Duration,
    };

    const WAIT: Duration = Duration::from_secs(30);

    struct Case {
        folder: Folder,
        models: Models,
        updates: mpsc::Receiver<(u64, Update)>,
    }
    impl Case {
        fn new(picker: Picker) -> Self {
            let folder = Folder::new();
            let (send, updates) = mpsc::channel();
            let send = Mutex::new(send);
            let models = Models::new(
                Library::at(folder.0.join("models")),
                picker,
                Arc::new(move |generation, update| {
                    let _ = send.lock().expect("sink").send((generation, update));
                }),
            );
            Self {
                folder,
                models,
                updates,
            }
        }
        fn settle(&mut self) -> Option<String> {
            loop {
                let (generation, update) = self.updates.recv_timeout(WAIT).expect("an update");
                let last = matches!(update, Update::Finished(..));
                let installed = self.models.update(generation, update);
                if last || self.models.idle() {
                    return installed;
                }
            }
        }
        fn engine(&mut self, body: &str) {
            let engine = Engine::new(script(&self.folder.0, body), Origin::System);
            self.models.update(0, Update::Engine(Some(engine)));
        }
    }

    fn picked() -> Result<Option<PathBuf>, String> {
        let path = std::env::temp_dir().join(format!("wispx-picked-{}.bin", std::process::id()));
        fs::write(&path, library::tests::model(3)).map_err(|error| error.to_string())?;
        Ok(Some(path))
    }

    #[test]
    fn an_imported_model_becomes_usable_and_can_be_deleted() {
        let mut case = Case::new(picked);
        case.engine("cat > /dev/null; echo \"$*\" >> args; echo 'hi wispx, C++.'");
        case.models.pick();
        assert!(!case.models.idle());
        case.models.download("tiny");
        assert!(case.models.job.is_none(), "one thing at a time");
        let (generation, update) = case.updates.recv_timeout(WAIT).expect("picked");
        case.models.update(generation, update);
        let id = case.settle().expect("installed");
        let _ = fs::remove_file(picked().expect("path").expect("path"));
        let mut settings = Settings {
            dictionary: vec!["WispX".into(), "C++".into()],
            ..Settings::default()
        };
        assert!(case.models.whisper(&settings).is_none(), "nothing chosen");
        settings.model = id.clone();
        let whisper = case.models.whisper(&settings).expect("ready");
        let text = whisper.transcribe(&[0; 1600], "", &AtomicBool::new(false));
        assert_eq!(text.as_deref(), Ok("hi WispX, C++."));
        for folder in ["models", "models/imported"] {
            let args = fs::read_to_string(case.folder.0.join(folder).join("args"));
            assert!(!args.expect("arguments").contains("WispX"));
        }
        case.models.delete(&id);
        assert!(case.models.whisper(&settings).is_none());
        assert!(case.models.contents.installed.is_empty());
    }

    #[test]
    fn importing_needs_an_engine_and_errors_are_shown() {
        let mut case = Case::new(|| Err("No file chooser".into()));
        case.models.pick();
        case.settle();
        assert_eq!(
            case.models.problem.as_ref().expect("problem").text,
            "No file chooser"
        );
        case.models.update(0, Update::Engine(None));
        case.models.import(case.folder.0.join("x.bin"));
        assert!(case.models.job.is_none() && case.models.problem.is_some());
        case.models.picker = || Ok(None);
        case.models.pick();
        case.settle();
        assert!(case.models.problem.is_none() && case.models.idle());
    }

    #[test]
    fn parts_survive_a_restart_until_they_are_discarded() {
        let case = Case::new(|| Ok(None));
        let tiny = catalog::find("tiny").expect("tiny");
        let root = case.folder.0.join("models");
        fs::create_dir_all(&root).expect("folder");
        let part = Library::at(root.clone()).part(tiny);
        fs::write(&part, [1; 4000]).expect("part");
        fs::write(root.join(".copying.part"), [1; 10]).expect("stale import");
        let mut models = Models::new(Library::at(root.clone()), || Ok(None), Arc::new(|_, _| {}));
        assert_eq!(models.contents.partial.get("tiny"), Some(&4000));
        assert!(!root.join(".copying.part").exists());
        models.cancel(Some("tiny"));
        assert!(models.contents.partial.is_empty() && !part.exists());
    }

    #[test]
    fn stale_results_are_ignored() {
        let mut case = Case::new(|| Ok(None));
        case.models.generation = 5;
        let stale = Update::Finished(Ok("tiny".into()), Contents::default());
        assert_eq!(case.models.update(4, stale), None);
        case.models.update(4, Update::Progress(Stage::Checking, 1));
        assert!(case.models.job.is_none());
    }
}
