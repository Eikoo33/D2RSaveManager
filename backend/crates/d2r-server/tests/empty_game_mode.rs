//! A game mode chosen without any save of it, end to end through the HTTP routes of the
//! assembled application: the mode chosen is shown, empty, and every route that lists saves
//! answers without error (`RG-MOD-03`).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::header::CONTENT_TYPE;
use d2r_app::backup::game_process::GameProbe;
use d2r_app::testing::folder_opener::FakeFolderOpener;
use d2r_app::testing::trash::FakeTrash;
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_http::ports::ApiState;
use d2r_http::router::router;
use d2r_infra::system_clock::SystemClock;
use d2r_server::config::Config;
use d2r_server::logging::{self, LevelSwitch};
use d2r_server::services::services;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;
use tracing_subscriber::fmt::writer::BoxMakeWriter;

/// The only character of the saves, of Reign of the Warlock, softcore.
const CHARACTER: &str = "Lydia.d2s";
/// The only shared stash of the saves, of Reign of the Warlock, softcore.
const STASH: &str = "ModernSharedStashSoftCoreV2.d2i";
/// A backup of Reign of the Warlock, softcore.
const BACKUP: &str = "20261216-ROTW";

/// The game is never running.
struct StoppedGame;

impl GameProbe for StoppedGame {
    fn is_running(&self) -> bool {
        false
    }
}

/// `backend/testdata/saves/<name>`.
fn reference_save(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/saves")
        .join(name)
}

/// Saves of Reign of the Warlock, softcore, only, in `saves`, and one backup of them in
/// `copies`.
fn copy_saves(saves: &Path, copies: &Path) {
    let backup = copies.join(BACKUP);
    for folder in [saves, &backup] {
        fs::create_dir_all(folder).unwrap();
        for name in [CHARACTER, STASH] {
            fs::copy(reference_save(name), folder.join(name)).unwrap();
        }
    }
}

/// The application on the saves `saves` and the copies folder `copies`, its data in `dir`,
/// nothing scheduled nor copied automatically, no git.
fn application(dir: &Path, saves: &Path, copies: &Path) -> axum::Router {
    let args: Vec<String> = [
        format!(
            "--d2r.settings-file={}",
            dir.join("data").join("settings.json").display()
        ),
        format!("--d2r.saves-dir={}", saves.display()),
        "--d2r.language=en".to_owned(),
        "--d2r.item-language=en".to_owned(),
        "--d2r.scan.interval-minutes=0".to_owned(),
        "--d2r.scan.live-seconds=0".to_owned(),
        "--d2r.backup.enabled=false".to_owned(),
        "--d2r.backup.on-startup=false".to_owned(),
        "--d2r.backup.git=false".to_owned(),
        format!("--d2r.backup.dir={}", copies.display()),
        "--d2r.git=".to_owned(),
    ]
    .into();
    let config = Config::read(&args, &|_| None, dir.join("home")).unwrap();
    router(ApiState {
        app: Arc::new(services(
            &config,
            Arc::new(StoppedGame),
            log_levels(),
            Arc::new(FakeFolderOpener::default()),
            Arc::new(FakeTrash::default()),
        )),
        describer: ItemDescriber::game(),
    })
}

/// Where the level of the logs goes: nowhere.
fn log_levels() -> LevelSwitch {
    let clock = Arc::new(SystemClock::local());
    logging::dispatch(None, BoxMakeWriter::new(std::io::sink), clock, None).1
}

/// The status and the JSON body of the answer of `app` to `method uri`, with the JSON body
/// `body` if any.
async fn call(app: &axum::Router, method: &str, uri: &str, body: Option<Value>) -> (u16, Value) {
    let request = Request::builder().method(method).uri(uri);
    let request = match body {
        Some(body) => request
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string())),
        None => request.body(Body::empty()),
    }
    .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

/// The answer of `app` to `GET uri`, which must succeed.
async fn get(app: &axum::Router, uri: &str) -> Value {
    let (status, body) = call(app, "GET", uri, None).await;
    assert_eq!(status, 200, "GET {uri}: {body}");
    body
}

/// The mode `{ gameKind, hardcore }` of the JSON of the API.
fn mode(game_kind: &str, hardcore: bool) -> Value {
    json!({ "gameKind": game_kind, "hardcore": hardcore })
}

#[tokio::test]
async fn a_mode_chosen_without_saves_is_shown_empty_and_kept_at_the_next_start() {
    let dir = TempDir::new().unwrap();
    let saves = dir.path().join("saves");
    let copies = dir.path().join("copies");
    copy_saves(&saves, &copies);
    let app = application(dir.path(), &saves, &copies);
    let softcore = mode("rotw", false);
    assert_eq!(get(&app, "/api/status").await["gameMode"], softcore);
    assert_eq!(
        get(&app, "/api/backup/copies")
            .await
            .as_array()
            .unwrap()
            .len(),
        1
    );

    // the mode chosen, then locked
    for change in [
        json!({ "hardcore": true }),
        json!({ "gameModeLocked": true }),
    ] {
        let (status, body) = call(&app, "PUT", "/api/settings", Some(change)).await;
        assert_eq!(status, 200, "{body}");
    }

    for app in [&app, &application(dir.path(), &saves, &copies)] {
        let status = get(app, "/api/status").await;
        assert_eq!(status["gameMode"], mode("rotw", true));
        assert_eq!(status["gameModes"], json!([softcore]));
        for uri in ["/api/characters", "/api/stashes", "/api/backup/copies"] {
            assert_eq!(get(app, uri).await, json!([]), "{uri}");
        }
        assert_eq!(get(app, "/api/buffer").await["entries"], json!([]));
        assert_eq!(get(app, "/api/items?q=").await["total"], 0);
        assert_eq!(get(app, "/api/favourites").await["lists"], json!([]));
        assert_eq!(
            get(app, "/api/collection").await["gameMode"],
            mode("rotw", true)
        );
        let (status, body) = call(
            app,
            "GET",
            &format!("/api/backup/copies/{BACKUP}/characters"),
            None,
        )
        .await;
        assert_eq!((status, &body["code"]), (404, &json!("NOT_FOUND")));
    }
}
