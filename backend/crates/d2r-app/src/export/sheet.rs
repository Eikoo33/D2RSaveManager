//! Sheets of the export: the kind of an item, one sheet (an `.xlsx` tab, a CSV file) per kind.

use d2r_core::describe::described_item::DescribedItem;
use d2r_core::translations;
use d2r_game_data::codec_tables::{Category, CodecTables};
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;

/// A sheet of the export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sheet {
    /// Unique items.
    Uniques,
    /// Set items.
    Sets,
    /// Runewords, whatever the quality of their base.
    Runewords,
    /// Rare items.
    Rares,
    /// Tempered items.
    Tempered,
    /// Crafted items.
    Crafted,
    /// Magic items.
    Magic,
    /// Superior, normal and inferior items, and those of an unknown quality.
    Normal,
    /// Charms, whatever their quality.
    Charms,
    /// Runes, gems and the other materials (keys, essences, tokens, organs…).
    RunesGemsMaterials,
}

impl Sheet {
    /// The sheets, in the order of the export.
    pub const ALL: [Sheet; 10] = [
        Sheet::Uniques,
        Sheet::Sets,
        Sheet::Runewords,
        Sheet::Rares,
        Sheet::Tempered,
        Sheet::Crafted,
        Sheet::Magic,
        Sheet::Normal,
        Sheet::Charms,
        Sheet::RunesGemsMaterials,
    ];

    /// Stable key of the sheet.
    pub fn key(self) -> &'static str {
        match self {
            Sheet::Uniques => "uniques",
            Sheet::Sets => "sets",
            Sheet::Runewords => "runewords",
            Sheet::Rares => "rares",
            Sheet::Tempered => "tempered",
            Sheet::Crafted => "crafted",
            Sheet::Magic => "magic",
            Sheet::Normal => "normal",
            Sheet::Charms => "charms",
            Sheet::RunesGemsMaterials => "materials",
        }
    }

    /// Label of the sheet in `language`.
    pub fn label(self, language: Language) -> &'static str {
        let key = match self {
            Sheet::Uniques => "export.sheet.uniques",
            Sheet::Sets => "export.sheet.sets",
            Sheet::Runewords => "export.sheet.runewords",
            Sheet::Rares => "export.sheet.rares",
            Sheet::Tempered => "export.sheet.tempered",
            Sheet::Crafted => "export.sheet.crafted",
            Sheet::Magic => "export.sheet.magic",
            Sheet::Normal => "export.sheet.normal",
            Sheet::Charms => "export.sheet.charms",
            Sheet::RunesGemsMaterials => "export.sheet.materials",
        };
        translations::text(language, key)
    }

    /// Sheet of `item`, `None` for a potion or a throwing potion, never exported. The other
    /// miscellaneous items have one (the scan leaves them out of the snapshot while they are
    /// hidden). A runeword is in the runewords whatever the quality of its base, and a charm
    /// in the charms whatever its quality; runes, gems and the normal misc items (scrolls,
    /// tomes, keys, arrows and bolts, the Horadric Cube, ears, quest items, essences, tokens,
    /// organs, worldstone shards…) are materials; any other item is in the sheet of its
    /// quality, the superior, inferior and unknown qualities with the normal one. Its base is
    /// read in the tables of the kind of game `kind`.
    pub fn of(kind: GameKind, item: &DescribedItem) -> Option<Sheet> {
        let throwing_potion = CodecTables::game(kind)
            .item(&item.code)
            .is_some_and(|base| base.throwing_potion);
        if item.category == Category::Potion || throwing_potion {
            return None;
        }
        if item.runeword {
            return Some(Sheet::Runewords);
        }
        Some(match (item.category, item.quality) {
            (Category::Charm, _) => Sheet::Charms,
            (Category::Rune | Category::Gem, _) | (Category::Misc, "normal") => {
                Sheet::RunesGemsMaterials
            }
            (_, "unique") => Sheet::Uniques,
            (_, "set") => Sheet::Sets,
            (_, "rare") => Sheet::Rares,
            (_, "tempered") => Sheet::Tempered,
            (_, "crafted") => Sheet::Crafted,
            (_, "magic") => Sheet::Magic,
            _ => Sheet::Normal,
        })
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::describe::described_item::DescribedItem;
    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language::{En, Fr};
    use d2r_save::character::read_d2s;
    use d2r_save::item::{FLAG_RUNEWORD, Item, QualityData, RareAffixes, RareName};
    use d2r_save::stash::read_d2i;
    use d2r_test_tag::tag;

    use super::Sheet;

    /// Reference save of a level 95 warlock: crafted, superior, charms, cube, tome, belt potions.
    const EIKAR: &[u8] = include_bytes!("../../../../testdata/saves/Eikar.d2s");
    /// Reference save of an amazon: runeword, arrows, cube, tome, key, sets, rares, belt potions.
    const LYDIA: &[u8] = include_bytes!("../../../../testdata/saves/Lydia.d2s");
    /// Reference shared stash: gems, jewels, charms, keys of the Pandemonium.
    const STASH: &[u8] =
        include_bytes!("../../../../testdata/saves/ModernSharedStashSoftCoreV2.d2i");

    /// Row of no unique and no set item: the item keeps the name of its base.
    const NO_ROW: u16 = 4095;
    /// Rare name and affixes all absent.
    const NO_RARE_AFFIXES: RareAffixes = RareAffixes {
        name: RareName {
            first: 0,
            second: 0,
        },
        prefixes: [None; 3],
        suffixes: [None; 3],
    };
    // quality data without affix nor known row
    const INFERIOR: QualityData = QualityData::Inferior { row: None };
    const NORMAL: QualityData = QualityData::Normal { charm_affix: None };
    const SUPERIOR: QualityData = QualityData::Superior { row: 0 };
    const MAGIC: QualityData = QualityData::Magic {
        prefix: 0,
        suffix: 0,
    };
    const SET: QualityData = QualityData::Set { row: NO_ROW };
    const RARE: QualityData = QualityData::Rare(NO_RARE_AFFIXES);
    const UNIQUE: QualityData = QualityData::Unique { row: NO_ROW };
    const CRAFTED: QualityData = QualityData::Crafted(NO_RARE_AFFIXES);
    const TEMPERED: QualityData = QualityData::Tempered(NO_RARE_AFFIXES.name);

    /// Description of the item of `code`, `quality` and `flags`, the other fields at their
    /// default values.
    fn described(code: &str, quality: QualityData, flags: u32) -> DescribedItem {
        ItemDescriber::game(GameKind::Warlock).describe_item(
            &Item {
                code: code.to_owned(),
                quality,
                ..Item::new(flags)
            },
            50,
            En,
        )
    }

    fn sheet(code: &str, quality: QualityData) -> Option<Sheet> {
        Sheet::of(GameKind::Warlock, &described(code, quality, 0))
    }

    /// Name and sheet of every item of `items`, socketed ones excluded.
    fn sheets(items: &[Item]) -> Vec<(String, Option<Sheet>)> {
        items
            .iter()
            .map(|item| {
                let described = ItemDescriber::game(GameKind::Warlock).describe_item(item, 50, En);
                (
                    described.name.clone(),
                    Sheet::of(GameKind::Warlock, &described),
                )
            })
            .collect()
    }

    /// Sheet of the first item named `name` in `sheets`.
    fn of_named(sheets: &[(String, Option<Sheet>)], name: &str) -> Option<Sheet> {
        sheets
            .iter()
            .find(|(item, _)| item == name)
            .expect("item of the save")
            .1
    }

    fn character(bytes: &[u8]) -> Vec<(String, Option<Sheet>)> {
        sheets(&read_d2s(bytes).expect("reference save").items)
    }

    #[tag(unit)]
    #[test]
    fn the_sheets_have_a_stable_key_in_the_order_of_the_export() {
        assert_eq!(
            Sheet::ALL.map(Sheet::key),
            [
                "uniques",
                "sets",
                "runewords",
                "rares",
                "tempered",
                "crafted",
                "magic",
                "normal",
                "charms",
                "materials",
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_sheet_is_labelled_in_the_language_asked_for() {
        assert_eq!(
            Sheet::ALL.map(|sheet| sheet.label(En)),
            [
                "Uniques",
                "Sets",
                "Runewords",
                "Rares",
                "Tempered",
                "Crafted",
                "Magic",
                "Normal",
                "Charms",
                "Runes, gems and materials",
            ]
        );
        assert_eq!(
            Sheet::ALL.map(|sheet| sheet.label(Fr)),
            [
                "Uniques",
                "Sets",
                "Mots runiques",
                "Rares",
                "Trempés",
                "Artisanaux",
                "Magiques",
                "Normaux",
                "Charmes",
                "Runes, gemmes et matériaux",
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_miscellaneous_items_that_are_normal_misc_items_are_materials() {
        // Scroll of Town Portal, Scroll of Identify, Scroll of Knowledge, Tome of Town Portal,
        // Tome of Identify, Key, The Black Tower Key, Arrows, Bolts, Horadric Cube, Ear,
        // Scroll of Inifuss, Horadric Scroll, Mephisto's Soulstone
        for code in [
            "tsc", "isc", "0sc", "tbk", "ibk", "key", "luv", "aqv", "cqv", "box", "ear", "bks",
            "tr1", "mss",
        ] {
            assert_eq!(
                sheet(code, NORMAL),
                Some(Sheet::RunesGemsMaterials),
                "{code}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn potions_and_throwing_potions_are_never_exported() {
        // Super Healing Potion, Full Rejuvenation Potion, Stamina Potion, Antidote Potion,
        // Thawing Potion, Rancid Gas Potion, Oil Potion, Choking Gas Potion
        for code in ["hp5", "rvl", "vps", "yps", "wms", "gps", "ops", "gpm"] {
            for quality in [NORMAL, MAGIC] {
                assert_eq!(sheet(code, quality), None, "{code} {quality:?}");
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn the_quest_potions_and_the_elixirs_are_materials() {
        // Potion of Life, Malah's Potion, Elixir
        for code in ["xyz", "ice", "elx"] {
            assert_eq!(
                sheet(code, NORMAL),
                Some(Sheet::RunesGemsMaterials),
                "{code}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn magic_and_rare_quivers_are_in_the_sheet_of_their_quality() {
        for code in ["aqv", "cqv"] {
            assert_eq!(sheet(code, MAGIC), Some(Sheet::Magic), "{code}");
            assert_eq!(sheet(code, RARE), Some(Sheet::Rares), "{code}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_runeword_is_in_the_runewords_whatever_the_quality_of_its_base() {
        for quality in [NORMAL, SUPERIOR] {
            assert_eq!(
                Sheet::of(GameKind::Warlock, &described("crs", quality, FLAG_RUNEWORD)),
                Some(Sheet::Runewords),
                "{quality:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn runes_gems_and_normal_misc_items_are_materials() {
        // El rune, Perfect Topaz, Twisted Essence of Suffering, Token of Absolution,
        // Diablo's Horn, Western Worldstone Shard, Horn (body part)
        for code in ["r01", "gpy", "tes", "toa", "dhn", "xa1", "hrn"] {
            assert_eq!(
                sheet(code, NORMAL),
                Some(Sheet::RunesGemsMaterials),
                "{code}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn the_keys_of_the_pandemonium_are_materials() {
        // Key of Terror, Key of Hate, Key of Destruction
        for code in ["pk1", "pk2", "pk3"] {
            assert_eq!(
                sheet(code, NORMAL),
                Some(Sheet::RunesGemsMaterials),
                "{code}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_misc_item_of_another_quality_is_in_the_sheet_of_its_quality() {
        // built: the game makes no magic nor rare essence
        assert_eq!(sheet("tes", MAGIC), Some(Sheet::Magic));
        assert_eq!(sheet("tes", RARE), Some(Sheet::Rares));
    }

    #[tag(unit)]
    #[test]
    fn a_charm_is_in_the_charms_whatever_its_quality() {
        // Small, Large and Grand Charms
        for code in ["cm1", "cm2", "cm3"] {
            for quality in [NORMAL, MAGIC, UNIQUE] {
                assert_eq!(
                    sheet(code, quality),
                    Some(Sheet::Charms),
                    "{code} {quality:?}"
                );
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn the_other_items_are_in_the_sheet_of_their_quality() {
        // Hand Axe
        let cases = [
            (UNIQUE, Sheet::Uniques),
            (SET, Sheet::Sets),
            (RARE, Sheet::Rares),
            (TEMPERED, Sheet::Tempered),
            (CRAFTED, Sheet::Crafted),
            (MAGIC, Sheet::Magic),
            (SUPERIOR, Sheet::Normal),
            (NORMAL, Sheet::Normal),
            (INFERIOR, Sheet::Normal),
            // unknown qualities
            (QualityData::Unknown(0), Sheet::Normal),
            (QualityData::Unknown(42), Sheet::Normal),
        ];
        for (quality, expected) in cases {
            assert_eq!(sheet("hax", quality), Some(expected), "{quality:?}");
        }
    }

    #[tag(integration)]
    #[test]
    fn the_items_of_the_reference_saves_are_sorted_by_their_kind() {
        let eikar = character(EIKAR);
        let lydia = character(LYDIA);
        let stash: Vec<Item> = read_d2i(STASH)
            .into_iter()
            .flat_map(|tab| tab.items)
            .collect();
        let stash = sheets(&stash);
        let cases = [
            (&lydia, "Lycander's Aim", Some(Sheet::Uniques)),
            (&lydia, "M'avina's Caster", Some(Sheet::Sets)),
            (&lydia, "Ice", Some(Sheet::Runewords)),
            (&lydia, "Death Hold", Some(Sheet::Rares)),
            (&eikar, "Raven Noose", Some(Sheet::Crafted)),
            (
                &lydia,
                "Archer's War Gauntlets of Alacrity",
                Some(Sheet::Magic),
            ),
            (&eikar, "Superior Dark Tome", Some(Sheet::Normal)),
            (&stash, "Bone Visage", Some(Sheet::Normal)),
            (&stash, "Perfect Topaz", Some(Sheet::RunesGemsMaterials)),
            (&eikar, "Flame Rift", Some(Sheet::Charms)),
            (&eikar, "Gheed's Fortune", Some(Sheet::Charms)),
            (&stash, "Hellfire Torch", Some(Sheet::Charms)),
            (&eikar, "Small Charm of Good Luck", Some(Sheet::Charms)),
            (&stash, "Key of Terror", Some(Sheet::RunesGemsMaterials)),
            (&lydia, "Key", Some(Sheet::RunesGemsMaterials)),
            (&lydia, "Arrows", Some(Sheet::RunesGemsMaterials)),
            (&lydia, "Horadric Cube", Some(Sheet::RunesGemsMaterials)),
            (&eikar, "Horadric Cube", Some(Sheet::RunesGemsMaterials)),
            (
                &lydia,
                "Tome of Town Portal",
                Some(Sheet::RunesGemsMaterials),
            ),
            (&eikar, "Tome of Identify", Some(Sheet::RunesGemsMaterials)),
            (&lydia, "Super Healing Potion", None),
            (&eikar, "Full Rejuvenation Potion", None),
        ];
        for (items, name, expected) in cases {
            assert_eq!(of_named(items, name), expected, "{name}");
        }
    }
}
