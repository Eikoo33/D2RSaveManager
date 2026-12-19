//! The export of the inventory by the assembled application, on a copy of the reference saves:
//! the zip of CSV files and the `.xlsx` written by the real writers are read back, and hold
//! the sheets of the JSON export.

use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use d2r_app::backup::game_process::GameProbe;
use d2r_app::testing::folder_opener::FakeFolderOpener;
use d2r_app::testing::trash::FakeTrash;
use d2r_app::time::clock::Clock;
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

/// `backend/testdata/saves`.
fn reference_saves() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/saves")
}

/// The application on a copy of the reference saves in `dir`, interface and items in
/// `language`, nothing scheduled nor copied.
fn application(dir: &Path, language: &str) -> axum::Router {
    let saves = dir.join("saves");
    fs::create_dir_all(&saves).unwrap();
    for entry in fs::read_dir(reference_saves()).unwrap() {
        let source = entry.unwrap().path();
        fs::copy(&source, saves.join(source.file_name().unwrap())).unwrap();
    }
    let args: Vec<String> = [
        format!(
            "--d2r.settings-file={}",
            dir.join("data").join("settings.json").display()
        ),
        format!("--d2r.saves-dir={}", saves.display()),
        format!("--d2r.language={language}"),
        format!("--d2r.item-language={language}"),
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

/// A file served by the export: its Content-Type, its Content-Disposition and its bytes.
struct Download {
    content_type: String,
    disposition: String,
    bytes: Vec<u8>,
}

/// The export of `format` served by `app`.
async fn export(app: &axum::Router, format: &str) -> Download {
    let request = Request::get(format!("/api/items/export?format={format}"))
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status().as_u16(), 200, "{format}");
    let header = |name| response.headers()[name].to_str().unwrap().to_owned();
    let (content_type, disposition) = (header(CONTENT_TYPE), header(CONTENT_DISPOSITION));
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    Download {
        content_type,
        disposition,
        bytes: bytes.to_vec(),
    }
}

/// The local day of the clock of the system.
fn today() -> String {
    let clock = SystemClock::local();
    let date = clock.local_date_time(clock.now());
    format!("{:04}-{:02}-{:02}", date.year, date.month, date.day)
}

/// The export of `format` served by `app`, and the local days before and after it: the file is
/// dated of one of them (the second one if the request ran over midnight).
async fn dated_export(app: &axum::Router, format: &str) -> (Download, [String; 2]) {
    let before = today();
    let download = export(app, format).await;
    (download, [before, today()])
}

/// Whether `disposition` is the attachment `<base>-<day>.<extension>`, for one of `days`.
fn is_attachment_of(disposition: &str, base: &str, days: &[String; 2], extension: &str) -> bool {
    days.iter()
        .any(|day| disposition == format!("attachment; filename=\"{base}-{day}.{extension}\""))
}

/// The names of the files of the zip `bytes`, in order.
fn names_in_zip(bytes: &[u8]) -> Vec<String> {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).unwrap();
    (0..zip.len())
        .map(|index| zip.by_index(index).unwrap().name().unwrap().to_string())
        .collect()
}

/// The text of the file `name` of the zip `bytes`.
fn text_in_zip(bytes: &[u8], name: &str) -> String {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut text = String::new();
    zip.by_name(name)
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    text
}

#[tokio::test]
async fn the_csv_and_excel_exports_hold_the_sheets_of_the_json_export() {
    let dir = TempDir::new().unwrap();
    let app = application(dir.path(), "en");

    let json = export(&app, "json").await;
    assert_eq!(json.content_type, "application/json");
    let sheets: Value = serde_json::from_slice(&json.bytes).unwrap();
    let sheets = sheets.as_array().unwrap();
    let labels: Vec<&str> = sheets
        .iter()
        .map(|sheet| sheet["label"].as_str().unwrap())
        .collect();
    assert_eq!(
        labels,
        [
            "Uniques",
            "Sets",
            "Runewords",
            "Rares",
            "Crafted",
            "Magic",
            "Normal",
            "Charms",
            "Runes, gems and materials",
        ]
    );

    let (csv, days) = dated_export(&app, "csv").await;
    assert_eq!(csv.content_type, "application/zip");
    assert!(
        is_attachment_of(&csv.disposition, "d2r-inventory", &days, "zip"),
        "{}",
        csv.disposition
    );
    let files: Vec<String> = labels.iter().map(|label| format!("{label}.csv")).collect();
    assert_eq!(names_in_zip(&csv.bytes), files);
    for (sheet, file) in sheets.iter().zip(&files) {
        let text = text_in_zip(&csv.bytes, file);
        assert!(
            text.starts_with("\u{FEFF}Name,Quality,Base type,Category,Owner,"),
            "{file}"
        );
        // the headers, then one line per item (a cell may hold no line break)
        let items = sheet["items"].as_array().unwrap().len();
        assert_eq!(text.matches("\r\n").count(), 1 + items, "{file}");
    }

    let (xlsx, days) = dated_export(&app, "xlsx").await;
    assert_eq!(
        xlsx.content_type,
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
    );
    assert!(
        is_attachment_of(&xlsx.disposition, "d2r-inventory", &days, "xlsx"),
        "{}",
        xlsx.disposition
    );
    let workbook = text_in_zip(&xlsx.bytes, "xl/workbook.xml");
    let tabs: Vec<&str> = workbook
        .split("<sheet name=\"")
        .skip(1)
        .map(|rest| rest.split('"').next().unwrap())
        .collect();
    assert_eq!(tabs, labels);
}

#[tokio::test]
async fn the_file_is_named_in_the_interface_language() {
    let dir = TempDir::new().unwrap();
    let app = application(dir.path(), "fr");
    let (json, days) = dated_export(&app, "json").await;
    assert!(
        is_attachment_of(&json.disposition, "d2r-inventaire", &days, "json"),
        "{}",
        json.disposition
    );
    let sheets: Value = serde_json::from_slice(&json.bytes).unwrap();
    assert_eq!(sheets[0]["label"], "Uniques");
    assert_eq!(sheets[4]["label"], "Artisanaux");
}

/// A switch of the level of logs that no test reads.
fn log_levels() -> LevelSwitch {
    let clock = Arc::new(SystemClock::local());
    logging::dispatch(None, BoxMakeWriter::new(std::io::sink), clock, None).1
}
