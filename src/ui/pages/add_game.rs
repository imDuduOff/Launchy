use iced::widget::{column, container};
use iced::Element;
use iced::Theme;

use crate::ui::components::common::{action, ButtonKind};
use crate::ui::components::games::{game_form, GameFormState};
use crate::ui::messages::{Message, Page};

pub fn view(form: &GameFormState) -> Element<'_, Message, Theme> {
    column![
        action(
            "← Bibliothèque",
            Message::Navigate(Page::Library),
            ButtonKind::Text
        ),
        container(game_form(form))
            .padding(24)
            .max_width(680)
            .style(iced::theme::Container::Box)
    ]
    .spacing(18)
    .into()
}
