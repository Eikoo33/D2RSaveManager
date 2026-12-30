//! Skill levels of the reference characters (`backend/testdata/saves/`), from the points
//! invested read in the save and the skill bonuses of their active items
//! (`d2r_core::statistics::skills`).

use std::path::Path;

use d2r_core::placement::attributes::WeaponSet;
use d2r_core::statistics::skills::{
    CharacterSkills, SkillBonus, SkillBonusKind, character_skills, mercenary_item_auras,
};
use d2r_core::statistics::{Contribution, Source};
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::skills_and_classes::SkillsAndClasses;
use d2r_save::character::{Character, read_d2s};
use d2r_test_tag::tag;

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
        GameKind::Warlock,
        SkillsAndClasses::game(GameKind::Warlock),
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
/// +2 to all skills each, Arachnid Mesh (27, belt) +1, Magefist (9, gloves) +1 to Fire Skills
/// (Ring of Fire is a fire skill), and, in the left hand of the weapon set I, Measured Wrath
/// (37): +1 to Warlock skills, +2 to Ring of Fire and Flame Wave, +1 to Summon Tainted.
#[tag(integration)]
#[test]
fn skill_levels_of_the_reference_warlock() {
    let eikar = read("Eikar.d2s");
    let first = skills(&eikar, WeaponSet::First);
    let worn = [(13, 2), (19, 2), (37, 3), (27, 1), (9, 1)];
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
    assert_eq!(level(&first, 394), (20, 29, ring_of_fire(&worn)));
    // Summon Goatman, 1 point, of no element: no bonus of its own
    assert_eq!(level(&first, 373).1, 7);
    // Abyss, no point, no item naming it: the +all skills and +Warlock skills do not count
    assert_eq!(level(&first, 402), (0, 0, vec![]));
    // the weapon set II has no Measured Wrath
    let second = skills(&eikar, WeaponSet::Second);
    let without_wrath = [(13, 2), (19, 2), (27, 1), (9, 1)];
    assert_eq!(level(&second, 394), (20, 26, ring_of_fire(&without_wrath)));
    assert_eq!(first.items, vec![]);
}

/// Lydia, Amazon: Highlord's Wrath (item 44, amulet) +1 to all skills, and four grand charms
/// of her inventory (14, 15, 16, 19), +1 to Bow and Crossbow Skills each (tab 0: her tree 1).
#[tag(integration)]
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
    // Guided Arrow, tree 1, no point, no item naming it: neither the amulet nor the charms
    assert_eq!(level(&lydia, 22), (0, 0, vec![]));
    assert_eq!(lydia.items, vec![]);
}

/// Ilda, Sorceress: Tal Rasha's Adjudication (item 4, amulet) +2 to Sorceress skills, Spirit
/// (42, left hand) +2 to all skills, Magefist (6, gloves) +1 to Fire Skills (the skills of
/// the fire element, `EType` of `skills.txt`), and, in the right hand of the weapon set I, Tal
/// Rasha's Lidless Eye (41): +1 to Lightning Mastery, +2 to Fire Mastery and Cold Mastery,
/// and, with another piece of its set worn, +1 to Sorceress skills. She wears the five pieces
/// of Tal Rasha's Wrappings: the full set gives +3 to Sorceress skills. The levels the game
/// shows: Warmth 10, Fire Mastery 11.
#[tag(integration)]
#[test]
fn skill_levels_of_the_reference_sorceress() {
    let ilda = read("Ilda.d2s");
    let first = skills(&ilda, WeaponSet::First);
    let full_set = || Source::SetBonus {
        set_key: "Tal Rasha's Wrappings".to_owned(),
        pieces: 5,
    };
    // Lightning Mastery, 20 points, of no element
    assert_eq!(
        level(&first, 63),
        (
            20,
            29,
            detail(&[
                (Source::Base, 20),
                (Source::Item { index: 4 }, 2),
                (Source::Item { index: 41 }, 1),
                (Source::OwnSetBonus { index: 41 }, 1),
                (Source::Item { index: 42 }, 2),
                (full_set(), 3),
            ])
        )
    );
    // Fire Mastery and Cold Mastery, no point: named by the +2 of the Lidless Eye, so raised
    // by the other skill bonuses too; Fire Mastery, of the fire element, by Magefist
    let mastery = |magefist: &[(Source, i64)]| {
        let lines: Vec<(Source, i64)> = [
            (Source::Item { index: 4 }, 2),
            (Source::Item { index: 41 }, 2),
            (Source::OwnSetBonus { index: 41 }, 1),
            (Source::Item { index: 42 }, 2),
        ]
        .into_iter()
        .chain(magefist.iter().cloned())
        .chain([(full_set(), 3)])
        .collect();
        detail(&lines)
    };
    assert_eq!(
        level(&first, 61),
        (0, 11, mastery(&[(Source::Item { index: 6 }, 1)]))
    );
    assert_eq!(level(&first, 65), (0, 10, mastery(&[])));
    // Warmth, 1 point, of the fire element
    assert_eq!(
        level(&first, 37),
        (
            1,
            10,
            detail(&[
                (Source::Base, 1),
                (Source::Item { index: 4 }, 2),
                (Source::OwnSetBonus { index: 41 }, 1),
                (Source::Item { index: 42 }, 2),
                (Source::Item { index: 6 }, 1),
                (full_set(), 3),
            ])
        )
    );
    // Nova, 16 points, of the lightning element
    assert_eq!(level(&first, 48).1, 24);
    // the full set and Magefist in the bonuses
    assert!(first.bonuses.contains(&SkillBonus {
        kind: SkillBonusKind::ClassSkills,
        value: 3,
        source: full_set(),
    }));
    assert!(first.bonuses.contains(&SkillBonus {
        kind: SkillBonusKind::ElementSkills { element: 1 },
        value: 1,
        source: Source::Item { index: 6 },
    }));
    // the weapon set II has neither the Lidless Eye nor Spirit: four pieces of the set, no
    // full set bonus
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

/// Valhara, Amazon: in the right hand of the weapon set I, Eternity (item 42): +5 to Revive,
/// a Necromancer skill, raised by Harlequin Crest (31) +2 and Highlord's Wrath (32) +1 to all
/// skills; in the hand of the weapon set II, Mania (40): Level 1 Fanaticism Aura When
/// Equipped, of the level of its stat alone. Her mercenary's Pride gives Concentration, an
/// aura of the mercenary, not hers.
#[tag(integration)]
#[test]
fn item_skills_and_item_auras_of_the_reference_amazon() {
    let valhara = read("Valhara.d2s");
    let first = skills(&valhara, WeaponSet::First);
    let revive = first
        .items
        .iter()
        .map(|skill| {
            (
                skill.skill_id,
                skill.level.with_items,
                skill.level.detail.clone(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        revive,
        [(
            95,
            8,
            detail(&[
                (Source::Item { index: 31 }, 2),
                (Source::Item { index: 32 }, 1),
                (Source::Item { index: 42 }, 5),
            ])
        )]
    );
    assert_eq!(first.auras, vec![]);
    let second = skills(&valhara, WeaponSet::Second);
    assert_eq!(second.items, vec![]);
    let auras = second
        .auras
        .iter()
        .map(|skill| {
            (
                skill.skill_id,
                skill.level.with_items,
                skill.level.detail.clone(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        auras,
        [(122, 1, detail(&[(Source::Item { index: 40 }, 1)]))]
    );
    assert!(second.bonuses.contains(&SkillBonus {
        kind: SkillBonusKind::Aura { skill_id: 122 },
        value: 1,
        source: Source::Item { index: 40 },
    }));
}

/// Valhara's mercenary wears Pride (its item 1): Level 20 Concentration Aura When Equipped.
#[tag(integration)]
#[test]
fn item_auras_of_the_mercenary_of_the_reference_amazon() {
    let auras = mercenary_item_auras(GameKind::Warlock, &read("Valhara.d2s"))
        .into_iter()
        .map(|skill| (skill.skill_id, skill.level.with_items, skill.level.detail))
        .collect::<Vec<_>>();
    assert_eq!(
        auras,
        [(113, 20, detail(&[(Source::Item { index: 1 }, 20)]))]
    );
}
