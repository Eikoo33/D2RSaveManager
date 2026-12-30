//! Advanced statistics of a wearer: the statistics with an `advdisplay` in `itemstatcost.txt`,
//! in the order of its rows, each the sum over the active items of the wearer
//! (`placement::attributes`), with its text and the detail of its sources. They are the lines of
//! the Advanced Stats screen of the game, plus those of the auras, the chances to cast and the
//! reanimations: the game does not list these three kinds, the application adds them.

use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_game_data::string_table::StringTable;
use d2r_save::character::Character;

use super::damage::{sheet_totals, sheet_totals_of_the_mercenary};
use super::shares::shared_lines;
use super::{Bonuses, Detail, Source, detail};
use crate::describe::item_describer::ItemDescriber;
use crate::describe::stat::shown_fraction;
use crate::describe::text_format::{Arg, format};
use crate::placement::attributes::{StatTotals, WeaponSet, mercenary_level};

/// A line of the advanced statistics: the sum of a statistic, never 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdvancedLine {
    /// Name of the statistic (`Stat` of `itemstatcost.txt`).
    pub stat: &'static str,
    /// The parameter of the statistic: the skill of an aura, the skill × 64 + the level of a
    /// chance to cast, the monster of a reanimation; 0 for a statistic without parameter.
    pub layer: i32,
    /// The sum over the active items, in the unit of the text (see `shown_value`) and with the
    /// sign it shows (see `ItemDescriber::shown_sign`).
    pub value: i64,
    /// The text of the game for that sum, in the language of the items.
    pub text: String,
    /// Whether the text shows a number (see `SummedStatText`).
    pub numbered: bool,
    /// The parts of the value, adding up to it.
    pub detail: Detail,
}

/// The advanced statistics of `character` with the items of `weapon_set`, their texts in
/// `language`. With two weapons, those that act on the hits count for the right hand only,
/// but the chances to cast and the reanimations.
pub fn character_advanced_lines(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    language: Language,
) -> Vec<AdvancedLine> {
    let detailed = sheet_totals(kind, character, weapon_set);
    advanced_lines(kind, &detailed.into(), language)
}

/// The advanced statistics of the mercenary of `character` with the items it wears, their texts
/// in `language`; `None` without a mercenary, or when its type or its experience is unknown.
pub fn mercenary_advanced_lines(
    kind: GameKind,
    character: &Character,
    language: Language,
) -> Option<Vec<AdvancedLine>> {
    let mercenary = mercenary_level(kind, character)?;
    let detailed = sheet_totals_of_the_mercenary(kind, character, mercenary);
    Some(advanced_lines(kind, &detailed.into(), language))
}

/// The advanced statistics of a wearer whose sources give `bonuses`, their texts in
/// `language`.
pub(super) fn advanced_lines(
    kind: GameKind,
    bonuses: &Bonuses,
    language: Language,
) -> Vec<AdvancedLine> {
    let describer = ItemDescriber::game(kind);
    let mut lines = Vec::new();
    for stat in CodecTables::game(kind).advanced_stats() {
        for (layer, value) in bonuses.total.layers(stat.id) {
            let sign = describer.shown_sign(stat, value);
            let (exact, unit) = shown_fraction(stat.desc_func, value);
            let shown = sign * (exact / unit);
            if shown == 0 {
                continue;
            }
            let Some(summed) = describer.summed_stat_text(stat.id, layer, value, language) else {
                continue;
            };
            // a percentage is rounded toward 0, like its text: the lines of a negative sum are shared
            // without its sign
            let without_sign = bonuses.sources.iter().map(|(source, totals)| {
                let (exact, _) = shown_fraction(stat.desc_func, on_layer(totals, stat.id, layer));
                (source.clone(), value.signum() * exact)
            });
            let parts = shared_lines(without_sign.collect(), unit)
                .into_iter()
                .map(|(source, part)| (source, shown.signum() * part))
                .collect();
            lines.push(AdvancedLine {
                stat: &stat.name,
                layer,
                value: shown,
                text: summed.text,
                numbered: summed.numbered,
                detail: detail(parts),
            });
        }
    }
    lines
}

/// The speeds that the skills and the auras give (`itemstatcost.txt`), each one with the key of its
/// text in the descriptions of the skills (`skilldesc.txt`).
const SPEEDS: [(&str, &str); 2] = [
    ("attackrate", "StrSkill106"),
    ("velocitypercent", "StrSkill89"),
];

/// The lines of the speeds that `skills` give (passive skills, auras, skills with a duration), their
/// texts in `language`. These speeds are
/// not those of the items (`item_fasterattackrate`, `item_fastermovevelocity`), so they are lines of
/// their own. The values of several sources add up: no table says it, to check in the game.
pub(super) fn speed_lines(
    tables: &CodecTables,
    skills: &[(Source, StatTotals)],
    language: Language,
) -> Vec<AdvancedLine> {
    let speeds = SPEEDS.into_iter().map(|(stat, key)| {
        let id = tables.stat_id(stat).expect("a stat of the game");
        let given = skills.iter();
        let given = given.map(|(source, totals)| (source.clone(), totals.get(id)));
        let detail = detail(given.collect());
        let value = detail.iter().map(|part| part.value).sum();
        let text = StringTable::game().get(key, language);
        AdvancedLine {
            stat,
            layer: 0,
            value,
            text: format(text, &[Arg::Int(value)]),
            numbered: true,
            detail,
        }
    });
    speeds.filter(|line| line.value != 0).collect()
}

/// The value of `totals` for the statistic `id` with the parameter `layer`, 0 without it.
fn on_layer(totals: &StatTotals, id: i32, layer: i32) -> i64 {
    totals
        .layers(id)
        .into_iter()
        .filter(|&(other, _)| other == layer)
        .map(|(_, value)| value)
        .sum()
}

#[cfg(test)]
mod tests {
    use d2r_game_data::codec_tables::CodecTables;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::language::Language;
    use d2r_save::character::Character;
    use d2r_save::item::{Item, Mode, QualityData};
    use d2r_test_tag::tag;

    use super::{AdvancedLine, character_advanced_lines, mercenary_advanced_lines};
    use crate::placement::attributes::WeaponSet;
    use crate::statistics::{Contribution, Source};

    const STRENGTH: i32 = 0;
    const DAMAGE_REDUCED: i32 = 34;
    const LIFE_STOLEN: i32 = 60;
    const MANA_STOLEN: i32 = 62;
    const LIGHT: i32 = 89;
    const CAST_RATE: i32 = 105;
    const PHYSICAL_RESIST: i32 = 36;
    const MAGIC_FIND: i32 = 80;
    const RUN_WALK: i32 = 96;
    const AURA: i32 = 151;
    const REANIMATE: i32 = 155;
    const FLEE: i32 = 112;
    const CRUSHING_BLOW: i32 = 136;
    const CAST_ON_ATTACK: i32 = 195;
    const CAST_ON_KILL: i32 = 196;
    const CAST_ON_HIT: i32 = 198;
    const CAST_WHEN_STRUCK: i32 = 201;
    const MAGIC_FIND_PER_LEVEL: i32 = 240;
    const ABSORB_COLD_BY_TIME: i32 = 288;
    const PHYSICAL_PIERCE: i32 = 366;
    /// Identifiers of auras (`skills.txt`).
    const MIGHT: i32 = 98;
    const HOLY_FREEZE: i32 = 114;
    /// Identifier of a monster (`monstats.txt`).
    const RETURNED: i32 = 1;

    /// Identifiers of the stats of `itemstatcost.txt` the tests use, checked by their name.
    #[tag(unit)]
    #[test]
    fn the_stats_of_the_tests_are_those_of_the_game() {
        let tables = CodecTables::game(GameKind::Warlock);
        for (id, name) in [
            (STRENGTH, "strength"),
            (DAMAGE_REDUCED, "normal_damage_reduction"),
            (LIFE_STOLEN, "lifedrainmindam"),
            (MANA_STOLEN, "manadrainmindam"),
            (LIGHT, "item_lightradius"),
            (CAST_RATE, "item_fastercastrate"),
            (PHYSICAL_RESIST, "damageresist"),
            (MAGIC_FIND, "item_magicbonus"),
            (RUN_WALK, "item_fastermovevelocity"),
            (AURA, "item_aura"),
            (REANIMATE, "item_reanimate"),
            (FLEE, "item_howl"),
            (CRUSHING_BLOW, "item_crushingblow"),
            (CAST_ON_ATTACK, "item_skillonattack"),
            (CAST_ON_KILL, "item_skillonkill"),
            (CAST_ON_HIT, "item_skillonhit"),
            (CAST_WHEN_STRUCK, "item_skillongethit"),
            (MAGIC_FIND_PER_LEVEL, "item_find_magic_perlevel"),
            (ABSORB_COLD_BY_TIME, "item_absorb_cold_bytime"),
            (PHYSICAL_PIERCE, "passive_dmg_pierce"),
        ] {
            assert_eq!(tables.stat_id(name), Some(id), "{name}");
        }
    }

    /// Ring with `stats` (identifier, layer, value), worn on the slot `slot`.
    fn ring(slot: u8, stats: &[(i32, i32, i32)]) -> Item {
        Item {
            code: "rin".to_owned(),
            stats: stats
                .iter()
                .map(|&(id, layer, value)| ItemStat { id, layer, value })
                .collect(),
            mode: Mode::Equipped,
            body_location: slot,
            ..Item::new(0)
        }
    }

    /// Amazon of level 50 wearing `items`.
    fn amazon(items: Vec<Item>) -> Character {
        Character {
            level: 50,
            items,
            ..Character::default()
        }
    }

    /// The advanced lines of `character` with the weapon set I, in English.
    fn lines(character: &Character) -> Vec<AdvancedLine> {
        character_advanced_lines(GameKind::Warlock, character, WeaponSet::First, Language::En)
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

    #[tag(unit)]
    #[test]
    fn a_line_is_the_sum_of_an_advanced_statistic_with_its_text_and_its_sources() {
        let character = amazon(vec![
            ring(6, &[(MAGIC_FIND, 0, 10), (DAMAGE_REDUCED, 0, 3)]),
            ring(7, &[(MAGIC_FIND, 0, 15)]),
        ]);
        let first = Source::Item { index: 0 };
        assert_eq!(
            lines(&character),
            [
                AdvancedLine {
                    stat: "normal_damage_reduction",
                    layer: 0,
                    value: 3,
                    text: "Damage Reduced by 3".to_owned(),
                    numbered: true,
                    detail: detail(&[(first.clone(), 3)]),
                },
                AdvancedLine {
                    stat: "item_magicbonus",
                    layer: 0,
                    value: 25,
                    text: "25% Better Chance of Getting Magic Items".to_owned(),
                    numbered: true,
                    detail: detail(&[(first, 10), (Source::Item { index: 1 }, 15)]),
                },
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_statistic_whose_sum_is_zero_gives_no_line() {
        let character = amazon(vec![
            ring(6, &[(MAGIC_FIND, 0, 5)]),
            ring(7, &[(MAGIC_FIND, 0, -5)]),
        ]);
        assert_eq!(lines(&character), []);
    }

    /// The identifier of the statistic of `line`.
    fn stat_id(line: &AdvancedLine) -> i32 {
        let id = CodecTables::game(GameKind::Warlock).stat_id(line.stat);
        id.expect("a stat of the game")
    }

    /// The statistic, the parameter, the value and the text of `lines`.
    fn summary(lines: &[AdvancedLine]) -> Vec<(i32, i32, i64, &str)> {
        lines
            .iter()
            .map(|line| (stat_id(line), line.layer, line.value, line.text.as_str()))
            .collect()
    }

    #[tag(unit)]
    #[test]
    fn a_statistic_with_a_parameter_gives_a_line_for_each_parameter_in_their_order() {
        let (nova, frost_nova) = (48 * 64 + 7, 44 * 64 + 3);
        let character = amazon(vec![
            ring(
                6,
                &[
                    (AURA, HOLY_FREEZE, 2),
                    (AURA, MIGHT, 5),
                    (CAST_ON_HIT, nova, 10),
                ],
            ),
            ring(7, &[(CAST_ON_HIT, frost_nova, 8), (AURA, MIGHT, 1)]),
            ring(10, &[(REANIMATE, RETURNED, 4)]),
        ]);
        let lines = lines(&character);
        assert_eq!(
            summary(&lines),
            [
                (AURA, MIGHT, 6, "Level 6 Might Aura When Equipped"),
                (
                    AURA,
                    HOLY_FREEZE,
                    2,
                    "Level 2 Holy Freeze Aura When Equipped"
                ),
                (REANIMATE, RETURNED, 4, "4% Reanimate as: Returned"),
                (
                    CAST_ON_HIT,
                    frost_nova,
                    8,
                    "8% Chance to cast level 3 Frost Nova on striking"
                ),
                (
                    CAST_ON_HIT,
                    nova,
                    10,
                    "10% Chance to cast level 7 Nova on striking"
                ),
            ]
        );
        // each line has the parts of its own parameter alone
        assert_eq!(
            lines[0].detail,
            detail(&[
                (Source::Item { index: 0 }, 5),
                (Source::Item { index: 1 }, 1)
            ])
        );
        assert_eq!(lines[1].detail, detail(&[(Source::Item { index: 0 }, 2)]));
    }

    #[tag(unit)]
    #[test]
    fn a_statistic_per_level_counts_in_its_target_and_its_sources_share_the_missing_point() {
        // at level 50, each ring gives 2 / 8 per level, 12.5: 25 together, 12 each alone
        let per_level = [(MAGIC_FIND_PER_LEVEL, 0, 2)];
        let character = amazon(vec![ring(6, &per_level), ring(7, &per_level)]);
        let lines = lines(&character);
        assert_eq!(
            summary(&lines),
            [(
                MAGIC_FIND,
                0,
                25,
                "25% Better Chance of Getting Magic Items"
            )]
        );
        assert_eq!(
            lines[0].detail,
            detail(&[
                (Source::Item { index: 0 }, 13),
                (Source::Item { index: 1 }, 12),
            ])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_statistic_in_128ths_is_in_percent_like_its_text_and_its_sources_share_the_missing_point() {
        let flee = |parts: [i32; 2]| {
            let [first, second] = parts.map(|value| [(FLEE, 0, value)]);
            lines(&amazon(vec![ring(6, &first), ring(7, &second)]))
                .into_iter()
                .map(|line| (line.value, line.text, line.detail))
                .collect::<Vec<_>>()
        };
        // 20 / 128 is 15.6 %, 10 / 128 is 7.8 %
        assert_eq!(
            flee([10, 10]),
            [(
                15,
                "Hit Causes Monster to Flee +15%".to_owned(),
                detail(&[
                    (Source::Item { index: 0 }, 8),
                    (Source::Item { index: 1 }, 7),
                ])
            )]
        );
        // a negative percentage is rounded toward 0 too: −30 / 128 is −23.4 %, −20 / 128 is
        // −15.6 %, −10 / 128 is −7.8 %
        let negative = flee([-20, -10]);
        assert_eq!(
            (negative[0].0, &negative[0].2),
            (
                -23,
                &detail(&[
                    (Source::Item { index: 0 }, -15),
                    (Source::Item { index: 1 }, -8),
                ])
            )
        );
        // 1 / 128 is 0.8 %, and 65 / 128 is 50.8 %: the line of the first is left out
        assert_eq!(
            flee([64, 1]),
            [(
                50,
                "Hit Causes Monster to Flee +50%".to_owned(),
                detail(&[(Source::Item { index: 0 }, 50)])
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_statistic_shown_with_a_minus_is_negative_like_its_text_with_its_sources() {
        let pierce = [(PHYSICAL_PIERCE, 0, 9)];
        let lines = lines(&amazon(vec![ring(6, &pierce), ring(7, &pierce)]));
        assert_eq!(
            summary(&lines),
            [(
                PHYSICAL_PIERCE,
                0,
                -18,
                "-18% to Enemy Physical Damage Resistance"
            )]
        );
        assert_eq!(
            lines[0].detail,
            detail(&[
                (Source::Item { index: 0 }, -9),
                (Source::Item { index: 1 }, -9),
            ])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_physical_damage_increased_is_positive_like_its_text_and_an_opposite_source_negative() {
        let character = amazon(vec![
            ring(6, &[(PHYSICAL_RESIST, 0, 5)]),
            ring(7, &[(PHYSICAL_RESIST, 0, -15)]),
        ]);
        let lines = lines(&character);
        assert_eq!(
            summary(&lines),
            [(
                PHYSICAL_RESIST,
                0,
                10,
                "Physical Damage Received Increased by 10%"
            )]
        );
        assert_eq!(
            lines[0].detail,
            detail(&[
                (Source::Item { index: 0 }, -5),
                (Source::Item { index: 1 }, 15),
            ])
        );
    }

    /// The first number of `text`, with its sign. The value of a line comes first in every text,
    /// before the level or the identifier of a skill. The minus of the string and the one of a
    /// negative value cancel out: "--37%" is 37.
    fn shown_number(text: &str) -> i64 {
        let digit = |c: char| c.is_ascii_digit();
        let (before, number) = text.split_at(text.find(digit).expect("a number"));
        let number = number.split(|c| !digit(c)).next().expect("a first part");
        let minuses = before.len() - before.trim_end_matches('-').len();
        let sign = if minuses % 2 == 0 { 1 } else { -1 };
        sign * number.parse::<i64>().expect("digits")
    }

    #[tag(unit)]
    #[test]
    fn the_value_and_the_sources_of_every_line_have_the_sign_and_the_number_of_its_text() {
        // the parameter names a skill and its level for the chances to cast; the other texts
        // ignore it, or name a skill or a monster after the value
        let nova = 48 * 64 + 7;
        let mut checked = Vec::new();
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let tables = CodecTables::game(kind);
            // the blinded and the frozen targets only show a value over 1
            for (first, second, numbered) in [(30, 7, 69), (-30, -7, 67), (-37, 7, 67)] {
                let worn = |slot, value| {
                    let stats = tables.advanced_stats().into_iter();
                    ring(
                        slot,
                        &stats.map(|s| (s.id, nova, value)).collect::<Vec<_>>(),
                    )
                };
                let character = amazon(vec![worn(6, first), worn(7, second)]);
                for language in [Language::En, Language::Fr] {
                    let mut lines =
                        character_advanced_lines(kind, &character, WeaponSet::First, language);
                    lines.retain(|line| line.numbered);
                    assert_eq!(lines.len(), numbered, "{first} and {second}");
                    checked.extend(lines);
                }
            }
        }
        checked.retain(|line| {
            let parts: i64 = line.detail.iter().map(|part| part.value).sum();
            [line.value, parts] != [shown_number(&line.text); 2]
        });
        assert_eq!(summary(&checked), []);
    }

    #[tag(unit)]
    #[test]
    fn a_statistic_shown_as_zero_gives_no_line() {
        // 1 / 128 is 0 %
        let character = amazon(vec![ring(6, &[(FLEE, 0, 1)])]);
        assert_eq!(lines(&character), []);
    }

    #[tag(unit)]
    #[test]
    fn a_statistic_by_time_and_a_statistic_out_of_the_screen_give_no_line() {
        let character = amazon(vec![ring(
            6,
            &[(ABSORB_COLD_BY_TIME, 0, 5), (STRENGTH, 0, 5)],
        )]);
        assert_eq!(lines(&character), []);
    }

    /// Set item of row `row` of `setitems.txt` and of base `code`, worn on `slot`, with
    /// `stats` in its own set bonus list 1.
    fn set_piece(code: &str, row: u16, slot: u8, stats: &[(i32, i32, i32)]) -> Item {
        let own = ring(slot, stats).stats;
        Item {
            code: code.to_owned(),
            quality: QualityData::Set { row },
            set_bonus_mask: u8::from(!own.is_empty()),
            set_bonus_stats: vec![own],
            ..ring(slot, &[])
        }
    }

    #[tag(unit)]
    #[test]
    fn the_own_set_bonuses_and_the_bonuses_of_the_whole_set_are_sources_of_their_own() {
        // Isenhart's Armory, complete: among others, 30% faster run and walk
        let mut case = set_piece("brs", 15, 3, &[(RUN_WALK, 0, 7)]);
        case.stats = ring(3, &[(RUN_WALK, 0, 10)]).stats;
        let character = Character {
            strength: 200,
            dexterity: 200,
            ..amazon(vec![
                set_piece("bsd", 13, 4, &[]),
                set_piece("gts", 14, 5, &[]),
                case,
                set_piece("fhl", 16, 1, &[]),
            ])
        };
        let line = lines(&character)
            .into_iter()
            .find(|line| stat_id(line) == RUN_WALK)
            .expect("a line");
        assert_eq!(line.value, 47);
        assert_eq!(
            line.detail,
            detail(&[
                (Source::Item { index: 2 }, 10),
                (Source::OwnSetBonus { index: 2 }, 7),
                (
                    Source::SetBonus {
                        set_key: "Isenhart's Armory".to_owned(),
                        pieces: 4
                    },
                    30
                ),
            ])
        );
    }

    #[tag(unit)]
    #[test]
    fn the_lines_of_a_mercenary_are_those_of_the_items_it_wears() {
        // a desert mercenary of act 2 in Hell (type 34) of level 94
        let character = Character {
            has_mercenary: true,
            mercenary_type: Some(34),
            mercenary_experience: Some(110_609_912),
            merc_items: vec![ring(
                6,
                &[(MAGIC_FIND, 0, 10), (MAGIC_FIND_PER_LEVEL, 0, 8)],
            )],
            ..amazon(vec![ring(6, &[(DAMAGE_REDUCED, 0, 3)])])
        };
        let lines = mercenary_advanced_lines(GameKind::Warlock, &character, Language::Fr)
            .expect("a mercenary");
        assert_eq!(
            summary(&lines),
            [(
                MAGIC_FIND,
                0,
                104,
                "104% de chances suppl. d’obtenir des objets magiques"
            )]
        );
        assert_eq!(lines[0].detail, detail(&[(Source::Item { index: 0 }, 104)]));
        assert_eq!(
            mercenary_advanced_lines(GameKind::Warlock, &amazon(vec![]), Language::Fr),
            None
        );
    }

    /// A barbarian of level 50 and its barbarian mercenary (type 38), with the same two swords: the
    /// one of the right hand has the statistics `right`, the other one `left`.
    fn with_two_swords(right: &[(i32, i32, i32)], left: &[(i32, i32, i32)]) -> Character {
        let sword = |slot, stats| Item {
            code: "flc".to_owned(),
            ..ring(slot, stats)
        };
        let swords = vec![sword(5, left), sword(4, right)];
        Character {
            class_id: 4,
            strength: 200,
            dexterity: 200,
            has_mercenary: true,
            mercenary_type: Some(38),
            mercenary_experience: Some(110_609_912),
            merc_items: swords.clone(),
            ..amazon(swords)
        }
    }

    /// The advanced lines of the mercenary of `character`, in English.
    fn lines_of_the_mercenary(character: &Character) -> Vec<AdvancedLine> {
        mercenary_advanced_lines(GameKind::Warlock, character, Language::En).expect("a mercenary")
    }

    /// The game shows none of these lines: each weapon casts and reanimates by itself.
    #[tag(unit)]
    #[test]
    fn both_weapons_give_their_chances_to_cast_and_their_reanimations() {
        let nova = 48 * 64 + 7;
        let of_a_weapon = |chance| {
            [
                (REANIMATE, RETURNED, chance),
                (CAST_ON_ATTACK, nova, chance),
                (CAST_ON_KILL, nova, chance),
                (CAST_ON_HIT, nova, chance),
                (CRUSHING_BLOW, 0, chance),
            ]
        };
        let character = with_two_swords(&of_a_weapon(4), &of_a_weapon(3));
        for lines in [lines(&character), lines_of_the_mercenary(&character)] {
            let values: Vec<_> = lines
                .iter()
                .map(|line| (stat_id(line), line.value))
                .collect();
            assert_eq!(
                values,
                [
                    (CRUSHING_BLOW, 4),
                    (REANIMATE, 7),
                    (CAST_ON_ATTACK, 7),
                    (CAST_ON_KILL, 7),
                    (CAST_ON_HIT, 7),
                ]
            );
        }
    }

    /// Deduced from the character: no capture shows this screen for a mercenary with two swords.
    #[tag(unit)]
    #[test]
    fn the_right_sword_of_a_mercenary_alone_gives_what_acts_on_the_hits() {
        let of_a_sword = |stolen| [(LIFE_STOLEN, 0, stolen), (CAST_RATE, 0, stolen)];
        let character = with_two_swords(&of_a_sword(7), &of_a_sword(5));
        let lines = lines_of_the_mercenary(&character);
        assert_eq!(line_of(&lines, "lifedrainmindam"), Some((7, 1)));
        assert_eq!(line_of(&lines, "item_fastercastrate"), Some((12, 2)));
    }

    /// The reference character `bytes` (`backend/testdata/saves/`).
    fn reference(bytes: &[u8]) -> Character {
        d2r_save::character::read_d2s(bytes).expect("a reference save")
    }

    /// Eikar, a Warlock, with its weapon set II: the lines of the Advanced Stats screen of the
    /// game, in their order.
    #[tag(integration)]
    #[test]
    fn advanced_statistics_of_the_reference_warlock_as_the_game_shows_them() {
        let eikar = reference(include_bytes!("../../../../testdata/saves/Eikar.d2s"));
        let lines =
            character_advanced_lines(GameKind::Warlock, &eikar, WeaponSet::Second, Language::En);
        let values: Vec<(i32, i32, i64)> = lines
            .iter()
            .map(|line| (stat_id(line), line.layer, line.value))
            .collect();
        assert_eq!(
            values,
            [
                (27, 0, 25),
                (35, 0, 2),
                (36, 0, 10),
                (60, 0, 7),
                (79, 0, 156),
                (80, 0, 111),
                (87, 0, 11),
                (105, 0, 60),
                (110, 0, 25),
                (138, 0, 1),
                (150, 0, 10),
                (189, 0, 300),
            ]
        );
    }

    /// The value and the number of sources of the statistic `stat` among `lines`, `None` without a
    /// line.
    fn line_of(lines: &[AdvancedLine], stat: &str) -> Option<(i64, usize)> {
        let line = lines.iter().find(|line| line.stat == stat)?;
        Some((line.value, line.detail.len()))
    }

    /// The capture of Anjali with her weapon set II, two Mosaic: +60 % of attack speed, 40 of them
    /// from her helm and gloves, 7 % of life stolen, and 100 % for the charges, 50 from each claw.
    #[tag(integration)]
    #[test]
    fn the_right_claw_alone_gives_what_acts_on_the_hits_of_the_reference_assassin() {
        let anjali = reference(include_bytes!("../../../../testdata/saves/Anjali.d2s"));
        let lines =
            character_advanced_lines(GameKind::Warlock, &anjali, WeaponSet::Second, Language::En);
        let of = |stat| line_of(&lines, stat);
        assert_eq!(of("item_fasterattackrate"), Some((60, 3)));
        assert_eq!(of("lifedrainmindam"), Some((7, 1)));
        assert_eq!(of("item_charge_noconsume"), Some((100, 2)));
    }

    /// Two captures of Picsou, in memory, the two weapons exchanged: one gives 9 % of life and of
    /// mana stolen, and −2 to the light radius, the other 50 % of cast rate.
    #[tag(unit)]
    #[test]
    fn a_weapon_gives_what_acts_on_the_hits_in_the_right_hand_only() {
        let in_hands = |leech_slot: u8, caster: u8| {
            let leech = [(LIFE_STOLEN, 0, 9), (MANA_STOLEN, 0, 9), (LIGHT, 0, -2)];
            let weapon = |code: &str, slot, stats| Item {
                code: code.to_owned(),
                ..ring(slot, stats)
            };
            Character {
                class_id: 4,
                strength: 200,
                dexterity: 200,
                ..amazon(vec![
                    weapon("flc", leech_slot, &leech),
                    weapon("wnd", caster, &[(CAST_RATE, 0, 50)]),
                ])
            }
        };
        for (weapon_set, right, left) in [(WeaponSet::First, 4, 5), (WeaponSet::Second, 11, 12)] {
            let of = |character: &Character| {
                let kind = GameKind::Warlock;
                let lines = character_advanced_lines(kind, character, weapon_set, Language::En);
                let lines = lines.iter().map(|line| (stat_id(line), line.value));
                lines.collect::<Vec<_>>()
            };
            let both = [(LIGHT, -2), (CAST_RATE, 50)];
            assert_eq!(
                of(&in_hands(right, left)),
                [&[(LIFE_STOLEN, 9), (MANA_STOLEN, 9)][..], &both].concat()
            );
            assert_eq!(of(&in_hands(left, right)), both);
        }
    }

    /// A weapon alone gives all its statistics, whatever its hand, as beside a shield.
    #[tag(unit)]
    #[test]
    fn a_weapon_alone_gives_what_acts_on_the_hits_in_either_hand() {
        let item = |code: &str, slot, stats| Item {
            code: code.to_owned(),
            ..ring(slot, stats)
        };
        let axe = |slot| item("hax", slot, &[(LIFE_STOLEN, 0, 9)]);
        for items in [
            vec![axe(4)],
            vec![axe(5)],
            vec![axe(4), item("buc", 5, &[])],
            vec![axe(5), item("buc", 4, &[])],
        ] {
            let character = Character {
                strength: 200,
                ..amazon(items)
            };
            assert_eq!(line_of(&lines(&character), "lifedrainmindam"), Some((9, 1)));
        }
    }

    /// Valhara, an Amazon, with her weapon set II: her bow (item 40, runeword Hustle) gives
    /// the aura and Burst of Speed, her gloves (38) Enchant, a charm (25) Firestorm, her armour
    /// (33) Chilling Armor and her helm (31) Fade.
    #[tag(integration)]
    #[test]
    fn auras_and_chances_to_cast_of_the_reference_amazon() {
        let valhara = reference(include_bytes!("../../../../testdata/saves/Valhara.d2s"));
        let mut lines =
            character_advanced_lines(GameKind::Warlock, &valhara, WeaponSet::Second, Language::En);
        lines.retain(|line| line.layer != 0);
        assert_eq!(
            summary(&lines),
            [
                (AURA, 122, 1, "Level 1 Fanaticism Aura When Equipped"),
                (
                    CAST_ON_HIT,
                    3338,
                    2,
                    "2% Chance to cast level 10 Enchant on striking"
                ),
                (
                    CAST_ON_HIT,
                    12618,
                    5,
                    "5% Chance to cast level 10 Firestorm on striking"
                ),
                (
                    CAST_ON_HIT,
                    16513,
                    5,
                    "5% Chance to cast level 1 Burst of Speed on striking"
                ),
                (
                    CAST_WHEN_STRUCK,
                    3855,
                    20,
                    "20% Chance to cast level 15 Chilling Armor when struck"
                ),
                (
                    CAST_WHEN_STRUCK,
                    17103,
                    1,
                    "1% Chance to cast level 15 Fade when struck"
                ),
            ]
        );
        let items: Vec<Vec<Contribution>> = lines.into_iter().map(|line| line.detail).collect();
        let item = |index, value| detail(&[(Source::Item { index }, value)]);
        assert_eq!(
            items,
            [
                item(40, 1),
                item(38, 2),
                item(25, 5),
                item(40, 5),
                item(33, 20),
                item(31, 1)
            ]
        );
    }

    /// The mercenary of Ilda: Andariel's Visage (item 0), Treachery (1: Shael gives 20 % faster
    /// hit recovery and Lem 50 % gold) and Insight (2: Tir gives 2 mana per kill). Eikar's
    /// wears nothing.
    #[tag(integration)]
    #[test]
    fn advanced_statistics_of_the_reference_mercenaries() {
        let of = |bytes| {
            mercenary_advanced_lines(GameKind::Warlock, &reference(bytes), Language::En)
                .expect("a mercenary")
        };
        let lines = of(include_bytes!("../../../../testdata/saves/Ilda.d2s"));
        assert_eq!(
            summary(&lines),
            [
                (60, 0, 9, "9% Life stolen per hit"),
                (79, 0, 50, "50% Extra Gold from Monsters"),
                (
                    MAGIC_FIND,
                    0,
                    23,
                    "23% Better Chance of Getting Magic Items"
                ),
                (93, 0, 65, "+65% Increased Attack Speed"),
                (99, 0, 20, "+20% Faster Hit Recovery"),
                (105, 0, 35, "+35% Faster Cast Rate"),
                (138, 0, 2, "+2 to Mana after each Kill"),
                (AURA, 120, 12, "Level 12 Meditation Aura When Equipped"),
                (
                    CAST_ON_HIT,
                    17807,
                    25,
                    "25% Chance to cast level 15 Venom on striking"
                ),
                (
                    CAST_WHEN_STRUCK,
                    5903,
                    15,
                    "15% Chance to cast level 15 Poison Nova when struck"
                ),
                (
                    CAST_WHEN_STRUCK,
                    17103,
                    5,
                    "5% Chance to cast level 15 Fade when struck"
                ),
            ]
        );
        // the attack speed of Andariel's Visage and of Treachery
        assert_eq!(
            lines[3].detail,
            detail(&[
                (Source::Item { index: 0 }, 20),
                (Source::Item { index: 1 }, 45)
            ])
        );
        assert_eq!(
            of(include_bytes!("../../../../testdata/saves/Eikar.d2s")),
            []
        );
    }
}
