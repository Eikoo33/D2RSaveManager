//! The data folder as a whole (`DataFolder` port), for the export of the data: the files an
//! export holds, read from the disk as they are, and the zip that holds them with its
//! manifest, `manifest.json`.
//!
//! The stores write each file through a temporary file then rename it: a file read here is
//! always whole, the old one or the new one. Their temporary files (`.tmp`, `.renamed`) are
//! left out.

use std::fs;
use std::io::{self, Cursor, Write};
use std::path::{Path, PathBuf};

use d2r_app::data::data_folder::{
    DataFile, DataFileBytes, DataFolder, Manifest, UnreadableDataFile,
};
use d2r_app::time::timestamp::Timestamp;
use d2r_core::game_mode::GameMode;
use serde::Serialize;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

/// Name of the manifest at the root of the zip.
const MANIFEST: &str = "manifest.json";

/// What the manifest says the zip is: an export of the data of the application.
const FORMAT: &str = "d2r-save-manager-data";

/// Version of the format of the export.
const VERSION: u32 = 1;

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
    fn exported_files(&self) -> Result<Vec<DataFileBytes>, UnreadableDataFile> {
        let mut candidates = vec![DataFile::Settings];
        candidates.extend(GameMode::ALL.map(DataFile::Collection));
        for mode in GameMode::ALL {
            candidates.extend(self.favourite_lists(mode)?);
        }
        candidates.extend([DataFile::ScanHistory, DataFile::BackupHistory]);
        candidates
            .into_iter()
            .filter_map(|file| self.read(file).transpose())
            .collect()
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
}

/// Writes the entry `name` holding `bytes` into `zip`, deflated.
fn entry(zip: &mut ZipWriter<Cursor<Vec<u8>>>, name: &str, bytes: &[u8]) {
    zip.start_file(name, SimpleFileOptions::default())
        .expect("a path of the data folder, once in the zip");
    zip.write_all(bytes).expect("a zip in memory");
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

#[cfg(test)]
mod tests {
    use std::fs::{self, OpenOptions};
    use std::io::{Cursor, Read};
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::Path;

    use d2r_app::data::data_folder::{
        DataFile, DataFileBytes, DataFolder, Manifest, UnreadableDataFile,
    };
    use d2r_app::time::timestamp::Timestamp;
    use d2r_core::game_mode::GameKind::{Expansion, Warlock};
    use d2r_core::game_mode::GameMode;
    use tempfile::TempDir;
    use zip::{CompressionMethod, ZipArchive};

    use super::FsDataFolder;

    /// Writes `content` at `path` of the data folder `dir`, its folders created.
    fn write(dir: &Path, path: &str, content: &[u8]) {
        let file = dir.join(path);
        fs::create_dir_all(file.parent().expect("a folder")).expect("folder");
        fs::write(file, content).expect("written");
    }

    /// The files the export of `dir` holds.
    fn exported(dir: &Path) -> Vec<DataFileBytes> {
        FsDataFolder::new(dir).exported_files().expect("readable")
    }

    #[test]
    fn an_empty_data_folder_exports_nothing() {
        let dir = TempDir::new().expect("temporary folder");
        assert_eq!(exported(dir.path()), []);
    }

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
            "collection/rotw.json",
            "settings.json",
        ] {
            write(dir.path(), path, path.as_bytes());
        }

        let files = FsDataFolder::new(dir.path())
            .exported_files()
            .expect("readable");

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
                file(DataFile::Collection(GameMode::new(Expansion, false))),
                file(list(GameMode::new(Warlock, false), "Gloves.JSON")),
                file(list(GameMode::new(Warlock, false), "Runes.json")),
                file(list(GameMode::new(Expansion, true), "Rings.json")),
                file(DataFile::ScanHistory),
                file(DataFile::BackupHistory),
            ]
        );
    }

    #[test]
    fn the_buffer_the_versions_set_aside_the_logs_and_the_other_files_are_left_out() {
        let dir = TempDir::new().expect("temporary folder");
        for path in [
            "move-buffer-rotw.json",
            "set-aside/20261220/Eikar-101500/Eikar.d2s",
            "logs/d2r-save-manager.log",
            "d2r-save-manager.lock",
            "known_hosts",
            "settings.json.tmp",
            "collection/rotw.json.tmp",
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

        let Err(UnreadableDataFile { path, reason }) = refused else {
            panic!("exported: {refused:?}");
        };
        assert_eq!(path, "history/scans.json");
        assert!(reason.contains("os error 32"), "{reason}");
    }

    #[test]
    fn a_folder_of_favourite_lists_that_cannot_be_listed_fails_the_export_with_its_path() {
        let dir = TempDir::new().expect("temporary folder");
        // a file in place of the folder of the lists of Reign of the Warlock, softcore
        write(dir.path(), "favourites/rotw", b"not a folder");

        let refused = FsDataFolder::new(dir.path()).exported_files();

        let Err(UnreadableDataFile { path, .. }) = refused else {
            panic!("exported: {refused:?}");
        };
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
}
