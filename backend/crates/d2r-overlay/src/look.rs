//! What the windows of the overlay and their pages are, described before the system creates them.

use tao::dpi::{LogicalPosition, LogicalSize, PhysicalPosition};
use tao::window::WindowBuilder;

use crate::event;
use crate::game_window::Monitor;
use crate::overlay::{Event, Window};
use crate::page_guard;
use crate::placement::Place;

/// A window to create: transparent, without frame, above the game and out of the taskbar.
pub(crate) struct WindowLook {
    pub(crate) attributes: WindowBuilder,
    /// Kept out of the taskbar. `tao` does not let it be read in `attributes`.
    pub(crate) skip_taskbar: bool,
    /// The shadow of a window without frame. `tao` does not let it be read in `attributes`.
    pub(crate) undecorated_shadow: bool,
}

impl WindowLook {
    /// A window at `place` on `monitor`. It never takes the keyboard at its creation, and only
    /// if `focusable` afterwards.
    pub(crate) fn at(place: Place, monitor: &Monitor, visible: bool, focusable: bool) -> Self {
        WindowLook {
            attributes: WindowBuilder::new()
                .with_title("D2R Save Manager overlay")
                .with_decorations(false)
                .with_transparent(true)
                .with_always_on_top(true)
                .with_resizable(false)
                .with_focusable(focusable)
                .with_focused(false)
                .with_visible(visible)
                .with_position(corner(place.left, place.top, monitor))
                .with_inner_size(LogicalSize::new(place.width, place.height)),
            skip_taskbar: true,
            undecorated_shadow: false,
        }
    }
}

/// The corner of a window at `left` and `top` on `monitor`. It is in physical pixels of the
/// desktop: a logical position could be on several screens.
pub(crate) fn corner(left: f64, top: f64, monitor: &Monitor) -> PhysicalPosition<i32> {
    let from_monitor: PhysicalPosition<i32> =
        LogicalPosition::new(left, top).to_physical(monitor.screen.scale_factor);
    PhysicalPosition::new(monitor.left + from_monitor.x, monitor.top + from_monitor.y)
}

/// The page to create in a window: transparent like it, without the tools of a browser.
pub(crate) struct PageLook {
    pub(crate) address: String,
    pub(crate) transparent: bool,
    /// Whether the page takes the keyboard at its creation, which `wry` does by default.
    pub(crate) focused: bool,
    pub(crate) devtools: bool,
    pub(crate) hotkeys_zoom: bool,
    pub(crate) default_context_menus: bool,
    pub(crate) browser_accelerator_keys: bool,
    pub(crate) gate: Gate,
}

impl PageLook {
    /// The page at `address` in the window `sender`, limited to the backend whose interface is
    /// at `interface_url`.
    pub(crate) fn of(sender: Window, address: &str, interface_url: &str) -> Self {
        PageLook {
            address: address.to_owned(),
            transparent: true,
            focused: false,
            devtools: false,
            hotkeys_zoom: false,
            default_context_menus: false,
            browser_accelerator_keys: false,
            gate: Gate {
                sender,
                interface_url: interface_url.to_owned(),
            },
        }
    }
}

/// What a page may send to the overlay and load.
#[derive(Clone)]
pub(crate) struct Gate {
    sender: Window,
    interface_url: String,
}

impl Gate {
    /// Gives `send` the event of the text `message` of the page, if it is a message.
    pub(crate) fn received(&self, message: &str, send: impl FnOnce(Event)) {
        if let Some(event) = event::of_page(self.sender, message) {
            send(event);
        }
    }

    /// Whether the page may load `address`.
    pub(crate) fn may_load(&self, address: &str) -> bool {
        page_guard::may_load(address, &self.interface_url)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use d2r_app::testing::log_capture::captured;
    use d2r_test_tag::tag;
    use tao::dpi::{LogicalSize, PhysicalPosition};
    use tracing::Level;

    use super::{PageLook, WindowLook};
    use crate::game_window::Monitor;
    use crate::overlay::{CardId, Event, Window};
    use crate::page_message::PageMessage;
    use crate::placement::{Place, Screen};

    const INTERFACE: &str = "http://127.0.0.1:8080/";

    const PLACE: Place = Place {
        left: 886.0,
        top: 60.0,
        width: 148.0,
        height: 26.0,
    };

    /// The main screen, at this scale.
    fn main_screen(scale_factor: f64) -> Monitor {
        Monitor::main(Screen {
            width: 1920,
            height: 1080,
            scale_factor,
        })
    }

    #[tag(unit)]
    #[test]
    fn a_window_is_a_bare_transparent_surface_above_the_game_and_out_of_the_taskbar() {
        let look = WindowLook::at(PLACE, &main_screen(1.0), true, true);
        let window = &look.attributes.window;
        assert_eq!(window.title, "D2R Save Manager overlay");
        assert!(window.transparent);
        assert!(!window.decorations);
        assert!(window.always_on_top);
        assert!(!window.resizable);
        assert!(look.skip_taskbar);
        assert!(!look.undecorated_shadow);
    }

    #[tag(unit)]
    #[test]
    fn a_window_never_takes_the_keyboard_at_its_creation() {
        for (visible, focusable) in [(true, false), (false, true)] {
            let look = WindowLook::at(PLACE, &main_screen(1.0), visible, focusable);
            let window = &look.attributes.window;
            assert!(!window.focused);
            assert_eq!(window.visible, visible);
            assert_eq!(window.focusable, focusable);
        }
    }

    /// A logical position could be on several screens, a physical one is on the main screen.
    #[tag(unit)]
    #[test]
    fn a_window_has_a_physical_position_and_a_logical_size() {
        for (scale_factor, left, top) in [(1.0, 886, 60), (1.25, 1108, 75), (1.5, 1329, 90)] {
            let look = WindowLook::at(PLACE, &main_screen(scale_factor), true, false);
            let window = &look.attributes.window;
            assert_eq!(
                window.position,
                Some(PhysicalPosition::new(left, top).into())
            );
            assert_eq!(
                window.inner_size,
                Some(LogicalSize::new(148.0, 26.0).into())
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_window_of_another_screen_starts_from_its_corner() {
        for (left, top, position) in [(1920, -200, (3249, -110)), (-2560, 0, (-1231, 90))] {
            let monitor = Monitor {
                left,
                top,
                ..main_screen(1.5)
            };
            let look = WindowLook::at(PLACE, &monitor, true, false);
            let position = PhysicalPosition::new(position.0, position.1);
            assert_eq!(look.attributes.window.position, Some(position.into()));
        }
    }

    fn page(sender: Window) -> PageLook {
        PageLook::of(sender, "http://127.0.0.1:8080/overlay.html", INTERFACE)
    }

    #[tag(unit)]
    #[test]
    fn a_page_is_transparent_does_not_take_the_keyboard_and_has_no_tool_of_a_browser() {
        let look = page(Window::Panel);
        assert_eq!(look.address, "http://127.0.0.1:8080/overlay.html");
        assert!(look.transparent);
        assert!(!look.focused);
        assert!(!look.devtools);
        assert!(!look.hotkeys_zoom);
        assert!(!look.default_context_menus);
        assert!(!look.browser_accelerator_keys);
    }

    #[tag(unit)]
    #[test]
    fn a_message_of_the_page_is_sent_with_its_window_and_any_other_text_is_not() {
        let sent = RefCell::new(vec![]);
        let send = |event| sent.borrow_mut().push(event);
        let gate = page(Window::Card(CardId(7))).gate;
        let ((), logs) = captured(|| {
            gate.received(r#"{"type":"fold"}"#, send);
            gate.received("stop", send);
        });
        assert_eq!(
            *sent.borrow(),
            [Event::Page(Window::Card(CardId(7)), PageMessage::Fold)]
        );
        assert_eq!(logs.len(), 1, "{logs:?}");
        assert_eq!(logs[0].0, Level::WARN);
    }

    #[tag(unit)]
    #[test]
    fn a_page_only_loads_the_backend() {
        let gate = page(Window::Card(CardId(7))).gate;
        assert!(gate.may_load("http://127.0.0.1:8080/overlay.html#/panel"));
        assert!(!gate.may_load("http://127.0.0.1:8081/overlay.html"));
    }
}
