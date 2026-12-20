use iced::widget::{column, row, text};
use iced::Element;
use iced::Theme;

use crate::domain::Game;
use crate::gamecheck::session::CheckSession;
use crate::ui::components::common::{action, ButtonKind};
use crate::ui::components::status_badge;
use crate::ui::messages::{Message, Page};
use crate::ui::theme::palette;

pub fn view<'a>(game: &'a Game, session: Option<&'a CheckSession>) -> Element<'a, Message, Theme> {
    let id = game.id.clone();
    let session_view: Element<'a, Message, Theme> = match session {
        Some(session) => column![
            text("GameCheck™").size(20).style(palette::accent()),
            text(format!("Statut : {}", session.status.as_str())).style(palette::text_muted()),
            text(session.message.clone()).style(palette::text()),
            text(format!(
                "Erreurs mineures : {} · modérées : {} · critiques : {}",
                session.minor_errors, session.moderate_errors, session.critical_errors
            ))
            .style(palette::text_muted()),
            match session.severity {
                Some(severity) => status_badge::severity(severity),
                None => text("Aucune erreur détectée")
                    .style(palette::success())
                    .into(),
            }
        ]
        .spacing(8)
        .into(),
        None => text("Aucun suivi actif pour ce jeu.")
            .style(palette::text_muted())
            .into(),
    };
    column![
        text(game.title.clone()).size(30).style(palette::text()),
        status_badge::game_state(game.state),
        text(game.executable_path.clone()).style(palette::text_muted()),
        session_view,
        row![
            action(
                "Lancer",
                Message::LaunchGame(id.clone()),
                ButtonKind::Primary
            ),
            action(
                "Ouvrir le dossier",
                Message::OpenGameFolder(id.clone()),
                ButtonKind::Secondary
            ),
            action("Supprimer", Message::RemoveGame(id), ButtonKind::Danger),
            action("Retour", Message::Navigate(Page::Library), ButtonKind::Text)
        ]
        .spacing(10)
    ]
    .spacing(16)
    .max_width(760)
    .into()
}
