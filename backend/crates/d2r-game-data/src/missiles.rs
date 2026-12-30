//! Missiles of the game (`missiles.txt`): what a skill launches or leaves on the ground, with
//! its damage by level.

use std::collections::HashMap;

use crate::game_kind::GameKind;
use crate::per_kind::PerKind;
use crate::per_kind::excel;
use crate::skill_effects::{by_level, formula};
use crate::skill_formulas::{DamageByLevel, ElementalDamage};
use crate::txt_table::TxtTable;

/// Table of each kind of game, parsed on first use.
static GAME_TABLE: PerKind<Missiles> = PerKind::new(
    || Missiles::parse(excel!("expansion", "missiles")),
    || Missiles::parse(excel!("reign-of-the-warlock", "missiles")),
);

/// The missiles of a kind of game.
pub struct Missiles {
    /// The missiles by name (`Missile`), in lower case.
    by_name: HashMap<String, Missile>,
}

impl Missiles {
    /// Table of the kind of game `kind`, parsed on first use.
    pub fn game(kind: GameKind) -> &'static Missiles {
        GAME_TABLE.get(kind)
    }

    /// Parses the text of `missiles.txt`.
    pub fn parse(missiles: &str) -> Missiles {
        let table = TxtTable::parse(missiles);
        let by_name = (0..table.size())
            .map(|row| {
                let name = table.get(row, "Missile").to_ascii_lowercase();
                (name, Missile::read(&table, row))
            })
            .collect();
        Missiles { by_name }
    }

    /// The missile named `name` (`Missile`), whatever its case, `None` if unknown.
    pub fn missile(&self, name: &str) -> Option<&Missile> {
        self.by_name.get(&name.to_ascii_lowercase())
    }
}

/// A missile of `missiles.txt`.
#[derive(Debug, PartialEq, Eq)]
pub struct Missile {
    /// The minimum of its physical damage (`MinDamage`, `MinLevDam1` to `MinLevDam5`), in the
    /// unit of `HitShift` ([`ElementalDamage::hit_shift`]).
    pub physical_min: DamageByLevel,
    /// The maximum of its physical damage (`MaxDamage`, `MaxLevDam1` to `MaxLevDam5`), in the
    /// same unit.
    pub physical_max: DamageByLevel,
    /// Its elemental damage: `EMin`, `MinELev1` to `MinELev5`, `EMax`, `MaxELev1` to `MaxELev5`,
    /// `HitShift`, and the formula of the percentage that other skills add (`EDmgSymPerCalc`).
    pub elemental: ElementalDamage,
    /// The code of its element (`EType`), empty without one: `fire`, `cold`, `ltng`, `pois`,
    /// `mag`, and also `frze` and `burn`, which no skill of a class has.
    pub element: String,
    /// The length of its elemental damage (`ELen`, `ELevLen1` to `ELevLen3`), in frames.
    pub length: DamageByLevel,
    /// The formula of its range (`Range`), without the double quotes the table may put around
    /// it. Its parameters are those of the missile, not those of a skill.
    pub range: String,
    /// The share of the damage of the weapon that it adds (`SrcDamage`), in 128ths. A few
    /// missiles have -1.
    pub source_damage: i32,
    /// The name of the skill that gives its damage (`Skill`, a `skill` of `skills.txt`), empty
    /// without one. A few missiles have a damage of their own too.
    pub skill: String,
    /// Its parameters (`Param1` to `Param5`), 0 for an empty cell.
    pub params: Vec<i64>,
}

impl Missile {
    /// Reads row `row` of `missiles.txt`.
    fn read(table: &TxtTable, row: usize) -> Missile {
        Missile {
            physical_min: by_level(table, row, "MinDamage", "MinLevDam", [1, 2, 3, 4, 5]),
            physical_max: by_level(table, row, "MaxDamage", "MaxLevDam", [1, 2, 3, 4, 5]),
            elemental: ElementalDamage {
                min: by_level(table, row, "EMin", "MinELev", [1, 2, 3, 4, 5]),
                max: by_level(table, row, "EMax", "MaxELev", [1, 2, 3, 4, 5]),
                hit_shift: table.get_number(row, "HitShift"),
                synergy: formula(table, row, "EDmgSymPerCalc"),
            },
            element: table.get(row, "EType").to_owned(),
            // the third column counts from level 17 on, like the last three of a damage
            length: by_level(table, row, "ELen", "ELevLen", [1, 2, 3, 3, 3]),
            range: formula(table, row, "Range"),
            source_damage: table.get_int(row, "SrcDamage"),
            skill: table.get(row, "Skill").to_owned(),
            params: (1..=5)
                .map(|number| table.get_number(row, &format!("Param{number}")))
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use d2r_test_tag::tag;

    use super::{Missile, Missiles};
    use crate::game_kind::GameKind;
    use crate::per_kind::excel;
    use crate::skill_formulas::DamageByLevel;
    use crate::txt_table::TxtTable;

    #[tag(unit)]
    #[test]
    fn a_missile_is_found_by_its_name_whatever_its_case_and_an_unknown_name_gives_nothing() {
        let expansion = Missiles::game(GameKind::Expansion);
        assert!(expansion.missile("meteorfire").is_some());
        assert_eq!(
            expansion.missile("MeteorFire"),
            expansion.missile("meteorfire")
        );
        // the table itself has names with capitals
        let capitals = Missiles::parse("Missile\tEMin\nFireBall\t1\n");
        assert!(capitals.missile("fireball").is_some());
        assert_eq!(expansion.missile("no such missile"), None);
        assert_eq!(expansion.missile(""), None);
        // a missile of Reign of the Warlock only
        assert_eq!(expansion.missile("heraldbolt"), None);
        let warlock = Missiles::game(GameKind::Warlock);
        assert!(warlock.missile("heraldbolt").is_some());
    }

    /// The names of the columns `descmissile1` to `descmissile3` of `skilldesc`, each one once.
    fn described_missiles(skilldesc: &str) -> BTreeSet<String> {
        let table = TxtTable::parse(skilldesc);
        (0..table.size())
            .flat_map(|row| [1, 2, 3].map(|number| (row, format!("descmissile{number}"))))
            .map(|(row, column)| table.get(row, &column).to_owned())
            .filter(|name| !name.is_empty())
            .collect()
    }

    #[tag(unit)]
    #[test]
    fn every_missile_of_the_description_of_a_skill_is_a_missile_of_the_same_kind_of_game() {
        for (kind, skilldesc, count) in [
            (GameKind::Expansion, excel!("expansion", "skilldesc"), 17),
            (
                GameKind::Warlock,
                excel!("reign-of-the-warlock", "skilldesc"),
                24,
            ),
        ] {
            let names = described_missiles(skilldesc);
            assert_eq!(names.len(), count, "{kind:?}");
            for name in names {
                let missile = Missiles::game(kind).missile(&name);
                assert!(missile.is_some(), "{kind:?}: {name}");
            }
        }
    }

    /// The missile `name` of the kind of game `kind`.
    fn missile(kind: GameKind, name: &str) -> &'static Missile {
        Missiles::game(kind).missile(name).expect(name)
    }

    /// A damage or a length of the table: `first` at level 1, then what each bracket of levels adds.
    fn by_level(first: i64, steps: [i64; 5]) -> DamageByLevel {
        DamageByLevel { first, steps }
    }

    #[tag(unit)]
    #[test]
    fn the_elemental_damage_of_a_missile_is_read_with_its_five_brackets_and_its_shift() {
        let abyss = &missile(GameKind::Warlock, "abysscenter").elemental;
        assert_eq!(abyss.min, by_level(20, [3, 6, 9, 12, 15]));
        assert_eq!(abyss.max, by_level(40, [4, 8, 12, 16, 20]));
        assert_eq!(abyss.hit_shift, 8);
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let meteor = &missile(kind, "meteorfire").elemental;
            assert_eq!(meteor.min, by_level(15, [4, 5, 6, 6, 6]), "{kind:?}");
            assert_eq!(meteor.max, by_level(25, [4, 5, 6, 6, 6]), "{kind:?}");
            assert_eq!(meteor.hit_shift, 3, "{kind:?}");
            // an empty cell: the table is in 256ths already
            let spray = &missile(kind, "andarielspray").elemental;
            assert_eq!(spray.hit_shift, 0, "{kind:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_missile_without_a_damage_of_its_own_has_only_zeros() {
        // Blizzard and Fire Ball: the damage is elsewhere
        for name in ["blizzardcenter", "fireball"] {
            for kind in [GameKind::Expansion, GameKind::Warlock] {
                let missile = missile(kind, name);
                for damage in [
                    &missile.physical_min,
                    &missile.physical_max,
                    &missile.elemental.min,
                    &missile.elemental.max,
                ] {
                    assert_eq!(*damage, by_level(0, [0; 5]), "{kind:?} {name}");
                }
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn the_physical_damage_of_a_missile_is_read_with_its_five_brackets() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let mephisto = missile(kind, "mephisto");
            let steps = [8, 10, 12, 12, 12];
            assert_eq!(mephisto.physical_min, by_level(12, steps), "{kind:?}");
            assert_eq!(mephisto.physical_max, by_level(16, steps), "{kind:?}");
        }
        // each bracket has its own columns
        let table = Missiles::parse(
            "Missile\tMinDamage\tMinLevDam1\tMinLevDam2\tMinLevDam3\tMinLevDam4\tMinLevDam5\t\
             MaxDamage\tMaxLevDam1\tMaxLevDam2\tMaxLevDam3\tMaxLevDam4\tMaxLevDam5\n\
             bolt\t1\t1\t2\t3\t4\t5\t2\t6\t7\t8\t9\t10\n",
        );
        let bolt = table.missile("bolt").expect("bolt");
        assert_eq!(bolt.physical_min, by_level(1, [1, 2, 3, 4, 5]));
        assert_eq!(bolt.physical_max, by_level(2, [6, 7, 8, 9, 10]));
    }

    #[tag(unit)]
    #[test]
    fn the_third_length_of_an_elemental_damage_fills_the_last_three_brackets() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let ice = missile(kind, "royalstrikechaosice");
            assert_eq!(ice.length, by_level(100, [10, 15, 20, 20, 20]), "{kind:?}");
            let fire = missile(kind, "meteorfire");
            assert_eq!(fire.length, by_level(0, [0; 5]), "{kind:?}");
        }
        // the length does not grow
        let cloud = missile(GameKind::Warlock, "miasmaboltcloud");
        assert_eq!(cloud.length, by_level(50, [0; 5]));
    }

    /// `abysscenter` hits every 12 frames.
    #[tag(unit)]
    #[test]
    fn a_missile_has_five_parameters() {
        let abyss = missile(GameKind::Warlock, "abysscenter");
        assert_eq!(abyss.params, [12, 50, 7, 9, 5]);
        let fire = missile(GameKind::Expansion, "meteorfire");
        assert_eq!(fire.params, [0; 5]);
    }

    #[tag(unit)]
    #[test]
    fn a_missile_can_take_its_damage_from_a_skill_or_from_the_weapon() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            assert_eq!(missile(kind, "fireball").skill, "Fire Ball");
            assert_eq!(missile(kind, "meteorfire").skill, "");
            // 128 is the whole damage of the weapon
            assert_eq!(missile(kind, "spike1").source_damage, 128);
            assert_eq!(missile(kind, "meteorfire").source_damage, 0);
            assert_eq!(missile(kind, "furylightning").source_damage, -1);
        }
        // both a skill and a damage of its own
        let abyss = missile(GameKind::Warlock, "abyssexplode");
        assert_eq!(abyss.skill, "Abyss");
        assert_eq!(abyss.elemental.min, by_level(10, [3, 6, 9, 12, 15]));
        assert_eq!(abyss.elemental.max, by_level(15, [4, 8, 12, 16, 20]));
    }

    #[tag(unit)]
    #[test]
    fn a_missile_has_an_element_a_range_and_a_synergy_as_the_table_writes_them() {
        let wall = missile(GameKind::Expansion, "firewallmaker");
        assert_eq!(wall.range, "7 +  (lvl *  2)");
        assert_eq!(wall.element, "");
        assert_eq!(wall.elemental.synergy, "");
        let meteor = missile(GameKind::Expansion, "meteorfire");
        assert_eq!(meteor.range, "90");
        assert_eq!(meteor.element, "fire");
        assert_eq!(meteor.elemental.synergy, "skill('Inferno'.blvl)*3");
        // the table puts double quotes around some formulas
        let cloud = missile(GameKind::Warlock, "miasmaboltcloud");
        assert_eq!(
            cloud.range,
            "par4+min(((skill('Enhanced Entropy'.lvl)>0)?(skill('Enhanced Entropy'.lvl)*par5):0),100)"
        );
        assert_eq!(cloud.element, "mag");
        // a cell of the Expansion that only holds a space
        assert_eq!(missile(GameKind::Expansion, "icesparkle").element, "");
    }

    /// The synergies of a skill or of a missile do not raise such a minimum.
    #[tag(unit)]
    #[test]
    fn the_missiles_with_a_synergy_and_a_minimum_that_never_grows_have_one_point_of_lightning() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let missiles = Missiles::game(kind).by_name.iter();
            let mut names: Vec<&str> = missiles
                .filter(|(_, missile)| {
                    let damage = &missile.elemental;
                    !damage.synergy.is_empty() && damage.min.steps == [0; 5]
                })
                .map(|(name, missile)| {
                    assert_eq!(missile.element, "ltng", "{name}");
                    let damage = &missile.elemental;
                    assert_eq!((damage.min.first, damage.hit_shift), (1, 8), "{name}");
                    name.as_str()
                })
                .collect();
            names.sort_unstable();
            let expected = [
                "clawsofthunderbolt",
                "clawsofthundernova",
                "royalstrikechainlightning",
            ];
            assert_eq!(names, expected, "{kind:?}");
        }
    }

    /// `DmgSymPerCalc`, the percentage of the skills on the physical damage, is not read.
    #[tag(unit)]
    #[test]
    fn no_missile_of_the_game_has_a_synergy_on_its_physical_damage() {
        for text in [
            excel!("expansion", "missiles"),
            excel!("reign-of-the-warlock", "missiles"),
        ] {
            assert!(text.contains("\tDmgSymPerCalc\t"));
            let table = TxtTable::parse(text);
            assert!((0..table.size()).all(|row| table.get(row, "DmgSymPerCalc").is_empty()));
        }
    }
}
