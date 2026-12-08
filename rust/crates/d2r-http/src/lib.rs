//! Adaptateur entrant HTTP : routes `/api/*`, paramètres, sérialisation, traduction des
//! erreurs en `{ code, message }` et fichiers statiques du front.

// Dépendance déclarée par l'architecture (§ 2 du plan), utilisée aux étapes suivantes.
use d2r_app as _;
