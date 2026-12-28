//! The bounded wait of the tests: a signal that never comes fails the test, it never hangs it.

use std::sync::mpsc::Receiver;
use std::time::Duration;

use super::save_store::WAIT;

/// What `receiver` receives within [`WAIT`]; panics with a message that names `awaited`
/// otherwise.
#[track_caller]
pub fn received<T>(receiver: &Receiver<T>, awaited: &str) -> T {
    received_within(WAIT, receiver, awaited)
}

/// [`received`], with the limit `limit`.
#[track_caller]
fn received_within<T>(limit: Duration, receiver: &Receiver<T>, awaited: &str) -> T {
    match receiver.recv_timeout(limit) {
        Ok(signal) => signal,
        Err(_) => panic!("nothing received within {limit:?}: {awaited}"),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::time::Duration;

    use d2r_test_tag::tag;

    use super::{received, received_within};

    #[tag(unit)]
    #[test]
    fn a_signal_already_sent_is_received() {
        let (sender, receiver) = mpsc::channel();
        sender.send(7).expect("test waiting");
        assert_eq!(received(&receiver, "the number"), 7);
    }

    #[tag(unit)]
    #[test]
    #[should_panic(expected = "nothing received within 20ms: the start of the copy")]
    fn a_signal_that_never_comes_fails_with_what_was_awaited() {
        // the sender lives until the end: the receiver is not told that nothing will come
        let (_sender, receiver) = mpsc::channel::<i32>();
        received_within(
            Duration::from_millis(20),
            &receiver,
            "the start of the copy",
        );
    }
}
