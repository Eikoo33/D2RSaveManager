//! Free space in a grid (inventory, personal stash, cube, normal tab of the shared stash):
//! whether an item fits on a chosen cell, and the first free place in the game's order. The
//! grids of a save read from its file are given by [`occupancy`]; the body slots are checked
//! by [`equipment`], with the strength and dexterity of the wearer from [`attributes`].

pub mod attributes;
pub mod equipment;
pub mod limited_charms;
pub mod occupancy;
pub mod packing;

use std::num::NonZeroU32;

/// A grid of cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid {
    /// Number of columns.
    pub width: u16,
    /// Number of rows.
    pub height: u16,
}

impl Grid {
    /// Inventory of a character.
    pub const INVENTORY: Self = Self {
        width: 10,
        height: 4,
    };
    /// Personal stash of a character.
    pub const PERSONAL_STASH: Self = Self {
        width: 10,
        height: 10,
    };
    /// Horadric cube.
    pub const CUBE: Self = Self {
        width: 3,
        height: 4,
    };
    /// Normal tab of the shared stash.
    pub const SHARED_STASH_TAB: Self = Self {
        width: 10,
        height: 10,
    };
}

/// A cell of a grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    /// Column, from 0 on the left.
    pub x: u16,
    /// Row, from 0 at the top.
    pub y: u16,
}

/// Size of an item, in cells: never 0 on either side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    width: NonZeroU32,
    height: NonZeroU32,
}

impl Size {
    /// The size `width` × `height`, or `None` if a side is 0.
    pub fn new(width: u32, height: u32) -> Option<Self> {
        Some(Self {
            width: NonZeroU32::new(width)?,
            height: NonZeroU32::new(height)?,
        })
    }

    /// Width, in cells.
    pub fn width(self) -> u32 {
        self.width.get()
    }

    /// Height, in cells.
    pub fn height(self) -> u32 {
        self.height.get()
    }
}

/// Rectangle of taken cells, as read from a save: it may overflow the grid (damaged save).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    /// Column of the top left cell.
    pub x: u16,
    /// Row of the top left cell.
    pub y: u16,
    /// Width, in cells.
    pub width: u32,
    /// Height, in cells.
    pub height: u32,
}

impl Rect {
    /// Cells covered by an item of `size` whose top left corner is on `cell`.
    fn covered_by(size: Size, cell: Cell) -> Self {
        Self {
            x: cell.x,
            y: cell.y,
            width: size.width(),
            height: size.height(),
        }
    }

    /// Column just past the right edge (computed without overflow).
    fn right(&self) -> u64 {
        u64::from(self.x) + u64::from(self.width)
    }

    /// Row just past the bottom edge (computed without overflow).
    fn bottom(&self) -> u64 {
        u64::from(self.y) + u64::from(self.height)
    }

    /// The two rectangles share at least one cell.
    fn overlaps(&self, other: &Self) -> bool {
        u64::from(self.x) < other.right()
            && u64::from(other.x) < self.right()
            && u64::from(self.y) < other.bottom()
            && u64::from(other.y) < self.bottom()
    }
}

/// Why an item does not fit on a chosen cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The item would leave the grid.
    OutsideGrid,
    /// The item would cover a taken cell.
    Occupied,
}

/// Some items of a list could not be placed: `placed` holds the places of the items before
/// the first one that does not fit, whose index is `placed.len()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoRoom {
    /// Places of the items placed before the one that does not fit.
    pub placed: Vec<Cell>,
}

/// Whether an item of `size` fits with its top left corner on `cell`: it stays inside `grid`
/// and covers none of the `occupied` rectangles. Leaving the grid wins over covering a taken
/// cell.
pub fn check_cell(grid: Grid, occupied: &[Rect], size: Size, cell: Cell) -> Result<(), Refusal> {
    let item = Rect::covered_by(size, cell);
    if item.right() > u64::from(grid.width) || item.bottom() > u64::from(grid.height) {
        return Err(Refusal::OutsideGrid);
    }
    if occupied.iter().any(|taken| taken.overlaps(&item)) {
        return Err(Refusal::Occupied);
    }
    Ok(())
}

/// First cell where an item of `size` fits, in the game's order: column by column from the
/// left, top to bottom in each column; `None` if there is no room.
pub fn first_free_cell(grid: Grid, occupied: &[Rect], size: Size) -> Option<Cell> {
    (0..grid.width)
        .flat_map(|x| (0..grid.height).map(move |y| Cell { x, y }))
        .find(|&cell| check_cell(grid, occupied, size, cell).is_ok())
}

/// Places `sizes` one after the other with [`first_free_cell`], each taking its place for the
/// next ones. Stops at the first item that does not fit.
pub fn place_all(grid: Grid, occupied: &[Rect], sizes: &[Size]) -> Result<Vec<Cell>, NoRoom> {
    let mut taken = occupied.to_vec();
    let mut placed = Vec::with_capacity(sizes.len());
    for &size in sizes {
        let Some(cell) = first_free_cell(grid, &taken, size) else {
            return Err(NoRoom { placed });
        };
        taken.push(Rect::covered_by(size, cell));
        placed.push(cell);
    }
    Ok(placed)
}

#[cfg(test)]
mod tests {
    use super::{Cell, Grid, NoRoom, Rect, Refusal, Size, check_cell, first_free_cell, place_all};

    fn size(width: u32, height: u32) -> Size {
        Size::new(width, height).expect("a size without a zero side")
    }

    fn cell(x: u16, y: u16) -> Cell {
        Cell { x, y }
    }

    fn rect(x: u16, y: u16, width: u32, height: u32) -> Rect {
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn a_size_with_a_zero_side_does_not_exist() {
        assert_eq!(Size::new(0, 1), None);
        assert_eq!(Size::new(1, 0), None);
        let two_by_three = Size::new(2, 3).expect("2 × 3 is a size");
        assert_eq!((two_by_three.width(), two_by_three.height()), (2, 3));
    }

    #[test]
    fn an_item_fits_anywhere_inside_an_empty_grid() {
        assert_eq!(
            check_cell(Grid::INVENTORY, &[], size(2, 3), cell(0, 0)),
            Ok(())
        );
        assert_eq!(
            check_cell(Grid::INVENTORY, &[], size(2, 3), cell(8, 1)),
            Ok(())
        );
        assert_eq!(check_cell(Grid::CUBE, &[], size(1, 1), cell(2, 3)), Ok(()));
    }

    #[test]
    fn an_item_that_crosses_an_edge_or_starts_beyond_it_is_outside_the_grid() {
        let outside = Err(Refusal::OutsideGrid);
        assert_eq!(
            check_cell(Grid::INVENTORY, &[], size(2, 3), cell(9, 0)),
            outside
        );
        assert_eq!(
            check_cell(Grid::INVENTORY, &[], size(2, 3), cell(0, 2)),
            outside
        );
        assert_eq!(
            check_cell(Grid::INVENTORY, &[], size(1, 1), cell(10, 0)),
            outside
        );
        assert_eq!(
            check_cell(Grid::INVENTORY, &[], size(1, 1), cell(0, 4)),
            outside
        );
        assert_eq!(
            check_cell(Grid::INVENTORY, &[], size(1, 1), cell(u16::MAX, u16::MAX)),
            outside
        );
    }

    #[test]
    fn an_item_that_covers_a_taken_cell_is_refused_as_occupied() {
        let taken = [rect(3, 1, 2, 2)];
        let occupied = Err(Refusal::Occupied);
        assert_eq!(
            check_cell(Grid::INVENTORY, &taken, size(1, 1), cell(4, 2)),
            occupied
        );
        assert_eq!(
            check_cell(Grid::INVENTORY, &taken, size(2, 2), cell(2, 0)),
            occupied
        );
        assert_eq!(
            check_cell(Grid::INVENTORY, &taken, size(2, 3), cell(4, 0)),
            occupied
        );
    }

    #[test]
    fn an_item_that_touches_a_taken_rectangle_without_covering_it_fits() {
        let taken = [rect(3, 1, 2, 2)];
        assert_eq!(
            check_cell(Grid::INVENTORY, &taken, size(1, 4), cell(2, 0)),
            Ok(())
        );
        assert_eq!(
            check_cell(Grid::INVENTORY, &taken, size(1, 4), cell(5, 0)),
            Ok(())
        );
        assert_eq!(
            check_cell(Grid::INVENTORY, &taken, size(2, 1), cell(3, 0)),
            Ok(())
        );
        assert_eq!(
            check_cell(Grid::INVENTORY, &taken, size(2, 1), cell(3, 3)),
            Ok(())
        );
    }

    #[test]
    fn leaving_the_grid_wins_over_covering_a_taken_cell() {
        let taken = [rect(9, 0, 1, 1)];
        assert_eq!(
            check_cell(Grid::INVENTORY, &taken, size(2, 1), cell(9, 0)),
            Err(Refusal::OutsideGrid)
        );
    }

    #[test]
    fn an_item_larger_than_the_grid_never_fits() {
        assert_eq!(
            check_cell(Grid::CUBE, &[], size(4, 1), cell(0, 0)),
            Err(Refusal::OutsideGrid)
        );
        assert_eq!(first_free_cell(Grid::CUBE, &[], size(4, 1)), None);
        assert_eq!(first_free_cell(Grid::CUBE, &[], size(1, 5)), None);
    }

    #[test]
    fn a_taken_rectangle_that_overflows_the_grid_does_not_panic() {
        let damaged = [
            rect(9, 3, 5, 5),
            rect(u16::MAX, u16::MAX, u32::MAX, u32::MAX),
        ];
        assert_eq!(
            check_cell(Grid::INVENTORY, &damaged, size(1, 1), cell(9, 3)),
            Err(Refusal::Occupied)
        );
        assert_eq!(
            check_cell(Grid::INVENTORY, &damaged, size(1, 1), cell(8, 3)),
            Ok(())
        );
        let everything = [rect(0, 0, u32::MAX, u32::MAX)];
        assert_eq!(
            first_free_cell(Grid::INVENTORY, &everything, size(1, 1)),
            None
        );
    }

    #[test]
    fn the_first_free_cell_is_searched_column_by_column_top_to_bottom() {
        assert_eq!(
            first_free_cell(Grid::INVENTORY, &[], size(2, 2)),
            Some(cell(0, 0))
        );
        let corner = [rect(0, 0, 1, 1)];
        assert_eq!(
            first_free_cell(Grid::INVENTORY, &corner, size(1, 1)),
            Some(cell(0, 1))
        );
        let first_column = [rect(0, 0, 1, 4)];
        assert_eq!(
            first_free_cell(Grid::INVENTORY, &first_column, size(1, 1)),
            Some(cell(1, 0))
        );
    }

    #[test]
    fn a_full_grid_has_no_free_cell() {
        let full = [rect(0, 0, 10, 10)];
        assert_eq!(
            first_free_cell(Grid::PERSONAL_STASH, &full, size(1, 1)),
            None
        );
        assert_eq!(
            first_free_cell(Grid::SHARED_STASH_TAB, &full, size(1, 1)),
            None
        );
    }

    #[test]
    fn a_hole_exactly_the_size_of_the_item_is_found() {
        // The cube is full but for the 2 × 2 hole whose top left cell is (1, 2).
        let taken = [rect(0, 0, 1, 4), rect(1, 0, 2, 2)];
        assert_eq!(
            first_free_cell(Grid::CUBE, &taken, size(2, 2)),
            Some(cell(1, 2))
        );
        assert_eq!(first_free_cell(Grid::CUBE, &taken, size(2, 3)), None);
        assert_eq!(first_free_cell(Grid::CUBE, &taken, size(3, 2)), None);
    }

    #[test]
    fn several_items_are_placed_in_order_each_taking_its_place_for_the_next() {
        let placed = place_all(Grid::INVENTORY, &[], &[size(2, 3), size(2, 3), size(1, 1)]);
        assert_eq!(placed, Ok(vec![cell(0, 0), cell(2, 0), cell(0, 3)]));
    }

    #[test]
    fn placing_several_items_takes_the_taken_cells_into_account() {
        let taken = [rect(0, 0, 1, 4)];
        let placed = place_all(Grid::INVENTORY, &taken, &[size(1, 1), size(1, 1)]);
        assert_eq!(placed, Ok(vec![cell(1, 0), cell(1, 1)]));
    }

    #[test]
    fn placing_several_items_stops_at_the_first_that_does_not_fit() {
        let placed = place_all(Grid::CUBE, &[], &[size(3, 3), size(2, 2), size(1, 1)]);
        assert_eq!(
            placed,
            Err(NoRoom {
                placed: vec![cell(0, 0)]
            })
        );
    }

    #[test]
    fn placing_no_item_succeeds() {
        assert_eq!(place_all(Grid::CUBE, &[], &[]), Ok(Vec::new()));
    }
}
