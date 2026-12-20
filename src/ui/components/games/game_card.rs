use iced::widget::{column, container, row, text, Svg};
use iced::Element;
use iced::{Alignment, ContentFit, Length, Theme};

use crate::domain::Game;
use crate::ui::components::common::{action, icon, ButtonKind};
use crate::ui::components::status_badge;
use crate::ui::messages::Message;
use crate::ui::theme::{palette, styles};

pub fn game_card(game: &Game) -> Element<'_, Message, Theme> {
    let id = game.id.clone();
    container(
        row![
            artwork(game, Length::Fixed(340.0), Length::Fixed(220.0)),
            column![
                row![
                    text("★ Recommended").style(palette::warning()),
                    status_badge::game_state(game.state)
                ]
                .spacing(12)
                .align_items(Alignment::Center),
                text(game.title.clone()).size(32).style(palette::text()),
                text("A beautiful game!")
                    .size(16)
                    .style(palette::text_muted()),
                action(
                    row![icon::launch(), text("PLAY")]
                        .spacing(8)
                        .align_items(Alignment::Center),
                    Message::LaunchGame(id.clone()),
                    ButtonKind::Primary
                )
            ]
            .spacing(14)
            .width(Length::Fill),
            column![
                action(
                    icon::details(),
                    Message::SelectGame(id.clone()),
                    ButtonKind::Secondary
                ),
                action(
                    icon::folder(),
                    Message::OpenGameFolder(id.clone()),
                    ButtonKind::Secondary
                ),
                action(icon::remove(), Message::RemoveGame(id), ButtonKind::Danger)
            ]
            .spacing(8)
        ]
        .spacing(20)
        .align_items(Alignment::Center),
    )
    .padding(16)
    .width(Length::Fill)
    .style(styles::card())
    .into()
}

pub fn compact_game_card(game: &Game) -> Element<'_, Message, Theme> {
    container(
        column![
            artwork(game, Length::Fixed(220.0), Length::Fixed(140.0)),
            text(game.title.clone()).size(18).style(palette::text()),
            action(
                row![icon::launch(), text("PLAY")]
                    .spacing(6)
                    .align_items(Alignment::Center),
                Message::LaunchGame(game.id.clone()),
                ButtonKind::Primary
            )
        ]
        .spacing(10),
    )
    .padding(12)
    .width(Length::Fixed(244.0))
    .style(styles::card())
    .into()
}

fn artwork(game: &Game, width: Length, height: Length) -> Element<'static, Message, Theme> {
    let index = game
        .id
        .bytes()
        .fold(0usize, |total, byte| total.wrapping_add(byte as usize))
        % 3;
    let bytes: &'static [u8] = match index {
        0 => include_bytes!("../../../../assets/artwork/castle.svg"),
        1 => include_bytes!("../../../../assets/artwork/torii.svg"),
        _ => include_bytes!("../../../../assets/artwork/vynora.svg"),
    };
    Svg::new(iced::widget::svg::Handle::from_memory(bytes))
        .width(width)
        .height(height)
        .content_fit(ContentFit::Cover)
        .into()
}
