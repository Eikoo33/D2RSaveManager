//! The files of the histories (`HistoryStore` port): `history/scans.json` and
//! `history/backups.json` of the data folder, independent of each other.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use d2r_app::history::backup_history::BackupHistoryData;
use d2r_app::history::history_store::HistoryStore;
use d2r_app::history::scan_history::ScanHistoryData;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// Version of the format of the files, written first in each.
const VERSION: u64 = 1;
/// File of the history of the scans.
const SCANS: &str = "scans.json";
/// File of the history of the copies.
const BACKUPS: &str = "backups.json";

/// The histories in the `history` folder of a data folder.
#[derive(Clone, Debug)]
pub struct JsonHistoryStore {
    folder: PathBuf,
}

impl JsonHistoryStore {
    /// The histories of the data folder `data_dir` (`JsonSettingsStore::data_dir`).
    pub fn new(data_dir: &Path) -> Self {
        JsonHistoryStore {
            folder: data_dir.join("history"),
        }
    }
}

impl JsonHistoryStore {
    /// The file `name` of the histories.
    fn file(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }
}

impl HistoryStore for JsonHistoryStore {
    fn load_scans(&self) -> Result<Option<ScanHistoryData>, String> {
        load(&self.file(SCANS))
    }

    fn save_scans(&self, history: &ScanHistoryData) -> io::Result<()> {
        save(&self.file(SCANS), history)
    }

    fn load_backups(&self) -> Result<Option<BackupHistoryData>, String> {
        load(&self.file(BACKUPS))
    }

    fn save_backups(&self, history: &BackupHistoryData) -> io::Result<()> {
        save(&self.file(BACKUPS), history)
    }
}

/// The content of `file` without its version, none if the file is absent; why it cannot be
/// read otherwise (not JSON, not an object, another version, other fields).
fn load<T: DeserializeOwned>(file: &Path) -> Result<Option<T>, String> {
    if !file.is_file() {
        return Ok(None);
    }
    let unreadable = |reason: String| format!("{}: {reason}", file.display());
    let text = fs::read_to_string(file).map_err(|e| unreadable(e.to_string()))?;
    let value: Value = serde_json::from_str(&text).map_err(|e| unreadable(e.to_string()))?;
    let Value::Object(mut map) = value else {
        return Err(unreadable("not a JSON object".to_owned()));
    };
    match map.remove("version") {
        Some(version) if version == VERSION => {}
        version => {
            let version = version.unwrap_or(Value::Null);
            return Err(unreadable(format!("unsupported version {version}")));
        }
    }
    serde_json::from_value(Value::Object(map))
        .map(Some)
        .map_err(|e| unreadable(e.to_string()))
}

/// Writes `content` with its version first into a temporary file of the folder of `file`,
/// then renames it over `file`.
fn save<T: Serialize>(file: &Path, content: &T) -> io::Result<()> {
    // the folder of a file of the histories is always the `history` folder
    fs::create_dir_all(file.parent().unwrap_or(Path::new("")))?;
    // the content is a non-empty object: the version goes before its first field
    let json = serde_json::to_string(content)?;
    let mut temporary = file.as_os_str().to_owned();
    temporary.push(".tmp");
    fs::write(
        &temporary,
        format!("{{\"version\":{VERSION},{}", &json[1..]),
    )?;
    fs::rename(&temporary, file).inspect_err(|_| {
        let _ = fs::remove_file(&temporary);
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::PathBuf;
    use std::time::Duration;

    use d2r_app::backup::{BackupRun, BackupTrigger};
    use d2r_app::history::backup_history::{BackupHistoryData, BackupRecord};
    use d2r_app::history::history_store::HistoryStore;
    use d2r_app::history::scan_history::{ScanBase, ScanHistoryData};
    use d2r_app::time::timestamp::Timestamp;
    use d2r_core::language::Language;

    use super::JsonHistoryStore;
    use tempfile::TempDir;

    fn scans() -> ScanHistoryData {
        ScanHistoryData {
            last_written: Some(ScanBase {
                saves_dir: "C:\\Saves".to_owned(),
                language: Language::Fr,
                item_language: Language::En,
                build: "1-0.17.0".to_owned(),
            }),
            signatures: BTreeMap::from([("/Azula".to_owned(), "5:3:Azula.d2s".to_owned())]),
            runs: Vec::new(),
        }
    }

    fn backups() -> BackupHistoryData {
        BackupHistoryData {
            runs: vec![BackupRecord {
                id: 1,
                run: BackupRun {
                    started_at: Timestamp::from_millis(10),
                    duration: Duration::from_millis(250),
                    trigger: BackupTrigger::Manual,
                    source_dir: "C:\\Saves".to_owned(),
                    target_dir: "D:\\Copies\\20261209".to_owned(),
                    created_folder: true,
                    copied_files: 2,
                    unchanged_files: 0,
                    copied_bytes: 6,
                    failed_files: 0,
                    copied_names: Some("Azula.d2s\nShared.d2i".to_owned()),
                    error: None,
                    git: None,
                },
            }],
        }
    }

    fn file(dir: &TempDir, name: &str) -> PathBuf {
        dir.path().join("history").join(name)
    }

    #[test]
    fn absent_files_are_no_history() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonHistoryStore::new(dir.path());
        assert_eq!(store.load_scans(), Ok(None));
        assert_eq!(store.load_backups(), Ok(None));
    }

    #[test]
    fn each_history_is_written_in_its_own_file_with_its_version_first_and_read_back() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonHistoryStore::new(dir.path());
        store.save_scans(&scans()).expect("written");
        assert_eq!(store.load_backups(), Ok(None));
        store.save_backups(&backups()).expect("written");
        assert_eq!(store.load_scans(), Ok(Some(scans())));
        assert_eq!(store.load_backups(), Ok(Some(backups())));
        let written = fs::read_to_string(file(&dir, "scans.json")).expect("read");
        assert!(
            written.starts_with(r#"{"version":1,"lastWritten":{"savesDir":"C:\\Saves","#),
            "{written}"
        );
        let written = fs::read_to_string(file(&dir, "backups.json")).expect("read");
        assert!(
            written.starts_with(r#"{"version":1,"runs":[{"id":1,"run":{"startedAt":10,"#),
            "{written}"
        );
        let names: Vec<_> = fs::read_dir(dir.path().join("history"))
            .expect("listed")
            .map(|entry| entry.expect("entry").file_name())
            .collect();
        assert_eq!(names, ["backups.json", "scans.json"]);
    }

    #[test]
    fn a_new_write_replaces_the_history() {
        let dir = TempDir::new().expect("temporary folder");
        let store = JsonHistoryStore::new(dir.path());
        store.save_backups(&backups()).expect("written");
        store
            .save_backups(&BackupHistoryData::default())
            .expect("written");
        assert_eq!(store.load_backups(), Ok(Some(BackupHistoryData::default())));
    }

    /// The reason why the history of the scans holding `content` cannot be read.
    fn unreadable(content: &[u8]) -> String {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(dir.path().join("history")).expect("folder");
        fs::write(file(&dir, "scans.json"), content).expect("written");
        let reason = JsonHistoryStore::new(dir.path())
            .load_scans()
            .expect_err("unreadable");
        let prefix = format!("{}: ", file(&dir, "scans.json").display());
        assert!(reason.starts_with(&prefix), "{reason}");
        reason[prefix.len()..].to_owned()
    }

    #[test]
    fn a_file_that_is_not_a_history_of_version_1_cannot_be_read() {
        assert!(unreadable(b"{\"version\":1,").contains("EOF"));
        assert!(unreadable(&[0xff, 0xfe]).contains("UTF-8"));
        assert_eq!(unreadable(b"[1]"), "not a JSON object");
        assert_eq!(unreadable(b"{\"runs\":[]}"), "unsupported version null");
        assert_eq!(
            unreadable(b"{\"version\":2,\"runs\":[]}"),
            "unsupported version 2"
        );
        assert!(unreadable(b"{\"version\":1,\"runs\":7}").contains("invalid type"));
    }

    #[test]
    fn an_unreadable_file_of_the_copies_is_reported_with_its_path() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(dir.path().join("history")).expect("folder");
        fs::write(file(&dir, "backups.json"), "{\"version\":1,\"runs\":7}").expect("written");
        let reason = JsonHistoryStore::new(dir.path())
            .load_backups()
            .expect_err("unreadable");
        assert!(
            reason.starts_with(&format!(
                "{}: invalid type",
                file(&dir, "backups.json").display()
            )),
            "{reason}"
        );
    }

    #[test]
    fn a_folder_that_cannot_be_created_fails_the_write() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(dir.path().join("history"), "").expect("a file in the way");
        let store = JsonHistoryStore::new(dir.path());
        assert!(store.save_scans(&scans()).is_err());
        assert!(store.save_backups(&backups()).is_err());
    }

    #[test]
    fn a_file_that_cannot_be_replaced_fails_the_write_without_leaving_a_temporary_one() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(file(&dir, "scans.json")).expect("a folder in the way");
        let store = JsonHistoryStore::new(dir.path());
        assert!(store.save_scans(&scans()).is_err());
        assert!(!file(&dir, "scans.json.tmp").exists());
        assert!(file(&dir, "scans.json").is_dir());
    }
}
