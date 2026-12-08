//! Adaptateurs sortants, qui implémentent les ports de `d2r-app` : système de fichiers
//! (déplacement atomique, fichier temporaire puis renommage), base de données, cache disque,
//! processus `git`, détection de `D2R.exe`, horloge système et `settings.json`.

// Dépendance déclarée par l'architecture (§ 2 du plan), utilisée aux étapes suivantes.
use d2r_app as _;
