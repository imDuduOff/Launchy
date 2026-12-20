# GameCheck™

GameCheck est un binaire Rust léger lancé à côté de Launchy. Il démarre le jeu, lit stdout et stderr dans des threads, classify les lignes et écrit l’état de session dans un fichier JSON.

## Gravités

- Mineure : warning, deprecated, fallback. La session continue.
- Modérée : error, failed, exception, crash. Launchy demande un arrêt progressif, puis une termination forcée si le processus ne répond pas.
- Critique : kernel panic, BSOD, stop code, corruption du système de fichiers. Launchy demande un arrêt immédiat.

Les motifs critiques visent les erreurs système et non une simple crash applicative. Les compteurs et le dernier message sont conservés dans la session.
