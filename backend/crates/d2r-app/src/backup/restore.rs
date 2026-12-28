//! Restore of a character from a dated backup into the saves.

use std::path::{Path, PathBuf};

use d2r_core::game_mode::GameMode;
use d2r_core::save_files::extension;
use d2r_core::search::spell_ligatures;

use crate::backup::copies::day_dir;
use crate::backup::mode_files::character_mode;
use crate::backup::restore_dto::RestoreResult;
use crate::backup::restore_error::RestoreError;
use crate::error_chain::ErrorChain;
use crate::game_process::GameProbe;
use crate::save_files::{
    character_files, eq_ignore_case, exists, file_name, is_archive_folder, resolve_folder,
};
use crate::save_store::{SaveRewriter, SaveStoreError, SaveWriter};
use crate::saves_write_lock::SavesWriteLock;
use crate::scan::library::Invalidate;
use crate::storage_layout::SET_ASIDE_DIR;
use crate::time::clock::Clock;

/// A character of a dated backup to restore.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RestoreRequest<'a> {
    /// Dated folder of the backup, `YYYYMMDD-<suffix of its mode>`.
    pub day: &'a str,
    /// Archive folder of the character in the backup, none or blank for the top of it.
    pub folder: Option<&'a str>,
    /// Name of the character.
    pub name: &'a str,
}

/// Restore of the characters of the backups.
pub struct RestoreService<S, G, C, L> {
    store: S,
    game: G,
    clock: C,
    library: L,
    writes: SavesWriteLock,
    data_dir: PathBuf,
}

impl<S: SaveWriter + SaveRewriter, G: GameProbe, C: Clock, L: Invalidate>
    RestoreService<S, G, C, L>
{
    /// The restore through `store`, its writes under the shared lock `writes`, the replaced
    /// characters set aside in the data folder `data_dir`.
    pub fn new(
        store: S,
        game: G,
        clock: C,
        library: L,
        writes: SavesWriteLock,
        data_dir: PathBuf,
    ) -> Self {
        RestoreService {
            store,
            game,
            clock,
            library,
            writes,
            data_dir,
        }
    }

    /// Restores the character `request` of the backups of the mode `mode` of `copies_dir` into
    /// the saves folder `saves_dir`; refused while the game runs. Everything is checked before
    /// the first write.
    pub fn restore(
        &self,
        saves_dir: &Path,
        copies_dir: &Path,
        mode: GameMode,
        request: RestoreRequest<'_>,
    ) -> Result<RestoreResult, RestoreError> {
        let _writes = self.writes.hold();
        if self.game.is_running() {
            return Err(RestoreError::GameRunning);
        }
        let plan = self.plan(saves_dir, copies_dir, mode, request)?;
        let written = self.write(&plan);
        self.library.invalidate();
        written?;
        let into = if plan.folder.is_empty() {
            "(active)"
        } else {
            &plan.folder
        };
        match &plan.set_aside {
            Some(set_aside) => tracing::info!(
                "{} restored from the backup {} into {into}, the current one set aside in {}",
                request.name,
                request.day,
                set_aside.path
            ),
            None => tracing::info!(
                "{} restored from the backup {} into {into}",
                request.name,
                request.day
            ),
        }
        let files = plan.sources.iter().map(|file| file_name(file)).collect();
        Ok(RestoreResult {
            name: request.name.to_owned(),
            folder: plan.folder,
            replaced: plan.set_aside.is_some(),
            set_aside: plan.set_aside.map(|set_aside| set_aside.path),
            files,
        })
    }

    /// What restoring `request` writes, once every check passed.
    fn plan(
        &self,
        saves_dir: &Path,
        copies_dir: &Path,
        mode: GameMode,
        request: RestoreRequest<'_>,
    ) -> Result<Plan, RestoreError> {
        let sources = self.sources(copies_dir, mode, request)?;
        if !self.store.is_directory(saves_dir) {
            return Err(RestoreError::SavesDirNotFound {
                dir: saves_dir.to_path_buf(),
            });
        }
        let mut found = self.current(saves_dir, request.name)?;
        if found.len() > 1 {
            return Err(RestoreError::SeveralCharacters {
                name: request.name.to_owned(),
                folders: found
                    .iter()
                    .map(|(dir, _)| folder_name(saves_dir, dir))
                    .collect(),
            });
        }
        let (target_dir, current) = match found.pop() {
            Some(found) => found,
            None => (resolve_folder(saves_dir, request.folder)?, Vec::new()),
        };
        let set_aside = if current.is_empty() {
            None
        } else {
            Some(self.set_aside(request.name, current)?)
        };
        let replaced = set_aside
            .as_ref()
            .map_or(&[][..], |set_aside| &set_aside.files);
        if let Some(file) = sources.iter().map(|source| file_name(source)).find(|file| {
            exists(&self.store, &target_dir.join(file))
                && !replaced
                    .iter()
                    .any(|current| eq_ignore_case(&file_name(current), file))
        }) {
            return Err(RestoreError::FileExists {
                file,
                name: request.name.to_owned(),
            });
        }
        Ok(Plan {
            sources,
            folder: folder_name(saves_dir, &target_dir),
            target_dir,
            set_aside,
        })
    }

    /// The files of the character `request` in its place of the backup of the mode `mode`, a
    /// save among them; refused when that save is not of the mode `mode` (or cannot be read).
    fn sources(
        &self,
        copies_dir: &Path,
        mode: GameMode,
        request: RestoreRequest<'_>,
    ) -> Result<Vec<PathBuf>, RestoreError> {
        let backup_dir = day_dir(&self.store, copies_dir, request.day, mode)?;
        let source_dir = resolve_folder(&backup_dir, request.folder)?;
        let sources = if self.store.is_directory(&source_dir) {
            character_files(&self.store, &source_dir, request.name)?
        } else {
            Vec::new()
        };
        let Some(save) = sources.iter().find(|file| is_save(&file_name(file))) else {
            return Err(RestoreError::CharacterNotFound {
                name: request.name.to_owned(),
                day: request.day.to_owned(),
            });
        };
        if character_mode(&self.store.read(save)?) != Ok(Some(mode)) {
            tracing::info!(
                "Restore of {} from the backup {} refused: its save is not of the game mode \
                 shown ({mode})",
                request.name,
                request.day
            );
            return Err(RestoreError::DifferentGameMode {
                name: request.name.to_owned(),
                day: request.day.to_owned(),
            });
        }
        Ok(sources)
    }

    /// The characters named `name` in the saves folder `saves_dir`: the folder of each (the
    /// saves folder first, then its archive folders by name) and its files.
    fn current(
        &self,
        saves_dir: &Path,
        name: &str,
    ) -> Result<Vec<(PathBuf, Vec<PathBuf>)>, RestoreError> {
        let mut archive_folders: Vec<PathBuf> = self
            .store
            .list(saves_dir)?
            .into_iter()
            .filter(|entry| is_archive_folder(&self.store, entry))
            .collect();
        archive_folders.sort_by_cached_key(|dir| spell_ligatures(&file_name(dir)));
        let mut found = Vec::new();
        for folder in std::iter::once(saves_dir.to_path_buf()).chain(archive_folders) {
            let files = character_files(&self.store, &folder, name)?;
            if files.iter().any(|file| is_save(&file_name(file))) {
                found.push((folder, files));
            }
        }
        Ok(found)
    }

    /// Where the files `files` of the current character `name` go:
    /// `<data folder>\set-aside\YYYYMMDD\<name>-HHMMSS`, at the local date and time of now.
    /// Refused if that folder already exists.
    fn set_aside(&self, name: &str, files: Vec<PathBuf>) -> Result<SetAside, RestoreError> {
        let now = self.clock.local_date_time(self.clock.now());
        let day = format!("{:04}{:02}{:02}", now.year, now.month, now.day);
        let folder = format!("{name}-{:02}{:02}{:02}", now.hour, now.minute, now.second);
        let root = self.data_dir.join(SET_ASIDE_DIR);
        let folders = [root.clone(), root.join(&day), root.join(&day).join(&folder)];
        let path = folders[2].display().to_string();
        if exists(&self.store, &folders[2]) {
            return Err(RestoreError::SetAsideExists { path });
        }
        Ok(SetAside {
            files,
            folders,
            path,
        })
    }

    /// Writes `plan`: the target folder and the set-aside folders created if missing, the
    /// files of the current character copied aside, each copy checked, then the originals
    /// deleted, and the files of the backup copied. Nothing of the saves is moved: the data
    /// folder may be on another drive. If a write fails, what was done is undone, the last
    /// first; a set-aside copy whose original cannot be put back is kept.
    fn write(&self, plan: &Plan) -> Result<(), RestoreError> {
        let mut done = Done::default();
        let Err(error) = self.write_steps(plan, &mut done) else {
            return Ok(());
        };
        let kept = self.undo(&done);
        let kept_in = plan
            .set_aside
            .as_ref()
            .filter(|_| kept)
            .map(|set_aside| set_aside.path.clone());
        Err(match (error, kept_in) {
            (RestoreError::Interrupted(failure), Some(path)) => {
                RestoreError::InterruptedSetAsideKept { failure, path }
            }
            (error, _) => error,
        })
    }

    /// The writes of `plan`, each one added to `done` once it succeeded.
    fn write_steps(&self, plan: &Plan, done: &mut Done) -> Result<(), RestoreError> {
        let io = RestoreError::Interrupted;
        let folders = plan
            .set_aside
            .iter()
            .flat_map(|set_aside| &set_aside.folders);
        for folder in std::iter::once(&plan.target_dir).chain(folders) {
            if !self.store.is_directory(folder) {
                self.store.create_folder(folder).map_err(io)?;
                done.folders.push(folder.clone());
            }
        }
        if let Some(set_aside) = &plan.set_aside {
            for original in &set_aside.files {
                let copy = set_aside.folders[2].join(file_name(original));
                self.store.copy_new_file(original, &copy).map_err(io)?;
                done.copies.push(SetAsideCopy {
                    original: original.clone(),
                    copy,
                    deleted: false,
                });
            }
        }
        for copy in &done.copies {
            if self.store.read(&copy.original).map_err(io)?
                != self.store.read(&copy.copy).map_err(io)?
            {
                return Err(RestoreError::SetAsideCopyDiffers {
                    file: copy.copy.clone(),
                });
            }
        }
        for copy in &mut done.copies {
            self.store.delete_file(&copy.original).map_err(io)?;
            copy.deleted = true;
        }
        for source in &plan.sources {
            let to = plan.target_dir.join(file_name(source));
            self.store.copy_new_file(source, &to).map_err(io)?;
            done.restored.push(to);
        }
        Ok(())
    }

    /// Undoes `done`, the last write first, logging what cannot be undone; whether a set-aside
    /// copy was kept.
    fn undo(&self, done: &Done) -> bool {
        for file in done.restored.iter().rev() {
            logged(self.store.delete_file(file));
        }
        let mut kept = false;
        for copy in done.copies.iter().rev() {
            kept |= !self.remove_copy(copy);
        }
        for folder in done.folders.iter().rev() {
            logged(self.store.delete_folder(folder));
        }
        kept
    }

    /// Puts the original of `copy` back if it was deleted, then removes the copy; `false`, the
    /// copy kept, if the original is not back as it was.
    fn remove_copy(&self, copy: &SetAsideCopy) -> bool {
        if copy.deleted {
            logged(self.store.copy_new_file(&copy.copy, &copy.original));
            if !self.same_content(&copy.original, &copy.copy) {
                tracing::error!(
                    "The set-aside copy {} is kept: its original could not be put back",
                    copy.copy.display()
                );
                return false;
            }
        }
        logged(self.store.delete_file(&copy.copy));
        true
    }

    /// Whether the files `a` and `b` can both be read and have the same content.
    fn same_content(&self, a: &Path, b: &Path) -> bool {
        matches!((self.store.read(a), self.store.read(b)), (Ok(a), Ok(b)) if a == b)
    }
}

/// Logs the failure of a step of the undo of a restore, if any.
fn logged(undone: Result<(), SaveStoreError>) {
    if let Err(failure) = undone {
        tracing::error!("Cannot undo a step of a restore: {}", ErrorChain(&failure));
    }
}

/// The writes of a restore that succeeded, undone if a later one fails.
#[derive(Default)]
struct Done {
    /// Folders created.
    folders: Vec<PathBuf>,
    /// Files of the current character copied aside.
    copies: Vec<SetAsideCopy>,
    /// Files of the backup copied into the saves.
    restored: Vec<PathBuf>,
}

/// A file of the current character copied aside.
struct SetAsideCopy {
    /// The file, in the saves.
    original: PathBuf,
    /// Its copy, in the set-aside folder.
    copy: PathBuf,
    /// Whether the original was deleted.
    deleted: bool,
}

/// What a restore writes.
struct Plan {
    /// Files of the character in the backup.
    sources: Vec<PathBuf>,
    /// Folder they are copied into.
    target_dir: PathBuf,
    /// Name of that folder, empty for the saves folder itself.
    folder: String,
    /// The current character, if any.
    set_aside: Option<SetAside>,
}

/// The current character, set aside in the data folder.
struct SetAside {
    /// Its files.
    files: Vec<PathBuf>,
    /// The folder of the set-aside versions, the one of the day, then the one of the
    /// character, where its files go.
    folders: [PathBuf; 3],
    /// That last folder, its full path as Windows writes it.
    path: String,
}

/// Whether the file is a save of a character (`.d2s`, regardless of case).
fn is_save(file_name: &str) -> bool {
    eq_ignore_case(extension(file_name), "d2s")
}

/// Name of the folder `dir` of the saves folder `saves_dir`, empty for the saves folder itself.
fn folder_name(saves_dir: &Path, dir: &Path) -> String {
    if dir == saves_dir {
        String::new()
    } else {
        file_name(dir)
    }
}

#[cfg(test)]
mod tests {
    use std::hash::{DefaultHasher, Hash, Hasher};
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    use d2r_core::game_mode::GameMode;
    use d2r_core::save_files::FolderNameError;
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{RestoreRequest, RestoreService};
    use crate::backup::restore_dto::RestoreResult;
    use crate::backup::restore_error::RestoreError;
    use crate::game_process::GameProbe;
    use crate::save_store::{SaveStore, SaveStoreError};
    use crate::saves_write_lock::SavesWriteLock;
    use crate::scan::library::Invalidate;
    use crate::testing::clock::FakeClock;
    use crate::testing::disk::FakeDisk;
    use crate::testing::log_capture::captured;

    const LYDIA: &[u8] = include_bytes!("../../../../testdata/saves/Lydia.d2s");
    const EIKAR: &[u8] = include_bytes!("../../../../testdata/saves/Eikar.d2s");
    const HARDCORE: &[u8] = include_bytes!("../../../../testdata/saves/TestHardcore.d2s");

    /// Folder of the saves.
    const SAVES: &str = "saves";
    /// Folder of the copies.
    const COPIES: &str = "copies";
    /// Data folder, where the replaced characters are set aside.
    const DATA: &str = "data";
    /// The backup of the day `DAY`.
    const BACKUP: &str = "copies/20261210-ROTW";
    /// Day of the backup.
    const DAY: &str = "20261210-ROTW";

    /// 2026-12-16T13:30:12Z, 14:30:12 in the time zone of the tests (one hour ahead of UTC).
    const NOW: i64 = 1_797_427_812_000;

    /// Game whose state is set by the test.
    #[derive(Default)]
    struct FakeGame(AtomicBool);

    impl GameProbe for &FakeGame {
        fn is_running(&self) -> bool {
            self.0.load(Ordering::SeqCst)
        }
    }

    /// Library that counts its invalidations.
    #[derive(Default)]
    struct FakeLibrary(AtomicUsize);

    impl Invalidate for FakeLibrary {
        fn invalidate(&self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    /// A disk, the game, the library and the lock of the writes of a test.
    struct Fixture {
        disk: FakeDisk,
        game: FakeGame,
        library: FakeLibrary,
        writes: SavesWriteLock,
    }

    impl Fixture {
        /// The disk `disk`, the game stopped.
        fn new(disk: FakeDisk) -> Self {
            Fixture {
                disk,
                game: FakeGame::default(),
                library: FakeLibrary::default(),
                writes: SavesWriteLock::default(),
            }
        }

        /// Restores `name` of the folder `folder` of the backup of the day `day`.
        fn restore_from(
            &self,
            day: &str,
            folder: Option<&str>,
            name: &str,
        ) -> Result<RestoreResult, RestoreError> {
            let clock = FakeClock::new(NOW, 0).in_zone(|_| 3600);
            RestoreService::new(
                self.disk.clone(),
                &self.game,
                clock,
                &self.library,
                self.writes.clone(),
                PathBuf::from(DATA),
            )
            .restore(
                Path::new(SAVES),
                Path::new(COPIES),
                GameMode::default(),
                RestoreRequest { day, folder, name },
            )
        }

        /// Restores `name` of the folder `folder` of the backup of `DAY`.
        fn restore(&self, folder: Option<&str>, name: &str) -> Result<RestoreResult, RestoreError> {
            self.restore_from(DAY, folder, name)
        }

        fn invalidations(&self) -> usize {
            self.library.0.load(Ordering::SeqCst)
        }
    }

    /// The folder `folder` and the files of the character `name` in it: its save `save`, and
    /// a key file holding `<name> <version>`.
    fn character(disk: FakeDisk, folder: &str, name: &str, save: &[u8], version: &str) -> FakeDisk {
        disk.with_folder(folder)
            .with_file(&format!("{folder}/{name}.d2s"), save)
            .with_file(&format!("{folder}/{name}.key"), format!("{name} {version}"))
    }

    /// The saves folder, empty, the data folder, and the backup of `DAY`, holding Lydia at its
    /// top and Eikar in its archive folder `Mules`. No move is possible: the data folder may be
    /// on another drive than the saves.
    fn disk() -> FakeDisk {
        let disk = FakeDisk::default()
            .with_folder(SAVES)
            .with_folder(COPIES)
            .with_folder(DATA)
            .with_moves_left(0);
        let disk = character(disk, BACKUP, "Lydia", LYDIA, "backup");
        character(disk, "copies/20261210-ROTW/Mules", "Eikar", EIKAR, "backup")
    }

    fn strings(texts: &[&str]) -> Vec<String> {
        texts.iter().map(|text| (*text).to_owned()).collect()
    }

    #[tag(integration)]
    #[test]
    fn a_character_absent_from_the_saves_is_copied_to_the_top_like_in_the_backup() {
        let fixture = Fixture::new(disk());
        assert_eq!(
            fixture.restore(None, "Lydia"),
            Ok(RestoreResult {
                name: "Lydia".to_owned(),
                folder: String::new(),
                replaced: false,
                set_aside: None,
                files: strings(&["Lydia.d2s", "Lydia.key"]),
            })
        );
        assert_eq!(fixture.disk.names(SAVES), ["Lydia.d2s", "Lydia.key"]);
        assert_eq!(
            fixture.disk.read(Path::new("saves/Lydia.d2s")),
            Ok(LYDIA.to_vec())
        );
        assert_eq!(fixture.disk.content("saves/Lydia.key"), "Lydia backup");
        // the backup is never changed
        assert_eq!(
            fixture.disk.names(BACKUP),
            ["Lydia.d2s", "Lydia.key", "Mules"]
        );
        assert_eq!(fixture.invalidations(), 1);
    }

    #[tag(integration)]
    #[test]
    fn a_character_absent_from_the_saves_goes_to_its_archive_folder_created_if_missing() {
        let fixture = Fixture::new(disk());
        let restored = fixture.restore(Some(" Mules "), "Eikar").expect("restored");
        assert_eq!(
            (restored.name.as_str(), restored.folder.as_str()),
            ("Eikar", "Mules")
        );
        assert_eq!(fixture.disk.names(SAVES), ["Mules"]);
        assert_eq!(
            fixture.disk.names("saves/Mules"),
            ["Eikar.d2s", "Eikar.key"]
        );
        // into the folder when it already exists
        let fixture = Fixture::new(disk().with_folder("saves/Mules"));
        assert_eq!(
            fixture.restore(Some("Mules"), "Eikar").map(|r| r.folder),
            Ok("Mules".to_owned())
        );
        assert_eq!(
            fixture.disk.names("saves/Mules"),
            ["Eikar.d2s", "Eikar.key"]
        );
    }

    /// Where the current version of Lydia goes: its full path, as Windows writes it.
    const SET_ASIDE: &str = r"data\set-aside\20261216\Lydia-143012";

    /// `file` of the set-aside folder of Lydia.
    fn set_aside(file: &str) -> String {
        format!("{SET_ASIDE}\\{file}")
    }

    #[tag(integration)]
    #[test]
    fn the_current_character_is_copied_to_the_data_folder_then_the_backup_takes_its_place() {
        let fixture = Fixture::new(character(disk(), SAVES, "Lydia", EIKAR, "current"));
        assert_eq!(
            fixture.restore(None, "Lydia"),
            Ok(RestoreResult {
                name: "Lydia".to_owned(),
                folder: String::new(),
                replaced: true,
                set_aside: Some(SET_ASIDE.to_owned()),
                files: strings(&["Lydia.d2s", "Lydia.key"]),
            })
        );
        // nothing is written to a folder of the saves but the files restored
        assert_eq!(fixture.disk.names(SAVES), ["Lydia.d2s", "Lydia.key"]);
        assert_eq!(fixture.disk.content("saves/Lydia.key"), "Lydia backup");
        assert_eq!(
            fixture.disk.read(Path::new("saves/Lydia.d2s")),
            Ok(LYDIA.to_vec())
        );
        assert_eq!(fixture.disk.names(SET_ASIDE), ["Lydia.d2s", "Lydia.key"]);
        assert_eq!(
            fixture.disk.content(&set_aside("Lydia.key")),
            "Lydia current"
        );
        assert_eq!(
            fixture.disk.read(Path::new(&set_aside("Lydia.d2s"))),
            Ok(EIKAR.to_vec())
        );
    }

    #[tag(integration)]
    #[test]
    fn the_backup_takes_the_place_of_the_current_character_wherever_it_is() {
        // archived now, active in the backup
        let fixture = Fixture::new(character(disk(), "saves/Old", "lydia", EIKAR, "current"));
        let restored = fixture.restore(None, "Lydia").expect("restored");
        assert_eq!((restored.folder.as_str(), restored.replaced), ("Old", true));
        assert_eq!(fixture.disk.names(SAVES), ["Old"]);
        assert_eq!(fixture.disk.names("saves/Old"), ["Lydia.d2s", "Lydia.key"]);
        assert_eq!(fixture.disk.names(SET_ASIDE), ["lydia.d2s", "lydia.key"]);
        // active now, archived in the backup
        let fixture = Fixture::new(character(disk(), SAVES, "Eikar", LYDIA, "current"));
        let restored = fixture.restore(Some("Mules"), "Eikar").expect("restored");
        assert_eq!((restored.folder.as_str(), restored.replaced), ("", true));
        assert_eq!(fixture.disk.names(SAVES), ["Eikar.d2s", "Eikar.key"]);
        assert_eq!(fixture.disk.content("saves/Eikar.key"), "Eikar backup");
    }

    /// Every entry of the disk and a hash of the content of its files, sorted by path.
    fn tree(disk: &FakeDisk) -> Vec<(PathBuf, Option<u64>)> {
        let mut entries = Vec::new();
        let mut pending: Vec<PathBuf> = disk.names("").iter().map(PathBuf::from).collect();
        while let Some(entry) = pending.pop() {
            if disk.is_directory(&entry) {
                pending.extend(disk.list(&entry).expect("listable"));
                entries.push((entry, None));
            } else {
                let mut hasher = DefaultHasher::new();
                disk.read(&entry).expect("readable").hash(&mut hasher);
                entries.push((entry, Some(hasher.finish())));
            }
        }
        entries.sort();
        entries
    }

    /// Checks that `restore` is refused with `error`, nothing written and the library kept.
    fn assert_refused(
        fixture: &Fixture,
        restore: impl FnOnce(&Fixture) -> Result<RestoreResult, RestoreError>,
        error: RestoreError,
    ) {
        let before = tree(&fixture.disk);
        assert_eq!(restore(fixture), Err(error));
        assert_eq!(tree(&fixture.disk), before);
        assert_eq!(fixture.invalidations(), 0);
    }

    fn character_not_found(name: &str, day: &str) -> RestoreError {
        RestoreError::CharacterNotFound {
            name: name.to_owned(),
            day: day.to_owned(),
        }
    }

    #[tag(integration)]
    #[test]
    fn a_restore_is_refused_while_the_game_runs() {
        let fixture = Fixture::new(character(disk(), SAVES, "Lydia", EIKAR, "current"));
        fixture.game.0.store(true, Ordering::SeqCst);
        assert_refused(
            &fixture,
            |f| f.restore(None, "Lydia"),
            RestoreError::GameRunning,
        );
    }

    #[tag(integration)]
    #[test]
    fn a_day_without_a_backup_of_the_mode_is_not_found() {
        let disk = character(disk(), "copies/20261210", "Lydia", LYDIA, "old")
            .with_folder("copies/20261211-ROTW")
            .with_folder("copies/20261210-ROTW-HC")
            .with_file("copies/20261210-ROTW-HC/Lydia.d2s", LYDIA);
        let fixture = Fixture::new(disk);
        for day in [
            "20261212-ROTW",
            "2026-12-10-ROTW",
            "../20261211-ROTW",
            "20261332-ROTW",
            "20261210",
            "20261210-ROTW-HC",
        ] {
            assert_refused(
                &fixture,
                |f| f.restore_from(day, None, "Lydia"),
                RestoreError::BackupNotFound {
                    day: day.to_owned(),
                },
            );
        }
    }

    #[tag(integration)]
    #[test]
    fn a_character_of_the_backup_of_another_mode_or_unreadable_is_not_restored() {
        let disk = character(disk(), BACKUP, "Hard", HARDCORE, "backup")
            .with_file("copies/20261210-ROTW/Broken.d2s", "not a save");
        let fixture = Fixture::new(disk);
        for name in ["Hard", "Broken"] {
            let (_, logged) = captured(|| {
                assert_refused(
                    &fixture,
                    |f| f.restore(None, name),
                    RestoreError::DifferentGameMode {
                        name: name.to_owned(),
                        day: DAY.to_owned(),
                    },
                );
            });
            assert_eq!(
                logged,
                [(
                    Level::INFO,
                    format!(
                        "Restore of {name} from the backup {DAY} refused: its save is not of the \
                         game mode shown (Reign of the Warlock, softcore)"
                    )
                )]
            );
        }
    }

    #[tag(integration)]
    #[test]
    fn a_save_of_the_backup_that_cannot_be_read_refuses_the_restore() {
        let fixture = Fixture::new(disk().with_unreadable("copies/20261210-ROTW/Lydia.d2s"));
        assert_eq!(
            fixture.restore(None, "Lydia"),
            Err(RestoreError::Store(SaveStoreError::Unreadable {
                file: PathBuf::from("copies/20261210-ROTW/Lydia.d2s"),
                reason: "unreadable".to_owned(),
            }))
        );
        assert_eq!(fixture.disk.names(SAVES), Vec::<String>::new());
        assert_eq!(fixture.invalidations(), 0);
    }

    #[tag(integration)]
    #[test]
    fn an_invalid_folder_name_is_refused() {
        let fixture = Fixture::new(disk());
        assert_refused(
            &fixture,
            |f| f.restore(Some("../Mules"), "Eikar"),
            RestoreError::FolderName(FolderNameError::Invalid {
                name: "../Mules".to_owned(),
            }),
        );
    }

    #[tag(integration)]
    #[test]
    fn a_character_absent_from_its_place_in_the_backup_is_not_found() {
        let disk = disk()
            .with_file("copies/20261210-ROTW/Ghost.key", "no save")
            .with_folder("copies/20261210-ROTW/Ilda.d2s");
        let fixture = Fixture::new(disk);
        for (folder, name) in [
            (None, "Eikar"),
            (Some("Mules"), "Lydia"),
            (Some("Absent"), "Lydia"),
            (None, "Ghost"),
            (None, "Ilda"),
        ] {
            assert_refused(
                &fixture,
                |f| f.restore(folder, name),
                character_not_found(name, DAY),
            );
        }
    }

    #[tag(integration)]
    #[test]
    fn a_restore_into_an_absent_saves_folder_is_refused() {
        let fixture = Fixture::new(disk().with_file("saves2", ""));
        let restore = |f: &Fixture| {
            RestoreService::new(
                f.disk.clone(),
                &f.game,
                FakeClock::new(NOW, 0),
                &f.library,
                f.writes.clone(),
                PathBuf::from(DATA),
            )
            .restore(
                Path::new("saves2"),
                Path::new(COPIES),
                GameMode::default(),
                RestoreRequest {
                    day: DAY,
                    folder: None,
                    name: "Lydia",
                },
            )
        };
        assert_refused(
            &fixture,
            restore,
            RestoreError::SavesDirNotFound {
                dir: PathBuf::from("saves2"),
            },
        );
    }

    #[tag(integration)]
    #[test]
    fn a_folder_named_backup_holding_characters_does_not_stop_a_restore() {
        let disk = character(disk(), "saves/Backup", "Ilda", EIKAR, "archived");
        let fixture = Fixture::new(disk);
        assert_eq!(
            fixture.restore(None, "Lydia").map(|r| r.folder),
            Ok(String::new())
        );
        assert_eq!(fixture.disk.names("saves/Backup"), ["Ilda.d2s", "Ilda.key"]);
    }

    #[tag(integration)]
    #[test]
    fn a_character_archived_in_a_folder_named_backup_is_restored_like_any_other() {
        // absent from the saves: into its folder of the backup, created
        let backup = || {
            character(
                disk(),
                "copies/20261210-ROTW/backup",
                "Ilda",
                EIKAR,
                "backup",
            )
        };
        let fixture = Fixture::new(backup());
        assert_eq!(
            fixture.restore(Some("backup"), "Ilda").map(|r| r.folder),
            Ok("backup".to_owned())
        );
        assert_eq!(fixture.disk.names("saves/backup"), ["Ilda.d2s", "Ilda.key"]);
        // archived there now: replaced in its place
        let fixture = Fixture::new(character(
            backup(),
            "saves/Backup",
            "Ilda",
            LYDIA,
            "current",
        ));
        let restored = fixture.restore(Some("backup"), "Ilda").expect("restored");
        assert_eq!(
            (restored.folder.as_str(), restored.replaced),
            ("Backup", true)
        );
        assert_eq!(fixture.disk.content("saves/Backup/Ilda.key"), "Ilda backup");
    }

    #[tag(integration)]
    #[test]
    fn a_character_in_several_folders_of_the_saves_is_not_restored() {
        let disk = character(disk(), SAVES, "Lydia", EIKAR, "active");
        let disk = character(disk, "saves/Old", "LYDIA", EIKAR, "old");
        let disk = character(disk, "saves/Mules", "lydia", EIKAR, "mule");
        // neither a save in a set-aside version, nor another file of the name
        let disk = character(
            disk,
            "saves/backup/20261215/Lydia-101010",
            "Lydia",
            EIKAR,
            "aside",
        )
        .with_folder("saves/Keys")
        .with_file("saves/Keys/Lydia.key", "key");
        let fixture = Fixture::new(disk);
        assert_refused(
            &fixture,
            |f| f.restore(None, "Lydia"),
            RestoreError::SeveralCharacters {
                name: "Lydia".to_owned(),
                folders: strings(&["", "Mules", "Old"]),
            },
        );
    }

    #[tag(integration)]
    #[test]
    fn the_folders_of_a_character_in_several_ones_are_named_a_ligature_as_its_two_letters() {
        let disk = ["saves/Zed", "saves/Ofir", "saves/Œuf", "saves/Odin"]
            .into_iter()
            .fold(disk(), |disk, folder| {
                character(disk, folder, "Lydia", EIKAR, "mule")
            });
        let fixture = Fixture::new(disk);
        assert_refused(
            &fixture,
            |f| f.restore(None, "Lydia"),
            RestoreError::SeveralCharacters {
                name: "Lydia".to_owned(),
                folders: strings(&["Odin", "Œuf", "Ofir", "Zed"]),
            },
        );
    }

    #[tag(integration)]
    #[test]
    fn a_set_aside_folder_already_there_is_never_reused() {
        let disk = character(disk(), SAVES, "Lydia", EIKAR, "current")
            .with_folder("data/set-aside")
            .with_folder("data/set-aside/20261216")
            .with_folder("data/set-aside/20261216/Lydia-143012");
        let fixture = Fixture::new(disk);
        assert_refused(
            &fixture,
            |f| f.restore(None, "Lydia"),
            RestoreError::SetAsideExists {
                path: SET_ASIDE.to_owned(),
            },
        );
    }

    #[tag(integration)]
    #[test]
    fn a_stray_file_of_the_name_in_the_target_folder_is_never_overwritten() {
        let file_exists = |file: &str| RestoreError::FileExists {
            file: file.to_owned(),
            name: "Lydia".to_owned(),
        };
        // a file left without a save
        let fixture = Fixture::new(disk().with_file("saves/Lydia.key", "orphan"));
        assert_refused(
            &fixture,
            |f| f.restore(None, "Lydia"),
            file_exists("Lydia.key"),
        );
        // a folder of the name, which the current character does not take away
        let disk = disk()
            .with_file("saves/Lydia.d2s", EIKAR)
            .with_folder("saves/Lydia.key");
        let fixture = Fixture::new(disk);
        assert_refused(
            &fixture,
            |f| f.restore(None, "Lydia"),
            file_exists("Lydia.key"),
        );
    }

    /// The restore interrupted by the failure to write `path`, the current Lydia kept in its
    /// set-aside folder.
    fn kept_aside(path: &str, reason: &str) -> RestoreError {
        RestoreError::InterruptedSetAsideKept {
            failure: SaveStoreError::Unwritable {
                path: PathBuf::from(path),
                reason: reason.to_owned(),
            },
            path: SET_ASIDE.to_owned(),
        }
    }

    fn interrupted(path: &str, reason: &str) -> RestoreError {
        RestoreError::Interrupted(SaveStoreError::Unwritable {
            path: PathBuf::from(path),
            reason: reason.to_owned(),
        })
    }

    /// Checks that restoring `name` of the folder `folder` of the backup fails with `error`,
    /// the disk left as it was, nothing logged and the library invalidated.
    fn assert_put_back(fixture: &Fixture, folder: Option<&str>, name: &str, error: RestoreError) {
        let before = tree(&fixture.disk);
        let (restored, logged) = captured(|| fixture.restore(folder, name));
        assert_eq!(restored, Err(error));
        assert_eq!(tree(&fixture.disk), before);
        assert_eq!(fixture.invalidations(), 1);
        // everything was put back: nothing to report in the logs
        assert!(logged.is_empty(), "{logged:?}");
    }

    /// Lydia (a save and a key file) at the top of the saves, a set-aside version of the day
    /// already in the data folder.
    fn replaced() -> FakeDisk {
        character(disk(), SAVES, "Lydia", EIKAR, "current")
            .with_folder("data/set-aside")
            .with_folder("data/set-aside/20261216")
            .with_folder("data/set-aside/20261216/Eikar-101010")
    }

    #[tag(integration)]
    #[test]
    fn a_copy_to_the_data_folder_that_fails_removes_the_copies_made_and_deletes_nothing() {
        // an original deleted would have to be put back, which is refused
        let fixture = Fixture::new(
            replaced()
                .with_copies_left(1)
                .with_refused("saves/Lydia.d2s"),
        );
        assert_put_back(
            &fixture,
            None,
            "Lydia",
            interrupted(&set_aside("Lydia.key"), "disk full"),
        );
        // the folders of the set-aside versions created by the restore are removed
        let fixture =
            Fixture::new(character(disk(), SAVES, "Lydia", EIKAR, "current").with_copies_left(0));
        assert_put_back(
            &fixture,
            None,
            "Lydia",
            interrupted(&set_aside("Lydia.d2s"), "disk full"),
        );
    }

    #[tag(integration)]
    #[test]
    fn a_copy_that_differs_from_its_original_is_removed_and_nothing_is_deleted() {
        // an original deleted would have to be put back, which is refused
        let fixture = Fixture::new(
            replaced()
                .with_altered_copy(&set_aside("Lydia.key"))
                .with_refused("saves/Lydia.d2s"),
        );
        assert_put_back(
            &fixture,
            None,
            "Lydia",
            RestoreError::SetAsideCopyDiffers {
                file: PathBuf::from(set_aside("Lydia.key")),
            },
        );
    }

    #[tag(integration)]
    #[test]
    fn a_deletion_that_fails_puts_back_the_originals_already_deleted() {
        let fixture = Fixture::new(replaced().with_undeletable("saves/Lydia.key"));
        assert_put_back(
            &fixture,
            None,
            "Lydia",
            interrupted("saves/Lydia.key", "refused"),
        );
    }

    #[tag(integration)]
    #[test]
    fn a_copy_of_the_backup_that_fails_puts_back_the_current_character() {
        // the current Lydia has no key file: the one of the backup is refused
        let disk = disk()
            .with_file("saves/Lydia.d2s", EIKAR)
            .with_refused("saves/Lydia.key");
        let fixture = Fixture::new(disk);
        assert_put_back(
            &fixture,
            None,
            "Lydia",
            interrupted("saves/Lydia.key", "refused"),
        );
    }

    #[tag(integration)]
    #[test]
    fn a_folder_that_cannot_be_created_puts_back_what_was_done() {
        let fixture = Fixture::new(disk().with_refused("saves/Mules"));
        assert_put_back(
            &fixture,
            Some("Mules"),
            "Eikar",
            interrupted("saves/Mules", "refused"),
        );
        let current = character(disk(), SAVES, "Lydia", EIKAR, "current")
            .with_refused("data/set-aside/20261216");
        let fixture = Fixture::new(current);
        assert_put_back(
            &fixture,
            None,
            "Lydia",
            interrupted("data/set-aside/20261216", "refused"),
        );
        // the target folder created is removed
        let fixture = Fixture::new(disk().with_copies_left(1));
        assert_put_back(
            &fixture,
            Some("Mules"),
            "Eikar",
            interrupted("saves/Mules/Eikar.key", "disk full"),
        );
    }

    #[tag(integration)]
    #[test]
    fn an_original_that_cannot_be_put_back_keeps_its_set_aside_copy() {
        // both originals deleted, then the copy of the key file of the backup is refused, and
        // so is the key file put back
        let disk =
            character(disk(), SAVES, "Lydia", EIKAR, "current").with_refused("saves/Lydia.key");
        let fixture = Fixture::new(disk);
        let (restored, logged) = captured(|| fixture.restore(None, "Lydia"));
        assert_eq!(restored, Err(kept_aside("saves/Lydia.key", "refused")));
        // the save is put back and its copy removed; the key file stays only in the data folder
        assert_eq!(fixture.disk.names(SAVES), ["Lydia.d2s"]);
        assert_eq!(
            fixture.disk.read(Path::new("saves/Lydia.d2s")),
            Ok(EIKAR.to_vec())
        );
        assert_eq!(fixture.disk.names(SET_ASIDE), ["Lydia.key"]);
        assert_eq!(
            fixture.disk.content(&set_aside("Lydia.key")),
            "Lydia current"
        );
        let errors: Vec<&String> = logged
            .iter()
            .filter(|(level, _)| *level == Level::ERROR)
            .map(|(_, message)| message)
            .collect();
        // the key file not put back, its copy kept, then the three folders, not empty
        assert_eq!(errors.len(), 5, "{logged:?}");
        assert_eq!(fixture.invalidations(), 1);
    }

    #[tag(integration)]
    #[test]
    fn a_set_aside_copy_is_kept_while_another_file_holds_the_place_of_its_original() {
        // both originals deleted, the save of the backup copied in place of the current one,
        // then its key file refused; the save of the backup cannot be deleted, so the current
        // save cannot be put back
        let disk = character(disk(), SAVES, "Lydia", EIKAR, "current")
            .with_undeletable_copy("saves/Lydia.d2s")
            .with_refused("saves/Lydia.key");
        let fixture = Fixture::new(disk);
        let (restored, logged) = captured(|| fixture.restore(None, "Lydia"));
        assert_eq!(restored, Err(kept_aside("saves/Lydia.key", "refused")));
        assert_eq!(fixture.disk.names(SAVES), ["Lydia.d2s"]);
        assert_eq!(
            fixture.disk.read(Path::new("saves/Lydia.d2s")),
            Ok(LYDIA.to_vec())
        );
        // the current version stays whole in the data folder
        assert_eq!(fixture.disk.names(SET_ASIDE), ["Lydia.d2s", "Lydia.key"]);
        assert_eq!(
            fixture.disk.read(Path::new(&set_aside("Lydia.d2s"))),
            Ok(EIKAR.to_vec())
        );
        assert_eq!(
            fixture.disk.content(&set_aside("Lydia.key")),
            "Lydia current"
        );
        assert!(
            logged.iter().any(|(level, _)| *level == Level::ERROR),
            "{logged:?}"
        );
        assert_eq!(fixture.invalidations(), 1);
    }

    #[tag(integration)]
    #[test]
    fn the_folder_of_the_day_of_the_set_aside_versions_is_shared_and_each_restore_is_logged() {
        let fixture = Fixture::new(replaced());
        let (restored, logged) = captured(|| fixture.restore(None, "Lydia"));
        assert_eq!(
            restored.map(|r| r.set_aside),
            Ok(Some(SET_ASIDE.to_owned()))
        );
        assert_eq!(
            fixture.disk.names("data/set-aside/20261216"),
            ["Eikar-101010", "Lydia-143012"]
        );
        assert_eq!(
            logged,
            [(
                Level::INFO,
                "Lydia restored from the backup 20261210-ROTW into (active), the current one set \
                 aside in data\\set-aside\\20261216\\Lydia-143012"
                    .to_owned()
            )]
        );
        let fixture = Fixture::new(disk());
        let (_, logged) = captured(|| fixture.restore(Some("Mules"), "Eikar"));
        assert_eq!(
            logged,
            [(
                Level::INFO,
                "Eikar restored from the backup 20261210-ROTW into Mules".to_owned()
            )]
        );
    }

    #[tag(integration)]
    #[test]
    fn the_saves_are_written_under_the_lock_of_the_writes() {
        let writes = SavesWriteLock::default();
        let watched = writes.clone();
        let held = Arc::new(AtomicBool::new(false));
        let seen = Arc::clone(&held);
        let disk = character(disk(), SAVES, "Lydia", EIKAR, "current")
            .with_before_first_write(move || seen.store(watched.is_held(), Ordering::SeqCst));
        let fixture = Fixture {
            writes,
            ..Fixture::new(disk)
        };
        assert!(fixture.restore(None, "Lydia").is_ok());
        assert!(held.load(Ordering::SeqCst));
        assert!(!fixture.writes.is_held());
    }
}
