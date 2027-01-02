use super::{
    host::{Activity, Command, Host, ListenAction, Model},
    listen::ListenPage,
    widget::Source,
};
use crate::{
    audio::{
        capture::{Device, Devices},
        recorder::Recorder,
    },
    hotkey::{Hotkey, listen_conflict},
    listen::{Stage, SummaryState},
    settings::Mode,
    transcribe::{
        auth,
        cleanup::{MAX_DICTIONARY_ENTRIES, normalize_dictionary},
    },
};
use iced::{
    Element, Rectangle, Task, Vector,
    advanced::widget::{
        Id, Operation, operate,
        operation::{self, Focusable, Outcome, Scrollable, scrollable::AbsoluteOffset},
    },
    widget::operation::{focus, focus_next, focus_previous, snap_to},
    widget::scrollable::RelativeOffset,
};
use std::time::Duration;

const VALIDATION: &str = "Use a modifier plus a key (like Ctrl + Shift + D), two modifiers, Right Ctrl or Right Alt alone, or an F key.";
const HISTORY_PAGE_SIZE: usize = 50;
const COPIED: Duration = Duration::from_millis(1200);
const LANGUAGES: [(&str, &str); 17] = [
    ("Auto-detect", ""),
    ("English", "en"),
    ("Spanish", "es"),
    ("French", "fr"),
    ("German", "de"),
    ("Italian", "it"),
    ("Portuguese", "pt"),
    ("Dutch", "nl"),
    ("Polish", "pl"),
    ("Russian", "ru"),
    ("Ukrainian", "uk"),
    ("Turkish", "tr"),
    ("Arabic", "ar"),
    ("Hindi", "hi"),
    ("Japanese", "ja"),
    ("Korean", "ko"),
    ("Chinese", "zh"),
];

#[cfg(windows)]
const DEFAULT_MICROPHONE: &str = "Windows default";
#[cfg(not(windows))]
const DEFAULT_MICROPHONE: &str = "System default";
#[cfg(windows)]
const DEFAULT_OUTPUT: &str = "Windows default output";
#[cfg(not(windows))]
const DEFAULT_OUTPUT: &str = "System default output";
#[cfg(windows)]
const MICROPHONE_ERROR: &str = "Couldn't open this microphone. Check its Windows settings.";
#[cfg(not(windows))]
const MICROPHONE_ERROR: &str =
    "Couldn't open this microphone. Check your sound settings and microphone permissions.";

pub const PAGE_SCROLL: Id = Id::new("page");
pub const SAFE_CHOICE: Id = Id::new("safe-choice");

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Page {
    Dictate,
    Listen,
    History,
    Stats,
    Preferences,
}
impl Page {
    pub const ALL: [Self; 5] = [
        Self::Dictate,
        Self::Listen,
        Self::History,
        Self::Stats,
        Self::Preferences,
    ];
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Section {
    Transcription,
    Models,
    Writing,
    Shortcuts,
    App,
}
impl Section {
    pub const ALL: [Self; 5] = [
        Self::Transcription,
        Self::Models,
        Self::Writing,
        Self::Shortcuts,
        Self::App,
    ];
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Target {
    Dictation,
    Listen,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Setting {
    Cleanup,
    CleanupContext,
    Sounds,
    LowerAudio,
    IdlePill,
    SaveHistory,
    ListenMicrophone,
    Startup,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Confirm {
    DiscardListen,
    CloseNotes,
    ClearHistory,
    ResetStats,
    DeleteModel,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Copied {
    Entry(i64),
    Last,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NotesTab {
    Summary,
    Transcript,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    Navigate(Page),
    OpenSection(Section),
    CyclePage { backwards: bool },
    MoveFocus { backwards: bool },
    Escape { captured: bool },
    Unfocused,
    Close,
    Tick,
    CheckAccount,
    ShowLicenses,
    ToggleEmail,
    Toggle(Setting),
    SelectMode(Mode),
    FindEngine,
    DownloadModel(&'static str),
    PauseDownload,
    CancelDownload(Option<&'static str>),
    ImportModel,
    UseModel(String),
    AskDeleteModel(String),
    ChangeShortcut(Target),
    ResetShortcut(Target),
    SelectMicrophone(usize),
    SelectLanguage(usize),
    TestMicrophone,
    CancelTranscribing,
    DictionaryInput(String),
    DictionaryAdd,
    DictionaryRemove(usize),
    SelectListenOutput(usize),
    SelectListenMicrophone(usize),
    StartListening,
    StopListening,
    SaveNotes,
    CopyNotes,
    NewSession,
    RetrySummary,
    ShowTab(NotesTab),
    ToggleRaw,
    Ask(Confirm),
    Dismiss,
    Confirm,
    SearchHistory(String),
    MoreHistory,
    Copy(Copied),
    CopyExpired(u64),
    DeleteEntry(i64),
}

#[derive(Default)]
pub struct Account {
    pub signed_in: bool,
    pub chatgpt: bool,
    pub email: Option<String>,
}
impl Account {
    fn load(mode: Mode) -> Self {
        if mode == Mode::Local {
            return Self::default();
        }
        let login = auth::login();
        Self {
            signed_in: login.is_some(),
            chatgpt: login.is_some_and(|login| login.mode == auth::AuthMode::ChatGpt),
            email: auth::email(),
        }
    }
}

#[derive(Default)]
pub struct Choices {
    pub names: Vec<String>,
    pub selected: usize,
    devices: Vec<Device>,
}
impl Choices {
    pub fn new(default: &str, mut devices: Vec<Device>, saved: &str) -> Self {
        let selected = if saved.is_empty() {
            0
        } else {
            devices
                .iter()
                .position(|device| device.id == saved)
                .unwrap_or_else(|| {
                    devices.push(Device {
                        id: saved.to_owned(),
                        name: format!("{saved} (not connected)"),
                    });
                    devices.len() - 1
                })
                + 1
        };
        Self {
            names: std::iter::once(default.to_owned())
                .chain(devices.iter().map(|device| device.name.clone()))
                .collect(),
            selected,
            devices,
        }
    }
    fn select(&mut self, index: usize) -> String {
        self.selected = index;
        index
            .checked_sub(1)
            .and_then(|index| self.devices.get(index))
            .map(|device| device.id.clone())
            .unwrap_or_default()
    }
}

pub struct Options {
    pub page: Page,
    pub section: Section,
    pub account: Account,
    pub email_revealed: bool,
    pub startup: bool,
    pub microphones: Vec<String>,
    pub microphone: usize,
    pub languages: Vec<String>,
    pub test_signal: Option<Source>,
    pub test_error: Option<&'static str>,
    pub capturing: Option<(Target, u64)>,
    pub shortcut_error: Option<(Target, String)>,
    pub error: Option<String>,
    pub dictionary_entry: String,
    pub outputs: Choices,
    pub listen_microphones: Choices,
    pub listen: ListenPage,
    pub listen_error: Option<String>,
    pub notes_tab: NotesTab,
    pub show_raw: bool,
    pub confirming: Option<Confirm>,
    pub deleting: Option<String>,
    pub busy: bool,
    pub history_query: String,
    pub history_limit: usize,
    pub history_error: Option<String>,
    pub stats_error: Option<String>,
    pub held: Option<i64>,
    pub copied: Option<Copied>,
    copies: u64,
}
impl Options {
    pub fn new(host: &mut impl Host) -> Self {
        let mut options = Self::with_account(host, Account::load(host.model().settings.value.mode));
        options.load_listen_devices(host);
        options.refresh(host);
        options
    }
    pub fn with_account(host: &impl Host, account: Account) -> Self {
        let devices = host.microphones();
        let saved = &host.model().settings.value.microphone;
        let microphone = devices
            .iter()
            .position(|device| device == saved)
            .or_else(|| {
                devices
                    .iter()
                    .position(|device| !saved.is_empty() && device.starts_with(saved.as_str()))
            })
            .map_or(0, |index| index + 1);
        Self {
            page: Page::Dictate,
            section: Section::Transcription,
            account,
            email_revealed: false,
            startup: host.startup(),
            microphones: std::iter::once(DEFAULT_MICROPHONE.to_owned())
                .chain(devices)
                .collect(),
            microphone,
            languages: LANGUAGES.map(|(name, _)| name.to_owned()).to_vec(),
            test_signal: None,
            test_error: None,
            capturing: None,
            shortcut_error: None,
            error: None,
            dictionary_entry: String::new(),
            outputs: Choices::new(DEFAULT_OUTPUT, Vec::new(), ""),
            listen_microphones: Choices::new(DEFAULT_MICROPHONE, Vec::new(), ""),
            listen: host.listen_page(),
            listen_error: None,
            notes_tab: NotesTab::Summary,
            show_raw: false,
            confirming: None,
            deleting: None,
            busy: host.busy(),
            history_query: String::new(),
            history_limit: HISTORY_PAGE_SIZE,
            history_error: None,
            stats_error: None,
            held: None,
            copied: None,
            copies: 0,
        }
    }
    pub fn language(&self, model: &Model) -> usize {
        let saved = &model.settings.value.language;
        LANGUAGES
            .iter()
            .position(|(_, code)| code == saved)
            .unwrap_or_default()
    }
    pub fn view<'a>(&'a self, host: &'a impl Host) -> Element<'a, Message> {
        super::view::view(self, host.model(), host.desktop_shortcut())
    }
    pub fn refresh(&mut self, host: &mut impl Host) {
        self.account = Account::load(host.model().settings.value.mode);
        self.startup = host.startup();
        self.busy = host.busy();
        host.model_mut().models.refresh();
        prune(host);
    }
    pub fn ready(&self, model: &Model) -> bool {
        match model.settings.value.mode {
            Mode::Local => model.models.whisper(&model.settings.value).is_some(),
            Mode::Cloud => self.account.signed_in,
        }
    }
    pub fn sync(&mut self, host: &impl Host) {
        self.busy = host.busy();
        let listen = host.listen_page();
        let changed = listen.stage != self.listen.stage;
        self.listen = listen;
        if !changed {
            return;
        }
        self.listen_error = None;
        if matches!(
            self.confirming,
            Some(Confirm::DiscardListen | Confirm::CloseNotes)
        ) {
            self.confirming = None;
        }
        match self.listen.stage {
            Stage::Notes => {
                self.notes_tab = NotesTab::Summary;
                self.show_raw = false;
            }
            Stage::Setup => self.load_listen_devices(host),
            _ => {}
        }
    }
    pub fn ticking(&self) -> bool {
        self.listen.stage == Stage::Listening
    }
    pub fn command(&mut self, command: Command, host: &mut impl Host) {
        match command {
            Command::Captured { generation, key } => self.captured(generation, key, host),
            Command::ListenError(error) => {
                self.sync(host);
                self.listen_error = Some(error);
            }
            Command::CopyFailed(what) => {
                if self.copied == Some(what) {
                    self.copied = None;
                }
            }
            Command::Open(_) | Command::Quit => {}
        }
    }
    pub fn cleanup(&mut self, host: &mut impl Host) {
        host.model_mut().test = None;
        self.cancel_capture(host);
    }
    pub fn test_source(&self, model: &Model) -> Option<Source> {
        self.test_signal.clone().or_else(|| {
            model
                .test
                .as_ref()
                .map(|test| Source::Live(test.levels.clone()))
        })
    }
    fn cancel_capture(&mut self, host: &mut impl Host) {
        if self.capturing.take().is_some() {
            host.cancel_capture();
        }
    }
    fn save(&mut self, host: &mut impl Host) {
        match host.model_mut().settings.save() {
            Ok(()) => {
                self.error = None;
                host.settings_changed();
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }
    fn load_listen_devices(&mut self, host: &impl Host) {
        let (devices, error) = match host.listen_devices() {
            Ok(devices) => (devices, None),
            Err(error) => (Devices::default(), Some(error.0)),
        };
        let settings = &host.model().settings.value;
        self.outputs = Choices::new(DEFAULT_OUTPUT, devices.outputs, &settings.listen_output);
        self.listen_microphones = Choices::new(
            DEFAULT_MICROPHONE,
            devices.microphones,
            &settings.listen_microphone,
        );
        self.listen_error = error;
    }
    fn captured(&mut self, generation: u64, key: Option<Hotkey>, host: &mut impl Host) {
        let Some((target, _)) = self
            .capturing
            .filter(|(_, expected)| *expected == generation)
        else {
            return;
        };
        self.cancel_capture(host);
        let Some(key) = key else {
            return;
        };
        let settings = &mut host.model_mut().settings.value;
        let rejected = match target {
            Target::Listen => listen_conflict(&settings.hotkey, &key).map(str::to_owned),
            Target::Dictation if !key.is_valid() => Some(VALIDATION.to_owned()),
            Target::Dictation => listen_conflict(&key, &settings.listen_hotkey).map(|_| {
                format!(
                    "That would clash with the Listen shortcut ({}). Change that first.",
                    settings.listen_hotkey
                )
            }),
        };
        if let Some(reason) = rejected {
            self.shortcut_error = Some((target, reason));
            return;
        }
        match target {
            Target::Dictation => settings.hotkey = key,
            Target::Listen => settings.listen_hotkey = key,
        }
        self.save(host);
    }
    fn change_shortcut(&mut self, target: Target, host: &mut impl Host) {
        if host.desktop_shortcut().is_some() {
            host.configure_shortcut();
        } else if self.capturing.is_some() {
            self.cancel_capture(host);
        } else {
            self.shortcut_error = None;
            self.capturing = Some((target, host.begin_capture()));
        }
    }
    fn toggle_test(&mut self, host: &mut impl Host) {
        self.test_error = None;
        if host.model_mut().test.take().is_some() {
            return;
        }
        if host.dictating() {
            self.test_error = Some("Finish dictating or listening before testing your microphone.");
        } else {
            match Recorder::start(&host.model().settings.value.microphone) {
                Ok(recorder) => host.model_mut().test = Some(recorder),
                Err(_) => self.test_error = Some(MICROPHONE_ERROR),
            }
        }
    }
    fn toggle(&mut self, setting: Setting, host: &mut impl Host) {
        let settings = &mut host.model_mut().settings.value;
        let value = match setting {
            Setting::Cleanup => &mut settings.cleanup,
            Setting::CleanupContext => &mut settings.cleanup_context,
            Setting::Sounds => &mut settings.sounds,
            Setting::LowerAudio => &mut settings.lower_audio,
            Setting::IdlePill => &mut settings.idle_pill,
            Setting::SaveHistory => &mut settings.save_history,
            Setting::ListenMicrophone => &mut settings.listen_include_microphone,
            Setting::Startup => {
                match host.set_startup(!self.startup) {
                    Ok(()) => {
                        self.startup = !self.startup;
                        self.save(host);
                    }
                    Err(error) => self.error = Some(error),
                }
                return;
            }
        };
        *value = !*value;
        self.save(host);
    }
    fn navigate(&mut self, page: Page, host: &mut impl Host) -> Task<Message> {
        if page == self.page {
            return Task::none();
        }
        self.page = page;
        self.cleanup(host);
        self.confirming = None;
        self.history_limit = HISTORY_PAGE_SIZE;
        prune(host);
        if page == Page::Listen && self.listen.stage == Stage::Setup {
            self.load_listen_devices(host);
        }
        snap_to(PAGE_SCROLL, RelativeOffset::START)
    }
    fn notes_text(&self) -> String {
        let Some(notes) = &self.listen.notes else {
            return String::new();
        };
        match (self.notes_tab, self.show_raw) {
            (NotesTab::Summary, _) => notes.summary_text.clone(),
            (NotesTab::Transcript, true) => notes.raw.clone(),
            (NotesTab::Transcript, false) => notes.transcript.clone(),
        }
    }
    pub fn can_copy_notes(&self) -> bool {
        self.notes_tab == NotesTab::Transcript
            || self
                .listen
                .notes
                .as_ref()
                .is_some_and(|notes| matches!(notes.summary, SummaryState::Ready(_)))
    }
    fn confirm(&mut self, host: &mut impl Host) {
        match self.confirming.take() {
            Some(Confirm::DiscardListen) => host.listen_action(ListenAction::Discard),
            Some(Confirm::CloseNotes) => host.listen_action(ListenAction::NewSession),
            Some(Confirm::ClearHistory) => match host.model_mut().history.clear() {
                Ok(()) => {
                    self.history_error = None;
                    self.history_query.clear();
                    self.history_limit = HISTORY_PAGE_SIZE;
                    self.copied = None;
                }
                Err(error) => {
                    self.history_error = Some(format!("Couldn't clear history: {error}"));
                }
            },
            Some(Confirm::DeleteModel) => self.delete_model(host),
            Some(Confirm::ResetStats) => {
                self.stats_error = host
                    .model_mut()
                    .stats
                    .reset()
                    .err()
                    .map(|error| format!("Couldn't reset statistics: {error}"));
            }
            None => {}
        }
    }
    fn select_mode(&mut self, mode: Mode, host: &mut impl Host) {
        if host.busy() || host.model().settings.value.mode == mode {
            return;
        }
        host.model_mut().settings.value.mode = mode;
        host.model_mut().activity = Activity::Idle;
        self.email_revealed = false;
        self.account = Account::load(mode);
        self.save(host);
    }
    fn delete_model(&mut self, host: &mut impl Host) {
        let Some(id) = self.deleting.take().filter(|_| !host.busy()) else {
            return;
        };
        let model = host.model_mut();
        model.models.delete(&id);
        let kept = &model.models.contents.installed;
        if model.settings.value.model == id && !kept.iter().any(|found| found.id == id) {
            model.settings.value.model = kept
                .first()
                .map_or_else(String::new, |found| found.id.clone());
            self.save(host);
        }
    }
    fn copy(&mut self, what: Copied, host: &mut impl Host) -> Task<Message> {
        let text = match what {
            Copied::Entry(at) => host.model().history.get(at).map(|entry| entry.text.clone()),
            Copied::Last => host.model().last.clone(),
        };
        let Some(text) = text.filter(|text| !text.is_empty()) else {
            return Task::none();
        };
        self.copied = Some(what);
        self.copies += 1;
        host.copy_text(what, text);
        let copy = self.copies;
        Task::future(async move {
            async_io::Timer::after(COPIED).await;
            Message::CopyExpired(copy)
        })
    }
    pub fn update(&mut self, message: Message, host: &mut impl Host) -> Task<Message> {
        match message {
            Message::Navigate(page) => return self.navigate(page, host),
            Message::OpenSection(section) => {
                let navigated = self.navigate(Page::Preferences, host);
                if section != self.section {
                    self.cleanup(host);
                    self.confirming = None;
                    self.section = section;
                    return snap_to(PAGE_SCROLL, RelativeOffset::START);
                }
                return navigated;
            }
            Message::CyclePage { backwards } => {
                let count = Page::ALL.len();
                let step = if backwards { count - 1 } else { 1 };
                return self.navigate(Page::ALL[(self.page as usize + step) % count], host);
            }
            Message::MoveFocus { backwards } => {
                let moved = if backwards {
                    focus_previous()
                } else {
                    focus_next()
                };
                return moved
                    .chain(operate(Wrap {
                        backwards,
                        focused: false,
                    }))
                    .chain(operate(Reveal::default()));
            }
            Message::Escape { captured } => {
                if self.capturing.is_some() {
                    self.cancel_capture(host);
                } else if self.page == Page::History && !self.history_query.is_empty() {
                    self.history_query.clear();
                    self.history_limit = HISTORY_PAGE_SIZE;
                } else if !captured && self.confirming.take().is_none() {
                    return Task::done(Message::Close);
                }
            }
            Message::Unfocused => self.cleanup(host),
            Message::Close | Message::Tick => {}
            Message::CheckAccount => {
                self.account = Account::load(host.model().settings.value.mode);
                let activity = &mut host.model_mut().activity;
                if matches!(activity, Activity::Notice { .. }) {
                    *activity = Activity::Idle;
                }
            }
            Message::ShowLicenses => self.error = host.show_licenses().err(),
            Message::ToggleEmail => self.email_revealed = !self.email_revealed,
            Message::Toggle(setting) => self.toggle(setting, host),
            Message::SelectMode(mode) => self.select_mode(mode, host),
            Message::FindEngine => host.model_mut().models.look_for_engine(),
            Message::DownloadModel(id) => host.model_mut().models.download(id),
            Message::PauseDownload => host.model().models.pause(),
            Message::CancelDownload(id) => host.model_mut().models.cancel(id),
            Message::ImportModel => host.model_mut().models.pick(),
            Message::UseModel(id) => {
                if !host.busy() {
                    host.model_mut().settings.value.model = id;
                    self.save(host);
                }
            }
            Message::AskDeleteModel(id) => {
                if !host.busy() {
                    self.deleting = Some(id);
                    return self.ask(Confirm::DeleteModel);
                }
            }
            Message::ChangeShortcut(target) => self.change_shortcut(target, host),
            Message::ResetShortcut(target) => {
                self.cancel_capture(host);
                self.shortcut_error = None;
                let settings = &mut host.model_mut().settings.value;
                match target {
                    Target::Dictation => settings.hotkey = Hotkey::default(),
                    Target::Listen => settings.listen_hotkey = Hotkey::listen_default(),
                }
                self.save(host);
            }
            Message::SelectMicrophone(index) => {
                host.model_mut().test = None;
                self.microphone = index;
                host.model_mut().settings.value.microphone = if index == 0 {
                    String::new()
                } else {
                    self.microphones[index].clone()
                };
                self.save(host);
            }
            Message::SelectLanguage(index) => {
                host.model_mut().settings.value.language = LANGUAGES[index].1.to_owned();
                self.save(host);
            }
            Message::TestMicrophone => self.toggle_test(host),
            Message::CancelTranscribing => host.cancel_transcribing(),
            Message::DictionaryInput(entry) => self.dictionary_entry = entry,
            Message::DictionaryAdd => {
                let dictionary = &mut host.model_mut().settings.value.dictionary;
                if self.dictionary_entry.trim().is_empty()
                    || dictionary.len() >= MAX_DICTIONARY_ENTRIES
                {
                    return Task::none();
                }
                *dictionary = normalize_dictionary(
                    dictionary
                        .iter()
                        .map(String::as_str)
                        .chain(std::iter::once(self.dictionary_entry.as_str())),
                );
                self.dictionary_entry.clear();
                self.save(host);
            }
            Message::DictionaryRemove(index) => {
                let dictionary = &mut host.model_mut().settings.value.dictionary;
                if index < dictionary.len() {
                    dictionary.remove(index);
                    self.save(host);
                }
            }
            Message::SelectListenOutput(index) => {
                let id = self.outputs.select(index);
                host.model_mut().settings.value.listen_output = id;
                self.save(host);
            }
            Message::SelectListenMicrophone(index) => {
                let id = self.listen_microphones.select(index);
                host.model_mut().settings.value.listen_microphone = id;
                self.save(host);
            }
            Message::StartListening => {
                host.model_mut().test = None;
                self.listen_error = None;
                host.listen_action(ListenAction::Start);
            }
            Message::StopListening => host.listen_action(ListenAction::Stop),
            Message::SaveNotes => host.listen_action(ListenAction::Save),
            Message::CopyNotes => host.listen_action(ListenAction::Copy(self.notes_text())),
            Message::RetrySummary => host.listen_action(ListenAction::RetrySummary),
            Message::NewSession => {
                if self.listen.notes.as_ref().is_some_and(|n| n.unsaved()) {
                    return self.ask(Confirm::CloseNotes);
                }
                host.listen_action(ListenAction::NewSession);
            }
            Message::ShowTab(tab) => self.notes_tab = tab,
            Message::ToggleRaw => self.show_raw = !self.show_raw,
            Message::Ask(confirm) => return self.ask(confirm),
            Message::Dismiss => self.confirming = None,
            Message::Confirm => self.confirm(host),
            Message::SearchHistory(query) => {
                self.history_query = query;
                self.history_limit = HISTORY_PAGE_SIZE;
                self.confirming = None;
            }
            Message::MoreHistory => {
                self.history_limit = self.history_limit.saturating_add(HISTORY_PAGE_SIZE);
            }
            Message::Copy(what) => return self.copy(what, host),
            Message::CopyExpired(copy) => {
                if copy == self.copies {
                    self.copied = None;
                }
            }
            Message::DeleteEntry(at) => match host.model_mut().history.remove(at) {
                Ok(_) => {
                    self.history_error = None;
                    if self.copied == Some(Copied::Entry(at)) {
                        self.copied = None;
                    }
                }
                Err(error) => {
                    self.history_error = Some(format!("Couldn't remove transcript: {error}"));
                }
            },
        }
        Task::none()
    }
    fn ask(&mut self, confirm: Confirm) -> Task<Message> {
        self.confirming = Some(confirm);
        focus(SAFE_CHOICE)
    }
}

fn prune(host: &mut impl Host) {
    if let Err(error) = host.model_mut().history.prune() {
        eprintln!("History: {error}");
    }
}

struct Wrap {
    backwards: bool,
    focused: bool,
}
impl<T: Send + 'static> Operation<T> for Wrap {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
        operate(self);
    }
    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        self.focused |= state.is_focused();
    }
    fn finish(&self) -> Outcome<T> {
        if self.focused {
            Outcome::None
        } else if self.backwards {
            Outcome::Chain(Box::new(operation::focusable::focus_previous()))
        } else {
            Outcome::Chain(Box::new(operation::focusable::focus_next()))
        }
    }
}

#[derive(Default)]
struct Reveal {
    entering: Option<(Id, Rectangle, Vector)>,
    viewport: Option<(Id, Rectangle, Vector)>,
    shift: Option<(Id, f32)>,
}
impl<T: Send + 'static> Operation<T> for Reveal {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
        let outer = self.viewport.clone();
        if let Some(entered) = self.entering.take() {
            self.viewport = Some(entered);
        }
        operate(self);
        self.viewport = outer;
    }
    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        _: Rectangle,
        translation: Vector,
        _: &mut dyn Scrollable,
    ) {
        self.entering = id.map(|id| (id.clone(), bounds, translation));
    }
    fn focusable(&mut self, _: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        const MARGIN: f32 = 24.0;
        if !state.is_focused() {
            return;
        }
        if let Some((id, view, translation)) = &self.viewport {
            let above = bounds.y - translation.y - MARGIN - view.y;
            let below = above + bounds.height + MARGIN * 2.0 - view.height;
            let shift = if above < 0.0 {
                above
            } else {
                below.clamp(0.0, above)
            };
            self.shift = (shift != 0.0).then(|| (id.clone(), shift));
        }
    }
    fn finish(&self) -> Outcome<T> {
        self.shift.as_ref().map_or(Outcome::None, |(id, y)| {
            Outcome::Chain(Box::new(operation::scrollable::scroll_by(
                id.clone(),
                AbsoluteOffset { x: 0.0, y: *y },
            )))
        })
    }
}
