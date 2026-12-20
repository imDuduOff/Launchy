use iced::widget::{checkbox, column, row, text};
use iced::Element;
use iced::Theme;

use crate::config::LaunchySettings;
use crate::ui::components::common::{action, field, path_field, ButtonKind};
use crate::ui::messages::{Message, PickTarget};
use crate::ui::theme::palette;

pub fn view(settings: &LaunchySettings) -> Element<'_, Message, Theme> {
    column![
        text("Réglages").size(24).style(palette::text()),
        path_field(
            "Bibliothèque",
            &settings.library_dir,
            "Choisis un dossier",
            || Message::PickPath(PickTarget::Library)
        ),
        path_field(
            "Téléchargements",
            &settings.downloads_dir,
            "Choisis un dossier",
            || Message::PickPath(PickTarget::Downloads)
        ),
        path_field(
            "Wallpaper personnalisé",
            settings.wallpaper_path.as_deref().unwrap_or_default(),
            "Choisis une image PNG ou JPEG",
            || Message::PickPath(PickTarget::Wallpaper)
        ),
        field(
            "Wallpaper intégré",
            &settings.builtin_wallpaper,
            "pastel, aurora ou grid",
            Message::SettingsBuiltinWallpaperChanged
        ),
        checkbox("GameCheck™ actif", settings.gamecheck_enabled)
            .on_toggle(Message::SettingsGamecheckToggled),
        row![
            action("Enregistrer", Message::SaveSettings, ButtonKind::Primary),
            action(
                "Charger le wallpaper",
                Message::LoadWallpaper,
                ButtonKind::Secondary
            ),
            action(
                "Retirer le wallpaper",
                Message::ClearWallpaper,
                ButtonKind::Text
            )
        ]
        .spacing(10)
    ]
    .spacing(16)
    .max_width(760)
    .into()
}
