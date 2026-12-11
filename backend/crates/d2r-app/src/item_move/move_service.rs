//! Use case "move an item" between the character files (`.d2s`): the preview, which says
//! whether the move is possible and with which warnings, without writing anything. Refused
//! while the game runs, with no way to force it.

use std::path::{Path, PathBuf};

use d2r_core::codec_tables::CodecTables;
use d2r_core::placement::equipment::{EquipRefusal, EquipWarning, Slot, Wearer, check_equip};
use d2r_core::placement::occupancy::{character_occupancy, item_size};
use d2r_core::placement::{Cell, Refusal, check_cell, first_free_cell};
use d2r_core::save_files::extension;
use d2r_core::scan_labels::{Location, character_location};
use d2r_save::character::{Character, read_d2s};
use d2r_save::error::ReadError;
use d2r_save::graft::ListKind;
use d2r_save::item::{Item, Mode};
use d2r_save::item_position::{Placement, StoragePage};
use thiserror::Error;

use crate::backup::game_process::GameProbe;
use crate::item_move::item_id::{ItemId, OwnerId};
use crate::save_store::{SaveStore, SaveStoreError};
use crate::scan::save_files::{character_files, eq_ignore_case, file_name, resolve_folder};

/// Where the item goes in its destination character.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// A grid of the character (inventory, cube or personal stash), on a chosen cell or, for
    /// none, on the first free cell in the game's order.
    Grid {
        /// The grid.
        page: StoragePage,
        /// The cell of the top left corner of the item, none for the first free one.
        cell: Option<Cell>,
    },
    /// A body slot of the character or of its mercenary.
    Equip {
        /// Who wears the item.
        wearer: Wearer,
        /// The slot.
        slot: Slot,
    },
}

/// The destination of a move: a character and a place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Destination {
    /// The character that receives the item.
    pub owner: OwnerId,
    /// Where the item goes.
    pub target: Target,
}

/// A possible move: where the item would go, and what the preview shows without blocking.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovePreview {
    /// The new position of the item.
    pub placement: Placement,
    /// Warnings of an equipment (class, strength, dexterity), in this order.
    pub warnings: Vec<EquipWarning>,
}

/// A place an item cannot be moved from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusedSource {
    /// Mode of an item of the character that is neither stored nor equipped (belt, cursor,
    /// ground, 5 to 7).
    Mode(Mode),
    /// Stored outside the inventory, the cube and the personal stash.
    Elsewhere,
    /// On a corpse of the character.
    Corpse,
    /// The item of the iron golem.
    Golem,
}

/// Why a move is refused. Its `Display` is an English text for the logs.
#[derive(Debug, PartialEq, Error)]
pub enum ItemMoveError {
    /// The game is running: a move is never forced.
    #[error("the game is running")]
    GameRunning,
    /// No save (`.d2s`) of the character.
    #[error("no save of the character {}/{}", .0.folder, .0.name)]
    CharacterNotFound(OwnerId),
    /// The store could not list the folder or read the file.
    #[error("the saves could not be read")]
    Store(#[from] SaveStoreError),
    /// The file, or its items, could not all be read.
    #[error("{} cannot be read entirely", file.display())]
    Unreadable {
        /// The save file.
        file: PathBuf,
        /// The reading error.
        #[source]
        error: ReadError,
    },
    /// The character has no item of this number.
    #[error("no item {} for the character", .0.number)]
    ItemNotFound(ItemId),
    /// The item lies where it cannot be moved from.
    #[error("the item cannot be moved from where it lies: {0:?}")]
    SourceNotAllowed(RefusedSource),
    /// The source and the destination files are of different versions.
    #[error("item of a save of version {source_version}, destination of version {destination}")]
    VersionMismatch {
        /// Version of the source file.
        source_version: u32,
        /// Version of the destination file.
        destination: u32,
    },
    /// The size of the item is unknown.
    #[error("the size of the item is unknown")]
    UnknownSize,
    /// The destination is the cube of a character that has no cube in its inventory nor in
    /// its personal stash.
    #[error("the character has no Horadric Cube")]
    NoCube,
    /// The grid has no free place for the item.
    #[error("no room for the item")]
    NoRoom,
    /// The chosen cell does not take the item.
    #[error("the chosen cell is refused: {0:?}")]
    Cell(Refusal),
    /// The slot does not take the item.
    #[error("the item cannot be equipped: {0:?}")]
    Equip(EquipRefusal),
}

/// The item move through the store `store`, refused while the game seen by `game` runs.
pub struct MoveService<S, G> {
    store: S,
    game: G,
}

impl<S: SaveStore, G: GameProbe> MoveService<S, G> {
    /// The item move of the saves of `store`.
    pub fn new(store: S, game: G) -> Self {
        MoveService { store, game }
    }

    /// Whether `item` can move to `destination` in the saves folder `saves_dir`, and with which
    /// warnings; nothing is written.
    pub fn preview(
        &self,
        saves_dir: &Path,
        item: &ItemId,
        destination: &Destination,
    ) -> Result<MovePreview, ItemMoveError> {
        if self.game.is_running() {
            return Err(ItemMoveError::GameRunning);
        }
        let source_file = self.save_file(saves_dir, &item.owner)?;
        let source = self.read(&source_file)?;
        let moved = source_item(&source, item)?;
        let source_version = source.version;
        let destination_file = self.save_file(saves_dir, &destination.owner)?;
        let receiver = if destination_file == source_file {
            // inside its file, the item leaves its own cells and slot
            let mut receiver = source;
            let other = |item: &Item| item.byte_range != moved.byte_range;
            receiver.items.retain(other);
            receiver.merc_items.retain(other);
            receiver
        } else {
            self.read(&destination_file)?
        };
        if receiver.version != source_version {
            return Err(ItemMoveError::VersionMismatch {
                source_version,
                destination: receiver.version,
            });
        }
        let tables = CodecTables::game();
        match destination.target {
            Target::Grid { page, cell } => {
                let placement = place_in_grid(tables, &receiver, &moved, page, cell)?;
                Ok(MovePreview {
                    placement,
                    warnings: Vec::new(),
                })
            }
            Target::Equip { wearer, slot } => {
                let warnings = check_equip(tables, &receiver, &moved, wearer, slot)
                    .map_err(ItemMoveError::Equip)?;
                Ok(MovePreview {
                    placement: Placement::Equipped { slot: slot as u8 },
                    warnings,
                })
            }
        }
    }

    /// The save (`.d2s`) of the character `owner` in the saves folder `saves_dir`.
    fn save_file(&self, saves_dir: &Path, owner: &OwnerId) -> Result<PathBuf, ItemMoveError> {
        let not_found = || ItemMoveError::CharacterNotFound(owner.clone());
        let folder = resolve_folder(saves_dir, Some(&owner.folder)).map_err(|_| not_found())?;
        character_files(&self.store, &folder, &owner.name)?
            .into_iter()
            .find(|file| eq_ignore_case(extension(&file_name(file)), "d2s"))
            .ok_or_else(not_found)
    }

    /// The character saved in `file`, refused if it or its items cannot all be read.
    fn read(&self, file: &Path) -> Result<Character, ItemMoveError> {
        let unreadable = |error| ItemMoveError::Unreadable {
            file: file.to_path_buf(),
            error,
        };
        let character = read_d2s(&self.store.read(file)?).map_err(unreadable)?;
        match character.item_error.clone() {
            Some(error) => Err(unreadable(error)),
            None => Ok(character),
        }
    }
}

/// The item `item` of `character`, numbered as the scan numbers them, refused if it lies where
/// it cannot be moved from.
fn source_item(character: &Character, item: &ItemId) -> Result<Item, ItemMoveError> {
    let lists = [
        (Ok(ListKind::Character), &character.items),
        (Ok(ListKind::Mercenary), &character.merc_items),
        (Err(RefusedSource::Corpse), &character.corpse_items),
        (Err(RefusedSource::Golem), &character.golem_items),
    ];
    let mut number = item.number;
    for (list, items) in lists {
        let Some(found) = items.get(number) else {
            number -= items.len();
            continue;
        };
        let list = list.map_err(ItemMoveError::SourceNotAllowed)?;
        if list == ListKind::Character {
            check_character_source(found).map_err(ItemMoveError::SourceNotAllowed)?;
        }
        return Ok(found.clone());
    }
    Err(ItemMoveError::ItemNotFound(item.clone()))
}

/// An item of the character moves only from its equipment, its inventory, its cube and its
/// personal stash.
fn check_character_source(item: &Item) -> Result<(), RefusedSource> {
    match (item.mode, character_location(item)) {
        (Mode::Equipped, _)
        | (Mode::Stored, Location::Inventory | Location::Cube | Location::Stash) => Ok(()),
        (Mode::Stored, _) => Err(RefusedSource::Elsewhere),
        (mode, _) => Err(RefusedSource::Mode(mode)),
    }
}

/// Code of the Horadric Cube.
const CUBE: &str = "box";

/// Whether `character` has a Horadric Cube in its inventory or its personal stash.
fn has_cube(character: &Character) -> bool {
    character.items.iter().any(|item| {
        item.code == CUBE
            && matches!(
                character_location(item),
                Location::Inventory | Location::Stash
            )
    })
}

/// Where `item` goes in the grid `page` of `receiver`: on `cell`, or on the first free cell.
fn place_in_grid(
    tables: &CodecTables,
    receiver: &Character,
    item: &Item,
    page: StoragePage,
    cell: Option<Cell>,
) -> Result<Placement, ItemMoveError> {
    let location = match page {
        StoragePage::Inventory => Location::Inventory,
        StoragePage::Cube => Location::Cube,
        StoragePage::Stash => Location::Stash,
    };
    if location == Location::Cube && !has_cube(receiver) {
        return Err(ItemMoveError::NoCube);
    }
    let occupancy =
        character_occupancy(tables, receiver, location).expect("a grid of the character");
    let size = item_size(tables, item).map_err(|_| ItemMoveError::UnknownSize)?;
    let cell = match cell {
        Some(cell) => check_cell(occupancy.grid, &occupancy.occupied, size, cell)
            .map(|()| cell)
            .map_err(ItemMoveError::Cell)?,
        None => first_free_cell(occupancy.grid, &occupancy.occupied, size)
            .ok_or(ItemMoveError::NoRoom)?,
    };
    let coordinate = |value: u16| u8::try_from(value).expect("a cell of a grid");
    Ok(Placement::Stored {
        page,
        x: coordinate(cell.x),
        y: coordinate(cell.y),
    })
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::ops::Range;
    use std::path::{Path, PathBuf};

    use d2r_core::placement::equipment::{EquipRefusal, EquipWarning, Slot, Wearer};
    use d2r_core::placement::{Cell, Refusal};
    use d2r_save::character::read_d2s;
    use d2r_save::error::{ReadError, Section};
    use d2r_save::graft::{ListKind, insert_item};
    use d2r_save::item::Mode;
    use d2r_save::item_position::{Placement, StoragePage};

    use super::{Destination, ItemMoveError, MovePreview, MoveService, RefusedSource, Target};
    use crate::backup::game_process::GameProbe;
    use crate::item_move::item_id::{ItemId, OwnerId};
    use crate::save_store::SaveStoreError;
    use crate::testing::save_store::{FakeStore, SAVES, saves};

    const EIKAR: &[u8] = include_bytes!("../../../../testdata/saves/Eikar.d2s");
    const LYDIA: &[u8] = include_bytes!("../../../../testdata/saves/Lydia.d2s");
    const TOTO: &[u8] = include_bytes!("../../../../testdata/saves/TotoI.d2s");
    const MULE_III: &[u8] = include_bytes!("../../../../testdata/saves/MuleItemIII.d2s");

    /// The game, running or not.
    struct Game(bool);

    impl GameProbe for Game {
        fn is_running(&self) -> bool {
            self.0
        }
    }

    /// The reference saves Eikar, Lydia, TotoI (v105) and MuleItemIII (v99), and Lydia in the
    /// archive folder `Archive`, with `changed` instead of the file of the same name.
    fn store(changed: &[(&str, Result<Vec<u8>, &str>)]) -> FakeStore {
        let files = [
            ("Eikar.d2s", EIKAR),
            ("Lydia.d2s", LYDIA),
            ("TotoI.d2s", TOTO),
            ("MuleItemIII.d2s", MULE_III),
            ("Archive/Lydia.d2s", LYDIA),
        ];
        let store = changed.iter().fold(
            FakeStore::new(&[], &["Archive"]),
            |store, (file, content)| store.with_file(file, content.clone(), 0),
        );
        files
            .iter()
            .filter(|(file, _)| changed.iter().all(|(other, _)| other != file))
            .fold(store, |store, (file, content)| {
                store.with_file(file, Ok(content.to_vec()), 0)
            })
    }

    fn preview(
        store: FakeStore,
        item: &ItemId,
        destination: &Destination,
    ) -> Result<MovePreview, ItemMoveError> {
        MoveService::new(store, Game(false)).preview(Path::new(SAVES), item, destination)
    }

    fn owner(folder: &str, name: &str) -> OwnerId {
        OwnerId {
            folder: folder.to_owned(),
            name: name.to_owned(),
        }
    }

    /// The item `number` of the active character `name`.
    fn item(name: &str, number: usize) -> ItemId {
        ItemId {
            owner: owner("", name),
            number,
        }
    }

    /// The grid `page` of the active character `name`, on `cell` or the first free cell.
    fn grid(name: &str, page: StoragePage, cell: Option<(u16, u16)>) -> Destination {
        Destination {
            owner: owner("", name),
            target: Target::Grid {
                page,
                cell: cell.map(|(x, y)| Cell { x, y }),
            },
        }
    }

    /// The slot `slot` of `wearer` of the active character `name`.
    fn equip(name: &str, wearer: Wearer, slot: Slot) -> Destination {
        Destination {
            owner: owner("", name),
            target: Target::Equip { wearer, slot },
        }
    }

    fn stored(page: StoragePage, x: u8, y: u8) -> MovePreview {
        MovePreview {
            placement: Placement::Stored { page, x, y },
            warnings: Vec::new(),
        }
    }

    /// Bytes of the item `number` of the character list of `save`.
    fn item_range(save: &[u8], number: usize) -> Range<usize> {
        read_d2s(save).unwrap().items[number].byte_range.clone()
    }

    /// End of the character item list of `save`, where its corpse section starts (`JM`).
    fn corpse_section(save: &[u8]) -> usize {
        read_d2s(save).unwrap().item_list.unwrap().items.end
    }

    /// `save` with the mode bits (35 to 37) of its item `number` set to `mode`.
    fn with_mode(save: &[u8], number: usize, mode: u8) -> Vec<u8> {
        let mut changed = save.to_vec();
        let at = item_range(save, number).start + 4;
        changed[at] = (changed[at] & !0b0011_1000) | (mode << 3);
        changed
    }

    /// `save` with the page bits (50 to 52, page + 1) of its item `number` set to `page`.
    fn with_page(save: &[u8], number: usize, page: u8) -> Vec<u8> {
        let mut changed = save.to_vec();
        let at = item_range(save, number).start + 6;
        changed[at] = (changed[at] & !0b0001_1100) | ((page + 1) << 2);
        changed
    }

    #[test]
    fn a_move_is_refused_while_the_game_runs() {
        let service = MoveService::new(store(&[]), Game(true));
        let refused = service.preview(
            Path::new(SAVES),
            &item("Eikar", 0),
            &grid("Lydia", StoragePage::Stash, None),
        );
        assert_eq!(refused, Err(ItemMoveError::GameRunning));
    }

    #[test]
    fn an_item_goes_to_a_chosen_free_cell_of_another_character() {
        let moved = preview(
            store(&[]),
            &item("Eikar", 0),
            &grid("Lydia", StoragePage::Stash, Some((5, 5))),
        );
        assert_eq!(moved, Ok(stored(StoragePage::Stash, 5, 5)));
    }

    #[test]
    fn an_item_goes_to_a_character_of_an_archive_folder() {
        let destination = Destination {
            owner: owner("Archive", "Lydia"),
            target: Target::Grid {
                page: StoragePage::Stash,
                cell: Some(Cell { x: 5, y: 5 }),
            },
        };
        let moved = preview(store(&[]), &item("Eikar", 0), &destination);
        assert_eq!(moved, Ok(stored(StoragePage::Stash, 5, 5)));
    }

    #[test]
    fn without_a_chosen_cell_the_first_free_one_column_by_column_is_taken() {
        // Lydia's inventory: columns 0 and 1 full, the key on the top cell of column 2
        let moved = preview(
            store(&[]),
            &item("Eikar", 0),
            &grid("Lydia", StoragePage::Inventory, None),
        );
        assert_eq!(moved, Ok(stored(StoragePage::Inventory, 2, 1)));
    }

    #[test]
    fn a_taken_cell_or_a_cell_outside_the_grid_is_refused() {
        // a grand charm, one column by three rows
        let charm = item("Eikar", 0);
        let on_the_key = grid("Lydia", StoragePage::Inventory, Some((2, 0)));
        assert_eq!(
            preview(store(&[]), &charm, &on_the_key),
            Err(ItemMoveError::Cell(Refusal::Occupied))
        );
        let below_the_cube = grid("Lydia", StoragePage::Cube, Some((0, 2)));
        assert_eq!(
            preview(store(&[]), &charm, &below_the_cube),
            Err(ItemMoveError::Cell(Refusal::OutsideGrid))
        );
    }

    #[test]
    fn the_cube_takes_an_item_only_if_the_character_has_a_cube() {
        let charm = item("Eikar", 0);
        // Lydia's cube is in her inventory
        assert_eq!(
            preview(store(&[]), &charm, &grid("Lydia", StoragePage::Cube, None)),
            Ok(stored(StoragePage::Cube, 0, 0))
        );
        // Eikar's cube (item 17), put in his personal stash
        let cube_in_the_stash = with_page(EIKAR, 17, 4);
        assert_eq!(
            preview(
                store(&[("Eikar.d2s", Ok(cube_in_the_stash))]),
                &charm,
                &grid("Eikar", StoragePage::Cube, None)
            ),
            Ok(stored(StoragePage::Cube, 0, 0))
        );
        // TotoI has no cube
        assert_eq!(
            preview(store(&[]), &charm, &grid("TotoI", StoragePage::Cube, None)),
            Err(ItemMoveError::NoCube)
        );
        // a cube does not go into itself
        assert_eq!(
            preview(
                store(&[]),
                &item("Eikar", 17),
                &grid("Eikar", StoragePage::Cube, None)
            ),
            Err(ItemMoveError::NoCube)
        );
    }

    #[test]
    fn a_grid_without_room_for_the_item_is_refused() {
        // Radament's Sphere, two columns by four rows
        let refused = preview(
            store(&[]),
            &item("TotoI", 27),
            &grid("Lydia", StoragePage::Inventory, None),
        );
        assert_eq!(refused, Err(ItemMoveError::NoRoom));
    }

    #[test]
    fn inside_its_file_an_item_leaves_its_own_cells_and_slot() {
        // Eikar's grand charm is at (3, 1) of the inventory
        let same_cells = preview(
            store(&[]),
            &item("Eikar", 0),
            &grid("Eikar", StoragePage::Inventory, Some((3, 1))),
        );
        assert_eq!(same_cells, Ok(stored(StoragePage::Inventory, 3, 1)));
        // Lydia's Wizardspike is in slot 11; her base strength is 29
        let same_slot = preview(
            store(&[]),
            &item("Lydia", 48),
            &equip("Lydia", Wearer::Character, Slot::RightHandSwap),
        );
        assert_eq!(
            same_slot,
            Ok(MovePreview {
                placement: Placement::Equipped { slot: 11 },
                warnings: vec![EquipWarning::Strength {
                    required: 38,
                    actual: 29
                }],
            })
        );
    }

    #[test]
    fn an_equipped_item_goes_to_a_grid() {
        // Eikar's Magefist, two by two, goes to the first free cell of Eikar's stash
        let moved = preview(
            store(&[]),
            &item("Eikar", 9),
            &grid("Eikar", StoragePage::Stash, None),
        );
        assert_eq!(moved, Ok(stored(StoragePage::Stash, 0, 0)));
    }

    #[test]
    fn an_item_is_equipped_with_the_warnings_of_the_preview() {
        // Lycander's Aim, an amazon bow, for TotoI, a necromancer of strength 15, dexterity 25
        let moved = preview(
            store(&[]),
            &item("Lydia", 2),
            &equip("TotoI", Wearer::Character, Slot::RightHand),
        );
        assert_eq!(
            moved,
            Ok(MovePreview {
                placement: Placement::Equipped { slot: 4 },
                warnings: vec![
                    EquipWarning::Class {
                        required_class_id: 0
                    },
                    EquipWarning::Strength {
                        required: 73,
                        actual: 15
                    },
                    EquipWarning::Dexterity {
                        required: 110,
                        actual: 25
                    },
                ],
            })
        );
    }

    #[test]
    fn a_slot_that_does_not_take_the_item_is_refused() {
        let amulet_on_the_head = preview(
            store(&[]),
            &item("Eikar", 16),
            &equip("TotoI", Wearer::Character, Slot::Head),
        );
        assert_eq!(
            amulet_on_the_head,
            Err(ItemMoveError::Equip(EquipRefusal::WrongSlot {
                accepted: vec![Slot::Neck]
            }))
        );
        let on_a_taken_neck = preview(
            store(&[]),
            &item("Eikar", 19),
            &equip("Lydia", Wearer::Character, Slot::Neck),
        );
        assert_eq!(
            on_a_taken_neck,
            Err(ItemMoveError::Equip(EquipRefusal::SlotTaken))
        );
    }

    #[test]
    fn the_mercenary_is_equipped_by_its_own_rule() {
        // Eikar's helm on the free head of Lydia's mercenary, a desert mercenary
        let helm = preview(
            store(&[]),
            &item("Eikar", 13),
            &equip("Lydia", Wearer::Mercenary, Slot::Head),
        );
        assert_eq!(
            helm,
            Ok(MovePreview {
                placement: Placement::Equipped { slot: 1 },
                warnings: Vec::new(),
            })
        );
        // a mercenary wears no amulet
        let amulet = preview(
            store(&[]),
            &item("Eikar", 16),
            &equip("Lydia", Wearer::Mercenary, Slot::Neck),
        );
        assert_eq!(
            amulet,
            Err(ItemMoveError::Equip(EquipRefusal::NotAMercenarySlot))
        );
    }

    #[test]
    fn an_item_of_the_mercenary_can_be_moved() {
        // Eikar's mercenary wears a copy of Eikar's helm: item 38, after the 38 of Eikar
        let helm = item_range(EIKAR, 13);
        let with_helm = insert_item(EIKAR, ListKind::Mercenary, &EIKAR[helm], 105).unwrap();
        let moved = preview(
            store(&[("Eikar.d2s", Ok(with_helm))]),
            &item("Eikar", 38),
            &grid("Eikar", StoragePage::Stash, None),
        );
        assert_eq!(moved, Ok(stored(StoragePage::Stash, 0, 0)));
    }

    #[test]
    fn inside_its_file_an_item_of_the_mercenary_leaves_its_own_slot() {
        // Eikar's mercenary wears a copy of Eikar's helm on its head: item 38
        let helm = item_range(EIKAR, 13);
        let with_helm = insert_item(EIKAR, ListKind::Mercenary, &EIKAR[helm], 105).unwrap();
        let same_slot = preview(
            store(&[("Eikar.d2s", Ok(with_helm))]),
            &item("Eikar", 38),
            &equip("Eikar", Wearer::Mercenary, Slot::Head),
        );
        assert_eq!(
            same_slot,
            Ok(MovePreview {
                placement: Placement::Equipped { slot: 1 },
                warnings: Vec::new(),
            })
        );
    }

    #[test]
    fn files_of_different_versions_are_refused() {
        let refused = preview(
            store(&[]),
            &item("MuleItemIII", 16),
            &grid("Eikar", StoragePage::Inventory, None),
        );
        assert_eq!(
            refused,
            Err(ItemMoveError::VersionMismatch {
                source_version: 99,
                destination: 105
            })
        );
    }

    #[test]
    fn an_unknown_character_or_item_is_not_found() {
        assert_eq!(
            preview(
                store(&[]),
                &item("Nobody", 0),
                &grid("Lydia", StoragePage::Stash, None)
            ),
            Err(ItemMoveError::CharacterNotFound(owner("", "Nobody")))
        );
        assert_eq!(
            preview(
                store(&[]),
                &item("Eikar", 0),
                &grid("Nobody", StoragePage::Stash, None)
            ),
            Err(ItemMoveError::CharacterNotFound(owner("", "Nobody")))
        );
        assert_eq!(
            preview(
                store(&[]),
                &item("Eikar", 38),
                &grid("Lydia", StoragePage::Stash, None)
            ),
            Err(ItemMoveError::ItemNotFound(item("Eikar", 38)))
        );
    }

    #[test]
    fn a_save_that_cannot_be_read_is_reported() {
        let unreadable = preview(
            store(&[("Lydia.d2s", Err("locked"))]),
            &item("Lydia", 0),
            &grid("Eikar", StoragePage::Stash, None),
        );
        assert_eq!(
            unreadable,
            Err(ItemMoveError::Store(SaveStoreError::Unreadable {
                file: saves("Lydia.d2s"),
                reason: "locked".to_owned(),
            }))
        );
    }

    #[test]
    fn a_folder_that_is_not_an_archive_folder_holds_no_character() {
        let in_an_invalid_folder = ItemId {
            owner: owner("Arch:ive", "Lydia"),
            number: 0,
        };
        assert_eq!(
            preview(
                store(&[]),
                &in_an_invalid_folder,
                &grid("Eikar", StoragePage::Stash, None)
            ),
            Err(ItemMoveError::CharacterNotFound(owner("Arch:ive", "Lydia")))
        );
        let in_a_missing_folder = ItemId {
            owner: owner("Missing", "Lydia"),
            number: 0,
        };
        assert_eq!(
            preview(
                store(&[]),
                &in_a_missing_folder,
                &grid("Eikar", StoragePage::Stash, None)
            ),
            Err(ItemMoveError::Store(SaveStoreError::Unlistable {
                folder: saves("Missing"),
                reason: "absent".to_owned(),
            }))
        );
    }

    #[test]
    fn every_error_has_an_english_text_for_the_logs() {
        let unreadable = SaveStoreError::Unreadable {
            file: saves("Lydia.d2s"),
            reason: "locked".to_owned(),
        };
        let texts = [
            (ItemMoveError::GameRunning, "the game is running"),
            (
                ItemMoveError::CharacterNotFound(owner("Archive", "Lydia")),
                "no save of the character Archive/Lydia",
            ),
            (
                ItemMoveError::Store(unreadable.clone()),
                "the saves could not be read",
            ),
            (
                ItemMoveError::Unreadable {
                    file: PathBuf::from("Lydia.d2s"),
                    error: ReadError::InvalidSignature { found: 1 },
                },
                "Lydia.d2s cannot be read entirely",
            ),
            (
                ItemMoveError::ItemNotFound(item("Eikar", 38)),
                "no item 38 for the character",
            ),
            (
                ItemMoveError::SourceNotAllowed(RefusedSource::Mode(Mode::Belt)),
                "the item cannot be moved from where it lies: Mode(Belt)",
            ),
            (
                ItemMoveError::VersionMismatch {
                    source_version: 99,
                    destination: 105,
                },
                "item of a save of version 99, destination of version 105",
            ),
            (
                ItemMoveError::UnknownSize,
                "the size of the item is unknown",
            ),
            (ItemMoveError::NoCube, "the character has no Horadric Cube"),
            (ItemMoveError::NoRoom, "no room for the item"),
            (
                ItemMoveError::Cell(Refusal::Occupied),
                "the chosen cell is refused: Occupied",
            ),
            (
                ItemMoveError::Equip(EquipRefusal::SlotTaken),
                "the item cannot be equipped: SlotTaken",
            ),
        ];
        for (error, text) in texts {
            assert_eq!(error.to_string(), text);
        }
    }

    #[test]
    fn a_store_or_reading_error_is_given_as_the_source() {
        let unreadable = SaveStoreError::Unreadable {
            file: saves("Lydia.d2s"),
            reason: "locked".to_owned(),
        };
        let store = ItemMoveError::Store(unreadable.clone());
        assert_eq!(
            store.source().map(ToString::to_string),
            Some(unreadable.to_string())
        );
        let signature = ReadError::InvalidSignature { found: 1 };
        let reading = ItemMoveError::Unreadable {
            file: PathBuf::from("Lydia.d2s"),
            error: signature.clone(),
        };
        assert_eq!(
            reading.source().map(ToString::to_string),
            Some(signature.to_string())
        );
        assert!(ItemMoveError::NoRoom.source().is_none());
    }

    #[test]
    fn a_source_or_destination_with_a_reading_error_is_refused() {
        let mut not_a_save = LYDIA.to_vec();
        not_a_save[0] = 0x54;
        let source = preview(
            store(&[("Lydia.d2s", Ok(not_a_save))]),
            &item("Lydia", 0),
            &grid("Eikar", StoragePage::Stash, None),
        );
        assert_eq!(
            source,
            Err(ItemMoveError::Unreadable {
                file: saves("Lydia.d2s"),
                error: ReadError::InvalidSignature { found: 0xAA55_AA54 },
            })
        );
        let mut broken_items = EIKAR.to_vec();
        broken_items[corpse_section(EIKAR)] = b'X';
        let destination = preview(
            store(&[("Eikar.d2s", Ok(broken_items))]),
            &item("Lydia", 0),
            &grid("Eikar", StoragePage::Stash, None),
        );
        assert_eq!(
            destination,
            Err(ItemMoveError::Unreadable {
                file: saves("Eikar.d2s"),
                error: ReadError::MissingSection {
                    section: Section::Corpses
                },
            })
        );
    }

    #[test]
    fn an_item_of_the_belt_of_the_cursor_or_of_another_page_is_not_moved() {
        let to_lydia = grid("Lydia", StoragePage::Stash, None);
        // Eikar's item 11 is a potion of the belt
        assert_eq!(
            preview(store(&[]), &item("Eikar", 11), &to_lydia),
            Err(ItemMoveError::SourceNotAllowed(RefusedSource::Mode(
                Mode::Belt
            )))
        );
        for (mode, refused) in [(4, Mode::Cursor), (5, Mode::Other(5))] {
            let changed = with_mode(EIKAR, 0, mode);
            assert_eq!(
                preview(
                    store(&[("Eikar.d2s", Ok(changed))]),
                    &item("Eikar", 0),
                    &to_lydia
                ),
                Err(ItemMoveError::SourceNotAllowed(RefusedSource::Mode(
                    refused
                )))
            );
        }
        let on_page_two = with_page(EIKAR, 0, 2);
        assert_eq!(
            preview(
                store(&[("Eikar.d2s", Ok(on_page_two))]),
                &item("Eikar", 0),
                &to_lydia
            ),
            Err(ItemMoveError::SourceNotAllowed(RefusedSource::Elsewhere))
        );
    }

    #[test]
    fn an_item_of_a_corpse_or_of_the_golem_is_not_moved() {
        let charm = EIKAR[item_range(EIKAR, 2)].to_vec();
        let at = corpse_section(EIKAR);
        // one corpse (12 bytes) holding the charm, instead of no corpse
        let corpse = [b"JM\x01\x00".as_slice(), &[0; 12], b"JM\x01\x00", &charm].concat();
        let with_corpse = [&EIKAR[..at], &corpse, &EIKAR[at + 4..]].concat();
        // after the corpses: `jf`, the empty list of the mercenary, then `kf` and the golem flag
        let flag = at + 12;
        let with_golem = [&EIKAR[..flag], &[1], &charm, &EIKAR[flag + 1..]].concat();
        let to_lydia = grid("Lydia", StoragePage::Stash, None);
        for (save, refused) in [
            (with_corpse, RefusedSource::Corpse),
            (with_golem, RefusedSource::Golem),
        ] {
            assert_eq!(
                preview(
                    store(&[("Eikar.d2s", Ok(save))]),
                    &item("Eikar", 38),
                    &to_lydia
                ),
                Err(ItemMoveError::SourceNotAllowed(refused))
            );
        }
    }
}
