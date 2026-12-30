//! Use case "move an item" between the character files (`.d2s`) and the tabs of the shared
//! stashes (`.d2i`): the preview, which says whether the move is possible and with which
//! warnings, without writing anything, and the execution, which grafts the bytes of the item,
//! checks the result by reading it again (tab by tab for a shared stash) and rewrites the
//! files, all or nothing. Refused while the game runs, with no way to force it, between two
//! game modes (kind of game, softcore or hardcore) and from or to a dead hardcore character,
//! checked as soon as both saves are read.

use std::ops::Range;
use std::path::{Path, PathBuf};

use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::game_mode::{GameMode, is_classic};
use d2r_core::move_buffer::ItemList as BufferList;
use d2r_core::move_buffer::content_hash;
use d2r_core::placement::equipment::{
    EquipRefusal, EquipWarning, Slot, Wearer, check_equip, first_free_slot,
};
use d2r_core::placement::limited_charms::inventory_already_holds;
use d2r_core::placement::occupancy::{
    Occupancy, character_occupancy, has_cube, is_cube, item_size, stash_occupancy,
};
use d2r_core::placement::{Cell, Refusal, check_cell, first_free_cell};
use d2r_core::scan_labels::Location;
use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind;
use d2r_save::character::{Character, read_d2s};
use d2r_save::error::ReadError;
use d2r_save::graft::{GraftError, ListKind, insert_item, move_item, remove_item};
use d2r_save::item::{Item, Mode};
use d2r_save::item_position::{Placement, StoragePage, place_item};
use d2r_save::stash::{StashTab, TabKind, read_d2i};
use d2r_save::stash_graft::{self, StashGraftError};
use thiserror::Error;

use crate::game_process::GameProbe;
use crate::item_move::move_log;
use crate::item_move::save_items::{OwnerFileError, is_stash, movable, owner_file};
use crate::item_move::save_rewrite::{FileRewrite, RewriteError, rewrite_saves};
use crate::save_files::file_name;
use crate::save_store::{SaveRewriter, SaveStore, SaveStoreError};
use crate::scan::item_id::{ItemId, OwnerId};
use crate::scan::item_key::ItemKey;
use crate::scan::library::Invalidate;
use crate::scan::numbered_items::{Origin, character_items, stash_items};
use crate::scan::{MiscItems, is_ignored};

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
    /// The first free slot of the character or of its mercenary that takes the item by every
    /// rule of the equipment, in the order of the slot numbers (`first_free_slot`).
    FreeSlot {
        /// Who wears the item.
        wearer: Wearer,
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
    /// The new position of the item, a hand of the character being that of a tab of the game.
    pub placement: Placement,
    /// Warnings of an equipment (class, level, strength, dexterity), in this order.
    pub warnings: Vec<EquipWarning>,
    /// Hash of the bytes of the item, its position left out (`move_buffer::content_hash`):
    /// the execution refuses the move if the item no longer has it.
    pub item_hash: u64,
}

/// A move of a series to one owner: the item, named by its number (`ItemId`) or by its key
/// (`ItemKey`), and where it goes in the save of that owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeriesMove<I = ItemId> {
    /// The item to move.
    pub item: I,
    /// Where it goes.
    pub target: Target,
}

/// The preview of each move of a series, in the order of the series: where the item would go
/// and its warnings, or why it is refused.
pub type SeriesPreview = Vec<Result<MovePreview, ItemMoveError>>;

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
    /// The character has no item of this number, or the scan ignores it.
    #[error("no item {} for the character", .0.number)]
    ItemNotFound(ItemId),
    /// The key names no item of the saves scanned.
    #[error("no item {0} in the saves scanned")]
    UnknownItem(ItemKey),
    /// The item lies where it cannot be moved from.
    #[error("the item cannot be moved from where it lies: {0:?}")]
    SourceNotAllowed(RefusedSource),
    /// The origin and the destination saves are of different game modes: the game keeps the
    /// saves of each mode apart. Each mode is none for a character whose game version is no
    /// kind of game.
    #[error(
        "the origin is of the game mode {}, the destination of the game mode {}",
        mode_name(*.origin),
        mode_name(*.destination)
    )]
    DifferentGameMode {
        /// Mode of the origin save.
        origin: Option<GameMode>,
        /// Mode of the destination save.
        destination: Option<GameMode>,
    },
    /// The character is a dead hardcore character: no item leaves or enters its save.
    #[error("{}/{} is a dead hardcore character", .0.folder, .0.name)]
    DeadHardcoreCharacter(OwnerId),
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
    /// The item is a Horadric Cube and the destination is another owner: a cube moves only
    /// between the inventory and the personal stash of its character.
    #[error("the Horadric Cube cannot leave its character")]
    CubeLeavesCharacter,
    /// The item is hidden by the settings (a miscellaneous item while they hide them) and the
    /// destination is a shared stash, where its hidden items are not shown.
    #[error("a hidden item cannot go to a shared stash")]
    HiddenItemToSharedStash,
    /// The item is compact (without game identifier) and the destination is another save: a
    /// compact item moves only inside its own file.
    #[error("a compact item cannot leave its save")]
    CompactItemStaysInFile,
    /// The item is a Horadric Cube and the destination is the cube.
    #[error("the Horadric Cube cannot go into itself")]
    CubeIntoItself,
    /// The destination is the cube of a character that has no cube in its inventory nor in
    /// its personal stash.
    #[error("the character has no Horadric Cube")]
    NoCube,
    /// The item is a unique of which an inventory holds one per `carry1` group of
    /// `uniqueitems.txt` (Gheed's Fortune, Annihilus, Hellfire Torch, the sunder charms), and
    /// the inventory of the destination already holds one of its group: the row of that held
    /// unique in `uniqueitems.txt` of the kind of game of the save.
    #[error("the inventory already holds the unique charm {0}")]
    UniqueCharmAlreadyInInventory(u16, GameKind),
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
    /// The item cannot be cut out of its tab or grafted into its tab of a shared stash.
    #[error("the item cannot be grafted in the shared stash")]
    StashGraft(#[source] StashGraftError),
    /// A rewritten file does not read back with the expected items; nothing was written.
    #[error("{} does not read back as expected once rewritten", file.display())]
    RewriteCheckFailed {
        /// The save file.
        file: PathBuf,
    },
    /// The files could not be rewritten.
    #[error("the saves could not be rewritten")]
    Rewrite(#[from] RewriteError),
}

/// `mode` in English, for the logs, `unknown` for none.
fn mode_name(mode: Option<GameMode>) -> String {
    mode.map_or_else(|| "unknown".to_owned(), |mode| mode.to_string())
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
        misc_items: MiscItems,
        item: &ItemId,
        destination: &Destination,
    ) -> Result<MovePreview, ItemMoveError> {
        self.plan(saves_dir, misc_items, item, destination)
            .map(|plan| plan.preview)
    }

    /// The preview of `series_move` to the save `receiver`, read from `destination_file` and
    /// changed by the moves of the series before it, and that save once the item is placed.
    fn preview_after(
        &self,
        saves_dir: &Path,
        misc_items: MiscItems,
        series_move: &SeriesMove,
        destination_file: &Path,
        receiver: &Save,
    ) -> Result<(MovePreview, Save), ItemMoveError> {
        let source_file = self.save_file(saves_dir, &series_move.item.owner)?;
        let (source_bytes, source) = self.read(&source_file, &series_move.item.owner)?;
        check_modes((&source_file, &source), (destination_file, receiver))?;
        let kind = save_kind((&source_file, &source));
        check_alive(&series_move.item.owner, &source)?;
        let Found {
            item: moved,
            version,
            ..
        } = source.item(&series_move.item)?;
        check_listed(kind, &moved, &series_move.item)?;
        let same_save = source_file == destination_file;
        check_cube(&moved, same_save, series_move.target)?;
        check_compact(&moved, same_save)?;
        check_hidden(kind, &moved, misc_items, destination_file)?;
        let mut after = receiver.clone();
        if same_save {
            // inside its file, the item leaves its own cells and slot
            after.remove(&moved.byte_range);
        }
        let (placement, warnings, receiving) =
            check_target(kind, &after, &moved, version, series_move.target)?;
        let item_hash = content_hash(&source_bytes[moved.byte_range.clone()]);
        after.place(moved, placement, receiving);
        let preview = MovePreview {
            placement,
            warnings,
            item_hash,
        };
        Ok((preview, after))
    }

    /// The checks of a move of `item` to `destination`, and what its execution needs.
    fn plan(
        &self,
        saves_dir: &Path,
        misc_items: MiscItems,
        item: &ItemId,
        destination: &Destination,
    ) -> Result<Plan, ItemMoveError> {
        if self.game.is_running() {
            return Err(ItemMoveError::GameRunning);
        }
        let source_file = self.save_file(saves_dir, &item.owner)?;
        let (source_bytes, source) = self.read(&source_file, &item.owner)?;
        let destination_file = self.save_file(saves_dir, &destination.owner)?;
        let same_save = destination_file == source_file;
        let other_save = if same_save {
            None
        } else {
            Some(self.read(&destination_file, &destination.owner)?)
        };
        let destination_save = other_save.as_ref().map_or(&source, |(_, save)| save);
        check_modes(
            (&source_file, &source),
            (&destination_file, destination_save),
        )?;
        let kind = save_kind((&source_file, &source));
        check_alive(&item.owner, &source)?;
        check_alive(&destination.owner, destination_save)?;
        let Found {
            list: source_list,
            item: moved,
            version,
            origin,
        } = source.item(item)?;
        check_listed(kind, &moved, item)?;
        check_cube(&moved, same_save, destination.target)?;
        check_compact(&moved, same_save)?;
        check_hidden(kind, &moved, misc_items, &destination_file)?;
        let (destination_bytes, receiver) = match other_save {
            Some((bytes, receiver)) => (Some(bytes), receiver),
            None => {
                // inside its file, the item leaves its own cells and slot
                let mut receiver = source;
                receiver.remove(&moved.byte_range);
                (None, receiver)
            }
        };
        let (placement, warnings, receiving) =
            check_target(kind, &receiver, &moved, version, destination.target)?;
        let item_hash = content_hash(&source_bytes[moved.byte_range.clone()]);
        let graft = MoveGraft {
            version,
            placement: placement_in_file(&receiver, receiving, placement),
            source: SaveContent {
                file: source_file,
                bytes: source_bytes,
            },
            from: source_list,
            moved: moved.byte_range.clone(),
            destination: destination_bytes.map(|bytes| SaveContent {
                file: destination_file,
                bytes,
            }),
            to: receiving,
        };
        Ok(Plan {
            graft,
            moved: (kind, moved, origin),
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
        owner_file(&self.store, saves_dir, owner).map_err(|error| match error {
            OwnerFileError::CharacterNotFound(owner) => ItemMoveError::CharacterNotFound(owner),
            OwnerFileError::StashNotFound(owner) => ItemMoveError::StashNotFound(owner),
            OwnerFileError::Store(error) => ItemMoveError::Store(error),
        })
    }

    /// The content of `file`, the save of `owner`, and the save in it, a shared stash for a
    /// `.d2i`, a character otherwise; refused if it or its items cannot all be read, and a
    /// Classic character, which the application does not support, is not found.
    fn read(&self, file: &Path, owner: &OwnerId) -> Result<(Vec<u8>, Save), ItemMoveError> {
        let unreadable = |error| ItemMoveError::Unreadable {
            file: file.to_path_buf(),
            error,
        };
        let bytes = self.store.read(file)?;
        let (save, error) = if is_stash(&file_name(file)) {
            let tabs = read_d2i(&bytes);
            let error = tabs.iter().find_map(|tab| tab.error.clone());
            (Save::Stash(tabs), error)
        } else {
            let character = read_d2s(&bytes).map_err(unreadable)?;
            if is_classic(character.game_version) {
                return Err(ItemMoveError::CharacterNotFound(owner.clone()));
            }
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
    /// invalidated. Each item moved, and each move refused, is logged.
    pub fn execute(
        &self,
        saves_dir: &Path,
        misc_items: MiscItems,
        item: &ItemId,
        item_hash: u64,
        destination: &Destination,
    ) -> Result<MovePreview, ItemMoveError> {
        self.move_item(saves_dir, misc_items, item, item_hash, destination)
            .inspect_err(|error| move_log::refused(item, destination, error))
    }

    /// The move of [`MoveService::execute`], the item moved logged.
    fn move_item(
        &self,
        saves_dir: &Path,
        misc_items: MiscItems,
        item: &ItemId,
        item_hash: u64,
        destination: &Destination,
    ) -> Result<MovePreview, ItemMoveError> {
        let plan = self.plan(saves_dir, misc_items, item, destination)?;
        if plan.preview.item_hash != item_hash {
            return Err(ItemMoveError::ItemChanged(item.clone()));
        }
        let rewrites = plan.graft.rewrites()?;
        let rewritten = rewrite_saves(&self.rewriter, &rewrites);
        self.library.invalidate();
        rewritten?;
        let (kind, moved, origin) = &plan.moved;
        move_log::moved(
            *kind,
            moved,
            (&item.owner, *origin),
            destination,
            plan.preview.placement,
        );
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
    graft: MoveGraft,
    /// The kind of game of its save, the item moved, and the list it leaves.
    moved: (GameKind, Item, Origin),
    /// Where the item goes, the warnings and the hash of the item.
    preview: MovePreview,
}

/// An item list of a save: a list of a character, or a tab of a shared stash.
#[derive(Clone, Copy)]
enum ItemList {
    /// A list of a character (`.d2s`).
    Character(ListKind),
    /// The tab of this index (from 0, all the tabs counted) of a shared stash (`.d2i`).
    Tab(usize),
}

impl ItemList {
    /// Place of the list among the lists of its file, as [`ItemList::ranges`] gives them.
    fn index(self) -> usize {
        match self {
            ItemList::Character(ListKind::Character) => 0,
            ItemList::Character(ListKind::Mercenary) => 1,
            ItemList::Tab(index) => index,
        }
    }

    /// Where the items of each list of `save`, a save already read without error and of the
    /// kind of this list, lie.
    fn ranges(self, save: &[u8]) -> Vec<Vec<Range<usize>>> {
        match self {
            ItemList::Character(_) => lists_of(&read_d2s(save).expect("a save already read")),
            ItemList::Tab(_) => tabs_of(&read_d2i(save)),
        }
    }

    /// `save` without its item of this list whose bytes are `item`.
    fn cut(self, save: &[u8], item: Range<usize>) -> Vec<u8> {
        match self {
            ItemList::Character(list) => {
                remove_item(save, list, item).expect("an item of its list")
            }
            ItemList::Tab(tab) => {
                stash_graft::remove_item(save, tab, item).expect("an item of its tab")
            }
        }
    }

    /// Refuses `rewritten`, the new content of `file`, unless its lists hold exactly the
    /// items `expected`.
    fn verify(
        self,
        file: &Path,
        rewritten: &[u8],
        expected: &[Vec<&[u8]>],
    ) -> Result<(), ItemMoveError> {
        match self {
            ItemList::Character(_) => verify_rewrite(file, rewritten, expected),
            ItemList::Tab(_) => verify_stash_rewrite(file, rewritten, expected),
        }
    }
}

/// The list that receives the item, and its cell in a tab of a shared stash.
#[derive(Clone, Copy)]
enum Receiving {
    /// A list of a character.
    List(ListKind),
    /// The tab of this index (from 0, all the tabs counted), on column `x` and row `y`.
    Tab {
        /// Index of the tab.
        index: usize,
        /// Column of the item.
        x: u8,
        /// Row of the item.
        y: u8,
    },
}

impl Receiving {
    /// The list.
    fn list(self) -> ItemList {
        match self {
            Receiving::List(list) => ItemList::Character(list),
            Receiving::Tab { index, .. } => ItemList::Tab(index),
        }
    }

    /// `save` with `placed`, the bytes of an item of a file of `version`, added at the end of
    /// the list.
    fn insert(self, save: &[u8], placed: &[u8], version: u32) -> Result<Vec<u8>, ItemMoveError> {
        match self {
            Receiving::List(list) => {
                insert_item(save, list, placed, version).map_err(ItemMoveError::Graft)
            }
            Receiving::Tab { index, .. } => stash_graft::insert_item(save, index, placed, version)
                .map_err(ItemMoveError::StashGraft),
        }
    }

    /// `save` with its item of this list whose bytes are `item` moved in place to
    /// `placement`.
    fn move_in_place(self, save: &[u8], item: Range<usize>, placement: Placement) -> Vec<u8> {
        let checked = "a placement checked by the preview";
        match self {
            Receiving::List(list) => move_item(save, list, item, placement).expect(checked),
            Receiving::Tab { index, x, y } => {
                stash_graft::move_item(save, index, item, index, x, y).expect(checked)
            }
        }
    }
}

/// A move between the lists of one or two save files.
struct MoveGraft {
    /// Version of the source and of the destination files.
    version: u32,
    /// The position to write, its slot being that of the file ([`placement_in_file`]).
    placement: Placement,
    /// The file the item leaves.
    source: SaveContent,
    /// The list the item leaves.
    from: ItemList,
    /// The bytes of the item in the source file.
    moved: Range<usize>,
    /// The file that receives the item, none if it is the source file.
    destination: Option<SaveContent>,
    /// The list that receives the item.
    to: Receiving,
}

impl MoveGraft {
    /// The new content of the one or two files, the item at its new position, each checked by
    /// reading it again.
    fn rewrites(&self) -> Result<Vec<FileRewrite>, ItemMoveError> {
        let source = &self.source.bytes;
        let placement = self.placement;
        let placed = place_item(&source[self.moved.clone()], self.version, placement)
            .expect("a placement checked by the preview");
        let (from, to) = (self.from.index(), self.to.list().index());
        let ranges = self.from.ranges(source);
        let at = ranges[from]
            .iter()
            .position(|range| *range == self.moved)
            .expect("an item of its list");
        let mut source_items = item_bytes(source, &ranges);
        source_items[from].remove(at);
        let cut = || self.from.cut(source, self.moved.clone());
        let insert = |into: &[u8]| self.to.insert(into, &placed, self.version);
        let mut rewrites = Vec::new();
        match &self.destination {
            None => {
                let content = if from == to {
                    source_items[from].insert(at, &placed);
                    self.to.move_in_place(source, self.moved.clone(), placement)
                } else {
                    source_items[to].push(&placed);
                    insert(&cut())?
                };
                self.from
                    .verify(&self.source.file, &content, &source_items)?;
                rewrites.push(rewrite(&self.source.file, content));
            }
            Some(destination) => {
                let received = insert(&destination.bytes)?;
                let to_list = self.to.list();
                let mut destination_items =
                    item_bytes(&destination.bytes, &to_list.ranges(&destination.bytes));
                destination_items[to].push(&placed);
                let left = cut();
                self.from.verify(&self.source.file, &left, &source_items)?;
                to_list.verify(&destination.file, &received, &destination_items)?;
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

/// Where the items of each tab of `tabs` lie, all the tabs counted.
fn tabs_of(tabs: &[StashTab]) -> Vec<Vec<Range<usize>>> {
    tabs.iter()
        .map(|tab| {
            tab.items
                .iter()
                .map(|item| item.byte_range.clone())
                .collect()
        })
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
        _ => Err(rewrite_check_failed(file)),
    }
}

/// Refuses `rewritten`, the new content of the shared stash `file`, unless each of its tabs
/// reads back without error and holds exactly the items `expected` of that tab, all the tabs
/// counted.
fn verify_stash_rewrite(
    file: &Path,
    rewritten: &[u8],
    expected: &[Vec<&[u8]>],
) -> Result<(), ItemMoveError> {
    let tabs = read_d2i(rewritten);
    if tabs.iter().all(|tab| tab.error.is_none())
        && item_bytes(rewritten, &tabs_of(&tabs)) == expected
    {
        Ok(())
    } else {
        Err(rewrite_check_failed(file))
    }
}

/// The refusal of the new content of `file`.
fn rewrite_check_failed(file: &Path) -> ItemMoveError {
    ItemMoveError::RewriteCheckFailed {
        file: file.to_path_buf(),
    }
}

/// A save read from its file, without reading error.
#[derive(Clone)]
enum Save {
    /// A character (`.d2s`).
    Character(Box<Character>),
    /// The tabs of a shared stash (`.d2i`).
    Stash(Vec<StashTab>),
}

impl Save {
    /// The item `item` of the save, numbered as the scan numbers them, its list and the
    /// version of its file or tab; refused if it lies where it cannot be moved from.
    fn item(&self, item: &ItemId) -> Result<Found, ItemMoveError> {
        let numbered = match self {
            Save::Character(character) => character_items(character),
            Save::Stash(tabs) => stash_items(tabs),
        };
        let found = numbered
            .get(item.number)
            .ok_or_else(|| ItemMoveError::ItemNotFound(item.clone()))?;
        movable(found).map_err(ItemMoveError::SourceNotAllowed)?;
        let list = match found.origin.list().expect("a movable item lies in a list") {
            BufferList::Character => ItemList::Character(ListKind::Character),
            BufferList::Mercenary => ItemList::Character(ListKind::Mercenary),
            BufferList::StashTab(index) => ItemList::Tab(index),
        };
        let version = match self {
            Save::Character(character) => character.version,
            Save::Stash(tabs) => tabs[list.index()].version,
        };
        Ok(Found {
            list,
            item: found.item.clone(),
            version,
            origin: found.origin,
        })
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

    /// Adds `item` at `placement`, in the list `receiving` of the save, as the move would put
    /// it there; its bytes are no longer those of a file, so that no item of the series
    /// removes it.
    fn place(&mut self, mut item: Item, placement: Placement, receiving: Receiving) {
        item.byte_range = 0..0;
        match placement {
            Placement::Stored { page, x, y } => {
                item.mode = Mode::Stored;
                item.page = Some(match page {
                    StoragePage::Inventory => 0,
                    StoragePage::Cube => 3,
                    StoragePage::Stash => 4,
                });
                item.x = u16::from(x);
                item.y = u16::from(y);
            }
            Placement::Equipped { slot } => {
                item.mode = Mode::Equipped;
                item.body_location = slot;
            }
        }
        let list = match (self, receiving.list()) {
            (Save::Character(character), ItemList::Character(ListKind::Mercenary)) => {
                &mut character.merc_items
            }
            (Save::Character(character), _) => &mut character.items,
            (Save::Stash(tabs), list) => &mut tabs[list.index()].items,
        };
        list.push(item);
    }
}

/// An item found in a save, where it can be moved from.
struct Found {
    /// Its list.
    list: ItemList,
    /// The item.
    item: Item,
    /// Version of its file or tab.
    version: u32,
    /// The list the scan numbers it in.
    origin: Origin,
}

/// Refuses a move from `origin` to `destination`, each a save file and the save read from it,
/// unless both are of the same game mode.
fn check_modes(origin: (&Path, &Save), destination: (&Path, &Save)) -> Result<(), ItemMoveError> {
    let (origin, destination) = (save_mode(origin), save_mode(destination));
    if origin == destination {
        Ok(())
    } else {
        Err(ItemMoveError::DifferentGameMode {
            origin,
            destination,
        })
    }
}

/// Game mode of `save`, read from `file`: of a character, its game version and its hardcore
/// flag, none when the version is no kind of game; of a shared stash, its file name.
fn save_mode((file, save): (&Path, &Save)) -> Option<GameMode> {
    match save {
        Save::Character(character) => {
            GameMode::of_character(character.game_version, character.hardcore)
        }
        Save::Stash(_) => Some(GameMode::of_shared_stash(&file_name(file))),
    }
}

/// The kind of game whose tables describe `save`, read from `file`: of a character, its game
/// version ([`GameKind::describing`]); of a shared stash, its file name.
fn save_kind((file, save): (&Path, &Save)) -> GameKind {
    match save {
        Save::Character(character) => GameKind::describing(character.game_version),
        Save::Stash(_) => GameMode::of_shared_stash(&file_name(file)).game_kind,
    }
}

/// Refuses a move from or to `save`, the save of `owner`, if it is a dead hardcore character.
fn check_alive(owner: &OwnerId, save: &Save) -> Result<(), ItemMoveError> {
    match save {
        Save::Character(character) if character.hardcore && character.dead => {
            Err(ItemMoveError::DeadHardcoreCharacter(owner.clone()))
        }
        _ => Ok(()),
    }
}

/// Refuses to move `moved`, the item `item` of a save of the kind of game `kind`, if the scan
/// ignores it ([`is_ignored`]): it does not list it, so it is not found.
fn check_listed(kind: GameKind, moved: &Item, item: &ItemId) -> Result<(), ItemMoveError> {
    if is_ignored(kind, moved) {
        Err(ItemMoveError::ItemNotFound(item.clone()))
    } else {
        Ok(())
    }
}

/// Refuses to move `moved`, if it is a Horadric Cube, out of its save (`same_save` false) or
/// into the cube: the cube moves only between the inventory and the personal stash of its
/// character.
fn check_cube(moved: &Item, same_save: bool, target: Target) -> Result<(), ItemMoveError> {
    if !is_cube(moved) {
        Ok(())
    } else if !same_save {
        Err(ItemMoveError::CubeLeavesCharacter)
    } else if let Target::Grid {
        page: StoragePage::Cube,
        ..
    } = target
    {
        Err(ItemMoveError::CubeIntoItself)
    } else {
        Ok(())
    }
}

/// Refuses to move `moved` out of its save (`same_save` false) if it is a compact item
/// (without game identifier): it moves only inside its own file.
fn check_compact(moved: &Item, same_save: bool) -> Result<(), ItemMoveError> {
    if moved.identifier.is_none() && !same_save {
        Err(ItemMoveError::CompactItemStaysInFile)
    } else {
        Ok(())
    }
}

/// Refuses to move `moved`, an item of a save of the kind of game `kind`, to the save
/// `destination_file` if it is a shared stash and `misc_items` hide the item: the hidden items
/// of a shared stash are not shown.
fn check_hidden(
    kind: GameKind,
    moved: &Item,
    misc_items: MiscItems,
    destination_file: &Path,
) -> Result<(), ItemMoveError> {
    if misc_items.hides(kind, &moved.code) && is_stash(&file_name(destination_file)) {
        Err(ItemMoveError::HiddenItemToSharedStash)
    } else {
        Ok(())
    }
}

/// Where `moved`, an item of a file of `version`, goes at `target` of `receiver`, the warnings
/// of its equipment and the list that receives it, read in the tables of the kind of game
/// `kind`; refused if `receiver` does not take it there.
fn check_target(
    kind: GameKind,
    receiver: &Save,
    moved: &Item,
    version: u32,
    target: Target,
) -> Result<(Placement, Vec<EquipWarning>, Receiving), ItemMoveError> {
    let tables = CodecTables::game(kind);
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
    match (receiver, target) {
        (Save::Character(receiver), Target::Grid { page, cell }) => {
            same_version(receiver.version)?;
            let (x, y) = place_in_grid(kind, receiver, moved, page, cell)?;
            Ok((
                Placement::Stored { page, x, y },
                Vec::new(),
                Receiving::List(ListKind::Character),
            ))
        }
        (Save::Character(receiver), Target::Equip { wearer, slot }) => {
            same_version(receiver.version)?;
            let required_level = required_level(kind, moved);
            let warnings = check_equip(kind, receiver, moved, required_level, wearer, slot)
                .map_err(ItemMoveError::Equip)?;
            Ok(equipped(wearer, slot, warnings))
        }
        (Save::Character(receiver), Target::FreeSlot { wearer }) => {
            same_version(receiver.version)?;
            let required_level = required_level(kind, moved);
            let (slot, warnings) = first_free_slot(kind, receiver, moved, required_level, wearer)
                .map_err(ItemMoveError::Equip)?;
            Ok(equipped(wearer, slot, warnings))
        }
        (Save::Stash(tabs), Target::StashTab { tab, cell }) => {
            let found = normal_tab(tabs, tab).ok_or(ItemMoveError::NoSuchTab(tab))?;
            same_version(found.version)?;
            let index = found.index;
            let (x, y) = place_in_tab(tables, tabs, moved, tab, cell)?;
            let page = StoragePage::Stash;
            Ok((
                Placement::Stored { page, x, y },
                Vec::new(),
                Receiving::Tab { index, x, y },
            ))
        }
        (_, target) => Err(ItemMoveError::TargetNotInSave(target)),
    }
}

/// An item worn by `wearer` on `slot`, with `warnings`, and the list that receives it.
fn equipped(
    wearer: Wearer,
    slot: Slot,
    warnings: Vec<EquipWarning>,
) -> (Placement, Vec<EquipWarning>, Receiving) {
    (
        Placement::Equipped { slot: slot as u8 },
        warnings,
        Receiving::List(worn_list(wearer)),
    )
}

/// The position that the file of `receiver` takes for `placement` in its list `receiving`: the
/// checks and the answers number the hands of a character by tab of the game, its file by the set
/// that was in hand. This is the only place where a move changes one into the other.
fn placement_in_file(receiver: &Save, receiving: Receiving, placement: Placement) -> Placement {
    match (receiver, receiving) {
        (Save::Character(character), Receiving::List(ListKind::Character)) => {
            placement.in_file(character.weapon_set_in_hand)
        }
        _ => placement,
    }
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

/// The complete level `item` requires (`DescribedItem.level_req`) in the tables of the kind of
/// game `kind`, none without requirement.
fn required_level(kind: GameKind, item: &Item) -> Option<u32> {
    ItemDescriber::game(kind)
        .item_required_level(item)
        .map(i32::unsigned_abs)
}

/// The location of the grid `page` of a character.
pub(crate) fn grid_location(page: StoragePage) -> Location {
    match page {
        StoragePage::Inventory => Location::Inventory,
        StoragePage::Cube => Location::Cube,
        StoragePage::Stash => Location::Stash,
    }
}

/// Column and row where `item` goes in the grid `page` of `receiver`: on `cell`, or on the
/// first free cell, read in the tables of the kind of game `kind`.
fn place_in_grid(
    kind: GameKind,
    receiver: &Character,
    item: &Item,
    page: StoragePage,
    cell: Option<Cell>,
) -> Result<(u8, u8), ItemMoveError> {
    let location = grid_location(page);
    if location == Location::Cube && !has_cube(receiver) {
        return Err(ItemMoveError::NoCube);
    }
    if location == Location::Inventory
        && let Some(unique) = inventory_already_holds(kind, receiver, item)
    {
        return Err(ItemMoveError::UniqueCharmAlreadyInInventory(unique, kind));
    }
    let tables = CodecTables::game(kind);
    let occupancy =
        character_occupancy(tables, receiver, location).expect("a grid of the character");
    place(tables, &occupancy, item, cell)
}

/// Column and row where `item` goes in the normal tab `tab` of the shared stash read as
/// `tabs`, a tab that exists: on `cell`, or on the first free cell.
fn place_in_tab(
    tables: &CodecTables,
    tabs: &[StashTab],
    item: &Item,
    tab: u32,
    cell: Option<Cell>,
) -> Result<(u8, u8), ItemMoveError> {
    let occupancy = stash_occupancy(tables, tabs, Location::StashTab(tab)).expect("a normal tab");
    place(tables, &occupancy, item, cell)
}

/// Column and row where `item` goes in the grid of `occupancy`: on `cell`, or on the first
/// free cell.
fn place(
    tables: &CodecTables,
    occupancy: &Occupancy,
    item: &Item,
    cell: Option<Cell>,
) -> Result<(u8, u8), ItemMoveError> {
    let size = item_size(tables, item).map_err(|_| ItemMoveError::UnknownSize)?;
    let cell = match cell {
        Some(cell) => check_cell(occupancy.grid, &occupancy.occupied, size, cell)
            .map(|()| cell)
            .map_err(ItemMoveError::Cell)?,
        None => first_free_cell(occupancy.grid, &occupancy.occupied, size)
            .ok_or(ItemMoveError::NoRoom)?,
    };
    let coordinate = |value: u16| u8::try_from(value).expect("a cell of a grid");
    Ok((coordinate(cell.x), coordinate(cell.y)))
}

mod series;
#[cfg(test)]
mod tests;
