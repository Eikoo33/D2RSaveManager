//! The description tables of both kinds of game: `donnees/excel/expansion/` (the Expansion) and
//! `donnees/excel/reign-of-the-warlock/` (Reign of the Warlock). A save of either kind records
//! the same identifiers (row of a unique, of an affix, string of a runeword…), so a row of the
//! Expansion must mean the same thing in Reign of the Warlock; only the values of a row may
//! differ, as the patches 3.3 and 3.4 changed some of them in Reign of the Warlock only.

use d2r_game_data::txt_table::TxtTable;
use d2r_test_tag::tag;

/// One table, in the folder of each kind of game.
struct Table {
    name: &'static str,
    expansion: &'static str,
    warlock: &'static str,
    /// Columns the application reads.
    read: Vec<String>,
    /// Columns that name a row: the first one is the key a save or another table points to.
    identity: &'static [&'static str],
    /// The rows are matched by `identity[0]` (anywhere in the table) instead of their position.
    by_key: bool,
}

macro_rules! table {
    ($name:literal, read: $read:expr, identity: $identity:expr, by_key: $by_key:expr) => {
        Table {
            name: $name,
            expansion: include_str!(concat!("../donnees/excel/expansion/", $name, ".txt")),
            warlock: include_str!(concat!(
                "../donnees/excel/reign-of-the-warlock/",
                $name,
                ".txt"
            )),
            read: $read.iter().map(ToString::to_string).collect(),
            identity: $identity,
            by_key: $by_key,
        }
    };
}

/// `PCode2a` … `PMax5b`, then `FCode1` … `FMax8`: the bonuses of `sets.txt`.
fn set_bonus_columns() -> Vec<String> {
    let partial = (2..=5).flat_map(|n| [format!("P{{}}{n}a"), format!("P{{}}{n}b")]);
    let full = (1..=8).map(|n| format!("F{{}}{n}"));
    partial
        .chain(full)
        .flat_map(|pattern| ["Code", "Param", "Min", "Max"].map(|part| pattern.replace("{}", part)))
        .collect()
}

/// `code`, then `weaponMod1Code` … `shieldMod3Max`: the three socket bonuses of `gems.txt`.
fn gem_columns() -> Vec<String> {
    let mut columns = vec!["code".to_owned()];
    for kind in ["weapon", "helm", "shield"] {
        for n in 1..=3 {
            columns
                .extend(["Code", "Param", "Min", "Max"].map(|part| format!("{kind}Mod{n}{part}")));
        }
    }
    columns
}

/// `code`, then `func1`, `stat1`, `val1` … `val7`: the stats of `properties.txt`.
fn property_columns() -> Vec<String> {
    let mut columns = vec!["code".to_owned()];
    for n in 1..=7 {
        columns.extend(["func", "stat", "val"].map(|part| format!("{part}{n}")));
    }
    columns
}

/// The columns of `skills.txt` the skills and what they give to the statistics are read from.
fn skill_columns() -> Vec<String> {
    let mut columns: Vec<String> = [
        "skill",
        "*Id",
        "skilldesc",
        "charclass",
        "reqlevel",
        "reqskill1",
        "reqskill2",
        "reqskill3",
        "EType",
        "passive",
        "passivestate",
        "passiveitype",
        "passivereqweaponcount",
        "aura",
        "aurastate",
        "aurafilter",
    ]
    .map(String::from)
    .into();
    columns.extend((1..=20).map(|n| format!("Param{n}")));
    for n in 1..=14 {
        columns.extend([format!("passivestat{n}"), format!("passivecalc{n}")]);
    }
    for n in 1..=6 {
        columns.extend([format!("aurastat{n}"), format!("aurastatcalc{n}")]);
    }
    columns
}

/// The columns of `hireling.txt` the mercenaries are read from.
fn hireling_columns() -> Vec<String> {
    let mut columns: Vec<String> = [
        "Version",
        "Class",
        "Id",
        "equivalentcharclass",
        "Act",
        "Difficulty",
        "NameFirst",
        "NameLast",
        "Skill2",
        "Level",
        "Exp/Lvl",
        "Str",
        "Str/Lvl",
        "Dex",
        "Dex/Lvl",
        "HP",
        "HP/Lvl",
        "Defense",
        "Def/Lvl",
        "Level2",
        "LvlPerLvl2",
        "Dmg-Min",
        "Dmg-Max",
        "Dmg/Lvl",
    ]
    .map(String::from)
    .into();
    for element in ["Fire", "Cold", "Lightning", "Poison"] {
        columns.extend([format!("Resist{element}"), format!("Resist{element}/Lvl")]);
    }
    columns
}

/// The columns of `missiles.txt` the missiles are read from.
fn missile_columns() -> Vec<String> {
    let mut columns: Vec<String> = [
        "Missile",
        "Range",
        "Skill",
        "HitShift",
        "SrcDamage",
        "MinDamage",
        "MaxDamage",
        "EType",
        "EMin",
        "EMax",
        "EDmgSymPerCalc",
        "ELen",
    ]
    .map(String::from)
    .into();
    for step in ["MinLevDam", "MaxLevDam", "MinELev", "MaxELev"] {
        columns.extend((1..=5).map(|n| format!("{step}{n}")));
    }
    columns.extend((1..=3).map(|n| format!("ELevLen{n}")));
    columns
}

/// The 19 tables of `donnees/excel/`, with the columns their readers use.
fn tables() -> [Table; 19] {
    let runes = [
        "Name", "complete", "Rune1", "Rune2", "Rune3", "Rune4", "Rune5", "Rune6",
    ];
    let classes = [
        "class",
        "StrAllSkills",
        "StrSkillTab1",
        "StrSkillTab2",
        "StrSkillTab3",
        "StrClassOnly",
        "LifePerVitality",
        "StaminaPerVitality",
        "ManaPerMagic",
    ];
    [
        table!("uniqueitems",
            read: ["*ID", "index", "code", "lvl req", "carry1", "disableChronicle"],
            identity: &["*ID", "index", "code"], by_key: false),
        table!("setitems",
            read: ["*ID", "index", "set", "item", "lvl req", "add func", "disableChronicle"],
            identity: &["*ID", "index", "set", "item"], by_key: false),
        table!("sets", read: set_bonus_columns(), identity: &["index", "name"], by_key: false),
        table!("runes", read: runes, identity: &["Name", "*Rune Name"], by_key: false),
        table!("magicprefix", read: ["Name", "levelreq"], identity: &["Name"], by_key: false),
        table!("magicsuffix", read: ["Name", "levelreq"], identity: &["Name"], by_key: false),
        table!("automagic", read: ["Name", "levelreq"], identity: &["Name"], by_key: false),
        table!("rareprefix", read: ["name"], identity: &["name"], by_key: false),
        table!("raresuffix", read: ["name"], identity: &["name"], by_key: false),
        table!("lowqualityitems", read: ["Name"], identity: &["Name"], by_key: false),
        table!("properties", read: property_columns(), identity: &["code"], by_key: true),
        table!("gems", read: gem_columns(), identity: &["code"], by_key: false),
        table!("skills", read: skill_columns(),
            identity: &["skill", "*Id", "skilldesc", "charclass"], by_key: false),
        table!("skilldesc",
            read: ["skilldesc", "str name", "SkillPage", "SkillRow", "SkillColumn"],
            identity: &["skilldesc"], by_key: true),
        table!("charstats", read: classes, identity: &["class"], by_key: false),
        table!("experience", read: ["Level", "Amazon"], identity: &["Level"], by_key: false),
        table!("hireling", read: hireling_columns(),
            identity: &["Id", "Version", "Class", "Level"], by_key: false),
        table!("missiles", read: missile_columns(), identity: &["Missile"], by_key: false),
        table!("states", read: ["state", "group"], identity: &["state"], by_key: false),
    ]
}

/// The names of the header, in lower case, as `TxtTable` reads them.
fn header(text: &str) -> Vec<String> {
    let first = text.lines().next().unwrap_or_default();
    first
        .split('\t')
        .map(|name| name.trim().to_lowercase())
        .collect()
}

/// A separator row (`Expansion`…): only its first cell is filled.
fn separator(table: &TxtTable, row: usize, header: &[String]) -> bool {
    header
        .iter()
        .skip(1)
        .all(|column| table.get(row, column).is_empty())
}

#[tag(integration)]
#[test]
fn every_table_has_the_columns_read_in_both_kinds_of_game() {
    let mut missing = Vec::new();
    for table in tables() {
        for (kind, text) in [("expansion", table.expansion), ("warlock", table.warlock)] {
            let header = header(text);
            for column in &table.read {
                if !header.contains(&column.to_lowercase()) {
                    missing.push(format!("{kind}/{}: {column}", table.name));
                }
            }
        }
    }
    // The Chronicle came with Reign of the Warlock: the Expansion has no `disableChronicle`.
    assert_eq!(
        missing,
        [
            "expansion/uniqueitems: disableChronicle",
            "expansion/setitems: disableChronicle"
        ]
    );
}

#[tag(integration)]
#[test]
fn a_row_of_the_expansion_names_the_same_thing_in_reign_of_the_warlock() {
    let mut differences = Vec::new();
    for table in tables() {
        let expansion = TxtTable::parse(table.expansion);
        let warlock = TxtTable::parse(table.warlock);
        let expansion_header = header(table.expansion);
        let key = table.identity[0];
        for row in 0..expansion.size() {
            if table.by_key && separator(&expansion, row, &expansion_header) {
                continue;
            }
            let same = if table.by_key {
                (0..warlock.size())
                    .find(|&other| warlock.get(other, key) == expansion.get(row, key))
            } else {
                Some(row).filter(|&other| other < warlock.size())
            };
            let Some(same) = same else {
                differences.push(format!(
                    "{} row {row}: {} missing",
                    table.name,
                    expansion.get(row, key)
                ));
                continue;
            };
            // The key is the same; another cell the Expansion leaves empty is content of Reign
            // of the Warlock only.
            for column in table.identity {
                let (mine, theirs) = (expansion.get(row, column), warlock.get(same, column));
                if mine != theirs && (*column == key || !mine.is_empty()) {
                    differences.push(format!(
                        "{} row {row} {column}: {mine} / {theirs}",
                        table.name
                    ));
                }
            }
        }
    }
    // The prefix 707 is an affix of Reign of the Warlock only: its key differs, unused in the
    // Expansion.
    assert_eq!(
        differences,
        ["magicprefix row 707 Name: Tainted / TaintedAffix"]
    );
}

#[tag(integration)]
#[test]
fn the_tables_read_by_row_position_have_as_many_rows_in_both_kinds_of_game() {
    let positional = [
        "magicprefix",
        "magicsuffix",
        "automagic",
        "rareprefix",
        "raresuffix",
        "lowqualityitems",
    ];
    let sizes: Vec<_> = tables()
        .into_iter()
        .filter(|table| positional.contains(&table.name))
        .map(|table| {
            let expansion = TxtTable::parse(table.expansion).size();
            (table.name, expansion, TxtTable::parse(table.warlock).size())
        })
        .collect();
    assert_eq!(
        sizes,
        [
            ("magicprefix", 722, 722),
            ("magicsuffix", 786, 786),
            ("automagic", 44, 44),
            ("rareprefix", 46, 46),
            ("raresuffix", 155, 155),
            ("lowqualityitems", 4, 4),
        ]
    );
}

/// The cell of `column` in the row whose `key` column holds `value`.
fn cell(text: &str, key: &str, value: &str, column: &str) -> String {
    let table = TxtTable::parse(text);
    let row = (0..table.size()).find(|&row| table.get(row, key) == value);
    table.get(row.expect(value), column).to_owned()
}

/// The cells of `columns` in both kinds of game: (Expansion, Reign of the Warlock).
fn both(name: &str, key: &str, value: &str, columns: &[&str]) -> (Vec<String>, Vec<String>) {
    let table = tables()
        .into_iter()
        .find(|table| table.name == name)
        .expect(name);
    let read = |text| {
        columns
            .iter()
            .map(|column| cell(text, key, value, column))
            .collect()
    };
    (read(table.expansion), read(table.warlock))
}

#[tag(integration)]
#[test]
fn the_patches_3_3_and_3_4_change_the_required_level_of_two_uniques_in_reign_of_the_warlock_only() {
    // The Battlebranch (`*ID` 51) and The Atlantean (161).
    assert_eq!(
        both("uniqueitems", "*ID", "51", &["index", "lvl req"]),
        (
            vec!["The Battlebranch".into(), "25".into()],
            vec!["The Battlebranch".into(), "17".into()]
        )
    );
    assert_eq!(
        both("uniqueitems", "*ID", "161", &["index", "lvl req"]),
        (
            vec!["The Atlantian".into(), "42".into()],
            vec!["The Atlantian".into(), "35".into()]
        )
    );
}

#[tag(integration)]
#[test]
fn the_patches_3_3_and_3_4_change_the_full_bonuses_of_two_sets_in_reign_of_the_warlock_only() {
    let full = ["FCode5", "FMin5", "FMax5", "FCode6", "FMin6", "FMax6"];
    let (expansion, warlock) = both("sets", "index", "Angelical Raiment", &full);
    assert_eq!(expansion, ["", "", "", "", "", ""]);
    assert_eq!(warlock, ["allskills", "1", "1", "", "", ""]);
    let (expansion, warlock) = both("sets", "index", "Isenhart's Armory", &full);
    assert_eq!(expansion, ["move2", "20", "20", "", "", ""]);
    assert_eq!(warlock, ["move2", "30", "30", "balance1", "25", "25"]);
}

#[tag(integration)]
#[test]
fn summon_tainted_and_sigil_death_are_fire_skills_in_reign_of_the_warlock_only() {
    for skill in ["Summon Tainted", "Sigil Death"] {
        assert_eq!(
            both("skills", "skill", skill, &["EType"]),
            (vec![String::new()], vec!["fire".to_owned()]),
            "{skill}"
        );
    }
}
