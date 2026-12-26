//! What the windows and the shortcut say, turned into the events of the overlay
//! ([`crate::overlay::Event`]).

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
use tao::event::{ElementState, MouseButton, WindowEvent};

use crate::overlay::{Event, TrayOrder, Window};
use crate::page_message::PageMessage;

/// The shortcut that opens and folds the overlay: Ctrl + Space.
pub(crate) fn shortcut() -> HotKey {
    HotKey::new(Some(Modifiers::CONTROL), Code::Space)
}

/// What the shortcut calls: its press, not its release, gives its event to `send`.
pub(crate) fn on_shortcut(send: impl Fn(Event)) -> impl Fn(GlobalHotKeyEvent) {
    move |key| {
        if key.state == HotKeyState::Pressed {
            send(Event::ShortcutPressed);
        }
    }
}

/// The shortcut registered by the system, none if it is refused: the refusal is logged, and the
/// overlay goes on without it.
pub(crate) fn registered<T>(shortcut: Result<T, global_hotkey::Error>) -> Option<T> {
    shortcut
        .inspect_err(|error| {
            let reason = match error {
                global_hotkey::Error::AlreadyRegistered(_) => {
                    "another program uses it already".to_owned()
                }
                other => other.to_string(),
            };
            tracing::warn!("Shortcut Ctrl + Space refused: {reason}");
        })
        .ok()
}

/// The event of the text `message` sent by the page of `window`; a text that is not a message
/// is logged.
pub(crate) fn of_page(window: Window, message: &str) -> Option<Event> {
    PageMessage::parse(message)
        .inspect_err(|refusal| {
            let page = match window {
                Window::Band => "band",
                Window::Panel => "panel",
                Window::Card(_) => "card",
            };
            tracing::warn!("Message of the {page} page refused: {refusal}");
        })
        .ok()
        .map(|message| Event::Page(window, message))
}

/// The event of what `event` says of a window: the left click on the button of the band, or the
/// request to close a window, which stops the overlay.
pub(crate) fn of_window(on_button: bool, event: &WindowEvent<'_>) -> Option<Event> {
    match event {
        WindowEvent::MouseInput {
            state: ElementState::Pressed,
            button: MouseButton::Left,
            ..
        } if on_button => Some(Event::Page(Window::Band, PageMessage::Toggle)),
        WindowEvent::CloseRequested => Some(Event::Tray(TrayOrder::Stop)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use d2r_app::testing::log_capture::captured;
    use global_hotkey::hotkey::{Code, HotKey, Modifiers};
    use global_hotkey::{Error, GlobalHotKeyEvent, HotKeyState};
    use tao::event::{ElementState, MouseButton, WindowEvent};
    use tracing::Level;

    use super::{of_page, of_window, on_shortcut, registered, shortcut};
    use crate::overlay::{CardId, Event, TrayOrder, Window};
    use crate::page_message::PageMessage;
    use crate::win32::samples::mouse;

    #[test]
    fn the_shortcut_is_ctrl_and_space_once_per_press() {
        let HotKey {
            mods, key, repeat, ..
        } = shortcut();
        assert_eq!((mods, key), (Modifiers::CONTROL, Code::Space));
        assert!(!repeat);
    }

    #[test]
    fn the_shortcut_acts_when_pressed_not_when_released() {
        for (state, expected) in [
            (HotKeyState::Pressed, &[Event::ShortcutPressed][..]),
            (HotKeyState::Released, &[]),
        ] {
            let sent = RefCell::new(vec![]);
            let id = shortcut().id();
            on_shortcut(|event| sent.borrow_mut().push(event))(GlobalHotKeyEvent { id, state });
            assert_eq!(*sent.borrow(), expected, "{state:?}");
        }
    }

    #[test]
    fn a_shortcut_refused_is_logged_and_the_overlay_goes_on_without_it() {
        let taken = HotKey::new(Some(Modifiers::CONTROL), Code::Space);
        for (error, reason) in [
            (
                Error::AlreadyRegistered(taken),
                "another program uses it already",
            ),
            (
                Error::FailedToRegister("no".to_owned()),
                "Unable to register hotkey: no",
            ),
        ] {
            let (shortcut, logs) = captured(|| registered::<()>(Err(error)));
            assert_eq!(shortcut, None);
            assert_eq!(
                logs,
                [(
                    Level::WARN,
                    format!("Shortcut Ctrl + Space refused: {reason}")
                )]
            );
        }
        let (shortcut, logs) = captured(|| registered(Ok(7)));
        assert_eq!(shortcut, Some(7));
        assert_eq!(logs, []);
    }

    #[test]
    fn a_message_of_a_page_keeps_the_window_that_sent_it() {
        for window in [Window::Band, Window::Panel, Window::Card(CardId(7))] {
            let (event, logs) = captured(|| of_page(window, r#"{"type":"fold"}"#));
            assert_eq!(event, Some(Event::Page(window, PageMessage::Fold)));
            assert_eq!(logs, []);
        }
    }

    #[test]
    fn a_text_that_is_not_a_message_is_logged_and_ignored() {
        for (window, name) in [
            (Window::Band, "band"),
            (Window::Panel, "panel"),
            (Window::Card(CardId(7)), "card"),
        ] {
            let (event, logs) = captured(|| of_page(window, r#"{"type":"openCard"}"#));
            assert_eq!(event, None);
            assert_eq!(
                logs,
                [(
                    Level::WARN,
                    format!(
                        "Message of the {name} page refused: field missing, empty or unexpected"
                    )
                )]
            );
        }
    }

    #[test]
    fn a_left_click_on_the_button_is_a_click_on_the_band() {
        let press = mouse(ElementState::Pressed, MouseButton::Left);
        assert_eq!(
            of_window(true, &press),
            Some(Event::Page(Window::Band, PageMessage::Toggle))
        );
        // the click on another window is for its page
        assert_eq!(of_window(false, &press), None);
        for ignored in [
            mouse(ElementState::Released, MouseButton::Left),
            mouse(ElementState::Pressed, MouseButton::Right),
            WindowEvent::Focused(false),
        ] {
            assert_eq!(of_window(true, &ignored), None);
        }
    }

    #[test]
    fn closing_any_window_stops_the_overlay() {
        for on_button in [false, true] {
            assert_eq!(
                of_window(on_button, &WindowEvent::CloseRequested),
                Some(Event::Tray(TrayOrder::Stop))
            );
        }
    }
}
