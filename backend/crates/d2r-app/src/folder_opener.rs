//! A folder opened in the file explorer of Windows (`FolderOpener` port): the folder of the logs
//! and the folders of the backups. The adapter lives in the assembly (`d2r-server`).

use std::path::Path;
use std::sync::Arc;

/// Opens a folder for the user.
pub trait FolderOpener {
    /// Opens `folder` in the file explorer, created first if it is missing, without waiting.
    fn open(&self, folder: &Path);
}

/// An opener shared between several services opens like the opener.
impl<T: FolderOpener + ?Sized> FolderOpener for Arc<T> {
    fn open(&self, folder: &Path) {
        (**self).open(folder);
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use d2r_test_tag::tag;

    use super::FolderOpener;
    use crate::testing::folder_opener::FakeFolderOpener;

    #[tag(unit)]
    #[test]
    fn a_shared_opener_opens_like_the_opener() {
        let opener = Arc::new(FakeFolderOpener::default());
        let shared: Arc<dyn FolderOpener> = opener.clone();
        shared.open(Path::new(r"C:\data\logs"));
        assert_eq!(opener.opened(), [Path::new(r"C:\data\logs")]);
    }
}
