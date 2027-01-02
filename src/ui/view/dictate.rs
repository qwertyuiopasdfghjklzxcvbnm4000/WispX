use super::{
    Sheet, accent, button, caption, chip, heading, keycaps, live, models, names, progress,
    section_link, title, warn,
};
use crate::{
    app::MessageKind,
    local::{
        EngineState, Problem, Stage,
        catalog::{CATALOG, LICENSE, RECOMMENDED},
        disk::size,
    },
    settings::Mode,
    ui::{
        host::{Activity, DesktopShortcut, Model},
        options::{Copied, Message, Options, Section},
        theme::{self, SPOKEN},
        widget::{Control, Glyph, Kind, Signal, Source, Theme},
    },
};
use iced::{
    Center, Color, Element, Fill, FillPortion,
    widget::{column, container, row, text},
};
use std::borrow::Cow;

const LONG_HEADLINE: usize = 30;

fn setup<'a>(model: &'a Model) -> Option<(Hero<'a>, Option<Element<'a, Message>>, Option<f32>)> {
    let models = &model.models;
    let settings = &model.settings.value;
    let resting = Hero {
        state: "Setting up",
        color: accent,
        headline: "One download to go.".into(),
        detail: String::new(),
        source: Source::Still,
        keys: false,
    };
    let missing = matches!(models.engine, EngineState::Missing);
    if missing {
        return Some((
            Hero {
                state: "Speech engine missing",
                color: warn,
                headline: "Something's missing.".into(),
                detail: models::NO_ENGINE.into(),
                ..resting
            },
            Some(
                button(Kind::Primary, Glyph::Refresh, "Look again")
                    .on_press(Message::FindEngine)
                    .into(),
            ),
            None,
        ));
    }
    if models.selected(settings).is_some() {
        return None;
    }
    let all = || {
        button(Kind::Secondary, None, "See all models")
            .on_press(Message::OpenSection(Section::Models))
    };
    if let Some(job) = &models.job {
        let pausable = job.entry.is_some() && !job.stopping();
        return Some((
            Hero {
                state: if job.entry.is_some() {
                    "Downloading"
                } else {
                    "Importing"
                },
                headline: "Getting your model.".into(),
                detail: format!(
                    "{}: {} You can close this window, and WispX will tell you when it's ready.",
                    job.name,
                    sentence(&models::stage(job))
                ),
                ..resting
            },
            Some(
                row![
                    button(Kind::Secondary, Glyph::Pause, "Pause").on_press_maybe(
                        (pausable && job.stage == Stage::Downloading)
                            .then_some(Message::PauseDownload)
                    ),
                    all()
                ]
                .spacing(10)
                .into(),
            ),
            Some(models::amount(job)),
        ));
    }
    if !models.contents.installed.is_empty() {
        return Some((
            Hero {
                state: "No model chosen",
                color: warn,
                headline: "Pick a speech model.".into(),
                detail: "You have a model ready. Choose which one WispX should use.".into(),
                ..resting
            },
            Some(
                button(Kind::Primary, Glyph::Model, "Choose a model")
                    .on_press(Message::OpenSection(Section::Models))
                    .into(),
            ),
            None,
        ));
    }
    let paused = CATALOG
        .iter()
        .filter_map(|entry| Some((entry, *models.contents.partial.get(entry.id)?)))
        .max_by_key(|(_, done)| *done);
    let entry = paused.map_or(RECOMMENDED, |(entry, _)| entry);
    let problem = models
        .problem
        .as_ref()
        .map(|problem| sentence(&problem.text));
    Some((
        Hero {
            state: match (&models.problem, paused) {
                (Some(Problem { id: None, .. }), _) => "Import stopped",
                (Some(_), _) => "Download stopped",
                (None, Some(_)) => "Download paused",
                _ => "Setting up",
            },
            color: if problem.is_some() { warn } else { accent },
            detail: problem.unwrap_or_else(|| match paused {
                Some((entry, done)) => format!(
                    "You have {} of {} for {}. Pick up where you left off.",
                    size(done),
                    size(entry.size),
                    entry.name
                ),
                None => format!(
                    "WispX turns your voice into text right here, without an account. It needs a speech model first. {} is {}, works in many languages and is free under the {LICENSE}.",
                    entry.name,
                    size(entry.size)
                ),
            }),
            ..resting
        },
        Some(
            row![
                button(
                    Kind::Primary,
                    Glyph::Download,
                    if paused.is_some() {
                        "Resume download"
                    } else {
                        "Download Small"
                    }
                )
                .on_press_maybe(models.idle().then_some(Message::DownloadModel(entry.id))),
                all()
            ]
            .spacing(10)
            .into(),
        ),
        paused.map(|(entry, done)| done as f32 / entry.size as f32),
    ))
}

struct Hero<'a> {
    state: &'a str,
    color: fn(&Theme) -> Color,
    headline: Cow<'a, str>,
    detail: String,
    source: Source,
    keys: bool,
}

fn sentence(text: &str) -> String {
    let text = text.trim();
    if text.ends_with(['.', '?', '!', '…']) {
        text.to_owned()
    } else {
        format!("{text}.")
    }
}

fn hero<'a>(
    options: &Options,
    model: &'a Model,
    shortcut: &str,
    unbound: Option<String>,
) -> Hero<'a> {
    let resting = Hero {
        state: "Ready",
        color: accent,
        headline: "Ready when you are.".into(),
        detail: "Hold the keys, speak, and let go. Your words appear at the cursor.".into(),
        source: Source::Still,
        keys: true,
    };
    let cloud = model.settings.value.mode == Mode::Cloud;
    if cloud && !options.account.signed_in && matches!(model.activity, Activity::Idle) {
        return Hero {
            state: "Not signed in",
            color: warn,
            headline: "Sign in to start.".into(),
            detail: "WispX transcribes with the ChatGPT login from your Codex app. Open Codex, sign in, then check again.".into(),
            keys: false,
            ..resting
        };
    }
    if let (Some(hint), Activity::Idle) = (unbound, &model.activity) {
        return Hero {
            state: "Shortcut not set",
            color: warn,
            headline: "Almost ready.".into(),
            detail: hint,
            keys: false,
            ..resting
        };
    }
    match &model.activity {
        Activity::Idle => resting,
        Activity::Recording(levels) => Hero {
            state: "Recording",
            color: live,
            headline: "Listening to you.".into(),
            detail: "Let go to finish. Add Space to keep going hands-free, or press Esc to cancel."
                .into(),
            source: Source::Live(levels.clone()),
            keys: false,
        },
        Activity::HandsFree(levels) => Hero {
            state: "Hands-free",
            color: live,
            headline: "Listening to you.".into(),
            detail: format!("Press {shortcut} again to finish, or Esc to cancel."),
            source: Source::Live(levels.clone()),
            keys: false,
        },
        Activity::Transcribing => Hero {
            state: "Transcribing",
            headline: "Writing it down.".into(),
            detail: if cloud {
                "Turning your recording into text. You can already start the next one.".into()
            } else {
                "Turning your recording into text on this computer. You can already start the next one.".into()
            },
            source: Source::Working,
            keys: false,
            ..resting
        },
        Activity::Done => Hero {
            state: "Typed",
            headline: "Typed at your cursor.".into(),
            detail: "Hold the keys again whenever you're ready.".into(),
            ..resting
        },
        Activity::Notice { text, kind } => Hero {
            state: match kind {
                MessageKind::Error => "Something went wrong",
                MessageKind::Warn => "Heads up",
                MessageKind::Info | MessageKind::Success => "Ready",
            },
            color: match kind {
                MessageKind::Error => live,
                MessageKind::Warn => warn,
                MessageKind::Info | MessageKind::Success => accent,
            },
            headline: sentence(text).into(),
            detail: "Hold the keys to try again.".into(),
            ..resting
        },
    }
}

pub fn sheet<'a>(
    options: &'a Options,
    model: &'a Model,
    desktop: Option<DesktopShortcut>,
) -> Sheet<'a> {
    let settings = &model.settings.value;
    let (keys, unbound) = match desktop {
        Some(desktop) if !desktop.bound => (Vec::new(), Some(desktop.hint)),
        Some(desktop) => (desktop.keys, None),
        None => (names(&settings.hotkey), None),
    };
    let unset = unbound.is_some();
    let local = settings.mode == Mode::Local;
    let onboarding = (local && matches!(model.activity, Activity::Idle | Activity::Notice { .. }))
        .then(|| setup(model))
        .flatten();
    let (hero, prepared, amount) = match onboarding {
        Some((hero, action, amount)) => (hero, Some(action), amount),
        None => (hero(options, model, &keys.join(" + "), unbound), None, None),
    };
    let signed_in = local || options.account.signed_in;
    let action: Option<Element<'a, Message>> = if let Some(action) = prepared {
        action
    } else if local && matches!(model.activity, Activity::Transcribing) {
        let label = if model.transcribing > 1 {
            "Cancel all"
        } else {
            "Cancel"
        };
        Some(
            button(Kind::Secondary, Glyph::Close, label)
                .on_press(Message::CancelTranscribing)
                .into(),
        )
    } else if signed_in && unset {
        matches!(model.activity, Activity::Idle).then(|| {
            button(Kind::Secondary, Glyph::Keyboard, "Open shortcuts")
                .on_press(Message::OpenSection(Section::Shortcuts))
                .into()
        })
    } else if signed_in {
        (hero.keys && !keys.is_empty()).then(|| {
            row![
                keycaps(keys, 17.0),
                caption("Space for hands-free · Esc to cancel")
            ]
            .spacing(18)
            .align_y(Center)
            .into()
        })
    } else {
        Some(
            button(Kind::Primary, Glyph::Refresh, "Check again")
                .on_press(Message::CheckAccount)
                .into(),
        )
    };
    let size = if hero.headline.chars().count() > LONG_HEADLINE {
        32
    } else {
        50
    };
    let stage = Control::new(
        Kind::Card,
        column![
            column![
                chip(hero.state, hero.color),
                container(title(hero.headline).size(size))
                    .padding(iced::Padding::ZERO.top(7).bottom(4)),
                text(hero.detail)
                    .size(16)
                    .line_height(1.45)
                    .style(theme::muted)
                    .width(Fill)
            ]
            .spacing(12),
            match amount {
                Some(amount) => Element::from(container(progress(amount, Fill)).center_y(64)),
                None => Signal::wave(
                    hero.source,
                    if action.is_some() { 64.0 } else { 124.0 },
                    hero.color
                )
                .into(),
            },
            action.map(|action| container(action).center_y(40))
        ]
        .spacing(20),
    )
    .padding(iced::Padding::from([30, 36]).bottom(28))
    .width(Fill);

    let last: Element<'a, Message> = match model.last.as_deref() {
        Some(last) => {
            let copied = options.copied == Some(Copied::Last);
            column![
                text(last).font(SPOKEN).size(18).line_height(1.5),
                button(
                    Kind::Secondary,
                    if copied { Glyph::Check } else { Glyph::Copy },
                    if copied { "Copied" } else { "Copy" }
                )
                .on_press(Message::Copy(Copied::Last))
            ]
            .spacing(16)
            .into()
        }
        None => text("What you say next will be here, ready to copy again.")
            .font(SPOKEN)
            .size(18)
            .line_height(1.5)
            .style(theme::muted)
            .into(),
    };
    let engine = match settings.mode {
        Mode::Cloud => "ChatGPT".to_owned(),
        Mode::Local if matches!(model.models.engine, EngineState::Missing) => {
            "Speech engine missing".into()
        }
        Mode::Local => match model.models.selected(settings) {
            Some(found) => format!("On this computer · {}", found.name),
            None => "Needs a speech model".into(),
        },
    };
    let setup = column![
        section_link(
            if local { Glyph::Computer } else { Glyph::Cloud },
            "Engine",
            engine,
            if local && model.models.selected(settings).is_none() {
                Section::Models
            } else {
                Section::Transcription
            }
        ),
        section_link(
            Glyph::Microphone,
            "Microphone",
            options.microphones[options.microphone].as_str(),
            Section::Transcription
        ),
        section_link(
            Glyph::Globe,
            "Language",
            options.languages[options.language(model)].as_str(),
            Section::Transcription
        ),
        section_link(
            Glyph::Writing,
            "Clean-up",
            match (options.account.chatgpt, settings.cleanup) {
                _ if local => "Needs ChatGPT",
                (false, _) => "Needs a ChatGPT login",
                (true, true) => "On",
                (true, false) => "Off",
            },
            Section::Writing
        ),
        section_link(
            Glyph::Dictionary,
            "Dictionary",
            match settings.dictionary.len() {
                0 => "Empty".to_owned(),
                1 => "1 word".to_owned(),
                count => format!("{count} words"),
            },
            Section::Writing
        ),
    ];
    Sheet::new(
        column![
            stage,
            row![
                column![heading("Last dictation"), last]
                    .spacing(12)
                    .width(FillPortion(6)),
                column![container(heading("Your setup")).padding([0, 12]), setup]
                    .spacing(4)
                    .width(FillPortion(5))
            ]
            .spacing(44)
        ]
        .spacing(28),
    )
}
