# Base de données

[← Index](../llm.md)

Persistance des scans (`persistence/`). L'API sert un instantané en mémoire. La base garde l'historique des scans et une copie du dernier état.

Par défaut, les données sont enregistrées dans une base **H2 embarquée** : `~/.d2r-save-manager/db/d2r.mv.db`. Le schéma est créé et mis à jour automatiquement par Hibernate.

| Table | Contenu |
|---|---|
| `scan_run` | un enregistrement par scan : date, durée, déclencheur, dossier, langue, empreinte, `changed`, nombre de personnages, coffres, objets et erreurs. Seuls les 2 000 derniers scans sans changement sont conservés. |
| `save_character` | personnages du dernier scan ayant changé quelque chose : dossier, classe, niveau, HC, ladder, version, or, fichiers, erreur |
| `shared_stash` | coffres partagés `.d2i` |
| `item` | objets : propriétaire, emplacement, code, nom, base, qualité, éthéré, sockets, niveau requis, propriétés (une par ligne), et description complète en JSON. Les noms et propriétés sont dans la langue des objets au moment du scan. |

Consulter la base : lancez avec `D2R_H2_CONSOLE=true ./start.sh`, puis ouvrez http://localhost:8080/h2-console. Elle est désactivée par défaut, car elle permet d'exécuter n'importe quelle requête depuis le navigateur. Elle demande l'URL JDBC `jdbc:h2:file:~/.d2r-save-manager/db/d2r` (avec le chemin complet si `~` n'est pas reconnu), l'utilisateur `sa` et un mot de passe vide. Comme H2 en mode fichier n'accepte qu'un processus à la fois, utilisez la console intégrée tant que l'application tourne. L'historique des scans est aussi exposé par `GET /api/scans`.

Utiliser une autre base, par exemple PostgreSQL :

1. ajoutez son pilote JDBC dans `backend/pom.xml`, par exemple `org.postgresql:postgresql` en scope `runtime` ;
2. lancez avec `D2R_DB_URL=jdbc:postgresql://localhost:5432/d2r`, `D2R_DB_USER=…` et `D2R_DB_PASSWORD=…`.

Tous les réglages `spring.datasource.*` et `spring.jpa.*` de Spring Boot sont utilisables (fichier `application.properties`, variables d'environnement, `--spring.datasource.url=…`).

Écriture : `ScanStore` ajoute une ligne à `scan_run` à chaque scan. Il remplace `save_character`, `shared_stash` et `item` dans une seule transaction, et seulement si l'empreinte (qui intègre les deux langues), le dossier ou la langue ont changé. Une erreur de base est journalisée sans bloquer l'application.
