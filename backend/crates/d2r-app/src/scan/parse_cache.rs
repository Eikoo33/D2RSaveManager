//! Cache of the analysed save files, in memory only: an entry is reused
//! as long as the date and the size of its file have not changed, so a scan only reads again
//! the saves modified since the previous one.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use d2r_save::character::Character;
use d2r_save::error::ReadError;
use d2r_save::stash::StashTab;

use crate::save_store::FileMetadata;

/// Analyses of the characters (`.d2s`) and of the shared stashes (`.d2i`).
#[derive(Default)]
pub struct SaveCache {
    /// Characters, or why their file is not a readable save.
    pub characters: ParseCache<ReadFile<Result<Character, ReadError>>>,
    /// Tabs of the shared stashes.
    pub stashes: ParseCache<ReadFile<Vec<StashTab>>>,
    /// Saves ignored by the previous scan (shared stashes of archive folders, Classic
    /// characters).
    ignored: HashSet<PathBuf>,
    /// Saves ignored by the scan in progress.
    ignoring: HashSet<PathBuf>,
}

/// A save file as read: its bytes and their analysis.
#[derive(Debug, PartialEq)]
pub struct ReadFile<T> {
    /// Content of the file.
    pub bytes: Vec<u8>,
    /// Analysis of the content.
    pub analysis: T,
}

impl SaveCache {
    /// Start of a scan of the whole save folder; whether it is cold (the cache being empty).
    pub fn begin_scan(&mut self) -> bool {
        let cold = self.characters.is_empty() && self.stashes.is_empty();
        self.characters.begin_scan();
        self.stashes.begin_scan();
        self.ignoring.clear();
        cold
    }

    /// End of the scan: the files not seen since its start are forgotten.
    pub fn end_scan(&mut self) {
        self.characters.end_scan();
        self.stashes.end_scan();
        self.ignored = std::mem::take(&mut self.ignoring);
    }

    /// Notes that the scan in progress ignores the save `file`; whether the previous
    /// scan did not ignore it already (then it is told once, until it disappears).
    pub fn newly_ignored(&mut self, file: &Path) -> bool {
        self.ignoring.insert(file.to_path_buf());
        !self.ignored.contains(file)
    }

    /// Statistics of both kinds since they were last taken, then reset.
    pub fn take_stats(&mut self) -> CacheStats {
        let (characters, stashes) = (self.characters.take_stats(), self.stashes.take_stats());
        CacheStats {
            reread: characters.reread + stashes.reread,
            from_cache: characters.from_cache + stashes.from_cache,
        }
    }
}

/// Analyses of the files of one kind, by path as given by the walk of the scan.
pub struct ParseCache<T> {
    entries: HashMap<PathBuf, Entry<T>>,
    seen: HashSet<PathBuf>,
    stats: CacheStats,
}

/// Analysis of a file, with the date and the size of the file it was made from.
struct Entry<T> {
    metadata: FileMetadata,
    value: Arc<T>,
}

/// Files read again and files taken from the cache, since the statistics were last taken.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CacheStats {
    /// Files read and analysed.
    pub reread: usize,
    /// Files whose analysis was taken from the cache.
    pub from_cache: usize,
}

impl<T> Default for ParseCache<T> {
    fn default() -> Self {
        ParseCache {
            entries: HashMap::new(),
            seen: HashSet::new(),
            stats: CacheStats::default(),
        }
    }
}

impl<T> ParseCache<T> {
    /// The analysis of `path` if its date and size are still `metadata`; a file unknown under
    /// this path but known elsewhere with the same name, date and size (a moved file) is taken
    /// from there, and kept under its new path.
    pub fn get(&mut self, path: &Path, metadata: FileMetadata) -> Option<Arc<T>> {
        self.seen.insert(path.to_path_buf());
        let value = match self.entries.get(path) {
            Some(entry) => (entry.metadata == metadata).then(|| Arc::clone(&entry.value)),
            None => self.moved(path, metadata),
        };
        if value.is_some() {
            self.stats.from_cache += 1;
        }
        value
    }

    /// The analysis of a file of the same name, date and size as `path` but elsewhere, kept
    /// under `path` too.
    fn moved(&mut self, path: &Path, metadata: FileMetadata) -> Option<Arc<T>> {
        let value = self
            .entries
            .iter()
            .find(|(other, entry)| {
                entry.metadata == metadata && other.file_name() == path.file_name()
            })
            .map(|(_, entry)| Arc::clone(&entry.value))?;
        self.entries.insert(
            path.to_path_buf(),
            Entry {
                metadata,
                value: Arc::clone(&value),
            },
        );
        Some(value)
    }

    /// Whether `path` has an analysis, whatever its date and size.
    pub fn known(&self, path: &Path) -> bool {
        self.entries.contains_key(path)
    }

    /// Keeps `value`, the analysis of `path` whose date and size are `metadata`.
    pub fn put(&mut self, path: &Path, metadata: FileMetadata, value: T) -> Arc<T> {
        self.stats.reread += 1;
        self.seen.insert(path.to_path_buf());
        let value = Arc::new(value);
        self.entries.insert(
            path.to_path_buf(),
            Entry {
                metadata,
                value: Arc::clone(&value),
            },
        );
        value
    }

    /// Start of a scan of the whole save folder.
    pub fn begin_scan(&mut self) {
        self.seen.clear();
    }

    /// End of the scan: the files not seen since its start (deleted or moved) are forgotten.
    pub fn end_scan(&mut self) {
        let seen = &self.seen;
        self.entries.retain(|path, _| seen.contains(path));
    }

    /// Whether no file has an analysis.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Statistics since they were last taken, then reset.
    pub fn take_stats(&mut self) -> CacheStats {
        std::mem::take(&mut self.stats)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use d2r_save::character::Character;
    use d2r_test_tag::tag;

    use super::{CacheStats, ParseCache, ReadFile, SaveCache};
    use crate::save_store::FileMetadata;
    use crate::time::timestamp::Timestamp;

    const SAVED: FileMetadata = FileMetadata {
        modified: Timestamp::from_millis(1_767_225_600_000),
        size: 8,
    };

    #[tag(unit)]
    #[test]
    fn an_analysis_is_reused_while_the_date_and_the_size_of_its_file_are_the_same() {
        let mut cache = ParseCache::default();
        let path = Path::new("saves/Azula.d2s");
        assert_eq!(cache.get(path, SAVED), None);
        assert!(!cache.known(path));
        let kept = cache.put(path, SAVED, "Azula");
        let reused = cache.get(path, SAVED).expect("reused");
        assert!(Arc::ptr_eq(&kept, &reused));
        assert!(cache.known(path));
    }

    #[tag(unit)]
    #[test]
    fn a_file_with_another_date_or_size_is_known_but_not_reused() {
        let mut cache = ParseCache::default();
        let path = Path::new("saves/Azula.d2s");
        cache.put(path, SAVED, "Azula");
        let later = FileMetadata {
            modified: Timestamp::from_millis(SAVED.modified.as_millis() + 1),
            ..SAVED
        };
        let bigger = FileMetadata {
            size: SAVED.size + 1,
            ..SAVED
        };
        assert_eq!(
            (cache.get(path, later), cache.get(path, bigger)),
            (None, None)
        );
        assert!(cache.known(path));
    }

    #[tag(unit)]
    #[test]
    fn a_moved_file_is_found_by_its_name_date_and_size_and_kept_under_its_new_path() {
        let mut cache = ParseCache::default();
        let kept = cache.put(Path::new("saves/Azula.d2s"), SAVED, "Azula");
        let moved = Path::new("saves/Mules/Azula.d2s");
        let found = cache.get(moved, SAVED).expect("moved");
        assert!(Arc::ptr_eq(&kept, &found));
        assert!(cache.known(moved));
    }

    #[tag(unit)]
    #[test]
    fn a_file_of_another_name_date_or_size_is_not_a_moved_file() {
        let mut cache = ParseCache::default();
        cache.put(Path::new("saves/Azula.d2s"), SAVED, "Azula");
        let later = FileMetadata {
            modified: Timestamp::from_millis(SAVED.modified.as_millis() + 1),
            ..SAVED
        };
        let bigger = FileMetadata {
            size: SAVED.size + 1,
            ..SAVED
        };
        let moved = Path::new("saves/Mules/Azula.d2s");
        assert_eq!(cache.get(Path::new("saves/Mules/Toto.d2s"), SAVED), None);
        assert_eq!(cache.get(moved, later), None);
        assert_eq!(cache.get(moved, bigger), None);
        assert!(!cache.known(moved));
    }

    #[tag(unit)]
    #[test]
    fn the_statistics_count_the_files_read_and_reused_until_they_are_taken() {
        let mut cache = ParseCache::default();
        let azula = Path::new("saves/Azula.d2s");
        cache.get(azula, SAVED);
        cache.put(azula, SAVED, "Azula");
        cache.put(Path::new("saves/Toto.d2s"), SAVED, "Toto");
        cache.get(azula, SAVED);
        cache.get(Path::new("saves/Mules/Toto.d2s"), SAVED);
        cache.get(Path::new("saves/Lea.d2s"), SAVED);
        assert_eq!(
            cache.take_stats(),
            CacheStats {
                reread: 2,
                from_cache: 2
            }
        );
        assert_eq!(cache.take_stats(), CacheStats::default());
    }

    #[tag(unit)]
    #[test]
    fn the_files_not_seen_during_a_scan_are_forgotten_at_its_end() {
        let mut cache = ParseCache::default();
        let (azula, toto, lea) = (
            Path::new("saves/Azula.d2s"),
            Path::new("saves/Toto.d2s"),
            Path::new("saves/Lea.d2s"),
        );
        let moved = Path::new("saves/Mules/Lea.d2s");
        cache.put(azula, SAVED, "Azula");
        cache.put(toto, SAVED, "Toto");
        cache.put(lea, SAVED, "Lea");
        cache.begin_scan();
        let later = FileMetadata {
            modified: Timestamp::from_millis(SAVED.modified.as_millis() + 1),
            ..SAVED
        };
        // seen whether reused or not
        cache.get(azula, later);
        cache.get(moved, SAVED);
        cache.put(Path::new("saves/Kiri.d2s"), SAVED, "Kiri");
        cache.end_scan();
        let known = [azula, toto, lea, moved, Path::new("saves/Kiri.d2s")].map(|p| cache.known(p));
        assert_eq!(known, [true, false, false, true, true]);
    }

    #[tag(unit)]
    #[test]
    fn a_new_scan_forgets_what_the_previous_one_saw() {
        let mut cache = ParseCache::default();
        let azula = Path::new("saves/Azula.d2s");
        assert!(cache.is_empty());
        cache.begin_scan();
        cache.put(azula, SAVED, "Azula");
        cache.end_scan();
        assert!(!cache.is_empty());
        cache.begin_scan();
        cache.end_scan();
        assert!(!cache.known(azula));
        assert!(cache.is_empty());
    }

    /// A file read as `analysis`, without content.
    fn read<T>(analysis: T) -> ReadFile<T> {
        ReadFile {
            bytes: Vec::new(),
            analysis,
        }
    }

    #[tag(unit)]
    #[test]
    fn a_scan_is_cold_when_no_file_of_either_kind_has_an_analysis() {
        let mut cache = SaveCache::default();
        let azula = Path::new("saves/Azula.d2s");
        let shared = Path::new("saves/Shared.d2i");
        assert!(cache.begin_scan());
        cache
            .characters
            .put(azula, SAVED, read(Ok(Character::default())));
        cache.end_scan();
        assert!(!cache.begin_scan());
        cache.stashes.put(shared, SAVED, read(Vec::new()));
        cache.end_scan();
        // the character, unseen, is forgotten: only the stash is left
        assert!(!cache.characters.known(azula));
        assert!(!cache.begin_scan());
        cache.end_scan();
        assert!(cache.begin_scan());
    }

    #[tag(unit)]
    #[test]
    fn the_statistics_of_both_kinds_are_added() {
        let mut cache = SaveCache::default();
        let azula = Path::new("saves/Azula.d2s");
        let (shared, old) = (Path::new("saves/Shared.d2i"), Path::new("saves/Old.d2i"));
        cache
            .characters
            .put(azula, SAVED, read(Ok(Character::default())));
        cache.stashes.put(shared, SAVED, read(Vec::new()));
        cache.stashes.put(old, SAVED, read(Vec::new()));
        cache.characters.get(azula, SAVED);
        cache.characters.get(azula, SAVED);
        cache.stashes.get(shared, SAVED);
        assert_eq!(
            cache.take_stats(),
            CacheStats {
                reread: 3,
                from_cache: 3
            }
        );
        assert_eq!(cache.take_stats(), CacheStats::default());
    }
}
