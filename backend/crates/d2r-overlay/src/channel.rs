//! The channel of the notification-area icon: the overlay listens on the named pipe of its data
//! folder, and each order read there becomes an event of the overlay. The icon sends them with
//! [`d2r_server::overlay_link::send`].

use std::convert::Infallible;
use std::io;
use std::path::Path;
use std::time::Duration;

use d2r_server::overlay_link::pipe_name;
use tokio::io::AsyncReadExt;
use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};
use tokio::runtime::{Builder, Runtime};
use tokio::time::error::Elapsed;

use crate::overlay::{Event, TrayOrder};

/// The channel of the icon, listened to until dropped.
pub(crate) struct Channel {
    _runtime: Runtime,
}

/// Listens to the icon on the pipe of `data_dir`, which must exist: each order gives its event to
/// `send`. None if the channel cannot be opened.
pub(crate) fn listen(data_dir: &Path, send: impl Fn(Event) + Send + 'static) -> Option<Channel> {
    logged(open(data_dir, send))
}

/// What `result` gives. Its failure is logged: the overlay goes on without the icon.
fn logged<T>(result: io::Result<T>) -> Option<T> {
    result
        .inspect_err(|error| {
            tracing::warn!("Cannot listen to the notification-area icon: {error}");
        })
        .ok()
}

/// [`listen`], or why the channel cannot be opened.
fn open(data_dir: &Path, send: impl Fn(Event) + Send + 'static) -> io::Result<Channel> {
    let name = pipe_name(data_dir)?;
    let runtime = Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()?;
    let pipe = {
        let _entered = runtime.enter();
        // the first instance of the pipe: no other process listens in its place
        options().first_pipe_instance(true).create(&name)?
    };
    runtime.spawn(async move { logged(serve(&name, pipe, Box::new(send)).await) });
    Ok(Channel { _runtime: runtime })
}

/// What each instance of the pipe is: its clients only write, which Windows allows to the user of
/// the overlay and to the administrators only.
fn options() -> ServerOptions {
    let mut options = ServerOptions::new();
    options.access_outbound(false);
    options
}

/// The bytes read of a message, more than any order has.
const LONGEST: u64 = 64;

/// The time a client has to write its order and close the pipe.
const PATIENCE: Duration = Duration::from_secs(1);

/// Why what a client writes is not an order (English text for the logs).
#[derive(Debug, thiserror::Error)]
enum Refusal {
    /// A text outside the closed list of the orders.
    #[error("unknown order")]
    Unknown,
    /// The client stays connected.
    #[error("not whole within {PATIENCE:?}")]
    Late(#[from] Elapsed),
    #[error(transparent)]
    Unread(#[from] io::Error),
}

/// Gives to `send` the event of each order written on the pipe `name`, whose first instance is
/// `pipe`, one client at a time. It only ends with the error that keeps it from listening. Not
/// generic, so that its coverage is that of a single function.
async fn serve(
    name: &str,
    mut pipe: NamedPipeServer,
    send: Box<dyn Fn(Event) + Send + '_>,
) -> io::Result<Infallible> {
    loop {
        pipe.connect().await?;
        // created before the order is read: the next client always finds the pipe
        let next = options().create(name)?;
        match read_order(pipe).await {
            Ok(order) => {
                let message = order.message();
                tracing::info!("Order of the notification-area icon received: {message}");
                send(Event::Tray(order));
            }
            // never the text itself: any program of the user can write on the pipe
            Err(refusal) => {
                tracing::warn!("Order of the notification-area icon refused: {refusal}");
            }
        }
        pipe = next;
    }
}

/// The order that the client connected to `pipe` writes, until it closes the pipe.
async fn read_order(pipe: NamedPipeServer) -> Result<TrayOrder, Refusal> {
    let mut message = vec![];
    let mut pipe = pipe.take(LONGEST);
    tokio::time::timeout(PATIENCE, pipe.read_to_end(&mut message)).await??;
    TrayOrder::of_message(&message).ok_or(Refusal::Unknown)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::fs::File;
    use std::future::poll_fn;
    use std::io::{ErrorKind, Write};
    use std::pin::pin;
    use std::sync::{Mutex, mpsc};
    use std::time::Duration;

    use d2r_app::testing::bounded_wait::received as awaited;
    use d2r_app::testing::log_capture::{Logged, captured};
    use d2r_server::overlay_link::{self, Delivery, pipe_name};
    use d2r_test_tag::tag;
    use tempfile::TempDir;
    use tracing::Level;

    use super::{listen, options, serve};
    use crate::overlay::{Event, TrayOrder};

    /// A client connected to the pipe `name`, tried until the pipe is free.
    async fn connected(name: &str) -> File {
        loop {
            if let Ok(client) = File::options().write(true).open(name) {
                return client;
            }
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    }

    /// The events given for `messages`, each written by its own client, which then closes the pipe
    /// if the message goes with `true`; and what is logged until the last one, an order, is
    /// received.
    fn events_of(messages: &[(&[u8], bool)]) -> (Vec<Event>, Vec<Logged>) {
        let dir = TempDir::new().expect("temporary folder");
        let name = pipe_name(dir.path()).unwrap();
        let events = Mutex::new(vec![]);
        let kept = RefCell::new(vec![]);
        let last = messages
            .last()
            .and_then(|(message, _)| TrayOrder::of_message(message))
            .map(Event::Tray);
        let ((), logs) = captured(|| {
            on_runtime(async {
                let pipe = options().create(&name).unwrap();
                let send = Box::new(|event| events.lock().unwrap().push(event));
                let mut serving = pin!(serve(&name, pipe, send));
                let mut clients = pin!(async {
                    for (message, closed) in messages {
                        let mut client = connected(&name).await;
                        client.write_all(message).unwrap();
                        if !closed {
                            kept.borrow_mut().push(client);
                        }
                    }
                    while events.lock().unwrap().last() != last.as_ref() {
                        tokio::time::sleep(Duration::from_millis(1)).await;
                    }
                });
                let both = poll_fn(|context| {
                    assert!(serving.as_mut().poll(context).is_pending());
                    clients.as_mut().poll(context)
                });
                tokio::time::timeout(Duration::from_secs(10), both)
                    .await
                    .expect("the orders received");
            });
        });
        (events.into_inner().unwrap(), logs)
    }

    fn on_runtime<T>(future: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(future)
    }

    fn received(order: &str) -> Logged {
        let text = format!("Order of the notification-area icon received: {order}");
        (Level::INFO, text)
    }

    fn refused_for(reason: &str) -> Logged {
        let text = format!("Order of the notification-area icon refused: {reason}");
        (Level::WARN, text)
    }

    #[tag(unit)]
    #[test]
    fn each_order_of_the_icon_becomes_its_event_and_is_logged() {
        let (events, logs) = events_of(&[(b"open-settings", true), (b"stop", true)]);
        assert_eq!(
            events,
            [
                Event::Tray(TrayOrder::OpenSettings),
                Event::Tray(TrayOrder::Stop)
            ]
        );
        assert_eq!(logs, [received("open-settings"), received("stop")]);
    }

    #[tag(unit)]
    #[test]
    fn a_message_that_is_not_an_order_is_refused_and_the_next_order_is_received() {
        for refused in [b"".as_slice(), b"stop\n", b"--quit"] {
            let (events, logs) = events_of(&[(refused, true), (b"stop", true)]);
            assert_eq!(events, [Event::Tray(TrayOrder::Stop)]);
            assert_eq!(logs, [refused_for("unknown order"), received("stop")]);
        }
    }

    #[tag(unit)]
    #[test]
    fn a_client_that_never_closes_the_pipe_does_not_keep_the_next_orders_away() {
        for (written, reason) in [
            (&b""[..], "not whole within 1s"),
            (b"stop", "not whole within 1s"),
            // longer than any order: nothing more is read
            (&[b's'; 100], "unknown order"),
        ] {
            let (events, logs) = events_of(&[(written, false), (b"open-settings", true)]);
            assert_eq!(events, [Event::Tray(TrayOrder::OpenSettings)]);
            assert_eq!(logs, [refused_for(reason), received("open-settings")]);
        }
    }

    #[tag(unit)]
    #[test]
    fn the_orders_sent_by_the_icon_reach_the_overlay_until_its_channel_closes() {
        let dir = TempDir::new().expect("temporary folder");
        let _overlay = overlay_link::lock(dir.path()).unwrap().unwrap();
        let (sent, events) = mpsc::channel();
        let channel = listen(dir.path(), move |event| sent.send(event).unwrap());
        assert!(channel.is_some());

        for order in TrayOrder::ALL {
            let delivery = overlay_link::send(dir.path(), order).unwrap();
            assert_eq!(delivery, Delivery::Received);
            assert_eq!(awaited(&events, "the order"), Event::Tray(order));
        }

        drop(channel);
        let name = pipe_name(dir.path()).unwrap();
        assert!(File::options().write(true).open(name).is_err());
    }

    #[tag(unit)]
    #[test]
    fn a_channel_that_cannot_be_opened_is_logged_and_the_overlay_goes_on_without_it() {
        let dir = TempDir::new().expect("temporary folder");
        let (first, logs) = captured(|| listen(dir.path(), drop));
        assert!(first.is_some());
        assert_eq!(logs, []);

        // the pipe belongs to the first one: nobody listens in its place
        let (second, logs) = captured(|| listen(dir.path(), drop));
        assert!(second.is_none());
        assert_eq!(logs.len(), 1, "{logs:?}");
        assert_eq!(logs[0].0, Level::WARN);
        let start = "Cannot listen to the notification-area icon: ";
        assert!(logs[0].1.starts_with(start), "{logs:?}");
    }

    /// Windows lets every account of the machine read a pipe: nobody can hold this one so.
    #[tag(unit)]
    #[test]
    fn a_client_that_only_reads_never_connects_not_even_after_an_order() {
        let dir = TempDir::new().expect("temporary folder");
        let _overlay = overlay_link::lock(dir.path()).unwrap().unwrap();
        let (sent, events) = mpsc::channel();
        let _channel = listen(dir.path(), move |event| sent.send(event).unwrap());
        let name = pipe_name(dir.path()).unwrap();
        for _ in 0..2 {
            let refused = File::open(&name).unwrap_err();
            assert_eq!(refused.kind(), ErrorKind::PermissionDenied, "{refused}");
            overlay_link::send(dir.path(), TrayOrder::Stop).unwrap();
            awaited(&events, "the order");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_listening_ends_with_the_error_that_refuses_the_next_clients() {
        let dir = TempDir::new().expect("temporary folder");
        let name = pipe_name(dir.path()).unwrap();
        let ended = on_runtime(async {
            // no second instance can be created for the next client
            let pipe = options().max_instances(1).create(&name).unwrap();
            let _client = connected(&name).await;
            let serving = serve(&name, pipe, Box::new(drop));
            tokio::time::timeout(Duration::from_secs(10), serving).await
        });
        const PIPE_BUSY: i32 = 231;
        let error = ended.expect("the end of the listening").unwrap_err();
        assert_eq!(error.raw_os_error(), Some(PIPE_BUSY), "{error}");
    }
}
