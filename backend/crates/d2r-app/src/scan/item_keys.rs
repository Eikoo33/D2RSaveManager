//! The keys of the items of a scan ([`ItemKey`]): an item whose game identifier no other item
//! of the scan holds is named by that identifier, a duplicated one by its owner and its
//! identifier, a compact one (without identifier) by its owner and its number, like an item
//! whose identifier its own save holds several times; and the item each key names, for the
//! routes that take one.

use std::collections::{HashMap, HashSet};

use crate::scan::item_id::{ItemId, OwnerId};
use crate::scan::item_key::ItemKey;

/// The keys of the items of a scan.
#[derive(Debug, Default, PartialEq)]
pub struct ItemKeys {
    /// The game identifiers held by several items of the scan.
    duplicates: HashSet<u32>,
    /// The game identifiers held several times by the same owner, with that owner.
    held_twice: HashSet<(OwnerId, u32)>,
    /// The item named by each key.
    items: HashMap<ItemKey, ItemId>,
    /// The game identifier of each item named by its number although it has one (its save
    /// holds that identifier twice).
    numbered_identifiers: HashMap<ItemId, u32>,
}

impl ItemKeys {
    /// The keys of the items of `saves`: each owner with the game identifiers of its items,
    /// in the order of their numbers (none for a compact item).
    pub(crate) fn of(saves: &[(OwnerId, Vec<Option<u32>>)]) -> ItemKeys {
        let mut seen = HashSet::new();
        let duplicates = saves
            .iter()
            .flat_map(|(_, identifiers)| identifiers.iter().flatten())
            .filter(|identifier| !seen.insert(**identifier))
            .copied()
            .collect();
        let held_twice = saves
            .iter()
            .flat_map(|(owner, identifiers)| {
                let mut seen = HashSet::new();
                identifiers
                    .iter()
                    .flatten()
                    .filter(move |identifier| !seen.insert(**identifier))
                    .map(|identifier| (owner.clone(), *identifier))
            })
            .collect();
        let mut keys = ItemKeys {
            duplicates,
            held_twice,
            items: HashMap::new(),
            numbered_identifiers: HashMap::new(),
        };
        for (owner, identifiers) in saves {
            for (number, identifier) in identifiers.iter().enumerate() {
                let item = ItemId {
                    owner: owner.clone(),
                    number,
                };
                let key = keys.key(&item, *identifier);
                if let (ItemKey::Compact(_), Some(identifier)) = (&key, identifier) {
                    keys.numbered_identifiers.insert(item.clone(), *identifier);
                }
                keys.items.insert(key, item);
            }
        }
        keys
    }

    /// The key of `item`, whose game identifier is `identifier`.
    pub fn key(&self, item: &ItemId, identifier: Option<u32>) -> ItemKey {
        match identifier {
            None => ItemKey::Compact(item.clone()),
            Some(identifier) if self.held_twice.contains(&(item.owner.clone(), identifier)) => {
                ItemKey::Compact(item.clone())
            }
            Some(identifier) if self.duplicates.contains(&identifier) => ItemKey::Duplicate {
                owner: item.owner.clone(),
                identifier,
            },
            Some(identifier) => ItemKey::Game(identifier),
        }
    }

    /// Whether the game identifier `identifier` is held by several items of the scan.
    pub fn is_duplicate(&self, identifier: Option<u32>) -> bool {
        identifier.is_some_and(|identifier| self.duplicates.contains(&identifier))
    }

    /// The item named by `key`, none if it names no item of the scan.
    pub fn item(&self, key: &ItemKey) -> Option<&ItemId> {
        self.items.get(key)
    }

    /// The game identifier of the item named by `key`, none for a compact item.
    pub fn identifier(&self, key: &ItemKey) -> Option<u32> {
        match key {
            ItemKey::Game(identifier) | ItemKey::Duplicate { identifier, .. } => Some(*identifier),
            ItemKey::Compact(item) => self.numbered_identifiers.get(item).copied(),
        }
    }
}

/// The number of the item served as `id` in its file, whose items have the game identifiers
/// `identifiers`, in the order of their numbers.
#[cfg(test)]
pub(crate) fn number_of(id: &str, identifiers: &[Option<u32>]) -> usize {
    let identifier = match ItemKey::parse(id).expect("an item key") {
        ItemKey::Compact(item) => return item.number,
        ItemKey::Game(identifier) | ItemKey::Duplicate { identifier, .. } => identifier,
    };
    identifiers
        .iter()
        .position(|held| *held == Some(identifier))
        .expect("an item of the file")
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::ItemKeys;
    use crate::scan::item_id::{ItemId, OwnerId};
    use crate::scan::item_key::ItemKey;

    fn owner(name: &str) -> OwnerId {
        OwnerId {
            folder: String::new(),
            name: name.to_owned(),
        }
    }

    fn item(name: &str, number: usize) -> ItemId {
        ItemId {
            owner: owner(name),
            number,
        }
    }

    /// Lydia holds the identifiers 1 and 2 and a compact item, Eikar a compact item and the
    /// identifier 2, Toto the identifier 3 twice.
    fn keys() -> ItemKeys {
        ItemKeys::of(&[
            (owner("Lydia"), vec![Some(1), Some(2), None]),
            (owner("Eikar"), vec![None, Some(2)]),
            (owner("Toto"), vec![Some(3), Some(3)]),
        ])
    }

    #[tag(unit)]
    #[test]
    fn an_item_is_named_by_its_identifier_by_its_owner_when_duplicated_or_by_its_number() {
        let keys = keys();
        assert_eq!(keys.key(&item("Lydia", 0), Some(1)), ItemKey::Game(1));
        assert_eq!(
            keys.key(&item("Eikar", 1), Some(2)),
            ItemKey::Duplicate {
                owner: owner("Eikar"),
                identifier: 2
            }
        );
        assert_eq!(
            keys.key(&item("Lydia", 2), None),
            ItemKey::Compact(item("Lydia", 2))
        );
        // an identifier held twice by the same owner: each copy by its number
        assert_eq!(
            keys.key(&item("Toto", 1), Some(3)),
            ItemKey::Compact(item("Toto", 1))
        );
    }

    #[tag(unit)]
    #[test]
    fn an_identifier_held_several_times_is_a_duplicate() {
        let keys = keys();
        let duplicates = [None, Some(1), Some(2), Some(3), Some(9)].map(|id| keys.is_duplicate(id));
        assert_eq!(duplicates, [false, false, true, true, false]);
    }

    #[tag(unit)]
    #[test]
    fn each_key_names_its_item() {
        let keys = keys();
        assert_eq!(keys.item(&ItemKey::Game(1)), Some(&item("Lydia", 0)));
        let duplicate = |name: &str| ItemKey::Duplicate {
            owner: owner(name),
            identifier: 2,
        };
        assert_eq!(keys.item(&duplicate("Lydia")), Some(&item("Lydia", 1)));
        assert_eq!(keys.item(&duplicate("Eikar")), Some(&item("Eikar", 1)));
        assert_eq!(
            keys.item(&ItemKey::Compact(item("Lydia", 2))),
            Some(&item("Lydia", 2))
        );
        assert_eq!(
            keys.item(&ItemKey::Compact(item("Eikar", 0))),
            Some(&item("Eikar", 0))
        );
        // each copy of an identifier held twice by the same owner, by its number
        for number in [0, 1] {
            assert_eq!(
                keys.item(&ItemKey::Compact(item("Toto", number))),
                Some(&item("Toto", number))
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn each_key_of_an_item_with_a_game_identifier_gives_it() {
        let keys = keys();
        let identifiers = [
            ItemKey::Game(1),
            ItemKey::Duplicate {
                owner: owner("Eikar"),
                identifier: 2,
            },
            // the same identifier twice in one save, each copy named by its number
            ItemKey::Compact(item("Toto", 0)),
            ItemKey::Compact(item("Toto", 1)),
            // a compact item, an unknown number
            ItemKey::Compact(item("Lydia", 2)),
            ItemKey::Compact(item("Toto", 2)),
        ]
        .map(|key| keys.identifier(&key));
        assert_eq!(
            identifiers,
            [Some(1), Some(2), Some(3), Some(3), None, None]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_key_that_names_no_item_names_none() {
        let keys = keys();
        for key in [
            // unknown identifier, owner or number
            ItemKey::Game(9),
            ItemKey::Compact(item("Lydia", 3)),
            ItemKey::Compact(item("Ilda", 0)),
            // a duplicated identifier
            ItemKey::Game(2),
            // a complete item named as a compact one, a unique one as a duplicated one
            ItemKey::Compact(item("Lydia", 0)),
            ItemKey::Duplicate {
                owner: owner("Lydia"),
                identifier: 1,
            },
            // the same identifier twice in one save, named by its owner or by itself
            ItemKey::Duplicate {
                owner: owner("Toto"),
                identifier: 3,
            },
            ItemKey::Game(3),
        ] {
            assert_eq!(keys.item(&key), None, "{key}");
        }
    }
}
