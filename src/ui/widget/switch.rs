use super::{Renderer, Theme, mix, quad};
use crate::ui::theme::{PILL, tokens};
use iced::{
    Animation, Color, Element, Event, Length, Rectangle, Size,
    advanced::{
        Clipboard, Layout, Shell, Widget, layout, renderer,
        widget::{Tree, tree},
    },
    animation::Easing,
    mouse, window,
};
use std::time::{Duration, Instant};

const SIZE: Size = Size::new(42.0, 24.0);

pub struct Switch {
    on: bool,
    enabled: bool,
}
impl Switch {
    pub fn new(on: bool, enabled: bool) -> Self {
        Self { on, enabled }
    }
}
struct State {
    slide: Animation<bool>,
    now: Instant,
}
impl<Message> Widget<Message, Theme, Renderer> for Switch {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State {
            slide: Animation::new(self.on)
                .duration(Duration::from_millis(160))
                .easing(Easing::EaseOutCubic),
            now: Instant::now(),
        })
    }
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(SIZE.width), Length::Fixed(SIZE.height))
    }
    fn layout(&mut self, _: &mut Tree, _: &Renderer, _: &layout::Limits) -> layout::Node {
        layout::Node::new(SIZE)
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _: Layout<'_>,
        _: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            state.now = *now;
            if state.slide.value() != self.on {
                state.slide.go_mut(self.on, *now);
            }
            if state.slide.is_animating(*now) {
                shell.request_redraw();
            }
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
        _: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let t = tokens(theme);
        let bounds = layout.bounds();
        let slide = state.slide.interpolate(0.0, 1.0, state.now);
        let (fill, line, knob) = if self.enabled {
            (
                mix(t.sunken, t.accent, slide),
                mix(t.line_strong, t.accent, slide),
                mix(t.muted, t.on_accent, slide),
            )
        } else {
            (t.sunken, t.line, t.faint)
        };
        quad(renderer, bounds, fill, line, 1.0, PILL);
        let size = 14.0 + 2.0 * slide;
        quad(
            renderer,
            Rectangle {
                x: bounds.x + 5.0 + (SIZE.width - 25.0) * slide,
                y: bounds.center_y() - size / 2.0,
                width: size,
                height: size,
            },
            knob,
            Color::TRANSPARENT,
            0.0,
            PILL,
        );
    }
}
impl<'a, Message: 'a> From<Switch> for Element<'a, Message> {
    fn from(switch: Switch) -> Self {
        Self::new(switch)
    }
}
