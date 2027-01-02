use super::{Renderer, Theme};
use iced::{
    Element, Length, Rectangle, Size,
    advanced::{
        Layout, Widget, layout, renderer,
        svg::{Handle, Renderer as _, Svg},
        widget::Tree,
    },
    mouse,
};
use std::sync::LazyLock;

macro_rules! glyphs {
    ($($name:ident => $file:literal),* $(,)?) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum Glyph { $($name),* }
        static HANDLES: LazyLock<Vec<Handle>> = LazyLock::new(|| {
            vec![$(Handle::from_memory(
                include_bytes!(concat!("../../../assets/icons/", $file, ".svg")).as_slice(),
            )),*]
        });
    };
}
glyphs! {
    Voice => "voice",
    Listen => "listen",
    History => "history",
    Stats => "stats",
    Preferences => "preferences",
    Microphone => "microphone",
    Copy => "copy",
    Check => "check",
    Close => "close",
    Search => "search",
    Chevron => "chevron",
    Forward => "forward",
    Keyboard => "keyboard",
    Writing => "writing",
    Nearby => "nearby",
    Dictionary => "dictionary",
    Sound => "sound",
    Lower => "lower",
    Pill => "pill",
    Power => "power",
    Globe => "globe",
    Account => "account",
    Save => "save",
    Refresh => "refresh",
    Plus => "plus",
    Alert => "alert",
    Info => "info",
    Stop => "stop",
    Trash => "trash",
    Task => "task",
    Lock => "lock",
    Computer => "computer",
    Cloud => "cloud",
    Download => "download",
    Import => "import",
    Pause => "pause",
    Model => "model",
}

impl Glyph {
    pub fn draw(self, renderer: &mut Renderer, bounds: Rectangle, color: iced::Color) {
        renderer.draw_svg(
            Svg::new(HANDLES[self as usize].clone()).color(color),
            bounds,
            bounds,
        );
    }
}

pub struct Icon {
    glyph: Glyph,
    size: f32,
    color: Option<fn(&Theme) -> iced::Color>,
}
impl Icon {
    pub fn new(glyph: Glyph, size: f32) -> Self {
        Self {
            glyph,
            size,
            color: None,
        }
    }
    pub fn color(mut self, color: fn(&Theme) -> iced::Color) -> Self {
        self.color = Some(color);
        self
    }
}
impl<Message> Widget<Message, Theme, Renderer> for Icon {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.size), Length::Fixed(self.size))
    }
    fn layout(&mut self, _: &mut Tree, _: &Renderer, _: &layout::Limits) -> layout::Node {
        layout::Node::new(Size::new(self.size, self.size))
    }
    fn draw(
        &self,
        _: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
        let color = self.color.map_or(style.text_color, |color| color(theme));
        self.glyph.draw(renderer, layout.bounds(), color);
    }
}
impl<'a, Message: 'a> From<Icon> for Element<'a, Message> {
    fn from(icon: Icon) -> Self {
        Self::new(icon)
    }
}
