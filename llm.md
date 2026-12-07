# D2R Save Manager

> Gestionnaire local de sauvegardes de **Diablo II: Resurrected**. Il comprend un backend Java 27 / Spring Boot et un front Vue 3 / TypeScript. Le backend lit les sauvegardes `.d2s` et les coffres partagés `.d2i`, décrit les objets comme le jeu (en ou fr), les indexe pour la recherche et archive les personnages dans des dossiers invisibles pour le jeu.

Ce fichier est l'index de la documentation technique, à lire en premier par un LLM. Chaque lien mène à un document du dossier [doc/](doc/), consacré à un seul sujet.

## Documentation

- [Vue d'ensemble](doc/overview.md) : technologies, ports, formats lus, flux général.
- [Architecture](doc/architecture.md) : arborescence backend et front, rôle de chaque paquet, cycle de scan (cache, instantané, révision), copie des sauvegardes.
- [Modèle de données](doc/data-model.md) : DTO JSON (`DescribedItem`, `ItemRecord`, `CharacterDetail`, `ItemPage`…), valeurs de `location`, sens de `x`/`y`, emplacements d'équipement.
- [API REST](doc/api.md) : routes `/api/*` (dont copie des sauvegardes `/api/backup`), paramètres, syntaxe de recherche.
- [Règles métier](doc/business-rules.md) : archivage sans perte, dossiers, potions masquées, mules, copie des sauvegardes, deux langues, priorité des réglages, limites connues.
- [Front](doc/frontend.md) : vues et composants Vue, fiche personnage (layout, place libre des mules), navigation, i18n.
- [Base de données](doc/database.md) : tables, écriture des scans, console H2, autre base JDBC.
- [Configuration](doc/configuration.md) : variables d'environnement, propriété JVM, `settings.json`.
- [Développement](doc/development.md) : construire, lancer, tester sans toucher aux vraies sauvegardes.
- [Stratégie de test](doc/testing.md) : TDD, barrières de couverture (JaCoCo, Vitest) et de mutations (PIT, dont les parseurs), registres de dette, agents orchestrés (développeurs Opus, runners Haiku 5.5).
- [Installation Linux (Podman)](doc/linux-podman.md) : image, service Quadlet (systemd de l'utilisateur), `install.sh` / `uninstall.sh`, options, migration depuis Docker, archive d'installation.
- [Setup Windows et service](doc/windows-service.md) : setup Inno Setup, service WinSW, Java embarqué (jlink), paramètres du setup, installation silencieuse, construction.
- [Pistes d'amélioration](doc/roadmap.md) : fonctionnalités, interface et qualité envisagées (feuille de route, cases à cocher).

## Autres documents

- [README.md](README.md) : présentation et guide d'utilisation pour les humains, historique des versions.
- [CLAUDE.md](CLAUDE.md) : consignes de travail pour Claude Code (règles impératives, conventions, pièges).
