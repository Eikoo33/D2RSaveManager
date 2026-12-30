//! The values of the character sheet that the skills with a duration change, on the reference
//! saves. They follow from the tables of the game: they are to check in the game.

use d2r_core::placement::attributes::WeaponSet;
use d2r_core::statistics::Source;
use d2r_core::statistics::auras::{AuraChoice, available_auras};
use d2r_core::statistics::timed_skills::available_timed_skills;
use d2r_core::statistics::with_skills::{
    ValueWithSkills, WithSkills, character_with_skills, mercenary_with_skills,
};
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_game_data::skills_and_classes::SkillsAndClasses;
use d2r_save::character::{Character, read_d2s};
use d2r_test_tag::tag;

/// A reference save (`backend/testdata/saves/`).
macro_rules! reference {
    ($name:literal) => {
        read_d2s(include_bytes!(concat!(
            "../../../testdata/saves/",
            $name,
            ".d2s"
        )))
        .expect("a reference save")
    };
}

/// The identifier of the skill `name` (`skills.txt`).
fn id(name: &str) -> i32 {
    let skills = SkillsAndClasses::game(GameKind::Warlock);
    skills.skill_named(name).expect(name).id
}

/// The skills `names` active, without any aura.
fn choice(names: &[&str]) -> AuraChoice {
    AuraChoice {
        timed: names.iter().map(|name| id(name).into()).collect(),
        ..AuraChoice::default()
    }
}

/// The values of `character` with its weapon set I that its skills change, the skills `names`
/// active.
fn values(character: &Character, names: &[&str]) -> WithSkills {
    let kind = GameKind::Warlock;
    let set = WeaponSet::First;
    character_with_skills(kind, character, set, &choice(names), Language::En).unwrap_or_default()
}

/// The same for its mercenary.
fn of_the_mercenary(character: &Character, names: &[&str]) -> WithSkills {
    let kind = GameKind::Warlock;
    let set = WeaponSet::First;
    mercenary_with_skills(kind, character, set, &choice(names), Language::En).unwrap_or_default()
}

/// A value and the parts that the skills give to it.
fn raised(value: Option<ValueWithSkills>) -> (i64, Vec<(i32, i64, i64)>) {
    let ValueWithSkills { value, detail } = value.expect("a value that a skill changes");
    let sum: i64 = detail.iter().map(|part| part.value).sum();
    assert_eq!(sum, value);
    let parts = detail.iter().filter_map(|part| match part.source {
        Source::Skill { skill_id, level } => Some((skill_id, level, part.value)),
        _ => None,
    });
    (value, parts.collect())
}

/// Picsou, of defense 197 with his items: 80 % of Iron Skin, and 100 + 12 × 10 = 220 % of Shout at
/// level 13. The weapon set II gives this level, two more than the set I.
#[tag(integration)]
#[test]
fn shout_raises_the_whole_defense() {
    let defense = values(&reference!("Picsou"), &["Shout"]).defense;
    assert_eq!(
        raised(defense),
        (788, vec![(id("Iron Skin"), 6, 158), (id("Shout"), 13, 433)])
    );
}

/// Picsou, of life 1471, of mana 84 and of stamina 468 in his save. Battle Orders at level 32 gives
/// 35 + 31 × 3 = 128 % of these values and of the points of the items, not of what the vitality and
/// the energy of the items give: 128 % of 1595, of 124 and of 508.
#[tag(integration)]
#[test]
fn battle_orders_raises_the_life_the_mana_and_the_stamina() {
    let values = values(&reference!("Picsou"), &["Battle Orders"]);
    let orders = id("Battle Orders");
    assert_eq!(raised(values.life), (3708, vec![(orders, 32, 2041)]));
    assert_eq!(raised(values.mana), (300, vec![(orders, 32, 158)]));
    assert_eq!(
        raised(values.stamina),
        (
            1709,
            vec![(id("Increased Stamina"), 6, 533), (orders, 32, 650)]
        )
    );
}

/// The mercenary of Picsou, of life 1480 and of defense 1521 with its items: 128 % and 220 %. It has
/// no mana nor stamina on its sheet.
#[tag(integration)]
#[test]
fn shout_and_battle_orders_reach_the_mercenary() {
    let values = of_the_mercenary(&reference!("Picsou"), &["Shout", "Battle Orders"]);
    let (shout, orders) = (id("Shout"), id("Battle Orders"));
    assert_eq!(raised(values.life), (3374, vec![(orders, 32, 1894)]));
    assert_eq!(raised(values.defense), (4867, vec![(shout, 13, 3346)]));
    assert_eq!((values.mana, values.stamina), (None, None));
}

/// The values of the set I shown read the levels of the set II, and the list says so.
#[tag(integration)]
#[test]
fn the_list_names_the_weapon_set_that_gives_the_level() {
    let [skills, _] = available_timed_skills(
        GameKind::Warlock,
        &reference!("Picsou"),
        &AuraChoice::default(),
    );
    let of = |name: &str| {
        let mut skills = skills.iter();
        let skill = skills.find(|skill| skill.skill_id == id(name));
        skill.map(|skill| (skill.level.with_items, skill.weapon_set))
    };
    assert_eq!(of("Battle Orders"), Some((32, WeaponSet::Second)));
    assert_eq!(of("Shout"), Some((13, WeaponSet::Second)));
}

/// Berserk and Concentrate act on their caster alone.
#[tag(integration)]
#[test]
fn the_other_skills_do_not_reach_the_mercenary() {
    let values = of_the_mercenary(&reference!("Picsou"), &["Berserk", "Concentrate"]);
    assert_eq!(values, WithSkills::default());
}

/// Berserk takes the whole defense, what the other skills give included.
#[tag(integration)]
#[test]
fn berserk_lowers_the_defense_to_zero() {
    let defense = values(&reference!("Picsou"), &["Berserk", "Concentrate"]).defense;
    // Concentrate, level 8: 100 + 7 × 10 = 170 % of 197
    let parts = vec![
        (id("Iron Skin"), 6, 157),
        (id("Concentrate"), 8, 335),
        (id("Berserk"), 27, -689),
    ];
    assert_eq!(raised(defense), (0, parts));
}

/// Battle Command gives a level to every other skill: Battle Orders at level 33, 131 %, and the
/// passive skills, Iron Skin at level 7. It does not raise itself.
#[tag(integration)]
#[test]
fn battle_command_raises_the_level_of_the_other_skills() {
    let picsou = reference!("Picsou");
    let names = ["Battle Orders", "Battle Command", "Shout"];
    let with = values(&picsou, &names);
    assert_eq!(raised(with.life).1, [(id("Battle Orders"), 33, 2089)]);
    // 90 % of Iron Skin, and 100 + 13 × 10 = 230 % of Shout
    let parts = vec![(id("Iron Skin"), 7, 177), (id("Shout"), 14, 453)];
    assert_eq!(raised(with.defense), (827, parts));
    let life = of_the_mercenary(&picsou, &names).life;
    // 131 % of 1480
    assert_eq!(raised(life), (3418, vec![(id("Battle Orders"), 33, 1938)]));
}

/// The value of the line `stat` of the advanced statistics of `values`.
fn advanced(values: &WithSkills, stat: &str) -> Option<i64> {
    let mut lines = values.advanced.iter();
    lines.find(|line| line.stat == stat).map(|line| line.value)
}

/// Anjali, an Assassin with Fade at level 24: 10 + 65 × 88 / 100 = 67 of each resistance, and 24 %
/// of physical damage reduced. Her resistances in Hell are −17, −47, −26 and 10.
#[tag(integration)]
#[test]
fn fade_raises_the_four_resistances_and_reduces_the_physical_damage() {
    let values = values(&reference!("Anjali"), &["Fade"]);
    let in_hell = values.resistances.clone().map(|of_an_element| {
        let [_, _, hell] = of_an_element.expect("a resistance that Fade changes");
        raised(Some(hell))
    });
    let fade = vec![(id("Fade"), 24, 67)];
    assert_eq!(in_hell.fire, (50, fade.clone()));
    assert_eq!(in_hell.cold, (20, fade.clone()));
    assert_eq!(in_hell.lightning, (41, fade.clone()));
    // the maximum resistance holds back the poison: 77
    assert_eq!(in_hell.poison, (75, fade));
    assert_eq!(advanced(&values, "damageresist"), Some(24));
}

/// Cloak of Shadows, level 8: 10 + 7 × 3 = 31 % of the defense of 308. Its other statistic lowers
/// the defense of the enemies.
#[tag(integration)]
#[test]
fn cloak_of_shadows_raises_the_defense_of_the_assassin() {
    let defense = values(&reference!("Anjali"), &["Cloak of Shadows"]).defense;
    let part = vec![(id("Cloak of Shadows"), 8, 95)];
    assert_eq!(raised(defense), (403, part));
}

/// Frozen Armor of Ilda, level 9: 30 + 8 × 5 = 70 % of 1647.
#[tag(integration)]
#[test]
fn an_armor_of_the_sorceress_raises_the_whole_defense() {
    let defense = values(&reference!("Ilda"), &["Frozen Armor"]).defense;
    let part = vec![(id("Frozen Armor"), 9, 1152)];
    assert_eq!(raised(defense), (2799, part));
}

/// Eikar, of life 1662 in his save with 18 points, and 142 more per level that do not count: 11 % of
/// 1680 with Consume at level 7.
#[tag(integration)]
#[test]
fn consume_raises_the_life_of_the_warlock() {
    let values = values(&reference!("Eikar"), &["Consume"]);
    assert_eq!(raised(values.life), (2081, vec![(id("Consume"), 7, 184)]));
}

/// Increased Speed of Picsou, level 6 with the set I and 8 with the set II: 7 + 43 × 55 / 100 = 30 %
/// and 7 + 43 × 62 / 100 = 33 %. It counts without any active skill.
#[tag(integration)]
#[test]
fn increased_speed_is_in_the_line_of_the_speed_of_movement() {
    let of = |set| {
        let choice = AuraChoice::default();
        let picsou = reference!("Picsou");
        let values = character_with_skills(GameKind::Warlock, &picsou, set, &choice, Language::En);
        advanced(&values.expect("a passive skill"), "velocitypercent")
    };
    assert_eq!(of(WeaponSet::First), Some(30));
    assert_eq!(of(WeaponSet::Second), Some(33));
}

/// Quickness of Anjali, level 7: 15 + 45 × 59 / 100 = 41 % of attack speed and 15 + 55 × 59 / 100 =
/// 47 % of movement. Consume of Eikar, level 7: 10 + 36 × 59 / 100 = 31 % of movement.
#[tag(integration)]
#[test]
fn the_speeds_of_quickness_and_of_consume_have_their_lines() {
    let anjali = values(&reference!("Anjali"), &["Quickness"]);
    assert_eq!(advanced(&anjali, "attackrate"), Some(41));
    assert_eq!(advanced(&anjali, "velocitypercent"), Some(47));
    let eikar = values(&reference!("Eikar"), &["Consume"]);
    assert_eq!(advanced(&eikar, "attackrate"), None);
    assert_eq!(advanced(&eikar, "velocitypercent"), Some(31));
}

/// Qarom holds his shield with the weapon set II: 25 + 10 × 15 = 175 % of a defense of 604, with
/// Holy Shield at level 11.
#[tag(integration)]
#[test]
fn holy_shield_only_counts_with_the_weapon_set_of_the_shield() {
    let qarom = reference!("Qarom");
    let of = |set| {
        let choice = choice(&["Holy Shield"]);
        let values = character_with_skills(GameKind::Warlock, &qarom, set, &choice, Language::En);
        values.and_then(|values| values.defense)
    };
    let part = vec![(id("Holy Shield"), 11, 1057)];
    assert_eq!(raised(of(WeaponSet::Second)), (1661, part));
    assert_eq!(of(WeaponSet::First), None);
}

/// A skill that the character does not have, or that does not exist, changes nothing.
#[tag(integration)]
#[test]
fn a_skill_that_the_character_does_not_have_changes_nothing() {
    let picsou = reference!("Picsou");
    let mut others = choice(&["Fade", "Holy Shield", "Consume", "Wearwolf", "Maul"]);
    others.timed.insert(99_999.into());
    for set in [WeaponSet::First, WeaponSet::Second] {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let character =
                |choice| character_with_skills(kind, &picsou, set, choice, Language::En);
            assert_eq!(character(&others), character(&choice(&[])));
            let mercenary =
                |choice| mercenary_with_skills(kind, &picsou, set, choice, Language::En);
            assert_eq!(mercenary(&others), mercenary(&choice(&[])));
        }
    }
}

/// No skill with a duration is active at first: the default choice changes neither the life nor the
/// mana, that only these skills change.
#[tag(integration)]
#[test]
fn no_skill_with_a_duration_is_active_by_default() {
    let characters = [
        reference!("Anjali"),
        reference!("Baltazar"),
        reference!("Clood"),
        reference!("Eikar"),
        reference!("Ilda"),
        reference!("Lydia"),
        reference!("Picsou"),
        reference!("Qarom"),
        reference!("Valhara"),
    ];
    for character in &characters {
        for set in [WeaponSet::First, WeaponSet::Second] {
            for kind in [GameKind::Expansion, GameKind::Warlock] {
                let choice = AuraChoice::by_default(&available_auras(
                    kind,
                    character,
                    set,
                    &AuraChoice::default(),
                ));
                assert!(choice.timed.is_empty());
                let own = character_with_skills(kind, character, set, &choice, Language::En);
                let ally = mercenary_with_skills(kind, character, set, &choice, Language::En);
                for values in own.into_iter().chain(ally) {
                    assert_eq!((values.life, values.mana), (None, None));
                }
            }
        }
    }
}
