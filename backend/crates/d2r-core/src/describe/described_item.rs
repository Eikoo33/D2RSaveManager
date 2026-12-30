//! Full description of an item (`DescribedItem`), the name of its set and the members of a
//! set (`SetMemberDef`).

use d2r_game_data::codec_tables::{Category, ItemBase, Tier};
use d2r_game_data::item_stat::ItemStat;
use d2r_game_data::language::Language;
use d2r_game_data::skills_and_classes::class_name;
use d2r_save::item::{Item, Quality, QualityData};

use serde::Serialize;

use super::badges::{Badge, item_badges};
use super::item_describer::ItemDescriber;
use super::required_attributes::{RequiredAttributes, required_attributes};
use super::rolls::{RolledValue, UnrolledStat};
use super::stats::Properties;
use super::text_format::plain;
use crate::placement::attributes::given_stats;
use crate::placement::equipment::{accepted_slot_numbers, required_class_id};
use crate::scan_labels::category_label;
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
    /// Required strength, `None` without requirement.
    pub strength_req: Option<i32>,
    /// Required dexterity, `None` without requirement.
    pub dexterity_req: Option<i32>,
    /// Class the type of its base is restricted to, `None` for every class.
    pub required_class: Option<RequiredClass>,
    /// Defense.
    pub defense: Option<i32>,
    /// Current durability.
    pub durability: Option<i32>,
    /// Maximum durability.
    pub max_durability: Option<i32>,
    /// Quantity, the size of the stack for a stack.
    pub quantity: Option<u16>,
    /// Number of sockets.
    pub sockets: u32,
    /// Properties: its own, those of its runeword, the stats of the items in its sockets and
    /// the properties of the runes and gems there (`gems.txt`, by the kind of the item),
    /// identical stats summed, the lengths of its poisons averaged.
    pub properties: Vec<String>,
    /// Status badges: the stats shown as icons in the item lists, each tied to its line of
    /// `properties`; left out of the JSON when empty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub badges: Vec<Badge>,
    /// Values the game picked in a range when it made the unique item, the set item or the
    /// runeword, in the order of the columns of its row; left out of the JSON when empty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rolls: Vec<RolledValue>,
    /// Stats it saves that no roll of `rolls` explains, sorted: what two copies must share to be
    /// compared by their rolls alone. Never served.
    #[serde(skip)]
    pub unrolled_stats: Vec<UnrolledStat>,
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
    pub inv_width: u32,
    /// Height in the inventory, that of the base.
    pub inv_height: u32,
    /// Numbers of the equipment slots of a character (1 to 12) that accept the type of its
    /// base, ascending (`accepted_slot_numbers`); empty for an item that cannot be equipped.
    pub equip_slots: Vec<u8>,
    /// Picture variant (charms, rings, amulets, jewels).
    pub graphic: Option<u8>,
}

/// Class an item is restricted to.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RequiredClass {
    /// Class identifier, as `Character.class_id`.
    pub id: u8,
    /// Name of the class, in the language of the description.
    pub name: String,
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
    /// If the code of the item is unknown: the reading refuses such an item.
    pub fn describe_item(
        &self,
        item: &Item,
        character_level: i32,
        language: Language,
    ) -> DescribedItem {
        let base = self.codec.item(&item.code).expect("base of a read item");
        let runeword = item.flags.is_runeword();
        let (unique, set_item) = match item.quality {
            QualityData::Unique { row } => (self.uniques_and_sets.unique(row), None),
            QualityData::Set { row } => (None, self.uniques_and_sets.set_item(row)),
            _ => (None, None),
        };

        let stats: Vec<ItemStat> = given_stats(*self, item).collect();
        let set_bonuses = item
            .set_bonus_stats
            .iter()
            .map(|bonus| self.describe_properties(bonus, character_level, language))
            .collect::<Vec<Properties>>();
        // in the order of the sockets: the column of a socketed item is the index of its socket
        let mut children: Vec<&Item> = item.socketed.iter().collect();
        children.sort_by_key(|child| child.x);
        let socketed: Vec<DescribedItem> = children
            .into_iter()
            .map(|child| self.describe_item(child, character_level, language))
            .collect();
        let level_req = self.item_required_level(item);
        let RequiredAttributes {
            strength: strength_req,
            dexterity: dexterity_req,
        } = required_attributes(*self, item);
        let required_class = self.required_class(base, language);
        let (quality, quality_label) = quality(item.quality.kind(), runeword, language);
        let properties = self.describe_properties(&stats, character_level, language);
        let (rolls, unrolled_stats) = self.rolls(item, base, &properties, &set_bonuses, language);
        let Properties { lines, badges, .. } = properties;

        DescribedItem {
            name: self.name(item, language),
            base_name: plain(self.text(&base.name_key, language)),
            code: item.code.clone(),
            category: base.category,
            category_label: category_label(base.category, language),
            quality,
            quality_label,
            tier: base.tier,
            runeword,
            ethereal: item.flags.is_ethereal(),
            identified: item.flags.is_identified(),
            item_level: item.level,
            level_req,
            strength_req,
            dexterity_req,
            required_class,
            defense: item.defense,
            durability: item.durability,
            max_durability: item.max_durability,
            quantity: item
                .stack_size
                .filter(|&size| size > 0)
                .map(u16::from)
                .or(item.quantity),
            sockets: item.total_sockets,
            properties: lines,
            badges: item_badges(&item.code, badges),
            rolls,
            unrolled_stats,
            set_bonuses: set_bonuses
                .into_iter()
                .flat_map(|list| list.lines)
                .collect(),
            socketed,
            set_key: set_item.map(|set_item| set_item.set_key.clone()),
            set_item_id: set_item.map(|set_item| set_item.id),
            unique_id: unique.map(|unique| unique.id),
            inv_width: base.inv_width,
            inv_height: base.inv_height,
            equip_slots: accepted_slot_numbers(&base.type_code),
            graphic: item.graphic,
        }
    }

    /// Class the items of base `base` are restricted to, named in `language`, `None` for every
    /// class.
    pub(super) fn required_class(
        &self,
        base: &ItemBase,
        language: Language,
    ) -> Option<RequiredClass> {
        required_class_id(&base.type_code).map(|id| RequiredClass {
            id,
            name: class_name(self.strings, id, language),
        })
    }

    /// Name of the set (index in `sets.txt`) in `language`.
    pub fn set_name(&self, set_key: &str, language: Language) -> String {
        plain(self.text(self.uniques_and_sets.set_name_key(set_key), language))
    }

    /// Items of the set (index in `sets.txt`), in the order of the game.
    ///
    /// # Panics
    ///
    /// If the base of a set item is unknown: the tables of the game have none.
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
                    category_label: category_label(base.category, language),
                }
            })
            .collect()
    }
}

/// Key and label of `quality`, unknown outside the values of the game; a runeword takes the
/// label of the runewords.
pub(super) fn quality(
    quality: Quality,
    runeword: bool,
    language: Language,
) -> (&'static str, &'static str) {
    let (key, label) = match quality {
        Quality::Inferior => ("inferior", "quality.inferior"),
        Quality::Normal => ("normal", "quality.normal"),
        Quality::Superior => ("superior", "quality.superior"),
        Quality::Magic => ("magic", "quality.magic"),
        Quality::Set => ("set", "quality.set"),
        Quality::Rare => ("rare", "quality.rare"),
        Quality::Unique => ("unique", "quality.unique"),
        Quality::Crafted => ("crafted", "quality.crafted"),
        Quality::Tempered => ("tempered", "quality.tempered"),
        Quality::Unknown(_) => ("unknown", "quality.unknown"),
    };
    let label = if runeword { "quality.runeword" } else { label };
    (key, translations::text(language, label))
}

#[cfg(test)]
mod tests {
    use d2r_game_data::codec_tables::{Category, Tier};
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::language::Language::{En, Fr};
    use d2r_save::item::{
        FLAG_ETHEREAL, FLAG_IDENTIFIED, FLAG_RUNEWORD, Item, ItemFlags, QualityData, RareAffixes,
        RareName,
    };
    use d2r_test_tag::tag;

    use super::{DescribedItem, RequiredClass, SetMemberDef};
    use crate::describe::item_describer::ItemDescriber;

    // itemstatcost.txt
    const STRENGTH: i32 = 0;
    const DEXTERITY: i32 = 2;
    const POISONMINDAM: i32 = 57;
    const POISONMAXDAM: i32 = 58;
    const POISONLENGTH: i32 = 59;
    const ITEM_ARMOR_PERLEVEL: i32 = 214;
    const ITEM_LEVELREQ: i32 = 92;
    const ITEM_MAGICBONUS: i32 = 80;
    const ITEM_REQ_PERCENT: i32 = 91;
    const ITEM_NONCLASSSKILL: i32 = 97;
    const ITEM_SINGLESKILL: i32 = 107;

    // skills.txt
    const TELEPORT: i32 = 54;
    const ENGORGE: i32 = 379;
    const ABYSS: i32 = 402;

    // automagic.txt, as saved
    const ARCHERS: u16 = 3;

    // uniqueitems.txt and setitems.txt
    const HARLEQUIN_CREST: u16 = 248;
    const MAVINAS_ICY_CLUTCH: u16 = 92;
    const UNKNOWN: u16 = 9999;
    const MAVINAS_BATTLE_HYMN: &str = "M'avina's Battle Hymn";

    const NORMAL: QualityData = QualityData::Normal { charm_affix: None };
    const MAGIC: QualityData = QualityData::Magic {
        prefix: 0,
        suffix: 0,
    };

    /// Identified item of the code and quality data, the other fields at their default values.
    fn item(code: &str, quality: QualityData) -> Item {
        Item {
            code: code.to_owned(),
            quality,
            ..Item::new(FLAG_IDENTIFIED)
        }
    }

    /// Known or unknown unique `row` of the code.
    fn unique(code: &str, row: u16) -> Item {
        item(code, QualityData::Unique { row })
    }

    /// Known or unknown set item `row` of the code.
    fn set_item(code: &str, row: u16) -> Item {
        item(code, QualityData::Set { row })
    }

    /// Descriptions of `item` in English and in French, for a character of level 50.
    fn both(item: &Item) -> (DescribedItem, DescribedItem) {
        let describer = ItemDescriber::game(GameKind::Warlock);
        (
            describer.describe_item(item, 50, En),
            describer.describe_item(item, 50, Fr),
        )
    }

    fn english(item: &Item) -> DescribedItem {
        ItemDescriber::game(GameKind::Warlock).describe_item(item, 50, En)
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

    #[tag(unit)]
    #[test]
    fn a_described_item_is_written_with_the_names_and_values_of_the_api() {
        // like the Perfect Topaz socketed in the Harlequin Crest of the golden
        // `character-Eikar.json`
        let topaz = english(&item("gpy", NORMAL));
        assert_eq!(
            serde_json::to_string(&topaz).expect("serializable"),
            r#"{"name":"Perfect Topaz","baseName":"Perfect Topaz","code":"gpy","category":"gem","categoryLabel":"Gems","quality":"normal","qualityLabel":"Normal","tier":null,"runeword":false,"ethereal":false,"identified":true,"itemLevel":1,"levelReq":18,"strengthReq":null,"dexterityReq":null,"requiredClass":null,"defense":null,"durability":null,"maxDurability":null,"quantity":null,"sockets":0,"properties":[],"setBonuses":[],"socketed":[],"setKey":null,"setItemId":null,"uniqueId":null,"invWidth":1,"invHeight":1,"equipSlots":[],"graphic":null}"#
        );
    }

    #[tag(unit)]
    #[test]
    fn a_normal_item_takes_the_fields_of_its_base_and_of_the_save() {
        let gauntlets = Item {
            level: 87,
            defense: Some(46),
            durability: Some(13),
            max_durability: Some(18),
            total_sockets: 2,
            ..item("xtg", NORMAL)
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
            strength_req: Some(88),
            dexterity_req: None,
            required_class: None,
            defense: Some(46),
            durability: Some(13),
            max_durability: Some(18),
            quantity: None,
            sockets: 2,
            properties: Vec::new(),
            badges: Vec::new(),
            rolls: Vec::new(),
            unrolled_stats: Vec::new(),
            set_bonuses: Vec::new(),
            socketed: Vec::new(),
            set_key: None,
            set_item_id: None,
            unique_id: None,
            inv_width: 2,
            inv_height: 2,
            equip_slots: vec![10],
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

    #[tag(unit)]
    #[test]
    fn the_quality_has_a_key_and_a_label_and_is_unknown_outside_the_game_values() {
        let name = RareName {
            first: 0,
            second: 0,
        };
        let rare = RareAffixes {
            name,
            prefixes: [None; 3],
            suffixes: [None; 3],
        };
        let cases = [
            (QualityData::Unknown(0), "unknown", "Unknown", "Inconnu"),
            (
                QualityData::Inferior { row: None },
                "inferior",
                "Low quality",
                "Inférieur",
            ),
            (NORMAL, "normal", "Normal", "Normal"),
            (
                QualityData::Superior { row: 0 },
                "superior",
                "Superior",
                "Supérieur",
            ),
            (MAGIC, "magic", "Magic", "Magique"),
            (QualityData::Set { row: 0 }, "set", "Set", "Ensemble"),
            (QualityData::Rare(rare), "rare", "Rare", "Rare"),
            (QualityData::Unique { row: 0 }, "unique", "Unique", "Unique"),
            (
                QualityData::Crafted(rare),
                "crafted",
                "Crafted",
                "Artisanal",
            ),
            (
                QualityData::Tempered(name),
                "tempered",
                "Tempered",
                "Trempé",
            ),
            (QualityData::Unknown(10), "unknown", "Unknown", "Inconnu"),
        ];
        for (quality, key, english, french) in cases {
            let (en, fr) = both(&item("rin", quality));
            assert_eq!(
                (en.quality, en.quality_label, fr.quality, fr.quality_label),
                (key, english, key, french),
                "quality {quality:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_runeword_keeps_its_quality_key_and_takes_the_runeword_label() {
        let bow = Item {
            flags: ItemFlags::new(FLAG_IDENTIFIED | FLAG_RUNEWORD),
            ..item("amb", NORMAL)
        };
        let (en, fr) = both(&bow);
        assert_eq!(
            (en.runeword, en.quality, en.quality_label, fr.quality_label),
            (true, "normal", "Runeword", "Mot runique")
        );
    }

    #[tag(unit)]
    #[test]
    fn the_flags_give_ethereal_and_identified() {
        let unidentified = english(&Item {
            flags: ItemFlags::new(0),
            ..item("xtg", MAGIC)
        });
        assert_eq!(
            (unidentified.ethereal, unidentified.identified),
            (false, false)
        );
        let ethereal = english(&Item {
            flags: ItemFlags::new(FLAG_ETHEREAL),
            ..item("xtg", MAGIC)
        });
        assert_eq!((ethereal.ethereal, ethereal.identified), (true, false));
    }

    #[tag(unit)]
    #[test]
    fn the_required_level_is_the_highest_of_the_base_and_of_the_known_row() {
        let cases = [
            // base 0, no row: no requirement
            (item("rin", NORMAL), None),
            // base 25
            (item("xtg", NORMAL), Some(25)),
            // Flame Rift 75, base 0
            (unique("cm3", 402), Some(75)),
            // Harlequin Crest 62, base 43
            (unique("uap", HARLEQUIN_CREST), Some(62)),
            // Darkforge Spawn 64, base 65
            (unique("nef", 330), Some(65)),
            // Darkfear without requirement, base 51
            (unique("ulm", 346), Some(51)),
            // Amulet of the Viper without requirement, base 0
            (unique("vip", 123), None),
            // unknown unique, base 25
            (unique("xtg", UNKNOWN), Some(25)),
            // M'avina's Icy Clutch 32, base 25
            (set_item("xtg", MAVINAS_ICY_CLUTCH), Some(32)),
            // M'avina's True Sight 59, base 64
            (set_item("ci3", 90), Some(64)),
            // unknown set item, base 25
            (set_item("xtg", UNKNOWN), Some(25)),
        ];
        for (item, level_req) in cases {
            assert_eq!(
                english(&item).level_req,
                level_req,
                "{} {:?}",
                item.code,
                item.quality
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn the_required_level_of_a_unique_is_that_of_the_tables_of_its_kind_of_game() {
        // the patches 3.3 and 3.4 lowered it in Reign of the Warlock only
        let level = |kind, item: &Item| ItemDescriber::game(kind).describe_item(item, 50, En);
        let cases = [
            // The Battlebranch, base 0
            (unique("pax", 51), Some(25), Some(17)),
            // The Atlantean, base 25
            (unique("9wd", 161), Some(42), Some(35)),
        ];
        for (item, expansion, warlock) in cases {
            assert_eq!(level(GameKind::Expansion, &item).level_req, expansion);
            assert_eq!(level(GameKind::Warlock, &item).level_req, warlock);
        }
    }

    #[tag(unit)]
    #[test]
    fn a_row_of_reign_of_the_warlock_only_is_an_unknown_row_in_the_expansion() {
        // PreCrafted Rotting Fissure (unique 430, base cm3, level 75), a rupture charm of Reign
        // of the Warlock: the Expansion has no such row
        let charm = unique("cm3", 430);
        let warlock = ItemDescriber::game(GameKind::Warlock).describe_item(&charm, 50, En);
        let expansion = ItemDescriber::game(GameKind::Expansion).describe_item(&charm, 50, En);
        assert_eq!(
            (warlock.unique_id, warlock.level_req),
            (Some(430), Some(75))
        );
        assert_eq!(
            (expansion.unique_id, expansion.level_req, expansion.name),
            (None, None, english(&item("cm3", NORMAL)).name)
        );
    }

    /// Quality data of a magic item with this prefix and suffix, as saved (0: none).
    fn magic(prefix: u16, suffix: u16) -> QualityData {
        QualityData::Magic { prefix, suffix }
    }

    /// Affixes of a rare or crafted item, its name words being irrelevant here.
    fn rare_affixes(prefixes: [Option<u16>; 3], suffixes: [Option<u16>; 3]) -> RareAffixes {
        RareAffixes {
            name: RareName {
                first: 0,
                second: 0,
            },
            prefixes,
            suffixes,
        }
    }

    /// `parent` holding `children`, socketed in this order.
    fn socketed(parent: Item, children: Vec<Item>) -> Item {
        let children = (0..)
            .zip(children)
            .map(|(x, child)| Item { x, ..child })
            .collect();
        Item {
            total_sockets: 6,
            socketed: children,
            ..parent
        }
    }

    #[tag(unit)]
    #[test]
    fn a_magic_item_requires_the_level_of_its_prefix_and_suffix() {
        let cases = [
            // Torrid Amulet of Fortune (Eikar): Torrid 45, of Fortune 12, amulet 0
            (magic(705, 287), "amu", Some(45)),
            // Archer's War Gauntlets of Alacrity (Lydia): Archer's 45, of Alacrity 35, base 25
            (magic(435, 170), "xhg", Some(45)),
            // Jewel of Daring: suffix only, 28
            (magic(0, 670), "jew", Some(28)),
            // Shimmering Grand Charm (Eikar): prefix only, 27
            (magic(319, 0), "cm3", Some(27)),
            // affixes out of the tables: ignored, the base gives the level
            (magic(2047, 2047), "xtg", Some(25)),
        ];
        for (quality, code, level_req) in cases {
            assert_eq!(
                english(&item(code, quality)).level_req,
                level_req,
                "{code} {quality:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_rare_item_requires_the_highest_level_of_its_affixes() {
        // Stone Grip (Eikar): Triumphant 2, Iron 3, Crimson 3, of the Apprentice 3,
        // of Remedy 5, of the Lamprey 65; ring 0
        let stone_grip = item(
            "rin",
            QualityData::Rare(rare_affixes(
                [Some(417), Some(239), Some(601)],
                [Some(174), Some(368), Some(357)],
            )),
        );
        assert_eq!(english(&stone_grip).level_req, Some(65));
    }

    #[tag(unit)]
    #[test]
    fn a_crafted_item_adds_10_and_3_per_affix_to_the_highest_level_of_its_affixes() {
        // Raven Noose (Eikar): Bronze 1, Arch-Devil's 67, Russet 9, of Regrowth 12:
        // 67 + 10 + 3 × 4
        let raven_noose = item(
            "amu",
            QualityData::Crafted(rare_affixes(
                [Some(238), Some(713), Some(370)],
                [Some(272), None, None],
            )),
        );
        assert_eq!(english(&raven_noose).level_req, Some(89));
    }

    #[tag(unit)]
    #[test]
    fn the_level_of_a_crafted_item_stops_one_below_the_highest_character_level() {
        // of Vita 97: 97 + 10 + 3 would exceed 98
        let crafted = item(
            "amu",
            QualityData::Crafted(rare_affixes([None; 3], [Some(340), None, None])),
        );
        assert_eq!(english(&crafted).level_req, Some(98));
    }

    #[tag(unit)]
    #[test]
    fn an_unidentified_or_ethereal_item_still_requires_the_level_of_its_affixes() {
        for flags in [0, FLAG_ETHEREAL | FLAG_IDENTIFIED] {
            let torrid = Item {
                flags: ItemFlags::new(flags),
                ..item("amu", magic(705, 287))
            };
            assert_eq!(english(&torrid).level_req, Some(45), "flags {flags:#x}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_socketed_rune_or_gem_raises_the_required_level_of_its_holder() {
        // Crystal Sword 0 with a Ber Rune 63
        let sword = socketed(item("crs", NORMAL), vec![item("r30", NORMAL)]);
        assert_eq!(english(&sword).level_req, Some(63));
        // Battle Gauntlets 25 with a Perfect Topaz 18: the base wins
        let gauntlets = socketed(item("xtg", NORMAL), vec![item("gpy", NORMAL)]);
        assert_eq!(english(&gauntlets).level_req, Some(25));
    }

    #[tag(unit)]
    #[test]
    fn a_socketed_jewel_raises_the_required_level_of_its_holder_by_its_affixes() {
        // Cap 0 with Plague Eye: Realgar 37, Diamond 19, Zircon 2
        let plague_eye = item(
            "jew",
            QualityData::Rare(rare_affixes([Some(197), Some(429), Some(314)], [None; 3])),
        );
        let cap = socketed(item("cap", NORMAL), vec![plague_eye]);
        assert_eq!(english(&cap).level_req, Some(37));
    }

    #[tag(unit)]
    #[test]
    fn a_runeword_requires_the_level_of_its_highest_rune() {
        // Crescent Moon (Mule-OneHand): Shael 29, Um 47, Tir 13 in a Crystal Sword 0
        let crescent_moon = socketed(
            Item {
                flags: ItemFlags::new(FLAG_IDENTIFIED | FLAG_RUNEWORD),
                ..item("crs", NORMAL)
            },
            vec![
                item("r13", NORMAL),
                item("r22", NORMAL),
                item("r03", NORMAL),
            ],
        );
        assert_eq!(english(&crescent_moon).level_req, Some(47));
    }

    #[tag(unit)]
    #[test]
    fn a_magic_or_rare_item_requires_the_level_of_its_automatic_affix() {
        // Stag Bow 14; automatic affix 3 is Archer's (45), saved from 1 (row 2 of
        // automagic.txt), as the +3 to Bow and Crossbow Skills of Lydia's Ice shows
        let bow = |quality| Item {
            auto_affix: Some(ARCHERS),
            ..item("am1", quality)
        };
        let low_rare = rare_affixes([Some(238), None, None], [None; 3]);
        let cases = [
            (bow(magic(0, 0)), Some(45)),
            // Bronze 1
            (bow(QualityData::Rare(low_rare)), Some(45)),
            // the game ignores it on the other qualities: crafted Bronze 1 + 10 + 3
            (bow(QualityData::Crafted(low_rare)), Some(14)),
            (bow(NORMAL), Some(14)),
            (bow(QualityData::Superior { row: 0 }), Some(14)),
            // out of the table: ignored
            (
                Item {
                    auto_affix: Some(2047),
                    ..item("am1", magic(0, 0))
                },
                Some(14),
            ),
        ];
        for (item, level_req) in cases {
            assert_eq!(english(&item).level_req, level_req, "{:?}", item.quality);
        }
    }

    /// Stat `id` of `layer` (a skill for the skill stats) and `value`.
    fn layered(id: i32, layer: i32, value: i32) -> ItemStat {
        ItemStat { id, layer, value }
    }

    #[tag(unit)]
    #[test]
    fn a_skill_carried_by_the_item_requires_its_level() {
        // Superior Dark Tome (Eikar): base 29, +3 Engorge (24) and +2 Abyss (30)
        let tome = Item {
            stats: vec![
                layered(ITEM_SINGLESKILL, ENGORGE, 3),
                layered(ITEM_SINGLESKILL, ABYSS, 2),
            ],
            ..item("wa7", QualityData::Superior { row: 7 })
        };
        assert_eq!(english(&tome).level_req, Some(30));
    }

    #[tag(unit)]
    #[test]
    fn a_skill_of_any_class_requires_its_level_plus_6() {
        // ring 0, +1 Teleport (18) of any class: 18 + 6
        let ring = Item {
            stats: vec![layered(ITEM_NONCLASSSKILL, TELEPORT, 1)],
            ..item("rin", NORMAL)
        };
        assert_eq!(english(&ring).level_req, Some(24));
        // the same skill given by a runeword
        let runeword = Item {
            runeword_stats: vec![layered(ITEM_NONCLASSSKILL, TELEPORT, 1)],
            ..item("rin", NORMAL)
        };
        assert_eq!(english(&runeword).level_req, Some(24));
    }

    #[tag(unit)]
    #[test]
    fn the_required_level_stat_is_added_and_the_level_stays_positive() {
        // Battle Gauntlets 25
        let cases = [(5, Some(30)), (-5, Some(20)), (-30, None)];
        for (value, level_req) in cases {
            let gauntlets = Item {
                stats: vec![stat(ITEM_LEVELREQ, value)],
                ..item("xtg", NORMAL)
            };
            assert_eq!(english(&gauntlets).level_req, level_req, "{value}");
        }
    }

    /// Required strength and dexterity of `item`, described in English.
    fn attributes(item: &Item) -> (Option<i32>, Option<i32>) {
        let described = english(item);
        (described.strength_req, described.dexterity_req)
    }

    #[tag(unit)]
    #[test]
    fn the_required_strength_and_dexterity_are_those_of_the_base() {
        // am1 (Stag Bow): reqstr 30, reqdex 45; uap (Shako): reqstr 50; ob1 (Eagle Orb): none
        assert_eq!(attributes(&item("am1", NORMAL)), (Some(30), Some(45)));
        assert_eq!(attributes(&item("uap", NORMAL)), (Some(50), None));
        assert_eq!(attributes(&item("ob1", NORMAL)), (None, None));
    }

    #[tag(unit)]
    #[test]
    fn an_ethereal_item_requires_10_less_strength_and_dexterity_but_never_below_0() {
        let ethereal = |code| Item {
            flags: ItemFlags::new(FLAG_IDENTIFIED | FLAG_ETHEREAL),
            ..item(code, NORMAL)
        };
        assert_eq!(attributes(&ethereal("am1")), (Some(20), Some(35)));
        assert_eq!(attributes(&ethereal("uap")), (Some(40), None));
    }

    /// Thresher (7s8, reqstr 152, reqdex 118) with these requirement percents, in its own
    /// stats then in its runeword stats.
    fn thresher(own: i32, runeword: i32, flags: u32) -> Item {
        Item {
            flags: ItemFlags::new(flags),
            stats: vec![stat(ITEM_REQ_PERCENT, own)],
            runeword_stats: vec![stat(ITEM_REQ_PERCENT, runeword)],
            ..item("7s8", NORMAL)
        }
    }

    #[tag(unit)]
    #[test]
    fn the_requirement_percent_lowers_or_raises_the_strength_and_dexterity_truncated() {
        // the Reaper's Toll: -25 %, 152 - 38 and 118 - 29.5 shown 89 in the game
        assert_eq!(
            attributes(&thresher(-20, -5, FLAG_IDENTIFIED)),
            (Some(114), Some(89))
        );
        // 152 + 30.4 and 118 + 23.6
        assert_eq!(
            attributes(&thresher(20, 0, FLAG_IDENTIFIED)),
            (Some(182), Some(141))
        );
    }

    #[tag(unit)]
    #[test]
    fn an_ethereal_item_loses_its_10_points_after_the_requirement_percent() {
        // 114 - 10 and 89 - 10
        assert_eq!(
            attributes(&thresher(-25, 0, FLAG_IDENTIFIED | FLAG_ETHEREAL)),
            (Some(104), Some(79))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_requirement_percent_of_100_or_more_removes_the_requirement() {
        assert_eq!(
            attributes(&thresher(-100, 0, FLAG_IDENTIFIED)),
            (None, None)
        );
        assert_eq!(
            attributes(&thresher(-150, 0, FLAG_IDENTIFIED)),
            (None, None)
        );
    }

    #[tag(unit)]
    #[test]
    fn the_required_strength_and_dexterity_are_the_highest_with_the_socketed_items() {
        // whatever the game puts in a socket has no requirement: bases chosen for the rule
        let shako_with_thresher = socketed(item("uap", NORMAL), vec![item("7s8", NORMAL)]);
        assert_eq!(attributes(&shako_with_thresher), (Some(152), Some(118)));
        let thresher_with_bow = socketed(item("7s8", NORMAL), vec![item("am1", NORMAL)]);
        assert_eq!(attributes(&thresher_with_bow), (Some(152), Some(118)));
        let shako_with_bow = socketed(item("uap", NORMAL), vec![item("am1", NORMAL)]);
        assert_eq!(attributes(&shako_with_bow), (Some(50), Some(45)));
    }

    #[tag(unit)]
    #[test]
    fn the_requirement_percent_of_a_socketed_jewel_lowers_its_holder() {
        // Shako (uap, reqstr 50) holding two jewels of -15 % and -5 %: 50 - 10
        let jewel = |percent| Item {
            stats: vec![stat(ITEM_REQ_PERCENT, percent)],
            ..item("jew", MAGIC)
        };
        let shako = socketed(item("uap", NORMAL), vec![jewel(-15), jewel(-5)]);
        assert_eq!(attributes(&shako), (Some(40), None));
    }

    #[tag(unit)]
    #[test]
    fn the_requirement_percent_of_the_hel_rune_of_a_runeword_lowers_its_holder() {
        // Breath of the Dying (Vex, Hel, El, Eld, Zod, Eth) in an ethereal War Pike (7p7,
        // reqstr 165, reqdex 106): 165 - 33 - 10 and 106 - 21.2 - 10, as the game shows
        let runes = ["r26", "r15", "r01", "r02", "r33", "r05"];
        let breath_of_the_dying = socketed(
            Item {
                flags: ItemFlags::new(FLAG_IDENTIFIED | FLAG_ETHEREAL | FLAG_RUNEWORD),
                ..item("7p7", NORMAL)
            },
            runes.map(|code| item(code, NORMAL)).to_vec(),
        );
        assert_eq!(attributes(&breath_of_the_dying), (Some(122), Some(75)));
    }

    #[tag(unit)]
    #[test]
    fn a_hel_rune_lowers_its_holder_without_a_runeword_by_the_kind_of_the_holder() {
        // gems.txt: -20 % in a weapon, -15 % in an armour or a shield, summed with the others
        let with_hel = |code| socketed(item(code, NORMAL), vec![item("r15", NORMAL)]);
        // 7p7 (War Pike): 165 - 33 and 106 - 21.2
        assert_eq!(attributes(&with_hel("7p7")), (Some(132), Some(85)));
        // uap (Shako): 50 - 7.5; uit (Monarch): 156 - 23.4
        assert_eq!(attributes(&with_hel("uap")), (Some(43), None));
        assert_eq!(attributes(&with_hel("uit")), (Some(133), None));
        // two Hel and a jewel of -5 % in a War Pike, -45 %: 165 - 74.25 and 106 - 47.7
        let jewel = Item {
            stats: vec![stat(ITEM_REQ_PERCENT, -5)],
            ..item("jew", MAGIC)
        };
        let hel = || item("r15", NORMAL);
        let pike = socketed(item("7p7", NORMAL), vec![hel(), jewel, hel()]);
        assert_eq!(attributes(&pike), (Some(91), Some(59)));
    }

    #[tag(unit)]
    #[test]
    fn the_required_class_is_that_of_the_type_of_the_base_named_in_the_language() {
        let class = |code, language| {
            ItemDescriber::game(GameKind::Warlock)
                .describe_item(&item(code, NORMAL), 50, language)
                .required_class
        };
        let required = |id, name: &str| {
            Some(RequiredClass {
                id,
                name: name.to_owned(),
            })
        };
        // am1 (Stag Bow): abow, Amazon; ob1 (Eagle Orb): orb, Sorceress; uap (Shako): none
        assert_eq!(class("am1", En), required(0, "Amazon"));
        assert_eq!(class("am1", Fr), required(0, "Amazone"));
        assert_eq!(class("ob1", En), required(1, "Sorceress"));
        assert_eq!(class("uap", En), None);
        assert_eq!(
            serde_json::to_value(class("ob1", Fr)).expect("serializable"),
            serde_json::json!({ "id": 1, "name": "Sorcière" })
        );
    }

    #[tag(unit)]
    #[test]
    fn a_known_set_item_gives_its_set_and_its_identifier() {
        let (en, fr) = both(&set_item("xtg", MAVINAS_ICY_CLUTCH));
        let expected = (
            Some(MAVINAS_BATTLE_HYMN.to_owned()),
            Some(i32::from(MAVINAS_ICY_CLUTCH)),
            None,
        );
        assert_eq!((en.set_key, en.set_item_id, en.unique_id), expected);
        assert_eq!((fr.set_key, fr.set_item_id, fr.unique_id), expected);
    }

    #[tag(unit)]
    #[test]
    fn only_a_known_row_of_its_quality_gives_an_identifier() {
        let none = (None, None, None);
        let cases = [
            (
                unique("uap", HARLEQUIN_CREST),
                (None, None, Some(i32::from(HARLEQUIN_CREST))),
            ),
            (set_item("xtg", UNKNOWN), none.clone()),
            (unique("uap", UNKNOWN), none.clone()),
            // unique 92 is Victors Silk, not the set item 92: the quality chooses the table
            (
                unique("xtg", MAVINAS_ICY_CLUTCH),
                (None, None, Some(i32::from(MAVINAS_ICY_CLUTCH))),
            ),
            (set_item("uap", HARLEQUIN_CREST), none.clone()),
            (item("uap", MAGIC), none),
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
                "{} {:?}",
                item.code,
                item.quality
            );
        }
    }

    #[tag(unit)]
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
                ..item("tbk", NORMAL)
            };
            assert_eq!(
                english(&tome).quantity,
                expected,
                "{stack_size:?} {quantity:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn the_equipment_slots_are_those_that_accept_the_type_of_the_base() {
        let hands = vec![4, 5, 11, 12];
        let cases = [
            // Harlequin Crest
            (unique("uap", HARLEQUIN_CREST), vec![1]),
            (item("amu", MAGIC), vec![2]),
            (item("rin", MAGIC), vec![6, 7]),
            (item("crs", NORMAL), hands.clone()),
            (item("amb", NORMAL), hands.clone()),
            (item("buc", NORMAL), hands),
            (item("cm3", MAGIC), vec![]),
            (item("r30", NORMAL), vec![]),
            (item("gpy", NORMAL), vec![]),
        ];
        for (item, equip_slots) in cases {
            assert_eq!(english(&item).equip_slots, equip_slots, "{}", item.code);
        }
    }

    #[tag(unit)]
    #[test]
    fn the_picture_variant_is_kept() {
        for graphic in [None, Some(0), Some(2)] {
            let charm = Item {
                graphic,
                ..item("cm1", MAGIC)
            };
            assert_eq!(english(&charm).graphic, graphic, "{graphic:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_properties_describe_the_item_and_runeword_stats_together_at_the_character_level() {
        let bow = Item {
            flags: ItemFlags::new(FLAG_IDENTIFIED | FLAG_RUNEWORD),
            stats: vec![stat(STRENGTH, 10), stat(ITEM_ARMOR_PERLEVEL, 12)],
            runeword_stats: vec![stat(STRENGTH, 5)],
            ..item("amb", NORMAL)
        };
        let describer = ItemDescriber::game(GameKind::Warlock);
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

    #[tag(unit)]
    #[test]
    fn the_set_bonuses_follow_one_another_list_after_list() {
        let gauntlets = Item {
            set_bonus_stats: vec![vec![stat(DEXTERITY, 15)], vec![stat(STRENGTH, 10)]],
            ..set_item("xtg", MAVINAS_ICY_CLUTCH)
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

    #[tag(unit)]
    #[test]
    fn the_socketed_items_are_described_in_the_order_of_the_sockets() {
        let rune = |code: &str, x: u16| Item {
            x,
            ..item(code, NORMAL)
        };
        let jewel = Item {
            x: 1,
            stats: vec![stat(ITEM_ARMOR_PERLEVEL, 12)],
            ..item("jew", MAGIC)
        };
        let bow = Item {
            flags: ItemFlags::new(FLAG_IDENTIFIED | FLAG_RUNEWORD),
            total_sockets: 4,
            socketed: vec![rune("r28", 3), rune("r11", 0), jewel, rune("r13", 2)],
            ..item("amb", NORMAL)
        };
        let describer = ItemDescriber::game(GameKind::Warlock);
        let socketed = describer.describe_item(&bow, 20, Fr).socketed;
        let names: Vec<&str> = socketed.iter().map(|child| child.name.as_str()).collect();
        assert_eq!(names, ["Rune Amn", "Joyau", "Rune Shael", "Rune Lo"]);
        assert_eq!(socketed[0].level_req, Some(25));
        assert_eq!(
            socketed[1].properties,
            texts(&["+30 à la défense (Selon niv. du perso.)"])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_socketed_gem_adds_its_properties_to_those_of_its_holder() {
        // the Harlequin Crest of the golden `character-Eikar.json`: 50% + the 24% of a
        // Perfect Topaz in a helm
        let crest = socketed(
            Item {
                stats: vec![stat(ITEM_MAGICBONUS, 50)],
                ..unique("uap", HARLEQUIN_CREST)
            },
            vec![item("gpy", NORMAL)],
        );
        let (en, fr) = both(&crest);
        assert_eq!(
            (en.properties, fr.properties),
            (
                texts(&["74% Better Chance of Getting Magic Items"]),
                texts(&["74% de chances suppl. d’obtenir des objets magiques"])
            )
        );
        assert_eq!(en.socketed.len(), 1);
    }

    #[tag(unit)]
    #[test]
    fn a_socketed_rune_adds_its_properties_by_the_kind_of_its_holder() {
        // Ral: 5-30 fire damage in a weapon, 30% fire resistance in a shield or an armour
        let sword = socketed(item("crs", NORMAL), vec![item("r08", NORMAL)]);
        let shield = socketed(item("lrg", NORMAL), vec![item("r08", NORMAL)]);
        assert_eq!(
            (english(&sword).properties, english(&shield).properties),
            (
                texts(&["Adds 5-30 fire damage"]),
                texts(&["Fire Resist +35%"])
            )
        );
    }

    /// Checked in the game for a Trident with Tal and a Perfect Emerald, its first case.
    #[tag(unit)]
    #[test]
    fn the_poisons_of_one_item_add_up_over_the_mean_of_their_lengths() {
        // Tal: 154 per frame in 256ths over 125 frames; Perfect Emerald: 143 over 179
        let (tal, emerald) = (|| item("r07", NORMAL), || item("gpg", NORMAL));
        // of Blight (`magicsuffix.txt`): 24 over 75
        let of_blight = |code| Item {
            stats: vec![
                stat(POISONMINDAM, 24),
                stat(POISONMAXDAM, 24),
                stat(POISONLENGTH, 75),
            ],
            ..item(code, MAGIC)
        };
        let cases = [
            // 297 × 152 / 256 = 176.3
            (
                socketed(item("tri", NORMAL), vec![tal(), emerald()]),
                "+176 poison damage over 6 seconds",
            ),
            // 178 × 100 / 256 = 69.5
            (
                socketed(of_blight("tri"), vec![tal()]),
                "+70 poison damage over 4 seconds",
            ),
            // the mean is 126.3, 126 in whole frames: 321 × 126 / 256 = 157.99
            (
                socketed(of_blight("tri"), vec![tal(), emerald()]),
                "+158 poison damage over 5 seconds",
            ),
        ];
        for (trident, line) in cases {
            assert_eq!(english(&trident).properties, texts(&[line]));
        }
    }

    #[tag(unit)]
    #[test]
    fn a_runeword_adds_the_properties_of_its_runes() {
        let sword = Item {
            flags: ItemFlags::new(FLAG_IDENTIFIED | FLAG_RUNEWORD),
            runeword_stats: vec![stat(STRENGTH, 5)],
            ..socketed(item("crs", NORMAL), vec![item("r08", NORMAL)])
        };
        assert_eq!(
            english(&sword).properties,
            texts(&["Adds 5-30 fire damage", "+5 to Strength"])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_socketed_jewel_adds_its_stats_to_its_holder_and_keeps_its_own() {
        let jewel = Item {
            stats: vec![stat(STRENGTH, 10)],
            ..item("jew", MAGIC)
        };
        let cap = socketed(
            Item {
                stats: vec![stat(STRENGTH, 5)],
                ..item("cap", NORMAL)
            },
            vec![jewel],
        );
        let described = english(&cap);
        assert_eq!(described.properties, texts(&["+15 to Strength"]));
        assert_eq!(
            described.socketed[0].properties,
            texts(&["+10 to Strength"])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_set_is_named_in_the_language_and_an_unknown_set_by_its_key() {
        let describer = ItemDescriber::game(GameKind::Warlock);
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

    #[tag(unit)]
    #[test]
    fn the_members_of_a_set_are_listed_in_the_order_of_the_game_and_an_unknown_set_has_none() {
        let describer = ItemDescriber::game(GameKind::Warlock);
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
                    "Armures de corps"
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
