//! Reading of a save through the cache of the analysed files: the file is read and analysed only on a cache miss, and each read is logged.

use std::path::Path;
use std::sync::Arc;

use d2r_core::game_mode::GameMode;
use d2r_game_data::game_kind::GameKind;
use d2r_save::character::{Character, read_d2s};
use d2r_save::error::ReadError;
use d2r_save::stash::{StashTab, read_d2i};

use crate::error_chain::ErrorChain;
use crate::save_files::file_name;
use crate::save_store::{FileMetadata, SaveStore, SaveStoreError};
use crate::scan::is_ignored;
use crate::scan::numbered_items::{NumberedItem, character_items, stash_items};
use crate::scan::parse_cache::{ParseCache, ReadFile};
use crate::time::clock::Clock;
use crate::time::local_time::DateTime;
use crate::time::millis;
use crate::time::timestamp::Timestamp;

/// Analysis of the content of a save file.
pub(crate) trait Analysis {
    /// Analyses `bytes`.
    fn analyse(bytes: &[u8]) -> Self;

    /// Why the file is not a readable save, none if it is one.
    fn failure(&self) -> Option<String>;

    /// The items of the save `file` its scan ignores ([`is_ignored`]): their numbers, as the
    /// scan numbers them, their codes, and the kind of game whose tables do not know them.
    fn ignored_items(&self, file: &Path) -> Vec<IgnoredItem<'_>>;
}

/// An item a scan ignores: its number in its save, its code, and the kind of game of its save.
pub(crate) type IgnoredItem<'a> = (usize, &'a str, GameKind);

/// Among `items`, of a save of the kind of game `kind`, those the scan ignores.
fn ignored(kind: GameKind, items: Vec<NumberedItem<'_>>) -> Vec<IgnoredItem<'_>> {
    items
        .into_iter()
        .filter(|numbered| is_ignored(kind, numbered.item))
        .map(|numbered| (numbered.number, numbered.item.code.as_str(), kind))
        .collect()
}

/// A character, or why its file is not a readable `.d2s`.
impl Analysis for Result<Character, ReadError> {
    fn analyse(bytes: &[u8]) -> Self {
        read_d2s(bytes)
    }

    /// The error, followed by the chain of its causes.
    fn failure(&self) -> Option<String> {
        self.as_ref()
            .err()
            .map(|error| ErrorChain(error).to_string())
    }

    /// Those of a character, read in the tables of its game version.
    fn ignored_items(&self, _file: &Path) -> Vec<IgnoredItem<'_>> {
        self.as_ref().map_or_else(
            |_| Vec::new(),
            |character| {
                ignored(
                    GameKind::describing(character.game_version),
                    character_items(character),
                )
            },
        )
    }
}

/// The tabs of a shared stash: a `.d2i` is never unreadable, the errors stay in its tabs.
impl Analysis for Vec<StashTab> {
    fn analyse(bytes: &[u8]) -> Self {
        read_d2i(bytes)
    }

    fn failure(&self) -> Option<String> {
        None
    }

    /// Those of a shared stash, read in the tables of the kind of game of its file name.
    fn ignored_items(&self, file: &Path) -> Vec<IgnoredItem<'_>> {
        let kind = GameMode::of_shared_stash(&file_name(file)).game_kind;
        ignored(kind, stash_items(self))
    }
}

/// What reads the saves missing from the cache during a scan.
#[derive(Clone, Copy)]
pub(crate) struct Reader<'a> {
    /// Access to the files.
    pub(crate) store: &'a dyn SaveStore,
    /// Clock timing each read.
    pub(crate) clock: &'a dyn Clock,
    /// The scan started with an empty cache: every save is read, logged in debug only.
    pub(crate) cold: bool,
}

impl Reader<'_> {
    /// `file` and its analysis, whose date and size are `metadata`, taken from `cache` or read
    /// and kept there; `what` names the save in the logs. A file that cannot be read is
    /// neither kept nor logged: it is read again at the next scan.
    pub(crate) fn read<T: Analysis>(
        &self,
        cache: &mut ParseCache<ReadFile<T>>,
        file: &Path,
        metadata: FileMetadata,
        what: &str,
    ) -> Result<Arc<ReadFile<T>>, SaveStoreError> {
        if let Some(read) = cache.get(file, metadata) {
            return Ok(read);
        }
        // why read again: a modified save (already known), a new one, or an empty cache
        let modified_file = cache.known(file);
        let start = self.clock.now();
        let bytes = self.store.read(file)?;
        let analysis = T::analyse(&bytes);
        let read = cache.put(file, metadata, ReadFile { bytes, analysis });
        let millis = millis::of(self.clock.now().saturating_duration_since(start));
        let why = if modified_file {
            format!("modified on {}", self.local_date_time(metadata.modified))
        } else {
            "new".to_owned()
        };
        match read.analysis.failure() {
            Some(reason) => {
                tracing::warn!("{what} read again ({why}) in {millis} ms: unreadable ({reason})")
            }
            None if self.cold && !modified_file => {
                tracing::debug!("{what} read in {millis} ms (empty cache)");
            }
            None => tracing::info!("{what} read again ({why}) in {millis} ms"),
        }
        for (number, code, kind) in read.analysis.ignored_items(file) {
            tracing::warn!(
                "{what}: item {number} ({code}) ignored, its base is unknown to the {} tables",
                kind.key()
            );
        }
        Ok(read)
    }

    /// `at` as `yyyy-MM-dd HH:mm:ss`, in the local time of the clock at that instant.
    fn local_date_time(&self, at: Timestamp) -> String {
        format_date_time(self.clock.local_date_time(at))
    }
}

/// `time` as `yyyy-MM-dd HH:mm:ss`.
pub(crate) fn format_date_time(time: DateTime) -> String {
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        time.year, time.month, time.day, time.hour, time.minute, time.second
    )
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use d2r_save::character::Character;
    use d2r_save::error::ReadError;
    use d2r_save::stash::StashTab;
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{Reader, format_date_time};
    use crate::save_store::{FileMetadata, SaveStore, SaveStoreError};
    use crate::scan::parse_cache::{CacheStats, ParseCache, ReadFile};
    use crate::testing::clock::FakeClock;
    use crate::testing::log_capture::{Logged, captured};
    use crate::testing::save_store::{FakeStore, saves};
    use crate::time::local_time::DateTime;
    use crate::time::timestamp::Timestamp;

    const EIKAR: &[u8] = include_bytes!("../../../../testdata/saves/Eikar.d2s");
    const VALHARA: &[u8] = include_bytes!("../../../../testdata/saves/Valhara.d2s");
    const MODERN: &[u8] =
        include_bytes!("../../../../testdata/saves/ModernSharedStashSoftCoreV2.d2i");

    type Characters = ParseCache<ReadFile<Result<Character, ReadError>>>;

    /// Store of `file`, holding `content`, dated 2026-01-01.
    fn store(file: &str, content: Result<Vec<u8>, &str>) -> FakeStore {
        FakeStore::new(&[], &[]).with_file(file, content, 1_767_225_600_000)
    }

    /// Reads `file` of `store` through `cache` (the clock advancing by 25 ms, in UTC), with
    /// its logs.
    fn read<T: super::Analysis>(
        store: &FakeStore,
        cache: &mut ParseCache<ReadFile<T>>,
        file: &str,
        cold: bool,
    ) -> (Result<Arc<ReadFile<T>>, SaveStoreError>, Vec<Logged>) {
        read_in_zone(store, cache, file, cold, |_| 0)
    }

    /// Like `read`, the clock being in the time zone `zone`.
    fn read_in_zone<T: super::Analysis>(
        store: &FakeStore,
        cache: &mut ParseCache<ReadFile<T>>,
        file: &str,
        cold: bool,
        zone: fn(i64) -> i32,
    ) -> (Result<Arc<ReadFile<T>>, SaveStoreError>, Vec<Logged>) {
        let path = saves(file);
        let metadata = store.metadata(&path).expect("metadata");
        let reader = Reader {
            store,
            clock: &FakeClock::new(1000, 25).in_zone(zone),
            cold,
        };
        captured(|| reader.read(cache, &path, metadata, "Character Eikar"))
    }

    /// An empty character read from an empty file.
    fn unknown() -> ReadFile<Result<Character, ReadError>> {
        ReadFile {
            bytes: Vec::new(),
            analysis: Ok(Character::default()),
        }
    }

    /// Offset of the time of Paris in 2026: UTC+2 in summer (from March 29 to October 25,
    /// 1:00 UTC), UTC+1 otherwise.
    fn paris(millis: i64) -> i32 {
        if (1_774_746_000_000..1_792_890_000_000).contains(&millis) {
            7200
        } else {
            3600
        }
    }

    #[tag(integration)]
    #[test]
    fn a_new_save_is_read_logged_and_kept_then_reused_without_log() {
        let store = store("Eikar.d2s", Ok(EIKAR.to_vec()));
        let mut cache = Characters::default();
        let (first, logged) = read(&store, &mut cache, "Eikar.d2s", false);
        let first = first.expect("read");
        assert_eq!(first.analysis.as_ref().map(|c| c.level), Ok(95));
        assert_eq!(
            logged,
            [(
                Level::INFO,
                "Character Eikar read again (new) in 25 ms".to_owned()
            )]
        );
        let (second, logged) = read(&store, &mut cache, "Eikar.d2s", false);
        assert!(Arc::ptr_eq(&first, &second.expect("reused")));
        assert_eq!(logged, []);
        assert_eq!(
            cache.take_stats(),
            CacheStats {
                reread: 1,
                from_cache: 1
            }
        );
    }

    #[tag(integration)]
    #[test]
    fn a_modified_save_is_logged_with_its_date_even_in_a_cold_scan() {
        let store = store("Eikar.d2s", Ok(EIKAR.to_vec()));
        let mut cache = Characters::default();
        let old = FileMetadata {
            modified: Timestamp::from_millis(0),
            size: 0,
        };
        for cold in [false, true] {
            cache.put(&saves("Eikar.d2s"), old, unknown());
            let (read, logged) = read(&store, &mut cache, "Eikar.d2s", cold);
            assert_eq!(
                read.expect("read").analysis.as_ref().map(|c| c.level),
                Ok(95)
            );
            assert_eq!(
                logged,
                [(
                    Level::INFO,
                    "Character Eikar read again (modified on 2026-01-01 00:00:00) in 25 ms"
                        .to_owned()
                )]
            );
        }
    }

    #[tag(integration)]
    #[test]
    fn the_date_of_a_modified_save_is_in_local_time_at_that_date() {
        // the clock reads a time of winter: the offset is the one of the date of the file
        let winter = 1_767_225_600_000; // 2026-01-01 00:00:00 UTC
        let summer = 1_782_907_200_000; // 2026-07-01 12:00:00 UTC
        for (modified, local) in [
            (winter, "2026-01-01 01:00:00"),
            (summer, "2026-07-01 14:00:00"),
        ] {
            let store =
                FakeStore::new(&[], &[]).with_file("Eikar.d2s", Ok(EIKAR.to_vec()), modified);
            let mut cache = Characters::default();
            let old = FileMetadata {
                modified: Timestamp::from_millis(0),
                size: 0,
            };
            cache.put(&saves("Eikar.d2s"), old, unknown());
            let (_, logged) = read_in_zone(&store, &mut cache, "Eikar.d2s", false, paris);
            assert_eq!(
                logged,
                [(
                    Level::INFO,
                    format!("Character Eikar read again (modified on {local}) in 25 ms")
                )]
            );
        }
    }

    #[tag(integration)]
    #[test]
    fn a_save_read_in_a_cold_scan_is_logged_in_debug() {
        let store = store("Eikar.d2s", Ok(EIKAR.to_vec()));
        let (_, logged) = read(&store, &mut Characters::default(), "Eikar.d2s", true);
        assert_eq!(
            logged,
            [(
                Level::DEBUG,
                "Character Eikar read in 25 ms (empty cache)".to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unreadable_save_is_logged_as_a_warning_and_its_error_kept() {
        let store = store("Eikar.d2s", Ok(vec![0; 8]));
        let mut cache = Characters::default();
        for cold in [false, true] {
            let mut cache = Characters::default();
            let (read, logged) = read(&store, &mut cache, "Eikar.d2s", cold);
            assert_eq!(
                read.expect("analysed").analysis,
                Err(ReadError::InvalidSignature { found: 0 })
            );
            assert_eq!(
                logged,
                [(
                    Level::WARN,
                    "Character Eikar read again (new) in 25 ms: unreadable (save signature 0xaa55aa55 expected, found 0x00000000)"
                        .to_owned()
                )]
            );
        }
        let _ = read(&store, &mut cache, "Eikar.d2s", false);
        let (again, logged) = read(&store, &mut cache, "Eikar.d2s", false);
        assert!(again.expect("kept").analysis.is_err());
        assert_eq!(logged, []);
    }

    #[tag(unit)]
    #[test]
    fn a_file_that_cannot_be_read_is_neither_kept_nor_logged() {
        let store = store("Eikar.d2s", Err("locked"));
        let mut cache = Characters::default();
        let (read, logged) = read(&store, &mut cache, "Eikar.d2s", false);
        assert_eq!(
            read.map(|_| ()),
            Err(SaveStoreError::Unreadable {
                file: saves("Eikar.d2s"),
                reason: "locked".to_owned()
            })
        );
        assert_eq!(logged, []);
        assert!(!cache.known(Path::new("saves/Eikar.d2s")));
        assert_eq!(cache.take_stats(), CacheStats::default());
    }

    #[tag(integration)]
    #[test]
    fn a_shared_stash_is_never_unreadable() {
        let store = store("Shared.d2i", Ok(MODERN.to_vec()));
        let mut cache = ParseCache::<ReadFile<Vec<StashTab>>>::default();
        let (read, logged) = read(&store, &mut cache, "Shared.d2i", false);
        assert!(!read.expect("read").analysis.is_empty());
        assert_eq!(logged[0].0, Level::INFO);
    }

    /// Offset of the game version in a save of version 104 or later.
    const GAME_VERSION_OFFSET: usize = 248;

    #[tag(integration)]
    #[test]
    fn an_item_of_a_base_unknown_to_the_kind_of_game_is_logged_when_its_save_is_read() {
        // the reference stash holds a Crafted Sunder Charm (47, `cs2`), of a base of Reign of
        // the Warlock only; Valhara too (26), a character of Reign of the Warlock
        let warning = |number| {
            (
                Level::WARN,
                format!(
                    "Character Eikar: item {number} (cs2) ignored, its base is unknown to the \
                     expansion tables"
                ),
            )
        };
        let mut expansion = VALHARA.to_vec();
        expansion[GAME_VERSION_OFFSET] = 2;
        for cold in [false, true] {
            let stashes = |name: &str| {
                let store = store(name, Ok(MODERN.to_vec()));
                let mut cache = ParseCache::<ReadFile<Vec<StashTab>>>::default();
                let (_, logged) = read(&store, &mut cache, name, cold);
                let (_, again) = read(&store, &mut cache, name, cold);
                assert_eq!(again, []);
                logged.into_iter().skip(1).collect::<Vec<_>>()
            };
            assert_eq!(stashes("SharedStashSoftCoreV2.d2i"), [warning(47)]);
            assert_eq!(stashes("ModernSharedStashSoftCoreV2.d2i"), []);
            let characters = |content: &[u8]| {
                let store = store("Valhara.d2s", Ok(content.to_vec()));
                let (_, logged) = read(&store, &mut Characters::default(), "Valhara.d2s", cold);
                logged.into_iter().skip(1).collect::<Vec<_>>()
            };
            assert_eq!(characters(&expansion), [warning(26)]);
            assert_eq!(characters(VALHARA), []);
        }
    }

    #[tag(unit)]
    #[test]
    fn a_date_is_written_to_the_second() {
        let dates = [
            0,
            -1,
            951_782_400_000,
            1_709_210_096_999,
            1_767_225_599_000,
            4_107_542_400_000,
        ]
        .map(|millis| format_date_time(DateTime::of(millis)));
        assert_eq!(
            dates,
            [
                "1970-01-01 00:00:00",
                "1969-12-31 23:59:59",
                "2000-02-29 00:00:00",
                "2024-02-29 12:34:56",
                "2025-12-31 23:59:59",
                "2100-03-01 00:00:00",
            ]
        );
    }
}
