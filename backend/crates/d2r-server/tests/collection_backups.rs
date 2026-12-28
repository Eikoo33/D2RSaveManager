//! The backups of the collections by the assembled application, on temporary folders: what a
//! backup logs about the files of the data folder it copies, through the real adapters.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use d2r_app::backup::BackupTrigger;
use d2r_app::game_process::GameProbe;
use d2r_app::inbound::BackupCommands;
use d2r_app::testing::folder_opener::FakeFolderOpener;
use d2r_app::testing::log_capture::captured;
use d2r_app::testing::trash::FakeTrash;
use d2r_infra::system_clock::SystemClock;
use d2r_server::config::Config;
use d2r_server::logging::{self, LevelSwitch};
use d2r_server::services::{Services, services};
use d2r_test_tag::tag;
use tempfile::TempDir;
use tracing::Level;
use tracing_subscriber::fmt::writer::BoxMakeWriter;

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

/// The application on an empty saves folder of `dir`, its data folder `dir/data`, its backups
/// in `dir/copies`, nothing scheduled nor copied automatically, no git.
fn application(dir: &Path) -> Services {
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
        "--d2r.backup.git=false".to_owned(),
        format!("--d2r.backup.dir={}", dir.join("copies").display()),
        "--d2r.git=".to_owned(),
    ]
    .into();
    let config = Config::read(&args, &|_| None, dir.join("home")).unwrap();
    services(
        &config,
        Arc::new(StoppedGame),
        log_levels(),
        Arc::new(FakeFolderOpener::default()),
        Arc::new(FakeTrash::default()),
    )
}

#[tag(integration)]
#[test]
fn a_dated_collection_or_trophies_that_cannot_be_read_are_logged_once_by_a_backup() {
    let dir = TempDir::new().unwrap();
    let collections = dir.path().join("data").join("collection");
    fs::create_dir_all(&collections).unwrap();
    fs::write(collections.join("rotw-dated.json"), "not json").unwrap();
    fs::write(collections.join("rotw-trophies.json"), "not json").unwrap();
    let app = application(dir.path());

    let (_, logs) = captured(|| app.run_backup(BackupTrigger::Manual));

    let warnings = |what: &str| {
        logs.iter()
            .filter(|(level, line)| {
                *level == Level::WARN
                    && line.starts_with(&format!("The {what} of Reign of the Warlock, softcore"))
            })
            .count()
    };
    assert_eq!(
        (warnings("dated collection"), warnings("trophies")),
        (1, 1),
        "{logs:?}"
    );
}
