use iced::{Application, Settings};

use launchy::ui::app::LaunchyApp;

fn main() -> iced::Result {
    LaunchyApp::run(Settings {
        id: Some("fr.launchy.app".to_string()),
        window: iced::window::Settings {
            size: [1180.0, 740.0].into(),
            min_size: Some([900.0, 600.0].into()),
            position: iced::window::Position::Centered,
            ..iced::window::Settings::default()
        },
        ..Settings::default()
    })
}
