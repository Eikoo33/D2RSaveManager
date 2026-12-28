//! The references of the move buffer (`d2r_core::move_buffer`) on the reference saves: an
//! item is found again in its unchanged file, after the game moved it in the file, and in the
//! file of the same name of an archive folder; an item whose bytes changed is modified.

use std::ops::Range;
use std::path::{Path, PathBuf};

use d2r_core::move_buffer::{
    Candidate, ItemList, ItemPlace, ItemReference, Resolution, SaveFile, SaveItems, resolve,
};
use d2r_save::character::{Character, read_d2s};
use d2r_save::item::{FLAG_IDENTIFIED, Item, Mode};
use d2r_save::item_position::{Placement, StoragePage, place_item};
use d2r_save::stash::{StashTab, read_d2i};
use d2r_test_tag::tag;

/// Reference characters of `backend/testdata/saves/`.
const CHARACTERS: [&str; 11] = [
    "Baltazar.d2s",
    "Clood.d2s",
    "Eikar.d2s",
    "Lydia.d2s",
    "Mule-OneHand.d2s",
    "MuleItemIII.d2s",
    "MuleItemV.d2s",
    "MuleItemVI.d2s",
    "Picsou.d2s",
    "Qarom.d2s",
    "TotoI.d2s",
];

/// Reference shared stash of `backend/testdata/saves/`.
const STASH: &str = "ModernSharedStashSoftCoreV2.d2i";

/// Bytes of the reference save `name`.
fn bytes(name: &str) -> Vec<u8> {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/saves")
        .join(name);
    std::fs::read(path).expect("reference save")
}

fn file(folder: &str, name: &str) -> SaveFile {
    SaveFile {
        folder: folder.to_owned(),
        name: name.to_owned(),
    }
}

/// The lists of a character: its own, then that of its mercenary.
fn character_lists(character: &Character) -> [(ItemList, &[Item]); 2] {
    [
        (ItemList::Character, &character.items),
        (ItemList::Mercenary, &character.merc_items),
    ]
}

/// The lists of a shared stash: one per tab.
fn stash_lists(tabs: &[StashTab]) -> Vec<(ItemList, &[Item])> {
    tabs.iter()
        .map(|tab| (ItemList::StashTab(tab.index), tab.items.as_slice()))
        .collect()
}

/// Reference to `item` of `list`, named after its code.
fn reference(save: &SaveFile, list: ItemList, item: &Item, bytes: &[u8]) -> ItemReference {
    ItemReference::new(save.clone(), list, item, bytes, item.code.clone())
}

/// Each item of `lists` is found at its own place in `candidate`, its unchanged file.
fn assert_all_found(candidate: Candidate<'_>, lists: &[(ItemList, &[Item])]) -> usize {
    let mut count = 0;
    for &(list, items) in lists {
        for item in items {
            let reference = reference(candidate.file, list, item, candidate.bytes);
            assert_eq!(
                resolve(&reference, &[candidate]),
                Resolution::Found {
                    file: candidate.file.clone(),
                    place: ItemPlace {
                        list,
                        byte_range: item.byte_range.clone(),
                    },
                },
                "{} {list:?} {}",
                candidate.file.name,
                item.code
            );
            count += 1;
        }
    }
    count
}

#[tag(integration)]
#[test]
fn every_item_of_the_reference_saves_is_found_at_its_place_in_its_unchanged_file() {
    let mut count = 0;
    for name in CHARACTERS {
        let bytes = bytes(name);
        let character = read_d2s(&bytes).expect("readable reference save");
        let save = file("", name);
        let candidate = Candidate {
            file: &save,
            bytes: &bytes,
            items: SaveItems::Character(&character),
        };
        count += assert_all_found(candidate, &character_lists(&character));
    }
    let bytes = bytes(STASH);
    let tabs = read_d2i(&bytes);
    let save = file("", STASH);
    let candidate = Candidate {
        file: &save,
        bytes: &bytes,
        items: SaveItems::Stash(&tabs),
    };
    count += assert_all_found(candidate, &stash_lists(&tabs));
    assert!(count > 100, "{count} items");
}

/// The first reference character with a stored item with an identifier in its own list:
/// its name, bytes and the index of the item.
fn stored_item() -> (&'static str, Vec<u8>, usize) {
    CHARACTERS
        .iter()
        .find_map(|&name| {
            let bytes = bytes(name);
            let character = read_d2s(&bytes).expect("readable reference save");
            let index = character
                .items
                .iter()
                .position(|item| item.mode == Mode::Stored && item.identifier.is_some())?;
            Some((name, bytes, index))
        })
        .expect("a stored item")
}

/// A copy of `bytes` where the item of `range` lies elsewhere, as the game would put it:
/// only the bits of its position changed.
fn moved(bytes: &[u8], range: Range<usize>, version: u32, placement: Placement) -> Vec<u8> {
    let moved = place_item(&bytes[range.clone()], version, placement).expect("movable item");
    assert_ne!(moved, bytes[range.clone()]);
    let mut after = bytes.to_vec();
    after[range].copy_from_slice(&moved);
    after
}

#[tag(integration)]
#[test]
fn an_item_with_an_identifier_the_game_moved_in_its_file_is_found_at_its_bytes() {
    let (name, before, index) = stored_item();
    let character = read_d2s(&before).expect("readable reference save");
    let item = &character.items[index];
    let save = file("", name);
    let reference = reference(&save, ItemList::Character, item, &before);
    let placement = Placement::Stored {
        page: StoragePage::Cube,
        x: 2,
        y: 3,
    };
    let after = moved(
        &before,
        item.byte_range.clone(),
        character.version,
        placement,
    );
    let reread = read_d2s(&after).expect("readable moved save");
    let candidate = Candidate {
        file: &save,
        bytes: &after,
        items: SaveItems::Character(&reread),
    };
    assert_eq!(
        resolve(&reference, &[candidate]),
        Resolution::Found {
            file: save.clone(),
            place: ItemPlace {
                list: ItemList::Character,
                byte_range: item.byte_range.clone(),
            },
        },
        "{name} {}",
        item.code
    );
}

#[tag(integration)]
#[test]
fn an_item_without_identifier_the_game_moved_in_its_tab_is_found_at_its_bytes() {
    let before = bytes(STASH);
    let tabs = read_d2i(&before);
    let (tab, item) = tabs
        .iter()
        .find_map(|tab| {
            let item = tab.items.iter().find(|item| item.identifier.is_none())?;
            Some((tab, item))
        })
        .expect("an item without identifier");
    let save = file("", STASH);
    let list = ItemList::StashTab(tab.index);
    let reference = reference(&save, list, item, &before);
    let placement = Placement::Stored {
        page: StoragePage::Stash,
        x: 9,
        y: 9,
    };
    let after = moved(&before, item.byte_range.clone(), tab.version, placement);
    let reread = read_d2i(&after);
    let candidate = Candidate {
        file: &save,
        bytes: &after,
        items: SaveItems::Stash(&reread),
    };
    assert_eq!(
        resolve(&reference, &[candidate]),
        Resolution::Found {
            file: save.clone(),
            place: ItemPlace {
                list,
                byte_range: item.byte_range.clone(),
            },
        },
        "{}",
        item.code
    );
}

#[tag(integration)]
#[test]
fn an_item_whose_bytes_changed_in_its_file_is_modified() {
    let (name, before, index) = stored_item();
    let character = read_d2s(&before).expect("readable reference save");
    let item = &character.items[index];
    let save = file("", name);
    let reference = reference(&save, ItemList::Character, item, &before);
    // the identified flag (bit 4 of its flags) changed: same identifier, other bytes
    let mut after = before.clone();
    after[item.byte_range.start] ^= u8::try_from(FLAG_IDENTIFIED).expect("flag of the first byte");
    let reread = read_d2s(&after).expect("readable changed save");
    assert_eq!(reread.items[index].identifier, item.identifier);
    let candidate = Candidate {
        file: &save,
        bytes: &after,
        items: SaveItems::Character(&reread),
    };
    assert_eq!(
        resolve(&reference, &[candidate]),
        Resolution::Modified { file: save.clone() }
    );
}

#[tag(integration)]
#[test]
fn an_item_of_an_archived_character_is_found_in_the_file_of_the_same_name() {
    let name = "Lydia.d2s";
    let bytes = bytes(name);
    let character = read_d2s(&bytes).expect("readable reference save");
    let root = file("", name);
    let archived = file("Archive", name);
    let archived_candidate = Candidate {
        file: &archived,
        bytes: &bytes,
        items: SaveItems::Character(&character),
    };
    for item in &character.items {
        let reference = reference(&root, ItemList::Character, item, &bytes);
        assert_eq!(
            resolve(&reference, &[archived_candidate]),
            Resolution::Found {
                file: archived.clone(),
                place: ItemPlace {
                    list: ItemList::Character,
                    byte_range: item.byte_range.clone(),
                },
            },
            "{}",
            item.code
        );
    }
}

#[tag(integration)]
#[test]
fn an_item_with_an_identifier_that_left_its_file_is_missing() {
    let (name, before, index) = stored_item();
    let character = read_d2s(&before).expect("readable reference save");
    let save = file("", name);
    let reference = reference(&save, ItemList::Character, &character.items[index], &before);
    // the file now holds the items of another character
    let other = if name == "Eikar.d2s" {
        "Lydia.d2s"
    } else {
        "Eikar.d2s"
    };
    let after = bytes(other);
    let reread = read_d2s(&after).expect("readable reference save");
    let candidate = Candidate {
        file: &save,
        bytes: &after,
        items: SaveItems::Character(&reread),
    };
    assert_eq!(resolve(&reference, &[candidate]), Resolution::Missing);
}
