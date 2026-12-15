//! Skill levels of the reference characters (`backend/testdata/saves/`), from the points
//! invested read in the save and the skill bonuses of their active items
//! (`d2r_core::statistics::skills`).

use std::path::Path;

use d2r_core::codec_tables::CodecTables;
use d2r_core::placement::attributes::WeaponSet;
use d2r_core::skills_and_classes::SkillsAndClasses;
use d2r_core::statistics::skills::{CharacterSkills, character_skills};
use d2r_core::statistics::{Contribution, Source};
use d2r_save::character::{Character, read_d2s};

/// Reads a character of `backend/testdata/saves/`.
fn read(name: &str) -> Character {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/saves")
        .join(name);
    read_d2s(&std::fs::read(&path).unwrap()).unwrap()
}

/// The skill levels of `character` with the items of `weapon_set`.
fn skills(character: &Character, weapon_set: WeaponSet) -> CharacterSkills {
    character_skills(
        CodecTables::game(),
        SkillsAndClasses::game(),
        character,
        weapon_set,
    )
}

/// The points invested in the skill `skill_id` among `skills`, its level and its parts.
fn level(skills: &CharacterSkills, skill_id: i32) -> (i64, i64, Vec<Contribution>) {
    let skill = skills
        .class
        .iter()
        .find(|skill| skill.skill_id == skill_id)
        .expect("a skill of the class");
    (
        skill.level.base,
        skill.level.with_items,
        skill.level.detail.clone(),
    )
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

/// Eikar, Warlock: Harlequin Crest (item 13, helm) and Mara's Kaleidoscope (19, amulet),
/// +2 to all skills each, Arachnid Mesh (27, belt) +1, and, in the left hand of the weapon
/// set I, Measured Wrath (37): +1 to Warlock skills, +2 to Ring of Fire and Flame Wave, +1 to
/// Summon Tainted.
#[test]
fn skill_levels_of_the_reference_warlock() {
    let eikar = read("Eikar.d2s");
    let first = skills(&eikar, WeaponSet::First);
    let worn = [(13, 2), (19, 2), (37, 3), (27, 1)];
    let ring_of_fire = |worn: &[(usize, i64)]| {
        let lines: Vec<(Source, i64)> = std::iter::once((Source::Base, 20))
            .chain(
                worn.iter()
                    .map(|&(index, value)| (Source::Item { index }, value)),
            )
            .collect();
        detail(&lines)
    };
    // Ring of Fire, 20 points
    assert_eq!(level(&first, 394), (20, 28, ring_of_fire(&worn)));
    // Summon Goatman, 1 point: no bonus of its own
    assert_eq!(level(&first, 373).1, 7);
    // Abyss, no point: every bonus of the class all the same
    assert_eq!(
        level(&first, 402),
        (
            0,
            6,
            detail(&[
                (Source::Item { index: 13 }, 2),
                (Source::Item { index: 19 }, 2),
                (Source::Item { index: 37 }, 1),
                (Source::Item { index: 27 }, 1),
            ])
        )
    );
    // the weapon set II has no Measured Wrath
    let second = skills(&eikar, WeaponSet::Second);
    let without_wrath = [(13, 2), (19, 2), (27, 1)];
    assert_eq!(level(&second, 394), (20, 25, ring_of_fire(&without_wrath)));
    assert_eq!(first.items, vec![]);
}

/// Lydia, Amazon: Highlord's Wrath (item 44, amulet) +1 to all skills, and four grand charms
/// of her inventory (14, 15, 16, 19), +1 to Bow and Crossbow Skills each (tab 0: her tree 1).
#[test]
fn skill_levels_of_the_reference_amazon() {
    let lydia = skills(&read("Lydia.d2s"), WeaponSet::First);
    // Fire Arrow, tree 1, 20 points
    assert_eq!(
        level(&lydia, 7),
        (
            20,
            25,
            detail(&[
                (Source::Base, 20),
                (Source::Item { index: 44 }, 1),
                (Source::Item { index: 14 }, 1),
                (Source::Item { index: 15 }, 1),
                (Source::Item { index: 16 }, 1),
                (Source::Item { index: 19 }, 1),
            ])
        )
    );
    // Valkyrie, tree 2, 12 points: the amulet only
    assert_eq!(
        level(&lydia, 32),
        (
            12,
            13,
            detail(&[(Source::Base, 12), (Source::Item { index: 44 }, 1)])
        )
    );
    // Guided Arrow, tree 1, no point: the amulet and the charms all the same
    assert_eq!(
        level(&lydia, 22),
        (
            0,
            5,
            detail(&[
                (Source::Item { index: 44 }, 1),
                (Source::Item { index: 14 }, 1),
                (Source::Item { index: 15 }, 1),
                (Source::Item { index: 16 }, 1),
                (Source::Item { index: 19 }, 1),
            ])
        )
    );
    assert_eq!(lydia.items, vec![]);
}

/// Ilda, Sorceress: Tal Rasha's Adjudication (item 4, amulet) +2 to Sorceress skills, Spirit
/// (42, left hand) +2 to all skills, and, in the right hand of the weapon set I, Tal Rasha's
/// Lidless Eye (41): +1 to Lightning Mastery, +2 to Fire Mastery and Cold Mastery, and, with
/// another piece of its set worn, +1 to Sorceress skills.
#[test]
fn skill_levels_of_the_reference_sorceress() {
    let ilda = read("Ilda.d2s");
    let first = skills(&ilda, WeaponSet::First);
    // Lightning Mastery, 20 points
    assert_eq!(
        level(&first, 63),
        (
            20,
            26,
            detail(&[
                (Source::Base, 20),
                (Source::Item { index: 4 }, 2),
                (Source::Item { index: 41 }, 1),
                (Source::OwnSetBonus { index: 41 }, 1),
                (Source::Item { index: 42 }, 2),
            ])
        )
    );
    // Fire Mastery and Cold Mastery, no point: raised by the +2 of the Lidless Eye and the
    // other skill bonuses all the same
    let mastery = (
        0,
        7,
        detail(&[
            (Source::Item { index: 4 }, 2),
            (Source::Item { index: 41 }, 2),
            (Source::OwnSetBonus { index: 41 }, 1),
            (Source::Item { index: 42 }, 2),
        ]),
    );
    assert_eq!(level(&first, 61), mastery);
    assert_eq!(level(&first, 65), mastery);
    // the weapon set II has neither the Lidless Eye nor Spirit
    assert_eq!(
        level(&skills(&ilda, WeaponSet::Second), 63),
        (
            20,
            22,
            detail(&[(Source::Base, 20), (Source::Item { index: 4 }, 2)])
        )
    );
    assert_eq!(first.items, vec![]);
}
