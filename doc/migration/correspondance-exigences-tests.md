# Correspondance exigences → tests

[← Index](../../llm.md)

> Établie le 2026-12-08, sur la branche `migration-langage` (étape 0 du [plan de migration](plan-migration.md)), à partir de la [spécification fonctionnelle](../fonctionnel/specification-fonctionnelle.md) de la version 0.17 et des tests présents ce jour-là.

## But et lecture

Chaque exigence `EF-` / `RG-` / `ENF-` de la spécification doit être vérifiée par au moins un test Java ou front. Le test Java sera transposé en Rust à l'étape indiquée du plan. Les tests front restent tels quels jusqu'à l'étape 9, puisque le front ne change pas. Cette table dit donc, pour chaque exigence, quel test la vérifie aujourd'hui, et quel test Rust devra la vérifier demain.

Colonnes :
- **Tests backend** : `Classe#méthode`, ou `Classe` seule si toute la classe vérifie l'exigence. Les classes sont dans `backend/src/test/java/d2r/savemanager/<paquet>/`.
- **Tests front** : `fichier › describe › it`. Les fichiers sont dans `frontend/src/`.
- **Golden** : fichiers de [golden/](../../golden/README.md) qui figent l'exigence (`api/*/…` : le même fichier en `en` et en `fr`).
- **Étape** : étape du plan où le test Rust correspondant est écrit :
  - 2 lecture ;
  - 3 description ;
  - 4 bibliothèque et recherche ;
  - 5 écritures et système ;
  - 6 API HTTP ;
  - 7 fonctionnement en parallèle ;
  - 8 bascule et livraison Windows ;
  - 9 Tauri.

  « front » veut dire que l'exigence est portée par le front seul : ses tests Vitest sont gardés et rien n'est à transposer.
- Les tests cités sont les 1 à 4 plus probants de chaque colonne, pas une liste complète.

Statut d'une exigence : **couverte** (un test vérifie tout ce qu'elle dit), **partielle** (une partie n'est vérifiée par aucun test, voir [Exigences sans test](#exigences-sans-test)), **non couverte**, ou **abandonnée** (non reprise en Rust, sur décision de l'utilisateur).

**Mise à jour** : une exigence ajoutée, modifiée ou retirée dans la spécification change sa ligne ici, dans la même tâche, ainsi que la [synthèse](#synthèse). Un test cité qui est renommé ou supprimé change aussi sa ligne.

## 4.1 Lecture des sauvegardes (scan)

| Exigence | Résumé | Tests backend | Tests front | Golden | Étape |
|---|---|---|---|---|---|
| EF-SCAN-01 | racine et sous-dossiers directs non cachés | `SaveLibraryTest#nombreDePersonnagesParDossier`, `SaveLibraryTest#relectureSiChangeRienSansChangement`, `SaveFilesTest#archiveFolders` | — | `api/*/characters.json`, `api/*/characters-folder-Archive.json` | 4 |
| EF-SCAN-02 | `.d2s` v97 à v105, `.d2i` et onglet matériaux | `D2sParserTest#readsOlderFormats`, `D2sParserTest#readsTheCharacterOfAVersion104File`, `ItemParserTest#readsItemsOfOlderFormats`, `D2iParserTest#readsEveryTabOfTheReferenceStash` | — | `parse/*.json` | 2 |
| EF-SCAN-03 | sauvegarde illisible signalée, scan poursuivi | `SaveLibraryTest#personnageIllisibleDansUneArchive`, `SaveLibraryTest#ongletIllisibleSignaleSonErreur`, `D2sParserTest#keepsTheItemsReadBeforeAnItemError`, `D2iParserTest#keepsTheErrorOfAnUnreadableTabAndGoesOn` | `components/CharacterDetail.test.ts › fiche du personnage › en-tête › signale une lecture partielle` | — | 2, 4 |
| EF-SCAN-04 | scan au démarrage, périodique, à la demande | `ScanSchedulerTest#demarrage_scanSurUnFilDeLOrdonnanceurEtProchainScanProgramme`, `ScanSchedulerTest#periodique_scanALEcheanceEtProchaineDateRecalculee`, `ScanSchedulerTest#periodique_desactiveAZero`, `ApiControllerTest#rescanReadsTheNewSaves` | `App.test.ts › relecture des sauvegardes › relit les sauvegardes, recharge les vues et le confirme`, `components/ScansView.test.ts › réglages et scan immédiat › relit les sauvegardes, revient à la première page de l'historique et l'annonce` | `api/*/error-settings-interval-out-of-range.json`, `api/*/rescan.json` | 5 |
| EF-SCAN-05 | scan en continu pendant le jeu | `ScanSchedulerTest#continu_lancementPuisScansPuisFermeture`, `ScanSchedulerTest#continu_desactiveAZero`, `SaveLibraryTest#relectureSiChangeApresModificationAjoutOuSuppression`, `GameProcessTest#jeuLanceSiTasklistListeD2R` | `App.test.ts › suivi du statut › toutes les 2 s pendant que le jeu tourne` | `api/*/error-settings-live-out-of-range.json` | 4, 5 |
| EF-SCAN-06 | cache par fichier, survit au redémarrage | `ParseCacheTest#reusesAnEntryOnlyIfDateAndSizeAreUnchanged`, `ParseCacheTest#savesAndReloadsWithoutErrors`, `ParseCacheTest#findsAMovedFileByNameDateAndSize` | — | — | 4 |
| EF-SCAN-07 | rechargement par numéro de révision | `SaveLibraryTest#scanneAtEtEmpreinteDuDernierScan` | `App.test.ts › suivi du statut › recharge les vues quand les sauvegardes ont changé, pas à la première lecture`, `store.test.ts › statut › après une modification, incrémente la révision et recharge le statut` | `api/*/status.json` | 4 |
| EF-SCAN-08 | historique des scans et détail par fichier | `ScanStoreTest#firstScanIsHistorizedAsAFullRewrite`, `ScanStoreTest#onlyNewModifiedAndRemovedFilesAreWritten`, `ScanStoreTest#unreadableCharacterIsWrittenWithItsError`, `ApiControllerTest#scanHistoryIsPaged` | `components/ScansView.test.ts › onglet Scans › détaille les fichiers d'un scan : statut, personnage sans « / » de racine, erreur, détail tronqué` | `api/*/scans.json` | 5, 6 |

## 4.2 Personnages

| Exigence | Résumé | Tests backend | Tests front | Golden | Étape |
|---|---|---|---|---|---|
| EF-PERS-01 | cartes : portrait, nom, niveau, badges | `D2sParserTest#readsEachCharacterFlag`, `SaveLibraryTest#classeEtVersionDuJeu` | `components/CharactersView.test.ts › onglet Characters › cartes › portent le portrait, le nom en couleur de la classe, la classe, le niveau, les badges et la date` | `api/*/characters.json` | 2, 4 |
| EF-PERS-02 | filtres par classe et nom, tri | — | `components/CharactersView.test.ts › onglet Characters › filtres et tri › trie par nom, par niveau (puis nom) ou par date`, `… › filtre par nom sans tenir compte des accents ni de la casse`, `… › filtre par classe : toutes les classes des sauvegardes, comptées dans le dossier affiché` | — | front |
| EF-PERS-03 | menu des dossiers, repli mémorisé | `SaveLibraryTest#dossiersDArchiveTriesSansTenirCompteDeLaCasse`, `SaveLibraryTest#nombreDePersonnagesParDossier` | `components/FolderSidebar.test.ts › barre latérale des dossiers › liste les dossiers, les vues des personnages actifs et le coffre partagé, avec leurs compteurs`, `… › replie et déplie les sous-entrées d'un clic sur les personnages actifs, et s'en souvient` | `api/*/folders.json` | 4 |
| EF-PERS-04 | sélection multiple | — | `components/CharactersView.test.ts › onglet Characters › sélection › Maj-clic coche la plage depuis la dernière case cliquée, dans les deux sens`, `components/CharactersView.test.ts › sélection des personnages › « Select all » coche toutes les cartes affichées, sans rien cocher avant`, `… › « Unselect all » vide la sélection` | — | front |
| EF-PERS-05 | fiche : or, layout, objets par emplacement, fichiers | `SaveLibraryTest#emplacementsDesObjetsDuPersonnage`, `SaveLibraryTest#fichiersDuPersonnageSansExtensionNiFiltre`, `D2sParserTest#readsGoldFromTheStatistics`, `ApiControllerTest#characterDetailListsItsItems` | `components/CharacterDetail.test.ts › fiche du personnage › chargement des objets › lit les objets du personnage, rangés par groupe dans l’ordre du jeu`, `components/CharacterLayout.test.ts › disposition des objets du personnage › affiche les jeux d'armes I et II quand une arme secondaire existe, et bascule au clic`, `components/CharacterDetail.test.ts › pastilles d'or de la fiche personnage › montre à part l'or sur le personnage et celui du coffre personnel`, `… › groupes repliés › replie aussi l'équipement d'une mule, et retient ses groupes à part` | `api/*/character-*.json` | 4 |
| EF-PERS-06 | ↑ / ↓ dans la fiche | — | `components/CharacterDetail.test.ts › navigation au clavier dans la liste des objets › ↓ sélectionne le premier objet, puis le suivant en sautant le groupe replié`, `… › empêche le défilement natif et ramène la ligne sélectionnée à l'écran` | — | front |
| EF-PERS-07 | fiche ouverte : liste sur une colonne | — | `components/CharactersView.test.ts › onglet Characters › cartes › un clic ouvre la fiche du personnage, que son bouton ✕ referme ; la case à cocher ne l'ouvre pas` | — | front |

## 4.3 Mules et place libre

| Exigence | Résumé | Tests backend | Tests front | Golden | Étape |
|---|---|---|---|---|---|
| EF-MULE-01 | mule = nom qui correspond à `muleRegex` | `AppSettingsTest#updateValidatesBeforeChangingAnything`, `AppSettingsTest#invalidValuesInTheFileAreIgnored` | `store.test.ts › mules › reconnaît les noms du motif, sans tenir compte de la casse`, `store.test.ts › mules › n'a aucune mule si le motif est vide, absent ou invalide`, `components/CharactersView.test.ts › onglet Characters › personnages joués et mules › le dossier actif sépare les personnages joués des mules ; badge Mule` | `api/*/settings.json` | 5, front |
| EF-MULE-02 | fiche d'une mule : place libre sur 140 cases, par taille | `SaveLibraryTest#aPotionInTheInventoryIsHiddenButItsCellIsReturned` | `components/FreeSpacePanel.test.ts › place libre d'une mule › compte les cases libres de l'inventaire et du coffre personnel`, `… › montre pour chaque taille sa forme case par case et le nombre d'objets qui tiennent encore`, `components/CharacterLayout.test.ts › disposition des objets du personnage › masque les poupées d'une mule, même avec un mercenaire` | `api/*/character-TotoI.json` | 4, front |
| EF-MULE-03 | survol d'une taille : emplacements dessinés | — | `components/FreeSpacePanel.test.ts › place libre d'une mule › envoie les emplacements d'une taille au survol ou au focus, et les retire en la quittant`, `components/CharacterDetail.test.ts › fiche du personnage › place libre d’une mule › surligne dans le layout les emplacements survolés`, `components/ItemGrid.test.ts › grille d'objets › montre en vert les emplacements libres demandés` | — | front |
| EF-MULE-04 | « Place pour » : mules où la taille tient | — | `components/CharactersView.test.ts › onglet Characters › place libre sur les mules › montre les mules où la taille tient encore, les plus libres d'abord, avec leur nombre de places`, `components/SizeSelect.test.ts › choix de la taille cherchée sur les mules › choisit une taille au clic, la montre, ferme la liste et rend le focus au bouton` | — | front |
| RG-MULE-01 | taille et position réelles, potions comptées | `SaveLibraryTest#potionsDuCubeEtDuCoffrePersonnelMasqueesAvecLeursCases` | `freeSpace.test.ts › freeSpace › tient compte de la taille réelle des objets, 1×1 par défaut, et des cases cachées (potions)`, `freeSpace.test.ts › freeSpace › pose les objets en glouton depuis le coin en haut à gauche, sans chevauchement` | `api/*/character-*.json` (`hiddenCells`) | 4, front |

## 4.4 Coffres partagés

| Exigence | Résumé | Tests backend | Tests front | Golden | Étape |
|---|---|---|---|---|---|
| EF-COF-01 | vue des coffres, archives comprises, pastilles | `SaveLibraryTest#coffresDUnDossierDArchive`, `SaveLibraryTest#stashRunesCountTheStacksOfTheMaterialsTab`, `SaveLibraryTest#stashUniquesCountTheUniqueItemsOfAllTabs`, `SaveLibraryTest#stashGoldIsTheSumOfItsTabs` | `components/CharactersView.test.ts › cartes des coffres partagés › affiche quantités et or en pastilles, uniques, sets et mots runiques en couleur de qualité`, `… › n'affiche aucune pastille pour une quantité nulle`, `components/CharactersView.test.ts › onglet Characters › coffres partagés › liste les coffres actifs d'abord, puis par dossier et par nom, avec leurs badges` | `api/*/stashes.json` | 4 |
| EF-COF-02 | contenu par onglet, layout, or total | `D2iParserTest#readsEveryTabOfTheReferenceStash`, `SaveLibraryTest#stashGoldCountsTheMaterialsTab`, `ApiControllerTest#stashItemsAreThoseOfTheStash` | `components/StashDetail.test.ts › fiche du coffre partagé › onglets › liste tous les onglets dans l’ordre du jeu, vides compris, avec leur nombre d’objets`, `… › layout › montre la grille de chaque onglet normal, vides compris, avec tous les onglets`, `components/StashDetail.test.ts › pastille d'or du coffre partagé › montre l'or total du coffre` | `api/*/stash-ModernSharedStashSoftCoreV2.json`, `parse/ModernSharedStashSoftCoreV2.d2i.json` | 2, 4 |
| EF-COF-03 | onglets Runes / Gems / Materials | `SaveLibraryTest#pileDeLOngletMateriauxSansTailleDePile`, `SaveLibraryTest#stashGemsCountTheStacksOfTheMaterialsTabSkullsIncluded` | `components/StashDetail.test.ts › fiche du coffre partagé › piles des onglets Runes / Gems / Materials › range les runes dans l'ordre du jeu, sans sous-catégorie`, `… › range les gemmes par type puis par qualité, les crânes à part`, `… › range les matériaux par famille, les inconnus à la fin par nom et sans image`, `… › résume chaque onglet en types et en quantité totale` | `api/*/stash-ModernSharedStashSoftCoreV2.json` | 4, front |
| EF-COF-04 | changer d'onglet désélectionne | — | `components/StashDetail.test.ts › fiche du coffre partagé › onglets › n'affiche que l'onglet choisi, et désélectionne l'objet en changeant d'onglet` | — | front |

## 4.5 Description des objets

| Exigence | Résumé | Tests backend | Tests front | Golden | Étape |
|---|---|---|---|---|---|
| EF-OBJ-01 | nom, base, palier, propriétés, sertis, comme le jeu | `ItemDescriberTest`, `TextFormatTest`, `ItemParserTest#readsInferiorAndTemperedQualityData`, `GoldenFilesTest#noStaleGoldenFile` | `components/ItemTooltip.test.ts › fiche d'un objet › affiche le nom dans la couleur de la qualité, la base dans la même couleur, et la qualité et le type`, `… › ajoute le rang de la base et le niveau de l'objet, dans la langue des objets`, `… › montre les runes d'un mot runique dans l'ordre, en image, ou par leur nom sans image`, `… › liste les propriétés, puis les bonus de set` | `describe/en/*.json`, `describe/fr/*.json` | 3 |
| EF-OBJ-02 | taille, encadrés set et unique | `ApiControllerTest#setListsItsMembersAndTheirCopies`, `ApiControllerTest#uniqueListsItsCopies` | `components/SetPanel.test.ts › objets d'un set › indique le chargement, puis liste les objets du set, leurs propriétaires et ce qui est possédé`, `components/UniquePanel.test.ts › exemplaires d'un unique › indique le chargement, puis liste les exemplaires et leurs propriétaires, l'objet affiché marqué`, `components/ItemSize.test.ts › taille d'un objet dans l'inventaire › affiche la largeur et la hauteur en cases` | `api/*/set-Aldur.json`, `api/*/set-Mavina.json`, `api/*/unique-275.json` | 4 |
| EF-OBJ-03 | image du jeu, variante, image propre, sinon pictogramme | — | `itemIcons.test.ts › image réelle d'un objet › choisit la variante lue dans la sauvegarde pour un charme, un anneau, une amulette ou un joyau`, `… › prend l'image propre d'un unique ou d'une pièce de set, l'unique en priorité`, `itemTypeIcons.test.ts › icône du type d'objet › dessine le pictogramme de la catégorie d'un objet sans image` | `describe/*/*.json` (`graphic`) | 3, front |
| EF-OBJ-04 | icônes d'état dans les listes | — | `itemBadges.test.ts › objet éthéré et châsses › montre l'état éthéré et le nombre de châsses, dans la langue de l'interface`, `itemBadges.test.ts › résistances › donne une icône par élément, avec son pourcentage, en anglais et en français`, `itemBadges.test.ts › compétences des charmes géants › remplace la classe par son icône et sa couleur`, `components/ItemBadges.test.ts › icônes d'état d'un objet › affiche le nombre de châsses à côté de l'icône, en français aussi` | — | front |
| RG-OBJ-01 | potions jamais listées, cases occupées | `SaveLibraryTest#aPotionInTheInventoryIsHiddenButItsCellIsReturned`, `SaveLibraryTest#potionsDuCubeEtDuCoffrePersonnelMasqueesAvecLeursCases` | `components/ItemGrid.test.ts › grille d'objets › hachure les cases des potions, avec une infobulle dans la langue de l'interface` | `api/*/character-*.json` | 4 |

## 4.6 Recherche d'objets

| Exigence | Résumé | Tests backend | Tests front | Golden | Étape |
|---|---|---|---|---|---|
| EF-RECH-01 | tous les objets de toutes les sauvegardes | `SaveLibrarySearchTest#rechercheTexteEtExemplairesRegroupes`, `ApiControllerTest#itemsWithoutFilterListEveryItem` | — | `api/*/items.json`, `api/*/items-scope-active.json`, `api/*/items-scope-archived.json` | 4 |
| EF-RECH-02 | plein texte, ET / OU / exclusion / expression, sans accents | `SaveLibrarySearchTest#requetesTexteParticulieres`, `SaveLibrarySearchTest#rechercheTexteEtExemplairesRegroupes` | `components/ItemsView.test.ts › recherche › texte cherché › attend 220 ms après la dernière frappe avant de chercher`, `i18n.test.ts › traductions › propose des exemples de recherche dans chaque langue des objets` | `api/*/items-q-fire-resist.json`, `api/*/items-q-ber-or-jah.json`, `api/*/items-q-ring-not-magic.json`, `api/*/items-q-phrase.json`, `api/*/items-q-accents-case.json` | 4 |
| EF-RECH-03 | facettes, sous-filtres des charmes, réinitialisation | `SaveLibrarySearchTest#filtresDeCategorieEtDeQualiteEtLeursFacettes`, `SaveLibrarySearchTest#filtreParCodeApresLaFacetteDesTypes`, `SaveLibrarySearchTest#filtreDesObjetsEtheres`, `SaveLibrarySearchTest#filtreDuNombreMinimalDeSockets` | `components/ItemsView.test.ts › recherche › filtres › une pastille de type filtre par catégorie ; les charmes proposent leurs tailles`, `… › filtres › « Reset filters » remet tous les filtres à zéro, sauf le tri`, `… › filtres › filtre les éthérés, le nombre de châsses, le propriétaire, et trie` | `api/*/items-category-char.json`, `api/*/items-category-char-code.json`, `api/*/items-ethereal.json`, `api/*/items-min-sockets-4.json` | 4 |
| EF-RECH-04 | tri et pagination | `SaveLibrarySearchTest#triParProprietaire`, `SaveLibrarySearchTest#triParQualite`, `SaveLibrarySearchTest#triParNiveauRequisDecroissant`, `SaveLibrarySearchTest#taillesDePageBornees` | `components/ItemsView.test.ts › recherche › pages suivantes › « Show more » charge la page suivante et l'ajoute à la liste` | `api/*/items-sort-owner.json`, `api/*/items-sort-quality.json`, `api/*/items-sort-level.json`, `api/*/items-page1-size10.json` | 4 |
| EF-RECH-05 | exemplaires regroupés en bandeau | `SaveLibrarySearchTest#rechercheTexteEtExemplairesRegroupes`, `SaveLibrarySearchTest#exemplairesDUnUniqueTriesParProprietaire` | `components/ItemsView.test.ts › recherche › exemplaires regroupés › un bandeau résume le groupe : nom, type de base commun, qualité, nombre et propriétaires`, `… › un clic déplie le groupe et sélectionne le premier exemplaire ; un second clic le replie` | `api/*/items-q-shako.json` | 4 |
| EF-RECH-06 | ↑ / ↓ et aperçu | — | `components/ItemsView.test.ts › recherche › clavier › la flèche bas part du premier objet et s'arrête au dernier ; les autres touches sont ignorées`, `components/ItemsView.test.ts › recherche › aperçu › un clic sélectionne l'objet et affiche sa fiche, son propriétaire et son emplacement` | — | front |

## 4.7 Navigation entre vues

| Exigence | Résumé | Tests backend | Tests front | Golden | Étape |
|---|---|---|---|---|---|
| EF-NAV-01 | nom de personnage ou de coffre = lien vers la fiche | — | `components/OwnerLink.test.ts › lien vers le propriétaire › affiche le nom du personnage et ouvre sa fiche au clic, sur l'objet choisi`, `store.test.ts › navigation et apparence › ouvre la fiche du bon propriétaire`, `App.test.ts › onglets › revient à l'onglet Characters pour ouvrir une fiche demandée ailleurs`, `components/CharactersView.test.ts › onglet Characters › navigation depuis un autre écran › ouvre la fiche d'un personnage dans son dossier, filtres effacés, sur l'objet demandé` | — | front |
| EF-NAV-02 | lien depuis un objet : sélection, groupe déplié, onglet | — | `components/CharacterDetail.test.ts › fiche du personnage › objet demandé par un autre écran › sélectionne l’objet, déplie son groupe, efface le filtre et l’amène à l’écran`, `components/StashDetail.test.ts › fiche du coffre partagé › objet demandé par un autre écran › ouvre son onglet, le sélectionne, efface le filtre et l'amène à l'écran`, `components/SetPanel.test.ts › objets d'un set › ouvre la fiche du propriétaire sur l'objet choisi` | — | front |

## 4.8 Archivage des personnages

| Exigence | Résumé | Tests backend | Tests front | Golden | Étape |
|---|---|---|---|---|---|
| EF-ARC-01 | créer, renommer, supprimer un dossier vide | `ArchiveServiceTest#createsRenamesAndDeletesFolders`, `ArchiveServiceTest#aCaseOnlyRenameGoesThroughATemporaryName`, `ApiControllerTest#foldersAreCreatedRenamedAndDeleted` | `components/FolderSidebar.test.ts › barre latérale des dossiers › crée un dossier et le sélectionne`, `components/FolderSidebar.test.ts › renommer un dossier › propose l'ancien nom, renomme, l'annonce et suit le dossier sélectionné`, `components/FolderSidebar.test.ts › supprimer un dossier › demande confirmation, supprime, l’annonce et revient aux personnages actifs` | `api/*/error-folder-delete-not-empty.json`, `api/*/error-folder-create-exists.json`, `api/*/error-folder-rename-unknown.json` | 5, 6 |
| EF-ARC-02 | déplacer par glisser-déposer ou menu, remettre en jeu | `ArchiveServiceTest#movesAllFilesOfACharacterIntoANewFolder`, `ArchiveServiceTest#movesBackToActiveCharacters`, `ArchiveServiceTest#refusesMissingTargetUnlessAskedToCreateIt`, `ApiControllerTest#moveIntoAMissingFolderNeedsCreateTarget` | `components/FolderSidebar.test.ts › glisser-déposer des personnages › signale le dossier survolé et y archive les personnages déposés`, `components/MoveMenu.test.ts › menu de déplacement › crée un nouveau dossier puis y déplace les personnages`, `components/MoveMenu.test.ts › menu de déplacement › restaure vers les personnages actifs`, `dialogs.test.ts › déplacement de personnages › archive les personnages qui ne sont pas déjà dans le dossier, puis l'annonce` | `api/*/error-move-unknown-target.json`, `api/*/error-move-no-character.json` | 5 |
| RG-ARC-01 | tous les fichiers du personnage, `.fltr` en place | `ArchiveServiceTest#movesAllFilesOfACharacterIntoANewFolder`, `SaveFilesTest#characterFilesMatchNameCaseInsensitivelyAndKnownExtensions` | — | — | 5 |
| RG-ARC-02 | aucun écrasement, conflit = rien ne bouge | `ArchiveServiceTest#conflictMovesNothingAtAll`, `ArchiveServiceTest#refusesAnActiveHomonym`, `ArchiveServiceTest#renameRefusesAnExistingTargetAndTheRunningGame` | — | `api/*/error-move-file-exists.json` | 5 |
| RG-ARC-03 | vérifications d'abord, retour arrière | `ArchiveServiceTest#anInterruptedMovePutsTheCharacterFilesBack`, `ArchiveServiceTest#aFailedRollbackLeavesTheFileWhereItIs`, `ArchiveServiceTest#refusesACharacterWithoutItsSaveFile` | — | — | 5 |
| RG-ARC-04 | refus si `D2R.exe` tourne, forçage proposé | `ArchiveServiceTest#refusesWhileTheGameIsRunningUnlessForced`, `ApiControllerTest#moveWhileTheGameRunsNeedsForce`, `ApiControllerTest#renamingWhileTheGameRunsNeedsForce` | `dialogs.test.ts › déplacement de personnages › pendant que le jeu tourne › prévient, puis force le déplacement si on le confirme` | — | 5 |
| RG-ARC-05 | noms compatibles Windows | `ArchiveServiceTest#refusesInvalidFolderNames`, `SaveFilesTest#folderNameRules` | — | `api/*/error-folder-create-reserved-name.json`, `api/*/error-move-invalid-target.json` | 5 |

## 4.9 Copie des sauvegardes et git

| Exigence | Résumé | Tests backend | Tests front | Golden | Étape |
|---|---|---|---|---|---|
| EF-COP-01 | copie dans `<copies>/AAAAMMJJ`, dossiers cachés exclus | `BackupServiceTest#copiesOnlyNewOrModifiedFiles`, `BackupServiceTest#symbolicLinksAreIgnored` | `components/BackupView.test.ts › onglet Sauvegardes › montre l'exemple du dossier du jour avec le séparateur du chemin saisi` | — | 5 |
| EF-COP-02 | déclencheurs (démarrage, jeu, quotidien), manuel toujours | `BackupSchedulerTest#demarrage_copieSurUnThreadDeLOrdonnanceurEtProgrammeLaQuotidienne`, `BackupSchedulerTest#jeu_lancementPuisIntervallePuisFermeture`, `BackupSchedulerTest#quotidienne_copieALHeureDiteEtProchaineDateRecalculee`, `ApiControllerTest#aManualBackupCopiesTheSavesAndIsRecorded` | `components/BackupView.test.ts › onglet Sauvegardes › annonce la copie automatique désactivée, faute de case cochée ou de dossier` | `api/*/error-backup-daily-time.json`, `api/*/error-backup-interval-out-of-range.json` | 5 |
| EF-COP-03 | prochaine copie, historique paginé et dépliable | `ApiControllerTest#anActiveBackupGivesTheNextDailyCopy`, `ApiControllerTest#anInactiveBackupHasNoNextCopy`, `ApiControllerTest#backupHistoryIsPagedAndBounded`, `BackupRunTest#finishRetientLesCompteursEtLesNoms` | `components/BackupView.test.ts › onglet Sauvegardes › montre le titre, les réglages reçus et les prochaines copies, en anglais`, `components/BackupView.test.ts › historique des copies › résume chaque copie : date, déclencheur, dossier, résultat, git et durée`, `… › détaille une copie dépliable : fichiers copiés, erreur et message git` | `api/*/backup.json`, `api/*/backup-runs.json` | 5, 6 |
| RG-COP-01 | copie des seuls fichiers nouveaux ou modifiés, date gardée | `BackupServiceTest#copiesOnlyNewOrModifiedFiles`, `BackupServiceTest#modificationDateToleranceIsUnderOneSecond` | — | — | 5 |
| RG-COP-02 | rien n'est jamais supprimé | `BackupServiceTest#copiesOnlyNewOrModifiedFiles` | — | — | 5 |
| RG-COP-03 | fichier temporaire puis renommage, échec noté | `BackupServiceTest#failedPlainMoveRemovesTemporaryFile`, `BackupServiceTest#fallsBackToPlainMoveWhenAtomicMoveIsNotSupported`, `BackupServiceTest#failedCopiesAreCountedWithFirstErrorOnly`, `BackupServiceTest#unreadableFolderIsCountedAsFailure` | — | — | 5 |
| RG-COP-04 | dossier absolu hors des sauvegardes, pas de chevauchement | `BackupServiceTest#rejectsTargetInsideSaves`, `BackupServiceTest#targetInsideSavesIsRecordedAndGitStillRuns`, `AppSettingsTest#backupFolderValidation`, `BackupServiceTest#runningStateAndLastRun` | — | `api/*/error-backup-dir-inside-saves.json`, `api/*/error-backup-relative-dir.json`, `api/*/error-backup-enabled-without-dir.json`, `api/*/error-backup-run-without-dir.json` | 5 (**partielle**) |
| EF-GIT-01 | commit du seul dossier, push si branche distante, retenté | `GitSyncTest#commitsOnlyTheSavesFolderAndPushes`, `GitSyncTest#withoutUpstreamTheCommitIsNotPushed`, `GitSyncTest#commitsLeftByAFailedPushArePushed`, `AppSettingsTest#backupStates` | — | — | 5 |
| EF-GIT-02 | dépôt détecté, git introuvable, case git | `GitSyncTest#detectsTheBranchAndItsUpstream`, `GitSyncTest#reportsFoldersOutsideARepository`, `GitSyncTest#gitNotFound`, `GitSyncTest#theDetectionIsCachedThirtySecondsPerFolder` | `components/BackupView.test.ts › ligne du dépôt git › dépôt utilisable : en vert, avec la branche et la branche distante`, `… › git introuvable : message en rouge (erreur)`, `components/BackupView.test.ts › case git › est grisée sans dépôt tant que git est décoché` | `api/*/backup.json` (`gitRepo`) | 5 |
| EF-GIT-03 | message paramétrable, clé SSH | `GitSyncTest#buildsTheCommitMessage`, `GitSyncTest#pushesWithTheConfiguredSshKey`, `AppSettingsTest#gitMessageRules`, `AppSettingsTest#theSshKeyIsKeptUnlessChanged` | `components/BackupView.test.ts › message de commit › montre l'exemple du message à la date du jour, ou du message par défaut si le champ est vide`, `… › « Default message » est un bouton encadré (pas « ghost ») qui remet le message par défaut`, `components/BackupView.test.ts › clé SSH du push › Enregistrer envoie la clé modifiée` | `api/*/error-backup-git-message-multiline.json` | 5 |
| RG-GIT-01 | résultat git, erreur en notification | `GitSyncTest#nothingToCommitNorToPush`, `GitSyncTest#commitsAndPushes`, `GitSyncTest#aMissingSshKeyIsAnErrorWithoutRunningGit`, `BackupServiceTest#gitResultIsRecordedAndLogged` | `components/BackupView.test.ts › copie immédiate › affiche aussi en toast une erreur git` | — | 5 |

## 4.10 Réglages et état

| Exigence | Résumé | Tests backend | Tests front | Golden | Étape |
|---|---|---|---|---|---|
| EF-REG-01 | dialogue ⚙, onglets Scans et Sauvegardes | `AppSettingsTest#updateValidatesBeforeChangingAnything`, `AppSettingsTest#updateAcceptsTheLimits`, `ApiControllerTest#updatedSettingsAreReturned` | `components/SettingsDialog.test.ts › réglages › enregistre les réglages saisis, motif sans espaces autour, puis recharge et ferme`, `… › signale un motif de mules invalide et refuse de l'enregistrer`, `components/ScansView.test.ts › réglages et scan immédiat › enregistre les réglages, reprend les valeurs du serveur et l’annonce`, `components/BackupView.test.ts › enregistrement des réglages › envoie le formulaire, reprend les valeurs du serveur et l’annonce` | `api/*/settings.json`, `api/*/error-settings-malformed-json.json` | 5, 6 |
| EF-REG-02 | appliqué sans redémarrage, écrit dans `settings.json` | `AppSettingsTest#writesOneKeyPerLineWithEscapedNonAscii`, `AppSettingsTest#savedSettingsAreReloaded`, `ApiControllerTest#stoppingTheScheduledScanForgetsTheNextOne`, `ScanSchedulerTest#periodique_reprogrammerAnnuleLaPlanificationPrecedente` | — | — | 5 |
| RG-REG-01 | `settings.json` > environnement > défauts ; détection du dossier | `AppSettingsTest#defaults`, `AppSettingsTest#configuredSavesDirWinsOverTheSavedOne`, `AppSettingsTest#invalidConfiguredValuesFallBackToDefaults`, `AppSettingsTest#detectsTheFirstWindowsUserWithSavesUnderWsl` | — | — | 5 |
| RG-REG-02 | chemin Windows sous WSL, texte saisi gardé | `AppSettingsTest#windowsPathsBecomeWslMountsOutsideWindows`, `AppSettingsTest#windowsPathsStayAsTheyAreOnWindows`, `BackupServiceTest#windowsPathUnderWsl` | — | — | 5 (**partielle**) |
| EF-ETAT-01 | « Game running », ⟳, bannières | `ApiControllerTest#statusAndBackupTellWhetherTheGameRuns`, `ApiControllerTest#statusGivesTheNextScheduledScan` | `App.test.ts › en-tête › signale que le jeu est lancé`, `App.test.ts › bulle du bouton de relecture › indique la date du prochain scan automatique`, `App.test.ts › bandeaux et réglages › signale que le backend ne répond pas`, `… › signale un dossier de sauvegardes introuvable et propose d'en changer` | `api/*/status.json` | 5, 6 |

## 4.11 Langues

| Exigence | Résumé | Tests backend | Tests front | Golden | Étape |
|---|---|---|---|---|---|
| EF-LANG-01 | langue de l'interface et langue des objets | `AppSettingsTest#defaults`, `AppSettingsTest#updateChangesTheCurrentLanguage`, `SaveLibraryTest#emplacementsDesObjetsDuPersonnageEnFrancais`, `StringTableTest#frenchTextWhenTranslated` | `i18n.test.ts › langue de l'interface › suit le réglage du backend`, `i18n.test.ts › langue des objets › suit son propre réglage, l'anglais par défaut`, `i18n.test.ts › traductions › décrit les objets dans la langue des objets, pas dans celle de l'interface` | `describe/en/*.json`, `describe/fr/*.json`, `api/en/*`, `api/fr/*` | 3, 4 |
| RG-LANG-01 | dossier ou langue changés : nouveau scan, base réécrite | `SaveLibraryTest#changerUneLangueRendLInstantanePerime`, `SaveLibraryTest#changerDeDossierRendLInstantanePerime`, `ScanStoreTest#anotherItemLanguageRewritesEverything`, `ScanStoreTest#anotherSavesFolderRewritesEverything` | — | — | 4, 5 |

## 4.12 Historique en base de données

| Exigence | Résumé | Tests backend | Tests front | Golden | Étape |
|---|---|---|---|---|---|
| EF-BD-01 | chaque scan recopié en base, tous les objets | `ScanStoreTest#everyItemIsWrittenIncludingUnlistedAndSocketedOnes`, `ScanStoreTest#charactersKeepTheirRawReading`, `ScanStoreTest#sharedStashIsWrittenWithItsTabs`, `ScanStoreTest#itemsKeepTheirDescriptionAndRawReading` | — | — | 5 (**partielle**) |
| RG-BD-01 | réécriture des seuls fichiers changés, ou de tout | `ScanStoreTest#onlyNewModifiedAndRemovedFilesAreWritten`, `ScanStoreTest#unchangedScanWritesNothing`, `ScanStoreTest#anotherApplicationVersionRewritesEverything`, `ScanStoreTest#anotherInterfaceLanguageRewritesEverything` | — | — | 5 |
| RG-BD-02 | 2 000 derniers scans sans changement | `ScanStoreTest#historyKeepsTheLast2000ScansAndEveryScanThatWrote`, `ScanStoreTest#historyIsNotTrimmedBefore2000Scans` | — | — | 5 |
| EF-BD-02 | console H2 désactivable, désactivée par défaut | — | — | — | — (**abandonnée**) |

## 5. Interface (sans identifiant)

Le § 5 de la spécification n'a pas d'identifiant, mais ses règles sont vérifiées :
- historiques paginés à 20, 50 ou 100 lignes, taille mémorisée : `components/HistoryPager.test.ts › pagination d'un historique › propose 20, 50 ou 100 lignes par page et demande la taille choisie`, `components/ScansView.test.ts › pagination de l'historique › reprend la taille de page mémorisée, ou 20 si elle est illisible` ; côté backend `ApiControllerTest#scanHistoryPagesAreBounded` (golden `api/*/scans-page-negative-size500.json`, `api/*/backup-runs-page1-size0.json`) ;
- rafraîchissement toutes les 5 s, onglet affiché : `components/ScansView.test.ts › rafraîchissement de l'historique › s'arrête quand l'onglet est caché et reprend aussitôt quand il revient`, `components/BackupView.test.ts › rafraîchissement › relit l'état et l'historique toutes les 5 s sans toucher au formulaire, et s'arrête au démontage` ;
- erreurs de l'API dans la langue de l'interface : `ApiExceptionHandlerTest`, `api.test.ts › erreurs › reprend le code et le message de l'erreur renvoyée par le backend`, golden `api/*/error-*.json` (étape 6).

## 6. Exigences non fonctionnelles

| Exigence | Résumé | Tests backend | Tests front | Golden | Étape |
|---|---|---|---|---|---|
| ENF-01 | jamais de modification du contenu d'une sauvegarde | `ArchiveServiceTest#movesAllFilesOfACharacterIntoANewFolder`, `BackupServiceTest#copiesOnlyNewOrModifiedFiles`, `GitSyncTest#commitsTheFilesAsTheyAreEvenWithAutocrlf` | — | — | 5 (**partielle**) |
| ENF-02 | écoute sur `127.0.0.1` seulement | — | — | — | 6 (**non couverte**) |
| ENF-03 | 2 à 4 s pendant une partie, scan sans changement sans relecture | `SaveLibraryTest#relectureSiChangeRienSansChangement`, `ParseCacheTest#countsHitsAndReads`, `ScanSchedulerTest#continu_verificationALEcheanceDuDelai`, `GameProcessTest#resultatRepris3SecondesSansRelancerTasklist` | `App.test.ts › suivi du statut › toutes les 2 s pendant que le jeu tourne` | — | 4, 5, 7 (**partielle**) |
| ENF-04 | échecs isolés et historisés | `SaveLibraryTest#unEcouteurEnErreurNeBloqueNiLeScanNiLesAutres`, `ScanSchedulerTest#continu_echecJournaliseSansInterrompre`, `BackupSchedulerTest#jeu_echecDeLaCopieLogueSansInterrompre`, `ScanStoreTest#unreadableCharacterIsWrittenWithItsError` | — | — | 4, 5 |
| ENF-05 | service relancé, réglages gardés, désinstallation | — | — | — | 8 (**non couverte**) |
| ENF-06 | clavier, listes déroulantes, contraste 5,7:1 | — | `components/SizeSelect.test.ts › choix de la taille cherchée sur les mules › parcourt la liste au clavier, sans en sortir, et choisit avec Entrée`, `components/CharacterDetail.test.ts › navigation au clavier dans la liste des objets › ↓ sélectionne le premier objet, puis le suivant en sautant le groupe replié`, `components/DialogHost.test.ts › boîte de dialogue › annule avec la touche Échap ailleurs dans la boîte` | — | front (**partielle**) |
| ENF-07 | 100 % lignes et branches, mutations | `CoverageLedgerTest#everyClassIsFullyCoveredOrListedInTheLedger`, `PitSurvivorLedgerTest#everySurvivingMutantIsJustified`, `LedgerTest` | barrière de `npm run test:coverage` (`coverage-ledger.txt`) | — | 1 (barrières) |
| ENF-08 | 89 personnages et 3 412 objets sans erreur | `RealSavesTest#parsesAllRealSaves` (hors `mvn test`), `GoldenFilesTest#noStaleGoldenFile` | — | `parse/*.json` | 2, 7 (**partielle**) |

ENF-07 relève de l'étape 1 du plan (barrières du squelette Rust), avant les étapes 2 à 9.

## Exigences sans test

### Non couvertes

| Exigence | Pourquoi aucun test | Proposition |
|---|---|---|
| ENF-02 | l'adresse vient d'`application.properties` (`server.address=127.0.0.1`) ; aucun test ne vérifie que le serveur refuse une autre interface | test Rust à l'étape 6 : l'adresse d'écoute par défaut est `127.0.0.1` (test de la configuration de `d2r-server`, sans réseau) |
| ENF-05 | relève du setup Windows (WinSW, Inno Setup), hors des tests | vérification manuelle à l'étape 8 (réinstallation avec réglages, désinstallation avec et sans données) ; le redémarrage après plantage disparaît avec le lancement à l'ouverture de session (décision 7) ; un test Rust peut vérifier la reprise des clés de `settings.json` |

### Abandonnées

| Exigence | Pourquoi | Décision |
|---|---|---|
| EF-BD-02 | la console H2 est une propriété Spring (`spring.h2.console.enabled=${D2R_H2_CONSOLE:false}`), sans test ; le Rust n'a plus de base (décision 3, 2026-12-09) | abandonnée pour le Rust (décision de l'utilisateur, 2026-12-08), sans objet depuis l'abandon de la base ; rien à tester ni à transposer |

### Partiellement couvertes

| Exigence | Ce qui n'est pas vérifié | Proposition |
|---|---|---|
| RG-COP-04 | « deux copies ne se chevauchent jamais » : seul l'état `isRunning` est testé, pas deux copies simultanées | test Rust à l'étape 5 : deux copies lancées ensemble, la seconde attend ou est refusée |
| RG-REG-02 | « le réglage garde le texte saisi » : la conversion est testée, pas la valeur relue après enregistrement d'un chemin `F:\…` | test Rust à l'étape 5 : un chemin Windows enregistré est relu tel quel, et utilisé converti |
| EF-BD-01 | PostgreSQL, MariaDB / MySQL et SQL Server ne sont pas testés (la spécification le dit) | abandonnée pour le Rust (décision de l'utilisateur, 2026-12-09) : plus de base, la recopie des scans n'étant relue nulle part ; seuls les historiques des scans et des copies sont gardés, dans `history/` (§ 6 du plan, RG-BD-02) |
| ENF-01 | aucun test ne compare les octets des sauvegardes avant et après un scan, un archivage ou une copie | test Rust à l'étape 5 : empreinte de chaque fichier des sauvegardes identique après scan, déplacement et copie |
| ENF-03 | le délai de 2 à 4 s n'est pas mesuré (les intervalles le sont) | mesure à l'étape 7, pendant le fonctionnement en parallèle |
| ENF-06 | le contraste de `.error-text` (5,7:1) n'est vérifié par aucun test | test front facultatif sur les couleurs de `style.css`, ou vérification manuelle ; rien à faire côté Rust |
| ENF-08 | `RealSavesTest` est exclu par défaut (il lit les vraies sauvegardes) ; la barrière ne lit que les 8 sauvegardes de référence | comparaison Java / Rust sur une copie des vraies sauvegardes à l'étape 7 |

## Synthèse

| Statut | Nombre |
|---|---|
| Exigences de la spécification | 74 |
| Couvertes | 64 |
| Partiellement couvertes | 7 (RG-COP-04, RG-REG-02, EF-BD-01, ENF-01, ENF-03, ENF-06, ENF-08) |
| Non couvertes | 2 (ENF-02, ENF-05) |
| Abandonnées | 1 (EF-BD-02) |

Sur les 64 couvertes, 12 ne le sont que par des tests front, car elles relèvent du front seul (navigation, sélection, clavier, place libre affichée, icônes) : EF-PERS-02, EF-PERS-04, EF-PERS-06, EF-PERS-07, EF-MULE-03, EF-MULE-04, EF-COF-04, EF-OBJ-03, EF-OBJ-04, EF-RECH-06, EF-NAV-01, EF-NAV-02. Elles n'ont rien à transposer en Rust, mais leurs données viennent des golden de l'API.
