# Pistes d'amélioration

Liste des évolutions envisagées (établie le 2026-12-08). Coche une case quand la piste est livrée, et retire-la à la release suivante (elle passe alors dans l'historique des versions du [README](../../README.md)).

## Fonctionnalités

- [ ] **Restaurer depuis une copie** : parcourir une copie datée (`AAAAMMJJ`), voir ses personnages et objets, restaurer un personnage avec le déplacement sécurisé de l'archivage (rien d'écrasé, retour arrière en cas d'erreur).
- [ ] **Historique d'un objet ou d'un personnage** à partir de la base (un enregistrement par scan) : où était cet objet hier, quand un objet a été gagné ou perdu, évolution de l'or au fil des scans.
- [ ] **Nettoyage paramétrable des historiques** (idée de l'utilisateur, 2026-12-09) : purge des historiques des scans et des copies (`history/scans.json`, `history/backups.json` du backend Rust, voir le [plan de migration](../migration/plan-migration.md), § 6) selon des réglages modifiables dans l'interface, par exemple une durée de conservation ou un nombre d'entrées par historique, à la place des bornes fixes d'aujourd'hui (RG-BD-02 pour les scans, `HISTORY` pour les copies). Réglages exacts et valeurs par défaut à décider avec l'utilisateur.
- [ ] **Comparer deux états** (deux copies ou deux scans) : objets apparus, disparus ou déplacés (vérifier un échange entre mules).
- [ ] **Bonus des gemmes et runes serties** ajoutés aux propriétés de l'objet parent (limite actuelle, voir [business-rules.md](business-rules.md)).
- [ ] **Niveau requis** tenant compte des affixes magiques et rares (limite actuelle).
- [ ] **Suivi de collection** (« Holy Grail ») : uniques et sets possédés / manquants, pourcentage.
- [ ] **Copie d'objets entre personnages** (et coffres partagés). On copie un ou plusieurs objets d'un personnage vers un autre, de deux façons :
  - **directement**, quand la source et la destination sont toutes deux affichées ;
  - **par un tampon interne** à l'application, facultatif : il garde les objets le temps de changer de personnage (ou d'en copier plusieurs à la suite), puis on les dépose.

  Interface à concevoir (proposition à valider avant tout développement) :
  - **double vue** : deux personnages côte à côte (source à gauche, destination à droite), avec leurs grilles (inventaire, coffre personnel, cube, onglets du coffre partagé). On glisse-dépose un objet d'une grille à l'autre, comme l'archivage glisse un personnage ;
  - **sélection** : clic sur un objet, Ctrl / Maj + clic pour plusieurs. Actions **Copier vers…** (choix du personnage et de l'emplacement) et **Mettre dans le tampon** ; aussi depuis l'onglet Objets (résultat de recherche) ;
  - **tampon** : un panneau repliable, visible sur toutes les vues, avec le nombre d'objets et leurs icônes. On les dépose par glisser-déposer ou par **Tout déposer** dans une grille choisie, et on les vide un par un ou tous ;
  - **dépôt** : la grille de destination montre en direct les cases libres et l'emplacement prévu (vert : la place est libre, rouge : il n'y a pas la place). Le placement automatique est proposé dans la première place libre ;
  - **aperçu avant écriture** : la liste des objets, la destination et les fichiers réécrits ; on confirme, puis un toast donne le résultat. L'action est refusée si D2R tourne (même règle que l'archivage, avec la même option pour forcer).

  À prévoir côté technique :
  - **copie fidèle** : les octets bruts de chaque objet, avec ses châsses, ses propriétés et ses objets sertis. **On ne modifie jamais l'objet copié**, identifiant unique compris : aucun octet n'est régénéré ni réécrit, seule la position (emplacement, colonne, ligne) change. Il faut vérifier sur une copie de test (jamais sur les vraies sauvegardes) que le jeu charge deux objets de même identifiant. S'il les refuse, on en parle à l'utilisateur avant de toucher à quoi que ce soit ;
  - **place libre** : vérifiée côté backend (taille d'inventaire de `DescribedItem`, cases occupées, potions comprises) ;
  - **écriture** : le `.d2s` / `.d2i` modifié est écrit par fichier temporaire puis renommage, après une copie de sécurité, avec retour arrière en cas d'erreur ;
  - **tampon** : il survit à un redémarrage (en base ou dans un fichier à côté de `settings.json`) ;
  - **premier écrivain binaire** : c'est la première fonctionnalité qui modifierait le contenu des sauvegardes, alors que l'archivage ne fait que déplacer des fichiers. Il faut un écrivain testé dans les deux sens (lecture, écriture, relecture identique), et PIT sur ce code. Avec la migration vers Rust, cet écrivain ira dans la bibliothèque `d2r-save`, dont l'écriture est déjà conçue (voir le [plan de migration](../migration/plan-migration.md), § 2 bis).
- [ ] **Export CSV / JSON** du résultat d'une recherche d'objets.
- [ ] **Langues reprises du jeu** : en option, suivre les réglages de langue de D2R au lieu de les choisir dans l'application. La langue du texte du jeu donne la langue des objets (`itemLanguage`), et la langue des dialogues (voix) donne la langue de l'interface (`language`) ([EF-LANG-01](specification-fonctionnelle.md#411-langues)). Une langue du jeu que l'application ne propose pas (aujourd'hui en / fr) donne l'anglais (décision de l'utilisateur, 2026-12-08). Reste à trouver où le jeu enregistre ces réglages.

## Interface

- [ ] **Revue d'ergonomie du front Vue**, avant l'étape 9 éventuelle de la migration (client lourd Tauri) : parcours, lisibilité, cohérence des vues, avec le skill `frontend-design` (idée de l'utilisateur, 2026-12-08). Les constats deviennent des pistes à valider une à une avant tout développement.
- [ ] Fiche d'un personnage joué : la liste des objets tombe à ~0 px de haut sur une fenêtre de 900 px ; lui donner une hauteur minimale.
- [ ] En-tête : le titre « D2R Save Manager » passe sur deux lignes quand la fenêtre est étroite (~1000 px).
- [ ] Icône : variante simplifiée pour 16 / 32 px (onglet du navigateur) ; `.ico` pour le setup Windows et le service.

## Qualité et technique

- [x] Finir la dette de couverture (état courant : [testing.md](../developpement/testing.md)) : backend (`D2rSaveManagerApplication`, par le test de démarrage Spring ci-dessous).
- [ ] Étendre les mutations PIT à `persistence/`, `SaveLibrary` et `ItemDescriber` (décision ouverte, voir [testing.md](../developpement/testing.md)) ; ajouter Stryker (mutations) au front.
- [x] Test de démarrage Spring (beans, Hibernate) pour détecter les ruptures lors des montées de version de Java / Spring / Hibernate (écart à la règle « pas de Spring dans les tests », accepté le 2026-12-08 : `D2rSaveManagerApplicationTest`).
- [ ] Tester `start.cmd` sous Windows natif (jamais testé d'après le README).

## Documentation

- [ ] **Documentation en anglais** en plus du français, pour toute la documentation : `README.md`, `doc/` (tous les sous-dossiers, `openapi.yaml` compris) et `llm.md`. Le français reste la langue de référence. Organisation à décider (fichiers `*.en.md` à côté des originaux, ou arborescence `doc/en/`), ainsi que la règle qui garde les deux versions à jour à chaque tâche.

## Projet

- [x] **Licence du projet** : **Apache-2.0** (décision de l'utilisateur, 2026-12-08). Fait :
  - un fichier `LICENSE` à la racine ;
  - le champ de licence dans `pom.xml`, `frontend/package.json` et le `Cargo.toml` de l'espace de travail `rust/` ;
  - une mention dans le README et dans les installeurs ;
  - une vérification de la compatibilité avec les licences déjà livrées : données du jeu sous MIT (`LICENSE-D2ItemToolkit.txt`, `LICENSE-d2s-rs.txt`, gardées avec les données), dépendances sous licences permissives (`cargo deny` : MIT et Apache-2.0, puis Unicode-3.0, Zlib, ISC, BSD-3-Clause et CDLA-Permissive-2.0, autorisées le 2026-12-09), MinGit (GPLv2) livré à part dans `{app}\git` avec sa licence.

## Plateforme (engagée)

- [ ] **Application Windows native, une seule livraison.** Il s'agit de récrire le backend dans un langage plus proche de Windows que Java, de ne livrer qu'une version Windows et de supprimer la partie Linux : `installer/linux/`, l'image Podman, Quadlet et `doc/installation/linux-podman.md`. Décision prise le 2026-12-08 : **Rust**, puis un client lourd Tauri en option (§ 7 du plan). Plan détaillé : [plan-migration.md](../migration/plan-migration.md). La partie Linux est déjà supprimée sur la branche `migration-langage` (2026-12-08).
  Avancement de la migration vers Rust (branche `migration-langage`) :
  - [x] étape 0 : référence figée en Java (golden, contrat OpenAPI, correspondance exigences → tests) ;
  - [x] étape 1 : squelette Cargo et barrières (`cargo xtask verify`), CI Windows ;
  - [x] étape 2 : bibliothèque de lecture `d2r-save`, tables du jeu ;
  - [x] étape 3 : description des objets ;
  - [ ] étape 4 : bibliothèque et recherche ;
  - [ ] étape 5 : écritures et système ;
  - [ ] étape 6 : API HTTP ;
  - [ ] étape 7 : fonctionnement en parallèle ;
  - [ ] étape 8 : bascule et livraison Windows ;
  - [ ] étape 9 (éventuelle) : client lourd Tauri.
  - **Langage retenu** : **Rust + Tauri** (un seul exécutable léger, sans Java embarqué ; le front Vue est gardé dans une fenêtre native WebView2). C# / .NET a été écarté (interface Vue à refaire ou gardée dans une WebView2).
  - **Client lourd et zone de notification**, interface à concevoir :
    - une fenêtre native à la place du navigateur ;
    - une icône dans la zone de notification avec un menu : ouvrir l'application, copier maintenant, rescanner, état (jeu lancé, dernière copie), quitter ;
    - des notifications Windows (copie faite ou en échec, jeu détecté) ;
    - un lancement au démarrage de session à la place du service Windows (le compte de l'utilisateur a ses clés SSH et son dossier « Saved Games », ce qui évite les limites du compte système) ;
    - une seule instance active.
  - **Points évalués avant la décision**, tous tranchés dans le plan (§ 6 et § 7) :
    - la couverture fonctionnelle : la [spécification fonctionnelle](specification-fonctionnelle.md) sert de liste de contrôle, chaque exigence `EF-` / `RG-` / `ENF-` devant être reprise ou abandonnée explicitement ;
    - le coût de réécriture : parseurs `.d2s` / `.d2i` et Huffman, description des objets, données du jeu, base, copie et git ;
    - la reprise des tests et des barrières : couverture à 100 % et mutations (par exemple `cargo-mutants` pour Rust, Stryker.NET pour C#) ;
    - la migration des réglages (`settings.json`), de la base H2 et du cache ;
    - le devenir de l'API REST, gardée ou remplacée par des appels internes ;
    - la signature de l'exécutable ;
    - la fin de l'usage sous WSL / Linux.
