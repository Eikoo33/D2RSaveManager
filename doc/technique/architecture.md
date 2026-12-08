# Architecture

[← Index](../../llm.md)

Organisation du code, responsabilités de chaque paquet et cycle de scan.

## Arborescence utile

```
backend/src/main/java/d2r/savemanager/
  config/       AppSettings (dossier, language, itemLanguage, scanInterval, liveScanSeconds, muleRegex, Backup ; ~/.d2r-save-manager/settings.json), GameDataConfig
  backup/       BackupService (copie vers <dossier>/AAAAMMJJ), BackupScheduler (démarrage, jeu, quotidienne), GitSync (commit / push), BackupRun, BackupRunRepository
  gamedata/     TxtTable, StringTable, CodecTables, GameData (bases, affixes, uniques, sets, runewords, stats), Language
  parser/       BitReader, Huffman, D2sParser, D2iParser, ItemParser, ParsedItem
  describe/     ItemDescriber, DescribedItem, TextFormat
  library/      SaveLibrary, ParseCache, ScanScheduler, ArchiveService, SaveFiles, GameProcess, Models (DTO)
  persistence/  ScanStore, ScanRun, SaveFileEntity, CharacterEntity, StashEntity, StashTabEntity, ItemEntity, ItemStatEntity, ScanRunRepository
  web/          ApiController, ApiExceptionHandler
backend/src/test/java/d2r/savemanager/   tests JUnit par paquet (parser, gamedata, library, config, web), barrières quality/ (voir testing.md)
backend/src/test/resources/quality/      registres des barrières (coverage-ledger.txt, pit-survivors.txt)

frontend/src/
  api.ts            types TypeScript des DTO + client REST
  store.ts          état global : status, revision, toasts, navigate/openOwner, muleRegex()/isMule()
  i18n.ts           dictionnaires en/fr typés, t(), formatNumber, formatDate
  itemIcons.ts      images réelles par code d'objet : runes, gemmes, matériaux (assets/items), charmes, anneaux, amulettes et
                    joyaux selon leur variante d'image ou leur unique (assets/charms, assets/jewelry + index.json), image propre
                    des uniques et pièces de set (assets/uniques + index.json), objets de base (assets/bases + index.json)
  itemTypeIcons.ts  icône d'un type d'objet : image réelle (itemIcons.ts) ou pictogramme SVG de catégorie
  itemBadges.ts     icônes d'état (éthéré, sockets, compétence d'un charme géant avec l'icône de sa classe, résistances, dégâts min et max, dégâts améliorés, vitesse d'attaque, vitesse de sort, mana par victime, vol de vie et de mana, vie, mana, vitesse de course, dégâts de poison, récupération après un coup, or trouvé et chances d'objets magiques des charmes, joyaux, anneaux et amulettes) : liste de règles ; une règle peut donner plusieurs badges
  classIcons.ts     images, teintes, abréviations des classes ; classIndexFromName() reconnaît une classe à son nom (en / fr)
  freeSpace.ts      cases libres et nombre d'objets rangeables par taille (inventaire + coffre personnel)
  components/       CharactersView, FolderSidebar, CharacterDetail, CharacterLayout, EquipmentDoll, ItemGrid, FreeSpacePanel, SizeSelect,
                    StashDetail, ItemsView, ItemTooltip, SetPanel, UniquePanel, OwnerLink, ItemBadges,
                    ItemTypeIcon, ItemSize, MoveMenu, SettingsDialog, BackupView, ScansView, HistoryPager, DialogHost  *.test.ts         tests Vitest à côté du module testé (freeSpace.test.ts, store.test.ts…)
frontend/vitest.config.ts        Vitest (happy-dom, couverture V8 de tout src/)
frontend/scripts/coverage-gate.mjs  barrière de couverture, registre frontend/coverage-ledger.txt (voir testing.md)
```

```
installer/
  windows/build.sh            construit le setup Windows (jar, front, Java Windows par jlink, WinSW, ISCC)
  windows/D2RSaveManager.iss  script Inno Setup : pages de paramètres, service, settings.json (voir windows-service.md)
  linux/Containerfile         image Podman (front, jar, Java 27) ; contexte : la racine du dépôt (.containerignore)
  linux/install.sh            installeur Linux (questions ou options) : unité Quadlet (service systemd de l'utilisateur),
                              volumes /saves, /data, /db, /backups ; uninstall.sh, build.sh (voir linux-podman.md)
```

## Cycle de scan

1. `SaveLibrary` parcourt le dossier des sauvegardes et ses sous-dossiers directs (les dossiers d'archive), en ignorant les dossiers cachés.
2. Chaque `.d2s` est lu par `D2sParser` (objets du personnage, du mercenaire, du cadavre et du golem). Chaque `.d2i` est lu par `D2iParser`. Les objets sont décodés par `ItemParser`.
3. `ItemDescriber` produit un `DescribedItem` dans la **langue des objets**. Les libellés d'emplacement, d'onglet et de classe sont dans la **langue de l'interface**.
4. Le scan produit un `Snapshot` immuable : dossiers, personnages, coffres, objets par propriétaire, cases cachées par propriétaire, index normalisé (accents et majuscules retirés). L'API ne sert que cet instantané.
5. Déclencheurs (`EF-SCAN-04`, `EF-SCAN-05`, `RG-LANG-01`) : `STARTUP`, `SCHEDULED` (toutes les N minutes, 10 par défaut, 0 = désactivé), `MANUAL` (`POST /api/rescan`), `CHANGE` (déplacement, changement de dossier ou de langue), `LIVE` (jeu lancé : `ScanScheduler.liveCheck` appelle `SaveLibrary.refreshIfChanged` toutes les `liveScanSeconds` s, réglage reprogrammé à chaud par `ScanScheduler.rescheduleLive` ; `quickFingerprint` compare l'empreinte sans rien analyser, et un scan n'a lieu que si elle a changé).
6. Seuls les fichiers dont la date ou la taille a changé sont relus (`EF-SCAN-06`) ; les autres viennent du cache `library/ParseCache`. Ce cache est enregistré sur disque (`~/.d2r-save-manager/parse-cache.bin`, à côté de `settings.json`). Au démarrage, seules les sauvegardes modifiées depuis le dernier lancement sont donc relues. Un personnage archivé ou restauré garde sa date et sa taille ; il est retrouvé par son nom sans être relu. Le cache est ignoré si le code d'analyse (paquet `parser`) a changé, ou si `ParseCache.FORMAT` est incrémenté. L'empreinte du code est le CRC des classes listées dans `ParseCache.PARSER_CLASSES` : une classe renommée sans mettre à jour cette liste, ou illisible, fait échouer le démarrage (et `ParseCacheTest`) au lieu d'être ignorée. Pendant un scan, chaque `.d2s` / `.d2i` ne demande qu'un accès disque (date et taille), et les autres fichiers aucun : sous WSL, sur les vraies sauvegardes, le démarrage passe d'environ 2 s à 0,4 s. L'empreinte (chemin, date et taille des fichiers) sert de `revision`.
7. `ScanStore` ajoute une ligne à `scan_run`, puis recopie en base les `OwnerSource` du scan (`ScanResult.sources` : fiche, lecture brute et tous les objets d'un fichier). Seuls les fichiers dont la signature (date, taille…) diffère de `save_file` sont réécrits ; les fichiers disparus sont retirés. Tout est réécrit si le dossier, une langue ou la version de l'application a changé (voir [database.md](database.md)).
7b. Journal : chaque sauvegarde relue donne une ligne INFO (`Personnage <dossier/>Nom relu (modifié le … | nouveau) en N ms`, `SaveLibrary.logReload`), en DEBUG pendant un scan à cache vide ; chaque scan se termine par un bilan (fichiers relus, repris du cache).
8. Le front interroge `/api/status` toutes les 10 s, ou toutes les 2 s si `gameRunning`, et recharge les vues quand `revision` change (`EF-SCAN-07`, `ENF-03`).

## Copie des sauvegardes

1. `BackupScheduler` (fil `backup-1`) : au démarrage (`ApplicationReadyEvent`) une copie `STARTUP` si `backupOnStartup` ; toutes les 15 s, `gameCheck` interroge `GameProcess` (seulement si l'intervalle de jeu est > 0) et lance `GAME_START`, `GAME` ou `GAME_STOP` ; la copie quotidienne est une `CronTrigger` reprogrammée par `rescheduleDaily()` à chaque `PUT /api/backup`.
2. `BackupService.run(trigger)` (`synchronized`) parcourt le dossier des sauvegardes (`Files.walkFileTree`, dossiers cachés ignorés), compare taille et date de chaque fichier à sa copie dans `<backupDir>/AAAAMMJJ`, copie ce qui manque ou a changé (`.d2rtmp` puis renommage, `COPY_ATTRIBUTES` ; `.d2rtmp` supprimé après un échec) et enregistre un `BackupRun` (500 conservés).
3. Avec l'option `git`, `BackupService.run` appelle ensuite `GitSync.commitAndPush(dossier des sauvegardes, déclencheur)` et range le résultat dans le `BackupRun`. `GitSync` (construit avec `D2R_GIT` et `AppSettings`) lance `<git> -c safe.directory=* -c core.autocrlf=false -C <dossier> …` (`ProcessBuilder`, `GIT_SSH_COMMAND` si une clé SSH est réglée, sortie lue dans un fil virtuel, délai puis `destroyForcibly` du processus et de ses fils). Les tests remplacent git par un script (`D2R_GIT`) et passent par des points d'injection package-private : `environment(Map)` (environnement isolé de la configuration git de la machine), `now()` (horloge du cache), `timeoutSeconds` / `pushTimeoutSeconds` / `outputSeconds` (délais). `GitSync.detectCached` (30 s) donne le dépôt affiché dans l'onglet (`GET /api/backup`, interrogé toutes les 5 s).
4. Les réglages sont dans `AppSettings.Backup` (record immuable, remplacé en bloc par `updateBackup`).
