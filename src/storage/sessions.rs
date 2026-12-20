use std::fs;
use std::path::PathBuf;
use std::str::FromStr;

use crate::domain::Severity;
use crate::error::{LaunchyError, Result};
use crate::gamecheck::session::state::{CheckSession, CheckStatus};
use crate::storage::json::{parse, JsonValue};
use crate::util::files::{sanitize_file_name, write_atomic};

#[derive(Debug, Clone)]
pub struct SessionRepository {
    directory: PathBuf,
}

impl SessionRepository {
    pub fn new(directory: PathBuf) -> Self {
        Self { directory }
    }

    pub fn path_for(&self, game_id: &str) -> PathBuf {
        self.directory
            .join(format!("{}.json", sanitize_file_name(game_id)))
    }

    pub fn save(&self, session: &CheckSession) -> Result<()> {
        fs::create_dir_all(&self.directory)?;
        write_atomic(
            &self.path_for(&session.game_id),
            &session_to_json(session).stringify(),
        )
    }

    pub fn load(&self, game_id: &str) -> Result<Option<CheckSession>> {
        let path = self.path_for(game_id);
        if !path.exists() {
            return Ok(None);
        }
        let contents = fs::read_to_string(path)?;
        session_from_json(&parse(&contents)?).map(Some)
    }

    pub fn load_all(&self) -> Result<Vec<CheckSession>> {
        if !self.directory.exists() {
            return Ok(Vec::new());
        }
        let mut sessions = Vec::new();
        for entry in fs::read_dir(&self.directory)? {
            let path = entry?.path();
            if path.extension().and_then(|value| value.to_str()) != Some("json") {
                continue;
            }
            let contents = fs::read_to_string(path)?;
            sessions.push(session_from_json(&parse(&contents)?)?);
        }
        sessions.sort_by_key(|session| std::cmp::Reverse(session.updated_at));
        Ok(sessions)
    }
}

pub fn session_to_json(session: &CheckSession) -> JsonValue {
    JsonValue::object(vec![
        ("game_id".to_string(), session.game_id.clone().into()),
        (
            "pid".to_string(),
            session
                .pid
                .map(|pid| (pid as u64).into())
                .unwrap_or(JsonValue::Null),
        ),
        ("status".to_string(), session.status.as_str().into()),
        (
            "severity".to_string(),
            session
                .severity
                .map(|severity| severity.as_str().into())
                .unwrap_or(JsonValue::Null),
        ),
        ("message".to_string(), session.message.clone().into()),
        ("started_at".to_string(), session.started_at.into()),
        ("updated_at".to_string(), session.updated_at.into()),
        (
            "minor_errors".to_string(),
            (session.minor_errors as u64).into(),
        ),
        (
            "moderate_errors".to_string(),
            (session.moderate_errors as u64).into(),
        ),
        (
            "critical_errors".to_string(),
            (session.critical_errors as u64).into(),
        ),
        (
            "exit_code".to_string(),
            session
                .exit_code
                .clone()
                .map(Into::into)
                .unwrap_or(JsonValue::Null),
        ),
    ])
}

pub fn session_from_json(value: &JsonValue) -> Result<CheckSession> {
    let game_id = required_string(value, "game_id")?.to_string();
    let status = CheckStatus::from_str(required_string(value, "status")?)?;
    let severity = value
        .get("severity")
        .and_then(JsonValue::as_str)
        .map(Severity::from_str)
        .transpose()?;
    Ok(CheckSession {
        game_id,
        pid: value
            .get("pid")
            .and_then(JsonValue::as_u64)
            .map(|pid| pid as u32),
        status,
        severity,
        message: value
            .get("message")
            .and_then(JsonValue::as_str)
            .unwrap_or_default()
            .to_string(),
        started_at: required_u64(value, "started_at")?,
        updated_at: required_u64(value, "updated_at")?,
        minor_errors: value
            .get("minor_errors")
            .and_then(JsonValue::as_u64)
            .unwrap_or_default() as u32,
        moderate_errors: value
            .get("moderate_errors")
            .and_then(JsonValue::as_u64)
            .unwrap_or_default() as u32,
        critical_errors: value
            .get("critical_errors")
            .and_then(JsonValue::as_u64)
            .unwrap_or_default() as u32,
        exit_code: value
            .get("exit_code")
            .and_then(JsonValue::as_str)
            .map(str::to_string),
    })
}

fn required_string<'a>(value: &'a JsonValue, key: &str) -> Result<&'a str> {
    value
        .get(key)
        .and_then(JsonValue::as_str)
        .ok_or_else(|| LaunchyError::Json(format!("Missing string field: {key}")))
}

fn required_u64(value: &JsonValue, key: &str) -> Result<u64> {
    value
        .get(key)
        .and_then(JsonValue::as_u64)
        .ok_or_else(|| LaunchyError::Json(format!("Missing integer field: {key}")))
}
