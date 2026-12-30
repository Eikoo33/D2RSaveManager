//! Attack rating and damages of the reference characters (`backend/testdata/saves/`) with a skill
//! selected. The values of the plain attack, and those that the comment of a test names a capture,
//! are those that captures of the game show. The others follow from the tables of the game: they are
//! to check in the game.

use d2r_core::placement::attributes::WeaponSet::{self, First, Second};
use d2r_core::statistics::auras::{
    AuraChoice, AuraOrigin, available_auras, available_mercenary_auras,
};
use d2r_core::statistics::damage::DamageKind;
use d2r_core::statistics::selected_skill::{
    SelectedSkill, SkillHits, character_selected_skill, mercenary_selected_skill,
};
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::item_stat::ItemStat;
use d2r_game_data::skills_and_classes::SkillsAndClasses;
use d2r_save::character::{Character, read_d2s};
use d2r_save::item::{Item, Mode};
use d2r_test_tag::tag;

/// Identifiers of skills (`skills.txt`).
const ATTACK: i32 = 0;
const MAGIC_ARROW: i32 = 6;
const JAB: i32 = 10;
const COLD_ARROW: i32 = 11;
const MULTIPLE_SHOT: i32 = 12;
const STRAFE: i32 = 26;
const SMITE: i32 = 97;
const RESIST_FIRE: i32 = 100;
const HOLY_FIRE: i32 = 102;
const HOLY_SHIELD: i32 = 117;
const ZEAL: i32 = 106;
const VENGEANCE: i32 = 111;
const FANATICISM: i32 = 122;
const HOLY_FREEZE: i32 = 114;
const HOLY_SHOCK: i32 = 118;
const BERSERK: i32 = 152;
const TIGER_STRIKE: i32 = 254;
const DRAGON_TALON: i32 = 255;
const FISTS_OF_FIRE: i32 = 259;
const DRAGON_CLAW: i32 = 260;
const CLAWS_OF_THUNDER: i32 = 269;
const DRAGON_TAIL: i32 = 270;
const BLADES_OF_ICE: i32 = 274;
const DRAGON_FLIGHT: i32 = 275;
const ROYAL_STRIKE: i32 = 280;

/// `item_nonclassskill` (`itemstatcost.txt`).
const ANY_CLASS_SKILL: i32 = 97;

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

/// What the skill `skill_id` of `character` gives with `weapon_set` and the auras of `choice`.
fn hits(
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
    skill_id: i32,
) -> SkillHits {
    let kind = GameKind::Warlock;
    of_hits(character_selected_skill(
        kind, character, weapon_set, choice, skill_id,
    ))
}

/// The hits of `selected`, a skill that hits.
fn of_hits(selected: Option<SelectedSkill>) -> SkillHits {
    match selected {
        Some(SelectedSkill::Hits(hits)) => hits,
        other => panic!("{other:?}"),
    }
}

/// With each weapon, the attack rating, then the damage as the Character screen of the game shows
/// it: the sum of the damages of every kind. The lines of each value add up to it.
fn screen(hits: &SkillHits) -> Vec<(Option<i64>, i64, i64)> {
    let with_a_weapon = hits.weapons.iter().map(|hit| {
        let rating = hit.attack_rating.as_ref().map(|rating| {
            let lines = rating.detail.iter().map(|part| part.value);
            assert_eq!(lines.sum::<i64>(), rating.value);
            rating.value
        });
        let damages = hit.damage.as_ref().expect("a damage");
        for damage in damages {
            let (min, max) = damage
                .detail
                .iter()
                .fold((0, 0), |(min, max), part| (min + part.min, max + part.max));
            assert_eq!((min, max), (damage.min, damage.max), "{:?}", damage.kind);
        }
        let min = damages.iter().map(|damage| damage.min).sum();
        let max = damages.iter().map(|damage| damage.max).sum();
        (rating, min, max)
    });
    with_a_weapon.collect()
}

/// [`screen`] without any aura switched on.
fn alone(
    character: &Character,
    weapon_set: WeaponSet,
    skill_id: i32,
) -> Vec<(Option<i64>, i64, i64)> {
    screen(&hits(
        character,
        weapon_set,
        &AuraChoice::default(),
        skill_id,
    ))
}

/// Captures of the game, but the attack rating of Qarom.
#[tag(integration)]
#[test]
fn the_plain_attack_has_the_values_of_the_sheet_that_the_game_shows() {
    let picsou = reference!("Picsou");
    // Grief, then a Phase Blade
    assert_eq!(
        alone(&picsou, First, ATTACK),
        [(Some(1742), 541, 632), (Some(1742), 136, 202)]
    );
    // two wands Suicide Branch
    assert_eq!(
        alone(&picsou, Second, ATTACK),
        [(Some(968), 85, 158), (Some(968), 85, 158)]
    );
    // a bow and its quiver
    let valhara = reference!("Valhara");
    assert_eq!(alone(&valhara, First, ATTACK), [(Some(5446), 919, 6302)]);
    // bare hands
    let clood = reference!("Clood");
    assert_eq!(alone(&clood, First, ATTACK), [(Some(570), 2, 8)]);
}

/// Berserk of Picsou, 20 points, with 15 points in Howl and 20 in Battle Orders:
///
/// - weapon set I, level 25: 150 + 24 × 15 + (15 + 20) × 10 = 860 % of damage and
///   100 + 24 × 15 = 460 % of attack rating. The swords have 31–35 × (201 + 860) / 100 = 328–371,
///   and 400 more for Grief. The elements add 79–162 to Grief and 74–132 to the Phase Blade. The
///   attack rating is 968 × (180 + 460) / 100 = 6195.
/// - weapon set II, level 27: 890 % and 490 %. The wands have 8–18 × (148 + 890) / 100 = 83–186,
///   and 74–132 of elements. The attack rating is 968 × (100 + 490) / 100 = 5711.
#[tag(integration)]
#[test]
fn berserk_of_the_reference_barbarian_hits_with_each_of_its_two_weapons() {
    let picsou = reference!("Picsou");
    assert_eq!(
        alone(&picsou, First, BERSERK),
        [(Some(6195), 807, 933), (Some(6195), 402, 503)]
    );
    assert_eq!(
        alone(&picsou, Second, BERSERK),
        [(Some(5711), 157, 318), (Some(5711), 157, 318)]
    );
}

/// Captures of the game: Picsou with both hands empty. Berserk has 25 levels without his wands.
#[tag(integration)]
#[test]
fn berserk_with_bare_hands_has_the_values_that_the_game_shows() {
    let mut picsou = reference!("Picsou");
    let is_in_a_hand =
        |item: &Item| item.mode == Mode::Equipped && [11, 12].contains(&item.body_location);
    picsou.items.retain(|item| !is_in_a_hand(item));
    assert_eq!(alone(&picsou, Second, ATTACK), [(Some(968), 75, 134)]);
    assert_eq!(alone(&picsou, Second, BERSERK), [(Some(5420), 84, 152)]);
}

/// Strafe of Valhara, 20 points, with 20 points in Guided Arrow and 20 in Multiple Shot, and her
/// Penetrate at 105 %:
///
/// - weapon set I, level 29, a capture of the game: 5 + 28 × 5 + 20 × 10 + 20 × 5 = 445 % of damage and
///   30 + 28 × 9 = 282 % of attack rating. Her bow has 108–744 × (836 + 445) / 100 = 1383–9530,
///   and 17–83 of elements. The attack rating is 2657 × (205 + 282) / 100 = 12939.
/// - weapon set II, level 26: 430 % and 255 %. Her bow has 33–136 × (846 + 430) / 100 = 421–1735,
///   and 17–83 of elements. The attack rating is 2707 × (205 + 255) / 100 = 12452.
/// - weapon set I with Might 18 and Concentration 20 of her mercenary: 210 + 345 = 555 % more.
///   108–744 × (1281 + 555) / 100 = 1982–13659, and 17–83.
#[tag(integration)]
#[test]
fn strafe_of_the_reference_amazon_with_and_without_the_auras_of_her_mercenary() {
    let valhara = reference!("Valhara");
    assert_eq!(alone(&valhara, First, STRAFE), [(Some(12939), 1400, 9613)]);
    assert_eq!(alone(&valhara, Second, STRAFE), [(Some(12452), 438, 1818)]);
    let choice = AuraChoice::by_default(&available_auras(
        GameKind::Warlock,
        &valhara,
        First,
        &AuraChoice::default(),
    ));
    assert_eq!(
        screen(&hits(&valhara, First, &choice, STRAFE)),
        [(Some(12939), 1999, 13742)]
    );
}

/// Multiple Shot of Valhara, 20 points, with 20 points in Guided Arrow: 20 × 12 = 240 % of damage,
/// and no percent of attack rating. It keeps 96 / 128 of the whole damage, rounded down once.
///
/// - weapon set I, a capture of the game: 108–744 × (836 + 240) / 100 = 1162–8005, and 17–83 of
///   elements for the whole weapon. The part is 871.5–6003.75 and 12.75–62.25. Their sum is
///   884.25–6066. Each kind rounded down apart would give 882–6064.
/// - weapon set II: 33–136 × (846 + 240) / 100 = 358–1476. The part is 268.5–1107 and 12.75–62.25.
///   The sum is 281.25–1169.25. The attack rating is 2707 × 205 / 100 = 5549.
/// - weapon set II with the Fanaticism 1 of her bow, a capture of the game: 50 % more are 1136 %, so
///   374–1544. The part is 280.5–1158, and the sum 293.25–1220.25.
#[tag(integration)]
#[test]
fn multiple_shot_of_the_reference_amazon_keeps_a_part_of_her_whole_damage() {
    let valhara = reference!("Valhara");
    let shot = |weapon_set| alone(&valhara, weapon_set, MULTIPLE_SHOT);
    assert_eq!(shot(First), [(Some(5446), 884, 6066)]);
    assert_eq!(shot(Second), [(Some(5549), 281, 1169)]);
    let fanaticism = AuraChoice {
        others: [(AuraOrigin::Item, FANATICISM)].into(),
        ..AuraChoice::default()
    };
    let with_the_aura = screen(&hits(&valhara, Second, &fanaticism, MULTIPLE_SHOT));
    assert_eq!(with_the_aura, [(Some(6632), 293, 1220)]);
}

/// Magic Arrow and Cold Arrow of Valhara, 1 point each. Her plain attack has 919–6302 with the
/// weapon set I and 296–1233 with the weapon set II:
///
/// - weapon set I, level 10: 10 + 9 × 9 = 91 % of attack rating, 2657 × (205 + 91) / 100 = 7864.
///   Magic Arrow adds 10 of physical damage. Cold Arrow adds 6 + 7 × 4 + 2 × 5 = 44 and 46 half
///   points of cold: 22–23.
/// - weapon set II, level 7: 64 %, 2707 × (205 + 64) / 100 = 7281. Magic Arrow adds 7, and Cold
///   Arrow 6 + 6 × 4 = 30 and 32 half points: 15–16.
#[tag(integration)]
#[test]
fn the_arrows_of_the_reference_amazon_add_their_own_damage_to_her_plain_attack() {
    let valhara = reference!("Valhara");
    let [(_, min, max)] = alone(&valhara, Second, ATTACK)[..] else {
        panic!("one weapon");
    };
    assert_eq!((min, max), (296, 1233));
    let arrow = |weapon_set, skill_id| alone(&valhara, weapon_set, skill_id);
    assert_eq!(arrow(First, MAGIC_ARROW), [(Some(7864), 929, 6312)]);
    assert_eq!(arrow(First, COLD_ARROW), [(Some(7864), 941, 6325)]);
    assert_eq!(arrow(Second, MAGIC_ARROW), [(Some(7281), 303, 1240)]);
    assert_eq!(arrow(Second, COLD_ARROW), [(Some(7281), 311, 1249)]);
}

/// Zeal of Qarom, 20 points, with 3 points in Sacrifice. His strength of 159 gives 159 % to his
/// bare hands, of 1–4 with his items. They have 15–45 of cold and 2–10 of lightning too:
///
/// - weapon set I, level 23: 19 × 6 + 3 × 12 = 150 % of damage and 10 + 22 × 10 = 230 % of attack
///   rating. 1–4 × (259 + 150) / 100 = 4–16, and 1085 × (100 + 230) / 100 = 3580.
/// - weapon set II, level 25: 162 % and 250 %. 1–4 × (259 + 162) / 100 = 4–16, and
///   1085 × (100 + 250) / 100 = 3797.
#[tag(integration)]
#[test]
fn zeal_of_the_reference_paladin_with_bare_hands() {
    let qarom = reference!("Qarom");
    assert_eq!(alone(&qarom, First, ATTACK), [(Some(1085), 19, 65)]);
    assert_eq!(alone(&qarom, First, ZEAL), [(Some(3580), 21, 71)]);
    assert_eq!(alone(&qarom, Second, ZEAL), [(Some(3797), 21, 71)]);
}

/// Vengeance of Clood with bare hands, 1 point, level 3 with his items: 70 + 2 × 6 = 82 %, and 10 %
/// per point of Resist Fire 6 and of Resist Lightning 6, 142 %. His hands have 1–2, and his items
/// 1–6 of lightning: 1–2, 1.4–2.8 of fire, 0.8–1.6 of cold and 1–6 + 1.4–2.8 of lightning. The
/// attack rating is 570 × (100 + 20 + 2 × 10) / 100 = 798.
#[tag(integration)]
#[test]
fn vengeance_of_a_reference_paladin_with_bare_hands() {
    let clood = reference!("Clood");
    assert_eq!(alone(&clood, First, VENGEANCE), [(Some(798), 4, 13)]);
    assert_eq!(alone(&clood, Second, VENGEANCE), [(Some(798), 4, 13)]);
}

/// Smite of Qarom, 1 point, with 6 points in Holy Shield. His weapon set II only has his Ancient
/// Shield, 10–82. His charm of 2 of maximum damage does not count, nor do his elements.
///
/// Smite is at level 6: 15 + 5 × 15 = 90 %. Holy Shield is at level 11: 3 + 7 × 2 + 3 × 3 = 26 and
/// 6 + 7 × 2 + 3 × 3 = 29. His strength of 159 gives 159 %. (10 + 26) × 349 / 100 = 125, and
/// (82 + 29) × 349 / 100 = 387.
#[tag(integration)]
#[test]
fn smite_of_the_reference_paladin_with_his_shield() {
    let qarom = reference!("Qarom");
    let smite = |active: &[i32]| {
        let choice = AuraChoice {
            timed: active.iter().copied().map(Into::into).collect(),
            ..AuraChoice::default()
        };
        let kind = GameKind::Warlock;
        screen(&of_hits(character_selected_skill(
            kind, &qarom, Second, &choice, SMITE,
        )))
    };
    assert_eq!(smite(&[HOLY_SHIELD]), [(None, 125, 387)]);
    // 10 × 349 / 100, and 82 × 349 / 100
    assert_eq!(smite(&[]), [(None, 34, 286)]);
    let without_a_shield = character_selected_skill(
        GameKind::Warlock,
        &qarom,
        First,
        &AuraChoice::default(),
        SMITE,
    );
    assert_eq!(without_a_shield, Some(SelectedSkill::OtherWeaponNeeded));
}

/// The line "Attack Damage" of `character` with bare hands, then the line of its own aura `aura`,
/// both with this aura active.
fn with_the_aura(character: &Character, aura: i32) -> [(i64, i64); 2] {
    let choice = AuraChoice {
        own: [Some(aura); 2],
        ..AuraChoice::default()
    };
    let attack = screen(&hits(character, First, &choice, ATTACK))[0];
    match character_selected_skill(GameKind::Warlock, character, First, &choice, aura) {
        Some(SelectedSkill::Spell(damages)) => {
            assert_eq!(damages.len(), 1);
            [(attack.1, attack.2), (damages[0].min, damages[0].max)]
        }
        other => panic!("{other:?}"),
    }
}

/// Captures of the game, with bare hands. Holy Freeze, level 3, has no synergy: 4 and 5 × 2.
/// Holy Shock, level 22, has 12 % per point of Resist Lightning 6: 1.7 and 176 × 172 % = 302.7,
/// whose whole points are doubled. 302.7 × 2 would be 605.
#[tag(integration)]
#[test]
fn the_damage_of_holy_freeze_and_of_holy_shock_that_the_game_shows() {
    let clood = reference!("Clood");
    assert_eq!(with_the_aura(&clood, HOLY_FREEZE), [(22, 33), (4, 10)]);
    assert_eq!(with_the_aura(&clood, HOLY_SHOCK), [(3, 1824), (1, 604)]);
}

/// Holy Fire of Clood, level 3: 2 and 5, with 21 % per point of Resist Fire. The save has 6
/// points: 4.5 and 11.3. It is an older copy: Clood had 7 points when the game showed 31–82 and
/// 4–24. With them, 4.9 and 12.35 give these four values.
#[tag(integration)]
#[test]
fn the_damage_of_holy_fire_that_the_game_shows_with_one_more_point_in_resist_fire() {
    let mut clood = reference!("Clood");
    assert_eq!(with_the_aura(&clood, HOLY_FIRE), [(29, 75), (4, 22)]);
    let ids = SkillsAndClasses::game(GameKind::Warlock).class_skill_ids(clood.class_id);
    let resist_fire = ids.iter().position(|&id| id == RESIST_FIRE);
    clood.skills[resist_fire.expect("a skill of the class")] += 1;
    assert_eq!(with_the_aura(&clood, HOLY_FIRE), [(31, 82), (4, 24)]);
}

/// The tooltip of the skill in the game: Holy Fire of Qarom, level 29, deals 457–1144 around him.
/// 127 and 159 half points × 720 % are 457.2 and 572.4.
#[tag(integration)]
#[test]
fn the_damage_of_holy_fire_that_its_tooltip_shows() {
    let [_, around] = with_the_aura(&reference!("Qarom"), HOLY_FIRE);
    assert_eq!(around, (457, 1144));
}

/// The same capture without his charm of 1 level of the offensive auras and of 2 of maximum
/// damage: Holy Fire is at level 28. 119 and 150 half points × 720 % are 428.4 and 540.
#[tag(integration)]
#[test]
fn the_damage_of_holy_fire_that_its_tooltip_shows_without_a_charm() {
    let mut qarom = reference!("Qarom");
    let count = qarom.items.len();
    let is_the_charm = |item: &Item| {
        item.stats
            .iter()
            .any(|stat| (stat.id, stat.value) == (22, 2))
    };
    qarom.items.retain(|item| !is_the_charm(item));
    assert_eq!(qarom.items.len(), count - 1);
    let [_, around] = with_the_aura(&qarom, HOLY_FIRE);
    assert_eq!(around, (428, 1080));
}

/// The charges of Anjali, without a charge. Her claws have 178–377 and 181–386, and 18–54 of cold and
/// 2–23 of lightning with her items. Captures of the game show both claws for Fists of Fire, and the
/// first one for Royal Strike, that the game names Phoenix Strike.
#[tag(integration)]
#[test]
fn the_charges_of_the_reference_assassin() {
    let anjali = reference!("Anjali");
    for (skill_id, rating) in [
        (FISTS_OF_FIRE, 4327),
        (CLAWS_OF_THUNDER, 4634),
        (BLADES_OF_ICE, 4557),
    ] {
        let claws = [(Some(rating), 198, 454), (Some(rating), 201, 463)];
        assert_eq!(alone(&anjali, Second, skill_id), claws);
        // her weapon set I has no claw
        let choice = AuraChoice::default();
        let first = character_selected_skill(GameKind::Warlock, &anjali, First, &choice, skill_id);
        assert_eq!(first, Some(SelectedSkill::OtherWeaponNeeded));
    }
    let royal_strike = |weapon_set| alone(&anjali, weapon_set, ROYAL_STRIKE);
    let claws = [(Some(4327), 198, 454), (None, 201, 463)];
    assert_eq!(royal_strike(Second), claws);
    assert_eq!(royal_strike(First), [(Some(3178), 18, 66)]);
}

/// Two skills of the claws of Anjali that captures of the game show. The game only shows the damage
/// of the first claw for Tiger Strike.
#[tag(integration)]
#[test]
fn dragon_claw_and_tiger_strike_of_the_reference_assassin() {
    let anjali = reference!("Anjali");
    let dragon_claw = [(Some(4596), 357, 790), (Some(4596), 362, 806)];
    assert_eq!(alone(&anjali, Second, DRAGON_CLAW), dragon_claw);
    let tiger_strike = [(Some(2872), 198, 454), (None, 201, 463)];
    assert_eq!(alone(&anjali, Second, TIGER_STRIKE), tiger_strike);
}

/// The kicks of Anjali, an assassin. Captures of the game show the values of her weapon set II. She
/// wears Heavy Boots, 4–10. Her strength of 82 gives them 82 × 120 / 100 = 98 %. Her attributes give
/// (82 + 98 − 20) / 4 and / 3, 40–53. Her attack rating is 766, and each of her two claws gives 20 %:
///
/// - weapon set II, Dragon Talon at level 17: 5 + 16 × 7 = 117 % of damage and 20 + 16 × 35 = 580 %
///   of attack rating. 4–10 × 315 / 100 = 12–31 and 40–53 × 217 / 100 = 86–115. The attack rating is
///   766 × (100 + 580 + 20) / 100 = 5362.
/// - weapon set II, Dragon Tail at level 15: 50 + 14 × 20 = 330 % of its kick as fire and
///   20 + 14 × 15 = 230 %. The kick has 4–10 × 198 / 100 + 40–53 = 47–72, and the fire
///   47–72 × 330 / 100 = 155–237. Her items add 18–54 of cold and 2–23 of lightning. The attack
///   rating is 766 × 350 / 100 = 2681.
/// - weapon set I, without a weapon, Dragon Talon at level 13: 89 % and 440 %.
///   4–10 × 287 / 100 = 11–28 and 40–53 × 189 / 100 = 75–100. 766 × 540 / 100 = 4136.
/// - weapon set I, Dragon Tail at level 11: 250 % as fire and 170 %. The fire is
///   47–72 × 250 / 100 = 117–180. Her items add 15–45 of cold and 2–18 of lightning. The attack
///   rating is 766 × 270 / 100 = 2068.
#[tag(integration)]
#[test]
fn the_kicks_of_the_reference_assassin() {
    let anjali = reference!("Anjali");
    let kick = |weapon_set, skill_id| alone(&anjali, weapon_set, skill_id);
    assert_eq!(kick(Second, DRAGON_TALON), [(Some(5362), 98, 146)]);
    assert_eq!(kick(Second, DRAGON_TAIL), [(Some(2681), 222, 386)]);
    assert_eq!(kick(First, DRAGON_TALON), [(Some(4136), 86, 128)]);
    assert_eq!(kick(First, DRAGON_TAIL), [(Some(2068), 181, 315)]);
    let fire = |weapon_set| {
        let tail = hits(&anjali, weapon_set, &AuraChoice::default(), DRAGON_TAIL);
        let damages = tail.weapons[0].damage.as_ref().expect("a damage");
        let fire = damages.iter().find(|part| part.kind == DamageKind::Fire);
        fire.map(|part| (part.min, part.max))
    };
    assert_eq!(fire(Second), Some((155, 237)));
    assert_eq!(fire(First), Some((117, 180)));
}

/// An amulet added in memory gives the three kicks to Qarom, at level 10. No reference save has
/// Dragon Flight. Qarom wears War Boots, 39–80, and his items have 2 of maximum damage. His strength
/// of 159 gives 159 × 120 / 100 = 190 % to the boots. His attributes give (159 + 154 − 20) / 4 and
/// / 3, 73–97. His attack rating is 1085:
///
/// - Dragon Talon: 5 + 9 × 7 = 68 % of damage and 20 + 9 × 35 = 335 % of attack rating.
///   39–82 × 358 / 100 = 139–293, and 73–97 × 168 / 100 = 122–162. 1085 × 435 / 100 = 4719.
/// - Dragon Flight: 100 + 9 × 35 = 415 % and 60 + 9 × 25 = 285 %. 39–82 × 705 / 100 = 274–578, and
///   73–97 × 515 / 100 = 375–499. 1085 × 385 / 100 = 4177.
/// - Dragon Tail: 50 + 9 × 20 = 230 % of its kick as fire and 20 + 9 × 15 = 155 %. The kick has
///   39–82 × 290 / 100 + 73–97 = 186–334, and the fire 186–334 × 230 / 100 = 427–768. His items add
///   15–45 of cold and 2–10 of lightning. The attack rating is 1085 × 255 / 100 = 2766.
#[tag(integration)]
#[test]
fn the_kicks_with_the_boots_of_the_reference_paladin() {
    let mut qarom = reference!("Qarom");
    let kicks = [DRAGON_TALON, DRAGON_TAIL, DRAGON_FLIGHT];
    let stats = kicks.map(|skill_id| ItemStat {
        id: ANY_CLASS_SKILL,
        layer: skill_id,
        value: 10,
    });
    qarom.items.push(Item {
        code: "amu".to_owned(),
        stats: stats.to_vec(),
        mode: Mode::Equipped,
        body_location: 2,
        ..Item::new(0)
    });
    assert_eq!(alone(&qarom, First, DRAGON_TALON), [(Some(4719), 261, 455)]);
    assert_eq!(
        alone(&qarom, First, DRAGON_FLIGHT),
        [(Some(4177), 649, 1077)]
    );
    assert_eq!(alone(&qarom, First, DRAGON_TAIL), [(Some(2766), 630, 1157)]);
}

/// Jab of the mercenaries, all of act 2, without any aura, then with their auras and those of the
/// items that act on them, the weapon set I of the character. Valhara's has a polearm, which the
/// table does not name for Jab. To check in the game.
#[tag(integration)]
#[test]
fn jab_of_the_reference_mercenaries() {
    let kind = GameKind::Warlock;
    let jab = |character: &Character, choice: &AuraChoice| {
        screen(&of_hits(mercenary_selected_skill(
            kind, character, First, choice, JAB,
        )))
    };
    for (character, rating, alone, with_auras) in [
        (reference!("Anjali"), 8664, (257, 285), (382, 415)),
        (reference!("Baltazar"), 7182, (214, 243), (339, 373)),
        (reference!("Clood"), 7860, (228, 256), (353, 386)),
        (reference!("Eikar"), 8254, (242, 271), (367, 401)),
        (reference!("Ilda"), 13996, (703, 3690), (703, 3690)),
        (reference!("Lydia"), 8254, (242, 271), (392, 438)),
        (reference!("Picsou"), 6717, (1005, 4747), (1130, 4877)),
        (reference!("Qarom"), 6646, (188, 215), (294, 336)),
        (reference!("Valhara"), 15211, (480, 1123), (1163, 2461)),
    ] {
        let auras = available_mercenary_auras(kind, &character, First, &AuraChoice::default());
        for (choice, (min, max)) in [
            (AuraChoice::default(), alone),
            (AuraChoice::by_default(&auras), with_auras),
        ] {
            let shown = [(Some(rating), min, max)];
            assert_eq!(jab(&character, &choice), shown, "{}", character.name);
        }
    }
}

/// Holy Freeze 16 around a mercenary: 25 and 26, the maximum doubled. Clood's, whose type is of
/// Nightmare, has the same level.
#[tag(integration)]
#[test]
fn holy_freeze_around_the_reference_mercenaries() {
    for character in [
        reference!("Anjali"),
        reference!("Baltazar"),
        reference!("Clood"),
        reference!("Eikar"),
        reference!("Picsou"),
    ] {
        let choice = AuraChoice::default();
        let kind = GameKind::Warlock;
        let aura = mercenary_selected_skill(kind, &character, First, &choice, HOLY_FREEZE);
        let Some(SelectedSkill::Spell(damages)) = aura else {
            panic!("{aura:?}");
        };
        let damages = damages.iter();
        let bounds: Vec<_> = damages.map(|d| (d.kind, d.min, d.max)).collect();
        assert_eq!(bounds, [(DamageKind::Cold, 25, 52)], "{}", character.name);
    }
}
