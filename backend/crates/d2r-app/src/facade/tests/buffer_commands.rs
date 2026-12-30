//! The buffer of the item move through the facade.

use d2r_core::game_mode::GameMode;
use d2r_core::scan_labels::Location;
use d2r_game_data::game_kind::GameKind;
use d2r_test_tag::tag;

use crate::inbound::{Application, BufferCommands};
use crate::item_move::buffer::{BufferEntry, BufferError, ListedItem};
use crate::scan::item_id::{ItemId, OwnerId};
use crate::scan::item_key::ItemKey;

use super::{
    EXPANSION_HC, STASH, choose_mode, lydia_without, scan_settings, unknown_item, venom_grip,
    with_lydia,
};

#[tag(integration)]
#[test]
fn an_item_is_added_to_the_buffer_from_the_saves_folder_even_while_the_game_runs() {
    let fixture = with_lydia("fr");
    fixture.game.set_running(true);
    let facade = fixture.facade();

    let added = facade.add_to_buffer(&venom_grip()).unwrap();

    // named in the language of the items, not in the one of the interface
    assert_eq!(added.name, "Étreinte venimeuse");
    assert_eq!(
        (added.file.folder.as_str(), added.file.name.as_str()),
        ("", "Lydia.d2s")
    );
    assert_eq!(fixture.buffer.references(), Some(vec![added]));
    assert_eq!(
        facade.add_to_buffer(&venom_grip()),
        Err(BufferError::AlreadyInBuffer)
    );
    assert_eq!(
        facade.add_to_buffer(&unknown_item()),
        Err(BufferError::NoSuchItem)
    );
}

#[tag(integration)]
#[test]
fn an_item_whose_save_changed_since_the_scan_is_not_added_to_the_buffer() {
    let fixture = with_lydia("en");
    let facade = fixture.facade();
    facade.snapshot(&scan_settings(&facade));
    // the game saved since the scan: Venom Grip left, her item 1 is now the 0th
    let _ = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\Lydia.d2s", lydia_without(0));

    assert_eq!(
        facade.add_to_buffer(&venom_grip()),
        Err(BufferError::ItemChanged)
    );
    assert_eq!(fixture.buffer.references(), None);
}

#[tag(integration)]
#[test]
fn the_buffer_lists_its_references_found_again_in_the_saves_folder() {
    let fixture = with_lydia("fr");
    let facade = fixture.facade();
    assert_eq!(facade.list_buffer().entries, []);
    let added = facade.add_to_buffer(&venom_grip()).unwrap();
    // described as the scan describes it, in the language of the items
    let scanned = facade
        .snapshot(&scan_settings(&facade))
        .items
        .iter()
        .find(|indexed| indexed.record.id == venom_grip().to_string())
        .expect("Venom Grip scanned")
        .record
        .item
        .clone();

    let listing = facade.list_buffer();

    assert_eq!(
        listing.entries,
        [BufferEntry {
            reference: added.clone(),
            file: added.file.clone(),
            place: added.place.clone(),
            // in her personal stash
            item: ListedItem {
                id: ItemId {
                    owner: OwnerId {
                        folder: String::new(),
                        name: "Lydia".to_owned(),
                    },
                    number: 0,
                },
                key: venom_grip(),
                duplicate_id: false,
                location: Location::Stash,
                x: 0,
                y: 4,
                item: scanned,
            },
        }]
    );
    assert_eq!(listing.entries[0].reference.name, "Étreinte venimeuse");
}

#[tag(integration)]
#[test]
fn a_reference_is_removed_from_the_buffer_and_the_buffer_is_emptied() {
    let fixture = with_lydia("en");
    let facade = fixture.facade();
    let added = facade.add_to_buffer(&venom_grip()).unwrap();

    facade.remove_from_buffer(&added).unwrap();

    assert_eq!(fixture.buffer.references(), Some(vec![]));
    assert_eq!(
        facade.remove_from_buffer(&added),
        Err(BufferError::NotInBuffer)
    );
    facade.add_to_buffer(&venom_grip()).unwrap();

    facade.clear_buffer().unwrap();

    assert_eq!(fixture.buffer.references(), Some(vec![]));
    assert_eq!(facade.list_buffer().entries, []);
}

#[tag(integration)]
#[test]
fn the_buffer_of_the_mode_shown_is_used_and_those_of_the_other_modes_are_kept() {
    let mut fixture = with_lydia("en");
    fixture.disk = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\TestExpensionHC.d2s", EXPANSION_HC)
        // the reference stash, of the Expansion hardcore by its name: its Crafted Sunder Charm
        // (`cs2`), of a base of Reign of the Warlock only, is ignored
        .with_file("C:\\D2R\\saves\\SharedStashHardCoreV2.d2i", STASH);
    let facade = fixture.facade();
    let grip = facade.add_to_buffer(&venom_grip()).unwrap();
    let expansion_hardcore = GameMode::new(GameKind::Expansion, true);

    choose_mode(&facade, GameKind::Expansion, true);

    assert_eq!(facade.list_buffer().entries, []);
    assert_eq!(
        facade.remove_from_buffer(&grip),
        Err(BufferError::NotInBuffer)
    );
    // Lydia's item is not among the saves of the mode shown
    assert_eq!(
        facade.add_to_buffer(&venom_grip()),
        Err(BufferError::NoSuchItem)
    );
    let snapshot = facade.snapshot(&scan_settings(&facade));
    assert!(
        snapshot
            .items
            .iter()
            .all(|indexed| indexed.record.item.code != "cs2")
    );
    let item = snapshot
        .items
        .iter()
        .find_map(|indexed| {
            let key = ItemKey::parse(&indexed.record.id)?;
            facade.add_to_buffer(&key).ok()
        })
        .expect("an item of the hardcore shared stash added");
    assert_eq!(
        fixture.buffer.references_of(expansion_hardcore),
        Some(vec![item.clone()])
    );
    assert_eq!(facade.list_buffer().entries.len(), 1);
    facade.clear_buffer().unwrap();
    assert_eq!(
        fixture.buffer.references_of(expansion_hardcore),
        Some(vec![])
    );
    assert_eq!(fixture.buffer.references(), Some(vec![grip.clone()]));

    // a mode chosen without saves is shown, with its own buffer, empty
    choose_mode(&facade, GameKind::Expansion, false);

    assert_eq!(facade.list_buffer().entries, []);
    assert_eq!(
        facade.remove_from_buffer(&grip),
        Err(BufferError::NotInBuffer)
    );
    assert_eq!(fixture.buffer.references(), Some(vec![grip.clone()]));
    let expansion = GameMode::new(GameKind::Expansion, false);
    assert_eq!(fixture.buffer.references_of(expansion), None);
}
