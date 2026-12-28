//! Whether Diablo II: Resurrected is running: the archiving
//! refuses to move files the game could write, and the schedulers scan and copy the saves
//! while it runs. The `GameProbe` port looks for the process; its adapter lives in
//! `d2r-infra`.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use crate::time::clock::Clock;
use crate::time::timestamp::Timestamp;

/// How long an answer of the probe is reused.
const CACHE: Duration = Duration::from_secs(3);

/// Port to the processes of the system.
pub trait GameProbe {
    /// Whether the game is running.
    fn is_running(&self) -> bool;
}

/// A probe shared between several services answers like the probe.
impl<T: GameProbe + ?Sized> GameProbe for Arc<T> {
    fn is_running(&self) -> bool {
        (**self).is_running()
    }
}

/// The game probe `probe`, whose answer is reused for 3 seconds, by the clock `clock`.
pub struct GameProcess<P, C> {
    probe: P,
    clock: C,
    /// Time of the last probe and its answer, none before the first one.
    checked: Mutex<Option<(Timestamp, bool)>>,
}

impl<P: GameProbe, C: Clock> GameProcess<P, C> {
    /// The game looked for by `probe`, at most once every 3 seconds.
    pub fn new(probe: P, clock: C) -> Self {
        GameProcess {
            probe,
            clock,
            checked: Mutex::new(None),
        }
    }
}

impl<P: GameProbe, C: Clock> GameProbe for GameProcess<P, C> {
    /// The answer of the probe, asked again if the last one is 3 seconds old or more.
    fn is_running(&self) -> bool {
        let mut checked = self.checked.lock().unwrap_or_else(PoisonError::into_inner);
        let now = self.clock.now();
        if let Some((at, running)) = *checked
            && now.saturating_duration_since(at) < CACHE
        {
            return running;
        }
        let running = self.probe.is_running();
        // the answer is dated at the end of the probe
        *checked = Some((self.clock.now(), running));
        running
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    use d2r_test_tag::tag;

    use super::{GameProbe, GameProcess};
    use crate::testing::clock::FakeClock;

    /// Probe whose answer is set by the test, and which counts the times it is asked.
    #[derive(Default)]
    struct FakeProbe {
        running: AtomicBool,
        asked: AtomicUsize,
    }

    impl GameProbe for &FakeProbe {
        fn is_running(&self) -> bool {
            self.asked.fetch_add(1, Ordering::SeqCst);
            self.running.load(Ordering::SeqCst)
        }
    }

    #[tag(unit)]
    #[test]
    fn the_answer_of_the_probe_is_reused_for_3_seconds() {
        let probe = FakeProbe::default();
        probe.running.store(true, Ordering::SeqCst);
        // the clock does not move by itself: the test sets each reading
        let clock = FakeClock::new(10_000, 0);
        let game = GameProcess::new(&probe, clock.clone());
        assert!(game.is_running());
        // the game is closed, but the previous answer still holds
        probe.running.store(false, Ordering::SeqCst);
        clock.set(12_999);
        assert!(game.is_running());
        assert_eq!(probe.asked.load(Ordering::SeqCst), 1);
        clock.set(13_000);
        assert!(!game.is_running());
        assert_eq!(probe.asked.load(Ordering::SeqCst), 2);
    }

    #[tag(unit)]
    #[test]
    fn the_answer_is_dated_at_the_end_of_the_probe() {
        let probe = FakeProbe::default();
        // each reading of the clock is 500 ms after the previous one: the probe ends at 10.5 s
        let clock = FakeClock::new(10_000, 500);
        let game = GameProcess::new(&probe, clock.clone());
        assert!(!game.is_running());
        clock.set(13_000);
        probe.running.store(true, Ordering::SeqCst);
        assert!(!game.is_running());
        // 13.5 s: 3 s after the end of the first probe
        assert!(game.is_running());
        assert_eq!(probe.asked.load(Ordering::SeqCst), 2);
    }

    /// Probe with a fixed answer.
    struct Answer(bool);

    impl GameProbe for Answer {
        fn is_running(&self) -> bool {
            self.0
        }
    }

    #[tag(unit)]
    #[test]
    fn a_shared_probe_answers_like_the_probe() {
        for running in [true, false] {
            let probe: Arc<dyn GameProbe + Send + Sync> = Arc::new(Answer(running));
            let game = GameProcess::new(probe, FakeClock::new(10_000, 0));
            assert_eq!(game.is_running(), running);
        }
    }
}
