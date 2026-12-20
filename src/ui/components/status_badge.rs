use iced::widget::{container, text};
use iced::Element;
use iced::Theme;

use crate::domain::{GameState, Severity};
use crate::ui::messages::StatusKind;
use crate::ui::theme::palette;

pub fn game_state(state: GameState) -> Element<'static, Message, Theme> {
    let (label, color) = match state {
        GameState::Discovered => ("Découvert", palette::text_muted()),
        GameState::Installed => ("Installé", palette::info()),
        GameState::Running => ("En cours", palette::success()),
        GameState::Stopped => ("Arrêté", palette::text_muted()),
        GameState::Updating => ("Mise à jour", palette::warning()),
        GameState::Error => ("Erreur", palette::danger()),
    };
    badge(label, color)
}

pub fn severity(severity: Severity) -> Element<'static, Message, Theme> {
    let (label, color) = match severity {
        Severity::Minor => ("Mineure", palette::info()),
        Severity::Moderate => ("Modérée", palette::warning()),
        Severity::Critical => ("Critique", palette::danger()),
    };
    badge(label, color)
}

pub fn status(kind: StatusKind) -> Element<'static, Message, Theme> {
    let color = match kind {
        StatusKind::Info => palette::info(),
        StatusKind::Success => palette::success(),
        StatusKind::Warning => palette::warning(),
        StatusKind::Error => palette::danger(),
    };
    badge("Launchy", color)
}

fn badge(label: &'static str, color: iced::Color) -> Element<'static, Message, Theme> {
    container(text(label).size(12).style(color))
        .padding([4, 10])
        .style(iced::theme::Container::Box)
        .align_x(iced::alignment::Horizontal::Center)
        .into()
}

use crate::ui::messages::Message;
