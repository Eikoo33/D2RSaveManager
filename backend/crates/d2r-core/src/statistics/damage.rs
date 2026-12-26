//! Damage of a mercenary, as the mercenary panel of the game shows it: its physical damage
//! and the elemental damages of the items it wears, each with the detail of its sources.

use d2r_save::character::Character;
use d2r_save::item::Item;

use super::Source;
use crate::codec_tables::{Category, CodecTables, ItemBase};
use crate::describe::stats;
use crate::game_mode::GameKind;
use crate::mercenaries::Mercenaries;
use crate::placement::attributes::{
    DetailedTotals, ItemSource, mercenary_counted, mercenary_items_detailed_totals, mercenary_level,
};

/// The kind of a damage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageKind {
    /// Physical damage.
    Physical,
    /// Fire damage.
    Fire,
    /// Cold damage.
    Cold,
    /// Lightning damage.
    Lightning,
    /// Poison damage, in total over its length.
    Poison,
    /// Magic damage.
    Magic,
}

/// A part of a damage: what `source` gives to its minimum and its maximum.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DamagePart {
    /// Where the part comes from.
    pub source: Source,
    /// The part of the minimum.
    pub min: i64,
    /// The part of the maximum.
    pub max: i64,
}

/// A damage of a kind, and its parts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Damage {
    /// The kind of the damage.
    pub kind: DamageKind,
    /// The minimum.
    pub min: i64,
    /// The maximum.
    pub max: i64,
    /// The length of a poison damage, in seconds; `None` for the other kinds.
    pub seconds: Option<i64>,
    /// The parts, adding up to the minimum and to the maximum; none at 0 on both.
    pub detail: Vec<DamagePart>,
}

/// The damages of the mercenary of `character`; `None` without a mercenary, or when its type
/// or its experience is unknown.
pub fn mercenary_damage(kind: GameKind, character: &Character) -> Option<Vec<Damage>> {
    let tables = CodecTables::game(kind);
    let (mercenary_type, level) = mercenary_level(kind, character)?;
    let attributes = Mercenaries::game(kind)
        .attributes(mercenary_type, level)
        .expect("a type with a level has attributes");
    let detailed = mercenary_items_detailed_totals(kind, character, (mercenary_type, level));
    let counted = mercenary_counted(kind, character, (mercenary_type, level));
    // a mercenary holds one weapon
    let weapon = weapons(tables, &counted, HANDS).into_iter().next();
    let wearer = Wearer {
        level,
        strength: attributes.strength,
        dexterity: attributes.dexterity,
        damage: attributes.damage,
        attribute_bonuses: weapon.as_ref().map_or((0, 0), Weapon::attribute_bonuses),
        weapon: weapon.map(|weapon| (weapon.index, weapon.damage())),
    };
    Some(damages(tables, &wearer, &detailed))
}

/// What the damages of a wearer come from, besides the bonuses of its items.
struct Wearer {
    level: u8,
    /// Strength without the items.
    strength: u32,
    /// Dexterity without the items.
    dexterity: u32,
    /// Its own minimum and maximum damage, added to those of its weapon.
    damage: (u32, u32),
    /// The percents of damage 100 points of strength and of dexterity give.
    attribute_bonuses: (u32, u32),
    /// The weapon in its hands: its index in the items of the wearer, and its base damage.
    weapon: Option<(usize, (i64, i64))>,
}

/// The damages of `wearer` with the bonuses `detailed` of its items, the stats read in
/// `tables`: those that are not 0, in the order of the game.
fn damages(tables: &CodecTables, wearer: &Wearer, detailed: &DetailedTotals) -> Vec<Damage> {
    let mut damages = vec![physical(tables, wearer, detailed)];
    let [fire, cold, lightning, magic] =
        ELEMENTS.map(|(kind, min, max)| elemental(tables, detailed, kind, (min, max)));
    damages.extend([fire, cold, lightning, poison(tables, detailed), magic]);
    damages.retain(|damage| damage.min != 0 || damage.max != 0);
    damages
}

/// The elemental damages without length, in the order of the game (the poison between the
/// lightning and the magic), and their minimum and
/// maximum stats (`itemstatcost.txt`).
const ELEMENTS: [(DamageKind, &str, &str); 4] = [
    (DamageKind::Fire, "firemindam", "firemaxdam"),
    (DamageKind::Cold, "coldmindam", "coldmaxdam"),
    (DamageKind::Lightning, "lightmindam", "lightmaxdam"),
    (DamageKind::Magic, "magicmindam", "magicmaxdam"),
];

/// The damage of `kind` the sources of `detailed` give by their stats `(min, max)`, read in
/// `tables`: their sum.
fn elemental(
    tables: &CodecTables,
    detailed: &DetailedTotals,
    kind: DamageKind,
    (min, max): (&str, &str),
) -> Damage {
    let id = |name: &str| tables.stat_id(name).expect("a stat of the game");
    let (min_id, max_id) = (id(min), id(max));
    let lines: Vec<(Source, i64, i64)> = detailed
        .sources
        .iter()
        .map(|source| {
            (
                Source::from(source.source.clone()),
                source.totals.get(min_id),
                source.totals.get(max_id),
            )
        })
        .collect();
    let (min, max) = sums(&lines);
    Damage {
        kind,
        min,
        max,
        seconds: None,
        detail: parts(lines),
    }
}

/// A weapon in a hand of a wearer: its index in the items of the wearer and its base.
struct Weapon<'a> {
    index: usize,
    base: &'a ItemBase,
    ethereal: bool,
}

impl Weapon<'_> {
    /// The base damage of the weapon as a mercenary holds it: in both hands for a weapon of
    /// both hands (`2handed`) but a sword a barbarian holds in one hand (`1or2handed`),
    /// otherwise in one hand; half more for an ethereal weapon, rounded down.
    fn damage(&self) -> (i64, i64) {
        let (min, max) = if self.base.two_handed && !self.base.one_or_two_handed {
            self.base.two_hand_damage
        } else {
            self.base.one_hand_damage
        };
        let ethereal = |damage: u32| {
            let damage = i64::from(damage);
            if self.ethereal {
                damage * 3 / 2
            } else {
                damage
            }
        };
        (ethereal(min), ethereal(max))
    }

    /// The percents of damage 100 points of strength and of dexterity give with the weapon
    /// (`StrBonus` and `DexBonus` of `weapons.txt`).
    fn attribute_bonuses(&self) -> (u32, u32) {
        (self.base.strength_bonus, self.base.dexterity_bonus)
    }
}

/// The weapons on the slots `hands` among the items `counted` of a wearer (those it can use,
/// with their index), their base read in `tables`.
fn weapons<'a>(
    tables: &'a CodecTables,
    counted: &[(usize, &Item)],
    hands: [u8; 2],
) -> Vec<Weapon<'a>> {
    counted
        .iter()
        .filter(|(_, item)| hands.contains(&item.body_location))
        .filter_map(|&(index, item)| {
            tables
                .item(&item.code)
                .filter(|base| base.category == Category::Weapon)
                .map(|base| Weapon {
                    index,
                    base,
                    ethereal: item.flags.is_ethereal(),
                })
        })
        .collect()
}

/// The physical damage of `wearer` with the bonuses `detailed` of its items, the stats read
/// in `tables`: its own damage, then each source with its flat damage (its maximum damage per
/// level resolved; the weapon with its base damage raised by its own enhanced damage), all
/// raised by the strength and dexterity bonuses and by the enhanced damage of the sources
/// other than the weapon, rounded down once.
fn physical(tables: &CodecTables, wearer: &Wearer, detailed: &DetailedTotals) -> Damage {
    let id = |name: &str| tables.stat_id(name).expect("a stat of the game");
    let (min_id, max_id) = (id("mindamage"), id("maxdamage"));
    let (enhanced_min, enhanced_max) = (id("item_mindamage_percent"), id("item_maxdamage_percent"));
    // `op` 4: the value × the level / 2^`op param`, added to the maximum damage
    let per_level = tables
        .stat(id("item_maxdamage_perlevel"))
        .expect("a stat of the game");
    let mut lines = vec![(
        Source::Base,
        i64::from(wearer.damage.0),
        i64::from(wearer.damage.1),
    )];
    // the enhanced damage of the sources other than the weapon, on the minimum and the maximum
    let mut percent = (0, 0);
    for source in &detailed.sources {
        let totals = &source.totals;
        let (mut min, mut max) = (
            totals.get(min_id),
            totals.get(max_id)
                + (totals.get(per_level.id) * i64::from(wearer.level))
                    .div_euclid(1 << per_level.op_param),
        );
        let enhanced = (totals.get(enhanced_min), totals.get(enhanced_max));
        match wearer
            .weapon
            .filter(|&(index, _)| source.source == ItemSource::Item { index })
        {
            Some((_, (base_min, base_max))) => {
                min += enhance(base_min, enhanced.0);
                max += enhance(base_max, enhanced.1);
            }
            None => percent = (percent.0 + enhanced.0, percent.1 + enhanced.1),
        }
        lines.push((Source::from(source.source.clone()), min, max));
    }
    // the percent an attribute gives: its bonus × the attribute with the items / 100
    let percent_of = |bonus: u32, base: u32, name: &str| {
        let attribute = i64::from(base) + detailed.total.get(id(name));
        (i64::from(bonus) * attribute).div_euclid(100)
    };
    let (strength_bonus, dexterity_bonus) = wearer.attribute_bonuses;
    let strength = percent_of(strength_bonus, wearer.strength, "strength");
    let dexterity = percent_of(dexterity_bonus, wearer.dexterity, "dexterity");
    let (sum_min, sum_max) = sums(&lines);
    let share = |(min, max): (i64, i64)| {
        (
            (sum_min * min).div_euclid(100),
            (sum_max * max).div_euclid(100),
        )
    };
    for (source, percent) in [
        (Source::Strength, (strength, strength)),
        (Source::Dexterity, (dexterity, dexterity)),
        (Source::Percent, percent),
    ] {
        let (min, max) = share(percent);
        lines.push((source, min, max));
    }
    let attributes = strength + dexterity;
    let (min, max) = (
        enhance(sum_min, attributes + percent.0),
        enhance(sum_max, attributes + percent.1),
    );
    let (lines_min, lines_max) = sums(&lines);
    lines.push((Source::Rounding, min - lines_min, max - lines_max));
    Damage {
        kind: DamageKind::Physical,
        min,
        max,
        seconds: None,
        detail: parts(lines),
    }
}

/// `value` raised by `percent` %, rounded down.
fn enhance(value: i64, percent: i64) -> i64 {
    (value * (100 + percent)).div_euclid(100)
}

/// The sums of the minimum and of the maximum parts of `lines`.
fn sums(lines: &[(Source, i64, i64)]) -> (i64, i64) {
    lines
        .iter()
        .fold((0, 0), |(min, max), (_, part_min, part_max)| {
            (min + part_min, max + part_max)
        })
}

/// The parts `lines`, those at 0 on both bounds left out.
fn parts(lines: Vec<(Source, i64, i64)>) -> Vec<DamagePart> {
    lines
        .into_iter()
        .filter(|&(_, min, max)| min != 0 || max != 0)
        .map(|(source, min, max)| DamagePart { source, min, max })
        .collect()
}

/// The poison damage the sources of `detailed` give, read in `tables`: for each source, its
/// damage per frame (in 256ths) over its length, as its card shows it (rounded half up); in
/// total, their sum over the average of their lengths, in seconds (25 frames), rounded down.
fn poison(tables: &CodecTables, detailed: &DetailedTotals) -> Damage {
    let id = |name: &str| tables.stat_id(name).expect("a stat of the game");
    let (min_id, max_id, length_id) = (id("poisonmindam"), id("poisonmaxdam"), id("poisonlength"));
    let mut lengths = Vec::new();
    let lines: Vec<(Source, i64, i64)> = detailed
        .sources
        .iter()
        .map(|source| {
            let totals = &source.totals;
            let length = totals.get(length_id);
            if length > 0 {
                lengths.push(length);
            }
            let over_length = |id: i32| {
                let value = |value: i64| i32::try_from(value).expect("a stat of 32 bits");
                stats::poison(value(totals.get(id)), value(length))
            };
            (
                Source::from(source.source.clone()),
                over_length(min_id),
                over_length(max_id),
            )
        })
        .collect();
    let (min, max) = sums(&lines);
    let frames: i64 = lengths.iter().sum();
    Damage {
        kind: DamageKind::Poison,
        min,
        max,
        seconds: frames
            .checked_div(FRAMES_PER_SECOND * i64::try_from(lengths.len()).expect("a few sources")),
        detail: parts(lines),
    }
}

/// Frames of the game in a second.
const FRAMES_PER_SECOND: i64 = 25;

/// The slots of the hands, where a mercenary holds its weapon.
const HANDS: [u8; 2] = [4, 5];

#[cfg(test)]
mod tests {
    use d2r_save::character::Character;
    use d2r_save::item::{FLAG_ETHEREAL, Item, ItemFlags, ItemStat, Mode, QualityData};

    use super::{Damage, DamageKind, DamagePart, mercenary_damage};
    use crate::codec_tables::CodecTables;
    use crate::game_mode::GameKind;
    use crate::statistics::Source;

    /// A desert mercenary of act 2 in Hell (type 34) of level 94, strength 206 and dexterity
    /// 167, damage 67–74 (`hireling.txt`: 48–55 + 8 × 19 / 8 from level 75), wearing `items`.
    fn hiring(items: Vec<Item>) -> Character {
        Character {
            has_mercenary: true,
            mercenary_type: Some(34),
            mercenary_experience: Some(110_609_912),
            merc_items: items,
            ..Character::default()
        }
    }

    /// The damages of the mercenary of `character`.
    fn damages(character: &Character) -> Vec<Damage> {
        mercenary_damage(GameKind::Warlock, character).expect("a known mercenary")
    }

    /// `itemstatcost.txt`
    const STRENGTH: i32 = 0;
    const LEVEL_REQUIREMENT: i32 = 92;
    const ENHANCED_MAX_DAMAGE: i32 = 17;
    const ENHANCED_MIN_DAMAGE: i32 = 18;
    const MAX_DAMAGE: i32 = 22;
    const SECONDARY_MAX_DAMAGE: i32 = 24;
    const THROW_MAX_DAMAGE: i32 = 160;
    const MAX_DAMAGE_PER_LEVEL: i32 = 218;
    const FIRE_MIN: i32 = 48;
    const FIRE_MAX: i32 = 49;
    const LIGHTNING_MIN: i32 = 50;
    const LIGHTNING_MAX: i32 = 51;
    const MAGIC_MIN: i32 = 52;
    const MAGIC_MAX: i32 = 53;
    const COLD_MIN: i32 = 54;
    const COLD_MAX: i32 = 55;
    const POISON_MIN: i32 = 57;
    const POISON_MAX: i32 = 58;
    const POISON_LENGTH: i32 = 59;

    /// Identifiers of the stats of the tests, checked by their name.
    #[test]
    fn the_stats_of_the_tests_are_those_of_the_game() {
        let tables = CodecTables::game(GameKind::Warlock);
        for (id, name) in [
            (STRENGTH, "strength"),
            (LEVEL_REQUIREMENT, "item_levelreq"),
            (ENHANCED_MAX_DAMAGE, "item_maxdamage_percent"),
            (ENHANCED_MIN_DAMAGE, "item_mindamage_percent"),
            (MAX_DAMAGE, "maxdamage"),
            (SECONDARY_MAX_DAMAGE, "secondary_maxdamage"),
            (THROW_MAX_DAMAGE, "item_throw_maxdamage"),
            (MAX_DAMAGE_PER_LEVEL, "item_maxdamage_perlevel"),
            (FIRE_MIN, "firemindam"),
            (FIRE_MAX, "firemaxdam"),
            (LIGHTNING_MIN, "lightmindam"),
            (LIGHTNING_MAX, "lightmaxdam"),
            (MAGIC_MIN, "magicmindam"),
            (MAGIC_MAX, "magicmaxdam"),
            (COLD_MIN, "coldmindam"),
            (COLD_MAX, "coldmaxdam"),
            (POISON_MIN, "poisonmindam"),
            (POISON_MAX, "poisonmaxdam"),
            (POISON_LENGTH, "poisonlength"),
        ] {
            assert_eq!(tables.stat_id(name), Some(id), "{name}");
        }
    }

    /// Item of base `code` with `stats`, worn on the slot `slot`.
    fn worn(code: &str, slot: u8, stats: &[(i32, i32)]) -> Item {
        Item {
            code: code.to_owned(),
            stats: stats
                .iter()
                .map(|&(id, value)| ItemStat {
                    id,
                    layer: 0,
                    value,
                })
                .collect(),
            mode: Mode::Equipped,
            body_location: slot,
            ..Item::new(0)
        }
    }

    /// The stats of "+`percent`% Enhanced Damage" and "+`max` to Maximum Damage", as the game
    /// saves them in a weapon.
    fn enhanced(percent: i32, max: i32) -> [(i32, i32); 5] {
        [
            (ENHANCED_MAX_DAMAGE, percent),
            (ENHANCED_MIN_DAMAGE, percent),
            (MAX_DAMAGE, max),
            (SECONDARY_MAX_DAMAGE, max),
            (THROW_MAX_DAMAGE, max),
        ]
    }

    /// The physical damage of `character`, its minimum, its maximum and its parts.
    fn physical(character: &Character) -> (i64, i64, Vec<DamagePart>) {
        let damage = damages(character).swap_remove(0);
        assert_eq!(damage.kind, DamageKind::Physical);
        (damage.min, damage.max, damage.detail)
    }

    /// A part of `source`.
    fn part(source: Source, min: i64, max: i64) -> DamagePart {
        DamagePart { source, min, max }
    }

    #[test]
    fn a_mercenary_without_items_has_the_damage_of_its_type() {
        assert_eq!(
            damages(&hiring(Vec::new())),
            [Damage {
                kind: DamageKind::Physical,
                min: 67,
                max: 74,
                seconds: None,
                detail: vec![part(Source::Base, 67, 74)],
            }]
        );
    }

    #[test]
    fn a_weapon_the_mercenary_cannot_use_gives_no_damage() {
        // a spear that requires the level 95, beyond the mercenary of level 94
        let spear = worn("spr", 4, &[(LEVEL_REQUIREMENT, 95)]);
        assert_eq!(damages(&hiring(vec![spear])), damages(&hiring(Vec::new())));
    }

    #[test]
    fn a_weapon_adds_its_enhanced_damage_and_the_strength_bonus_of_its_type() {
        // Thresher: 12–141 in both hands, 1 % per point of strength; +200 % and +10 maximum
        let thresher = worn("7s8", 4, &enhanced(200, 10));
        // 12 × 300 % = 36, 141 × 300 % + 10 = 433; (67 + 36) × 206 % = 212.18, (74 + 433) ×
        // 206 % = 1044.42; (67 + 36) × 306 % = 315.18, (74 + 433) × 306 % = 1551.42
        assert_eq!(
            physical(&hiring(vec![thresher])),
            (
                315,
                1551,
                vec![
                    part(Source::Base, 67, 74),
                    part(Source::Item { index: 0 }, 36, 433),
                    part(Source::Strength, 212, 1044),
                ]
            )
        );
    }

    #[test]
    fn a_one_handed_weapon_and_a_sword_of_both_hands_give_their_damage_in_one_hand() {
        let physical_with = |code: &str| physical(&hiring(vec![worn(code, 4, &[])]));
        // Berserker Axe: 24–71; (67 + 24) × 306 % = 278.46, (74 + 71) × 306 % = 443.7
        assert_eq!(
            physical_with("7wa"),
            (
                278,
                443,
                vec![
                    part(Source::Base, 67, 74),
                    part(Source::Item { index: 0 }, 24, 71),
                    part(Source::Strength, 187, 298),
                ]
            )
        );
        // Colossal Sword: 26–70 in one hand (61–121 in both): (67 + 26) × 306 % = 284.58,
        // (74 + 70) × 306 % = 440.64
        assert_eq!(
            physical_with("7fb"),
            (
                284,
                440,
                vec![
                    part(Source::Base, 67, 74),
                    part(Source::Item { index: 0 }, 26, 70),
                    part(Source::Strength, 191, 296),
                ]
            )
        );
    }

    #[test]
    fn an_ethereal_weapon_has_half_more_base_damage_before_its_enhanced_damage() {
        let thresher = Item {
            flags: ItemFlags::new(FLAG_ETHEREAL),
            ..worn("7s8", 4, &enhanced(100, 0))
        };
        // 12 × 3 / 2 = 18 and 141 × 3 / 2 = 211.5, rounded down, then raised by 100 %: 36–422;
        // (67 + 36) × 306 % = 315.18, (74 + 422) × 306 % = 1517.76
        assert_eq!(
            physical(&hiring(vec![thresher])),
            (
                315,
                1517,
                vec![
                    part(Source::Base, 67, 74),
                    part(Source::Item { index: 0 }, 36, 422),
                    part(Source::Strength, 212, 1021),
                ]
            )
        );
    }

    #[test]
    fn the_other_items_add_their_damage_and_their_enhanced_damage_to_the_attribute_bonuses() {
        // Dagger: 1–4, 0.75 % per point of strength and of dexterity
        let dagger = worn("dgr", 4, &[]);
        // a cap of +49 % enhanced damage, +3 maximum damage and +10 strength
        let mut stats = enhanced(49, 3).to_vec();
        stats.push((STRENGTH, 10));
        let cap = worn("cap", 1, &stats);
        // (67 + 0 + 1, 74 + 3 + 4) = (68, 81); strength 216: 162 %; dexterity 167: 125.25 %,
        // rounded down; 68 × 162 % = 110.16, 81 × 162 % = 131.22; 68 × 125 % = 85,
        // 81 × 125 % = 101.25; 68 × 49 % = 33.32, 81 × 49 % = 39.69; in total
        // 68 × 436 % = 296.48 and 81 × 436 % = 353.16: the parts rounded down on their own
        // miss 1 on the maximum
        assert_eq!(
            physical(&hiring(vec![dagger, cap])),
            (
                296,
                353,
                vec![
                    part(Source::Base, 67, 74),
                    part(Source::Item { index: 1 }, 0, 3),
                    part(Source::Item { index: 0 }, 1, 4),
                    part(Source::Strength, 110, 131),
                    part(Source::Dexterity, 85, 101),
                    part(Source::Percent, 33, 39),
                    part(Source::Rounding, 0, 1),
                ]
            )
        );
    }

    #[test]
    fn a_shield_is_not_a_weapon() {
        // Buckler on the left hand, Berserker Axe on the right one: as in the test above
        let items = vec![worn("buc", 5, &[]), worn("7wa", 4, &[])];
        assert_eq!(
            physical(&hiring(items)),
            (
                278,
                443,
                vec![
                    part(Source::Base, 67, 74),
                    part(Source::Item { index: 1 }, 24, 71),
                    part(Source::Strength, 187, 298),
                ]
            )
        );
    }

    #[test]
    fn a_maximum_damage_per_level_follows_the_level_of_the_mercenary() {
        // +4/8 maximum damage per level, at level 94: 47; no weapon, no attribute bonus
        let cap = worn("cap", 1, &[(MAX_DAMAGE_PER_LEVEL, 4)]);
        assert_eq!(
            physical(&hiring(vec![cap])),
            (
                67,
                121,
                vec![
                    part(Source::Base, 67, 74),
                    part(Source::Item { index: 0 }, 0, 47),
                ]
            )
        );
    }

    /// A damage of `kind` without length, from `detail`.
    fn elemental(kind: DamageKind, min: i64, max: i64, detail: Vec<DamagePart>) -> Damage {
        Damage {
            kind,
            min,
            max,
            seconds: None,
            detail,
        }
    }

    #[test]
    fn the_elemental_damages_of_every_item_add_up_by_element_in_the_order_of_the_game() {
        let axe = worn(
            "7wa",
            4,
            &[
                (FIRE_MIN, 2),
                (FIRE_MAX, 3),
                (LIGHTNING_MIN, 1),
                (LIGHTNING_MAX, 40),
                (COLD_MIN, 5),
                (COLD_MAX, 9),
            ],
        );
        // a jewel of fire and magic damage in the sockets of a cap
        let jewel = Item {
            mode: Mode::Other(6),
            ..worn(
                "jew",
                0,
                &[
                    (FIRE_MIN, 10),
                    (FIRE_MAX, 20),
                    (MAGIC_MIN, 3),
                    (MAGIC_MAX, 5),
                ],
            )
        };
        let cap = Item {
            socketed: vec![jewel],
            ..worn("cap", 1, &[])
        };
        // the sources by slot: the cap (index 1), then the axe (index 0)
        let (axe_source, cap_source) = (Source::Item { index: 0 }, Source::Item { index: 1 });
        let damages = damages(&hiring(vec![axe, cap]));
        assert_eq!(damages[0].kind, DamageKind::Physical);
        assert_eq!(
            damages[1..],
            [
                elemental(
                    DamageKind::Fire,
                    12,
                    23,
                    vec![
                        part(cap_source.clone(), 10, 20),
                        part(axe_source.clone(), 2, 3)
                    ]
                ),
                elemental(DamageKind::Cold, 5, 9, vec![part(axe_source.clone(), 5, 9)]),
                elemental(DamageKind::Lightning, 1, 40, vec![part(axe_source, 1, 40)]),
                elemental(DamageKind::Magic, 3, 5, vec![part(cap_source, 3, 5)]),
            ]
        );
    }

    #[test]
    fn a_damage_of_a_maximum_alone_is_kept() {
        // +7 maximum fire damage, as a fire damage per level gives
        let cap = worn("cap", 1, &[(FIRE_MAX, 7)]);
        assert_eq!(
            damages(&hiring(vec![cap]))[1..],
            [elemental(
                DamageKind::Fire,
                0,
                7,
                vec![part(Source::Item { index: 0 }, 0, 7)]
            )]
        );
    }

    #[test]
    fn the_poison_damages_add_up_over_their_length_and_their_lengths_are_averaged() {
        // 256–512 per frame in 256ths over 75 frames: 75–150 in 3 seconds
        let axe = worn(
            "7wa",
            4,
            &[(POISON_MIN, 256), (POISON_MAX, 512), (POISON_LENGTH, 75)],
        );
        // 100 per frame over 125 frames: 48.8, rounded half up, in 5 seconds
        let cap = worn(
            "cap",
            1,
            &[
                (POISON_MIN, 100),
                (POISON_MAX, 100),
                (POISON_LENGTH, 125),
                (MAGIC_MIN, 1),
                (MAGIC_MAX, 2),
            ],
        );
        // a belt without poison: no length to average
        let belt = worn("lbl", 8, &[]);
        let damages = damages(&hiring(vec![axe, cap, belt]));
        assert_eq!(
            damages[1..],
            [
                Damage {
                    kind: DamageKind::Poison,
                    min: 124,
                    max: 199,
                    // (75 + 125) / 2 frames, 25 per second
                    seconds: Some(4),
                    detail: vec![
                        part(Source::Item { index: 1 }, 49, 49),
                        part(Source::Item { index: 0 }, 75, 150),
                    ],
                },
                elemental(
                    DamageKind::Magic,
                    1,
                    2,
                    vec![part(Source::Item { index: 1 }, 1, 2)]
                ),
            ]
        );
    }

    /// Set item of row `row` of `setitems.txt` and of base `code`, worn on `slot`, with
    /// `stats` in its own set bonus list 1.
    fn set_piece(code: &str, row: u16, slot: u8, stats: &[(i32, i32)]) -> Item {
        let own = worn(code, slot, stats).stats;
        Item {
            quality: QualityData::Set { row },
            set_bonus_mask: u8::from(!own.is_empty()),
            set_bonus_stats: vec![own],
            ..worn(code, slot, &[])
        }
    }

    #[test]
    fn the_set_bonuses_add_their_damage() {
        // Hsarus' Defense, whole: +5 maximum damage (`dmg-max`); the own bonus list 1 of the
        // boots, active with 2 pieces worn: +4 maximum damage
        let items = vec![
            set_piece("mbt", 3, 9, &[(MAX_DAMAGE, 4)]),
            set_piece("buc", 4, 5, &[]),
            set_piece("mbl", 5, 8, &[]),
        ];
        assert_eq!(
            physical(&hiring(items)),
            (
                67,
                83,
                vec![
                    part(Source::Base, 67, 74),
                    part(Source::OwnSetBonus { index: 0 }, 0, 4),
                    part(
                        Source::SetBonus {
                            set_key: "Hsarus' Defense".to_owned(),
                            pieces: 3
                        },
                        0,
                        5
                    ),
                ]
            )
        );
    }

    /// The reference character `bytes` (`backend/testdata/saves/`).
    fn reference(bytes: &[u8]) -> Character {
        d2r_save::character::read_d2s(bytes).expect("a reference save")
    }

    /// Ilda's mercenary, a desert mercenary of act 2 in Hell (type 12) of level 90: damage
    /// 63–70 (48–55 + 8 × 15 / 8), strength 199 + 26 (Andariel's Visage) + 5 (Insight);
    /// its weapon, an ethereal Colossus Voulge (17–165 in both hands, 1 % per point of
    /// strength) of Insight (+233 % enhanced damage; Ral: 5–30 fire damage; Tal: 75 poison
    /// damage in 5 seconds; Sol: +9 minimum damage): 25 × 333 % + 9 = 92, 247 × 333 % = 822.
    /// Eikar's mercenary wears nothing.
    #[test]
    fn damages_of_the_reference_mercenaries() {
        let ilda = reference(include_bytes!("../../../../testdata/saves/Ilda.d2s"));
        let insight = Source::Item { index: 2 };
        assert_eq!(
            damages(&ilda),
            [
                Damage {
                    kind: DamageKind::Physical,
                    // (63 + 92) × 330 % = 511.5, (70 + 822) × 330 % = 2943.6
                    min: 511,
                    max: 2943,
                    seconds: None,
                    detail: vec![
                        part(Source::Base, 63, 70),
                        part(insight.clone(), 92, 822),
                        part(Source::Strength, 356, 2051),
                    ],
                },
                elemental(DamageKind::Fire, 5, 30, vec![part(insight.clone(), 5, 30)]),
                Damage {
                    kind: DamageKind::Poison,
                    min: 75,
                    max: 75,
                    seconds: Some(5),
                    detail: vec![part(insight, 75, 75)],
                },
            ]
        );
        let eikar = reference(include_bytes!("../../../../testdata/saves/Eikar.d2s"));
        assert_eq!(
            damages(&eikar),
            damages(&hiring(Vec::new())),
            "a naked mercenary of type 34 and level 94"
        );
    }

    #[test]
    fn a_character_without_a_known_mercenary_has_no_mercenary_damage() {
        assert_eq!(
            mercenary_damage(GameKind::Warlock, &Character::default()),
            None
        );
    }
}
