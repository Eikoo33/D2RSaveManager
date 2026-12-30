//! The routes of the move buffer, answered by the router on a fake application ([`FakeApp`]):
//! what they command, and what they answer.

use std::path::PathBuf;
use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::header::CONTENT_TYPE;
use d2r_app::item_move::buffer::{
    BufferEntry, BufferError, BufferListing, ListedItem, RemovalReason, RemovedReference,
    UnverifiedReference,
};
use d2r_app::item_move::move_service::RefusedSource;
use d2r_app::save_store::SaveStoreError;
use d2r_app::scan::item_id::{ItemId, OwnerId};
use d2r_app::scan::item_key::ItemKey;
use d2r_core::describe::described_item::DescribedItem;
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::move_buffer::{ItemList, ItemPlace, ItemReference, SaveFile};
use d2r_core::scan_labels::Location;
use d2r_game_data::language::Language;
use d2r_save::error::ReadError;
use d2r_save::item::Item;
use d2r_test_tag::tag;
use serde_json::{Value, json};
use tower::ServiceExt;
use tracing::Level;

use super::super::router;
use super::super::tests::contract;
use crate::fakes::{BufferCommand, FakeApp, captured_above_debug, error_now};
use d2r_game_data::game_kind::GameKind;

/// The route of the buffer.
const BUFFER: &str = "/api/buffer";

/// The route of the removal of a reference.
const REMOVE: &str = "/api/buffer/remove";

/// The key of [`shako`] in the API.
const SHAKO_KEY: &str = "/Lydia.d2s|character|10-20|7|00000000000000ab";

/// The answer of the router on `app` to `method path`, with the JSON body `body` if any: its
/// status and body.
async fn send(app: &Arc<FakeApp>, method: &str, path: &str, body: Option<&str>) -> (u16, Value) {
    let request = Request::builder().method(method).uri(path);
    let request = match body {
        Some(body) => request
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_owned())),
        None => request.body(Body::empty()),
    }
    .unwrap();
    let response = router(FakeApp::state(app)).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// The file `name` of `folder`.
fn file(folder: &str, name: &str) -> SaveFile {
    SaveFile {
        folder: folder.to_owned(),
        name: name.to_owned(),
    }
}

/// The reference to a Shako of the character list of `/Lydia.d2s`, named `name`.
fn shako(name: &str) -> ItemReference {
    ItemReference {
        file: file("", "Lydia.d2s"),
        place: ItemPlace {
            list: ItemList::Character,
            byte_range: 10..20,
        },
        identifier: Some(7),
        hash: 0xab,
        name: name.to_owned(),
    }
}

/// The item `number` of the owner `name` of `folder`.
fn item(folder: &str, name: &str, number: usize) -> ItemId {
    ItemId {
        owner: OwnerId {
            folder: folder.to_owned(),
            name: name.to_owned(),
        },
        number,
    }
}

/// An `r08` rune, described in English, given 2 × 3 cells and the slot 1: the item the
/// listing describes.
fn rune() -> DescribedItem {
    let rune = Item {
        code: "r08".to_owned(),
        ..Item::new(0)
    };
    DescribedItem {
        inv_width: 2,
        inv_height: 3,
        equip_slots: vec![1],
        ..ItemDescriber::game(GameKind::Warlock).describe_item(&rune, 1, Language::En)
    }
}

/// A buffer holding the Shako, found in the inventory of `/Lydia`, a reference removed and
/// one kept unverified.
fn listing() -> BufferListing {
    BufferListing {
        entries: vec![BufferEntry {
            reference: shako("Shako"),
            file: file("", "Lydia.d2s"),
            place: ItemPlace {
                list: ItemList::Character,
                byte_range: 10..20,
            },
            item: ListedItem {
                id: item("", "Lydia", 4),
                key: ItemKey::Compact(item("", "Lydia", 4)),
                duplicate_id: false,
                location: Location::Inventory,
                x: 2,
                y: 1,
                item: rune(),
            },
        }],
        removed: vec![RemovedReference {
            name: "Stone of Jordan".to_owned(),
            reason: RemovalReason::Missing,
        }],
        unverified: vec![UnverifiedReference {
            reference: shako("Harlequin Crest"),
            file: file("Archive", "Lydia.d2s"),
        }],
    }
}

/// [`listing`] as the API answers it, in English.
fn listing_view() -> Value {
    json!({
        "entries": [{"reference": SHAKO_KEY, "name": "Shako", "itemId": "/Lydia#4", "duplicateId": false,
            "item": rune(), "ownerId": "/Lydia", "folder": "", "location": "inventory",
            "locationLabel": "Inventory", "x": 2, "y": 1, "invWidth": 2, "invHeight": 3,
            "equipSlots": [1], "contentHash": "00000000000000ab"}],
        "removed": [{"name": "Stone of Jordan", "reason": "missing",
            "message": "The item is no longer in the saves."}],
        "unverified": [{"reference": SHAKO_KEY, "name": "Harlequin Crest",
            "file": "Archive/Lydia.d2s"}],
    })
}

/// A fake application in `language` whose buffer lists [`listing`] and refuses the next
/// command with `refusal`, if any.
fn app_with(refusal: Option<BufferError>, language: Language) -> Arc<FakeApp> {
    let mut app = FakeApp::new();
    app.settings.language = language;
    app.buffer.listing = listing();
    *app.buffer.refusal.lock().unwrap() = refusal;
    Arc::new(app)
}

/// The commands received by the buffer of `app`.
fn received(app: &FakeApp) -> Vec<BufferCommand> {
    std::mem::take(&mut *app.buffer.received.lock().unwrap())
}

#[tag(unit)]
#[tokio::test]
async fn the_buffer_is_answered_as_listed_with_the_labels_in_the_interface_language() {
    let app = app_with(None, Language::En);
    assert_eq!(send(&app, "GET", BUFFER, None).await, (200, listing_view()));
    assert_eq!(received(&app), [BufferCommand::List]);
    // the buffer reads the saves itself: no snapshot is asked
    assert!(app.scanned_with.lock().unwrap().is_empty());
    let app = app_with(None, Language::Fr);
    let (_, view) = send(&app, "GET", BUFFER, None).await;
    assert_eq!(
        (
            &view["entries"][0]["locationLabel"],
            &view["removed"][0]["message"]
        ),
        (
            &json!("Inventaire"),
            &json!("L'objet n'est plus dans les sauvegardes.")
        )
    );
}

#[tag(unit)]
#[tokio::test]
async fn an_item_added_answers_201_and_the_whole_buffer_even_while_the_game_runs() {
    for game_running in [false, true] {
        let mut app = FakeApp::new();
        app.game_running = game_running;
        app.buffer.listing = listing();
        let app = Arc::new(app);
        assert_eq!(
            send(
                &app,
                "POST",
                BUFFER,
                Some(r#"{"itemId":"Archive/Lydia#4"}"#)
            )
            .await,
            (201, listing_view()),
            "{game_running}"
        );
        assert_eq!(
            received(&app),
            [
                BufferCommand::Add(ItemKey::Compact(item("Archive", "Lydia", 4))),
                BufferCommand::List
            ]
        );
    }
}

#[tag(unit)]
#[tokio::test]
async fn a_reference_is_removed_by_its_key_and_the_whole_buffer_answered() {
    let app = app_with(None, Language::En);
    let body = format!(r#"{{"reference":"{SHAKO_KEY}"}}"#);
    assert_eq!(
        send(&app, "POST", REMOVE, Some(&body)).await,
        (200, listing_view())
    );
    // the key does not hold the name of the item
    assert_eq!(
        received(&app),
        [BufferCommand::Remove(shako("")), BufferCommand::List]
    );
}

#[tag(unit)]
#[tokio::test]
async fn the_buffer_is_emptied_and_answered() {
    let app = app_with(None, Language::En);
    assert_eq!(
        send(&app, "DELETE", BUFFER, None).await,
        (200, listing_view())
    );
    assert_eq!(received(&app), [BufferCommand::Clear, BufferCommand::List]);
}

#[tag(unit)]
#[tokio::test]
async fn a_missing_field_is_named_before_any_command() {
    let cases = [
        (BUFFER, "{}", "itemId"),
        (BUFFER, r#"{"itemId":null}"#, "itemId"),
        (REMOVE, "{}", "reference"),
        (REMOVE, r#"{"reference":null}"#, "reference"),
    ];
    for (path, body, field) in cases {
        let app = app_with(None, Language::En);
        assert_eq!(
            send(&app, "POST", path, Some(body)).await,
            (
                400,
                error_now("MISSING_PARAMETER", &format!("Missing parameter: {field}"))
            ),
            "{path} {body}"
        );
        assert!(received(&app).is_empty(), "{path} {body}");
    }
}

#[tag(unit)]
#[tokio::test]
async fn an_invalid_field_is_a_bad_request_naming_its_value_before_any_command() {
    let cases = [
        (
            BUFFER,
            r#"{"itemId":"Lydia#4"}"#,
            "Invalid item identifier: 'Lydia#4' (<folder>/<name>#<number> expected)",
        ),
        (
            REMOVE,
            r#"{"reference":"nope"}"#,
            "Invalid buffer reference: 'nope' \
             (<folder>/<file>|<list>|<start>-<end>|<identifier>|<hash> expected)",
        ),
    ];
    for (path, body, message) in cases {
        let app = app_with(None, Language::En);
        assert_eq!(
            send(&app, "POST", path, Some(body)).await,
            (400, error_now("BAD_REQUEST", message)),
            "{path} {body}"
        );
        assert!(received(&app).is_empty(), "{path} {body}");
    }
}

/// A refusal of the buffer, made anew for each request.
type MakeRefusal = fn() -> BufferError;

/// A request refused: its method, path and body, the refusal, then the status, code and
/// message answered.
type RefusedCase<'a> = (
    &'a str,
    &'a str,
    Option<&'a str>,
    MakeRefusal,
    u16,
    &'a str,
    &'a str,
);

/// The failure of the store reading `/Lydia.d2s`.
fn locked() -> BufferError {
    BufferError::Store(SaveStoreError::Unreadable {
        file: PathBuf::from(r"C:\saves\Lydia.d2s"),
        reason: "locked".to_owned(),
    })
}

#[tag(unit)]
#[tokio::test]
async fn a_refused_command_is_answered_with_the_status_and_the_code_of_its_refusal() {
    let remove = format!(r#"{{"reference":"{SHAKO_KEY}"}}"#);
    let add = Some(r#"{"itemId":"/Lydia#4"}"#);
    let cases: [RefusedCase<'_>; 12] = [
        (
            "POST",
            BUFFER,
            add,
            || BufferError::AlreadyInBuffer,
            409,
            "ALREADY_IN_BUFFER",
            "L'objet est déjà dans le tampon.",
        ),
        (
            "POST",
            BUFFER,
            add,
            || {
                BufferError::CharacterNotFound(OwnerId {
                    folder: "Gone".to_owned(),
                    name: "Lydia".to_owned(),
                })
            },
            404,
            "NOT_FOUND",
            "Personnage introuvable : Lydia",
        ),
        (
            "POST",
            BUFFER,
            add,
            || {
                BufferError::StashNotFound(OwnerId {
                    folder: String::new(),
                    name: "Nope.d2i".to_owned(),
                })
            },
            404,
            "NOT_FOUND",
            "Coffre partagé introuvable : Nope.d2i",
        ),
        (
            "POST",
            BUFFER,
            add,
            || BufferError::NoSuchItem,
            404,
            "NOT_FOUND",
            "Objet introuvable dans la sauvegarde.",
        ),
        (
            "POST",
            BUFFER,
            add,
            || BufferError::ItemChanged,
            409,
            "ITEM_CHANGED",
            "L'objet a changé depuis son affichage : relancez un scan, puis réessayez.",
        ),
        (
            "POST",
            BUFFER,
            add,
            || BufferError::SourceNotAllowed(RefusedSource::Corpse),
            409,
            "SOURCE_NOT_ALLOWED",
            "Un objet d'un cadavre ne peut pas être déplacé.",
        ),
        (
            "POST",
            BUFFER,
            add,
            || BufferError::HiddenItemNotBufferable,
            409,
            "HIDDEN_ITEM_NOT_BUFFERABLE",
            "Cet objet ne va pas dans le tampon tant que les objets divers sont masqués des \
             listes (voir les réglages) : déplacez-le depuis la disposition de son propriétaire.",
        ),
        (
            "POST",
            BUFFER,
            add,
            || BufferError::Format(ReadError::InvalidHuffmanCode),
            409,
            "SAVE_UNREADABLE",
            "La sauvegarde de l'objet ne peut pas être lue : Code Huffman invalide",
        ),
        (
            "POST",
            BUFFER,
            add,
            locked,
            500,
            "IO_ERROR",
            "Les sauvegardes n'ont pas pu être lues.",
        ),
        (
            "POST",
            REMOVE,
            Some(&remove),
            || BufferError::NotInBuffer,
            404,
            "NOT_FOUND",
            "Cette référence n'est pas dans le tampon.",
        ),
        (
            "POST",
            REMOVE,
            Some(&remove),
            || BufferError::Unwritable("disk full".to_owned()),
            500,
            "IO_ERROR",
            "Le tampon n'a pas pu être écrit.",
        ),
        (
            "DELETE",
            BUFFER,
            None,
            || BufferError::Unwritable("disk full".to_owned()),
            500,
            "IO_ERROR",
            "Le tampon n'a pas pu être écrit.",
        ),
    ];
    for (method, path, body, refusal, status, code, message) in cases {
        let app = app_with(Some(refusal()), Language::Fr);
        assert_eq!(
            send(&app, method, path, body).await,
            (status, error_now(code, message)),
            "{method} {path} {code}"
        );
        // refused: the buffer is not listed
        assert_eq!(received(&app).len(), 1, "{method} {path} {code}");
    }
}

#[tag(unit)]
#[test]
fn a_failure_of_the_disk_is_logged_once_with_its_technical_detail_and_a_refusal_is_not() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let answer = |refusal, method, body| {
        let app = app_with(Some(refusal), Language::En);
        captured_above_debug(|| runtime.block_on(send(&app, method, BUFFER, body)))
    };
    let add = Some(r#"{"itemId":"/Lydia#4"}"#);
    let (_, logged) = answer(locked(), "POST", add);
    assert_eq!(
        logged,
        [(
            Level::ERROR,
            r"Move buffer action failed: the saves could not be read: cannot read the file C:\saves\Lydia.d2s: locked"
                .to_owned()
        )]
    );
    let (_, logged) = answer(
        BufferError::Unwritable("disk full".to_owned()),
        "DELETE",
        None,
    );
    assert_eq!(
        logged,
        [(
            Level::ERROR,
            "Move buffer action failed: the buffer cannot be written: disk full".to_owned()
        )]
    );
    let (_, logged) = answer(BufferError::AlreadyInBuffer, "POST", add);
    assert!(logged.is_empty(), "{logged:?}");
}

/// The exchange `method path` with `body`, answered `(status, answer)`, as a golden file
/// writes it.
fn exchange(method: &str, path: &str, body: Option<&str>, (status, answer): (u16, Value)) -> Value {
    json!({
        "request": {"method": method, "path": path, "params": {}, "body": body},
        "response": {"status": status, "contentType": "application/json", "body": answer},
    })
}

#[tag(integration)]
#[tokio::test]
async fn the_answers_of_the_buffer_respect_the_contract() {
    let add = r#"{"itemId":"/Lydia#4"}"#;
    let remove = format!(r#"{{"reference":"{SHAKO_KEY}"}}"#);
    let mut exchanges = Vec::new();
    for (method, path, body, refusal) in [
        ("GET", BUFFER, None, None),
        ("POST", BUFFER, Some(add), None),
        (
            "POST",
            BUFFER,
            Some(add),
            Some(BufferError::AlreadyInBuffer),
        ),
        ("POST", BUFFER, Some("{}"), None),
        ("POST", REMOVE, Some(remove.as_str()), None),
        (
            "POST",
            REMOVE,
            Some(remove.as_str()),
            Some(BufferError::NotInBuffer),
        ),
        ("DELETE", BUFFER, None, None),
        (
            "DELETE",
            BUFFER,
            None,
            Some(BufferError::Unwritable("disk full".to_owned())),
        ),
    ] {
        let app = app_with(refusal, Language::En);
        let answer = send(&app, method, path, body).await;
        exchanges.push(exchange(method, path, body, answer));
    }
    let statuses: Vec<&Value> = exchanges
        .iter()
        .map(|exchange| &exchange["response"]["status"])
        .collect();
    assert_eq!(
        statuses,
        [
            &json!(200),
            &json!(201),
            &json!(409),
            &json!(400),
            &json!(200),
            &json!(404),
            &json!(200),
            &json!(500)
        ]
    );
    let contract = contract();
    for exchange in exchanges {
        let errors = contract.check(&exchange).unwrap();
        assert!(errors.is_empty(), "{exchange}: {errors:?}");
    }
}
