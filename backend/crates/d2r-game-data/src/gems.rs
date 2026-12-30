//! Runes and gems of the game (`gems.txt`): the properties a rune or a gem gives to the item
//! whose socket it fills, which depend on the kind of that item.

use std::collections::HashMap;

use d2r_game_data::game_kind::GameKind;
use d2r_game_data::per_kind::PerKind;
use d2r_save::txt_table::TxtTable;

use crate::per_kind::excel;
use crate::properties::Property;

/// Table of each kind of game, parsed on first use.
static GAME_TABLE: PerKind<Gems> = PerKind::new(
    || Gems::parse(excel!("expansion", "gems")),
    || Gems::parse(excel!("reign-of-the-warlock", "gems")),
);

/// The kind of item whose socket a rune or a gem fills, which picks its columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Socketed {
    /// A weapon (`weaponMod1Code` to `weaponMod3Code`).
    InWeapon,
    /// A helm or a body armour (`helmMod1Code` to `helmMod3Code`).
    InArmor,
    /// A shield (`shieldMod1Code` to `shieldMod3Code`).
    InShield,
}

/// The properties of each rune and gem, by code.
pub struct Gems {
    /// Properties in a weapon, in an armour and in a shield, by code of the rune or gem.
    by_code: HashMap<String, [Vec<Property>; 3]>,
}

impl Gems {
    /// Table of the kind of game `kind`, parsed on first use.
    pub fn game(kind: GameKind) -> &'static Gems {
        GAME_TABLE.get(kind)
    }

    /// Parses the text of `gems.txt`.
    pub fn parse(gems: &str) -> Gems {
        let table = TxtTable::parse(gems);
        let by_code = (0..table.size())
            .map(|row| {
                let properties = |kind: &str| -> Vec<Property> {
                    (1..=3)
                        .map(|n| format!("{kind}Mod{n}"))
                        .filter(|column| !table.get(row, &format!("{column}Code")).is_empty())
                        .map(|column| Property {
                            code: table.get(row, &format!("{column}Code")).to_owned(),
                            param: table.get_int(row, &format!("{column}Param")),
                            value: table.get_int(row, &format!("{column}Min")),
                            max: table.get_int(row, &format!("{column}Max")),
                        })
                        .collect()
                };
                let code = table.get(row, "code").to_owned();
                (
                    code,
                    [
                        properties("weapon"),
                        properties("helm"),
                        properties("shield"),
                    ],
                )
            })
            .collect();
        Gems { by_code }
    }

    /// The properties the rune or gem of code `code` gives `socketed` in such an item; none
    /// for another code.
    pub fn properties(&self, code: &str, socketed: Socketed) -> &[Property] {
        self.by_code
            .get(code)
            .map_or(&[], |properties| &properties[socketed as usize])
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_test_tag::tag;

    use super::Gems;
    use super::Socketed::{InArmor, InShield, InWeapon};
    use crate::properties::Property;

    /// Property `code` of parameter `param` and of value `value`.
    fn property(code: &str, param: i32, value: i32) -> Property {
        Property {
            code: code.to_owned(),
            param,
            value,
            max: value,
        }
    }

    #[tag(unit)]
    #[test]
    fn a_gem_gives_the_properties_of_the_kind_of_its_item() {
        let gems = Gems::parse(
            "name\tcode\tweaponMod1Code\tweaponMod1Param\tweaponMod1Min\tweaponMod1Max\t\
             weaponMod2Code\tweaponMod2Param\tweaponMod2Min\tweaponMod2Max\t\
             helmMod1Code\thelmMod1Param\thelmMod1Min\thelmMod1Max\t\
             shieldMod3Code\tshieldMod3Param\tshieldMod3Min\tshieldMod3Max\n\
             Rune\tr99\tstr\t\t10\t12\tdex/lvl\t4\t0\t0\tdex\t\t7\t7\tall-stats\t\t3\t3\n",
        );
        assert_eq!(
            gems.properties("r99", InWeapon),
            [
                Property {
                    max: 12,
                    ..property("str", 0, 10)
                },
                property("dex/lvl", 4, 0)
            ]
        );
        assert_eq!(gems.properties("r99", InArmor), [property("dex", 0, 7)]);
        assert_eq!(
            gems.properties("r99", InShield),
            [property("all-stats", 0, 3)]
        );
        assert_eq!(gems.properties("r98", InWeapon), []);
    }

    #[tag(unit)]
    #[test]
    fn fal_and_ko_give_strength_and_dexterity_in_every_item() {
        let game = Gems::game(GameKind::Warlock);
        for socketed in [InWeapon, InArmor, InShield] {
            assert_eq!(game.properties("r19", socketed), [property("str", 0, 10)]);
            assert_eq!(game.properties("r18", socketed), [property("dex", 0, 10)]);
        }
        // a perfect topaz: magic find, gold found, lightning damage or resistance
        assert_eq!(game.properties("gpy", InArmor), [property("mag%", 0, 24)]);
    }

    #[tag(unit)]
    #[test]
    fn a_property_keeps_the_maximum_of_its_row() {
        // Ral in a weapon: 5 to 30 fire damage
        assert_eq!(
            Gems::game(GameKind::Warlock).properties("r08", InWeapon),
            [Property {
                max: 30,
                ..property("dmg-fire", 0, 5)
            }]
        );
    }

    #[tag(unit)]
    #[test]
    fn each_kind_of_game_has_its_own_gems() {
        let properties = |kind| Gems::game(kind).properties("gpy", InShield).to_vec();
        assert!(!properties(GameKind::Warlock).is_empty());
        assert_eq!(
            properties(GameKind::Expansion),
            properties(GameKind::Warlock)
        );
    }
}
