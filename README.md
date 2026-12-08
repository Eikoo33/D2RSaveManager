# D2R Save Manager — v0.17

Gestionnaire de sauvegardes local pour **Diablo II: Resurrected**. Un backend Java (Spring Boot) lit les fichiers de sauvegarde du jeu et expose une API REST. Une application web (Vue 3) l'interroge pour afficher les personnages, les archiver et rechercher dans tous leurs objets.

L'application tourne uniquement sur votre machine. Elle ne modifie jamais le contenu d'une sauvegarde : elle se contente de lire les fichiers et de les déplacer.

## Sommaire

- [Fonctionnalités](#fonctionnalités)
- [Démarrage](#démarrage)
- [Composition du projet](#composition-du-projet)
- [Structure du dépôt](#structure-du-dépôt)
- [Architecture et fonctionnement](#architecture-et-fonctionnement)
- [Base de données](#base-de-données)
- [Scan automatique](#scan-automatique)
- [Copie des sauvegardes](#copie-des-sauvegardes)
- [Langue](#langue)
- [Archivage : ce qui est déplacé](#archivage--ce-qui-est-déplacé)
- [Syntaxe de recherche des objets](#syntaxe-de-recherche-des-objets)
- [API REST](#api-rest)
- [Formats pris en charge et limites](#formats-pris-en-charge-et-limites)
- [Tests](#tests)
- [Historique des versions](#historique-des-versions)
- [Sources et licences](#sources-et-licences)

## Fonctionnalités

La liste complète des exigences, numérotées, est dans la [spécification fonctionnelle](doc/fonctionnel/specification-fonctionnelle.md).

**Personnages**
- Liste en cartes avec le portrait de la classe et le nom du personnage dans la couleur de sa classe (Amazone or, Sorcière bleu, Nécromancien vert, Paladin ivoire, Barbare orange, Druide turquoise, Assassin violet, Démoniste rouge). La fiche reprend le portrait en grand, en haut à gauche, et le nom en couleur : classe, niveau, Hardcore (et mort), Ladder, Reign of the Warlock, nombre d'objets et date de dernière partie.
- Filtre par classe (toutes ou une seule) et par nom, tri par nom, niveau ou date.
- Recherche de place sur les mules : le sélecteur **Place pour** (1×1, 1×2, 1×3, 2×1, 2×2, 2×3, 2×4), affiché quand la liste contient des mules, montre la forme de chaque taille case par case, dans la liste comme dans le champ. Il ne garde que les mules où un objet de cette taille tient encore (inventaire et coffre personnel). Les plus libres viennent en premier. Chaque carte affiche un badge vert avec la forme de l'objet dessinée case par case et le texte « 12 places libres » : c'est le nombre d'emplacements calculé comme dans le bandeau de place libre de la mule. Ce calcul relit la fiche de chaque mule du dossier, qui est gardée jusqu'au scan suivant.
- Dans « Active characters », deux sections : **Played characters** et **Mules**. Une mule est reconnue à son nom par une expression régulière insensible à la casse, `^(Mule|Toto)` par défaut, soit les noms qui commencent par « Mule » ou « Toto » (⚙ Settings → *Mule pattern*, ou `D2R_MULE_REGEX`). Un motif vide désactive la séparation.
- Menu de gauche : sous « Active characters », les entrées **Played characters** et **Mules** (avec leur nombre) n'affichent que l'une des deux catégories, suivies de **Shared stash**. Déposer un personnage archivé sur l'une d'elles le remet dans le jeu. Un clic n'importe où sur « Active characters » affiche la liste complète et replie ou déplie ces sous-entrées (indiqué par ▾). Ce choix est mémorisé dans le navigateur.
- Sélection multiple, avec Maj+clic pour sélectionner une plage. Les boutons **Select all** (toutes les cartes affichées, filtres respectés) et **Unselect all** de la barre d'outils sont toujours visibles.
- Entrée « Shared stash », sous « Active characters » : tous les coffres partagés (`.d2i`), y compris ceux des dossiers d'archive, signalés par un badge. Chaque carte affiche, en pastilles, le nombre de runes, de gemmes (crânes compris) et de matériaux (une pile compte pour sa quantité), d'uniques, d'objets de set et de mots runiques, et l'or du coffre ; une pastille à 0 est masquée. Un clic ouvre leur contenu, avec un filtre par onglet (tous les onglets sont affichés, même vides, et numérotés comme dans le jeu), une recherche et l'infobulle de chaque objet. Dans le coffre moderne (Reign of the Warlock), l'onglet matériaux est présenté en trois onglets **Runes**, **Gems** et **Materials**, avec l'icône et la quantité de chaque type d'objet et le total de chaque onglet. Les runes sont classées de El à Zod. Les gemmes sont regroupées par sous-catégorie (améthyste, topaze, saphir, émeraude, rubis, diamant, crâne), puis classées par qualité. Les matériaux sont eux aussi regroupés par sous-catégorie (clés, organes, essences et jeton, éclats de Pierre-Monde, statues des Colossaux). Chaque sous-catégorie affiche son propre total. Les piles vides sont ignorées.
- Panneau de détail : objets regroupés par emplacement (équipement, mercenaire, inventaire, ceinture, cube, coffre, cadavre, golem), infobulle complète, filtre local et fichiers associés. Un clic sur le titre d'un emplacement le replie, pour n'afficher que son nom et son nombre d'objets. La ceinture est repliée par défaut, ainsi que l'équipement pour une mule. Les choix sont mémorisés dans le navigateur, à part pour les mules et pour les autres personnages, et tout se déplie pendant une recherche.

**Archivage**
- Les dossiers d'archive sont les sous-dossiers du dossier des sauvegardes. Le jeu ne voit pas les personnages qu'ils contiennent.
- Pour déplacer un ou plusieurs personnages, faites-les glisser sur un dossier ou passez par le menu « Move to… ». La restauration se fait de la même façon, vers « Active characters ».
- Tous les fichiers d'un personnage sont déplacés ensemble.
- Les dossiers se créent, se renomment et se suppriment depuis l'interface (suppression des dossiers vides uniquement).
- Sécurités :
  - détection du processus `D2R.exe`, avec possibilité de forcer ;
  - aucun fichier n'est jamais écrasé ;
  - toutes les vérifications ont lieu avant le premier déplacement ;
  - en cas d'erreur, retour à l'état initial.

**Objets**
- Index de tous les objets de toutes les sauvegardes : personnages actifs et archivés, mercenaires, coffres partagés `.d2i`.
- Les potions (catégorie `poti`) ne sont jamais listées : ni dans le détail des personnages, ni dans les coffres, ni dans la recherche, ni dans les nombres d'objets.
- Description identique au jeu : nom (unique, set, rare, magique, mot runique, inférieur, supérieur), type de base, palier (normal, exceptionnel, élite), défense, durabilité, quantité, niveau requis, propriétés, bonus d'ensemble, objets enchâssés, éthéré, sockets. Pour un mot runique, les icônes des runes s'affichent sous le nom, dans l'ordre des sockets. Sous la fiche de chaque objet (onglet Items, détail d'un personnage, coffre partagé), sa taille dans l'inventaire est indiquée en cases (par exemple « Inventory size: 2 × 4 cells »).
- Objets de set : sous la description de l'objet sélectionné (onglet Items, détail d'un personnage ou d'un coffre), un encadré liste tous les objets du set, avec le nombre d'objets possédés (par exemple « 5 sur 5 possédés »). Pour chaque objet, il indique les personnages ou coffres qui en ont un exemplaire et l'emplacement (équipé, inventaire, coffre, mercenaire…), y compris dans les dossiers d'archive. La composition des sets vient des tables du jeu (`sets.txt`, `setitems.txt`).
- Objets uniques : sous la description de l'objet sélectionné, un encadré liste tous les exemplaires de cet unique (par exemple « 16 copies »), avec le personnage ou coffre qui le détient et l'emplacement, y compris dans les dossiers d'archive. L'exemplaire sélectionné est mis en évidence.
- Recherche plein texte avec ET, OU, exclusion et expression exacte. Les accents et les majuscules sont ignorés, et un mot recherché trouve les mots qui commencent par lui.
- Dans la liste des résultats, les exemplaires d'un même objet unique, d'un même objet de set ou d'un même mot runique (quelle que soit sa base) forment un seul bandeau. Le type de base n'y figure que s'il est commun à tous les exemplaires. Il affiche le nombre d'exemplaires (par exemple « ×5 copies ») et les premiers propriétaires. Un clic sur le bandeau le déplie, montre chaque exemplaire avec son propriétaire et son emplacement, et sélectionne le premier. Un nouveau clic le replie.
- Partout où des objets sont listés (onglet Items, détail d'un personnage, coffre partagé, encadrés des sets et des uniques), chaque objet est précédé de l'icône de son type, teintée selon sa qualité, et suivi de ses icônes d'état. Les objets ont leur vraie image du jeu, dans les listes comme dans les layouts : runes, gemmes et matériaux, armes, armures, boucliers, casques, gants, bottes, ceintures, objets de classe, potions, tomes, parchemins, clés et objets de quête (561 codes d'objets, 218 images). Les uniques et objets de set qui, dans le jeu, n'ont pas l'image de leur base (Buriza-Do Kyanon, Lidless Wall, Azurewrath, Colossal Jewels…) ont leur image propre : 147 uniques et 3 objets de set, 105 images. Dans les listes, l'icône d'un objet haut (épée, bâton, armure…) suit sa hauteur dans l'inventaire (16 px par case, 13 px en version compacte), et la ligne grandit avec elle. La fiche d'un objet affiche aussi son image au-dessus de son nom, à l'échelle de sa taille dans l'inventaire (28 px par case), ou son pictogramme teinté selon sa qualité s'il n'a pas d'image. Les charmes ont aussi leur vraie image : chaque exemplaire prend l'une des trois variantes de sa taille (petit, grand, géant), celle que le jeu lui a attribuée (variante d'image lue dans la sauvegarde, ordre vérifié sur une capture du jeu pour les petits et les charmes géants), et les charmes uniques (Annihilus, Hellfire Torch, Gheed's Fortune, Sunder Charms, y compris leurs versions Latent et Renewed) ont leur image propre. Les anneaux (5 images), amulettes (3) et joyaux (6), dont l'image varie aussi d'un exemplaire à l'autre, prennent de même la variante lue dans la sauvegarde (ordre vérifié sur des captures du jeu) ; parmi eux, seul Seraph's Hymn a une image imposée. Un objet sans image garde un pictogramme original, défini dans `frontend/src/itemTypeIcons.ts`.
- Les lignes de résultats n'affichent pas les statistiques des objets, qui restent dans l'aperçu à droite. Elles affichent des icônes d'état : spectre pour un objet éthéré, socket et nombre de sockets quand l'objet en a (le survol indique combien sont remplis). Pour un grand charme, la ligne affiche sa propriété « +1 to … Skills ». La classe entre parenthèses est remplacée par l'icône de la classe, placée devant le texte ; le survol montre la propriété complète. Pour un charme (petit, grand ou géant), un joyau (colossal compris), un anneau ou une amulette, chaque résistance a son icône colorée suivie du pourcentage : flamme (feu), flocon (froid), éclair (foudre), goutte (poison), et un disque en quatre quarts aux couleurs des éléments pour « toutes les résistances ». Ces objets affichent aussi leurs dégâts min (épée et flèche vers le bas, « +6 »), leurs dégâts max (épée et flèche vers le haut, « +3 »), leurs dégâts améliorés (épées croisées, « 15% »), leur vitesse d'attaque (épée et traits de vitesse, « 15% »), leur vitesse de sort (baguette et étincelles, « 10% »), leur mana par victime (crâne bleu, « +1 »), leur vol de vie et de mana (goutte rouge ou bleue avec des crocs, « 4% »), leur vie (flasque rouge, « +20 »), leur mana (flasque bleue, « +17 ») leur vitesse de course (botte, « 5% »), leurs dégâts de poison (lame verte d'où tombe une goutte, dégâts totaux « +175 »), leur récupération après un coup (flèche circulaire autour d'un éclair, « 12% ») leur or trouvé (pile de pièces, « 33% ») et leurs chances d'objets magiques (étoile bleue scintillante, « 7% »). Les icônes passent à la ligne quand elles ne tiennent pas. Les bandeaux n'en affichent pas. Ces icônes sont définies comme une liste de règles dans `frontend/src/itemBadges.ts` : une règle de plus suffit pour en ajouter une.
- Noms cliquables : partout où apparaît le nom d'un personnage (lignes et aperçu de l'onglet Items, bandeaux regroupés, encadré des sets), un clic ouvre sa fiche dans l'onglet Characters. Le bon dossier est sélectionné, sa carte est amenée à l'écran et son détail s'ouvre, y compris pour un personnage archivé. Un nom de coffre partagé ouvre de la même façon le coffre. Depuis une ligne de résultats, l'aperçu ou les encadrés des sets et des uniques, le lien (nom et emplacement, par exemple « Shared stash SC · Tab 1 ») sélectionne aussi l'objet. Le coffre s'ouvre sur le bon onglet, et la fiche d'un personnage déplie l'emplacement de l'objet.
- Fiche ouverte : quand on clique sur un personnage ou un coffre partagé, la liste passe sur une seule colonne étroite (300 px) et la fiche occupe tout le reste de la largeur. Fermer la fiche rend la grille de cartes sur plusieurs colonnes.
- Or : la fiche d'un personnage affiche deux pastilles, l'or porté (« Or sur le personnage ») et celui de son coffre personnel (« Or dans le coffre personnel »), sur une ligne à part sous les pastilles d'état (Mule, Archivé, Hardcore…). L'en-tête d'un coffre partagé affiche « Or dans le coffre » : la somme de l'or de tous ses onglets (chaque onglet a le sien dans le `.d2i`).
- Navigation au clavier dans la fiche d'un personnage, comme dans l'onglet Items : ↑ et ↓ changent l'objet sélectionné dans la liste (les groupes repliés sont sautés). La liste défile pour le garder visible, l'aperçu et le layout suivent. Le menu « Déplacer vers… » garde ses flèches.
- Disposition dans la fiche d'un personnage : un bloc repliable « Layout » reproduit la disposition du jeu en trois panneaux aux cases de même taille (ils passent à la ligne si la place manque). Pour un personnage joué, il occupe toute la largeur, au-dessus de la liste des objets et de l'aperçu. Pour une mule, le bandeau de place libre occupe toute la largeur, puis la fiche garde deux colonnes de haut en bas : à gauche le layout puis la liste, à droite la fiche de l'objet sélectionné, qui commence au niveau du layout. **Equipment** est une poupée d'équipement : tête, amulette, armure, deux mains, gants, anneaux, ceinture, bottes ; un objet plus petit que son emplacement y garde sa taille réelle, centré (une arme 1 × 3 ou un bouclier 2 × 2 dans l'emplacement de main de 2 × 4) ; les emplacements vides restent visibles sous forme de cadres vides, et des boutons I / II basculent entre les deux jeux d'armes quand le personnage en a un second. **Mercenary** est la poupée du mercenaire (arme, tête, torse, main gauche), affichée pour un personnage qui a un mercenaire, sauf pour une mule. Ses objets forment aussi le groupe « Mercenary » de la liste. **Inventory** est la grille de 10 × 4 cases et **Personal stash** le coffre personnel de 10 × 10 cases. Chaque objet occupe sa taille réelle à sa position réelle, avec l'icône de son type teintée selon sa qualité. Un clic le sélectionne et affiche sa fiche, comme dans la liste.
- Disposition des coffres partagés : au-dessus de la liste, un bloc repliable « Layout » montre les onglets normaux comme dans le jeu (grilles de 10 × 10), objets à leur taille et à leur position réelles. Avec « All tabs », tous les onglets sont côte à côte, vides compris ; avec un onglet choisi, seul celui-ci s'affiche, en plus grand. Un clic sur le titre d'une grille ouvre son onglet, un clic sur un objet le sélectionne. Les onglets Runes, Gems et Materials, faits de piles, n'ont pas de grille. Le bloc ouvert ou replié est mémorisé. Quand un onglet précis est choisi, l'écran garde deux colonnes de haut en bas : à gauche la grille puis la liste, à droite la fiche de l'objet sélectionné, qui commence au niveau de la grille. Avec « All tabs », les grilles prennent toute la largeur, et les deux colonnes (liste, fiche) commencent en dessous. Changer d'onglet désélectionne l'objet.
- Mules : un personnage dont le nom correspond au motif des mules (réglage `muleRegex`) porte un badge **Mule** sur sa carte et dans sa fiche. Son layout n'affiche pas l'équipement, seulement l'inventaire et le coffre personnel ; une case ne dépasse pas 34 px. Au-dessus du layout, un bandeau indique sa place libre : le nombre de cases libres sur 140, réparti entre l'inventaire (sur 40) et le coffre personnel (sur 100), puis le nombre d'objets de chaque taille courante (1×1, 1×2, 1×3, 2×1, 2×2, 2×3, 2×4) qu'on peut encore y ranger. Ce nombre tient compte de la taille réelle et de la position de chaque objet ; chaque taille est comptée seule, par un rangement depuis le coin en haut à gauche. Au survol d'une taille dans le bandeau, les emplacements comptés apparaissent en vert foncé, contour en pointillés (pour ne pas les confondre avec les objets de set), dans l'inventaire et le coffre personnel du layout. Les potions, jamais listées, occupent quand même leurs cases : elles apparaissent hachurées dans le layout et sont comptées comme prises (champ `hiddenCells` de `GET /api/character`).
- Filtres à facettes, avec le nombre d'objets pour chaque valeur : qualité, type, emplacement (tous, actifs, archivés), éthéré, nombre minimal de sockets, propriétaire.
- Quand le type **Charms** est choisi, une ligne de sous-filtres apparaît : **Small Charm**, **Large Charm** et **Grand Charm**, avec leur icône et leur nombre. Elle limite la recherche à une taille de charme. Le Crafted Sunder Charm, de base « Grand Charm », compte avec les charmes géants.
- Tri par nom, qualité, propriétaire ou niveau requis.
- Navigation au clavier (↑ ↓) et aperçu de l'objet sélectionné.

**Général**
- Interface et objets en français ou en anglais, avec deux réglages indépendants. Par défaut, l'interface est en français et les objets en anglais, comme dans le jeu. Les textes des objets viennent des fichiers de langue du jeu.
- Scan automatique des sauvegardes au démarrage puis toutes les 10 minutes (intervalle réglable, 0 = désactivé). L'interface se recharge d'elle-même quand un scan détecte un changement.
- Copie des sauvegardes dans un dossier daté (`AAAAMMJJ`) : au démarrage, pendant le jeu toutes les N minutes, chaque jour à heure fixe (22:00 par défaut) ou sur demande. Seuls les fichiers nouveaux ou modifiés sont copiés.
- Onglet **Sauvegardes** : réglages des copies et historique des copies (fichiers copiés, dépliables). Onglet **Scans** : réglages des scans et historique des scans.
- Tout ce qui est lu dans les sauvegardes est stocké en base de données (H2 embarquée par défaut, autre base configurable) et mis à jour à chaque scan, fichier par fichier : personnages, coffres et leurs onglets, chaque objet (potions, piles vides et objets sertis compris), avec sa description et sa lecture brute (affixes, durabilité, stats par identifiant). Un historique des scans est conservé.
- Indicateur « Game running » et bouton pour relire les sauvegardes.
- Le dossier des sauvegardes est détecté automatiquement (Windows ou WSL) et peut être changé dans les réglages.
- Un seul script lance le backend et le front, et les arrête tous les deux.

## Démarrage

### Installation Windows (service)

Le setup `D2RSaveManager-setup-<version>.exe` installe l'application comme **service Windows**, sans rien d'autre à installer : Java est embarqué, et le front est servi par le backend. Il demande :
- le dossier d'installation ;
- le dossier des sauvegardes et le port ;
- les langues (interface et objets) ;
- l'intervalle de scan, le scan en continu pendant le jeu et le motif des mules ;
- la base de données : H2 embarquée (chemin du fichier, console H2) ou PostgreSQL, MySQL / MariaDB, SQL Server (serveur, port, base, utilisateur, mot de passe).

L'application s'ouvre ensuite sur http://127.0.0.1:8080/ (raccourci dans le menu Démarrer). Ses données (réglages, cache, base H2, journaux) sont dans `C:\ProgramData\D2RSaveManager`. Le service tourne sous le compte système et redémarre tout seul après un plantage. Une réinstallation reprend les valeurs précédentes, sauf le mot de passe de la base, et réécrit les réglages qu'il pose ; les réglages de copie faits dans l'interface sont conservés. La désinstallation se lance depuis le menu Démarrer (« Désinstaller D2R Save Manager ») ou depuis « Applications installées » de Windows. Elle arrête et supprime le service, puis demande s'il faut garder les données. Détails, installation silencieuse et construction du setup (`installer/windows/build.sh`, sous WSL avec Inno Setup 6) : [doc/installation/windows-service.md](doc/installation/windows-service.md).

### Installation Linux (Podman)

L'archive `d2r-save-manager-linux-<version>.tar.gz` contient l'image du conteneur et l'installeur. `./install.sh` pose les mêmes questions que le setup Windows : dossier d'installation, dossier des sauvegardes (Steam / Proton détecté), port, langues, scans, mules, dossier des copies des sauvegardes (monté sur `/backups`) et copie automatique, fuseau horaire, et base de données (H2 ou PostgreSQL, MySQL / MariaDB, SQL Server). Il installe ensuite le conteneur comme service systemd de votre utilisateur (unité Quadlet `~/.config/containers/systemd/d2r-save-manager.container`), sans root : il redémarre tout seul après un plantage et démarre avec la machine (l'installeur active `loginctl enable-linger`). `./install.sh --yes --clé=valeur…` installe sans question. Le conteneur tourne avec votre utilisateur, et le port n'est publié que sur `127.0.0.1`. Commandes : `systemctl --user status|restart|stop d2r-save-manager`, journal `journalctl --user -u d2r-save-manager -f`. Une installation Docker d'une version précédente est remplacée, avec ses données et réglages. Pour désinstaller, lancez `uninstall.sh` dans le dossier d'installation (`~/.local/share/d2r-save-manager` par défaut) : il demande s'il faut garder l'image et les données. Prérequis : Podman 4.4 ou plus récent et systemd. Détails et construction de l'archive (`installer/linux/build.sh`) : [doc/installation/linux-podman.md](doc/installation/linux-podman.md).

### Lancement depuis les sources

```bash
./start.sh            # Linux / WSL
start.cmd             # Windows
```

Ouvrez ensuite http://localhost:5173. Au premier lancement, le script compile le backend et installe les dépendances du front. Aux lancements suivants, il ne recompile que si le code a changé. Ctrl+C arrête le backend et le front.

Prérequis : **Java 27** et **Node.js 20+**. Maven n'est pas nécessaire, grâce au wrapper `backend/mvnw`. `start.sh` utilise en priorité les outils installés dans `~/.local/opt` (JDK, Maven, Node), puis ceux du PATH.

| Variable | Rôle | Défaut |
|---|---|---|
| `D2R_SAVES_DIR` | Dossier des sauvegardes | auto-détecté |
| `D2R_LANGUAGE` | Langue de l'interface par défaut (`en` ou `fr`) | `fr` |
| `D2R_ITEM_LANGUAGE` | Langue des objets par défaut (`en` ou `fr`) | `en` |
| `D2R_SCAN_INTERVAL` | Intervalle du scan automatique en minutes (`0` = désactivé) | `10` |
| `D2R_LIVE_SCAN_SECONDS` | Intervalle du scan en continu pendant que le jeu tourne, en secondes (`0` = désactivé) | `2` |
| `D2R_BACKUP_ENABLED` | Copie automatique des sauvegardes (`true` / `false`) | `false` |
| `D2R_BACKUP_DIR` | Dossier des copies (chemin absolu, en dehors des sauvegardes) | vide |
| `D2R_BACKUP_ON_STARTUP` | Copie au démarrage du backend | `true` |
| `D2R_BACKUP_GAME_INTERVAL` | Pendant le jeu : copie au lancement, toutes les N minutes et à la fermeture (`0` = aucune) | `30` |
| `D2R_BACKUP_DAILY_TIME` | Heure de la copie quotidienne (`HH:mm`, heure locale ; vide = aucune) | `22:00` |
| `D2R_BACKUP_GIT` | Après chaque copie automatique activée, commit et push du dossier des sauvegardes s'il est dans un dépôt git | `false` |
| `D2R_BACKUP_GIT_MESSAGE` | Modèle du message de commit (`{date}`, `{time}`, `{trigger}` remplacés) | `Sauvegarde D2R du {date} à {time} ({trigger})` |
| `D2R_GIT` | Chemin de l'exécutable git utilisé pour le commit / push (le setup Windows y met son MinGit) | `git` (celui du `PATH`) |
| `D2R_MULE_REGEX` | Expression régulière (insensible à la casse) qui reconnaît les mules par leur nom ; vide = pas de section Mules. Le réglage enregistré dans `settings.json` l'emporte | `^(Mule\|Toto)` |
| `D2R_DB_URL` | URL JDBC de la base | H2 fichier `~/.d2r-save-manager/db/d2r` |
| `D2R_DB_USER` / `D2R_DB_PASSWORD` | Identifiants de la base | `sa` / vide |
| `D2R_DB_DDL` | Gestion du schéma par Hibernate (`update`, `validate`, `none`…) | `update` |
| `D2R_H2_CONSOLE` | Active la console web H2 | `false` |
| `PORT` | Port du backend | 8080 |
| `FRONT_PORT` | Port du front | 5173 |
| `REBUILD=1` | Force la recompilation du backend | – |

Le dossier des sauvegardes est choisi dans cet ordre :

1. la variable `D2R_SAVES_DIR` ;
2. le chemin choisi dans l'écran ⚙ Settings, enregistré dans `~/.d2r-save-manager/settings.json` ;
3. la détection automatique de `%USERPROFILE%\Saved Games\Diablo II Resurrected` (sous WSL : `/mnt/c/Users/*/Saved Games/…`).

Pour développer, on peut lancer le backend et le front séparément :

```bash
cd backend && ./mvnw spring-boot:run      # API sur http://127.0.0.1:8080/api
cd frontend && npm install && npm run dev  # front sur :5173, /api relayé vers le backend
```

## Composition du projet

| Partie | Technologies | Rôle |
|---|---|---|
| **Backend** | Java 27, Spring Boot 4.1, Spring Data JPA (Hibernate), Maven (wrapper 3.3) | Lecture binaire des sauvegardes, description des objets, index de recherche, archivage, scan planifié, API REST sur `127.0.0.1` |
| **Base de données** | H2 2.4 (fichier) par défaut, toute base JDBC possible | Tout ce qui est lu dans les sauvegardes (mis à jour fichier par fichier), historique des scans |
| **Front** | Vue 3.5 (Composition API), TypeScript 5.9, Vite 8 | Interface web : personnages, glisser-déposer, recherche d'objets, réglages, traduction |
| **Données du jeu** | Tables Excel `.txt`, chaînes `.json` de D2R | Codes des objets, statistiques, affixes, uniques, sets, mots runiques, textes en anglais et en français |
| **Scripts** | Bash (`start.sh`), Batch (`start.cmd`) | Compilation à la demande, lancement, arrêt propre des deux processus |
| **Setup Windows** | Inno Setup 6, WinSW 2.12, Java 27 réduit par jlink | `installer/windows/` : setup.exe qui installe l'application comme service Windows |
| **Installation Linux** | Podman (sans root, Quadlet), systemd, Bash | `installer/linux/` : image du conteneur et installeur qui la lance comme service systemd de l'utilisateur |

Le front n'a qu'une dépendance d'exécution, Vue. Le backend dépend de Spring Boot Web MVC (avec Jackson), de Spring Data JPA et des pilotes JDBC H2, PostgreSQL, MariaDB (aussi pour MySQL) et SQL Server. La recherche s'appuie sur un index en mémoire, et chaque scan est recopié en base.

## Structure du dépôt

```
D2RSaveManager/
├── start.sh / start.cmd            # lancement complet (backend + front)
├── .github/workflows/              # CI (ci.yml) et release GitHub au push d'un tag (release.yml)
├── installer/
│   ├── windows/                    # setup Windows (service) : build.sh, D2RSaveManager.iss
│   └── linux/                      # installation Podman : Containerfile, install.sh, uninstall.sh, build.sh
├── .containerignore                # contexte de l'image : backend/ et frontend/ seulement
├── README.md
├── CLAUDE.md                       # consignes pour Claude Code (commandes, règles, pièges)
├── llm.md                          # index de la documentation technique (pour LLM)
├── doc/                            # documentation technique, un fichier par sujet
│   ├── fonctionnel/                # specification-fonctionnelle.md, business-rules.md, roadmap.md
│   ├── technique/                  # overview.md, architecture.md, data-model.md, api.md, frontend.md, database.md, configuration.md
│   ├── developpement/              # development.md, testing.md
│   └── installation/               # windows-service.md, linux-podman.md
├── backend/                        # application Spring Boot
│   ├── pom.xml, mvnw, mvnw.cmd, .mvn/
│   └── src/
│       ├── main/java/d2r/savemanager/
│       │   ├── D2rSaveManagerApplication.java
│       │   ├── config/             # AppSettings (dossier, langues, scans, mules, copie, settings.json), GameDataConfig
│       │   ├── backup/             # copie des sauvegardes dans <dossier>/AAAAMMJJ
│       │   │   ├── BackupService         copie des fichiers nouveaux ou modifiés, historique
│       │   │   ├── BackupScheduler       démarrage, pendant le jeu, chaque jour à heure fixe
│       │   │   ├── GitSync               commit / push du dossier des sauvegardes s'il est dans un dépôt git
│       │   │   └── BackupRun, BackupRunRepository   historique des copies (table backup_run)
│       │   ├── gamedata/           # chargement des tables du jeu
│       │   │   ├── TxtTable          lecteur des tables Excel tabulées
│       │   │   ├── StringTable       chaînes localisées (en / fr)
│       │   │   ├── CodecTables       tables de décodage propres à chaque version de sauvegarde
│       │   │   ├── GameData          bases, affixes, uniques, sets, mots runiques, stats
│       │   │   └── Language          langue courante (EN / FR)
│       │   ├── parser/             # lecture binaire des fichiers
│       │   │   ├── BitReader, Huffman    flux de bits, codes Huffman des objets
│       │   │   ├── D2sParser             personnages .d2s (v97 à v105)
│       │   │   ├── D2iParser             coffres partagés .d2i
│       │   │   └── ItemParser            objets (qualité, affixes, stats, sockets…)
│       │   ├── describe/           # texte des objets tel qu'affiché en jeu
│       │   │   ├── ItemDescriber         nom, propriétés, bonus de set, niveau requis
│       │   │   └── TextFormat            formats printf/positionnels, accords du français
│       │   ├── library/            # logique métier
│       │   │   ├── SaveLibrary           scan, cache, index et recherche
│       │   │   ├── ParseCache            cache disque des sauvegardes analysées (seules les modifiées sont relues)
│       │   │   ├── ScanScheduler         scan au démarrage, périodique et en continu pendant le jeu (réglables à chaud)
│       │   │   ├── ScanResult, ScanListener   résultat d'un scan et abonnés (persistance)
│       │   │   ├── OwnerSource           tout ce qu'un scan a lu dans un fichier (pour la base)
│       │   │   ├── ArchiveService        déplacement des personnages, gestion des dossiers
│       │   │   ├── SaveFiles             fichiers d'un personnage, validation des noms
│       │   │   ├── GameProcess           détection de D2R.exe (tasklist)
│       │   │   └── Models                DTO renvoyés par l'API
│       │   ├── persistence/        # base de données (JPA)
│       │   │   ├── ScanStore             enregistre chaque scan, réécrit les seuls fichiers modifiés
│       │   │   ├── ScanRun               historique des scans
│       │   │   ├── SaveFileEntity        fichiers lus et leur signature
│       │   │   ├── CharacterEntity, StashEntity, StashTabEntity   personnages, coffres, onglets
│       │   │   ├── ItemEntity, ItemStatEntity   objets (sertis compris) et leurs stats brutes
│       │   │   └── ScanRunRepository     requêtes Spring Data
│       │   └── web/                # ApiController (REST), ApiExceptionHandler (erreurs { code, message })
│       ├── main/resources/
│       │   ├── application.properties
│       │   └── gamedata/           # excel/ (tables), strings/ (textes), codec/97, codec/99 (anciennes versions), licences
│       └── test/java/…             # tests unitaires, analyse des vraies sauvegardes
└── frontend/                       # application Vue 3
    ├── index.html, vite.config.ts (proxy /api), tsconfig.json, package.json
    └── src/
        ├── main.ts, App.vue        # en-tête, onglets, bandeaux, notifications, rafraîchissement auto
        ├── api.ts                  # client REST typé
        ├── store.ts                # état global (statut, révision, notifications)
        ├── i18n.ts                 # dictionnaires en / fr, formats de dates et de nombres
        ├── dialogs.ts              # dialogues de confirmation et de saisie, déplacement avec confirmation
        ├── itemIcons.ts            # images réelles : runes, gemmes, matériaux, charmes, bijoux, uniques et sets, objets de base
        ├── itemBadges.ts           # icônes d'état des objets (éthéré, sockets…), une règle par icône
        ├── classIcons.ts           # images, teintes et abréviations des classes, classe reconnue à son nom (en / fr)
        ├── freeSpace.ts            # place libre de l'inventaire et du coffre personnel (cases, objets rangeables)
        ├── itemTypeIcons.ts        # icône du type d'objet : image réelle ou pictogramme de catégorie
        ├── style.css               # thème sombre et couleurs des qualités d'objets
        ├── assets/classes/         # portraits des 8 classes (webp 100 × 100, remplaçables)
        ├── assets/items/           # icônes des runes, gemmes et matériaux (nommées par code d'objet)
        ├── assets/bases/           # images des objets de base et divers ; index.json : code d'objet → image
        ├── assets/charms/          # images des charmes (3 variantes par taille) ; index.json : unique → image
        ├── assets/jewelry/         # images des anneaux, amulettes et joyaux (variantes) ; index.json : unique → image
        ├── assets/uniques/         # images propres des uniques et des pièces de set ; index.json : unique / set → image
        └── components/
            ├── CharactersView.vue      grille des personnages, sélection, glisser
            ├── FolderSidebar.vue       dossiers (cibles de dépôt), création, renommage, suppression
            ├── CharacterDetail.vue     panneau de détail d'un personnage
            ├── CharacterLayout.vue     disposition équipement / inventaire / coffre personnel
            ├── ItemGrid.vue            grille d'objets à leur taille et position réelles (inventaire, coffres)
            ├── EquipmentDoll.vue       poupée d'équipement (personnage, mercenaire)
            ├── FreeSpacePanel.vue      place libre d'une mule (cases et objets qu'on peut encore ranger)
            ├── SizeSelect.vue          choix d'une taille d'objet, avec sa forme, pour la recherche de place sur les mules
            ├── StashDetail.vue         contenu d'un coffre partagé, par onglet
            ├── MoveMenu.vue            menu « Move to… »
            ├── ItemsView.vue           recherche, facettes, liste et aperçu des objets
            ├── ItemTooltip.vue         infobulle d'un objet, façon jeu (runes des mots runiques)
            ├── SetPanel.vue            objets du set de l'objet affiché et leurs propriétaires
            ├── UniquePanel.vue         exemplaires de l'objet unique affiché et leurs propriétaires
            ├── OwnerLink.vue           nom de personnage ou de coffre cliquable (ouvre sa fiche)
            ├── ItemBadges.vue          icônes d'état d'un objet dans les listes
            ├── ItemTypeIcon.vue        icône du type d'objet, dans toutes les listes d'objets
            ├── ItemSize.vue            taille de l'objet dans l'inventaire, sous sa fiche
            ├── BackupView.vue          onglet Sauvegardes : réglages et historique des copies
            ├── ScansView.vue           onglet Scans : réglages et historique des scans
            ├── HistoryPager.vue        pagination des historiques (20 / 50 / 100 par page)
            ├── SettingsDialog.vue      dossier des sauvegardes, langues (interface, objets), motif des mules
            └── DialogHost.vue          rendu des dialogues
```

## Architecture et fonctionnement

```
 Navigateur (Vue, :5173) ──/api──▶ Vite (proxy) ──▶ Spring Boot (127.0.0.1:8080)
                                                     │
        ┌────────────────────┬───────────────────┼──────────────────────────┐
        ▼                    ▼                   ▼                          ▼
  ScanScheduler ──▶    SaveLibrary          ArchiveService              AppSettings
  (démarrage,   scan ▶ parse ▶ describe   vérifie ▶ déplace ▶ invalide  dossier, langue,
   toutes les N min)     ▶ index               │                        intervalle
                       │        │              │
                       │        └──▶ ScanStore ──▶ base H2 / JDBC (JPA)
                       └────────── dossier des sauvegardes (.d2s, .d2i, sous-dossiers) ──┘
```

1. **Scan.** `SaveLibrary` parcourt le dossier racine et ses sous-dossiers directs. Il lit chaque `.d2s` avec `D2sParser` et `ItemParser`, chaque coffre partagé `.d2i` avec `D2iParser`.
2. **Description.** `ItemDescriber` transforme chaque objet en texte, dans la langue des objets, à partir des tables du jeu. Les emplacements et les onglets sont libellés dans la langue de l'interface. Côté front, les libellés de la fiche d'un objet (palier, défense, durabilité, serti, bonus d'ensemble…) suivent aussi la langue des objets (`tItem()`).
3. **Index.** Les objets décrits sont normalisés (accents et majuscules retirés) et indexés en mémoire. Les recherches et les facettes se calculent sur cet instantané.
4. **Déclenchement.** Un scan a lieu au démarrage (`STARTUP`), toutes les N minutes (`SCHEDULED`, 10 par défaut), en continu pendant que le jeu tourne (`LIVE`, vérification toutes les 2 s, scan seulement si une sauvegarde a changé), sur le bouton ⟳ (`MANUAL`), et après un déplacement ou un changement de dossier ou de langue (`CHANGE`). Entre deux scans, l'API sert l'instantané en mémoire. Seuls les fichiers dont la date ou la taille a changé sont relus ; les autres viennent d'un cache par fichier. Ce cache est enregistré sur disque (`~/.d2r-save-manager/parse-cache.bin`, à côté de `settings.json`). Au démarrage, seules les sauvegardes modifiées depuis le dernier lancement sont donc relues. Un personnage archivé ou restauré garde sa date et sa taille ; il est retrouvé par son nom sans être relu. Le cache est ignoré si le code d'analyse (paquet `parser`) a changé, ou si `ParseCache.FORMAT` est incrémenté. Pendant un scan, chaque `.d2s` / `.d2i` ne demande qu'un accès disque (date et taille), et les autres fichiers aucun : sous WSL, sur les vraies sauvegardes, le démarrage passe d'environ 2 s à 0,4 s. L'empreinte des `.d2s` et `.d2i` (chemin, date, taille) sert de numéro de révision.
5. **Persistance.** `ScanStore` enregistre chaque scan dans `scan_run`, puis recopie en base tout ce que le scan a lu (`OwnerSource` : fiche, lecture brute, objets, potions et objets sertis compris), fichier par fichier. Seuls les fichiers nouveaux ou modifiés sont réécrits, et les fichiers disparus sont retirés. Tout est réécrit si le dossier, une langue ou la version de l'application a changé. Une erreur de base est journalisée sans bloquer l'application.
6. **Synchronisation.** Le front interroge `/api/status` toutes les 10 secondes, et toutes les 2 secondes pendant que le jeu tourne. Quand un scan change la révision (par exemple après une partie), les vues se rechargent.
7. **Erreurs.** Toutes les erreurs sont renvoyées au format `{ code, message }`, avec un message dans la langue choisie. Une sauvegarde partiellement illisible reste affichée, avec un avertissement.

## Base de données

Par défaut, les données sont enregistrées dans une base **H2 embarquée** : `~/.d2r-save-manager/db/d2r.mv.db`. Le schéma est créé et mis à jour automatiquement par Hibernate.

| Table | Contenu |
|---|---|
| `scan_run` | un enregistrement par scan : date, durée, déclencheur, dossier, langue de l'interface (`language`) et des objets (`item_language`), version de l'application (`build`), empreinte, `changed`, fichiers réécrits (`written_files`) et retirés (`removed_files`), nombre de personnages, coffres, objets et erreurs. Seuls les 2 000 derniers scans sans changement sont conservés. |
| `save_file` | un enregistrement par fichier lu (`.d2s` ou `.d2i`) : `owner_id`, `owner_type` (`character` / `stash`), chemin, date, taille, `signature` (date, taille et, pour un personnage, liste de ses fichiers), erreur de lecture, nombre d'objets lus |
| `save_character` | personnages : dossier, classe, niveau, HC, mort, ladder, extension, version du jeu et de la sauvegarde, or, fichiers, erreur, date de sauvegarde écrite par le jeu (`last_save_time`), `has_mercenary`, `raw_item_count` (objets lus, potions comprises) |
| `shared_stash` | coffres partagés `.d2i` : fichier, date, onglets (`tab_count`, `normal_tabs`, `materials_tab`), objets, `raw_item_count`, erreur |
| `stash_tab` | chaque onglet lu dans un `.d2i`, vides et chronique compris : `stash_id`, `tab_index` (rang dans le fichier), `tab_type` (0 normal, 1 matériaux, 2 chronique) et `type_name`, `tab_number` (numéro affiché, onglets normaux), or, nombre d'objets, erreur |
| `item` | **tous** les objets lus. `listed` vaut `false` pour ceux que l'API ne liste pas : potions, piles vides de l'onglet matériaux, et objets sertis. Ces derniers ont leur propre ligne, rattachée par `parent_id` / `socket_index`, avec `location = 'socketed'`. Colonnes décrites : propriétaire, emplacement, `posx` / `posy`, code, nom, base, catégorie, qualité, palier, éthéré, sockets, niveau requis, défense, quantité, propriétés (une par ligne), et `json` (description complète). Colonnes brutes : `raw_flags`, `raw_mode`, `raw_body_location`, `raw_store_page`, `rawx` / `rawy`, `raw_compact`, `raw_quality`, `raw_file_index` (unique / pièce de set), `magic_prefix` / `magic_suffix`, `rare_name1` / `rare_name2`, `rare_prefixes` / `rare_suffixes`, `runeword_id`, `personalized_name`, `ear_name` / `ear_level`, `durability` / `max_durability`, `stack_size`, `quest_difficulty`, `filled_sockets`. Les noms et propriétés sont dans la langue des objets. |
| `item_stat` | stats brutes de chaque objet, sertis compris : `item_id`, `owner_id`, `stat_list` (`item`, `set1`…`set5` pour les bonus de set, `runeword`), `stat_id` et `stat_name` (ItemStatCost.txt), `layer` (paramètre : compétence, classe…), `stat_value` |

Écriture (`ScanStore`) : chaque scan ajoute une ligne à `scan_run`. Les fichiers dont la `signature` a changé, ou qui sont nouveaux, sont réécrits : toutes leurs lignes sont supprimées puis réinsérées. Les fichiers disparus (supprimés, ou déplacés, puisqu'ils changent alors d'identifiant) sont retirés. Les fichiers inchangés ne sont pas touchés. Tout est réécrit quand le dossier, une des deux langues ou la version des données change : `ScanStore.FORMAT` et la version de l'application (celle du pom, lue dans `META-INF/maven/…/pom.properties` du jar, `dev` sinon), par exemple `1-0.17.0`. Une simple recompilation ou un redémarrage ne réécrit donc que les fichiers modifiés. Si ce qui est écrit en base change sans nouvelle version, incrémente `FORMAT`. Le tout se fait dans une seule transaction. Une erreur de base est journalisée sans bloquer l'application. Les colonnes ajoutées à des tables existantes ont une valeur par défaut, pour que Hibernate puisse les créer sur une base déjà remplie.

Consulter la base : lancez avec `D2R_H2_CONSOLE=true ./start.sh`, puis ouvrez http://localhost:5173/h2-console/ (le front relaie la console vers le backend) ou http://localhost:8080/h2-console/. Sous WSL, seule l'adresse du front fonctionne depuis un navigateur Windows : le relais WSL écoute en IPv6 alors que le backend n'écoute que sur `127.0.0.1`. Elle est désactivée par défaut, car elle permet d'exécuter n'importe quelle requête depuis le navigateur. Elle demande l'URL JDBC `jdbc:h2:file:~/.d2r-save-manager/db/d2r` (avec le chemin complet si `~` n'est pas reconnu), l'utilisateur `sa` et un mot de passe vide. Comme H2 en mode fichier n'accepte qu'un processus à la fois, utilisez la console intégrée tant que l'application tourne. L'historique des scans est aussi exposé par `GET /api/scans`.

Utiliser une autre base : les pilotes PostgreSQL, MariaDB (aussi pour MySQL) et SQL Server sont inclus. Lancez par exemple avec `D2R_DB_URL=jdbc:postgresql://localhost:5432/d2r`, `D2R_DB_USER=…` et `D2R_DB_PASSWORD=…` (le setup Windows construit cette URL). Pour une autre base, ajoutez son pilote JDBC dans `backend/pom.xml`, en scope `runtime`. Ces bases n'ont pas été testées.

Tous les réglages `spring.datasource.*` et `spring.jpa.*` de Spring Boot sont utilisables (fichier `application.properties`, variables d'environnement, `--spring.datasource.url=…`).

## Scan automatique

L'intervalle se règle dans l'onglet **Scans**, de 0 à 1 440 minutes, 0 désactivant le scan automatique. Le changement s'applique immédiatement, sans redémarrage. Il est enregistré dans `settings.json`, qui l'emporte sur `D2R_SCAN_INTERVAL`. Le survol du bouton ⟳ affiche la date du dernier scan et celle du prochain. Le même onglet affiche le dernier et le prochain scan, et l'historique des scans, 20 par page (50 ou 100 au choix) : déclencheur, personnages, coffres et objets lus, fichiers réécrits en base, erreurs, durée. Comme pour les copies, chaque scan se déplie sur son détail : sauvegardes relues sur disque ou reprises du cache, réécriture complète de la base, et chaque personnage ou coffre ajouté, modifié, réécrit, retiré ou illisible (avec l'erreur).

**Scan en continu pendant que le jeu tourne.** Dès que D2R.exe est détecté, l'application vérifie les sauvegardes toutes les 2 secondes (réglable dans l'onglet, de 0 à 3 600 s, 0 = désactivé ; `D2R_LIVE_SCAN_SECONDS` donne la valeur par défaut). La vérification ne lit que la liste des fichiers, et la date et la taille des `.d2s` / `.d2i`. Si l'une a changé, seule la sauvegarde modifiée est relue (scan `LIVE`). Pendant ce temps, le front interroge l'état toutes les 2 secondes au lieu de 10, si bien qu'une sauvegarde écrite par le jeu apparaît dans l'interface en 2 à 4 secondes. Le survol du bouton ⟳ l'indique. Quand le jeu est fermé, on revient au scan toutes les N minutes.

Chaque sauvegarde relue est journalisée, avec la raison et la durée de lecture, par exemple `Personnage Ilda relu (modifié le 2026-12-06 23:04:12) en 3 ms`. Le dossier d'archive précède le nom (`MuleToto/Otsoko`), et les coffres partagés suivent le même format. Une sauvegarde illisible donne un avertissement. Au premier lancement, cache vide, ces lignes passent en DEBUG pour ne pas en écrire une par sauvegarde. Chaque scan se termine par un bilan : `Scan (LIVE) : … (1 fichiers relus, 90 repris du cache)`. Les journaux sont dans `.run/backend.log` avec `start.sh`.

## Copie des sauvegardes

L'onglet **Sauvegardes** copie tout le dossier des sauvegardes, dossiers d'archive compris, dans `<dossier des copies>/AAAAMMJJ` (la date du jour, par exemple `D:\D2R Backups\20261207`). Si ce dossier existe déjà, seuls les fichiers nouveaux ou modifiés (taille ou date différente) sont copiés : les copies d'une même journée mettent à jour le même dossier. Rien n'est jamais supprimé, ni dans les sauvegardes ni dans les copies. Les dossiers cachés, comme `.git`, sont ignorés.

Réglages (enregistrés dans `settings.json`, appliqués sans redémarrage) :
- **activation** et **dossier des copies** : un chemin absolu, en dehors du dossier des sauvegardes (sinon le scan prendrait les copies pour des dossiers d'archive). Sous WSL, un chemin Windows comme `F:\Sauvegardes` est accepté : il désigne `/mnt/f/Sauvegardes` ;
- **au démarrage de l'application** ;
- **pendant le jeu** : une copie au lancement de D2R.exe, puis toutes les N minutes (30 par défaut, 0 = aucune), et une à sa fermeture ;
- **chaque jour à** une heure fixe (22:00 par défaut, heure locale), que le jeu soit lancé ou non ;
- **git** : après chaque copie, si la copie automatique est activée (la case du haut) et que le dossier des sauvegardes est dans un dépôt git, ses modifications sont commitées, puis poussées si la branche suit une branche distante. Décochée, la copie automatique désactive aussi git, même pour **Copier maintenant**. L'onglet affiche le dépôt détecté, sa branche et sa branche distante ; la case n'est cochable que si un dépôt est trouvé. Le **message du commit** est modifiable : `{date}` (07/12/2026), `{time}` (22:00:00) et `{trigger}` (le déclencheur : Démarrage, Quotidienne, Manuelle…) y sont remplacés, avec un aperçu sous le champ. Par défaut : « Sauvegarde D2R du {date} à {time} ({trigger}) » ; un champ vide revient à ce message (bouton **Message par défaut**). Une seule ligne, 200 caractères au plus.

**Git, en détail.** Seul le dossier des sauvegardes est commité, même s'il n'est qu'une partie du dépôt : `git add --all -- .` puis `git commit -- .` depuis ce dossier ; un fichier indexé ailleurs dans le dépôt n'est pas emporté. Rien n'est commité s'il n'y a pas de changement. Le push n'a lieu que s'il y a des commits à envoyer, y compris ceux d'un push précédent qui a échoué : il est donc retenté à la copie suivante. C'est la commande `git` de la machine qui est utilisée (ou celle de `D2R_GIT` : le setup Windows embarque MinGit), avec sa configuration (`user.name`, `user.email`), ses identifiants et ses clés SSH. Chaque appel passe `-c safe.directory=*` (dossier appartenant à un autre compte) et `-c core.autocrlf=false` (les fichiers ne sont jamais transformés) ; sans `user.email` configuré, le commit est signé « D2R Save Manager ». Une **clé SSH** (chemin d'une clé privée sans phrase de passe), réglée dans l'onglet, sert au push quand le compte qui fait tourner l'application n'a pas les vôtres (`GIT_SSH_COMMAND`, empreinte du serveur gardée dans `known_hosts` du dossier de données) ; aucune question n'est posée (`GIT_TERMINAL_PROMPT=0`, pas de terminal), et une commande est arrêtée après 60 s (180 s pour le push). Le commit / push a lieu même si la copie a échoué (dossier des copies inaccessible), mais jamais quand la copie automatique est désactivée. Une deuxième ligne du message de commit indique « D2R Save Manager (<déclencheur>) ». Le service Windows tourne sous le compte système, qui n'a pas vos clés SSH ni votre configuration git : le setup fournit git, et la clé SSH se règle dans l'onglet ([doc/installation/windows-service.md](doc/installation/windows-service.md#commit--push-des-sauvegardes-git)). Le conteneur Linux n'a pas git.

Le bouton **Copier maintenant** lance une copie immédiate. L'historique liste les copies, 20 par page (50 ou 100 au choix), avec pages précédente / suivante : date, déclencheur, dossier daté (« nouveau dossier » s'il vient d'être créé), fichiers copiés et leur taille, fichiers à jour, échecs, durée. Avec l'option git, un badge donne le résultat : « rien à commiter », « commit 6cf7cd7 », « 6cf7cd7 poussé », « commit 6cf7cd7, push en échec » ou « erreur ». Une ligne se déplie pour montrer les fichiers copiés et le message de git. Chaque fichier est copié dans un fichier temporaire, puis renommé : une copie interrompue ne laisse pas de fichier tronqué. Après un échec, le fichier temporaire est supprimé ; s'il ne peut pas l'être, la raison de l'échec l'indique.

Le service Windows tourne sous le compte système : un lecteur réseau monté par l'utilisateur ne lui est pas accessible. Dans le conteneur Linux (Podman), le dossier des copies est `/backups`, monté sur le dossier choisi à l'installation.

## Langue

Par défaut, l'interface est en **français** et les objets en **anglais**. Deux réglages indépendants, dans ⚙ Réglages, choisissent le français ou l'anglais.

- **Interface language** (langue de l'interface) s'applique :
  - aux textes du site ;
  - aux emplacements, aux onglets des coffres et aux noms de classes ;
  - aux messages d'erreur.
- **Item language** (langue des objets) s'applique aux noms, types, propriétés et bonus de set des objets, tirés des fichiers de langue du jeu. Elle s'applique aussi au texte sur lequel porte la recherche.

On peut ainsi garder les noms d'objets anglais, ceux du jeu et des sites de référence, avec une interface en français, ou tout passer dans la même langue.

Les deux réglages sont enregistrés dans `~/.d2r-save-manager/settings.json` (`language` et `itemLanguage`). Ils l'emportent sur `D2R_LANGUAGE` et `D2R_ITEM_LANGUAGE`. Sans langue des objets enregistrée, par exemple avec d'anciens réglages, les objets sont en anglais.

La recherche porte sur les textes de la langue des objets. On cherchera par exemple `"all resistances"` en anglais et `"toutes les résistances"` en français. Les exemples proposés dans l'onglet Items suivent cette langue.

## Archivage : ce qui est déplacé

Un personnage `Nom` est constitué des fichiers `Nom.d2s`, `.key`, `.keyo`, `.ctl`, `.ctlo`, `.map` et `.ma0`, `.ma1`… Ce sont ces fichiers qui sont déplacés. Les filtres de butin `.fltr` sont communs à tous les personnages et restent en place.

Chaque sous-dossier direct du dossier des sauvegardes est un dossier d'archive. Les dossiers cachés, comme `.git`, sont ignorés.

Sécurités :

- Si **D2R.exe est lancé**, le déplacement est refusé, car le jeu pourrait réécrire les fichiers. L'interface propose alors de forcer.
- Aucun fichier n'est écrasé. Un conflit de nom, par exemple un personnage du même nom déjà actif, bloque toute l'opération.
- Toutes les vérifications ont lieu avant le premier déplacement. Si une erreur survient pendant le déplacement, les fichiers déjà déplacés sont remis à leur place.
- Seul un dossier vide peut être supprimé. Les noms de dossiers sont validés pour rester compatibles avec Windows.
- Le serveur n'écoute que sur `127.0.0.1`.

## Syntaxe de recherche des objets

| Exemple | Signification |
|---|---|
| `shako` | objets dont un mot commence par « shako » (accents et majuscules ignorés) |
| `fire resist` | les deux termes (ET) |
| `ber \| jah` | l'un ou l'autre (OU) |
| `ring -magic` | exclut « magic » |
| `"faster run/walk"` | expression exacte |

La recherche porte sur le nom, le type de base, les propriétés, les objets enchâssés et le propriétaire.

## API REST

| Méthode | Route | Description |
|---|---|---|
| GET | `/api/status` | état (dossier, `language`, `itemLanguage`, jeu lancé, compteurs, révision, dernier et prochain scan) |
| GET / PUT | `/api/settings` | dossier des sauvegardes, `language` (interface) et `itemLanguage` (objets), `en` ou `fr`, `scanIntervalMinutes`, `liveScanSeconds`, `muleRegex` |
| POST | `/api/rescan` | relit les sauvegardes et enregistre le scan |
| GET | `/api/scans?page=&size=` | historique des scans, page par page (20 par défaut, 100 au plus) |
| GET / PUT | `/api/backup` | réglages de la copie des sauvegardes (`enabled`, `dir`, `onStartup`, `gameIntervalMinutes`, `dailyTime`, `git`, `gitMessage`, `gitSshKey`), état (prochaines copies, dernière copie, dépôt git détecté `gitRepo`) |
| GET | `/api/backup/runs?page=&size=` | historique des copies, page par page (20 par défaut, 100 au plus) |
| POST | `/api/backup/run` | copie immédiate dans le dossier daté du jour |
| GET / POST | `/api/folders` | liste / création des dossiers d'archive |
| PATCH / DELETE | `/api/folders/{nom}` | renommage / suppression (dossier vide) |
| GET | `/api/characters`, `/api/character?folder=&name=` | personnages, détail (objets ; pour les objets équipés, `x` = numéro d'emplacement ; `hiddenCells` = cases prises par les potions) |
| POST | `/api/characters/move` | `{characters:[{folder,name}], target, createTarget, force}` |
| GET | `/api/stashes`, `/api/stash?id=` | coffres partagés |
| GET | `/api/set?key=` | objets d'un set (`setKey` d'un objet) et leurs propriétaires |
| GET | `/api/unique?id=` | exemplaires d'un objet unique (`uniqueId` d'un objet) et leurs propriétaires |
| GET | `/api/items?q=&category=&code=&quality=&scope=&owner=&ethereal=&minSockets=&sort=&page=&size=` | recherche d'objets paginée, avec facettes ; `entries` regroupe les exemplaires d'un même unique, objet de set ou mot runique, `total` compte les objets et `entryTotal` les lignes ; `code` (codes de base séparés par des virgules) restreint la catégorie à un type de base, et `codes` donne les types de base de la catégorie choisie avec leur nombre |

## Formats pris en charge et limites

- Sauvegardes `.d2s` des versions 97 à 105 (D2R 1.0 à Reign of the Warlock) et coffres partagés `.d2i`.
- Les bonus apportés par les gemmes et les runes enchâssées ne sont pas ajoutés aux propriétés de l'objet parent. Les objets enchâssés sont listés à part, et les mots runiques affichent bien leurs propres propriétés.
- Le niveau requis tient compte de la base, des uniques et des sets, mais pas des affixes magiques ou rares.
- Le démarrage sous Windows natif (`start.cmd`) n'a pas été testé. Le projet a été validé sous WSL.

## Tests

```bash
cd backend && ./mvnw test                                           # tests unitaires
D2R_SAVES_DIR=/chemin/vers/saves ./mvnw test -Dtest=RealSavesTest   # analyse toutes les sauvegardes réelles
```

Le projet suit une stratégie de test stricte, décrite dans [doc/developpement/testing.md](doc/developpement/testing.md) :
- développement en TDD (rouge, vert, refactorisation) ;
- 100 % de couverture des lignes et des branches comme plancher, vérifié par JaCoCo côté backend et par Vitest côté front ;
- tests de mutation PIT sur le code qui écrit sur le disque et sur les parseurs (avec quelques copies de vraies sauvegardes comme données de test).

Aucune barrière n'a de seuil. Chacune compare son rapport à un registre versionné, ligne à ligne : la dette existante y était inscrite, et ce registre ne peut que rétrécir. Depuis le 2026-12-08, les trois registres sont vides : backend et front sont couverts à 100 % (lignes et branches) et aucun mutant PIT ne survit.

```bash
cd backend && ./mvnw verify               # tests, couverture, mutations et barrières
cd frontend && npm run test:coverage      # tests Vitest, couverture et barrière
```

Sur GitHub, la CI (`.github/workflows/ci.yml`) lance ces deux barrières et la compilation du front à chaque push sur `main` et à chaque pull request. Le push d'un tag de version (`0.15`…) déclenche `release.yml` : CI complète, puis construction du setup Windows et de l'archive Linux, publiés dans une release GitHub ([doc/developpement/development.md](doc/developpement/development.md#ci-et-release-github-actions)).

La première version a été validée sur un jeu réel de 89 personnages et 3 412 objets, sans aucune erreur de lecture.

## Historique des versions

### 0.17

- **Or.**
  - Fiche personnage : deux pastilles explicites, « Or sur le personnage » et « Or dans le coffre personnel », sur une ligne à part sous les pastilles d'état (Mule, Archivé…).
  - Coffre partagé : pastille « Or dans le coffre » (somme de l'or des onglets du `.d2i`).
- **Cartes des coffres partagés** : pastilles Runes, Gemmes, Matériaux (piles comptées par quantité), Uniques, Sets, Mots runiques et Or, masquées à 0.
- **Fiche personnage** : navigation au clavier (↑ / ↓) dans la liste des objets, comme dans l'onglet Objets, avec défilement pour garder l'objet visible.
- **Tests.** Backend : 234 tests (`GitSync` vérifié quelle que soit la machine, compteurs des coffres partagés sur une sauvegarde de référence). Front : 323 tests.

### 0.16

- **Git intégré au setup Windows.** Le setup embarque MinGit (Git for Windows portable) dans `{app}\git` ; le service l'utilise (`D2R_GIT`), sans git à installer. L'application passe `safe.directory` (dossier des sauvegardes appartenant à l'utilisateur, pas au compte système) et `core.autocrlf=false` (fichiers jamais transformés), et signe le commit « D2R Save Manager » si le dépôt n'a pas d'identité.
- **Clé SSH pour le push** : nouveau champ « Clé SSH (push) » dans l'onglet Sauvegardes (chemin d'une clé privée sans phrase de passe, `gitSshKey`), nécessaire au service Windows, qui n'a pas les clés de l'utilisateur.
- **Interface.**
  - Liste des personnages : boutons **Tout cocher** / **Tout décocher** encadrés, avec icône, regroupés sur leur propre ligne quand une fiche est ouverte.
  - Tous les boutons à texte sont encadrés (« Message par défaut », « Annuler », « Réinitialiser les filtres », exemples de recherche) ; le style discret est réservé aux boutons à icône.
  - Onglet Objets : avec ↑ / ↓, la liste défile pour garder l'objet sélectionné visible.
- **CI** : actions d'artefacts en Node 24 (`upload-artifact@v7`, `download-artifact@v8`).
- **Tests.** Backend : 222 tests ; `GitSync` couvert à 100 % et tous ses mutants tués, `ApiController` testé pour `/api/backup`. Front : 307 tests.

### 0.15.1

- **Release GitHub.** Le dépôt git est en SHA-256, que `actions/checkout` ne sait pas lire : chaque job récupère le code lui-même. `installer/windows/build.sh` sous Git Bash : `MSYS_NO_PATHCONV` ne s'applique plus qu'à l'appel d'Inno Setup (exporté pour tout le script, il empêchait Maven de démarrer). La 0.15 n'a pas eu de release GitHub ; la 0.15.1 est la première publiée par le workflow.

### 0.15

- **Interface.**
  - Fiche d'un personnage : deux colonnes dès le haut, la disposition à gauche (à la largeur de son contenu) et l'aperçu de l'objet à droite (360 px), bien séparés.
  - Onglet Objets : le cadre d'aperçu prend la hauteur de la description de l'objet.
  - Liste des personnages : boutons **Tout sélectionner** et **Tout désélectionner** toujours visibles dans la barre d'outils (les filtres sont respectés).
  - Coffres partagés : cartes empilées, de même largeur, avec le nom en entier.
  - Les messages d'erreur sont en rouge, d'une seule couleur (`--error`, classe `.error-text`), dont « Commande git introuvable… » de l'onglet Sauvegardes.
  - L'objet sélectionné dans les grilles et la poupée d'équipement est entouré de rouge au lieu de jaune.
- **CI et release GitHub** (`.github/workflows/`) : `mvn verify`, `npm run test:coverage` et `npm run build` à chaque push sur `main` et à chaque pull request. Le push d'un tag de version relance la CI, construit le setup Windows et l'archive Linux et les publie dans une release GitHub. `installer/windows/build.sh` fonctionne aussi sous Git Bash (Windows natif).
- **Tests.** Backend : 188 tests ; `ArchiveService`, `SaveFiles` et `AppSettings` couverts à 100 % et tous leurs mutants tués (34 lignes de dette en moins). Front : 298 tests ; `CharacterLayout`, `FolderSidebar` et `ScansView` couverts à 100 %, 7 fichiers restent au registre.

### 0.14

- **Stratégie de test** ([doc/developpement/testing.md](doc/developpement/testing.md)).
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

### 0.13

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

### 0.12

- **Installation Linux sous Podman.**
  - Docker et `docker compose` sont remplacés par **Podman sans root** : `install.sh` écrit une unité Quadlet (`~/.config/containers/systemd/d2r-save-manager.container`) et l'application tourne comme service systemd de l'utilisateur (`systemctl --user status d2r-save-manager`), redémarré après un plantage et lancé avec la machine (`loginctl enable-linger`).
  - Le conteneur garde l'UID de l'utilisateur (`UserNS=keep-id`) ; pas de réétiquetage SELinux des dossiers montés ; chemins avec espaces acceptés.
  - `app.env` est lu tel quel : le mot de passe de la base peut contenir tous les caractères (apostrophe comprise). Base sur la machine hôte : `host.containers.internal`.
  - `Dockerfile` devient `Containerfile` (`podman build --format docker`), `.dockerignore` devient `.containerignore`, `docker-compose.yml` disparaît. `doc/linux-docker.md` devient `doc/installation/linux-podman.md`.
  - Une installation Docker précédente est arrêtée et remplacée, ses données et réglages sont repris.
- **Poupée d'équipement.** Un objet plus petit que son emplacement garde sa taille d'inventaire, centré : une arme 1 × 3 ou 1 × 4, ou un bouclier 2 × 2, n'est plus étiré dans l'emplacement de main de 2 × 4.

### 0.11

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

### 0.10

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

### 0.9

- **Recherche de place sur les mules.**
  - Dans la liste des personnages, le sélecteur **Place pour** propose les tailles 1×1 à 2×4, chacune avec sa forme dessinée case par case.
  - Il ne garde que les mules où un objet de cette taille tient encore, de la plus libre à la moins libre.
  - Chaque carte affiche un badge vert, avec la forme et le nombre d'emplacements (« 11 places libres »), calculé comme dans le bandeau de place libre de la mule.
  - Le sélecteur est un composant fait maison (`SizeSelect`), pilotable au clavier.

### 0.8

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

### 0.7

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

### 0.6

- **Mercenaire.** Dans le layout d'un personnage joué, une poupée **Mercenary** montre l'équipement du mercenaire (arme, tête, torse, main gauche), cliquable comme le reste. Elle s'affiche dès que le personnage a un mercenaire, même sans équipement, jamais pour une mule. Nouveau champ `hasMercenary` dans la fiche d'un personnage. La poupée d'équipement est devenue un composant réutilisable (`EquipmentDoll`).
- **Mules.**
  - Le groupe « Equipment » de la liste est replié par défaut.
  - L'état des groupes est mémorisé à part pour les mules.
  - Dans le bandeau de place libre, chaque taille d'objet (1×1 à 2×4) est dessinée case par case.
- **Console H2.** Elle est aussi accessible par le front (http://localhost:5173/h2-console/), ce qui la rend joignable depuis un navigateur Windows quand l'application tourne sous WSL.

### 0.5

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

### 0.4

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

### 0.3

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

### 0.2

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

### 0.1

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

### Première version (non taguée)

Première version :
- liste et détail des personnages ;
- archivage par glisser-déposer, avec ses sécurités ;
- index et recherche plein texte de tous les objets ;
- lecture des `.d2s` v97 à v105 et des `.d2i` ;
- interface en anglais (par défaut) ou en français ;
- lancement en une commande.

## Sources et licences

Les tables de jeu (`backend/src/main/resources/gamedata`) proviennent de :

- [ResurrectedTrader/D2ItemToolkit](https://github.com/ResurrectedTrader/D2ItemToolkit) (MIT) : tables Excel et chaînes de RotW ;
- [ResurrectedTrader/d2s-rs](https://github.com/ResurrectedTrader/d2s-rs) (MIT) : tables de décodage des anciennes versions ;
- [pinkufairy/D2R-Excel](https://github.com/pinkufairy/D2R-Excel) : référence des tables Excel de D2R.

Les icônes des runes viennent de [JudgeHype](https://diablo2.judgehype.com/objets-magiques-runes1/) (converties en PNG à fond transparent), celles des gemmes et des matériaux de [diablo2.io](https://diablo2.io/misc/) (voir `frontend/src/assets/items/README.md`). Les images des armes, armures et objets divers viennent de [diablo2.io](https://diablo2.io/base/) (voir `frontend/src/assets/bases/README.md`), ainsi que celles des charmes, anneaux, amulettes et joyaux et les images propres des uniques et des objets de set (voir `frontend/src/assets/charms/README.md`, `frontend/src/assets/jewelry/README.md` et `frontend/src/assets/uniques/README.md`). Les portraits des classes sont ceux du jeu, fournis par l'utilisateur (`frontend/src/assets/classes/`).

Le setup Windows embarque [MinGit](https://github.com/git-for-windows/git) (Git for Windows portable, GPLv2 ; licence et sources : `{app}\git\LICENSE.txt` et le dépôt git-for-windows), pour le commit / push des sauvegardes.

Les licences sont incluses dans `gamedata/`. Diablo II: Resurrected est une marque de Blizzard Entertainment. Ce projet n'y est pas affilié.
