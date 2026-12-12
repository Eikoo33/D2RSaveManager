//! Uniques the game limits to one per inventory: those of a same `carry1` group of
//! `uniqueitems.txt` (Gheed's Fortune, Annihilus, Hellfire Torch, each its own group, and the
//! six sunder charms, one group). The personal stash, the cube and the shared stashes are not
//! limited.

use d2r_save::character::Character;
use d2r_save::item::{Item, QualityData};

use crate::scan_labels::{Location, character_location};
use crate::uniques_and_sets::UniquesAndSets;

/// The unique row (`*ID`) and the `carry1` group of `item` if it is a limited unique.
fn limited_unique(item: &Item) -> Option<(u16, u16)> {
    match item.quality {
        QualityData::Unique { row } => {
            Some((row, UniquesAndSets::game().unique(row)?.carry_group?))
        }
        _ => None,
    }
}

/// The unique row (`*ID` of `uniqueitems.txt`) of the item of the inventory of `character`
/// that shares the `carry1` group of `item`, if `item` is a limited unique and the inventory
/// already holds one of its group; none otherwise.
pub fn inventory_already_holds(character: &Character, item: &Item) -> Option<u16> {
    let (_, group) = limited_unique(item)?;
    character
        .items
        .iter()
        .filter(|held| character_location(held) == Location::Inventory)
        .filter_map(limited_unique)
        .find(|&(_, held_group)| held_group == group)
        .map(|(row, _)| row)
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
    /// `*ID` of the six sunder charms (`Crafted …`, one group) and of a latent one
    /// (`PreCrafted Cold Rupture`, not limited).
    const SUNDER_CHARMS: [u16; 6] = [427, 433, 434, 435, 436, 437];
    const LATENT_COLD_RUPTURE: u16 = 426;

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
    fn an_inventory_holds_one_sunder_charm_whatever_its_kind() {
        for held in SUNDER_CHARMS {
            for moved in SUNDER_CHARMS {
                assert_eq!(
                    inventory_already_holds(&holding(vec![unique(held)]), &unique(moved)),
                    Some(held),
                    "{held} {moved}"
                );
            }
        }
        // a latent sunder charm is not limited, and does not count
        let latent = holding(vec![unique(LATENT_COLD_RUPTURE)]);
        assert_eq!(inventory_already_holds(&latent, &unique(427)), None);
        assert_eq!(
            inventory_already_holds(&latent, &unique(LATENT_COLD_RUPTURE)),
            None
        );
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
        // a unique row the game does not know
        let unknown = holding(vec![unique(u16::MAX)]);
        assert_eq!(inventory_already_holds(&unknown, &unique(u16::MAX)), None);
    }
}
