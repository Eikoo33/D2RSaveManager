//! Runewords of the game (`runes.txt`). Port of the matching part of the Java `GameData`.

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
    /// English name (`*Rune Name`).
    pub english_name: String,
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
    /// If the key of a name is not in `strings`, like the Java loading (the game files have
    /// every key).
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
                english_name: table.get(row, "*Rune Name").to_owned(),
            });
        }
        Runewords {
            runewords,
            by_string_id,
        }
    }

    /// Runeword saved as `saved_id`: the identifier of its name in the strings (D2R), else
    /// its row in `runes.txt`; `None` if unknown.
    pub fn runeword(&self, saved_id: i32) -> Option<&RunewordDef> {
        let index = match self.by_string_id.get(&i64::from(saved_id)) {
            Some(&index) => index,
            None => usize::try_from(saved_id).ok()?,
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
            "Name\t*Rune Name\n\
             Runeword1\tAncients' Pledge\n\
             Runeword2\tArmageddon\n",
            &strings,
        )
    }

    #[test]
    fn a_runeword_by_the_identifier_of_its_name() {
        assert_eq!(
            runewords().runeword(20508),
            Some(&RunewordDef {
                name_key: "Runeword2".to_owned(),
                english_name: "Armageddon".to_owned(),
            })
        );
    }

    #[test]
    fn else_a_runeword_by_its_row_in_the_table() {
        let runewords = runewords();
        let english_name = |saved_id| {
            runewords
                .runeword(saved_id)
                .map(|runeword| runeword.english_name.as_str())
        };
        assert_eq!(english_name(0), Some("Ancients' Pledge"));
        assert_eq!(english_name(1), Some("Armageddon"));
        assert_eq!(english_name(2), None);
        assert_eq!(english_name(-1), None);
    }

    #[test]
    #[should_panic(expected = "runeword name in the strings")]
    fn a_runeword_name_missing_from_the_strings_is_a_bug_of_the_tables() {
        Runewords::parse("Name\nRuneword1\n", &StringTable::parse(&["[]"]));
    }

    #[test]
    fn runewords_of_the_game() {
        let english_name = |saved_id| {
            Runewords::game()
                .runeword(saved_id)
                .map(|runeword| runeword.english_name.as_str())
        };
        assert_eq!(english_name(20507), Some("Ancients' Pledge"));
        assert_eq!(english_name(20635), Some("Spirit"));
        assert_eq!(english_name(20565), Some("Ice"));
        assert_eq!(english_name(27650), Some("Coven"));
        // Row of runes.txt, which has 181 rows.
        assert_eq!(english_name(1), Some("Armageddon"));
        assert_eq!(english_name(180), Some("Ritual"));
        assert_eq!(english_name(181), None);
        assert_eq!(english_name(-1), None);
    }
}
