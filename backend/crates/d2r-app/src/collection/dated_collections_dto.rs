//! The dated collections of the game mode shown, as the selector of the Collection tab lists
//! them: the dated collection in progress and the trophies (Backlog task TASK-86).

use serde::Serialize;

use crate::time::timestamp::Timestamp;

/// The dated collections of the mode shown. While the setting of the dated collections is off,
/// it holds nothing: no dated collection, no trophy.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatedCollections {
    /// Whether the setting of the dated collections is on.
    pub enabled: bool,
    /// The entries of the catalogue of the mode.
    pub total: usize,
    /// The dated collection of the mode.
    pub dated: DatedCollectionSummary,
    /// The trophies, sorted by start date; empty when they cannot be read.
    pub trophies: Vec<TrophyEntry>,
    /// Whether the trophies can be read.
    pub trophies_readable: bool,
}

/// The dated collection of the mode shown.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatedCollectionSummary {
    /// None, in progress, paused, complete or unreadable.
    pub state: DatedCollectionState,
    /// When it started; none when there is none or it cannot be read.
    pub started_at: Option<Timestamp>,
    /// When it was complete; none unless it is complete.
    pub ended_at: Option<Timestamp>,
    /// Its finds of the catalogue; 0 when there is none or it cannot be read.
    pub found: usize,
}

/// State of the dated collection of a mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DatedCollectionState {
    /// The mode has no dated collection: one can start.
    None,
    /// In progress: each scan records its finds.
    InProgress,
    /// Paused while the setting was off: the first scan that reads every save resumes it.
    Paused,
    /// Complete: the next scan keeps it as a trophy.
    Complete,
    /// Kept but cannot be read: it can only be deleted.
    Unreadable,
}

/// A trophy: a dated collection complete, read-only.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrophyEntry {
    /// When its dated collection started: the trophy is asked by this date.
    pub started_at: Timestamp,
    /// When it was complete.
    pub ended_at: Timestamp,
    /// Its finds of the catalogue.
    pub found: usize,
}

/// A dated collection started.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatedCollectionStarted {
    /// When it started.
    pub started_at: Timestamp,
}

/// A dated collection deleted.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatedCollectionDeleted {
    /// Its finds of the catalogue, lost; none when it could not be read.
    pub found: Option<usize>,
    /// The file it was set aside in, its full path as Windows writes it
    /// (`<data folder>\set-aside\YYYYMMDD\dated-collection-<suffix>-HHMMSS.json`, numbered
    /// `-2`, `-3`… when that name is taken); none when it had no file.
    pub set_aside: Option<String>,
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{
        DatedCollectionDeleted, DatedCollectionStarted, DatedCollectionState,
        DatedCollectionSummary, DatedCollections, TrophyEntry,
    };
    use crate::time::timestamp::Timestamp;

    fn json(value: &impl serde::Serialize) -> String {
        serde_json::to_string(value).expect("serializable")
    }

    #[tag(unit)]
    #[test]
    fn the_dated_collections_are_written_in_camel_case() {
        let overview = DatedCollections {
            enabled: true,
            total: 676,
            dated: DatedCollectionSummary {
                state: DatedCollectionState::InProgress,
                started_at: Some(Timestamp::from_millis(5)),
                ended_at: None,
                found: 3,
            },
            trophies: vec![TrophyEntry {
                started_at: Timestamp::from_millis(1),
                ended_at: Timestamp::from_millis(2),
                found: 676,
            }],
            trophies_readable: true,
        };
        assert_eq!(
            json(&overview),
            r#"{"enabled":true,"total":676,"dated":{"state":"inProgress","startedAt":5,"endedAt":null,"found":3},"trophies":[{"startedAt":1,"endedAt":2,"found":676}],"trophiesReadable":true}"#
        );
        let states = [
            DatedCollectionState::None,
            DatedCollectionState::InProgress,
            DatedCollectionState::Paused,
            DatedCollectionState::Complete,
            DatedCollectionState::Unreadable,
        ];
        assert_eq!(
            json(&states),
            r#"["none","inProgress","paused","complete","unreadable"]"#
        );
    }

    #[tag(unit)]
    #[test]
    fn a_start_and_a_deletion_are_written_in_camel_case() {
        assert_eq!(
            json(&DatedCollectionStarted {
                started_at: Timestamp::from_millis(5)
            }),
            r#"{"startedAt":5}"#
        );
        let deleted = DatedCollectionDeleted {
            found: None,
            set_aside: Some(r"C:\data\x.json".to_owned()),
        };
        assert_eq!(
            json(&deleted),
            r#"{"found":null,"setAside":"C:\\data\\x.json"}"#
        );
    }
}
