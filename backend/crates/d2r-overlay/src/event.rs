//! What the windows and the shortcut say, turned into the events of the overlay
//! ([`crate::overlay::Event`]).

use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
use tao::event::{ElementState, MouseButton, WindowEvent};

use crate::overlay::{Event, TrayOrder, Window};
use crate::page_message::PageMessage;

/// What the shortcut calls: its press, not its release, gives its event to `send`.
pub(crate) fn on_shortcut(send: impl Fn(Event)) -> impl Fn(GlobalHotKeyEvent) {
    move |key| {
        if key.state == HotKeyState::Pressed {
            send(Event::ShortcutPressed);
        }
    }
}

/// The event of the text `message` sent by the page of `window`; a text that is not a message
/// is logged.
pub(crate) fn of_page(window: Window, message: &str) -> Option<Event> {
    PageMessage::parse(message)
        .inspect_err(|refusal| {
            let page = match window {
                Window::Band => "band",
                Window::Panel => "panel",
                Window::Copies => "copies",
                Window::Card(_) => "card",
            };
            tracing::warn!("Message of the {page} page refused: {refusal}");
        })
        .ok()
        .map(|message| Event::Page(window, message))
}

/// The window that an event of the system is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum About {
    /// The button of the band.
    Button,
    /// The panel.
    Panel,
    /// The band, the list of the copies or a card.
    Other,
}

/// The event of what `event` says of the window `about`: the left click on the button of the
/// band, or the request to close a window, which stops the overlay.
pub(crate) fn of_window(about: About, event: &WindowEvent<'_>) -> Option<Event> {
    match event {
        WindowEvent::MouseInput {
            state: ElementState::Pressed,
            button: MouseButton::Left,
            ..
        } if about == About::Button => Some(Event::Page(Window::Band, PageMessage::Toggle)),
        WindowEvent::CloseRequested if about == About::Panel => Some(Event::PanelClosed),
        WindowEvent::CloseRequested => Some(Event::Tray(TrayOrder::Stop)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use d2r_app::testing::log_capture::captured;
    use d2r_test_tag::tag;
    use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
    use tao::event::{ElementState, MouseButton, WindowEvent};
    use tracing::Level;

    use super::{About, of_page, of_window, on_shortcut};
    use crate::overlay::{CardId, Event, TrayOrder, Window};
    use crate::page_message::PageMessage;
    use crate::win32::samples::mouse;

    #[tag(unit)]
    #[test]
    fn the_shortcut_acts_when_pressed_not_when_released() {
        for (state, expected) in [
            (HotKeyState::Pressed, &[Event::ShortcutPressed][..]),
            (HotKeyState::Released, &[]),
        ] {
            let sent = RefCell::new(vec![]);
            on_shortcut(|event| sent.borrow_mut().push(event))(GlobalHotKeyEvent { id: 7, state });
            assert_eq!(*sent.borrow(), expected, "{state:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_message_of_a_page_keeps_the_window_that_sent_it() {
        for window in [
            Window::Band,
            Window::Panel,
            Window::Copies,
            Window::Card(CardId(7)),
        ] {
            let (event, logs) = captured(|| of_page(window, r#"{"type":"fold"}"#));
            assert_eq!(event, Some(Event::Page(window, PageMessage::Fold)));
            assert_eq!(logs, []);
        }
    }

    #[tag(unit)]
    #[test]
    fn a_text_that_is_not_a_message_is_logged_and_ignored() {
        for (window, name) in [
            (Window::Band, "band"),
            (Window::Panel, "panel"),
            (Window::Copies, "copies"),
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

    #[tag(unit)]
    #[test]
    fn a_left_click_on_the_button_is_a_click_on_the_band() {
        let press = mouse(ElementState::Pressed, MouseButton::Left);
        assert_eq!(
            of_window(About::Button, &press),
            Some(Event::Page(Window::Band, PageMessage::Toggle))
        );
        // the click on another window is for its page
        for about in [About::Panel, About::Other] {
            assert_eq!(of_window(about, &press), None);
        }
        for ignored in [
            mouse(ElementState::Released, MouseButton::Left),
            mouse(ElementState::Pressed, MouseButton::Right),
            WindowEvent::Focused(false),
        ] {
            assert_eq!(of_window(About::Button, &ignored), None);
        }
    }

    #[tag(unit)]
    #[test]
    fn closing_any_window_stops_the_overlay_and_that_of_the_panel_is_told_apart() {
        for (about, event) in [
            (About::Button, Event::Tray(TrayOrder::Stop)),
            (About::Panel, Event::PanelClosed),
            (About::Other, Event::Tray(TrayOrder::Stop)),
        ] {
            assert_eq!(of_window(about, &WindowEvent::CloseRequested), Some(event));
        }
    }
}
