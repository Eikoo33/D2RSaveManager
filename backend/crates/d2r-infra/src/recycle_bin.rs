//! The Recycle Bin of Windows (`Trash` port), through the `trash` crate.

use std::path::Path;
use std::thread;

use d2r_app::backup::trash::Trash;

/// Sends files and folders to the Recycle Bin of Windows.
#[derive(Clone, Copy, Debug, Default)]
pub struct RecycleBin;

impl Trash for RecycleBin {
    fn send_to_trash(&self, path: &Path) -> Result<(), String> {
        // COM is set up on a thread of its own, whatever the thread of the caller already did
        // with it, and released when that thread ends
        let mut sent = Ok(());
        thread::scope(|scope| {
            scope.spawn(|| sent = trash::delete(path).map_err(|error| error.to_string()));
        });
        sent
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use d2r_app::backup::trash::Trash;
    use d2r_test_tag::tag;
    use tempfile::TempDir;

    use super::RecycleBin;

    /// Empties from the Recycle Bin what was sent to it from `dir`, so that a test leaves
    /// nothing behind. The folder is recognised by its name, unique: the Recycle Bin may write
    /// its path in long form where the temporary folder has a short one.
    fn purge_sent_from(dir: &Path) {
        let sent: Vec<_> = trash::os_limited::list()
            .expect("listed")
            .into_iter()
            .filter(|item| item.original_parent.file_name() == dir.file_name())
            .collect();
        assert_eq!(sent.len(), 1);
        trash::os_limited::purge_all(sent).expect("purged");
    }

    #[tag(unit)]
    #[test]
    fn a_folder_goes_to_the_recycle_bin_with_everything_it_holds() {
        let dir = TempDir::new().expect("temporary folder");
        let parent = dir.path();
        let backup = parent.join("20261216-ROTW");
        fs::create_dir_all(backup.join("Mules")).expect("folders");
        fs::write(backup.join("Mules").join("Eikar.d2s"), "save").expect("written");
        let other = parent.join("20261215-ROTW");
        fs::create_dir(&other).expect("other backup");
        let sent = RecycleBin.send_to_trash(&backup);
        purge_sent_from(parent);
        assert_eq!(sent, Ok(()));
        assert!(!backup.exists());
        assert!(other.is_dir());
    }

    #[tag(unit)]
    #[test]
    fn an_absent_folder_is_refused_with_its_reason() {
        let dir = TempDir::new().expect("temporary folder");
        let absent = dir.path().join("20261216-ROTW");
        assert!(
            RecycleBin
                .send_to_trash(&absent)
                .is_err_and(|reason| !reason.is_empty())
        );
    }
}
