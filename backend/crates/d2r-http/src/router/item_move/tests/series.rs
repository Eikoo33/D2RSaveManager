//! The route of the preview of a series of moves (`POST /api/items/move/preview-series`),
//! answered by the router on a fake application: what it commands, and what it answers.

use std::path::PathBuf;
use std::sync::Arc;

use d2r_app::error_messages::ToErrorReport;
use d2r_app::item_move::move_service::{
    ItemMoveError, MovePreview, SeriesMove, SeriesPreview, Target,
};
use d2r_app::save_store::SaveStoreError;
use d2r_app::scan::item_key::ItemKey;
use d2r_core::placement::Cell;
use d2r_core::placement::equipment::{EquipRefusal, EquipWarning, Slot, Wearer};
use d2r_game_data::language::Language;
use d2r_save::item_position::{Placement, StoragePage};
use d2r_test_tag::tag;
use serde_json::{Value, json};
use tracing::Level;

use super::super::super::tests::contract;
use super::{exchange, item, owner, post, preview, received};
use crate::fakes::{FakeApp, MoveCommand, captured_above_debug, error_now};

/// The route of the preview of a series.
const SERIES: &str = "/api/items/move/preview-series";

/// A fake application in `language` whose next preview of a series has `outcome`.
fn app_answering(
    outcome: Result<SeriesPreview, ItemMoveError>,
    language: Language,
) -> Arc<FakeApp> {
    let mut app = FakeApp::new();
    app.settings.language = language;
    *app.moves.series_outcome.lock().unwrap() = Some(outcome);
    Arc::new(app)
}

/// A possible move of an item of hash `0xab` to column `x` and row `y` of a grid `page`.
fn stored(page: StoragePage, x: u8, y: u8) -> Result<MovePreview, ItemMoveError> {
    Ok(preview(Placement::Stored { page, x, y }, Vec::new()))
}

/// The move of `item` to the grid `page`, on `cell` or the first free cell.
fn to_grid(item: ItemKey, page: StoragePage, cell: Option<(u16, u16)>) -> SeriesMove<ItemKey> {
    SeriesMove {
        item,
        target: Target::Grid {
            page,
            cell: cell.map(|(x, y)| Cell { x, y }),
        },
    }
}

/// The move of `item` to the slot `slot` of `wearer`.
fn to_slot(item: ItemKey, wearer: Wearer, slot: Slot) -> SeriesMove<ItemKey> {
    SeriesMove {
        item,
        target: Target::Equip { wearer, slot },
    }
}

/// A body sending the items `items` (JSON text) to the inventory of `/Lydia`.
fn to_lydia_inventory(items: &str) -> String {
    format!(r#"{{"destination":{{"owner":"/Lydia","place":"inventory"}},"items":{items}}}"#)
}

/// A body sending the item `/Eikar#0` to the destination `destination` (JSON text).
fn eikar_charm_to(destination: &str) -> String {
    format!(r#"{{"destination":{destination},"items":[{{"itemId":"/Eikar#0"}}]}}"#)
}

#[tag(unit)]
#[tokio::test]
async fn a_series_answers_each_item_in_its_order_in_the_interface_language() {
    let page = StoragePage::Inventory;
    let outcome = Ok(vec![
        stored(page, 2, 1),
        Err(ItemMoveError::NoRoom),
        stored(page, 9, 0),
    ]);
    let app = app_answering(outcome, Language::Fr);
    let body = to_lydia_inventory(
        r#"[{"itemId":"/Eikar#0"},{"itemId":"/TotoI#27","cell":{"x":3,"y":0}},
            {"itemId":"Archive/Eikar#7","cell":null,"slot":null}]"#,
    );
    let in_inventory = |x, y| {
        json!({"location": "inventory", "locationLabel": "Inventaire", "x": x, "y": y,
            "contentHash": "00000000000000ab", "warnings": []})
    };
    assert_eq!(
        post(&app, SERIES, &body).await,
        (
            200,
            json!({"items": [
                {"itemId": "/Eikar#0", "preview": in_inventory(2, 1), "error": null},
                {"itemId": "/TotoI#27", "preview": null, "error": {"code": "NO_ROOM",
                    "message": "Pas assez de place pour cet objet à cet endroit."}},
                {"itemId": "Archive/Eikar#7", "preview": in_inventory(9, 0), "error": null},
            ]})
        )
    );
    assert_eq!(
        received(&app),
        [MoveCommand::PreviewSeries {
            owner: owner("", "Lydia"),
            moves: vec![
                to_grid(item("", "Eikar", 0), page, None),
                to_grid(item("", "TotoI", 27), page, Some((3, 0))),
                to_grid(item("Archive", "Eikar", 7), page, None),
            ],
        }]
    );
    // the move reads the saves itself: no snapshot is asked
    assert!(app.scanned_with.lock().unwrap().is_empty());
}

#[tag(unit)]
#[tokio::test]
async fn the_slot_of_the_destination_is_taken_unless_the_item_names_its_own() {
    let warnings = vec![EquipWarning::Level {
        required: 47,
        actual: 1,
    }];
    let outcome = Ok(vec![
        Ok(preview(Placement::Equipped { slot: 6 }, warnings)),
        Err(ItemMoveError::Equip(EquipRefusal::SlotTaken)),
        Ok(preview(Placement::Equipped { slot: 7 }, Vec::new())),
    ]);
    let app = app_answering(outcome, Language::En);
    let body = r#"{"destination":{"owner":"/TotoI","place":"equipped","slot":6},
        "items":[{"itemId":"/Eikar#20"},{"itemId":"/Lydia#22"},{"itemId":"/Lydia#23","slot":7}]}"#;
    let (status, answer) = post(&app, SERIES, body).await;
    assert_eq!(status, 200);
    assert_eq!(
        answer["items"][0]["preview"],
        json!({"location": "equipped", "locationLabel": "Equipped — Right ring", "x": 6,
            "y": 0, "contentHash": "00000000000000ab", "warnings": [{"kind": "level",
            "message": "Requires level 47; the character is level 1.", "required": 47,
            "actual": 1, "base": null}]})
    );
    assert_eq!(
        answer["items"][1],
        json!({"itemId": "/Lydia#22", "preview": null, "error": {"code": "EQUIP_REFUSED",
            "message": ItemMoveError::Equip(EquipRefusal::SlotTaken)
                .to_error_report(Language::En).message}})
    );
    assert_eq!(
        answer["items"][2]["preview"]["locationLabel"],
        "Equipped — Left ring"
    );
    let character = Wearer::Character;
    assert_eq!(
        received(&app),
        [MoveCommand::PreviewSeries {
            owner: owner("", "TotoI"),
            moves: vec![
                to_slot(item("", "Eikar", 20), character, Slot::RightRing),
                to_slot(item("", "Lydia", 22), character, Slot::RightRing),
                to_slot(item("", "Lydia", 23), character, Slot::LeftRing),
            ],
        }]
    );
    // without a slot of the destination, each item names its own
    let outcome = Ok(vec![Ok(preview(
        Placement::Equipped { slot: 1 },
        Vec::new(),
    ))]);
    let app = app_answering(outcome, Language::En);
    let body = r#"{"destination":{"owner":"/Lydia","place":"mercenary"},
        "items":[{"itemId":"/Eikar#13","slot":1}]}"#;
    assert_eq!(post(&app, SERIES, body).await.0, 200);
    assert_eq!(
        received(&app),
        [MoveCommand::PreviewSeries {
            owner: owner("", "Lydia"),
            moves: vec![to_slot(
                item("", "Eikar", 13),
                Wearer::Mercenary,
                Slot::Head
            )],
        }]
    );
}

#[tag(unit)]
#[tokio::test]
async fn an_equipment_without_a_slot_goes_to_the_slot_the_server_finds() {
    let outcome = Ok(vec![
        Ok(preview(Placement::Equipped { slot: 7 }, Vec::new())),
        Err(ItemMoveError::Equip(EquipRefusal::SlotTaken)),
    ]);
    let app = app_answering(outcome, Language::Fr);
    let body = r#"{"destination":{"owner":"/TotoI","place":"equipped"},
        "items":[{"itemId":"/Eikar#20"},{"itemId":"/Lydia#22","slot":6}]}"#;
    let (status, answer) = post(&app, SERIES, body).await;
    assert_eq!(status, 200);
    assert_eq!(
        answer["items"][0]["preview"],
        json!({"location": "equipped", "locationLabel": "Équipé — Anneau gauche", "x": 7,
            "y": 0, "contentHash": "00000000000000ab", "warnings": []})
    );
    assert_eq!(answer["items"][1]["error"]["code"], "EQUIP_REFUSED");
    assert_eq!(
        received(&app),
        [MoveCommand::PreviewSeries {
            owner: owner("", "TotoI"),
            moves: vec![
                SeriesMove {
                    item: item("", "Eikar", 20),
                    target: Target::FreeSlot {
                        wearer: Wearer::Character
                    },
                },
                to_slot(item("", "Lydia", 22), Wearer::Character, Slot::RightRing),
            ],
        }]
    );
    // the mercenary, the same way
    let outcome = Ok(vec![Ok(preview(
        Placement::Equipped { slot: 1 },
        Vec::new(),
    ))]);
    let app = app_answering(outcome, Language::En);
    let body = r#"{"destination":{"owner":"/Lydia","place":"mercenary"},
        "items":[{"itemId":"/Eikar#13"}]}"#;
    let (status, answer) = post(&app, SERIES, body).await;
    assert_eq!(status, 200);
    assert_eq!(
        (
            &answer["items"][0]["preview"]["location"],
            &answer["items"][0]["preview"]["x"]
        ),
        (&json!("mercenary"), &json!(1))
    );
    assert_eq!(
        received(&app),
        [MoveCommand::PreviewSeries {
            owner: owner("", "Lydia"),
            moves: vec![SeriesMove {
                item: item("", "Eikar", 13),
                target: Target::FreeSlot {
                    wearer: Wearer::Mercenary
                },
            }],
        }]
    );
}

#[tag(unit)]
#[tokio::test]
async fn a_missing_field_is_named_by_its_json_path_before_any_command() {
    let cases = [
        ("{}".to_owned(), "destination"),
        (
            r#"{"destination":{"place":"inventory"},"items":[{"itemId":"/Eikar#0"}]}"#.to_owned(),
            "destination.owner",
        ),
        (eikar_charm_to(r#"{"owner":"/Lydia"}"#), "destination.place"),
        (
            r#"{"destination":{"owner":"/Lydia","place":"inventory"}}"#.to_owned(),
            "items",
        ),
        (to_lydia_inventory("null"), "items"),
        (
            to_lydia_inventory(r#"[{"itemId":"/Eikar#0"},{}]"#),
            "items[1].itemId",
        ),
        (
            to_lydia_inventory(r#"[{"itemId":"/Eikar#0"},{"itemId":null}]"#),
            "items[1].itemId",
        ),
        (
            to_lydia_inventory(r#"[{"itemId":"/Eikar#0","cell":{"y":1}}]"#),
            "items[0].cell.x",
        ),
        (
            to_lydia_inventory(r#"[{"itemId":"/Eikar#0"},{"itemId":"/Eikar#7","cell":{"x":1}}]"#),
            "items[1].cell.y",
        ),
    ];
    for (body, field) in cases {
        let app = Arc::new(FakeApp::new());
        assert_eq!(
            post(&app, SERIES, &body).await,
            (
                400,
                error_now("MISSING_PARAMETER", &format!("Missing parameter: {field}"))
            ),
            "{body}"
        );
        assert!(received(&app).is_empty(), "{body}");
    }
    // in the interface language
    let mut app = FakeApp::new();
    app.settings.language = Language::Fr;
    let app = Arc::new(app);
    assert_eq!(
        post(&app, SERIES, &to_lydia_inventory("[{}]")).await,
        (
            400,
            error_now("MISSING_PARAMETER", "Paramètre manquant : items[0].itemId")
        )
    );
}

#[tag(unit)]
#[tokio::test]
async fn an_invalid_field_is_a_bad_request_naming_its_value_before_any_command() {
    let cases = [
        (
            to_lydia_inventory("[]"),
            "The series names no item: items must name at least one item.",
        ),
        (
            to_lydia_inventory(r#"[{"itemId":"/Eikar#0"},{"itemId":"Eikar#7"}]"#),
            "Invalid item identifier: 'Eikar#7' (<folder>/<name>#<number> expected)",
        ),
        (
            eikar_charm_to(r#"{"owner":"Lydia","place":"inventory"}"#),
            "Invalid owner: 'Lydia' (<folder>/<name> expected)",
        ),
        (
            eikar_charm_to(r#"{"owner":"/Lydia","place":"belt"}"#),
            "Invalid place: 'belt' (inventory, stash, cube, equipped, mercenary or \
             stash-tab-<n> expected)",
        ),
        (
            eikar_charm_to(r#"{"owner":"/Lydia","place":"inventory","slot":4}"#),
            "A grid or a tab has no slot: destination.slot is only for equipped and \
             mercenary.",
        ),
        (
            to_lydia_inventory(r#"[{"itemId":"/Eikar#0"},{"itemId":"/Eikar#7","slot":4}]"#),
            "A grid or a tab has no slot: items[1].slot is only for equipped and mercenary.",
        ),
        (
            r#"{"destination":{"owner":"/TotoI","place":"equipped","slot":6},
                "items":[{"itemId":"/Eikar#20","slot":13}]}"#
                .to_owned(),
            "Invalid slot: 13 (1 to 12 expected)",
        ),
        (
            r#"{"destination":{"owner":"/TotoI","place":"equipped","slot":6},
                "items":[{"itemId":"/Eikar#20","cell":{"x":0,"y":0}}]}"#
                .to_owned(),
            "An equipment slot has no cell: items[0].cell is only for a grid or a tab.",
        ),
    ];
    for (body, message) in cases {
        let app = Arc::new(FakeApp::new());
        assert_eq!(
            post(&app, SERIES, &body).await,
            (400, error_now("BAD_REQUEST", message)),
            "{body}"
        );
        assert!(received(&app).is_empty(), "{body}");
    }
    // in the interface language
    let mut app = FakeApp::new();
    app.settings.language = Language::Fr;
    let app = Arc::new(app);
    assert_eq!(
        post(&app, SERIES, &to_lydia_inventory("[]")).await,
        (
            400,
            error_now(
                "BAD_REQUEST",
                "La série ne nomme aucun objet : items doit nommer au moins un objet."
            )
        )
    );
}

#[tag(unit)]
#[tokio::test]
async fn a_wrongly_typed_field_is_a_malformed_body_before_any_command() {
    for body in [
        to_lydia_inventory("{}"),
        to_lydia_inventory(r#"["/Eikar#0"]"#),
        to_lydia_inventory(r#"[{"itemId":3}]"#),
        to_lydia_inventory(r#"[{"itemId":"/Eikar#0","slot":"4"}]"#),
        to_lydia_inventory(r#"[{"itemId":"/Eikar#0","cell":{"x":-1,"y":0}}]"#),
        r#"{"destination":"/Lydia","items":[{"itemId":"/Eikar#0"}]}"#.to_owned(),
    ] {
        let app = Arc::new(FakeApp::new());
        let (status, answer) = post(&app, SERIES, &body).await;
        assert_eq!(
            (status, &answer["code"]),
            (400, &json!("MALFORMED_BODY")),
            "{body}"
        );
        assert!(received(&app).is_empty(), "{body}");
    }
}

/// A refusal of a whole series, made anew for each request.
type MakeRefusal = fn() -> ItemMoveError;

#[tag(unit)]
#[tokio::test]
async fn a_series_refused_as_a_whole_is_answered_with_the_status_and_the_code_of_its_refusal() {
    let cases: [(MakeRefusal, u16, &str); 3] = [
        (|| ItemMoveError::GameRunning, 409, "GAME_RUNNING"),
        (
            || ItemMoveError::CharacterNotFound(owner("", "Nobody")),
            404,
            "NOT_FOUND",
        ),
        (
            || ItemMoveError::StashNotFound(owner("", "Nothing.d2i")),
            404,
            "NOT_FOUND",
        ),
    ];
    let body = to_lydia_inventory(r#"[{"itemId":"/Eikar#0"}]"#);
    for (refusal, status, code) in cases {
        // the message of the refusal, in the interface language
        let message = refusal().to_error_report(Language::Fr).message;
        let app = app_answering(Err(refusal()), Language::Fr);
        assert_eq!(
            post(&app, SERIES, &body).await,
            (status, error_now(code, &message)),
            "{code}"
        );
        assert_eq!(received(&app).len(), 1, "{code}");
    }
}

/// A failure of the disk while the saves are read.
fn store_failure() -> ItemMoveError {
    ItemMoveError::Store(SaveStoreError::Unreadable {
        file: PathBuf::from(r"C:\saves\Eikar.d2s"),
        reason: "locked".to_owned(),
    })
}

#[tag(unit)]
#[test]
fn a_failure_of_the_server_is_logged_once_with_its_technical_detail_and_a_refusal_is_not() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let body = to_lydia_inventory(r#"[{"itemId":"/Eikar#0"},{"itemId":"/Eikar#7"}]"#);
    let answer = |outcome| {
        let app = app_answering(outcome, Language::En);
        captured_above_debug(|| runtime.block_on(post(&app, SERIES, &body)))
    };
    let detail = r"Item move failed: the saves could not be read: cannot read the file C:\saves\Eikar.d2s: locked";
    // the failure of an item is its answer, the series goes on
    let ((status, items), logged) = answer(Ok(vec![
        Err(store_failure()),
        stored(StoragePage::Inventory, 2, 1),
    ]));
    assert_eq!(status, 200);
    assert_eq!(
        items["items"][0],
        json!({"itemId": "/Eikar#0", "preview": null,
            "error": {"code": "IO_ERROR", "message": "The saves could not be read."}})
    );
    assert_eq!(logged, [(Level::ERROR, detail.to_owned())]);
    // the failure of the whole series
    let (whole, logged) = answer(Err(store_failure()));
    assert_eq!(
        whole,
        (500, error_now("IO_ERROR", "The saves could not be read."))
    );
    assert_eq!(logged, [(Level::ERROR, detail.to_owned())]);
    // a refusal is not logged
    let (_, logged) = answer(Ok(vec![
        Err(ItemMoveError::NoRoom),
        Err(ItemMoveError::Equip(EquipRefusal::SlotTaken)),
    ]));
    assert!(logged.is_empty(), "{logged:?}");
}

#[tag(integration)]
#[tokio::test]
async fn the_answers_of_the_preview_of_a_series_respect_the_contract() {
    let accepted_and_refused = to_lydia_inventory(
        r#"[{"itemId":"/Eikar#0","cell":{"x":9,"y":0}},{"itemId":"/TotoI#27"}]"#,
    );
    let equipped = r#"{"destination":{"owner":"/TotoI","place":"equipped","slot":6},
        "items":[{"itemId":"/Eikar#20"},{"itemId":"/Lydia#23","slot":7}]}"#;
    let warnings = vec![EquipWarning::Class {
        required_class_id: 0,
    }];
    let exchanges = [
        exchange(
            SERIES,
            &accepted_and_refused,
            post(
                &app_answering(
                    Ok(vec![
                        stored(StoragePage::Inventory, 9, 0),
                        Err(ItemMoveError::NoRoom),
                    ]),
                    Language::En,
                ),
                SERIES,
                &accepted_and_refused,
            )
            .await,
        ),
        exchange(
            SERIES,
            equipped,
            post(
                &app_answering(
                    Ok(vec![
                        Ok(preview(Placement::Equipped { slot: 6 }, warnings)),
                        Ok(preview(Placement::Equipped { slot: 7 }, Vec::new())),
                    ]),
                    Language::En,
                ),
                SERIES,
                equipped,
            )
            .await,
        ),
        exchange(
            SERIES,
            &accepted_and_refused,
            post(
                &app_answering(Err(ItemMoveError::GameRunning), Language::En),
                SERIES,
                &accepted_and_refused,
            )
            .await,
        ),
        exchange(
            SERIES,
            "{}",
            post(&Arc::new(FakeApp::new()), SERIES, "{}").await,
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
