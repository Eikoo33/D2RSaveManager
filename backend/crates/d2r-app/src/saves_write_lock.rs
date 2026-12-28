//! One write of the saves at a time: the services that change the save files (the archiving,
//! the moves of items) share one [`SavesWriteLock`] and hold it during their writes, so that
//! two writes never cross (each would read a file before the other writes it, and an item
//! could be doubled or lost). A second write waits for the first one: writes are short. The
//! copy of the saves and the git commit also hold it while they read the saves, so that they
//! never see a move between its two replacements of files.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// The lock of the writes of the saves; its clones share the same lock.
#[derive(Clone, Debug, Default)]
pub struct SavesWriteLock(Arc<Mutex<()>>);

/// Held during a write: the next write starts once it is dropped.
#[must_use = "the lock is released as soon as the guard is dropped"]
#[derive(Debug)]
pub struct SavesWriteGuard<'a> {
    /// Held, never read: dropping it releases the lock.
    _held: MutexGuard<'a, ()>,
}

impl SavesWriteLock {
    /// Waits until no other write runs, then holds the lock until the guard is dropped. A
    /// poisoned lock (a write panicked) is taken all the same, as it guards no data.
    pub fn hold(&self) -> SavesWriteGuard<'_> {
        SavesWriteGuard {
            _held: self.0.lock().unwrap_or_else(PoisonError::into_inner),
        }
    }

    /// Whether a write holds the lock now, for the tests that check when a service holds it.
    #[cfg(test)]
    pub(crate) fn is_held(&self) -> bool {
        matches!(self.0.try_lock(), Err(std::sync::TryLockError::WouldBlock))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use d2r_test_tag::tag;

    use super::SavesWriteLock;

    /// How long a write that does not wait would take to start: past it, the second write is
    /// taken as waiting. A correct lock passes whatever the delay; only the detection of a
    /// broken one depends on it.
    const DURING_THE_FIRST: Duration = Duration::from_millis(200);

    #[tag(unit)]
    #[test]
    fn a_second_write_through_a_clone_waits_for_the_end_of_the_first() {
        let lock = SavesWriteLock::default();
        let shared = lock.clone();
        let (started, started_rx) = mpsc::channel();
        thread::scope(|scope| {
            let first = lock.hold();
            let second = scope.spawn(move || {
                let _second = shared.hold();
                started.send(()).expect("test waiting");
            });
            let during_the_first = started_rx.recv_timeout(DURING_THE_FIRST).is_ok();
            drop(first);
            let after_the_first = started_rx.recv_timeout(Duration::from_secs(10)).is_ok();
            second.join().expect("second write");
            assert!(
                !during_the_first,
                "the second write started during the first"
            );
            assert!(after_the_first, "the second write never started");
        });
    }

    #[tag(unit)]
    #[test]
    fn the_lock_is_seen_held_through_its_clones_only_while_a_guard_lives() {
        let lock = SavesWriteLock::default();
        let shared = lock.clone();
        assert!(!lock.is_held());
        let guard = shared.hold();
        assert!(lock.is_held());
        drop(guard);
        assert!(!lock.is_held());
    }

    #[tag(unit)]
    #[test]
    fn a_write_that_panicked_does_not_block_the_next_ones() {
        let lock = SavesWriteLock::default();
        let panicked = thread::scope(|scope| {
            scope
                .spawn(|| {
                    let _first = lock.hold();
                    panic!("write failed");
                })
                .join()
        });
        assert!(panicked.is_err());
        let (started, started_rx) = mpsc::channel();
        thread::scope(|scope| {
            scope.spawn(|| {
                let _next = lock.hold();
                started.send(()).expect("test waiting");
            });
            assert!(started_rx.recv_timeout(Duration::from_secs(10)).is_ok());
        });
    }
}
