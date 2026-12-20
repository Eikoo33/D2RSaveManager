//! The export of the data by the assembled application, on a temporary data folder: the zip
//! written by the real adapter is read back, and holds the manifest and the files of the data
//! folder as they are on the disk.

use std::fs;
use std::io::{Cursor, Read};
use std::path::Path;
use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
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
use serde_json::Value;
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
        describer: ItemDescriber::game(),
    })
}

/// The answer of `app` to `GET path`: its status, its headers and its body.
async fn get(app: &axum::Router, path: &str) -> axum::response::Response {
    let request = Request::get(path).body(Body::empty()).unwrap();
    app.clone().oneshot(request).await.unwrap()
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

#[tokio::test]
async fn the_zip_of_the_data_holds_the_manifest_and_the_files_of_the_data_folder_as_they_are() {
    let dir = TempDir::new().unwrap();
    let app = application(dir.path());
    let data = dir.path().join("data");
    fs::create_dir_all(data.join("favourites/rotw")).unwrap();
    fs::write(data.join("favourites/rotw/Runes.json"), "{\"version\":1}").unwrap();
    fs::write(data.join("move-buffer-rotw.json"), "{}").unwrap();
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
            "history/scans.json"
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
