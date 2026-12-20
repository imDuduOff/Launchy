# Stockage

Launchy utilise un parseur JSON écrit dans `src/storage/json.rs` pour éviter une dépendance de sérialisation.

- `games.json` contient la bibliothèque.
- `settings.json` contient les dossiers, le wallpaper et les préférences.
- `sessions/*.json` contient les états GameCheck.

Les écritures passent par un fichier temporaire puis un renommage. Les repositories exposent des opérations typées pour les jeux, les réglages et les sessions.
