//! The save library (port of the snapshot cycle of `SaveLibrary`): the snapshot of the last
//! scan, shared between threads, rebuilt on demand or when it no longer matches the settings.

use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use d2r_core::describe::item_describer::ItemDescriber;
use serde::{Deserialize, Serialize};

use crate::save_store::SaveStore;
use crate::scan::Languages;
use crate::scan::parse_cache::{CacheStats, SaveCache};
use crate::scan::snapshot::{Snapshot, quick_fingerprint, scan_saves};
use crate::time::clock::Clock;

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
}

/// A finished scan, sent by the library to the history of the scans.
#[derive(Clone, Debug, PartialEq)]
pub struct ScanRun {
    /// What started it.
    pub trigger: ScanTrigger,
    /// Start of the scan, in milliseconds since 1970; it ends at `snapshot.scanned_at`.
    pub started_at: i64,
    /// What it found.
    pub snapshot: Arc<Snapshot>,
    /// Saves read again and taken from the cache.
    pub stats: CacheStats,
}

/// The library of the saves, read through `store`; each scan is sent to `runs`.
pub struct SaveLibrary<S, C> {
    store: S,
    clock: C,
    describer: ItemDescriber<'static>,
    state: Mutex<State>,
    runs: Sender<ScanRun>,
}

/// The last snapshot, the trigger of the last scan and the analyses of the save files.
#[derive(Default)]
struct State {
    snapshot: Option<Arc<Snapshot>>,
    last_trigger: Option<ScanTrigger>,
    cache: SaveCache,
}

impl<S: SaveStore, C: Clock> SaveLibrary<S, C> {
    /// Library without snapshot: the first access scans. Each scan is sent to `runs`, in the
    /// order of the scans; the scans go on if nobody receives them any more.
    pub fn new(
        store: S,
        clock: C,
        describer: ItemDescriber<'static>,
        runs: Sender<ScanRun>,
    ) -> Self {
        SaveLibrary {
            store,
            clock,
            describer,
            state: Mutex::default(),
            runs,
        }
    }

    /// The current snapshot, scanned first if there is none or if it was taken with other
    /// settings: on the first access (`Startup`), or after a change (`Change`).
    pub fn current(&self, settings: &ScanSettings) -> Arc<Snapshot> {
        let mut state = self.state();
        match &state.snapshot {
            Some(snapshot) if is_fresh(snapshot, settings) => Arc::clone(snapshot),
            _ => {
                let trigger = match state.last_trigger {
                    None => ScanTrigger::Startup,
                    Some(_) => ScanTrigger::Change,
                };
                self.refresh_locked(&mut state, settings, trigger)
            }
        }
    }

    /// Forgets the snapshot: the next access scans again.
    pub fn invalidate(&self) {
        self.state().snapshot = None;
    }

    /// Scans now, whatever the snapshot, with the trigger `trigger`.
    pub fn refresh(&self, settings: &ScanSettings, trigger: ScanTrigger) {
        self.refresh_locked(&mut self.state(), settings, trigger);
    }

    /// Scans with the trigger `trigger` only if the saves changed since the last scan (added,
    /// modified, moved or deleted), or if there is no snapshot for `settings`; the check
    /// only lists the folders and reads the date and size of the saves, it can run every
    /// two seconds. Whether a scan took place.
    pub fn refresh_if_changed(&self, settings: &ScanSettings, trigger: ScanTrigger) -> bool {
        let mut state = self.state();
        if let Some(snapshot) = &state.snapshot
            && is_fresh(snapshot, settings)
            && quick_fingerprint(&self.store, &settings.saves_dir, settings.languages)
                == snapshot.fingerprint
        {
            return false;
        }
        self.refresh_locked(&mut state, settings, trigger);
        true
    }

    /// Trigger of the last scan, none before the first one.
    pub fn last_trigger(&self) -> Option<ScanTrigger> {
        self.state().last_trigger
    }

    /// The state, locked; a thread that panicked while holding it left it whole, as it is
    /// only replaced once a scan is done.
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Scans with the lock held, keeps the snapshot and logs the result.
    fn refresh_locked(
        &self,
        state: &mut State,
        settings: &ScanSettings,
        trigger: ScanTrigger,
    ) -> Arc<Snapshot> {
        let start = self.clock.now_millis();
        let snapshot = Arc::new(scan_saves(
            &self.store,
            &self.describer,
            &self.clock,
            &settings.saves_dir,
            settings.languages,
            &mut state.cache,
        ));
        state.snapshot = Some(Arc::clone(&snapshot));
        state.last_trigger = Some(trigger);
        let stats = state.cache.take_stats();
        tracing::info!(
            "Scan ({}): {} characters, {} items in {} ms ({} files read again, {} taken from the cache)",
            trigger.name(),
            snapshot.characters.len(),
            snapshot.items.len(),
            snapshot.scanned_at - start,
            stats.reread,
            stats.from_cache
        );
        // sent with the lock held, so that the runs arrive in the order of the scans; a
        // history that no longer receives them does not stop the scans
        let _ = self.runs.send(ScanRun {
            trigger,
            started_at: start,
            snapshot: Arc::clone(&snapshot),
            stats,
        });
        snapshot
    }
}

/// Whether `snapshot` was taken with `settings`.
fn is_fresh(snapshot: &Snapshot, settings: &ScanSettings) -> bool {
    snapshot.root == settings.saves_dir && snapshot.languages == settings.languages
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex, mpsc};
    use std::thread;

    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::language::Language;
    use tracing::Level;

    use super::{SaveLibrary, ScanRun, ScanSettings, ScanTrigger};
    use crate::save_store::{FileMetadata, SaveStore, SaveStoreError};
    use crate::scan::Languages;
    use crate::scan::parse_cache::CacheStats;
    use crate::testing::clock::FakeClock;
    use crate::testing::log_capture::captured;
    use crate::testing::save_store::{FakeStore, SAVES, saves};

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
        }
    }

    /// Library of `store`, the clock starting at 1000 and advancing by 25 ms, whose scans
    /// nobody receives.
    fn library(store: FakeStore) -> SaveLibrary<FakeStore, FakeClock> {
        SaveLibrary::new(
            store,
            FakeClock::new(1000, 25),
            ItemDescriber::game(),
            mpsc::channel().0,
        )
    }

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

    #[test]
    fn a_snapshot_taken_with_other_settings_is_scanned_again_after_a_change() {
        let library = library(FakeStore::new(&["Azula.d2s", "Mules/Toto.d2s"], &["Mules"]));
        let first = library.current(&settings());
        let others = [
            ScanSettings {
                saves_dir: saves("Mules"),
                languages: ENGLISH,
            },
            ScanSettings {
                saves_dir: saves("Mules"),
                languages: Languages {
                    ui: Language::Fr,
                    items: Language::En,
                },
            },
            ScanSettings {
                saves_dir: saves("Mules"),
                languages: Languages {
                    ui: Language::Fr,
                    items: Language::Fr,
                },
            },
        ];
        let mut previous = first;
        for other in others {
            let next = library.current(&other);
            assert_eq!(
                (next.root.as_path(), next.languages),
                (other.saves_dir.as_path(), other.languages)
            );
            assert!(next.scanned_at > previous.scanned_at);
            assert!(Arc::ptr_eq(&next, &library.current(&other)));
            assert_eq!(library.last_trigger(), Some(ScanTrigger::Change));
            previous = next;
        }
    }

    #[test]
    fn an_invalidated_snapshot_is_scanned_again_at_the_next_access_after_a_change() {
        let library = library(FakeStore::new(&["Azula.d2s"], &[]));
        let first = library.current(&settings());
        library.invalidate();
        let next = library.current(&settings());
        assert!(next.scanned_at > first.scanned_at);
        assert_eq!(library.last_trigger(), Some(ScanTrigger::Change));
    }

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
        let ((), logged) = captured(|| library.refresh(&settings(), ScanTrigger::Manual));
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

    #[test]
    fn each_scan_is_sent_with_its_snapshot_in_the_order_of_the_scans() {
        let (runs, received) = mpsc::channel();
        let library = SaveLibrary::new(
            FakeStore::new(&["Azula.d2s"], &[]),
            FakeClock::new(1000, 25),
            ItemDescriber::game(),
            runs,
        );
        let first = library.current(&settings());
        library.refresh(&settings(), ScanTrigger::Manual);
        let second = library.current(&settings());
        let sent: Vec<ScanRun> = received.try_iter().collect();
        let stats = |reread, from_cache| CacheStats { reread, from_cache };
        assert_eq!(
            sent,
            [
                ScanRun {
                    trigger: ScanTrigger::Startup,
                    started_at: 1000,
                    snapshot: Arc::clone(&first),
                    stats: stats(1, 0),
                },
                ScanRun {
                    trigger: ScanTrigger::Manual,
                    started_at: 1125,
                    snapshot: Arc::clone(&second),
                    stats: stats(0, 1),
                },
            ]
        );
        assert!(Arc::ptr_eq(&sent[0].snapshot, &first));
        assert!(Arc::ptr_eq(&sent[1].snapshot, &second));
        assert_eq!((first.scanned_at, second.scanned_at), (1100, 1175));
    }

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

    #[test]
    fn a_check_scans_without_snapshot_with_other_settings_or_when_a_save_changed() {
        let store = Changing::new(FakeStore::new(&["Azula.d2s"], &[]));
        let library = SaveLibrary::new(
            store.clone(),
            FakeClock::new(1000, 25),
            ItemDescriber::game(),
            mpsc::channel().0,
        );
        assert!(library.refresh_if_changed(&settings(), ScanTrigger::Live));
        let first = library.current(&settings());
        assert!(!library.refresh_if_changed(&settings(), ScanTrigger::Manual));
        assert!(Arc::ptr_eq(&first, &library.current(&settings())));
        assert_eq!(library.last_trigger(), Some(ScanTrigger::Live));
        // the game rewrote the save
        store.replace(FakeStore::new(&[], &[]).with_file("Azula.d2s", Ok(Vec::new()), 5));
        assert!(library.refresh_if_changed(&settings(), ScanTrigger::Manual));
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
        assert!(library.refresh_if_changed(&french, ScanTrigger::Live));
        assert_eq!(library.current(&french).languages.ui, Language::Fr);
    }

    #[test]
    fn a_check_with_other_settings_scans_even_if_the_fingerprint_is_the_same() {
        let library = library(FakeStore::new(&["Azula.d2s", "Mules/Toto.d2s"], &["Mules"]));
        library.current(&settings());
        let mules = ScanSettings {
            saves_dir: saves("Mules"),
            languages: ENGLISH,
        };
        assert!(library.refresh_if_changed(&mules, ScanTrigger::Live));
        assert_eq!(library.current(&mules).root, saves("Mules"));
        assert_eq!(library.last_trigger(), Some(ScanTrigger::Live));
        // an absent folder has the fingerprint 0 in every language
        let absent = |ui| ScanSettings {
            saves_dir: saves("Absent"),
            languages: Languages {
                ui,
                items: Language::En,
            },
        };
        library.refresh(&absent(Language::En), ScanTrigger::Manual);
        assert!(library.refresh_if_changed(&absent(Language::Fr), ScanTrigger::Live));
        assert_eq!(
            library.current(&absent(Language::Fr)).languages.ui,
            Language::Fr
        );
    }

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
}
