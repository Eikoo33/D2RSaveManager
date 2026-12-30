//! Attack rating and damages of a character with a skill selected, as the Character screen of the
//! game shows them for a skill of one of the two buttons of the mouse, and those of its mercenary
//! with one of its skills.

use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::skill_formulas::{FormulaLevel, evaluate};
use d2r_game_data::skill_use::{SkillUse, WeaponChoice, WeaponTypes};
use d2r_game_data::skills_and_classes::{SkillElement, SkillsAndClasses};
use d2r_save::character::Character;

use super::attacker::Attacker;
use super::auras::{AuraChoice, AuraOrigin, Wearer, auras_at, character_level};
use super::damage::{Damage, DamageKind, DamageSteps, Weapon, in_whole_points, normal_damage};
use super::lasting_damage::{Lasting, LastingSpell};
use super::shapes::shape_bonuses;
use super::shares::{Steps, shared_ranges};
use super::shield_and_boots::{FIRE_KICK, KICK, SMITE, character_strike};
use super::skill_bonuses::SkillBonuses;
use super::skills::{CharacterSkill, CharacterSkills};
use super::spell_damage::{Caster, joined, mastery};
use super::with_skills::ValueWithSkills;
use super::{Bonuses, Source};
use crate::placement::attributes::{StatTotals, WeaponSet, character_totals, mercenary_level};

pub use super::shield_and_boots::holy_shield_changes;

/// What a skill gives with the weapons that the character holds.
///
/// A damage that is there is the whole damage of its calculation. When a part of it is not known,
/// the whole damage is `None`: a part never stands for the total.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SelectedSkill {
    /// The character does not hold the weapon that the skill asks for: the skill cannot be used.
    OtherWeaponNeeded,
    /// The skill hits with a weapon, with bare hands, with the shield or with a kick.
    Hits(SkillHits),
    /// The skill is a spell, which takes nothing from the weapon and has no attack rating: its
    /// damages, those that are not 0 in the order of the game.
    Spell(Vec<Damage>),
    /// The skill is a spell whose damage lasts, which the game shows per second. It has no attack
    /// rating.
    Lasting(LastingSpell),
}

/// The values of a skill that hits with a weapon.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SkillHits {
    /// The values with each weapon that the skill uses, the one of the right hand first; one with
    /// bare hands, with the shield or with a kick.
    pub weapons: Vec<SkillHit>,
    /// The part of the physical damage that the skill deals as another damage. The damages are
    /// those before this change: it keeps their sum.
    pub converted: Option<ConvertedPart>,
    /// The damage that the skill deals by itself, as a second value that the damages do not hold:
    /// `None` without one.
    pub own_damage: Option<Damage>,
}

/// A part of the physical damage that a skill turns into another damage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConvertedPart {
    /// The kind of damage that it becomes.
    pub kind: DamageKind,
    /// The part of the physical damage, in percent.
    pub percent: i64,
}

/// The values of a skill with a weapon, with the shield or with a kick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillHit {
    /// Index of the weapon in the items of the character, or of the shield or the boots that give
    /// the damage. `None` with bare hands, and for a kick without boots that count.
    pub index: Option<usize>,
    /// The attack rating, `None` when the game shows none with this weapon.
    pub attack_rating: Option<ValueWithSkills>,
    /// The damages of what hits and those that the skill deals by itself, those that are not 0
    /// in the order of the game; `None` when a part of them is not known. Those of Rabies are its
    /// own alone.
    pub damage: Option<Vec<Damage>>,
}

/// An aura that the items of a character give when equipped, which deals damage around it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemAura {
    /// Identifier of the skill (`*Id` of `skills.txt`).
    pub skill_id: i32,
    /// Its level, those of several items added up.
    pub level: i64,
    /// The damage around the character, a spell.
    pub values: SelectedSkill,
}

/// The skills that every character has, without a level: Attack, Throw and Left Hand Throw.
const BASIC_ATTACKS: [i32; 3] = [0, 2, 4];

/// The number of `descatt` that only shows the attack rating of the first weapon.
const FIRST_WEAPON: u32 = 1;

/// The number of `descdam` whose calculation adds parts of the physical damage as fire, as cold and
/// as lightning: that of Vengeance. The formulas `calc1` to `calc3` give the percents.
const ELEMENTAL_PARTS: u32 = 11;
const PARTS: [(SkillElement, &str); 3] = [
    (SkillElement::Fire, "clc1"),
    (SkillElement::Cold, "clc2"),
    (SkillElement::Lightning, "clc3"),
];

/// The number of `descdam` whose calculation is the damage of the weapon, then what each charge
/// releases: that of Royal Strike. The value is the one without a charge.
const CHARGES_APART: u32 = 18;

/// The number of `descdam` whose calculation is the damage of each weapon, then what each charge
/// releases: that of the charges of fire, of lightning and of cold. The value is the one without a
/// charge.
const CHARGES_OF_EACH_WEAPON: u32 = 20;

/// The numbers of `descdam` whose calculation is the damage of a thrown weapon: that of Throw, of
/// Left Hand Throw and of Double Throw.
const THROW: u32 = 3;
const LEFT_HAND_THROW: u32 = 4;
const DOUBLE_THROW: u32 = 13;

/// The number of `descdam` whose calculation adds the own damage of the skill, as another value:
/// that of Leap Attack.
const OWN_DAMAGE_APART: u32 = 26;

/// The same for the lightning of Charged Strike and of Lightning Strike.
const ELEMENT_APART: u32 = 17;
/// The same with a thrown weapon, for the poison or the lightning of the javelins of the Amazon.
///
/// Verified in the game on Tanya for Plague Javelin and Lightning Fury.
const OWN_DAMAGE_THROWN: u32 = 22;

/// The number of `descdam` whose calculation turns the damage of the thrown weapon into the element
/// of the skill: that of Lightning Bolt. The physical damage, raised by its percents, joins the
/// damage of this element of the items, without the percents of the element, and the own damage of
/// the skill. The part `SrcDam` applies to their sum. The other elements do not count.
///
/// Verified in the game on Tanya for the lightning and the cold of the items.
const WEAPON_AS_ITS_ELEMENT: u32 = 21;

/// The number of `descdam` whose calculation adds the own damage of the skill to that of the
/// weapon: that of the arrows, and that of most spells, which take nothing from the weapon.
const OWN_DAMAGE_ADDED: u32 = 5;
/// The same, the own damage being that of the explosion of the missile: that of the arrows that
/// explode and of Blade Warp.
const EXPLOSION_ADDED: u32 = 6;
/// The same, the own damage being raised by Concentration: that of Blessed Hammer.
const WITH_CONCENTRATION: u32 = 12;
/// The number of `descdam` whose calculation is the own damage of the skill, each kind apart:
/// that of Rabies and of Blood Boil, which take nothing from the weapon.
const OWN_DAMAGE_ALONE: u32 = 23;

/// The number of `descdam` whose calculation is the damage that an aura deals around its bearer:
/// that of Holy Fire, of Holy Freeze, of Holy Shock and of Sanctuary. What the aura adds to the
/// attacks is not in it.
const AROUND_THE_BEARER: u32 = 25;

/// The number of `descdam` whose calculation is that of [`OWN_DAMAGE_ADDED`] for a missile that
/// keeps a part of the damage of the weapon: that of Blade Fury.
const OWN_DAMAGE_OF_A_BLADE: u32 = 24;

/// The number of `descdam` whose calculation adds the own damage of the skill to a part of that of
/// the weapon before the percents, that raise both: that of Echoing Strike. The first formula of the
/// screen gives a percent of the whole damage.
///
/// Verified in the game on Eikrop, but for the percent of the screen, which is 100 there. The
/// percent `calc1` of the skill, "Damage", does not count on the screen.
const OWN_DAMAGE_RAISED: u32 = 28;

/// The `SrcDam` of a skill that keeps the whole damage of the weapon.
const WHOLE_WEAPON: i64 = 128;

/// The attack rating and the damages of `character` with the skill `skill_id` selected and the
/// weapons of `weapon_set`, its passive skills, the auras and the active skills of `choice` counted.
/// A skill of several shapes takes the active one, or the first one that the character has. `None`
/// for a skill whose calculation is not known, without any damage, or that the character does not have.
/// Smite with a shield whose damage is not known is a hit without a value.
///
/// The skill adds its percents to those of the sheet. What the numbers of `descatt` and `descdam`
/// mean comes from a public guide to the files of the game, to check in the game but for the plain
/// attack.
pub fn character_selected_skill(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
    skill_id: i32,
) -> Option<SelectedSkill> {
    let screen = SkillsAndClasses::game(kind).skill_screen(skill_id)?;
    if let Some(SMITE | KICK | FIRE_KICK) = screen.damage {
        return character_strike(kind, character, weapon_set, choice, skill_id);
    }
    let attacker = Attacker {
        kind,
        character,
        weapon_set,
        mercenary: None,
    };
    selected_skill(&attacker, choice, skill_id)
}

/// The auras that the items of `character` with `weapon_set` give, those that deal damage around it
/// and that act, with this damage: the one of the same aura selected as a skill, at the level of the
/// items.
///
/// `choice` can leave out an aura that it offers. It offers none that changes no value of the sheet
/// (Sanctuary): such an aura always acts. When the character has the same aura active on its right
/// button, the highest level acts, and the button wins at the same level.
pub fn character_item_auras(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
) -> Vec<ItemAura> {
    let skills = SkillsAndClasses::game(kind);
    let bonuses = SkillBonuses::of(kind, character, weapon_set, choice);
    let items = character_totals(kind, character, weapon_set);
    let caster = Caster::of(&bonuses, &items);
    let levels = &bonuses.levels;
    let offered = auras_at(Wearer::Character, kind, character, weapon_set, levels, &[]);
    let acts = |aura: &CharacterSkill| {
        let key = (AuraOrigin::Item, aura.skill_id);
        let is_offered = offered
            .iter()
            .any(|aura| (aura.origin, aura.skill_id) == key);
        let own = choice.own_with(weapon_set);
        let own = own.filter(|&own| own == aura.skill_id);
        let own = own.and_then(|own| learned_level(levels, own));
        (choice.others.contains(&key) || !is_offered)
            && own.is_none_or(|own| own.with_items < aura.level.with_items)
    };
    let auras = levels.auras.iter().filter(|aura| {
        let screen = skills.skill_screen(aura.skill_id);
        screen.is_some_and(|screen| screen.damage == Some(AROUND_THE_BEARER)) && acts(aura)
    });
    auras
        .filter_map(|aura| {
            let level = FormulaLevel {
                base: aura.level.base,
                with_items: aura.level.with_items,
            };
            let damages = caster.around(aura.skill_id, level)?;
            Some(ItemAura {
                skill_id: aura.skill_id,
                level: level.with_items,
                values: SelectedSkill::Spell(in_whole_points(damages)),
            })
        })
        .collect()
}

/// The attack rating and the damages of the mercenary of `character` with its skill `skill_id`
/// selected, like [`character_selected_skill`]: its own items, damage and attack rating, and the
/// auras of `choice` that act on it, those of the character with its items of `weapon_set`. `None`
/// for a skill that it does not have, or without a known mercenary.
///
/// It has no mastery and no point in a skill: no synergy counts.
pub fn mercenary_selected_skill(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
    skill_id: i32,
) -> Option<SelectedSkill> {
    let attacker = Attacker {
        kind,
        character,
        weapon_set,
        mercenary: Some(mercenary_level(kind, character)?),
    };
    selected_skill(&attacker, choice, skill_id)
}

/// The values of `attacker` with the skill `skill_id` selected, a skill that does not hit with a
/// shield nor with a kick, and the auras of `choice` counted.
fn selected_skill(
    attacker: &Attacker,
    choice: &AuraChoice,
    skill_id: i32,
) -> Option<SelectedSkill> {
    let tables = CodecTables::game(attacker.kind);
    let skills = SkillsAndClasses::game(attacker.kind);
    let screen = skills.skill_screen(skill_id)?;
    let calculation = screen.damage?;
    let lasting = Lasting::of(calculation);
    let thrown = match calculation {
        _ if lasting.is_some() => false,
        1
        | 7
        | 19
        | ELEMENTAL_PARTS
        | CHARGES_APART
        | ELEMENT_APART
        | CHARGES_OF_EACH_WEAPON
        | OWN_DAMAGE_OF_A_BLADE
        | OWN_DAMAGE_RAISED
        | OWN_DAMAGE_APART
        | OWN_DAMAGE_ADDED
        | WITH_CONCENTRATION
        | OWN_DAMAGE_ALONE
        | EXPLOSION_ADDED
        | AROUND_THE_BEARER => false,
        THROW | LEFT_HAND_THROW | DOUBLE_THROW | OWN_DAMAGE_THROWN | WEAPON_AS_ITS_ELEMENT => true,
        _ => return None,
    };
    let mut bonuses = attacker.bonuses(choice);
    let level = attacker.level_of(&bonuses.levels, skill_id)?;
    let skill_use = skills.skill_use(skill_id)?;
    // no value without the shape that the skill asks for, whatever the skill
    let (levels, active) = (&bonuses.levels, bonuses.active());
    let shape = shape_bonuses(tables, skills, levels, active, &skill_use.states)?;
    if let Some((source, _)) = shape.first() {
        bonuses.keep_for_the_shape(source);
    }
    let items = attacker.items();
    let caster = Caster::of(&bonuses, &items);
    if let Some(lasting) = lasting {
        let spell = lasting.spell(&caster, skill_id, level);
        return spell.map(SelectedSkill::Lasting);
    }
    let with_concentration = calculation == WITH_CONCENTRATION;
    let is_added = matches!(
        calculation,
        OWN_DAMAGE_ADDED
            | OWN_DAMAGE_OF_A_BLADE
            | EXPLOSION_ADDED
            | WITH_CONCENTRATION
            | OWN_DAMAGE_ALONE
            | AROUND_THE_BEARER
    );
    let is_apart = matches!(
        calculation,
        OWN_DAMAGE_APART | ELEMENT_APART | OWN_DAMAGE_THROWN
    );
    let is_raised = calculation == OWN_DAMAGE_RAISED;
    let is_an_element = calculation == WEAPON_AS_ITS_ELEMENT;
    let own = if calculation == AROUND_THE_BEARER {
        caster.around(skill_id, level)
    } else if is_added || is_apart || is_raised || is_an_element {
        caster.own_damages(skill_id, level, with_concentration)
    } else {
        Some(Vec::new())
    };
    // Rabies hits, without the damage of the weapon
    let is_alone = is_added && skill_use.weapon_share.is_none();
    if is_alone && screen.attack_rating.is_none() {
        let hands = Held::by(attacker, thrown);
        if skill_use.needs_weapon && used_weapons(tables, skill_use, hands, false).is_none() {
            return Some(SelectedSkill::OtherWeaponNeeded);
        }
        return own
            .filter(|damages| !damages.is_empty())
            .map(|damages| SelectedSkill::Spell(in_whole_points(damages)));
    }
    let numbers = &skills.skill_effects(skill_id)?.numbers;
    let level_of_another = |name: &str| character_level(skills, &bonuses.levels, name);
    // an empty formula adds nothing
    let value = |formula: &str| match formula {
        "" => Some(0),
        formula => evaluate(formula, numbers, level, &level_of_another),
    };

    let hands = Held::by(attacker, thrown);
    let used = used_weapons(tables, skill_use, hands, calculation == THROW);
    // the types of the table do not bind a mercenary
    let is_free = attacker.mercenary.is_some() || skill_use.accepts_bare_hands();
    let Some(used) = used.filter(|used| used[0].is_some() || is_free) else {
        return Some(SelectedSkill::OtherWeaponNeeded);
    };

    let percent = match (calculation, &screen.damage_formulas[0]) {
        (DOUBLE_THROW, _) => value("clc1"),
        (OWN_DAMAGE_RAISED, _) => Some(0),
        (_, formula) => value(formula),
    };
    let of_the_whole = match (calculation, &screen.damage_formulas[0]) {
        (OWN_DAMAGE_RAISED, formula) => value(formula),
        _ => Some(100),
    };
    let rating_percent = match skill_use.attack_rating_formula.as_str() {
        "" => value("toht"),
        formula => value(formula),
    };
    let added = SkillPercents {
        attack_rating: rating_percent,
        damage: percent.zip(value(&screen.damage_formulas[1])),
        weapon_part: skill_use.weapon_share.map_or(WHOLE_WEAPON, i64::from),
        of_the_whole,
    };
    let id = |name: &str| tables.stat_id(name).expect("a stat of the game");
    let added_by = Source::Skill {
        skill_id,
        level: level.with_items,
    };
    let of_the_skill = |stats: &[(&str, i64)]| -> (Source, StatTotals) {
        let stats = stats.iter().map(|&(name, value)| (id(name), value));
        (added_by.clone(), stats.collect())
    };
    let element = skills.skill_element(skill_id);
    let hit = |(position, held): (usize, Option<Held>)| {
        let weapon = held.as_ref().map(|held| &held.weapon);
        let totals = attacker.hit_totals(held.as_ref().and_then(|held| held.other));
        let on_hits = bonuses.with(weapon);
        let is_shown = match screen.attack_rating {
            None => false,
            Some(FIRST_WEAPON) => position == 0,
            Some(_) => true,
        };
        let attack_rating = added.attack_rating.filter(|_| is_shown).map(|percent| {
            let own = of_the_skill(&[("item_tohit_percent", percent)]);
            let ratings = [&on_hits.attack_rating[..], &shape, &[own]].concat();
            let bonuses = Bonuses::from(totals.clone()).and_skills(&ratings);
            ValueWithSkills::of(attacker.rating(&bonuses).detail)
        });
        // the damage of a potion is that of its explosion
        let is_known = weapon.is_none_or(|weapon| !weapon.base.throwing_potion);
        let with_weapon = || {
            let (percent, flat) = added.damage.filter(|_| is_known)?;
            let own = own.as_ref()?;
            let part = added.weapon_part;
            // the percents raise the part of the weapon only with the own damage of the skill
            let before = if is_raised { part } else { WHOLE_WEAPON };
            let (min, max) = attacker.damage_before_percents(weapon, &totals);
            let lost = |whole: i64| (whole * before).div_euclid(WHOLE_WEAPON) - whole;
            // the own damage that the percents raise: the line of the skill first, then its synergies
            let raised = own.iter().take(usize::from(is_raised));
            let mut raised = raised.flat_map(|own| own.steps.clone().shared());
            let [own_min, own_max] = raised.next().map_or([0; 2], |(_, bounds)| bounds);
            let raises = of_the_skill(&[
                ("damagepercent", percent),
                ("mindamage", flat + own_min + lost(min)),
                ("maxdamage", flat + own_max + lost(max)),
            ]);
            let synergies = raised.map(|(source, [min, max])| {
                let flat = [(id("mindamage"), min), (id("maxdamage"), max)];
                (source, flat.into_iter().collect())
            });
            let raises: Vec<(Source, StatTotals)> =
                std::iter::once(raises).chain(synergies).collect();
            let hits = [&on_hits.damage[..], &shape, &raises].concat();
            let damages = attacker.damage(weapon, &totals, &hits);
            let normal = is_raised.then(|| normal_damage(tables, &totals));
            let damages = part_of_the_hit(damages, normal, (part, added.of_the_whole?), &added_by);
            if calculation == ELEMENTAL_PARTS {
                let parts = elemental_parts(&caster, &damages, &added_by, &value)?;
                return joined(damages, &parts);
            }
            joined(damages, if is_added { own } else { &[] })
        };
        let as_an_element = || {
            let own = own.as_ref()?;
            let element = element?;
            let mut totals = totals.clone();
            totals.total.set((id(mastery(element)), 0), 0);
            let mut damages = attacker.damage(weapon, &totals, &on_hits.damage);
            let kinds = [DamageKind::Physical, DamageKind::from(element)];
            damages.retain(|damage| kinds.contains(&damage.kind));
            let damages = joined(damages, own)?;
            Some(part_of_the_hit(
                damages,
                None,
                (added.weapon_part, 100),
                &added_by,
            ))
        };
        let damage = if is_alone {
            own.clone()
        } else if is_an_element {
            as_an_element()
        } else {
            with_weapon()
        };
        let damage = damage.map(in_whole_points);
        SkillHit {
            index: weapon.map(|weapon| weapon.index),
            attack_rating,
            damage,
        }
    };
    let converted = match screen.converted_percent.as_str() {
        "" if element == Some(SkillElement::Magic) => value("clc4"),
        formula => value(formula),
    };
    // physical for Leap Attack, of the element of the skill for the others
    let apart = own.iter().flatten().find(|_| is_apart).cloned();
    Some(SelectedSkill::Hits(SkillHits {
        weapons: used.into_iter().enumerate().map(hit).collect(),
        converted: converted
            .filter(|&percent| percent > 0)
            .map(|percent| ConvertedPart {
                kind: element.map_or(DamageKind::Magic, DamageKind::from),
                percent: percent.min(100),
            }),
        own_damage: apart.map(Damage::from),
    }))
}

/// The damages that the skill `source` of `caster` deals as [`PARTS`] of the physical damage among
/// `damages`, `value` giving the value of a formula; `None` when one of them is not calculated.
fn elemental_parts(
    caster: &Caster,
    damages: &[DamageSteps],
    source: &Source,
    value: &dyn Fn(&str) -> Option<i64>,
) -> Option<Vec<DamageSteps>> {
    let mut damages = damages.iter();
    let physical = damages.find(|damage| damage.kind == DamageKind::Physical)?;
    let physical = physical.steps.bounds();
    let part = |(element, formula)| {
        let share = value(formula)?;
        Some(caster.part_of(physical, element, source.clone(), share))
    };
    PARTS.into_iter().map(part).collect()
}

/// The damages `damages` of a hit of which the skill `source` keeps `part` / [`WHOLE_WEAPON`], then
/// `percent` % of the whole, those that are not 0. What is lost goes to the line of the skill.
///
/// The part is taken from the whole points of the physical damage, after its percents, as from those
/// of each element. With `normal`, that of [`OWN_DAMAGE_RAISED`], the physical damage already has the
/// part of the damage that the percents raise: only the part of its normal damage, `normal`, is
/// taken here.
///
/// The sum of the damages is rounded down once: the kinds share its whole points
/// ([`shared_ranges`]). Verified in the game on Valhara: 33–136 with 1136 % are 374–1544, 96 / 128 of
/// them and of 17–83 of elements are 293.25–1220.25, and Multiple Shot has 293–1220.
fn part_of_the_hit(
    damages: Vec<DamageSteps>,
    normal: Option<i64>,
    (part, percent): (i64, i64),
    source: &Source,
) -> Vec<DamageSteps> {
    // the unit of the exact values of the physical damage once its loss is in them
    let mut unit = WHOLE_WEAPON * 100;
    let mut exact = Vec::new();
    let mut kept = Vec::new();
    for damage in damages {
        let whole = damage.steps.bounds();
        let normal = normal.filter(|_| damage.kind == DamageKind::Physical);
        let taken = normal.map_or(whole, |normal| [normal; 2]);
        let lost = taken.map(|taken| taken * (part - WHOLE_WEAPON));
        let lost = Steps::of(vec![(source.clone(), lost)], WHOLE_WEAPON);
        let steps = damage.steps.and(lost).scaled([percent; 2], 100);
        // the physical damage comes first
        exact.push(if normal.is_some() {
            let (bounds, of_the_physical) = steps.exact();
            unit = of_the_physical;
            bounds
        } else {
            whole.map(|whole| whole * part * percent * (unit / (WHOLE_WEAPON * 100)))
        });
        kept.push(DamageSteps { steps, ..damage });
    }
    let rounded = kept.into_iter().zip(shared_ranges(&exact, unit));
    let rounded = rounded.map(|(damage, bounds)| DamageSteps {
        steps: damage.steps.rounded_to(bounds),
        ..damage
    });
    rounded.filter(|damage| !damage.is_empty()).collect()
}

/// What a skill adds to the values of the sheet; `None` for what is not calculated.
struct SkillPercents {
    /// Its percent of the attack rating.
    attack_rating: Option<i64>,
    /// Its percent of the physical damage, and its flat damage.
    damage: Option<(i64, i64)>,
    /// The part of the damage of the weapon that it keeps, over [`WHOLE_WEAPON`].
    weapon_part: i64,
    /// Its percent of the whole damage, 100 but for [`OWN_DAMAGE_RAISED`].
    of_the_whole: Option<i64>,
}

/// A weapon in a hand of a wearer.
struct Held {
    weapon: Weapon,
    /// Index of the weapon of the other hand, `None` without one.
    other: Option<usize>,
    /// Whether a mercenary holds it.
    of_a_mercenary: bool,
}

impl Held {
    /// The weapon that `attacker` can use in its right hand and the one in its left hand, `thrown`
    /// or used to hit in the hand.
    fn by(attacker: &Attacker, thrown: bool) -> [Option<Held>; 2] {
        let [right, left] = attacker.weapons();
        let index = |weapon: &Option<Weapon>| weapon.as_ref().map(|weapon| weapon.index);
        let (of_right, of_left) = (index(&right), index(&left));
        let held = |weapon: Option<Weapon>, other| {
            weapon.map(|mut weapon| {
                weapon.thrown = thrown;
                Held {
                    weapon,
                    other,
                    of_a_mercenary: attacker.mercenary.is_some(),
                }
            })
        };
        [held(right, of_left), held(left, of_right)]
    }

    /// Whether the weapon is one of the types `asked`. Any weapon that a mercenary can use is: it
    /// uses Jab with a polearm, which the table keeps from the character.
    fn is_one_of(&self, tables: &CodecTables, asked: &WeaponTypes) -> bool {
        let is = |root: &String| tables.is_type(&self.weapon.base.type_code, root);
        self.of_a_mercenary
            || (asked.allowed.is_empty() || asked.allowed.iter().any(is))
                && !asked.refused.iter().any(is)
    }
}

/// The weapons of the hands `[right, left]` that a skill uses as `skill_use` tells, `None` standing
/// for bare hands; no list when the character does not hold what the skill asks for. With
/// `first_only`, the skill only looks at the right hand, or at the only weapon.
///
/// A skill of both hands only asks for two weapons when the table names those of the other hand.
///
/// Bare hands are enough here for a melee skill of either hand, but for those that ask for a weapon
/// (`requiresweapon`). [`SkillUse::accepts_bare_hands`] tells whether its types let a character use
/// them.
fn used_weapons(
    tables: &CodecTables,
    skill_use: &SkillUse,
    [right, left]: [Option<Held>; 2],
    first_only: bool,
) -> Option<Vec<Option<Held>>> {
    let [first, second] = &skill_use.weapon_types;
    let is = |asked| move |held: &Held| held.is_one_of(tables, asked);
    let (right, left) = if first_only {
        (right.or(left), None)
    } else {
        (right, left)
    };
    match skill_use.weapon {
        WeaponChoice::Both if !second.allowed.is_empty() => {
            let (right, left) = right.filter(is(first)).zip(left.filter(is(second)))?;
            Some(vec![Some(right), Some(left)])
        }
        WeaponChoice::Left => Some(vec![Some(left.filter(is(first))?)]),
        WeaponChoice::Any if right.is_none() && left.is_none() => {
            (!skill_use.ranged && !skill_use.needs_weapon).then(|| vec![None])
        }
        WeaponChoice::Any | WeaponChoice::Both => {
            let held = [right, left].into_iter().flatten();
            let used: Vec<Option<Held>> = held.filter(is(first)).map(Some).collect();
            (!used.is_empty()).then_some(used)
        }
    }
}

/// Whether `character` holds with `weapon_set` the weapon that the skill `skill_id`, one that throws,
/// asks for.
pub(super) fn holds_a_weapon_to_throw(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    skill_id: i32,
) -> bool {
    let attacker = Attacker {
        kind,
        character,
        weapon_set,
        mercenary: None,
    };
    let skills = SkillsAndClasses::game(kind);
    let first_only = skills
        .skill_screen(skill_id)
        .is_some_and(|screen| screen.damage == Some(THROW));
    skills.skill_use(skill_id).is_some_and(|skill_use| {
        let hands = Held::by(&attacker, true);
        used_weapons(CodecTables::game(kind), skill_use, hands, first_only).is_some()
    })
}

/// The level of the skill `skill_id` among `levels`, those of a character: `None` for a skill that
/// it does not have.
pub(super) fn level_of(levels: &CharacterSkills, skill_id: i32) -> Option<FormulaLevel> {
    if BASIC_ATTACKS.contains(&skill_id) {
        return Some(FormulaLevel {
            base: 0,
            with_items: 1,
        });
    }
    learned_level(levels, skill_id)
}

/// The level of the skill `skill_id` among `levels` alone.
pub(super) fn learned_level(levels: &CharacterSkills, skill_id: i32) -> Option<FormulaLevel> {
    let mut learned = levels.class.iter().chain(&levels.items);
    learned
        .find(|skill| skill.skill_id == skill_id && skill.level.with_items > 0)
        .map(|skill| FormulaLevel {
            base: skill.level.base,
            with_items: skill.level.with_items,
        })
}

#[cfg(test)]
pub(super) mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::skills_and_classes::SkillsAndClasses;
    use d2r_save::character::Character;
    use d2r_save::item::{Item, Mode};
    use d2r_test_tag::tag;

    use super::{
        ConvertedPart, SelectedSkill, SkillHit, SkillHits, character_item_auras,
        character_selected_skill,
    };
    use crate::placement::attributes::WeaponSet;
    use crate::statistics::Source;
    use crate::statistics::auras::{AuraChoice, AuraOrigin};
    use crate::statistics::damage::{Damage, DamageKind, DamagePart};

    /// Classes (`Character.class_id`).
    const AMAZON: u8 = 0;
    const SORCERESS: u8 = 1;
    const NECROMANCER: u8 = 2;
    const PALADIN: u8 = 3;
    const BARBARIAN: u8 = 4;
    const DRUID: u8 = 5;
    const ASSASSIN: u8 = 6;
    const WARLOCK: u8 = 7;

    /// Identifiers of statistics (`itemstatcost.txt`): `mindamage`, `maxdamage`,
    /// `item_allskills` and `item_nonclassskill`.
    const MIN_DAMAGE: i32 = 21;
    const MAX_DAMAGE: i32 = 22;
    const ALL_SKILLS: i32 = 127;
    const ANY_CLASS_SKILL: i32 = 97;
    const ITEM_AURA: i32 = 151;
    const FIRE_MIN: i32 = 48;
    const FIRE_MAX: i32 = 49;
    const LIGHTNING_MIN: i32 = 50;
    const LIGHTNING_MAX: i32 = 51;
    const POISON_MIN: i32 = 57;
    const POISON_MAX: i32 = 58;
    const POISON_LENGTH: i32 = 59;
    const ATTACK_RATING: i32 = 19;
    const NORMAL_DAMAGE: i32 = 111;
    const FIRE_PERCENT: i32 = 329;
    const LIGHTNING_PERCENT: i32 = 330;
    const COLD_PERCENT: i32 = 331;
    const COLD_MIN: i32 = 54;
    const COLD_MAX: i32 = 55;
    const ENHANCED_MAX: i32 = 17;
    const ENHANCED_MIN: i32 = 18;

    const RIGHT: u8 = 4;
    const LEFT: u8 = 5;

    /// Item of base `code` on the slot `slot`, with `stats`: identifier, parameter and value.
    fn worn(code: &str, slot: u8, stats: &[(i32, i32, i32)]) -> Item {
        let stats = stats.iter();
        Item {
            code: code.to_owned(),
            stats: stats
                .map(|&(id, layer, value)| ItemStat { id, layer, value })
                .collect(),
            mode: Mode::Equipped,
            body_location: slot,
            ..Item::new(0)
        }
    }

    /// Weapon of base `code` in the hand `hand`, that adds `min` and `max` to its damage.
    fn weapon(code: &str, hand: u8, (min, max): (i32, i32)) -> Item {
        worn(code, hand, &[(MIN_DAMAGE, 0, min), (MAX_DAMAGE, 0, max)])
    }

    /// Hand axe (3–6) of 20–100, that each point of strength raises by 1 %.
    fn axe(hand: u8) -> Item {
        weapon("hax", hand, (17, 94))
    }

    /// Falchion (9–17) of 30–100, that each point of strength raises by 1 %.
    fn sword(hand: u8) -> Item {
        weapon("flc", hand, (21, 83))
    }

    /// Short bow (1–4) of 20–100, that each point of dexterity raises by 1 %.
    fn bow() -> Item {
        weapon("sbw", RIGHT, (19, 96))
    }

    /// Spear (3–15) of 20–100, that each point of strength raises by 1 %.
    fn spear() -> Item {
        weapon("spr", RIGHT, (17, 85))
    }

    /// Throwing knife that has 20–100 when it is thrown (4–9) and 18–94 in the hand (2–3), that
    /// each point of strength and of dexterity raises by 0.75 %.
    fn knife(hand: u8) -> Item {
        weapon("tkf", hand, (16, 91))
    }

    /// Katar (4–7) of 20–100, that each point of strength and of dexterity raises by 0.75 %.
    fn claw(hand: u8) -> Item {
        weapon("ktr", hand, (16, 93))
    }

    /// The identifier of the skill `name`.
    fn id(name: &str) -> i32 {
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        skills.skill_named(name).expect(name).id
    }

    /// A character of class `class_id`, of level 90, of 100 strength and 100 dexterity, with the
    /// points `points` in its skills. It holds `weapons`, and its amulet gives 2 levels to all
    /// its skills. The attack rating without a skill is 465 and the bonus of its class.
    fn character(class_id: u8, points: &[(&str, u8)], weapons: Vec<Item>) -> Character {
        let ids = SkillsAndClasses::game(GameKind::Warlock).class_skill_ids(class_id);
        let points: Vec<(i32, u8)> = points.iter().map(|&(name, n)| (id(name), n)).collect();
        let points_of = |skill: i32| points.iter().find(|&&(id, _)| id == skill);
        let mut items = weapons;
        items.push(worn("amu", 2, &[(ALL_SKILLS, 0, 2)]));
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

    /// What the skill `name` gives to `character`, the same in both kinds of game, except for the
    /// Warlock, who is not in the Expansion.
    fn selected(character: &Character, name: &str) -> Option<SelectedSkill> {
        let of_a_kind = |kind| {
            let choice = AuraChoice::default();
            character_selected_skill(kind, character, WeaponSet::First, &choice, id(name))
        };
        let values = of_a_kind(GameKind::Warlock);
        if character.class_id != WARLOCK {
            assert_eq!(of_a_kind(GameKind::Expansion), values, "{name}");
        }
        values
    }

    /// The hits of the skill `name` of `character`, `None` when it does not hit.
    fn hits_if_any(character: &Character, name: &str) -> Option<SkillHits> {
        hits_of(selected(character, name))
    }

    /// The hits of `selected`, `None` when it does not hit.
    pub(in crate::statistics) fn hits_of(selected: Option<SelectedSkill>) -> Option<SkillHits> {
        match selected {
            Some(SelectedSkill::Hits(hits)) => Some(hits),
            _ => None,
        }
    }

    /// The hits of the skill `name` of `character`.
    fn hits(character: &Character, name: &str) -> SkillHits {
        hits_if_any(character, name).expect("a skill that hits")
    }

    /// The attack rating and the physical damage with a weapon.
    type Shown = (Option<i64>, Option<(i64, i64)>);

    /// The attack rating and the physical damage of the skill `name` of `character`, with each
    /// weapon that it uses.
    fn shown(character: &Character, name: &str) -> Vec<Shown> {
        let weapons = hits(character, name).weapons.into_iter();
        weapons
            .map(|hit| {
                let damage = hit.damage.map(|damages| {
                    assert_eq!(damages.len(), 1, "a physical damage");
                    (damages[0].min, damages[0].max)
                });
                (hit.attack_rating.map(|rating| rating.value), damage)
            })
            .collect()
    }

    fn converted(kind: DamageKind, percent: i64) -> Option<ConvertedPart> {
        Some(ConvertedPart { kind, percent })
    }

    /// The attack rating and the damages, with their kinds, of the skill `name` of `character`
    /// with its only weapon. The parts of each damage add up to it.
    fn with_kinds(character: &Character, name: &str) -> (Option<i64>, Option<Vec<Bounds>>) {
        let hit = hits(character, name).weapons.remove(0);
        for damage in hit.damage.iter().flatten() {
            let parts = damage.detail.iter();
            let sums = parts.fold((0, 0), |(min, max), part| (min + part.min, max + part.max));
            assert_eq!(sums, (damage.min, damage.max), "{name} {:?}", damage.kind);
        }
        rating_and_damages(hit)
    }

    /// The attack rating of `hit` and its damages, with their kinds.
    fn rating_and_damages(hit: SkillHit) -> (Option<i64>, Option<Vec<Bounds>>) {
        let bounds = |damage: Damage| (damage.kind, damage.min, damage.max);
        let damages = hit.damage.map(|all| all.into_iter().map(bounds).collect());
        (hit.attack_rating.map(|rating| rating.value), damages)
    }

    /// The kind of a damage, its minimum and its maximum.
    type Bounds = (DamageKind, i64, i64);

    /// The percents of the damage are 100 for the strength, or 100 for the dexterity with a bow,
    /// and the one of the skill. The attack rating of the Amazon is 470, the one of the Paladin
    /// and of the Barbarian 485.
    #[tag(unit)]
    #[test]
    fn a_skill_adds_its_percents_to_those_of_the_attack_rating_and_of_the_damage() {
        let amazon = |points, weapon| character(AMAZON, points, vec![weapon]);
        // level 9: −15 + 8 × 3 = 9 % and 10 + 8 × 9 = 82 %
        let jab = amazon(&[("Jab", 7)], spear());
        assert_eq!(shown(&jab, "Jab"), [(Some(855), Some((41, 209)))]);
        // level 4: 70 + 3 × 10 = 100 % and 40 + 3 × 10 = 70 %
        let fend = amazon(&[("Fend", 2)], spear());
        assert_eq!(shown(&fend, "Fend"), [(Some(799), Some((60, 300)))]);
        let paladin = |points| character(PALADIN, points, vec![axe(RIGHT)]);
        // level 4, no percent of its own, and 5 × 12 of Sacrifice: 60 %, and 10 + 3 × 10 = 40 %
        let zeal = paladin(&[("Zeal", 2), ("Sacrifice", 5)]);
        assert_eq!(shown(&zeal, "Zeal"), [(Some(679), Some((52, 260)))]);
        // level 7: 180 + 6 × 15 + 1 × 15 + 2 × 5 = 295 % and 20 + 6 × 7 = 62 %
        let sacrifice = paladin(&[("Sacrifice", 5), ("Redemption", 1), ("Fanaticism", 2)]);
        assert_eq!(
            shown(&sacrifice, "Sacrifice"),
            [(Some(785), Some((99, 495)))]
        );
        // level 5: 100 + 4 × 25 + (2 + 1) × 20 = 260 % and 50 + 4 × 15 = 110 %
        let charge = paladin(&[("Charge", 3), ("Vigor", 2), ("Might", 1)]);
        assert_eq!(shown(&charge, "Charge"), [(Some(1018), Some((92, 460)))]);
        // level 5: 30 + 4 × 5 = 50 % and 50 + 4 × 5 = 70 %
        let whirlwind = character(BARBARIAN, &[("Whirlwind", 3)], vec![axe(RIGHT)]);
        assert_eq!(
            shown(&whirlwind, "Whirlwind"),
            [(Some(824), Some((50, 250)))]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_skill_whose_screen_shows_no_attack_rating_has_none() {
        // level 4: 300 + 3 × 25 = 375 %
        let impale = character(AMAZON, &[("Impale", 2)], vec![spear()]);
        assert_eq!(shown(&impale, "Impale"), [(None, Some((115, 575)))]);
        // level 5: 4 × 7 + 4 × 12 = 76 %
        let points = [("Guided Arrow", 3), ("Multiple Shot", 4)];
        let arrow = character(AMAZON, &points, vec![bow()]);
        assert_eq!(shown(&arrow, "Guided Arrow"), [(None, Some((55, 276)))]);
    }

    /// The capture of Valhara, in memory: a bow of 108–744 with 736 % and the 240 % of the skill,
    /// 13–46 of fire, 3–7 of cold and 1–30 of lightning. The game shows 884–6066.
    ///
    /// The bow has 1162.08 and 8005.44, rounded down. The kinds then have 871.5, 9.75, 2.25 and 0.75,
    /// and 6003.75, 34.5, 5.25 and 22.5.
    #[tag(unit)]
    #[test]
    fn a_skill_keeps_a_part_of_the_whole_damage_rounded_down_once() {
        let elements = [
            (ENHANCED_MIN, 0, 636),
            (ENHANCED_MAX, 0, 636),
            (FIRE_MIN, 0, 13),
            (FIRE_MAX, 0, 46),
            (COLD_MIN, 0, 3),
            (COLD_MAX, 0, 7),
            (LIGHTNING_MIN, 0, 1),
            (LIGHTNING_MAX, 0, 30),
        ];
        let points = [("Guided Arrow", 20), ("Multiple Shot", 20)];
        let bow = weapon("sbw", RIGHT, (107, 740));
        let ring = worn("rin", 6, &elements);
        let amazon = character(AMAZON, &points, vec![bow, ring]);
        assert_eq!(
            with_kinds(&amazon, "Multiple Shot").1,
            Some(vec![
                (DamageKind::Physical, 871, 6004),
                (DamageKind::Fire, 10, 35),
                (DamageKind::Cold, 2, 5),
                (DamageKind::Lightning, 1, 22),
            ])
        );
        // the 240 % of the skill, 259.2 and 1785.6, less the quarter that it leaves of 1162 and 8005;
        // then a quarter of each element
        assert_eq!(
            lines_of(&amazon, "Multiple Shot", 22),
            [(-32, -216), (-3, -11), (-1, -2), (0, -8)]
        );
    }

    /// The capture of Valhara with her second weapon set and her aura Fanaticism, in memory: a bow of
    /// 33–136 with 1136 %, the 240 % of the skill in it, and 17–83 of elements. The game shows
    /// 293–1220.
    ///
    /// The bow has 374.88 and 1544.96, rounded down before the part 96 / 128: 280.5 and 1158.
    #[tag(unit)]
    #[test]
    fn the_part_of_the_weapon_is_taken_after_the_percents() {
        let elements = [
            (ENHANCED_MIN, 0, 696),
            (ENHANCED_MAX, 0, 696),
            (FIRE_MIN, 0, 13),
            (FIRE_MAX, 0, 46),
            (COLD_MIN, 0, 3),
            (COLD_MAX, 0, 7),
            (LIGHTNING_MIN, 0, 1),
            (LIGHTNING_MAX, 0, 30),
        ];
        let points = [("Guided Arrow", 20), ("Multiple Shot", 20)];
        let items = vec![weapon("sbw", RIGHT, (32, 132)), worn("rin", 6, &elements)];
        let amazon = character(AMAZON, &points, items);
        assert_eq!(
            with_kinds(&amazon, "Multiple Shot").1,
            Some(vec![
                (DamageKind::Physical, 280, 1158),
                (DamageKind::Fire, 10, 35),
                (DamageKind::Cold, 2, 5),
                (DamageKind::Lightning, 1, 22),
            ])
        );
    }

    /// The bow has 22–100 with 112 %: 46.64 and 212, so 46 and 212, then 34.5 and 159. The line of
    /// the skill has 2.64 − 11.5: with 22 for the bow and 22 for the dexterity, the lines rounded
    /// down would already make 35.
    #[tag(unit)]
    #[test]
    fn the_lines_of_a_part_add_up_when_their_exact_values_exceed_it() {
        let points = [("Guided Arrow", 1), ("Multiple Shot", 1)];
        let bow = weapon("sbw", RIGHT, (21, 96));
        let amazon = character(AMAZON, &points, vec![bow]);
        assert_eq!(
            with_kinds(&amazon, "Multiple Shot").1,
            Some(vec![(DamageKind::Physical, 34, 159)])
        );
        assert_eq!(lines_of(&amazon, "Multiple Shot", 3), [(-10, -41)]);
    }

    /// What the skill `name`, at `level`, gives to each damage of `character` with its only weapon.
    fn lines_of(character: &Character, name: &str, level: i64) -> Vec<(i64, i64)> {
        let source = Source::Skill {
            skill_id: id(name),
            level,
        };
        let hit = hits(character, name).weapons.remove(0);
        let parts = hit
            .damage
            .into_iter()
            .flatten()
            .flat_map(|damage| damage.detail);
        parts
            .filter(|part| part.source == source)
            .map(|part| (part.min, part.max))
            .collect()
    }

    /// 20–100 with 100 % of dexterity: 40–200. No percent raises the 10 of normal damage: 50–210, and
    /// the part is 37.5–157.5. The items give 1 of cold and 25 of poison too: 0.75 and 18.75.
    #[tag(unit)]
    #[test]
    fn a_part_of_the_whole_damage_counts_the_normal_damage_and_the_poison() {
        let mut bow = bow();
        let normal = ItemStat {
            id: NORMAL_DAMAGE,
            layer: 0,
            value: 10,
        };
        bow.stats.push(normal);
        let ring = worn(
            "rin",
            6,
            &[
                (COLD_MIN, 0, 1),
                (COLD_MAX, 0, 1),
                (POISON_MIN, 0, 128),
                (POISON_MAX, 0, 128),
                (POISON_LENGTH, 0, 50),
            ],
        );
        let amazon = character(AMAZON, &[("Multiple Shot", 4)], vec![bow, ring]);
        // 37.5 + 0.75 + 18.75 = 57, and 157.5 + 0.75 + 18.75 = 177
        assert_eq!(
            with_kinds(&amazon, "Multiple Shot").1,
            Some(vec![
                (DamageKind::Physical, 38, 157),
                (DamageKind::Cold, 1, 1),
                (DamageKind::Poison, 18, 19),
            ])
        );
        let hit = hits(&amazon, "Multiple Shot").weapons.remove(0);
        let poison = hit.damage.expect("a damage").remove(2);
        assert_eq!(poison.frames, Some(50));
    }

    /// 40–200 with 100 % of dexterity, so 30–150, and 0.75 of cold.
    #[tag(unit)]
    #[test]
    fn a_kind_of_which_the_part_has_no_point_is_left_out() {
        let ring = worn("rin", 6, &[(COLD_MIN, 0, 1), (COLD_MAX, 0, 1)]);
        let amazon = character(AMAZON, &[("Multiple Shot", 4)], vec![bow(), ring]);
        assert_eq!(
            with_kinds(&amazon, "Multiple Shot").1,
            Some(vec![(DamageKind::Physical, 30, 150)])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_formula_can_give_the_attack_rating_and_a_flat_damage_is_raised_like_that_of_the_items() {
        let points = [("Bash", 8), ("Stun", 4), ("Concentrate", 3), ("Berserk", 7)];
        let barbarian = character(BARBARIAN, &points, vec![axe(RIGHT)]);
        // level 10: 50 + 9 × 5 + 4 × 5 = 115 %, 1 + 9 = 10 of flat damage and
        // 15 + 10 × 5 + 3 × 5 = 80 % of attack rating. (20–100 + 10) × 315 %
        assert_eq!(shown(&barbarian, "Bash"), [(Some(873), Some((94, 346)))]);
        // level 6: 8 × 8 = 64 %, and 10 + 6 × 5 + 3 × 5 = 55 %
        assert_eq!(shown(&barbarian, "Stun"), [(Some(751), Some((52, 264)))]);
        let bash = &hits(&barbarian, "Bash").weapons[0];
        let line = Source::Skill {
            skill_id: id("Bash"),
            level: 10,
        };
        let rating = bash.attack_rating.as_ref().expect("an attack rating");
        let of_the_rating = rating.detail.iter().find(|part| part.source == line);
        // 485 × 80 %
        assert_eq!(of_the_rating.map(|part| part.value), Some(388));
        let damage = &bash.damage.as_ref().expect("a damage")[0];
        let of_the_damage = damage.detail.iter().find(|part| part.source == line);
        // 10 and 30–110 × 115 % = 34–126
        assert_eq!(
            of_the_damage.map(|part| (part.min, part.max)),
            Some((44, 136))
        );
        let parts = damage.detail.iter();
        let sums = parts.fold((0, 0), |(min, max), part| (min + part.min, max + part.max));
        assert_eq!(sums, (94, 346));
    }

    #[tag(unit)]
    #[test]
    fn a_part_of_the_damage_is_magic_for_some_skills_of_the_barbarian() {
        let points = [("Bash", 8), ("Concentrate", 3), ("Berserk", 7)];
        let barbarian = character(BARBARIAN, &points, vec![axe(RIGHT)]);
        // level 5: 70 + 4 × 5 + 8 × 5 = 130 %, and 60 + 4 × 10 = 100 %
        assert_eq!(
            shown(&barbarian, "Concentrate"),
            [(Some(970), Some((66, 330)))]
        );
        // the points in Berserk
        let magic = |percent| converted(DamageKind::Magic, percent);
        assert_eq!(hits(&barbarian, "Concentrate").converted, magic(7));
        assert_eq!(hits(&barbarian, "Berserk").converted, magic(100));
        assert_eq!(hits(&barbarian, "Bash").converted, None);
        let points = [("Concentrate", 3)];
        let barbarian = character(BARBARIAN, &points, vec![axe(RIGHT)]);
        assert_eq!(hits(&barbarian, "Concentrate").converted, None);
    }

    /// The falchion has 100 % of strength too.
    #[tag(unit)]
    #[test]
    fn a_skill_with_two_weapons_has_the_values_of_each_one() {
        let points = [
            ("Bash", 8),
            ("Double Swing", 3),
            ("Taunt", 2),
            ("Frenzy", 5),
            ("Berserk", 7),
        ];
        let barbarian = character(BARBARIAN, &points, vec![axe(RIGHT), sword(LEFT)]);
        // level 5: 8 × 10 = 80 %, and 15 + 4 × 5 = 35 %
        assert_eq!(
            shown(&barbarian, "Double Swing"),
            [(Some(654), Some((56, 280))), (Some(654), Some((84, 280)))]
        );
        // level 7: 90 + 6 × 5 + (3 + 2) × 8 = 160 %, and 100 + 6 × 7 = 142 %
        assert_eq!(
            shown(&barbarian, "Frenzy"),
            [
                (Some(1173), Some((72, 360))),
                (Some(1173), Some((108, 360)))
            ]
        );
        let frenzy = hits(&barbarian, "Frenzy");
        assert_eq!(frenzy.converted, converted(DamageKind::Magic, 7));
        let indexes: Vec<_> = frenzy.weapons.iter().map(|hit| hit.index).collect();
        assert_eq!(indexes, [Some(0), Some(1)]);
        // Dragon Claw, level 8: 50 + 7 × 15 = 155 %, and 40 + 7 × 25 = 215 %. Claw Mastery, level
        // 4: 35 + 3 × 4 = 47 % and 30 + 3 × 10 = 60 %. The attributes give 75 % each
        let points = [("Dragon Claw", 6), ("Claw Mastery", 2)];
        let assassin = character(ASSASSIN, &points, vec![claw(RIGHT), claw(LEFT)]);
        let each = (Some(1800), Some((90, 452)));
        assert_eq!(shown(&assassin, "Dragon Claw"), [each, each]);
    }

    /// `descatt` 1, against 2 for Berserk.
    #[tag(unit)]
    #[test]
    fn some_skills_only_show_the_attack_rating_of_the_first_of_two_weapons() {
        let points = [("Concentrate", 3), ("Berserk", 1)];
        let barbarian = character(BARBARIAN, &points, vec![axe(RIGHT), sword(LEFT)]);
        // level 5: 90 % and 100 %
        assert_eq!(
            shown(&barbarian, "Concentrate"),
            [(Some(970), Some((58, 290))), (None, Some((87, 290)))]
        );
        // level 3: 180 % and 130 %
        assert_eq!(
            shown(&barbarian, "Berserk"),
            [
                (Some(1115), Some((76, 380))),
                (Some(1115), Some((114, 380)))
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn leap_attack_deals_a_damage_of_its_own_besides_that_of_the_weapon() {
        let points = [("Leap", 4), ("Leap Attack", 5)];
        let barbarian = character(BARBARIAN, &points, vec![axe(RIGHT)]);
        // level 7: 200 + 6 × 30 + 4 × 10 = 420 %, and 100 + 6 × 20 = 220 %
        assert_eq!(
            shown(&barbarian, "Leap Attack"),
            [(Some(1552), Some((124, 620)))]
        );
        // (10 + 6 × 4) × 140 % = 47, and (20 + 6 × 8) × 140 % = 95
        let own = hits(&barbarian, "Leap Attack")
            .own_damage
            .expect("a damage");
        assert_eq!((own.kind, own.min, own.max), (DamageKind::Physical, 47, 95));
        assert_eq!(own.detail.iter().map(|part| part.max).sum::<i64>(), 95);
        assert_eq!(hits(&barbarian, "Attack").own_damage, None);
    }

    /// Double Throw, level 6: 16 + 5 × 8 + 3 × 8 = 80 %, and 20 + 5 × 10 = 70 %. Throwing Mastery,
    /// level 3: 28 + 2 × 5 = 38 %, and 44 + 2 × 8 = 60 %. Blade Mastery only counts in the hand:
    /// 38 % and 40 + 2 × 8 = 56 %. The attributes give 75 % each.
    #[tag(unit)]
    #[test]
    fn a_thrown_weapon_has_its_damage_when_it_is_thrown_and_the_mastery_of_thrown_weapons() {
        let points = [
            ("Double Throw", 4),
            ("Double Swing", 3),
            ("Throwing Mastery", 1),
        ];
        let two = |points| character(BARBARIAN, points, vec![knife(RIGHT), knife(LEFT)]);
        let barbarian = two(&points);
        let each = (Some(1115), Some((73, 368)));
        assert_eq!(shown(&barbarian, "Double Throw"), [each, each]);
        // 20–100 × (100 + 150 + 38) %, and 485 × 160 %
        let one = (Some(776), Some((57, 288)));
        assert_eq!(shown(&barbarian, "Throw"), [one]);
        assert_eq!(hits(&barbarian, "Throw").weapons[0].index, Some(0));
        assert_eq!(shown(&barbarian, "Left Hand Throw"), [one]);
        assert_eq!(
            hits(&barbarian, "Left Hand Throw").weapons[0].index,
            Some(1)
        );
        // in the hand: 18–94 × 250 %
        assert_eq!(shown(&barbarian, "Attack")[0], (Some(485), Some((45, 235))));
        let blades = two(&[("Blade Mastery", 1)]);
        // 250 %
        assert_eq!(shown(&blades, "Throw"), [(Some(485), Some((50, 250)))]);
        // 18–94 × 288 %, and 485 × 156 %
        assert_eq!(shown(&blades, "Attack")[0], (Some(756), Some((51, 270))));
    }

    /// Wearwolf, level 4: 50 + 3 × 15 = 95 % of attack rating. Wearbear, level 3: 55 + 2 × 15 =
    /// 85 % of damage. The attack rating of the Druid is 470.
    #[tag(unit)]
    #[test]
    fn a_skill_of_a_shape_counts_what_the_shape_gives() {
        let points = [
            ("Wearwolf", 2),
            ("Wearbear", 1),
            ("Feral Rage", 4),
            ("Maul", 3),
            ("Fury", 5),
        ];
        let druid = character(DRUID, &points, vec![axe(RIGHT)]);
        // level 6: 50 + 5 × 5 = 75 %, and 20 + 5 × 10 = 70 %
        assert_eq!(shown(&druid, "Feral Rage"), [(Some(1245), Some((55, 275)))]);
        // level 7: 100 + 6 × 17 = 202 %, and 50 + 6 × 10 = 110 %
        assert_eq!(shown(&druid, "Fury"), [(Some(1433), Some((80, 402)))]);
        // level 5, without a charge: nothing, and 40 + 4 × 15 = 100 %
        assert_eq!(shown(&druid, "Maul"), [(Some(940), Some((57, 285)))]);
        let shape = Source::Skill {
            skill_id: id("Wearwolf"),
            level: 4,
        };
        let fury = &hits(&druid, "Fury").weapons[0];
        let rating = fury.attack_rating.as_ref().expect("an attack rating");
        let line = rating.detail.iter().find(|part| part.source == shape);
        // 470 × 95 %
        assert_eq!(line.map(|part| part.value), Some(446));
    }

    #[tag(unit)]
    #[test]
    fn a_skill_of_a_shape_has_no_value_without_the_shape() {
        let points = [("Fury", 5), ("Wearbear", 1)];
        let druid = character(DRUID, &points, vec![axe(RIGHT)]);
        assert_eq!(selected(&druid, "Fury"), None);
    }

    #[tag(unit)]
    #[test]
    fn the_skills_of_the_warlock_that_hit_with_a_weapon() {
        let points = [
            ("Cleave", 5),
            ("Mirrored Blades", 8),
            ("Hex Purge", 3),
            ("Eldritch Blast", 1),
        ];
        let warlock = character(WARLOCK, &points, vec![axe(RIGHT)]);
        // level 7: 20 + 6 × 5 + (8 + 3 + 1) × 10 = 170 %, and 50 + 6 × 7 = 92 %
        assert_eq!(shown(&warlock, "Cleave"), [(Some(902), Some((74, 370)))]);
        // level 10: 2 + 10 / 5 = 4 attacks of 50 + 70 × 68 / 100 = 97 %: 388 %, and
        // 100 + 9 × 15 = 235 %
        assert_eq!(
            shown(&warlock, "Mirrored Blades"),
            [(Some(1574), Some((117, 588)))]
        );
        let warlock = character(WARLOCK, &points, vec![]);
        for skill in ["Cleave", "Mirrored Blades"] {
            let needed = Some(SelectedSkill::OtherWeaponNeeded);
            assert_eq!(selected(&warlock, skill), needed, "{skill}");
            assert_eq!(hits_if_any(&warlock, skill), None, "{skill}");
        }
    }

    /// The game shows Berserk (`mele`) with both hands empty, and no value for Charged Strike
    /// (`spea`) with a javelin that the character cannot use.
    #[tag(unit)]
    #[test]
    fn a_skill_that_asks_for_a_kind_of_weapon_does_not_work_with_bare_hands() {
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        let bare = |class_id: u8| -> Vec<&str> {
            let names = skills.class_skill_ids(class_id).into_iter();
            let names = names.map(|id| skills.skill(id).expect("a skill").skill.as_str());
            let works = |name: &&str| {
                let shapes = [("Wearwolf", 1)];
                let character = character(class_id, &[&[(*name, 1)], &shapes[..]].concat(), vec![]);
                hits_if_any(&character, name).is_some_and(|hits| hits.weapons[0].index.is_none())
            };
            names.filter(works).collect()
        };
        assert_eq!(bare(AMAZON), Vec::<&str>::new());
        assert_eq!(bare(NECROMANCER), Vec::<&str>::new());
        let paladin = ["Sacrifice", "Zeal", "Charge", "Vengeance", "Conversion"];
        assert_eq!(bare(PALADIN), paladin);
        let barbarian = [
            "Bash",
            "Stun",
            "Leap Attack",
            "Concentrate",
            "Whirlwind",
            "Berserk",
        ];
        assert_eq!(bare(BARBARIAN), barbarian);
        // a weapon that the character cannot use counts as bare hands
        let jab = |strength| {
            let amazon = character(AMAZON, &[("Jab", 1)], vec![worn("hpk", RIGHT, &[])]);
            selected(&Character { strength, ..amazon }, "Jab")
        };
        let needed = Some(SelectedSkill::OtherWeaponNeeded);
        assert_eq!(jab(10), needed);
        assert_ne!(selected(&character(AMAZON, &[], vec![]), "Attack"), needed);
    }

    #[tag(unit)]
    #[test]
    fn a_skill_asks_for_its_weapon() {
        let needs = |class_id, points: &[(&str, u8)], weapons: Vec<Item>, skill: &str| {
            let selected = selected(&character(class_id, points, weapons), skill);
            selected == Some(SelectedSkill::OtherWeaponNeeded)
        };
        let strafe = [("Strafe", 1)];
        assert!(!needs(AMAZON, &strafe, vec![bow()], "Strafe"));
        assert!(needs(AMAZON, &strafe, vec![spear()], "Strafe"));
        assert!(needs(AMAZON, &strafe, vec![], "Strafe"));
        let zeal = [("Zeal", 1)];
        assert!(needs(PALADIN, &zeal, vec![bow()], "Zeal"));
        assert!(!needs(PALADIN, &zeal, vec![], "Zeal"));
        // an exploding potion is thrown, it does not hit
        let potion = |hand| worn("opm", hand, &[]);
        assert!(needs(PALADIN, &[], vec![potion(RIGHT)], "Attack"));
        let paladin = character(PALADIN, &[], vec![potion(RIGHT)]);
        assert_eq!(shown(&paladin, "Throw"), [(Some(485), None)]);
        // both hands
        let swing = [("Double Swing", 1), ("Double Throw", 1)];
        let both = |weapons, skill| needs(BARBARIAN, &swing, weapons, skill);
        assert!(!both(vec![axe(RIGHT), knife(LEFT)], "Double Swing"));
        assert!(both(vec![axe(RIGHT)], "Double Swing"));
        assert!(both(vec![axe(LEFT)], "Double Swing"));
        assert!(both(vec![], "Double Swing"));
        assert!(both(vec![axe(RIGHT), knife(LEFT)], "Double Throw"));
        assert!(both(vec![knife(RIGHT), axe(LEFT)], "Double Throw"));
        // the right hand, or the only weapon, for Throw
        assert!(both(vec![axe(RIGHT), knife(LEFT)], "Throw"));
        assert!(!both(vec![knife(LEFT)], "Throw"));
        // the left hand
        assert!(!both(vec![axe(RIGHT), knife(LEFT)], "Left Hand Throw"));
        assert!(both(vec![knife(RIGHT), axe(LEFT)], "Left Hand Throw"));
        assert!(both(vec![knife(RIGHT)], "Left Hand Throw"));
    }

    #[tag(unit)]
    #[test]
    fn a_weapon_in_the_left_hand_alone_hits() {
        let barbarian = character(BARBARIAN, &[], vec![axe(LEFT)]);
        assert_eq!(shown(&barbarian, "Attack"), [(Some(485), Some((40, 200)))]);
        assert_eq!(hits(&barbarian, "Attack").weapons[0].index, Some(0));
    }

    #[tag(unit)]
    #[test]
    fn a_weapon_that_the_skill_refuses_does_not_hit_beside_another_one() {
        let potion = worn("opm", RIGHT, &[]);
        let barbarian = character(BARBARIAN, &[], vec![potion, axe(LEFT)]);
        // 20–100 × 200 %
        assert_eq!(shown(&barbarian, "Attack"), [(Some(485), Some((40, 200)))]);
        assert_eq!(hits(&barbarian, "Attack").weapons[0].index, Some(1));
    }

    #[tag(unit)]
    #[test]
    fn a_skill_that_an_item_gives_to_any_class_counts() {
        let gives_zeal = worn("rin", 6, &[(ANY_CLASS_SKILL, id("Zeal"), 1)]);
        let druid = character(DRUID, &[], vec![axe(RIGHT), gives_zeal]);
        // level 3: no percent of damage, and 10 + 2 × 10 = 30 %
        assert_eq!(shown(&druid, "Zeal"), [(Some(611), Some((40, 200)))]);
    }

    /// The bow has 20–100 × 200 %. The amulet gives 2 levels, and the attack rating of the
    /// Amazon is 470.
    #[tag(unit)]
    #[test]
    fn an_arrow_adds_its_own_damage_to_that_of_the_bow() {
        let points = [
            ("Magic Arrow", 3),
            ("Fire Arrow", 3),
            ("Cold Arrow", 8),
            ("Ice Arrow", 3),
            ("Exploding Arrow", 5),
        ];
        let amazon = character(AMAZON, &points, vec![bow()]);
        let physical = (DamageKind::Physical, 40, 200);
        // level 5: 10 + 4 × 9 = 46 % and 1 + 4 of physical damage, that no percent raises
        assert_eq!(
            with_kinds(&amazon, "Magic Arrow"),
            (Some(686), Some(vec![(DamageKind::Physical, 45, 205)]))
        );
        // level 5: (1 + 4 × 2) and (4 + 4 × 2) × 160 %, 12 % per point of Exploding Arrow
        assert_eq!(
            with_kinds(&amazon, "Fire Arrow"),
            (Some(686), Some(vec![physical, (DamageKind::Fire, 14, 19)]))
        );
        // level 10: 10 + 9 × 9 = 91 %. 6 + 7 × 4 + 2 × 5 = 44 and 46 half points, with 12 % per
        // point of Ice Arrow: 136 %, 29.9 and 31.3
        assert_eq!(
            with_kinds(&amazon, "Cold Arrow"),
            (Some(897), Some(vec![physical, (DamageKind::Cold, 29, 31)]))
        );
        // level 5: 20 + 4 × 9 = 56 %. 6 + 4 × 6 = 30 and 34, with 8 % per point of Cold Arrow:
        // 164 %, 49.2 and 55.8
        assert_eq!(
            with_kinds(&amazon, "Ice Arrow"),
            (Some(733), Some(vec![physical, (DamageKind::Cold, 49, 55)]))
        );
    }

    #[tag(unit)]
    #[test]
    fn some_arrows_turn_a_part_of_the_physical_damage_into_another_one() {
        let points = [
            ("Magic Arrow", 3),
            ("Fire Arrow", 3),
            ("Cold Arrow", 8),
            ("Ice Arrow", 3),
        ];
        let amazon = character(AMAZON, &points, vec![bow()]);
        let of = |name| hits(&amazon, name).converted;
        // 5 + 4 × 2, 3 + 4 × 2 and 3 + 9 × 2
        assert_eq!(of("Magic Arrow"), converted(DamageKind::Magic, 13));
        assert_eq!(of("Fire Arrow"), converted(DamageKind::Fire, 11));
        assert_eq!(of("Cold Arrow"), converted(DamageKind::Cold, 21));
        assert_eq!(of("Ice Arrow"), None);
        // level 62: 3 + 61 × 2 = 125, never more than the whole
        let amazon = character(AMAZON, &[("Fire Arrow", 60)], vec![bow()]);
        let whole = converted(DamageKind::Fire, 100);
        assert_eq!(hits(&amazon, "Fire Arrow").converted, whole);
    }

    /// Fire Arrow of level 5: 9–12 of fire. The ring gives 10–20 of fire and 50 % more.
    #[tag(unit)]
    #[test]
    fn the_own_damage_of_a_skill_joins_that_of_the_items_in_one_damage_of_its_kind() {
        let ring = worn(
            "rin",
            6,
            &[
                (48, 0, 10),
                (49, 0, 20),
                (329, 0, 50),
                (50, 0, 3),
                (51, 0, 4),
            ],
        );
        let amazon = character(AMAZON, &[("Fire Arrow", 3)], vec![bow(), ring]);
        let hit = hits(&amazon, "Fire Arrow").weapons.remove(0);
        let damages = hit.damage.expect("a damage");
        let kinds: Vec<_> = damages.iter().map(|damage| damage.kind).collect();
        let expected = [
            DamageKind::Physical,
            DamageKind::Fire,
            DamageKind::Lightning,
        ];
        assert_eq!(kinds, expected);
        let part = |source, min, max| DamagePart { source, min, max };
        let skill_id = id("Fire Arrow");
        assert_eq!(
            damages[1],
            Damage {
                kind: DamageKind::Fire,
                // 15 + 13 and 30 + 18
                min: 28,
                max: 48,
                frames: None,
                detail: vec![
                    part(Source::Item { index: 1 }, 10, 20),
                    // 5 + 4 and 10 + 6
                    part(Source::Percent, 9, 16),
                    part(Source::Skill { skill_id, level: 5 }, 9, 12),
                ],
            }
        );
    }

    /// The spear has 20–100 × 200 %.
    #[tag(unit)]
    #[test]
    fn power_strike_adds_lightning_to_the_damage_of_the_weapon() {
        let points = [("Power Strike", 3), ("Charged Strike", 1)];
        let amazon = character(AMAZON, &points, vec![spear()]);
        // level 5: 20 + 4 × 12 = 68 %. 1 and 16 + 4 × 18 = 88, with 14 %: 1.1 and 100.3
        let physical = (DamageKind::Physical, 40, 200);
        let lightning = (DamageKind::Lightning, 1, 100);
        assert_eq!(
            with_kinds(&amazon, "Power Strike"),
            (Some(789), Some(vec![physical, lightning]))
        );
        let amazon = character(AMAZON, &points, vec![bow()]);
        let needed = Some(SelectedSkill::OtherWeaponNeeded);
        assert_eq!(selected(&amazon, "Power Strike"), needed);
    }

    /// Without a charge.
    #[tag(unit)]
    #[test]
    fn a_skill_can_give_the_damage_of_the_weapon_alone() {
        // 20–100 × 200 %, and no percent of attack rating
        let paladin = character(PALADIN, &[("Conversion", 3)], vec![axe(RIGHT)]);
        let whole = vec![(DamageKind::Physical, 40, 200)];
        assert_eq!(with_kinds(&paladin, "Conversion"), (Some(485), Some(whole)));
        // level 5: 25 + 4 × 10 = 65 %, of the first claw only. The attributes give 75 % each
        let names = ["Tiger Strike", "Cobra Strike", "Royal Strike"];
        let points = names.map(|name| (name, 3));
        let assassin = character(ASSASSIN, &points, vec![claw(RIGHT), claw(LEFT)]);
        let damage = Some((50, 250));
        for name in names {
            let expected = [(Some(792), damage), (None, damage)];
            assert_eq!(shown(&assassin, name), expected, "{name}");
        }
    }

    /// Poison Dagger, level 5: 30 + 4 × 20 = 110 %. 18 + 4 × 10 = 58 and 80, HitShift 1, over
    /// 50 + 4 × 10 = 90 frames: 40.8 and 56.25.
    #[tag(unit)]
    #[test]
    fn poison_dagger_has_no_damage_when_the_items_give_a_poison_too() {
        let necromancer = |items| character(NECROMANCER, &[("Poison Dagger", 3)], items);
        let (rating, damage) = with_kinds(&necromancer(vec![knife(RIGHT)]), "Poison Dagger");
        let physical = (DamageKind::Physical, 45, 235);
        let poison = (DamageKind::Poison, 40, 56);
        assert_eq!(damage, Some(vec![physical, poison]));
        // `poisonmindam`, `poisonmaxdam` and `poisonlength`
        let ring = worn("rin", 6, &[(57, 0, 100), (58, 0, 100), (59, 0, 75)]);
        let with_two = necromancer(vec![knife(RIGHT), ring]);
        assert_eq!(with_kinds(&with_two, "Poison Dagger"), (rating, None));
        assert!(rating.is_some());
    }

    /// The three skills keep 96 / 128 of the damage of the weapon: 20–100 × 250 % = 50–250, so
    /// 37.5–187.5. Their
    /// own damage counts in full, without the percents of the weapon. Level 5, and 10 % per point
    /// of the two others: 18–22, 21–50 and 20–22, with 30 %, 30 % and 60 %.
    #[tag(unit)]
    #[test]
    fn the_blades_of_the_assassin_add_their_own_damage_to_a_part_of_that_of_the_weapon() {
        let points = [("Blade Sentinel", 3), ("Blade Shield", 3)];
        let assassin = character(ASSASSIN, &points, vec![claw(RIGHT)]);
        let blades = [("Blade Sentinel", (60, 215)), ("Blade Shield", (64, 252))];
        for (name, damage) in blades {
            assert_eq!(
                shown(&assassin, name),
                [(Some(480), Some(damage))],
                "{name}"
            );
            // the fourth formula of Blade Sentinel is its length: it is not a magic damage
            assert_eq!(hits(&assassin, name).converted, None, "{name}");
        }
        // 5 × 10 = 50 % of attack rating
        let points = [&points[..], &[("Blade Fury", 3)]].concat();
        let assassin = character(ASSASSIN, &points, vec![claw(RIGHT)]);
        let fury = [(Some(720), Some((69, 222)))];
        assert_eq!(shown(&assassin, "Blade Fury"), fury);
    }

    /// The capture of Vara, in memory: bare hands with 81 % of strength, 15–45 of cold and 25 of
    /// poison. The game shows 41–73 for Attack. Blade Shield 31 has 189–218 with 400 %, so 945–1090,
    /// and the hands have 1–2 × 181 % = 1–3. The part is 0.75–2.25 + 11.25–33.75 + 18.75 = 30–54. The
    /// game shows 975–1144. Without the rounding of the hands, the minimum would be 976.
    #[tag(unit)]
    #[test]
    fn blade_shield_with_bare_hands_has_the_damage_that_the_game_shows() {
        let points = ["Blade Sentinel", "Blade Fury", "Blade Shield"].map(|name| (name, 20));
        let ring = [
            (ALL_SKILLS, 0, 9),
            (COLD_MIN, 0, 15),
            (COLD_MAX, 0, 45),
            (POISON_MIN, 0, 128),
            (POISON_MAX, 0, 128),
            (POISON_LENGTH, 0, 50),
        ];
        let assassin = Character {
            strength: 81,
            ..character(ASSASSIN, &points, vec![worn("rin", 6, &ring)])
        };
        assert_eq!(
            with_kinds(&assassin, "Attack").1,
            Some(vec![
                (DamageKind::Physical, 1, 3),
                (DamageKind::Cold, 15, 45),
                (DamageKind::Poison, 25, 25),
            ])
        );
        assert_eq!(
            with_kinds(&assassin, "Blade Shield").1,
            Some(vec![
                (DamageKind::Physical, 946, 1092),
                (DamageKind::Cold, 11, 34),
                (DamageKind::Poison, 18, 18),
            ])
        );
    }

    /// The bow has 20–100 × 200 %, and the attack rating of the Amazon is 470.
    #[tag(unit)]
    #[test]
    fn an_arrow_that_explodes_adds_the_damage_of_its_explosion_to_that_of_the_bow() {
        let points = [
            ("Fire Arrow", 3),
            ("Exploding Arrow", 3),
            ("Immolation Arrow", 3),
            ("Cold Arrow", 8),
            ("Freezing Arrow", 3),
        ];
        let amazon = character(AMAZON, &points, vec![bow()]);
        let physical = (DamageKind::Physical, 40, 200);
        // level 5: 20 + 4 × 9 = 56 %. 5 + 4 × 6 = 29 and 13 + 4 × 7 = 41, with 14 % per point of
        // Fire Arrow: 142 %, 41.2 and 58.2
        assert_eq!(
            with_kinds(&amazon, "Exploding Arrow"),
            (Some(733), Some(vec![physical, (DamageKind::Fire, 41, 58)]))
        );
        // level 5: 30 + 4 × 9 = 66 %. 12 + 4 × 12 = 60 and 71, with 10 % per point of Exploding
        // Arrow: 130 %, 78 and 92.3. The fire that it leaves on the ground is not counted
        assert_eq!(
            with_kinds(&amazon, "Immolation Arrow"),
            (Some(780), Some(vec![physical, (DamageKind::Fire, 78, 92)]))
        );
        // level 5: 40 + 4 × 9 = 76 %. 40 + 4 × 10 = 80 and 90, with 12 % per point of Cold Arrow:
        // 196 %, 156.8 and 176.4
        assert_eq!(
            with_kinds(&amazon, "Freezing Arrow"),
            (
                Some(827),
                Some(vec![physical, (DamageKind::Cold, 156, 176)])
            )
        );
    }

    /// Blade Warp, level 5: 8 + 4 × 3 = 20 and 22, with 24 % per point of Echoing Strike and of
    /// Mirrored Blades: 172 %, 34.4 and 37.8. It takes nothing from the weapon, but asks for one.
    #[tag(unit)]
    #[test]
    fn a_spell_can_ask_for_a_weapon() {
        let points = [
            ("Blade Warp", 3),
            ("Echoing Strike", 2),
            ("Mirrored Blades", 1),
        ];
        let blade_warp = |weapons| selected(&character(WARLOCK, &points, weapons), "Blade Warp");
        let part = |source, min, max| DamagePart { source, min, max };
        let synergy = |name, points| Source::Synergy {
            skill_id: id(name),
            points,
        };
        let skill_id = id("Blade Warp");
        let magic = Damage {
            kind: DamageKind::Magic,
            min: 34,
            max: 37,
            frames: None,
            detail: vec![
                part(Source::Skill { skill_id, level: 5 }, 20, 22),
                part(synergy("Echoing Strike", 2), 9, 10),
                // 4.8 and 5.28
                part(synergy("Mirrored Blades", 1), 5, 5),
            ],
        };
        let spell = Some(SelectedSkill::Spell(vec![magic]));
        assert_eq!(blade_warp(vec![axe(RIGHT)]), spell);
        for weapons in [vec![], vec![bow()]] {
            assert_eq!(blade_warp(weapons), Some(SelectedSkill::OtherWeaponNeeded));
        }
    }

    /// The game shows no value either when the weapon is in red. The military pick asks for 49 of
    /// strength.
    #[tag(unit)]
    #[test]
    fn blade_warp_has_no_value_with_a_weapon_that_the_character_cannot_use() {
        let blade_warp = |strength| {
            let items = vec![worn("mpi", RIGHT, &[])];
            let warlock = character(WARLOCK, &[("Blade Warp", 3)], items);
            selected(
                &Character {
                    strength,
                    ..warlock
                },
                "Blade Warp",
            )
        };
        assert_eq!(blade_warp(48), Some(SelectedSkill::OtherWeaponNeeded));
        assert!(matches!(blade_warp(49), Some(SelectedSkill::Spell(_))));
    }

    /// The table gives Thorns a minimum damage, without a maximum nor an element.
    #[tag(unit)]
    #[test]
    fn thorns_has_no_value() {
        let paladin = character(PALADIN, &[("Thorns", 5)], vec![axe(RIGHT)]);
        assert_eq!(selected(&paladin, "Thorns"), None);
    }

    /// Vengeance, level 5: 20 + 4 × 10 = 60 %. 70 + 4 × 6 = 94 %, 2 % per point of Salvation and
    /// 10 % per point of the resistance to the element: 116 %, 106 % and 96 % of 40–200.
    #[tag(unit)]
    #[test]
    fn vengeance_adds_a_part_of_the_physical_damage_as_fire_cold_and_lightning() {
        let points = [
            ("Vengeance", 3),
            ("Resist Fire", 2),
            ("Resist Cold", 1),
            ("Salvation", 1),
        ];
        let paladin = character(PALADIN, &points, vec![axe(RIGHT)]);
        let physical = (DamageKind::Physical, 40, 200);
        let cold = (DamageKind::Cold, 42, 212);
        let lightning = (DamageKind::Lightning, 38, 192);
        assert_eq!(
            with_kinds(&paladin, "Vengeance"),
            (
                Some(776),
                Some(vec![physical, (DamageKind::Fire, 46, 232), cold, lightning])
            )
        );
        // 10–20 of fire and 50 % more: 15–30, and 116 % × 150 % of 40–200 = 69.6–348
        let ring = worn("rin", 6, &[(48, 0, 10), (49, 0, 20), (329, 0, 50)]);
        let paladin = character(PALADIN, &points, vec![axe(RIGHT), ring]);
        let (_, damages) = with_kinds(&paladin, "Vengeance");
        let fire = (DamageKind::Fire, 84, 378);
        assert_eq!(damages, Some(vec![physical, fire, cold, lightning]));
    }

    /// Charged Strike, level 5: 1 and 30 + 4 × 12 = 78, with 14 % per point of Lightning Strike
    /// and of Power Strike: 142 %, 110.7. Lightning Strike, level 4: 1 and 25 + 3 × 10 = 55, with
    /// 11 % per point of Charged Strike and of Power Strike: 144 %, 79.2. No synergy raises the 1.
    #[tag(unit)]
    #[test]
    fn the_lightning_of_some_strikes_is_apart_from_the_hit_of_the_spear() {
        let points = [
            ("Charged Strike", 3),
            ("Lightning Strike", 2),
            ("Power Strike", 1),
        ];
        let own = |amazon: &Character, name| {
            let own = hits(amazon, name).own_damage.expect("a damage");
            (own.kind, own.min, own.max)
        };
        let physical = (DamageKind::Physical, 40, 200);
        let amazon = character(AMAZON, &points, vec![spear()]);
        for (name, max) in [("Charged Strike", 110), ("Lightning Strike", 79)] {
            assert_eq!(with_kinds(&amazon, name), (None, Some(vec![physical])));
            assert_eq!(own(&amazon, name), (DamageKind::Lightning, 1, max));
        }
        // 10–20 of lightning and 50 % more: 15–30 for the hit, and 1.5–166.1 for the bolts
        let ring = worn("rin", 6, &[(50, 0, 10), (51, 0, 20), (330, 0, 50)]);
        let amazon = character(AMAZON, &points, vec![spear(), ring]);
        let of_the_ring = (DamageKind::Lightning, 15, 30);
        assert_eq!(
            with_kinds(&amazon, "Charged Strike"),
            (None, Some(vec![physical, of_the_ring]))
        );
        let bolts = (DamageKind::Lightning, 1, 166);
        assert_eq!(own(&amazon, "Charged Strike"), bolts);
        // the percent of the element raises the minimum
        let ring = worn("rin", 6, &[(LIGHTNING_PERCENT, 0, 100)]);
        let amazon = character(AMAZON, &points, vec![spear(), ring]);
        let bolts = (DamageKind::Lightning, 2, 221);
        assert_eq!(own(&amazon, "Charged Strike"), bolts);
        let amazon = character(AMAZON, &points, vec![bow()]);
        let needed = Some(SelectedSkill::OtherWeaponNeeded);
        assert_eq!(selected(&amazon, "Charged Strike"), needed);
    }

    /// Without a charge. Level 5: 25 + 4 × 10 = 65 %. The attributes give 75 % each.
    #[tag(unit)]
    #[test]
    fn the_elemental_charges_hit_with_the_whole_damage_of_one_or_two_claws() {
        let names = ["Fists of Fire", "Claws of Thunder", "Blades of Ice"];
        let points = names.map(|name| (name, 3));
        // 10–20 of fire, that count too
        let ring = || worn("rin", 6, &[(48, 0, 10), (49, 0, 20)]);
        let assassin =
            |weapons: Vec<Item>| character(ASSASSIN, &points, [weapons, vec![ring()]].concat());
        let physical = (DamageKind::Physical, 50, 250);
        let whole = vec![physical, (DamageKind::Fire, 10, 20)];
        let each = (Some(792), Some(whole));
        let of_the_claws = |weapons: Vec<Item>, name: &str| -> Vec<_> {
            let weapons = hits(&assassin(weapons), name).weapons.into_iter();
            weapons.map(rating_and_damages).collect()
        };
        for name in names {
            let two = of_the_claws(vec![claw(RIGHT), claw(LEFT)], name);
            assert_eq!(two, [each.clone(), each.clone()], "{name}");
            for hand in [RIGHT, LEFT] {
                let one = of_the_claws(vec![claw(hand)], name);
                assert_eq!(one, std::slice::from_ref(&each), "{name}");
            }
            for weapons in [vec![], vec![axe(RIGHT)]] {
                let needed = Some(SelectedSkill::OtherWeaponNeeded);
                assert_eq!(selected(&assassin(weapons), name), needed, "{name}");
            }
        }
    }

    /// Javelin (6–14 thrown, 1–5 in the hand) of 20–100 when it is thrown, that each point of
    /// strength and of dexterity raises by 0.75 %.
    fn javelin() -> Item {
        weapon("jav", RIGHT, (14, 86))
    }

    /// The own damage of the skill `name` of `character`, shown apart from its hits: its kind, its
    /// bounds and its length.
    fn own_damage(character: &Character, name: &str) -> (DamageKind, i64, i64, Option<i64>) {
        let own = hits(character, name).own_damage.expect("a damage");
        (own.kind, own.min, own.max, own.seconds())
    }

    /// The javelin has 20–100 × 250 %.
    #[tag(unit)]
    #[test]
    fn the_own_damage_of_the_skill_of_a_javelin_is_apart_from_that_of_the_throw() {
        let points = [
            ("Poison Javelin", 3),
            ("Plague Javelin", 3),
            ("Lightning Fury", 3),
            ("Power Strike", 5),
        ];
        let amazon = character(AMAZON, &points, vec![javelin()]);
        let physical = (DamageKind::Physical, 50, 250);
        // level 5, no percent. 32 + 4 × 16 = 96 and 112 in 256ths, with 12 % per point of Plague
        // Javelin: 136 %, 130 and 152 at each of the 200 + 4 × 50 = 400 frames
        assert_eq!(
            with_kinds(&amazon, "Poison Javelin"),
            (Some(470), Some(vec![physical]))
        );
        let poison = (DamageKind::Poison, 203, 237, Some(16));
        assert_eq!(own_damage(&amazon, "Poison Javelin"), poison);
        // level 5: 30 + 4 × 9 = 66 %. 12 + 4 × 8 = 44 and 50, HitShift 3, with 14 % per point of
        // Poison Javelin: 142 %, 499 and 568 at each of the 75 + 4 × 5 = 95 frames
        assert_eq!(
            with_kinds(&amazon, "Plague Javelin"),
            (Some(780), Some(vec![physical]))
        );
        let poison = (DamageKind::Poison, 185, 210, Some(3));
        assert_eq!(own_damage(&amazon, "Plague Javelin"), poison);
        // level 5: 1 and 40 + 4 × 20 = 120, with 1 % per point of Power Strike
        assert_eq!(
            with_kinds(&amazon, "Lightning Fury"),
            (None, Some(vec![physical]))
        );
        let lightning = (DamageKind::Lightning, 1, 126, None);
        assert_eq!(own_damage(&amazon, "Lightning Fury"), lightning);
        let amazon = character(AMAZON, &points, vec![knife(RIGHT)]);
        let needed = Some(SelectedSkill::OtherWeaponNeeded);
        assert_eq!(selected(&amazon, "Lightning Fury"), needed);
    }

    /// The capture of Eikrop, in memory: a weapon of 80–102 with 110 % of strength and 145 % of the
    /// items, and 1–5 of lightning. The game shows 285–367 for Attack.
    ///
    /// Echoing Strike 27 has 127–194 with 200 %, so 381–582, and 116 / 128 of the weapon, 72–92.
    /// 453–674 × 355 % = 1608.15–2392.7, and 0.91–4.53 of lightning. The game shows 1609–2397.
    #[tag(unit)]
    #[test]
    fn echoing_strike_raises_its_own_damage_with_a_part_of_that_of_the_weapon() {
        let points = ["Echoing Strike", "Mirrored Blades", "Blade Warp"].map(|name| (name, 20));
        let ring = [
            (ALL_SKILLS, 0, 5),
            (ENHANCED_MIN, 0, 145),
            (ENHANCED_MAX, 0, 145),
            (LIGHTNING_MIN, 0, 1),
            (LIGHTNING_MAX, 0, 5),
        ];
        let items = vec![weapon("hax", RIGHT, (77, 96)), worn("rin", 6, &ring)];
        let warlock = Character {
            strength: 110,
            ..character(WARLOCK, &points, items)
        };
        assert_eq!(
            with_kinds(&warlock, "Attack").1,
            Some(vec![
                (DamageKind::Physical, 284, 362),
                (DamageKind::Lightning, 1, 5),
            ])
        );
        assert_eq!(
            with_kinds(&warlock, "Echoing Strike").1,
            Some(vec![
                (DamageKind::Physical, 1608, 2393),
                (DamageKind::Lightning, 1, 4),
            ])
        );
        let detail = hits(&warlock, "Echoing Strike").weapons.remove(0).damage;
        let detail = detail.expect("a damage").remove(0).detail;
        let of_a_skill = |name: &str| {
            let is = |part: &&DamagePart| {
                matches!(part.source, Source::Skill { skill_id, .. }
                | Source::Synergy { skill_id, .. } if skill_id == id(name))
            };
            let parts: Vec<&DamagePart> = detail.iter().filter(is).collect();
            assert_eq!(parts.len(), 1, "{name}");
            (parts[0].min, parts[0].max)
        };
        // its 127–194 less the 8–10 of the weapon that it leaves, then 100 % for each other skill
        assert_eq!(of_a_skill("Echoing Strike"), (119, 184));
        assert_eq!(of_a_skill("Mirrored Blades"), (127, 194));
        assert_eq!(of_a_skill("Blade Warp"), (127, 194));
    }

    /// With 10 points in Mirrored Blades, the screen gives 16 × 3 × 2 = 96 % of the damage. Level 5:
    /// 20–32 with 50 % are 30–48, and the part of the axe is 18–90. 48–138 × 200 % × 96 % is
    /// 92.16–264.96. The part of 11 of fire is 9.97 × 96 % = 9.57.
    #[tag(unit)]
    #[test]
    fn the_percent_of_the_screen_of_echoing_strike_applies_to_its_whole_damage() {
        let points = [("Echoing Strike", 3), ("Mirrored Blades", 10)];
        let ring = worn("rin", 6, &[(FIRE_MIN, 0, 11), (FIRE_MAX, 0, 11)]);
        let warlock = character(WARLOCK, &points, vec![axe(RIGHT), ring]);
        assert_eq!(
            with_kinds(&warlock, "Echoing Strike"),
            (
                Some(705),
                Some(vec![
                    (DamageKind::Physical, 92, 265),
                    (DamageKind::Fire, 9, 9),
                ])
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_missile_that_adds_the_damage_of_the_weapon_asks_for_one() {
        let bare = character(ASSASSIN, &[("Blade Fury", 3)], vec![]);
        let needed = Some(SelectedSkill::OtherWeaponNeeded);
        assert_eq!(selected(&bare, "Blade Fury"), needed);
        let warlock = character(WARLOCK, &[("Echoing Strike", 3)], vec![]);
        assert_eq!(selected(&warlock, "Echoing Strike"), needed);
        let amazon = |weapons| character(AMAZON, &[("Lightning Bolt", 3)], weapons);
        for weapons in [vec![], vec![spear()]] {
            assert_eq!(selected(&amazon(weapons), "Lightning Bolt"), needed);
        }
    }

    /// Tanya, in memory: a short spear of 2–14, 10–23 when it is thrown, with 62 of strength,
    /// `dexterity`, and `max_damage` on her belt. Her items give 19–54 of cold, 1–75 of lightning
    /// and 21 % of lightning skill damage, and 12 levels to her skills.
    fn tanya(dexterity: u32, max_damage: i32) -> Character {
        let points = [
            ("Charged Strike", 20),
            ("Lightning Strike", 20),
            ("Power Strike", 20),
            ("Lightning Fury", 20),
            ("Lightning Bolt", 12),
            ("Plague Javelin", 1),
            // Lightning Bolt, which Plague Javelin asks for, asks for it
            ("Poison Javelin", 1),
        ];
        let ring = [
            (ALL_SKILLS, 0, 10),
            (COLD_MIN, 0, 19),
            (COLD_MAX, 0, 54),
            (LIGHTNING_MIN, 0, 1),
            (LIGHTNING_MAX, 0, 75),
            (LIGHTNING_PERCENT, 0, 21),
        ];
        let items = vec![
            weapon("ssp", RIGHT, (0, 1)),
            worn("lbl", 8, &[(MAX_DAMAGE, 0, max_damage)]),
            worn("rin", 6, &ring),
        ];
        Character {
            strength: 62,
            dexterity,
            ..character(AMAZON, &points, items)
        }
    }

    /// The only hit of the skill `name` of `character` as the game shows it, the sum of the damages
    /// of every kind.
    fn sum_of_the_kinds(character: &Character, name: &str) -> (i64, i64) {
        let (rating, damages) = with_kinds(character, name);
        assert_eq!(rating, None);
        let damages = damages.expect("a damage").into_iter();
        damages.fold((0, 0), |sum, (_, min, max)| (sum.0 + min, sum.1 + max))
    }

    /// Four captures of the game. The percents of the spear are 225 with 106 of dexterity, and 214
    /// with 91.
    #[tag(unit)]
    #[test]
    fn charged_strike_has_the_two_values_that_the_game_shows() {
        // 1 and 772 with 728 % of synergies and 21 %: 1.21 and 6191
        for (character, hit) in [(tanya(106, 10), (24, 198)), (tanya(91, 0), (24, 173))] {
            assert_eq!(sum_of_the_kinds(&character, "Charged Strike"), hit);
            let own = hits(&character, "Charged Strike").own_damage;
            let own = own.expect("a damage");
            assert_eq!(
                (own.kind, own.min, own.max),
                (DamageKind::Lightning, 1, 6191)
            );
            let lines = own.detail.iter().map(|part| part.min);
            assert_eq!(lines.collect::<Vec<_>>(), [1, 0, 0, 0, 0]);
        }
    }

    /// The poison of the items stays in the hit, with its own length. 128 in 256ths over 50 frames.
    #[tag(unit)]
    #[test]
    fn the_poison_of_the_items_does_not_change_the_own_poison_of_a_javelin() {
        let poison = [
            (POISON_MIN, 0, 128),
            (POISON_MAX, 0, 128),
            (POISON_LENGTH, 0, 50),
        ];
        let items = vec![javelin(), worn("rin", 6, &poison)];
        let amazon = character(AMAZON, &[("Poison Javelin", 3)], items);
        let physical = (DamageKind::Physical, 50, 250);
        assert_eq!(
            with_kinds(&amazon, "Poison Javelin"),
            (
                Some(470),
                Some(vec![physical, (DamageKind::Poison, 25, 25)])
            )
        );
        // level 5, without a synergy: 96 and 112 at each of the 400 frames
        let own = (DamageKind::Poison, 150, 175, Some(16));
        assert_eq!(own_damage(&amazon, "Poison Javelin"), own);
    }

    /// Three captures of the game, with 91 of dexterity: 21–49 when the spear is thrown, with the
    /// cold and the lightning of the items.
    #[tag(unit)]
    #[test]
    fn the_javelins_have_the_two_values_that_the_game_shows() {
        let amazon = tanya(91, 0);
        let sum = |name| {
            let damages = with_kinds(&amazon, name).1.expect("a damage").into_iter();
            damages.fold((0, 0), |sum, (_, min, max)| (sum.0 + min, sum.1 + max))
        };
        let (lightning, poison) = (DamageKind::Lightning, DamageKind::Poison);
        for (name, hit, own) in [
            ("Lightning Fury", (41, 193), (lightning, 1, 2414, None)),
            ("Plague Javelin", (41, 193), (poison, 711, 740, Some(5))),
            ("Lightning Strike", (24, 173), (lightning, 1, 4919, None)),
        ] {
            assert_eq!(sum(name), hit, "{name}");
            assert_eq!(own_damage(&amazon, name), own, "{name}");
        }
    }

    /// Four captures of the game. The own lightning is 1–532 with 240 % and 21 %, so 1–2188.
    /// The cold of the items does not count, and nor does the 21 % for their lightning.
    #[tag(unit)]
    #[test]
    fn lightning_bolt_has_the_damage_that_the_game_shows() {
        // 10–33 × 225 % = 22–74, then 22 + 1 + 1 and 74 + 75 + 2188 with 96 / 128
        let with_the_belt = tanya(106, 10);
        assert_eq!(
            sum_of_the_kinds(&with_the_belt, "Lightning Bolt"),
            (18, 1752)
        );
        // 10–23 × 214 % = 21–49, then 21 + 1 + 1 and 49 + 75 + 2188
        let without = tanya(91, 0);
        assert_eq!(sum_of_the_kinds(&without, "Lightning Bolt"), (17, 1734));
        assert_eq!(
            with_kinds(&with_the_belt, "Lightning Bolt").1,
            Some(vec![
                (DamageKind::Physical, 17, 55),
                (DamageKind::Lightning, 1, 1697),
            ])
        );
        // the whole physical damage becomes lightning
        let lightning = converted(DamageKind::Lightning, 100);
        assert_eq!(hits(&with_the_belt, "Lightning Bolt").converted, lightning);
        // it is thrown: nothing in the left hand counts, and the weapon is the one of the hit
        assert_eq!(
            hits(&with_the_belt, "Lightning Bolt").weapons[0].index,
            Some(0)
        );
    }

    /// The lightning of an aura counts like that of the items. Holy Shock 6 of an item gives 1–290.
    #[tag(unit)]
    #[test]
    fn the_lightning_of_an_aura_counts_in_lightning_bolt() {
        let holy_shock = id("Holy Shock");
        let mut amazon = tanya(106, 10);
        let ring = worn("rin", 7, &[(ITEM_AURA, holy_shock, 6)]);
        amazon.items.push(ring);
        let choice = AuraChoice {
            others: [(AuraOrigin::Item, holy_shock)].into(),
            ..AuraChoice::default()
        };
        let kind = GameKind::Warlock;
        let bolt = id("Lightning Bolt");
        let selected = character_selected_skill(kind, &amazon, WeaponSet::First, &choice, bolt);
        let hit = hits_of(selected).expect("a hit").weapons.remove(0);
        let damages = hit.damage.expect("a damage");
        let damages = damages.iter().map(|damage| (damage.min, damage.max));
        // 22 + 1 + 1 + 1 and 74 + 75 + 290 + 2188 with 96 / 128: 18.75 and 1970.25
        let sum = damages.fold((0, 0), |sum, (min, max)| (sum.0 + min, sum.1 + max));
        assert_eq!(sum, (18, 1970));
    }

    /// The only damage of the spell `name` of `character`: its kind, its minimum and its maximum,
    /// to which its lines add up.
    fn spell_bounds(character: &Character, name: &str) -> Option<Bounds> {
        bounds_of(selected(character, name))
    }

    /// The bounds of the only damage of the spell `selected`, whose detail adds up to them.
    fn bounds_of(selected: Option<SelectedSkill>) -> Option<Bounds> {
        match selected {
            Some(SelectedSkill::Spell(damages)) => {
                assert_eq!(damages.len(), 1);
                let Damage {
                    kind,
                    min,
                    max,
                    ref detail,
                    ..
                } = damages[0];
                let lines = detail.iter();
                let sums = lines.fold((0, 0), |(min, max), part| (min + part.min, max + part.max));
                assert_eq!(sums, (min, max));
                Some((kind, min, max))
            }
            _ => None,
        }
    }

    /// Holy Fire, level 5: 2 + 4 = 6 and 6 + 4 × 2 = 14 half points, with 21 % per point of Resist
    /// Fire and 10 % per point of Salvation: 152 %, 4.5 and 10.6. The maximum is doubled from its
    /// whole points. What the aura adds to the attack does not count, nor does the weapon.
    #[tag(unit)]
    #[test]
    fn an_aura_has_the_damage_that_it_deals_around_its_bearer() {
        let points = [("Holy Fire", 3), ("Resist Fire", 2), ("Salvation", 1)];
        for weapons in [vec![], vec![axe(RIGHT)]] {
            let paladin = character(PALADIN, &points, weapons);
            let fire = Some((DamageKind::Fire, 4, 20));
            assert_eq!(spell_bounds(&paladin, "Holy Fire"), fire);
        }
        // 50 % more for the fire: 6.8 and 15.9
        let ring = worn("rin", 6, &[(48, 0, 10), (49, 0, 20), (329, 0, 50)]);
        let paladin = character(PALADIN, &points, vec![ring]);
        let fire = Some((DamageKind::Fire, 6, 30));
        assert_eq!(spell_bounds(&paladin, "Holy Fire"), fire);
        // level 3: 8 + 2 × 4 = 16 and 24, with 7 % per point of Cleansing: 17.1 and 25.6
        let paladin = character(PALADIN, &[("Sanctuary", 1), ("Cleansing", 1)], vec![]);
        let magic = Some((DamageKind::Magic, 17, 50));
        assert_eq!(spell_bounds(&paladin, "Sanctuary"), magic);
        assert_eq!(spell_bounds(&paladin, "Attack"), None);
    }

    /// Holy Shock, level 3: 1 and 10 + 2 × 6 = 22.
    #[tag(unit)]
    #[test]
    fn an_aura_that_an_item_gives_to_another_class_has_no_synergy() {
        let gives_holy_shock = worn("rin", 6, &[(ANY_CLASS_SKILL, id("Holy Shock"), 1)]);
        let druid = character(DRUID, &[], vec![gives_holy_shock]);
        let lightning = Some((DamageKind::Lightning, 1, 44));
        assert_eq!(spell_bounds(&druid, "Holy Shock"), lightning);
    }

    /// The aura `name` that an item gives when equipped, at `level`.
    fn aura_of_an_item(name: &str, level: i32) -> (i32, i32, i32) {
        (ITEM_AURA, id(name), level)
    }

    /// The auras of the items of `character` with a damage around it: the skill, the level and the
    /// bounds, `own` being the aura of its right button and `chosen` those of its items that are
    /// switched on. The detail adds up to the bounds.
    fn item_auras(
        character: &Character,
        weapon_set: WeaponSet,
        own: Option<&str>,
        chosen: &[&str],
    ) -> Vec<(i32, i64, Bounds)> {
        let choice = AuraChoice {
            own: match weapon_set {
                WeaponSet::First => [own.map(id), None],
                WeaponSet::Second => [None, own.map(id)],
            },
            others: chosen
                .iter()
                .map(|name| (AuraOrigin::Item, id(name)))
                .collect(),
            ..AuraChoice::default()
        };
        let [expansion, warlock] = [GameKind::Expansion, GameKind::Warlock]
            .map(|kind| character_item_auras(kind, character, weapon_set, &choice));
        assert_eq!(expansion, warlock);
        let auras = expansion.into_iter();
        auras
            .map(|aura| {
                let bounds = bounds_of(Some(aura.values)).expect("a spell");
                (aura.skill_id, aura.level, bounds)
            })
            .collect()
    }

    /// A Sorceress with a helm and a shield of the weapon set II that give Holy Shock 15 each.
    ///
    /// Holy Shock 15: 1 and 10 + 7 × 6 + 7 × 8 = 108. Holy Shock 30: 1 and 10 + 7 × 6 + 8 × 8 +
    /// 6 × 10 + 6 × 12 + 2 × 15 = 278. No synergy.
    fn with_holy_shock(points: &[(&str, u8)], more: Vec<Item>) -> Character {
        let holy_shock = aura_of_an_item("Holy Shock", 15);
        let mut items = vec![
            worn("cap", 1, &[holy_shock]),
            worn("buc", 12, &[holy_shock]),
        ];
        items.extend(more);
        character(SORCERESS, points, items)
    }

    /// Lightning Mastery 32: 50 + 31 × 12 = 422 %, and 6 % of the ring. 1 × 5.28 = 5.28 and
    /// 278 × 5.28 = 1467.8, twice 1467. With the weapon set I, Lightning Mastery 33: 440 %.
    /// 1 × 5.4 = 5.4 and 108 × 5.4 = 583.2, twice 583.
    #[tag(unit)]
    #[test]
    fn an_aura_of_the_items_has_its_damage_around_the_character_with_each_weapon_set() {
        let more = vec![
            worn("rin", 6, &[(LIGHTNING_PERCENT, 0, 6)]),
            worn("ssd", RIGHT, &[(ALL_SKILLS, 0, 1)]),
        ];
        let sorceress = with_holy_shock(&[("Lightning Mastery", 30)], more);
        let chosen = ["Holy Shock"];
        let auras = |weapon_set| item_auras(&sorceress, weapon_set, None, &chosen);
        let lightning =
            |level, min, max| vec![(id("Holy Shock"), level, (DamageKind::Lightning, min, max))];
        assert_eq!(auras(WeaponSet::First), lightning(15, 5, 1166));
        assert_eq!(auras(WeaponSet::Second), lightning(30, 5, 2934));
        // switched off
        assert_eq!(item_auras(&sorceress, WeaponSet::Second, None, &[]), vec![]);
        // without a mastery nor a percent
        let sorceress = with_holy_shock(&[], vec![]);
        assert_eq!(
            item_auras(&sorceress, WeaponSet::Second, None, &chosen),
            lightning(30, 1, 556)
        );
    }

    /// The hit of `character` with a skill `name` that hits once, its weapon set II shown.
    fn hit_with_the_second_set(character: &Character, name: &str, choice: &AuraChoice) -> SkillHit {
        let [expansion, warlock] = [GameKind::Expansion, GameKind::Warlock].map(|kind| {
            let set = WeaponSet::Second;
            let selected = character_selected_skill(kind, character, set, choice, id(name));
            hits_of(selected).expect("a skill that hits")
        });
        assert_eq!(expansion, warlock);
        assert_eq!(expansion.weapons.len(), 1);
        expansion.weapons[0].clone()
    }

    /// The Sorceress of two captures of the game, who throws a knife with Holy Shock 30 of her items.
    /// Lightning Mastery 32 gives 422 % and her ring 6 %. Fire Mastery 7 gives 72 %. The flat bonuses
    /// of the ring and of the knife, made up, give the physical damage and the attack rating of the
    /// first capture.
    fn sorceress_of_the_captures() -> Character {
        let ring = worn(
            "rin",
            6,
            &[
                (FIRE_MIN, 0, 140),
                (FIRE_MAX, 0, 270),
                (LIGHTNING_MIN, 0, 1),
                (LIGHTNING_MAX, 0, 75),
                (LIGHTNING_PERCENT, 0, 6),
                // 128 / 256 per frame over 100 frames
                (POISON_MIN, 0, 128),
                (POISON_MAX, 0, 128),
                (POISON_LENGTH, 0, 100),
                (ATTACK_RATING, 0, 721),
                (NORMAL_DAMAGE, 0, 2),
            ],
        );
        // the strength and the dexterity give 151 %: 4 + 107 and 9 + 193, × 2.51, then 2 more
        let knife = weapon("tkf", 11, (107, 193));
        let points = [
            ("Lightning Mastery", 30),
            ("Fire Mastery", 5),
            ("Enchant", 7),
            ("Warmth", 5),
        ];
        Character {
            strength: 102,
            ..with_holy_shock(&points, vec![ring, knife])
        }
    }

    /// The attack rating and the damages of a throw of [`sorceress_of_the_captures`], `timed` being
    /// active.
    fn thrown_by_the_sorceress(timed: &[&str]) -> (i64, Vec<Damage>) {
        let choice = AuraChoice {
            others: [(AuraOrigin::Item, id("Holy Shock"))].into(),
            timed: timed.iter().map(|name| id(name).into()).collect(),
            ..AuraChoice::default()
        };
        let sorceress = sorceress_of_the_captures();
        let hit = hit_with_the_second_set(&sorceress, "Throw", &choice);
        let rating = hit.attack_rating.expect("an attack rating");
        (rating.value, hit.damage.expect("a damage"))
    }

    /// The kind and the bounds of each damage.
    fn bounds_of_each(damages: &[Damage]) -> Vec<Bounds> {
        let damages = damages.iter();
        damages
            .map(|damage| (damage.kind, damage.min, damage.max))
            .collect()
    }

    /// The game shows an attack rating of 1171 and a damage of 580 to 48K.
    ///
    /// Holy Shock 30 adds 1 and 278 × 5.28 × 6 = 8807. With the 1–75 of the ring, 2 × 5.28 = 10.56 and
    /// 8882 × 5.28 = 46896.96. The fire of the ring: 140 × 1.72 = 240.8 and 270 × 1.72 = 464.4.
    #[tag(unit)]
    #[test]
    fn the_percent_of_the_element_counts_twice_in_the_damage_that_holy_shock_adds() {
        let (rating, damages) = thrown_by_the_sorceress(&[]);
        assert_eq!(rating, 1171);
        assert_eq!(
            bounds_of_each(&damages),
            [
                (DamageKind::Physical, 280, 509),
                (DamageKind::Fire, 240, 464),
                (DamageKind::Lightning, 10, 46896),
                (DamageKind::Poison, 50, 50),
            ]
        );
        assert_eq!(totals(&damages), (580, 47919));
        let part = |source, min, max| DamagePart { source, min, max };
        let of_the_aura = Source::Aura {
            skill_id: id("Holy Shock"),
            level: 30,
            origin: AuraOrigin::Item,
        };
        let of_the_mastery = Source::Skill {
            skill_id: id("Lightning Mastery"),
            level: 32,
        };
        assert_eq!(
            damages[2].detail,
            [
                part(Source::Item { index: 2 }, 1, 75),
                part(Source::Percent, 0, 532),
                part(of_the_mastery, 8, 37482),
                part(of_the_aura, 1, 8807),
            ]
        );
    }

    /// The sum of the damages, as the line of the game shows it.
    fn totals(damages: &[Damage]) -> (i64, i64) {
        let damages = damages.iter();
        damages.fold((0, 0), |(min, max), damage| {
            (min + damage.min, max + damage.max)
        })
    }

    /// With Enchant 9, the game shows an attack rating of 2248 and a damage of 673 to 48K. The tooltip
    /// of the skill gives 92 % of attack rating and 54–79 of fire: 22 and 32, with 45 % for the 5 points
    /// of Warmth, then 72 %: 54.87 and 79.8.
    ///
    /// (140 + 54) × 1.72 = 333.68 and (270 + 79) × 1.72 = 600.28.
    #[tag(unit)]
    #[test]
    fn the_percent_of_the_element_counts_twice_in_the_damage_of_enchant() {
        let (rating, damages) = thrown_by_the_sorceress(&["Enchant"]);
        assert_eq!(rating, 2248);
        assert_eq!(bounds_of_each(&damages)[1], (DamageKind::Fire, 333, 600));
        assert_eq!(totals(&damages), (673, 48055));
        // the mastery raises the sum: 194 × 0.72 = 139.68 and 349 × 0.72 = 251.28
        let of_the_skill = |name, level, min, max| DamagePart {
            source: Source::Skill {
                skill_id: id(name),
                level,
            },
            min,
            max,
        };
        assert_eq!(
            damages[1].detail[1..],
            [
                of_the_skill("Fire Mastery", 7, 139, 251),
                of_the_skill("Enchant", 9, 54, 79),
            ]
        );
    }

    /// Holy Fire 5, with a synergy of 52 %: 1167 and 2723 256ths. With 50 %, 1750 and 4084, six times:
    /// 41 and 95, then 61 and 142. Holy Freeze 5, with
    /// a synergy of 7 %: 1643 and 1917. With 50 %, 2464 and 2875, five times: 48 and 56, then 72 and 84.
    #[tag(unit)]
    #[test]
    fn the_percent_of_the_element_counts_twice_for_the_other_elemental_auras() {
        let points = [
            ("Holy Fire", 3),
            ("Resist Fire", 2),
            ("Salvation", 1),
            ("Holy Freeze", 3),
        ];
        let with_a_percent = |stat: i32| {
            let ring = worn("rin", 6, &[(stat, 0, 50)]);
            character(PALADIN, &points, vec![ring])
        };
        let added = |stat, aura| {
            let choice = AuraChoice {
                own: [None, Some(id(aura))],
                ..AuraChoice::default()
            };
            let hit = hit_with_the_second_set(&with_a_percent(stat), "Attack", &choice);
            let damages = hit.damage.expect("a damage");
            assert_eq!(damages.len(), 2);
            (damages[1].kind, damages[1].min, damages[1].max)
        };
        let fire = added(FIRE_PERCENT, "Holy Fire");
        assert_eq!(fire, (DamageKind::Fire, 61, 142));
        let cold = added(COLD_PERCENT, "Holy Freeze");
        assert_eq!(cold, (DamageKind::Cold, 72, 84));
    }

    /// The lines of the whole 1467: 278 of the aura, 16.68 of the ring and 1173.16 of the mastery,
    /// so 278, 16 and 1173. Each one is then doubled.
    #[tag(unit)]
    #[test]
    fn the_detail_of_an_aura_of_the_items_names_it_the_items_and_the_mastery() {
        let ring = worn("rin", 6, &[(LIGHTNING_PERCENT, 0, 6)]);
        let sorceress = with_holy_shock(&[("Lightning Mastery", 30)], vec![ring]);
        let choice = AuraChoice {
            others: [(AuraOrigin::Item, id("Holy Shock"))].into(),
            ..AuraChoice::default()
        };
        let set = WeaponSet::Second;
        let auras = character_item_auras(GameKind::Warlock, &sorceress, set, &choice);
        assert_eq!(auras.len(), 1);
        let part = |source, min, max| DamagePart { source, min, max };
        let skill = |name, level| Source::Skill {
            skill_id: id(name),
            level,
        };
        let lightning = Damage {
            kind: DamageKind::Lightning,
            min: 5,
            max: 2934,
            frames: None,
            detail: vec![
                part(skill("Holy Shock", 30), 1, 556),
                part(Source::Percent, 0, 32),
                part(skill("Lightning Mastery", 32), 4, 2346),
            ],
        };
        assert_eq!(auras[0].values, SelectedSkill::Spell(vec![lightning]));
    }

    /// The helm gives Holy Shock 5, and the amulet adds 2 levels to the skill of the character.
    #[tag(unit)]
    #[test]
    fn the_highest_level_of_an_aura_of_the_items_and_of_the_right_button_acts() {
        let helm = || worn("cap", 1, &[aura_of_an_item("Holy Shock", 5)]);
        let with_points = |points| {
            let points = [("Holy Shock", points), ("Resist Lightning", 1)];
            let paladin = character(PALADIN, &points, vec![helm()]);
            let own = Some("Holy Shock");
            [WeaponSet::First, WeaponSet::Second]
                .map(|set| item_auras(&paladin, set, own, &["Holy Shock"]))
        };
        // level 5: 1 and 10 + 4 × 6 = 34, 12 % for Resist Lightning: 1.12 and 38.08
        let of_the_items = vec![(id("Holy Shock"), 5, (DamageKind::Lightning, 1, 76))];
        assert_eq!(with_points(2), [of_the_items.clone(), of_the_items.clone()]);
        assert_eq!(with_points(3), [vec![], vec![]]);
        assert_eq!(with_points(4), [vec![], vec![]]);
        // another aura on the button
        let points = [("Holy Fire", 20), ("Resist Lightning", 1)];
        let paladin = character(PALADIN, &points, vec![helm()]);
        assert_eq!(
            item_auras(
                &paladin,
                WeaponSet::First,
                Some("Holy Fire"),
                &["Holy Shock"]
            ),
            of_the_items
        );
    }

    /// Sanctuary 3: 8 + 2 × 4 = 16 and 24. No choice offers it: it changes no value of the sheet.
    #[tag(unit)]
    #[test]
    fn sanctuary_of_an_item_always_acts() {
        let sword = worn("ssd", RIGHT, &[aura_of_an_item("Sanctuary", 3)]);
        let auras = |points: &[(&str, u8)], own| {
            let paladin = character(PALADIN, points, vec![sword.clone()]);
            item_auras(&paladin, WeaponSet::First, own, &[])
        };
        let of_the_item = vec![(id("Sanctuary"), 3, (DamageKind::Magic, 16, 48))];
        assert_eq!(auras(&[], None), of_the_item);
        assert_eq!(auras(&[("Sanctuary", 1)], None), of_the_item);
        assert_eq!(auras(&[("Sanctuary", 1)], Some("Sanctuary")), vec![]);
    }

    #[tag(unit)]
    #[test]
    fn an_aura_of_an_item_without_a_damage_around_its_bearer_is_left_out() {
        let names = ["Fanaticism", "Conviction", "Thorns"];
        let auras = names.map(|name| aura_of_an_item(name, 12));
        let paladin = character(PALADIN, &[], vec![worn("cap", 1, &auras)]);
        assert_eq!(item_auras(&paladin, WeaponSet::First, None, &names), vec![]);
    }

    /// Fire Bolt, level 3: 6 + 2 × 3 and 12 + 2 × 3 half points.
    #[tag(unit)]
    #[test]
    fn a_spell_has_its_damage_whatever_the_weapon() {
        let source = Source::Skill {
            skill_id: id("Fire Bolt"),
            level: 3,
        };
        let (min, max) = (6, 9);
        let fire = Damage {
            kind: DamageKind::Fire,
            min,
            max,
            frames: None,
            detail: vec![DamagePart { source, min, max }],
        };
        let spell = Some(SelectedSkill::Spell(vec![fire]));
        for weapons in [vec![], vec![axe(RIGHT)]] {
            let sorceress = character(SORCERESS, &[("Fire Bolt", 1)], weapons);
            assert_eq!(selected(&sorceress, "Fire Bolt"), spell);
        }
    }

    /// What each skill of the classes that has a calculation of its damage gives, with a weapon
    /// that it accepts, a shield and boots, and in a shape that it asks for. A skill that has a
    /// value for the first time shows here, and so does a new skill of the game.
    #[tag(unit)]
    #[test]
    fn the_class_skills_that_have_a_value_are_these() {
        let results = |kind: GameKind| -> Vec<String> {
            let skills = SkillsAndClasses::game(kind);
            let mut lists = std::collections::BTreeMap::<(u32, &str), Vec<&str>>::new();
            for class_id in 0..8 {
                for skill_id in skills.class_skill_ids(class_id) {
                    let screen = skills.skill_screen(skill_id);
                    let Some(calculation) = screen.and_then(|screen| screen.damage) else {
                        continue;
                    };
                    let name = skills.skill(skill_id).expect("a skill").skill.as_str();
                    let result = best_result(kind, class_id, skill_id, name);
                    lists.entry((calculation, result)).or_default().push(name);
                }
            }
            let line = |((number, result), names): ((u32, &str), Vec<&str>)| {
                format!("{number} {result}: {}", names.join(", "))
            };
            lists.into_iter().map(line).collect()
        };
        assert_eq!(results(GameKind::Expansion), EXPANSION);
        assert_eq!(results(GameKind::Warlock), WARLOCK_KIND);
    }

    const EXPANSION: [&str; 25] = [
        "1 weapon: Whirlwind, Maul",
        "5 spell: Fire Bolt, Charged Bolt, Ice Bolt, Telekinesis, Frost Nova, Ice \
            Blast, Fire Ball, Nova, Lightning, Shiver Armor, Chain Lightning, Glacial \
            Spike, Meteor, Thunder Storm, Blizzard, Chilling Armor, Hydra, Frozen Orb, \
            Teeth, Poison Explosion, Bone Spear, Poison Nova, Bone Spirit, Holy Bolt, Fist \
            of the Heavens, War Cry, Molten Boulder, Eruption, Twister, Shock Wave, \
            Volcano, Tornado, Armageddon, Hurricane, Fire Trauma, Psychic Hammer, Shock \
            Field, Lightning Sentry, Mind Blast, Death Sentry",
        "5 weapon: Magic Arrow, Fire Arrow, Cold Arrow, Power Strike, Ice Arrow, Poison \
            Dagger, Conversion, Fire Claws, Tiger Strike, Blade Sentinel, Cobra Strike, Blade Shield",
        "6 nothing: Thorns",
        "6 weapon: Exploding Arrow, Immolation Arrow, Freezing Arrow",
        "7 weapon: Jab, Multiple Shot, Impale, Guided Arrow, Strafe, Fend, Sacrifice, Zeal, Charge, \
            Bash, Stun, Concentrate, Berserk, Feral Rage, Fury",
        "8 damage per second: Inferno, Arctic Blast, Inferno Sentry",
        "9 damage per second: Blaze, Fire Wall, Firestorm",
        "10 shield: Smite",
        "11 weapon: Vengeance",
        "12 spell: Blessed Hammer",
        "13 weapon: Double Throw",
        "14 nothing: Hunger",
        "15 boots: Dragon Talon, Dragon Flight",
        "16 boots: Dragon Tail",
        "17 weapon: Charged Strike, Lightning Strike",
        "18 weapon: Royal Strike",
        "19 weapon: Double Swing, Frenzy, Dragon Claw",
        "20 weapon: Fists of Fire, Claws of Thunder, Blades of Ice",
        "21 weapon: Lightning Bolt",
        "22 weapon: Poison Javelin, Plague Javelin, Lightning Fury",
        "23 weapon: Rabies",
        "24 weapon: Blade Fury",
        "25 spell: Holy Fire, Holy Freeze, Holy Shock, Sanctuary",
        "26 weapon: Leap Attack",
    ];
    const WARLOCK_KIND: [&str; 30] = [
        "1 weapon: Whirlwind, Maul",
        "5 nothing: Enhanced Entropy",
        "5 spell: Fire Bolt, Charged Bolt, Ice Bolt, Telekinesis, Frost Nova, Ice \
            Blast, Fire Ball, Nova, Lightning, Shiver Armor, Chain Lightning, Glacial \
            Spike, Meteor, Thunder Storm, Blizzard, Chilling Armor, Hydra, Frozen Orb, \
            Teeth, Poison Explosion, Bone Spear, Poison Nova, Bone Spirit, Holy Bolt, Fist \
            of the Heavens, War Cry, Molten Boulder, Eruption, Twister, Shock Wave, \
            Volcano, Tornado, Armageddon, Hurricane, Fire Trauma, Psychic Hammer, Shock \
            Field, Lightning Sentry, Mind Blast, Death Sentry, Eldritch Blast, Ring of \
            Fire, Apocalypse",
        "5 weapon: Magic Arrow, Fire Arrow, Cold Arrow, Power Strike, Ice Arrow, Poison \
            Dagger, Conversion, Fire Claws, Tiger Strike, Blade Sentinel, Cobra Strike, Blade Shield",
        "6 nothing: Thorns",
        "6 spell: Blade Warp",
        "6 weapon: Exploding Arrow, Immolation Arrow, Freezing Arrow",
        "7 weapon: Jab, Multiple Shot, Impale, Guided Arrow, Strafe, Fend, Sacrifice, Zeal, Charge, \
            Bash, Stun, Concentrate, Berserk, Feral Rage, Fury, Cleave, Mirrored Blades",
        "8 damage per second: Inferno, Arctic Blast, Inferno Sentry",
        "9 damage per second: Blaze, Fire Wall, Firestorm",
        "10 shield: Smite",
        "11 weapon: Vengeance",
        "12 spell: Blessed Hammer",
        "13 weapon: Double Throw",
        "14 nothing: Hunger",
        "15 boots: Dragon Talon, Dragon Flight",
        "16 boots: Dragon Tail",
        "17 weapon: Charged Strike, Lightning Strike",
        "18 weapon: Royal Strike",
        "19 weapon: Double Swing, Frenzy, Dragon Claw",
        "20 weapon: Fists of Fire, Claws of Thunder, Blades of Ice",
        "21 weapon: Lightning Bolt",
        "22 weapon: Poison Javelin, Plague Javelin, Lightning Fury",
        "23 spell: Blood Boil",
        "23 weapon: Rabies",
        "24 weapon: Blade Fury",
        "25 spell: Holy Fire, Holy Freeze, Holy Shock, Sanctuary",
        "26 weapon: Leap Attack",
        "27 damage per second: Miasma Bolt, Flame Wave, Miasma Chains, Abyss",
        "28 weapon: Echoing Strike",
    ];

    /// What the skill `name`, of `class_id`, gives with the first weapons, or the shield, and
    /// the first shape that it accepts. The character wears boots.
    fn best_result(kind: GameKind, class_id: u8, skill_id: i32, name: &str) -> &'static str {
        let shapes: [&[(&str, u8)]; 3] = [&[], &[("Wearwolf", 1)], &[("Wearbear", 1)]];
        let weapons = [
            vec![axe(RIGHT), axe(LEFT)],
            vec![knife(RIGHT), knife(LEFT)],
            vec![claw(RIGHT), claw(LEFT)],
            vec![spear()],
            vec![bow()],
            vec![javelin()],
            vec![worn("pa9", LEFT, &[])],
        ];
        let choice = AuraChoice::default();
        for shape in shapes {
            for weapons in &weapons {
                let points = [&[(name, 1)], shape].concat();
                let boots = worn("xtb", 9, &[]);
                let items = [&weapons[..], &[boots]].concat();
                let character = character(class_id, &points, items);
                let set = WeaponSet::First;
                match character_selected_skill(kind, &character, set, &choice, skill_id) {
                    Some(SelectedSkill::Spell(_)) => return "spell",
                    Some(SelectedSkill::Lasting(_)) => return "damage per second",
                    Some(SelectedSkill::Hits(hits)) => {
                        assert!(hits.weapons[0].damage.is_some(), "{name}");
                        // none with bare hands
                        let index = hits.weapons[0].index;
                        return match index.map(|index| character.items[index].code.as_str()) {
                            Some("pa9") => "shield",
                            Some("xtb") => "boots",
                            _ => "weapon",
                        };
                    }
                    Some(SelectedSkill::OtherWeaponNeeded) | None => {}
                }
            }
        }
        "nothing"
    }

    #[tag(unit)]
    #[test]
    fn a_skill_whose_calculation_is_not_known_has_no_value() {
        let druid = character(DRUID, &[("Hunger", 5), ("Wearwolf", 1)], vec![axe(RIGHT)]);
        assert_eq!(selected(&druid, "Hunger"), None);
        let points = [("Might", 5)];
        let paladin = character(PALADIN, &points, vec![axe(RIGHT)]);
        let skills = points.iter().map(|&(name, _)| name);
        // a skill without a point, of another class, of no class, and a hit that the screen
        // does not show
        let others = ["Zeal", "Bash", "Goatman Berserk", "Kick", "Left Hand Swing"];
        for name in skills.chain(others) {
            let choice = AuraChoice::default();
            let kind = GameKind::Warlock;
            assert_eq!(
                character_selected_skill(kind, &paladin, WeaponSet::First, &choice, id(name),),
                None,
                "{name}"
            );
        }
        for unknown in [-1, 100_000] {
            let choice = AuraChoice::default();
            let kind = GameKind::Expansion;
            assert_eq!(
                character_selected_skill(kind, &paladin, WeaponSet::First, &choice, unknown,),
                None
            );
        }
    }
}
