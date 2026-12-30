//! What a scan sees of a game mode it does not show, for the collection of that mode: the
//! entries of the collection catalogue its saves hold and the Chronicles of its shared stashes,
//! taken from the saves as read, without describing their items.

use d2r_core::collection_catalogue::Catalogue;
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::game_mode::GameMode;
use d2r_save::character::Character;
use d2r_save::item::Item;
use d2r_save::stash::{StashTab, TabKind};

use crate::scan::item_identities::ItemIdentities;
use crate::scan::stash_scan::StashChronicle;
use crate::scan::{MiscItems, is_ignored};

/// The entries of the collection catalogue a scan saw in a game mode it does not show.
#[derive(Clone, Debug, PartialEq)]
pub struct ModeEntries {
    /// The mode.
    pub game_mode: GameMode,
    /// The key of each entry of the catalogue of the mode its listed items hold (socketed
    /// items included), with how many of it: the quantity of a stack of the materials tab,
    /// otherwise 1.
    pub held: Vec<(&'static str, u64)>,
    /// The Chronicle of each of its shared stashes that has one (Reign of the Warlock).
    pub chronicles: Vec<StashChronicle>,
    /// Every save of the mode was read: the saves folder exists, and none of its characters and
    /// shared stashes has an error (a save that cannot be read, or one of its items), nor any
    /// character whose mode is unknown.
    pub every_save_read: bool,
    /// The identities of its complete items, for its dated collection.
    pub identities: ItemIdentities,
}

impl ModeEntries {
    /// Nothing seen yet of `game_mode`, every save read.
    pub(crate) fn new(game_mode: GameMode) -> Self {
        ModeEntries {
            game_mode,
            held: Vec::new(),
            chronicles: Vec::new(),
            every_save_read: true,
            identities: ItemIdentities::default(),
        }
    }

    /// Adds the entries `character` holds: its items, those of its mercenary, its corpse and
    /// its golem, without the hidden ones (`misc_items`), looked up with the tables of the kind
    /// of game of the mode; and the identities of its items, read from the save `bytes`.
    pub(crate) fn add_character(
        &mut self,
        character: &Character,
        bytes: &[u8],
        misc_items: MiscItems,
    ) {
        let kind = self.game_mode.game_kind;
        self.identities
            .add_character(character, bytes, kind, misc_items);
        let items = character
            .items
            .iter()
            .chain(&character.merc_items)
            .chain(&character.corpse_items)
            .chain(&character.golem_items);
        for item in items {
            self.add_item(item, 1, misc_items);
        }
        self.every_save_read &= character.item_error.is_none();
    }

    /// Adds the entries and the Chronicle of the shared stash `stash_id`, read as `tabs` from
    /// the save bytes (none when its file could not be read), without its hidden items
    /// (`misc_items`), looked up with the tables of the kind of game of the mode; and the
    /// identities of its items.
    pub(crate) fn add_stash(
        &mut self,
        stash_id: &str,
        read: Option<(&[StashTab], &[u8])>,
        misc_items: MiscItems,
    ) {
        let Some((tabs, bytes)) = read else {
            self.every_save_read = false;
            return;
        };
        let kind = self.game_mode.game_kind;
        self.identities.add_stash(tabs, bytes, kind, misc_items);
        for tab in tabs {
            match tab.kind {
                TabKind::Materials => {
                    for item in &tab.items {
                        let quantity = stack_quantity(item);
                        if quantity > 0 {
                            self.add_item(item, u64::from(quantity), misc_items);
                        }
                    }
                }
                TabKind::Normal => {
                    for item in &tab.items {
                        self.add_item(item, 1, misc_items);
                    }
                }
                // a chronicle tab has no item but its finds, its error not that of the stash
                TabKind::Chronicle => {
                    self.chronicles.push(StashChronicle {
                        stash_id: stash_id.to_owned(),
                        chronicle: match &tab.error {
                            Some(error) => Err(error.clone()),
                            None => Ok(tab.chronicle.clone().unwrap_or_default()),
                        },
                    });
                    continue;
                }
                // an unknown tab is not listed
                TabKind::Unknown(_) => continue,
            }
            self.every_save_read &= tab.error.is_none();
        }
    }

    /// Adds the entries `item` and the items socketed in it hold, `units` of the item itself
    /// and one of each socketed item; nothing for a hidden item (`misc_items`) nor for an item
    /// the scan ignores ([`is_ignored`]).
    fn add_item(&mut self, item: &Item, units: u64, misc_items: MiscItems) {
        let kind = self.game_mode.game_kind;
        if misc_items.hides(kind, &item.code) || is_ignored(kind, item) {
            return;
        }
        let describer = ItemDescriber::game(kind);
        let catalogue = Catalogue::game(kind);
        for (depth, item) in with_socketed(item).into_iter().enumerate() {
            if let Some(key) =
                catalogue.key_of_saved(item, describer.uniques_and_sets, describer.runewords)
            {
                self.held.push((key, if depth == 0 { units } else { 1 }));
            }
        }
    }
}

/// The size of a stack of the materials tab, as the scan of the mode shown counts it: its
/// stack size, otherwise its quantity, otherwise 1.
fn stack_quantity(item: &Item) -> u16 {
    item.stack_size
        .map(u16::from)
        .or(item.quantity)
        .unwrap_or(1)
}

/// `item` then the items socketed in it, at every depth.
pub(crate) fn with_socketed(item: &Item) -> Vec<&Item> {
    let mut items = vec![item];
    for socketed in &item.socketed {
        items.extend(with_socketed(socketed));
    }
    items
}

#[cfg(test)]
mod tests {

    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind;
    use d2r_save::character::Character;
    use d2r_save::chronicle::{Chronicle, ChronicleFind};
    use d2r_save::error::ReadError;
    use d2r_save::item::{Item, QualityData};
    use d2r_save::stash::{StashTab, TabKind};
    use d2r_test_tag::tag;

    use super::ModeEntries;
    use crate::scan::MiscItems;
    use crate::scan::item_identities::ItemIdentities;
    use crate::scan::item_identities::SeenItem;
    use crate::scan::item_identity::ItemIdentity;
    use crate::scan::stash_scan::StashChronicle;

    const WARLOCK_HC: GameMode = GameMode::new(GameKind::Warlock, true);
    const EXPANSION: GameMode = GameMode::new(GameKind::Expansion, false);

    fn item(code: &str) -> Item {
        Item {
            code: code.to_owned(),
            ..Item::new(0)
        }
    }

    /// The unique `row` on the base `code`.
    fn unique(row: u16, code: &str) -> Item {
        Item {
            quality: QualityData::Unique { row },
            ..item(code)
        }
    }

    /// `item` holding `socketed`.
    fn socketed(item: Item, socketed: Vec<Item>) -> Item {
        Item { socketed, ..item }
    }

    /// A stack of the materials tab of base `code`, of `stack_size` or `quantity`.
    fn stack(code: &str, stack_size: Option<u8>, quantity: Option<u16>) -> Item {
        Item {
            stack_size,
            quantity,
            ..item(code)
        }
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

    fn broken(tab: StashTab) -> StashTab {
        StashTab {
            error: Some(ReadError::EndOfFile { bit: 8 }),
            ..tab
        }
    }

    fn character_of(mode: GameMode, character: &Character, misc_items: MiscItems) -> ModeEntries {
        let mut entries = ModeEntries::new(mode);
        entries.add_character(character, &[], misc_items);
        entries
    }

    fn stash_of(mode: GameMode, tabs: Option<&[StashTab]>) -> ModeEntries {
        let mut entries = ModeEntries::new(mode);
        let read = tabs.map(|tabs| (tabs, [].as_slice()));
        entries.add_stash("/SharedStash.d2i", read, MiscItems::Hidden);
        entries
    }

    #[tag(unit)]
    #[test]
    fn a_mode_starts_with_nothing_seen_and_every_save_read() {
        assert_eq!(
            ModeEntries::new(EXPANSION),
            ModeEntries {
                game_mode: EXPANSION,
                held: Vec::new(),
                chronicles: Vec::new(),
                every_save_read: true,
                identities: ItemIdentities::default(),
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_of_a_base_unknown_to_the_kind_of_game_holds_no_entry() {
        // the Crafted Sunder Charm (`cs2`) is unknown to the tables of the Expansion: an item
        // of this base, or socketed with one, is ignored with what it holds
        let character = Character {
            items: vec![
                socketed(item("cs2"), vec![item("r24")]),
                socketed(item("lsd"), vec![item("r08"), item("cs2")]),
                item("r01"),
            ],
            ..Character::default()
        };
        let held = |mode| character_of(mode, &character, MiscItems::Hidden).held;
        assert_eq!(held(EXPANSION), [("rune:r01", 1)]);
        assert_eq!(
            held(WARLOCK_HC),
            [("rune:r24", 1), ("rune:r08", 1), ("rune:r01", 1)]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_character_holds_the_entries_of_its_items_its_mercenary_its_corpse_and_its_golem() {
        let character = Character {
            items: vec![
                // the Stone of Jordan, a sword socketed with an Ist holding nothing more, a gem
                unique(122, "rin"),
                socketed(item("lsd"), vec![item("r24"), item("gpy")]),
            ],
            merc_items: vec![unique(248, "uap")],
            corpse_items: vec![item("r01")],
            golem_items: vec![item("r33")],
            ..Character::default()
        };
        let entries = character_of(EXPANSION, &character, MiscItems::Hidden);
        assert_eq!(
            entries.held,
            [
                ("unique:122", 1),
                ("rune:r24", 1),
                ("unique:248", 1),
                ("rune:r01", 1),
                ("rune:r33", 1),
            ]
        );
        assert!(entries.every_save_read);
        assert_eq!(entries.chronicles, []);
    }

    #[tag(unit)]
    #[test]
    fn a_character_holds_only_the_entries_of_the_catalogue_of_the_mode() {
        // Cold Rupture of the Expansion and its renewal of Reign of the Warlock
        let character = Character {
            items: vec![unique(401, "cm3"), unique(437, "cm3")],
            ..Character::default()
        };
        let held = |mode| character_of(mode, &character, MiscItems::Hidden).held;
        assert_eq!(held(EXPANSION), [("unique:401", 1)]);
        assert_eq!(held(WARLOCK_HC), [("unique:437", 1)]);
    }

    #[tag(unit)]
    #[test]
    fn a_hidden_misc_item_holds_no_entry_while_the_misc_items_are_hidden() {
        // a key saved as Harlequin Crest: an entry only when the misc items are listed
        let character = Character {
            items: vec![unique(248, "key")],
            ..Character::default()
        };
        let held = |misc_items| character_of(EXPANSION, &character, misc_items).held;
        assert_eq!(held(MiscItems::Hidden), []);
        assert_eq!(held(MiscItems::Listed), [("unique:248", 1)]);
    }

    #[tag(unit)]
    #[test]
    fn a_character_whose_items_cannot_all_be_read_is_not_every_save_read() {
        let character = Character {
            items: vec![item("r01")],
            item_error: Some(ReadError::EndOfFile { bit: 8 }),
            ..Character::default()
        };
        let entries = character_of(EXPANSION, &character, MiscItems::Hidden);
        assert_eq!(entries.held, [("rune:r01", 1)]);
        assert!(!entries.every_save_read);
    }

    #[tag(unit)]
    #[test]
    fn a_stash_holds_its_normal_tabs_by_item_and_its_materials_by_stack_quantity() {
        let tabs = [
            tab(
                TabKind::Normal,
                vec![socketed(item("lsd"), vec![item("r24")]), item("r24")],
            ),
            tab(
                TabKind::Materials,
                vec![
                    stack("r01", Some(7), Some(3)),
                    stack("r02", None, Some(4)),
                    stack("r03", Some(0), None),
                    stack("r04", None, None),
                    stack("r05", None, Some(0)),
                ],
            ),
            // an unknown tab is not read, its error not that of the stash
            broken(tab(TabKind::Unknown(9), vec![item("r06")])),
        ];
        let entries = stash_of(EXPANSION, Some(&tabs));
        // an empty stack holds nothing; a stack without size nor quantity holds one
        assert_eq!(
            entries.held,
            [
                ("rune:r24", 1),
                ("rune:r24", 1),
                ("rune:r01", 7),
                ("rune:r02", 4),
                ("rune:r04", 1),
            ]
        );
        assert!(entries.every_save_read);
        assert_eq!(entries.chronicles, []);
    }

    #[tag(unit)]
    #[test]
    fn a_stash_whose_tab_cannot_be_read_or_whose_file_cannot_be_read_is_not_every_save_read() {
        for kind in [TabKind::Normal, TabKind::Materials] {
            let tabs = [broken(tab(kind, vec![item("r01")]))];
            let entries = stash_of(EXPANSION, Some(&tabs));
            assert_eq!(entries.held, [("rune:r01", 1)], "{kind:?}");
            assert!(!entries.every_save_read, "{kind:?}");
        }
        let unreadable = stash_of(EXPANSION, None);
        assert_eq!(unreadable.held, []);
        assert_eq!(unreadable.chronicles, []);
        assert!(!unreadable.every_save_read);
    }

    #[tag(unit)]
    #[test]
    fn the_chronicle_of_a_stash_is_kept_read_or_with_its_error() {
        let found = Chronicle {
            set_items: Vec::new(),
            uniques: vec![ChronicleFind {
                id: 122,
                source: 517,
                minutes: 29_453_760,
            }],
            runewords: Vec::new(),
        };
        let chronicle = |tab: StashTab| {
            let entries = stash_of(WARLOCK_HC, Some(&[tab]));
            // the error of a Chronicle tab is not that of the stash
            assert!(entries.every_save_read);
            entries.chronicles
        };
        let read = StashTab {
            chronicle: Some(found.clone()),
            ..tab(TabKind::Chronicle, Vec::new())
        };
        let of_stash = |chronicle| {
            vec![StashChronicle {
                stash_id: "/SharedStash.d2i".to_owned(),
                chronicle,
            }]
        };
        assert_eq!(chronicle(read), of_stash(Ok(found)));
        // a Chronicle tab without finds
        assert_eq!(
            chronicle(tab(TabKind::Chronicle, Vec::new())),
            of_stash(Ok(Chronicle::default()))
        );
        assert_eq!(
            chronicle(broken(tab(TabKind::Chronicle, Vec::new()))),
            of_stash(Err(ReadError::EndOfFile { bit: 8 }))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_mode_keeps_the_identities_of_the_items_of_its_characters_and_stashes() {
        let identified = |identifier| Item {
            identifier: Some(identifier),
            ..unique(122, "rin")
        };
        let mut entries = ModeEntries::new(EXPANSION);
        let character = Character {
            items: vec![identified(1)],
            ..Character::default()
        };
        entries.add_character(&character, &[], MiscItems::Hidden);
        let tabs = [tab(TabKind::Normal, vec![identified(2)])];
        entries.add_stash("/SharedStash.d2i", Some((&tabs, &[])), MiscItems::Hidden);
        let identity = |identifier| ItemIdentity::of(Some(identifier), || 0).expect("complete");
        assert_eq!(
            entries.identities,
            ItemIdentities {
                all: vec![identity(1), identity(2)],
                held: vec![
                    SeenItem {
                        key: "unique:122",
                        identity: identity(1)
                    },
                    SeenItem {
                        key: "unique:122",
                        identity: identity(2)
                    },
                ],
            }
        );
    }
}
