use iced::widget::{column, container, row, text, text_input};
use iced::Element;
use iced::{Alignment, Length, Theme};

use crate::ui::components::common::{action, ButtonKind};
use crate::ui::messages::Message;
use crate::ui::theme::palette;
use crate::util::strings::{is_blank, truncate};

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

pub fn path_field<'a, F>(
    label: &'a str,
    value: &'a str,
    placeholder: &'a str,
    on_pick: F,
) -> Element<'a, Message, Theme>
where
    F: Fn() -> Message + 'a,
{
    let display = if is_blank(value) { placeholder } else { value };
    column![
        text(label).style(palette::text_muted()).size(14),
        row![
            container(text(truncate(display, 64)).style(palette::text_muted()))
                .padding(12)
                .width(Length::Fill)
                .style(iced::theme::Container::Box),
            action("Choisir", on_pick(), ButtonKind::Secondary)
        ]
        .spacing(8)
        .align_items(Alignment::Center)
    ]
    .spacing(6)
    .into()
}
