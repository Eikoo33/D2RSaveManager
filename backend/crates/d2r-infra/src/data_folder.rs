//! The data folder as a whole (`DataFolder` port), for the export and the import of the data:
//! the files an export holds, read from the disk as they are, and the zip that holds them with
//! its manifest, `manifest.json`; for an import, the entries of a zip, its manifest, the check
//! of each file by the parser of its store (the one the application reads it with), and the
//! write of each file through a temporary file renamed over it.
//!
//! The stores write each file through a temporary file then rename it: a file read here is
//! always whole, the old one or the new one. Their temporary files (`.tmp`, `.renamed`) are
//! left out. The log of the overlay is not written that way: the overlay appends to it, so it is
//! read up to what it holds at that moment, and it is left out of an export when it cannot be read.

use std::fs;
use std::io::{self, Cursor, Read, Write};
use std::path::{Path, PathBuf};

use d2r_app::backup::backup_history::BackupHistoryData;
use d2r_app::collection::dated_store::{DatedCollectionStore, LoadedDatedCollection};
use d2r_app::collection::trophy::Trophy;
use d2r_app::data::data_folder::{
    CheckedContent, DataFile, DataFileBytes, DataFolder, ExportedFiles, Manifest,
    UnreadableDataFile, ZipEntry,
};
use d2r_app::favourites::favourite_list::FavouriteList;
use d2r_app::scan::scan_history::ScanHistoryData;
use d2r_app::time::timestamp::Timestamp;
use d2r_core::game_mode::GameMode;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use crate::json_collection_store::JsonCollectionStore;
use crate::{json_collection_store, json_file, json_settings_store, versioned_json};

/// Name of the manifest at the root of the zip.
const MANIFEST: &str = "manifest.json";

/// What the manifest says the zip is: an export of the data of the application.
const FORMAT: &str = "d2r-save-manager-data";

/// Version of the format of the export.
const VERSION: u32 = 1;

/// What the zip of an import may hold at most: its number of entries, and the bytes of all
/// its entries once inflated.
#[derive(Clone, Copy, Debug)]
struct Bounds {
    entries: usize,
    bytes: u64,
}

/// The bounds of the zip of an import: 10 000 entries, 256 MiB once inflated.
const IMPORT_BOUNDS: Bounds = Bounds {
    entries: 10_000,
    bytes: 256 * 1024 * 1024,
};

/// The data folder `dir` (`JsonSettingsStore::data_dir`).
#[derive(Clone, Debug)]
pub struct FsDataFolder {
    dir: PathBuf,
}

impl FsDataFolder {
    /// The data folder `dir`.
    pub fn new(dir: &Path) -> Self {
        FsDataFolder {
            dir: dir.to_owned(),
        }
    }

    /// `file` with its bytes, none when it does not exist; why it cannot be read otherwise.
    fn read(&self, file: DataFile) -> Result<Option<DataFileBytes>, UnreadableDataFile> {
        match fs::read(self.dir.join(file.path())) {
            Ok(bytes) => Ok(Some(DataFileBytes { file, bytes })),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(unreadable(file.path(), &error)),
        }
    }

    /// The favourite lists of `mode`, sorted by the name of their file: the `.json` files of
    /// its folder (extension regardless of case), none when the folder does not exist.
    fn favourite_lists(&self, mode: GameMode) -> Result<Vec<DataFile>, UnreadableDataFile> {
        let folder = DataFile::favourites_folder(mode);
        let entries = match fs::read_dir(self.dir.join(&folder)) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(unreadable(folder, &error)),
        };
        let mut files: Vec<String> = entries
            .flatten()
            .filter(|entry| entry.path().is_file() && is_json(&entry.path()))
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        files.sort();
        Ok(files
            .into_iter()
            .map(|file| DataFile::FavouriteList { mode, file })
            .collect())
    }
}

/// Whether `path` has the extension `json`, regardless of case.
fn is_json(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
}

/// The file or folder at `path` of the data folder, that cannot be read for `error`.
fn unreadable(path: String, error: &io::Error) -> UnreadableDataFile {
    UnreadableDataFile {
        path,
        reason: error.to_string(),
    }
}

impl DataFolder for FsDataFolder {
    fn exported_files(&self) -> Result<ExportedFiles, UnreadableDataFile> {
        let mut candidates = vec![DataFile::Settings];
        for mode in GameMode::ALL {
            candidates.extend([
                DataFile::Collection(mode),
                DataFile::DatedCollection(mode),
                DataFile::Trophies(mode),
            ]);
        }
        for mode in GameMode::ALL {
            candidates.extend(self.favourite_lists(mode)?);
        }
        candidates.extend([DataFile::ScanHistory, DataFile::BackupHistory]);
        let mut exported = ExportedFiles::default();
        for file in candidates {
            exported.files.extend(self.read(file)?);
        }
        // the current log is missing for an instant, while the overlay renames it `.1`
        match self.read(DataFile::OverlayLog(0)) {
            Ok(read) => exported.files.extend(read),
            Err(error) => exported.unreadable_logs.push(error),
        }
        // from the most recent: a file renamed between two reads is read twice instead of being left out
        for number in 1.. {
            let log = DataFile::OverlayLog(number);
            match self.read(log.clone()) {
                Ok(Some(read)) => exported.files.push(read),
                Ok(None) => break,
                Err(error) => {
                    exported.unreadable_logs.push(error);
                    // the same error for every number (a disk that no longer answers) ends too
                    if !self.exists(&log) {
                        break;
                    }
                }
            }
        }
        Ok(exported)
    }

    /// The manifest first, then each file in the order of `files`, deflated.
    fn zip(&self, manifest: &Manifest, files: &[DataFileBytes]) -> Vec<u8> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        let manifest = serde_json::to_vec(&StoredManifest::of(manifest)).expect("a JSON object");
        entry(&mut zip, MANIFEST, &manifest);
        for file in files {
            entry(&mut zip, &file.file.path(), &file.bytes);
        }
        zip.finish().expect("a zip in memory").into_inner()
    }

    fn unzip(&self, zip: &[u8]) -> Result<Vec<ZipEntry>, String> {
        unzip_within(zip, IMPORT_BOUNDS)
    }

    /// The format and the version are checked before the other fields, which another version
    /// may name otherwise.
    fn read_manifest(&self, bytes: &[u8]) -> Result<Manifest, String> {
        let value: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if value.get("format").and_then(Value::as_str) != Some(FORMAT) {
            return Err("not the manifest of an export of the data".to_owned());
        }
        let version = value.get("version").unwrap_or(&Value::Null);
        if *version != VERSION {
            return Err(format!("unsupported version {version}"));
        }
        let manifest: ReadManifest = serde_json::from_value(value).map_err(|e| e.to_string())?;
        Ok(Manifest {
            application_version: manifest.application_version,
            exported_at: manifest.exported_at,
        })
    }

    fn check(&self, file: &DataFile, bytes: &[u8]) -> Result<CheckedContent, String> {
        let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
        match file {
            DataFile::Settings => json_settings_store::parse(text).map(|_| CheckedContent::Other),
            DataFile::Collection(_) => {
                json_collection_store::collection_of(text).map(CheckedContent::Collection)
            }
            DataFile::DatedCollection(_) => {
                json_collection_store::dated_of(text).map(CheckedContent::DatedCollection)
            }
            DataFile::Trophies(_) => {
                json_collection_store::trophies_of(text).map(CheckedContent::Trophies)
            }
            DataFile::FavouriteList { .. } => {
                versioned_json::parse::<FavouriteList>(text).map(|_| CheckedContent::Other)
            }
            DataFile::ScanHistory => {
                versioned_json::parse::<ScanHistoryData>(text).map(|_| CheckedContent::Other)
            }
            DataFile::BackupHistory => {
                versioned_json::parse::<BackupHistoryData>(text).map(|_| CheckedContent::Other)
            }
            // any text: a log has no parser, and the import leaves it out
            DataFile::OverlayLog(_) => Ok(CheckedContent::Other),
        }
    }

    fn exists(&self, file: &DataFile) -> bool {
        self.dir.join(file.path()).is_file()
    }

    fn write(&self, file: &DataFile, bytes: &[u8]) -> io::Result<()> {
        json_file::replace(&self.dir.join(file.path()), bytes)
    }

    /// Read and written by the store of the dated collections and the trophies, as the next
    /// four.
    fn trophies(&self, mode: GameMode) -> Result<Vec<Trophy>, String> {
        JsonCollectionStore::new(&self.dir).trophies(mode)
    }

    fn write_trophies(&self, mode: GameMode, trophies: &[Trophy]) -> io::Result<()> {
        JsonCollectionStore::new(&self.dir).save_trophies(mode, trophies)
    }

    fn dated(&self, mode: GameMode) -> LoadedDatedCollection {
        JsonCollectionStore::new(&self.dir).load_dated(mode)
    }

    fn set_aside_dated(&self, mode: GameMode, to: &Path) -> io::Result<bool> {
        JsonCollectionStore::new(&self.dir).set_aside_dated(mode, to)
    }

    fn delete_dated(&self, mode: GameMode) -> io::Result<bool> {
        JsonCollectionStore::new(&self.dir).delete_dated(mode)
    }
}

/// Writes the entry `name` holding `bytes` into `zip`, deflated.
fn entry(zip: &mut ZipWriter<Cursor<Vec<u8>>>, name: &str, bytes: &[u8]) {
    zip.start_file(name, SimpleFileOptions::default())
        .expect("a path of the data folder, once in the zip");
    zip.write_all(bytes).expect("a zip in memory");
}

/// The fields of a manifest of version 1 that the import reads.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReadManifest {
    application_version: String,
    exported_at: Timestamp,
}

/// The manifest as its file holds it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StoredManifest<'a> {
    format: &'static str,
    version: u32,
    application_version: &'a str,
    exported_at: Timestamp,
}

impl<'a> StoredManifest<'a> {
    /// The file content of `manifest`.
    fn of(manifest: &'a Manifest) -> Self {
        StoredManifest {
            format: FORMAT,
            version: VERSION,
            application_version: &manifest.application_version,
            exported_at: manifest.exported_at,
        }
    }
}

/// The entries of `zip`, within `bounds`: refused when it holds more entries, or when they
/// declare more bytes once inflated; each entry is read through a reader bounded by what is
/// left, since a declared size may lie or be missing (an entry written with a data
/// descriptor).
fn unzip_within(zip: &[u8], bounds: Bounds) -> Result<Vec<ZipEntry>, String> {
    let mut archive = ZipArchive::new(Cursor::new(zip)).map_err(|e| e.to_string())?;
    if archive.len() > bounds.entries {
        return Err(format!(
            "the zip holds more than {} entries",
            bounds.entries
        ));
    }
    let too_large = format!("the zip inflates to more than {} bytes", bounds.bytes);
    if archive
        .decompressed_size()
        .is_some_and(|size| size > u128::from(bounds.bytes))
    {
        return Err(too_large);
    }
    let mut left = bounds.bytes;
    let mut entries = Vec::with_capacity(archive.len());
    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(|e| e.to_string())?;
        let name = String::from_utf8_lossy(entry.name_raw()).into_owned();
        let mut bytes = Vec::new();
        entry
            .take(left + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| format!("{name}: {error}"))?;
        left = left
            .checked_sub(bytes.len() as u64)
            .ok_or_else(|| too_large.clone())?;
        entries.push(ZipEntry { name, bytes });
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs::{self, OpenOptions};
    use std::io::{Cursor, Read, Write};
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::Path;

    use d2r_app::backup::backup_history::BackupHistoryData;
    use d2r_app::collection::dated_store::LoadedDatedCollection;
    use d2r_app::collection::mode_collection::{Collection, Recording, Sighting};
    use d2r_app::collection::trophy::Trophy;
    use d2r_app::data::data_folder::{
        CheckedContent, DataFile, DataFileBytes, DataFolder, Manifest, UnreadableDataFile, ZipEntry,
    };
    use d2r_app::scan::scan_history::ScanHistoryData;
    use d2r_app::time::timestamp::Timestamp;
    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind::{Expansion, Warlock};
    use d2r_test_tag::tag;
    use tempfile::TempDir;
    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipArchive, ZipWriter};

    use super::{Bounds, FsDataFolder, IMPORT_BOUNDS, unzip_within};
    use crate::json_collection_store;

    /// Writes `content` at `path` of the data folder `dir`, its folders created.
    fn write(dir: &Path, path: &str, content: &[u8]) {
        let file = dir.join(path);
        fs::create_dir_all(file.parent().expect("a folder")).expect("folder");
        fs::write(file, content).expect("written");
    }

    /// The files the export of `dir` holds.
    fn exported(dir: &Path) -> Vec<DataFileBytes> {
        let exported = FsDataFolder::new(dir).exported_files().expect("readable");
        assert_eq!(exported.unreadable_logs, []);
        exported.files
    }

    #[tag(unit)]
    #[test]
    fn an_empty_data_folder_exports_nothing() {
        let dir = TempDir::new().expect("temporary folder");
        assert_eq!(exported(dir.path()), []);
    }

    #[tag(unit)]
    #[test]
    fn the_settings_the_collections_the_favourite_lists_and_the_histories_are_exported_as_they_are()
    {
        let dir = TempDir::new().expect("temporary folder");
        for path in [
            "history/backups.json",
            "history/scans.json",
            "favourites/expansion-hardcore/Rings.json",
            "favourites/rotw/Runes.json",
            "favourites/rotw/Gloves.JSON",
            "collection/expansion.json",
            "collection/expansion-trophies.json",
            "collection/rotw-hardcore-dated.json",
            "collection/rotw-dated.json",
            "collection/rotw.json",
            "settings.json",
        ] {
            write(dir.path(), path, path.as_bytes());
        }

        let files = exported(dir.path());

        let file = |file: DataFile| {
            let bytes = file.path().into_bytes();
            DataFileBytes { file, bytes }
        };
        let list = |mode, name: &str| DataFile::FavouriteList {
            mode,
            file: name.to_owned(),
        };
        assert_eq!(
            files,
            [
                file(DataFile::Settings),
                file(DataFile::Collection(GameMode::new(Warlock, false))),
                file(DataFile::DatedCollection(GameMode::new(Warlock, false))),
                file(DataFile::DatedCollection(GameMode::new(Warlock, true))),
                file(DataFile::Collection(GameMode::new(Expansion, false))),
                file(DataFile::Trophies(GameMode::new(Expansion, false))),
                file(list(GameMode::new(Warlock, false), "Gloves.JSON")),
                file(list(GameMode::new(Warlock, false), "Runes.json")),
                file(list(GameMode::new(Expansion, true), "Rings.json")),
                file(DataFile::ScanHistory),
                file(DataFile::BackupHistory),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_logs_of_the_overlay_are_exported_after_the_other_files_up_to_the_first_missing_one() {
        let dir = TempDir::new().expect("temporary folder");
        for path in [
            "logs/d2r-overlay.log",
            "logs/d2r-overlay.1.log",
            "logs/d2r-overlay.2.log",
            "logs/d2r-overlay.4.log",
            "logs/d2r-save-manager.log",
            "history/backups.json",
        ] {
            write(dir.path(), path, path.as_bytes());
        }
        // the overlay runs: it keeps its file open, and writes in it
        let mut overlay = OpenOptions::new()
            .append(true)
            .open(dir.path().join("logs/d2r-overlay.log"))
            .expect("open");
        overlay.write_all(b" more").expect("written");

        let held: Vec<(String, String)> = exported(dir.path())
            .into_iter()
            .map(|held| {
                let text = String::from_utf8(held.bytes).expect("text");
                (held.file.path(), text)
            })
            .collect();

        let entry = |path: &str, text: &str| (path.to_owned(), text.to_owned());
        assert_eq!(
            held,
            [
                entry("history/backups.json", "history/backups.json"),
                entry("logs/d2r-overlay.log", "logs/d2r-overlay.log more"),
                entry("logs/d2r-overlay.1.log", "logs/d2r-overlay.1.log"),
                entry("logs/d2r-overlay.2.log", "logs/d2r-overlay.2.log"),
            ]
        );
    }

    /// The overlay renames its full log before it creates the next one.
    #[tag(unit)]
    #[test]
    fn the_older_logs_of_the_overlay_are_exported_while_the_current_one_is_renamed() {
        let dir = TempDir::new().expect("temporary folder");
        for path in [
            "logs/d2r-overlay.1.log",
            "logs/d2r-overlay.2.log",
            "logs/d2r-overlay.4.log",
        ] {
            write(dir.path(), path, path.as_bytes());
        }
        let held: Vec<DataFile> = exported(dir.path())
            .into_iter()
            .map(|held| held.file)
            .collect();
        assert_eq!(held, [DataFile::OverlayLog(1), DataFile::OverlayLog(2)]);
    }

    #[tag(unit)]
    #[test]
    fn the_logs_of_the_overlay_that_cannot_be_read_are_left_out_and_told() {
        let dir = TempDir::new().expect("temporary folder");
        let logs = [0, 1, 2, 3].map(|number| DataFile::OverlayLog(number).path());
        for path in &logs {
            write(dir.path(), path, path.as_bytes());
        }
        write(dir.path(), "settings.json", b"{}");
        // held by another program, without sharing
        let _held = [&logs[0], &logs[2]].map(|path| {
            OpenOptions::new()
                .read(true)
                .share_mode(0)
                .open(dir.path().join(path))
                .expect("opened")
        });

        let exported = FsDataFolder::new(dir.path())
            .exported_files()
            .expect("exported");

        let held: Vec<String> = exported.files.iter().map(|held| held.file.path()).collect();
        assert_eq!(
            held,
            [
                "settings.json",
                "logs/d2r-overlay.1.log",
                "logs/d2r-overlay.3.log"
            ]
        );
        let left_out: Vec<(&str, bool)> = exported
            .unreadable_logs
            .iter()
            .map(|log| (log.path.as_str(), log.reason.contains("os error 32")))
            .collect();
        assert_eq!(
            left_out,
            [
                ("logs/d2r-overlay.log", true),
                ("logs/d2r-overlay.2.log", true)
            ]
        );
    }

    /// A folder has the name of a rolled log: it cannot be read, and it is not a log.
    #[tag(unit)]
    #[test]
    fn the_logs_of_the_overlay_stop_at_an_unreadable_one_that_is_not_a_file() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir_all(dir.path().join("logs/d2r-overlay.1.log")).expect("folder");
        for path in ["logs/d2r-overlay.log", "logs/d2r-overlay.2.log"] {
            write(dir.path(), path, b"");
        }

        let exported = FsDataFolder::new(dir.path())
            .exported_files()
            .expect("exported");

        let held: Vec<String> = exported.files.iter().map(|held| held.file.path()).collect();
        assert_eq!(held, ["logs/d2r-overlay.log"]);
        let left_out: Vec<&str> = exported
            .unreadable_logs
            .iter()
            .map(|log| log.path.as_str())
            .collect();
        assert_eq!(left_out, ["logs/d2r-overlay.1.log"]);
    }

    #[tag(unit)]
    #[test]
    fn the_buffer_the_versions_set_aside_the_logs_of_the_backend_and_the_other_files_are_left_out()
    {
        let dir = TempDir::new().expect("temporary folder");
        for path in [
            "move-buffer-rotw.json",
            "set-aside/20261220/Eikar-101500/Eikar.d2s",
            "logs/d2r-save-manager.log",
            "logs/d2r-save-manager.1.log",
            "logs/other.log",
            "d2r-save-manager.lock",
            "d2r-overlay.lock",
            "webview2/EBWebView/Local State",
            "known_hosts",
            "settings.json.tmp",
            "collection/rotw.json.tmp",
            "collection/rotw-dated.json.tmp",
            "collection/rotw-trophies.json.renamed",
            "collection/notes.json",
            "favourites/Old.json",
            "favourites/warlock-hardcore/Old.json",
            "favourites/rotw/Runes.json.tmp",
            "favourites/rotw/Runes.json.renamed",
            "favourites/rotw/notes.txt",
            "favourites/rotw/folder.json/Inside.json",
            "history/other.json",
        ] {
            write(dir.path(), path, b"{}");
        }
        assert_eq!(exported(dir.path()), []);
    }

    #[tag(unit)]
    #[test]
    fn a_file_that_cannot_be_read_fails_the_export_with_its_path() {
        let dir = TempDir::new().expect("temporary folder");
        write(dir.path(), "settings.json", b"{}");
        write(dir.path(), "history/scans.json", b"{}");
        // held by another program, without sharing
        let _held = OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(dir.path().join("history/scans.json"))
            .expect("opened");

        let refused = FsDataFolder::new(dir.path()).exported_files();

        let UnreadableDataFile { path, reason } = refused.expect_err("refused");
        assert_eq!(path, "history/scans.json");
        assert!(reason.contains("os error 32"), "{reason}");
    }

    #[tag(unit)]
    #[test]
    fn a_folder_of_favourite_lists_that_cannot_be_listed_fails_the_export_with_its_path() {
        let dir = TempDir::new().expect("temporary folder");
        // a file in place of the folder of the lists of Reign of the Warlock, softcore
        write(dir.path(), "favourites/rotw", b"not a folder");

        let refused = FsDataFolder::new(dir.path()).exported_files();

        let UnreadableDataFile { path, .. } = refused.expect_err("refused");
        assert_eq!(path, "favourites/rotw");
    }

    /// The entries of the zip `bytes`: name, compression and content.
    fn entries(bytes: Vec<u8>) -> Vec<(String, CompressionMethod, String)> {
        let mut zip = ZipArchive::new(Cursor::new(bytes)).expect("a zip");
        (0..zip.len())
            .map(|index| {
                let mut entry = zip.by_index(index).expect("an entry");
                let mut content = String::new();
                entry.read_to_string(&mut content).expect("text");
                let name = entry.name().expect("a name").into_owned();
                (name, entry.compression(), content)
            })
            .collect()
    }

    #[tag(unit)]
    #[test]
    fn the_zip_holds_the_manifest_then_each_file_at_its_path_deflated() {
        let dir = TempDir::new().expect("temporary folder");
        let manifest = Manifest {
            application_version: "1.7.0".to_owned(),
            exported_at: Timestamp::from_millis(1_797_757_507_000),
        };
        let files = [
            DataFileBytes {
                file: DataFile::Settings,
                bytes: b"{\r\n  \"language\" : \"fr\"\r\n}".to_vec(),
            },
            DataFileBytes {
                file: DataFile::FavouriteList {
                    mode: GameMode::new(Expansion, true),
                    file: "Épées.json".to_owned(),
                },
                bytes: b"{}".to_vec(),
            },
        ];

        let zip = FsDataFolder::new(dir.path()).zip(&manifest, &files);

        let deflated = CompressionMethod::Deflated;
        assert_eq!(
            entries(zip),
            [
                (
                    "manifest.json".to_owned(),
                    deflated,
                    r#"{"format":"d2r-save-manager-data","version":1,"applicationVersion":"1.7.0","exportedAt":1797757507000}"#
                        .to_owned()
                ),
                (
                    "settings.json".to_owned(),
                    deflated,
                    "{\r\n  \"language\" : \"fr\"\r\n}".to_owned()
                ),
                (
                    "favourites/expansion-hardcore/Épées.json".to_owned(),
                    deflated,
                    "{}".to_owned()
                ),
            ]
        );
    }
    /// A zip of `entries` (name, content), written with the `zip` crate; a name ending with `/`
    /// is a folder.
    fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, bytes) in entries {
            if name.ends_with('/') {
                zip.add_directory(*name, SimpleFileOptions::default())
                    .expect("a folder");
            } else {
                zip.start_file(*name, SimpleFileOptions::default())
                    .expect("a file");
                zip.write_all(bytes).expect("written");
            }
        }
        zip.finish().expect("a zip").into_inner()
    }

    fn folder() -> (TempDir, FsDataFolder) {
        let dir = TempDir::new().expect("temporary folder");
        let folder = FsDataFolder::new(dir.path());
        (dir, folder)
    }

    #[tag(unit)]
    #[test]
    fn the_entries_of_a_zip_are_read_in_its_order_folders_included() {
        let (_dir, folder) = folder();
        let zip = zip_of(&[
            ("manifest.json", b"{}"),
            ("collection/", b""),
            ("collection/rotw.json", b"{\"version\":1}"),
        ]);
        let entry = |name: &str, bytes: &[u8]| ZipEntry {
            name: name.to_owned(),
            bytes: bytes.to_vec(),
        };
        assert_eq!(
            folder.unzip(&zip),
            Ok(vec![
                entry("manifest.json", b"{}"),
                entry("collection/", b""),
                entry("collection/rotw.json", b"{\"version\":1}"),
            ])
        );
    }

    #[tag(unit)]
    #[test]
    fn the_export_of_the_data_is_read_back_by_the_import() {
        let (_dir, folder) = folder();
        let manifest = Manifest {
            application_version: "1.7.0".to_owned(),
            exported_at: Timestamp::from_millis(1_797_757_507_000),
        };
        let file = DataFileBytes {
            file: DataFile::ScanHistory,
            bytes: b"{\"version\":1}".to_vec(),
        };
        let entries = folder
            .unzip(&folder.zip(&manifest, &[file]))
            .expect("a zip");
        assert_eq!(
            entries.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(),
            ["manifest.json", "history/scans.json"]
        );
        assert_eq!(folder.read_manifest(&entries[0].bytes), Ok(manifest));
    }

    #[tag(unit)]
    #[test]
    fn what_is_not_a_zip_or_holds_a_damaged_entry_is_refused_with_its_reason() {
        let (_dir, folder) = folder();
        let not_a_zip = folder.unzip(b"PK not a zip");
        assert!(not_a_zip.is_err(), "{not_a_zip:?}");
        // the content of a stored entry altered after its checksum was written
        let mut damaged = {
            let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
            let options =
                SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
            zip.start_file("settings.json", options).expect("a file");
            zip.write_all(b"{\"language\":\"fr\"}").expect("written");
            zip.finish().expect("a zip").into_inner()
        };
        let content = damaged
            .windows(8)
            .position(|window| window == b"language")
            .expect("the content");
        damaged[content] = b'L';
        let reason = folder.unzip(&damaged).expect_err("refused");
        assert!(reason.starts_with("settings.json: "), "{reason}");
    }

    #[tag(unit)]
    #[test]
    fn an_entry_whose_local_header_is_damaged_is_refused() {
        let (_dir, folder) = folder();
        let mut damaged = {
            let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
            zip.start_file("settings.json", SimpleFileOptions::default())
                .expect("a file");
            zip.write_all(b"{}").expect("written");
            zip.finish().expect("a zip").into_inner()
        };
        // the signature of the local header of the entry, which the central directory points to
        damaged[0] = b'X';

        let reason = folder.unzip(&damaged).expect_err("refused");

        assert!(!reason.starts_with("settings.json"), "{reason}");
    }

    #[tag(unit)]
    #[test]
    fn only_the_manifest_of_an_export_of_version_1_is_read() {
        let (_dir, folder) = folder();
        let manifest = |text: &str| folder.read_manifest(text.as_bytes());
        assert_eq!(
            manifest(
                r#"{"format":"d2r-save-manager-data","version":1,"applicationVersion":"1.6.0","exportedAt":1797757507000}"#
            ),
            Ok(Manifest {
                application_version: "1.6.0".to_owned(),
                exported_at: Timestamp::from_millis(1_797_757_507_000),
            })
        );
        for (text, reason) in [
            (
                r#"{"format":"d2r-save-manager-data","version":2,"applicationVersion":"9.0.0","exportedAt":1}"#,
                "unsupported version 2",
            ),
            (
                r#"{"format":"another","version":1}"#,
                "not the manifest of an export of the data",
            ),
            (
                r#"{"version":1}"#,
                "not the manifest of an export of the data",
            ),
            (
                r#"{"format":"d2r-save-manager-data"}"#,
                "unsupported version null",
            ),
            ("[]", "not the manifest of an export of the data"),
            (
                r#"{"format":"d2r-save-manager-data","version":1,"exportedAt":1}"#,
                "missing field `applicationVersion`",
            ),
        ] {
            assert_eq!(manifest(text), Err(reason.to_owned()), "{text}");
        }
        let not_json = manifest("{");
        assert!(not_json.is_err(), "{not_json:?}");
    }

    /// `content` as written by the stores of the data folder: its version first.
    fn versioned(content: &impl serde::Serialize) -> Vec<u8> {
        let json = serde_json::to_string(content).expect("JSON");
        format!("{{\"version\":1,{}", &json[1..]).into_bytes()
    }

    const WARLOCK: GameMode = GameMode::new(Warlock, false);

    #[tag(unit)]
    #[test]
    fn each_file_is_checked_by_the_reader_of_its_kind() {
        let (_dir, folder) = folder();
        let collection = br#"{"version":1,"startedAt":1767225600000,"finds":[{"key":"r01","foundAt":1767225600000,"origin":"scan","novelty":true}]}"#;
        let started = Timestamp::from_millis(1_767_225_600_000);
        let mut expected = Collection::start(started);
        expected.record(Sighting::scan("r01", started), Recording::AfterStart);
        assert_eq!(
            folder.check(&DataFile::Collection(WARLOCK), collection),
            Ok(CheckedContent::Collection(expected))
        );
        let trophies = br#"{"version":1,"trophies":[{"startedAt":1767225600000,"endedAt":1767225660000,"finds":[]}]}"#;
        assert_eq!(
            folder.check(&DataFile::Trophies(WARLOCK), trophies),
            Ok(CheckedContent::Trophies(vec![Trophy::restore(
                started,
                Timestamp::from_millis(1_767_225_660_000),
                BTreeMap::new()
            )]))
        );
        let list = DataFile::FavouriteList {
            mode: WARLOCK,
            file: "Runes.json".to_owned(),
        };
        for (file, bytes) in [
            (
                DataFile::Settings,
                "\u{feff}{\r\n  \"language\" : \"fr\"\r\n}"
                    .as_bytes()
                    .to_vec(),
            ),
            (
                list,
                br#"{"version":1,"name":"Runes","entries":[]}"#.to_vec(),
            ),
            (
                DataFile::ScanHistory,
                versioned(&ScanHistoryData::default()),
            ),
            (
                DataFile::BackupHistory,
                versioned(&BackupHistoryData::default()),
            ),
            // a log has no reader: any text is accepted
            (DataFile::OverlayLog(1), b"cut li".to_vec()),
        ] {
            assert_eq!(
                folder.check(&file, &bytes),
                Ok(CheckedContent::Other),
                "{file:?}"
            );
        }
        let text = r#"{"version":1,"startedAt":1,"finds":[],"snapshot":{"items":["id:00000012"],"runeCounts":{}}}"#;
        assert_eq!(
            folder.check(&DataFile::DatedCollection(WARLOCK), text.as_bytes()),
            json_collection_store::dated_of(text).map(CheckedContent::DatedCollection)
        );
    }

    #[tag(unit)]
    #[test]
    fn the_dated_collection_is_read_set_aside_and_deleted_from_the_folder_of_the_collections() {
        let (dir, folder) = folder();
        assert_eq!(folder.dated(WARLOCK), LoadedDatedCollection::Absent);
        let to = dir.path().join("set-aside/dated.json");
        assert!(
            !folder
                .set_aside_dated(WARLOCK, &to)
                .expect("nothing to set aside")
        );
        let text =
            r#"{"version":1,"startedAt":1,"finds":[],"snapshot":{"items":[],"runeCounts":{}}}"#;
        write(dir.path(), "collection/rotw-dated.json", text.as_bytes());
        assert_eq!(
            folder.dated(WARLOCK),
            LoadedDatedCollection::Kept(json_collection_store::dated_of(text).expect("read"))
        );
        assert!(folder.set_aside_dated(WARLOCK, &to).expect("set aside"));
        assert_eq!(fs::read(&to).expect("read"), text.as_bytes());
        assert!(folder.delete_dated(WARLOCK).expect("deleted"));
        assert!(!dir.path().join("collection/rotw-dated.json").exists());
        assert!(!folder.delete_dated(WARLOCK).expect("nothing to delete"));
        // the file set aside stays
        assert_eq!(fs::read(&to).expect("read"), text.as_bytes());
    }

    #[tag(unit)]
    #[test]
    fn a_file_its_reader_refuses_is_refused_with_its_reason() {
        let (_dir, folder) = folder();
        let list = DataFile::FavouriteList {
            mode: WARLOCK,
            file: "Runes.json".to_owned(),
        };
        let collection = DataFile::Collection(WARLOCK);
        let dated = DataFile::DatedCollection(WARLOCK);
        let trophies = DataFile::Trophies(WARLOCK);
        for (file, bytes, reason) in [
            (&DataFile::Settings, "[]".as_bytes(), "not a JSON object"),
            (&DataFile::Settings, b"\xff{}", "invalid utf-8 sequence of 1 bytes from index 0"),
            (&collection, br#"{"version":2,"startedAt":1,"finds":[]}"#, "unsupported version 2"),
            (&collection, br#"{"version":1,"startedAt":1,"finds":[{"key":"r01","foundAt":1,"origin":"scan","novelty":true},{"key":"r01","foundAt":1,"origin":"scan","novelty":true}]}"#, "the find r01 is written twice"),
            (&dated, br#"{"version":1,"startedAt":1,"finds":[],"snapshot":{"items":["x"],"runeCounts":{}}}"#, "not an item identity: x"),
            (&dated, br#"{"version":2}"#, "unsupported version 2"),
            (&trophies, br#"{"version":1,"trophies":[{"startedAt":1,"endedAt":2,"finds":[]},{"startedAt":1,"endedAt":3,"finds":[]}]}"#, "the trophy started at 1 is written twice"),
            (&trophies, br#"{"version":1}"#, "missing field `trophies`"),
            (&list, br#"{"version":1,"name":"Runes"}"#, "missing field `entries`"),
            (&DataFile::ScanHistory, b"{}", "unsupported version null"),
            (&DataFile::BackupHistory, br#"{"version":1,"runs":3}"#, "invalid type: integer `3`, expected a sequence"),
        ] {
            assert_eq!(folder.check(file, bytes), Err(reason.to_owned()), "{file:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_file_exists_once_written_through_a_temporary_file_its_folders_created() {
        let (dir, folder) = folder();
        let list = DataFile::FavouriteList {
            mode: GameMode::new(Expansion, true),
            file: "Runes.json".to_owned(),
        };
        assert!(!folder.exists(&list));
        folder.write(&list, b"first").expect("written");
        folder.write(&list, b"second").expect("replaced");
        assert!(folder.exists(&list));
        let written = dir.path().join("favourites/expansion-hardcore");
        assert_eq!(
            fs::read(written.join("Runes.json")).expect("read"),
            b"second"
        );
        let names: Vec<_> = fs::read_dir(written)
            .expect("listed")
            .map(|entry| entry.expect("an entry").file_name())
            .collect();
        assert_eq!(names, ["Runes.json"]);
    }

    #[tag(unit)]
    #[test]
    fn the_trophies_are_read_and_replaced_in_the_folder_of_the_collections() {
        let (dir, folder) = folder();
        assert_eq!(folder.trophies(WARLOCK), Ok(vec![]));
        let trophy = |start: i64| {
            Trophy::restore(
                Timestamp::from_millis(start),
                Timestamp::from_millis(start + 1),
                BTreeMap::new(),
            )
        };
        folder
            .write_trophies(WARLOCK, &[trophy(5), trophy(1)])
            .expect("written");
        assert_eq!(
            fs::read_to_string(dir.path().join("collection/rotw-trophies.json")).expect("read"),
            concat!(
                r#"{"version":1,"trophies":[{"startedAt":1,"endedAt":2,"finds":[]},"#,
                r#"{"startedAt":5,"endedAt":6,"finds":[]}]}"#
            )
        );
        assert_eq!(folder.trophies(WARLOCK), Ok(vec![trophy(1), trophy(5)]));
        write(dir.path(), "collection/rotw-hardcore-trophies.json", b"{");
        let hardcore = GameMode::new(Warlock, true);
        let reason = folder.trophies(hardcore).expect_err("unreadable");
        assert!(reason.contains("rotw-hardcore-trophies.json"), "{reason}");
    }

    #[tag(unit)]
    #[test]
    fn a_write_that_fails_leaves_no_temporary_file() {
        let (dir, folder) = folder();
        // a folder in place of the file
        fs::create_dir_all(dir.path().join("history/scans.json")).expect("folder");
        assert!(folder.write(&DataFile::ScanHistory, b"{}").is_err());
        let names: Vec<_> = fs::read_dir(dir.path().join("history"))
            .expect("listed")
            .map(|entry| entry.expect("an entry").file_name())
            .collect();
        assert_eq!(names, ["scans.json"]);
        // a folder that cannot be created: a file in its place
        write(dir.path(), "collection", b"not a folder");
        assert!(folder.write(&DataFile::Collection(WARLOCK), b"{}").is_err());
        assert!(folder.write_trophies(WARLOCK, &[]).is_err());
    }

    /// `zip`, a zip of one entry, whose size once inflated is declared to be `size`, in its
    /// local header and in its central directory.
    fn declaring(mut zip: Vec<u8>, size: u32) -> Vec<u8> {
        let central = zip
            .windows(4)
            .rposition(|window| window == b"PK\x01\x02")
            .expect("the central directory");
        zip[22..26].copy_from_slice(&size.to_le_bytes());
        zip[central + 24..central + 28].copy_from_slice(&size.to_le_bytes());
        zip
    }

    #[tag(unit)]
    #[test]
    fn a_zip_of_more_entries_than_its_bound_is_refused() {
        let bounds = Bounds {
            entries: 2,
            bytes: 100,
        };
        let two = zip_of(&[("a", b"1"), ("b", b"2")]);
        assert_eq!(
            unzip_within(&two, bounds).map(|entries| entries.len()),
            Ok(2)
        );

        let three = zip_of(&[("a", b"1"), ("b", b"2"), ("c", b"3")]);

        assert_eq!(
            unzip_within(&three, bounds).err(),
            Some("the zip holds more than 2 entries".to_owned())
        );
    }

    #[tag(unit)]
    #[test]
    fn a_zip_whose_entries_inflate_beyond_their_bound_is_refused() {
        let bounds = Bounds {
            entries: 10,
            bytes: 10,
        };
        let ten = zip_of(&[("a", &[0; 6]), ("b", &[0; 4])]);
        assert!(unzip_within(&ten, bounds).is_ok());

        let eleven = zip_of(&[("a", &[0; 6]), ("b", &[0; 5])]);

        assert_eq!(
            unzip_within(&eleven, bounds).err(),
            Some("the zip inflates to more than 10 bytes".to_owned())
        );
    }

    #[tag(unit)]
    #[test]
    fn entries_without_a_declared_size_are_bounded_while_they_are_read() {
        let bounds = Bounds {
            entries: 10,
            bytes: 10,
        };
        // a zip written as a stream: the sizes of its entries follow their data
        let streamed = |sizes: &[usize]| {
            let mut zip = ZipWriter::new_stream(Vec::new());
            for (index, size) in sizes.iter().enumerate() {
                zip.start_file(format!("{index}"), SimpleFileOptions::default())
                    .expect("a file");
                zip.write_all(&vec![0; *size]).expect("written");
            }
            zip.finish().expect("a zip").into_inner()
        };
        assert_eq!(
            unzip_within(&streamed(&[6, 4]), bounds).map(|entries| entries.len()),
            Ok(2)
        );

        assert_eq!(
            unzip_within(&streamed(&[6, 5]), bounds).err(),
            Some("the zip inflates to more than 10 bytes".to_owned())
        );
    }

    #[tag(unit)]
    #[test]
    fn a_zip_that_declares_more_than_its_bound_is_refused_before_inflating() {
        let bounds = Bounds {
            entries: 10,
            bytes: 10,
        };
        let declared = declaring(zip_of(&[("a", b"small")]), 11);

        assert_eq!(
            unzip_within(&declared, bounds).err(),
            Some("the zip inflates to more than 10 bytes".to_owned())
        );
    }

    #[tag(unit)]
    #[test]
    fn an_entry_that_inflates_beyond_its_declared_size_is_bounded_all_the_same() {
        let bounds = Bounds {
            entries: 10,
            bytes: 10,
        };
        let lying = declaring(zip_of(&[("a", &[0; 1000])]), 1);

        assert!(unzip_within(&lying, bounds).is_err());
    }

    #[tag(unit)]
    #[test]
    fn the_zip_of_an_import_holds_10000_entries_and_256_mib_inflated_at_most() {
        assert_eq!(
            (IMPORT_BOUNDS.entries, IMPORT_BOUNDS.bytes),
            (10_000, 268_435_456)
        );
    }
}
