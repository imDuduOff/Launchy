use std::process::{Child, Command, Stdio};

use crate::error::{LaunchyError, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameLaunch {
    pub executable: String,
    pub args: Vec<String>,
    pub current_dir: Option<String>,
}

pub fn spawn_game(launch: &GameLaunch) -> Result<Child> {
    if launch.executable.trim().is_empty() {
        return Err(LaunchyError::InvalidInput(
            "Game executable cannot be empty".to_string(),
        ));
    }
    let mut command = Command::new(&launch.executable);
    command
        .args(&launch.args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(directory) = &launch.current_dir {
        command.current_dir(directory);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    command.spawn().map_err(|error| {
        LaunchyError::Process(format!("Unable to start {}: {error}", launch.executable))
    })
}
