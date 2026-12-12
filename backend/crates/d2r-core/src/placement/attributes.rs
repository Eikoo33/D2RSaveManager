//! Effective strength and dexterity of a wearer: its base values raised by the stats of the
//! items that are active on it, as the game counts them for the requirements of an item.
//!
//! - the character: the items it wears on slots 1 to 10 (the hands 4 and 5 hold the weapons
//!   in use; the other weapon set, on slots 11 and 12, does not count) and the charms of its
//!   inventory (not those of its personal stash or of its cube); its mercenary's items do not
//!   count;
//! - the mercenary: its base values from `hireling.txt` at its level, and the items it wears.
//!
//! An active item gives its own stats, its runeword stats, the stats of the items in its
//! sockets and the properties of the runes and gems there (`gems.txt`, by the kind of the
//! item); a set item, the lists of its own set bonuses that the active pieces of its set make
//! active, and the whole set its bonuses (`sets.txt`) by the number of active pieces: strength
//! and dexterity, and their "per character level" variants (in eighths of the level of the
//! wearer, rounded down).

use std::collections::{HashMap, HashSet};

use d2r_save::character::Character;
use d2r_save::item::{Item, ItemStat, Mode, QualityData};

use crate::codec_tables::{Category, CodecTables};
use crate::gems::{Gems, Socketed};
use crate::mercenaries::Mercenaries;
use crate::properties::{Properties, Property};
use crate::uniques_and_sets::{SetItemDef, UniquesAndSets};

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

/// The weapon set a character uses: its hands are the slots 4 and 5 (set I) or the slots 11
/// and 12 (set II).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponSet {
    /// Set I: the weapons of the slots 4 and 5.
    First,
    /// Set II: the weapons of the slots 11 and 12.
    Second,
}

/// The bonuses of the active items of a wearer, summed by stat identifier
/// (`itemstatcost.txt`), the "per character level" stats already resolved into the stat
/// they change.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatTotals(HashMap<i32, i64>);

impl StatTotals {
    /// Summed value of the stat `id`, 0 when no active item gives it.
    pub fn get(&self, id: i32) -> i64 {
        self.0.get(&id).copied().unwrap_or(0)
    }
}

/// The bonuses of the items active on `character` when it uses the weapon set `weapon_set`.
pub fn character_totals(
    tables: &CodecTables,
    character: &Character,
    weapon_set: WeaponSet,
) -> StatTotals {
    let active = character
        .items
        .iter()
        .filter(|item| worn_in_use(item, weapon_set) || charm_of_the_inventory(tables, item));
    totals(tables, active, character.level)
}

/// The bonuses of the items the mercenary of `character` wears; `None` without a mercenary,
/// or when its type or its experience is unknown.
pub fn mercenary_totals(tables: &CodecTables, character: &Character) -> Option<StatTotals> {
    let (_, level) = mercenary_level(character)?;
    Some(mercenary_items_totals(tables, character, level))
}

/// Strength and dexterity of `character`, with the bonuses of the items active on it (weapon
/// set I).
pub fn character_attributes(tables: &CodecTables, character: &Character) -> Attributes {
    let totals = character_totals(tables, character, WeaponSet::First);
    raise((character.strength, character.dexterity), &totals)
}

/// Strength and dexterity of the mercenary of `character`, with the bonuses of the items it
/// wears; `None` without a mercenary, or when its type or its experience is unknown.
pub fn mercenary_attributes(tables: &CodecTables, character: &Character) -> Option<Attributes> {
    let (mercenary_type, level) = mercenary_level(character)?;
    let base = Mercenaries::game()
        .attributes(mercenary_type, level)
        .expect("a type with a level has attributes");
    let totals = mercenary_items_totals(tables, character, level);
    Some(raise((base.strength, base.dexterity), &totals))
}

/// Type and level of the mercenary of `character`, `None` without a mercenary, or when its
/// type or its experience is unknown.
pub(crate) fn mercenary_level(character: &Character) -> Option<(u16, u8)> {
    let mercenary_type = character.mercenary_type?;
    let level = Mercenaries::game().level(mercenary_type, character.mercenary_experience?)?;
    Some((mercenary_type, level))
}

/// The bonuses of the items the mercenary of `character`, of `level`, wears: the mercenary
/// only has these items.
pub(crate) fn mercenary_items_totals(
    tables: &CodecTables,
    character: &Character,
    level: u8,
) -> StatTotals {
    totals(tables, character.merc_items.iter(), level)
}

/// Identifier of the strength stat (`itemstatcost.txt`).
const STRENGTH: i32 = 0;
/// Identifier of the dexterity stat.
const DEXTERITY: i32 = 2;
/// `op` of `itemstatcost.txt` of a stat that gives another one per character level: the
/// value × the level / 2^`op param`, added to the stat named by `op stat1` (`item_hp_perlevel`,
/// `item_strength_perlevel`, `item_resist_fire_perlevel`, `item_find_magic_perlevel`...).
const PER_LEVEL_OP: i32 = 2;

/// The base strength and dexterity `(strength, dexterity)` of a wearer raised by the bonuses
/// `totals` of its active items, never below zero.
fn raise((strength, dexterity): (u32, u32), totals: &StatTotals) -> Attributes {
    let attribute = |base: u32, id: i32| {
        let effective = i64::from(base) + totals.get(id);
        Attribute {
            base,
            effective: u32::try_from(effective.max(0)).unwrap_or(u32::MAX),
        }
    };
    Attributes {
        strength: attribute(strength, STRENGTH),
        dexterity: attribute(dexterity, DEXTERITY),
    }
}

/// The bonuses of `active` items for a wearer of `level`: their stats, the properties of the
/// runes and gems in their sockets and the bonuses of the whole sets they make, their stats
/// read in `tables`. A stat per character level (`op` 2) is summed over the items, then
/// resolved into its stat, rounded down.
fn totals<'a>(
    tables: &CodecTables,
    active: impl Iterator<Item = &'a Item>,
    level: u8,
) -> StatTotals {
    let active: Vec<&Item> = active.collect();
    let worn_pieces = set_pieces(&active);
    let mut stats: Vec<ItemStat> = active
        .iter()
        .flat_map(|item| stats_of(item).chain(own_set_bonuses(item, &worn_pieces)))
        .cloned()
        .collect();
    let properties = active
        .iter()
        .flat_map(|item| socketed_properties(tables, item))
        .chain(whole_set_bonuses(&active, &worn_pieces));
    stats.extend(properties.flat_map(|property| Properties::game().stats(tables, property)));
    let mut sums: HashMap<i32, i64> = HashMap::new();
    for stat in stats {
        *sums.entry(stat.id).or_default() += i64::from(stat.value);
    }
    let mut totals: HashMap<i32, i64> = HashMap::new();
    for (id, value) in sums {
        let (id, value) = match tables.stat(id) {
            Some(definition) if definition.op == PER_LEVEL_OP => (
                tables
                    .stat_id(&definition.op_stat1)
                    .expect("the game names the stat of a per level stat"),
                (value * i64::from(level)).div_euclid(1 << definition.op_param),
            ),
            _ => (id, value),
        };
        *totals.entry(id).or_default() += value;
    }
    StatTotals(totals)
}

/// The properties the runes and gems in the sockets of `item` give it (`gems.txt`), by the
/// kind of `item`: a weapon, a shield, otherwise an armour.
fn socketed_properties<'a>(
    tables: &CodecTables,
    item: &'a Item,
) -> impl Iterator<Item = &'static Property> + 'a {
    let kind = match tables.item(&item.code).map(|base| base.category) {
        Some(Category::Weapon) => Socketed::InWeapon,
        Some(Category::Shield) => Socketed::InShield,
        _ => Socketed::InArmor,
    };
    item.socketed
        .iter()
        .flat_map(move |child| Gems::game().properties(&child.code, kind))
}

/// The bonuses of the whole sets of the set items of `active` (`sets.txt`) that the pieces
/// `worn_pieces` make active: a partial bonus with its number of pieces worn, the full set
/// bonuses with every piece of the set.
fn whole_set_bonuses(active: &[&Item], worn_pieces: &HashSet<i32>) -> Vec<&'static Property> {
    let tables = UniquesAndSets::game();
    let sets: HashSet<&str> = active
        .iter()
        .filter_map(|item| set_row(item).and_then(|row| tables.set_item(row)))
        .map(|definition| definition.set_key.as_str())
        .collect();
    sets.into_iter()
        .flat_map(|set_key| {
            let members = tables.set_members(set_key);
            let count = members
                .iter()
                .filter(|member| worn_pieces.contains(&member.id))
                .count();
            let bonuses = tables.set_bonuses(set_key);
            let partial = bonuses
                .into_iter()
                .flat_map(|bonuses| &bonuses.partial)
                .filter(move |(pieces, _)| count >= *pieces)
                .map(|(_, property)| property);
            let full = bonuses
                .into_iter()
                .filter(move |_| count == members.len())
                .flat_map(|bonuses| &bonuses.full);
            partial.chain(full)
        })
        .collect()
}

/// The set items of `active`, each piece once (identifiers of `setitems.txt`).
fn set_pieces(active: &[&Item]) -> HashSet<i32> {
    active
        .iter()
        .filter_map(|item| set_row(item))
        .map(i32::from)
        .collect()
}

/// Row of `setitems.txt` of `item`, if it is a set item.
fn set_row(item: &Item) -> Option<u16> {
    match item.quality {
        QualityData::Set { row } => Some(row),
        _ => None,
    }
}

/// The own set bonuses of `item` (the lists of `aprop1a` to `aprop5b` it carries) that the
/// pieces `worn_pieces` make active: by `add func` 2, the list `n` with `n + 1` pieces of its
/// set worn; by `add func` 1, the list `n` with the `n`-th other piece of its set worn (in the
/// order of their identifiers); none otherwise.
fn own_set_bonuses<'a>(
    item: &'a Item,
    worn_pieces: &HashSet<i32>,
) -> impl Iterator<Item = &'a ItemStat> {
    let tables = UniquesAndSets::game();
    let definition = set_row(item).and_then(|row| tables.set_item(row));
    let active_lists: Vec<u8> = definition
        .map(|definition| {
            let members = tables.set_members(&definition.set_key);
            let worn = |member: &SetItemDef| worn_pieces.contains(&member.id);
            let count = members.iter().filter(|member| worn(member)).count();
            let others: Vec<&SetItemDef> = members
                .into_iter()
                .filter(|member| member.id != definition.id)
                .collect();
            (1..=5)
                .filter(|&number| match definition.add_func {
                    1 => others
                        .get(usize::from(number) - 1)
                        .is_some_and(|other| worn(other)),
                    2 => count > usize::from(number),
                    _ => false,
                })
                .collect()
        })
        .unwrap_or_default();
    let numbers = (1..=5u8).filter(move |number| item.set_bonus_mask & (1 << (number - 1)) != 0);
    numbers
        .zip(&item.set_bonus_stats)
        .filter(move |(number, _)| active_lists.contains(number))
        .flat_map(|(_, stats)| stats)
}

/// The stats an active `item` gives: its own, those of its runeword and those of the items
/// in its sockets.
fn stats_of(item: &Item) -> impl Iterator<Item = &ItemStat> {
    item.stats
        .iter()
        .chain(&item.runeword_stats)
        .chain(item.socketed.iter().flat_map(|socketed| &socketed.stats))
}

/// Whether `item` is worn on a slot whose item is in use with `weapon_set`: 1 to 3 and 6 to
/// 10, and the hands of the set (4 and 5, or 11 and 12).
fn worn_in_use(item: &Item, weapon_set: WeaponSet) -> bool {
    let hands = match weapon_set {
        WeaponSet::First => [4, 5],
        WeaponSet::Second => [11, 12],
    };
    item.mode == Mode::Equipped
        && match item.body_location {
            1..=3 | 6..=10 => true,
            slot => hands.contains(&slot),
        }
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
    use d2r_save::item::{Item, ItemStat, Mode, QualityData};

    use super::{
        Attribute, Attributes, WeaponSet, character_attributes, character_totals,
        mercenary_attributes, mercenary_totals, socketed_properties,
    };
    use crate::codec_tables::CodecTables;

    const STRENGTH: i32 = 0;
    const ENERGY: i32 = 1;
    const DEXTERITY: i32 = 2;
    const VITALITY: i32 = 3;
    const STRENGTH_PER_LEVEL: i32 = 220;
    const DEXTERITY_PER_LEVEL: i32 = 221;
    const LIFE: i32 = 7;
    const ATTACK_RATING: i32 = 19;
    const FIRE_RESISTANCE: i32 = 39;
    const MAGIC_FIND: i32 = 80;
    const LIFE_PER_LEVEL: i32 = 216;
    const ATTACK_RATING_PER_LEVEL: i32 = 224;
    const FIRE_RESISTANCE_PER_LEVEL: i32 = 231;
    const MAGIC_FIND_PER_LEVEL: i32 = 240;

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

    /// Set item of row `row` of `setitems.txt` and of base `code`, worn on `slot`, carrying
    /// the bonus lists `lists`: (number of the list, from 1, and its stats).
    fn set_piece(code: &str, row: u16, slot: u8, lists: &[(u8, &[(i32, i32)])]) -> Item {
        Item {
            quality: QualityData::Set { row },
            set_bonus_mask: lists
                .iter()
                .fold(0, |mask, &(number, _)| mask | 1 << (number - 1)),
            set_bonus_stats: lists
                .iter()
                .map(|&(_, stats)| stats.iter().map(|&(id, value)| stat(id, value)).collect())
                .collect(),
            ..worn(code, slot, &[])
        }
    }

    /// Cathan's Seal (row 29, a ring of Cathan's Traps, whose own bonuses come by the number
    /// of pieces worn), worn on the right ring with +10 strength in its list 1 (2 pieces) and
    /// +7 dexterity in its list 2 (3 pieces).
    fn cathans_seal() -> Item {
        set_piece(
            "rin",
            29,
            6,
            &[(1, &[(STRENGTH, 10)]), (2, &[(DEXTERITY, 7)])],
        )
    }

    #[test]
    fn the_own_bonuses_of_a_set_item_come_with_the_number_of_pieces_worn() {
        let alone = vec![cathans_seal()];
        assert_eq!(of(&character(alone)), attributes((82, 82), (40, 40)));
        // with Cathan's Sigil (28): 2 pieces
        let two = vec![cathans_seal(), set_piece("amu", 28, 2, &[])];
        assert_eq!(of(&character(two)), attributes((82, 92), (40, 40)));
        // and Cathan's Mesh (26): 3 pieces
        let three = vec![
            cathans_seal(),
            set_piece("amu", 28, 2, &[]),
            set_piece("chn", 26, 3, &[]),
        ];
        assert_eq!(of(&character(three)), attributes((82, 92), (40, 47)));
    }

    #[test]
    fn a_set_bonus_list_counts_by_its_number_not_by_its_rank() {
        // only the list 2 (3 pieces): with 2 pieces, nothing
        let seal = set_piece("rin", 29, 6, &[(2, &[(DEXTERITY, 7)])]);
        let two = vec![seal, set_piece("amu", 28, 2, &[])];
        assert_eq!(of(&character(two)), attributes((82, 82), (40, 40)));
    }

    #[test]
    fn only_the_active_pieces_of_a_set_count_and_each_piece_once() {
        let items = vec![
            cathans_seal(),
            // the same piece twice, a piece in the other weapon set, a piece in the stash,
            // a piece of another set
            set_piece("rin", 29, 7, &[]),
            set_piece("bst", 25, 11, &[]),
            Item {
                mode: Mode::Stored,
                page: Some(4),
                ..set_piece("msk", 27, 0, &[])
            },
            set_piece("bsd", 13, 4, &[]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 82), (40, 40)));
    }

    #[test]
    fn the_own_bonuses_of_civerbs_ward_come_with_each_other_piece_worn() {
        // Civerb's Ward (row 0, add func 1): its list 1 with the first other piece of
        // Civerb's Vestments (Civerb's Icon, row 1), its list 2 with the second one (Civerb's
        // Cudgel, row 2)
        let ward = || {
            set_piece(
                "lrg",
                0,
                5,
                &[(1, &[(STRENGTH, 3)]), (2, &[(DEXTERITY, 4)])],
            )
        };
        let with_cudgel = vec![ward(), set_piece("gsc", 2, 4, &[])];
        assert_eq!(of(&character(with_cudgel)), attributes((82, 82), (40, 44)));
        let with_icon = vec![ward(), set_piece("amu", 1, 2, &[])];
        assert_eq!(of(&character(with_icon)), attributes((82, 85), (40, 40)));
    }

    #[test]
    fn a_set_item_without_add_func_gives_no_own_bonus() {
        // Civerb's Cudgel (row 2): no add func, even with the whole set (whose full set
        // bonus, +15 strength, counts: not the +3 of the Cudgel's own list)
        let items = vec![
            set_piece("gsc", 2, 4, &[(1, &[(STRENGTH, 3)])]),
            set_piece("lrg", 0, 5, &[]),
            set_piece("amu", 1, 2, &[]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 97), (40, 40)));
    }

    /// Item of base `code` worn on `slot`, its sockets filled with `socketed` (codes).
    fn socketed(code: &str, slot: u8, socketed: &[&str]) -> Item {
        Item {
            socketed: socketed.iter().map(|code| item(code, &[])).collect(),
            ..worn(code, slot, &[])
        }
    }

    #[test]
    fn the_runes_in_sockets_give_their_bonuses_in_every_kind_of_item() {
        // Fal: +10 strength, Ko: +10 dexterity, in a weapon, a helm, a body armour and a shield
        let items = vec![
            socketed("hax", 4, &["r19"]),
            socketed("cap", 1, &["r18", "r19"]),
            socketed("qui", 3, &["r18"]),
            socketed("buc", 5, &["r19"]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 112), (40, 60)));
    }

    #[test]
    fn a_gem_in_a_socket_gives_no_strength_nor_dexterity() {
        let items = vec![socketed("cap", 1, &["gpy", "gpw"])];
        assert_eq!(of(&character(items)), attributes((82, 82), (40, 40)));
    }

    #[test]
    fn a_gem_gives_the_properties_of_the_kind_of_its_item() {
        // a perfect topaz: lightning damage in a weapon, magic find in an armour, lightning
        // resistance in a shield
        let codes = |code, slot| -> Vec<String> {
            socketed_properties(CodecTables::game(), &socketed(code, slot, &["gpy"]))
                .map(|property| property.code.clone())
                .collect()
        };
        assert_eq!(codes("hax", 4), ["ltng-min", "ltng-max"]);
        assert_eq!(codes("cap", 1), ["mag%"]);
        assert_eq!(codes("qui", 3), ["mag%"]);
        assert_eq!(codes("buc", 5), ["res-ltng"]);
    }

    #[test]
    fn the_runes_of_the_other_weapon_set_do_not_count() {
        let items = vec![socketed("hax", 11, &["r19"])];
        assert_eq!(of(&character(items)), attributes((82, 82), (40, 40)));
    }

    #[test]
    fn the_bonuses_of_a_whole_set_come_with_the_number_of_pieces_worn() {
        // Isenhart's Armory: +10 strength with 2 pieces, +10 dexterity with 3
        let helm = || set_piece("fhl", 16, 1, &[]);
        let armor = || set_piece("brs", 15, 3, &[]);
        let shield = || set_piece("gts", 14, 5, &[]);
        assert_eq!(of(&character(vec![helm()])), attributes((82, 82), (40, 40)));
        assert_eq!(
            of(&character(vec![helm(), armor()])),
            attributes((82, 92), (40, 40))
        );
        assert_eq!(
            of(&character(vec![helm(), armor(), shield()])),
            attributes((82, 92), (40, 50))
        );
    }

    #[test]
    fn the_full_set_bonuses_come_with_every_piece() {
        // Civerb's Vestments: +15 strength with its three pieces
        let ward = || set_piece("lrg", 0, 5, &[]);
        let icon = || set_piece("amu", 1, 2, &[]);
        let cudgel = || set_piece("gsc", 2, 4, &[]);
        assert_eq!(
            of(&character(vec![ward(), icon()])),
            attributes((82, 82), (40, 40))
        );
        assert_eq!(
            of(&character(vec![ward(), icon(), cudgel()])),
            attributes((82, 97), (40, 40))
        );
    }

    #[test]
    fn an_unknown_set_item_gives_no_own_bonus() {
        let items = vec![
            set_piece("rin", 9999, 6, &[(1, &[(STRENGTH, 3)])]),
            set_piece("amu", 9999, 2, &[]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 82), (40, 40)));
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
            mercenary_attributes(CodecTables::game(), &hiring(vec![], vec![])),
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
            mercenary_attributes(CodecTables::game(), &hiring(merc_items, items)),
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
            mercenary_attributes(CodecTables::game(), &eikar),
            Some(attributes((206, 206), (167, 167)))
        );
    }

    #[test]
    fn the_runes_and_the_set_of_the_mercenary_count_for_it_alone() {
        // the mercenary: Isenhart's helm (with Fal) and armour, +10 and +10 strength; the
        // character: Isenhart's shield, which does not make a third piece for it
        let merc_items = vec![
            Item {
                socketed: vec![item("r19", &[])],
                ..set_piece("fhl", 16, 1, &[])
            },
            set_piece("brs", 15, 3, &[]),
        ];
        let items = vec![set_piece("gts", 14, 5, &[])];
        assert_eq!(
            mercenary_attributes(CodecTables::game(), &hiring(merc_items, items)),
            Some(attributes((206, 226), (167, 167)))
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
            assert_eq!(mercenary_attributes(CodecTables::game(), &character), None);
        }
    }

    /// Bonus totals of `character` with the weapon set `weapon_set`.
    fn totals(character: &Character, weapon_set: WeaponSet) -> super::StatTotals {
        character_totals(CodecTables::game(), character, weapon_set)
    }

    #[test]
    fn the_totals_sum_every_stat_of_the_active_items() {
        let items = vec![
            worn(
                "cap",
                1,
                &[(VITALITY, 5), (LIFE, 20), (FIRE_RESISTANCE, 15)],
            ),
            worn("amu", 2, &[(LIFE, 30), (MAGIC_FIND, 25)]),
            stored("cm1", 0, &[(FIRE_RESISTANCE, 5), (MAGIC_FIND, 7)]),
            // not active: the stash
            stored("cm1", 4, &[(LIFE, 100)]),
        ];
        let totals = totals(&character(items), WeaponSet::First);
        assert_eq!(totals.get(VITALITY), 5);
        assert_eq!(totals.get(LIFE), 50);
        assert_eq!(totals.get(FIRE_RESISTANCE), 20);
        assert_eq!(totals.get(MAGIC_FIND), 32);
        assert_eq!(totals.get(ENERGY), 0);
    }

    #[test]
    fn the_totals_count_the_properties_of_the_runes_and_of_the_whole_sets() {
        // a perfect ruby in a helm: +38 life; Civerb's Vestments: full set bonuses
        let items = vec![
            socketed("cap", 1, &["gpr"]),
            set_piece("lrg", 0, 5, &[]),
            set_piece("amu", 1, 2, &[]),
            set_piece("gsc", 2, 4, &[]),
        ];
        let totals = totals(&character(items), WeaponSet::First);
        assert_eq!(totals.get(LIFE), 38);
        assert_eq!(totals.get(STRENGTH), 15);
    }

    #[test]
    fn the_per_level_stats_of_the_totals_go_to_their_stat_by_the_level() {
        // at level 50: life 3/8 + 2/8 per level (31.25), attack rating 3/2 per level (75),
        // fire resistance 1/8 per level (6.25), magic find 4/8 per level (25)
        let items = vec![
            worn(
                "cap",
                1,
                &[
                    (LIFE_PER_LEVEL, 3),
                    (ATTACK_RATING_PER_LEVEL, 3),
                    (FIRE_RESISTANCE_PER_LEVEL, 1),
                ],
            ),
            worn("amu", 2, &[(LIFE_PER_LEVEL, 2), (LIFE, 10)]),
            stored("cm1", 0, &[(MAGIC_FIND_PER_LEVEL, 4)]),
        ];
        let totals = totals(&character(items), WeaponSet::First);
        assert_eq!(totals.get(LIFE), 41);
        assert_eq!(totals.get(ATTACK_RATING), 75);
        assert_eq!(totals.get(FIRE_RESISTANCE), 6);
        assert_eq!(totals.get(MAGIC_FIND), 25);
        // the per level stats themselves are resolved
        assert_eq!(totals.get(LIFE_PER_LEVEL), 0);
        assert_eq!(totals.get(MAGIC_FIND_PER_LEVEL), 0);
    }

    #[test]
    fn the_second_weapon_set_uses_the_hands_of_the_slots_11_and_12() {
        let items = vec![
            worn("cap", 1, &[(LIFE, 1)]),
            worn("hax", 4, &[(LIFE, 10)]),
            worn("buc", 5, &[(LIFE, 100)]),
            worn("hax", 11, &[(LIFE, 1000)]),
            worn("buc", 12, &[(LIFE, 10_000)]),
        ];
        let hired = character(items);
        assert_eq!(totals(&hired, WeaponSet::First).get(LIFE), 111);
        assert_eq!(totals(&hired, WeaponSet::Second).get(LIFE), 11_001);
    }

    #[test]
    fn the_pieces_of_a_set_count_by_the_weapon_set_in_use() {
        // Civerb's Cudgel on the second weapon set: the whole set with the set II only
        let items = vec![
            set_piece("lrg", 0, 5, &[]),
            set_piece("amu", 1, 2, &[]),
            set_piece("gsc", 2, 11, &[]),
        ];
        let hired = character(items);
        assert_eq!(totals(&hired, WeaponSet::First).get(STRENGTH), 0);
        // the Ward on slot 5 is not in use with the set II: two pieces, no full set bonus
        assert_eq!(totals(&hired, WeaponSet::Second).get(STRENGTH), 0);
        let both_hands = vec![
            set_piece("lrg", 0, 12, &[]),
            set_piece("amu", 1, 2, &[]),
            set_piece("gsc", 2, 11, &[]),
        ];
        let hired = character(both_hands);
        assert_eq!(totals(&hired, WeaponSet::First).get(STRENGTH), 0);
        assert_eq!(totals(&hired, WeaponSet::Second).get(STRENGTH), 15);
    }

    #[test]
    fn the_totals_of_the_mercenary_are_those_of_the_items_it_wears() {
        let merc_items = vec![
            worn("cap", 1, &[(LIFE, 20)]),
            // 4/8 per level of the mercenary (94): 47
            worn("tbl", 3, &[(MAGIC_FIND_PER_LEVEL, 4)]),
        ];
        let items = vec![stored("cm1", 0, &[(LIFE, 4)])];
        let totals = mercenary_totals(CodecTables::game(), &hiring(merc_items, items))
            .expect("a known mercenary");
        assert_eq!(totals.get(LIFE), 20);
        assert_eq!(totals.get(MAGIC_FIND), 47);
        assert_eq!(
            mercenary_totals(CodecTables::game(), &character(vec![])),
            None
        );
    }
}
