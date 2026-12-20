use iced::widget::{column, container, row, text};
use iced::Element;
use iced::{Alignment, Length, Theme};

use crate::ui::components::common::icon;

use crate::domain::Game;
use crate::ui::components::common::{action, ButtonKind};
use crate::ui::components::status_badge;
use crate::ui::messages::Message;
use crate::ui::theme::{palette, styles};

pub fn game_card(game: &Game) -> Element<'_, Message, Theme> {
    let id = game.id.clone();
    container(
        column![
            row![
                text(game.title.clone()).size(20).style(palette::text()),
                status_badge::game_state(game.state)
            ]
            .spacing(12)
            .align_items(iced::Alignment::Center),
            text(game.executable_path.clone())
                .size(13)
                .style(palette::text_muted()),
            row![
                action(
                    row![icon::launch(), text("Lancer")]
                        .spacing(4)
                        .align_items(Alignment::Center),
                    Message::LaunchGame(id.clone()),
                    ButtonKind::Primary
                ),
                action(
                    "Détails",
                    Message::SelectGame(id.clone()),
                    ButtonKind::Secondary
                ),
                action("Supprimer", Message::RemoveGame(id), ButtonKind::Danger)
            ]
            .spacing(8)
        ]
        .spacing(12),
    )
    .padding(16)
    .width(Length::Fill)
    .style(styles::card())
    .into()
}
