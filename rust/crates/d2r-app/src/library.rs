//! The save library (port of the snapshot cycle of `SaveLibrary`): the snapshot of the last
//! scan, shared between threads, rebuilt on demand or when it no longer matches the settings.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use d2r_core::describe::item_describer::ItemDescriber;

use crate::clock::Clock;
use crate::parse_cache::SaveCache;
use crate::save_store::SaveStore;
use crate::scan::Languages;
use crate::snapshot::{Snapshot, scan_saves};

/// What started a scan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ScanTrigger {
    /// First access to the library.
    Startup,
    /// Periodic scan.
    Scheduled,
    /// Asked by the user.
    Manual,
    /// Access after a change (settings, moved character) that invalidated the snapshot.
    Change,
}

impl ScanTrigger {
    /// Name of the trigger, as written in the API and in the logs.
    pub fn name(self) -> &'static str {
        match self {
            ScanTrigger::Startup => "STARTUP",
            ScanTrigger::Scheduled => "SCHEDULED",
            ScanTrigger::Manual => "MANUAL",
            ScanTrigger::Change => "CHANGE",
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

/// The library of the saves, read through `store`.
pub struct SaveLibrary<S, C> {
    store: S,
    clock: C,
    describer: ItemDescriber<'static>,
    state: Mutex<State>,
}

/// The last snapshot, the trigger of the last scan and the analyses of the save files.
#[derive(Default)]
struct State {
    snapshot: Option<Arc<Snapshot>>,
    last_trigger: Option<ScanTrigger>,
    cache: SaveCache,
}

impl<S: SaveStore, C: Clock> SaveLibrary<S, C> {
    /// Library without snapshot: the first access scans.
    pub fn new(store: S, clock: C, describer: ItemDescriber<'static>) -> Self {
        SaveLibrary {
            store,
            clock,
            describer,
            state: Mutex::default(),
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
            "Scan ({}) : {} personnages, {} objets en {} ms ({} fichiers relus, {} repris du cache)",
            trigger.name(),
            snapshot.characters.len(),
            snapshot.items.len(),
            snapshot.scanned_at - start,
            stats.reread,
            stats.from_cache
        );
        snapshot
    }
}

/// Whether `snapshot` was taken with `settings`.
fn is_fresh(snapshot: &Snapshot, settings: &ScanSettings) -> bool {
    snapshot.root == settings.saves_dir && snapshot.languages == settings.languages
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;
    use std::thread;

    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::language::Language;
    use tracing::Level;

    use super::{SaveLibrary, ScanSettings, ScanTrigger};
    use crate::fake_clock::FakeClock;
    use crate::fake_store::{FakeStore, SAVES, saves};
    use crate::log_capture::captured;
    use crate::scan::Languages;

    const ENGLISH: Languages = Languages {
        ui: Language::En,
        items: Language::En,
    };

    const MODERN: &[u8] = include_bytes!("../../../testdata/saves/ModernSharedStashSoftCoreV2.d2i");

    fn settings() -> ScanSettings {
        ScanSettings {
            saves_dir: Path::new(SAVES).to_path_buf(),
            languages: ENGLISH,
        }
    }

    /// Library of `store`, the clock starting at 1000 and advancing by 25 ms.
    fn library(store: FakeStore) -> SaveLibrary<FakeStore, FakeClock> {
        SaveLibrary::new(store, FakeClock::new(1000, 25), ItemDescriber::game())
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
                    "Scan (STARTUP) : 2 personnages, {} objets en 200 ms (3 fichiers relus, 0 repris du cache)",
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
                    "Scan (MANUAL) : 2 personnages, {} objets en 50 ms (0 fichiers relus, 3 repris du cache)",
                    next.items.len()
                )
            ))
        );
    }

    #[test]
    fn a_trigger_is_named_in_upper_case() {
        let names = [
            ScanTrigger::Startup,
            ScanTrigger::Scheduled,
            ScanTrigger::Manual,
            ScanTrigger::Change,
        ]
        .map(ScanTrigger::name);
        assert_eq!(names, ["STARTUP", "SCHEDULED", "MANUAL", "CHANGE"]);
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
