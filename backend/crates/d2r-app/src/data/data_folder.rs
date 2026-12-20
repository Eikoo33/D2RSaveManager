//! Port to the data folder as a whole, for the export of the data: the files an export holds,
//! read as they are on the disk, and the zip that holds them; the adapter lives in
//! `d2r-infra`.

use d2r_core::game_mode::GameMode;
use thiserror::Error;

use crate::time::timestamp::Timestamp;

/// A file of the data folder that an export of the data holds, named by its kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DataFile {
    /// `settings.json`.
    Settings,
    /// `collection/<mode>.json`: the collection of a game mode.
    Collection(GameMode),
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
}

impl DataFile {
    /// Its path in the data folder and in the zip of an export, the folders separated by `/`.
    pub fn path(&self) -> String {
        match self {
            DataFile::Settings => "settings.json".to_owned(),
            DataFile::Collection(mode) => format!("collection/{}.json", mode_folder(*mode)),
            DataFile::FavouriteList { mode, file } => {
                format!("{}/{file}", DataFile::favourites_folder(*mode))
            }
            DataFile::ScanHistory => "history/scans.json".to_owned(),
            DataFile::BackupHistory => "history/backups.json".to_owned(),
        }
    }

    /// The path of the folder of the favourite lists of `mode` in the data folder,
    /// `favourites/<mode>`.
    pub fn favourites_folder(mode: GameMode) -> String {
        format!("favourites/{}", mode_folder(mode))
    }
}

/// The name of `mode` in the paths of the data folder: the key of its kind of game, followed
/// by `-hardcore` for a hardcore mode (`rotw`, `expansion-hardcore`).
fn mode_folder(mode: GameMode) -> String {
    let hardcore = if mode.hardcore { "-hardcore" } else { "" };
    format!("{}{hardcore}", mode.game_kind.key())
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

/// What the manifest of an export says, besides the version of its format.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    /// The version of the application that wrote the export.
    pub application_version: String,
    /// When the export was written.
    pub exported_at: Timestamp,
}

/// The data folder, as the export of the data reads it.
pub trait DataFolder {
    /// Every file of the data folder that an export holds, with its bytes as they are on the
    /// disk: `settings.json`, the collection of each game mode, the favourite lists of each
    /// game mode and the two histories, each only when it exists; the first one that cannot
    /// be read otherwise.
    fn exported_files(&self) -> Result<Vec<DataFileBytes>, UnreadableDataFile>;

    /// The bytes of the zip holding the manifest `manifest` and `files`, each at its path.
    fn zip(&self, manifest: &Manifest, files: &[DataFileBytes]) -> Vec<u8>;
}

#[cfg(test)]
mod tests {
    use d2r_core::game_mode::GameKind::{Expansion, Warlock};
    use d2r_core::game_mode::GameMode;

    use super::DataFile;

    #[test]
    fn each_file_has_the_path_it_has_in_the_data_folder() {
        let paths = [
            DataFile::Settings,
            DataFile::Collection(GameMode::new(Warlock, false)),
            DataFile::Collection(GameMode::new(Expansion, true)),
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
        ]
        .map(|file| file.path());
        assert_eq!(
            paths,
            [
                "settings.json",
                "collection/rotw.json",
                "collection/expansion-hardcore.json",
                "favourites/rotw-hardcore/Runes.json",
                "favourites/expansion/Gloves.JSON",
                "history/scans.json",
                "history/backups.json",
            ]
        );
    }
}
