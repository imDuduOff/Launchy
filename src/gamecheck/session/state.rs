use std::str::FromStr;

use crate::domain::Severity;
use crate::error::{LaunchyError, Result};
use crate::gamecheck::policy::CheckAction;
use crate::util::ids::timestamp;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStatus {
    Starting,
    Running,
    Stopping,
    Stopped,
    Failed,
}

impl CheckStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Starting => "starting",
            Self::Running => "running",
            Self::Stopping => "stopping",
            Self::Stopped => "stopped",
            Self::Failed => "failed",
        }
    }
}

impl FromStr for CheckStatus {
    type Err = LaunchyError;

    fn from_str(value: &str) -> Result<Self> {
        match value.to_ascii_lowercase().as_str() {
            "starting" => Ok(Self::Starting),
            "running" => Ok(Self::Running),
            "stopping" => Ok(Self::Stopping),
            "stopped" => Ok(Self::Stopped),
            "failed" => Ok(Self::Failed),
            _ => Err(LaunchyError::InvalidInput(format!(
                "Unknown check status: {value}"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckSession {
    pub game_id: String,
    pub pid: Option<u32>,
    pub status: CheckStatus,
    pub severity: Option<Severity>,
    pub message: String,
    pub started_at: u64,
    pub updated_at: u64,
    pub minor_errors: u32,
    pub moderate_errors: u32,
    pub critical_errors: u32,
    pub exit_code: Option<String>,
}

impl CheckSession {
    pub fn new(game_id: String, pid: Option<u32>) -> Self {
        let now = timestamp();
        Self {
            game_id,
            pid,
            status: CheckStatus::Starting,
            severity: None,
            message: String::new(),
            started_at: now,
            updated_at: now,
            minor_errors: 0,
            moderate_errors: 0,
            critical_errors: 0,
            exit_code: None,
        }
    }

    pub fn touch(&mut self) {
        self.updated_at = timestamp();
    }

    pub fn register(&mut self, severity: Severity, message: String, action: CheckAction) {
        match severity {
            Severity::Minor => self.minor_errors = self.minor_errors.saturating_add(1),
            Severity::Moderate => self.moderate_errors = self.moderate_errors.saturating_add(1),
            Severity::Critical => self.critical_errors = self.critical_errors.saturating_add(1),
        }
        self.severity = Some(severity);
        self.message = message;
        if action != CheckAction::Continue {
            self.status = CheckStatus::Stopping;
        }
        self.touch();
    }

    pub fn fail(&mut self, message: String) {
        self.status = CheckStatus::Failed;
        self.severity = Some(Severity::Critical);
        self.message = message;
        self.touch();
    }

    pub fn finish(&mut self, exit_code: Option<String>) {
        self.status = CheckStatus::Stopped;
        self.exit_code = exit_code;
        self.touch();
    }
}
