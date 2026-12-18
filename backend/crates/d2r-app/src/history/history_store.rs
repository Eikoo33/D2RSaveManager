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

/// A page of a history: `items` from the most recent, `total` over all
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

/// Size of a page of a history: from 1 to [`PageSize::MAX`] records.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageSize(u32);

impl PageSize {
    /// The smallest size of a page.
    pub const MIN: u32 = 1;
    /// The largest size of a page.
    pub const MAX: u32 = 100;
    /// The size of a page when none is asked for.
    pub const DEFAULT: PageSize = PageSize(20);

    /// A page of `size` records, none if `size` is not from [`PageSize::MIN`] to
    /// [`PageSize::MAX`].
    pub fn new(size: u32) -> Option<PageSize> {
        (Self::MIN..=Self::MAX)
            .contains(&size)
            .then_some(PageSize(size))
    }

    /// The number of records of a page.
    pub fn get(self) -> u32 {
        self.0
    }
}

/// The page `page` of `size` records of `runs`, which go from the oldest to the most recent.
pub fn page_of<T: Clone>(runs: &[T], page: u32, size: PageSize) -> RunPage<T> {
    let size = size.get();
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
    use super::{PageSize, RunPage, page_of};

    /// A page of `size` records.
    fn size(size: u32) -> PageSize {
        PageSize::new(size).expect("a size from 1 to 100")
    }

    #[test]
    fn a_page_holds_the_most_recent_records_first() {
        let runs: Vec<u32> = (1..=45).collect();
        assert_eq!(
            page_of(&runs, 0, size(20)),
            RunPage {
                items: (26..=45).rev().collect(),
                total: 45,
                page: 0,
                size: 20
            }
        );
        assert_eq!(
            page_of(&runs, 2, size(20)).items,
            (1..=5).rev().collect::<Vec<_>>()
        );
        assert_eq!(page_of(&runs, 3, size(20)).items, Vec::<u32>::new());
    }

    #[test]
    fn a_page_size_is_from_1_to_100() {
        assert_eq!(PageSize::new(0), None);
        assert_eq!(PageSize::new(1).map(PageSize::get), Some(1));
        assert_eq!(PageSize::new(100).map(PageSize::get), Some(100));
        assert_eq!(PageSize::new(101), None);
        let runs: Vec<u32> = (1..=150).collect();
        assert_eq!(page_of(&runs, 0, size(1)).items, [150]);
        assert_eq!(page_of(&runs, 1, size(1)).items, [149]);
        assert_eq!(page_of(&runs, 0, size(100)).items.len(), 100);
    }

    #[test]
    fn a_far_page_is_empty_without_overflow() {
        let page = page_of(&[1, 2, 3], u32::MAX, size(100));
        assert_eq!((page.items, page.total), (Vec::new(), 3));
    }

    #[test]
    fn a_page_is_written_in_json_with_its_items_total_page_and_size() {
        let json = serde_json::to_string(&page_of(&[7], 0, size(20))).expect("written");
        assert_eq!(json, r#"{"items":[7],"total":1,"page":0,"size":20}"#);
    }
}
