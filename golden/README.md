# Fichiers golden

Sortie figée du backend Java sur les sauvegardes de référence (`backend/src/test/resources/saves/` : 7 `.d2s` et 1 `.d2i`). Le backend Rust doit produire les mêmes fichiers, au caractère près, après les normalisations décrites plus bas pour `api/` (voir `doc/migration/plan-migration.md`, étapes 0, 2 et 3).

## Contenu

Un fichier `<sauvegarde>.json` par sauvegarde de référence (`Lydia.d2s.json`, `ModernSharedStashSoftCoreV2.d2i.json`…) dans chaque dossier :

- `parse/` : lecture brute, sans description.
  - `.d2s` : tous les champs publics de `ParsedCharacter` (version, classe, niveau, drapeaux, or, `lastSaveTime` lu dans le fichier…), avec ses listes d'objets `items`, `mercItems`, `corpseItems` et `golemItems` ;
  - `.d2i` : `{ "tabs": [...] }`, un `D2iParser.StashTab` par onglet (index, type 0 normal / 1 matériaux / 2 chronique, or, erreur, objets) ;
  - chaque objet : tous les champs publics de `ParsedItem` (drapeaux, code, position, qualité, affixes, défense, durabilité, quantité, nombre de chatons, variante d'image…), ses propriétés brutes (`stats`, `setBonusStats`, `runewordStats` : `id`, `layer`, `value`) et ses objets sertis (`socketed`), décrits de la même façon.
- `describe/en/` et `describe/fr/` : le `DescribedItem` complet de chaque objet (tous ses champs, objets sertis compris), dans la langue des objets `en` ou `fr`. Les appels sont ceux de `SaveLibrary` : `ItemDescriber.describe(objet, langue, niveau)`, où le niveau est celui du personnage (au moins 1) et 99 pour un coffre partagé (`characterLevel` en tête du fichier).
  - `.d2s` : `items`, `mercItems`, `corpseItems`, `golemItems`, dans l'ordre de la sauvegarde ;
  - `.d2i` : `tabs`, chacun avec `index`, `type` et `items`.
  - C'est la sortie de `ItemDescriber` seule : les traitements de `SaveLibrary` qui suivent (quantité d'une pile de l'onglet matériaux prise dans la taille de pile, emplacements, potions masquées) relèvent des golden de l'API.
- `describe/stats/en.json` et `fr.json` : le texte de chaque stat de `itemstatcost.txt`, de 0 à 519, par `ItemDescriber.describeStats` (classe de test `StatsGolden`), dans la langue des objets. `stats` : pour chaque id, ses `cases` (`characterLevel`, `layer`, `value`, `lines`) : valeurs 1, 7, 100 et -5 en couche 0, au niveau 50 (1, 50 et 99 pour les stats « par niveau »), plus les couches de paramètre représentatives à la valeur 7 (classes 0 à 7 et classe inconnue, onglets de compétences, compétences connues ou non, monstres). `combinations` : 24 listes de stats décrites ensemble (dégâts min / max, élémentaires, poison et son arrondi, groupes complets ou non, fusion de deux stats identiques). Les ids 368 à 519, inconnus du jeu, donnent `lines: []`. Environ 410 Ko par langue, taille acceptée par l'utilisateur le 2026-12-08.

- `api/en/` et `api/fr/` : réponses du vrai serveur (voir [Réponses de l'API](#réponses-de-lapi-api)), interface et objets en `en` puis en `fr`.

Format de `parse/` et `describe/` : JSON en UTF-8, clés triées par ordre alphabétique, indentation de deux espaces, une valeur par ligne, `[]` et `{}` pour un tableau ou un objet vide, caractères non ASCII tels quels (seuls `"`, `\` et les caractères de contrôle sont échappés), `null` explicite, `\n` en fin de ligne et de fichier. C'est la sortie de `serde_json::to_string_pretty` sur un `serde_json::Value` (dont les clés sont triées), suivie d'un saut de ligne. Aucune valeur ne dépend de la machine ni de l'heure (ni chemin, ni date du disque). `golden/.gitattributes` impose `\n` à l'extraction, même sous Windows avec `core.autocrlf`.

## Réponses de l'API (`api/`)

Le test `ApiGoldenFilesTest` lance l'application complète (`D2rSaveManagerApplication.main`, comme `D2rSaveManagerApplicationTest`), une fois en `en` et une fois en `fr` (`--d2r.language` et `--d2r.item-language`), sur une copie des sauvegardes de référence dans un dossier temporaire, puis envoie chaque requête de son index (`ApiGoldenFilesTest.requests()`, dans cet ordre) et écrit un fichier `api/<langue>/<nom>.json` par requête.

### Conditions du serveur

- **Sauvegardes** : les 8 sauvegardes de référence à la racine, plus une copie de `Lydia.d2s` dans le dossier d'archive `Archive/` (personnage archivé, homonyme d'un actif). Toutes ont la date de modification `2026-01-01T00:00:00Z` (`lastModified` : `1767225600000`).
- **Réglages** : dossier des sauvegardes ci-dessus, base vide, aucun `settings.json`, valeurs d'`application.properties` sauf : scans automatiques et en continu désactivés (`scanIntervalMinutes` et `liveScanSeconds` à 0), copie des sauvegardes et git désactivés. Les autres valeurs (`muleRegex` `^(Mule|Toto)`, `dailyTime` `22:00`, etc.) sont posées explicitement, pour ne pas dépendre des variables d'environnement `D2R_*`.
- **Jeu arrêté** : `GameProcess` est remplacé par un faux qui répond toujours « arrêté » (`gameRunning` et `liveScan` à `false`).
- **Un seul scan avant la dernière requête** : le scan de démarrage (`STARTUP`), attendu avant la première requête en interrogeant `/api/scans` (qui ne lance pas de scan). L'historique contient donc un seul scan, base réécrite en entier, jusqu'à la dernière requête (`POST /api/rescan`), qui en ajoute un second (`MANUAL`).
- **git** : `git` est dans le PATH et le dossier temporaire n'est pas dans un dépôt : `gitRepo` vaut `{ gitFound: true, repo: null, … }`.
- **Version** : `build` vaut `1-dev` (`ScanStore.FORMAT` 1, pas de `pom.properties` hors du jar).

### Requêtes

- `GET` : `/api/status`, `/api/settings`, `/api/backup`, `/api/backup/runs`, `/api/scans` (avec et sans pagination bornée), `/api/folders`, `/api/characters` (tous, actifs, `Archive`, dossier inconnu), `/api/character` pour chaque personnage de référence et l'archivé (et un nom en minuscules), `/api/stashes`, `/api/stash` pour chaque coffre (et un coffre inconnu : `200 []`), `/api/unique` (275, 367, 400), `/api/set` (deux sets possédés, un set sans exemplaire), `/api/items` (texte libre, ET, OU, exclusion, expression, guillemet non fermé, accents et casse, propriétaire, tiret seul, sans résultat, catégorie, code, qualité, portée, propriétaire, éthéré, chatons, trois tris, pagination, page négative ou au-delà, combinaison) ;
- erreurs `GET` : personnage, set, unique inconnus ; paramètre requis absent ; paramètre non numérique ou booléen invalide ; route inconnue ; méthode non permise ;
- erreurs des autres verbes, toutes refusées avant de modifier quoi que ce soit : `PUT /api/settings` (valeurs hors bornes, JSON mal formé), `PUT /api/backup` (copie sans dossier, heure invalide, intervalle, message sur deux lignes, dossier relatif ou dans les sauvegardes), `POST /api/characters/move` (aucun personnage, dossier cible inconnu ou invalide, même dossier, personnage inconnu, fichier déjà présent), `POST /api/folders`, `PATCH /api/folders/{name}`, `DELETE /api/folders/{name}` (dossier existant, nom absent ou réservé, dossier inconnu, dossier non vide), `POST /api/backup/run` (aucun dossier des copies) ;
- en dernier, `POST /api/rescan` : scan manuel, réponse `Status` avec le déclencheur `MANUAL`. C'est la seule requête qui a un effet (un scan de plus dans l'historique), d'où sa place.

Aucune route `GET` n'a d'effet de bord visible ici (la première requête après un changement de dossier ou de langue lance un scan, ce qui n'arrive pas dans ce test).

### Format d'un fichier

```json
{
  "request": {
    "method": "GET",
    "path": "/api/items",
    "params": { "q": "shako" },
    "body": null
  },
  "response": {
    "status": 200,
    "contentType": "application/json",
    "body": { "...": "..." }
  }
}
```

- `request.params` : paramètres de la requête, non encodés, dans l'ordre de la chaîne de requête (le test les encode en UTF-8, espace en `%20`) ; `{}` sans paramètre. Un paramètre à valeur vide (`folder=`) est envoyé tel quel.
- `request.body` : texte exact envoyé (`Content-Type: application/json`), ou `null` (pas de corps). Il peut être volontairement mal formé (`"{"`). `<SAVES_DIR>` y est remplacé par le chemin du dossier des sauvegardes avant l'envoi.
- `response.status` : code HTTP ; `response.contentType` : en-tête `Content-Type` tel que servi (`application/json`).
- `response.body` : le corps JSON, relu puis réécrit **dans l'ordre des champs servi par Jackson** (pas de tri des clés, contrairement à `parse/` et `describe/`) ; les valeurs `null` sont explicites. Mise en forme identique à `parse/` et `describe/` (deux espaces, une valeur par ligne, `[]` / `{}`, non ASCII tel quel, `\n` final) : c'est `serde_json::to_string_pretty` sur un `serde_json::Value` construit avec la fonction `preserve_order` de serde_json (sans elle, les clés seraient triées).
- L'enveloppe (`request`, `response` et leurs champs) a l'ordre ci-dessus.

Le Rust compare donc ainsi : il envoie la requête décrite, relit le corps de sa réponse en `serde_json::Value` (`preserve_order`), applique les normalisations ci-dessous, construit l'enveloppe et compare le texte au fichier, au caractère près.

### Normalisations

Seules ces valeurs sont remplacées ; tout le reste est servi tel quel.

| Où | Valeur | Remplacée par | Raison |
|---|---|---|---|
| toute chaîne du corps | chemin du dossier des sauvegardes (`savesDir` de `/api/status`, `/api/settings`, des scans) | `<SAVES_DIR>` (le reste de la chaîne est gardé) | dossier temporaire du test |
| tout champ `scannedAt` (`/api/status`), `startedAt` (scans), `timestamp` (erreurs de Spring) | date | `"<TIMESTAMP>"` (chaîne, même à la place d'un nombre) | heure du test |
| tout champ `durationMs` (scans) | durée | `"<DURATION>"` | durée du scan |
| tout champ `revision` (`/api/status`) ou `fingerprint` (scans) | empreinte | `"<REVISION>"` | calculée à partir des chemins absolus des fichiers |

Le remplacement se fait par nom de champ, à toute profondeur du corps.

### Remarques pour le Rust

- Deux formats d'erreur coexistent : `{ code, message }` (exceptions de l'application, `ApiExceptionHandler`, toujours `code` puis `message`) et `{ timestamp, status, error, path }` (erreurs que Spring traite lui-même : paramètre requis absent, JSON mal formé, route inconnue, méthode non permise ; sans `message`).
- Un paramètre numérique ou booléen invalide passe par le premier format : le message est celui de la conversion Java (`For input string: "abc"`, `Invalid boolean value [maybe]`), non traduit.
- `GET /api/stash` sur un coffre inconnu renvoie `200 []`, pas une erreur.
- L'ordre des champs d'un scan (`ScanRun`, entité JPA) n'est pas celui de ses déclarations : Jackson sert d'abord les paramètres de son constructeur public, dans leur ordre (`startedAt` … `errorCount`), puis les autres propriétés par ordre alphabétique (`cachedFiles`, `changed`, `details`, `fullRewrite`, `id`…). Les `record` (tous les autres DTO) gardent l'ordre de leurs composants.

## Copies pour le backend Rust

cargo-mutants teste dans une copie de `rust/` seul : les golden comparés par le Rust sont donc **copiés** dans `rust/testdata/golden/` (`parse/`, `describe/en|fr/`, `describe/stats/`), octet pour octet, en `-text` (`rust/.gitattributes`). Ils sont lus par `rust/crates/d2r-save/tests/golden_parse.rs`, `rust/crates/d2r-core/tests/golden_describe.rs` et `golden_describe_stats.rs`. Jusqu'à la bascule, toute régénération d'un de ces golden se reporte dans sa copie (vérifie avec `cmp`). Les golden de l'API (`api/`) sont aussi copiés, dans `rust/testdata/golden/api/en|fr/` (les 96 fichiers par langue, erreurs et statut compris) : `rust/crates/d2r-app/tests/golden_api.rs` y compare déjà, sans HTTP, les 51 réponses réussies des routes de lecture (aucune ne contient de marqueur) ; les erreurs, le statut et les écritures le seront à l'étape 6, par le rejeu HTTP. Toute régénération de `golden/api/` se reporte aussi dans cette copie.

## Génération et vérification

Les tests `backend/src/test/java/d2r/savemanager/golden/GoldenFilesTest.java` (`parse/`, `describe/`, `describe/stats/`) et `ApiGoldenFilesTest.java` (`api/`, environ 7,5 s : deux démarrages de Spring) produisent ces fichiers :

```bash
cd backend && mvn -B -q test -Dtest='GoldenFilesTest,ApiGoldenFilesTest' -Dsurefire.failIfNoSpecifiedTests=false                      # vérifie
cd backend && mvn -B -q test -Dtest='GoldenFilesTest,ApiGoldenFilesTest' -Dsurefire.failIfNoSpecifiedTests=false -Dgolden.update=true  # régénère
```

Sans la propriété, ils comparent et échouent en nommant le fichier manquant ou différent et sa première ligne différente ; un fichier sans sauvegarde de référence ou sans requête de l'index fait aussi échouer (en mode mise à jour, il est supprimé). Ils font partie de `mvn test` et de `mvn verify` ; `ApiGoldenFilesTest` est exclu de PIT, comme `D2rSaveManagerApplicationTest`.

Les golden de l'API sont aussi validés contre le contrat OpenAPI [`doc/technique/openapi.yaml`](../doc/technique/openapi.yaml) par `OpenApiContractTest` (même paquet, sans Spring, exclu de PIT) : chaque échange doit respecter l'opération de sa méthode et de son chemin (requête, code HTTP, Content-Type, corps, les marqueurs de normalisation étant remplacés par une valeur du bon type), et chaque opération du contrat doit être exercée par au moins un golden, sans exception.

## Règle

On ne régénère qu'après un changement **voulu** du Java (correction de lecture ou de description, changement de l'API), et le diff des fichiers golden se relit avant le commit : chaque ligne changée doit s'expliquer par ce changement. Une différence inattendue est un bogue, pas une raison de régénérer.
