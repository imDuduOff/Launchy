use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum LaunchyError {
    Io(std::io::Error),
    Json(String),
    InvalidInput(String),
    NotFound(String),
    Process(String),
    Download(String),
}

impl Display for LaunchyError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "I/O error: {error}"),
            Self::Json(error) => write!(formatter, "JSON error: {error}"),
            Self::InvalidInput(message) => write!(formatter, "Invalid input: {message}"),
            Self::NotFound(message) => write!(formatter, "Not found: {message}"),
            Self::Process(message) => write!(formatter, "Process error: {message}"),
            Self::Download(message) => write!(formatter, "Download error: {message}"),
        }
    }
}

impl std::error::Error for LaunchyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<std::io::Error> for LaunchyError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}
