//! Walk of the save folder (port of `SaveLibrary.scan`): the root, then its archive folders,
//! each character and shared stash scanned, gathered in an immutable snapshot.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::language::Language;
use d2r_core::save_files::extension;

use crate::character_scan::scan_character;
use crate::clock::Clock;
use crate::models::{CharacterInfo, FolderInfo, ItemRecord, OccupiedCells, StashInfo};
use crate::save_files::{file_name, is_archive_folder};
use crate::save_store::{FileMetadata, SaveStore, SaveStoreError};
use crate::scan::Languages;
use crate::stash_scan::scan_stash;

/// What a scan of the save folder found; never changed once built.
#[derive(Debug, PartialEq)]
pub struct Snapshot {
    /// End of the scan (its start if the root is absent), in milliseconds since 1970.
    pub scanned_at: i64,
    /// Fingerprint of the save files: changes when one is added, modified, moved or deleted.
    pub fingerprint: i64,
    /// The save folder.
    pub root: PathBuf,
    /// Languages of the scan.
    pub languages: Languages,
    /// The save folder exists.
    pub root_exists: bool,
    /// The root, then the archive folders.
    pub folders: Vec<FolderInfo>,
    /// The characters, folder by folder.
    pub characters: Vec<CharacterInfo>,
    /// The shared stashes, folder by folder.
    pub stashes: Vec<StashInfo>,
    /// The listed items of all the owners, owner by owner.
    pub items: Vec<ItemRecord>,
    /// Cells taken by the hidden items (potions) of each character, by its identifier.
    pub hidden_cells: HashMap<String, Vec<OccupiedCells>>,
}

/// Scans the save folder `root` through `store`: the root, then its archive folders sorted by
/// lower case name; in each folder, its `.d2s` (characters) and `.d2i` (shared stashes) regular
/// files, sorted like Java paths.
pub fn scan_saves(
    store: &dyn SaveStore,
    describer: &ItemDescriber<'_>,
    clock: &dyn Clock,
    root: &Path,
    languages: Languages,
) -> Snapshot {
    let start = clock.now_millis();
    let mut walk = Walk {
        store,
        describer,
        languages,
        snapshot: Snapshot {
            scanned_at: start,
            fingerprint: 0,
            root: root.to_path_buf(),
            languages,
            root_exists: false,
            folders: Vec::new(),
            characters: Vec::new(),
            stashes: Vec::new(),
            items: Vec::new(),
            hidden_cells: HashMap::new(),
        },
    };
    if !store.is_directory(root) {
        return walk.snapshot;
    }
    walk.snapshot.root_exists = true;
    walk.snapshot.fingerprint =
        (i64::from(java_path_hash(root)) * 31 + languages.ui as i64) * 31 + languages.items as i64;
    for dir in folders(store, root) {
        let folder = if dir == root {
            String::new()
        } else {
            file_name(&dir)
        };
        walk.folder(&dir, folder);
    }
    let mut snapshot = walk.snapshot;
    snapshot.scanned_at = clock.now_millis();
    tracing::debug!(
        "Analyse de {} en {} ms : {} personnages, {} objets",
        root.display(),
        snapshot.scanned_at - start,
        snapshot.characters.len(),
        snapshot.items.len()
    );
    snapshot
}

/// A scan in progress: what it reads with, and the snapshot it fills.
struct Walk<'a> {
    store: &'a dyn SaveStore,
    describer: &'a ItemDescriber<'a>,
    languages: Languages,
    snapshot: Snapshot,
}

impl Walk<'_> {
    /// Scans the saves of the folder `dir`, named `folder` (empty for the root), and adds the
    /// folder; an unlistable folder is logged and left out.
    fn folder(&mut self, dir: &Path, folder: String) {
        let mut files = match self.store.list(dir) {
            Ok(files) => files,
            Err(error) => {
                warn_unlistable(dir, &error);
                return;
            }
        };
        files.sort();
        let mut character_count = 0;
        for file in &files {
            let kind = extension(&file_name(file)).to_lowercase();
            if kind != "d2s" && kind != "d2i" {
                continue;
            }
            // like the Java attributes: an entry without metadata or which is not a regular
            // file (a folder named like a save) is not a save
            let Ok(metadata) = self.store.metadata(file) else {
                continue;
            };
            if !self.store.is_regular_file(file) {
                continue;
            }
            self.snapshot.fingerprint = self
                .snapshot
                .fingerprint
                .wrapping_mul(31)
                .wrapping_add(i64::from(java_path_hash(file)) * 31)
                .wrapping_add(metadata.modified.wrapping_mul(17))
                .wrapping_add(metadata.size as i64);
            if kind == "d2s" {
                character_count += 1;
                self.character(file, metadata, &folder, &files);
            } else {
                self.stash(file, metadata, &folder);
            }
        }
        let label = if folder.is_empty() {
            active_characters(self.languages.ui).to_owned()
        } else {
            folder.clone()
        };
        self.snapshot.folders.push(FolderInfo {
            active: folder.is_empty(),
            name: folder,
            label,
            character_count,
        });
    }

    /// Scans the character saved in `file`, among the `files` of its `folder`.
    fn character(&mut self, file: &Path, metadata: FileMetadata, folder: &str, files: &[PathBuf]) {
        let detail = scan_character(
            self.store,
            self.describer,
            file,
            metadata,
            folder,
            files,
            self.languages,
        );
        let snapshot = &mut self.snapshot;
        snapshot.items.extend(detail.items);
        snapshot
            .hidden_cells
            .insert(detail.character.id.clone(), detail.hidden_cells);
        snapshot.characters.push(detail.character);
    }

    /// Scans the shared stash saved in `file`, of the folder `folder`.
    fn stash(&mut self, file: &Path, metadata: FileMetadata, folder: &str) {
        let scanned = scan_stash(
            self.store,
            self.describer,
            file,
            metadata,
            folder,
            self.languages,
        );
        self.snapshot.items.extend(scanned.items);
        self.snapshot.stashes.push(scanned.stash);
    }
}

/// Hash of a path, like `hashCode` of a Java path under Linux: its bytes, unsigned.
pub(crate) fn java_path_hash(path: &Path) -> i32 {
    path.to_string_lossy().bytes().fold(0_i32, |hash, byte| {
        hash.wrapping_mul(31).wrapping_add(i32::from(byte))
    })
}

/// The folders to walk: the root, then its archive folders sorted by lower case name, like
/// Java strings.
fn folders(store: &dyn SaveStore, root: &Path) -> Vec<PathBuf> {
    let entries = store.list(root).unwrap_or_else(|error| {
        warn_unlistable(root, &error);
        Vec::new()
    });
    let mut archives: Vec<PathBuf> = entries
        .into_iter()
        .filter(|dir| is_archive_folder(store, dir))
        .collect();
    // like `String.compareTo` in Java: by UTF-16 units
    archives.sort_by_cached_key(|dir| {
        file_name(dir)
            .to_lowercase()
            .encode_utf16()
            .collect::<Vec<u16>>()
    });
    let mut dirs = vec![root.to_path_buf()];
    dirs.extend(archives);
    dirs
}

/// Logs a folder that could not be listed.
fn warn_unlistable(folder: &Path, error: &SaveStoreError) {
    tracing::warn!(
        "Lecture impossible de {} : {}",
        folder.display(),
        error.reason()
    );
}

/// Label of the root folder.
fn active_characters(language: Language) -> &'static str {
    match language {
        Language::En => "Active characters",
        Language::Fr => "Personnages actifs",
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::path::Path;

    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::language::Language;
    use tracing::Level;

    use super::{Snapshot, java_path_hash, scan_saves};
    use crate::character_scan::scan_character;
    use crate::fake_clock::FakeClock;
    use crate::fake_store::{FakeStore, SAVES, saves};
    use crate::log_capture::captured;
    use crate::models::FolderInfo;
    use crate::save_store::SaveStore;
    use crate::scan::Languages;
    use crate::stash_scan::scan_stash;

    const ENGLISH: Languages = Languages {
        ui: Language::En,
        items: Language::En,
    };

    /// Scans `root` of `store`, the clock starting at 1000 and advancing by 25 ms.
    fn scan(store: &FakeStore, root: &Path, languages: Languages) -> Snapshot {
        scan_saves(
            store,
            &ItemDescriber::game(),
            &FakeClock::new(1000, 25),
            root,
            languages,
        )
    }

    #[test]
    fn an_absent_save_folder_is_an_empty_snapshot_dated_at_the_start_of_the_scan() {
        let store = FakeStore::new(&["Absent/Azula.d2s"], &[]);
        assert_eq!(
            scan(&store, &saves("Absent"), ENGLISH),
            Snapshot {
                scanned_at: 1000,
                fingerprint: 0,
                root: saves("Absent"),
                languages: ENGLISH,
                root_exists: false,
                folders: Vec::new(),
                characters: Vec::new(),
                stashes: Vec::new(),
                items: Vec::new(),
                hidden_cells: HashMap::new(),
            }
        );
    }

    /// Identifiers of the characters and of the stashes of a snapshot.
    fn owners(snapshot: &Snapshot) -> (Vec<&str>, Vec<&str>) {
        (
            snapshot.characters.iter().map(|c| c.id.as_str()).collect(),
            snapshot.stashes.iter().map(|s| s.id.as_str()).collect(),
        )
    }

    fn folder(name: &str, label: &str, character_count: usize) -> FolderInfo {
        FolderInfo {
            name: name.to_owned(),
            label: label.to_owned(),
            active: name.is_empty(),
            character_count,
        }
    }

    #[test]
    fn the_root_then_its_archive_folders_sorted_by_lower_case_name_are_walked() {
        let store = FakeStore::new(
            &[
                "Zed.d2s",
                "azula.d2s",
                "Coffre.D2I",
                "Notes.txt",
                "Mules/Toto.D2S",
                "Mules/Shared.d2i",
                "archive/Lydia.d2s",
                "archive/Lydia.key",
                ".git/Old.d2s",
            ],
            &["Mules", "archive", ".git", "Old.d2s"],
        )
        .with_broken("Gone.d2s");
        let snapshot = scan(&store, &saves(""), ENGLISH);
        assert_eq!(
            owners(&snapshot),
            (
                vec!["/Zed", "/azula", "archive/Lydia", "Mules/Toto"],
                vec!["/Coffre.D2I", "Mules/Shared.d2i"]
            )
        );
        assert_eq!(
            snapshot.folders,
            [
                folder("", "Active characters", 2),
                folder("archive", "archive", 1),
                folder("Mules", "Mules", 1)
            ]
        );
        assert!(snapshot.root_exists);
        assert_eq!(snapshot.characters[2].files, ["Lydia.d2s", "Lydia.key"]);
    }

    #[test]
    fn the_archive_folders_are_sorted_like_java_strings() {
        // `String.compareTo` compares UTF-16 units: a character beyond U+FFFF (a surrogate
        // pair, from U+D800) comes before U+FF5E, unlike in the order of `str`
        let store = FakeStore::new(&[], &["\u{FF5E}", "\u{1F600}", "\u{E000}"]);
        let names: Vec<String> = scan(&store, &saves(""), ENGLISH)
            .folders
            .into_iter()
            .map(|f| f.name)
            .collect();
        assert_eq!(names, ["", "\u{1F600}", "\u{E000}", "\u{FF5E}"]);
    }

    #[test]
    fn a_scan_of_an_existing_folder_is_dated_at_its_end() {
        let store = FakeStore::new(&["Azula.d2s"], &[]);
        assert_eq!(scan(&store, &saves(""), ENGLISH).scanned_at, 1025);
    }

    #[test]
    fn the_root_is_labelled_in_the_interface_language() {
        let store = FakeStore::new(&[], &["Mules"]);
        let french = Languages {
            ui: Language::Fr,
            items: Language::En,
        };
        assert_eq!(
            scan(&store, &saves(""), french).folders,
            [
                folder("", "Personnages actifs", 0),
                folder("Mules", "Mules", 0)
            ]
        );
    }

    const EIKAR: &[u8] = include_bytes!("../../../testdata/saves/Eikar.d2s");
    const MODERN: &[u8] = include_bytes!("../../../testdata/saves/ModernSharedStashSoftCoreV2.d2i");

    #[test]
    fn the_items_and_the_hidden_cells_are_those_of_the_scanned_owners_in_order() {
        let store = FakeStore::new(&[], &["Archive"])
            .with_file("Archive/Eikar.d2s", Ok(EIKAR.to_vec()), 1)
            .with_file("Shared.d2i", Ok(MODERN.to_vec()), 2);
        let describer = ItemDescriber::game();
        let files = store.list(&saves("Archive")).expect("listable");
        let file = saves("Archive/Eikar.d2s");
        let eikar = scan_character(
            &store,
            &describer,
            &file,
            store.metadata(&file).expect("metadata"),
            "Archive",
            &files,
            ENGLISH,
        );
        let file = saves("Shared.d2i");
        let stash = scan_stash(
            &store,
            &describer,
            &file,
            store.metadata(&file).expect("metadata"),
            "",
            ENGLISH,
        );
        // no reference save holds a potion: the cells of Eikar are empty, but kept by owner
        assert_ne!(eikar.items, []);
        assert_ne!(stash.items, []);

        let snapshot = scan(&store, &saves(""), ENGLISH);
        let mut items = stash.items;
        items.extend(eikar.items);
        assert_eq!(snapshot.items, items);
        assert_eq!(
            snapshot.hidden_cells,
            HashMap::from([("Archive/Eikar".to_owned(), eikar.hidden_cells)])
        );
        assert_eq!(
            (snapshot.characters, snapshot.stashes),
            (vec![eikar.character], vec![stash.stash])
        );
    }

    #[test]
    fn the_hash_of_a_path_is_that_of_a_java_unix_path() {
        // the bytes of the path, unsigned, with the overflows of an `int`
        assert_eq!(java_path_hash(Path::new("saves")), 109_211_286);
        assert_eq!(java_path_hash(Path::new("\u{E9}")), 0xC3 * 31 + 0xA9);
        assert_eq!(
            java_path_hash(Path::new("D2R Save Manager sauvegardes")),
            -1_687_531_914
        );
    }

    #[test]
    fn the_fingerprint_of_an_empty_folder_comes_from_its_path_and_its_languages() {
        let store = FakeStore::new(&[], &[]);
        let french_items = Languages {
            ui: Language::En,
            items: Language::Fr,
        };
        let french_ui = Languages {
            ui: Language::Fr,
            items: Language::En,
        };
        let root = Path::new(SAVES);
        assert_eq!(
            scan(&store, root, french_items).fingerprint,
            (109_211_286 * 31) * 31 + 1
        );
        assert_eq!(
            scan(&store, root, french_ui).fingerprint,
            (109_211_286 * 31 + 1) * 31
        );
    }

    #[test]
    fn each_save_file_adds_its_path_date_and_size_to_the_fingerprint_in_the_order_of_the_walk() {
        let store = FakeStore::new(&["Notes.txt", "Mules/Notes.d2"], &["Mules", "Old.d2s"])
            .with_file("Shared.d2i", Ok(vec![0; 5]), -7)
            .with_file("Azula.d2s", Ok(vec![0; 3]), 1_767_225_600_000)
            .with_file("Mules/Toto.d2s", Ok(Vec::new()), i64::MAX)
            .with_broken("Gone.d2s");
        let root = Path::new(SAVES);
        let mut expected = scan(&FakeStore::new(&[], &[]), root, ENGLISH).fingerprint;
        for (file, modified, size) in [
            ("Azula.d2s", 1_767_225_600_000_i64, 3),
            ("Shared.d2i", -7, 5),
            ("Mules/Toto.d2s", i64::MAX, 0),
        ] {
            expected = expected
                .wrapping_mul(31)
                .wrapping_add(i64::from(java_path_hash(&saves(file))) * 31)
                .wrapping_add(modified.wrapping_mul(17))
                .wrapping_add(size);
        }
        assert_eq!(scan(&store, root, ENGLISH).fingerprint, expected);
    }

    #[test]
    fn an_unlistable_save_folder_is_logged_twice_and_has_no_folder() {
        let store = FakeStore::new(&["Azula.d2s"], &["Mules"]).with_unlistable("");
        let root = Path::new(SAVES);
        let (snapshot, logged) = captured(|| scan(&store, root, ENGLISH));
        let warning = (
            Level::WARN,
            "Lecture impossible de saves : absent".to_owned(),
        );
        assert_eq!(logged[..2], [warning.clone(), warning]);
        assert_eq!(
            (snapshot.root_exists, snapshot.folders, snapshot.fingerprint),
            (true, Vec::new(), (109_211_286 * 31) * 31)
        );
    }

    #[test]
    fn an_unlistable_archive_folder_is_logged_and_skipped() {
        let store = FakeStore::new(&["Mules/Azula.d2s", "Old/Toto.d2s"], &["Mules", "Old"])
            .with_unlistable("Mules");
        let (snapshot, logged) = captured(|| scan(&store, Path::new(SAVES), ENGLISH));
        assert_eq!(
            logged[0],
            (
                Level::WARN,
                format!(
                    "Lecture impossible de {} : absent",
                    saves("Mules").display()
                )
            )
        );
        assert_eq!(
            snapshot.folders,
            [folder("", "Active characters", 0), folder("Old", "Old", 1)]
        );
    }

    #[test]
    fn the_end_of_the_analysis_is_logged_in_debug() {
        let store = FakeStore::new(&["Azula.d2s", "Toto.d2s"], &[]).with_file(
            "Shared.d2i",
            Ok(MODERN.to_vec()),
            0,
        );
        let (snapshot, logged) = captured(|| scan(&store, Path::new(SAVES), ENGLISH));
        assert_eq!(
            logged,
            [(
                Level::DEBUG,
                format!(
                    "Analyse de saves en 25 ms : 2 personnages, {} objets",
                    snapshot.items.len()
                )
            )]
        );
    }
}
