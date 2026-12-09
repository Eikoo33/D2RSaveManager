# Configuration

[← Index](../../llm.md)

Variables d'environnement, propriétés JVM et `settings.json`. L'ordre de priorité (`RG-REG-01`, `RG-REG-02` de la [spécification fonctionnelle](../fonctionnel/specification-fonctionnelle.md)) est décrit dans [business-rules.md](../fonctionnel/business-rules.md).

| Variable | Défaut |
|---|---|
| `D2R_SAVES_DIR` | détection automatique |
| `D2R_LANGUAGE` | `fr` (interface) |
| `D2R_ITEM_LANGUAGE` | `en` (objets) |
| `D2R_SCAN_INTERVAL` | `10` (minutes) |
| `D2R_LIVE_SCAN_SECONDS` | `2` (scan en continu pendant que le jeu tourne, 0 = désactivé) |
| `D2R_MULE_REGEX` | `^(Mule\|Toto)` |
| `D2R_BACKUP_ENABLED` | `false` (copie automatique des sauvegardes) |
| `D2R_BACKUP_DIR` | vide (dossier des copies) |
| `D2R_BACKUP_ON_STARTUP` | `true` |
| `D2R_BACKUP_GAME_INTERVAL` | `30` (minutes, pendant le jeu ; 0 = aucune copie liée au jeu) |
| `D2R_BACKUP_DAILY_TIME` | `22:00` (heure locale ; vide = aucune) |
| `D2R_BACKUP_GIT` | `false` (commit et push du dossier des sauvegardes après chaque copie, s'il est dans un dépôt git ; seulement si la copie automatique est activée) |
| `D2R_BACKUP_GIT_MESSAGE` | `Sauvegarde D2R du {date} à {time} ({trigger})` (modèle du message de commit ; vide = défaut) |
| `D2R_GIT` | vide = `git` du `PATH` (exécutable git du commit / push ; le service Windows y met le MinGit embarqué, `{app}\git\cmd\git.exe`) |
| `TZ` | fuseau de la machine (l'heure de la copie quotidienne est l'heure locale de la JVM) |
| `D2R_DB_URL` | `jdbc:h2:file:~/.d2r-save-manager/db/d2r` |
| `D2R_DB_USER` / `D2R_DB_PASSWORD` | `sa` / vide |
| `D2R_DB_DDL` | `update` |
| `D2R_H2_CONSOLE` | `false` (console sur `/h2-console/`, aussi relayée par le front) |
| `PORT` | 8080 |
| `SPRING_WEB_RESOURCES_STATIC_LOCATIONS` | aucun (le backend ne sert que l'API) ; le service Windows y met `file:{app}/web/` pour servir le front compilé |
| `SERVER_ADDRESS` | `127.0.0.1` |
| `FRONT_PORT` | 5173 |
| `REBUILD=1` | force la recompilation du backend |

Propriété JVM : `-Dd2r.settings-file=<chemin>`, pour utiliser un autre `settings.json`, par exemple en test.

Réglages modifiables dans l'interface, enregistrés dans `~/.d2r-save-manager/settings.json` :
- ⚙ Settings : `savesDir`, `language`, `itemLanguage`, `muleRegex` ;
- onglet **Scans** : `scanIntervalMinutes`, `liveScanSeconds` ;
- onglet **Sauvegardes** : `backupEnabled`, `backupDir`, `backupOnStartup`, `backupGameIntervalMinutes`, `backupDailyTime`, `backupGit`, `backupGitMessage`, `backupGitSshKey` (clé privée SSH du push, chemin saisi converti par `AppSettings.localPath` ; vide = le ssh de la machine ; pas de variable d'environnement).

Les variables d'environnement ne donnent que les valeurs par défaut : une clé présente dans `settings.json` l'emporte. Le fichier est écrit par Jackson, une clé par ligne, caractères non ASCII échappés (`\u00E9`) : le setup Windows le relit ligne à ligne pour garder les clés qu'il ne gère pas (voir [windows-service.md](../installation/windows-service.md)). Les fins de ligne sont celles du système (`\r\n` sous Windows). Le backend Rust (migration) écrit le même format, mais passe par un fichier temporaire (`settings.json.tmp`) renommé ensuite ; il ne garde pas non plus les clés inconnues, et refuse un motif des mules avec lookaround ou référence arrière (validation par la crate `regex`).

Service Windows : `settings.json` est dans `C:\ProgramData\D2RSaveManager`, écrit par le setup, et les variables sont dans `D2RSaveManagerService.xml` (voir [windows-service.md](../installation/windows-service.md)).

Dans le même dossier que `settings.json` (donc aussi avec `-Dd2r.settings-file`), `parse-cache.bin` garde les sauvegardes déjà analysées. On peut le supprimer sans risque : tout sera relu au lancement suivant. Le backend Rust (migration) n'a pas ce fichier : son cache reste en mémoire et se reconstruit à chaque démarrage (voir le [plan de migration](../migration/plan-migration.md), § 6). Avec une clé SSH (`backupGitSshKey`), `known_hosts` y garde l'empreinte des serveurs git, acceptée à la première connexion.
