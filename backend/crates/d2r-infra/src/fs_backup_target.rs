//! The files of the copy of the saves on the file system (`BackupTarget` port).

use std::fs::{self, Metadata};
use std::io;
use std::path::{Path, PathBuf};

use d2r_app::backup::{
    BackupTarget, CopyFailure, CopyReport, TEMPORARY_SUFFIX, is_left_out, is_unchanged,
};
use d2r_app::save_store::FileMetadata;
use d2r_app::scan::save_files::is_set_aside_versions_folder;
use d2r_app::time::timestamp::Timestamp;

use crate::fs_save_store::FsSaveStore;
use crate::system_clock::timestamp_of;

/// Copy of the saves with `std::fs`.
#[derive(Clone, Copy, Debug, Default)]
pub struct FsBackupTarget;

impl BackupTarget for FsBackupTarget {
    fn is_directory(&self, path: &Path) -> bool {
        fs::metadata(path).is_ok_and(|metadata| metadata.is_dir())
    }

    /// A folder that cannot be listed is a failure, a folder of the copy that cannot be created
    /// stops the copy, the links are not followed.
    fn copy_new_files(&self, source: &Path, target: &Path) -> CopyReport {
        let mut report = CopyReport::default();
        let copy = Walk { source, target };
        if let Err(error) =
            fs::create_dir_all(target).and_then(|()| copy.folder(Path::new(""), &mut report))
        {
            report.aborted = Some(error.to_string());
        }
        report
    }
}

/// A copy of the folder `source` into `target`.
struct Walk<'a> {
    source: &'a Path,
    target: &'a Path,
}

impl Walk<'_> {
    /// Copies the folder `folder` (relative path), then its files and folders but the hidden
    /// folders, the folder of the set-aside versions at the top of the saves
    /// ([`is_set_aside_versions_folder`]) and the files left out ([`is_left_out`]); an error
    /// stops the copy.
    fn folder(&self, folder: &Path, report: &mut CopyReport) -> io::Result<()> {
        let entries = match fs::read_dir(self.source.join(folder)) {
            Ok(entries) => entries,
            Err(error) => {
                report.add_failed(failure(folder, &error, None));
                return Ok(());
            }
        };
        fs::create_dir_all(self.target.join(folder))?;
        // the metadata of an entry, its link itself and not the file it points to
        let listed = entries
            .flatten()
            .filter_map(|entry| Some((entry.file_name(), entry.metadata().ok()?)));
        for (name, metadata) in listed {
            let path = folder.join(&name);
            if metadata.is_dir() {
                // hidden folders (.git…): skipped, like by the scan
                if !name.to_string_lossy().starts_with('.') && !self.is_set_aside(&path) {
                    self.folder(&path, report)?;
                }
            } else if metadata.is_file() && !is_left_out(&path) {
                self.file(&path, &metadata, report);
            }
        }
        Ok(())
    }

    /// Whether the folder `folder` (relative path) is the folder of the set-aside versions,
    /// at the top of the saves.
    fn is_set_aside(&self, folder: &Path) -> bool {
        folder.parent() == Some(Path::new(""))
            && is_set_aside_versions_folder(&FsSaveStore, &self.source.join(folder))
    }

    /// Copies the file `file` (relative path), of metadata `metadata`, if its copy is missing
    /// or not up to date: into a temporary file, then in place of the copy.
    fn file(&self, file: &Path, metadata: &Metadata, report: &mut CopyReport) {
        let copy = self.target.join(file);
        let saved = size_and_date(metadata);
        if fs::metadata(&copy)
            .is_ok_and(|copied| copied.is_file() && is_unchanged(saved, size_and_date(&copied)))
        {
            report.add_unchanged();
            return;
        }
        let mut temporary = copy.clone().into_os_string();
        temporary.push(TEMPORARY_SUFFIX);
        let temporary = PathBuf::from(temporary);
        match fs::copy(self.source.join(file), &temporary)
            .and_then(|_| fs::rename(&temporary, &copy))
        {
            Ok(()) => report.add_copied(&file.to_string_lossy().replace('\\', "/"), saved.size),
            Err(error) => {
                report.add_failed(failure(file, &error, remove_temporary(&temporary)));
            }
        }
    }
}

/// Size and date of a file.
fn size_and_date(metadata: &Metadata) -> FileMetadata {
    FileMetadata {
        modified: metadata
            .modified()
            .map_or(Timestamp::from_millis(0), timestamp_of),
        size: metadata.len(),
    }
}

/// Deletes the temporary file `temporary` after a failure; why it could not be, if it is
/// still there.
fn remove_temporary(temporary: &Path) -> Option<String> {
    match fs::remove_file(temporary) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Some(error.to_string()),
        _ => None,
    }
}

/// The failure `error` on `path` (relative path).
fn failure(path: &Path, error: &io::Error, temporary_left: Option<String>) -> CopyFailure {
    CopyFailure {
        file: path.display().to_string(),
        reason: error.to_string(),
        temporary_left,
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, SystemTime};

    use d2r_app::backup::{BackupTarget, CopyReport};

    use super::FsBackupTarget;
    use tempfile::TempDir;

    /// A folder of saves and the folder of its copy, in a temporary folder.
    struct Copy {
        _dir: TempDir,
        saves: PathBuf,
        day: PathBuf,
    }

    impl Copy {
        fn new() -> Self {
            let dir = TempDir::new().expect("temporary folder");
            let saves = dir.path().join("saves");
            fs::create_dir(&saves).expect("saves");
            let day = dir.path().join("backups").join("20261210");
            Copy {
                _dir: dir,
                saves,
                day,
            }
        }

        /// Writes `content` into the file `file` of the saves, and its folders.
        fn save(&self, file: &str, content: &str) -> PathBuf {
            let path = self.saves.join(file);
            fs::create_dir_all(path.parent().expect("parent")).expect("folders");
            fs::write(&path, content).expect("written");
            path
        }

        fn run(&self) -> CopyReport {
            FsBackupTarget.copy_new_files(&self.saves, &self.day)
        }

        fn copied(&self, file: &str) -> String {
            fs::read_to_string(self.day.join(file)).expect("copied")
        }
    }

    fn modified(path: &Path) -> SystemTime {
        fs::metadata(path).and_then(|m| m.modified()).expect("date")
    }

    fn set_modified(path: &Path, time: SystemTime) {
        File::options()
            .write(true)
            .open(path)
            .and_then(|file| file.set_modified(time))
            .expect("dated");
    }

    #[test]
    fn a_folder_is_a_directory_and_a_file_or_an_absent_path_is_not() {
        let copy = Copy::new();
        let file = copy.save("Azula.d2s", "v1");
        assert!(FsBackupTarget.is_directory(&copy.saves));
        assert!(!FsBackupTarget.is_directory(&file));
        assert!(!FsBackupTarget.is_directory(&copy.day));
    }

    #[test]
    fn only_the_new_or_modified_files_are_copied_and_nothing_is_deleted() {
        let copy = Copy::new();
        let azula = copy.save("Azula.d2s", "v1");
        copy.save("Archive\\MuleA.d2s", "mule");
        copy.save(".git\\HEAD", "ref");
        fs::create_dir(copy.saves.join("Empty")).expect("empty folder");
        let first = copy.run();
        assert_eq!((first.copied, first.unchanged, first.bytes), (2, 0, 6));
        let mut names: Vec<&str> = first.names.lines().collect();
        names.sort_unstable();
        assert_eq!(names, ["Archive/MuleA.d2s", "Azula.d2s"]);
        assert_eq!((first.failed, &first.first_failure), (0, &None));
        assert_eq!(copy.copied("Azula.d2s"), "v1");
        assert_eq!(copy.copied("Archive\\MuleA.d2s"), "mule");
        assert!(copy.day.join("Empty").is_dir());
        // hidden folders are not copied
        assert!(!copy.day.join(".git").exists());
        // the copy keeps the date of the save
        assert_eq!(modified(&copy.day.join("Azula.d2s")), modified(&azula));

        let second = copy.run();
        assert_eq!((second.copied, second.unchanged), (0, 2));
        assert_eq!(second.names, "");

        fs::write(&azula, "v2 plus long").expect("written");
        set_modified(&azula, SystemTime::now() + Duration::from_secs(5));
        fs::remove_file(copy.saves.join("Archive\\MuleA.d2s")).expect("deleted");
        let third = copy.run();
        assert_eq!((third.copied, third.unchanged), (1, 0));
        assert_eq!(third.names, "Azula.d2s");
        assert_eq!(copy.copied("Azula.d2s"), "v2 plus long");
        // a file gone from the saves stays in the copy
        assert_eq!(copy.copied("Archive\\MuleA.d2s"), "mule");
        assert!(!copy.day.join("Azula.d2s.d2rtmp").exists());
    }

    #[test]
    fn the_safety_copies_and_the_temporary_files_are_not_copied() {
        let copy = Copy::new();
        copy.save("Azula.d2s", "v1");
        copy.save("Azula.d2s.bak", "v0");
        copy.save("SharedStashSoftCoreV2.d2i.BAK", "stash");
        copy.save("Archive\\MuleA.d2s.tmp", "half");
        let report = copy.run();
        assert_eq!((report.copied, report.unchanged, report.failed), (1, 0, 0));
        assert_eq!(report.names, "Azula.d2s");
        assert_eq!(copy.copied("Azula.d2s"), "v1");
        for left_out in [
            "Azula.d2s.bak",
            "SharedStashSoftCoreV2.d2i.BAK",
            "Archive\\MuleA.d2s.tmp",
        ] {
            assert!(!copy.day.join(left_out).exists(), "{left_out}");
        }
    }

    #[test]
    fn the_folder_of_the_set_aside_versions_is_not_copied() {
        let copy = Copy::new();
        copy.save("Azula.d2s", "v1");
        copy.save("Backup\\20261216\\Azula-143012\\Azula.d2s", "v0");
        copy.save("Backup\\Notes.txt", "notes");
        // below the top of the saves, a folder of that name is copied like any other
        copy.save("Archive\\backup\\Notes.txt", "deep");
        let report = copy.run();
        assert_eq!((report.copied, report.failed), (2, 0));
        assert!(!copy.day.join("Backup").exists());
        assert_eq!(copy.copied("Archive\\backup\\Notes.txt"), "deep");
    }

    #[test]
    fn a_user_archive_folder_named_backup_is_copied() {
        let copy = Copy::new();
        copy.save("backup\\Mule.d2s", "mule");
        copy.save("backup\\20261216\\Azula-143012\\Azula.d2s", "v0");
        let report = copy.run();
        assert_eq!((report.copied, report.failed), (2, 0));
        assert_eq!(copy.copied("backup\\Mule.d2s"), "mule");
        assert_eq!(
            copy.copied("backup\\20261216\\Azula-143012\\Azula.d2s"),
            "v0"
        );
    }

    #[test]
    fn a_copy_dated_less_than_a_second_apart_is_up_to_date() {
        let copy = Copy::new();
        let azula = copy.save("Azula.d2s", "v1");
        copy.run();
        let saved = modified(&azula);
        let copied = copy.day.join("Azula.d2s");
        set_modified(&copied, saved + Duration::from_millis(999));
        assert_eq!(copy.run().unchanged, 1);
        set_modified(&copied, saved - Duration::from_millis(1000));
        assert_eq!(copy.run().copied, 1);
        assert_eq!(modified(&copied), saved);
    }

    #[test]
    fn a_file_that_cannot_be_replaced_is_a_failure_without_temporary_file() {
        let copy = Copy::new();
        copy.save("A.d2s", "a");
        copy.save("C.d2s", "c");
        // in place of A.d2s in the copy: a folder that is not empty, which the copy cannot replace
        fs::create_dir_all(copy.day.join("A.d2s\\x")).expect("folder");
        let report = copy.run();
        assert_eq!((report.copied, report.failed), (1, 1));
        assert_eq!(report.names, "C.d2s");
        assert_eq!(copy.copied("C.d2s"), "c");
        let failure = report.first_failure.expect("failure");
        assert_eq!(failure.file, "A.d2s");
        assert!(!failure.reason.is_empty());
        assert_eq!(failure.temporary_left, None);
        assert!(!copy.day.join("A.d2s.d2rtmp").exists());
    }

    #[test]
    fn a_temporary_file_that_cannot_be_deleted_is_reported() {
        let copy = Copy::new();
        copy.save("Archive\\Azula.d2s", "v1");
        // in place of the temporary file: a folder that is not empty, neither written nor deleted
        let temporary = copy.day.join("Archive\\Azula.d2s.d2rtmp");
        fs::create_dir_all(temporary.join("x")).expect("folder");
        let report = copy.run();
        assert_eq!((report.copied, report.failed), (0, 1));
        let failure = report.first_failure.expect("failure");
        assert_eq!(failure.file, "Archive\\Azula.d2s");
        assert!(
            failure
                .temporary_left
                .is_some_and(|reason| !reason.is_empty())
        );
        assert!(temporary.is_dir());
    }

    #[test]
    fn a_save_that_cannot_be_read_is_a_failure() {
        let copy = Copy::new();
        let azula = copy.save("Azula.d2s", "v1");
        // opened without sharing: the copy cannot read it
        let _locked = File::options()
            .read(true)
            .share_mode(0)
            .open(&azula)
            .expect("locked");
        let report = copy.run();
        assert_eq!((report.copied, report.failed), (0, 1));
        let failure = report.first_failure.expect("failure");
        assert_eq!(
            (failure.file.as_str(), failure.temporary_left),
            ("Azula.d2s", None)
        );
        assert!(!copy.day.join("Azula.d2s.d2rtmp").exists());
    }

    #[test]
    fn a_folder_that_cannot_be_read_is_a_failure_and_the_others_are_copied() {
        let copy = Copy::new();
        copy.save("Azula.d2s", "v1");
        copy.save("Locked\\Mule.d2s", "m");
        // FILE_FLAG_BACKUP_SEMANTICS: a folder opened without sharing cannot be listed
        let _locked = File::options()
            .read(true)
            .share_mode(0)
            .custom_flags(0x0200_0000)
            .open(copy.saves.join("Locked"))
            .expect("locked");
        let report = copy.run();
        assert_eq!((report.copied, report.failed), (1, 1));
        assert_eq!(report.first_failure.expect("failure").file, "Locked");
        assert!(!copy.day.join("Locked").exists());
    }

    #[test]
    fn a_folder_of_the_copy_that_cannot_be_created_stops_the_copy() {
        let copy = Copy::new();
        copy.save("Archive\\Mule.d2s", "m");
        fs::create_dir_all(&copy.day).expect("day");
        fs::write(copy.day.join("Archive"), "a file").expect("written");
        let report = copy.run();
        assert!(report.aborted.is_some_and(|reason| !reason.is_empty()));
        assert_eq!(report.copied, 0);
        // the dated folder itself
        let blocked = Copy::new();
        fs::create_dir_all(blocked.day.parent().expect("backups")).expect("backups");
        fs::write(&blocked.day, "a file").expect("written");
        assert!(blocked.run().aborted.is_some());
    }

    #[test]
    fn links_are_ignored() {
        let copy = Copy::new();
        let outside = copy.saves.parent().expect("parent").join("outside");
        fs::create_dir(&outside).expect("outside");
        fs::write(outside.join("Link.d2s"), "link").expect("written");
        let junction = copy.saves.join("Junction");
        let created = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&junction)
            .arg(&outside)
            .output()
            .expect("mklink");
        assert!(created.status.success());
        let report = copy.run();
        assert_eq!((report.copied, report.unchanged, report.failed), (0, 0, 0));
        assert!(!copy.day.join("Junction").exists());
    }
}
