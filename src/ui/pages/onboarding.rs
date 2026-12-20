use iced::widget::{column, container, row, text, Svg};
use iced::{Alignment, Element, Length, Theme};

use crate::config::LaunchySettings;
use crate::ui::components::common::{action, field, path_field, ButtonKind};
use crate::ui::messages::{Message, PickTarget};
use crate::ui::theme::palette;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnboardingState {
    pub library_dir: String,
    pub downloads_dir: String,
    pub wallpaper_path: String,
    pub builtin_wallpaper: String,
}

impl OnboardingState {
    pub fn from_settings(settings: &LaunchySettings) -> Self {
        Self {
            library_dir: settings.library_dir.clone(),
            downloads_dir: settings.downloads_dir.clone(),
            wallpaper_path: settings.wallpaper_path.clone().unwrap_or_default(),
            builtin_wallpaper: settings.builtin_wallpaper.clone(),
        }
    }
}

pub fn view(state: &OnboardingState) -> Element<'_, Message, Theme> {
    let logo = Svg::new(iced::widget::svg::Handle::from_memory(
        &include_bytes!("../../../assets/icons/application/logo.svg")[..],
    ))
    .width(Length::Fixed(84.0))
    .height(Length::Fixed(84.0));
    container(
        column![
            row![logo, text("Launchy").size(42).style(palette::text())]
                .spacing(16)
                .align_items(Alignment::Center),
            text("Ton lanceur de jeux, simple et surveillé par GameCheck™.")
                .size(18)
                .style(palette::text_muted()),
            text("Personnalise ton espace de jeu.")
                .size(24)
                .style(palette::text()),
            path_field(
                "Dossier de la bibliothèque",
                &state.library_dir,
                "Choisis un dossier",
                || Message::PickPath(PickTarget::Library)
            ),
            path_field(
                "Dossier des téléchargements",
                &state.downloads_dir,
                "Choisis un dossier",
                || Message::PickPath(PickTarget::Downloads)
            ),
            path_field(
                "Wallpaper personnalisé",
                &state.wallpaper_path,
                "Choisis une image PNG ou JPEG",
                || Message::PickPath(PickTarget::Wallpaper)
            ),
            field(
                "Wallpaper intégré",
                &state.builtin_wallpaper,
                "pastel, aurora ou grid",
                Message::OnboardingBuiltinWallpaperChanged
            ),
            action("Commencer", Message::OnboardingSubmit, ButtonKind::Primary)
        ]
        .spacing(18)
        .max_width(680),
    )
    .padding(32)
    .style(iced::theme::Container::Box)
    .into()
}
