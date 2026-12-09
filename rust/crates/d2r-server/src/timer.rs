//! The real timer of the schedulers of `d2r-app`, which only decide: a tokio task per job
//! sleeps until the job is due, then runs it on a blocking thread (a scan or a copy reads and
//! writes files for a while), like the pools of the Java `ThreadPoolTaskScheduler`.

use std::sync::Arc;
use std::time::Duration;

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
    /// Now, in milliseconds since 1970.
    fn now(&self) -> i64;

    /// When `job` is due next, in milliseconds since 1970; none if it is not scheduled.
    fn next_at(&self, job: Job) -> Option<i64>;

    /// Runs `job` if it is due, and schedules its next run.
    fn run_if_due(&self, job: Job);
}

/// Runs `job` of `jobs` each time it is due, forever (until its task is aborted). It never
/// sleeps longer than `longest_sleep`, so that a job scheduled again (new interval in the
/// settings) or a change of the clock is seen at most that late. A job that panics is
/// logged, and the timer goes on.
pub async fn repeat<J: Jobs>(jobs: Arc<J>, job: Job, longest_sleep: Duration) {
    let longest = i64::try_from(longest_sleep.as_millis()).unwrap_or(i64::MAX);
    loop {
        let wait = jobs
            .next_at(job)
            .map_or(longest, |at| (at - jobs.now()).clamp(0, longest));
        tokio::time::sleep(Duration::from_millis(wait as u64)).await;
        let runner = Arc::clone(&jobs);
        if let Err(error) = tokio::task::spawn_blocking(move || runner.run_if_due(job)).await {
            tracing::error!("The job {job:?} failed: {error}");
            // a job that panicked may still be due: it is not run again at once
            tokio::time::sleep(longest_sleep).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use super::{Job, Jobs, repeat};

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
        fn now(&self) -> i64 {
            self.now
        }

        fn next_at(&self, job: Job) -> Option<i64> {
            self.asked.lock().unwrap().push(job);
            self.due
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
}
