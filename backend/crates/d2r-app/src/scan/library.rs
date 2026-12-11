//! The save library: the snapshot of the last
//! scan, shared between threads, rebuilt on demand or when it no longer matches the settings.

use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use d2r_core::describe::item_describer::ItemDescriber;
use serde::{Deserialize, Serialize};

use crate::save_store::SaveStore;
use crate::scan::Languages;
use crate::scan::parse_cache::{CacheStats, SaveCache};
use crate::scan::snapshot::{Snapshot, quick_fingerprint, scan_saves};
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
}

impl ScanSettings {
    /// Folder of the saves and languages of `settings`.
    pub(crate) fn of(settings: &Settings) -> Self {
        ScanSettings {
            saves_dir: settings.saves_dir.clone(),
            languages: Languages {
                ui: settings.language,
                items: settings.item_language,
            },
        }
    }
}

/// A finished scan, sent by the library to the history of the scans.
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

/// The library of the saves, read through `store`; each scan is sent to `runs`.
///
/// Two locks: `scanning`, held during a scan, makes the scans one at a time; `published`,
/// held only to read or replace the snapshot, lets a read of a fresh snapshot go without
/// waiting for a scan in progress. `scanning` is always taken first: `published` is never
/// held while taking `scanning`, so the two cannot deadlock.
pub struct SaveLibrary<S, C> {
    store: S,
    clock: C,
    describer: ItemDescriber<'static>,
    published: RwLock<Published>,
    scanning: Mutex<SaveCache>,
    runs: Sender<ScanRun>,
}

/// The last snapshot and the trigger of the last scan, published together once per scan.
#[derive(Default)]
struct Published {
    snapshot: Option<Arc<Snapshot>>,
    last_trigger: Option<ScanTrigger>,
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
            published: RwLock::default(),
            scanning: Mutex::default(),
            runs,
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
            && quick_fingerprint(&self.store, &settings.saves_dir, settings.languages)
                == snapshot.fingerprint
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

    /// Scans with `scanning` held, logs the result, sends the run, then publishes the
    /// snapshot; the run.
    fn refresh_locked(
        &self,
        cache: &mut SaveCache,
        settings: &ScanSettings,
        trigger: ScanTrigger,
    ) -> ScanRun {
        let start = self.clock.now();
        let snapshot = Arc::new(scan_saves(
            &self.store,
            &self.describer,
            &self.clock,
            &settings.saves_dir,
            settings.languages,
            cache,
        ));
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
        // sent with `scanning` held, so that the runs arrive in the order of the scans, and
        // before the snapshot is published, so that a reader who sees it finds its run in
        // the channel; a history that no longer receives them does not stop the scans
        let run = ScanRun {
            trigger,
            started_at: start,
            snapshot: Arc::clone(&snapshot),
            stats,
        };
        let _ = self.runs.send(run.clone());
        *self.published_mut() = Published {
            snapshot: Some(snapshot),
            last_trigger: Some(trigger),
        };
        run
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
    use std::time::Duration;

    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::language::Language;
    use tracing::Level;

    use super::{SaveLibrary, ScanRun, ScanSettings, ScanTrigger};
    use crate::save_store::{FileMetadata, SaveStore, SaveStoreError};
    use crate::scan::Languages;
    use crate::scan::parse_cache::CacheStats;
    use crate::testing::clock::FakeClock;
    use crate::testing::log_capture::captured;
    use crate::testing::save_store::{FakeStore, GatedStore, SAVES, WAIT, saves};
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
                    started_at: Timestamp::from_millis(1000),
                    snapshot: Arc::clone(&first),
                    stats: stats(1, 0),
                },
                ScanRun {
                    trigger: ScanTrigger::Manual,
                    started_at: Timestamp::from_millis(1125),
                    snapshot: Arc::clone(&second),
                    stats: stats(0, 1),
                },
            ]
        );
        assert!(Arc::ptr_eq(&sent[0].snapshot, &first));
        assert!(Arc::ptr_eq(&sent[1].snapshot, &second));
        assert_eq!(
            [first.scanned_at, second.scanned_at].map(Timestamp::as_millis),
            [1100, 1175]
        );
    }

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

    #[test]
    fn a_check_with_other_settings_scans_even_if_the_fingerprint_is_the_same() {
        let library = library(FakeStore::new(&["Azula.d2s", "Mules/Toto.d2s"], &["Mules"]));
        library.current(&settings());
        let mules = ScanSettings {
            saves_dir: saves("Mules"),
            languages: ENGLISH,
        };
        assert!(
            library
                .refresh_if_changed(&mules, ScanTrigger::Live)
                .is_some()
        );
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
        assert!(
            library
                .refresh_if_changed(&absent(Language::Fr), ScanTrigger::Live)
                .is_some()
        );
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

    /// Library of a gated store, whose scans are sent to `runs`.
    fn gated_sending(runs: mpsc::Sender<ScanRun>) -> Arc<SaveLibrary<GatedStore, FakeClock>> {
        Arc::new(SaveLibrary::new(
            GatedStore::new(FakeStore::new(&["Azula.d2s"], &[])),
            FakeClock::new(1000, 25),
            ItemDescriber::game(),
            runs,
        ))
    }

    /// Library of a gated store, whose scans nobody receives.
    fn gated_library() -> Arc<SaveLibrary<GatedStore, FakeClock>> {
        gated_sending(mpsc::channel().0)
    }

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

    #[test]
    fn a_read_without_snapshot_shares_the_scan_in_progress() {
        let (runs, received) = mpsc::channel();
        let library = gated_sending(runs);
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
                let _ = read.send(library.current(&settings()));
            })
        };
        // without snapshot, the read waits for the scan in progress
        assert!(read_rx.recv_timeout(Duration::from_millis(200)).is_err());
        release.send(()).expect("scan waiting");
        scan.join().expect("scan thread");
        reader.join().expect("reader thread");
        let shared = read_rx.recv_timeout(WAIT).expect("read");
        assert!(Arc::ptr_eq(&shared, &library.current(&settings())));
        assert_eq!(library.last_trigger(), Some(ScanTrigger::Manual));
        assert_eq!(received.try_iter().count(), 1);
    }
}
