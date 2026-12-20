use iced::widget::{button, column, row, text};
use iced::Element;
use iced::{Alignment, Length, Theme};

use crate::ui::messages::{Message, StatusMessage};
use crate::ui::theme::palette;

pub fn view<'a>(title: &'a str, status: Option<&'a StatusMessage>) -> Element<'a, Message, Theme> {
    let status_view = match status {
        Some(status) => row![
            text(status.message.clone())
                .style(palette::text_muted())
                .size(14),
            button(text("Fermer").style(palette::text_muted()))
                .on_press(Message::DismissStatus)
                .style(iced::theme::Button::Text)
        ]
        .spacing(8)
        .align_items(Alignment::Center),
        None => row![],
    };
    column![
        row![text(title).size(30).style(palette::text()), status_view]
            .spacing(20)
            .align_items(Alignment::Center),
        iced::widget::horizontal_rule(1)
    ]
    .spacing(16)
    .width(Length::Fill)
    .into()
}
