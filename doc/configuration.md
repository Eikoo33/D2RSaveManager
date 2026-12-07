# Configuration

[← Index](../llm.md)

Variables d'environnement, propriétés JVM et `settings.json`. L'ordre de priorité est décrit dans [business-rules.md](business-rules.md).

| Variable | Défaut |
|---|---|
| `D2R_SAVES_DIR` | détection automatique |
| `D2R_LANGUAGE` | `fr` (interface) |
| `D2R_ITEM_LANGUAGE` | `en` (objets) |
| `D2R_SCAN_INTERVAL` | `10` (minutes) |
| `D2R_LIVE_SCAN_SECONDS` | `2` (scan en continu pendant que le jeu tourne, 0 = désactivé) |
| `D2R_MULE_REGEX` | `^(Mule\|Toto)` |
| `D2R_DB_URL` | `jdbc:h2:file:~/.d2r-save-manager/db/d2r` |
| `D2R_DB_USER` / `D2R_DB_PASSWORD` | `sa` / vide |
| `D2R_DB_DDL` | `update` |
| `D2R_H2_CONSOLE` | `false` (console sur `/h2-console/`, aussi relayée par le front) |
| `PORT` | 8080 |
| `FRONT_PORT` | 5173 |
| `REBUILD=1` | force la recompilation du backend |

Propriété JVM : `-Dd2r.settings-file=<chemin>`, pour utiliser un autre `settings.json`, par exemple en test.

Réglages modifiables dans l'interface (⚙ Settings), enregistrés dans `~/.d2r-save-manager/settings.json` : `savesDir`, `language`, `itemLanguage`, `scanIntervalMinutes`, `muleRegex`.

Dans le même dossier que `settings.json` (donc aussi avec `-Dd2r.settings-file`), `parse-cache.bin` garde les sauvegardes déjà analysées. On peut le supprimer sans risque : tout sera relu au lancement suivant.
