//! The values of the character sheet that the auras switched on change, on the reference saves.
//! They follow from the tables of the game: they are to check in the game, except where a test
//! says that the game shows them.

use d2r_core::placement::attributes::WeaponSet;
use d2r_core::statistics::advanced::AdvancedLine;
use d2r_core::statistics::auras::AuraOrigin::{Item, Mercenary, MercenaryItem, Own};
use d2r_core::statistics::auras::{AuraChoice, AuraOrigin};
use d2r_core::statistics::damage::{Damage, DamageKind, character_damage, mercenary_damage};
use d2r_core::statistics::two_weapons::{character_two_weapons, mercenary_two_weapons};
use d2r_core::statistics::with_skills::{
    ValueWithSkills, WithSkills, character_with_skills, mercenary_with_skills,
};
use d2r_core::statistics::{Source, mercenary_statistics};
use d2r_game_data::elements::Elements;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::item_stat::ItemStat;
use d2r_game_data::language::Language;
use d2r_save::character::{Character, read_d2s};
use d2r_save::item::{Item as SavedItem, Mode};
use d2r_test_tag::tag;

/// Statistics of `itemstatcost.txt`.
const STRENGTH: i32 = 0;
const DEXTERITY: i32 = 2;
const ENHANCED_DEFENSE: i32 = 16;
const ALL_SKILLS: i32 = 127;
const LIFE_PER_LEVEL: i32 = 216;
const COLD_RESISTANCE: i32 = 43;
const LIGHTNING_RESISTANCE: i32 = 41;
const POISON_RESISTANCE: i32 = 45;
const FIRE_RESISTANCE: i32 = 39;
const LIGHTNING_MIN: i32 = 50;
const LIGHTNING_MAX: i32 = 51;
const LIGHTNING_SKILL_DAMAGE: i32 = 330;
const COLD_SKILL_DAMAGE: i32 = 331;
const POISON_MIN: i32 = 57;
const POISON_MAX: i32 = 58;
const POISON_LENGTH: i32 = 59;

const MIGHT: i32 = 98;
const RESIST_FIRE: i32 = 100;
const HOLY_FIRE: i32 = 102;
const THORNS: i32 = 103;
const DEFIANCE: i32 = 104;
const BLESSED_AIM: i32 = 108;
const CONCENTRATION: i32 = 113;
const RESIST_LIGHTNING: i32 = 110;
const VIGOR: i32 = 115;
const HOLY_FREEZE: i32 = 114;
const HOLY_SHOCK: i32 = 118;
const MEDITATION: i32 = 120;
const FANATICISM: i32 = 122;
const SALVATION: i32 = 125;
const PENETRATE: i32 = 23;
const WARMTH: i32 = 37;
const IRON_SKIN: i32 = 145;

/// Identifier of `item_aura` (`itemstatcost.txt`), the skill in its parameter.
const ITEM_AURA: i32 = 151;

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

/// The aura `own` of the character with its two weapon sets and the auras `others`.
fn choice(own: Option<i32>, others: &[(AuraOrigin, i32)]) -> AuraChoice {
    AuraChoice {
        own: [own; 2],
        others: others.iter().copied().collect(),
        ..AuraChoice::default()
    }
}

/// The values of `character` with `weapon_set` that its skills and the auras of `choice`
/// change.
fn values(character: &Character, weapon_set: WeaponSet, choice: &AuraChoice) -> WithSkills {
    character_with_skills(
        GameKind::Warlock,
        character,
        weapon_set,
        choice,
        Language::En,
    )
    .expect("a value that changes")
}

/// An aura as a source.
fn aura(skill_id: i32, level: i64, origin: AuraOrigin) -> Source {
    Source::Aura {
        skill_id,
        level,
        origin,
    }
}

/// `value`, whose lines add up to it, and its lines that come from a skill or an aura.
fn raised(value: Option<ValueWithSkills>) -> Option<(i64, Vec<(Source, i64)>)> {
    let ValueWithSkills { value, detail } = value?;
    assert_eq!(detail.iter().map(|part| part.value).sum::<i64>(), value);
    let skills = detail
        .into_iter()
        .filter(|part| {
            matches!(
                part.source,
                Source::Skill { .. } | Source::PassiveAura { .. } | Source::Aura { .. }
            )
        })
        .map(|part| (part.source, part.value))
        .collect();
    Some((value, skills))
}

/// The kind of `damages`, their bounds, and their lines that come from an aura. The lines of a
/// damage add up to it.
type Hits = Vec<(DamageKind, i64, i64, Vec<(Source, i64, i64)>)>;

fn hits(damages: Option<Vec<Damage>>) -> Hits {
    let shown = |damage: Damage| {
        let parts = damage.detail.iter();
        let sums = parts.fold((0, 0), |(min, max), part| (min + part.min, max + part.max));
        assert_eq!(sums, (damage.min, damage.max), "{:?}", damage.kind);
        let auras = damage
            .detail
            .into_iter()
            .filter(|part| matches!(part.source, Source::Aura { .. }))
            .map(|part| (part.source, part.min, part.max))
            .collect();
        (damage.kind, damage.min, damage.max, auras)
    };
    damages.into_iter().flatten().map(shown).collect()
}

/// A resistance in Normal, Nightmare and Hell.
fn by_difficulty(values: Option<[ValueWithSkills; 3]>) -> Option<[i64; 3]> {
    values.map(|values| values.map(|value| value.value))
}

/// Without a choice, or with an aura that the character does not have, the values are those of
/// the passive skills alone. The golden files of the API pin all of them.
#[tag(integration)]
#[test]
fn without_an_aura_the_values_are_those_of_the_passive_skills() {
    let nobody_has = choice(Some(SALVATION), &[(Item, MIGHT), (MercenaryItem, VIGOR)]);
    for choice in [AuraChoice::default(), nobody_has] {
        for weapon_set in [WeaponSet::First, WeaponSet::Second] {
            let shown = |character: &Character| {
                character_with_skills(
                    GameKind::Warlock,
                    character,
                    weapon_set,
                    &choice,
                    Language::En,
                )
            };
            // the Holy Freeze of his mercenary gives him nothing
            assert_eq!(
                shown(&reference!("Lydia")).map(|v| v.max_resistances),
                Some(Elements::default())
            );
            let valhara = shown(&reference!("Valhara")).expect("Penetrate");
            let expected = match weapon_set {
                WeaponSet::First => (5446, 2789),
                WeaponSet::Second => (5549, 2842),
            };
            let penetrate = Source::Skill {
                skill_id: PENETRATE,
                level: 8,
            };
            assert_eq!(
                raised(valhara.attack_rating.clone()),
                Some((expected.0, vec![(penetrate, expected.1)]))
            );
            let rating_alone = WithSkills {
                attack_rating: valhara.attack_rating.clone(),
                ..WithSkills::default()
            };
            assert_eq!(valhara, rating_alone);
        }
    }
}

#[tag(integration)]
#[test]
fn blessed_aim_raises_the_attack_rating_alone() {
    let changed = values(
        &reference!("Baltazar"),
        WeaponSet::First,
        &choice(Some(BLESSED_AIM), &[]),
    );
    // 525 + 360 %
    assert_eq!(
        raised(changed.attack_rating.clone()),
        Some((2415, vec![(aura(BLESSED_AIM, 20, Own), 1890)]))
    );
    let rating_alone = WithSkills {
        attack_rating: changed.attack_rating.clone(),
        ..WithSkills::default()
    };
    assert_eq!(changed, rating_alone);
}

/// The passive bonus of the aura `skill_id`, with its level and the points invested.
fn passive(skill_id: i32, level: i64, points: i64) -> Source {
    Source::PassiveAura {
        skill_id,
        level,
        points,
    }
}

/// Checked in the game: Baltazar, with 20 points in Blessed Aim and an attack rating of 525, has
/// 1050 without any aura, and 2415 with Blessed Aim: its two parts do not add up.
#[tag(integration)]
#[test]
fn blessed_aim_raises_the_attack_rating_by_its_points_when_it_is_not_active() {
    let baltazar = reference!("Baltazar");
    // 525 + 20 × 5 %
    let without = Some((1050, vec![(passive(BLESSED_AIM, 20, 20), 525)]));
    for own in [None, Some(CONCENTRATION)] {
        for weapon_set in [WeaponSet::First, WeaponSet::Second] {
            let changed = values(&baltazar, weapon_set, &choice(own, &[]));
            assert_eq!(raised(changed.attack_rating), without);
        }
    }
    // whoever bears the active aura
    let mut baltazar = with_auras_on_an_item(baltazar, 0, &[(BLESSED_AIM, 1)]);
    baltazar.items[0].mode = Mode::Equipped;
    baltazar.items[0].body_location = 6;
    let changed = values(
        &baltazar,
        WeaponSet::First,
        &choice(None, &[(Item, BLESSED_AIM)]),
    );
    let auras = raised(changed.attack_rating).expect("Blessed Aim").1;
    let sources: Vec<Source> = auras.into_iter().map(|(source, _)| source).collect();
    assert_eq!(sources, [aura(BLESSED_AIM, 1, Item)]);
}

/// Checked in the game, on the tooltips of the skills: the points of Qarom in Resist Fire raise
/// his maximum by 10 all the time, those of Clood in Resist Fire and Resist Lightning by 3.
/// The active aura replaces this part.
#[tag(integration)]
#[test]
fn a_resistance_aura_raises_the_maximum_by_half_its_points_when_it_is_not_active() {
    let maximums = |character: &Character, choice: &AuraChoice| {
        let changed = values(character, WeaponSet::First, choice);
        changed.max_resistances.map(raised)
    };
    let qarom = reference!("Qarom");
    let fire = |max| Elements {
        fire: max,
        ..Elements::default()
    };
    for own in [None, Some(SALVATION)] {
        assert_eq!(
            maximums(&qarom, &choice(own, &[])),
            fire(Some((85, vec![(passive(RESIST_FIRE, 23, 20), 10)])))
        );
    }
    assert_eq!(
        maximums(&qarom, &choice(Some(RESIST_FIRE), &[])),
        fire(Some((95, vec![(aura(RESIST_FIRE, 23, Own), 20)])))
    );
    assert_eq!(
        maximums(&reference!("Clood"), &AuraChoice::default()),
        Elements {
            fire: Some((78, vec![(passive(RESIST_FIRE, 8, 6), 3)])),
            lightning: Some((78, vec![(passive(RESIST_LIGHTNING, 8, 6), 3)])),
            ..Elements::default()
        }
    );
}

/// Adds to `character` a copy of one of its small charms, with the statistics `stats` alone.
fn add_a_charm(character: &mut Character, stats: &[(i32, i32)]) {
    let is_a_charm = |item: &&SavedItem| item.code == "cm1";
    let charm = character.items.iter().find(is_a_charm).expect("a charm");
    let stats = stats.iter().map(|&(id, value)| ItemStat {
        id,
        layer: 0,
        value,
    });
    let charm = SavedItem {
        stats: stats.collect(),
        ..charm.clone()
    };
    character.items.push(charm);
}

/// Checked in the game: Clood with Resist Fire active at level 8, 6 points, and two more charms of
/// +11 % to the fire. In Hell he has 72. In Nightmare his maximum holds him back at 81: 75 + 6.
/// The 3 of the aura when it is not active do not add up.
#[tag(integration)]
#[test]
fn an_active_resistance_aura_replaces_what_it_gives_when_it_is_not_active() {
    let mut clood = reference!("Clood");
    add_a_charm(&mut clood, &[(FIRE_RESISTANCE, 11)]);
    add_a_charm(&mut clood, &[(FIRE_RESISTANCE, 11)]);
    let changed = values(&clood, WeaponSet::First, &choice(Some(RESIST_FIRE), &[]));
    let [_, nightmare, hell] = by_difficulty(changed.resistances.fire).expect("a change");
    assert_eq!((nightmare, hell), (81, 72));
    assert_eq!(
        raised(changed.max_resistances.fire),
        Some((81, vec![(aura(RESIST_FIRE, 8, Own), 6)]))
    );
}

/// Qarom with his weapon set II: his items and his quests give 100 to the fire in Normal, 60 in
/// Nightmare and 0 in Hell. With his maximum of 85 he has 85 instead of 75 in Normal, without a
/// line of its own in the detail.
#[tag(integration)]
#[test]
fn a_higher_maximum_raises_a_resistance_that_the_maximum_held_back() {
    let qarom = reference!("Qarom");
    let changed = values(&qarom, WeaponSet::Second, &AuraChoice::default());
    assert_eq!(
        changed.resistances.map(by_difficulty),
        Elements {
            fire: Some([85, 60, 0]),
            ..Elements::default()
        }
    );
    // with the set I, no resistance reaches 75
    let changed = values(&qarom, WeaponSet::First, &AuraChoice::default());
    assert_eq!(changed.resistances, Elements::default());
}

#[tag(integration)]
#[test]
fn defiance_raises_the_whole_defense() {
    let changed = values(
        &reference!("Baltazar"),
        WeaponSet::First,
        &choice(Some(DEFIANCE), &[]),
    );
    // 27 + 70 %
    assert_eq!(
        raised(changed.defense),
        Some((45, vec![(aura(DEFIANCE, 1, Own), 18)]))
    );
}

/// Picsou, of defense 197, with an aura on his item 50 and Iron Skin at 80 %. That the two
/// percents add up is a choice, to check in the game.
#[tag(integration)]
#[test]
fn the_percents_of_defiance_and_of_iron_skin_add_up() {
    let changed = values(
        &with_auras_on_an_item(reference!("Picsou"), 50, &[(DEFIANCE, 1)]),
        WeaponSet::First,
        &choice(None, &[(Item, DEFIANCE)]),
    );
    let defense = changed.defense.expect("a defense");
    // 197 × 250 % = 492.5; 157.6 and 137.9: the missing point goes to the second one
    let iron_skin = Source::Skill {
        skill_id: IRON_SKIN,
        level: 6,
    };
    assert_eq!(
        raised(Some(defense)),
        Some((492, vec![(iron_skin, 157), (aura(DEFIANCE, 1, Item), 138)]))
    );
}

#[tag(integration)]
#[test]
fn vigor_raises_the_maximum_stamina_its_recovery_and_the_speed() {
    let changed = values(
        &reference!("Baltazar"),
        WeaponSet::First,
        &choice(Some(VIGOR), &[]),
    );
    // 534 + 525 %
    assert_eq!(
        raised(changed.stamina),
        Some((3337, vec![(aura(VIGOR, 20, Own), 2803)]))
    );
    let lines = changed.advanced.into_iter();
    let lines: Vec<(&str, i64)> = lines.map(|line| (line.stat, line.value)).collect();
    assert_eq!(
        lines,
        [("staminarecoverybonus", 525), ("velocitypercent", 43)]
    );
}

/// Baltazar has no weapon he can use: 1–2, with 25 % for his strength.
#[tag(integration)]
#[test]
fn an_aura_raises_the_damage_of_bare_hands() {
    let changed = values(
        &reference!("Baltazar"),
        WeaponSet::First,
        &choice(Some(CONCENTRATION), &[]),
    );
    // 1 and 2 × 470 %; 345 % of 2 is 6.9
    assert_eq!(
        hits(changed.damage),
        [
            (
                DamageKind::Physical,
                4,
                9,
                vec![(aura(CONCENTRATION, 20, Own), 3, 7)]
            ),
            (DamageKind::Cold, 2, 4, vec![]),
        ]
    );
}

/// Qarom has bare hands: 1–4 with his items, and 159 % for his strength.
#[tag(integration)]
#[test]
fn the_strongest_might_of_qarom_and_of_his_mercenary_counts() {
    let qarom = reference!("Qarom");
    let physical = |weapon_set, choice: &AuraChoice| {
        hits(values(&qarom, weapon_set, choice).damage).swap_remove(0)
    };
    let own = choice(Some(MIGHT), &[]);
    let both = choice(Some(MIGHT), &[(Mercenary, MIGHT)]);
    // 1 and 4 × (259 + 130) %, then × (259 + 150) %
    assert_eq!(
        physical(WeaponSet::First, &own),
        (
            DamageKind::Physical,
            3,
            15,
            vec![(aura(MIGHT, 10, Own), 1, 5)]
        )
    );
    assert_eq!(
        physical(WeaponSet::Second, &own),
        (
            DamageKind::Physical,
            4,
            16,
            vec![(aura(MIGHT, 12, Own), 1, 6)]
        )
    );
    // × (259 + 190) %
    for weapon_set in [WeaponSet::First, WeaponSet::Second] {
        assert_eq!(
            physical(weapon_set, &both),
            (
                DamageKind::Physical,
                4,
                17,
                vec![(aura(MIGHT, 16, Mercenary), 2, 7)]
            )
        );
    }
}

/// Checked in the game, on the tooltip of the skill: Qarom has Holy Fire at level 29 with his weapon
/// set I, 20 points in Resist Fire and 20 in Salvation. It adds 2743–3434 to his attack.
#[tag(integration)]
#[test]
fn holy_fire_adds_the_damage_of_its_tooltip() {
    let qarom = reference!("Qarom");
    let changed = values(&qarom, WeaponSet::First, &choice(Some(HOLY_FIRE), &[]));
    let fire = hits(changed.damage)
        .into_iter()
        .find(|(kind, ..)| *kind == DamageKind::Fire);
    // 127 and 159 × 128 × 720 % × 6 / 256
    let of_the_aura = (aura(HOLY_FIRE, 29, Own), 2743, 3434);
    assert_eq!(
        fire,
        Some((DamageKind::Fire, 2743, 3434, vec![of_the_aura]))
    );
}

#[tag(integration)]
#[test]
fn a_holy_aura_adds_its_elemental_damage_to_the_hits_of_its_bearer() {
    let changed = values(
        &reference!("Qarom"),
        WeaponSet::Second,
        &choice(Some(HOLY_FIRE), &[]),
    );
    assert_eq!(
        hits(changed.damage),
        [
            (DamageKind::Physical, 2, 10, vec![]),
            (
                DamageKind::Fire,
                3088,
                3823,
                vec![(aura(HOLY_FIRE, 31, Own), 3088, 3823)]
            ),
            (DamageKind::Cold, 15, 45, vec![]),
            (DamageKind::Lightning, 2, 10, vec![]),
        ]
    );
    // 1–6 of his items
    let changed = values(
        &reference!("Clood"),
        WeaponSet::First,
        &choice(Some(HOLY_SHOCK), &[]),
    );
    assert_eq!(
        hits(changed.damage),
        [
            (DamageKind::Physical, 1, 2, vec![]),
            (
                DamageKind::Lightning,
                2,
                1822,
                vec![(aura(HOLY_SHOCK, 22, Own), 1, 1816)]
            ),
        ]
    );
}

/// Clood with 50 % on a charm. The aura gives 77496 256ths, 116244 with the percent, six times: 2724.
/// With the 1–6 of his items, 2 and 2730 are raised by 50 % again: 3 and 4095. The game confirms on
/// a Sorceress that the percent counts twice.
#[tag(integration)]
#[test]
fn the_skill_damage_of_an_element_raises_the_damage_of_an_aura_twice() {
    let mut clood = reference!("Clood");
    add_a_charm(&mut clood, &[(LIGHTNING_SKILL_DAMAGE, 50)]);
    let changed = values(&clood, WeaponSet::First, &choice(Some(HOLY_SHOCK), &[]));
    let lightning = hits(changed.damage).swap_remove(1);
    let of_the_aura = (aura(HOLY_SHOCK, 22, Own), 1, 2724);
    let expected = (DamageKind::Lightning, 3, 4095, vec![of_the_aura]);
    assert_eq!(lightning, expected);
}

/// A charm of its character with a percent of the cold changes nothing for the Holy Freeze of a
/// mercenary.
#[tag(integration)]
#[test]
fn the_skill_damage_of_the_character_does_not_raise_the_aura_of_its_mercenary() {
    let mut eikar = reference!("Eikar");
    let of_the_mercenary = |character: &Character| {
        let aura = choice(None, &[(Mercenary, HOLY_FREEZE)]);
        let changed = of_the_mercenary(character, WeaponSet::First, &aura).expect("the cold");
        hits(changed.damage)
    };
    let before = of_the_mercenary(&eikar);
    let auras = before.iter().flat_map(|(.., auras)| auras);
    assert_eq!(auras.count(), 1);
    add_a_charm(&mut eikar, &[(COLD_SKILL_DAMAGE, 50)]);
    assert_eq!(of_the_mercenary(&eikar), before);
}

/// The resistances of Qarom in Hell with his weapon set I: -40, -37 and -41, and 0, 38 and 34
/// with the set II.
#[tag(integration)]
#[test]
fn a_resistance_aura_raises_the_resistance_and_its_maximum() {
    let qarom = reference!("Qarom");
    let resist_fire = choice(Some(RESIST_FIRE), &[]);
    let changed = values(&qarom, WeaponSet::Second, &resist_fire);
    let fire = by_difficulty(changed.resistances.fire.clone());
    assert_eq!(fire, Some([95, 95, 95]));
    let hell = changed.resistances.fire.map(|[_, _, hell]| hell);
    // 0 + 136, at most 75 + 20
    let own = || aura(RESIST_FIRE, 25, Own);
    assert_eq!(raised(hell), Some((95, vec![(own(), 136)])));
    assert_eq!(
        changed.max_resistances.map(raised),
        Elements {
            fire: Some((95, vec![(own(), 20)])),
            ..Elements::default()
        }
    );
    assert_eq!(changed.resistances.cold, None);
}

#[tag(integration)]
#[test]
fn salvation_raises_three_resistances_and_no_maximum() {
    let qarom = reference!("Qarom");
    let salvation = choice(Some(SALVATION), &[]);
    let shown = |weapon_set, level| {
        let changed = values(&qarom, weapon_set, &salvation);
        // the points of Resist Fire, not Salvation
        let own = Some((85, vec![(passive(RESIST_FIRE, level, 20), 10)]));
        assert_eq!(
            changed.max_resistances.map(raised),
            Elements {
                fire: own,
                ..Elements::default()
            }
        );
        changed.resistances.map(by_difficulty)
    };
    // level 23: 50 + 70 × 87 / 100 = 110; the quests give 10, 20 then 30
    assert_eq!(
        shown(WeaponSet::First, 23),
        Elements {
            fire: Some([85, 85, 70]),
            cold: Some([75, 75, 73]),
            lightning: Some([75, 75, 69]),
            poison: None,
        }
    );
    assert_eq!(
        shown(WeaponSet::Second, 25),
        Elements {
            fire: Some([85, 85, 85]),
            cold: Some([75, 75, 75]),
            lightning: Some([75, 75, 75]),
            poison: None,
        }
    );
}

/// Valhara: 108–744 with her items of the weapon set I, 436 % for her dexterity and 300 % for
/// her armour; 33–136 and 446 % with the set II.
#[tag(integration)]
#[test]
fn different_auras_add_their_percents_to_those_of_the_items() {
    let valhara = reference!("Valhara");
    let of_the_mercenary = [(Mercenary, MIGHT), (MercenaryItem, CONCENTRATION)];
    let changed = values(&valhara, WeaponSet::First, &choice(None, &of_the_mercenary));
    // × (836 + 210 + 345) %
    assert_eq!(
        hits(changed.damage)[0],
        (
            DamageKind::Physical,
            1502,
            10349,
            vec![
                (aura(MIGHT, 18, Mercenary), 227, 1562),
                (aura(CONCENTRATION, 20, MercenaryItem), 372, 2567)
            ]
        )
    );
    let every = [&of_the_mercenary[..], &[(Item, FANATICISM)]].concat();
    let fanaticism = choice(None, &every[2..]);
    let physical = |choice: &AuraChoice| {
        let changed = values(&valhara, WeaponSet::Second, choice);
        // 2707 × (100 + 105 of Penetrate + 40) %
        let penetrate = Source::Skill {
            skill_id: PENETRATE,
            level: 8,
        };
        assert_eq!(
            raised(changed.attack_rating),
            Some((
                6632,
                vec![(penetrate, 2842), (aura(FANATICISM, 1, Item), 1083)]
            ))
        );
        let (kind, min, max, _) = hits(changed.damage).swap_remove(0);
        (kind, min, max)
    };
    // × (846 + 50) %, then × (846 + 50 + 210 + 345) %
    assert_eq!(physical(&fanaticism), (DamageKind::Physical, 295, 1218));
    assert_eq!(
        physical(&choice(None, &every)),
        (DamageKind::Physical, 478, 1973)
    );
}

#[tag(integration)]
#[test]
fn the_might_of_a_mercenary_and_the_passive_skills_count_together() {
    let changed = values(
        &reference!("Lydia"),
        WeaponSet::First,
        &choice(None, &[(Mercenary, MIGHT)]),
    );
    // 1 and 19 × (100 + 32 + 220) %
    assert_eq!(
        hits(changed.damage)[0],
        (
            DamageKind::Physical,
            3,
            66,
            vec![(aura(MIGHT, 19, Mercenary), 2, 41)]
        )
    );
    assert_eq!(
        raised(changed.attack_rating).map(|(value, _)| value),
        Some(1519)
    );
}

#[tag(integration)]
#[test]
fn an_aura_adds_to_the_lines_of_the_advanced_statistics() {
    let ilda = values(
        &reference!("Ilda"),
        WeaponSet::First,
        &choice(None, &[(MercenaryItem, MEDITATION)]),
    );
    let mana = &ilda.advanced[0];
    let skills = raised(Some(ValueWithSkills {
        value: mana.value,
        detail: mana.detail.clone(),
    }));
    let warmth = Source::Skill {
        skill_id: WARMTH,
        level: 1,
    };
    // 45 of her items
    assert_eq!(
        (mana.text.as_str(), skills),
        (
            "Regenerate Mana 650%",
            Some((
                650,
                vec![(warmth, 30), (aura(MEDITATION, 12, MercenaryItem), 575)]
            ))
        )
    );
    let clood = values(
        &reference!("Clood"),
        WeaponSet::First,
        &choice(Some(THORNS), &[]),
    );
    let texts: Vec<String> = clood.advanced.into_iter().map(|line| line.text).collect();
    assert_eq!(texts, ["Attacker Takes Damage of 12"]);
}

/// `character` with the auras `auras`, a skill and its level, on its item `index`, worn whatever
/// the weapon set.
fn with_auras_on_an_item(
    mut character: Character,
    index: usize,
    auras: &[(i32, i32)],
) -> Character {
    let stats = auras.iter().map(|&(layer, value)| ItemStat {
        id: ITEM_AURA,
        layer,
        value,
    });
    character.items[index].stats.extend(stats);
    character
}

/// Picsou: 968 of attack rating and 31–35 of damage for each of his two swords, 80 % and 53 % of
/// Blade Mastery, 48 % for his strength, 400 of normal damage for the first sword.
#[tag(integration)]
#[test]
fn an_aura_counts_for_each_of_two_weapons() {
    let picsou =
        with_auras_on_an_item(reference!("Picsou"), 50, &[(FANATICISM, 1), (HOLY_FIRE, 1)]);
    let shown = |choice: &AuraChoice| {
        let weapons = character_two_weapons(GameKind::Warlock, &picsou, WeaponSet::First, choice);
        weapons.expect("two swords").map(|weapon| {
            let changed = weapon.with_skills.expect("a mastery");
            let rating = raised(changed.attack_rating).map(|(value, _)| value);
            let damages = hits(changed.damage).into_iter();
            let damages = damages.map(|(_, min, max, _)| (min, max));
            (rating, damages.take(2).collect::<Vec<_>>())
        })
    };
    assert_eq!(
        shown(&AuraChoice::default()),
        [
            (Some(1742), vec![(462, 470), (17, 63)]),
            (Some(1742), vec![(62, 70), (12, 33)])
        ]
    );
    // 968 × 220 %, 31–35 × 251 %, and 6–18 of fire
    assert_eq!(
        shown(&choice(None, &[(Item, FANATICISM), (Item, HOLY_FIRE)])),
        [
            (Some(2129), vec![(477, 487), (23, 81)]),
            (Some(2129), vec![(77, 87), (18, 51)])
        ]
    );
    // each weapon has its own damages
    let changed = values(
        &picsou,
        WeaponSet::First,
        &choice(None, &[(Item, HOLY_FIRE)]),
    );
    assert_eq!(changed.damage, None);
}

/// The values of the mercenary of `character` that its skills and the auras of `choice` change, those of the
/// character with its items of `weapon_set`.
fn of_the_mercenary(
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
) -> Option<WithSkills> {
    mercenary_with_skills(
        GameKind::Warlock,
        character,
        weapon_set,
        choice,
        Language::En,
    )
}

/// The physical damage of the mercenary of `character`: its bounds, and the lines of the auras.
fn physical_of_the_mercenary(
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
) -> (i64, i64, Vec<(Source, i64, i64)>) {
    let changed = of_the_mercenary(character, weapon_set, choice).expect("a value that changes");
    let (kind, min, max, auras) = hits(changed.damage).swap_remove(0);
    assert_eq!(kind, DamageKind::Physical);
    (min, max, auras)
}

/// Without an active aura, no value changes: none of these mercenaries has a passive skill.
#[tag(integration)]
#[test]
fn without_an_active_aura_no_value_of_the_mercenary_changes() {
    let every = choice(None, &[(Mercenary, MIGHT), (Mercenary, HOLY_FREEZE)]);
    let nobody = Character::default();
    for weapon_set in [WeaponSet::First, WeaponSet::Second] {
        for character in [
            reference!("Baltazar"),
            reference!("Qarom"),
            reference!("Clood"),
            reference!("Valhara"),
            reference!("Ilda"),
            reference!("Lydia"),
            reference!("Picsou"),
        ] {
            let changed = of_the_mercenary(&character, weapon_set, &AuraChoice::default());
            assert_eq!(changed, None);
        }
        assert_eq!(of_the_mercenary(&nobody, weapon_set, &every), None);
        // Holy Fire only helps its bearer
        let holy_fire = choice(Some(HOLY_FIRE), &[]);
        assert_eq!(
            of_the_mercenary(&reference!("Qarom"), weapon_set, &holy_fire),
            None
        );
    }
}

/// Checked in the game: the mercenary of Lydia wears nothing. It has 208–232 without its Might and
/// 357–399 with it: 68–76 with bare hands, 206 % for its strength. It keeps its values when it is
/// dead.
#[tag(integration)]
#[test]
fn the_might_of_a_mercenary_raises_its_own_damage_even_dead() {
    let mut lydia = reference!("Lydia");
    let might = choice(None, &[(Mercenary, MIGHT)]);
    for is_dead in [false, true] {
        lydia.mercenary_dead = Some(is_dead);
        // × (306 + 220) %
        assert_eq!(
            physical_of_the_mercenary(&lydia, WeaponSet::First, &might),
            (357, 399, vec![(aura(MIGHT, 19, Mercenary), 149, 167)])
        );
    }
}

/// The damage of the Character screen of the game: the sum of the damages of every kind.
fn shown_by_the_game(damages: Option<Vec<Damage>>) -> (i64, i64) {
    let damages = damages.expect("a damage");
    let sum = |bound: fn(&Damage) -> i64| damages.iter().map(bound).sum();
    (sum(|damage| damage.min), sum(|damage| damage.max))
}

/// Checked in the game, on Valhara and on her mercenary. In town, a mercenary does not have its
/// own Might, and its auras do not reach the character. Outside, both have Might and the
/// Concentration of Pride. The screen of the game adds the elemental damages: 17–83 for her,
/// 50–280 for it. It shows 10432 as 10K.
#[tag(integration)]
#[test]
fn the_damages_of_valhara_and_of_her_mercenary_are_those_of_the_game() {
    let valhara = reference!("Valhara");
    let in_town = choice(None, &[(MercenaryItem, CONCENTRATION)]);
    let outside = choice(
        None,
        &[
            (Item, FANATICISM),
            (Mercenary, MIGHT),
            (MercenaryItem, CONCENTRATION),
        ],
    );
    let of_valhara = |weapon_set| shown_by_the_game(values(&valhara, weapon_set, &outside).damage);
    let without = character_damage(GameKind::Warlock, &valhara, WeaponSet::First);
    assert_eq!(shown_by_the_game(without), (919, 6302));
    assert_eq!(of_valhara(WeaponSet::First), (1519, 10432));
    assert_eq!(of_valhara(WeaponSet::Second), (495, 2056));
    let of_the_mercenary = |weapon_set, choice| {
        let changed = of_the_mercenary(&valhara, weapon_set, choice);
        shown_by_the_game(changed.expect("the auras").damage)
    };
    assert_eq!(of_the_mercenary(WeaponSet::First, &in_town), (842, 1832));
    assert_eq!(of_the_mercenary(WeaponSet::First, &outside), (1100, 2338));
    assert_eq!(of_the_mercenary(WeaponSet::Second, &outside), (1131, 2398));
}

/// Checked in the game: Valhara in town, with one more charm that gives "+25 poison damage over
/// 5 seconds" (52 per frame in 256ths over 125 frames), has 944–6327 instead of 919–6302.
#[tag(integration)]
#[test]
fn the_poison_of_a_charm_is_in_the_damage_of_the_game() {
    let mut valhara = reference!("Valhara");
    let poison = [(POISON_MIN, 52), (POISON_MAX, 52), (POISON_LENGTH, 125)];
    add_a_charm(&mut valhara, &poison);
    let damages = character_damage(GameKind::Warlock, &valhara, WeaponSet::First);
    assert_eq!(
        hits(damages.clone()).last(),
        Some(&(DamageKind::Poison, 25, 25, vec![]))
    );
    assert_eq!(shown_by_the_game(damages), (944, 6327));
}

/// The mercenary of Valhara: 123–241 with its Pride, and 199 % for its strength.
#[tag(integration)]
#[test]
fn the_auras_of_the_items_of_the_mercenary_and_of_the_character_add_up_on_the_mercenary() {
    let valhara = reference!("Valhara");
    let own = [(Mercenary, MIGHT), (MercenaryItem, CONCENTRATION)];
    let lines = vec![
        (aura(MIGHT, 18, Mercenary), 258, 506),
        (aura(CONCENTRATION, 20, MercenaryItem), 424, 831),
    ];
    // × (299 + 210 + 345) %
    assert_eq!(
        physical_of_the_mercenary(&valhara, WeaponSet::First, &choice(None, &own)),
        (1050, 2058, lines.clone())
    );
    // the character holds its Fanaticism with the weapon set II: an ally gets 25 % of damage
    // and 40 % of attack rating, and the mercenary has 299 % from its helm
    let every = choice(None, &[&own[..], &[(Item, FANATICISM)]].concat());
    let fanaticism = aura(FANATICISM, 1, Item);
    assert_eq!(
        physical_of_the_mercenary(&valhara, WeaponSet::First, &every),
        (1050, 2058, lines.clone())
    );
    assert_eq!(
        physical_of_the_mercenary(&valhara, WeaponSet::Second, &every),
        (
            1081,
            2118,
            [lines, vec![(fanaticism.clone(), 31, 60)]].concat()
        )
    );
    let changed = of_the_mercenary(&valhara, WeaponSet::Second, &every);
    // 2506 × (100 + 299 + 40) %
    assert_eq!(
        changed.and_then(|values| raised(values.attack_rating)),
        Some((11001, vec![(fanaticism, 1002)]))
    );
}

/// The mercenary of Qarom: 56–64 with bare hands, 185 % for its strength, and 64 to each resistance
/// in Hell.
#[tag(integration)]
#[test]
fn the_auras_of_the_character_reach_its_mercenary() {
    let qarom = reference!("Qarom");
    let own = choice(Some(MIGHT), &[]);
    let both = choice(Some(MIGHT), &[(Mercenary, MIGHT)]);
    // × (100 + 185 + 150) %, and × (100 + 185 + 190) % with the strongest of the two
    assert_eq!(
        physical_of_the_mercenary(&qarom, WeaponSet::Second, &own),
        (243, 278, vec![(aura(MIGHT, 12, Own), 84, 96)])
    );
    assert_eq!(
        physical_of_the_mercenary(&qarom, WeaponSet::Second, &both),
        (266, 304, vec![(aura(MIGHT, 16, Mercenary), 106, 122)])
    );
    let resisting = |skill_id| {
        of_the_mercenary(&qarom, WeaponSet::Second, &choice(Some(skill_id), &[]))
            .expect("a resistance that changes")
    };
    // the 20 points of Qarom raise the maximum of his mercenary
    let fire = resisting(RESIST_FIRE);
    assert_eq!(by_difficulty(fire.resistances.fire), Some([95, 95, 95]));
    assert_eq!(
        raised(fire.max_resistances.fire),
        Some((95, vec![(aura(RESIST_FIRE, 25, Own), 20)]))
    );
    assert_eq!(fire.resistances.cold, None);
    assert_eq!(
        resisting(SALVATION).resistances.map(by_difficulty),
        Elements {
            fire: Some([75; 3]),
            cold: Some([75; 3]),
            lightning: Some([75; 3]),
            poison: None,
        }
    );
}

/// The mercenary of Baltazar: defense 2303, attack rating 2332, 184–208 with bare hands and Holy
/// Freeze 16.
#[tag(integration)]
#[test]
fn each_value_of_the_mercenary_of_baltazar_follows_its_auras() {
    let baltazar = reference!("Baltazar");
    let changed = |choice: &AuraChoice| {
        of_the_mercenary(&baltazar, WeaponSet::First, choice).expect("a value that changes")
    };
    // + 70 %
    let defiance = changed(&choice(Some(DEFIANCE), &[]));
    assert_eq!(
        raised(defiance.defense.clone()),
        Some((3915, vec![(aura(DEFIANCE, 1, Own), 1612)]))
    );
    let defense_alone = WithSkills {
        defense: defiance.defense.clone(),
        ..WithSkills::default()
    };
    assert_eq!(defiance, defense_alone);
    // + 360 %
    let blessed_aim = changed(&choice(Some(BLESSED_AIM), &[]));
    assert_eq!(
        raised(blessed_aim.attack_rating),
        Some((10727, vec![(aura(BLESSED_AIM, 20, Own), 8395)]))
    );
    assert_eq!(blessed_aim.damage, None);
    // (2 + 7 × 1 + 8 × 2) × 5 and (3 + 7 × 1 + 8 × 2) × 5
    let holy_freeze = changed(&choice(None, &[(Mercenary, HOLY_FREEZE)]));
    assert_eq!(
        hits(holy_freeze.damage),
        [
            (DamageKind::Physical, 184, 208, vec![]),
            (
                DamageKind::Cold,
                125,
                130,
                vec![(aura(HOLY_FREEZE, 16, Mercenary), 125, 130)]
            )
        ]
    );
}

/// The sheet of a mercenary has neither mana nor stamina.
#[tag(integration)]
#[test]
fn the_auras_give_no_line_of_mana_nor_of_stamina_to_a_mercenary() {
    let ilda = reference!("Ilda");
    let meditation = choice(None, &[(MercenaryItem, MEDITATION)]);
    assert_eq!(of_the_mercenary(&ilda, WeaponSet::First, &meditation), None);
    let baltazar = reference!("Baltazar");
    let vigor = choice(Some(VIGOR), &[]);
    let changed = of_the_mercenary(&baltazar, WeaponSet::First, &vigor).expect("a line");
    let texts: Vec<String> = changed.advanced.into_iter().map(|line| line.text).collect();
    assert_eq!(texts, ["Run/Walk Speed: +43%"]);
    assert_eq!(changed.stamina, None);
    // the other lines stay
    let clood = reference!("Clood");
    let thorns = choice(Some(THORNS), &[]);
    let changed = of_the_mercenary(&clood, WeaponSet::First, &thorns).expect("a line");
    let texts: Vec<String> = changed.advanced.into_iter().map(|line| line.text).collect();
    assert_eq!(texts, ["Attacker Takes Damage of 12"]);
}

/// Valhara and her mercenary both bear Fanaticism 1: each one gets the damage of its own, 50 %,
/// not the 25 % of the other.
#[tag(integration)]
#[test]
fn at_the_same_level_the_aura_of_the_bearer_counts() {
    let mut valhara = reference!("Valhara");
    valhara.merc_items[1].stats.push(ItemStat {
        id: ITEM_AURA,
        layer: FANATICISM,
        value: 1,
    });
    let both = choice(None, &[(Item, FANATICISM), (MercenaryItem, FANATICISM)]);
    // 123–241 × (299 + 50) %
    assert_eq!(
        physical_of_the_mercenary(&valhara, WeaponSet::Second, &both),
        (
            429,
            841,
            vec![(aura(FANATICISM, 1, MercenaryItem), 61, 120)]
        )
    );
    let of_the_character = hits(values(&valhara, WeaponSet::Second, &both).damage);
    assert_eq!(of_the_character[0].3, [(aura(FANATICISM, 1, Item), 16, 68)]);
}

/// The lines of the speeds of `values`: their texts and their parts.
fn speeds(values: WithSkills) -> Vec<(String, Vec<(Source, i64)>)> {
    let lines = values.advanced.into_iter();
    let lines = lines.filter(|line| ["attackrate", "velocitypercent"].contains(&line.stat));
    let parts = |line: AdvancedLine| {
        let parts = line
            .detail
            .into_iter()
            .map(|part| (part.source, part.value));
        (line.text, parts.collect())
    };
    lines.map(parts).collect()
}

/// Vigor of Baltazar, level 20: 7 + 43 × 84 / 100 = 43 % of movement. Fanaticism of Valhara, level
/// 1: 10 + 30 × 15 / 100 = 14 % of attack speed. The mercenary of each one gets the same.
#[tag(integration)]
#[test]
fn the_auras_of_speed_have_their_lines_on_the_character_and_on_its_mercenary() {
    let of_each = |name: Character, set, choice: &AuraChoice| {
        let mercenary = of_the_mercenary(&name, set, choice).expect("a mercenary");
        [values(&name, set, choice), mercenary].map(speeds)
    };
    let vigor = vec![(
        "Run/Walk Speed: +43%".to_owned(),
        vec![(aura(VIGOR, 20, Own), 43)],
    )];
    let with_vigor = of_each(
        reference!("Baltazar"),
        WeaponSet::First,
        &choice(Some(VIGOR), &[]),
    );
    assert_eq!(with_vigor, [vigor.clone(), vigor]);
    let fanaticism = vec![(
        "Attack Speed: +14%".to_owned(),
        vec![(aura(FANATICISM, 1, Item), 14)],
    )];
    let with_fanaticism = of_each(
        reference!("Valhara"),
        WeaponSet::Second,
        &choice(None, &[(Item, FANATICISM)]),
    );
    assert_eq!(with_fanaticism, [fanaticism.clone(), fanaticism]);
}

/// Holy Freeze slows the enemies, not its bearer.
#[tag(integration)]
#[test]
fn an_aura_that_slows_the_enemies_gives_no_line_of_speed() {
    let clood = values(
        &reference!("Clood"),
        WeaponSet::First,
        &choice(Some(HOLY_FREEZE), &[]),
    );
    assert_eq!(speeds(clood), []);
}

/// The barbarian of act 5 in Hell (type 38 of `hireling.txt`) at level 92, without any item. Its
/// Iron Skin is a passive skill: it counts whatever the auras. Its level is 12 + 12 levels × 6 / 32.
/// The sum with Defiance is to check in the game.
#[tag(integration)]
#[test]
fn iron_skin_of_a_barbarian_mercenary_raises_its_whole_defense() {
    let barbarian = |character: Character| Character {
        mercenary_type: Some(38),
        mercenary_experience: Some(110_609_912),
        merc_items: Vec::new(),
        ..character
    };
    let defense = |character: &Character, choice: &AuraChoice| {
        let changed = of_the_mercenary(character, WeaponSet::First, choice).expect("Iron Skin");
        assert_eq!(changed.attack_rating, None);
        assert_eq!(changed.damage, None);
        raised(changed.defense)
    };
    let iron_skin = Source::Skill {
        skill_id: IRON_SKIN,
        level: 14,
    };
    // 1332 + 35 × 12 + 144 / 4 = 1788, × (30 + 13 × 10) %
    assert_eq!(
        defense(&barbarian(reference!("Eikar")), &AuraChoice::default()),
        Some((4648, vec![(iron_skin.clone(), 2860)]))
    );
    // Defiance 1 of Baltazar: 1788 × (160 + 70) %, rounded down once
    assert_eq!(
        defense(
            &barbarian(reference!("Baltazar")),
            &choice(Some(DEFIANCE), &[])
        ),
        Some((
            5900,
            vec![(iron_skin, 2861), (aura(DEFIANCE, 1, Own), 1251)]
        ))
    );
}

/// The barbarian of act 5 in Hell (type 38 of `hireling.txt`) at level 91, with these items.
fn barbarian_of_level_91(merc_items: Vec<SavedItem>) -> Character {
    Character {
        mercenary_type: Some(38),
        mercenary_experience: Some(106_659_280),
        merc_items,
        ..reference!("Eikar")
    }
}

/// An item `code` that the mercenary wears at `body_location`.
fn worn(code: &str, body_location: u8, defense: Option<i32>, stats: &[(i32, i32)]) -> SavedItem {
    let stats = stats.iter().map(|&(id, value)| ItemStat {
        id,
        layer: 0,
        value,
    });
    SavedItem {
        code: code.to_owned(),
        mode: Mode::Equipped,
        body_location,
        defense,
        stats: stats.collect(),
        ..SavedItem::new(0)
    }
}

/// The game shows these values: 4555 without any item, in town and out of town, 6513 with an
/// armour of defense 753 alone, and 6991 with a helm of defense 184 too.
#[tag(unit)]
#[test]
fn iron_skin_raises_the_defense_of_a_mercenary_like_the_game() {
    let defense = |character: &Character| {
        let mercenary = mercenary_statistics(GameKind::Warlock, character).expect("a mercenary");
        assert_eq!(mercenary.level, 91);
        let changed = of_the_mercenary(character, WeaponSet::First, &AuraChoice::default());
        raised(changed.expect("Iron Skin").defense)
    };
    let iron_skin = Source::Skill {
        skill_id: IRON_SKIN,
        level: 14,
    };
    let armour = worn("uld", 3, Some(753), &[]);
    let helm = worn("uh9", 1, Some(184), &[]);
    // 1332 + 35 × 11 + 142 / 4 = 1752, × (100 + 160) %
    assert_eq!(
        defense(&barbarian_of_level_91(Vec::new())),
        Some((4555, vec![(iron_skin.clone(), 2803)]))
    );
    // the defense of the armour is raised too: (1752 + 753) × 260 %
    assert_eq!(
        defense(&barbarian_of_level_91(vec![armour.clone()])),
        Some((6513, vec![(iron_skin.clone(), 4008)]))
    );
    assert_eq!(
        defense(&barbarian_of_level_91(vec![armour, helm])),
        Some((6991, vec![(iron_skin, 4302)]))
    );
}

/// The game shows 233–249.
#[tag(unit)]
#[test]
fn a_barbarian_mercenary_without_a_weapon_hits_like_in_the_game() {
    let barbarian = barbarian_of_level_91(Vec::new());
    let damages = mercenary_damage(GameKind::Warlock, &barbarian).expect("a mercenary");
    let damages: Vec<(i64, i64)> = damages.iter().map(|hit| (hit.min, hit.max)).collect();
    // (72 + 1) and (76 + 2), × (100 + 220) %
    assert_eq!(damages, [(233, 249)]);
}

/// The poison damage that `item` of `uniqueitems.txt` or of `magicsuffix.txt` gives: `rate` per
/// frame, in 256ths, for `frames`.
fn poison(rate: i32, frames: i32) -> [(i32, i32); 3] {
    [
        (POISON_MIN, rate),
        (POISON_MAX, rate),
        (POISON_LENGTH, frames),
    ]
}

/// Wormskull (`uniqueitems.txt`): "+80 poison damage over 8 seconds" on its card.
fn wormskull() -> SavedItem {
    worn("bhm", 1, Some(34), &poison(102, 200))
}

/// The barbarian of level 91 with the armour of the captures, `helm`, a War Sword of Blight
/// (`magicsuffix.txt`: 24 per frame over 75 frames) in the right hand and a Dimensional Blade of 1–94
/// lightning damage in the left one.
fn with_two_swords(helm: Option<SavedItem>) -> Character {
    let lightning = [(LIGHTNING_MIN, 1), (LIGHTNING_MAX, 94)];
    let mut items = vec![
        worn("uld", 3, Some(753), &[(COLD_RESISTANCE, 30)]),
        worn("wsd", 4, None, &poison(24, 75)),
        worn("9cr", 5, None, &lightning),
    ];
    items.extend(helm);
    barbarian_of_level_91(items)
}

/// A kind of damage, its bounds and the length of a poison, in seconds.
type Hit = (DamageKind, i64, i64, Option<i64>);

/// The damages of `barbarian` with each of its two swords.
fn of_each_sword(barbarian: &Character) -> [Vec<Hit>; 2] {
    let choice = AuraChoice::default();
    mercenary_two_weapons(GameKind::Warlock, barbarian, WeaponSet::First, &choice)
        .expect("two swords")
        .map(|sword| {
            let hits = sword.damage.iter();
            hits.map(|hit| (hit.kind, hit.min, hit.max, hit.seconds()))
                .collect()
        })
}

/// The defense of `barbarian` with Iron Skin, and the level of this skill.
fn with_iron_skin(barbarian: &Character) -> (i64, i64) {
    let changed = of_the_mercenary(barbarian, WeaponSet::First, &AuraChoice::default());
    let (defense, skills) = raised(changed.expect("Iron Skin").defense).expect("Iron Skin");
    let [
        (
            Source::Skill {
                skill_id: IRON_SKIN,
                level,
            },
            _,
        ),
    ] = skills[..]
    else {
        panic!("Iron Skin alone: {skills:?}");
    };
    (defense, level)
}

/// The game shows 323–374 and 352–528, and the defense 6601. The poison of the helm counts for the two
/// swords, that of a sword for it alone. The rates of two poisons add up over the mean of their
/// lengths: each one rounded down on its own would give 54 + 12.
#[tag(unit)]
#[test]
fn the_poison_of_the_helm_of_a_barbarian_mercenary_counts_for_its_two_swords() {
    let barbarian = with_two_swords(Some(wormskull()));
    assert_eq!(
        of_each_sword(&barbarian),
        [
            // (102 + 24) × (200 + 75) / 2 frames / 256
            vec![
                (DamageKind::Physical, 256, 307, None),
                (DamageKind::Poison, 67, 67, Some(5))
            ],
            vec![
                (DamageKind::Physical, 272, 355, None),
                (DamageKind::Lightning, 1, 94, None),
                (DamageKind::Poison, 79, 79, Some(8)),
            ],
        ]
    );
    assert_eq!(with_iron_skin(&barbarian), (6601, 14));
}

/// The game shows the defense 7430 with a helm of +1 to all skills (defense 87, +184 %), and 7411 with a
/// Harlequin Crest of +2 to all skills and +2 to the attributes. The strength raises the damages to
/// 264–316 and 274–451.
#[tag(unit)]
#[test]
fn a_bonus_to_all_skills_raises_the_iron_skin_of_a_mercenary() {
    let helm = [(ENHANCED_DEFENSE, 184), (ALL_SKILLS, 1)];
    let helm = with_two_swords(Some(worn("xsk", 1, Some(87), &helm)));
    // (1752 + 753 + 247) × 270 %
    assert_eq!(with_iron_skin(&helm), (7430, 15));
    let harlequin = [
        (ALL_SKILLS, 2),
        (STRENGTH, 2),
        (DEXTERITY, 2),
        // 12 / 8 per level
        (LIFE_PER_LEVEL, 12),
        (FIRE_RESISTANCE, 15),
        (COLD_RESISTANCE, 15),
        (LIGHTNING_RESISTANCE, 15),
        (POISON_RESISTANCE, 15),
    ];
    let harlequin = with_two_swords(Some(worn("uap", 1, Some(141), &harlequin)));
    // (1717 + 144 / 4 + 753 + 141) × 280 %
    assert_eq!(with_iron_skin(&harlequin), (7411, 16));
    let shown = mercenary_statistics(GameKind::Warlock, &harlequin).expect("a mercenary");
    let shown = shown.equipped;
    assert_eq!(
        (shown.strength, shown.dexterity, shown.life),
        (222, 144, 2311)
    );
    let in_hell = shown.resistances.map(|[_, _, hell]| hell);
    let expected = Elements {
        fire: 74,
        cold: 75,
        lightning: 74,
        poison: 74,
    };
    assert_eq!(in_hell, expected);
    assert_eq!(
        of_each_sword(&harlequin),
        [
            vec![
                (DamageKind::Physical, 257, 309, None),
                (DamageKind::Poison, 7, 7, Some(3))
            ],
            vec![
                (DamageKind::Physical, 273, 357, None),
                (DamageKind::Lightning, 1, 94, None)
            ],
        ]
    );
}

/// The game shows these poison damages for a Warlock with bare hands: 15 with a charm of Venom,
/// 82 with Wormskull too, and 133 with a charm of Anthrax too (`magicsuffix.txt`: 39 per frame
/// over 100 frames, and 86 over 150). Each one rounded down on its own would give 81, then 131.
#[tag(integration)]
#[test]
fn the_poisons_of_a_character_add_up_over_the_mean_of_their_lengths() {
    let mut eikar = reference!("Eikar");
    eikar.items.retain(|item| item.mode != Mode::Equipped);
    let shown = |character: &Character| {
        let damages = character_damage(GameKind::Warlock, character, WeaponSet::First);
        let mut poisons = damages
            .into_iter()
            .flatten()
            .filter(|hit| hit.kind == DamageKind::Poison);
        let hit = poisons.next().expect("a poison damage");
        (hit.min, hit.max, hit.seconds())
    };
    add_a_charm(&mut eikar, &poison(39, 100));
    assert_eq!(shown(&eikar), (15, 15, Some(4)));
    eikar.items.push(wormskull());
    assert_eq!(shown(&eikar), (82, 82, Some(6)));
    add_a_charm(&mut eikar, &poison(86, 150));
    assert_eq!(shown(&eikar), (133, 133, Some(6)));
}

/// A Trident with `stats` of its own and the runes and gems `sockets`, in the hand of a mercenary.
fn trident(stats: &[(i32, i32)], sockets: &[&str]) -> SavedItem {
    let socketed = sockets.iter().map(|&code| SavedItem {
        code: code.to_owned(),
        ..SavedItem::new(0)
    });
    SavedItem {
        socketed: socketed.collect(),
        ..worn("tri", 4, None, stats)
    }
}

/// The damages of the desert mercenary of level 90 and strength 199 of Valhara, with `items` alone.
fn of_a_desert_mercenary(items: Vec<SavedItem>) -> Option<Vec<Damage>> {
    let valhara = Character {
        merc_items: items,
        ..reference!("Valhara")
    };
    mercenary_damage(GameKind::Warlock, &valhara)
}

/// The poison damage among `damages`, and its length in seconds.
fn poison_of(damages: Option<Vec<Damage>>) -> (i64, i64, Option<i64>) {
    let damages = damages.expect("a damage");
    let poison = damages.last().expect("a poison damage");
    assert_eq!(poison.kind, DamageKind::Poison);
    (poison.min, poison.max, poison.seconds())
}

/// The game shows 191–215 without a weapon, and 391–430 with a Trident that holds Tal (`gems.txt`:
/// 154 per frame over 125 frames) and a Perfect Emerald (143 over 179).
#[tag(unit)]
#[test]
fn the_poisons_in_the_sockets_of_a_weapon_add_up_over_the_mean_of_their_lengths() {
    let naked = of_a_desert_mercenary(Vec::new());
    assert_eq!(shown_by_the_game(naked), (191, 215));
    let damages = of_a_desert_mercenary(vec![trident(&[], &["r07", "gpg"])]);
    // 297 × 152 / 256
    assert_eq!(poison_of(damages.clone()), (176, 176, Some(6)));
    assert_eq!(shown_by_the_game(damages), (391, 430));
}

/// Deduced from the rule of the sockets, to check in the game: the poison of the item itself is one
/// more source, and each source of an item has its own length in the mean of the wearer.
#[tag(unit)]
#[test]
fn every_poison_of_every_item_has_its_length_in_the_mean() {
    // of Blight: 24 per frame over 75 frames. 178 × 100 / 256 = 69.5
    let of_blight = trident(&poison(24, 75), &["r07"]);
    let damages = of_a_desert_mercenary(vec![of_blight]);
    assert_eq!(poison_of(damages), (69, 69, Some(4)));
    // 399 × (125 + 179 + 200) / 3 / 256 = 261.8
    let damages = of_a_desert_mercenary(vec![trident(&[], &["r07", "gpg"]), wormskull()]);
    assert_eq!(poison_of(damages), (261, 261, Some(6)));
}

/// The game shows 263–314 for the War Sword and 273–449 for the Dimensional Blade: the poison
/// damage of the first counts for it alone, like the lightning damage of the second.
#[tag(unit)]
#[test]
fn each_sword_of_a_barbarian_mercenary_hits_like_in_the_game() {
    // (72–76 + 8–20) and (72–76 + 13–35), × (100 + 220) %
    assert_eq!(
        of_each_sword(&with_two_swords(None)),
        [
            vec![
                (DamageKind::Physical, 256, 307, None),
                (DamageKind::Poison, 7, 7, Some(3))
            ],
            vec![
                (DamageKind::Physical, 272, 355, None),
                (DamageKind::Lightning, 1, 94, None)
            ],
        ]
    );
}

/// The barbarian of act 5 in Hell (type 38 of `hireling.txt`) at level 92, hired by Valhara, with
/// a Short Sword in each hand: attack rating 2745, 75–84 and 222 % for its strength. Its first
/// sword bears Holy Fire 1.
#[tag(unit)]
#[test]
fn the_auras_count_for_each_of_the_two_swords_of_a_mercenary() {
    let sword = |body_location, auras: &[(i32, i32)]| SavedItem {
        code: "ssd".to_owned(),
        mode: Mode::Equipped,
        body_location,
        stats: auras
            .iter()
            .map(|&(layer, value)| ItemStat {
                id: ITEM_AURA,
                layer,
                value,
            })
            .collect(),
        ..SavedItem::new(0)
    };
    let valhara = Character {
        mercenary_type: Some(38),
        mercenary_experience: Some(110_609_912),
        merc_items: vec![sword(4, &[(HOLY_FIRE, 1)]), sword(5, &[])],
        ..reference!("Valhara")
    };
    let swords = |choice: &AuraChoice| {
        mercenary_two_weapons(GameKind::Warlock, &valhara, WeaponSet::Second, choice)
            .expect("two swords")
    };
    assert_eq!(
        swords(&AuraChoice::default()).map(|sword| sword.with_skills),
        [None, None]
    );
    let choice = choice(None, &[(Item, FANATICISM), (MercenaryItem, HOLY_FIRE)]);
    // 2745 × 140 %, 75–84 × (322 + 25) %, and 6–18 of fire
    for sword in swords(&choice) {
        assert_eq!(sword.attack_rating.with_items, 2745);
        let changed = sword.with_skills.expect("the auras");
        let rating = raised(changed.attack_rating).map(|(value, _)| value);
        assert_eq!(rating, Some(3843));
        let damages = hits(changed.damage).into_iter();
        let damages: Vec<(i64, i64)> = damages.map(|(_, min, max, _)| (min, max)).collect();
        assert_eq!(damages, [(260, 291), (6, 18)]);
    }
    // each sword has its own damages
    let changed = of_the_mercenary(&valhara, WeaponSet::Second, &choice);
    assert_eq!(changed.expect("the attack rating").damage, None);
}
