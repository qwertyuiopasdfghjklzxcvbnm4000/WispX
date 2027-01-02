use super::{Sheet, button, caption, confirm, empty, heading, notice, title};
use crate::{
    stats,
    ui::{
        chart::{ceiling, chart, number},
        host::Model,
        options::{Confirm, Message, Options},
        theme::{self, DISPLAY},
        widget::{Control, Glyph, Kind},
    },
};
use iced::{
    Element, Fill,
    widget::{column, container, row, space, text},
};

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn figure<'a>(value: u64, label: &'a str) -> Element<'a, Message> {
    column![
        text(number(value)).font(DISPLAY).size(34).line_height(1.1),
        caption(label)
    ]
    .spacing(2)
    .into()
}

pub fn sheet<'a>(options: &'a Options, model: &'a Model) -> Sheet<'a> {
    let today = stats::today();
    let summary = model.stats.value.summary(today);
    let error = options.stats_error.as_deref().map(notice);
    if summary.total_dictations == 0 {
        return Sheet::new(
            column![
                title("Stats"),
                error,
                empty(
                    Glyph::Stats,
                    "No words counted yet.",
                    "Dictate something and your totals, speed and last 30 days show up here.",
                    None
                )
            ]
            .spacing(24),
        );
    }
    let first = today - time::Duration::days(29);
    let reset = if options.confirming == Some(Confirm::ResetStats) {
        confirm(
            "Clear your word counts and speeds? This can't be undone.",
            "Cancel",
            "Reset statistics",
        )
    } else {
        row![
            caption("Only counts are stored, never what you said.").width(Fill),
            button(Kind::Quiet, Glyph::Refresh, "Reset…")
                .on_press(Message::Ask(Confirm::ResetStats))
        ]
        .align_y(iced::Center)
        .into()
    };
    let trend = Control::new(
        Kind::Card,
        column![
            row![
                heading("Words a day").width(Fill),
                caption(number(ceiling(&summary.daily)))
            ],
            chart(&summary.daily),
            row![
                caption(format!(
                    "{} {}",
                    MONTHS[first.month() as usize - 1],
                    first.day()
                )),
                space::horizontal(),
                caption("Today")
            ]
        ]
        .spacing(10),
    )
    .padding([20, 24])
    .width(Fill);
    Sheet::new(
        column![
            row![
                column![
                    text(number(summary.total_words))
                        .font(DISPLAY)
                        .size(76)
                        .line_height(1.0),
                    text("words spoken instead of typed")
                        .size(16)
                        .style(theme::muted)
                ]
                .spacing(6)
                .width(Fill),
                container(
                    row![
                        figure(summary.words_today, "words today"),
                        figure(summary.average_wpm, "words a minute"),
                        figure(summary.total_dictations, "dictations")
                    ]
                    .spacing(40)
                )
            ]
            .align_y(iced::Bottom),
            error,
            trend,
            reset
        ]
        .spacing(26),
    )
}
