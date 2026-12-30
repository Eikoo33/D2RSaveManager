//! Attack rating of a wearer, without its skills: its attack rating without its items, then
//! what each source of its items that count adds (`placement::attributes`), then what the
//! dexterity the items add brings, then their percent.
//!
//! The attack rating without the items is the own points of the wearer raised by 5 points per
//! point of dexterity above 7. The own points are the `ToHitFactor` of the class of a
//! character (`charstats.txt`), and the attack rating of the type of a mercenary at its level
//! (`hireling.txt` `AR` and `AR/Lvl`). The items then add:
//!
//! - their attack rating (`tohit`), the one per level (`item_tohit_perlevel`) included;
//! - 5 points per point of dexterity;
//! - their percent (`item_tohit_percent`) of the whole, the attack rating without the items
//!   included, rounded down once.
//!
//! Verified in the game: Eikar with its weapon set II (209), which has no percent; Urdyl, a
//! druid, for the percent of the whole, the attack rating without the items included
//! (325 × 1.25 = 406). The whole computation of a mercenary is deduced, to check.
//!
//! Not counted: the attack rating against demons or undead (`item_demon_tohit`,
//! `item_undead_tohit`), the auras and the skills.

use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::mercenaries::Mercenaries;
use d2r_game_data::skills_and_classes::SkillsAndClasses;
use d2r_save::character::Character;

use super::{Bonuses, Detail, Source, in_detail};
use crate::placement::attributes::{
    WeaponSet, character_detailed_totals, mercenary_items_detailed_totals, mercenary_level,
};

/// The attack rating of a wearer: without and with its items, and the parts of the latter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttackRating {
    /// The attack rating without the items.
    pub base: i64,
    /// The attack rating with the items.
    pub with_items: i64,
    /// The parts of the attack rating with the items: the base, then each source that adds
    /// attack rating, the dexterity of the items and their percent, adding up to it.
    pub detail: Detail,
}

/// The attack rating of `character` with the weapon set `weapon_set`, without its skills.
pub fn character_attack_rating(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
) -> AttackRating {
    let bonuses = character_detailed_totals(kind, character, weapon_set).into();
    character_rating(kind, character, &bonuses)
}

/// The attack rating of `character` with the bonuses `bonuses` of its sources.
pub(super) fn character_rating(
    kind: GameKind,
    character: &Character,
    bonuses: &Bonuses,
) -> AttackRating {
    let points = SkillsAndClasses::game(kind)
        .class_def(i32::from(character.class_id))
        .map_or(0, |class| i64::from(class.to_hit_factor));
    attack_rating(
        CodecTables::game(kind),
        base_attack_rating(points, character.dexterity),
        bonuses,
    )
}

/// The attack rating of the mercenary of `character`, without its skills, both weapons counted
/// when it holds two; `None` without a mercenary, or when its type or its experience is unknown.
pub fn mercenary_attack_rating(kind: GameKind, character: &Character) -> Option<AttackRating> {
    let mercenary = mercenary_level(kind, character)?;
    let totals = mercenary_items_detailed_totals(kind, character, mercenary);
    Some(mercenary_rating(kind, mercenary, &totals.into()))
}

/// The attack rating of a mercenary of type and level `mercenary` with the bonuses `bonuses`
/// of its sources.
pub(super) fn mercenary_rating(
    kind: GameKind,
    (mercenary_type, level): (u16, u8),
    bonuses: &Bonuses,
) -> AttackRating {
    let attributes = Mercenaries::game(kind)
        .attributes(mercenary_type, level)
        .expect("a type with a level has attributes");
    attack_rating(
        CodecTables::game(kind),
        base_attack_rating(i64::from(attributes.attack_rating), attributes.dexterity),
        bonuses,
    )
}

/// Attack rating a point of dexterity gives: game knowledge (no table of the game gives it).
const PER_DEXTERITY: i64 = 5;

/// The points of dexterity that give no attack rating: game knowledge (no table of the game
/// gives them).
const DEXTERITY_WITHOUT_RATING: i64 = 7;

/// The attack rating without its items of a wearer of own points `points` and of dexterity
/// `dexterity` without its items.
fn base_attack_rating(points: i64, dexterity: u32) -> i64 {
    points + PER_DEXTERITY * (i64::from(dexterity) - DEXTERITY_WITHOUT_RATING)
}

/// The attack rating of a wearer of attack rating `base` without its items, with the bonuses
/// `bonuses` of its sources, the stats read in `tables`.
fn attack_rating(tables: &CodecTables, base: i64, bonuses: &Bonuses) -> AttackRating {
    let lines = |bonuses: &Bonuses, point: i64| rating_lines(tables, base * point, bonuses, point);
    let steps = bonuses.steps(lines, 100);
    let [with_items] = steps.bounds();
    AttackRating {
        base,
        with_items,
        detail: in_detail(steps),
    }
}

/// The lines of the attack rating, in hundredths of a point. When a point is `point` in the attack
/// rating `base` and in the bonuses `bonuses`, it is `point` × `point` in the lines.
fn rating_lines(
    tables: &CodecTables,
    base: i64,
    bonuses: &Bonuses,
    point: i64,
) -> Vec<(Source, i64)> {
    let id = |name: &str| tables.stat_id(name).expect("a stat of the game");
    let flat = id("tohit");
    let dexterity = PER_DEXTERITY * bonuses.total.get(id("dexterity"));
    let sum = base + bonuses.total.get(flat) + dexterity;
    let percent = id("item_tohit_percent");
    let skills: Vec<(Source, i64)> = bonuses
        .sources
        .iter()
        .filter(|(source, _)| source.is_skill())
        .map(|(source, totals)| (source.clone(), totals.get(percent)))
        .collect();
    let total_percent = bonuses.total.get(percent);
    let skills_percent: i64 = skills.iter().map(|(_, percent)| percent).sum();
    let flat_lines = bonuses.sources.iter();
    let flat_lines = flat_lines.map(|(source, totals)| (source.clone(), totals.get(flat)));
    let percents = std::iter::once((Source::Percent, total_percent - skills_percent));
    std::iter::once((Source::Base, base))
        .chain(flat_lines)
        .chain([(Source::Dexterity, dexterity)])
        .map(|(source, points)| (source, 100 * point * points))
        .chain(
            percents
                .chain(skills)
                .map(|(source, percent)| (source, sum * percent)),
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use d2r_game_data::codec_tables::CodecTables;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_save::character::Character;
    use d2r_save::item::{Item, Mode};
    use d2r_test_tag::tag;

    use super::{AttackRating, character_attack_rating, mercenary_attack_rating};
    use crate::placement::attributes::WeaponSet;
    use crate::statistics::{Contribution, Source};

    /// The base, the total and the lines of an attack rating.
    type Shown = (i64, i64, Vec<(String, i64)>);

    /// The lines of `rating`, each item of `items` named by its slot.
    fn lines(rating: &AttackRating, items: &[Item]) -> Vec<(String, i64)> {
        rating
            .detail
            .iter()
            .map(|Contribution { source, value }| {
                let name = match source {
                    Source::Item { index } => format!("slot {}", items[*index].body_location),
                    other => format!("{other:?}"),
                };
                (name, *value)
            })
            .collect()
    }

    /// The lines `lines`, as [`lines`] gives them.
    fn named(lines: &[(&str, i64)]) -> Vec<(String, i64)> {
        lines
            .iter()
            .map(|&(name, value)| (name.to_owned(), value))
            .collect()
    }

    /// The reference character `bytes` (`backend/testdata/saves/`).
    fn reference(bytes: &[u8]) -> Character {
        d2r_save::character::read_d2s(bytes).expect("a reference save")
    }

    /// The attack rating of the reference warlock Eikar with the weapon set `weapon_set`: its
    /// base, its total and its lines.
    fn eikar(weapon_set: WeaponSet) -> Shown {
        let eikar = reference(include_bytes!("../../../../testdata/saves/Eikar.d2s"));
        let rating = character_attack_rating(GameKind::Warlock, &eikar, weapon_set);
        let lines = lines(&rating, &eikar.items);
        (rating.base, rating.with_items, lines)
    }

    /// Eikar, a warlock (`ToHitFactor` 5) of dexterity 20 without its items and 27 with them,
    /// shows 209 in the game with its weapon set II: 5 × (20 − 7) + 5, its two rings and
    /// 5 × 7 for the dexterity of its items.
    #[tag(integration)]
    #[test]
    fn attack_rating_of_the_reference_warlock_as_the_game_shows_it() {
        let lines = named(&[
            ("Base", 70),
            ("slot 6", 28),
            ("slot 7", 76),
            ("Dexterity", 35),
        ]);
        assert_eq!(eikar(WeaponSet::Second), (70, 209, lines));
    }

    /// With the weapon set I, its staff, whose requirements are not met, adds nothing and its
    /// grimoire has no attack rating (not checked in the game).
    #[tag(integration)]
    #[test]
    fn attack_rating_of_the_reference_warlock_with_its_grimoire() {
        assert_eq!(eikar(WeaponSet::First), eikar(WeaponSet::Second));
    }

    const DEXTERITY: i32 = 2;
    const ATTACK_RATING: i32 = 19;
    const ATTACK_RATING_PERCENT: i32 = 119;
    const ATTACK_RATING_PER_LEVEL: i32 = 224;
    const ATTACK_RATING_AGAINST_DEMONS: i32 = 123;
    const ATTACK_RATING_AGAINST_UNDEAD: i32 = 124;

    /// Identifiers of the stats of `itemstatcost.txt` the tests use, checked by their name.
    #[tag(unit)]
    #[test]
    fn the_stats_of_the_tests_are_those_of_the_game() {
        let tables = CodecTables::game(GameKind::Warlock);
        for (id, name) in [
            (DEXTERITY, "dexterity"),
            (ATTACK_RATING, "tohit"),
            (ATTACK_RATING_PERCENT, "item_tohit_percent"),
            (ATTACK_RATING_PER_LEVEL, "item_tohit_perlevel"),
            (ATTACK_RATING_AGAINST_DEMONS, "item_demon_tohit"),
            (ATTACK_RATING_AGAINST_UNDEAD, "item_undead_tohit"),
        ] {
            assert_eq!(tables.stat_id(name), Some(id), "{name}");
        }
    }

    /// Ring worn on `slot`, with `stats`.
    fn ring(slot: u8, stats: &[(i32, i32)]) -> Item {
        Item {
            code: "rin".to_owned(),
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

    /// The attack rating of a sorceress (`ToHitFactor` −15) of level 51 and of dexterity 41
    /// wearing `items`: its base, its total and its lines. Its base is 5 × (41 − 7) − 15.
    fn sorceress(items: Vec<Item>) -> Shown {
        let character = Character {
            class_id: 1,
            level: 51,
            dexterity: 41,
            items,
            ..Character::default()
        };
        let rating = character_attack_rating(GameKind::Warlock, &character, WeaponSet::First);
        let lines = lines(&rating, &character.items);
        (rating.base, rating.with_items, lines)
    }

    #[tag(unit)]
    #[test]
    fn the_percent_of_every_item_raises_the_whole_and_the_bonuses_against_a_kind_do_not_count() {
        let items = vec![
            ring(
                6,
                &[
                    (ATTACK_RATING, 20),
                    (ATTACK_RATING_PERCENT, 10),
                    (ATTACK_RATING_AGAINST_DEMONS, 1000),
                    (ATTACK_RATING_AGAINST_UNDEAD, 1000),
                ],
            ),
            ring(7, &[(ATTACK_RATING_PERCENT, 7), (DEXTERITY, 3)]),
        ];
        // 155 + 20 + 5 × 3 = 190, + 17 %: 222.3, rounded down
        assert_eq!(
            sorceress(items),
            (
                155,
                222,
                named(&[
                    ("Base", 155),
                    ("slot 6", 20),
                    ("Dexterity", 15),
                    ("Percent", 32),
                ])
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn the_attack_rating_per_level_is_rounded_once_over_the_items() {
        // 3 / 2 per level at level 51: 76.5 on each ring, 153 on both
        let items = vec![
            ring(6, &[(ATTACK_RATING_PER_LEVEL, 3)]),
            ring(7, &[(ATTACK_RATING_PER_LEVEL, 3)]),
        ];
        assert_eq!(
            sorceress(items),
            (
                155,
                308,
                named(&[("Base", 155), ("slot 6", 77), ("slot 7", 76),])
            )
        );
    }

    /// At level 51: 76.5 on each ring, 153 on both, and 7 % of 308, 21.56. The value is
    /// 308 + 21 = 329, one point above the lines rounded down.
    #[tag(unit)]
    #[test]
    fn the_largest_decimals_of_the_attack_rating_can_be_those_of_the_percent() {
        let per_level = (ATTACK_RATING_PER_LEVEL, 3);
        let items = vec![
            ring(6, &[per_level, (ATTACK_RATING_PERCENT, 7)]),
            ring(7, &[per_level]),
        ];
        let lines = [
            ("Base", 155),
            ("slot 6", 76),
            ("slot 7", 76),
            ("Percent", 22),
        ];
        assert_eq!(sorceress(items), (155, 329, named(&lines)));
    }

    #[tag(unit)]
    #[test]
    fn a_character_of_an_unknown_class_has_the_attack_rating_of_its_dexterity() {
        let character = Character {
            class_id: 99,
            dexterity: 41,
            ..Character::default()
        };
        let rating = character_attack_rating(GameKind::Warlock, &character, WeaponSet::First);
        assert_eq!((rating.base, rating.with_items), (170, 170));
    }

    /// The attack rating of a desert mercenary of act 2 in Hell (type 34) of level 94 wearing
    /// `merc_items`: its base, its total and its lines. Its base is 1196 + 36 × 19
    /// (`hireling.txt`, row of level 75) and 5 × (167 − 7) for its dexterity.
    fn desert_mercenary(merc_items: Vec<Item>) -> Option<Shown> {
        mercenary(34, merc_items)
    }

    /// The attack rating of a mercenary of type `mercenary_type` wearing `merc_items`: its base,
    /// its total and its lines.
    fn mercenary(mercenary_type: u16, merc_items: Vec<Item>) -> Option<Shown> {
        let character = Character {
            has_mercenary: true,
            mercenary_type: Some(mercenary_type),
            mercenary_experience: Some(110_609_912),
            merc_items,
            ..Character::default()
        };
        let rating = mercenary_attack_rating(GameKind::Warlock, &character)?;
        let lines = lines(&rating, &character.merc_items);
        Some((rating.base, rating.with_items, lines))
    }

    #[tag(unit)]
    #[test]
    fn a_mercenary_has_the_attack_rating_of_its_type_of_its_dexterity_and_of_its_items() {
        let merc_items = vec![ring(
            6,
            &[
                (ATTACK_RATING, 20),
                (ATTACK_RATING_PERCENT, 10),
                (DEXTERITY, 3),
            ],
        )];
        // 2680 + 20 + 5 × 3 = 2715, + 10 %: 2986.5, rounded down
        assert_eq!(
            desert_mercenary(merc_items),
            Some((
                2680,
                2986,
                named(&[
                    ("Base", 2680),
                    ("slot 6", 20),
                    ("Dexterity", 15),
                    ("Percent", 271),
                ])
            ))
        );
    }

    /// The barbarian of act 5 that holds two swords (type 38). The attack rating of each sword
    /// is in `two_weapons`.
    #[tag(unit)]
    #[test]
    fn the_attack_rating_of_a_mercenary_with_two_weapons_counts_both_as_that_of_a_character() {
        let sword = |slot, stats: &[(i32, i32)]| Item {
            code: "ssd".to_owned(),
            ..ring(slot, stats)
        };
        let swords = vec![
            sword(5, &[(ATTACK_RATING, 1000), (DEXTERITY, 3)]),
            sword(4, &[(ATTACK_RATING, 7)]),
        ];
        // level 92: 1520 + 45 × 12 and 5 × (144 − 7), then 5 × 3
        assert_eq!(
            mercenary(38, swords),
            Some((
                2745,
                3767,
                named(&[
                    ("Base", 2745),
                    ("slot 4", 7),
                    ("slot 5", 1000),
                    ("Dexterity", 15),
                ])
            ))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_character_without_a_mercenary_has_no_attack_rating_of_a_mercenary() {
        assert_eq!(
            mercenary_attack_rating(GameKind::Warlock, &Character::default()),
            None
        );
    }

    /// Ilda's mercenary, a desert mercenary of act 2 in Hell (type 12) of level 90 and of
    /// dexterity 161 without its items and 166 with them: 1196 + 36 × 15 and 5 × (161 − 7),
    /// 5 × 5 for the dexterity of its items, and the 182 % of its Insight: 4606.4, rounded
    /// down (not checked in the game).
    #[tag(integration)]
    #[test]
    fn attack_rating_of_the_mercenary_of_the_reference_character_ilda() {
        let ilda = reference(include_bytes!("../../../../testdata/saves/Ilda.d2s"));
        let rating = mercenary_attack_rating(GameKind::Warlock, &ilda).expect("a mercenary");
        assert_eq!((rating.base, rating.with_items), (2506, 7137));
        assert_eq!(
            lines(&rating, &ilda.merc_items),
            named(&[("Base", 2506), ("Dexterity", 25), ("Percent", 4606)])
        );
    }
}
