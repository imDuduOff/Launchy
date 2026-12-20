use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use launchy::config::Paths;
use launchy::error::{LaunchyError, Result};
use launchy::gamecheck::process::GameLaunch;
use launchy::gamecheck::{run, GameCheckOptions};

fn main() -> ExitCode {
    match run_from_env() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

fn run_from_env() -> Result<()> {
    let mut game_id = None;
    let mut executable = None;
    let mut current_dir = None;
    let mut sessions_dir = None;
    let mut args = Vec::new();
    let mut iterator = env::args().skip(1);
    while let Some(argument) = iterator.next() {
        match argument.as_str() {
            "--game-id" => game_id = Some(next_value(&mut iterator, "--game-id")?),
            "--executable" => executable = Some(next_value(&mut iterator, "--executable")?),
            "--workdir" => current_dir = Some(next_value(&mut iterator, "--workdir")?),
            "--sessions" => {
                sessions_dir = Some(PathBuf::from(next_value(&mut iterator, "--sessions")?))
            }
            "--arg" => args.push(next_value(&mut iterator, "--arg")?),
            _ => {
                return Err(LaunchyError::InvalidInput(format!(
                    "Unknown argument: {argument}"
                )))
            }
        }
    }
    let game_id = game_id.ok_or_else(|| {
        LaunchyError::InvalidInput("Missing required argument: --game-id".to_string())
    })?;
    let executable = executable.ok_or_else(|| {
        LaunchyError::InvalidInput("Missing required argument: --executable".to_string())
    })?;
    let sessions_dir = sessions_dir.unwrap_or_else(|| Paths::discover().sessions_dir);
    run(GameCheckOptions {
        game_id,
        launch: GameLaunch {
            executable,
            args,
            current_dir,
        },
        sessions_dir,
    })
}

fn next_value(iterator: &mut impl Iterator<Item = String>, name: &str) -> Result<String> {
    iterator
        .next()
        .ok_or_else(|| LaunchyError::InvalidInput(format!("Missing value for {name}")))
}
