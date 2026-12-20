use iced::theme::Palette;
use iced::{Color, Theme};

pub fn launchy_theme() -> Theme {
    Theme::custom(
        "Launchy Pastel".to_string(),
        Palette {
            background: color(0.965, 0.955, 1.0),
            text: color(0.16, 0.15, 0.22),
            primary: color(0.545, 0.36, 0.965),
            success: color(0.06, 0.72, 0.50),
            danger: color(0.95, 0.25, 0.37),
        },
    )
}

pub fn background() -> Color {
    color(0.965, 0.955, 1.0)
}

pub fn surface() -> Color {
    color(1.0, 1.0, 1.0)
}

pub fn surface_strong() -> Color {
    color(0.93, 0.91, 0.99)
}

pub fn text() -> Color {
    color(0.16, 0.15, 0.22)
}

pub fn text_muted() -> Color {
    color(0.44, 0.42, 0.52)
}

pub fn accent() -> Color {
    color(0.545, 0.36, 0.965)
}

pub fn accent_soft() -> Color {
    color(0.77, 0.71, 0.99)
}

pub fn success() -> Color {
    color(0.06, 0.72, 0.50)
}

pub fn warning() -> Color {
    color(0.96, 0.62, 0.04)
}

pub fn danger() -> Color {
    color(0.95, 0.25, 0.37)
}

pub fn info() -> Color {
    color(0.23, 0.51, 0.96)
}

fn color(red: f32, green: f32, blue: f32) -> Color {
    Color::from_rgb(red, green, blue)
}
