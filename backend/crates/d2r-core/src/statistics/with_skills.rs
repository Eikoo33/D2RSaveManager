//! Statistics of a character with its active items, its passive skills and the auras switched on
//! ([`auras`](super::auras)): the values "with the items" of the sheet that a skill changes,
//! computed again with the skills as sources of their own, after the items. The values with the
//! items alone do not change. The same for its mercenary, with its passive skill.

use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_save::character::Character;

use super::advanced::{AdvancedLine, advanced_lines, speed_lines};
use super::attack::{character_rating, mercenary_rating};
use super::auras::AuraChoice;
use super::damage::{
    Damage, held_weapons, in_whole_points, mercenary_damage_with, sheet_totals,
    sheet_totals_of_the_mercenary, weapon_damage,
};
use super::defense::{character_defense, mercenary_defense};
use super::passives::passive_bonuses;
use super::shares::shared_lines;
use super::skill_bonuses::SkillBonuses;
use super::{Bonuses, Breakdown, Detail, Elements, Source, character_base, detail, mercenary_base};
use crate::placement::attributes::{
    StatTotals, WeaponSet, character_detailed_totals, mercenary_items_detailed_totals,
};

/// The advanced statistics of the mana and of the stamina: the sheet of a mercenary has neither, so
/// Vigor and Meditation give it no line.
pub(super) const NOT_FOR_A_MERCENARY: [&str; 2] = ["staminarecoverybonus", "manarecoverybonus"];

/// The values of a character, or of its mercenary, that its passive skills and the auras switched
/// on change, with its items: for a character, those of a weapon set. A value that no skill
/// changes is `None`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WithSkills {
    /// The resistances in Normal, Nightmare and Hell, `None` for an element that no skill
    /// changes, by itself or by its maximum.
    pub resistances: Elements<Option<[ValueWithSkills; 3]>>,
    /// The maximum resistances.
    pub max_resistances: Elements<Option<ValueWithSkills>>,
    /// The maximum life.
    pub life: Option<ValueWithSkills>,
    /// The maximum mana, `None` for a mercenary.
    pub mana: Option<ValueWithSkills>,
    /// The maximum stamina.
    pub stamina: Option<ValueWithSkills>,
    /// The defense.
    pub defense: Option<ValueWithSkills>,
    /// The attack rating.
    pub attack_rating: Option<ValueWithSkills>,
    /// The damages, all of them when a skill changes one; `None` with a weapon it can use in each
    /// hand, which has the damages of each weapon ([`two_weapons`](super::two_weapons)).
    pub damage: Option<Vec<Damage>>,
    /// The lines of the advanced statistics that the skills change or add, in the order of the
    /// game, then the speeds that they give.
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

/// The values of `character` that its passive skills and the auras of `choice` change, with its
/// items of `weapon_set`, the texts of its advanced statistics in `language`; `None` when they
/// change none.
pub fn character_with_skills(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
    language: Language,
) -> Option<WithSkills> {
    let tables = CodecTables::game(kind);
    let skills = SkillBonuses::of(kind, character, weapon_set, choice);
    let skills_and_auras = skills.without_weapon();
    let totals = character_detailed_totals(kind, character, weapon_set);
    let on_the_sheet = sheet_totals(kind, character, weapon_set);
    let bonuses = Bonuses::from(on_the_sheet).and_skills(&skills_and_auras);
    // with a weapon in each hand, each weapon has its own mastery and damages (`two_weapons`)
    let (weapon, has_one_damage) = match held_weapons(kind, character, weapon_set) {
        [Some(_), Some(_)] => (None, false),
        [right, left] => (right.or(left), true),
    };
    let on_hits = skills.with(weapon.as_ref());
    let rating_bonuses = Bonuses::from(totals.clone()).and_skills(&on_hits.attack_rating);
    let rating = character_rating(kind, character, &rating_bonuses);
    let damage_with = |skills| {
        in_whole_points(weapon_damage(
            kind,
            character,
            weapon.as_ref(),
            &totals,
            skills,
        ))
    };
    let damage = has_one_damage
        .then(|| damage_with(&on_hits.damage))
        .filter(|damage| *damage != damage_with(&[]));
    let base = character_base(kind, character);
    let dexterity = base.with(tables, &bonuses.total).dexterity;
    let defense = character_defense(kind, character, weapon_set, dexterity);
    let mut advanced = advanced_lines(kind, &bonuses, language);
    advanced.extend(speed_lines(tables, &skills_and_auras, language));
    changed_values(
        base.breakdown(tables, &bonuses),
        base.breakdown(tables, &totals.into()).resistances,
        raised_defense(tables, defense.detail, &skills_and_auras),
        rating.detail,
        damage,
        advanced,
    )
}

/// Those of the values of a wearer that a skill changes: the values of `breakdown`, the defense
/// and the attack rating of parts `defense` and `attack_rating`, the damages `damage`, `None`
/// when no skill changes them, and the lines `advanced`. `None` when there is none. `without` are
/// the resistances without the skills: a skill that raises a maximum changes a resistance that
/// the maximum held back, without a line of its own.
fn changed_values(
    breakdown: Breakdown,
    without: Elements<[Detail; 3]>,
    defense: Detail,
    attack_rating: Detail,
    damage: Option<Vec<Damage>>,
    advanced: Vec<AdvancedLine>,
) -> Option<WithSkills> {
    let values = WithSkills {
        max_resistances: breakdown.max_resistances.map(ValueWithSkills::changed),
        life: ValueWithSkills::changed(breakdown.life),
        mana: breakdown.mana.and_then(ValueWithSkills::changed),
        stamina: breakdown.stamina.and_then(ValueWithSkills::changed),
        defense: ValueWithSkills::changed(defense),
        resistances: breakdown
            .resistances
            .zip(without)
            .map(|(with, without)| (with != without).then(|| with.map(ValueWithSkills::of))),
        attack_rating: ValueWithSkills::changed(attack_rating),
        damage,
        advanced: advanced
            .into_iter()
            .filter(|line| has_skill(&line.detail))
            .collect(),
    };
    (values != WithSkills::default()).then_some(values)
}

/// The values of the mercenary of `character` that its passive skill and the auras of `choice`
/// change, with the items it wears, the texts of its advanced statistics in `language`. The auras
/// of the character are those with its items of `weapon_set`. `None` when they change none, without
/// a mercenary, or when its type or its experience is unknown.
pub fn mercenary_with_skills(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
    language: Language,
) -> Option<WithSkills> {
    let tables = CodecTables::game(kind);
    let (mercenary, base) = mercenary_base(kind, character)?;
    let skills = SkillBonuses::of_the_mercenary(kind, character, weapon_set, choice);
    let active = skills.active();
    let passives = passive_bonuses(tables, skills.skills, &skills.levels);
    let skills_and_auras = [&passives[..], active].concat();
    let totals = mercenary_items_detailed_totals(kind, character, mercenary);
    let on_the_sheet = sheet_totals_of_the_mercenary(kind, character, mercenary);
    let bonuses = Bonuses::from(on_the_sheet).and_skills(&skills_and_auras);
    let rating_bonuses = Bonuses::from(totals.clone()).and_skills(&skills_and_auras);
    let dexterity = base.with(tables, &bonuses.total).dexterity;
    let defense = mercenary_defense(kind, character, base.dexterity, dexterity)?;
    let damage_with = |skills| mercenary_damage_with(kind, character, mercenary, skills);
    let damage = damage_with(active).filter(|damage| Some(damage) != damage_with(&[]).as_ref());
    let mut advanced = advanced_lines(kind, &bonuses, language);
    advanced.retain(|line| !NOT_FOR_A_MERCENARY.contains(&line.stat));
    advanced.extend(speed_lines(tables, &skills_and_auras, language));
    changed_values(
        base.breakdown(tables, &bonuses),
        base.breakdown(tables, &totals.into()).resistances,
        raised_defense(tables, defense.detail, &skills_and_auras),
        mercenary_rating(kind, mercenary, &rating_bonuses).detail,
        damage,
        advanced,
    )
}

/// The parts `defense` of a defense, then what each of the `skills` (passive ones, auras, skills
/// with a duration) adds to it: its percent (`skill_armor_percent`, read in `tables`) of the whole
/// defense, the dexterity and the flat defense of the items included. The percents add up, rounded
/// down once. A skill that replaces the defense comes last: Berserk (`armor_override_percent`, a
/// percent of everything before it) takes it to 0.
///
/// Verified in the game: Picsou, of defense 197 with his items, has 354 with Iron Skin at
/// 80 %. A barbarian mercenary of level 91 has 4555 without any item, 6513 with an armour of
/// 753, and 6991 with a helm of 184 too, with Iron Skin at 160 %. A bonus to
/// all skills raises its level. That the
/// percents of Iron Skin and of Defiance add up is a choice, to check in the game.
fn raised_defense(
    tables: &CodecTables,
    mut defense: Detail,
    skills: &[(Source, StatTotals)],
) -> Detail {
    let id = |name: &str| tables.stat_id(name).expect("a stat of the game");
    let (percent, replaced) = (id("skill_armor_percent"), id("armor_override_percent"));
    let sum = |defense: &Detail| -> i64 { defense.iter().map(|part| part.value).sum() };
    let whole = sum(&defense);
    let lines = skills
        .iter()
        .map(|(source, totals)| (source.clone(), whole * totals.get(percent)));
    defense.extend(detail(shared_lines(lines.collect(), 100)));
    let whole = sum(&defense);
    let lines = skills
        .iter()
        .map(|(source, totals)| (source.clone(), whole * totals.get(replaced) / 100));
    defense.extend(detail(lines.collect()));
    defense
}

impl ValueWithSkills {
    /// The value of parts `detail`, `None` when no skill gives a part.
    pub(super) fn changed(detail: Detail) -> Option<ValueWithSkills> {
        has_skill(&detail).then(|| ValueWithSkills::of(detail))
    }

    /// The value of parts `detail`.
    pub(super) fn of(detail: Detail) -> ValueWithSkills {
        ValueWithSkills {
            value: detail.iter().map(|part| part.value).sum(),
            detail,
        }
    }
}

/// Whether a skill gives a part of `detail`.
fn has_skill(detail: &Detail) -> bool {
    detail.iter().any(|part| part.source.is_skill())
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::language::Language;
    use d2r_game_data::skills_and_classes::SkillsAndClasses;
    use d2r_save::character::{Character, FIXED_POINT};
    use d2r_save::item::{Item, Mode};
    use d2r_test_tag::tag;

    use super::{
        AuraChoice, ValueWithSkills, WithSkills, character_with_skills, mercenary_with_skills,
    };
    use crate::placement::attributes::WeaponSet;
    use crate::statistics::damage::{Damage, DamageKind, DamagePart};
    use crate::statistics::timed_skills::TimedSkillId;
    use crate::statistics::{Contribution, Elements, Source};

    /// Identifiers of passive skills (`skills.txt`).
    const PENETRATE: i32 = 23;
    const CRITICAL_STRIKE: i32 = 9;

    const INCREASED_STAMINA: i32 = 141;
    const IRON_SKIN: i32 = 145;
    const NATURAL_RESISTANCE: i32 = 153;
    const BLADE_MASTERY: i32 = 127;
    const AXE_MASTERY: i32 = 128;
    const THROWING_MASTERY: i32 = 135;
    const LEVITATE: i32 = 383;

    /// Classes (`Character.class_id`).
    const SORCERESS: u8 = 1;
    const BARBARIAN: u8 = 4;
    const WARLOCK: u8 = 7;

    const WARMTH: i32 = 37;
    const FIRE_MASTERY: i32 = 61;
    const LIGHTNING_MASTERY: i32 = 63;
    const COLD_MASTERY: i32 = 65;

    /// Identifiers of statistics (`itemstatcost.txt`): `vitality`, `tohit`, `item_skillonhit`, `manarecoverybonus`,
    /// `item_allskills`, `lifedrainmindam`, `item_nonclassskill`, `maxstamina`,
    /// `item_armor_percent`, `item_maxdamage_percent`, `item_mindamage_percent`, `armorclass`, `fireresist`, `firemindam`, `firemaxdam`,
    /// `lightmindam`, `lightmaxdam`, `coldmindam`, `coldmaxdam`, `item_levelreq`, `item_tohit_percent`, `passive_fire_mastery`
    /// and `passive_ltng_mastery`.
    const VITALITY: i32 = 3;
    const ATTACK_RATING: i32 = 19;
    const CAST_ON_HIT: i32 = 198;
    const MANA_REGENERATION: i32 = 27;
    const ALL_SKILLS: i32 = 127;
    const LIFE_STOLEN: i32 = 60;
    const ANY_CLASS_SKILL: i32 = 97;
    const STAMINA: i32 = 11;
    const ENHANCED_DEFENSE: i32 = 16;
    const ENHANCED_MAX_DAMAGE: i32 = 17;
    const ENHANCED_MIN_DAMAGE: i32 = 18;
    const DEFENSE: i32 = 31;
    const FIRE_RESISTANCE: i32 = 39;
    const FIRE_MIN: i32 = 48;
    const FIRE_MAX: i32 = 49;
    const LIGHTNING_MIN: i32 = 50;
    const LIGHTNING_MAX: i32 = 51;
    const COLD_MIN: i32 = 54;
    const COLD_MAX: i32 = 55;
    const LEVEL_REQUIREMENT: i32 = 92;
    const ATTACK_RATING_PERCENT: i32 = 119;
    const FIRE_SKILL_DAMAGE: i32 = 329;
    const LIGHTNING_SKILL_DAMAGE: i32 = 330;

    /// A value and its lines.
    type Shown = (i64, Vec<(String, i64)>);

    /// The reference character `bytes` (`backend/testdata/saves/`).
    fn reference(bytes: &[u8]) -> Character {
        d2r_save::character::read_d2s(bytes).expect("a reference save")
    }

    /// The values of `character` that its skills change with `weapon_set`.
    fn with_skills(character: &Character, weapon_set: WeaponSet) -> Option<WithSkills> {
        character_with_skills(
            GameKind::Warlock,
            character,
            weapon_set,
            &AuraChoice::default(),
            Language::En,
        )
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
    #[tag(integration)]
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
    #[tag(integration)]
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

    #[tag(unit)]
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
                    ("Percent", 44),
                    (&skill(PENETRATE, 1), 61),
                ]
            ))
        );
    }

    /// A weapon or a shield of base `code` in the hand `slot`.
    fn weapon(code: &str, slot: u8) -> Item {
        Item {
            code: code.to_owned(),
            body_location: slot,
            ..ring(&[])
        }
    }

    /// The rule comes from the capture of a character with two weapons
    /// ([`two_weapons`](super::super::two_weapons)). To check in the game with one weapon.
    #[tag(unit)]
    #[test]
    fn the_mastery_of_a_single_weapon_raises_the_attack_rating() {
        let barbarian = character(BARBARIAN, AXE_MASTERY, 1, vec![weapon("hax", 4)]);
        let rating =
            with_skills(&barbarian, WeaponSet::First).and_then(|values| values.attack_rating);
        // 5 × (41 − 7) + 20 = 190, + 40 %
        assert_eq!(
            rating.as_ref().map(shown),
            Some(named(
                266,
                &[("items", 0), ("Base", 190), (&skill(AXE_MASTERY, 1), 76)]
            ))
        );
    }

    /// A part of a damage.
    fn part(source: Source, min: i64, max: i64) -> DamagePart {
        DamagePart { source, min, max }
    }

    /// To check in the game with one weapon, like the attack rating.
    #[tag(unit)]
    #[test]
    fn the_mastery_of_a_single_weapon_raises_its_physical_damage() {
        let items = vec![weapon("hax", 4), ring(&[(FIRE_MIN, 1), (FIRE_MAX, 5)])];
        let barbarian = Character {
            strength: 200,
            ..character(BARBARIAN, AXE_MASTERY, 1, items)
        };
        let damage = with_skills(&barbarian, WeaponSet::First).and_then(|values| values.damage);
        let mastery = Source::Skill {
            skill_id: AXE_MASTERY,
            level: 1,
        };
        // Hand Axe: 3–6, + 200 % for the strength and + 28 %: 9.84 and 19.68
        let expected = [
            (
                DamageKind::Physical,
                (9, 19),
                vec![
                    part(Source::Item { index: 0 }, 3, 6),
                    part(Source::Strength, 6, 12),
                    part(mastery, 0, 1),
                ],
            ),
            (
                DamageKind::Fire,
                (1, 5),
                vec![part(Source::Item { index: 1 }, 1, 5)],
            ),
        ]
        .map(|(kind, (min, max), detail)| Damage {
            kind,
            min,
            max,
            frames: None,
            detail,
        });
        assert_eq!(damage, Some(expected.to_vec()));
    }

    /// Checked in the game: Ilda, of 48–112 physical, 1–6 fire and 5–67 lightning damage with her
    /// items of the weapon set I, has 74–449 with Fire Mastery at 100 % and Lightning Mastery at
    /// 386 %.
    #[tag(integration)]
    #[test]
    fn the_masteries_of_the_reference_sorceress_raise_the_elemental_damage_of_her_items() {
        let ilda = reference(include_bytes!("../../../../testdata/saves/Ilda.d2s"));
        let damages = with_skills(&ilda, WeaponSet::First)
            .and_then(|values| values.damage)
            .expect("a damage with the masteries");
        let shown: Vec<_> = damages
            .iter()
            .map(|damage| {
                let last = damage.detail.last().expect("a part").clone();
                (damage.kind, (damage.min, damage.max), last)
            })
            .collect();
        let mastery = |skill_id, level| Source::Skill { skill_id, level };
        // 1–6 × 200 %; 5–67 × 486 % = 24.3–325.62
        assert_eq!(
            shown[1..],
            [
                (
                    DamageKind::Fire,
                    (2, 12),
                    part(mastery(FIRE_MASTERY, 11), 1, 6)
                ),
                (
                    DamageKind::Lightning,
                    (24, 325),
                    part(mastery(LIGHTNING_MASTERY, 29), 19, 258)
                ),
            ]
        );
        let total = damages.iter().fold((0, 0), |(min, max), damage| {
            (min + damage.min, max + damage.max)
        });
        assert_eq!(total, (74, 449));
    }

    /// The sum of the two percents is deduced from the values with one of them, to check in the
    /// game.
    #[tag(unit)]
    #[test]
    fn the_percent_of_an_elemental_mastery_is_added_to_the_percent_of_the_items() {
        let ring = ring(&[
            (LIGHTNING_MIN, 5),
            (LIGHTNING_MAX, 9),
            (LIGHTNING_SKILL_DAMAGE, 15),
        ]);
        let sorceress = character(SORCERESS, LIGHTNING_MASTERY, 1, vec![ring]);
        let damages = with_skills(&sorceress, WeaponSet::First)
            .and_then(|values| values.damage)
            .expect("a damage with the mastery");
        let mastery = Source::Skill {
            skill_id: LIGHTNING_MASTERY,
            level: 1,
        };
        // 5–9 × (100 + 15 + 50) % = 8.25–14.85; 0.75–1.35 and 2.5–4.5
        assert_eq!(
            damages[1..],
            [Damage {
                kind: DamageKind::Lightning,
                min: 8,
                max: 14,
                frames: None,
                detail: vec![
                    part(Source::Item { index: 0 }, 5, 9),
                    part(Source::Percent, 1, 1),
                    part(mastery, 2, 4),
                ],
            }]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_elemental_mastery_without_a_damage_of_its_element_gives_no_damage_with_the_skills() {
        let ring = ring(&[(FIRE_MIN, 1), (FIRE_MAX, 5), (FIRE_SKILL_DAMAGE, 10)]);
        let sorceress = character(SORCERESS, LIGHTNING_MASTERY, 1, vec![ring]);
        let values = with_skills(&sorceress, WeaponSet::First).expect("an advanced statistic");
        assert_eq!(values.damage, None);
    }

    /// The attack rating and the physical damage of `character` that its skills change with
    /// `weapon_set`.
    fn hits(character: &Character, weapon_set: WeaponSet) -> Option<(i64, (i64, i64))> {
        let values = with_skills(character, weapon_set)?;
        let damages = values.damage.expect("a damage with the mastery");
        assert_eq!(damages[0].kind, DamageKind::Physical);
        let rating = values.attack_rating.expect("a rating with the mastery");
        Some((rating.value, (damages[0].min, damages[0].max)))
    }

    #[tag(unit)]
    #[test]
    fn a_mastery_changes_nothing_without_a_single_weapon_of_its_type() {
        let armed = |mastery, items| character(BARBARIAN, mastery, 1, items);
        let beyond = Item {
            stats: ring(&[(LEVEL_REQUIREMENT, 95)]).stats,
            ..weapon("hax", 4)
        };
        for (mastery, items) in [
            (AXE_MASTERY, vec![]),
            (AXE_MASTERY, vec![weapon("buc", 5)]),
            (AXE_MASTERY, vec![beyond]),
            (AXE_MASTERY, vec![weapon("ssd", 4)]),
            // each weapon has its own mastery (`two_weapons`)
            (AXE_MASTERY, vec![weapon("hax", 4), weapon("hax", 5)]),
            // a throwing knife: this mastery gives statistics to the thrown weapon only
            (THROWING_MASTERY, vec![weapon("tkf", 4)]),
        ] {
            let barbarian = armed(mastery, items.clone());
            assert_eq!(with_skills(&barbarian, WeaponSet::First), None, "{items:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_mastery_of_a_single_weapon_follows_the_weapon_set_and_the_types_above_its_own() {
        // a Throwing Knife on the left hand of the set II is a knife, so a blade: 190 + 40 %;
        // 2–3 in the hand, + 30 % for the dexterity and + 28 %
        let knife = weapon("tkf", 12);
        let barbarian = character(BARBARIAN, BLADE_MASTERY, 1, vec![knife]);
        assert_eq!(hits(&barbarian, WeaponSet::First), None);
        assert_eq!(hits(&barbarian, WeaponSet::Second), Some((266, (3, 4))));
    }

    /// Picsou without the sword of his left hand: with Grief alone, the values that the game
    /// shows for Grief beside this sword (capture of the user). To check in the game.
    #[tag(integration)]
    #[test]
    fn the_reference_barbarian_keeps_the_values_of_a_sword_when_it_is_his_only_one() {
        let mut picsou = reference(include_bytes!("../../../../testdata/saves/Picsou.d2s"));
        picsou
            .items
            .retain(|item| (item.mode, item.body_location) != (Mode::Equipped, 5));
        let values = with_skills(&picsou, WeaponSet::First).expect("a mastery");
        let damages = values.damage.expect("a damage with the mastery");
        let total = damages.iter().fold((0, 0), |(min, max), damage| {
            (min + damage.min, max + damage.max)
        });
        let rating = values.attack_rating.map(|rating| rating.value);
        assert_eq!((rating, total), (Some(1742), (541, 632)));
    }

    /// Picsou with Shadowfang, a two-handed sword: 4–18 in one hand and 16–34 in both with its
    /// +100 %. The game shows 116–230 when his other hand is empty, 93–204 with the shield
    /// Stormguild, which adds 1–6 lightning damage, and 92–198 with a Monarch, which asks for
    /// more strength than he has (captures of the user).
    #[tag(integration)]
    #[test]
    fn the_two_handed_sword_of_the_reference_barbarian_has_the_damage_the_game_shows() {
        let shadowfang = Item {
            stats: ring(&[
                (ENHANCED_MAX_DAMAGE, 100),
                (ENHANCED_MIN_DAMAGE, 100),
                (COLD_MIN, 10),
                (COLD_MAX, 30),
            ])
            .stats,
            ..weapon("2hs", 4)
        };
        let stormguild = Item {
            stats: ring(&[(LIGHTNING_MIN, 1), (LIGHTNING_MAX, 6)]).stats,
            ..weapon("lrg", 5)
        };
        // × 201 %, 48 % for the strength and 53 % for Blade Mastery
        for (items, physical, total) in [
            (vec![shadowfang.clone()], (32, 68), (116, 230)),
            (vec![shadowfang.clone(), stormguild], (8, 36), (93, 204)),
            (vec![shadowfang, weapon("uit", 5)], (8, 36), (92, 198)),
        ] {
            let mut picsou = reference(include_bytes!("../../../../testdata/saves/Picsou.d2s"));
            picsou.items.retain(|item| {
                item.mode != Mode::Equipped || ![4, 5].contains(&item.body_location)
            });
            picsou.items.extend(items);
            let values = with_skills(&picsou, WeaponSet::First).expect("a mastery");
            let damages = values.damage.expect("a damage with the mastery");
            let shown = damages.iter().fold((0, 0), |(min, max), damage| {
                (min + damage.min, max + damage.max)
            });
            let rating = values.attack_rating.map(|rating| rating.value);
            assert_eq!(
                (rating, (damages[0].min, damages[0].max), shown),
                (Some(1742), physical, total)
            );
        }
    }

    /// Levitate asks for one weapon of any type and gives the statistics of a mastery. Not
    /// checked in the game.
    #[tag(unit)]
    #[test]
    fn levitate_counts_for_the_single_weapon_of_a_warlock() {
        let items = vec![weapon("wst", 4), weapon("wa1", 5)];
        let warlock = Character {
            strength: 200,
            ..character(WARLOCK, LEVITATE, 1, items)
        };
        // 5 × (41 − 7) + 5 = 175, + 40 %; War Staff: 12–28, + 200 % and + 25 %
        assert_eq!(hits(&warlock, WeaponSet::First), Some((245, (39, 91))));
    }

    /// Eikar, a Warlock without a passive skill that the sheet counts.
    #[tag(integration)]
    #[test]
    fn a_character_whose_skills_change_nothing_has_no_value_with_its_skills() {
        let eikar = reference(include_bytes!("../../../../testdata/saves/Eikar.d2s"));
        for weapon_set in [WeaponSet::First, WeaponSet::Second] {
            assert_eq!(with_skills(&eikar, weapon_set), None);
        }
    }

    #[tag(unit)]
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
    /// the items, cold for example: 75, 48 and -12, then 75, 68 and 8. The maximum is 75, and
    /// 85 for the fire. The game shows those of the set II in Hell.
    #[tag(integration)]
    #[test]
    fn natural_resistance_raises_the_resistances_of_the_reference_barbarian_up_to_their_maximum() {
        let picsou = reference(include_bytes!("../../../../testdata/saves/Picsou.d2s"));
        assert_eq!(
            resistances(&picsou, WeaponSet::First),
            Elements {
                fire: Some([85, 85, 52]),
                cold: Some([75, 75, 32]),
                lightning: Some([75, 71, 11]),
                poison: Some([75, 71, 11]),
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

    #[tag(unit)]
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

    #[tag(unit)]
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
    /// 354 and 394 (captures of the user).
    #[tag(integration)]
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
    /// with the weapon set I only. Only her point in Warmth counts. A capture of the game, with the
    /// weapon set I, confirms the four lines.
    #[tag(integration)]
    #[test]
    fn warmth_and_the_masteries_change_the_advanced_lines_of_the_reference_sorceress() {
        let ilda = reference(include_bytes!("../../../../testdata/saves/Ilda.d2s"));
        let warmth = || {
            (
                "Regenerate Mana 75%".to_owned(),
                named(75, &[("items", 45), (&skill(WARMTH, 1), 30)]),
            )
        };
        let alone = |text: &str, value, skill_id, level| {
            let lines = [("items", 0), (&*skill(skill_id, level), value)];
            (text.to_owned(), named(value, &lines))
        };
        assert_eq!(
            advanced(&ilda, WeaponSet::First),
            [
                // 30, 30 + 10 × 7, 50 + 28 × 12 and 20 + 9 × 5
                warmth(),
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
                // 30 and 50 + 21 × 12
                warmth(),
                alone(
                    "+302% to Lightning Skill Damage",
                    302,
                    LIGHTNING_MASTERY,
                    22
                ),
            ]
        );
    }

    /// The capture of Azula, in memory: 5 points in Warmth, that her items raise to the level 11, and
    /// 7 % of the items. The game shows "Regenerate Mana 85%".
    #[tag(unit)]
    #[test]
    fn only_the_invested_points_of_warmth_count_in_the_regeneration_of_mana() {
        let ring = ring(&[(MANA_REGENERATION, 7), (ALL_SKILLS, 6)]);
        let azula = character(SORCERESS, WARMTH, 5, vec![ring]);
        let mana = advanced(&azula, WeaponSet::First).remove(0);
        // 30 + 4 × 12
        let lines = [("items", 7), (&*skill(WARMTH, 5), 78)];
        assert_eq!(mana, ("Regenerate Mana 85%".to_owned(), named(85, &lines)));
    }

    /// A Barbarian with two swords, whose helm gives him Werewolf and Feral Rage, both active: the
    /// life that the sword of the left hand steals stays out of the line of the skill.
    #[tag(unit)]
    #[test]
    fn a_skill_adds_to_what_the_weapon_of_the_right_hand_gives_to_the_hits() {
        let named_skill = |name: &str| {
            let skills = SkillsAndClasses::game(GameKind::Warlock);
            skills.skill_named(name).expect(name).id
        };
        let (wolf, rage) = (named_skill("Wearwolf"), named_skill("Feral Rage"));
        let sword = |slot, stolen| Item {
            code: "flc".to_owned(),
            body_location: slot,
            ..ring(&[(LIFE_STOLEN, stolen)])
        };
        let mut helm = Item {
            code: "cap".to_owned(),
            body_location: 1,
            ..ring(&[])
        };
        helm.stats = [wolf, rage]
            .map(|skill_id| ItemStat {
                id: ANY_CLASS_SKILL,
                layer: skill_id,
                value: 3,
            })
            .to_vec();
        let barbarian = Character {
            strength: 200,
            dexterity: 200,
            ..character(
                BARBARIAN,
                BLADE_MASTERY,
                0,
                vec![sword(4, 7), sword(5, 9), helm],
            )
        };
        let choice = AuraChoice {
            timed: [wolf, rage].map(Into::into).into(),
            ..AuraChoice::default()
        };
        let values = character_with_skills(
            GameKind::Warlock,
            &barbarian,
            WeaponSet::First,
            &choice,
            Language::En,
        );
        let lines = values.expect("the active skills").advanced;
        let stolen = lines.iter().find(|line| line.stat == "lifedrainmindam");
        let of_the_items: Vec<(Source, i64)> = stolen
            .expect("the life stolen")
            .detail
            .iter()
            .filter(|part| !part.source.is_skill())
            .map(|part| (part.source.clone(), part.value))
            .collect();
        assert_eq!(of_the_items, [(Source::Item { index: 0 }, 7)]);
    }

    /// A barbarian mercenary whose two swords cast Werewolf, Feral Rage and Enchant, all active: the
    /// life that the sword of the left hand steals stays out, its attack rating counts.
    #[tag(unit)]
    #[test]
    fn a_skill_of_a_mercenary_adds_to_what_its_right_sword_gives_to_the_hits() {
        let named_skill = |name: &str| {
            let skills = SkillsAndClasses::game(GameKind::Warlock);
            skills.skill_named(name).expect(name).id
        };
        let cast = ["Wearwolf", "Feral Rage", "Enchant"].map(named_skill);
        let sword = |slot, stolen| {
            let mut sword = ring(&[(LIFE_STOLEN, stolen), (ATTACK_RATING, 50)]);
            sword.stats.extend(cast.map(|skill_id| ItemStat {
                id: CAST_ON_HIT,
                layer: skill_id * 64 + 5,
                value: 5,
            }));
            Item {
                code: "flc".to_owned(),
                body_location: slot,
                ..sword
            }
        };
        let hiring = Character {
            has_mercenary: true,
            mercenary_type: Some(38),
            mercenary_experience: Some(110_609_912),
            merc_items: vec![sword(4, 7), sword(5, 9)],
            ..Character::default()
        };
        let choice = AuraChoice {
            mercenary_timed: cast
                .map(|skill_id| TimedSkillId {
                    skill_id,
                    of_an_item: true,
                })
                .into(),
            ..AuraChoice::default()
        };
        let values = mercenary_with_skills(
            GameKind::Warlock,
            &hiring,
            WeaponSet::First,
            &choice,
            Language::En,
        );
        let values = values.expect("the active skills");
        let of_the_swords = |detail: &[Contribution]| -> Vec<(usize, i64)> {
            let parts = detail.iter().filter_map(|part| match part.source {
                Source::Item { index } => Some((index, part.value)),
                _ => None,
            });
            parts.collect()
        };
        let mut lines = values.advanced.iter();
        let stolen = lines.find(|line| line.stat == "lifedrainmindam");
        let stolen = stolen.expect("the life stolen");
        assert_eq!(of_the_swords(&stolen.detail), [(0, 7)]);
        let rating = values.attack_rating.expect("the attack rating");
        assert_eq!(of_the_swords(&rating.detail), [(0, 50), (1, 50)]);
    }

    #[tag(unit)]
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
    /// set I, and 135 % at level 8 with the set II. The game shows 1059 and 1211 (captures
    /// of the user).
    #[tag(integration)]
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
