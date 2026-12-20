# Architecture Launchy

Launchy est organisé en modules métier, stockage, téléchargement, GameCheck, plateforme et interface.

```text
.
├── .gitignore
├── Cargo.lock
├── Cargo.toml
├── README.md
├── rust-toolchain.toml
├── .cargo/
│   └── config.toml
├── assets/
│   ├── artwork/
│   │   ├── castle.svg
│   │   ├── torii.svg
│   │   └── vynora.svg
│   ├── icons/
│   │   ├── actions/
│   │   │   ├── back.svg
│   │   │   ├── close.svg
│   │   │   ├── folder.svg
│   │   │   ├── monitor.svg
│   │   │   └── search.svg
│   │   ├── application/
│   │   │   ├── logo.svg
│   │   │   ├── onboarding.svg
│   │   │   └── wallpaper.svg
│   │   ├── genres/
│   │   │   ├── action.svg
│   │   │   ├── adventure.svg
│   │   │   ├── indie.svg
│   │   │   ├── rpg.svg
│   │   │   └── strategy.svg
│   │   ├── library/
│   │   │   ├── add.svg
│   │   │   ├── download.svg
│   │   │   ├── launch.svg
│   │   │   ├── library.svg
│   │   │   └── remove.svg
│   │   ├── navigation/
│   │   │   ├── games.svg
│   │   │   ├── home.svg
│   │   │   ├── profile.svg
│   │   │   └── settings.svg
│   │   └── status/
│   │       ├── check.svg
│   │       ├── error.svg
│   │       ├── running.svg
│   │       ├── success.svg
│   │       └── warning.svg
│   └── wallpapers/
│       ├── aurora.svg
│       ├── grid.svg
│       └── pastel.svg
├── docs/
│   ├── architecture/
│   │   ├── gamecheck.md
│   │   ├── overview.md
│   │   └── storage.md
│   ├── guides/
│   │   ├── build.md
│   │   ├── install.md
│   │   ├── troubleshooting.md
│   │   └── usage.md
│   └── reference/
│       ├── configuration.md
│       ├── downloads.md
│       └── errors.md
├── packaging/
│   ├── linux/
│   │   ├── launchy.appdata.xml
│   │   └── launchy.desktop
│   ├── macos/
│   │   └── Info.plist
│   └── windows/
│       └── launchy.iss
├── scripts/
│   ├── linux/
│   │   ├── build-linux.sh
│   │   ├── check.sh
│   │   └── install-rust.sh
│   ├── macos/
│   │   └── build-macos.sh
│   └── windows/
│       └── build-windows.ps1
├── src/
│   ├── lib.rs
│   ├── main.rs
│   ├── bin/
│   │   └── gamecheck/
│   │       └── main.rs
│   ├── config/
│   │   ├── mod.rs
│   │   ├── paths.rs
│   │   └── settings.rs
│   ├── domain/
│   │   ├── game.rs
│   │   ├── game_kind.rs
│   │   ├── game_state.rs
│   │   ├── mod.rs
│   │   └── severity.rs
│   ├── download/
│   │   ├── filename.rs
│   │   ├── http.rs
│   │   ├── manager.rs
│   │   └── mod.rs
│   ├── error/
│   │   ├── launchy_error.rs
│   │   ├── mod.rs
│   │   └── result.rs
│   ├── gamecheck/
│   │   ├── classifier.rs
│   │   ├── mod.rs
│   │   ├── policy.rs
│   │   ├── output/
│   │   │   ├── mod.rs
│   │   │   └── reader.rs
│   │   ├── process/
│   │   │   ├── mod.rs
│   │   │   ├── spawn.rs
│   │   │   └── terminate.rs
│   │   └── session/
│   │       ├── mod.rs
│   │       ├── state.rs
│   │       └── store.rs
│   ├── library/
│   │   ├── collection.rs
│   │   ├── filter.rs
│   │   ├── mod.rs
│   │   └── service.rs
│   ├── platform/
│   │   ├── mod.rs
│   │   ├── open.rs
│   │   ├── paths.rs
│   │   ├── picker.rs
│   │   └── process.rs
│   ├── storage/
│   │   ├── games.rs
│   │   ├── json.rs
│   │   ├── mod.rs
│   │   ├── sessions.rs
│   │   └── settings.rs
│   ├── ui/
│   │   ├── app.rs
│   │   ├── messages.rs
│   │   ├── mod.rs
│   │   ├── state.rs
│   │   ├── view.rs
│   │   ├── components/
│   │   │   ├── header.rs
│   │   │   ├── mod.rs
│   │   │   ├── navigation.rs
│   │   │   ├── status_badge.rs
│   │   │   ├── common/
│   │   │   │   ├── button.rs
│   │   │   │   ├── empty_state.rs
│   │   │   │   ├── field.rs
│   │   │   │   ├── icon.rs
│   │   │   │   └── mod.rs
│   │   │   └── games/
│   │   │       ├── download_form.rs
│   │   │       ├── game_card.rs
│   │   │       ├── game_form.rs
│   │   │       └── mod.rs
│   │   ├── pages/
│   │   │   ├── add_game.rs
│   │   │   ├── library.rs
│   │   │   ├── mod.rs
│   │   │   ├── onboarding.rs
│   │   │   ├── settings.rs
│   │   │   └── details/
│   │   │       ├── download_game.rs
│   │   │       ├── game_details.rs
│   │   │       └── mod.rs
│   │   └── theme/
│   │       ├── mod.rs
│   │       ├── palette.rs
│   │       └── styles.rs
│   └── util/
│       ├── files.rs
│       ├── ids.rs
│       ├── mod.rs
│       └── strings.rs
└── tests/
    ├── integration.rs
    ├── unit.rs
    ├── integration/
    │   ├── downloads.rs
    │   ├── filtering.rs
    │   ├── gamecheck.rs
    │   ├── paths.rs
    │   └── storage.rs
    └── unit/
        ├── classifier.rs
        ├── games.rs
        ├── json.rs
        └── policy.rs
```

Les dossiers d’icônes sont séparés en `actions`, `application`, `genres`, `library`, `navigation` et `status`. Les artworks sont dans `assets/artwork` et les wallpapers dans `assets/wallpapers`.
