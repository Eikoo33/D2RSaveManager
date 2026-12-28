//! The details by source of the reference characters (`backend/testdata/saves/`) and of their
//! mercenaries: the lines of each one add up exactly to the value shown.

use std::fs;
use std::path::Path;

use d2r_core::game_mode::GameKind;
use d2r_core::language::Language;
use d2r_core::placement::attributes::WeaponSet;
use d2r_core::skills_and_classes::SkillsAndClasses;
use d2r_core::statistics::advanced::{
    AdvancedLine, character_advanced_lines, mercenary_advanced_lines,
};
use d2r_core::statistics::attack::{
    AttackRating, character_attack_rating, mercenary_attack_rating,
};
use d2r_core::statistics::auras::{
    AuraChoice, AuraOrigin, AvailableAura, available_auras, available_mercenary_auras,
};
use d2r_core::statistics::damage::{Damage, character_damage, mercenary_damage};
use d2r_core::statistics::defense::{character_defense, mercenary_defense};
use d2r_core::statistics::mercenary_skills::mercenary_skills;
use d2r_core::statistics::selected_skill::{
    SelectedSkill, SkillOptions, character_selected_skill, mercenary_selected_skill,
};
use d2r_core::statistics::skills::character_skills;
use d2r_core::statistics::two_weapons::{HeldWeapon, character_two_weapons, mercenary_two_weapons};
use d2r_core::statistics::with_skills::{
    ValueWithSkills, WithSkills, character_with_skills, mercenary_with_skills,
};
use d2r_core::statistics::{
    Breakdown, Contribution, StatValues, character_breakdown, character_statistics,
    mercenary_breakdown, mercenary_statistics,
};
use d2r_save::character::{Character, read_d2s};
use d2r_test_tag::tag;

/// The kind of game whose tables read the reference characters.
const KIND: GameKind = GameKind::Warlock;

/// Attack, Throw and Left Hand Throw, that every character has.
const BASIC_ATTACKS: [i32; 3] = [0, 2, 4];
/// Smite, the only skill whose values depend on Holy Shield.
const SMITE: i32 = 97;

/// The walk through the details.
#[derive(Default)]
struct Walk {
    /// Where the walk is: a character, a weapon set, an aura.
    place: String,
    /// The number of details checked.
    checked: usize,
}

impl Walk {
    /// Checks the lines `lines` of the value `name` of bounds `value`: they add up to it, and none
    /// is empty.
    fn check(&mut self, name: &str, value: [i64; 2], lines: &[(String, [i64; 2])]) {
        self.checked += 1;
        let sum = [0, 1].map(|bound| lines.iter().map(|(_, part)| part[bound]).sum::<i64>());
        let place = &self.place;
        assert_eq!(sum, value, "{place}, {name}: {lines:?}");
        let is_empty = |(_, part): &(String, [i64; 2])| *part == [0, 0];
        assert!(!lines.iter().any(is_empty), "{place}, {name}: {lines:?}");
    }

    /// Checks the detail `detail` of `value`.
    fn value(&mut self, name: &str, value: i64, detail: &[Contribution]) {
        let line = |part: &Contribution| (format!("{:?}", part.source), [part.value; 2]);
        let lines: Vec<(String, [i64; 2])> = detail.iter().map(line).collect();
        self.check(name, [value; 2], &lines);
    }

    fn damage(&mut self, name: &str, damage: &Damage) {
        let lines: Vec<(String, [i64; 2])> = damage
            .detail
            .iter()
            .map(|part| (format!("{:?}", part.source), [part.min, part.max]))
            .collect();
        let name = format!("{name} {:?}", damage.kind);
        self.check(&name, [damage.min, damage.max], &lines);
    }

    fn damages(&mut self, name: &str, damages: Option<&Vec<Damage>>) {
        for damage in damages.into_iter().flatten() {
            self.damage(name, damage);
        }
    }

    fn with_skill(&mut self, name: &str, value: Option<&ValueWithSkills>) {
        if let Some(value) = value {
            self.value(name, value.value, &value.detail);
        }
    }

    fn rating(&mut self, rating: &AttackRating) {
        self.value("attack rating", rating.with_items, &rating.detail);
    }

    fn advanced(&mut self, lines: &[AdvancedLine]) {
        for line in lines {
            let name = format!("{} {}", line.stat, line.layer);
            self.value(&name, line.value, &line.detail);
        }
    }

    /// Checks the lines of every value of the block of the statistics.
    fn statistics(&mut self, values: &StatValues, details: &Breakdown) {
        for (name, value, detail) in [
            ("strength", values.strength, &details.strength),
            ("dexterity", values.dexterity, &details.dexterity),
            ("life", values.life, &details.life),
            ("attack speed", values.attack_speed, &details.attack_speed),
            ("cast rate", values.cast_rate, &details.cast_rate),
            ("hit recovery", values.hit_recovery, &details.hit_recovery),
            ("run walk", values.run_walk, &details.run_walk),
            ("block rate", values.block_rate, &details.block_rate),
            ("magic find", values.magic_find, &details.magic_find),
            ("gold find", values.gold_find, &details.gold_find),
            ("reduced", values.damage_reduced, &details.damage_reduced),
            (
                "reduced percent",
                values.damage_reduced_percent,
                &details.damage_reduced_percent,
            ),
            (
                "magic reduced",
                values.magic_damage_reduced,
                &details.magic_damage_reduced,
            ),
        ] {
            self.value(name, value, detail);
        }
        for (name, value, detail) in [
            ("vitality", values.vitality, &details.vitality),
            ("energy", values.energy, &details.energy),
            ("mana", values.mana, &details.mana),
            ("stamina", values.stamina, &details.stamina),
        ] {
            assert_eq!(value.is_some(), detail.is_some(), "{name}");
            for (value, detail) in value.iter().zip(detail) {
                self.value(name, *value, detail);
            }
        }
        let resistances = values.resistances.zip(details.resistances.clone());
        resistances.map(|(values, details)| {
            for (value, detail) in values.iter().zip(&details) {
                self.value("resistance", i64::from(*value), detail);
            }
        });
        let maximums = values.max_resistances;
        maximums
            .zip(details.max_resistances.clone())
            .map(|(value, detail)| self.value("maximum resistance", value, &detail));
    }

    fn with_skills(&mut self, values: Option<&WithSkills>) {
        if let Some(values) = values {
            values.resistances.clone().map(|values| {
                for value in values.iter().flatten() {
                    self.with_skill("resistance with the skills", Some(value));
                }
            });
            values.max_resistances.clone().map(|value| {
                self.with_skill("maximum resistance with the skills", value.as_ref());
            });
            self.with_skill("stamina with the skills", values.stamina.as_ref());
            self.with_skill("defense with the skills", values.defense.as_ref());
            self.with_skill("rating with the skills", values.attack_rating.as_ref());
            self.damages("damage with the skills", values.damage.as_ref());
            self.advanced(&values.advanced);
        }
    }

    fn two_weapons(&mut self, weapons: Option<&[HeldWeapon; 2]>) {
        for weapon in weapons.into_iter().flatten() {
            self.rating(&weapon.attack_rating);
            self.damages("damage of a weapon", Some(&weapon.damage));
            if let Some(with_skills) = &weapon.with_skills {
                let rating = with_skills.attack_rating.as_ref();
                self.with_skill("rating of a weapon with the skills", rating);
                let damage = with_skills.damage.as_ref();
                self.damages("damage of a weapon with the skills", damage);
            }
        }
    }

    fn skill(&mut self, skill_id: i32, selected: Option<&SelectedSkill>) {
        let name = format!("skill {skill_id}");
        match selected {
            Some(SelectedSkill::Hits(hits)) => {
                for hit in &hits.weapons {
                    self.with_skill(&name, hit.attack_rating.as_ref());
                    self.damages(&name, hit.damage.as_ref());
                }
                if let Some(own) = &hits.own_damage {
                    self.damage(&name, own);
                }
            }
            Some(SelectedSkill::Spell(damages)) => self.damages(&name, Some(damages)),
            Some(SelectedSkill::Lasting(spell)) => {
                self.damage(&name, &spell.per_second);
                if let Some(hit) = &spell.hit {
                    self.damage(&name, hit);
                }
            }
            Some(SelectedSkill::OtherWeaponNeeded) | None => {}
        }
    }
}

/// No aura, the auras of the others, then those with each aura of the character itself.
fn choices(available: &[AvailableAura]) -> Vec<AuraChoice> {
    let of_the_others = AuraChoice::by_default(available);
    let own = available
        .iter()
        .filter(|aura| aura.origin == AuraOrigin::Own)
        .map(|aura| AuraChoice {
            own: [Some(aura.skill_id); 2],
            ..of_the_others.clone()
        });
    [AuraChoice::default(), of_the_others.clone()]
        .into_iter()
        .chain(own)
        .collect()
}

/// Walks through the details of `character` with `weapon_set`, `index` in its values.
fn walk_the_character(
    walk: &mut Walk,
    character: &Character,
    (index, weapon_set): (usize, WeaponSet),
) {
    let values = &character_statistics(KIND, character).equipped[index];
    walk.statistics(values, &character_breakdown(KIND, character)[index]);
    let lines = character_advanced_lines(KIND, character, weapon_set, Language::En);
    walk.advanced(&lines);
    let defense = character_defense(KIND, character, weapon_set, values.dexterity);
    walk.value("defense", defense.with_items, &defense.detail);
    walk.rating(&character_attack_rating(KIND, character, weapon_set));
    let damage = character_damage(KIND, character, weapon_set);
    walk.damages("damage", damage.as_ref());
    let levels = character_skills(KIND, SkillsAndClasses::game(KIND), character, weapon_set);
    let learned = levels.class.iter().chain(&levels.items);
    let learned = learned.map(|skill| (skill.skill_id, false));
    let basic_attacks = BASIC_ATTACKS.map(|skill_id| (skill_id, false));
    let skills: Vec<(i32, bool)> = learned
        .chain(basic_attacks)
        .chain([(SMITE, true)])
        .collect();
    for choice in choices(&available_auras(KIND, character, weapon_set)) {
        let place = walk.place.clone();
        walk.place += &format!(", {choice:?}");
        let with_skills = character_with_skills(KIND, character, weapon_set, &choice, Language::En);
        walk.with_skills(with_skills.as_ref());
        let two_weapons = character_two_weapons(KIND, character, weapon_set, &choice);
        walk.two_weapons(two_weapons.as_ref());
        for &(skill_id, holy_shield) in &skills {
            let options = SkillOptions {
                holy_shield,
                ..SkillOptions::default()
            };
            let selected =
                character_selected_skill(KIND, character, weapon_set, &choice, skill_id, options);
            walk.skill(skill_id, selected.as_ref());
        }
        walk.place = place;
    }
}

/// Walks through the details of the mercenary of `character`, which uses `weapon_set`.
fn walk_the_mercenary(walk: &mut Walk, character: &Character, weapon_set: WeaponSet) {
    let Some(values) = mercenary_statistics(KIND, character) else {
        return;
    };
    let details = mercenary_breakdown(KIND, character).expect("a known mercenary");
    walk.statistics(&values.equipped, &details);
    let lines = mercenary_advanced_lines(KIND, character, Language::En);
    walk.advanced(&lines.expect("a known mercenary"));
    let [base, equipped] = [&values.base, &values.equipped].map(|values| values.dexterity);
    let defense = mercenary_defense(KIND, character, base, equipped).expect("a known mercenary");
    walk.value("defense", defense.with_items, &defense.detail);
    walk.rating(&mercenary_attack_rating(KIND, character).expect("a known mercenary"));
    let damage = mercenary_damage(KIND, character);
    walk.damages("damage", damage.as_ref());
    let skills = mercenary_skills(KIND, character);
    let skills: Vec<i32> = skills.iter().map(|skill| skill.skill_id).collect();
    for choice in choices(&available_mercenary_auras(KIND, character, weapon_set)) {
        let place = walk.place.clone();
        walk.place += &format!(", {choice:?}");
        let with_skills = mercenary_with_skills(KIND, character, weapon_set, &choice, Language::En);
        walk.with_skills(with_skills.as_ref());
        let two_weapons = mercenary_two_weapons(KIND, character, weapon_set, &choice);
        walk.two_weapons(two_weapons.as_ref());
        for &skill_id in &skills {
            let selected = mercenary_selected_skill(KIND, character, weapon_set, &choice, skill_id);
            walk.skill(skill_id, selected.as_ref());
        }
        walk.place = place;
    }
}

#[tag(integration)]
#[test]
fn the_lines_of_every_detail_of_every_reference_save_add_up_to_its_value() {
    let saves = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/saves");
    let mut walk = Walk::default();
    let mut characters = 0;
    let files = fs::read_dir(saves).expect("the reference saves");
    let files = files.map(|file| file.expect("a file").path());
    for path in files.filter(|path| path.extension().is_some_and(|extension| extension == "d2s")) {
        let character = read_d2s(&fs::read(&path).expect("a file")).expect("a reference save");
        characters += 1;
        for set in [(0, WeaponSet::First), (1, WeaponSet::Second)] {
            walk.place = format!("{}, {:?}", character.name, set.1);
            walk_the_character(&mut walk, &character, set);
            walk.place += ", mercenary";
            walk_the_mercenary(&mut walk, &character, set.1);
        }
    }
    assert_eq!((characters, walk.checked > 4_500), (19, true));
}
