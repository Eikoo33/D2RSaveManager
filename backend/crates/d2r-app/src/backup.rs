//! Copy of the saves, mode by mode: the files of each game mode ([`mode_files`]: its characters,
//! at the root and in the archive folders, and its shared stashes) are copied into `<folder of
//! the copies>/YYYYMMDD-<suffix of the mode>` ([`GameMode::backup_suffix`]), at the local date
//! of the day; a mode without files nor collection to copy gets no folder, and the files of no
//! supported mode are not copied. Only the new or modified files are copied, and each file is
//! written whole or not at all (temporary file, then rename). A character has one copy in the
//! folder of the day of its mode: the newest one of its name in the saves ([`mode_files`]),
//! whose files left in another folder of that folder by an earlier copy of the day are deleted
//! once it is copied (`older_copies`). The started collection of each mode is copied into its
//! dated folder too ([`collection_copies`]), with its dated collection and its trophies, except
//! an empty collection of a mode without character; this gives a mode without files a folder of
//! its own. After a copy without error, or whose only failures are saves whose content cannot be
//! read, the oldest dated folders of each mode are deleted, beyond the number of backups kept of
//! the settings (`kept_copies`). The saves and the copies are read through the `SaveStore` port,
//! the copies written and deleted through the `BackupTarget` port, whose adapters live in
//! `d2r-infra`. The API DTOs of the dated backups and of the restore are in [`restore_dto`].

mod backup_error_reports;
pub mod backup_history;
pub mod backup_scheduler;
pub mod collection_copies;
pub mod copies;
pub mod explorer;
pub mod git_sync;
mod kept_copies;
pub mod mode_files;
mod older_copies;
pub mod recorded_backups;
pub mod restore;
pub mod restore_dto;
pub mod restore_error;
mod restore_error_reports;
pub mod trash;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use d2r_core::game_mode::GameMode;
use d2r_core::text::utf16_len;
use d2r_core::translations::{text, text_with};
use d2r_game_data::language::Language;
use serde::{Deserialize, Deserializer, Serialize};
use thiserror::Error;

use crate::backup::backup_scheduler::Backups;
use crate::backup::collection_copies::{
    CollectionCopy, CopyTarget, copy_collection, copy_dated_collections,
};
use crate::backup::git_sync::{GitResult, GitStatus};
use crate::backup::kept_copies::remove_old_copies;
use crate::backup::mode_files::{SelectedFiles, files_by_mode};
use crate::backup::older_copies::remove_older_copies;
use crate::collection::collection_service::SharedCollections;
use crate::save_store::{FileMetadata, SaveStore};
use crate::saves_write_lock::SavesWriteLock;
use crate::settings::settings_store::SettingsStore;
use crate::settings::{AppSettings, absolute, is_inside, local_path};
use crate::time::clock::Clock;
use crate::time::timestamp::Timestamp;

/// Longest list of the names of the copied files, in UTF-16 units, before it is cut.
const NAMES_MAX: usize = 3900;
/// Most causes of failure kept of a copy, before their list is cut.
const FAILURES_MAX: usize = 50;
/// Difference of modification dates still seen as the same date: some file systems round the
/// dates to the second.
const MTIME_TOLERANCE: Duration = Duration::from_secs(1);

/// Suffix of the temporary file a file is copied to before it replaces its copy.
pub const TEMPORARY_SUFFIX: &str = ".d2rtmp";

/// Extensions of the files of the saves folder left out of the git commit, whatever their case:
/// the safety copies and the temporary files of an item move. The copies never take them
/// either: their extension is neither a save's nor one of a character's files.
pub(crate) const LEFT_OUT_EXTENSIONS: [&str; 2] = ["bak", "tmp"];

/// What started a copy, written in JSON as its name.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BackupTrigger {
    /// Start of the backend.
    Startup,
    /// Launch of the game.
    GameStart,
    /// Every N minutes while the game runs.
    Game,
    /// Closing of the game.
    GameStop,
    /// Every day at a fixed time.
    Daily,
    /// Asked by the user.
    Manual,
}

impl BackupTrigger {
    /// Name of the trigger, as written in the API and in the logs.
    pub fn name(self) -> &'static str {
        match self {
            BackupTrigger::Startup => "STARTUP",
            BackupTrigger::GameStart => "GAME_START",
            BackupTrigger::Game => "GAME",
            BackupTrigger::GameStop => "GAME_STOP",
            BackupTrigger::Daily => "DAILY",
            BackupTrigger::Manual => "MANUAL",
        }
    }

    /// Label of the trigger in `language`, as in the history of the **Backups** tab.
    pub fn label(self, language: Language) -> &'static str {
        let key = match self {
            BackupTrigger::Startup => "backup.trigger.startup",
            BackupTrigger::GameStart => "backup.trigger.gameStart",
            BackupTrigger::Game => "backup.trigger.game",
            BackupTrigger::GameStop => "backup.trigger.gameStop",
            BackupTrigger::Daily => "backup.trigger.daily",
            BackupTrigger::Manual => "backup.trigger.manual",
        };
        text(language, key)
    }
}

/// Port to the files of the copy.
pub trait BackupTarget {
    /// Whether `path` is a folder.
    fn is_directory(&self, path: &Path) -> bool;

    /// Copies the files `files` of `source` (paths relative to it) that are missing from
    /// `target`, or whose copy is not up to date ([`is_unchanged`]), each to the same relative
    /// path under `target`, creating `target` and its folders; each file is counted in
    /// `report`. A folder that cannot be created stops the copy into `target` (its reason
    /// is added to `report.aborted`); nothing is deleted. Returns the files of `files` whose
    /// copy is not up to date afterwards, in their order: those that failed, and those a stop
    /// left.
    fn copy_files(
        &self,
        source: &Path,
        files: &[PathBuf],
        target: &Path,
        report: &mut CopyReport,
    ) -> Vec<PathBuf>;

    /// Deletes the file `file` of a copy; the reason given by the system if it could not be.
    fn delete_file(&self, file: &Path) -> Result<(), String>;

    /// Deletes for good the dated folder `folder` of the copies, with everything it holds (no
    /// Recycle Bin); the reason given by the system if it could not be.
    fn delete_folder(&self, folder: &Path) -> Result<(), String>;
}

/// Port to the commit and push of the folder of the saves after a copy.
pub trait CommitSaves {
    /// Commits the changes of `dir` with a message made from `template`, then pushes them.
    fn commit_and_push(&self, dir: &Path, trigger: BackupTrigger, template: &str) -> GitResult;
}

/// A git shared between several services commits like the git.
impl<T: CommitSaves + ?Sized> CommitSaves for Arc<T> {
    fn commit_and_push(&self, dir: &Path, trigger: BackupTrigger, template: &str) -> GitResult {
        (**self).commit_and_push(dir, trigger, template)
    }
}

/// A copy that could not start. Its `Display` is an English text for the logs.
#[derive(Clone, Debug, PartialEq, Error)]
pub enum BackupError {
    /// No folder of the copies is configured.
    #[error("no backup folder configured")]
    NoBackupFolder,
}

/// What a copy did, kept in the history of the copies.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupRun {
    /// Start.
    pub started_at: Timestamp,
    /// Duration, written in milliseconds.
    #[serde(rename = "durationMillis", with = "crate::time::millis")]
    pub duration: Duration,
    /// What started it.
    pub trigger: BackupTrigger,
    /// Folder of the saves copied.
    pub source_dir: String,
    /// Dated folders that received the copy, one per mode that has files or a collection copied
    /// (`…/YYYYMMDD-<suffix of the mode>`), in the order of the modes; none when no mode has
    /// any. A run recorded before the copies by mode has a single `targetDir`, read as one
    /// folder.
    #[serde(alias = "targetDir", deserialize_with = "one_or_more_folders")]
    pub target_dirs: Vec<String>,
    /// A dated folder was created by this copy.
    pub created_folder: bool,
    /// Files copied.
    pub copied_files: u32,
    /// Files already up to date.
    pub unchanged_files: u32,
    /// Size of the copied files, in bytes.
    pub copied_bytes: u64,
    /// Files that could not be copied.
    pub failed_files: u32,
    /// Paths of the copied files, one per line (cut), none if nothing was copied.
    pub copied_names: Option<String>,
    /// Error that prevented the copy, or first failure of a file, at most 1000 characters.
    pub error: Option<String>,
    /// Every cause of failure, `error` first, each at most 1000 characters, cut with a last
    /// `…` beyond 50 of them; empty for a run recorded before this list, even with an `error`.
    #[serde(default)]
    pub failures: Vec<String>,
    /// Commit and push after the copy (its message at most 1000 characters), none if git is
    /// not active.
    pub git: Option<GitResult>,
}

/// The folders of a run: a list, or the single folder of a run recorded before the copies by
/// mode.
fn one_or_more_folders<'de, D: Deserializer<'de>>(json: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Folders {
        One(String),
        More(Vec<String>),
    }
    Ok(match Folders::deserialize(json)? {
        Folders::One(folder) => vec![folder],
        Folders::More(folders) => folders,
    })
}

/// The copies of the saves of `settings`, read from `saves`, into `target`, committed by `git`,
/// dated by `clock`; each copy that ran is returned to its caller.
pub struct BackupService<T, G, C, S, D> {
    saves: D,
    target: T,
    git: G,
    clock: C,
    settings: Arc<AppSettings<S>>,
    /// Held during a copy: two copies never overlap.
    exclusive: Mutex<()>,
    /// The lock of the writes of the saves, shared with the services that write them.
    writes: SavesWriteLock,
    /// The collections, with their dated collections and their trophies, whose copies go into
    /// the dated folders of their modes.
    collections: SharedCollections,
}

impl<T: BackupTarget, G: CommitSaves, C: Clock, S: SettingsStore, D: SaveStore>
    BackupService<T, G, C, S, D>
{
    /// The copies of the saves of `settings`, read from `saves` under the shared lock `writes`,
    /// with the copies of the `collections`.
    pub fn new(
        settings: Arc<AppSettings<S>>,
        saves: D,
        target: T,
        git: G,
        clock: C,
        writes: SavesWriteLock,
        collections: SharedCollections,
    ) -> Self {
        BackupService {
            saves,
            target,
            git,
            clock,
            settings,
            exclusive: Mutex::new(()),
            writes,
            collections,
        }
    }

    /// Copies the saves (`trigger`), then commits and pushes them if git is active. The
    /// errors of the copy and of git are recorded in the run; only a missing folder of the
    /// copies refuses it.
    pub fn run(&self, trigger: BackupTrigger) -> Result<BackupRun, BackupError> {
        let _exclusive = self
            .exclusive
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let settings = self.settings.current();
        let backup = &settings.backup;
        if backup.dir.trim().is_empty() {
            return Err(BackupError::NoBackupFolder);
        }
        let started_at = self.clock.now();
        let source = absolute(&settings.saves_dir);
        let copies = absolute(&local_path(&backup.dir));
        let day = self.local_day(started_at);
        let language = settings.language;
        let mut report = CopyReport::default();
        let mut created_folder = false;
        let mut filled = Vec::new();
        let mut written = Vec::new();
        // whether the copy went to its end, but for saves whose content cannot be read
        let mut complete = false;
        let failures = if !self.saves.is_directory(&source) {
            vec![text_with(
                language,
                "error.savesDirNotFound",
                &[("dir", &source.display())],
            )]
        } else if is_inside(&copies, &source) {
            vec![text(language, "backup.error.insideSaves").to_owned()]
        } else {
            // the saves are read under the lock of the writes, released before git, which
            // takes it itself
            let _writes = self.writes.hold();
            let SelectedFiles {
                modes,
                failures,
                undecoded,
            } = files_by_mode(&self.saves, &source, language);
            // the older copies are only looked for when every folder was listed and every save
            // opened: one that was not may hold the newest copy of any character
            let all_opened = failures.len() == undecoded.len();
            failures
                .into_iter()
                .for_each(|failure| report.add_failed(failure));
            let mut collections_copied = Vec::new();
            let mut dated_copied = Vec::new();
            let mut trophies_copied = Vec::new();
            let mut left_out = Vec::new();
            for mode in GameMode::ALL {
                let folder = dated_folder(&day, mode);
                let target = copies.join(&folder);
                let existed = self.target.is_directory(&target);
                let files = modes.iter().find(|files| files.mode == mode);
                if let Some(files) = files {
                    let not_copied =
                        self.target
                            .copy_files(&source, &files.files, &target, &mut report);
                    if all_opened {
                        remove_older_copies(
                            &self.saves,
                            &self.target,
                            &target,
                            &files.characters,
                            &not_copied,
                            &undecoded,
                        );
                    }
                }
                let to = CopyTarget {
                    mode,
                    target: &target,
                    folder: &folder,
                    has_character: files.is_some_and(|files| !files.characters.is_empty()),
                };
                let collection = copy_collection(&self.collections, &self.clock, &to, &mut report);
                let dated = copy_dated_collections(
                    &*self.collections.dated,
                    &*self.collections.copies,
                    &to,
                    &mut report,
                );
                for (copy, copied) in [
                    (collection, &mut collections_copied),
                    (dated.dated, &mut dated_copied),
                    (dated.trophies, &mut trophies_copied),
                ] {
                    if copy == CollectionCopy::Copied {
                        copied.push(mode.to_string());
                    }
                }
                if files.is_some()
                    || [collection, dated.dated, dated.trophies]
                        .into_iter()
                        .any(CollectionCopy::fills_folder)
                {
                    created_folder |= !existed;
                    filled.push(target.display().to_string());
                    written.push(folder);
                } else if [collection, dated.dated].contains(&CollectionCopy::LeftOut) {
                    left_out.push(mode.to_string());
                }
            }
            for (what, copied) in [
                ("Collections", collections_copied),
                ("Dated collections", dated_copied),
                ("Trophies", trophies_copied),
            ] {
                if !copied.is_empty() {
                    tracing::info!(
                        "{what} copied by the backup ({}): {}",
                        trigger.name(),
                        copied.join("; ")
                    );
                }
            }
            if !left_out.is_empty() {
                tracing::info!(
                    "Game modes left out of the backup ({}), without character and with an empty \
                     collection: {}",
                    trigger.name(),
                    left_out.join("; ")
                );
            }
            complete = report.causes_count() == undecoded.len();
            report.causes(language)
        };
        let error = failures.first();
        if complete {
            remove_old_copies(
                &self.saves,
                &self.target,
                &copies,
                backup.kept_copies,
                &written,
            );
        }
        // commit and push: done even if the copy failed, as long as the saves are there
        let git = (backup.git_active() && self.saves.is_directory(&source)).then(|| {
            let mut result = self
                .git
                .commit_and_push(&source, trigger, &backup.git_message);
            if result.status == GitStatus::Error {
                let message = result.message.as_deref().unwrap_or_default();
                tracing::warn!("Git ({}): {message}", trigger.name());
            } else {
                let commit = result
                    .commit
                    .as_deref()
                    .map_or_else(String::new, |c| format!(" {c}"));
                tracing::info!("Git ({}): {}{commit}", trigger.name(), result.status.name());
            }
            result.message = result.message.map(cut);
            result
        });
        let folders = if filled.is_empty() {
            copies.display().to_string()
        } else {
            filled.join(", ")
        };
        match error {
            Some(error) => {
                let others = match report.causes_count() {
                    0 | 1 => String::new(),
                    count => format!(
                        " (and {} more failure(s), kept in the history of the backups)",
                        count - 1
                    ),
                };
                tracing::warn!(
                    "Backup of the saves ({}) to {folders}: {error}{others}",
                    trigger.name()
                );
            }
            None => tracing::info!(
                "Backup of the saves ({}) to {folders}: {} file(s) copied, {} unchanged",
                trigger.name(),
                report.copied,
                report.unchanged
            ),
        }
        Ok(BackupRun {
            started_at,
            duration: self.clock.now().saturating_duration_since(started_at),
            trigger,
            source_dir: source.display().to_string(),
            target_dirs: filled,
            created_folder,
            copied_files: report.copied,
            unchanged_files: report.unchanged,
            copied_bytes: report.bytes,
            failed_files: report.failed,
            copied_names: (!report.names.is_empty()).then_some(report.names),
            error: failures.first().cloned().map(cut),
            failures: failures.into_iter().map(cut).collect(),
            git,
        })
    }

    /// Local date of `at` as `YYYYMMDD`.
    fn local_day(&self, at: Timestamp) -> String {
        let date = self.clock.local_date_time(at);
        format!("{:04}{:02}{:02}", date.year, date.month, date.day)
    }
}

impl<T: BackupTarget, G: CommitSaves, C: Clock, S: SettingsStore, D: SaveStore> Backups
    for BackupService<T, G, C, S, D>
{
    fn run(&self, trigger: BackupTrigger) -> Result<BackupRun, BackupError> {
        BackupService::run(self, trigger)
    }
}

/// Name of the dated folder of the copies of the mode `mode` on the day `day` (`YYYYMMDD`):
/// `YYYYMMDD-<suffix of the mode>`.
fn dated_folder(day: &str, mode: GameMode) -> String {
    format!("{day}-{}", mode.backup_suffix())
}

/// `text` cut to its first 1000 characters.
fn cut(text: String) -> String {
    text.chars().take(1000).collect()
}

/// The failure of a file as written in the history: the file and the reason, then why the
/// temporary file was left, if it was.
fn failure_text(failure: &CopyFailure, language: Language) -> String {
    let (file, reason) = (&failure.file, &failure.reason);
    match &failure.temporary_left {
        None => text_with(
            language,
            "backup.error.fileFailed",
            &[("file", file), ("reason", reason)],
        ),
        Some(cause) => text_with(
            language,
            "backup.error.fileFailedTemporaryLeft",
            &[
                ("file", file),
                ("reason", reason),
                ("temporary", &format!("{file}{TEMPORARY_SUFFIX}")),
                ("cause", cause),
            ],
        ),
    }
}

/// What the copy of one file did not manage.
#[derive(Clone, Debug, PartialEq)]
pub struct CopyFailure {
    /// The file, relative to the folder of the saves.
    pub file: String,
    /// Reason given by the system, or why the content of a save cannot be read.
    pub reason: String,
    /// Reason why the temporary file could not be deleted after the failure, none if it was.
    pub temporary_left: Option<String>,
}

/// Counts of a copy of the folder of the saves.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CopyReport {
    /// Files copied.
    pub copied: u32,
    /// Files already up to date in the copy.
    pub unchanged: u32,
    /// Files that could not be copied (or folders that could not be read).
    pub failed: u32,
    /// Size of the copied files, in bytes.
    pub bytes: u64,
    /// Paths of the copied files, relative to the folder of the saves with `/` separators,
    /// one per line; cut with a line `…` once it reaches [`NAMES_MAX`] UTF-16 units.
    pub names: String,
    /// The failures, in their order.
    pub failures: Vec<CopyFailure>,
    /// Reasons why the copy into a folder stopped (folder of the copy that could not be
    /// created), each one once; empty if every copy went to the end.
    pub aborted: Vec<String>,
    /// The list of the names was cut: nothing more is added to it.
    names_full: bool,
}

impl CopyReport {
    /// Counts the file `file` (relative path) of `size` bytes as copied.
    pub fn add_copied(&mut self, file: &str, size: u64) {
        self.copied += 1;
        self.bytes += size;
        if self.names_full {
            return;
        }
        if !self.names.is_empty() {
            self.names.push('\n');
        }
        self.names.push_str(file);
        if utf16_len(&self.names) >= NAMES_MAX {
            self.names.push_str("\n…");
            self.names_full = true;
        }
    }

    /// Counts a file as already up to date.
    pub fn add_unchanged(&mut self) {
        self.unchanged += 1;
    }

    /// Counts the failure `failure`.
    pub fn add_failed(&mut self, failure: CopyFailure) {
        self.failed += 1;
        self.failures.push(failure);
    }

    /// Adds the reason `reason` why the copy into a folder stopped.
    pub fn add_aborted(&mut self, reason: String) {
        if !self.aborted.contains(&reason) {
            self.aborted.push(reason);
        }
    }

    /// Number of causes of failure: the reasons the copy stopped and its failures.
    fn causes_count(&self) -> usize {
        self.aborted.len() + self.failures.len()
    }

    /// Why the copy is not complete, in `language`: the reasons it stopped, then its failures;
    /// cut with a last cause `…` beyond [`FAILURES_MAX`] of them.
    fn causes(&self, language: Language) -> Vec<String> {
        let failures = self.failures.iter().map(|f| failure_text(f, language));
        let mut causes: Vec<_> = self.aborted.iter().cloned().chain(failures).collect();
        if self.causes_count() > FAILURES_MAX {
            causes.truncate(FAILURES_MAX);
            causes.push("…".to_owned());
        }
        causes
    }
}

/// Whether the copy of a file, of date and size `copy`, is up to date with the file of the
/// saves, of date and size `saved` (`RG-COP-01`): same size, dates less than a second apart.
pub fn is_unchanged(saved: FileMetadata, copy: FileMetadata) -> bool {
    // one of the two is zero: the later date minus the earlier one
    let apart = |a: Timestamp, b: Timestamp| a.saturating_duration_since(b) < MTIME_TOLERANCE;
    saved.size == copy.size
        && apart(saved.modified, copy.modified)
        && apart(copy.modified, saved.modified)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};
    use std::sync::mpsc;
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind::{Expansion, Warlock};
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{
        BackupError, BackupRun, BackupService, BackupTrigger, CommitSaves, CopyFailure, CopyReport,
        NAMES_MAX, dated_folder, is_unchanged,
    };
    use crate::backup::backup_scheduler::Backups;
    use crate::backup::git_sync::{GitResult, GitStatus};
    use crate::collection::collection_service::SharedCollections;
    use crate::collection::dated_collection::DatedCollection;
    use crate::collection::mode_collection::{Collection, Recording, Sighting};
    use crate::collection::rune_counts::RuneCounts;
    use crate::collection::start_snapshot::StartSnapshot;
    use crate::collection::trophy::Trophy;
    use crate::save_store::FileMetadata;
    use crate::saves_write_lock::SavesWriteLock;
    use crate::settings::settings_store::StoredSettings;
    use crate::settings::{AppSettings, ConfiguredSettings};
    use crate::testing::backup_target::FakeBackupTarget;
    use crate::testing::clock::FakeClock;
    use crate::testing::collection_store::{COPY_SIZE, FakeCollectionStore};
    use crate::testing::dated_collection_store::FakeDatedCollectionStore;
    use crate::testing::disk::FakeDisk;
    use crate::testing::log_capture::captured;
    use crate::testing::settings_store::FakeSettingsStore;
    use crate::time::timestamp::Timestamp;

    const LYDIA: &[u8] = include_bytes!("../../../testdata/saves/Lydia.d2s");
    const EXPANSION: &[u8] = include_bytes!("../../../testdata/saves/Testexpension.d2s");
    const CLASSIC: &[u8] = include_bytes!("../../../testdata/saves/TestClassic.d2s");

    /// 2026-12-09 23:30 UTC: 2026-12-10 00:30 at UTC+1.
    const T0: i64 = 1_796_859_000_000;
    const SAVES: &str = "C:\\D2R\\saves";
    /// The folder of the copies.
    const COPIES: &str = "C:\\copies";
    /// The dated folder of Reign of the Warlock, softcore, of the day of [`T0`].
    const WARLOCK_DAY: &str = "C:\\copies\\20261210-ROTW";
    /// The dated folder of the Expansion, softcore, of the day of [`T0`].
    const EXPANSION_DAY: &str = "C:\\copies\\20261210-EXPANSION";

    /// Git that answers a known result and notes what it is asked, and whether the watched
    /// lock was held at each commit; its clones share it.
    #[derive(Clone)]
    struct FakeGit {
        result: GitResult,
        calls: Arc<Mutex<Vec<(PathBuf, BackupTrigger, String)>>>,
        watched: SavesWriteLock,
        held: Arc<Mutex<Vec<bool>>>,
    }

    impl FakeGit {
        fn answering(status: GitStatus, commit: Option<&str>, message: Option<&str>) -> Self {
            FakeGit {
                result: GitResult {
                    status,
                    commit: commit.map(str::to_owned),
                    message: message.map(str::to_owned),
                },
                calls: Arc::default(),
                watched: SavesWriteLock::default(),
                held: Arc::default(),
            }
        }

        /// The same git, noting whether `lock` is held at each commit.
        fn watching(self, lock: &SavesWriteLock) -> Self {
            FakeGit {
                watched: lock.clone(),
                ..self
            }
        }

        fn calls(&self) -> Vec<(PathBuf, BackupTrigger, String)> {
            self.calls.lock().expect("calls").clone()
        }

        /// Whether the watched lock was held, at each commit.
        fn held(&self) -> Vec<bool> {
            self.held.lock().expect("held").clone()
        }
    }

    impl CommitSaves for FakeGit {
        fn commit_and_push(&self, dir: &Path, trigger: BackupTrigger, template: &str) -> GitResult {
            self.held.lock().expect("held").push(self.watched.is_held());
            self.calls.lock().expect("calls").push((
                dir.to_path_buf(),
                trigger,
                template.to_owned(),
            ));
            self.result.clone()
        }
    }

    /// Settings in English with the folder of the copies `dir`, git on or off.
    fn configured(dir: &str, git: bool) -> ConfiguredSettings {
        ConfiguredSettings {
            saves_dir: SAVES.to_owned(),
            language: "en".to_owned(),
            backup_enabled: true,
            backup_dir: dir.to_owned(),
            backup_git: git,
            backup_git_message: "Copie {trigger}".to_owned(),
            ..ConfiguredSettings::default()
        }
    }

    /// The saves folder, holding the Reign of the Warlock character Lydia at its root.
    fn saves() -> FakeDisk {
        FakeDisk::default()
            .with_folder(SAVES)
            .with_file("C:\\D2R\\saves\\Lydia.d2s", LYDIA)
    }

    /// [`saves`], with the Expansion character Old in the archive folder `Mules`.
    fn two_modes() -> FakeDisk {
        saves()
            .with_folder("C:\\D2R\\saves\\Mules")
            .with_file("C:\\D2R\\saves\\Mules\\Old.d2s", EXPANSION)
    }

    type Service = BackupService<FakeBackupTarget, FakeGit, FakeClock, FakeSettingsStore, FakeDisk>;

    /// The copies of `configured` of the saves `disk` into `target`, committed by `git`; each
    /// reading of the clock is 250 ms after the previous one, at UTC+1.
    fn backups(
        configured: &ConfiguredSettings,
        disk: &FakeDisk,
        target: &FakeBackupTarget,
        git: &FakeGit,
    ) -> Service {
        backups_under(configured, disk, target, git, &SavesWriteLock::default())
    }

    /// Like [`backups`], the saves read under the lock of the writes `writes`.
    fn backups_under(
        configured: &ConfiguredSettings,
        disk: &FakeDisk,
        target: &FakeBackupTarget,
        git: &FakeGit,
        writes: &SavesWriteLock,
    ) -> Service {
        let settings = AppSettings::new(configured, FakeSettingsStore::empty(), PathBuf::new);
        BackupService::new(
            Arc::new(settings),
            disk.clone(),
            target.clone(),
            git.clone(),
            FakeClock::new(T0, 250).in_zone(|_| 3600),
            writes.clone(),
            no_collections(),
        )
    }

    /// Collections of no mode started.
    fn no_collections() -> SharedCollections {
        collections_of(&FakeCollectionStore::default())
    }

    /// The collections of `store`.
    fn collections_of(store: &FakeCollectionStore) -> SharedCollections {
        SharedCollections::new(
            Arc::new(store.clone()),
            Arc::new(store.clone()),
            Arc::new(FakeDatedCollectionStore::default()),
        )
    }

    /// Like [`backups`] without git, with the collections of `store`.
    fn backups_with(
        disk: &FakeDisk,
        target: &FakeBackupTarget,
        store: &FakeCollectionStore,
    ) -> Service {
        let configured = configured(COPIES, false);
        let settings = AppSettings::new(&configured, FakeSettingsStore::empty(), PathBuf::new);
        BackupService::new(
            Arc::new(settings),
            disk.clone(),
            target.clone(),
            no_git(),
            FakeClock::new(T0, 250).in_zone(|_| 3600),
            SavesWriteLock::default(),
            collections_of(store),
        )
    }

    fn no_git() -> FakeGit {
        FakeGit::answering(GitStatus::Nothing, None, None)
    }

    /// A run of the copy into the folder of the copies that did nothing.
    fn empty_run(trigger: BackupTrigger) -> BackupRun {
        BackupRun {
            started_at: Timestamp::from_millis(T0),
            duration: Duration::from_millis(250),
            trigger,
            source_dir: SAVES.to_owned(),
            target_dirs: Vec::new(),
            created_folder: false,
            copied_files: 0,
            unchanged_files: 0,
            copied_bytes: 0,
            failed_files: 0,
            copied_names: None,
            error: None,
            failures: Vec::new(),
            git: None,
        }
    }

    /// Like [`empty_run`], into the dated folder of Reign of the Warlock.
    fn warlock_run(trigger: BackupTrigger) -> BackupRun {
        BackupRun {
            target_dirs: vec![WARLOCK_DAY.to_owned()],
            ..empty_run(trigger)
        }
    }

    #[tag(integration)]
    #[test]
    fn a_run_without_folder_of_the_copies_is_refused_and_does_nothing() {
        for dir in ["", "   "] {
            let target = FakeBackupTarget::default();
            let git = no_git();
            let service = backups(&configured(dir, true), &saves(), &target, &git);
            assert_eq!(
                service.run(BackupTrigger::Manual),
                Err(BackupError::NoBackupFolder)
            );
            assert_eq!(target.copies(), []);
            assert_eq!(git.calls(), []);
        }
    }

    #[tag(integration)]
    #[test]
    fn the_files_of_each_mode_are_copied_into_its_folder_of_the_local_day() {
        let target = FakeBackupTarget::default();
        let service = backups(&configured(COPIES, false), &two_modes(), &target, &no_git());
        let (run, logs) = captured(|| service.run(BackupTrigger::Manual));
        let folders = format!("{WARLOCK_DAY}, {EXPANSION_DAY}");
        assert_eq!(
            run,
            Ok(BackupRun {
                target_dirs: vec![WARLOCK_DAY.to_owned(), EXPANSION_DAY.to_owned()],
                created_folder: true,
                copied_files: 2,
                copied_bytes: 4,
                copied_names: Some("Lydia.d2s\nMules/Old.d2s".to_owned()),
                ..empty_run(BackupTrigger::Manual)
            })
        );
        assert_eq!(
            target.copies(),
            [
                (
                    PathBuf::from(SAVES),
                    vec![PathBuf::from("Lydia.d2s")],
                    PathBuf::from(WARLOCK_DAY)
                ),
                (
                    PathBuf::from(SAVES),
                    vec![PathBuf::from("Mules\\Old.d2s")],
                    PathBuf::from(EXPANSION_DAY)
                ),
            ]
        );
        assert_eq!(
            logs,
            [(
                Level::INFO,
                format!("Backup of the saves (MANUAL) to {folders}: 2 file(s) copied, 0 unchanged")
            )]
        );
    }

    /// [`saves`] where Lydia was archived into `Mules` after a copy of the day, which holds
    /// her active files, and those of Ilda, deleted from the saves since.
    fn archived_since_the_last_copy() -> FakeDisk {
        FakeDisk::default()
            .with_folder(SAVES)
            .with_folder("C:\\D2R\\saves\\Mules")
            .with_file("C:\\D2R\\saves\\Mules\\Lydia.d2s", LYDIA)
            .with_folder(COPIES)
            .with_folder(WARLOCK_DAY)
            .with_file("C:\\copies\\20261210-ROTW\\Lydia.d2s", LYDIA)
            .with_file("C:\\copies\\20261210-ROTW\\lydia.key", "key")
            .with_file("C:\\copies\\20261210-ROTW\\Ilda.d2s", "ilda")
            .with_folder("C:\\copies\\20261209-ROTW")
            .with_file("C:\\copies\\20261209-ROTW\\Lydia.d2s", LYDIA)
    }

    #[tag(integration)]
    #[test]
    fn the_older_copy_of_a_character_moved_since_the_last_copy_of_the_day_is_removed() {
        let target = FakeBackupTarget::default().with_folder(WARLOCK_DAY);
        let service = backups(
            &configured(COPIES, false),
            &archived_since_the_last_copy(),
            &target,
            &no_git(),
        );
        let (run, logs) = captured(|| service.run(BackupTrigger::Manual));
        assert_eq!(run.expect("run").copied_files, 1);
        assert_eq!(
            target.deleted(),
            [
                PathBuf::from("C:\\copies\\20261210-ROTW\\Lydia.d2s"),
                PathBuf::from("C:\\copies\\20261210-ROTW\\lydia.key"),
            ]
        );
        assert_eq!(
            logs,
            [
                (
                    Level::INFO,
                    format!(
                        "Older copy of Lydia removed from the backup {WARLOCK_DAY}: the active \
                         characters (2 file(s)), kept in Mules"
                    )
                ),
                (
                    Level::INFO,
                    format!(
                        "Backup of the saves (MANUAL) to {WARLOCK_DAY}: 1 file(s) copied, 0 \
                         unchanged"
                    )
                ),
            ]
        );
    }

    #[tag(integration)]
    #[test]
    fn of_a_character_twice_in_the_saves_only_one_copy_is_kept_in_the_backup_of_the_day() {
        // the same date: the active character is kept
        let disk = saves()
            .with_folder("C:\\D2R\\saves\\Mules")
            .with_file("C:\\D2R\\saves\\Mules\\LYDIA.d2s", LYDIA)
            .with_file("C:\\D2R\\saves\\Mules\\LYDIA.key", "key")
            .with_folder(COPIES)
            .with_folder(WARLOCK_DAY)
            .with_folder("C:\\copies\\20261210-ROTW\\Mules")
            .with_file("C:\\copies\\20261210-ROTW\\Mules\\LYDIA.d2s", LYDIA);
        let target = FakeBackupTarget::default();
        let service = backups(&configured(COPIES, false), &disk, &target, &no_git());
        service.run(BackupTrigger::Manual).expect("run");
        assert_eq!(
            target.copies(),
            [(
                PathBuf::from(SAVES),
                vec![PathBuf::from("Lydia.d2s")],
                PathBuf::from(WARLOCK_DAY)
            )]
        );
        assert_eq!(
            target.deleted(),
            [PathBuf::from("C:\\copies\\20261210-ROTW\\Mules\\LYDIA.d2s")]
        );
    }

    #[tag(integration)]
    #[test]
    fn a_character_whose_copy_failed_keeps_its_older_copy() {
        let target = FakeBackupTarget::default()
            .with_folder(WARLOCK_DAY)
            .with_not_copied("Mules\\Lydia.d2s");
        let service = backups(
            &configured(COPIES, false),
            &archived_since_the_last_copy(),
            &target,
            &no_git(),
        );
        service.run(BackupTrigger::Manual).expect("run");
        assert_eq!(target.deleted(), Vec::<PathBuf>::new());
    }

    #[tag(integration)]
    #[test]
    fn nothing_is_removed_when_some_saves_could_not_be_opened() {
        for (disk, failed) in [
            (with_locked(archived_since_the_last_copy()), 1),
            (with_locked(with_broken(archived_since_the_last_copy())), 2),
        ] {
            let target = FakeBackupTarget::default().with_folder(WARLOCK_DAY);
            let service = backups(&configured(COPIES, false), &disk, &target, &no_git());
            let run = service.run(BackupTrigger::Manual).expect("run");
            assert_eq!((run.copied_files, run.failed_files), (1, failed));
            assert_eq!(target.deleted(), Vec::<PathBuf>::new());
        }
    }

    /// `disk` with one more save, whose file cannot be opened.
    fn with_locked(disk: FakeDisk) -> FakeDisk {
        disk.with_file("C:\\D2R\\saves\\Locked.d2s", LYDIA)
            .with_unreadable("C:\\D2R\\saves\\Locked.d2s")
    }

    /// `disk` with one more save, whose content cannot be read.
    fn with_broken(disk: FakeDisk) -> FakeDisk {
        disk.with_file("C:\\D2R\\saves\\Broken.d2s", "not a save")
    }

    #[tag(integration)]
    #[test]
    fn a_save_whose_content_cannot_be_read_keeps_no_older_copy_of_the_other_characters() {
        let target = FakeBackupTarget::default().with_folder(WARLOCK_DAY);
        let disk = with_broken(archived_since_the_last_copy());
        let service = backups(&configured(COPIES, false), &disk, &target, &no_git());
        let run = service.run(BackupTrigger::Manual).expect("run");
        assert_eq!((run.copied_files, run.failed_files), (1, 1));
        assert_eq!(
            target.deleted(),
            [
                PathBuf::from("C:\\copies\\20261210-ROTW\\Lydia.d2s"),
                PathBuf::from("C:\\copies\\20261210-ROTW\\lydia.key"),
            ]
        );
    }

    #[tag(integration)]
    #[test]
    fn the_copy_of_the_day_of_a_character_whose_save_cannot_be_read_stays_despite_a_homonym() {
        let disk = archived_since_the_last_copy()
            .with_file("C:\\D2R\\saves\\LYDIA.d2s", "not a save")
            .with_file("C:\\D2R\\saves\\Mules\\Ilda.d2s", LYDIA);
        let target = FakeBackupTarget::default().with_folder(WARLOCK_DAY);
        let service = backups(&configured(COPIES, false), &disk, &target, &no_git());
        let run = service.run(BackupTrigger::Manual).expect("run");
        assert_eq!((run.copied_files, run.failed_files), (2, 1));
        assert_eq!(
            target.deleted(),
            [PathBuf::from("C:\\copies\\20261210-ROTW\\Ilda.d2s")]
        );
    }

    /// [`two_modes`], with the backups of the day and older backups of both modes and without
    /// mode in the folder of the copies, and a folder that is not a backup.
    fn with_older_backups() -> FakeDisk {
        two_modes()
            .with_folder(COPIES)
            .with_folder(WARLOCK_DAY)
            .with_folder(EXPANSION_DAY)
            .with_folder("C:\\copies\\20261209-ROTW")
            .with_folder("C:\\copies\\20261208-ROTW")
            .with_folder("C:\\copies\\20261209-EXPANSION")
            .with_folder("C:\\copies\\20251231")
            .with_folder("C:\\copies\\20251230")
            .with_folder("C:\\copies\\notes")
    }

    /// The copies of [`backups`], keeping `kept` backups of each mode.
    fn keeping(kept: i32, disk: &FakeDisk, target: &FakeBackupTarget) -> Service {
        keeping_with(kept, disk, target, &FakeCollectionStore::default())
    }

    /// Like [`keeping`], with the collections of `collections`.
    fn keeping_with(
        kept: i32,
        disk: &FakeDisk,
        target: &FakeBackupTarget,
        collections: &FakeCollectionStore,
    ) -> Service {
        let store = FakeSettingsStore::holding(StoredSettings {
            backup_kept_copies: Some(kept),
            ..StoredSettings::default()
        });
        let settings = AppSettings::new(&configured(COPIES, false), store, PathBuf::new);
        BackupService::new(
            Arc::new(settings),
            disk.clone(),
            target.clone(),
            no_git(),
            FakeClock::new(T0, 250).in_zone(|_| 3600),
            SavesWriteLock::default(),
            collections_of(collections),
        )
    }

    #[tag(integration)]
    #[test]
    fn after_a_copy_only_the_newest_backups_of_each_mode_are_kept() {
        let target = FakeBackupTarget::default();
        let service = keeping(1, &with_older_backups(), &target);
        let (run, logs) = captured(|| service.run(BackupTrigger::Manual));
        assert_eq!(run.expect("run").error, None);
        assert_eq!(
            target.deleted_folders(),
            [
                "C:\\copies\\20261209-ROTW",
                "C:\\copies\\20261208-ROTW",
                "C:\\copies\\20261209-EXPANSION",
                "C:\\copies\\20251230",
            ]
            .map(PathBuf::from)
        );
        assert_eq!(
            logs[0],
            (
                Level::INFO,
                "Older backups removed, the 1 newest of each game mode kept: 20261209-ROTW, \
                 20261208-ROTW, 20261209-EXPANSION, 20251230"
                    .to_owned()
            )
        );
        // by default, 10 backups of each mode are kept
        let target = FakeBackupTarget::default();
        let service = backups(
            &configured(COPIES, false),
            &with_older_backups(),
            &target,
            &no_git(),
        );
        service.run(BackupTrigger::Manual).expect("run");
        assert_eq!(target.deleted_folders(), Vec::<PathBuf>::new());
    }

    #[tag(integration)]
    #[test]
    fn the_older_backups_are_still_deleted_when_only_the_content_of_saves_cannot_be_read() {
        let target = FakeBackupTarget::default();
        let run = keeping(1, &with_broken(with_older_backups()), &target)
            .run(BackupTrigger::Manual)
            .expect("run");
        assert_eq!(
            run.failures,
            ["Broken.d2s: Not a valid .d2s file".to_owned()]
        );
        assert_eq!(
            target.deleted_folders(),
            [
                "C:\\copies\\20261209-ROTW",
                "C:\\copies\\20261208-ROTW",
                "C:\\copies\\20261209-EXPANSION",
                "C:\\copies\\20251230",
            ]
            .map(PathBuf::from)
        );
    }

    #[tag(integration)]
    #[test]
    fn a_copy_that_failed_deletes_no_backup_even_with_a_save_whose_content_cannot_be_read() {
        for aborted in [false, true] {
            let target = FakeBackupTarget::default().answering(move |target, report| {
                if aborted {
                    report.add_aborted("disk full".to_owned());
                } else {
                    failing(None)(target, report);
                }
            });
            let run = keeping(1, &with_broken(with_older_backups()), &target)
                .run(BackupTrigger::Manual)
                .expect("run");
            assert!(run.failures.len() > 1);
            assert_eq!(target.deleted_folders(), Vec::<PathBuf>::new());
        }
    }

    #[tag(integration)]
    #[test]
    fn a_copy_with_an_error_deletes_no_backup() {
        for disk in [
            with_locked(with_older_backups()),
            with_locked(with_broken(with_older_backups())),
        ] {
            let target = FakeBackupTarget::default();
            let run = keeping(1, &disk, &target)
                .run(BackupTrigger::Manual)
                .expect("run");
            assert!(run.error.is_some());
            assert_eq!(target.deleted_folders(), Vec::<PathBuf>::new());
        }
    }

    #[tag(unit)]
    #[test]
    fn the_folder_of_a_mode_is_named_after_its_day_and_its_suffix() {
        assert_eq!(
            dated_folder("20261210", GameMode::new(Expansion, true)),
            "20261210-EXPANSION-HC"
        );
        assert_eq!(
            dated_folder("20251231", GameMode::new(Warlock, false)),
            "20251231-ROTW"
        );
    }

    #[tag(integration)]
    #[test]
    fn a_second_copy_of_the_day_updates_the_same_folders() {
        let unchanged = |_: &Path, report: &mut CopyReport| report.add_unchanged();
        let target = FakeBackupTarget::default()
            .with_folder(WARLOCK_DAY)
            .with_folder(EXPANSION_DAY)
            .answering(unchanged);
        let service = backups(&configured(COPIES, false), &two_modes(), &target, &no_git());
        assert_eq!(
            service.run(BackupTrigger::Game),
            Ok(BackupRun {
                target_dirs: vec![WARLOCK_DAY.to_owned(), EXPANSION_DAY.to_owned()],
                unchanged_files: 2,
                ..empty_run(BackupTrigger::Game)
            })
        );
        // the first folder new, the second one already there: a folder was created
        let target = FakeBackupTarget::default()
            .with_folder(EXPANSION_DAY)
            .answering(unchanged);
        let service = backups(&configured(COPIES, false), &two_modes(), &target, &no_git());
        assert!(
            service
                .run(BackupTrigger::Game)
                .expect("run")
                .created_folder
        );
    }

    #[tag(integration)]
    #[test]
    fn saves_without_a_supported_mode_fill_no_folder() {
        let disk = FakeDisk::default()
            .with_folder(SAVES)
            .with_file("C:\\D2R\\saves\\Classic.d2s", CLASSIC)
            .with_file("C:\\D2R\\saves\\notes.txt", "notes");
        let target = FakeBackupTarget::default();
        let service = backups(&configured(COPIES, false), &disk, &target, &no_git());
        let (run, logs) = captured(|| service.run(BackupTrigger::Manual));
        assert_eq!(run, Ok(empty_run(BackupTrigger::Manual)));
        assert_eq!(target.copies(), []);
        assert_eq!(
            logs,
            [(
                Level::INFO,
                format!("Backup of the saves (MANUAL) to {COPIES}: 0 file(s) copied, 0 unchanged")
            )]
        );
    }

    #[tag(integration)]
    #[test]
    fn a_save_that_cannot_be_read_is_a_failure_and_the_others_are_copied() {
        let disk = saves()
            .with_file("C:\\D2R\\saves\\Locked.d2s", LYDIA)
            .with_unreadable("C:\\D2R\\saves\\Locked.d2s");
        let target = FakeBackupTarget::default();
        let run = backups(&configured(COPIES, false), &disk, &target, &no_git())
            .run(BackupTrigger::Manual)
            .expect("run");
        assert_eq!(
            run,
            BackupRun {
                created_folder: true,
                copied_files: 1,
                copied_bytes: 2,
                failed_files: 1,
                copied_names: Some("Lydia.d2s".to_owned()),
                error: Some("Locked.d2s: unreadable".to_owned()),
                failures: vec!["Locked.d2s: unreadable".to_owned()],
                ..warlock_run(BackupTrigger::Manual)
            }
        );
    }

    #[tag(integration)]
    #[test]
    fn a_save_whose_content_cannot_be_read_is_told_by_the_run_and_the_log_and_not_copied() {
        let disk = saves()
            .with_folder("C:\\D2R\\saves\\Mules")
            .with_file("C:\\D2R\\saves\\Mules\\Broken.d2s", "not a save")
            .with_file("C:\\D2R\\saves\\Mules\\Broken.key", "key");
        for (language, cause) in [
            ("en", "Mules\\Broken.d2s: Not a valid .d2s file"),
            (
                "fr",
                "Mules\\Broken.d2s : Ce n'est pas un fichier .d2s valide",
            ),
        ] {
            let configured = ConfiguredSettings {
                language: language.to_owned(),
                ..configured(COPIES, false)
            };
            let target = FakeBackupTarget::default();
            let service = backups(&configured, &disk, &target, &no_git());
            let (run, logs) = captured(|| service.run(BackupTrigger::Manual));
            assert_eq!(
                run,
                Ok(BackupRun {
                    created_folder: true,
                    copied_files: 1,
                    copied_bytes: 2,
                    failed_files: 1,
                    copied_names: Some("Lydia.d2s".to_owned()),
                    error: Some(cause.to_owned()),
                    failures: vec![cause.to_owned()],
                    ..warlock_run(BackupTrigger::Manual)
                })
            );
            assert_eq!(
                logs,
                [(
                    Level::WARN,
                    format!("Backup of the saves (MANUAL) to {WARLOCK_DAY}: {cause}")
                )]
            );
        }
    }

    #[tag(integration)]
    #[test]
    fn two_copies_asked_together_never_overlap() {
        let target = FakeBackupTarget::default();
        let service = Arc::new(backups(
            &configured(COPIES, false),
            &saves(),
            &target,
            &no_git(),
        ));
        let (overlap, overlap_rx) = mpsc::channel();
        let second = Arc::clone(&service);
        target.during_next_copy(move || {
            let (done, done_rx) = mpsc::channel();
            let thread = thread::spawn(move || {
                second.run(BackupTrigger::Manual).expect("run");
                let _ = done.send(());
            });
            // a second copy that does not wait for this one ends now, during this copy; one
            // that waits only starts once this copy is over
            let ended = done_rx.recv_timeout(Duration::from_millis(200)).is_ok();
            overlap.send((ended, thread)).expect("test waiting");
        });
        service.run(BackupTrigger::Startup).expect("run");
        let (ended, thread) = overlap_rx
            .recv_timeout(Duration::from_secs(10))
            .expect("second copy asked");
        thread.join().expect("second copy");
        assert!(!ended, "the second copy ran during the first one");
        assert_eq!(target.copies().len(), 2);
    }

    #[tag(integration)]
    #[test]
    fn a_copy_waits_for_the_end_of_a_write_of_the_saves() {
        // a write (a move of items) holds the shared lock between its two replacements of
        // files: a copy asked meanwhile must not read the saves before the write ends
        let writes = SavesWriteLock::default();
        let target = FakeBackupTarget::default();
        let service = backups_under(
            &configured(COPIES, false),
            &saves(),
            &target,
            &no_git(),
            &writes,
        );
        let (done, done_rx) = mpsc::channel();
        thread::scope(|scope| {
            let write = writes.hold();
            let copy = scope.spawn(|| {
                let run = service.run(BackupTrigger::Manual);
                let _ = done.send(());
                run
            });
            // a copy that does not wait for the write ends now, during it
            let ended = done_rx.recv_timeout(Duration::from_millis(200)).is_ok();
            let copied_during_the_write = target.copies().len();
            drop(write);
            assert!(copy.join().expect("copy").is_ok());
            assert!(!ended, "the copy ran during a write of the saves");
            assert_eq!(copied_during_the_write, 0);
        });
        assert_eq!(target.copies().len(), 1);
    }

    #[tag(integration)]
    #[test]
    fn the_copy_holds_the_lock_of_the_writes_but_git_runs_without_it() {
        // the copy reads the saves under the lock; git takes it itself while it reads them,
        // and its push, long, must not hold back the writes
        let writes = SavesWriteLock::default();
        let target = FakeBackupTarget::default();
        let held_during_copy: Arc<Mutex<Vec<bool>>> = Arc::default();
        let (seen, watched) = (Arc::clone(&held_during_copy), writes.clone());
        target.during_next_copy(move || {
            seen.lock().expect("seen").push(watched.is_held());
        });
        let git = FakeGit::answering(GitStatus::Pushed, Some("abc1234"), None).watching(&writes);
        let service = backups_under(&configured(COPIES, true), &saves(), &target, &git, &writes);

        service.run(BackupTrigger::Manual).expect("run");

        assert_eq!(*held_during_copy.lock().expect("seen"), [true]);
        assert_eq!(git.held(), [false]);
        assert!(!writes.is_held());
    }

    #[tag(unit)]
    #[test]
    fn a_missing_folder_of_the_saves_is_recorded_without_git() {
        let target = FakeBackupTarget::default();
        let git = FakeGit::answering(GitStatus::Pushed, Some("abc1234"), None);
        let disk = FakeDisk::default();
        let service = backups(&configured(COPIES, true), &disk, &target, &git);
        let (run, logs) = captured(|| service.run(BackupTrigger::Daily));
        let error = format!("Saves folder not found: {SAVES}");
        assert_eq!(
            run,
            Ok(BackupRun {
                error: Some(error.clone()),
                failures: vec![error.clone()],
                ..empty_run(BackupTrigger::Daily)
            })
        );
        assert_eq!(target.copies(), []);
        assert_eq!(git.calls(), []);
        assert_eq!(
            logs,
            [(
                Level::WARN,
                format!("Backup of the saves (DAILY) to {COPIES}: {error}")
            )]
        );
        let french = ConfiguredSettings {
            language: "fr".to_owned(),
            ..configured(COPIES, true)
        };
        let run = backups(&french, &disk, &target, &git).run(BackupTrigger::Daily);
        assert_eq!(
            run.expect("run").error,
            Some(format!("Dossier des sauvegardes introuvable : {SAVES}"))
        );
    }

    #[tag(integration)]
    #[test]
    fn a_folder_of_the_copies_inside_the_saves_is_recorded_and_git_still_runs() {
        let target = FakeBackupTarget::default();
        let git = FakeGit::answering(GitStatus::Pushed, Some("abc1234"), Some("pushed"));
        // not checked when it is configured: checked again at each copy, regardless of case
        let service = backups(
            &configured("c:\\d2r\\SAVES\\copies", true),
            &saves(),
            &target,
            &git,
        );
        let (run, logs) = captured(|| service.run(BackupTrigger::Game));
        let run = run.expect("run");
        assert_eq!(
            run.error.as_deref(),
            Some("The backup folder is inside the saves folder")
        );
        assert_eq!(target.copies(), []);
        assert!(!run.created_folder);
        assert_eq!(
            git.calls(),
            [(
                PathBuf::from(SAVES),
                BackupTrigger::Game,
                "Copie {trigger}".to_owned()
            )]
        );
        assert_eq!(
            run.git,
            Some(GitResult {
                status: GitStatus::Pushed,
                commit: Some("abc1234".to_owned()),
                message: Some("pushed".to_owned()),
            })
        );
        assert_eq!(
            logs[0],
            (Level::INFO, "Git (GAME): PUSHED abc1234".to_owned())
        );
        let french = ConfiguredSettings {
            language: "fr".to_owned(),
            ..configured("C:\\D2R\\saves", true)
        };
        assert_eq!(
            backups(&french, &saves(), &target, &git)
                .run(BackupTrigger::Game)
                .expect("run")
                .error
                .as_deref(),
            Some("Le dossier des backups est dans le dossier des sauvegardes")
        );
    }

    #[tag(integration)]
    #[test]
    fn the_result_of_git_is_recorded_and_logged() {
        let target = FakeBackupTarget::default().answering(|_, _| {});
        let nothing = FakeGit::answering(GitStatus::Nothing, None, None);
        let backups_of = |git: &FakeGit| backups(&configured(COPIES, true), &saves(), &target, git);
        let with_nothing = backups_of(&nothing);
        let (run, logs) = captured(|| with_nothing.run(BackupTrigger::Manual));
        assert_eq!(
            run.expect("run").git.map(|git| git.status),
            Some(GitStatus::Nothing)
        );
        assert_eq!(logs[0], (Level::INFO, "Git (MANUAL): NOTHING".to_owned()));
        assert!(logs.iter().all(|(level, _)| *level == Level::INFO));
        let failed = FakeGit::answering(GitStatus::Error, None, Some("push refused"));
        let with_error = backups_of(&failed);
        let (run, logs) = captured(|| with_error.run(BackupTrigger::Manual));
        // an error of git does not make the copy fail
        assert_eq!(run.expect("run").error, None);
        assert_eq!(
            logs,
            [
                (Level::WARN, "Git (MANUAL): push refused".to_owned()),
                (
                    Level::INFO,
                    format!(
                        "Backup of the saves (MANUAL) to {WARLOCK_DAY}: 0 file(s) copied, 0 \
                         unchanged"
                    )
                )
            ]
        );
    }

    #[tag(integration)]
    #[test]
    fn git_is_not_run_when_the_option_is_off() {
        let target = FakeBackupTarget::default();
        let git = no_git();
        let run =
            backups(&configured(COPIES, false), &saves(), &target, &git).run(BackupTrigger::Manual);
        assert_eq!(run.expect("run").git, None);
        assert_eq!(git.calls(), []);
    }

    /// Answers a call with a copied file `C.d2s`, then a failure on `A.d2s`, whose temporary
    /// file is left for `left`.
    fn failing(left: Option<&'static str>) -> impl Fn(&Path, &mut CopyReport) + Send {
        move |_, report| {
            report.add_copied("C.d2s", 1);
            report.add_failed(CopyFailure {
                file: "A.d2s".to_owned(),
                reason: "locked".to_owned(),
                temporary_left: left.map(str::to_owned),
            });
        }
    }

    #[tag(integration)]
    #[test]
    fn the_first_failure_of_a_file_is_the_error_in_the_language_of_the_interface() {
        let run = |left: Option<&'static str>, language: &str| {
            let configured = ConfiguredSettings {
                language: language.to_owned(),
                ..configured(COPIES, false)
            };
            let target = FakeBackupTarget::default().answering(failing(left));
            let backups = backups(&configured, &saves(), &target, &no_git());
            captured(|| backups.run(BackupTrigger::Manual))
        };
        let (simple, logs) = run(None, "en");
        let simple = simple.expect("run");
        assert_eq!(simple.error.as_deref(), Some("A.d2s: locked"));
        assert_eq!((simple.failed_files, simple.copied_files), (1, 1));
        assert_eq!(
            logs,
            [(
                Level::WARN,
                format!("Backup of the saves (MANUAL) to {WARLOCK_DAY}: A.d2s: locked")
            )]
        );
        let (french, _) = run(None, "fr");
        assert_eq!(
            french.expect("run").error.as_deref(),
            Some("A.d2s : locked")
        );
        let (english, _) = run(Some("busy"), "en");
        assert_eq!(
            english.expect("run").error.as_deref(),
            Some("A.d2s: locked; temporary file not deleted: A.d2s.d2rtmp (busy)")
        );
        let (french, _) = run(Some("busy"), "fr");
        assert_eq!(
            french.expect("run").error.as_deref(),
            Some("A.d2s : locked ; fichier temporaire non supprimé : A.d2s.d2rtmp (busy)")
        );
    }

    #[tag(integration)]
    #[test]
    fn every_failure_of_a_copy_is_kept_with_the_error_first() {
        let target = FakeBackupTarget::default().answering(|_, report| {
            failing(None)(Path::new(""), report);
            report.add_failed(CopyFailure {
                file: "B.d2s".to_owned(),
                reason: "é".repeat(1000),
                temporary_left: None,
            });
        });
        let service = backups(&configured(COPIES, false), &saves(), &target, &no_git());
        let (run, logs) = captured(|| service.run(BackupTrigger::Manual));
        let run = run.expect("run");
        assert_eq!(
            logs,
            [(
                Level::WARN,
                format!(
                    "Backup of the saves (MANUAL) to {WARLOCK_DAY}: A.d2s: locked (and 1 more \
                     failure(s), kept in the history of the backups)"
                )
            )]
        );
        assert_eq!(
            run.failures,
            [
                "A.d2s: locked".to_owned(),
                format!("B.d2s: {}", "é".repeat(993))
            ]
        );
        assert_eq!(run.error.as_ref(), run.failures.first());
        assert_eq!(run.failed_files, 2);
    }

    #[tag(integration)]
    #[test]
    fn the_failures_are_cut_after_50_of_them_but_all_are_counted() {
        let run = |count: u32| {
            let target = FakeBackupTarget::default().answering(move |_, report| {
                for n in 1..=count {
                    report.add_failed(failure(&format!("{n}.d2s")));
                }
            });
            backups(&configured(COPIES, false), &saves(), &target, &no_git())
                .run(BackupTrigger::Manual)
                .expect("run")
        };
        let whole = run(50);
        assert_eq!((whole.failures.len(), whole.failed_files), (50, 50));
        assert_eq!(whole.failures[49], "50.d2s: locked");
        let cut = run(52);
        assert_eq!((cut.failures.len(), cut.failed_files), (51, 52));
        assert_eq!(cut.failures[49..], ["50.d2s: locked", "…"]);
    }

    #[tag(integration)]
    #[test]
    fn each_reason_that_stopped_the_copy_of_a_mode_is_kept_once() {
        let reasons = |expansion: &'static str| {
            let target = FakeBackupTarget::default().answering(move |target, report| {
                let of_warlock = target == Path::new(WARLOCK_DAY);
                let reason = if of_warlock {
                    "access denied"
                } else {
                    expansion
                };
                report.add_aborted(reason.to_owned());
            });
            backups(&configured(COPIES, false), &two_modes(), &target, &no_git())
                .run(BackupTrigger::Manual)
                .expect("run")
                .failures
        };
        assert_eq!(reasons("disk full"), ["access denied", "disk full"]);
        assert_eq!(reasons("access denied"), ["access denied"]);
    }

    #[tag(integration)]
    #[test]
    fn a_copy_that_stopped_keeps_its_reason_and_its_counts_and_the_other_modes_are_copied() {
        let target = FakeBackupTarget::default().answering(|target, report| {
            failing(None)(target, report);
            if target == Path::new(WARLOCK_DAY) {
                report.add_aborted("access denied".to_owned());
            }
        });
        let run = backups(&configured(COPIES, false), &two_modes(), &target, &no_git())
            .run(BackupTrigger::Manual)
            .expect("run");
        assert_eq!(run.error.as_deref(), Some("access denied"));
        assert_eq!(
            run.failures,
            ["access denied", "A.d2s: locked", "A.d2s: locked"]
        );
        assert_eq!((run.copied_files, run.failed_files), (2, 2));
        assert_eq!(
            target.targets(),
            [PathBuf::from(WARLOCK_DAY), PathBuf::from(EXPANSION_DAY)]
        );
    }

    #[tag(integration)]
    #[test]
    fn the_error_and_the_message_of_git_are_cut_to_1000_characters() {
        let long = "é".repeat(1001);
        let aborted = long.clone();
        let target = FakeBackupTarget::default()
            .answering(move |_, report| report.add_aborted(aborted.clone()));
        let git = FakeGit::answering(GitStatus::Error, None, Some(&long));
        let run = backups(&configured(COPIES, true), &saves(), &target, &git)
            .run(BackupTrigger::Manual)
            .expect("run");
        let cut = Some("é".repeat(1000));
        assert_eq!(run.error, cut);
        assert_eq!(run.git.and_then(|git| git.message), cut);
    }

    #[tag(integration)]
    #[test]
    fn the_scheduler_starts_the_copies_of_the_service() {
        let target = FakeBackupTarget::default()
            .with_folder(WARLOCK_DAY)
            .answering(|_, _| {});
        let backups = backups(&configured(COPIES, false), &saves(), &target, &no_git());
        assert_eq!(
            Backups::run(&backups, BackupTrigger::Daily),
            Ok(warlock_run(BackupTrigger::Daily))
        );
    }

    #[tag(unit)]
    #[test]
    fn the_names_of_the_triggers_are_in_screaming_snake_case() {
        let names = [
            BackupTrigger::Startup,
            BackupTrigger::GameStart,
            BackupTrigger::Game,
            BackupTrigger::GameStop,
            BackupTrigger::Daily,
            BackupTrigger::Manual,
        ]
        .map(BackupTrigger::name);
        assert_eq!(
            names,
            [
                "STARTUP",
                "GAME_START",
                "GAME",
                "GAME_STOP",
                "DAILY",
                "MANUAL"
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_trigger_is_written_in_json_as_its_name_and_read_back() {
        for trigger in [
            BackupTrigger::Startup,
            BackupTrigger::GameStart,
            BackupTrigger::Game,
            BackupTrigger::GameStop,
            BackupTrigger::Daily,
            BackupTrigger::Manual,
        ] {
            let json = serde_json::to_string(&trigger).expect("written");
            assert_eq!(json, format!("\"{}\"", trigger.name()));
            assert_eq!(
                serde_json::from_str::<BackupTrigger>(&json).expect("read"),
                trigger
            );
        }
    }

    #[tag(integration)]
    #[test]
    fn a_copy_that_ends_before_its_start_lasted_no_time() {
        // the clock went back during the copy
        let configured = configured(COPIES, false);
        let settings = AppSettings::new(&configured, FakeSettingsStore::empty(), PathBuf::new);
        let service = BackupService::new(
            Arc::new(settings),
            saves(),
            FakeBackupTarget::default(),
            no_git(),
            FakeClock::new(T0, -250),
            SavesWriteLock::default(),
            no_collections(),
        );
        let run = service.run(BackupTrigger::Manual).expect("copied");
        assert_eq!(run.duration, Duration::ZERO);
    }

    #[tag(unit)]
    #[test]
    fn a_run_is_written_in_json_with_camel_case_keys_and_read_back() {
        let run = BackupRun {
            copied_names: Some("Azula.d2s".to_owned()),
            error: Some("locked".to_owned()),
            failures: vec!["locked".to_owned(), "busy".to_owned()],
            git: Some(GitResult {
                status: GitStatus::Pushed,
                commit: Some("abc1234".to_owned()),
                message: None,
            }),
            ..warlock_run(BackupTrigger::GameStop)
        };
        let json = serde_json::to_string(&run).expect("written");
        assert_eq!(
            json,
            concat!(
                r#"{"startedAt":1796859000000,"durationMillis":250,"trigger":"GAME_STOP","#,
                r#""sourceDir":"C:\\D2R\\saves","targetDirs":["C:\\copies\\20261210-ROTW"],"#,
                r#""createdFolder":false,"copiedFiles":0,"unchangedFiles":0,"copiedBytes":0,"#,
                r#""failedFiles":0,"copiedNames":"Azula.d2s","error":"locked","#,
                r#""failures":["locked","busy"],"#,
                r#""git":{"status":"PUSHED","commit":"abc1234","message":null}}"#
            )
        );
        assert_eq!(serde_json::from_str::<BackupRun>(&json).expect("read"), run);
    }

    #[tag(unit)]
    #[test]
    fn a_run_recorded_before_the_copies_by_mode_is_read_with_its_single_folder() {
        let json = concat!(
            r#"{"startedAt":1796859000000,"durationMillis":250,"trigger":"DAILY","#,
            r#""sourceDir":"C:\\D2R\\saves","targetDir":"C:\\copies\\20261210","#,
            r#""createdFolder":true,"copiedFiles":0,"unchangedFiles":0,"copiedBytes":0,"#,
            r#""failedFiles":0,"copiedNames":null,"error":null,"git":null}"#
        );
        assert_eq!(
            serde_json::from_str::<BackupRun>(json).expect("read"),
            BackupRun {
                target_dirs: vec!["C:\\copies\\20261210".to_owned()],
                created_folder: true,
                ..empty_run(BackupTrigger::Daily)
            }
        );
        // neither a folder nor a list of folders
        let wrong = json.replace(r#""C:\\copies\\20261210""#, "7");
        assert!(serde_json::from_str::<BackupRun>(&wrong).is_err());
    }

    /// The dated folder of the Expansion, hardcore, of the day of [`T0`].
    const EXPANSION_HC_DAY: &str = "C:\\copies\\20261210-EXPANSION-HC";
    /// The copy of the collection of Reign of the Warlock, softcore, of the day of [`T0`].
    const WARLOCK_COPY: &str = "C:\\copies\\20261210-ROTW\\collection.json";

    /// Reign of the Warlock, softcore.
    const WARLOCK: GameMode = GameMode::new(Warlock, false);

    /// A collection started at `millis`, with the set item 7 found.
    fn a_collection(millis: i64) -> Collection {
        let mut collection = Collection::start(Timestamp::from_millis(millis));
        collection.record(
            Sighting::scan("set:7", Timestamp::from_millis(millis)),
            Recording::AfterStart,
        );
        collection
    }

    #[tag(integration)]
    #[test]
    fn the_collection_of_each_started_mode_is_copied_into_its_folder_of_the_day() {
        let store = FakeCollectionStore::default().with_collection(WARLOCK, a_collection(1));
        let target = FakeBackupTarget::default();
        let service = backups_with(&two_modes(), &target, &store);
        let (run, logs) = captured(|| service.run(BackupTrigger::Manual));
        assert_eq!(
            run,
            Ok(BackupRun {
                target_dirs: vec![WARLOCK_DAY.to_owned(), EXPANSION_DAY.to_owned()],
                created_folder: true,
                copied_files: 3,
                copied_bytes: 4 + COPY_SIZE,
                copied_names: Some(
                    "Lydia.d2s\n20261210-ROTW/collection.json\nMules/Old.d2s".to_owned()
                ),
                ..empty_run(BackupTrigger::Manual)
            })
        );
        assert_eq!(store.copy_files(), [PathBuf::from(WARLOCK_COPY)]);
        assert_eq!(store.copy(WARLOCK_COPY), Some(a_collection(1)));
        // the collection itself is neither written nor changed
        assert_eq!(store.writes(), 0);
        assert_eq!(
            logs[0],
            (
                Level::INFO,
                "Collections copied by the backup (MANUAL): Reign of the Warlock, softcore"
                    .to_owned()
            )
        );
    }

    #[tag(integration)]
    #[test]
    fn a_mode_with_a_started_collection_and_no_save_gets_a_folder_with_its_copy_alone() {
        let hardcore = GameMode::new(Expansion, true);
        let store = FakeCollectionStore::default()
            .with_collection(hardcore, a_collection(2))
            .with_collection(WARLOCK, a_collection(1));
        let target = FakeBackupTarget::default().with_folder(WARLOCK_DAY);
        let service = backups_with(&saves(), &target, &store);
        let (run, logs) = captured(|| service.run(BackupTrigger::Daily));
        let run = run.expect("run");
        assert_eq!(
            run.target_dirs,
            [WARLOCK_DAY.to_owned(), EXPANSION_HC_DAY.to_owned()]
        );
        assert!(run.created_folder);
        assert_eq!(run.copied_files, 3);
        assert_eq!(
            store.copy("C:\\copies\\20261210-EXPANSION-HC\\collection.json"),
            Some(a_collection(2))
        );
        // no save of that mode is copied
        assert_eq!(target.targets(), [PathBuf::from(WARLOCK_DAY)]);
        assert_eq!(
            logs[0],
            (
                Level::INFO,
                "Collections copied by the backup (DAILY): Reign of the Warlock, softcore; \
                 Expansion, hardcore"
                    .to_owned()
            )
        );
    }

    /// The copy of the collection of the Expansion, softcore, of the day of [`T0`].
    const EXPANSION_COPY: &str = "C:\\copies\\20261210-EXPANSION\\collection.json";

    /// The Expansion, softcore.
    const EXPANSION_SOFTCORE: GameMode = GameMode::new(Expansion, false);

    /// A collection started, with nothing found.
    fn an_empty_collection() -> Collection {
        Collection::start(Timestamp::from_millis(1))
    }

    #[tag(integration)]
    #[test]
    fn a_mode_without_character_whose_collection_is_empty_is_left_out_of_the_backup() {
        let store = FakeCollectionStore::default()
            .with_collection(WARLOCK, a_collection(1))
            .with_collection(EXPANSION_SOFTCORE, an_empty_collection())
            .with_collection(GameMode::new(Expansion, true), an_empty_collection());
        let service = backups_with(&saves(), &FakeBackupTarget::default(), &store);
        let (run, logs) = captured(|| service.run(BackupTrigger::Manual));
        assert_eq!(run.expect("run").target_dirs, [WARLOCK_DAY]);
        assert_eq!(store.copy_files(), [PathBuf::from(WARLOCK_COPY)]);
        assert_eq!(
            logs[1],
            (
                Level::INFO,
                "Game modes left out of the backup (MANUAL), without character and with an \
                 empty collection: Expansion, softcore; Expansion, hardcore"
                    .to_owned()
            )
        );
    }

    #[tag(integration)]
    #[test]
    fn a_mode_with_a_shared_stash_alone_keeps_its_folder_without_its_empty_collection() {
        let disk = saves().with_file("C:\\D2R\\saves\\SharedStashSoftCoreV2.d2i", "stash");
        let store = FakeCollectionStore::default()
            .with_collection(EXPANSION_SOFTCORE, an_empty_collection());
        let service = backups_with(&disk, &FakeBackupTarget::default(), &store);
        let (run, logs) = captured(|| service.run(BackupTrigger::Manual));
        let run = run.expect("run");
        assert_eq!(run.target_dirs, [WARLOCK_DAY, EXPANSION_DAY]);
        assert_eq!(
            run.copied_names.as_deref(),
            Some("Lydia.d2s\nSharedStashSoftCoreV2.d2i")
        );
        assert_eq!(store.copy_files(), Vec::<PathBuf>::new());
        // the mode itself is backed up
        assert_eq!(logs.len(), 1, "{logs:?}");
    }

    #[tag(integration)]
    #[test]
    fn the_empty_collection_of_a_mode_with_an_archived_character_is_copied() {
        let store = FakeCollectionStore::default()
            .with_collection(EXPANSION_SOFTCORE, an_empty_collection());
        let service = backups_with(&two_modes(), &FakeBackupTarget::default(), &store);
        service.run(BackupTrigger::Manual).expect("run");
        assert_eq!(store.copy(EXPANSION_COPY), Some(an_empty_collection()));
    }

    #[tag(integration)]
    #[test]
    fn a_mode_without_character_whose_dated_collection_is_empty_is_left_out_of_the_backup() {
        let dated = FakeDatedCollectionStore::default().with_dated(
            EXPANSION_SOFTCORE,
            DatedCollection::start(
                Timestamp::from_millis(1),
                StartSnapshot::new([], RuneCounts::default()),
            ),
        );
        let store = FakeCollectionStore::default();
        let service = BackupService {
            collections: SharedCollections::new(
                Arc::new(store.clone()),
                Arc::new(store.clone()),
                Arc::new(dated),
            ),
            ..backups_with(&saves(), &FakeBackupTarget::default(), &store)
        };
        let (run, logs) = captured(|| service.run(BackupTrigger::Daily));
        assert_eq!(run.expect("run").target_dirs, [WARLOCK_DAY]);
        assert_eq!(store.copy_files(), Vec::<PathBuf>::new());
        assert_eq!(
            logs[0],
            (
                Level::INFO,
                "Game modes left out of the backup (DAILY), without character and with an empty \
                 collection: Expansion, softcore"
                    .to_owned()
            )
        );
    }

    #[tag(integration)]
    #[test]
    fn an_empty_collection_left_out_keeps_the_copy_of_the_day() {
        let store = FakeCollectionStore::default()
            .with_collection(EXPANSION_SOFTCORE, an_empty_collection())
            .with_copy(EXPANSION_COPY, an_empty_collection());
        let target = FakeBackupTarget::default().with_folder(EXPANSION_DAY);
        let service = backups_with(&saves(), &target, &store);
        let run = service.run(BackupTrigger::Manual).expect("run");
        assert_eq!(run.target_dirs, [WARLOCK_DAY]);
        assert_eq!(run.unchanged_files, 0);
        assert_eq!(store.copy(EXPANSION_COPY), Some(an_empty_collection()));
    }

    #[tag(integration)]
    #[test]
    fn the_copy_of_the_day_is_replaced_only_when_the_collection_changed() {
        let unchanged = FakeCollectionStore::default()
            .with_collection(WARLOCK, a_collection(1))
            .with_copy(WARLOCK_COPY, a_collection(1));
        let target = FakeBackupTarget::default().with_folder(WARLOCK_DAY);
        let service = backups_with(&saves(), &target, &unchanged);
        let (run, logs) = captured(|| service.run(BackupTrigger::Game));
        let run = run.expect("run");
        assert_eq!((run.copied_files, run.unchanged_files), (1, 1));
        assert_eq!(run.copied_names.as_deref(), Some("Lydia.d2s"));
        assert!(!run.created_folder);
        assert_eq!(logs.len(), 1, "{logs:?}");
        // changed since the copy of the day
        let changed = FakeCollectionStore::default()
            .with_collection(WARLOCK, a_collection(2))
            .with_copy(WARLOCK_COPY, a_collection(1));
        let run = backups_with(&saves(), &target, &changed)
            .run(BackupTrigger::Game)
            .expect("run");
        assert_eq!((run.copied_files, run.unchanged_files), (2, 0));
        assert_eq!(changed.copy(WARLOCK_COPY), Some(a_collection(2)));
        // a copy of the day that cannot be read is replaced
        let unreadable_copy = FakeCollectionStore::default()
            .with_collection(WARLOCK, a_collection(1))
            .unreadable_copy(WARLOCK_COPY, "bad json");
        let run = backups_with(&saves(), &target, &unreadable_copy)
            .run(BackupTrigger::Game)
            .expect("run");
        assert_eq!(run.copied_files, 2);
        assert_eq!(unreadable_copy.copy(WARLOCK_COPY), Some(a_collection(1)));
    }

    #[tag(integration)]
    #[test]
    fn an_unreadable_collection_is_not_copied_and_keeps_the_copy_of_the_day() {
        let hardcore = GameMode::new(Expansion, true);
        let store = FakeCollectionStore::default()
            .unreadable(WARLOCK, "bad json")
            .unreadable(hardcore, "locked")
            .with_copy(WARLOCK_COPY, a_collection(1));
        let target = FakeBackupTarget::default();
        let service = backups_with(&saves(), &target, &store);
        let (run, logs) = captured(|| service.run(BackupTrigger::Manual));
        let run = run.expect("run");
        // the Expansion, hardcore, has no save: no folder
        assert_eq!(run.target_dirs, [WARLOCK_DAY.to_owned()]);
        assert_eq!((run.copied_files, run.failed_files), (1, 0));
        assert_eq!(run.error, None);
        assert_eq!(store.copy(WARLOCK_COPY), Some(a_collection(1)));
        assert_eq!(store.copy_files(), [PathBuf::from(WARLOCK_COPY)]);
        assert_eq!(
            logs[..2],
            [
                (
                    Level::WARN,
                    format!(
                        "The collection of Reign of the Warlock, softcore cannot be read, not \
                         copied to the backup {WARLOCK_DAY}: bad json"
                    )
                ),
                (
                    Level::WARN,
                    format!(
                        "The collection of Expansion, hardcore cannot be read, not copied to \
                         the backup {EXPANSION_HC_DAY}: locked"
                    )
                ),
            ]
        );
    }

    #[tag(integration)]
    #[test]
    fn a_copy_of_a_collection_that_fails_is_a_failure_of_the_backup() {
        let store = FakeCollectionStore::default()
            .with_collection(WARLOCK, a_collection(1))
            .unwritable_copies();
        let target = FakeBackupTarget::default();
        let service = keeping_with(1, &with_older_backups(), &target, &store);
        let (run, logs) = captured(|| service.run(BackupTrigger::Manual));
        let run = run.expect("run");
        assert_eq!((run.copied_files, run.failed_files), (2, 1));
        assert_eq!(
            run.error.as_deref(),
            Some("20261210-ROTW/collection.json: backup disk full")
        );
        // a backup with an error deletes no older backup
        assert_eq!(target.deleted_folders(), Vec::<PathBuf>::new());
        assert_eq!(
            logs[0],
            (
                Level::WARN,
                format!(
                    "The collection of Reign of the Warlock, softcore could not be copied to \
                     the backup {WARLOCK_DAY}: backup disk full"
                )
            )
        );
    }

    #[tag(integration)]
    #[test]
    fn the_dated_collection_and_the_trophies_of_each_mode_are_copied_into_its_folder() {
        let hardcore = GameMode::new(Expansion, true);
        let started = Timestamp::from_millis(5);
        let dated = FakeDatedCollectionStore::default()
            .with_dated(
                WARLOCK,
                DatedCollection::start(started, StartSnapshot::new([], RuneCounts::default())),
            )
            .with_trophy(
                hardcore,
                Trophy::restore(started, Timestamp::from_millis(9), BTreeMap::new()),
            );
        let store = FakeCollectionStore::default().with_collection(WARLOCK, a_collection(1));
        let target = FakeBackupTarget::default();
        let service = BackupService {
            collections: SharedCollections::new(
                Arc::new(store.clone()),
                Arc::new(store.clone()),
                Arc::new(dated.clone()),
            ),
            ..backups_with(&saves(), &target, &store)
        };
        let (run, logs) = captured(|| service.run(BackupTrigger::Manual));
        let run = run.expect("run");
        // the hardcore mode has nothing but its trophies: they give it its folder
        assert_eq!(
            run.target_dirs,
            [WARLOCK_DAY.to_owned(), EXPANSION_HC_DAY.to_owned()]
        );
        assert_eq!(run.copied_files, 4);
        assert_eq!(
            run.copied_names.as_deref(),
            Some(
                "Lydia.d2s\n20261210-ROTW/collection.json\n20261210-ROTW/collection-dated.json\n\
                 20261210-EXPANSION-HC/collection-trophies.json"
            )
        );
        assert_eq!(
            store.copy_files(),
            [
                PathBuf::from("C:\\copies\\20261210-EXPANSION-HC\\collection-trophies.json"),
                PathBuf::from("C:\\copies\\20261210-ROTW\\collection-dated.json"),
                PathBuf::from(WARLOCK_COPY),
            ]
        );
        assert_eq!(
            logs[..3],
            [
                (
                    Level::INFO,
                    "Collections copied by the backup (MANUAL): Reign of the Warlock, softcore"
                        .to_owned()
                ),
                (
                    Level::INFO,
                    "Dated collections copied by the backup (MANUAL): Reign of the Warlock, \
                     softcore"
                        .to_owned()
                ),
                (
                    Level::INFO,
                    "Trophies copied by the backup (MANUAL): Expansion, hardcore".to_owned()
                ),
            ]
        );
        // a second backup of the day finds the copies of the collections up to date
        let (run, logs) = captured(|| service.run(BackupTrigger::Manual));
        let run = run.expect("run");
        assert_eq!(run.copied_names.as_deref(), Some("Lydia.d2s"));
        assert_eq!(run.unchanged_files, 3);
        assert_eq!(logs.len(), 1, "{logs:?}");
    }

    #[tag(integration)]
    #[test]
    fn no_collection_is_copied_when_the_saves_are_not_copied() {
        let store = FakeCollectionStore::default().with_collection(WARLOCK, a_collection(1));
        let target = FakeBackupTarget::default();
        let inside = ConfiguredSettings {
            backup_dir: "C:\\D2R\\saves\\copies".to_owned(),
            ..configured(COPIES, false)
        };
        let settings = AppSettings::new(&inside, FakeSettingsStore::empty(), PathBuf::new);
        let service = BackupService::new(
            Arc::new(settings),
            saves(),
            target,
            no_git(),
            FakeClock::new(T0, 250),
            SavesWriteLock::default(),
            collections_of(&store),
        );
        service.run(BackupTrigger::Manual).expect("run");
        assert_eq!(store.copy_files(), Vec::<PathBuf>::new());
    }

    fn failure(file: &str) -> CopyFailure {
        CopyFailure {
            file: file.to_owned(),
            reason: "locked".to_owned(),
            temporary_left: None,
        }
    }

    #[tag(unit)]
    #[test]
    fn a_report_counts_the_files_and_keeps_the_failures() {
        let mut report = CopyReport::default();
        report.add_copied("Azula.d2s", 6);
        report.add_unchanged();
        report.add_copied("Archive/MuleA.d2s", 4);
        report.add_failed(failure("A.d2s"));
        report.add_failed(failure("B.d2s"));
        report.add_unchanged();
        assert_eq!(
            report,
            CopyReport {
                copied: 2,
                unchanged: 2,
                failed: 2,
                bytes: 10,
                names: "Azula.d2s\nArchive/MuleA.d2s".to_owned(),
                failures: vec![failure("A.d2s"), failure("B.d2s")],
                aborted: Vec::new(),
                names_full: false,
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn the_names_are_cut_once_they_reach_3900_characters() {
        let mut report = CopyReport::default();
        // 47 names of 82 characters separated by a line break: exactly 3900 characters
        for i in 0..48 {
            report.add_copied(&format!("{i:02}{}", "x".repeat(80)), 0);
        }
        assert_eq!(report.copied, 48);
        assert_eq!(report.names.chars().count(), NAMES_MAX + 2);
        assert!(report.names.ends_with("x\n…"));
        assert_eq!(report.names.lines().count(), 47 + 1);
        // one character fewer: not cut
        let mut report = CopyReport::default();
        report.add_copied(&"y".repeat(NAMES_MAX - 1), 0);
        assert_eq!(report.names, "y".repeat(NAMES_MAX - 1));
    }

    #[tag(unit)]
    #[test]
    fn the_length_of_the_names_is_counted_in_utf16_units() {
        let mut accents = CopyReport::default();
        accents.add_copied(&"é".repeat(NAMES_MAX - 1), 0);
        assert!(!accents.names.ends_with('…'));
        let mut emojis = CopyReport::default();
        emojis.add_copied(&"😀".repeat(NAMES_MAX / 2), 0);
        assert!(emojis.names.ends_with("😀\n…"));
    }

    #[tag(unit)]
    #[test]
    fn a_copy_is_up_to_date_with_the_same_size_and_a_date_less_than_a_second_apart() {
        let file = |modified, size| FileMetadata {
            modified: Timestamp::from_millis(modified),
            size,
        };
        let saved = file(10_000, 6);
        assert!(is_unchanged(saved, file(10_999, 6)));
        assert!(is_unchanged(saved, file(9_001, 6)));
        assert!(!is_unchanged(saved, file(11_000, 6)));
        assert!(!is_unchanged(saved, file(9_000, 6)));
        assert!(!is_unchanged(saved, file(10_000, 7)));
    }

    /// Commits through the port `git`.
    fn commit<G: CommitSaves>(git: &G, dir: &Path, trigger: BackupTrigger) -> GitResult {
        git.commit_and_push(dir, trigger, "{date}")
    }

    #[tag(unit)]
    #[test]
    fn a_shared_git_commits_like_the_git() {
        let git = FakeGit::answering(GitStatus::Pushed, Some("abc1234"), None);
        let result = commit(
            &Arc::new(git.clone()),
            Path::new(SAVES),
            BackupTrigger::Daily,
        );
        assert_eq!(result.commit.as_deref(), Some("abc1234"));
        assert_eq!(
            git.calls(),
            [(
                PathBuf::from(SAVES),
                BackupTrigger::Daily,
                "{date}".to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_backup_that_cannot_start_has_an_english_text_for_the_logs() {
        let error = BackupError::NoBackupFolder;
        assert_eq!(error.to_string(), "no backup folder configured");
        assert!(std::error::Error::source(&error).is_none());
    }
}
