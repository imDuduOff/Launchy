use std::fmt::{Display, Formatter};
use std::str::FromStr;

use crate::error::{LaunchyError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameKind {
    Executable,
    Archive,
    Web,
}

impl GameKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Executable => "executable",
            Self::Archive => "archive",
            Self::Web => "web",
        }
    }

    pub fn all() -> [Self; 3] {
        [Self::Executable, Self::Archive, Self::Web]
    }
}

impl Display for GameKind {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for GameKind {
    type Err = LaunchyError;

    fn from_str(value: &str) -> Result<Self> {
        match value.to_ascii_lowercase().as_str() {
            "executable" => Ok(Self::Executable),
            "archive" => Ok(Self::Archive),
            "web" => Ok(Self::Web),
            _ => Err(LaunchyError::InvalidInput(format!(
                "Unknown game kind: {value}"
            ))),
        }
    }
}
