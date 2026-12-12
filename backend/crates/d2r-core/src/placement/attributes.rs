//! Effective strength and dexterity of a wearer: its base values raised by the stats of the
//! items that are active on it, as the game counts them for the requirements of an item.
//!
//! - the character: the items it wears on slots 1 to 10 (the hands 4 and 5 hold the weapons
//!   in use; the other weapon set, on slots 11 and 12, does not count) and the charms of its
//!   inventory (not those of its personal stash or of its cube); its mercenary's items do not
//!   count;
//! - the mercenary: its base values from `hireling.txt` at its level, and the items it wears.
//!
//! An active item gives its own stats, its runeword stats and the stats of the items in its
//! sockets: strength and dexterity, and their "per character level" variants (in eighths of
//! the level of the wearer, rounded down). The bonuses of a set are not counted.

use d2r_save::character::Character;
use d2r_save::item::{Item, ItemStat, Mode};

use crate::codec_tables::{Category, CodecTables};
use crate::mercenaries::Mercenaries;

/// A strength or a dexterity: the base value and the value the active items make.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attribute {
    /// Value without the bonuses of the items.
    pub base: u32,
    /// Value with the bonuses of the active items, never below zero.
    pub effective: u32,
}

/// Strength and dexterity of a wearer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attributes {
    /// Strength.
    pub strength: Attribute,
    /// Dexterity.
    pub dexterity: Attribute,
}

/// Strength and dexterity of `character`, with the bonuses of the items active on it.
pub fn character_attributes(tables: &CodecTables, character: &Character) -> Attributes {
    let active = character
        .items
        .iter()
        .filter(|item| worn_in_use(item) || charm_of_the_inventory(tables, item));
    raise(
        character.strength,
        character.dexterity,
        active,
        character.level,
    )
}

/// Strength and dexterity of the mercenary of `character`, with the bonuses of the items it
/// wears; `None` without a mercenary, or when its type or its experience is unknown.
pub fn mercenary_attributes(character: &Character) -> Option<Attributes> {
    let mercenary_type = character.mercenary_type?;
    let mercenaries = Mercenaries::game();
    let level = mercenaries.level(mercenary_type, character.mercenary_experience?)?;
    let base = mercenaries
        .attributes(mercenary_type, level)
        .expect("a type with a level has attributes");
    // the mercenary only has the items it wears
    let worn = character.merc_items.iter();
    Some(raise(base.strength, base.dexterity, worn, level))
}

/// Identifier of the strength stat (`itemstatcost.txt`).
const STRENGTH: i32 = 0;
/// Identifier of the dexterity stat.
const DEXTERITY: i32 = 2;
/// Identifier of the strength per character level stat (`item_strength_perlevel`).
const STRENGTH_PER_LEVEL: i32 = 220;
/// Identifier of the dexterity per character level stat (`item_dexterity_perlevel`).
const DEXTERITY_PER_LEVEL: i32 = 221;
/// The per level stats count in eighths of the level (`op param` 3 of both stats).
const PER_LEVEL_EIGHTHS: i64 = 8;

/// The base `strength` and `dexterity` of a wearer of `level`, raised by the stats of
/// `active` items.
fn raise<'a>(
    strength: u32,
    dexterity: u32,
    active: impl Iterator<Item = &'a Item>,
    level: u8,
) -> Attributes {
    let stats: Vec<&ItemStat> = active.flat_map(stats_of).collect();
    let total = |id: i32| -> i64 {
        stats
            .iter()
            .filter(|stat| stat.id == id)
            .map(|stat| i64::from(stat.value))
            .sum()
    };
    let attribute = |base: u32, id: i32, per_level_id: i32| {
        let per_level = (total(per_level_id) * i64::from(level)).div_euclid(PER_LEVEL_EIGHTHS);
        let effective = i64::from(base) + total(id) + per_level;
        Attribute {
            base,
            effective: u32::try_from(effective.max(0)).unwrap_or(u32::MAX),
        }
    };
    Attributes {
        strength: attribute(strength, STRENGTH, STRENGTH_PER_LEVEL),
        dexterity: attribute(dexterity, DEXTERITY, DEXTERITY_PER_LEVEL),
    }
}

/// The stats an active `item` gives: its own, those of its runeword and those of the items
/// in its sockets.
fn stats_of(item: &Item) -> impl Iterator<Item = &ItemStat> {
    item.stats
        .iter()
        .chain(&item.runeword_stats)
        .chain(item.socketed.iter().flat_map(|socketed| &socketed.stats))
}

/// Whether `item` is worn on a slot whose item is in use: 1 to 10, not the other weapon set.
fn worn_in_use(item: &Item) -> bool {
    item.mode == Mode::Equipped && (1..=10).contains(&item.body_location)
}

/// Whether `item` is a charm stored in the inventory (page 0).
fn charm_of_the_inventory(tables: &CodecTables, item: &Item) -> bool {
    item.mode == Mode::Stored
        && item.page == Some(0)
        && tables
            .item(&item.code)
            .is_some_and(|base| base.category == Category::Charm)
}

#[cfg(test)]
mod tests {
    use d2r_save::character::Character;
    use d2r_save::item::{Item, ItemStat, Mode};

    use super::{Attribute, Attributes, character_attributes, mercenary_attributes};
    use crate::codec_tables::CodecTables;

    const STRENGTH: i32 = 0;
    const ENERGY: i32 = 1;
    const DEXTERITY: i32 = 2;
    const VITALITY: i32 = 3;
    const STRENGTH_PER_LEVEL: i32 = 220;
    const DEXTERITY_PER_LEVEL: i32 = 221;

    /// Stat `id` of `value`.
    fn stat(id: i32, value: i32) -> ItemStat {
        ItemStat {
            id,
            layer: 0,
            value,
        }
    }

    /// Item of base `code` with `stats`, not yet placed.
    fn item(code: &str, stats: &[(i32, i32)]) -> Item {
        Item {
            code: code.to_owned(),
            stats: stats.iter().map(|&(id, value)| stat(id, value)).collect(),
            ..Item::new(0)
        }
    }

    /// Item of base `code` with `stats`, worn on the slot `slot`.
    fn worn(code: &str, slot: u8, stats: &[(i32, i32)]) -> Item {
        Item {
            mode: Mode::Equipped,
            body_location: slot,
            ..item(code, stats)
        }
    }

    /// Item of base `code` with `stats`, stored on the page `page` (0 inventory, 3 cube, 4
    /// personal stash).
    fn stored(code: &str, page: u8, stats: &[(i32, i32)]) -> Item {
        Item {
            page: Some(page),
            ..item(code, stats)
        }
    }

    /// Character of level 50 with a base strength of 82 and a base dexterity of 40, who has
    /// `items`.
    fn character(items: Vec<Item>) -> Character {
        Character {
            level: 50,
            strength: 82,
            dexterity: 40,
            items,
            ..Character::default()
        }
    }

    /// Strength and dexterity of `character`.
    fn of(character: &Character) -> Attributes {
        character_attributes(CodecTables::game(), character)
    }

    /// Strength and dexterity of these base and effective values.
    fn attributes(strength: (u32, u32), dexterity: (u32, u32)) -> Attributes {
        Attributes {
            strength: Attribute {
                base: strength.0,
                effective: strength.1,
            },
            dexterity: Attribute {
                base: dexterity.0,
                effective: dexterity.1,
            },
        }
    }

    #[test]
    fn a_naked_character_has_its_base_values() {
        assert_eq!(of(&character(vec![])), attributes((82, 82), (40, 40)));
    }

    #[test]
    fn the_items_worn_on_the_slots_1_to_10_raise_strength_and_dexterity() {
        let items = (1..=10)
            .map(|slot| worn("cap", slot, &[(STRENGTH, 1), (DEXTERITY, 2)]))
            .collect();
        assert_eq!(of(&character(items)), attributes((82, 92), (40, 60)));
    }

    #[test]
    fn the_other_weapon_set_does_not_count() {
        let items = vec![
            worn("hax", 11, &[(STRENGTH, 5)]),
            worn("buc", 12, &[(DEXTERITY, 5)]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 82), (40, 40)));
    }

    #[test]
    fn the_charms_of_the_inventory_count_not_those_of_the_stash_or_of_the_cube() {
        let items = vec![
            // Hellfire Torch: +10 to all attributes; a small charm of +4 strength
            stored(
                "cm3",
                0,
                &[
                    (STRENGTH, 10),
                    (ENERGY, 10),
                    (DEXTERITY, 10),
                    (VITALITY, 10),
                ],
            ),
            stored("cm1", 0, &[(STRENGTH, 4)]),
            stored("cm2", 3, &[(STRENGTH, 7)]),
            stored("cm1", 4, &[(DEXTERITY, 7)]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 96), (40, 50)));
    }

    #[test]
    fn an_item_of_the_inventory_that_is_not_a_charm_does_not_count() {
        let items = vec![
            stored("rin", 0, &[(STRENGTH, 5)]),
            stored("jew", 0, &[(DEXTERITY, 5)]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 82), (40, 40)));
    }

    #[test]
    fn a_charm_out_of_a_grid_does_not_count() {
        let belt = Item {
            mode: Mode::Belt,
            page: Some(0),
            ..item("cm1", &[(STRENGTH, 5)])
        };
        let cursor = Item {
            mode: Mode::Cursor,
            page: Some(0),
            ..item("cm1", &[(STRENGTH, 5)])
        };
        let unplaced = item("cm1", &[(STRENGTH, 5)]);
        assert_eq!(
            of(&character(vec![belt, cursor, unplaced])),
            attributes((82, 82), (40, 40))
        );
    }

    #[test]
    fn an_item_stored_elsewhere_or_unknown_does_not_count() {
        let items = vec![
            stored("zzz", 0, &[(STRENGTH, 5)]),
            Item {
                mode: Mode::Stored,
                body_location: 3,
                ..item("cap", &[(STRENGTH, 5)])
            },
        ];
        assert_eq!(of(&character(items)), attributes((82, 82), (40, 40)));
    }

    #[test]
    fn the_runeword_and_the_socketed_items_of_an_active_item_count() {
        let helm = Item {
            runeword_stats: vec![stat(STRENGTH, 3)],
            socketed: vec![item("jew", &[(DEXTERITY, 9)]), item("r01", &[])],
            ..worn("cap", 1, &[(STRENGTH, 2)])
        };
        assert_eq!(of(&character(vec![helm])), attributes((82, 87), (40, 49)));
    }

    #[test]
    fn the_bonuses_of_a_set_do_not_count() {
        let helm = Item {
            set_bonus_stats: vec![vec![stat(STRENGTH, 10)], vec![stat(DEXTERITY, 10)]],
            ..worn("cap", 1, &[])
        };
        assert_eq!(of(&character(vec![helm])), attributes((82, 82), (40, 40)));
    }

    #[test]
    fn the_per_level_stats_count_in_eighths_of_the_level_of_the_character() {
        // 3/8 + 2/8 per level at level 50: 31.25, rounded down; 1/8 per level: 6.25
        let items = vec![
            worn(
                "cap",
                1,
                &[(STRENGTH_PER_LEVEL, 3), (DEXTERITY_PER_LEVEL, 1)],
            ),
            worn("amu", 2, &[(STRENGTH_PER_LEVEL, 2)]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 113), (40, 46)));
    }

    #[test]
    fn a_negative_bonus_lowers_the_value_but_not_below_zero() {
        let items = vec![
            worn("cap", 1, &[(STRENGTH, -2)]),
            worn("amu", 2, &[(DEXTERITY, -100)]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 80), (40, 0)));
    }

    #[test]
    fn the_items_of_the_mercenary_do_not_count_for_the_character() {
        let hired = Character {
            merc_items: vec![worn("cap", 1, &[(STRENGTH, 5)])],
            ..character(vec![])
        };
        assert_eq!(of(&hired), attributes((82, 82), (40, 40)));
    }

    /// Character with an act 2 mercenary of Hell (type 34) of level 94 (its experience
    /// 110 609 912, like Eikar's: base strength 206, dexterity 167), who wears `merc_items`
    /// and has `items`.
    fn hiring(merc_items: Vec<Item>, items: Vec<Item>) -> Character {
        Character {
            has_mercenary: true,
            mercenary_type: Some(34),
            mercenary_experience: Some(110_609_912),
            merc_items,
            ..character(items)
        }
    }

    #[test]
    fn a_mercenary_has_the_base_values_of_its_type_and_level() {
        assert_eq!(
            mercenary_attributes(&hiring(vec![], vec![])),
            Some(attributes((206, 206), (167, 167)))
        );
    }

    #[test]
    fn the_items_the_mercenary_wears_raise_its_values_not_the_charms_of_the_character() {
        let merc_items = vec![
            worn("cap", 1, &[(STRENGTH, 5)]),
            // 4/8 per level of the mercenary (94): 47
            worn("tbl", 3, &[(DEXTERITY_PER_LEVEL, 4)]),
        ];
        let items = vec![
            stored("cm1", 0, &[(STRENGTH, 4)]),
            worn("amu", 2, &[(DEXTERITY, 3)]),
        ];
        assert_eq!(
            mercenary_attributes(&hiring(merc_items, items)),
            Some(attributes((206, 211), (167, 214)))
        );
    }

    /// The reference character `bytes` (`backend/testdata/saves/`).
    fn reference(bytes: &[u8]) -> Character {
        d2r_save::character::read_d2s(bytes).expect("a reference save")
    }

    #[test]
    fn attributes_of_the_reference_characters() {
        // Lydia: two small charms of the inventory (+1 and +2 strength, +2 dexterity), a ring
        // (+19 dexterity) and a belt (+15 dexterity) worn; the items of her stash do not count
        let lydia = reference(include_bytes!("../../../../testdata/saves/Lydia.d2s"));
        assert_eq!(of(&lydia), attributes((29, 32), (123, 159)));
        // Eikar: a helm (+2, +2), an amulet (+5, +5) and boots (+14 strength) worn
        let eikar = reference(include_bytes!("../../../../testdata/saves/Eikar.d2s"));
        assert_eq!(of(&eikar), attributes((47, 68), (20, 27)));
        // his mercenary of level 94 wears nothing that raises them
        assert_eq!(
            mercenary_attributes(&eikar),
            Some(attributes((206, 206), (167, 167)))
        );
    }

    #[test]
    fn no_mercenary_or_an_unknown_one_has_no_values() {
        let unknown_type = Character {
            mercenary_type: Some(999),
            ..hiring(vec![], vec![])
        };
        let unknown_experience = Character {
            mercenary_experience: None,
            ..hiring(vec![], vec![])
        };
        for character in [character(vec![]), unknown_type, unknown_experience] {
            assert_eq!(mercenary_attributes(&character), None);
        }
    }
}
