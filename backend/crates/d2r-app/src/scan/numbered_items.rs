//! The items of a save numbered as the scan numbers them (`ItemRecord.id`): the list each one
//! comes from, and where the scan lists it. Shared by the scan, the move and its buffer.

use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::game_mode::GameKind;
use d2r_core::language::Language;
use d2r_core::move_buffer::ItemList;
use d2r_core::scan_labels::{Location, character_location, materials_location};
use d2r_save::character::Character;
use d2r_save::item::Item;
use d2r_save::stash::{StashTab, TabKind};

use crate::scan::position;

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
    use d2r_core::move_buffer::ItemList;
    use d2r_core::scan_labels::Location;
    use d2r_save::character::read_d2s;
    use d2r_save::stash::read_d2i;

    use super::{Origin, character_items, stash_items};
    use crate::item_move::move_service::RefusedSource;
    use crate::item_move::save_items::movable;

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
                    movable(item),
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
                movable(charge)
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
                movable(sapphire)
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
}
