use super::{
    fixture::{self, Fixture},
    host::{Activity, settings, window_settings},
    options::{Message, NotesTab, Options, Page, Section},
    theme,
    widget::Source,
};
use crate::{
    app::MessageKind,
    audio::recorder::Levels,
    listen::Stage,
    local::{self, catalog::RECOMMENDED},
    settings::{Mode, SettingsStore},
    stats::StatsStore,
};
use iced::{
    Element, Fill, Task, Theme,
    widget::{opaque, space, stack},
    window::{self, Screenshot},
};
use std::{
    cell::RefCell,
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    rc::Rc,
    time::Duration,
};

const STEPS: [&str; 23] = [
    "0-dictate-setup",
    "0-dictate-download",
    "0-dictate",
    "0-dictate-recording",
    "0-dictate-transcribing",
    "0-dictate-error",
    "1-transcription",
    "1-models",
    "1-models-download",
    "1-account",
    "1-account-revealed",
    "2-shortcut",
    "3-audio",
    "4-cleanup",
    "4-cleanup-cloud",
    "5-listen",
    "5-listen-live",
    "5-listen-highlights",
    "5-listen-notes",
    "6-history",
    "6-history-hover",
    "7-stats",
    "8-general",
];
const SETTLE: Duration = Duration::from_millis(600);

#[derive(Clone)]
enum Beat {
    Ignore,
    Shoot,
    Shot(Screenshot),
}

struct Tour {
    host: Fixture,
    options: Options,
    window: window::Id,
    theme: Option<Theme>,
    step: usize,
    dir: PathBuf,
    failure: Rc<RefCell<Option<io::Error>>>,
}
impl Tour {
    fn stage(&mut self) {
        fn go(options: &mut Options, host: &mut Fixture, page: Page) {
            let _ = options.update(Message::Navigate(page), host);
        }
        let Self { host, options, .. } = self;
        match STEPS[self.step] {
            "0-dictate-setup" => {
                fixture::install(&mut host.model.models, &[]);
                host.model.settings.value.model.clear();
                host.model.last = None;
                go(options, host, Page::Dictate);
            }
            "0-dictate-download" => {
                fixture::downloading(&mut host.model.models, local::Stage::Downloading);
            }
            "0-dictate" => {
                fixture::install(&mut host.model.models, &[RECOMMENDED.id]);
                host.model.settings.value.model = RECOMMENDED.id.into();
                host.model.last = Some(fixture::SPOKEN.into());
            }
            "0-dictate-recording" => host.model.activity = Activity::Recording(Levels::fixed(0.7)),
            "0-dictate-transcribing" => {
                host.model.activity = Activity::Transcribing;
                host.model.transcribing = 1;
            }
            "0-dictate-error" => {
                host.model.activity = Activity::Notice {
                    text: "Transcription failed".into(),
                    kind: MessageKind::Error,
                };
            }
            "1-transcription" => {
                host.model.activity = Activity::Idle;
                go(options, host, Page::Preferences);
                options.section = Section::Transcription;
            }
            "1-models" => {
                fixture::install(
                    &mut host.model.models,
                    &["base-english", "small", "imported/Studio"],
                );
                options.section = Section::Models;
            }
            "1-models-download" => {
                fixture::install(&mut host.model.models, &["base-english"]);
                fixture::downloading(&mut host.model.models, local::Stage::Downloading);
            }
            "1-account" => {
                host.model.settings.value.mode = Mode::Cloud;
                options.section = Section::Transcription;
                options.refresh(host);
                fixture::install(&mut host.model.models, &[RECOMMENDED.id]);
            }
            "1-account-revealed" => options.email_revealed = true,
            "2-shortcut" => {
                options.email_revealed = false;
                options.section = Section::Shortcuts;
            }
            "3-audio" => {
                host.model.settings.value.mode = Mode::Local;
                options.section = Section::Transcription;
                options.test_signal = Some(Source::Fixed(0.55));
            }
            "4-cleanup" => {
                options.test_signal = None;
                options.section = Section::Writing;
            }
            "4-cleanup-cloud" => host.model.settings.value.mode = Mode::Cloud,
            "5-listen" => {
                host.model.settings.value.mode = Mode::Local;
                go(options, host, Page::Listen);
            }
            "5-listen-live" => {
                host.listen = fixture::listening(Stage::Listening, 5);
                host.listen.local = true;
                host.listen.lines.retain(|line| !line.gap);
            }
            "5-listen-highlights" => {
                host.listen = fixture::highlights();
                options.notes_tab = NotesTab::Summary;
            }
            "5-listen-notes" => {
                host.listen = fixture::notes(fixture::summary());
                options.notes_tab = NotesTab::Summary;
            }
            "6-history" => go(options, host, Page::History),
            "6-history-hover" => {
                options.held = host
                    .model
                    .history
                    .value
                    .entries
                    .get(1)
                    .map(|entry| entry.at);
            }
            "7-stats" => {
                options.held = None;
                go(options, host, Page::Stats);
            }
            _ => {
                go(options, host, Page::Preferences);
                options.section = Section::App;
            }
        }
        options.sync(host);
    }
    fn settle() -> Task<Beat> {
        Task::future(async {
            async_io::Timer::after(SETTLE).await;
            Beat::Shoot
        })
    }
    fn update(&mut self, beat: Beat) -> Task<Beat> {
        match beat {
            Beat::Ignore => Task::none(),
            Beat::Shoot => window::screenshot(self.window).map(Beat::Shot),
            Beat::Shot(shot) => {
                let path = self.dir.join(format!("{}.png", STEPS[self.step]));
                if let Err(error) = save(&shot, &path) {
                    *self.failure.borrow_mut() = Some(error);
                    return iced::exit();
                }
                self.step += 1;
                if self.step == STEPS.len() {
                    return iced::exit();
                }
                self.stage();
                Self::settle()
            }
        }
    }
    fn view(&self, _: window::Id) -> Element<'_, Beat> {
        stack![
            self.options.view(&self.host).map(|_| Beat::Ignore),
            opaque(space().width(Fill).height(Fill))
        ]
        .into()
    }
}

pub(super) fn save(shot: &Screenshot, path: &Path) -> io::Result<()> {
    let mut encoder = png::Encoder::new(File::create(path)?, shot.size.width, shot.size.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&shot.rgba)?;
    Ok(())
}

pub fn run(dir: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(&dir)?;
    let theme = match std::env::var("WISPX_TOUR_THEME").as_deref() {
        Ok("light") => Some(Theme::Light),
        Ok("dark") => Some(Theme::Dark),
        _ => None,
    };
    let mut store = SettingsStore::at(std::env::temp_dir().join("wispx-tour-settings.json"));
    store.value = SettingsStore::load()?.value;
    store.value.save_history = true;
    store.value.mode = Mode::Local;
    let mut host = Fixture::new(store, StatsStore::load()?);
    let options = Options::new(&mut host);
    let boot = RefCell::new(Some((host, options, dir)));
    let failure = Rc::new(RefCell::new(None));
    let outcome = failure.clone();
    iced::daemon(
        move || {
            let (host, options, dir) = boot.take().expect("the tour boots once");
            let (window, opened) = window::open(window_settings(true));
            let mut tour = Tour {
                host,
                options,
                window,
                theme: theme.clone(),
                step: 0,
                dir,
                failure: failure.clone(),
            };
            tour.stage();
            (tour, opened.then(|_| Tour::settle()))
        },
        Tour::update,
        Tour::view,
    )
    .title(super::host::TITLE)
    .settings(settings())
    .theme(|tour: &Tour, _| tour.theme.clone())
    .style(|_, theme| theme::style(theme))
    .run()?;
    outcome.take().map_or(Ok(()), |error| Err(error.into()))
}
