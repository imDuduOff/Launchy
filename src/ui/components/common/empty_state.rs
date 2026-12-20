use iced::widget::{column, text};
use iced::Element;
use iced::{Alignment, Theme};

use crate::ui::messages::Message;
use crate::ui::theme::palette;

pub fn empty_state<'a>(title: &'a str, message: &'a str) -> Element<'a, Message, Theme> {
    column![
        text(title).size(24).style(palette::text()),
        text(message).style(palette::text_muted())
    ]
    .align_items(Alignment::Center)
    .spacing(8)
    .into()
}
