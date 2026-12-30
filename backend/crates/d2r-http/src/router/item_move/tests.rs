//! The routes of the item move, answered by the router on a fake application ([`FakeApp`]):
//! what they command, and what they answer.

use std::path::PathBuf;
use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::header::CONTENT_TYPE;
use d2r_app::error_messages::ToErrorReport;
use d2r_app::item_move::move_service::{
    Destination, ItemMoveError, MovePreview, RefusedSource, Target,
};
use d2r_app::save_store::SaveStoreError;
use d2r_app::scan::item_id::{ItemId, OwnerId};
use d2r_app::scan::item_key::ItemKey;
use d2r_core::game_mode::GameMode;
use d2r_core::placement::equipment::{EquipRefusal, EquipWarning, Slot, Wearer};
use d2r_core::placement::{Cell, Refusal};
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_save::error::ReadError;
use d2r_save::graft::{GraftError, ListKind};
use d2r_save::item_position::{Placement, StoragePage};
use d2r_test_tag::tag;
use serde_json::{Value, json};
use tower::ServiceExt;
use tracing::Level;

use super::super::router;
use super::super::tests::contract;
use crate::fakes::{FakeApp, MoveCommand, captured_above_debug, error_now};

mod series;

/// The route of the preview.
const PREVIEW: &str = "/api/items/move/preview";

/// The route of the execution.
const MOVE: &str = "/api/items/move";

/// The answer of the router on `app` to `POST path` with the JSON body `body`: its status and
/// body.
async fn post(app: &Arc<FakeApp>, path: &str, body: &str) -> (u16, Value) {
    let request = Request::builder()
        .method("POST")
        .uri(path)
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_owned()))
        .unwrap();
    let response = router(FakeApp::state(app)).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// A fake application in `language` whose next move has `outcome`.
fn app_answering(outcome: Result<MovePreview, ItemMoveError>, language: Language) -> Arc<FakeApp> {
    let mut app = FakeApp::new();
    app.settings.language = language;
    *app.moves.outcome.lock().unwrap() = Some(outcome);
    Arc::new(app)
}

/// A possible move of an item of hash `0xab` to `placement`, with `warnings`.
fn preview(placement: Placement, warnings: Vec<EquipWarning>) -> MovePreview {
    MovePreview {
        placement,
        warnings,
        item_hash: 0xab,
    }
}

/// The owner `name` of `folder`.
fn owner(folder: &str, name: &str) -> OwnerId {
    OwnerId {
        folder: folder.to_owned(),
        name: name.to_owned(),
    }
}

/// The item `number` of the owner `name` of `folder`.
fn item(folder: &str, name: &str, number: usize) -> ItemKey {
    ItemKey::Compact(numbered(folder, name, number))
}

/// The item `number` of the owner `name` of `folder`, by its number.
fn numbered(folder: &str, name: &str, number: usize) -> ItemId {
    ItemId {
        owner: owner(folder, name),
        number,
    }
}

/// The commands received by `app`.
fn received(app: &FakeApp) -> Vec<MoveCommand> {
    std::mem::take(&mut *app.moves.received.lock().unwrap())
}

#[tag(unit)]
#[tokio::test]
async fn a_preview_answers_where_the_item_would_go_in_the_interface_language() {
    let placement = Placement::Stored {
        page: StoragePage::Inventory,
        x: 2,
        y: 1,
    };
    let app = app_answering(Ok(preview(placement, Vec::new())), Language::En);
    let body =
        r#"{"itemId":"1a2b3c4d","destination":{"owner":"Archive/Lydia","place":"inventory"}}"#;
    assert_eq!(
        post(&app, PREVIEW, body).await,
        (
            200,
            json!({"location": "inventory", "locationLabel": "Inventory", "x": 2, "y": 1,
                "contentHash": "00000000000000ab", "warnings": []})
        )
    );
    let destination = Destination {
        owner: owner("Archive", "Lydia"),
        target: Target::Grid {
            page: StoragePage::Inventory,
            cell: None,
        },
    };
    assert_eq!(
        received(&app),
        [MoveCommand::Preview {
            // the item named by its game identifier
            item: ItemKey::Game(0x1a2b_3c4d),
            destination,
        }]
    );
    // the move reads the saves itself: no snapshot is asked
    assert!(app.scanned_with.lock().unwrap().is_empty());
}

#[tag(unit)]
#[tokio::test]
async fn a_preview_of_an_equipment_gives_its_warnings_in_the_interface_language() {
    let warnings = vec![EquipWarning::Strength {
        required: 100,
        actual: 64,
        base: 50,
    }];
    let outcome = Ok(preview(Placement::Equipped { slot: 4 }, warnings));
    let app = app_answering(outcome, Language::Fr);
    let body =
        r#"{"itemId":"/Eikar#0","destination":{"owner":"/Eikar","place":"equipped","slot":4}}"#;
    let warning = json!({"kind": "strength",
        "message": "Demande 100 en force ; le personnage en a 64 (base 50).", "required": 100,
        "actual": 64, "base": 50});
    assert_eq!(
        post(&app, PREVIEW, body).await,
        (
            200,
            json!({"location": "equipped", "locationLabel": "Équipé — Main droite", "x": 4,
                "y": 0, "contentHash": "00000000000000ab", "warnings": [warning]})
        )
    );
    let destination = Destination {
        owner: owner("", "Eikar"),
        target: Target::Equip {
            wearer: Wearer::Character,
            slot: Slot::RightHand,
        },
    };
    assert_eq!(
        received(&app),
        [MoveCommand::Preview {
            item: item("", "Eikar", 0),
            destination,
        }]
    );
}

#[tag(unit)]
#[tokio::test]
async fn a_move_is_executed_with_the_hash_of_the_item_seen_and_answers_where_it_went() {
    let placement = Placement::Stored {
        page: StoragePage::Stash,
        x: 3,
        y: 4,
    };
    let app = app_answering(Ok(preview(placement, Vec::new())), Language::En);
    let body = r#"{"itemId":"/Shared.d2i#7","contentHash":"00000000000000AB",
        "destination":{"owner":"/Shared.d2i","place":"stash-tab-2","cell":{"x":3,"y":4}}}"#;
    assert_eq!(
        post(&app, MOVE, body).await,
        (
            200,
            json!({"location": "stash-tab-2", "locationLabel": "Tab 2", "x": 3, "y": 4,
                "contentHash": "00000000000000ab", "warnings": []})
        )
    );
    let destination = Destination {
        owner: owner("", "Shared.d2i"),
        target: Target::StashTab {
            tab: 2,
            cell: Some(Cell { x: 3, y: 4 }),
        },
    };
    assert_eq!(
        received(&app),
        [MoveCommand::Execute {
            item: item("", "Shared.d2i", 7),
            item_hash: 0xab,
            destination,
        }]
    );
}

#[tag(unit)]
#[tokio::test]
async fn a_move_to_the_mercenary_names_its_slot() {
    let outcome = Ok(preview(Placement::Equipped { slot: 1 }, Vec::new()));
    let app = app_answering(outcome, Language::En);
    let body = r#"{"itemId":"/Eikar#2","contentHash":"00000000000000ab",
        "destination":{"owner":"/Eikar","place":"mercenary","slot":1,"cell":null}}"#;
    assert_eq!(
        post(&app, MOVE, body).await,
        (
            200,
            json!({"location": "mercenary", "locationLabel": "Mercenary", "x": 1, "y": 0,
                "contentHash": "00000000000000ab", "warnings": []})
        )
    );
    let destination = Destination {
        owner: owner("", "Eikar"),
        target: Target::Equip {
            wearer: Wearer::Mercenary,
            slot: Slot::Head,
        },
    };
    assert_eq!(
        received(&app),
        [MoveCommand::Execute {
            item: item("", "Eikar", 2),
            item_hash: 0xab,
            destination,
        }]
    );
}

/// A body naming the item `/Eikar#0` and the destination `destination` (JSON text).
fn with_destination(destination: &str) -> String {
    format!(r#"{{"itemId":"/Eikar#0","destination":{destination}}}"#)
}

#[tag(unit)]
#[tokio::test]
async fn a_missing_field_is_named_by_its_json_path_before_any_command() {
    let cases = [
        (PREVIEW, "{}".to_owned(), "itemId"),
        (
            PREVIEW,
            r#"{"itemId":null,"destination":{"owner":"/Eikar","place":"inventory"}}"#.to_owned(),
            "itemId",
        ),
        (
            PREVIEW,
            r#"{"itemId":"/Eikar#0"}"#.to_owned(),
            "destination",
        ),
        (PREVIEW, with_destination("{}"), "destination.owner"),
        (
            PREVIEW,
            with_destination(r#"{"owner":"/Eikar"}"#),
            "destination.place",
        ),
        (
            PREVIEW,
            with_destination(r#"{"owner":"/Eikar","place":"equipped"}"#),
            "destination.slot",
        ),
        (
            PREVIEW,
            with_destination(r#"{"owner":"/Eikar","place":"mercenary","slot":null}"#),
            "destination.slot",
        ),
        (
            PREVIEW,
            with_destination(r#"{"owner":"/Eikar","place":"inventory","cell":{"y":1}}"#),
            "destination.cell.x",
        ),
        (
            PREVIEW,
            with_destination(r#"{"owner":"/Eikar","place":"inventory","cell":{"x":1}}"#),
            "destination.cell.y",
        ),
        (
            MOVE,
            with_destination(r#"{"owner":"/Eikar","place":"inventory"}"#),
            "contentHash",
        ),
        (
            MOVE,
            r#"{"contentHash":"00000000000000ab"}"#.to_owned(),
            "itemId",
        ),
    ];
    for (path, body, field) in cases {
        let app = Arc::new(FakeApp::new());
        assert_eq!(
            post(&app, path, &body).await,
            (
                400,
                error_now("MISSING_PARAMETER", &format!("Missing parameter: {field}"))
            ),
            "{path} {body}"
        );
        assert!(received(&app).is_empty(), "{path} {body}");
    }
    // in the interface language
    let mut app = FakeApp::new();
    app.settings.language = Language::Fr;
    let app = Arc::new(app);
    assert_eq!(
        post(&app, PREVIEW, &with_destination(r#"{"owner":"/Eikar"}"#)).await,
        (
            400,
            error_now(
                "MISSING_PARAMETER",
                "Paramètre manquant : destination.place"
            )
        )
    );
}

#[tag(unit)]
#[tokio::test]
async fn an_invalid_field_is_a_bad_request_naming_its_value_before_any_command() {
    let cases = [
        (
            PREVIEW,
            r#"{"itemId":"Eikar#0","destination":{"owner":"/Eikar","place":"inventory"}}"#
                .to_owned(),
            "Invalid item identifier: 'Eikar#0' (<folder>/<name>#<number> expected)",
        ),
        (
            PREVIEW,
            with_destination(r#"{"owner":"Eikar","place":"inventory"}"#),
            "Invalid owner: 'Eikar' (<folder>/<name> expected)",
        ),
        (
            PREVIEW,
            with_destination(r#"{"owner":"/Eikar","place":"belt"}"#),
            "Invalid place: 'belt' (inventory, stash, cube, equipped, mercenary or \
             stash-tab-<n> expected)",
        ),
        (
            PREVIEW,
            with_destination(r#"{"owner":"/Eikar","place":"equipped","slot":13}"#),
            "Invalid slot: 13 (1 to 12 expected)",
        ),
        (
            PREVIEW,
            with_destination(r#"{"owner":"/Eikar","place":"inventory","slot":4}"#),
            "A grid or a tab has no slot: destination.slot is only for equipped and \
             mercenary.",
        ),
        (
            PREVIEW,
            with_destination(
                r#"{"owner":"/Eikar","place":"equipped","slot":4,"cell":{"x":0,"y":0}}"#,
            ),
            "An equipment slot has no cell: destination.cell is only for a grid or a tab.",
        ),
        (
            MOVE,
            r#"{"itemId":"/Eikar#0","contentHash":"xyz",
                "destination":{"owner":"/Eikar","place":"inventory"}}"#
                .to_owned(),
            "Invalid content hash: 'xyz' (16 hexadecimal digits expected)",
        ),
    ];
    for (path, body, message) in cases {
        let app = Arc::new(FakeApp::new());
        assert_eq!(
            post(&app, path, &body).await,
            (400, error_now("BAD_REQUEST", message)),
            "{path} {body}"
        );
        assert!(received(&app).is_empty(), "{path} {body}");
    }
}

#[tag(unit)]
#[tokio::test]
async fn a_wrongly_typed_field_is_a_malformed_body_before_any_command() {
    for destination in [
        r#"{"owner":"/Eikar","place":"equipped","slot":"4"}"#,
        r#"{"owner":"/Eikar","place":"equipped","slot":256}"#,
        r#"{"owner":"/Eikar","place":"inventory","cell":{"x":-1,"y":0}}"#,
        r#"{"owner":3,"place":"inventory"}"#,
    ] {
        let app = Arc::new(FakeApp::new());
        let (status, body) = post(&app, PREVIEW, &with_destination(destination)).await;
        assert_eq!(
            (status, &body["code"]),
            (400, &json!("MALFORMED_BODY")),
            "{destination}"
        );
        assert!(received(&app).is_empty(), "{destination}");
    }
}

/// A refusal of the move, made anew for each request.
type MakeRefusal = fn() -> ItemMoveError;

#[tag(unit)]
#[tokio::test]
async fn a_refused_move_is_answered_with_the_status_and_the_code_of_its_refusal() {
    let cases: [(MakeRefusal, u16, &str); 21] = [
        (|| ItemMoveError::GameRunning, 409, "GAME_RUNNING"),
        (
            || ItemMoveError::ItemNotFound(numbered("", "Eikar", 99)),
            404,
            "NOT_FOUND",
        ),
        (
            || ItemMoveError::UnknownItem(ItemKey::Game(0x0bad_cafe)),
            404,
            "NOT_FOUND",
        ),
        (
            || ItemMoveError::CharacterNotFound(owner("", "Nobody")),
            404,
            "NOT_FOUND",
        ),
        (|| ItemMoveError::NoSuchTab(9), 404, "NOT_FOUND"),
        (
            || ItemMoveError::TargetNotInSave(Target::StashTab { tab: 1, cell: None }),
            400,
            "BAD_REQUEST",
        ),
        (
            || ItemMoveError::Unreadable {
                file: PathBuf::from(r"C:\saves\Eikar.d2s"),
                error: ReadError::InvalidHuffmanCode,
            },
            409,
            "SAVE_UNREADABLE",
        ),
        (
            || ItemMoveError::SourceNotAllowed(RefusedSource::Corpse),
            409,
            "SOURCE_NOT_ALLOWED",
        ),
        (
            || ItemMoveError::DifferentGameMode {
                origin: Some(GameMode::new(GameKind::Warlock, false)),
                destination: Some(GameMode::new(GameKind::Warlock, true)),
            },
            409,
            "DIFFERENT_GAME_MODE",
        ),
        (
            || ItemMoveError::DeadHardcoreCharacter(owner("", "Azula")),
            409,
            "DEAD_HARDCORE_CHARACTER",
        ),
        (
            || ItemMoveError::VersionMismatch {
                source_version: 97,
                destination: 105,
            },
            409,
            "VERSION_MISMATCH",
        ),
        (|| ItemMoveError::UnknownSize, 409, "UNKNOWN_SIZE"),
        (
            || ItemMoveError::CubeLeavesCharacter,
            409,
            "CUBE_LEAVES_CHARACTER",
        ),
        (|| ItemMoveError::CubeIntoItself, 409, "CUBE_INTO_ITSELF"),
        (
            || ItemMoveError::HiddenItemToSharedStash,
            409,
            "HIDDEN_ITEM_TO_SHARED_STASH",
        ),
        (|| ItemMoveError::NoCube, 409, "NO_CUBE"),
        (
            || ItemMoveError::UniqueCharmAlreadyInInventory(359, GameKind::Warlock),
            409,
            "UNIQUE_CHARM_ALREADY_IN_INVENTORY",
        ),
        (|| ItemMoveError::NoRoom, 409, "NO_ROOM"),
        (
            || ItemMoveError::Cell(Refusal::Occupied),
            409,
            "CELL_REFUSED",
        ),
        (
            || ItemMoveError::Equip(EquipRefusal::SlotTaken),
            409,
            "EQUIP_REFUSED",
        ),
        (
            || ItemMoveError::ItemChanged(numbered("", "Eikar", 0)),
            409,
            "ITEM_CHANGED",
        ),
    ];
    let body = r#"{"itemId":"/Eikar#0","contentHash":"00000000000000ab",
        "destination":{"owner":"/Eikar","place":"inventory"}}"#;
    for path in [PREVIEW, MOVE] {
        for (refusal, status, code) in cases {
            // the message of the refusal, in the interface language
            let message = refusal().to_error_report(Language::Fr).message;
            let app = app_answering(Err(refusal()), Language::Fr);
            assert_eq!(
                post(&app, path, body).await,
                (status, error_now(code, &message)),
                "{path} {code}"
            );
            assert_eq!(received(&app).len(), 1, "{path} {code}");
        }
    }
}

#[tag(unit)]
#[test]
fn a_failed_move_is_logged_once_with_its_technical_detail_and_a_refusal_is_not() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let body = r#"{"itemId":"/Eikar#0","contentHash":"00000000000000ab",
        "destination":{"owner":"/Eikar","place":"inventory"}}"#;
    let answer = |refusal| {
        let app = app_answering(Err(refusal), Language::En);
        captured_above_debug(|| runtime.block_on(post(&app, MOVE, body)))
    };
    let (graft, logged) = answer(ItemMoveError::Graft(GraftError::NoList(
        ListKind::Mercenary,
    )));
    assert_eq!(
        graft,
        (
            500,
            error_now("MOVE_FAILED", "The move failed; no save was changed.")
        )
    );
    assert_eq!(
        logged,
        [(
            Level::ERROR,
            "Item move failed: the item cannot be grafted: no Mercenary item list in the file"
                .to_owned()
        )]
    );
    let (store, logged) = answer(ItemMoveError::Store(SaveStoreError::Unreadable {
        file: PathBuf::from(r"C:\saves\Eikar.d2s"),
        reason: "locked".to_owned(),
    }));
    assert_eq!(
        store,
        (500, error_now("IO_ERROR", "The saves could not be read."))
    );
    assert_eq!(
        logged,
        [(
            Level::ERROR,
            r"Item move failed: the saves could not be read: cannot read the file C:\saves\Eikar.d2s: locked"
                .to_owned()
        )]
    );
    let (_, logged) = answer(ItemMoveError::NoRoom);
    assert!(logged.is_empty(), "{logged:?}");
}

/// The exchange `POST path` with `body`, answered `(status, answer)`, as a golden file writes
/// it.
fn exchange(path: &str, body: &str, (status, answer): (u16, Value)) -> Value {
    json!({
        "request": {"method": "POST", "path": path, "params": {}, "body": body},
        "response": {"status": status, "contentType": "application/json", "body": answer},
    })
}

#[tag(integration)]
#[tokio::test]
async fn the_answers_of_the_move_respect_the_contract() {
    let warnings = vec![
        EquipWarning::Class {
            required_class_id: 0,
        },
        EquipWarning::Dexterity {
            required: 80,
            actual: 20,
            base: 20,
        },
    ];
    let previewed = Ok(preview(Placement::Equipped { slot: 4 }, warnings));
    let preview_body = with_destination(r#"{"owner":"/Eikar","place":"equipped","slot":4}"#);
    let move_body = r#"{"itemId":"/Eikar#0","contentHash":"00000000000000ab",
        "destination":{"owner":"/Eikar","place":"cube","cell":{"x":0,"y":0}}}"#;
    let moved = Ok(preview(
        Placement::Stored {
            page: StoragePage::Cube,
            x: 0,
            y: 0,
        },
        Vec::new(),
    ));
    let exchanges = [
        exchange(
            PREVIEW,
            &preview_body,
            post(
                &app_answering(previewed, Language::En),
                PREVIEW,
                &preview_body,
            )
            .await,
        ),
        exchange(
            MOVE,
            move_body,
            post(&app_answering(moved, Language::En), MOVE, move_body).await,
        ),
        exchange(
            MOVE,
            move_body,
            post(
                &app_answering(Err(ItemMoveError::NoRoom), Language::En),
                MOVE,
                move_body,
            )
            .await,
        ),
        exchange(
            PREVIEW,
            "{}",
            post(&Arc::new(FakeApp::new()), PREVIEW, "{}").await,
        ),
    ];
    let statuses: Vec<&Value> = exchanges
        .iter()
        .map(|exchange| &exchange["response"]["status"])
        .collect();
    assert_eq!(
        statuses,
        [&json!(200), &json!(200), &json!(409), &json!(400)]
    );
    let contract = contract();
    for exchange in exchanges {
        let errors = contract.check(&exchange).unwrap();
        assert!(errors.is_empty(), "{exchange}: {errors:?}");
    }
}
