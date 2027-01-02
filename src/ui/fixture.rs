use super::{
    host::{DesktopShortcut, Host, ListenAction, Model},
    listen::{Input, Line, ListenPage, NotesPage},
    options::Copied,
    widget::Source,
};
use crate::{
    audio::capture::{CaptureError, Device, Devices},
    history::HistoryStore,
    listen::{
        Listen, Stage, SummaryState,
        notes::{ActionItem, Summary},
    },
    local::{
        EngineState, Job, Models,
        catalog::{self, RECOMMENDED},
        download::Control,
        engine::{Engine, Origin},
        library::{Installed, Library},
    },
    settings::SettingsStore,
    stats::StatsStore,
};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

pub const SPOKEN: &str = "Let's keep the launch on Thursday. Ask Maya to profile the sign-up form first thing tomorrow, and I'll email support about the change after lunch.";
pub const TRANSCRIPT: &str = "[00:00] Okay, so let's get started. The main thing today is the launch date for the new onboarding flow.\n\n[00:30] I think Thursday still works if the profiling on the sign-up form comes back clean. Maya said she can run the profile tomorrow morning and share numbers before lunch.\n\n[01:00–01:30] (not transcribed: No connection to ChatGPT)\n\n[01:30] Then we keep Thursday, and Sam emails support about the change.";

pub fn install(models: &mut Models, ids: &[&str]) {
    models.engine = EngineState::Ready(Engine::new("whisper-cli".into(), Origin::Bundled));
    models.job = None;
    models.problem = None;
    models.contents.partial.clear();
    models.contents.installed = ids
        .iter()
        .map(|id| {
            let entry = catalog::find(id);
            Installed {
                id: (*id).into(),
                name: entry.map_or("Studio fine-tune", |entry| entry.name).into(),
                size: entry.map_or(487_601_967, |entry| entry.size),
                english: entry.is_some_and(|entry| entry.english),
                entry,
                file: id.into(),
            }
        })
        .collect();
}

pub fn downloading(models: &mut Models, stage: crate::local::Stage) {
    models.job = Some(Job {
        entry: Some(RECOMMENDED),
        name: RECOMMENDED.name.into(),
        stage,
        done: 74_000_000,
        total: RECOMMENDED.size,
        control: Control::default(),
    });
}

pub struct Fixture {
    pub model: Model,
    pub listen: ListenPage,
    pub desktop: Option<DesktopShortcut>,
    pub actions: Vec<ListenAction>,
    pub copies: Vec<(Copied, String)>,
    pub cancelled: usize,
    pub busy: bool,
}
impl Fixture {
    pub fn new(settings: SettingsStore, stats: StatsStore) -> Self {
        let listen = Listen::new(Arc::new(|_, _| {}));
        let models = Models::new(
            Library::offline(settings.folder().join("models")),
            || Ok(None),
            Arc::new(|_, _| {}),
        );
        Self {
            model: Model::new(settings, stats, HistoryStore::fixture(), listen, models),
            listen: ListenPage::default(),
            desktop: None,
            actions: Vec::new(),
            copies: Vec::new(),
            cancelled: 0,
            busy: false,
        }
    }
}
impl Host for Fixture {
    type Event = ();
    fn model(&self) -> &Model {
        &self.model
    }
    fn model_mut(&mut self) -> &mut Model {
        &mut self.model
    }
    fn event(&mut self, (): ()) {}
    fn deadline(&self) -> Option<Instant> {
        None
    }
    fn expire(&mut self, _: Instant) {}
    fn begin_capture(&mut self) -> u64 {
        1
    }
    fn cancel_capture(&mut self) {}
    fn dictating(&self) -> bool {
        false
    }
    fn busy(&self) -> bool {
        self.busy
    }
    fn startup(&self) -> bool {
        true
    }
    fn set_startup(&mut self, _: bool) -> Result<(), String> {
        Ok(())
    }
    fn settings_changed(&mut self) {}
    fn desktop_shortcut(&self) -> Option<DesktopShortcut> {
        self.desktop.clone()
    }
    fn microphones(&self) -> Vec<String> {
        vec!["Studio USB Microphone".into()]
    }
    fn listen_devices(&self) -> Result<Devices, CaptureError> {
        let device = |name: &str| Device {
            id: name.into(),
            name: name.into(),
        };
        Ok(Devices {
            outputs: vec![device("USB Audio Analog Stereo")],
            microphones: vec![device("Studio USB Microphone")],
        })
    }
    fn listen_page(&self) -> ListenPage {
        self.listen.clone()
    }
    fn listen_action(&mut self, action: ListenAction) {
        self.actions.push(action);
    }
    fn cancel_transcribing(&mut self) {
        self.cancelled += 1;
    }
    fn copy_text(&mut self, what: Copied, text: String) {
        self.copies.push((what, text));
    }
    fn show_licenses(&self) -> Result<(), String> {
        Ok(())
    }
}

pub fn listening(stage: Stage, lines: usize) -> ListenPage {
    let sentences = [
        "Okay so let's get started, the main thing today is the launch date for the new onboarding flow.",
        "I think Thursday still works if the profiling on the sign-up form comes back clean.",
        "Maya said she can run the profile tomorrow morning and share numbers before lunch.",
    ];
    let mut lines: Vec<_> = (0..lines)
        .map(|i| Line {
            time: format!("{:02}:{:02}", i / 2, (i % 2) * 30),
            text: sentences[i % sentences.len()].into(),
            gap: false,
        })
        .collect();
    if lines.len() > 3 {
        lines.insert(
            2,
            Line {
                time: "01:00".into(),
                text: "Not transcribed (01:00–01:30): No connection to ChatGPT".into(),
                gap: true,
            },
        );
    }
    let (step, progress) = match stage {
        Stage::Finishing => ("Finishing transcript…", 0.6),
        Stage::Formatting => ("Formatting transcript…", 0.35),
        Stage::Summarizing => ("Writing summary…", 0.5),
        _ => ("", 0.0),
    };
    let signal = |level| {
        if stage == Stage::Listening {
            Source::Fixed(level)
        } else {
            Source::Still
        }
    };
    ListenPage {
        stage,
        elapsed: Duration::from_secs(768),
        inputs: vec![
            Input {
                label: "Computer audio",
                device: "USB Audio Analog Stereo".into(),
                signal: signal(0.62),
            },
            Input {
                label: "My microphone",
                device: "System default".into(),
                signal: signal(0.28),
            },
        ],
        lines,
        status: String::new(),
        progress,
        step: step.into(),
        notes: None,
        saving: false,
        local: false,
        can_retry: true,
    }
}

pub fn notes(summary: SummaryState) -> ListenPage {
    ListenPage {
        stage: Stage::Notes,
        notes: Some(NotesPage {
            title: "Onboarding launch date".into(),
            details: "2026-11-14 09:30 · 13 min · USB Audio Analog Stereo + System default".into(),
            saved: None,
            warning: Some(
                "Not transcribed: 01:00–01:30. The transcript and summary cover the rest.".into(),
            ),
            summary,
            summary_text: "Onboarding launch date".into(),
            transcript: TRANSCRIPT.into(),
            transcript_note: None,
            raw: TRANSCRIPT.to_lowercase(),
        }),
        ..ListenPage::default()
    }
}

pub fn highlights() -> ListenPage {
    let mut page = notes(SummaryState::Ready(Summary {
        highlights: vec![
            "[00:00] The main thing today is the launch date for the new onboarding flow.".into(),
            "[00:30] I think Thursday still works if the profiling on the sign-up form comes back clean.".into(),
            "[01:30] Then we keep Thursday, and Sam emails support about the change.".into(),
        ],
        ..Summary::default()
    }));
    page.local = true;
    if let Some(notes) = &mut page.notes {
        notes.title = "Listen notes".into();
        notes.warning = None;
        notes.transcript = TRANSCRIPT.replace(" (not transcribed: No connection to ChatGPT)", "");
    }
    page
}

pub fn summary() -> SummaryState {
    SummaryState::Ready(Summary {
        title: "Onboarding launch date".into(),
        tldr: "The team keeps the Thursday launch for the new onboarding flow, pending a clean profile of the sign-up form.".into(),
        decisions: vec!["Launch stays on Thursday.".into()],
        action_items: vec![
            ActionItem {
                owner: "Maya".into(),
                task: "Profile the sign-up form and share numbers before lunch".into(),
            },
            ActionItem {
                owner: String::new(),
                task: "Email support about the change".into(),
            },
        ],
        coverage: None,
        highlights: Vec::new(),
    })
}
