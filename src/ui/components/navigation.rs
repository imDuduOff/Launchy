use iced::widget::{button, column, row, text};
use iced::Element;
use iced::{Alignment, Length, Theme};

use crate::ui::components::common::icon;

use crate::ui::messages::{Message, Page};
use crate::ui::theme::palette;

pub fn view<'a>(current: &'a Page) -> Element<'a, Message, Theme> {
    column![
        row![
            icon::library(),
            text("Launchy").size(26).style(palette::accent())
        ]
        .spacing(8)
        .align_items(Alignment::Center),
        text("GameCheck™").size(12).style(palette::text_muted()),
        navigation_button(
            "Bibliothèque",
            Page::Library,
            matches!(current, Page::Library)
        ),
        navigation_button(
            "Téléchargements",
            Page::Downloads,
            matches!(current, Page::Downloads)
        ),
        navigation_button(
            "Réglages",
            Page::Settings,
            matches!(current, Page::Settings)
        ),
    ]
    .spacing(12)
    .padding(20)
    .width(Length::Fixed(220.0))
    .into()
}

fn navigation_button<'a>(
    label: &'a str,
    page: Page,
    selected: bool,
) -> Element<'a, Message, Theme> {
    let color = if selected {
        palette::accent()
    } else {
        palette::text_muted()
    };
    button(text(label).style(color))
        .on_press(Message::Navigate(page))
        .width(Length::Fill)
        .style(iced::theme::Button::Text)
        .into()
}
