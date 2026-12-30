//! The chances of critical strike and of pierce that the passive skills and the items of the
//! reference characters give.

use std::path::Path;

use d2r_core::placement::attributes::WeaponSet;
use d2r_core::statistics::advanced::character_advanced_lines;
use d2r_core::statistics::auras::AuraChoice;
use d2r_core::statistics::passive_chances::{PassiveChance, character_passive_chances};
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_save::character::{Character, read_d2s};
use d2r_test_tag::tag;

/// The folder of the reference saves.
fn saves() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/saves")
}

/// The character of the save `path`.
fn character(path: &Path) -> Character {
    read_d2s(&std::fs::read(path).expect("a reference save")).expect("a readable save")
}

/// The chances of `character` with `weapon_set`, and the names of the advanced statistics of its
/// items that they leave.
fn chances(
    character: &Character,
    weapon_set: WeaponSet,
) -> (Vec<PassiveChance>, Vec<&'static str>) {
    let kind = GameKind::describing(character.game_version);
    let language = Language::En;
    let advanced = character_advanced_lines(kind, character, weapon_set, language);
    let (chances, kept) = character_passive_chances(
        kind,
        character,
        weapon_set,
        &AuraChoice::default(),
        language,
        advanced,
    );
    (chances, kept.iter().map(|line| line.stat).collect())
}

/// The chances of the reference save `name` with `weapon_set`, each one as
/// "<text> = <value of a roll> (<its chance>) + ...", then the advanced statistics Deadly Strike
/// and Piercing Attack of its items that stay.
fn shown(name: &str, weapon_set: WeaponSet) -> Vec<String> {
    let (chances, kept) = chances(&character(&saves().join(name)), weapon_set);
    let chances = chances.iter().map(|chance| {
        let rolls = chance.rolls.iter();
        let rolls: Vec<String> = rolls
            .map(|roll| format!("{} ({})", roll.value, roll.chance))
            .collect();
        format!("{} = {}", chance.text, rolls.join(" + "))
    });
    let kept = kept.iter().map(ToString::to_string);
    let kept = kept.filter(|stat| ["item_deadlystrike", "item_pierce"].contains(&stat.as_str()));
    chances.chain(kept).collect()
}

#[tag(integration)]
#[test]
fn the_skills_of_an_amazon_and_her_items_make_two_chances_with_both_weapon_sets() {
    for weapon_set in [WeaponSet::First, WeaponSet::Second] {
        assert_eq!(
            shown("Valhara.d2s", weapon_set),
            [
                "75% Chance of Critical Strike = 63 (63) + 12 (33)",
                "98% Chance to Pierce = 98 (98)",
            ]
        );
        assert_eq!(
            shown("Lydia.d2s", weapon_set),
            [
                "51% Chance of Critical Strike = 25 (25) + 26 (35)",
                "75% Chance to Pierce = 75 (75)",
            ]
        );
    }
}

/// The swords of Picsou, a Barbarian: Grief gives 20 % of Deadly Strike, the Phase Blade gives none.
/// He holds Grief in the right hand.
#[tag(integration)]
#[test]
fn each_sword_of_a_barbarian_counts_its_own_deadly_strike() {
    let mut picsou = character(&saves().join("Picsou.d2s"));
    // each line, by the slot of its weapon
    let by_slot = |picsou: &Character| {
        let (chances, advanced) = chances(picsou, WeaponSet::First);
        assert!(!advanced.contains(&"item_deadlystrike"));
        let of = |chance: &PassiveChance| {
            let weapon = chance.weapon.expect("one of two weapons");
            (picsou.items[weapon].body_location, chance.value)
        };
        chances.iter().map(of).collect::<Vec<_>>()
    };
    assert_eq!(by_slot(&picsou), [(4, 35), (5, 19)]);
    for item in &mut picsou.items {
        item.body_location = match item.body_location {
            4 => 5,
            5 => 4,
            other => other,
        };
    }
    assert_eq!(by_slot(&picsou), [(4, 19), (5, 35)]);
}

#[tag(integration)]
#[test]
fn the_mastery_of_a_barbarian_counts_with_his_swords_alone() {
    assert_eq!(
        shown("Picsou.d2s", WeaponSet::First),
        [
            "35% Chance of Critical Strike = 19 (19) + 16 (20)",
            "19% Chance of Critical Strike = 19 (19)",
        ]
    );
    assert!(shown("Picsou.d2s", WeaponSet::Second).is_empty());
}

#[tag(integration)]
#[test]
fn the_mastery_of_an_assassin_counts_with_her_claws_alone() {
    assert_eq!(
        shown("Anjali.d2s", WeaponSet::Second),
        ["14% Chance of Critical Strike = 14 (14)"]
    );
    assert!(shown("Anjali.d2s", WeaponSet::First).is_empty());
}

#[tag(integration)]
#[test]
fn a_paladin_without_such_a_skill_keeps_the_line_of_his_items() {
    for weapon_set in [WeaponSet::First, WeaponSet::Second] {
        assert_eq!(shown("Qarom.d2s", weapon_set), ["item_deadlystrike"]);
    }
}

#[tag(integration)]
#[test]
fn the_parts_of_every_chance_add_up_on_the_reference_saves() {
    let files = std::fs::read_dir(saves()).expect("the reference saves");
    let paths = files.map(|file| file.expect("a file").path());
    let characters = paths.filter(|path| path.extension().is_some_and(|name| name == "d2s"));
    let mut count = 0;
    for path in characters {
        let character = character(&path);
        for weapon_set in [WeaponSet::First, WeaponSet::Second] {
            for chance in chances(&character, weapon_set).0 {
                let rolls: i64 = chance.rolls.iter().map(|roll| roll.value).sum();
                assert_eq!(rolls, chance.value, "{path:?} {weapon_set:?}");
                assert!((1..=100).contains(&chance.value));
                for roll in chance.rolls {
                    let parts: i64 = roll.detail.iter().map(|part| part.value).sum();
                    assert_eq!(parts, roll.chance, "{path:?} {weapon_set:?}");
                }
                count += 1;
            }
        }
    }
    // two for each set of Valhara and of Lydia, two for the set I of Picsou and
    // one for the set II of Anjali
    assert_eq!(count, 11);
}
