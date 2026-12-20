use iced::widget::button;
use iced::Element;
use iced::Theme;

use crate::ui::messages::Message;
use crate::ui::theme::styles;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Danger,
    Text,
}

pub fn action<'a>(
    label: impl Into<Element<'a, Message, Theme>>,
    message: Message,
    kind: ButtonKind,
) -> Element<'a, Message, Theme> {
    let style = match kind {
        ButtonKind::Primary => styles::primary_button(),
        ButtonKind::Secondary => styles::secondary_button(),
        ButtonKind::Danger => styles::danger_button(),
        ButtonKind::Text => styles::text_button(),
    };
    button(label.into()).on_press(message).style(style).into()
}
