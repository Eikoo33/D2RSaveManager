# Vue d'ensemble

[← Index](../../llm.md)

Le détail de ce que fait l'application, vu de l'utilisateur, est dans la [spécification fonctionnelle](../fonctionnel/specification-fonctionnelle.md).

> Gestionnaire local de sauvegardes de **Diablo II: Resurrected**. Un backend Java lit les fichiers du jeu, `.d2s` (personnages) et `.d2i` (coffres partagés), décrit chaque objet comme dans le jeu, en anglais ou en français, et l'indexe pour la recherche. Il range aussi les personnages dans des dossiers d'archive, invisibles pour le jeu. Une application web Vue affiche les personnages, leurs objets et leur disposition, les coffres partagés, et permet la recherche d'objets.

| Élément | Valeur |
|---|---|
| Backend | Java 27, Spring Boot 4.1 (Web MVC, Jackson 3, Data JPA), H2 2.4 fichier ; Maven + wrapper `mvnw` |
| Front | Vue 3.5 (Composition API, `<script setup>`), TypeScript, Vite 8 ; une seule dépendance d'exécution : `vue` |
| Écoute | backend sur `127.0.0.1:8080` uniquement ; front sur `:5173`, avec `/api` et `/h2-console` relayés par le proxy Vite |
| Données du jeu | tables `.txt` et chaînes `.json` de D2R dans `backend/src/main/resources/gamedata/` |
| Formats lus | `.d2s` v97 à v105 (D2R 1.0 à Reign of the Warlock), `.d2i` (coffre partagé, onglets normaux et onglet matériaux moderne) |
| Langue du code | identifiants en anglais ; commentaires en français dans `backend/` et `frontend/`, en anglais ailleurs (le Rust de `rust/` est entièrement en anglais) ; documentation et interface en français (en / fr pour l'interface) |
| Langues de l'application | deux réglages indépendants : `language` (interface, `fr` par défaut) et `itemLanguage` (texte des objets, `en` par défaut) |
| Lancement | `./start.sh` (Linux/WSL) ou `start.cmd` (Windows) |

Flux :

```
Navigateur ──/api──▶ Vite proxy ──▶ ApiController ──▶ SaveLibrary (instantané en mémoire)
                                                   ├─▶ ArchiveService (déplacements de fichiers)
                                                   └─▶ AppSettings (settings.json)
ScanScheduler ─▶ SaveLibrary.scan ─▶ D2sParser / D2iParser ─▶ ItemParser ─▶ ItemDescriber ─▶ index
                                   └─▶ ScanStore ─▶ base JDBC (historique + dernier scan)
BackupScheduler ─▶ BackupService ─▶ <dossier des copies>/AAAAMMJJ (fichiers nouveaux ou modifiés) ─▶ backup_run
```
