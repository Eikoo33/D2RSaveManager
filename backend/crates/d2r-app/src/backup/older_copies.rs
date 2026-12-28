//! Removal of the older copies of a character from the dated folder of the day of a mode: once
//! a character is copied into its folder, its files left in the other folders of the dated
//! folder by an earlier copy of the day (before it was archived, given back to the game or
//! moved between archive folders) are deleted, so that the copy holds one copy of each
//! character. Only the files of that character in the dated folder of the day and its archive
//! folders are deleted; the saves and the other dated folders are never touched.

use std::path::{Path, PathBuf};

use d2r_core::save_files::may_be_archive_folder;

use crate::backup::BackupTarget;
use crate::backup::mode_files::{KeptCharacter, is_file_of};
use crate::save_files::{eq_ignore_case, file_name};
use crate::save_store::{EntryKind, ListedEntry, SaveStore};

/// Deletes, through `target`, from the dated folder `day` (read through `store`), the files of
/// each of `characters` found in a folder of `day` other than its own: the top of `day` and its
/// archive folders, the folders compared regardless of case. A character one of whose files is
/// in `not_copied` (its copy is not up to date) keeps its older copies, and so does one with the
/// name of one of `undecoded`, the characters whose save cannot be read: the older copy may be
/// theirs. A folder that cannot be
/// listed is left as it is; a file that cannot be deleted is logged and the others are still
/// deleted.
pub(crate) fn remove_older_copies(
    store: &dyn SaveStore,
    target: &dyn BackupTarget,
    day: &Path,
    characters: &[KeptCharacter],
    not_copied: &[PathBuf],
    undecoded: &[String],
) {
    let Ok(top) = store.list_with_kinds(day) else {
        return;
    };
    let mut folders = vec![(String::new(), top.clone())];
    for entry in &top {
        let name = file_name(&entry.path);
        if entry.kind == EntryKind::Folder
            && may_be_archive_folder(&name)
            && let Ok(listed) = store.list_with_kinds(&entry.path)
        {
            folders.push((name, listed));
        }
    }
    for character in characters.iter().filter(|character| {
        !character.files.iter().any(|file| not_copied.contains(file))
            && !undecoded
                .iter()
                .any(|name| eq_ignore_case(name, &character.name))
    }) {
        let kept_in = character.folder.to_string_lossy();
        for (folder, entries) in &folders {
            if !eq_ignore_case(folder, &kept_in) {
                remove_from(target, day, character, folder, entries, &kept_in);
            }
        }
    }
}

/// Deletes the files of `character` among `entries`, those of the folder `folder` (relative,
/// empty for the top) of the dated folder `day`, and logs it.
fn remove_from(
    target: &dyn BackupTarget,
    day: &Path,
    character: &KeptCharacter,
    folder: &str,
    entries: &[ListedEntry],
    kept_in: &str,
) {
    let mut removed = 0;
    for entry in entries.iter().filter(|entry| {
        entry.kind == EntryKind::File && is_file_of(&file_name(&entry.path), &character.name)
    }) {
        match target.delete_file(&entry.path) {
            Ok(()) => removed += 1,
            Err(reason) => tracing::warn!(
                "Older copy of {} not removed from the backup {}: {}: {reason}",
                character.name,
                day.display(),
                entry.path.display()
            ),
        }
    }
    if removed > 0 {
        tracing::info!(
            "Older copy of {} removed from the backup {}: {} ({removed} file(s)), kept in {}",
            character.name,
            day.display(),
            label(folder),
            label(kept_in)
        );
    }
}

/// A folder of a dated folder as written in the logs: its name, or "the active characters" for
/// its top.
fn label(folder: &str) -> &str {
    if folder.is_empty() {
        "the active characters"
    } else {
        folder
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use d2r_test_tag::tag;
    use tracing::Level;

    use super::remove_older_copies;
    use crate::backup::mode_files::KeptCharacter;
    use crate::testing::backup_target::FakeBackupTarget;
    use crate::testing::disk::FakeDisk;
    use crate::testing::log_capture::captured;

    const DAY: &str = "copies/20261210-ROTW";

    /// The character `name` of the folder `folder` of the saves, with its save only.
    fn kept(name: &str, folder: &str) -> KeptCharacter {
        KeptCharacter {
            name: name.to_owned(),
            folder: PathBuf::from(folder),
            files: vec![Path::new(folder).join(format!("{name}.d2s"))],
        }
    }

    /// A dated folder of the day where Lydia, archived into `Mules` since, is still active,
    /// with other characters and files that are not hers.
    fn day() -> FakeDisk {
        FakeDisk::default()
            .with_folder("copies")
            .with_folder(DAY)
            .with_file("copies/20261210-ROTW/Lydia.d2s", "save")
            .with_file("copies/20261210-ROTW/LYDIA.ma0", "map")
            .with_file("copies/20261210-ROTW/Lydia.fltr", "filter")
            .with_file("copies/20261210-ROTW/Lydiane.d2s", "other")
            .with_file(
                "copies/20261210-ROTW/ModernSharedStashSoftCoreV2.d2i",
                "stash",
            )
            .with_folder("copies/20261210-ROTW/Lydia.key")
            .with_folder("copies/20261210-ROTW/mules")
            .with_file("copies/20261210-ROTW/mules/Lydia.d2s", "save")
            .with_folder("copies/20261210-ROTW/.git")
            .with_file("copies/20261210-ROTW/.git/Lydia.d2s", "save")
            .with_folder("copies/20261209-ROTW")
            .with_file("copies/20261209-ROTW/Lydia.d2s", "save")
    }

    /// Removes the older copies of `characters` from [`DAY`] of `disk` through `target`, none of
    /// their files in `not_copied`; the logs.
    fn remove(
        disk: &FakeDisk,
        target: &FakeBackupTarget,
        characters: &[KeptCharacter],
        not_copied: &[&str],
    ) -> Vec<(Level, String)> {
        let not_copied: Vec<PathBuf> = not_copied.iter().map(PathBuf::from).collect();
        let ((), logs) = captured(|| {
            remove_older_copies(disk, target, Path::new(DAY), characters, &not_copied, &[]);
        });
        logs
    }

    fn paths(files: &[&str]) -> Vec<PathBuf> {
        files.iter().map(PathBuf::from).collect()
    }

    #[tag(unit)]
    #[test]
    fn only_the_files_of_the_character_in_the_other_folders_of_the_day_are_deleted() {
        let target = FakeBackupTarget::default();
        let logs = remove(&day(), &target, &[kept("lydia", "Mules")], &[]);
        // her folder, whatever its case, the hidden folders, the other files and characters,
        // the other days are left
        assert_eq!(
            target.deleted(),
            paths(&[
                "copies/20261210-ROTW/LYDIA.ma0",
                "copies/20261210-ROTW/Lydia.d2s"
            ])
        );
        assert_eq!(
            logs,
            [(
                Level::INFO,
                "Older copy of lydia removed from the backup copies/20261210-ROTW: the active \
                 characters (2 file(s)), kept in Mules"
                    .to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_older_copies_of_each_character_are_deleted_from_every_other_folder() {
        let disk = day()
            .with_folder("copies/20261210-ROTW/Old")
            .with_file("copies/20261210-ROTW/Old/Lydia.key", "key")
            .with_folder("copies/20261210-ROTW/Mules")
            .with_file("copies/20261210-ROTW/Mules/Ilda.d2s", "ilda");
        let target = FakeBackupTarget::default();
        let logs = remove(
            &disk,
            &target,
            &[kept("Ilda", ""), kept("Lydia", "Archive")],
            &[],
        );
        assert_eq!(
            target.deleted(),
            paths(&[
                "copies/20261210-ROTW/Mules/Ilda.d2s",
                "copies/20261210-ROTW/LYDIA.ma0",
                "copies/20261210-ROTW/Lydia.d2s",
                "copies/20261210-ROTW/Old/Lydia.key",
                "copies/20261210-ROTW/mules/Lydia.d2s",
            ])
        );
        let removed = |text: &str| (Level::INFO, format!("Older copy of {text}"));
        assert_eq!(
            logs,
            [
                removed(
                    "Ilda removed from the backup copies/20261210-ROTW: Mules (1 file(s)), kept \
                     in the active characters"
                ),
                removed(
                    "Lydia removed from the backup copies/20261210-ROTW: the active characters \
                     (2 file(s)), kept in Archive"
                ),
                removed(
                    "Lydia removed from the backup copies/20261210-ROTW: Old (1 file(s)), kept \
                     in Archive"
                ),
                removed(
                    "Lydia removed from the backup copies/20261210-ROTW: mules (1 file(s)), kept \
                     in Archive"
                ),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_character_whose_copy_is_not_up_to_date_keeps_its_older_copies() {
        let target = FakeBackupTarget::default();
        let lydia = KeptCharacter {
            files: paths(&["Mules/Lydia.d2s", "Mules/Lydia.key"]),
            ..kept("Lydia", "Mules")
        };
        let logs = remove(&day(), &target, &[lydia], &["Other.d2s", "Mules/Lydia.key"]);
        assert_eq!(target.deleted(), Vec::<PathBuf>::new());
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn a_file_that_cannot_be_deleted_is_logged_and_the_others_are_deleted() {
        let target = FakeBackupTarget::default().with_undeletable("copies/20261210-ROTW/LYDIA.ma0");
        let logs = remove(&day(), &target, &[kept("Lydia", "Mules")], &[]);
        assert_eq!(target.deleted(), paths(&["copies/20261210-ROTW/Lydia.d2s"]));
        assert_eq!(
            logs,
            [
                (
                    Level::WARN,
                    "Older copy of Lydia not removed from the backup copies/20261210-ROTW: \
                     copies/20261210-ROTW/LYDIA.ma0: locked"
                        .to_owned()
                ),
                (
                    Level::INFO,
                    "Older copy of Lydia removed from the backup copies/20261210-ROTW: the \
                     active characters (1 file(s)), kept in Mules"
                        .to_owned()
                ),
            ]
        );
        // nothing deleted: no info
        let target = FakeBackupTarget::default()
            .with_undeletable("copies/20261210-ROTW/LYDIA.ma0")
            .with_undeletable("copies/20261210-ROTW/Lydia.d2s");
        let logs = remove(&day(), &target, &[kept("Lydia", "Mules")], &[]);
        assert_eq!(
            logs.iter().map(|(level, _)| *level).collect::<Vec<_>>(),
            [Level::WARN, Level::WARN]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_folder_of_the_day_that_cannot_be_listed_is_left_as_it_is() {
        let disk = day()
            .with_folder("copies/20261210-ROTW/Old")
            .with_file("copies/20261210-ROTW/Old/Lydia.d2s", "save")
            .with_unlistable("copies/20261210-ROTW/Old");
        let target = FakeBackupTarget::default();
        remove(&disk, &target, &[kept("Lydia", "")], &[]);
        assert_eq!(
            target.deleted(),
            paths(&["copies/20261210-ROTW/mules/Lydia.d2s"])
        );
        let disk = day().with_unlistable(DAY);
        let target = FakeBackupTarget::default();
        let logs = remove(&disk, &target, &[kept("Lydia", "Mules")], &[]);
        assert_eq!(target.deleted(), Vec::<PathBuf>::new());
        assert_eq!(logs, []);
    }
}
