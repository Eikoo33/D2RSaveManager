//! Attack rating and damages of a wearer that holds a weapon in each hand, one of each per
//! weapon: those of a character, as the Character screen of the game shows them, and those of
//! its mercenary.
//!
//! What the active items give counts for both weapons, but the stats of a weapon that act on
//! the hits (`damagerelated` of `itemstatcost.txt`): they count for this weapon alone. The
//! mastery of a weapon counts for the weapons of its type. An aura switched on
//! ([`auras`](super::auras)) counts for both weapons.
//!
//! Verified in the game: Picsou and his two swords. The capture shows the rule of the stats of
//! a weapon for the fire damage and for the normal damage; the others are to check. The
//! rule of a character is applied to a mercenary, without any skill of its own. The game
//! confirms the damage of each sword of a barbarian mercenary; its attack rating is to check.

use d2r_game_data::game_kind::GameKind;
use d2r_save::character::Character;

use super::attack::{AttackRating, character_rating, mercenary_rating};
use super::auras::AuraChoice;
use super::damage::{
    Damage, Weapon, character_weapons, in_whole_points, mercenary_weapon_damage, mercenary_weapons,
    weapon_damage,
};
use super::skill_bonuses::SkillBonuses;
use super::with_skills::ValueWithSkills;
use super::{Bonuses, Source};
use crate::placement::attributes::{
    StatTotals, WeaponSet, character_hit_totals, mercenary_hit_totals, mercenary_level,
};

/// The values of a wearer with one of the two weapons it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldWeapon {
    /// Index of the weapon in the items of the wearer.
    pub index: usize,
    /// The attack rating with this weapon, without the skills.
    pub attack_rating: AttackRating,
    /// The damages with this weapon, without the skills: those that are not 0, in the order of
    /// the game.
    pub damage: Vec<Damage>,
    /// The values that the skills change, `None` when they change none. For a mercenary, the
    /// auras and the active skills of its character that reach it count.
    pub with_skills: Option<HeldWeaponWithSkills>,
}

/// The values of a character with one of the two weapons it holds, with its passive skills and
/// the auras switched on.
/// A value that no skill changes is `None`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HeldWeaponWithSkills {
    /// The attack rating.
    pub attack_rating: Option<ValueWithSkills>,
    /// The damages, all of them when a skill changes one.
    pub damage: Option<Vec<Damage>>,
}

/// The values of `character` with each of the two weapons it holds with `weapon_set`: the one
/// of the right hand, then the one of the left hand, the auras of `choice` counted among its
/// skills. `None` unless it holds a weapon it can use in each hand.
pub fn character_two_weapons(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
) -> Option<[HeldWeapon; 2]> {
    let weapons = character_weapons(kind, character, weapon_set)?;
    let skills = SkillBonuses::of(kind, character, weapon_set, choice);
    Some(with_each(&weapons, |weapon, other| {
        let totals = character_hit_totals(kind, character, weapon_set, other);
        let on_hits = skills.with(Some(weapon));
        held_weapon(
            weapon.index,
            |skills| {
                let bonuses = Bonuses::from(totals.clone()).and_skills(skills);
                character_rating(kind, character, &bonuses)
            },
            |skills| {
                in_whole_points(weapon_damage(
                    kind,
                    character,
                    Some(weapon),
                    &totals,
                    skills,
                ))
            },
            &on_hits.attack_rating,
            &on_hits.damage,
        )
    }))
}

/// `character` with its two weapons exchanged, with the weapon set I, then II, for each one that
/// `exchanged` asks for: a simulation. A weapon set without a weapon it can use in each hand stays
/// as it is.
pub fn with_hands_exchanged(
    kind: GameKind,
    character: &Character,
    exchanged: [bool; 2],
) -> Character {
    let mut simulated = character.clone();
    let sets = [WeaponSet::First, WeaponSet::Second].into_iter();
    for (weapon_set, _) in sets.zip(exchanged).filter(|&(_, asked)| asked) {
        if let Some([right, left]) = character_weapons(kind, character, weapon_set) {
            simulated.items[right.index].body_location = character.items[left.index].body_location;
            simulated.items[left.index].body_location = character.items[right.index].body_location;
        }
    }
    simulated
}

/// The values of the mercenary of `character` with each of the two weapons it holds: the one of
/// the right hand, then the one of the left hand. They count the auras of `choice` and the skills
/// with a duration that it makes active: those of the character that reach the mercenary, with its
/// items of `weapon_set`, and those that the items of the mercenary cast. They never count a skill
/// of the mercenary. `None` unless it holds a weapon it can use in each hand.
pub fn mercenary_two_weapons(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
) -> Option<[HeldWeapon; 2]> {
    let mercenary = mercenary_level(kind, character)?;
    let weapons = mercenary_weapons(kind, character, mercenary)?;
    let skills = SkillBonuses::of_the_mercenary(kind, character, weapon_set, choice);
    let active = skills.active();
    Some(with_each(&weapons, |weapon, other| {
        let totals = mercenary_hit_totals(kind, character, mercenary, other);
        held_weapon(
            weapon.index,
            |auras| {
                let bonuses = Bonuses::from(totals.clone()).and_skills(auras);
                mercenary_rating(kind, mercenary, &bonuses)
            },
            |auras| {
                in_whole_points(mercenary_weapon_damage(
                    kind,
                    mercenary,
                    Some(weapon),
                    &totals,
                    auras,
                ))
            },
            active,
            active,
        )
    }))
}

/// The `values` with each of the two weapons `weapons`, given with the index of the other one.
fn with_each(
    [right, left]: &[Weapon; 2],
    values: impl Fn(&Weapon, usize) -> HeldWeapon,
) -> [HeldWeapon; 2] {
    [values(right, left.index), values(left, right.index)]
}

/// The values of a wearer with the weapon at `index` of its items, one of the two it holds:
/// `rating` and `damage` give its attack rating and its damages with the bonuses of its skills,
/// `ratings` are those that count for the first and `hits` those that count for the second.
fn held_weapon(
    index: usize,
    rating: impl Fn(&[(Source, StatTotals)]) -> AttackRating,
    damage: impl Fn(&[(Source, StatTotals)]) -> Vec<Damage>,
    ratings: &[(Source, StatTotals)],
    hits: &[(Source, StatTotals)],
) -> HeldWeapon {
    let without_skills = damage(&[]);
    let with_skills = HeldWeaponWithSkills {
        attack_rating: ValueWithSkills::changed(rating(ratings).detail),
        damage: Some(damage(hits)).filter(|damage| *damage != without_skills),
    };
    HeldWeapon {
        index,
        attack_rating: rating(&[]),
        damage: without_skills,
        with_skills: (with_skills != HeldWeaponWithSkills::default()).then_some(with_skills),
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::codec_tables::CodecTables;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::language::Language;
    use d2r_game_data::skills_and_classes::SkillsAndClasses;
    use d2r_save::character::Character;
    use d2r_save::item::{Item, Mode, QualityData};
    use d2r_test_tag::tag;

    use super::{
        AuraChoice, HeldWeapon, HeldWeaponWithSkills, character_two_weapons, mercenary_two_weapons,
        with_hands_exchanged,
    };
    use crate::placement::attributes::WeaponSet;
    use crate::statistics::Source;
    use crate::statistics::advanced::character_advanced_lines;
    use crate::statistics::damage::{Damage, DamageKind, DamagePart, character_damage};
    use crate::statistics::selected_skill::character_selected_skill;
    use crate::statistics::selected_skill::tests::hits_of;
    use crate::statistics::timed_skills::TimedSkillId;

    /// Identifiers of skills (`skills.txt`).
    const PENETRATE: i32 = 23;
    const LIGHTNING_MASTERY: i32 = 63;
    const BLADE_MASTERY: i32 = 127;
    const AXE_MASTERY: i32 = 128;
    const CLAW_MASTERY: i32 = 252;
    const WEAPON_BLOCK: i32 = 263;

    /// Classes (`Character.class_id`).
    const AMAZON: u8 = 0;
    const SORCERESS: u8 = 1;
    const BARBARIAN: u8 = 4;
    const ASSASSIN: u8 = 6;

    /// Identifiers of statistics (`itemstatcost.txt`), checked by their name.
    const STRENGTH: i32 = 0;
    const ATTACK_RATING: i32 = 19;
    const MAX_DAMAGE: i32 = 22;
    const POISON_MIN: i32 = 57;
    const POISON_MAX: i32 = 58;
    const POISON_LENGTH: i32 = 59;
    const LIGHTNING_MIN: i32 = 50;
    const LIGHTNING_MAX: i32 = 51;
    const COLD_MIN: i32 = 54;
    const COLD_MAX: i32 = 55;
    const LIGHTNING_SKILL_DAMAGE: i32 = 330;
    const COLD_SKILL_DAMAGE: i32 = 331;
    const LEVEL_REQUIREMENT: i32 = 92;
    const CAST_ON_STRIKING: i32 = 198;
    const NORMAL_DAMAGE: i32 = 111;

    #[tag(unit)]
    #[test]
    fn the_stats_of_the_tests_are_those_of_the_game() {
        let tables = CodecTables::game(GameKind::Warlock);
        for (id, name) in [
            (STRENGTH, "strength"),
            (ATTACK_RATING, "tohit"),
            (MAX_DAMAGE, "maxdamage"),
            (POISON_MIN, "poisonmindam"),
            (POISON_MAX, "poisonmaxdam"),
            (POISON_LENGTH, "poisonlength"),
            (LIGHTNING_MIN, "lightmindam"),
            (LIGHTNING_MAX, "lightmaxdam"),
            (COLD_MIN, "coldmindam"),
            (COLD_MAX, "coldmaxdam"),
            (LIGHTNING_SKILL_DAMAGE, "passive_ltng_mastery"),
            (COLD_SKILL_DAMAGE, "passive_cold_mastery"),
            (LEVEL_REQUIREMENT, "item_levelreq"),
            (CAST_ON_STRIKING, "item_skillonhit"),
            (NORMAL_DAMAGE, "item_normaldamage"),
        ] {
            assert_eq!(tables.stat_id(name), Some(id), "{name}");
        }
    }

    /// The reference barbarian Picsou, of level 75, strength 48 and dexterity 143 with his
    /// items.
    fn picsou() -> Character {
        let bytes = include_bytes!("../../../../testdata/saves/Picsou.d2s");
        d2r_save::character::read_d2s(bytes).expect("a reference save")
    }

    /// The two weapons of `character` with `weapon_set`.
    fn two_weapons(character: &Character, weapon_set: WeaponSet) -> Option<[HeldWeapon; 2]> {
        character_two_weapons(
            GameKind::Warlock,
            character,
            weapon_set,
            &AuraChoice::default(),
        )
    }

    /// The items of `character` with the hands of the weapon sets `exchanged`.
    fn exchanged(character: &Character, exchanged: [bool; 2]) -> Character {
        with_hands_exchanged(GameKind::Warlock, character, exchanged)
    }

    /// The slot of each item of `character`.
    fn slots(character: &Character) -> Vec<u8> {
        let items = character.items.iter();
        items.map(|item| item.body_location).collect()
    }

    #[tag(unit)]
    #[test]
    fn the_two_weapons_of_each_weapon_set_are_exchanged_apart() {
        let items = [4, 5, 11, 12, 1].map(|slot| match slot {
            1 => worn("cap", slot, &[]),
            _ => worn("hax", slot, &[]),
        });
        let barbarian = character(BARBARIAN, &[], items.into());
        for (sets, expected) in [
            ([false, false], [4, 5, 11, 12, 1]),
            ([true, false], [5, 4, 11, 12, 1]),
            ([false, true], [4, 5, 12, 11, 1]),
            ([true, true], [5, 4, 12, 11, 1]),
        ] {
            let once = exchanged(&barbarian, sets);
            assert_eq!(slots(&once), expected);
            assert_eq!(exchanged(&once, sets), barbarian);
        }
    }

    #[tag(unit)]
    #[test]
    fn a_wearer_without_two_weapons_it_can_use_exchanges_nothing() {
        for items in [
            vec![],
            vec![worn("hax", 4, &[])],
            vec![worn("hax", 5, &[])],
            vec![worn("hax", 4, &[]), worn("buc", 5, &[])],
            // a Colossus Blade asks for more strength than he has
            vec![worn("hax", 11, &[]), worn("7gd", 12, &[])],
        ] {
            let barbarian = Character {
                strength: 50,
                ..character(BARBARIAN, &[], items)
            };
            assert_eq!(exchanged(&barbarian, [true, true]), barbarian);
        }
    }

    /// The captures of Picsou with Shadowfang and Suicide Branch, which are those of its weapon set
    /// II here, then with the two weapons exchanged: life and mana stolen, then the attack rating and
    /// the damage of each weapon with Berserk 26. The game only shows the damage of the right hand.
    #[tag(integration)]
    #[test]
    fn the_captures_of_picsou_follow_the_exchange_of_his_two_weapons() {
        const BERSERK: i32 = 152;
        const STOLEN: [(i32, i32); 2] = [(60, 9), (62, 9)];
        let mut picsou = picsou();
        let shadowfang = worn(
            "2hs",
            11,
            &[&STOLEN[..], &[(17, 100), (18, 100), (54, 10), (55, 30)]].concat(),
        );
        picsou.items.retain(|item| item.body_location != 11);
        picsou.items.push(shadowfang);
        let (kind, set) = (GameKind::Warlock, WeaponSet::Second);
        let stolen = |character: &Character| {
            let lines = character_advanced_lines(kind, character, set, Language::En);
            let lines = lines
                .iter()
                .filter(|line| line.stat.ends_with("drainmindam"));
            lines.map(|line| line.value).collect::<Vec<_>>()
        };
        let berserk = |character: &Character| {
            let choice = AuraChoice::default();
            let hits = character_selected_skill(kind, character, set, &choice, BERSERK);
            let hits = hits_of(hits).expect("Berserk hits with a weapon");
            let hits = hits.weapons.into_iter();
            hits.map(|hit| {
                let rating = hit.attack_rating.expect("an attack rating").value;
                (rating, total(&hit.damage.expect("a damage")))
            })
            .collect::<Vec<_>>()
        };
        let (fang, branch) = ((6417, (127, 356)), (5566, (155, 316)));
        assert_eq!(stolen(&picsou), [9, 9]);
        assert_eq!(berserk(&picsou), [fang, branch]);
        let picsou = exchanged(&picsou, [false, true]);
        assert!(stolen(&picsou).is_empty());
        assert_eq!(berserk(&picsou), [branch, fang]);
    }

    /// The two weapons of `character` with the weapon set I.
    fn held(character: &Character) -> [HeldWeapon; 2] {
        two_weapons(character, WeaponSet::First).expect("a weapon in each hand")
    }

    /// Item of base `code` with `stats`, worn on the slot `slot`.
    fn worn(code: &str, slot: u8, stats: &[(i32, i32)]) -> Item {
        Item {
            code: code.to_owned(),
            stats: stats
                .iter()
                .map(|&(id, value)| ItemStat {
                    id,
                    layer: 0,
                    value,
                })
                .collect(),
            mode: Mode::Equipped,
            body_location: slot,
            ..Item::new(0)
        }
    }

    /// A character of class `class_id`, of level 90, strength 200 and dexterity 27, with one
    /// point in each of the skills `skills` of its class, wearing `items`.
    fn character(class_id: u8, skills: &[i32], items: Vec<Item>) -> Character {
        let ids = SkillsAndClasses::game(GameKind::Warlock).class_skill_ids(class_id);
        Character {
            class_id,
            level: 90,
            strength: 200,
            dexterity: 27,
            skills: std::array::from_fn(|index| u8::from(skills.contains(&ids[index]))),
            items,
            ..Character::default()
        }
    }

    /// The barbarian of act 5 in Hell that holds two swords (type 38, `1hs-Hell` of
    /// `hireling.txt`), of level 92, wearing `merc_items`. Without them: strength 222, dexterity
    /// 144, damage 73–77 and attack rating 2060 + 5 × (144 − 7) = 2745.
    fn hiring_a_barbarian(merc_items: Vec<Item>) -> Character {
        Character {
            has_mercenary: true,
            mercenary_type: Some(38),
            mercenary_experience: Some(110_609_912),
            merc_items,
            ..Character::default()
        }
    }

    /// The two weapons of the mercenary of `character`.
    fn held_by_the_mercenary(character: &Character) -> Option<[HeldWeapon; 2]> {
        let choice = AuraChoice::default();
        mercenary_two_weapons(GameKind::Warlock, character, WeaponSet::First, &choice)
    }

    /// The sum of `damages`, as the Character screen of the game shows it on one line. The
    /// parts of each damage add up to it.
    fn total(damages: &[Damage]) -> (i64, i64) {
        damages.iter().fold((0, 0), |(min, max), damage| {
            let parts = damage.detail.iter();
            let parts = parts.fold((0, 0), |(min, max), part| (min + part.min, max + part.max));
            assert_eq!(parts, (damage.min, damage.max), "{:?}", damage.kind);
            (min + damage.min, max + damage.max)
        })
    }

    /// A part of `source`.
    fn part(source: Source, min: i64, max: i64) -> DamagePart {
        DamagePart { source, min, max }
    }

    /// The part of the item at `index`.
    fn item(index: usize, min: i64, max: i64) -> DamagePart {
        part(Source::Item { index }, min, max)
    }

    /// A damage of `kind` from `min` to `max`, of parts `detail`.
    fn damage(kind: DamageKind, (min, max): (i64, i64), detail: Vec<DamagePart>) -> Damage {
        Damage {
            kind,
            min,
            max,
            frames: None,
            detail,
        }
    }

    /// The game shows two attack ratings, 1742 and 1742, and two damages, 541-632 and 136-202
    /// (capture of the user, weapon set I): Grief on the right hand, a Phase Blade with six Lem
    /// on the left hand. Blade Mastery at level 6 gives 40 + 5 × 8 = 80 % of attack rating.
    #[tag(integration)]
    #[test]
    fn the_attack_rating_of_each_sword_of_the_reference_barbarian_as_the_game_shows_it() {
        let shown = held(&picsou()).map(|weapon| {
            let with_skills = weapon.with_skills.expect("a mastery");
            let rating = with_skills.attack_rating.expect("a mastery");
            let last = rating.detail.last().expect("a mastery").clone();
            let ratings = (weapon.attack_rating.with_items, rating.value);
            (weapon.index, ratings, last.source, last.value)
        });
        let mastery = Source::Skill {
            skill_id: BLADE_MASTERY,
            level: 6,
        };
        assert_eq!(
            shown,
            [
                (69, (968, 1742), mastery.clone(), 774),
                (70, (968, 1742), mastery, 774)
            ]
        );
    }

    #[tag(integration)]
    #[test]
    fn the_damage_of_each_sword_of_the_reference_barbarian_as_the_game_shows_it() {
        let shown = held(&picsou()).map(|weapon| {
            let damage = weapon.with_skills.and_then(|values| values.damage);
            (
                total(&weapon.damage),
                total(&damage.expect("a damage with the mastery")),
            )
        });
        assert_eq!(shown, [((524, 613), (541, 632)), ((119, 183), (136, 202))]);
    }

    /// A Phase Blade does 31–35, raised by 48 % for the strength and by 28 + 5 × 5 = 53 % for
    /// Blade Mastery: 62.31 and 70.35. The 400 damage of Grief and the 5–30 fire damage of its
    /// Ral count for it alone, and no percent raises the 400.
    #[tag(integration)]
    #[test]
    fn the_details_of_the_damage_of_each_sword_of_the_reference_barbarian() {
        let mastery = Source::Skill {
            skill_id: BLADE_MASTERY,
            level: 6,
        };
        let physical = |index, added: i64| {
            damage(
                DamageKind::Physical,
                (62 + added, 70 + added),
                vec![
                    item(index, 31 + added, 35 + added),
                    // 14.88 and 16.8
                    part(Source::Strength, 15, 17),
                    part(mastery.clone(), 16, 18),
                ],
            )
        };
        // Infernostride; Raven Frost; a small charm; two charms, 21 per frame over 75 frames
        // and 86 over 150: 107 × 112 / 256 = 46.8, the parts 9.2 and 37.6
        let cold = || damage(DamageKind::Cold, (15, 45), vec![item(48, 15, 45)]);
        let lightning = || damage(DamageKind::Lightning, (1, 8), vec![item(27, 1, 8)]);
        let poison = || Damage {
            frames: Some(112),
            ..damage(
                DamageKind::Poison,
                (46, 46),
                vec![item(7, 9, 9), item(30, 37, 37)],
            )
        };
        let [grief, plain] = held(&picsou()).map(|weapon| {
            weapon
                .with_skills
                .and_then(|values| values.damage)
                .expect("a damage with the mastery")
        });
        assert_eq!(
            grief,
            [
                physical(69, 400),
                damage(
                    DamageKind::Fire,
                    (17, 63),
                    vec![item(69, 5, 30), item(50, 12, 33)]
                ),
                cold(),
                lightning(),
                poison(),
            ]
        );
        assert_eq!(
            plain,
            [
                physical(70, 0),
                damage(DamageKind::Fire, (12, 33), vec![item(50, 12, 33)]),
                cold(),
                lightning(),
                poison(),
            ]
        );
    }

    /// The weapon set II of Picsou holds two wands, Suicide Branch (8–18). He has no level in
    /// Mace Mastery, the mastery of the wands: 11.84 and 26.64 with his strength of 48. The game
    /// shows 968 and 85–158 for each one.
    #[tag(integration)]
    #[test]
    fn the_two_wands_of_the_reference_barbarian_have_no_mastery() {
        let weapons = two_weapons(&picsou(), WeaponSet::Second).expect("two weapons");
        let shown = weapons.map(|weapon| {
            assert_eq!(weapon.with_skills, None);
            let physical = (weapon.damage[0].min, weapon.damage[0].max);
            let rating = weapon.attack_rating.with_items;
            (weapon.index, rating, physical, total(&weapon.damage))
        });
        assert_eq!(
            shown,
            [
                (68, 968, (11, 26), (85, 158)),
                (67, 968, (11, 26), (85, 158))
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_character_without_a_weapon_it_can_use_in_each_hand_has_no_value_per_weapon() {
        let axe = |slot| worn("hax", slot, &[]);
        let beyond = |slot| worn("hax", slot, &[(LEVEL_REQUIREMENT, 95)]);
        for items in [
            vec![],
            vec![axe(4)],
            vec![axe(5)],
            vec![axe(4), worn("buc", 5, &[])],
            vec![axe(4), beyond(5)],
            vec![axe(11), axe(12)],
        ] {
            let barbarian = character(BARBARIAN, &[], items.clone());
            assert_eq!(two_weapons(&barbarian, WeaponSet::First), None, "{items:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_mercenary_without_a_weapon_it_can_use_in_each_hand_has_no_value_per_weapon() {
        assert_eq!(held_by_the_mercenary(&Character::default()), None);
        let sword = |slot| worn("ssd", slot, &[]);
        // beyond its level 92
        let beyond = |slot| worn("ssd", slot, &[(LEVEL_REQUIREMENT, 95)]);
        for items in [
            vec![],
            vec![sword(4)],
            vec![sword(5)],
            vec![sword(4), worn("buc", 5, &[])],
            vec![sword(4), beyond(5)],
        ] {
            let hiring = hiring_a_barbarian(items.clone());
            assert_eq!(held_by_the_mercenary(&hiring), None, "{items:?}");
        }
    }

    /// The attack rating and the damages of each weapon of `character`, without its skills.
    fn without_skills(character: &Character) -> [(i64, (i64, i64)); 2] {
        held(character).map(|weapon| (weapon.attack_rating.with_items, total(&weapon.damage)))
    }

    /// Deduced from `damagerelated` of `itemstatcost.txt`. The capture of Picsou shows it for
    /// the normal damage and for the fire damage alone.
    #[tag(unit)]
    #[test]
    fn the_stats_of_a_weapon_that_act_on_the_hits_count_for_it_alone_and_its_others_for_both() {
        // the left hand comes first in the save
        let items = vec![
            worn("ssd", 5, &[(ATTACK_RATING, 50), (STRENGTH, 100)]),
            worn("hax", 4, &[(ATTACK_RATING, 7), (MAX_DAMAGE, 5)]),
            worn("rin", 6, &[(ATTACK_RATING, 1000), (MAX_DAMAGE, 1)]),
        ];
        // 5 × (27 − 7) + 20 = 120; strength 300: × 400 %; Hand Axe: 3–6, Short Sword: 2–7
        assert_eq!(
            without_skills(&character(BARBARIAN, &[], items)),
            [(1127, (12, 48)), (1170, (8, 32))]
        );
    }

    /// Checked in the game on Anjali, an Assassin with a claw in each hand: the game shows 198–454
    /// and 201–463 for 178–377 and 181–386 of physical damage. The rest is the elemental damage
    /// of both claws, 20–77.
    #[tag(unit)]
    #[test]
    fn the_skill_damage_of_an_element_on_a_weapon_counts_for_both_weapons() {
        let claw = |slot, cold, lightning| {
            let percents = [
                (COLD_SKILL_DAMAGE, cold),
                (LIGHTNING_SKILL_DAMAGE, lightning),
            ];
            worn("ktr", slot, &percents)
        };
        let items = vec![
            claw(4, 12, 15),
            claw(5, 8, 14),
            worn("rin", 6, &[(COLD_MIN, 15), (COLD_MAX, 45)]),
            worn("amu", 2, &[(LIGHTNING_MIN, 1), (LIGHTNING_MAX, 6)]),
            worn("rin", 7, &[(LIGHTNING_MIN, 1), (LIGHTNING_MAX, 12)]),
        ];
        for weapon in held(&character(ASSASSIN, &[], items)) {
            assert_eq!(total(&weapon.damage[1..]), (20, 77));
            assert_eq!(
                weapon.damage[1..],
                [
                    // 15–45 × 120 %
                    damage(
                        DamageKind::Cold,
                        (18, 54),
                        vec![item(2, 15, 45), part(Source::Percent, 3, 9)]
                    ),
                    // 2–18 × 129 % = 2.58–23.22
                    damage(
                        DamageKind::Lightning,
                        (2, 23),
                        vec![item(3, 1, 6), item(4, 1, 12), part(Source::Percent, 0, 5)]
                    ),
                ]
            );
        }
    }

    /// The piece of set of base `code`, of identifier `row` in `setitems.txt`, worn on `slot`,
    /// with `stats` in its own set bonus.
    fn set_piece(code: &str, row: u16, slot: u8, stats: &[(i32, i32)]) -> Item {
        Item {
            quality: QualityData::Set { row },
            set_bonus_mask: 1,
            set_bonus_stats: vec![worn(code, slot, stats).stats],
            ..worn(code, slot, &[])
        }
    }

    #[tag(unit)]
    #[test]
    fn the_own_set_bonus_of_a_weapon_counts_for_it_alone() {
        // Cleglaw's Tooth and Cleglaw's Pincers: two pieces of the set make their own bonuses
        // active
        let items = vec![
            set_piece("lsd", 6, 4, &[(ATTACK_RATING, 10)]),
            worn("ssd", 5, &[]),
            set_piece("mgl", 8, 10, &[(ATTACK_RATING, 100)]),
        ];
        let barbarian = Character {
            dexterity: 47,
            ..character(BARBARIAN, &[], items)
        };
        let ratings = without_skills(&barbarian).map(|(rating, _)| rating);
        // 5 × (47 − 7) + 20
        assert_eq!(ratings, [220 + 110, 220 + 100]);
    }

    /// Bul-Kathos' Children: its whole set bonuses give +200 attack rating and 200 fire damage.
    #[tag(unit)]
    #[test]
    fn the_bonuses_of_a_whole_set_made_of_the_two_weapons_count_for_both() {
        let items = vec![set_piece("7gd", 115, 4, &[]), set_piece("7wd", 116, 5, &[])];
        let barbarian = Character {
            dexterity: 127,
            ..character(BARBARIAN, &[], items)
        };
        // 5 × (127 − 7) + 20 = 620; 25–65 (a sword of both hands in one) and 40–50, × 300 %
        assert_eq!(
            without_skills(&barbarian),
            [(820, (275, 395)), (820, (320, 350))]
        );
    }

    /// Deduced from the game, which keeps this damage beside a shield (`with_skills`).
    #[tag(unit)]
    #[test]
    fn a_two_handed_sword_beside_another_weapon_has_its_damage_in_one_hand() {
        // Two-Handed Sword: 2–9 in one hand, 8–17 in both; Hand Axe: 3–6; × 300 %
        let items = vec![worn("2hs", 4, &[]), worn("hax", 5, &[])];
        let damages = without_skills(&character(BARBARIAN, &[], items)).map(|(_, damage)| damage);
        assert_eq!(damages, [(6, 27), (9, 18)]);
    }

    /// Deduced from the game, which keeps this damage beside a shield he cannot use
    /// (`with_skills`).
    #[tag(unit)]
    #[test]
    fn a_two_handed_sword_beside_an_unusable_weapon_has_one_damage_in_one_hand() {
        // Two-Handed Sword: 2–9 in one hand, 8–17 in both, × 300 %
        let beyond = worn("hax", 5, &[(LEVEL_REQUIREMENT, 95)]);
        let barbarian = character(BARBARIAN, &[], vec![worn("2hs", 4, &[]), beyond]);
        assert_eq!(two_weapons(&barbarian, WeaponSet::First), None);
        let single = character_damage(GameKind::Warlock, &barbarian, WeaponSet::First);
        assert_eq!(single.as_deref().map(total), Some((6, 27)));
    }

    /// The attack rating and the total damage of a weapon with the skills.
    type WithSkills = (Option<i64>, Option<(i64, i64)>);

    /// The attack rating and the damages of each weapon of `character` that its skills change.
    fn with_skills(character: &Character) -> [Option<WithSkills>; 2] {
        held(character).map(|weapon| {
            weapon.with_skills.map(
                |HeldWeaponWithSkills {
                     attack_rating,
                     damage,
                 }| {
                    let rating = attack_rating.map(|rating| rating.value);
                    (rating, damage.map(|damage| total(&damage)))
                },
            )
        })
    }

    #[tag(unit)]
    #[test]
    fn a_mastery_counts_for_the_weapons_of_its_type() {
        let axe_and_sword = || vec![worn("hax", 4, &[]), worn("ssd", 5, &[])];
        // at level 1: +40 % of 120, +28 % of damage: 3–6 and 2–7 × 328 %
        let (axe, sword) = (
            Some((Some(168), Some((9, 19)))),
            Some((Some(168), Some((6, 22)))),
        );
        for (skills, expected) in [
            (&[][..], [None, None]),
            (&[AXE_MASTERY], [axe, None]),
            (&[AXE_MASTERY, BLADE_MASTERY], [axe, sword]),
        ] {
            let barbarian = character(BARBARIAN, skills, axe_and_sword());
            assert_eq!(with_skills(&barbarian), expected, "{skills:?}");
        }
    }

    /// Not checked in the game.
    #[tag(unit)]
    #[test]
    fn the_mastery_of_the_claws_counts_for_two_claws_and_the_block_gives_none_of_these_values() {
        let claws = || vec![worn("ktr", 4, &[]), worn("ktr", 5, &[])];
        let blocking = character(ASSASSIN, &[WEAPON_BLOCK], claws());
        assert_eq!(with_skills(&blocking), [None, None]);
        // 5 × (27 − 7) + 15 = 115, + 30 %; 75 % of the strength 200 and of the dexterity 27,
        // + 35 %: 4–7 × 305 %
        let claw = Some((Some(149), Some((12, 21))));
        let skilled = character(ASSASSIN, &[CLAW_MASTERY], claws());
        assert_eq!(with_skills(&skilled), [claw, claw]);
    }

    #[tag(unit)]
    #[test]
    fn a_passive_skill_that_asks_for_no_weapon_counts_for_both_weapons() {
        let axes = vec![worn("hax", 4, &[]), worn("hax", 5, &[])];
        // 5 × (27 − 7) + 5 = 105, + 35 %
        let axe = Some((Some(141), None));
        let amazon = character(AMAZON, &[PENETRATE], axes);
        assert_eq!(with_skills(&amazon), [axe, axe]);
    }

    /// Checked in the game with one weapon, on Ilda (`with_skills`).
    #[tag(unit)]
    #[test]
    fn an_elemental_mastery_counts_for_both_weapons() {
        let ring = worn("rin", 6, &[(LIGHTNING_MIN, 5), (LIGHTNING_MAX, 9)]);
        let items = vec![worn("dgr", 4, &[]), worn("dgr", 5, &[]), ring];
        for weapon in held(&character(SORCERESS, &[LIGHTNING_MASTERY], items)) {
            assert_eq!(total(&weapon.damage[1..]), (5, 9));
            let damage = weapon.with_skills.and_then(|values| values.damage);
            // + 50 %: 7.5–13.5
            assert_eq!(total(&damage.expect("a mastery")[1..]), (7, 13));
        }
    }

    #[tag(unit)]
    #[test]
    fn the_poison_damages_of_two_weapons_are_their_sum_over_their_average_length() {
        let poison = |code, slot, (min, max, length)| {
            let stats = [
                (POISON_MIN, min),
                (POISON_MAX, max),
                (POISON_LENGTH, length),
            ];
            worn(code, slot, &stats)
        };
        let items = vec![
            worn("hax", 4, &[]),
            worn("hax", 5, &[]),
            poison("rin", 6, (100, 200, 50)),
            poison("rin", 7, (100, 200, 101)),
        ];
        let of_the_mercenary = held_by_the_mercenary(&hiring_a_barbarian(items.clone()));
        let of_the_character = held(&character(BARBARIAN, &[], items));
        let [right, left] = of_the_character;
        assert_eq!(right.damage[1..], left.damage[1..]);
        for weapon in of_the_mercenary.expect("two weapons") {
            assert_eq!(weapon.damage[1..], right.damage[1..]);
        }
        // the average is 75.5, 75 in whole frames: 200 and 400 × 75 / 256 = 58.6 and 117.2;
        // the parts are 29.3 and 58.6
        assert_eq!(
            right.damage[1..],
            [Damage {
                frames: Some(75),
                ..damage(
                    DamageKind::Poison,
                    (58, 117),
                    vec![item(2, 29, 59), item(3, 29, 58),]
                )
            }]
        );
    }

    /// Deduced from the rule of the two weapons of a character, to check in the game.
    #[tag(unit)]
    #[test]
    fn each_sword_of_a_mercenary_has_its_own_attack_rating_and_damage_without_the_skills() {
        // the left hand comes first in the save: a Colossus Blade held in one hand, 25–65
        let left = worn("7gd", 5, &[(ATTACK_RATING, 50), (STRENGTH, 8)]);
        // Cryptic Sword: 5–77
        let right = worn("7ls", 4, &[(ATTACK_RATING, 7), (NORMAL_DAMAGE, 400)]);
        let cap = worn("cap", 1, &[(ATTACK_RATING, 1000)]);
        let swords = held_by_the_mercenary(&hiring_a_barbarian(vec![left, right, cap]));
        let shown = swords.expect("two swords").map(|weapon| {
            assert_eq!(weapon.with_skills, None);
            let rating = (weapon.attack_rating.base, weapon.attack_rating.with_items);
            (weapon.index, rating, total(&weapon.damage))
        });
        // strength 230: (73 + 5) and (77 + 77) × 330 %, then 400; (73 + 25) and (77 + 65) × 330 %
        assert_eq!(
            shown,
            [(1, (2745, 3752), (657, 908)), (0, (2745, 3795), (323, 468))]
        );
    }

    /// Checked in the game on a barbarian mercenary: Venom 15 of Treachery adds 305–325 to each
    /// weapon. The poison of 7 over 3 seconds of the War Sword then lasts 0.4 second, and leaves less
    /// than one point. So 264–316 becomes 562–634, and 274–451 becomes 579–776.
    #[tag(unit)]
    #[test]
    fn venom_of_the_armour_of_a_mercenary_counts_for_each_of_its_two_weapons() {
        const VENOM: i32 = 278;
        let poison = [(POISON_MIN, 24), (POISON_MAX, 24), (POISON_LENGTH, 75)];
        let lightning = [(LIGHTNING_MIN, 1), (LIGHTNING_MAX, 94)];
        let mut treachery = worn("uui", 3, &[(CAST_ON_STRIKING, 25)]);
        treachery.stats[0].layer = VENOM * 64 + 15;
        let hiring = hiring_a_barbarian(vec![
            worn("wsd", 4, &poison),
            worn("9cr", 5, &lightning),
            treachery,
        ]);
        let venom = TimedSkillId {
            skill_id: VENOM,
            of_an_item: true,
        };
        let choice = AuraChoice {
            mercenary_timed: [venom].into(),
            ..AuraChoice::default()
        };
        let set = WeaponSet::First;
        let weapons = mercenary_two_weapons(GameKind::Warlock, &hiring, set, &choice);
        let added = weapons.expect("two weapons").map(|weapon| {
            let damage = weapon.with_skills.and_then(|values| values.damage);
            let (min, max) = total(&weapon.damage);
            let with = total(&damage.expect("the poison of Venom"));
            (with.0 - min, with.1 - max)
        });
        assert_eq!(added, [(305 - 7, 325 - 7), (305, 325)]);
    }
}
