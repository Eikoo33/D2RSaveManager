//! Full description of an item: port of `describe`, `setName`, `setMembers` and of the
//! `DescribedItem` and `SetMemberDef` records of the Java `ItemDescriber`.

use d2r_save::item::{
    FLAG_ETHEREAL, FLAG_IDENTIFIED, FLAG_RUNEWORD, Item, ItemStat, QUALITY_SET, QUALITY_UNIQUE,
};

use serde::Serialize;

use super::item_describer::ItemDescriber;
use super::text_format::plain;
use crate::codec_tables::{Category, Tier};
use crate::language::Language;
use crate::translations;

/// Item described, ready to be shown or searched.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DescribedItem {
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
    /// Key of the quality, `unknown` outside the values of the game.
    pub quality: &'static str,
    /// Label of the quality, that of a runeword for a runeword.
    pub quality_label: &'static str,
    /// Tier of its base.
    pub tier: Option<Tier>,
    /// Item carrying a runeword.
    pub runeword: bool,
    /// Ethereal item.
    pub ethereal: bool,
    /// Identified item.
    pub identified: bool,
    /// Level of the item.
    pub item_level: i32,
    /// Required level, `None` without requirement.
    pub level_req: Option<i32>,
    /// Defense.
    pub defense: Option<i32>,
    /// Current durability.
    pub durability: Option<i32>,
    /// Maximum durability.
    pub max_durability: Option<i32>,
    /// Quantity, the size of the stack for a stack.
    pub quantity: Option<i32>,
    /// Number of sockets.
    pub sockets: i32,
    /// Properties, the runeword ones included.
    pub properties: Vec<String>,
    /// Bonuses of the set.
    pub set_bonuses: Vec<String>,
    /// Socketed items, in the order of the sockets.
    pub socketed: Vec<DescribedItem>,
    /// Set of a known set item (index in `sets.txt`).
    pub set_key: Option<String>,
    /// Identifier of a known set item in `setitems.txt`.
    pub set_item_id: Option<i32>,
    /// Identifier of a known unique in `uniqueitems.txt`.
    pub unique_id: Option<i32>,
    /// Width in the inventory, that of the base.
    pub inv_width: i32,
    /// Height in the inventory, that of the base.
    pub inv_height: i32,
    /// Picture variant (charms, rings, amulets, jewels).
    pub graphic: Option<i32>,
}

/// Item of a set: identifier (`setitems.txt`), name, base, code and category (for its icon).
#[derive(Clone, Debug, PartialEq)]
pub struct SetMemberDef {
    /// Identifier in `setitems.txt`.
    pub id: i32,
    /// Name of the set item.
    pub name: String,
    /// Name of its base.
    pub base_name: String,
    /// Code of its base.
    pub code: String,
    /// Category of its base.
    pub category: Category,
    /// Label of the category.
    pub category_label: &'static str,
}

impl ItemDescriber<'_> {
    /// Description of `item` in `language`, for a character of `character_level`.
    ///
    /// # Panics
    ///
    /// If the code of the item is unknown, like the Java: the reading refuses such an item.
    pub fn describe_item(
        &self,
        item: &Item,
        character_level: i32,
        language: Language,
    ) -> DescribedItem {
        let base = self.codec.item(&item.code).expect("base of a read item");
        let runeword = item.flags & FLAG_RUNEWORD != 0;
        let unique = (item.quality == QUALITY_UNIQUE)
            .then(|| self.uniques_and_sets.unique(item.file_index))
            .flatten();
        let set_item = (item.quality == QUALITY_SET)
            .then(|| self.uniques_and_sets.set_item(item.file_index))
            .flatten();
        let row_level_req = unique
            .map(|unique| unique.level_req)
            .or(set_item.map(|set_item| set_item.level_req))
            .unwrap_or(0);

        let stats: Vec<ItemStat> = item
            .stats
            .iter()
            .chain(&item.runeword_stats)
            .cloned()
            .collect();
        let set_bonuses = item
            .set_bonus_stats
            .iter()
            .flat_map(|bonus| self.describe_stats(bonus, character_level, language))
            .collect();
        // in the order of the sockets: the column of a socketed item is the index of its socket
        let mut children: Vec<&Item> = item.socketed.iter().collect();
        children.sort_by_key(|child| child.x);
        let (quality, quality_label) = quality(item.quality, runeword, language);

        DescribedItem {
            name: self.name(item, language),
            base_name: plain(self.text(&base.name_key, language)),
            code: item.code.clone(),
            category: base.category,
            category_label: base.category.label(language),
            quality,
            quality_label,
            tier: base.tier,
            runeword,
            ethereal: item.flags & FLAG_ETHEREAL != 0,
            identified: item.flags & FLAG_IDENTIFIED != 0,
            item_level: item.level,
            level_req: [base.level_req, row_level_req]
                .into_iter()
                .filter(|&level| level > 0)
                .max(),
            defense: item.defense,
            durability: item.durability,
            max_durability: item.max_durability,
            // converted to the current types of `DescribedItem` until they turn unsigned
            quantity: item
                .stack_size
                .filter(|&size| size > 0)
                .map(u16::from)
                .or(item.quantity)
                .map(i32::from),
            sockets: item.total_sockets as i32,
            properties: self.describe_stats(&stats, character_level, language),
            set_bonuses,
            socketed: children
                .into_iter()
                .map(|child| self.describe_item(child, character_level, language))
                .collect(),
            set_key: set_item.map(|set_item| set_item.set_key.clone()),
            set_item_id: set_item.map(|set_item| set_item.id),
            unique_id: unique.map(|unique| unique.id),
            inv_width: base.inv_width,
            inv_height: base.inv_height,
            graphic: (item.graphic >= 0).then_some(item.graphic),
        }
    }

    /// Name of the set (index in `sets.txt`) in `language`.
    pub fn set_name(&self, set_key: &str, language: Language) -> String {
        plain(self.text(self.uniques_and_sets.set_name_key(set_key), language))
    }

    /// Items of the set (index in `sets.txt`), in the order of the game.
    ///
    /// # Panics
    ///
    /// If the base of a set item is unknown, like the Java: the tables of the game have none.
    pub fn set_members(&self, set_key: &str, language: Language) -> Vec<SetMemberDef> {
        self.uniques_and_sets
            .set_members(set_key)
            .into_iter()
            .map(|set_item| {
                let base = self.codec.item(&set_item.code).expect("base of a set item");
                SetMemberDef {
                    id: set_item.id,
                    name: plain(self.text(&set_item.name_key, language)),
                    base_name: plain(self.text(&base.name_key, language)),
                    code: set_item.code.clone(),
                    category: base.category,
                    category_label: base.category.label(language),
                }
            })
            .collect()
    }
}

/// Qualities: key, key of the label.
const QUALITIES: [(&str, &str); 10] = [
    ("unknown", "quality.unknown"),
    ("inferior", "quality.inferior"),
    ("normal", "quality.normal"),
    ("superior", "quality.superior"),
    ("magic", "quality.magic"),
    ("set", "quality.set"),
    ("rare", "quality.rare"),
    ("unique", "quality.unique"),
    ("crafted", "quality.crafted"),
    ("tempered", "quality.tempered"),
];

/// Key and label of `quality`, unknown outside the values of the game; a runeword takes the
/// label of the runewords.
fn quality(quality: i32, runeword: bool, language: Language) -> (&'static str, &'static str) {
    let (key, label) = usize::try_from(quality)
        .ok()
        .and_then(|index| QUALITIES.get(index))
        .unwrap_or(&QUALITIES[0]);
    let label = if runeword { "quality.runeword" } else { label };
    (key, translations::text(language, label))
}

#[cfg(test)]
mod tests {
    use d2r_save::item::{
        FLAG_ETHEREAL, FLAG_IDENTIFIED, FLAG_RUNEWORD, Item, ItemStat, QUALITY_CRAFTED,
        QUALITY_INFERIOR, QUALITY_MAGIC, QUALITY_NORMAL, QUALITY_RARE, QUALITY_SET,
        QUALITY_SUPERIOR, QUALITY_TEMPERED, QUALITY_UNIQUE,
    };

    use super::{DescribedItem, SetMemberDef};
    use crate::codec_tables::{Category, Tier};
    use crate::describe::item_describer::ItemDescriber;
    use crate::language::Language::{En, Fr};

    // itemstatcost.txt
    const STRENGTH: i32 = 0;
    const DEXTERITY: i32 = 2;
    const ITEM_ARMOR_PERLEVEL: i32 = 214;

    // uniqueitems.txt and setitems.txt
    const HARLEQUIN_CREST: i32 = 248;
    const MAVINAS_ICY_CLUTCH: i32 = 92;
    const UNKNOWN: i32 = 9999;
    const MAVINAS_BATTLE_HYMN: &str = "M'avina's Battle Hymn";

    /// Identified item of the code and quality, with the Java default values.
    fn item(code: &str, quality: i32) -> Item {
        Item {
            code: code.to_owned(),
            quality,
            ..Item::new(FLAG_IDENTIFIED)
        }
    }

    /// Known or unknown unique or set item `file_index` of the code and quality.
    fn row(code: &str, quality: i32, file_index: i32) -> Item {
        Item {
            file_index,
            ..item(code, quality)
        }
    }

    /// Descriptions of `item` in English and in French, for a character of level 50.
    fn both(item: &Item) -> (DescribedItem, DescribedItem) {
        let describer = ItemDescriber::game();
        (
            describer.describe_item(item, 50, En),
            describer.describe_item(item, 50, Fr),
        )
    }

    fn english(item: &Item) -> DescribedItem {
        ItemDescriber::game().describe_item(item, 50, En)
    }

    fn stat(id: i32, value: i32) -> ItemStat {
        ItemStat {
            id,
            layer: 0,
            value,
        }
    }

    fn texts(texts: &[&str]) -> Vec<String> {
        texts.iter().map(|&text| text.to_owned()).collect()
    }

    #[test]
    fn a_described_item_is_written_with_the_names_and_values_of_the_api() {
        // like the Perfect Topaz socketed in the Harlequin Crest of the Java golden
        // `character-Eikar.json`
        let topaz = english(&item("gpy", QUALITY_NORMAL));
        assert_eq!(
            serde_json::to_string(&topaz).expect("serializable"),
            r#"{"name":"Perfect Topaz","baseName":"Perfect Topaz","code":"gpy","category":"gem","categoryLabel":"Gems","quality":"normal","qualityLabel":"Normal","tier":null,"runeword":false,"ethereal":false,"identified":true,"itemLevel":1,"levelReq":18,"defense":null,"durability":null,"maxDurability":null,"quantity":null,"sockets":0,"properties":[],"setBonuses":[],"socketed":[],"setKey":null,"setItemId":null,"uniqueId":null,"invWidth":1,"invHeight":1,"graphic":null}"#
        );
    }

    #[test]
    fn a_normal_item_takes_the_fields_of_its_base_and_of_the_save() {
        let gauntlets = Item {
            level: 87,
            defense: Some(46),
            durability: Some(13),
            max_durability: Some(18),
            total_sockets: 2,
            ..item("xtg", QUALITY_NORMAL)
        };
        let english = DescribedItem {
            name: "Battle Gauntlets".to_owned(),
            base_name: "Battle Gauntlets".to_owned(),
            code: "xtg".to_owned(),
            category: Category::Gloves,
            category_label: "Gloves",
            quality: "normal",
            quality_label: "Normal",
            tier: Some(Tier::Exceptional),
            runeword: false,
            ethereal: false,
            identified: true,
            item_level: 87,
            level_req: Some(25),
            defense: Some(46),
            durability: Some(13),
            max_durability: Some(18),
            quantity: None,
            sockets: 2,
            properties: Vec::new(),
            set_bonuses: Vec::new(),
            socketed: Vec::new(),
            set_key: None,
            set_item_id: None,
            unique_id: None,
            inv_width: 2,
            inv_height: 2,
            graphic: None,
        };
        let french = DescribedItem {
            name: "Gantelets de bataille".to_owned(),
            base_name: "Gantelets de bataille".to_owned(),
            category_label: "Gants",
            ..english.clone()
        };
        assert_eq!(both(&gauntlets), (english, french));
    }

    #[test]
    fn the_quality_has_a_key_and_a_label_and_is_unknown_outside_the_game_values() {
        let cases = [
            (0, "unknown", "Unknown", "Inconnu"),
            (QUALITY_INFERIOR, "inferior", "Low quality", "Inférieur"),
            (QUALITY_NORMAL, "normal", "Normal", "Normal"),
            (QUALITY_SUPERIOR, "superior", "Superior", "Supérieur"),
            (QUALITY_MAGIC, "magic", "Magic", "Magique"),
            (QUALITY_SET, "set", "Set", "Ensemble"),
            (QUALITY_RARE, "rare", "Rare", "Rare"),
            (QUALITY_UNIQUE, "unique", "Unique", "Unique"),
            (QUALITY_CRAFTED, "crafted", "Crafted", "Artisanal"),
            (QUALITY_TEMPERED, "tempered", "Tempered", "Trempé"),
            (10, "unknown", "Unknown", "Inconnu"),
        ];
        for (quality, key, english, french) in cases {
            let (en, fr) = both(&item("rin", quality));
            assert_eq!(
                (en.quality, en.quality_label, fr.quality, fr.quality_label),
                (key, english, key, french),
                "quality {quality}"
            );
        }
    }

    #[test]
    fn a_runeword_keeps_its_quality_key_and_takes_the_runeword_label() {
        let bow = Item {
            flags: FLAG_IDENTIFIED | FLAG_RUNEWORD,
            ..item("amb", QUALITY_NORMAL)
        };
        let (en, fr) = both(&bow);
        assert_eq!(
            (en.runeword, en.quality, en.quality_label, fr.quality_label),
            (true, "normal", "Runeword", "Mot runique")
        );
    }

    #[test]
    fn the_flags_give_ethereal_and_identified() {
        let unidentified = english(&Item {
            flags: 0,
            ..item("xtg", QUALITY_MAGIC)
        });
        assert_eq!(
            (unidentified.ethereal, unidentified.identified),
            (false, false)
        );
        let ethereal = english(&Item {
            flags: FLAG_ETHEREAL,
            ..item("xtg", QUALITY_MAGIC)
        });
        assert_eq!((ethereal.ethereal, ethereal.identified), (true, false));
    }

    #[test]
    fn the_required_level_is_the_highest_of_the_base_and_of_the_known_row() {
        let cases = [
            // base 0, no row: no requirement
            (row("rin", QUALITY_NORMAL, -1), None),
            // base 25
            (row("xtg", QUALITY_NORMAL, -1), Some(25)),
            // Flame Rift 75, base 0
            (row("cm3", QUALITY_UNIQUE, 402), Some(75)),
            // Harlequin Crest 62, base 43
            (row("uap", QUALITY_UNIQUE, HARLEQUIN_CREST), Some(62)),
            // Darkforge Spawn 64, base 65
            (row("nef", QUALITY_UNIQUE, 330), Some(65)),
            // Darkfear without requirement, base 51
            (row("ulm", QUALITY_UNIQUE, 346), Some(51)),
            // Amulet of the Viper without requirement, base 0
            (row("vip", QUALITY_UNIQUE, 123), None),
            // unknown unique, base 25
            (row("xtg", QUALITY_UNIQUE, UNKNOWN), Some(25)),
            // M'avina's Icy Clutch 32, base 25
            (row("xtg", QUALITY_SET, MAVINAS_ICY_CLUTCH), Some(32)),
            // M'avina's True Sight 59, base 64
            (row("ci3", QUALITY_SET, 90), Some(64)),
            // unknown set item, base 25
            (row("xtg", QUALITY_SET, UNKNOWN), Some(25)),
            // the row of another quality is ignored
            (row("xtg", QUALITY_MAGIC, MAVINAS_ICY_CLUTCH), Some(25)),
        ];
        for (item, level_req) in cases {
            assert_eq!(
                english(&item).level_req,
                level_req,
                "{} {} {}",
                item.code,
                item.quality,
                item.file_index
            );
        }
    }

    #[test]
    fn a_known_set_item_gives_its_set_and_its_identifier() {
        let (en, fr) = both(&row("xtg", QUALITY_SET, MAVINAS_ICY_CLUTCH));
        let expected = (
            Some(MAVINAS_BATTLE_HYMN.to_owned()),
            Some(MAVINAS_ICY_CLUTCH),
            None,
        );
        assert_eq!((en.set_key, en.set_item_id, en.unique_id), expected);
        assert_eq!((fr.set_key, fr.set_item_id, fr.unique_id), expected);
    }

    #[test]
    fn only_a_known_row_of_its_quality_gives_an_identifier() {
        let none = (None, None, None);
        let cases = [
            (
                row("uap", QUALITY_UNIQUE, HARLEQUIN_CREST),
                (None, None, Some(HARLEQUIN_CREST)),
            ),
            (row("xtg", QUALITY_SET, UNKNOWN), none.clone()),
            (row("uap", QUALITY_UNIQUE, UNKNOWN), none.clone()),
            // unique 92 is Victors Silk, not the set item 92: the quality chooses the table
            (
                row("xtg", QUALITY_UNIQUE, MAVINAS_ICY_CLUTCH),
                (None, None, Some(MAVINAS_ICY_CLUTCH)),
            ),
            (row("uap", QUALITY_SET, HARLEQUIN_CREST), none.clone()),
            (row("uap", QUALITY_MAGIC, HARLEQUIN_CREST), none.clone()),
            (row("xtg", QUALITY_MAGIC, MAVINAS_ICY_CLUTCH), none),
        ];
        for (item, expected) in cases {
            let described = english(&item);
            assert_eq!(
                (
                    described.set_key,
                    described.set_item_id,
                    described.unique_id
                ),
                expected,
                "{} {} {}",
                item.code,
                item.quality,
                item.file_index
            );
        }
    }

    #[test]
    fn the_quantity_is_the_size_of_a_non_empty_stack_else_the_saved_quantity() {
        let cases = [
            (None, None, None),
            (None, Some(20), Some(20)),
            (Some(0), Some(20), Some(20)),
            (Some(7), Some(20), Some(7)),
            (Some(7), None, Some(7)),
        ];
        for (stack_size, quantity, expected) in cases {
            let tome = Item {
                stack_size,
                quantity,
                ..item("tbk", QUALITY_NORMAL)
            };
            assert_eq!(
                english(&tome).quantity,
                expected,
                "{stack_size:?} {quantity:?}"
            );
        }
    }

    #[test]
    fn the_picture_variant_is_kept_when_not_negative() {
        for (graphic, expected) in [(-1, None), (0, Some(0)), (2, Some(2))] {
            let charm = Item {
                graphic,
                ..item("cm1", QUALITY_MAGIC)
            };
            assert_eq!(english(&charm).graphic, expected);
        }
    }

    #[test]
    fn the_properties_describe_the_item_and_runeword_stats_together_at_the_character_level() {
        let bow = Item {
            flags: FLAG_IDENTIFIED | FLAG_RUNEWORD,
            stats: vec![stat(STRENGTH, 10), stat(ITEM_ARMOR_PERLEVEL, 12)],
            runeword_stats: vec![stat(STRENGTH, 5)],
            ..item("amb", QUALITY_NORMAL)
        };
        let describer = ItemDescriber::game();
        // 12 * 20 / 2^3 = 30
        assert_eq!(
            (
                describer.describe_item(&bow, 20, En).properties,
                describer.describe_item(&bow, 20, Fr).properties
            ),
            (
                texts(&["+30 Defense (Based on Character Level)", "+15 to Strength"]),
                texts(&["+30 à la défense (Selon niv. du perso.)", "+15 à la Force"])
            )
        );
    }

    #[test]
    fn the_set_bonuses_follow_one_another_list_after_list() {
        let gauntlets = Item {
            set_bonus_stats: vec![vec![stat(DEXTERITY, 15)], vec![stat(STRENGTH, 10)]],
            ..row("xtg", QUALITY_SET, MAVINAS_ICY_CLUTCH)
        };
        let (en, fr) = both(&gauntlets);
        assert_eq!(
            (en.set_bonuses, fr.set_bonuses),
            (
                texts(&["+15 to Dexterity", "+10 to Strength"]),
                texts(&["+15 à la Dextérité", "+10 à la Force"])
            )
        );
    }

    #[test]
    fn the_socketed_items_are_described_in_the_order_of_the_sockets() {
        let rune = |code: &str, x: u16| Item {
            x,
            ..item(code, QUALITY_NORMAL)
        };
        let jewel = Item {
            x: 1,
            stats: vec![stat(ITEM_ARMOR_PERLEVEL, 12)],
            ..item("jew", QUALITY_MAGIC)
        };
        let bow = Item {
            flags: FLAG_IDENTIFIED | FLAG_RUNEWORD,
            total_sockets: 4,
            socketed: vec![rune("r28", 3), rune("r11", 0), jewel, rune("r13", 2)],
            ..item("amb", QUALITY_NORMAL)
        };
        let describer = ItemDescriber::game();
        let socketed = describer.describe_item(&bow, 20, Fr).socketed;
        let names: Vec<&str> = socketed.iter().map(|child| child.name.as_str()).collect();
        assert_eq!(names, ["Rune Amn", "Joyau", "Rune Shael", "Rune Lo"]);
        assert_eq!(socketed[0].level_req, Some(25));
        assert_eq!(
            socketed[1].properties,
            texts(&["+30 à la défense (Selon niv. du perso.)"])
        );
    }

    #[test]
    fn a_set_is_named_in_the_language_and_an_unknown_set_by_its_key() {
        let describer = ItemDescriber::game();
        assert_eq!(
            (
                describer.set_name(MAVINAS_BATTLE_HYMN, En),
                describer.set_name(MAVINAS_BATTLE_HYMN, Fr),
                describer.set_name("Unknown set", Fr)
            ),
            (
                MAVINAS_BATTLE_HYMN.to_owned(),
                "Hymne de Bataille de M’avina".to_owned(),
                "Unknown set".to_owned()
            )
        );
    }

    fn member(
        id: i32,
        (name, base_name, code): (&str, &str, &str),
        category: Category,
        category_label: &'static str,
    ) -> SetMemberDef {
        SetMemberDef {
            id,
            name: name.to_owned(),
            base_name: base_name.to_owned(),
            code: code.to_owned(),
            category,
            category_label,
        }
    }

    #[test]
    fn the_members_of_a_set_are_listed_in_the_order_of_the_game_and_an_unknown_set_has_none() {
        let describer = ItemDescriber::game();
        assert_eq!(
            describer.set_members(MAVINAS_BATTLE_HYMN, En),
            [
                member(
                    90,
                    ("M'avina's True Sight", "Diadem", "ci3"),
                    Category::Helm,
                    "Helms"
                ),
                member(
                    91,
                    ("M'avina's Embrace", "Kraken Shell", "uld"),
                    Category::BodyArmor,
                    "Body armor"
                ),
                member(
                    92,
                    ("M'avina's Icy Clutch", "Battle Gauntlets", "xtg"),
                    Category::Gloves,
                    "Gloves"
                ),
                member(
                    93,
                    ("M'avina's Tenet", "Sharkskin Belt", "zvb"),
                    Category::Belt,
                    "Belts"
                ),
                member(
                    94,
                    ("M'avina's Caster", "Grand Matron Bow", "amc"),
                    Category::Weapon,
                    "Weapons"
                ),
            ]
        );
        assert_eq!(
            describer.set_members(MAVINAS_BATTLE_HYMN, Fr),
            [
                member(
                    90,
                    ("Vision de M’avina", "Diadème", "ci3"),
                    Category::Helm,
                    "Casques"
                ),
                member(
                    91,
                    ("Étreinte de M’avina", "Carapace de kraken", "uld"),
                    Category::BodyArmor,
                    "Armures"
                ),
                member(
                    92,
                    ("Étreinte glacée de M’avina", "Gantelets de bataille", "xtg"),
                    Category::Gloves,
                    "Gants"
                ),
                member(
                    93,
                    ("Doctrine de M’avina", "Ceinture en peau de requin", "zvb"),
                    Category::Belt,
                    "Ceintures"
                ),
                member(
                    94,
                    ("Invocateur de M’avina", "Arc de Gaïa", "amc"),
                    Category::Weapon,
                    "Armes"
                ),
            ]
        );
        assert_eq!(describer.set_members("Unknown set", En), Vec::new());
    }
}
