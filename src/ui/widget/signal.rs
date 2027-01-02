use super::{Renderer, Theme, quad};
use crate::{
    audio::recorder::Levels,
    ui::theme::{PILL, tokens},
};
use iced::{
    Color, Element, Event, Length, Rectangle, Size,
    advanced::{
        Clipboard, Layout, Shell, Widget, layout, renderer,
        widget::{Tree, tree},
    },
    mouse,
    window::{self, RedrawRequest},
};
use std::time::{Duration, Instant};

const FRAME: Duration = Duration::from_millis(33);

#[derive(Clone, Default)]
pub enum Source {
    #[default]
    Still,
    Working,
    Live(Levels),
    Fixed(f32),
}
impl Source {
    fn level(&self) -> f32 {
        match self {
            Self::Still | Self::Working => 0.0,
            Self::Live(levels) => levels.level(),
            Self::Fixed(level) => *level,
        }
    }
    fn moving(&self) -> bool {
        matches!(self, Self::Live(_) | Self::Working)
    }
}

pub struct Signal {
    source: Source,
    bars: usize,
    size: Size<Length>,
    meter: bool,
    color: fn(&Theme) -> Color,
}
impl Signal {
    pub fn wave(source: Source, height: f32, color: fn(&Theme) -> Color) -> Self {
        Self {
            source,
            bars: 0,
            size: Size::new(Length::Fill, Length::Fixed(height)),
            meter: false,
            color,
        }
    }
    pub fn meter(source: Source, bars: usize, color: fn(&Theme) -> Color) -> Self {
        Self {
            source,
            bars,
            size: Size::new(Length::Fixed(bars as f32 * 7.0 - 3.0), Length::Fixed(18.0)),
            meter: true,
            color,
        }
    }
}
struct State {
    level: f32,
    time: f32,
    last: Option<Instant>,
}
impl<Message> Widget<Message, Theme, Renderer> for Signal {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State {
            level: self.source.level(),
            time: 0.8,
            last: None,
        })
    }
    fn size(&self) -> Size<Length> {
        self.size
    }
    fn layout(&mut self, _: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, self.size.width, self.size.height)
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
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            return;
        };
        let state = tree.state.downcast_mut::<State>();
        let target = self.source.level();
        if self.source.moving() {
            let elapsed = state
                .last
                .map_or(0.0, |last| (*now - last).as_secs_f32().min(0.1));
            let rate = if target > state.level { 22.0 } else { 9.0 };
            state.level += (target - state.level) * (elapsed * rate).min(1.0);
            state.time += elapsed;
            state.last = Some(*now);
            shell.request_redraw_at(RedrawRequest::At(*now + FRAME));
        } else {
            state.level = target;
            state.last = None;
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
        let color = (self.color)(theme);
        if self.meter {
            let lit = state.level * self.bars as f32;
            for i in 0..self.bars {
                let fill = (lit - i as f32).clamp(0.0, 1.0);
                let height = 5.0 + (bounds.height - 5.0) * fill;
                quad(
                    renderer,
                    Rectangle {
                        x: bounds.x + i as f32 * 7.0,
                        y: bounds.center_y() - height / 2.0,
                        width: 4.0,
                        height,
                    },
                    if fill > 0.0 { color } else { t.line_strong },
                    Color::TRANSPARENT,
                    0.0,
                    PILL,
                );
            }
            return;
        }
        const STEP: f32 = 9.0;
        let bars = (((bounds.width + 5.0) / STEP) as usize).max(1);
        let left = bounds.x + (bounds.width - (bars as f32 * STEP - 5.0)) / 2.0;
        for i in 0..bars {
            let x = i as f32;
            let place = x / (bars.max(2) - 1) as f32;
            let center = 1.0 - (place * 2.0 - 1.0).abs();
            let grain = ((x * 12.989).sin() * 43_758.547).fract().abs();
            let (reach, alpha) = match self.source {
                Source::Still => (0.05 + 0.16 * center * (0.4 + 0.6 * grain), 0.35),
                Source::Working => {
                    let wave = 0.5 + 0.5 * (state.time * 6.0 - x * 0.42).sin();
                    (0.07 + 0.3 * wave * wave * center.sqrt(), 0.3 + 0.7 * wave)
                }
                Source::Live(_) | Source::Fixed(_) => {
                    let wobble = 0.5 + 0.5 * (state.time * (5.0 + 3.0 * grain) + grain * 6.3).sin();
                    let envelope = 0.15 + 0.85 * center.powf(0.8);
                    (
                        0.06 + 0.94 * state.level * envelope * (0.3 + 0.7 * wobble),
                        0.6 + 0.4 * center,
                    )
                }
            };
            let height = (bounds.height * reach).max(4.0);
            quad(
                renderer,
                Rectangle {
                    x: left + x * STEP,
                    y: bounds.center_y() - height / 2.0,
                    width: 4.0,
                    height,
                },
                color.scale_alpha(alpha),
                Color::TRANSPARENT,
                0.0,
                PILL,
            );
        }
    }
}
impl<'a, Message: 'a> From<Signal> for Element<'a, Message> {
    fn from(signal: Signal) -> Self {
        Self::new(signal)
    }
}
