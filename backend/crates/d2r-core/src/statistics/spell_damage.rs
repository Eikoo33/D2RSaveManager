//! Damage of a selected skill, as the character screen of the game shows it, for the
//! calculations 5 and 12 of `skilldesc.txt` (`descdam`): the damage that `skills.txt` gives to
//! the skill, raised by its synergies, by the percents of its element and, for Blessed Hammer, by
//! Concentration. The damage of the weapon is not calculated here ([`SpellDamage::weapon_share`]).

use d2r_save::character::Character;

use super::Source;
use super::auras::{AuraChoice, NO_LEVEL, aura_bonuses, available_auras, character_level};
use super::damage::{Damage, DamageKind, FRAMES_PER_SECOND, enhance, parts, sums};
use super::passives::passive_bonuses;
use super::skills::{CharacterSkill, CharacterSkills, character_skills};
use crate::codec_tables::CodecTables;
use crate::game_mode::GameKind;
use crate::placement::attributes::{StatTotals, WeaponSet, character_totals};
use crate::skill_effects::SkillEffects;
use crate::skill_formulas::{DamageByLevel, FormulaLevel, evaluate};
use crate::skills_and_classes::{SkillElement, SkillsAndClasses};

/// The calculation of the damage of most spells (`descdam`).
const DIRECT: u32 = 5;
/// The calculation of the damage of Blessed Hammer (`descdam`), which counts Concentration.
const WITH_CONCENTRATION: u32 = 12;
/// The aura that raises Blessed Hammer (`skill` of `skills.txt`).
const CONCENTRATION: &str = "Concentration";
/// The formula of the share of Concentration that Blessed Hammer takes, in eighths: its `calc1`,
/// "Damage % from Concentration (in 8ths)" in `skills.txt`.
const CONCENTRATION_SHARE: &str = "clc1";

/// The damage of a selected skill.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpellDamage {
    /// The share of the damage of the weapon that the skill deals (`SrcDam`), in 128ths, `None`
    /// for a spell, which takes nothing from the weapon. With a share, [`SpellDamage::damages`]
    /// is only a part of the damage of the skill: what the weapon gives is missing.
    pub weapon_share: Option<i64>,
    /// The damages that the skill gives of its own, those that are not 0: the physical one, then
    /// the one of its element. Empty for a skill that only has the damage of the weapon.
    pub damages: Vec<Damage>,
}

/// The damage of the skill `skill_id` of `character` with its items of `weapon_set` and the
/// auras of `choice`. `None` for a skill that the character does not have, for a skill that the
/// character screen shows by another calculation, and for a skill without any damage.
pub fn character_spell_damage(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
    skill_id: i32,
) -> Option<SpellDamage> {
    let skills = SkillsAndClasses::game(kind);
    let tables = CodecTables::game(kind);
    let levels = character_skills(kind, skills, character, weapon_set);
    let caster = Caster {
        skills,
        tables,
        items: character_totals(kind, character, weapon_set),
        passives: passive_bonuses(tables, skills, &levels),
        auras: aura_bonuses(&available_auras(kind, character, weapon_set), choice),
        levels,
    };
    caster.damage(skill_id)
}

/// A character that casts a skill.
struct Caster<'a> {
    skills: &'a SkillsAndClasses,
    tables: &'a CodecTables,
    /// The levels of its skills with its items.
    levels: CharacterSkills,
    /// What its items give.
    items: StatTotals,
    /// What its passive skills give.
    passives: Vec<(Source, StatTotals)>,
    /// What the auras switched on give.
    auras: Vec<(Source, StatTotals)>,
}

impl Caster<'_> {
    /// The damage of the skill `skill_id` ([`character_spell_damage`]).
    fn damage(&self, skill_id: i32) -> Option<SpellDamage> {
        let mut known = self.levels.class.iter().chain(&self.levels.items);
        let skill = known.find(|skill| skill.skill_id == skill_id && skill.level.with_items > 0)?;
        let effects = self.skills.skill_effects(skill_id)?;
        let mut cast = Cast {
            caster: self,
            skill,
            effects,
            aura: None,
        };
        match self.skills.skill_screen(skill_id)?.damage? {
            DIRECT => {}
            WITH_CONCENTRATION => cast.aura = self.concentration(cast.eighths()?),
            _ => return None,
        }
        let element = self.skills.skill_element(skill_id);
        let mut damages = vec![cast.physical()?];
        if let Some(element) = element {
            damages.push(cast.elemental(element)?);
        }
        damages.retain(|damage| damage.min != 0 || damage.max != 0);
        let weapon_share = (effects.weapon_share != 0).then_some(effects.weapon_share);
        (weapon_share.is_some() || !damages.is_empty()).then_some(SpellDamage {
            weapon_share,
            damages,
        })
    }

    /// Concentration, when it is switched on, with the percent of its damage times `eighths`.
    fn concentration(&self, eighths: i64) -> Option<(Source, i64)> {
        let concentration = self.skills.skill_named(CONCENTRATION)?.id;
        let percent = self.tables.stat_id("damagepercent")?;
        self.auras.iter().find_map(|(source, totals)| match source {
            Source::Aura { skill_id, .. } if *skill_id == concentration => {
                Some((source.clone(), totals.get(percent) * eighths))
            }
            _ => None,
        })
    }

    /// The percents of the damage of an element, read in the statistic `stat`: the one of the
    /// items, then the one of each mastery.
    fn percents(&self, stat: &str) -> Vec<(Source, i64)> {
        let id = self.tables.stat_id(stat).expect("a stat of the game");
        let masteries = self.passives.iter();
        let masteries = masteries.map(|(source, totals)| (source.clone(), totals.get(id)));
        std::iter::once((Source::Percent, self.items.get(id)))
            .chain(masteries)
            .collect()
    }
}

/// A skill at the level that its caster has.
struct Cast<'a> {
    caster: &'a Caster<'a>,
    skill: &'a CharacterSkill,
    effects: &'a SkillEffects,
    /// The aura that raises its damage, with its percent in eighths.
    aura: Option<(Source, i64)>,
}

/// The damage that the table gives to a skill, before what raises it.
struct TableDamage<'a> {
    kind: DamageKind,
    min: &'a DamageByLevel,
    max: &'a DamageByLevel,
    /// The formula of the percentage that other skills add, empty without one.
    synergy: &'a str,
    /// The frames that the damage lasts, `None` for a damage dealt at once.
    frames: Option<i64>,
}

impl Cast<'_> {
    /// Its level.
    fn level(&self) -> FormulaLevel {
        FormulaLevel {
            base: self.skill.level.base,
            with_items: self.skill.level.with_items,
        }
    }

    /// The eighths of the percent of Concentration that count for it.
    fn eighths(&self) -> Option<i64> {
        let numbers = &self.effects.numbers;
        evaluate(CONCENTRATION_SHARE, numbers, self.level(), &|_| None)
    }

    /// Its physical damage, at 0 without one. No percent raises it but its synergies.
    fn physical(&self) -> Option<Damage> {
        let physical = &self.effects.physical;
        let table = TableDamage {
            kind: DamageKind::Physical,
            min: &physical.min,
            max: &physical.max,
            synergy: &physical.synergy,
            frames: None,
        };
        self.raised(&table, Vec::new())
    }

    /// The damage of its element, `element`, at 0 without one.
    fn elemental(&self, element: SkillElement) -> Option<Damage> {
        let (kind, stat) = match element {
            SkillElement::Fire => (DamageKind::Fire, "passive_fire_mastery"),
            SkillElement::Cold => (DamageKind::Cold, "passive_cold_mastery"),
            SkillElement::Lightning => (DamageKind::Lightning, "passive_ltng_mastery"),
            SkillElement::Poison => (DamageKind::Poison, "passive_pois_mastery"),
            SkillElement::Magic => (DamageKind::Magic, "passive_mag_mastery"),
        };
        let frames = match element {
            SkillElement::Poison => Some(self.effects.element_length.at(self.level().with_items)?),
            _ => None,
        };
        let damage = &self.effects.numbers.damage;
        let table = TableDamage {
            kind,
            min: &damage.min,
            max: &damage.max,
            synergy: &damage.synergy,
            frames,
        };
        self.raised(&table, self.caster.percents(stat))
    }

    /// The damage `table` raised by its synergies, then by the sum of `percents`, then by the
    /// aura of the skill.
    ///
    /// Each step is rounded down in 256ths of a point, and the whole points come last. The order
    /// is deduced from `skilldesc.txt`, which writes `m1eo*25*3*(mael+100)/100/256` for the fire
    /// of Meteor: the mastery multiplies the 256ths, before the last division. The place of the
    /// aura is deduced too.
    fn raised(&self, table: &TableDamage, percents: Vec<(Source, i64)>) -> Option<Damage> {
        let level = self.level().with_items;
        let hit_shift = self.effects.numbers.damage.hit_shift;
        let of_the_table = [
            table.min.in_256ths(hit_shift, level)?,
            table.max.in_256ths(hit_shift, level)?,
        ];
        let whole = |value: i64| (value * table.frames.unwrap_or(1)).div_euclid(256);
        // the line of `source`, which gives `percent` hundredths of the bounds `of`
        let line = |source, of: [i64; 2], percent: i64| {
            let [min, max] = of.map(|value| whole((value * percent).div_euclid(100)));
            (source, min, max)
        };
        let source = Source::Skill {
            skill_id: self.skill.skill_id,
            level,
        };
        let mut lines = vec![line(source, of_the_table, 100)];
        let (synergy, synergies) = self.synergies(table.synergy)?;
        for (source, percent) in synergies {
            lines.push(line(source, of_the_table, percent));
        }
        let with_synergies = of_the_table.map(|value| enhance(value, synergy));
        let percent = percents.iter().map(|(_, percent)| percent).sum();
        for (source, percent) in percents {
            lines.push(line(source, with_synergies, percent));
        }
        let mut raised = with_synergies.map(|value| enhance(value, percent));
        if let Some((source, eighths)) = &self.aura {
            let added = raised.map(|value| (value * eighths).div_euclid(800));
            lines.push(line(source.clone(), added, 100));
            raised = [raised[0] + added[0], raised[1] + added[1]];
        }
        let [min, max] = raised.map(whole);
        let (lines_min, lines_max) = sums(&lines);
        lines.push((Source::Rounding, min - lines_min, max - lines_max));
        Some(Damage {
            kind: table.kind,
            min,
            max,
            seconds: table
                .frames
                .map(|frames| frames.div_euclid(FRAMES_PER_SECOND)),
            detail: parts(lines),
        })
    }

    /// The percent that the formula `formula` of the other skills gives, 0 without a formula,
    /// then the part of the points of each skill of the class. The formulas of the game add up
    /// products of points, so the parts add up to the percent.
    fn synergies(&self, formula: &str) -> Option<(i64, Vec<(Source, i64)>)> {
        if formula.is_empty() {
            return Some((0, Vec::new()));
        }
        let Caster { skills, levels, .. } = self.caster;
        // the percent when the only points are those of the skills that `counts`
        let percent = |counts: &dyn Fn(&str) -> bool| {
            let points = |name: &str| {
                let level = character_level(skills, levels, name)?;
                Some(if counts(name) { level } else { NO_LEVEL })
            };
            evaluate(formula, &self.effects.numbers, self.level(), &points)
        };
        let without_points = percent(&|_| false)?;
        let parts = levels.class.iter().map(|other| {
            let other_name = &skills.skill(other.skill_id)?.skill;
            let source = Source::Synergy {
                skill_id: other.skill_id,
                points: other.level.base,
            };
            Some((
                source,
                percent(&|name| name == other_name)? - without_points,
            ))
        });
        Some((percent(&|_| true)?, parts.collect::<Option<_>>()?))
    }
}

#[cfg(test)]
mod tests {
    use d2r_save::character::Character;
    use d2r_save::item::{Item, ItemStat, Mode};
    use d2r_test_tag::tag;

    use super::{Caster, SpellDamage, character_spell_damage};
    use crate::codec_tables::CodecTables;
    use crate::game_mode::GameKind;
    use crate::placement::attributes::{StatTotals, WeaponSet};
    use crate::skills_and_classes::SkillsAndClasses;
    use crate::statistics::auras::{AuraChoice, AuraOrigin};
    use crate::statistics::damage::{Damage, DamageKind, DamagePart};
    use crate::statistics::skills::{CharacterSkill, CharacterSkills};
    use crate::statistics::{SkillLevel, Source};

    const BOTH: [GameKind; 2] = [GameKind::Expansion, GameKind::Warlock];

    /// Identifiers of statistics (`itemstatcost.txt`): `passive_fire_mastery`,
    /// `passive_cold_mastery`, `passive_pois_mastery`, `passive_mag_mastery`, `mindamage`,
    /// `maxdamage` and `item_nonclassskill`.
    const FIRE_SKILL_DAMAGE: i32 = 329;
    const COLD_SKILL_DAMAGE: i32 = 331;
    const POISON_SKILL_DAMAGE: i32 = 332;
    const MAGIC_SKILL_DAMAGE: i32 = 357;
    const MIN_DAMAGE: i32 = 21;
    const MAX_DAMAGE: i32 = 22;
    const NON_CLASS_SKILL: i32 = 97;

    /// The identifier of the skill `name`.
    fn id(name: &str) -> i32 {
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        skills.skill_named(name).expect(name).id
    }

    /// A character of the class of the skill `points[0]`, with the points `points` in its
    /// skills and a ring of statistics `ring`: identifier, layer, value.
    fn character(points: &[(&str, u8)], ring: &[(i32, i32, i32)]) -> Character {
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        let class_id = skills.skill_named(points[0].0).expect("a skill").class_id;
        let class_id = u8::try_from(class_id).expect("a skill of a class");
        let ids = skills.class_skill_ids(class_id);
        let invested = |skill_id| {
            let line = points.iter().find(|(name, _)| id(name) == skill_id);
            line.map_or(0, |&(_, points)| points)
        };
        let ring = Item {
            code: "rin".to_owned(),
            stats: ring
                .iter()
                .map(|&(id, layer, value)| ItemStat { id, layer, value })
                .collect(),
            mode: Mode::Equipped,
            body_location: 6,
            ..Item::new(0)
        };
        Character {
            class_id,
            level: 90,
            skills: std::array::from_fn(|index| invested(ids[index])),
            items: vec![ring],
            ..Character::default()
        }
    }

    /// The damage of the skill `points[0]`, the same in both kinds of game, its own aura `aura`
    /// being active. The parts of each damage add up to it.
    fn with_aura(
        points: &[(&str, u8)],
        ring: &[(i32, i32, i32)],
        aura: Option<&str>,
    ) -> Option<SpellDamage> {
        let choice = AuraChoice {
            own: aura.map(id),
            ..AuraChoice::default()
        };
        let [expansion, warlock] = BOTH.map(|kind| {
            let character = character(points, ring);
            character_spell_damage(kind, &character, WeaponSet::First, &choice, id(points[0].0))
        });
        assert_eq!(expansion, warlock, "{points:?}");
        for damage in expansion.iter().flat_map(|spell| &spell.damages) {
            let sums = damage
                .detail
                .iter()
                .fold((0, 0), |(min, max), part| (min + part.min, max + part.max));
            assert_eq!(sums, (damage.min, damage.max), "{points:?}");
        }
        expansion
    }

    /// The damages of the spell `points[0]`: kind, minimum and maximum.
    fn bounds(points: &[(&str, u8)], ring: &[(i32, i32, i32)]) -> Vec<(DamageKind, i64, i64)> {
        let spell = with_aura(points, ring, None).expect("a damage");
        assert_eq!(spell.weapon_share, None);
        let damages = spell.damages.iter();
        damages
            .map(|damage| (damage.kind, damage.min, damage.max))
            .collect()
    }

    fn part(source: Source, min: i64, max: i64) -> DamagePart {
        DamagePart { source, min, max }
    }

    fn skill(name: &str, level: i64) -> Source {
        Source::Skill {
            skill_id: id(name),
            level,
        }
    }

    fn synergy(name: &str, points: i64) -> Source {
        Source::Synergy {
            skill_id: id(name),
            points,
        }
    }

    /// Fire Bolt: EMin 6, then 3, 4, 8, 18 and 54 per level; EMax 12, then 3, 6, 10, 20 and 56.
    /// HitShift 7: half points.
    #[tag(unit)]
    #[test]
    fn the_damage_of_a_spell_grows_with_its_level_in_each_bracket() {
        for (level, min, max) in [
            (1, 3, 6),
            // 6 + 7 × 3 = 27, 12 + 7 × 3 = 33
            (8, 13, 16),
            // 27 + 8 × 4 + 4 × 8 = 91, 33 + 8 × 6 + 4 × 10 = 121
            (20, 45, 60),
            // 27 + 32 + 6 × 8 + 6 × 18 + 2 × 54 = 323, 33 + 48 + 6 × 10 + 6 × 20 + 2 × 56 = 373
            (30, 161, 186),
        ] {
            assert_eq!(
                bounds(&[("Fire Bolt", level)], &[]),
                [(DamageKind::Fire, min, max)],
                "{level}"
            );
        }
    }

    /// Fire Bolt 20: 91–121 half points, 11648–15488 in 256ths.
    /// Fire Ball 20 and Meteor 10, 16 % per point: 480 %, 67558–89830.
    /// Fire Mastery 5, 30 + 4 × 7 = 58 %, and the ring, 10 %: 68 %, 113497–150914, so 443–589.
    #[tag(unit)]
    #[test]
    fn the_synergies_then_the_percents_of_the_element_raise_the_damage_of_a_spell() {
        let points = [
            ("Fire Bolt", 20),
            ("Fire Ball", 20),
            ("Meteor", 10),
            ("Fire Mastery", 5),
            // neither a synergy nor a percent of the fire
            ("Lightning Mastery", 5),
            ("Nova", 5),
        ];
        let spell = with_aura(&points, &[(FIRE_SKILL_DAMAGE, 0, 10)], None);
        assert_eq!(
            spell,
            Some(SpellDamage {
                weapon_share: None,
                damages: vec![Damage {
                    kind: DamageKind::Fire,
                    min: 443,
                    max: 589,
                    seconds: None,
                    detail: vec![
                        part(skill("Fire Bolt", 20), 45, 60),
                        // 320 % and 160 % of 11648–15488
                        part(synergy("Fire Ball", 20), 145, 193),
                        part(synergy("Meteor", 10), 72, 96),
                        // 10 % and 58 % of 67558–89830
                        part(Source::Percent, 26, 35),
                        part(skill("Fire Mastery", 5), 153, 203),
                        part(Source::Rounding, 2, 2),
                    ],
                }],
            })
        );
    }

    /// Ice Bolt 1: 6–10 half points.
    #[tag(unit)]
    #[test]
    fn cold_mastery_does_not_raise_a_cold_spell_the_percent_of_the_items_does() {
        let points = [("Ice Bolt", 1), ("Cold Mastery", 20)];
        assert_eq!(bounds(&points, &[]), [(DamageKind::Cold, 3, 5)]);
        // 768 × 150 / 100 / 256 = 4.5, 1280 × 150 / 100 / 256 = 7.5
        assert_eq!(
            bounds(&points, &[(COLD_SKILL_DAMAGE, 0, 50)]),
            [(DamageKind::Cold, 4, 7)]
        );
    }

    /// Chain Lightning 1: 1–40. Lightning Mastery 29: 50 + 28 × 12 = 386 %.
    #[tag(unit)]
    #[test]
    fn lightning_mastery_raises_a_lightning_spell() {
        let points = [("Chain Lightning", 1), ("Lightning Mastery", 29)];
        // 4.86 and 194.4
        assert_eq!(bounds(&points, &[]), [(DamageKind::Lightning, 4, 194)]);
    }

    /// Bone Spear 20: 16 + 7 × 8 + 8 × 9 + 4 × 12 = 192, 24 + 7 × 8 + 8 × 9 + 4 × 13 = 204.
    #[tag(unit)]
    #[test]
    fn a_magic_spell_has_the_magic_percent_of_the_items() {
        // Teeth 20, 8 % per point: 499.2 and 530.4
        let points = [("Bone Spear", 20), ("Teeth", 20)];
        assert_eq!(bounds(&points, &[]), [(DamageKind::Magic, 499, 530)]);
        // 10 % more: 549.1 and 583.4
        assert_eq!(
            bounds(&points, &[(MAGIC_SKILL_DAMAGE, 0, 10)]),
            [(DamageKind::Magic, 549, 583)]
        );
    }

    /// Tornado 20, in whole points: 25 + 7 × 8 + 8 × 14 + 4 × 20 = 273 and
    /// 35 + 7 × 8 + 8 × 15 + 4 × 21 = 295. Twister 20 and Hurricane 10, 9 % per point: 270 %,
    /// 1010.1 and 1091.5.
    #[tag(unit)]
    #[test]
    fn a_physical_spell_has_its_synergies_and_takes_nothing_from_the_items() {
        let points = [("Tornado", 20), ("Twister", 20), ("Hurricane", 10)];
        let expected = [(DamageKind::Physical, 1010, 1091)];
        assert_eq!(bounds(&points, &[]), expected);
        let ring = [
            (MIN_DAMAGE, 0, 50),
            (MAX_DAMAGE, 0, 100),
            (FIRE_SKILL_DAMAGE, 0, 50),
        ];
        assert_eq!(bounds(&points, &ring), expected);
        // Twister 1: 12–16 half points
        let twister = [(DamageKind::Physical, 6, 8)];
        assert_eq!(bounds(&[("Twister", 1)], &[]), twister);
        // War Cry 30: 30 + 7 × 8 + 8 × 9 + 6 × 10 + 6 × 12 + 2 × 14 = 318, and 10 more
        let war_cry = [(DamageKind::Physical, 318, 328)];
        assert_eq!(bounds(&[("War Cry", 30)], &[]), war_cry);
    }

    /// Volcano 10, physical and fire: 8 + 7 × 2 + 2 × 4 = 30 and 10 + 7 × 2 + 2 × 4 = 32.
    #[tag(unit)]
    #[test]
    fn a_spell_with_two_damages_has_a_synergy_for_each_and_a_percent_for_its_element() {
        let points = [("Volcano", 10), ("Molten Boulder", 5), ("Eruption", 10)];
        assert_eq!(
            bounds(&points, &[(FIRE_SKILL_DAMAGE, 0, 10)]),
            [
                // Molten Boulder, 16 % per point: 80 %, 54 and 57.6
                (DamageKind::Physical, 54, 57),
                // Eruption, 12 % per point: 120 %, then 10 %: 72.6 and 77.4
                (DamageKind::Fire, 72, 77),
            ]
        );
        // without a synergy in the table: 2–6 half points of each
        assert_eq!(
            bounds(&[("Psychic Hammer", 1)], &[]),
            [(DamageKind::Physical, 1, 3), (DamageKind::Magic, 1, 3)]
        );
    }

    /// Poison Nova 20: 16 + 7 × 4 + 8 × 6 + 4 × 9 = 128 and 29 + 112 = 141, HitShift 4: 2048
    /// and 2256 256ths per frame, over 50 frames.
    #[tag(unit)]
    #[test]
    fn a_poison_spell_gives_its_damage_over_its_whole_length() {
        let poison = |points: &[(&str, u8)], ring: &[(i32, i32, i32)]| {
            let damage = with_aura(points, ring, None).expect("a damage").damages;
            assert_eq!(damage.len(), 1);
            assert_eq!(damage[0].kind, DamageKind::Poison);
            (damage[0].min, damage[0].max, damage[0].seconds)
        };
        assert_eq!(poison(&[("Poison Nova", 20)], &[]), (400, 440, Some(2)));
        // Poison Dagger 20, 10 % per point: 200 %; the ring: 25 %. 7680 × 50 / 256 = 1500 and
        // 8460 × 50 / 256 = 1652.3
        assert_eq!(
            poison(
                &[("Poison Nova", 20), ("Poison Dagger", 20)],
                &[(POISON_SKILL_DAMAGE, 0, 25)]
            ),
            (1500, 1652, Some(2))
        );
        // Poison Explosion 18: 8 + 7 × 2 + 8 × 4 + 2 × 6 = 66 and 82, HitShift 4: 1056 and
        // 1312, over 50 + 17 × 10 = 220 frames: 907.5 and 1127.5 over 8.8 seconds
        assert_eq!(
            poison(&[("Poison Explosion", 18)], &[]),
            (907, 1127, Some(8))
        );
    }

    /// The share of the weapon and the damages of the skill `name` at `level`.
    fn weapon_skill(name: &str, level: u8) -> (Option<i64>, Vec<(DamageKind, i64, i64)>) {
        let spell = with_aura(&[(name, level)], &[], None).expect("a damage");
        let damages = spell.damages.iter();
        let damages = damages.map(|damage| (damage.kind, damage.min, damage.max));
        (spell.weapon_share, damages.collect())
    }

    #[tag(unit)]
    #[test]
    fn a_skill_that_uses_the_weapon_gives_its_own_damage_and_its_share_of_the_weapon() {
        let whole = Some(128);
        assert_eq!(
            weapon_skill("Fire Claws", 1),
            (whole, vec![(DamageKind::Fire, 32, 48)])
        );
        assert_eq!(
            weapon_skill("Magic Arrow", 3),
            (whole, vec![(DamageKind::Physical, 3, 3)])
        );
        assert_eq!(
            weapon_skill("Blade Sentinel", 1),
            (Some(96), vec![(DamageKind::Physical, 6, 10)])
        );
        // 18–40, HitShift 1, over 50 frames: 7.03 and 15.6
        assert_eq!(
            weapon_skill("Poison Dagger", 1),
            (whole, vec![(DamageKind::Poison, 7, 15)])
        );
        // the damage of the weapon alone
        for name in ["Conversion", "Tiger Strike", "Cobra Strike"] {
            assert_eq!(weapon_skill(name, 20), (whole, vec![]), "{name}");
        }
    }

    /// Blessed Hammer 20: 12 + 7 × 8 + 8 × 10 + 4 × 12 = 196, and 200. Vigor 20, 14 % per
    /// point: 280 %, 190668–194560 in 256ths. Concentration 10: 60 + 9 × 15 = 195 %, of which
    /// the hammer takes 4 eighths: 185901–189696 more.
    #[tag(unit)]
    #[test]
    fn concentration_raises_blessed_hammer_by_half_its_percent() {
        let points = [
            ("Blessed Hammer", 20),
            ("Vigor", 20),
            ("Concentration", 10),
            ("Might", 10),
        ];
        let magic = [(DamageKind::Magic, 744, 760)];
        assert_eq!(bounds(&points, &[]), magic);
        let hammer = |aura| {
            with_aura(&points, &[], Some(aura))
                .expect("a damage")
                .damages
        };
        let concentration = Source::Aura {
            skill_id: id("Concentration"),
            level: 10,
            origin: AuraOrigin::Own,
        };
        assert_eq!(
            hammer("Concentration"),
            [Damage {
                kind: DamageKind::Magic,
                min: 1470,
                max: 1501,
                seconds: None,
                detail: vec![
                    part(skill("Blessed Hammer", 20), 196, 200),
                    part(synergy("Vigor", 20), 548, 560),
                    part(concentration, 726, 741),
                ],
            }]
        );
        // another aura that raises the damage does not count
        assert_eq!((hammer("Might")[0].min, hammer("Might")[0].max), (744, 760));
        // nor does Concentration for another spell
        let bolt = [("Holy Bolt", 1), ("Concentration", 10)];
        assert_eq!(
            with_aura(&bolt, &[], Some("Concentration")),
            with_aura(&bolt, &[], None)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_skill_without_a_level_or_with_another_calculation_has_no_value() {
        let sorceress = character(&[("Fire Bolt", 1)], &[]);
        let value = |character: &Character, skill_id| {
            let choice = AuraChoice::default();
            let kind = GameKind::Warlock;
            character_spell_damage(kind, character, WeaponSet::First, &choice, skill_id)
        };
        assert!(value(&sorceress, id("Fire Bolt")).is_some());
        // no point, another class, unknown
        assert_eq!(value(&sorceress, id("Fire Ball")), None);
        assert_eq!(value(&sorceress, id("Bone Spear")), None);
        assert_eq!(value(&sorceress, -1), None);
        // an item names a skill that the tables do not have
        let unknown = character(&[("Fire Bolt", 1)], &[(NON_CLASS_SKILL, 400_000, 3)]);
        assert_eq!(value(&unknown, 400_000), None);
        // other calculations, or none, although Inferno has an elemental damage in the table
        for name in ["Inferno", "Zeal", "Teleport"] {
            assert_eq!(value(&character(&[(name, 20)], &[]), id(name)), None);
        }
        // the calculation 5, but no damage in the table
        let warlock = character(&[("Enhanced Entropy", 20)], &[]);
        assert_eq!(value(&warlock, id("Enhanced Entropy")), None);
    }

    /// Fire Ball 3, from an item of a barbarian: 12 + 2 × 13 = 38 and 28 + 2 × 15 = 58 half
    /// points. Its synergies are skills that he does not have.
    #[tag(unit)]
    #[test]
    fn a_spell_that_an_item_gives_has_its_damage_without_a_synergy() {
        let ring = [(NON_CLASS_SKILL, id("Fire Ball"), 3)];
        let barbarian = character(&[("War Cry", 1)], &ring);
        for kind in BOTH {
            let choice = AuraChoice::default();
            let fire_ball = id("Fire Ball");
            let spell =
                character_spell_damage(kind, &barbarian, WeaponSet::First, &choice, fire_ball)
                    .expect("a damage");
            let detail = vec![part(skill("Fire Ball", 3), 19, 29)];
            assert_eq!(spell.damages[0].detail, detail);
        }
    }

    /// The damage of a skill of level 2 whose table gives 10 fire damage and the synergy
    /// `synergy`, its caster having 3 points in the skill `Other`.
    fn with_synergy(synergy: &str) -> Option<SpellDamage> {
        of_the_table(10, synergy)
    }

    /// The same, the minimum of the table being `min`.
    fn of_the_table(min: i64, synergy: &str) -> Option<SpellDamage> {
        let table = format!(
            concat!(
                "skill\t*Id\tskilldesc\tcharclass\tHitShift\tEType\tEMin\tEMax\tEDmgSymPerCalc\n",
                "New\t1\tnew\tsor\t8\tfire\t{min}\t10\t{synergy}\n",
                "Other\t2\t\tsor\t\t\t\t\t\n",
            ),
            min = min,
            synergy = synergy
        );
        let skills = SkillsAndClasses::parse(&table, "skilldesc\tdescdam\nnew\t5\n", "");
        let of_level = |skill_id, level| CharacterSkill {
            skill_id,
            level: SkillLevel {
                base: level,
                with_items: level,
                detail: Vec::new(),
            },
        };
        let caster = Caster {
            skills: &skills,
            tables: CodecTables::game(GameKind::Warlock),
            levels: CharacterSkills {
                class: vec![of_level(1, 2), of_level(2, 3)],
                ..CharacterSkills::default()
            },
            items: StatTotals::default(),
            passives: Vec::new(),
            auras: Vec::new(),
        };
        caster.damage(1)
    }

    #[tag(unit)]
    #[test]
    fn a_synergy_that_is_not_evaluated_gives_no_value_rather_than_a_wrong_one() {
        for left_out in ["new1", "skill('Nobody'.blvl)*10"] {
            assert_eq!(with_synergy(left_out), None, "{left_out}");
        }
        let detail = |synergy| {
            with_synergy(synergy)
                .expect("a damage")
                .damages
                .remove(0)
                .detail
        };
        let new = |min| {
            let source = Source::Skill {
                skill_id: 1,
                level: 2,
            };
            part(source, min, min)
        };
        let other = |min| {
            let source = Source::Synergy {
                skill_id: 2,
                points: 3,
            };
            part(source, min, min)
        };
        assert_eq!(detail("skill('Other'.blvl)*10"), [new(10), other(3)]);
        // what no single skill explains goes to the rounding: 100 % in all
        assert_eq!(
            detail("skill('Other'.blvl)*skill('New'.blvl)*10+40"),
            [new(10), part(Source::Rounding, 10, 10)]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_damage_whose_minimum_is_zero_is_a_damage() {
        let damages = of_the_table(0, "").expect("a damage").damages;
        let bounds: Vec<(i64, i64)> = damages.iter().map(|fire| (fire.min, fire.max)).collect();
        assert_eq!(bounds, [(0, 10)]);
    }

    /// The class skills of the calculations 5 and 12 and what they have. A new skill of the game
    /// shows here, and so does a skill that loses its damage.
    #[tag(unit)]
    #[test]
    fn the_class_skills_that_have_a_value_are_these() {
        let spells = "Fire Bolt, Charged Bolt, Ice Bolt, Telekinesis, Frost Nova, Ice Blast, \
            Fire Ball, Nova, Lightning, Shiver Armor, Chain Lightning, Glacial Spike, Meteor, \
            Thunder Storm, Blizzard, Chilling Armor, Hydra, Frozen Orb, Teeth, \
            Poison Explosion, Bone Spear, Poison Nova, Bone Spirit, Holy Bolt, Blessed Hammer, \
            Fist of the Heavens, War Cry, Molten Boulder, Eruption, Twister, Shock Wave, \
            Volcano, Tornado, Armageddon, Hurricane, Fire Trauma, Psychic Hammer, Shock Field, \
            Lightning Sentry, Mind Blast, Death Sentry";
        let of_the_warlock = ", Eldritch Blast, Ring of Fire, Apocalypse";
        let with_the_weapon = "Magic Arrow, Fire Arrow, Cold Arrow, Power Strike, Ice Arrow, \
            Poison Dagger, Fire Claws, Blade Sentinel, Blade Shield";
        let weapon_alone = "Conversion, Tiger Strike, Cobra Strike";
        for (kind, more_spells, nothing) in [
            (GameKind::Expansion, "", ""),
            (GameKind::Warlock, of_the_warlock, "Enhanced Entropy"),
        ] {
            let skills = SkillsAndClasses::game(kind);
            let mut lists: [Vec<&str>; 4] = Default::default();
            for skill_id in (0..8).flat_map(|class_id| skills.class_skill_ids(class_id)) {
                let calculation = skills.skill_screen(skill_id).and_then(|shown| shown.damage);
                if !matches!(calculation, Some(5 | 12)) {
                    continue;
                }
                let name = skills.skill(skill_id).expect("a skill").skill.as_str();
                let character = character(&[(name, 1)], &[]);
                let choice = AuraChoice::default();
                let spell =
                    character_spell_damage(kind, &character, WeaponSet::First, &choice, skill_id);
                let list = match spell {
                    Some(spell) if spell.weapon_share.is_none() => 0,
                    Some(spell) if !spell.damages.is_empty() => 1,
                    Some(_) => 2,
                    None => 3,
                };
                lists[list].push(name);
            }
            let names = lists.map(|list| list.join(", "));
            let spells = format!("{spells}{more_spells}");
            assert_eq!(
                names,
                [&spells, with_the_weapon, weapon_alone, nothing],
                "{kind:?}"
            );
        }
    }
}
