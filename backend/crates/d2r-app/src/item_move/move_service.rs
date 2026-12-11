//! Use case "move an item" between the character files (`.d2s`): the preview, which says
//! whether the move is possible and with which warnings, without writing anything, and the
//! execution, which grafts the bytes of the item, checks the result by reading it again and
//! rewrites the files, all or nothing. Refused while the game runs, with no way to force it.

use std::ops::Range;
use std::path::{Path, PathBuf};

use d2r_core::codec_tables::CodecTables;
use d2r_core::move_buffer::content_hash;
use d2r_core::placement::equipment::{EquipRefusal, EquipWarning, Slot, Wearer, check_equip};
use d2r_core::placement::occupancy::{character_occupancy, item_size};
use d2r_core::placement::{Cell, Refusal, check_cell, first_free_cell};
use d2r_core::save_files::extension;
use d2r_core::scan_labels::{Location, character_location};
use d2r_save::character::{Character, read_d2s};
use d2r_save::error::ReadError;
use d2r_save::graft::{GraftError, ListKind, insert_item, move_item, remove_item};
use d2r_save::item::{Item, Mode};
use d2r_save::item_position::{Placement, StoragePage, place_item};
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
        let (source_list, moved) = source_item(&source, item)?;
        let version = source.version;
        let destination_file = self.save_file(saves_dir, &destination.owner)?;
        let (destination_bytes, receiver) = if destination_file == source_file {
            // inside its file, the item leaves its own cells and slot
            let mut receiver = source;
            let other = |item: &Item| item.byte_range != moved.byte_range;
            receiver.items.retain(other);
            receiver.merc_items.retain(other);
            (None, receiver)
        } else {
            let (bytes, receiver) = self.read(&destination_file)?;
            (Some(bytes), receiver)
        };
        if receiver.version != version {
            return Err(ItemMoveError::VersionMismatch {
                source_version: version,
                destination: receiver.version,
            });
        }
        let tables = CodecTables::game();
        let (placement, warnings, destination_list) = match destination.target {
            Target::Grid { page, cell } => (
                place_in_grid(tables, &receiver, &moved, page, cell)?,
                Vec::new(),
                ListKind::Character,
            ),
            Target::Equip { wearer, slot } => (
                Placement::Equipped { slot: slot as u8 },
                check_equip(tables, &receiver, &moved, wearer, slot)
                    .map_err(ItemMoveError::Equip)?,
                worn_list(wearer),
            ),
        };
        let item_hash = content_hash(&source_bytes[moved.byte_range.clone()]);
        Ok(Plan {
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
            preview: MovePreview {
                placement,
                warnings,
                item_hash,
            },
        })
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

    /// The content of `file` and the character saved in it, refused if it or its items cannot
    /// all be read.
    fn read(&self, file: &Path) -> Result<(Vec<u8>, Character), ItemMoveError> {
        let unreadable = |error| ItemMoveError::Unreadable {
            file: file.to_path_buf(),
            error,
        };
        let bytes = self.store.read(file)?;
        let character = read_d2s(&bytes).map_err(unreadable)?;
        match character.item_error.clone() {
            Some(error) => Err(unreadable(error)),
            None => Ok((bytes, character)),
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
        let rewrites = plan.rewrites()?;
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
    /// Where the item goes, the warnings and the hash of the item.
    preview: MovePreview,
}

impl Plan {
    /// The new content of the one or two files, each checked by reading it again.
    fn rewrites(&self) -> Result<Vec<FileRewrite>, ItemMoveError> {
        let source = &self.source.bytes;
        let placed = place_item(
            &source[self.moved.clone()],
            self.version,
            self.preview.placement,
        )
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
                    move_item(
                        source,
                        self.source_list,
                        self.moved.clone(),
                        self.preview.placement,
                    )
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
    use std::collections::BTreeMap;
    use std::error::Error;
    use std::ops::Range;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    use d2r_core::move_buffer::content_hash;
    use d2r_core::placement::equipment::{EquipRefusal, EquipWarning, Slot, Wearer};
    use d2r_core::placement::{Cell, Refusal};
    use d2r_save::character::read_d2s;
    use d2r_save::error::{ReadError, Section};
    use d2r_save::graft::{GraftError, ListKind, insert_item, move_item, remove_item};
    use d2r_save::item::Mode;
    use d2r_save::item_position::{Placement, StoragePage, place_item};

    use super::{
        Destination, ItemMoveError, MovePreview, MoveService, RefusedSource, Target, verify_rewrite,
    };
    use crate::archive::Invalidate;
    use crate::backup::game_process::GameProbe;
    use crate::item_move::item_id::{ItemId, OwnerId};
    use crate::item_move::save_rewrite::{RewriteError, RewriteStep};
    use crate::save_store::SaveStoreError;
    use crate::testing::save_rewriter::{FakeRewriter, Operation};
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

    /// A save file, relative to the saves folder, and its content or why it cannot be read.
    type SaveFile<'a> = (&'a str, Result<Vec<u8>, &'a str>);

    /// The reference saves Eikar, Lydia, TotoI (v105) and MuleItemIII (v99), and Lydia in the
    /// archive folder `Archive`, with `changed` instead of the file of the same name.
    fn files<'a>(changed: &[SaveFile<'a>]) -> Vec<SaveFile<'a>> {
        let references = [
            ("Eikar.d2s", EIKAR),
            ("Lydia.d2s", LYDIA),
            ("TotoI.d2s", TOTO),
            ("MuleItemIII.d2s", MULE_III),
            ("Archive/Lydia.d2s", LYDIA),
        ];
        let kept = references
            .iter()
            .filter(|(file, _)| changed.iter().all(|(other, _)| other != file))
            .map(|(file, content)| (*file, Ok(content.to_vec())));
        changed.iter().cloned().chain(kept).collect()
    }

    /// The saves of `files(changed)`, read by the service.
    fn store(changed: &[SaveFile<'_>]) -> FakeStore {
        files(changed).into_iter().fold(
            FakeStore::new(&[], &["Archive"]),
            |store, (file, content)| store.with_file(file, content, 0),
        )
    }

    /// The readable saves of `files(changed)`, rewritten by the service.
    fn rewriter(changed: &[SaveFile<'_>]) -> FakeRewriter {
        files(changed)
            .into_iter()
            .filter_map(|(file, content)| content.ok().map(|bytes| (file, bytes)))
            .fold(FakeRewriter::default(), |rewriter, (file, bytes)| {
                rewriter.with_bytes(&format!("{SAVES}/{file}"), &bytes)
            })
    }

    fn preview(
        store: FakeStore,
        item: &ItemId,
        destination: &Destination,
    ) -> Result<MovePreview, ItemMoveError> {
        MoveService::new(store, Game(false), FakeRewriter::default(), ()).preview(
            Path::new(SAVES),
            item,
            destination,
        )
    }

    /// Library that counts its invalidations.
    #[derive(Default)]
    struct Invalidations(AtomicUsize);

    impl Invalidate for Invalidations {
        fn invalidate(&self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    /// What a move did: its result, the files after it and the number of invalidations of the
    /// library.
    struct Executed {
        result: Result<MovePreview, ItemMoveError>,
        files: BTreeMap<PathBuf, Vec<u8>>,
        invalidations: usize,
    }

    /// Executes the move of `item`, seen with the hash `item_hash`, to `destination`, on the
    /// saves `files(changed)` rewritten through `rewriter`, the game running or not.
    fn execute_with(
        game: Game,
        rewriter: FakeRewriter,
        changed: &[SaveFile<'_>],
        item: &ItemId,
        item_hash: u64,
        destination: &Destination,
    ) -> Executed {
        let library = Invalidations::default();
        let service = MoveService::new(store(changed), game, rewriter.clone(), &library);
        let result = service.execute(Path::new(SAVES), item, item_hash, destination);
        Executed {
            result,
            files: rewriter.bytes(),
            invalidations: library.0.load(Ordering::SeqCst),
        }
    }

    /// Executes the move on the saves `files(changed)`, the game stopped.
    fn execute(
        changed: &[SaveFile<'_>],
        item: &ItemId,
        item_hash: u64,
        destination: &Destination,
    ) -> Executed {
        execute_with(
            Game(false),
            rewriter(changed),
            changed,
            item,
            item_hash,
            destination,
        )
    }

    /// The files of the saves `files(changed)` before any move.
    fn untouched(changed: &[SaveFile<'_>]) -> BTreeMap<PathBuf, Vec<u8>> {
        rewriter(changed).bytes()
    }

    /// Fails, naming the file, unless `actual` holds the files of `expected` with the same
    /// content.
    fn assert_files(actual: &BTreeMap<PathBuf, Vec<u8>>, expected: &BTreeMap<PathBuf, Vec<u8>>) {
        assert_eq!(
            actual.keys().collect::<Vec<_>>(),
            expected.keys().collect::<Vec<_>>()
        );
        for (file, content) in expected {
            assert!(actual[file] == *content, "{} differs", file.display());
        }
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

    /// The item of hash `item_hash` stored in the grid `page`, at column `x` and row `y`.
    fn stored(item_hash: u64, page: StoragePage, x: u8, y: u8) -> MovePreview {
        MovePreview {
            placement: Placement::Stored { page, x, y },
            warnings: Vec::new(),
            item_hash,
        }
    }

    /// Bytes of the item `number` of the character list of `save`.
    fn item_range(save: &[u8], number: usize) -> Range<usize> {
        read_d2s(save).unwrap().items[number].byte_range.clone()
    }

    /// Hash of the item `number` of the character list of `save`.
    fn hash(save: &[u8], number: usize) -> u64 {
        content_hash(&save[item_range(save, number)])
    }

    /// The bytes of the items of each list of `save`: character, mercenary, corpses, golem.
    fn lists(save: &[u8]) -> Vec<Vec<&[u8]>> {
        let character = read_d2s(save).unwrap();
        [
            &character.items,
            &character.merc_items,
            &character.corpse_items,
            &character.golem_items,
        ]
        .iter()
        .map(|items| {
            items
                .iter()
                .map(|item| &save[item.byte_range.clone()])
                .collect()
        })
        .collect()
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
        let service = MoveService::new(store(&[]), Game(true), FakeRewriter::default(), ());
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
        assert_eq!(moved, Ok(stored(hash(EIKAR, 0), StoragePage::Stash, 5, 5)));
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
        assert_eq!(moved, Ok(stored(hash(EIKAR, 0), StoragePage::Stash, 5, 5)));
    }

    #[test]
    fn without_a_chosen_cell_the_first_free_one_column_by_column_is_taken() {
        // Lydia's inventory: columns 0 and 1 full, the key on the top cell of column 2
        let moved = preview(
            store(&[]),
            &item("Eikar", 0),
            &grid("Lydia", StoragePage::Inventory, None),
        );
        assert_eq!(
            moved,
            Ok(stored(hash(EIKAR, 0), StoragePage::Inventory, 2, 1))
        );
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
            Ok(stored(hash(EIKAR, 0), StoragePage::Cube, 0, 0))
        );
        // Eikar's cube (item 17), put in his personal stash
        let cube_in_the_stash = with_page(EIKAR, 17, 4);
        assert_eq!(
            preview(
                store(&[("Eikar.d2s", Ok(cube_in_the_stash))]),
                &charm,
                &grid("Eikar", StoragePage::Cube, None)
            ),
            Ok(stored(hash(EIKAR, 0), StoragePage::Cube, 0, 0))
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
        assert_eq!(
            same_cells,
            Ok(stored(hash(EIKAR, 0), StoragePage::Inventory, 3, 1))
        );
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
                item_hash: hash(LYDIA, 48),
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
        assert_eq!(moved, Ok(stored(hash(EIKAR, 9), StoragePage::Stash, 0, 0)));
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
                item_hash: hash(LYDIA, 2),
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
                item_hash: hash(EIKAR, 13),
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
        assert_eq!(moved, Ok(stored(hash(EIKAR, 13), StoragePage::Stash, 0, 0)));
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
                item_hash: hash(EIKAR, 13),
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
            (
                ItemMoveError::ItemChanged(item("Eikar", 0)),
                "the item 0 changed since it was seen",
            ),
            (
                ItemMoveError::Graft(GraftError::ListFull(ListKind::Character)),
                "the item cannot be grafted",
            ),
            (
                ItemMoveError::RewriteCheckFailed {
                    file: PathBuf::from("Lydia.d2s"),
                },
                "Lydia.d2s does not read back as expected once rewritten",
            ),
            (
                ItemMoveError::Rewrite(RewriteError::Failed {
                    step: RewriteStep::Replace,
                    file: saves("Lydia.d2s"),
                    cause: unreadable.clone(),
                }),
                "the saves could not be rewritten",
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
        let full = GraftError::ListFull(ListKind::Character);
        assert_eq!(
            ItemMoveError::Graft(full.clone())
                .source()
                .map(ToString::to_string),
            Some(full.to_string())
        );
        let failed = || RewriteError::Failed {
            step: RewriteStep::Replace,
            file: saves("Lydia.d2s"),
            cause: unreadable.clone(),
        };
        assert_eq!(
            ItemMoveError::Rewrite(failed())
                .source()
                .map(ToString::to_string),
            Some(failed().to_string())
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

    #[test]
    fn an_item_moves_to_another_character_after_a_safety_copy_of_both_files() {
        let charm = item_range(EIKAR, 0);
        let executed = execute(
            &[],
            &item("Eikar", 0),
            hash(EIKAR, 0),
            &grid("Lydia", StoragePage::Stash, Some((5, 5))),
        );
        assert_eq!(
            executed.result,
            Ok(stored(hash(EIKAR, 0), StoragePage::Stash, 5, 5))
        );
        let in_the_stash = Placement::Stored {
            page: StoragePage::Stash,
            x: 5,
            y: 5,
        };
        let placed = place_item(&EIKAR[charm.clone()], 105, in_the_stash).unwrap();
        let mut expected = untouched(&[]);
        expected.insert(
            saves("Eikar.d2s"),
            remove_item(EIKAR, ListKind::Character, charm).unwrap(),
        );
        expected.insert(saves("Eikar.d2s.bak"), EIKAR.to_vec());
        expected.insert(
            saves("Lydia.d2s"),
            insert_item(LYDIA, ListKind::Character, &placed, 105).unwrap(),
        );
        expected.insert(saves("Lydia.d2s.bak"), LYDIA.to_vec());
        assert_files(&executed.files, &expected);
        assert_eq!(executed.invalidations, 1);
        // read again: the charm is in Lydia's stash, no longer with Eikar
        let identifier = read_d2s(EIKAR).unwrap().items[0].identifier;
        let lydia = read_d2s(&executed.files[&saves("Lydia.d2s")]).unwrap();
        let moved = lydia.items.last().unwrap();
        assert_eq!(
            (moved.identifier, moved.page, moved.x, moved.y),
            (identifier, Some(4), 5, 5)
        );
        let eikar = read_d2s(&executed.files[&saves("Eikar.d2s")]).unwrap();
        assert!(eikar.items.iter().all(|item| item.identifier != identifier));
    }

    #[test]
    fn inside_its_file_an_item_moves_in_place() {
        let to_the_stash = grid("Eikar", StoragePage::Stash, None);
        let seen = preview(store(&[]), &item("Eikar", 0), &to_the_stash).unwrap();
        let executed = execute(&[], &item("Eikar", 0), hash(EIKAR, 0), &to_the_stash);
        assert_eq!(executed.result, Ok(seen.clone()));
        let mut expected = untouched(&[]);
        expected.insert(
            saves("Eikar.d2s"),
            move_item(
                EIKAR,
                ListKind::Character,
                item_range(EIKAR, 0),
                seen.placement,
            )
            .unwrap(),
        );
        expected.insert(saves("Eikar.d2s.bak"), EIKAR.to_vec());
        assert_files(&executed.files, &expected);
        assert_eq!(executed.invalidations, 1);
    }

    #[test]
    fn an_item_of_the_mercenary_moves_to_its_character() {
        // Eikar's mercenary wears a copy of Eikar's helm: item 38, after the 38 of Eikar
        let helm = item_range(EIKAR, 13);
        let with_helm = insert_item(EIKAR, ListKind::Mercenary, &EIKAR[helm.clone()], 105).unwrap();
        let changed = [("Eikar.d2s", Ok(with_helm.clone()))];
        let to_the_stash = grid("Eikar", StoragePage::Stash, None);
        let seen = preview(store(&changed), &item("Eikar", 38), &to_the_stash).unwrap();
        let executed = execute(&changed, &item("Eikar", 38), hash(EIKAR, 13), &to_the_stash);
        assert_eq!(executed.result, Ok(seen.clone()));
        let worn = read_d2s(&with_helm).unwrap().merc_items[0]
            .byte_range
            .clone();
        let without = remove_item(&with_helm, ListKind::Mercenary, worn).unwrap();
        let placed = place_item(&EIKAR[helm], 105, seen.placement).unwrap();
        let mut expected = untouched(&changed);
        expected.insert(
            saves("Eikar.d2s"),
            insert_item(&without, ListKind::Character, &placed, 105).unwrap(),
        );
        expected.insert(saves("Eikar.d2s.bak"), with_helm);
        assert_files(&executed.files, &expected);
        assert_eq!(executed.invalidations, 1);
    }

    #[test]
    fn an_item_is_equipped_on_another_character() {
        // Lycander's Aim, an amazon bow, in TotoI's right hand
        let bow = item_range(LYDIA, 2);
        let executed = execute(
            &[],
            &item("Lydia", 2),
            hash(LYDIA, 2),
            &equip("TotoI", Wearer::Character, Slot::RightHand),
        );
        assert_eq!(
            executed.result.map(|done| done.placement),
            Ok(Placement::Equipped { slot: 4 })
        );
        let placed = place_item(&LYDIA[bow.clone()], 105, Placement::Equipped { slot: 4 }).unwrap();
        let mut expected = untouched(&[]);
        expected.insert(
            saves("Lydia.d2s"),
            remove_item(LYDIA, ListKind::Character, bow).unwrap(),
        );
        expected.insert(saves("Lydia.d2s.bak"), LYDIA.to_vec());
        expected.insert(
            saves("TotoI.d2s"),
            insert_item(TOTO, ListKind::Character, &placed, 105).unwrap(),
        );
        expected.insert(saves("TotoI.d2s.bak"), TOTO.to_vec());
        assert_files(&executed.files, &expected);
        assert_eq!(executed.invalidations, 1);
    }

    #[test]
    fn an_item_is_equipped_on_the_mercenary_of_another_character() {
        // Eikar's helm on the free head of Lydia's mercenary
        let helm = item_range(EIKAR, 13);
        let executed = execute(
            &[],
            &item("Eikar", 13),
            hash(EIKAR, 13),
            &equip("Lydia", Wearer::Mercenary, Slot::Head),
        );
        assert_eq!(
            executed.result.map(|done| done.placement),
            Ok(Placement::Equipped { slot: 1 })
        );
        let placed =
            place_item(&EIKAR[helm.clone()], 105, Placement::Equipped { slot: 1 }).unwrap();
        let mut expected = untouched(&[]);
        expected.insert(
            saves("Eikar.d2s"),
            remove_item(EIKAR, ListKind::Character, helm).unwrap(),
        );
        expected.insert(saves("Eikar.d2s.bak"), EIKAR.to_vec());
        expected.insert(
            saves("Lydia.d2s"),
            insert_item(LYDIA, ListKind::Mercenary, &placed, 105).unwrap(),
        );
        expected.insert(saves("Lydia.d2s.bak"), LYDIA.to_vec());
        assert_files(&executed.files, &expected);
        assert_eq!(executed.invalidations, 1);
    }

    #[test]
    fn a_refused_move_writes_nothing() {
        let while_the_game_runs = execute_with(
            Game(true),
            rewriter(&[]),
            &[],
            &item("Eikar", 0),
            hash(EIKAR, 0),
            &grid("Lydia", StoragePage::Stash, None),
        );
        assert_eq!(while_the_game_runs.result, Err(ItemMoveError::GameRunning));
        // Radament's Sphere, two columns by four rows, does not fit in Lydia's inventory
        let without_room = execute(
            &[],
            &item("TotoI", 27),
            hash(TOTO, 27),
            &grid("Lydia", StoragePage::Inventory, None),
        );
        assert_eq!(without_room.result, Err(ItemMoveError::NoRoom));
        for refused in [while_the_game_runs, without_room] {
            assert_files(&refused.files, &untouched(&[]));
            assert_eq!(refused.invalidations, 0);
        }
    }

    #[test]
    fn an_item_that_changed_since_it_was_seen_is_not_moved() {
        // the item 0 of Eikar was seen with the hash of his item 1
        let executed = execute(
            &[],
            &item("Eikar", 0),
            hash(EIKAR, 1),
            &grid("Lydia", StoragePage::Stash, None),
        );
        assert_eq!(
            executed.result,
            Err(ItemMoveError::ItemChanged(item("Eikar", 0)))
        );
        assert_files(&executed.files, &untouched(&[]));
        assert_eq!(executed.invalidations, 0);
    }

    #[test]
    fn a_full_destination_list_is_refused() {
        // Lydia's list filled up to 65535 items with copies of a potion of Eikar's belt
        let lydia = read_d2s(LYDIA).unwrap();
        let span = lydia.item_list.unwrap();
        let potion = &EIKAR[item_range(EIKAR, 11)];
        let filler = potion.repeat(usize::from(u16::MAX) - lydia.items.len());
        let at = span.items.end;
        let mut full = [&LYDIA[..at], &filler, &LYDIA[at..]].concat();
        full[span.count_offset..span.count_offset + 2].copy_from_slice(&u16::MAX.to_le_bytes());
        let changed = [("Lydia.d2s", Ok(full))];
        let executed = execute(
            &changed,
            &item("Eikar", 0),
            hash(EIKAR, 0),
            &grid("Lydia", StoragePage::Stash, Some((5, 5))),
        );
        assert_eq!(
            executed.result,
            Err(ItemMoveError::Graft(GraftError::ListFull(
                ListKind::Character
            )))
        );
        assert_files(&executed.files, &untouched(&changed));
        assert_eq!(executed.invalidations, 0);
    }

    #[test]
    fn a_failed_rewrite_is_reported_and_changes_no_save() {
        let executed = execute_with(
            Game(false),
            rewriter(&[]).refusing(Operation::Replace, "saves/Lydia.d2s"),
            &[],
            &item("Eikar", 0),
            hash(EIKAR, 0),
            &grid("Lydia", StoragePage::Stash, Some((5, 5))),
        );
        assert_eq!(
            executed.result,
            Err(ItemMoveError::Rewrite(RewriteError::Failed {
                step: RewriteStep::Replace,
                file: saves("Lydia.d2s"),
                cause: SaveStoreError::Unwritable {
                    path: saves("Lydia.d2s"),
                    reason: "refused".to_owned(),
                },
            }))
        );
        // both saves untouched, with their safety copies
        let mut expected = untouched(&[]);
        expected.insert(saves("Eikar.d2s.bak"), EIKAR.to_vec());
        expected.insert(saves("Lydia.d2s.bak"), LYDIA.to_vec());
        assert_files(&executed.files, &expected);
        // the snapshot is invalidated once a rewrite was attempted
        assert_eq!(executed.invalidations, 1);
    }

    #[test]
    fn a_rewritten_file_must_read_back_with_the_expected_items() {
        let file = saves("Eikar.d2s");
        let failed = || {
            Err(ItemMoveError::RewriteCheckFailed {
                file: saves("Eikar.d2s"),
            })
        };
        let without = remove_item(EIKAR, ListKind::Character, item_range(EIKAR, 0)).unwrap();
        let mut expected = lists(EIKAR);
        expected[0].remove(0);
        assert_eq!(verify_rewrite(&file, &without, &expected), Ok(()));
        // the item is still in the file
        assert_eq!(verify_rewrite(&file, EIKAR, &expected), failed());
        // the file cannot be read
        assert_eq!(verify_rewrite(&file, &without[..100], &expected), failed());
        // the items of the file cannot all be read
        let mut broken_items = EIKAR.to_vec();
        broken_items[corpse_section(EIKAR)] = b'X';
        assert_eq!(
            verify_rewrite(&file, &broken_items, &lists(EIKAR)),
            failed()
        );
    }
}
