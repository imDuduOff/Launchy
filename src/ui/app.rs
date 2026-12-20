use std::time::Duration;

use iced::Element;
use iced::{Application, Command, Subscription, Theme};

use crate::ui::messages::Message;
use crate::ui::state::AppState;
use crate::ui::theme::launchy_theme;
use crate::ui::view;

pub struct LaunchyApp {
    state: AppState,
}

impl Application for LaunchyApp {
    type Executor = iced::executor::Default;
    type Message = Message;
    type Theme = Theme;
    type Flags = ();

    fn new(_flags: Self::Flags) -> (Self, Command<Message>) {
        (
            Self {
                state: AppState::load(),
            },
            Command::none(),
        )
    }

    fn title(&self) -> String {
        "Launchy".to_string()
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        self.state.update(message)
    }

    fn view(&self) -> Element<'_, Message, Theme, iced::Renderer> {
        view::view(&self.state)
    }

    fn theme(&self) -> Theme {
        launchy_theme()
    }

    fn subscription(&self) -> Subscription<Message> {
        iced::time::every(Duration::from_millis(500)).map(|_| Message::Poll)
    }
}
