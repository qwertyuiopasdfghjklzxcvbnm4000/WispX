use super::{
    fixture::{self, Fixture},
    host::{Activity, App, Command, DesktopShortcut, Host, ListenAction, Signal, window_event},
    listen::ListenPage,
    options::{Account, Confirm, Copied, Message, NotesTab, Options, Page, Section, Setting},
    theme::{FONTS, SANS, style},
    tour::save,
    view,
    widget::{Renderer, Theme},
};
use crate::{
    app::{MessageKind, Pill},
    audio::recorder::Levels,
    listen::{Stage, SummaryState},
    local::{EngineState, Problem, Stage as Step},
    settings::{Mode, SettingsStore},
    stats::StatsStore,
};
use iced::{
    Color, Event, Point, Rectangle, Size, Task,
    advanced::{
        clipboard,
        graphics::text::font_system,
        renderer::{self, Headless},
        widget::{
            Id, Operation,
            operation::{Focusable, Outcome},
        },
    },
    futures::{FutureExt, StreamExt},
    keyboard::{self, Key, Modifiers, key::Named},
    mouse,
    window::{self, Screenshot},
};
use iced_runtime::{Action, UserInterface, user_interface::Cache};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

fn directory() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    std::env::temp_dir().join(format!(
        "wispx-ui-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

const BAR: f32 = 60.0;

struct Bench {
    host: Fixture,
    options: Options,
    cache: Cache,
    renderer: Renderer,
    cursor: mouse::Cursor,
    size: Size,
    theme: Theme,
    closed: bool,
    directory: PathBuf,
}
impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}
impl Bench {
    fn new(page: Page, width: f32, height: f32) -> Self {
        for font in FONTS {
            font_system()
                .write()
                .expect("font system")
                .load_font(font.into());
        }
        let directory = directory();
        let mut host = Fixture::new(
            SettingsStore::at(directory.join("settings.json")),
            StatsStore::at(directory.join("stats.json")),
        );
        host.model.settings.value.model = "small".into();
        fixture::install(&mut host.model.models, &["small"]);
        let account = Account {
            signed_in: true,
            chatgpt: true,
            email: Some("ada.lovelace@example.com".into()),
        };
        let mut options = Options::with_account(&host, account);
        options.page = page;
        let mut bench = Self {
            host,
            options,
            cache: Cache::default(),
            renderer: async_io::block_on(<Renderer as Headless>::new(SANS, 15.into(), None))
                .expect("software renderer"),
            cursor: mouse::Cursor::Unavailable,
            size: Size::new(width, height),
            theme: Theme::Light,
            closed: false,
            directory,
        };
        bench.settle();
        bench
    }
    fn cloud(mut self) -> Self {
        self.host.model.settings.value.mode = Mode::Cloud;
        self
    }
    fn settle(&mut self) {
        let now = Instant::now();
        for at in [now, now + Duration::from_secs(2)] {
            self.send(vec![Event::Window(window::Event::RedrawRequested(at))]);
        }
    }
    fn send(&mut self, events: Vec<Event>) {
        let mut messages = Vec::new();
        let mut ui = UserInterface::build(
            self.options.view(&self.host),
            self.size,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );
        for event in events {
            let (_, statuses) = ui.update(
                std::slice::from_ref(&event),
                self.cursor,
                &mut self.renderer,
                &mut clipboard::Null,
                &mut messages,
            );
            messages.extend(window_event(event, statuses[0], window::Id::unique()));
        }
        self.cache = ui.into_cache();
        for message in messages {
            self.message(message);
        }
    }
    fn message(&mut self, message: Message) {
        self.closed |= message == Message::Close;
        let task = self.options.update(message, &mut self.host);
        self.options.sync(&self.host);
        self.perform(task);
    }
    fn perform(&mut self, task: Task<Message>) {
        let Some(mut actions) = iced_runtime::task::into_stream(task) else {
            return;
        };
        let mut ready = || {
            let yielded = actions.next().now_or_never();
            yielded.or_else(|| actions.next().now_or_never()).flatten()
        };
        while let Some(action) = ready() {
            match action {
                Action::Output(message) => self.message(message),
                Action::Widget(operation) => self.operate(operation),
                _ => {}
            }
        }
    }
    fn operate(&mut self, operation: Box<dyn Operation>) {
        let mut ui = UserInterface::build(
            self.options.view(&self.host),
            self.size,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );
        let mut next = Some(operation);
        while let Some(mut operation) = next.take() {
            ui.operate(&self.renderer, operation.as_mut());
            if let Outcome::Chain(chained) = operation.finish() {
                next = Some(chained);
            }
        }
        self.cache = ui.into_cache();
    }
    fn press(&mut self, key: Named, modifiers: Modifiers) {
        let key = Key::Named(key);
        self.send(vec![Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers,
            text: None,
            repeat: false,
        })]);
    }
    fn key(&mut self, key: Named) {
        self.press(key, Modifiers::empty());
    }
    fn tab(&mut self) {
        self.key(Named::Tab);
    }
    fn stage(&mut self, page: ListenPage) {
        self.host.listen = page;
        self.options.sync(&self.host);
    }
    fn seen(&mut self) -> Seen {
        let mut ui = UserInterface::build(
            self.options.view(&self.host),
            self.size,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );
        let mut seen = Seen::default();
        ui.operate(&self.renderer, &mut seen);
        self.cache = ui.into_cache();
        seen
    }
    fn activate(&mut self, most: usize, done: impl Fn(&Self) -> bool, what: &str) {
        for _ in 0..most {
            self.tab();
            let (_, bounds) = self.seen().focused.expect("Tab always lands somewhere");
            if bounds.y < BAR {
                continue;
            }
            self.key(Named::Space);
            if done(self) {
                return;
            }
        }
        panic!("{what} isn't reachable with Tab and Space");
    }
    fn asked(&self, action: &ListenAction) -> bool {
        self.host.actions.contains(action)
    }
    fn shoot(&mut self, path: &Path) {
        self.settle();
        let mut ui = UserInterface::build(
            self.options.view(&self.host),
            self.size,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );
        let style = style(&self.theme);
        ui.update(
            &[Event::Window(window::Event::RedrawRequested(
                Instant::now() + Duration::from_secs(2),
            ))],
            self.cursor,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut Vec::new(),
        );
        ui.draw(
            &mut self.renderer,
            &self.theme,
            &renderer::Style {
                text_color: style.text_color,
            },
            self.cursor,
        );
        self.cache = ui.into_cache();
        let size = Size::new(self.size.width as u32, self.size.height as u32);
        let pixels = self.renderer.screenshot(size, 1.0, style.background_color);
        save(&Screenshot::new(pixels, size, 1.0), path).expect("screenshot");
    }
    fn raster(&mut self, region: Rectangle) -> Vec<[u8; 4]> {
        let path = self.directory.join("raster.png");
        std::fs::create_dir_all(&self.directory).expect("directory");
        self.shoot(&path);
        let file = std::io::BufReader::new(std::fs::File::open(path).expect("raster"));
        let mut reader = png::Decoder::new(file).read_info().expect("raster");
        let mut pixels = vec![0; reader.output_buffer_size().expect("raster")];
        reader.next_frame(&mut pixels).expect("raster");
        let width = self.size.width as usize;
        let (left, right) = (region.x as usize, (region.x + region.width) as usize);
        (region.y as usize..(region.y + region.height) as usize)
            .flat_map(|y| (left..right).map(move |x| (y * width + x) * 4))
            .map(|at| [pixels[at], pixels[at + 1], pixels[at + 2], pixels[at + 3]])
            .collect()
    }
    fn focus(&mut self, id: &'static str) -> Rectangle {
        let id = Id::new(id);
        for _ in 0..40 {
            self.tab();
            if let Some((Some(focused), bounds)) = self.seen().focused
                && focused == id
            {
                return bounds;
            }
        }
        panic!("{id:?} isn't reachable with Tab");
    }
    fn pixels(&mut self) -> Vec<u8> {
        let path = self.directory.join("shot.png");
        std::fs::create_dir_all(&self.directory).expect("directory");
        self.shoot(&path);
        std::fs::read(path).expect("screenshot")
    }
}

#[derive(Default)]
struct Seen {
    texts: Vec<(String, Rectangle)>,
    focused: Option<(Option<Id>, Rectangle)>,
    stops: usize,
}
impl Operation for Seen {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }
    fn text(&mut self, _: Option<&Id>, bounds: Rectangle, text: &str) {
        self.texts.push((text.to_owned(), bounds));
    }
    fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        self.stops += 1;
        if state.is_focused() {
            self.focused = Some((id.cloned(), bounds));
        }
    }
}
impl Seen {
    fn at(&self, text: &str) -> Point {
        self.texts
            .iter()
            .find(|(seen, _)| seen.contains(text))
            .unwrap_or_else(|| panic!("{text:?} isn't on the page"))
            .1
            .center()
    }
    fn shows(&self, text: &str) -> bool {
        self.texts.iter().any(|(seen, _)| seen.contains(text))
    }
}

#[test]
fn listen_is_usable_from_the_keyboard() {
    let mut bench = Bench::new(Page::Listen, 980.0, 700.0);
    bench.activate(8, |b| b.asked(&ListenAction::Start), "Start");

    bench.stage(fixture::listening(Stage::Listening, 3));
    bench.activate(10, |b| b.asked(&ListenAction::Stop), "Stop");
    bench.activate(
        8,
        |b| b.options.confirming == Some(Confirm::DiscardListen),
        "Discard",
    );
    bench.key(Named::Space);
    assert_eq!(bench.options.confirming, None, "the safe choice has focus");
    assert!(!bench.asked(&ListenAction::Discard));
    bench.message(Message::Ask(Confirm::DiscardListen));
    bench.tab();
    bench.key(Named::Enter);
    assert!(bench.asked(&ListenAction::Discard));

    bench.stage(fixture::notes(fixture::summary()));
    let notes = Id::new("notes");
    while bench
        .seen()
        .focused
        .is_none_or(|(id, _)| id != Some(notes.clone()))
    {
        bench.tab();
    }
    bench.key(Named::ArrowRight);
    assert_eq!(bench.options.notes_tab, NotesTab::Transcript);
    bench.key(Named::ArrowLeft);
    assert_eq!(bench.options.notes_tab, NotesTab::Summary);
    bench.key(Named::ArrowRight);
    bench.key(Named::Space);
    assert_eq!(bench.options.notes_tab, NotesTab::Transcript);
    bench.activate(4, |b| b.options.show_raw, "Show original");
    bench.activate(5, |b| b.asked(&ListenAction::Save), "Save");
    for _ in 0..10 {
        bench.press(Named::Tab, Modifiers::SHIFT);
        if bench
            .seen()
            .focused
            .is_some_and(|(id, _)| id == Some(notes.clone()))
        {
            break;
        }
    }
    bench.key(Named::ArrowLeft);
    assert_eq!(
        bench.options.notes_tab,
        NotesTab::Summary,
        "the tabs are reachable backwards"
    );

    bench.stage(fixture::notes(SummaryState::Failed("No connection".into())));
    bench.activate(8, |b| b.asked(&ListenAction::RetrySummary), "Try again");

    bench.stage(fixture::notes(SummaryState::NoTranscript("Nothing".into())));
    bench.activate(8, |b| b.asked(&ListenAction::NewSession), "New session");
    assert_eq!(bench.options.confirming, None);

    bench.host.actions.clear();
    bench.stage(fixture::notes(fixture::summary()));
    bench.activate(
        10,
        |b| b.options.confirming == Some(Confirm::CloseNotes),
        "New session",
    );
    assert!(!bench.asked(&ListenAction::NewSession), "unsaved notes ask");
    bench.tab();
    bench.key(Named::Space);
    assert!(bench.asked(&ListenAction::NewSession));
}

#[test]
fn history_escape_hover_copy_and_delete_work() {
    let mut bench = Bench::new(Page::History, 980.0, 700.0);
    bench.message(Message::SearchHistory("minimal".into()));
    assert!(bench.seen().shows("Keep the fix minimal"));
    assert!(!bench.seen().shows("git rebase"));
    bench.key(Named::Escape);
    assert_eq!(bench.options.history_query, "");
    assert!(!bench.closed);
    bench.key(Named::Escape);
    assert!(bench.closed);

    let resting = bench.pixels();
    let row = bench.seen().at("Keep the fix minimal");
    bench.cursor = mouse::Cursor::Available(row);
    bench.settle();
    assert_ne!(bench.pixels(), resting, "hovering covers the row");
    bench.send(vec![
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    ]);
    let first = bench.host.model.history.value.entries[0].clone();
    assert_eq!(bench.options.copied, Some(Copied::Entry(first.at)));
    assert_eq!(
        bench.host.copies,
        [(Copied::Entry(first.at), first.text.clone())]
    );
    bench.options.command(
        Command::CopyFailed(Copied::Entry(first.at)),
        &mut bench.host,
    );
    assert_eq!(bench.options.copied, None);

    bench.cursor = mouse::Cursor::Unavailable;
    bench.host.copies.clear();
    bench.activate(8, |b| !b.host.copies.is_empty(), "a transcript");
    let count = bench.host.model.history.value.entries.len();
    bench.key(Named::Delete);
    assert_eq!(bench.host.model.history.value.entries.len(), count - 1);
    assert!(!bench.seen().shows("Keep the fix minimal"));
}

#[test]
fn every_page_is_reachable_and_focus_stays_in_view() {
    let mut bench = Bench::new(Page::Dictate, 760.0, 540.0);
    for page in [
        Page::Listen,
        Page::History,
        Page::Stats,
        Page::Preferences,
        Page::Dictate,
    ] {
        bench.press(Named::Tab, Modifiers::CTRL);
        assert_eq!(bench.options.page, page);
    }
    bench.press(Named::Tab, Modifiers::CTRL | Modifiers::SHIFT);
    assert_eq!(bench.options.page, Page::Preferences);
    bench.message(Message::Navigate(Page::Dictate));
    bench.tab();
    bench.key(Named::ArrowRight);
    assert_eq!(
        bench.options.page,
        Page::Listen,
        "arrows move between pages"
    );

    for section in Section::ALL {
        bench.message(Message::OpenSection(section));
        let stops = bench.seen().stops;
        for _ in 0..stops {
            bench.tab();
            assert!(bench.seen().focused.is_some(), "{section:?}");
        }
        bench.tab();
    }
}

#[test]
fn a_select_opens_and_chooses_from_the_keyboard() {
    let mut bench = Bench::new(Page::Preferences, 980.0, 700.0);
    bench.message(Message::OpenSection(Section::Transcription));
    let language = Id::new("language");
    for _ in 0..12 {
        bench.tab();
        if bench
            .seen()
            .focused
            .is_some_and(|(id, _)| id == Some(language.clone()))
        {
            break;
        }
    }
    bench.key(Named::Enter);
    bench.key(Named::ArrowDown);
    bench.key(Named::ArrowDown);
    bench.key(Named::Escape);
    assert!(!bench.closed, "Escape closes only the list");
    assert_eq!(bench.host.model.settings.value.language, "");
    bench.key(Named::Enter);
    bench.key(Named::ArrowDown);
    bench.key(Named::ArrowDown);
    bench.key(Named::Enter);
    assert_eq!(bench.host.model.settings.value.language, "es");
    bench.key(Named::ArrowDown);
    bench.key(Named::End);
    bench.key(Named::Enter);
    assert_eq!(bench.host.model.settings.value.language, "zh");
}

#[test]
fn the_email_is_masked_until_asked_for() {
    let mut bench = Bench::new(Page::Preferences, 980.0, 700.0).cloud();
    bench.message(Message::OpenSection(Section::Transcription));
    assert!(!bench.seen().shows("ada.lovelace"));
    let masked = bench.pixels();
    bench.message(Message::ToggleEmail);
    bench.settle();
    bench.settle();
    assert_ne!(bench.pixels(), masked);
}

#[test]
fn preferences_persist_and_disabled_ones_cannot_be_changed() {
    let mut bench = Bench::new(Page::Preferences, 980.0, 700.0);
    bench.message(Message::OpenSection(Section::Writing));
    bench.message(Message::Toggle(Setting::Cleanup));
    assert!(!bench.host.model.settings.value.cleanup);
    let saved = SettingsStore::at(bench.directory.join("settings.json"));
    assert!(!saved.value.cleanup);
    let at = bench.seen().at("Use nearby text");
    bench.cursor = mouse::Cursor::Available(at);
    bench.send(vec![
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    ]);
    assert!(bench.host.model.settings.value.cleanup_context);

    bench.message(Message::DictionaryInput("  WispX ".into()));
    bench.message(Message::DictionaryAdd);
    bench.message(Message::DictionaryInput("WispX".into()));
    bench.message(Message::DictionaryAdd);
    assert_eq!(bench.host.model.settings.value.dictionary, ["WispX"]);
    bench.message(Message::DictionaryRemove(0));
    assert!(bench.host.model.settings.value.dictionary.is_empty());
}

#[test]
fn history_pages_and_filters() {
    let mut bench = Bench::new(Page::History, 980.0, 700.0);
    bench.options.history_limit = 2;
    let (days, more) = view::days(&bench.options, &bench.host.model);
    assert_eq!(days.iter().map(|day| day.entries.len()).sum::<usize>(), 2);
    assert!(more);
    bench.message(Message::MoreHistory);
    let (days, more) = view::days(&bench.options, &bench.host.model);
    assert_eq!(days.iter().map(|day| day.entries.len()).sum::<usize>(), 5);
    assert!(!more);
    bench.message(Message::SearchHistory("nothing like this".into()));
    assert!(view::days(&bench.options, &bench.host.model).0.is_empty());
    bench.message(Message::SearchHistory(String::new()));
    bench.message(Message::Ask(Confirm::ClearHistory));
    bench.message(Message::Confirm);
    assert!(bench.host.model.history.value.entries.is_empty());
}

#[test]
fn pills_become_dictation_states() {
    let mut bench = Bench::new(Page::Dictate, 980.0, 700.0);
    let model = bench.host.model_mut();
    model.dictated(&Pill::Recording(Levels::default()), 0);
    model.dictated(&Pill::Locked, 0);
    assert!(matches!(model.activity, Activity::HandsFree(_)));
    model.dictated(&Pill::Transcribing, 1);
    model.dictated(
        &Pill::message("Copied. Press Ctrl + V", MessageKind::Info, 1.0),
        0,
    );
    assert!(matches!(model.activity, Activity::Notice { .. }));
    model.dictated(&Pill::Done, 0);
    assert!(matches!(model.activity, Activity::Done));
    model.dictated(&Pill::message("Failed", MessageKind::Error, 1.0), 0);
    assert!(matches!(model.activity, Activity::Notice { .. }));
}

#[test]
fn local_transcriptions_can_be_cancelled_from_the_keyboard_until_the_last_one_ends() {
    let mut bench = Bench::new(Page::Dictate, 980.0, 700.0);
    assert!(!bench.seen().shows("Cancel"));
    bench.host.model.dictated(&Pill::Transcribing, 2);
    assert!(bench.seen().shows("Cancel all"));
    for pill in [
        Pill::Done,
        Pill::Idle,
        Pill::message("Copied", MessageKind::Info, 1.0),
    ] {
        bench.host.model.dictated(&pill, 1);
        let seen = bench.seen();
        assert!(seen.shows("Writing it down.") && seen.shows("Cancel"));
        assert!(!seen.shows("Cancel all"));
    }
    bench.activate(8, |b| b.host.cancelled == 1, "Cancel");
    bench
        .host
        .model
        .dictated(&Pill::Recording(Levels::default()), 1);
    assert!(!bench.seen().shows("Writing it down."));
    bench.host.model.dictated(&Pill::Idle, 0);
    assert!(bench.seen().shows("Ready when you are."));

    let mut bench = bench.cloud();
    bench.host.model.dictated(&Pill::Transcribing, 1);
    let seen = bench.seen();
    assert!(seen.shows("Writing it down.") && !seen.shows("Cancel"));
}

#[test]
fn a_new_install_can_download_its_model_from_the_first_page() {
    let mut bench = Bench::new(Page::Dictate, 980.0, 700.0);
    bench.host.model.settings.value.model.clear();
    fixture::install(&mut bench.host.model.models, &[]);
    assert!(bench.seen().shows("One download to go."));
    assert!(bench.seen().shows("Needs a speech model"));
    bench.activate(8, |b| b.host.model.models.job.is_some(), "Download");
    let job = bench.host.model.models.job.as_ref().expect("a download");
    assert_eq!(job.entry.map(|entry| entry.id), Some("small"));
    assert!(bench.seen().shows("Getting your model."));
    bench.key(Named::Space);
    let job = bench.host.model.models.job.as_ref();
    assert!(
        job.is_some_and(|job| job.stopping()),
        "focus moves on to Pause"
    );

    bench.host.model.models.job = None;
    let partial = &mut bench.host.model.models.contents.partial;
    partial.insert("turbo", 300_000_000);
    let seen = bench.seen();
    assert!(seen.shows("300 MB of 574 MB for Large Turbo"));
    bench.host.model.models.problem = Some(Problem {
        id: Some("turbo"),
        text: "The connection dropped".into(),
    });
    assert!(bench.seen().shows("The connection dropped."));
    assert!(bench.seen().shows("Resume download"));
    assert!(bench.seen().shows("Download stopped"));
    bench.host.model.models.problem = Some(Problem {
        id: None,
        text: "That isn't a whisper.cpp speech model".into(),
    });
    let seen = bench.seen();
    assert!(seen.shows("Import stopped") && !seen.shows("Download stopped"));
    bench.host.model.models.engine = EngineState::Missing;
    assert!(bench.seen().shows("whisper-cli is on your PATH"));
    bench.activate(
        8,
        |b| matches!(b.host.model.models.engine, EngineState::Looking),
        "Look again",
    );
}

#[test]
fn models_can_be_chosen_and_deleted_but_not_while_busy() {
    let mut bench = Bench::new(Page::Preferences, 980.0, 2000.0);
    bench.message(Message::OpenSection(Section::Models));
    fixture::install(
        &mut bench.host.model.models,
        &["tiny", "small", "imported/Studio"],
    );
    assert!(bench.seen().shows("Studio fine-tune"));
    let chosen = |bench: &Bench| bench.host.model.settings.value.model.clone();

    bench.host.busy = true;
    bench.message(Message::UseModel("tiny".into()));
    bench.message(Message::AskDeleteModel("small".into()));
    bench.message(Message::SelectMode(Mode::Cloud));
    assert_eq!(chosen(&bench), "small");
    assert_eq!(bench.options.confirming, None);
    assert_eq!(bench.host.model.settings.value.mode, Mode::Local);
    assert!(bench.seen().shows("Finish the recording"));

    bench.host.busy = false;
    bench.message(Message::Tick);
    bench.activate(12, |b| chosen(b) == "tiny", "Use this");
    let saved = SettingsStore::at(bench.directory.join("settings.json"));
    assert_eq!(saved.value.model, "tiny");

    bench.message(Message::AskDeleteModel("tiny".into()));
    bench.key(Named::Space);
    assert_eq!(bench.options.confirming, None, "the safe choice has focus");
    assert_eq!(chosen(&bench), "tiny");
    bench.message(Message::AskDeleteModel("tiny".into()));
    bench.host.busy = true;
    bench.message(Message::Confirm);
    assert_eq!(chosen(&bench), "tiny", "busy by the time it was confirmed");
    bench.host.busy = false;
    bench.message(Message::AskDeleteModel("tiny".into()));
    bench.message(Message::Confirm);
    assert_eq!(chosen(&bench), "", "nothing else is really installed");
}

#[test]
fn local_mode_never_shows_an_account_and_says_what_needs_the_cloud() {
    let mut bench = Bench::new(Page::Preferences, 980.0, 900.0);
    bench.message(Message::OpenSection(Section::Transcription));
    let seen = bench.seen();
    assert!(seen.shows("Speech model") && !seen.shows("ChatGPT account"));
    bench.message(Message::OpenSection(Section::Writing));
    assert!(bench.seen().shows("Clean-up and nearby text need ChatGPT"));
    bench.message(Message::DictionaryInput("WispX".into()));
    bench.message(Message::DictionaryAdd);
    assert_eq!(bench.host.model.settings.value.dictionary, ["WispX"]);

    bench.message(Message::Navigate(Page::Listen));
    bench.activate(8, |b| b.asked(&ListenAction::Start), "Start");
    bench.stage(fixture::highlights());
    let seen = bench.seen();
    assert!(seen.shows("Key moments") && seen.shows("Copy highlights"));
    assert!(seen.shows("Quoted word for word"));
    bench.stage(ListenPage::default());
    bench.host.model.settings.value.model.clear();
    bench.host.actions.clear();
    assert!(bench.seen().shows("Listen needs a speech model"));
    bench.message(Message::Navigate(Page::Dictate));
    assert!(bench.seen().shows("Pick a speech model."));
}

#[test]
fn a_cloud_summary_cannot_be_retried_from_local_mode() {
    let mut bench = Bench::new(Page::Listen, 980.0, 700.0);
    let mut page = fixture::notes(SummaryState::Failed("No connection".into()));
    page.can_retry = false;
    bench.stage(page);
    let at = bench.seen().at("Try again");
    bench.cursor = mouse::Cursor::Available(at);
    bench.send(vec![
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    ]);
    assert!(!bench.asked(&ListenAction::RetrySummary));
    assert!(bench.seen().shows("This session used ChatGPT"));
}

#[test]
fn a_finished_download_is_used_only_when_nothing_was_chosen() {
    let mut bench = Bench::new(Page::Dictate, 980.0, 700.0);
    fixture::install(&mut bench.host.model.models, &["tiny", "small"]);
    assert_eq!(bench.host.model.installed("tiny"), "Tiny");
    assert_eq!(bench.host.model.settings.value.model, "small");
    bench.host.model.settings.value.model = "gone".into();
    bench.host.model.installed("tiny");
    assert_eq!(bench.host.model.settings.value.model, "tiny");
}

#[test]
fn checking_again_clears_a_stale_notice() {
    let mut bench = Bench::new(Page::Dictate, 980.0, 700.0);
    bench.host.model.activity = Activity::Notice {
        text: "Transcription failed".into(),
        kind: MessageKind::Error,
    };
    assert!(bench.seen().shows("Transcription failed."));
    bench.message(Message::CheckAccount);
    assert!(!bench.seen().shows("Transcription failed."));
    assert!(matches!(bench.host.model.activity, Activity::Idle));
}

#[test]
fn a_long_notice_pushes_its_detail_down_instead_of_covering_it() {
    let mut bench = Bench::new(Page::Dictate, 760.0, 540.0);
    bench.host.model.activity = Activity::Notice {
        text: "The server sent an unusually long explanation of what went wrong with this recording and what it would like you to do about it before you try again".into(),
        kind: MessageKind::Error,
    };
    let seen = bench.seen();
    let bounds = |text: &str| {
        seen.texts
            .iter()
            .find(|(seen, _)| seen.contains(text))
            .expect("on the page")
            .1
    };
    let (headline, detail) = (bounds("unusually long"), bounds("Hold the keys to try"));
    assert!(headline.height > 66.0, "the notice wraps");
    assert!(headline.y + headline.height <= detail.y);
}

#[test]
fn a_hidden_delete_button_ignores_presses() {
    let mut bench = Bench::new(Page::History, 980.0, 700.0);
    let count = bench.host.model.history.value.entries.len();
    let row = bench
        .seen()
        .texts
        .iter()
        .find(|(text, _)| text.contains("Keep the fix minimal"))
        .expect("a transcript")
        .1;
    let delete = Point::new(row.x + row.width - 28.0, row.center_y());
    let click = || {
        vec![
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ]
    };
    bench.cursor = mouse::Cursor::Available(delete);
    bench.send(click());
    assert_eq!(bench.host.model.history.value.entries.len(), count);
    bench.settle();
    bench.send(click());
    assert_eq!(bench.host.model.history.value.entries.len(), count - 1);
}

#[test]
fn long_select_labels_stay_between_the_edge_and_the_chevron() {
    let mut bench = Bench::new(Page::Preferences, 980.0, 700.0);
    bench.message(Message::OpenSection(Section::Transcription));
    bench.options.microphones = vec!["M".repeat(200)];
    bench.options.microphone = 0;
    let bounds = bench.focus("microphone");
    let edge = Rectangle {
        x: bounds.x + bounds.width - 41.0,
        width: 40.0,
        ..bounds
    };
    let start = Rectangle {
        x: bounds.x + 12.0,
        width: 24.0,
        ..bounds
    };
    let long = (bench.raster(edge), bench.raster(start));
    bench.options.microphones = vec![String::new()];
    assert!(bench.raster(edge) == long.0, "the chevron stays clear");
    assert!(
        bench.raster(start) != long.1,
        "the label starts at the edge"
    );
}

#[test]
fn a_select_without_options_is_inert() {
    let mut bench = Bench::new(Page::Preferences, 980.0, 700.0);
    bench.message(Message::OpenSection(Section::Transcription));
    bench.options.microphones = Vec::new();
    let bounds = bench.focus("microphone");
    for key in [Named::Enter, Named::ArrowDown, Named::End, Named::Enter] {
        bench.key(key);
    }
    bench.cursor = mouse::Cursor::Available(bounds.center());
    bench.send(vec![
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: -3.0 },
        }),
    ]);
    assert_eq!(bench.host.model.settings.value.microphone, "");
}

#[test]
fn a_window_closed_by_the_desktop_can_open_again() {
    let bench = Bench::new(Page::Dictate, 980.0, 700.0);
    let host = Fixture::new(
        SettingsStore::at(bench.directory.join("settings.json")),
        StatsStore::at(bench.directory.join("stats.json")),
    );
    let options = Options::with_account(&host, Account::default());
    let id = window::Id::unique();
    let mut app = App::new(host);
    app.open = Some((id, options));
    app.ready = true;
    let _ = app.update(Signal::Closed(window::Id::unique()));
    assert!(app.open.is_some(), "another window's close is ignored");
    let _ = app.update(Signal::Closed(id));
    assert!(app.open.is_none());
    app.host.model.send(Command::Open(None));
    let _ = app.update(Signal::Expired);
    assert!(app.open.is_some_and(|(open, _)| open != id));
}

#[test]
fn the_desktop_theme_is_kept_without_a_window_and_waited_for_at_startup() {
    let bench = Bench::new(Page::Dictate, 980.0, 700.0);
    let mut app = App::new(Fixture::new(
        SettingsStore::at(bench.directory.join("settings.json")),
        StatsStore::at(bench.directory.join("stats.json")),
    ));
    app.host.model.send(Command::Open(None));
    let _ = app.update(Signal::Expired);
    assert!(app.open.is_none(), "the first window waits for its theme");
    let _ = app.update(Signal::Theme(Some(Theme::Dark)));
    let (first, _) = app.open.take().expect("opened once the theme is known");
    assert_eq!(app.theme(first), Some(Theme::Dark));

    let _ = app.update(Signal::Theme(None));
    app.host.model.send(Command::Open(None));
    let _ = app.update(Signal::Expired);
    let (second, _) = app.open.as_ref().expect("reopened");
    assert!(*second != first);
    assert_eq!(app.theme(*second), Some(Theme::Dark));
    let _ = app.update(Signal::Closed(*second));
    let _ = app.update(Signal::Theme(Some(Theme::Light)));
    assert_eq!(app.theme(window::Id::unique()), Some(Theme::Light));

    let mut silent = App::new(app.host);
    silent.host.model.send(Command::Open(None));
    let _ = silent.update(Signal::Theme(None));
    assert!(silent.open.is_some(), "no answer doesn't keep it closed");
    assert_eq!(silent.theme, None);
}

#[test]
fn saving_disables_another_save() {
    let mut bench = Bench::new(Page::Listen, 980.0, 700.0);
    let mut page = fixture::notes(fixture::summary());
    page.saving = true;
    bench.stage(page);
    let save = bench.seen().at("Saving…");
    bench.cursor = mouse::Cursor::Available(save);
    bench.send(vec![
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    ]);
    assert!(!bench.asked(&ListenAction::Save));
}

#[test]
#[ignore = "writes screenshots to WISPX_UI_SHOTS"]
fn screenshots() {
    let directory = std::env::var_os("WISPX_UI_SHOTS").expect("WISPX_UI_SHOTS");
    let directory = Path::new(&directory);
    std::fs::create_dir_all(directory).expect("directory");
    std::thread::scope(|scope| {
        for (theme, name) in [(Theme::Dark, "dark"), (Theme::Light, "light")] {
            for (width, height) in [(980.0, 700.0), (760.0, 540.0), (980.0, 1400.0)] {
                let theme = theme.clone();
                scope.spawn(move || review(directory, theme, name, width, height));
            }
        }
    });
}

fn desktop(bound: bool) -> DesktopShortcut {
    if bound {
        return DesktopShortcut {
            bound,
            keys: vec!["Ctrl".into(), "Meta".into(), "D".into()],
            hint: "Hold to talk · Ctrl+Meta+Space for hands-free · Ctrl+Meta+Backspace cancels. Your desktop owns these keys; Change… opens its shortcut settings.".into(),
            listen: vec!["Ctrl".into(), "Shift".into(), "F8".into()],
            listen_hint: "Press to start listening, again to stop and write notes.".into(),
            listen_trigger: "Ctrl+Shift+F8".into(),
        };
    }
    let waiting = vec!["Waiting for your desktop…".to_owned()];
    let hint = "Confirm WispX's shortcuts in your desktop's dialog.".to_owned();
    DesktopShortcut {
        bound,
        keys: waiting.clone(),
        hint: hint.clone(),
        listen: waiting,
        listen_hint: hint,
        listen_trigger: String::new(),
    }
}

fn review(directory: &Path, theme: Theme, name: &str, width: f32, height: f32) {
    let mut bench = Bench::new(Page::Listen, width, height);
    bench.theme = theme;
    let shot = |bench: &mut Bench, state: &str| {
        bench.shoot(&directory.join(format!("{name}-{width}x{height}-{state}.png")));
    };
    shot(&mut bench, "local-listen-setup");
    bench.stage(fixture::highlights());
    shot(&mut bench, "local-listen-highlights");
    bench.stage(ListenPage::default());
    bench.message(Message::Navigate(Page::Dictate));
    shot(&mut bench, "local-dictate");
    for (pending, state) in [(1, "cancel"), (2, "cancel-all")] {
        bench.host.model.dictated(&Pill::Transcribing, pending);
        shot(&mut bench, &format!("local-dictate-{state}"));
    }
    bench.host.model.dictated(&Pill::Idle, 0);
    for section in [Section::Transcription, Section::Models, Section::Writing] {
        bench.message(Message::OpenSection(section));
        shot(&mut bench, &format!("local-{section:?}"));
    }
    fixture::install(
        &mut bench.host.model.models,
        &["tiny", "small", "imported/Studio"],
    );
    let models = &mut bench.host.model.models;
    models.contents.partial.insert("turbo", 212_000_000);
    models.problem = Some(Problem {
        id: Some("turbo"),
        text: "The connection dropped. What you have so far is kept".into(),
    });
    bench.message(Message::OpenSection(Section::Models));
    shot(&mut bench, "local-models-paused");
    bench.message(Message::AskDeleteModel("tiny".into()));
    shot(&mut bench, "local-models-delete");
    bench.message(Message::Dismiss);
    bench.host.busy = true;
    bench.message(Message::Tick);
    shot(&mut bench, "local-models-busy");
    bench.message(Message::OpenSection(Section::Transcription));
    shot(&mut bench, "local-transcription-busy");
    bench.host.busy = false;
    bench.host.model.settings.value.model.clear();
    fixture::install(&mut bench.host.model.models, &[]);
    bench.message(Message::Navigate(Page::Dictate));
    shot(&mut bench, "local-dictate-setup");
    bench.message(Message::Navigate(Page::Listen));
    shot(&mut bench, "local-listen-no-model");
    bench.host.model.models.problem = Some(Problem {
        id: None,
        text: "That isn't a whisper.cpp speech model. Pick a .bin file in GGML format".into(),
    });
    bench.message(Message::Navigate(Page::Dictate));
    shot(&mut bench, "local-dictate-import-failed");
    for (step, name) in [(Step::Downloading, "download"), (Step::Checking, "check")] {
        fixture::downloading(&mut bench.host.model.models, step);
        bench.message(Message::Navigate(Page::Dictate));
        shot(&mut bench, &format!("local-dictate-{name}"));
        bench.message(Message::OpenSection(Section::Models));
        shot(&mut bench, &format!("local-models-{name}"));
    }
    fixture::install(&mut bench.host.model.models, &[]);
    bench.host.model.models.engine = EngineState::Missing;
    shot(&mut bench, "local-models-no-engine");
    bench.message(Message::Navigate(Page::Dictate));
    shot(&mut bench, "local-dictate-no-engine");
    bench.message(Message::Navigate(Page::Listen));
    let mut bench = bench.cloud();
    shot(&mut bench, "listen-1-setup");
    bench.message(Message::Toggle(Setting::ListenMicrophone));
    shot(&mut bench, "listen-1-setup-microphone");
    bench.stage(fixture::listening(Stage::Listening, 0));
    shot(&mut bench, "listen-2-waiting");
    let mut live = fixture::listening(Stage::Listening, 24);
    live.status = "Transcription is behind: 5 parts waiting. If the queue fills, the gap is marked in your notes.".into();
    bench.stage(live);
    shot(&mut bench, "listen-3-live");
    for (stage, state) in [
        (Stage::Finishing, "listen-4-finishing"),
        (Stage::Formatting, "listen-5-formatting"),
        (Stage::Summarizing, "listen-6-summarizing"),
    ] {
        bench.stage(fixture::listening(stage, 3));
        shot(&mut bench, state);
    }
    bench.stage(fixture::notes(fixture::summary()));
    shot(&mut bench, "listen-7-summary");
    bench.message(Message::ShowTab(NotesTab::Transcript));
    shot(&mut bench, "listen-8-transcript");
    bench.message(Message::ShowTab(NotesTab::Summary));
    bench.message(Message::NewSession);
    shot(&mut bench, "listen-9-unsaved");
    for (summary, state) in [
        (SummaryState::Pending, "listen-10-pending"),
        (
            SummaryState::Failed("No connection to ChatGPT".into()),
            "listen-11-failed",
        ),
        (SummaryState::NoSpeech, "listen-12-no-speech"),
        (
            SummaryState::NoTranscript("No audio parts could be transcribed.".into()),
            "listen-13-no-transcript",
        ),
    ] {
        bench.message(Message::Dismiss);
        bench.stage(fixture::notes(summary));
        shot(&mut bench, state);
    }
    bench.message(Message::Navigate(Page::Dictate));
    shot(&mut bench, "dictate-empty");
    bench.host.model.last = Some(fixture::SPOKEN.into());
    for (activity, state) in [
        (Activity::Idle, "dictate-idle"),
        (Activity::Recording(Levels::fixed(0.7)), "dictate-recording"),
        (
            Activity::HandsFree(Levels::fixed(0.5)),
            "dictate-hands-free",
        ),
        (Activity::Transcribing, "dictate-transcribing"),
        (Activity::Done, "dictate-done"),
        (
            Activity::Notice {
                text: "Transcription failed".into(),
                kind: MessageKind::Error,
            },
            "dictate-error",
        ),
    ] {
        bench.host.model.activity = activity;
        shot(&mut bench, state);
    }
    bench.host.model.activity = Activity::Idle;
    bench.options.account = Account::default();
    shot(&mut bench, "dictate-signed-out");
    bench.options.account.signed_in = true;
    bench.options.account.chatgpt = true;
    bench.message(Message::Navigate(Page::Stats));
    shot(&mut bench, "stats-empty");
    bench.message(Message::Navigate(Page::History));
    shot(&mut bench, "history");
    bench.message(Message::SearchHistory("nothing".into()));
    shot(&mut bench, "history-no-matches");
    bench.message(Message::Ask(Confirm::ClearHistory));
    bench.message(Message::Confirm);
    shot(&mut bench, "history-empty");
    bench.host.model.settings.value.dictionary =
        vec!["WispX".into(), "src/platform/linux/context.rs".into()];
    for section in Section::ALL {
        bench.message(Message::OpenSection(section));
        shot(&mut bench, &format!("preferences-{section:?}"));
    }
    bench.tab();
    bench.tab();
    shot(&mut bench, "preferences-focus");
    bench.message(Message::OpenSection(Section::Transcription));
    for _ in 0..20 {
        bench.tab();
        if bench
            .seen()
            .focused
            .is_some_and(|(id, _)| id == Some(Id::new("language")))
        {
            break;
        }
    }
    bench.key(Named::Enter);
    shot(&mut bench, "preferences-select-open");
    bench.key(Named::Escape);
    for (bound, state) in [(true, "desktop-bound"), (false, "desktop-waiting")] {
        bench.host.desktop = Some(desktop(bound));
        bench.message(Message::Navigate(Page::Dictate));
        shot(&mut bench, &format!("dictate-{state}"));
        bench.message(Message::OpenSection(Section::Shortcuts));
        shot(&mut bench, &format!("preferences-{state}"));
    }
}

#[test]
fn colors_keep_text_readable() {
    for theme in [Theme::Light, Theme::Dark] {
        let t = super::theme::tokens(&theme);
        let pairs: [(&str, Color, Color); 9] = [
            ("ink", t.ink, t.ground),
            ("muted on ground", t.muted, t.ground),
            ("muted on surface", t.muted, t.surface),
            ("muted on sunken", t.muted, t.sunken),
            ("primary", t.on_accent, t.accent),
            ("accent", t.accent, t.surface),
            ("live", t.live, t.live_soft),
            ("warn", t.warn, t.warn_soft),
            ("warn on ground", t.warn, t.ground),
        ];
        for (name, text, ground) in pairs {
            assert!(
                text.relative_contrast(ground) >= 4.5,
                "{name}: {}",
                text.relative_contrast(ground)
            );
        }
    }
}
