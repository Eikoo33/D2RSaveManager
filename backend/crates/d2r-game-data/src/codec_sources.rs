//! Texts of the game files the codec tables are built from, embedded one folder per save
//! version, and what every reader of these files shares: the identifier of a stat and the
//! tree of the item types.

use std::collections::HashSet;

use crate::txt_table::TxtTable;

/// Texts of the five game files the codec tables are built from.
pub struct CodecSources<'a> {
    /// `itemstatcost.txt`.
    pub itemstatcost: &'a str,
    /// `itemtypes.txt`.
    pub itemtypes: &'a str,
    /// `weapons.txt`.
    pub weapons: &'a str,
    /// `armor.txt`.
    pub armor: &'a str,
    /// `misc.txt`.
    pub misc: &'a str,
}

/// Embedded sources of a `donnees/codec/` folder.
macro_rules! sources {
    ($folder:literal) => {
        CodecSources {
            itemstatcost: include_str!(concat!("../donnees/codec/", $folder, "/itemstatcost.txt")),
            itemtypes: include_str!(concat!("../donnees/codec/", $folder, "/itemtypes.txt")),
            weapons: include_str!(concat!("../donnees/codec/", $folder, "/weapons.txt")),
            armor: include_str!(concat!("../donnees/codec/", $folder, "/armor.txt")),
            misc: include_str!(concat!("../donnees/codec/", $folder, "/misc.txt")),
        }
    };
}

/// The five game files that read the saves of versions up to 98.
pub(crate) const SOURCES_97: CodecSources<'static> = sources!("97");

/// The five game files that read the saves of versions 99 to 103.
pub(crate) const SOURCES_99: CodecSources<'static> = sources!("99");

/// The five game files of version 105, the current game tables: the tables of the item
/// description (`codec_tables`) are built from them too.
pub(crate) const SOURCES_105: CodecSources<'static> = sources!("105");

/// The five game files of version 105 of the Expansion: the tables that describe the items of
/// a save of the Expansion (`codec_tables`) are built from them. A save of either kind of game
/// is read with [`SOURCES_105`]: both give every field the same width.
pub(crate) const SOURCES_105_EXPANSION: CodecSources<'static> = sources!("105-expansion");

/// Number of possible stat identifiers (9 bits).
pub(crate) const STAT_COUNT: usize = 512;

/// Identifier of the stat of row `row` of `itemstatcost.txt`: `*ID`, else `ID`, else the row
/// number (a cell that is empty or not numeric counts as absent).
pub(crate) fn stat_id(itemstatcost: &TxtTable, row: usize) -> i32 {
    // a table has far fewer than `i32::MAX` rows: the fallback is never taken
    let number = itemstatcost.get_int_or(row, "ID", i32::try_from(row).unwrap_or(i32::MAX));
    itemstatcost.get_int_or(row, "*ID", number)
}

/// Tree of the item types of `itemtypes.txt`: each type that has a code, with its parents
/// (`Equiv1`, `Equiv2`).
pub(crate) struct ItemTypes {
    links: Vec<(String, String, String)>,
}

impl ItemTypes {
    /// Reads `itemtypes.txt`; rows without a code are ignored.
    pub(crate) fn parse(itemtypes: &str) -> ItemTypes {
        let table = TxtTable::parse(itemtypes);
        let links = (0..table.size())
            .map(|row| {
                let column = |name| table.get(row, name).to_owned();
                (column("Code"), column("Equiv1"), column("Equiv2"))
            })
            .filter(|(code, _, _)| !code.is_empty())
            .collect();
        ItemTypes { links }
    }

    /// The type `root` and all its descendants through `Equiv1` / `Equiv2`, computed in
    /// passes: each one adds the types one of whose parents is already in the set. An
    /// incomplete pass adds at least one type, so as many passes as links are enough, cycles
    /// included (an early exit would make the mutant of its condition loop forever).
    pub(crate) fn descendants<'a>(&'a self, root: &'a str) -> HashSet<&'a str> {
        let mut set = HashSet::from([root]);
        for _ in 0..self.links.len() {
            for (code, parent1, parent2) in &self.links {
                if set.contains(parent1.as_str()) || set.contains(parent2.as_str()) {
                    set.insert(code.as_str());
                }
            }
        }
        set
    }

    /// Whether the type `item_type` is `root` or descends from it: whether `root` is among the
    /// types met by climbing the links from `item_type`, one level at a time. A chain is as long
    /// as the links at most, cycles included.
    pub(crate) fn descends_from<'a>(&'a self, item_type: &'a str, root: &str) -> bool {
        let parents = |types: &Vec<&'a str>| {
            let links = self.links.iter();
            let parents: Vec<&str> = links
                .filter(|(code, _, _)| types.contains(&code.as_str()))
                .flat_map(|(_, parent1, parent2)| [parent1.as_str(), parent2.as_str()])
                .collect();
            (!parents.is_empty()).then_some(parents)
        };
        std::iter::successors(Some(vec![item_type]), parents)
            .take(self.links.len() + 1)
            .any(|types| types.contains(&root))
    }
}

#[cfg(test)]
mod tests {
    use super::{ItemTypes, stat_id};
    use crate::txt_table::TxtTable;

    use d2r_test_tag::tag;

    #[tag(unit)]
    #[test]
    fn the_stat_identifier_is_star_id_then_id_then_the_row_number() {
        let table = TxtTable::parse("*ID\tID\n5\t9\n\t9\nx\t\n\tx\n-3\t7\n");
        let ids: Vec<_> = (0..table.size()).map(|row| stat_id(&table, row)).collect();
        assert_eq!(ids, [5, 9, 2, 3, -3]);
        let table = TxtTable::parse("Stat\nzero\none\n");
        assert_eq!([stat_id(&table, 0), stat_id(&table, 1)], [0, 1]);
    }

    #[tag(unit)]
    #[test]
    fn descendants_follow_equiv1_and_equiv2_over_several_levels() {
        // children are listed before their parents, with a cycle and a row without a code
        let types = ItemTypes::parse(
            "Code\tEquiv1\tEquiv2\n\
             axe\tmelee\t\n\
             melee\tweap\t\n\
             hybrid\tmisc\taxe\n\
             cycle1\tcycle2\t\n\
             cycle2\tcycle1\tarmo\n\
             \tweap\t\n\
             weap\t\t\n",
        );
        let descendants = |root| {
            let mut codes: Vec<_> = types.descendants(root).into_iter().collect();
            codes.sort_unstable();
            codes
        };
        // the row without a code is not a descendant
        assert_eq!(descendants("weap"), ["axe", "hybrid", "melee", "weap"]);
        assert_eq!(descendants("misc"), ["hybrid", "misc"]);
        assert_eq!(descendants("armo"), ["armo", "cycle1", "cycle2"]);
        assert_eq!(descendants("axe"), ["axe", "hybrid"]);
        // a root absent from the table is its own only descendant
        assert_eq!(descendants("zzz"), ["zzz"]);
    }

    #[tag(unit)]
    #[test]
    fn a_type_descends_from_a_root_that_a_chain_of_links_reaches() {
        // as many levels as links
        let chain = ItemTypes::parse("Code\tEquiv1\tEquiv2\naxe\tmisc\tmelee\nmelee\tweap\t\n");
        assert!(chain.descends_from("axe", "weap"));
        assert!(chain.descends_from("axe", "misc"));
        assert!(!chain.descends_from("melee", "misc"));
        assert!(!chain.descends_from("weap", "axe"));
        // a type absent from the table is only itself
        assert!(chain.descends_from("zzz", "zzz"));
        assert!(!chain.descends_from("zzz", "weap"));
        // a cycle ends
        let cycle = ItemTypes::parse("Code\tEquiv1\tEquiv2\na\tb\t\nb\ta\t\n");
        assert!(cycle.descends_from("a", "b"));
        assert!(!cycle.descends_from("a", "weap"));
    }

    #[tag(unit)]
    #[test]
    fn a_type_of_the_game_descends_from_the_roots_that_list_it() {
        let types = ItemTypes::parse(include_str!("../donnees/codec/105/itemtypes.txt"));
        let codes: Vec<&str> = types.links.iter().map(|link| link.0.as_str()).collect();
        assert!(codes.contains(&"weap"));
        // a type without a second parent has the empty one
        for root in codes.iter().chain(&[""]) {
            let listed = types.descendants(root);
            for code in &codes {
                let descends = types.descends_from(code, root);
                assert_eq!(descends, listed.contains(code), "{code} {root}");
            }
        }
    }
}
