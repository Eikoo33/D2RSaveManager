//! A service shared between several others: the ports of `d2r-app` are taken by value, and
//! the orphan rule forbids implementing them on `Arc` here, hence this newtype.

use std::path::Path;
use std::sync::Arc;

use d2r_app::archive::Invalidate;
use d2r_app::backup::backup_scheduler::Backups;
use d2r_app::backup::game_process::GameProbe;
use d2r_app::backup::git_sync::GitResult;
use d2r_app::backup::{BackupError, BackupRun, BackupTrigger, CommitSaves};

/// The service `T`, shared.
pub struct Shared<T: ?Sized>(pub Arc<T>);

impl<T: GameProbe + ?Sized> GameProbe for Shared<T> {
    fn is_running(&self) -> bool {
        self.0.is_running()
    }
}

impl<T: CommitSaves + ?Sized> CommitSaves for Shared<T> {
    fn commit_and_push(&self, dir: &Path, trigger: BackupTrigger, template: &str) -> GitResult {
        self.0.commit_and_push(dir, trigger, template)
    }
}

impl<T: Backups + ?Sized> Backups for Shared<T> {
    fn run(&self, trigger: BackupTrigger) -> Result<BackupRun, BackupError> {
        self.0.run(trigger)
    }
}

impl<T: Invalidate + ?Sized> Invalidate for Shared<T> {
    fn invalidate(&self) {
        self.0.invalidate();
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};

    use d2r_app::archive::Invalidate;
    use d2r_app::backup::backup_scheduler::Backups;
    use d2r_app::backup::game_process::GameProbe;
    use d2r_app::backup::git_sync::{GitResult, GitStatus};
    use d2r_app::backup::{BackupError, BackupRun, BackupTrigger, CommitSaves};

    use super::Shared;

    struct Running;

    impl GameProbe for Running {
        fn is_running(&self) -> bool {
            true
        }
    }

    /// Records the commits asked, and refuses the copies.
    #[derive(Default)]
    struct Recorder {
        commits: Mutex<Vec<(PathBuf, BackupTrigger, String)>>,
    }

    impl CommitSaves for Recorder {
        fn commit_and_push(&self, dir: &Path, trigger: BackupTrigger, template: &str) -> GitResult {
            self.commits
                .lock()
                .unwrap()
                .push((dir.to_path_buf(), trigger, template.to_owned()));
            GitResult {
                status: GitStatus::Pushed,
                commit: Some("abc1234".to_owned()),
                message: None,
            }
        }
    }

    impl Backups for Recorder {
        fn run(&self, _trigger: BackupTrigger) -> Result<BackupRun, BackupError> {
            Err(BackupError::NoBackupFolder)
        }
    }

    #[test]
    fn a_shared_probe_answers_like_the_probe() {
        let probe: Arc<dyn GameProbe + Send + Sync> = Arc::new(Running);
        assert!(Shared(probe).is_running());
    }

    #[test]
    fn a_shared_git_commits_through_the_git() {
        let git = Arc::new(Recorder::default());
        let result = Shared(Arc::clone(&git)).commit_and_push(
            Path::new("C:/saves"),
            BackupTrigger::Daily,
            "{date}",
        );
        assert_eq!(result.commit.as_deref(), Some("abc1234"));
        assert_eq!(
            *git.commits.lock().unwrap(),
            [(
                PathBuf::from("C:/saves"),
                BackupTrigger::Daily,
                "{date}".to_owned()
            )]
        );
    }

    #[test]
    fn shared_copies_answer_like_the_copies() {
        let copies = Shared(Arc::new(Recorder::default()));
        assert_eq!(
            copies.run(BackupTrigger::Manual),
            Err(BackupError::NoBackupFolder)
        );
    }

    /// Counts the invalidations.
    #[derive(Default)]
    struct Snapshots(std::sync::atomic::AtomicUsize);

    impl Invalidate for Snapshots {
        fn invalidate(&self) {
            self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
    }

    #[test]
    fn a_shared_library_is_invalidated_through_the_share() {
        let library = Arc::new(Snapshots::default());
        Shared(Arc::clone(&library)).invalidate();
        assert_eq!(library.0.load(std::sync::atomic::Ordering::SeqCst), 1);
    }
}
