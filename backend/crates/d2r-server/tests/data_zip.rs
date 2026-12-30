//! The export and the import of the data by the assembled application, on temporary data
//! folders: the zip written by the real adapter is read back, and holds the manifest and the
//! files of the data folder as they are on the disk; imported into another data folder, its
//! files are written as they are, and the application reads them again at once.

use std::fs;
use std::io::{Cursor, Read};
use std::path::Path;
use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::Method;
use axum::http::Request;
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use d2r_app::game_process::GameProbe;
use d2r_app::testing::folder_opener::FakeFolderOpener;
use d2r_app::testing::trash::FakeTrash;
use d2r_http::ports::ApiState;
use d2r_http::router::router;
use d2r_infra::system_clock::SystemClock;
use d2r_server::config::Config;
use d2r_server::logging::{self, LevelSwitch};
use d2r_server::services::services;
use d2r_test_tag::tag;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;
use tracing_subscriber::fmt::writer::BoxMakeWriter;
use zip::ZipArchive;

/// The game is never running.
struct StoppedGame;

impl GameProbe for StoppedGame {
    fn is_running(&self) -> bool {
        false
    }
}

/// A switch of the level of logs that no test reads.
fn log_levels() -> LevelSwitch {
    let clock = Arc::new(SystemClock::local());
    logging::dispatch(None, BoxMakeWriter::new(std::io::sink), clock, None).1
}

/// The application on an empty saves folder of `dir`, its data folder `dir/data`, nothing
/// scheduled nor copied.
fn application(dir: &Path) -> axum::Router {
    let saves = dir.join("saves");
    fs::create_dir_all(&saves).unwrap();
    let args: Vec<String> = [
        format!(
            "--d2r.settings-file={}",
            dir.join("data").join("settings.json").display()
        ),
        format!("--d2r.saves-dir={}", saves.display()),
        "--d2r.scan.interval-minutes=0".to_owned(),
        "--d2r.scan.live-seconds=0".to_owned(),
        "--d2r.backup.enabled=false".to_owned(),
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
    })
}

/// The answer of `app` to `GET path`: its status, its headers and its body.
async fn get(app: &axum::Router, path: &str) -> axum::response::Response {
    let request = Request::get(path).body(Body::empty()).unwrap();
    app.clone().oneshot(request).await.unwrap()
}

/// The answer of `app` to `method path` with `body` of type `content_type`: its status and its
/// JSON body.
async fn send(
    app: &axum::Router,
    method: Method,
    path: &str,
    content_type: &str,
    body: Vec<u8>,
) -> (u16, Value) {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header(CONTENT_TYPE, content_type)
        .body(Body::from(body))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&body).unwrap())
}

/// The JSON body of the answer of `app` to `GET path`.
async fn read(app: &axum::Router, path: &str) -> Value {
    let response = get(app, path).await;
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&body).unwrap()
}

/// The entries of the zip `bytes`, by name, with their bytes.
fn entries(bytes: Vec<u8>) -> Vec<(String, Vec<u8>)> {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).unwrap();
    (0..zip.len())
        .map(|index| {
            let mut entry = zip.by_index(index).unwrap();
            let mut content = Vec::new();
            entry.read_to_end(&mut content).unwrap();
            (entry.name().unwrap().into_owned(), content)
        })
        .collect()
}

#[tag(integration)]
#[tokio::test]
async fn the_zip_of_the_data_holds_the_manifest_and_the_files_of_the_data_folder_as_they_are() {
    let dir = TempDir::new().unwrap();
    let app = application(dir.path());
    let data = dir.path().join("data");
    fs::create_dir_all(data.join("favourites/rotw")).unwrap();
    fs::write(data.join("favourites/rotw/Runes.json"), "{\"version\":1}").unwrap();
    fs::write(data.join("move-buffer-rotw.json"), "{}").unwrap();
    fs::create_dir_all(data.join("logs")).unwrap();
    fs::create_dir_all(data.join("webview2")).unwrap();
    for file in [
        "logs/d2r-overlay.log",
        "logs/d2r-overlay.1.log",
        "logs/d2r-save-manager.log",
        "d2r-overlay.lock",
        "webview2/Local State",
    ] {
        fs::write(data.join(file), file).unwrap();
    }
    // the scan of the status writes the history of the scans
    assert_eq!(get(&app, "/api/status").await.status(), 200);

    let response = get(&app, "/api/data/export").await;

    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()[CONTENT_TYPE], "application/zip");
    let disposition = response.headers()[CONTENT_DISPOSITION].to_str().unwrap();
    let name = disposition
        .strip_prefix("attachment; filename=\"d2r-save-manager-data-")
        .and_then(|name| name.strip_suffix(".zip\""))
        .unwrap_or_else(|| panic!("{disposition}"));
    assert!(
        name.len() == 15 && name.as_bytes()[8] == b'-',
        "{disposition}"
    );
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let entries = entries(bytes.to_vec());
    let names: Vec<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "manifest.json",
            "favourites/rotw/Runes.json",
            "history/scans.json",
            "logs/d2r-overlay.log",
            "logs/d2r-overlay.1.log",
        ]
    );
    let manifest: Value = serde_json::from_slice(&entries[0].1).unwrap();
    assert_eq!(manifest["format"], "d2r-save-manager-data");
    assert_eq!(manifest["version"], 1);
    assert_eq!(manifest["applicationVersion"], env!("CARGO_PKG_VERSION"));
    assert!(manifest["exportedAt"].is_i64(), "{manifest}");
    for (name, content) in &entries[1..] {
        assert_eq!(content, &fs::read(data.join(name)).unwrap(), "{name}");
    }
}

#[tag(integration)]
#[tokio::test]
async fn an_export_imported_into_another_data_folder_replaces_its_files_and_is_read_again_at_once()
{
    let source = TempDir::new().unwrap();
    let exporting = application(source.path());
    // a save of Reign of the Warlock, softcore: the first scan takes over its collection
    fs::write(
        source.path().join("saves").join("Lydia.d2s"),
        include_bytes!("../../../testdata/saves/Lydia.d2s"),
    )
    .unwrap();
    assert_eq!(get(&exporting, "/api/status").await.status(), 200);
    let json = "application/json";
    let settings = json!({ "muleRegex": "^Ane", "language": "fr" }).to_string();
    let (status, _) = send(
        &exporting,
        Method::PUT,
        "/api/settings",
        json,
        settings.into(),
    )
    .await;
    assert_eq!(status, 200);
    let list = json!({ "name": "Runes" }).to_string();
    let (status, _) = send(
        &exporting,
        Method::POST,
        "/api/favourites",
        json,
        list.into(),
    )
    .await;
    assert_eq!(status, 201);
    let logs = |of: &TempDir| of.path().join("data/logs");
    fs::create_dir_all(logs(&source)).unwrap();
    for file in ["d2r-overlay.log", "d2r-overlay.1.log"] {
        fs::write(logs(&source).join(file), "exported").unwrap();
    }
    let export = get(&exporting, "/api/data/export").await;
    let zip = to_bytes(export.into_body(), usize::MAX)
        .await
        .unwrap()
        .to_vec();

    let target = TempDir::new().unwrap();
    let importing = application(target.path());
    // the overlay of the machine that imports has its own log
    fs::create_dir_all(logs(&target)).unwrap();
    fs::write(logs(&target).join("d2r-overlay.log"), "of this machine").unwrap();
    let before = read(&importing, "/api/settings").await;
    let zip_type = "application/zip";
    let inspect = "/api/data/import/inspect";
    let (status, inspection) = send(&importing, Method::POST, inspect, zip_type, zip.clone()).await;
    assert_eq!(status, 200, "{inspection}");
    assert_eq!(inspection["settings"], true);
    assert_eq!(
        inspection["collections"][0]["current"]["state"],
        "notStarted"
    );
    assert_eq!(inspection["favouriteLists"][0]["name"], "Runes");
    assert_eq!(inspection["favouriteLists"][0]["exists"], false);
    // the data folder exported holds no trophies
    assert_eq!(inspection["trophies"], json!([]));

    let (status, imported) = send(
        &importing,
        Method::POST,
        "/api/data/import",
        zip_type,
        zip.clone(),
    )
    .await;

    assert_eq!(status, 200, "{imported}");
    assert_eq!(
        imported,
        json!({
            "settings": true,
            "collections": 1,
            "favouriteLists": 1,
            "histories": 1,
            "datedCollections": [],
            "trophies": [],
        })
    );
    // the files as they are, but those the scan after the import writes again
    let rescanned = ["collection/rotw.json", "history/scans.json"];
    for (name, content) in &entries(zip)[1..] {
        if !rescanned.contains(&name.as_str()) && !name.starts_with("logs/") {
            let written = fs::read(target.path().join("data").join(name)).unwrap();
            assert_eq!(&written, content, "{name}");
        }
    }
    // the log of the overlay stays the one of this machine
    assert_eq!(
        fs::read_to_string(logs(&target).join("d2r-overlay.log")).unwrap(),
        "of this machine"
    );
    assert!(!logs(&target).join("d2r-overlay.1.log").exists());
    // the collection imported, then completed by the scan after the import
    let collection = read(&importing, "/api/collection").await;
    assert_eq!(collection["state"], "started");
    assert_eq!(
        collection["startedAt"],
        read(&exporting, "/api/collection").await["startedAt"]
    );
    // the history of the scans imported, then the scan after the import
    let exported_scans = read(&exporting, "/api/scans").await;
    let scans = read(&importing, "/api/scans").await;
    assert_eq!(
        scans["total"].as_u64(),
        exported_scans["total"].as_u64().map(|total| total + 1)
    );
    assert_eq!(scans["items"][0]["triggerType"], "CHANGE");
    let after = read(&importing, "/api/settings").await;
    assert_eq!(after["muleRegex"], "^Ane");
    assert_eq!(after["language"], "fr");
    // the folder of the saves configured by the command line comes first
    assert_eq!(after["savesDir"], before["savesDir"]);
    assert_eq!(
        after["settingsVersion"].as_u64(),
        before["settingsVersion"]
            .as_u64()
            .map(|version| version + 1)
    );
    assert_eq!(
        read(&importing, "/api/favourites").await["lists"][0]["name"],
        "Runes"
    );
}
