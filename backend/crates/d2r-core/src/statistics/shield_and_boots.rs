//! Attack rating and damages of a selected skill that hits with the shield (Smite) or with a kick
//! (Dragon Talon, Dragon Flight, Dragon Tail), not with the weapon. The shield or the boots take
//! the place of the weapon in the calculation of the physical damage: their base damage, and the
//! percents that strength and dexterity give with them, are in `armor.txt`.
//!
//! The rules are deduced from the tables and from a public guide to the files of the game: they
//! are to check in the game.

use d2r_save::character::Character;

use super::attack::character_rating;
use super::auras::AuraChoice;
use super::damage::{Damage, DamageKind, Weapon, hands, held_weapons, parts, sums, weapon_damage};
use super::selected_skill::{SelectedSkill, SkillHit, SkillHits, level_of};
use super::skill_bonuses::SkillBonuses;
use super::skills::{CharacterSkills, character_skills};
use super::spell_damage::Caster;
use super::with_skills::ValueWithSkills;
use super::{Bonuses, Source};
use crate::codec_tables::CodecTables;
use crate::game_mode::GameKind;
use crate::placement::attributes::{
    DetailedTotals, StatTotals, WeaponSet, character_counted_items, character_totals,
    character_totals_without_weapons,
};
use crate::skill_formulas::{FormulaLevel, evaluate};
use crate::skills_and_classes::SkillsAndClasses;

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

/// The skill whose damage is added to that of the shield (`skill` of `skills.txt`).
const HOLY_SHIELD: &str = "Holy Shield";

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
/// their hits do not count, nor do their masteries. The charges are not counted. The damage of Holy
/// Shield counts for Smite with `holy_shield`.
pub(super) fn character_strike(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
    skill_id: i32,
    holy_shield: bool,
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
        source: Source::Skill {
            skill_id,
            level: level.with_items,
        },
        bonuses,
    };
    let hit = match calculation {
        SMITE => match strike.smite(value(SMITE_PERCENT)?, holy_shield) {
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
    /// The skill selected.
    source: Source,
}

impl Strike<'_> {
    /// The hit of Smite, that adds `percent` % to the damage, with Holy Shield when it
    /// `is_shielded`; `None` without a shield that counts.
    ///
    /// It has no damage with a weapon that gives a physical damage besides its enhanced damage:
    /// whether this damage counts is not known.
    fn smite(self, percent: i64, is_shielded: bool) -> Option<SkillHit> {
        let shield = self.striker(&hands(self.weapon_set))?;
        let items = character_totals(self.kind, self.character, self.weapon_set);
        let is_known = DAMAGES_OF_A_WEAPON.iter().all(|name| {
            let id = stat_id(self.bonuses.tables, name);
            items.get(id) == self.totals.total.get(id)
        });
        let holy_shield = is_shielded
            .then(|| holy_shield(&self.bonuses, &self.totals.total))
            .flatten();
        let damage = is_known.then(|| self.physical(&shield, percent, holy_shield));
        Some(SkillHit {
            index: Some(shield.hit.index),
            attack_rating: None,
            damage: damage.flatten().map(|damage| vec![damage]),
        })
    }

    /// The hit of a kick, that adds `rating` % to the attack rating, `percent` % to the damage and
    /// `fire` % of it as fire. It has no damage without boots that count.
    fn kick(mut self, rating: i64, percent: i64, fire: Option<i64>) -> SkillHit {
        let attack_rating = self.attack_rating(rating);
        add_kick_damage(self.bonuses.tables, &mut self.totals);
        let boots = self.striker(&[FEET]);
        let kick = boots
            .as_ref()
            .and_then(|boots| self.physical(boots, percent, None));
        SkillHit {
            index: boots.map(|boots| boots.hit.index),
            attack_rating: Some(attack_rating),
            damage: kick.map(|kick| {
                let fire = fire.map(|share| self.fire(&kick, share));
                std::iter::once(kick).chain(fire).collect()
            }),
        }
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

    /// The attack rating, that the skill raises by `percent` %.
    fn attack_rating(&self, percent: i64) -> ValueWithSkills {
        let mut raises = self.bonuses.without_weapon();
        raises.push(self.of_the_skill("item_tohit_percent", percent));
        let bonuses = Bonuses::from(self.totals.clone()).and_skills(&raises);
        ValueWithSkills::of(character_rating(self.kind, self.character, &bonuses).detail)
    }

    /// The physical damage of `striker`, that the skill raises by `percent` %, with the flat damage
    /// of the skill `other`. `None` with an ethereal item: whether it deals more damage is not
    /// known. The elemental damages of the items and of the auras do not count.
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
        let damages = weapon_damage(self.kind, self.character, Some(hit), &self.totals, &raises);
        let mut damages = damages.into_iter();
        damages.find(|damage| damage.kind == DamageKind::Physical)
    }

    /// The damage of fire that the skill adds to the physical damage `kick`: `share` % of it,
    /// raised by the sum of the percents of the fire, those of the items and of the skills, rounded
    /// down once.
    fn fire(&self, kick: &Damage, share: i64) -> Damage {
        let caster = Caster::of(&self.bonuses, &self.totals.total);
        let percents = caster.percents("passive_fire_mastery");
        let of = |percent: i64| {
            [kick.min, kick.max].map(|bound| (bound * share * percent).div_euclid(100 * 100))
        };
        let total: i64 = percents.iter().map(|(_, percent)| percent).sum();
        let [min, max] = of(100 + total);
        let lines = std::iter::once((self.source.clone(), 100)).chain(percents);
        let mut lines: Vec<(Source, i64, i64)> = lines
            .map(|(source, percent)| {
                let [min, max] = of(percent);
                (source, min, max)
            })
            .collect();
        let (lines_min, lines_max) = sums(&lines);
        lines.push((Source::Rounding, min - lines_min, max - lines_max));
        Damage {
            kind: DamageKind::Fire,
            min,
            max,
            seconds: None,
            detail: parts(lines),
        }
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
/// that has it, whose items give `items`. It is a flat damage, that the percents raise like that of
/// the items.
fn holy_shield(bonuses: &SkillBonuses, items: &StatTotals) -> Option<(Source, StatTotals)> {
    let (skill_id, level) = holy_shield_level(bonuses.skills, &bonuses.levels)?;
    let damages = Caster::of(bonuses, items).own_damages(skill_id, level, false)?;
    let damage = damages.first()?;
    let id = |name: &str| stat_id(bonuses.tables, name);
    let flat = [(id("mindamage"), damage.min), (id("maxdamage"), damage.max)];
    let source = Source::Skill {
        skill_id,
        level: level.with_items,
    };
    Some((source, flat.into_iter().collect()))
}

/// Holy Shield and its level among `levels`, those of a character: `None` when it does not have it.
fn holy_shield_level(
    skills: &SkillsAndClasses,
    levels: &CharacterSkills,
) -> Option<(i32, FormulaLevel)> {
    let skill_id = skills.skill_named(HOLY_SHIELD)?.id;
    Some((skill_id, level_of(levels, skill_id)?))
}

/// Whether Holy Shield can count in the values of the skill `skill_id` of `character` with its
/// items of `weapon_set`: the skill is Smite, and the character can use Holy Shield.
pub fn holy_shield_can_count(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    skill_id: i32,
) -> bool {
    let skills = SkillsAndClasses::game(kind);
    let screen = skills.skill_screen(skill_id);
    let is_smite = screen.is_some_and(|screen| screen.damage == Some(SMITE));
    is_smite && {
        let levels = character_skills(kind, skills, character, weapon_set);
        holy_shield_level(skills, &levels).is_some()
    }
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
    use d2r_save::character::Character;
    use d2r_save::item::{FLAG_ETHEREAL, Item, ItemFlags, ItemStat, Mode};
    use d2r_test_tag::tag;

    use super::holy_shield_can_count;
    use crate::game_mode::GameKind;
    use crate::placement::attributes::WeaponSet;
    use crate::skills_and_classes::SkillsAndClasses;
    use crate::statistics::auras::{AuraChoice, AuraOrigin};
    use crate::statistics::damage::{Damage, DamageKind};
    use crate::statistics::selected_skill::{
        SelectedSkill, SkillHit, SkillHits, SkillOptions, character_selected_skill,
    };
    use crate::statistics::{Contribution, Source};

    /// Classes (`Character.class_id`).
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
    /// `item_maxdamage_perlevel` and `passive_fire_mastery`.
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
    const FIRE_SKILL_DAMAGE: i32 = 329;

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

    /// What the skill `name` gives to `character` with the auras of `choice`, the same in both
    /// kinds of game.
    fn selected(character: &Character, choice: &AuraChoice, name: &str) -> Option<SelectedSkill> {
        selected_with(character, choice, name, SkillOptions::default())
    }

    /// [`selected`] with `options`.
    fn selected_with(
        character: &Character,
        choice: &AuraChoice,
        name: &str,
        options: SkillOptions,
    ) -> Option<SelectedSkill> {
        let set = WeaponSet::First;
        let of_a_kind =
            |kind| character_selected_skill(kind, character, set, choice, id(name), options);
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
        let active = SkillOptions {
            holy_shield: true,
            ..SkillOptions::default()
        };
        let smite = |paladin| selected_with(paladin, &AuraChoice::default(), "Smite", active);
        let mut hits = hits_of(smite(&paladin)).expect("a skill that hits");
        let smite_with = hits.weapons.remove(0);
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
        assert_eq!(
            smite(&without),
            selected(&without, &AuraChoice::default(), "Smite")
        );
    }

    #[tag(unit)]
    #[test]
    fn holy_shield_can_count_for_the_smite_of_a_paladin_who_has_it() {
        let can_count = |points: &[(&str, u8)], name: &str| {
            let paladin = character(PALADIN, points, vec![shield()]);
            let [expansion, warlock] = [GameKind::Expansion, GameKind::Warlock]
                .map(|kind| holy_shield_can_count(kind, &paladin, WeaponSet::First, id(name)));
            assert_eq!(expansion, warlock);
            warlock
        };
        let both = [("Smite", 5), ("Holy Shield", 3)];
        assert!(can_count(&both, "Smite"));
        assert!(!can_count(&both[..1], "Smite"));
        assert!(!can_count(&both, "Holy Shield"));
        assert!(!can_count(&both, "Attack"));
    }

    #[tag(unit)]
    #[test]
    fn the_damage_of_the_other_items_and_the_auras_count_for_smite_but_the_elements_do_not() {
        let smite = |item: Item| {
            let points = [("Smite", 5), ("Might", 1)];
            character(PALADIN, &points, vec![shield(), item])
        };
        let elements = [(FIRE_MIN, 10), (FIRE_MAX, 20)];
        let flat = [&[(MIN_DAMAGE, 3), (MAX_DAMAGE, 5)], &elements[..]].concat();
        // (20–28 + 3–5) × 275 %
        let with_ring = smite(worn("rin", RING, &flat));
        assert_eq!(bounds(&hit(&with_ring, "Smite")), physical(63, 90));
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

    /// The strength gives 120 %. The attack rating of the Assassin is 480.
    #[tag(unit)]
    #[test]
    fn a_kick_has_the_damage_of_the_boots_with_the_percents_of_the_strength_and_of_the_skill() {
        let points = [("Dragon Talon", 5), ("Dragon Flight", 2)];
        let assassin = character(ASSASSIN, &points, vec![boots()]);
        // level 5: 5 + 4 × 7 = 33 %, and 20 + 4 × 35 = 160 %
        let talon = hit(&assassin, "Dragon Talon");
        assert_eq!((talon.index, rating(&talon)), (Some(0), Some(1248)));
        // 37–64 × 253 %
        assert_eq!(bounds(&talon), physical(93, 161));
        let of = |source| part(&talon, DamageKind::Physical, &source);
        assert_eq!(of(Source::Item { index: 0 }), Some((37, 64)));
        assert_eq!(of(Source::Strength), Some((44, 76)));
        let source = Source::Skill {
            skill_id: id("Dragon Talon"),
            level: 5,
        };
        assert_eq!(of(source.clone()), Some((12, 21)));
        let lines = &talon.attack_rating.as_ref().expect("a rating").detail;
        let line = Contribution { source, value: 768 };
        assert!(lines.contains(&line), "{lines:?}");
        // level 2: 100 + 35 = 135 %, and 60 + 25 = 85 %
        let flight = hit(&assassin, "Dragon Flight");
        assert_eq!(rating(&flight), Some(888));
        assert_eq!(bounds(&flight), physical(131, 227));
    }

    #[tag(unit)]
    #[test]
    fn a_kick_has_one_value_whatever_the_weapons_and_their_mastery() {
        let points = [("Dragon Talon", 5), ("Claw Mastery", 5)];
        let stats = [
            (MAX_DAMAGE, 50),
            (MIN_PERCENT, 100),
            (NORMAL_DAMAGE, 40),
            (ATTACK_RATING_PERCENT, 30),
        ];
        let claws = [RIGHT, LEFT].map(|hand| worn("ktr", hand, &stats));
        let items = [&claws[..], &[boots()]].concat();
        let talon = hit(&character(ASSASSIN, &points, items), "Dragon Talon");
        assert_eq!((talon.index, rating(&talon)), (Some(2), Some(1248)));
        assert_eq!(bounds(&talon), physical(93, 161));
        // the dexterity of a weapon counts: 5 points of attack rating each
        let claw = worn("ktr", RIGHT, &[(DEXTERITY, 10)]);
        let talon = hit(
            &character(ASSASSIN, &points, vec![claw, boots()]),
            "Dragon Talon",
        );
        // 530 × 260 %
        assert_eq!(rating(&talon), Some(1378));
        assert_eq!(bounds(&talon), physical(93, 161));
    }

    #[tag(unit)]
    #[test]
    fn a_kick_without_boots_that_count_has_an_attack_rating_alone() {
        // Myrmidon Greaves ask for 208 strength
        let too_heavy = worn("uhb", FEET, &[]);
        for items in [vec![], vec![shield()], vec![too_heavy]] {
            let assassin = character(ASSASSIN, &[("Dragon Talon", 5)], items);
            let talon = hit(&assassin, "Dragon Talon");
            assert_eq!((talon.index, &talon.damage), (None, &None));
            assert_eq!(rating(&talon), Some(1248));
        }
    }

    #[tag(unit)]
    #[test]
    fn the_kick_damage_of_the_items_is_raised_like_their_flat_damage() {
        let ring = worn("rin", RING, &[(KICK_DAMAGE, 10)]);
        let paladin_ring = ring.clone();
        let assassin = character(ASSASSIN, &[("Dragon Talon", 5)], vec![boots(), ring]);
        let talon = hit(&assassin, "Dragon Talon");
        // (37–64 + 10) × 253 %
        assert_eq!(bounds(&talon), physical(118, 187));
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
        let kick = (DamageKind::Physical, 81, 140);
        // 37–64 × 220 %, then 81–140 × 90 %
        let plain = tail(&[]);
        assert_eq!(rating(&plain), Some(720));
        let fire = (DamageKind::Fire, 72, 126);
        assert_eq!(bounds(&plain), Some(vec![kick, fire]));
        // 81–140 × 90 % × 150 %. The fire of the items does not count
        let raised = tail(&[(FIRE_SKILL_DAMAGE, 50), (FIRE_MIN, 10), (FIRE_MAX, 20)]);
        let fire = (DamageKind::Fire, 109, 189);
        assert_eq!(bounds(&raised), Some(vec![kick, fire]));
        let of = |source| part(&raised, DamageKind::Fire, &source);
        let skill_id = id("Dragon Tail");
        assert_eq!(of(Source::Skill { skill_id, level: 3 }), Some((72, 126)));
        assert_eq!(of(Source::Percent), Some((36, 63)));
        assert_eq!(of(Source::Rounding), Some((1, 0)));
    }
}
