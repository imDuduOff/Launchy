use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

use crate::download::filename::validate_url;
use crate::error::{LaunchyError, Result};

#[derive(Debug, Clone, Default)]
pub struct HttpClient;

impl HttpClient {
    pub fn download(&self, url: &str, destination: &Path) -> Result<u64> {
        validate_url(url)?;
        let curl = env::var_os("LAUNCHY_CURL").unwrap_or_else(|| "curl".into());
        let output = Command::new(curl)
            .arg("--fail")
            .arg("--location")
            .arg("--silent")
            .arg("--show-error")
            .arg("--retry")
            .arg("2")
            .arg("--connect-timeout")
            .arg("15")
            .arg("--max-time")
            .arg("3600")
            .arg("--output")
            .arg(destination)
            .arg(url)
            .output()
            .map_err(|error| LaunchyError::Download(format!("Unable to start curl: {error}")))?;
        if !output.status.success() {
            let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let _ = fs::remove_file(destination);
            return Err(LaunchyError::Download(if message.is_empty() {
                format!("curl exited with {}", output.status)
            } else {
                message
            }));
        }
        Ok(fs::metadata(destination)?.len())
    }
}
