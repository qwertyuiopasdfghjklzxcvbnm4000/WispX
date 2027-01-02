mod control;
mod entrance;
mod history_row;
mod icon;
mod secret;
mod select;
mod signal;
mod switch;
mod tabs;

pub use control::{Control, Kind};
pub use entrance::{Backdrop, Entrance};
pub use history_row::HistoryRow;
pub use icon::{Glyph, Icon};
pub use secret::Secret;
pub use select::Select;
pub use signal::{Signal, Source};
pub use switch::Switch;
pub use tabs::{Tabs, TabsKind};

use super::theme::Tokens;
use iced::{
    Border, Color, Rectangle, Vector,
    advanced::{Renderer as _, renderer::Quad},
    keyboard::{Key, key::Named},
};

pub type Renderer = iced::Renderer;
pub type Theme = iced::Theme;

pub fn mix(from: Color, to: Color, amount: f32) -> Color {
    let blend = |a: f32, b: f32| a + (b - a) * amount;
    Color {
        r: blend(from.r, to.r),
        g: blend(from.g, to.g),
        b: blend(from.b, to.b),
        a: blend(from.a, to.a),
    }
}

pub fn quad(
    renderer: &mut Renderer,
    bounds: Rectangle,
    fill: Color,
    line: Color,
    width: f32,
    radius: f32,
) {
    if bounds.width <= 0.0 || bounds.height <= 0.0 {
        return;
    }
    renderer.fill_quad(
        Quad {
            bounds,
            border: Border {
                color: line,
                width,
                radius: radius.into(),
            },
            ..Quad::default()
        },
        fill,
    );
}

pub fn elevate(
    renderer: &mut Renderer,
    bounds: Rectangle,
    radius: f32,
    strength: f32,
    tokens: &Tokens,
) {
    const RINGS: u8 = 8;
    let alpha = if tokens.shadow == Color::BLACK {
        0.045
    } else {
        0.009
    };
    for ring in 0..RINGS {
        let spread = f32::from(ring).powf(1.2) * strength;
        quad(
            renderer,
            bounds.expand(spread) + Vector::new(0.0, strength * 2.5),
            tokens.shadow.scale_alpha(alpha),
            Color::TRANSPARENT,
            0.0,
            radius + spread,
        );
    }
}

pub fn focus_ring(renderer: &mut Renderer, bounds: Rectangle, radius: f32, tokens: &Tokens) {
    quad(
        renderer,
        bounds.expand(3.0),
        Color::TRANSPARENT,
        tokens.accent,
        2.0,
        radius + 3.0,
    );
}

pub fn activates(key: &Key) -> bool {
    matches!(key, Key::Named(Named::Enter | Named::Space))
        || matches!(key, Key::Character(c) if c == " ")
}

#[derive(Default)]
pub struct Focus(pub bool);
impl iced::advanced::widget::operation::Focusable for Focus {
    fn is_focused(&self) -> bool {
        self.0
    }
    fn focus(&mut self) {
        self.0 = true;
    }
    fn unfocus(&mut self) {
        self.0 = false;
    }
}
