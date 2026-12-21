//! What the import of the data answers: the inspection of a zip before the import, and the
//! files the import replaced.

use d2r_core::game_mode::GameMode;
use serde::Serialize;

use crate::collection::collection_dto::{CollectionState, DatedOutcome};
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
    /// The dated collections of the zip, in its order.
    pub dated_collections: Vec<ImportedDatedCollection>,
    /// The trophies of the zip, one entry per game mode, in its order.
    pub trophies: Vec<ImportedTrophies>,
}

/// The trophies of a game mode in the zip, compared with those of the data folder.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedTrophies {
    /// Their game mode.
    pub mode: GameMode,
    /// Number of trophies of the zip.
    pub trophies: usize,
    /// Number of them the import adds: those whose start date no trophy of the mode has. Trophies
    /// of the data folder that cannot be read count as none: the import is then refused.
    pub trophies_added: usize,
}

/// A dated collection of the zip, compared with the dated collection in progress of its mode.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedDatedCollection {
    /// Its game mode.
    pub mode: GameMode,
    /// When it was started.
    pub started_at: Option<Timestamp>,
    /// When the dated collection in progress of its mode was started; none when there is none
    /// or when it cannot be read.
    pub current_started_at: Option<Timestamp>,
    /// The dated collection in progress of its mode cannot be read.
    pub current_unreadable: bool,
    /// A trophy of its mode or of the zip has its start date: it is not put back.
    pub already_trophy: bool,
    /// A trophy of the zip has the start date of the dated collection in progress of its mode:
    /// that one was already won, so the import sets it aside and ends it, without a choice.
    pub current_won_as_trophy: bool,
    /// Another dated collection of its mode is in progress, readable or not: the import needs
    /// the choice of the user.
    pub choice_required: bool,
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

/// What an import replaced (`POST /api/data/import`): the number of files of each kind, and what
/// became of each dated collection of the zip.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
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
    /// What became of each dated collection of the zip, in its order, then of each dated
    /// collection in progress that a trophy of the zip ended, the zip holding no dated
    /// collection of its mode.
    pub dated_collections: Vec<DatedImported>,
    /// The trophies added for each game mode whose trophies the zip holds, in its order.
    pub trophies: Vec<TrophiesImported>,
}

/// The trophies an import added to those of a game mode.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrophiesImported {
    /// Their game mode.
    pub mode: GameMode,
    /// Number of trophies of the zip added to those of the mode; 0 when none was new.
    pub trophies_added: usize,
}

/// What an import did with the dated collections of a game mode: the one of the zip, and the
/// one in progress.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatedImported {
    /// Its game mode.
    pub mode: GameMode,
    /// What became of the dated collection of the zip; `none` when the zip holds none.
    pub dated: DatedOutcome,
    /// The file the dated collection in progress was set aside in, its full path as Windows
    /// writes it; none when none was replaced nor ended.
    pub set_aside: Option<String>,
    /// A trophy of the zip has the start date of the dated collection in progress: it was
    /// already won, so it was set aside then removed, or replaced by the one of the zip.
    pub won_as_trophy: bool,
}
