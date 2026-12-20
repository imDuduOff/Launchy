use std::fmt::{Display, Formatter};
use std::str::FromStr;

use crate::error::{LaunchyError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    Discovered,
    Installed,
    Running,
    Stopped,
    Updating,
    Error,
}

impl GameState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Discovered => "discovered",
            Self::Installed => "installed",
            Self::Running => "running",
            Self::Stopped => "stopped",
            Self::Updating => "updating",
            Self::Error => "error",
        }
    }

    pub fn is_active(self) -> bool {
        matches!(self, Self::Running | Self::Updating)
    }
}

impl Display for GameState {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for GameState {
    type Err = LaunchyError;

    fn from_str(value: &str) -> Result<Self> {
        match value.to_ascii_lowercase().as_str() {
            "discovered" => Ok(Self::Discovered),
            "installed" => Ok(Self::Installed),
            "running" => Ok(Self::Running),
            "stopped" => Ok(Self::Stopped),
            "updating" => Ok(Self::Updating),
            "error" => Ok(Self::Error),
            _ => Err(LaunchyError::InvalidInput(format!(
                "Unknown game state: {value}"
            ))),
        }
    }
}
