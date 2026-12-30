//! How a skill uses the weapons of its wearer to hit (`skills.txt`): the weapons it asks for, the
//! hand that holds them, the shape of its wearer, and its own damage.

use crate::skill_effects::{damage, formula};
use crate::skill_formulas::DamageByLevel;
use crate::txt_table::TxtTable;

/// How a skill uses the weapons, as the columns of the table give it.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct SkillUse {
    /// The weapon that it uses when its wearer holds two (`weapsel`).
    pub weapon: WeaponChoice,
    /// The types of weapons that it asks for (`itypea1` to `itypea3`, `etypea1`, `etypea2`), then
    /// those of the other hand (`itypeb1`…) for a skill that uses both weapons.
    pub weapon_types: [WeaponTypes; 2],
    /// Whether it asks for a ranged weapon (`range` = `rng`).
    pub ranged: bool,
    /// Whether it never works with bare hands (`requiresweapon`).
    pub needs_weapon: bool,
    /// The states of its wearer that it asks for (`State1` to `State3`): the shape of a Druid.
    pub states: Vec<String>,
    /// The formula of its attack rating (`ToHitCalc`), empty when `ToHit` and `LevToHit` give it.
    pub attack_rating_formula: String,
    /// The part of the damage of the weapon that it keeps, in 128ths (`SrcDam`), `None` when the
    /// table gives none.
    pub weapon_share: Option<u32>,
    /// Its own physical damage, besides that of the weapon.
    pub own_damage: OwnDamage,
}

/// The weapon that a skill uses when its wearer holds two (`weapsel`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WeaponChoice {
    /// Any of the two (an empty cell, or another number).
    #[default]
    Any,
    /// The one of the left hand (1).
    Left,
    /// Both, always (3).
    Both,
}

/// The types of weapons that a skill asks for (`itemtypes.txt`).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct WeaponTypes {
    /// The types allowed, empty for any.
    pub allowed: Vec<String>,
    /// The types refused among them.
    pub refused: Vec<String>,
}

/// The physical damage that a skill deals by itself, in the unit of
/// [`ElementalDamage::hit_shift`](crate::skill_formulas::ElementalDamage::hit_shift).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct OwnDamage {
    /// The minimum (`MinDam`, `MinLevDam1` to `MinLevDam5`).
    pub min: DamageByLevel,
    /// The maximum (`MaxDam`, `MaxLevDam1` to `MaxLevDam5`).
    pub max: DamageByLevel,
    /// The formula of the percentage that other skills add (`DmgSymPerCalc`), empty without one.
    pub synergy: String,
}

/// The types of weapons that bare hands stand for: any weapon, and any melee weapon.
const TYPES_OF_BARE_HANDS: [&str; 2] = ["weap", "mele"];

impl SkillUse {
    /// Whether the types that it asks for let a character without a weapon use it. Verified in the
    /// game: Attack (`weap`) and Berserk (`mele`) have their values with bare hands, Charged Strike
    /// (`spea`) has none.
    pub fn accepts_bare_hands(&self) -> bool {
        let allowed = &self.weapon_types[0].allowed;
        let stands_for = |asked: &String| TYPES_OF_BARE_HANDS.contains(&asked.as_str());
        allowed.is_empty() || allowed.iter().any(stands_for)
    }

    /// Reads row `row` of `skills.txt`.
    pub(crate) fn read(table: &TxtTable, row: usize) -> SkillUse {
        let filled = |columns: &[&str]| -> Vec<String> {
            let cells = columns.iter().map(|column| table.get(row, column));
            cells
                .filter(|cell| !cell.is_empty())
                .map(str::to_owned)
                .collect()
        };
        SkillUse {
            weapon: match table.get(row, "weapsel") {
                "1" => WeaponChoice::Left,
                "3" => WeaponChoice::Both,
                _ => WeaponChoice::Any,
            },
            weapon_types: [
                WeaponTypes {
                    allowed: filled(&["itypea1", "itypea2", "itypea3"]),
                    refused: filled(&["etypea1", "etypea2"]),
                },
                WeaponTypes {
                    allowed: filled(&["itypeb1", "itypeb2", "itypeb3"]),
                    refused: filled(&["etypeb1", "etypeb2"]),
                },
            ],
            ranged: table.get(row, "range") == "rng",
            needs_weapon: table.get(row, "requiresweapon") == "1",
            states: filled(&["State1", "State2", "State3"]),
            attack_rating_formula: formula(table, row, "ToHitCalc"),
            weapon_share: table.get(row, "SrcDam").parse().ok(),
            own_damage: OwnDamage {
                min: damage(table, row, "MinDam", "MinLevDam"),
                max: damage(table, row, "MaxDam", "MaxLevDam"),
                synergy: formula(table, row, "DmgSymPerCalc"),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{OwnDamage, SkillUse, WeaponChoice, WeaponTypes};
    use crate::game_kind::GameKind;
    use crate::skill_formulas::DamageByLevel;
    use crate::skills_and_classes::SkillsAndClasses;

    /// How the skill named `name` uses the weapons, the same in the kinds of game `kinds`.
    fn skill_use(kinds: &[GameKind], name: &str) -> &'static SkillUse {
        let of_a_kind = |kind| {
            let skills = SkillsAndClasses::game(kind);
            let id = skills.skill_named(name).expect(name).id;
            skills.skill_use(id).expect(name)
        };
        let first = of_a_kind(kinds[0]);
        for &kind in kinds {
            assert_eq!(of_a_kind(kind), first, "{name} {kind:?}");
        }
        first
    }

    const BOTH: [GameKind; 2] = [GameKind::Expansion, GameKind::Warlock];

    fn types(allowed: &[&str], refused: &[&str]) -> WeaponTypes {
        let owned = |types: &[&str]| types.iter().map(|&code| code.to_owned()).collect();
        WeaponTypes {
            allowed: owned(allowed),
            refused: owned(refused),
        }
    }

    #[tag(unit)]
    #[test]
    fn a_skill_asks_for_types_of_weapons_in_one_hand_or_in_both() {
        assert_eq!(
            *skill_use(&BOTH, "Attack"),
            SkillUse {
                weapon_types: [types(&["weap"], &["tpot"]), types(&[], &[])],
                weapon_share: Some(128),
                ..SkillUse::default()
            }
        );
        let frenzy = skill_use(&BOTH, "Frenzy");
        assert_eq!(frenzy.weapon, WeaponChoice::Both);
        assert_eq!(
            frenzy.weapon_types,
            [types(&["mele"], &[]), types(&["mele"], &[])]
        );
        // 1, the left hand
        let throw = skill_use(&BOTH, "Left Hand Throw");
        assert_eq!(throw.weapon, WeaponChoice::Left);
        assert_eq!(throw.weapon_share, None);
        // 2, one or both
        assert_eq!(skill_use(&BOTH, "Whirlwind").weapon, WeaponChoice::Any);
    }

    #[tag(unit)]
    #[test]
    fn a_skill_can_ask_for_a_ranged_weapon_for_any_weapon_or_for_a_shape() {
        let strafe = skill_use(&BOTH, "Strafe");
        assert_eq!((strafe.ranged, strafe.needs_weapon), (true, false));
        let zeal = skill_use(&BOTH, "Zeal");
        assert_eq!((zeal.ranged, zeal.needs_weapon), (false, false));
        assert!(zeal.states.is_empty());
        let cleave = skill_use(&[GameKind::Warlock], "Cleave");
        assert_eq!((cleave.ranged, cleave.needs_weapon), (false, true));
        assert_eq!(skill_use(&BOTH, "Hunger").states, ["wolf", "bear"]);
    }

    #[tag(unit)]
    #[test]
    fn a_skill_can_have_a_formula_of_attack_rating_a_share_of_the_weapon_and_its_own_damage() {
        let bash = skill_use(&BOTH, "Bash");
        assert_eq!(
            bash.attack_rating_formula,
            "15+lvl*5+skill('Concentrate'.blvl)*par7"
        );
        assert_eq!(bash.own_damage, OwnDamage::default());
        let multiple_shot = skill_use(&BOTH, "Multiple Shot");
        assert_eq!(multiple_shot.weapon_share, Some(96));
        assert_eq!(multiple_shot.attack_rating_formula, "");
        assert_eq!(
            skill_use(&BOTH, "Leap Attack").own_damage,
            OwnDamage {
                min: DamageByLevel {
                    first: 10,
                    steps: [4, 8, 12, 16, 20],
                },
                max: DamageByLevel {
                    first: 20,
                    steps: [8, 16, 24, 32, 40],
                },
                synergy: "skill('Leap'.blvl)*par8".to_owned(),
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn bare_hands_stand_for_any_weapon_and_any_melee_weapon() {
        let accepts = |name| skill_use(&BOTH, name).accepts_bare_hands();
        // `weap`, `mele`, then no type
        assert!(accepts("Attack"));
        assert!(accepts("Berserk"));
        assert!(accepts("Fire Bolt"));
        // a spear, a shield
        assert!(!accepts("Charged Strike"));
        assert!(!accepts("Smite"));
    }

    /// The columns with a number that no skill of the game fills together.
    #[tag(unit)]
    #[test]
    fn every_numbered_column_is_read() {
        let skills = SkillsAndClasses::parse(
            concat!(
                "skill\t*Id\titypea1\titypea2\titypea3\tetypea1\tetypea2\t",
                "itypeb1\titypeb2\titypeb3\tetypeb1\tetypeb2\tState1\tState2\tState3\n",
                "New\t1\ta1\ta2\ta3\tx1\tx2\tb1\tb2\tb3\ty1\ty2\ts1\ts2\ts3\n"
            ),
            "",
            "",
        );
        assert_eq!(
            skills.skill_use(1),
            Some(&SkillUse {
                weapon_types: [
                    types(&["a1", "a2", "a3"], &["x1", "x2"]),
                    types(&["b1", "b2", "b3"], &["y1", "y2"]),
                ],
                states: ["s1", "s2", "s3"].map(str::to_owned).to_vec(),
                ..SkillUse::default()
            })
        );
        assert_eq!(skills.skill_use(2), None);
    }
}
