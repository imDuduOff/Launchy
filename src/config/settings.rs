use crate::config::Paths;
use crate::error::{LaunchyError, Result};
use crate::util::strings::is_blank;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchySettings {
    pub library_dir: String,
    pub downloads_dir: String,
    pub wallpaper_path: Option<String>,
    pub builtin_wallpaper: String,
    pub gamecheck_enabled: bool,
    pub window_width: u32,
    pub window_height: u32,
    pub onboarding_completed: bool,
}

impl Default for LaunchySettings {
    fn default() -> Self {
        let paths = Paths::discover();
        Self {
            library_dir: paths.library_dir.to_string_lossy().to_string(),
            downloads_dir: paths.downloads_dir.to_string_lossy().to_string(),
            wallpaper_path: None,
            builtin_wallpaper: "pastel".to_string(),
            gamecheck_enabled: true,
            window_width: 1180,
            window_height: 740,
            onboarding_completed: false,
        }
    }
}

impl LaunchySettings {
    pub fn validate(&self) -> Result<()> {
        if is_blank(&self.library_dir) {
            return Err(LaunchyError::InvalidInput(
                "Library directory cannot be empty".to_string(),
            ));
        }
        if is_blank(&self.downloads_dir) {
            return Err(LaunchyError::InvalidInput(
                "Downloads directory cannot be empty".to_string(),
            ));
        }
        if self.window_width < 800 || self.window_height < 600 {
            return Err(LaunchyError::InvalidInput(
                "Window dimensions are too small".to_string(),
            ));
        }
        if let Some(path) = &self.wallpaper_path {
            if is_blank(path) {
                return Err(LaunchyError::InvalidInput(
                    "Wallpaper path cannot be empty".to_string(),
                ));
            }
        }
        Ok(())
    }
}
