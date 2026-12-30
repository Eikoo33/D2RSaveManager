//! The codec tables of both kinds of game: `donnees/codec/105/` (Reign of the Warlock, the
//! tables every save of version 104 and later is read with) and `donnees/codec/105-expansion/`
//! (the Expansion). A save is read with the tables of its version only: these tests check that
//! the Expansion gives every field of a save the same width, so that one set of reading tables
//! serves both kinds of game. Only the description columns may differ.

use d2r_game_data::txt_table::TxtTable;
use d2r_test_tag::tag;

/// One table, in the folder of each kind of game.
struct Table {
    name: &'static str,
    expansion: &'static str,
    warlock: &'static str,
}

macro_rules! table {
    ($name:literal) => {
        Table {
            name: $name,
            expansion: include_str!(concat!("../donnees/codec/105-expansion/", $name, ".txt")),
            warlock: include_str!(concat!("../donnees/codec/105/", $name, ".txt")),
        }
    };
}

fn table(name: &str) -> Table {
    [
        table!("itemstatcost"),
        table!("itemtypes"),
        table!("weapons"),
        table!("armor"),
        table!("misc"),
    ]
    .into_iter()
    .find(|table| table.name == name)
    .expect(name)
}

/// The columns `d2r-game-data` and `d2r-core` read in each table.
const READ: [(&str, &[&str]); 5] = [
    (
        "itemstatcost",
        &[
            "*ID",
            "ID",
            "Save Bits",
            "Save Add",
            "Save Param Bits",
            "CSvBits",
            "Stat",
            "descpriority",
            "descfunc",
            "descstrpos",
            "descstrneg",
            "descstr2",
            "dgrp",
            "dgrpfunc",
            "dgrpstrpos",
            "dgrpstr2",
            "op",
            "op param",
            "op stat1",
        ],
    ),
    (
        "itemtypes",
        &[
            "Code",
            "Equiv1",
            "Equiv2",
            "UICategory",
            "BodyLoc1",
            "BodyLoc2",
            "Class",
        ],
    ),
    ("weapons", ITEM_COLUMNS),
    ("armor", ITEM_COLUMNS),
    ("misc", ITEM_COLUMNS),
];

const ITEM_COLUMNS: &[&str] = &[
    "code",
    "type",
    "stackable",
    "quest",
    "questdiffcheck",
    "namestr",
    "levelreq",
    "reqstr",
    "reqdex",
    "2handed",
    "1or2handed",
    "mindam",
    "maxdam",
    "2handmindam",
    "2handmaxdam",
    "minmisdam",
    "maxmisdam",
    "StrBonus",
    "DexBonus",
    "minac",
    "maxac",
    "durability",
    "invwidth",
    "invheight",
    "normcode",
    "ubercode",
    "ultracode",
    "gemsockets",
];

/// The names of the header, in lower case, as `TxtTable` reads them.
fn header(text: &str) -> Vec<String> {
    let first = text.lines().next().unwrap_or_default();
    first
        .split('\t')
        .map(|name| name.trim().to_lowercase())
        .collect()
}

/// For each row of the Expansion whose `key` cell is filled: the cells of `columns` that differ
/// in the row of the same key in Reign of the Warlock, or the key when no row has it.
fn differences(name: &str, key: &str, columns: &[&str]) -> Vec<String> {
    let table = table(name);
    let expansion = TxtTable::parse(table.expansion);
    let warlock = TxtTable::parse(table.warlock);
    let mut differences = Vec::new();
    for row in (0..expansion.size()).filter(|&row| !expansion.get(row, key).is_empty()) {
        let value = expansion.get(row, key);
        let Some(same) = (0..warlock.size()).find(|&other| warlock.get(other, key) == value) else {
            differences.push(format!("{name} {value}: missing"));
            continue;
        };
        for column in columns {
            let (mine, theirs) = (expansion.get(row, column), warlock.get(same, column));
            if mine != theirs {
                differences.push(format!("{name} {value} {column}: {mine} / {theirs}"));
            }
        }
    }
    differences
}

#[tag(integration)]
#[test]
fn every_column_read_is_in_both_kinds_of_game_or_in_neither() {
    // A column missing from a table reads as empty: `ID` (the identifier is `*ID`), the damage
    // and hand columns of `armor.txt` and `misc.txt`, the defense columns of `weapons.txt` and
    // `misc.txt`, and `durability` of `misc.txt`.
    let mut one_kind = Vec::new();
    for (name, columns) in READ {
        let table = table(name);
        let [expansion, warlock] = [table.expansion, table.warlock].map(header);
        one_kind.extend(
            columns
                .iter()
                .map(|column| column.to_lowercase())
                .filter(|column| expansion.contains(column) != warlock.contains(column))
                .map(|column| format!("{name}: {column}")),
        );
    }
    assert_eq!(one_kind, Vec::<String>::new());
}

#[tag(integration)]
#[test]
fn every_stat_of_the_expansion_is_saved_with_the_widths_of_reign_of_the_warlock() {
    // Compared row by row: two rows share the `*ID` 213, the reader keeps the last one.
    let table = table("itemstatcost");
    let [expansion, warlock] = [table.expansion, table.warlock].map(TxtTable::parse);
    assert_eq!([expansion.size(), warlock.size()], [368, 368]);
    let widths = [
        "*ID",
        "Stat",
        "Save Bits",
        "Save Add",
        "Save Param Bits",
        "CSvBits",
    ];
    let differences: Vec<_> = (0..expansion.size())
        .flat_map(|row| widths.map(|column| (row, column)))
        .filter(|&(row, column)| expansion.get(row, column) != warlock.get(row, column))
        .collect();
    assert_eq!(differences, []);
}

#[tag(integration)]
#[test]
fn every_base_of_the_expansion_is_read_like_in_reign_of_the_warlock() {
    // A base of Reign of the Warlock only keeps its code in the Expansion, with no type.
    let read = ["type", "stackable", "quest", "questdiffcheck"];
    for name in ["weapons", "armor", "misc"] {
        let table = table(name);
        let expansion = TxtTable::parse(table.expansion);
        let kept: Vec<_> = (0..expansion.size())
            .filter(|&row| expansion.get(row, "type").is_empty())
            .map(|row| expansion.get(row, "code").to_owned())
            .collect();
        let differences = differences(name, "code", &read);
        let unexpected: Vec<_> = differences
            .iter()
            .filter(|line| {
                !kept
                    .iter()
                    .any(|code| line.starts_with(&format!("{name} {code} ")))
            })
            .collect();
        assert_eq!(unexpected, Vec::<&String>::new(), "{name}");
    }
}

#[tag(integration)]
#[test]
fn every_item_type_of_the_expansion_has_the_parents_of_reign_of_the_warlock() {
    assert_eq!(
        differences("itemtypes", "Code", &["Equiv1", "Equiv2"]),
        Vec::<String>::new()
    );
}

#[tag(integration)]
#[test]
fn indestructible_comes_before_chance_to_cast_in_reign_of_the_warlock_only() {
    // The lines of a card are sorted by decreasing `descpriority`, the equal ones keeping the
    // order of the stats: in the Expansion, "Indestructible" and "x% chance to cast…" are equal.
    let priorities = |text| {
        let table = TxtTable::parse(text);
        [
            "item_indesctructible",
            "item_skillonhit",
            "item_skillonattack",
        ]
        .map(|stat| {
            let row = (0..table.size()).find(|&row| table.get(row, "Stat") == stat);
            table.get_int(row.expect(stat), "descpriority")
        })
    };
    let table = table("itemstatcost");
    assert_eq!(priorities(table.expansion), [160, 160, 160]);
    assert_eq!(priorities(table.warlock), [160, 158, 158]);
}
