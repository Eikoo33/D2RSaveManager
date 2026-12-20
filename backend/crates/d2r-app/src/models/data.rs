//! What the import of the data answers: the inspection of a zip before the import, and the
//! files the import replaced.

use d2r_core::game_mode::GameMode;
use serde::Serialize;

use crate::models::collection::CollectionState;
use crate::time::timestamp::Timestamp;

/// What a zip of an export holds, compared with the data folder (`POST
/// /api/data/import/inspect`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DataImportInspection {
    /// When the export was written.
    pub exported_at: Timestamp,
    /// The version of the application that wrote it.
    pub application_version: String,
    /// The zip holds the settings.
    pub settings: bool,
    /// The collections of the zip, in its order.
    pub collections: Vec<ImportedCollection>,
    /// The favourite lists of the zip, in its order.
    pub favourite_lists: Vec<ImportedFavouriteList>,
    /// The histories of the zip, in its order.
    pub histories: Vec<ImportedHistory>,
}

/// A collection of the zip, and the one of its mode in the data folder that it would replace.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedCollection {
    /// Its game mode.
    pub mode: GameMode,
    /// When it was started.
    pub started_at: Timestamp,
    /// Its number of finds among the entries of the catalogue of its mode, as the Collection
    /// tab counts them.
    pub found: usize,
    /// The collection of that mode in the data folder.
    pub current: CurrentCollection,
}

/// The collection of a mode in the data folder.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentCollection {
    /// Started, not started, or kept but unreadable.
    pub state: CollectionState,
    /// When it was started, none unless it is started.
    pub started_at: Option<Timestamp>,
    /// Its number of finds, as for [`ImportedCollection::found`], none unless it is started.
    pub found: Option<usize>,
}

/// A favourite list of the zip.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedFavouriteList {
    /// Its game mode.
    pub mode: GameMode,
    /// Its name: the name of its file without the extension.
    pub name: String,
    /// The data folder holds a list of that file, which the import replaces.
    pub exists: bool,
}

/// A history of the zip.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedHistory {
    /// Which history.
    pub history: HistoryKind,
    /// The data folder holds that history, which the import replaces.
    pub exists: bool,
}

/// The two histories of the data folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum HistoryKind {
    /// The history of the scans, `history/scans.json`.
    Scans,
    /// The history of the backups, `history/backups.json`.
    Backups,
}

/// What an import replaced (`POST /api/data/import`): the number of files of each kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DataImportResult {
    /// The settings were replaced.
    pub settings: bool,
    /// Number of collections replaced.
    pub collections: usize,
    /// Number of favourite lists written.
    pub favourite_lists: usize,
    /// Number of histories replaced.
    pub histories: usize,
}
