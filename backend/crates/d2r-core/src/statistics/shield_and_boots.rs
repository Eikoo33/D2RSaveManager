//! Attack rating and damages of a selected skill that hits with the shield (Smite) or with a kick
//! (Dragon Talon, Dragon Flight, Dragon Tail), not with the weapon. The shield or the boots take
//! the place of the weapon in the calculation of the physical damage: their base damage, and the
//! percents that strength and dexterity give with them, are in `armor.txt`. The strength and the
//! dexterity give a base damage to a kick too.
//!
//! Two captures of the game give the rules of the kicks. Two captures show that the flat damage of
//! the items does not count for Smite. The other rules are deduced from the tables and from a public
//! guide to the files of the game: they are to check in the game.

use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::skill_formulas::{FormulaLevel, evaluate};
use d2r_game_data::skills_and_classes::SkillsAndClasses;
use d2r_save::character::Character;

use super::attack::character_rating;
use super::auras::{AuraChoice, character_level};
use super::damage::{
    Damage, DamageKind, DamageSteps, Weapon, hands, held_weapons, in_whole_points, kick_damage,
    shield_damage,
};
use super::selected_skill::{SelectedSkill, SkillHit, SkillHits, level_of};
use super::skill_bonuses::SkillBonuses;
use super::spell_damage::{Caster, joined};
use super::timed_skills::HOLY_SHIELD;
use super::with_skills::ValueWithSkills;
use super::{Bonuses, Source};
use crate::placement::attributes::{
    DetailedTotals, StatTotals, WeaponSet, character_counted_items, character_totals,
    character_totals_without_weapons,
};

/// The number of `descdam` whose calculation is the damage of the shield: that of Smite.
pub(super) const SMITE: u32 = 10;
/// The number of `descdam` whose calculation is the damage of a kick: that of Dragon Talon and of
/// Dragon Flight.
pub(super) const KICK: u32 = 15;
/// The same, the percent of the skill being a damage of fire: that of Dragon Tail.
pub(super) const FIRE_KICK: u32 = 16;

/// The formula of the percent of each calculation, as the guide gives it: the third and the fourth
/// parameter for Smite, the first and the second one for a kick, `calc1` for Dragon Tail.
const SMITE_PERCENT: &str = "ln34";
const KICK_PERCENT: &str = "ln12";
const FIRE_KICK_PERCENT: &str = "clc1";

/// The type of the shields (`itemtypes.txt`).
const SHIELD: &str = "shld";
/// The slot of the boots.
const FEET: u8 = 9;

/// The physical damages that a weapon can give besides its enhanced damage (`itemstatcost.txt`).
const DAMAGES_OF_A_WEAPON: [&str; 4] = [
    "mindamage",
    "maxdamage",
    "item_maxdamage_perlevel",
    "item_normaldamage",
];

/// The attack rating and the damages of `character` with the skill `skill_id` selected, whose
/// calculation is one of [`SMITE`], [`KICK`] and [`FIRE_KICK`]. `None` for a skill that the
/// character does not have.
///
/// A kick has one value, whatever the weapons. The statistics of the weapons in hand that act on
/// their hits do not count, nor do their masteries, but for the percent of attack rating of one
/// weapon. The charges are not counted. The damage of Holy
/// Shield counts for Smite when `choice` makes it active.
pub(super) fn character_strike(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
    skill_id: i32,
) -> Option<SelectedSkill> {
    let bonuses = SkillBonuses::of(kind, character, weapon_set, choice);
    let calculation = bonuses.skills.skill_screen(skill_id)?.damage?;
    let level = level_of(&bonuses.levels, skill_id)?;
    let numbers = &bonuses.skills.skill_effects(skill_id)?.numbers;
    let value = |formula: &str| evaluate(formula, numbers, level, &|_| None);
    let weapons = held_weapons(kind, character, weapon_set).into_iter();
    let weapons: Vec<usize> = weapons.flatten().map(|weapon| weapon.index).collect();
    let strike = Strike {
        kind,
        character,
        weapon_set,
        totals: character_totals_without_weapons(kind, character, weapon_set, &weapons),
        weapons,
        source: Source::Skill {
            skill_id,
            level: level.with_items,
        },
        bonuses,
    };
    let hit = match calculation {
        SMITE => match strike.smite(value(SMITE_PERCENT)?) {
            None => return Some(SelectedSkill::OtherWeaponNeeded),
            Some(smite) => smite,
        },
        FIRE_KICK => strike.kick(value("toht")?, 0, Some(value(FIRE_KICK_PERCENT)?)),
        _ => strike.kick(value("toht")?, value(KICK_PERCENT)?, None),
    };
    Some(SelectedSkill::Hits(SkillHits {
        weapons: vec![hit],
        ..SkillHits::default()
    }))
}

/// A character that hits with its shield or with a kick.
struct Strike<'a> {
    kind: GameKind,
    character: &'a Character,
    weapon_set: WeaponSet,
    /// What its skills and the auras switched on give.
    bonuses: SkillBonuses,
    /// What its items give, but for the statistics of its weapons that act on their hits.
    totals: DetailedTotals,
    /// The indexes of its weapons in hand, that of the right hand first.
    weapons: Vec<usize>,
    /// The skill selected.
    source: Source,
}

impl Strike<'_> {
    /// The hit of Smite, that adds `percent` % to the damage, with Holy Shield when it is active;
    /// `None` without a shield that counts.
    ///
    /// It has no damage with a weapon that gives a physical damage besides its enhanced damage:
    /// whether this damage counts is not known.
    fn smite(self, percent: i64) -> Option<SkillHit> {
        let shield = self.striker(&hands(self.weapon_set))?;
        let items = character_totals(self.kind, self.character, self.weapon_set);
        let is_known = DAMAGES_OF_A_WEAPON.iter().all(|name| {
            let id = stat_id(self.bonuses.tables, name);
            items.get(id) == self.totals.total.get(id)
        });
        let holy_shield = holy_shield_damage(&self.bonuses, &self.totals.total);
        let damage = is_known.then(|| self.physical(&shield, percent, holy_shield));
        Some(SkillHit {
            index: Some(shield.hit.index),
            attack_rating: None,
            damage: damage.flatten().map(|damage| vec![damage]),
        })
    }

    /// The hit of a kick, that adds `rating` % to the attack rating, `percent` % to the damage and
    /// `fire` % of it as fire. It has no damage with ethereal boots: whether they deal more is not
    /// known.
    fn kick(mut self, rating: i64, percent: i64, fire: Option<i64>) -> SkillHit {
        let attack_rating = self.kick_rating(rating);
        add_kick_damage(self.bonuses.tables, &mut self.totals);
        let boots = self.striker(&[FEET]);
        let is_known = boots.as_ref().is_none_or(|boots| !boots.ethereal);
        let boots = boots.map(|boots| boots.hit);
        let damages = is_known.then(|| self.kick_damages(boots.as_ref(), percent, fire));
        SkillHit {
            index: boots.map(|boots| boots.index),
            attack_rating: Some(attack_rating),
            damage: damages.flatten().map(in_whole_points),
        }
    }

    /// The damages of a kick with `boots`, that the skill raises by `percent` %. The elemental
    /// damages of the items, of the auras and of the active skills count for a kick that adds
    /// `fire` % of its physical damage as fire, and no percent raises this fire.
    fn kick_damages(
        &self,
        boots: Option<&Weapon>,
        percent: i64,
        fire: Option<i64>,
    ) -> Option<Vec<DamageSteps>> {
        let mut raises = self.bonuses.without_weapon();
        raises.push(self.of_the_skill("damagepercent", percent));
        let mut damages = kick_damage(self.kind, self.character, boots, &self.totals, &raises);
        let is_physical = |damage: &DamageSteps| damage.kind == DamageKind::Physical;
        let Some(share) = fire else {
            damages.retain(is_physical);
            return Some(damages);
        };
        let kick = damages.iter().find(|damage| is_physical(damage));
        let fire = kick.map(|kick| {
            let [min, max] = kick.steps.bounds();
            let line = (self.source.clone(), min * share, max * share);
            DamageSteps::of(DamageKind::Fire, vec![line], 100)
        });
        joined(damages, fire.filter(|fire| !fire.is_empty()).as_slice())
    }

    /// The shield or the boots that it can use on one of `slots`.
    fn striker(&self, slots: &[u8]) -> Option<Striker> {
        let tables = self.bonuses.tables;
        let counted = character_counted_items(self.kind, self.character, self.weapon_set);
        let mut worn = counted
            .iter()
            .filter(|(_, item)| slots.contains(&item.body_location));
        worn.find_map(|&(index, item)| {
            let base = tables.item(&item.code)?;
            let hits = item.body_location == FEET || tables.is_type(&base.type_code, SHIELD);
            hits.then(|| Striker {
                hit: Weapon::shield_or_boots(index, base),
                ethereal: item.flags.is_ethereal(),
            })
        })
    }

    /// The statistic `name` of value `percent`, that the skill gives.
    fn of_the_skill(&self, name: &str, percent: i64) -> (Source, StatTotals) {
        let stat = (stat_id(self.bonuses.tables, name), percent);
        (self.source.clone(), std::iter::once(stat).collect())
    }

    /// The attack rating of a kick, that the skill raises by `percent` %. The percent of one weapon
    /// in hand counts too: that of the right hand, or of the left hand when the right one holds no
    /// weapon.
    fn kick_rating(&self, percent: i64) -> ValueWithSkills {
        let mut raises = self.bonuses.without_weapon();
        raises.push(self.of_the_skill("item_tohit_percent", percent));
        let others = self.weapons.get(1..).unwrap_or_default();
        let with_a_weapon =
            character_totals_without_weapons(self.kind, self.character, self.weapon_set, others);
        let percent = stat_id(self.bonuses.tables, "item_tohit_percent");
        let mut totals = self.totals.clone();
        let of_the_items = with_a_weapon.total.get(percent);
        totals.total.set((percent, 0), of_the_items);
        let bonuses = Bonuses::from(totals).and_skills(&raises);
        ValueWithSkills::of(character_rating(self.kind, self.character, &bonuses).detail)
    }

    /// The physical damage of `striker`, that the skill raises by `percent` %, with the flat damage
    /// of the skill `other`. The flat damage of the items and the elemental damages do not count.
    /// `None` with an ethereal item, since it is not known whether it deals more damage, and with
    /// one that has no damage.
    fn physical(
        &self,
        striker: &Striker,
        percent: i64,
        other: Option<(Source, StatTotals)>,
    ) -> Option<Damage> {
        let mut raises = self.bonuses.without_weapon();
        raises.extend(other);
        raises.push(self.of_the_skill("damagepercent", percent));
        let hit = (!striker.ethereal).then_some(&striker.hit)?;
        let damage = shield_damage(self.kind, self.character, hit, &self.totals, &raises);
        (!damage.is_empty()).then(|| Damage::from(damage))
    }
}

/// The identifier of the statistic `name` in `tables`.
fn stat_id(tables: &CodecTables, name: &str) -> i32 {
    tables.stat_id(name).expect("a stat of the game")
}

/// The shield or the boots that hit.
struct Striker {
    /// What hits, in the place of a weapon.
    hit: Weapon,
    /// Whether it is ethereal: whether its damage is then higher is not known.
    ethereal: bool,
}

/// The damage that Holy Shield adds to that of the shield, for a character of skills `bonuses`
/// whose items give `items`. It is a flat damage, that the percents raise.
/// It counts at its own level, that of the weapon set that gives it; `None` when it is not active.
fn holy_shield_damage(bonuses: &SkillBonuses, items: &StatTotals) -> Option<(Source, StatTotals)> {
    let skill_id = bonuses.skills.skill_named(HOLY_SHIELD)?.id;
    let with_items = bonuses
        .active()
        .iter()
        .find_map(|(source, _)| match source {
            Source::Skill {
                skill_id: active,
                level,
            } if *active == skill_id => Some(*level),
            _ => None,
        })?;
    // the points are the same with both weapon sets
    let level = FormulaLevel {
        with_items,
        ..character_level(bonuses.skills, &bonuses.levels, HOLY_SHIELD)?
    };
    let damages = Caster::of(bonuses, items).own_damages(skill_id, level, false)?;
    let [min, max] = damages.first()?.steps.bounds();
    let id = |name: &str| stat_id(bonuses.tables, name);
    let flat = [(id("mindamage"), min), (id("maxdamage"), max)];
    let source = Source::Skill {
        skill_id,
        level: level.with_items,
    };
    Some((source, flat.into_iter().collect()))
}

/// Whether an active Holy Shield changes the values of the skill `skill_id`: the skill is Smite.
pub fn holy_shield_changes(kind: GameKind, skill_id: i32) -> bool {
    let screen = SkillsAndClasses::game(kind).skill_screen(skill_id);
    screen.is_some_and(|screen| screen.damage == Some(SMITE))
}

/// Adds the kick damage of each source of `totals` ("+N Kick Damage") to its flat damage. No item
/// of the game gives it.
fn add_kick_damage(tables: &CodecTables, totals: &mut DetailedTotals) {
    let id = |name: &str| stat_id(tables, name);
    for source in &mut totals.sources {
        let kick = source.totals.get(id("item_kickdamage"));
        let flat = [(id("mindamage"), kick), (id("maxdamage"), kick)];
        source.totals.add(&flat.into_iter().collect());
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::skills_and_classes::SkillsAndClasses;
    use d2r_save::character::Character;
    use d2r_save::item::{FLAG_ETHEREAL, Item, ItemFlags, Mode};
    use d2r_test_tag::tag;

    use super::holy_shield_changes;
    use crate::placement::attributes::WeaponSet;
    use crate::statistics::auras::{AuraChoice, AuraOrigin};
    use crate::statistics::damage::{Damage, DamageKind};
    use crate::statistics::selected_skill::{
        SelectedSkill, SkillHit, SkillHits, character_selected_skill,
    };
    use crate::statistics::{Contribution, Source};

    /// Classes (`Character.class_id`).
    const NECROMANCER: u8 = 2;
    const PALADIN: u8 = 3;
    const ASSASSIN: u8 = 6;

    /// Slots of the equipment.
    const RIGHT: u8 = 4;
    const LEFT: u8 = 5;
    const RING: u8 = 6;
    const FEET: u8 = 9;

    /// Identifiers of statistics (`itemstatcost.txt`): `dexterity`, `item_maxdamage_percent`,
    /// `item_mindamage_percent`, `mindamage`, `maxdamage`, `firemindam`, `firemaxdam`,
    /// `item_normaldamage`, `item_tohit_percent`, `item_kickdamage`,
    /// `item_maxdamage_perlevel`, `tohit`, `lightmindam`, `lightmaxdam`, `coldmindam`,
    /// `coldmaxdam`, `passive_fire_mastery`, `passive_ltng_mastery`,
    /// `passive_cold_mastery`, `poisonmindam`, `poisonmaxdam`, `poisonlength` and
    /// `item_nonclassskill`.
    const DEXTERITY: i32 = 2;
    const MAX_PERCENT: i32 = 17;
    const MIN_PERCENT: i32 = 18;
    const MIN_DAMAGE: i32 = 21;
    const MAX_DAMAGE: i32 = 22;
    const FIRE_MIN: i32 = 48;
    const FIRE_MAX: i32 = 49;
    const NORMAL_DAMAGE: i32 = 111;
    const ATTACK_RATING_PERCENT: i32 = 119;
    const KICK_DAMAGE: i32 = 137;
    const MAX_DAMAGE_PER_LEVEL: i32 = 218;
    const ATTACK_RATING: i32 = 19;
    const LIGHTNING_MIN: i32 = 50;
    const LIGHTNING_MAX: i32 = 51;
    const COLD_MIN: i32 = 54;
    const COLD_MAX: i32 = 55;
    const FIRE_SKILL_DAMAGE: i32 = 329;
    const LIGHTNING_SKILL_DAMAGE: i32 = 330;
    const COLD_SKILL_DAMAGE: i32 = 331;
    const POISON_MIN: i32 = 57;
    const POISON_MAX: i32 = 58;
    const POISON_LENGTH: i32 = 59;
    const ANY_CLASS_SKILL: i32 = 97;

    /// Item of base `code` on the slot `slot`, with `stats`: identifier and value.
    fn worn(code: &str, slot: u8, stats: &[(i32, i32)]) -> Item {
        let stats = stats.iter();
        Item {
            code: code.to_owned(),
            stats: stats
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

    /// Gilded Shield (20–28), that each point of strength raises by 1 %.
    fn shield() -> Item {
        worn("pa9", LEFT, &[])
    }

    /// Battle Boots (37–64), that each point of strength raises by 1.2 %.
    fn boots() -> Item {
        worn("xtb", FEET, &[])
    }

    /// The identifier of the skill `name`.
    fn id(name: &str) -> i32 {
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        skills.skill_named(name).expect(name).id
    }

    /// A character of class `class_id`, of level 90, of 100 strength and 100 dexterity, with the
    /// points `points` in its skills, that wears `items`.
    fn character(class_id: u8, points: &[(&str, u8)], items: Vec<Item>) -> Character {
        let ids = SkillsAndClasses::game(GameKind::Warlock).class_skill_ids(class_id);
        let points: Vec<(i32, u8)> = points.iter().map(|&(name, n)| (id(name), n)).collect();
        let points_of = |skill: i32| points.iter().find(|&&(id, _)| id == skill);
        Character {
            class_id,
            level: 90,
            strength: 100,
            dexterity: 100,
            skills: std::array::from_fn(|index| points_of(ids[index]).map_or(0, |&(_, n)| n)),
            items,
            ..Character::default()
        }
    }

    /// What the skill `name` gives to `character` with the auras and the active skills of `choice`,
    /// the same in both kinds of game.
    fn selected(character: &Character, choice: &AuraChoice, name: &str) -> Option<SelectedSkill> {
        let set = WeaponSet::First;
        let of_a_kind = |kind| character_selected_skill(kind, character, set, choice, id(name));
        let values = of_a_kind(GameKind::Warlock);
        assert_eq!(of_a_kind(GameKind::Expansion), values, "{name}");
        values
    }

    /// The hits of `selected`, `None` for another value.
    fn hits_of(selected: Option<SelectedSkill>) -> Option<SkillHits> {
        match selected {
            Some(SelectedSkill::Hits(hits)) => Some(hits),
            _ => None,
        }
    }

    /// The only hit of the skill `name` of `character` with the auras of `choice`. The parts of
    /// each damage add up to it.
    fn hit_with(character: &Character, choice: &AuraChoice, name: &str) -> SkillHit {
        let mut hits = hits_of(selected(character, choice, name)).expect("a skill that hits");
        assert_eq!((hits.weapons.len(), hits.converted), (1, None));
        assert_eq!(hits.own_damage, None);
        let hit = hits.weapons.remove(0);
        for damage in hit.damage.iter().flatten() {
            let parts = damage.detail.iter();
            let sums = parts.fold((0, 0), |(min, max), part| (min + part.min, max + part.max));
            assert_eq!(sums, (damage.min, damage.max), "{name} {:?}", damage.kind);
        }
        hit
    }

    fn hit(character: &Character, name: &str) -> SkillHit {
        hit_with(character, &AuraChoice::default(), name)
    }

    /// The kind of each damage, its minimum and its maximum.
    fn bounds(hit: &SkillHit) -> Option<Vec<(DamageKind, i64, i64)>> {
        let bounds = |damage: &Damage| (damage.kind, damage.min, damage.max);
        let damages = hit.damage.as_ref()?;
        Some(damages.iter().map(bounds).collect())
    }

    /// A physical damage alone.
    fn physical(min: i64, max: i64) -> Option<Vec<(DamageKind, i64, i64)>> {
        Some(vec![(DamageKind::Physical, min, max)])
    }

    /// What `source` gives to the damage `kind` of `hit`.
    fn part(hit: &SkillHit, kind: DamageKind, source: &Source) -> Option<(i64, i64)> {
        let mut damages = hit.damage.iter().flatten();
        let damage = damages.find(|damage| damage.kind == kind)?;
        let line = damage.detail.iter().find(|part| part.source == *source)?;
        Some((line.min, line.max))
    }

    /// Smite of level 5: 15 + 4 × 15 = 75 %. The strength gives 100 %.
    #[tag(unit)]
    #[test]
    fn smite_hits_with_the_shield_and_shows_no_attack_rating() {
        let axe = worn("hax", RIGHT, &[]);
        let paladin = character(PALADIN, &[("Smite", 5)], vec![axe, shield()]);
        let smite = hit(&paladin, "Smite");
        assert_eq!((smite.index, &smite.attack_rating), (Some(1), &None));
        // 20–28 × 275 %
        assert_eq!(bounds(&smite), physical(55, 77));
        let of = |source| part(&smite, DamageKind::Physical, &source);
        assert_eq!(of(Source::Item { index: 1 }), Some((20, 28)));
        assert_eq!(of(Source::Strength), Some((20, 28)));
        let skill_id = id("Smite");
        assert_eq!(of(Source::Skill { skill_id, level: 5 }), Some((15, 21)));
    }

    /// Holy Shield of level 3: 3 + 2 × 2 and 6 + 2 × 2.
    #[tag(unit)]
    #[test]
    fn holy_shield_adds_its_damage_to_that_of_the_shield_before_the_percents() {
        let points = [("Smite", 5), ("Holy Shield", 3)];
        let paladin = character(PALADIN, &points, vec![shield()]);
        // not active: 20–28 × 275 %
        assert_eq!(bounds(&hit(&paladin, "Smite")), physical(55, 77));
        let active = AuraChoice {
            timed: [id("Holy Shield").into()].into(),
            ..AuraChoice::default()
        };
        let smite_with = hit_with(&paladin, &active, "Smite");
        // (20–28 + 7–10) × 275 %
        assert_eq!(bounds(&smite_with), physical(74, 104));
        let source = Source::Skill {
            skill_id: id("Holy Shield"),
            level: 3,
        };
        let of_holy_shield = part(&smite_with, DamageKind::Physical, &source);
        assert_eq!(of_holy_shield, Some((7, 10)));
        // a Paladin who does not have it
        let without = character(PALADIN, &points[..1], vec![shield()]);
        let without = hit_with(&without, &active, "Smite");
        assert_eq!(bounds(&without), physical(55, 77));
    }

    /// A capture of the game: 3–15 for Smite of level 4 with a Tower Shield (1–5) and 159 strength.
    /// The charm gives 2 of maximum damage. The game shows the same damage without it.
    #[tag(unit)]
    #[test]
    fn the_flat_damage_of_the_items_does_not_count_for_smite() {
        let charm = |stats: &[(i32, i32)]| Item {
            mode: Mode::Stored,
            page: Some(0),
            ..worn("cm3", 0, stats)
        };
        let with = |item: Item, skill| {
            let shield = worn("tow", LEFT, &[]);
            let paladin = Character {
                level: 83,
                strength: 159,
                ..character(PALADIN, &[("Smite", 4)], vec![shield, item])
            };
            bounds(&hit(&paladin, skill))
        };
        // 1–5 × (100 + 159 + 60) %
        assert_eq!(with(charm(&[]), "Smite"), physical(3, 15));
        let flat = [(MAX_DAMAGE, 2)];
        assert_eq!(with(charm(&flat), "Smite"), physical(3, 15));
        // the charm counts for the bare hands: 1–2, then 1–4, × 259 %
        assert_eq!(with(charm(&[]), "Attack"), physical(2, 5));
        assert_eq!(with(charm(&flat), "Attack"), physical(2, 10));
    }

    /// A capture of the game: Holy Shield of level 9 gives 20–23, and Smite of level 4 shows 66–89 with
    /// a Tower Shield (1–5) and 159 strength.
    #[tag(unit)]
    #[test]
    fn the_percents_of_smite_raise_the_damage_of_holy_shield() {
        let points = [("Smite", 4), ("Holy Shield", 9)];
        let paladin = Character {
            strength: 159,
            ..character(PALADIN, &points, vec![worn("tow", LEFT, &[])])
        };
        let active = AuraChoice {
            timed: [id("Holy Shield").into()].into(),
            ..AuraChoice::default()
        };
        // (1–5 + 20–23) × (100 + 159 + 60) %
        let smite = hit_with(&paladin, &active, "Smite");
        assert_eq!(bounds(&smite), physical(66, 89));
    }

    #[tag(unit)]
    #[test]
    fn holy_shield_changes_smite_alone() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            assert!(holy_shield_changes(kind, id("Smite")));
            for name in ["Holy Shield", "Attack", "Dragon Talon"] {
                assert!(!holy_shield_changes(kind, id(name)), "{name}");
            }
            assert!(!holy_shield_changes(kind, -1));
        }
    }

    #[tag(unit)]
    #[test]
    fn the_percents_and_the_auras_count_for_smite_but_the_flat_damage_and_the_elements_do_not() {
        let smite = |item: Item| {
            let points = [("Smite", 5), ("Might", 1)];
            character(PALADIN, &points, vec![shield(), item])
        };
        let elements = [(FIRE_MIN, 10), (FIRE_MAX, 20)];
        let mut flat = [&[(MIN_DAMAGE, 3), (MAX_DAMAGE, 5)], &elements[..]].concat();
        // neither the flat damage of the items nor that per level: 20–28 × 275 %
        let per_level = (MAX_DAMAGE_PER_LEVEL, 8);
        for ring in [&flat[..], &[per_level]] {
            let with_ring = smite(worn("rin", RING, ring));
            assert_eq!(bounds(&hit(&with_ring, "Smite")), physical(55, 77));
        }
        // their normal damage counts after the percents
        let normal = smite(worn("rin", RING, &[(NORMAL_DAMAGE, 7)]));
        assert_eq!(bounds(&hit(&normal, "Smite")), physical(62, 84));
        // an item that gives a flat damage loses its percents
        flat.extend([(MIN_PERCENT, 50), (MAX_PERCENT, 50)]);
        let lost = smite(worn("rin", RING, &flat));
        assert_eq!(bounds(&hit(&lost, "Smite")), physical(55, 77));
        // 20–28 × (275 + 50) %
        let armour = smite(worn("qui", 3, &[(MIN_PERCENT, 50), (MAX_PERCENT, 50)]));
        assert_eq!(bounds(&hit(&armour, "Smite")), physical(65, 91));
        // that of the shield raises its base damage alone: 30–42 × 275 %
        let mut enhanced = smite(worn("rin", RING, &[]));
        enhanced.items[0] = worn("pa9", LEFT, &[(MIN_PERCENT, 50), (MAX_PERCENT, 50)]);
        assert_eq!(bounds(&hit(&enhanced, "Smite")), physical(82, 115));
        // 20–28 × (275 + 40) %
        let might = AuraChoice {
            own: [Some(id("Might")); 2],
            ..AuraChoice::default()
        };
        let with_aura = hit_with(&smite(worn("rin", RING, &[])), &might, "Smite");
        assert_eq!(bounds(&with_aura), physical(63, 88));
        let source = Source::Aura {
            skill_id: id("Might"),
            level: 1,
            origin: AuraOrigin::Own,
        };
        let line = part(&with_aura, DamageKind::Physical, &source);
        assert_eq!(line, Some((8, 11)));
    }

    #[tag(unit)]
    #[test]
    fn smite_asks_for_a_shield_that_counts() {
        let smite = |items| {
            let paladin = character(PALADIN, &[("Smite", 5)], items);
            selected(&paladin, &AuraChoice::default(), "Smite")
        };
        let needed = Some(SelectedSkill::OtherWeaponNeeded);
        // Aegis asks for 219 strength
        let too_heavy = worn("uow", LEFT, &[]);
        for items in [vec![], vec![worn("hax", RIGHT, &[])], vec![too_heavy]] {
            assert_eq!(smite(items), needed);
        }
        assert_eq!(hits_of(needed), None);
        let paladin = character(PALADIN, &[], vec![shield()]);
        assert_eq!(selected(&paladin, &AuraChoice::default(), "Smite"), None);
    }

    /// The enhanced damage of a weapon only raises the damage of this weapon. Whether its other
    /// damages count for Smite is not known.
    #[tag(unit)]
    #[test]
    fn smite_has_no_damage_with_a_weapon_that_adds_a_physical_damage() {
        let smite = |stats: &[(i32, i32)]| {
            let items = vec![worn("hax", RIGHT, stats), shield()];
            let smite = hit(&character(PALADIN, &[("Smite", 5)], items), "Smite");
            assert_eq!((smite.index, &smite.attack_rating), (Some(1), &None));
            bounds(&smite)
        };
        let percents = [(MIN_PERCENT, 100), (MAX_PERCENT, 100), (FIRE_MAX, 9)];
        assert_eq!(smite(&percents), physical(55, 77));
        for stat in [MIN_DAMAGE, MAX_DAMAGE, NORMAL_DAMAGE, MAX_DAMAGE_PER_LEVEL] {
            assert_eq!(smite(&[(stat, 8)]), None, "{stat}");
        }
    }

    /// Preserved Head (0–0), a shield of the Necromancer, whose ring gives Smite.
    #[tag(unit)]
    #[test]
    fn smite_has_no_damage_with_a_shield_without_one() {
        let mut ring = worn("rin", RING, &[(MAX_DAMAGE, 5)]);
        ring.stats.push(ItemStat {
            id: ANY_CLASS_SKILL,
            layer: id("Smite"),
            value: 3,
        });
        let necromancer = character(NECROMANCER, &[], vec![worn("ne1", LEFT, &[]), ring]);
        let smite = hit(&necromancer, "Smite");
        assert_eq!((smite.index, smite.damage), (Some(0), None));
    }

    /// Whether an ethereal shield or ethereal boots deal more damage is not known.
    #[tag(unit)]
    #[test]
    fn an_ethereal_shield_and_ethereal_boots_give_no_damage() {
        let ethereal = |item| Item {
            flags: ItemFlags::new(FLAG_ETHEREAL),
            ..item
        };
        let paladin = character(PALADIN, &[("Smite", 5)], vec![ethereal(shield())]);
        let smite = hit(&paladin, "Smite");
        assert_eq!((smite.index, smite.damage), (Some(0), None));
        let assassin = character(ASSASSIN, &[("Dragon Talon", 5)], vec![ethereal(boots())]);
        let talon = hit(&assassin, "Dragon Talon");
        assert_eq!((talon.index, &talon.damage), (Some(0), &None));
        assert_eq!(rating(&talon), Some(1248));
    }

    /// The attack rating of `hit`, whose lines add up to it.
    fn rating(hit: &SkillHit) -> Option<i64> {
        let rating = hit.attack_rating.as_ref()?;
        let sum: i64 = rating.detail.iter().map(|part| part.value).sum();
        assert_eq!(sum, rating.value);
        Some(rating.value)
    }

    /// The strength gives 120 % to the boots alone. The attributes give 180 / 4 and 180 / 3, 45–60.
    /// The attack rating of the Assassin is 480.
    #[tag(unit)]
    #[test]
    fn a_kick_has_the_damage_of_the_boots_and_that_of_the_attributes_with_their_percents() {
        let points = [("Dragon Talon", 5), ("Dragon Flight", 2)];
        let assassin = character(ASSASSIN, &points, vec![boots()]);
        // level 5: 5 + 4 × 7 = 33 %, and 20 + 4 × 35 = 160 %
        let talon = hit(&assassin, "Dragon Talon");
        assert_eq!((talon.index, rating(&talon)), (Some(0), Some(1248)));
        // 37–64 × 253 % = 93–161, and 45–60 × 133 % = 59–79
        assert_eq!(bounds(&talon), physical(152, 240));
        let of = |source| part(&talon, DamageKind::Physical, &source);
        assert_eq!(of(Source::Base), Some((45, 60)));
        assert_eq!(of(Source::Item { index: 0 }), Some((37, 64)));
        assert_eq!(of(Source::Strength), Some((44, 76)));
        let source = Source::Skill {
            skill_id: id("Dragon Talon"),
            level: 5,
        };
        // 82 and 124 × 33 %
        assert_eq!(of(source.clone()), Some((26, 40)));
        let lines = &talon.attack_rating.as_ref().expect("a rating").detail;
        let line = Contribution { source, value: 768 };
        assert!(lines.contains(&line), "{lines:?}");
        // level 2: 100 + 35 = 135 %, and 60 + 25 = 85 %
        let flight = hit(&assassin, "Dragon Flight");
        assert_eq!(rating(&flight), Some(888));
        // 37–64 × 355 % = 131–227, and 45–60 × 235 % = 105–141
        assert_eq!(bounds(&flight), physical(236, 368));
    }

    #[tag(unit)]
    #[test]
    fn a_kick_has_one_value_whatever_the_weapons_and_their_mastery() {
        let points = [("Dragon Talon", 5), ("Claw Mastery", 5)];
        let stats = [(MAX_DAMAGE, 50), (MIN_PERCENT, 100), (NORMAL_DAMAGE, 40)];
        let claws = [RIGHT, LEFT].map(|hand| worn("ktr", hand, &stats));
        let items = [&claws[..], &[boots()]].concat();
        let talon = hit(&character(ASSASSIN, &points, items), "Dragon Talon");
        assert_eq!((talon.index, rating(&talon)), (Some(2), Some(1248)));
        assert_eq!(bounds(&talon), physical(152, 240));
        // the dexterity of a weapon counts: 5 points of attack rating each
        let claw = worn("ktr", RIGHT, &[(DEXTERITY, 10)]);
        let talon = hit(
            &character(ASSASSIN, &points, vec![claw, boots()]),
            "Dragon Talon",
        );
        // 530 × 260 %
        assert_eq!(rating(&talon), Some(1378));
        // 190 / 4 and 190 / 3, 47–63 × 133 % = 62–83
        assert_eq!(bounds(&talon), physical(155, 244));
    }

    #[tag(unit)]
    #[test]
    fn the_percent_of_attack_rating_of_one_weapon_counts_for_a_kick() {
        let claw = |hand, percent| worn("ktr", hand, &[(ATTACK_RATING_PERCENT, percent)]);
        let ring = worn("rin", RING, &[(ATTACK_RATING_PERCENT, 10)]);
        for (weapons, expected) in [
            // that of the right hand: 480 × (100 + 160 + 10 + 30) %
            (vec![claw(RIGHT, 30), claw(LEFT, 50)], 1440),
            (vec![claw(LEFT, 50), claw(RIGHT, 30)], 1440),
            (vec![claw(RIGHT, 30)], 1440),
            // that of the left hand: 480 × 320 %
            (vec![claw(LEFT, 50)], 1536),
            (vec![], 1296),
        ] {
            let items = [&weapons[..], std::slice::from_ref(&ring)].concat();
            let assassin = character(ASSASSIN, &[("Dragon Talon", 5)], items);
            let talon = hit(&assassin, "Dragon Talon");
            assert_eq!(rating(&talon), Some(expected), "{weapons:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_kick_without_boots_that_count_has_the_damage_of_the_attributes() {
        // Myrmidon Greaves ask for 208 strength
        let too_heavy = worn("uhb", FEET, &[]);
        for items in [vec![], vec![shield()], vec![too_heavy]] {
            let assassin = character(ASSASSIN, &[("Dragon Talon", 5)], items);
            let talon = hit(&assassin, "Dragon Talon");
            // 45–60 × 133 %
            assert_eq!((talon.index, bounds(&talon)), (None, physical(59, 79)));
            assert_eq!(rating(&talon), Some(1248));
        }
        // the flat damage of the items has no percent of the strength: 10 × 133 % = 13
        let ring = worn("rin", RING, &[(MAX_DAMAGE, 10)]);
        let assassin = character(ASSASSIN, &[("Dragon Talon", 5)], vec![ring]);
        assert_eq!(bounds(&hit(&assassin, "Dragon Talon")), physical(59, 92));
    }

    #[tag(unit)]
    #[test]
    fn weak_attributes_give_a_kick_no_damage() {
        let kick = |strength, dexterity, name| {
            let weak = Character {
                strength,
                dexterity,
                ..character(ASSASSIN, &[("Dragon Talon", 1), ("Dragon Tail", 1)], vec![])
            };
            bounds(&hit(&weak, name))
        };
        for name in ["Dragon Talon", "Dragon Tail"] {
            for (strength, dexterity) in [(5, 5), (10, 10), (12, 10)] {
                assert_eq!(kick(strength, dexterity, name), Some(vec![]), "{name}");
            }
        }
        // 3 / 4 and 3 / 3. The fire, 50 % of it, is less than a point
        assert_eq!(kick(13, 10, "Dragon Tail"), physical(0, 1));
    }

    #[tag(unit)]
    #[test]
    fn the_percents_of_the_items_raise_the_damage_of_the_attributes_but_those_of_the_boots() {
        let percents = [(MIN_PERCENT, 50), (MAX_PERCENT, 50)];
        let talon = |items| {
            let assassin = character(ASSASSIN, &[("Dragon Talon", 5)], items);
            bounds(&hit(&assassin, "Dragon Talon"))
        };
        let armour = worn("qui", 3, &percents);
        // 37–64 × 303 % = 112–193, and 45–60 × 183 % = 82–109
        assert_eq!(talon(vec![boots(), armour]), physical(194, 302));
        // 55–96 × 253 % = 139–242, and 45–60 × 133 % = 59–79
        assert_eq!(
            talon(vec![worn("xtb", FEET, &percents)]),
            physical(198, 321)
        );
    }

    #[tag(unit)]
    #[test]
    fn the_kick_damage_of_the_items_is_raised_like_their_flat_damage() {
        let ring = worn("rin", RING, &[(KICK_DAMAGE, 10)]);
        let paladin_ring = ring.clone();
        let assassin = character(ASSASSIN, &[("Dragon Talon", 5)], vec![boots(), ring]);
        let talon = hit(&assassin, "Dragon Talon");
        // (37–64 + 10) × 253 % = 118–187, and 45–60 × 133 % = 59–79
        assert_eq!(bounds(&talon), physical(177, 266));
        let line = part(&talon, DamageKind::Physical, &Source::Item { index: 1 });
        assert_eq!(line, Some((10, 10)));
        // not for the shield
        let paladin = character(PALADIN, &[("Smite", 5)], vec![shield(), paladin_ring]);
        assert_eq!(bounds(&hit(&paladin, "Smite")), physical(55, 77));
    }

    /// Dragon Tail of level 3: 50 + 2 × 20 = 90 %, and 20 + 2 × 15 = 50 % of attack rating.
    #[tag(unit)]
    #[test]
    fn dragon_tail_adds_a_part_of_its_kick_as_fire() {
        let tail = |ring: &[(i32, i32)]| {
            let items = vec![boots(), worn("rin", RING, ring)];
            let assassin = character(ASSASSIN, &[("Dragon Tail", 3)], items);
            hit(&assassin, "Dragon Tail")
        };
        // 37–64 × 220 % = 81–140, and 45–60
        let kick = (DamageKind::Physical, 126, 200);
        let plain = tail(&[]);
        assert_eq!(rating(&plain), Some(720));
        // 126–200 × 90 %
        let fire = (DamageKind::Fire, 113, 180);
        assert_eq!(bounds(&plain), Some(vec![kick, fire]));
        // the percent of the items only raises their own fire: 10–20 × 150 %
        let raised = tail(&[(FIRE_SKILL_DAMAGE, 50), (FIRE_MIN, 10), (FIRE_MAX, 20)]);
        let fire = (DamageKind::Fire, 128, 210);
        assert_eq!(bounds(&raised), Some(vec![kick, fire]));
        let of = |source| part(&raised, DamageKind::Fire, &source);
        let skill_id = id("Dragon Tail");
        assert_eq!(of(Source::Skill { skill_id, level: 3 }), Some((113, 180)));
        assert_eq!(of(Source::Item { index: 1 }), Some((10, 20)));
        assert_eq!(of(Source::Percent), Some((5, 10)));
    }

    /// 100 / 256 of poison per frame over 75 frames, and 10–20 of fire.
    #[tag(unit)]
    #[test]
    fn the_elements_of_the_items_count_for_dragon_tail_alone_but_those_of_a_weapon() {
        let stats = [
            (POISON_MIN, 100),
            (POISON_MAX, 100),
            (POISON_LENGTH, 75),
            (FIRE_MIN, 10),
            (FIRE_MAX, 20),
        ];
        let points = [
            ("Dragon Talon", 5),
            ("Dragon Flight", 2),
            ("Dragon Tail", 3),
        ];
        // 45–60, and 45–60 × 90 % = 40–54
        let kick = (DamageKind::Physical, 45, 60);
        let with_a_claw = character(ASSASSIN, &points, vec![worn("ktr", RIGHT, &stats)]);
        let fire = (DamageKind::Fire, 40, 54);
        let tail = hit(&with_a_claw, "Dragon Tail");
        assert_eq!(bounds(&tail), Some(vec![kick, fire]));
        let with_a_ring = character(ASSASSIN, &points, vec![worn("rin", RING, &stats)]);
        let fire = (DamageKind::Fire, 50, 74);
        let poison = (DamageKind::Poison, 29, 29);
        let tail = hit(&with_a_ring, "Dragon Tail");
        assert_eq!(bounds(&tail), Some(vec![kick, fire, poison]));
        // 45–60 × 133 %, and 45–60 × 235 %
        assert_eq!(bounds(&hit(&with_a_ring, "Dragon Talon")), physical(59, 79));
        assert_eq!(
            bounds(&hit(&with_a_ring, "Dragon Flight")),
            physical(105, 141)
        );
    }

    /// Might of level 1 gives 40 %, Holy Fire of level 1 a damage of fire.
    #[tag(unit)]
    #[test]
    fn the_auras_and_the_active_skills_count_for_a_kick() {
        let mut amulet = worn("amu", 2, &[]);
        amulet.stats = ["Dragon Talon", "Dragon Tail"]
            .map(|name| ItemStat {
                id: ANY_CLASS_SKILL,
                layer: id(name),
                value: 3,
            })
            .to_vec();
        let points = [("Might", 1), ("Holy Fire", 1)];
        let paladin = character(PALADIN, &points, vec![boots(), amulet]);
        let kick = |aura: &str, name: &str| {
            let choice = AuraChoice {
                own: [Some(id(aura)); 2],
                ..AuraChoice::default()
            };
            hit_with(&paladin, &choice, name)
        };
        // 37–64 × 260 % = 96–166, and 45–60 × 140 % = 63–84. Then 159–250 × 90 %
        let damages = [
            (DamageKind::Physical, 159, 250),
            (DamageKind::Fire, 143, 225),
        ];
        let tail = kick("Might", "Dragon Tail");
        assert_eq!(bounds(&tail), Some(damages.to_vec()));
        // 126–200 of kick give 113–180. Holy Fire adds 6–18 to the attacks
        let damages = [
            (DamageKind::Physical, 126, 200),
            (DamageKind::Fire, 119, 198),
        ];
        let tail = kick("Holy Fire", "Dragon Tail");
        assert_eq!(bounds(&tail), Some(damages.to_vec()));
        // level 3: 19 %. 37–64 × 239 % = 88–152, and 45–60 × 119 % = 53–71
        assert_eq!(
            bounds(&kick("Holy Fire", "Dragon Talon")),
            physical(141, 223)
        );
        // Venom, a skill with a duration
        let venom = AuraChoice {
            timed: [id("Venom").into()].into(),
            ..AuraChoice::default()
        };
        let points = [("Dragon Talon", 5), ("Dragon Tail", 3), ("Venom", 1)];
        let assassin = character(ASSASSIN, &points, vec![]);
        let tail = hit_with(&assassin, &venom, "Dragon Tail");
        let kinds: Vec<DamageKind> = tail.damage.iter().flatten().map(|it| it.kind).collect();
        let expected = [DamageKind::Physical, DamageKind::Fire, DamageKind::Poison];
        assert_eq!(kinds, expected);
        let talon = hit_with(&assassin, &venom, "Dragon Talon");
        assert_eq!(bounds(&talon), physical(59, 79));
    }

    /// The character of the captures of the game: 82 strength, 98 dexterity, an attack rating of
    /// 766, Heavy Boots (4–10) and two claws.
    fn assassin_of_the_captures(points: &[(&str, u8)]) -> Character {
        let percents = [
            (ATTACK_RATING_PERCENT, 20),
            (FIRE_SKILL_DAMAGE, 12),
            (COLD_SKILL_DAMAGE, 10),
        ];
        let [mut right, left] = [RIGHT, LEFT].map(|hand| worn("ktr", hand, &percents));
        right.stats.push(ItemStat {
            id: LIGHTNING_SKILL_DAMAGE,
            layer: 0,
            value: 29,
        });
        let ring = [
            (ATTACK_RATING, 296),
            (COLD_MIN, 15),
            (COLD_MAX, 45),
            (LIGHTNING_MIN, 2),
            (LIGHTNING_MAX, 18),
        ];
        let boots = worn("vbt", FEET, &[]);
        Character {
            level: 97,
            strength: 82,
            dexterity: 98,
            ..character(
                ASSASSIN,
                points,
                vec![right, left, boots, worn("rin", RING, &ring)],
            )
        }
    }

    /// A capture of the game: 5362 and 98–146. Dragon Talon of level 17 gives 580 % and 117 %.
    #[tag(unit)]
    #[test]
    fn dragon_talon_adds_the_damage_of_the_attributes_to_that_of_the_boots() {
        let talon = hit(
            &assassin_of_the_captures(&[("Dragon Talon", 17)]),
            "Dragon Talon",
        );
        // 766 × (100 + 580 + 20) %, the percent of one claw
        assert_eq!(rating(&talon), Some(5362));
        // 4–10 × (100 + 98 + 117) % = 12–31, and (82 + 98 − 20) / 4 and / 3, 40–53 × 217 % = 86–115
        assert_eq!(bounds(&talon), physical(98, 146));
        let base = part(&talon, DamageKind::Physical, &Source::Base);
        assert_eq!(base, Some((40, 53)));
        // the base is the first line, before the items
        let damages = talon.damage.expect("a damage");
        assert_eq!(damages[0].detail[0].source, Source::Base);
        assert_eq!(damages[0].detail[1].source, Source::Item { index: 2 });
    }

    /// A capture of the game: 2681 and 222–386. Dragon Tail of level 15 gives 230 % and 330 %.
    #[tag(unit)]
    #[test]
    fn dragon_tail_adds_its_fire_and_the_elements_of_the_items_to_its_kick() {
        let tail = hit(
            &assassin_of_the_captures(&[("Dragon Tail", 15)]),
            "Dragon Tail",
        );
        assert_eq!(rating(&tail), Some(2681));
        let damages = [
            // 7–19 of the boots and 40–53 of the attributes
            (DamageKind::Physical, 47, 72),
            // 47–72 × 330 %, without the 24 % of the claws
            (DamageKind::Fire, 155, 237),
            // 15–45 × 120 %, and 2–18 × 129 %
            (DamageKind::Cold, 18, 54),
            (DamageKind::Lightning, 2, 23),
        ];
        assert_eq!(bounds(&tail), Some(damages.to_vec()));
        let sum = |bound: fn(&(DamageKind, i64, i64)) -> i64| damages.iter().map(bound).sum();
        let shown: (i64, i64) = (sum(|it| it.1), sum(|it| it.2));
        assert_eq!(shown, (222, 386));
    }
}
