//! Cas d'usage (scanner, lister, chercher, archiver, copier, régler) et ports (traits)
//! dont ils ont besoin : `SaveStore`, `ScanRepository`, `ParseCacheStore`, `GameProcess`,
//! `Clock`, `GitClient`, `SettingsStore`, `BackupTarget`. Contient aussi les DTO de l'API
//! et les erreurs métier typées.

// Dépendance déclarée par l'architecture (§ 2 du plan), utilisée aux étapes suivantes.
use d2r_core as _;
