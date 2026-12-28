//! The identifier of an item in the API, in one of three forms:
//! - an item with a game identifier (the 32-bit identifier the game gives an item when it
//!   creates it): exactly 8 lowercase hexadecimal digits, zero-padded, e.g. `1a2b3c4d`;
//! - an item whose game identifier is held by several items (a duplicated item):
//!   `<folder>/<name>#<8 hexadecimal digits>`, e.g. `/Lydia#1a2b3c4d`;
//! - a compact item (without a game identifier): `<folder>/<name>#<rank>`, the rank in decimal
//!   without padding, as [`ItemId`] writes it, e.g. `/Lydia#12`.
//!
//! After `#`, exactly 8 hexadecimal digits name a duplicated item, anything else a rank: a rank
//! never has 8 digits (a character holds far fewer than ten million items).

use std::fmt;

use crate::scan::item_id::{ItemId, OwnerId};

/// Number of hexadecimal digits of a game identifier.
const GAME_IDENTIFIER_DIGITS: usize = 8;

/// An item, as the API names it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ItemKey {
    /// An item whose game identifier is held by no other item.
    Game(u32),
    /// An item whose game identifier is held by several items, told apart by their owner.
    Duplicate {
        /// The character or the shared stash that holds the item.
        owner: OwnerId,
        /// The game identifier of the item.
        identifier: u32,
    },
    /// An item without a game identifier, named by its rank in its owner.
    Compact(ItemId),
}

impl ItemKey {
    /// The item named `key`, `None` if `key` is in none of the three forms.
    pub fn parse(key: &str) -> Option<ItemKey> {
        let Some((owner, after)) = key.rsplit_once('#') else {
            return game_identifier(key).map(ItemKey::Game);
        };
        match game_identifier(after) {
            Some(identifier) => Some(ItemKey::Duplicate {
                owner: OwnerId::parse(owner)?,
                identifier,
            }),
            None => ItemId::parse(key).map(ItemKey::Compact),
        }
    }
}

/// The game identifier written as `text`, `None` unless `text` is exactly 8 lowercase
/// hexadecimal digits.
fn game_identifier(text: &str) -> Option<u32> {
    let lowercase_hex = |byte: u8| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
    if text.len() != GAME_IDENTIFIER_DIGITS || !text.bytes().all(lowercase_hex) {
        return None;
    }
    u32::from_str_radix(text, 16).ok()
}

/// Written as the API names it, the game identifier as 8 lowercase hexadecimal digits.
impl fmt::Display for ItemKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ItemKey::Game(identifier) => write!(f, "{identifier:08x}"),
            ItemKey::Duplicate { owner, identifier } => {
                write!(f, "{}/{}#{identifier:08x}", owner.folder, owner.name)
            }
            ItemKey::Compact(item) => item.fmt(f),
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::ItemKey;
    use crate::scan::item_id::{ItemId, OwnerId};

    fn owner(folder: &str, name: &str) -> OwnerId {
        OwnerId {
            folder: folder.to_owned(),
            name: name.to_owned(),
        }
    }

    fn duplicate(folder: &str, name: &str, identifier: u32) -> ItemKey {
        ItemKey::Duplicate {
            owner: owner(folder, name),
            identifier,
        }
    }

    fn compact(folder: &str, name: &str, number: usize) -> ItemKey {
        ItemKey::Compact(ItemId {
            owner: owner(folder, name),
            number,
        })
    }

    #[tag(unit)]
    #[test]
    fn parses_the_game_identifier_of_an_item() {
        assert_eq!(ItemKey::parse("1a2b3c4d"), Some(ItemKey::Game(0x1a2b_3c4d)));
        assert_eq!(ItemKey::parse("0000cafe"), Some(ItemKey::Game(0xcafe)));
        assert_eq!(ItemKey::parse("ffffffff"), Some(ItemKey::Game(u32::MAX)));
    }

    #[tag(unit)]
    #[test]
    fn parses_a_duplicated_item_by_its_owner_and_its_game_identifier() {
        assert_eq!(
            ItemKey::parse("/Lydia#1a2b3c4d"),
            Some(duplicate("", "Lydia", 0x1a2b_3c4d))
        );
        assert_eq!(
            ItemKey::parse("archive/Toto#0000cafe"),
            Some(duplicate("archive", "Toto", 0xcafe))
        );
        // 8 decimal digits are 8 hexadecimal digits
        assert_eq!(
            ItemKey::parse("/Lydia#00000012"),
            Some(duplicate("", "Lydia", 0x12))
        );
    }

    #[tag(unit)]
    #[test]
    fn parses_a_compact_item_by_its_owner_and_its_rank() {
        assert_eq!(ItemKey::parse("/Lydia#12"), Some(compact("", "Lydia", 12)));
        assert_eq!(
            ItemKey::parse("archive/Toto#0"),
            Some(compact("archive", "Toto", 0))
        );
        assert_eq!(
            ItemKey::parse("/Lydia#1234567"),
            Some(compact("", "Lydia", 1_234_567))
        );
    }

    #[tag(unit)]
    #[test]
    fn refuses_what_is_not_an_item_key() {
        for key in [
            "",
            // game identifier: lowercase only, exactly 8 digits
            "1A2B3C4D",
            "1a2b3c4",
            "1a2b3c4d5",
            "1a2b3c4g",
            "+1a2b3c4",
            // duplicated item
            "/Lydia#1A2B3C4D",
            "/Lydia#+1a2b3c4",
            "/#1a2b3c4d",
            "Lydia#1a2b3c4d",
            // compact item
            "/Lydia#",
            "/Lydia#1a2b",
            "/Lydia#-1",
            "/#12",
            "Lydia#12",
        ] {
            assert_eq!(ItemKey::parse(key), None, "{key}");
        }
    }

    #[tag(unit)]
    #[test]
    fn an_item_key_is_written_as_the_api_names_it() {
        assert_eq!(ItemKey::Game(0x1a2b_3c4d).to_string(), "1a2b3c4d");
        assert_eq!(ItemKey::Game(0xcafe).to_string(), "0000cafe");
        assert_eq!(
            duplicate("", "Lydia", 0x1a2b_3c4d).to_string(),
            "/Lydia#1a2b3c4d"
        );
        assert_eq!(
            duplicate("archive", "Toto", 0xcafe).to_string(),
            "archive/Toto#0000cafe"
        );
        assert_eq!(compact("", "Lydia", 12).to_string(), "/Lydia#12");
    }

    #[tag(unit)]
    #[test]
    fn an_item_key_is_read_back_as_written() {
        for key in [
            ItemKey::Game(0),
            ItemKey::Game(0xcafe),
            ItemKey::Game(u32::MAX),
            duplicate("", "Lydia", 0),
            duplicate("archive", "Toto", u32::MAX),
            compact("", "Lydia", 0),
            compact("a/b", "Toto", 1_234_567),
        ] {
            assert_eq!(ItemKey::parse(&key.to_string()), Some(key.clone()), "{key}");
        }
    }
}
