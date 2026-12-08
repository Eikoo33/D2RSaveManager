//! Domaine pur, sans entrée-sortie : tables du jeu embarquées, description des objets,
//! index et syntaxe de recherche, facettes, regroupement, place libre et règles des noms
//! (mules, dossiers Windows). La lecture binaire des sauvegardes est dans `d2r-save`.

// Dépendance déclarée par l'architecture (§ 2 du plan), utilisée aux étapes suivantes.
use d2r_save as _;
