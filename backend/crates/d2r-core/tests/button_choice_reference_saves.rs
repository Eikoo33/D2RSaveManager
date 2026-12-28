//! The skills that the reference characters (`backend/testdata/saves/`) can put on their two skill
//! buttons, those that the save gives them, and the aura that follows with each weapon set.

use d2r_core::game_mode::GameKind;
use d2r_core::language::Language;
use d2r_core::placement::attributes::WeaponSet::{self, First, Second};
use d2r_core::statistics::Source;
use d2r_core::statistics::auras::{AuraChoice, AuraOrigin};
use d2r_core::statistics::button_choice::{AskedButtons, ChosenButtons};
use d2r_core::statistics::damage::{Damage, DamageKind};
use d2r_core::statistics::selected_skill::{SelectedSkill, SkillOptions, character_selected_skill};
use d2r_core::statistics::two_weapons::mercenary_two_weapons;
use d2r_core::statistics::usable_skills::{UsableSkill, usable_skills};
use d2r_core::statistics::with_skills::{character_with_skills, mercenary_with_skills};
use d2r_save::character::{Character, read_d2s};
use d2r_save::item::{Item, Mode};
use d2r_test_tag::tag;

/// Identifiers of skills (`skills.txt`).
const ATTACK: i32 = 0;
const TELEKINESIS: i32 = 43;
const CHAIN_LIGHTNING: i32 = 53;
const BLESSED_HAMMER: i32 = 112;
const CONCENTRATION: i32 = 113;
const HOLY_SHIELD: i32 = 117;
const HOLY_SHOCK: i32 = 118;
const FIST_OF_THE_HEAVENS: i32 = 121;
const BERSERK: i32 = 152;
const BATTLE_COMMAND: i32 = 155;

const KIND: GameKind = GameKind::Warlock;

/// A reference save.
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

/// The skills that `character` can put on a button with each weapon set.
fn usable(character: &Character) -> [Vec<UsableSkill>; 2] {
    [First, Second].map(|weapon_set| usable_skills(KIND, character, weapon_set))
}

/// The skills of the two buttons of `character` with each weapon set, a user asking for `asked`.
fn buttons(character: &Character, asked: [AskedButtons; 2]) -> [ChosenButtons; 2] {
    let [first, second] = usable(character);
    let [saved_first, saved_second] = character.skill_buttons;
    [
        ChosenButtons::of(&first, saved_first, asked[0]),
        ChosenButtons::of(&second, saved_second, asked[1]),
    ]
}

/// The own aura of `character` with each weapon set, for the buttons `buttons`.
fn own_auras(character: &Character, buttons: [ChosenButtons; 2]) -> [Option<i32>; 2] {
    let [first, second] = usable(character);
    [buttons[0].own_aura(&first), buttons[1].own_aura(&second)]
}

/// The skills of the left and of the right buttons with each weapon set, as the save gives them,
/// and the own aura with each one.
fn of_the_save(character: &Character) -> ([(i32, i32); 2], [Option<i32>; 2]) {
    let buttons = buttons(character, [AskedButtons::default(); 2]);
    let shown = buttons.map(|buttons| (buttons.left, buttons.right));
    (shown, own_auras(character, buttons))
}

#[tag(integration)]
#[test]
fn the_reference_characters_can_use_the_skills_of_the_buttons_of_their_save() {
    let hammer = (BLESSED_HAMMER, CONCENTRATION);
    assert_eq!(
        of_the_save(&reference!("Baltazar")),
        ([hammer, (ATTACK, ATTACK)], [Some(CONCENTRATION), None])
    );
    let without_an_aura = |buttons| ([buttons; 2], [None; 2]);
    assert_eq!(
        of_the_save(&reference!("Clood")),
        without_an_aura((FIST_OF_THE_HEAVENS, HOLY_SHIELD))
    );
    assert_eq!(
        of_the_save(&reference!("Picsou")),
        without_an_aura((BERSERK, BATTLE_COMMAND))
    );
    assert_eq!(
        of_the_save(&reference!("Ilda")),
        without_an_aura((CHAIN_LIGHTNING, TELEKINESIS))
    );
}

/// Clood asks for Holy Shock on the right button of his weapon set II alone.
#[tag(integration)]
#[test]
fn an_aura_asked_for_a_weapon_set_is_active_with_this_one_only() {
    let clood = reference!("Clood");
    let shock = AskedButtons {
        right: Some(HOLY_SHOCK),
        ..AskedButtons::default()
    };
    let buttons = buttons(&clood, [AskedButtons::default(), shock]);
    assert_eq!(
        (buttons[0].right, buttons[1].right),
        (HOLY_SHIELD, HOLY_SHOCK)
    );
    assert_eq!(own_auras(&clood, buttons), [None, Some(HOLY_SHOCK)]);
}

/// The choice of the auras of `character` with the skills of its save, without another aura.
fn choice_of_the_save(character: &Character) -> AuraChoice {
    let (_, own) = of_the_save(character);
    AuraChoice {
        own,
        ..AuraChoice::default()
    }
}

/// The minimum and the maximum of the physical damage among `damages`, and whether Concentration
/// 20 of the character has a line in it.
fn physical(damages: Option<Vec<Damage>>) -> Option<(i64, i64, bool)> {
    let source = Source::Aura {
        skill_id: CONCENTRATION,
        level: 20,
        origin: AuraOrigin::Own,
    };
    let damages = damages?;
    let damage = damages
        .iter()
        .find(|damage| damage.kind == DamageKind::Physical)?;
    let has_the_aura = damage.detail.iter().any(|part| part.source == source);
    Some((damage.min, damage.max, has_the_aura))
}

/// Concentration 20 of Baltazar, on the right button of his weapon set I: 345 % of damage. His
/// bare hands have 1–2 × (125 + 345) %.
#[tag(integration)]
#[test]
fn the_aura_of_a_button_counts_in_every_value_of_its_weapon_set_alone() {
    let baltazar = reference!("Baltazar");
    let choice = choice_of_the_save(&baltazar);
    let both = [First, Second];

    let sheet = both.map(|weapon_set| {
        let values = character_with_skills(KIND, &baltazar, weapon_set, &choice, Language::En);
        physical(values.and_then(|values| values.damage))
    });
    assert_eq!(sheet, [Some((4, 9, true)), None]);

    // 1709 and 1735 × 272.5 %, half of the percent of Concentration
    let hammer = both.map(|weapon_set| {
        match character_selected_skill(
            KIND,
            &baltazar,
            weapon_set,
            &choice,
            BLESSED_HAMMER,
            SkillOptions::default(),
        ) {
            Some(SelectedSkill::Spell(damages)) => (damages[0].min, damages[0].max),
            other => panic!("{other:?}"),
        }
    });
    assert_eq!(hammer, [(4658, 4730), (1709, 1735)]);

    let mercenary = both.map(|weapon_set| {
        let values = mercenary_with_skills(KIND, &baltazar, weapon_set, &choice, Language::En);
        physical(values.and_then(|values| values.damage)).map(|(.., has_the_aura)| has_the_aura)
    });
    assert_eq!(mercenary, [Some(true), None]);
}

/// The barbarian of act 5 in Hell (type 38 of `hireling.txt`) at level 92, hired by Baltazar, with
/// a Short Sword in each hand: 75–84 and 222 % for its strength, and the 345 % of Concentration.
#[tag(integration)]
#[test]
fn the_aura_of_a_button_counts_for_the_two_swords_of_the_mercenary_with_its_weapon_set() {
    let sword = |body_location| Item {
        code: "ssd".to_owned(),
        mode: Mode::Equipped,
        body_location,
        ..Item::new(0)
    };
    let baltazar = Character {
        mercenary_type: Some(38),
        mercenary_experience: Some(110_609_912),
        merc_items: vec![sword(4), sword(5)],
        ..reference!("Baltazar")
    };
    let choice = choice_of_the_save(&baltazar);
    let swords = |weapon_set: WeaponSet| {
        let swords = mercenary_two_weapons(KIND, &baltazar, weapon_set, &choice);
        swords.expect("two swords").map(|sword| {
            let values = sword.with_skills;
            physical(values.and_then(|values| values.damage))
        })
    };
    assert_eq!(swords(First), [Some((500, 560, true)); 2]);
    assert_eq!(swords(Second), [None; 2]);
}
