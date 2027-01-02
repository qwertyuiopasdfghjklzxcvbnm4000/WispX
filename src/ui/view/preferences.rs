use super::{
    Sheet, accent, button, caption, heading, icon_button, keycaps, models, muted, names, notice,
    panel, ruled, title, toggle, warn,
};
use crate::{
    licenses,
    settings::Mode,
    transcribe::cleanup::MAX_DICTIONARY_ENTRIES,
    ui::{
        host::{DesktopShortcut, Model},
        options::{Message, Options, Section, Setting, Target},
        theme::{self, MEDIUM, SEMIBOLD, SPOKEN},
        widget::{Control, Glyph, Icon, Kind, Secret, Select, Signal, Tabs, TabsKind},
    },
};
use iced::{
    Center, Element, Fill, FillPortion,
    advanced::widget::Id,
    widget::{column, container, row, text, text_input},
};

#[cfg(windows)]
const STARTUP: &str = "Start with Windows";
#[cfg(not(windows))]
const STARTUP: &str = "Start when you sign in";
#[cfg(windows)]
const NEARBY: &str = "Sends up to 2,000 characters around your cursor so punctuation and wording flow. Never from password fields.";
#[cfg(not(windows))]
const NEARBY: &str = "Sends up to 2,000 characters around your cursor so punctuation and wording flow. Never from password fields. Works in apps that share text with accessibility tools.";

fn entry<'a>(
    label: &'a str,
    detail: impl text::IntoFragment<'a>,
    control: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    row![
        column![heading(label), caption(detail)]
            .spacing(5)
            .width(FillPortion(5)),
        container(control).width(FillPortion(7))
    ]
    .spacing(36)
    .padding([18, 14])
    .into()
}

pub fn sheet<'a>(
    options: &'a Options,
    model: &'a Model,
    desktop: Option<DesktopShortcut>,
) -> Sheet<'a> {
    let body = match options.section {
        Section::Transcription => transcription(options, model),
        Section::Models => models::manager(options, model),
        Section::Writing => writing(options, model),
        Section::Shortcuts => shortcuts(options, model, desktop),
        Section::App => app(options, model),
    };
    Sheet::new(
        column![
            row![
                title("Preferences").width(Fill),
                Tabs::new(
                    Id::new("sections"),
                    TabsKind::Segments,
                    options.section as usize,
                    [
                        (None, "Transcription"),
                        (None, "Models"),
                        (None, "Writing"),
                        (None, "Shortcuts"),
                        (None, "App"),
                    ],
                    |index| Message::OpenSection(Section::ALL[index])
                )
            ]
            .align_y(Center),
            options.error.as_deref().map(notice),
            body
        ]
        .spacing(22),
    )
}

fn choice<'a>(
    glyph: Glyph,
    label: &'a str,
    detail: &'a str,
    mode: Mode,
    options: &Options,
    model: &Model,
) -> Element<'a, Message> {
    let chosen = model.settings.value.mode == mode;
    let content = row![
        Icon::new(glyph, 22.0).color(if chosen { accent } else { muted }),
        column![
            row![
                heading(label).width(Fill),
                chosen.then(|| Icon::new(Glyph::Check, 18.0).color(accent))
            ]
            .align_y(Center),
            caption(detail)
        ]
        .spacing(5)
        .width(Fill)
    ]
    .spacing(14);
    let card = Control::new(
        if chosen { Kind::Chosen } else { Kind::Choice },
        container(content).center_y(Fill),
    )
    .padding([12, 18])
    .width(FillPortion(1))
    .height(112);
    if chosen {
        card.into()
    } else {
        card.on_press_maybe((!options.busy).then_some(Message::SelectMode(mode)))
            .into()
    }
}

fn speech_model<'a>(model: &'a Model) -> Element<'a, Message> {
    let settings = &model.settings.value;
    let selected = model.models.selected(settings);
    entry(
        "Speech model",
        match selected {
            Some(found) if found.english && !matches!(settings.language.as_str(), "" | "en") => {
                "This model only understands English, so your language setting is ignored."
            }
            Some(_) => "Turns your voice into text on this computer.",
            None => "WispX needs one before it can hear you.",
        },
        row![
            row![
                Icon::new(
                    if selected.is_some() {
                        Glyph::Check
                    } else {
                        Glyph::Alert
                    },
                    18.0
                )
                .color(if selected.is_some() { accent } else { warn }),
                text(selected.map_or("None yet", |found| found.name.as_str())).font(SEMIBOLD)
            ]
            .spacing(10)
            .align_y(Center)
            .width(Fill),
            button(
                Kind::Secondary,
                None,
                if selected.is_some() {
                    "Change model"
                } else {
                    "Choose a model"
                }
            )
            .on_press(Message::OpenSection(Section::Models))
        ]
        .spacing(12)
        .align_y(Center),
    )
}

fn transcription<'a>(options: &'a Options, model: &'a Model) -> Element<'a, Message> {
    let cloud = model.settings.value.mode == Mode::Cloud;
    let signed_in: Element<'a, Message> = match &options.account.email {
        Some(email) => row![
            Icon::new(Glyph::Check, 18.0).color(accent),
            Control::new(
                Kind::Row,
                Secret::new(email, SEMIBOLD, 15.0, options.email_revealed)
            )
            .padding([7, 8])
            .on_press(Message::ToggleEmail)
        ]
        .spacing(4)
        .align_y(Center)
        .into(),
        None if options.account.signed_in => row![
            Icon::new(Glyph::Check, 18.0).color(accent),
            text("Signed in").font(SEMIBOLD)
        ]
        .spacing(10)
        .align_y(Center)
        .into(),
        None => row![
            Icon::new(Glyph::Alert, 18.0).color(warn),
            text("Not signed in").font(SEMIBOLD)
        ]
        .spacing(10)
        .align_y(Center)
        .into(),
    };
    let testing = options.test_source(model);
    let source = if cloud {
        entry(
            "ChatGPT account",
            if options.account.signed_in {
                "Uses your ChatGPT login from the Codex app."
            } else {
                "Open the Codex app, sign in, then check again."
            },
            row![
                container(signed_in).width(Fill),
                button(Kind::Secondary, None, "Check again").on_press(Message::CheckAccount)
            ]
            .spacing(12)
            .align_y(Center),
        )
    } else {
        speech_model(model)
    };
    let settings = panel([
        source,
        entry(
            "Microphone",
            "The one WispX records your dictation with.",
            column![
                Select::new(
                    Id::new("microphone"),
                    &options.microphones,
                    options.microphone,
                    Message::SelectMicrophone
                ),
                row![
                    button(
                        Kind::Secondary,
                        if testing.is_some() {
                            Glyph::Stop
                        } else {
                            Glyph::Microphone
                        },
                        if testing.is_some() {
                            "Stop test"
                        } else {
                            "Test microphone"
                        }
                    )
                    .on_press(Message::TestMicrophone),
                    Signal::meter(testing.unwrap_or_default(), 24, accent)
                ]
                .spacing(18)
                .align_y(Center),
                options.test_error.map(notice)
            ]
            .spacing(12),
        ),
        entry(
            "Language",
            "Auto-detect works for most people. A hint helps with short phrases.",
            Select::new(
                Id::new("language"),
                &options.languages,
                options.language(model),
                Message::SelectLanguage,
            ),
        ),
    ]);
    column![
        row![
            choice(
                Glyph::Computer,
                "On this computer",
                "Private and offline. Your voice and text never leave this computer, and there's no account.",
                Mode::Local,
                options,
                model
            ),
            choice(
                Glyph::Cloud,
                "ChatGPT",
                "Sends your audio and text to ChatGPT, which keeps audio for 30 days. Adds clean-up and written summaries.",
                Mode::Cloud,
                options,
                model
            )
        ]
        .spacing(14),
        options.busy.then(|| notice(models::BUSY)),
        settings
    ]
    .spacing(16)
    .into()
}

fn writing<'a>(options: &'a Options, model: &'a Model) -> Element<'a, Message> {
    let settings = &model.settings.value;
    let full = settings.dictionary.len() >= MAX_DICTIONARY_ENTRIES;
    let ready = !full && !options.dictionary_entry.trim().is_empty();
    let words = settings.dictionary.iter().enumerate().map(|(index, word)| {
        row![
            text(word).font(SPOKEN).size(16).width(Fill),
            icon_button(Glyph::Close).on_press(Message::DictionaryRemove(index))
        ]
        .padding(iced::Padding::ZERO.left(4))
        .align_y(Center)
        .into()
    });
    let local = settings.mode == Mode::Local;
    column![
        if local {
            Some(
                row![
                    Icon::new(Glyph::Computer, 18.0).color(muted),
                    caption("Clean-up and nearby text need ChatGPT, so they're off while you transcribe on this computer. Your dictionary still works.")
                        .width(Fill),
                    button(Kind::Quiet, None, "Change")
                        .on_press(Message::OpenSection(Section::Transcription))
                ]
                .spacing(12)
                .padding([0, 14])
                .align_y(Center)
                .into(),
            )
        } else {
            (!options.account.chatgpt)
                .then(|| notice("Clean-up needs Codex signed in with ChatGPT."))
        },
        panel([
            toggle(
                Glyph::Writing,
                "Clean up transcripts",
                "Fixes punctuation, drops filler words, and keeps what you meant when you correct yourself.",
                settings.cleanup && !local,
                options.account.chatgpt && !local,
                Setting::Cleanup
            ),
            toggle(
                Glyph::Nearby,
                "Use nearby text",
                NEARBY,
                settings.cleanup_context && !local,
                options.account.chatgpt && settings.cleanup && !local,
                Setting::CleanupContext
            ),
            entry(
                "Dictionary",
                format!(
                    "Names, file paths and code symbols to spell exactly. {} of {MAX_DICTIONARY_ENTRIES} used.",
                    settings.dictionary.len()
                ),
                column![
                    row![
                        text_input("Add a word, spelled your way", &options.dictionary_entry)
                            .on_input_maybe((!full).then_some(Message::DictionaryInput))
                            .on_submit_maybe(ready.then_some(Message::DictionaryAdd))
                            .size(15)
                            .padding([11, 14])
                            .style(theme::input),
                        button(Kind::Secondary, Glyph::Plus, "Add")
                            .on_press_maybe(ready.then_some(Message::DictionaryAdd))
                    ]
                    .spacing(10)
                    .align_y(Center),
                    ruled(words)
                ]
                .spacing(12)
            )
        ])
    ]
    .spacing(16)
    .into()
}

fn shortcut<'a>(
    options: &'a Options,
    label: &'a str,
    hint: String,
    keys: Vec<String>,
    target: Target,
    owned: bool,
) -> Element<'a, Message> {
    let capturing = options
        .capturing
        .is_some_and(|(current, _)| current == target);
    let busy = options.capturing.is_some() && !capturing;
    let error = options
        .shortcut_error
        .as_ref()
        .filter(|(current, _)| *current == target)
        .map(|(_, error)| notice(error));
    let shown: Element<'a, Message> = if capturing {
        container(
            text("Press your shortcut…")
                .size(16)
                .font(MEDIUM)
                .style(|theme| text::Style {
                    color: Some(accent(theme)),
                }),
        )
        .center_y(40)
        .into()
    } else {
        keycaps(keys, 16.0)
    };
    entry(
        label,
        hint,
        column![
            shown,
            row![
                button(
                    Kind::Secondary,
                    (!capturing).then_some(Glyph::Keyboard),
                    if capturing { "Cancel" } else { "Change…" }
                )
                .on_press_maybe((!busy).then_some(Message::ChangeShortcut(target))),
                (!owned).then(|| {
                    button(Kind::Quiet, None, "Reset")
                        .on_press_maybe((!busy).then_some(Message::ResetShortcut(target)))
                })
            ]
            .spacing(8),
            error
        ]
        .spacing(14),
    )
}

fn shortcuts<'a>(
    options: &'a Options,
    model: &'a Model,
    desktop: Option<DesktopShortcut>,
) -> Element<'a, Message> {
    let settings = &model.settings.value;
    let owned = desktop.is_some();
    let desktop = desktop.unwrap_or_else(|| DesktopShortcut {
        bound: true,
        keys: names(&settings.hotkey),
        hint: "Hold to talk. Add Space for hands-free, or press Esc to cancel.".into(),
        listen: names(&settings.listen_hotkey),
        listen_hint: "Press once to start listening, again to stop and write notes. Esc discards."
            .into(),
        listen_trigger: String::new(),
    });
    let conflict = (!owned)
        .then(|| crate::hotkey::listen_conflict(&settings.hotkey, &settings.listen_hotkey))
        .flatten()
        .map(|reason| notice(format!("The Listen shortcut is off: {reason}")));
    column![
        conflict,
        panel([
            shortcut(
                options,
                "Dictate",
                desktop.hint,
                desktop.keys,
                Target::Dictation,
                owned
            ),
            shortcut(
                options,
                "Listen",
                desktop.listen_hint,
                desktop.listen,
                Target::Listen,
                owned
            )
        ])
    ]
    .spacing(16)
    .into()
}

fn app<'a>(options: &'a Options, model: &'a Model) -> Element<'a, Message> {
    let settings = &model.settings.value;
    column![
        panel([
            toggle(
                Glyph::Sound,
                "Play sounds",
                "A short cue when dictation starts and stops.",
                settings.sounds,
                true,
                Setting::Sounds
            ),
            toggle(
                Glyph::Lower,
                "Lower other audio while dictating",
                "Other apps play at 20% of their volume while you talk, then return to where they were.",
                settings.lower_audio,
                true,
                Setting::LowerAudio
            ),
            toggle(
                Glyph::Pill,
                "Show the idle pill",
                "Keeps a small indicator above the taskbar.",
                settings.idle_pill,
                true,
                Setting::IdlePill
            ),
            toggle(
                Glyph::Power,
                STARTUP,
                "Has WispX ready before you need it.",
                options.startup,
                true,
                Setting::Startup
            )
        ]),
        container(
            row![
                column![
                    caption(concat!("WispX ", env!("CARGO_PKG_VERSION"))),
                    caption(licenses::NOTICE),
                    caption(licenses::SOURCE)
                ]
                .spacing(2)
                .width(Fill),
                button(Kind::Secondary, Glyph::Info, "Licenses").on_press(Message::ShowLicenses)
            ]
            .spacing(24)
            .align_y(Center)
        )
        .padding([0, 14])
    ]
    .spacing(18)
    .into()
}
