use std::env;
use std::fs;
use std::path::PathBuf;

use crate::error::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub library_dir: PathBuf,
    pub downloads_dir: PathBuf,
    pub sessions_dir: PathBuf,
}

impl Paths {
    pub fn discover() -> Self {
        let home = home_dir();
        let os = env::consts::OS;
        let (config_dir, data_dir, cache_dir) = if os == "windows" {
            let roaming = env::var_os("APPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join("AppData/Roaming"));
            let local = env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join("AppData/Local"));
            (
                roaming.join("Launchy"),
                local.join("Launchy"),
                local.join("Launchy/Cache"),
            )
        } else if os == "macos" {
            let support = home.join("Library/Application Support/Launchy");
            (
                support.clone(),
                support.clone(),
                home.join("Library/Caches/Launchy"),
            )
        } else {
            let config = env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".config"));
            let data = env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".local/share"));
            let cache = env::var_os("XDG_CACHE_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".cache"));
            (
                config.join("launchy"),
                data.join("launchy"),
                cache.join("launchy"),
            )
        };
        let library_dir = data_dir.join("games");
        let downloads_dir = data_dir.join("downloads");
        let sessions_dir = data_dir.join("sessions");
        Self {
            config_dir,
            data_dir,
            cache_dir,
            library_dir,
            downloads_dir,
            sessions_dir,
        }
    }

    pub fn fallback() -> Self {
        let root = PathBuf::from(".launchy");
        Self {
            config_dir: root.join("config"),
            data_dir: root.join("data"),
            cache_dir: root.join("cache"),
            library_dir: root.join("data/games"),
            downloads_dir: root.join("data/downloads"),
            sessions_dir: root.join("data/sessions"),
        }
    }

    pub fn settings_file(&self) -> PathBuf {
        self.config_dir.join("settings.json")
    }

    pub fn games_file(&self) -> PathBuf {
        self.data_dir.join("games.json")
    }

    pub fn ensure(&self) -> Result<()> {
        fs::create_dir_all(&self.config_dir)?;
        fs::create_dir_all(&self.data_dir)?;
        fs::create_dir_all(&self.cache_dir)?;
        fs::create_dir_all(&self.library_dir)?;
        fs::create_dir_all(&self.downloads_dir)?;
        fs::create_dir_all(&self.sessions_dir)?;
        Ok(())
    }
}

fn home_dir() -> PathBuf {
    env::var_os("HOME")
        .or_else(|| env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}
