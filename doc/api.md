# API REST

[← Index](../llm.md)

Routes servies par `web/ApiController` sous `/api`, sur `127.0.0.1:8080`. Les erreurs sont toujours renvoyées au format `{ code, message }`. Types des réponses : voir [data-model.md](data-model.md).

| Méthode | Route | Rôle |
|---|---|---|
| GET | `/status` | `Status` |
| GET / PUT | `/settings` | `savesDir`, `language` et `itemLanguage` (`en` / `fr`), `scanIntervalMinutes` (0–1440), `muleRegex` |
| POST | `/rescan` | scan manuel |
| GET | `/scans` | 50 derniers `scan_run` (dont `changed`, `writtenFiles`, `removedFiles`, `itemLanguage`, `build`) |
| GET / POST | `/folders` | liste / création des dossiers d'archive |
| PATCH / DELETE | `/folders/{name}` | renommage / suppression (dossier vide seulement) |
| GET | `/characters` | `CharacterInfo[]` |
| GET | `/character?folder=&name=` | `CharacterDetail` |
| POST | `/characters/move` | `{ characters: [{folder, name}], target, createTarget?, force? }`, refusé si D2R.exe tourne, sauf avec `force` |
| GET | `/stashes`, `/stash?id=` | `StashInfo[]`, `ItemRecord[]` |
| GET | `/set?key=` | `SetInfo` |
| GET | `/unique?id=` | `UniqueInfo` |
| GET | `/items?q=&category=&code=&quality=&scope=&owner=&ethereal=&minSockets=&sort=&page=&size=` | `ItemPage` ; `code` : codes de base séparés par des virgules (ex. `cm3,cs2`), à l'intérieur de `category` |

Syntaxe de `q` (normalisée sans accents ni majuscules, sur nom, base, propriétés, objets enchâssés et propriétaire) :

| Exemple | Sens |
|---|---|
| `shako` | un mot commence par « shako » |
| `fire resist` | les deux termes (ET) |
| `ber\|jah` | l'un ou l'autre (OU), sans espaces autour de `\|` |
| `ring -magic` | exclut « magic » |
| `"faster run/walk"` | expression exacte |
