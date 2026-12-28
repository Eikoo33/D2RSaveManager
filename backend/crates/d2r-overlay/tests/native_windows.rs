//! The real windows of the overlay, hidden from start to end, on pages served by the test. Alone
//! in its process: the loop, WebView2 and the shortcut belong to the whole process.

use std::cell::Cell;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::sync::mpsc::{self, Sender};
use std::thread;

use d2r_app::testing::bounded_wait::received;
use d2r_app::testing::log_capture::captured;
use d2r_overlay::native::{Desktop, run};
use d2r_overlay::startup::Launch;
use d2r_overlay::{CardItem, Event, Failure, PageMessage, TrayOrder, Window as PageOf};
use d2r_test_tag::tag;
use global_hotkey::hotkey::HotKey;
use tao::event_loop::EventLoopProxy;
use tao::window::Window;
use tempfile::TempDir;
use tracing::Level;
use wry::WebView;

/// What the panel was when the overlay asked to open it.
#[derive(Debug, PartialEq)]
struct Opened {
    visible: bool,
    /// Height of its window, in logical pixels.
    height: f64,
    address: String,
}

/// A desktop where nothing is ever seen: no window is shown, neither the keyboard nor the
/// shortcut is taken. Each opening asked is sent to `opened`, once its page gets the keyboard.
struct Hidden {
    events: Sender<EventLoopProxy<Event>>,
    /// Whether the panel is visible and its height, read when it had to be shown.
    shown: Cell<(bool, f64)>,
    opened: Sender<Opened>,
}

impl Desktop for Hidden {
    const VISIBLE: bool = false;

    type Shortcut = ();

    fn take_shortcut(
        &self,
        _: HotKey,
        events: EventLoopProxy<Event>,
    ) -> Result<(), global_hotkey::Error> {
        self.events.send(events).expect("test waiting");
        Ok(())
    }

    fn show(&self, window: &Window) {
        let size = window.inner_size().to_logical::<f64>(window.scale_factor());
        self.shown.set((window.is_visible(), size.height.round()));
    }

    fn bring_to_front(&self, _: &Window) -> bool {
        true
    }

    fn give_keyboard(&self, page: &WebView) -> Result<(), Failure> {
        let (visible, height) = self.shown.get();
        self.opened.send(Opened {
            visible,
            height,
            address: page.url()?,
        })?;
        Ok(())
    }
}

/// The page of every window: once loaded, it asks for the file `loaded/<view>`. The page of the
/// panel first sends its height, a text that is not a message, and tries to leave the backend.
const PAGE: &str = "<script>
    const view = location.hash.slice(2)
    if (view === 'panel') {
        ipc.postMessage('{\"type\":\"contentHeight\",\"height\":300}')
        ipc.postMessage('stop')
        location.href = 'http://127.0.0.1:1/'
    }
    setTimeout(() => fetch('/loaded/' + view), 500)
</script>";

/// The settings of the backend: the overlay takes its shortcut and creates its band once it has
/// read them.
const SETTINGS: &str = r#"{"overlayShortcut":"Ctrl+Space","overlayPlace":"left"}"#;

/// Serves [`SETTINGS`], and [`PAGE`] at any other address; the views loaded are sent to `loaded`.
fn serve(loaded: Sender<String>) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut request = [0; 4096];
            let read = stream.read(&mut request).unwrap_or(0);
            let request = String::from_utf8_lossy(&request[..read]).into_owned();
            let path = request.split(' ').nth(1).unwrap_or_default();
            let (kind, body) = if path == "/api/settings" {
                ("application/json", SETTINGS)
            } else {
                ("text/html", PAGE)
            };
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\
                 Connection: close\r\n\r\n{body}",
                body.len()
            );
            if let Some(view) = path.strip_prefix("/loaded/") {
                let _ = loaded.send(view.to_owned());
            }
        }
    });
    address
}

/// Stops the overlay once dropped, also when the test fails: its windows never stay.
struct StopAtTheEnd(EventLoopProxy<Event>);

impl Drop for StopAtTheEnd {
    fn drop(&mut self) {
        let _ = self.0.send_event(Event::Tray(TrayOrder::Stop));
    }
}

#[tag(integration)]
#[test]
#[ignore = "creates real windows and starts WebView2 on the desktop of the user, all hidden: \
            only with the agreement of whoever uses the machine"]
fn the_hidden_windows_follow_the_events_and_the_messages_of_their_pages() {
    let dir = TempDir::new().expect("temporary folder");
    let (loaded, views) = mpsc::channel();
    let address = serve(loaded);
    let launch = Launch {
        interface_url: format!("http://{address}/"),
        webview_dir: dir.path().join("webview2"),
        data_dir: dir.path().to_path_buf(),
    };
    let (events_given, events) = mpsc::channel();
    let (opened, openings) = mpsc::channel();

    let player = thread::spawn(move || {
        let events: EventLoopProxy<Event> = received(&events, "the loop of the windows");
        let _stop = StopAtTheEnd(events.clone());
        let send = |event| events.send_event(event).expect("the loop runs");
        let mut first = [
            received(&views, "the first page"),
            received(&views, "the second page"),
        ];
        first.sort();
        send(Event::ShortcutPressed);
        let search = received(&openings, "the search");
        send(Event::Page(
            PageOf::Panel,
            PageMessage::OpenCard(CardItem {
                key: "7".to_owned(),
                copy: None,
                with: None,
            }),
        ));
        let card = received(&views, "the card");
        send(Event::Page(PageOf::Panel, PageMessage::OpenSettings));
        send(Event::ShortcutPressed);
        send(Event::ShortcutPressed);
        let settings = received(&openings, "the settings");
        (first, search, card, settings)
    });
    let desktop = Hidden {
        events: events_given,
        shown: Cell::new((true, 0.0)),
        opened,
    };
    let (ended, logs) = captured(|| run(desktop, &launch));
    ended.expect("the windows of the overlay");

    let (first, search, card, settings) = player.join().unwrap();
    let opening = |view: &str| Opened {
        visible: false,
        height: 300.0,
        address: format!("http://{address}/overlay.html#/{view}"),
    };
    assert_eq!(first, ["band", "panel"]);
    assert_eq!(search, opening("panel"));
    assert_eq!(card, "card/7");
    assert_eq!(settings, opening("settings"));
    let warnings: Vec<String> = logs
        .into_iter()
        .filter(|(level, _)| *level == Level::WARN)
        .map(|(_, message)| message)
        .collect();
    assert_eq!(warnings.len(), 2, "{warnings:?}");
    assert!(warnings[0].starts_with("Message of the panel page refused: "));
    assert_eq!(
        warnings[1],
        "Page refused, not the backend: http://127.0.0.1:1"
    );
}
