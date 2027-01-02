//! Portable dictation controller. Platform hosts execute the returned effects.
use crate::{
    audio::{
        duck,
        recorder::{Levels, RecordError, Recorder},
    },
    settings::{Mode, Settings},
    transcribe::{Blocked, Route, TranscribeError},
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

pub const MAX_RECORDING: Duration = Duration::from_secs(600);
#[derive(Clone, Copy, Debug)]
pub enum MessageKind {
    Info,
    Warn,
    Error,
    Success,
}
#[derive(Clone)]
pub enum Pill {
    Idle,
    Recording(Levels),
    Locked,
    /// Listen is capturing computer audio: shaped like hands-free, with a headphone mark.
    Listening(Levels),
    Transcribing,
    Done,
    Message {
        text: String,
        kind: MessageKind,
        seconds: f64,
    },
}
impl Pill {
    pub fn message(text: impl Into<String>, kind: MessageKind, seconds: f64) -> Self {
        Self::Message {
            text: text.into(),
            kind,
            seconds,
        }
    }
}
pub struct Task {
    pub recorder: Recorder,
    pub route: Route,
    pub settings: Settings,
    pub job: Job,
}
#[derive(Clone, Debug, Default)]
pub struct Job(Arc<AtomicBool>);
impl Job {
    pub fn cancelled(&self) -> &AtomicBool {
        &self.0
    }
    pub fn claim(&self) -> bool {
        !self.0.swap(true, Ordering::AcqRel)
    }
}
struct ActiveRecording {
    task: Task,
    started: Instant,
    /// Restores other playback as soon as the recording ends, however it ends.
    _lowered: Option<duck::Guard>,
}
/// Completion can overlap the next recording; only that recording owns the pill.
#[derive(Default)]
pub struct Controller {
    active: Option<ActiveRecording>,
    jobs: Vec<(Job, Mode)>,
    pub last_transcript: Option<String>,
}
pub enum Finish {
    Quiet,
    TooQuiet,
    Transcribe(Box<Task>),
}
/// How a finished transcript reached the user.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Delivery {
    /// Pasted into the window that was focused when dictation ended.
    Pasted,
    /// Focus moved while transcribing, so the text was only copied.
    FocusChanged,
    /// This desktop offers no verified way to paste, so the text was only copied.
    Copied,
    /// Neither pasted nor copied (no clipboard); the tray can retry the copy.
    Failed,
}
/// Finished text, its delivery outcome, and the recording's spoken duration.
pub struct Dictation {
    pub text: String,
    pub delivery: Delivery,
    pub spoken: Duration,
}
impl Controller {
    pub fn recording(&self) -> bool {
        self.active.is_some()
    }
    pub fn busy(&self) -> bool {
        self.recording() || self.in_flight() > 0
    }
    pub fn in_flight(&self) -> usize {
        self.jobs.len()
    }
    pub fn resting(&self) -> Pill {
        if self.jobs.is_empty() {
            Pill::Idle
        } else {
            Pill::Transcribing
        }
    }
    pub fn start(
        &mut self,
        settings: &Settings,
        route: impl FnOnce() -> Result<Route, Blocked>,
    ) -> Result<Option<Pill>, StartError> {
        if self.recording() {
            return Ok(None);
        }
        let route = route()?;
        let recorder = Recorder::start(&settings.microphone)?;
        let levels = recorder.levels.clone();
        self.active = Some(ActiveRecording {
            task: Task {
                recorder,
                route,
                settings: settings.clone(),
                job: Job::default(),
            },
            started: Instant::now(),
            _lowered: settings.lower_audio.then(duck::begin),
        });
        Ok(Some(Pill::Recording(levels)))
    }
    pub fn reads_nearby_text(&self) -> bool {
        self.active
            .as_ref()
            .is_some_and(|active| active.task.route.reads_nearby_text(&active.task.settings))
    }
    pub fn cancel(&mut self) -> Option<Pill> {
        self.active.take()?;
        Some(self.resting())
    }
    pub fn cancel_transcribing(&mut self) -> Option<Pill> {
        let before = self.in_flight();
        self.jobs
            .retain(|(job, mode)| *mode != Mode::Local || !job.claim());
        (self.in_flight() < before && !self.recording()).then(|| self.resting())
    }
    pub fn finish(&mut self) -> Option<Finish> {
        let active = self.active.take()?;
        if active.started.elapsed() < Duration::from_millis(300) {
            return Some(Finish::Quiet);
        }
        if active.task.recorder.levels.peak() < 0.12 {
            return Some(Finish::TooQuiet);
        }
        self.begin(active.task.job.clone(), active.task.route.mode());
        Some(Finish::Transcribe(Box::new(active.task)))
    }
    fn begin(&mut self, job: Job, mode: Mode) {
        self.jobs.push((job, mode));
    }
    pub fn settle(&mut self, job: &Job) -> bool {
        let found = self
            .jobs
            .iter()
            .position(|(pending, _)| Arc::ptr_eq(&pending.0, &job.0));
        found.map(|at| self.jobs.remove(at)).is_some()
    }
    pub fn complete(&mut self, result: Result<Dictation, DictationError>) -> Option<Pill> {
        let pill = match result {
            Ok(Dictation { text, delivery, .. }) if !text.trim().is_empty() => {
                self.last_transcript = Some(text);
                match delivery {
                    Delivery::Pasted if self.jobs.is_empty() => Pill::Done,
                    Delivery::Pasted => Pill::Transcribing,
                    Delivery::FocusChanged => Pill::message(
                        "Copied. You switched windows, so press Ctrl + V",
                        MessageKind::Info,
                        3.5,
                    ),
                    Delivery::Copied => {
                        Pill::message("Copied. Press Ctrl + V to paste", MessageKind::Info, 3.5)
                    }
                    Delivery::Failed => Pill::message(
                        "Couldn't paste or copy. Try Copy last transcript",
                        MessageKind::Error,
                        4.0,
                    ),
                }
            }
            Ok(_) => Pill::message("Didn't catch that", MessageKind::Warn, 2.6),
            Err(DictationError::Transcribe(error)) => {
                Pill::message(error.to_string(), MessageKind::Error, 3.5)
            }
            Err(DictationError::Recording(_)) => {
                Pill::message("Transcription failed", MessageKind::Error, 2.6)
            }
        };
        (!self.recording()).then_some(pill)
    }
}
#[derive(Debug, thiserror::Error)]
pub enum StartError {
    #[error(transparent)]
    Blocked(#[from] Blocked),
    #[error("No microphone found")]
    Microphone(#[from] RecordError),
}
#[derive(Debug, thiserror::Error)]
pub enum DictationError {
    #[error("{0}")]
    Transcribe(#[from] TranscribeError),
    #[error("Transcription failed")]
    Recording(#[from] RecordError),
}

#[cfg(test)]
mod tests {
    // Failure modes: a completion while recording steals the pill; an empty
    // transcript replaces the last one; copy-only delivery claims a paste; a
    // failed copy claims the text is on the clipboard or loses the transcript.
    use super::*;

    fn completed(delivery: Delivery) -> (Controller, Option<Pill>) {
        let mut controller = Controller::default();
        let pill = controller.complete(Ok(Dictation {
            text: "hello".into(),
            delivery,
            spoken: Duration::from_secs(1),
        }));
        (controller, pill)
    }

    #[test]
    fn delivery_selects_the_pill_and_keeps_the_transcript() {
        let (controller, pill) = completed(Delivery::Pasted);
        assert!(matches!(pill, Some(Pill::Done)));
        assert_eq!(controller.last_transcript.as_deref(), Some("hello"));
        for (delivery, expected) in [
            (Delivery::FocusChanged, "You switched windows"),
            (Delivery::Copied, "Press Ctrl + V to paste"),
            (Delivery::Failed, "Couldn't paste or copy"),
        ] {
            let (controller, pill) = completed(delivery);
            assert_eq!(controller.last_transcript.as_deref(), Some("hello"));
            match pill {
                Some(Pill::Message { text, .. }) => {
                    assert!(text.contains(expected), "{text}");
                    assert_eq!(delivery == Delivery::Failed, !text.starts_with("Copied"));
                }
                _ => panic!("{delivery:?} must explain the copy"),
            }
        }
    }

    #[test]
    fn a_blocked_route_never_starts_recording() {
        let mut controller = Controller::default();
        for reason in [Blocked::NoLogin, Blocked::NoModel, Blocked::NoEngine] {
            let started = controller.start(&Settings::default(), || Err(reason));
            assert!(matches!(started, Err(StartError::Blocked(r)) if r == reason));
            assert!(!controller.busy());
        }
    }

    #[test]
    fn empty_transcripts_keep_the_previous_one() {
        let mut controller = Controller {
            last_transcript: Some("before".into()),
            ..Controller::default()
        };
        let pill = controller.complete(Ok(Dictation {
            text: "  ".into(),
            delivery: Delivery::Pasted,
            spoken: Duration::from_secs(1),
        }));
        assert!(matches!(pill, Some(Pill::Message { .. })));
        assert_eq!(controller.last_transcript.as_deref(), Some("before"));
    }

    fn hello() -> Result<Dictation, DictationError> {
        Ok(Dictation {
            text: "hello".into(),
            delivery: Delivery::Pasted,
            spoken: Duration::from_secs(1),
        })
    }
    fn begun(controller: &mut Controller, mode: Mode) -> Job {
        let job = Job::default();
        controller.begin(job.clone(), mode);
        job
    }

    #[test]
    fn cancelling_drops_every_local_job_and_no_later_one() {
        let mut controller = Controller::default();
        assert!(controller.cancel_transcribing().is_none());
        let (first, second) = (
            begun(&mut controller, Mode::Local),
            begun(&mut controller, Mode::Local),
        );
        assert!(matches!(controller.cancel_transcribing(), Some(Pill::Idle)));
        assert!(!controller.busy());
        for job in [&first, &second] {
            assert!(job.cancelled().load(Ordering::Acquire));
            assert!(!job.claim(), "a cancelled job never delivers");
        }

        let newer = begun(&mut controller, Mode::Local);
        assert!(!newer.cancelled().load(Ordering::Acquire));
        for stale in [&first, &second, &first] {
            assert!(!controller.settle(stale));
        }
        assert_eq!(controller.in_flight(), 1);
        assert!(newer.claim() && controller.settle(&newer));
        assert!(matches!(controller.complete(hello()), Some(Pill::Done)));
        assert!(!controller.busy());
    }

    #[test]
    fn a_job_that_is_already_pasting_and_cloud_jobs_are_not_cancelled() {
        let mut controller = Controller::default();
        let cloud = begun(&mut controller, Mode::Cloud);
        assert!(controller.cancel_transcribing().is_none());
        assert!(!cloud.cancelled().load(Ordering::Acquire));
        let (pasting, waiting) = (
            begun(&mut controller, Mode::Local),
            begun(&mut controller, Mode::Local),
        );
        assert!(pasting.claim());
        assert!(matches!(
            controller.cancel_transcribing(),
            Some(Pill::Transcribing)
        ));
        assert!(!controller.settle(&waiting));
        assert!(controller.settle(&pasting));
        assert!(matches!(
            controller.complete(hello()),
            Some(Pill::Transcribing)
        ));
        assert!(controller.settle(&cloud));
        assert!(matches!(controller.complete(hello()), Some(Pill::Done)));
    }

    #[cfg(unix)]
    #[test]
    fn cancelling_stops_the_running_job_and_the_one_waiting_for_the_engine() {
        use crate::local::{
            Whisper,
            download::tests::Folder,
            engine::{Engine, EngineError, Origin, tests::script},
        };
        let folder = Folder::new();
        let body = "echo run >> runs; exec sleep 60";
        let route = Route::Local(Whisper {
            engine: Engine::new(script(&folder.0, body), Origin::System),
            model: folder.0.join("m.bin"),
            english: false,
            dictionary: Vec::new(),
        });
        let mut controller = Controller::default();
        let jobs = [(); 2].map(|()| begun(&mut controller, route.mode()));
        let runs = || std::fs::read_to_string(folder.0.join("runs")).unwrap_or_default();
        let begun_at = Instant::now();
        std::thread::scope(|scope| {
            let work = jobs.each_ref().map(|job| {
                let route = &route;
                scope.spawn(move || route.transcribe(&[0; 1600], 100, "en", job.cancelled()))
            });
            while runs().is_empty() {
                assert!(
                    begun_at.elapsed() < Duration::from_secs(50),
                    "never started"
                );
                std::thread::sleep(Duration::from_millis(5));
            }
            assert!(controller.cancel_transcribing().is_some());
            assert!(!controller.busy());
            for work in work {
                assert!(matches!(
                    work.join().expect("no panic"),
                    Err(TranscribeError::Local(EngineError::Cancelled))
                ));
            }
        });
        assert!(begun_at.elapsed() < Duration::from_secs(55));
        assert_eq!(runs(), "run\n", "the waiting job never started");
        assert!(jobs.iter().all(|job| !controller.settle(job)));
    }
}
