//! The identities of the items of a game mode, for its dated collection: every complete item
//! the saves hold, and the entries of the collection catalogue these items hold. Taken from
//! the saves as read, without describing their items.

use d2r_core::collection_catalogue::Catalogue;
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::move_buffer::content_hash;
use d2r_game_data::game_kind::GameKind;
use d2r_save::character::Character;
use d2r_save::item::Item;
use d2r_save::stash::StashTab;

use crate::scan::item_identity::ItemIdentity;
use crate::scan::mode_entries::with_socketed;
use crate::scan::numbered_items::{character_items, stash_items};
use crate::scan::{MiscItems, is_ignored};

/// An entry of the catalogue held by a complete item a scan saw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeenItem<'a> {
    /// Key of the entry of the catalogue.
    pub key: &'a str,
    /// Identity of the item that holds it.
    pub identity: ItemIdentity,
}

/// The identities of the complete items a scan saw in a game mode.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemIdentities {
    /// The identity of every complete item, catalogue entry or not, hidden or ignored by the
    /// scan, socketed items included at every depth.
    pub all: Vec<ItemIdentity>,
    /// Each entry of the catalogue held by a complete item the scan lists, socketed items
    /// included, with the identity of that item.
    pub held: Vec<SeenItem<'static>>,
}

impl ItemIdentities {
    /// Adds the items of `character`, read from the save `bytes`: its items, those of its
    /// mercenary, its corpse and its golem; its entries looked up with the tables of `kind`,
    /// without the hidden items (`misc_items`).
    pub(crate) fn add_character(
        &mut self,
        character: &Character,
        bytes: &[u8],
        kind: GameKind,
        misc_items: MiscItems,
    ) {
        for numbered in character_items(character) {
            self.add_item(numbered.item, bytes, kind, misc_items);
        }
    }

    /// Adds the items of the shared stash read as `tabs` from the save `bytes`: those of its
    /// normal tabs and of its materials tab; their entries looked up with the tables of `kind`,
    /// without the hidden items (`misc_items`).
    pub(crate) fn add_stash(
        &mut self,
        tabs: &[StashTab],
        bytes: &[u8],
        kind: GameKind,
        misc_items: MiscItems,
    ) {
        for numbered in stash_items(tabs) {
            self.add_item(numbered.item, bytes, kind, misc_items);
        }
    }

    /// Adds `item`, read from the save `bytes`, and the items socketed in it; their entries
    /// looked up with the tables of `kind`, none for a hidden item (`misc_items`) nor for an
    /// item the scan ignores ([`is_ignored`]).
    fn add_item(&mut self, item: &Item, bytes: &[u8], kind: GameKind, misc_items: MiscItems) {
        let listed = !misc_items.hides(kind, &item.code) && !is_ignored(kind, item);
        let describer = ItemDescriber::game(kind);
        let catalogue = Catalogue::game(kind);
        for item in with_socketed(item) {
            let hash = || content_hash(&bytes[item.byte_range.clone()]);
            let Some(identity) = ItemIdentity::of(item.identifier, hash) else {
                continue;
            };
            self.all.push(identity);
            if listed
                && let Some(key) =
                    catalogue.key_of_saved(item, describer.uniques_and_sets, describer.runewords)
            {
                self.held.push(SeenItem { key, identity });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use d2r_core::move_buffer::content_hash;
    use d2r_game_data::game_kind::GameKind;
    use d2r_save::character::Character;
    use d2r_save::item::{Item, QualityData};
    use d2r_save::stash::{StashTab, TabKind};
    use d2r_test_tag::tag;

    use super::{ItemIdentities, SeenItem};
    use crate::scan::MiscItems;
    use crate::scan::item_identity::ItemIdentity;

    /// The bytes of a save holding an item of identifier 0 at `ZERO_RANGE`.
    const BYTES: [u8; 16] = [
        0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90, 0xA0, 0xB0, 0xC0, 0xD0, 0xE0, 0xF0,
        0xFF,
    ];
    const ZERO_RANGE: std::ops::Range<usize> = 4..12;

    fn id(identifier: u32) -> ItemIdentity {
        ItemIdentity::Id(NonZeroU32::new(identifier).expect("not zero"))
    }

    /// An item of base `code` and game identifier `identifier` (none for a compact item).
    fn item(code: &str, identifier: Option<u32>) -> Item {
        Item {
            code: code.to_owned(),
            identifier,
            ..Item::new(0)
        }
    }

    /// `item` holding `socketed`.
    fn socketed(item: Item, socketed: Vec<Item>) -> Item {
        Item { socketed, ..item }
    }

    /// An item of identifier 0, read from `BYTES` at `ZERO_RANGE`.
    fn zero(code: &str) -> Item {
        Item {
            byte_range: ZERO_RANGE,
            ..item(code, Some(0))
        }
    }

    /// The unique `row` on the base `code`, of game identifier `identifier`.
    fn unique(row: u16, code: &str, identifier: u32) -> Item {
        Item {
            quality: QualityData::Unique { row },
            ..item(code, Some(identifier))
        }
    }

    fn of_character(character: &Character, misc_items: MiscItems) -> ItemIdentities {
        let mut identities = ItemIdentities::default();
        identities.add_character(character, &BYTES, GameKind::Expansion, misc_items);
        identities
    }

    #[tag(unit)]
    #[test]
    fn every_complete_item_of_a_character_is_identified_socketed_items_included() {
        let character = Character {
            items: vec![
                // a sword holding a jewel that holds a rune, and a compact rune
                socketed(
                    item("lsd", Some(1)),
                    vec![socketed(item("jew", Some(2)), vec![item("r01", None)])],
                ),
                item("r02", None),
            ],
            merc_items: vec![item("lsd", Some(3))],
            corpse_items: vec![zero("lsd")],
            golem_items: vec![item("lsd", Some(5))],
            ..Character::default()
        };
        let identities = of_character(&character, MiscItems::Hidden);
        assert_eq!(
            identities.all,
            [
                id(1),
                id(2),
                id(3),
                ItemIdentity::Content(content_hash(&BYTES[ZERO_RANGE])),
                id(5),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn each_entry_held_by_a_listed_complete_item_is_kept_with_its_identity() {
        let character = Character {
            items: vec![
                // the Stone of Jordan, and a sword holding a Harlequin Crest and a rune
                unique(122, "rin", 1),
                socketed(
                    item("lsd", Some(2)),
                    vec![unique(248, "uap", 3), item("r01", None)],
                ),
                // a key saved as Harlequin Crest: listed only with the misc items
                unique(248, "key", 4),
                // the Crafted Sunder Charm is unknown to the Expansion: ignored with its jewel
                socketed(unique(401, "cs2", 5), vec![unique(122, "rin", 6)]),
            ],
            ..Character::default()
        };
        let seen = |key, identifier| SeenItem {
            key,
            identity: id(identifier),
        };
        let hidden = of_character(&character, MiscItems::Hidden);
        assert_eq!(hidden.all, [id(1), id(2), id(3), id(4), id(5), id(6)]);
        assert_eq!(hidden.held, [seen("unique:122", 1), seen("unique:248", 3)]);
        assert_eq!(
            of_character(&character, MiscItems::Listed).held,
            [
                seen("unique:122", 1),
                seen("unique:248", 3),
                seen("unique:248", 4)
            ]
        );
    }

    fn tab(kind: TabKind, items: Vec<Item>) -> StashTab {
        StashTab {
            index: 0,
            version: 105,
            byte_range: 0..0,
            kind,
            gold: 0,
            items,
            item_list: None,
            error: None,
            chronicle: None,
        }
    }

    #[tag(unit)]
    #[test]
    fn every_complete_item_of_the_normal_and_materials_tabs_of_a_stash_is_identified() {
        let tabs = [
            tab(
                TabKind::Normal,
                vec![
                    socketed(item("lsd", Some(1)), vec![unique(122, "rin", 2)]),
                    item("r01", None),
                ],
            ),
            tab(TabKind::Materials, vec![zero("xyz"), item("r02", None)]),
            tab(TabKind::Chronicle, Vec::new()),
        ];
        let mut identities = ItemIdentities::default();
        identities.add_stash(&tabs, &BYTES, GameKind::Warlock, MiscItems::Hidden);
        assert_eq!(
            identities,
            ItemIdentities {
                all: vec![
                    id(1),
                    id(2),
                    ItemIdentity::Content(content_hash(&BYTES[ZERO_RANGE]))
                ],
                held: vec![SeenItem {
                    key: "unique:122",
                    identity: id(2)
                }],
            }
        );
    }
}
