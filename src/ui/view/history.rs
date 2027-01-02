use super::{Sheet, button, caption, confirm, empty, notice, title};
use crate::{
    history, stats,
    ui::{
        host::Model,
        options::{Confirm, Copied, Message, Options, Setting},
        theme::{self, DISPLAY, MEDIUM},
        widget::{Control, Glyph, HistoryRow, Icon, Kind, Switch},
    },
};
use iced::{
    Center, Element, Fill,
    widget::{Column, column, container, row, stack, text, text_input},
};

pub struct Day {
    pub label: String,
    pub entries: Vec<(i64, String, String)>,
}
pub fn days(options: &Options, model: &Model) -> (Vec<Day>, bool) {
    let query = options.history_query.trim().to_lowercase();
    let offset = stats::local_offset();
    let today = stats::today();
    let mut matches = model
        .history
        .value
        .entries
        .iter()
        .filter(|entry| query.is_empty() || entry.text.to_lowercase().contains(&query));
    let mut days: Vec<Day> = Vec::new();
    for entry in matches.by_ref().take(options.history_limit) {
        let label = history::day_label(history::local_date(entry.at, offset), today);
        let row = (
            entry.at,
            history::format_time(entry.at, offset),
            history::preview_text(&entry.text),
        );
        match days.last_mut().filter(|day| day.label == label) {
            Some(day) => day.entries.push(row),
            None => days.push(Day {
                label,
                entries: vec![row],
            }),
        }
    }
    (days, matches.next().is_some())
}

fn day<'a>(options: &Options, day: Day) -> Element<'a, Message> {
    let rows = day
        .entries
        .into_iter()
        .enumerate()
        .flat_map(|(index, (at, time, body))| {
            let row = HistoryRow::new(
                body,
                time,
                options.copied == Some(Copied::Entry(at)),
                options.held == Some(at),
                Message::Copy(Copied::Entry(at)),
                Message::DeleteEntry(at),
            );
            let divider = (index > 0).then(super::rule);
            divider.into_iter().chain([row.into()])
        });
    row![
        container(text(day.label).font(DISPLAY).size(19).line_height(1.2))
            .width(118)
            .padding(iced::Padding::ZERO.top(15)),
        Control::new(Kind::Panel, Column::with_children(rows))
            .padding(1)
            .width(Fill)
    ]
    .spacing(18)
    .into()
}

pub fn sheet<'a>(options: &'a Options, model: &'a Model) -> Sheet<'a> {
    let saving = model.settings.value.save_history;
    let has_entries = !model.history.value.entries.is_empty();
    let (groups, more) = days(options, model);
    let save = Control::new(
        Kind::Row,
        row![
            text("Save new dictations").size(14).font(MEDIUM),
            Switch::new(saving, true)
        ]
        .spacing(14)
        .align_y(Center),
    )
    .padding([8, 10])
    .on_press(Message::Toggle(Setting::SaveHistory));
    let search = has_entries.then(|| {
        stack![
            text_input("Search what you've said", &options.history_query)
                .on_input(Message::SearchHistory)
                .size(15)
                .padding(iced::Padding {
                    top: 12.0,
                    right: 16.0,
                    bottom: 12.0,
                    left: 44.0,
                })
                .style(theme::input),
            container(Icon::new(Glyph::Search, 18.0).color(super::muted))
                .padding([0, 15])
                .center_y(Fill)
        ]
    });
    let body: Element<'a, Message> = if !groups.is_empty() {
        Column::with_children(groups.into_iter().map(|group| day(options, group)))
            .spacing(22)
            .into()
    } else if has_entries {
        empty(
            Glyph::Search,
            format!(
                "Nothing matches \u{201c}{}\u{201d}.",
                options.history_query.trim()
            ),
            "Try fewer words, or press Esc to clear the search.",
            None,
        )
    } else if saving {
        empty(
            Glyph::History,
            "Nothing here yet.",
            "Dictate something and it will show up here.",
            None,
        )
    } else {
        empty(
            Glyph::History,
            "History is off.",
            "Turn it on to find and copy what you've dictated in the last 30 days.",
            Some(
                button(Kind::Secondary, None, "Save new dictations")
                    .on_press(Message::Toggle(Setting::SaveHistory)),
            ),
        )
    };
    let clear = (has_entries && options.history_query.is_empty()).then(|| {
        if options.confirming == Some(Confirm::ClearHistory) {
            confirm(
                "Delete every saved transcript? This can't be undone.",
                "Cancel",
                "Clear history",
            )
        } else {
            container(
                button(Kind::Quiet, Glyph::Trash, "Clear history…")
                    .on_press(Message::Ask(Confirm::ClearHistory)),
            )
            .align_right(Fill)
            .into()
        }
    });
    Sheet::new(
        column![
            row![
                column![
                    title("History"),
                    caption("Kept on this PC for 30 days. Never uploaded or synced.")
                ]
                .spacing(6)
                .width(Fill),
                save
            ]
            .align_y(Center),
            search,
            options.history_error.as_deref().map(notice),
            body,
            more.then(|| {
                container(button(Kind::Secondary, None, "Show more").on_press(Message::MoreHistory))
                    .center_x(Fill)
            }),
            clear
        ]
        .spacing(24),
    )
}
