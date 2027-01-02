use super::{
    clipboard, context, files,
    hook::{Hook, HookMessage},
    installer,
    instance::InstanceEvent,
    overlay::Overlay,
    sound, startup,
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
    ui::{Activity, Command, Copied, Host, ListenAction, Model, Page},
};
use iced::futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use std::{
    path::PathBuf,
    sync::{Arc, OnceLock},
    time::{Duration, Instant},
};
use windows::{
    Win32::UI::WindowsAndMessaging::{GetForegroundWindow, IDOK, MB_OKCANCEL, MessageBoxW},
    core::w,
};
static EVENTS: OnceLock<UnboundedSender<Event>> = OnceLock::new();
pub enum Event {
    Hook(HookMessage),
    Instance(InstanceEvent),
    Tray(TrayAction),
    Complete(Job, Result<Dictation, DictationError>),
    Listen(u64, listen::Update),
    Models(u64, local::Update),
    ListenSaved(u64, u64, Result<Option<PathBuf>, String>),
    Uninstall,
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
    hook: Hook,
    overlay: Overlay,
    tray: Tray,
    client: ChatGpt,
    warmed: bool,
    recording_deadline: Option<Instant>,
    recording_context: Option<context::Capture>,
    background: bool,
}
impl Runtime {
    pub fn start(
        store: SettingsStore,
        background: bool,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let settings = store.value.clone();
        let overlay = Overlay::new(settings.idle_pill)?;
        let hook = Hook::start(
            settings.hotkey.clone(),
            settings.listen_hotkey.clone(),
            Arc::new(|message| post(Event::Hook(message))),
        )?;
        let tray = Tray::new(
            settings.clone(),
            Arc::new(|action| post(Event::Tray(action))),
        )?;
        // Restores playback a crashed WispX left lowered.
        duck::start();
        let listen = Listen::new(Arc::new(|generation, update| {
            post(Event::Listen(generation, update));
        }));
        let mut models = Models::load(
            files::pick_model,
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
            hook,
            overlay,
            tray,
            client: ChatGpt::default(),
            warmed: false,
            recording_deadline: None,
            recording_context: None,
            background,
        };
        app.warm_up();
        app.refresh_tray();
        if !background {
            let blocked = app.route().err().filter(|b| *b != Blocked::Starting);
            app.show(match blocked {
                Some(blocked) => Pill::message(blocked.to_string(), MessageKind::Warn, 4.0),
                None => Pill::message(
                    format!("Hold {} to dictate", settings.hotkey),
                    MessageKind::Info,
                    2.8,
                ),
            });
            if app.local() && blocked.is_some() {
                app.model.send(Command::Open(None));
            }
        }
        if !settings.first_run_done {
            app.model.settings.value.first_run_done = true;
            app.model.settings.save()?;
            app.tray.balloon(
                "WispX is running",
                &format!(
                    "Hold {} and talk. Let go to type it.\n{} + Space = hands-free. Esc = cancel.",
                    settings.hotkey, settings.hotkey
                ),
                6000,
            );
        }
        Ok(app)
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
    fn usage(&self) -> String {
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
    fn refresh_tray(&mut self) {
        self.tray.update(
            &self.model.settings.value,
            self.controller.last_transcript.is_some(),
            self.model.listen.tray_item(),
            route::status(&self.model.settings.value, &self.model.models),
        );
    }
    /// After any Listen change: the shortcut's Esc, the tray item, and the page.
    fn sync_listen(&mut self) {
        let capturing = self.model.listen.capturing();
        self.hook.set_listening(capturing);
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
                if !text.is_empty() {
                    self.show(match clipboard::set_text(&text, false) {
                        Ok(()) => Pill::message("Copied", MessageKind::Success, 1.6),
                        Err(error) => Pill::message(error.message(), MessageKind::Error, 2.6),
                    });
                }
            }
            ListenAction::Save => {
                let Some(request) = self.model.listen.begin_save() else {
                    return;
                };
                std::thread::spawn(move || {
                    let result = files::choose_save_path(&request.name).and_then(|path| {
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
    fn refuse_uninstall(&mut self) -> bool {
        let models = &self.model.models;
        let reason = if self.model.listen.blocks_quit() {
            self.model.send(Command::Open(Some(Page::Listen)));
            "Save or discard your Listen session before uninstalling."
        } else if self.busy() {
            "Finish dictating before uninstalling."
        } else if !models.idle() {
            "Finish or cancel the model you're adding before uninstalling."
        } else if matches!(models.engine, EngineState::Looking) {
            "WispX is still getting ready. Try again in a moment."
        } else {
            return false;
        };
        self.tray.balloon("WispX wasn't removed", reason, 6000);
        true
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
    fn handle(&mut self, event: Event) {
        match event {
            Event::Hook(HookMessage::Dictation(event)) => self.hotkey(event),
            Event::Hook(HookMessage::Captured { generation, key }) => {
                self.model.send(Command::Captured { generation, key });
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
            Event::Instance(InstanceEvent::Quit) | Event::Tray(TrayAction::Quit) => {
                self.request_quit();
            }
            Event::Tray(TrayAction::CopyLast) => {
                if let Some(text) = &self.controller.last_transcript {
                    let _ = clipboard::set_text(text, false);
                }
            }
            Event::Tray(TrayAction::Help) => {
                self.tray.balloon("WispX", &self.usage(), 7000);
            }
            Event::ListenSaved(generation, revision, result) => {
                let outcome = self.model.listen.finish_save(generation, revision, result);
                self.sync_listen();
                if let Err(error) = outcome {
                    self.model.send(Command::ListenError(error));
                }
            }
            Event::Tray(TrayAction::Uninstall) => {
                if self.refuse_uninstall() {
                    return;
                }
                std::thread::spawn(|| {
                    // SAFETY: a standard modal dialog uses constant strings and no borrowed callback state.
                    if unsafe {
                        MessageBoxW(
                            None,
                            w!(
                                "Remove WispX, its settings, statistics and speech models from this PC?\n\nSaved dictation history in %LOCALAPPDATA%\\WispX, notes you saved and your Codex/ChatGPT login aren't touched."
                            ),
                            w!("Uninstall WispX"),
                            MB_OKCANCEL,
                        )
                    } == IDOK
                    {
                        post(Event::Uninstall);
                    }
                });
            }
            Event::Uninstall => {
                if self.refuse_uninstall() {
                    return;
                }
                if let Err(error) = installer::uninstall() {
                    self.show(Pill::message(error.to_string(), MessageKind::Error, 2.6));
                } else {
                    self.model.send(Command::Quit);
                }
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
                self.hook.force_idle();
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
                        if self.controller.reads_nearby_text() {
                            self.recording_context = context::begin();
                        }
                        self.dictated(pill);
                        self.cue(Cue::Start);
                        self.recording_deadline = Some(Instant::now() + crate::app::MAX_RECORDING);
                    }
                    Ok(None) => {}
                    Err(error) => {
                        self.hook.force_idle();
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
                self.recording_context.take();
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
        // SAFETY: the current HWND is stored as an opaque value and compared only by the paste worker.
        let target = unsafe { GetForegroundWindow() }.0 as isize;
        let finished = self.controller.finish();
        let surrounding = if finished.is_some() {
            self.recording_context.take()
        } else {
            None
        };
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
                        let surrounding = surrounding
                            .filter(|_| settings.cleanup_context)
                            .and_then(context::Capture::finish)
                            .unwrap_or_default();
                        let text = route.finish(text, &settings, &surrounding);
                        if !job.claim() {
                            return Err(TranscribeError::from(EngineError::Cancelled).into());
                        }
                        let delivery = if !text.is_empty() && clipboard::paste(&text, target) {
                            Delivery::Pasted
                        } else {
                            Delivery::FocusChanged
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
            self.hook.force_idle();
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
        self.hook.begin_capture()
    }
    fn cancel_capture(&mut self) {
        self.hook.cancel_capture();
    }
    fn dictating(&self) -> bool {
        self.controller.recording() || self.model.listen.capturing()
    }
    fn busy(&self) -> bool {
        self.controller.busy() || self.model.listen.working()
    }
    fn startup(&self) -> bool {
        startup::enabled()
    }
    fn set_startup(&mut self, enabled: bool) -> Result<(), String> {
        startup::set(enabled).map_err(|e| e.to_string())
    }
    fn settings_changed(&mut self) {
        let settings = &self.model.settings.value;
        self.hook
            .set_hotkeys(settings.hotkey.clone(), settings.listen_hotkey.clone());
        self.overlay.set_idle_enabled(settings.idle_pill);
        self.warm_up();
        if !self.controller.recording() && self.controller.in_flight() == 0 {
            self.show(Pill::Idle);
        }
        self.refresh_tray();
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
        if let Err(error) = clipboard::set_text(&text, false) {
            self.model.send(Command::CopyFailed(what));
            self.show(Pill::message(error.message(), MessageKind::Error, 2.6));
        }
    }
}
