//! The overlay on its windows: each event goes to the logic ([`Overlay`]), then the commands it
//! gives are applied to the windows ([`OverlayWindows`]). What Windows refuses is logged and the
//! overlay goes on.

use std::ops::ControlFlow;

use crate::overlay::{Command, Event, Overlay};
use crate::placement::Places;

/// Why a window could not be created or changed (English text for the logs).
pub type Failure = Box<dyn std::error::Error>;

/// The windows of the overlay. The band is always shown; the panel starts hidden, on the
/// search; there is no card at first.
pub(crate) trait OverlayWindows {
    /// Moves the windows to the screen of the game before the panel opens. Gives their new
    /// places, none when they stay where they are.
    fn follow_game(&mut self) -> Option<Places>;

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
        for command in self.overlay.handle(event) {
            match command {
                Command::ShowPanel => {
                    let places = windows.follow_game();
                    if let Some(height) = places.and_then(|places| self.overlay.fit(&places)) {
                        windows.resize_panel(height);
                    }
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
                Command::Stop => return ControlFlow::Break(()),
            }
        }
        ControlFlow::Continue(())
    }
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
        /// Where the windows go before the opening of the panel.
        moved: Option<Places>,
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
        fn follow_game(&mut self) -> Option<Places> {
            self.moved
        }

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
    fn a_panel_that_opens_on_another_screen_first_takes_its_height_there() {
        let windows = || FakeWindows {
            moved: Some(Places::on(Screen {
                width: 1920,
                height: 400,
                scale_factor: 1.0,
            })),
            ..FakeWindows::default()
        };
        let (asked, _) = after(windows(), &[Event::ShortcutPressed]);
        assert_eq!(asked, ["show the panel"]);
        let (asked, _) = after(
            windows(),
            &[height(Window::Panel, 500), Event::ShortcutPressed],
        );
        assert_eq!(
            asked,
            ["panel height: 500", "panel height: 374", "show the panel"]
        );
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
        ];
        let (asked, logs) = after(windows, &events);
        assert_eq!(asked.len(), 3, "{asked:?}");
        let failure = |what: &str| (Level::ERROR, format!("Cannot {what}: broken"));
        assert_eq!(
            logs,
            [
                failure("show the panel of the overlay"),
                failure("change the view of the panel of the overlay"),
                failure("show the card of the overlay"),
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
}
