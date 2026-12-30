//! A list, kept by hand, of what only exists in one kind of game
//! (`donnees/collection/expansion-only.txt`, `donnees/collection/reign-of-the-warlock-only.txt`):
//! the game tables do not tell it. One entry per line, its catalogue key, one space, then its
//! English name; `#` starts a comment line, blank lines are ignored.

use std::collections::HashSet;

use d2r_game_data::language::Language;

use super::Catalogue;

/// What only exists in one kind of game: catalogue keys, each checked against the catalogue of
/// the game tables.
#[derive(Debug, PartialEq)]
pub struct KindOnlyList {
    keys: HashSet<String>,
}

/// Why the list is refused, with the number of its line (from 1).
#[derive(Debug, PartialEq)]
pub enum ListError {
    /// A line without a key and a name separated by a space.
    Malformed {
        /// Number of the line.
        line: usize,
    },
    /// A key the catalogue does not hold.
    UnknownKey {
        /// Number of the line.
        line: usize,
        /// The key.
        key: String,
    },
    /// A name that is not the English name of the entry of the key.
    WrongName {
        /// Number of the line.
        line: usize,
        /// The key.
        key: String,
        /// English name of the entry in the catalogue.
        expected: String,
    },
    /// A key already listed on an earlier line.
    Duplicate {
        /// Number of the line.
        line: usize,
        /// The key.
        key: String,
    },
}

impl KindOnlyList {
    /// Reads the list `text`, each entry checked against `catalogue`, the catalogue of the game
    /// tables.
    pub fn parse(text: &str, catalogue: &Catalogue) -> Result<KindOnlyList, ListError> {
        let mut keys = HashSet::new();
        for (index, text) in text.lines().enumerate() {
            let line = index + 1;
            let text = text.trim();
            if text.is_empty() || text.starts_with('#') {
                continue;
            }
            let (key, name) = text
                .split_once(char::is_whitespace)
                .ok_or(ListError::Malformed { line })?;
            let name = name.trim();
            let entry = catalogue.entry(key).ok_or_else(|| ListError::UnknownKey {
                line,
                key: key.to_owned(),
            })?;
            let expected = entry.name.text(Language::En);
            if name != expected {
                return Err(ListError::WrongName {
                    line,
                    key: key.to_owned(),
                    expected: expected.to_owned(),
                });
            }
            if !keys.insert(key.to_owned()) {
                return Err(ListError::Duplicate {
                    line,
                    key: key.to_owned(),
                });
            }
        }
        Ok(KindOnlyList { keys })
    }

    /// Whether the list holds the key `key`.
    pub fn contains(&self, key: &str) -> bool {
        self.keys.contains(key)
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{KindOnlyList, ListError};
    use crate::collection_catalogue::{EXPANSION_ONLY_LIST, TABLES_CATALOGUE, WARLOCK_ONLY_LIST};

    fn parse(text: &str) -> Result<KindOnlyList, ListError> {
        KindOnlyList::parse(text, &TABLES_CATALOGUE)
    }

    #[tag(unit)]
    #[test]
    fn a_list_of_keys_with_their_names_comments_and_blank_lines() {
        let list = parse(
            "# a comment\n\
             \n\
             unique:408 Ars Al'Diabolos\r\n\
             \x20 set:132   Bane's Oathmaker  \n\
             runeword:coven Coven\n",
        )
        .expect("a valid list");
        assert!(list.contains("unique:408"));
        assert!(list.contains("set:132"));
        assert!(list.contains("runeword:coven"));
        assert!(!list.contains("unique:248"));
        let empty = parse("# nothing\n").expect("an empty list");
        assert!(!empty.contains("unique:408"));
    }

    #[tag(unit)]
    #[test]
    fn a_line_without_a_name_is_refused() {
        assert_eq!(
            parse("unique:408 Ars Al'Diabolos\nunique:409\n"),
            Err(ListError::Malformed { line: 2 })
        );
        assert_eq!(
            parse("unique:409   \n"),
            Err(ListError::Malformed { line: 1 })
        );
    }

    #[tag(unit)]
    #[test]
    fn a_key_the_catalogue_does_not_hold_is_refused() {
        assert_eq!(
            parse("\nunique:9999 Nothing\n"),
            Err(ListError::UnknownKey {
                line: 2,
                key: "unique:9999".to_owned(),
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn a_name_that_is_not_the_name_of_the_entry_is_refused() {
        // the identifier 408 shifted to another unique, or a typing error
        assert_eq!(
            parse("unique:408 Dreadfang\n"),
            Err(ListError::WrongName {
                line: 1,
                key: "unique:408".to_owned(),
                expected: "Ars Al'Diabolos".to_owned(),
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn a_key_listed_twice_is_refused() {
        assert_eq!(
            parse("set:132 Bane's Oathmaker\n# again\nset:132 Bane's Oathmaker\n"),
            Err(ListError::Duplicate {
                line: 3,
                key: "set:132".to_owned(),
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn the_embedded_lists_are_valid() {
        let warlock = parse(WARLOCK_ONLY_LIST).expect("the list of Reign of the Warlock is valid");
        assert!(warlock.contains("unique:419"));
        assert!(warlock.contains("unique:437"));
        assert!(warlock.contains("runeword:ritual"));
        let expansion = parse(EXPANSION_ONLY_LIST).expect("the list of the Expansion is valid");
        assert!(expansion.contains("unique:401"));
        assert!(expansion.contains("unique:406"));
        // no entry is left out of both kinds of game
        let in_both: Vec<&str> = TABLES_CATALOGUE
            .entries()
            .iter()
            .map(|entry| entry.key.as_str())
            .filter(|key| warlock.contains(key))
            .filter(|key| expansion.contains(key))
            .collect();
        assert_eq!(in_both, Vec::<&str>::new());
    }
}
