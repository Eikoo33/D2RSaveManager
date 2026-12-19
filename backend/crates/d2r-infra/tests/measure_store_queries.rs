//! Count, on demand, of the queries a scan of real saves makes to the `SaveStore` port: the
//! folder named by `D2R_SAVES_DIR` is scanned cold (empty cache), then warm, then checked for
//! a change by the quick fingerprint, through the file system adapter wrapped in a decorator
//! that counts the calls of each method. The two lookups the other callers are built on (the
//! archive folders, the files of a character) are counted too. Read only: nothing is written,
//! neither in the folder nor elsewhere.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use d2r_app::save_store::{FileMetadata, ListedEntry, SaveStore, SaveStoreError};
use d2r_app::scan::library::{SaveLibrary, ScanSettings, ScanTrigger};
use d2r_app::scan::save_files::{character_files, is_archive_folder};
use d2r_app::scan::{Languages, MiscItems};
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::game_mode::GameMode;
use d2r_core::language::Language;
use d2r_infra::fs_save_store::FsSaveStore;
use d2r_infra::system_clock::SystemClock;

/// Calls of each method of the port since the last [`Counts::take`].
#[derive(Default)]
struct Counts {
    list: AtomicUsize,
    list_with_kinds: AtomicUsize,
    is_regular_file: AtomicUsize,
    is_directory: AtomicUsize,
    metadata: AtomicUsize,
    read: AtomicUsize,
}

impl Counts {
    /// The calls of each method, in the order of the printed columns, then back to zero.
    fn take(&self) -> [usize; 6] {
        [
            &self.list,
            &self.list_with_kinds,
            &self.is_regular_file,
            &self.is_directory,
            &self.metadata,
            &self.read,
        ]
        .map(|count| count.swap(0, Ordering::Relaxed))
    }

    /// Prints one row of the table: the calls of each method since the last row, then their
    /// total.
    fn print_row(&self, operation: &str) {
        let calls = self.take();
        let total: usize = calls.iter().sum();
        let columns: Vec<String> = calls.iter().map(ToString::to_string).collect();
        println!("| {operation} | {} | {total} |", columns.join(" | "));
    }
}

/// Store that counts the calls of each method before passing them on to `inner`.
struct Counting<'a, S> {
    inner: S,
    counts: &'a Counts,
}

impl<S: SaveStore> SaveStore for Counting<'_, S> {
    fn list(&self, folder: &Path) -> Result<Vec<PathBuf>, SaveStoreError> {
        self.counts.list.fetch_add(1, Ordering::Relaxed);
        self.inner.list(folder)
    }

    fn list_with_kinds(&self, folder: &Path) -> Result<Vec<ListedEntry>, SaveStoreError> {
        self.counts.list_with_kinds.fetch_add(1, Ordering::Relaxed);
        self.inner.list_with_kinds(folder)
    }

    fn is_regular_file(&self, path: &Path) -> bool {
        self.counts.is_regular_file.fetch_add(1, Ordering::Relaxed);
        self.inner.is_regular_file(path)
    }

    fn is_directory(&self, path: &Path) -> bool {
        self.counts.is_directory.fetch_add(1, Ordering::Relaxed);
        self.inner.is_directory(path)
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, SaveStoreError> {
        self.counts.metadata.fetch_add(1, Ordering::Relaxed);
        self.inner.metadata(path)
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>, SaveStoreError> {
        self.counts.read.fetch_add(1, Ordering::Relaxed);
        self.inner.read(path)
    }
}

#[test]
#[ignore = "reads the saves of the folder D2R_SAVES_DIR; run on demand with --ignored"]
fn count_the_queries_of_a_scan() {
    let saves_dir = PathBuf::from(std::env::var_os("D2R_SAVES_DIR").expect("D2R_SAVES_DIR"));
    let settings = ScanSettings {
        saves_dir: saves_dir.clone(),
        languages: Languages {
            ui: Language::En,
            items: Language::En,
        },
        misc_items: MiscItems::Hidden,
        game_mode: GameMode::default(),
    };
    let counts = Counts::default();
    let store = || Counting {
        inner: FsSaveStore,
        counts: &counts,
    };
    println!(
        "| Operation | list | list_with_kinds | is_regular_file | is_directory | metadata | read | total |"
    );
    println!("|---|---|---|---|---|---|---|---|");

    let library = SaveLibrary::new(store(), SystemClock::local(), ItemDescriber::game());
    let cold = library.current(&settings);
    counts.print_row("cold scan");
    library.refresh(&settings, ScanTrigger::Manual);
    counts.print_row("warm scan");
    assert!(
        library
            .refresh_if_changed(&settings, ScanTrigger::Change)
            .is_none(),
        "the saves changed during the count"
    );
    counts.print_row("quick fingerprint, no change");

    let store = store();
    let archives = store
        .list(&saves_dir)
        .expect("saves folder listed")
        .into_iter()
        .filter(|dir| is_archive_folder(&store, dir))
        .count();
    counts.print_row(&format!("archive folders ({archives} found)"));
    if let Some(character) = cold.characters.iter().find(|c| !c.archived) {
        let files = character_files(&store, &saves_dir, &character.name)
            .expect("saves folder listed")
            .len();
        counts.print_row(&format!("files of an active character ({files} found)"));
    }
    println!(
        "({} characters, {} shared stashes, {} items)",
        cold.characters.len(),
        cold.stashes.len(),
        cold.items.len()
    );
}
