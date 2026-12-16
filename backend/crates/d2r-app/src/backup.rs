//! Copy of the saves: the folder of the saves, archive
//! folders included, hidden folders (`.git`…) and the files left out by [`is_left_out`]
//! (`*.bak`, `*.tmp`) excluded, is copied into
//! `<folder of the copies>/YYYYMMDD`, at the local date of the day. Only the new or modified
//! files are copied, nothing is ever deleted, and each file is written whole or not at all
//! (temporary file, then rename). The walk of the folders and the writes are those of the
//! `BackupTarget` port, whose adapter lives in `d2r-infra`.

pub mod backup_scheduler;
pub mod copies;
pub mod game_process;
pub mod git_sync;
pub mod recorded_backups;
pub mod restore;
pub mod restore_error;

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use d2r_core::language::Language;
use d2r_core::text::utf16_len;
use d2r_core::translations::{text, text_with};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::backup::backup_scheduler::Backups;
use crate::backup::git_sync::{GitResult, GitStatus};
use crate::save_store::FileMetadata;
use crate::saves_write_lock::SavesWriteLock;
use crate::settings::settings_store::SettingsStore;
use crate::settings::{AppSettings, absolute, is_inside, local_path};
use crate::time::clock::Clock;
use crate::time::timestamp::Timestamp;

/// Longest list of the names of the copied files, in UTF-16 units, before it is cut.
const NAMES_MAX: usize = 3900;
/// Difference of modification dates still seen as the same date: some file systems round the
/// dates to the second.
const MTIME_TOLERANCE: Duration = Duration::from_secs(1);

/// Suffix of the temporary file a file is copied to before it replaces its copy.
pub const TEMPORARY_SUFFIX: &str = ".d2rtmp";

/// Extensions of the files of the saves folder left out of the copies and of the git commit
/// ([`is_left_out`]): the safety copies and the temporary files of an item move.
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

    /// Copies the files of `source` that are missing from `target`, or whose copy is not up
    /// to date ([`is_unchanged`]), creating `target` and its folders; hidden folders, the
    /// folder of the set-aside versions at the top of `source`
    /// ([`is_set_aside_versions_folder`](crate::scan::save_files::is_set_aside_versions_folder)),
    /// symbolic links and the files left out ([`is_left_out`]: `*.bak`, `*.tmp`) are skipped,
    /// nothing is deleted.
    fn copy_new_files(&self, source: &Path, target: &Path) -> CopyReport;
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
    /// Dated folder that received the copy (`…/YYYYMMDD`).
    pub target_dir: String,
    /// The dated folder was created by this copy.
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
    /// Commit and push after the copy (its message at most 1000 characters), none if git is
    /// not active.
    pub git: Option<GitResult>,
}

/// The copies of the saves of `settings`, into `target`, committed by `git`, dated by `clock`;
/// each copy that ran is returned to its caller.
pub struct BackupService<T, G, C, S> {
    target: T,
    git: G,
    clock: C,
    settings: Arc<AppSettings<S>>,
    /// Held during a copy: two copies never overlap.
    exclusive: Mutex<()>,
    /// The lock of the writes of the saves, shared with the services that write them.
    writes: SavesWriteLock,
}

impl<T: BackupTarget, G: CommitSaves, C: Clock, S: SettingsStore> BackupService<T, G, C, S> {
    /// The copies of the saves of `settings`, read under the shared lock `writes`.
    pub fn new(
        settings: Arc<AppSettings<S>>,
        target: T,
        git: G,
        clock: C,
        writes: SavesWriteLock,
    ) -> Self {
        BackupService {
            target,
            git,
            clock,
            settings,
            exclusive: Mutex::new(()),
            writes,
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
        let target = absolute(&local_path(&backup.dir)).join(self.local_day(started_at));
        let language = settings.language;
        let mut report = CopyReport::default();
        let mut created_folder = false;
        let error = if !self.target.is_directory(&source) {
            Some(text_with(
                language,
                "error.savesDirNotFound",
                &[("dir", &source.display())],
            ))
        } else if is_inside(&target, &source) {
            Some(text(language, "backup.error.insideSaves").to_owned())
        } else {
            created_folder = !self.target.is_directory(&target);
            // the saves are read under the lock of the writes, released before git, which
            // takes it itself
            let _writes = self.writes.hold();
            report = self.target.copy_new_files(&source, &target);
            report.aborted.clone().or_else(|| {
                report
                    .first_failure
                    .as_ref()
                    .map(|f| failure_text(f, language))
            })
        };
        // commit and push: done even if the copy failed, as long as the saves are there
        let git = (backup.git_active() && self.target.is_directory(&source)).then(|| {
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
        let target_dir = target.display().to_string();
        match &error {
            Some(error) => tracing::warn!(
                "Backup of the saves ({}) to {target_dir}: {error}",
                trigger.name()
            ),
            None => tracing::info!(
                "Backup of the saves ({}) to {target_dir}: {} file(s) copied, {} unchanged",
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
            target_dir,
            created_folder,
            copied_files: report.copied,
            unchanged_files: report.unchanged,
            copied_bytes: report.bytes,
            failed_files: report.failed,
            copied_names: (!report.names.is_empty()).then_some(report.names),
            error: error.map(cut),
            git,
        })
    }

    /// Local date of `at` as `YYYYMMDD`.
    fn local_day(&self, at: Timestamp) -> String {
        let date = self.clock.local_date_time(at);
        format!("{:04}{:02}{:02}", date.year, date.month, date.day)
    }
}

impl<T: BackupTarget, G: CommitSaves, C: Clock, S: SettingsStore> Backups
    for BackupService<T, G, C, S>
{
    fn run(&self, trigger: BackupTrigger) -> Result<BackupRun, BackupError> {
        BackupService::run(self, trigger)
    }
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
    /// Reason given by the system.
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
    /// First failure, none if there was none.
    pub first_failure: Option<CopyFailure>,
    /// Reason why the copy stopped (folder of the copy that could not be created), none if it
    /// went to the end.
    pub aborted: Option<String>,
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

    /// Counts the failure `failure`; only the first one is kept.
    pub fn add_failed(&mut self, failure: CopyFailure) {
        self.failed += 1;
        self.first_failure.get_or_insert(failure);
    }
}

/// Whether the file `file` of the saves folder is left out of the copies and of the git
/// commit: a safety copy (`*.bak`) or a temporary file (`*.tmp`) left by an item move, whatever
/// the case of its extension.
pub fn is_left_out(file: &Path) -> bool {
    file.extension().is_some_and(|extension| {
        LEFT_OUT_EXTENSIONS
            .iter()
            .any(|left_out| extension.eq_ignore_ascii_case(left_out))
    })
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
    use std::collections::HashSet;
    use std::path::{Path, PathBuf};
    use std::sync::mpsc;
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    use tracing::Level;

    use super::{
        BackupError, BackupRun, BackupService, BackupTarget, BackupTrigger, CommitSaves,
        CopyFailure, CopyReport, NAMES_MAX, is_left_out, is_unchanged,
    };
    use crate::backup::backup_scheduler::Backups;
    use crate::backup::git_sync::{GitResult, GitStatus};
    use crate::save_store::FileMetadata;
    use crate::saves_write_lock::SavesWriteLock;
    use crate::settings::{AppSettings, ConfiguredSettings};
    use crate::testing::clock::FakeClock;
    use crate::testing::log_capture::captured;
    use crate::testing::settings_store::FakeSettingsStore;
    use crate::time::timestamp::Timestamp;

    /// 2026-12-09 23:30 UTC: 2026-12-10 00:30 at UTC+1.
    const T0: i64 = 1_796_859_000_000;
    const SAVES: &str = "C:\\D2R\\saves";
    const DAY: &str = "C:\\copies\\20261210";

    /// What the fake target was asked, and what it answers.
    #[derive(Default)]
    struct TargetState {
        folders: HashSet<PathBuf>,
        report: CopyReport,
        copies: Vec<(PathBuf, PathBuf)>,
        during_copy: Option<Box<dyn FnOnce() + Send>>,
    }

    /// Target whose folders and report are set by the test; its clones share its state.
    #[derive(Clone, Default)]
    struct FakeTarget(Arc<Mutex<TargetState>>);

    impl FakeTarget {
        fn with_folder(self, folder: &str) -> Self {
            self.state().folders.insert(PathBuf::from(folder));
            self
        }

        fn answering(self, report: CopyReport) -> Self {
            self.state().report = report;
            self
        }

        fn state(&self) -> std::sync::MutexGuard<'_, TargetState> {
            self.0.lock().expect("target")
        }

        fn copies(&self) -> Vec<(PathBuf, PathBuf)> {
            self.state().copies.clone()
        }
    }

    impl BackupTarget for FakeTarget {
        fn is_directory(&self, path: &Path) -> bool {
            self.state().folders.contains(path)
        }

        fn copy_new_files(&self, source: &Path, target: &Path) -> CopyReport {
            let action = self.state().during_copy.take();
            if let Some(action) = action {
                action();
            }
            let mut state = self.state();
            state
                .copies
                .push((source.to_path_buf(), target.to_path_buf()));
            state.folders.insert(target.to_path_buf());
            state.report.clone()
        }
    }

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

    type Service = BackupService<FakeTarget, FakeGit, FakeClock, FakeSettingsStore>;

    /// The copies of `configured` into `target`, committed by `git`; each reading of the
    /// clock is 250 ms after the previous one, at UTC+1.
    fn backups(configured: &ConfiguredSettings, target: &FakeTarget, git: &FakeGit) -> Service {
        backups_under(configured, target, git, &SavesWriteLock::default())
    }

    /// Like [`backups`], the saves read under the lock of the writes `writes`.
    fn backups_under(
        configured: &ConfiguredSettings,
        target: &FakeTarget,
        git: &FakeGit,
        writes: &SavesWriteLock,
    ) -> Service {
        let settings = AppSettings::new(configured, FakeSettingsStore::empty(), PathBuf::new);
        BackupService::new(
            Arc::new(settings),
            target.clone(),
            git.clone(),
            FakeClock::new(T0, 250).in_zone(|_| 3600),
            writes.clone(),
        )
    }

    fn no_git() -> FakeGit {
        FakeGit::answering(GitStatus::Nothing, None, None)
    }

    /// A run of the copy into [`DAY`] that did nothing.
    fn empty_run(trigger: BackupTrigger) -> BackupRun {
        BackupRun {
            started_at: Timestamp::from_millis(T0),
            duration: Duration::from_millis(250),
            trigger,
            source_dir: SAVES.to_owned(),
            target_dir: DAY.to_owned(),
            created_folder: false,
            copied_files: 0,
            unchanged_files: 0,
            copied_bytes: 0,
            failed_files: 0,
            copied_names: None,
            error: None,
            git: None,
        }
    }

    fn report_of(copied: &[(&str, u64)], unchanged: u32) -> CopyReport {
        let mut report = CopyReport::default();
        for &(file, size) in copied {
            report.add_copied(file, size);
        }
        (0..unchanged).for_each(|_| report.add_unchanged());
        report
    }

    #[test]
    fn a_run_without_folder_of_the_copies_is_refused_and_does_nothing() {
        for dir in ["", "   "] {
            let target = FakeTarget::default().with_folder(SAVES);
            let git = no_git();
            let service = backups(&configured(dir, true), &target, &git);
            assert_eq!(
                service.run(BackupTrigger::Manual),
                Err(BackupError::NoBackupFolder)
            );
            assert_eq!(target.copies(), []);
            assert_eq!(git.calls(), []);
        }
    }

    #[test]
    fn the_saves_are_copied_into_the_folder_of_the_local_day() {
        let target = FakeTarget::default()
            .with_folder(SAVES)
            .answering(report_of(&[("Azula.d2s", 2), ("Archive/MuleA.d2s", 4)], 0));
        let service = backups(&configured("C:\\copies", false), &target, &no_git());
        let (run, logs) = captured(|| service.run(BackupTrigger::Manual));
        assert_eq!(
            run,
            Ok(BackupRun {
                created_folder: true,
                copied_files: 2,
                copied_bytes: 6,
                copied_names: Some("Azula.d2s\nArchive/MuleA.d2s".to_owned()),
                ..empty_run(BackupTrigger::Manual)
            })
        );
        assert_eq!(
            target.copies(),
            [(PathBuf::from(SAVES), PathBuf::from(DAY))]
        );
        assert_eq!(
            logs,
            [(
                Level::INFO,
                format!("Backup of the saves (MANUAL) to {DAY}: 2 file(s) copied, 0 unchanged")
            )]
        );
    }

    #[test]
    fn a_second_copy_of_the_day_updates_the_same_folder() {
        let target = FakeTarget::default()
            .with_folder(SAVES)
            .with_folder(DAY)
            .answering(report_of(&[], 2));
        let service = backups(&configured("C:\\copies", false), &target, &no_git());
        assert_eq!(
            service.run(BackupTrigger::Game),
            Ok(BackupRun {
                unchanged_files: 2,
                ..empty_run(BackupTrigger::Game)
            })
        );
    }

    #[test]
    fn two_copies_asked_together_never_overlap() {
        let target = FakeTarget::default().with_folder(SAVES);
        let service = Arc::new(backups(
            &configured("C:\\copies", false),
            &target,
            &no_git(),
        ));
        let (overlap, overlap_rx) = mpsc::channel();
        let second = Arc::clone(&service);
        target.state().during_copy = Some(Box::new(move || {
            let (done, done_rx) = mpsc::channel();
            let thread = thread::spawn(move || {
                second.run(BackupTrigger::Manual).expect("run");
                let _ = done.send(());
            });
            // a second copy that does not wait for this one ends now, during this copy; one
            // that waits only starts once this copy is over
            let ended = done_rx.recv_timeout(Duration::from_millis(200)).is_ok();
            overlap.send((ended, thread)).expect("test waiting");
        }));
        service.run(BackupTrigger::Startup).expect("run");
        let (ended, thread) = overlap_rx
            .recv_timeout(Duration::from_secs(10))
            .expect("second copy asked");
        thread.join().expect("second copy");
        assert!(!ended, "the second copy ran during the first one");
        assert_eq!(target.copies().len(), 2);
    }

    #[test]
    fn a_copy_waits_for_the_end_of_a_write_of_the_saves() {
        // a write (a move of items) holds the shared lock between its two replacements of
        // files: a copy asked meanwhile must not read the saves before the write ends
        let writes = SavesWriteLock::default();
        let target = FakeTarget::default().with_folder(SAVES);
        let service = backups_under(
            &configured("C:\\copies", false),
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

    #[test]
    fn the_copy_holds_the_lock_of_the_writes_but_git_runs_without_it() {
        // the copy reads the saves under the lock; git takes it itself while it reads them,
        // and its push, long, must not hold back the writes
        let writes = SavesWriteLock::default();
        let target = FakeTarget::default().with_folder(SAVES);
        let held_during_copy: Arc<Mutex<Vec<bool>>> = Arc::default();
        let (seen, watched) = (Arc::clone(&held_during_copy), writes.clone());
        target.state().during_copy = Some(Box::new(move || {
            seen.lock().expect("seen").push(watched.is_held());
        }));
        let git = FakeGit::answering(GitStatus::Pushed, Some("abc1234"), None).watching(&writes);
        let service = backups_under(&configured("C:\\copies", true), &target, &git, &writes);

        service.run(BackupTrigger::Manual).expect("run");

        assert_eq!(*held_during_copy.lock().expect("seen"), [true]);
        assert_eq!(git.held(), [false]);
        assert!(!writes.is_held());
    }

    #[test]
    fn a_missing_folder_of_the_saves_is_recorded_without_git() {
        let target = FakeTarget::default();
        let git = FakeGit::answering(GitStatus::Pushed, Some("abc1234"), None);
        let service = backups(&configured("C:\\copies", true), &target, &git);
        let (run, logs) = captured(|| service.run(BackupTrigger::Daily));
        let error = format!("Saves folder not found: {SAVES}");
        assert_eq!(
            run,
            Ok(BackupRun {
                error: Some(error.clone()),
                ..empty_run(BackupTrigger::Daily)
            })
        );
        assert_eq!(target.copies(), []);
        assert_eq!(git.calls(), []);
        assert_eq!(
            logs,
            [(
                Level::WARN,
                format!("Backup of the saves (DAILY) to {DAY}: {error}")
            )]
        );
        let french = ConfiguredSettings {
            language: "fr".to_owned(),
            ..configured("C:\\copies", true)
        };
        let run = backups(&french, &target, &git).run(BackupTrigger::Daily);
        assert_eq!(
            run.expect("run").error,
            Some(format!("Dossier des sauvegardes introuvable : {SAVES}"))
        );
    }

    #[test]
    fn a_folder_of_the_copies_inside_the_saves_is_recorded_and_git_still_runs() {
        let target = FakeTarget::default().with_folder(SAVES);
        let git = FakeGit::answering(GitStatus::Pushed, Some("abc1234"), Some("pushed"));
        // not checked when it is configured: checked again at each copy, regardless of case
        let service = backups(&configured("c:\\d2r\\SAVES\\copies", true), &target, &git);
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
            backups(&french, &target, &git)
                .run(BackupTrigger::Game)
                .expect("run")
                .error
                .as_deref(),
            Some("Le dossier des copies est dans le dossier des sauvegardes")
        );
    }

    #[test]
    fn the_result_of_git_is_recorded_and_logged() {
        let target = FakeTarget::default().with_folder(SAVES);
        let nothing = FakeGit::answering(GitStatus::Nothing, None, None);
        let backups_of = |git: &FakeGit| backups(&configured("C:\\copies", true), &target, git);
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
                    format!("Backup of the saves (MANUAL) to {DAY}: 0 file(s) copied, 0 unchanged")
                )
            ]
        );
    }

    #[test]
    fn git_is_not_run_when_the_option_is_off() {
        let target = FakeTarget::default().with_folder(SAVES);
        let git = no_git();
        let run =
            backups(&configured("C:\\copies", false), &target, &git).run(BackupTrigger::Manual);
        assert_eq!(run.expect("run").git, None);
        assert_eq!(git.calls(), []);
    }

    /// A report whose first failure is on `A.d2s`, whose temporary file is left for `left`.
    fn failed_report(left: Option<&str>) -> CopyReport {
        let mut report = report_of(&[("C.d2s", 1)], 0);
        report.add_failed(CopyFailure {
            file: "A.d2s".to_owned(),
            reason: "locked".to_owned(),
            temporary_left: left.map(str::to_owned),
        });
        report
    }

    #[test]
    fn the_first_failure_of_a_file_is_the_error_in_the_language_of_the_interface() {
        let run = |report: CopyReport, language: &str| {
            let configured = ConfiguredSettings {
                language: language.to_owned(),
                ..configured("C:\\copies", false)
            };
            let target = FakeTarget::default().with_folder(SAVES).answering(report);
            let backups = backups(&configured, &target, &no_git());
            captured(|| backups.run(BackupTrigger::Manual))
        };
        let (simple, logs) = run(failed_report(None), "en");
        let simple = simple.expect("run");
        assert_eq!(simple.error.as_deref(), Some("A.d2s: locked"));
        assert_eq!((simple.failed_files, simple.copied_files), (1, 1));
        assert_eq!(
            logs,
            [(
                Level::WARN,
                format!("Backup of the saves (MANUAL) to {DAY}: A.d2s: locked")
            )]
        );
        let (french, _) = run(failed_report(None), "fr");
        assert_eq!(
            french.expect("run").error.as_deref(),
            Some("A.d2s : locked")
        );
        let (english, _) = run(failed_report(Some("busy")), "en");
        assert_eq!(
            english.expect("run").error.as_deref(),
            Some("A.d2s: locked; temporary file not deleted: A.d2s.d2rtmp (busy)")
        );
        let (french, _) = run(failed_report(Some("busy")), "fr");
        assert_eq!(
            french.expect("run").error.as_deref(),
            Some("A.d2s : locked ; fichier temporaire non supprimé : A.d2s.d2rtmp (busy)")
        );
    }

    #[test]
    fn a_copy_that_stopped_keeps_its_reason_and_its_counts() {
        let mut report = failed_report(None);
        report.aborted = Some("access denied".to_owned());
        let target = FakeTarget::default().with_folder(SAVES).answering(report);
        let run = backups(&configured("C:\\copies", false), &target, &no_git())
            .run(BackupTrigger::Manual)
            .expect("run");
        assert_eq!(run.error.as_deref(), Some("access denied"));
        assert_eq!((run.copied_files, run.failed_files), (1, 1));
    }

    #[test]
    fn the_error_and_the_message_of_git_are_cut_to_1000_characters() {
        let long = "é".repeat(1001);
        let report = CopyReport {
            aborted: Some(long.clone()),
            ..CopyReport::default()
        };
        let target = FakeTarget::default().with_folder(SAVES).answering(report);
        let git = FakeGit::answering(GitStatus::Error, None, Some(&long));
        let run = backups(&configured("C:\\copies", true), &target, &git)
            .run(BackupTrigger::Manual)
            .expect("run");
        let cut = Some("é".repeat(1000));
        assert_eq!(run.error, cut);
        assert_eq!(run.git.and_then(|git| git.message), cut);
    }

    #[test]
    fn the_scheduler_starts_the_copies_of_the_service() {
        let target = FakeTarget::default().with_folder(SAVES).with_folder(DAY);
        let backups = backups(&configured("C:\\copies", false), &target, &no_git());
        assert_eq!(
            Backups::run(&backups, BackupTrigger::Daily),
            Ok(empty_run(BackupTrigger::Daily))
        );
    }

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

    #[test]
    fn a_copy_that_ends_before_its_start_lasted_no_time() {
        // the clock went back during the copy
        let configured = configured("C:\\copies", false);
        let settings = AppSettings::new(&configured, FakeSettingsStore::empty(), PathBuf::new);
        let service = BackupService::new(
            Arc::new(settings),
            FakeTarget::default().with_folder(SAVES),
            no_git(),
            FakeClock::new(T0, -250),
            SavesWriteLock::default(),
        );
        let run = service.run(BackupTrigger::Manual).expect("copied");
        assert_eq!(run.duration, Duration::ZERO);
    }

    #[test]
    fn a_run_is_written_in_json_with_camel_case_keys_and_read_back() {
        let run = BackupRun {
            copied_names: Some("Azula.d2s".to_owned()),
            error: Some("locked".to_owned()),
            git: Some(GitResult {
                status: GitStatus::Pushed,
                commit: Some("abc1234".to_owned()),
                message: None,
            }),
            ..empty_run(BackupTrigger::GameStop)
        };
        let json = serde_json::to_string(&run).expect("written");
        assert_eq!(
            json,
            concat!(
                r#"{"startedAt":1796859000000,"durationMillis":250,"trigger":"GAME_STOP","#,
                r#""sourceDir":"C:\\D2R\\saves","targetDir":"C:\\copies\\20261210","#,
                r#""createdFolder":false,"copiedFiles":0,"unchangedFiles":0,"copiedBytes":0,"#,
                r#""failedFiles":0,"copiedNames":"Azula.d2s","error":"locked","#,
                r#""git":{"status":"PUSHED","commit":"abc1234","message":null}}"#
            )
        );
        assert_eq!(serde_json::from_str::<BackupRun>(&json).expect("read"), run);
    }

    fn failure(file: &str) -> CopyFailure {
        CopyFailure {
            file: file.to_owned(),
            reason: "locked".to_owned(),
            temporary_left: None,
        }
    }

    #[test]
    fn a_report_counts_the_files_and_keeps_the_first_failure() {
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
                first_failure: Some(failure("A.d2s")),
                aborted: None,
                names_full: false,
            }
        );
    }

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

    #[test]
    fn the_length_of_the_names_is_counted_in_utf16_units() {
        let mut accents = CopyReport::default();
        accents.add_copied(&"é".repeat(NAMES_MAX - 1), 0);
        assert!(!accents.names.ends_with('…'));
        let mut emojis = CopyReport::default();
        emojis.add_copied(&"😀".repeat(NAMES_MAX / 2), 0);
        assert!(emojis.names.ends_with("😀\n…"));
    }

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

    #[test]
    fn the_safety_copies_and_the_temporary_files_are_left_out_whatever_their_case() {
        for file in [
            "Azula.d2s.bak",
            "SharedStashSoftCoreV2.d2i.BAK",
            "Archive\\MuleA.d2s.tmp",
            "Azula.d2s.Tmp",
        ] {
            assert!(is_left_out(Path::new(file)), "{file}");
        }
        // only the last extension counts; the other files of the game are kept
        for file in [
            "Azula.d2s",
            "SharedStashSoftCoreV2.d2i",
            "Azula.bak.d2s",
            "Azula.d2s.d2rtmp",
            "Archive\\bak",
            "Settings.json",
        ] {
            assert!(!is_left_out(Path::new(file)), "{file}");
        }
    }

    /// Commits through the port `git`.
    fn commit<G: CommitSaves>(git: &G, dir: &Path, trigger: BackupTrigger) -> GitResult {
        git.commit_and_push(dir, trigger, "{date}")
    }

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

    #[test]
    fn a_backup_that_cannot_start_has_an_english_text_for_the_logs() {
        let error = BackupError::NoBackupFolder;
        assert_eq!(error.to_string(), "no backup folder configured");
        assert!(std::error::Error::source(&error).is_none());
    }
}
