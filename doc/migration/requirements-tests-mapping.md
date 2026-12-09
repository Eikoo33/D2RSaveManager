# Requirements → tests mapping

[← Index](../../llm.md)

> Drawn up on 2026-12-08, on the `migration-langage` branch (step 0 of the [migration plan](migration-plan.md)), from the [functional specification](../functional/functional-specification.md) of version 0.17 and the tests present that day.

## Purpose and how to read it

Each `EF-` / `RG-` / `ENF-` requirement of the specification must be verified by at least one Java or front test. The Java test will be ported to Rust at the step indicated in the plan. The front tests stay as they are until step 9, since the front does not change. This table therefore says, for each requirement, which test verifies it today, and which Rust test will have to verify it tomorrow.

Columns:
- **Tests backend**: `Class#method`, or `Class` alone if the whole class verifies the requirement. The classes are in `backend/src/test/java/d2r/savemanager/<package>/`.
- **Tests front**: `file › describe › it`. The files are in `frontend/src/`.
- **Golden**: files of [golden/](../../golden/README.md) that pin the requirement (`api/*/…`: the same file in `en` and in `fr`).
- **Step**: step of the plan where the matching Rust test is written:
  - 2 reading;
  - 3 description;
  - 4 library and search;
  - 5 writes and system;
  - 6 HTTP API;
  - 7 running in parallel;
  - 8 switch-over and Windows delivery;
  - 9 Tauri.

  "front" means that the requirement is carried by the front alone: its Vitest tests are kept and nothing needs porting.
- The tests cited are the 1 to 4 most telling of each column, not a complete list.

Status of a requirement: **covered** (a test verifies everything it says), **partial** (part of it is verified by no test, see [Requirements without tests](#requirements-without-tests)), **not covered**, or **dropped** (not carried over to Rust, on the user's decision).

**Update**: a requirement added, modified or removed in the specification changes its row here, in the same task, as well as the [summary](#summary). A cited test that is renamed or deleted also changes its row.

## 4.1 Reading the saves (scan)

| Requirement | Summary | Tests backend | Tests front | Golden | Step |
|---|---|---|---|---|---|
| EF-SCAN-01 | root and direct non-hidden subfolders | `SaveLibraryTest#nombreDePersonnagesParDossier`, `SaveLibraryTest#relectureSiChangeRienSansChangement`, `SaveFilesTest#archiveFolders` | — | `api/*/characters.json`, `api/*/characters-folder-Archive.json` | 4 |
| EF-SCAN-02 | `.d2s` v97 to v105, `.d2i` and materials tab | `D2sParserTest#readsOlderFormats`, `D2sParserTest#readsTheCharacterOfAVersion104File`, `ItemParserTest#readsItemsOfOlderFormats`, `D2iParserTest#readsEveryTabOfTheReferenceStash` | — | `parse/*.json` | 2 |
| EF-SCAN-03 | unreadable save reported, scan continues | `SaveLibraryTest#personnageIllisibleDansUneArchive`, `SaveLibraryTest#ongletIllisibleSignaleSonErreur`, `D2sParserTest#keepsTheItemsReadBeforeAnItemError`, `D2iParserTest#keepsTheErrorOfAnUnreadableTabAndGoesOn` | `components/CharacterDetail.test.ts › fiche du personnage › en-tête › signale une lecture partielle` | — | 2, 4 |
| EF-SCAN-04 | scan at startup, periodic, on demand | `ScanSchedulerTest#demarrage_scanSurUnFilDeLOrdonnanceurEtProchainScanProgramme`, `ScanSchedulerTest#periodique_scanALEcheanceEtProchaineDateRecalculee`, `ScanSchedulerTest#periodique_desactiveAZero`, `ApiControllerTest#rescanReadsTheNewSaves` | `App.test.ts › relecture des sauvegardes › relit les sauvegardes, recharge les vues et le confirme`, `components/ScansView.test.ts › réglages et scan immédiat › relit les sauvegardes, revient à la première page de l'historique et l'annonce` | `api/*/error-settings-interval-out-of-range.json`, `api/*/rescan.json` | 5 |
| EF-SCAN-05 | live scan during play | `ScanSchedulerTest#continu_lancementPuisScansPuisFermeture`, `ScanSchedulerTest#continu_desactiveAZero`, `SaveLibraryTest#relectureSiChangeApresModificationAjoutOuSuppression`, `GameProcessTest#jeuLanceSiTasklistListeD2R` | `App.test.ts › suivi du statut › toutes les 2 s pendant que le jeu tourne` | `api/*/error-settings-live-out-of-range.json` | 4, 5 |
| EF-SCAN-06 | per-file cache, survives a restart | `ParseCacheTest#reusesAnEntryOnlyIfDateAndSizeAreUnchanged`, `ParseCacheTest#savesAndReloadsWithoutErrors`, `ParseCacheTest#findsAMovedFileByNameDateAndSize` | — | — | 4 |
| EF-SCAN-07 | reload by revision number | `SaveLibraryTest#scanneAtEtEmpreinteDuDernierScan` | `App.test.ts › suivi du statut › recharge les vues quand les sauvegardes ont changé, pas à la première lecture`, `store.test.ts › statut › après une modification, incrémente la révision et recharge le statut` | `api/*/status.json` | 4 |
| EF-SCAN-08 | scan history and per-file detail | `ScanStoreTest#firstScanIsHistorizedAsAFullRewrite`, `ScanStoreTest#onlyNewModifiedAndRemovedFilesAreWritten`, `ScanStoreTest#unreadableCharacterIsWrittenWithItsError`, `ApiControllerTest#scanHistoryIsPaged` | `components/ScansView.test.ts › onglet Scans › détaille les fichiers d'un scan : statut, personnage sans « / » de racine, erreur, détail tronqué` | `api/*/scans.json` | 5, 6 |

## 4.2 Characters

| Requirement | Summary | Tests backend | Tests front | Golden | Step |
|---|---|---|---|---|---|
| EF-PERS-01 | cards: portrait, name, level, badges | `D2sParserTest#readsEachCharacterFlag`, `SaveLibraryTest#classeEtVersionDuJeu` | `components/CharactersView.test.ts › onglet Characters › cartes › portent le portrait, le nom en couleur de la classe, la classe, le niveau, les badges et la date` | `api/*/characters.json` | 2, 4 |
| EF-PERS-02 | filters by class and name, sorting | — | `components/CharactersView.test.ts › onglet Characters › filtres et tri › trie par nom, par niveau (puis nom) ou par date`, `… › filtre par nom sans tenir compte des accents ni de la casse`, `… › filtre par classe : toutes les classes des sauvegardes, comptées dans le dossier affiché` | — | front |
| EF-PERS-03 | folder menu, remembered collapse | `SaveLibraryTest#dossiersDArchiveTriesSansTenirCompteDeLaCasse`, `SaveLibraryTest#nombreDePersonnagesParDossier` | `components/FolderSidebar.test.ts › barre latérale des dossiers › liste les dossiers, les vues des personnages actifs et le coffre partagé, avec leurs compteurs`, `… › replie et déplie les sous-entrées d'un clic sur les personnages actifs, et s'en souvient` | `api/*/folders.json` | 4 |
| EF-PERS-04 | multiple selection | — | `components/CharactersView.test.ts › onglet Characters › sélection › Maj-clic coche la plage depuis la dernière case cliquée, dans les deux sens`, `components/CharactersView.test.ts › sélection des personnages › « Select all » coche toutes les cartes affichées, sans rien cocher avant`, `… › « Unselect all » vide la sélection` | — | front |
| EF-PERS-05 | sheet: gold, layout, items by location, files | `SaveLibraryTest#emplacementsDesObjetsDuPersonnage`, `SaveLibraryTest#fichiersDuPersonnageSansExtensionNiFiltre`, `D2sParserTest#readsGoldFromTheStatistics`, `ApiControllerTest#characterDetailListsItsItems` | `components/CharacterDetail.test.ts › fiche du personnage › chargement des objets › lit les objets du personnage, rangés par groupe dans l’ordre du jeu`, `components/CharacterLayout.test.ts › disposition des objets du personnage › affiche les jeux d'armes I et II quand une arme secondaire existe, et bascule au clic`, `components/CharacterDetail.test.ts › pastilles d'or de la fiche personnage › montre à part l'or sur le personnage et celui du coffre personnel`, `… › groupes repliés › replie aussi l'équipement d'une mule, et retient ses groupes à part` | `api/*/character-*.json` | 4 |
| EF-PERS-06 | ↑ / ↓ in the sheet | — | `components/CharacterDetail.test.ts › navigation au clavier dans la liste des objets › ↓ sélectionne le premier objet, puis le suivant en sautant le groupe replié`, `… › empêche le défilement natif et ramène la ligne sélectionnée à l'écran` | — | front |
| EF-PERS-07 | open sheet: list on one column | — | `components/CharactersView.test.ts › onglet Characters › cartes › un clic ouvre la fiche du personnage, que son bouton ✕ referme ; la case à cocher ne l'ouvre pas` | — | front |

## 4.3 Mules and free room

| Requirement | Summary | Tests backend | Tests front | Golden | Step |
|---|---|---|---|---|---|
| EF-MULE-01 | mule = name matching `muleRegex` | `AppSettingsTest#updateValidatesBeforeChangingAnything`, `AppSettingsTest#invalidValuesInTheFileAreIgnored` | `store.test.ts › mules › reconnaît les noms du motif, sans tenir compte de la casse`, `store.test.ts › mules › n'a aucune mule si le motif est vide, absent ou invalide`, `components/CharactersView.test.ts › onglet Characters › personnages joués et mules › le dossier actif sépare les personnages joués des mules ; badge Mule` | `api/*/settings.json` | 5, front |
| EF-MULE-02 | mule's sheet: free room out of 140 cells, by size | `SaveLibraryTest#aPotionInTheInventoryIsHiddenButItsCellIsReturned` | `components/FreeSpacePanel.test.ts › place libre d'une mule › compte les cases libres de l'inventaire et du coffre personnel`, `… › montre pour chaque taille sa forme case par case et le nombre d'objets qui tiennent encore`, `components/CharacterLayout.test.ts › disposition des objets du personnage › masque les poupées d'une mule, même avec un mercenaire` | `api/*/character-TotoI.json` | 4, front |
| EF-MULE-03 | hovering a size: spots drawn | — | `components/FreeSpacePanel.test.ts › place libre d'une mule › envoie les emplacements d'une taille au survol ou au focus, et les retire en la quittant`, `components/CharacterDetail.test.ts › fiche du personnage › place libre d’une mule › surligne dans le layout les emplacements survolés`, `components/ItemGrid.test.ts › grille d'objets › montre en vert les emplacements libres demandés` | — | front |
| EF-MULE-04 | "Room for": mules where the size fits | — | `components/CharactersView.test.ts › onglet Characters › place libre sur les mules › montre les mules où la taille tient encore, les plus libres d'abord, avec leur nombre de places`, `components/SizeSelect.test.ts › choix de la taille cherchée sur les mules › choisit une taille au clic, la montre, ferme la liste et rend le focus au bouton` | — | front |
| RG-MULE-01 | real size and position, potions counted | `SaveLibraryTest#potionsDuCubeEtDuCoffrePersonnelMasqueesAvecLeursCases` | `freeSpace.test.ts › freeSpace › tient compte de la taille réelle des objets, 1×1 par défaut, et des cases cachées (potions)`, `freeSpace.test.ts › freeSpace › pose les objets en glouton depuis le coin en haut à gauche, sans chevauchement` | `api/*/character-*.json` (`hiddenCells`) | 4, front |

## 4.4 Shared stashes

| Requirement | Summary | Tests backend | Tests front | Golden | Step |
|---|---|---|---|---|---|
| EF-COF-01 | stash view, archives included, pills | `SaveLibraryTest#coffresDUnDossierDArchive`, `SaveLibraryTest#stashRunesCountTheStacksOfTheMaterialsTab`, `SaveLibraryTest#stashUniquesCountTheUniqueItemsOfAllTabs`, `SaveLibraryTest#stashGoldIsTheSumOfItsTabs` | `components/CharactersView.test.ts › cartes des coffres partagés › affiche quantités et or en pastilles, uniques, sets et mots runiques en couleur de qualité`, `… › n'affiche aucune pastille pour une quantité nulle`, `components/CharactersView.test.ts › onglet Characters › coffres partagés › liste les coffres actifs d'abord, puis par dossier et par nom, avec leurs badges` | `api/*/stashes.json` | 4 |
| EF-COF-02 | content by tab, layout, total gold | `D2iParserTest#readsEveryTabOfTheReferenceStash`, `SaveLibraryTest#stashGoldCountsTheMaterialsTab`, `ApiControllerTest#stashItemsAreThoseOfTheStash` | `components/StashDetail.test.ts › fiche du coffre partagé › onglets › liste tous les onglets dans l’ordre du jeu, vides compris, avec leur nombre d’objets`, `… › layout › montre la grille de chaque onglet normal, vides compris, avec tous les onglets`, `components/StashDetail.test.ts › pastille d'or du coffre partagé › montre l'or total du coffre` | `api/*/stash-ModernSharedStashSoftCoreV2.json`, `parse/ModernSharedStashSoftCoreV2.d2i.json` | 2, 4 |
| EF-COF-03 | Runes / Gems / Materials tabs | `SaveLibraryTest#pileDeLOngletMateriauxSansTailleDePile`, `SaveLibraryTest#stashGemsCountTheStacksOfTheMaterialsTabSkullsIncluded` | `components/StashDetail.test.ts › fiche du coffre partagé › piles des onglets Runes / Gems / Materials › range les runes dans l'ordre du jeu, sans sous-catégorie`, `… › range les gemmes par type puis par qualité, les crânes à part`, `… › range les matériaux par famille, les inconnus à la fin par nom et sans image`, `… › résume chaque onglet en types et en quantité totale` | `api/*/stash-ModernSharedStashSoftCoreV2.json` | 4, front |
| EF-COF-04 | changing tab deselects | — | `components/StashDetail.test.ts › fiche du coffre partagé › onglets › n'affiche que l'onglet choisi, et désélectionne l'objet en changeant d'onglet` | — | front |

## 4.5 Item description

| Requirement | Summary | Tests backend | Tests front | Golden | Step |
|---|---|---|---|---|---|
| EF-OBJ-01 | name, base, tier, properties, socketed items, as in the game | `ItemDescriberTest`, `TextFormatTest`, `ItemParserTest#readsInferiorAndTemperedQualityData`, `GoldenFilesTest#noStaleGoldenFile` | `components/ItemTooltip.test.ts › fiche d'un objet › affiche le nom dans la couleur de la qualité, la base dans la même couleur, et la qualité et le type`, `… › ajoute le rang de la base et le niveau de l'objet, dans la langue des objets`, `… › montre les runes d'un mot runique dans l'ordre, en image, ou par leur nom sans image`, `… › liste les propriétés, puis les bonus de set` | `describe/en/*.json`, `describe/fr/*.json` | 3 |
| EF-OBJ-02 | size, set and unique boxes | `ApiControllerTest#setListsItsMembersAndTheirCopies`, `ApiControllerTest#uniqueListsItsCopies` | `components/SetPanel.test.ts › objets d'un set › indique le chargement, puis liste les objets du set, leurs propriétaires et ce qui est possédé`, `components/UniquePanel.test.ts › exemplaires d'un unique › indique le chargement, puis liste les exemplaires et leurs propriétaires, l'objet affiché marqué`, `components/ItemSize.test.ts › taille d'un objet dans l'inventaire › affiche la largeur et la hauteur en cases` | `api/*/set-Aldur.json`, `api/*/set-Mavina.json`, `api/*/unique-275.json` | 4 |
| EF-OBJ-03 | game image, variant, own image, otherwise pictogram | — | `itemIcons.test.ts › image réelle d'un objet › choisit la variante lue dans la sauvegarde pour un charme, un anneau, une amulette ou un joyau`, `… › prend l'image propre d'un unique ou d'une pièce de set, l'unique en priorité`, `itemTypeIcons.test.ts › icône du type d'objet › dessine le pictogramme de la catégorie d'un objet sans image` | `describe/*/*.json` (`graphic`) | 3, front |
| EF-OBJ-04 | status icons in the lists | — | `itemBadges.test.ts › objet éthéré et châsses › montre l'état éthéré et le nombre de châsses, dans la langue de l'interface`, `itemBadges.test.ts › résistances › donne une icône par élément, avec son pourcentage, en anglais et en français`, `itemBadges.test.ts › compétences des charmes géants › remplace la classe par son icône et sa couleur`, `components/ItemBadges.test.ts › icônes d'état d'un objet › affiche le nombre de châsses à côté de l'icône, en français aussi` | — | front |
| RG-OBJ-01 | potions never listed, cells occupied | `SaveLibraryTest#aPotionInTheInventoryIsHiddenButItsCellIsReturned`, `SaveLibraryTest#potionsDuCubeEtDuCoffrePersonnelMasqueesAvecLeursCases` | `components/ItemGrid.test.ts › grille d'objets › hachure les cases des potions, avec une infobulle dans la langue de l'interface` | `api/*/character-*.json` | 4 |

## 4.6 Item search

| Requirement | Summary | Tests backend | Tests front | Golden | Step |
|---|---|---|---|---|---|
| EF-RECH-01 | all items of all saves | `SaveLibrarySearchTest#rechercheTexteEtExemplairesRegroupes`, `ApiControllerTest#itemsWithoutFilterListEveryItem` | — | `api/*/items.json`, `api/*/items-scope-active.json`, `api/*/items-scope-archived.json` | 4 |
| EF-RECH-02 | full text, AND / OR / exclusion / phrase, accent-insensitive | `SaveLibrarySearchTest#requetesTexteParticulieres`, `SaveLibrarySearchTest#rechercheTexteEtExemplairesRegroupes` | `components/ItemsView.test.ts › recherche › texte cherché › attend 220 ms après la dernière frappe avant de chercher`, `i18n.test.ts › traductions › propose des exemples de recherche dans chaque langue des objets` | `api/*/items-q-fire-resist.json`, `api/*/items-q-ber-or-jah.json`, `api/*/items-q-ring-not-magic.json`, `api/*/items-q-phrase.json`, `api/*/items-q-accents-case.json` | 4 |
| EF-RECH-03 | facets, charm sub-filters, reset | `SaveLibrarySearchTest#filtresDeCategorieEtDeQualiteEtLeursFacettes`, `SaveLibrarySearchTest#filtreParCodeApresLaFacetteDesTypes`, `SaveLibrarySearchTest#filtreDesObjetsEtheres`, `SaveLibrarySearchTest#filtreDuNombreMinimalDeSockets` | `components/ItemsView.test.ts › recherche › filtres › une pastille de type filtre par catégorie ; les charmes proposent leurs tailles`, `… › filtres › « Reset filters » remet tous les filtres à zéro, sauf le tri`, `… › filtres › filtre les éthérés, le nombre de châsses, le propriétaire, et trie` | `api/*/items-category-char.json`, `api/*/items-category-char-code.json`, `api/*/items-ethereal.json`, `api/*/items-min-sockets-4.json` | 4 |
| EF-RECH-04 | sorting and pagination | `SaveLibrarySearchTest#triParProprietaire`, `SaveLibrarySearchTest#triParQualite`, `SaveLibrarySearchTest#triParNiveauRequisDecroissant`, `SaveLibrarySearchTest#taillesDePageBornees` | `components/ItemsView.test.ts › recherche › pages suivantes › « Show more » charge la page suivante et l'ajoute à la liste` | `api/*/items-sort-owner.json`, `api/*/items-sort-quality.json`, `api/*/items-sort-level.json`, `api/*/items-page1-size10.json` | 4 |
| EF-RECH-05 | copies grouped in a banner | `SaveLibrarySearchTest#rechercheTexteEtExemplairesRegroupes`, `SaveLibrarySearchTest#exemplairesDUnUniqueTriesParProprietaire` | `components/ItemsView.test.ts › recherche › exemplaires regroupés › un bandeau résume le groupe : nom, type de base commun, qualité, nombre et propriétaires`, `… › un clic déplie le groupe et sélectionne le premier exemplaire ; un second clic le replie` | `api/*/items-q-shako.json` | 4 |
| EF-RECH-06 | ↑ / ↓ and preview | — | `components/ItemsView.test.ts › recherche › clavier › la flèche bas part du premier objet et s'arrête au dernier ; les autres touches sont ignorées`, `components/ItemsView.test.ts › recherche › aperçu › un clic sélectionne l'objet et affiche sa fiche, son propriétaire et son emplacement` | — | front |

## 4.7 Navigation between views

| Requirement | Summary | Tests backend | Tests front | Golden | Step |
|---|---|---|---|---|---|
| EF-NAV-01 | character or stash name = link to the sheet | — | `components/OwnerLink.test.ts › lien vers le propriétaire › affiche le nom du personnage et ouvre sa fiche au clic, sur l'objet choisi`, `store.test.ts › navigation et apparence › ouvre la fiche du bon propriétaire`, `App.test.ts › onglets › revient à l'onglet Characters pour ouvrir une fiche demandée ailleurs`, `components/CharactersView.test.ts › onglet Characters › navigation depuis un autre écran › ouvre la fiche d'un personnage dans son dossier, filtres effacés, sur l'objet demandé` | — | front |
| EF-NAV-02 | link from an item: selection, expanded group, tab | — | `components/CharacterDetail.test.ts › fiche du personnage › objet demandé par un autre écran › sélectionne l’objet, déplie son groupe, efface le filtre et l’amène à l’écran`, `components/StashDetail.test.ts › fiche du coffre partagé › objet demandé par un autre écran › ouvre son onglet, le sélectionne, efface le filtre et l'amène à l'écran`, `components/SetPanel.test.ts › objets d'un set › ouvre la fiche du propriétaire sur l'objet choisi` | — | front |

## 4.8 Archiving characters

| Requirement | Summary | Tests backend | Tests front | Golden | Step |
|---|---|---|---|---|---|
| EF-ARC-01 | create, rename, delete an empty folder | `ArchiveServiceTest#createsRenamesAndDeletesFolders`, `ArchiveServiceTest#aCaseOnlyRenameGoesThroughATemporaryName`, `ApiControllerTest#foldersAreCreatedRenamedAndDeleted` | `components/FolderSidebar.test.ts › barre latérale des dossiers › crée un dossier et le sélectionne`, `components/FolderSidebar.test.ts › renommer un dossier › propose l'ancien nom, renomme, l'annonce et suit le dossier sélectionné`, `components/FolderSidebar.test.ts › supprimer un dossier › demande confirmation, supprime, l’annonce et revient aux personnages actifs` | `api/*/error-folder-delete-not-empty.json`, `api/*/error-folder-create-exists.json`, `api/*/error-folder-rename-unknown.json` | 5, 6 |
| EF-ARC-02 | move by drag and drop or menu, put back in play | `ArchiveServiceTest#movesAllFilesOfACharacterIntoANewFolder`, `ArchiveServiceTest#movesBackToActiveCharacters`, `ArchiveServiceTest#refusesMissingTargetUnlessAskedToCreateIt`, `ApiControllerTest#moveIntoAMissingFolderNeedsCreateTarget` | `components/FolderSidebar.test.ts › glisser-déposer des personnages › signale le dossier survolé et y archive les personnages déposés`, `components/MoveMenu.test.ts › menu de déplacement › crée un nouveau dossier puis y déplace les personnages`, `components/MoveMenu.test.ts › menu de déplacement › restaure vers les personnages actifs`, `dialogs.test.ts › déplacement de personnages › archive les personnages qui ne sont pas déjà dans le dossier, puis l'annonce` | `api/*/error-move-unknown-target.json`, `api/*/error-move-no-character.json` | 5 |
| RG-ARC-01 | all the character's files, `.fltr` left in place | `ArchiveServiceTest#movesAllFilesOfACharacterIntoANewFolder`, `SaveFilesTest#characterFilesMatchNameCaseInsensitivelyAndKnownExtensions` | — | — | 5 |
| RG-ARC-02 | no overwriting, conflict = nothing moves | `ArchiveServiceTest#conflictMovesNothingAtAll`, `ArchiveServiceTest#refusesAnActiveHomonym`, `ArchiveServiceTest#renameRefusesAnExistingTargetAndTheRunningGame` | — | `api/*/error-move-file-exists.json` | 5 |
| RG-ARC-03 | checks first, rollback | `ArchiveServiceTest#anInterruptedMovePutsTheCharacterFilesBack`, `ArchiveServiceTest#aFailedRollbackLeavesTheFileWhereItIs`, `ArchiveServiceTest#refusesACharacterWithoutItsSaveFile` | — | — | 5 |
| RG-ARC-04 | refused if `D2R.exe` is running, force offered | `ArchiveServiceTest#refusesWhileTheGameIsRunningUnlessForced`, `ApiControllerTest#moveWhileTheGameRunsNeedsForce`, `ApiControllerTest#renamingWhileTheGameRunsNeedsForce` | `dialogs.test.ts › déplacement de personnages › pendant que le jeu tourne › prévient, puis force le déplacement si on le confirme` | — | 5 |
| RG-ARC-05 | Windows-compatible names | `ArchiveServiceTest#refusesInvalidFolderNames`, `SaveFilesTest#folderNameRules` | — | `api/*/error-folder-create-reserved-name.json`, `api/*/error-move-invalid-target.json` | 5 |

## 4.9 Copying the saves and git

| Requirement | Summary | Tests backend | Tests front | Golden | Step |
|---|---|---|---|---|---|
| EF-COP-01 | copy into `<copies>/AAAAMMJJ`, hidden folders excluded | `BackupServiceTest#copiesOnlyNewOrModifiedFiles`, `BackupServiceTest#symbolicLinksAreIgnored` | `components/BackupView.test.ts › onglet Sauvegardes › montre l'exemple du dossier du jour avec le séparateur du chemin saisi` | — | 5 |
| EF-COP-02 | triggers (startup, game, daily), manual always works | `BackupSchedulerTest#demarrage_copieSurUnThreadDeLOrdonnanceurEtProgrammeLaQuotidienne`, `BackupSchedulerTest#jeu_lancementPuisIntervallePuisFermeture`, `BackupSchedulerTest#quotidienne_copieALHeureDiteEtProchaineDateRecalculee`, `ApiControllerTest#aManualBackupCopiesTheSavesAndIsRecorded` | `components/BackupView.test.ts › onglet Sauvegardes › annonce la copie automatique désactivée, faute de case cochée ou de dossier` | `api/*/error-backup-daily-time.json`, `api/*/error-backup-interval-out-of-range.json` | 5 |
| EF-COP-03 | next copy, paginated and expandable history | `ApiControllerTest#anActiveBackupGivesTheNextDailyCopy`, `ApiControllerTest#anInactiveBackupHasNoNextCopy`, `ApiControllerTest#backupHistoryIsPagedAndBounded`, `BackupRunTest#finishRetientLesCompteursEtLesNoms` | `components/BackupView.test.ts › onglet Sauvegardes › montre le titre, les réglages reçus et les prochaines copies, en anglais`, `components/BackupView.test.ts › historique des copies › résume chaque copie : date, déclencheur, dossier, résultat, git et durée`, `… › détaille une copie dépliable : fichiers copiés, erreur et message git` | `api/*/backup.json`, `api/*/backup-runs.json` | 5, 6 |
| RG-COP-01 | only new or modified files copied, date kept | `BackupServiceTest#copiesOnlyNewOrModifiedFiles`, `BackupServiceTest#modificationDateToleranceIsUnderOneSecond` | — | — | 5 |
| RG-COP-02 | nothing is ever deleted | `BackupServiceTest#copiesOnlyNewOrModifiedFiles` | — | — | 5 |
| RG-COP-03 | temporary file then rename, failure noted | `BackupServiceTest#failedPlainMoveRemovesTemporaryFile`, `BackupServiceTest#fallsBackToPlainMoveWhenAtomicMoveIsNotSupported`, `BackupServiceTest#failedCopiesAreCountedWithFirstErrorOnly`, `BackupServiceTest#unreadableFolderIsCountedAsFailure` | — | — | 5 |
| RG-COP-04 | absolute folder outside the saves, no overlap | `BackupServiceTest#rejectsTargetInsideSaves`, `BackupServiceTest#targetInsideSavesIsRecordedAndGitStillRuns`, `AppSettingsTest#backupFolderValidation`, `BackupServiceTest#runningStateAndLastRun` | — | `api/*/error-backup-dir-inside-saves.json`, `api/*/error-backup-relative-dir.json`, `api/*/error-backup-enabled-without-dir.json`, `api/*/error-backup-run-without-dir.json` | 5 (**partial**) |
| EF-GIT-01 | commit of the folder only, push if remote branch, retried | `GitSyncTest#commitsOnlyTheSavesFolderAndPushes`, `GitSyncTest#withoutUpstreamTheCommitIsNotPushed`, `GitSyncTest#commitsLeftByAFailedPushArePushed`, `AppSettingsTest#backupStates` | — | — | 5 |
| EF-GIT-02 | detected repository, git not found, git checkbox | `GitSyncTest#detectsTheBranchAndItsUpstream`, `GitSyncTest#reportsFoldersOutsideARepository`, `GitSyncTest#gitNotFound`, `GitSyncTest#theDetectionIsCachedThirtySecondsPerFolder` | `components/BackupView.test.ts › ligne du dépôt git › dépôt utilisable : en vert, avec la branche et la branche distante`, `… › git introuvable : message en rouge (erreur)`, `components/BackupView.test.ts › case git › est grisée sans dépôt tant que git est décoché` | `api/*/backup.json` (`gitRepo`) | 5 |
| EF-GIT-03 | configurable message, SSH key | `GitSyncTest#buildsTheCommitMessage`, `GitSyncTest#pushesWithTheConfiguredSshKey`, `AppSettingsTest#gitMessageRules`, `AppSettingsTest#theSshKeyIsKeptUnlessChanged` | `components/BackupView.test.ts › message de commit › montre l'exemple du message à la date du jour, ou du message par défaut si le champ est vide`, `… › « Default message » est un bouton encadré (pas « ghost ») qui remet le message par défaut`, `components/BackupView.test.ts › clé SSH du push › Enregistrer envoie la clé modifiée` | `api/*/error-backup-git-message-multiline.json` | 5 |
| RG-GIT-01 | git result, error as a notification | `GitSyncTest#nothingToCommitNorToPush`, `GitSyncTest#commitsAndPushes`, `GitSyncTest#aMissingSshKeyIsAnErrorWithoutRunningGit`, `BackupServiceTest#gitResultIsRecordedAndLogged` | `components/BackupView.test.ts › copie immédiate › affiche aussi en toast une erreur git` | — | 5 |

## 4.10 Settings and status

| Requirement | Summary | Tests backend | Tests front | Golden | Step |
|---|---|---|---|---|---|
| EF-REG-01 | ⚙ dialogue, Scans and Backups tabs | `AppSettingsTest#updateValidatesBeforeChangingAnything`, `AppSettingsTest#updateAcceptsTheLimits`, `ApiControllerTest#updatedSettingsAreReturned` | `components/SettingsDialog.test.ts › réglages › enregistre les réglages saisis, motif sans espaces autour, puis recharge et ferme`, `… › signale un motif de mules invalide et refuse de l'enregistrer`, `components/ScansView.test.ts › réglages et scan immédiat › enregistre les réglages, reprend les valeurs du serveur et l’annonce`, `components/BackupView.test.ts › enregistrement des réglages › envoie le formulaire, reprend les valeurs du serveur et l’annonce` | `api/*/settings.json`, `api/*/error-settings-malformed-json.json` | 5, 6 |
| EF-REG-02 | applied without a restart, written to `settings.json` | `AppSettingsTest#writesOneKeyPerLineWithEscapedNonAscii`, `AppSettingsTest#savedSettingsAreReloaded`, `ApiControllerTest#stoppingTheScheduledScanForgetsTheNextOne`, `ScanSchedulerTest#periodique_reprogrammerAnnuleLaPlanificationPrecedente` | — | — | 5 |
| RG-REG-01 | `settings.json` > environment > defaults; folder detection | `AppSettingsTest#defaults`, `AppSettingsTest#configuredSavesDirWinsOverTheSavedOne`, `AppSettingsTest#invalidConfiguredValuesFallBackToDefaults`, `AppSettingsTest#detectsTheFirstWindowsUserWithSavesUnderWsl` | — | — | 5 |
| RG-REG-02 | Windows path under WSL, typed text kept | `AppSettingsTest#windowsPathsBecomeWslMountsOutsideWindows`, `AppSettingsTest#windowsPathsStayAsTheyAreOnWindows`, `BackupServiceTest#windowsPathUnderWsl` | — | — | 5 (**partial**) |
| EF-ETAT-01 | "Game running", ⟳, banners | `ApiControllerTest#statusAndBackupTellWhetherTheGameRuns`, `ApiControllerTest#statusGivesTheNextScheduledScan` | `App.test.ts › en-tête › signale que le jeu est lancé`, `App.test.ts › bulle du bouton de relecture › indique la date du prochain scan automatique`, `App.test.ts › bandeaux et réglages › signale que le backend ne répond pas`, `… › signale un dossier de sauvegardes introuvable et propose d'en changer` | `api/*/status.json` | 5, 6 |

## 4.11 Languages

| Requirement | Summary | Tests backend | Tests front | Golden | Step |
|---|---|---|---|---|---|
| EF-LANG-01 | interface language and item language | `AppSettingsTest#defaults`, `AppSettingsTest#updateChangesTheCurrentLanguage`, `SaveLibraryTest#emplacementsDesObjetsDuPersonnageEnFrancais`, `StringTableTest#frenchTextWhenTranslated` | `i18n.test.ts › langue de l'interface › suit le réglage du backend`, `i18n.test.ts › langue des objets › suit son propre réglage, l'anglais par défaut`, `i18n.test.ts › traductions › décrit les objets dans la langue des objets, pas dans celle de l'interface` | `describe/en/*.json`, `describe/fr/*.json`, `api/en/*`, `api/fr/*` | 3, 4 |
| RG-LANG-01 | folder or language changed: new scan, database rewritten | `SaveLibraryTest#changerUneLangueRendLInstantanePerime`, `SaveLibraryTest#changerDeDossierRendLInstantanePerime`, `ScanStoreTest#anotherItemLanguageRewritesEverything`, `ScanStoreTest#anotherSavesFolderRewritesEverything` | — | — | 4, 5 |

## 4.12 History in the database

| Requirement | Summary | Tests backend | Tests front | Golden | Step |
|---|---|---|---|---|---|
| EF-BD-01 | each scan copied into the database, all items | `ScanStoreTest#everyItemIsWrittenIncludingUnlistedAndSocketedOnes`, `ScanStoreTest#charactersKeepTheirRawReading`, `ScanStoreTest#sharedStashIsWrittenWithItsTabs`, `ScanStoreTest#itemsKeepTheirDescriptionAndRawReading` | — | — | 5 (**partial**) |
| RG-BD-01 | rewrite of changed files only, or of everything | `ScanStoreTest#onlyNewModifiedAndRemovedFilesAreWritten`, `ScanStoreTest#unchangedScanWritesNothing`, `ScanStoreTest#anotherApplicationVersionRewritesEverything`, `ScanStoreTest#anotherInterfaceLanguageRewritesEverything` | — | — | 5 |
| RG-BD-02 | last 2,000 scans without changes | `ScanStoreTest#historyKeepsTheLast2000ScansAndEveryScanThatWrote`, `ScanStoreTest#historyIsNotTrimmedBefore2000Scans` | — | — | 5 |
| EF-BD-02 | H2 console can be disabled, disabled by default | — | — | — | — (**dropped**) |

## 5. Interface (no identifier)

Section 5 of the specification has no identifier, but its rules are verified:
- histories paginated at 20, 50 or 100 rows, size remembered: `components/HistoryPager.test.ts › pagination d'un historique › propose 20, 50 ou 100 lignes par page et demande la taille choisie`, `components/ScansView.test.ts › pagination de l'historique › reprend la taille de page mémorisée, ou 20 si elle est illisible`; on the backend side `ApiControllerTest#scanHistoryPagesAreBounded` (golden `api/*/scans-page-negative-size500.json`, `api/*/backup-runs-page1-size0.json`);
- refresh every 5 s, tab displayed: `components/ScansView.test.ts › rafraîchissement de l'historique › s'arrête quand l'onglet est caché et reprend aussitôt quand il revient`, `components/BackupView.test.ts › rafraîchissement › relit l'état et l'historique toutes les 5 s sans toucher au formulaire, et s'arrête au démontage`;
- API errors in the interface language: `ApiExceptionHandlerTest`, `api.test.ts › erreurs › reprend le code et le message de l'erreur renvoyée par le backend`, golden `api/*/error-*.json` (step 6).

## 6. Non-functional requirements

| Requirement | Summary | Tests backend | Tests front | Golden | Step |
|---|---|---|---|---|---|
| ENF-01 | never modify the content of a save | `ArchiveServiceTest#movesAllFilesOfACharacterIntoANewFolder`, `BackupServiceTest#copiesOnlyNewOrModifiedFiles`, `GitSyncTest#commitsTheFilesAsTheyAreEvenWithAutocrlf` | — | — | 5 (**partial**) |
| ENF-02 | listens on `127.0.0.1` only | — | — | — | 6 (**not covered**) |
| ENF-03 | 2 to 4 s during a game, scan without changes rereads nothing | `SaveLibraryTest#relectureSiChangeRienSansChangement`, `ParseCacheTest#countsHitsAndReads`, `ScanSchedulerTest#continu_verificationALEcheanceDuDelai`, `GameProcessTest#resultatRepris3SecondesSansRelancerTasklist` | `App.test.ts › suivi du statut › toutes les 2 s pendant que le jeu tourne` | — | 4, 5, 7 (**partial**) |
| ENF-04 | failures isolated and recorded | `SaveLibraryTest#unEcouteurEnErreurNeBloqueNiLeScanNiLesAutres`, `ScanSchedulerTest#continu_echecJournaliseSansInterrompre`, `BackupSchedulerTest#jeu_echecDeLaCopieLogueSansInterrompre`, `ScanStoreTest#unreadableCharacterIsWrittenWithItsError` | — | — | 4, 5 |
| ENF-05 | service restarted, settings kept, uninstallation | — | — | — | 8 (**not covered**) |
| ENF-06 | keyboard, dropdown lists, 5.7:1 contrast | — | `components/SizeSelect.test.ts › choix de la taille cherchée sur les mules › parcourt la liste au clavier, sans en sortir, et choisit avec Entrée`, `components/CharacterDetail.test.ts › navigation au clavier dans la liste des objets › ↓ sélectionne le premier objet, puis le suivant en sautant le groupe replié`, `components/DialogHost.test.ts › boîte de dialogue › annule avec la touche Échap ailleurs dans la boîte` | — | front (**partial**) |
| ENF-07 | 100% lines and branches, mutations | `CoverageLedgerTest#everyClassIsFullyCoveredOrListedInTheLedger`, `PitSurvivorLedgerTest#everySurvivingMutantIsJustified`, `LedgerTest` | gate of `npm run test:coverage` (`coverage-ledger.txt`) | — | 1 (gates) |
| ENF-08 | 89 characters and 3,412 items without errors | `RealSavesTest#parsesAllRealSaves` (excluded from `mvn test`), `GoldenFilesTest#noStaleGoldenFile` | — | `parse/*.json` | 2, 7 (**partial**) |

ENF-07 belongs to step 1 of the plan (gates of the Rust skeleton), before steps 2 to 9.

## Requirements without tests

### Not covered

| Requirement | Why no test | Proposal |
|---|---|---|
| ENF-02 | the address comes from `application.properties` (`server.address=127.0.0.1`); no test verifies that the server refuses another interface | Rust test at step 6: the default listening address is `127.0.0.1` (test of the `d2r-server` configuration, without network) |
| ENF-05 | belongs to the Windows setup (WinSW, Inno Setup), outside the tests | manual check at step 8 (reinstallation with settings, uninstallation with and without data); restart after a crash disappears with launch at session logon (decision 7); a Rust test can verify that the `settings.json` keys are kept |

### Dropped

| Requirement | Why | Decision |
|---|---|---|
| EF-BD-02 | the H2 console is a Spring property (`spring.h2.console.enabled=${D2R_H2_CONSOLE:false}`), without a test; the Rust backend no longer has a database (decision 3, 2026-12-09) | dropped for Rust (user decision, 2026-12-08), moot since the database was dropped; nothing to test or port |

### Partially covered

| Requirement | What is not verified | Proposal |
|---|---|---|
| RG-COP-04 | "two copies never overlap": only the `isRunning` state is tested, not two simultaneous copies | Rust test at step 5: two copies started together, the second waits or is refused |
| RG-REG-02 | "the setting keeps the text as typed": the conversion is tested, not the value reread after saving an `F:\…` path | Rust test at step 5: a saved Windows path is reread as is, and used converted |
| EF-BD-01 | PostgreSQL, MariaDB / MySQL and SQL Server are not tested (the specification says so) | dropped for Rust (user decision, 2026-12-09): no more database, since the copy of the scans is read nowhere; only the scan and copy histories are kept, in `history/` (section 6 of the plan, RG-BD-02) |
| ENF-01 | no test compares the bytes of the saves before and after a scan, an archiving or a copy | Rust test at step 5: fingerprint of each save file identical after scan, move and copy |
| ENF-03 | the 2 to 4 s delay is not measured (the intervals are) | measurement at step 7, during the parallel run |
| ENF-06 | the contrast of `.error-text` (5.7:1) is verified by no test | optional front test on the colours of `style.css`, or manual check; nothing to do on the Rust side |
| ENF-08 | `RealSavesTest` is excluded by default (it reads the real saves); the gate only reads the 8 reference saves | Java / Rust comparison on a copy of the real saves at step 7 |

## Summary

| Status | Number |
|---|---|
| Requirements of the specification | 74 |
| Covered | 64 |
| Partially covered | 7 (RG-COP-04, RG-REG-02, EF-BD-01, ENF-01, ENF-03, ENF-06, ENF-08) |
| Not covered | 2 (ENF-02, ENF-05) |
| Dropped | 1 (EF-BD-02) |

Of the 64 covered, 12 are covered only by front tests, because they belong to the front alone (navigation, selection, keyboard, displayed free room, icons): EF-PERS-02, EF-PERS-04, EF-PERS-06, EF-PERS-07, EF-MULE-03, EF-MULE-04, EF-COF-04, EF-OBJ-03, EF-OBJ-04, EF-RECH-06, EF-NAV-01, EF-NAV-02. They have nothing to port to Rust, but their data come from the API golden files.
