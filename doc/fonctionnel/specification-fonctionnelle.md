# Spécification fonctionnelle

[← Index](../../llm.md)

> Ce que fait D2R Save Manager, vu de l'utilisateur, établi à partir du code et de la documentation de la version 0.17 (2026-12-08). Le comment (classes, formats binaires, tests) est dans les autres documents de [doc/](../../llm.md). Chaque exigence porte un identifiant (`EF-…` fonctionnelle, `RG-…` règle de gestion, `ENF-…` non fonctionnelle) pour pouvoir y renvoyer, par exemple depuis une réécriture (voir [roadmap.md](roadmap.md), « Plateforme »).

## 1. Objet et périmètre

D2R Save Manager est un gestionnaire **local** des sauvegardes de *Diablo II: Resurrected* (D2R). Il permet de :
- consulter les personnages et les coffres partagés, avec leurs objets décrits comme dans le jeu ;
- ranger des personnages dans des dossiers d'archive, invisibles pour le jeu, et les remettre en jeu ;
- rechercher un objet dans toutes les sauvegardes ;
- trouver une mule qui a encore de la place ;
- copier régulièrement les sauvegardes dans des dossiers datés, avec commit et push git en option.

Hors périmètre (version 0.17) : modifier le contenu d'une sauvegarde (objets, statistiques, or), jouer ou communiquer avec le jeu, partager des données en ligne. La copie d'objets entre personnages est une piste de la [roadmap](roadmap.md), pas une fonctionnalité livrée.

## 2. Acteurs et contexte

| Acteur | Rôle |
|---|---|
| Joueur | seul utilisateur : il consulte, range, recherche et règle l'application depuis son navigateur |
| Jeu D2R | écrit les `.d2s` (personnages) et `.d2i` (coffres partagés) ; sa présence (`D2R.exe`) conditionne l'archivage et déclenche scans et copies |
| Planificateurs internes | déclenchent le scan automatique, le scan en continu et les copies |
| Git (facultatif) | versionne et pousse le dossier des sauvegardes après une copie |

Modes de livraison : setup Windows (service, Java embarqué), ou lancement depuis les sources (`start.sh` / `start.cmd`). La livraison Linux (conteneur Podman) a été supprimée le 2026-12-08 (voir le [plan de migration](../migration/plan-migration.md)). L'interface est une application web, servie sur la machine de l'utilisateur.

## 3. Glossaire

| Terme | Définition |
|---|---|
| Dossier des sauvegardes | dossier où D2R lit et écrit ses sauvegardes (`Saved Games/Diablo II Resurrected` par défaut) |
| Personnage actif | personnage dont les fichiers sont à la racine du dossier des sauvegardes : le jeu le voit |
| Dossier d'archive | sous-dossier direct du dossier des sauvegardes, non caché : le jeu ne voit pas les personnages qu'il contient |
| Mule | personnage dont le nom correspond au motif des mules ; il sert au stockage |
| Coffre partagé | fichier `.d2i`, commun aux personnages d'un mode (softcore / hardcore), en onglets |
| Onglet matériaux | onglet du coffre moderne (*Reign of the Warlock*) fait de piles : runes, gemmes, matériaux |
| Scan | lecture des sauvegardes, description des objets, mise à jour de l'index et de la base |
| Copie (backup) | duplication du dossier des sauvegardes dans `<dossier des copies>/AAAAMMJJ` |
| Exemplaires | plusieurs objets du même unique, de la même pièce de set ou du même mot runique |

## 4. Exigences fonctionnelles

### 4.1 Lecture des sauvegardes (scan)

- **EF-SCAN-01** Le système lit tous les `.d2s` et `.d2i` de la racine du dossier des sauvegardes et de ses sous-dossiers directs non cachés.
- **EF-SCAN-02** Formats pris en charge : `.d2s` des versions 97 à 105 (D2R 1.0 à *Reign of the Warlock*), `.d2i` avec onglets normaux et onglet matériaux moderne.
- **EF-SCAN-03** Une sauvegarde illisible n'interrompt pas le scan : elle est signalée (erreur par fichier) et les autres sont lues.
- **EF-SCAN-04** Un scan a lieu au démarrage, puis toutes les N minutes (`scanIntervalMinutes`, 0 à 1 440, 10 par défaut, 0 = désactivé), et à la demande (bouton ⟳ ou « Scanner maintenant »).
- **EF-SCAN-05** Scan en continu : tant que `D2R.exe` tourne, le système vérifie toutes les `liveScanSeconds` secondes (0 à 3 600, 2 par défaut, 0 = désactivé) la date et la taille des sauvegardes, et ne relit que celles qui ont changé. Une sauvegarde écrite par le jeu apparaît dans l'interface en quelques secondes.
- **EF-SCAN-06** Une sauvegarde inchangée (date, taille, fichiers associés) n'est pas relue : elle est reprise d'un cache, qui survit au redémarrage.
- **EF-SCAN-07** Quand un scan détecte un changement, l'interface se recharge d'elle-même (numéro de révision).
- **EF-SCAN-08** Chaque scan est historisé : déclencheur, contenu lu (personnages, coffres, objets), fichiers réécrits en base ou retirés, erreurs, durée, et le détail par fichier (ajouté, modifié, réécrit, retiré, illisible).

### 4.2 Personnages

- **EF-PERS-01** Liste des personnages en cartes : portrait de la classe, nom dans la couleur de la classe, niveau, badges Hardcore (et mort), Ladder, *Reign of the Warlock*, Mule, nombre d'objets.
- **EF-PERS-02** Filtres par classe et par nom ; tri par nom, niveau ou date de dernière partie.
- **EF-PERS-03** Menu de gauche : *Active characters* (avec les vues *Played characters* et *Mules*, et leur nombre), *Shared stash*, puis chaque dossier d'archive. Le menu se replie, et ses choix sont mémorisés dans le navigateur.
- **EF-PERS-04** Sélection multiple (case à cocher, Maj+clic pour une plage, « Tout cocher » sur les cartes affichées, « Tout décocher »).
- **EF-PERS-05** Fiche d'un personnage : portrait, nom, niveau, badges, or porté et or du coffre personnel, puis :
  - un bloc repliable « Layout » qui reproduit la disposition du jeu : poupée d'équipement avec bascule des jeux d'armes I / II, poupée du mercenaire (si le personnage en a un), inventaire 10 × 4, coffre personnel 10 × 10, chaque objet à sa taille et sa position réelles, potions hachurées ;
  - la liste des objets par emplacement (équipement, mercenaire, inventaire, ceinture, cube, coffre, cadavre, golem), en groupes repliables mémorisés (ceinture repliée par défaut, et équipement pour une mule), avec un filtre local ;
  - l'aperçu de l'objet sélectionné (§ 4.5) ;
  - les fichiers associés au personnage.
- **EF-PERS-06** Navigation au clavier dans la fiche : ↑ / ↓ parcourent les objets des groupes dépliés ; la liste défile, l'aperçu et le layout suivent.
- **EF-PERS-07** Une fiche ouverte réduit la liste des cartes à une colonne ; la fermer rend la grille.

### 4.3 Mules et place libre

- **EF-MULE-01** Un personnage est une mule si son nom correspond au motif `muleRegex` (expression régulière insensible à la casse, `^(Mule|Toto)` par défaut). Un motif vide signifie qu'il n'y a aucune mule.
- **EF-MULE-02** La fiche d'une mule masque l'équipement et le mercenaire, et affiche un bandeau de place libre :
  - le nombre de cases libres sur 140 (inventaire sur 40, coffre personnel sur 100) ;
  - le nombre d'objets de chaque taille courante (1×1, 1×2, 1×3, 2×1, 2×2, 2×3, 2×4) qu'on peut encore ranger.
- **EF-MULE-03** Au survol d'une taille, les emplacements comptés sont dessinés dans le layout (vert foncé, en pointillés).
- **EF-MULE-04** Recherche de place : le sélecteur « Place pour » ne garde que les mules du dossier courant où la taille choisie tient encore, des plus libres aux moins libres, avec un badge « N places libres ».
- **RG-MULE-01** Le calcul tient compte de la taille réelle et de la position de chaque objet. Les potions, jamais listées, occupent quand même leurs cases. Chaque taille est comptée seule, par un rangement depuis le coin en haut à gauche.

### 4.4 Coffres partagés

- **EF-COF-01** La vue *Shared stash* liste tous les `.d2i`, y compris ceux des dossiers d'archive (signalés par un badge). Chaque carte donne, en pastilles masquées à zéro : runes, gemmes, matériaux (une pile compte pour sa quantité), uniques, sets, mots runiques et or.
- **EF-COF-02** Le contenu d'un coffre s'affiche :
  - par onglet, numéroté comme dans le jeu, vides compris, avec un filtre par onglet et une recherche ;
  - avec un bloc repliable « Layout » : grilles 10 × 10 des onglets normaux, tous côte à côte ou l'onglet choisi en plus grand ;
  - avec, en en-tête, l'or total du coffre (somme des onglets).
- **EF-COF-03** L'onglet matériaux est présenté en trois onglets :
  - **Runes**, de El à Zod ;
  - **Gems**, par pierre puis par qualité ;
  - **Materials**, par sous-catégorie : clés, organes, essences et jeton, éclats, statues.

  Chaque type d'objet a son icône et sa quantité, chaque sous-catégorie et chaque onglet ont leur total. Les piles vides sont ignorées.
- **EF-COF-04** Changer d'onglet désélectionne l'objet.

### 4.5 Description des objets

- **EF-OBJ-01** Chaque objet est décrit comme dans le jeu, dans la langue des objets :
  - nom selon la qualité : inférieur, normal, supérieur, magique, rare, set, unique, artisanal, trempé (*Reign of the Warlock*), mot runique ;
  - type de base et palier (normal, exceptionnel, élite) ;
  - défense, durabilité, quantité, niveau requis ;
  - propriétés, bonus d'ensemble ;
  - objets sertis (avec les runes d'un mot runique dans l'ordre des châsses), éthéré, nombre de châsses.
- **EF-OBJ-02** Sous la fiche : la taille de l'objet dans l'inventaire, et :
  - pour une pièce de set, un encadré qui liste toutes les pièces du set, le nombre possédé et, pour chaque pièce, ses détenteurs et l'emplacement (archives comprises) ;
  - pour un unique, un encadré qui liste tous ses exemplaires et leurs détenteurs, l'exemplaire courant mis en évidence.
- **EF-OBJ-03** Les objets ont leur image du jeu quand elle existe :
  - pour les charmes, anneaux, amulettes et joyaux, la variante d'image attribuée par le jeu ;
  - pour les uniques et les pièces de set qui n'ont pas l'image de leur base, leur image propre.

  Sinon l'objet a un pictogramme de son type, teinté selon la qualité.
- **EF-OBJ-04** Icônes d'état dans les listes : éthéré, châsses (le survol indique le nombre de châsses remplies), compétences d'un grand charme, résistances, dégâts, vitesses, vol de vie et de mana, vie, mana, or trouvé, chances d'objets magiques… pour les charmes, joyaux, anneaux et amulettes.
- **RG-OBJ-01** Les potions ne sont jamais listées, recherchées ni comptées, nulle part. Leurs cases restent occupées (EF-MULE).

### 4.6 Recherche d'objets (onglet Items)

- **EF-RECH-01** La recherche porte sur tous les objets de toutes les sauvegardes : personnages actifs et archivés, mercenaires, coffres partagés.
- **EF-RECH-02** Recherche plein texte sur le nom, la base, les propriétés, les objets sertis et le propriétaire, dans la langue des objets. Les accents et les majuscules sont ignorés, et un mot trouve les mots qui commencent par lui. Syntaxe :

  | Exemple | Sens |
  |---|---|
  | `fire resist` | les deux termes (ET) |
  | `ber\|jah` | l'un ou l'autre (OU) |
  | `ring -magic` | exclut « magic » |
  | `"faster run/walk"` | expression exacte |
- **EF-RECH-03** Filtres à facettes, avec le nombre d'objets de chaque valeur : qualité, type (avec les sous-filtres Small / Large / Grand Charm), emplacement (tous, actifs, archivés), éthéré, nombre minimal de châsses, propriétaire. Un bouton réinitialise les filtres, et des exemples de recherche sont proposés.
- **EF-RECH-04** Tri par nom, qualité, propriétaire ou niveau requis ; résultats paginés.
- **EF-RECH-05** Les exemplaires d'un même unique, d'une même pièce de set ou d'un même mot runique forment un bandeau (« ×5 copies », premiers propriétaires). Le bandeau se déplie sur chaque exemplaire.
- **EF-RECH-06** Navigation au clavier (↑ / ↓) et aperçu de l'objet sélectionné.

### 4.7 Navigation entre vues

- **EF-NAV-01** Tout nom de personnage ou de coffre est un lien. Il ouvre l'onglet Characters sur le bon dossier, amène la carte à l'écran et ouvre la fiche.
- **EF-NAV-02** Depuis un objet (résultat, aperçu, encadré set / unique), le lien sélectionne aussi l'objet, déplie son emplacement ou ouvre l'onglet du coffre.

### 4.8 Archivage des personnages

- **EF-ARC-01** Créer, renommer et supprimer des dossiers d'archive depuis l'interface. La suppression n'est possible que pour un dossier vide.
- **EF-ARC-02** Déplacer un ou plusieurs personnages vers un dossier d'archive, par glisser-déposer ou par le menu « Déplacer vers… », éventuellement en créant le dossier cible. Les remettre en jeu de la même façon, vers *Active characters*.
- **RG-ARC-01** Un personnage `Nom`, ce sont tous ses fichiers : `Nom.d2s`, `.key`, `.keyo`, `.ctl`, `.ctlo`, `.map`, `.ma0`, `.ma1`… Ils sont déplacés ensemble. Les filtres de butin `.fltr` restent en place.
- **RG-ARC-02** Aucun fichier n'est jamais écrasé : un conflit de nom bloque toute l'opération.
- **RG-ARC-03** Toutes les vérifications ont lieu avant le premier déplacement. En cas d'erreur pendant le déplacement, les fichiers déjà déplacés reprennent leur place.
- **RG-ARC-04** Le déplacement est refusé si `D2R.exe` tourne. L'interface propose alors de forcer.
- **RG-ARC-05** Les noms de dossiers sont validés pour rester compatibles avec Windows.

### 4.9 Copie des sauvegardes (onglet Sauvegardes)

- **EF-COP-01** Le système copie tout le dossier des sauvegardes, archives comprises et dossiers cachés exclus, dans `<dossier des copies>/AAAAMMJJ` (date locale du jour).
- **EF-COP-02** Déclencheurs, seulement si la copie automatique est activée et qu'un dossier est choisi :
  - au démarrage de l'application ;
  - pendant le jeu : au lancement de D2R, toutes les N minutes (30 par défaut, 0 = aucune) et à sa fermeture ;
  - chaque jour à une heure fixe (22:00 par défaut, vide = aucune).

  La copie manuelle (« Copier maintenant ») fonctionne même désactivée.
- **EF-COP-03** L'onglet affiche la prochaine copie (pendant le jeu, quotidienne) ou « désactivée », et l'historique paginé des copies : date, déclencheur, dossier daté (« nouveau dossier »), fichiers copiés et taille, fichiers à jour, échecs, durée, résultat git. Une ligne se déplie sur la liste des fichiers copiés et le message de git.
- **RG-COP-01** Seuls les fichiers absents de la copie, ou dont la taille ou la date diffère (tolérance d'une seconde), sont copiés. La date d'origine est conservée.
- **RG-COP-02** Rien n'est jamais supprimé, ni dans les sauvegardes ni dans les copies.
- **RG-COP-03** Écriture sûre : copie dans un fichier temporaire puis renommage, et aucun fichier tronqué. L'échec d'un fichier est noté sans arrêter les autres.
- **RG-COP-04** Le dossier des copies est absolu et jamais dans le dossier des sauvegardes. C'est refusé à l'enregistrement, puis vérifié à chaque copie. Deux copies ne se chevauchent jamais.
- **EF-GIT-01** Option git, active seulement avec la copie automatique : après chaque copie, même en échec, si le dossier des sauvegardes est dans un dépôt git, ses changements (et seulement les siens) sont commités. Ils sont ensuite poussés si la branche suit une branche distante. Un push en échec est retenté à la copie suivante.
- **EF-GIT-02** L'onglet affiche le dépôt détecté (racine, branche, branche distante ou « commit seulement »), « pas dans un dépôt git » ou « git introuvable ». La case git n'est cochable que si un dépôt est trouvé.
- **EF-GIT-03** Message de commit paramétrable (`{date}`, `{time}`, `{trigger}`, une ligne de 200 caractères au plus, aperçu en direct, bouton « Message par défaut »). Une clé SSH privée peut être indiquée pour le push.
- **RG-GIT-01** Résultat d'une copie git : rien à commiter, commit, poussé, push en échec, ou erreur (une clé SSH introuvable en est une). Une erreur après « Copier maintenant » s'affiche aussi en notification.

### 4.10 Réglages et état

- **EF-REG-01** ⚙ Réglages : dossier des sauvegardes, langue de l'interface, langue des objets, motif des mules (refusé s'il est invalide). L'onglet Scans porte l'intervalle du scan et le scan en continu ; l'onglet Sauvegardes porte les réglages de copie.
- **EF-REG-02** Les réglages s'appliquent sans redémarrage et sont enregistrés dans `settings.json`.
- **RG-REG-01** Priorité : `settings.json` > variables d'environnement > défauts. Pour le dossier des sauvegardes : `D2R_SAVES_DIR` > `settings.json` > détection automatique.
- **RG-REG-02** Sous WSL, un chemin Windows saisi (`F:\…`) désigne `/mnt/f/…`. Le réglage garde le texte saisi.
- **EF-ETAT-01** En-tête : indicateur « Game running », bouton ⟳ (date du dernier et du prochain scan au survol). Une bannière s'affiche si le backend est injoignable ou si le dossier des sauvegardes est introuvable.

### 4.11 Langues

- **EF-LANG-01** Deux réglages indépendants, en anglais ou en français :
  - la **langue de l'interface** (français par défaut) : textes, emplacements, onglets, classes, erreurs ;
  - la **langue des objets** (anglais par défaut, comme le jeu) : noms, types, propriétés, bonus d'ensemble, libellés de la fiche d'un objet et texte recherché.
- **RG-LANG-01** Changer le dossier des sauvegardes ou une langue relance un scan au prochain accès : les objets sont décrits à nouveau et la base est entièrement réécrite.

### 4.12 Historique en base de données

- **EF-BD-01** Chaque scan est recopié en base (H2 embarquée par défaut ; PostgreSQL, MariaDB / MySQL et SQL Server configurables, non testés) : personnages, coffres et onglets, tous les objets (potions, piles vides et objets sertis compris) avec leur description et leur lecture brute. Exigence abandonnée pour le backend Rust (décision de l'utilisateur, 2026-12-09) : plus de base, la recopie des scans n'étant relue nulle part.
- **RG-BD-01** Seuls les fichiers nouveaux ou modifiés sont réécrits, et les fichiers disparus sont retirés. Tout est réécrit quand le dossier, une langue ou la version du format change. Exigence abandonnée pour le backend Rust (décision de l'utilisateur, 2026-12-09) : plus de base, la recopie des scans n'étant relue nulle part.
- **RG-BD-02** Seuls les 2 000 derniers scans sans changement sont conservés dans l'historique. Gardée pour le backend Rust, dans le fichier des historiques (décision de l'utilisateur, 2026-12-09).
- **EF-BD-02** La console H2 est désactivable (désactivée par défaut). Exigence abandonnée pour le backend Rust (décision de l'utilisateur, 2026-12-08) : SQLite n'a pas de console, et la base s'ouvre avec un outil externe ; le Java la garde jusqu'à la bascule.

## 5. Interface : écrans

| Onglet / écran | Contenu principal | Exigences |
|---|---|---|
| Characters | menu des dossiers, cartes, fiche personnage ou coffre | 4.2, 4.3, 4.4, 4.8 |
| Items | recherche, facettes, résultats groupés, aperçu | 4.5, 4.6 |
| Sauvegardes | réglages de copie et git, historique des copies | 4.9 |
| Scans | réglages des scans, historique des scans | 4.1 |
| ⚙ Réglages (dialogue) | dossier, langues, motif des mules | 4.10, 4.11 |

Les historiques des onglets Sauvegardes et Scans sont paginés : 20, 50 ou 100 par page, taille mémorisée. Ils se rafraîchissent toutes les 5 s tant que l'onglet est affiché. Les erreurs de l'API sont rendues dans la langue de l'interface.

## 6. Exigences non fonctionnelles

- **ENF-01 Intégrité des sauvegardes** : l'application ne modifie jamais le contenu d'une sauvegarde ; elle lit, déplace (archivage) et copie (backup).
- **ENF-02 Sécurité** : le serveur n'écoute que sur `127.0.0.1`. L'application n'a ni authentification ni accès distant.
- **ENF-03 Réactivité** : l'interface reflète une sauvegarde écrite par le jeu en 2 à 4 secondes pendant une partie. Un scan sans changement ne relit aucune sauvegarde.
- **ENF-04 Robustesse** : une sauvegarde illisible, une copie ou un git en échec n'arrêtent ni l'application ni le traitement des autres fichiers ; l'erreur est historisée.
- **ENF-05 Exploitation** :
  - le service Windows redémarre après un plantage ;
  - une réinstallation conserve les réglages faits dans l'interface ;
  - la désinstallation demande s'il faut garder les données.
- **ENF-06 Accessibilité** :
  - navigation au clavier dans les listes ;
  - listes déroulantes pilotables au clavier ;
  - contraste du texte d'erreur d'au moins 5,7:1.
- **ENF-07 Qualité** : 100 % de couverture des lignes et des branches, tests de mutation sur le code qui écrit sur le disque et sur les parseurs (voir [testing.md](../developpement/testing.md)).
- **ENF-08 Volumétrie de référence** : validée sur 89 personnages et 3 412 objets, sans erreur de lecture.

## 7. Limites connues

- Les bonus des gemmes et runes serties ne sont pas ajoutés aux propriétés de l'objet parent.
- Le niveau requis ignore les affixes magiques et rares.
- Les noms de monstres des propriétés (« Reanimate as: … ») ne sont connus que pour les monstres que portent des objets du jeu ; un autre s'afficherait `#<indice>`.
- `start.cmd` (Windows natif, depuis les sources) n'a pas été testé.
- Le service Windows tourne sous le compte système : il n'accède pas aux lecteurs réseau de l'utilisateur, et son ssh n'a pas ses clés (d'où le réglage de clé SSH).

## 8. Correspondance avec l'API

Chaque fonction de l'interface passe par une route REST (détail : [api.md](../technique/api.md), types : [data-model.md](../technique/data-model.md)) :

| Fonction | Routes |
|---|---|
| État, réglages, scan | `GET /api/status`, `GET/PUT /api/settings`, `POST /api/rescan`, `GET /api/scans` |
| Personnages, archivage | `GET /api/characters`, `GET /api/character`, `POST /api/characters/move`, `GET/POST /api/folders`, `PATCH/DELETE /api/folders/{name}` |
| Coffres | `GET /api/stashes`, `GET /api/stash` |
| Objets | `GET /api/items`, `GET /api/set`, `GET /api/unique` |
| Copies | `GET/PUT /api/backup`, `POST /api/backup/run`, `GET /api/backup/runs` |
