//! The damage that a skill deals by itself, without that of the weapon, as the character screen of
//! the game counts it: the damage that `skills.txt` gives to the skill, raised by its synergies, by
//! the percents of its element and, for Blessed Hammer, by Concentration. It is the whole damage of
//! a spell. A skill that hits with a weapon adds it to that of the weapon ([`joined`]).

use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::missiles::Missiles;
use d2r_game_data::skill_effects::SkillEffects;
use d2r_game_data::skill_formulas::{
    DamageByLevel, ElementalDamage, FormulaLevel, Named, evaluate, evaluate_with_params,
};
use d2r_game_data::skill_use::OwnDamage;
use d2r_game_data::skills_and_classes::{SkillElement, SkillsAndClasses};

use super::Source;
use super::auras::{NO_LEVEL, character_level};
use super::damage::{DamageKind, DamageSteps};
use super::shares::Steps;
use super::skill_bonuses::SkillBonuses;
use super::skills::CharacterSkills;
use crate::placement::attributes::StatTotals;

/// The aura that raises Blessed Hammer (`skill` of `skills.txt`).
const CONCENTRATION: &str = "Concentration";
/// The formula of the share of Concentration that Blessed Hammer takes, in eighths: its `calc1`,
/// "Damage % from Concentration (in 8ths)" in `skills.txt`.
const CONCENTRATION_SHARE: &str = "clc1";

/// A character or a mercenary that uses a skill.
pub(super) struct Caster<'a> {
    skills: &'a SkillsAndClasses,
    missiles: &'a Missiles,
    tables: &'a CodecTables,
    /// The levels of its skills with its items.
    levels: &'a CharacterSkills,
    /// What its items give.
    items: &'a StatTotals,
    /// What its passive skills and the auras switched on give.
    bonuses: Vec<(Source, StatTotals)>,
    /// Whether it is a mercenary. The percents of the elements on its items do not raise the
    /// damage of its items. Whether they raise that of its skills is not known.
    is_mercenary: bool,
}

impl<'a> Caster<'a> {
    /// The character of skills `bonuses`, whose items give `items`.
    pub(super) fn of(bonuses: &'a SkillBonuses, items: &'a StatTotals) -> Caster<'a> {
        Caster {
            skills: bonuses.skills,
            missiles: bonuses.missiles,
            tables: bonuses.tables,
            levels: &bonuses.levels,
            items,
            bonuses: bonuses.without_weapon(),
            is_mercenary: bonuses.of_a_mercenary,
        }
    }

    /// The damages that the skill `skill_id` deals by itself at `level`, those that are not 0:
    /// the physical one, then the one of its element. Concentration raises them, when it is
    /// switched on, if `with_concentration`. `None` when one of them is not calculated.
    pub(super) fn own_damages(
        &self,
        skill_id: i32,
        level: FormulaLevel,
        with_concentration: bool,
    ) -> Option<Vec<DamageSteps>> {
        let mut cast = self.cast(skill_id, level)?;
        if with_concentration {
            cast.aura = self.concentration(cast.eighths()?);
        }
        let mut damages = vec![cast.physical(&self.skills.skill_use(skill_id)?.own_damage)?];
        if let Some(element) = self.skills.skill_element(skill_id) {
            let count = cast.count(element)?;
            damages.push(cast.elemental(element, &cast.effects.numbers.damage, count, true)?);
        }
        damages.retain(|damage| !damage.is_empty());
        Some(damages)
    }

    /// The damage of its element that the skill `skill_id` deals by itself at `level` in one
    /// second, when it hits `hits` times per second. `None` when it is not calculated.
    pub(super) fn per_second(
        &self,
        skill_id: i32,
        level: FormulaLevel,
        hits: i64,
    ) -> Option<DamageSteps> {
        let cast = self.cast(skill_id, level)?;
        let element = self.skills.skill_element(skill_id)?;
        let damage = &cast.effects.numbers.damage;
        cast.elemental(element, damage, Count::PerSecond(hits), true)
    }

    /// The damage per second of the missile that the skill `skill_id` leaves at `level`, then the
    /// damage of its element that the skill deals at once. `None` when one of them is not
    /// calculated.
    ///
    /// The missile has the element and the level of the skill, and its own damage and synergy.
    /// The first formula of the screen multiplies its whole points, the second one divides them.
    pub(super) fn missile_per_second(
        &self,
        skill_id: i32,
        level: FormulaLevel,
    ) -> Option<[DamageSteps; 2]> {
        let cast = self.cast(skill_id, level)?;
        let element = self.skills.skill_element(skill_id)?;
        let screen = self.skills.skill_screen(skill_id)?;
        let missile = &self.missiles.missile(&screen.missile)?.elemental;
        let [times, divisor] = &screen.damage_formulas;
        let count = Count::WholePoints {
            times: cast.factor(times)?,
            divisor: cast.factor(divisor)?,
        };
        let own = &cast.effects.numbers.damage;
        Some([
            cast.elemental(element, missile, count, screen.missile_with_mastery)?,
            cast.elemental(element, own, Count::Once, true)?,
        ])
    }

    /// The damages that the aura `skill_id` deals by itself around its bearer at `level`: its own
    /// ones, whose minimum and maximum the two formulas of the screen raise, each by its percent.
    /// `None` when one of them is not calculated.
    ///
    /// The percents apply to the whole points: the game shows 604 for Holy Shock, twice 302.7.
    pub(super) fn around(&self, skill_id: i32, level: FormulaLevel) -> Option<Vec<DamageSteps>> {
        let cast = self.cast(skill_id, level)?;
        let formulas = &self.skills.skill_screen(skill_id)?.damage_formulas;
        let percents = [
            cast.evaluate(&formulas[0], &|_| None)?,
            cast.evaluate(&formulas[1], &|_| None)?,
        ];
        let damages = self.own_damages(skill_id, level, false)?;
        let times = percents.map(|percent| 100 + percent);
        let around = damages.into_iter().map(|damage| DamageSteps {
            steps: damage.steps.scaled(times, 100),
            ..damage
        });
        Some(around.collect())
    }

    /// The parameter `number` of the skill or of the missile `named`.
    fn param(&self, named: Named, number: usize) -> Option<i64> {
        param_of(self.skills, self.missiles, named, number)
    }

    /// The skill `skill_id` at `level`, `None` when it is unknown.
    fn cast(&self, skill_id: i32, level: FormulaLevel) -> Option<Cast<'_>> {
        Some(Cast {
            caster: self,
            skill_id,
            level,
            effects: self.skills.skill_effects(skill_id)?,
            aura: None,
        })
    }

    /// Concentration, when it is switched on, with `eighths` eighths of the percent of its damage,
    /// rounded down.
    fn concentration(&self, eighths: i64) -> Option<(Source, i64)> {
        let concentration = self.skills.skill_named(CONCENTRATION)?.id;
        let percent = self.tables.stat_id("damagepercent")?;
        let mut bonuses = self.bonuses.iter();
        bonuses.find_map(|(source, totals)| match source {
            Source::Aura { skill_id, .. } if *skill_id == concentration => {
                Some((source.clone(), totals.get(percent) * eighths / 8))
            }
            _ => None,
        })
    }

    /// The damage of `element` that the skill `source` adds to a physical damage from `min` to `max`:
    /// `share` % of it, raised by the sum of the percents of the element, those of the items and of
    /// the skills, rounded down once.
    pub(super) fn part_of(
        &self,
        [min, max]: [i64; 2],
        element: SkillElement,
        source: Source,
        share: i64,
    ) -> DamageSteps {
        let lines = std::iter::once((source, 100)).chain(self.percents(mastery(element)));
        // the lines in ten-thousandths of a point
        let lines = lines.map(|(source, percent)| {
            let factor = share * percent;
            (source, min * factor, max * factor)
        });
        DamageSteps::of(DamageKind::from(element), lines.collect(), 100 * 100)
    }

    /// The percents of the damage of an element, read in the statistic `stat`: the one of the
    /// items, then the one of each mastery.
    fn percents(&self, stat: &str) -> Vec<(Source, i64)> {
        let id = self.tables.stat_id(stat).expect("a stat of the game");
        let masteries = self.bonuses.iter();
        let masteries = masteries.map(|(source, totals)| (source.clone(), totals.get(id)));
        std::iter::once((Source::Percent, self.items.get(id)))
            .chain(masteries)
            .collect()
    }
}

/// The damages `weapon` that a skill deals with the weapon and those that it deals by itself,
/// `own`, in one damage for each kind, in the order of the game. `None` for a poison in both: how
/// the game adds up their lengths is not known.
///
/// The own damage is added after the percents of the weapon, which is to check in the game. Both
/// are whole points: their sum can be 1 below what a single rounding gives.
pub(super) fn joined(weapon: Vec<DamageSteps>, own: &[DamageSteps]) -> Option<Vec<DamageSteps>> {
    let mut damages = weapon;
    for own in own {
        match damages.iter_mut().find(|damage| damage.kind == own.kind) {
            None => damages.push(own.clone()),
            Some(damage) if damage.kind == DamageKind::Poison => return None,
            Some(damage) => damage.steps = damage.steps.clone().and(own.steps.clone()),
        }
    }
    damages.sort_by_key(|damage| damage.kind);
    Some(damages)
}

/// A skill at the level that its caster has.
struct Cast<'a> {
    caster: &'a Caster<'a>,
    skill_id: i32,
    /// Its level.
    level: FormulaLevel,
    effects: &'a SkillEffects,
    /// The aura that raises its damage, with its percent.
    aura: Option<(Source, i64)>,
}

impl From<SkillElement> for DamageKind {
    fn from(element: SkillElement) -> DamageKind {
        match element {
            SkillElement::Fire => DamageKind::Fire,
            SkillElement::Cold => DamageKind::Cold,
            SkillElement::Lightning => DamageKind::Lightning,
            SkillElement::Poison => DamageKind::Poison,
            SkillElement::Magic => DamageKind::Magic,
        }
    }
}

/// The parameter `number` of the skill or of the missile `named`, from `skills` or `missiles`.
pub(super) fn param_of(
    skills: &SkillsAndClasses,
    missiles: &Missiles,
    named: Named,
    number: usize,
) -> Option<i64> {
    let params = match named {
        Named::Skill(name) => {
            &skills
                .skill_effects(skills.skill_named(name)?.id)?
                .numbers
                .params
        }
        Named::Missile(name) => &missiles.missile(name)?.params,
    };
    params.get(number.checked_sub(1)?).copied()
}

/// The statistic of the percent of the damage of `element` (`itemstatcost.txt`).
pub(super) fn mastery(element: SkillElement) -> &'static str {
    match element {
        SkillElement::Fire => "passive_fire_mastery",
        SkillElement::Cold => "passive_cold_mastery",
        SkillElement::Lightning => "passive_ltng_mastery",
        SkillElement::Poison => "passive_pois_mastery",
        SkillElement::Magic => "passive_mag_mastery",
    }
}

/// The damage that the table gives to a skill, before what raises it.
struct TableDamage<'a> {
    kind: DamageKind,
    min: &'a DamageByLevel,
    max: &'a DamageByLevel,
    /// The unit of the damage ([`ElementalDamage::hit_shift`]).
    hit_shift: u32,
    /// The formula of the percentage that other skills add, empty without one.
    synergy: &'a str,
    count: Count,
}

/// How many times a damage counts.
#[derive(Clone, Copy)]
enum Count {
    /// Once: it is dealt at once.
    Once,
    /// At each frame of its length, the one of a poison.
    Frames(i64),
    /// At each hit of a second.
    PerSecond(i64),
    /// `times` divided by `divisor`, from the whole points of a single hit.
    WholePoints { times: i64, divisor: i64 },
}

impl Count {
    /// The lines `steps`, in 256ths of a point, in whole points.
    fn whole_points(self, steps: Steps<2>) -> Steps<2> {
        match self {
            Count::Once => steps.scaled([1; 2], 256),
            Count::Frames(count) | Count::PerSecond(count) => steps.scaled([count; 2], 256),
            Count::WholePoints { times, divisor } => {
                steps.scaled([1; 2], 256).scaled([times; 2], divisor)
            }
        }
    }

    /// The length of the damage in frames, `None` when it has none.
    fn frames(self) -> Option<i64> {
        match self {
            Count::Frames(frames) => Some(frames),
            Count::Once | Count::PerSecond(_) | Count::WholePoints { .. } => None,
        }
    }
}

impl Cast<'_> {
    /// The eighths of the percent of Concentration that count for it.
    fn eighths(&self) -> Option<i64> {
        let numbers = &self.effects.numbers;
        evaluate(CONCENTRATION_SHARE, numbers, self.level, &|_| None)
    }

    /// Its physical damage, `physical` in the table, at 0 without one. No percent raises it but its synergies.
    fn physical(&self, physical: &OwnDamage) -> Option<DamageSteps> {
        let table = TableDamage {
            kind: DamageKind::Physical,
            min: &physical.min,
            max: &physical.max,
            hit_shift: self.effects.numbers.damage.hit_shift,
            synergy: &physical.synergy,
            count: Count::Once,
        };
        self.raised(&table, Vec::new())
    }

    /// The value of `formula`, one of the two of its screen: 1 without a formula, `None` for 0,
    /// which gives no damage.
    fn factor(&self, formula: &str) -> Option<i64> {
        if formula.is_empty() {
            return Some(1);
        }
        self.evaluate(formula, &|_| None)
            .filter(|&value| value != 0)
    }

    /// The value of `formula`, `points` giving the levels of the other skills.
    fn evaluate(
        &self,
        formula: &str,
        points: &dyn Fn(&str) -> Option<FormulaLevel>,
    ) -> Option<i64> {
        let param = |named: Named, number| self.caster.param(named, number);
        evaluate_with_params(formula, &self.effects.numbers, self.level, points, &param)
    }

    /// How many times the damage of its element `element` counts: a poison at each frame.
    fn count(&self, element: SkillElement) -> Option<Count> {
        Some(match element {
            SkillElement::Poison => {
                Count::Frames(self.effects.element_length.at(self.level.with_items)?)
            }
            _ => Count::Once,
        })
    }

    /// The damage `damage` of the element `element`, at 0 without one, that counts `count` times.
    /// The percents of the element raise it if `with_percents`. `None` for a mercenary whose items
    /// give such a percent.
    fn elemental(
        &self,
        element: SkillElement,
        damage: &ElementalDamage,
        count: Count,
        with_percents: bool,
    ) -> Option<DamageSteps> {
        let table = TableDamage {
            kind: DamageKind::from(element),
            min: &damage.min,
            max: &damage.max,
            hit_shift: damage.hit_shift,
            synergy: &damage.synergy,
            count,
        };
        let percents = with_percents.then(|| self.caster.percents(mastery(element)));
        let percents = percents.unwrap_or_default();
        if self.caster.is_mercenary && percents.iter().any(|&(_, percent)| percent != 0) {
            return None;
        }
        self.raised(&table, percents)
    }

    /// The damage `table` raised by its synergies, then by the sum of `percents`, then by the
    /// aura of the skill.
    ///
    /// The synergies do not raise a minimum that never grows with the level, 1 point of lightning
    /// in the tables. Verified in the game on Ilda: 4–6314 for Chain Lightning 28 and 4–12783 for
    /// Lightning 28, with 386 % of Lightning Mastery. Charged Bolt and Nova, whose minimum grows,
    /// have their synergies on both bounds.
    ///
    /// The synergies and the percents are rounded down in 256ths of a point, then to whole points.
    /// This order is deduced from `skilldesc.txt`, which writes `m1eo*25*3*(mael+100)/100/256` for
    /// the fire of Meteor: the mastery multiplies the 256ths, before the last division. The percent
    /// of the aura applies to the whole points: the game shows 4648 for Blessed Hammer, 1709.4
    /// before Concentration.
    fn raised(&self, table: &TableDamage, percents: Vec<(Source, i64)>) -> Option<DamageSteps> {
        let level = self.level.with_items;
        let of_the_table = [
            table.min.in_256ths(table.hit_shift, level)?,
            table.max.in_256ths(table.hit_shift, level)?,
        ];
        let lines = self.synergies(table.synergy)?.into_iter();
        let [of_min, of_max] = of_the_table;
        let never_grows = table.min.steps == [0; 5];
        let lines = lines.map(|(source, percent)| {
            let is_left_out = never_grows && matches!(source, Source::Synergy { .. });
            let of_the_minimum = if is_left_out { 0 } else { percent };
            (source, [of_min * of_the_minimum, of_max * percent])
        });
        let steps = Steps::of(lines.collect(), 100).raised([100; 2], percents, 100);
        let mut steps = table.count.whole_points(steps);
        if let Some(aura) = self.aura.clone() {
            steps = steps.raised([100; 2], vec![aura], 100);
        }
        Some(DamageSteps {
            kind: table.kind,
            frames: table.count.frames(),
            steps,
        })
    }

    /// The percents of the damage of the table that count: the points of each other skill of the
    /// class in the formula `formula`, none without a formula, after those of the skill itself, 100
    /// and what no other skill gives alone. The formulas of the game add up products of points, so
    /// the skill itself has 100.
    fn synergies(&self, formula: &str) -> Option<Vec<(Source, i64)>> {
        let own = |percent| {
            let source = Source::Skill {
                skill_id: self.skill_id,
                level: self.level.with_items,
            };
            (source, percent)
        };
        if formula.is_empty() {
            return Some(vec![own(100)]);
        }
        let Caster { skills, levels, .. } = self.caster;
        // the percent when the only points are those of the skills that `counts`
        let percent = |counts: &dyn Fn(&str) -> bool| {
            let points = |name: &str| {
                let level = character_level(skills, levels, name)?;
                Some(if counts(name) { level } else { NO_LEVEL })
            };
            self.evaluate(formula, &points)
        };
        let without_points = percent(&|_| false)?;
        let others = levels.class.iter().map(|other| {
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
        let others = others.collect::<Option<Vec<_>>>()?;
        let of_the_others: i64 = others.iter().map(|(_, percent)| percent).sum();
        let mut lines = vec![own(100 + percent(&|_| true)? - of_the_others)];
        lines.extend(others);
        Some(lines)
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::codec_tables::CodecTables;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::missiles::Missiles;
    use d2r_game_data::skill_formulas::FormulaLevel;
    use d2r_game_data::skills_and_classes::{SkillElement, SkillsAndClasses};
    use d2r_save::character::Character;
    use d2r_save::item::{Item, Mode};
    use d2r_test_tag::tag;

    use super::{Caster, SkillBonuses, joined};
    use crate::placement::attributes::{StatTotals, WeaponSet};
    use crate::statistics::auras::{AuraChoice, AuraOrigin};
    use crate::statistics::damage::{Damage, DamageKind, DamagePart, DamageSteps, in_whole_points};
    use crate::statistics::selected_skill::{SelectedSkill, character_selected_skill, level_of};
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

    /// The damages of the skill `skill_id` of `character`, `None` when it is not a spell.
    fn spell_of(
        kind: GameKind,
        character: &Character,
        choice: &AuraChoice,
        skill_id: i32,
    ) -> Option<Vec<Damage>> {
        match character_selected_skill(kind, character, WeaponSet::First, choice, skill_id) {
            Some(SelectedSkill::Spell(damages)) => Some(damages),
            _ => None,
        }
    }

    /// The damages of the spell `points[0]`, the same in both kinds of game, its own aura `aura`
    /// being active. The parts of each damage add up to it.
    fn with_aura(
        points: &[(&str, u8)],
        ring: &[(i32, i32, i32)],
        aura: Option<&str>,
    ) -> Option<Vec<Damage>> {
        let choice = AuraChoice {
            own: [aura.map(id); 2],
            ..AuraChoice::default()
        };
        let [expansion, warlock] = BOTH.map(|kind| {
            let character = character(points, ring);
            spell_of(kind, &character, &choice, id(points[0].0))
        });
        assert_eq!(expansion, warlock, "{points:?}");
        for damage in expansion.iter().flatten() {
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
        let damages = with_aura(points, ring, None).expect("a damage");
        let damages = damages.iter();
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
            Some(vec![Damage {
                kind: DamageKind::Fire,
                min: 443,
                max: 589,
                frames: None,
                detail: vec![
                    part(skill("Fire Bolt", 20), 45, 60),
                    // 320 % and 160 % of 11648–15488: 145.6 and 193.6, 72.8 and 96.8
                    part(synergy("Fire Ball", 20), 146, 194),
                    part(synergy("Meteor", 10), 73, 97),
                    // 10 % and 58 % of 67558–89830
                    part(Source::Percent, 26, 35),
                    part(skill("Fire Mastery", 5), 153, 203),
                ],
            }])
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

    /// The skills of the classes that have a synergy and a minimum that never grows: 1 point of
    /// lightning, always. A new one of another kind shows here.
    #[tag(unit)]
    #[test]
    fn the_skills_whose_minimum_never_grows_have_a_minimum_of_one_point_of_lightning() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let skills = SkillsAndClasses::game(kind);
            let ids = (0..8).flat_map(|class_id| skills.class_skill_ids(class_id));
            let mut names = Vec::new();
            for id in ids {
                let damage = &skills.skill_effects(id).expect("a skill").numbers.damage;
                let is_empty = damage.synergy.is_empty() || damage.min.first == 0;
                if is_empty || damage.min.steps != [0; 5] {
                    continue;
                }
                let name = skills.skill(id).expect("a skill").skill.as_str();
                assert_eq!(
                    damage.min.in_256ths(damage.hit_shift, 1),
                    Some(256),
                    "{name}"
                );
                assert_eq!(
                    skills.skill_element(id),
                    Some(SkillElement::Lightning),
                    "{name}"
                );
                names.push(name);
            }
            let expected = [
                "Power Strike",
                "Lightning Bolt",
                "Charged Strike",
                "Lightning Strike",
                "Lightning Fury",
                "Lightning",
                "Chain Lightning",
                "Holy Shock",
                "Shock Field",
                "Charged Bolt Sentry",
                "Claws of Thunder",
                "Lightning Sentry",
                "Death Sentry",
            ];
            assert_eq!(names, expected, "{kind:?}");
        }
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
            let damage = with_aura(points, ring, None).expect("a damage");
            assert_eq!(damage.len(), 1);
            assert_eq!(damage[0].kind, DamageKind::Poison);
            (damage[0].min, damage[0].max, damage[0].seconds())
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

    /// Blessed Hammer 20: 12 + 7 × 8 + 8 × 10 + 4 × 12 = 196, and 200. Vigor 20, 14 % per
    /// point: 280 %, 744.8 and 760. Concentration 10: 60 + 9 × 15 = 195 %, of which the hammer
    /// takes 4 eighths, 97 %: 744 × 1.97 = 1465.7 and 760 × 1.97 = 1497.2.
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
        let hammer = |aura| with_aura(&points, &[], Some(aura)).expect("a damage");
        let concentration = Source::Aura {
            skill_id: id("Concentration"),
            level: 10,
            origin: AuraOrigin::Own,
        };
        assert_eq!(
            hammer("Concentration"),
            [Damage {
                kind: DamageKind::Magic,
                min: 1465,
                max: 1497,
                frames: None,
                detail: vec![
                    part(skill("Blessed Hammer", 20), 196, 200),
                    part(synergy("Vigor", 20), 548, 560),
                    part(concentration, 721, 737),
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

    /// Blessed Hammer 20 and Vigor 20, 744.8 and 760. Concentration 11: 60 + 10 × 15 = 210 %, an
    /// even percent, whose half has nothing to round down: 105 %.
    #[tag(unit)]
    #[test]
    fn an_even_percent_of_concentration_raises_the_whole_points_of_blessed_hammer() {
        let points = [("Blessed Hammer", 20), ("Vigor", 20), ("Concentration", 11)];
        let hammer = with_aura(&points, &[], Some("Concentration")).expect("a damage");
        // 744 × 2.05 = 1525.2, when 744.8 × 2.05 = 1526.8
        assert_eq!((hammer[0].min, hammer[0].max), (1525, 1558));
    }

    #[tag(unit)]
    #[test]
    fn a_skill_without_a_level_or_with_another_calculation_has_no_value() {
        let sorceress = character(&[("Fire Bolt", 1)], &[]);
        let value = |character: &Character, skill_id| {
            let choice = AuraChoice::default();
            spell_of(GameKind::Warlock, character, &choice, skill_id)
        };
        assert!(value(&sorceress, id("Fire Bolt")).is_some());
        // no point, another class, unknown
        assert_eq!(value(&sorceress, id("Fire Ball")), None);
        assert_eq!(value(&sorceress, id("Bone Spear")), None);
        assert_eq!(value(&sorceress, -1), None);
        // an item names a skill that the tables do not have
        let unknown = character(&[("Fire Bolt", 1)], &[(NON_CLASS_SKILL, 400_000, 3)]);
        assert_eq!(value(&unknown, 400_000), None);
        // no calculation
        let teleport = character(&[("Teleport", 20)], &[]);
        assert_eq!(value(&teleport, id("Teleport")), None);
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
            let spell = spell_of(kind, &barbarian, &choice, fire_ball).expect("a damage");
            let detail = vec![part(skill("Fire Ball", 3), 19, 29)];
            assert_eq!(spell[0].detail, detail);
        }
    }

    /// The damage of a skill of level 2 whose table gives 10 fire damage and the synergy
    /// `synergy`, its caster having 3 points in the skill `Other`.
    fn with_synergy(synergy: &str) -> Option<Vec<Damage>> {
        of_the_table(10, synergy)
    }

    /// The same, the minimum of the table being `min`.
    fn of_the_table(min: i64, synergy: &str) -> Option<Vec<Damage>> {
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
        by_a_caster(&skills, |caster, level| caster.own_damages(1, level, false))
            .map(in_whole_points)
    }

    /// What `value` gives for a caster of the skills of `skills`, who has 2 points in the skill 1
    /// and 3 points in the skill 2, at the level of the first one.
    fn by_a_caster<T>(skills: &SkillsAndClasses, value: impl Fn(&Caster, FormulaLevel) -> T) -> T {
        let of_level = |skill_id, level| CharacterSkill {
            skill_id,
            level: SkillLevel {
                base: level,
                with_items: level,
                detail: Vec::new(),
            },
        };
        let levels = CharacterSkills {
            class: vec![of_level(1, 2), of_level(2, 3)],
            ..CharacterSkills::default()
        };
        let caster = Caster {
            skills,
            missiles: Missiles::game(GameKind::Warlock),
            tables: CodecTables::game(GameKind::Warlock),
            levels: &levels,
            items: &StatTotals::default(),
            bonuses: Vec::new(),
            is_mercenary: false,
        };
        let level = FormulaLevel {
            base: 2,
            with_items: 2,
        };
        value(&caster, level)
    }

    /// The damage per second of a skill of level 2 that leaves the missile `missile`, whose hits
    /// the screen multiplies by the formula `times` and divides by `divisor`.
    fn of_a_missile(missile: &str, times: &str, divisor: &str) -> Option<(i64, i64)> {
        let table = "skill\t*Id\tskilldesc\tcharclass\tEType\tParam1\n\
                     Abyss\t1\tnew\twar\tmag\t4\nMiasma Bolt\t2\t\twar\t\t\n\
                     Miasma Chains\t3\t\twar\t\t\n";
        let screen = format!(
            "skilldesc\tdescdam\tddam calc1\tddam calc2\tdescmissile1\n\
             new\t27\t{times}\t{divisor}\t{missile}\n"
        );
        let skills = SkillsAndClasses::parse(table, &screen, "");
        let damages = by_a_caster(&skills, |caster, level| caster.missile_per_second(1, level));
        damages.map(|[per_second, _]| per_second.steps.bounds().into())
    }

    /// `abyssalshattershards` deals 12–15 at level 2, without a synergy. The one of `meteorfire`
    /// names a skill that these tables do not have.
    #[tag(unit)]
    #[test]
    fn a_formula_of_the_screen_without_a_value_gives_no_damage_per_second() {
        let shards = |times, divisor| of_a_missile("abyssalshattershards", times, divisor);
        assert_eq!(shards("", ""), Some((12, 15)));
        assert_eq!(shards("par1", ""), Some((48, 60)));
        // 60 / 12 and 75 / 12
        let every_12_frames = "miss('abysscenter'.par1)";
        assert_eq!(shards("5", every_12_frames), Some((5, 6)));
        for left_out in ["0", "new", "miss('nothing'.par1)", "miss('abyss'.par0)"] {
            assert_eq!(shards("5", left_out), None, "{left_out}");
            assert_eq!(shards(left_out, ""), None, "{left_out}");
        }
        // no such missile, no missile, a synergy that is not evaluated
        assert_eq!(of_a_missile("nothing", "", ""), None);
        assert_eq!(of_a_missile("", "", ""), None);
        assert_eq!(of_a_missile("meteorfire", "", ""), None);
    }

    #[tag(unit)]
    #[test]
    fn a_synergy_that_is_not_evaluated_gives_no_value_rather_than_a_wrong_one() {
        for left_out in ["new1", "skill('Nobody'.blvl)*10"] {
            assert_eq!(with_synergy(left_out), None, "{left_out}");
        }
        let detail = |synergy| with_synergy(synergy).expect("a damage").remove(0).detail;
        let new = |min| {
            let source = Source::Skill {
                skill_id: 1,
                level: 2,
            };
            part(source, min, min)
        };
        // the synergy does not raise the minimum, which never grows
        let source = Source::Synergy {
            skill_id: 2,
            points: 3,
        };
        let other = part(source, 0, 3);
        assert_eq!(detail("skill('Other'.blvl)*10"), [new(10), other]);
        // what no other skill gives alone comes from the skill itself: 100 % in all
        assert_eq!(
            detail("skill('Other'.blvl)*skill('New'.blvl)*10+40"),
            [new(20)]
        );
    }

    /// The synergies of the game share their percent exactly: nothing is left to the skill itself,
    /// for any skill of any class with 20 points in each skill.
    #[tag(unit)]
    #[test]
    fn the_other_skills_give_the_whole_percent_of_every_synergy_of_the_game() {
        let mut formulas = 0;
        for (kind, classes) in BOTH.into_iter().zip([7, 8]) {
            for class_id in 0..classes {
                let character = Character {
                    class_id,
                    level: 90,
                    skills: [20; 30],
                    ..Character::default()
                };
                let choice = AuraChoice::default();
                let bonuses = SkillBonuses::of(kind, &character, WeaponSet::First, &choice);
                let items = StatTotals::default();
                let caster = Caster::of(&bonuses, &items);
                for skill_id in SkillsAndClasses::game(kind).class_skill_ids(class_id) {
                    let level = level_of(&bonuses.levels, skill_id).expect("a skill with points");
                    let cast = caster.cast(skill_id, level).expect("a skill of the game");
                    let screen = bonuses.skills.skill_screen(skill_id);
                    let missile =
                        screen.and_then(|screen| bonuses.missiles.missile(&screen.missile));
                    let skill_use = bonuses.skills.skill_use(skill_id).expect("a skill");
                    let of_the_skill = [
                        &skill_use.own_damage.synergy,
                        &cast.effects.numbers.damage.synergy,
                    ];
                    let of_the_missile = missile.map(|missile| &missile.elemental.synergy);
                    for formula in of_the_skill.into_iter().chain(of_the_missile) {
                        let lines = cast.synergies(formula).expect("a synergy with a value");
                        formulas += usize::from(lines.len() > 1);
                        assert_eq!(lines[0].1, 100, "{skill_id}: {formula}");
                    }
                }
            }
        }
        assert!(formulas > 150, "{formulas}");
    }

    #[tag(unit)]
    #[test]
    fn a_damage_whose_minimum_is_zero_is_a_damage() {
        let damages = of_the_table(0, "").expect("a damage");
        let bounds: Vec<(i64, i64)> = damages.iter().map(|fire| (fire.min, fire.max)).collect();
        assert_eq!(bounds, [(0, 10)]);
    }

    /// The percent of the items raises both damages: it keeps one line.
    #[tag(unit)]
    #[test]
    fn a_source_of_the_weapon_and_of_the_skill_has_one_line() {
        let fire = |lines| DamageSteps::of(DamageKind::Fire, lines, 1);
        let weapon = fire(vec![(Source::Base, 5, 10), (Source::Percent, 1, 1)]);
        let arrow = skill("Fire Arrow", 1);
        let own = fire(vec![(arrow.clone(), 4, 8), (Source::Percent, 0, 1)]);
        let detail = vec![
            part(Source::Base, 5, 10),
            part(Source::Percent, 1, 2),
            part(arrow, 4, 8),
        ];
        let both = joined(vec![weapon], &[own]).expect("a damage of fire");
        let expected = Damage {
            kind: DamageKind::Fire,
            min: 10,
            max: 20,
            frames: None,
            detail,
        };
        assert_eq!(in_whole_points(both), [expected]);
    }
}
