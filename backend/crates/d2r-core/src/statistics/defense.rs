//! Defense of a wearer, as the game shows it: its defense without its items, then what each
//! source of its items that count adds (`placement::attributes`: an item with its runeword
//! and its sockets, its own set bonuses, a whole set), then what the dexterity the items add
//! brings.
//!
//! The defense without the items is a quarter of the dexterity without them, rounded down. A
//! mercenary adds to it the defense of its type at its level (`hireling.txt` `Defense` and
//! `Def/Lvl`); a character has nothing else. The items then add:
//!
//! - an armour (an item with a defense of its own, the ethereal bonus already in the save)
//!   gives its defense raised by its enhanced defense (`item_armor_percent`, `op` 13: a
//!   percent of the defense of the item itself), rounded down, as its card in the game shows
//!   it; its own set bonuses give what their enhanced defense adds to it;
//! - every source adds its defense (`armorclass`) and its defense per level
//!   (`item_armor_perlevel`, `op` 4: the value × the level of the wearer / 2^`op param`,
//!   rounded down);
//! - the enhanced defense of an item without a defense of its own (a weapon, a ring, a whole
//!   set) gives nothing: `op` 13 only enhances the item that carries it;
//! - the dexterity of the items raises the quarter of the dexterity.
//!
//! Verified in the game: Ilda's mercenary (2,568) and Eikar with its weapon set II (259).
//!
//! Not counted: the defense against melee or missiles (`armorclass_vs_hth`,
//! `armorclass_vs_missile`), the auras and the skills.

use std::collections::HashMap;

use d2r_save::character::Character;
use d2r_save::item::{Item, ItemStat};

use super::{Detail, Source, detail};
use crate::codec_tables::CodecTables;
use crate::game_mode::GameKind;
use crate::mercenaries::Mercenaries;
use crate::placement::attributes::{
    ItemSource, StatTotals, WeaponSet, character_source_stats, mercenary_level,
    mercenary_source_stats,
};

/// The defense of a wearer: its base defense and its defense with its items, and the parts of
/// the latter.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Defense {
    /// The defense without the items: that of the type of a mercenary at its level
    /// (`hireling.txt`) and a quarter of the dexterity without the items, rounded down.
    pub base: i64,
    /// The defense with the items and a quarter of the dexterity with them, rounded down.
    pub with_items: i64,
    /// The parts of the defense with the items: the base defense, then each source that
    /// adds defense, then the dexterity (what the dexterity of the items adds to the quarter
    /// of the base, left out when nothing), adding up to it.
    pub detail: Detail,
}

/// The defense of a mercenary.
pub type MercenaryDefense = Defense;

/// The defense of the mercenary of `character`, of dexterity `base_dexterity` without its
/// items and `dexterity` with them; `None` without a mercenary, or when its type or its
/// experience is unknown.
pub fn mercenary_defense(
    kind: GameKind,
    character: &Character,
    base_dexterity: i64,
    dexterity: i64,
) -> Option<MercenaryDefense> {
    let (mercenary_type, level) = mercenary_level(kind, character)?;
    let base = i64::from(
        Mercenaries::game(kind)
            .attributes(mercenary_type, level)
            .expect("a type with a level has attributes")
            .defense,
    );
    let wearer = Wearer {
        base,
        level,
        base_dexterity,
        dexterity,
        items: &character.merc_items,
    };
    let sources = mercenary_source_stats(kind, character, (mercenary_type, level));
    Some(wearer.defense(CodecTables::game(kind), sources, &[]))
}

/// The defense of `character` with the weapon set `weapon_set`, of dexterity `dexterity` with
/// the items that count for it with this set. Its defense without its items is a quarter of
/// its dexterity alone.
pub fn character_defense(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    dexterity: i64,
) -> Defense {
    defense_with_skills(kind, character, weapon_set, dexterity, &[])
}

/// The defense of [`character_defense`] with the bonuses `skills` of the skills of
/// `character`, a line each after the dexterity.
pub(super) fn defense_with_skills(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    dexterity: i64,
    skills: &[(Source, StatTotals)],
) -> Defense {
    let sources = character_source_stats(kind, character, weapon_set);
    let wearer = Wearer {
        base: 0,
        level: character.level,
        base_dexterity: i64::from(character.dexterity),
        dexterity,
        items: &character.items,
    };
    wearer.defense(CodecTables::game(kind), sources, skills)
}

/// What the defense of a wearer needs to know of it, besides the stats of its items.
struct Wearer<'a> {
    /// Its defense without its dexterity nor its items.
    base: i64,
    /// Its level.
    level: u8,
    /// Its dexterity without its items.
    base_dexterity: i64,
    /// Its dexterity with its items.
    dexterity: i64,
    /// All its items, which the sources of its bonuses name by their index.
    items: &'a [Item],
}

impl Wearer<'_> {
    /// The defense of the wearer with the stats `sources` of its items that count and the
    /// bonuses `skills` of its skills, their identifiers read in `tables`.
    fn defense(
        &self,
        tables: &CodecTables,
        sources: Vec<(ItemSource, Vec<ItemStat>)>,
        skills: &[(Source, StatTotals)],
    ) -> Defense {
        let quarter = |dexterity: i64| dexterity.div_euclid(4);
        let base = self.base + quarter(self.base_dexterity);
        let mut lines = vec![(Source::Base, base)];
        let (items, armours) = self.item_lines(tables, sources);
        lines.extend(items);
        lines.push((
            Source::Dexterity,
            quarter(self.dexterity) - quarter(self.base_dexterity),
        ));
        lines.extend(skill_lines(tables, &armours, skills));
        Defense {
            base,
            with_items: lines.iter().map(|(_, value)| value).sum(),
            detail: detail(lines),
        }
    }

    /// What each of the `sources` adds to the defense of the wearer, and its armours.
    fn item_lines(
        &self,
        tables: &CodecTables,
        sources: Vec<(ItemSource, Vec<ItemStat>)>,
    ) -> (Vec<(Source, i64)>, Vec<Armour>) {
        let id = |name: &str| tables.stat_id(name).expect("a stat of the game");
        let (flat, percent) = (id("armorclass"), id("item_armor_percent"));
        let per_level = id("item_armor_perlevel");
        let shift = tables.stat(per_level).expect("a stat of the game").op_param;
        // each armour with its enhanced defense so far, by its index
        let mut armours: HashMap<usize, Armour> = HashMap::new();
        let mut lines = Vec::new();
        for (source, stats) in sources {
            let sum = |id: i32| -> i64 {
                stats
                    .iter()
                    .filter(|stat| stat.id == id)
                    .map(|stat| i64::from(stat.value))
                    .sum()
            };
            // what the enhanced defense of the source adds to the defense of its armour
            let enhanced = match source {
                ItemSource::Item { index } | ItemSource::OwnSetBonus { index } => {
                    // the item comes before its own set bonuses
                    let before = armours.get(&index).copied();
                    let armour = Armour {
                        defense: i64::from(self.items[index].defense.unwrap_or(0)),
                        percent: before.map_or(0, |armour| armour.percent) + sum(percent),
                    };
                    armours.insert(index, armour);
                    armour.enhanced(0) - before.map_or(0, |armour| armour.enhanced(0))
                }
                ItemSource::SetBonus { .. } => 0,
            };
            let leveled = (sum(per_level) * i64::from(self.level)).div_euclid(1 << shift);
            lines.push((Source::from(source), sum(flat) + leveled + enhanced));
        }
        (lines, armours.into_values().collect())
    }
}

/// An item with the percent that enhances its own defense.
#[derive(Clone, Copy)]
struct Armour {
    /// Its defense, 0 for an item without a defense of its own.
    defense: i64,
    /// Its enhanced defense, that of its own set bonuses included.
    percent: i64,
}

impl Armour {
    /// Its defense raised by its percent and by `more` percent, rounded down.
    fn enhanced(self, more: i64) -> i64 {
        (self.defense * (100 + self.percent + more)).div_euclid(100)
    }
}

/// What each of the `skills` adds to the defense of the `armours`: its percent
/// (`skill_armor_percent`, read in `tables`) is added to the enhanced defense of each armour.
fn skill_lines(
    tables: &CodecTables,
    armours: &[Armour],
    skills: &[(Source, StatTotals)],
) -> Vec<(Source, i64)> {
    let id = tables
        .stat_id("skill_armor_percent")
        .expect("a stat of the game");
    let given = |percent: i64| -> i64 {
        let more = |armour: &Armour| armour.enhanced(percent) - armour.enhanced(0);
        armours.iter().map(more).sum()
    };
    skills
        .iter()
        .map(|(source, totals)| (source.clone(), given(totals.get(id))))
        .collect()
}

#[cfg(test)]
mod tests {
    use d2r_save::character::Character;
    use d2r_save::item::{Item, ItemStat, Mode, QualityData};

    use super::{Defense, MercenaryDefense, character_defense, mercenary_defense};
    use crate::codec_tables::CodecTables;
    use crate::game_mode::GameKind;
    use crate::placement::attributes::WeaponSet;
    use crate::statistics::{Contribution, Source, character_statistics, mercenary_statistics};

    const ENHANCED_DEFENSE: i32 = 16;
    const DEFENSE: i32 = 31;
    const DEFENSE_PER_LEVEL: i32 = 214;

    /// Identifiers of the stats of `itemstatcost.txt` the tests use, checked by their name.
    #[test]
    fn the_stats_of_the_tests_are_those_of_the_game() {
        let tables = CodecTables::game(GameKind::Warlock);
        for (id, name) in [
            (ENHANCED_DEFENSE, "item_armor_percent"),
            (DEFENSE, "armorclass"),
            (DEFENSE_PER_LEVEL, "item_armor_perlevel"),
        ] {
            assert_eq!(tables.stat_id(name), Some(id), "{name}");
        }
    }

    /// Stats of identifiers and values `stats`.
    fn stats(stats: &[(i32, i32)]) -> Vec<ItemStat> {
        stats
            .iter()
            .map(|&(id, value)| ItemStat {
                id,
                layer: 0,
                value,
            })
            .collect()
    }

    /// Item of base `code` and of base defense `defense`, worn on `slot`, with `stats`.
    fn worn(code: &str, slot: u8, defense: Option<i32>, stats: &[(i32, i32)]) -> Item {
        Item {
            code: code.to_owned(),
            defense,
            stats: self::stats(stats),
            mode: Mode::Equipped,
            body_location: slot,
            ..Item::new(0)
        }
    }

    /// A desert mercenary of act 2 in Hell (type 34) of level 94 wearing `merc_items`: base
    /// defense 1027 + 28 × 19 = 1559 (`hireling.txt`, row of level 75).
    fn hiring(merc_items: Vec<d2r_save::item::Item>) -> Character {
        Character {
            has_mercenary: true,
            mercenary_type: Some(34),
            mercenary_experience: Some(110_609_912),
            merc_items,
            ..Character::default()
        }
    }

    /// The defense of the mercenary of `character`, without dexterity.
    fn defense(character: &Character) -> Option<MercenaryDefense> {
        mercenary_defense(GameKind::Warlock, character, 0, 0)
    }

    /// The parts `lines`.
    fn detail(lines: &[(Source, i64)]) -> Vec<Contribution> {
        lines
            .iter()
            .map(|(source, value)| Contribution {
                source: source.clone(),
                value: *value,
            })
            .collect()
    }

    #[test]
    fn a_naked_mercenary_has_the_defense_of_its_type_and_level() {
        assert_eq!(
            defense(&hiring(vec![])),
            Some(MercenaryDefense {
                base: 1559,
                with_items: 1559,
                detail: detail(&[(Source::Base, 1559)]),
            })
        );
    }

    #[test]
    fn a_quarter_of_the_dexterity_rounded_down_adds_to_the_base_and_to_the_defense_with_items() {
        // 101 / 4 = 25.25 and 110 / 4 = 27.5, rounded down: 25 in the base, 2 more with items
        let merc_items = vec![worn("rin", 6, None, &[(DEFENSE, 10)])];
        assert_eq!(
            mercenary_defense(GameKind::Warlock, &hiring(merc_items), 101, 110),
            Some(MercenaryDefense {
                base: 1584,
                with_items: 1596,
                detail: detail(&[
                    (Source::Base, 1584),
                    (Source::Item { index: 0 }, 10),
                    (Source::Dexterity, 2),
                ]),
            })
        );
    }

    #[test]
    fn the_dexterity_line_is_left_out_when_the_items_add_no_quarter_of_dexterity() {
        // 100 / 4 and 103 / 4 both give 25
        assert_eq!(
            mercenary_defense(GameKind::Warlock, &hiring(vec![]), 100, 103),
            Some(MercenaryDefense {
                base: 1584,
                with_items: 1584,
                detail: detail(&[(Source::Base, 1584)]),
            })
        );
    }

    #[test]
    fn a_mercenary_without_a_known_type_has_no_defense() {
        assert_eq!(defense(&Character::default()), None);
    }

    #[test]
    fn an_armour_gives_its_defense_with_its_enhanced_defense_and_any_item_its_defense() {
        let merc_items = vec![
            // 101 + 33 %, rounded down, + 20
            worn(
                "chn",
                3,
                Some(101),
                &[(ENHANCED_DEFENSE, 33), (DEFENSE, 20)],
            ),
            // the enhanced defense of an item without defense gives nothing
            worn("rin", 6, None, &[(ENHANCED_DEFENSE, 50), (DEFENSE, 10)]),
        ];
        assert_eq!(
            defense(&hiring(merc_items)),
            Some(MercenaryDefense {
                base: 1559,
                with_items: 1723,
                detail: detail(&[
                    (Source::Base, 1559),
                    (Source::Item { index: 0 }, 154),
                    (Source::Item { index: 1 }, 10),
                ]),
            })
        );
    }

    #[test]
    fn the_defense_per_level_counts_eighths_of_the_level_of_the_mercenary_on_any_item() {
        let merc_items = vec![
            // 1 + 3 × 94 / 8 = 35.25, rounded down
            worn("chn", 3, Some(1), &[(DEFENSE_PER_LEVEL, 3)]),
            // 8 × 94 / 8
            worn("rin", 6, None, &[(DEFENSE_PER_LEVEL, 8)]),
        ];
        assert_eq!(
            defense(&hiring(merc_items)).map(|defense| defense.detail),
            Some(detail(&[
                (Source::Base, 1559),
                (Source::Item { index: 0 }, 36),
                (Source::Item { index: 1 }, 94),
            ]))
        );
    }

    /// Set item of row `row` of `setitems.txt`, of base `code` and of base defense `defense`,
    /// worn on `slot`, with `stats` and `own` in its own set bonus list 1.
    fn set_piece(
        (code, row): (&str, u16),
        slot: u8,
        defense: Option<i32>,
        stats: &[(i32, i32)],
        own: &[(i32, i32)],
    ) -> Item {
        Item {
            quality: QualityData::Set { row },
            set_bonus_mask: u8::from(!own.is_empty()),
            set_bonus_stats: vec![self::stats(own)],
            ..worn(code, slot, defense, stats)
        }
    }

    #[test]
    fn the_own_set_bonuses_enhance_their_piece_and_the_whole_sets_add_their_defense() {
        let merc_items = vec![
            // Cathan's Mesh: 101 + 33 %; its own bonuses, with Cathan's Seal, raise the
            // enhanced defense to 83 %: 184, 50 more, and add 10
            set_piece(
                ("chn", 26),
                3,
                Some(101),
                &[(ENHANCED_DEFENSE, 33)],
                &[(ENHANCED_DEFENSE, 50), (DEFENSE, 10)],
            ),
            set_piece(("rin", 29), 6, None, &[], &[]),
            // Cleglaw's Claw and Cleglaw's Pincers: 50 with 2 pieces of Cleglaw's Brace
            set_piece(("sml", 7), 5, Some(20), &[], &[]),
            set_piece(("mgl", 8), 10, Some(3), &[], &[]),
        ];
        assert_eq!(
            defense(&hiring(merc_items)).map(|defense| defense.detail),
            Some(detail(&[
                (Source::Base, 1559),
                (Source::Item { index: 0 }, 134),
                (Source::OwnSetBonus { index: 0 }, 60),
                (Source::Item { index: 2 }, 20),
                (Source::Item { index: 3 }, 3),
                (
                    Source::SetBonus {
                        set_key: "Cleglaw's Brace".to_owned(),
                        pieces: 2
                    },
                    50
                ),
            ]))
        );
    }

    /// The mercenary of the reference character `bytes` (`backend/testdata/saves/`), with its
    /// dexterity without and with its items.
    fn reference(bytes: &[u8]) -> Option<MercenaryDefense> {
        let character = d2r_save::character::read_d2s(bytes).expect("a reference save");
        let statistics = mercenary_statistics(GameKind::Warlock, &character).expect("a mercenary");
        mercenary_defense(
            GameKind::Warlock,
            &character,
            statistics.base.dexterity,
            statistics.equipped.dexterity,
        )
    }

    /// Ilda's mercenary, a desert mercenary of act 2 in Hell (type 12) of level 90, 2,568 in
    /// the game: 1027 + 28 × 15 (row of level 75) and a quarter of its dexterity without items
    /// (40), its Andariel's Visage (Demonhead of 155, + 132 %: 359.6, rounded down), its
    /// ethereal Loricated Mail of Treachery (721, the ethereal bonus already in the save) and
    /// the quarter of its dexterity with them (166 / 4: 41, one more); Eikar's, naked, has its
    /// base defense alone (1559 and a quarter of its dexterity).
    #[test]
    fn defense_of_the_reference_mercenaries() {
        assert_eq!(
            reference(include_bytes!("../../../../testdata/saves/Ilda.d2s")),
            Some(MercenaryDefense {
                base: 1487,
                with_items: 2568,
                detail: detail(&[
                    (Source::Base, 1487),
                    (Source::Item { index: 0 }, 359),
                    (Source::Item { index: 1 }, 721),
                    (Source::Dexterity, 1),
                ]),
            })
        );
        assert_eq!(
            reference(include_bytes!("../../../../testdata/saves/Eikar.d2s"))
                .map(|defense| defense.with_items),
            Some(1600)
        );
    }

    /// Amazon of level 50, of strength 82 and of dexterity 41, with `items`.
    fn amazon(items: Vec<Item>) -> Character {
        Character {
            class_id: 0,
            level: 50,
            strength: 82,
            dexterity: 41,
            items,
            ..Character::default()
        }
    }

    /// The defense of `character` with the weapon set I, its items adding no dexterity.
    fn first_set_defense(character: &Character) -> Defense {
        let dexterity = i64::from(character.dexterity);
        character_defense(GameKind::Warlock, character, WeaponSet::First, dexterity)
    }

    #[test]
    fn a_naked_character_has_a_quarter_of_its_dexterity_rounded_down() {
        // 41 / 4 = 10.25
        assert_eq!(
            first_set_defense(&amazon(vec![])),
            Defense {
                base: 10,
                with_items: 10,
                detail: detail(&[(Source::Base, 10)]),
            }
        );
    }

    #[test]
    fn the_dexterity_the_items_add_to_a_character_has_its_own_line() {
        // 41 / 4 = 10.25 and 49 / 4 = 12.25, rounded down: 2 more with items
        let character = amazon(vec![]);
        assert_eq!(
            character_defense(GameKind::Warlock, &character, WeaponSet::First, 49),
            Defense {
                base: 10,
                with_items: 12,
                detail: detail(&[(Source::Base, 10), (Source::Dexterity, 2)]),
            }
        );
    }

    /// Charm of the inventory (page 0) or of the personal stash (page 4), with `stats`.
    fn charm(page: u8, stats: &[(i32, i32)]) -> Item {
        Item {
            code: "cm1".to_owned(),
            stats: self::stats(stats),
            mode: Mode::Stored,
            page: Some(page),
            ..Item::new(0)
        }
    }

    #[test]
    fn the_armours_and_any_counted_item_of_a_character_add_their_defense() {
        let items = vec![
            // not counted: the personal stash
            charm(4, &[(DEFENSE, 100)]),
            charm(0, &[(DEFENSE, 7)]),
            // 101 + 33 %, rounded down, + 20
            worn(
                "chn",
                3,
                Some(101),
                &[(ENHANCED_DEFENSE, 33), (DEFENSE, 20)],
            ),
            // the enhanced defense of an item without defense gives nothing
            worn("rin", 6, None, &[(ENHANCED_DEFENSE, 50), (DEFENSE, 10)]),
        ];
        assert_eq!(
            first_set_defense(&amazon(items)),
            Defense {
                base: 10,
                with_items: 181,
                detail: detail(&[
                    (Source::Base, 10),
                    (Source::Item { index: 2 }, 154),
                    (Source::Item { index: 3 }, 10),
                    (Source::Item { index: 1 }, 7),
                ]),
            }
        );
    }

    #[test]
    fn the_defense_per_level_of_a_character_counts_eighths_of_its_level() {
        // 3 × 50 / 8 = 18.75, rounded down
        let items = vec![worn("rin", 6, None, &[(DEFENSE_PER_LEVEL, 3)])];
        assert_eq!(
            first_set_defense(&amazon(items)).detail,
            detail(&[(Source::Base, 10), (Source::Item { index: 0 }, 18)])
        );
    }

    #[test]
    fn a_shield_adds_its_defense_with_the_weapon_set_that_holds_it() {
        let items = vec![
            worn("buc", 5, Some(6), &[]),
            // 10 + 50 %
            worn("buc", 12, Some(10), &[(ENHANCED_DEFENSE, 50)]),
        ];
        let character = amazon(items);
        let with =
            |weapon_set| character_defense(GameKind::Warlock, &character, weapon_set, 41).detail;
        assert_eq!(
            with(WeaponSet::First),
            detail(&[(Source::Base, 10), (Source::Item { index: 0 }, 6)])
        );
        assert_eq!(
            with(WeaponSet::Second),
            detail(&[(Source::Base, 10), (Source::Item { index: 1 }, 15)])
        );
    }

    #[test]
    fn an_armour_a_character_is_not_strong_enough_for_adds_no_defense() {
        // a chain mail requires a strength of 48
        let character = Character {
            strength: 47,
            ..amazon(vec![worn("chn", 3, Some(101), &[(DEFENSE, 20)])])
        };
        assert_eq!(
            first_set_defense(&character).detail,
            detail(&[(Source::Base, 10)])
        );
    }

    #[test]
    fn the_set_bonuses_of_a_character_add_their_defense() {
        let items = vec![
            // Cathan's Mesh: 101 + 33 %; its own bonuses, with Cathan's Seal, raise the
            // enhanced defense to 83 %: 184, 50 more, and add 10
            set_piece(
                ("chn", 26),
                3,
                Some(101),
                &[(ENHANCED_DEFENSE, 33)],
                &[(ENHANCED_DEFENSE, 50), (DEFENSE, 10)],
            ),
            set_piece(("rin", 29), 6, None, &[], &[]),
        ];
        assert_eq!(
            first_set_defense(&amazon(items)).detail,
            detail(&[
                (Source::Base, 10),
                (Source::Item { index: 0 }, 134),
                (Source::OwnSetBonus { index: 0 }, 60),
            ])
        );
    }

    /// The defense of the reference warlock Eikar with the weapon set `weapon_set`, each item
    /// named by its slot: its base defense, its total and its lines.
    fn eikar(weapon_set: WeaponSet) -> (i64, i64, Vec<(String, i64)>) {
        let bytes = include_bytes!("../../../../testdata/saves/Eikar.d2s");
        let character = d2r_save::character::read_d2s(bytes).expect("a reference save");
        let [first, second] = character_statistics(GameKind::Warlock, &character).equipped;
        let statistics = match weapon_set {
            WeaponSet::First => first,
            WeaponSet::Second => second,
        };
        let defense = character_defense(
            GameKind::Warlock,
            &character,
            weapon_set,
            statistics.dexterity,
        );
        let lines = defense
            .detail
            .into_iter()
            .map(|Contribution { source, value }| {
                let name = match source {
                    Source::Item { index } => {
                        format!("slot {}", character.items[index].body_location)
                    }
                    other => format!("{other:?}"),
                };
                (name, value)
            })
            .collect();
        (defense.base, defense.with_items, lines)
    }

    /// Eikar, a warlock of dexterity 20 without its items and 27 with them, shows 259 in the
    /// game with its weapon set II: its helm, its belt (63 + 100 %) and its gloves
    /// (12 + 25 %, + 10). Its boots, whose requirements are not met, add nothing.
    #[test]
    fn defense_of_the_reference_warlock_as_the_game_shows_it() {
        let lines = [
            ("Base", 5),
            ("slot 1", 102),
            ("slot 8", 126),
            ("slot 10", 25),
            ("Dexterity", 1),
        ]
        .map(|(name, value)| (name.to_owned(), value));
        assert_eq!(eikar(WeaponSet::Second), (5, 259, lines.to_vec()));
    }

    /// With the weapon set I, the grimoire in the left hand adds its defense, 49 + 154 % (not
    /// checked in the game); its staff, whose requirements are not met, adds nothing.
    #[test]
    fn defense_of_the_reference_warlock_with_its_grimoire() {
        let lines = [
            ("Base", 5),
            ("slot 1", 102),
            ("slot 5", 124),
            ("slot 8", 126),
            ("slot 10", 25),
            ("Dexterity", 1),
        ]
        .map(|(name, value)| (name.to_owned(), value));
        assert_eq!(eikar(WeaponSet::First), (5, 383, lines.to_vec()));
    }
}
