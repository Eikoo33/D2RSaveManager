//! The archiving routes, answered by the router on a fake application ([`FakeApp`]): what
//! they command, and what they answer.

use std::path::PathBuf;
use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::header::CONTENT_TYPE;
use d2r_app::archive::archive_dto::MoveResult;
use d2r_app::archive::{ArchiveError, CharacterRef};
use d2r_app::scan::saves_dto::FolderInfo;
use d2r_core::save_files::FolderNameError;
use d2r_game_data::language::Language;
use d2r_test_tag::tag;
use serde_json::{Value, json};
use tower::ServiceExt;

use super::super::router;
use super::super::tests::contract;
use super::{CreateFolder, MoveRequest, MovedCharacter, RenameFolder};
use crate::fakes::{
    ArchiveCommand, FakeApp, NEW_YEAR_TEXT, empty_snapshot, error_at_fake_time, error_now,
};

/// The answer of the router on `app` to `method uri`, without body: its status and body.
async fn serve(app: &Arc<FakeApp>, method: &str, uri: &str) -> (u16, Value) {
    send(app, method, uri, None, "").await
}

/// The answer of the router on `app` to `method uri` with the JSON body `body`.
async fn send_json(app: &Arc<FakeApp>, method: &str, uri: &str, body: &str) -> (u16, Value) {
    send(app, method, uri, Some("application/json"), body).await
}

/// The answer of the router on `app` to `method uri` with the body `body` of Content-Type
/// `content_type` (none if absent): its status and body.
async fn send(
    app: &Arc<FakeApp>,
    method: &str,
    uri: &str,
    content_type: Option<&str>,
    body: &str,
) -> (u16, Value) {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(content_type) = content_type {
        request = request.header(CONTENT_TYPE, content_type);
    }
    let request = request.body(Body::from(body.to_owned())).unwrap();
    let response = router(FakeApp::state(app)).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

/// The golden exchange `api/<language>/<name>.json`.
fn golden(language: &str, name: &str) -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/golden/api")
        .join(language)
        .join(format!("{name}.json"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// The request body of the golden exchange `exchange`.
fn body_text(exchange: &Value) -> &str {
    exchange["request"]["body"].as_str().unwrap()
}

/// The answer of the router on `app` to the request of the golden exchange `exchange` (a
/// JSON body): its status and body.
async fn replay(app: &Arc<FakeApp>, exchange: &Value) -> (u16, Value) {
    let request = &exchange["request"];
    let (method, path) = (request["method"].as_str(), request["path"].as_str());
    send_json(app, method.unwrap(), path.unwrap(), body_text(exchange)).await
}

/// The status and body of the golden error `exchange`, at the time of the fake clock.
fn response_of(exchange: &Value) -> (u16, Value) {
    let response = &exchange["response"];
    let status = u16::try_from(response["status"].as_u64().unwrap()).unwrap();
    (status, error_at_fake_time(&response["body"]))
}

/// A fake application whose saves have the root and the archive folder `Archive`.
fn app_with_folders() -> FakeApp {
    let mut snapshot = empty_snapshot(PathBuf::from("C:/saves"));
    snapshot.folders = vec![
        FolderInfo {
            name: String::new(),
            label: "Active characters".to_owned(),
            active: true,
            character_count: 2,
            holds_other_modes: false,
        },
        FolderInfo {
            name: "Archive".to_owned(),
            label: "Archive".to_owned(),
            active: false,
            character_count: 0,
            holds_other_modes: true,
        },
    ];
    let mut app = FakeApp::new();
    app.snapshot = Arc::new(snapshot);
    app
}

/// The folders of [`app_with_folders`], as answered.
fn folders_json() -> serde_json::Value {
    json!([
        {"name": "", "label": "Active characters", "active": true, "characterCount": 2,
            "holdsOtherModes": false},
        {"name": "Archive", "label": "Archive", "active": false, "characterCount": 0,
            "holdsOtherModes": true}
    ])
}

#[tag(unit)]
#[tokio::test]
async fn deleting_a_folder_answers_the_folders_read_after_the_deletion() {
    let app = Arc::new(app_with_folders());
    assert_eq!(
        serve(&app, "DELETE", "/api/folders/Archive").await,
        (200, folders_json())
    );
    // the deletion is commanded in the saves folder of the settings, before any snapshot
    let command = ArchiveCommand::DeleteFolder {
        saves_dir: PathBuf::from("C:/saves"),
        name: "Archive".to_owned(),
    };
    assert_eq!(*app.archive.received.lock().unwrap(), [(command, 0)]);
    assert_eq!(app.scanned_with.lock().unwrap().len(), 1);
}

#[tag(unit)]
#[tokio::test]
async fn a_refused_deletion_answers_the_error_in_the_interface_language() {
    // golden `api/fr/error-folder-delete-not-empty.json`
    let mut app = app_with_folders();
    app.settings.language = Language::Fr;
    *app.archive.refusal.lock().unwrap() = Some(ArchiveError::FolderNotEmpty {
        name: "Archive".to_owned(),
    });
    let app = Arc::new(app);
    let message = "Le dossier « Archive » n'est pas vide : seuls les dossiers vides peuvent \
                   être supprimés.";
    assert_eq!(
        serve(&app, "DELETE", "/api/folders/Archive").await,
        (
            409,
            json!({"code": "FOLDER_NOT_EMPTY", "message": message, "timestamp": NEW_YEAR_TEXT})
        )
    );
    // no snapshot is read for a refusal
    assert!(app.scanned_with.lock().unwrap().is_empty());
}

#[tag(unit)]
#[tokio::test]
async fn the_router_deletes_the_folder_named_by_the_path() {
    // golden `api/en/error-folder-delete-unknown.json`
    let app = app_with_folders();
    *app.archive.refusal.lock().unwrap() = Some(ArchiveError::FolderNotFound {
        name: "My Nope".to_owned(),
    });
    let app = Arc::new(app);
    assert_eq!(
        serve(&app, "DELETE", "/api/folders/My%20Nope").await,
        (
            404,
            json!({"code": "NOT_FOUND", "message": "Folder not found: My Nope",
                "timestamp": NEW_YEAR_TEXT})
        )
    );
    assert_eq!(
        serve(&app, "DELETE", "/api/folders/Archive").await,
        (200, folders_json())
    );
    // the name of the path is percent-decoded
    let command = |name: &str| {
        let saves_dir = PathBuf::from("C:/saves");
        let name = name.to_owned();
        (ArchiveCommand::DeleteFolder { saves_dir, name }, 0)
    };
    assert_eq!(
        *app.archive.received.lock().unwrap(),
        [command("My Nope"), command("Archive")]
    );
}

#[tag(unit)]
#[tokio::test]
async fn renaming_a_folder_answers_the_folders_read_after_the_rename() {
    let app = Arc::new(app_with_folders());
    let body = r#"{"newName":"Old","force":true}"#;
    assert_eq!(
        send_json(&app, "PATCH", "/api/folders/Archive", body).await,
        (200, folders_json())
    );
    let command = ArchiveCommand::RenameFolder {
        saves_dir: PathBuf::from("C:/saves"),
        name: "Archive".to_owned(),
        new_name: Some("Old".to_owned()),
        force: true,
    };
    assert_eq!(*app.archive.received.lock().unwrap(), [(command, 0)]);
    assert_eq!(app.scanned_with.lock().unwrap().len(), 1);
}

#[tag(golden)]
#[tokio::test]
async fn a_rename_is_not_forced_unless_asked_and_its_refusal_is_answered() {
    let exchange = golden("fr", "error-folder-rename-unknown");
    let mut app = app_with_folders();
    app.settings.language = Language::Fr;
    *app.archive.refusal.lock().unwrap() = Some(ArchiveError::FolderNotFound {
        name: "Nope".to_owned(),
    });
    let app = Arc::new(app);
    assert_eq!(replay(&app, &exchange).await, response_of(&exchange));
    let command = ArchiveCommand::RenameFolder {
        saves_dir: PathBuf::from("C:/saves"),
        name: "Nope".to_owned(),
        new_name: Some("Other".to_owned()),
        force: false,
    };
    assert_eq!(*app.archive.received.lock().unwrap(), [(command, 0)]);
}

#[tag(unit)]
#[tokio::test]
async fn creating_a_folder_answers_the_folders_read_after_the_creation() {
    let app = Arc::new(app_with_folders());
    // answered `201 Created`
    let body = r#"{"name":"Archive"}"#;
    assert_eq!(
        send_json(&app, "POST", "/api/folders", body).await,
        (201, folders_json())
    );
    let command = ArchiveCommand::CreateFolder {
        saves_dir: PathBuf::from("C:/saves"),
        name: Some("Archive".to_owned()),
    };
    assert_eq!(*app.archive.received.lock().unwrap(), [(command, 0)]);
    assert_eq!(app.scanned_with.lock().unwrap().len(), 1);
}

#[tag(golden)]
#[tokio::test]
async fn a_refused_creation_answers_the_golden_errors() {
    // the request of each golden file commanded as read, its refusal answered as recorded
    for language in Language::ALL {
        let cases = [
            (
                "error-folder-create-missing-name",
                None,
                ArchiveError::FolderName(FolderNameError::Missing),
            ),
            (
                "error-folder-create-reserved-name",
                Some("CON"),
                ArchiveError::FolderName(FolderNameError::Reserved {
                    name: "CON".to_owned(),
                }),
            ),
            (
                "error-folder-create-exists",
                Some("Archive"),
                ArchiveError::FolderExists {
                    name: "Archive".to_owned(),
                },
            ),
        ];
        for (name, folder, refusal) in cases {
            let exchange = golden(language.key(), name);
            let mut app = app_with_folders();
            app.settings.language = language;
            *app.archive.refusal.lock().unwrap() = Some(refusal);
            let app = Arc::new(app);
            assert_eq!(
                replay(&app, &exchange).await,
                response_of(&exchange),
                "{name}"
            );
            let command = ArchiveCommand::CreateFolder {
                saves_dir: PathBuf::from("C:/saves"),
                name: folder.map(str::to_owned),
            };
            assert_eq!(*app.archive.received.lock().unwrap(), [(command, 0)]);
        }
    }
}

#[tag(golden)]
#[tokio::test]
async fn a_move_without_any_character_is_refused_before_any_command() {
    // golden `error-move-no-character`, and a body without `characters` (read as none)
    for language in Language::ALL {
        let exchange = golden(language.key(), "error-move-no-character");
        for body in [body_text(&exchange), "{}"] {
            let mut app = app_with_folders();
            app.settings.language = language;
            let app = Arc::new(app);
            let answer = send_json(&app, "POST", "/api/characters/move", body).await;
            assert_eq!(answer, response_of(&exchange));
            assert!(app.archive.received.lock().unwrap().is_empty());
        }
    }
}

#[tag(golden)]
#[tokio::test]
async fn a_refused_move_answers_the_golden_errors() {
    // the request of each golden file commanded as read (neither created nor forced), its
    // refusal answered as recorded
    let moved = |folder: &str, name: &str| CharacterRef {
        folder: Some(folder.to_owned()),
        name: name.to_owned(),
    };
    for language in Language::ALL {
        let cases = [
            (
                "error-move-file-exists",
                moved("Archive", "Lydia"),
                "",
                ArchiveError::AlreadyInFolder {
                    name: "Lydia".to_owned(),
                    folder: String::new(),
                },
            ),
            (
                "error-move-invalid-target",
                moved("", "Eikar"),
                "a/b",
                ArchiveError::FolderName(FolderNameError::Invalid {
                    name: "a/b".to_owned(),
                }),
            ),
            (
                "error-move-same-folder",
                moved("", "Eikar"),
                "",
                ArchiveError::SameFolder {
                    name: "Eikar".to_owned(),
                },
            ),
            (
                "error-move-unknown-character",
                moved("", "Nobody"),
                "Archive",
                ArchiveError::CharacterNotFound {
                    name: "Nobody".to_owned(),
                },
            ),
            (
                "error-move-unknown-target",
                moved("", "Eikar"),
                "Nope",
                ArchiveError::FolderNotFound {
                    name: "Nope".to_owned(),
                },
            ),
        ];
        for (name, character, target, refusal) in cases {
            let exchange = golden(language.key(), name);
            let mut app = app_with_folders();
            app.settings.language = language;
            *app.archive.refusal.lock().unwrap() = Some(refusal);
            let app = Arc::new(app);
            assert_eq!(
                replay(&app, &exchange).await,
                response_of(&exchange),
                "{name}"
            );
            let command = ArchiveCommand::Move {
                saves_dir: PathBuf::from("C:/saves"),
                characters: vec![character],
                target: target.to_owned(),
                create_target: false,
                force: false,
            };
            assert_eq!(*app.archive.received.lock().unwrap(), [(command, 0)]);
        }
    }
}

#[tag(unit)]
#[tokio::test]
async fn a_move_without_target_goes_to_the_active_characters() {
    let app = Arc::new(app_with_folders());
    let body = r#"{"characters":[{"folder":"Archive","name":"Lydia"}]}"#;
    assert_eq!(
        send_json(&app, "POST", "/api/characters/move", body).await,
        (200, json!({"moved": []}))
    );
    let command = ArchiveCommand::Move {
        saves_dir: PathBuf::from("C:/saves"),
        characters: vec![CharacterRef {
            folder: Some("Archive".to_owned()),
            name: "Lydia".to_owned(),
        }],
        target: String::new(),
        create_target: false,
        force: false,
    };
    assert_eq!(*app.archive.received.lock().unwrap(), [(command, 0)]);
}

#[tag(unit)]
#[test]
fn the_bodies_are_read_with_their_camel_case_names_and_unknown_fields_ignored() {
    let request: MoveRequest = serde_json::from_str(
        r#"{"characters":[{"name":"Eikar","extra":1}],"target":"T","createTarget":true,"force":false,"x":null}"#,
    )
    .unwrap();
    let expected = MoveRequest {
        characters: Some(vec![MovedCharacter {
            folder: None,
            name: "Eikar".to_owned(),
        }]),
        target: Some("T".to_owned()),
        create_target: Some(true),
        force: Some(false),
    };
    assert_eq!(request, expected);
    let rename: RenameFolder = serde_json::from_str(r#"{"newName":"A","force":true}"#).unwrap();
    let expected = RenameFolder {
        new_name: Some("A".to_owned()),
        force: Some(true),
    };
    assert_eq!(rename, expected);
    let create: CreateFolder = serde_json::from_str(r#"{"name":null,"newName":"A"}"#).unwrap();
    assert_eq!(create, CreateFolder { name: None });
}

/// An exchange `method path` with the JSON request body `body` (none: null) and the answer
/// `(status, answer)`, written like a golden file.
fn exchange(method: &str, path: &str, body: Option<&str>, (status, answer): (u16, Value)) -> Value {
    json!({
        "request": {"method": method, "path": path, "params": {}, "body": body},
        "response": {"status": status, "contentType": "application/json", "body": answer},
    })
}

#[tag(integration)]
#[tokio::test]
async fn the_answers_respect_the_contract() {
    let app = app_with_folders();
    *app.archive.moved.lock().unwrap() = vec![MoveResult {
        name: "Lydia".to_owned(),
        from: String::new(),
        to: "Archive".to_owned(),
        files: vec!["Lydia.d2s".to_owned()],
    }];
    let app = Arc::new(app);
    let (create, rename, move_body) = (
        r#"{"name":"New"}"#,
        r#"{"newName":"Old","force":true}"#,
        r#"{"characters":[{"folder":"","name":"Lydia"}],"target":"Archive"}"#,
    );
    let created = send_json(&app, "POST", "/api/folders", create).await;
    let renamed = send_json(&app, "PATCH", "/api/folders/Archive", rename).await;
    let moved = send_json(&app, "POST", "/api/characters/move", move_body).await;
    *app.archive.refusal.lock().unwrap() = Some(ArchiveError::GameRunning);
    let refused = send_json(&app, "PATCH", "/api/folders/Archive", rename).await;
    let exchanges = [
        exchange("POST", "/api/folders", Some(create), created),
        exchange("PATCH", "/api/folders/Archive", Some(rename), renamed),
        exchange("PATCH", "/api/folders/Archive", Some(rename), refused),
        exchange("POST", "/api/characters/move", Some(move_body), moved),
        exchange(
            "DELETE",
            "/api/folders/Archive",
            None,
            serve(&app, "DELETE", "/api/folders/Archive").await,
        ),
    ];
    let contract = contract();
    for exchange in exchanges {
        let errors = contract.check(&exchange).unwrap();
        assert!(errors.is_empty(), "{exchange}: {errors:?}");
    }
}

#[tag(unit)]
#[tokio::test]
async fn the_router_moves_the_characters_of_the_json_body() {
    let app = app_with_folders();
    *app.archive.moved.lock().unwrap() = vec![MoveResult {
        name: "Lydia".to_owned(),
        from: "Archive".to_owned(),
        to: String::new(),
        files: vec!["Lydia.d2s".to_owned()],
    }];
    let app = Arc::new(app);
    let body = r#"{"characters":[{"folder":"Archive","name":"Lydia"},{"name":"Eikar"}],
        "target":"","createTarget":true,"force":true}"#;
    let moved = json!({"name": "Lydia", "from": "Archive", "to": "", "files": ["Lydia.d2s"]});
    assert_eq!(
        send_json(&app, "POST", "/api/characters/move", body).await,
        (200, json!({"moved": [moved]}))
    );
    let command = ArchiveCommand::Move {
        saves_dir: PathBuf::from("C:/saves"),
        characters: vec![
            CharacterRef {
                folder: Some("Archive".to_owned()),
                name: "Lydia".to_owned(),
            },
            CharacterRef {
                folder: None,
                name: "Eikar".to_owned(),
            },
        ],
        target: String::new(),
        create_target: true,
        force: true,
    };
    assert_eq!(*app.archive.received.lock().unwrap(), [(command, 0)]);
    // the moves are answered without reading the folders again
    assert!(app.scanned_with.lock().unwrap().is_empty());
}

#[tag(unit)]
#[tokio::test]
async fn an_unreadable_or_non_json_body_is_refused_without_any_command() {
    let app = Arc::new(app_with_folders());
    let bodies = [
        (
            "POST",
            "/api/characters/move",
            r#"{"characters":[{"name":"Lydia"}],"force":"yes"}"#,
        ),
        (
            "POST",
            "/api/characters/move",
            r#"{"characters":[{"folder":""}]}"#,
        ),
        ("POST", "/api/folders", r#"{"name":1}"#),
        (
            "PATCH",
            "/api/folders/Archive",
            r#"{"newName":"Old","force":1}"#,
        ),
    ];
    let not_json = error_now(
        "UNSUPPORTED_MEDIA_TYPE",
        "Unsupported content type: the body must be JSON (application/json)",
    );
    for (method, path, wrong) in bodies {
        let malformed = error_now(
            "MALFORMED_BODY",
            "Invalid JSON body: EOF while parsing an object at line 1 column 1",
        );
        assert_eq!(
            send_json(&app, method, path, "{").await,
            (400, malformed),
            "{method} {path}"
        );
        let (status, body) = send_json(&app, method, path, wrong).await;
        assert_eq!((status, &body["code"]), (400, &json!("MALFORMED_BODY")));
        let message = body["message"].as_str().unwrap();
        assert!(message.starts_with("Invalid JSON body: "), "{message}");
        assert_eq!(
            send(&app, method, path, Some("text/plain"), "{}").await,
            (415, not_json.clone()),
            "{method} {path}"
        );
    }
    assert!(app.archive.received.lock().unwrap().is_empty());
}
