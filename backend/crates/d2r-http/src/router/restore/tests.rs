//! The routes of the dated backups, answered by the router on a fake application
//! ([`FakeApp`]): what they command, and what they answer.

use std::path::PathBuf;
use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::header::CONTENT_TYPE;
use d2r_app::backup::restore_dto::BackupCopy;
use d2r_app::backup::restore_error::RestoreError;
use d2r_app::save_store::SaveStoreError;
use d2r_app::scan::sheet_choice::SheetChoice;
use d2r_core::language::Language;
use d2r_core::statistics::button_choice::AskedButtons;
use d2r_core::statistics::selected_skill::SkillOptions;
use d2r_core::statistics::shapes::Shape;
use d2r_test_tag::tag;
use serde_json::{Value, json};
use tower::ServiceExt;

use super::super::router;
use super::super::tests::{characters_snapshot, contract};
use crate::fakes::{FakeApp, RestoreCommand, error_now};

/// The answer of the router on `app` to `method uri` with the JSON body `body`, if any: its
/// status and body.
async fn send(app: &Arc<FakeApp>, method: &str, uri: &str, body: Option<&str>) -> (u16, Value) {
    let request = Request::builder().method(method).uri(uri);
    let request = match body {
        Some(body) => request
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_owned())),
        None => request.body(Body::empty()),
    }
    .unwrap();
    let response = router(FakeApp::state(app)).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let content_type = response.headers().get(CONTENT_TYPE).unwrap().clone();
    assert_eq!(content_type, "application/json");
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

async fn get(app: &Arc<FakeApp>, uri: &str) -> (u16, Value) {
    send(app, "GET", uri, None).await
}

/// A fake application, interface and items in `language`, each backup holding the characters
/// of [`characters_snapshot`].
fn app_in(language: Language) -> FakeApp {
    let mut app = FakeApp::new();
    app.settings.language = language;
    app.settings.item_language = language;
    app.restore.backup = characters_snapshot(language);
    app
}

/// `app` refusing its next command with `refusal`.
fn refusing(app: FakeApp, refusal: RestoreError) -> Arc<FakeApp> {
    *app.restore.refusal.lock().unwrap() = Some(refusal);
    Arc::new(app)
}

/// The commands received by `app`.
fn received(app: &FakeApp) -> Vec<RestoreCommand> {
    std::mem::take(&mut *app.restore.received.lock().unwrap())
}

fn day(day: &str) -> String {
    day.to_owned()
}

// ------------------------------------------------------------------ list of the backups

#[tag(unit)]
#[tokio::test]
async fn the_backups_are_listed_as_the_application_gives_them() {
    let mut app = FakeApp::new();
    app.restore.copies = vec![
        BackupCopy {
            day: day("20260102"),
            date: "2026-01-02".to_owned(),
            character_count: 3,
        },
        BackupCopy {
            day: day("20260101-ROTW"),
            date: "2026-01-01".to_owned(),
            character_count: 0,
        },
    ];
    let app = Arc::new(app);
    assert_eq!(
        get(&app, "/api/backup/copies").await,
        (
            200,
            json!([
                {"day": "20260102", "date": "2026-01-02", "characterCount": 3},
                {"day": "20260101-ROTW", "date": "2026-01-01", "characterCount": 0}
            ])
        )
    );
    assert_eq!(received(&app), [RestoreCommand::Copies]);
}

#[tag(unit)]
#[tokio::test]
async fn without_a_folder_of_the_copies_the_backups_are_a_bad_request_in_the_interface_language() {
    // golden `api/en|fr/error-backup-copies-without-dir.json`
    for (language, message) in [
        (Language::En, "No backup folder configured"),
        (Language::Fr, "Aucun dossier de backup n'est configuré"),
    ] {
        let app = refusing(app_in(language), RestoreError::NoBackupFolder);
        assert_eq!(
            get(&app, "/api/backup/copies").await,
            (400, error_now("BAD_REQUEST", message))
        );
    }
}

// ------------------------------------------------------------------ characters of a backup

#[tag(unit)]
#[tokio::test]
async fn the_characters_of_a_backup_are_listed_their_errors_in_the_interface_language() {
    let app = Arc::new(app_in(Language::Fr));
    let (status, body) = get(&app, "/api/backup/copies/20260101-ROTW/characters").await;
    assert_eq!(status, 200);
    let ids: Vec<&str> = body
        .as_array()
        .unwrap()
        .iter()
        .map(|character| character["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["/Bad", "/Lydia", "Archive/Lydia"]);
    assert_eq!(body[0]["error"], "Statistique inconnue : 9");
    assert_eq!(body[2]["archived"], true);
    assert_eq!(
        received(&app),
        [RestoreCommand::Characters {
            day: day("20260101-ROTW")
        }]
    );
}

#[tag(unit)]
#[tokio::test]
async fn the_characters_of_an_unknown_backup_are_not_found() {
    // golden `api/en/error-backup-characters-unknown-day.json`
    let refusal = RestoreError::BackupNotFound {
        day: day("20261316"),
    };
    let app = refusing(app_in(Language::En), refusal);
    assert_eq!(
        get(&app, "/api/backup/copies/20261316/characters").await,
        (404, error_now("NOT_FOUND", "No backup of the day 20261316"))
    );
    assert_eq!(
        received(&app),
        [RestoreCommand::Characters {
            day: day("20261316")
        }]
    );
}

// ------------------------------------------------------------------ character of a backup

#[tag(unit)]
#[tokio::test]
async fn a_character_of_a_backup_is_read_by_folder_name_and_choices_the_top_by_default() {
    let app = Arc::new(app_in(Language::En));
    let (status, body) = get(
        &app,
        "/api/backup/copies/20260101-ROTW/character?folder=Archive&name=Lydia&auras=item:122,item:98\
         &leftSkill1=97&rightSkill1=98&leftSkill2=112&rightSkill2=113&shape=werebear&holyShield=true\
         &mercenarySkill=16&timedSkills=149,138",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["character"]["id"], "Archive/Lydia");
    let (status, body) = get(&app, "/api/backup/copies/20260101-ROTW/character?name=Bad").await;
    assert_eq!(status, 200);
    assert_eq!(body["character"]["id"], "/Bad");
    assert_eq!(body["character"]["error"], "Unknown stat: 9");
    assert_eq!(
        received(&app),
        [
            RestoreCommand::Character {
                day: day("20260101-ROTW"),
                folder: "Archive".to_owned(),
                name: "Lydia".to_owned(),
                choice: SheetChoice {
                    auras: Some("item:122,item:98".to_owned()),
                    buttons: [(97, 98), (112, 113)].map(|(left, right)| AskedButtons {
                        left: Some(left),
                        right: Some(right),
                    }),
                    skills: SkillOptions {
                        shape: Some(Shape::Werebear),
                        holy_shield: true,
                    },
                    mercenary_skill: Some(16),
                    timed_skills: [138, 149].into(),
                },
            },
            RestoreCommand::Character {
                day: day("20260101-ROTW"),
                folder: String::new(),
                name: "Bad".to_owned(),
                choice: SheetChoice::default(),
            },
        ]
    );
}

#[tag(unit)]
#[tokio::test]
async fn an_unknown_shape_is_refused_for_a_character_of_a_backup() {
    let app = Arc::new(app_in(Language::En));
    let route = "/api/backup/copies/20260101-ROTW/character?name=Lydia";
    let (status, body) = get(&app, &format!("{route}&shape=cat")).await;
    assert_eq!((status, &body["code"]), (400, &json!("BAD_REQUEST")));
    assert_eq!(received(&app), []);
}

#[tag(unit)]
#[tokio::test]
async fn a_character_missing_from_a_backup_is_not_found_in_the_interface_language() {
    // goldens `api/en|fr/error-backup-character-unknown.json`
    for (language, message) in [
        (
            Language::En,
            "No save of Nope at this place of the backup of the day 20260101-ROTW",
        ),
        (
            Language::Fr,
            "Aucune sauvegarde de Nope à cet endroit du backup du jour 20260101-ROTW",
        ),
    ] {
        let app = Arc::new(app_in(language));
        assert_eq!(
            get(&app, "/api/backup/copies/20260101-ROTW/character?name=Nope").await,
            (404, error_now("NOT_FOUND", message))
        );
    }
}

#[tag(unit)]
#[tokio::test]
async fn a_character_of_a_backup_without_name_is_refused_naming_the_parameter() {
    let app = Arc::new(app_in(Language::En));
    assert_eq!(
        get(
            &app,
            "/api/backup/copies/20260101-ROTW/character?folder=Archive"
        )
        .await,
        (
            400,
            error_now("MISSING_PARAMETER", "Missing parameter: name")
        )
    );
    assert_eq!(received(&app), []);
}

// ------------------------------------------------------------------ restore

/// `POST /api/backup/copies/{day}/restore` on `app` with the body `body`.
async fn restore(app: &Arc<FakeApp>, day: &str, body: &str) -> (u16, Value) {
    let uri = format!("/api/backup/copies/{day}/restore");
    send(app, "POST", &uri, Some(body)).await
}

#[tag(unit)]
#[tokio::test]
async fn a_character_is_restored_as_the_body_asks_its_result_answered() {
    let app = Arc::new(app_in(Language::En));
    assert_eq!(
        restore(
            &app,
            "20260101-ROTW",
            r#"{"folder":"Archive","name":"Lydia"}"#
        )
        .await,
        (
            200,
            json!({
                "name": "Lydia",
                "folder": "Archive",
                "replaced": true,
                "setAside": r"C:\data\set-aside\20260101\Lydia-000000",
                "files": ["Lydia.d2s"]
            })
        )
    );
    let (status, body) = restore(&app, "20260102", r#"{"name":"Eikar"}"#).await;
    assert_eq!((status, &body["folder"]), (200, &json!("")));
    assert_eq!(
        received(&app),
        [
            RestoreCommand::Restore {
                day: day("20260101-ROTW"),
                folder: Some("Archive".to_owned()),
                name: "Lydia".to_owned(),
            },
            RestoreCommand::Restore {
                day: day("20260102"),
                folder: None,
                name: "Eikar".to_owned(),
            },
        ]
    );
}

#[tag(unit)]
#[tokio::test]
async fn a_restore_without_name_or_with_a_malformed_body_is_refused_before_any_command() {
    let app = Arc::new(app_in(Language::En));
    assert_eq!(
        restore(&app, "20260101-ROTW", r#"{"folder":"Archive"}"#).await,
        (
            400,
            error_now("MISSING_PARAMETER", "Missing parameter: name")
        )
    );
    let (status, body) = restore(&app, "20260101-ROTW", "{").await;
    assert_eq!((status, &body["code"]), (400, &json!("MALFORMED_BODY")));
    assert_eq!(received(&app), []);
}

#[tag(unit)]
#[tokio::test]
async fn a_refused_restore_is_answered_with_the_code_and_status_of_its_error() {
    let unwritable = SaveStoreError::Unwritable {
        path: PathBuf::from(r"C:\saves\Lydia.d2s"),
        reason: "disk full".to_owned(),
    };
    let refusals = [
        (
            RestoreError::GameRunning,
            409,
            "GAME_RUNNING",
            "Diablo II: Resurrected is running. Quit the game before restoring a character \
             (otherwise it may overwrite the files).",
        ),
        (
            RestoreError::SeveralCharacters {
                name: "Lydia".to_owned(),
                folders: vec![String::new(), "Archive".to_owned()],
            },
            409,
            "FILE_EXISTS",
            "Several characters are named Lydia (Active characters, Archive): keep only one \
             before restoring.",
        ),
        (
            RestoreError::NoBackupFolder,
            400,
            "BAD_REQUEST",
            "No backup folder configured",
        ),
        (
            RestoreError::CharacterNotFound {
                name: "Nope".to_owned(),
                day: day("20260101-ROTW"),
            },
            404,
            "NOT_FOUND",
            "No save of Nope at this place of the backup of the day 20260101-ROTW",
        ),
        (
            RestoreError::Store(unwritable),
            500,
            "IO_ERROR",
            r"C:\saves\Lydia.d2s: disk full",
        ),
    ];
    for (refusal, status, code, message) in refusals {
        let app = refusing(app_in(Language::En), refusal);
        assert_eq!(
            restore(&app, "20260101-ROTW", r#"{"name":"Lydia"}"#).await,
            (status, error_now(code, message))
        );
    }
}

// ------------------------------------------------------------------ requests without a body

/// The answer of the router on `app` to `method uri`, without a body: its status, its content
/// type and its body.
async fn without_body(
    app: &Arc<FakeApp>,
    method: &str,
    uri: &str,
) -> (u16, Option<String>, Vec<u8>) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .body(Body::empty())
        .unwrap();
    let response = router(FakeApp::state(app)).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let content_type = response
        .headers()
        .get(CONTENT_TYPE)
        .map(|value| value.to_str().unwrap().to_owned());
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, content_type, bytes.to_vec())
}

// ------------------------------------------------------------------ deletion of a backup

/// `DELETE /api/backup/copies/{day}` on `app`: its status, its Content-Type and its body.
async fn delete(app: &Arc<FakeApp>, day: &str) -> (u16, Option<String>, Vec<u8>) {
    without_body(app, "DELETE", &format!("/api/backup/copies/{day}")).await
}

#[tag(unit)]
#[tokio::test]
async fn a_deleted_backup_is_answered_without_content() {
    let app = Arc::new(app_in(Language::En));
    assert_eq!(delete(&app, "20260101-ROTW").await, (204, None, Vec::new()));
    assert_eq!(
        received(&app),
        [RestoreCommand::Delete {
            day: day("20260101-ROTW")
        }]
    );
}

#[tag(unit)]
#[tokio::test]
async fn a_refused_deletion_is_answered_with_the_code_and_status_of_its_error() {
    let refusals = [
        (
            RestoreError::BackupNotFound {
                day: day("20260101"),
            },
            404,
            "NOT_FOUND",
            "No backup of the day 20260101",
        ),
        (
            RestoreError::BackupRunning,
            409,
            "BACKUP_RUNNING",
            "A backup is running: wait for its end before deleting a backup.",
        ),
        (
            RestoreError::BackupDeletionRunning,
            409,
            "BACKUP_DELETION_RUNNING",
            "A backup deletion is running: wait for its end before deleting a backup.",
        ),
        (
            RestoreError::DataImportRunning,
            409,
            "DATA_IMPORT_RUNNING",
            "An import of the data is running: wait for its end before deleting a backup.",
        ),
        (
            RestoreError::CollectionRestoreRunning,
            409,
            "COLLECTION_RESTORE_RUNNING",
            "A restore of the collection is running: wait for its end before deleting a backup.",
        ),
        (
            RestoreError::NoBackupFolder,
            400,
            "BAD_REQUEST",
            "No backup folder configured",
        ),
        (
            RestoreError::NotTrashed {
                day: day("20260101-ROTW"),
                reason: "access denied".to_owned(),
            },
            500,
            "IO_ERROR",
            "The backup 20260101-ROTW could not be sent to the Recycle Bin: access denied",
        ),
    ];
    for (refusal, status, code, message) in refusals {
        let app = refusing(app_in(Language::En), refusal);
        let (answered, content_type, body) = delete(&app, "20260101").await;
        assert_eq!(
            (answered, content_type.as_deref()),
            (status, Some("application/json"))
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&body).unwrap(),
            error_now(code, message)
        );
    }
}

#[tag(integration)]
#[tokio::test]
async fn the_answers_of_a_deletion_respect_the_contract() {
    let contract = contract();
    let refusals = [
        RestoreError::BackupNotFound {
            day: day("20260101"),
        },
        RestoreError::BackupRunning,
        RestoreError::BackupDeletionRunning,
        RestoreError::DataImportRunning,
        RestoreError::CollectionRestoreRunning,
        RestoreError::NoBackupFolder,
        RestoreError::Store(SaveStoreError::Unlistable {
            folder: PathBuf::from("copies"),
            reason: "access denied".to_owned(),
        }),
    ];
    let accepted = delete(&Arc::new(app_in(Language::En)), "20260101-ROTW").await;
    let mut answers = vec![(accepted.0, Value::Null, None)];
    for refusal in refusals {
        let (status, content_type, body) =
            delete(&refusing(app_in(Language::En), refusal), "20260101").await;
        answers.push((status, serde_json::from_slice(&body).unwrap(), content_type));
    }
    for (status, body, content_type) in answers {
        let exchange = json!({
            "request": {
                "method": "DELETE", "path": "/api/backup/copies/20260101", "params": {}, "body": null
            },
            "response": { "status": status, "contentType": content_type, "body": body },
        });
        let errors = contract.check(&exchange).unwrap();
        assert!(errors.is_empty(), "{status}: {errors:?}");
    }
}

// ------------------------------------------------------------------ folders opened

/// The answer of the router on `app` to `POST uri`, without a body: its status, its content
/// type and its body as text.
async fn open(app: &Arc<FakeApp>, uri: &str) -> (u16, Option<String>, String) {
    let (status, content_type, bytes) = without_body(app, "POST", uri).await;
    (status, content_type, String::from_utf8(bytes).unwrap())
}

#[tag(unit)]
#[tokio::test]
async fn the_folder_of_the_copies_and_a_backup_are_opened_without_an_answer_body() {
    let app = Arc::new(FakeApp::new());
    let opened = (204, None, String::new());
    assert_eq!(open(&app, "/api/backup/open-folder").await, opened);
    assert_eq!(
        open(&app, "/api/backup/copies/20260101-ROTW/open-folder").await,
        opened
    );
    assert_eq!(
        received(&app),
        [
            RestoreCommand::OpenFolder,
            RestoreCommand::OpenCopyFolder {
                day: day("20260101-ROTW")
            }
        ]
    );
}

#[tag(unit)]
#[tokio::test]
async fn a_folder_that_cannot_be_opened_is_answered_with_the_code_and_status_of_its_error() {
    let refusals = [
        (
            "/api/backup/open-folder",
            RestoreError::NoBackupFolder,
            400,
            "BAD_REQUEST",
            "No backup folder configured",
        ),
        (
            "/api/backup/open-folder",
            RestoreError::BackupDirNotFound {
                dir: PathBuf::from(r"D:\copies"),
            },
            404,
            "NOT_FOUND",
            r"Backup folder not found: D:\copies",
        ),
        (
            "/api/backup/copies/20260101-EXPANSION/open-folder",
            RestoreError::BackupNotFound {
                day: day("20260101-EXPANSION"),
            },
            404,
            "NOT_FOUND",
            "No backup of the day 20260101-EXPANSION",
        ),
    ];
    for (uri, refusal, status, code, message) in refusals {
        let app = refusing(app_in(Language::En), refusal);
        let (answered, content_type, body) = open(&app, uri).await;
        let body: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(
            (answered, content_type.as_deref(), body),
            (status, Some("application/json"), error_now(code, message)),
            "{uri}"
        );
    }
}
