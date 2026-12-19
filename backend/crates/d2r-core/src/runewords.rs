//! Runewords of the game (`runes.txt`).

use std::collections::HashMap;
use std::sync::LazyLock;

use d2r_save::txt_table::TxtTable;

use crate::string_table::StringTable;

/// Runewords of the game, parsed on first use.
static GAME_RUNEWORDS: LazyLock<Runewords> = LazyLock::new(|| {
    Runewords::parse(
        include_str!("../donnees/excel/runes.txt"),
        StringTable::game(),
    )
});

/// A runeword of `runes.txt`.
#[derive(Debug, PartialEq)]
pub struct RunewordDef {
    /// Key of the name (`Name`).
    pub name_key: String,
    /// Identifier of the name in the strings: what a save holds for the runeword (D2R).
    pub name_id: i64,
    /// Runeword the game makes (`complete`).
    pub complete: bool,
}

/// Runewords.
pub struct Runewords {
    runewords: Vec<RunewordDef>,
    /// Index in `runewords` by identifier of the name in the strings.
    by_string_id: HashMap<i64, usize>,
}

impl Runewords {
    /// Runewords of the game, parsed on first use.
    pub fn game() -> &'static Runewords {
        &GAME_RUNEWORDS
    }

    /// Parses the text of `runes.txt`; the keys of the names are looked up in `strings`.
    ///
    /// # Panics
    ///
    /// If the key of a name is not in `strings` (the game files have every key).
    pub fn parse(runes: &str, strings: &StringTable) -> Runewords {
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
    use super::{RunewordDef, Runewords};
    use crate::string_table::StringTable;

    fn runewords() -> Runewords {
        let strings = StringTable::parse(&[r#"[
            {"id":20507,"Key":"Runeword1","enUS":"Ancients' Pledge","frFR":""},
            {"id":20508,"Key":"Runeword2","enUS":"Armageddon","frFR":""}]"#]);
        Runewords::parse(
            "Name\tcomplete\n\
             Runeword1\t1\n\
             Runeword2\t\n",
            &strings,
        )
    }

    #[test]
    fn a_runeword_by_the_identifier_of_its_name() {
        assert_eq!(
            runewords().runeword(20508),
            Some(&RunewordDef {
                name_key: "Runeword2".to_owned(),
                name_id: 20508,
                complete: false,
            })
        );
    }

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

    #[test]
    #[should_panic(expected = "runeword name in the strings")]
    fn a_runeword_name_missing_from_the_strings_is_a_bug_of_the_tables() {
        Runewords::parse("Name\nRuneword1\n", &StringTable::parse(&["[]"]));
    }

    #[test]
    fn runewords_of_the_game() {
        let name_key = |saved_id| {
            Runewords::game()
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
}
