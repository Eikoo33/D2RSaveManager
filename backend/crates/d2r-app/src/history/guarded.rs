//! What the histories share: their content read once from the store, then kept in memory
//! behind a lock that survives a thread that panicked while holding it.

use std::sync::{Mutex, MutexGuard, PoisonError};

/// The content `D` of a history, shared between the threads that record and read it.
pub(crate) struct Guarded<D>(Mutex<D>);

impl<D: Default> Guarded<D> {
    /// The content `loaded` from the store of the history of the `name` ("scans", "backups"):
    /// an absent history starts empty, an unreadable one is logged and starts empty.
    pub(crate) fn loaded(loaded: Result<Option<D>, String>, name: &str) -> Self {
        Guarded(Mutex::new(content(loaded, name)))
    }

    /// Replaces the content by the one `loaded` from the store again, as
    /// [`Guarded::loaded`] reads it.
    pub(crate) fn reload(&self, loaded: Result<Option<D>, String>, name: &str) {
        *self.lock() = content(loaded, name);
    }

    /// The content, locked; a thread that panicked while holding it left it whole, as a
    /// record is only added once complete.
    pub(crate) fn lock(&self) -> MutexGuard<'_, D> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The content `loaded` from the store of the history of the `name`: empty when absent, or
/// when unreadable, which is logged.
fn content<D: Default>(loaded: Result<Option<D>, String>, name: &str) -> D {
    let data = loaded.unwrap_or_else(|reason| {
        tracing::warn!("The history of the {name} cannot be read, it starts empty: {reason}");
        None
    });
    data.unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use d2r_test_tag::tag;
    use tracing::Level;

    use super::Guarded;
    use crate::testing::log_capture::captured;

    #[tag(unit)]
    #[test]
    fn the_content_read_is_kept_and_can_be_changed() {
        let (history, logs) = captured(|| Guarded::loaded(Ok(Some(vec![1, 2])), "scans"));
        history.lock().push(3);
        assert_eq!((&*history.lock(), logs), (&vec![1_u32, 2, 3], Vec::new()));
    }

    #[tag(unit)]
    #[test]
    fn an_absent_content_starts_empty_without_log() {
        let (history, logs) = captured(|| Guarded::<Vec<u32>>::loaded(Ok(None), "scans"));
        assert_eq!((&*history.lock(), logs), (&Vec::<u32>::new(), Vec::new()));
    }

    #[tag(unit)]
    #[test]
    fn an_unreadable_content_is_logged_under_its_name_and_starts_empty() {
        let (history, logs) =
            captured(|| Guarded::<Vec<u32>>::loaded(Err("invalid JSON".to_owned()), "backups"));
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "The history of the backups cannot be read, it starts empty: invalid JSON"
                    .to_owned()
            )]
        );
        assert_eq!(*history.lock(), Vec::<u32>::new());
    }

    #[tag(unit)]
    #[test]
    fn a_content_read_again_replaces_the_one_in_memory() {
        let history = Guarded::loaded(Ok(Some(vec![1_u32])), "scans");
        history.reload(Ok(Some(vec![7, 8])), "scans");
        assert_eq!(*history.lock(), [7, 8]);
        history.reload(Ok(None), "scans");
        assert_eq!(*history.lock(), Vec::<u32>::new());
        let (_, logs) = captured(|| history.reload(Err("invalid JSON".to_owned()), "backups"));
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "The history of the backups cannot be read, it starts empty: invalid JSON"
                    .to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_content_stays_readable_after_a_thread_panicked_while_holding_it() {
        let history = Guarded::loaded(Ok(Some(vec![1])), "scans");
        let panicked = catch_unwind(AssertUnwindSafe(|| {
            let mut content = history.lock();
            content.push(2);
            panic!("while holding the lock");
        }));
        assert!(panicked.is_err());
        assert_eq!(*history.lock(), [1_u32, 2]);
    }
}
