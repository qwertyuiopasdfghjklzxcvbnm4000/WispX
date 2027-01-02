use super::{
    context, desktop,
    hotkey::{DesktopStatus, HookMessage, Hotkeys},
    instance::InstanceEvent,
    overlay::Overlay,
    paste::{Paster, Target},
    save,
    session::{Protocol, Session},
    sound,
    tray::{Tray, TrayAction},
};
use crate::{
    app::{
        Controller, Delivery, Dictation, DictationError, Finish, Job, MessageKind, Pill,
        StartError, Task,
    },
    audio::{duck, sounds::Cue},
    history::{self, HistoryStore},
    hotkey_machine::HotkeyEvent,
    listen::{self, Listen, Stage},
    local::{self, EngineState, Models, engine::EngineError},
    settings::{Mode, SettingsStore},
    stats::StatsStore,
    transcribe::{Blocked, ChatGpt, Route, TranscribeError, route},
    ui::{Activity, Command, Copied, DesktopShortcut, Host, ListenAction, Model, Page},
};
use iced::futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use std::{
    path::PathBuf,
    sync::{Arc, OnceLock},
    time::{Duration, Instant},
};
static EVENTS: OnceLock<UnboundedSender<Event>> = OnceLock::new();
pub enum Event {
    Hook(HookMessage),
    Instance(InstanceEvent),
    Tray(TrayAction),
    Complete(Job, Result<Dictation, DictationError>),
    /// Copy last transcript failed; the reason for the pill.
    CopyFailed(String),
    Listen(u64, listen::Update),
    Models(u64, local::Update),
    /// Notes of session `0` at revision `1` were saved to the path, or the save failed.
    ListenSaved(u64, u64, Result<Option<PathBuf>, String>),
    ListenCopied(Result<(), String>),
    HistoryCopied(Copied, Result<(), String>),
}
pub fn events() -> UnboundedReceiver<Event> {
    let (sender, receiver) = unbounded();
    let _ = EVENTS.set(sender);
    receiver
}
pub fn post(event: Event) {
    if let Some(events) = EVENTS.get() {
        let _ = events.unbounded_send(event);
    }
}
pub struct Runtime {
    model: Model,
    controller: Controller,
    /// Ends a Listen capture at `listen::MAX_SESSION`.
    listen_deadline: Option<Instant>,
    /// Brings the Listen pill back after a message shown over it.
    pill_restore: Option<Instant>,
    hotkeys: Hotkeys,
    overlay: Overlay,
    tray: Tray,
    paster: Arc<Paster>,
    client: ChatGpt,
    warmed: bool,
    recording_deadline: Option<Instant>,
    /// What the desktop bound on Wayland; `None` until the portal answers.
    desktop: Option<DesktopStatus>,
    /// The welcome pill and first-run notice wait for the portal on Wayland.
    greeted: bool,
    background: bool,
}
impl Runtime {
    pub fn start(
        store: SettingsStore,
        background: bool,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let session = Session::detect();
        if session.protocol == Protocol::None {
            return Err("No graphical session: set WAYLAND_DISPLAY or DISPLAY".into());
        }
        let settings = store.value.clone();
        let overlay = Overlay::new(settings.idle_pill);
        let hotkeys = Hotkeys::start(
            &session,
            settings.hotkey.clone(),
            settings.listen_hotkey.clone(),
            Arc::new(|message| post(Event::Hook(message))),
        );
        let paster = Paster::start(&session);
        let tray = Tray::new(
            settings.hotkey.to_string(),
            Arc::new(|action| post(Event::Tray(action))),
        );
        // Restores playback a crashed WispX left lowered.
        duck::start();
        let listen = Listen::new(Arc::new(|generation, update| {
            post(Event::Listen(generation, update));
        }));
        let mut models = Models::load(
            save::pick_model,
            Arc::new(|generation, update| {
                post(Event::Models(generation, update));
            }),
        )?;
        models.look_for_engine();
        let mut app = Self {
            model: Model::new(
                store,
                StatsStore::load()?,
                HistoryStore::load()?,
                listen,
                models,
            ),
            controller: Controller::default(),
            listen_deadline: None,
            pill_restore: None,
            hotkeys,
            overlay,
            tray,
            paster,
            client: ChatGpt::default(),
            warmed: false,
            recording_deadline: None,
            desktop: None,
            greeted: false,
            background,
        };
        app.warm_up();
        app.refresh_tray();
        if !app.hotkeys.desktop_owned() {
            app.greet()?;
        }
        Ok(app)
    }
    /// The hold shortcut as the user must press it.
    fn hold_text(&self) -> String {
        match &self.desktop {
            Some(DesktopStatus::Bound { hold, .. }) => hold.clone(),
            _ => self.model.settings.value.hotkey.to_string(),
        }
    }
    fn usage(&self) -> String {
        match &self.desktop {
            Some(DesktopStatus::Bound {
                hold,
                hands_free,
                cancel,
                listen,
            }) => format!(
                "Hold {hold} → talk → let go. Text is typed where your cursor is.\n\
                 {hands_free} → hands-free. {hold} again to finish.\n{cancel} → cancel.\n\
                 {listen} → listen to computer audio and write notes."
            ),
            _ => {
                let settings = &self.model.settings.value;
                let hotkey = &settings.hotkey;
                let listen = settings
                    .listen_shortcut()
                    .map_or("Tray → Start listening".into(), |key| key.to_string());
                format!(
                    "Hold {hotkey} → talk → let go. Text is typed where your cursor is.\n\
                     {hotkey}, then Space → hands-free. {hotkey} again to finish.\nEsc → cancel.\n\
                     {listen} → listen to computer audio and write notes."
                )
            }
        }
    }
    fn greet(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if std::mem::replace(&mut self.greeted, true) {
            return Ok(());
        }
        let hold = self.hold_text();
        if !self.background {
            let blocked = self.route().err().filter(|b| *b != Blocked::Starting);
            self.show(match blocked {
                Some(blocked) => Pill::message(blocked.to_string(), MessageKind::Warn, 4.0),
                None => Pill::message(format!("Hold {hold} to dictate"), MessageKind::Info, 2.8),
            });
            if self.local() && blocked.is_some() {
                self.model.send(Command::Open(None));
            }
        }
        if !self.model.settings.value.first_run_done {
            self.model.settings.value.first_run_done = true;
            self.model.settings.save()?;
            let mut message = self.usage();
            if !self.tray.available() {
                message.push_str("\nNo tray here: launch WispX again to open its window.");
            }
            self.tray.balloon("WispX is running", &message, 6000);
        }
        Ok(())
    }
    /// Shows a pill, keeping Listen's visible while it captures: dictation's idle or
    /// finished states give way to it, and a message gives it back once it expires.
    fn show(&mut self, pill: Pill) {
        let listening = self.model.listen.pill();
        let waiting = !self.controller.recording() && self.controller.in_flight() > 0;
        let pill = match (listening, pill) {
            (Some(listening), Pill::Idle | Pill::Done | Pill::Transcribing)
                if !self.controller.recording() =>
            {
                listening
            }
            (
                listening,
                Pill::Message {
                    text,
                    kind,
                    seconds,
                },
            ) if listening.is_some() || waiting => {
                self.pill_restore = Some(Instant::now() + Duration::from_secs_f64(seconds));
                Pill::Message {
                    text,
                    kind,
                    seconds,
                }
            }
            (_, pill) => pill,
        };
        if let Err(error) = self.overlay.show(pill) {
            eprintln!("Overlay: {error}");
        }
    }
    fn announce(&mut self, pill: Pill) {
        if !self.busy() {
            self.show(pill);
        }
    }
    fn dictated(&mut self, pill: Pill) {
        self.model.dictated(&pill, self.controller.in_flight());
        self.show(pill);
    }
    fn route(&self) -> Result<Route, Blocked> {
        Route::choose(&self.model.settings.value, &self.model.models, &self.client)
    }
    fn warm_up(&mut self) {
        let cloud = !self.local();
        if cloud && !self.warmed {
            self.client.warmup();
        } else if !cloud && self.warmed {
            self.client = ChatGpt::default();
        }
        self.warmed = cloud;
    }
    fn models_changed(&mut self, generation: u64, update: local::Update) {
        let looked = matches!(update, local::Update::Engine(_));
        let imported = matches!(update, local::Update::Picked(_));
        let installed = self.model.models.update(generation, update);
        if let Some(id) = installed {
            let name = self.model.installed(&id);
            self.announce(Pill::message(
                format!("{name} is ready"),
                MessageKind::Success,
                2.8,
            ));
        } else if !looked && !imported && self.model.models.problem.is_some() {
            self.announce(Pill::message(
                "Your speech model needs attention. Open WispX",
                MessageKind::Warn,
                3.5,
            ));
        }
        let missing = matches!(self.model.models.engine, EngineState::Missing);
        if looked && missing && !self.background && self.local() {
            self.model.send(Command::Open(None));
        }
        self.refresh_tray();
    }
    fn local(&self) -> bool {
        self.model.settings.value.mode == Mode::Local
    }
    fn cue(&self, cue: Cue) {
        if self.model.settings.value.sounds {
            sound::play(cue);
        }
    }
    fn refresh_tray(&mut self) {
        self.tray.update(
            self.hold_text(),
            self.controller.last_transcript.is_some(),
            self.model.listen.tray_item(),
            route::status(&self.model.settings.value, &self.model.models),
        );
    }
    /// After any Listen change: the shortcut's Esc, the tray item, and the page.
    fn sync_listen(&mut self) {
        let capturing = self.model.listen.capturing();
        self.hotkeys.set_listening(capturing);
        if !capturing {
            self.listen_deadline = None;
        }
        self.refresh_tray();
    }
    fn listen_refused(&mut self, message: &str) {
        self.show(Pill::message(message, MessageKind::Warn, 3.5));
        self.model.send(Command::ListenError(message.to_owned()));
    }
    fn start_listen(&mut self) {
        if self.controller.recording() {
            self.listen_refused("Finish dictating first, then start Listen.");
            return;
        }
        let writer = match self.route() {
            Ok(route) => route.writer(),
            Err(blocked) => {
                self.listen_refused(&blocked.to_string());
                return;
            }
        };
        self.model.test = None;
        let request = listen::Request::from_settings(&self.model.settings.value);
        let result = self.model.listen.start(request, writer);
        match result {
            Ok(()) => {
                self.cue(Cue::Start);
                self.listen_deadline = Some(Instant::now() + listen::MAX_SESSION);
                if let Some(pill) = self.model.listen.pill() {
                    self.pill_restore = None;
                    if let Err(error) = self.overlay.show(pill) {
                        eprintln!("Overlay: {error}");
                    }
                }
            }
            Err(error) => {
                eprintln!("Listen: {error}");
                if error == listen::UNSAVED {
                    self.model.send(Command::Open(Some(Page::Listen)));
                }
                self.listen_refused(&error);
            }
        }
        self.sync_listen();
    }
    fn stop_listen(&mut self) {
        if self.model.listen.stop() {
            self.cue(Cue::Stop);
            self.sync_listen();
            if !self.controller.recording() {
                self.show(Pill::Transcribing);
            }
            self.model.send(Command::Open(Some(Page::Listen)));
        }
    }
    fn toggle_listen(&mut self) {
        let stage = self.model.listen.stage();
        match stage {
            Stage::Listening => self.stop_listen(),
            Stage::Setup | Stage::Notes => self.start_listen(),
            _ => self.listen_refused("Listen is still writing your notes."),
        }
    }
    fn discard_listen(&mut self, cue: bool) {
        if self.model.listen.discard() {
            if cue {
                self.cue(Cue::Cancel);
            }
            self.sync_listen();
            if !self.controller.recording() && self.controller.in_flight() == 0 {
                self.show(Pill::Idle);
            }
        }
    }
    fn handle_listen(&mut self, action: ListenAction) {
        match action {
            ListenAction::Start => self.start_listen(),
            ListenAction::Stop => self.stop_listen(),
            ListenAction::Discard => self.discard_listen(false),
            ListenAction::NewSession => {
                self.model.listen.close_notes();
                self.sync_listen();
            }
            ListenAction::RetrySummary => {
                self.model
                    .listen
                    .retry_summary(self.model.settings.value.mode);
                self.sync_listen();
            }
            ListenAction::Copy(text) => {
                if text.is_empty() {
                    return;
                }
                let paster = self.paster.clone();
                std::thread::spawn(move || post(Event::ListenCopied(paster.copy(&text))));
            }
            ListenAction::Save => {
                let Some(request) = self.model.listen.begin_save() else {
                    return;
                };
                std::thread::spawn(move || {
                    let result = save::choose(&request.name).and_then(|path| {
                        let Some(path) = path else {
                            return Ok(None);
                        };
                        crate::settings::atomic_write(&path, request.text.as_bytes())
                            .map(|()| Some(path))
                            .map_err(|e| format!("Couldn't save the notes: {e}"))
                    });
                    post(Event::ListenSaved(
                        request.generation,
                        request.revision,
                        result,
                    ));
                });
            }
        }
    }
    fn request_quit(&mut self) {
        let blocked = self.model.listen.blocks_quit();
        if blocked {
            self.model.send(Command::Open(Some(Page::Listen)));
            self.listen_refused("Save or discard your Listen session before quitting.");
        } else {
            self.model.send(Command::Quit);
        }
    }
    fn handle(&mut self, event: Event) {
        match event {
            Event::Hook(HookMessage::Dictation(event)) => self.hotkey(event),
            Event::Hook(HookMessage::Captured { generation, key }) => {
                self.model.send(Command::Captured { generation, key });
            }
            Event::Hook(HookMessage::Conflict(message)) => {
                // Never over a live recording's pill; the log keeps it either way.
                if !self.controller.recording() {
                    self.show(Pill::message(message, MessageKind::Warn, 4.0));
                }
            }
            Event::Hook(HookMessage::Desktop(status)) => {
                let unavailable = match &status {
                    DesktopStatus::Unavailable(reason) => Some(reason.clone()),
                    DesktopStatus::Bound { .. } => None,
                };
                self.desktop = Some(status);
                self.refresh_tray();
                match unavailable {
                    Some(reason) => {
                        eprintln!("Shortcuts: {reason}");
                        if !self.greeted {
                            self.greeted = true;
                            self.show(Pill::message(
                                "Global shortcuts unavailable. Open WispX",
                                MessageKind::Warn,
                                4.0,
                            ));
                        }
                    }
                    None => {
                        if let Err(error) = self.greet() {
                            eprintln!("Settings: {error}");
                        }
                    }
                }
            }
            Event::Instance(InstanceEvent::Wake) | Event::Tray(TrayAction::Options) => {
                self.model.send(Command::Open(None));
            }
            Event::Tray(TrayAction::Listen) => self.toggle_listen(),
            Event::Tray(TrayAction::ListenPage) => {
                self.model.send(Command::Open(Some(Page::Listen)))
            }
            Event::Models(generation, update) => self.models_changed(generation, update),
            Event::Listen(generation, update) => {
                let pill = self.model.listen.update(generation, update);
                self.sync_listen();
                if let Some(pill) = pill
                    && !self.controller.recording()
                {
                    self.show(pill);
                }
            }
            Event::ListenSaved(generation, revision, result) => {
                let outcome = self.model.listen.finish_save(generation, revision, result);
                self.sync_listen();
                if let Err(error) = outcome {
                    eprintln!("Listen: {error}");
                    self.model.send(Command::ListenError(error));
                }
            }
            Event::ListenCopied(result) => self.show(match result {
                Ok(()) => Pill::message("Copied", MessageKind::Success, 1.6),
                Err(error) => Pill::message(error, MessageKind::Error, 2.6),
            }),
            Event::HistoryCopied(what, Err(error)) => {
                self.model.send(Command::CopyFailed(what));
                self.show(Pill::message(error, MessageKind::Error, 2.6));
            }
            Event::HistoryCopied(_, Ok(())) => {}
            Event::Instance(InstanceEvent::Quit) | Event::Tray(TrayAction::Quit) => {
                self.request_quit();
            }
            Event::Tray(TrayAction::CopyLast) => {
                if let Some(text) = self.controller.last_transcript.clone() {
                    // Waits for any paste that's borrowing the clipboard, so off the UI thread.
                    let paster = self.paster.clone();
                    std::thread::spawn(move || {
                        if let Err(error) = paster.copy(&text) {
                            post(Event::CopyFailed(error));
                        }
                    });
                }
            }
            Event::CopyFailed(error) => {
                eprintln!("Clipboard: {error}");
                self.show(Pill::message(error, MessageKind::Error, 2.6));
            }
            Event::Tray(TrayAction::Help) => {
                self.tray.balloon("WispX", &self.usage(), 7000);
            }
            Event::Complete(job, result) => {
                if !self.controller.settle(&job) {
                    return;
                }
                if let Ok(dictation) = &result {
                    history::remember(
                        dictation,
                        &self.model.settings.value,
                        &mut self.model.stats,
                        &mut self.model.history,
                    );
                }
                let pill = self.controller.complete(result);
                self.model.last = self.controller.last_transcript.clone();
                self.refresh_tray();
                if let Some(pill) = pill {
                    self.dictated(pill);
                }
            }
        }
    }
    fn hotkey(&mut self, event: HotkeyEvent) {
        match event {
            HotkeyEvent::ListenToggle => self.toggle_listen(),
            HotkeyEvent::ListenCancel => self.discard_listen(true),
            HotkeyEvent::Start if self.model.listen.capturing() => {
                self.hotkeys.force_idle();
                let stop = self
                    .model
                    .settings
                    .value
                    .listen_shortcut()
                    .map_or("Stop it in WispX".into(), |key| {
                        format!("Press {key} to stop it")
                    });
                self.show(Pill::message(
                    format!("Listen is running. {stop}"),
                    MessageKind::Warn,
                    3.0,
                ));
            }
            HotkeyEvent::Start => {
                self.model.test = None;
                let (model, client) = (&self.model, &self.client);
                let settings = &model.settings.value;
                let result = self
                    .controller
                    .start(settings, || Route::choose(settings, &model.models, client));
                match result {
                    Ok(Some(pill)) => {
                        self.dictated(pill);
                        self.cue(Cue::Start);
                        self.recording_deadline = Some(Instant::now() + crate::app::MAX_RECORDING);
                    }
                    Ok(None) => {}
                    Err(error) => {
                        self.hotkeys.force_idle();
                        match error {
                            StartError::Blocked(blocked) => {
                                if self.controller.in_flight() == 0 {
                                    self.model.activity = Activity::Idle;
                                }
                                self.show(Pill::message(error.to_string(), MessageKind::Warn, 3.5));
                                if matches!(blocked, Blocked::NoModel | Blocked::NoEngine) {
                                    self.model.send(Command::Open(Some(Page::Dictate)));
                                }
                            }
                            StartError::Microphone(_) => self.dictated(Pill::message(
                                error.to_string(),
                                MessageKind::Error,
                                2.6,
                            )),
                        }
                    }
                }
            }
            HotkeyEvent::Lock => {
                if self.controller.recording() {
                    self.dictated(Pill::Locked);
                }
            }
            HotkeyEvent::Release | HotkeyEvent::StopLocked => self.finish(),
            HotkeyEvent::Cancel | HotkeyEvent::CancelSilent => {
                self.recording_deadline = None;
                let pill = self.controller.cancel();
                if let Some(pill) = pill {
                    if event == HotkeyEvent::Cancel {
                        self.cue(Cue::Cancel);
                    }
                    self.dictated(pill);
                }
            }
        }
    }
    fn finish(&mut self) {
        self.recording_deadline = None;
        let finished = self.controller.finish();
        match finished {
            None => {}
            Some(Finish::Quiet) => {
                self.dictated(self.controller.resting());
            }
            Some(Finish::TooQuiet) => {
                self.cue(Cue::Stop);
                self.dictated(Pill::message(
                    "Didn't hear anything. Check your mic?",
                    MessageKind::Warn,
                    2.6,
                ));
            }
            Some(Finish::Transcribe(task)) => {
                self.cue(Cue::Stop);
                self.dictated(Pill::Transcribing);
                let Task {
                    recorder,
                    route,
                    settings,
                    job,
                } = *task;
                let paster = self.paster.clone();
                // The window focused as dictation ends is the only paste target.
                // Asking can take KWin a moment, so it runs beside the recorder
                // stopping rather than before it; no answer means copy only.
                // Nearby text comes from that same window, read while the
                // recording uploads.
                let focus = {
                    let paster = paster.clone();
                    let wanted = route.reads_nearby_text(&settings);
                    std::thread::spawn(move || {
                        let target = paster.focused();
                        let surrounding = target.as_ref().filter(|_| wanted).and_then(|target| {
                            surrounding(
                                target,
                                |pid| context::begin(pid)?.finish(),
                                || paster.focused(),
                            )
                        });
                        (target, surrounding)
                    })
                };
                std::thread::spawn(move || {
                    let result = (|| {
                        let audio = recorder.stop()?;
                        let text = route
                            .transcribe(
                                &audio.pcm,
                                audio.duration_ms,
                                &settings.language,
                                job.cancelled(),
                            )?
                            .trim()
                            .to_owned();
                        let (target, surrounding) = focus.join().unwrap_or((None, None));
                        let surrounding = surrounding.unwrap_or_default();
                        let text = route.finish(text, &settings, &surrounding);
                        if !job.claim() {
                            return Err(TranscribeError::from(EngineError::Cancelled).into());
                        }
                        let delivery = if text.is_empty() {
                            Delivery::Copied
                        } else {
                            paster.deliver(&text, target.as_ref())
                        };
                        Ok(Dictation {
                            text,
                            delivery,
                            spoken: Duration::from_millis(audio.duration_ms),
                        })
                    })();
                    post(Event::Complete(job, result));
                });
            }
        }
    }
}
/// Nearby text read from `target`'s process, kept only when `focused` still reports
/// that same window once it's read. AT-SPI identifies only the process, so another
/// of its windows focused meanwhile, or a focus that can't be confirmed, gives none.
fn surrounding(
    target: &Target,
    read: impl FnOnce(u32) -> Option<String>,
    focused: impl FnOnce() -> Option<Target>,
) -> Option<String> {
    let text = read(target.pid?)?;
    (focused().as_ref() == Some(target)).then_some(text)
}

impl Drop for Runtime {
    fn drop(&mut self) {
        self.controller.cancel();
        local::engine::close();
        self.model.listen.shutdown();
        duck::flush(Duration::from_secs(3));
    }
}
impl Host for Runtime {
    type Event = Event;
    fn model(&self) -> &Model {
        &self.model
    }
    fn model_mut(&mut self) -> &mut Model {
        &mut self.model
    }
    fn event(&mut self, event: Event) {
        self.handle(event);
    }
    fn deadline(&self) -> Option<Instant> {
        [
            self.recording_deadline,
            self.listen_deadline,
            self.pill_restore,
        ]
        .into_iter()
        .flatten()
        .min()
    }
    fn expire(&mut self, now: Instant) {
        if self.recording_deadline.take_if(|at| *at <= now).is_some() {
            self.hotkeys.force_idle();
            self.finish();
        }
        if self.listen_deadline.take_if(|at| *at <= now).is_some() {
            self.stop_listen();
        }
        if self.pill_restore.take_if(|at| *at <= now).is_some() {
            if let Some(pill) = self.model.listen.pill() {
                self.show(pill);
            } else if !self.controller.recording() && self.controller.in_flight() > 0 {
                self.show(Pill::Transcribing);
            }
        }
    }
    fn begin_capture(&mut self) -> u64 {
        self.hotkeys.begin_capture()
    }
    fn cancel_capture(&mut self) {
        self.hotkeys.cancel_capture();
    }
    fn dictating(&self) -> bool {
        self.controller.recording() || self.model.listen.capturing()
    }
    fn busy(&self) -> bool {
        self.controller.busy() || self.model.listen.working()
    }
    fn startup(&self) -> bool {
        desktop::startup_enabled()
    }
    fn set_startup(&mut self, enabled: bool) -> Result<(), String> {
        desktop::set_startup(enabled).map_err(|e| e.to_string())
    }
    fn settings_changed(&mut self) {
        let settings = &self.model.settings.value;
        self.hotkeys
            .set_hotkeys(settings.hotkey.clone(), settings.listen_hotkey.clone());
        self.overlay.set_idle_enabled(settings.idle_pill);
        self.warm_up();
        if !self.controller.recording() && self.controller.in_flight() == 0 {
            self.show(Pill::Idle);
        }
        self.refresh_tray();
    }
    fn desktop_shortcut(&self) -> Option<DesktopShortcut> {
        self.hotkeys.desktop_owned().then(|| match &self.desktop {
            Some(status) => status.shortcut(),
            None => DesktopShortcut {
                bound: false,
                keys: vec!["Waiting for your desktop…".into()],
                hint: "Confirm WispX's shortcuts in your desktop's dialog.".into(),
                listen: vec!["Waiting for your desktop…".into()],
                listen_hint: "Confirm WispX's shortcuts in your desktop's dialog.".into(),
                listen_trigger: String::new(),
            },
        })
    }
    fn configure_shortcut(&mut self) {
        self.hotkeys.configure();
    }
    fn listen_action(&mut self, action: ListenAction) {
        self.handle_listen(action);
    }
    fn cancel_transcribing(&mut self) {
        if let Some(pill) = self.controller.cancel_transcribing() {
            self.cue(Cue::Cancel);
            self.dictated(pill);
        }
    }
    fn copy_text(&mut self, what: Copied, text: String) {
        let paster = self.paster.clone();
        std::thread::spawn(move || post(Event::HistoryCopied(what, paster.copy(&text))));
    }
}

#[cfg(test)]
mod tests {
    // Failure modes: text from another window of the paste target's process, or from
    // a window whose focus can't be confirmed, reaches cleanup.
    use super::*;

    fn window(id: &str, pid: Option<u32>) -> Target {
        Target {
            id: id.into(),
            class: "editor".into(),
            pid,
        }
    }

    #[test]
    fn nearby_text_needs_the_same_window_focused_after_reading() {
        let target = window("a", Some(7));
        let read = |pid| (pid == 7).then(|| "before [cursor]".to_owned());
        assert_eq!(
            surrounding(&target, read, || Some(target.clone())).as_deref(),
            Some("before [cursor]")
        );
        // Another window of the same process took focus while reading.
        assert_eq!(
            surrounding(&target, read, || Some(window("b", Some(7)))),
            None
        );
        assert_eq!(surrounding(&target, read, || None), None);
        // Without a process there is nothing to read from.
        let unread = |_| -> Option<String> { panic!("read without a process") };
        assert_eq!(surrounding(&window("a", None), unread, || None), None);
    }
}
