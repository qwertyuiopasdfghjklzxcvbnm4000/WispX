use super::{
    listen::ListenPage,
    options::{Copied, Message, Options, Page},
    theme,
};
use crate::{
    app::{MessageKind, Pill},
    audio::{
        capture::{self, CaptureError, Devices},
        recorder::{self, Levels, Recorder},
    },
    history::HistoryStore,
    hotkey::Hotkey,
    listen::Listen,
    local::Models,
    settings::SettingsStore,
    stats::StatsStore,
};
use iced::{
    Element, Event, Subscription, Task, Theme, event,
    futures::{StreamExt, channel::mpsc::UnboundedReceiver, stream},
    keyboard::{self, Key, key::Named},
    widget::space,
    window,
};
use std::{
    cell::RefCell,
    time::{Duration, Instant},
};

pub const TITLE: &str = "WispX";
#[cfg(target_os = "linux")]
const THEME_PATIENCE: Duration = Duration::from_millis(250);

#[derive(Clone)]
pub struct DesktopShortcut {
    pub bound: bool,
    pub keys: Vec<String>,
    pub hint: String,
    pub listen: Vec<String>,
    pub listen_hint: String,
    pub listen_trigger: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ListenAction {
    Start,
    Stop,
    Discard,
    Save,
    Copy(String),
    NewSession,
    RetrySummary,
}

pub enum Command {
    Open(Option<Page>),
    Captured {
        generation: u64,
        key: Option<Hotkey>,
    },
    ListenError(String),
    CopyFailed(Copied),
    Quit,
}

#[derive(Clone, Default)]
pub enum Activity {
    #[default]
    Idle,
    Recording(Levels),
    HandsFree(Levels),
    Transcribing,
    Done,
    Notice {
        text: String,
        kind: MessageKind,
    },
}

pub struct Model {
    pub settings: SettingsStore,
    pub stats: StatsStore,
    pub history: HistoryStore,
    pub listen: Listen,
    pub models: Models,
    pub activity: Activity,
    pub transcribing: usize,
    pub last: Option<String>,
    pub test: Option<Recorder>,
    commands: Vec<Command>,
}
impl Model {
    pub fn new(
        settings: SettingsStore,
        stats: StatsStore,
        history: HistoryStore,
        listen: Listen,
        models: Models,
    ) -> Self {
        Self {
            settings,
            stats,
            history,
            listen,
            models,
            activity: Activity::default(),
            transcribing: 0,
            last: None,
            test: None,
            commands: Vec::new(),
        }
    }
    pub fn installed(&mut self, id: &str) -> String {
        if self.models.selected(&self.settings.value).is_none() {
            self.settings.value.model = id.to_owned();
            if let Err(error) = self.settings.save() {
                eprintln!("Settings: {error}");
            }
        }
        self.models
            .contents
            .installed
            .iter()
            .find(|model| model.id == id)
            .map_or_else(|| "Your model".into(), |model| model.name.clone())
    }
    pub fn send(&mut self, command: Command) {
        self.commands.push(command);
    }
    pub fn dictated(&mut self, pill: &Pill, transcribing: usize) {
        self.transcribing = transcribing;
        self.activity = match pill {
            Pill::Idle | Pill::Done | Pill::Message { .. } if transcribing > 0 => {
                Activity::Transcribing
            }
            Pill::Idle | Pill::Listening(_) => Activity::Idle,
            Pill::Recording(levels) => Activity::Recording(levels.clone()),
            Pill::Locked => match std::mem::take(&mut self.activity) {
                Activity::Recording(levels) => Activity::HandsFree(levels),
                activity => activity,
            },
            Pill::Transcribing => Activity::Transcribing,
            Pill::Done => Activity::Done,
            Pill::Message { text, kind, .. } => Activity::Notice {
                text: text.clone(),
                kind: *kind,
            },
        };
    }
}

pub trait Host: 'static {
    type Event: Send + 'static;
    fn model(&self) -> &Model;
    fn model_mut(&mut self) -> &mut Model;
    fn event(&mut self, event: Self::Event);
    fn deadline(&self) -> Option<Instant>;
    fn expire(&mut self, now: Instant);
    fn begin_capture(&mut self) -> u64;
    fn cancel_capture(&mut self);
    fn dictating(&self) -> bool;
    fn busy(&self) -> bool;
    fn startup(&self) -> bool;
    fn set_startup(&mut self, enabled: bool) -> Result<(), String>;
    fn settings_changed(&mut self);
    fn desktop_shortcut(&self) -> Option<DesktopShortcut> {
        None
    }
    fn configure_shortcut(&mut self) {}
    fn microphones(&self) -> Vec<String> {
        recorder::input_devices().unwrap_or_default()
    }
    fn listen_devices(&self) -> Result<Devices, CaptureError> {
        capture::devices()
    }
    fn listen_page(&self) -> ListenPage {
        ListenPage::of(&self.model().listen, self.model().settings.value.mode)
    }
    fn listen_action(&mut self, action: ListenAction);
    fn cancel_transcribing(&mut self);
    fn copy_text(&mut self, what: Copied, text: String);
    fn show_licenses(&self) -> Result<(), String> {
        crate::licenses::show()
    }
}

pub(super) enum Signal<E> {
    Host(E),
    Expired,
    Closed(window::Id),
    Theme(Option<Theme>),
    Ui(Message),
}

pub(super) struct App<H: Host> {
    pub(super) host: H,
    pub(super) open: Option<(window::Id, Options)>,
    pub(super) theme: Option<Theme>,
    pub(super) ready: bool,
}
impl<H: Host> App<H> {
    pub(super) fn new(host: H) -> Self {
        Self {
            host,
            open: None,
            theme: None,
            ready: false,
        }
    }
    pub(super) fn update(&mut self, signal: Signal<H::Event>) -> Task<Signal<H::Event>> {
        let mut tasks = Vec::new();
        match signal {
            Signal::Host(event) => self.host.event(event),
            Signal::Expired => self.host.expire(Instant::now()),
            Signal::Closed(id) => {
                if let Some((_, mut options)) = self.open.take_if(|(open, _)| *open == id) {
                    options.cleanup(&mut self.host);
                }
            }
            Signal::Theme(theme) => {
                self.ready = true;
                self.theme = theme.or(self.theme.take());
            }
            Signal::Ui(Message::Close) => tasks.push(self.close()),
            Signal::Ui(message) => {
                if let Some((_, options)) = &mut self.open {
                    tasks.push(options.update(message, &mut self.host).map(Signal::Ui));
                }
            }
        }
        tasks.push(self.commands());
        if let Some((_, options)) = &mut self.open {
            options.sync(&self.host);
        }
        Task::batch(tasks)
    }
    fn commands(&mut self) -> Task<Signal<H::Event>> {
        if !self.ready {
            return Task::none();
        }
        let commands = std::mem::take(&mut self.host.model_mut().commands);
        Task::batch(commands.into_iter().map(|command| self.command(command)))
    }
    fn command(&mut self, command: Command) -> Task<Signal<H::Event>> {
        match command {
            Command::Open(page) => return self.show(page),
            Command::Quit => {
                return Task::batch([self.close(), iced::exit()]);
            }
            _ => {}
        }
        if let Some((_, options)) = &mut self.open {
            options.command(command, &mut self.host);
        }
        Task::none()
    }
    fn show(&mut self, page: Option<Page>) -> Task<Signal<H::Event>> {
        let shown = if let Some((id, options)) = &mut self.open {
            options.refresh(&mut self.host);
            Task::batch([window::minimize(*id, false), window::gain_focus(*id)])
        } else {
            let (id, opened) = window::open(window_settings(false));
            self.open = Some((id, Options::new(&mut self.host)));
            opened.then(window::gain_focus)
        };
        let navigated = match (page, &mut self.open) {
            (Some(page), Some((_, options))) => options
                .update(Message::Navigate(page), &mut self.host)
                .map(Signal::Ui),
            _ => Task::none(),
        };
        Task::batch([shown, navigated])
    }
    fn close(&mut self) -> Task<Signal<H::Event>> {
        let Some((id, mut options)) = self.open.take() else {
            return Task::none();
        };
        options.cleanup(&mut self.host);
        window::close(id)
    }
    pub(super) fn theme(&self, _: window::Id) -> Option<Theme> {
        self.theme.clone()
    }
    fn view(&self, id: window::Id) -> Element<'_, Signal<H::Event>> {
        match &self.open {
            Some((open, options)) if *open == id => options.view(&self.host).map(Signal::Ui),
            _ => space().into(),
        }
    }
    fn subscription(&self) -> Subscription<Signal<H::Event>> {
        let mut active = vec![window::close_events().map(Signal::Closed)];
        if let Some(deadline) = self.host.deadline() {
            active.push(
                Subscription::run_with(deadline, |deadline| {
                    stream::once(async_io::Timer::at(*deadline))
                })
                .map(|_| Signal::Expired),
            );
        }
        if let Some((_, options)) = &self.open {
            active.push(event::listen_with(window_event).map(Signal::Ui));
            if options.ticking() {
                active.push(
                    iced::time::every(Duration::from_millis(250))
                        .map(|_| Signal::Ui(Message::Tick)),
                );
            }
        }
        Subscription::batch(active)
    }
}

pub(super) fn window_event(event: Event, status: event::Status, _: window::Id) -> Option<Message> {
    match event {
        Event::Window(window::Event::CloseRequested) => Some(Message::Close),
        Event::Window(window::Event::Unfocused) => Some(Message::Unfocused),
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(key),
            modifiers,
            ..
        }) => match key {
            Named::Tab if modifiers.control() => Some(Message::CyclePage {
                backwards: modifiers.shift(),
            }),
            Named::Tab if modifiers.alt() || modifiers.logo() => None,
            Named::Tab => Some(Message::MoveFocus {
                backwards: modifiers.shift(),
            }),
            Named::Escape => Some(Message::Escape {
                captured: status == event::Status::Captured,
            }),
            _ => None,
        },
        _ => None,
    }
}

pub(super) fn window_settings(tour: bool) -> window::Settings {
    window::Settings {
        size: iced::Size::new(980.0, 700.0),
        min_size: Some(iced::Size::new(760.0, 540.0)),
        icon: icon(),
        level: if tour {
            window::Level::AlwaysOnTop
        } else {
            window::Level::Normal
        },
        exit_on_close_request: false,
        #[cfg(target_os = "linux")]
        platform_specific: window::settings::PlatformSpecific {
            application_id: crate::platform::linux::APP_ID.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn icon() -> Option<window::Icon> {
    let bytes = include_bytes!("../../assets/wispx.png").as_slice();
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .ok()?;
    let mut pixels = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut pixels).ok()?;
    window::icon::from_rgba(pixels, info.width, info.height).ok()
}

pub(super) fn settings() -> iced::Settings {
    iced::Settings {
        fonts: theme::FONTS.map(Into::into).to_vec(),
        default_font: theme::SANS,
        default_text_size: 15.into(),
        ..Default::default()
    }
}

#[cfg(target_os = "linux")]
fn system_theme() -> impl iced::futures::Stream<Item = Option<Theme>> + Send {
    use mundy::{ColorScheme, Interest, Preferences};
    let system = Preferences::stream(Interest::ColorScheme).map(|preferences| {
        Some(match preferences.color_scheme {
            ColorScheme::Dark => Theme::Dark,
            ColorScheme::Light | ColorScheme::NoPreference => Theme::Light,
        })
    });
    let patience = stream::once(async_io::Timer::after(THEME_PATIENCE)).map(|_| None);
    stream::select(system, patience)
}

#[cfg(not(target_os = "linux"))]
fn system_theme() -> impl iced::futures::Stream<Item = Option<Theme>> + Send {
    stream::iter([None])
}

pub fn run<H: Host>(host: H, events: UnboundedReceiver<H::Event>) -> iced::Result {
    let boot = RefCell::new(Some((host, events)));
    iced::daemon(
        move || {
            let (host, events) = boot.take().expect("the daemon boots once");
            let mut app = App::new(host);
            let started = app.commands();
            (
                app,
                Task::batch([
                    Task::stream(events.map(Signal::Host)),
                    Task::stream(system_theme().map(Signal::Theme)),
                    started,
                ]),
            )
        },
        App::update,
        App::view,
    )
    .title(TITLE)
    .settings(settings())
    .theme(App::theme)
    .style(|_, theme| theme::style(theme))
    .subscription(App::subscription)
    .run()
}
