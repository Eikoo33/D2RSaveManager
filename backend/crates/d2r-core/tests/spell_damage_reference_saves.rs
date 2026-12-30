//! Damage of the spells, those that last included, and of the arrows of the reference characters (`backend/testdata/saves/`), from their
//! points and their active items (`d2r_core::statistics::selected_skill`). The values are
//! calculated from the tables of the game: they are to check in the game.

use std::path::Path;

use d2r_core::placement::attributes::WeaponSet;
use d2r_core::statistics::Source;
use d2r_core::statistics::auras::{AuraChoice, AuraOrigin};
use d2r_core::statistics::damage::{Damage, DamageKind, DamagePart};
use d2r_core::statistics::selected_skill::{
    ItemAura, SelectedSkill, character_item_auras, character_selected_skill,
};
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::item_stat::ItemStat;
use d2r_game_data::skills_and_classes::SkillsAndClasses;
use d2r_save::character::{Character, read_d2s};
use d2r_save::item::{Item, Mode};
use d2r_test_tag::tag;

const KIND: GameKind = GameKind::Warlock;

/// The identifier of the skill `name`.
fn id(name: &str) -> i32 {
    let skills = SkillsAndClasses::game(KIND);
    skills.skill_named(name).expect(name).id
}

/// The reference character of the save `name`.
fn reference(name: &str) -> Character {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/saves")
        .join(format!("{name}.d2s"));
    read_d2s(&std::fs::read(&path).unwrap()).unwrap()
}

/// What the skill `skill` of `character` gives, its own aura `aura` being active.
fn selected(
    character: &Character,
    weapon_set: WeaponSet,
    skill: &str,
    aura: Option<&str>,
) -> Option<SelectedSkill> {
    let choice = AuraChoice {
        own: [aura.map(id); 2],
        ..AuraChoice::default()
    };
    character_selected_skill(KIND, character, weapon_set, &choice, id(skill))
}

/// The kind, the minimum and the maximum of each damage.
fn bounds(damages: &[Damage]) -> Vec<(DamageKind, i64, i64)> {
    let damages = damages.iter();
    damages
        .map(|damage| (damage.kind, damage.min, damage.max))
        .collect()
}

/// The only damage of the spell `skill` of the reference character `name`.
fn spell(
    name: &str,
    weapon_set: WeaponSet,
    skill: &str,
    aura: Option<&str>,
) -> (DamageKind, i64, i64) {
    let Some(SelectedSkill::Spell(damages)) = selected(&reference(name), weapon_set, skill, aura)
    else {
        panic!("a spell");
    };
    assert_eq!(damages.len(), 1);
    bounds(&damages)[0]
}

/// Ilda, Sorceress. Synergies of Chain Lightning, 4 % per point: Charged Bolt 20, Lightning 20
/// and Nova 16, 224 %. They do not raise its minimum. The first value is a capture of the game.
#[tag(integration)]
#[test]
fn chain_lightning_of_the_reference_sorceress() {
    // level 28: 1, and 40 + 7 × 11 + 8 × 13 + 6 × 15 + 6 × 15 = 401. Lightning Mastery 29:
    // 386 %. 1 × 4.86 = 4.86 and 401 × 3.24 × 4.86 = 6314.3
    assert_eq!(
        spell("Ilda", WeaponSet::First, "Chain Lightning", None),
        (DamageKind::Lightning, 4, 6314)
    );
    // level 22: 1 and 311. Lightning Mastery 22: 50 + 21 × 12 = 302 %.
    // 1 × 4.02 = 4.02 and 311 × 3.24 × 4.02 = 4050.7
    assert_eq!(
        spell("Ilda", WeaponSet::Second, "Chain Lightning", None),
        (DamageKind::Lightning, 4, 4050)
    );
}

/// Captures of the game, on Ilda. The minimum of Lightning is 1 at every level: the synergies do not
/// raise it. Those of Charged Bolt and of Nova grow with the level: the synergies raise them.
#[tag(integration)]
#[test]
fn the_synergies_only_raise_a_minimum_that_grows_with_the_level() {
    let of = |skill| spell("Ilda", WeaponSet::First, skill, None);
    let lightning = |min, max| (DamageKind::Lightning, min, max);
    assert_eq!(of("Lightning"), lightning(4, 12783));
    assert_eq!(of("Charged Bolt"), lightning(261, 283));
    assert_eq!(of("Nova"), lightning(841, 1173));
}

/// Ilda with Holy Shock 15 on her helm and on a shield of the weapon set II, both added in memory.
/// The aura has no synergy. The minimum is 1.
#[tag(integration)]
#[test]
fn holy_shock_of_the_items_around_the_reference_sorceress() {
    let mut ilda = reference("Ilda");
    let holy_shock = || ItemStat {
        id: 151,
        layer: id("Holy Shock"),
        value: 15,
    };
    let is_worn = |item: &Item| item.mode == Mode::Equipped;
    let helm = ilda.items.iter_mut();
    let mut helm = helm.filter(|item| is_worn(item) && item.body_location == 1);
    helm.next().expect("a helm").stats.push(holy_shock());
    ilda.items
        .retain(|item| !is_worn(item) || item.body_location != 12);
    ilda.items.push(Item {
        code: "buc".to_owned(),
        stats: vec![holy_shock()],
        mode: Mode::Equipped,
        body_location: 12,
        ..Item::new(0)
    });
    let choice = AuraChoice {
        others: [(AuraOrigin::Item, id("Holy Shock"))].into(),
        ..AuraChoice::default()
    };
    let auras = |weapon_set| {
        let mut auras = character_item_auras(KIND, &ilda, weapon_set, &choice);
        assert_eq!(auras.len(), 1);
        let ItemAura { level, values, .. } = auras.remove(0);
        (level, values)
    };
    let lightning = |level, min, max, lines: &[(&str, i64, i64, i64)]| {
        let lines = lines.iter().map(|&(name, level, min, max)| DamagePart {
            source: Source::Skill {
                skill_id: id(name),
                level,
            },
            min,
            max,
        });
        let damage = Damage {
            kind: DamageKind::Lightning,
            min,
            max,
            frames: None,
            detail: lines.collect(),
        };
        (level, SelectedSkill::Spell(vec![damage]))
    };
    // level 15: 10 + 7 × 6 + 7 × 8 = 108. Lightning Mastery 29: 386 %. 1 × 4.86 = 4.86 and
    // 108 × 4.86 = 524.88, twice 524. The lines: 108 + 416.88, so 108 + 416
    assert_eq!(
        auras(WeaponSet::First),
        lightning(
            15,
            4,
            1048,
            &[
                ("Holy Shock", 15, 1, 216),
                ("Lightning Mastery", 29, 3, 832)
            ]
        )
    );
    // level 30: 10 + 7 × 6 + 8 × 8 + 6 × 10 + 6 × 12 + 2 × 15 = 278. Lightning Mastery 22: 302 %.
    // 1 × 4.02 = 4.02 and 278 × 4.02 = 1117.56, twice 1117
    assert_eq!(
        auras(WeaponSet::Second),
        lightning(
            30,
            4,
            2234,
            &[
                ("Holy Shock", 30, 1, 556),
                ("Lightning Mastery", 22, 3, 1678)
            ]
        )
    );
}

/// Baltazar, Paladin. Blessed Hammer 25: 12 + 7 × 8 + 8 × 10 + 6 × 12 + 3 × 13 = 259, and 263.
/// Vigor 20 and Blessed Aim 20, 14 % per point: 560 %, 1709.4 and 1735.8.
#[tag(integration)]
#[test]
fn blessed_hammer_of_a_reference_paladin_with_and_without_concentration() {
    for weapon_set in [WeaponSet::First, WeaponSet::Second] {
        let hammer = |aura| spell("Baltazar", weapon_set, "Blessed Hammer", aura);
        assert_eq!(hammer(None), (DamageKind::Magic, 1709, 1735));
        // Concentration 20: 60 + 19 × 15 = 345 %, half of it 172 %. A capture of the game shows
        // these values: 1709 × 2.72 = 4648.5 and 1735 × 2.72 = 4719.2
        let concentration = hammer(Some("Concentration"));
        assert_eq!(concentration, (DamageKind::Magic, 4648, 4719));
    }
}

/// Clood, Paladin. Fist of the Heavens 22: 150 + 7 × 15 + 8 × 30 + 6 × 45 = 765, and 815. Holy
/// Shock 20, 7 % per point: 140 %, 1836 and 1956. The holy bolts are not counted.
#[tag(integration)]
#[test]
fn fist_of_the_heavens_of_a_reference_paladin() {
    assert_eq!(
        spell("Clood", WeaponSet::First, "Fist of the Heavens", None),
        (DamageKind::Lightning, 1836, 1956)
    );
}

/// Lydia, Amazon, does not have the strength nor the dexterity that her bow asks for: she cannot shoot. A short
/// bow in its place has 1–4. Her items add 0–17, and her 159 of dexterity 159 %: 2–54. They have
/// 15–45 of cold and 2–51 of lightning too.
///
/// Fire Arrow 25: 1 + 7 × 2 + 8 × 3 + 6 × 6 + 3 × 12 = 111 and 4 + 7 × 2 + 8 × 3 + 6 × 7 +
/// 3 × 14 = 126 of fire. Exploding Arrow 20, 12 % per point: 240 %, 377.4 and 428.4. The attack
/// rating is 1048 × (100 + 45 + 10 + 24 × 9) / 100 = 3888, 45 % being those of Penetrate.
///
/// Exploding Arrow 25: 5 + 7 × 6 + 8 × 12 + 6 × 14 + 3 × 16 = 275 and 13 + 7 × 7 + 8 × 13 + 6 × 15 +
/// 3 × 18 = 310 of fire. Fire Arrow 20, 14 % per point: 280 %, 1045 and 1178. The attack rating is
/// 1048 × (100 + 45 + 20 + 24 × 9) / 100 = 3992.
///
/// Freezing Arrow 25: 40 + 7 × 10 + 8 × 15 + 6 × 20 + 3 × 22 = 416 and 426 of cold. Cold Arrow 20,
/// 12 % per point: 240 %, 1414 and 1448, with the 15–45 of her items. The attack rating is
/// 1048 × (100 + 45 + 40 + 24 × 9) / 100 = 4202.
#[tag(integration)]
#[test]
fn the_arrows_of_the_reference_amazon_with_a_bow_that_she_can_use() {
    let mut lydia = reference("Lydia");
    let arrow = |character: &Character, name| selected(character, WeaponSet::First, name, None);
    let needed = Some(SelectedSkill::OtherWeaponNeeded);
    assert_eq!(arrow(&lydia, "Fire Arrow"), needed);
    assert_eq!(arrow(&lydia, "Freezing Arrow"), needed);
    let mut items = lydia.items.iter_mut();
    let bow = items
        .find(|item| item.mode == Mode::Equipped && item.body_location == 4)
        .expect("a bow");
    *bow = Item {
        code: "sbw".to_owned(),
        mode: Mode::Equipped,
        body_location: 4,
        ..Item::new(0)
    };
    let hits = |name| match arrow(&lydia, name) {
        Some(SelectedSkill::Hits(hits)) => hits,
        other => panic!("{other:?}"),
    };
    let shown = |name| {
        let hit = hits(name).weapons.remove(0);
        let rating = hit.attack_rating.map(|rating| rating.value);
        (rating, bounds(&hit.damage.expect("a damage")))
    };
    let physical = (DamageKind::Physical, 2, 54);
    let lightning = (DamageKind::Lightning, 2, 51);
    let with_fire = |min, max| {
        let (fire, cold) = ((DamageKind::Fire, min, max), (DamageKind::Cold, 15, 45));
        vec![physical, fire, cold, lightning]
    };
    assert_eq!(shown("Fire Arrow"), (Some(3888), with_fire(377, 428)));
    let exploding = (Some(3992), with_fire(1045, 1178));
    assert_eq!(shown("Exploding Arrow"), exploding);
    let cold = (DamageKind::Cold, 1429, 1493);
    let freezing = (Some(4202), vec![physical, cold, lightning]);
    assert_eq!(shown("Freezing Arrow"), freezing);
    // 3 + 24 × 2 % of the physical damage
    let converted = hits("Fire Arrow").converted.expect("a converted part");
    assert_eq!((converted.kind, converted.percent), (DamageKind::Fire, 51));
}

/// Eikar, Warlock, has Flame Wave on his right button. Ring of Fire 20 and Apocalypse 20 add 10 %
/// per point to the fire that it leaves, 400 %, and 15 % per point to its own damage, 600 %. His
/// items give no percent of the fire.
#[tag(integration)]
#[test]
fn flame_wave_of_the_reference_warlock() {
    let eikar = reference("Eikar");
    let flame_wave = |weapon_set| {
        let Some(SelectedSkill::Lasting(spell)) = selected(&eikar, weapon_set, "Flame Wave", None)
        else {
            panic!("a spell that lasts");
        };
        let hit = spell.hit.expect("a damage at once");
        (bounds(&[spell.per_second])[0], bounds(&[hit])[0])
    };
    // level 29: 7 + 7 × 3 + 8 × 6 + 6 × 9 + 6 × 12 + 15 = 217 and 10 + 7 × 4 + 8 × 8 + 6 × 12 +
    // 6 × 16 + 20 = 290, × 5. 13 + 7 × 8 + 8 × 12 + 6 × 17 + 6 × 18 + 21 = 396 and 17 + 7 × 9 +
    // 8 × 14 + 6 × 18 + 6 × 20 + 23 = 443, × 7
    assert_eq!(
        flame_wave(WeaponSet::First),
        (
            (DamageKind::Fire, 1085, 1450),
            (DamageKind::Fire, 2772, 3101)
        )
    );
    // level 26: 130 + 4 × 12 = 178 and 174 + 4 × 16 = 238, × 5. 267 + 4 × 18 = 339 and
    // 300 + 4 × 20 = 380, × 7
    assert_eq!(
        flame_wave(WeaponSet::Second),
        (
            (DamageKind::Fire, 890, 1190),
            (DamageKind::Fire, 2373, 2660)
        )
    );
}

/// Eikar, Warlock. Ring of Fire 29: 6 + 7 × 6 + 8 × 8 + 6 × 10 + 6 × 11 + 12 = 250 and 10 + 7 × 7 +
/// 8 × 9 + 6 × 11 + 6 × 13 + 15 = 290. Flame Wave 20 and Apocalypse 20, 10 % per point: × 5. A
/// capture of the game shows these values.
#[tag(integration)]
#[test]
fn ring_of_fire_of_the_reference_warlock() {
    let ring = spell("Eikar", WeaponSet::First, "Ring of Fire", None);
    assert_eq!(ring, (DamageKind::Fire, 1250, 1450));
}
