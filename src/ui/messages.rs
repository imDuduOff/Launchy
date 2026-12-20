use crate::download::DownloadedFile;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Page {
    Onboarding,
    Library,
    AddGame,
    Downloads,
    Details(String),
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickTarget {
    Executable,
    Library,
    Downloads,
    Wallpaper,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusMessage {
    pub kind: StatusKind,
    pub message: String,
}

impl StatusMessage {
    pub fn new(kind: StatusKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Navigate(Page),
    Poll,
    DismissStatus,
    PickPath(PickTarget),
    PickerFinished(PickTarget, Result<Option<String>, String>),
    OnboardingBuiltinWallpaperChanged(String),
    OnboardingSubmit,
    GameQueryChanged(String),
    GameTitleChanged(String),
    AddGame,
    SelectGame(String),
    LaunchGame(String),
    RemoveGame(String),
    OpenGameFolder(String),
    DownloadGameIdChanged(String),
    DownloadTitleChanged(String),
    DownloadUrlChanged(String),
    DownloadSubmit,
    DownloadFinished(Result<DownloadedFile, String>),
    SettingsBuiltinWallpaperChanged(String),
    SettingsGamecheckToggled(bool),
    SaveSettings,
    LoadWallpaper,
    ClearWallpaper,
}
