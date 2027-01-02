use super::{
    Control, Focus, Glyph, Icon, Kind, Renderer, Theme, activates, elevate, focus_ring, mix, quad,
};
use crate::ui::{
    blur::{Mask, Run},
    theme::{PILL, RADIUS, SANS, SEMIBOLD, SPOKEN, tokens},
};
use iced::{
    Animation, Color, Element, Event, Length, Point, Rectangle, Size,
    advanced::{
        Clipboard, Layout, Renderer as _, Shell, Widget,
        image::{Handle, Image, Renderer as _},
        layout, renderer,
        widget::{Operation, Tree, tree},
    },
    keyboard::{self, Key, key::Named},
    mouse, touch,
    widget::{row, text},
    window,
};
use std::time::{Duration, Instant};

const PAD_X: f32 = 20.0;
const PAD_Y: f32 = 15.0;
const TIME_WIDTH: f32 = 74.0;
const BODY_SIZE: f32 = 16.0;
const BODY_LINE: f32 = 1.45;
const TIME_SIZE: f32 = 12.5;
const TIME_LINE: f32 = 1.3;
const PILL_HEIGHT: f32 = 34.0;

pub struct HistoryRow<'a, Message> {
    body: String,
    time: String,
    copied: bool,
    held: bool,
    on_copy: Message,
    on_delete: Message,
    children: [Element<'a, Message>; 4],
}
impl<'a, Message: Clone + 'a> HistoryRow<'a, Message> {
    pub fn new(
        body: String,
        time: String,
        copied: bool,
        held: bool,
        on_copy: Message,
        on_delete: Message,
    ) -> Self {
        let children = [
            text(body.clone())
                .font(SPOKEN)
                .size(BODY_SIZE)
                .line_height(BODY_LINE)
                .into(),
            text(time.clone())
                .size(TIME_SIZE)
                .line_height(TIME_LINE)
                .wrapping(text::Wrapping::None)
                .into(),
            row![
                Icon::new(if copied { Glyph::Check } else { Glyph::Copy }, 16.0),
                text(if copied { "Copied" } else { "Copy" })
                    .size(14)
                    .font(SEMIBOLD)
            ]
            .spacing(8)
            .align_y(iced::Center)
            .into(),
            Control::new(Kind::Quiet, Icon::new(Glyph::Trash, 17.0))
                .padding(8)
                .on_press(on_delete.clone())
                .into(),
        ];
        Self {
            body,
            time,
            copied,
            held,
            on_copy,
            on_delete,
            children,
        }
    }
    fn mask(&self, size: Size, body: Size, time: f32, color: Color) -> Handle {
        let mut mask = Mask::new(size);
        mask.draw(&Run {
            text: &self.body,
            font: SPOKEN,
            size: BODY_SIZE,
            line_height: BODY_LINE,
            origin: Point::new(PAD_X, PAD_Y),
            bounds: Size::new(size.width - PAD_X * 2.0 - TIME_WIDTH, body.height + 1.0),
        });
        mask.draw(&Run {
            text: &self.time,
            font: SANS,
            size: TIME_SIZE,
            line_height: TIME_LINE,
            origin: Point::new(size.width - PAD_X - time, PAD_Y + 3.0),
            bounds: Size::new(TIME_WIDTH, TIME_SIZE * TIME_LINE),
        });
        mask.row(color)
    }
}
struct State {
    focus: Focus,
    pressed: bool,
    cover: Animation<bool>,
    blur: Option<(Size, String, [Handle; 2])>,
    now: Instant,
}
impl<'a, Message: Clone + 'a> Widget<Message, Theme, Renderer> for HistoryRow<'a, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State {
            focus: Focus::default(),
            pressed: false,
            cover: Animation::new(false).duration(Duration::from_millis(150)),
            blur: None,
            now: Instant::now(),
        })
    }
    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let width = limits.max().width;
        let mut place = |index: usize, width: f32| {
            self.children[index].as_widget_mut().layout(
                &mut tree.children[index],
                renderer,
                &layout::Limits::new(Size::ZERO, Size::new(width.max(40.0), f32::INFINITY)),
            )
        };
        let body = place(0, width - PAD_X * 2.0 - TIME_WIDTH);
        let time = place(1, TIME_WIDTH);
        let pill = place(2, 200.0);
        let delete = place(3, 60.0);
        let height = (body.size().height + PAD_Y * 2.0).max(56.0);
        let time_width = time.size().width;
        let pill_size = pill.size();
        let delete_size = delete.size();
        layout::Node::with_children(
            Size::new(width, height),
            vec![
                body.move_to(Point::new(PAD_X, PAD_Y)),
                time.move_to(Point::new(width - PAD_X - time_width, PAD_Y + 3.0)),
                pill.move_to(Point::new(
                    (width - pill_size.width) / 2.0,
                    (height - pill_size.height) / 2.0,
                )),
                delete.move_to(Point::new(
                    width - delete_size.width - 12.0,
                    (height - delete_size.height) / 2.0,
                )),
            ],
        )
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<State>();
        operation.focusable(None, layout.bounds(), &mut state.focus);
        operation.text(None, layout.bounds(), &self.body);
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let pressing = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );
        if !pressing || state.cover.interpolate(0.0, 1.0, state.now) >= 1.0 {
            self.children[3].as_widget_mut().update(
                &mut tree.children[3],
                event,
                layout.child(3),
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
        let bounds = layout.bounds();
        let over = cursor.is_over(bounds);
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                state.focus.0 = false;
                if over && !shell.is_event_captured() {
                    state.pressed = true;
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. }) => {
                if std::mem::take(&mut state.pressed) && over {
                    shell.publish(self.on_copy.clone());
                    shell.capture_event();
                }
            }
            Event::Touch(touch::Event::FingerLost { .. }) => state.pressed = false,
            Event::Keyboard(keyboard::Event::KeyPressed { key, repeat, .. }) if state.focus.0 => {
                let message = if activates(key) {
                    Some(&self.on_copy)
                } else if *key == Key::Named(Named::Delete) {
                    Some(&self.on_delete)
                } else {
                    None
                };
                if let Some(message) = message {
                    if !repeat {
                        shell.publish(message.clone());
                    }
                    shell.capture_event();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => state.now = *now,
            _ => {}
        }
        let now = Instant::now();
        let active = over || self.held || self.copied || state.focus.0;
        if active
            && !state
                .blur
                .as_ref()
                .is_some_and(|(size, body, _)| *size == bounds.size() && *body == self.body)
        {
            let body = layout.child(0).bounds().size();
            let time = layout.child(1).bounds().width;
            state.blur = Some((
                bounds.size(),
                self.body.clone(),
                [Theme::Light, Theme::Dark]
                    .map(|theme| self.mask(bounds.size(), body, time, tokens(&theme).ink)),
            ));
        }
        if state.cover.value() != active {
            state.cover.go_mut(active, now);
            shell.request_redraw();
        }
        if state.cover.is_animating(now) {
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
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let t = tokens(theme);
        let bounds = layout.bounds();
        let cover = state.cover.interpolate(0.0, 1.0, state.now);
        let child = |renderer: &mut Renderer, index: usize, text_color: Color| {
            self.children[index].as_widget().draw(
                &tree.children[index],
                renderer,
                theme,
                &renderer::Style { text_color },
                layout.child(index),
                cursor,
                viewport,
            );
        };
        if cover < 1.0 {
            child(renderer, 0, t.ink.scale_alpha(1.0 - cover));
            child(renderer, 1, t.muted.scale_alpha(1.0 - cover));
        }
        if cover <= 0.0 {
            return;
        }
        quad(
            renderer,
            bounds.shrink(3),
            t.hover.scale_alpha(0.7 * cover),
            Color::TRANSPARENT,
            0.0,
            RADIUS,
        );
        if let Some((_, _, masks)) = &state.blur {
            let dark = theme.extended_palette().is_dark;
            renderer.draw_image(
                Image::new(masks[usize::from(dark)].clone()).opacity(cover * 0.5),
                bounds,
                bounds,
            );
        }
        if state.focus.0 {
            focus_ring(renderer, bounds.shrink(6), RADIUS - 2.0, t);
        }
        let Some(visible) = bounds.intersection(viewport) else {
            return;
        };
        renderer.with_layer(visible, |renderer| {
            let pill = layout.child(2).bounds();
            let pill = Rectangle {
                x: pill.x - 16.0,
                y: pill.center_y() - PILL_HEIGHT / 2.0,
                width: pill.width + 32.0,
                height: PILL_HEIGHT,
            };
            let (fill, line, ink) = if self.copied {
                (t.accent, t.accent, t.on_accent)
            } else if state.pressed {
                (t.press, t.line_strong, t.ink)
            } else {
                (t.raised, t.line_strong, t.ink)
            };
            if cover >= 1.0 {
                elevate(renderer, pill, PILL_HEIGHT / 2.0, 1.0, t);
            }
            quad(
                renderer,
                pill,
                fill.scale_alpha(cover),
                line.scale_alpha(cover),
                1.0,
                PILL,
            );
            child(renderer, 2, ink.scale_alpha(cover));
            child(renderer, 3, mix(t.ground, t.muted, cover));
        });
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
}
impl<'a, Message: Clone + 'a> From<HistoryRow<'a, Message>> for Element<'a, Message> {
    fn from(row: HistoryRow<'a, Message>) -> Self {
        Self::new(row)
    }
}
