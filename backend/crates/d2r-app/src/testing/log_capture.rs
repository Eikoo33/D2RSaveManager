//! Hand-written `tracing` subscriber for the tests: records the level, the target and the
//! message of each event logged by a closure on the current thread.

use std::fmt::Debug;
use std::sync::{Arc, LazyLock, Mutex};

use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::subscriber::NoSubscriber;
use tracing::{Dispatch, Event, Level, Metadata, Subscriber};

/// Level and message of a logged event.
pub type Logged = (Level, String);

/// Level, target (the module that logged it) and message of a logged event.
pub type Targeted = (Level, &'static str, String);

/// Subscriber that keeps every event.
struct Capture {
    events: Arc<Mutex<Vec<Targeted>>>,
}

impl Subscriber for Capture {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut message = Message(String::new());
        event.record(&mut message);
        self.events.lock().expect("events").push((
            *event.metadata().level(),
            event.metadata().target(),
            message.0,
        ));
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

/// Text of the fields of an event: its message only, as the scan logs no other field.
struct Message(String);

impl Visit for Message {
    fn record_debug(&mut self, _: &Field, value: &dyn Debug) {
        self.0 = format!("{value:?}");
    }
}

/// A dispatcher alive for the whole run of the tests. With a single live dispatcher,
/// `tracing` computes the interest of a callsite first reached by a thread from the dispatcher
/// of that thread alone: reached by a test without capture while another test captures, the
/// callsite would be disabled for good, and the event lost by the capture.
static SECOND_DISPATCHER: LazyLock<Dispatch> =
    LazyLock::new(|| Dispatch::new(NoSubscriber::default()));

/// Runs `action` and returns its result with the events it logged, in order.
pub fn captured<T>(action: impl FnOnce() -> T) -> (T, Vec<Logged>) {
    let (result, events) = captured_with_targets(action);
    let events = events
        .into_iter()
        .map(|(level, _, message)| (level, message))
        .collect();
    (result, events)
}

/// Runs `action` and returns its result with the events it logged, in order, each with its
/// target.
pub fn captured_with_targets<T>(action: impl FnOnce() -> T) -> (T, Vec<Targeted>) {
    LazyLock::force(&SECOND_DISPATCHER);
    let events = Arc::new(Mutex::new(Vec::new()));
    let capture = Capture {
        events: Arc::clone(&events),
    };
    let result = tracing::subscriber::with_default(capture, action);
    let events = events.lock().expect("events").clone();
    (result, events)
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{captured, captured_with_targets};

    #[tag(unit)]
    #[test]
    fn the_events_are_captured_in_order_and_the_spans_ignored() {
        let ((), events) = captured(|| {
            let span = tracing::info_span!("scan", folder = tracing::field::Empty);
            span.record("folder", "Mules");
            span.follows_from(&tracing::info_span!("previous"));
            span.in_scope(|| tracing::warn!("first {}", 1));
            tracing::debug!("second");
        });
        assert_eq!(
            events,
            [
                (Level::WARN, "first 1".to_owned()),
                (Level::DEBUG, "second".to_owned())
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn each_event_is_captured_with_its_target() {
        let ((), events) = captured_with_targets(|| tracing::info!("found"));
        assert_eq!(
            events,
            [(
                Level::INFO,
                "d2r_app::testing::log_capture::tests",
                "found".to_owned()
            )]
        );
    }
}
