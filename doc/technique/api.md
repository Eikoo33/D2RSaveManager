# API REST

[← Index](../../llm.md)

Routes servies par `web/ApiController` sous `/api`, sur `127.0.0.1:8080`. Les erreurs de l'application sont renvoyées au format `{ code, message }` (toujours `code` puis `message`). Celles que Spring traite lui-même (paramètre requis absent, JSON mal formé, route inconnue, méthode non permise) gardent le format de Spring `{ timestamp, status, error, path }`. Un paramètre mal typé (`unique=abc`, `ethereal=maybe`) donne `{ code: "BAD_REQUEST", message }` avec le message de Java, non traduit. Valeurs de `code` : `BAD_REQUEST`, `NOT_FOUND`, `GAME_RUNNING`, `SAME_FOLDER`, `FILE_EXISTS`, `FOLDER_EXISTS`, `FOLDER_NOT_EMPTY`, `IO_ERROR`. Toutes ces réponses sont figées dans [`golden/api/`](../../golden/README.md). Le contrat complet (routes, paramètres, schémas, codes HTTP) est [openapi.yaml](openapi.yaml), validé contre ces golden par `OpenApiContractTest`. Types des réponses : voir [data-model.md](data-model.md). La fonction de chaque route pour l'utilisateur est résumée au § 8 de la [spécification fonctionnelle](../fonctionnel/specification-fonctionnelle.md#8-correspondance-avec-lapi).

| Méthode | Route | Rôle |
|---|---|---|
| GET | `/status` | `Status` |
| GET / PUT | `/settings` | `savesDir`, `language` et `itemLanguage` (`en` / `fr`), `scanIntervalMinutes` (0–1440), `liveScanSeconds` (0–3600, reprogrammé à chaud), `muleRegex` ; PUT : champs absents ou `null` inchangés |
| POST | `/rescan` | scan manuel |
| GET | `/scans?page=&size=` | page de l'historique des scans, du plus récent au plus ancien : `RunPage<ScanRun>` (`page` dès 0, `size` 20 par défaut, 1–100) ; champs de `scan_run` (dont `changed`, `writtenFiles`, `removedFiles`, `reparsedFiles`, `cachedFiles`, `fullRewrite`, `details`, `itemLanguage`, `build`) |
| GET | `/backup` | `BackupOverview` : réglages de la copie, état, dernière copie (`lastRun`) |
| GET | `/backup/runs?page=&size=` | page de l'historique des copies : `RunPage<BackupRun>` (`size` 20 par défaut, 1–100) |
| PUT | `/backup` | `{ enabled?, dir?, onStartup?, gameIntervalMinutes? (0–1440), dailyTime? ("HH:mm" ou "" = aucune), git?, gitMessage? (une ligne, 200 caractères au plus ; "" = message par défaut), gitSshKey? (chemin d'une clé privée SSH pour le push ; "" = le ssh de la machine) }` ; champs absents inchangés. Refusé (400) si `enabled` sans dossier, dossier relatif ou dans le dossier des sauvegardes, heure invalide, message de commit sur plusieurs lignes ou trop long. Reprogramme la copie quotidienne → `BackupOverview` |
| POST | `/backup/run` | copie immédiate (déclencheur `MANUAL`), même si la copie automatique est désactivée ; 400 sans dossier → `BackupOverview` |
| GET / POST | `/folders` | liste / création des dossiers d'archive (`{ name }`, réponse **201**) |
| PATCH / DELETE | `/folders/{name}` | renommage / suppression (dossier vide seulement) |
| GET | `/characters` | `CharacterInfo[]` |
| GET | `/character?folder=&name=` | `CharacterDetail` |
| POST | `/characters/move` | `{ characters: [{folder, name}], target, createTarget?, force? }`, refusé si D2R.exe tourne, sauf avec `force` ; réponse `{ moved: [{ name, from, to, files }] }` |
| GET | `/stashes`, `/stash?id=` | `StashInfo[]` (`gold` : or total des onglets du coffre ; `runes`, `gems`, `materials` : quantités, piles de l'onglet matériaux comprises ; `uniques`, `sets`, `runewords` : nombres d'objets ; voir `data-model.md`), `ItemRecord[]` |
| GET | `/set?key=` | `SetInfo` |
| GET | `/unique?id=` | `UniqueInfo` |
| GET | `/items?q=&category=&code=&quality=&scope=&owner=&ethereal=&minSockets=&sort=&page=&size=` | `ItemPage` ; `code` : codes de base séparés par des virgules (ex. `cm3,cs2`), à l'intérieur de `category` ; `page` dès 0 (négative : 0), `size` 100 par défaut, 1–1000 (0 ou moins : 100) |

Syntaxe de `q` (normalisée sans accents ni majuscules, sur nom, base, propriétés, objets enchâssés et propriétaire) :

| Exemple | Sens |
|---|---|
| `shako` | un mot commence par « shako » |
| `fire resist` | les deux termes (ET) |
| `ber\|jah` | l'un ou l'autre (OU), sans espaces autour de `\|` |
| `ring -magic` | exclut « magic » |
| `"faster run/walk"` | expression exacte |
