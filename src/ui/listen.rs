use super::widget::Source;
use crate::{
    listen::{Listen, Notes, Stage, SummaryState},
    settings::Mode,
};
use std::time::Duration;

#[derive(Clone)]
pub struct Input {
    pub label: &'static str,
    pub device: String,
    pub signal: Source,
}

#[derive(Clone)]
pub struct Line {
    pub time: String,
    pub text: String,
    pub gap: bool,
}

#[derive(Clone)]
pub struct NotesPage {
    pub title: String,
    pub details: String,
    pub saved: Option<String>,
    pub warning: Option<String>,
    pub summary: SummaryState,
    pub summary_text: String,
    pub transcript: String,
    pub transcript_note: Option<String>,
    pub raw: String,
}
impl NotesPage {
    fn of(notes: &Notes) -> Self {
        Self {
            title: notes.title(),
            details: notes.details.clone(),
            saved: notes.saved.as_ref().map(|path| path.display().to_string()),
            warning: notes.warning.clone(),
            summary: notes.summary.clone(),
            summary_text: notes.summary_text(),
            transcript: notes.transcript().to_owned(),
            transcript_note: notes.transcript_note(),
            raw: notes.raw.clone(),
        }
    }
    pub fn unsaved(&self) -> bool {
        self.saved.is_none()
            && !matches!(
                self.summary,
                SummaryState::NoSpeech | SummaryState::NoTranscript(_)
            )
    }
}

#[derive(Clone)]
pub struct ListenPage {
    pub stage: Stage,
    pub elapsed: Duration,
    pub inputs: Vec<Input>,
    pub lines: Vec<Line>,
    pub status: String,
    pub progress: f32,
    pub step: String,
    pub notes: Option<NotesPage>,
    pub saving: bool,
    pub local: bool,
    pub can_retry: bool,
}
impl Default for ListenPage {
    fn default() -> Self {
        Self {
            stage: Stage::Setup,
            elapsed: Duration::ZERO,
            inputs: Vec::new(),
            lines: Vec::new(),
            status: String::new(),
            progress: 0.0,
            step: String::new(),
            notes: None,
            saving: false,
            local: false,
            can_retry: true,
        }
    }
}
impl ListenPage {
    pub fn of(listen: &Listen, mode: Mode) -> Self {
        let (progress, step) = listen.step();
        Self {
            stage: listen.stage(),
            elapsed: listen
                .started()
                .map_or(Duration::ZERO, |started| started.elapsed()),
            inputs: listen
                .sources()
                .into_iter()
                .zip(["Computer audio", "My microphone"])
                .map(|((device, levels), label)| Input {
                    label,
                    device,
                    signal: if listen.capturing() {
                        Source::Live(levels)
                    } else {
                        Source::Still
                    },
                })
                .collect(),
            lines: listen
                .draft()
                .into_iter()
                .map(|(time, text, gap)| Line { time, text, gap })
                .collect(),
            status: listen.status(),
            progress,
            step,
            notes: listen.notes().map(NotesPage::of),
            saving: listen.saving(),
            local: listen.mode() == Some(Mode::Local),
            can_retry: listen.can_retry(mode),
        }
    }
}
