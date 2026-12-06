# Architecture

[← Index](../llm.md)

Organisation du code, responsabilités de chaque paquet et cycle de scan.

## Arborescence utile

```
backend/src/main/java/d2r/savemanager/
  config/       AppSettings (dossier, language, itemLanguage, scanInterval, muleRegex ; ~/.d2r-save-manager/settings.json), GameDataConfig
  gamedata/     TxtTable, StringTable, CodecTables, GameData (bases, affixes, uniques, sets, runewords, stats), Language
  parser/       BitReader, Huffman, D2sParser, D2iParser, ItemParser, ParsedItem
  describe/     ItemDescriber, DescribedItem, TextFormat
  library/      SaveLibrary, ScanScheduler, ArchiveService, SaveFiles, GameProcess, Models (DTO)
  persistence/  ScanStore, ScanRun, CharacterEntity, StashEntity, ItemEntity, ScanRunRepository
  web/          ApiController, ApiExceptionHandler
backend/src/test/java/d2r/savemanager/   UnitTests, DescribeDumpTest, RealSavesTest (vraies sauvegardes, lecture seule)

frontend/src/
  api.ts            types TypeScript des DTO + client REST
  store.ts          état global : status, revision, toasts, navigate/openOwner, muleRegex()/isMule()
  i18n.ts           dictionnaires en/fr typés, t(), formatNumber, formatDate
  itemIcons.ts      vraies icônes (runes, gemmes, matériaux) par code d'objet
  itemTypeIcons.ts  icône d'un type d'objet : image réelle ou pictogramme SVG de catégorie
  itemBadges.ts     icônes d'état (éthéré, sockets, compétence d'un charme géant) : liste de règles
  freeSpace.ts      cases libres et nombre d'objets rangeables par taille (inventaire + coffre personnel)
  components/       CharactersView, FolderSidebar, CharacterDetail, CharacterLayout, FreeSpacePanel,
                    StashDetail, ItemsView, ItemTooltip, SetPanel, UniquePanel, OwnerLink, ItemBadges,
                    ItemTypeIcon, ItemSize, MoveMenu, SettingsDialog, DialogHost
```

## Cycle de scan

1. `SaveLibrary` parcourt le dossier des sauvegardes et ses sous-dossiers directs (les dossiers d'archive), en ignorant les dossiers cachés.
2. Chaque `.d2s` est lu par `D2sParser` (objets du personnage, du mercenaire, du cadavre et du golem). Chaque `.d2i` est lu par `D2iParser`. Les objets sont décodés par `ItemParser`.
3. `ItemDescriber` produit un `DescribedItem` dans la **langue des objets**. Les libellés d'emplacement, d'onglet et de classe sont dans la **langue de l'interface**.
4. Le scan produit un `Snapshot` immuable : dossiers, personnages, coffres, objets par propriétaire, cases cachées par propriétaire, index normalisé (accents et majuscules retirés). L'API ne sert que cet instantané.
5. Déclencheurs : `STARTUP`, `SCHEDULED` (toutes les N minutes, 10 par défaut, 0 = désactivé), `MANUAL` (`POST /api/rescan`), `CHANGE` (déplacement, changement de dossier ou de langue).
6. Seuls les fichiers dont la date ou la taille a changé sont relus ; les autres viennent d'un cache par fichier. L'empreinte (chemin, date et taille des fichiers) sert de `revision`.
7. `ScanStore` ajoute une ligne à `scan_run`. Il remplace `save_character`, `shared_stash` et `item` seulement si l'empreinte (qui intègre les deux langues), le dossier ou la langue ont changé.
8. Le front interroge `/api/status` toutes les 10 s et recharge les vues quand `revision` change.
