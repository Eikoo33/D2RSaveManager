//! The export and the import of the data, answered by the router on a fake application
//! ([`FakeApp`]): the zip with its headers, the zip received by the import with its own limit
//! of size, and the refusals.

use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::header::{ACCEPT, CONTENT_DISPOSITION, CONTENT_TYPE};
use d2r_app::collection::collection_dto::{CollectionState, DatedOutcome};
use d2r_app::collection::dated_restore::DatedChoice;
use d2r_app::data::data_dto::{
    CurrentCollection, DataImportInspection, DataImportResult, DatedImported, HistoryKind,
    ImportedCollection, ImportedDatedCollection, ImportedFavouriteList, ImportedHistory,
    ImportedTrophies, TrophiesImported,
};
use d2r_app::data::data_folder::UnreadableDataFile;
use d2r_app::data::data_import::DataImportError;
use d2r_app::time::timestamp::Timestamp;
use d2r_core::game_mode::GameMode;
use d2r_game_data::game_kind::GameKind;
use d2r_test_tag::tag;
use serde_json::{Value, json};
use tower::ServiceExt;

use super::super::router;
use super::super::tests::contract;
use crate::fakes::{FakeApp, error_now};

/// An answer of the router: status, Content-Type, Content-Disposition and the bytes of its
/// body.
struct Answer {
    status: u16,
    content_type: Option<String>,
    disposition: Option<String>,
    body: Vec<u8>,
}

/// The answer of the router on `app` to `GET /api/data/export`.
async fn export(app: FakeApp) -> Answer {
    let request = Request::builder()
        .uri("/api/data/export")
        .body(Body::empty())
        .unwrap();
    let app = Arc::new(app);
    let response = router(FakeApp::state(&app)).oneshot(request).await.unwrap();
    let header = |name| {
        response
            .headers()
            .get(name)
            .map(|value: &axum::http::HeaderValue| value.to_str().unwrap().to_owned())
    };
    let (content_type, disposition) = (header(CONTENT_TYPE), header(CONTENT_DISPOSITION));
    let status = response.status().as_u16();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    Answer {
        status,
        content_type,
        disposition,
        body: body.to_vec(),
    }
}

/// An application whose export fails on a file that cannot be read.
fn failing() -> FakeApp {
    let mut app = FakeApp::new();
    app.data.export = Err(UnreadableDataFile {
        path: "history/scans.json".to_owned(),
        reason: "access denied".to_owned(),
    });
    app
}

#[tag(unit)]
#[tokio::test]
async fn the_zip_of_the_data_is_sent_as_an_attachment_named_by_the_export() {
    let answer = export(FakeApp::new()).await;
    assert_eq!(answer.status, 200);
    assert_eq!(answer.content_type.as_deref(), Some("application/zip"));
    assert_eq!(
        answer.disposition.as_deref(),
        Some("attachment; filename=\"d2r-save-manager-data-20260101-000000.zip\"")
    );
    assert_eq!(answer.body, b"zip");
}

#[tag(unit)]
#[tokio::test]
async fn a_file_that_cannot_be_read_fails_the_export_with_its_path() {
    let answer = export(failing()).await;
    assert_eq!(answer.status, 500);
    assert_eq!(
        serde_json::from_slice::<Value>(&answer.body).unwrap(),
        error_now(
            "DATA_EXPORT_FAILED",
            "The data could not be exported: the file history/scans.json could not be read."
        )
    );
}

#[tag(integration)]
#[tokio::test]
async fn the_answers_respect_the_contract() {
    let contract = contract();
    for app in [FakeApp::new(), failing()] {
        let answer = export(app).await;
        // a file is checked as text: the contract describes it as a string of bytes
        let body = match answer.content_type.as_deref() {
            Some("application/json") => serde_json::from_slice(&answer.body).unwrap(),
            _ => Value::from(String::from_utf8(answer.body).unwrap()),
        };
        let exchange = json!({
            "request": { "method": "GET", "path": "/api/data/export", "params": {}, "body": null },
            "response": {
                "status": answer.status,
                "contentType": answer.content_type,
                "body": body,
            },
        });
        let errors = contract.check(&exchange).unwrap();
        assert!(errors.is_empty(), "{}: {errors:?}", answer.status);
    }
}

/// An answer of the router to an import: status, Content-Type, Accept and its JSON body.
struct Imported {
    status: u16,
    content_type: Option<String>,
    accept: Option<String>,
    body: Value,
}

/// The answer of the router on `app` to `POST path` with `body`, of type `content_type`.
async fn post(
    app: &Arc<FakeApp>,
    path: &str,
    content_type: Option<&str>,
    body: Vec<u8>,
) -> Imported {
    let mut request = Request::builder().method("POST").uri(path);
    if let Some(content_type) = content_type {
        request = request.header(CONTENT_TYPE, content_type);
    }
    let request = request.body(Body::from(body)).unwrap();
    let response = router(FakeApp::state(app)).oneshot(request).await.unwrap();
    let header = |name| {
        response
            .headers()
            .get(name)
            .map(|value: &axum::http::HeaderValue| value.to_str().unwrap().to_owned())
    };
    let (content_type, accept) = (header(CONTENT_TYPE), header(ACCEPT));
    let status = response.status().as_u16();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    Imported {
        status,
        content_type,
        accept,
        body: serde_json::from_slice(&body).unwrap(),
    }
}

const INSPECT: &str = "/api/data/import/inspect";
const IMPORT: &str = "/api/data/import";

/// A zip of `size` bytes, as the router passes it on.
fn zip_of(size: usize) -> Vec<u8> {
    let mut zip = b"PK\x03\x04".to_vec();
    zip.resize(size, b'z');
    zip
}

/// An application whose inspection finds a collection, a list and a history.
fn inspecting() -> FakeApp {
    let mut app = FakeApp::new();
    app.data.inspection = Ok(DataImportInspection {
        exported_at: Timestamp::from_millis(1_797_757_507_000),
        application_version: "1.6.0".to_owned(),
        settings: true,
        collections: vec![ImportedCollection {
            mode: GameMode::new(GameKind::Warlock, true),
            started_at: Timestamp::from_millis(1_767_225_600_000),
            found: 12,
            current: CurrentCollection {
                state: CollectionState::Started,
                started_at: Some(Timestamp::from_millis(1_767_225_660_000)),
                found: Some(3),
            },
        }],
        favourite_lists: vec![ImportedFavouriteList {
            mode: GameMode::new(GameKind::Expansion, false),
            name: "Runes".to_owned(),
            exists: true,
        }],
        histories: vec![ImportedHistory {
            history: HistoryKind::Backups,
            exists: false,
        }],
        dated_collections: vec![
            ImportedDatedCollection {
                mode: GameMode::new(GameKind::Warlock, false),
                started_at: Some(Timestamp::from_millis(1_767_225_600_000)),
                current_started_at: Some(Timestamp::from_millis(1_767_225_660_000)),
                current_unreadable: false,
                already_trophy: false,
                current_won_as_trophy: false,
                choice_required: true,
            },
            ImportedDatedCollection {
                mode: GameMode::new(GameKind::Expansion, false),
                started_at: None,
                current_started_at: Some(Timestamp::from_millis(1_767_225_720_000)),
                current_unreadable: false,
                already_trophy: false,
                current_won_as_trophy: true,
                choice_required: false,
            },
        ],
        trophies: vec![ImportedTrophies {
            mode: GameMode::new(GameKind::Expansion, false),
            trophies: 3,
            trophies_added: 2,
        }],
    });
    app.data.import = Ok(DataImportResult {
        settings: true,
        collections: 1,
        favourite_lists: 2,
        histories: 1,
        dated_collections: vec![DatedImported {
            mode: GameMode::new(GameKind::Warlock, false),
            dated: DatedOutcome::Restored,
            set_aside: Some(
                "C:\\data\\set-aside\\20261210\\dated-collection-ROTW-003000.json".to_owned(),
            ),
            won_as_trophy: true,
        }],
        trophies: vec![TrophiesImported {
            mode: GameMode::new(GameKind::Expansion, false),
            trophies_added: 2,
        }],
    });
    app
}

#[tag(unit)]
#[tokio::test]
async fn the_zip_of_an_inspection_is_passed_on_and_its_answer_served() {
    let app = Arc::new(inspecting());
    // larger than the 2 MB of the other bodies
    let zip = zip_of(3 * 1024 * 1024);
    let answer = post(&app, INSPECT, Some("application/zip"), zip.clone()).await;
    assert_eq!(
        (answer.status, answer.content_type.as_deref()),
        (200, Some("application/json"))
    );
    assert_eq!(
        answer.body,
        json!({
            "exportedAt": 1_797_757_507_000_i64,
            "applicationVersion": "1.6.0",
            "settings": true,
            "collections": [{
                "mode": { "gameKind": "rotw", "hardcore": true },
                "startedAt": 1_767_225_600_000_i64,
                "found": 12,
                "current": { "state": "started", "startedAt": 1_767_225_660_000_i64, "found": 3 },
            }],
            "favouriteLists": [{
                "mode": { "gameKind": "expansion", "hardcore": false },
                "name": "Runes",
                "exists": true,
            }],
            "histories": [{ "history": "backups", "exists": false }],
            "datedCollections": [{
                "mode": { "gameKind": "rotw", "hardcore": false },
                "startedAt": 1_767_225_600_000_i64,
                "currentStartedAt": 1_767_225_660_000_i64,
                "currentUnreadable": false,
                "alreadyTrophy": false,
                "currentWonAsTrophy": false,
                "choiceRequired": true,
            }, {
                "mode": { "gameKind": "expansion", "hardcore": false },
                "startedAt": null,
                "currentStartedAt": 1_767_225_720_000_i64,
                "currentUnreadable": false,
                "alreadyTrophy": false,
                "currentWonAsTrophy": true,
                "choiceRequired": false,
            }],
            "trophies": [{
                "mode": { "gameKind": "expansion", "hardcore": false },
                "trophies": 3,
                "trophiesAdded": 2,
            }],
        })
    );
    assert_eq!(*app.data.received.lock().unwrap(), [zip]);
}

#[tag(unit)]
#[tokio::test]
async fn the_zip_of_an_import_is_passed_on_and_what_it_replaced_served() {
    let app = Arc::new(inspecting());
    let answer = post(&app, IMPORT, Some("application/zip"), zip_of(10)).await;
    assert_eq!(answer.status, 200);
    assert_eq!(
        answer.body,
        json!({
            "settings": true,
            "collections": 1,
            "favouriteLists": 2,
            "histories": 1,
            "datedCollections": [{
                "mode": { "gameKind": "rotw", "hardcore": false },
                "dated": "restored",
                "setAside": "C:\\data\\set-aside\\20261210\\dated-collection-ROTW-003000.json",
                "wonAsTrophy": true,
            }],
            "trophies": [{
                "mode": { "gameKind": "expansion", "hardcore": false },
                "trophiesAdded": 2,
            }],
        })
    );
    assert_eq!(*app.data.received.lock().unwrap(), [zip_of(10)]);
}

#[tag(unit)]
#[tokio::test]
async fn the_choice_of_the_dated_collection_is_passed_on_to_the_import() {
    let app = Arc::new(FakeApp::new());
    for query in ["", "?dated=", "?dated=keep", "?dated=replace"] {
        let path = format!("{IMPORT}{query}");
        let answer = post(&app, &path, Some("application/zip"), zip_of(4)).await;
        assert_eq!(answer.status, 200, "{path}");
    }
    assert_eq!(
        *app.data.choices.lock().unwrap(),
        [
            None,
            None,
            Some(DatedChoice::Keep),
            Some(DatedChoice::Replace)
        ]
    );
}

#[tag(unit)]
#[tokio::test]
async fn an_unknown_choice_of_the_dated_collection_refuses_the_import_alone() {
    let app = Arc::new(FakeApp::new());
    let path = format!("{IMPORT}?dated=both");
    let refused = post(&app, &path, Some("application/zip"), zip_of(4)).await;
    assert_eq!(refused.status, 400);
    assert_eq!(
        refused.body,
        error_now(
            "BAD_REQUEST",
            "Invalid value of dated: 'both' (keep or replace expected)"
        )
    );
    assert!(app.data.received.lock().unwrap().is_empty());
    // the inspection ignores it
    let path = format!("{INSPECT}?dated=both");
    let inspected = post(&app, &path, Some("application/zip"), zip_of(4)).await;
    assert_eq!(inspected.status, 200);
}

/// An application whose inspection and import are refused by `error`.
fn refusing(error: &DataImportError) -> Arc<FakeApp> {
    let mut app = FakeApp::new();
    app.data.inspection = Err(error.clone());
    app.data.import = Err(error.clone());
    Arc::new(app)
}

#[tag(unit)]
#[tokio::test]
async fn each_refusal_of_an_import_is_answered_with_its_code() {
    for (error, status, code) in [
        (
            DataImportError::NotAnExport {
                reason: "invalid Zip archive".to_owned(),
            },
            400,
            "DATA_IMPORT_NOT_AN_EXPORT",
        ),
        (
            DataImportError::UnreadableFile {
                path: "settings.json".to_owned(),
                reason: "not a JSON object".to_owned(),
            },
            400,
            "DATA_IMPORT_UNREADABLE_FILE",
        ),
        (
            DataImportError::WriteFailed {
                path: "settings.json".to_owned(),
                reason: "disk full".to_owned(),
                written: Vec::new(),
                deleted_dated: vec![],
            },
            500,
            "DATA_IMPORT_WRITE_FAILED",
        ),
        (DataImportError::ImportRunning, 409, "DATA_IMPORT_RUNNING"),
        (DataImportError::BackupRunning, 409, "BACKUP_RUNNING"),
        (
            DataImportError::BackupDeletionRunning,
            409,
            "BACKUP_DELETION_RUNNING",
        ),
        (
            DataImportError::CollectionRestoreRunning,
            409,
            "COLLECTION_RESTORE_RUNNING",
        ),
    ] {
        let app = refusing(&error);
        for path in [INSPECT, IMPORT] {
            let answer = post(&app, path, Some("application/zip"), zip_of(4)).await;
            assert_eq!(
                (answer.status, &answer.body["code"]),
                (status, &json!(code)),
                "{path}"
            );
        }
    }
    let answer = post(
        &refusing(&DataImportError::ImportRunning),
        IMPORT,
        Some("application/zip"),
        zip_of(4),
    )
    .await;
    assert_eq!(
        answer.body,
        error_now(
            "DATA_IMPORT_RUNNING",
            "An import of the data is already running."
        )
    );
}

#[tag(unit)]
#[tokio::test]
async fn a_body_that_is_missing_not_a_zip_or_too_large_is_refused_before_the_application() {
    let app = Arc::new(FakeApp::new());
    for path in [INSPECT, IMPORT] {
        for content_type in [None, Some("application/zip")] {
            let missing = post(&app, path, content_type, Vec::new()).await;
            assert_eq!(missing.status, 400);
            assert_eq!(
                missing.body,
                error_now("MALFORMED_BODY", "Missing zip body")
            );
        }
        for content_type in [None, Some("application/json"), Some("application/zipx")] {
            let not_a_zip = post(&app, path, content_type, b"{}".to_vec()).await;
            assert_eq!(not_a_zip.status, 415, "{content_type:?}");
            assert_eq!(not_a_zip.accept.as_deref(), Some("application/zip"));
            assert_eq!(
                not_a_zip.body,
                error_now(
                    "UNSUPPORTED_MEDIA_TYPE",
                    "Unsupported content type: the body must be a zip (application/zip)"
                )
            );
        }
        let large = post(
            &app,
            path,
            Some("application/zip"),
            zip_of(64 * 1024 * 1024 + 1),
        )
        .await;
        assert_eq!(large.status, 413);
        assert_eq!(
            large.body,
            error_now("PAYLOAD_TOO_LARGE", "Request body too large (limit: 64 MB)")
        );
    }
    // the type is read whatever its case and parameters
    let typed = post(&app, IMPORT, Some("Application/ZIP; x=1"), zip_of(4)).await;
    assert_eq!(typed.status, 200);
    assert_eq!(app.data.received.lock().unwrap().len(), 1);
}

#[tag(integration)]
#[tokio::test]
async fn the_answers_of_the_import_respect_the_contract() {
    let contract = contract();
    let refused = refusing(&DataImportError::NotAnExport {
        reason: "invalid Zip archive".to_owned(),
    });
    for app in [Arc::new(inspecting()), refused] {
        for path in [INSPECT, IMPORT] {
            let answer = post(&app, path, Some("application/zip"), zip_of(4)).await;
            let exchange = json!({
                "request": { "method": "POST", "path": path, "params": {}, "body": null },
                "response": {
                    "status": answer.status,
                    "contentType": answer.content_type,
                    "body": answer.body,
                },
            });
            let errors = contract.check(&exchange).unwrap();
            // the zip sent is not JSON: the contract sees a request without its body
            let errors: Vec<_> = errors
                .into_iter()
                .filter(|error| !error.contains("required request body missing"))
                .collect();
            assert!(errors.is_empty(), "{path} {}: {errors:?}", answer.status);
        }
    }
    // the refusals of the import while something else runs
    for error in [
        DataImportError::ImportRunning,
        DataImportError::BackupRunning,
        DataImportError::BackupDeletionRunning,
        DataImportError::CollectionRestoreRunning,
    ] {
        let answer = post(
            &refusing(&error),
            IMPORT,
            Some("application/zip"),
            zip_of(4),
        )
        .await;
        let exchange = json!({
            "request": { "method": "POST", "path": IMPORT, "params": {}, "body": null },
            "response": {
                "status": answer.status,
                "contentType": answer.content_type,
                "body": answer.body,
            },
        });
        let errors: Vec<_> = contract
            .check(&exchange)
            .unwrap()
            .into_iter()
            .filter(|error| !error.contains("required request body missing"))
            .collect();
        assert!(errors.is_empty(), "{error:?}: {errors:?}");
    }
}

#[tag(integration)]
#[tokio::test]
async fn the_choice_of_the_dated_collection_respects_the_contract() {
    let contract = contract();
    let choice_required = refusing(&DataImportError::DatedChoiceRequired {
        modes: vec![GameMode::new(GameKind::Warlock, false)],
    });
    let cases = [
        (Arc::new(FakeApp::new()), "keep"),
        (Arc::new(FakeApp::new()), "both"),
        (choice_required, ""),
    ];
    for (app, dated) in cases {
        let path = format!("{IMPORT}?dated={dated}");
        let answer = post(&app, &path, Some("application/zip"), zip_of(4)).await;
        let exchange = json!({
            "request": {
                "method": "POST",
                "path": IMPORT,
                "params": { "dated": dated },
                "body": null,
            },
            "response": {
                "status": answer.status,
                "contentType": answer.content_type,
                "body": answer.body,
            },
        });
        let errors: Vec<_> = contract
            .check(&exchange)
            .unwrap()
            .into_iter()
            .filter(|error| !error.contains("required request body missing"))
            .collect();
        assert!(errors.is_empty(), "{dated} {}: {errors:?}", answer.status);
    }
}
