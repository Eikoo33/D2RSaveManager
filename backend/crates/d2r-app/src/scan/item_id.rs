//! Identifiers of the API for the item move: a character, `<folder>/<name>` (empty folder for
//! the active characters), and one of its items, `<folder>/<name>#<number>`, numbered as the
//! scan numbers them: the items of the character, then those of its mercenary, of its corpses
//! and of its golem.

use std::fmt;

/// A character, as the API names it: `<folder>/<name>`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OwnerId {
    /// Archive folder, empty for the active characters.
    pub folder: String,
    /// Name of the character (base name of its files).
    pub name: String,
}

impl OwnerId {
    /// The owner named `id`, `None` if `id` does not name a character nor a shared stash.
    pub fn parse(id: &str) -> Option<OwnerId> {
        let (folder, name) = id.rsplit_once('/')?;
        if name.is_empty() {
            return None;
        }
        Some(OwnerId {
            folder: folder.to_owned(),
            name: name.to_owned(),
        })
    }
}

/// An item of a character, as the API names it: `<folder>/<name>#<number>`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ItemId {
    /// The character.
    pub owner: OwnerId,
    /// Number of the item among the items of the character, of its mercenary, of its corpses
    /// and of its golem, in this order.
    pub number: usize,
}

impl ItemId {
    /// The item named `id`, `None` if `id` does not name an item of a character.
    pub fn parse(id: &str) -> Option<ItemId> {
        let (owner, number) = id.rsplit_once('#')?;
        Some(ItemId {
            owner: OwnerId::parse(owner)?,
            number: number.parse().ok()?,
        })
    }
}

/// Written as the API names it: `<folder>/<name>#<number>`.
impl fmt::Display for ItemId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}/{}#{}",
            self.owner.folder, self.owner.name, self.number
        )
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{ItemId, OwnerId};

    fn item(folder: &str, name: &str, number: usize) -> ItemId {
        ItemId {
            owner: OwnerId {
                folder: folder.to_owned(),
                name: name.to_owned(),
            },
            number,
        }
    }

    #[tag(unit)]
    #[test]
    fn parses_the_item_identifiers_of_the_api() {
        assert_eq!(ItemId::parse("/Eikar#0"), Some(item("", "Eikar", 0)));
        assert_eq!(
            ItemId::parse("Archive/Lydia#51"),
            Some(item("Archive", "Lydia", 51))
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_is_written_as_the_api_names_it() {
        assert_eq!(item("", "Eikar", 0).to_string(), "/Eikar#0");
        assert_eq!(item("Archive", "Lydia", 51).to_string(), "Archive/Lydia#51");
    }

    fn owner(folder: &str, name: &str) -> OwnerId {
        OwnerId {
            folder: folder.to_owned(),
            name: name.to_owned(),
        }
    }

    #[tag(unit)]
    #[test]
    fn parses_the_owner_identifiers_of_the_api() {
        assert_eq!(OwnerId::parse("/Eikar"), Some(owner("", "Eikar")));
        assert_eq!(
            OwnerId::parse("Archive/Lydia"),
            Some(owner("Archive", "Lydia"))
        );
        assert_eq!(
            OwnerId::parse("/SharedStashSoftCoreV2.d2i"),
            Some(owner("", "SharedStashSoftCoreV2.d2i"))
        );
        // the name follows the last slash
        assert_eq!(OwnerId::parse("a/b/c"), Some(owner("a/b", "c")));
    }

    #[tag(unit)]
    #[test]
    fn refuses_what_is_not_an_owner() {
        for id in ["", "Eikar", "/", "Archive/"] {
            assert_eq!(OwnerId::parse(id), None, "{id}");
        }
    }

    #[tag(unit)]
    #[test]
    fn refuses_what_is_not_an_item_of_a_character() {
        for id in [
            "",
            "/Eikar",
            "Eikar#0",
            "/Eikar#",
            "/Eikar#x",
            "/Eikar#-1",
            "/#0",
        ] {
            assert_eq!(ItemId::parse(id), None, "{id}");
        }
    }
}
