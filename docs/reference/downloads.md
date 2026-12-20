# Téléchargements

L’URL par défaut est construite avec `https://games.launchy.vynora.fr/game/:id`.

Seules les URL HTTPS sont acceptées. Les fichiers sont téléchargés vers un fichier temporaire `.part`, puis renommés après succès. Les téléchargements utilisent `curl` sans exécution de shell.
