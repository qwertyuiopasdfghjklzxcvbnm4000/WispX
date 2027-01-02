use super::{Renderer, Theme};
use crate::ui::{
    blur::{self, Frames, LEVELS},
    theme::tokens,
};
use iced::{
    Animation, Color, Element, Event, Font, Length, Rectangle, Size,
    advanced::{
        Clipboard, Layout, Shell, Widget,
        image::{Image, Renderer as _},
        layout, renderer,
        widget::{Tree, tree},
    },
    animation::Easing,
    mouse,
    widget::text,
    window,
};
use std::time::{Duration, Instant};

const LINE_HEIGHT: f32 = 1.3;

pub struct Secret<'a, Message> {
    secret: &'a str,
    font: Font,
    size: f32,
    revealed: bool,
    sharp: Element<'a, Message>,
}
impl<'a, Message: 'a> Secret<'a, Message> {
    pub fn new(secret: &'a str, font: Font, size: f32, revealed: bool) -> Self {
        Self {
            secret,
            font,
            size,
            revealed,
            sharp: text(secret)
                .font(font)
                .size(size)
                .line_height(LINE_HEIGHT)
                .wrapping(text::Wrapping::None)
                .into(),
        }
    }
    fn target(&self, hovered: bool) -> f32 {
        match (self.revealed, hovered) {
            (true, _) => 0.0,
            (false, true) => 0.85,
            (false, false) => 1.0,
        }
    }
}
struct State {
    secret: String,
    frames: [Option<Frames>; 2],
    blur: Animation<f32>,
    now: Instant,
}
impl<Message> Widget<Message, Theme, Renderer> for Secret<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State {
            secret: String::new(),
            frames: [None, None],
            blur: Animation::new(self.target(false))
                .duration(Duration::from_millis(420))
                .easing(Easing::EaseOutQuint),
            now: Instant::now(),
        })
    }
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.sharp)]
    }
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.sharp));
    }
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let node = self
            .sharp
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        let state = tree.state.downcast_mut::<State>();
        if state.secret != self.secret {
            state.secret = self.secret.to_owned();
            state.frames = [false, true].map(|dark| {
                let theme = if dark { Theme::Dark } else { Theme::Light };
                (!self.secret.is_empty()).then(|| {
                    blur::secret(
                        self.secret,
                        self.font,
                        self.size,
                        LINE_HEIGHT,
                        tokens(&theme).ink,
                    )
                })
            });
        }
        layout::Node::with_children(node.size(), vec![node])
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
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            state.now = *now;
        }
        let now = Instant::now();
        let target = self.target(cursor.is_over(layout.bounds()));
        if state.blur.value() != target {
            state.blur.go_mut(target, now);
            shell.request_redraw();
        }
        if state.blur.is_animating(now) {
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
        let blur = state.blur.interpolate_with(|value| value, state.now);
        let level = (blur * LEVELS as f32).clamp(0.0, LEVELS as f32);
        let sharp = (1.0 - level).max(0.0);
        let bounds = layout.bounds();
        let dark = theme.extended_palette().is_dark;
        if let Some(frames) = &state.frames[usize::from(dark)] {
            let lower = level.floor() as usize;
            let upper = (lower + 1).min(LEVELS);
            let share = level - lower as f32;
            let area = Rectangle {
                x: bounds.x - frames.pad,
                y: bounds.y - frames.pad,
                width: frames.size.width,
                height: frames.size.height,
            };
            for (index, opacity) in [(lower, 1.0 - share), (upper, share)] {
                let opacity = opacity * (1.0 - sharp);
                if opacity > 0.0 {
                    renderer.draw_image(
                        Image::new(frames.images[index].clone()).opacity(opacity),
                        area,
                        area,
                    );
                }
            }
        }
        if sharp > 0.0 {
            self.sharp.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                &renderer::Style {
                    text_color: Color {
                        a: style.text_color.a * sharp,
                        ..style.text_color
                    },
                },
                layout.child(0),
                cursor,
                viewport,
            );
        }
    }
}
impl<'a, Message: 'a> From<Secret<'a, Message>> for Element<'a, Message> {
    fn from(secret: Secret<'a, Message>) -> Self {
        Self::new(secret)
    }
}
