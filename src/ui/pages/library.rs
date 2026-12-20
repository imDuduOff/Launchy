use iced::widget::{column, container, row, scrollable, text, Column, Row};
use iced::Element;
use iced::{Alignment, Length, Theme};

use crate::library::{GameCollection, GameFilter};
use crate::ui::components::common::{action, empty_state, field, ButtonKind};
use crate::ui::components::games::{compact_game_card, game_card};
use crate::ui::messages::{Message, Page};
use crate::ui::theme::palette;

pub fn view<'a>(
    collection: &'a GameCollection,
    filter: &'a GameFilter,
) -> Element<'a, Message, Theme> {
    let games = filter.apply(collection.all());
    let mut content = Column::new().spacing(16);
    content = content.push(
        row![
            container(field(
                "Rechercher",
                &filter.query,
                "Nom du jeu",
                Message::GameQueryChanged
            ))
            .width(Length::Fill),
            action(
                "Ajouter un jeu",
                Message::Navigate(Page::AddGame),
                ButtonKind::Primary
            )
        ]
        .spacing(12)
        .align_items(Alignment::Center),
    );
    if games.is_empty() {
        content = content.push(empty_state(
            "Ta bibliothèque est vide",
            "Ajoute un exécutable avec le bouton Ajouter un jeu.",
        ));
    } else {
        let mut games = games.into_iter();
        if let Some(featured) = games.next() {
            content = content.push(game_card(featured));
        }
        let remaining: Vec<_> = games.collect();
        if !remaining.is_empty() {
            content = content.push(text("Tes jeux").size(22).style(palette::text()));
            for chunk in remaining.chunks(3) {
                let mut cards = Row::new().spacing(16);
                for game in chunk {
                    cards = cards.push(compact_game_card(game));
                }
                content = content.push(cards);
            }
        }
    }
    let main = scrollable(content)
        .width(Length::FillPortion(3))
        .height(Length::Fill);
    let notes = container(
        column![
            text("Release Notes").size(24).style(palette::text()),
            text("v0.1.0").size(18).style(palette::accent()),
            text("Welcome to Launchy!").style(palette::text()),
            text("A modern, fast and open game launcher.").style(palette::text_muted()),
            text("✦ New design").style(palette::accent()),
            text("✦ Better performance").style(palette::accent()),
            text("✦ More features").style(palette::accent())
        ]
        .spacing(14),
    )
    .padding(20)
    .width(Length::Fixed(280.0))
    .style(iced::theme::Container::Box);
    row![main, notes]
        .spacing(20)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
