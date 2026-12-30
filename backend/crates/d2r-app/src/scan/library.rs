//! The save library: the snapshot of the last
//! scan, shared between threads, rebuilt on demand or when it no longer matches the settings.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use d2r_core::game_mode::GameMode;
use serde::{Deserialize, Serialize};

use crate::save_store::SaveStore;
use crate::scan::homonyms::mark_homonyms;
use crate::scan::parse_cache::{CacheStats, SaveCache};
use crate::scan::snapshot::{Snapshot, quick_fingerprint, scan_saves_and_characters};
use crate::scan::{Languages, MiscItems};
use crate::settings::Settings;
use crate::time::clock::Clock;
use crate::time::millis;
use crate::time::timestamp::Timestamp;

/// What started a scan, written in JSON as its name.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ScanTrigger {
    /// First access to the library.
    Startup,
    /// Periodic scan.
    Scheduled,
    /// Asked by the user.
    Manual,
    /// Access after a change (settings, moved character) that invalidated the snapshot.
    Change,
    /// Check of the saves while the game runs.
    Live,
}

impl ScanTrigger {
    /// Name of the trigger, as written in the API and in the logs.
    pub fn name(self) -> &'static str {
        match self {
            ScanTrigger::Startup => "STARTUP",
            ScanTrigger::Scheduled => "SCHEDULED",
            ScanTrigger::Manual => "MANUAL",
            ScanTrigger::Change => "CHANGE",
            ScanTrigger::Live => "LIVE",
        }
    }
}

/// Settings a snapshot depends on.
#[derive(Clone, Debug, PartialEq)]
pub struct ScanSettings {
    /// The save folder.
    pub saves_dir: PathBuf,
    /// Languages of the interface and of the items.
    pub languages: Languages,
    /// Whether the miscellaneous items are hidden or listed.
    pub misc_items: MiscItems,
    /// Mode shown: the scan keeps the saves of this mode, even when it has none.
    pub game_mode: GameMode,
}

impl ScanSettings {
    /// Folder of the saves, languages, miscellaneous items and mode of `settings`.
    pub fn of(settings: &Settings) -> Self {
        ScanSettings {
            saves_dir: settings.saves_dir.clone(),
            languages: Languages {
                ui: settings.language,
                items: settings.item_language,
            },
            misc_items: MiscItems::of(settings),
            game_mode: settings.game_mode,
        }
    }
}

/// A finished scan, returned by the library to its caller.
#[derive(Clone, Debug, PartialEq)]
pub struct ScanRun {
    /// What started it.
    pub trigger: ScanTrigger,
    /// Start of the scan; it ends at `snapshot.scanned_at`.
    pub started_at: Timestamp,
    /// What it found.
    pub snapshot: Arc<Snapshot>,
    /// Saves read again and taken from the cache.
    pub stats: CacheStats,
}

/// The library of the saves, read through `store`; each scan is returned to its caller.
///
/// Two locks: `scanning`, held during a scan, makes the scans one at a time; `published`,
/// held only to read or replace the snapshot, lets a read of a fresh snapshot go without
/// waiting for a scan in progress. `scanning` is always taken first: `published` is never
/// held while taking `scanning`, so the two cannot deadlock.
pub struct SaveLibrary<S, C> {
    store: S,
    clock: C,
    published: RwLock<Published>,
    scanning: Mutex<SaveCache>,
}

/// The last snapshot and the trigger of the last scan, published together once per scan.
#[derive(Default)]
struct Published {
    snapshot: Option<Arc<Snapshot>>,
    last_trigger: Option<ScanTrigger>,
}

impl<S: SaveStore, C: Clock> SaveLibrary<S, C> {
    /// Library without snapshot: the first access scans.
    pub fn new(store: S, clock: C) -> Self {
        SaveLibrary {
            store,
            clock,
            published: RwLock::default(),
            scanning: Mutex::default(),
        }
    }

    /// The current snapshot, scanned first if there is none or if it was taken with other
    /// settings: on the first access (`Startup`), or after a change (`Change`). A fresh
    /// snapshot is given at once, even while a scan runs; otherwise the scan in progress is
    /// waited for, and shared if it gives a fresh snapshot.
    pub fn current(&self, settings: &ScanSettings) -> Arc<Snapshot> {
        self.current_run(settings).0
    }

    /// The current snapshot, as [`Self::current`], and the scan that took it if this call
    /// scanned.
    pub fn current_run(&self, settings: &ScanSettings) -> (Arc<Snapshot>, Option<ScanRun>) {
        if let Some(snapshot) = self.fresh(settings) {
            return (snapshot, None);
        }
        let mut cache = self.scanning();
        if let Some(snapshot) = self.fresh(settings) {
            return (snapshot, None);
        }
        let trigger = match self.published().last_trigger {
            None => ScanTrigger::Startup,
            Some(_) => ScanTrigger::Change,
        };
        let run = self.refresh_locked(&mut cache, settings, trigger);
        (Arc::clone(&run.snapshot), Some(run))
    }

    /// Forgets the snapshot: the next access scans again. A scan in progress is waited for,
    /// so that its snapshot, read before the change, is forgotten too.
    pub fn invalidate(&self) {
        let _scanning = self.scanning();
        self.published_mut().snapshot = None;
    }

    /// Scans now, whatever the snapshot, with the trigger `trigger`; the scan.
    pub fn refresh(&self, settings: &ScanSettings, trigger: ScanTrigger) -> ScanRun {
        self.refresh_locked(&mut self.scanning(), settings, trigger)
    }

    /// Scans with the trigger `trigger` only if the saves changed since the last scan (added,
    /// modified, moved or deleted), or if there is no snapshot for `settings`; the check
    /// only lists the folders and reads the date and size of the saves, it can run every
    /// two seconds. The scan, if one took place.
    pub fn refresh_if_changed(
        &self,
        settings: &ScanSettings,
        trigger: ScanTrigger,
    ) -> Option<ScanRun> {
        let mut cache = self.scanning();
        if let Some(snapshot) = self.fresh(settings)
            && quick_fingerprint(&self.store, settings) == snapshot.fingerprint
        {
            return None;
        }
        Some(self.refresh_locked(&mut cache, settings, trigger))
    }

    /// Trigger of the last scan, none before the first one.
    pub fn last_trigger(&self) -> Option<ScanTrigger> {
        self.published().last_trigger
    }

    /// The published snapshot, if it was taken with `settings`; never waits for a scan.
    pub fn fresh(&self, settings: &ScanSettings) -> Option<Arc<Snapshot>> {
        self.published()
            .snapshot
            .as_ref()
            .filter(|snapshot| is_fresh(snapshot, settings))
            .cloned()
    }

    /// The cache of the analyses, locked for a scan; a thread that panicked while holding it
    /// left it usable, as an entry is only replaced once a save is read.
    fn scanning(&self) -> MutexGuard<'_, SaveCache> {
        self.scanning.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The published snapshot, read; it is only replaced whole.
    fn published(&self) -> RwLockReadGuard<'_, Published> {
        self.published
            .read()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// The published snapshot, to replace.
    fn published_mut(&self) -> RwLockWriteGuard<'_, Published> {
        self.published
            .write()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Scans with `scanning` held, logs the result, then publishes the snapshot; the run.
    fn refresh_locked(
        &self,
        cache: &mut SaveCache,
        settings: &ScanSettings,
        trigger: ScanTrigger,
    ) -> ScanRun {
        let start = self.clock.now();
        let (mut snapshot, every_character) =
            scan_saves_and_characters(&self.store, &self.clock, settings, cache);
        mark_homonyms(&mut snapshot.characters, &every_character);
        let snapshot = Arc::new(snapshot);
        let stats = cache.take_stats();
        tracing::info!(
            "Scan ({}): {} characters, {} items in {} ms ({} files read again, {} taken from the cache)",
            trigger.name(),
            snapshot.characters.len(),
            snapshot.items.len(),
            millis::of(snapshot.scanned_at.saturating_duration_since(start)),
            stats.reread,
            stats.from_cache
        );
        let run = ScanRun {
            trigger,
            started_at: start,
            snapshot: Arc::clone(&snapshot),
            stats,
        };
        *self.published_mut() = Published {
            snapshot: Some(snapshot),
            last_trigger: Some(trigger),
        };
        run
    }
}

/// What must forget its snapshot once the saves changed on the disk.
pub trait Invalidate {
    /// Forgets the snapshot: the next access scans again.
    fn invalidate(&self);
}

impl<T: Invalidate + ?Sized> Invalidate for &T {
    fn invalidate(&self) {
        (**self).invalidate();
    }
}

/// A library shared between several services is invalidated through the share.
impl<T: Invalidate + ?Sized> Invalidate for Arc<T> {
    fn invalidate(&self) {
        (**self).invalidate();
    }
}

impl<S: SaveStore, C: Clock> Invalidate for SaveLibrary<S, C> {
    fn invalidate(&self) {
        SaveLibrary::invalidate(self);
    }
}

/// Whether `snapshot` was taken with `settings`.
fn is_fresh(snapshot: &Snapshot, settings: &ScanSettings) -> bool {
    snapshot.root == settings.saves_dir
        && snapshot.languages == settings.languages
        && snapshot.misc_items == settings.misc_items
        && snapshot.game_mode == settings.game_mode
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex, mpsc};
    use std::thread;
    use std::time::Duration;

    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language;
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{SaveLibrary, ScanRun, ScanSettings, ScanTrigger};
    use crate::save_store::{EntryKind, FileMetadata, ListedEntry, SaveStore, SaveStoreError};
    use crate::scan::parse_cache::CacheStats;
    use crate::scan::{Languages, MiscItems};
    use crate::settings::{AppSettings, ConfiguredSettings, Settings};
    use crate::testing::clock::FakeClock;
    use crate::testing::log_capture::captured;
    use crate::testing::save_store::{FakeStore, GatedStore, SAVES, WAIT, saves};
    use crate::testing::settings_store::FakeSettingsStore;
    use crate::time::timestamp::Timestamp;

    const ENGLISH: Languages = Languages {
        ui: Language::En,
        items: Language::En,
    };

    const MODERN: &[u8] =
        include_bytes!("../../../../testdata/saves/ModernSharedStashSoftCoreV2.d2i");

    fn settings() -> ScanSettings {
        ScanSettings {
            saves_dir: Path::new(SAVES).to_path_buf(),
            languages: ENGLISH,
            misc_items: MiscItems::Hidden,
            game_mode: GameMode::default(),
        }
    }

    #[tag(unit)]
    #[test]
    fn the_scan_settings_hide_the_misc_items_unless_the_settings_show_them() {
        // French interface, English items
        let configured = ConfiguredSettings {
            saves_dir: "C:/saves".to_owned(),
            language: "fr".to_owned(),
            ..ConfiguredSettings::default()
        };
        let settings =
            AppSettings::new(&configured, FakeSettingsStore::empty(), PathBuf::new).current();
        assert_eq!(
            ScanSettings::of(&settings),
            ScanSettings {
                saves_dir: PathBuf::from("C:/saves"),
                languages: Languages {
                    ui: Language::Fr,
                    items: Language::En,
                },
                misc_items: MiscItems::Hidden,
                game_mode: GameMode::default(),
            }
        );
        let shown = Settings {
            show_misc_items: true,
            game_mode: GameMode::new(GameKind::Expansion, true),
            ..settings
        };
        assert_eq!(ScanSettings::of(&shown).misc_items, MiscItems::Listed);
        assert_eq!(
            ScanSettings::of(&shown).game_mode,
            GameMode::new(GameKind::Expansion, true)
        );
    }

    /// Library of `store`, the clock starting at 1000 and advancing by 25 ms.
    fn library(store: FakeStore) -> SaveLibrary<FakeStore, FakeClock> {
        SaveLibrary::new(store, FakeClock::new(1000, 25))
    }

    #[tag(unit)]
    #[test]
    fn the_first_access_scans_and_the_next_ones_share_its_snapshot() {
        let library = library(FakeStore::new(&["Azula.d2s"], &[]));
        assert_eq!(library.last_trigger(), None);
        let first = library.current(&settings());
        assert_eq!(
            (
                first.characters.len(),
                first.root.as_path(),
                first.languages
            ),
            (1, Path::new(SAVES), ENGLISH)
        );
        assert!(Arc::ptr_eq(&first, &library.current(&settings())));
        assert_eq!(library.last_trigger(), Some(ScanTrigger::Startup));
    }

    #[tag(unit)]
    #[test]
    fn each_character_of_the_scan_names_the_other_folders_holding_its_name() {
        let library = library(FakeStore::new(
            &["Eikar.d2s", "Azula.d2s", "Mules/eikar.d2s"],
            &["Mules"],
        ));
        let snapshot = library.current(&settings());
        let homonyms: Vec<(&str, &[String])> = snapshot
            .characters
            .iter()
            .map(|c| (c.id.as_str(), c.homonym_folders.as_slice()))
            .collect();
        assert_eq!(
            homonyms,
            [
                ("/Azula", &[][..]),
                ("/Eikar", &["Mules".to_owned()][..]),
                ("Mules/eikar", &[String::new()][..]),
            ]
        );
    }

    #[tag(integration)]
    #[test]
    fn the_homonyms_of_a_character_shown_are_found_among_the_characters_of_every_mode() {
        // Eikar of Reign of the Warlock softcore, the same name in hardcore in `Hardcore`
        let library = library(
            FakeStore::new(&[], &["Hardcore"])
                .with_file(
                    "Eikar.d2s",
                    Ok(include_bytes!("../../../../testdata/saves/Eikar.d2s").to_vec()),
                    1,
                )
                .with_file(
                    "Hardcore/EIKAR.d2s",
                    Ok(include_bytes!("../../../../testdata/saves/TestHardcore.d2s").to_vec()),
                    2,
                ),
        );
        let snapshot = library.current(&settings());
        let homonyms: Vec<(&str, &[String])> = snapshot
            .characters
            .iter()
            .map(|c| (c.id.as_str(), c.homonym_folders.as_slice()))
            .collect();
        assert_eq!(homonyms, [("/Eikar", &["Hardcore".to_owned()][..])]);
    }

    #[tag(unit)]
    #[test]
    fn a_snapshot_taken_with_other_settings_is_scanned_again_after_a_change() {
        let library = library(FakeStore::new(&["Azula.d2s", "Mules/Toto.d2s"], &["Mules"]));
        let first = library.current(&settings());
        let mules = ScanSettings {
            saves_dir: saves("Mules"),
            ..settings()
        };
        let french = Languages {
            ui: Language::Fr,
            items: Language::Fr,
        };
        let others = [
            mules.clone(),
            ScanSettings {
                languages: Languages {
                    ui: Language::Fr,
                    items: Language::En,
                },
                ..mules.clone()
            },
            ScanSettings {
                languages: french,
                ..mules.clone()
            },
            ScanSettings {
                languages: french,
                misc_items: MiscItems::Listed,
                ..mules.clone()
            },
            ScanSettings {
                languages: french,
                misc_items: MiscItems::Listed,
                game_mode: GameMode::new(GameKind::Expansion, true),
                ..mules
            },
        ];
        let mut previous = first;
        for other in others {
            let next = library.current(&other);
            assert_eq!(
                (
                    next.root.as_path(),
                    next.languages,
                    next.misc_items,
                    next.game_mode
                ),
                (
                    other.saves_dir.as_path(),
                    other.languages,
                    other.misc_items,
                    other.game_mode
                )
            );
            assert!(next.scanned_at > previous.scanned_at);
            assert!(Arc::ptr_eq(&next, &library.current(&other)));
            assert_eq!(library.last_trigger(), Some(ScanTrigger::Change));
            previous = next;
        }
    }

    #[tag(unit)]
    #[test]
    fn an_invalidated_snapshot_is_scanned_again_at_the_next_access_after_a_change() {
        let library = library(FakeStore::new(&["Azula.d2s"], &[]));
        let first = library.current(&settings());
        library.invalidate();
        let next = library.current(&settings());
        assert!(next.scanned_at > first.scanned_at);
        assert_eq!(library.last_trigger(), Some(ScanTrigger::Change));
    }

    #[tag(integration)]
    #[test]
    fn a_refresh_scans_at_once_with_its_trigger_and_logs_the_result() {
        let store = FakeStore::new(&["Azula.d2s", "Mules/Toto.d2s"], &["Mules"]).with_file(
            "Shared.d2i",
            Ok(MODERN.to_vec()),
            0,
        );
        let library = library(store);
        let (first, logged) = captured(|| library.current(&settings()));
        // the three saves read, each in two readings of the clock
        assert_eq!(
            logged.last(),
            Some(&(
                Level::INFO,
                format!(
                    "Scan (STARTUP): 2 characters, {} items in 200 ms (3 files read again, 0 taken from the cache)",
                    first.items.len()
                )
            ))
        );
        let (_, logged) = captured(|| library.refresh(&settings(), ScanTrigger::Manual));
        let next = library.current(&settings());
        assert!(next.scanned_at > first.scanned_at);
        assert_eq!(library.last_trigger(), Some(ScanTrigger::Manual));
        // the saves taken from the cache: the scan starts at 1225, the walk at 1250 and ends
        // at 1275
        assert_eq!(
            logged.last(),
            Some(&(
                Level::INFO,
                format!(
                    "Scan (MANUAL): 2 characters, {} items in 50 ms (0 files read again, 3 taken from the cache)",
                    next.items.len()
                )
            ))
        );
    }

    #[tag(unit)]
    #[test]
    fn each_scan_is_returned_to_its_caller_with_its_snapshot() {
        let library = library(FakeStore::new(&["Azula.d2s"], &[]));
        let stats = |reread, from_cache| CacheStats { reread, from_cache };
        let run = |trigger, started_at, snapshot: &Arc<_>, stats| ScanRun {
            trigger,
            started_at: Timestamp::from_millis(started_at),
            snapshot: Arc::clone(snapshot),
            stats,
        };
        let (first, scanned) = library.current_run(&settings());
        assert_eq!(
            scanned,
            Some(run(ScanTrigger::Startup, 1000, &first, stats(1, 0)))
        );
        let (fresh, scanned) = library.current_run(&settings());
        assert!(Arc::ptr_eq(&fresh, &first));
        assert_eq!(scanned, None);
        let manual = library.refresh(&settings(), ScanTrigger::Manual);
        let second = library.current(&settings());
        assert_eq!(manual, run(ScanTrigger::Manual, 1125, &second, stats(0, 1)));
        assert!(Arc::ptr_eq(&manual.snapshot, &second));
        assert_eq!(
            library.refresh_if_changed(&settings(), ScanTrigger::Live),
            None
        );
        library.invalidate();
        let live = library
            .refresh_if_changed(&settings(), ScanTrigger::Live)
            .expect("scanned without snapshot");
        let third = library.current(&settings());
        assert_eq!(live, run(ScanTrigger::Live, 1200, &third, stats(0, 1)));
        assert!(Arc::ptr_eq(&live.snapshot, &third));
    }

    #[tag(unit)]
    #[test]
    fn a_trigger_is_named_in_upper_case() {
        let names = [
            ScanTrigger::Startup,
            ScanTrigger::Scheduled,
            ScanTrigger::Manual,
            ScanTrigger::Change,
            ScanTrigger::Live,
        ]
        .map(ScanTrigger::name);
        assert_eq!(names, ["STARTUP", "SCHEDULED", "MANUAL", "CHANGE", "LIVE"]);
    }

    #[tag(unit)]
    #[test]
    fn a_trigger_is_written_in_json_as_its_name_and_read_back() {
        for trigger in [
            ScanTrigger::Startup,
            ScanTrigger::Scheduled,
            ScanTrigger::Manual,
            ScanTrigger::Change,
            ScanTrigger::Live,
        ] {
            let json = serde_json::to_string(&trigger).expect("written");
            assert_eq!(json, format!("\"{}\"", trigger.name()));
            assert_eq!(
                serde_json::from_str::<ScanTrigger>(&json).expect("read"),
                trigger
            );
        }
    }

    /// Fake store that the test replaces while the library reads it.
    #[derive(Clone)]
    struct Changing(Arc<Mutex<FakeStore>>);

    impl Changing {
        fn new(store: FakeStore) -> Self {
            Changing(Arc::new(Mutex::new(store)))
        }

        fn replace(&self, store: FakeStore) {
            *self.0.lock().expect("store") = store;
        }
    }

    impl SaveStore for Changing {
        fn list(&self, folder: &Path) -> Result<Vec<PathBuf>, SaveStoreError> {
            self.0.lock().expect("store").list(folder)
        }

        fn list_with_kinds(&self, folder: &Path) -> Result<Vec<ListedEntry>, SaveStoreError> {
            self.0.lock().expect("store").list_with_kinds(folder)
        }

        fn is_regular_file(&self, path: &Path) -> bool {
            self.0.lock().expect("store").is_regular_file(path)
        }

        fn is_directory(&self, path: &Path) -> bool {
            self.0.lock().expect("store").is_directory(path)
        }

        fn metadata(&self, path: &Path) -> Result<FileMetadata, SaveStoreError> {
            self.0.lock().expect("store").metadata(path)
        }

        fn read(&self, path: &Path) -> Result<Vec<u8>, SaveStoreError> {
            self.0.lock().expect("store").read(path)
        }
    }

    #[tag(unit)]
    #[test]
    fn the_changing_store_lists_with_their_kinds_the_entries_of_the_store_it_holds_now() {
        let store = Changing::new(FakeStore::new(&["Azula.d2s"], &[]));
        store.replace(FakeStore::new(&[], &["Mules"]));
        assert_eq!(
            store.list_with_kinds(Path::new(SAVES)),
            Ok(vec![ListedEntry {
                path: saves("Mules"),
                kind: EntryKind::Folder,
            }])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_check_scans_without_snapshot_with_other_settings_or_when_a_save_changed() {
        let store = Changing::new(FakeStore::new(&["Azula.d2s"], &[]));
        let library = SaveLibrary::new(store.clone(), FakeClock::new(1000, 25));
        assert!(
            library
                .refresh_if_changed(&settings(), ScanTrigger::Live)
                .is_some()
        );
        let first = library.current(&settings());
        assert!(
            library
                .refresh_if_changed(&settings(), ScanTrigger::Manual)
                .is_none()
        );
        assert!(Arc::ptr_eq(&first, &library.current(&settings())));
        assert_eq!(library.last_trigger(), Some(ScanTrigger::Live));
        // the game rewrote the save
        store.replace(FakeStore::new(&[], &[]).with_file("Azula.d2s", Ok(Vec::new()), 5));
        assert!(
            library
                .refresh_if_changed(&settings(), ScanTrigger::Manual)
                .is_some()
        );
        let second = library.current(&settings());
        assert!(!Arc::ptr_eq(&first, &second));
        assert_eq!(library.last_trigger(), Some(ScanTrigger::Manual));
        let french = ScanSettings {
            languages: Languages {
                ui: Language::Fr,
                items: Language::En,
            },
            ..settings()
        };
        assert!(
            library
                .refresh_if_changed(&french, ScanTrigger::Live)
                .is_some()
        );
        assert_eq!(library.current(&french).languages.ui, Language::Fr);
    }

    #[tag(unit)]
    #[test]
    fn a_check_with_other_settings_scans_even_if_the_fingerprint_is_the_same() {
        let library = library(FakeStore::new(&["Azula.d2s", "Mules/Toto.d2s"], &["Mules"]));
        library.current(&settings());
        let mules = ScanSettings {
            saves_dir: saves("Mules"),
            ..settings()
        };
        assert!(
            library
                .refresh_if_changed(&mules, ScanTrigger::Live)
                .is_some()
        );
        assert_eq!(library.current(&mules).root, saves("Mules"));
        assert_eq!(library.last_trigger(), Some(ScanTrigger::Live));
        // an absent folder has the fingerprint 0 in every language and every mode
        let absent = |ui| ScanSettings {
            saves_dir: saves("Absent"),
            languages: Languages {
                ui,
                items: Language::En,
            },
            misc_items: MiscItems::Hidden,
            game_mode: GameMode::default(),
        };
        library.refresh(&absent(Language::En), ScanTrigger::Manual);
        assert!(
            library
                .refresh_if_changed(&absent(Language::Fr), ScanTrigger::Live)
                .is_some()
        );
        assert_eq!(
            library.current(&absent(Language::Fr)).languages.ui,
            Language::Fr
        );
        let hardcore = ScanSettings {
            game_mode: GameMode::new(GameKind::Warlock, true),
            ..absent(Language::Fr)
        };
        assert!(
            library
                .refresh_if_changed(&hardcore, ScanTrigger::Live)
                .is_some()
        );
        assert_eq!(library.current(&hardcore).game_mode, hardcore.game_mode);
    }

    #[tag(unit)]
    #[test]
    fn threads_accessing_the_library_together_share_a_single_scan() {
        let library = Arc::new(library(FakeStore::new(&["Azula.d2s"], &[])));
        let snapshots: Vec<_> = (0..4)
            .map(|_| {
                let library = Arc::clone(&library);
                thread::spawn(move || library.current(&settings()))
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|thread| thread.join().expect("scan thread"))
            .collect();
        assert!(snapshots.iter().all(|s| Arc::ptr_eq(s, &snapshots[0])));
        assert_eq!(library.last_trigger(), Some(ScanTrigger::Startup));
    }

    /// Library of a gated store.
    fn gated_library() -> Arc<SaveLibrary<GatedStore, FakeClock>> {
        Arc::new(SaveLibrary::new(
            GatedStore::new(FakeStore::new(&["Azula.d2s"], &[])),
            FakeClock::new(1000, 25),
        ))
    }

    #[tag(unit)]
    #[test]
    fn a_read_of_a_fresh_snapshot_does_not_wait_for_a_scan_in_progress() {
        let library = gated_library();
        let first = library.current(&settings());
        let (reached, release) = library.store.arm();
        let scan = {
            let library = Arc::clone(&library);
            thread::spawn(move || library.refresh(&settings(), ScanTrigger::Manual))
        };
        reached.recv_timeout(WAIT).expect("scan started");
        let (read, read_rx) = mpsc::channel();
        let reader = {
            let library = Arc::clone(&library);
            thread::spawn(move || {
                let _ = read.send((library.current(&settings()), library.last_trigger()));
            })
        };
        let seen = read_rx.recv_timeout(WAIT);
        release.send(()).expect("scan waiting");
        scan.join().expect("scan thread");
        reader.join().expect("reader thread");
        let (snapshot, trigger) = seen.expect("the read waited for the scan");
        assert!(Arc::ptr_eq(&snapshot, &first));
        assert_eq!(trigger, Some(ScanTrigger::Startup));
        assert_eq!(library.last_trigger(), Some(ScanTrigger::Manual));
    }

    #[tag(unit)]
    #[test]
    fn an_invalidation_during_a_scan_is_not_lost() {
        let library = gated_library();
        library.current(&settings());
        let (reached, release) = library.store.arm();
        let scan = {
            let library = Arc::clone(&library);
            thread::spawn(move || library.refresh(&settings(), ScanTrigger::Manual))
        };
        reached.recv_timeout(WAIT).expect("scan started");
        let (done, done_rx) = mpsc::channel();
        let invalidation = {
            let library = Arc::clone(&library);
            thread::spawn(move || {
                library.invalidate();
                let _ = done.send(());
            })
        };
        // an invalidation that does not wait for the scan ends now, before the scan
        // publishes its snapshot; one that waits is let through by the release
        let _ = done_rx.recv_timeout(Duration::from_millis(200));
        release.send(()).expect("scan waiting");
        scan.join().expect("scan thread");
        invalidation.join().expect("invalidation thread");
        library.current(&settings());
        assert_eq!(library.last_trigger(), Some(ScanTrigger::Change));
    }

    #[tag(unit)]
    #[test]
    fn a_read_without_snapshot_shares_the_scan_in_progress() {
        let library = gated_library();
        let (reached, release) = library.store.arm();
        let scan = {
            let library = Arc::clone(&library);
            thread::spawn(move || library.refresh(&settings(), ScanTrigger::Manual))
        };
        reached.recv_timeout(WAIT).expect("scan started");
        let (read, read_rx) = mpsc::channel();
        let reader = {
            let library = Arc::clone(&library);
            thread::spawn(move || {
                let _ = read.send(library.current_run(&settings()));
            })
        };
        // without snapshot, the read waits for the scan in progress
        assert!(read_rx.recv_timeout(Duration::from_millis(200)).is_err());
        release.send(()).expect("scan waiting");
        scan.join().expect("scan thread");
        reader.join().expect("reader thread");
        let (shared, scanned) = read_rx.recv_timeout(WAIT).expect("read");
        assert!(Arc::ptr_eq(&shared, &library.current(&settings())));
        assert_eq!(library.last_trigger(), Some(ScanTrigger::Manual));
        // the read did not scan again: a single scan, the one in progress
        assert_eq!(scanned, None);
    }
}
