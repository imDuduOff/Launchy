use launchy::config::{LaunchySettings, Paths};

#[test]
fn fallback_paths_are_isolated() {
    let paths = Paths::fallback();
    assert!(paths.settings_file().ends_with("settings.json"));
    assert!(paths.games_file().ends_with("games.json"));
    assert!(paths.sessions_dir.ends_with("sessions"));
}

#[test]
fn settings_reject_empty_library() {
    let mut settings = LaunchySettings::default();
    settings.library_dir.clear();
    assert!(settings.validate().is_err());
}
