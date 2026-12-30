//! History of the scans, kept in a file of the data folder. Each scan is compared with the saves of the
//! previous one, by their signatures: the new, modified and removed saves are detailed, and
//! everything counts as rewritten when the folder, a language or the build changed since the
//! last scan that changed something.

use std::collections::BTreeMap;
use std::time::Duration;

use d2r_game_data::language::Language;
use d2r_save::error::ReadError;
use serde::{Deserialize, Serialize};

use crate::history::guarded::Guarded;
use crate::history::history_store::HistoryStore;
use crate::history::history_store::{HistoryPageSize, RunPage, page_of};
use crate::save_store::{SaveError, SaveStoreError};
use crate::scan::library::{ScanRun, ScanTrigger};
use crate::time::timestamp::Timestamp;

/// Version of what the history compares: a new version of the
/// application counts every save as rewritten.
pub const BUILD: &str = concat!("1-", env!("CARGO_PKG_VERSION"));

/// Number of the most recent scans among which those without change are kept (RG-BD-02).
const HISTORY: u64 = 2000;

/// What a scan found for the save of an owner, in the detail of the scan.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FileChange {
    /// Not seen by the previous scan.
    New,
    /// Changed since the previous scan.
    Modified,
    /// Counted again by a full rewrite.
    Rewritten,
    /// Seen by the previous scan only (deleted, or moved under another identifier).
    Removed,
    /// Could not be read.
    Error(#[serde(with = "SaveErrorDef")] SaveError),
}

/// [`SaveError`] with all its data, as kept in the file (the API only writes its variant).
#[derive(Serialize, Deserialize)]
#[serde(remote = "SaveError")]
enum SaveErrorDef {
    Store(SaveStoreError),
    Format(ReadError),
}

/// A line of the detail of a scan.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanDetail {
    /// Identifier of the character or of the stash.
    pub owner_id: String,
    /// What the scan found.
    pub change: FileChange,
}

/// A scan, as kept in the history.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanRecord {
    /// Number of the scan, from 1, never reused.
    pub id: u64,
    /// Start.
    pub started_at: Timestamp,
    /// Duration, written in milliseconds.
    #[serde(rename = "durationMillis", with = "crate::time::millis")]
    pub duration: Duration,
    /// What started it.
    pub trigger: ScanTrigger,
    /// The save folder.
    pub saves_dir: String,
    /// Language of the interface.
    pub language: Language,
    /// Language of the items.
    pub item_language: Language,
    /// [`BUILD`] of the application.
    pub build: String,
    /// Fingerprint of the saves: its 64 bits in lower case hexadecimal, without leading zeros.
    pub fingerprint: String,
    /// At least one save new, modified, rewritten or removed.
    pub changed: bool,
    /// Saves new, modified or rewritten.
    pub written_files: usize,
    /// Saves removed.
    pub removed_files: usize,
    /// Saves read again from the disk.
    pub reparsed_files: usize,
    /// Saves taken from the cache.
    pub cached_files: usize,
    /// Every save counted as rewritten (other folder, language or build).
    pub full_rewrite: bool,
    /// The read errors, then the new, modified or rewritten saves in the order of the walk,
    /// then the removed ones.
    pub details: Vec<ScanDetail>,
    /// Characters.
    pub character_count: usize,
    /// Shared stashes.
    pub stash_count: usize,
    /// Listed items.
    pub item_count: usize,
    /// Characters and stashes that could not be read.
    pub error_count: usize,
}

/// What the saves were compared with: the folder, the languages and the build of the last
/// scan that changed something.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanBase {
    /// The save folder.
    pub saves_dir: String,
    /// Language of the interface.
    pub language: Language,
    /// Language of the items.
    pub item_language: Language,
    /// [`BUILD`] of the application.
    pub build: String,
}

/// Which scans of the history a page shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScanFilter {
    /// Every scan.
    All,
    /// Without the scans that changed nothing, unless they had saves that cannot be read.
    HideUnchanged,
}

impl ScanFilter {
    /// Whether a page shows the scan `run`.
    pub fn shows(self, run: &ScanRecord) -> bool {
        self == ScanFilter::All || run.changed || run.error_count > 0
    }
}

/// The content of the file of the history of the scans.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanHistoryData {
    /// Base of the last scan that changed something, none before.
    pub last_written: Option<ScanBase>,
    /// Signature of each save seen by the last scan, by owner.
    pub signatures: BTreeMap<String, String>,
    /// The scans, from the oldest.
    pub runs: Vec<ScanRecord>,
}

/// The history of the scans given to [`ScanHistory::record`], kept through `store`.
pub struct ScanHistory<H> {
    store: H,
    data: Guarded<ScanHistoryData>,
}

impl<H: HistoryStore<ScanHistoryData>> ScanHistory<H> {
    /// The history read from `store`; an unreadable history is logged and starts empty.
    pub fn new(store: H) -> Self {
        let data = Guarded::loaded(store.load(), "scans");
        ScanHistory { store, data }
    }

    /// Records the scan `run` and writes the history; a failed write is logged and the scan
    /// stays in memory.
    pub fn record(&self, run: &ScanRun) {
        let mut data = self.data.lock();
        let snapshot = &run.snapshot;
        let base = ScanBase {
            saves_dir: snapshot.root.display().to_string(),
            language: snapshot.languages.ui,
            item_language: snapshot.languages.items,
            build: BUILD.to_owned(),
        };
        let full = data.last_written.as_ref() != Some(&base);
        let mut previous = if full {
            BTreeMap::new()
        } else {
            std::mem::take(&mut data.signatures)
        };
        let errors = snapshot
            .characters
            .iter()
            .map(|c| (&c.id, &c.error))
            .chain(snapshot.stashes.iter().map(|s| (&s.id, &s.error)))
            .filter_map(|(id, error)| Some(detail(id, FileChange::Error(error.clone()?))));
        let mut details: Vec<ScanDetail> = errors.collect();
        let error_count = details.len();
        let mut written = 0;
        for signature in &snapshot.signatures {
            let change = match previous.remove(&signature.owner_id) {
                Some(value) if value == signature.value => continue,
                _ if full => FileChange::Rewritten,
                Some(_) => FileChange::Modified,
                None => FileChange::New,
            };
            written += 1;
            details.push(detail(&signature.owner_id, change));
        }
        details.extend(previous.keys().map(|id| detail(id, FileChange::Removed)));
        let changed = written + previous.len() > 0;
        let id = data.runs.last().map_or(1, |run| run.id + 1);
        data.runs.push(ScanRecord {
            id,
            started_at: run.started_at,
            duration: snapshot
                .scanned_at
                .saturating_duration_since(run.started_at),
            trigger: run.trigger,
            saves_dir: base.saves_dir.clone(),
            language: base.language,
            item_language: base.item_language,
            build: base.build.clone(),
            fingerprint: format!("{:x}", snapshot.fingerprint),
            changed,
            written_files: written,
            removed_files: previous.len(),
            reparsed_files: run.stats.reread,
            cached_files: run.stats.from_cache,
            full_rewrite: full,
            details,
            character_count: snapshot.characters.len(),
            stash_count: snapshot.stashes.len(),
            item_count: snapshot.items.len(),
            error_count,
        });
        data.signatures = snapshot
            .signatures
            .iter()
            .map(|s| (s.owner_id.clone(), s.value.clone()))
            .collect();
        if changed {
            data.last_written = Some(base);
        }
        // without change, only the scans of ids above `id - HISTORY` (RG-BD-02), without going
        // below 0
        data.runs.retain(|run| run.changed || run.id + HISTORY > id);
        if let Err(error) = self.store.save(&data) {
            tracing::warn!("Cannot write the history of the scans: {error}");
        }
    }

    /// Reads the history from the store again, replacing the one in memory (after an import
    /// of the data); an unreadable history is logged and starts empty.
    pub fn reload(&self) {
        self.data.reload(self.store.load(), "scans");
    }

    /// The page `page` of `size` scans among those `filter` shows, the most recent first
    /// (`GET /api/scans`); the total counts these scans only.
    pub fn page(
        &self,
        filter: ScanFilter,
        page: u32,
        size: HistoryPageSize,
    ) -> RunPage<ScanRecord> {
        let data = self.data.lock();
        page_of(data.runs.iter().filter(|run| filter.shows(run)), page, size)
    }
}

/// A line of the detail.
fn detail(owner_id: &str, change: FileChange) -> ScanDetail {
    ScanDetail {
        owner_id: owner_id.to_owned(),
        change,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::Path;
    use std::sync::Arc;
    use std::time::Duration;

    use d2r_core::game_mode::GameMode;
    use d2r_game_data::language::Language;
    use d2r_save::error::ReadError;
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{
        BUILD, FileChange, ScanBase, ScanDetail, ScanFilter, ScanHistory, ScanHistoryData,
        ScanRecord,
    };
    use crate::history::history_store::HistoryPageSize;
    use crate::save_store::{SaveError, SaveStoreError};
    use crate::scan::library::{ScanRun, ScanSettings, ScanTrigger};
    use crate::scan::parse_cache::{CacheStats, SaveCache};
    use crate::scan::snapshot::{Snapshot, scan_saves};
    use crate::scan::{Languages, MiscItems};
    use crate::testing::clock::FakeClock;
    use crate::testing::history_store::FakeHistoryStore;
    use crate::testing::log_capture::{captured, captured_with_targets};
    use crate::testing::save_store::{FakeStore, SAVES, saves};
    use crate::time::timestamp::Timestamp;

    const EIKAR: &[u8] = include_bytes!("../../../../testdata/saves/Eikar.d2s");
    const LYDIA: &[u8] = include_bytes!("../../../../testdata/saves/Lydia.d2s");
    const TOTO: &[u8] = include_bytes!("../../../../testdata/saves/TotoI.d2s");
    const MODERN: &[u8] =
        include_bytes!("../../../../testdata/saves/ModernSharedStashSoftCoreV2.d2i");

    const ENGLISH: Languages = Languages {
        ui: Language::En,
        items: Language::En,
    };

    /// Snapshot of the folder `root` of `store`, scanned in `languages`, from 1000 by 25 ms.
    fn scanned(store: &FakeStore, root: &Path, languages: Languages) -> Arc<Snapshot> {
        Arc::new(scan_saves(
            store,
            &FakeClock::new(1000, 25),
            &ScanSettings {
                saves_dir: root.to_path_buf(),
                languages,
                misc_items: MiscItems::Hidden,
                game_mode: GameMode::default(),
            },
            &mut SaveCache::default(),
        ))
    }

    /// The history read from `store`.
    fn history_of(store: FakeHistoryStore) -> ScanHistory<FakeHistoryStore> {
        ScanHistory::new(store)
    }

    /// The scan `snapshot` started at 900 with the trigger `trigger`, 2 saves read again and 1
    /// from the cache.
    fn run_of(trigger: ScanTrigger, snapshot: &Arc<Snapshot>) -> ScanRun {
        ScanRun {
            trigger,
            started_at: Timestamp::from_millis(900),
            snapshot: Arc::clone(snapshot),
            stats: CacheStats {
                reread: 2,
                from_cache: 1,
            },
        }
    }

    /// Eikar and Lydia, and the shared stash, at the root.
    fn first_saves() -> FakeStore {
        FakeStore::new(&[], &[])
            .with_file("Eikar.d2s", Ok(EIKAR.to_vec()), 5)
            .with_file("Lydia.d2s", Ok(LYDIA.to_vec()), 5)
            .with_file("ModernShared.d2i", Ok(MODERN.to_vec()), 7)
    }

    /// Records the scheduled scan `snapshot` ([`run_of`]) in `history`; its record.
    fn record(history: &ScanHistory<FakeHistoryStore>, snapshot: &Arc<Snapshot>) -> ScanRecord {
        history.record(&run_of(ScanTrigger::Scheduled, snapshot));
        history
            .page(
                ScanFilter::All,
                0,
                HistoryPageSize::new(1).expect("a page size"),
            )
            .items
            .remove(0)
    }

    /// The detail of a scan, as identifiers and changes.
    fn changes(record: &ScanRecord) -> Vec<(&str, FileChange)> {
        record
            .details
            .iter()
            .map(|d| (d.owner_id.as_str(), d.change.clone()))
            .collect()
    }

    fn base(saves_dir: &str, language: Language, build: &str) -> ScanBase {
        ScanBase {
            saves_dir: saves_dir.to_owned(),
            language,
            item_language: Language::En,
            build: build.to_owned(),
        }
    }

    #[tag(unit)]
    #[test]
    fn the_build_is_the_format_then_the_version_of_the_application() {
        assert_eq!(BUILD, format!("1-{}", env!("CARGO_PKG_VERSION")));
    }

    #[tag(integration)]
    #[test]
    fn the_first_scan_rewrites_every_save_and_is_written_to_the_store() {
        let store = FakeHistoryStore::default();
        let history = history_of(store.clone());
        let snapshot = scanned(&first_saves(), Path::new(SAVES), ENGLISH);
        let record = record(&history, &snapshot);
        let rewritten = |id: &str| ScanDetail {
            owner_id: id.to_owned(),
            change: FileChange::Rewritten,
        };
        assert_eq!(
            record,
            ScanRecord {
                id: 1,
                started_at: Timestamp::from_millis(900),
                duration: Duration::from_millis(snapshot.scanned_at.as_millis() as u64 - 900),
                trigger: ScanTrigger::Scheduled,
                saves_dir: SAVES.to_owned(),
                language: Language::En,
                item_language: Language::En,
                build: BUILD.to_owned(),
                fingerprint: format!("{:x}", snapshot.fingerprint),
                changed: true,
                written_files: 3,
                removed_files: 0,
                reparsed_files: 2,
                cached_files: 1,
                full_rewrite: true,
                details: vec![
                    rewritten("/Eikar"),
                    rewritten("/Lydia"),
                    rewritten("/ModernShared.d2i")
                ],
                character_count: 2,
                stash_count: 1,
                item_count: snapshot.items.len(),
                error_count: 0,
            }
        );
        assert!(record.item_count > 0);
        let signatures = snapshot
            .signatures
            .iter()
            .map(|s| (s.owner_id.clone(), s.value.clone()))
            .collect();
        assert_eq!(
            store.scans(),
            Some(ScanHistoryData {
                last_written: Some(base(SAVES, Language::En, BUILD)),
                signatures,
                runs: vec![record],
            })
        );
    }

    #[tag(integration)]
    #[test]
    fn the_history_read_again_replaces_the_one_in_memory() {
        let store = FakeHistoryStore::default();
        let history = history_of(store.clone());
        let snapshot = scanned(&first_saves(), Path::new(SAVES), ENGLISH);
        let _ = record(&history, &snapshot);
        let _ = store.with_scans(ScanHistoryData::default());
        history.reload();
        let page = || {
            history.page(
                ScanFilter::All,
                0,
                HistoryPageSize::new(20).expect("a page size"),
            )
        };
        assert_eq!(page().total, 0);
        // the next scan rewrites every save, as after a history without its last base
        let again = record(&history, &snapshot);
        assert_eq!((again.id, again.full_rewrite), (1, true));
    }

    #[tag(integration)]
    #[test]
    fn a_scan_that_ends_before_its_start_lasted_no_time() {
        // the clock went back during the scan
        let history = history_of(FakeHistoryStore::default());
        let mut snapshot = scanned(&first_saves(), Path::new(SAVES), ENGLISH);
        Arc::get_mut(&mut snapshot).expect("alone").scanned_at = Timestamp::from_millis(850);
        assert_eq!(record(&history, &snapshot).duration, Duration::ZERO);
    }

    #[tag(integration)]
    #[test]
    fn the_fingerprint_is_written_as_its_64_bits_in_hexadecimal() {
        let history = history_of(FakeHistoryStore::default());
        let mut snapshot = scanned(&first_saves(), Path::new(SAVES), ENGLISH);
        Arc::get_mut(&mut snapshot).expect("alone").fingerprint = -2;
        assert_eq!(record(&history, &snapshot).fingerprint, "fffffffffffffffe");
    }

    #[tag(integration)]
    #[test]
    fn a_scan_that_finds_the_same_saves_changes_nothing() {
        let history = history_of(FakeHistoryStore::default());
        let snapshot = scanned(&first_saves(), Path::new(SAVES), ENGLISH);
        record(&history, &snapshot);
        let second = record(&history, &snapshot);
        assert_eq!(
            (
                second.id,
                second.changed,
                second.written_files,
                second.removed_files,
                second.full_rewrite,
                second.details.len()
            ),
            (2, false, 0, 0, false, 0)
        );
    }

    #[tag(integration)]
    #[test]
    fn the_errors_come_first_then_the_new_and_modified_saves_then_the_removed_ones() {
        let history = history_of(FakeHistoryStore::default());
        record(
            &history,
            &scanned(&first_saves(), Path::new(SAVES), ENGLISH),
        );
        let files = FakeStore::new(&["Broken.d2s"], &[])
            .with_file("Eikar.d2s", Ok(EIKAR.to_vec()), 6)
            .with_file("ModernShared.d2i", Ok(MODERN.to_vec()), 7)
            .with_file("TotoI.d2s", Ok(TOTO.to_vec()), 5)
            .with_file("ModernWrong.d2i", Err("locked"), 5);
        let snapshot = scanned(&files, Path::new(SAVES), ENGLISH);
        let character_error = snapshot.characters[0].error.clone().expect("an error");
        let stash_error = snapshot.stashes[1].error.clone().expect("an error");
        let record = record(&history, &snapshot);
        assert_eq!(
            changes(&record),
            [
                ("/Broken", FileChange::Error(character_error)),
                ("/ModernWrong.d2i", FileChange::Error(stash_error)),
                ("/Broken", FileChange::New),
                ("/Eikar", FileChange::Modified),
                ("/ModernWrong.d2i", FileChange::New),
                ("/TotoI", FileChange::New),
                ("/Lydia", FileChange::Removed),
            ]
        );
        assert_eq!(
            (
                record.changed,
                record.written_files,
                record.removed_files,
                record.full_rewrite,
                record.error_count
            ),
            (true, 4, 1, false, 2)
        );
    }

    #[tag(integration)]
    #[test]
    fn another_folder_or_language_rewrites_every_save() {
        let files = FakeStore::new(&[], &["Mules"])
            .with_file("Eikar.d2s", Ok(EIKAR.to_vec()), 5)
            .with_file("Mules/Lydia.d2s", Ok(LYDIA.to_vec()), 5);
        let history = history_of(FakeHistoryStore::default());
        record(&history, &scanned(&files, Path::new(SAVES), ENGLISH));
        let french = |ui, items| Languages { ui, items };
        for (root, languages) in [
            (saves("Mules"), ENGLISH),
            (saves("Mules"), french(Language::Fr, Language::En)),
            (saves("Mules"), french(Language::Fr, Language::Fr)),
        ] {
            let record = record(&history, &scanned(&files, &root, languages));
            assert!(record.full_rewrite);
            assert_eq!(changes(&record), [("/Lydia", FileChange::Rewritten)]);
        }
    }

    #[tag(integration)]
    #[test]
    fn another_build_rewrites_every_save() {
        let older = ScanHistoryData {
            last_written: Some(base(SAVES, Language::En, "1-0.16.0")),
            signatures: BTreeMap::from([("/Eikar".to_owned(), "5:1952:Eikar.d2s".to_owned())]),
            runs: Vec::new(),
        };
        let history = history_of(FakeHistoryStore::default().with_scans(older));
        let files = FakeStore::new(&[], &[]).with_file("Eikar.d2s", Ok(EIKAR.to_vec()), 5);
        let record = record(&history, &scanned(&files, Path::new(SAVES), ENGLISH));
        assert_eq!(
            (record.id, changes(&record)),
            (1, vec![("/Eikar", FileChange::Rewritten)])
        );
    }

    #[tag(integration)]
    #[test]
    fn a_full_rewrite_without_saves_changes_nothing_and_keeps_the_base_of_the_last_change() {
        let store = FakeHistoryStore::default();
        let history = history_of(store.clone());
        let files = first_saves();
        record(&history, &scanned(&files, Path::new(SAVES), ENGLISH));
        let empty = record(&history, &scanned(&files, &saves("Absent"), ENGLISH));
        assert_eq!(
            (empty.full_rewrite, empty.changed, empty.details.len()),
            (true, false, 0)
        );
        let written = store.scans().expect("written");
        assert_eq!(written.last_written, Some(base(SAVES, Language::En, BUILD)));
        assert!(written.signatures.is_empty());
        // back to the saves: compared with nothing, as the full rewrite removed them
        let back = record(&history, &scanned(&files, Path::new(SAVES), ENGLISH));
        assert!(!back.full_rewrite);
        assert_eq!(
            changes(&back),
            [
                ("/Eikar", FileChange::New),
                ("/Lydia", FileChange::New),
                ("/ModernShared.d2i", FileChange::New)
            ]
        );
    }

    /// A record of the history numbered `id`.
    fn numbered(template: &ScanRecord, id: u64, changed: bool) -> ScanRecord {
        ScanRecord {
            id,
            changed,
            ..template.clone()
        }
    }

    #[tag(integration)]
    #[test]
    fn only_the_scans_without_change_beyond_the_last_2000_are_removed() {
        let history = history_of(FakeHistoryStore::default());
        let snapshot = scanned(&first_saves(), Path::new(SAVES), ENGLISH);
        let template = record(&history, &snapshot);
        let runs = (1..=2000)
            .map(|id| numbered(&template, id, id % 2 == 0))
            .collect();
        let older = ScanHistoryData {
            runs,
            ..ScanHistoryData::default()
        };
        let store = FakeHistoryStore::default().with_scans(older);
        let history = history_of(store.clone());
        // 2001 removes the scan 1, without change
        assert_eq!(record(&history, &snapshot).id, 2001);
        assert_eq!(
            history
                .page(
                    ScanFilter::All,
                    0,
                    HistoryPageSize::new(1).expect("a page size")
                )
                .total,
            2000
        );
        // 2002 keeps the scan 2, which changed something, and 2003 removes the scan 3
        record(&history, &snapshot);
        assert_eq!(
            history
                .page(
                    ScanFilter::All,
                    0,
                    HistoryPageSize::new(1).expect("a page size")
                )
                .total,
            2001
        );
        record(&history, &snapshot);
        assert_eq!(
            history
                .page(
                    ScanFilter::All,
                    0,
                    HistoryPageSize::new(1).expect("a page size")
                )
                .total,
            2001
        );
        let oldest: Vec<u64> = store.scans().expect("written").runs[..3]
            .iter()
            .map(|r| r.id)
            .collect();
        assert_eq!(oldest, [2, 4, 5]);
    }

    #[tag(integration)]
    #[test]
    fn a_scan_that_only_removes_saves_changes_something() {
        let history = history_of(FakeHistoryStore::default());
        record(
            &history,
            &scanned(&first_saves(), Path::new(SAVES), ENGLISH),
        );
        let files = FakeStore::new(&[], &[])
            .with_file("Eikar.d2s", Ok(EIKAR.to_vec()), 5)
            .with_file("ModernShared.d2i", Ok(MODERN.to_vec()), 7);
        let record = record(&history, &scanned(&files, Path::new(SAVES), ENGLISH));
        assert_eq!(
            (record.changed, record.written_files, record.removed_files),
            (true, 0, 1)
        );
        assert_eq!(changes(&record), [("/Lydia", FileChange::Removed)]);
    }

    #[tag(integration)]
    #[test]
    fn the_scans_without_change_are_removed_2000_numbers_after_theirs() {
        let history = history_of(FakeHistoryStore::default());
        let snapshot = scanned(&first_saves(), Path::new(SAVES), ENGLISH);
        let template = record(&history, &snapshot);
        let older = ScanHistoryData {
            runs: (5000..7000)
                .map(|id| numbered(&template, id, false))
                .collect(),
            ..ScanHistoryData::default()
        };
        let store = FakeHistoryStore::default().with_scans(older);
        let history = history_of(store.clone());
        assert_eq!(record(&history, &snapshot).id, 7000);
        let runs = store.scans().expect("written").runs;
        assert_eq!((runs.len(), runs[0].id), (2000, 5001));
    }

    #[tag(integration)]
    #[test]
    fn an_unreadable_history_is_logged_and_starts_empty() {
        let (history, logs) =
            captured(|| history_of(FakeHistoryStore::default().unreadable("invalid JSON")));
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "The history of the scans cannot be read, it starts empty: invalid JSON".to_owned()
            )]
        );
        assert_eq!(
            history
                .page(
                    ScanFilter::All,
                    0,
                    HistoryPageSize::new(20).expect("a page size")
                )
                .total,
            0
        );
        let record = record(
            &history,
            &scanned(&first_saves(), Path::new(SAVES), ENGLISH),
        );
        assert_eq!((record.id, record.full_rewrite), (1, true));
    }

    #[tag(unit)]
    #[test]
    fn an_absent_history_starts_empty_without_log() {
        let (history, logs) = captured(|| history_of(FakeHistoryStore::default()));
        assert_eq!(
            (
                logs,
                history
                    .page(
                        ScanFilter::All,
                        0,
                        HistoryPageSize::new(20).expect("a page size")
                    )
                    .total
            ),
            (Vec::new(), 0)
        );
    }

    #[tag(integration)]
    #[test]
    fn a_history_that_cannot_be_written_is_logged_and_kept_in_memory() {
        let history = history_of(FakeHistoryStore::default().unwritable());
        let snapshot = scanned(&first_saves(), Path::new(SAVES), ENGLISH);
        let (record, logs) = captured(|| record(&history, &snapshot));
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "Cannot write the history of the scans: disk full".to_owned()
            )]
        );
        assert_eq!(record.id, 1);
    }

    #[tag(integration)]
    #[test]
    fn a_history_that_cannot_be_written_is_logged_under_the_target_of_its_module() {
        let history = history_of(FakeHistoryStore::default().unwritable());
        let snapshot = scanned(&first_saves(), Path::new(SAVES), ENGLISH);
        let (_, logs) = captured_with_targets(|| record(&history, &snapshot));
        let targets: Vec<_> = logs.iter().map(|(_, target, _)| *target).collect();
        assert_eq!(targets, ["d2r_app::scan::scan_history"]);
    }

    #[tag(integration)]
    #[test]
    fn the_pages_hold_the_most_recent_scans_first() {
        let history = history_of(FakeHistoryStore::default());
        let snapshot = scanned(&first_saves(), Path::new(SAVES), ENGLISH);
        (0..3).for_each(|_| {
            record(&history, &snapshot);
        });
        let page = history.page(
            ScanFilter::All,
            0,
            HistoryPageSize::new(2).expect("a page size"),
        );
        assert_eq!(
            (
                page.items.iter().map(|r| r.id).collect::<Vec<_>>(),
                page.total
            ),
            (vec![3, 2], 3)
        );
    }

    #[tag(integration)]
    #[test]
    fn the_hidden_unchanged_scans_leave_those_with_unreadable_files_and_the_total() {
        let history = history_of(FakeHistoryStore::default());
        let readable = scanned(&first_saves(), Path::new(SAVES), ENGLISH);
        let unreadable = first_saves().with_file("Bad.d2s", Ok(vec![0]), 5);
        let unreadable = scanned(&unreadable, Path::new(SAVES), ENGLISH);
        let recorded = [&readable, &readable, &unreadable, &unreadable].map(|snapshot| {
            let record = record(&history, snapshot);
            (record.changed, record.error_count)
        });
        assert_eq!(recorded, [(true, 0), (false, 0), (true, 1), (false, 1)]);
        let page = |filter, page, size| {
            let size = HistoryPageSize::new(size).expect("a page size");
            let page = history.page(filter, page, size);
            let ids: Vec<_> = page.items.iter().map(|run| run.id).collect();
            (ids, page.total)
        };
        assert_eq!(page(ScanFilter::All, 0, 20), (vec![4, 3, 2, 1], 4));
        assert_eq!(page(ScanFilter::HideUnchanged, 0, 20), (vec![4, 3, 1], 3));
        assert_eq!(page(ScanFilter::HideUnchanged, 0, 2), (vec![4, 3], 3));
        assert_eq!(page(ScanFilter::HideUnchanged, 1, 2), (vec![1], 3));
    }

    #[tag(integration)]
    #[test]
    fn the_scans_are_recorded_in_their_order_and_written_at_once() {
        let store = FakeHistoryStore::default();
        let history = history_of(store.clone());
        let snapshot = scanned(&first_saves(), Path::new(SAVES), ENGLISH);
        let written = |store: &FakeHistoryStore| -> Vec<_> {
            store
                .scans()
                .expect("written")
                .runs
                .iter()
                .map(|r| (r.id, r.trigger))
                .collect()
        };
        history.record(&run_of(ScanTrigger::Live, &snapshot));
        assert_eq!(written(&store), [(1, ScanTrigger::Live)]);
        history.record(&run_of(ScanTrigger::Manual, &snapshot));
        assert_eq!(
            written(&store),
            [(1, ScanTrigger::Live), (2, ScanTrigger::Manual)]
        );
        assert_eq!(
            history
                .page(
                    ScanFilter::All,
                    0,
                    HistoryPageSize::new(1).expect("a page size")
                )
                .items[0]
                .trigger,
            ScanTrigger::Manual
        );
    }

    #[tag(integration)]
    #[test]
    fn the_history_is_written_in_json_with_the_whole_errors_and_read_back() {
        let error = |change| ScanDetail {
            owner_id: "/Azula".to_owned(),
            change,
        };
        let details = vec![
            error(FileChange::Error(SaveError::Format(ReadError::EndOfFile {
                bit: 12,
            }))),
            error(FileChange::Error(SaveError::Store(
                SaveStoreError::Unreadable {
                    file: saves("Azula.d2s"),
                    reason: "locked".to_owned(),
                },
            ))),
            error(FileChange::New),
            error(FileChange::Modified),
            error(FileChange::Rewritten),
            error(FileChange::Removed),
        ];
        let history = history_of(FakeHistoryStore::default());
        let snapshot = scanned(&first_saves(), Path::new(SAVES), ENGLISH);
        let record = ScanRecord {
            details,
            ..record(&history, &snapshot)
        };
        let data = ScanHistoryData {
            last_written: Some(base(SAVES, Language::Fr, BUILD)),
            signatures: BTreeMap::from([("/Azula".to_owned(), "1:2:Azula.d2s".to_owned())]),
            runs: vec![record],
        };
        let json = serde_json::to_string(&data).expect("written");
        assert_eq!(
            serde_json::from_str::<ScanHistoryData>(&json).expect("read"),
            data
        );
        let detail = serde_json::to_string(&data.runs[0].details[..2]).expect("written");
        assert_eq!(
            detail,
            concat!(
                r#"[{"ownerId":"/Azula","change":{"ERROR":{"Format":{"EndOfFile":{"bit":12}}}}},"#,
                r#"{"ownerId":"/Azula","change":{"ERROR":{"Store":{"Unreadable":"#,
                r#"{"file":"saves\\Azula.d2s","reason":"locked"}}}}}]"#
            )
        );
        assert!(json.starts_with(
            r#"{"lastWritten":{"savesDir":"saves","language":"fr","itemLanguage":"en","build":"#
        ));
        assert!(json.contains(r#""signatures":{"/Azula":"1:2:Azula.d2s"},"runs":[{"id":1,"startedAt":900,"durationMillis":"#));
        assert!(json.contains(r#""trigger":"SCHEDULED","savesDir":"saves","language":"en","#));
    }
}
