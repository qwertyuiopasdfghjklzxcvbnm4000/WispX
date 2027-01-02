use iced::{
    Color, Font, Point, Size,
    advanced::{
        graphics::text::{
            cosmic_text::{Buffer, Color as Ink, Metrics, Shaping, SwashCache},
            font_system, to_attributes,
        },
        image::Handle,
    },
};
use std::hash::{BuildHasher, RandomState};

pub const LEVELS: usize = 5;
const MIN_SIGMA: f32 = 1.5;
const MAX_SIGMA: f32 = 4.5;
const ROW_SIGMA: f32 = 3.0;

pub struct Run<'a> {
    pub text: &'a str,
    pub font: Font,
    pub size: f32,
    pub line_height: f32,
    pub origin: Point,
    pub bounds: Size,
}

pub struct Mask {
    alpha: Vec<f32>,
    width: usize,
    height: usize,
}
impl Mask {
    pub fn new(size: Size) -> Self {
        let width = size.width.ceil().clamp(1.0, 2400.0) as usize;
        let height = size.height.ceil().clamp(1.0, 800.0) as usize;
        Self {
            alpha: vec![0.0; width * height],
            width,
            height,
        }
    }
    pub fn draw(&mut self, run: &Run<'_>) {
        let mut system = font_system().write().expect("font system");
        let fonts = system.raw();
        let mut buffer = Buffer::new(fonts, Metrics::new(run.size, run.size * run.line_height));
        buffer.set_size(fonts, Some(run.bounds.width), Some(run.bounds.height));
        buffer.set_text(
            fonts,
            run.text,
            &to_attributes(run.font),
            Shaping::Advanced,
            None,
        );
        let (left, top) = (run.origin.x.round() as i32, run.origin.y.round() as i32);
        buffer.draw(
            fonts,
            &mut SwashCache::new(),
            Ink::rgb(255, 255, 255),
            |x, y, w, h, color| {
                let coverage = f32::from(color.a()) / 255.0;
                for y in y + top..y + top + h as i32 {
                    for x in x + left..x + left + w as i32 {
                        if x >= 0 && y >= 0 && x < self.width as i32 && y < self.height as i32 {
                            let pixel = &mut self.alpha[y as usize * self.width + x as usize];
                            *pixel += coverage * (1.0 - *pixel);
                        }
                    }
                }
            },
        );
    }
    fn blurred(&self, sigma: f32, color: Color) -> Handle {
        let mut alpha = self.alpha.clone();
        gaussian(&mut alpha, self.width, sigma);
        let [r, g, b, _] = color.into_rgba8();
        let pixels: Vec<u8> = alpha
            .iter()
            .flat_map(|a| [r, g, b, (a * 255.0).round() as u8])
            .collect();
        Handle::from_rgba(self.width as u32, self.height as u32, pixels)
    }
    pub fn row(&self, color: Color) -> Handle {
        self.blurred(ROW_SIGMA, color)
    }
}

pub struct Frames {
    pub images: Vec<Handle>,
    pub pad: f32,
    pub size: Size,
}

fn decoy(secret: &str) -> String {
    let seed = RandomState::new();
    (0..secret.chars().count())
        .map(|i| char::from(b'a' + (seed.hash_one(i) % 26) as u8))
        .collect()
}

pub fn secret(text: &str, font: Font, size: f32, line_height: f32, color: Color) -> Frames {
    let pad = (3.0 * MAX_SIGMA).ceil();
    let advance = text.chars().count() as f32 * size;
    let bounds = Size::new(advance + pad * 2.0, size * line_height + pad * 2.0);
    let mut mask = Mask::new(bounds);
    mask.draw(&Run {
        text: &decoy(text),
        font,
        size,
        line_height,
        origin: Point::new(pad, pad),
        bounds: Size::new(advance, size * line_height),
    });
    let images = (0..=LEVELS)
        .map(|level| {
            let sigma = MIN_SIGMA + (MAX_SIGMA - MIN_SIGMA) * level as f32 / LEVELS as f32;
            mask.blurred(sigma, color)
        })
        .collect();
    Frames {
        images,
        pad,
        size: Size::new(mask.width as f32, mask.height as f32),
    }
}

fn gaussian(alpha: &mut [f32], width: usize, sigma: f32) {
    let ideal = (4.0 * sigma * sigma + 1.0).sqrt();
    let lower = (ideal.floor() as usize - 1) / 2 * 2 + 1;
    let lower_f = lower as f32;
    let count = ((12.0 * sigma * sigma - 3.0 * lower_f * lower_f - 12.0 * lower_f - 9.0)
        / (-4.0 * lower_f - 4.0))
        .round() as usize;
    let mut scratch = vec![0.0; alpha.len()];
    for pass in 0..3 {
        let radius = if pass < count {
            lower / 2
        } else {
            lower / 2 + 1
        };
        box_pass(alpha, &mut scratch, width, radius, false);
        box_pass(&scratch, alpha, width, radius, true);
    }
}

fn box_pass(input: &[f32], output: &mut [f32], width: usize, radius: usize, vertical: bool) {
    let height = input.len() / width;
    let (lines, length, stride, line_stride) = if vertical {
        (width, height, width, 1)
    } else {
        (height, width, 1, width)
    };
    let divisor = (radius * 2 + 1) as f32;
    for line in 0..lines {
        let start = line * line_stride;
        let mut sum: f32 = (0..=radius.min(length - 1))
            .map(|i| input[start + i * stride])
            .sum();
        for i in 0..length {
            output[start + i * stride] = sum / divisor;
            if i >= radius {
                sum -= input[start + (i - radius) * stride];
            }
            if i + radius + 1 < length {
                sum += input[start + (i + radius + 1) * stride];
            }
        }
    }
}
