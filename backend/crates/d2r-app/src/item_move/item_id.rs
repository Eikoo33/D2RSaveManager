//! Identifiers of the API for the item move: a character, `<folder>/<name>` (empty folder for
//! the active characters), and one of its items, `<folder>/<name>#<number>`, numbered as the
//! scan numbers them: the items of the character, then those of its mercenary, of its corpses
//! and of its golem.

/// A character, as the API names it: `<folder>/<name>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnerId {
    /// Archive folder, empty for the active characters.
    pub folder: String,
    /// Name of the character (base name of its files).
    pub name: String,
}

/// An item of a character, as the API names it: `<folder>/<name>#<number>`.
#[derive(Clone, Debug, PartialEq, Eq)]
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
        let (folder, name) = owner.rsplit_once('/')?;
        if name.is_empty() {
            return None;
        }
        Some(ItemId {
            owner: OwnerId {
                folder: folder.to_owned(),
                name: name.to_owned(),
            },
            number: number.parse().ok()?,
        })
    }
}

#[cfg(test)]
mod tests {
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

    #[test]
    fn parses_the_item_identifiers_of_the_api() {
        assert_eq!(ItemId::parse("/Eikar#0"), Some(item("", "Eikar", 0)));
        assert_eq!(
            ItemId::parse("Archive/Lydia#51"),
            Some(item("Archive", "Lydia", 51))
        );
    }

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
