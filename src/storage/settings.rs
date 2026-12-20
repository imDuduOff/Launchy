use std::fs;
use std::path::PathBuf;

use crate::config::LaunchySettings;
use crate::error::{LaunchyError, Result};
use crate::storage::json::{parse, JsonValue};
use crate::util::files::write_atomic;

#[derive(Debug, Clone)]
pub struct SettingsRepository {
    path: PathBuf,
}

impl SettingsRepository {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn load(&self) -> Result<LaunchySettings> {
        if !self.path.exists() {
            return Ok(LaunchySettings::default());
        }
        let contents = fs::read_to_string(&self.path)?;
        let value = parse(&contents)?;
        settings_from_json(&value)
    }

    pub fn save(&self, settings: &LaunchySettings) -> Result<()> {
        settings.validate()?;
        write_atomic(&self.path, &settings_to_json(settings).stringify())
    }
}

pub fn settings_to_json(settings: &LaunchySettings) -> JsonValue {
    JsonValue::object(vec![
        (
            "library_dir".to_string(),
            settings.library_dir.clone().into(),
        ),
        (
            "downloads_dir".to_string(),
            settings.downloads_dir.clone().into(),
        ),
        (
            "wallpaper_path".to_string(),
            settings
                .wallpaper_path
                .clone()
                .map(Into::into)
                .unwrap_or(JsonValue::Null),
        ),
        (
            "builtin_wallpaper".to_string(),
            settings.builtin_wallpaper.clone().into(),
        ),
        (
            "gamecheck_enabled".to_string(),
            settings.gamecheck_enabled.into(),
        ),
        (
            "window_width".to_string(),
            (settings.window_width as u64).into(),
        ),
        (
            "window_height".to_string(),
            (settings.window_height as u64).into(),
        ),
        (
            "onboarding_completed".to_string(),
            settings.onboarding_completed.into(),
        ),
    ])
}

pub fn settings_from_json(value: &JsonValue) -> Result<LaunchySettings> {
    let defaults = LaunchySettings::default();
    let settings = LaunchySettings {
        library_dir: string_or(value, "library_dir", defaults.library_dir),
        downloads_dir: string_or(value, "downloads_dir", defaults.downloads_dir),
        wallpaper_path: optional_string(value, "wallpaper_path"),
        builtin_wallpaper: string_or(value, "builtin_wallpaper", defaults.builtin_wallpaper),
        gamecheck_enabled: value
            .get("gamecheck_enabled")
            .and_then(JsonValue::as_bool)
            .unwrap_or(defaults.gamecheck_enabled),
        window_width: value
            .get("window_width")
            .and_then(JsonValue::as_u64)
            .map(|value| value as u32)
            .unwrap_or(defaults.window_width),
        window_height: value
            .get("window_height")
            .and_then(JsonValue::as_u64)
            .map(|value| value as u32)
            .unwrap_or(defaults.window_height),
        onboarding_completed: value
            .get("onboarding_completed")
            .and_then(JsonValue::as_bool)
            .unwrap_or(defaults.onboarding_completed),
    };
    settings.validate()?;
    Ok(settings)
}

fn string_or(value: &JsonValue, key: &str, fallback: String) -> String {
    value
        .get(key)
        .and_then(JsonValue::as_str)
        .map(str::to_string)
        .unwrap_or(fallback)
}

fn optional_string(value: &JsonValue, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(JsonValue::as_str)
        .map(str::to_string)
}

pub fn invalid_settings(message: &str) -> LaunchyError {
    LaunchyError::InvalidInput(message.to_string())
}
