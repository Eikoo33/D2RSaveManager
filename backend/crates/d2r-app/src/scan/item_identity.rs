//! The identity of an item, to tell an item held at the start of a dated collection from a new
//! one: its game identifier, or its content when the game gave it the identifier 0.

use std::fmt;
use std::num::NonZeroU32;
use std::str::FromStr;

/// The identity of a complete item. A compact item (a rune) has none.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ItemIdentity {
    /// The game identifier of the item, when it is not 0.
    Id(NonZeroU32),
    /// The content hash of an item whose game identifier is 0: the hash of its bytes, socketed
    /// items included, its mode and position left out (`d2r_core::move_buffer::content_hash`).
    Content(u64),
}

impl ItemIdentity {
    /// The identity of an item of game identifier `identifier` (none for a compact item) and
    /// content hash `content_hash`, computed only for the identifier 0.
    pub fn of(identifier: Option<u32>, content_hash: impl FnOnce() -> u64) -> Option<Self> {
        identifier.map(|identifier| {
            NonZeroU32::new(identifier)
                .map_or_else(|| ItemIdentity::Content(content_hash()), ItemIdentity::Id)
        })
    }
}

/// Written as text, as a store keeps it: `id:` then the 8 hexadecimal digits of the game
/// identifier, or `content:` then the 16 hexadecimal digits of the content hash, in lower case.
impl fmt::Display for ItemIdentity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ItemIdentity::Id(identifier) => write!(formatter, "id:{identifier:08x}"),
            ItemIdentity::Content(hash) => write!(formatter, "content:{hash:016x}"),
        }
    }
}

/// A text that is not an item identity written by [`ItemIdentity`]'s `Display`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidItemIdentity(pub String);

impl FromStr for ItemIdentity {
    type Err = InvalidItemIdentity;

    /// The identity written `text` by `Display`.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let identity = if let Some(digits) = text.strip_prefix("id:") {
            u32::from_str_radix(digits, 16)
                .ok()
                .and_then(NonZeroU32::new)
                .map(ItemIdentity::Id)
        } else if let Some(digits) = text.strip_prefix("content:") {
            u64::from_str_radix(digits, 16)
                .ok()
                .map(ItemIdentity::Content)
        } else {
            None
        };
        identity.ok_or_else(|| InvalidItemIdentity(text.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use d2r_test_tag::tag;

    use super::{InvalidItemIdentity, ItemIdentity};

    fn id(identifier: u32) -> ItemIdentity {
        ItemIdentity::Id(NonZeroU32::new(identifier).expect("not zero"))
    }

    #[tag(unit)]
    #[test]
    fn an_identity_is_written_as_a_stable_text() {
        assert_eq!(id(0xCAFE).to_string(), "id:0000cafe");
        assert_eq!(id(u32::MAX).to_string(), "id:ffffffff");
        assert_eq!(
            ItemIdentity::Content(0xAB).to_string(),
            "content:00000000000000ab"
        );
    }

    #[tag(unit)]
    #[test]
    fn an_identity_is_read_back_from_its_text() {
        for identity in [
            id(1),
            id(u32::MAX),
            ItemIdentity::Content(0),
            ItemIdentity::Content(u64::MAX),
        ] {
            assert_eq!(identity.to_string().parse(), Ok(identity));
        }
    }

    #[tag(unit)]
    #[test]
    fn a_text_that_is_not_an_identity_is_refused() {
        for text in [
            "",
            "id:",
            "id:00000000",
            "id:xyz",
            "id:1ffffffff",
            "content:",
            "content:g",
            "key:0000cafe",
            "0000cafe",
        ] {
            assert_eq!(
                text.parse::<ItemIdentity>(),
                Err(InvalidItemIdentity(text.to_owned())),
                "{text}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_item_is_known_by_its_game_identifier_when_it_is_not_zero() {
        assert_eq!(
            ItemIdentity::of(Some(0xCAFE), || 7),
            NonZeroU32::new(0xCAFE).map(ItemIdentity::Id)
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_of_identifier_zero_is_known_by_its_content() {
        assert_eq!(
            ItemIdentity::of(Some(0), || 0x0123_4567_89AB_CDEF),
            Some(ItemIdentity::Content(0x0123_4567_89AB_CDEF))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_compact_item_has_no_identity() {
        assert_eq!(ItemIdentity::of(None, || 7), None);
    }
}
