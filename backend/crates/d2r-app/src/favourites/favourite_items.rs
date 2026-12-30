//! The favourite lists seen through a snapshot of the saves: each entry with the listed items
//! that hold its game identifier and refreshed from the first of them, the lists a scan
//! changes, the entry kept for an item of the snapshot, named by its key in the API, and the
//! entries of a list chosen to go to the move buffer.

use std::collections::{HashMap, HashSet};

use crate::favourites::favourite_list::{FavouriteList, LastSeen, StoredFavourite, same_name};
use crate::favourites::favourites_service::FavouritesError;
use crate::favourites::favourites_view::{
    BufferedFavourites, FavouriteItem, FavouriteListView, FavouritesView,
};
use crate::item_move::buffer::{BufferError, BulkOutcome, ScannedItem};
use crate::scan::item_key::ItemKey;
use crate::scan::item_keys::ItemKeys;
use crate::scan::items_dto::ItemRecord;
use crate::scan::snapshot::Snapshot;

/// `lists`, each entry with the listed items of `snapshot` that hold its game identifier, in
/// the order of the snapshot, and refreshed from the first of them (see [`refreshed`]); an
/// item in several lists is seen with its copies in each of them.
pub fn view(lists: Vec<FavouriteList>, snapshot: &Snapshot) -> FavouritesView {
    let copies = copies(&lists, snapshot);
    let lists = lists
        .into_iter()
        .map(|list| FavouriteListView {
            name: list.name,
            entries: list
                .entries
                .into_iter()
                .map(|entry| {
                    let copies = copies.get(&entry.id).cloned().unwrap_or_default();
                    FavouriteItem {
                        entry: refresh(entry, &copies),
                        copies,
                    }
                })
                .collect(),
        })
        .collect();
    FavouritesView { lists }
}

/// The lists of `lists` whose entries `snapshot` changes, refreshed: each entry held by a
/// listed item of the snapshot is taken from the first of them (its description in the
/// language of the items, and where it lies); an entry found nowhere is kept as it is.
pub fn refreshed(lists: Vec<FavouriteList>, snapshot: &Snapshot) -> Vec<FavouriteList> {
    let copies = copies(&lists, snapshot);
    lists
        .into_iter()
        .filter_map(|list| {
            let entries: Vec<StoredFavourite> = list
                .entries
                .iter()
                .map(|entry| {
                    let found = copies.get(&entry.id).map_or(&[][..], Vec::as_slice);
                    refresh(entry.clone(), found)
                })
                .collect();
            (entries != list.entries).then_some(FavouriteList {
                name: list.name,
                entries,
            })
        })
        .collect()
}

/// The listed items of `snapshot` that hold the game identifier of an entry of `lists`, by
/// identifier, in the order of the snapshot.
fn copies(lists: &[FavouriteList], snapshot: &Snapshot) -> HashMap<String, Vec<ItemRecord>> {
    let wanted: HashSet<&str> = lists
        .iter()
        .flat_map(|list| &list.entries)
        .map(|entry| entry.id.as_str())
        .collect();
    let mut copies: HashMap<String, Vec<ItemRecord>> = HashMap::new();
    for record in snapshot.items.iter().map(|indexed| &indexed.record) {
        if let Some(id) = game_identifier(snapshot, record)
            && wanted.contains(id.as_str())
        {
            copies.entry(id).or_default().push(record.clone());
        }
    }
    copies
}

/// `entry` taken from the first of its `copies`, kept as it is without copy.
fn refresh(entry: StoredFavourite, copies: &[ItemRecord]) -> StoredFavourite {
    match copies.first() {
        Some(first) => stored(entry.id, first),
        None => entry,
    }
}

/// The entry kept for the item named `key` in `snapshot`, described as the snapshot describes
/// it (in the language of its items); refused if the key names no item of the snapshot, if
/// the item is compact (without game identifier) or hidden by the settings.
pub fn entry(snapshot: &Snapshot, key: &ItemKey) -> Result<StoredFavourite, FavouritesError> {
    let id = key.to_string();
    let listed = snapshot
        .items
        .iter()
        .map(|indexed| (&indexed.record, false));
    let hidden = snapshot
        .hidden_items
        .values()
        .flatten()
        .map(|record| (record, true));
    let (record, hidden) = listed
        .chain(hidden)
        .find(|(record, _)| record.id == id)
        .ok_or(FavouritesError::ItemNotFound)?;
    let identifier = snapshot
        .item_keys
        .identifier(key)
        .ok_or(FavouritesError::CompactItem)?;
    if hidden {
        return Err(FavouritesError::HiddenItem);
    }
    Ok(stored(ItemKey::Game(identifier).to_string(), record))
}

/// Adds items to the move buffer, in their order, each with its outcome (as
/// `BufferService::add_items` does).
pub type AddToBuffer<'a> = dyn Fn(&[ScannedItem]) -> Result<Vec<BulkOutcome>, BufferError> + 'a;

/// Puts the entries `entry_ids` (regardless of ASCII case) of the list `name` of `favourites`
/// (regardless of case) in the buffer through `add`, called once with the items to add in the
/// order of the list: of each entry, the first of its copies (named in `keys`, with the game
/// identifier the scan saw on it); an entry without copy is not found, an entry with several
/// copies reported as taken by its first copy only. An item that the buffer refuses (one that
/// changed in its save since the scan included) is reported as not found. The names reported
/// are those of the entries chosen; an identifier that is not in the list is left out. The
/// outcome is logged.
pub fn put_in_buffer(
    favourites: &FavouritesView,
    name: &str,
    entry_ids: &[String],
    keys: &ItemKeys,
    add: &AddToBuffer<'_>,
) -> Result<BufferedFavourites, FavouritesError> {
    let list = favourites
        .lists
        .iter()
        .find(|list| same_name(&list.name, name))
        .ok_or_else(|| FavouritesError::ListNotFound {
            name: name.to_owned(),
        })?;
    let mut buffered = BufferedFavourites::default();
    let picks: Vec<(&String, Option<ScannedItem>)> = list
        .entries
        .iter()
        .filter(|favourite| {
            entry_ids
                .iter()
                .any(|id| id.eq_ignore_ascii_case(&favourite.entry.id))
        })
        .map(|favourite| {
            let name = &favourite.entry.name;
            if favourite.copies.len() > 1 {
                buffered.first_copy_only.push(name.clone());
            }
            let first = favourite.copies.iter().find_map(|copy| {
                ItemKey::parse(&copy.id).and_then(|key| ScannedItem::of(keys, &key))
            });
            (name, first)
        })
        .collect();
    let items: Vec<ScannedItem> = picks.iter().filter_map(|(_, item)| item.clone()).collect();
    let mut outcomes = add(&items).map_err(FavouritesError::Buffer)?.into_iter();
    for (name, item) in picks {
        let names = match item.and_then(|_| outcomes.next()) {
            Some(BulkOutcome::Added(_)) => &mut buffered.added,
            Some(BulkOutcome::AlreadyInBuffer) => &mut buffered.already_in_buffer,
            Some(BulkOutcome::Refused(_)) | None => &mut buffered.not_found,
        };
        names.push(name.clone());
    }
    tracing::info!(
        "Favourites of the list {} sent to the buffer: {} asked, {} added, {} already there, \
         {} not found",
        list.name,
        entry_ids.len(),
        buffered.added.len(),
        buffered.already_in_buffer.len(),
        buffered.not_found.len()
    );
    Ok(buffered)
}

/// The game identifier of `record`, written as 8 lower-case hexadecimal digits; none for a
/// compact item.
fn game_identifier(snapshot: &Snapshot, record: &ItemRecord) -> Option<String> {
    let key = ItemKey::parse(&record.id)?;
    let identifier = snapshot.item_keys.identifier(&key)?;
    Some(ItemKey::Game(identifier).to_string())
}

/// The entry of game identifier `id` (8 lower-case hexadecimal digits) taken from `record`:
/// its description and where it lies.
fn stored(id: String, record: &ItemRecord) -> StoredFavourite {
    let item = &record.item;
    StoredFavourite {
        id,
        name: item.name.clone(),
        base_name: item.base_name.clone(),
        quality: item.quality.to_owned(),
        code: item.code.clone(),
        category: item.category.code().to_owned(),
        graphic: item.graphic,
        unique_id: item.unique_id,
        set_item_id: item.set_item_id,
        inv_width: item.inv_width,
        inv_height: item.inv_height,
        last_seen: Some(LastSeen {
            owner_type: record.owner_type,
            owner_id: record.owner_id.clone(),
            owner_name: record.owner_name.clone(),
            folder: record.folder.clone(),
            archived: record.archived,
            location: record.location.key(),
            x: record.x,
            y: record.y,
        }),
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_test_tag::tag;
    use std::collections::HashMap;
    use std::path::PathBuf;
    use tracing::Level;

    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::game_mode::GameMode;
    use d2r_core::scan_labels::Location;
    use d2r_game_data::codec_tables::Category;
    use d2r_game_data::language::Language::En;
    use d2r_save::item::Item;

    use std::cell::RefCell;

    use d2r_core::move_buffer::{ItemList, ItemPlace, ItemReference, SaveFile};

    use super::{entry, put_in_buffer, refreshed, view};
    use crate::favourites::favourite_list::{FavouriteList, LastSeen, StoredFavourite};
    use crate::favourites::favourites_service::FavouritesError;
    use crate::favourites::favourites_view::{
        BufferedFavourites, FavouriteItem, FavouriteListView, FavouritesView,
    };
    use crate::item_move::buffer::{BufferError, BulkOutcome, ScannedItem};
    use crate::item_move::move_service::RefusedSource;
    use crate::scan::item_id::{ItemId, OwnerId};
    use crate::scan::item_identities::ItemIdentities;
    use crate::scan::item_key::ItemKey;
    use crate::scan::item_keys::ItemKeys;
    use crate::scan::items_dto::{ContentHash, ItemRecord, OwnerKind};
    use crate::scan::search_index::IndexedItem;
    use crate::scan::snapshot::Snapshot;
    use crate::scan::{Languages, MiscItems};
    use crate::testing::log_capture::captured_with_targets;
    use crate::time::timestamp::Timestamp;

    fn owner(name: &str) -> OwnerId {
        OwnerId {
            folder: String::new(),
            name: name.to_owned(),
        }
    }

    /// The keys of the snapshot: Lydia holds the identifiers 0a and 0b, a compact item, the
    /// identifier 0d (hidden) and a compact hidden item; Eikar holds the identifier 0b, the
    /// identifier 0c twice, then the identifier 0e.
    fn keys() -> ItemKeys {
        ItemKeys::of(&[
            (
                owner("Lydia"),
                vec![Some(0x0a), Some(0x0b), None, Some(0x0d), None],
            ),
            (
                owner("Eikar"),
                vec![Some(0x0b), Some(0x0c), Some(0x0c), Some(0x0e)],
            ),
        ])
    }

    /// The record of the item `number` of `name`, of game identifier `identifier`, a Hand
    /// Axe named `item_name`.
    fn record(name: &str, number: usize, identifier: Option<u32>, item_name: &str) -> ItemRecord {
        let key = keys().key(
            &ItemId {
                owner: owner(name),
                number,
            },
            identifier,
        );
        let mut item = ItemDescriber::game(GameKind::Warlock).describe_item(
            &Item {
                code: "hax".to_owned(),
                ..Item::new(0)
            },
            1,
            En,
        );
        item.name = item_name.to_owned();
        ItemRecord {
            id: key.to_string(),
            item,
            owner_type: OwnerKind::Character,
            owner_id: format!("/{name}"),
            owner_name: name.to_owned(),
            owner_class: Some("Amazon".to_owned()),
            owner_class_id: Some(0),
            folder: String::new(),
            archived: false,
            location: Location::Inventory,
            location_label: "Inventory".to_owned(),
            x: 0,
            y: 0,
            content_hash: ContentHash(0),
            compact: identifier.is_none(),
            duplicate_id: keys().is_duplicate(identifier),
        }
    }

    /// The listed items of the snapshot, in its order.
    fn listed() -> [ItemRecord; 7] {
        [
            record("Lydia", 0, Some(0x0a), "Axe A"),
            record("Lydia", 1, Some(0x0b), "Axe B of Lydia"),
            record("Lydia", 2, None, "Compact axe"),
            record("Eikar", 0, Some(0x0b), "Axe B of Eikar"),
            record("Eikar", 1, Some(0x0c), "Axe C 1"),
            record("Eikar", 2, Some(0x0c), "Axe C 2"),
            record("Eikar", 3, Some(0x0e), "Axe in no list"),
        ]
    }

    /// A snapshot of the [`listed`] items, Lydia's items 3 and 4 hidden.
    fn snapshot() -> Snapshot {
        Snapshot {
            scanned_at: Timestamp::from_millis(0),
            fingerprint: 0,
            root: PathBuf::from("saves"),
            languages: Languages { ui: En, items: En },
            misc_items: MiscItems::Hidden,
            game_mode: GameMode::default(),
            game_modes: Vec::new(),
            root_exists: true,
            folders: Vec::new(),
            characters: Vec::new(),
            stashes: Vec::new(),
            chronicles: Vec::new(),
            items: listed().into_iter().map(IndexedItem::new).collect(),
            hidden_cells: HashMap::new(),
            hidden_items: HashMap::from([(
                "/Lydia".to_owned(),
                vec![
                    record("Lydia", 3, Some(0x0d), "Hidden axe"),
                    record("Lydia", 4, None, "Hidden compact axe"),
                ],
            )]),
            inventory_carry_conflicts: HashMap::new(),
            experiences: HashMap::new(),
            stats: HashMap::new(),
            mercenary_stats: HashMap::new(),
            mercenaries: HashMap::new(),
            quests: HashMap::new(),
            skills: HashMap::new(),
            auras: HashMap::new(),
            read_characters: HashMap::new(),
            signatures: Vec::new(),
            item_keys: keys(),
            other_modes: Vec::new(),
            identities: ItemIdentities::default(),
        }
    }

    /// The entry of game identifier `id`, named `name`.
    fn stored(id: &str, name: &str) -> StoredFavourite {
        StoredFavourite {
            id: id.to_owned(),
            name: name.to_owned(),
            base_name: "Hand Axe".to_owned(),
            quality: "normal".to_owned(),
            code: "hax".to_owned(),
            category: "weap".to_owned(),
            graphic: None,
            unique_id: None,
            set_item_id: None,
            inv_width: 1,
            inv_height: 3,
            last_seen: None,
        }
    }

    /// `entry` as last seen in the inventory of `name`, in the cell (0, 0).
    fn seen(entry: StoredFavourite, name: &str) -> StoredFavourite {
        StoredFavourite {
            last_seen: Some(LastSeen {
                owner_type: OwnerKind::Character,
                owner_id: format!("/{name}"),
                owner_name: name.to_owned(),
                folder: String::new(),
                archived: false,
                location: "inventory".to_owned(),
                x: 0,
                y: 0,
            }),
            ..entry
        }
    }

    #[tag(unit)]
    #[test]
    fn each_entry_is_seen_with_the_listed_items_that_hold_its_identifier() {
        let [axe_a, axe_b_lydia, _, axe_b_eikar, axe_c_1, axe_c_2, _] = listed();
        let entries = [
            stored("0000000c", "Axe C"),
            stored("0000000a", "Axe A"),
            stored("0000000b", "Axe B"),
            // not found, or hidden: no copy
            stored("00000099", "Sold axe"),
            stored("0000000d", "Hidden axe"),
        ];
        let lists = vec![
            FavouriteList {
                name: "Axes".to_owned(),
                entries: entries.to_vec(),
            },
            FavouriteList::new("Empty".to_owned()),
        ];
        let item =
            |entry: StoredFavourite, copies: Vec<ItemRecord>| FavouriteItem { entry, copies };

        assert_eq!(
            view(lists, &snapshot()),
            FavouritesView {
                lists: vec![
                    FavouriteListView {
                        name: "Axes".to_owned(),
                        entries: vec![
                            // the copies of an identifier, in the order of the snapshot, the
                            // entry refreshed from the first one
                            item(
                                seen(stored("0000000c", "Axe C 1"), "Eikar"),
                                vec![axe_c_1, axe_c_2]
                            ),
                            item(seen(stored("0000000a", "Axe A"), "Lydia"), vec![axe_a]),
                            item(
                                seen(stored("0000000b", "Axe B of Lydia"), "Lydia"),
                                vec![axe_b_lydia, axe_b_eikar]
                            ),
                            // not found: kept as it is
                            item(entries[3].clone(), Vec::new()),
                            item(entries[4].clone(), Vec::new()),
                        ],
                    },
                    FavouriteListView {
                        name: "Empty".to_owned(),
                        entries: Vec::new(),
                    },
                ],
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_in_several_lists_is_seen_with_its_copies_in_each_of_them() {
        let [_, axe_b_lydia, _, axe_b_eikar, ..] = listed();
        let lists = ["Magic find", "Trade"].map(|name| FavouriteList {
            name: name.to_owned(),
            entries: vec![stored("0000000b", "Axe B")],
        });
        let seen_in = |name: &str| FavouriteListView {
            name: name.to_owned(),
            entries: vec![FavouriteItem {
                entry: seen(stored("0000000b", "Axe B of Lydia"), "Lydia"),
                copies: vec![axe_b_lydia.clone(), axe_b_eikar.clone()],
            }],
        };

        assert_eq!(
            view(lists.to_vec(), &snapshot()),
            FavouritesView {
                lists: vec![seen_in("Magic find"), seen_in("Trade")],
            }
        );
        // and refreshed in each of them
        assert_eq!(
            refreshed(lists.to_vec(), &snapshot()),
            ["Magic find", "Trade"].map(|name| FavouriteList {
                name: name.to_owned(),
                entries: vec![seen(stored("0000000b", "Axe B of Lydia"), "Lydia")],
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn the_entry_of_an_item_is_taken_from_its_description_in_the_snapshot() {
        let mut snapshot = snapshot();
        let gloves = &mut snapshot.items[0].record.item;
        gloves.name = "Venom Grip".to_owned();
        gloves.base_name = "Demonhide Gloves".to_owned();
        gloves.quality = "unique";
        gloves.code = "xlg".to_owned();
        gloves.category = Category::Gloves;
        gloves.graphic = Some(3);
        gloves.unique_id = Some(258);
        gloves.set_item_id = Some(12);
        gloves.inv_width = 2;
        gloves.inv_height = 4;
        let record = &mut snapshot.items[0].record;
        record.folder = "Season 1".to_owned();
        record.owner_id = "Season 1/Lydia".to_owned();
        record.archived = true;
        record.location = Location::Equipped(10);
        record.location_label = "Equipped — Gloves".to_owned();
        record.x = 10;

        assert_eq!(
            entry(&snapshot, &ItemKey::Game(0x0a)),
            Ok(StoredFavourite {
                id: "0000000a".to_owned(),
                name: "Venom Grip".to_owned(),
                base_name: "Demonhide Gloves".to_owned(),
                quality: "unique".to_owned(),
                code: "xlg".to_owned(),
                category: "glov".to_owned(),
                graphic: Some(3),
                unique_id: Some(258),
                set_item_id: Some(12),
                inv_width: 2,
                inv_height: 4,
                // where it lies, without the labels of the interface language
                last_seen: Some(LastSeen {
                    owner_type: OwnerKind::Character,
                    owner_id: "Season 1/Lydia".to_owned(),
                    owner_name: "Lydia".to_owned(),
                    folder: "Season 1".to_owned(),
                    archived: true,
                    location: "equipped".to_owned(),
                    x: 10,
                    y: 0,
                }),
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn a_copy_of_a_duplicated_identifier_is_kept_by_that_identifier() {
        let snapshot = snapshot();
        assert_eq!(
            entry(
                &snapshot,
                &ItemKey::Duplicate {
                    owner: owner("Eikar"),
                    identifier: 0x0b,
                }
            ),
            Ok(seen(stored("0000000b", "Axe B of Eikar"), "Eikar"))
        );
        // its save holds it twice: named by its number
        assert_eq!(
            entry(
                &snapshot,
                &ItemKey::Compact(ItemId {
                    owner: owner("Eikar"),
                    number: 2,
                })
            ),
            Ok(seen(stored("0000000c", "Axe C 2"), "Eikar"))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_compact_a_hidden_or_an_unknown_item_is_refused() {
        let snapshot = snapshot();
        let lydia = |number| {
            ItemKey::Compact(ItemId {
                owner: owner("Lydia"),
                number,
            })
        };
        let refusals = [
            lydia(2),
            ItemKey::Game(0x0d),
            // compact and hidden: compact first, like the buffer
            lydia(4),
            ItemKey::Game(0x99),
            // a duplicated identifier, named by itself
            ItemKey::Game(0x0b),
        ]
        .map(|key| entry(&snapshot, &key));
        assert_eq!(
            refusals,
            [
                Err(FavouritesError::CompactItem),
                Err(FavouritesError::HiddenItem),
                Err(FavouritesError::CompactItem),
                Err(FavouritesError::ItemNotFound),
                Err(FavouritesError::ItemNotFound),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn only_the_lists_whose_entries_a_scan_changes_are_refreshed() {
        let unchanged = FavouriteList {
            name: "Up to date".to_owned(),
            entries: vec![seen(stored("0000000a", "Axe A"), "Lydia")],
        };
        let not_found = FavouriteList {
            name: "Sold".to_owned(),
            entries: vec![stored("00000099", "Sold axe")],
        };
        let stale = FavouriteList {
            name: "Stale".to_owned(),
            entries: vec![
                stored("00000099", "Sold axe"),
                stored("0000000c", "Old name"),
                seen(stored("0000000a", "Axe A"), "Lydia"),
            ],
        };

        assert_eq!(
            refreshed(vec![unchanged, stale, not_found], &snapshot()),
            [FavouriteList {
                name: "Stale".to_owned(),
                entries: vec![
                    stored("00000099", "Sold axe"),
                    seen(stored("0000000c", "Axe C 1"), "Eikar"),
                    seen(stored("0000000a", "Axe A"), "Lydia"),
                ],
            }]
        );
    }

    /// The lists of [`snapshot`]: "Axes" holds the identifiers 0c (twice in Eikar's save), 0a,
    /// 99 (in no save), 0b (held by Lydia then Eikar) and 0e.
    fn axes() -> FavouritesView {
        let entries = vec![
            stored("0000000c", "Axe C"),
            stored("0000000a", "Axe A"),
            stored("00000099", "Sold axe"),
            stored("0000000b", "Axe B"),
            stored("0000000e", "Axe E"),
        ];
        let lists = vec![FavouriteList {
            name: "Axes".to_owned(),
            entries,
        }];
        view(lists, &snapshot())
    }

    /// The identifiers of every entry of the list "Axes" of [`axes`].
    fn every_axe() -> Vec<String> {
        axes().lists[0]
            .entries
            .iter()
            .map(|favourite| favourite.entry.id.clone())
            .collect()
    }

    /// The item `number` of `name`.
    fn item(name: &str, number: usize) -> ItemId {
        ItemId {
            owner: owner(name),
            number,
        }
    }

    /// The item `number` of `name`, whose game identifier the scan saw as `identifier`.
    fn scanned(name: &str, number: usize, identifier: u32) -> ScannedItem {
        ScannedItem {
            id: item(name, number),
            identifier: Some(identifier),
        }
    }

    /// A reference added to the buffer.
    fn reference() -> ItemReference {
        ItemReference {
            file: SaveFile {
                folder: String::new(),
                name: "Eikar.d2s".to_owned(),
            },
            place: ItemPlace {
                list: ItemList::Character,
                byte_range: 0..1,
            },
            identifier: Some(0x0c),
            hash: 0,
            name: "Axe".to_owned(),
        }
    }

    fn names(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[tag(unit)]
    #[test]
    fn each_entry_chosen_puts_its_first_copy_in_the_buffer_and_reports_each_outcome() {
        let asked = RefCell::new(Vec::new());
        let buffered = put_in_buffer(&axes(), "AXES", &every_axe(), &keys(), &|items| {
            asked.borrow_mut().extend_from_slice(items);
            Ok(vec![
                BulkOutcome::Added(reference()),
                BulkOutcome::AlreadyInBuffer,
                BulkOutcome::Added(reference()),
                BulkOutcome::Refused(BufferError::SourceNotAllowed(RefusedSource::Corpse)),
            ])
        });

        // the first copy of each entry, in the order of the list, with the game identifier
        // the scan saw on it
        assert_eq!(
            asked.into_inner(),
            [
                scanned("Eikar", 1, 0x0c),
                scanned("Lydia", 0, 0x0a),
                scanned("Lydia", 1, 0x0b),
                scanned("Eikar", 3, 0x0e)
            ]
        );
        assert_eq!(
            buffered,
            Ok(BufferedFavourites {
                // the names of the entries, refreshed from their first copy
                added: names(&["Axe C 1", "Axe B of Lydia"]),
                already_in_buffer: names(&["Axe A"]),
                // not in the saves, or refused by the buffer, in the order of the list
                not_found: names(&["Sold axe", "Axe in no list"]),
                first_copy_only: names(&["Axe C 1", "Axe B of Lydia"]),
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn only_the_entries_chosen_go_to_the_buffer_and_are_reported_in_the_order_of_the_list() {
        let asked = RefCell::new(Vec::new());
        // in another order than the list, one twice and in upper case, one that left the list
        let chosen = names(&["0000000E", "00000099", "0000000e", "12345678", "0000000a"]);
        let buffered = put_in_buffer(&axes(), "Axes", &chosen, &keys(), &|items| {
            asked.borrow_mut().extend_from_slice(items);
            Ok(vec![
                BulkOutcome::Added(reference()),
                BulkOutcome::Added(reference()),
            ])
        });

        assert_eq!(
            asked.into_inner(),
            [scanned("Lydia", 0, 0x0a), scanned("Eikar", 3, 0x0e)]
        );
        assert_eq!(
            buffered,
            Ok(BufferedFavourites {
                added: names(&["Axe A", "Axe in no list"]),
                already_in_buffer: Vec::new(),
                not_found: names(&["Sold axe"]),
                // the entries held by several items were not chosen
                first_copy_only: Vec::new(),
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn the_entries_put_in_the_buffer_are_logged_by_outcome_with_their_list() {
        // 5 entries of the list, and one that left it
        let mut chosen = every_axe();
        chosen.push("12345678".to_owned());
        let (_, logged) = captured_with_targets(|| {
            put_in_buffer(&axes(), "AXES", &chosen, &keys(), &|_| {
                Ok(vec![
                    BulkOutcome::Added(reference()),
                    BulkOutcome::AlreadyInBuffer,
                    BulkOutcome::Added(reference()),
                    BulkOutcome::Added(reference()),
                ])
            })
        });
        assert_eq!(
            logged,
            [(
                Level::INFO,
                "d2r_app::favourites::favourite_items",
                "Favourites of the list Axes sent to the buffer: 6 asked, 3 added, \
                 1 already there, 1 not found"
                    .to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn no_entry_chosen_puts_nothing_in_the_buffer() {
        let asked = RefCell::new(None);
        let buffered = put_in_buffer(&axes(), "Axes", &[], &keys(), &|items| {
            *asked.borrow_mut() = Some(items.to_vec());
            Ok(Vec::new())
        });
        assert_eq!(asked.into_inner(), Some(Vec::new()));
        assert_eq!(buffered, Ok(BufferedFavourites::default()));
    }

    /// A buffer that cannot be written.
    fn unwritable(_: &[ScannedItem]) -> Result<Vec<BulkOutcome>, BufferError> {
        Err(BufferError::Unwritable("disk full".to_owned()))
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_list_is_not_put_in_the_buffer() {
        assert_eq!(
            put_in_buffer(&axes(), "Runes", &[], &keys(), &unwritable),
            Err(FavouritesError::ListNotFound {
                name: "Runes".to_owned()
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn a_buffer_that_cannot_be_written_is_an_error() {
        assert_eq!(
            put_in_buffer(&axes(), "Axes", &every_axe(), &keys(), &unwritable),
            Err(FavouritesError::Buffer(BufferError::Unwritable(
                "disk full".to_owned()
            )))
        );
    }
}
