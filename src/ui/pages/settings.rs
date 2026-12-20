use iced::widget::{checkbox, column, row, text};
use iced::Element;
use iced::Theme;

use crate::config::LaunchySettings;
use crate::ui::components::common::{action, field, ButtonKind};
use crate::ui::messages::Message;
use crate::ui::theme::palette;

pub fn view(settings: &LaunchySettings) -> Element<'_, Message, Theme> {
    column![
        text("Réglages").size(24).style(palette::text()),
        field(
            "Bibliothèque",
            &settings.library_dir,
            "/chemin/vers/jeux",
            Message::SettingsLibraryChanged
        ),
        field(
            "Téléchargements",
            &settings.downloads_dir,
            "/chemin/vers/downloads",
            Message::SettingsDownloadsChanged
        ),
        field(
            "Wallpaper personnalisé",
            settings.wallpaper_path.as_deref().unwrap_or_default(),
            "/chemin/vers/image.png",
            Message::SettingsWallpaperChanged
        ),
        field(
            "Wallpaper intégré",
            &settings.builtin_wallpaper,
            "aurora ou grid",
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
