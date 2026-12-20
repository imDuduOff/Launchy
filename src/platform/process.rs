use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

use crate::domain::Game;
use crate::error::{LaunchyError, Result};
use crate::gamecheck::process::terminate_pid;
use crate::gamecheck::session::state::CheckStatus;
use crate::gamecheck::session::SessionStore;
use crate::platform::paths::parent_dir;

#[derive(Debug)]
pub struct GameCheckHandle {
    child: Child,
    game_id: String,
    store: SessionStore,
}

impl GameCheckHandle {
    pub fn start(game: &Game, sessions_dir: PathBuf) -> Result<Self> {
        let executable = gamecheck_executable()?;
        let store = SessionStore::new(sessions_dir.clone());
        let mut command = Command::new(executable);
        command
            .arg("--game-id")
            .arg(&game.id)
            .arg("--executable")
            .arg(&game.executable_path)
            .arg("--sessions")
            .arg(sessions_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if let Some(directory) = game
            .install_dir
            .clone()
            .or_else(|| parent_dir(&game.executable_path))
        {
            command.arg("--workdir").arg(directory);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000);
        }
        let child = command.spawn().map_err(|error| {
            LaunchyError::Process(format!("Unable to start GameCheck: {error}"))
        })?;
        Ok(Self {
            child,
            game_id: game.id.clone(),
            store,
        })
    }

    pub fn session(&self) -> Result<Option<crate::gamecheck::session::CheckSession>> {
        self.store.load(&self.game_id)
    }

    pub fn stop(&mut self) -> Result<()> {
        if let Some(session) = self.store.load(&self.game_id)? {
            if matches!(
                session.status,
                CheckStatus::Starting | CheckStatus::Running | CheckStatus::Stopping
            ) {
                if let Some(pid) = session.pid {
                    let _ = terminate_pid(pid, true);
                }
            }
        }
        let _ = self.child.try_wait();
        Ok(())
    }
}

impl Drop for GameCheckHandle {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

pub fn launch_direct(game: &Game) -> Result<()> {
    let mut command = Command::new(&game.executable_path);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(directory) = game
        .install_dir
        .clone()
        .or_else(|| parent_dir(&game.executable_path))
    {
        command.current_dir(directory);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    command.spawn().map_err(|error| {
        LaunchyError::Process(format!("Unable to start {}: {error}", game.executable_path))
    })?;
    Ok(())
}

fn gamecheck_executable() -> Result<PathBuf> {
    let current = std::env::current_exe()?;
    let directory = current.parent().ok_or_else(|| {
        LaunchyError::Process("Unable to locate the Launchy binary directory".to_string())
    })?;
    let name = if cfg!(windows) {
        "gamecheck.exe"
    } else {
        "gamecheck"
    };
    let path = directory.join(name);
    if !path.is_file() {
        return Err(LaunchyError::Process(format!(
            "GameCheck binary not found at {}. Build both binaries with cargo build --bins",
            path.display()
        )));
    }
    Ok(path)
}
