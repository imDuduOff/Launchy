# Installation

## Arch Linux

```bash
sudo pacman -S --needed git curl base-devel mingw-w64-gcc
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustup target add x86_64-unknown-linux-gnu x86_64-pc-windows-gnu
```

## Windows

Installe Rust avec rustup et la cible `x86_64-pc-windows-msvc`, puis exécute `scripts/windows/build-windows.ps1` dans PowerShell.

## macOS

Installe Rust avec rustup sur macOS. La cible est choisie automatiquement selon l’architecture de la machine.

## Sélecteurs de fichiers

Sous Linux, installe `zenity` ou `kdialog` :

```bash
sudo pacman -S zenity
```

Sous macOS, `osascript` est fourni par le système. Sous Windows, PowerShell est requis.

## Téléchargements

Installe `curl`. Sur Arch Linux :

```bash
sudo pacman -S curl
```

La variable `LAUNCHY_CURL` peut indiquer un autre exécutable curl.
