mod dictate;
mod history;
mod listen;
mod models;
mod preferences;
mod stats;

#[cfg(test)]
pub use history::days;

use super::{
    host::{DesktopShortcut, Model},
    options::{Message, Options, PAGE_SCROLL, Page, SAFE_CHOICE, Section, Setting},
    theme::{self, DISPLAY, MEDIUM, PILL, SEMIBOLD, tokens},
    widget::{Backdrop, Control, Entrance, Glyph, Icon, Kind, Switch, Tabs, TabsKind, Theme},
};
use crate::hotkey::Hotkey;
use iced::{
    Background, Border, Center, Color, Element, Fill,
    advanced::widget::Id,
    widget::{Column, column, container, progress_bar, row, scrollable, space, stack, text},
};

const WIDTH: f32 = 860.0;
const GUTTER: f32 = 36.0;

struct Sheet<'a> {
    header: Option<Element<'a, Message>>,
    body: Element<'a, Message>,
    footer: Option<Element<'a, Message>>,
    follow: bool,
}
impl<'a> Sheet<'a> {
    fn new(body: impl Into<Element<'a, Message>>) -> Self {
        Self {
            header: None,
            body: body.into(),
            footer: None,
            follow: false,
        }
    }
}

fn accent(theme: &Theme) -> Color {
    tokens(theme).accent
}
fn live(theme: &Theme) -> Color {
    tokens(theme).live
}
fn warn(theme: &Theme) -> Color {
    tokens(theme).warn
}
fn muted(theme: &Theme) -> Color {
    tokens(theme).muted
}

fn title<'a>(content: impl text::IntoFragment<'a>) -> text::Text<'a> {
    text(content).font(DISPLAY).size(42).line_height(1.1)
}
fn heading<'a>(content: impl text::IntoFragment<'a>) -> text::Text<'a> {
    text(content).font(SEMIBOLD).size(15)
}
fn caption<'a>(content: impl text::IntoFragment<'a>) -> text::Text<'a> {
    text(content)
        .size(13.5)
        .line_height(1.45)
        .style(theme::muted)
}

fn button<'a>(kind: Kind, glyph: impl Into<Option<Glyph>>, label: &'a str) -> Control<'a, Message> {
    Control::new(
        kind,
        row![
            glyph.into().map(|glyph| Icon::new(glyph, 17.0)),
            text(label).size(14).font(SEMIBOLD)
        ]
        .spacing(8)
        .align_y(Center),
    )
    .padding([0, 16])
    .height(40)
}
fn icon_button<'a>(glyph: Glyph) -> Control<'a, Message> {
    Control::new(Kind::Quiet, Icon::new(glyph, 17.0)).padding([9, 9])
}

fn notice<'a>(message: impl text::IntoFragment<'a>) -> Element<'a, Message> {
    Control::new(
        Kind::Notice,
        row![
            Icon::new(Glyph::Alert, 18.0),
            text(message).size(14).line_height(1.4).width(Fill)
        ]
        .spacing(12)
        .align_y(Center),
    )
    .padding([12, 16])
    .width(Fill)
    .into()
}

fn progress<'a>(amount: f32, width: impl Into<iced::Length>) -> Element<'a, Message> {
    progress_bar(0.0..=1.0, amount.clamp(0.0, 1.0))
        .girth(6)
        .length(width)
        .style(|theme| {
            let t = tokens(theme);
            progress_bar::Style {
                background: t.sunken.into(),
                bar: t.accent.into(),
                border: Border {
                    radius: PILL.into(),
                    ..Border::default()
                },
            }
        })
        .into()
}

fn panel<'a>(rows: impl IntoIterator<Item = Element<'a, Message>>) -> Element<'a, Message> {
    Control::new(Kind::Panel, ruled(rows))
        .padding(7)
        .width(Fill)
        .into()
}

fn ruled<'a>(rows: impl IntoIterator<Item = Element<'a, Message>>) -> Element<'a, Message> {
    Column::with_children(rows.into_iter().enumerate().flat_map(|(index, row)| {
        let divider = (index > 0).then(rule);
        divider.into_iter().chain([row])
    }))
    .into()
}

fn rule<'a>() -> Element<'a, Message> {
    container(space())
        .width(Fill)
        .height(1)
        .style(|theme| container::Style {
            background: Some(tokens(theme).line.into()),
            ..container::Style::default()
        })
        .into()
}

fn chip<'a>(
    label: impl text::IntoFragment<'a>,
    color: fn(&Theme) -> Color,
) -> Element<'a, Message> {
    container(
        row![
            container(space()).width(7).height(7).style(move |theme| {
                container::Style {
                    background: Some(color(theme).into()),
                    border: Border {
                        radius: PILL.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }
            }),
            text(label).size(13).font(SEMIBOLD)
        ]
        .spacing(8)
        .align_y(Center),
    )
    .padding([5, 12])
    .style(move |theme| container::Style {
        text_color: Some(color(theme)),
        background: Some(Background::Color(color(theme).scale_alpha(0.1))),
        border: Border {
            radius: PILL.into(),
            ..Border::default()
        },
        ..container::Style::default()
    })
    .into()
}

fn keycaps<'a>(names: Vec<String>, size: f32) -> Element<'a, Message> {
    row(names
        .into_iter()
        .enumerate()
        .flat_map(move |(index, name)| {
            let plus = (index > 0).then(|| text("+").size(size).style(theme::muted).into());
            let cap = Control::new(Kind::Key, text(name).size(size).font(MEDIUM))
                .padding([size * 0.42, size * 0.85])
                .into();
            plus.into_iter().chain([cap])
        }))
    .spacing(size * 0.5)
    .align_y(Center)
    .into()
}
fn names(key: &Hotkey) -> Vec<String> {
    key.to_string().split(" + ").map(str::to_owned).collect()
}

fn toggle<'a>(
    glyph: Glyph,
    label: &'a str,
    detail: &'a str,
    on: bool,
    enabled: bool,
    setting: Setting,
) -> Element<'a, Message> {
    Control::new(
        Kind::Row,
        row![
            Icon::new(glyph, 20.0).color(muted),
            column![heading(label), caption(detail)]
                .spacing(4)
                .width(Fill),
            Switch::new(on, enabled)
        ]
        .spacing(16)
        .align_y(Center),
    )
    .padding([14, 14])
    .width(Fill)
    .on_press_maybe(enabled.then_some(Message::Toggle(setting)))
    .into()
}

fn confirm<'a>(
    question: impl text::IntoFragment<'a>,
    keep: &'a str,
    go: &'a str,
) -> Element<'a, Message> {
    row![
        text(question).width(Fill),
        button(Kind::Secondary, None, keep)
            .id(SAFE_CHOICE)
            .on_press(Message::Dismiss),
        button(Kind::Danger, None, go).on_press(Message::Confirm)
    ]
    .spacing(10)
    .align_y(Center)
    .into()
}

fn empty<'a>(
    glyph: Glyph,
    headline: impl text::IntoFragment<'a>,
    detail: impl text::IntoFragment<'a>,
    action: Option<Control<'a, Message>>,
) -> Element<'a, Message> {
    container(
        column![
            Icon::new(glyph, 30.0).color(if glyph == Glyph::Alert { warn } else { accent }),
            text(headline).font(DISPLAY).size(24).center(),
            caption(detail).center().width(400),
            action
        ]
        .spacing(12)
        .align_x(Center),
    )
    .center_x(Fill)
    .padding([48, 20])
    .into()
}

fn bar(options: &Options) -> Element<'_, Message> {
    const TABS: [(Page, Glyph, &str); 4] = [
        (Page::Dictate, Glyph::Voice, "Dictate"),
        (Page::Listen, Glyph::Listen, "Listen"),
        (Page::History, Glyph::History, "History"),
        (Page::Stats, Glyph::Stats, "Stats"),
    ];
    let tabs = Tabs::new(
        Id::new("pages"),
        TabsKind::Navigation,
        TABS.iter().position(|(page, ..)| *page == options.page),
        TABS.map(|(_, glyph, label)| (Some(glyph), label)),
        |index| Message::Navigate(TABS[index].0),
    );
    let preferences = Control::new(
        if options.page == Page::Preferences {
            Kind::Selected
        } else {
            Kind::Place
        },
        row![
            Icon::new(Glyph::Preferences, 17.0),
            text("Preferences").size(14).font(MEDIUM)
        ]
        .spacing(8)
        .align_y(Center),
    )
    .padding([0, 14])
    .height(36)
    .on_press(Message::Navigate(Page::Preferences));
    container(
        row![
            container(text("WispX").font(DISPLAY).size(26).line_height(1.0))
                .padding(iced::Padding::ZERO.top(6))
                .width(Fill),
            tabs,
            container(preferences).align_right(Fill)
        ]
        .align_y(Center),
    )
    .padding([14.0, GUTTER])
    .into()
}

fn centered<'a>(content: Element<'a, Message>) -> container::Container<'a, Message> {
    container(container(content).max_width(WIDTH))
        .center_x(Fill)
        .padding([0.0, GUTTER])
}

pub fn view<'a>(
    options: &'a Options,
    model: &'a Model,
    desktop: Option<DesktopShortcut>,
) -> Element<'a, Message> {
    let sheet = match options.page {
        Page::Dictate => dictate::sheet(options, model, desktop),
        Page::Listen => listen::sheet(options, model, desktop),
        Page::History => history::sheet(options, model),
        Page::Stats => stats::sheet(options, model),
        Page::Preferences => preferences::sheet(options, model, desktop),
    };
    let scroll = scrollable(centered(sheet.body).padding(iced::Padding {
        top: 28.0,
        right: GUTTER,
        bottom: 40.0,
        left: GUTTER,
    }))
    .id(PAGE_SCROLL)
    .width(Fill)
    .height(Fill)
    .direction(scrollable::Direction::Vertical(
        scrollable::Scrollbar::new()
            .width(6)
            .scroller_width(6)
            .margin(4),
    ))
    .style(theme::scroll);
    let scroll = if sheet.follow {
        scroll.anchor_bottom()
    } else {
        scroll
    };
    let key = if options.page == Page::Preferences {
        Page::ALL.len() + options.section as usize
    } else {
        options.page as usize
    };
    let page = Column::new()
        .push(sheet.header.map(|header| {
            centered(header).padding(iced::Padding {
                top: 28.0,
                right: GUTTER,
                bottom: 0.0,
                left: GUTTER,
            })
        }))
        .push(scroll)
        .push(sheet.footer.map(|footer| {
            column![
                rule(),
                container(centered(footer).padding([14.0, GUTTER])).style(|theme: &Theme| {
                    container::Style {
                        background: Some(tokens(theme).surface.into()),
                        ..container::Style::default()
                    }
                })
            ]
        }));
    stack![Backdrop, column![bar(options), Entrance::new(key, page)]].into()
}

fn section_link<'a>(
    glyph: Glyph,
    label: &'a str,
    value: impl text::IntoFragment<'a>,
    section: Section,
) -> Element<'a, Message> {
    Control::new(
        Kind::Row,
        row![
            Icon::new(glyph, 18.0).color(muted),
            text(label).size(14).style(theme::muted).width(96),
            container(
                text(value)
                    .size(14)
                    .font(MEDIUM)
                    .wrapping(text::Wrapping::None)
            )
            .width(Fill)
            .clip(true),
            Icon::new(Glyph::Forward, 15.0).color(muted)
        ]
        .spacing(12)
        .align_y(Center),
    )
    .padding([12, 12])
    .width(Fill)
    .on_press(Message::OpenSection(section))
    .into()
}
