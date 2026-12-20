use iced::widget::{container, row, Column, Image, Svg};
use iced::{ContentFit, Element, Length, Theme};

use crate::ui::components::{header, navigation};
use crate::ui::messages::{Message, Page};
use crate::ui::pages::{add_game, details, library, onboarding, settings};
use crate::ui::state::AppState;

pub fn view(state: &AppState) -> Element<'_, Message, Theme> {
    let page = match &state.page {
        Page::Onboarding => onboarding::view(&state.onboarding),
        Page::Library => library::view(&state.collection, &state.filter),
        Page::AddGame => add_game::view(&state.game_form),
        Page::Downloads => details::downloads_view(&state.download_form, &state.sessions),
        Page::Settings => settings::view(&state.settings),
        Page::Details(id) => {
            let session = state.sessions.iter().find(|session| &session.game_id == id);
            match state.collection.get(id) {
                Some(game) => details::game_details_view(game, session),
                None => library::view(&state.collection, &state.filter),
            }
        }
    };
    let title = page_title(&state.page);
    let content = if state.page == Page::Onboarding {
        page
    } else {
        row![
            navigation::view(&state.page),
            Column::new()
                .spacing(18)
                .width(Length::Fill)
                .push(header::view(title, state.status.as_ref()))
                .push(page)
        ]
        .spacing(0)
        .into()
    };
    container(
        Column::new()
            .push(wallpaper(state))
            .push(container(content).padding(20).width(Length::Fill)),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn page_title(page: &Page) -> &'static str {
    match page {
        Page::Onboarding => "Bienvenue",
        Page::Library => "Hello, user",
        Page::AddGame => "Ajouter un jeu",
        Page::Downloads => "Téléchargements",
        Page::Details(_) => "Détail du jeu",
        Page::Settings => "Réglages",
    }
}

fn wallpaper(state: &AppState) -> Element<'static, Message, Theme> {
    if let Some(wallpaper) = &state.wallpaper {
        return Image::new(wallpaper.handle.clone())
            .width(Length::Fill)
            .height(Length::Fixed(140.0))
            .content_fit(ContentFit::Cover)
            .into();
    }
    let bytes: &'static [u8] = match state.settings.builtin_wallpaper.as_str() {
        "grid" => include_bytes!("../../assets/wallpapers/grid.svg"),
        "pastel" => include_bytes!("../../assets/wallpapers/pastel.svg"),
        _ => include_bytes!("../../assets/wallpapers/aurora.svg"),
    };
    Svg::new(iced::widget::svg::Handle::from_memory(bytes))
        .width(Length::Fill)
        .height(Length::Fixed(140.0))
        .content_fit(ContentFit::Cover)
        .into()
}
