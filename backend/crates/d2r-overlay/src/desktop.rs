//! The desktop of the user: the only code that shows the panel, takes the keyboard and takes the
//! shortcut. No automatic test runs it: it would take the keyboard of whoever uses the machine.
//! It is tried by hand (see `doc/development/development.md`).

use std::process::ExitCode;

use d2r_server::logging::install_globally;
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager};
use tao::event_loop::EventLoopProxy;
use tao::window::Window;
use wry::WebView;

use crate::event::of_shortcut;
use crate::native::{self, Desktop, handle};
use crate::overlay::Event;
use crate::shell::Failure;
use crate::{startup, win32};

/// The desktop of the Windows session.
struct Session;

impl Desktop for Session {
    const VISIBLE: bool = true;

    type Shortcut = GlobalHotKeyManager;

    fn take_shortcut(
        &self,
        events: EventLoopProxy<Event>,
    ) -> Result<GlobalHotKeyManager, global_hotkey::Error> {
        let manager = GlobalHotKeyManager::new()?;
        manager.register(HotKey::new(Some(Modifiers::CONTROL), Code::Space))?;
        GlobalHotKeyEvent::set_event_handler(Some(move |key: GlobalHotKeyEvent| {
            let _ = of_shortcut(key.state).map(|event| events.send_event(event));
        }));
        Ok(manager)
    }

    /// Never `Window::set_focus` of `tao`: it sends a left Alt when Windows refuses.
    fn open(&self, panel: &Window, page: &WebView) -> Result<bool, Failure> {
        panel.set_visible(true);
        let given = win32::take_foreground(handle(panel));
        page.focus()?;
        Ok(given)
    }
}

/// Runs the overlay of the executable, configured by its arguments and its environment, until
/// it stops.
pub fn launch() -> ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    startup::run(
        &args,
        &|name| std::env::var(name).ok(),
        install_globally,
        wry::webview_version,
        |launch| native::run(Session, launch),
    )
}
