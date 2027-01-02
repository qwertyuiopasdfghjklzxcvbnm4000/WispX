use super::{Focus, Glyph, Renderer, Theme, activates, elevate, focus_ring, mix, quad};
use crate::ui::theme::{RADIUS, SANS, tokens};
use iced::{
    Animation, Color, Element, Event, Length, Padding, Pixels, Point, Rectangle, Size, Vector,
    advanced::Renderer as _,
    advanced::{
        Clipboard, Layout, Overlay, Shell, Text, Widget, layout, overlay, renderer,
        text::{self, Renderer as _},
        widget::{Id, Operation, Tree, tree},
    },
    alignment,
    keyboard::{self, Key, key::Named},
    mouse, touch, window,
};
use std::time::{Duration, Instant};

const HEIGHT: f32 = 42.0;
const ROW: f32 = 36.0;
const INSET: f32 = 5.0;
const MOST_ROWS: usize = 9;

pub struct Select<'a, Message> {
    id: Id,
    options: &'a [String],
    selected: usize,
    on_select: Box<dyn Fn(usize) -> Message + 'a>,
}
impl<'a, Message> Select<'a, Message> {
    pub fn new(
        id: Id,
        options: &'a [String],
        selected: usize,
        on_select: impl Fn(usize) -> Message + 'a,
    ) -> Self {
        Self {
            id,
            options,
            selected,
            on_select: Box::new(on_select),
        }
    }
}
struct State {
    focus: Focus,
    open: bool,
    highlight: usize,
    first: usize,
    wheel: f32,
    hover: Animation<bool>,
    now: Instant,
}
impl State {
    fn open(&mut self, selected: usize) {
        self.open = true;
        self.highlight = selected;
        self.first = selected.saturating_sub(MOST_ROWS / 2);
        self.wheel = 0.0;
    }
}
fn label(content: &str) -> Text {
    Text {
        content: content.to_owned(),
        bounds: Size::new(f32::INFINITY, ROW),
        size: Pixels(14.0),
        line_height: text::LineHeight::default(),
        font: SANS,
        align_x: text::Alignment::Left,
        align_y: alignment::Vertical::Center,
        shaping: text::Shaping::Advanced,
        wrapping: text::Wrapping::None,
    }
}
fn draw_label(
    renderer: &mut Renderer,
    content: &str,
    bounds: Rectangle,
    padding: [f32; 2],
    visible: Rectangle,
    color: Color,
) {
    let clip = bounds.shrink(Padding::ZERO.left(padding[0]).right(padding[1]));
    let Some(visible) = clip.intersection(&visible) else {
        return;
    };
    renderer.with_layer(visible, |renderer| {
        renderer.fill_text(
            label(content),
            Point::new(clip.x, clip.center_y()),
            color,
            visible.expand(1),
        );
    });
}
impl<Message> Widget<Message, Theme, Renderer> for Select<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State {
            focus: Focus::default(),
            open: false,
            highlight: self.selected,
            first: 0,
            wheel: 0.0,
            hover: Animation::new(false).duration(Duration::from_millis(130)),
            now: Instant::now(),
        })
    }
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(HEIGHT))
    }
    fn layout(&mut self, _: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, Length::Fill, Length::Fixed(HEIGHT))
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<State>();
        operation.focusable(Some(&self.id), layout.bounds(), &mut state.focus);
        operation.container(Some(&self.id), layout.bounds());
        if let Some(option) = self.options.get(self.selected) {
            operation.text(None, layout.bounds(), option);
        }
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let over = cursor.is_over(layout.bounds());
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                state.focus.0 = false;
                if over && !self.options.is_empty() {
                    state.open(self.selected);
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) if state.focus.0 => {
                if !self.options.is_empty()
                    && (activates(key)
                        || matches!(key, Key::Named(Named::ArrowDown | Named::ArrowUp)))
                {
                    state.open(self.selected);
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => state.now = *now,
            _ => {}
        }
        let now = Instant::now();
        if state.hover.value() != over {
            state.hover.go_mut(over, now);
            shell.request_redraw();
        }
        if state.hover.is_animating(now) {
            shell.request_redraw();
        }
    }
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let t = tokens(theme);
        let bounds = layout.bounds();
        let hover = state.hover.interpolate(0.0, 1.0, state.now);
        quad(
            renderer,
            bounds,
            mix(t.raised, t.hover, hover * 0.5),
            if state.open {
                t.accent
            } else {
                mix(t.line_strong, t.faint, hover)
            },
            1.0,
            RADIUS,
        );
        if state.focus.0 {
            focus_ring(renderer, bounds, RADIUS, t);
        }
        if let Some(option) = self.options.get(self.selected) {
            draw_label(renderer, option, bounds, [14.0, 42.0], *viewport, t.ink);
        }
        Glyph::Chevron.draw(
            renderer,
            Rectangle {
                x: bounds.x + bounds.width - 32.0,
                y: bounds.center_y() - 9.0,
                width: 18.0,
                height: 18.0,
            },
            t.muted,
        );
    }
    fn mouse_interaction(
        &self,
        _: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
        _: &Renderer,
    ) -> mouse::Interaction {
        if cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::None
        }
    }
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        _: &Renderer,
        _: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let state = tree.state.downcast_mut::<State>();
        (state.open && !self.options.is_empty()).then(|| {
            overlay::Element::new(Box::new(Menu {
                state,
                options: self.options,
                selected: self.selected,
                on_select: &*self.on_select,
                anchor: layout.bounds() + translation,
            }))
        })
    }
}

struct Menu<'b, Message> {
    state: &'b mut State,
    options: &'b [String],
    selected: usize,
    on_select: &'b dyn Fn(usize) -> Message,
    anchor: Rectangle,
}
impl<Message> Menu<'_, Message> {
    fn rows(bounds: Rectangle) -> usize {
        ((bounds.height - INSET * 2.0) / ROW).round() as usize
    }
    fn row(bounds: Rectangle, index: usize) -> Rectangle {
        Rectangle {
            x: bounds.x + INSET,
            y: bounds.y + INSET + index as f32 * ROW,
            width: bounds.width - INSET * 2.0,
            height: ROW,
        }
    }
    fn hit(&self, bounds: Rectangle, cursor: mouse::Cursor) -> Option<usize> {
        (0..Self::rows(bounds))
            .find(|&index| cursor.is_over(Self::row(bounds, index)))
            .map(|index| index + self.state.first)
    }
    fn reveal(&mut self, rows: usize) {
        let highlight = self.state.highlight;
        self.state.first = self
            .state
            .first
            .clamp((highlight + 1).saturating_sub(rows), highlight);
    }
    fn choose(&mut self, index: usize, shell: &mut Shell<'_, Message>) {
        self.state.open = false;
        if index != self.selected && index < self.options.len() {
            shell.publish((self.on_select)(index));
        }
    }
}
impl<Message> Overlay<Message, Theme, Renderer> for Menu<'_, Message> {
    fn layout(&mut self, _: &Renderer, viewport: Size) -> layout::Node {
        const GAP: f32 = 6.0;
        let below = viewport.height - self.anchor.y - self.anchor.height - GAP * 2.0;
        let above = self.anchor.y - GAP * 2.0;
        let wanted = self.options.len().clamp(1, MOST_ROWS);
        let needed = wanted as f32 * ROW + INSET * 2.0;
        let down = below >= needed || below >= above;
        let room = if down { below } else { above };
        let rows = wanted.min(((room - INSET * 2.0) / ROW).floor().max(1.0) as usize);
        self.state.first = self
            .state
            .first
            .min(self.options.len().saturating_sub(rows));
        let height = rows as f32 * ROW + INSET * 2.0;
        layout::Node::new(Size::new(self.anchor.width, height)).move_to(Point::new(
            self.anchor.x,
            if down {
                self.anchor.y + self.anchor.height + GAP
            } else {
                self.anchor.y - GAP - height
            },
        ))
    }
    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let bounds = layout.bounds();
        let rows = Self::rows(bounds);
        let last = self.options.len().saturating_sub(1);
        let before = (self.state.highlight, self.state.first, self.state.open);
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if let Some(index) = self.hit(bounds, cursor) {
                    self.state.highlight = index;
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                if let Some(index) = self.hit(bounds, cursor) {
                    self.choose(index, shell);
                } else if !cursor.is_over(bounds) {
                    self.state.open = false;
                }
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                if cursor.is_over(bounds) {
                    self.state.wheel += match delta {
                        mouse::ScrollDelta::Lines { y, .. } => y * ROW,
                        mouse::ScrollDelta::Pixels { y, .. } => *y,
                    };
                    let steps = (self.state.wheel / ROW).trunc();
                    self.state.wheel -= steps * ROW;
                    self.state.first = (self.state.first as f32 - steps)
                        .clamp(0.0, self.options.len().saturating_sub(rows) as f32)
                        as usize;
                    if let Some(index) = self.hit(bounds, cursor) {
                        self.state.highlight = index;
                    }
                } else {
                    self.state.open = false;
                }
                shell.capture_event();
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) => {
                let highlight = self.state.highlight;
                match key {
                    key if activates(key) => self.choose(highlight, shell),
                    Key::Named(Named::Escape) => self.state.open = false,
                    Key::Named(Named::Tab) => {
                        self.state.open = false;
                        shell.request_redraw();
                        return;
                    }
                    Key::Named(Named::ArrowUp) => {
                        self.state.highlight = highlight.saturating_sub(1);
                    }
                    Key::Named(Named::ArrowDown) => {
                        self.state.highlight = (highlight + 1).min(last);
                    }
                    Key::Named(Named::PageUp) => {
                        self.state.highlight = highlight.saturating_sub(rows);
                    }
                    Key::Named(Named::PageDown) => {
                        self.state.highlight = (highlight + rows).min(last);
                    }
                    Key::Named(Named::Home) => self.state.highlight = 0,
                    Key::Named(Named::End) => self.state.highlight = last,
                    Key::Character(typed) => {
                        let typed = typed.to_lowercase();
                        if let Some(index) = (1..=self.options.len())
                            .map(|step| (highlight + step) % self.options.len())
                            .find(|&i| self.options[i].to_lowercase().starts_with(&typed))
                        {
                            self.state.highlight = index;
                        }
                    }
                    _ => {}
                }
                self.reveal(rows);
                shell.capture_event();
            }
            _ => {}
        }
        if before != (self.state.highlight, self.state.first, self.state.open) {
            shell.request_redraw();
        }
    }
    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
    ) {
        let t = tokens(theme);
        let bounds = layout.bounds();
        elevate(renderer, bounds, RADIUS + INSET, 2.5, t);
        quad(
            renderer,
            bounds,
            t.raised,
            t.line_strong,
            1.0,
            RADIUS + INSET,
        );
        let rows = Self::rows(bounds);
        for (place, index) in (self.state.first..self.options.len())
            .take(rows)
            .enumerate()
        {
            let row = Self::row(bounds, place);
            if index == self.state.highlight {
                quad(
                    renderer,
                    row,
                    t.accent_soft,
                    Color::TRANSPARENT,
                    0.0,
                    RADIUS,
                );
            }
            draw_label(
                renderer,
                &self.options[index],
                row,
                [10.0, 34.0],
                bounds,
                t.ink,
            );
            if index == self.selected {
                Glyph::Check.draw(
                    renderer,
                    Rectangle {
                        x: row.x + row.width - 28.0,
                        y: row.center_y() - 9.0,
                        width: 18.0,
                        height: 18.0,
                    },
                    t.accent,
                );
            }
        }
        if rows < self.options.len() {
            let track = bounds.height - INSET * 4.0;
            let total = self.options.len() as f32;
            quad(
                renderer,
                Rectangle {
                    x: bounds.x + bounds.width - 5.0,
                    y: bounds.y + INSET * 2.0 + track * self.state.first as f32 / total,
                    width: 3.0,
                    height: track * rows as f32 / total,
                },
                t.line_strong,
                Color::TRANSPARENT,
                0.0,
                1.5,
            );
        }
    }
    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Renderer,
    ) -> mouse::Interaction {
        if self.hit(layout.bounds(), cursor).is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::None
        }
    }
}
impl<'a, Message: 'a> From<Select<'a, Message>> for Element<'a, Message> {
    fn from(select: Select<'a, Message>) -> Self {
        Self::new(select)
    }
}
