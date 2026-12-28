//! The backend of the overlay, asked again and again for the settings: the overlay follows its
//! shortcut, its place and how many cards can be open. It stops once the backend no longer
//! answers.

use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::thread;
use std::time::{Duration, Instant};

use crate::overlay::Event;
use crate::settings_answer;

/// The requests in a row without an answer after which the backend is lost.
const LIMIT: u32 = 3;

/// Asks for a reading of the settings without waiting for the next one.
pub(crate) struct ReadNow(SyncSender<()>);

impl ReadNow {
    /// With the readings asked, for [`watch`].
    pub(crate) fn new() -> (ReadNow, Receiver<()>) {
        // one is enough: it starts after all those who asked for it
        let (ask, asked) = mpsc::sync_channel(1);
        (ReadNow(ask), asked)
    }

    /// Asks for a reading, unless one already asked has not started yet.
    pub(crate) fn ask(&self) {
        // refused when one waits already
        let _ = self.0.try_send(());
    }
}

/// Watches the backend whose interface is at `interface_url` (`http://127.0.0.1:8080/`), on a
/// thread of its own: gives [`Event::ShortcutChosen`] and [`Event::PlaceChosen`] to `send` at each
/// answer that holds the settings, [`Event::CardLimit`] each time they hold another limit, then
/// [`Event::BackendLost`] once it no longer answers. A reading asked by [`ReadNow`] goes at once.
/// The thread ends with the process, or once its [`ReadNow`] is dropped.
pub(crate) fn watch(
    interface_url: &str,
    pace: Pace,
    asked: Receiver<()>,
    send: impl Fn(Event) + Send + 'static,
) {
    let authority = interface_url
        .trim_start_matches("http://")
        .trim_end_matches('/')
        .to_owned();
    thread::spawn(move || {
        until_lost(&authority, pace, &asked, &send);
    });
}

/// The times of the requests.
#[derive(Clone, Copy)]
pub(crate) struct Pace {
    /// The wait before each request after the first one, which goes at once.
    pub(crate) pause: Duration,
    /// The longest wait for an answer.
    pub(crate) patience: Duration,
}

/// The times of the overlay. An overlay started before its backend leaves it at least 15 s.
pub(crate) const PACE: Pace = Pace {
    pause: Duration::from_secs(5),
    patience: Duration::from_secs(5),
};

/// Asks the backend at `authority` at this `pace`, until it no longer answers. Each shortcut and
/// each place read and each new limit of the cards are given to `send`. A first request goes
/// without any pause, so that the overlay has its shortcut at once: its failure does not count,
/// the backend may not be ready yet.
///
/// A reading `asked` goes without a pause too, between two of the others, which keep their times.
/// Its failure does not count: the requests of the pace alone say that the backend is lost. Ends
/// without a word once nobody can ask any more.
fn until_lost(authority: &str, pace: Pace, asked: &Receiver<()>, send: &dyn Fn(Event)) {
    let mut known = None;
    let mut ask = || {
        let settings = settings_answer::read(&answer(authority, pace.patience)?);
        if let Some(shortcut) = settings.shortcut {
            send(Event::ShortcutChosen(shortcut));
        }
        if let Some(place) = settings.place {
            send(Event::PlaceChosen(place));
        }
        let limit = settings.card_limit;
        if let Some(changed) = limit.filter(|limit| known.replace(*limit) != Some(*limit)) {
            send(Event::CardLimit(changed));
        }
        io::Result::Ok(())
    };
    let _ = ask();
    let mut failures = 0;
    let mut next = Instant::now() + pace.pause;
    loop {
        let pause = next.saturating_duration_since(Instant::now());
        if asked.recv_timeout(pause) == Err(RecvTimeoutError::Disconnected) {
            return;
        }
        let in_time = Instant::now() >= next;
        let answered = ask();
        if in_time {
            next = Instant::now() + pace.pause;
        }
        match answered {
            Ok(()) => failures = 0,
            Err(error) if in_time => {
                failures += 1;
                if failures == LIMIT {
                    tracing::info!("The backend no longer answers, the overlay stops: {error}");
                    send(Event::BackendLost);
                    return;
                }
            }
            Err(_) => {}
        }
    }
}

/// The most bytes read of an answer, far more than the settings take.
const LONGEST_ANSWER: u64 = 65_536;

/// The answer of the backend at `authority`, whatever it says: its first byte is enough, even if
/// the rest does not come. The route never waits for a scan, unlike `/api/status`.
fn answer(authority: &str, patience: Duration) -> io::Result<Vec<u8>> {
    // no longest wait here: Windows refuses by itself, in about 2 s, a port nobody listens on
    let mut stream = TcpStream::connect(authority)?;
    stream.set_read_timeout(Some(patience))?;
    let request =
        format!("GET /api/settings HTTP/1.1\r\nHost: {authority}\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes())?;
    let mut answer = vec![0];
    stream.read_exact(&mut answer)?;
    let _ = stream.take(LONGEST_ANSWER).read_to_end(&mut answer);
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, ErrorKind, Write};
    use std::net::{SocketAddr, TcpListener, TcpStream};
    use std::num::NonZeroUsize;
    use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
    use std::thread;
    use std::time::{Duration, Instant};

    use d2r_app::settings::overlay_place::OverlayPlace;
    use d2r_app::settings::overlay_shortcut::OverlayShortcut;
    use d2r_app::testing::bounded_wait::received as awaited;
    use d2r_app::testing::log_capture::{Logged, captured};
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{Pace, ReadNow, answer, until_lost, watch};
    use crate::overlay::Event;

    /// What the fake backend does with a request.
    #[derive(Clone, Copy)]
    enum Reply {
        Answer(&'static str),
        /// Closes the connection without a word.
        Nothing,
        /// Answers one second later.
        Late,
    }

    /// Without any pause, and with more patience than a request ever needs.
    const QUICK: Pace = Pace {
        pause: Duration::ZERO,
        patience: Duration::from_secs(10),
    };

    const OK: Reply = Reply::Answer("HTTP/1.1 200 OK\r\n\r\n");
    const CTRL_SPACE: Reply =
        Reply::Answer("HTTP/1.1 200 OK\r\n\r\n{\"overlayShortcut\":\"Ctrl+Space\"}");
    const ALT_F5: Reply = Reply::Answer("HTTP/1.1 200 OK\r\n\r\n{\"overlayShortcut\":\"Alt+F5\"}");

    /// A backend on a free port, which gives `replies` in their order, then nothing more to any
    /// request. With its address and the lines of each request received.
    fn fake(replies: &'static [Reply]) -> (SocketAddr, Receiver<Vec<String>>) {
        fake_that(replies, |_| {})
    }

    /// The same, that calls `before` with the rank of each request before it replies.
    fn fake_that(
        replies: &'static [Reply],
        before: impl Fn(usize) + Send + 'static,
    ) -> (SocketAddr, Receiver<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let (received, requests) = mpsc::channel();
        thread::spawn(move || {
            let replies = replies.iter().chain(std::iter::repeat(&Reply::Nothing));
            for (rank, (stream, reply)) in listener.incoming().zip(replies).enumerate() {
                let mut stream: TcpStream = stream.unwrap();
                let lines = BufReader::new(&stream).lines().map(Result::unwrap);
                let request = lines.take_while(|line| !line.is_empty()).collect();
                let _ = received.send(request);
                before(rank);
                match reply {
                    Reply::Answer(text) => stream.write_all(text.as_bytes()).unwrap(),
                    Reply::Nothing => {}
                    // the next requests do not wait for this one
                    Reply::Late => drop(thread::spawn(move || {
                        thread::sleep(Duration::from_secs(1));
                        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\n\r\n");
                    })),
                }
            }
        });
        (address, requests)
    }

    /// What is logged until the backend at `address` is lost. A backend never lost fails the test,
    /// it does not hang it.
    fn logs_until_lost(address: SocketAddr, pace: Pace) -> Vec<Logged> {
        let (_read_now, asked) = ReadNow::new();
        logs_while_asked(address, pace, asked)
    }

    /// The same, with the readings `asked`.
    fn logs_while_asked(address: SocketAddr, pace: Pace, asked: Receiver<()>) -> Vec<Logged> {
        let (lost, logs) = mpsc::channel();
        thread::spawn(move || {
            let ((), logs) = captured(|| until_lost(&address.to_string(), pace, &asked, &drop));
            let _ = lost.send(logs);
        });
        awaited(&logs, "the loss of the backend")
    }

    #[tag(unit)]
    #[test]
    fn a_backend_that_leaves_three_requests_without_an_answer_is_lost() {
        let (address, requests) = fake(&[]);
        let logs = logs_until_lost(address, QUICK);
        let request = [
            "GET /api/settings HTTP/1.1".to_owned(),
            format!("Host: {address}"),
            "Connection: close".to_owned(),
        ];
        // the first one, before any pause, does not count
        assert_eq!(requests.try_iter().collect::<Vec<_>>(), [&request; 4]);
        assert_eq!(
            logs,
            [(
                Level::INFO,
                "The backend no longer answers, the overlay stops: failed to fill whole buffer"
                    .to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_answer_forgets_the_failures_before_it_even_when_it_is_an_error() {
        const BUSY: Reply = Reply::Answer("HTTP/1.1 503 Service Unavailable\r\n\r\n");
        const NOTHING: Reply = Reply::Nothing;
        let (address, requests) = fake(&[OK, NOTHING, NOTHING, OK, NOTHING, NOTHING, BUSY]);
        let logs = logs_until_lost(address, QUICK);
        assert_eq!(requests.try_iter().count(), 10);
        assert_eq!(logs.len(), 1, "{logs:?}");
    }

    #[tag(unit)]
    #[test]
    fn an_answer_that_comes_after_the_patience_is_a_failure() {
        let (address, requests) = fake(&[Reply::Late; 4]);
        let pace = Pace {
            patience: Duration::from_millis(100),
            ..QUICK
        };
        let logs = logs_until_lost(address, pace);
        assert_eq!(requests.try_iter().count(), 4);
        assert_eq!(logs.len(), 1, "{logs:?}");
    }

    #[tag(unit)]
    #[test]
    fn each_request_after_the_first_waits_for_the_pause() {
        let (address, _) = fake(&[]);
        let pace = Pace {
            pause: Duration::from_millis(50),
            ..QUICK
        };
        let start = Instant::now();
        logs_until_lost(address, pace);
        assert!(start.elapsed() >= 3 * pace.pause, "{:?}", start.elapsed());
    }

    /// The overlay needs its shortcut at its start.
    #[tag(unit)]
    #[test]
    fn the_first_request_does_not_wait_for_the_pause() {
        let (address, _) = fake(&[CTRL_SPACE]);
        let (sent, events) = mpsc::channel();
        let pace = Pace {
            pause: Duration::from_secs(3600),
            ..QUICK
        };
        let (_read_now, asked) = ReadNow::new();
        watch(&format!("http://{address}/"), pace, asked, move |event| {
            sent.send(event).unwrap();
        });
        let chosen = awaited(&events, "the shortcut");
        assert_eq!(chosen, Event::ShortcutChosen(OverlayShortcut::default()));
    }

    /// Only a reading asked can come before the end of such a pause.
    const ENDLESS: Pace = Pace {
        pause: Duration::from_secs(3600),
        ..QUICK
    };

    #[tag(unit)]
    #[test]
    fn a_reading_asked_does_not_wait_for_the_pause() {
        let (address, _) = fake(&[CTRL_SPACE, ALT_F5, CTRL_SPACE]);
        let (sent, events) = mpsc::channel();
        let (read_now, asked) = ReadNow::new();
        watch(
            &format!("http://{address}/"),
            ENDLESS,
            asked,
            move |event| {
                sent.send(event).unwrap();
            },
        );
        let chosen = |text| Event::ShortcutChosen(OverlayShortcut::parse(text).unwrap());
        assert_eq!(awaited(&events, "the first reading"), chosen("Ctrl+Space"));
        for text in ["Alt+F5", "Ctrl+Space"] {
            read_now.ask();
            assert_eq!(awaited(&events, "the reading asked"), chosen(text));
        }
    }

    #[tag(unit)]
    #[test]
    fn the_readings_asked_before_one_starts_are_one_and_the_watch_ends_with_who_asks() {
        let (address, requests) = fake(&[CTRL_SPACE]);
        let (sent, events) = mpsc::channel();
        let (read_now, asked) = ReadNow::new();
        for _ in 0..3 {
            read_now.ask();
        }
        drop(read_now);
        watch(
            &format!("http://{address}/"),
            ENDLESS,
            asked,
            move |event| {
                sent.send(event).unwrap();
            },
        );
        let chosen = awaited(&events, "the first reading");
        assert_eq!(chosen, Event::ShortcutChosen(OverlayShortcut::default()));
        // the thread is over, and the backend is not said lost
        let end = events.recv_timeout(Duration::from_secs(10));
        assert_eq!(end, Err(RecvTimeoutError::Disconnected));
        assert_eq!(requests.try_iter().count(), 2);
    }

    /// Long enough for a reading asked to come before the end of the pause.
    const SHORT: Pace = Pace {
        pause: Duration::from_millis(300),
        ..QUICK
    };

    #[tag(unit)]
    #[test]
    fn a_reading_asked_that_fails_does_not_count_among_the_failures() {
        let (address, requests) = fake(&[]);
        let (read_now, asked) = ReadNow::new();
        read_now.ask();
        let logs = logs_while_asked(address, SHORT, asked);
        // the first one, the one asked, then the three that count
        assert_eq!(requests.try_iter().count(), 5);
        assert_eq!(logs.len(), 1, "{logs:?}");
        drop(read_now);
    }

    #[tag(unit)]
    #[test]
    fn a_reading_asked_that_succeeds_forgets_the_failures_before_it() {
        const NOTHING: Reply = Reply::Nothing;
        let (read_now, asked) = ReadNow::new();
        let (address, requests) = fake_that(&[OK, NOTHING, NOTHING, OK], move |rank| {
            if rank == 2 {
                read_now.ask();
            }
        });
        logs_while_asked(address, SHORT, asked);
        assert_eq!(requests.try_iter().count(), 7);
    }

    /// A page that asks without end does not hide the loss of the backend.
    #[tag(unit)]
    #[test]
    fn the_readings_asked_do_not_put_off_the_others() {
        let (read_now, asked) = ReadNow::new();
        let (address, _) = fake_that(&[], move |_| read_now.ask());
        let start = Instant::now();
        let logs = logs_while_asked(address, SHORT, asked);
        assert_eq!(logs.len(), 1, "{logs:?}");
        assert!(start.elapsed() >= 3 * SHORT.pause, "{:?}", start.elapsed());
    }

    #[tag(unit)]
    #[test]
    fn a_port_where_nothing_listens_gives_no_answer() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        // the port of a client: nobody listens on it, and nobody can as long as the client lives
        let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let address = client.local_addr().unwrap().to_string();
        let refused = answer(&address, QUICK.patience).unwrap_err();
        assert_eq!(refused.kind(), ErrorKind::ConnectionRefused, "{refused}");
    }

    #[tag(unit)]
    #[test]
    fn the_shortcut_of_each_answer_then_the_loss_of_the_backend_are_said_to_the_overlay() {
        let (address, requests) = fake(&[CTRL_SPACE, OK, ALT_F5, ALT_F5]);
        let (sent, events) = mpsc::channel();
        let (_read_now, asked) = ReadNow::new();
        watch(&format!("http://{address}/"), QUICK, asked, move |event| {
            sent.send(event).unwrap();
        });
        let chosen = |text| Event::ShortcutChosen(OverlayShortcut::parse(text).unwrap());
        for event in [
            chosen("Ctrl+Space"),
            // nothing for the answer without settings
            chosen("Alt+F5"),
            chosen("Alt+F5"),
            Event::BackendLost,
        ] {
            assert_eq!(awaited(&events, "an event"), event);
        }
        assert!(events.recv().is_err());
        assert_eq!(requests.try_iter().count(), 7);
    }

    /// The answer of the backend whose settings hold `$settings`.
    macro_rules! settings {
        ($settings:literal) => {
            Reply::Answer(concat!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"language\":\"fr\",",
                $settings,
                "}"
            ))
        };
    }

    #[tag(unit)]
    #[test]
    fn the_place_of_each_answer_is_said_to_the_overlay_unless_it_is_not_one() {
        let (address, _) = fake(&[
            settings!(r#""overlayPlace":"left""#),
            OK,
            settings!(r#""overlayPlace":"top""#),
            settings!(r#""overlayPlace":"right""#),
            settings!(r#""overlayPlace":"right""#),
        ]);
        let (sent, events) = mpsc::channel();
        let (_read_now, asked) = ReadNow::new();
        watch(&format!("http://{address}/"), QUICK, asked, move |event| {
            let _ = sent.send(event);
        });
        for event in [
            Event::PlaceChosen(OverlayPlace::Left),
            Event::PlaceChosen(OverlayPlace::Right),
            Event::PlaceChosen(OverlayPlace::Right),
            Event::BackendLost,
        ] {
            assert_eq!(awaited(&events, "an event"), event);
        }
    }

    #[tag(unit)]
    #[test]
    fn the_limit_of_the_cards_is_said_when_it_changes_and_never_after_an_unreadable_answer() {
        let (address, requests) = fake(&[
            settings!(r#""maxFloatingCards":4"#),
            settings!(r#""maxFloatingCards":4"#),
            OK,
            settings!(r#""maxFloatingCards":0"#),
            settings!(r#""maxFloatingCards":"12""#),
            settings!(r#""savesDir":"C:/saves""#),
            Reply::Answer("HTTP/1.1 200 OK"),
            settings!(r#""maxFloatingCards":4"#),
            settings!(r#""maxFloatingCards":6"#),
        ]);
        let (sent, events) = mpsc::channel();
        let (_read_now, asked) = ReadNow::new();
        watch(&format!("http://{address}/"), QUICK, asked, move |event| {
            let _ = sent.send(event);
        });
        let limit = |cards: usize| Event::CardLimit(NonZeroUsize::new(cards).unwrap());
        assert_eq!(awaited(&events, "the first limit"), limit(4));
        assert_eq!(awaited(&events, "the second limit"), limit(6));
        assert_eq!(awaited(&events, "the loss"), Event::BackendLost);
        // each of the nine answers counted as one
        assert_eq!(requests.try_iter().count(), 12);
    }
}
