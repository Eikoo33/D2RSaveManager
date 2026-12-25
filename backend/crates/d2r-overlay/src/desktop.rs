//! The desktop of the user: the only code that shows the panel, takes the keyboard and takes the
//! shortcut. No automatic test runs it: it would take the keyboard of whoever uses the machine.
//! It is tried by hand (see `doc/development/development.md`).

use std::process::ExitCode;

use d2r_server::logging::install_globally;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager};
use tao::event_loop::EventLoopProxy;
use tao::window::Window;
use wry::WebView;

use crate::native::{self, Desktop, handle};
use crate::overlay::Event;
use crate::shell::Failure;
use crate::{event, startup, win32};

/// The desktop of the Windows session.
struct UserDesktop;

impl Desktop for UserDesktop {
    const VISIBLE: bool = true;

    type Shortcut = GlobalHotKeyManager;

    fn take_shortcut(
        &self,
        events: EventLoopProxy<Event>,
    ) -> Result<GlobalHotKeyManager, global_hotkey::Error> {
        let manager = GlobalHotKeyManager::new()?;
        manager.register(event::shortcut())?;
        GlobalHotKeyEvent::set_event_handler(Some(event::on_shortcut(move |event| {
            // refused once the loop has ended: nothing left to do
            let _ = events.send_event(event);
        })));
        Ok(manager)
    }

    fn show(&self, window: &Window) {
        window.set_visible(true);
    }

    /// Never `Window::set_focus` of `tao`: it sends a left Alt when Windows refuses.
    fn bring_to_front(&self, window: &Window) -> bool {
        win32::take_foreground(handle(window))
    }

    fn give_keyboard(&self, page: &WebView) -> Result<(), Failure> {
        Ok(page.focus()?)
    }
}

/// Runs the overlay of the executable, configured by its arguments and its environment, until
/// it stops.
pub fn launch() -> ExitCode {
    startup::run(
        &startup::arguments(std::env::args_os()),
        &startup::variable,
        install_globally,
        wry::webview_version,
        |launch| native::run(UserDesktop, launch),
    )
}
