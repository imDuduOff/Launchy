use iced::widget::{column, text};
use iced::Element;
use iced::Theme;

use crate::ui::components::common::{action, field, path_field, ButtonKind};
use crate::ui::messages::{Message, PickTarget};
use crate::ui::theme::palette;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameFormState {
    pub title: String,
    pub executable_path: String,
}

pub fn game_form(state: &GameFormState) -> Element<'_, Message, Theme> {
    column![
        text("Ajouter un jeu").size(22).style(palette::text()),
        text("Ajoute un exécutable local à ta bibliothèque.").style(palette::text_muted()),
        field("Titre", &state.title, "Mon jeu", Message::GameTitleChanged),
        path_field(
            "Exécutable",
            &state.executable_path,
            "Aucun exécutable sélectionné",
            || Message::PickPath(PickTarget::Executable)
        ),
        action("Ajouter à Launchy", Message::AddGame, ButtonKind::Primary)
    ]
    .spacing(14)
    .into()
}
