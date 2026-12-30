//! Codec tables of a save version: what binary reading must know about stats (bit widths)
//! and base items (families that change the bits that follow). The game files of a version
//! are parsed on first use.

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::codec_sources::{
    CodecSources, ItemTypes, SOURCES_97, SOURCES_99, SOURCES_105, STAT_COUNT, stat_id,
};
use crate::txt_table::TxtTable;

/// What reading must know about a stat.
#[derive(Debug, PartialEq)]
pub struct StatDefinition {
    /// Width of the value in an item (`Save Bits`).
    pub save_bits: u32,
    /// Offset subtracted from the value read (`Save Add`).
    pub save_add: i32,
    /// Width of the parameter in an item (`Save Param Bits`).
    pub save_param_bits: u32,
    /// Width of the value in the character's stats (`CSvBits`).
    pub character_bits: u32,
}

/// What reading must know about a base item, from its type and its columns.
#[derive(Debug, Default, PartialEq)]
pub struct ItemBase {
    /// Type descending from `armo`.
    pub armor: bool,
    /// Type descending from `weap`.
    pub weapon: bool,
    /// Type descending from `gold`.
    pub gold: bool,
    /// Non-zero `stackable` column.
    pub stackable: bool,
    /// Type descending from `char`.
    pub charm: bool,
    /// Type descending from `body`.
    pub body_part: bool,
    /// Type descending from `play`.
    pub player_part: bool,
    /// Type descending from `scro` or from `book`.
    pub scroll_or_book: bool,
    /// Non-zero `quest` column.
    pub quest: bool,
    /// Non-zero `questdiffcheck` column.
    pub quest_difficulty: bool,
}

static TABLES_97: LazyLock<CodecTables> = LazyLock::new(|| CodecTables::parse(&SOURCES_97));
static TABLES_99: LazyLock<CodecTables> = LazyLock::new(|| CodecTables::parse(&SOURCES_99));
static TABLES_105: LazyLock<CodecTables> = LazyLock::new(|| CodecTables::parse(&SOURCES_105));

/// Codec tables of a save version.
pub struct CodecTables {
    stats: [Option<StatDefinition>; STAT_COUNT],
    items: HashMap<String, ItemBase>,
}

impl CodecTables {
    /// Tables of the save version: up to 98, those of 97; up to 103, those of 99; beyond,
    /// those of 105.
    pub fn for_version(version: u32) -> &'static CodecTables {
        match version {
            0..=98 => LazyLock::force(&TABLES_97),
            99..=103 => LazyLock::force(&TABLES_99),
            _ => LazyLock::force(&TABLES_105),
        }
    }

    /// Parses the game files.
    pub fn parse(sources: &CodecSources<'_>) -> CodecTables {
        CodecTables {
            stats: parse_stats(sources.itemstatcost),
            items: parse_items(sources),
        }
    }

    /// Definition of stat `id`, `None` when no row has this identifier.
    pub fn stat(&self, id: u32) -> Option<&StatDefinition> {
        self.stats.get(id as usize).and_then(Option::as_ref)
    }

    /// Base item of the code (without spaces), `None` when no row has this code.
    pub fn item(&self, code: &str) -> Option<&ItemBase> {
        self.items.get(code)
    }
}

/// One definition per identifier, taken from `*ID`, else `ID`, else the row number; the
/// last row of an identifier wins. An identifier outside 0..512 panics: the embedded files
/// have none.
fn parse_stats(itemstatcost: &str) -> [Option<StatDefinition>; STAT_COUNT] {
    let table = TxtTable::parse(itemstatcost);
    let mut stats = std::array::from_fn(|_| None);
    for row in 0..table.size() {
        stats[stat_id(&table, row) as usize] = Some(StatDefinition {
            save_bits: table.get_int(row, "Save Bits") as u32,
            save_add: table.get_int(row, "Save Add"),
            save_param_bits: table.get_int(row, "Save Param Bits") as u32,
            character_bits: table.get_int(row, "CSvBits") as u32,
        });
    }
    stats
}

/// Items of `weapons`, `armor` then `misc`: the first code wins, rows without a code are
/// ignored. The families come from the descendants of the root types.
fn parse_items(sources: &CodecSources<'_>) -> HashMap<String, ItemBase> {
    let types = ItemTypes::parse(sources.itemtypes);
    let [
        armors,
        weapons,
        golds,
        charms,
        bodies,
        players,
        scrolls,
        books,
    ] = [
        "armo", "weap", "gold", "char", "body", "play", "scro", "book",
    ]
    .map(|root| types.descendants(root));
    let mut items = HashMap::new();
    for source in [sources.weapons, sources.armor, sources.misc] {
        let table = TxtTable::parse(source);
        for row in 0..table.size() {
            let code = table.get(row, "code");
            if code.is_empty() {
                continue;
            }
            let item_type = table.get(row, "type");
            items.entry(code.to_owned()).or_insert_with(|| ItemBase {
                armor: armors.contains(item_type),
                weapon: weapons.contains(item_type),
                gold: golds.contains(item_type),
                stackable: table.get_int(row, "stackable") != 0,
                charm: charms.contains(item_type),
                body_part: bodies.contains(item_type),
                player_part: players.contains(item_type),
                scroll_or_book: scrolls.contains(item_type) || books.contains(item_type),
                quest: table.get_int(row, "quest") != 0,
                quest_difficulty: table.get_int(row, "questdiffcheck") != 0,
            });
        }
    }
    items
}

#[cfg(test)]
mod tests {
    use super::{CodecTables, ItemBase, StatDefinition};
    use crate::codec_sources::CodecSources;
    use std::ptr;

    use d2r_test_tag::tag;

    fn stat(
        save_bits: u32,
        save_add: i32,
        save_param_bits: u32,
        character_bits: u32,
    ) -> StatDefinition {
        StatDefinition {
            save_bits,
            save_add,
            save_param_bits,
            character_bits,
        }
    }

    /// Tables written for a test: `types` and the three item files have the columns `code`
    /// (`Code`), `type`, `Equiv1`, `Equiv2`, `stackable`, `quest`, `questdiffcheck`.
    fn tables(
        itemstatcost: &str,
        itemtypes: &str,
        weapons: &str,
        armor: &str,
        misc: &str,
    ) -> CodecTables {
        CodecTables::parse(&CodecSources {
            itemstatcost,
            itemtypes,
            weapons,
            armor,
            misc,
        })
    }

    const TYPES: &str = "Code\tEquiv1\tEquiv2\nweap\t\t\narmo\t\t\ngold\t\t\n";
    const NO_ITEMS: &str = "code\ttype\n";

    #[tag(unit)]
    #[test]
    fn picks_the_tables_by_version() {
        let v97 = CodecTables::for_version(97);
        let v99 = CodecTables::for_version(99);
        let v105 = CodecTables::for_version(105);
        assert!(ptr::eq(CodecTables::for_version(0), v97));
        assert!(ptr::eq(CodecTables::for_version(98), v97));
        assert!(ptr::eq(CodecTables::for_version(103), v99));
        assert!(ptr::eq(CodecTables::for_version(104), v105));
        assert!(ptr::eq(CodecTables::for_version(u32::MAX), v105));
        // fireresist: 8 bits and +50 in 97, 9 bits and +200 afterwards
        assert_eq!(v97.stat(39), Some(&stat(8, 50, 0, 0)));
        assert_eq!(v99.stat(39), Some(&stat(9, 200, 0, 0)));
        // « Old Book » (wa1) only exists from 105 on; item_noconsume (205) from 99 on
        assert_eq!(v97.stat(205), Some(&stat(0, 0, 0, 0)));
        assert_eq!(v99.stat(205), Some(&stat(7, 0, 0, 0)));
        assert!(v99.item("wa1").is_none());
        assert!(v105.item("wa1").is_some());
    }

    #[tag(unit)]
    #[test]
    fn reads_the_stat_definitions_of_the_game_tables() {
        for version in [97, 99, 105] {
            let tables = CodecTables::for_version(version);
            // strength, experience, item_charged_skill, item_nonclassskill
            assert_eq!(tables.stat(0), Some(&stat(8, 32, 0, 10)), "v{version}");
            assert_eq!(tables.stat(13), Some(&stat(0, 0, 0, 32)), "v{version}");
            assert_eq!(tables.stat(204), Some(&stat(16, 0, 16, 0)), "v{version}");
            assert_eq!(tables.stat(97), Some(&stat(6, 0, 9, 0)), "v{version}");
        }
        // in 105, identifier 367 (heraldtier) exists
        assert_eq!(
            CodecTables::for_version(105).stat(367),
            Some(&stat(0, 0, 0, 0))
        );
    }

    #[tag(unit)]
    #[test]
    fn takes_the_identifier_from_star_id_then_id_then_the_row_number() {
        let items = NO_ITEMS;
        let t = tables(
            "*ID\tID\tSave Bits\n5\t9\t1\n\t9\t2\nx\t\t3\n",
            TYPES,
            items,
            items,
            items,
        );
        assert_eq!(t.stat(5), Some(&stat(1, 0, 0, 0)));
        assert_eq!(t.stat(9), Some(&stat(2, 0, 0, 0)));
        assert_eq!(t.stat(2), Some(&stat(3, 0, 0, 0)));
        let t = tables("Save Bits\n1\n2\n", TYPES, items, items, items);
        assert_eq!(t.stat(0), Some(&stat(1, 0, 0, 0)));
        assert_eq!(t.stat(1), Some(&stat(2, 0, 0, 0)));
    }

    #[tag(unit)]
    #[test]
    fn the_last_row_of_an_identifier_wins() {
        let items = NO_ITEMS;
        let t = tables("ID\tSave Bits\n4\t1\n4\t2\n", TYPES, items, items, items);
        assert_eq!(t.stat(4), Some(&stat(2, 0, 0, 0)));
    }

    #[tag(unit)]
    #[test]
    fn reads_the_item_bases_of_the_game_tables() {
        let default = ItemBase::default;
        for version in [97, 99, 105] {
            let tables = CodecTables::for_version(version);
            let item = |code| tables.item(code).unwrap();
            // Shako, Hand Axe, Ber
            assert_eq!(
                item("uap"),
                &ItemBase {
                    armor: true,
                    ..default()
                },
                "v{version}"
            );
            assert_eq!(
                item("hax"),
                &ItemBase {
                    weapon: true,
                    ..default()
                },
                "v{version}"
            );
            assert_eq!(item("r30"), &default(), "v{version}");
            // gold, arrows, town portal tome
            assert_eq!(
                item("gld"),
                &ItemBase {
                    gold: true,
                    stackable: true,
                    ..default()
                }
            );
            assert_eq!(
                item("aqv"),
                &ItemBase {
                    stackable: true,
                    ..default()
                }
            );
            assert_eq!(
                item("tbk"),
                &ItemBase {
                    scroll_or_book: true,
                    stackable: true,
                    ..default()
                }
            );
            // small charm, identify scroll, ear, heart
            assert_eq!(
                item("cm1"),
                &ItemBase {
                    charm: true,
                    ..default()
                }
            );
            assert_eq!(
                item("isc"),
                &ItemBase {
                    scroll_or_book: true,
                    ..default()
                }
            );
            assert_eq!(
                item("ear"),
                &ItemBase {
                    player_part: true,
                    ..default()
                }
            );
            assert_eq!(
                item("hrt"),
                &ItemBase {
                    body_part: true,
                    ..default()
                }
            );
            // Horadric Cube (quest without difficulty), Wirt's Leg (quest weapon), Book of Skill
            assert_eq!(
                item("box"),
                &ItemBase {
                    quest: true,
                    ..default()
                }
            );
            assert_eq!(
                item("leg"),
                &ItemBase {
                    weapon: true,
                    quest: true,
                    quest_difficulty: true,
                    ..default()
                }
            );
            assert_eq!(
                item("ass"),
                &ItemBase {
                    quest: true,
                    quest_difficulty: true,
                    ..default()
                }
            );
        }
        // Old Book: an armor of 105
        assert_eq!(
            CodecTables::for_version(105).item("wa1"),
            Some(&ItemBase {
                armor: true,
                ..ItemBase::default()
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn the_first_code_wins_in_weapons_armor_misc_order() {
        let t = tables(
            "ID\n",
            TYPES,
            "code\ttype\tquest\nabc\tweap\t\n",
            "code\ttype\nabc\tarmo\ndef\tarmo\n",
            "code\ttype\tquest\nabc\tgold\t\ndef\tgold\t\nghi\t\t1\nghi\t\t0\n",
        );
        assert_eq!(
            t.item("abc"),
            Some(&ItemBase {
                weapon: true,
                ..ItemBase::default()
            })
        );
        assert_eq!(
            t.item("def"),
            Some(&ItemBase {
                armor: true,
                ..ItemBase::default()
            })
        );
        assert_eq!(
            t.item("ghi"),
            Some(&ItemBase {
                quest: true,
                ..ItemBase::default()
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn the_families_come_from_the_descendants_of_their_root_types() {
        let types = "Code\tEquiv1\tEquiv2\n\
                     axe\tweap\t\n\
                     mail\tarmo\t\n\
                     scha\tchar\t\n\
                     tome\tbook\t\n";
        let t = tables(
            "ID\n",
            types,
            "code\ttype\na\taxe\nc\tmisc\n",
            "code\ttype\nd\tmail\n",
            "code\ttype\ne\t\nf\tscha\ng\ttome\nh\tscro\ni\tbody\nj\tplay\nk\tgold\n",
        );
        let default = ItemBase::default;
        let family = |code, expected| assert_eq!(t.item(code), Some(&expected), "{code}");
        family(
            "a",
            ItemBase {
                weapon: true,
                ..default()
            },
        );
        family("c", default());
        family(
            "d",
            ItemBase {
                armor: true,
                ..default()
            },
        );
        family("e", default());
        family(
            "f",
            ItemBase {
                charm: true,
                ..default()
            },
        );
        for code in ["g", "h"] {
            family(
                code,
                ItemBase {
                    scroll_or_book: true,
                    ..default()
                },
            );
        }
        family(
            "i",
            ItemBase {
                body_part: true,
                ..default()
            },
        );
        family(
            "j",
            ItemBase {
                player_part: true,
                ..default()
            },
        );
        family(
            "k",
            ItemBase {
                gold: true,
                ..default()
            },
        );
    }

    #[tag(unit)]
    #[test]
    fn reads_the_numeric_columns_of_items() {
        let t = tables(
            "ID\n",
            TYPES,
            NO_ITEMS,
            NO_ITEMS,
            "code\ttype\tstackable\tquest\tquestdiffcheck\n\
             a\t\t2\t0\t0\n\
             b\t\t0\t3\t0\n\
             c\t\t\t\t1\n\
             d\t\tx\t-1\t\n",
        );
        let default = ItemBase::default;
        assert_eq!(
            t.item("a"),
            Some(&ItemBase {
                stackable: true,
                ..default()
            })
        );
        assert_eq!(
            t.item("b"),
            Some(&ItemBase {
                quest: true,
                ..default()
            })
        );
        assert_eq!(
            t.item("c"),
            Some(&ItemBase {
                quest_difficulty: true,
                ..default()
            })
        );
        assert_eq!(
            t.item("d"),
            Some(&ItemBase {
                quest: true,
                ..default()
            })
        );
    }
}
