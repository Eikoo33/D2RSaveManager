//! The scheduled jobs of the facade: when each one runs next, and its run when it is due.

use crate::inbound::{Job, Jobs};
use crate::time::clock::Clock;
use crate::time::timestamp::Timestamp;

use super::{AppFacade, Ports};

impl<P: Ports> Jobs for AppFacade<P> {
    fn now(&self) -> Timestamp {
        self.clock.now()
    }

    fn next_at(&self, job: Job) -> Option<Timestamp> {
        match job {
            Job::Scan => self.scan_schedule.next_run(),
            Job::LiveScan => self.scan_schedule.next_live_check(),
            Job::DailyBackup => self.copy_schedule.next_daily_at(),
            Job::GameBackup => self.copy_schedule.next_game_check(),
        }
    }

    fn run_if_due(&self, job: Job) {
        match job {
            Job::Scan => self.scan_schedule.scan_if_due(),
            Job::LiveScan => self.scan_schedule.live_check_if_due(),
            Job::DailyBackup => self.copy_schedule.daily_if_due(),
            Job::GameBackup => self.copy_schedule.game_check_if_due(),
        }
    }
}
