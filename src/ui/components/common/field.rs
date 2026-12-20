use iced::widget::{column, text, text_input};
use iced::Element;
use iced::Theme;

use crate::ui::messages::Message;
use crate::ui::theme::palette;

pub fn field<'a, F>(
    label: &'a str,
    value: &'a str,
    placeholder: &'a str,
    on_change: F,
) -> Element<'a, Message, Theme>
where
    F: Fn(String) -> Message + 'a,
{
    column![
        text(label).style(palette::text_muted()).size(14),
        text_input(placeholder, value)
            .on_input(on_change)
            .padding(12)
    ]
    .spacing(6)
    .into()
}
