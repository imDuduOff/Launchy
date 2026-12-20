use std::process::Command;

use crate::error::{LaunchyError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerKind {
    File,
    Directory,
}

pub fn pick_file(title: &str) -> Result<Option<String>> {
    pick(PickerKind::File, title)
}

pub fn pick_directory(title: &str) -> Result<Option<String>> {
    pick(PickerKind::Directory, title)
}

pub fn pick(kind: PickerKind, title: &str) -> Result<Option<String>> {
    if cfg!(target_os = "windows") {
        pick_windows(kind, title)
    } else if cfg!(target_os = "macos") {
        pick_macos(kind, title)
    } else {
        pick_linux(kind, title)
    }
}

fn pick_linux(kind: PickerKind, title: &str) -> Result<Option<String>> {
    let home = std::env::var("HOME").unwrap_or_default();
    let attempts = match kind {
        PickerKind::File => vec![
            (
                "zenity",
                vec![
                    "--file-selection".to_string(),
                    "--title".to_string(),
                    title.to_string(),
                ],
            ),
            (
                "kdialog",
                vec![
                    "--getopenfilename".to_string(),
                    home.clone(),
                    title.to_string(),
                ],
            ),
        ],
        PickerKind::Directory => vec![
            (
                "zenity",
                vec![
                    "--file-selection".to_string(),
                    "--directory".to_string(),
                    "--title".to_string(),
                    title.to_string(),
                ],
            ),
            (
                "kdialog",
                vec![
                    "--getexistingdirectory".to_string(),
                    home,
                    title.to_string(),
                ],
            ),
        ],
    };
    let mut unavailable = false;
    for (program, args) in attempts {
        match attempt(program, &args)? {
            Attempt::Selected(path) => return Ok(Some(path)),
            Attempt::Cancelled => return Ok(None),
            Attempt::Unavailable => unavailable = true,
        }
    }
    if unavailable {
        Err(LaunchyError::InvalidInput(
            "No native file picker found. Install zenity or kdialog".to_string(),
        ))
    } else {
        Ok(None)
    }
}

fn pick_macos(kind: PickerKind, _title: &str) -> Result<Option<String>> {
    let choice = match kind {
        PickerKind::File => "choose file",
        PickerKind::Directory => "choose folder",
    };
    let output = Command::new("osascript")
        .arg("-e")
        .arg(choice)
        .arg("-e")
        .arg("POSIX path of result")
        .output()
        .map_err(|error| {
            LaunchyError::InvalidInput(format!("Unable to start osascript: {error}"))
        })?;
    if output.status.code() == Some(1) {
        Ok(None)
    } else {
        parse_output(output)
    }
}

fn pick_windows(kind: PickerKind, title: &str) -> Result<Option<String>> {
    let title = title.replace('\'', "''");
    let script = match kind {
        PickerKind::File => format!(
            "Add-Type -AssemblyName System.Windows.Forms; $dialog = New-Object System.Windows.Forms.OpenFileDialog; $dialog.Title = '{title}'; if ($dialog.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ $dialog.FileName }}"
        ),
        PickerKind::Directory => format!(
            "Add-Type -AssemblyName System.Windows.Forms; $dialog = New-Object System.Windows.Forms.FolderBrowserDialog; $dialog.Description = '{title}'; if ($dialog.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ $dialog.SelectedPath }}"
        ),
    };
    let output = Command::new("powershell.exe")
        .arg("-NoProfile")
        .arg("-NonInteractive")
        .arg("-Command")
        .arg(script)
        .output()
        .map_err(|error| {
            LaunchyError::InvalidInput(format!("Unable to start PowerShell: {error}"))
        })?;
    parse_output(output)
}

fn attempt(program: &str, args: &[String]) -> Result<Attempt> {
    match Command::new(program).args(args).output() {
        Ok(output) if output.status.code() == Some(1) => Ok(Attempt::Cancelled),
        Ok(output) => match parse_output(output)? {
            Some(path) => Ok(Attempt::Selected(path)),
            None => Ok(Attempt::Cancelled),
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Attempt::Unavailable),
        Err(error) => Err(LaunchyError::InvalidInput(format!(
            "Unable to start {program}: {error}"
        ))),
    }
}

fn parse_output(output: std::process::Output) -> Result<Option<String>> {
    if output.status.success() {
        let path = String::from_utf8_lossy(&output.stdout)
            .lines()
            .next()
            .unwrap_or_default()
            .trim()
            .to_string();
        if path.is_empty() {
            Ok(None)
        } else {
            Ok(Some(path))
        }
    } else {
        Err(LaunchyError::InvalidInput(format!(
            "File picker failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )))
    }
}

enum Attempt {
    Selected(String),
    Cancelled,
    Unavailable,
}
