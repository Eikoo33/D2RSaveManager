//! Port to the data folder as a whole, for the export and the import of the data: the files an
//! export holds, read as they are on the disk, the zip that holds them, and for an import, its
//! entries, its manifest, the check of each file by the reader of its kind and its write; the
//! adapter lives in `d2r-infra`.

use std::io;
use std::path::Path;

use d2r_core::game_mode::GameMode;
use d2r_core::save_files::validate_windows_name;
use thiserror::Error;

use crate::collection::dated_collection::DatedCollection;
use crate::collection::dated_store::LoadedDatedCollection;
use crate::collection::mode_collection::Collection;
use crate::collection::trophy::Trophy;
use crate::logs::{OVERLAY_LOG, log_file_name};
use crate::time::timestamp::Timestamp;

/// A file of the data folder that an export of the data holds, named by its kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DataFile {
    /// `settings.json`.
    Settings,
    /// `collection/<mode>.json`: the collection of a game mode.
    Collection(GameMode),
    /// `collection/<mode>-dated.json`: the dated collection of a game mode.
    DatedCollection(GameMode),
    /// `collection/<mode>-trophies.json`: the trophies of a game mode.
    Trophies(GameMode),
    /// `favourites/<mode>/<file>`: a favourite list of a game mode.
    FavouriteList {
        /// The game mode of the list.
        mode: GameMode,
        /// The name of its file, extension included.
        file: String,
    },
    /// `history/scans.json`.
    ScanHistory,
    /// `history/backups.json`.
    BackupHistory,
    /// `logs/d2r-overlay.log` (0), or a rolled one, `logs/d2r-overlay.<number>.log`: the log of
    /// the overlay. An export holds it, an import never writes it.
    OverlayLog(usize),
}

impl DataFile {
    /// Its path in the data folder and in the zip of an export, the folders separated by `/`.
    pub fn path(&self) -> String {
        match self {
            DataFile::Settings => "settings.json".to_owned(),
            DataFile::Collection(mode) => collection_path(*mode, ""),
            DataFile::DatedCollection(mode) => collection_path(*mode, DATED_SUFFIX),
            DataFile::Trophies(mode) => collection_path(*mode, TROPHIES_SUFFIX),
            DataFile::FavouriteList { mode, file } => {
                format!("{}/{file}", DataFile::favourites_folder(*mode))
            }
            DataFile::ScanHistory => "history/scans.json".to_owned(),
            DataFile::BackupHistory => "history/backups.json".to_owned(),
            DataFile::OverlayLog(number) => {
                format!("logs/{}", log_file_name(OVERLAY_LOG, *number))
            }
        }
    }

    /// The game mode of a collection, a dated collection or trophies; none for another file.
    pub(crate) fn collection_mode(&self) -> Option<GameMode> {
        match self {
            DataFile::Collection(mode)
            | DataFile::DatedCollection(mode)
            | DataFile::Trophies(mode) => Some(*mode),
            _ => None,
        }
    }

    /// The file of the data folder at `path` in the zip of an export, its folders separated by
    /// `/`; none for any other path (another file or folder, a folder entry, an absolute path,
    /// `..`, a backslash, a favourite list whose file name Windows refuses).
    pub fn parse(path: &str) -> Option<DataFile> {
        let file = match path.split('/').collect::<Vec<_>>()[..] {
            ["settings.json"] => DataFile::Settings,
            ["collection", name] => collection_file(name.strip_suffix(".json")?)?,
            ["favourites", folder, file] => DataFile::FavouriteList {
                mode: mode_of(folder)?,
                file: list_file(file)?.to_owned(),
            },
            ["history", "scans.json"] => DataFile::ScanHistory,
            ["history", "backups.json"] => DataFile::BackupHistory,
            ["logs", name] => overlay_log(name)?,
            _ => return None,
        };
        Some(file)
    }

    /// The path of the folder of the favourite lists of `mode` in the data folder,
    /// `favourites/<mode>`.
    pub fn favourites_folder(mode: GameMode) -> String {
        format!("favourites/{}", mode_folder(mode))
    }
}

/// What follows the name of a game mode in the name of the file of its dated collection.
const DATED_SUFFIX: &str = "-dated";

/// What follows the name of a game mode in the name of the file of its trophies.
const TROPHIES_SUFFIX: &str = "-trophies";

/// The path of the file of the folder `collection` named after `mode` then `suffix`.
fn collection_path(mode: GameMode, suffix: &str) -> String {
    format!("collection/{}{suffix}.json", mode_folder(mode))
}

/// The file of the folder `collection` whose name, without `.json`, is `name`: the global
/// collection, the dated collection or the trophies of a game mode.
fn collection_file(name: &str) -> Option<DataFile> {
    if let Some(mode) = mode_of(name) {
        return Some(DataFile::Collection(mode));
    }
    if let Some(mode) = name.strip_suffix(DATED_SUFFIX) {
        return mode_of(mode).map(DataFile::DatedCollection);
    }
    mode_of(name.strip_suffix(TROPHIES_SUFFIX)?).map(DataFile::Trophies)
}

/// The log of the overlay whose file is exactly `name` in the folder `logs`.
fn overlay_log(name: &str) -> Option<DataFile> {
    let number = match name.strip_prefix(OVERLAY_LOG)?.strip_suffix(".log")? {
        "" => 0,
        rolled => rolled.strip_prefix('.')?.parse().ok()?,
    };
    // `.0.log`, `.01.log` and `.+1.log` are not names of a rolled file
    (log_file_name(OVERLAY_LOG, number) == name).then_some(DataFile::OverlayLog(number))
}

/// The name of `mode` in the paths of the data folder: the key of its kind of game, followed
/// by `-hardcore` for a hardcore mode (`rotw`, `expansion-hardcore`).
fn mode_folder(mode: GameMode) -> String {
    let hardcore = if mode.hardcore { "-hardcore" } else { "" };
    format!("{}{hardcore}", mode.game_kind.key())
}

/// The game mode whose name in the paths of the data folder is `name` (see [`mode_folder`]).
fn mode_of(name: &str) -> Option<GameMode> {
    GameMode::ALL
        .into_iter()
        .find(|mode| mode_folder(*mode) == name)
}

/// `file` if it can be the file of a favourite list: a name Windows accepts, followed by
/// `.json` (regardless of case).
fn list_file(file: &str) -> Option<&str> {
    let (name, extension) = file.rsplit_once('.')?;
    (extension.eq_ignore_ascii_case("json") && validate_windows_name(name).is_ok()).then_some(file)
}

/// A file of the data folder and its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataFileBytes {
    /// The file.
    pub file: DataFile,
    /// Its bytes, as they are on the disk.
    pub bytes: Vec<u8>,
}

/// A file of the data folder that cannot be read. Its `Display` is an English text for the
/// logs.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("{path}: {reason}")]
pub struct UnreadableDataFile {
    /// Its path in the data folder (see [`DataFile::path`]), or that of its folder.
    pub path: String,
    /// Why it cannot be read.
    pub reason: String,
}

/// What an export of the data reads from the data folder.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExportedFiles {
    /// The files read, with their bytes.
    pub files: Vec<DataFileBytes>,
    /// The logs of the overlay that cannot be read, left out of `files`.
    pub unreadable_logs: Vec<UnreadableDataFile>,
}

/// What the manifest of an export says, besides the version of its format.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    /// The version of the application that wrote the export.
    pub application_version: String,
    /// When the export was written.
    pub exported_at: Timestamp,
}

/// An entry of a zip: its name, as the zip writes it, and its bytes (none for a folder).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZipEntry {
    /// Its name in the zip, the folders separated by `/`.
    pub name: String,
    /// Its bytes, uncompressed.
    pub bytes: Vec<u8>,
}

/// What a file of an import holds, once read by the reader of its kind, as far as the import
/// needs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckedContent {
    /// The collection of a game mode.
    Collection(Collection),
    /// The dated collection of a game mode.
    DatedCollection(DatedCollection),
    /// The trophies of a game mode, sorted by start date.
    Trophies(Vec<Trophy>),
    /// The settings, a favourite list or a history.
    Other,
}

impl CheckedContent {
    /// The collection it holds, if it holds one.
    pub(crate) fn collection(&self) -> Option<&Collection> {
        match self {
            CheckedContent::Collection(collection) => Some(collection),
            _ => None,
        }
    }

    /// The dated collection it holds, if it holds one.
    pub(crate) fn dated_collection(&self) -> Option<&DatedCollection> {
        match self {
            CheckedContent::DatedCollection(dated) => Some(dated),
            _ => None,
        }
    }

    /// The trophies it holds, if it holds some.
    pub(crate) fn trophies(&self) -> Option<&[Trophy]> {
        match self {
            CheckedContent::Trophies(trophies) => Some(trophies),
            _ => None,
        }
    }
}

/// The data folder, as the export and the import of the data read and write it.
pub trait DataFolder {
    /// Every file of the data folder that an export holds, with its bytes as they are on the
    /// disk: `settings.json`, the collection, the dated collection and the trophies of each
    /// game mode, the favourite lists of each game mode, the two histories and the logs of the
    /// overlay (the current one, then the rolled ones from 1 up to the first missing number), each
    /// only when it exists. A log of the overlay that cannot be read is told apart; the first
    /// other file that cannot be read is the error.
    fn exported_files(&self) -> Result<ExportedFiles, UnreadableDataFile>;

    /// The bytes of the zip holding the manifest `manifest` and `files`, each at its path.
    fn zip(&self, manifest: &Manifest, files: &[DataFileBytes]) -> Vec<u8>;

    /// The entries of the zip `zip`, in its order, folders included; why it cannot be read
    /// otherwise.
    fn unzip(&self, zip: &[u8]) -> Result<Vec<ZipEntry>, String>;

    /// The manifest of an export, read from the bytes of its `manifest.json`; why it is not the
    /// manifest of an export of version 1 otherwise.
    fn read_manifest(&self, bytes: &[u8]) -> Result<Manifest, String>;

    /// What `bytes` hold as the content of `file`, read by the reader of its kind (the one the
    /// application reads that file with); why that reader refuses them otherwise, a newer
    /// version of its format included.
    fn check(&self, file: &DataFile, bytes: &[u8]) -> Result<CheckedContent, String>;

    /// Whether `file` exists in the data folder.
    fn exists(&self, file: &DataFile) -> bool;

    /// Writes `bytes` as `file`, its folders created, through a temporary file of its folder
    /// renamed over it.
    fn write(&self, file: &DataFile, bytes: &[u8]) -> io::Result<()>;

    /// The trophies of `mode` in the data folder, sorted by start date, none when it has no
    /// file of trophies; why they cannot be read otherwise.
    fn trophies(&self, mode: GameMode) -> Result<Vec<Trophy>, String>;

    /// Writes `trophies` as the trophies of `mode`, replacing those of the data folder, whole
    /// or not at all.
    fn write_trophies(&self, mode: GameMode, trophies: &[Trophy]) -> io::Result<()>;

    /// The dated collection of `mode` in the data folder.
    fn dated(&self, mode: GameMode) -> LoadedDatedCollection;

    /// Copies the file of the dated collection of `mode`, as it is (readable or not), to the
    /// new file `to`, creating its folders; refused with
    /// `io::ErrorKind::AlreadyExists` when `to` exists. Whether there was a file
    /// to copy.
    fn set_aside_dated(&self, mode: GameMode, to: &Path) -> io::Result<bool>;

    /// Deletes the file of the dated collection of `mode`, readable or not. Whether there was
    /// one.
    fn delete_dated(&self, mode: GameMode) -> io::Result<bool>;
}

#[cfg(test)]
mod tests {
    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind::{Expansion, Warlock};
    use d2r_test_tag::tag;

    use super::DataFile;

    #[tag(unit)]
    #[test]
    fn each_file_has_the_path_it_has_in_the_data_folder() {
        let paths = [
            DataFile::Settings,
            DataFile::Collection(GameMode::new(Warlock, false)),
            DataFile::Collection(GameMode::new(Expansion, true)),
            DataFile::DatedCollection(GameMode::new(Warlock, false)),
            DataFile::Trophies(GameMode::new(Expansion, true)),
            DataFile::FavouriteList {
                mode: GameMode::new(Warlock, true),
                file: "Runes.json".to_owned(),
            },
            DataFile::FavouriteList {
                mode: GameMode::new(Expansion, false),
                file: "Gloves.JSON".to_owned(),
            },
            DataFile::ScanHistory,
            DataFile::BackupHistory,
            DataFile::OverlayLog(0),
            DataFile::OverlayLog(2),
        ]
        .map(|file| file.path());
        assert_eq!(
            paths,
            [
                "settings.json",
                "collection/rotw.json",
                "collection/expansion-hardcore.json",
                "collection/rotw-dated.json",
                "collection/expansion-hardcore-trophies.json",
                "favourites/rotw-hardcore/Runes.json",
                "favourites/expansion/Gloves.JSON",
                "history/scans.json",
                "history/backups.json",
                "logs/d2r-overlay.log",
                "logs/d2r-overlay.2.log",
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_paths_of_an_export_are_parsed_back_into_their_files() {
        for file in [
            DataFile::Settings,
            DataFile::Collection(GameMode::new(Warlock, false)),
            DataFile::Collection(GameMode::new(Expansion, true)),
            DataFile::DatedCollection(GameMode::new(Warlock, true)),
            DataFile::DatedCollection(GameMode::new(Expansion, false)),
            DataFile::Trophies(GameMode::new(Warlock, false)),
            DataFile::Trophies(GameMode::new(Expansion, true)),
            DataFile::FavouriteList {
                mode: GameMode::new(Warlock, true),
                file: "Runes.json".to_owned(),
            },
            DataFile::FavouriteList {
                mode: GameMode::new(Expansion, false),
                file: "Gloves & rings.JSON".to_owned(),
            },
            DataFile::ScanHistory,
            DataFile::BackupHistory,
            DataFile::OverlayLog(0),
            DataFile::OverlayLog(1),
            DataFile::OverlayLog(12),
        ] {
            assert_eq!(DataFile::parse(&file.path()), Some(file));
        }
    }

    #[tag(unit)]
    #[test]
    fn any_other_path_is_no_file_of_the_data_folder() {
        for path in [
            "",
            "manifest.json",
            "settings.json/",
            "Settings.json",
            "/settings.json",
            "C:/settings.json",
            "./settings.json",
            "move-buffer-rotw.json",
            "known_hosts",
            "collection/",
            "collection/rotw.json.tmp",
            "collection/warlock.json",
            "collection/rotw/x.json",
            "collection/rotw-dated.json.tmp",
            "collection/-dated.json",
            "collection/warlock-dated.json",
            "collection/rotw-hardcore-dated-trophies.json",
            "collection/rotw-trophies-dated.json",
            "collection/rotw-Dated.json",
            "collection/dated.json",
            "collection/trophies.json",
            "collection\\rotw.json",
            "favourites/",
            "favourites/rotw/",
            "favourites/Runes.json",
            "favourites/warlock-hardcore/Runes.json",
            "favourites/rotw/Runes.txt",
            "favourites/rotw/Runes",
            "favourites/rotw/../settings.json",
            "favourites/rotw/a/Runes.json",
            "favourites/rotw/a\\Runes.json",
            "favourites/rotw/CON.json",
            "favourites/rotw/a?.json",
            "favourites/rotw/.json",
            "history/",
            "history/other.json",
            "history/scans.json/x",
            "logs/",
            "logs/d2r-save-manager.log",
            "logs/d2r-overlay",
            "logs/d2r-overlay.lock",
            "logs/d2r-overlay.0.log",
            "logs/d2r-overlay.01.log",
            "logs/d2r-overlay.+1.log",
            "logs/d2r-overlay.x.log",
            "logs/d2r-overlay1.log",
            "logs/D2R-overlay.log",
            "logs/old/d2r-overlay.log",
            "d2r-overlay.log",
            "set-aside/20261220/Eikar-101500/Eikar.d2s",
        ] {
            assert_eq!(DataFile::parse(path), None, "{path}");
        }
    }
}
