#[cfg(unix)]
#[test]
fn gamecheck_tracks_a_real_process() {
    let directory = std::env::temp_dir().join(launchy::util::ids::new_id("launchy-check-test"));
    std::fs::create_dir_all(&directory).unwrap();
    let options = launchy::gamecheck::GameCheckOptions {
        game_id: "echo-game".to_string(),
        launch: launchy::gamecheck::process::GameLaunch {
            executable: "/bin/echo".to_string(),
            args: vec!["Launchy".to_string()],
            current_dir: None,
        },
        sessions_dir: directory.clone(),
    };
    launchy::gamecheck::run(options).unwrap();
    let session = launchy::gamecheck::session::SessionStore::new(directory.clone())
        .load("echo-game")
        .unwrap()
        .unwrap();
    assert_eq!(
        session.status,
        launchy::gamecheck::session::CheckStatus::Stopped
    );
    std::fs::remove_dir_all(directory).unwrap();
}
