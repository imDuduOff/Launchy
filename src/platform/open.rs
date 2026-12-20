use std::process::Command;

use crate::error::{LaunchyError, Result};

pub fn open_path(path: &str) -> Result<()> {
    if path.trim().is_empty() {
        return Err(LaunchyError::InvalidInput(
            "Path cannot be empty".to_string(),
        ));
    }
    let program = if cfg!(target_os = "windows") {
        "explorer.exe"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let status = Command::new(program)
        .arg(path)
        .status()
        .map_err(|error| LaunchyError::Process(format!("Unable to open {path}: {error}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(LaunchyError::Process(format!(
            "Unable to open {path}: {status}"
        )))
    }
}
