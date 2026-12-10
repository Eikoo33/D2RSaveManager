//! Port to the files of the histories of the scans and of the copies (one file each, in the
//! data folder; the adapter lives in `d2r-infra`), and the page of a history read by the API.

use std::io;

use serde::Serialize;

use crate::history::backup_history::BackupHistoryData;
use crate::history::scan_history::ScanHistoryData;

/// Access to the files of the histories. Each history is read and written whole; an absent
/// file is an empty history.
pub trait HistoryStore {
    /// The history of the scans, none if its file is absent; why it cannot be read otherwise.
    fn load_scans(&self) -> Result<Option<ScanHistoryData>, String>;

    /// Writes the history of the scans.
    fn save_scans(&self, history: &ScanHistoryData) -> io::Result<()>;

    /// The history of the copies, none if its file is absent; why it cannot be read otherwise.
    fn load_backups(&self) -> Result<Option<BackupHistoryData>, String>;

    /// Writes the history of the copies.
    fn save_backups(&self, history: &BackupHistoryData) -> io::Result<()>;
}

/// A page of a history (port of `RunPage`): `items` from the most recent, `total` over all
/// the pages.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunPage<T> {
    /// The records of the page, the most recent first.
    pub items: Vec<T>,
    /// Number of records over all the pages.
    pub total: usize,
    /// Number of the page, from 0.
    pub page: u32,
    /// Size of a page.
    pub size: u32,
}

/// The page `page` (0 if negative) of `size` records (brought between 1 and 100) of `runs`,
/// which go from the oldest to the most recent, like `Math.max(0, page)` and `pageSize` of
/// the Java controller.
pub fn page_of<T: Clone>(runs: &[T], page: i32, size: i32) -> RunPage<T> {
    let page = page.max(0).unsigned_abs();
    let size = size.clamp(1, 100).unsigned_abs();
    let skipped = page as usize * size as usize;
    RunPage {
        items: runs
            .iter()
            .rev()
            .skip(skipped)
            .take(size as usize)
            .cloned()
            .collect(),
        total: runs.len(),
        page,
        size,
    }
}

#[cfg(test)]
mod tests {
    use super::{RunPage, page_of};

    #[test]
    fn a_page_holds_the_most_recent_records_first() {
        let runs: Vec<u32> = (1..=45).collect();
        assert_eq!(
            page_of(&runs, 0, 20),
            RunPage {
                items: (26..=45).rev().collect(),
                total: 45,
                page: 0,
                size: 20
            }
        );
        assert_eq!(
            page_of(&runs, 2, 20).items,
            (1..=5).rev().collect::<Vec<_>>()
        );
        assert_eq!(page_of(&runs, 3, 20).items, Vec::<u32>::new());
    }

    #[test]
    fn a_negative_page_is_the_first_and_the_size_is_brought_between_1_and_100() {
        let runs: Vec<u32> = (1..=150).collect();
        let page = page_of(&runs, -1, 500);
        assert_eq!((page.page, page.size, page.items.len()), (0, 100, 100));
        let page = page_of(&runs, 1, 0);
        assert_eq!((page.page, page.size, page.items), (1, 1, vec![149]));
        let page = page_of(&runs, 0, 1);
        assert_eq!(page.items, [150]);
        let page = page_of(&runs, 0, 100);
        assert_eq!(page.items.len(), 100);
    }

    #[test]
    fn a_far_page_is_empty_without_overflow() {
        let page = page_of(&[1, 2, 3], i32::MAX, 100);
        assert_eq!((page.items, page.total), (Vec::new(), 3));
    }

    #[test]
    fn a_page_is_written_in_json_like_the_java() {
        let json = serde_json::to_string(&page_of(&[7], 0, 20)).expect("written");
        assert_eq!(json, r#"{"items":[7],"total":1,"page":0,"size":20}"#);
    }
}
