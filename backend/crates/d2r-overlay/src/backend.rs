//! The backend of the overlay, asked again and again whether it still answers: the overlay stops
//! with it. The answer also says how many cards can be open.

use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::num::NonZeroUsize;
use std::thread;
use std::time::Duration;

use serde::Deserialize;

use crate::overlay::Event;

/// The requests in a row without an answer after which the backend is lost.
const LIMIT: u32 = 3;

/// Watches the backend whose interface is at `interface_url` (`http://127.0.0.1:8080/`), on a
/// thread of its own: gives [`Event::CardLimit`] to `send` each time its settings hold another
/// limit, then [`Event::BackendLost`] once it no longer answers.
/// The thread ends with the process.
pub(crate) fn watch(interface_url: &str, pace: Pace, send: impl Fn(Event) + Send + 'static) {
    let authority = interface_url
        .trim_start_matches("http://")
        .trim_end_matches('/')
        .to_owned();
    thread::spawn(move || {
        until_lost(&authority, pace, &send);
        send(Event::BackendLost);
    });
}

/// The times of the requests.
#[derive(Clone, Copy)]
pub(crate) struct Pace {
    /// The wait before each request, the first one included.
    pub(crate) pause: Duration,
    /// The longest wait for an answer.
    pub(crate) patience: Duration,
}

/// The times of the overlay. An overlay started before its backend leaves it at least 15 s.
pub(crate) const PACE: Pace = Pace {
    pause: Duration::from_secs(5),
    patience: Duration::from_secs(5),
};

/// Asks the backend at `authority` at this `pace`, until it no longer answers. Gives `send` each
/// new limit of the cards. An answer without a readable limit changes nothing.
fn until_lost(authority: &str, pace: Pace, send: &impl Fn(Event)) {
    let mut failures = 0;
    let mut known = None;
    loop {
        thread::sleep(pace.pause);
        match answer(authority, pace.patience) {
            Ok(limit) => {
                failures = 0;
                if let Some(changed) = limit.filter(|limit| known.replace(*limit) != Some(*limit)) {
                    send(Event::CardLimit(changed));
                }
            }
            Err(error) => {
                failures += 1;
                if failures == LIMIT {
                    tracing::info!("The backend no longer answers, the overlay stops: {error}");
                    return;
                }
            }
        }
    }
}

/// The most bytes read of an answer, far more than the settings take.
const LONGEST_ANSWER: u64 = 65_536;

/// Waits for the first byte of the answer of the backend at `authority`, whatever it says, then
/// reads the limit of the cards in the rest, if it can. The route never waits for a scan, unlike
/// `/api/status`.
fn answer(authority: &str, patience: Duration) -> io::Result<Option<NonZeroUsize>> {
    // no longest wait here: Windows refuses by itself, in about 2 s, a port nobody listens on
    let mut stream = TcpStream::connect(authority)?;
    stream.set_read_timeout(Some(patience))?;
    let request =
        format!("GET /api/settings HTTP/1.1\r\nHost: {authority}\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes())?;
    let mut answer = vec![0];
    stream.read_exact(&mut answer)?;
    // the backend has answered: what fails from here on only leaves the limit unknown
    let _ = stream.take(LONGEST_ANSWER).read_to_end(&mut answer);
    Ok(card_limit(&answer))
}

/// The settings of the backend that the windows need.
#[derive(Deserialize)]
struct Settings {
    #[serde(rename = "maxFloatingCards")]
    max_floating_cards: NonZeroUsize,
}

/// The limit of the cards in the text of an answer, none if it is not that of the settings.
fn card_limit(answer: &[u8]) -> Option<NonZeroUsize> {
    let (_, body) = std::str::from_utf8(answer).ok()?.split_once("\r\n\r\n")?;
    let settings: Settings = serde_json::from_str(body).ok()?;
    Some(settings.max_floating_cards)
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, ErrorKind, Write};
    use std::net::{SocketAddr, TcpListener, TcpStream};
    use std::num::NonZeroUsize;
    use std::sync::mpsc::{self, Receiver};
    use std::thread;
    use std::time::{Duration, Instant};

    use d2r_app::testing::bounded_wait::received as awaited;
    use d2r_app::testing::log_capture::{Logged, captured};
    use tracing::Level;

    use super::{Pace, answer, card_limit, until_lost, watch};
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

    /// A backend on a free port, which gives `replies` in their order, then nothing more to any
    /// request. With its address and the lines of each request received.
    fn fake(replies: &'static [Reply]) -> (SocketAddr, Receiver<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let (received, requests) = mpsc::channel();
        thread::spawn(move || {
            let replies = replies.iter().chain(std::iter::repeat(&Reply::Nothing));
            for (stream, reply) in listener.incoming().zip(replies) {
                let mut stream: TcpStream = stream.unwrap();
                let lines = BufReader::new(&stream).lines().map(Result::unwrap);
                let request = lines.take_while(|line| !line.is_empty()).collect();
                let _ = received.send(request);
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
        let (lost, logs) = mpsc::channel();
        thread::spawn(move || {
            let ((), logs) = captured(|| until_lost(&address.to_string(), pace, &|_| {}));
            let _ = lost.send(logs);
        });
        awaited(&logs, "the loss of the backend")
    }

    #[test]
    fn a_backend_that_leaves_three_requests_without_an_answer_is_lost() {
        let (address, requests) = fake(&[]);
        let logs = logs_until_lost(address, QUICK);
        let request = [
            "GET /api/settings HTTP/1.1".to_owned(),
            format!("Host: {address}"),
            "Connection: close".to_owned(),
        ];
        assert_eq!(requests.try_iter().collect::<Vec<_>>(), [&request; 3]);
        assert_eq!(
            logs,
            [(
                Level::INFO,
                "The backend no longer answers, the overlay stops: failed to fill whole buffer"
                    .to_owned()
            )]
        );
    }

    #[test]
    fn an_answer_forgets_the_failures_before_it_even_when_it_is_an_error() {
        const BUSY: Reply = Reply::Answer("HTTP/1.1 503 Service Unavailable\r\n\r\n");
        const NOTHING: Reply = Reply::Nothing;
        let (address, requests) = fake(&[NOTHING, NOTHING, OK, NOTHING, NOTHING, BUSY]);
        let logs = logs_until_lost(address, QUICK);
        assert_eq!(requests.try_iter().count(), 9);
        assert_eq!(logs.len(), 1, "{logs:?}");
    }

    #[test]
    fn an_answer_that_comes_after_the_patience_is_a_failure() {
        let (address, requests) = fake(&[Reply::Late; 3]);
        let pace = Pace {
            patience: Duration::from_millis(100),
            ..QUICK
        };
        let logs = logs_until_lost(address, pace);
        assert_eq!(requests.try_iter().count(), 3);
        assert_eq!(logs.len(), 1, "{logs:?}");
    }

    #[test]
    fn each_request_waits_for_the_pause() {
        let (address, _) = fake(&[]);
        let pace = Pace {
            pause: Duration::from_millis(50),
            ..QUICK
        };
        let start = Instant::now();
        logs_until_lost(address, pace);
        assert!(start.elapsed() >= 3 * pace.pause, "{:?}", start.elapsed());
    }

    #[test]
    fn a_port_where_nothing_listens_gives_no_answer() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        // the port of a client: nobody listens on it, and nobody can as long as the client lives
        let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let address = client.local_addr().unwrap().to_string();
        let refused = answer(&address, QUICK.patience).unwrap_err();
        assert_eq!(refused.kind(), ErrorKind::ConnectionRefused, "{refused}");
    }

    #[test]
    fn the_loss_of_the_backend_of_the_interface_is_said_once_to_the_overlay() {
        let (address, requests) = fake(&[OK]);
        let (sent, events) = mpsc::channel();
        watch(&format!("http://{address}/"), QUICK, move |event| {
            sent.send(event).unwrap();
        });
        assert_eq!(awaited(&events, "the loss"), Event::BackendLost);
        assert!(events.recv().is_err());
        assert_eq!(requests.try_iter().count(), 4);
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
        watch(&format!("http://{address}/"), QUICK, move |event| {
            let _ = sent.send(event);
        });
        let limit = |cards: usize| Event::CardLimit(NonZeroUsize::new(cards).unwrap());
        assert_eq!(awaited(&events, "the first limit"), limit(4));
        assert_eq!(awaited(&events, "the second limit"), limit(6));
        assert_eq!(awaited(&events, "the loss"), Event::BackendLost);
        // each of the nine answers counted as one
        assert_eq!(requests.try_iter().count(), 12);
    }

    /// The golden file of the route: the overlay reads what the backend writes.
    #[test]
    fn the_limit_is_read_in_the_settings_that_the_backend_gives() {
        let file = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../testdata/golden/api/en/settings.json"
        );
        let golden = std::fs::read_to_string(file).unwrap();
        let golden: serde_json::Value = serde_json::from_str(&golden).unwrap();
        let settings = &golden["response"]["body"];
        let answer = format!("HTTP/1.1 200 OK\r\n\r\n{settings}");
        assert_eq!(card_limit(answer.as_bytes()), NonZeroUsize::new(10));
    }
}
