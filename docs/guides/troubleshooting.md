# Dépannage

## GameCheck introuvable

Construis les deux binaires avec `cargo build --bins` et conserve `launchy` et `gamecheck` dans le même dossier.

## Filepicker introuvable

Sous Linux, installe `zenity` ou `kdialog`. Sous macOS et Windows, vérifie que `osascript` ou PowerShell est disponible.

## curl introuvable

Installe curl ou définis `LAUNCHY_CURL` avec son chemin.

## Wallpaper non affiché

Utilise un fichier PNG ou JPEG lisible. Les wallpapers intégrés `aurora` et `grid` ne nécessitent aucun fichier externe.

## Erreurs de linker Windows

Sur Arch Linux, installe `mingw-w64-gcc` et la cible `x86_64-pc-windows-gnu`.
