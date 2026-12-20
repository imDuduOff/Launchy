use iced::widget::{column, text};
use iced::Element;
use iced::Theme;

use crate::gamecheck::session::CheckSession;
use crate::ui::components::games::{download_form, DownloadFormState};
use crate::ui::messages::Message;
use crate::ui::theme::palette;

pub fn view<'a>(
    form: &'a DownloadFormState,
    sessions: &'a [CheckSession],
) -> Element<'a, Message, Theme> {
    let mut session_list =
        column![text("Suivi GameCheck™").size(22).style(palette::text())].spacing(8);
    if sessions.is_empty() {
        session_list =
            session_list.push(text("Aucun suivi enregistré.").style(palette::text_muted()));
    } else {
        for session in sessions {
            session_list = session_list.push(
                text(format!(
                    "{} · {} · {}",
                    session.game_id,
                    session.status.as_str(),
                    session.message
                ))
                .style(palette::text_muted()),
            );
        }
    }
    column![
        text("Téléchargements").size(24).style(palette::text()),
        download_form(form),
        session_list
    ]
    .spacing(20)
    .max_width(760)
    .into()
}
