use super::{
    catalog::{self, CATALOG, Entry},
    disk,
    download::{self, Control, Failure, Step, Target, digest, hex, remove},
    engine::{self, Engine},
};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const IMPORTED: &str = "imported";
const COPYING: &str = ".copying.part";
const MAX_NAME: usize = 48;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Installed {
    pub id: String,
    pub name: String,
    pub size: u64,
    pub english: bool,
    pub entry: Option<&'static Entry>,
    pub file: PathBuf,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Contents {
    pub installed: Vec<Installed>,
    pub partial: BTreeMap<&'static str, u64>,
}

#[derive(Clone, Debug)]
pub struct Library {
    root: PathBuf,
    source: &'static str,
}
impl Library {
    pub fn at(root: PathBuf) -> Self {
        Self {
            root,
            source: catalog::SOURCE,
        }
    }
    pub(crate) fn offline(root: PathBuf) -> Self {
        Self {
            root,
            source: "https://127.0.0.1:1/",
        }
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn part(&self, entry: &Entry) -> PathBuf {
        self.root.join(format!("{}.part", entry.file))
    }
    pub fn scan(&self) -> Contents {
        let mut contents = Contents::default();
        for entry in &CATALOG {
            let file = self.root.join(entry.file);
            if regular(&file) == Some(entry.size) {
                contents.installed.push(Installed {
                    id: entry.id.into(),
                    name: entry.name.into(),
                    size: entry.size,
                    english: entry.english,
                    entry: Some(entry),
                    file,
                });
            } else if let Some(size) = regular(&self.part(entry)).filter(|size| *size > 0) {
                contents.partial.insert(entry.id, size.min(entry.size));
            }
        }
        let mut imported: Vec<_> = fs::read_dir(self.root.join(IMPORTED))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|found| {
                let file = found.path();
                let name = file.file_name()?.to_str()?.strip_suffix(".bin")?.to_owned();
                (tidy(&name) == name).then_some(())?;
                let size = regular(&file)?;
                let mut head = [0; 8];
                File::open(&file).ok()?.read_exact(&mut head).ok()?;
                Some(Installed {
                    id: format!("{IMPORTED}/{name}"),
                    name,
                    size,
                    english: engine::inspect(&head)?,
                    entry: None,
                    file,
                })
            })
            .collect();
        imported.sort_by_key(|model| model.name.to_lowercase());
        contents.installed.extend(imported);
        contents
    }
    pub fn tidy(&self) -> io::Result<()> {
        remove(&self.root.join(COPYING))
    }
    pub fn delete(&self, id: &str) -> io::Result<()> {
        match self.scan().installed.into_iter().find(|m| m.id == id) {
            Some(model) => remove(&model.file),
            None => Ok(()),
        }
    }
    pub fn clear(&self) -> io::Result<()> {
        for model in self.scan().installed {
            remove(&model.file)?;
        }
        for entry in &CATALOG {
            remove(&self.root.join(entry.file))?;
            self.forget(entry)?;
        }
        self.tidy()?;
        let _ = fs::remove_dir(self.root.join(IMPORTED));
        let _ = fs::remove_dir(&self.root);
        Ok(())
    }
    pub fn forget(&self, entry: &Entry) -> io::Result<()> {
        remove(&self.part(entry))
    }
    pub fn download(
        &self,
        entry: &Entry,
        control: &Control,
        progress: &dyn Fn(Step, u64),
    ) -> Result<String, Failure> {
        download::Downloader {
            agent: &download::agent(),
            control,
            free: &disk::free,
            progress,
            pause: Duration::from_secs(1),
        }
        .run(&Target {
            url: &format!("{}{}", self.source, entry.file),
            size: entry.size,
            sha256: entry.sha256,
            part: &self.part(entry),
            file: &self.root.join(entry.file),
        })?;
        Ok(entry.id.into())
    }
    pub fn import(
        &self,
        source: &Path,
        engine: &Engine,
        control: &Control,
        free: &dyn Fn(&Path) -> io::Result<u64>,
        progress: &dyn Fn(Step, u64),
    ) -> Result<String, Failure> {
        let part = self.root.join(COPYING);
        let result = self.copy(source, &part, control, free, progress);
        let result = result.and_then(|(sha, size)| {
            progress(Step::Checking, 0);
            engine::try_model(engine, &part, control)?;
            self.keep(source, &part, &sha, size, control)
        });
        if result.is_err() {
            let _ = remove(&part);
        }
        result
    }
    fn copy(
        &self,
        source: &Path,
        part: &Path,
        control: &Control,
        free: &dyn Fn(&Path) -> io::Result<u64>,
        progress: &dyn Fn(Step, u64),
    ) -> Result<(String, u64), Failure> {
        const UNREADABLE: &str = "Couldn't read that file";
        let unreadable = |error: io::Error| Failure::Error(format!("{UNREADABLE}: {error}"));
        let found = fs::metadata(source).map_err(unreadable)?;
        if !found.is_file() {
            return Err(Failure::Error(UNREADABLE.into()));
        }
        let mut input = File::open(source).map_err(unreadable)?;
        let mut head = [0; 8];
        if input.read_exact(&mut head).is_err() || engine::inspect(&head).is_none() {
            return Err(Failure::Error(
                "That isn't a whisper.cpp speech model. Pick a .bin file in GGML format".into(),
            ));
        }
        fs::create_dir_all(&self.root).map_err(|error| Failure::disk(&error))?;
        let space = free(&self.root)
            .map_err(|error| Failure::Error(format!("Couldn't check free disk space: {error}")))?;
        if let Some(message) = disk::shortage(found.len(), space) {
            return Err(Failure::Error(message));
        }
        remove(part).map_err(|error| Failure::disk(&error))?;
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(part)
            .map_err(|error| Failure::disk(&error))?;
        let mut hash = Sha256::new();
        let mut buffer = vec![0; 1024 * 1024];
        let (mut count, mut done, mut reported) = (head.len(), 0, Instant::now());
        buffer[..count].copy_from_slice(&head);
        progress(Step::Receiving, 0);
        while count > 0 {
            control.check()?;
            hash.update(&buffer[..count]);
            output
                .write_all(&buffer[..count])
                .map_err(|error| Failure::disk(&error))?;
            done += count as u64;
            if reported.elapsed() >= Duration::from_millis(150) {
                reported = Instant::now();
                progress(Step::Receiving, done);
            }
            count = loop {
                match input.read(&mut buffer) {
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => control.check()?,
                    read => break read.map_err(unreadable)?,
                }
            };
        }
        if done != found.len() {
            return Err(Failure::Error(
                "That file changed while WispX was copying it. Try again".into(),
            ));
        }
        output.sync_all().map_err(|error| Failure::disk(&error))?;
        Ok((hex(&hash.finalize()), done))
    }
    fn keep(
        &self,
        source: &Path,
        part: &Path,
        sha: &str,
        size: u64,
        control: &Control,
    ) -> Result<String, Failure> {
        for model in self.scan().installed {
            if model.size != size {
                continue;
            }
            let file = File::open(&model.file).map_err(|error| Failure::disk(&error))?;
            if digest(file, control, &|_| {})? == sha {
                remove(part).map_err(|error| Failure::disk(&error))?;
                return Ok(model.id);
            }
        }
        let promote = |file: &Path| {
            control.check()?;
            crate::settings::promote(part, file).map_err(|error| Failure::disk(&error))
        };
        if let Some(entry) = CATALOG.iter().find(|entry| entry.sha256 == sha) {
            promote(&self.root.join(entry.file))?;
            let _ = self.forget(entry);
            return Ok(entry.id.into());
        }
        let folder = self.root.join(IMPORTED);
        fs::create_dir_all(&folder).map_err(|error| Failure::disk(&error))?;
        let stem = source.file_stem().unwrap_or_default().to_string_lossy();
        let stem = match tidy(stem.trim_start_matches("ggml-")) {
            name if name.is_empty() => "My model".to_owned(),
            name => name,
        };
        let taken = |name: &str| fs::symlink_metadata(folder.join(format!("{name}.bin"))).is_ok();
        let name = std::iter::once(stem.clone())
            .chain((2..).map(|copy| numbered(&stem, copy)))
            .find(|name| !taken(name))
            .expect("an unused name");
        promote(&folder.join(format!("{name}.bin")))?;
        Ok(format!("{IMPORTED}/{name}"))
    }
}

fn regular(path: &Path) -> Option<u64> {
    let found = fs::symlink_metadata(path).ok()?;
    found.is_file().then_some(found.len())
}

fn numbered(stem: &str, copy: usize) -> String {
    let suffix = format!(" {copy}");
    fit(stem, MAX_NAME - suffix.len()) + &suffix
}

fn fit(name: &str, limit: usize) -> String {
    let name: String = name.chars().take(limit).collect();
    name.trim_end_matches(['.', ' ']).to_owned()
}

fn tidy(name: &str) -> String {
    let name: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                ' '
            }
        })
        .collect();
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let name = name.trim_matches(['.', ' ']);
    let device = name.split('.').next().unwrap_or_default();
    let device = device.trim_end().to_uppercase();
    let reserved = matches!(device.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (device.len() == 4
            && (device.starts_with("COM") || device.starts_with("LPT"))
            && device.ends_with(|c: char| c.is_ascii_digit()));
    if reserved {
        fit(&format!("Model {name}"), MAX_NAME)
    } else {
        fit(name, MAX_NAME)
    }
}

pub fn selected<'a>(installed: &'a [Installed], id: &str) -> Option<&'a Installed> {
    installed.iter().find(|model| model.id == id)
}

#[cfg(all(test, unix))]
pub(super) mod tests {
    use super::*;
    use crate::local::{
        download::tests::{Folder, content},
        engine::{Origin, tests::script},
    };

    pub fn model(seed: usize) -> Vec<u8> {
        let mut bytes = [0x6767_6d6c_u32.to_le_bytes(), 51_865_u32.to_le_bytes()].concat();
        bytes.extend(content(300_000 + seed));
        bytes
    }
    struct Case {
        folder: Folder,
        library: Library,
        engine: Engine,
    }
    impl Case {
        fn new(body: &str) -> Self {
            let folder = Folder::new();
            let engine = Engine::new(script(&folder.0, body), Origin::System);
            Self {
                library: Library::at(folder.0.join("models")),
                folder,
                engine,
            }
        }
        fn source(&self, name: &str, bytes: &[u8]) -> PathBuf {
            let path = self.folder.0.join(name);
            fs::write(&path, bytes).expect("source");
            path
        }
        fn import(&self, source: &Path) -> Result<String, Failure> {
            self.library.import(
                source,
                &self.engine,
                &Control::default(),
                &|_| Ok(u64::MAX),
                &|_, _| {},
            )
        }
        fn leftovers(&self) -> bool {
            self.library.root.join(COPYING).exists()
        }
    }
    const WORKS: &str = "cat > /dev/null; echo ok";

    #[test]
    fn imports_copy_validate_and_leave_the_original_alone() {
        let case = Case::new(WORKS);
        let bytes = model(0);
        let source = case.source("ggml-My Mødel (v2).bin", &bytes);
        assert_eq!(case.import(&source).as_deref(), Ok("imported/My M del v2"));
        assert!(fs::read(&source).expect("original") == bytes);
        let contents = case.library.scan();
        assert_eq!(contents.installed.len(), 1);
        assert!(!contents.installed[0].english);
        assert!(fs::read(&contents.installed[0].file).expect("copy") == bytes);
        assert_eq!(case.import(&source).as_deref(), Ok("imported/My M del v2"));
        assert_eq!(case.library.scan().installed.len(), 1, "no duplicate");

        let other = case.folder.0.join("other");
        fs::create_dir(&other).expect("folder");
        let twin = other.join("My M del v2.bin");
        fs::write(&twin, model(7)).expect("twin");
        assert_eq!(case.import(&twin).as_deref(), Ok("imported/My M del v2 2"));
        assert!(!case.leftovers());

        case.library.delete("imported/My M del v2").expect("delete");
        assert!(source.exists());
        assert_eq!(case.library.scan().installed.len(), 1);
    }

    #[test]
    fn long_names_that_collide_all_stay_usable() {
        let case = Case::new(WORKS);
        let other = case.folder.0.join("other");
        fs::create_dir(&other).expect("folder");
        for (at, stem) in [
            "a long fine-tuned model name ".repeat(4),
            format!("com1.{}", "y".repeat(90)),
            format!("{} {}", "z".repeat(45), "z".repeat(45)),
        ]
        .iter()
        .enumerate()
        {
            let mut ids = Vec::new();
            for copy in 0..11 {
                let source = other.join(format!("{stem}.bin"));
                fs::write(&source, model(100 * at + copy)).expect("source");
                let id = case.import(&source).expect("imported");
                assert!(!ids.contains(&id), "{id}");
                assert_eq!(case.import(&source).as_ref(), Ok(&id), "no duplicate");
                ids.push(id);
            }
            assert!(ids[1].ends_with(" 2") && ids[10].ends_with(" 11"));
            let installed = case.library.scan().installed;
            assert_eq!(installed.len(), ids.len());
            for (copy, id) in ids.iter().enumerate() {
                let found = selected(&installed, id).expect("reappears");
                assert!(found.name.len() <= MAX_NAME);
                assert!(fs::read(&found.file).expect("copy") == model(100 * at + copy));
            }
            for (gone, id) in ids.iter().enumerate() {
                case.library.delete(id).expect("delete");
                let left = case.library.scan().installed;
                assert!(selected(&left, id).is_none());
                assert_eq!(left.len(), ids.len() - gone - 1);
            }
        }
    }

    #[test]
    fn bad_imports_leave_nothing_behind() {
        let case = Case::new("cat > /dev/null; exit 3");
        let rejected = case.import(&case.source("broken.bin", &model(0)));
        assert!(
            matches!(&rejected, Err(Failure::Error(e)) if e.contains("GGML")),
            "{rejected:?}"
        );
        let text = case.import(&case.source("notes.bin", b"just some text, not a model"));
        assert!(
            matches!(&text, Err(Failure::Error(e)) if e.contains("isn't")),
            "{text:?}"
        );
        assert!(matches!(
            case.import(&case.folder.0),
            Err(Failure::Error(_))
        ));
        assert!(matches!(
            case.import(&case.folder.0.join("missing.bin")),
            Err(Failure::Error(_))
        ));
        let source = case.source("fine.bin", &model(0));
        let full = case.library.import(
            &source,
            &case.engine,
            &Control::default(),
            &|_| Ok(10),
            &|_, _| {},
        );
        assert!(
            matches!(&full, Err(Failure::Error(e)) if e.contains("disk space")),
            "{full:?}"
        );
        let control = Control::default();
        control.cancel();
        let stopped = case.library.import(
            &source,
            &case.engine,
            &control,
            &|_| Ok(u64::MAX),
            &|_, _| {},
        );
        assert_eq!(stopped, Err(Failure::Cancelled));
        assert!(!case.leftovers());
        assert_eq!(case.library.scan(), Contents::default());
    }

    #[test]
    fn cancelling_stops_before_a_model_is_compared_or_kept() {
        let case = Case::new(WORKS);
        let bytes = model(0);
        case.import(&case.source("kept.bin", &bytes)).expect("kept");
        let before = case.library.scan();
        for (name, bytes) in [("same.bin", bytes), ("other.bin", model(1))] {
            let source = case.source(name, &bytes);
            let part = case.library.root.join(COPYING);
            let (sha, size) = case
                .library
                .copy(
                    &source,
                    &part,
                    &Control::default(),
                    &|_| Ok(u64::MAX),
                    &|_, _| {},
                )
                .expect("copied");
            let control = Control::default();
            control.cancel();
            let stopped = case.library.keep(&source, &part, &sha, size, &control);
            assert_eq!(stopped, Err(Failure::Cancelled));
            assert_eq!(case.library.scan(), before);
        }
    }

    #[test]
    fn clearing_removes_models_and_nothing_else() {
        let case = Case::new(WORKS);
        case.import(&case.source("mine.bin", &model(0)))
            .expect("import");
        let root = case.library.root.clone();
        let tiny = catalog::find("tiny").expect("tiny");
        fs::write(root.join(tiny.file), b"model").expect("model");
        fs::write(case.library.part(tiny), b"part").expect("part");
        fs::write(root.join("imported/recipe.txt"), b"soup").expect("text");
        case.library.clear().expect("clear");
        let left: Vec<_> = fs::read_dir(&root).expect("root").flatten().collect();
        assert_eq!(left.len(), 1, "{left:?}");
        assert!(root.join("imported/recipe.txt").exists());
        fs::remove_file(root.join("imported/recipe.txt")).expect("remove");
        case.library.clear().expect("clear");
        assert!(!root.exists());
        case.library.clear().expect("nothing to clear");
    }

    #[test]
    fn scans_find_parts_and_ignore_anything_unexpected() {
        let case = Case::new(WORKS);
        let root = case.library.root.clone();
        fs::create_dir_all(root.join(IMPORTED)).expect("folder");
        let tiny = catalog::find("tiny").expect("tiny");
        fs::write(case.library.part(tiny), [1; 500]).expect("part");
        fs::write(root.join("ggml-base.bin"), b"cut short").expect("damaged");
        fs::write(root.join("imported/notes.txt"), b"hi").expect("text");
        fs::write(root.join("imported/fake.bin"), b"not a model at all").expect("fake");
        let outside = case.source("outside.bin", &model(0));
        std::os::unix::fs::symlink(&outside, root.join("imported/link.bin")).expect("link");
        let contents = case.library.scan();
        assert!(contents.installed.is_empty());
        assert_eq!(contents.partial, BTreeMap::from([("tiny", 500)]));

        File::create(root.join(tiny.file))
            .and_then(|file| file.set_len(tiny.size))
            .expect("installed");
        let contents = case.library.scan();
        assert_eq!(contents.installed[0].id, "tiny");
        assert!(contents.partial.is_empty());
    }

    #[test]
    fn deleting_never_leaves_the_library() {
        let case = Case::new(WORKS);
        let outside = case.source("outside.bin", &model(0));
        case.import(&outside).expect("import");
        for id in [
            "../outside",
            "imported/../../outside",
            "imported/../outside",
            "/etc/passwd",
            "",
            "imported",
            "tiny",
        ] {
            case.library.delete(id).expect("nothing to delete");
            assert!(selected(&case.library.scan().installed, id).is_none());
        }
        assert!(outside.exists());
        assert_eq!(case.library.scan().installed.len(), 1);
        case.library.delete("imported/outside").expect("delete");
        assert!(case.library.scan().installed.is_empty() && outside.exists());
    }

    #[test]
    #[ignore = "downloads 60 MB from Hugging Face into WISPX_TEST_MODELS"]
    fn a_real_download_pauses_resumes_and_verifies() {
        let root = std::env::var_os("WISPX_TEST_MODELS").expect("WISPX_TEST_MODELS");
        let library = Library::at(root.into());
        let entry = catalog::find("base-english").expect("entry");
        let control = Control::default();
        let paused = library.download(entry, &control, &|_, done| {
            if done > entry.size / 3 {
                control.pause();
            }
        });
        assert_eq!(paused, Err(Failure::Paused));
        let kept = library.scan().partial["base-english"];
        assert!(kept > entry.size / 3 && kept < entry.size);
        let first = std::cell::Cell::new(None);
        let id = library.download(entry, &Control::default(), &|_, done| {
            first.set(first.get().or(Some(done)));
        });
        assert_eq!(id.as_deref(), Ok("base-english"));
        assert_eq!(first.get(), Some(kept), "resumed instead of restarting");
        assert!(selected(&library.scan().installed, "base-english").is_some());
    }

    #[test]
    fn names_are_safe_on_every_system() {
        let long = "x".repeat(60);
        for (raw, expected) in [
            (
                format!("con.{long}").as_str(),
                &*format!("Model con.{}", &long[..38]),
            ),
            ("nul .x", "Model nul .x"),
            (&format!("aux {}{long}", ".".repeat(60)), "Model aux"),
            ("../../evil", "evil"),
            ("a/b\\c:d", "a b c d"),
            ("con", "Model con"),
            ("com1.large", "Model com1.large"),
            ("...", ""),
            ("日本語", ""),
            ("--model", "--model"),
        ] {
            assert_eq!(tidy(raw), expected, "{raw}");
            assert_eq!(tidy(&tidy(raw)), tidy(raw));
            assert!(tidy(raw).len() <= MAX_NAME);
        }
        assert!(tidy(&"x y".repeat(100)).len() <= MAX_NAME);
    }
}
