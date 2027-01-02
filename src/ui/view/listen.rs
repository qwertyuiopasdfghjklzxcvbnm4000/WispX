use super::{
    Sheet, accent, button, caption, chip, confirm, empty, heading, keycaps, live, models, muted,
    names, notice, progress, rule, title, toggle, warn,
};
use crate::{
    listen::{Stage, SummaryState, assembly::clock, notes::Summary},
    local::EngineState,
    settings::Mode,
    ui::{
        host::{DesktopShortcut, Model},
        listen::{ListenPage, NotesPage},
        options::{Confirm, Message, NotesTab, Options, Section, Setting},
        theme::{self, MEDIUM, SEMIBOLD, SPOKEN},
        widget::{Control, Glyph, Icon, Kind, Select, Signal, Tabs, TabsKind},
    },
};
use iced::{
    Center, Element, Fill, FillPortion,
    advanced::widget::Id,
    widget::{Column, column, container, row, space, text},
};

pub fn sheet<'a>(
    options: &'a Options,
    model: &'a Model,
    desktop: Option<DesktopShortcut>,
) -> Sheet<'a> {
    match (options.listen.stage, &options.listen.notes) {
        (Stage::Setup, _) => setup(options, model, desktop),
        (Stage::Notes, Some(notes)) => written(options, notes),
        _ => session(options, &options.listen),
    }
}

fn setup<'a>(
    options: &'a Options,
    model: &'a Model,
    desktop: Option<DesktopShortcut>,
) -> Sheet<'a> {
    let settings = &model.settings.value;
    let keys = match desktop {
        Some(desktop) if desktop.listen_trigger.is_empty() => Vec::new(),
        Some(desktop) => desktop.listen,
        None => settings
            .listen_shortcut()
            .map_or_else(Vec::new, |key| names(&key)),
    };
    let local = settings.mode == Mode::Local;
    let ready = options.ready(model);
    let warning = match (local, options.account.signed_in, options.account.chatgpt) {
        (false, false, _) => Some("Sign in to the Codex app first, then come back here."),
        (false, true, false) => Some(
            "Formatting and summaries need Codex signed in with ChatGPT. You'll still get the transcript.",
        ),
        _ => None,
    };
    let missing = (local && !ready).then(|| {
        row![
            container(notice(match model.models.engine {
                EngineState::Missing => models::NO_ENGINE,
                EngineState::Looking => "Getting the speech engine ready…",
                EngineState::Ready(_) => "Listen needs a speech model before it can start.",
            }))
            .width(Fill),
            button(Kind::Primary, Glyph::Model, "Choose a model")
                .on_press(Message::OpenSection(Section::Models))
        ]
        .spacing(14)
        .align_y(Center)
    });
    let pitch = column![
        title("Turn a conversation into notes."),
        text(if local {
            "WispX listens to what's playing and writes it all down on this computer. You get a transcript with the key moments picked out."
        } else {
            "WispX listens to what's playing on this computer, then writes a transcript, a summary, decisions and action items."
        })
            .size(16)
            .line_height(1.5)
            .style(theme::muted),
        row![
            button(Kind::Primary, Glyph::Listen, "Start listening")
                .on_press_maybe(ready.then_some(Message::StartListening)),
            (!keys.is_empty()).then(|| keycaps(keys, 13.0))
        ]
        .spacing(18)
        .align_y(Center),
    ]
    .spacing(20)
    .width(FillPortion(6));
    let sources = Control::new(
        Kind::Card,
        column![
            column![
                row![
                    Icon::new(Glyph::Sound, 18.0).color(muted),
                    heading("Computer audio")
                ]
                .spacing(10)
                .align_y(Center),
                Select::new(
                    Id::new("listen-output"),
                    &options.outputs.names,
                    options.outputs.selected,
                    Message::SelectListenOutput
                ),
                caption("Everything playing on this output, including other apps.")
            ]
            .spacing(10)
            .padding(14),
            rule(),
            toggle(
                Glyph::Microphone,
                "Include my microphone",
                "Adds your side of the conversation.",
                settings.listen_include_microphone,
                true,
                Setting::ListenMicrophone
            ),
            settings.listen_include_microphone.then(|| {
                column![
                    Select::new(
                        Id::new("listen-microphone"),
                        &options.listen_microphones.names,
                        options.listen_microphones.selected,
                        Message::SelectListenMicrophone
                    ),
                    caption("Wear headphones so the call isn't picked up twice. WispX doesn't cancel echo.")
                ]
                .spacing(10)
                .padding(iced::Padding {
                    top: 0.0,
                    right: 14.0,
                    bottom: 14.0,
                    left: 14.0,
                })
            })
        ],
    )
    .padding(8)
    .width(FillPortion(5));
    Sheet::new(
        column![
            warning.map(notice),
            missing,
            options.listen_error.as_deref().map(notice),
            row![pitch, sources].spacing(44),
            row![
                Icon::new(Glyph::Lock, 18.0).color(muted),
                caption(if local {
                    "Everything stays on this computer, and nothing is saved until you save it. Written summaries, decisions and action items need ChatGPT, which you can turn on in Preferences."
                } else {
                    "Audio goes to ChatGPT for transcription, and the transcript for formatting and the summary. Nothing is saved until you save it."
                })
                    .width(Fill)
            ]
            .spacing(12)
            .align_y(Center)
        ]
        .spacing(28),
    )
}

fn session<'a>(options: &'a Options, page: &'a ListenPage) -> Sheet<'a> {
    let listening = page.stage == Stage::Listening;
    let step = match page.stage {
        Stage::Finishing => 1,
        Stage::Formatting => 2,
        _ => 3,
    };
    let inputs = Column::with_children(page.inputs.iter().map(|input| {
        row![
            Signal::meter(input.signal.clone(), 12, live),
            column![
                text(input.label).size(14).font(SEMIBOLD),
                caption(&input.device)
            ]
        ]
        .spacing(14)
        .align_y(Center)
        .into()
    }))
    .spacing(10);
    let progress = column![
        progress(page.progress.max(0.03), 260),
        caption(match page.stage {
            Stage::Finishing if page.local => "Transcribing the last parts on this computer.",
            Stage::Finishing => "Waiting for the last parts to come back.",
            Stage::Formatting if page.local => "Applying your dictionary.",
            Stage::Formatting => "Fixing punctuation, paragraphs and names.",
            _ if page.local => "Picking out the parts that say the most.",
            _ => "Pulling out decisions and action items.",
        })
    ]
    .spacing(10);
    let header = column![
        row![
            column![
                if listening {
                    chip("Listening", live)
                } else {
                    chip(format!("Step {step} of 3"), accent)
                },
                if listening {
                    title(clock(page.elapsed.as_millis() as u64)).size(50)
                } else {
                    title(page.step.trim_end_matches('…').to_owned() + ".")
                }
            ]
            .spacing(12)
            .width(Fill),
            if listening {
                Element::from(inputs)
            } else {
                progress.into()
            }
        ]
        .spacing(32)
        .align_y(iced::Bottom),
        (!page.status.is_empty()).then(|| notice(&page.status)),
        options.listen_error.as_deref().map(notice),
        rule()
    ]
    .spacing(18);
    let lines: Element<'a, Message> = if page.lines.is_empty() {
        empty(
            Glyph::Voice,
            if listening {
                "Waiting for speech."
            } else {
                "No speech yet."
            },
            "A rough draft appears here as people talk. It's formatted when you finish.",
            None,
        )
    } else {
        Column::with_children(page.lines.iter().map(|line| {
            row![
                container(caption(&line.time))
                    .width(56)
                    .padding(iced::Padding::ZERO.top(if line.gap { 0 } else { 4 })),
                if line.gap {
                    text(&line.text).size(14).style(theme::warn)
                } else {
                    text(&line.text)
                        .font(SPOKEN)
                        .size(17)
                        .line_height(1.5)
                        .style(if listening { text::base } else { theme::muted })
                }
                .width(Fill)
            ]
            .spacing(16)
            .align_y(iced::Alignment::Start)
            .into()
        }))
        .spacing(14)
        .into()
    };
    let footer = if options.confirming == Some(Confirm::DiscardListen) {
        confirm(
            "Discard this session? Nothing is kept.",
            "Keep listening",
            "Discard session",
        )
    } else {
        row![
            listening.then(|| {
                button(
                    Kind::Primary,
                    Glyph::Stop,
                    if page.local {
                        "Stop & write notes"
                    } else {
                        "Stop & summarize"
                    },
                )
                .on_press(Message::StopListening)
            }),
            button(Kind::Quiet, None, "Discard").on_press(Message::Ask(Confirm::DiscardListen)),
            caption(if listening {
                "You can go back to your call. The pill shows WispX is still listening."
            } else {
                "You can close this window. WispX tells you when the notes are ready."
            })
            .width(Fill)
            .align_x(iced::Right)
        ]
        .spacing(10)
        .align_y(Center)
        .into()
    };
    Sheet {
        header: Some(header.into()),
        body: lines,
        footer: Some(footer),
        follow: listening && !page.lines.is_empty(),
    }
}

fn list<'a>(label: &'a str, items: Vec<Element<'a, Message>>) -> Option<Column<'a, Message>> {
    (!items.is_empty()).then(|| {
        column![heading(label), Column::with_children(items).spacing(12)]
            .spacing(14)
            .width(Fill)
    })
}

fn highlights(summary: &Summary) -> Element<'_, Message> {
    let quotes = summary.highlights.iter().map(|highlight| {
        let (time, said) = highlight
            .strip_prefix('[')
            .and_then(|rest| rest.split_once("] "))
            .unwrap_or(("", highlight));
        row![
            container(caption(time))
                .width(56)
                .padding(iced::Padding::ZERO.top(4)),
            text(said)
                .font(SPOKEN)
                .size(19)
                .line_height(1.5)
                .width(Fill)
        ]
        .spacing(16)
        .into()
    });
    column![
        heading("Key moments"),
        Column::with_children(quotes).spacing(16),
        caption("Quoted word for word and picked on this computer. They can miss things, so check the transcript. Written summaries, decisions and action items need ChatGPT.")
    ]
    .spacing(20)
    .into()
}

fn summary_body(summary: &Summary) -> Element<'_, Message> {
    let decisions = summary
        .decisions
        .iter()
        .map(|decision| {
            row![
                Icon::new(Glyph::Check, 18.0).color(accent),
                text(decision).line_height(1.45).width(Fill)
            ]
            .spacing(10)
            .into()
        })
        .collect();
    let tasks = summary
        .action_items
        .iter()
        .map(|item| {
            row![
                Icon::new(Glyph::Task, 18.0).color(accent),
                column![
                    text(&item.task).line_height(1.45),
                    (!item.owner.is_empty()).then(|| {
                        text(&item.owner)
                            .size(13)
                            .font(MEDIUM)
                            .style(|theme| text::Style {
                                color: Some(accent(theme)),
                            })
                    })
                ]
                .spacing(3)
                .width(Fill)
            ]
            .spacing(10)
            .into()
        })
        .collect::<Vec<_>>();
    if !summary.highlights.is_empty() {
        return highlights(summary);
    }
    let nothing = summary.decisions.is_empty() && summary.action_items.is_empty();
    column![
        text(&summary.tldr).font(SPOKEN).size(21).line_height(1.5),
        summary.coverage.as_deref().map(caption),
        row![list("Decisions", decisions), list("Action items", tasks)].spacing(44),
        nothing.then(|| caption("No decisions or action items were mentioned."))
    ]
    .spacing(26)
    .into()
}

fn written<'a>(options: &'a Options, notes: &'a NotesPage) -> Sheet<'a> {
    let body: Element<'a, Message> = match (options.notes_tab, &notes.summary) {
        (NotesTab::Transcript, _) => column![
            notes.transcript_note.as_deref().map(notice),
            row![
                caption(if options.show_raw {
                    "The original transcript, exactly as it came back."
                } else if options.listen.local {
                    "Transcribed on this computer, with your dictionary's spellings."
                } else {
                    "Punctuation, paragraphs and names cleaned up. Nothing added."
                })
                .width(Fill),
                button(
                    Kind::Secondary,
                    None,
                    if options.show_raw {
                        "Show formatted"
                    } else {
                        "Show original"
                    }
                )
                .on_press_maybe((notes.raw != notes.transcript).then_some(Message::ToggleRaw))
            ]
            .spacing(16)
            .align_y(Center),
            text(if options.show_raw {
                &notes.raw
            } else {
                &notes.transcript
            })
            .font(SPOKEN)
            .size(17)
            .line_height(1.55)
        ]
        .spacing(18)
        .into(),
        (_, SummaryState::Pending) => empty(
            Glyph::Writing,
            "Writing the summary.",
            "The transcript is ready in the other tab.",
            None,
        ),
        (_, SummaryState::Ready(summary)) => summary_body(summary),
        (_, SummaryState::Failed(error)) => empty(
            Glyph::Alert,
            "Couldn't write a summary.",
            if options.listen.can_retry {
                format!("{error}. Your transcript is kept and can still be copied or saved.")
            } else {
                "This session used ChatGPT. Switch back to ChatGPT in Preferences to try again. Your transcript is kept.".into()
            },
            Some(
                button(Kind::Secondary, Glyph::Refresh, "Try again")
                    .on_press_maybe(options.listen.can_retry.then_some(Message::RetrySummary)),
            ),
        ),
        (_, SummaryState::NoSpeech) => empty(
            Glyph::Voice,
            "No speech was heard.",
            "There's nothing to summarize. Check the audio output and try a new session.",
            None,
        ),
        (_, SummaryState::NoTranscript(error)) => empty(
            Glyph::Alert,
            "No transcript could be recovered.",
            format!("{error} The transcript shows any missing parts."),
            None,
        ),
    };
    let header = column![
        row![
            title(&notes.title).width(Fill),
            if notes.saved.is_some() {
                chip("Saved", accent)
            } else if notes.unsaved() {
                chip("Not saved", warn)
            } else {
                space().into()
            }
        ]
        .spacing(20)
        .align_y(Center),
        caption(&notes.details),
        Tabs::new(
            Id::new("notes"),
            TabsKind::Segments,
            options.notes_tab as usize,
            [
                (
                    None,
                    if options.listen.local {
                        "Highlights"
                    } else {
                        "Summary"
                    }
                ),
                (None, "Transcript")
            ],
            |index| {
                Message::ShowTab(if index == 0 {
                    NotesTab::Summary
                } else {
                    NotesTab::Transcript
                })
            }
        )
    ]
    .spacing(14);
    let footer = if options.confirming == Some(Confirm::CloseNotes) {
        confirm(
            "Close these notes? They aren't saved.",
            "Keep them",
            "Close notes",
        )
    } else {
        row![
            button(
                Kind::Primary,
                Glyph::Save,
                if options.listen.saving {
                    "Saving…"
                } else {
                    "Save notes"
                }
            )
            .on_press_maybe((!options.listen.saving).then_some(Message::SaveNotes)),
            button(
                Kind::Secondary,
                Glyph::Copy,
                match options.notes_tab {
                    NotesTab::Summary if options.listen.local => "Copy highlights",
                    NotesTab::Summary => "Copy summary",
                    NotesTab::Transcript => "Copy transcript",
                }
            )
            .on_press_maybe(options.can_copy_notes().then_some(Message::CopyNotes)),
            space::horizontal(),
            button(Kind::Quiet, Glyph::Plus, "New session").on_press(Message::NewSession)
        ]
        .spacing(10)
        .into()
    };
    Sheet {
        header: Some(header.into()),
        body: column![
            notes.warning.as_deref().map(notice),
            options.listen_error.as_deref().map(notice),
            body,
            notes
                .saved
                .as_deref()
                .map(|path| caption(format!("Saved to {path}")))
        ]
        .spacing(24)
        .into(),
        footer: Some(footer),
        follow: false,
    }
}
