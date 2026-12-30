//! Base part of the reference description of a unique or a set item: what the game tables alone
//! say of it, without an item of a save. Its names, its size, its requirements, the defense,
//! the damage and the durability of its base. The property lines are not built here.

use d2r_game_data::codec_tables::{Category, ItemBase, Tier, ethereal_value};
use d2r_game_data::item_stat::ItemStat;
use d2r_game_data::language::Language;
use d2r_game_data::properties::Property;
use d2r_game_data::uniques_and_sets::{SetItemDef, UniquesAndSets};
use d2r_save::item::Quality;
use serde::Serialize;
use thiserror::Error;

use super::described_item::{RequiredClass, quality};
use super::item_describer::ItemDescriber;
use super::required_attributes::{ITEM_REQ_PERCENT, RequiredAttributes};
use super::required_level::complete_level;
use super::text_format::plain;
use crate::scan_labels::category_label;

/// Base part of a unique or a set item described from the tables. A field of the name of one of
/// `DescribedItem` has its meaning and its values.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceBase {
    /// Key of the item: `unique:<id>` or `set:<id>`, as in the catalogue of the collection.
    pub key: String,
    /// Name of the item.
    pub name: String,
    /// Name of its base.
    pub base_name: String,
    /// Code of its base.
    pub code: String,
    /// Category of its base.
    pub category: Category,
    /// Label of the category.
    pub category_label: &'static str,
    /// Key of the quality: `unique` or `set`.
    pub quality: &'static str,
    /// Label of the quality.
    pub quality_label: &'static str,
    /// Tier of its base.
    pub tier: Option<Tier>,
    /// Identifier of a unique in `uniqueitems.txt`.
    pub unique_id: Option<i32>,
    /// Identifier of a set item in `setitems.txt`.
    pub set_item_id: Option<i32>,
    /// Set of a set item (index in `sets.txt`).
    pub set_key: Option<String>,
    /// Width in the inventory, that of the base.
    pub inv_width: u32,
    /// Height in the inventory, that of the base.
    pub inv_height: u32,
    /// Class the type of its base is restricted to, `None` for every class.
    pub required_class: Option<RequiredClass>,
    /// Required level, `None` without requirement.
    pub level_req: Option<i32>,
    /// Required strength, `None` without requirement.
    pub strength_req: Option<i32>,
    /// Required dexterity, `None` without requirement.
    pub dexterity_req: Option<i32>,
    /// Defense of the base, that of an ethereal item when it is always ethereal, without the
    /// other properties of the item; `None` for a base without defense.
    pub defense: Option<BaseRange>,
    /// Damage of a weapon held in one hand, under the same rule as the defense; `None` when it has none.
    pub one_hand_damage: Option<BaseRange>,
    /// Damage of a weapon held in both hands, under the same rule as the defense; `None` when it has none.
    pub two_hand_damage: Option<BaseRange>,
    /// Damage of a thrown weapon, under the same rule.
    pub throw_damage: Option<BaseRange>,
    /// Maximum durability of the base, `None` when it is 0 or absent.
    pub max_durability: Option<u32>,
}

/// The two ends of a value of a base.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct BaseRange {
    /// Lowest value.
    pub min: u32,
    /// Highest value.
    pub max: u32,
}

impl BaseRange {
    fn of((min, max): (u32, u32)) -> BaseRange {
        BaseRange { min, max }
    }
}

/// Why an item cannot be described from the tables.
#[derive(Debug, PartialEq, Eq, Error)]
pub enum ReferenceBaseError {
    /// The key names no unique nor set item of the tables.
    #[error("no unique nor set item has the key {key}")]
    UnknownItem {
        /// The key asked.
        key: String,
    },
    /// The tables have the item, not its base.
    #[error("the base {code:?} of the item {key} is unknown")]
    UnknownBase {
        /// The key asked.
        key: String,
        /// Code of the base in the row of the item, empty for a row the game does not use.
        code: String,
    },
}

/// What the row of a unique or of a set item gives to its base part.
pub(super) struct Row<'a> {
    name_key: &'a str,
    code: &'a str,
    level_req: i32,
    pub(super) properties: &'a [Property],
    quality: Quality,
    unique_id: Option<i32>,
    /// The row itself of a set item.
    pub(super) set_item: Option<&'a SetItemDef>,
}

impl<'a> Row<'a> {
    /// The row of key `key` (`unique:<id>`, `set:<id>`), none for another key, for an identifier
    /// not written as the catalogue writes it (`+7`, `07`) or for an unknown one.
    fn of_key(tables: &'a UniquesAndSets, key: &str) -> Option<Row<'a>> {
        let (kind, id) = key.split_once(':')?;
        let id = id
            .parse()
            .ok()
            .filter(|known: &u16| known.to_string() == id)?;
        match kind {
            "unique" => tables.unique(id).map(|unique| Row {
                name_key: &unique.name_key,
                code: &unique.code,
                level_req: unique.level_req,
                properties: &unique.properties,
                quality: Quality::Unique,
                unique_id: Some(unique.id),
                set_item: None,
            }),
            "set" => tables.set_item(id).map(|item| Row {
                name_key: &item.name_key,
                code: &item.code,
                level_req: item.level_req,
                properties: &item.properties,
                quality: Quality::Set,
                unique_id: None,
                set_item: Some(item),
            }),
            _ => None,
        }
    }
}

impl<'a> ItemDescriber<'a> {
    /// Base part of the unique or set item of key `key` (`unique:<id>`, `set:<id>`), in
    /// `language`. An item the collection does not count has one too.
    ///
    /// Its values are those of a new item, not ethereal and with nothing in its sockets. Its
    /// required level leaves out a skill picked at random and the property `levelreq`, which no
    /// unique nor set item has.
    ///
    /// # Errors
    ///
    /// [`ReferenceBaseError`] if the tables of this describer know no such item, or not its base.
    pub fn reference_base(
        &self,
        key: &str,
        language: Language,
    ) -> Result<ReferenceBase, ReferenceBaseError> {
        let (row, base) = self.row_and_base(key)?;
        Ok(self.base_part(key, &row, base, false, language))
    }

    /// The row of the unique or set item of key `key`, and its base.
    pub(super) fn row_and_base(
        &self,
        key: &str,
    ) -> Result<(Row<'a>, &'a ItemBase), ReferenceBaseError> {
        let row = Row::of_key(self.uniques_and_sets, key).ok_or_else(|| {
            ReferenceBaseError::UnknownItem {
                key: key.to_owned(),
            }
        })?;
        let base = self
            .codec
            .item(row.code)
            .ok_or_else(|| ReferenceBaseError::UnknownBase {
                key: key.to_owned(),
                code: row.code.to_owned(),
            })?;
        Ok((row, base))
    }

    /// Base part of the item of key `key`, of row `row` and of base `base`, with the
    /// requirements, the defense and the damage of an ethereal item when it is `ethereal`.
    pub(super) fn base_part(
        &self,
        key: &str,
        row: &Row,
        base: &ItemBase,
        ethereal: bool,
        language: Language,
    ) -> ReferenceBase {
        let RequiredAttributes {
            strength: strength_req,
            dexterity: dexterity_req,
        } = RequiredAttributes::of_base(
            base,
            self.fixed_requirement_percent(row.properties),
            ethereal,
            &[],
        );
        let (quality, quality_label) = quality(row.quality, false, language);
        // the ends of a property do not change its stats nor their layers
        let stats: Vec<ItemStat> = row
            .properties
            .iter()
            .flat_map(|property| self.properties.stats(self.codec, property))
            .collect();
        let range = |(min, max)| {
            BaseRange::of(if ethereal {
                (ethereal_value(min), ethereal_value(max))
            } else {
                (min, max)
            })
        };
        // the tables also give a damage to the shields and to the boots: it is not shown
        let weapon_damage = |damage: Option<(u32, u32)>| {
            damage
                .filter(|&damage| base.category == Category::Weapon && damage != (0, 0))
                .map(range)
        };
        ReferenceBase {
            key: key.to_owned(),
            name: plain(self.text(row.name_key, language)),
            base_name: plain(self.text(&base.name_key, language)),
            code: base.code.clone(),
            category: base.category,
            category_label: category_label(base.category, language),
            quality,
            quality_label,
            tier: base.tier,
            unique_id: row.unique_id,
            set_item_id: row.set_item.map(|item| item.id),
            set_key: row.set_item.map(|item| item.set_key.clone()),
            inv_width: base.inv_width,
            inv_height: base.inv_height,
            required_class: self.required_class(base, language),
            level_req: complete_level(
                row.level_req,
                base.level_req,
                self.skill_level(stats.iter()),
                0,
            ),
            strength_req,
            dexterity_req,
            defense: base.defense.map(range),
            one_hand_damage: weapon_damage(Some(base.one_hand_damage)),
            two_hand_damage: weapon_damage(Some(base.two_hand_damage)),
            throw_damage: weapon_damage(base.throw_damage),
            max_durability: base.durability.filter(|&durability| durability > 0),
        }
    }

    /// Requirement percent (`item_req_percent`) that `properties` give to every item. A property
    /// with a range is left out: its value is only known on an item.
    fn fixed_requirement_percent(&self, properties: &[Property]) -> i32 {
        properties
            .iter()
            .filter(|property| property.value == property.max)
            .flat_map(|property| self.properties.stats(self.codec, property))
            .filter(|stat| stat.id == ITEM_REQ_PERCENT)
            .map(|stat| stat.value)
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::codec_tables::{Category, Tier};
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language::{self, En, Fr};
    use d2r_game_data::skills_and_classes::SkillsAndClasses;
    use d2r_game_data::uniques_and_sets::UniquesAndSets;
    use d2r_test_tag::tag;

    use super::{BaseRange, ReferenceBase, ReferenceBaseError};
    use crate::describe::described_item::RequiredClass;
    use crate::describe::item_describer::ItemDescriber;

    /// The base part of the item of key `key` in the tables of `kind`, in `language`.
    fn base_in(kind: GameKind, key: &str, language: Language) -> ReferenceBase {
        ItemDescriber::game(kind)
            .reference_base(key, language)
            .expect("an item of the tables")
    }

    /// The base part of the item of key `key` in Reign of the Warlock, in English.
    fn base(key: &str) -> ReferenceBase {
        base_in(GameKind::Warlock, key, En)
    }

    fn range(min: u32, max: u32) -> Option<BaseRange> {
        Some(BaseRange { min, max })
    }

    #[tag(unit)]
    #[test]
    fn a_unique_body_armour_has_the_names_the_sizes_and_the_defense_range_of_its_base() {
        let english = ReferenceBase {
            key: "unique:217".to_owned(),
            name: "Skullder's Ire".to_owned(),
            base_name: "Russet Armor".to_owned(),
            code: "xpl".to_owned(),
            category: Category::BodyArmor,
            category_label: "Body armor",
            quality: "unique",
            quality_label: "Unique",
            tier: Some(Tier::Exceptional),
            unique_id: Some(217),
            set_item_id: None,
            set_key: None,
            inv_width: 2,
            inv_height: 3,
            required_class: None,
            level_req: Some(42),
            strength_req: Some(97),
            dexterity_req: None,
            defense: range(225, 243),
            one_hand_damage: None,
            two_hand_damage: None,
            throw_damage: None,
            max_durability: Some(30),
        };
        let french = ReferenceBase {
            name: "Courroux de Skullder".to_owned(),
            base_name: "Armure rousse".to_owned(),
            category_label: "Armures de corps",
            ..english.clone()
        };
        for kind in GameKind::ALL {
            assert_eq!(base_in(kind, "unique:217", En), english, "{kind:?}");
            assert_eq!(base_in(kind, "unique:217", Fr), french, "{kind:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_weapon_has_the_damage_of_its_base_in_one_hand_and_in_both_hands() {
        // The Grandfather, a Colossus Blade: a two-handed sword a barbarian holds in one hand
        let grandfather = base("unique:261");
        assert_eq!(grandfather.one_hand_damage, range(25, 65));
        assert_eq!(grandfather.two_hand_damage, range(58, 115));
        assert_eq!(grandfather.throw_damage, None);
        // Steeldriver, a Great Maul, only held in both hands
        let steeldriver = base("unique:24");
        assert_eq!(steeldriver.one_hand_damage, None);
        assert_eq!(steeldriver.two_hand_damage, range(38, 58));
        // Griswold's Redemption, a Caduceus, only held in one hand
        let redemption = base("set:83");
        assert_eq!(redemption.one_hand_damage, range(37, 43));
        assert_eq!(redemption.two_hand_damage, None);
    }

    #[tag(unit)]
    #[test]
    fn a_thrown_weapon_has_the_damage_of_its_base_when_thrown() {
        // Titan's Revenge, a Ceremonial Javelin
        let titan = base("unique:281");
        assert_eq!(titan.one_hand_damage, range(18, 35));
        assert_eq!(titan.two_hand_damage, None);
        assert_eq!(titan.throw_damage, range(18, 54));
    }

    #[tag(unit)]
    #[test]
    fn an_ethereal_armour_has_half_more_defense_than_its_base() {
        // no armour of the game is always ethereal: Skullder's Ire (225 to 243), as if it were
        let describer = ItemDescriber::game(GameKind::Warlock);
        let (row, base) = describer.row_and_base("unique:217").expect("its row");
        let ethereal = describer.base_part("unique:217", &row, base, true, En);
        assert_eq!(ethereal.defense, range(337, 364));
    }

    #[tag(unit)]
    #[test]
    fn the_skills_of_the_item_raise_its_required_level() {
        for kind in GameKind::ALL {
            let level = |key| base_in(kind, key, En).level_req;
            // Rusthandle (17): Vengeance (18). Stormeye (23): Fist of the Heavens (30)
            assert_eq!(level("unique:16"), Some(18), "{kind:?}");
            assert_eq!(level("unique:17"), Some(30), "{kind:?}");
            // Ormus' Robes (75): a skill picked at random, not known
            assert_eq!(level("unique:358"), Some(75), "{kind:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_shield_and_boots_show_no_damage_though_the_tables_give_one() {
        // Lance Guard, a Barbed Shield (18 to 35), and Gore Rider, War Boots (39 to 80)
        for (key, defense) in [("unique:231", range(58, 78)), ("unique:241", range(43, 53))] {
            let armour = base(key);
            assert_eq!(armour.one_hand_damage, None, "{key}");
            assert_eq!(armour.two_hand_damage, None, "{key}");
            assert_eq!(armour.throw_damage, None, "{key}");
            assert_eq!(armour.defense, defense, "{key}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_maximum_durability_is_that_of_the_base_none_when_it_is_0_or_absent() {
        // Skystrike, an Edge Bow: `nodurability`, but a number that the saves hold too
        assert_eq!(base("unique:188").max_durability, Some(20));
        // Titan's Revenge, a Ceremonial Javelin
        assert_eq!(base("unique:281").max_durability, Some(6));
        // Lightsabre, a Phase Blade: 0
        assert_eq!(base("unique:259").max_durability, None);
        // The Stone of Jordan: a ring has no such column
        assert_eq!(base("unique:122").max_durability, None);
    }

    #[tag(unit)]
    #[test]
    fn a_jewel_of_the_body_has_neither_defense_nor_damage_nor_requirement_of_attributes() {
        let jordan = base("unique:122");
        assert_eq!(jordan.category, Category::Ring);
        assert_eq!(jordan.tier, None);
        assert_eq!(jordan.defense, None);
        assert_eq!(jordan.one_hand_damage, None);
        assert_eq!((jordan.strength_req, jordan.dexterity_req), (None, None));
        assert_eq!(jordan.level_req, Some(29));
    }

    #[tag(unit)]
    #[test]
    fn a_fixed_requirement_percent_of_the_item_changes_its_strength_and_its_dexterity() {
        // The Reaper's Toll, a Thresher (152 strength, 118 dexterity): -25%
        let toll = base("unique:326");
        assert_eq!(
            (toll.strength_req, toll.dexterity_req),
            (Some(114), Some(89))
        );
        // Rockfleece, a Field Plate (55): -10%, the 5.5 points truncated to 5
        assert_eq!(base("unique:89").strength_req, Some(50));
        // Humongous, a Giant Axe (70): +20%
        assert_eq!(base("unique:9").strength_req, Some(84));
        // Tyrael's Might, a Sacred Armor (232): -100%
        assert_eq!(base("unique:311").strength_req, None);
        // Trang-Oul's Scales, a Chaos Armor (140): -40%
        assert_eq!(base("set:86").strength_req, Some(84));
    }

    #[tag(unit)]
    #[test]
    fn a_requirement_percent_in_a_range_leaves_the_requirement_of_the_base() {
        // no row of the game has one: a table of one unique, on a Field Plate (55 strength)
        let uniques_and_sets = UniquesAndSets::parse(
            "index\t*ID\tcode\tprop1\tmin1\tmax1\nRanged\t1\tfld\tease\t-30\t-20\n",
            "",
            "",
            SkillsAndClasses::game(GameKind::Warlock),
        );
        let describer = ItemDescriber {
            uniques_and_sets: &uniques_and_sets,
            ..ItemDescriber::game(GameKind::Warlock)
        };
        let ranged = describer.reference_base("unique:1", En).expect("its row");
        assert_eq!(ranged.strength_req, Some(55));
    }

    #[tag(unit)]
    #[test]
    fn a_class_item_names_its_class_in_the_language_asked() {
        // Titan's Revenge, a Ceremonial Javelin of the Amazons
        for (language, name) in [(En, "Amazon"), (Fr, "Amazone")] {
            assert_eq!(
                base_in(GameKind::Warlock, "unique:281", language).required_class,
                Some(RequiredClass {
                    id: 0,
                    name: name.to_owned()
                })
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_set_item_has_its_set_and_the_level_of_its_base_when_it_is_the_highest() {
        let charge = base("set:115");
        assert_eq!(charge.key, "set:115");
        assert_eq!(charge.name, "Bul-Kathos' Sacred Charge");
        assert_eq!(charge.base_name, "Colossus Blade");
        assert_eq!((charge.quality, charge.quality_label), ("set", "Set"));
        assert_eq!(charge.unique_id, None);
        assert_eq!(charge.set_item_id, Some(115));
        assert_eq!(charge.set_key.as_deref(), Some("Bul-Kathos' Children"));
        // 61 in its row, 63 for its base
        assert_eq!(charge.level_req, Some(63));
    }

    #[tag(unit)]
    #[test]
    fn the_requirements_are_those_of_the_tables_of_the_kind_of_game() {
        // The Atlantean, an Ancient Sword (127 / 88): -20% in Reign of the Warlock only
        let requirements = |kind| {
            let sword = base_in(kind, "unique:161", En);
            (sword.level_req, sword.strength_req, sword.dexterity_req)
        };
        assert_eq!(
            requirements(GameKind::Expansion),
            (Some(42), Some(127), Some(88))
        );
        assert_eq!(
            requirements(GameKind::Warlock),
            (Some(35), Some(102), Some(71))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_key_of_no_unique_nor_set_item_is_an_error() {
        let describer = ItemDescriber::game(GameKind::Warlock);
        for key in [
            "unique:9999",
            "set:9999",
            "unique:70000",
            "unique:",
            "unique:+217",
            "unique:0217",
            "rune:r15",
            "runeword:217",
            "Lightsabre",
        ] {
            let error = describer.reference_base(key, En).expect_err(key);
            assert_eq!(
                error,
                ReferenceBaseError::UnknownItem {
                    key: key.to_owned()
                }
            );
            assert_eq!(
                error.to_string(),
                format!("no unique nor set item has the key {key}")
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_base_unknown_to_the_tables_of_the_kind_of_game_is_an_error() {
        // Dreadfang and Horazon's Legacy only exist in Reign of the Warlock: their rows of the
        // Expansion have no base
        let describer = ItemDescriber::game(GameKind::Expansion);
        for key in ["unique:412", "set:138"] {
            let error = describer.reference_base(key, En).expect_err(key);
            assert_eq!(
                error,
                ReferenceBaseError::UnknownBase {
                    key: key.to_owned(),
                    code: String::new()
                }
            );
            assert_eq!(
                error.to_string(),
                format!("the base \"\" of the item {key} is unknown")
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_base_part_is_written_with_the_names_of_the_described_items() {
        assert_eq!(
            serde_json::to_string(&base("unique:281")).expect("serializable"),
            r#"{"key":"unique:281","name":"Titan's Revenge","baseName":"Ceremonial Javelin","code":"ama","category":"weap","categoryLabel":"Weapons","quality":"unique","qualityLabel":"Unique","tier":"exceptional","uniqueId":281,"setItemId":null,"setKey":null,"invWidth":1,"invHeight":3,"requiredClass":{"id":0,"name":"Amazon"},"levelReq":42,"strengthReq":25,"dexterityReq":109,"defense":null,"oneHandDamage":{"min":18,"max":35},"twoHandDamage":null,"throwDamage":{"min":18,"max":54},"maxDurability":6}"#
        );
    }
}
