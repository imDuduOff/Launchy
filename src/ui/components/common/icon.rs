use iced::widget::Svg;
use iced::{Element, Length, Theme};

use crate::ui::messages::Message;

pub fn library() -> Element<'static, Message, Theme> {
    svg(&include_bytes!("../../../../assets/icons/library/library.svg")[..])
}

pub fn download() -> Element<'static, Message, Theme> {
    svg(&include_bytes!("../../../../assets/icons/library/download.svg")[..])
}

pub fn launch() -> Element<'static, Message, Theme> {
    svg(&include_bytes!("../../../../assets/icons/library/launch.svg")[..])
}

pub fn home() -> Element<'static, Message, Theme> {
    svg(&include_bytes!("../../../../assets/icons/navigation/home.svg")[..])
}

pub fn games() -> Element<'static, Message, Theme> {
    svg(&include_bytes!("../../../../assets/icons/navigation/games.svg")[..])
}

pub fn settings() -> Element<'static, Message, Theme> {
    svg(&include_bytes!("../../../../assets/icons/navigation/settings.svg")[..])
}

pub fn profile() -> Element<'static, Message, Theme> {
    svg(&include_bytes!("../../../../assets/icons/navigation/profile.svg")[..])
}

pub fn folder() -> Element<'static, Message, Theme> {
    svg(&include_bytes!("../../../../assets/icons/actions/folder.svg")[..])
}

pub fn remove() -> Element<'static, Message, Theme> {
    svg(&include_bytes!("../../../../assets/icons/library/remove.svg")[..])
}

pub fn details() -> Element<'static, Message, Theme> {
    svg(&include_bytes!("../../../../assets/icons/actions/monitor.svg")[..])
}

pub fn wallpaper() -> Element<'static, Message, Theme> {
    svg(&include_bytes!("../../../../assets/icons/application/wallpaper.svg")[..])
}

fn svg(bytes: &'static [u8]) -> Element<'static, Message, Theme> {
    Svg::new(iced::widget::svg::Handle::from_memory(bytes))
        .width(Length::Fixed(24.0))
        .height(Length::Fixed(24.0))
        .into()
}
