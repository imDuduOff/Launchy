use launchy::download::filename::{file_name_for, game_url, validate_url};

#[test]
fn builds_cdn_game_url() {
    assert_eq!(
        game_url("my game"),
        "https://games.launchy.vynora.fr/game/my-game"
    );
}

#[test]
fn accepts_https_and_rejects_http() {
    assert!(validate_url("https://games.launchy.vynora.fr/game/123").is_ok());
    assert!(validate_url("http://games.launchy.vynora.fr/game/123").is_err());
}

#[test]
fn derives_download_file_name() {
    assert_eq!(
        file_name_for("https://example.com/files/game.zip?id=1", "Mon Jeu"),
        "Mon-Jeu.zip"
    );
}
