use std::path::Path;

use crate::error::{LaunchyError, Result};
use crate::util::files::sanitize_file_name;

pub fn game_url(id: &str) -> String {
    format!(
        "https://games.launchy.vynora.fr/game/{}",
        sanitize_file_name(id)
    )
}

pub fn validate_url(url: &str) -> Result<()> {
    let remainder = url.strip_prefix("https://").ok_or_else(|| {
        LaunchyError::InvalidInput("Game downloads require an HTTPS URL".to_string())
    })?;
    let host = remainder.split('/').next().unwrap_or_default();
    if host.is_empty() || host.contains('@') || host.chars().any(char::is_whitespace) {
        return Err(LaunchyError::InvalidInput("Invalid HTTPS host".to_string()));
    }
    if url.chars().any(char::is_whitespace) {
        return Err(LaunchyError::InvalidInput(
            "URL cannot contain whitespace".to_string(),
        ));
    }
    Ok(())
}

pub fn file_name_for(url: &str, title: &str) -> String {
    let base = sanitize_file_name(title);
    let path = url.split(['?', '#']).next().unwrap_or(url);
    let extension = Path::new(path)
        .extension()
        .and_then(|value| value.to_str())
        .filter(|value| {
            !value.is_empty()
                && value.len() <= 10
                && value
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric())
        });
    match extension {
        Some(extension) => format!("{base}.{extension}"),
        None => base,
    }
}
