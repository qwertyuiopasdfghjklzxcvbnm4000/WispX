use super::{Renderer, Theme, quad};
use crate::ui::theme::tokens;
use iced::{
    Animation, Color, Element, Event, Length, Rectangle, Size, Vector,
    advanced::{
        Clipboard, Layout, Renderer as _, Shell, Widget, layout, overlay,
        renderer::{self, Quad},
        widget::{Operation, Tree, tree},
    },
    animation::Easing,
    gradient::Linear,
    mouse, window,
};
use std::time::{Duration, Instant};

const GLOW: f32 = 340.0;
const RISE: f32 = 10.0;

fn paint(renderer: &mut Renderer, area: Rectangle, alpha: f32, theme: &Theme) {
    let t = tokens(theme);
    quad(
        renderer,
        area,
        t.ground.scale_alpha(alpha),
        Color::TRANSPARENT,
        0.0,
        0.0,
    );
    renderer.fill_quad(
        Quad {
            bounds: Rectangle {
                y: 0.0,
                height: GLOW,
                ..area
            },
            ..Quad::default()
        },
        Linear::new(iced::Degrees(180.0))
            .add_stop(0.0, t.ground_deep.scale_alpha(alpha))
            .add_stop(1.0, t.ground_deep.scale_alpha(0.0)),
    );
}

pub struct Backdrop;
impl<Message> Widget<Message, Theme, Renderer> for Backdrop {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }
    fn layout(&mut self, _: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, Length::Fill, Length::Fill)
    }
    fn draw(
        &self,
        _: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
        paint(renderer, layout.bounds(), 1.0, theme);
    }
}
impl<'a, Message: 'a> From<Backdrop> for Element<'a, Message> {
    fn from(backdrop: Backdrop) -> Self {
        Self::new(backdrop)
    }
}

pub struct Entrance<'a, Message> {
    key: usize,
    content: Element<'a, Message>,
}
impl<'a, Message> Entrance<'a, Message> {
    pub fn new(key: usize, content: impl Into<Element<'a, Message>>) -> Self {
        Self {
            key,
            content: content.into(),
        }
    }
}
struct State {
    key: usize,
    arrive: Animation<bool>,
    now: Instant,
}
impl<Message> Widget<Message, Theme, Renderer> for Entrance<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State {
            key: usize::MAX,
            arrive: Animation::new(false)
                .duration(Duration::from_millis(200))
                .easing(Easing::EaseOutCubic),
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
        self.content.as_widget().size()
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        layout::Node::with_children(content.size(), vec![content])
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content.as_widget_mut().operate(
            &mut tree.children[0],
            layout.child(0),
            renderer,
            operation,
        );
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
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let state = tree.state.downcast_mut::<State>();
            state.now = *now;
            if state.key != self.key {
                state.key = self.key;
                state.arrive = Animation::new(false)
                    .duration(Duration::from_millis(200))
                    .easing(Easing::EaseOutCubic)
                    .go(true, *now);
            }
            if state.arrive.is_animating(*now) {
                shell.request_redraw();
            }
        }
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
        let hidden = state.arrive.interpolate(1.0, 0.0, state.now);
        let bounds = layout.bounds();
        let draw = |renderer: &mut Renderer| {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout.child(0),
                cursor,
                viewport,
            );
        };
        if hidden <= 0.0 {
            draw(renderer);
            return;
        }
        renderer.with_layer(bounds, |renderer| {
            renderer.with_translation(Vector::new(0.0, RISE * hidden), draw);
        });
        renderer.with_layer(bounds, |renderer| paint(renderer, bounds, hidden, theme));
    }
    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout.child(0),
            cursor,
            viewport,
            renderer,
        )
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
impl<'a, Message: 'a> From<Entrance<'a, Message>> for Element<'a, Message> {
    fn from(entrance: Entrance<'a, Message>) -> Self {
        Self::new(entrance)
    }
}
