use iced::theme::{self, Theme};

pub fn card() -> theme::Container {
    theme::Container::Box
}

pub fn primary_button() -> theme::Button {
    theme::Button::Primary
}

pub fn secondary_button() -> theme::Button {
    theme::Button::Secondary
}

pub fn danger_button() -> theme::Button {
    theme::Button::Destructive
}

pub fn text_button() -> theme::Button {
    theme::Button::Text
}

pub fn page_theme() -> Theme {
    super::palette::launchy_theme()
}
