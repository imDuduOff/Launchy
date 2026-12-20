use std::process::Child;
use std::thread;
use std::time::{Duration, Instant};

use crate::error::{LaunchyError, Result};

pub fn terminate(child: &mut Child, force: bool) -> Result<()> {
    if child.try_wait()?.is_some() {
        return Ok(());
    }
    terminate_pid(child.id(), force)?;
    if !force && !wait_for_exit(child, Duration::from_secs(3))? {
        terminate_pid(child.id(), true)?;
    }
    Ok(())
}

pub fn terminate_pid(pid: u32, force: bool) -> Result<()> {
    #[cfg(windows)]
    {
        let mut command = std::process::Command::new("taskkill");
        command.arg("/PID").arg(pid.to_string()).arg("/T");
        if force {
            command.arg("/F");
        }
        let output = command
            .output()
            .map_err(|error| LaunchyError::Process(format!("Unable to run taskkill: {error}")))?;
        if !output.status.success() && force {
            return Err(LaunchyError::Process(
                String::from_utf8_lossy(&output.stderr).trim().to_string(),
            ));
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let signal = if force { "-KILL" } else { "-TERM" };
        let status = std::process::Command::new("kill")
            .arg(signal)
            .arg(pid.to_string())
            .status()
            .map_err(|error| LaunchyError::Process(format!("Unable to run kill: {error}")))?;
        if !status.success() {
            return Err(LaunchyError::Process(format!(
                "Unable to signal process {pid}"
            )));
        }
        Ok(())
    }
}

fn wait_for_exit(child: &mut Child, timeout: Duration) -> Result<bool> {
    let start = Instant::now();
    while start.elapsed() < timeout {
        if child.try_wait()?.is_some() {
            return Ok(true);
        }
        thread::sleep(Duration::from_millis(50));
    }
    Ok(child.try_wait()?.is_some())
}
