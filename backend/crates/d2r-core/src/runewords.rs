//! Runewords of the game (`runes.txt`).

use std::collections::HashMap;

use d2r_game_data::game_kind::GameKind;
use d2r_game_data::per_kind::PerKind;
use d2r_game_data::skills_and_classes::SkillsAndClasses;
use d2r_game_data::string_table::StringTable;
use d2r_save::txt_table::TxtTable;

use crate::per_kind::excel;
use crate::properties::Property;
use crate::properties::columns::{PropertyColumns, numbered_properties};

/// Runewords of each kind of game, parsed on first use.
static GAME_RUNEWORDS: PerKind<Runewords> = PerKind::new(
    || {
        Runewords::parse(
            excel!("expansion", "runes"),
            StringTable::game(),
            SkillsAndClasses::game(GameKind::Expansion),
        )
    },
    || {
        Runewords::parse(
            excel!("reign-of-the-warlock", "runes"),
            StringTable::game(),
            SkillsAndClasses::game(GameKind::Warlock),
        )
    },
);

/// A runeword of `runes.txt`.
#[derive(Debug, PartialEq)]
pub struct RunewordDef {
    /// Key of the name (`Name`).
    pub name_key: String,
    /// Identifier of the name in the strings: what a save holds for the runeword (D2R).
    pub name_id: i64,
    /// Runeword the game makes (`complete`).
    pub complete: bool,
    /// Codes of its runes, in the order they go into the item (`Rune1` to `Rune6`).
    pub runes: Vec<String>,
    /// Its properties (`T1Code1` to `T1Code7`, with their `T1Param`, `T1Min` and `T1Max`), in
    /// the order of the columns, those of its runes left out. `value` is the `T1Min` of the
    /// table.
    pub properties: Vec<Property>,
}

/// Columns of a property of a runeword (`T1Code1`…).
const RUNEWORD_PROPERTY: PropertyColumns = ["T1Code", "T1Param", "T1Min", "T1Max"];

/// Runewords.
pub struct Runewords {
    runewords: Vec<RunewordDef>,
    /// Index in `runewords` by identifier of the name in the strings.
    by_string_id: HashMap<i64, usize>,
}

impl Runewords {
    /// Runewords of the kind of game `kind`, parsed on first use.
    pub fn game(kind: GameKind) -> &'static Runewords {
        GAME_RUNEWORDS.get(kind)
    }

    /// Parses the text of `runes.txt`; the keys of the names are looked up in `strings`, a
    /// skill a property names in `skills`.
    ///
    /// # Panics
    ///
    /// If the key of a name is not in `strings` (the game files have every key).
    pub fn parse(runes: &str, strings: &StringTable, skills: &SkillsAndClasses) -> Runewords {
        let table = TxtTable::parse(runes);
        let mut runewords = Vec::new();
        let mut by_string_id = HashMap::new();
        for row in 0..table.size() {
            let name_key = table.get(row, "Name");
            let string_id = strings
                .entry(name_key)
                .expect("runeword name in the strings")
                .id;
            by_string_id.insert(string_id, runewords.len());
            runewords.push(RunewordDef {
                name_key: name_key.to_owned(),
                name_id: string_id,
                complete: table.get_int(row, "complete") == 1,
                runes: (1..=6)
                    .map(|slot| table.get(row, &format!("Rune{slot}")))
                    .filter(|code| !code.is_empty())
                    .map(str::to_owned)
                    .collect(),
                properties: numbered_properties(&table, row, RUNEWORD_PROPERTY, 7, skills),
            });
        }
        Runewords {
            runewords,
            by_string_id,
        }
    }

    /// Every runeword, in the order of `runes.txt`.
    pub fn all(&self) -> &[RunewordDef] {
        &self.runewords
    }

    /// Runeword saved as `saved_id`: the identifier of its name in the strings (D2R), else
    /// its row in `runes.txt`; `None` if unknown.
    pub fn runeword(&self, saved_id: u16) -> Option<&RunewordDef> {
        let index = match self.by_string_id.get(&i64::from(saved_id)) {
            Some(&index) => index,
            None => usize::from(saved_id),
        };
        self.runewords.get(index)
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::skills_and_classes::SkillsAndClasses;
    use d2r_game_data::string_table::StringTable;
    use d2r_test_tag::tag;

    use super::{RunewordDef, Runewords};
    use crate::properties::Property;

    fn skills() -> &'static SkillsAndClasses {
        SkillsAndClasses::game(GameKind::Warlock)
    }

    fn runewords() -> Runewords {
        let strings = StringTable::parse(&[r#"[
            {"id":20507,"Key":"Runeword1","enUS":"Ancients' Pledge","frFR":""},
            {"id":20508,"Key":"Runeword2","enUS":"Armageddon","frFR":""}]"#]);
        Runewords::parse(
            "Name\tcomplete\tRune1\tRune2\tRune3\n\
             Runeword1\t1\tr31\tr06\tr08\n\
             Runeword2\t\t\t\t\n",
            &strings,
            skills(),
        )
    }

    #[tag(unit)]
    #[test]
    fn a_runeword_by_the_identifier_of_its_name() {
        assert_eq!(
            runewords().runeword(20508),
            Some(&RunewordDef {
                name_key: "Runeword2".to_owned(),
                name_id: 20508,
                complete: false,
                runes: Vec::new(),
                properties: Vec::new(),
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn every_runeword_in_the_order_of_the_table_and_whether_the_game_makes_it() {
        let runewords = runewords();
        let all: Vec<(&str, i64, bool)> = runewords
            .all()
            .iter()
            .map(|runeword| {
                (
                    runeword.name_key.as_str(),
                    runeword.name_id,
                    runeword.complete,
                )
            })
            .collect();
        assert_eq!(
            all,
            [("Runeword1", 20507, true), ("Runeword2", 20508, false)]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_runes_of_a_runeword_in_their_order() {
        let runewords = runewords();
        let runes = |saved_id| runewords.runeword(saved_id).map(|r| r.runes.clone());
        assert_eq!(
            runes(20507),
            Some(vec!["r31".into(), "r06".into(), "r08".into()])
        );
        assert_eq!(runes(20508), Some(Vec::new()));
    }

    /// Property `code` of parameter `param`, from `min` to `max`.
    fn range(code: &str, param: i32, min: i32, max: i32) -> Property {
        Property {
            code: code.to_owned(),
            param,
            value: min,
            max,
        }
    }

    #[tag(unit)]
    #[test]
    fn the_properties_of_a_runeword_in_the_order_of_the_columns() {
        let strings =
            StringTable::parse(&[r#"[{"id":20507,"Key":"Runeword1","enUS":"","frFR":""}]"#]);
        // a column left empty, a parameter that names a skill, the seventh and last property
        let runewords = Runewords::parse(
            "Name\tT1Code1\tT1Param1\tT1Min1\tT1Max1\tT1Code3\tT1Param3\tT1Min3\tT1Max3\t\
             T1Code7\tT1Param7\tT1Min7\tT1Max7\n\
             Runeword1\tdmg%\t\t200\t260\taura\tMight\t1\t3\tskilltab\t10\t2\t2\n",
            &strings,
            skills(),
        );
        assert_eq!(
            runewords.all()[0].properties,
            [
                range("dmg%", 0, 200, 260),
                range("aura", 98, 1, 3),
                range("skilltab", 10, 2, 2),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn else_a_runeword_by_its_row_in_the_table() {
        let runewords = runewords();
        let name_key = |saved_id| {
            runewords
                .runeword(saved_id)
                .map(|runeword| runeword.name_key.as_str())
        };
        assert_eq!(name_key(0), Some("Runeword1"));
        assert_eq!(name_key(1), Some("Runeword2"));
        assert_eq!(name_key(2), None);
    }

    #[tag(unit)]
    #[test]
    #[should_panic(expected = "runeword name in the strings")]
    fn a_runeword_name_missing_from_the_strings_is_a_bug_of_the_tables() {
        Runewords::parse("Name\nRuneword1\n", &StringTable::parse(&["[]"]), skills());
    }

    #[tag(unit)]
    #[test]
    fn runewords_of_the_game() {
        let name_key = |saved_id| {
            Runewords::game(GameKind::Warlock)
                .runeword(saved_id)
                .map(|runeword| runeword.name_key.as_str())
        };
        // Ancients' Pledge, Spirit, Ice and Coven
        assert_eq!(name_key(20507), Some("Runeword1"));
        assert_eq!(name_key(20635), Some("Runeword130"));
        assert_eq!(name_key(20565), Some("Runeword59"));
        assert_eq!(name_key(27650), Some("Runeword180"));
        // Row of runes.txt, which has 181 rows: Armageddon and Ritual.
        assert_eq!(name_key(1), Some("Runeword2"));
        assert_eq!(name_key(180), Some("Runeword182"));
        assert_eq!(name_key(181), None);
    }

    #[tag(unit)]
    #[test]
    fn the_runes_of_runewords_of_the_game() {
        let runes = |saved_id| {
            Runewords::game(GameKind::Warlock)
                .runeword(saved_id)
                .map(|runeword| runeword.runes.join(" "))
        };
        // Spirit (Tal Thul Ort Amn), Last Wish (six runes) and Coven (Ist Ral Io)
        assert_eq!(runes(20635).as_deref(), Some("r07 r10 r09 r11"));
        assert_eq!(runes(20575).as_deref(), Some("r31 r23 r31 r29 r31 r30"));
        assert_eq!(runes(27650).as_deref(), Some("r24 r08 r16"));
    }

    #[tag(unit)]
    #[test]
    fn the_properties_of_runewords_of_the_game() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let runeword = |saved_id| {
                let runeword = Runewords::game(kind).runeword(saved_id);
                &runeword.expect("a runeword").properties
            };
            // Fortitude: a range of life per level, without parameter
            assert!(runeword(20547).contains(&range("hp/lvl", 0, 8, 12)));
            // Insight: an aura and a skill named by the table, Meditation and Critical Strike
            assert!(runeword(20568).contains(&range("aura", 120, 12, 17)));
            assert!(runeword(20568).contains(&range("oskill", 9, 1, 6)));
            // Armageddon, a row the game does not make
            assert_eq!(runeword(20508), &[]);
        }
    }

    #[tag(unit)]
    #[test]
    fn each_kind_of_game_has_its_own_runewords() {
        // Coven: a runeword of Reign of the Warlock only, that the Expansion does not make
        let complete = |kind| {
            Runewords::game(kind)
                .runeword(27650)
                .map(|coven| coven.complete)
        };
        assert_eq!(complete(GameKind::Expansion), Some(false));
        assert_eq!(complete(GameKind::Warlock), Some(true));
    }
}
