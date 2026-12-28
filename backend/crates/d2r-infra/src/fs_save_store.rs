//! The save files on the file system (`SaveStore`, `SaveWriter` and `SaveRewriter` ports).

use std::fs::{self, DirEntry, File, FileType};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use d2r_app::save_store::{
    EntryKind, FileMetadata, ListedEntry, SaveRewriter, SaveStore, SaveStoreError, SaveWriter,
};

use crate::system_clock::timestamp_of;

/// Save files read and written with `std::fs`.
#[derive(Clone, Copy, Debug, Default)]
pub struct FsSaveStore;

impl SaveStore for FsSaveStore {
    fn list(&self, folder: &Path) -> Result<Vec<PathBuf>, SaveStoreError> {
        read_folder(folder, DirEntry::path)
    }

    /// The kind of an entry comes with the listing (`DirEntry::file_type`, no query of its own
    /// on Windows); only a link, or an entry whose kind is unknown, is asked by `fs::metadata`,
    /// which follows the links like [`is_regular_file`](SaveStore::is_regular_file) and
    /// [`is_directory`](SaveStore::is_directory).
    fn list_with_kinds(&self, folder: &Path) -> Result<Vec<ListedEntry>, SaveStoreError> {
        read_folder(folder, listed_entry)
    }

    fn is_regular_file(&self, path: &Path) -> bool {
        fs::metadata(path).is_ok_and(|metadata| metadata.is_file())
    }

    fn is_directory(&self, path: &Path) -> bool {
        fs::metadata(path).is_ok_and(|metadata| metadata.is_dir())
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, SaveStoreError> {
        fs::metadata(path)
            .and_then(|metadata| {
                metadata.modified().map(|modified| FileMetadata {
                    modified: timestamp_of(modified),
                    size: metadata.len(),
                })
            })
            .map_err(|error| unreadable(path, &error))
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>, SaveStoreError> {
        fs::read(path).map_err(|error| unreadable(path, &error))
    }
}

impl SaveWriter for FsSaveStore {
    /// `fs::rename` replaces an existing file: the target is checked first (on a disk that
    /// ignores case, a name differing only by case is the entry itself, and is refused too).
    fn move_entry(&self, from: &Path, to: &Path) -> Result<(), SaveStoreError> {
        if fs::symlink_metadata(to).is_ok() {
            return Err(unwritable(from, &io::ErrorKind::AlreadyExists.into()));
        }
        fs::rename(from, to).map_err(|error| unwritable(from, &error))
    }

    fn create_folder(&self, folder: &Path) -> Result<(), SaveStoreError> {
        fs::create_dir(folder).map_err(|error| unwritable(folder, &error))
    }

    fn delete_folder(&self, folder: &Path) -> Result<(), SaveStoreError> {
        fs::remove_dir(folder).map_err(|error| unwritable(folder, &error))
    }

    /// `fs::copy` keeps the modification date on Windows (`CopyFileEx`), and the rename keeps
    /// it too. The target is checked just before the rename, which would replace it (on a disk
    /// that ignores case, a name differing only by case is refused too); after any failure
    /// the temporary file is removed, its own failure (no temporary file) ignored.
    fn copy_new_file(&self, from: &Path, to: &Path) -> Result<(), SaveStoreError> {
        let mut temporary = to.as_os_str().to_owned();
        temporary.push(".tmp");
        let temporary = PathBuf::from(temporary);
        fs::copy(from, &temporary)
            .and_then(|_| {
                if fs::symlink_metadata(to).is_ok() {
                    return Err(io::ErrorKind::AlreadyExists.into());
                }
                fs::rename(&temporary, to)
            })
            .map_err(|error| {
                let _ = fs::remove_file(&temporary);
                unwritable(to, &error)
            })
    }
}

impl SaveRewriter for FsSaveStore {
    /// The copy is synced to the disk before returning: the safety copy (`.bak`) must be
    /// there before the save it protects is replaced.
    fn copy_file(&self, from: &Path, to: &Path) -> Result<(), SaveStoreError> {
        let mut source = File::open(from).map_err(|error| unreadable(from, &error))?;
        File::create(to)
            .and_then(|mut target| {
                io::copy(&mut source, &mut target)?;
                target.sync_all()
            })
            .map_err(|error| unwritable(to, &error))
    }

    /// The content is synced to the disk before returning, so that a rename that follows
    /// never carries a half-written file.
    fn write_file(&self, file: &Path, content: &[u8]) -> Result<(), SaveStoreError> {
        File::create(file)
            .and_then(|mut target| {
                target.write_all(content)?;
                target.sync_all()
            })
            .map_err(|error| unwritable(file, &error))
    }

    /// `fs::rename` replaces an existing `to` in one step (`MoveFileEx` with
    /// `MOVEFILE_REPLACE_EXISTING`); a read-only `to` is refused.
    fn replace_file(&self, from: &Path, to: &Path) -> Result<(), SaveStoreError> {
        fs::rename(from, to).map_err(|error| unwritable(from, &error))
    }

    fn delete_file(&self, file: &Path) -> Result<(), SaveStoreError> {
        fs::remove_file(file).map_err(|error| unwritable(file, &error))
    }
}

/// What `each` makes of every entry of `folder`, in no particular order; `folder` is unlistable
/// when it cannot be read, or one of its entries cannot.
fn read_folder<T>(
    folder: &Path,
    mut each: impl FnMut(&DirEntry) -> T,
) -> Result<Vec<T>, SaveStoreError> {
    fs::read_dir(folder)
        .and_then(|entries| entries.map(|entry| entry.map(|e| each(&e))).collect())
        .map_err(|error| unlistable(folder, &error))
}

/// `entry` of a listing and its kind, following the links.
fn listed_entry(entry: &DirEntry) -> ListedEntry {
    let path = entry.path();
    let kind = entry_kind(entry.file_type().ok(), || {
        fs::metadata(&path)
            .ok()
            .map(|metadata| metadata.file_type())
    });
    ListedEntry { path, kind }
}

/// Kind of an entry from its kind `listed` with the listing, which does not follow the links:
/// for a link, or an unknown kind, the kind `followed` once the links are followed.
fn entry_kind(listed: Option<FileType>, followed: impl FnOnce() -> Option<FileType>) -> EntryKind {
    let kind = listed.filter(|kind| !kind.is_symlink()).or_else(followed);
    if kind.is_some_and(|kind| kind.is_file()) {
        EntryKind::File
    } else if kind.is_some_and(|kind| kind.is_dir()) {
        EntryKind::Folder
    } else {
        EntryKind::Other
    }
}

/// `folder` could not be listed, for `error`.
fn unlistable(folder: &Path, error: &io::Error) -> SaveStoreError {
    SaveStoreError::Unlistable {
        folder: folder.to_path_buf(),
        reason: error.to_string(),
    }
}

/// `path` could not be moved, created or deleted, for `error`.
fn unwritable(path: &Path, error: &io::Error) -> SaveStoreError {
    SaveStoreError::Unwritable {
        path: path.to_path_buf(),
        reason: error.to_string(),
    }
}

/// `file` could not be read, for `error`.
fn unreadable(file: &Path, error: &io::Error) -> SaveStoreError {
    SaveStoreError::Unreadable {
        file: file.to_path_buf(),
        reason: error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};
    use std::io;
    use std::path::Path;
    use std::time::{Duration, UNIX_EPOCH};

    use std::process::Command;

    use d2r_app::save_store::{
        EntryKind, FileMetadata, ListedEntry, SaveRewriter, SaveStore, SaveStoreError, SaveWriter,
    };
    use d2r_app::time::timestamp::Timestamp;
    use d2r_test_tag::tag;

    use super::{FsSaveStore, entry_kind};
    use tempfile::TempDir;

    /// Writes `content` to `file`, dated `modified` milliseconds after 1970 (before if
    /// negative).
    fn write(file: &Path, content: &[u8], modified: i64) {
        fs::write(file, content).expect("written");
        let offset = Duration::from_millis(modified.unsigned_abs());
        let time = if modified < 0 {
            UNIX_EPOCH - offset
        } else {
            UNIX_EPOCH + offset
        };
        File::options()
            .write(true)
            .open(file)
            .and_then(|file| file.set_modified(time))
            .expect("dated");
    }

    /// Reason of the system for the error of `action`.
    fn reason<T>(action: io::Result<T>) -> String {
        action.err().expect("an error").to_string()
    }

    #[tag(unit)]
    #[test]
    fn a_folder_lists_its_files_and_folders() {
        let dir = TempDir::new().expect("temporary folder");
        write(&dir.path().join("Azula.d2s"), b"", 0);
        fs::create_dir(dir.path().join("Mules")).expect("folder");
        let mut listed = FsSaveStore.list(dir.path()).expect("listed");
        listed.sort();
        assert_eq!(
            listed,
            [dir.path().join("Azula.d2s"), dir.path().join("Mules")]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_absent_folder_or_a_file_is_unlistable() {
        let dir = TempDir::new().expect("temporary folder");
        let file = dir.path().join("Azula.d2s");
        write(&file, b"", 0);
        let absent = dir.path().join("Absent");
        for folder in [absent, file] {
            assert_eq!(
                FsSaveStore.list(&folder),
                Err(SaveStoreError::Unlistable {
                    reason: reason(fs::read_dir(&folder)),
                    folder,
                })
            );
        }
    }

    /// Entries of `folder` listed with their kind, sorted by path.
    fn listed_with_kinds(folder: &Path) -> Vec<ListedEntry> {
        let mut listed = FsSaveStore.list_with_kinds(folder).expect("listed");
        listed.sort_by(|a, b| a.path.cmp(&b.path));
        listed
    }

    #[tag(unit)]
    #[test]
    fn a_folder_lists_its_files_and_folders_with_their_kind() {
        let dir = TempDir::new().expect("temporary folder");
        write(&dir.path().join("Azula.d2s"), b"", 0);
        fs::create_dir(dir.path().join("Mules")).expect("folder");
        assert_eq!(
            listed_with_kinds(dir.path()),
            [
                ListedEntry {
                    path: dir.path().join("Azula.d2s"),
                    kind: EntryKind::File
                },
                ListedEntry {
                    path: dir.path().join("Mules"),
                    kind: EntryKind::Folder
                },
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_link_is_listed_with_the_kind_of_its_target_and_a_dangling_one_as_other() {
        let dir = TempDir::new().expect("temporary folder");
        let target = dir.path().join("Target");
        fs::create_dir(&target).expect("folder");
        let link = dir.path().join("Link");
        // a junction, which Windows creates without privilege, is a link for `std::fs`
        let created = Command::new("cmd")
            .arg("/C")
            .arg("mklink")
            .arg("/J")
            .arg(&link)
            .arg(&target)
            .output()
            .expect("cmd launched");
        assert!(created.status.success(), "{created:?}");
        assert!(fs::symlink_metadata(&link).expect("link").is_symlink());
        let followed = ListedEntry {
            path: link.clone(),
            kind: EntryKind::Folder,
        };
        let target_entry = ListedEntry {
            path: target.clone(),
            kind: EntryKind::Folder,
        };
        assert_eq!(listed_with_kinds(dir.path()), [followed, target_entry]);
        fs::remove_dir(&target).expect("target removed");
        assert_eq!(
            listed_with_kinds(dir.path()),
            [ListedEntry {
                path: link,
                kind: EntryKind::Other
            }]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_absent_folder_or_a_file_is_unlistable_with_its_kinds_too() {
        let dir = TempDir::new().expect("temporary folder");
        let file = dir.path().join("Azula.d2s");
        write(&file, b"", 0);
        let absent = dir.path().join("Absent");
        for folder in [absent, file] {
            assert_eq!(
                FsSaveStore.list_with_kinds(&folder),
                Err(SaveStoreError::Unlistable {
                    reason: reason(fs::read_dir(&folder)),
                    folder,
                })
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn the_listed_kind_is_kept_unless_it_is_unknown_and_then_the_followed_one_is_taken() {
        let dir = TempDir::new().expect("temporary folder");
        let file = dir.path().join("Azula.d2s");
        write(&file, b"", 0);
        let file = fs::metadata(&file).expect("file").file_type();
        let folder = fs::metadata(dir.path()).expect("folder").file_type();
        // each follow is also asked once, so that no closure of the test stays unrun
        let (followed_file, followed_folder) = (|| Some(file), || Some(folder));
        let kinds = [
            entry_kind(Some(file), followed_folder),
            entry_kind(Some(folder), followed_file),
            entry_kind(None, followed_file),
            entry_kind(None, followed_folder),
            entry_kind(None, || None),
        ];
        assert_eq!(
            kinds,
            [
                EntryKind::File,
                EntryKind::Folder,
                EntryKind::File,
                EntryKind::Folder,
                EntryKind::Other
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_kind_of_an_entry_is_that_of_the_file_system_and_an_absent_one_has_none() {
        let dir = TempDir::new().expect("temporary folder");
        let file = dir.path().join("Azula.d2s");
        write(&file, b"", 0);
        let absent = dir.path().join("Absent.d2s");
        let kinds = [dir.path(), &file, &absent].map(|path| {
            (
                FsSaveStore.is_regular_file(path),
                FsSaveStore.is_directory(path),
            )
        });
        assert_eq!(kinds, [(false, true), (true, false), (false, false)]);
    }

    #[tag(unit)]
    #[test]
    fn a_file_has_its_date_in_milliseconds_and_its_size() {
        let dir = TempDir::new().expect("temporary folder");
        let file = dir.path().join("Azula.d2s");
        for (content, modified) in [(&b"save"[..], 1_767_225_600_123), (b"", -1500)] {
            write(&file, content, modified);
            assert_eq!(
                FsSaveStore.metadata(&file),
                Ok(FileMetadata {
                    modified: Timestamp::from_millis(modified),
                    size: content.len() as u64
                })
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_absent_file_has_no_metadata_and_cannot_be_read() {
        let dir = TempDir::new().expect("temporary folder");
        let file = dir.path().join("Absent.d2s");
        let unreadable = SaveStoreError::Unreadable {
            file: file.clone(),
            reason: reason(fs::read(&file)),
        };
        assert_eq!(
            (FsSaveStore.metadata(&file), FsSaveStore.read(&file)),
            (Err(unreadable.clone()), Err(unreadable))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_file_is_read_whole() {
        let dir = TempDir::new().expect("temporary folder");
        let file = dir.path().join("Azula.d2s");
        write(&file, b"\x55\xAA\x55\xAA", 0);
        assert_eq!(FsSaveStore.read(&file), Ok(vec![0x55, 0xAA, 0x55, 0xAA]));
    }

    /// Names of the entries of `folder`, sorted.
    fn names(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(folder)
            .expect("listed")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        names.sort();
        names
    }

    /// The store could not write `path`, for the reason of the system for `action`.
    fn unwritable<T>(path: &Path, action: io::Result<T>) -> SaveStoreError {
        SaveStoreError::Unwritable {
            path: path.to_path_buf(),
            reason: reason(action),
        }
    }

    #[tag(unit)]
    #[test]
    fn a_file_or_a_folder_is_moved_with_its_content() {
        let dir = TempDir::new().expect("temporary folder");
        write(&dir.path().join("Azula.d2s"), b"save", 0);
        fs::create_dir_all(dir.path().join("Old/Inner")).expect("folders");
        fs::create_dir(dir.path().join("Mules")).expect("folder");
        FsSaveStore
            .move_entry(
                &dir.path().join("Azula.d2s"),
                &dir.path().join("Mules/Azula.d2s"),
            )
            .expect("file moved");
        FsSaveStore
            .move_entry(&dir.path().join("Old"), &dir.path().join("Runes"))
            .expect("folder moved");
        assert_eq!(names(dir.path()), ["Mules", "Runes"]);
        assert_eq!(
            fs::read(dir.path().join("Mules/Azula.d2s")).expect("read"),
            b"save"
        );
        assert_eq!(names(&dir.path().join("Runes")), ["Inner"]);
    }

    #[tag(unit)]
    #[test]
    fn a_move_onto_an_existing_entry_is_refused_and_changes_nothing() {
        let dir = TempDir::new().expect("temporary folder");
        let from = dir.path().join("Azula.d2s");
        let to = dir.path().join("Mules/Azula.d2s");
        write(&from, b"new", 0);
        fs::create_dir(dir.path().join("Mules")).expect("folder");
        write(&to, b"old", 0);
        let already_there = io::Result::<()>::Err(io::ErrorKind::AlreadyExists.into());
        assert_eq!(
            FsSaveStore.move_entry(&from, &to),
            Err(unwritable(&from, already_there))
        );
        assert_eq!(fs::read(&from).expect("read"), b"new");
        assert_eq!(fs::read(&to).expect("read"), b"old");
    }

    #[tag(unit)]
    #[test]
    fn a_folder_cannot_be_moved_to_its_own_name_in_another_case() {
        // Windows file names ignore case: `RUNES` is the folder `Runes` itself
        let dir = TempDir::new().expect("temporary folder");
        let from = dir.path().join("Runes");
        fs::create_dir(&from).expect("folder");
        let already_there = io::Result::<()>::Err(io::ErrorKind::AlreadyExists.into());
        assert_eq!(
            FsSaveStore.move_entry(&from, &dir.path().join("RUNES")),
            Err(unwritable(&from, already_there))
        );
        assert_eq!(names(dir.path()), ["Runes"]);
    }

    #[tag(unit)]
    #[test]
    fn an_absent_entry_cannot_be_moved() {
        let dir = TempDir::new().expect("temporary folder");
        let from = dir.path().join("Absent.d2s");
        let to = dir.path().join("Azula.d2s");
        assert_eq!(
            FsSaveStore.move_entry(&from, &to),
            Err(unwritable(&from, fs::rename(&from, &to)))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_folder_is_created_once() {
        let dir = TempDir::new().expect("temporary folder");
        let folder = dir.path().join("Mules");
        FsSaveStore.create_folder(&folder).expect("created");
        assert!(folder.is_dir());
        assert_eq!(
            FsSaveStore.create_folder(&folder),
            Err(unwritable(&folder, fs::create_dir(&folder)))
        );
    }

    #[tag(unit)]
    #[test]
    fn only_an_existing_empty_folder_is_deleted() {
        let dir = TempDir::new().expect("temporary folder");
        let full = dir.path().join("Full");
        fs::create_dir(&full).expect("folder");
        write(&full.join("Azula.d2s"), b"", 0);
        let empty = dir.path().join("Empty");
        fs::create_dir(&empty).expect("folder");
        let absent = dir.path().join("Absent");
        assert_eq!(
            FsSaveStore.delete_folder(&full),
            Err(unwritable(&full, fs::remove_dir(&full)))
        );
        assert_eq!(
            FsSaveStore.delete_folder(&absent),
            Err(unwritable(&absent, fs::remove_dir(&absent)))
        );
        FsSaveStore.delete_folder(&empty).expect("deleted");
        assert_eq!(names(dir.path()), ["Full"]);
        assert_eq!(names(&full), ["Azula.d2s"]);
    }

    #[tag(unit)]
    #[test]
    fn a_file_is_copied_whole_to_a_new_file_with_its_date() {
        let dir = TempDir::new().expect("temporary folder");
        let from = dir.path().join("Azula.d2s");
        write(&from, b"\x55\xAA\x55\xAA", 1_767_225_600_123);
        fs::create_dir(dir.path().join("Saves")).expect("folder");
        let to = dir.path().join("Saves/Azula.d2s");
        FsSaveStore.copy_new_file(&from, &to).expect("copied");
        assert_eq!(fs::read(&to).expect("read"), b"\x55\xAA\x55\xAA");
        assert_eq!(
            FsSaveStore.metadata(&to).expect("metadata").modified,
            Timestamp::from_millis(1_767_225_600_123)
        );
        assert_eq!(names(&dir.path().join("Saves")), ["Azula.d2s"]);
        assert_eq!(fs::read(&from).expect("read"), b"\x55\xAA\x55\xAA");
    }

    #[tag(unit)]
    #[test]
    fn a_copy_onto_an_existing_entry_is_refused_and_leaves_no_temporary_file() {
        let dir = TempDir::new().expect("temporary folder");
        let from = dir.path().join("Azula.d2s");
        write(&from, b"new", 0);
        fs::create_dir(dir.path().join("Saves")).expect("folder");
        let to = dir.path().join("Saves/Azula.d2s");
        write(&to, b"old", 0);
        let same_in_another_case = dir.path().join("Saves/AZULA.D2S");
        for target in [&to, &same_in_another_case] {
            let already_there = io::Result::<()>::Err(io::ErrorKind::AlreadyExists.into());
            assert_eq!(
                FsSaveStore.copy_new_file(&from, target),
                Err(unwritable(target, already_there))
            );
        }
        assert_eq!(names(&dir.path().join("Saves")), ["Azula.d2s"]);
        assert_eq!(fs::read(&to).expect("read"), b"old");
    }

    #[tag(unit)]
    #[test]
    fn an_absent_file_cannot_be_copied_to_a_new_file_and_nothing_is_created() {
        let dir = TempDir::new().expect("temporary folder");
        let from = dir.path().join("Absent.d2s");
        let to = dir.path().join("Azula.d2s");
        let temporary = dir.path().join("Azula.d2s.tmp");
        assert_eq!(
            FsSaveStore.copy_new_file(&from, &to),
            Err(unwritable(&to, fs::copy(&from, &temporary)))
        );
        assert_eq!(names(dir.path()), Vec::<String>::new());
    }

    /// Makes `file` read-only, or writable again.
    fn set_read_only(file: &Path, read_only: bool) {
        let mut permissions = fs::metadata(file).expect("metadata").permissions();
        permissions.set_readonly(read_only);
        fs::set_permissions(file, permissions).expect("permissions");
    }

    #[tag(unit)]
    #[test]
    fn a_file_is_copied_whole_onto_an_absent_or_an_existing_target() {
        let dir = TempDir::new().expect("temporary folder");
        let from = dir.path().join("Azula.d2s");
        write(&from, b"\x55\xAA\x55\xAA", 0);
        let absent = dir.path().join("Azula.d2s.bak");
        let existing = dir.path().join("Old.d2s.bak");
        write(&existing, b"an older and longer content", 0);
        for to in [&absent, &existing] {
            FsSaveStore.copy_file(&from, to).expect("copied");
            assert_eq!(fs::read(to).expect("read"), b"\x55\xAA\x55\xAA");
        }
        assert_eq!(fs::read(&from).expect("read"), b"\x55\xAA\x55\xAA");
    }

    #[tag(unit)]
    #[test]
    fn an_absent_file_cannot_be_copied_and_nothing_is_created() {
        let dir = TempDir::new().expect("temporary folder");
        let from = dir.path().join("Absent.d2s");
        let to = dir.path().join("Absent.d2s.bak");
        assert_eq!(
            FsSaveStore.copy_file(&from, &to),
            Err(SaveStoreError::Unreadable {
                file: from.clone(),
                reason: reason(File::open(&from)),
            })
        );
        assert_eq!(names(dir.path()), Vec::<String>::new());
    }

    #[tag(unit)]
    #[test]
    fn a_copy_into_an_absent_folder_or_onto_a_read_only_file_is_refused() {
        let dir = TempDir::new().expect("temporary folder");
        let from = dir.path().join("Azula.d2s");
        write(&from, b"save", 0);
        let in_absent_folder = dir.path().join("Absent/Azula.d2s.bak");
        assert_eq!(
            FsSaveStore.copy_file(&from, &in_absent_folder),
            Err(unwritable(
                &in_absent_folder,
                File::create(&in_absent_folder)
            ))
        );
        let read_only = dir.path().join("Azula.d2s.bak");
        write(&read_only, b"old", 0);
        set_read_only(&read_only, true);
        let refused = FsSaveStore.copy_file(&from, &read_only);
        let expected = unwritable(&read_only, File::create(&read_only));
        let content = fs::read(&read_only).expect("read");
        set_read_only(&read_only, false);
        assert_eq!((refused, content), (Err(expected), b"old".to_vec()));
    }

    #[tag(unit)]
    #[test]
    fn a_file_is_written_whole_whether_it_is_absent_or_longer() {
        let dir = TempDir::new().expect("temporary folder");
        let file = dir.path().join("Azula.d2s.tmp");
        FsSaveStore
            .write_file(&file, b"a longer first content")
            .expect("written");
        assert_eq!(fs::read(&file).expect("read"), b"a longer first content");
        FsSaveStore
            .write_file(&file, b"\x55\xAA")
            .expect("rewritten");
        assert_eq!(fs::read(&file).expect("read"), b"\x55\xAA");
    }

    #[tag(unit)]
    #[test]
    fn a_file_cannot_be_written_into_an_absent_folder_or_over_a_read_only_file() {
        let dir = TempDir::new().expect("temporary folder");
        let in_absent_folder = dir.path().join("Absent/Azula.d2s.tmp");
        assert_eq!(
            FsSaveStore.write_file(&in_absent_folder, b"save"),
            Err(unwritable(
                &in_absent_folder,
                File::create(&in_absent_folder)
            ))
        );
        let read_only = dir.path().join("Azula.d2s.tmp");
        write(&read_only, b"old", 0);
        set_read_only(&read_only, true);
        let refused = FsSaveStore.write_file(&read_only, b"new");
        let expected = unwritable(&read_only, File::create(&read_only));
        let content = fs::read(&read_only).expect("read");
        set_read_only(&read_only, false);
        assert_eq!((refused, content), (Err(expected), b"old".to_vec()));
    }

    #[tag(unit)]
    #[test]
    fn a_file_replaces_an_existing_or_an_absent_target_and_disappears() {
        let dir = TempDir::new().expect("temporary folder");
        let from = dir.path().join("Azula.d2s.tmp");
        let existing = dir.path().join("Azula.d2s");
        write(&existing, b"an older and longer content", 0);
        let absent = dir.path().join("Mules.d2s");
        for to in [&existing, &absent] {
            write(&from, b"new", 0);
            FsSaveStore.replace_file(&from, to).expect("replaced");
            assert_eq!(fs::read(to).expect("read"), b"new");
        }
        assert_eq!(names(dir.path()), ["Azula.d2s", "Mules.d2s"]);
    }

    #[tag(unit)]
    #[test]
    fn an_absent_file_replaces_nothing() {
        let dir = TempDir::new().expect("temporary folder");
        let from = dir.path().join("Absent.d2s.tmp");
        let to = dir.path().join("Azula.d2s");
        write(&to, b"save", 0);
        assert_eq!(
            FsSaveStore.replace_file(&from, &to),
            Err(unwritable(&from, fs::rename(&from, &to)))
        );
        assert_eq!(fs::read(&to).expect("read"), b"save");
    }

    #[tag(unit)]
    #[test]
    fn a_file_cannot_replace_a_read_only_target_and_both_stay_as_they_were() {
        let dir = TempDir::new().expect("temporary folder");
        let from = dir.path().join("Azula.d2s.tmp");
        write(&from, b"new", 0);
        let to = dir.path().join("Azula.d2s");
        write(&to, b"old", 0);
        set_read_only(&to, true);
        let refused = FsSaveStore.replace_file(&from, &to);
        let expected = unwritable(&from, fs::rename(&from, &to));
        let contents = (fs::read(&from).expect("read"), fs::read(&to).expect("read"));
        set_read_only(&to, false);
        assert_eq!(
            (refused, contents),
            (Err(expected), (b"new".to_vec(), b"old".to_vec()))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_file_is_deleted_once() {
        let dir = TempDir::new().expect("temporary folder");
        let file = dir.path().join("Azula.d2s.bak");
        write(&file, b"save", 0);
        write(&dir.path().join("Azula.d2s"), b"save", 0);
        FsSaveStore.delete_file(&file).expect("deleted");
        assert_eq!(names(dir.path()), ["Azula.d2s"]);
        assert_eq!(
            FsSaveStore.delete_file(&file),
            Err(unwritable(&file, fs::remove_file(&file)))
        );
    }
}
