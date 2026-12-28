//! Damage of the spells of the reference characters (`backend/testdata/saves/`), from their
//! points and their active items (`d2r_core::statistics::spell_damage`). The values are
//! calculated from the tables of the game: they are to check in the game.

use std::path::Path;

use d2r_core::game_mode::GameKind;
use d2r_core::placement::attributes::WeaponSet;
use d2r_core::skills_and_classes::SkillsAndClasses;
use d2r_core::statistics::auras::AuraChoice;
use d2r_core::statistics::damage::DamageKind;
use d2r_core::statistics::spell_damage::{SpellDamage, character_spell_damage};
use d2r_save::character::read_d2s;
use d2r_test_tag::tag;

const KIND: GameKind = GameKind::Warlock;

/// The identifier of the skill `name`.
fn id(name: &str) -> i32 {
    let skills = SkillsAndClasses::game(KIND);
    skills.skill_named(name).expect(name).id
}

/// The damage of the skill `skill` of the character of the save `name`, its own aura `aura`
/// being active.
fn spell(
    name: &str,
    weapon_set: WeaponSet,
    skill: &str,
    aura: Option<&str>,
) -> Option<SpellDamage> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/saves")
        .join(format!("{name}.d2s"));
    let character = read_d2s(&std::fs::read(&path).unwrap()).unwrap();
    let choice = AuraChoice {
        own: aura.map(id),
        ..AuraChoice::default()
    };
    character_spell_damage(KIND, &character, weapon_set, &choice, id(skill))
}

/// The kind, the minimum and the maximum of the only damage of a spell.
fn only(spell: Option<SpellDamage>) -> (DamageKind, i64, i64) {
    let spell = spell.expect("a damage");
    assert_eq!(spell.weapon_share, None);
    assert_eq!(spell.damages.len(), 1);
    let damage = &spell.damages[0];
    (damage.kind, damage.min, damage.max)
}

/// Ilda, Sorceress. Synergies of Chain Lightning, 4 % per point: Charged Bolt 20, Lightning 20
/// and Nova 16, 224 %.
#[tag(integration)]
#[test]
fn chain_lightning_of_the_reference_sorceress() {
    // level 28: 1, and 40 + 7 × 11 + 8 × 13 + 6 × 15 + 6 × 15 = 401. Lightning Mastery 29:
    // 386 %. 1 × 3.24 × 4.86 = 15.7 and 401 × 3.24 × 4.86 = 6314.3
    assert_eq!(
        only(spell("Ilda", WeaponSet::First, "Chain Lightning", None)),
        (DamageKind::Lightning, 15, 6314)
    );
    // level 22: 1 and 311. Lightning Mastery 22: 50 + 21 × 12 = 302 %.
    // 1 × 3.24 × 4.02 = 13.02 and 311 × 3.24 × 4.02 = 4050.7
    assert_eq!(
        only(spell("Ilda", WeaponSet::Second, "Chain Lightning", None)),
        (DamageKind::Lightning, 13, 4050)
    );
}

/// Baltazar, Paladin. Blessed Hammer 25: 12 + 7 × 8 + 8 × 10 + 6 × 12 + 3 × 13 = 259, and 263.
/// Vigor 20 and Blessed Aim 20, 14 % per point: 560 %, 1709.4 and 1735.8.
#[tag(integration)]
#[test]
fn blessed_hammer_of_a_reference_paladin_with_and_without_concentration() {
    for weapon_set in [WeaponSet::First, WeaponSet::Second] {
        let hammer = |aura| only(spell("Baltazar", weapon_set, "Blessed Hammer", aura));
        assert_eq!(hammer(None), (DamageKind::Magic, 1709, 1735));
        // Concentration 20: 60 + 19 × 15 = 345 %, half of it 172.5 %:
        // 1709.4 × 2.725 = 4658.1 and 1735.8 × 2.725 = 4730.05
        let concentration = hammer(Some("Concentration"));
        assert_eq!(concentration, (DamageKind::Magic, 4658, 4730));
    }
}

/// Clood, Paladin. Fist of the Heavens 22: 150 + 7 × 15 + 8 × 30 + 6 × 45 = 765, and 815. Holy
/// Shock 20, 7 % per point: 140 %, 1836 and 1956. The holy bolts are not counted.
#[tag(integration)]
#[test]
fn fist_of_the_heavens_of_a_reference_paladin() {
    assert_eq!(
        only(spell(
            "Clood",
            WeaponSet::First,
            "Fist of the Heavens",
            None
        )),
        (DamageKind::Lightning, 1836, 1956)
    );
}

/// Lydia, Amazon. The character screen has another calculation for Freezing Arrow. Fire Arrow
/// 25: 1 + 7 × 2 + 8 × 3 + 6 × 6 + 3 × 12 = 111 and 4 + 7 × 2 + 8 × 3 + 6 × 7 + 3 × 14 = 126.
/// Exploding Arrow 20, 12 % per point: 240 %, 377.4 and 428.4, added to the damage of the bow.
#[tag(integration)]
#[test]
fn the_arrows_of_the_reference_amazon() {
    let arrow = |name| spell("Lydia", WeaponSet::First, name, None);
    assert_eq!(arrow("Freezing Arrow"), None);
    let fire_arrow = arrow("Fire Arrow").expect("a damage");
    assert_eq!(fire_arrow.weapon_share, Some(128));
    let [fire] = &fire_arrow.damages[..] else {
        panic!("a single damage");
    };
    assert_eq!(
        (fire.kind, fire.min, fire.max),
        (DamageKind::Fire, 377, 428)
    );
}
