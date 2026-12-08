# Modèle de données

[← Index](../../llm.md)

DTO JSON renvoyés par l'API : tous des `record` Java de `backend/src/main/java/d2r/savemanager/library/Models.java`, sauf `DescribedItem` (`describe/DescribedItem.java`). Les types TypeScript correspondants sont dans `frontend/src/api.ts`.

Tous les DTO sont des `record` de `library/Models.java`, sauf `DescribedItem`.

## DescribedItem (`describe/DescribedItem.java`)
```ts
{
  name, baseName, code, category, categoryLabel,   // category : rune | gem | jewl | char | ring | amul | helm | tors | shld | glov | boot | belt | weap | poti | misc (poti jamais renvoyé)
  quality, qualityLabel,                            // quality : inferior | normal | superior | magic | set | rare | unique | crafted | tempered | unknown (« runeword » est une clé de facette et de filtre, pas une qualité)
  tier,                                             // normal | exceptional | elite, null pour une base sans palier (charmes, anneaux…)
  runeword: boolean, ethereal: boolean, identified: boolean,
  itemLevel: number, levelReq?: number, defense?: number,
  durability?: number, maxDurability?: number, quantity?: number,
  sockets: number,
  properties: string[],        // lignes telles qu'affichées en jeu
  setBonuses: string[],
  socketed: DescribedItem[],   // objets enchâssés, triés dans l'ordre des sockets
  setKey?: string, setItemId?: number,   // objet de set
  uniqueId?: number,                     // objet unique (uniqueitems.txt)
  invWidth: number, invHeight: number,   // taille dans l'inventaire, en cases (toujours renseignée)
  graphic?: number                       // variante d'image lue dans la sauvegarde (0 à 7 ; charmes, anneaux, amulettes, joyaux)
}
```

## ItemRecord
```ts
{ id,                         // "<ownerId>#<n>", stable pour un même scan
  item: DescribedItem,
  ownerType: "character" | "stash", ownerId, ownerName, ownerClass?,
  folder, archived,           // folder "" = actif (vu par le jeu)
  location, locationLabel,
  x, y }
```
Valeurs de `location` :
- **personnage** : `equipped`, `inventory`, `belt`, `cube`, `stash` (coffre personnel), `cursor`, `mercenary`, `corpse`, `golem`, `other` (page de rangement inconnue, sauvegarde abîmée) ;
- **coffre partagé** : `stash-tab-<n>`, `stash-runes`, `stash-gems`, `stash-materials`.

Sens de `x` / `y` :
- `equipped` : `x` = numéro d'emplacement (voir le tableau ci-dessous), `y` = 0 ;
- grilles : colonne et ligne depuis 0 ; inventaire 10×4, coffre personnel 10×10, cube 3×4.

| Emplacement | Numéro (`x`) |
|---|---|
| Tête | 1 |
| Cou | 2 |
| Torse | 3 |
| Main droite (arme) | 4 |
| Main gauche (bouclier) | 5 |
| Anneau droit | 6 |
| Anneau gauche | 7 |
| Ceinture | 8 |
| Pieds | 9 |
| Gants | 10 |
| Main droite, second jeu d'armes | 11 |
| Main gauche, second jeu d'armes | 12 |

## Autres DTO
```ts
CharacterInfo   { id: "<folder>/<name>", name, folder, archived, classId, className, level, hardcore, dead, ladder,
                  expansion, gameVersion, gameVersionLabel, saveVersion, lastModified, gold, stashGold,
                  itemCount, files: string[], error?, hasMercenary }   // fichier illisible : classId -1, className "?", level 0, error renseigné
CharacterDetail { character: CharacterInfo, items: ItemRecord[], hiddenCells: OccupiedCells[] }
OccupiedCells   { location: "inventory"|"stash"|"cube", x, y, width, height }   // cases prises par les potions non listées
StashInfo       { id, name, folder, archived, file, lastModified, tabCount, itemCount, error?, normalTabs, materialsTab,
                  gold, runes, gems, materials, uniques, sets, runewords }
                  // gold : somme de l'or de tous les onglets du .d2i (matériaux compris)
                  // runes (r01–r33), gems (catégorie gem : gemmes et crânes), materials (autres piles de l'onglet
                  // Matériaux : clés, essences, éclats…) : une pile de l'onglet matériaux compte sa quantité, un objet
                  // d'un onglet normal compte 1, une pile vide ne compte pas (materials : onglet matériaux seul)
                  // uniques, sets, runewords : nombre d'objets uniques, de set et de mots runiques, tous onglets
                  // tous ces compteurs valent 0 si le fichier est illisible
FolderInfo      { name, label, active, characterCount }
ItemPage        { total, entryTotal, page, size, entries: ItemGroup[], categories: Facet[], qualities: Facet[], owners: Facet[],
                  codes: Facet[] }   // codes : types de base de la catégorie choisie ; key = codes joints par « , » (bases de même nom regroupées), vide sans catégorie
ItemGroup       { key, items: ItemRecord[] }        // key : unique:<id> | set:<setItemId> | runeword:<nom normalisé> | item:<id>
Facet           { key, label, count }
SetInfo         { key, name, members: SetMember[] }
SetMember       { id, name, baseName, code, category, categoryLabel, owners: SetOwner[] }
UniqueInfo      { id, name, baseName, owners: SetOwner[] }
SetOwner        { itemId, ownerType, ownerId, ownerName, ownerClass?, folder, archived, location, locationLabel }
Status          { savesDir, savesDirExists, language, itemLanguage, gameRunning, characterCount, archivedCount, itemCount,
                  scannedAt, revision, lastScanTrigger, scanIntervalMinutes, nextScanAt, muleRegex,
                  liveScan }   // liveScan : scan en continu actif (jeu lancé) ; lastScanTrigger : STARTUP | SCHEDULED | MANUAL | CHANGE | LIVE
Settings        { savesDir, language, itemLanguage, scanIntervalMinutes, muleRegex, liveScanSeconds }
ScanRun         { id, startedAt (ISO), durationMs, triggerType, savesDir, language, itemLanguage, build, fingerprint,
                  changed, writtenFiles, removedFiles, characterCount, stashCount, itemCount, errorCount,
                  reparsedFiles, cachedFiles,  // sauvegardes relues sur disque / reprises du cache d'analyse
                  fullRewrite,                 // toute la base réécrite (dossier, langue ou version changés)
                  details }                    // null si aucune ligne ; sinon une ligne par fichier : STATUT\tidentifiant[\tmessage] ; STATUT : NEW | MODIFIED |
                                               // REWRITTEN | REMOVED | ERROR (erreurs d'abord) ; tronqué à ~3 900 caractères (« … »)
BackupOverview  { enabled, dir, onStartup, gameIntervalMinutes, dailyTime,
                  git,                       // commit / push après chaque copie (seulement si enabled)
                  gitMessage,                // modèle du message de commit : {date}, {time}, {trigger}
                  gitSshKey,                 // clé privée SSH du push (chemin tel que saisi), "" = le ssh de la machine
                  running, gameRunning,
                  nextDailyAt, nextGameAt,   // ms, 0 = aucune
                  lastRun,                   // dernière copie (BackupRun) ou null
                  gitRepo }                  // GitRepo du dossier des sauvegardes (détection gardée 30 s)
GitRepo         { gitFound,                  // faux : commande git introuvable
                  repo,                      // racine du dépôt, null si le dossier n'est pas dans un dépôt
                  branch,                    // null : HEAD détachée ou dépôt vide
                  upstream,                  // branche distante suivie (origin/main), null = pas de push
                  error }
RunPage<T>      { items: T[], total, page, size }   // historiques paginés (/api/scans, /api/backup/runs), plus récent d'abord
BackupRun       { id, startedAt (ISO), durationMs, triggerType, sourceDir, targetDir, createdFolder, copiedFiles,
                  unchangedFiles, copiedBytes, failedFiles,
                  copiedNames,               // chemins relatifs copiés, un par ligne (tronqué à ~4 000 caractères, « … » final), null si aucun
                  error,                     // erreur bloquante, ou premier échec sur un fichier
                  gitStatus,                 // NOTHING | COMMITTED | PUSHED | ERROR ; null = option git désactivée
                  gitCommit,                 // hash court du commit créé par cette copie, ou null
                  gitMessage }               // erreur git (sortie de la commande), ou « pas de branche distante »
                  // triggerType : STARTUP | GAME_START | GAME | GAME_STOP | DAILY | MANUAL ; targetDir : <dir>/AAAAMMJJ
Erreur          { code, message }                    // message dans la langue de l'interface
```
