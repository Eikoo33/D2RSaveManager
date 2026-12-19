//! The restore of a character from a daily backup by the assembled application, end to end on
//! real files: a copy of the reference saves, a copies folder filled by a real backup run, the
//! restore through the HTTP routes, then what the disk, the scan and the next backup show.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::header::CONTENT_TYPE;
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
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;
use tracing_subscriber::fmt::writer::BoxMakeWriter;

/// Modification date of every save of the copy: 2026-01-01T00:00:00Z.
const SAVED_AT: Duration = Duration::from_millis(1_767_225_600_000);
/// Archive folder of the saves when the backup is made, deleted afterwards.
const ARCHIVE: &str = "Archive";
/// The character of [`ARCHIVE`].
const ARCHIVED: &str = "Ilda";
/// The active character replaced by its backup version.
const REPLACED: &str = "Lydia";
/// The active character that gets a homonym in [`HOMONYM_FOLDER`] after the backup.
const HOMONYM: &str = "Valhara";
const HOMONYM_FOLDER: &str = "Other";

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

/// The reference saves copied into `saves`, [`ARCHIVED`] moved into [`ARCHIVE`], all dated
/// [`SAVED_AT`].
fn copy_saves(saves: &Path) {
    fs::create_dir_all(saves.join(ARCHIVE)).unwrap();
    for entry in fs::read_dir(reference_saves()).unwrap() {
        let source = entry.unwrap().path();
        let name = source.file_name().unwrap();
        let target = if source.file_stem().unwrap() == ARCHIVED {
            saves.join(ARCHIVE).join(name)
        } else {
            saves.join(name)
        };
        fs::copy(&source, &target).unwrap();
        fs::File::options()
            .write(true)
            .open(&target)
            .unwrap()
            .set_modified(SystemTime::UNIX_EPOCH + SAVED_AT)
            .unwrap();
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

/// The restore of `name` of the folder `folder` of the backup `day`: its status and body.
async fn restore(app: &axum::Router, day: &str, folder: &str, name: &str) -> (u16, Value) {
    call(
        app,
        "POST",
        &format!("/api/backup/copies/{day}/restore"),
        Some(json!({ "folder": folder, "name": name })),
    )
    .await
}

/// Every file under `dir`, by its path relative to `dir`: its bytes and its date.
fn files(dir: &Path) -> BTreeMap<PathBuf, (Vec<u8>, SystemTime)> {
    let mut found = BTreeMap::new();
    let mut folders = vec![dir.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let content = fs::read(&path).unwrap();
                let modified = fs::metadata(&path).unwrap().modified().unwrap();
                found.insert(
                    path.strip_prefix(dir).unwrap().to_path_buf(),
                    (content, modified),
                );
            }
        }
    }
    found
}

/// The local day of the clock of the system, `YYYYMMDD`.
fn today() -> String {
    let clock = SystemClock::local();
    let date = clock.local_date_time(clock.now());
    format!("{:04}{:02}{:02}", date.year, date.month, date.day)
}

/// The characters served by `app`, by identifier.
async fn characters(app: &axum::Router) -> BTreeMap<String, Value> {
    get(app, "/api/characters")
        .await
        .as_array()
        .unwrap()
        .iter()
        .map(|character| {
            (
                character["id"].as_str().unwrap().to_owned(),
                character.clone(),
            )
        })
        .collect()
}

#[tokio::test]
async fn a_character_is_restored_from_a_daily_backup_on_real_files() {
    let dir = TempDir::new().unwrap();
    let saves = dir.path().join("saves");
    let copies = dir.path().join("copies");
    copy_saves(&saves);
    let app = application(dir.path(), &saves, &copies);
    let original = characters(&app).await;
    let original_level = &original[&format!("/{REPLACED}")]["level"];

    // 1. a backup run makes the daily copy, listed with its characters
    let (status, run) = call(&app, "POST", "/api/backup/run", None).await;
    assert_eq!(status, 200, "{run}");
    assert_eq!(run["lastRun"]["error"], Value::Null, "{run}");
    let listed = get(&app, "/api/backup/copies").await;
    let listed = listed.as_array().unwrap();
    // the backup of the mode shown only (Reign of the Warlock, softcore), with its characters
    assert_eq!(listed.len(), 1, "{listed:?}");
    let day = listed[0]["day"].as_str().unwrap().to_owned();
    assert!(day.ends_with("-ROTW"), "{day}");
    assert_eq!(listed[0]["characterCount"], 9, "{listed:?}");
    let copy = copies.join(&day);
    // one dated folder per mode, the Classic characters copied nowhere
    let date = &day[..8];
    let mut dated: Vec<String> = fs::read_dir(&copies)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    dated.sort();
    assert_eq!(
        dated,
        ["EXPANSION", "EXPANSION-HC", "ROTW", "ROTW-HC"].map(|suffix| format!("{date}-{suffix}"))
    );
    assert!(
        files(&copies)
            .keys()
            .all(|file| !file.to_string_lossy().contains("Classic")),
        "{:?}",
        files(&copies).keys()
    );
    assert!(
        copies
            .join(format!("{date}-EXPANSION-HC"))
            .join("TestExpensionHC.d2s")
            .is_file()
    );
    assert!(
        copies
            .join(format!("{date}-ROTW-HC"))
            .join("ModernSharedStashHardCoreV2.d2i")
            .is_file()
    );
    let copied = fs::read(copy.join(format!("{REPLACED}.d2s"))).unwrap();
    assert_eq!(
        copied,
        fs::read(reference_saves().join(format!("{REPLACED}.d2s"))).unwrap()
    );

    // 2. the live character changes on disk: no longer a readable save
    let live = saves.join(format!("{REPLACED}.d2s"));
    let changed = b"not a save any more".to_vec();
    fs::write(&live, &changed).unwrap();
    let (status, _) = call(&app, "POST", "/api/rescan", None).await;
    assert_eq!(status, 200);
    let broken = characters(&app).await;
    let broken = &broken[&format!("/{REPLACED}")];
    assert_eq!(broken["level"], 0, "{broken}");
    assert_ne!(broken["error"], Value::Null, "{broken}");

    // 3. the restore puts the backup version back and sets the changed one aside
    let copies_before = files(&copies);
    let changed_at = fs::metadata(&live).unwrap().modified().unwrap();
    let revision = get(&app, "/api/status").await["revision"].clone();
    let before = today();
    let (status, result) = restore(&app, &day, "", REPLACED).await;
    let days = [before, today()];
    assert_eq!(status, 200, "{result}");
    assert_eq!(result["name"], REPLACED);
    assert_eq!(result["folder"], "");
    assert_eq!(result["replaced"], true);
    assert_eq!(result["files"], json!([format!("{REPLACED}.d2s")]));
    // the full path of the set-aside folder, in the data folder (that of the settings)
    let set_aside = result["setAside"].as_str().unwrap();
    let set_aside_root = dir.path().join("data").join("set-aside");
    let (set_aside_day, time) = set_aside
        .strip_prefix(&format!("{}\\", set_aside_root.display()))
        .and_then(|rest| rest.split_once(&format!("\\{REPLACED}-")))
        .unwrap_or_else(|| panic!("{set_aside}"));
    assert!(days.iter().any(|day| day == set_aside_day), "{set_aside}");
    assert!(
        time.len() == 6 && time.bytes().all(|byte| byte.is_ascii_digit()),
        "{set_aside}"
    );
    assert_eq!(fs::read(&live).unwrap(), copied);
    assert_eq!(
        fs::metadata(&live).unwrap().modified().unwrap(),
        fs::metadata(copy.join(format!("{REPLACED}.d2s")))
            .unwrap()
            .modified()
            .unwrap()
    );
    let set_aside_dir = Path::new(set_aside);
    let set_aside_save = set_aside_dir.join(format!("{REPLACED}.d2s"));
    assert_eq!(fs::read(&set_aside_save).unwrap(), changed);
    // the copy keeps the date of its original
    assert_eq!(
        fs::metadata(&set_aside_save).unwrap().modified().unwrap(),
        changed_at
    );
    assert_eq!(fs::read_dir(set_aside_dir).unwrap().count(), 1);
    // nothing is set aside in the saves folder any more
    assert!(!saves.join("backup").exists());
    assert_eq!(files(&copies), copies_before);

    // 4. the restore drops the scanned saves: the next read scans again and sees the restored
    // character, and nothing of the set-aside folder
    let restored = characters(&app).await;
    let character = &restored[&format!("/{REPLACED}")];
    assert_eq!(&character["level"], original_level, "{character}");
    assert_eq!(character["error"], Value::Null, "{character}");
    assert_eq!(
        restored.keys().collect::<Vec<_>>(),
        original.keys().collect::<Vec<_>>()
    );
    assert_ne!(get(&app, "/api/status").await["revision"], revision);
    let folders = get(&app, "/api/folders").await;
    let names: Vec<&str> = folders
        .as_array()
        .unwrap()
        .iter()
        .map(|folder| folder["name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&ARCHIVE), "{names:?}");
    assert!(
        !names.iter().any(|name| name.eq_ignore_ascii_case("backup")),
        "{names:?}"
    );

    // 5. the next backup run does not copy the set-aside folder
    let (status, run) = call(&app, "POST", "/api/backup/run", None).await;
    assert_eq!(status, 200, "{run}");
    assert_eq!(run["lastRun"]["error"], Value::Null, "{run}");
    for entry in fs::read_dir(&copies).unwrap() {
        let dated = entry.unwrap().path();
        assert!(!dated.join("backup").exists(), "{}", dated.display());
    }
    assert_eq!(
        fs::read(
            copies
                .join(format!("{}-ROTW", days[1]))
                .join(format!("{REPLACED}.d2s"))
        )
        .unwrap(),
        copied
    );

    // 6. a character missing from the saves goes back to its folder of the backup, created
    fs::remove_dir_all(saves.join(ARCHIVE)).unwrap();
    let (status, result) = restore(&app, &day, ARCHIVE, ARCHIVED).await;
    assert_eq!(status, 200, "{result}");
    assert_eq!(result["folder"], ARCHIVE);
    assert_eq!(result["replaced"], false);
    assert_eq!(result["setAside"], Value::Null);
    let file = format!("{ARCHIVED}.d2s");
    assert_eq!(
        fs::read(saves.join(ARCHIVE).join(&file)).unwrap(),
        fs::read(copy.join(ARCHIVE).join(&file)).unwrap()
    );
    let restored = characters(&app).await;
    assert_eq!(restored[&format!("{ARCHIVE}/{ARCHIVED}")]["archived"], true);

    // 7. two characters of that name in the saves: refused, nothing written
    let homonym = format!("{HOMONYM}.d2s");
    fs::create_dir_all(saves.join(HOMONYM_FOLDER)).unwrap();
    fs::copy(
        saves.join(&homonym),
        saves.join(HOMONYM_FOLDER).join(&homonym),
    )
    .unwrap();
    let saves_before = files(&saves);
    let copies_before = files(&copies);
    let (status, error) = restore(&app, &day, "", HOMONYM).await;
    assert_eq!(status, 409, "{error}");
    assert_eq!(error["code"], "FILE_EXISTS");
    assert!(
        error["message"].as_str().unwrap().contains(HOMONYM_FOLDER),
        "{error}"
    );
    assert_eq!(files(&saves), saves_before);
    assert_eq!(files(&copies), copies_before);
}

/// A switch of the level of logs that no test reads.
fn log_levels() -> LevelSwitch {
    let clock = Arc::new(SystemClock::local());
    logging::dispatch(None, BoxMakeWriter::new(std::io::sink), clock, None).1
}
