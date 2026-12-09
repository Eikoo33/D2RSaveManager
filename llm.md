# D2R Save Manager

> Gestionnaire local de sauvegardes de **Diablo II: Resurrected**. Il comprend un backend Java 27 / Spring Boot et un front Vue 3 / TypeScript. Le backend lit les sauvegardes `.d2s` et les coffres partagés `.d2i`, décrit les objets comme le jeu (en ou fr), les indexe pour la recherche et archive les personnages dans des dossiers invisibles pour le jeu.

Ce fichier est l'index de la documentation technique, à lire en premier par un LLM. Chaque lien mène à un document du dossier [doc/](doc/), consacré à un seul sujet et rangé dans un sous-dossier par nature : fonctionnel, technique, développement, installation, migration, versions.

## Documentation

### Fonctionnel ([doc/fonctionnel/](doc/fonctionnel/))

Ce que fait l'application et ce qu'elle fera.

- [Spécification fonctionnelle](doc/fonctionnel/specification-fonctionnelle.md) : ce que fait l'application vu de l'utilisateur, en exigences numérotées (`EF-…`, `RG-…`, `ENF-…`) : scan, personnages, mules, coffres, objets, recherche, archivage, copies et git, réglages, langues, base, limites.
- [Règles métier](doc/fonctionnel/business-rules.md) : archivage sans perte, dossiers, potions masquées, mules, copie des sauvegardes, deux langues, priorité des réglages, limites connues.
- [Pistes d'amélioration](doc/fonctionnel/roadmap.md) : fonctionnalités, interface et qualité envisagées (feuille de route, cases à cocher).

### Technique ([doc/technique/](doc/technique/))

Comment l'application est construite.

- [Vue d'ensemble](doc/technique/overview.md) : technologies, ports, formats lus, flux général.
- [Architecture](doc/technique/architecture.md) : arborescence backend et front, rôle de chaque paquet, cycle de scan (cache, instantané, révision), copie des sauvegardes.
- [Modèle de données](doc/technique/data-model.md) : DTO JSON (`DescribedItem`, `ItemRecord`, `CharacterDetail`, `ItemPage`…), valeurs de `location`, sens de `x`/`y`, emplacements d'équipement.
- [API REST](doc/technique/api.md) : routes `/api/*` (dont copie des sauvegardes `/api/backup`), paramètres, syntaxe de recherche.
- [Contrat OpenAPI](doc/technique/openapi.yaml) : contrat OpenAPI 3.1 de l'API (routes, paramètres, schémas des DTO, codes d'erreur), validé contre les golden de l'API ; référence du backend Rust.
- [Front](doc/technique/frontend.md) : vues et composants Vue, fiche personnage (layout, place libre des mules), navigation, i18n.
- [Base de données](doc/technique/database.md) : tables, écriture des scans, console H2, autre base JDBC (backend Java ; le backend Rust n'a plus de base).
- [Configuration](doc/technique/configuration.md) : variables d'environnement, propriété JVM, `settings.json`.

### Développement ([doc/developpement/](doc/developpement/))

Construire, lancer et tester.

- [Développement](doc/developpement/development.md) : construire, lancer, tester sans toucher aux vraies sauvegardes ; Rust sous Windows par `cargo.exe` depuis WSL.
- [Stratégie de test](doc/developpement/testing.md) : TDD, barrières de couverture (JaCoCo, Vitest, `cargo llvm-cov`) et de mutations (PIT, dont les parseurs ; `cargo-mutants`), `cargo xtask verify`, registres de dette, agents orchestrés (développeurs Opus, runners Haiku 5.5).

### Installation ([doc/installation/](doc/installation/))

Livraison Windows (la livraison Linux a été supprimée, voir le plan de migration).

- [Setup Windows et service](doc/installation/windows-service.md) : setup Inno Setup, service WinSW, Java embarqué (jlink), paramètres du setup, installation silencieuse, construction.

### Migration ([doc/migration/](doc/migration/))

Évolution de la plateforme.

- [Plan de migration](doc/migration/plan-migration.md) : backend Rust (architecture hexagonale : domaine, cas d'usage et ports, adaptateurs entrants HTTP / Tauri et sortants fichiers / historiques / git ; pas de base de données ; bibliothèque `d2r-save` des sauvegardes, écriture conçue), étapes 0 à 9 avec golden et tests de contrat (0 à 3 faites, 4 en cours), front inchangé puis client lourd Tauri, données, décisions.
- [Correspondance exigences → tests](doc/migration/correspondance-exigences-tests.md) : pour chaque exigence `EF-` / `RG-` / `ENF-` de la spécification, les tests Java et front qui la vérifient, les golden qui la figent et l'étape Rust où elle sera transposée ; exigences sans test et synthèse.

### Versions ([doc/versions/](doc/versions/))

Ce qui a changé d'une version à l'autre.

- [Historique des versions](doc/versions/historique-versions.md) : toutes les versions taguées, de la plus récente à la plus ancienne, avec le résumé de leurs commits (le README ne garde que les trois dernières).

## Autres documents

- [README.md](README.md) : présentation et guide d'utilisation pour les humains, trois dernières versions.
- [CLAUDE.md](CLAUDE.md) : consignes de travail pour Claude Code (règles impératives, conventions, pièges).
