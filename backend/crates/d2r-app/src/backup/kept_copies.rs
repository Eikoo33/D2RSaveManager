//! Removal of the oldest dated backups after a copy: of each game mode, only the newest dated
//! folders are kept, as many as the setting of the number of backups kept says, and so are
//! those of the dated folders written before the backups by mode (`YYYYMMDD`), a group of their
//! own. The others are deleted for good, without going through the Recycle Bin. Only the folders
//! whose name is exactly a dated folder ([`backup_group`]) are touched.

use std::path::Path;

use d2r_core::game_mode::GameMode;

use crate::backup::BackupTarget;
use crate::backup::copies::backup_group;
use crate::error_chain::ErrorChain;
use crate::save_files::file_name;
use crate::save_store::{EntryKind, SaveStore};

/// Deletes, through `target`, the dated folders of `copies_dir` (listed through `store`) beyond
/// the `kept` newest of their group; 0 keeps them all. The folders named in `written`, those
/// the copy has just written, are never deleted. A folder that cannot be deleted is logged and
/// the others are still deleted; a folder of the copies that is missing deletes nothing, one
/// that cannot be listed is logged and deletes nothing.
pub(crate) fn remove_old_copies(
    store: &dyn SaveStore,
    target: &dyn BackupTarget,
    copies_dir: &Path,
    kept: u32,
    written: &[String],
) {
    if kept == 0 || !store.is_directory(copies_dir) {
        return;
    }
    let entries = match store.list_with_kinds(copies_dir) {
        Ok(entries) => entries,
        Err(error) => {
            tracing::warn!("Older backups not removed: {}", ErrorChain(&error));
            return;
        }
    };
    let dated: Vec<(String, &Path, Option<GameMode>)> = entries
        .iter()
        .filter(|entry| entry.kind == EntryKind::Folder)
        .filter_map(|entry| {
            let name = file_name(&entry.path);
            backup_group(&name).map(|group| (name, entry.path.as_path(), group))
        })
        .collect();
    let mut removed = Vec::new();
    for group in GameMode::ALL.map(Some).into_iter().chain([None]) {
        let mut days: Vec<(&String, &Path)> = dated
            .iter()
            .filter(|(_, _, of)| *of == group)
            .map(|(name, folder, _)| (name, *folder))
            .collect();
        days.sort_by(|a, b| b.0.cmp(a.0));
        for (day, folder) in days.into_iter().skip(kept as usize) {
            if written.contains(day) {
                continue;
            }
            match target.delete_folder(folder) {
                Ok(()) => removed.push(day.as_str()),
                Err(reason) => tracing::warn!(
                    "The older backup {} could not be removed: {reason}",
                    folder.display()
                ),
            }
        }
    }
    if !removed.is_empty() {
        tracing::info!(
            "Older backups removed, the {kept} newest of each game mode kept: {}",
            removed.join(", ")
        );
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use d2r_test_tag::tag;
    use tracing::Level;

    use super::remove_old_copies;
    use crate::testing::backup_target::FakeBackupTarget;
    use crate::testing::disk::FakeDisk;
    use crate::testing::log_capture::captured;

    const COPIES: &str = "copies";

    /// The folder of the copies holding a folder for each of `folders`.
    fn copies(folders: &[&str]) -> FakeDisk {
        folders
            .iter()
            .fold(FakeDisk::default().with_folder(COPIES), |disk, folder| {
                disk.with_folder(&format!("{COPIES}/{folder}"))
            })
    }

    fn paths(folders: &[&str]) -> Vec<PathBuf> {
        folders
            .iter()
            .map(|folder| PathBuf::from(format!("{COPIES}/{folder}")))
            .collect()
    }

    /// Removes the old copies of `disk` into a fake target, keeping `kept`, the folders
    /// `written` just written: the folders deleted, and the logs.
    fn removed(
        disk: &FakeDisk,
        target: &FakeBackupTarget,
        kept: u32,
        written: &[&str],
    ) -> (Vec<PathBuf>, Vec<(Level, String)>) {
        let written: Vec<String> = written.iter().map(|day| (*day).to_owned()).collect();
        let ((), logs) = captured(|| {
            remove_old_copies(disk, target, COPIES.as_ref(), kept, &written);
        });
        (target.deleted_folders(), logs)
    }

    #[tag(unit)]
    #[test]
    fn of_each_game_mode_only_the_newest_backups_are_kept() {
        let disk = copies(&[
            "20261210-ROTW",
            "20261212-ROTW",
            "20261211-ROTW",
            "20261209-ROTW",
            "20261201-ROTW-HC",
            "20261202-ROTW-HC",
            "20261203-EXPANSION",
            "20261204-EXPANSION-HC",
            "20261205-EXPANSION-HC",
            "20261206-EXPANSION-HC",
        ]);
        let (deleted, logs) = removed(&disk, &FakeBackupTarget::default(), 2, &["20261212-ROTW"]);
        assert_eq!(
            deleted,
            paths(&["20261210-ROTW", "20261209-ROTW", "20261204-EXPANSION-HC"])
        );
        assert_eq!(
            logs,
            [(
                Level::INFO,
                "Older backups removed, the 2 newest of each game mode kept: 20261210-ROTW, \
                 20261209-ROTW, 20261204-EXPANSION-HC"
                    .to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_dated_folders_without_mode_are_a_group_of_their_own() {
        let disk = copies(&[
            "20251101",
            "20251103",
            "20251102",
            "20261210-ROTW",
            "20261209-ROTW",
        ]);
        let (deleted, _) = removed(&disk, &FakeBackupTarget::default(), 2, &[]);
        assert_eq!(deleted, paths(&["20251101"]));
    }

    #[tag(unit)]
    #[test]
    fn nothing_is_deleted_when_every_backup_is_kept() {
        let disk = copies(&["20261210-ROTW", "20261209-ROTW", "20261208-ROTW"]);
        let (deleted, logs) = removed(&disk, &FakeBackupTarget::default(), 0, &[]);
        assert_eq!((deleted, logs), (Vec::new(), Vec::new()));
        let (deleted, logs) = removed(&disk, &FakeBackupTarget::default(), 3, &[]);
        assert_eq!((deleted, logs), (Vec::new(), Vec::new()));
    }

    #[tag(unit)]
    #[test]
    fn the_backup_just_written_is_never_deleted() {
        // the clock went back: the backup just written is not among the newest
        let disk = copies(&["20261212-ROTW", "20261211-ROTW", "20261201-ROTW"]);
        let (deleted, _) = removed(&disk, &FakeBackupTarget::default(), 1, &["20261201-ROTW"]);
        assert_eq!(deleted, paths(&["20261211-ROTW"]));
    }

    #[tag(unit)]
    #[test]
    fn only_the_folders_named_exactly_after_a_date_are_touched() {
        let disk = copies(&[
            "20261212-ROTW",
            "notes",
            "20261211-rotw",
            "20261211-CLASSIC",
            "20261332-ROTW",
            "2026121-ROTW",
            "20261211-ROTW-old",
        ])
        .with_file("copies/20261210-ROTW", "a file named like a backup")
        .with_file("copies/20261209", "");
        let (deleted, logs) = removed(&disk, &FakeBackupTarget::default(), 1, &[]);
        assert_eq!((deleted, logs), (Vec::new(), Vec::new()));
    }

    #[tag(unit)]
    #[test]
    fn a_backup_that_cannot_be_deleted_is_logged_and_the_others_are_still_deleted() {
        let disk = copies(&[
            "20261212-ROTW",
            "20261211-ROTW",
            "20261210-ROTW",
            "20261209-ROTW",
        ]);
        let target = FakeBackupTarget::default().with_undeletable("copies/20261211-ROTW");
        let (deleted, logs) = removed(&disk, &target, 1, &[]);
        assert_eq!(deleted, paths(&["20261210-ROTW", "20261209-ROTW"]));
        assert_eq!(
            logs,
            [
                (
                    Level::WARN,
                    "The older backup copies/20261211-ROTW could not be removed: in use".to_owned()
                ),
                (
                    Level::INFO,
                    "Older backups removed, the 1 newest of each game mode kept: 20261210-ROTW, \
                     20261209-ROTW"
                        .to_owned()
                )
            ]
        );
        // none deleted: only the failure is logged
        let disk = copies(&["20261212-ROTW", "20261211-ROTW"]);
        let target = FakeBackupTarget::default().with_undeletable("copies/20261211-ROTW");
        let (deleted, logs) = removed(&disk, &target, 1, &[]);
        assert_eq!(deleted, Vec::<PathBuf>::new());
        assert_eq!(logs.len(), 1);
    }

    #[tag(unit)]
    #[test]
    fn without_a_folder_of_the_copies_nothing_is_deleted_nor_logged() {
        let disk = FakeDisk::default();
        let (deleted, logs) = removed(&disk, &FakeBackupTarget::default(), 1, &[]);
        assert_eq!((deleted, logs), (Vec::new(), Vec::new()));
    }

    #[tag(unit)]
    #[test]
    fn a_folder_of_the_copies_that_cannot_be_listed_is_logged_and_nothing_is_deleted() {
        let disk = copies(&["20261212-ROTW", "20261211-ROTW"]).with_unlistable(COPIES);
        let (deleted, logs) = removed(&disk, &FakeBackupTarget::default(), 1, &[]);
        assert_eq!(deleted, Vec::<PathBuf>::new());
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "Older backups not removed: cannot list the folder copies: unlistable".to_owned()
            )]
        );
    }
}
