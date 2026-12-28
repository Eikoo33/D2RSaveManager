//! The saves and their items as the API names them: the file of an owner (`<folder>/<name>`
//! for a character, `<folder>/<file>.d2i` for a shared stash), and whether the move takes an
//! item numbered by the scan (`scan::numbered_items`) from where it lies. Shared by the move
//! and its buffer.

use std::path::{Path, PathBuf};

use d2r_core::save_files::extension;
use d2r_core::scan_labels::{Location, character_location};
use d2r_save::item::Mode;

use crate::item_move::move_service::RefusedSource;
use crate::save_files::{character_files, eq_ignore_case, file_name, resolve_folder};
use crate::save_store::{SaveStore, SaveStoreError};
use crate::scan::item_id::OwnerId;
use crate::scan::numbered_items::{NumberedItem, Origin};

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

/// Refused if the move does not take the item from where it lies: only from the
/// equipment, the inventory, the cube and the personal stash of the character, its
/// mercenary, and the normal tabs of a shared stash.
pub(crate) fn movable(found: &NumberedItem<'_>) -> Result<(), RefusedSource> {
    match found.origin {
        Origin::Character => match (found.item.mode, character_location(found.item)) {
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

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use d2r_save::character::read_d2s;
    use d2r_save::stash::read_d2i;
    use d2r_test_tag::tag;

    use super::{OwnerFileError, movable, owner_file};
    use crate::item_move::move_service::RefusedSource;
    use crate::scan::item_id::OwnerId;
    use crate::scan::numbered_items::{Origin, character_items, stash_items};
    use crate::testing::disk::FakeDisk;

    const LYDIA: &[u8] = include_bytes!("../../../../testdata/saves/Lydia.d2s");
    const STASH: &[u8] =
        include_bytes!("../../../../testdata/saves/ModernSharedStashSoftCoreV2.d2i");

    /// The owner `name` of the archive folder `folder`.
    fn owner(folder: &str, name: &str) -> OwnerId {
        OwnerId {
            folder: folder.to_owned(),
            name: name.to_owned(),
        }
    }

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(integration)]
    #[test]
    fn the_items_of_a_character_and_of_its_mercenary_move_but_not_those_of_a_corpse_or_a_golem() {
        // Lydia's first item, Venom Grip, also given in memory to her mercenary, a corpse and
        // a golem
        let mut lydia = read_d2s(LYDIA).expect("character");
        let grip = lydia.items[0].clone();
        lydia.merc_items.push(grip.clone());
        lydia.corpse_items.push(grip.clone());
        lydia.golem_items.push(grip);
        let items = character_items(&lydia);
        assert_eq!(
            [0, 52, 53, 54].map(|number| (items[number].origin, movable(&items[number]))),
            [
                (Origin::Character, Ok(())),
                (Origin::Mercenary, Ok(())),
                (Origin::Corpse, Err(RefusedSource::Corpse)),
                (Origin::Golem, Err(RefusedSource::Golem)),
            ]
        );
    }

    #[tag(integration)]
    #[test]
    fn the_items_of_a_normal_tab_move_but_not_the_stacks_of_the_materials_tab() {
        let tabs = read_d2i(STASH);
        let items = stash_items(&tabs);
        // an item of the third normal tab, then the first stack, a Flawless Sapphire
        assert_eq!(
            [62, 106].map(|number| (items[number].origin, movable(&items[number]))),
            [
                (
                    Origin::NormalTab {
                        index: 2,
                        number: 3
                    },
                    Ok(())
                ),
                (Origin::MaterialsTab(5), Err(RefusedSource::MaterialsTab)),
            ]
        );
    }
}
