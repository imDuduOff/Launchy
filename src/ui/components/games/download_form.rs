use iced::widget::{column, text};
use iced::Element;
use iced::Theme;

use crate::ui::components::common::{action, field, ButtonKind};
use crate::ui::messages::Message;
use crate::ui::theme::palette;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadFormState {
    pub game_id: String,
    pub title: String,
    pub url: String,
}

impl Default for DownloadFormState {
    fn default() -> Self {
        Self {
            game_id: String::new(),
            title: String::new(),
            url: "https://games.launchy.vynora.fr/game/".to_string(),
        }
    }
}

pub fn download_form(state: &DownloadFormState) -> Element<'_, Message, Theme> {
    column![
        text("Télécharger un jeu").size(22).style(palette::text()),
        text("Le fichier sera enregistré dans ton dossier de téléchargements Launchy.")
            .style(palette::text_muted()),
        field(
            "Identifiant du jeu",
            &state.game_id,
            "game-id",
            Message::DownloadGameIdChanged
        ),
        field(
            "Titre",
            &state.title,
            "Mon jeu",
            Message::DownloadTitleChanged
        ),
        field(
            "URL HTTPS",
            &state.url,
            "https://games.launchy.vynora.fr/game/...",
            Message::DownloadUrlChanged
        ),
        action("Télécharger", Message::DownloadSubmit, ButtonKind::Primary)
    ]
    .spacing(14)
    .into()
}
