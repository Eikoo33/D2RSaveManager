//! Use case "move an item" between the character files (`.d2s`): the preview, which says
//! whether the move is possible and with which warnings, without writing anything, and the
//! execution, which grafts the bytes of the item, checks the result by reading it again and
//! rewrites the files, all or nothing. Refused while the game runs, with no way to force it.

use std::ops::Range;
use std::path::{Path, PathBuf};

use d2r_core::codec_tables::CodecTables;
use d2r_core::move_buffer::content_hash;
use d2r_core::placement::equipment::{EquipRefusal, EquipWarning, Slot, Wearer, check_equip};
use d2r_core::placement::occupancy::{Occupancy, character_occupancy, item_size, stash_occupancy};
use d2r_core::placement::{Cell, Refusal, check_cell, first_free_cell};
use d2r_core::save_files::extension;
use d2r_core::scan_labels::{Location, character_location};
use d2r_save::character::{Character, read_d2s};
use d2r_save::error::ReadError;
use d2r_save::graft::{GraftError, ListKind, insert_item, move_item, remove_item};
use d2r_save::item::{Item, Mode};
use d2r_save::item_position::{Placement, StoragePage, place_item};
use d2r_save::stash::{StashTab, TabKind, read_d2i};
use thiserror::Error;

use crate::archive::Invalidate;
use crate::backup::game_process::GameProbe;
use crate::item_move::item_id::{ItemId, OwnerId};
use crate::item_move::save_rewrite::{FileRewrite, RewriteError, rewrite_saves};
use crate::save_store::{SaveRewriter, SaveStore, SaveStoreError};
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
    /// A normal tab of a shared stash, on a chosen cell or, for none, on the first free cell
    /// in the game's order.
    StashTab {
        /// Number of the tab among the normal tabs of the stash, from 1, as the scan numbers
        /// them (`Location::StashTab`).
        tab: u32,
        /// The cell of the top left corner of the item, none for the first free one.
        cell: Option<Cell>,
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
    /// Hash of the bytes of the item, its position left out (`move_buffer::content_hash`):
    /// the execution refuses the move if the item no longer has it.
    pub item_hash: u64,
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
    /// A stack of the materials tab (runes, gems, materials) of a shared stash.
    MaterialsTab,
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
    /// No shared stash (`.d2i`) of this name.
    #[error("no shared stash {}/{}", .0.folder, .0.name)]
    StashNotFound(OwnerId),
    /// The destination does not exist in this kind of save: a grid or a slot of a character
    /// in a shared stash, a tab of a shared stash in a character.
    #[error("the save has no such place: {0:?}")]
    TargetNotInSave(Target),
    /// The shared stash has no normal tab of this number.
    #[error("the shared stash has no tab {0}")]
    NoSuchTab(u32),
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
    /// The item is no longer the one that was seen: its bytes changed (`content_hash`).
    #[error("the item {} changed since it was seen", .0.number)]
    ItemChanged(ItemId),
    /// The item cannot be cut out of its source or grafted into its destination.
    #[error("the item cannot be grafted")]
    Graft(#[source] GraftError),
    /// A rewritten file does not read back with the expected items; nothing was written.
    #[error("{} does not read back as expected once rewritten", file.display())]
    RewriteCheckFailed {
        /// The save file.
        file: PathBuf,
    },
    /// The move takes an item from or to a shared stash, whose writing does not exist yet.
    #[error("a move from or to a shared stash cannot be written yet")]
    StashNotWritable,
    /// The files could not be rewritten.
    #[error("the saves could not be rewritten")]
    Rewrite(#[from] RewriteError),
}

/// The item move: the saves are read through the store `store` and rewritten through
/// `rewriter`, refused while the game seen by `game` runs; `library` is invalidated once the
/// saves were rewritten.
pub struct MoveService<S, G, R, L> {
    store: S,
    game: G,
    rewriter: R,
    library: L,
}

impl<S: SaveStore, G: GameProbe, R, L> MoveService<S, G, R, L> {
    /// The item move of the saves of `store`.
    pub fn new(store: S, game: G, rewriter: R, library: L) -> Self {
        MoveService {
            store,
            game,
            rewriter,
            library,
        }
    }

    /// Whether `item` can move to `destination` in the saves folder `saves_dir`, and with which
    /// warnings; nothing is written.
    pub fn preview(
        &self,
        saves_dir: &Path,
        item: &ItemId,
        destination: &Destination,
    ) -> Result<MovePreview, ItemMoveError> {
        self.plan(saves_dir, item, destination)
            .map(|plan| plan.preview)
    }

    /// The checks of a move of `item` to `destination`, and what its execution needs.
    fn plan(
        &self,
        saves_dir: &Path,
        item: &ItemId,
        destination: &Destination,
    ) -> Result<Plan, ItemMoveError> {
        if self.game.is_running() {
            return Err(ItemMoveError::GameRunning);
        }
        let source_file = self.save_file(saves_dir, &item.owner)?;
        let (source_bytes, source) = self.read(&source_file)?;
        let (source_list, moved, version) = source.item(item)?;
        let destination_file = self.save_file(saves_dir, &destination.owner)?;
        let (destination_bytes, receiver) = if destination_file == source_file {
            // inside its file, the item leaves its own cells and slot
            let mut receiver = source;
            receiver.remove(&moved.byte_range);
            (None, receiver)
        } else {
            let (bytes, receiver) = self.read(&destination_file)?;
            (Some(bytes), receiver)
        };
        let tables = CodecTables::game();
        let same_version = |destination| {
            if destination == version {
                Ok(())
            } else {
                Err(ItemMoveError::VersionMismatch {
                    source_version: version,
                    destination,
                })
            }
        };
        let (placement, warnings, destination_list) = match (&receiver, destination.target) {
            (Save::Character(receiver), Target::Grid { page, cell }) => {
                same_version(receiver.version)?;
                (
                    place_in_grid(tables, receiver, &moved, page, cell)?,
                    Vec::new(),
                    Some(ListKind::Character),
                )
            }
            (Save::Character(receiver), Target::Equip { wearer, slot }) => {
                same_version(receiver.version)?;
                (
                    Placement::Equipped { slot: slot as u8 },
                    check_equip(tables, receiver, &moved, wearer, slot)
                        .map_err(ItemMoveError::Equip)?,
                    Some(worn_list(wearer)),
                )
            }
            (Save::Stash(tabs), Target::StashTab { tab, cell }) => {
                let found = normal_tab(tabs, tab).ok_or(ItemMoveError::NoSuchTab(tab))?;
                same_version(found.version)?;
                (
                    place_in_tab(tables, tabs, &moved, tab, cell)?,
                    Vec::new(),
                    None,
                )
            }
            (_, target) => return Err(ItemMoveError::TargetNotInSave(target)),
        };
        let item_hash = content_hash(&source_bytes[moved.byte_range.clone()]);
        let graft = match (source_list, destination_list) {
            (Some(source_list), Some(destination_list)) => Graft::Characters(CharacterGraft {
                version,
                source: SaveContent {
                    file: source_file,
                    bytes: source_bytes,
                },
                source_list,
                moved: moved.byte_range,
                destination: destination_bytes.map(|bytes| SaveContent {
                    file: destination_file,
                    bytes,
                }),
                destination_list,
            }),
            _ => Graft::Stash,
        };
        Ok(Plan {
            graft,
            preview: MovePreview {
                placement,
                warnings,
                item_hash,
            },
        })
    }

    /// The save of `owner` in the saves folder `saves_dir`: the `.d2s` of a character, or the
    /// shared stash whose file name `owner` gives (`<name>.d2i`).
    fn save_file(&self, saves_dir: &Path, owner: &OwnerId) -> Result<PathBuf, ItemMoveError> {
        let is_stash = eq_ignore_case(extension(&owner.name), STASH_EXTENSION);
        let not_found = || {
            if is_stash {
                ItemMoveError::StashNotFound(owner.clone())
            } else {
                ItemMoveError::CharacterNotFound(owner.clone())
            }
        };
        let folder = resolve_folder(saves_dir, Some(&owner.folder)).map_err(|_| not_found())?;
        let found = if is_stash {
            self.store.list(&folder)?.into_iter().find(|file| {
                eq_ignore_case(&file_name(file), &owner.name) && self.store.is_regular_file(file)
            })
        } else {
            character_files(&self.store, &folder, &owner.name)?
                .into_iter()
                .find(|file| eq_ignore_case(extension(&file_name(file)), "d2s"))
        };
        found.ok_or_else(not_found)
    }

    /// The content of `file` and the save in it, a shared stash for a `.d2i`, a character
    /// otherwise; refused if it or its items cannot all be read.
    fn read(&self, file: &Path) -> Result<(Vec<u8>, Save), ItemMoveError> {
        let unreadable = |error| ItemMoveError::Unreadable {
            file: file.to_path_buf(),
            error,
        };
        let bytes = self.store.read(file)?;
        let (save, error) = if eq_ignore_case(extension(&file_name(file)), STASH_EXTENSION) {
            let tabs = read_d2i(&bytes);
            let error = tabs.iter().find_map(|tab| tab.error.clone());
            (Save::Stash(tabs), error)
        } else {
            let character = read_d2s(&bytes).map_err(unreadable)?;
            let error = character.item_error.clone();
            (Save::Character(Box::new(character)), error)
        };
        match error {
            Some(error) => Err(unreadable(error)),
            None => Ok((bytes, save)),
        }
    }
}

impl<S: SaveStore, G: GameProbe, R: SaveRewriter, L: Invalidate> MoveService<S, G, R, L> {
    /// Moves `item`, seen with the hash `item_hash`, to `destination` in the saves folder
    /// `saves_dir`: the checks of the preview, the graft, the check of the result read again,
    /// then the rewrite of the one or two files, all or nothing, after which the library is
    /// invalidated.
    pub fn execute(
        &self,
        saves_dir: &Path,
        item: &ItemId,
        item_hash: u64,
        destination: &Destination,
    ) -> Result<MovePreview, ItemMoveError> {
        let plan = self.plan(saves_dir, item, destination)?;
        if plan.preview.item_hash != item_hash {
            return Err(ItemMoveError::ItemChanged(item.clone()));
        }
        let Graft::Characters(graft) = &plan.graft else {
            return Err(ItemMoveError::StashNotWritable);
        };
        let rewrites = graft.rewrites(plan.preview.placement)?;
        let rewritten = rewrite_saves(&self.rewriter, &rewrites);
        self.library.invalidate();
        rewritten?;
        Ok(plan.preview)
    }
}

/// A save file and its content.
struct SaveContent {
    file: PathBuf,
    bytes: Vec<u8>,
}

/// A move whose checks passed.
struct Plan {
    /// What its execution changes in the files.
    graft: Graft,
    /// Where the item goes, the warnings and the hash of the item.
    preview: MovePreview,
}

/// What the execution of a move changes in the files.
enum Graft {
    /// A move between the lists of characters.
    Characters(CharacterGraft),
    /// A move from or to a shared stash, not written yet (increment 6b').
    Stash,
}

/// A move between the lists of one or two character files.
struct CharacterGraft {
    /// Version of the source and of the destination files.
    version: u32,
    /// The file the item leaves.
    source: SaveContent,
    /// The list the item leaves.
    source_list: ListKind,
    /// The bytes of the item in the source file.
    moved: Range<usize>,
    /// The file that receives the item, none if it is the source file.
    destination: Option<SaveContent>,
    /// The list that receives the item.
    destination_list: ListKind,
}

impl CharacterGraft {
    /// The new content of the one or two files, the item at `placement`, each checked by
    /// reading it again.
    fn rewrites(&self, placement: Placement) -> Result<Vec<FileRewrite>, ItemMoveError> {
        let source = &self.source.bytes;
        let placed = place_item(&source[self.moved.clone()], self.version, placement)
            .expect("a placement checked by the preview");
        let (from, to) = (
            list_index(self.source_list),
            list_index(self.destination_list),
        );
        let ranges = item_ranges(source);
        let at = ranges[from]
            .iter()
            .position(|range| *range == self.moved)
            .expect("an item of its list");
        let mut source_items = item_bytes(source, &ranges);
        source_items[from].remove(at);
        let cut = || {
            remove_item(source, self.source_list, self.moved.clone()).expect("an item of its list")
        };
        let insert = |into: &[u8]| {
            insert_item(into, self.destination_list, &placed, self.version)
                .map_err(ItemMoveError::Graft)
        };
        let mut rewrites = Vec::new();
        match &self.destination {
            None => {
                let content = if from == to {
                    source_items[from].insert(at, &placed);
                    move_item(source, self.source_list, self.moved.clone(), placement)
                        .expect("a placement checked by the preview")
                } else {
                    source_items[to].push(&placed);
                    insert(&cut())?
                };
                verify_rewrite(&self.source.file, &content, &source_items)?;
                rewrites.push(rewrite(&self.source.file, content));
            }
            Some(destination) => {
                let received = insert(&destination.bytes)?;
                let mut destination_items =
                    item_bytes(&destination.bytes, &item_ranges(&destination.bytes));
                destination_items[to].push(&placed);
                let left = cut();
                verify_rewrite(&self.source.file, &left, &source_items)?;
                verify_rewrite(&destination.file, &received, &destination_items)?;
                rewrites.push(rewrite(&self.source.file, left));
                rewrites.push(rewrite(&destination.file, received));
            }
        }
        Ok(rewrites)
    }
}

/// The rewrite of `file` with `content`.
fn rewrite(file: &Path, content: Vec<u8>) -> FileRewrite {
    FileRewrite {
        file: file.to_path_buf(),
        content,
    }
}

/// The list of the items worn by `wearer`.
fn worn_list(wearer: Wearer) -> ListKind {
    match wearer {
        Wearer::Character => ListKind::Character,
        Wearer::Mercenary => ListKind::Mercenary,
    }
}

/// Place of `list` among the lists of [`item_ranges`].
fn list_index(list: ListKind) -> usize {
    match list {
        ListKind::Character => 0,
        ListKind::Mercenary => 1,
    }
}

/// Where the items of each list of `save` lie, a save already read without error: character,
/// mercenary, corpses, golem.
fn item_ranges(save: &[u8]) -> Vec<Vec<Range<usize>>> {
    lists_of(&read_d2s(save).expect("a save already read"))
}

/// Where the items of each list of `character` lie: character, mercenary, corpses, golem.
fn lists_of(character: &Character) -> Vec<Vec<Range<usize>>> {
    [
        &character.items,
        &character.merc_items,
        &character.corpse_items,
        &character.golem_items,
    ]
    .iter()
    .map(|items| items.iter().map(|item| item.byte_range.clone()).collect())
    .collect()
}

/// The bytes of `save` at each range of `ranges`, list by list.
fn item_bytes<'a>(save: &'a [u8], ranges: &[Vec<Range<usize>>]) -> Vec<Vec<&'a [u8]>> {
    ranges
        .iter()
        .map(|list| list.iter().map(|range| &save[range.clone()]).collect())
        .collect()
}

/// Refuses `rewritten`, the new content of `file`, unless it reads back entirely and its item
/// lists (character, mercenary, corpses, golem) hold exactly the items `expected`.
fn verify_rewrite(
    file: &Path,
    rewritten: &[u8],
    expected: &[Vec<&[u8]>],
) -> Result<(), ItemMoveError> {
    match read_d2s(rewritten) {
        Ok(character)
            if character.item_error.is_none()
                && item_bytes(rewritten, &lists_of(&character)) == expected =>
        {
            Ok(())
        }
        _ => Err(ItemMoveError::RewriteCheckFailed {
            file: file.to_path_buf(),
        }),
    }
}

/// Extension of a shared stash.
const STASH_EXTENSION: &str = "d2i";

/// A save read from its file, without reading error.
enum Save {
    /// A character (`.d2s`).
    Character(Box<Character>),
    /// The tabs of a shared stash (`.d2i`).
    Stash(Vec<StashTab>),
}

impl Save {
    /// The item `item` of the save, numbered as the scan numbers them, its list for an item
    /// of a character (none for a shared stash) and the version of its file or tab; refused
    /// if it lies where it cannot be moved from.
    fn item(&self, item: &ItemId) -> Result<(Option<ListKind>, Item, u32), ItemMoveError> {
        match self {
            Save::Character(character) => source_item(character, item)
                .map(|(list, found)| (Some(list), found, character.version)),
            Save::Stash(tabs) => {
                stash_item(tabs, item).map(|(version, found)| (None, found, version))
            }
        }
    }

    /// Removes the item whose bytes are `range` from the save.
    fn remove(&mut self, range: &Range<usize>) {
        let other = |item: &Item| item.byte_range != *range;
        match self {
            Save::Character(character) => {
                character.items.retain(other);
                character.merc_items.retain(other);
            }
            Save::Stash(tabs) => tabs.iter_mut().for_each(|tab| tab.items.retain(other)),
        }
    }
}

/// The item `item` of the shared stash read as `tabs` and the version of its tab, numbered as
/// the scan numbers them: the items of the normal tabs and the stacks of the materials tab,
/// in the order of the file; a stack is refused.
fn stash_item(tabs: &[StashTab], item: &ItemId) -> Result<(u32, Item), ItemMoveError> {
    let mut number = item.number;
    let numbered = tabs
        .iter()
        .filter(|tab| matches!(tab.kind, TabKind::Normal | TabKind::Materials));
    for tab in numbered {
        let Some(found) = tab.items.get(number) else {
            number -= tab.items.len();
            continue;
        };
        if tab.kind == TabKind::Materials {
            return Err(ItemMoveError::SourceNotAllowed(RefusedSource::MaterialsTab));
        }
        return Ok((tab.version, found.clone()));
    }
    Err(ItemMoveError::ItemNotFound(item.clone()))
}

/// The normal tab `number` (from 1, among the normal tabs) of the shared stash read as `tabs`.
fn normal_tab(tabs: &[StashTab], number: u32) -> Option<&StashTab> {
    usize::try_from(number)
        .ok()
        .and_then(|number| number.checked_sub(1))
        .and_then(|index| {
            tabs.iter()
                .filter(|tab| tab.kind == TabKind::Normal)
                .nth(index)
        })
}

/// The item `item` of `character` and its list, numbered as the scan numbers them, refused if
/// it lies where it cannot be moved from.
fn source_item(character: &Character, item: &ItemId) -> Result<(ListKind, Item), ItemMoveError> {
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
        return Ok((list, found.clone()));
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
    place(tables, &occupancy, item, page, cell)
}

/// Where `item` goes in the normal tab `tab` of the shared stash read as `tabs`, a tab that
/// exists: on `cell`, or on the first free cell.
fn place_in_tab(
    tables: &CodecTables,
    tabs: &[StashTab],
    item: &Item,
    tab: u32,
    cell: Option<Cell>,
) -> Result<Placement, ItemMoveError> {
    let occupancy = stash_occupancy(tables, tabs, Location::StashTab(tab)).expect("a normal tab");
    place(tables, &occupancy, item, StoragePage::Stash, cell)
}

/// Where `item` goes in the grid of `occupancy`, stored in `page`: on `cell`, or on the first
/// free cell.
fn place(
    tables: &CodecTables,
    occupancy: &Occupancy,
    item: &Item,
    page: StoragePage,
    cell: Option<Cell>,
) -> Result<Placement, ItemMoveError> {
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
mod tests;
