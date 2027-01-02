use super::{Focus, Renderer, Theme, activates, elevate, focus_ring, mix, quad};
use crate::ui::theme::{PILL, RADIUS, RADIUS_LARGE, Tokens, tokens};
use iced::{
    Animation, Color, Element, Event, Length, Padding, Rectangle, Size, Vector,
    advanced::{
        Clipboard, Layout, Shell, Widget, layout, overlay, renderer,
        widget::{Id, Operation, Tree, tree},
    },
    keyboard, mouse, touch, window,
};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Primary,
    Secondary,
    Quiet,
    Place,
    Selected,
    Danger,
    Row,
    Card,
    Panel,
    Choice,
    Chosen,
    Notice,
    Key,
}

struct Look {
    fill: Color,
    hover: Color,
    press: Color,
    line: Color,
    hover_line: Color,
    text: Color,
    hover_text: Color,
    radius: f32,
    elevation: f32,
}

fn look(kind: Kind, t: &Tokens) -> Look {
    let plain = Look {
        fill: Color::TRANSPARENT,
        hover: t.hover,
        press: t.press,
        line: Color::TRANSPARENT,
        hover_line: Color::TRANSPARENT,
        text: t.ink,
        hover_text: t.ink,
        radius: RADIUS,
        elevation: 0.0,
    };
    match kind {
        Kind::Primary => Look {
            fill: t.accent,
            hover: t.accent_hover,
            press: t.accent_press,
            text: t.on_accent,
            hover_text: t.on_accent,
            elevation: 0.5,
            ..plain
        },
        Kind::Secondary => Look {
            fill: t.raised,
            line: t.line_strong,
            hover_line: t.faint,
            ..plain
        },
        Kind::Quiet => Look {
            text: t.muted,
            ..plain
        },
        Kind::Place => Look {
            text: t.muted,
            radius: PILL,
            ..plain
        },
        Kind::Selected => Look {
            fill: t.ink,
            hover: t.ink,
            press: t.ink,
            text: t.ground,
            hover_text: t.ground,
            radius: PILL,
            ..plain
        },
        Kind::Danger => Look {
            fill: t.live_soft,
            hover: mix(t.live_soft, t.live, 0.14),
            press: mix(t.live_soft, t.live, 0.26),
            line: t.live.scale_alpha(0.45),
            hover_line: t.live.scale_alpha(0.7),
            text: t.live,
            hover_text: t.live,
            ..plain
        },
        Kind::Row => plain,
        Kind::Card => Look {
            fill: t.surface,
            line: t.line,
            radius: RADIUS_LARGE,
            elevation: 1.2,
            ..plain
        },
        Kind::Panel => Look {
            fill: t.surface,
            line: t.line,
            radius: RADIUS_LARGE,
            ..plain
        },
        Kind::Choice => Look {
            fill: t.surface,
            line: t.line_strong,
            hover_line: t.faint,
            radius: RADIUS_LARGE,
            ..plain
        },
        Kind::Chosen => Look {
            fill: t.accent_soft,
            line: t.accent,
            radius: RADIUS_LARGE,
            ..plain
        },
        Kind::Notice => Look {
            fill: t.warn_soft,
            text: t.warn,
            ..plain
        },
        Kind::Key => Look {
            fill: t.raised,
            line: t.line_strong,
            elevation: 0.6,
            ..plain
        },
    }
}

pub struct Control<'a, Message> {
    content: Element<'a, Message>,
    id: Option<Id>,
    on_press: Option<Message>,
    interactive: bool,
    kind: Kind,
    padding: Padding,
    width: Length,
    height: Length,
}
impl<'a, Message> Control<'a, Message> {
    pub fn new(kind: Kind, content: impl Into<Element<'a, Message>>) -> Self {
        Self {
            content: content.into(),
            id: None,
            on_press: None,
            interactive: false,
            kind,
            padding: Padding::ZERO,
            width: Length::Shrink,
            height: Length::Shrink,
        }
    }
    pub fn on_press(self, message: Message) -> Self {
        self.on_press_maybe(Some(message))
    }
    pub fn on_press_maybe(mut self, message: Option<Message>) -> Self {
        self.on_press = message;
        self.interactive = true;
        self
    }
    pub fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }
}

struct State {
    focus: Focus,
    pressed: bool,
    hover: Animation<bool>,
    press: Animation<bool>,
    now: Instant,
}

impl<Message: Clone> Widget<Message, Theme, Renderer> for Control<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State {
            focus: Focus::default(),
            pressed: false,
            hover: Animation::new(false).duration(Duration::from_millis(130)),
            press: Animation::new(false).duration(Duration::from_millis(90)),
            now: Instant::now(),
        })
    }
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }
    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let interactive = self.interactive;
        layout::positioned(
            limits,
            self.width,
            self.height,
            self.padding,
            |limits| {
                self.content.as_widget_mut().layout(
                    &mut tree.children[0],
                    renderer,
                    &limits.loose(),
                )
            },
            |content, size| {
                if interactive {
                    content.align(iced::Alignment::Start, iced::Alignment::Center, size)
                } else {
                    content
                }
            },
        )
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.on_press.is_some() {
            let state = tree.state.downcast_mut::<State>();
            operation.focusable(self.id.as_ref(), layout.bounds(), &mut state.focus);
        }
        operation.container(self.id.as_ref(), layout.bounds());
        operation.traverse(&mut |operation| {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout.child(0),
                renderer,
                operation,
            );
        });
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
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout.child(0),
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        if !self.interactive {
            return;
        }
        let state = tree.state.downcast_mut::<State>();
        let over = cursor.is_over(layout.bounds());
        let enabled = self.on_press.is_some();
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                state.focus.0 = false;
                if over && enabled && !shell.is_event_captured() {
                    state.pressed = true;
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. }) => {
                if std::mem::take(&mut state.pressed)
                    && over
                    && let Some(message) = &self.on_press
                {
                    shell.publish(message.clone());
                    shell.capture_event();
                }
            }
            Event::Touch(touch::Event::FingerLost { .. }) => state.pressed = false,
            Event::Keyboard(keyboard::Event::KeyPressed { key, repeat, .. })
                if state.focus.0 && !shell.is_event_captured() =>
            {
                if activates(key)
                    && let Some(message) = &self.on_press
                {
                    if !repeat {
                        shell.publish(message.clone());
                    }
                    shell.capture_event();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => state.now = *now,
            _ => {}
        }
        if !enabled {
            state.focus.0 = false;
            state.pressed = false;
        }
        let now = Instant::now();
        if state.hover.value() != (over && enabled) {
            state.hover.go_mut(over && enabled, now);
            shell.request_redraw();
        }
        if state.press.value() != state.pressed {
            state.press.go_mut(state.pressed, now);
            shell.request_redraw();
        }
        if state.hover.is_animating(now) || state.press.is_animating(now) {
            shell.request_redraw();
        }
    }
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let t = tokens(theme);
        let look = look(self.kind, t);
        let bounds = layout.bounds();
        let radius = look.radius.min(bounds.height / 2.0);
        let disabled = self.interactive && self.on_press.is_none();
        let hover = state.hover.interpolate(0.0, 1.0, state.now);
        let press = state.press.interpolate(0.0, 1.0, state.now);
        let (fill, line, text) = if disabled {
            (
                if look.fill.a > 0.0 {
                    t.sunken
                } else {
                    look.fill
                },
                if look.line.a > 0.0 { t.line } else { look.line },
                t.faint,
            )
        } else {
            let resting = if look.fill.a == 0.0 {
                look.hover.scale_alpha(0.0)
            } else {
                look.fill
            };
            (
                mix(mix(resting, look.hover, hover), look.press, press),
                mix(look.line, look.hover_line, hover),
                match self.kind {
                    Kind::Row | Kind::Card | Kind::Panel | Kind::Chosen => style.text_color,
                    _ => mix(look.text, look.hover_text, hover),
                },
            )
        };
        if look.elevation > 0.0 && !disabled {
            elevate(renderer, bounds, radius, look.elevation * (1.0 - press), t);
        }
        let width = if line.a > 0.0 { 1.0 } else { 0.0 };
        if fill.a > 0.0 || width > 0.0 {
            quad(renderer, bounds, fill, line, width, radius);
        }
        if state.focus.0 {
            focus_ring(renderer, bounds, radius, t);
        }
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            &renderer::Style { text_color: text },
            layout.child(0),
            cursor,
            viewport,
        );
    }
    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let inner = self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout.child(0),
            cursor,
            viewport,
            renderer,
        );
        if inner == mouse::Interaction::None
            && self.on_press.is_some()
            && cursor.is_over(layout.bounds())
        {
            mouse::Interaction::Pointer
        } else {
            inner
        }
    }
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout.child(0),
            renderer,
            viewport,
            translation,
        )
    }
}
impl<'a, Message: Clone + 'a> From<Control<'a, Message>> for Element<'a, Message> {
    fn from(control: Control<'a, Message>) -> Self {
        Self::new(control)
    }
}
