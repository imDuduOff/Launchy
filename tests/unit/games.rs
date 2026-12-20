use launchy::domain::{Game, GameState};
use launchy::storage::games::{game_from_json, game_to_json};

#[test]
fn game_state_transitions() {
    let mut game = Game::new(
        "game-1".to_string(),
        "Launchy".to_string(),
        "/tmp/game".to_string(),
    );
    assert_eq!(game.state, GameState::Discovered);
    game.mark_running();
    assert_eq!(game.state, GameState::Running);
    assert!(game.last_played_at.is_some());
    game.mark_stopped();
    assert_eq!(game.state, GameState::Stopped);
}

#[test]
fn game_json_round_trip() {
    let game = Game::new(
        "game-1".to_string(),
        "Launchy".to_string(),
        "/tmp/game".to_string(),
    );
    let decoded = game_from_json(&game_to_json(&game)).unwrap();
    assert_eq!(decoded, game);
}
