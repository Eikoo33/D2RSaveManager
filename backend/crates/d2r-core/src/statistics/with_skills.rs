//! Statistics of a character with its active items and its passive skills: the values "with
//! the items" of the sheet that a skill changes, computed again with the skills as sources of
//! their own, after the items. The values with the items alone do not change.

use d2r_save::character::Character;

use super::advanced::{AdvancedLine, advanced_lines};
use super::attack::character_rating;
use super::defense::character_defense;
use super::passives::passive_bonuses;
use super::skills::character_skills;
use super::{Bonuses, Contribution, Detail, Elements, Source, character_base};
use crate::codec_tables::CodecTables;
use crate::game_mode::GameKind;
use crate::language::Language;
use crate::placement::attributes::{StatTotals, WeaponSet, character_detailed_totals};
use crate::skills_and_classes::SkillsAndClasses;

/// The values of a character that its skills change, with its items of a weapon set. A value
/// that no skill changes is `None`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WithSkills {
    /// The resistances in Normal, Nightmare and Hell, `None` for an element that no skill
    /// raises.
    pub resistances: Elements<Option<[ValueWithSkills; 3]>>,
    /// The maximum stamina.
    pub stamina: Option<ValueWithSkills>,
    /// The defense.
    pub defense: Option<ValueWithSkills>,
    /// The attack rating.
    pub attack_rating: Option<ValueWithSkills>,
    /// The lines of the advanced statistics that the skills change or add, in the order of the
    /// game.
    pub advanced: Vec<AdvancedLine>,
}

/// A value with the items and the skills.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueWithSkills {
    /// The value.
    pub value: i64,
    /// Its parts, those of the value with the items and a line per skill, adding up to it.
    pub detail: Detail,
}

/// The values of `character` that its skills change, with its items of `weapon_set`, the texts
/// of its advanced statistics in `language`; `None` when they change none.
pub fn character_with_skills(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    language: Language,
) -> Option<WithSkills> {
    let skills = SkillsAndClasses::game(kind);
    let levels = character_skills(kind, skills, character, weapon_set);
    let tables = CodecTables::game(kind);
    let passives = passive_bonuses(tables, skills, &levels);
    let bonuses =
        Bonuses::from(character_detailed_totals(kind, character, weapon_set)).and_skills(&passives);
    let base = character_base(kind, character);
    let dexterity = base.with(tables, &bonuses.total).dexterity;
    let breakdown = base.breakdown(tables, &bonuses);
    let defense = character_defense(kind, character, weapon_set, dexterity);
    let values = WithSkills {
        stamina: breakdown.stamina.and_then(ValueWithSkills::changed),
        defense: ValueWithSkills::changed(raised_defense(tables, defense.detail, &passives)),
        resistances: breakdown.resistances.map(|[normal, nightmare, hell]| {
            Some([
                ValueWithSkills::changed(normal)?,
                ValueWithSkills::changed(nightmare)?,
                ValueWithSkills::changed(hell)?,
            ])
        }),
        attack_rating: ValueWithSkills::changed(character_rating(kind, character, &bonuses).detail),
        advanced: advanced_lines(kind, &bonuses, language)
            .into_iter()
            .filter(|line| has_skill(&line.detail))
            .collect(),
    };
    (values != WithSkills::default()).then_some(values)
}

/// The parts `detail` of a defense, then what each of the `skills` adds to it: its percent
/// (`skill_armor_percent`, read in `tables`) of the whole defense, the dexterity and the flat
/// defense of the items included, rounded down.
///
/// Verified in the game: Picsou, of defense 197 with his items, has 354 with Iron Skin at
/// 80 %.
fn raised_defense(
    tables: &CodecTables,
    mut detail: Detail,
    skills: &[(Source, StatTotals)],
) -> Detail {
    let id = tables
        .stat_id("skill_armor_percent")
        .expect("a stat of the game");
    let whole: i64 = detail.iter().map(|part| part.value).sum();
    let lines = skills.iter().map(|(source, totals)| Contribution {
        source: source.clone(),
        value: (whole * totals.get(id)).div_euclid(100),
    });
    detail.extend(lines.filter(|line| line.value != 0));
    detail
}

impl ValueWithSkills {
    /// The value of parts `detail`, `None` when no skill gives a part.
    pub(super) fn changed(detail: Detail) -> Option<ValueWithSkills> {
        has_skill(&detail).then(|| ValueWithSkills {
            value: detail.iter().map(|part| part.value).sum(),
            detail,
        })
    }
}

/// Whether a skill gives a part of `detail`.
fn has_skill(detail: &Detail) -> bool {
    detail.iter().any(|part| part.source.is_skill())
}

#[cfg(test)]
mod tests {
    use d2r_save::character::{Character, FIXED_POINT};
    use d2r_save::item::{Item, ItemStat, Mode};

    use super::{ValueWithSkills, WithSkills, character_with_skills};
    use crate::game_mode::GameKind;
    use crate::language::Language;
    use crate::placement::attributes::WeaponSet;
    use crate::skills_and_classes::SkillsAndClasses;
    use crate::statistics::{Elements, Source};

    /// Identifiers of passive skills (`skills.txt`).
    const PENETRATE: i32 = 23;
    const CRITICAL_STRIKE: i32 = 9;

    const INCREASED_STAMINA: i32 = 141;
    const IRON_SKIN: i32 = 145;
    const NATURAL_RESISTANCE: i32 = 153;

    const WARMTH: i32 = 37;
    const FIRE_MASTERY: i32 = 61;
    const LIGHTNING_MASTERY: i32 = 63;
    const COLD_MASTERY: i32 = 65;

    /// Identifiers of statistics (`itemstatcost.txt`): `vitality`, `maxstamina`,
    /// `item_armor_percent`, `armorclass`, `fireresist` and `item_tohit_percent`.
    const VITALITY: i32 = 3;
    const STAMINA: i32 = 11;
    const ENHANCED_DEFENSE: i32 = 16;
    const DEFENSE: i32 = 31;
    const FIRE_RESISTANCE: i32 = 39;
    const ATTACK_RATING_PERCENT: i32 = 119;

    /// A value and its lines.
    type Shown = (i64, Vec<(String, i64)>);

    /// The reference character `bytes` (`backend/testdata/saves/`).
    fn reference(bytes: &[u8]) -> Character {
        d2r_save::character::read_d2s(bytes).expect("a reference save")
    }

    /// The values of `character` that its skills change with `weapon_set`.
    fn with_skills(character: &Character, weapon_set: WeaponSet) -> Option<WithSkills> {
        character_with_skills(GameKind::Warlock, character, weapon_set, Language::En)
    }

    /// `value` with its lines, those of the items summed in the first one. The lines add up to
    /// the value.
    fn shown(value: &ValueWithSkills) -> Shown {
        let lines = &value.detail;
        assert_eq!(
            lines.iter().map(|line| line.value).sum::<i64>(),
            value.value
        );
        let is_item = |source: &Source| {
            matches!(
                source,
                Source::Item { .. } | Source::OwnSetBonus { .. } | Source::SetBonus { .. }
            )
        };
        let items = lines.iter().filter(|line| is_item(&line.source));
        let others = lines.iter().filter(|line| !is_item(&line.source));
        let items = ("items".to_owned(), items.map(|line| line.value).sum());
        let others = others.map(|line| (format!("{:?}", line.source), line.value));
        (value.value, std::iter::once(items).chain(others).collect())
    }

    /// The value `value` of lines `lines`, as [`shown`] gives it.
    fn named(value: i64, lines: &[(&str, i64)]) -> Shown {
        let lines = lines.iter().map(|&(name, part)| (name.to_owned(), part));
        (value, lines.collect())
    }

    /// The name of a skill in [`Shown`].
    fn skill(skill_id: i32, level: i64) -> String {
        format!("{:?}", Source::Skill { skill_id, level })
    }

    /// A ring with `stats`, worn on the slot 6.
    fn ring(stats: &[(i32, i32)]) -> Item {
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
            body_location: 6,
            ..Item::new(0)
        }
    }

    /// A character of class `class_id`, of level 50 and of dexterity 41, with `points` in the
    /// skill `skill_id` of its class, wearing `items`.
    fn character(class_id: u8, skill_id: i32, points: u8, items: Vec<Item>) -> Character {
        let ids = SkillsAndClasses::game(GameKind::Warlock).class_skill_ids(class_id);
        Character {
            class_id,
            level: 50,
            dexterity: 41,
            skills: std::array::from_fn(|index| if ids[index] == skill_id { points } else { 0 }),
            items,
            ..Character::default()
        }
    }

    /// Lydia, an Amazon of attack rating 1048 with her items: Penetrate at level 2 adds
    /// 35 + 10 = 45 %, 471.6 rounded down.
    #[test]
    fn penetrate_raises_the_attack_rating_of_the_reference_amazon_lydia() {
        let lydia = reference(include_bytes!("../../../../testdata/saves/Lydia.d2s"));
        let expected = named(
            1519,
            &[
                ("items", 283),
                ("Base", 585),
                ("Dexterity", 180),
                (&skill(PENETRATE, 2), 471),
            ],
        );
        for weapon_set in [WeaponSet::First, WeaponSet::Second] {
            let rating = with_skills(&lydia, weapon_set).and_then(|values| values.attack_rating);
            assert_eq!(rating.as_ref().map(shown), Some(expected.clone()));
        }
    }

    /// Valhara, an Amazon of attack rating 2657 with her items of the weapon set I and 2707
    /// with those of the set II: Penetrate at level 8 adds 35 + 7 × 10 = 105 %, 2789.85 and
    /// 2842.35 rounded down.
    #[test]
    fn penetrate_raises_the_attack_rating_of_the_reference_amazon_valhara() {
        let valhara = reference(include_bytes!("../../../../testdata/saves/Valhara.d2s"));
        let values = [WeaponSet::First, WeaponSet::Second].map(|weapon_set| {
            let rating = with_skills(&valhara, weapon_set).and_then(|values| values.attack_rating);
            rating.as_ref().map(shown)
        });
        let expected = |value, dexterity, penetrate| {
            Some(named(
                value,
                &[
                    ("items", 507),
                    ("Base", 1905),
                    ("Dexterity", dexterity),
                    (&skill(PENETRATE, 8), penetrate),
                ],
            ))
        };
        assert_eq!(
            values,
            [expected(5446, 245, 2789), expected(5549, 295, 2842)]
        );
    }

    #[test]
    fn the_percent_of_a_skill_is_added_to_the_percent_of_the_items() {
        let ring = ring(&[(ATTACK_RATING_PERCENT, 25)]);
        let amazon = character(0, PENETRATE, 1, vec![ring]);
        let rating = with_skills(&amazon, WeaponSet::First).and_then(|values| values.attack_rating);
        // an Amazon has 5 × (41 − 7) + 5 = 175: 43.75, 61.25 and together 60 % = 105
        assert_eq!(
            rating.as_ref().map(shown),
            Some(named(
                280,
                &[
                    ("items", 0),
                    ("Base", 175),
                    ("Percent", 43),
                    (&skill(PENETRATE, 1), 61),
                    ("Rounding", 1),
                ]
            ))
        );
    }

    /// Eikar, a Warlock without a passive skill that the sheet counts.
    #[test]
    fn a_character_whose_skills_change_nothing_has_no_value_with_its_skills() {
        let eikar = reference(include_bytes!("../../../../testdata/saves/Eikar.d2s"));
        for weapon_set in [WeaponSet::First, WeaponSet::Second] {
            assert_eq!(with_skills(&eikar, weapon_set), None);
        }
    }

    #[test]
    fn a_passive_skill_without_a_number_on_the_sheet_changes_nothing() {
        let amazon = character(0, CRITICAL_STRIKE, 5, Vec::new());
        assert_eq!(with_skills(&amazon, WeaponSet::First), None);
    }

    /// The resistances of `character` that its skills raise with `weapon_set`, in Normal,
    /// Nightmare and Hell, each value checked against the sum of its lines.
    fn resistances(character: &Character, weapon_set: WeaponSet) -> Elements<Option<[i64; 3]>> {
        with_skills(character, weapon_set)
            .expect("a skill that raises a value")
            .resistances
            .map(|values| values.map(|values| values.map(|value| shown(&value).0)))
    }

    /// Picsou, a Barbarian whose Natural Resistance is at level 6 with the weapon set I
    /// (80 × 55 / 100 = 44) and 8 with the set II (80 × 62 / 100 = 49). His resistances with
    /// the items, cold for example: 68, 38 and -12, then 75, 58 and 8. The maximum is 75, and
    /// 85 for the fire.
    #[test]
    fn natural_resistance_raises_the_resistances_of_the_reference_barbarian_up_to_their_maximum() {
        let picsou = reference(include_bytes!("../../../../testdata/saves/Picsou.d2s"));
        assert_eq!(
            resistances(&picsou, WeaponSet::First),
            Elements {
                fire: Some([85, 85, 52]),
                cold: Some([75, 75, 32]),
                lightning: Some([75, 61, 11]),
                poison: Some([75, 61, 11]),
            }
        );
        assert_eq!(
            resistances(&picsou, WeaponSet::Second),
            Elements {
                fire: Some([85, 85, 77]),
                cold: Some([75, 75, 57]),
                lightning: Some([75, 75, 36]),
                poison: Some([75, 75, 36]),
            }
        );
    }

    #[test]
    fn the_line_of_the_skill_comes_after_the_items_before_the_penalty_and_the_cap() {
        let ring = ring(&[(FIRE_RESISTANCE, 70)]);
        let barbarian = character(4, NATURAL_RESISTANCE, 1, vec![ring]);
        let fire =
            with_skills(&barbarian, WeaponSet::First).and_then(|values| values.resistances.fire);
        // 80 × 15 / 100 = 12
        let skill = skill(NATURAL_RESISTANCE, 1);
        assert_eq!(
            fire.as_ref().map(|values| values.each_ref().map(shown)),
            Some([
                named(75, &[("items", 70), (&skill, 12), ("Cap", -7)]),
                named(42, &[("items", 70), (&skill, 12), ("Penalty", -40)]),
                named(-18, &[("items", 70), (&skill, 12), ("Penalty", -100)]),
            ])
        );
    }

    /// An armour of base `code` and of defense `defense`, worn on `slot`, with `stats`.
    fn armour(code: &str, slot: u8, defense: i32, stats: &[(i32, i32)]) -> Item {
        Item {
            code: code.to_owned(),
            defense: Some(defense),
            body_location: slot,
            ..ring(stats)
        }
    }

    #[test]
    fn the_percent_of_iron_skin_raises_the_whole_defense_with_the_items() {
        let items = vec![
            armour("cap", 1, 101, &[(ENHANCED_DEFENSE, 50), (DEFENSE, 20)]),
            armour("lbt", 9, 33, &[]),
            ring(&[(DEFENSE, 10), (ENHANCED_DEFENSE, 100)]),
        ];
        let barbarian = character(4, IRON_SKIN, 1, items);
        let defense = with_skills(&barbarian, WeaponSet::First).and_then(|values| values.defense);
        // the cap: 101 + 50 % = 151.5, and 20; the boots 33; the ring 10; the quarter of the
        // dexterity 10. 30 % of the whole is 67.2
        assert_eq!(
            defense.as_ref().map(shown),
            Some(named(
                291,
                &[
                    ("items", 171 + 33 + 10),
                    ("Base", 10),
                    (&skill(IRON_SKIN, 1), 67),
                ]
            ))
        );
    }

    /// Picsou, a Barbarian: Iron Skin at level 6 gives 30 + 5 × 10 = 80 % with the weapon set
    /// I, and 100 % at level 8 with the set II, of his whole defense of 197. The game shows
    /// 354 with the set I (capture of the user).
    #[test]
    fn iron_skin_raises_the_defense_of_the_reference_barbarian() {
        let picsou = reference(include_bytes!("../../../../testdata/saves/Picsou.d2s"));
        let defense = |weapon_set| {
            let defense = with_skills(&picsou, weapon_set).and_then(|values| values.defense);
            defense.as_ref().map(shown)
        };
        let expected = |value, level, iron_skin| {
            Some(named(
                value,
                &[
                    ("items", 162),
                    ("Base", 25),
                    ("Dexterity", 10),
                    (&skill(IRON_SKIN, level), iron_skin),
                ],
            ))
        };
        assert_eq!(defense(WeaponSet::First), expected(354, 6, 157));
        assert_eq!(defense(WeaponSet::Second), expected(394, 8, 197));
    }

    /// The advanced lines of `character` that its skills change with `weapon_set`: the text and
    /// the lines of the value.
    fn advanced(character: &Character, weapon_set: WeaponSet) -> Vec<(String, Shown)> {
        with_skills(character, weapon_set)
            .expect("a skill that changes a line")
            .advanced
            .into_iter()
            .map(|line| {
                let (value, detail) = (line.value, line.detail);
                (line.text, shown(&ValueWithSkills { value, detail }))
            })
            .collect()
    }

    /// Ilda, a Sorceress whose items give 45 % to the regeneration of mana, then Warmth,
    /// Lightning Mastery and, at 0 point, Fire Mastery and Cold Mastery, which her items raise
    /// with the weapon set I only. A capture of the game, with the weapon set I, confirms the
    /// three masteries, but shows "Regenerate Mana 75%", which is Warmth at level 1: no table
    /// tells why.
    #[test]
    fn warmth_and_the_masteries_change_the_advanced_lines_of_the_reference_sorceress() {
        let ilda = reference(include_bytes!("../../../../testdata/saves/Ilda.d2s"));
        let warmth = |value, level, part| {
            (
                format!("Regenerate Mana {value}%"),
                named(value, &[("items", 45), (&skill(WARMTH, level), part)]),
            )
        };
        let alone = |text: &str, value, skill_id, level| {
            let lines = [("items", 0), (&*skill(skill_id, level), value)];
            (text.to_owned(), named(value, &lines))
        };
        assert_eq!(
            advanced(&ilda, WeaponSet::First),
            [
                // 30 + 9 × 12, 30 + 10 × 7, 50 + 28 × 12 and 20 + 9 × 5
                warmth(183, 10, 138),
                alone("+100% to Fire Skill Damage", 100, FIRE_MASTERY, 11),
                alone(
                    "+386% to Lightning Skill Damage",
                    386,
                    LIGHTNING_MASTERY,
                    29
                ),
                alone("-65% to Enemy Cold Resistance", -65, COLD_MASTERY, 10),
            ]
        );
        assert_eq!(
            advanced(&ilda, WeaponSet::Second),
            [
                // 30 + 3 × 12 and 50 + 21 × 12
                warmth(111, 4, 66),
                alone(
                    "+302% to Lightning Skill Damage",
                    302,
                    LIGHTNING_MASTERY,
                    22
                ),
            ]
        );
    }

    #[test]
    fn increased_stamina_raises_the_stamina_of_the_save_and_of_the_items_but_not_the_vitality() {
        let ring = ring(&[(STAMINA, 10), (VITALITY, 3)]);
        let barbarian = Character {
            max_stamina: 101 * FIXED_POINT,
            ..character(4, INCREASED_STAMINA, 1, vec![ring])
        };
        let stamina = with_skills(&barbarian, WeaponSet::First).and_then(|values| values.stamina);
        // 30 % of 101 + 10 is 33.3; a Barbarian has 1 stamina per point of vitality
        assert_eq!(
            stamina.as_ref().map(shown),
            Some(named(
                147,
                &[
                    ("items", 13),
                    ("Base", 101),
                    (&skill(INCREASED_STAMINA, 1), 33),
                ]
            ))
        );
    }

    /// Picsou, a Barbarian of stamina 468 in his save, whose items give 40 points and 18 of
    /// vitality: Increased Stamina at level 6 gives 30 + 5 × 15 = 105 % of 508 with the weapon
    /// set I, and 135 % at level 8 with the set II. The game shows 1059 with the set I
    /// (capture of the user).
    #[test]
    fn increased_stamina_raises_the_stamina_of_the_reference_barbarian() {
        let picsou = reference(include_bytes!("../../../../testdata/saves/Picsou.d2s"));
        assert_eq!(picsou.max_stamina, 468 * FIXED_POINT);
        let stamina = |weapon_set| {
            let stamina = with_skills(&picsou, weapon_set).and_then(|values| values.stamina);
            stamina.as_ref().map(shown)
        };
        let expected = |value, level, part| {
            let skill = skill(INCREASED_STAMINA, level);
            Some(named(
                value,
                &[("items", 58), ("Base", 468), (&skill, part)],
            ))
        };
        assert_eq!(stamina(WeaponSet::First), expected(1059, 6, 533));
        assert_eq!(stamina(WeaponSet::Second), expected(1211, 8, 685));
    }
}
