//! Unique charms the game limits to one per inventory: Gheed's Fortune, Annihilus and
//! Hellfire Torch, known by their identifier in `uniqueitems.txt`. The personal stash, the
//! cube and the shared stashes are not limited.

use d2r_save::character::Character;
use d2r_save::item::{Item, QualityData};

use crate::scan_labels::{Location, character_location};

/// `*ID` in `uniqueitems.txt` of Gheed's Fortune, Annihilus and Hellfire Torch.
const LIMITED_CHARMS: [u16; 3] = [359, 381, 400];

/// The unique row of `item` if it is one of the limited charms.
fn limited_charm(item: &Item) -> Option<u16> {
    match item.quality {
        QualityData::Unique { row } if LIMITED_CHARMS.contains(&row) => Some(row),
        _ => None,
    }
}

/// The unique row (`*ID` of `uniqueitems.txt`) of `item` if it is a charm of which an
/// inventory holds at most one and the inventory of `character` already holds one of that
/// unique; none otherwise.
pub fn inventory_already_holds(character: &Character, item: &Item) -> Option<u16> {
    let row = limited_charm(item)?;
    character
        .items
        .iter()
        .any(|held| {
            character_location(held) == Location::Inventory && limited_charm(held) == Some(row)
        })
        .then_some(row)
}

#[cfg(test)]
mod tests {
    use d2r_save::character::Character;
    use d2r_save::item::{Item, Mode, QualityData};

    use super::inventory_already_holds;

    /// `*ID` of Gheed's Fortune, Annihilus and Hellfire Torch.
    const GHEED: u16 = 359;
    const ANNIHILUS: u16 = 381;
    const TORCH: u16 = 400;

    /// An item of quality `quality` stored on the store page `page` (0 inventory, 3 cube,
    /// 4 personal stash).
    fn stored(quality: QualityData, page: u8) -> Item {
        Item {
            code: "cm3".to_owned(),
            mode: Mode::Stored,
            page: Some(page),
            quality,
            ..Item::new(0)
        }
    }

    /// The unique `row`, in the inventory.
    fn unique(row: u16) -> Item {
        stored(QualityData::Unique { row }, 0)
    }

    fn holding(items: Vec<Item>) -> Character {
        Character {
            items,
            ..Character::default()
        }
    }

    #[test]
    fn an_inventory_holds_one_gheeds_fortune_one_annihilus_and_one_hellfire_torch() {
        for row in [GHEED, ANNIHILUS, TORCH] {
            assert_eq!(
                inventory_already_holds(&holding(vec![unique(row)]), &unique(row)),
                Some(row),
                "{row}"
            );
            assert_eq!(
                inventory_already_holds(&holding(vec![]), &unique(row)),
                None,
                "{row}"
            );
        }
        // another limited charm, or another unique, does not count
        let others = holding(vec![unique(ANNIHILUS), unique(TORCH), unique(248)]);
        assert_eq!(inventory_already_holds(&others, &unique(GHEED)), None);
    }

    #[test]
    fn the_personal_stash_and_the_cube_are_not_limited() {
        for page in [3, 4] {
            let elsewhere = holding(vec![stored(QualityData::Unique { row: GHEED }, page)]);
            assert_eq!(
                inventory_already_holds(&elsewhere, &unique(GHEED)),
                None,
                "{page}"
            );
        }
    }

    #[test]
    fn other_items_are_not_limited() {
        // two of the same other unique, a set item of the same row, a charm without quality
        let others = holding(vec![
            unique(248),
            stored(QualityData::Set { row: GHEED }, 0),
            stored(QualityData::Normal { charm_affix: None }, 0),
        ]);
        assert_eq!(inventory_already_holds(&others, &unique(248)), None);
        assert_eq!(inventory_already_holds(&others, &unique(GHEED)), None);
        let set = stored(QualityData::Set { row: GHEED }, 0);
        assert_eq!(inventory_already_holds(&others, &set), None);
        let charm = stored(QualityData::Normal { charm_affix: None }, 0);
        assert_eq!(inventory_already_holds(&others, &charm), None);
    }
}
