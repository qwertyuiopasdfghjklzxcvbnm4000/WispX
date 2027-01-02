use super::{
    accent, button, caption, chip, confirm, heading, icon_button, muted, notice, panel, progress,
};
use crate::{
    local::{
        EngineState, Job, Stage,
        catalog::{CATALOG, Entry, LICENSE},
        disk::size,
        engine::Origin,
        library::Installed,
    },
    ui::{
        host::Model,
        options::{Confirm, Message, Options},
        theme::{PILL, tokens},
        widget::{Glyph, Icon, Kind, Theme},
    },
};
use iced::{
    Border, Center, Element, Fill,
    widget::{column, container, row, space, text},
};

const STATE: f32 = 236.0;
pub const NO_ENGINE: &str = "WispX can't find its speech engine. Install WispX again, or install whisper.cpp 1.9 or newer so whisper-cli is on your PATH.";
pub const BUSY: &str = "Finish the recording or notes you're working on, then change this.";

pub fn stage(job: &Job) -> String {
    match job.stage {
        _ if job.stopping() => "Stopping…".into(),
        Stage::Downloading => format!("{} of {}", size(job.done), size(job.total)),
        Stage::Copying => format!("Copying {} of {}", size(job.done), size(job.total)),
        Stage::Checking => "Checking the download…".into(),
        Stage::Testing => "Trying it out…".into(),
    }
}

pub fn amount(job: &Job) -> f32 {
    match job.stage {
        Stage::Testing => 1.0,
        _ => job.progress(),
    }
}

fn rating<'a>(label: &'a str, level: u8) -> Element<'a, Message> {
    let dots = row((1..=5).map(|dot| {
        container(space())
            .width(6)
            .height(6)
            .style(move |theme: &Theme| {
                let t = tokens(theme);
                container::Style {
                    background: Some(
                        if dot <= level {
                            t.accent
                        } else {
                            t.line_strong
                        }
                        .into(),
                    ),
                    border: Border {
                        radius: PILL.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }
            })
            .into()
    }))
    .spacing(4);
    row![caption(label), dots].spacing(8).align_y(Center).into()
}

fn running<'a>(job: &Job) -> Element<'a, Message> {
    let id = job.entry.map(|entry| entry.id);
    let waiting = job.stopping();
    let pausable = job.stage == Stage::Downloading && !waiting;
    column![
        progress(amount(job), Fill),
        row![
            caption(stage(job)).width(Fill),
            id.map(|_| {
                icon_button(Glyph::Pause).on_press_maybe(pausable.then_some(Message::PauseDownload))
            }),
            icon_button(Glyph::Close)
                .on_press_maybe((!waiting).then_some(Message::CancelDownload(id)))
        ]
        .align_y(Center)
    ]
    .spacing(6)
    .into()
}

fn kept<'a>(options: &Options, id: &str, chosen: bool) -> Element<'a, Message> {
    let free = !options.busy;
    row![
        space::horizontal(),
        if chosen {
            chip("In use", accent)
        } else {
            button(Kind::Secondary, None, "Use this")
                .on_press_maybe(free.then(|| Message::UseModel(id.to_owned())))
                .into()
        },
        icon_button(Glyph::Trash)
            .on_press_maybe(free.then(|| Message::AskDeleteModel(id.to_owned())))
    ]
    .spacing(6)
    .align_y(Center)
    .into()
}

fn deleting(options: &Options, id: &str) -> bool {
    options.confirming == Some(Confirm::DeleteModel) && options.deleting.as_deref() == Some(id)
}

fn entry<'a>(
    options: &'a Options,
    model: &'a Model,
    entry: &'static Entry,
) -> Element<'a, Message> {
    if deleting(options, entry.id) {
        return container(confirm(
            format!("Delete {}? You can download it again.", entry.name),
            "Keep it",
            "Delete model",
        ))
        .padding([16, 14])
        .into();
    }
    let models = &model.models;
    let chosen = model.settings.value.model == entry.id;
    let installed = models.contents.installed.iter().any(|m| m.id == entry.id);
    let job = models.job.as_ref().filter(|job| job.entry == Some(entry));
    let partial = models.contents.partial.get(entry.id);
    let state: Element<'a, Message> = match (job, partial) {
        (Some(job), _) => running(job),
        _ if installed => kept(options, entry.id, chosen),
        (None, Some(&done)) => column![
            progress(done as f32 / entry.size as f32, Fill),
            row![
                caption(format!("Paused at {}", size(done))).width(Fill),
                button(Kind::Secondary, None, "Resume")
                    .on_press_maybe(models.idle().then_some(Message::DownloadModel(entry.id))),
                icon_button(Glyph::Close).on_press(Message::CancelDownload(Some(entry.id)))
            ]
            .align_y(Center)
        ]
        .spacing(6)
        .into(),
        (None, None) => row![
            space::horizontal(),
            button(
                if entry.recommended() && models.contents.installed.is_empty() {
                    Kind::Primary
                } else {
                    Kind::Secondary
                },
                Glyph::Download,
                "Download"
            )
            .on_press_maybe(models.idle().then_some(Message::DownloadModel(entry.id)))
        ]
        .into(),
    };
    let problem = models
        .problem
        .as_ref()
        .filter(|problem| problem.id == Some(entry.id))
        .map(|problem| notice(format!("{}.", problem.text)));
    column![
        row![
            column![
                row![
                    heading(entry.name),
                    entry.recommended().then(|| chip("Start here", accent))
                ]
                .spacing(10)
                .align_y(Center),
                text(entry.about).size(14).line_height(1.4),
                row![
                    caption(format!(
                        "{} · {} · {LICENSE}",
                        size(entry.size),
                        if entry.english {
                            "English only"
                        } else {
                            "Many languages"
                        }
                    )),
                    row![
                        rating("Speed", entry.speed),
                        rating("Accuracy", entry.accuracy)
                    ]
                    .spacing(18)
                ]
                .spacing(18)
                .wrap()
                .vertical_spacing(4)
            ]
            .spacing(6)
            .width(Fill),
            container(state).width(STATE)
        ]
        .spacing(24)
        .align_y(Center),
        problem
    ]
    .spacing(12)
    .padding([16, 14])
    .into()
}

fn imported<'a>(
    options: &'a Options,
    model: &'a Model,
    found: &'a Installed,
) -> Element<'a, Message> {
    if deleting(options, &found.id) {
        return container(confirm(
            format!(
                "Delete {}? Your original file stays where it is.",
                found.name
            ),
            "Keep it",
            "Delete copy",
        ))
        .padding([16, 14])
        .into();
    }
    row![
        column![
            heading(found.name.as_str()),
            caption(format!(
                "{} · {} · Imported by you",
                size(found.size),
                if found.english {
                    "English only"
                } else {
                    "Many languages"
                }
            ))
        ]
        .spacing(6)
        .width(Fill),
        container(kept(
            options,
            &found.id,
            model.settings.value.model == found.id
        ))
        .width(STATE)
    ]
    .spacing(24)
    .align_y(Center)
    .padding([16, 14])
    .into()
}

fn import<'a>(model: &'a Model) -> Element<'a, Message> {
    let models = &model.models;
    let job = models.job.as_ref().filter(|job| job.entry.is_none());
    let ready = matches!(models.engine, EngineState::Ready(_));
    let state: Element<'a, Message> = match job {
        Some(job) => running(job),
        None => row![
            space::horizontal(),
            button(
                Kind::Secondary,
                Glyph::Import,
                if models.picking {
                    "Choosing…"
                } else {
                    "Import…"
                }
            )
            .on_press_maybe((ready && models.idle()).then_some(Message::ImportModel))
        ]
        .into(),
    };
    let problem = models
        .problem
        .as_ref()
        .filter(|problem| problem.id.is_none())
        .map(|problem| notice(format!("{}.", problem.text.trim_end_matches('.'))));
    column![
        row![
            column![
                heading(job.map_or("Your own model", |job| job.name.as_str())),
                caption("A whisper.cpp model in GGML format (.bin). WispX checks it and keeps its own copy.")
            ]
            .spacing(6)
            .width(Fill),
            container(state).width(STATE)
        ]
        .spacing(24)
        .align_y(Center),
        problem
    ]
    .spacing(12)
    .padding([16, 14])
    .into()
}

pub fn manager<'a>(options: &'a Options, model: &'a Model) -> Element<'a, Message> {
    let models = &model.models;
    let engine: Element<'a, Message> = match &models.engine {
        EngineState::Looking => caption("Looking for the speech engine…").into(),
        EngineState::Ready(engine) => row![
            Icon::new(Glyph::Check, 16.0).color(accent),
            caption(match engine.origin() {
                Origin::Bundled => {
                    "Speech engine ready. It uses your graphics card when it can, and the processor when it can't."
                }
                Origin::System => {
                    "Using whisper.cpp from your system. It uses your graphics card when it can, and the processor when it can't."
                }
            })
            .width(Fill)
        ]
        .spacing(10)
        .align_y(Center)
        .into(),
        EngineState::Missing => column![
            notice(NO_ENGINE),
            button(Kind::Secondary, Glyph::Refresh, "Look again").on_press(Message::FindEngine)
        ]
        .spacing(12)
        .into(),
    };
    let rows = CATALOG
        .iter()
        .map(|found| entry(options, model, found))
        .chain(
            models
                .contents
                .installed
                .iter()
                .filter(|found| found.entry.is_none())
                .map(|found| imported(options, model, found)),
        )
        .chain([import(model)]);
    column![
        container(engine).padding([0, 14]),
        options.busy.then(|| notice(BUSY)),
        panel(rows),
        container(
            row![
                Icon::new(Glyph::Lock, 16.0).color(muted),
                caption("Downloads come from Hugging Face, and only when you ask. After that, nothing you say leaves this computer.")
                    .width(Fill)
            ]
            .spacing(10)
            .align_y(Center)
        )
        .padding([0, 14])
    ]
    .spacing(16)
    .into()
}
