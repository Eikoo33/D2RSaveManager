//! The routes of the favourite lists, answered by the router on a fake application
//! ([`FakeApp`]): what they command, and what they answer.

use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::header::CONTENT_TYPE;
use d2r_app::favourites::favourite_list::{LastSeen, StoredFavourite};
use d2r_app::favourites::favourites_service::FavouritesError;
use d2r_app::favourites::favourites_view::{
    BufferedFavourites, FavouriteItem, FavouriteListView, FavouritesView,
};
use d2r_app::item_move::buffer::BufferError;
use d2r_app::scan::item_id::{ItemId, OwnerId};
use d2r_app::scan::item_key::ItemKey;
use d2r_app::scan::items_dto::OwnerKind;
use d2r_core::save_files::WindowsNameError;
use d2r_game_data::language::Language;
use d2r_test_tag::tag;
use serde_json::{Value, json};
use tower::ServiceExt;
use tracing::Level;

use super::super::router;
use super::super::tests::contract;
use crate::fakes::{FakeApp, FavouritesCommand, captured_above_debug, error_now};

/// The route of the lists.
const LISTS: &str = "/api/favourites";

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

/// The list "Runes" holding a Ber Rune not found in the saves, last seen in an archived shared
/// stash.
fn runes() -> FavouritesView {
    FavouritesView {
        lists: vec![FavouriteListView {
            name: "Runes".to_owned(),
            entries: vec![FavouriteItem {
                entry: StoredFavourite {
                    id: "0a1b2c3d".to_owned(),
                    name: "Ber Rune".to_owned(),
                    base_name: "Ber Rune".to_owned(),
                    quality: "normal".to_owned(),
                    code: "r30".to_owned(),
                    category: "rune".to_owned(),
                    graphic: None,
                    unique_id: None,
                    set_item_id: None,
                    inv_width: 1,
                    inv_height: 1,
                    last_seen: Some(LastSeen {
                        owner_type: OwnerKind::Stash,
                        owner_id: "Archive/SharedStashSoftCoreV2.d2i".to_owned(),
                        owner_name: "Shared stash SC".to_owned(),
                        folder: "Archive".to_owned(),
                        archived: true,
                        location: "stash-runes".to_owned(),
                        x: 0,
                        y: 0,
                    }),
                },
                copies: Vec::new(),
            }],
        }],
    }
}

/// [`runes`] as the API answers it.
fn runes_view() -> Value {
    json!({"lists": [{"name": "Runes", "entries": [{"id": "0a1b2c3d", "name": "Ber Rune",
        "baseName": "Ber Rune", "quality": "normal", "code": "r30", "category": "rune",
        "graphic": null, "uniqueId": null, "setItemId": null, "invWidth": 1, "invHeight": 1,
        "lastSeen": {"ownerType": "stash", "ownerId": "Archive/SharedStashSoftCoreV2.d2i",
            "ownerName": "Shared stash SC", "folder": "Archive", "archived": true,
            "location": "stash-runes", "x": 0, "y": 0},
        "copies": []}]}]})
}

/// A fake application in `language` whose lists are [`runes`], a list put in the buffer
/// reporting a name for each outcome, refusing the next command with `refusal`, if any.
fn app_with(refusal: Option<FavouritesError>, language: Language) -> Arc<FakeApp> {
    let mut app = FakeApp::new();
    app.settings.language = language;
    app.favourites.view = runes();
    app.favourites.buffered.favourites = runes();
    app.favourites.buffered.names = BufferedFavourites {
        added: vec!["Ber Rune".to_owned()],
        already_in_buffer: vec!["Jah Rune".to_owned()],
        not_found: vec!["Sur Rune".to_owned()],
        first_copy_only: vec!["Ber Rune".to_owned()],
    };
    *app.favourites.refusal.lock().unwrap() = refusal;
    Arc::new(app)
}

/// The commands received by the lists of `app`.
fn received(app: &FakeApp) -> Vec<FavouritesCommand> {
    std::mem::take(&mut *app.favourites.received.lock().unwrap())
}

/// A command answered with every list: its method, path and body, then the command received.
type ListsCase<'a> = (&'a str, &'a str, Option<&'a str>, u16, FavouritesCommand);

#[tag(unit)]
#[tokio::test]
async fn each_command_of_the_lists_answers_every_list() {
    let cases: [ListsCase<'_>; 6] = [
        ("GET", LISTS, None, 200, FavouritesCommand::List),
        (
            "POST",
            LISTS,
            Some(r#"{"name":" Runes "}"#),
            201,
            FavouritesCommand::Create(" Runes ".to_owned()),
        ),
        (
            "PATCH",
            "/api/favourites/High%20runes",
            Some(r#"{"newName":"Wanted"}"#),
            200,
            FavouritesCommand::Rename {
                name: "High runes".to_owned(),
                new_name: "Wanted".to_owned(),
            },
        ),
        (
            "DELETE",
            "/api/favourites/Runes",
            None,
            200,
            FavouritesCommand::Delete("Runes".to_owned()),
        ),
        (
            "POST",
            "/api/favourites/Runes/items",
            Some(r#"{"itemId":"Archive/Lydia#4"}"#),
            200,
            FavouritesCommand::Add {
                list: "Runes".to_owned(),
                item: ItemKey::Compact(ItemId {
                    owner: OwnerId {
                        folder: "Archive".to_owned(),
                        name: "Lydia".to_owned(),
                    },
                    number: 4,
                }),
                position: None,
            },
        ),
        (
            "DELETE",
            "/api/favourites/Runes/items/0a1b2c3d",
            None,
            200,
            FavouritesCommand::Remove {
                list: "Runes".to_owned(),
                id: "0a1b2c3d".to_owned(),
            },
        ),
    ];
    for (method, path, body, status, command) in cases {
        let app = app_with(None, Language::En);
        assert_eq!(
            send(&app, method, path, body).await,
            (status, runes_view()),
            "{method} {path}"
        );
        assert_eq!(received(&app), [command], "{method} {path}");
    }
}

#[tag(unit)]
#[tokio::test]
async fn an_item_is_added_at_the_position_of_the_body() {
    let cases = [("0", Some(0)), ("3", Some(3)), ("null", None)];
    for (sent, position) in cases {
        let app = app_with(None, Language::En);
        let body = format!(r#"{{"itemId":"Archive/Lydia#4","position":{sent}}}"#);
        assert_eq!(
            send(&app, "POST", "/api/favourites/Runes/items", Some(&body)).await,
            (200, runes_view()),
            "{body}"
        );
        let received = received(&app);
        assert!(
            matches!(
                received.as_slice(),
                [FavouritesCommand::Add { position: asked, .. }] if *asked == position
            ),
            "{body}: {received:?}"
        );
    }
}

#[tag(unit)]
#[tokio::test]
async fn a_position_that_is_not_a_natural_number_is_a_malformed_body_before_any_command() {
    for sent in ["-1", "1.5", r#""1""#] {
        let app = app_with(None, Language::En);
        let body = format!(r#"{{"itemId":"Archive/Lydia#4","position":{sent}}}"#);
        let (status, answer) = send(&app, "POST", "/api/favourites/Runes/items", Some(&body)).await;
        assert_eq!(
            (status, &answer["code"]),
            (400, &json!("MALFORMED_BODY")),
            "{body}"
        );
        assert!(received(&app).is_empty(), "{body}");
    }
}

#[tag(unit)]
#[tokio::test]
async fn the_entries_chosen_put_in_the_buffer_answer_the_lists_the_buffer_and_the_names_by_outcome()
{
    let app = app_with(None, Language::En);
    let body = r#"{"entryIds":["0a1b2c3d","00000099"]}"#;
    let (status, answer) = send(&app, "POST", "/api/favourites/Runes/buffer", Some(body)).await;
    assert_eq!(
        (status, answer),
        (
            200,
            json!({
                "favourites": runes_view(),
                "buffer": {"entries": [], "removed": [], "unverified": []},
                "added": ["Ber Rune"],
                "alreadyInBuffer": ["Jah Rune"],
                "notFound": ["Sur Rune"],
                "firstCopyOnly": ["Ber Rune"],
            })
        )
    );
    assert_eq!(
        received(&app),
        [FavouritesCommand::PutInBuffer {
            list: "Runes".to_owned(),
            entry_ids: vec!["0a1b2c3d".to_owned(), "00000099".to_owned()],
        }]
    );
}

#[tag(unit)]
#[tokio::test]
async fn an_empty_choice_is_a_command_like_another() {
    let app = app_with(None, Language::En);
    let path = "/api/favourites/Runes/buffer";
    let (status, _) = send(&app, "POST", path, Some(r#"{"entryIds":[]}"#)).await;
    assert_eq!(status, 200);
    assert_eq!(
        received(&app),
        [FavouritesCommand::PutInBuffer {
            list: "Runes".to_owned(),
            entry_ids: Vec::new(),
        }]
    );
}

#[tag(unit)]
#[tokio::test]
async fn a_choice_that_is_not_an_array_of_texts_or_no_body_is_malformed_before_any_command() {
    let cases = [
        Some(r#"{"entryIds":"0a1b2c3d"}"#),
        Some(r#"{"entryIds":[1]}"#),
        None,
    ];
    for body in cases {
        let app = app_with(None, Language::En);
        let answer = send(&app, "POST", "/api/favourites/Runes/buffer", body).await;
        assert_eq!(
            (answer.0, &answer.1["code"]),
            (400, &json!("MALFORMED_BODY")),
            "{body:?}"
        );
        assert!(received(&app).is_empty(), "{body:?}");
    }
}

#[tag(unit)]
#[tokio::test]
async fn a_missing_field_is_named_before_any_command() {
    let cases = [
        ("POST", LISTS, "{}", "name"),
        ("POST", LISTS, r#"{"name":null}"#, "name"),
        ("PATCH", "/api/favourites/Runes", "{}", "newName"),
        ("POST", "/api/favourites/Runes/items", "{}", "itemId"),
        ("POST", "/api/favourites/Runes/buffer", "{}", "entryIds"),
    ];
    for (method, path, body, field) in cases {
        let app = app_with(None, Language::En);
        assert_eq!(
            send(&app, method, path, Some(body)).await,
            (
                400,
                error_now("MISSING_PARAMETER", &format!("Missing parameter: {field}"))
            ),
            "{method} {path} {body}"
        );
        assert!(received(&app).is_empty(), "{method} {path} {body}");
    }
}

#[tag(unit)]
#[tokio::test]
async fn an_invalid_item_identifier_is_a_bad_request_before_any_command() {
    let app = app_with(None, Language::En);
    assert_eq!(
        send(
            &app,
            "POST",
            "/api/favourites/Runes/items",
            Some(r#"{"itemId":"Lydia#4"}"#)
        )
        .await,
        (
            400,
            error_now(
                "BAD_REQUEST",
                "Invalid item identifier: 'Lydia#4' (<folder>/<name>#<number> expected)"
            )
        )
    );
    assert!(received(&app).is_empty());
}

/// A refusal of the lists, made anew for each request.
type MakeRefusal = fn() -> FavouritesError;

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

#[tag(unit)]
#[tokio::test]
async fn a_refused_command_is_answered_with_the_status_and_the_code_of_its_refusal() {
    let create = Some(r#"{"name":"Runes"}"#);
    let add = Some(r#"{"itemId":"0a1b2c3d"}"#);
    let items = "/api/favourites/Runes/items";
    let cases: [RefusedCase<'_>; 11] = [
        (
            "POST",
            LISTS,
            create,
            || FavouritesError::ListExists {
                name: "Runes".to_owned(),
            },
            409,
            "FAVOURITE_LIST_EXISTS",
            "Une liste nommée « Runes » existe déjà.",
        ),
        (
            "POST",
            LISTS,
            create,
            || FavouritesError::InvalidName(WindowsNameError::Empty),
            400,
            "BAD_REQUEST",
            "Nom de liste vide",
        ),
        (
            "PATCH",
            "/api/favourites/Gone",
            Some(r#"{"newName":"Runes"}"#),
            || FavouritesError::ListNotFound {
                name: "Gone".to_owned(),
            },
            404,
            "NOT_FOUND",
            "Liste introuvable : Gone",
        ),
        (
            "POST",
            items,
            add,
            || FavouritesError::ItemNotFound,
            404,
            "NOT_FOUND",
            "Objet introuvable dans la sauvegarde.",
        ),
        (
            "POST",
            items,
            add,
            || FavouritesError::CompactItem,
            409,
            "COMPACT_ITEM_NOT_FAVOURITE",
            "Cet objet ne peut pas être un favori : il n'a pas d'identifiant propre dans le jeu \
             (runes, gemmes et autres objets compacts).",
        ),
        (
            "POST",
            items,
            add,
            || FavouritesError::HiddenItem,
            409,
            "HIDDEN_ITEM_NOT_FAVOURITE",
            "Cet objet ne peut pas être un favori tant que les objets divers sont masqués des \
             listes (voir les réglages).",
        ),
        (
            "DELETE",
            "/api/favourites/Runes/items/0a1b2c3d",
            None,
            || FavouritesError::EntryNotFound,
            404,
            "NOT_FOUND",
            "Cet objet n'est pas dans la liste.",
        ),
        (
            "GET",
            LISTS,
            None,
            || FavouritesError::Unreadable("access denied".to_owned()),
            500,
            "IO_ERROR",
            "Les listes de favoris n'ont pas pu être lues.",
        ),
        (
            "DELETE",
            "/api/favourites/Runes",
            None,
            || FavouritesError::Unwritable("disk full".to_owned()),
            500,
            "IO_ERROR",
            "La liste de favoris n'a pas pu être écrite.",
        ),
        (
            "POST",
            "/api/favourites/Gone/buffer",
            Some(r#"{"entryIds":["0a1b2c3d"]}"#),
            || FavouritesError::ListNotFound {
                name: "Gone".to_owned(),
            },
            404,
            "NOT_FOUND",
            "Liste introuvable : Gone",
        ),
        (
            "POST",
            "/api/favourites/Runes/buffer",
            Some(r#"{"entryIds":["0a1b2c3d"]}"#),
            || FavouritesError::Buffer(BufferError::Unwritable("disk full".to_owned())),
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
        assert_eq!(received(&app).len(), 1, "{method} {path} {code}");
    }
}

#[tag(unit)]
#[test]
fn a_failure_of_the_disk_is_logged_once_with_its_technical_detail_and_a_refusal_is_not() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let answer = |refusal, method, path, body| {
        let app = app_with(Some(refusal), Language::En);
        captured_above_debug(|| runtime.block_on(send(&app, method, path, body)))
    };
    let (_, logged) = answer(
        FavouritesError::Buffer(BufferError::Unwritable("disk full".to_owned())),
        "POST",
        "/api/favourites/Runes/buffer",
        Some(r#"{"entryIds":["0a1b2c3d"]}"#),
    );
    assert_eq!(
        logged,
        [(
            Level::ERROR,
            "Favourite lists action failed: the items of the list cannot be put in the buffer: \
             the buffer cannot be written: disk full"
                .to_owned()
        )]
    );
    let (_, logged) = answer(
        FavouritesError::ListNotFound {
            name: "Runes".to_owned(),
        },
        "DELETE",
        "/api/favourites/Runes",
        None,
    );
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

/// A request checked against the contract: its method, path and body, the refusal of the
/// application, if any, then the status answered.
type ContractCase<'a> = (
    &'a str,
    &'a str,
    Option<&'a str>,
    Option<FavouritesError>,
    u16,
);

#[tag(integration)]
#[tokio::test]
async fn the_answers_of_the_lists_respect_the_contract() {
    let exists = || FavouritesError::ListExists {
        name: "Runes".to_owned(),
    };
    let cases: [ContractCase<'_>; 12] = [
        ("GET", LISTS, None, None, 200),
        ("POST", LISTS, Some(r#"{"name":"Runes"}"#), None, 201),
        (
            "POST",
            LISTS,
            Some(r#"{"name":"Runes"}"#),
            Some(exists()),
            409,
        ),
        (
            "PATCH",
            "/api/favourites/Runes",
            Some(r#"{"newName":"Wanted"}"#),
            None,
            200,
        ),
        ("DELETE", "/api/favourites/Runes", None, None, 200),
        (
            "POST",
            "/api/favourites/Runes/items",
            Some(r#"{"itemId":"0a1b2c3d"}"#),
            Some(FavouritesError::CompactItem),
            409,
        ),
        (
            "POST",
            "/api/favourites/Runes/items",
            Some(r#"{"itemId":"0a1b2c3d"}"#),
            None,
            200,
        ),
        (
            "POST",
            "/api/favourites/Runes/items",
            Some(r#"{"itemId":"0a1b2c3d","position":0}"#),
            None,
            200,
        ),
        (
            "POST",
            "/api/favourites/Runes/items",
            Some(r#"{"itemId":"0a1b2c3d","position":null}"#),
            None,
            200,
        ),
        (
            "DELETE",
            "/api/favourites/Runes/items/0a1b2c3d",
            None,
            None,
            200,
        ),
        (
            "POST",
            "/api/favourites/Runes/buffer",
            Some(r#"{"entryIds":["0a1b2c3d"]}"#),
            None,
            200,
        ),
        (
            "POST",
            "/api/favourites/Runes/buffer",
            Some(r#"{"entryIds":["0a1b2c3d"]}"#),
            Some(FavouritesError::Unreadable("access denied".to_owned())),
            500,
        ),
    ];
    let contract = contract();
    for (method, path, body, refusal, status) in cases {
        let app = app_with(refusal, Language::En);
        let answer = send(&app, method, path, body).await;
        assert_eq!(answer.0, status, "{method} {path}");
        let exchange = exchange(method, path, body, answer);
        let errors = contract.check(&exchange).unwrap();
        assert!(errors.is_empty(), "{exchange}: {errors:?}");
    }
}
