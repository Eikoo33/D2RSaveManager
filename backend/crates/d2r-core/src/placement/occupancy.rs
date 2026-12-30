//! Grids of a save read from its file: the grid of a location (inventory, personal stash and
//! cube of a character, normal tab of a shared stash) and the rectangles its items take,
//! potions included; and the size of an item to move. The sizes are those of the base items
//! of the game tables (`invwidth`, `invheight`), as in the description of an item.

use std::num::NonZeroU32;

use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind;
use d2r_save::character::Character;
use d2r_save::item::Item;
use d2r_save::stash::{StashTab, TabKind};

use crate::placement::{Cell, Grid, Rect, Size};
use crate::scan_labels::{Location, character_location};

/// A grid of a save and the cells its items take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Occupancy {
    /// The grid.
    pub grid: Grid,
    /// Rectangles taken by the items of the grid, in the order of the file.
    pub occupied: Vec<Rect>,
}

/// Why a location has no grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridError {
    /// Items are not placed in a grid at this location of this kind of save (equipment,
    /// belt, mercenary, materials tabs…).
    NotAGrid(Location),
    /// The shared stash has no normal tab of this number.
    NoSuchTab(u32),
}

/// The base of an item to move is unknown, or its size in the tables is 0: it cannot be
/// placed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnknownSize;

/// Grid of `character` at `location` (inventory, personal stash or cube) and the cells its
/// items take there.
/// items take there: those the scan files at this location ([`character_location`]), on the
/// ground included, but not those of the mercenary, the corpses and the golem.
pub fn character_occupancy(
    tables: &CodecTables,
    character: &Character,
    location: Location,
) -> Result<Occupancy, GridError> {
    let grid = match location {
        Location::Inventory => Grid::INVENTORY,
        Location::Stash => Grid::PERSONAL_STASH,
        Location::Cube => Grid::CUBE,
        _ => return Err(GridError::NotAGrid(location)),
    };
    let items = character
        .items
        .iter()
        .filter(|item| character_location(item) == location);
    Ok(occupancy(tables, grid, items))
}

/// Code of the Horadric Cube.
const CUBE: &str = "box";

/// Whether `item` is a Horadric Cube.
pub fn is_cube(item: &Item) -> bool {
    item.code == CUBE
}

/// Whether `character` has a Horadric Cube in its inventory or its personal stash, the only
/// places where the game opens it: then its cube is a grid.
pub fn has_cube(character: &Character) -> bool {
    character.items.iter().any(|item| {
        is_cube(item)
            && matches!(
                character_location(item),
                Location::Inventory | Location::Stash
            )
    })
}

/// Grid of the normal tab `location` of a shared stash read as `tabs`, numbered from 1 among
/// the normal tabs only, and the cells its items take.
pub fn stash_occupancy(
    tables: &CodecTables,
    tabs: &[StashTab],
    location: Location,
) -> Result<Occupancy, GridError> {
    let Location::StashTab(number) = location else {
        return Err(GridError::NotAGrid(location));
    };
    let tab = usize::try_from(number)
        .ok()
        .and_then(|number| number.checked_sub(1))
        .and_then(|index| {
            tabs.iter()
                .filter(|tab| tab.kind == TabKind::Normal)
                .nth(index)
        })
        .ok_or(GridError::NoSuchTab(number))?;
    Ok(occupancy(tables, Grid::SHARED_STASH_TAB, &tab.items))
}

/// Size of an item to move, that of its base.
pub fn item_size(tables: &CodecTables, item: &Item) -> Result<Size, UnknownSize> {
    tables
        .item(&item.code)
        .and_then(|base| Size::new(base.inv_width, base.inv_height))
        .ok_or(UnknownSize)
}

/// Size of an occupant whose base is unknown, even to the tables of Reign of the Warlock, or of
/// size 0: one cell, to be safe.
const ONE_CELL: Size = Size {
    width: NonZeroU32::MIN,
    height: NonZeroU32::MIN,
};

/// `grid` and the rectangles its `items` take, each of the size of its base in `tables`, else
/// in the tables of Reign of the Warlock; a socketed item lies in its parent.
fn occupancy<'a>(
    tables: &CodecTables,
    grid: Grid,
    items: impl IntoIterator<Item = &'a Item>,
) -> Occupancy {
    let occupied = items
        .into_iter()
        .map(|item| {
            // a base unknown to `tables` (of Reign of the Warlock only, in a save of the
            // Expansion) still takes its cells
            let size = item_size(tables, item)
                .or_else(|_| item_size(CodecTables::game(GameKind::Warlock), item))
                .unwrap_or(ONE_CELL);
            Rect::covered_by(
                size,
                Cell {
                    x: item.x,
                    y: item.y,
                },
            )
        })
        .collect();
    Occupancy { grid, occupied }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::codec_sources::CodecSources;
    use d2r_game_data::codec_tables::CodecTables;
    use d2r_game_data::game_kind::GameKind;
    use d2r_save::character::{Character, read_d2s};
    use d2r_save::item::{Item, Mode};
    use d2r_save::stash::{StashTab, TabKind, read_d2i};
    use d2r_test_tag::tag;

    use super::{
        GridError, Occupancy, UnknownSize, character_occupancy, has_cube, item_size,
        stash_occupancy,
    };
    use crate::placement::{Cell, Grid, Rect, Size, check_cell};
    use crate::scan_labels::Location;

    /// Item `code` in `mode`, body slot, column, row and store page.
    fn item(code: &str, mode: Mode, body_location: u8, x: u16, y: u16, page: Option<u8>) -> Item {
        Item {
            code: code.to_owned(),
            mode,
            body_location,
            x,
            y,
            page,
            ..Item::new(0)
        }
    }

    /// Item `code` stored at `(x, y)` on the store page `page`.
    fn stored(code: &str, x: u16, y: u16, page: u8) -> Item {
        item(code, Mode::Stored, 0, x, y, Some(page))
    }

    fn rect(x: u16, y: u16, width: u32, height: u32) -> Rect {
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    fn game() -> &'static CodecTables {
        CodecTables::game(GameKind::Warlock)
    }

    /// Tables whose only items are those of `misc` (`code`, `invwidth`, `invheight`).
    fn tables_with(misc: &str) -> CodecTables {
        CodecTables::parse(&CodecSources {
            itemstatcost: "Stat\n",
            itemtypes: "Code\tEquiv1\tEquiv2\n",
            weapons: "code\ttype\n",
            armor: "code\ttype\n",
            misc,
        })
    }

    /// Tab of type `kind` holding `items`.
    fn tab(kind: TabKind, items: Vec<Item>) -> StashTab {
        StashTab {
            index: 0,
            version: 105,
            byte_range: 0..0,
            kind,
            gold: 0,
            items,
            item_list: None,
            error: None,
            chronicle: None,
        }
    }

    /// A character with a ring and a potion in the inventory, a cap in the personal stash and
    /// a rune in the cube.
    fn character() -> Character {
        Character {
            items: vec![
                stored("rin", 1, 2, 0),
                stored("cap", 3, 4, 4),
                stored("hp1", 5, 0, 0),
                stored("r08", 0, 1, 3),
            ],
            ..Character::default()
        }
    }

    #[tag(unit)]
    #[test]
    fn the_inventory_the_personal_stash_and_the_cube_are_grids_with_the_cells_of_their_items() {
        let character = character();
        assert_eq!(
            character_occupancy(game(), &character, Location::Inventory),
            Ok(Occupancy {
                grid: Grid::INVENTORY,
                occupied: vec![rect(1, 2, 1, 1), rect(5, 0, 1, 1)],
            })
        );
        assert_eq!(
            character_occupancy(game(), &character, Location::Stash),
            Ok(Occupancy {
                grid: Grid::PERSONAL_STASH,
                occupied: vec![rect(3, 4, 2, 2)],
            })
        );
        assert_eq!(
            character_occupancy(game(), &character, Location::Cube),
            Ok(Occupancy {
                grid: Grid::CUBE,
                occupied: vec![rect(0, 1, 1, 1)],
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn items_outside_the_grids_take_none_of_their_cells() {
        let character = Character {
            items: vec![
                item("cap", Mode::Equipped, 1, 0, 0, Some(0)),
                item("hp1", Mode::Belt, 0, 0, 0, Some(0)),
                item("rin", Mode::Cursor, 0, 0, 0, Some(0)),
                stored("rin", 2, 2, 5),
                item("rin", Mode::Stored, 0, 3, 3, None),
            ],
            merc_items: vec![stored("rin", 0, 0, 0), stored("rin", 1, 0, 4)],
            corpse_items: vec![stored("rin", 0, 1, 0), stored("rin", 0, 2, 3)],
            golem_items: vec![stored("rin", 0, 3, 0)],
            ..Character::default()
        };
        for location in [Location::Inventory, Location::Stash, Location::Cube] {
            assert_eq!(
                character_occupancy(game(), &character, location).map(|grid| grid.occupied),
                Ok(Vec::new()),
                "{location:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_item_on_the_ground_or_of_another_mode_takes_its_cells_in_the_grid_of_its_page() {
        // filed like the scan files them (`character_location`), so as the application shows
        let character = Character {
            items: vec![
                item("rin", Mode::Ground, 0, 1, 2, Some(0)),
                item("cap", Mode::Ground, 0, 3, 4, Some(4)),
                item("rin", Mode::Ground, 0, 0, 1, Some(3)),
                item("rin", Mode::Other(5), 0, 6, 0, Some(0)),
                item("rin", Mode::Other(7), 0, 2, 2, Some(3)),
            ],
            ..Character::default()
        };
        let occupied =
            |location| character_occupancy(game(), &character, location).map(|grid| grid.occupied);
        assert_eq!(
            occupied(Location::Inventory),
            Ok(vec![rect(1, 2, 1, 1), rect(6, 0, 1, 1)])
        );
        assert_eq!(occupied(Location::Stash), Ok(vec![rect(3, 4, 2, 2)]));
        assert_eq!(
            occupied(Location::Cube),
            Ok(vec![rect(0, 1, 1, 1), rect(2, 2, 1, 1)])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_socketed_item_takes_no_cell_of_its_own() {
        let character = Character {
            items: vec![Item {
                socketed: vec![stored("r08", 6, 0, 0)],
                ..stored("cap", 1, 1, 0)
            }],
            ..Character::default()
        };
        assert_eq!(
            character_occupancy(game(), &character, Location::Inventory).map(|grid| grid.occupied),
            Ok(vec![rect(1, 1, 2, 2)])
        );
    }

    #[tag(unit)]
    #[test]
    fn an_occupant_of_unknown_base_or_of_size_zero_takes_one_cell() {
        let tables = tables_with(
            "code\tinvwidth\tinvheight\n\
             big\t2\t3\n\
             flat\t0\t2\n\
             thin\t2\t0\n",
        );
        let character = Character {
            items: vec![
                stored("big", 0, 0, 0),
                stored("zzz", 4, 1, 0),
                stored("flat", 6, 2, 0),
                stored("thin", 8, 3, 0),
            ],
            ..Character::default()
        };
        assert_eq!(
            character_occupancy(&tables, &character, Location::Inventory).map(|grid| grid.occupied),
            Ok(vec![
                rect(0, 0, 2, 3),
                rect(4, 1, 1, 1),
                rect(6, 2, 1, 1),
                rect(8, 3, 1, 1),
            ])
        );
    }

    #[tag(unit)]
    #[test]
    fn the_equipment_the_belt_and_the_stash_tabs_are_not_grids_of_a_character() {
        let character = character();
        for location in [
            Location::Equipped(1),
            Location::Belt,
            Location::Cursor,
            Location::Other,
            Location::Mercenary,
            Location::Corpse,
            Location::Golem,
            Location::StashTab(1),
            Location::StashRunes,
            Location::StashGems,
            Location::StashMaterials,
        ] {
            assert_eq!(
                character_occupancy(game(), &character, location),
                Err(GridError::NotAGrid(location))
            );
        }
    }

    /// A character whose only item is `item`.
    fn holding(item: Item) -> Character {
        Character {
            items: vec![item],
            ..Character::default()
        }
    }

    #[tag(unit)]
    #[test]
    fn a_character_has_a_cube_only_with_a_horadric_cube_in_its_inventory_or_its_stash() {
        assert!(has_cube(&holding(stored("box", 0, 0, 0))));
        assert!(has_cube(&holding(stored("box", 0, 0, 4))));
        // another item, and a cube anywhere else
        assert!(!has_cube(&holding(stored("rin", 0, 0, 0))));
        assert!(!has_cube(&holding(stored("box", 0, 0, 3))));
        assert!(!has_cube(&holding(item(
            "box",
            Mode::Cursor,
            0,
            0,
            0,
            None
        ))));
        assert!(!has_cube(&Character::default()));
    }

    /// A shared stash: a normal tab, the materials tab, the chronicle, a tab of unknown type
    /// and a second normal tab.
    fn shared_stash() -> Vec<StashTab> {
        vec![
            tab(TabKind::Normal, vec![stored("rin", 9, 9, 0)]),
            tab(TabKind::Materials, vec![stored("r08", 0, 0, 0)]),
            tab(TabKind::Chronicle, Vec::new()),
            tab(TabKind::Unknown(7), vec![stored("rin", 1, 1, 0)]),
            tab(
                TabKind::Normal,
                vec![stored("cap", 2, 3, 0), stored("hp1", 0, 0, 0)],
            ),
        ]
    }

    #[tag(unit)]
    #[test]
    fn a_normal_tab_of_a_shared_stash_is_numbered_among_the_normal_tabs_only() {
        let tabs = shared_stash();
        assert_eq!(
            stash_occupancy(game(), &tabs, Location::StashTab(1)),
            Ok(Occupancy {
                grid: Grid::SHARED_STASH_TAB,
                occupied: vec![rect(9, 9, 1, 1)],
            })
        );
        assert_eq!(
            stash_occupancy(game(), &tabs, Location::StashTab(2)),
            Ok(Occupancy {
                grid: Grid::SHARED_STASH_TAB,
                occupied: vec![rect(2, 3, 2, 2), rect(0, 0, 1, 1)],
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn a_tab_number_outside_the_normal_tabs_is_no_such_tab() {
        let tabs = shared_stash();
        for number in [0, 3, u32::MAX] {
            assert_eq!(
                stash_occupancy(game(), &tabs, Location::StashTab(number)),
                Err(GridError::NoSuchTab(number))
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn the_materials_tabs_and_the_grids_of_a_character_are_not_grids_of_a_shared_stash() {
        let tabs = shared_stash();
        for location in [
            Location::StashRunes,
            Location::StashGems,
            Location::StashMaterials,
            Location::Inventory,
            Location::Stash,
            Location::Cube,
            Location::Equipped(4),
            Location::Belt,
            Location::Mercenary,
        ] {
            assert_eq!(
                stash_occupancy(game(), &tabs, location),
                Err(GridError::NotAGrid(location))
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_occupant_of_a_base_unknown_to_its_tables_takes_its_size_in_reign_of_the_warlock() {
        // the Crafted Sunder Charm, 1 × 3, is only in the tables of Reign of the Warlock
        let expansion = CodecTables::game(GameKind::Expansion);
        let character = Character {
            items: vec![stored("cs2", 2, 1, 0)],
            ..Character::default()
        };
        assert_eq!(
            character_occupancy(expansion, &character, Location::Inventory)
                .map(|grid| grid.occupied),
            Ok(vec![rect(2, 1, 1, 3)])
        );
        let tabs = [tab(TabKind::Normal, vec![stored("cs2", 4, 5, 0)])];
        assert_eq!(
            stash_occupancy(expansion, &tabs, Location::StashTab(1)).map(|grid| grid.occupied),
            Ok(vec![rect(4, 5, 1, 3)])
        );
    }

    #[tag(unit)]
    #[test]
    fn the_occupant_of_a_tab_of_unknown_base_or_of_size_zero_takes_one_cell() {
        let tables = tables_with("code\tinvwidth\tinvheight\nflat\t0\t2\n");
        let tabs = [tab(
            TabKind::Normal,
            vec![stored("zzz", 4, 5, 0), stored("flat", 6, 7, 0)],
        )];
        assert_eq!(
            stash_occupancy(&tables, &tabs, Location::StashTab(1)).map(|grid| grid.occupied),
            Ok(vec![rect(4, 5, 1, 1), rect(6, 7, 1, 1)])
        );
    }

    #[tag(unit)]
    #[test]
    fn the_size_of_an_item_to_move_is_that_of_its_base() {
        assert_eq!(item_size(game(), &stored("cap", 0, 0, 0)), Ok(size(2, 2)));
        assert_eq!(item_size(game(), &stored("rin", 0, 0, 0)), Ok(size(1, 1)));
        let tables = tables_with("code\tinvwidth\tinvheight\nbig\t2\t3\n");
        assert_eq!(item_size(&tables, &stored("big", 0, 0, 0)), Ok(size(2, 3)));
    }

    #[tag(unit)]
    #[test]
    fn an_item_to_move_of_unknown_base_or_of_size_zero_has_no_size() {
        let tables = tables_with("code\tinvwidth\tinvheight\nflat\t0\t2\nthin\t2\t0\n");
        for code in ["zzz", "flat", "thin"] {
            assert_eq!(
                item_size(&tables, &stored(code, 0, 0, 0)),
                Err(UnknownSize),
                "{code}"
            );
        }
    }

    fn size(width: u32, height: u32) -> Size {
        Size::new(width, height).expect("size without a zero side")
    }

    /// Each rectangle fits in the grid among the others: it lies inside the grid and covers
    /// none of them.
    fn assert_inside_and_disjoint(occupancy: &Occupancy) {
        for (index, taken) in occupancy.occupied.iter().enumerate() {
            let mut others = occupancy.occupied.clone();
            others.remove(index);
            assert_eq!(
                check_cell(
                    occupancy.grid,
                    &others,
                    size(taken.width, taken.height),
                    Cell {
                        x: taken.x,
                        y: taken.y
                    },
                ),
                Ok(()),
                "{taken:?}"
            );
        }
    }

    const STASH: &[u8] =
        include_bytes!("../../../../testdata/saves/ModernSharedStashSoftCoreV2.d2i");

    #[tag(integration)]
    #[test]
    fn each_item_of_the_normal_tabs_of_the_reference_stash_takes_its_own_cells_in_the_tab() {
        let tabs = read_d2i(STASH);
        let normal: Vec<&StashTab> = tabs
            .iter()
            .filter(|tab| tab.kind == TabKind::Normal)
            .collect();
        assert!(!normal.is_empty());
        for (number, tab) in (1..).zip(normal) {
            let occupancy = stash_occupancy(game(), &tabs, Location::StashTab(number))
                .expect("grid of a normal tab");
            assert_eq!(occupancy.occupied.len(), tab.items.len(), "tab {number}");
            assert_inside_and_disjoint(&occupancy);
        }
    }

    const EIKAR: &[u8] = include_bytes!("../../../../testdata/saves/Eikar.d2s");

    #[tag(integration)]
    #[test]
    fn the_items_of_the_grids_of_a_reference_character_lie_inside_and_apart() {
        let character = read_d2s(EIKAR).expect("readable reference save");
        for location in [Location::Inventory, Location::Stash, Location::Cube] {
            let occupancy =
                character_occupancy(game(), &character, location).expect("grid of a character");
            // Eikar has items in its inventory and personal stash, none in its cube
            assert_eq!(
                occupancy.occupied.is_empty(),
                location == Location::Cube,
                "{location:?}"
            );
            assert_inside_and_disjoint(&occupancy);
        }
    }
}
