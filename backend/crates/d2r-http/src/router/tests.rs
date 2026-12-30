//! The router answers requests sent without network (`tower::ServiceExt::oneshot`), its
//! application being a hand-written fake ([`FakeApp`]). The `timestamp` of the errors
//! comes from the clock of the application: the fake one is stopped at
//! 2026-01-01T00:00:00Z, so the bodies are compared whole, character for character, fields
//! in their order.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::header::{ALLOW, CONTENT_TYPE};
use d2r_app::backup::backup_history::BackupRecord;
use d2r_app::backup::restore_dto::BackupCopy;
use d2r_app::backup::{BackupRun, BackupTrigger};
use d2r_app::item_move::buffer::{
    BufferEntry, BufferListing, ListedItem, RemovalReason, RemovedReference, UnverifiedReference,
};
use d2r_app::save_store::{SaveError, SaveStoreError};
use d2r_app::scan::item_id::ItemId;
use d2r_app::scan::item_key::ItemKey;
use d2r_app::scan::item_search::search_items;
use d2r_app::scan::items_dto::{ContentHash, ItemRecord, OwnerKind};
use d2r_app::scan::library::{ScanSettings, ScanTrigger};
use d2r_app::scan::saves_dto::{CarryConflict, CharacterInfo, FolderInfo, StashInfo};
use d2r_app::scan::scan_history::{FileChange, ScanDetail, ScanRecord};
use d2r_app::scan::search_index::{IndexedItem, ItemPageSize, ItemQuery, Scope, Sort};
use d2r_app::scan::snapshot::Snapshot;
use d2r_app::scan::{Languages, MiscItems};
use d2r_app::settings::TimeOfDay;
use d2r_app::settings::overlay_place::OverlayPlace;
use d2r_app::settings::overlay_shortcut::OverlayShortcut;
use d2r_app::time::timestamp::Timestamp;
use d2r_core::describe::described_item::DescribedItem;
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::game_mode::GameMode;
use d2r_core::move_buffer::{ItemList, ItemPlace, ItemReference, SaveFile};
use d2r_core::scan_labels::{Location, category_label};
use d2r_game_data::codec_tables::Category;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_save::error::ReadError;
use d2r_save::item::Item;
use d2r_test_tag::tag;
use serde_json::{Value, json};
use tower::ServiceExt;

use super::{router, routes};
use crate::contract::Contract;
use crate::fakes::{BufferCommand, FakeApp, NEW_YEAR, empty_snapshot, error_now};
use crate::views::{BackupRunRow, ScanRun};

/// An answer: HTTP status, Content-Type and body (`null` if empty).
struct Answer {
    status: u16,
    content_type: Option<String>,
    /// The `Allow` header, if any.
    allow: Option<String>,
    body: Value,
}

impl Answer {
    /// The body as served, fields in their order.
    fn text(&self) -> String {
        self.body.to_string()
    }
}

/// The answer of the router on the application `app` to `method uri`.
async fn call(app: &Arc<FakeApp>, method: &str, uri: &str) -> Answer {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .body(Body::empty())
        .unwrap();
    let response = router(FakeApp::state(app)).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let header = |name| {
        response
            .headers()
            .get(name)
            .map(|value: &axum::http::HeaderValue| value.to_str().unwrap().to_owned())
    };
    let (content_type, allow) = (header(CONTENT_TYPE), header(ALLOW));
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body = if bytes.is_empty() {
        Value::Null
    } else if content_type.as_deref() == Some("application/json") {
        serde_json::from_slice(&bytes).unwrap()
    } else {
        // a file to download, read as text
        Value::from(String::from_utf8_lossy(&bytes).into_owned())
    };
    Answer {
        status,
        content_type,
        allow,
        body,
    }
}

async fn get(app: &Arc<FakeApp>, uri: &str) -> Answer {
    call(app, "GET", uri).await
}

/// The refusal of the missing parameter `name`, in English at the time of the fake clock.
fn missing_parameter(name: &str) -> Value {
    error_now("MISSING_PARAMETER", &format!("Missing parameter: {name}"))
}

/// The character `name` of `folder` (archived if the folder is not the root).
pub(super) fn character(folder: &str, name: &str) -> CharacterInfo {
    CharacterInfo {
        id: format!("{folder}/{name}"),
        name: name.to_owned(),
        folder: folder.to_owned(),
        archived: !folder.is_empty(),
        class_id: 7,
        class_name: "Warlock".to_owned(),
        level: 95,
        hardcore: false,
        dead: false,
        ladder: false,
        game_version: 3,
        game_version_label: "Reign of the Warlock".to_owned(),
        game_kind: Some(GameKind::Warlock),
        save_version: 105,
        last_modified: Timestamp::from_millis(0),
        gold: 0,
        stash_gold: 0,
        item_count: 0,
        files: Vec::new(),
        error: None,
        has_cube: false,
        has_mercenary: false,
        homonym_folders: Vec::new(),
    }
}

/// The item number `n` of `owner_id` (`<folder>/<name>`): an `r08` rune, in the inventory.
fn item(owner_id: &str, n: usize) -> IndexedItem {
    let (folder, owner_name) = owner_id.split_once('/').unwrap();
    IndexedItem::new(ItemRecord {
        id: format!("{owner_id}#{n}"),
        item: ItemDescriber::game(GameKind::Warlock).describe_item(
            &Item {
                code: "r08".to_owned(),
                ..Item::new(0)
            },
            1,
            Language::En,
        ),
        owner_type: OwnerKind::Character,
        owner_id: owner_id.to_owned(),
        owner_name: owner_name.to_owned(),
        owner_class: Some("Warlock".to_owned()),
        owner_class_id: Some(7),
        folder: folder.to_owned(),
        archived: !folder.is_empty(),
        location: Location::Inventory,
        location_label: "Inventory".to_owned(),
        x: u16::try_from(n).unwrap(),
        y: 0,
        content_hash: ContentHash(0),
        compact: false,
        duplicate_id: false,
    })
}

// ------------------------------------------------------------------ errors of the HTTP layer

#[tag(unit)]
#[tokio::test]
async fn an_unknown_route_is_not_found_naming_the_method_and_the_path() {
    // golden `api/en/error-route-unknown.json`
    let app = Arc::new(FakeApp::new());
    let answer = get(&app, "/api/nope?x=1").await;
    assert_eq!(answer.status, 404);
    assert_eq!(answer.content_type.as_deref(), Some("application/json"));
    assert_eq!(
        answer.text(),
        r#"{"code":"ROUTE_NOT_FOUND","message":"Unknown route: GET /api/nope","timestamp":"2026-01-01T00:00:00.000Z"}"#
    );
    let root = call(&app, "POST", "/").await;
    assert_eq!(root.body["message"], "Unknown route: POST /");
    // no trailing slash matching
    assert_eq!(get(&app, "/api/status/").await.status, 404);
    // in the interface language
    let mut french = FakeApp::new();
    french.settings.language = Language::Fr;
    let answer = get(&Arc::new(french), "/api/nope").await;
    assert_eq!(answer.body["message"], "Route inconnue : GET /api/nope");
}

#[tag(unit)]
#[tokio::test]
async fn a_method_that_the_route_does_not_serve_is_not_allowed_with_the_methods_it_serves() {
    // golden `api/en/error-method-not-allowed.json`
    let app = Arc::new(FakeApp::new());
    let answer = call(&app, "DELETE", "/api/status?x=1").await;
    assert_eq!(answer.status, 405);
    assert_eq!(answer.content_type.as_deref(), Some("application/json"));
    assert_eq!(answer.allow.as_deref(), Some("GET,HEAD"));
    assert_eq!(
        answer.text(),
        r#"{"code":"METHOD_NOT_ALLOWED","message":"Method DELETE not allowed on /api/status","timestamp":"2026-01-01T00:00:00.000Z"}"#
    );
    // a path served with several methods lists them all
    let folder = call(&app, "GET", "/api/folders/Archive").await;
    assert_eq!(folder.allow.as_deref(), Some("PATCH,DELETE"));
    // in the interface language
    let mut french = FakeApp::new();
    french.settings.language = Language::Fr;
    let answer = call(&Arc::new(french), "POST", "/api/status").await;
    assert_eq!(
        answer.body["message"],
        "Méthode POST non autorisée sur /api/status"
    );
}

// ------------------------------------------------------------------ status and settings

#[tag(unit)]
#[tokio::test]
async fn the_status_tells_the_settings_the_last_scan_and_the_schedule() {
    let mut app = FakeApp::new();
    app.settings.language = Language::Fr;
    app.settings.scan_interval_minutes = 15;
    let mut snapshot = empty_snapshot(PathBuf::from("C:/other"));
    snapshot.root_exists = false;
    snapshot.fingerprint = -31;
    snapshot.characters = vec![
        character("", "Eikar"),
        character("", "Lydia"),
        character("Archive", "Lydia"),
    ];
    snapshot.items = vec![item("/Eikar", 0), item("/Eikar", 1)];
    snapshot.game_mode = GameMode::new(GameKind::Expansion, false);
    snapshot.game_modes = vec![
        GameMode::new(GameKind::Expansion, false),
        GameMode::new(GameKind::Expansion, true),
    ];
    app.snapshot = Arc::new(snapshot);
    app.last_trigger = Some(ScanTrigger::Manual);
    app.game_running = true;
    app.next_run = Some(Timestamp::from_millis(1_767_225_900_000));
    app.live = true;
    app.settings_version = 4;
    let app = Arc::new(app);
    let answer = get(&app, "/api/status").await;
    assert_eq!(answer.status, 200);
    assert_eq!(answer.content_type.as_deref(), Some("application/json"));
    assert_eq!(
        answer.text(),
        concat!(
            r#"{"savesDir":"C:/saves","savesDirExists":false,"language":"fr","itemLanguage":"en","gameRunning":true,"characterCount":2,"archivedCount":1,"itemCount":2,"scannedAt":1767225600000,"revision":"ffffffffffffffe1","gameMode":{"gameKind":"expansion","hardcore":false},"gameModes":[{"gameKind":"expansion","hardcore":false},{"gameKind":"expansion","hardcore":true}],"lastScanTrigger":"MANUAL","scanIntervalMinutes":15,"nextScanAt":1767225900000,"muleRegex":"^(Mule|Toto)","liveScan":true,"version":""#,
            env!("CARGO_PKG_VERSION"),
            r#"","settingsVersion":4,"collectionNovelties":0}"#
        )
    );
    // the snapshot asked is the one of the settings
    assert_eq!(
        *app.scanned_with.lock().unwrap(),
        vec![ScanSettings {
            saves_dir: PathBuf::from("C:/saves"),
            languages: Languages {
                ui: Language::Fr,
                items: Language::En,
            },
            misc_items: MiscItems::Hidden,
            game_mode: GameMode::default(),
        }]
    );
}

#[tag(unit)]
#[tokio::test]
async fn without_a_next_scan_the_status_says_0() {
    let app = Arc::new(FakeApp::new());
    let body = get(&app, "/api/status").await.body;
    assert_eq!(body["nextScanAt"], 0);
    assert_eq!(body["lastScanTrigger"], "STARTUP");
    assert_eq!(body["revision"], "0");
}

#[tag(unit)]
#[tokio::test]
async fn the_status_tells_the_version_of_the_application() {
    let app = Arc::new(FakeApp::new());
    let body = get(&app, "/api/status").await.body;
    assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
}

#[tag(unit)]
#[tokio::test]
async fn the_settings_are_served_as_they_are() {
    // golden `api/en/settings.json`
    let mut app = FakeApp::new();
    app.settings.item_language = Language::Fr;
    app.settings.scan_interval_minutes = 5;
    app.settings.live_scan_seconds = 2;
    app.settings.show_misc_items = true;
    app.settings.dated_collections = false;
    app.settings.game_mode_locked = true;
    app.settings.max_floating_cards = 6;
    app.settings.overlay_opacity = 80;
    app.settings.overlay_start_with_game = false;
    app.settings.overlay_place = OverlayPlace::Left;
    app.settings.overlay_shortcut = OverlayShortcut::parse("Ctrl+Tab").unwrap();
    app.settings_version = 3;
    app.saves_dir_imposed = true;
    let answer = get(&Arc::new(app), "/api/settings").await;
    assert_eq!(answer.status, 200);
    assert_eq!(answer.content_type.as_deref(), Some("application/json"));
    assert_eq!(
        answer.text(),
        r#"{"savesDir":"C:/saves","savesDirImposed":true,"language":"en","itemLanguage":"fr","scanIntervalMinutes":5,"muleRegex":"^(Mule|Toto)","liveScanSeconds":2,"showMiscItems":true,"datedCollections":false,"logLevel":"info","gameKind":"rotw","hardcore":false,"gameModeLocked":true,"maxFloatingCards":6,"overlayOpacity":80,"overlayStartWithGame":false,"overlayPlace":"left","overlayShortcut":"Ctrl+Tab","settingsVersion":3}"#
    );
}

// ------------------------------------------------------------------ folders, characters, stashes

/// A snapshot of `C:/saves`, its languages `language`.
pub(super) fn snapshot_in(language: Language) -> Snapshot {
    let mut snapshot = empty_snapshot(PathBuf::from("C:/saves"));
    snapshot.languages = Languages {
        ui: language,
        items: language,
    };
    snapshot
}

/// The fake app, interface and items in `language`, on `snapshot`.
fn app_with(language: Language, snapshot: Snapshot) -> Arc<FakeApp> {
    let mut app = FakeApp::new();
    app.settings.language = language;
    app.settings.item_language = language;
    app.snapshot = Arc::new(snapshot);
    Arc::new(app)
}

#[tag(unit)]
#[tokio::test]
async fn the_folders_are_those_of_the_snapshot() {
    let mut snapshot = snapshot_in(Language::En);
    snapshot.folders = vec![FolderInfo {
        name: "Archive".to_owned(),
        label: "Archive".to_owned(),
        active: false,
        character_count: 1,
        holds_other_modes: false,
    }];
    let answer = get(&app_with(Language::En, snapshot), "/api/folders").await;
    assert_eq!(answer.status, 200);
    assert_eq!(answer.content_type.as_deref(), Some("application/json"));
    assert_eq!(
        answer.text(),
        r#"[{"name":"Archive","label":"Archive","active":false,"characterCount":1,"holdsOtherModes":false}]"#
    );
}

/// Snapshot of two active characters, one archived, and the error of `Bad`.
pub(super) fn characters_snapshot(language: Language) -> Snapshot {
    let mut snapshot = snapshot_in(language);
    let mut bad = character("", "Bad");
    bad.error = Some(SaveError::Format(ReadError::UnknownStat { id: 9 }));
    snapshot.characters = vec![bad, character("", "Lydia"), character("Archive", "Lydia")];
    snapshot
}

/// Identifiers of the characters of a body.
fn ids(characters: &Value) -> Vec<&str> {
    let characters = characters.as_array().unwrap();
    characters
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect()
}

#[tag(unit)]
#[tokio::test]
async fn the_characters_are_filtered_by_folder_their_errors_written_as_text() {
    let app = app_with(Language::Fr, characters_snapshot(Language::Fr));
    let all = get(&app, "/api/characters").await;
    assert_eq!(all.status, 200);
    assert_eq!(all.content_type.as_deref(), Some("application/json"));
    assert_eq!(ids(&all.body), ["/Bad", "/Lydia", "Archive/Lydia"]);
    assert_eq!(all.body[0]["error"], "Statistique inconnue : 9");
    assert_eq!(all.body[1]["error"], Value::Null);
    // the fields stay in their order
    let keys: Vec<&String> = all.body[0].as_object().unwrap().keys().collect();
    assert_eq!(
        keys[keys.len() - 4..],
        ["error", "hasCube", "hasMercenary", "homonymFolders"]
    );
    let active = get(&app, "/api/characters?folder=").await.body;
    assert_eq!(ids(&active), ["/Bad", "/Lydia"]);
    let archive = get(&app, "/api/characters?folder=Archive").await.body;
    assert_eq!(ids(&archive), ["Archive/Lydia"]);
    let unknown = get(&app, "/api/characters?folder=Nope").await;
    assert_eq!(unknown.text(), "[]");
}

#[tag(unit)]
#[tokio::test]
async fn a_character_is_found_by_folder_and_name_its_error_written_as_text() {
    let mut snapshot = characters_snapshot(Language::En);
    snapshot.items = vec![item("/Bad", 0), item("/Lydia", 0)];
    let app = app_with(Language::En, snapshot);
    let answer = get(&app, "/api/character?name=bad").await;
    assert_eq!(answer.status, 200);
    assert_eq!(answer.content_type.as_deref(), Some("application/json"));
    assert_eq!(answer.body["character"]["id"], "/Bad");
    assert_eq!(answer.body["character"]["error"], "Unknown stat: 9");
    assert_eq!(answer.body["items"][0]["id"], "/Bad#0");
    assert_eq!(answer.body["hiddenCells"], json!([]));
    let archived = get(&app, "/api/character?folder=Archive&name=Lydia").await;
    assert_eq!(archived.body["character"]["id"], "Archive/Lydia");
    assert_eq!(archived.body["character"]["error"], Value::Null);
}

#[tag(unit)]
#[tokio::test]
async fn an_unknown_character_is_not_found_in_the_interface_language() {
    // goldens `api/en|fr/error-character-unknown-folder.json`
    for (language, message) in [
        (Language::En, "Character not found: Lydia"),
        (Language::Fr, "Personnage introuvable : Lydia"),
    ] {
        let app = app_with(language, characters_snapshot(language));
        let answer = get(&app, "/api/character?folder=Nope&name=Lydia").await;
        assert_eq!(answer.status, 404);
        assert_eq!(answer.content_type.as_deref(), Some("application/json"));
        assert_eq!(
            answer.text(),
            format!(
                r#"{{"code":"NOT_FOUND","message":"{message}","timestamp":"2026-01-01T00:00:00.000Z"}}"#
            )
        );
    }
}

#[tag(unit)]
#[tokio::test]
async fn a_character_without_name_is_refused_naming_the_parameter_before_any_scan() {
    // golden `api/en/error-character-missing-name.json`
    let app = Arc::new(FakeApp::new());
    let answer = get(&app, "/api/character?folder=Archive").await;
    assert_eq!(answer.status, 400);
    assert_eq!(answer.content_type.as_deref(), Some("application/json"));
    assert_eq!(answer.body, missing_parameter("name"));
    assert!(app.scanned_with.lock().unwrap().is_empty());
}

#[tag(unit)]
#[tokio::test]
async fn a_choice_of_a_sheet_that_cannot_be_read_is_refused_before_any_scan() {
    for (parameter, message) in [
        (
            "leftSkill1=Smite",
            "Invalid value of leftSkill1: 'Smite' (integer expected)",
        ),
        (
            "rightSkill2=1.5",
            "Invalid value of rightSkill2: '1.5' (integer expected)",
        ),
        (
            "mercenarySkill=Jab",
            "Invalid value of mercenarySkill: 'Jab' (integer expected)",
        ),
        (
            "exchangedHands1=1",
            "Invalid value of exchangedHands1: '1' (true or false expected)",
        ),
        (
            "exchangedHands2=yes",
            "Invalid value of exchangedHands2: 'yes' (true or false expected)",
        ),
    ] {
        let app = Arc::new(FakeApp::new());
        let answer = get(&app, &format!("/api/character?name=Lydia&{parameter}")).await;
        assert_eq!(answer.status, 400, "{parameter}");
        assert_eq!(answer.body["code"], "BAD_REQUEST");
        assert_eq!(answer.body["message"], message);
        assert!(app.scanned_with.lock().unwrap().is_empty());
    }
}

/// An empty value chooses nothing.
#[tag(unit)]
#[tokio::test]
async fn an_empty_choice_of_a_sheet_is_no_choice() {
    let app = app_with(Language::En, characters_snapshot(Language::En));
    for choice in [
        "leftSkill1=&mercenarySkill=",
        "timedSkills=",
        "timedSkills=shout,-1",
        "mercenaryTimedSkills=",
        "mercenaryTimedSkills=fade,-1",
        "exchangedHands1=&exchangedHands2=",
    ] {
        let answer = get(&app, &format!("/api/character?name=bad&{choice}")).await;
        assert_eq!(answer.status, 200, "{choice}");
    }
}

/// A shared stash of the root, `error` as its error.
fn stash(file: &str, error: Option<SaveError>) -> StashInfo {
    StashInfo {
        id: format!("/{file}"),
        name: "Shared stash SC".to_owned(),
        file: file.to_owned(),
        game_kind: GameKind::Warlock,
        hardcore: false,
        last_modified: Timestamp::from_millis(0),
        tab_count: 8,
        item_count: 1,
        error,
        normal_tabs: 5,
        materials_tab: true,
        gold: 0,
        runes: 0,
        gems: 0,
        materials: 0,
        uniques: 0,
        sets: 0,
        runewords: 0,
    }
}

#[tag(unit)]
#[tokio::test]
async fn the_stashes_are_those_of_the_snapshot_their_errors_written_as_text() {
    let mut snapshot = snapshot_in(Language::En);
    let locked = SaveError::Store(SaveStoreError::Unreadable {
        file: PathBuf::from("C:/saves/Locked.d2i"),
        reason: "locked".to_owned(),
    });
    snapshot.stashes = vec![stash("Locked.d2i", Some(locked)), stash("Fine.d2i", None)];
    let answer = get(&app_with(Language::En, snapshot), "/api/stashes").await;
    assert_eq!(answer.status, 200);
    assert_eq!(answer.content_type.as_deref(), Some("application/json"));
    assert_eq!(answer.body[0]["error"], "C:/saves/Locked.d2i: locked");
    assert_eq!(answer.body[1]["id"], "/Fine.d2i");
    assert_eq!(answer.body[1]["error"], Value::Null);
}

#[tag(unit)]
#[tokio::test]
async fn the_items_of_a_stash_and_its_hidden_ones_are_served_none_for_an_unknown_one() {
    let mut snapshot = snapshot_in(Language::En);
    snapshot.items = vec![item("/Shared.d2i", 0), item("/Lydia", 0)];
    snapshot.hidden_items.insert(
        "/Shared.d2i".to_owned(),
        vec![item("/Shared.d2i", 1).record],
    );
    let app = app_with(Language::En, snapshot);
    let answer = get(&app, "/api/stash?id=/Shared.d2i").await;
    assert_eq!(answer.status, 200);
    assert_eq!(answer.content_type.as_deref(), Some("application/json"));
    let items = answer.body["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["id"], "/Shared.d2i#0");
    assert_eq!(answer.body["hiddenItems"][0]["id"], "/Shared.d2i#1");
    // golden `api/en/stash-unknown.json`
    assert_eq!(
        get(&app, "/api/stash?id=/Nope.d2i").await.text(),
        r#"{"items":[],"hiddenCells":[],"hiddenItems":[]}"#
    );
    let missing = get(&app, "/api/stash").await;
    assert_eq!(missing.status, 400);
    assert_eq!(missing.body, missing_parameter("id"));
}

// ------------------------------------------------------------------ uniques and sets

#[tag(unit)]
#[tokio::test]
async fn a_unique_is_found_by_its_number() {
    let mut snapshot = snapshot_in(Language::En);
    let mut copy = item("/Lydia", 0);
    copy.record.item.unique_id = Some(275);
    snapshot.items = vec![copy];
    let answer = get(&app_with(Language::En, snapshot), "/api/unique?id=275").await;
    assert_eq!(answer.status, 200);
    assert_eq!(answer.content_type.as_deref(), Some("application/json"));
    assert_eq!(answer.body["id"], 275);
    assert_eq!(answer.body["owners"][0]["itemId"], "/Lydia#0");
}

#[tag(unit)]
#[tokio::test]
async fn the_spare_items_are_read_with_the_mules_of_the_settings() {
    let mut snapshot = snapshot_in(Language::En);
    let copy = |owner: &str, number| {
        let mut copy = item(owner, number);
        copy.record.item.unique_id = Some(275);
        copy.record.item.identified = true;
        copy.record.item.category = Category::Charm;
        copy.record.location = Location::Inventory;
        copy
    };
    snapshot.items = vec![
        copy("/Lydia", 0),
        copy("/MuleItemV", 0),
        copy("/MuleItemV", 1),
    ];
    let answer = get(&app_with(Language::En, snapshot), "/api/spare").await;
    assert_eq!(answer.status, 200);
    assert_eq!(answer.content_type.as_deref(), Some("application/json"));
    assert_eq!(answer.body["better"], json!([]));
    assert_eq!(answer.body["spare"][0]["copy"]["id"], "/MuleItemV#0");
    assert_eq!(answer.body["spare"][0]["kept"]["id"], "/Lydia#0");
    assert_eq!(answer.body["spare"][1]["copy"]["id"], "/MuleItemV#1");
    assert_eq!(answer.body["cells"], 2);
    let empty = app_with(Language::En, snapshot_in(Language::En));
    assert_eq!(
        get(&empty, "/api/spare").await.text(),
        r#"{"better":[],"spare":[],"cells":0}"#
    );
}

#[tag(unit)]
#[tokio::test]
async fn an_unknown_unique_is_not_found_in_the_interface_language() {
    // goldens `api/en|fr/error-unique-unknown.json`
    for (language, message) in [
        (Language::En, "Unique item not found: 1"),
        (Language::Fr, "Objet unique introuvable : 1"),
    ] {
        let answer = get(
            &app_with(language, snapshot_in(language)),
            "/api/unique?id=1",
        )
        .await;
        assert_eq!(answer.status, 404);
        assert_eq!(
            answer.text(),
            format!(
                r#"{{"code":"NOT_FOUND","message":"{message}","timestamp":"2026-01-01T00:00:00.000Z"}}"#
            )
        );
    }
}

#[tag(unit)]
#[tokio::test]
async fn a_unique_number_is_required_and_a_decimal_integer() {
    let app = Arc::new(FakeApp::new());
    // goldens `api/en/error-unique-missing-id.json`, `api/en|fr/error-unique-not-a-number.json`
    for uri in ["/api/unique", "/api/unique?id="] {
        let answer = get(&app, uri).await;
        assert_eq!(answer.status, 400, "{uri}");
        assert_eq!(answer.body, missing_parameter("id"), "{uri}");
    }
    assert!(app.scanned_with.lock().unwrap().is_empty());
    for (language, message) in [
        (
            Language::En,
            "Invalid value of id: 'abc' (integer expected)",
        ),
        (
            Language::Fr,
            "Valeur invalide pour id : « abc » (nombre entier attendu)",
        ),
    ] {
        let app = app_with(language, snapshot_in(language));
        let answer = get(&app, "/api/unique?id=abc").await;
        assert_eq!(answer.status, 400);
        assert_eq!(answer.content_type.as_deref(), Some("application/json"));
        assert_eq!(
            answer.text(),
            format!(
                r#"{{"code":"BAD_REQUEST","message":"{message}","timestamp":"2026-01-01T00:00:00.000Z"}}"#
            )
        );
        assert!(app.scanned_with.lock().unwrap().is_empty());
    }
}

#[tag(unit)]
#[tokio::test]
async fn a_runeword_lists_its_copies_made_in_a_base_of_the_category_asked() {
    let mut snapshot = snapshot_in(Language::En);
    let copy = |n, category: Category| {
        let mut copy = item("/Lydia", n);
        copy.record.item.runeword = true;
        copy.record.item.name = "Spirit".to_owned();
        copy.record.item.category = category;
        copy.record.item.category_label = category_label(category, Language::En);
        copy
    };
    snapshot.items = vec![copy(0, Category::Shield), copy(1, Category::Weapon)];
    let answer = get(
        &app_with(Language::En, snapshot),
        "/api/runeword?name=spirit&category=weap",
    )
    .await;
    assert_eq!(answer.status, 200);
    assert_eq!(answer.content_type.as_deref(), Some("application/json"));
    assert_eq!(answer.body["name"], "Spirit");
    assert_eq!(answer.body["category"], "weap");
    assert_eq!(answer.body["categoryLabel"], "Weapons");
    assert_eq!(answer.body["owners"].as_array().unwrap().len(), 1);
    assert_eq!(answer.body["owners"][0]["itemId"], "/Lydia#1");
}

#[tag(unit)]
#[tokio::test]
async fn an_unknown_runeword_is_not_found_and_its_name_and_category_required() {
    // goldens `api/en|fr/error-runeword-unknown.json`, `api/en/error-runeword-missing-name.json`,
    // `api/en/error-runeword-missing-category.json`
    for (language, message) in [
        (Language::En, "Runeword not found: Spirit (weap)"),
        (Language::Fr, "Mot runique introuvable : Spirit (weap)"),
    ] {
        let answer = get(
            &app_with(language, snapshot_in(language)),
            "/api/runeword?name=Spirit&category=weap",
        )
        .await;
        assert_eq!(answer.status, 404);
        assert_eq!(
            answer.text(),
            format!(
                r#"{{"code":"NOT_FOUND","message":"{message}","timestamp":"2026-01-01T00:00:00.000Z"}}"#
            )
        );
    }
    let app = Arc::new(FakeApp::new());
    for (uri, parameter) in [
        ("/api/runeword?category=weap", "name"),
        ("/api/runeword?name=Spirit", "category"),
        ("/api/runeword", "name"),
    ] {
        let answer = get(&app, uri).await;
        assert_eq!(answer.status, 400, "{uri}");
        assert_eq!(answer.body, missing_parameter(parameter), "{uri}");
    }
    assert!(app.scanned_with.lock().unwrap().is_empty());
}

#[tag(unit)]
#[tokio::test]
async fn a_set_lists_its_members_in_the_language_of_the_items() {
    let answer = get(
        &app_with(Language::Fr, snapshot_in(Language::Fr)),
        "/api/set?key=Immortal%20King",
    )
    .await;
    assert_eq!(answer.status, 200);
    assert_eq!(answer.content_type.as_deref(), Some("application/json"));
    assert_eq!(answer.body["key"], "Immortal King");
    assert_eq!(answer.body["name"], "Le Roi immortel");
    assert_eq!(answer.body["members"].as_array().unwrap().len(), 6);
}

#[tag(unit)]
#[tokio::test]
async fn an_unknown_set_is_not_found_and_its_key_required() {
    // goldens `api/en/error-set-unknown.json`, `api/en/error-set-missing-key.json`
    let app = app_with(Language::En, snapshot_in(Language::En));
    let unknown = get(&app, "/api/set?key=Nope").await;
    assert_eq!(unknown.status, 404);
    assert_eq!(
        unknown.text(),
        r#"{"code":"NOT_FOUND","message":"Unknown set: Nope","timestamp":"2026-01-01T00:00:00.000Z"}"#
    );
    let missing = get(&app, "/api/set").await;
    assert_eq!(missing.status, 400);
    assert_eq!(missing.body, missing_parameter("key"));
    // in the language of the interface
    let french = app_with(Language::Fr, snapshot_in(Language::Fr));
    let missing = get(&french, "/api/set").await;
    let expected = error_now("MISSING_PARAMETER", "Paramètre manquant : key");
    assert_eq!(missing.body, expected);
}

// ------------------------------------------------------------------ item search

/// The item number `n` of `owner_id`, of base `code`, changed by `change` before it is indexed.
fn item_of(
    owner_id: &str,
    n: usize,
    code: &str,
    change: impl FnOnce(&mut DescribedItem),
) -> IndexedItem {
    let mut record = item(owner_id, n).record;
    record.item = ItemDescriber::game(GameKind::Warlock).describe_item(
        &Item {
            code: code.to_owned(),
            ..Item::new(0)
        },
        1,
        Language::En,
    );
    change(&mut record.item);
    IndexedItem::new(record)
}

/// A page of `size` entries of the item search.
fn item_page_size(size: u32) -> ItemPageSize {
    ItemPageSize::new(size).expect("a size from 1 to 1000")
}

/// Items that each filter and each order of the search tells apart.
fn searched_items() -> Vec<IndexedItem> {
    vec![
        item_of("/Aaron", 0, "r08", |_| {}),
        item_of("/Aaron", 1, "rin", |item| item.quality = "unique"),
        item_of("/Zoe", 0, "cm3", |item| item.ethereal = true),
        item_of("Archive/Zoe", 0, "r09", |item| {
            item.sockets = 4;
            item.level_req = Some(60);
        }),
    ]
}

#[tag(unit)]
#[tokio::test]
async fn the_item_search_reads_each_parameter_with_its_default() {
    let mut snapshot = snapshot_in(Language::En);
    snapshot.items = searched_items();
    let app = app_with(Language::En, snapshot);
    let default = ItemQuery {
        page: 0,
        size: item_page_size(100),
        ..ItemQuery::default()
    };
    let text = |value: &str| Some(value.to_owned());
    let cases = [
        (
            "q=ring",
            ItemQuery {
                q: text("ring"),
                ..default.clone()
            },
        ),
        (
            "category=ring",
            ItemQuery {
                category: text("ring"),
                ..default.clone()
            },
        ),
        (
            "category=rune&code=r09",
            ItemQuery {
                category: text("rune"),
                code: text("r09"),
                ..default.clone()
            },
        ),
        (
            "quality=unique",
            ItemQuery {
                quality: text("unique"),
                ..default.clone()
            },
        ),
        (
            "category=ring,char&quality=unique,normal",
            ItemQuery {
                category: text("ring,char"),
                quality: text("unique,normal"),
                ..default.clone()
            },
        ),
        (
            "scope=active",
            ItemQuery {
                scope: Scope::Active,
                ..default.clone()
            },
        ),
        (
            "scope=archived",
            ItemQuery {
                scope: Scope::Archived,
                ..default.clone()
            },
        ),
        (
            "owner=/Zoe",
            ItemQuery {
                owner: text("/Zoe"),
                ..default.clone()
            },
        ),
        (
            "ethereal=true",
            ItemQuery {
                ethereal: Some(true),
                ..default.clone()
            },
        ),
        (
            "minSockets=4",
            ItemQuery {
                min_sockets: Some(4),
                ..default.clone()
            },
        ),
        (
            "key=item:/Aaron%231",
            ItemQuery {
                key: text("item:/Aaron#1"),
                ..default.clone()
            },
        ),
        (
            "sort=owner",
            ItemQuery {
                sort: Sort::Owner,
                ..default.clone()
            },
        ),
        (
            "sort=quality",
            ItemQuery {
                sort: Sort::Quality,
                ..default.clone()
            },
        ),
        (
            "sort=level",
            ItemQuery {
                sort: Sort::Level,
                ..default.clone()
            },
        ),
        (
            "page=1&size=2",
            ItemQuery {
                page: 1,
                size: item_page_size(2),
                ..default.clone()
            },
        ),
    ];
    let unfiltered = serde_json::to_value(search_items(&app.snapshot, &default)).unwrap();
    assert_eq!(get(&app, "/api/items").await.body, unfiltered);
    for (query, expected) in cases {
        let answer = get(&app, &format!("/api/items?{query}")).await;
        assert_eq!(answer.status, 200, "{query}");
        assert_eq!(answer.content_type.as_deref(), Some("application/json"));
        let expected = serde_json::to_value(search_items(&app.snapshot, &expected)).unwrap();
        assert_eq!(answer.body, expected, "{query}");
        assert_ne!(answer.body, unfiltered, "{query} changes nothing");
    }
    // unknown scope and sort: all the items, by name; empty key, page and size: their defaults
    let lenient = "/api/items?scope=nope&sort=nope&key=&page=&size=";
    assert_eq!(get(&app, lenient).await.body, unfiltered);
    // a negative minimum of sockets keeps every item, like none
    for min in ["-2", "0"] {
        let answer = get(&app, &format!("/api/items?minSockets={min}")).await;
        assert_eq!(answer.body, unfiltered, "minSockets={min}");
    }
}

#[tag(unit)]
#[tokio::test]
async fn the_ids_of_the_items_found_by_a_text_are_read_in_the_order_of_the_scan() {
    let mut snapshot = snapshot_in(Language::En);
    snapshot.items = searched_items();
    let app = app_with(Language::En, snapshot);
    let everything = r#"["/Aaron#0","/Aaron#1","/Zoe#0","Archive/Zoe#0"]"#;
    for (query, ids) in [
        ("", everything),
        ("?q=", everything),
        ("?q=%20%20", everything),
        ("?q=zoe", r#"["/Zoe#0","Archive/Zoe#0"]"#),
        ("?q=zoe%20-ethereal", r#"["Archive/Zoe#0"]"#),
        ("?q=zzzzzz", "[]"),
        // the text is the only parameter: neither a filter nor a page
        ("?ethereal=maybe&page=1&size=1", everything),
    ] {
        let answer = get(&app, &format!("/api/items/ids{query}")).await;
        assert_eq!(answer.status, 200, "{query}");
        assert_eq!(answer.content_type.as_deref(), Some("application/json"));
        assert_eq!(answer.text(), ids, "{query}");
    }
}

/// A buffer whose items found again are named `ids` (`<folder>/<name>#<number>`), with a
/// reference removed and one kept unverified, which name no item.
fn buffer_of(ids: &[&str]) -> BufferListing {
    let reference = |name: &str| ItemReference {
        file: SaveFile {
            folder: String::new(),
            name: format!("{name}.d2s"),
        },
        place: ItemPlace {
            list: ItemList::Character,
            byte_range: 0..1,
        },
        identifier: None,
        hash: 0,
        name: name.to_owned(),
    };
    let entry = |id: &str| {
        let id = ItemId::parse(id).expect("an item identifier");
        BufferEntry {
            reference: reference(&id.owner.name),
            file: SaveFile {
                folder: id.owner.folder.clone(),
                name: format!("{}.d2s", id.owner.name),
            },
            place: reference(&id.owner.name).place,
            item: ListedItem {
                key: ItemKey::Compact(id.clone()),
                duplicate_id: false,
                id,
                location: Location::Inventory,
                x: 0,
                y: 0,
                item: item_of("/Aaron", 0, "r08", |_| {}).record.item,
            },
        }
    };
    BufferListing {
        entries: ids.iter().map(|id| entry(id)).collect(),
        removed: vec![RemovedReference {
            name: "Stone of Jordan".to_owned(),
            reason: RemovalReason::Missing,
        }],
        unverified: vec![UnverifiedReference {
            reference: reference("Aaron"),
            file: reference("Aaron").file,
        }],
    }
}

/// A fake application whose snapshot holds [`searched_items`] and whose buffer is `buffer`.
fn app_with_buffer(buffer: BufferListing) -> Arc<FakeApp> {
    let mut snapshot = snapshot_in(Language::En);
    snapshot.items = searched_items();
    let mut app = FakeApp::new();
    app.snapshot = Arc::new(snapshot);
    app.buffer.listing = buffer;
    Arc::new(app)
}

#[tag(unit)]
#[tokio::test]
async fn buffered_keeps_the_items_of_the_buffer_the_other_filters_applying_to_them() {
    let app = app_with_buffer(buffer_of(&["/Aaron#1", "Archive/Zoe#0", "/Nobody#3"]));
    let buffered = |q: Option<&str>| ItemQuery {
        q: q.map(str::to_owned),
        ids: Some(
            ["/Aaron#1", "Archive/Zoe#0", "/Nobody#3"]
                .map(str::to_owned)
                .into(),
        ),
        page: 0,
        size: item_page_size(100),
        ..ItemQuery::default()
    };
    let answer = get(&app, "/api/items?buffered=true").await;
    assert_eq!(answer.status, 200);
    let expected = serde_json::to_value(search_items(&app.snapshot, &buffered(None))).unwrap();
    assert_eq!(answer.body, expected);
    assert_eq!(answer.body["total"], 2);
    let answer = get(&app, "/api/items?q=r09&buffered=true").await;
    let expected =
        serde_json::to_value(search_items(&app.snapshot, &buffered(Some("r09")))).unwrap();
    assert_eq!(answer.body, expected);
    assert_eq!(answer.body["total"], 1);
    assert_eq!(
        *app.buffer.received.lock().unwrap(),
        [BufferCommand::List, BufferCommand::List]
    );
}

#[tag(unit)]
#[tokio::test]
async fn without_buffered_the_buffer_is_neither_read_nor_used() {
    let app = app_with_buffer(buffer_of(&["/Aaron#1"]));
    let all = serde_json::to_value(search_items(
        &app.snapshot,
        &ItemQuery {
            page: 0,
            size: item_page_size(100),
            ..ItemQuery::default()
        },
    ))
    .unwrap();
    for query in ["", "?buffered=false", "?buffered="] {
        let answer = get(&app, &format!("/api/items{query}")).await;
        assert_eq!(answer.body, all, "{query}");
    }
    assert!(app.buffer.received.lock().unwrap().is_empty());
}

#[tag(unit)]
#[tokio::test]
async fn an_empty_buffer_keeps_no_item() {
    let app = app_with_buffer(BufferListing::default());
    let answer = get(&app, "/api/items?buffered=true").await;
    assert_eq!(answer.status, 200);
    assert_eq!(answer.body["total"], 0);
    assert_eq!(answer.body["entries"], json!([]));
}

#[tag(unit)]
#[tokio::test]
async fn a_wrongly_typed_search_parameter_is_refused_in_the_order_of_the_fields() {
    // goldens `api/en/error-items-*.json`
    let app = Arc::new(FakeApp::new());
    let refused = [
        (
            "ethereal=maybe&buffered=x",
            "Invalid value of ethereal: 'maybe' (true or false expected)",
        ),
        (
            "buffered=x&minSockets=abc",
            "Invalid value of buffered: 'x' (true or false expected)",
        ),
        (
            "minSockets=abc&page=x",
            "Invalid value of minSockets: 'abc' (integer expected)",
        ),
        (
            "page=x&size=y",
            "Invalid value of page: 'x' (integer expected)",
        ),
        ("size=y", "Invalid value of size: 'y' (integer expected)"),
    ];
    for (query, message) in refused {
        let answer = get(&app, &format!("/api/items?{query}")).await;
        assert_eq!(answer.status, 400, "{query}");
        assert_eq!(
            answer.text(),
            format!(
                r#"{{"code":"BAD_REQUEST","message":"{message}","timestamp":"2026-01-01T00:00:00.000Z"}}"#
            )
        );
    }
    assert!(app.scanned_with.lock().unwrap().is_empty());
}

// ------------------------------------------------------------------ histories and backup

/// The scan number `id` of the history, its detail one read error.
fn scan_record(id: u64) -> ScanRecord {
    ScanRecord {
        id,
        started_at: Timestamp::from_millis(NEW_YEAR),
        duration: Duration::from_millis(42),
        trigger: ScanTrigger::Startup,
        saves_dir: "C:/saves".to_owned(),
        language: Language::En,
        item_language: Language::En,
        build: "1-0.17.0".to_owned(),
        fingerprint: "1f".to_owned(),
        changed: true,
        written_files: 1,
        removed_files: 0,
        reparsed_files: 1,
        cached_files: 0,
        full_rewrite: true,
        details: vec![ScanDetail {
            owner_id: "/Bad".to_owned(),
            change: FileChange::Error(SaveError::Format(ReadError::UnknownStat { id: 9 })),
        }],
        character_count: 1,
        stash_count: 0,
        item_count: 0,
        error_count: 1,
    }
}

#[tag(unit)]
#[tokio::test]
async fn the_scans_are_served_by_page_their_errors_in_the_interface_language() {
    let mut app = FakeApp::new();
    app.settings.language = Language::Fr;
    app.scan_runs = (1..=3).map(scan_record).collect();
    let app = Arc::new(app);
    let runs = |ids: &[u64]| -> Vec<Value> {
        let runs = ids
            .iter()
            .map(|id| ScanRun::of(&scan_record(*id), Language::Fr));
        runs.map(|run| serde_json::to_value(run).unwrap()).collect()
    };
    let answer = get(&app, "/api/scans").await;
    assert_eq!(answer.status, 200);
    assert_eq!(answer.content_type.as_deref(), Some("application/json"));
    assert_eq!(
        answer.body,
        json!({"items": runs(&[3, 2, 1]), "total": 3, "page": 0, "size": 20})
    );
    assert_eq!(
        answer.body["items"][0]["details"],
        "ERROR\t/Bad\tStatistique inconnue : 9"
    );
    let page = get(&app, "/api/scans?page=1&size=2").await.body;
    assert_eq!(
        page,
        json!({"items": runs(&[1]), "total": 3, "page": 1, "size": 2})
    );
    // golden `api/fr/error-scans-size-not-a-number.json`
    let refused = get(&app, "/api/scans?size=x").await;
    assert_eq!(refused.status, 400);
    assert_eq!(
        refused.text(),
        r#"{"code":"BAD_REQUEST","message":"Valeur invalide pour size : « x » (nombre entier attendu)","timestamp":"2026-01-01T00:00:00.000Z"}"#
    );
}

#[tag(unit)]
#[tokio::test]
async fn the_unchanged_scans_are_hidden_on_request_only() {
    let mut app = FakeApp::new();
    let run = |id, changed, error_count| ScanRecord {
        changed,
        error_count,
        ..scan_record(id)
    };
    app.scan_runs = vec![run(1, true, 0), run(2, false, 1), run(3, false, 0)];
    let app = Arc::new(app);
    let pages = [
        ("", [3, 2, 1].as_slice(), 3),
        ("?hideUnchanged=", &[3, 2, 1], 3),
        ("?hideUnchanged=false", &[3, 2, 1], 3),
        ("?hideUnchanged=true", &[2, 1], 2),
        ("?page=1&size=1&hideUnchanged=true", &[1], 2),
    ];
    for (query, ids, total) in pages {
        let page = get(&app, &format!("/api/scans{query}")).await.body;
        let runs = page["items"].as_array().expect("the scans of the page");
        let shown: Vec<_> = runs.iter().map(|run| run["id"].clone()).collect();
        assert_eq!(
            (json!(shown), &page["total"]),
            (json!(ids), &json!(total)),
            "{query}"
        );
    }
}

#[tag(unit)]
#[tokio::test]
async fn a_wrong_choice_of_the_unchanged_scans_is_refused_after_the_page_and_the_size() {
    let app = Arc::new(FakeApp::new());
    let refusals = [
        (
            "hideUnchanged=maybe",
            "hideUnchanged: 'maybe' (true or false expected)",
        ),
        ("hideUnchanged=maybe&size=x", "size: 'x' (integer expected)"),
    ];
    for (query, refusal) in refusals {
        let refused = get(&app, &format!("/api/scans?{query}")).await;
        let message = format!("Invalid value of {refusal}");
        assert_eq!(
            (refused.status, refused.body),
            (400, error_now("BAD_REQUEST", &message)),
            "{query}"
        );
    }
}

/// The copy number `id` of the history.
fn backup_record(id: u64) -> BackupRecord {
    BackupRecord {
        id,
        run: BackupRun {
            started_at: Timestamp::from_millis(NEW_YEAR),
            duration: Duration::from_millis(12),
            trigger: BackupTrigger::Manual,
            source_dir: "C:/saves".to_owned(),
            target_dirs: vec!["D:/copies/20260101".to_owned()],
            created_folder: true,
            copied_files: 1,
            unchanged_files: 0,
            copied_bytes: 10,
            failed_files: 0,
            copied_names: Some("A.d2s".to_owned()),
            error: None,
            failures: Vec::new(),
            git: None,
        },
    }
}

/// The copies `ids` as served.
fn backup_rows(ids: &[u64]) -> Vec<Value> {
    let rows = ids.iter().map(|id| BackupRunRow::of(&backup_record(*id)));
    rows.map(|row| serde_json::to_value(row).unwrap()).collect()
}

#[tag(unit)]
#[tokio::test]
async fn the_copies_are_served_by_page() {
    let mut app = FakeApp::new();
    app.backup_runs = (1..=3).map(backup_record).collect();
    let app = Arc::new(app);
    let answer = get(&app, "/api/backup/runs").await;
    assert_eq!(answer.status, 200);
    assert_eq!(answer.content_type.as_deref(), Some("application/json"));
    assert_eq!(
        answer.body,
        json!({"items": backup_rows(&[3, 2, 1]), "total": 3, "page": 0, "size": 20})
    );
    // golden `api/en/backup-runs-page1-size1.json`
    let page = get(&app, "/api/backup/runs?page=1&size=1").await.body;
    assert_eq!(
        page,
        json!({"items": backup_rows(&[2]), "total": 3, "page": 1, "size": 1})
    );
    let refused = get(&app, "/api/backup/runs?page=x").await;
    assert_eq!(refused.status, 400);
    assert_eq!(
        refused.text(),
        r#"{"code":"BAD_REQUEST","message":"Invalid value of page: 'x' (integer expected)","timestamp":"2026-01-01T00:00:00.000Z"}"#
    );
}

/// The routes of the histories.
const HISTORIES: [&str; 2] = ["/api/scans", "/api/backup/runs"];

#[tag(unit)]
#[tokio::test]
async fn the_histories_refuse_a_page_or_a_size_out_of_range_naming_the_range() {
    let app = Arc::new(FakeApp::new());
    let refusals = [
        // goldens `api/en/error-scans-page-negative.json`, `error-scans-size-over-maximum.json`
        // and `error-backup-runs-size-zero.json`; the page is read first
        ("page=-1&size=500", "page: '-1' (integer from 0 expected)"),
        ("size=500", "size: '500' (integer from 1 to 100 expected)"),
        ("size=101", "size: '101' (integer from 1 to 100 expected)"),
        (
            "page=1&size=0",
            "size: '0' (integer from 1 to 100 expected)",
        ),
        ("size=-5", "size: '-5' (integer from 1 to 100 expected)"),
    ];
    for route in HISTORIES {
        for (query, refusal) in refusals {
            let uri = format!("{route}?{query}");
            let refused = get(&app, &uri).await;
            let message = format!("Invalid value of {refusal}");
            assert_eq!(
                (refused.status, refused.body),
                (400, error_now("BAD_REQUEST", &message)),
                "{uri}"
            );
        }
    }
}

#[tag(unit)]
#[tokio::test]
async fn the_histories_name_the_range_in_the_interface_language() {
    let mut app = FakeApp::new();
    app.settings.language = Language::Fr;
    let app = Arc::new(app);
    let refusals = [
        (
            "page=-1",
            "page : « -1 » (nombre entier à partir de 0 attendu)",
        ),
        ("size=0", "size : « 0 » (nombre entier de 1 à 100 attendu)"),
    ];
    for route in HISTORIES {
        for (query, refusal) in refusals {
            let uri = format!("{route}?{query}");
            let refused = get(&app, &uri).await;
            let message = format!("Valeur invalide pour {refusal}");
            assert_eq!(
                (refused.status, refused.body),
                (400, error_now("BAD_REQUEST", &message)),
                "{uri}"
            );
        }
    }
}

#[tag(unit)]
#[tokio::test]
async fn the_histories_serve_the_bounds_of_a_page_and_a_page_beyond_the_end_empty() {
    let mut app = FakeApp::new();
    app.scan_runs = (1..=3).map(scan_record).collect();
    app.backup_runs = (1..=3).map(backup_record).collect();
    let app = Arc::new(app);
    let pages = [
        ("size=1", json!([3]), 0, 1),
        ("size=100", json!([3, 2, 1]), 0, 100),
        (
            "page=2147483647&size=100",
            json!([]),
            2_147_483_647_u32,
            100,
        ),
    ];
    for route in HISTORIES {
        for (query, ids, page, size) in &pages {
            let uri = format!("{route}?{query}");
            let body = get(&app, &uri).await.body;
            let served: Vec<&Value> = body["items"]
                .as_array()
                .expect("items")
                .iter()
                .map(|run| &run["id"])
                .collect();
            assert_eq!(
                (json!(served), &body["total"], &body["page"], &body["size"]),
                (ids.clone(), &json!(3), &json!(page), &json!(size)),
                "{uri}"
            );
        }
    }
}

#[tag(unit)]
#[tokio::test]
async fn the_item_search_refuses_a_page_or_a_size_out_of_range_naming_the_range() {
    let refusals = [
        // goldens `api/<language>/error-items-page-negative.json`, `error-items-size-zero.json`
        // and `error-items-size-over-maximum.json`; the page is read first
        (
            "page=-1&size=0",
            "page: '-1' (integer from 0 expected)",
            "page : « -1 » (nombre entier à partir de 0 attendu)",
        ),
        (
            "size=0",
            "size: '0' (integer from 1 to 1000 expected)",
            "size : « 0 » (nombre entier de 1 à 1000 attendu)",
        ),
        (
            "size=-5",
            "size: '-5' (integer from 1 to 1000 expected)",
            "size : « -5 » (nombre entier de 1 à 1000 attendu)",
        ),
        (
            "page=1&size=1001",
            "size: '1001' (integer from 1 to 1000 expected)",
            "size : « 1001 » (nombre entier de 1 à 1000 attendu)",
        ),
    ];
    for (language, invalid) in [
        (Language::En, "Invalid value of"),
        (Language::Fr, "Valeur invalide pour"),
    ] {
        let mut snapshot = snapshot_in(language);
        snapshot.items = searched_items();
        let app = app_with(language, snapshot);
        for (query, en, fr) in refusals {
            let uri = format!("/api/items?{query}");
            let refusal = if language == Language::En { en } else { fr };
            let message = format!("{invalid} {refusal}");
            let refused = get(&app, &uri).await;
            assert_eq!(
                (refused.status, refused.body),
                (400, error_now("BAD_REQUEST", &message)),
                "{uri}"
            );
        }
    }
}

#[tag(unit)]
#[tokio::test]
async fn the_item_search_serves_the_bounds_of_a_page_and_a_page_beyond_the_end_empty() {
    let mut snapshot = snapshot_in(Language::En);
    snapshot.items = searched_items();
    let app = app_with(Language::En, snapshot);
    let pages = [
        ("size=1", 1, 0, 1),
        ("size=1000", 4, 0, 1000),
        ("page=2147483647&size=1000", 0, 2_147_483_647_u32, 1000),
    ];
    for (query, entries, page, size) in pages {
        let uri = format!("/api/items?{query}");
        let answer = get(&app, &uri).await;
        let body = answer.body;
        assert_eq!(
            (
                answer.status,
                body["entries"].as_array().map(Vec::len),
                &body["entryTotal"],
                &body["page"],
                &body["size"]
            ),
            (200, Some(entries), &json!(4), &json!(page), &json!(size)),
            "{uri}"
        );
    }
}

#[tag(unit)]
#[tokio::test]
async fn the_backup_overview_tells_the_settings_the_state_and_the_last_copy() {
    let mut app = FakeApp::new();
    app.settings.backup.enabled = true;
    app.settings.backup.dir = "D:/copies".to_owned();
    // a time of the daily copy is served as `HH:mm`
    app.settings.backup.daily_time = Some(TimeOfDay { hour: 7, minute: 5 });
    app.settings.backup.kept_copies = 7;
    app.backup_running = true;
    app.game_running = true;
    app.next_daily_at = Some(Timestamp::from_millis(1_767_301_200_000));
    app.next_game_at = Some(Timestamp::from_millis(1_767_227_400_000));
    app.backup_runs = vec![backup_record(1), backup_record(2)];
    app.git_repo.repo = Some("C:/saves".to_owned());
    app.settings_version = 5;
    app.existing_backup_dir = Some("D:/copies".to_owned());
    let app = Arc::new(app);
    let answer = get(&app, "/api/backup").await;
    assert_eq!(answer.status, 200);
    assert_eq!(answer.content_type.as_deref(), Some("application/json"));
    let last = backup_rows(&[2]).remove(0);
    assert_eq!(
        answer.body,
        json!({
            "enabled": true, "dir": "D:/copies", "dirExists": true, "onStartup": true,
            "gameIntervalMinutes": 30,
            "dailyTime": "07:05", "git": false, "gitMessage": "{date}",
            "defaultGitMessage": "D2R backup of {date} at {time} ({trigger})", "gitSshKey": "",
            "keptCopies": 7, "running": true, "gameRunning": true, "nextDailyAt": 1_767_301_200_000_i64,
            "nextGameAt": 1_767_227_400_000_i64, "lastRun": last,
            "gitRepo": {"gitFound": true, "repo": "C:/saves", "branch": null, "upstream": null,
                "error": null},
            "settingsVersion": 5
        })
    );
    // golden `api/en/backup.json`: the fields in their order
    let keys: Vec<&String> = answer.body.as_object().unwrap().keys().collect();
    assert_eq!(keys[..4], ["enabled", "dir", "dirExists", "onStartup"]);
    assert_eq!(keys[6..9], ["git", "gitMessage", "defaultGitMessage"]);
    // the repository of the absolute, normalized save folder
    assert_eq!(*app.git_asked.lock().unwrap(), [PathBuf::from(r"C:\saves")]);
}

#[tag(unit)]
#[tokio::test]
async fn the_default_commit_message_is_that_of_the_language_of_the_interface() {
    let mut app = FakeApp::new();
    app.settings.language = Language::Fr;
    let body = get(&Arc::new(app), "/api/backup").await.body;
    assert_eq!(
        body["defaultGitMessage"],
        "Sauvegarde D2R du {date} à {time} ({trigger})"
    );
}

#[tag(unit)]
#[tokio::test]
async fn without_copy_nor_schedule_the_backup_overview_says_0_and_null() {
    // golden `api/en/backup.json`
    let mut app = FakeApp::new();
    app.settings.saves_dir = PathBuf::from(r"saves\.\old\..\new");
    app.settings.backup.daily_time = None;
    let app = Arc::new(app);
    let body = get(&app, "/api/backup").await.body;
    assert_eq!(
        (
            &body["dailyTime"],
            &body["nextDailyAt"],
            &body["nextGameAt"],
            &body["lastRun"]
        ),
        (&json!(""), &json!(0), &json!(0), &Value::Null)
    );
    let absolute = std::env::current_dir().unwrap().join(r"saves\new");
    assert_eq!(*app.git_asked.lock().unwrap(), [absolute]);
}

// ------------------------------------------------------------------ contract

/// The contract `backend/testdata/openapi.yaml`.
pub(super) fn contract() -> Contract {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/openapi.yaml");
    Contract::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[tag(integration)]
#[tokio::test]
async fn the_routes_are_all_the_operations_of_the_contract() {
    let served: BTreeSet<String> = routes()
        .iter()
        .map(|route| format!("{} {}", route.method, route.path))
        .collect();
    assert_eq!(served, contract().operations());
    // each route of the table is served by the router (neither 404 nor 405)
    let app = Arc::new(FakeApp::new());
    for route in routes() {
        let status = call(&app, route.method.as_str(), route.path).await.status;
        assert!(
            matches!(status, 200 | 201 | 204 | 400),
            "{} {}: {status}",
            route.method,
            route.path
        );
    }
}

/// A fake app whose snapshot, histories and backup fill every kind of answer.
fn filled_app() -> Arc<FakeApp> {
    let mut snapshot = characters_snapshot(Language::En);
    snapshot.folders = vec![FolderInfo {
        name: String::new(),
        label: "Active characters".to_owned(),
        active: true,
        character_count: 2,
        holds_other_modes: false,
    }];
    snapshot.stashes = vec![stash("Shared.d2i", None)];
    snapshot.items = searched_items();
    snapshot.items[1].record.item.unique_id = Some(275);
    snapshot.inventory_carry_conflicts.insert(
        "/Lydia".to_owned(),
        vec![CarryConflict {
            item_ids: vec!["/Lydia#0".to_owned(), "/Lydia#1".to_owned()],
        }],
    );
    let mut app = FakeApp::new();
    app.snapshot = Arc::new(snapshot);
    app.next_run = Some(Timestamp::from_millis(1_767_225_900_000));
    app.scan_runs = vec![scan_record(1), scan_record(2)];
    let mut failed = backup_record(1);
    failed.run.failed_files = 2;
    failed.run.error = Some("B.d2s: locked".to_owned());
    failed.run.failures = vec!["B.d2s: locked".to_owned(), "C.d2s: locked".to_owned()];
    app.backup_runs = vec![failed];
    app.next_daily_at = Some(Timestamp::from_millis(1_767_301_200_000));
    app.restore.copies = vec![BackupCopy {
        day: "20260101-ROTW".to_owned(),
        date: "2026-01-01".to_owned(),
        character_count: 3,
    }];
    app.restore.backup = characters_snapshot(Language::En);
    Arc::new(app)
}

/// A request checked against the contract: method, path and parameters.
type ContractRequest = (
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str)],
);

#[tag(integration)]
#[tokio::test]
async fn the_answers_respect_the_contract() {
    let app = filled_app();
    let requests: [ContractRequest; 33] = [
        ("GET", "/api/status", &[]),
        ("GET", "/api/settings", &[]),
        ("GET", "/api/scans", &[("page", "-1"), ("size", "500")]),
        ("GET", "/api/scans", &[("size", "x")]),
        ("GET", "/api/scans", &[("hideUnchanged", "true")]),
        ("GET", "/api/scans", &[("hideUnchanged", "maybe")]),
        ("GET", "/api/backup", &[]),
        ("GET", "/api/backup/runs", &[("page", "0"), ("size", "5")]),
        ("GET", "/api/backup/copies", &[]),
        ("GET", "/api/backup/copies/20260101-ROTW/characters", &[]),
        (
            "GET",
            "/api/backup/copies/20260101-ROTW/character",
            &[("folder", "Archive"), ("name", "Lydia")],
        ),
        (
            "GET",
            "/api/backup/copies/20260101-ROTW/character",
            &[("name", "Nope")],
        ),
        ("GET", "/api/backup/copies/20260101-ROTW/character", &[]),
        ("GET", "/api/folders", &[]),
        ("GET", "/api/characters", &[("folder", "")]),
        ("GET", "/api/character", &[("name", "Bad")]),
        ("GET", "/api/character", &[("name", "Lydia")]),
        (
            "GET",
            "/api/character",
            &[("folder", "Nope"), ("name", "Lydia")],
        ),
        ("GET", "/api/character", &[]),
        ("GET", "/api/stashes", &[]),
        ("GET", "/api/stash", &[("id", "/Shared.d2i")]),
        ("GET", "/api/unique", &[("id", "275")]),
        ("GET", "/api/unique", &[("id", "abc")]),
        ("GET", "/api/set", &[("key", "Immortal King")]),
        ("GET", "/api/set", &[("key", "Nope")]),
        ("GET", "/api/spare", &[]),
        ("GET", "/api/items", &[("q", "rune"), ("size", "2")]),
        ("GET", "/api/items", &[("ethereal", "maybe")]),
        ("GET", "/api/items/ids", &[("q", "rune")]),
        ("GET", "/api/items/ids", &[]),
        ("GET", "/api/nope", &[]),
        ("DELETE", "/api/characters", &[]),
        ("GET", "/api/stash", &[]),
    ];
    let contract = contract();
    for (method, path, params) in requests {
        let query = form_urlencoded::Serializer::new(String::new())
            .extend_pairs(params)
            .finish();
        let answer = call(&app, method, &format!("{path}?{query}")).await;
        let exchange = json!({
            "request": {
                "method": method,
                "path": path,
                "params": params.iter().map(|(n, v)| (n.to_string(), json!(v))).collect::<serde_json::Map<_, _>>(),
                "body": null,
            },
            "response": {
                "status": answer.status,
                "contentType": answer.content_type,
                "body": answer.body,
            },
        });
        let errors = contract.check(&exchange).unwrap();
        assert!(errors.is_empty(), "{method} {path} {params:?}: {errors:?}");
    }
}
