//! The favourite lists through the facade: their commands and their refresh by each scan.

use std::slice;

use d2r_core::game_mode::GameMode;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_save::character::read_d2s;
use d2r_test_tag::tag;
use tracing::Level;

use crate::collection::mode_collection::Collection;
use crate::favourites::favourite_list::{FavouriteList, LastSeen, StoredFavourite};
use crate::favourites::favourites_service::FavouritesError;
use crate::favourites::favourites_view::{BufferedFavourites, FavouritesView};
use crate::inbound::{
    Application, BufferCommands, FavouritesCommands, SettingsCommands, TrayFacade,
};
use crate::item_move::buffer_view::BufferView;
use crate::scan::item_key::ItemKey;
use crate::scan::items_dto::OwnerKind;
use crate::settings::SettingsUpdate;
use crate::testing::collection_store::FakeCollectionStore;
use crate::testing::favourites_store::FakeFavouritesStore;
use crate::testing::log_capture::captured;
use crate::time::timestamp::Timestamp;

use super::{
    EXPANSION_HC, Fixture, LYDIA, SHARED_EXPANSION_HC, STASH, T0, expansion_staff, game_key,
    lydia_tome, lydia_without, scan_settings, unknown_item, venom_grip, with_lydia,
};

/// The names of the lists of `view`, in its order.
fn list_names(view: &FavouritesView) -> Vec<&str> {
    view.lists.iter().map(|list| list.name.as_str()).collect()
}

#[tag(integration)]
#[test]
fn the_favourite_lists_are_created_renamed_and_deleted_each_command_answering_every_list() {
    let fixture = with_lydia("en");
    let facade = fixture.facade();
    assert_eq!(
        facade.favourites(),
        Ok(FavouritesView { lists: Vec::new() })
    );

    facade.create_favourite_list("Runes").unwrap();
    let created = facade.create_favourite_list("build").unwrap();

    assert_eq!(list_names(&created), ["build", "Runes"]);
    let renamed = facade.rename_favourite_list("runes", "Wanted").unwrap();
    assert_eq!(list_names(&renamed), ["build", "Wanted"]);
    let deleted = facade.delete_favourite_list("BUILD").unwrap();
    assert_eq!(list_names(&deleted), ["Wanted"]);
    assert_eq!(facade.favourites(), Ok(deleted));
    assert_eq!(
        facade.delete_favourite_list("build"),
        Err(FavouritesError::ListNotFound {
            name: "build".to_owned()
        })
    );
}

#[tag(integration)]
#[test]
fn lists_that_cannot_be_read_are_an_error_of_every_command() {
    let mut fixture = with_lydia("en");
    fixture.favourites = FakeFavouritesStore::default().unlistable("access denied");
    let facade = fixture.facade();
    let unreadable = || Err(FavouritesError::Unreadable("access denied".to_owned()));

    assert_eq!(facade.favourites(), unreadable());
    assert_eq!(facade.create_favourite_list("Runes"), unreadable());
    assert_eq!(facade.rename_favourite_list("Runes", "Build"), unreadable());
    assert_eq!(facade.delete_favourite_list("Runes"), unreadable());
    assert_eq!(
        facade.add_favourite("Runes", &venom_grip(), None),
        unreadable()
    );
    assert_eq!(facade.remove_favourite("Runes", "9eb45d0e"), unreadable());
    assert_eq!(
        facade.put_favourites_in_buffer("Runes", &[]),
        Err(FavouritesError::Unreadable("access denied".to_owned()))
    );
}

#[tag(integration)]
#[test]
fn an_item_of_the_last_scan_is_added_to_a_list_and_removed_from_it() {
    let fixture = with_lydia("fr");
    let facade = fixture.facade();
    facade.create_favourite_list("Gloves").unwrap();
    let scanned = facade
        .snapshot(&scan_settings(&facade))
        .items
        .iter()
        .find(|indexed| indexed.record.id == venom_grip().to_string())
        .expect("Venom Grip scanned")
        .record
        .clone();

    let added = facade.add_favourite("gloves", &venom_grip(), None).unwrap();

    let entry = &added.lists[0].entries[0];
    // kept in the language of the items, with its copy in the saves
    assert_eq!(entry.entry.id, venom_grip().to_string());
    assert_eq!(entry.entry.name, "Étreinte venimeuse");
    assert_eq!(entry.copies, [scanned]);
    assert_eq!(
        fixture.favourites.lists()[0].entries,
        slice::from_ref(&entry.entry)
    );
    assert_eq!(facade.favourites(), Ok(added));

    let removed = facade
        .remove_favourite("Gloves", &venom_grip().to_string())
        .unwrap();

    assert_eq!(removed.lists[0].entries, []);
    assert_eq!(
        facade.remove_favourite("Gloves", &venom_grip().to_string()),
        Err(FavouritesError::EntryNotFound)
    );
}

#[tag(integration)]
#[test]
fn an_item_removed_from_a_list_is_added_again_at_its_former_place() {
    let fixture = with_lydia("en");
    let facade = fixture.facade();
    facade.create_favourite_list("Gloves").unwrap();
    facade.add_favourite("Gloves", &venom_grip(), None).unwrap();
    let before = facade
        .add_favourite("Gloves", &game_key(LYDIA, 1), None)
        .unwrap();
    facade
        .remove_favourite("Gloves", &venom_grip().to_string())
        .unwrap();

    let after = facade.add_favourite("Gloves", &venom_grip(), Some(0));

    assert_eq!(after, Ok(before));
}

/// The favourite list "Gloves", holding Venom Grip as kept long ago.
fn stale_gloves() -> FakeFavouritesStore {
    let stale = StoredFavourite {
        id: venom_grip().to_string(),
        name: "Old name".to_owned(),
        base_name: "Old base".to_owned(),
        quality: "magic".to_owned(),
        code: "xxx".to_owned(),
        category: "misc".to_owned(),
        graphic: None,
        unique_id: None,
        set_item_id: None,
        inv_width: 1,
        inv_height: 1,
        last_seen: None,
    };
    FakeFavouritesStore::default().with_lists(vec![FavouriteList {
        name: "Gloves".to_owned(),
        entries: vec![stale],
    }])
}

#[tag(integration)]
#[test]
fn each_scan_refreshes_the_favourite_lists_from_the_first_copy_of_their_items() {
    let mut fixture = with_lydia("fr");
    fixture.favourites = stale_gloves();
    let facade = fixture.facade();

    // the scan at start
    let scanned = facade
        .snapshot(&scan_settings(&facade))
        .items
        .iter()
        .find(|indexed| indexed.record.id == venom_grip().to_string())
        .expect("Venom Grip scanned")
        .record
        .clone();

    let kept = fixture.favourites.lists()[0].entries[0].clone();
    assert_eq!(fixture.favourites.writes(), 1);
    assert_eq!(kept.name, "Étreinte venimeuse");
    assert_eq!(kept.code, scanned.item.code);
    assert_eq!(
        kept.last_seen,
        Some(LastSeen {
            owner_type: OwnerKind::Character,
            owner_id: "/Lydia".to_owned(),
            owner_name: "Lydia".to_owned(),
            folder: String::new(),
            archived: false,
            location: scanned.location.key(),
            x: scanned.x,
            y: scanned.y,
        })
    );
    assert_eq!(
        facade.favourites().expect("view").lists[0].entries[0].entry,
        kept
    );
    // a scan that changes nothing writes nothing
    facade.rescan_now();
    assert_eq!(fixture.favourites.writes(), 1);
}

#[tag(integration)]
#[test]
fn a_collection_that_cannot_be_written_does_not_stop_the_refresh_of_the_favourite_lists() {
    let mut fixture = with_lydia("en");
    fixture.collections = FakeCollectionStore::default()
        .with_collection(
            GameMode::default(),
            Collection::start(Timestamp::from_millis(T0)),
        )
        .unwritable();
    fixture.favourites = stale_gloves();
    let facade = fixture.facade();

    let (_, logged) = captured(|| facade.snapshot(&scan_settings(&facade)));
    assert!(
        logged.contains(&(
            Level::ERROR,
            "The collection of Reign of the Warlock, softcore cannot be written: disk full"
                .to_owned()
        )),
        "{logged:?}"
    );
    assert_eq!(fixture.favourites.writes(), 1);
    assert_eq!(fixture.favourites.lists()[0].entries[0].name, "Venom Grip");
}

#[tag(integration)]
#[test]
fn each_scan_refreshes_the_favourite_lists_before_it_records_the_collection() {
    let mut fixture = with_lydia("en");
    fixture.favourites = FakeFavouritesStore::default().unlistable("locked");
    let facade = fixture.facade();

    let (_, logged) = captured(|| facade.snapshot(&scan_settings(&facade)));

    let position = |start: &str| {
        logged
            .iter()
            .position(|(_, message)| message.starts_with(start))
            .unwrap_or_else(|| panic!("{start}: {logged:?}"))
    };
    assert!(
        position("The favourite lists cannot be refreshed")
            < position("Global collection of Reign of the Warlock, softcore started by take-over"),
        "{logged:?}"
    );
}

#[tag(integration)]
#[test]
fn the_favourite_lists_are_those_of_the_mode_shown_the_others_untouched() {
    let mut fixture = with_lydia("en");
    fixture.disk = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\TestExpensionHC.d2s", EXPANSION_HC)
        .with_file(
            "C:\\D2R\\saves\\SharedStashHardCoreV2.d2i",
            SHARED_EXPANSION_HC,
        );
    let warlock = GameMode::default();
    let expansion = GameMode::new(GameKind::Expansion, true);
    let runes = FavouriteList::new("Runes".to_owned());
    fixture.favourites = FakeFavouritesStore::default()
        .with_lists_of(warlock, vec![runes.clone()])
        .with_lists_of(expansion, vec![FavouriteList::new("Gear".to_owned())]);
    let facade = fixture.facade();
    let choose = |game_kind, hardcore| {
        facade
            .update_settings(&SettingsUpdate {
                game_kind: Some(game_kind),
                hardcore: Some(hardcore),
                ..SettingsUpdate::default()
            })
            .unwrap();
    };
    assert_eq!(list_names(&facade.favourites().unwrap()), ["Runes"]);

    choose(GameKind::Expansion, true);
    assert_eq!(list_names(&facade.favourites().unwrap()), ["Gear"]);
    // the same name as a list of another mode
    facade.create_favourite_list("Runes").unwrap();
    facade.rename_favourite_list("Gear", "Build").unwrap();
    let item = expansion_staff();
    let added = facade.add_favourite("Runes", &item, None).unwrap();
    assert_eq!(added.lists[1].entries[0].entry.id, item.to_string());
    let buffered = facade
        .put_favourites_in_buffer("Runes", &[item.to_string()])
        .unwrap();
    assert_eq!(buffered.names.added.len(), 1);
    // into the buffer of the mode shown, as listed back
    assert_eq!(buffered.buffer.entries.len(), 1);
    assert_eq!(
        fixture
            .buffer
            .references_of(expansion)
            .map(|references| references.len()),
        Some(1)
    );
    assert_eq!(fixture.buffer.references(), None);
    facade.remove_favourite("Runes", &item.to_string()).unwrap();
    let deleted = facade.delete_favourite_list("Build").unwrap();
    assert_eq!(list_names(&deleted), ["Runes"]);
    assert_eq!(fixture.favourites.lists_of(warlock), [runes]);

    // a mode without saves is shown, with its own lists
    choose(GameKind::Expansion, false);
    assert_eq!(
        list_names(&facade.favourites().unwrap()),
        Vec::<&str>::new()
    );
    facade.create_favourite_list("Empty mode").unwrap();
    assert_eq!(
        fixture
            .favourites
            .lists_of(GameMode::new(GameKind::Expansion, false)),
        [FavouriteList::new("Empty mode".to_owned())]
    );
}

#[tag(integration)]
#[test]
fn each_scan_refreshes_the_favourite_lists_of_the_mode_shown() {
    let mut fixture = Fixture::new();
    fixture.disk = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\TestExpensionHC.d2s", EXPANSION_HC)
        .with_file(
            "C:\\D2R\\saves\\SharedStashHardCoreV2.d2i",
            SHARED_EXPANSION_HC,
        );
    let expansion = GameMode::new(GameKind::Expansion, true);
    let facade = fixture.facade();
    facade
        .update_settings(&SettingsUpdate {
            game_kind: Some(GameKind::Expansion),
            hardcore: Some(true),
            ..SettingsUpdate::default()
        })
        .unwrap();
    facade.create_favourite_list("Gear").unwrap();
    let item = expansion_staff();
    facade.add_favourite("Gear", &item, None).unwrap();
    let mut stale = fixture.favourites.lists_of(expansion);
    let kept = stale[0].entries[0].clone();
    stale[0].entries[0].name = "Old name".to_owned();
    let _ = fixture.favourites.clone().with_lists_of(expansion, stale);

    facade.rescan_now();

    assert_eq!(fixture.favourites.lists_of(expansion)[0].entries, [kept]);
}

#[tag(integration)]
#[test]
fn a_compact_a_hidden_or_an_unknown_item_is_not_added_to_a_list() {
    let mut fixture = with_lydia("en");
    fixture.disk = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\ModernShared.d2i", STASH);
    let facade = fixture.facade();
    facade.create_favourite_list("Runes").unwrap();
    let compact = facade
        .snapshot(&scan_settings(&facade))
        .items
        .iter()
        .find(|indexed| indexed.record.compact)
        .and_then(|indexed| ItemKey::parse(&indexed.record.id))
        .expect("a compact item listed");

    let refusals = [compact, lydia_tome(), unknown_item()]
        .map(|item| facade.add_favourite("Runes", &item, None));

    assert_eq!(
        refusals,
        [
            Err(FavouritesError::CompactItem),
            Err(FavouritesError::HiddenItem),
            Err(FavouritesError::ItemNotFound),
        ]
    );
    assert_eq!(fixture.favourites.lists()[0].entries, []);
}

#[tag(integration)]
#[test]
fn an_unknown_list_is_not_found_before_the_item_is_checked() {
    let mut fixture = with_lydia("en");
    fixture.disk = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\ModernShared.d2i", STASH);
    let facade = fixture.facade();
    let compact = facade
        .snapshot(&scan_settings(&facade))
        .items
        .iter()
        .find(|indexed| indexed.record.compact)
        .and_then(|indexed| ItemKey::parse(&indexed.record.id))
        .expect("a compact item listed");

    let refusals = [venom_grip(), compact, lydia_tome(), unknown_item()]
        .map(|item| facade.add_favourite("Runes", &item, None));

    assert_eq!(
        refusals,
        [(); 4].map(|()| Err(FavouritesError::ListNotFound {
            name: "Runes".to_owned()
        }))
    );
}

#[tag(integration)]
#[test]
fn the_favourites_chosen_are_put_in_the_buffer_after_the_items_it_already_holds() {
    let fixture = with_lydia("fr");
    let facade = fixture.facade();
    let second = game_key(LYDIA, 1);
    facade.create_favourite_list("Gloves").unwrap();
    facade.add_favourite("Gloves", &venom_grip(), None).unwrap();
    let favourites = facade.add_favourite("Gloves", &second, None).unwrap();
    let names: Vec<String> = favourites.lists[0]
        .entries
        .iter()
        .map(|favourite| favourite.entry.name.clone())
        .collect();
    let held = facade.add_to_buffer(&venom_grip()).unwrap();
    fixture.game.set_running(true);

    let result = facade
        .put_favourites_in_buffer("GLOVES", &[venom_grip().to_string(), second.to_string()])
        .unwrap();

    assert_eq!(result.favourites, favourites);
    assert_eq!(
        result.names,
        BufferedFavourites {
            added: vec![names[1].clone()],
            already_in_buffer: vec![names[0].clone()],
            not_found: Vec::new(),
            first_copy_only: Vec::new(),
        }
    );
    let references = fixture.buffer.references().expect("written");
    assert_eq!(references[0], held);
    assert_eq!(references.len(), 2);
    // the buffer as listed, labelled in the interface language
    assert_eq!(
        result.buffer,
        BufferView::of(&facade.list_buffer(), Language::En)
    );
    assert_eq!(result.buffer.entries[0].location_label, "Personal stash");
    assert_eq!(
        facade.put_favourites_in_buffer("Runes", &[]),
        Err(FavouritesError::ListNotFound {
            name: "Runes".to_owned()
        })
    );
}

#[tag(integration)]
#[test]
fn a_favourite_whose_save_changed_since_the_scan_is_not_found_without_stopping_the_others() {
    let fixture = with_lydia("en");
    let facade = fixture.facade();
    facade.create_favourite_list("Gloves").unwrap();
    facade.add_favourite("Gloves", &venom_grip(), None).unwrap();
    let favourites = facade
        .add_favourite("Gloves", &game_key(LYDIA, 1), None)
        .unwrap();
    let names: Vec<String> = favourites.lists[0]
        .entries
        .iter()
        .map(|favourite| favourite.entry.name.clone())
        .collect();
    // the game saved since the scan: Lydia's item 1 left, her item 2 is now the 1st
    let _ = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\Lydia.d2s", lydia_without(1));

    let result = facade
        .put_favourites_in_buffer(
            "Gloves",
            &[venom_grip().to_string(), game_key(LYDIA, 1).to_string()],
        )
        .unwrap();

    assert_eq!(
        result.names,
        BufferedFavourites {
            added: vec![names[0].clone()],
            already_in_buffer: Vec::new(),
            not_found: vec![names[1].clone()],
            first_copy_only: Vec::new(),
        }
    );
    let references = fixture.buffer.references().expect("written");
    assert_eq!(
        references
            .iter()
            .map(|added| added.identifier)
            .collect::<Vec<_>>(),
        [read_d2s(LYDIA).unwrap().items[0].identifier]
    );
}
