//! The overlay on its windows: each event goes to the logic ([`Overlay`]), then the commands it
//! gives are applied to the windows ([`OverlayWindows`]). What Windows refuses is logged and the
//! overlay goes on.

use std::ops::ControlFlow;

use d2r_app::settings::overlay_shortcut::OverlayShortcut;

use crate::overlay::{Command, Event, Overlay, Window};
use crate::page_message::PageMessage;
use crate::placement::Places;

/// Why a window could not be created or changed (English text for the logs).
pub type Failure = Box<dyn std::error::Error>;

/// The windows of the overlay. The band is always shown; the panel starts hidden, on the
/// search; there is no card at first.
pub(crate) trait OverlayWindows {
    /// Shows the panel and gives it the keyboard. False when Windows refuses the keyboard: the
    /// panel is shown all the same.
    fn show_panel(&mut self) -> Result<bool, Failure>;

    /// Hides the panel: Windows gives the keyboard back to the game.
    fn hide_panel(&mut self);

    /// Loads `address` in the panel.
    fn load_in_panel(&mut self, address: &str) -> Result<(), Failure>;

    /// Shows `address` in the window of the card, without giving it the keyboard.
    fn show_card(&mut self, address: &str) -> Result<(), Failure>;

    /// Removes the card.
    fn close_card(&mut self);

    /// Gives the panel this height, in logical pixels.
    fn resize_panel(&mut self, height: f64);

    /// Gives the card, if there is one, this height, in logical pixels.
    fn resize_card(&mut self, height: f64);

    /// Listens to the shortcut `wanted`, or keeps the former one if the system refuses it.
    /// Whether what [`OverlayWindows::tell_shortcut`] says has changed.
    fn take_shortcut(&mut self, wanted: OverlayShortcut) -> bool;

    /// Tells the page of the panel the shortcut listened to and the one refused.
    fn tell_shortcut(&mut self) -> Result<(), Failure>;
}

/// The overlay, started on its windows.
pub(crate) struct Shell {
    overlay: Overlay,
}

impl Shell {
    /// The overlay of the backend whose interface is at `interface_url`, its windows just
    /// created at `places`.
    pub(crate) fn start(interface_url: &str, places: &Places) -> Shell {
        tracing::info!("Overlay started on {interface_url}");
        Shell {
            overlay: Overlay::new(interface_url, places),
        }
    }

    /// Does what `event` asks to `windows`. Breaks once the overlay must stop.
    pub(crate) fn handle(
        &mut self,
        event: Event,
        windows: &mut impl OverlayWindows,
    ) -> ControlFlow<()> {
        let quit = event == Event::Page(Window::Panel, PageMessage::Quit);
        for command in self.overlay.handle(event) {
            match command {
                Command::ShowPanel => {
                    let shown = windows.show_panel();
                    if done("show the panel", shown) == Some(false) {
                        tracing::warn!("Windows refused the keyboard to the panel of the overlay");
                    }
                }
                Command::HidePanel => windows.hide_panel(),
                Command::NavigatePanel(address) => {
                    let loaded = windows.load_in_panel(&address);
                    done("change the view of the panel", loaded);
                }
                Command::ShowCard(address) => {
                    done("show the card", windows.show_card(&address));
                }
                Command::CloseCard => windows.close_card(),
                Command::ResizePanel(height) => windows.resize_panel(height),
                Command::ResizeCard(height) => windows.resize_card(height),
                Command::TakeShortcut(wanted) => {
                    if windows.take_shortcut(wanted) {
                        tell_shortcut(windows);
                    }
                }
                Command::TellShortcut => tell_shortcut(windows),
                Command::Stop => {
                    if quit {
                        tracing::info!("Order of the panel page received: quit");
                    }
                    return ControlFlow::Break(());
                }
            }
        }
        ControlFlow::Continue(())
    }
}

/// Tells the page of the panel the shortcut of the overlay.
fn tell_shortcut(windows: &mut impl OverlayWindows) {
    done("tell the shortcut to the settings", windows.tell_shortcut());
}

/// What `result` gives; its failure is logged, `action` naming what was asked.
fn done<T>(action: &str, result: Result<T, Failure>) -> Option<T> {
    result
        .inspect_err(|error| tracing::error!("Cannot {action} of the overlay: {error}"))
        .ok()
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;
    use std::ops::ControlFlow;

    use d2r_app::settings::overlay_shortcut::OverlayShortcut;
    use d2r_app::testing::log_capture::{Logged, captured};
    use tracing::Level;

    use super::{Failure, OverlayWindows, Shell};
    use crate::overlay::{Event, TrayOrder, Window};
    use crate::page_message::PageMessage;
    use crate::placement::{Places, Screen};

    const INTERFACE: &str = "http://127.0.0.1:8080/";

    /// Windows that note what they are asked. Windows (the system) refuses them the keyboard
    /// if `keyboard_refused`, and every change that can fail if `broken`.
    #[derive(Default)]
    struct FakeWindows {
        keyboard_refused: bool,
        broken: bool,
        /// Whether a shortcut taken changes what the page knows.
        shortcut_changed: bool,
        asked: Vec<String>,
    }

    impl FakeWindows {
        fn note<T>(&mut self, asked: String, done: T) -> Result<T, Failure> {
            self.asked.push(asked);
            if self.broken {
                Err("broken".into())
            } else {
                Ok(done)
            }
        }
    }

    impl OverlayWindows for FakeWindows {
        fn show_panel(&mut self) -> Result<bool, Failure> {
            let given = !self.keyboard_refused;
            self.note("show the panel".to_owned(), given)
        }

        fn hide_panel(&mut self) {
            self.asked.push("hide the panel".to_owned());
        }

        fn load_in_panel(&mut self, address: &str) -> Result<(), Failure> {
            self.note(format!("panel: {address}"), ())
        }

        fn show_card(&mut self, address: &str) -> Result<(), Failure> {
            self.note(format!("card: {address}"), ())
        }

        fn close_card(&mut self) {
            self.asked.push("close the card".to_owned());
        }

        fn resize_panel(&mut self, height: f64) {
            self.asked.push(format!("panel height: {height}"));
        }

        fn resize_card(&mut self, height: f64) {
            self.asked.push(format!("card height: {height}"));
        }

        fn take_shortcut(&mut self, wanted: OverlayShortcut) -> bool {
            self.asked.push(format!("take {wanted}"));
            self.shortcut_changed
        }

        fn tell_shortcut(&mut self) -> Result<(), Failure> {
            self.note("tell the shortcut".to_owned(), ())
        }
    }

    fn started() -> Shell {
        let places = Places::on(Screen {
            width: 1920,
            height: 1080,
            scale_factor: 1.0,
        });
        Shell::start(INTERFACE, &places)
    }

    /// What `events` ask to `windows`, and what is logged once the overlay is started; no
    /// event stops it.
    fn after(mut windows: FakeWindows, events: &[Event]) -> (Vec<String>, Vec<Logged>) {
        let mut shell = started();
        let ((), logs) = captured(|| {
            for event in events {
                assert_eq!(
                    shell.handle(event.clone(), &mut windows),
                    ControlFlow::Continue(())
                );
            }
        });
        (windows.asked, logs)
    }

    fn height(window: Window, height: u32) -> Event {
        Event::Page(
            window,
            PageMessage::ContentHeight(NonZeroU32::new(height).unwrap()),
        )
    }

    #[test]
    fn the_start_is_logged() {
        let (_, logs) = captured(started);
        assert_eq!(
            logs,
            [(
                Level::INFO,
                "Overlay started on http://127.0.0.1:8080/".to_owned()
            )]
        );
    }

    #[test]
    fn each_command_of_the_overlay_is_applied_to_its_window_in_order() {
        let events = [
            height(Window::Panel, 300),
            Event::ShortcutPressed,
            Event::Page(Window::Panel, PageMessage::OpenSettings),
            Event::Page(Window::Panel, PageMessage::OpenCard("unique:7".to_owned())),
            height(Window::Card, 200),
            Event::ShortcutPressed,
        ];
        let (asked, logs) = after(FakeWindows::default(), &events);
        assert_eq!(
            asked,
            [
                "panel height: 300",
                "show the panel",
                "panel: http://127.0.0.1:8080/overlay.html#/settings",
                "card: http://127.0.0.1:8080/overlay.html#/card/unique%3A7",
                "card height: 200",
                "close the card",
                "hide the panel",
            ]
        );
        assert_eq!(logs, []);
    }

    #[test]
    fn a_change_of_the_shortcut_is_told_to_the_page_at_once_or_when_it_asks() {
        let chosen = Event::ShortcutChosen(OverlayShortcut::default());
        let asked = Event::Page(Window::Panel, PageMessage::AskShortcut);
        for (shortcut_changed, event, expected) in [
            (true, &chosen, &["take Ctrl+Space", "tell the shortcut"][..]),
            (false, &chosen, &["take Ctrl+Space"]),
            (false, &asked, &["tell the shortcut"]),
        ] {
            let windows = FakeWindows {
                shortcut_changed,
                ..FakeWindows::default()
            };
            let (done, logs) = after(windows, std::slice::from_ref(event));
            assert_eq!(done, expected);
            assert_eq!(logs, []);
        }
    }

    #[test]
    fn the_keyboard_refused_by_windows_is_logged_once_per_opening() {
        let windows = FakeWindows {
            keyboard_refused: true,
            ..FakeWindows::default()
        };
        let (asked, logs) = after(windows, &[Event::ShortcutPressed]);
        assert_eq!(asked, ["show the panel"]);
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "Windows refused the keyboard to the panel of the overlay".to_owned()
            )]
        );
    }

    #[test]
    fn a_window_that_cannot_be_changed_is_logged_and_the_overlay_goes_on() {
        let windows = FakeWindows {
            broken: true,
            ..FakeWindows::default()
        };
        let events = [
            Event::ShortcutPressed,
            Event::Page(Window::Panel, PageMessage::OpenSettings),
            Event::Page(Window::Panel, PageMessage::OpenCard("7".to_owned())),
            Event::Page(Window::Panel, PageMessage::AskShortcut),
        ];
        let (asked, logs) = after(windows, &events);
        assert_eq!(asked.len(), 4, "{asked:?}");
        let failure = |what: &str| (Level::ERROR, format!("Cannot {what}: broken"));
        assert_eq!(
            logs,
            [
                failure("show the panel of the overlay"),
                failure("change the view of the panel of the overlay"),
                failure("show the card of the overlay"),
                failure("tell the shortcut to the settings of the overlay"),
            ]
        );
    }

    #[test]
    fn the_order_to_stop_ends_the_overlay_without_touching_its_windows() {
        for event in [Event::Tray(TrayOrder::Stop), Event::BackendLost] {
            let mut windows = FakeWindows::default();
            assert_eq!(
                started().handle(event, &mut windows),
                ControlFlow::Break(())
            );
            assert_eq!(windows.asked, Vec::<String>::new());
        }
    }

    #[test]
    fn a_stop_asked_by_the_panel_is_logged_and_one_of_another_page_is_ignored() {
        let quit = |from| {
            let event = Event::Page(from, PageMessage::Quit);
            let mut shell = started();
            captured(|| shell.handle(event, &mut FakeWindows::default()))
        };
        let asked = "Order of the panel page received: quit".to_owned();
        assert_eq!(
            quit(Window::Panel),
            (ControlFlow::Break(()), vec![(Level::INFO, asked)])
        );
        for from in [Window::Band, Window::Card] {
            assert_eq!(quit(from), (ControlFlow::Continue(()), vec![]));
        }
    }
}
