//! Scan of a shared stash: its `.d2i` as read, its
//! information and counters, and its items described and located.

use std::path::Path;

use d2r_core::describe::described_item::DescribedItem;
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::game_mode::GameMode;
use d2r_core::scan_labels::{Location, materials_location, stash_name};
use d2r_game_data::codec_tables::Category;
use d2r_save::chronicle::Chronicle;
use d2r_save::error::ReadError;
use d2r_save::item::Item;
use d2r_save::stash::{StashTab, TabKind};

use crate::save_files::file_name;
use crate::save_store::{FileMetadata, SaveError, SaveStoreError};
use crate::scan::items_dto::{ItemRecord, OwnerKind};
use crate::scan::saves_dto::{OccupiedCells, StashInfo};
use crate::scan::{
    Languages, Owner, ScanView, describer_of, is_hidden, is_ignored, item_hash, occupied_cells,
    position,
};
use crate::time::timestamp::Timestamp;

/// A scanned shared stash.
#[derive(Debug, PartialEq)]
pub struct ScannedStash {
    /// The stash.
    pub stash: StashInfo,
    /// Its listed items.
    pub items: Vec<ItemRecord>,
    /// Cells of its normal tabs taken by its hidden items and by the items the scan ignores.
    pub hidden_cells: Vec<OccupiedCells>,
    /// The hidden items of its normal tabs, for the layouts.
    pub hidden_items: Vec<ItemRecord>,
    /// Its Chronicle tab (Reign of the Warlock), read or why it could not be; none when the
    /// stash has no Chronicle tab or its file could not be read.
    pub chronicle: Option<Result<Chronicle, ReadError>>,
}

/// The Chronicle of a shared stash, carried by the snapshot for the collection of its mode.
#[derive(Clone, Debug, PartialEq)]
pub struct StashChronicle {
    /// Identifier of the stash (`/<file>`).
    pub stash_id: String,
    /// Its finds, or why its Chronicle tab could not be read.
    pub chronicle: Result<Chronicle, ReadError>,
}

/// Scans the shared stash saved in `file`, in the saves folder (the scan ignores the shared
/// stashes of the archive folders), as read from its file (`read`: the tabs and the bytes of
/// the file); `metadata` are those of the file. Its items are described with the tables of its
/// kind of game.
pub fn scan_stash(
    read: Result<(&[StashTab], &[u8]), SaveStoreError>,
    file: &Path,
    metadata: FileMetadata,
    view: ScanView<'_>,
) -> ScannedStash {
    let file_name = file_name(file);
    let source = Source {
        id: format!("/{file_name}"),
        name: stash_name(&file_name, view.languages.ui),
        mode: GameMode::of_shared_stash(&file_name),
        file: file_name,
        last_modified: metadata.modified,
    };
    match read {
        Ok((tabs, bytes)) => readable(source, tabs, bytes, view),
        Err(error) => unreadable(source, SaveError::Store(error)),
    }
}

/// A stash read from its file `bytes`: its information, counters and listed items. An item the
/// scan ignores ([`is_ignored`]) only keeps its cells in a normal tab.
fn readable(source: Source, tabs: &[StashTab], bytes: &[u8], view: ScanView<'_>) -> ScannedStash {
    let ScanView {
        languages,
        misc_items,
        keys,
    } = view;
    let kind = source.mode.game_kind;
    let owner = Owner {
        kind: OwnerKind::Stash,
        id: &source.id,
        name: &source.name,
        class_name: None,
        class_id: None,
        folder: "",
        key_name: &source.file,
        keys,
        ui: languages.ui,
    };
    let mut items = Vec::new();
    // the cells of the ignored items of the normal tabs
    let mut ignored_cells = Vec::new();
    let mut number = 0;
    let mut normal_tabs = 0;
    let mut materials_tab = false;
    let mut gold = 0;
    let mut error = None;
    let mut chronicle = None;
    for tab in tabs {
        gold += u64::from(tab.gold);
        match tab.kind {
            TabKind::Materials => {
                materials_tab = true;
                for item in &tab.items {
                    let describer = describer_of(kind, item);
                    let (stack, quantity) =
                        stack(&describer, &owner, number, item, bytes, languages);
                    if quantity > 0 && !is_ignored(kind, item) {
                        items.push(stack);
                    }
                    number += 1;
                }
            }
            TabKind::Normal => {
                // only the normal tabs are numbered, as in the game
                normal_tabs += 1;
                let location = Location::StashTab(normal_tabs);
                for item in &tab.items {
                    let described =
                        describer_of(kind, item).describe_item(item, STASH_LEVEL, languages.items);
                    let record = owner.record(
                        (number, item.identifier),
                        described,
                        location,
                        position(item),
                        item_hash(bytes, item),
                    );
                    if is_ignored(kind, item) {
                        ignored_cells.push(occupied_cells(&record));
                    } else {
                        items.push(record);
                    }
                    number += 1;
                }
            }
            // a chronicle tab has no item but its finds, its error not that of the stash
            TabKind::Chronicle => {
                chronicle = Some(match &tab.error {
                    Some(tab_error) => Err(tab_error.clone()),
                    None => Ok(tab.chronicle.clone().unwrap_or_default()),
                });
                continue;
            }
            // an unknown tab is not listed
            TabKind::Unknown(_) => continue,
        }
        if let Some(tab_error) = &tab.error {
            error = Some(tab_error.clone());
        }
    }
    // the hidden items of the normal tabs are served for the layouts, never listed nor counted
    let hidden_items: Vec<ItemRecord> = items
        .iter()
        .filter(|record| {
            is_hidden(kind, record, misc_items) && matches!(record.location, Location::StashTab(_))
        })
        .cloned()
        .collect();
    let hidden_cells = hidden_items
        .iter()
        .map(occupied_cells)
        .chain(ignored_cells)
        .collect();
    items.retain(|record| !is_hidden(kind, record, misc_items));
    let count = |filter: fn(&ItemRecord) -> bool| -> u64 {
        items
            .iter()
            .filter(|record| filter(record))
            .map(units)
            .sum()
    };
    let runes = count(|r| r.item.category == Category::Rune);
    let gems = count(|r| r.item.category == Category::Gem);
    let materials = count(|r| r.location == Location::StashMaterials);
    let uniques = count(|r| r.item.quality == "unique");
    let sets = count(|r| r.item.quality == "set");
    let runewords = count(|r| r.item.runeword);
    ScannedStash {
        stash: StashInfo {
            id: source.id,
            name: source.name,
            file: source.file,
            game_kind: source.mode.game_kind,
            hardcore: source.mode.hardcore,
            last_modified: source.last_modified,
            tab_count: normal_tabs + if materials_tab { 3 } else { 0 },
            item_count: items.len(),
            error: error.map(SaveError::Format),
            normal_tabs,
            materials_tab,
            gold,
            runes,
            gems,
            materials,
            uniques,
            sets,
            runewords,
        },
        items,
        hidden_cells,
        hidden_items,
        chronicle,
    }
}

/// Number of items `record` holds: the quantity of a stack of the materials tab, otherwise 1.
pub(crate) fn units(record: &ItemRecord) -> u64 {
    if matches!(
        record.location,
        Location::StashRunes | Location::StashGems | Location::StashMaterials
    ) {
        u64::from(record.item.quantity.unwrap_or(0))
    } else {
        1
    }
}

/// Stack of the materials tab (Reign of the Warlock), numbered `number`, and its quantity
/// read in the file `bytes`. One stack per type of item, in the Runes, Gems or Materials tab by its
/// category, without position; its quantity is the size of the stack (0 at least), an empty
/// stack being no owned item.
fn stack(
    describer: &ItemDescriber<'_>,
    owner: &Owner<'_>,
    number: usize,
    item: &Item,
    bytes: &[u8],
    languages: Languages,
) -> (ItemRecord, u16) {
    let quantity = item
        .stack_size
        .map(u16::from)
        .or(item.quantity)
        .unwrap_or(1);
    let described = describer.describe_item(item, STASH_LEVEL, languages.items);
    let location = materials_location(described.category);
    let described = DescribedItem {
        quantity: Some(quantity),
        ..described
    };
    (
        owner.record(
            (number, item.identifier),
            described,
            location,
            (0, 0),
            item_hash(bytes, item),
        ),
        quantity,
    )
}

/// Level at which the items of a shared stash are described.
pub(crate) const STASH_LEVEL: i32 = 99;

/// What the scan knows of a stash before reading its file.
struct Source {
    /// `/<file name>`: the stash is in the saves folder.
    id: String,
    /// Name of the stash in the interface language.
    name: String,
    /// Name of the file.
    file: String,
    /// Its mode, read from the name of its file.
    mode: GameMode,
    /// Date of the file.
    last_modified: Timestamp,
}

/// A stash whose file could not be read: no tab, no item.
fn unreadable(source: Source, error: SaveError) -> ScannedStash {
    ScannedStash {
        stash: StashInfo {
            id: source.id,
            name: source.name,
            file: source.file,
            game_kind: source.mode.game_kind,
            hardcore: source.mode.hardcore,
            last_modified: source.last_modified,
            tab_count: 0,
            item_count: 0,
            error: Some(error),
            normal_tabs: 0,
            materials_tab: false,
            gold: 0,
            runes: 0,
            gems: 0,
            materials: 0,
            uniques: 0,
            sets: 0,
            runewords: 0,
        },
        items: Vec::new(),
        hidden_cells: Vec::new(),
        hidden_items: Vec::new(),
        chronicle: None,
    }
}

#[cfg(test)]
mod tests {

    use d2r_core::game_mode::GameMode;
    use d2r_core::scan_labels::Location;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language;
    use d2r_test_tag::tag;

    use d2r_core::move_buffer::content_hash;
    use d2r_save::chronicle::{Chronicle, ChronicleFind};
    use d2r_save::error::ReadError;
    use d2r_save::item::{FLAG_RUNEWORD, Item, ItemFlags, QualityData};
    use d2r_save::stash::{StashTab, TabKind, read_d2i};

    use super::{ScannedStash, Source, readable, scan_stash};
    use crate::save_store::{SaveError, SaveStore, SaveStoreError};
    use crate::scan::item_keys::{ItemKeys, number_of};
    use crate::scan::items_dto::{ContentHash, ItemRecord, OwnerKind};
    use crate::scan::numbered_items::stash_items;
    use crate::scan::saves_dto::{OccupiedCells, StashInfo};
    use crate::scan::{Languages, MiscItems, ScanView};
    use crate::testing::save_store::{FakeStore, saves};
    use crate::time::timestamp::Timestamp;

    const ENGLISH: Languages = Languages {
        ui: Language::En,
        items: Language::En,
    };

    /// Scans the stash `file` of the fake store.
    fn scan(store: &FakeStore, file: &str, languages: Languages) -> ScannedStash {
        let path = saves(file);
        let read = store.read(&path).map(|bytes| (read_d2i(&bytes), bytes));
        scan_stash(
            read.as_ref()
                .map(|(tabs, bytes)| (tabs.as_slice(), bytes.as_slice()))
                .map_err(Clone::clone),
            &path,
            store.metadata(&path).expect("metadata"),
            ScanView {
                languages,
                misc_items: MiscItems::Hidden,
                keys: &ItemKeys::default(),
            },
        )
    }

    #[tag(unit)]
    #[test]
    fn an_unreadable_file_is_a_stash_with_the_store_error() {
        let store = FakeStore::new(&[], &[]).with_file(
            "SharedStashHardCoreV2.d2i",
            Err("access denied"),
            1_767_225_600_000,
        );
        assert_eq!(
            scan(&store, "SharedStashHardCoreV2.d2i", ENGLISH),
            ScannedStash {
                stash: StashInfo {
                    id: "/SharedStashHardCoreV2.d2i".to_owned(),
                    name: "Shared stash HC".to_owned(),
                    file: "SharedStashHardCoreV2.d2i".to_owned(),
                    game_kind: GameKind::Expansion,
                    hardcore: true,
                    last_modified: Timestamp::from_millis(1_767_225_600_000),
                    tab_count: 0,
                    item_count: 0,
                    error: Some(SaveError::Store(SaveStoreError::Unreadable {
                        file: saves("SharedStashHardCoreV2.d2i"),
                        reason: "access denied".to_owned(),
                    })),
                    normal_tabs: 0,
                    materials_tab: false,
                    gold: 0,
                    runes: 0,
                    gems: 0,
                    materials: 0,
                    uniques: 0,
                    sets: 0,
                    runewords: 0,
                },
                items: Vec::new(),
                hidden_cells: Vec::new(),
                hidden_items: Vec::new(),
                chronicle: None,
            }
        );
    }

    /// Bytes of the items built by the tests, as if read from their file.
    const ITEM_BYTES: [u8; 8] = [0; 8];

    /// Scans already read tabs of the stash `/SharedStashSoftCoreV2.d2i`, active, its
    /// miscellaneous items hidden.
    fn stash(tabs: Vec<StashTab>, languages: Languages) -> ScannedStash {
        stash_with(tabs, languages, MiscItems::Hidden)
    }

    /// Scans already read tabs of the stash `/SharedStashSoftCoreV2.d2i`, active, its
    /// miscellaneous items `misc_items`.
    fn stash_with(
        tabs: Vec<StashTab>,
        languages: Languages,
        misc_items: MiscItems,
    ) -> ScannedStash {
        let source = Source {
            id: "/SharedStashSoftCoreV2.d2i".to_owned(),
            name: "Shared stash SC".to_owned(),
            file: "SharedStashSoftCoreV2.d2i".to_owned(),
            mode: GameMode::new(GameKind::Expansion, false),
            last_modified: Timestamp::from_millis(0),
        };
        readable(
            source,
            &tabs,
            &ITEM_BYTES,
            ScanView {
                languages,
                misc_items,
                keys: &ItemKeys::default(),
            },
        )
    }

    /// Tab of type `kind` with its gold and items.
    fn tab(kind: TabKind, gold: u32, items: Vec<Item>) -> StashTab {
        StashTab {
            index: 0,
            version: 105,
            byte_range: 0..0,
            kind,
            gold,
            items,
            item_list: None,
            error: None,
            chronicle: None,
        }
    }

    /// Item `code` stored at the column `x` and the row `y`.
    fn item(code: &str, x: u16, y: u16) -> Item {
        Item {
            code: code.to_owned(),
            x,
            y,
            byte_range: 0..ITEM_BYTES.len(),
            ..Item::new(0)
        }
    }

    /// Number, location, label, column, row, name and quantity of a record.
    type Place<'a> = (&'a str, Location, &'a str, u16, u16, &'a str, Option<u16>);

    /// Places of records.
    fn places<'a>(items: impl IntoIterator<Item = &'a ItemRecord>) -> Vec<Place<'a>> {
        items
            .into_iter()
            .map(|r| {
                (
                    r.id.as_str(),
                    r.location,
                    r.location_label.as_str(),
                    r.x,
                    r.y,
                    r.item.name.as_str(),
                    r.item.quantity,
                )
            })
            .collect()
    }

    #[tag(unit)]
    #[test]
    fn the_normal_tabs_are_numbered_without_the_chronicle_nor_an_unknown_tab_and_the_gold_of_all_tabs_is_summed()
     {
        let scanned = stash(
            vec![
                tab(
                    TabKind::Normal,
                    10,
                    vec![item("r08", 2, 3), item("r09", 4, 5)],
                ),
                tab(TabKind::Chronicle, 200, vec![item("r10", 0, 0)]),
                tab(TabKind::Unknown(7), 0, vec![item("r12", 0, 0)]),
                tab(TabKind::Normal, 0, Vec::new()),
                tab(TabKind::Normal, 3000, vec![item("r11", 6, 7)]),
            ],
            ENGLISH,
        );
        assert_eq!(
            places(&scanned.items),
            [
                (
                    "/SharedStashSoftCoreV2.d2i#0",
                    Location::StashTab(1),
                    "Tab 1",
                    2,
                    3,
                    "Ral Rune",
                    None
                ),
                (
                    "/SharedStashSoftCoreV2.d2i#1",
                    Location::StashTab(1),
                    "Tab 1",
                    4,
                    5,
                    "Ort Rune",
                    None
                ),
                (
                    "/SharedStashSoftCoreV2.d2i#2",
                    Location::StashTab(3),
                    "Tab 3",
                    6,
                    7,
                    "Amn Rune",
                    None
                ),
            ]
        );
        let info = &scanned.stash;
        assert_eq!(
            (
                info.normal_tabs,
                info.tab_count,
                info.materials_tab,
                info.gold,
                info.item_count
            ),
            (3, 3, false, 3210, 3)
        );
    }

    #[tag(unit)]
    #[test]
    fn the_items_of_a_stash_are_described_with_the_tables_of_its_kind_of_game() {
        // The Battlebranch requires level 25 in the Expansion, 17 in Reign of the Warlock
        let battlebranch = Item {
            quality: QualityData::Unique { row: 51 },
            ..item("pax", 0, 0)
        };
        let scanned = stash(vec![tab(TabKind::Normal, 0, vec![battlebranch])], ENGLISH);
        assert_eq!(scanned.items[0].item.level_req, Some(25));
    }

    /// Stack `code` of the materials tab, its size and quantity read in the file.
    fn stack(code: &str, stack_size: Option<u8>, quantity: Option<u16>) -> Item {
        Item {
            stack_size,
            quantity,
            ..item(code, 5, 1)
        }
    }

    #[tag(unit)]
    #[test]
    fn a_stack_of_the_materials_tab_has_its_size_as_quantity_and_an_empty_one_is_not_listed() {
        let scanned = stash(
            vec![
                tab(TabKind::Normal, 0, vec![item("r08", 2, 3)]),
                tab(
                    TabKind::Materials,
                    0,
                    vec![
                        stack("glb", Some(21), Some(4)),
                        stack("r33", Some(0), None),
                        stack("toa", None, Some(3)),
                        stack("r32", None, Some(0)),
                        stack("gzv", None, None),
                    ],
                ),
                tab(TabKind::Normal, 0, vec![item("r09", 4, 5)]),
            ],
            ENGLISH,
        );
        assert_eq!(
            places(&scanned.items),
            [
                (
                    "/SharedStashSoftCoreV2.d2i#0",
                    Location::StashTab(1),
                    "Tab 1",
                    2,
                    3,
                    "Ral Rune",
                    None
                ),
                (
                    "/SharedStashSoftCoreV2.d2i#1",
                    Location::StashGems,
                    "Gems",
                    0,
                    0,
                    "Flawless Sapphire",
                    Some(21)
                ),
                (
                    "/SharedStashSoftCoreV2.d2i#3",
                    Location::StashMaterials,
                    "Materials",
                    0,
                    0,
                    "Token of Absolution",
                    Some(3)
                ),
                (
                    "/SharedStashSoftCoreV2.d2i#5",
                    Location::StashGems,
                    "Gems",
                    0,
                    0,
                    "Flawless Amethyst",
                    Some(1)
                ),
                (
                    "/SharedStashSoftCoreV2.d2i#6",
                    Location::StashTab(2),
                    "Tab 2",
                    4,
                    5,
                    "Ort Rune",
                    None
                ),
            ]
        );
        let info = &scanned.stash;
        assert_eq!(
            (
                info.normal_tabs,
                info.tab_count,
                info.materials_tab,
                info.item_count
            ),
            (2, 5, true, 5)
        );
    }

    /// Row of no unique and no set item: the item keeps the name of its base.
    const NO_ROW: u16 = 4095;
    // quality data without affix nor known row
    const NORMAL: QualityData = QualityData::Normal { charm_affix: None };
    const SET: QualityData = QualityData::Set { row: NO_ROW };
    const UNIQUE: QualityData = QualityData::Unique { row: NO_ROW };

    /// Item `code` of `quality` with `flags`.
    fn quality(code: &str, quality: QualityData, flags: u32) -> Item {
        Item {
            quality,
            flags: ItemFlags::new(flags),
            ..item(code, 0, 0)
        }
    }

    #[tag(unit)]
    #[test]
    fn a_stack_counts_its_quantity_an_item_one_and_the_potions_are_neither_listed_nor_counted() {
        let scanned = stash(
            vec![
                tab(
                    TabKind::Normal,
                    0,
                    vec![
                        item("r08", 0, 0),
                        item("gcv", 0, 0),
                        item("toa", 0, 0),
                        quality("rin", UNIQUE, 0),
                        quality("amu", SET, 0),
                        quality("crs", NORMAL, FLAG_RUNEWORD),
                        item("hp1", 0, 0),
                    ],
                ),
                tab(
                    TabKind::Materials,
                    0,
                    vec![
                        stack("r10", Some(5), None),
                        stack("gcv", Some(7), None),
                        stack("toa", Some(3), None),
                        stack("r11", Some(0), None),
                    ],
                ),
            ],
            ENGLISH,
        );
        let info = &scanned.stash;
        assert_eq!(
            (
                info.item_count,
                info.runes,
                info.gems,
                info.materials,
                info.uniques,
                info.sets,
                info.runewords
            ),
            (9, 6, 8, 3, 1, 1, 1)
        );
        assert!(scanned.items.iter().all(|r| r.item.code != "hp1"));
    }

    /// Tabs holding hidden items: a key and a potion in the first normal tab, a key in the
    /// materials tab, a scroll in the second normal tab, besides runes.
    fn with_hidden_items() -> Vec<StashTab> {
        vec![
            tab(
                TabKind::Normal,
                0,
                vec![item("r08", 0, 0), item("key", 2, 3), item("hp1", 4, 5)],
            ),
            tab(
                TabKind::Materials,
                0,
                vec![stack("r10", Some(5), None), stack("key", Some(2), None)],
            ),
            tab(TabKind::Normal, 0, vec![item("isc", 1, 1)]),
        ]
    }

    #[tag(unit)]
    #[test]
    fn the_hidden_items_of_the_normal_tabs_are_served_with_their_cells_but_not_counted() {
        let scanned = stash(with_hidden_items(), ENGLISH);
        let listed: Vec<_> = scanned.items.iter().map(|r| r.item.code.as_str()).collect();
        assert_eq!(listed, ["r08", "r10"]);
        assert_eq!((scanned.stash.item_count, scanned.stash.runes), (2, 6));
        // the key of the materials tab is neither listed nor served
        assert_eq!(
            places(&scanned.hidden_items),
            [
                (
                    "/SharedStashSoftCoreV2.d2i#1",
                    Location::StashTab(1),
                    "Tab 1",
                    2,
                    3,
                    "Key",
                    None
                ),
                (
                    "/SharedStashSoftCoreV2.d2i#2",
                    Location::StashTab(1),
                    "Tab 1",
                    4,
                    5,
                    "Minor Healing Potion",
                    None
                ),
                (
                    "/SharedStashSoftCoreV2.d2i#5",
                    Location::StashTab(2),
                    "Tab 2",
                    1,
                    1,
                    "Scroll of Identify",
                    None
                ),
            ]
        );
        let cells = |code: &str, location, x, y| OccupiedCells {
            code: code.to_owned(),
            location,
            x,
            y,
            width: 1,
            height: 1,
        };
        assert_eq!(
            scanned.hidden_cells,
            [
                cells("key", Location::StashTab(1), 2, 3),
                cells("hp1", Location::StashTab(1), 4, 5),
                cells("isc", Location::StashTab(2), 1, 1),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_of_a_base_unknown_to_the_kind_of_game_is_ignored_but_its_cells_stay_taken() {
        // the Crafted Sunder Charm (`cs2`, 1 × 3 in Reign of the Warlock) is unknown to the
        // tables of the Expansion
        let scanned = stash_with(
            vec![
                tab(
                    TabKind::Normal,
                    0,
                    vec![item("cs2", 4, 5), item("r08", 2, 3)],
                ),
                tab(
                    TabKind::Materials,
                    0,
                    vec![stack("cs2", Some(1), None), stack("r10", Some(2), None)],
                ),
            ],
            ENGLISH,
            MiscItems::Listed,
        );
        let listed: Vec<_> = scanned.items.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(
            listed,
            [
                "/SharedStashSoftCoreV2.d2i#1",
                "/SharedStashSoftCoreV2.d2i#3"
            ]
        );
        assert_eq!((scanned.stash.item_count, scanned.stash.runes), (2, 3));
        assert!(scanned.hidden_items.is_empty());
        assert_eq!(
            scanned.hidden_cells,
            [OccupiedCells {
                code: "cs2".to_owned(),
                location: Location::StashTab(1),
                x: 4,
                y: 5,
                width: 1,
                height: 3,
            }]
        );
    }

    #[tag(unit)]
    #[test]
    fn with_the_misc_items_listed_nothing_of_the_stash_is_hidden() {
        let scanned = stash_with(with_hidden_items(), ENGLISH, MiscItems::Listed);
        let listed: Vec<_> = scanned.items.iter().map(|r| r.item.code.as_str()).collect();
        assert_eq!(listed, ["r08", "key", "hp1", "r10", "key", "isc"]);
        assert_eq!(scanned.stash.item_count, 6);
        assert!(scanned.hidden_cells.is_empty());
        assert!(scanned.hidden_items.is_empty());
    }

    /// Tab of type `kind` whose item list stopped at `bit`, after its `items`.
    fn broken(kind: TabKind, bit: u64, items: Vec<Item>) -> StashTab {
        StashTab {
            error: Some(ReadError::EndOfFile { bit }),
            chronicle: None,
            ..tab(kind, 0, items)
        }
    }

    #[tag(unit)]
    #[test]
    fn the_error_of_the_stash_is_the_last_error_of_its_tabs() {
        let error = |tabs| stash(tabs, ENGLISH).stash.error;
        assert_eq!(
            error(vec![
                broken(TabKind::Normal, 1, Vec::new()),
                broken(TabKind::Materials, 2, Vec::new()),
                tab(TabKind::Normal, 0, Vec::new()),
            ]),
            Some(SaveError::Format(ReadError::EndOfFile { bit: 2 }))
        );
        assert_eq!(
            error(vec![
                broken(TabKind::Materials, 1, Vec::new()),
                broken(TabKind::Normal, 2, Vec::new()),
                tab(TabKind::Materials, 0, Vec::new()),
            ]),
            Some(SaveError::Format(ReadError::EndOfFile { bit: 2 }))
        );
    }

    /// A Chronicle tab holding one unique found, `with` its error.
    fn chronicle_tab(error: Option<ReadError>) -> StashTab {
        let chronicle = Chronicle {
            set_items: Vec::new(),
            uniques: vec![ChronicleFind {
                id: 122,
                source: 517,
                minutes: 29_453_760,
            }],
            runewords: Vec::new(),
        };
        StashTab {
            chronicle: error.is_none().then_some(chronicle),
            error,
            ..tab(TabKind::Chronicle, 0, Vec::new())
        }
    }

    #[tag(unit)]
    #[test]
    fn the_chronicle_of_the_stash_is_carried_by_its_scan_but_its_error_is_not_the_stash_error() {
        let read = stash(
            vec![tab(TabKind::Normal, 0, Vec::new()), chronicle_tab(None)],
            ENGLISH,
        );
        assert_eq!(
            read.chronicle,
            Some(Ok(Chronicle {
                set_items: Vec::new(),
                uniques: vec![ChronicleFind {
                    id: 122,
                    source: 517,
                    minutes: 29_453_760,
                }],
                runewords: Vec::new(),
            }))
        );
        let unreadable = stash(
            vec![chronicle_tab(Some(ReadError::EndOfFile { bit: 8 }))],
            ENGLISH,
        );
        assert_eq!(
            (unreadable.chronicle, unreadable.stash.error),
            (Some(Err(ReadError::EndOfFile { bit: 8 })), None)
        );
        let without = stash(vec![tab(TabKind::Normal, 0, Vec::new())], ENGLISH);
        assert_eq!(without.chronicle, None);
    }

    /// Reference shared stash: five normal tabs, a materials tab and a chronicle tab.
    const MODERN: &[u8] =
        include_bytes!("../../../../testdata/saves/ModernSharedStashSoftCoreV2.d2i");

    fn modern(languages: Languages) -> ScannedStash {
        let store = FakeStore::new(&[], &[]).with_file(
            "ModernSharedStashSoftCoreV2.d2i",
            Ok(MODERN.to_vec()),
            1_767_225_600_000,
        );
        scan(&store, "ModernSharedStashSoftCoreV2.d2i", languages)
    }

    /// Listed records numbered `numbers`, in that order.
    fn numbered<'a>(scanned: &'a ScannedStash, numbers: &[usize]) -> Vec<&'a ItemRecord> {
        numbers
            .iter()
            .map(|number| {
                let identifiers = stash_items(&read_d2i(MODERN))
                    .iter()
                    .map(|numbered| numbered.item.identifier)
                    .collect::<Vec<_>>();
                scanned
                    .items
                    .iter()
                    .find(|r| number_of(&r.id, &identifiers) == *number)
                    .expect("listed record")
            })
            .collect()
    }

    #[tag(integration)]
    #[test]
    fn each_record_of_the_stash_carries_the_content_hash_of_its_bytes_in_the_file() {
        let tabs = read_d2i(MODERN);
        let items: Vec<&Item> = tabs
            .iter()
            .filter(|tab| matches!(tab.kind, TabKind::Normal | TabKind::Materials))
            .flat_map(|tab| &tab.items)
            .collect();
        let scanned = modern(ENGLISH);
        assert_eq!(scanned.items.len(), 187);
        let (hashes, expected): (Vec<_>, Vec<_>) = scanned
            .items
            .iter()
            .map(|record| {
                let identifiers: Vec<_> = items.iter().map(|item| item.identifier).collect();
                let number = number_of(&record.id, &identifiers);
                (
                    record.content_hash,
                    ContentHash(content_hash(&MODERN[items[number].byte_range.clone()])),
                )
            })
            .unzip();
        assert_eq!(hashes, expected);
    }

    #[tag(integration)]
    #[test]
    fn the_reference_stash_gives_the_information_of_its_golden() {
        // golden `api/en/stashes.json`
        assert_eq!(
            modern(ENGLISH).stash,
            StashInfo {
                id: "/ModernSharedStashSoftCoreV2.d2i".to_owned(),
                name: "Shared stash SC".to_owned(),
                file: "ModernSharedStashSoftCoreV2.d2i".to_owned(),
                game_kind: GameKind::Warlock,
                hardcore: false,
                last_modified: Timestamp::from_millis(1_767_225_600_000),
                tab_count: 8,
                item_count: 187,
                error: None,
                normal_tabs: 5,
                materials_tab: true,
                gold: 9_671_529,
                runes: 1505,
                gems: 2411,
                materials: 587,
                uniques: 40,
                sets: 3,
                runewords: 7,
            }
        );
    }

    #[tag(integration)]
    #[test]
    fn the_reference_stash_gives_the_items_of_its_golden() {
        // golden `api/en/stash-ModernSharedStashSoftCoreV2.json`
        let scanned = modern(ENGLISH);
        assert_eq!(
            places(numbered(&scanned, &[0, 67, 68, 106, 109, 120, 192])),
            [
                (
                    "94539caf",
                    Location::StashTab(1),
                    "Tab 1",
                    1,
                    7,
                    "Seraph's Hymn",
                    None
                ),
                (
                    "9dd12366",
                    Location::StashTab(3),
                    "Tab 3",
                    6,
                    7,
                    "Stormstrike",
                    None
                ),
                (
                    "2e090604",
                    Location::StashTab(5),
                    "Tab 5",
                    9,
                    7,
                    "Lapis Lazuli Jewel",
                    None
                ),
                (
                    "/ModernSharedStashSoftCoreV2.d2i#106",
                    Location::StashGems,
                    "Gems",
                    0,
                    0,
                    "Flawless Sapphire",
                    Some(21)
                ),
                (
                    "/ModernSharedStashSoftCoreV2.d2i#109",
                    Location::StashRunes,
                    "Runes",
                    0,
                    0,
                    "Zod Rune",
                    Some(1)
                ),
                (
                    "304f59ec",
                    Location::StashMaterials,
                    "Materials",
                    0,
                    0,
                    "Token of Absolution",
                    Some(3)
                ),
                (
                    "c5558ba8",
                    Location::StashMaterials,
                    "Materials",
                    0,
                    0,
                    "Bul-Kathos' Nightmare",
                    Some(9)
                ),
            ]
        );
        let item = &scanned.items[0];
        assert_eq!(
            (
                item.owner_type,
                item.owner_id.as_str(),
                item.owner_name.as_str(),
                item.owner_class.as_deref(),
                item.owner_class_id,
                item.folder.as_str(),
                item.archived,
            ),
            (
                OwnerKind::Stash,
                "/ModernSharedStashSoftCoreV2.d2i",
                "Shared stash SC",
                None,
                None,
                "",
                false
            )
        );
    }

    #[tag(integration)]
    #[test]
    fn the_names_and_labels_of_the_reference_stash_are_in_the_interface_language() {
        // golden `api/fr/stash-ModernSharedStashSoftCoreV2.json`, items in English here
        let scanned = modern(Languages {
            ui: Language::Fr,
            items: Language::En,
        });
        assert_eq!(scanned.stash.name, "Coffre partagé SC");
        assert_eq!(
            places(numbered(&scanned, &[0, 106, 120])),
            [
                (
                    "94539caf",
                    Location::StashTab(1),
                    "Onglet 1",
                    1,
                    7,
                    "Seraph's Hymn",
                    None
                ),
                (
                    "/ModernSharedStashSoftCoreV2.d2i#106",
                    Location::StashGems,
                    "Gemmes",
                    0,
                    0,
                    "Flawless Sapphire",
                    Some(21)
                ),
                (
                    "304f59ec",
                    Location::StashMaterials,
                    "Matériaux",
                    0,
                    0,
                    "Token of Absolution",
                    Some(3)
                ),
            ]
        );
    }
}
