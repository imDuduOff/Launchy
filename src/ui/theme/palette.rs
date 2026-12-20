use iced::theme::Palette;
use iced::{Color, Theme};

pub fn launchy_theme() -> Theme {
    Theme::custom(
        "Launchy".to_string(),
        Palette {
            background: color(0.043, 0.051, 0.075),
            text: color(0.93, 0.95, 1.0),
            primary: color(0.45, 0.58, 1.0),
            success: color(0.35, 0.82, 0.62),
            danger: color(0.96, 0.38, 0.45),
        },
    )
}

pub fn background() -> Color {
    color(0.043, 0.051, 0.075)
}

pub fn surface() -> Color {
    color(0.075, 0.087, 0.125)
}

pub fn surface_strong() -> Color {
    color(0.105, 0.122, 0.175)
}

pub fn text() -> Color {
    color(0.93, 0.95, 1.0)
}

pub fn text_muted() -> Color {
    color(0.62, 0.68, 0.80)
}

pub fn accent() -> Color {
    color(0.45, 0.58, 1.0)
}

pub fn accent_soft() -> Color {
    color(0.30, 0.40, 0.78)
}

pub fn success() -> Color {
    color(0.35, 0.82, 0.62)
}

pub fn warning() -> Color {
    color(0.98, 0.72, 0.35)
}

pub fn danger() -> Color {
    color(0.96, 0.38, 0.45)
}

pub fn info() -> Color {
    color(0.40, 0.72, 0.98)
}

fn color(red: f32, green: f32, blue: f32) -> Color {
    Color::from_rgb(red, green, blue)
}
