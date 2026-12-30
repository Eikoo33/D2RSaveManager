//! Rolls of a unique item, a set item or a runeword: for each value the game picked when it made
//! the item, the value the item holds and the range the tables give it.

use d2r_game_data::codec_tables::ItemBase;
use d2r_game_data::item_stat::ItemStat;
use d2r_game_data::language::Language;
use d2r_game_data::properties::Property;
use d2r_game_data::properties::ranges::{Carrier, Roll};
use d2r_save::item::{Item, QualityData};
use serde::Serialize;

use super::item_describer::ItemDescriber;
use super::stats::{Properties, StatKey};

/// Where the card of the item shows a value picked by the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RollPlace {
    /// A line of `DescribedItem.properties`.
    Properties,
    /// A line of `DescribedItem.setBonuses`.
    SetBonuses,
    /// The number of sockets, `DescribedItem.sockets`.
    Sockets,
}

/// A value the game picked between two bounds when it made the item.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RolledValue {
    /// Where the card shows the value.
    pub place: RollPlace,
    /// Index of its line in the list `place` names; absent when the card has none: the sockets,
    /// a roll the item does not hold, a damage that a socketed item hides.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    /// Value the item holds, without what its sockets add, nor the stats of the base for a
    /// runeword; `None` when it holds none, as an item made with older tables.
    pub value: Option<i32>,
    /// Lowest value the game picks, in the unit of `value`.
    pub min: i32,
    /// Highest value the game picks, the best one; for the sockets, never more than the base
    /// takes.
    pub max: i32,
    /// Whether `value` is between `min` and `max`; false without value.
    pub in_range: bool,
    /// Text of the roll alone when no line shows it, the sockets left out: with `value`, or with
    /// the lowest value when the item holds none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// A stat an item saves that no roll of its card explains: what the game gives to every copy, or
/// draws without a range (the class of a Hellfire Torch), and the stats of the base of a
/// runeword. What the sockets add is no part of it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct UnrolledStat {
    /// List of the save that holds the stat: 0 the item itself, 1 to 5 the set bonus of this
    /// number, 6 the runeword.
    pub list: u8,
    /// Identifier of the stat (row of `itemstatcost.txt`).
    pub id: i32,
    /// Layer of the stat.
    pub layer: i32,
    /// Value of the stat; for the charges of a skill, their highest number alone: those left
    /// change with use, and a vendor recharges them.
    pub value: i32,
}

/// Stat of the charges of a skill (`item_charged_skill`): its value is their highest number,
/// then those left in its low 8 bits.
const CHARGED_SKILL: i32 = 204;

/// [`UnrolledStat::list`] of the stats of the item itself.
const OWN_LIST: u8 = 0;
/// [`UnrolledStat::list`] of the stats of a runeword.
const RUNEWORD_LIST: u8 = 6;

/// Where the values of some properties are looked for: the stats the item saves for them, and
/// the lines the card shows for these stats.
#[derive(Clone, Copy)]
struct Held<'a> {
    place: RollPlace,
    /// Number of the list that saves these stats, as [`UnrolledStat::list`].
    list: u8,
    stats: &'a [ItemStat],
    /// The stats each line describes.
    lines: &'a [Vec<StatKey>],
    /// Index of the first of these lines in the list `place` names.
    first_line: usize,
}

impl ItemDescriber<'_> {
    /// The rolls of `item`, of the base `base`, whose card shows `properties`, then the lists of
    /// bonuses `set_bonuses` one after another, in `language`; and the stats of `item` that none
    /// of these rolls explains, sorted.
    pub(super) fn rolls(
        &self,
        item: &Item,
        base: &ItemBase,
        properties: &Properties,
        set_bonuses: &[Properties],
        language: Language,
    ) -> (Vec<RolledValue>, Vec<UnrolledStat>) {
        let tables = self.uniques_and_sets;
        let (own, bonuses): (&[Property], &[(u8, Property)]) = match item.quality {
            QualityData::Unique { row } => (
                tables.unique(row).map_or(&[], |unique| &unique.properties),
                &[],
            ),
            QualityData::Set { row } => tables
                .set_item(row)
                .map_or((&[], &[]), |item| (&item.properties, &item.own_bonuses)),
            _ => (&[], &[]),
        };
        let runeword = item
            .runeword_id
            .and_then(|saved_id| self.runewords.runeword(saved_id))
            .map_or(&[][..], |runeword| &runeword.properties);
        let of_properties = |list, stats| Held {
            place: RollPlace::Properties,
            list,
            stats,
            lines: &properties.stats,
            first_line: 0,
        };
        let own = own
            .iter()
            .map(|property| (property, of_properties(OWN_LIST, &item.stats)));
        // saved apart from the stats of the item: those of a superior base are no part of them
        let runeword = runeword
            .iter()
            .map(|property| (property, of_properties(RUNEWORD_LIST, &item.runeword_stats)));
        let bonuses = bonuses
            .iter()
            .map(|(list, property)| (property, set_bonus_list(item, set_bonuses, *list)));
        let mut rolls = Vec::new();
        let mut explained = Vec::new();
        for (property, held) in own.chain(runeword).chain(bonuses) {
            let Some(roll) = self.rolled_value(property, item, base, held, language) else {
                continue;
            };
            if let Some(value) = roll.value {
                let stats = self.properties.stats(self.codec, property).into_iter();
                explained.extend(
                    stats.map(|stat| unrolled_stat(held.list, &ItemStat { value, ..stat })),
                );
            }
            rolls.push(roll);
        }
        let mut unrolled: Vec<UnrolledStat> = saved_lists(item)
            .flat_map(|(list, stats)| stats.iter().map(move |stat| unrolled_stat(list, stat)))
            .filter(|stat| !explained.contains(stat))
            .collect();
        unrolled.sort();
        (rolls, unrolled)
    }

    /// The roll of `property`, whose value is in `held`, or is the number of sockets of `item`:
    /// its range then stops at what `base` takes.
    fn rolled_value(
        &self,
        property: &Property,
        item: &Item,
        base: &ItemBase,
        held: Held,
        language: Language,
    ) -> Option<RolledValue> {
        let Roll {
            carrier,
            min,
            mut max,
        } = self.properties.roll(self.codec, property)?;
        let (place, line, value, text) = match carrier {
            Carrier::Sockets => {
                let sockets = i32::try_from(item.total_sockets).expect("a number of sockets");
                // the table can give more: Aldur's Rhythm, 2 to 5 on a base that takes 3
                max = max.min(base.max_sockets);
                (RollPlace::Sockets, None, Some(sockets), None)
            }
            Carrier::Stats { ids, layer } => {
                let stat = ids.iter().find_map(|&id| {
                    held.stats
                        .iter()
                        .find(|stat| (stat.id, stat.layer) == (id, layer))
                });
                let value = stat.map(|stat| stat.value);
                // no text: the card never shows this value (the durability)
                let text = self.roll_text(property, value.unwrap_or(min), language)?;
                let line = stat.and_then(|stat| {
                    held.lines
                        .iter()
                        .position(|line| line.contains(&(stat.id, layer)))
                });
                let text = line.is_none().then_some(text);
                (
                    held.place,
                    line.map(|line| held.first_line + line),
                    value,
                    text,
                )
            }
        };
        Some(RolledValue {
            place,
            line,
            value,
            min,
            max,
            in_range: value.is_some_and(|value| (min..=max).contains(&value)),
            text,
        })
    }

    /// Text of the roll `property` alone, of value `value`: the same for every character, no roll
    /// being a value per level.
    fn roll_text(&self, property: &Property, value: i32, language: Language) -> Option<String> {
        let stats: Vec<ItemStat> = self
            .properties
            .stats(self.codec, property)
            .into_iter()
            .map(|stat| ItemStat { value, ..stat })
            .collect();
        self.describe_stats(&stats, 1, language).into_iter().next()
    }
}

/// `stat`, saved in the list `list`.
fn unrolled_stat(list: u8, stat: &ItemStat) -> UnrolledStat {
    let ItemStat { id, layer, value } = *stat;
    UnrolledStat {
        list,
        id,
        layer,
        value: if id == CHARGED_SKILL {
            value >> 8
        } else {
            value
        },
    }
}

/// The lists of stats that `item` saves, each with its number ([`UnrolledStat::list`]).
fn saved_lists(item: &Item) -> impl Iterator<Item = (u8, &Vec<ItemStat>)> {
    let bonuses = (1..=5).filter(|&list| saves_list(item, list));
    [
        (OWN_LIST, &item.stats),
        (RUNEWORD_LIST, &item.runeword_stats),
    ]
    .into_iter()
    .chain(bonuses.zip(&item.set_bonus_stats))
}

/// Whether `item` saves the list `list`, from 1 to 5, of its set bonuses.
fn saves_list(item: &Item, list: u8) -> bool {
    item.set_bonus_mask & (1 << (list - 1)) != 0
}

/// The list `list`, from 1 to 5, of the set bonuses of `item`, whose lists saved are shown by
/// `set_bonuses`; empty when the item does not save it (its bit of the mask is 0).
fn set_bonus_list<'a>(item: &'a Item, set_bonuses: &'a [Properties], list: u8) -> Held<'a> {
    let saved = |list| saves_list(item, list);
    // only the lists saved are in the item: their rank is not their number
    let rank = (1..list).filter(|&before| saved(before)).count();
    let (stats, lines) = saved(list)
        .then_some(rank)
        .and_then(|rank| item.set_bonus_stats.get(rank).zip(set_bonuses.get(rank)))
        .map_or((&[][..], &[][..]), |(stats, shown)| (stats, &shown.stats));
    Held {
        place: RollPlace::SetBonuses,
        list,
        stats,
        lines,
        first_line: set_bonuses
            .iter()
            .take(rank)
            .map(|shown| shown.lines.len())
            .sum(),
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::language::Language::En;
    use d2r_game_data::txt_table::TxtTable;
    use d2r_save::item::{FLAG_IDENTIFIED, FLAG_RUNEWORD, Item, ItemFlags, QualityData};
    use d2r_test_tag::tag;

    use super::{Carrier, Property, Roll, RollPlace, RolledValue};
    use crate::describe::described_item::DescribedItem;
    use crate::describe::item_describer::ItemDescriber;

    // itemstatcost.txt
    const MINDAMAGE: i32 = 21;
    const MAXMANA: i32 = 9;
    const ITEM_ARMOR_PERCENT: i32 = 16;
    const ITEM_MAXDAMAGE_PERCENT: i32 = 17;
    const ITEM_MINDAMAGE_PERCENT: i32 = 18;
    const SECONDARY_MINDAMAGE: i32 = 23;
    const SECONDARY_MAXDAMAGE: i32 = 24;
    const FIRERESIST: i32 = 39;
    const LIGHTRESIST: i32 = 41;
    const COLDRESIST: i32 = 43;
    const POISONRESIST: i32 = 45;
    const MAXDURABILITY: i32 = 73;
    const ITEM_ATTACKERTAKESDAMAGE: i32 = 78;
    const ITEM_MAGICBONUS: i32 = 80;
    const ITEM_ADDCLASSSKILLS: i32 = 83;
    const ITEM_NONCLASSSKILL: i32 = 97;
    const ITEM_SINGLESKILL: i32 = 107;
    const ITEM_TOHIT_PERCENT: i32 = 119;
    const ITEM_AURA: i32 = 151;
    const ITEM_HP_PERLEVEL: i32 = 216;

    // skills.txt
    const CRITICAL_STRIKE: i32 = 9;
    const FIRE_MASTERY: i32 = 61;
    const LIGHTNING_MASTERY: i32 = 63;
    const COLD_MASTERY: i32 = 65;
    const MEDITATION: i32 = 120;

    // item-runes.json: what a save holds for a runeword
    const FORTITUDE: u16 = 20547;
    const INSIGHT: u16 = 20568;

    /// Identified item of the base `code` and of the row `quality`, holding the stats
    /// `(id, layer, value)`.
    fn item(code: &str, quality: QualityData, stats: &[(i32, i32, i32)]) -> Item {
        Item {
            code: code.to_owned(),
            quality,
            stats: self::stats(stats),
            ..Item::new(FLAG_IDENTIFIED)
        }
    }

    fn stats(stats: &[(i32, i32, i32)]) -> Vec<ItemStat> {
        stats
            .iter()
            .map(|&(id, layer, value)| ItemStat { id, layer, value })
            .collect()
    }

    /// Unique `row` of `uniqueitems.txt`, of the base `code`.
    fn unique(code: &str, row: u16, stats: &[(i32, i32, i32)]) -> Item {
        item(code, QualityData::Unique { row }, stats)
    }

    fn describe(item: &Item) -> DescribedItem {
        ItemDescriber::game(GameKind::Warlock).describe_item(item, 50, En)
    }

    /// The roll of the line `line` of the properties, in its range from `min` to `max`.
    fn roll(line: usize, value: i32, min: i32, max: i32) -> RolledValue {
        RolledValue {
            place: RollPlace::Properties,
            line: Some(line),
            value: Some(value),
            min,
            max,
            in_range: true,
            text: None,
        }
    }

    #[tag(unit)]
    #[test]
    fn each_roll_of_a_unique_gives_its_line_its_value_and_its_range() {
        // War Traveler: 30 to 50 % of magic find, 150 to 190 % of defense, 5 to 10 damage to the
        // attacker; its other values are fixed
        let war_traveler = describe(&unique(
            "xtb",
            240,
            &[
                (ITEM_ARMOR_PERCENT, 0, 190),
                (ITEM_ATTACKERTAKESDAMAGE, 0, 5),
                (ITEM_MAGICBONUS, 0, 38),
            ],
        ));
        assert_eq!(
            war_traveler.properties,
            [
                "+190% Enhanced Defense",
                "Attacker Takes Damage of 5",
                "38% Better Chance of Getting Magic Items",
            ]
        );
        // in the order of the columns of the table
        assert_eq!(
            war_traveler.rolls,
            [
                roll(2, 38, 30, 50),
                roll(0, 190, 150, 190),
                roll(1, 5, 5, 10)
            ]
        );
    }

    /// Runeword `saved_id` made in the base `code`, whose list of the runeword holds `stats`.
    fn runeword(code: &str, saved_id: u16, stats: &[(i32, i32, i32)]) -> Item {
        Item {
            flags: ItemFlags::new(FLAG_IDENTIFIED | FLAG_RUNEWORD),
            runeword_id: Some(saved_id),
            runeword_stats: self::stats(stats),
            ..item(code, QualityData::Normal { charm_affix: None }, &[])
        }
    }

    #[tag(unit)]
    #[test]
    fn each_roll_of_a_runeword_gives_the_value_of_the_runeword_alone() {
        let mut insight = runeword(
            "7pa",
            INSIGHT,
            &[
                (ITEM_MAXDAMAGE_PERCENT, 0, 240),
                (ITEM_MINDAMAGE_PERCENT, 0, 240),
                (ITEM_NONCLASSSKILL, CRITICAL_STRIKE, 4),
                (ITEM_TOHIT_PERCENT, 0, 208),
                (ITEM_AURA, MEDITATION, 15),
            ],
        );
        let rolls = [
            roll(1, 240, 200, 260),
            roll(2, 208, 180, 250),
            roll(3, 4, 1, 6),
            roll(0, 15, 12, 17),
        ];
        let plain = describe(&insight);
        assert_eq!(
            plain.properties,
            [
                "Level 15 Meditation Aura When Equipped",
                "+240% Enhanced Damage",
                "208% Bonus to Attack Rating",
                "+4 to Critical Strike",
            ]
        );
        assert_eq!(plain.rolls, rolls);
        // a superior base of 15 % of damage, with a jewel of 20 % of attack rating: the card
        // shows the sums, the rolls stay those of the runeword
        insight.quality = QualityData::Superior { row: 0 };
        insight.stats = stats(&[
            (ITEM_MAXDAMAGE_PERCENT, 0, 15),
            (ITEM_MINDAMAGE_PERCENT, 0, 15),
        ]);
        insight.socketed = vec![item(
            "jew",
            QualityData::Magic {
                prefix: 0,
                suffix: 0,
            },
            &[(ITEM_TOHIT_PERCENT, 0, 20)],
        )];
        let superior = describe(&insight);
        assert_eq!(
            superior.properties[1..3],
            ["+255% Enhanced Damage", "228% Bonus to Attack Rating"]
        );
        assert_eq!(superior.rolls, rolls);
    }

    #[tag(unit)]
    #[test]
    fn a_value_per_level_whose_bounds_differ_is_not_served_as_a_roll() {
        // Fortitude: 8 to 12 eighths of a point of life per level, and 25 to 30 of resistances
        let fortitude = describe(&runeword(
            "utp",
            FORTITUDE,
            &[
                (FIRERESIST, 0, 28),
                (LIGHTRESIST, 0, 28),
                (COLDRESIST, 0, 28),
                (POISONRESIST, 0, 28),
                (ITEM_HP_PERLEVEL, 0, 9),
            ],
        ));
        assert_eq!(
            fortitude.properties,
            [
                "+56 to Life (Based on Character Level)",
                "All Resistances +28",
            ]
        );
        assert_eq!(fortitude.rolls, [roll(1, 28, 25, 30)]);
        // nor when the item does not hold it
        assert_eq!(
            describe(&runeword("utp", FORTITUDE, &[])).rolls,
            [missing("All Resistances +25", 25, 30)]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_value_outside_its_range_is_served_and_marked() {
        // The Atlantean of a reference save, made with older tables: 207 % of damage, where the
        // table now gives 250 to 300
        let [low, best, high] = [207, 300, 301].map(|value| {
            let damage = [
                (ITEM_MAXDAMAGE_PERCENT, 0, value),
                (ITEM_MINDAMAGE_PERCENT, 0, value),
            ];
            describe(&unique("9wd", 161, &damage)).rolls.remove(0)
        });
        assert_eq!(best, roll(0, 300, 250, 300));
        for (value, roll_held) in [(207, low), (301, high)] {
            let expected = RolledValue {
                in_range: false,
                ..roll(0, value, 250, 300)
            };
            assert_eq!(roll_held, expected);
        }
    }

    /// The roll from `min` to `max` of a property the item does not hold, of text `text`.
    fn missing(text: &str, min: i32, max: i32) -> RolledValue {
        RolledValue {
            place: RollPlace::Properties,
            line: None,
            value: None,
            min,
            max,
            in_range: false,
            text: Some(text.to_owned()),
        }
    }

    #[tag(unit)]
    #[test]
    fn a_roll_the_item_does_not_hold_is_served_with_its_text_at_its_lowest_value() {
        // Seraph's Hymn: a skill tree, whose layer in the table is not that of the save; the
        // percents and the attack ratings against the demons and the undead
        assert_eq!(
            describe(&unique("amu", 302, &[])).rolls,
            [
                missing("+1 to Defensive Auras (Paladin Only)", 1, 2),
                missing("+25% Damage to Demons", 25, 50),
                missing("+25% Damage to Undead", 25, 50),
                missing("+150 to Attack Rating against Demons", 150, 250),
                missing("+150 to Attack Rating against Undead", 150, 250),
            ]
        );
        // a property of several stats has the text of all of them: Mara's Kaleidoscope
        assert_eq!(
            describe(&unique("amu", 272, &[])).rolls,
            [missing("All Resistances +20", 20, 30)]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_roll_of_a_stat_the_game_does_not_describe_is_left_out() {
        // Umbral Disk: 40 to 50 % of defense, and 10 to 15 durability, which has no text
        let umbral_disk = |stats: &[(i32, i32, i32)]| describe(&unique("sml", 95, stats)).rolls;
        assert_eq!(
            umbral_disk(&[(ITEM_ARMOR_PERCENT, 0, 45), (MAXDURABILITY, 0, 12)]),
            [roll(0, 45, 40, 50)]
        );
        assert_eq!(umbral_disk(&[]), [missing("+40% Enhanced Defense", 40, 50)]);
    }

    #[tag(unit)]
    #[test]
    fn a_roll_of_sockets_is_the_number_of_sockets_of_the_item() {
        // Crown of Ages: 1 or 2 sockets, its last property
        let sockets = |total_sockets| {
            let crown = Item {
                total_sockets,
                ..unique("urn", 344, &[])
            };
            describe(&crown).rolls.pop()
        };
        let expected = |value, in_range| {
            Some(RolledValue {
                place: RollPlace::Sockets,
                line: None,
                in_range,
                ..roll(0, value, 1, 2)
            })
        };
        assert_eq!(sockets(2), expected(2, true));
        assert_eq!(sockets(0), expected(0, false));
    }

    #[tag(unit)]
    #[test]
    fn the_range_of_the_sockets_stops_at_what_the_base_takes() {
        let of_sockets = |item: Item| {
            let mut rolls = describe(&item).rolls;
            rolls.retain(|roll| roll.place == RollPlace::Sockets);
            rolls
        };
        let sockets = |value, min, max, in_range| {
            [RolledValue {
                place: RollPlace::Sockets,
                line: None,
                in_range,
                ..roll(0, value, min, max)
            }]
        };
        // Aldur's Rhythm: 2 to 5 sockets in the table, 3 at most in a Jagged Star
        let aldurs_rhythm = |total_sockets| Item {
            total_sockets,
            ..item("9mt", QualityData::Set { row: 68 }, &[])
        };
        assert_eq!(of_sockets(aldurs_rhythm(3)), sockets(3, 2, 3, true));
        assert_eq!(of_sockets(aldurs_rhythm(4)), sockets(4, 2, 3, false));
        // Heaven's Light: 1 to 3 sockets in the table, 2 at most in a Mighty Scepter
        let heavens_light = Item {
            total_sockets: 1,
            ..unique("7sc", 371, &[])
        };
        assert_eq!(of_sockets(heavens_light), sockets(1, 1, 2, true));
    }

    #[tag(unit)]
    #[test]
    fn every_base_of_the_game_takes_more_than_the_lowest_number_of_sockets() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let ItemDescriber {
                codec,
                properties,
                uniques_and_sets,
                ..
            } = ItemDescriber::game(kind);
            let uniques = uniques_and_sets.uniques().into_iter();
            let uniques = uniques.map(|row| (&row.name_key, &row.code, &row.properties));
            let set_items = uniques_and_sets.set_items().into_iter();
            let set_items = set_items.map(|row| (&row.name_key, &row.code, &row.properties));
            let mut beyond_the_base = Vec::new();
            for (name, code, list) in uniques.chain(set_items) {
                let rolls = list
                    .iter()
                    .filter_map(|property| properties.roll(codec, property))
                    .filter(|roll| roll.carrier == Carrier::Sockets);
                for Roll { min, max, .. } in rolls {
                    let taken = codec.item(code).expect("a base").max_sockets;
                    // so the range is never empty nor a single value
                    assert!(min < taken, "{name}");
                    if max > taken {
                        beyond_the_base.push((name.as_str(), max, taken));
                    }
                }
            }
            assert_eq!(
                beyond_the_base,
                [("Heaven's Light", 3, 2), ("Aldur's Gauntlet", 5, 3)]
            );
        }
    }

    /// The most sockets the item type of the row `row` of `itemtypes.txt` takes at the item level
    /// `level`: three limits, split by two levels. No row with a roll of sockets has one of these
    /// two levels, so which limit they get does not matter.
    fn max_sockets_of_type(types: &TxtTable, row: usize, level: i32) -> i32 {
        let up_to = |threshold| level <= types.get_int(row, threshold);
        let limit = if up_to("MaxSocketsLevelThreshold1") {
            "MaxSockets1"
        } else if up_to("MaxSocketsLevelThreshold2") {
            "MaxSockets2"
        } else {
            "MaxSockets3"
        };
        types.get_int(row, limit)
    }

    #[tag(integration)]
    #[test]
    fn the_type_of_a_base_never_takes_less_than_the_highest_number_of_sockets_shown() {
        let expansion = (
            GameKind::Expansion,
            include_str!("../../../d2r-game-data/donnees/codec/105-expansion/itemtypes.txt"),
            include_str!("../../../d2r-game-data/donnees/excel/expansion/uniqueitems.txt"),
            include_str!("../../../d2r-game-data/donnees/excel/expansion/setitems.txt"),
        );
        let warlock = (
            GameKind::Warlock,
            include_str!("../../../d2r-game-data/donnees/codec/105/itemtypes.txt"),
            include_str!(
                "../../../d2r-game-data/donnees/excel/reign-of-the-warlock/uniqueitems.txt"
            ),
            include_str!("../../../d2r-game-data/donnees/excel/reign-of-the-warlock/setitems.txt"),
        );
        for (kind, types, uniques, set_items) in [expansion, warlock] {
            let ItemDescriber {
                codec, properties, ..
            } = ItemDescriber::game(kind);
            let types = TxtTable::parse(types);
            let mut checked = 0;
            for (table, code) in [(uniques, "code"), (set_items, "item")] {
                let table = TxtTable::parse(table);
                for (row, n) in (0..table.size()).flat_map(|row| (1..=12).map(move |n| (row, n))) {
                    let sockets = Property {
                        code: table.get(row, &format!("prop{n}")).to_owned(),
                        param: 0,
                        value: table.get_int(row, &format!("min{n}")),
                        max: table.get_int(row, &format!("max{n}")),
                    };
                    let Some(Roll {
                        carrier: Carrier::Sockets,
                        max,
                        ..
                    }) = properties.roll(codec, &sockets)
                    else {
                        continue;
                    };
                    let base = codec.item(table.get(row, code)).expect("a base");
                    let base_type = (0..types.size())
                        .find(|&of| types.get(of, "Code") == base.type_code)
                        .expect("an item type");
                    let shown = max.min(base.max_sockets);
                    // the game makes the item at the level of its row or above
                    let taken = max_sockets_of_type(&types, base_type, table.get_int(row, "lvl"));
                    let name = table.get(row, "index");
                    assert!(shown <= taken, "{name}: {shown} sockets, {taken} at most");
                    checked += 1;
                }
            }
            assert_eq!(checked, 10, "{kind:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_set_item_has_rolls_too() {
        // Tal Rasha's Lidless Eye: 1 or 2 levels of three masteries
        let eye = item(
            "oba",
            QualityData::Set { row: 78 },
            &[
                (ITEM_SINGLESKILL, FIRE_MASTERY, 2),
                (ITEM_SINGLESKILL, LIGHTNING_MASTERY, 1),
                (ITEM_SINGLESKILL, COLD_MASTERY, 1),
            ],
        );
        let eye = describe(&eye);
        assert_eq!(
            eye.properties,
            [
                "+2 to Fire Mastery (Sorceress Only)",
                "+1 to Lightning Mastery (Sorceress Only)",
                "+1 to Cold Mastery (Sorceress Only)",
            ]
        );
        assert_eq!(
            eye.rolls,
            [roll(0, 2, 1, 2), roll(1, 1, 1, 2), roll(2, 1, 1, 2)]
        );
    }

    /// Civerb's Ward holding `own` and, with the other items of its set, the lists `bonuses`:
    /// 21 or 22 mana is the list 1 (bit 0 of `mask`), 25 or 26 % of poison resistance the list 2.
    fn civerbs_ward(
        own: &[(i32, i32, i32)],
        mask: u8,
        bonuses: &[(i32, i32, i32)],
    ) -> DescribedItem {
        describe(&Item {
            set_bonus_mask: mask,
            set_bonus_stats: bonuses.iter().map(|&bonus| stats(&[bonus])).collect(),
            ..item("lrg", QualityData::Set { row: 0 }, own)
        })
    }

    #[tag(unit)]
    #[test]
    fn the_roll_of_a_set_bonus_is_read_in_its_list_and_shown_on_a_line_of_the_set_bonuses() {
        let on_bonus = |expected: RolledValue| RolledValue {
            place: RollPlace::SetBonuses,
            ..expected
        };
        let ward = civerbs_ward(&[], 0b11, &[(MAXMANA, 0, 22), (POISONRESIST, 0, 26)]);
        assert_eq!(ward.set_bonuses, ["+22 to Mana", "Poison Resist +26%"]);
        assert_eq!(
            ward.rolls,
            [on_bonus(roll(0, 22, 21, 22)), on_bonus(roll(1, 26, 25, 26))]
        );
        // the list 2 alone: the mana the item holds itself is not that of its bonus
        let ward = civerbs_ward(&[(MAXMANA, 0, 22)], 0b10, &[(POISONRESIST, 0, 25)]);
        assert_eq!(
            ward.rolls,
            [
                on_bonus(missing("+21 to Mana", 21, 22)),
                on_bonus(roll(0, 25, 25, 26))
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_roll_is_written_with_the_names_of_the_api() {
        assert_eq!(
            serde_json::to_string(&roll(2, 38, 30, 50)).expect("serializable"),
            r#"{"place":"properties","line":2,"value":38,"min":30,"max":50,"inRange":true}"#
        );
        assert_eq!(
            serde_json::to_string(&missing("+21 to Mana", 21, 22)).expect("serializable"),
            r#"{"place":"properties","value":null,"min":21,"max":22,"inRange":false,"text":"+21 to Mana"}"#
        );
        let places = [RollPlace::SetBonuses, RollPlace::Sockets];
        assert_eq!(
            serde_json::to_string(&places).expect("serializable"),
            r#"["setBonuses","sockets"]"#
        );
    }

    #[tag(unit)]
    #[test]
    fn a_property_of_the_sockets_is_no_part_of_a_roll() {
        // Mara's Kaleidoscope with a jewel of 10 % of fire resistance, for the rule: the card
        // shows their sum, the roll is the value of the amulet
        let resistances = [39, 41, 43, 45].map(|id| (id, 0, 25));
        let jewel = item(
            "jew",
            QualityData::Magic {
                prefix: 0,
                suffix: 0,
            },
            &[(FIRERESIST, 0, 10)],
        );
        let amulet = unique("amu", 272, &resistances);
        let plain = describe(&amulet);
        assert_eq!(plain.properties, ["All Resistances +25"]);
        assert_eq!(plain.rolls, [roll(0, 25, 20, 30)]);
        let socketed = describe(&Item {
            socketed: vec![jewel],
            ..amulet
        });
        // the range goes with one of the four lines, that of the first statistic
        assert_eq!(
            socketed.properties,
            [
                "Cold Resist +25%",
                "Lightning Resist +25%",
                "Fire Resist +35%",
                "Poison Resist +25%",
            ]
        );
        assert_eq!(socketed.rolls, [roll(2, 25, 20, 30)]);
        assert_eq!(socketed.socketed[0].rolls, []);
    }

    #[tag(unit)]
    #[test]
    fn the_two_ends_of_a_damage_are_two_rolls_on_one_line() {
        // Cliffkiller, a bow: its damages are those of a weapon held in both hands
        let cliffkiller = describe(&unique(
            "8l8",
            193,
            &[
                (ITEM_MAXDAMAGE_PERCENT, 0, 200),
                (ITEM_MINDAMAGE_PERCENT, 0, 200),
                (SECONDARY_MINDAMAGE, 0, 7),
                (SECONDARY_MAXDAMAGE, 0, 22),
            ],
        ));
        assert_eq!(
            cliffkiller.properties,
            ["+200% Enhanced Damage", "Adds 7-22 damage"]
        );
        assert_eq!(
            cliffkiller.rolls,
            [
                roll(0, 200, 190, 230),
                roll(1, 7, 5, 10),
                roll(1, 22, 20, 30)
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_negative_range_keeps_the_order_of_the_table() {
        // the sunder charm Flame Rift
        let charm = |value| describe(&unique("cm3", 402, &[(FIRERESIST, 0, value)])).rolls;
        assert_eq!(charm(-75), [roll(0, -75, -90, -70)]);
        let out = RolledValue {
            in_range: false,
            ..roll(0, -69, -90, -70)
        };
        assert_eq!(charm(-69), [out]);
    }

    #[tag(unit)]
    #[test]
    fn a_runeword_unknown_to_the_table_has_no_roll() {
        let magic_find = [(ITEM_MAGICBONUS, 0, 38)];
        assert_eq!(describe(&runeword("utp", 9999, &magic_find)).rolls, []);
    }

    #[tag(unit)]
    #[test]
    fn an_item_without_a_known_row_or_of_another_quality_has_no_roll() {
        let magic_find = [(ITEM_MAGICBONUS, 0, 38)];
        for quality in [
            QualityData::Unique { row: 9999 },
            QualityData::Set { row: 9999 },
            QualityData::Magic {
                prefix: 0,
                suffix: 0,
            },
            QualityData::Superior { row: 0 },
        ] {
            assert_eq!(describe(&item("xtb", quality, &magic_find)).rolls, []);
        }
    }

    #[tag(unit)]
    #[test]
    fn an_unidentified_item_shows_its_rolls_as_it_shows_its_properties() {
        let mut nagelring = unique("rin", 120, &[(ITEM_MAGICBONUS, 0, 28)]);
        nagelring.flags = ItemFlags::new(0);
        let nagelring = describe(&nagelring);
        assert!(!nagelring.identified);
        assert_eq!(
            nagelring.properties,
            ["28% Better Chance of Getting Magic Items"]
        );
        assert!(nagelring.rolls.contains(&roll(0, 28, 15, 30)));
    }

    /// The stats of `item` that no roll explains, as `(list, id, layer, value)`.
    fn unrolled(item: &Item) -> Vec<(u8, i32, i32, i32)> {
        let stats = describe(item).unrolled_stats.into_iter();
        stats
            .map(|stat| (stat.list, stat.id, stat.layer, stat.value))
            .collect()
    }

    #[tag(unit)]
    #[test]
    fn the_stats_that_no_roll_explains_are_kept_apart() {
        // Hellfire Torch: its class is drawn without a range, its attributes and resistances are
        // two rolls of four stats each
        let mut torch = vec![(ITEM_ADDCLASSSKILLS, 3, 3)];
        torch.extend([0, 1, 2, 3].map(|id| (id, 0, 15)));
        torch.extend([39, 41, 43, 45].map(|id| (id, 0, 12)));
        let mut torch = unique("cm2", 400, &torch);
        assert_eq!(unrolled(&torch), [(0, ITEM_ADDCLASSSKILLS, 3, 3)]);
        // what a socketed item adds is no part of the item
        torch.socketed = vec![item(
            "jew",
            QualityData::Superior { row: 0 },
            &[(MAXMANA, 0, 5)],
        )];
        assert_eq!(unrolled(&torch), [(0, ITEM_ADDCLASSSKILLS, 3, 3)]);
    }

    #[tag(unit)]
    #[test]
    fn a_stat_of_a_roll_that_holds_another_value_is_explained_by_no_roll() {
        // Mara's Kaleidoscope: one roll of four resistances, one of them changed
        let resistances = [(39, 0, 25), (41, 0, 25), (43, 0, 30), (45, 0, 25)];
        assert_eq!(
            unrolled(&unique("amu", 272, &resistances)),
            [(0, COLDRESIST, 0, 30)]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_roll_left_out_of_the_card_explains_no_stat() {
        // Umbral Disk: its durability is rolled, and has no text
        let stats = [(ITEM_ARMOR_PERCENT, 0, 45), (MAXDURABILITY, 0, 12)];
        assert_eq!(
            unrolled(&unique("sml", 95, &stats)),
            [(0, MAXDURABILITY, 0, 12)]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_stats_that_no_roll_explains_keep_the_list_that_holds_them() {
        // Insight in a superior base: the damage of the base is not that of the runeword
        let mut insight = runeword(
            "7pa",
            INSIGHT,
            &[
                (ITEM_MAXDAMAGE_PERCENT, 0, 240),
                (ITEM_MINDAMAGE_PERCENT, 0, 240),
                (MAXMANA, 0, 7),
            ],
        );
        insight.stats = stats(&[
            (ITEM_MINDAMAGE_PERCENT, 0, 240),
            (ITEM_MAXDAMAGE_PERCENT, 0, 240),
        ]);
        assert_eq!(
            unrolled(&insight),
            [
                (0, ITEM_MAXDAMAGE_PERCENT, 0, 240),
                (0, ITEM_MINDAMAGE_PERCENT, 0, 240),
                (6, MAXMANA, 0, 7),
            ]
        );
        // Civerb's Ward: the mana of the item is not that of its first bonus, the only roll
        // here: the fifth list, saved second, holds a stat of no roll
        let ward = Item {
            set_bonus_mask: 0b1_0001,
            set_bonus_stats: vec![stats(&[(MAXMANA, 0, 22)]), stats(&[(MAXMANA, 0, 22)])],
            ..item("lrg", QualityData::Set { row: 0 }, &[(MAXMANA, 0, 22)])
        };
        assert_eq!(unrolled(&ward), [(0, MAXMANA, 0, 22), (5, MAXMANA, 0, 22)]);
    }

    #[tag(unit)]
    #[test]
    fn a_property_unknown_to_the_tables_has_no_roll() {
        // Crow Caw: `*charged`, from 3 to 5, is not in `properties.txt`
        assert_eq!(
            describe(&unique("xcl", 214, &[(ITEM_ARMOR_PERCENT, 0, 160)])).rolls,
            [roll(0, 160, 150, 180)]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_rolls_of_the_game_are_read_as_the_item_saves_them() {
        for (kind, expected) in [(GameKind::Expansion, 813), (GameKind::Warlock, 948)] {
            let describer = ItemDescriber::game(kind);
            let ItemDescriber {
                codec,
                properties,
                uniques_and_sets,
                runewords,
                ..
            } = describer;
            let bonus = |(_, bonus): &(u8, Property)| bonus.clone();
            // the lists saved together: the properties of each row, its own set bonuses, the
            // properties of a runeword
            let mut lists: Vec<Vec<Property>> = Vec::new();
            lists.extend(
                uniques_and_sets
                    .uniques()
                    .iter()
                    .map(|row| row.properties.clone()),
            );
            for row in uniques_and_sets.set_items() {
                lists.push(row.properties.clone());
                lists.push(row.own_bonuses.iter().map(bonus).collect());
            }
            lists.extend(runewords.all().iter().map(|row| row.properties.clone()));
            let mut rolls = 0;
            let mut without_text = 0;
            for list in &lists {
                for (rank, property) in list.iter().enumerate() {
                    let roll = properties.roll(codec, property);
                    let carrier = roll.as_ref().map(|roll| &roll.carrier);
                    let Some(Carrier::Stats { ids, layer }) = carrier else {
                        continue;
                    };
                    rolls += 1;
                    // a missing roll is never a value of 0, which an item does not save
                    let bounds = (property.value.signum(), property.max.signum());
                    assert!([(1, 1), (-1, -1)].contains(&bounds), "{property:?}");
                    // no other property of the list adds to the value saved
                    let twins = list.iter().filter(|other| {
                        (&other.code, other.param) == (&property.code, property.param)
                    });
                    assert_eq!(twins.count(), 1, "{property:?}");
                    let others = list.iter().enumerate().filter(|&(other, _)| other != rank);
                    for stat in others.flat_map(|(_, other)| properties.stats(codec, other)) {
                        let same = ids.contains(&stat.id) & (stat.layer == *layer);
                        assert!(!same, "{property:?}");
                    }
                    for id in ids {
                        // the text shows the value saved: neither a value per level nor a
                        // description function that converts it
                        let stat = codec.stat(*id).expect("a stat");
                        assert!(!stat.name.contains("perlevel"), "{property:?}");
                        assert!(
                            ![5, 10, 11, 17, 18].contains(&stat.desc_func),
                            "{property:?}"
                        );
                    }
                    // the number of the text is the value saved, apart from the sign: a text
                    // such as "-5% to Enemy Fire Resistance" writes a minus itself
                    let text = describer.roll_text(property, property.max, En);
                    without_text += usize::from(text.is_none());
                    let number = property.max.unsigned_abs().to_string();
                    let shown = |text: String| {
                        text.split(|c: char| !c.is_ascii_digit())
                            .any(|word| word == number)
                    };
                    assert!(text.is_none_or(shown), "{property:?}");
                }
            }
            assert_eq!(rolls, expected, "{kind:?}");
            assert_eq!(without_text, 9, "{kind:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_value_whose_line_is_hidden_is_served_with_its_own_text() {
        // Cliffkiller with a jewel of 3 minimum damage: the card then shows the damages of a
        // weapon held in one hand only
        let quality = QualityData::Magic {
            prefix: 0,
            suffix: 0,
        };
        let jewel = item("jew", quality, &[(MINDAMAGE, 0, 3)]);
        let mut cliffkiller = unique("8l8", 193, &[(SECONDARY_MINDAMAGE, 0, 7)]);
        cliffkiller.socketed = vec![jewel];
        let cliffkiller = describe(&cliffkiller);
        assert_eq!(cliffkiller.properties, ["+3 to Minimum Damage"]);
        let expected = RolledValue {
            line: None,
            text: Some("+7 to Minimum Damage".to_owned()),
            ..roll(0, 7, 5, 10)
        };
        assert_eq!(cliffkiller.rolls[1], expected);
    }
}
