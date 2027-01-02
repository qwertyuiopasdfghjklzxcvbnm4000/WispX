use super::{
    theme::tokens,
    widget::{Renderer, Theme},
};
use iced::{
    Element, Fill, Point, Rectangle, Size, mouse,
    widget::canvas::{
        self, Canvas, Frame, Geometry, LineCap, LineJoin, Path, Stroke, gradient::Linear,
        path::Builder,
    },
};

pub const HEIGHT: f32 = 200.0;
const DAYS: usize = 30;

pub fn number(value: u64) -> String {
    let digits = value.to_string();
    let mut result = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            result.push(',');
        }
        result.push(digit);
    }
    result
}

pub fn ceiling(daily: &[u64; DAYS]) -> u64 {
    let most = daily.iter().copied().max().unwrap_or_default().max(1);
    let magnitude = 10_u64.pow(most.ilog10());
    [1, 2, 5, 10]
        .into_iter()
        .map(|step| step * magnitude)
        .find(|&step| step >= most)
        .unwrap_or(most)
}

struct Chart {
    heights: [f32; DAYS],
}
pub fn chart<'a, Message: 'a>(daily: &[u64; DAYS]) -> Element<'a, Message> {
    let top = ceiling(daily) as f32;
    Canvas::new(Chart {
        heights: daily.map(|words| 1.0 - words as f32 / top),
    })
    .width(Fill)
    .height(HEIGHT)
    .into()
}
impl Chart {
    fn trace(&self, builder: &mut Builder, area: Rectangle) {
        let y = self.heights.map(|height| area.y + height * area.height);
        let step = area.width / (DAYS - 1) as f32;
        let slope = |i: usize| y[i + 1] - y[i];
        let tangent = |i: usize| match i {
            0 => slope(0),
            _ if i == DAYS - 1 => slope(DAYS - 2),
            _ if slope(i - 1) * slope(i) <= 0.0 => 0.0,
            _ => 2.0 * slope(i - 1) * slope(i) / (slope(i - 1) + slope(i)),
        };
        builder.move_to(Point::new(area.x, y[0]));
        for i in 0..DAYS - 1 {
            let x = area.x + i as f32 * step;
            builder.bezier_curve_to(
                Point::new(x + step / 3.0, y[i] + tangent(i) / 3.0),
                Point::new(x + step * 2.0 / 3.0, y[i + 1] - tangent(i + 1) / 3.0),
                Point::new(x + step, y[i + 1]),
            );
        }
    }
}
impl<Message> canvas::Program<Message, Theme, Renderer> for Chart {
    type State = ();
    fn draw(
        &self,
        (): &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let t = tokens(theme);
        let mut frame = Frame::new(renderer, bounds.size());
        let area = Rectangle {
            x: 6.0,
            y: 6.0,
            width: bounds.width - 12.0,
            height: bounds.height - 12.0,
        };
        for i in 0..3 {
            frame.fill_rectangle(
                Point::new(0.0, area.y + area.height * i as f32 / 2.0),
                Size::new(bounds.width, 1.0),
                t.line,
            );
        }
        let filled = Path::new(|builder| {
            self.trace(builder, area);
            builder.line_to(Point::new(area.x + area.width, area.y + area.height));
            builder.line_to(Point::new(area.x, area.y + area.height));
            builder.close();
        });
        frame.fill(
            &filled,
            Linear::new(
                Point::new(0.0, area.y),
                Point::new(0.0, area.y + area.height),
            )
            .add_stop(0.0, t.accent.scale_alpha(0.3))
            .add_stop(1.0, t.accent.scale_alpha(0.02)),
        );
        frame.stroke(
            &Path::new(|builder| self.trace(builder, area)),
            Stroke::default()
                .with_color(t.accent)
                .with_width(2.5)
                .with_line_cap(LineCap::Round)
                .with_line_join(LineJoin::Round),
        );
        let last = Point::new(
            area.x + area.width,
            area.y + self.heights[DAYS - 1] * area.height,
        );
        frame.fill(&Path::circle(last, 6.0), t.surface);
        frame.fill(&Path::circle(last, 4.0), t.accent);
        vec![frame.into_geometry()]
    }
}
