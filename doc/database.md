# Base de données

[← Index](../llm.md)

Persistance des scans (`persistence/`). L'API sert un instantané en mémoire. La base garde l'historique des scans et une copie de tout ce qui a été lu dans les sauvegardes, mise à jour fichier par fichier.

Par défaut, les données sont enregistrées dans une base **H2 embarquée** : `~/.d2r-save-manager/db/d2r.mv.db`. Le schéma est créé et mis à jour automatiquement par Hibernate.

| Table | Contenu |
|---|---|
| `scan_run` | un enregistrement par scan : date, durée, déclencheur, dossier, langue de l'interface (`language`) et des objets (`item_language`), version de l'application (`build`), empreinte, `changed`, fichiers réécrits (`written_files`) et retirés (`removed_files`), nombre de personnages, coffres, objets et erreurs. Seuls les 2 000 derniers scans sans changement sont conservés. |
| `save_file` | un enregistrement par fichier lu (`.d2s` ou `.d2i`) : `owner_id`, `owner_type` (`character` / `stash`), chemin, date, taille, `signature` (date, taille et, pour un personnage, liste de ses fichiers), erreur de lecture, nombre d'objets lus |
| `save_character` | personnages : dossier, classe, niveau, HC, mort, ladder, extension, version du jeu et de la sauvegarde, or, fichiers, erreur, date de sauvegarde écrite par le jeu (`last_save_time`), `has_mercenary`, `raw_item_count` (objets lus, potions comprises) |
| `shared_stash` | coffres partagés `.d2i` : fichier, date, onglets (`tab_count`, `normal_tabs`, `materials_tab`), objets, `raw_item_count`, erreur |
| `stash_tab` | chaque onglet lu dans un `.d2i`, vides et chronique compris : `stash_id`, `tab_index` (rang dans le fichier), `tab_type` (0 normal, 1 matériaux, 2 chronique) et `type_name`, `tab_number` (numéro affiché, onglets normaux), or, nombre d'objets, erreur |
| `item` | **tous** les objets lus. `listed` vaut `false` pour ceux que l'API ne liste pas : potions, piles vides de l'onglet matériaux, et objets sertis. Ces derniers ont leur propre ligne, rattachée par `parent_id` / `socket_index`, avec `location = 'socketed'`. Colonnes décrites : propriétaire, emplacement, `posx` / `posy`, code, nom, base, catégorie, qualité, palier, éthéré, sockets, niveau requis, défense, quantité, propriétés (une par ligne), et `json` (description complète). Colonnes brutes : `raw_flags`, `raw_mode`, `raw_body_location`, `raw_store_page`, `rawx` / `rawy`, `raw_compact`, `raw_quality`, `raw_file_index` (unique / pièce de set), `magic_prefix` / `magic_suffix`, `rare_name1` / `rare_name2`, `rare_prefixes` / `rare_suffixes`, `runeword_id`, `personalized_name`, `ear_name` / `ear_level`, `durability` / `max_durability`, `stack_size`, `quest_difficulty`, `filled_sockets`, `raw_graphic` (variante d'image, -1 si absente). Les noms et propriétés sont dans la langue des objets. |
| `item_stat` | stats brutes de chaque objet, sertis compris : `item_id`, `owner_id`, `stat_list` (`item`, `set1`…`set5` pour les bonus de set, `runeword`), `stat_id` et `stat_name` (ItemStatCost.txt), `layer` (paramètre : compétence, classe…), `stat_value` |

Consulter la base : lancez avec `D2R_H2_CONSOLE=true ./start.sh`, puis ouvrez http://localhost:5173/h2-console/ (le front relaie la console vers le backend) ou http://localhost:8080/h2-console/. Sous WSL, seule l'adresse du front fonctionne depuis un navigateur Windows : le relais WSL écoute en IPv6 alors que le backend n'écoute que sur `127.0.0.1`. Elle est désactivée par défaut, car elle permet d'exécuter n'importe quelle requête depuis le navigateur. Elle demande l'URL JDBC `jdbc:h2:file:~/.d2r-save-manager/db/d2r` (avec le chemin complet si `~` n'est pas reconnu), l'utilisateur `sa` et un mot de passe vide. Comme H2 en mode fichier n'accepte qu'un processus à la fois, utilisez la console intégrée tant que l'application tourne. L'historique des scans est aussi exposé par `GET /api/scans`.

Utiliser une autre base, par exemple PostgreSQL :

1. ajoutez son pilote JDBC dans `backend/pom.xml`, par exemple `org.postgresql:postgresql` en scope `runtime` ;
2. lancez avec `D2R_DB_URL=jdbc:postgresql://localhost:5432/d2r`, `D2R_DB_USER=…` et `D2R_DB_PASSWORD=…`.

Tous les réglages `spring.datasource.*` et `spring.jpa.*` de Spring Boot sont utilisables (fichier `application.properties`, variables d'environnement, `--spring.datasource.url=…`).

Écriture (`ScanStore`) : chaque scan ajoute une ligne à `scan_run`. Les fichiers dont la `signature` a changé, ou qui sont nouveaux, sont réécrits : toutes leurs lignes sont supprimées puis réinsérées. Les fichiers disparus (supprimés, ou déplacés, puisqu'ils changent alors d'identifiant) sont retirés. Les fichiers inchangés ne sont pas touchés. Tout est réécrit quand le dossier, une des deux langues ou la version de l'application (date et taille du jar) change. Le tout se fait dans une seule transaction. Une erreur de base est journalisée sans bloquer l'application. Les colonnes ajoutées à des tables existantes ont une valeur par défaut, pour que Hibernate puisse les créer sur une base déjà remplie.
