use iced::widget::{column, container, row, scrollable, text, Column};
use iced::Element;
use iced::{Length, Theme};

use crate::library::{GameCollection, GameFilter};
use crate::ui::components::common::{empty_state, field};
use crate::ui::components::games::{game_card, game_form, GameFormState};
use crate::ui::messages::Message;
use crate::ui::theme::palette;

pub fn view<'a>(
    collection: &'a GameCollection,
    filter: &'a GameFilter,
    form: &'a GameFormState,
) -> Element<'a, Message, Theme> {
    let games = filter.apply(collection.all());
    let mut list = Column::new().spacing(12);
    if games.is_empty() {
        list = list.push(empty_state(
            "Ta bibliothèque est vide",
            "Ajoute un exécutable ou télécharge un jeu depuis la page Téléchargements.",
        ));
    } else {
        for game in games {
            list = list.push(game_card(game));
        }
    }
    let library = column![
        text("Ta bibliothèque").size(24).style(palette::text()),
        field(
            "Rechercher",
            &filter.query,
            "Nom du jeu",
            Message::GameQueryChanged
        ),
        scrollable(list).height(Length::Fill)
    ]
    .spacing(14)
    .width(Length::FillPortion(2));
    let form_panel = container(game_form(form))
        .padding(16)
        .style(iced::theme::Container::Box)
        .width(Length::FillPortion(1));
    row![library, form_panel]
        .spacing(20)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
