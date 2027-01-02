use iced::{
    Background, Border, Color, Font, Shadow, Theme,
    font::Weight,
    widget::{scrollable, text, text_input},
};

pub const SANS: Font = Font::with_name("Hanken Grotesk");
pub const MEDIUM: Font = Font {
    weight: Weight::Medium,
    ..SANS
};
pub const SEMIBOLD: Font = Font {
    weight: Weight::Semibold,
    ..SANS
};
pub const DISPLAY: Font = Font::with_name("Newsreader Display");
pub const SPOKEN: Font = Font::with_name("Newsreader Text");

pub const FONTS: [&[u8]; 5] = [
    include_bytes!("../../assets/fonts/HankenGrotesk-Regular.ttf"),
    include_bytes!("../../assets/fonts/HankenGrotesk-Medium.ttf"),
    include_bytes!("../../assets/fonts/HankenGrotesk-SemiBold.ttf"),
    include_bytes!("../../assets/fonts/NewsreaderDisplay-Regular.ttf"),
    include_bytes!("../../assets/fonts/NewsreaderText-Regular.ttf"),
];

pub const RADIUS: f32 = 10.0;
pub const RADIUS_LARGE: f32 = 18.0;
pub const PILL: f32 = 999.0;

pub struct Tokens {
    pub ground: Color,
    pub ground_deep: Color,
    pub surface: Color,
    pub raised: Color,
    pub sunken: Color,
    pub hover: Color,
    pub press: Color,
    pub line: Color,
    pub line_strong: Color,
    pub ink: Color,
    pub muted: Color,
    pub faint: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_press: Color,
    pub accent_soft: Color,
    pub on_accent: Color,
    pub live: Color,
    pub live_soft: Color,
    pub warn: Color,
    pub warn_soft: Color,
    pub shadow: Color,
}

const fn rgb(hex: u32) -> Color {
    Color::from_rgb8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

static LIGHT: Tokens = Tokens {
    ground: rgb(0xeff2f1),
    ground_deep: rgb(0xdfe8e5),
    surface: rgb(0xfbfcfc),
    raised: rgb(0xffffff),
    sunken: rgb(0xe4e9e7),
    hover: rgb(0xe7ecea),
    press: rgb(0xd9e1de),
    line: rgb(0xd5dcd9),
    line_strong: rgb(0xb4c0bb),
    ink: rgb(0x12201d),
    muted: rgb(0x50605b),
    faint: rgb(0x84928d),
    accent: rgb(0x0b6354),
    accent_hover: rgb(0x0e7362),
    accent_press: rgb(0x084d42),
    accent_soft: rgb(0xd3e8e2),
    on_accent: rgb(0xffffff),
    live: rgb(0xb3302a),
    live_soft: rgb(0xf7dfdb),
    warn: rgb(0x855200),
    warn_soft: rgb(0xf6e8cd),
    shadow: rgb(0x0a1210),
};

static DARK: Tokens = Tokens {
    ground: rgb(0x0e1413),
    ground_deep: rgb(0x152623),
    surface: rgb(0x161e1c),
    raised: rgb(0x1e2826),
    sunken: rgb(0x0a0f0e),
    hover: rgb(0x212c29),
    press: rgb(0x2a3734),
    line: rgb(0x273330),
    line_strong: rgb(0x40504b),
    ink: rgb(0xe9f0ed),
    muted: rgb(0xa1b1ac),
    faint: rgb(0x6c7d77),
    accent: rgb(0x7ddac4),
    accent_hover: rgb(0x96e5d2),
    accent_press: rgb(0x62c2ab),
    accent_soft: rgb(0x1a3a34),
    on_accent: rgb(0x06201b),
    live: rgb(0xff7e6e),
    live_soft: rgb(0x3d201c),
    warn: rgb(0xe9b95f),
    warn_soft: rgb(0x362a13),
    shadow: rgb(0x000000),
};

pub fn tokens(theme: &Theme) -> &'static Tokens {
    if theme.extended_palette().is_dark {
        &DARK
    } else {
        &LIGHT
    }
}

pub fn style(theme: &Theme) -> iced::theme::Style {
    let t = tokens(theme);
    iced::theme::Style {
        background_color: t.ground,
        text_color: t.ink,
    }
}

pub fn muted(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(tokens(theme).muted),
    }
}

pub fn warn(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(tokens(theme).warn),
    }
}

pub fn input(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let t = tokens(theme);
    let (fill, line, width) = match status {
        text_input::Status::Active => (t.surface, t.line_strong, 1.0),
        text_input::Status::Hovered => (t.raised, t.faint, 1.0),
        text_input::Status::Focused { .. } => (t.raised, t.accent, 2.0),
        text_input::Status::Disabled => (t.sunken, t.line, 1.0),
    };
    text_input::Style {
        background: fill.into(),
        border: Border {
            color: line,
            width,
            radius: RADIUS.into(),
        },
        icon: t.muted,
        placeholder: t.muted,
        value: if status == text_input::Status::Disabled {
            t.faint
        } else {
            t.ink
        },
        selection: t.accent.scale_alpha(0.3),
    }
}

pub fn scroll(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let t = tokens(theme);
    let active = matches!(
        status,
        scrollable::Status::Hovered {
            is_vertical_scrollbar_hovered: true,
            ..
        } | scrollable::Status::Dragged { .. }
    );
    let rail = scrollable::Rail {
        background: None,
        border: Border::default(),
        scroller: scrollable::Scroller {
            background: Background::Color(if active { t.faint } else { t.line_strong }),
            border: Border {
                radius: PILL.into(),
                ..Border::default()
            },
        },
    };
    scrollable::Style {
        container: iced::widget::container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
        auto_scroll: scrollable::AutoScroll {
            background: t.raised.into(),
            border: Border {
                radius: PILL.into(),
                width: 1.0,
                color: t.line,
            },
            shadow: Shadow::default(),
            icon: t.ink,
        },
    }
}
