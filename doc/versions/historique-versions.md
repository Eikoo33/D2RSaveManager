# Historique des versions

[← Index](../../llm.md)

Toutes les versions de D2R Save Manager, de la plus récente à la plus ancienne. Chaque entrée résume les commits depuis le tag précédent. Les versions sont taguées `0.1`, `0.2`…, et le push d'un tag publie la release GitHub (voir [development.md](../developpement/development.md#ci-et-release-github-actions)). Le [README](../../README.md) ne garde que les trois dernières.

## 0.17

- **Or.**
  - Fiche personnage : deux pastilles explicites, « Or sur le personnage » et « Or dans le coffre personnel », sur une ligne à part sous les pastilles d'état (Mule, Archivé…).
  - Coffre partagé : pastille « Or dans le coffre » (somme de l'or des onglets du `.d2i`).
- **Cartes des coffres partagés** : pastilles Runes, Gemmes, Matériaux (piles comptées par quantité), Uniques, Sets, Mots runiques et Or, masquées à 0.
- **Fiche personnage** : navigation au clavier (↑ / ↓) dans la liste des objets, comme dans l'onglet Objets, avec défilement pour garder l'objet visible.
- **Tests.** Backend : 234 tests (`GitSync` vérifié quelle que soit la machine, compteurs des coffres partagés sur une sauvegarde de référence). Front : 323 tests.

## 0.16

- **Git intégré au setup Windows.** Le setup embarque MinGit (Git for Windows portable) dans `{app}\git` ; le service l'utilise (`D2R_GIT`), sans git à installer. L'application passe `safe.directory` (dossier des sauvegardes appartenant à l'utilisateur, pas au compte système) et `core.autocrlf=false` (fichiers jamais transformés), et signe le commit « D2R Save Manager » si le dépôt n'a pas d'identité.
- **Clé SSH pour le push** : nouveau champ « Clé SSH (push) » dans l'onglet Sauvegardes (chemin d'une clé privée sans phrase de passe, `gitSshKey`), nécessaire au service Windows, qui n'a pas les clés de l'utilisateur.
- **Interface.**
  - Liste des personnages : boutons **Tout cocher** / **Tout décocher** encadrés, avec icône, regroupés sur leur propre ligne quand une fiche est ouverte.
  - Tous les boutons à texte sont encadrés (« Message par défaut », « Annuler », « Réinitialiser les filtres », exemples de recherche) ; le style discret est réservé aux boutons à icône.
  - Onglet Objets : avec ↑ / ↓, la liste défile pour garder l'objet sélectionné visible.
- **CI** : actions d'artefacts en Node 24 (`upload-artifact@v7`, `download-artifact@v8`).
- **Tests.** Backend : 222 tests ; `GitSync` couvert à 100 % et tous ses mutants tués, `ApiController` testé pour `/api/backup`. Front : 307 tests.

## 0.15.1

- **Release GitHub.** Le dépôt git est en SHA-256, que `actions/checkout` ne sait pas lire : chaque job récupère le code lui-même. `installer/windows/build.sh` sous Git Bash : `MSYS_NO_PATHCONV` ne s'applique plus qu'à l'appel d'Inno Setup (exporté pour tout le script, il empêchait Maven de démarrer). La 0.15 n'a pas eu de release GitHub ; la 0.15.1 est la première publiée par le workflow.

## 0.15

- **Interface.**
  - Fiche d'un personnage : deux colonnes dès le haut, la disposition à gauche (à la largeur de son contenu) et l'aperçu de l'objet à droite (360 px), bien séparés.
  - Onglet Objets : le cadre d'aperçu prend la hauteur de la description de l'objet.
  - Liste des personnages : boutons **Tout sélectionner** et **Tout désélectionner** toujours visibles dans la barre d'outils (les filtres sont respectés).
  - Coffres partagés : cartes empilées, de même largeur, avec le nom en entier.
  - Les messages d'erreur sont en rouge, d'une seule couleur (`--error`, classe `.error-text`), dont « Commande git introuvable… » de l'onglet Sauvegardes.
  - L'objet sélectionné dans les grilles et la poupée d'équipement est entouré de rouge au lieu de jaune.
- **CI et release GitHub** (`.github/workflows/`) : `mvn verify`, `npm run test:coverage` et `npm run build` à chaque push sur `main` et à chaque pull request. Le push d'un tag de version relance la CI, construit le setup Windows et l'archive Linux et les publie dans une release GitHub. `installer/windows/build.sh` fonctionne aussi sous Git Bash (Windows natif).
- **Tests.** Backend : 188 tests ; `ArchiveService`, `SaveFiles` et `AppSettings` couverts à 100 % et tous leurs mutants tués (34 lignes de dette en moins). Front : 298 tests ; `CharacterLayout`, `FolderSidebar` et `ScansView` couverts à 100 %, 7 fichiers restent au registre.

## 0.14

- **Stratégie de test** ([doc/developpement/testing.md](../developpement/testing.md)).
  - Développement en TDD (rouge, vert, refactorisation). Le plancher est 100 % de couverture des lignes et des branches, classe par classe pour le backend (JaCoCo), fichier par fichier pour le front (Vitest).
  - Tests de mutation PIT sur le code qui écrit sur le disque (copie des sauvegardes, archivage, réglages) et sur les parseurs.
  - Pas de seuil : chaque barrière compare son rapport à un registre versionné, comme un ensemble exact. La dette existante y est inscrite, et le registre ne peut que rétrécir. Tout passe par `mvn verify` et `npm run test:coverage`.
  - Travail délégué à des agents Claude Code (`.claude/agents/`) : des développeurs backend et front (Opus), et des runners de tests en lecture seule (Haiku), dont le rapport fait foi.
- **Tests.**
  - Backend : 161 tests unitaires sans Spring. Ils couvrent les parseurs (avec des copies de vraies sauvegardes en versions 97 à 105, plus des objets construits bit à bit), les données du jeu, l'archivage, le cache d'analyse, les réglages et les erreurs de l'API. Le paquet `parser` est couvert à 100 %, et tous ses mutants sont tués.
  - Front : Vitest et `@vue/test-utils`, 235 tests ; tous les modules TypeScript et 15 composants sont couverts à 100 %.
- **Corrections.**
  - L'infobulle des châsses accorde le singulier : « 1 châsse », « 1 remplie », « 1 socket ».
  - Code mort supprimé et code des parseurs simplifié, sans changement de comportement.

## 0.13

- **Java 27.**
  - Le backend se compile et tourne en Java 27 (Temurin 27.0.1.1), avec Spring Boot 4.1.3 et Hibernate 7.4 inchangés. `start.sh` et `installer/windows/build.sh` prennent le JDK de la version du pom (`java.version`) dans `~/.local/opt`.
  - Setup Windows : les JDK Temurin n'ont plus de `jmods` depuis Java 24 ; le Java réduit est produit par le `jlink.exe` du JDK Windows, lancé par WSL.
  - Image Podman : `maven:3-eclipse-temurin-27` et `eclipse-temurin:27-jre`. Cette image n'ayant plus ni `wget` ni `curl`, le `HEALTHCHECK` interroge l'application par `/dev/tcp` de bash.
- **Git des sauvegardes.**
  - Nouvelle option de l'onglet **Sauvegardes** : après chaque copie, si le dossier des sauvegardes du jeu est dans un dépôt git, commit de ses modifications (seul ce dossier, même s'il n'est qu'une partie du dépôt), puis push si la branche suit une branche distante ; un push qui a échoué est retenté à la copie suivante.
  - L'option suit la case « Copier les sauvegardes automatiquement » : décochée, pas de git, même pour **Copier maintenant**.
  - L'onglet affiche le dépôt détecté (racine, branche, branche distante). Message du commit modifiable, avec `{date}`, `{time}`, `{trigger}` et un aperçu ; par défaut « Sauvegarde D2R du {date} à {time} ({trigger}) ».
  - Historique : badge du résultat (rien à commiter, commit, poussé, push en échec, erreur) et message de git. Nouvelles colonnes `git_status`, `git_commit`, `git_message` dans `backup_run`, réglages `backupGit` / `backupGitMessage` (`D2R_BACKUP_GIT`, `D2R_BACKUP_GIT_MESSAGE`).
  - Utilise la commande `git` de la machine (configuration, clés SSH), sans terminal ; pas de git dans le conteneur Linux, et le service Windows tourne sous le compte système (sans vos identifiants).

## 0.12

- **Installation Linux sous Podman.**
  - Docker et `docker compose` sont remplacés par **Podman sans root** : `install.sh` écrit une unité Quadlet (`~/.config/containers/systemd/d2r-save-manager.container`) et l'application tourne comme service systemd de l'utilisateur (`systemctl --user status d2r-save-manager`), redémarré après un plantage et lancé avec la machine (`loginctl enable-linger`).
  - Le conteneur garde l'UID de l'utilisateur (`UserNS=keep-id`) ; pas de réétiquetage SELinux des dossiers montés ; chemins avec espaces acceptés.
  - `app.env` est lu tel quel : le mot de passe de la base peut contenir tous les caractères (apostrophe comprise). Base sur la machine hôte : `host.containers.internal`.
  - `Dockerfile` devient `Containerfile` (`podman build --format docker`), `.dockerignore` devient `.containerignore`, `docker-compose.yml` disparaît. `doc/linux-docker.md` devient `doc/installation/linux-podman.md`.
  - Une installation Docker précédente est arrêtée et remplacée, ses données et réglages sont repris.
- **Poupée d'équipement.** Un objet plus petit que son emplacement garde sa taille d'inventaire, centré : une arme 1 × 3 ou 1 × 4, ou un bouclier 2 × 2, n'est plus étiré dans l'emplacement de main de 2 × 4.

## 0.11

- **Copie des sauvegardes.**
  - Nouvel onglet **Sauvegardes** : tout le dossier des sauvegardes (dossiers d'archive compris, dossiers cachés comme `.git` exclus) est copié dans `<dossier des copies>/AAAAMMJJ`. Si le dossier du jour existe déjà, seuls les fichiers nouveaux ou modifiés sont copiés ; rien n'est jamais supprimé.
  - Déclencheurs réglables : au démarrage de l'application, pendant le jeu (au lancement, toutes les N minutes, à la fermeture), chaque jour à heure fixe (22:00 par défaut, sélection sur 24 h), et bouton **Copier maintenant**.
  - Historique en base (table `backup_run`) : déclencheur, dossier daté, fichiers copiés (liste dépliable) et leur taille, fichiers à jour, échecs, durée.
  - Sous WSL, un chemin Windows (`F:\Sauvegardes`) est accepté et lu comme `/mnt/f/Sauvegardes`.
- **Onglet Scans.** Réglage de l'intervalle du scan automatique et, désormais, du scan en continu pendant le jeu (déplacés hors de ⚙ Settings). Historique des scans dépliable : sauvegardes relues ou reprises du cache, réécriture complète, chaque personnage ou coffre ajouté, modifié, retiré ou illisible (avec l'erreur).
- **Historiques paginés** (copies et scans) : 20 lignes par page, 50 ou 100 au choix.
- **Base de données.** La réécriture complète n'a plus lieu à chaque recompilation ou redémarrage, seulement à un changement de dossier, de langue ou de version de l'application : un scan ne réécrit que les fichiers modifiés.
- **Personnages.** Portraits des classes tirés du jeu, sur les cartes et en haut à gauche de la fiche ; le nom du personnage prend la couleur de sa classe.
- **Installeurs.**
  - Le setup Windows et `install.sh` gardent les réglages faits dans l'interface (copies…) lors d'une réinstallation ; `settings.json` est écrit en ASCII, une clé par ligne.
  - Docker : dossier des copies monté sur `/backups`, fuseau horaire de la machine (`TZ`) pour l'heure de la copie quotidienne ; `uninstall.sh` ne supprime jamais les copies.

## 0.10

- **Setup Windows (service).**
  - `D2RSaveManager-setup-<version>.exe` installe l'application comme service Windows, sous le compte système, en démarrage automatique et avec redémarrage après un plantage. Java est embarqué (réduit par jlink), et le front est servi par le backend sur un seul port.
  - Le setup demande le dossier d'installation, le dossier des sauvegardes et le port, les langues, les scans et le motif des mules, et la base de données (H2 avec son chemin et la console, ou PostgreSQL, MySQL / MariaDB, SQL Server).
  - Il accepte une installation silencieuse avec paramètres et reprend les valeurs d'une installation précédente. Il ajoute un raccourci vers l'application et un raccourci de désinstallation dans le menu Démarrer.
  - La désinstallation supprime le service et demande s'il faut garder les données.
  - Il est construit sous WSL par `installer/windows/build.sh` (Inno Setup 6, WinSW).
- **Installation Linux (Docker).**
  - Une image Docker et un `docker-compose.yml` font tourner l'application comme un service (`restart: unless-stopped`), avec l'utilisateur qui installe ; le port n'est publié que sur `127.0.0.1`.
  - `install.sh` pose les mêmes questions que le setup Windows (sauvegardes Steam / Proton détectées) ou s'utilise sans question. `uninstall.sh` désinstalle.
  - L'archive d'installation est construite par `installer/linux/build.sh`.
- **Bases de données.** Les pilotes PostgreSQL, MariaDB (aussi pour MySQL) et SQL Server sont inclus dans le jar.

## 0.9

- **Recherche de place sur les mules.**
  - Dans la liste des personnages, le sélecteur **Place pour** propose les tailles 1×1 à 2×4, chacune avec sa forme dessinée case par case.
  - Il ne garde que les mules où un objet de cette taille tient encore, de la plus libre à la moins libre.
  - Chaque carte affiche un badge vert, avec la forme et le nombre d'emplacements (« 11 places libres »), calculé comme dans le bandeau de place libre de la mule.
  - Le sélecteur est un composant fait maison (`SizeSelect`), pilotable au clavier.

## 0.8

- **Images des anneaux, amulettes et joyaux.**
  - Chaque exemplaire prend l'image que le jeu lui a attribuée (variante lue dans la sauvegarde) : 5 images pour les anneaux, 3 pour les amulettes, 6 pour les joyaux. Les images sont dans `frontend/src/assets/jewelry/`.
  - L'ordre des images est vérifié sur des captures du jeu.
- **Images propres des uniques et des objets de set.**
  - 147 uniques et 3 objets de set ont dans le jeu une image différente de celle de leur base : ils l'ont maintenant aussi (105 images dans `frontend/src/assets/uniques/`). C'est le cas, par exemple, de Buriza-Do Kyanon, Lidless Wall, Azurewrath et des Colossal Jewels.
  - L'Amulet of the Viper, le Hellforge Hammer et le Staff of Kings ont aussi leur image.
- **Icônes d'état.**
  - Elles s'appliquent maintenant aux joyaux (colossaux compris), aux anneaux et aux amulettes, plus seulement aux charmes.
  - Nouvelles icônes, chacune avec sa valeur : dégâts min, dégâts améliorés, vitesse d'attaque, vitesse de sort, mana par victime, vol de vie, vol de mana.
  - L'icône des dégâts max a une flèche vers le haut, celle des dégâts min une flèche vers le bas.
  - Quand elles ne tiennent pas sur une ligne, les icônes passent à la ligne au lieu d'être coupées.

## 0.7

- **Vraies images des objets.**
  - Armes, armures, boucliers, casques, gants, bottes, ceintures, objets de classe, potions, tomes, parchemins, clés et objets de quête ont leur image du jeu, dans les listes comme dans les layouts : 558 codes d'objets, 215 images, dans `frontend/src/assets/bases/`. Source : diablo2.io.
  - Les images sont des fichiers à part, mis en cache, et non intégrées au JS.
- **Images des charmes.**
  - Chaque charme prend l'une des trois images de sa taille, celle que le jeu lui a attribuée. Cette variante d'image est lue dans la sauvegarde. L'ordre est vérifié sur une capture du jeu pour les petits et les charmes géants.
  - Les charmes uniques ont leur image propre, y compris les versions Latent et Renewed des Sunder Charms.
  - Nouveau champ `graphic` dans la description d'un objet, et nouvelle colonne `raw_graphic` dans la table `item`.
- **Listes d'objets.** L'icône d'un objet haut suit sa hauteur dans l'inventaire (16 px par case), et la ligne grandit avec elle.
- **Fiche d'un objet.**
  - L'image de l'objet s'affiche au-dessus de son nom, à l'échelle de sa taille dans l'inventaire.
  - Les libellés de la fiche (« Socketed », « Required Level »…) suivent la langue des objets, et non celle de l'interface.
- **Charmes.** Nouvelle icône pour les chances d'objets magiques : une étoile bleue suivie du pourcentage.
- **Place libre des mules.** Au survol ou au focus d'une taille dans le bandeau de place libre, les emplacements où elle tient sont surlignés dans l'inventaire et le coffre personnel du layout, en vert foncé avec un contour en pointillés.
- **Versions.** Les tags passent de `1.1`–`1.6` à `0.1`–`0.6`. Le tag `1.0` est supprimé.
- **Documentation.** CLAUDE.md impose de mettre à jour la documentation à la fin de chaque tâche.

## 0.6

- **Mercenaire.** Dans le layout d'un personnage joué, une poupée **Mercenary** montre l'équipement du mercenaire (arme, tête, torse, main gauche), cliquable comme le reste. Elle s'affiche dès que le personnage a un mercenaire, même sans équipement, jamais pour une mule. Nouveau champ `hasMercenary` dans la fiche d'un personnage. La poupée d'équipement est devenue un composant réutilisable (`EquipmentDoll`).
- **Mules.**
  - Le groupe « Equipment » de la liste est replié par défaut.
  - L'état des groupes est mémorisé à part pour les mules.
  - Dans le bandeau de place libre, chaque taille d'objet (1×1 à 2×4) est dessinée case par case.
- **Console H2.** Elle est aussi accessible par le front (http://localhost:5173/h2-console/), ce qui la rend joignable depuis un navigateur Windows quand l'application tourne sous WSL.

## 0.5

- **Base de données complète.** Tout ce qui est lu dans les sauvegardes est stocké en base et mis à jour à chaque scan, fichier par fichier : seuls les fichiers nouveaux ou modifiés sont réécrits, et les fichiers disparus sont retirés.
  - Nouvelles tables : `save_file` (fichiers lus et leur signature), `stash_tab` (onglets des coffres partagés, vides et chronique compris) et `item_stat` (stats brutes de chaque objet).
  - `item` contient tous les objets (potions, piles vides et objets sertis compris, colonne `listed`) et leur lecture brute : affixes, durabilité, drapeaux, etc.
  - `scan_run` indique les fichiers réécrits et retirés, la langue des objets et la version de l'application.
- **Démarrage rapide.** Un cache disque des sauvegardes analysées (`parse-cache.bin`) évite de tout relire au lancement : seules les sauvegardes modifiées depuis la dernière fois sont relues.
- **Scan en continu pendant une partie.** Quand `D2R.exe` tourne, les sauvegardes sont surveillées toutes les 2 s (`D2R_LIVE_SCAN_SECONDS`) et une sauvegarde écrite par le jeu est prise en compte aussitôt. Chaque personnage ou coffre relu est journalisé.
- **Fiche d'un personnage.**
  - Pour une mule, le bandeau de place libre occupe toute la largeur. En dessous, deux colonnes : à gauche le layout puis la liste, à droite la fiche de l'objet sélectionné, qui commence au niveau du layout.
  - Le layout d'une mule n'affiche pas l'équipement. Les panneaux passent à la ligne si la place manque.
- **Coffres partagés.**
  - Bloc **Layout** avec les onglets en grilles de 10 × 10 : tous les onglets ou l'onglet choisi.
  - Avec un onglet précis, deux colonnes, et la fiche de l'objet commence au niveau de la grille.
  - Changer d'onglet désélectionne l'objet.
- **Icônes des charmes.**
  - Compétence d'un charme géant : icône de la classe à la place de la classe entre parenthèses.
  - Nouvelles icônes avec leur valeur : résistances (feu, froid, foudre, poison, toutes), dégâts max, vie, mana, vitesse de course, dégâts de poison, récupération après un coup, or trouvé.
- **Recherche.** Avec le type Charms, des sous-filtres Small / Large / Grand Charm (paramètre `code`, facettes `codes`).

## 0.4

- **Fiche d'un personnage.**
  - Elle prend toute la largeur disponible ; la liste des personnages passe alors sur une seule colonne.
  - En haut de la fiche, un bloc repliable **Layout** montre la disposition exacte du jeu : poupée d'équipement avec bascule I / II des jeux d'armes, inventaire (10 × 4) et coffre personnel (10 × 10). Chaque objet est dessiné à sa taille et à sa position réelles, et un clic le sélectionne.
  - Les objets équipés renvoient désormais leur numéro d'emplacement dans `x`.
- **Mules.**
  - Badge **Mule** sur la carte et dans la fiche.
  - Bandeau de place libre : cases libres sur 140, réparties entre l'inventaire et le coffre personnel, et nombre d'objets rangeables par taille (1×1 à 2×4).
  - Les potions, jamais listées, comptent quand même comme cases prises et apparaissent hachurées. Nouveau champ `hiddenCells` de `GET /api/character`.
- **Objets uniques.** Sous la description d'un unique, un encadré liste tous ses exemplaires et leurs propriétaires. Nouvelle route `GET /api/unique?id=`.
- **Regroupement.** Les mots runiques sont regroupés comme les uniques et les objets de set. Les bandeaux n'affichent plus de statistiques.
- **Icônes.**
  - Icône du type d'objet partout où des objets sont listés, avec des icônes distinctes pour les petits, grands et charmes géants.
  - Icônes d'état extensibles par règles : éthéré, nombre de sockets, compétence « +1 to … » des charmes géants.
- **Taille dans l'inventaire.** Elle s'affiche sous la fiche de chaque objet.
- **Liens vers les coffres.** « Shared stash · Tab N » est cliquable et ouvre le bon onglet, avec l'objet sélectionné.
- **Langues séparées.** La langue de l'interface (`language`) et celle des objets (`itemLanguage`, qui sert aussi à la recherche) se règlent séparément. Par défaut, l'interface est en français et les objets en anglais. Nouvelle variable `D2R_ITEM_LANGUAGE`.
- **Documentation.**
  - `CLAUDE.md` : consignes pour Claude Code.
  - `llm.md` : index de la documentation technique.
  - `doc/` : un fichier par sujet (architecture, modèle de données, API, règles métier, front, base, configuration, développement).

## 0.3

- **Mules.** Dans « Active characters », les personnages sont répartis en deux sections, **Played characters** et **Mules**.
  - Une mule est reconnue à son nom par une expression régulière insensible à la casse : `^(Mule|Toto)` par défaut.
  - Le motif se règle dans ⚙ Settings → *Mule pattern* ou avec `D2R_MULE_REGEX`. Il est vérifié avant d'être enregistré, et un motif vide désactive la séparation.
- **Menu de gauche.** Sous « Active characters » : **Played characters**, **Mules** (avec leur nombre) et **Shared stash** (anciennement « Stash »).
  - Déposer un personnage archivé sur Played characters ou Mules le remet dans le jeu.
  - Un clic n'importe où sur « Active characters » replie ou déplie ces sous-entrées, et ce choix est mémorisé.
- **Objets de set.** Sous la description d'un objet de set, un encadré liste tous les objets du set, le nombre possédé et, pour chacun, les personnages ou coffres qui l'ont, avec l'emplacement. Nouvelle route `GET /api/set?key=`.
- **Résultats regroupés.** Dans l'onglet Items, les exemplaires d'un même unique ou d'un même objet de set forment un seul bandeau (« ×N copies »), qui se déplie d'un clic. Le regroupement est fait côté serveur : `/api/items` renvoie `entries`, `total` et `entryTotal`.
- **Noms cliquables.** Un nom de personnage, dans l'onglet Items ou l'encadré des sets, ouvre sa fiche dans Characters, archivés compris. Un nom de coffre partagé ouvre le coffre.
- **Mots runiques.** Les icônes des runes s'affichent sous le nom, dans l'ordre des sockets. Les objets sertis sont désormais triés par socket.
- **Détail d'un personnage.** Les emplacements se replient d'un clic sur leur titre. La ceinture est repliée par défaut, et tout se déplie pendant une recherche.
- **Potions.** Elles ne sont plus listées nulle part : détail, coffres, recherche et nombres d'objets.
- **Icônes des runes.** Elles sont converties en PNG à fond transparent.

## 0.2

- **Coffres partagés dans « Characters ».** Une entrée « Stash », sous « Active characters », liste tous les coffres partagés (`.d2i`), actifs et archivés.
  - Un clic ouvre le contenu du coffre dans le panneau de détail : une pastille par onglet avec son nombre d'objets, une recherche et l'infobulle de chaque objet.
  - Tous les onglets sont affichés, même vides, et les onglets normaux sont numérotés comme dans le jeu (la chronique et l'onglet matériaux ne décalent plus la numérotation).
- **Onglets Runes, Gems et Materials.** L'onglet matériaux du coffre moderne (Reign of the Warlock) est lu (une pile par type d'objet) et présenté en trois onglets, avec l'icône, la quantité de chaque type et les totaux.
  - Runes classées de El à Zod.
  - Gemmes regroupées par sous-catégorie (améthyste, topaze, saphir, émeraude, rubis, diamant, crâne), puis classées par qualité.
  - Matériaux regroupés par sous-catégorie : clés, organes, essences et jeton, éclats de Pierre-Monde, statues des Colossaux, potions.
  - Ces lignes ne sont pas cliquables. Les piles vides sont ignorées.
- **Icônes d'objets.** 91 icônes de runes, gemmes et matériaux sont intégrées au projet (`frontend/src/assets/items/`, sources dans son `README.md`).
- **API.** `/api/stashes` indique pour chaque coffre le nombre d'onglets normaux (`normalTabs`) et la présence de l'onglet matériaux (`materialsTab`). `tabCount` compte désormais les onglets affichés.
- **Démarrage.** `start.sh` lance une copie du jar (`.run/`) : recompiler pendant que l'application tourne ne provoque plus d'erreur à l'arrêt.

## 0.1

- **Base de données.** Chaque scan est enregistré via Spring Data JPA, dans une base H2 embarquée par défaut (`~/.d2r-save-manager/db/d2r.mv.db`).
  - Tables : `scan_run`, `save_character`, `shared_stash` et `item`.
  - Les données ne sont réécrites que si les sauvegardes, le dossier ou la langue ont changé, et ce remplacement se fait dans une seule transaction.
  - Toute base JDBC peut remplacer H2 (`D2R_DB_URL`, `D2R_DB_USER`, `D2R_DB_PASSWORD`).
  - Une console H2 est disponible en option (`D2R_H2_CONSOLE=true`).
- **Scan planifié.** Les sauvegardes sont scannées au démarrage, puis toutes les 10 minutes.
  - L'intervalle se règle dans ⚙ Settings, de 0 à 1 440 minutes (0 = désactivé), et s'applique sans redémarrage. Il peut aussi être fixé par `D2R_SCAN_INTERVAL`.
  - Le scan ne se relance plus à chaque requête. Il a lieu au démarrage, à l'intervalle choisi, sur ⟳, et après un déplacement ou un changement de réglage.
  - Nouvelle route `GET /api/scans` (historique des scans). `/api/status` indique désormais le dernier et le prochain scan, affichés au survol de ⟳.
- **Filtre par classe.** Un sélecteur « toutes les classes » ou « une seule classe » affiche le nombre de personnages de chaque classe. Le tri par classe est supprimé et le filtre texte ne porte plus que sur le nom.
- **Icônes de classe.** Huit têtes stylisées en SVG, dessinées pour le projet, sont intégrées au build (`frontend/src/assets/classes/`). Chacune est remplaçable par un fichier du même nom.

## Première version (non taguée)

Première version :
- liste et détail des personnages ;
- archivage par glisser-déposer, avec ses sécurités ;
- index et recherche plein texte de tous les objets ;
- lecture des `.d2s` v97 à v105 et des `.d2i` ;
- interface en anglais (par défaut) ou en français ;
- lancement en une commande.
