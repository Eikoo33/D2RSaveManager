//! Packing of several items into one grid: the cells where as many of them as possible fit,
//! when placing them one after the other, each on the first free cell, leaves some out.

use std::ops::Range;

use crate::placement::{Cell, Grid, Rect, Size};

/// Most places the search of [`pack`] tries before it keeps the best placement found. A place
/// tried costs at most one read per cell of the grid for each cell of the item (100 × 8 for a
/// two-column by four-row item in a stash): 10,000 places stay within a few milliseconds, so
/// the preview of a series stays immediate, and they explore every placement of the handful of
/// items left without room by the first free cells.
const STEP_LIMIT: u32 = 10_000;

/// The cell of each item of `sizes` in the grid `grid` whose `occupied` rectangles are taken,
/// none for an item that does not fit. The items are placed in their order, each on the first
/// free cell in the game's order; if one does not fit, a search tries the other free cells,
/// item by item in the same order, for at most 10,000 places (`STEP_LIMIT`), and keeps the
/// placement that fits the most items: the one on the first free cells between placements
/// that fit as many.
pub fn pack(grid: Grid, occupied: &[Rect], sizes: &[Size]) -> Vec<Option<Cell>> {
    pack_within(grid, occupied, sizes, STEP_LIMIT)
}

/// [`pack`], the search trying at most `steps` places.
fn pack_within(grid: Grid, occupied: &[Rect], sizes: &[Size], steps: u32) -> Vec<Option<Cell>> {
    let mut search = Search::new(Taken::new(grid, occupied), sizes, steps);
    search.visit(0, 0);
    search.best
}

/// The taken cells of a grid.
#[derive(Clone)]
struct Taken {
    /// The grid.
    grid: Grid,
    /// Whether each cell is taken, column by column.
    cells: Vec<bool>,
}

impl Taken {
    /// The cells of `grid` that the `occupied` rectangles cover, inside the grid.
    fn new(grid: Grid, occupied: &[Rect]) -> Self {
        let mut taken = Self {
            grid,
            cells: vec![false; usize::from(grid.width) * usize::from(grid.height)],
        };
        for rect in occupied {
            let right = clamp(rect.right(), grid.width);
            let bottom = clamp(rect.bottom(), grid.height);
            for x in rect.x..right {
                for y in rect.y..bottom {
                    let index = taken.index(x, y);
                    taken.cells[index] = true;
                }
            }
        }
        taken
    }

    /// Index of the cell on column `x` and row `y`.
    fn index(&self, x: u16, y: u16) -> usize {
        usize::from(x) * usize::from(self.grid.height) + usize::from(y)
    }

    /// The cells of the grid in the game's order: column by column from the left, top to
    /// bottom in each column.
    fn order(&self) -> impl Iterator<Item = Cell> + use<> {
        let height = self.grid.height;
        (0..self.grid.width).flat_map(move |x| (0..height).map(move |y| Cell { x, y }))
    }

    /// Columns and rows an item of `size` covers on `cell`, none if it leaves the grid.
    fn covered(&self, size: Size, cell: Cell) -> Option<(Range<u16>, Range<u16>)> {
        let rect = Rect::covered_by(size, cell);
        let right = u16::try_from(rect.right()).ok()?;
        let bottom = u16::try_from(rect.bottom()).ok()?;
        (right <= self.grid.width && bottom <= self.grid.height)
            .then_some((cell.x..right, cell.y..bottom))
    }

    /// Whether an item of `size` fits on `cell`: inside the grid, on free cells only.
    fn fits(&self, size: Size, cell: Cell) -> bool {
        self.covered(size, cell).is_some_and(|(columns, rows)| {
            columns
                .flat_map(|x| rows.clone().map(move |y| (x, y)))
                .all(|(x, y)| !self.cells[self.index(x, y)])
        })
    }

    /// Marks the cells of an item of `size` on `cell`, a place where it fits, as `taken`.
    fn set(&mut self, size: Size, cell: Cell, taken: bool) {
        let (columns, rows) = self.covered(size, cell).expect("a place inside the grid");
        for x in columns {
            for y in rows.clone() {
                let index = self.index(x, y);
                self.cells[index] = taken;
            }
        }
    }
}

/// `edge`, a column or a row past a rectangle, brought back inside a grid of `size` columns
/// or rows.
fn clamp(edge: u64, size: u16) -> u16 {
    u16::try_from(edge.min(u64::from(size))).expect("a column or a row of the grid")
}

/// The search of the placement of items that fits the most of them.
struct Search<'a> {
    /// The taken cells, the items placed so far included.
    taken: Taken,
    /// The sizes of the items, in the order they are placed.
    sizes: &'a [Size],
    /// The cells of the items placed so far.
    current: Vec<Option<Cell>>,
    /// The best placement found.
    best: Vec<Option<Cell>>,
    /// The number of items it places.
    best_count: usize,
    /// The places the search may still try.
    steps_left: u32,
}

impl<'a> Search<'a> {
    /// The search of a placement of `sizes` among the cells `taken` leaves free, trying at
    /// most `steps` places, which starts from the placement of each item, in order, on the first
    /// free cell.
    fn new(taken: Taken, sizes: &'a [Size], steps: u32) -> Self {
        let mut greedy = taken.clone();
        let best: Vec<Option<Cell>> = sizes
            .iter()
            .map(|&size| {
                let cell = greedy.order().find(|&cell| greedy.fits(size, cell))?;
                greedy.set(size, cell, true);
                Some(cell)
            })
            .collect();
        Self {
            taken,
            sizes,
            current: vec![None; sizes.len()],
            best_count: best.iter().flatten().count(),
            best,
            steps_left: steps,
        }
    }

    /// Tries the places of the items from `index` on, `count` items placed before it.
    fn visit(&mut self, index: usize, count: usize) {
        if count > self.best_count {
            self.best.clone_from(&self.current);
            self.best_count = count;
        }
        if count + (self.sizes.len() - index) <= self.best_count {
            // the remaining items cannot fit more items than the best placement
            return;
        }
        let size = self.sizes[index];
        for cell in self.taken.order() {
            if !self.taken.fits(size, cell) {
                continue;
            }
            if self.steps_left == 0 {
                return;
            }
            self.steps_left -= 1;
            self.taken.set(size, cell, true);
            self.current[index] = Some(cell);
            self.visit(index + 1, count + 1);
            self.taken.set(size, cell, false);
            self.current[index] = None;
        }
        self.visit(index + 1, count);
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{pack, pack_within};
    use crate::placement::{Cell, Grid, Rect, Size};

    fn size(width: u32, height: u32) -> Size {
        Size::new(width, height).expect("a size without a zero side")
    }

    fn cell(x: u16, y: u16) -> Option<Cell> {
        Some(Cell { x, y })
    }

    fn rect(x: u16, y: u16, width: u32, height: u32) -> Rect {
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    #[tag(unit)]
    #[test]
    fn a_smaller_item_first_that_takes_the_larger_room_moves_to_the_smaller_one() {
        // the inventory is full but for a room of two columns by four rows (columns 0 and 1)
        // and a room of two columns by three rows (columns 2 and 3, rows 0 to 2)
        let taken = [rect(2, 3, 2, 1), rect(4, 0, 6, 4)];
        assert_eq!(
            pack(Grid::INVENTORY, &taken, &[size(2, 3), size(2, 4)]),
            vec![cell(2, 0), cell(0, 0)]
        );
    }

    // The cube is full but for the cells (0, 0), (1, 0), (0, 1) and (0, 2): a two-row item
    // on the first free cell (0, 0) leaves no room to a two-column item.
    const CUBE_CORNER: [Rect; 3] = [
        Rect {
            x: 1,
            y: 1,
            width: 1,
            height: 3,
        },
        Rect {
            x: 2,
            y: 0,
            width: 1,
            height: 4,
        },
        Rect {
            x: 0,
            y: 3,
            width: 1,
            height: 1,
        },
    ];

    #[tag(unit)]
    #[test]
    fn when_the_first_free_cells_leave_an_item_out_the_search_finds_cells_for_all() {
        assert_eq!(
            pack(Grid::CUBE, &CUBE_CORNER, &[size(1, 2), size(2, 1)]),
            vec![cell(0, 1), cell(0, 0)]
        );
    }

    #[tag(unit)]
    #[test]
    fn without_room_for_all_the_placement_that_fits_the_most_items_wins() {
        // only the cells (0, 0) and (0, 1) of the cube are free: the two small items rather
        // than the larger one
        let taken = [rect(1, 0, 2, 4), rect(0, 2, 1, 2)];
        assert_eq!(
            pack(Grid::CUBE, &taken, &[size(1, 2), size(1, 1), size(1, 1)]),
            vec![None, cell(0, 0), cell(0, 1)]
        );
    }

    #[tag(unit)]
    #[test]
    fn between_placements_that_fit_as_many_items_the_first_free_cells_win() {
        // a third item that never fits: two items placed either way
        assert_eq!(
            pack(
                Grid::CUBE,
                &CUBE_CORNER,
                &[size(1, 2), size(2, 1), size(1, 1)]
            ),
            vec![cell(0, 0), None, cell(0, 2)]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_search_stops_after_a_fixed_number_of_tried_places() {
        // the search tries the two-row item on (0, 0), then on (0, 1), then the two-column
        // item on (0, 0): three places
        let sizes = [size(1, 2), size(2, 1)];
        assert_eq!(
            pack_within(Grid::CUBE, &CUBE_CORNER, &sizes, 2),
            vec![cell(0, 0), None]
        );
        assert_eq!(
            pack_within(Grid::CUBE, &CUBE_CORNER, &sizes, 3),
            vec![cell(0, 1), cell(0, 0)]
        );
    }

    #[tag(unit)]
    #[test]
    fn no_item_needs_no_place() {
        assert_eq!(pack(Grid::CUBE, &[], &[]), Vec::new());
    }

    #[tag(unit)]
    #[test]
    fn an_item_larger_than_the_grid_never_fits() {
        assert_eq!(
            pack(
                Grid::CUBE,
                &[],
                &[size(4, 1), size(1, 5), size(u32::MAX, 1), size(1, 1)]
            ),
            vec![None, None, None, cell(0, 0)]
        );
    }

    #[tag(unit)]
    #[test]
    fn taken_rectangles_that_overflow_the_grid_take_only_its_cells() {
        // a damaged save: the first rectangle overflows the cube, the second lies outside it
        let damaged = [rect(1, 0, u32::MAX, u32::MAX), rect(u16::MAX, 0, 1, 1)];
        assert_eq!(
            pack(Grid::CUBE, &damaged, &[size(1, 4), size(1, 1)]),
            vec![cell(0, 0), None]
        );
    }
}
