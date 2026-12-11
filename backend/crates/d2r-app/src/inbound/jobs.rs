//! The jobs the schedulers run on their own time, as the timer of `d2r-server` runs them.

use crate::time::timestamp::Timestamp;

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
