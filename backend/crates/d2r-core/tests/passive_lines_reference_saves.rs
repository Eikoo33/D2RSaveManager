//! What the passive skills of the reference characters give that no value of their sheet shows.

use std::path::Path;

use d2r_core::game_mode::GameKind;
use d2r_core::language::Language;
use d2r_core::placement::attributes::WeaponSet;
use d2r_core::skills_and_classes::SkillsAndClasses;
use d2r_core::statistics::passive_lines::character_passive_lines;
use d2r_core::string_table::StringTable;
use d2r_save::character::{Character, read_d2s};
use d2r_test_tag::tag;

/// The character of the reference save `name`.
fn character(name: &str) -> Character {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/saves")
        .join(format!("{name}.d2s"));
    read_d2s(&std::fs::read(path).expect("a reference save")).expect("a readable save")
}

/// The passive skills of the reference save `name` with `weapon_set`, each one as
/// "<name> <level>: <line>, <line>".
fn shown(name: &str, weapon_set: WeaponSet) -> Vec<String> {
    let character = character(name);
    let kind = GameKind::describing(character.game_version);
    let names = SkillsAndClasses::game(kind);
    character_passive_lines(kind, &character, weapon_set, Language::En)
        .into_iter()
        .map(|skill| {
            let name = names.skill_name(StringTable::game(), skill.skill_id, Language::En);
            format!("{name} {}: {}", skill.level, skill.lines.join(", "))
        })
        .collect()
}

#[tag(integration)]
#[test]
fn the_passive_skills_of_an_amazon_count_with_both_weapon_sets() {
    for weapon_set in [WeaponSet::First, WeaponSet::Second] {
        assert_eq!(
            shown("Valhara", weapon_set),
            [
                "Critical Strike 15: 63% chance",
                "Dodge 7: 42% chance",
                "Avoid 7: 50% chance",
                "Evade 7: 42% chance",
                "Pierce 8: 65% chance",
            ]
        );
    }
}

#[tag(integration)]
#[test]
fn the_passive_skills_of_a_barbarian_follow_the_weapon_and_the_levels_of_the_set() {
    assert_eq!(
        shown("Picsou", WeaponSet::First),
        [
            "Blade Mastery 6: 19% Chance of Critical Strike",
            "Increased Speed 6: Run/Walk Speed: +30%",
        ]
    );
    assert_eq!(
        shown("Picsou", WeaponSet::Second),
        ["Increased Speed 8: Run/Walk Speed: +33%"]
    );
}

#[tag(integration)]
#[test]
fn the_passive_skills_of_an_assassin_ask_for_her_claws() {
    assert_eq!(
        shown("Anjali", WeaponSet::First),
        [
            "Claw Mastery 7: 14% Chance of Critical Strike",
            "Weapon Block 7: 46% chance",
        ]
    );
    assert!(shown("Anjali", WeaponSet::Second).is_empty());
}
