//! The files of the copy of the saves on the file system (`BackupTarget` port).

use std::fs::{self, Metadata};
use std::io;
use std::path::{Path, PathBuf};

use d2r_app::backup::{BackupTarget, CopyFailure, CopyReport, TEMPORARY_SUFFIX, is_unchanged};
use d2r_app::save_store::FileMetadata;
use d2r_app::time::timestamp::Timestamp;

use crate::system_clock::timestamp_of;

/// Copy of the saves with `std::fs`.
#[derive(Clone, Copy, Debug, Default)]
pub struct FsBackupTarget;

impl BackupTarget for FsBackupTarget {
    fn is_directory(&self, path: &Path) -> bool {
        fs::metadata(path).is_ok_and(|metadata| metadata.is_dir())
    }

    /// A file that cannot be read or written is a failure, a folder of the copy that cannot be
    /// created stops the copy into `target`.
    fn copy_files(
        &self,
        source: &Path,
        files: &[PathBuf],
        target: &Path,
        report: &mut CopyReport,
    ) -> Vec<PathBuf> {
        let copy = Copy { source, target };
        let mut left = Vec::new();
        for (index, file) in files.iter().enumerate() {
            if let Err(error) = fs::create_dir_all(target.join(file).parent().unwrap_or(target)) {
                report.add_aborted(error.to_string());
                left.extend_from_slice(&files[index..]);
                return left;
            }
            if !copy.file(file, report) {
                left.push(file.clone());
            }
        }
        left
    }

    fn delete_file(&self, file: &Path) -> Result<(), String> {
        fs::remove_file(file).map_err(|error| error.to_string())
    }

    fn delete_folder(&self, folder: &Path) -> Result<(), String> {
        fs::remove_dir_all(folder).map_err(|error| error.to_string())
    }
}

/// A copy of files of the folder `source` into `target`.
struct Copy<'a> {
    source: &'a Path,
    target: &'a Path,
}

impl Copy<'_> {
    /// Copies the file `file` (relative path) if its copy is missing or not up to date: into a
    /// temporary file, then in place of the copy. Whether its copy is up to date afterwards.
    fn file(&self, file: &Path, report: &mut CopyReport) -> bool {
        let saved = match fs::metadata(self.source.join(file)) {
            Ok(metadata) => size_and_date(&metadata),
            Err(error) => {
                report.add_failed(failure(file, &error, None));
                return false;
            }
        };
        let copy = self.target.join(file);
        if fs::metadata(&copy)
            .is_ok_and(|copied| copied.is_file() && is_unchanged(saved, size_and_date(&copied)))
        {
            report.add_unchanged();
            return true;
        }
        let mut temporary = copy.clone().into_os_string();
        temporary.push(TEMPORARY_SUFFIX);
        let temporary = PathBuf::from(temporary);
        match fs::copy(self.source.join(file), &temporary)
            .and_then(|_| fs::rename(&temporary, &copy))
        {
            Ok(()) => {
                report.add_copied(&file.to_string_lossy().replace('\\', "/"), saved.size);
                true
            }
            Err(error) => {
                report.add_failed(failure(file, &error, remove_temporary(&temporary)));
                false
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
    use d2r_test_tag::tag;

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
            let day = dir.path().join("backups").join("20261210-ROTW");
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

        /// Copies the files `files` of the saves into the dated folder.
        fn run(&self, files: &[&str]) -> CopyReport {
            self.run_left(files).0
        }

        /// Copies the files `files` of the saves into the dated folder: its report, and the
        /// files whose copy is not up to date after it.
        fn run_left(&self, files: &[&str]) -> (CopyReport, Vec<PathBuf>) {
            let mut report = CopyReport::default();
            let files: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
            let left = FsBackupTarget.copy_files(&self.saves, &files, &self.day, &mut report);
            (report, left)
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

    #[tag(unit)]
    #[test]
    fn a_folder_is_a_directory_and_a_file_or_an_absent_path_is_not() {
        let copy = Copy::new();
        let file = copy.save("Azula.d2s", "v1");
        assert!(FsBackupTarget.is_directory(&copy.saves));
        assert!(!FsBackupTarget.is_directory(&file));
        assert!(!FsBackupTarget.is_directory(&copy.day));
    }

    #[tag(unit)]
    #[test]
    fn only_the_files_asked_that_are_new_or_modified_are_copied_and_nothing_is_deleted() {
        let copy = Copy::new();
        let azula = copy.save("Azula.d2s", "v1");
        copy.save("Archive\\MuleA.d2s", "mule");
        copy.save("Other.d2s", "other");
        let first = copy.run(&["Azula.d2s", "Archive\\MuleA.d2s"]);
        assert_eq!((first.copied, first.unchanged, first.bytes), (2, 0, 6));
        assert_eq!(first.names, "Azula.d2s\nArchive/MuleA.d2s");
        assert_eq!((first.failed, first.failures), (0, Vec::new()));
        assert_eq!(copy.copied("Azula.d2s"), "v1");
        assert_eq!(copy.copied("Archive\\MuleA.d2s"), "mule");
        // only the files asked
        assert!(!copy.day.join("Other.d2s").exists());
        // the copy keeps the date of the save
        assert_eq!(modified(&copy.day.join("Azula.d2s")), modified(&azula));

        let second = copy.run(&["Azula.d2s", "Archive\\MuleA.d2s"]);
        assert_eq!((second.copied, second.unchanged), (0, 2));
        assert_eq!(second.names, "");

        fs::write(&azula, "v2 plus long").expect("written");
        set_modified(&azula, SystemTime::now() + Duration::from_secs(5));
        fs::remove_file(copy.saves.join("Archive\\MuleA.d2s")).expect("deleted");
        let third = copy.run(&["Azula.d2s"]);
        assert_eq!((third.copied, third.unchanged), (1, 0));
        assert_eq!(third.names, "Azula.d2s");
        assert_eq!(copy.copied("Azula.d2s"), "v2 plus long");
        // a file gone from the saves stays in the copy
        assert_eq!(copy.copied("Archive\\MuleA.d2s"), "mule");
        assert!(!copy.day.join("Azula.d2s.d2rtmp").exists());
    }

    #[tag(unit)]
    #[test]
    fn a_copy_dated_less_than_a_second_apart_is_up_to_date() {
        let copy = Copy::new();
        let azula = copy.save("Azula.d2s", "v1");
        copy.run(&["Azula.d2s"]);
        let saved = modified(&azula);
        let copied = copy.day.join("Azula.d2s");
        set_modified(&copied, saved + Duration::from_millis(999));
        assert_eq!(copy.run(&["Azula.d2s"]).unchanged, 1);
        set_modified(&copied, saved - Duration::from_millis(1000));
        assert_eq!(copy.run(&["Azula.d2s"]).copied, 1);
        assert_eq!(modified(&copied), saved);
    }

    #[tag(unit)]
    #[test]
    fn a_file_missing_from_the_saves_is_a_failure_and_the_others_are_copied() {
        let copy = Copy::new();
        copy.save("C.d2s", "c");
        let report = copy.run(&["Gone.d2s", "C.d2s"]);
        assert_eq!((report.copied, report.failed), (1, 1));
        let failure = report.failures.into_iter().next().expect("failure");
        assert_eq!(failure.file, "Gone.d2s");
        assert!(!failure.reason.is_empty());
        assert_eq!(failure.temporary_left, None);
    }

    #[tag(unit)]
    #[test]
    fn a_file_that_cannot_be_replaced_is_a_failure_without_temporary_file() {
        let copy = Copy::new();
        copy.save("A.d2s", "a");
        copy.save("C.d2s", "c");
        // in place of A.d2s in the copy: a folder that is not empty, which the copy cannot replace
        fs::create_dir_all(copy.day.join("A.d2s\\x")).expect("folder");
        let (report, left) = copy.run_left(&["A.d2s", "C.d2s"]);
        assert_eq!(left, [PathBuf::from("A.d2s")]);
        assert_eq!((report.copied, report.failed), (1, 1));
        assert_eq!(report.names, "C.d2s");
        assert_eq!(copy.copied("C.d2s"), "c");
        let failure = report.failures.into_iter().next().expect("failure");
        assert_eq!(failure.file, "A.d2s");
        assert!(!failure.reason.is_empty());
        assert_eq!(failure.temporary_left, None);
        assert!(!copy.day.join("A.d2s.d2rtmp").exists());
    }

    #[tag(unit)]
    #[test]
    fn a_temporary_file_that_cannot_be_deleted_is_reported() {
        let copy = Copy::new();
        copy.save("Archive\\Azula.d2s", "v1");
        // in place of the temporary file: a folder that is not empty, neither written nor deleted
        let temporary = copy.day.join("Archive\\Azula.d2s.d2rtmp");
        fs::create_dir_all(temporary.join("x")).expect("folder");
        let report = copy.run(&["Archive\\Azula.d2s"]);
        assert_eq!((report.copied, report.failed), (0, 1));
        let failure = report.failures.into_iter().next().expect("failure");
        assert_eq!(failure.file, "Archive\\Azula.d2s");
        assert!(
            failure
                .temporary_left
                .is_some_and(|reason| !reason.is_empty())
        );
        assert!(temporary.is_dir());
    }

    #[tag(unit)]
    #[test]
    fn the_files_that_failed_or_that_a_stop_left_are_returned_and_no_other() {
        let copy = Copy::new();
        copy.save("A.d2s", "a");
        copy.save("C.d2s", "c");
        copy.save("Archive\\Mule.d2s", "m");
        copy.save("Zed.d2s", "z");
        copy.run(&["A.d2s"]);
        // A up to date, Gone missing, C copied, then a folder that cannot be created
        fs::write(copy.day.join("Archive"), "a file").expect("written");
        let (report, left) =
            copy.run_left(&["A.d2s", "Gone.d2s", "C.d2s", "Archive\\Mule.d2s", "Zed.d2s"]);
        assert_eq!((report.unchanged, report.copied, report.failed), (1, 1, 1));
        assert_eq!(
            left,
            ["Gone.d2s", "Archive\\Mule.d2s", "Zed.d2s"].map(PathBuf::from)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_file_of_the_copy_is_deleted_and_an_absent_one_is_refused_with_its_reason() {
        let copy = Copy::new();
        copy.save("Azula.d2s", "v1");
        copy.run(&["Azula.d2s"]);
        let copied = copy.day.join("Azula.d2s");
        assert_eq!(FsBackupTarget.delete_file(&copied), Ok(()));
        assert!(!copied.exists());
        assert!(copy.saves.join("Azula.d2s").exists());
        assert!(
            FsBackupTarget
                .delete_file(&copied)
                .is_err_and(|reason| !reason.is_empty())
        );
    }

    #[tag(unit)]
    #[test]
    fn a_backup_is_deleted_with_all_it_holds_and_an_absent_one_is_refused_with_its_reason() {
        let copy = Copy::new();
        copy.save("Azula.d2s", "v1");
        copy.save("Archive\\MuleA.d2s", "mule");
        copy.run(&["Azula.d2s", "Archive\\MuleA.d2s"]);
        let other = copy.day.with_file_name("20261209-ROTW");
        fs::create_dir(&other).expect("other backup");
        assert_eq!(FsBackupTarget.delete_folder(&copy.day), Ok(()));
        assert!(!copy.day.exists());
        assert!(other.is_dir());
        assert!(copy.saves.join("Archive\\MuleA.d2s").exists());
        assert!(
            FsBackupTarget
                .delete_folder(&copy.day)
                .is_err_and(|reason| !reason.is_empty())
        );
    }

    #[tag(unit)]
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
        let report = copy.run(&["Azula.d2s"]);
        assert_eq!((report.copied, report.failed), (0, 1));
        let failure = report.failures.into_iter().next().expect("failure");
        assert_eq!(
            (failure.file.as_str(), failure.temporary_left),
            ("Azula.d2s", None)
        );
        assert!(!copy.day.join("Azula.d2s.d2rtmp").exists());
    }

    #[tag(unit)]
    #[test]
    fn a_folder_of_the_copy_that_cannot_be_created_stops_the_copy() {
        let copy = Copy::new();
        copy.save("Archive\\Mule.d2s", "m");
        copy.save("Zed.d2s", "z");
        fs::create_dir_all(&copy.day).expect("day");
        fs::write(copy.day.join("Archive"), "a file").expect("written");
        let report = copy.run(&["Archive\\Mule.d2s", "Zed.d2s"]);
        assert!(
            report
                .aborted
                .first()
                .is_some_and(|reason| !reason.is_empty())
        );
        assert_eq!(report.copied, 0);
        // the dated folder itself
        let blocked = Copy::new();
        blocked.save("Azula.d2s", "v1");
        fs::create_dir_all(blocked.day.parent().expect("backups")).expect("backups");
        fs::write(&blocked.day, "a file").expect("written");
        assert_eq!(blocked.run(&["Azula.d2s"]).aborted.len(), 1);
        // the reason of an earlier stop is kept, before the new one
        let mut report = CopyReport::default();
        report.add_aborted("first".to_owned());
        FsBackupTarget.copy_files(
            &blocked.saves,
            &[PathBuf::from("Azula.d2s")],
            &blocked.day,
            &mut report,
        );
        assert_eq!(report.aborted.len(), 2);
        assert_eq!(report.aborted[0], "first");
    }
}
