//! The stop signal of the executable: the console events that end the backend cleanly
//! (Ctrl+C, Ctrl+Break, the console closing, the session closing, the system shutting down).

use std::future::{Future, poll_fn};
use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::task::{Context, Poll};

use tokio::signal::windows::{self, CtrlBreak, CtrlC, CtrlClose, CtrlLogoff, CtrlShutdown};

/// A console event that stops the backend.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ConsoleEvent {
    /// Ctrl+C.
    CtrlC,
    /// Ctrl+Break.
    CtrlBreak,
    /// The console is closing.
    Close,
    /// The session is closing.
    Logoff,
    /// The system is shutting down.
    Shutdown,
}

impl ConsoleEvent {
    /// All the events.
    pub const ALL: [ConsoleEvent; 5] = [
        ConsoleEvent::CtrlC,
        ConsoleEvent::CtrlBreak,
        ConsoleEvent::Close,
        ConsoleEvent::Logoff,
        ConsoleEvent::Shutdown,
    ];

    /// Why the backend stops on this event.
    fn reason(self) -> &'static str {
        match self {
            ConsoleEvent::CtrlC => "Ctrl+C",
            ConsoleEvent::CtrlBreak => "Ctrl+Break",
            ConsoleEvent::Close => "the console is closing",
            ConsoleEvent::Logoff => "the session is closing",
            ConsoleEvent::Shutdown => "the system is shutting down",
        }
    }
}

/// The wait for an event: completes when it comes.
pub type Arrival = Pin<Box<dyn Future<Output = ()> + Send>>;

/// The source of the console events.
pub trait ConsoleEvents: Sync {
    /// Starts listening to `event`: the wait for its next arrival.
    fn listen(&self, event: ConsoleEvent) -> io::Result<Arrival>;
}

/// Completes on the first event of `console`, whose reason is logged. An event that cannot
/// be listened to (none is expected on Windows) completes it at once, like an error of
/// `tokio::signal::ctrl_c` did.
pub async fn until_stopped(console: &dyn ConsoleEvents) {
    let mut arrivals = Vec::new();
    for event in ConsoleEvent::ALL {
        match console.listen(event) {
            Ok(arrival) => arrivals.push((event, arrival)),
            Err(error) => {
                tracing::error!("Stopping: cannot listen to {event:?}: {error}");
                return;
            }
        }
    }
    let event = poll_fn(|cx| {
        arrivals
            .iter_mut()
            .find_map(|(event, arrival)| arrival.as_mut().poll(cx).is_ready().then_some(*event))
            .map_or(Poll::Pending, Poll::Ready)
    })
    .await;
    tracing::info!("Stopping: {}", event.reason());
}

/// The console of the process, through the handler of tokio (`SetConsoleCtrlHandler`).
pub struct WindowsConsole;

impl ConsoleEvents for WindowsConsole {
    fn listen(&self, event: ConsoleEvent) -> io::Result<Arrival> {
        match event {
            ConsoleEvent::CtrlC => {
                windows::ctrl_c().map(|signal| arrival(signal, CtrlC::poll_recv))
            }
            ConsoleEvent::CtrlBreak => {
                windows::ctrl_break().map(|signal| arrival(signal, CtrlBreak::poll_recv))
            }
            ConsoleEvent::Close => {
                windows::ctrl_close().map(|signal| arrival(signal, CtrlClose::poll_recv))
            }
            ConsoleEvent::Logoff => {
                windows::ctrl_logoff().map(|signal| arrival(signal, CtrlLogoff::poll_recv))
            }
            ConsoleEvent::Shutdown => {
                windows::ctrl_shutdown().map(|signal| arrival(signal, CtrlShutdown::poll_recv))
            }
        }
    }
}

/// The next arrival of `signal`, received by `receive`.
fn arrival<S: Send + 'static>(
    mut signal: S,
    receive: fn(&mut S, &mut Context<'_>) -> Poll<Option<()>>,
) -> Arrival {
    Box::pin(poll_fn(move |cx| receive(&mut signal, cx).map(drop)))
}

/// Completes on the first event of the console of the process: the shutdown of the
/// executable.
pub fn until_console_stops(_listening: SocketAddr) -> impl Future<Output = ()> + Send {
    until_stopped(&WindowsConsole)
}

#[cfg(test)]
mod tests {
    use std::future::{self, Future};
    use std::io;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};
    use std::time::Duration;

    use d2r_app::testing::log_capture::captured;
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{
        Arrival, ConsoleEvent, ConsoleEvents, WindowsConsole, until_console_stops, until_stopped,
    };

    /// A console where only `arrived` has come.
    struct Arrived(ConsoleEvent);

    impl ConsoleEvents for Arrived {
        fn listen(&self, event: ConsoleEvent) -> io::Result<Arrival> {
            Ok(if event == self.0 {
                Box::pin(future::ready(()))
            } else {
                Box::pin(future::pending())
            })
        }
    }

    /// Polls `future` once: its output if it is ready, with the events it logged.
    fn poll_once<F: Future>(future: F) -> (Poll<F::Output>, Vec<(Level, String)>) {
        captured(|| pin!(future).poll(&mut Context::from_waker(Waker::noop())))
    }

    #[tag(unit)]
    #[test]
    fn the_session_closing_stops_the_backend_and_says_why() {
        let (polled, logged) = poll_once(until_stopped(&Arrived(ConsoleEvent::Logoff)));
        assert_eq!(polled, Poll::Ready(()));
        assert_eq!(
            logged,
            [(Level::INFO, "Stopping: the session is closing".to_owned())]
        );
    }

    #[tag(unit)]
    #[test]
    fn each_event_stops_the_backend_with_its_reason() {
        let reasons = [
            (ConsoleEvent::CtrlC, "Ctrl+C"),
            (ConsoleEvent::CtrlBreak, "Ctrl+Break"),
            (ConsoleEvent::Close, "the console is closing"),
            (ConsoleEvent::Logoff, "the session is closing"),
            (ConsoleEvent::Shutdown, "the system is shutting down"),
        ];
        for (event, reason) in reasons {
            let (polled, logged) = poll_once(until_stopped(&Arrived(event)));
            assert_eq!(polled, Poll::Ready(()), "{event:?}");
            assert_eq!(logged, [(Level::INFO, format!("Stopping: {reason}"))]);
        }
    }

    /// A console where no event comes.
    struct Quiet;

    impl ConsoleEvents for Quiet {
        fn listen(&self, _: ConsoleEvent) -> io::Result<Arrival> {
            Ok(Box::pin(future::pending()))
        }
    }

    #[tag(unit)]
    #[test]
    fn the_backend_runs_while_no_event_comes() {
        let (polled, logged) = poll_once(until_stopped(&Quiet));
        assert_eq!(polled, Poll::Pending);
        assert_eq!(logged, []);
    }

    /// A console that cannot be listened to for the session closing.
    struct Deaf;

    impl ConsoleEvents for Deaf {
        fn listen(&self, event: ConsoleEvent) -> io::Result<Arrival> {
            if event == ConsoleEvent::Logoff {
                Err(io::Error::other("no handler"))
            } else {
                Ok(Box::pin(future::pending()))
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn an_event_that_cannot_be_listened_to_stops_the_backend_and_says_why() {
        // like the error of `tokio::signal::ctrl_c`, which completed the shutdown
        let (polled, logged) = poll_once(until_stopped(&Deaf));
        assert_eq!(polled, Poll::Ready(()));
        assert_eq!(
            logged,
            [(
                Level::ERROR,
                "Stopping: cannot listen to Logoff: no handler".to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[tokio::test]
    async fn the_console_of_the_process_is_listened_to_for_every_event() {
        for event in ConsoleEvent::ALL {
            let arrival = WindowsConsole.listen(event).unwrap();
            // no event is sent to the process of the tests
            assert_eq!(poll_once(arrival).0, Poll::Pending, "{event:?}");
        }
    }

    #[tag(unit)]
    #[tokio::test]
    async fn the_shutdown_waits_for_an_event_of_the_console() {
        let waiting = tokio::time::timeout(
            Duration::from_millis(50),
            until_console_stops("127.0.0.1:8080".parse().unwrap()),
        );
        assert!(waiting.await.is_err());
    }
}
