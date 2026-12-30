//! The writes of the copy, through the router; the bodies of `PUT /api/backup` also read
//! alone, from the golden files.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::header::CONTENT_TYPE;
use d2r_app::backup::{BackupError, BackupTrigger};
use d2r_app::settings::{BackupUpdate, SettingsError};
use d2r_game_data::language::Language;
use d2r_test_tag::tag;
use serde_json::{Value, json};
use tower::ServiceExt;

use super::BackupUpdateRequest;
use crate::contract::Contract;
use crate::fakes::{BackupCommand, FakeApp, error_at_fake_time, error_now};
use crate::router::router;

/// The update read from the JSON body `body`.
fn update_of(body: &str) -> BackupUpdate {
    serde_json::from_str::<BackupUpdateRequest>(body)
        .expect("a backup update")
        .into()
}

/// The golden exchanges of `method path` in both languages: language, name of the file and
/// exchange.
fn golden_exchanges(method: &str, path: &str) -> Vec<(Language, String, Value)> {
    let golden_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/golden/api");
    let mut exchanges = Vec::new();
    for (language, folder) in [(Language::En, "en"), (Language::Fr, "fr")] {
        for entry in std::fs::read_dir(golden_dir.join(folder)).expect("golden folder") {
            let file = entry.expect("golden file").path();
            let golden: Value =
                serde_json::from_str(&std::fs::read_to_string(&file).expect("golden file"))
                    .expect("golden JSON");
            let request = &golden["request"];
            if request["method"] == method && request["path"] == path {
                let name = file.file_stem().unwrap().to_string_lossy().into_owned();
                exchanges.push((language, name, golden));
            }
        }
    }
    exchanges
}

#[tag(integration)]
#[test]
fn the_backup_updates_of_the_golden_files_are_read() {
    let read: BTreeMap<_, _> = golden_exchanges("PUT", "/api/backup")
        .into_iter()
        .map(|(language, name, golden)| {
            let body = golden["request"]["body"].as_str().expect("a body");
            ((language.key(), name), update_of(body))
        })
        .collect();
    let some = |text: &str| Some(text.to_owned());
    let expected = [
        (
            "backup-dir-cleared",
            BackupUpdate {
                dir: some(""),
                ..BackupUpdate::default()
            },
        ),
        (
            "backup-dir-restored",
            BackupUpdate {
                dir: some("<BACKUP_DIR>"),
                ..BackupUpdate::default()
            },
        ),
        (
            "error-backup-daily-time",
            BackupUpdate {
                daily_time: some("25:00"),
                ..BackupUpdate::default()
            },
        ),
        (
            "error-backup-dir-inside-saves",
            BackupUpdate {
                dir: some("<SAVES_DIR>/copies"),
                ..BackupUpdate::default()
            },
        ),
        (
            "error-backup-enabled-without-dir",
            BackupUpdate {
                enabled: Some(true),
                ..BackupUpdate::default()
            },
        ),
        (
            "error-backup-git-message-multiline",
            BackupUpdate {
                git_message: some("a\nb"),
                ..BackupUpdate::default()
            },
        ),
        (
            "error-backup-interval-out-of-range",
            BackupUpdate {
                game_interval_minutes: Some(2000),
                ..BackupUpdate::default()
            },
        ),
        (
            "error-backup-kept-copies-negative",
            BackupUpdate {
                kept_copies: Some(-1),
                ..BackupUpdate::default()
            },
        ),
        (
            "error-backup-relative-dir",
            BackupUpdate {
                dir: some("copies"),
                ..BackupUpdate::default()
            },
        ),
        (
            "error-backup-settings-changed",
            BackupUpdate {
                on_startup: Some(false),
                settings_version: Some(0),
                ..BackupUpdate::default()
            },
        ),
    ];
    let expected: BTreeMap<_, _> = ["en", "fr"]
        .into_iter()
        .flat_map(|language| {
            expected
                .iter()
                .map(move |(name, update)| ((language, name.to_string()), update.clone()))
        })
        .collect();
    assert_eq!(read, expected);
}

#[tag(unit)]
#[test]
fn every_field_of_a_backup_update_is_read_null_and_unknown_fields_ignored() {
    let body = r#"{"enabled":false,"dir":"D:\\copies","onStartup":true,"gameIntervalMinutes":15,
        "dailyTime":"7:30","git":true,"gitMessage":"{date}","gitSshKey":"C:\\key","keptCopies":3,
        "settingsVersion":4,"other":1}"#;
    assert_eq!(
        update_of(body),
        BackupUpdate {
            enabled: Some(false),
            dir: Some(r"D:\copies".to_owned()),
            on_startup: Some(true),
            game_interval_minutes: Some(15),
            daily_time: Some("7:30".to_owned()),
            git: Some(true),
            git_message: Some("{date}".to_owned()),
            git_ssh_key: Some(r"C:\key".to_owned()),
            kept_copies: Some(3),
            settings_version: Some(4),
        }
    );
    let nulls = r#"{"enabled":null,"dir":null,"onStartup":null,"gameIntervalMinutes":null,
        "dailyTime":null,"git":null,"gitMessage":null,"gitSshKey":null,"keptCopies":null,
        "settingsVersion":null}"#;
    assert_eq!(update_of(nulls), BackupUpdate::default());
}

// ---------------------------------------------------------- POST /api/backup/run

/// The answer of the router on `app` to `method uri` with the body `body` of Content-Type
/// `content_type` (none if absent): HTTP status and body.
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

/// The answer of the router on `app` to `method uri` without body.
async fn call(app: &Arc<FakeApp>, method: &str, uri: &str) -> (u16, Value) {
    send(app, method, uri, None, "").await
}

#[tag(unit)]
#[tokio::test]
async fn a_copy_asked_is_run_now_and_answered_with_the_overview_of_the_copy() {
    let app = Arc::new(FakeApp::new());
    let (status, body) = call(&app, "POST", "/api/backup/run").await;
    assert_eq!(
        *app.backup_commands.received.lock().unwrap(),
        [BackupCommand::Run(BackupTrigger::Manual)]
    );
    assert_eq!((status, body), call(&app, "GET", "/api/backup").await);
}

/// The fake application, its interface in `language` and its copy refused without folder.
fn app_without_backup_folder(language: Language) -> Arc<FakeApp> {
    let mut app = FakeApp::new();
    app.settings.language = language;
    app.backup_commands.run_refusal = Some(BackupError::NoBackupFolder);
    Arc::new(app)
}

#[tag(golden)]
#[tokio::test]
async fn a_copy_without_folder_is_refused_like_the_golden_files() {
    let exchanges = golden_exchanges("POST", "/api/backup/run");
    for (language, name, golden) in &exchanges {
        let app = app_without_backup_folder(*language);
        let (status, answered) = call(&app, "POST", "/api/backup/run").await;
        let response = &golden["response"];
        assert_eq!(
            (Value::from(status), &answered),
            (
                response["status"].clone(),
                &error_at_fake_time(&response["body"])
            ),
            "{name}"
        );
    }
    assert_eq!(exchanges.len(), 2);
}

// ---------------------------------------------------------------- PUT /api/backup

/// The answer of the router on `app` to `PUT /api/backup` with the JSON body `body`.
async fn put_backup(app: &Arc<FakeApp>, body: &str) -> (u16, Value) {
    send(app, "PUT", "/api/backup", Some("application/json"), body).await
}

#[tag(unit)]
#[tokio::test]
async fn a_change_of_the_copy_is_saved_the_daily_copy_rescheduled_then_the_overview_answered() {
    let app = Arc::new(FakeApp::new());
    let answered = put_backup(&app, r#"{"enabled":true,"dir":"D:\\copies"}"#).await;
    assert_eq!(
        *app.backup_commands.received.lock().unwrap(),
        [
            BackupCommand::Update(BackupUpdate {
                enabled: Some(true),
                dir: Some(r"D:\copies".to_owned()),
                ..BackupUpdate::default()
            }),
            BackupCommand::RescheduleDaily,
        ]
    );
    assert_eq!(answered, call(&app, "GET", "/api/backup").await);
}

/// The refusal of the application behind each golden refused change of the copy.
fn refusal_of(golden: &str) -> SettingsError {
    match golden {
        "error-backup-daily-time" => SettingsError::InvalidDailyTime {
            time: "25:00".to_owned(),
        },
        "error-backup-dir-inside-saves" => SettingsError::BackupDirInsideSaves,
        "error-backup-enabled-without-dir" => SettingsError::MissingBackupDir,
        "error-backup-git-message-multiline" => SettingsError::InvalidGitMessage { max: 200 },
        "error-backup-interval-out-of-range" => {
            SettingsError::BackupIntervalOutOfRange { max: 1440 }
        }
        "error-backup-settings-changed" => SettingsError::SettingsChanged {
            sent: 0,
            current: 1,
        },
        "error-backup-kept-copies-negative" => SettingsError::NegativeKeptCopies,
        _ => SettingsError::RelativeBackupDir,
    }
}

#[tag(golden)]
#[tokio::test]
async fn a_refused_change_of_the_copy_is_answered_like_the_golden_files_without_rescheduling() {
    let mut replayed = 0;
    let refused = golden_exchanges("PUT", "/api/backup")
        .into_iter()
        .filter(|(_, name, _)| name.starts_with("error-"));
    for (language, name, golden) in refused {
        let mut app = FakeApp::new();
        app.settings.language = language;
        app.backup_commands.update_refusal = Some(refusal_of(&name));
        let app = Arc::new(app);
        let request = &golden["request"];
        let body = request["body"].as_str().unwrap();
        let (status, answered) = put_backup(&app, body).await;
        let response = &golden["response"];
        assert_eq!(
            (Value::from(status), &answered),
            (
                response["status"].clone(),
                &error_at_fake_time(&response["body"])
            ),
            "{name}"
        );
        assert_eq!(
            *app.backup_commands.received.lock().unwrap(),
            [BackupCommand::Update(update_of(body))],
            "{name}"
        );
        replayed += 1;
    }
    assert_eq!(replayed, 2 * 8);
}

// ---------------------------------------------------------------------- contract

#[tag(integration)]
#[tokio::test]
async fn the_answers_of_the_writes_of_the_copy_respect_the_contract() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/openapi.yaml");
    let contract = Contract::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
    let accepted = Arc::new(FakeApp::new());
    let refused = app_without_backup_folder(Language::En);
    let mut app = FakeApp::new();
    app.backup_commands.update_refusal = Some(SettingsError::MissingBackupDir);
    let update_refused = Arc::new(app);
    let full = r#"{"enabled":true,"dir":"D:\\copies","onStartup":false,"gameIntervalMinutes":0,
        "dailyTime":"","git":true,"gitMessage":"","gitSshKey":null}"#;
    let exchanges = [
        (
            "POST",
            "/api/backup/run",
            None,
            call(&accepted, "POST", "/api/backup/run").await,
        ),
        (
            "POST",
            "/api/backup/run",
            None,
            call(&refused, "POST", "/api/backup/run").await,
        ),
        (
            "PUT",
            "/api/backup",
            Some(full),
            put_backup(&accepted, full).await,
        ),
        (
            "PUT",
            "/api/backup",
            Some("{\"enabled\":true}"),
            put_backup(&update_refused, "{\"enabled\":true}").await,
        ),
        (
            "PUT",
            "/api/backup",
            Some("{"),
            put_backup(&accepted, "{").await,
        ),
        (
            "PUT",
            "/api/backup",
            Some("{}"),
            send(&accepted, "PUT", "/api/backup", None, "{}").await,
        ),
    ];
    for (method, path, body, (status, answered)) in exchanges {
        let exchange = json!({
            "request": { "method": method, "path": path, "params": {}, "body": body },
            "response": { "status": status, "contentType": "application/json", "body": answered },
        });
        let errors = contract.check(&exchange).unwrap();
        assert!(errors.is_empty(), "{method} {path} {status}: {errors:?}");
    }
}

#[tag(unit)]
#[tokio::test]
async fn an_unreadable_or_non_json_change_of_the_copy_is_refused_before_any_command() {
    let app = Arc::new(FakeApp::new());
    let malformed = |message| (400, error_now("MALFORMED_BODY", message));
    assert_eq!(
        put_backup(&app, "{").await,
        malformed("Invalid JSON body: EOF while parsing an object at line 1 column 1")
    );
    assert_eq!(
        put_backup(&app, r#"{"enabled":"true"}"#).await,
        malformed(
            "Invalid JSON body: invalid type: string \"true\", expected a boolean at line 1 column 17"
        )
    );
    assert_eq!(
        send(&app, "PUT", "/api/backup", None, "").await,
        malformed("Missing JSON body")
    );
    for content_type in [None, Some("text/plain")] {
        let message = "Unsupported content type: the body must be JSON (application/json)";
        assert_eq!(
            send(&app, "PUT", "/api/backup", content_type, "{}").await,
            (415, error_now("UNSUPPORTED_MEDIA_TYPE", message))
        );
    }
    assert_eq!(*app.backup_commands.received.lock().unwrap(), []);
}
