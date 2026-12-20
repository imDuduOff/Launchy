use std::fs;

use launchy::config::LaunchySettings;
use launchy::domain::Game;
use launchy::gamecheck::session::{CheckSession, CheckStatus};
use launchy::storage::{GameRepository, SessionRepository, SettingsRepository};
use launchy::util::ids::new_id;

fn temporary_directory() -> std::path::PathBuf {
    let directory = std::env::temp_dir().join(new_id("launchy-test"));
    fs::create_dir_all(&directory).unwrap();
    directory
}

#[test]
fn game_repository_round_trip() {
    let directory = temporary_directory();
    let repository = GameRepository::new(directory.join("games.json"));
    let game = Game::new(
        "game-1".to_string(),
        "Launchy".to_string(),
        "/tmp/game".to_string(),
    );
    repository.upsert(game.clone()).unwrap();
    assert_eq!(repository.load().unwrap(), vec![game.clone()]);
    repository.remove(&game.id).unwrap();
    assert!(repository.load().unwrap().is_empty());
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn settings_repository_round_trip() {
    let directory = temporary_directory();
    let repository = SettingsRepository::new(directory.join("settings.json"));
    let settings = LaunchySettings::default();
    repository.save(&settings).unwrap();
    assert_eq!(repository.load().unwrap(), settings);
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn session_repository_round_trip() {
    let directory = temporary_directory();
    let repository = SessionRepository::new(directory.clone());
    let mut session = CheckSession::new("game-1".to_string(), Some(123));
    session.status = CheckStatus::Running;
    repository.save(&session).unwrap();
    assert_eq!(repository.load("game-1").unwrap(), Some(session));
    assert_eq!(repository.load_all().unwrap().len(), 1);
    fs::remove_dir_all(directory).unwrap();
}
