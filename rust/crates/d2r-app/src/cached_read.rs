//! Reading of a save through the cache of the analysed files (port of `SaveLibrary.cached` and
//! `logReload`): the file is read and analysed only on a cache miss, and each read is logged.

use std::path::Path;
use std::sync::Arc;

use d2r_save::character::{Character, read_d2s};
use d2r_save::error::ReadError;
use d2r_save::stash::{StashTab, read_d2i};

use crate::clock::Clock;
use crate::parse_cache::ParseCache;
use crate::save_store::{FileMetadata, SaveStore, SaveStoreError};

/// Analysis of the content of a save file.
pub(crate) trait Analysis {
    /// Analyses `bytes`.
    fn analyse(bytes: &[u8]) -> Self;

    /// Why the file is not a readable save, none if it is one.
    fn failure(&self) -> Option<String>;
}

/// A character, or why its file is not a readable `.d2s`.
impl Analysis for Result<Character, ReadError> {
    fn analyse(bytes: &[u8]) -> Self {
        read_d2s(bytes)
    }

    /// The error, as written by `Debug` until the errors have their text (step 6).
    fn failure(&self) -> Option<String> {
        self.as_ref().err().map(|error| format!("{error:?}"))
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
    /// Analysis of `file`, whose date and size are `metadata`, taken from `cache` or read and
    /// kept there; `what` names the save in the logs. A file that cannot be read is neither
    /// kept nor logged: it is read again at the next scan.
    pub(crate) fn read<T: Analysis>(
        &self,
        cache: &mut ParseCache<T>,
        file: &Path,
        metadata: FileMetadata,
        what: &str,
    ) -> Result<Arc<T>, SaveStoreError> {
        if let Some(analysis) = cache.get(file, metadata) {
            return Ok(analysis);
        }
        // why read again: a modified save (already known), a new one, or an empty cache
        let modified_file = cache.known(file);
        let start = self.clock.now_millis();
        let bytes = self.store.read(file)?;
        let analysis = cache.put(file, metadata, T::analyse(&bytes));
        let millis = self.clock.now_millis() - start;
        let why = if modified_file {
            format!("modified on {}", self.local_date_time(metadata.modified))
        } else {
            "new".to_owned()
        };
        match analysis.failure() {
            Some(reason) => {
                tracing::warn!("{what} read again ({why}) in {millis} ms: unreadable ({reason})")
            }
            None if self.cold && !modified_file => {
                tracing::debug!("{what} read in {millis} ms (empty cache)");
            }
            None => tracing::info!("{what} read again ({why}) in {millis} ms"),
        }
        Ok(analysis)
    }

    /// `millis` since 1970 as `yyyy-MM-dd HH:mm:ss`, in the local time of the clock at that
    /// instant (like `DateTimeFormatter.withZone(ZoneId.systemDefault())` in Java).
    fn local_date_time(&self, millis: i64) -> String {
        let offset = self.clock.utc_offset_seconds(millis);
        format_date_time(millis + i64::from(offset) * 1000)
    }
}

/// `millis` since 1970 as `yyyy-MM-dd HH:mm:ss`, read on a clock at UTC.
pub(crate) fn format_date_time(millis: i64) -> String {
    let seconds = millis.div_euclid(1000);
    let (days, time) = (seconds.div_euclid(86_400), seconds.rem_euclid(86_400));
    // civil date of a day number (Howard Hinnant's `civil_from_days`), in eras of 400 years
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    // months counted from March, so that February, with its leap day, comes last
    let march_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * march_month + 2) / 5 + 1;
    let month = if march_month < 10 {
        march_month + 3
    } else {
        march_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}",
        time / 3600,
        time % 3600 / 60,
        time % 60
    )
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use d2r_save::character::Character;
    use d2r_save::error::ReadError;
    use d2r_save::stash::StashTab;
    use tracing::Level;

    use super::{Reader, format_date_time};
    use crate::fake_clock::FakeClock;
    use crate::fake_store::{FakeStore, saves};
    use crate::log_capture::{Logged, captured};
    use crate::parse_cache::{CacheStats, ParseCache};
    use crate::save_store::{FileMetadata, SaveStore, SaveStoreError};

    const EIKAR: &[u8] = include_bytes!("../../../testdata/saves/Eikar.d2s");
    const MODERN: &[u8] = include_bytes!("../../../testdata/saves/ModernSharedStashSoftCoreV2.d2i");

    type Characters = ParseCache<Result<Character, ReadError>>;

    /// Store of `file`, holding `content`, dated 2026-01-01.
    fn store(file: &str, content: Result<Vec<u8>, &str>) -> FakeStore {
        FakeStore::new(&[], &[]).with_file(file, content, 1_767_225_600_000)
    }

    /// Reads `file` of `store` through `cache` (the clock advancing by 25 ms, in UTC), with
    /// its logs.
    fn read<T: super::Analysis>(
        store: &FakeStore,
        cache: &mut ParseCache<T>,
        file: &str,
        cold: bool,
    ) -> (Result<Arc<T>, SaveStoreError>, Vec<Logged>) {
        read_in_zone(store, cache, file, cold, |_| 0)
    }

    /// Like `read`, the clock being in the time zone `zone`.
    fn read_in_zone<T: super::Analysis>(
        store: &FakeStore,
        cache: &mut ParseCache<T>,
        file: &str,
        cold: bool,
        zone: fn(i64) -> i32,
    ) -> (Result<Arc<T>, SaveStoreError>, Vec<Logged>) {
        let path = saves(file);
        let metadata = store.metadata(&path).expect("metadata");
        let reader = Reader {
            store,
            clock: &FakeClock::new(1000, 25).in_zone(zone),
            cold,
        };
        captured(|| reader.read(cache, &path, metadata, "Character Eikar"))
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

    #[test]
    fn a_new_save_is_read_logged_and_kept_then_reused_without_log() {
        let store = store("Eikar.d2s", Ok(EIKAR.to_vec()));
        let mut cache = Characters::default();
        let (first, logged) = read(&store, &mut cache, "Eikar.d2s", false);
        let first = first.expect("read");
        assert_eq!(first.as_ref().as_ref().map(|c| c.level), Ok(95));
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

    #[test]
    fn a_modified_save_is_logged_with_its_date_even_in_a_cold_scan() {
        let store = store("Eikar.d2s", Ok(EIKAR.to_vec()));
        let mut cache = Characters::default();
        let old = FileMetadata {
            modified: 0,
            size: 0,
        };
        for cold in [false, true] {
            cache.put(&saves("Eikar.d2s"), old, Ok(Character::default()));
            let (read, logged) = read(&store, &mut cache, "Eikar.d2s", cold);
            assert_eq!(
                read.expect("read").as_ref().as_ref().map(|c| c.level),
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
                modified: 0,
                size: 0,
            };
            cache.put(&saves("Eikar.d2s"), old, Ok(Character::default()));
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

    #[test]
    fn an_unreadable_save_is_logged_as_a_warning_and_its_error_kept() {
        let store = store("Eikar.d2s", Ok(vec![0; 8]));
        let mut cache = Characters::default();
        for cold in [false, true] {
            let mut cache = Characters::default();
            let (read, logged) = read(&store, &mut cache, "Eikar.d2s", cold);
            assert_eq!(
                *read.expect("analysed"),
                Err(ReadError::InvalidSignature { found: 0 })
            );
            assert_eq!(
                logged,
                [(
                    Level::WARN,
                    "Character Eikar read again (new) in 25 ms: unreadable (InvalidSignature { found: 0 })"
                        .to_owned()
                )]
            );
        }
        let _ = read(&store, &mut cache, "Eikar.d2s", false);
        let (again, logged) = read(&store, &mut cache, "Eikar.d2s", false);
        assert!(again.expect("kept").is_err());
        assert_eq!(logged, []);
    }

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

    #[test]
    fn a_shared_stash_is_never_unreadable() {
        let store = store("Shared.d2i", Ok(MODERN.to_vec()));
        let mut cache = ParseCache::<Vec<StashTab>>::default();
        let (read, logged) = read(&store, &mut cache, "Shared.d2i", false);
        assert!(!read.expect("read").is_empty());
        assert_eq!(logged[0].0, Level::INFO);
    }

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
        .map(format_date_time);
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
