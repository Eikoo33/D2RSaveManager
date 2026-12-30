//! The use cases of the favourite lists, kept through the `FavouritesStore` port: list them,
//! create, rename and delete a list, add an item to a list and remove it, and write the lists a
//! scan refreshed; each works on the lists of one game mode, and the changes are made one at a
//! time. List names follow the
//! Windows rules of a file name (`backup` accepted, unlike an archive folder) and are unique
//! regardless of case; a file that cannot be read is logged and skipped, and its name stays taken.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::{io, mem};

use d2r_core::game_mode::GameMode;
use d2r_core::save_files::{WindowsNameError, validate_windows_name};
use d2r_core::search::spell_ligatures;
use thiserror::Error;

use crate::favourites::favourite_list::{FavouriteList, StoredFavourite, same_name};
use crate::favourites::favourites_store::{FavouritesStore, LoadedLists};
use crate::item_move::buffer::BufferError;

/// Why an action on the favourite lists failed. Its `Display` is an English text for the logs.
#[derive(Debug, PartialEq, Error)]
pub enum FavouritesError {
    /// The name of the list is not a valid name.
    #[error("invalid list name")]
    InvalidName(#[source] WindowsNameError),
    /// A list already has this name, regardless of case.
    #[error("a list named '{name}' already exists")]
    ListExists {
        /// Name of the list that exists.
        name: String,
    },
    /// No list of this name.
    #[error("no list named '{name}'")]
    ListNotFound {
        /// Name asked for.
        name: String,
    },
    /// The list does not hold this item.
    #[error("the item is not in the list")]
    EntryNotFound,
    /// The item to add is in none of the saves scanned.
    #[error("no such item in the saves")]
    ItemNotFound,
    /// The item to add is compact (without game identifier): a list could not find it again.
    #[error("a compact item cannot be a favourite")]
    CompactItem,
    /// The item to add is hidden by the settings (a miscellaneous item while they hide them).
    #[error("a hidden item cannot be a favourite")]
    HiddenItem,
    /// The lists cannot be listed, for the reason given.
    #[error("the favourite lists cannot be read: {0}")]
    Unreadable(String),
    /// The list cannot be written, for the reason given.
    #[error("the favourite list cannot be written: {0}")]
    Unwritable(String),
    /// The items of a list could not be put in the buffer.
    #[error("the items of the list cannot be put in the buffer")]
    Buffer(#[source] BufferError),
}

/// The use cases of the favourite lists of one game mode, kept through `store`.
pub struct FavouritesService<'a> {
    /// The lists of the data folder.
    pub store: &'a dyn FavouritesStore,
    /// The game mode whose lists are read and changed (the mode shown); the lists of the
    /// other modes are left untouched.
    pub mode: GameMode,
    /// The lock of the lists, shared by every service over `store`: a change reads then writes
    /// a list, and two changes never cross; a reading takes it too, as loading the lists may
    /// take back a list an interrupted rename left aside.
    pub writing: &'a Mutex<()>,
}

impl FavouritesService<'_> {
    /// Every list that can be read, sorted by name regardless of case, the ligatures as two
    /// letters; loaded under the lock of the changes, as loading may take back a list an
    /// interrupted rename left aside.
    pub fn lists(&self) -> Result<Vec<FavouriteList>, FavouritesError> {
        let _writing = self.writing();
        let mut lists = self.load()?.lists;
        lists.sort_by_cached_key(|list| spell_ligatures(&list.name.to_lowercase()));
        Ok(lists)
    }

    /// Creates the empty list `name` (trimmed).
    pub fn create(&self, name: &str) -> Result<(), FavouritesError> {
        let _writing = self.writing();
        let name = valid_name(name)?;
        let loaded = self.load()?;
        refuse_taken(&loaded, &name, None)?;
        written(self.store.save(self.mode, &FavouriteList::new(name)))
    }

    /// Renames the list `name` to `new_name` (trimmed); a change of case only is allowed.
    pub fn rename(&self, name: &str, new_name: &str) -> Result<(), FavouritesError> {
        let _writing = self.writing();
        let new_name = valid_name(new_name)?;
        let loaded = self.load()?;
        let mut list = found(loaded.lists.iter(), name)?;
        if list.name == new_name {
            return Ok(());
        }
        refuse_taken(&loaded, &new_name, Some(&list.name))?;
        let old_name = mem::replace(&mut list.name, new_name);
        written(self.store.rename(self.mode, &old_name, &list))
    }

    /// Deletes the list `name`.
    pub fn delete(&self, name: &str) -> Result<(), FavouritesError> {
        let _writing = self.writing();
        let list = self.list(name)?;
        written(self.store.delete(self.mode, &list.name))
    }

    /// Adds the entry made by `entry` to the list `name`, at `position` (its index in the list
    /// once added), or at the end without one or beyond the end; an item already in the list
    /// changes nothing. The list is looked up first: `entry` is only made when it exists.
    pub fn add(
        &self,
        name: &str,
        position: Option<usize>,
        entry: &dyn Fn() -> Result<StoredFavourite, FavouritesError>,
    ) -> Result<(), FavouritesError> {
        let _writing = self.writing();
        let mut list = self.list(name)?;
        let entry = entry()?;
        if list.entries.iter().any(|kept| kept.id == entry.id) {
            return Ok(());
        }
        let end = list.entries.len();
        let index = position.unwrap_or(end).min(end);
        list.entries.insert(index, entry);
        written(self.store.save(self.mode, &list))
    }

    /// Removes the item of game identifier `id`, regardless of ASCII case, from the list `name`.
    pub fn remove(&self, name: &str, id: &str) -> Result<(), FavouritesError> {
        let _writing = self.writing();
        let mut list = self.list(name)?;
        let index = list
            .entries
            .iter()
            .position(|kept| kept.id.eq_ignore_ascii_case(id))
            .ok_or(FavouritesError::EntryNotFound)?;
        list.entries.remove(index);
        written(self.store.save(self.mode, &list))
    }

    /// Writes the lists that `refreshed` gives from every list that can be read (those it
    /// changed); a list that cannot be written, or lists that cannot be listed, are logged.
    pub fn refresh(&self, refreshed: &dyn Fn(Vec<FavouriteList>) -> Vec<FavouriteList>) {
        let _writing = self.writing();
        let lists = match self.load() {
            Ok(loaded) => loaded.lists,
            Err(error) => {
                tracing::warn!("The favourite lists cannot be refreshed: {error}");
                return;
            }
        };
        for list in refreshed(lists) {
            if let Err(error) = self.store.save(self.mode, &list) {
                tracing::warn!(
                    "The favourite list {} cannot be refreshed: {error}",
                    list.name
                );
            }
        }
    }

    /// The lock of the changes of the lists; a thread that panicked while holding it left no
    /// list half written, as each list is written whole.
    fn writing(&self) -> MutexGuard<'_, ()> {
        self.writing.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The list `name`, regardless of case.
    fn list(&self, name: &str) -> Result<FavouriteList, FavouritesError> {
        found(self.load()?.lists.iter(), name)
    }

    /// The lists of the store, each file that cannot be read logged.
    fn load(&self) -> Result<LoadedLists, FavouritesError> {
        let loaded = self
            .store
            .load(self.mode)
            .map_err(FavouritesError::Unreadable)?;
        for file in &loaded.unreadable {
            tracing::warn!(
                "The favourite list {} cannot be read, it is skipped: {}",
                file.file,
                file.reason
            );
        }
        Ok(loaded)
    }
}

/// `name` trimmed, if it is a valid list name.
fn valid_name(name: &str) -> Result<String, FavouritesError> {
    validate_windows_name(name).map_err(FavouritesError::InvalidName)
}

/// The list `name` among `lists`, regardless of case.
fn found<'a>(
    mut lists: impl Iterator<Item = &'a FavouriteList>,
    name: &str,
) -> Result<FavouriteList, FavouritesError> {
    lists
        .find(|list| same_name(&list.name, name))
        .cloned()
        .ok_or_else(|| FavouritesError::ListNotFound {
            name: name.to_owned(),
        })
}

/// Refuses `name` if a list other than `renamed` (lists that cannot be read included) already
/// has it, regardless of case.
fn refuse_taken(
    loaded: &LoadedLists,
    name: &str,
    renamed: Option<&str>,
) -> Result<(), FavouritesError> {
    let taken = loaded
        .lists
        .iter()
        .map(|list| &list.name)
        .chain(loaded.unreadable.iter().map(|file| &file.name))
        .filter(|taken| renamed.is_none_or(|renamed| !same_name(taken, renamed)))
        .find(|taken| same_name(taken, name));
    match taken {
        Some(taken) => Err(FavouritesError::ListExists {
            name: taken.clone(),
        }),
        None => Ok(()),
    }
}

/// The outcome of a write of the store.
fn written(write: io::Result<()>) -> Result<(), FavouritesError> {
    write.map_err(|error| FavouritesError::Unwritable(error.to_string()))
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::sync::{Mutex, mpsc};
    use std::thread;
    use std::time::Duration;

    use d2r_core::game_mode::GameMode;
    use d2r_core::save_files::WindowsNameError;
    use d2r_game_data::game_kind::GameKind::{Expansion, Warlock};
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{FavouritesError, FavouritesService};
    use crate::favourites::favourite_list::{FavouriteList, StoredFavourite};
    use crate::favourites::favourites_store::{FavouritesStore, LoadedLists};
    use crate::testing::favourites_store::FakeFavouritesStore;
    use crate::testing::log_capture::captured;
    use crate::testing::save_store::WAIT;

    /// The lock of the writes of the services of the tests that do not share theirs.
    static WRITING: Mutex<()> = Mutex::new(());

    /// The service on `store`.
    fn service(store: &FakeFavouritesStore) -> FavouritesService<'_> {
        FavouritesService {
            store,
            mode: GameMode::default(),
            writing: &WRITING,
        }
    }

    /// The entry of game identifier `id`, named `name`.
    fn entry(id: &str, name: &str) -> StoredFavourite {
        StoredFavourite {
            id: id.to_owned(),
            name: name.to_owned(),
            base_name: "Grand Charm".to_owned(),
            quality: "magic".to_owned(),
            code: "cm3".to_owned(),
            category: "char".to_owned(),
            graphic: Some(2),
            unique_id: None,
            set_item_id: None,
            inv_width: 1,
            inv_height: 3,
            last_seen: None,
        }
    }

    /// The refusal of a compact item, as the entry of an addition.
    fn compact() -> Result<StoredFavourite, FavouritesError> {
        Err(FavouritesError::CompactItem)
    }

    /// The list `name` holding `entries`.
    fn list(name: &str, entries: Vec<StoredFavourite>) -> FavouriteList {
        FavouriteList {
            name: name.to_owned(),
            entries,
        }
    }

    /// A store holding the lists named `names`, empty, in this order.
    fn store_with(names: &[&str]) -> FakeFavouritesStore {
        FakeFavouritesStore::default()
            .with_lists(names.iter().map(|name| list(name, Vec::new())).collect())
    }

    /// The names of the lists held by `store`, in their order.
    fn names(store: &FakeFavouritesStore) -> Vec<String> {
        store.lists().into_iter().map(|list| list.name).collect()
    }

    #[tag(unit)]
    #[test]
    fn the_lists_are_sorted_by_name_regardless_of_case() {
        let store = store_with(&["runes", "Build", "Tal Rasha", "amulets"]);
        let names: Vec<String> = service(&store)
            .lists()
            .expect("lists")
            .into_iter()
            .map(|list| list.name)
            .collect();
        assert_eq!(names, ["amulets", "Build", "runes", "Tal Rasha"]);
    }

    #[tag(unit)]
    #[test]
    fn a_list_with_a_ligature_is_sorted_as_its_two_letters() {
        let store = store_with(&["Zod", "Ofir", "Œil", "Odin"]);
        let lists = service(&store).lists().expect("lists");
        let names: Vec<&str> = lists.iter().map(|list| list.name.as_str()).collect();
        assert_eq!(names, ["Odin", "Œil", "Ofir", "Zod"]);
    }

    /// A store whose `load` tells whether the lock of the changes is held: a load is not a
    /// read only (the adapter takes back a list a rename left aside).
    struct LockWatchingStore<'a> {
        store: FakeFavouritesStore,
        writing: &'a Mutex<()>,
        loads_under_lock: Mutex<Vec<bool>>,
    }

    impl FavouritesStore for LockWatchingStore<'_> {
        fn load(&self, mode: GameMode) -> Result<LoadedLists, String> {
            let held = self.writing.try_lock().is_err();
            self.loads_under_lock.lock().expect("loads").push(held);
            self.store.load(mode)
        }

        fn save(&self, mode: GameMode, list: &FavouriteList) -> io::Result<()> {
            self.store.save(mode, list)
        }

        fn rename(&self, mode: GameMode, old_name: &str, list: &FavouriteList) -> io::Result<()> {
            self.store.rename(mode, old_name, list)
        }

        fn delete(&self, mode: GameMode, name: &str) -> io::Result<()> {
            self.store.delete(mode, name)
        }
    }

    #[tag(unit)]
    #[test]
    fn every_load_of_the_lists_is_made_under_the_lock_of_the_changes() {
        let writing = Mutex::new(());
        let store = LockWatchingStore {
            store: store_with(&["Runes"]),
            writing: &writing,
            loads_under_lock: Mutex::new(Vec::new()),
        };
        let service = FavouritesService {
            store: &store,
            mode: GameMode::default(),
            writing: &writing,
        };
        assert_eq!(service.create("Build"), Ok(()));
        assert_eq!(service.rename("Build", "Gear"), Ok(()));
        assert_eq!(service.delete("Runes"), Ok(()));
        assert_eq!(service.lists(), Ok(vec![list("Gear", Vec::new())]));
        // create, rename, delete, then the reading
        assert_eq!(
            store.loads_under_lock.into_inner().expect("loads"),
            [true, true, true, true]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unreadable_list_is_logged_and_skipped() {
        let store =
            store_with(&["Runes"]).with_unreadable("Broken.json", "Broken", "expected value");
        let (lists, logs) = captured(|| service(&store).lists());
        assert_eq!(lists, Ok(vec![list("Runes", Vec::new())]));
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "The favourite list Broken.json cannot be read, it is skipped: expected value"
                    .to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn lists_that_cannot_be_listed_are_an_error() {
        let store = FakeFavouritesStore::default().unlistable("access denied");
        assert_eq!(
            service(&store).lists(),
            Err(FavouritesError::Unreadable("access denied".to_owned()))
        );
        assert_eq!(
            service(&store).create("Runes"),
            Err(FavouritesError::Unreadable("access denied".to_owned()))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_created_list_is_empty_and_its_name_trimmed() {
        let store = store_with(&["Build"]);
        assert_eq!(service(&store).create("  Runes \u{a0}"), Ok(()));
        assert_eq!(
            store.lists(),
            [list("Build", Vec::new()), list("Runes", Vec::new())]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_list_name_follows_the_windows_rules() {
        let store = FakeFavouritesStore::default();
        assert_eq!(
            service(&store).create("  "),
            Err(FavouritesError::InvalidName(WindowsNameError::Empty))
        );
        assert_eq!(
            service(&store).create("a/b"),
            Err(FavouritesError::InvalidName(WindowsNameError::Invalid {
                name: "a/b".to_owned()
            }))
        );
        assert_eq!(
            service(&store).create("CON"),
            Err(FavouritesError::InvalidName(WindowsNameError::Reserved {
                name: "CON".to_owned()
            }))
        );
        assert_eq!(store.writes(), 0);
    }

    #[tag(unit)]
    #[test]
    fn a_list_may_be_named_backup_whatever_its_case() {
        for name in ["backup", "Backup", "BACKUP"] {
            let store = FakeFavouritesStore::default();
            assert_eq!(service(&store).create(name), Ok(()), "{name}");
            assert_eq!(names(&store), [name]);
            let store = store_with(&["Runes"]);
            assert_eq!(service(&store).rename("Runes", name), Ok(()), "{name}");
            assert_eq!(names(&store), [name]);
        }
    }

    #[tag(unit)]
    #[test]
    fn a_name_already_taken_regardless_of_case_is_refused() {
        let store = store_with(&["Runes"]);
        assert_eq!(
            service(&store).create("RUNES"),
            Err(FavouritesError::ListExists {
                name: "Runes".to_owned()
            })
        );
        assert_eq!(store.writes(), 0);
    }

    #[tag(unit)]
    #[test]
    fn the_name_of_an_unreadable_list_stays_taken() {
        let store = FakeFavouritesStore::default().with_unreadable("Runes.json", "Runes", "bad");
        assert_eq!(
            captured(|| service(&store).create("runes")).0,
            Err(FavouritesError::ListExists {
                name: "Runes".to_owned()
            })
        );
        assert_eq!(store.writes(), 0);
    }

    #[tag(unit)]
    #[test]
    fn a_renamed_list_keeps_its_entries() {
        let store = FakeFavouritesStore::default().with_lists(vec![
            list("Runes", vec![entry("0000000a", "Ber Rune")]),
            list("Build", Vec::new()),
        ]);
        assert_eq!(service(&store).rename("Runes", " High runes "), Ok(()));
        assert_eq!(
            store.lists(),
            [
                list("High runes", vec![entry("0000000a", "Ber Rune")]),
                list("Build", Vec::new()),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_list_can_be_renamed_by_its_case_only() {
        let store = store_with(&["runes"]);
        assert_eq!(service(&store).rename("runes", "Runes"), Ok(()));
        assert_eq!(names(&store), ["Runes"]);
    }

    #[tag(unit)]
    #[test]
    fn a_rename_to_the_same_name_writes_nothing() {
        let store = store_with(&["Runes"]);
        assert_eq!(service(&store).rename("Runes", "Runes "), Ok(()));
        assert_eq!(store.writes(), 0);
    }

    #[tag(unit)]
    #[test]
    fn a_rename_to_the_name_of_another_list_is_refused() {
        let store = store_with(&["Runes", "Build"]).with_unreadable("Old.json", "Old", "bad");
        for (taken, existing) in [("build", "Build"), ("OLD", "Old")] {
            assert_eq!(
                captured(|| service(&store).rename("Runes", taken)).0,
                Err(FavouritesError::ListExists {
                    name: existing.to_owned()
                })
            );
        }
        assert_eq!(store.writes(), 0);
    }

    #[tag(unit)]
    #[test]
    fn a_rename_to_an_invalid_name_is_refused() {
        let store = store_with(&["Runes"]);
        assert_eq!(
            service(&store).rename("Runes", ""),
            Err(FavouritesError::InvalidName(WindowsNameError::Empty))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_list_is_found_regardless_of_case() {
        let store = store_with(&["Runes", "Build"]);
        assert_eq!(service(&store).delete("RUNES"), Ok(()));
        assert_eq!(names(&store), ["Build"]);
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_list_is_not_found() {
        let store = store_with(&["Runes"]);
        let not_found = || {
            Err(FavouritesError::ListNotFound {
                name: "Build".to_owned(),
            })
        };
        assert_eq!(service(&store).rename("Build", "Gear"), not_found());
        assert_eq!(service(&store).delete("Build"), not_found());
        assert_eq!(service(&store).add("Build", None, &compact), not_found());
        assert_eq!(service(&store).remove("Build", "0000000a"), not_found());
        assert_eq!(store.writes(), 0);
    }

    #[tag(unit)]
    #[test]
    fn an_item_is_added_at_the_end_of_its_list() {
        let store = FakeFavouritesStore::default().with_lists(vec![
            list("Build", Vec::new()),
            list("Runes", vec![entry("0000000a", "Ber Rune")]),
        ]);
        assert_eq!(
            service(&store).add("runes", None, &|| Ok(entry("0000000b", "Jah Rune"))),
            Ok(())
        );
        assert_eq!(
            store.lists(),
            [
                list("Build", Vec::new()),
                list(
                    "Runes",
                    vec![entry("0000000a", "Ber Rune"), entry("0000000b", "Jah Rune")]
                ),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_is_added_at_the_position_asked_for_the_others_keeping_their_order() {
        let ber = || entry("0000000a", "Ber Rune");
        let jah = || entry("0000000b", "Jah Rune");
        let ist = || entry("0000000c", "Ist Rune");
        let cases = [
            (0, [ist(), ber(), jah()]),
            (1, [ber(), ist(), jah()]),
            (2, [ber(), jah(), ist()]),
        ];
        for (position, expected) in cases {
            let store =
                FakeFavouritesStore::default().with_lists(vec![list("Runes", vec![ber(), jah()])]);
            assert_eq!(
                service(&store).add("runes", Some(position), &|| Ok(ist())),
                Ok(())
            );
            assert_eq!(
                store.lists(),
                [list("Runes", expected.to_vec())],
                "position {position}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_item_added_beyond_the_end_of_its_list_is_added_at_the_end() {
        for position in [2, usize::MAX] {
            let store = FakeFavouritesStore::default()
                .with_lists(vec![list("Runes", vec![entry("0000000a", "Ber Rune")])]);
            assert_eq!(
                service(&store).add("Runes", Some(position), &|| Ok(entry(
                    "0000000b", "Jah Rune"
                ))),
                Ok(())
            );
            assert_eq!(
                store.lists(),
                [list(
                    "Runes",
                    vec![entry("0000000a", "Ber Rune"), entry("0000000b", "Jah Rune")]
                )],
                "position {position}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_entry_refused_once_the_list_is_found_is_an_error_and_writes_nothing() {
        let store = store_with(&["Runes"]);
        assert_eq!(
            service(&store).add("runes", None, &compact),
            Err(FavouritesError::CompactItem)
        );
        assert_eq!(store.writes(), 0);
    }

    #[tag(unit)]
    #[test]
    fn an_item_already_in_the_list_changes_nothing() {
        let store = FakeFavouritesStore::default()
            .with_lists(vec![list("Runes", vec![entry("0000000a", "Ber Rune")])]);
        assert_eq!(
            service(&store).add("Runes", None, &|| Ok(entry("0000000a", "Ber Rune renamed"))),
            Ok(())
        );
        assert_eq!(
            store.lists(),
            [list("Runes", vec![entry("0000000a", "Ber Rune")])]
        );
        assert_eq!(store.writes(), 0);
    }

    #[tag(unit)]
    #[test]
    fn an_item_already_in_the_list_keeps_its_place_whatever_the_position_asked_for() {
        let entries = vec![entry("0000000a", "Ber Rune"), entry("0000000b", "Jah Rune")];
        let store = FakeFavouritesStore::default().with_lists(vec![list("Runes", entries.clone())]);
        assert_eq!(
            service(&store).add("Runes", Some(0), &|| Ok(entry("0000000b", "Jah Rune"))),
            Ok(())
        );
        assert_eq!(store.lists(), [list("Runes", entries)]);
        assert_eq!(store.writes(), 0);
    }

    #[tag(unit)]
    #[test]
    fn an_item_may_be_in_several_lists_and_is_removed_from_one_of_them_only() {
        let store = FakeFavouritesStore::default().with_lists(vec![
            list("Magic find", vec![entry("0000000a", "Ber Rune")]),
            list("Trade", Vec::new()),
        ]);
        assert_eq!(
            service(&store).add("Trade", None, &|| Ok(entry("0000000a", "Ber Rune"))),
            Ok(())
        );
        assert_eq!(
            store.lists(),
            [
                list("Magic find", vec![entry("0000000a", "Ber Rune")]),
                list("Trade", vec![entry("0000000a", "Ber Rune")]),
            ]
        );

        assert_eq!(service(&store).remove("Magic find", "0000000a"), Ok(()));
        assert_eq!(
            store.lists(),
            [
                list("Magic find", Vec::new()),
                list("Trade", vec![entry("0000000a", "Ber Rune")]),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_is_removed_from_its_list() {
        let store = FakeFavouritesStore::default().with_lists(vec![list(
            "Runes",
            vec![
                entry("0000000a", "Ber Rune"),
                entry("0000000b", "Jah Rune"),
                entry("0000000c", "Sur Rune"),
            ],
        )]);
        assert_eq!(service(&store).remove("Runes", "0000000b"), Ok(()));
        assert_eq!(
            store.lists(),
            [list(
                "Runes",
                vec![entry("0000000a", "Ber Rune"), entry("0000000c", "Sur Rune")]
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_is_removed_by_its_identifier_regardless_of_ascii_case() {
        let store = FakeFavouritesStore::default().with_lists(vec![list(
            "Runes",
            vec![entry("f4a3bc82", "Ber Rune"), entry("0000000b", "Jah Rune")],
        )]);
        assert_eq!(service(&store).remove("Runes", "F4A3BC82"), Ok(()));
        assert_eq!(
            store.lists(),
            [list("Runes", vec![entry("0000000b", "Jah Rune")])]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_not_in_the_list_is_not_found() {
        let store = FakeFavouritesStore::default()
            .with_lists(vec![list("Runes", vec![entry("0000000a", "Ber Rune")])]);
        assert_eq!(
            service(&store).remove("Runes", "0000000b"),
            Err(FavouritesError::EntryNotFound)
        );
        assert_eq!(store.writes(), 0);
    }

    #[tag(unit)]
    #[test]
    fn a_refresh_writes_the_lists_it_changes_only() {
        let store = FakeFavouritesStore::default().with_lists(vec![
            list("Runes", vec![entry("0000000a", "Ber Rune")]),
            list("Build", vec![entry("0000000b", "Jah Rune")]),
        ]);
        let given = Mutex::new(Vec::new());

        let (_, logs) = captured(|| {
            service(&store).refresh(&|lists| {
                given.lock().expect("given").clone_from(&lists);
                vec![list("Runes", vec![entry("0000000a", "Ber Rune (renamed)")])]
            });
        });

        // the refresh is given every list of the store
        assert_eq!(given.into_inner().expect("given").len(), 2);
        assert_eq!(
            store.lists(),
            [
                list("Runes", vec![entry("0000000a", "Ber Rune (renamed)")]),
                list("Build", vec![entry("0000000b", "Jah Rune")]),
            ]
        );
        assert_eq!(store.writes(), 1);
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn a_refresh_that_cannot_read_or_write_the_lists_is_logged() {
        let store = FakeFavouritesStore::default()
            .with_lists(vec![list("Runes", Vec::new()), list("Build", Vec::new())])
            .unwritable();
        let (_, logs) = captured(|| service(&store).refresh(&|lists| lists));
        assert_eq!(
            logs,
            [
                (
                    Level::WARN,
                    "The favourite list Runes cannot be refreshed: disk full".to_owned()
                ),
                (
                    Level::WARN,
                    "The favourite list Build cannot be refreshed: disk full".to_owned()
                ),
            ]
        );

        let store = FakeFavouritesStore::default().unlistable("access denied");
        let (_, logs) = captured(|| service(&store).refresh(&|lists| lists));
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "The favourite lists cannot be refreshed: the favourite lists cannot be read: \
                 access denied"
                    .to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_change_of_a_list_waits_for_the_refresh_in_progress() {
        let store = FakeFavouritesStore::default()
            .with_lists(vec![list("Runes", vec![entry("0000000a", "Ber Rune")])]);
        let writing = Mutex::new(());
        let service = || FavouritesService {
            store: &store,
            mode: GameMode::default(),
            writing: &writing,
        };
        let (inside, refreshing) = mpsc::channel();
        let (release, released) = mpsc::channel::<()>();
        thread::scope(|scope| {
            scope.spawn(move || {
                service().refresh(&|lists| {
                    inside.send(()).expect("inside");
                    let _ = released.recv_timeout(WAIT);
                    let mut lists = lists;
                    lists[0].entries[0].name = "Ber Rune (renamed)".to_owned();
                    lists
                });
            });
            refreshing.recv_timeout(WAIT).expect("refreshing");
            let adding =
                scope.spawn(|| service().add("Runes", None, &|| Ok(entry("0000000b", "Jah Rune"))));
            // the addition cannot read the list while the refresh may still write it
            thread::sleep(Duration::from_millis(200));
            assert!(!adding.is_finished());
            release.send(()).expect("release");
            assert_eq!(adding.join().expect("added"), Ok(()));
        });
        assert_eq!(
            store.lists(),
            [list(
                "Runes",
                vec![
                    entry("0000000a", "Ber Rune (renamed)"),
                    entry("0000000b", "Jah Rune")
                ]
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_failed_write_is_an_error() {
        let store = FakeFavouritesStore::default()
            .with_lists(vec![list("Runes", vec![entry("0000000a", "Ber Rune")])])
            .unwritable();
        let unwritable = || Err(FavouritesError::Unwritable("disk full".to_owned()));
        assert_eq!(service(&store).create("Build"), unwritable());
        assert_eq!(service(&store).rename("Runes", "Build"), unwritable());
        assert_eq!(
            service(&store).add("Runes", None, &|| Ok(entry("0000000b", "Jah Rune"))),
            unwritable()
        );
        assert_eq!(service(&store).remove("Runes", "0000000a"), unwritable());
        assert_eq!(service(&store).delete("Runes"), unwritable());
    }

    #[tag(unit)]
    #[test]
    fn each_mode_reads_and_changes_its_own_lists_only() {
        let expansion = GameMode::new(Expansion, true);
        let warlock_hc = GameMode::new(Warlock, true);
        let warlock = GameMode::new(Warlock, false);
        let store = FakeFavouritesStore::default()
            .with_lists_of(
                warlock,
                vec![list("Runes", vec![entry("0000000a", "Ber Rune")])],
            )
            .with_lists_of(warlock_hc, vec![list("Gear", Vec::new())]);
        let of = |mode| FavouritesService {
            store: &store,
            mode,
            writing: &WRITING,
        };
        let shown = of(expansion);
        assert_eq!(shown.lists(), Ok(Vec::new()));
        // the same name as a list of another mode
        assert_eq!(shown.create("Runes"), Ok(()));
        assert_eq!(
            shown.add("Runes", None, &|| Ok(entry("0000000b", "Jah Rune"))),
            Ok(())
        );
        assert_eq!(shown.create("Build"), Ok(()));
        assert_eq!(shown.rename("Build", "Gear"), Ok(()));
        assert_eq!(shown.remove("Runes", "0000000b"), Ok(()));
        assert_eq!(
            shown.add("Gear", None, &|| Ok(entry("0000000c", "Ist Rune"))),
            Ok(())
        );
        assert_eq!(shown.delete("Runes"), Ok(()));
        shown.refresh(&|mut lists| {
            lists[0].entries[0].name = "Ist Rune (refreshed)".to_owned();
            lists
        });
        assert_eq!(
            store.lists_of(expansion),
            [list(
                "Gear",
                vec![entry("0000000c", "Ist Rune (refreshed)")]
            )]
        );
        assert_eq!(
            store.lists_of(warlock),
            [list("Runes", vec![entry("0000000a", "Ber Rune")])]
        );
        assert_eq!(store.lists_of(warlock_hc), [list("Gear", Vec::new())]);
        assert_eq!(of(warlock_hc).lists(), Ok(vec![list("Gear", Vec::new())]));
    }
}
