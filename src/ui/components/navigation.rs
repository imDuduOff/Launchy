use iced::widget::{button, column, container};
use iced::Element;
use iced::{Length, Theme};

use crate::ui::components::common::icon;
use crate::ui::messages::{Message, Page};

pub fn view<'a>(current: &'a Page) -> Element<'a, Message, Theme> {
    column![
        container(icon::library())
            .padding(10)
            .style(iced::theme::Container::Box),
        navigation_button(
            icon::home(),
            Page::Library,
            matches!(current, Page::Library | Page::AddGame | Page::Details(_))
        ),
        navigation_button(
            icon::games(),
            Page::Downloads,
            matches!(current, Page::Downloads)
        ),
        navigation_button(
            icon::settings(),
            Page::Settings,
            matches!(current, Page::Settings)
        ),
        navigation_button(
            icon::profile(),
            Page::Onboarding,
            matches!(current, Page::Onboarding)
        )
    ]
    .spacing(18)
    .padding(16)
    .width(Length::Fixed(84.0))
    .height(Length::Fill)
    .into()
}

fn navigation_button<'a>(
    icon: Element<'a, Message, Theme>,
    page: Page,
    selected: bool,
) -> Element<'a, Message, Theme> {
    let style = if selected {
        iced::theme::Button::Primary
    } else {
        iced::theme::Button::Text
    };
    button(icon)
        .on_press(Message::Navigate(page))
        .width(Length::Fixed(52.0))
        .height(Length::Fixed(52.0))
        .style(style)
        .into()
}
