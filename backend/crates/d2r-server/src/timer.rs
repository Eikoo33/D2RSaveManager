//! The real timer of the schedulers of `d2r-app`, which only decide: a tokio task per job
//! sleeps until the job is due, then runs it on a blocking thread (a scan or a copy reads and
//! writes files for a while), like the pools of the Java `ThreadPoolTaskScheduler`.

use std::fmt::Display;
use std::sync::Arc;
use std::time::Duration;

use d2r_app::backup::BackupTrigger;
use d2r_app::scan::library::ScanTrigger;
use d2r_app::time::timestamp::Timestamp;

/// A job the schedulers run on their own time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Job {
    /// The periodic scan.
    Scan,
    /// The check of the saves while the game runs.
    LiveScan,
    /// The daily copy.
    DailyBackup,
    /// The check of the game for its copies.
    GameBackup,
}

impl Job {
    /// All the jobs.
    pub const ALL: [Job; 4] = [Job::Scan, Job::LiveScan, Job::DailyBackup, Job::GameBackup];
}

/// The jobs, as the timer runs them.
pub trait Jobs: Send + Sync + 'static {
    /// Now.
    fn now(&self) -> Timestamp;

    /// When `job` is due next; none if it is not scheduled.
    fn next_at(&self, job: Job) -> Option<Timestamp>;

    /// Runs `job` if it is due, and schedules its next run.
    fn run_if_due(&self, job: Job);
}

/// Runs `job` of `jobs` each time it is due, forever (until its task is aborted). It never
/// sleeps longer than `longest_sleep`, so that a job scheduled again (new interval in the
/// settings) or a change of the clock is seen at most that late. A job that panics is
/// logged, and the timer goes on.
pub async fn repeat<J: Jobs>(jobs: Arc<J>, job: Job, longest_sleep: Duration) {
    loop {
        let wait = jobs.next_at(job).map_or(longest_sleep, |at| {
            at.saturating_duration_since(jobs.now()).min(longest_sleep)
        });
        tokio::time::sleep(wait).await;
        let runner = Arc::clone(&jobs);
        if let Err(error) = tokio::task::spawn_blocking(move || runner.run_if_due(job)).await {
            log_failure(job, &error);
            // a job that panicked may still be due: it is not run again at once
            tokio::time::sleep(longest_sleep).await;
        }
    }
}

/// Logs the failure of `job` (it panicked, with `error`) like the Java logged the failure of
/// its task.
fn log_failure(job: Job, error: &dyn Display) {
    match job {
        Job::Scan => scan_failed(ScanTrigger::Scheduled, error),
        Job::LiveScan => tracing::warn!("Live scan failed: {error}"),
        Job::DailyBackup => backup_failed(BackupTrigger::Daily, error),
        Job::GameBackup => tracing::warn!("Check of the game for the backups failed: {error}"),
    }
}

/// Logs the failure of the scan of `trigger`.
fn scan_failed(trigger: ScanTrigger, error: &dyn Display) {
    tracing::error!("Scan {} failed: {error}", trigger.name());
}

/// Logs the failure of the copy of `trigger`.
fn backup_failed(trigger: BackupTrigger, error: &dyn Display) {
    tracing::error!("Backup of the saves failed ({}): {error}", trigger.name());
}

/// What logs the failure of a start: given the error of its panic.
pub type StartFailure = fn(&dyn Display);

/// Runs `start` on a blocking thread; if it panics, `failed` logs it.
pub async fn run_start(start: impl FnOnce() + Send + 'static, failed: StartFailure) {
    if let Err(error) = tokio::task::spawn_blocking(start).await {
        failed(&error);
    }
}

/// Logs the failure of the scan at startup.
pub fn startup_scan_failed(error: &dyn Display) {
    scan_failed(ScanTrigger::Startup, error);
}

/// Logs the failure of the copy at startup.
pub fn startup_backup_failed(error: &dyn Display) {
    backup_failed(BackupTrigger::Startup, error);
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use d2r_app::testing::log_capture::captured;
    use d2r_app::time::timestamp::Timestamp;
    use tracing::Level;

    use super::{
        Job, Jobs, log_failure, repeat, run_start, startup_backup_failed, startup_scan_failed,
    };

    /// Jobs on a clock stopped at `now`; the scan is due from `due`, the other jobs never;
    /// the first run of the scan panics if `panic_first`.
    struct FakeJobs {
        now: i64,
        due: Option<i64>,
        panic_first: bool,
        runs: AtomicUsize,
        asked: Mutex<Vec<Job>>,
    }

    impl FakeJobs {
        fn new(due: Option<i64>, panic_first: bool) -> Arc<Self> {
            Self::at(0, due, panic_first)
        }

        fn at(now: i64, due: Option<i64>, panic_first: bool) -> Arc<Self> {
            Arc::new(FakeJobs {
                now,
                due,
                panic_first,
                runs: AtomicUsize::new(0),
                asked: Mutex::default(),
            })
        }

        fn runs(&self) -> usize {
            self.runs.load(Ordering::SeqCst)
        }
    }

    impl Jobs for FakeJobs {
        fn now(&self) -> Timestamp {
            Timestamp::from_millis(self.now)
        }

        fn next_at(&self, job: Job) -> Option<Timestamp> {
            self.asked.lock().unwrap().push(job);
            self.due.map(Timestamp::from_millis)
        }

        fn run_if_due(&self, job: Job) {
            let run = self.runs.fetch_add(1, Ordering::SeqCst);
            assert_eq!(job, Job::Scan);
            if self.panic_first && run == 0 {
                panic!("first run");
            }
        }
    }

    /// Waits (at most 5 seconds) until `condition` holds.
    async fn wait_for(condition: impl Fn() -> bool) {
        let mut tries = 0;
        while !condition() {
            assert!(tries < 1000, "condition not met in time");
            tries += 1;
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    #[tokio::test]
    async fn a_job_runs_once_its_time_has_come() {
        let jobs = FakeJobs::new(Some(200), false);
        let timer = tokio::spawn(repeat(jobs.clone(), Job::Scan, Duration::from_secs(1)));

        tokio::time::sleep(Duration::from_millis(50)).await;
        assert_eq!(jobs.runs(), 0);
        wait_for(|| jobs.runs() >= 1).await;
        timer.abort();

        assert_eq!(jobs.asked.lock().unwrap()[0], Job::Scan);
    }

    #[tokio::test]
    async fn the_wait_is_counted_from_now() {
        // due now, late in the history of the clock: the job runs at once, not after the
        // longest sleep
        let now = 1_800_000_000_000;
        let jobs = FakeJobs::at(now, Some(now), false);
        let timer = tokio::spawn(repeat(jobs.clone(), Job::Scan, Duration::from_secs(60)));

        wait_for(|| jobs.runs() >= 1).await;
        timer.abort();
    }

    #[tokio::test]
    async fn a_job_not_scheduled_is_asked_again_after_the_longest_sleep() {
        let jobs = FakeJobs::new(None, false);
        let timer = tokio::spawn(repeat(jobs.clone(), Job::Scan, Duration::from_millis(20)));

        wait_for(|| jobs.asked.lock().unwrap().len() >= 3).await;
        timer.abort();
    }

    #[tokio::test]
    async fn a_job_that_panics_does_not_stop_the_timer() {
        let jobs = FakeJobs::new(Some(0), true);
        let timer = tokio::spawn(repeat(jobs.clone(), Job::Scan, Duration::from_millis(20)));

        wait_for(|| jobs.runs() >= 2).await;
        timer.abort();
    }

    #[test]
    fn the_failure_of_a_job_is_logged_like_the_java() {
        let logged = |job| captured(|| log_failure(job, &"first run")).1;

        assert_eq!(
            logged(Job::Scan),
            [(Level::ERROR, "Scan SCHEDULED failed: first run".to_owned())]
        );
        assert_eq!(
            logged(Job::LiveScan),
            [(Level::WARN, "Live scan failed: first run".to_owned())]
        );
        assert_eq!(
            logged(Job::DailyBackup),
            [(
                Level::ERROR,
                "Backup of the saves failed (DAILY): first run".to_owned()
            )]
        );
        assert_eq!(
            logged(Job::GameBackup),
            [(
                Level::WARN,
                "Check of the game for the backups failed: first run".to_owned()
            )]
        );
    }

    #[test]
    fn the_failure_of_a_start_is_logged_like_the_java() {
        assert_eq!(
            captured(|| startup_scan_failed(&"boom")).1,
            [(Level::ERROR, "Scan STARTUP failed: boom".to_owned())]
        );
        assert_eq!(
            captured(|| startup_backup_failed(&"boom")).1,
            [(
                Level::ERROR,
                "Backup of the saves failed (STARTUP): boom".to_owned()
            )]
        );
    }

    /// Runs `start` to its end through `run_start`, the failures logged as the scan's; the
    /// events logged.
    fn start_logs(start: fn()) -> Vec<(Level, String)> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        captured(|| runtime.block_on(run_start(start, startup_scan_failed))).1
    }

    #[test]
    fn a_start_that_panics_is_logged_with_its_panic() {
        let logged = start_logs(|| panic!("boom"));
        assert_eq!(logged.len(), 1, "{logged:?}");
        assert_eq!(logged[0].0, Level::ERROR);
        assert!(
            logged[0].1.starts_with("Scan STARTUP failed: "),
            "{logged:?}"
        );
        assert!(logged[0].1.contains("boom"), "{logged:?}");
    }

    #[test]
    fn a_start_that_ends_logs_nothing() {
        assert_eq!(start_logs(|| ()), []);
    }
}
