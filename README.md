# Launchy

Launchy est un lanceur de jeux écrit en Rust avec une interface moderne réalisée avec iced. Il permet d’ajouter des exécutables locaux, de télécharger des fichiers depuis `https://games.launchy.vynora.fr/game/:id` et de suivre chaque session avec GameCheck™.

## Fonctionnalités

- Bibliothèque de jeux avec recherche, détails et états.
- Onboarding avec sélecteurs natifs de dossiers et wallpaper PNG, JPEG ou SVG intégré.
- Interface pastel glassmorphism avec sidebar, artwork et panneau Release Notes.
- Téléchargements HTTPS asynchrones via `curl`, sans crate HTTP.
- GameCheck™ qui capture la sortie du jeu, classe les erreurs et arrête le processus selon leur gravité.
- Persistance JSON locale avec écritures atomiques.
- Icônes SVG locales organisées par catégorie.

## Dépendances

La seule crate Rust directe est `iced 0.12.1`. Aucune police ou icône externe n’est requise : l’interface utilise la police système `SansSerif` et les SVG du dépôt. `curl` est nécessaire pour les téléchargements et un dialogue natif (`zenity` ou `kdialog` sous Linux, `osascript` sous macOS, PowerShell sous Windows) pour les sélecteurs de fichiers.

## Installation sur Arch Linux

```bash
sudo pacman -S --needed git curl base-devel mingw-w64-gcc
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustup target add x86_64-unknown-linux-gnu x86_64-pc-windows-gnu
```

## Build Linux

```bash
cargo build --release --bins
./target/release/launchy
```

## Build Windows depuis Arch Linux

```bash
rustup target add x86_64-pc-windows-gnu
cargo build --release --bins --target x86_64-pc-windows-gnu
```

Les exécutables sont dans `target/x86_64-pc-windows-gnu/release/`. Pour un build MSVC natif sous Windows, utilise `scripts/windows/build-windows.ps1`.

## Build macOS

Sur macOS, avec Rust installé :

```bash
cargo build --release --bins
./target/release/launchy
```

Sur Apple Silicon, la cible native est `aarch64-apple-darwin` ; sur Intel, `x86_64-apple-darwin`. Un build macOS depuis Linux n’est pas supporté.

## Utilisation

```bash
cargo run --bin launchy
```

GameCheck peut aussi être lancé séparément :

```bash
./target/release/gamecheck \
  --game-id mon-jeu \
  --executable /chemin/vers/jeu \
  --sessions "$HOME/.local/share/launchy/sessions"
```

## Vérifications

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

Les guides complets sont dans `docs/guides/` et l’arborescence détaillée dans `docs/architecture/overview.md`.
