//! Uniques the game limits to one per inventory: those of a same `carry1` group of
//! `uniqueitems.txt` (Gheed's Fortune, Annihilus, Hellfire Torch, each its own group, and the
//! six sunder charms, one group). The personal stash, the cube and the shared stashes are not
//! limited.

use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::uniques_and_sets::UniquesAndSets;
use d2r_save::character::Character;
use d2r_save::item::{Item, QualityData};

use crate::known_items::knows;
use crate::scan_labels::{Location, character_location};

/// The unique row (`*ID`) and the `carry1` group of `item` if it is a limited unique in the
/// tables of the kind of game `kind`.
fn limited_unique(kind: GameKind, item: &Item) -> Option<(u16, u16)> {
    match item.quality {
        QualityData::Unique { row } => {
            Some((row, UniquesAndSets::game(kind).unique(row)?.carry_group?))
        }
        _ => None,
    }
}

/// The limited uniques of the inventory of `character`: their index in `character.items`,
/// their unique row and their `carry1` group, in the tables of the kind of game `kind`. An item
/// whose base, or that of an item in its sockets, these tables do not know is left out.
fn inventory_limited(
    kind: GameKind,
    character: &Character,
) -> impl Iterator<Item = (usize, (u16, u16))> {
    character
        .items
        .iter()
        .enumerate()
        .filter(move |(_, held)| {
            character_location(held) == Location::Inventory && knows(CodecTables::game(kind), held)
        })
        .filter_map(move |(index, held)| Some((index, limited_unique(kind, held)?)))
}

/// The unique row (`*ID` of `uniqueitems.txt`) of the item of the inventory of `character`
/// that shares the `carry1` group of `item`, if `item` is a limited unique and the inventory
/// already holds one of its group; none otherwise. The groups are those of the tables of the
/// kind of game `kind`.
pub fn inventory_already_holds(kind: GameKind, character: &Character, item: &Item) -> Option<u16> {
    let (_, group) = limited_unique(kind, item)?;
    inventory_limited(kind, character)
        .find(|&(_, (_, held_group))| held_group == group)
        .map(|(_, (row, _))| row)
}

/// The `carry1` groups held more than once in the inventory of `character` (a state the game
/// does not produce, but an older tool may have): for each, the indexes in `character.items`
/// of its items, in increasing order; the groups in the order of their first item. The groups
/// are those of the tables of the kind of game `kind`.
pub fn inventory_conflicts(kind: GameKind, character: &Character) -> Vec<Vec<usize>> {
    let mut groups: Vec<(u16, Vec<usize>)> = Vec::new();
    for (index, (_, group)) in inventory_limited(kind, character) {
        match groups.iter_mut().find(|(known, _)| *known == group) {
            Some((_, indexes)) => indexes.push(index),
            None => groups.push((group, vec![index])),
        }
    }
    groups
        .into_iter()
        .map(|(_, indexes)| indexes)
        .filter(|indexes| indexes.len() > 1)
        .collect()
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_save::character::Character;
    use d2r_save::item::{Item, Mode, QualityData};
    use d2r_test_tag::tag;

    use super::{inventory_already_holds, inventory_conflicts};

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

    #[tag(unit)]
    #[test]
    fn an_item_of_a_base_unknown_to_the_tables_holds_no_limited_unique() {
        // the Crafted Sunder Charm (`cs2`) is unknown to the tables of the Expansion
        let annihilus = Item {
            code: "cs2".to_owned(),
            ..unique(ANNIHILUS)
        };
        let character = holding(vec![annihilus, unique(ANNIHILUS)]);
        assert!(inventory_conflicts(GameKind::Expansion, &character).is_empty());
        assert_eq!(inventory_conflicts(GameKind::Warlock, &character), [[0, 1]]);
    }

    #[tag(unit)]
    #[test]
    fn an_inventory_holds_one_gheeds_fortune_one_annihilus_and_one_hellfire_torch() {
        for row in [GHEED, ANNIHILUS, TORCH] {
            assert_eq!(
                inventory_already_holds(
                    GameKind::Warlock,
                    &holding(vec![unique(row)]),
                    &unique(row)
                ),
                Some(row),
                "{row}"
            );
            assert_eq!(
                inventory_already_holds(GameKind::Warlock, &holding(vec![]), &unique(row)),
                None,
                "{row}"
            );
        }
        // another limited charm, or another unique, does not count
        let others = holding(vec![unique(ANNIHILUS), unique(TORCH), unique(248)]);
        assert_eq!(
            inventory_already_holds(GameKind::Warlock, &others, &unique(GHEED)),
            None
        );
    }

    #[tag(unit)]
    #[test]
    fn an_inventory_holds_one_sunder_charm_whatever_its_kind() {
        for held in SUNDER_CHARMS {
            for moved in SUNDER_CHARMS {
                assert_eq!(
                    inventory_already_holds(
                        GameKind::Warlock,
                        &holding(vec![unique(held)]),
                        &unique(moved)
                    ),
                    Some(held),
                    "{held} {moved}"
                );
            }
        }
        // a latent sunder charm is not limited, and does not count
        let latent = holding(vec![unique(LATENT_COLD_RUPTURE)]);
        assert_eq!(
            inventory_already_holds(GameKind::Warlock, &latent, &unique(427)),
            None
        );
        assert_eq!(
            inventory_already_holds(GameKind::Warlock, &latent, &unique(LATENT_COLD_RUPTURE)),
            None
        );
    }

    #[tag(unit)]
    #[test]
    fn the_personal_stash_and_the_cube_are_not_limited() {
        for page in [3, 4] {
            let elsewhere = holding(vec![stored(QualityData::Unique { row: GHEED }, page)]);
            assert_eq!(
                inventory_already_holds(GameKind::Warlock, &elsewhere, &unique(GHEED)),
                None,
                "{page}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn other_items_are_not_limited() {
        // two of the same other unique, a set item of the same row, a charm without quality
        let others = holding(vec![
            unique(248),
            stored(QualityData::Set { row: GHEED }, 0),
            stored(QualityData::Normal { charm_affix: None }, 0),
        ]);
        assert_eq!(
            inventory_already_holds(GameKind::Warlock, &others, &unique(248)),
            None
        );
        assert_eq!(
            inventory_already_holds(GameKind::Warlock, &others, &unique(GHEED)),
            None
        );
        let set = stored(QualityData::Set { row: GHEED }, 0);
        assert_eq!(
            inventory_already_holds(GameKind::Warlock, &others, &set),
            None
        );
        let charm = stored(QualityData::Normal { charm_affix: None }, 0);
        assert_eq!(
            inventory_already_holds(GameKind::Warlock, &others, &charm),
            None
        );
        // a unique row the game does not know
        let unknown = holding(vec![unique(u16::MAX)]);
        assert_eq!(
            inventory_already_holds(GameKind::Warlock, &unknown, &unique(u16::MAX)),
            None
        );
    }

    #[tag(unit)]
    #[test]
    fn the_groups_held_more_than_once_in_an_inventory_are_conflicts() {
        let character = holding(vec![
            unique(TORCH),
            unique(427),
            unique(ANNIHILUS),
            unique(GHEED),
            unique(437),
            unique(TORCH),
            unique(433),
        ]);
        assert_eq!(
            inventory_conflicts(GameKind::Warlock, &character),
            vec![vec![0, 5], vec![1, 4, 6]]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_inventory_with_one_item_per_group_has_no_conflict() {
        let character = holding(vec![
            unique(GHEED),
            unique(ANNIHILUS),
            unique(TORCH),
            unique(427),
            // not limited: a latent sunder charm, another unique twice, a set item
            unique(LATENT_COLD_RUPTURE),
            unique(LATENT_COLD_RUPTURE),
            unique(248),
            unique(248),
            stored(QualityData::Set { row: GHEED }, 0),
            // outside the inventory: the cube and the personal stash
            stored(QualityData::Unique { row: GHEED }, 3),
            stored(QualityData::Unique { row: 433 }, 4),
        ]);
        assert_eq!(
            inventory_conflicts(GameKind::Warlock, &character),
            Vec::<Vec<usize>>::new()
        );
    }
}
