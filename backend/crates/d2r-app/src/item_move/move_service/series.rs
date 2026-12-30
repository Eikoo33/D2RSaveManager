//! The preview of a series of moves to one owner: each move placed after the previous ones,
//! in the order of the series. When an item finds no room in a grid, a bounded search
//! ([`pack`]) looks for cells where more of the items of the series fit in that grid; it only
//! moves the items that come from another save than the destination. The cells an item of the
//! destination leaves are free to the search only when it moves before every item the search
//! moves, so that the moves stay possible in the order of the series.

use std::path::{Path, PathBuf};

use d2r_core::placement::occupancy::{Occupancy, character_occupancy, item_size, stash_occupancy};
use d2r_core::placement::packing::pack;
use d2r_core::placement::{Cell, Rect, Size};
use d2r_core::scan_labels::Location;
use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind;
use d2r_save::item_position::Placement;

use super::{
    ItemMoveError, MoveService, Save, SeriesMove, SeriesPreview, Target, check_alive,
    grid_location, save_kind,
};
use crate::game_process::GameProbe;
use crate::save_store::SaveStore;
use crate::scan::MiscItems;
use crate::scan::item_id::{ItemId, OwnerId};

impl<S: SaveStore, G: GameProbe, R, L> MoveService<S, G, R, L> {
    /// Whether each move of `moves` to the save of `owner`, in the saves folder `saves_dir`,
    /// is possible, and with which warnings, each accepted move placed after the previous
    /// ones as the series of moves would place it; nothing is written. When an item finds no
    /// room in a grid, the items of that grid without a chosen cell that come from another
    /// save may go to other cells, so that more of them fit. Refused as a whole while the
    /// game runs, when the save of `owner` cannot be read or when it is a dead hardcore
    /// character; an item of another game mode, or of a dead hardcore character, is refused
    /// alone.
    pub fn preview_series(
        &self,
        saves_dir: &Path,
        misc_items: MiscItems,
        owner: &OwnerId,
        moves: &[SeriesMove],
    ) -> Result<SeriesPreview, ItemMoveError> {
        if self.game.is_running() {
            return Err(ItemMoveError::GameRunning);
        }
        let destination = self.save_file(saves_dir, owner)?;
        let (_, receiver) = self.read(&destination, owner)?;
        check_alive(owner, &receiver)?;
        let series = Series {
            kind: save_kind((&destination, &receiver)),
            saves_dir,
            misc_items,
            moves,
            destination: &destination,
            receiver: &receiver,
        };
        let targets: Vec<Option<Target>> = moves.iter().map(|each| Some(each.target)).collect();
        let (previews, after) = self.run(&series, &targets);
        let mut full: Vec<Location> = Vec::new();
        for (each, preview) in moves.iter().zip(&previews) {
            if let (Err(ItemMoveError::NoRoom), Some(grid)) = (preview, free_grid(each.target))
                && !full.contains(&grid)
            {
                full.push(grid);
            }
        }
        if full.is_empty() {
            return Ok(previews);
        }
        // every item keeps the place the series gave it, unless the search moves it
        let mut planned: Vec<Option<Target>> = moves
            .iter()
            .zip(&previews)
            .map(|(each, preview)| match preview {
                Ok(preview) => Some(
                    stored_cell(preview.placement)
                        .map_or(each.target, |cell| with_cell(each.target, cell)),
                ),
                Err(ItemMoveError::NoRoom) => None,
                Err(_) => Some(each.target),
            })
            .collect();
        let mut repacked = false;
        for grid in full {
            repacked |= self.repack(&series, &previews, &after, grid, &mut planned);
        }
        Ok(if repacked {
            self.run(&series, &planned).0
        } else {
            previews
        })
    }

    /// The preview of each move of `series` to its target in `targets`, none for an item
    /// refused for want of room, each placed after the previous ones, and the destination
    /// once they are placed.
    fn run(&self, series: &Series<'_>, targets: &[Option<Target>]) -> (SeriesPreview, Save) {
        let mut receiver = series.receiver.clone();
        let previews = series
            .moves
            .iter()
            .zip(targets)
            .map(|(each, target)| {
                let series_move = SeriesMove {
                    item: each.item.clone(),
                    target: target.ok_or(ItemMoveError::NoRoom)?,
                };
                let (preview, after) = self.preview_after(
                    series.saves_dir,
                    series.misc_items,
                    &series_move,
                    series.destination,
                    &receiver,
                )?;
                receiver = after;
                Ok(preview)
            })
            .collect();
        (previews, receiver)
    }

    /// Searches cells of the grid `grid` of the destination where more of the items of
    /// `series` that go to its first free cell and come from another save fit than the
    /// `previews` of the series placed, the destination being `after` once they are placed;
    /// if it finds some, changes their targets in `planned`, none for those it leaves out, and
    /// says so. The cells the other items of the series take count as taken, and so do those
    /// the items of the destination leave, unless they leave them before every item the search
    /// moves.
    fn repack(
        &self,
        series: &Series<'_>,
        previews: &SeriesPreview,
        after: &Save,
        grid: Location,
        planned: &mut [Option<Target>],
    ) -> bool {
        let mut movable: Vec<(usize, Size)> = Vec::new();
        let mut left: Vec<Rect> = Vec::new();
        for (index, (each, preview)) in series.moves.iter().zip(previews).enumerate() {
            if free_grid(each.target) != Some(grid) {
                continue;
            }
            let placed = match preview {
                Ok(preview) => stored_cell(preview.placement),
                Err(ItemMoveError::NoRoom) => None,
                Err(_) => continue,
            };
            let (source, size) = self.moved_item(series.saves_dir, &each.item);
            if source == series.destination {
                continue;
            }
            left.extend(placed.map(|cell| covered(size, cell)));
            movable.push((index, size));
        }
        let Occupancy {
            grid: cells,
            occupied,
        } = grid_occupancy(series.kind, after, grid);
        let mut taken: Vec<Rect> = occupied
            .into_iter()
            .filter(|rect| !left.contains(rect))
            .collect();
        // the items of the destination moved before every mobile item leave their cells first
        let first = movable
            .first()
            .map_or(series.moves.len(), |&(index, _)| index);
        let before = Series {
            moves: &series.moves[..first],
            ..*series
        };
        let targets: Vec<Option<Target>> =
            before.moves.iter().map(|each| Some(each.target)).collect();
        taken.extend(grid_occupancy(series.kind, &self.run(&before, &targets).1, grid).occupied);
        let sizes: Vec<Size> = movable.iter().map(|&(_, size)| size).collect();
        let found = pack(cells, &taken, &sizes);
        if found.iter().flatten().count() <= left.len() {
            return false;
        }
        for (&(index, _), cell) in movable.iter().zip(found) {
            planned[index] = cell.map(|cell| with_cell(series.moves[index].target, cell));
        }
        true
    }

    /// The save file of `item`, an item the series previewed, and its size.
    fn moved_item(&self, saves_dir: &Path, item: &ItemId) -> (PathBuf, Size) {
        let previewed = "an item the series previewed";
        let file = self.save_file(saves_dir, &item.owner).expect(previewed);
        let (_, save) = self.read(&file, &item.owner).expect(previewed);
        let found = save.item(item).expect(previewed);
        let tables = CodecTables::game(save_kind((&file, &save)));
        let size = item_size(tables, &found.item).expect(previewed);
        (file, size)
    }
}

/// A series of moves to one save.
struct Series<'a> {
    /// The kind of game of the destination, whose tables read its items.
    kind: GameKind,
    /// The saves folder.
    saves_dir: &'a Path,
    /// Whether the miscellaneous items are hidden or listed.
    misc_items: MiscItems,
    /// The moves.
    moves: &'a [SeriesMove],
    /// The save file of the destination.
    destination: &'a Path,
    /// The destination, as read from its file.
    receiver: &'a Save,
}

/// The grid whose first free cell `target` asks for, none for a chosen cell or an equipment.
fn free_grid(target: Target) -> Option<Location> {
    match target {
        Target::Grid { page, cell: None } => Some(grid_location(page)),
        Target::StashTab { tab, cell: None } => Some(Location::StashTab(tab)),
        _ => None,
    }
}

/// `target`, on `cell` if it asks for the first free cell of a grid.
fn with_cell(target: Target, cell: Cell) -> Target {
    match target {
        Target::Grid { page, cell: None } => Target::Grid {
            page,
            cell: Some(cell),
        },
        Target::StashTab { tab, cell: None } => Target::StashTab {
            tab,
            cell: Some(cell),
        },
        other => other,
    }
}

/// The cell of an item stored at `placement`, none for an equipped one.
fn stored_cell(placement: Placement) -> Option<Cell> {
    match placement {
        Placement::Stored { x, y, .. } => Some(Cell {
            x: u16::from(x),
            y: u16::from(y),
        }),
        Placement::Equipped { .. } => None,
    }
}

/// The cells an item of `size` takes on `cell`.
fn covered(size: Size, cell: Cell) -> Rect {
    Rect {
        x: cell.x,
        y: cell.y,
        width: size.width(),
        height: size.height(),
    }
}

/// The grid `grid` of `save` and its taken cells, a grid a move of the series reached, read in
/// the tables of the kind of game `kind`.
fn grid_occupancy(kind: GameKind, save: &Save, grid: Location) -> Occupancy {
    let tables = CodecTables::game(kind);
    match save {
        Save::Character(character) => character_occupancy(tables, character, grid),
        Save::Stash(tabs) => stash_occupancy(tables, tabs, grid),
    }
    .expect("a grid a move of the series reached")
}

#[cfg(test)]
mod tests {
    use d2r_core::placement::equipment::{Slot, Wearer};
    use d2r_core::placement::{Cell, Grid};
    use d2r_core::scan_labels::Location;
    use d2r_game_data::game_kind::GameKind;
    use d2r_save::item_position::StoragePage;
    use d2r_save::stash::read_d2i;
    use d2r_test_tag::tag;

    use super::{Save, Target, free_grid, grid_occupancy, with_cell};

    const CELL: Cell = Cell { x: 3, y: 1 };

    #[tag(unit)]
    #[test]
    fn only_a_grid_or_a_tab_without_a_chosen_cell_asks_for_a_free_cell() {
        let page = StoragePage::Cube;
        assert_eq!(
            free_grid(Target::Grid { page, cell: None }),
            Some(Location::Cube)
        );
        assert_eq!(
            free_grid(Target::StashTab { tab: 2, cell: None }),
            Some(Location::StashTab(2))
        );
        let chosen = Target::StashTab {
            tab: 2,
            cell: Some(CELL),
        };
        assert_eq!(free_grid(chosen), None);
    }

    #[tag(unit)]
    #[test]
    fn a_cell_replaces_only_the_first_free_one() {
        let page = StoragePage::Stash;
        assert_eq!(
            with_cell(Target::Grid { page, cell: None }, CELL),
            Target::Grid {
                page,
                cell: Some(CELL)
            }
        );
        assert_eq!(
            with_cell(Target::StashTab { tab: 4, cell: None }, CELL),
            Target::StashTab {
                tab: 4,
                cell: Some(CELL)
            }
        );
        let chosen = Target::Grid {
            page,
            cell: Some(Cell { x: 0, y: 0 }),
        };
        assert_eq!(with_cell(chosen, CELL), chosen);
        let worn = Target::Equip {
            wearer: Wearer::Character,
            slot: Slot::Head,
        };
        assert_eq!(with_cell(worn, CELL), worn);
    }

    #[tag(integration)]
    #[test]
    fn the_grid_of_a_tab_of_a_shared_stash_is_that_of_the_tab() {
        // the fourth normal tab of the reference shared stash is empty
        let stash = Save::Stash(read_d2i(include_bytes!(
            "../../../../../testdata/saves/ModernSharedStashSoftCoreV2.d2i"
        )));
        let occupancy = grid_occupancy(GameKind::Warlock, &stash, Location::StashTab(4));
        assert_eq!(occupancy.grid, Grid::SHARED_STASH_TAB);
        assert!(occupancy.occupied.is_empty());
    }
}
