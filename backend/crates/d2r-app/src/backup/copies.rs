//! The dated backups: the folders `YYYYMMDD-<suffix of the mode>` of the folder of the copies,
//! those of one game mode at a time, listed and checked through the `SaveStore` port.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::game_mode::GameMode;
use d2r_core::save_files::{extension, may_be_archive_folder};

use crate::backup::restore_error::RestoreError;
use crate::models::restore::BackupCopy;
use crate::save_store::{EntryKind, ListedEntry, SaveStore};
use crate::scan::library::ScanSettings;
use crate::scan::parse_cache::SaveCache;
use crate::scan::save_files::file_name;
use crate::scan::snapshot::{Snapshot, quick_fingerprint, scan_saves_of_mode};
use crate::time::clock::Clock;

/// The snapshot of the last backup read, kept while its files do not change. A backup is
/// scanned with its own cache of the analyses: the library of the saves, its snapshot, its
/// cache and the history of its scans are never touched.
pub struct BackupSnapshots<S, C> {
    store: S,
    clock: C,
    describer: ItemDescriber<'static>,
    slot: Mutex<Slot>,
}

/// The last snapshot of a backup, and the cache of the analyses of its saves.
#[derive(Default)]
struct Slot {
    snapshot: Option<Arc<Snapshot>>,
    cache: SaveCache,
}

impl<S: SaveStore, C: Clock> BackupSnapshots<S, C> {
    /// No snapshot yet: the first read scans.
    pub fn new(store: S, clock: C, describer: ItemDescriber<'static>) -> Self {
        BackupSnapshots {
            store,
            clock,
            describer,
            slot: Mutex::default(),
        }
    }

    /// The snapshot of the backup folder of `settings` (its `saves_dir`), scanned in their
    /// languages, with their miscellaneous items and in exactly their mode, without falling
    /// back on another one ([`scan_saves_of_mode`]): the last one if it was taken
    /// of the same folder with the same settings, and its files did not change since;
    /// otherwise a new scan, which replaces it.
    pub fn snapshot(&self, settings: &ScanSettings) -> Arc<Snapshot> {
        let mut slot = self.slot.lock().unwrap_or_else(PoisonError::into_inner);
        let fingerprint = quick_fingerprint(&self.store, settings);
        if let Some(snapshot) = &slot.snapshot
            && snapshot.root == settings.saves_dir
            && snapshot.languages == settings.languages
            && snapshot.misc_items == settings.misc_items
            && snapshot.chosen_mode == settings.game_mode
            && snapshot.fingerprint == fingerprint
        {
            return Arc::clone(snapshot);
        }
        let snapshot = Arc::new(scan_saves_of_mode(
            &self.store,
            &self.describer,
            &self.clock,
            settings,
            &mut slot.cache,
        ));
        slot.snapshot = Some(Arc::clone(&snapshot));
        snapshot
    }
}

/// The dated folders of the mode `mode` of `copies_dir`, newest first, each with its number of
/// characters; none if `copies_dir` does not exist. A folder is a dated folder of the mode when
/// its name is a date written `YYYYMMDD` followed by `-` and the suffix of the mode
/// ([`GameMode::backup_suffix`]); its characters are its `.d2s` files and those of its archive folders, counted
/// without being read (a dated or archive folder that cannot be listed counts none). Only a
/// folder of the copies that cannot be listed is an error.
pub fn list_copies(
    store: &dyn SaveStore,
    copies_dir: &Path,
    mode: GameMode,
) -> Result<Vec<BackupCopy>, RestoreError> {
    if !store.is_directory(copies_dir) {
        return Ok(Vec::new());
    }
    let mut copies = Vec::new();
    for entry in store.list_with_kinds(copies_dir)? {
        let day = file_name(&entry.path);
        if entry.kind == EntryKind::Folder
            && let Some(date) = backup_date(&day, mode)
        {
            copies.push(BackupCopy {
                character_count: character_count(store, &entry.path),
                day,
                date,
            });
        }
    }
    copies.sort_by(|a, b| b.day.cmp(&a.day));
    Ok(copies)
}

/// Number of `.d2s` regular files in `dir` and in its archive folders, with one listing per
/// folder and no query per entry; a folder that cannot be listed counts none.
fn character_count(store: &dyn SaveStore, dir: &Path) -> usize {
    entries(store, dir)
        .iter()
        .map(|entry| {
            if is_archive_folder(entry) {
                entries(store, &entry.path)
                    .iter()
                    .filter(|file| is_character_save(file))
                    .count()
            } else {
                usize::from(is_character_save(entry))
            }
        })
        .sum()
}

/// Entries of `dir` with their kind, none if it cannot be listed.
fn entries(store: &dyn SaveStore, dir: &Path) -> Vec<ListedEntry> {
    store.list_with_kinds(dir).unwrap_or_default()
}

/// Whether `entry` is a folder whose name may be an archive folder's.
fn is_archive_folder(entry: &ListedEntry) -> bool {
    entry.kind == EntryKind::Folder && may_be_archive_folder(&file_name(&entry.path))
}

/// Whether `entry` is a `.d2s` regular file.
fn is_character_save(entry: &ListedEntry) -> bool {
    entry.kind == EntryKind::File && extension(&file_name(&entry.path)).eq_ignore_ascii_case("d2s")
}

/// The dated folder `day` of the mode `mode` of `copies_dir`. Refused (`BackupNotFound`) unless
/// `day` is a date written `YYYYMMDD` in ASCII digits followed by `-` and the suffix of the mode,
/// which rules out any other path and the backups of the other modes, and its folder exists.
pub fn day_dir(
    store: &dyn SaveStore,
    copies_dir: &Path,
    day: &str,
    mode: GameMode,
) -> Result<PathBuf, RestoreError> {
    let dir = copies_dir.join(day);
    if backup_date(day, mode).is_some() && store.is_directory(&dir) {
        Ok(dir)
    } else {
        Err(RestoreError::BackupNotFound {
            day: day.to_owned(),
        })
    }
}

/// The date `YYYY-MM-DD` of a dated folder of the mode `mode`, named `YYYYMMDD-<suffix>`; none
/// if `folder` is not one or its date is not a valid date of the Gregorian calendar.
fn backup_date(folder: &str, mode: GameMode) -> Option<String> {
    let day = folder
        .strip_suffix(mode.backup_suffix())?
        .strip_suffix('-')?;
    if day.len() != 8 || !day.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let (year, month, day_of_month) = (&day[..4], &day[4..6], &day[6..]);
    let (y, m, d) = (number(year), number(month), number(day_of_month));
    (d >= 1 && d <= days_in_month(y, m)).then(|| format!("{year}-{month}-{day_of_month}"))
}

/// Value of ASCII digits.
fn number(digits: &str) -> u32 {
    digits
        .bytes()
        .fold(0, |value, digit| value * 10 + u32::from(digit - b'0'))
}

/// Number of days of the month `month` (1 to 12) of `year`, 0 for another month.
fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// Whether `year` has a 29th of February in the Gregorian calendar.
fn is_leap_year(year: u32) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::game_mode::{GameKind, GameMode};
    use d2r_core::language::Language;
    use tracing::Level;

    use super::{BackupSnapshots, day_dir, list_copies};
    use crate::backup::restore_error::RestoreError;
    use crate::models::restore::BackupCopy;
    use crate::save_store::SaveStoreError;
    use crate::scan::library::{SaveLibrary, ScanSettings, ScanTrigger};
    use crate::scan::parse_cache::CacheStats;
    use crate::scan::{Languages, MiscItems};
    use crate::testing::clock::FakeClock;
    use crate::testing::disk::FakeDisk;
    use crate::testing::log_capture::captured;

    const LYDIA: &[u8] = include_bytes!("../../../../testdata/saves/Lydia.d2s");
    const EIKAR: &[u8] = include_bytes!("../../../../testdata/saves/Eikar.d2s");
    const ILDA: &[u8] = include_bytes!("../../../../testdata/saves/Ilda.d2s");
    const EXPANSION: &[u8] = include_bytes!("../../../../testdata/saves/Testexpension.d2s");

    const ENGLISH: Languages = Languages {
        ui: Language::En,
        items: Language::En,
    };

    const DAY: &str = "copies/20261216";

    /// The saves, holding Lydia, and a backup of the day holding Lydia and the archived Eikar.
    fn disk() -> FakeDisk {
        FakeDisk::default()
            .with_folder("saves")
            .with_file("saves/Lydia.d2s", LYDIA)
            .with_folder("copies")
            .with_folder(DAY)
            .with_file("copies/20261216/Lydia.d2s", LYDIA)
            .with_folder("copies/20261216/Mules")
            .with_file("copies/20261216/Mules/Eikar.d2s", EIKAR)
    }

    /// The settings of a scan of the folder `dir` in `languages`, its miscellaneous items
    /// `misc_items`, the default mode chosen.
    fn at(dir: &str, languages: Languages, misc_items: MiscItems) -> ScanSettings {
        ScanSettings {
            saves_dir: PathBuf::from(dir),
            languages,
            misc_items,
            game_mode: GameMode::default(),
        }
    }

    fn snapshots(disk: &FakeDisk) -> BackupSnapshots<FakeDisk, FakeClock> {
        BackupSnapshots::new(
            disk.clone(),
            FakeClock::new(1000, 25),
            ItemDescriber::game(),
        )
    }

    /// Names and folders of the characters of a snapshot.
    fn characters(snapshot: &super::Snapshot) -> Vec<(String, String)> {
        snapshot
            .characters
            .iter()
            .map(|character| (character.name.clone(), character.folder.clone()))
            .collect()
    }

    #[test]
    fn a_backup_is_scanned_as_a_folder_of_saves_with_its_archive_folders() {
        let snapshot = snapshots(&disk()).snapshot(&at(DAY, ENGLISH, MiscItems::Hidden));
        assert_eq!(
            (
                snapshot.root.as_path(),
                snapshot.languages,
                snapshot.misc_items
            ),
            (Path::new(DAY), ENGLISH, MiscItems::Hidden)
        );
        assert_eq!(
            characters(&snapshot),
            [
                ("Lydia".to_owned(), String::new()),
                ("Eikar".to_owned(), "Mules".to_owned())
            ]
        );
    }

    #[test]
    fn a_backup_is_read_in_the_mode_asked_only_without_falling_back_on_another_mode() {
        let disk = FakeDisk::default()
            .with_folder("copies")
            .with_folder("copies/20261216-EXPANSION")
            .with_file("copies/20261216-EXPANSION/Old.d2s", EXPANSION)
            .with_file("copies/20261216-EXPANSION/Broken.d2s", "not a save");
        let snapshot =
            snapshots(&disk).snapshot(&at("copies/20261216-EXPANSION", ENGLISH, MiscItems::Hidden));
        assert_eq!(snapshot.game_mode, GameMode::default());
        // the save that cannot be read only, listed in every mode
        assert_eq!(
            characters(&snapshot),
            [("Broken".to_owned(), String::new())]
        );
    }

    #[test]
    fn the_characters_of_a_backup_have_no_homonym_folder() {
        let disk = disk().with_file("copies/20261216/Mules/lydia.d2s", LYDIA);
        let snapshot = snapshots(&disk).snapshot(&at(DAY, ENGLISH, MiscItems::Hidden));
        assert_eq!(snapshot.characters.len(), 3);
        assert!(
            snapshot
                .characters
                .iter()
                .all(|character| character.homonym_folders.is_empty())
        );
    }

    #[test]
    fn reading_a_backup_leaves_the_library_of_the_saves_untouched() {
        let disk = disk();
        let library = SaveLibrary::new(
            disk.clone(),
            FakeClock::new(1000, 25),
            ItemDescriber::game(),
        );
        let settings = at("saves", ENGLISH, MiscItems::Hidden);
        let live = library.current(&settings);
        let (_, logged) =
            captured(|| snapshots(&disk).snapshot(&at(DAY, ENGLISH, MiscItems::Hidden)));
        // the debug logs of the scan only, never the info log of a scan of the library
        assert!(
            logged.iter().all(|(level, _)| *level == Level::DEBUG),
            "{logged:?}"
        );
        assert!(Arc::ptr_eq(
            &live,
            &library.fresh(&settings).expect("still published")
        ));
        assert_eq!(library.last_trigger(), Some(ScanTrigger::Startup));
        // its cache still holds the save of the library, and only it
        let again = library.refresh(&settings, ScanTrigger::Manual);
        assert_eq!(
            again.stats,
            CacheStats {
                reread: 0,
                from_cache: 1
            }
        );
    }

    #[test]
    fn the_snapshot_of_a_backup_is_kept_while_its_files_and_its_settings_do_not_change() {
        let snapshots = snapshots(&disk());
        let first = snapshots.snapshot(&at(DAY, ENGLISH, MiscItems::Hidden));
        assert!(Arc::ptr_eq(
            &first,
            &snapshots.snapshot(&at(DAY, ENGLISH, MiscItems::Hidden))
        ));
        assert_each_scanned_again(&snapshots, first, &[DAY, "copies/20261216/Mules"]);
    }

    #[test]
    fn an_absent_backup_is_scanned_again_with_other_settings_despite_its_empty_fingerprint() {
        let snapshots = snapshots(&disk());
        let first = snapshots.snapshot(&at("copies/20261217", ENGLISH, MiscItems::Hidden));
        assert_eq!((first.root_exists, first.fingerprint), (false, 0));
        assert_each_scanned_again(&snapshots, first, &["copies/20261217", "copies/20261218"]);
    }

    /// Reads, after `first` (`dir`, `ENGLISH`, hidden miscellaneous items), each other setting
    /// of `dir` then `other`, and checks that each read scans again with its own settings.
    fn assert_each_scanned_again(
        snapshots: &BackupSnapshots<FakeDisk, FakeClock>,
        first: Arc<super::Snapshot>,
        [dir, other]: &[&str; 2],
    ) {
        let french_ui = Languages {
            ui: Language::Fr,
            items: Language::En,
        };
        let french = Languages {
            ui: Language::Fr,
            items: Language::Fr,
        };
        let hardcore = GameMode::new(GameKind::Warlock, true);
        let others = [
            (*dir, french_ui, MiscItems::Hidden, GameMode::default()),
            (*dir, french, MiscItems::Hidden, GameMode::default()),
            (*dir, french, MiscItems::Listed, GameMode::default()),
            (*dir, french, MiscItems::Listed, hardcore),
            (*other, french, MiscItems::Listed, hardcore),
        ];
        let mut previous = first;
        for (dir, languages, misc_items, game_mode) in others {
            let next = snapshots.snapshot(&ScanSettings {
                game_mode,
                ..at(dir, languages, misc_items)
            });
            assert_eq!(
                (
                    next.root.as_path(),
                    next.languages,
                    next.misc_items,
                    next.chosen_mode
                ),
                (Path::new(dir), languages, misc_items, game_mode)
            );
            assert!(next.scanned_at > previous.scanned_at);
            previous = next;
        }
    }

    #[test]
    fn a_backup_whose_files_changed_is_scanned_again() {
        let disk = disk();
        let snapshots = snapshots(&disk);
        let first = snapshots.snapshot(&at(DAY, ENGLISH, MiscItems::Hidden));
        let _ = disk.clone().with_file("copies/20261216/Ilda.d2s", ILDA);
        let next = snapshots.snapshot(&at(DAY, ENGLISH, MiscItems::Hidden));
        assert!(next.scanned_at > first.scanned_at);
        assert_eq!(next.characters.len(), 3);
    }

    fn copy(day: &str, date: &str, character_count: usize) -> BackupCopy {
        BackupCopy {
            day: day.to_owned(),
            date: date.to_owned(),
            character_count,
        }
    }

    /// Reign of the Warlock, softcore: the default mode.
    const WARLOCK: GameMode = GameMode::new(GameKind::Warlock, false);

    #[test]
    fn the_dated_folders_of_the_mode_are_listed_newest_first_with_their_characters() {
        let disk = FakeDisk::default()
            .with_folder("copies")
            .with_folder("copies/20261215-ROTW")
            .with_file("copies/20261215-ROTW/Lydia.d2s", "")
            .with_file("copies/20261215-ROTW/Lydia.key", "")
            .with_file("copies/20261215-ROTW/Eikar.D2S", "")
            .with_file("copies/20261215-ROTW/Shared.d2i", "")
            .with_folder("copies/20261215-ROTW/Folder.d2s")
            .with_folder("copies/20261215-ROTW/Mules")
            .with_file("copies/20261215-ROTW/Mules/Toto.d2s", "")
            .with_file("copies/20261215-ROTW/Mules/notes.txt", "")
            .with_folder("copies/20261215-ROTW/.git")
            .with_file("copies/20261215-ROTW/.git/Hidden.d2s", "")
            .with_folder("copies/20261216-ROTW")
            .with_folder("copies/20251231-ROTW")
            .with_file("copies/20251231-ROTW/Ilda.d2s", "")
            // another mode, a folder without suffix, a wrong case, not a date
            .with_folder("copies/20261217-ROTW-HC")
            .with_folder("copies/20261217-EXPANSION")
            .with_folder("copies/20261217")
            .with_folder("copies/20261217-rotw")
            .with_folder("copies/20261332-ROTW")
            .with_folder("copies/notes-ROTW")
            .with_folder("copies/2026121-ROTW")
            .with_folder("copies/20261217ROTW")
            .with_file("copies/20261214-ROTW", "");
        assert_eq!(
            list_copies(&disk, "copies".as_ref(), WARLOCK),
            Ok(vec![
                copy("20261216-ROTW", "2026-12-16", 0),
                copy("20261215-ROTW", "2026-12-15", 3),
                copy("20251231-ROTW", "2025-12-31", 1),
            ])
        );
        let hardcore = GameMode::new(GameKind::Warlock, true);
        assert_eq!(
            list_copies(&disk, "copies".as_ref(), hardcore),
            Ok(vec![copy("20261217-ROTW-HC", "2026-12-17", 0)])
        );
    }

    #[test]
    fn the_copies_are_counted_with_one_listing_per_folder_and_no_query_per_entry() {
        let disk = FakeDisk::default()
            .with_folder("copies")
            .with_folder("copies/20261215-ROTW")
            .with_file("copies/20261215-ROTW/Lydia.d2s", "")
            .with_file("copies/20261215-ROTW/Lydia.key", "")
            .with_folder("copies/20261215-ROTW/Mules")
            .with_file("copies/20261215-ROTW/Mules/Toto.d2s", "")
            .with_folder("copies/20261216-ROTW")
            .with_file("copies/20261216-ROTW/Eikar.d2s", "")
            .with_folder("copies/notes");
        assert_eq!(
            list_copies(&disk, "copies".as_ref(), WARLOCK),
            Ok(vec![
                copy("20261216-ROTW", "2026-12-16", 1),
                copy("20261215-ROTW", "2026-12-15", 2),
            ])
        );
        let listing = |folder: &str| ("list_with_kinds", PathBuf::from(folder));
        assert_eq!(
            disk.calls(),
            [
                ("is_directory", PathBuf::from("copies")),
                listing("copies"),
                listing("copies/20261215-ROTW"),
                listing("copies/20261215-ROTW/Mules"),
                listing("copies/20261216-ROTW"),
            ]
        );
    }

    #[test]
    fn there_is_no_copy_without_the_folder_of_the_copies() {
        assert_eq!(
            list_copies(&FakeDisk::default(), "copies".as_ref(), WARLOCK),
            Ok(Vec::new())
        );
    }

    #[test]
    fn only_an_unlistable_folder_of_the_copies_is_an_error() {
        let disk = FakeDisk::default()
            .with_folder("copies")
            .with_unlistable("copies");
        assert_eq!(
            list_copies(&disk, "copies".as_ref(), WARLOCK),
            Err(RestoreError::Store(SaveStoreError::Unlistable {
                folder: PathBuf::from("copies"),
                reason: "unlistable".to_owned(),
            }))
        );
    }

    #[test]
    fn an_unlistable_day_or_archive_folder_counts_no_character_and_the_rest_still_counts() {
        let disk = FakeDisk::default()
            .with_folder("copies")
            .with_folder("copies/20261216-ROTW")
            .with_file("copies/20261216-ROTW/Lydia.d2s", "")
            .with_folder("copies/20261216-ROTW/Mules")
            .with_file("copies/20261216-ROTW/Mules/Toto.d2s", "")
            .with_unlistable("copies/20261216-ROTW/Mules")
            .with_folder("copies/20261216-ROTW/Archive")
            .with_file("copies/20261216-ROTW/Archive/Eikar.d2s", "")
            .with_folder("copies/20261215-ROTW")
            .with_file("copies/20261215-ROTW/Ilda.d2s", "")
            .with_unlistable("copies/20261215-ROTW");
        assert_eq!(
            list_copies(&disk, "copies".as_ref(), WARLOCK),
            Ok(vec![
                copy("20261216-ROTW", "2026-12-16", 2),
                copy("20261215-ROTW", "2026-12-15", 0),
            ])
        );
    }

    fn not_found(day: &str) -> Result<PathBuf, RestoreError> {
        Err(RestoreError::BackupNotFound {
            day: day.to_owned(),
        })
    }

    #[test]
    fn the_folder_of_an_existing_day_of_the_mode_is_found() {
        let disk = FakeDisk::default()
            .with_folder("copies")
            .with_folder("copies/20261216-ROTW")
            .with_folder("copies/20261216-EXPANSION-HC");
        assert_eq!(
            day_dir(&disk, "copies".as_ref(), "20261216-ROTW", WARLOCK),
            Ok(PathBuf::from("copies/20261216-ROTW"))
        );
        let expansion = GameMode::new(GameKind::Expansion, true);
        assert_eq!(
            day_dir(&disk, "copies".as_ref(), "20261216-EXPANSION-HC", expansion),
            Ok(PathBuf::from("copies/20261216-EXPANSION-HC"))
        );
    }

    #[test]
    fn a_day_whose_folder_is_absent_a_file_or_of_another_mode_is_not_found() {
        let disk = FakeDisk::default()
            .with_folder("copies")
            .with_file("copies/20261215-ROTW", "")
            .with_folder("copies/20261214")
            .with_folder("copies/20261214-ROTW-HC")
            .with_folder("copies/20261214-EXPANSION");
        for day in [
            "20261216-ROTW",
            "20261215-ROTW",
            "20261214",
            "20261214-ROTW-HC",
            "20261214-EXPANSION",
        ] {
            assert_eq!(
                day_dir(&disk, "copies".as_ref(), day, WARLOCK),
                not_found(day),
                "{day}"
            );
        }
    }

    #[test]
    fn only_a_valid_date_of_eight_ascii_digits_and_the_suffix_of_the_mode_is_a_day() {
        let days = [
            "20240229", "20000229", "20260131", "20260331", "20260430", "20260531", "20260630",
            "20260731", "20260831", "20260930", "20261031", "20261130", "20261231", "20260228",
            "20260101", "00010101",
        ]
        .map(|day| format!("{day}-ROTW"));
        let not_days = [
            "",
            "-ROTW",
            "2026121-ROTW",
            "202612160-ROTW",
            "2026-1216-ROTW",
            "+2026121-ROTW",
            "２０２６１２１６-ROTW",
            "20261316-ROTW",
            "20260016-ROTW",
            "20261200-ROTW",
            "20261232-ROTW",
            "20260132-ROTW",
            "20260229-ROTW",
            "19000229-ROTW",
            "20250229-ROTW",
            "20260332-ROTW",
            "20260431-ROTW",
            "20260532-ROTW",
            "20260631-ROTW",
            "20260732-ROTW",
            "20260832-ROTW",
            "20260931-ROTW",
            "20261032-ROTW",
            "20261131-ROTW",
            "..",
            "../20261216-ROTW",
            "2026121a-ROTW",
            "20261216ROTW",
            "20261216-ROTW-",
            "20261216--ROTW",
        ];
        let disk = days
            .iter()
            .map(String::as_str)
            .chain(not_days)
            .fold(FakeDisk::default().with_folder("copies"), |disk, day| {
                disk.with_folder(&format!("copies/{day}"))
            });
        for day in &days {
            assert_eq!(
                day_dir(&disk, "copies".as_ref(), day, WARLOCK),
                Ok(PathBuf::from(format!("copies/{day}"))),
                "{day}"
            );
        }
        for day in not_days {
            assert_eq!(
                day_dir(&disk, "copies".as_ref(), day, WARLOCK),
                not_found(day),
                "{day}"
            );
        }
    }
}
