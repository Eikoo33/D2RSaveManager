//! The saves and their items as the API names them: the file of an owner (`<folder>/<name>`
//! for a character, `<folder>/<file>.d2i` for a shared stash), the items of a save numbered
//! as the scan numbers them (`ItemRecord.id`), where each one is listed, and whether the move
//! takes an item from where it lies. Shared by the move and its buffer.

use std::path::{Path, PathBuf};

use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::game_mode::GameKind;
use d2r_core::language::Language;
use d2r_core::move_buffer::ItemList;
use d2r_core::save_files::extension;
use d2r_core::scan_labels::{Location, character_location, materials_location};
use d2r_save::character::Character;
use d2r_save::item::{Item, Mode};
use d2r_save::stash::{StashTab, TabKind};

use crate::item_move::item_id::OwnerId;
use crate::item_move::move_service::RefusedSource;
use crate::save_store::{SaveStore, SaveStoreError};
use crate::scan::position;
use crate::scan::save_files::{character_files, eq_ignore_case, file_name, resolve_folder};

/// Extension of a shared stash.
const STASH_EXTENSION: &str = "d2i";

/// Whether the file `name` is a shared stash (`.d2i`, regardless of case).
pub(crate) fn is_stash(name: &str) -> bool {
    eq_ignore_case(extension(name), STASH_EXTENSION)
}

/// Why the save of an owner was not found.
#[derive(Debug, PartialEq)]
pub(crate) enum OwnerFileError {
    /// No save (`.d2s`) of the character.
    CharacterNotFound(OwnerId),
    /// No shared stash (`.d2i`) of this name.
    StashNotFound(OwnerId),
    /// The folder could not be listed.
    Store(SaveStoreError),
}

/// The save of `owner` in the saves folder `saves_dir`, its name compared regardless of
/// case: the `.d2s` of a character, or the shared stash whose file name `owner` gives, in the
/// saves folder only. A folder that does not exist holds no save: the owner is not found.
pub(crate) fn owner_file(
    store: &dyn SaveStore,
    saves_dir: &Path,
    owner: &OwnerId,
) -> Result<PathBuf, OwnerFileError> {
    let stash = is_stash(&owner.name);
    let not_found = || {
        if stash {
            OwnerFileError::StashNotFound(owner.clone())
        } else {
            OwnerFileError::CharacterNotFound(owner.clone())
        }
    };
    let folder = resolve_folder(saves_dir, Some(&owner.folder)).map_err(|_| not_found())?;
    // the game only keeps shared stashes in the saves folder: one of an archive folder is
    // ignored
    if !store.is_directory(&folder) || stash && folder != saves_dir {
        return Err(not_found());
    }
    let found = if stash {
        store
            .list(&folder)
            .map_err(OwnerFileError::Store)?
            .into_iter()
            .find(|file| {
                eq_ignore_case(&file_name(file), &owner.name) && store.is_regular_file(file)
            })
    } else {
        character_files(store, &folder, &owner.name)
            .map_err(OwnerFileError::Store)?
            .into_iter()
            .find(|file| eq_ignore_case(extension(&file_name(file)), "d2s"))
    };
    found.ok_or_else(not_found)
}

/// The list an item numbered by the scan comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Origin {
    /// The items of the character.
    Character,
    /// The items of its mercenary.
    Mercenary,
    /// The items of its corpses.
    Corpse,
    /// The item of its golem.
    Golem,
    /// A normal tab of a shared stash.
    NormalTab {
        /// Index of the tab in the file, from 0, all the tabs counted.
        index: usize,
        /// Number of the tab among the normal tabs, from 1.
        number: u32,
    },
    /// The materials tab of a shared stash, by its index in the file.
    MaterialsTab(usize),
}

impl Origin {
    /// The item list of the save, none for the corpses and the golem.
    pub(crate) fn list(self) -> Option<ItemList> {
        match self {
            Origin::Character => Some(ItemList::Character),
            Origin::Mercenary => Some(ItemList::Mercenary),
            Origin::NormalTab { index, .. } | Origin::MaterialsTab(index) => {
                Some(ItemList::StashTab(index))
            }
            Origin::Corpse | Origin::Golem => None,
        }
    }
}

/// An item of a save, numbered as the scan numbers it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NumberedItem<'a> {
    /// Its number in the API (`<owner>#<number>`).
    pub(crate) number: usize,
    /// Its list.
    pub(crate) origin: Origin,
    /// The item.
    pub(crate) item: &'a Item,
}

impl NumberedItem<'_> {
    /// Refused if the move does not take the item from where it lies: only from the
    /// equipment, the inventory, the cube and the personal stash of the character, its
    /// mercenary, and the normal tabs of a shared stash.
    pub(crate) fn movable(&self) -> Result<(), RefusedSource> {
        match self.origin {
            Origin::Character => match (self.item.mode, character_location(self.item)) {
                (Mode::Equipped, _)
                | (Mode::Stored, Location::Inventory | Location::Cube | Location::Stash) => Ok(()),
                (Mode::Stored, _) => Err(RefusedSource::Elsewhere),
                (mode, _) => Err(RefusedSource::Mode(mode)),
            },
            Origin::Mercenary | Origin::NormalTab { .. } => Ok(()),
            Origin::Corpse => Err(RefusedSource::Corpse),
            Origin::Golem => Err(RefusedSource::Golem),
            Origin::MaterialsTab(_) => Err(RefusedSource::MaterialsTab),
        }
    }

    /// Where the scan lists the item, of a save of the kind of game `kind`, and its cell or slot
    /// (`ItemRecord.location`, `x`, `y`).
    pub(crate) fn listed(&self, kind: GameKind) -> (Location, (u16, u16)) {
        let location = match self.origin {
            Origin::Character => character_location(self.item),
            Origin::Mercenary => Location::Mercenary,
            Origin::Corpse => Location::Corpse,
            Origin::Golem => Location::Golem,
            Origin::NormalTab { number, .. } => Location::StashTab(number),
            Origin::MaterialsTab(_) => {
                // the scan lists a stack in the tab of its category, without a cell
                let item = ItemDescriber::game(kind).describe_item(self.item, 1, Language::En);
                return (materials_location(item.category), (0, 0));
            }
        };
        (location, position(self.item))
    }
}

/// The items of `character`, numbered as the scan numbers them: its own, then those of its
/// mercenary, of its corpses and of its golem.
pub(crate) fn character_items(character: &Character) -> Vec<NumberedItem<'_>> {
    let lists = [
        (Origin::Character, &character.items),
        (Origin::Mercenary, &character.merc_items),
        (Origin::Corpse, &character.corpse_items),
        (Origin::Golem, &character.golem_items),
    ];
    numbered(
        lists
            .into_iter()
            .map(|(origin, items)| (origin, items.as_slice())),
    )
}

/// The items of the shared stash read as `tabs`, numbered as the scan numbers them: those of
/// the normal tabs and the stacks of the materials tab, in the order of the file.
pub(crate) fn stash_items(tabs: &[StashTab]) -> Vec<NumberedItem<'_>> {
    let mut normal_tabs = 0;
    let lists = tabs.iter().filter_map(|tab| {
        let origin = match tab.kind {
            TabKind::Normal => {
                normal_tabs += 1;
                Origin::NormalTab {
                    index: tab.index,
                    number: normal_tabs,
                }
            }
            TabKind::Materials => Origin::MaterialsTab(tab.index),
            TabKind::Chronicle | TabKind::Unknown(_) => return None,
        };
        Some((origin, tab.items.as_slice()))
    });
    numbered(lists)
}

/// The items of `lists`, numbered from 0 in their order.
fn numbered<'a>(lists: impl Iterator<Item = (Origin, &'a [Item])>) -> Vec<NumberedItem<'a>> {
    lists
        .flat_map(|(origin, items)| items.iter().map(move |item| (origin, item)))
        .enumerate()
        .map(|(number, (origin, item))| NumberedItem {
            number,
            origin,
            item,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use d2r_core::game_mode::GameKind;
    use std::path::{Path, PathBuf};

    use d2r_core::move_buffer::ItemList;
    use d2r_core::scan_labels::Location;
    use d2r_save::character::read_d2s;
    use d2r_save::stash::read_d2i;

    use super::{Origin, OwnerFileError, character_items, owner_file, stash_items};
    use crate::item_move::item_id::OwnerId;
    use crate::item_move::move_service::RefusedSource;
    use crate::testing::disk::FakeDisk;

    const LYDIA: &[u8] = include_bytes!("../../../../testdata/saves/Lydia.d2s");
    const STASH: &[u8] =
        include_bytes!("../../../../testdata/saves/ModernSharedStashSoftCoreV2.d2i");

    #[test]
    fn the_items_of_a_character_are_numbered_and_listed_as_the_scan_does() {
        // Lydia's first item, Venom Grip, also given in memory to her mercenary, a corpse and
        // a golem
        let mut lydia = read_d2s(LYDIA).expect("character");
        let grip = lydia.items[0].clone();
        lydia.merc_items.push(grip.clone());
        lydia.corpse_items.push(grip.clone());
        lydia.golem_items.push(grip);
        let items = character_items(&lydia);
        let seen: Vec<_> = [0, 52, 53, 54]
            .into_iter()
            .map(|number| {
                let item = &items[number];
                (
                    item.number,
                    item.origin,
                    item.origin.list(),
                    item.listed(GameKind::Warlock),
                    item.movable(),
                )
            })
            .collect();
        let in_the_stash = (0, 4);
        assert_eq!(
            seen,
            [
                (
                    0,
                    Origin::Character,
                    Some(ItemList::Character),
                    (Location::Stash, in_the_stash),
                    Ok(())
                ),
                (
                    52,
                    Origin::Mercenary,
                    Some(ItemList::Mercenary),
                    (Location::Mercenary, in_the_stash),
                    Ok(())
                ),
                (
                    53,
                    Origin::Corpse,
                    None,
                    (Location::Corpse, in_the_stash),
                    Err(RefusedSource::Corpse)
                ),
                (
                    54,
                    Origin::Golem,
                    None,
                    (Location::Golem, in_the_stash),
                    Err(RefusedSource::Golem)
                ),
            ]
        );
        assert_eq!(items.len(), 55);
    }

    #[test]
    fn the_items_of_a_shared_stash_are_numbered_and_listed_as_the_scan_does() {
        let tabs = read_d2i(STASH);
        let items = stash_items(&tabs);
        // 38, 24, 6, 0 and 38 items in the normal tabs, 91 stacks, nothing in the chronicle
        assert_eq!(items.len(), 197);
        let charge = &items[62];
        assert_eq!(
            (
                charge.origin,
                charge.origin.list(),
                charge.listed(GameKind::Warlock),
                charge.movable()
            ),
            (
                Origin::NormalTab {
                    index: 2,
                    number: 3
                },
                Some(ItemList::StashTab(2)),
                (Location::StashTab(3), (0, 6)),
                Ok(())
            )
        );
        // the first stack, a Flawless Sapphire, is listed with the gems, without a cell
        let sapphire = &items[106];
        assert_eq!(
            (
                sapphire.origin,
                sapphire.origin.list(),
                sapphire.listed(GameKind::Warlock),
                sapphire.movable()
            ),
            (
                Origin::MaterialsTab(5),
                Some(ItemList::StashTab(5)),
                (Location::StashGems, (0, 0)),
                Err(RefusedSource::MaterialsTab)
            )
        );
        // the fifth normal tab comes after an empty one
        assert_eq!(
            items[68].origin,
            Origin::NormalTab {
                index: 4,
                number: 5
            }
        );
    }

    /// The owner `name` of the archive folder `folder`.
    fn owner(folder: &str, name: &str) -> OwnerId {
        OwnerId {
            folder: folder.to_owned(),
            name: name.to_owned(),
        }
    }

    #[test]
    fn a_character_of_a_backup_folder_holding_a_save_has_its_save_found() {
        let disk = FakeDisk::default()
            .with_folder("saves")
            .with_folder("saves/Backup")
            .with_file("saves/Backup/Ella.d2s", "save");
        assert_eq!(
            owner_file(&disk, Path::new("saves"), &owner("Backup", "Ella")),
            Ok(PathBuf::from("saves/Backup/Ella.d2s"))
        );
    }

    #[test]
    fn a_shared_stash_is_found_in_the_saves_folder_only() {
        // the game only keeps shared stashes in the saves folder: one of an archive folder,
        // even named backup, is not found
        let disk = FakeDisk::default()
            .with_folder("saves")
            .with_file("saves/SharedStashSoftCoreV2.d2i", "stash")
            .with_folder("saves/backup")
            .with_file("saves/backup/SharedStashSoftCoreV2.d2i", "stash");
        assert_eq!(
            owner_file(
                &disk,
                Path::new("saves"),
                &owner("", "sharedstashsoftcorev2.D2I")
            ),
            Ok(PathBuf::from("saves/SharedStashSoftCoreV2.d2i"))
        );
        let archived = owner("backup", "SharedStashSoftCoreV2.d2i");
        assert_eq!(
            owner_file(&disk, Path::new("saves"), &archived),
            Err(OwnerFileError::StashNotFound(archived))
        );
    }
}
