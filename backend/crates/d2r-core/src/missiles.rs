//! Missiles of the game (`missiles.txt`): what a skill launches or leaves on the ground, with
//! its damage by level.

use std::collections::HashMap;

use d2r_save::txt_table::TxtTable;

use crate::game_mode::GameKind;
use crate::per_kind::{PerKind, excel};
use crate::skill_effects::{by_level, formula};
use crate::skill_formulas::{DamageByLevel, ElementalDamage};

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

/// The damage of a missile at a level, in 256ths of a point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MissileDamage {
    /// The minimum.
    pub min: i64,
    /// The maximum.
    pub max: i64,
}

impl MissileDamage {
    /// The same damage in whole points, rounded down.
    pub fn whole_points(self) -> MissileDamage {
        MissileDamage {
            min: self.min / 256,
            max: self.max / 256,
        }
    }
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

    /// The physical damage at `level`, without the damage of the weapon
    /// ([`Missile::source_damage`]): 0 for a missile without a damage of its own, `None`
    /// outside 64-bit integers.
    pub fn physical_damage(&self, level: i64) -> Option<MissileDamage> {
        let hit_shift = self.elemental.hit_shift;
        damage_at(&self.physical_min, &self.physical_max, hit_shift, level)
    }

    /// The length of the elemental damage at `level`, in frames, `None` outside 64-bit integers.
    pub fn elemental_length(&self, level: i64) -> Option<i64> {
        self.length.at(level)
    }

    /// The elemental damage at `level`, without the percentage of the skills
    /// ([`ElementalDamage::synergy`]): 0 for a missile without a damage of its own, `None`
    /// outside 64-bit integers.
    pub fn elemental_damage(&self, level: i64) -> Option<MissileDamage> {
        let ElementalDamage {
            min,
            max,
            hit_shift,
            ..
        } = &self.elemental;
        damage_at(min, max, *hit_shift, level)
    }
}

/// The damage from `min` to `max` at `level`, in units of 2 to the power of `hit_shift` 256ths
/// of a point.
fn damage_at(
    min: &DamageByLevel,
    max: &DamageByLevel,
    hit_shift: u32,
    level: i64,
) -> Option<MissileDamage> {
    Some(MissileDamage {
        min: min.in_256ths(hit_shift, level)?,
        max: max.in_256ths(hit_shift, level)?,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use d2r_save::txt_table::TxtTable;
    use d2r_test_tag::tag;

    use super::{Missile, MissileDamage, Missiles};
    use crate::game_mode::GameKind;
    use crate::per_kind::excel;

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

    /// The minimum and the maximum of a damage.
    fn bounds(damage: Option<MissileDamage>) -> (i64, i64) {
        let damage = damage.expect("a damage");
        (damage.min, damage.max)
    }

    /// A level, a damage in 256ths of a point, and the same damage in whole points.
    type AtLevel = (i64, (i64, i64), (i64, i64));

    /// The first and the last level of each bracket of levels.
    #[tag(unit)]
    #[test]
    fn the_elemental_damage_of_a_missile_grows_by_another_amount_in_each_bracket_of_levels() {
        // EMin 20 then 3, 6, 9, 12 and 15 per level, EMax 40 then 4, 8, 12, 16 and 20,
        // HitShift 8: whole points
        let abyss: [(i64, i64, i64); 10] = [
            (1, 20, 40),
            (2, 23, 44),
            (8, 41, 68),
            (9, 47, 76),
            (16, 89, 132),
            (17, 98, 144),
            (22, 143, 204),
            (23, 155, 220),
            (28, 215, 300),
            (29, 230, 320),
        ];
        let center = missile(GameKind::Warlock, "abysscenter");
        for (level, min, max) in abyss {
            let damage = center.elemental_damage(level);
            assert_eq!(bounds(damage), (min * 256, max * 256), "{level}");
            let points = damage.map(MissileDamage::whole_points);
            assert_eq!(bounds(points), (min, max), "{level}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_shift_of_a_missile_gives_its_damage_in_256ths_of_a_point() {
        // EMin 15 then 4, 5, 6, 6 and 6 per level, EMax 25 then the same, HitShift 3: 8 each
        let meteor: [AtLevel; 6] = [
            (1, (120, 200), (0, 0)),
            (8, (344, 424), (1, 1)),
            (16, (664, 744), (2, 2)),
            (22, (952, 1032), (3, 4)),
            (28, (1240, 1320), (4, 5)),
            (31, (1384, 1464), (5, 5)),
        ];
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let fire = missile(kind, "meteorfire");
            for (level, parts, points) in meteor {
                let damage = fire.elemental_damage(level);
                assert_eq!(bounds(damage), parts, "{kind:?} {level}");
                let whole = damage.map(MissileDamage::whole_points);
                assert_eq!(bounds(whole), points, "{kind:?} {level}");
            }
        }
        // without a shift, the table is in 256ths already: EMin 1024 and EMax 2048
        let table = Missiles::parse("Missile\tEMin\tEMax\nbolt\t1024\t2048\n");
        let bolt = table.missile("bolt").expect("bolt");
        assert_eq!(bounds(bolt.elemental_damage(1)), (1024, 2048));
    }

    #[tag(unit)]
    #[test]
    fn a_missile_without_a_damage_of_its_own_gives_zero() {
        // Blizzard and Fire Ball: the damage is elsewhere
        for name in ["blizzardcenter", "fireball"] {
            for kind in [GameKind::Expansion, GameKind::Warlock] {
                for level in [1, 8, 16, 22, 28, 40] {
                    let damage = missile(kind, name).elemental_damage(level);
                    assert_eq!(bounds(damage), (0, 0), "{kind:?} {name} {level}");
                }
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_damage_outside_64_bit_integers_is_not_given() {
        let damage = |shift: &str, min: &str, max: &str, level| {
            let table = Missiles::parse(&format!(
                "Missile\tHitShift\tEMin\tEMax\tMaxELev5\nbolt\t{shift}\t{min}\t{max}\t9\n"
            ));
            table.missile("bolt").expect("bolt").elemental_damage(level)
        };
        assert_eq!(bounds(damage("62", "1", "1", 1)), (1 << 62, 1 << 62));
        assert_eq!(damage("62", "2", "1", 1), None);
        assert_eq!(damage("62", "1", "2", 1), None);
        assert_eq!(damage("64", "1", "1", 1), None);
        assert_eq!(damage("8", "1", "1", i64::MAX), None);
    }

    #[tag(unit)]
    #[test]
    fn the_physical_damage_of_a_missile_grows_by_level_like_its_elemental_damage() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            // MinDamage 12 then 8, 10, 12, 12 and 12 per level, MaxDamage 16 then the same,
            // HitShift 8: whole points
            let mephisto = missile(kind, "mephisto");
            for (level, min, max) in [
                (1, 12, 16),
                (8, 68, 72),
                (9, 78, 82),
                (16, 148, 152),
                (17, 160, 164),
                (29, 304, 308),
            ] {
                let damage = mephisto.physical_damage(level);
                assert_eq!(bounds(damage), (min * 256, max * 256), "{kind:?} {level}");
            }
            // MinDamage 7, MaxDamage 15, 10 more per level, HitShift 6: 64 each
            let light = missile(kind, "diablight").physical_damage(2);
            assert_eq!(bounds(light), (17 * 64, 25 * 64), "{kind:?}");
            // 1792 and 2560 without a shift, 1280 per level: 7–10 points, then 5 more
            let spray = missile(kind, "andarielspray").physical_damage(2);
            assert_eq!(bounds(spray), (12 * 256, 15 * 256), "{kind:?}");
        }
        assert_eq!(
            bounds(missile(GameKind::Warlock, "abysscenter").physical_damage(20)),
            (0, 0)
        );
        // each bracket has its own columns
        let table = Missiles::parse(
            "Missile\tMinDamage\tMinLevDam1\tMinLevDam2\tMinLevDam3\tMinLevDam4\tMinLevDam5\t\
             MaxDamage\tMaxLevDam1\tMaxLevDam2\tMaxLevDam3\tMaxLevDam4\tMaxLevDam5\n\
             bolt\t1\t1\t2\t3\t4\t5\t2\t6\t7\t8\t9\t10\n",
        );
        // 1 + 7 × 1 + 8 × 2 + 6 × 3 + 6 × 4 + 5, 2 + 7 × 6 + 8 × 7 + 6 × 8 + 6 × 9 + 10
        let bolt = table.missile("bolt").expect("bolt").physical_damage(29);
        assert_eq!(bounds(bolt), (71, 212));
    }

    #[tag(unit)]
    #[test]
    fn the_length_of_an_elemental_damage_grows_by_three_brackets_of_levels() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            // ELen 100, then 10, 15 and 20 per level
            let ice = missile(kind, "royalstrikechaosice");
            let lengths = [1, 2, 8, 9, 16, 17, 22, 23, 28, 29, 40]
                .map(|level| ice.elemental_length(level).expect("a length"));
            assert_eq!(
                lengths,
                [100, 110, 170, 185, 290, 310, 410, 430, 530, 550, 770],
                "{kind:?}"
            );
            assert_eq!(missile(kind, "meteorfire").elemental_length(20), Some(0));
        }
        // the length does not grow
        let cloud = missile(GameKind::Warlock, "miasmaboltcloud");
        assert_eq!(cloud.elemental_length(1), Some(50));
        assert_eq!(cloud.elemental_length(30), Some(50));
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
        // EMin 10 then 3, 6, 9, 12 and 15 per level, EMax 15 then 4, 8, 12, 16 and 20
        for (level, min, max) in [
            (1, 10, 15),
            (8, 31, 43),
            (16, 79, 107),
            (22, 133, 179),
            (28, 205, 275),
            (31, 250, 335),
        ] {
            let damage = abyss.elemental_damage(level);
            assert_eq!(bounds(damage), (min * 256, max * 256), "{level}");
        }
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

    /// `DmgSymPerCalc`, the percentage of the skills on the physical damage, is not read.
    /// The synergies of a skill or of a missile do not raise such a minimum.
    #[tag(unit)]
    #[test]
    fn the_missiles_with_a_synergy_and_a_minimum_that_never_grows_have_one_point_of_lightning() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let missiles = Missiles::game(kind).by_name.iter();
            let mut names: Vec<&str> = missiles
                .filter(|(_, missile)| {
                    let damage = &missile.elemental;
                    !damage.synergy.is_empty()
                        && damage.min.first != 0
                        && damage.min.steps == [0; 5]
                })
                .map(|(name, missile)| {
                    assert_eq!(missile.element, "ltng", "{name}");
                    assert_eq!(bounds(missile.elemental_damage(1)).0, 256, "{name}");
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
