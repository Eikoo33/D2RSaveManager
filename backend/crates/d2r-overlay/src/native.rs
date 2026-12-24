//! The real windows of the overlay: `tao` creates them and runs their event loop, `wry` places a
//! page of the backend in each one. This module only applies what the logic decides; what each
//! event means is in [`crate::event`], and what the user can see or feel on the desktop goes
//! through [`Desktop`].

use tao::dpi::{LogicalPosition, LogicalSize, PhysicalPosition};
use tao::event::Event as LoopEvent;
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget};
use tao::platform::run_return::EventLoopExtRunReturn;
use tao::platform::windows::{
    EventLoopBuilderExtWindows, WindowBuilderExtWindows, WindowExtWindows,
};
use tao::window::{Window, WindowBuilder};
use windows::Win32::Foundation::HWND;
use wry::{
    NewWindowResponse, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows,
    WebViewExtWindows,
};

use crate::event;
use crate::overlay::{self, Event};
use crate::page_guard::{may_load, refuse_new_window};
use crate::placement::{Place, Places, Screen};
use crate::shell::{Failure, OverlayWindows, Shell};
use crate::startup::Launch;
use crate::view::View;
use crate::win32;

/// What the windows do to the desktop of the user: being seen, taking the keyboard, taking a
/// shortcut from the other programs. A test gives a desktop that does none of it.
pub trait Desktop {
    /// Whether the band, its button and the card are visible as soon as they are created.
    const VISIBLE: bool;

    /// The shortcut, taken until dropped.
    type Shortcut;

    /// Takes the shortcut: each press sends its event to `events`.
    fn take_shortcut(
        &self,
        events: EventLoopProxy<Event>,
    ) -> Result<Self::Shortcut, global_hotkey::Error>;

    /// Shows `panel` and gives the keyboard to its `page`. False when Windows refuses it the
    /// foreground.
    fn open(&self, panel: &Window, page: &WebView) -> Result<bool, Failure>;
}

/// The handle of `window` for the Win32 calls.
pub(crate) fn handle(window: &Window) -> HWND {
    HWND(window.hwnd() as *mut _)
}

/// Creates the windows of the overlay on `desktop`, then runs them until the overlay stops.
pub fn run<D: Desktop>(desktop: D, launch: &Launch) -> Result<(), Failure> {
    let mut event_loop = EventLoopBuilder::<Event>::with_user_event()
        .with_any_thread(true)
        .build();
    let screen = event_loop.primary_monitor().ok_or("no main screen")?;
    let scale_factor = screen.scale_factor();
    let places = Places::on(Screen {
        width: screen.size().width,
        height: screen.size().height,
        scale_factor,
    });
    let mut maker = Maker {
        interface_url: launch.interface_url.clone(),
        scale_factor,
        // one folder and one set of processes of WebView2 for every window
        context: WebContext::new(Some(launch.webview_dir.clone())),
        events: event_loop.create_proxy(),
    };

    // created visible: shown later, a window would be activated by `tao`
    let band = maker.window(&event_loop, places.band, D::VISIBLE, false)?;
    band.set_ignore_cursor_events(true)?;
    let band = maker.surface(band, overlay::Window::Band, &maker.address(&View::Band))?;
    win32::disable(band.page.hwnd());
    let button = maker.window(&event_loop, places.button, D::VISIBLE, false)?;
    for window in [&band.window, &button] {
        win32::never_activate(handle(window))
            .then_some(())
            .ok_or("a window of the band can take the keyboard")?;
    }
    let panel = maker.window(&event_loop, places.panel, false, true)?;
    let panel = maker.surface(panel, overlay::Window::Panel, &maker.address(&View::Search))?;

    let _shortcut = event::registered(desktop.take_shortcut(maker.events.clone()));
    let mut shell = Shell::start(&launch.interface_url, &places);
    let mut windows = Windows {
        desktop,
        panel,
        card: None,
        places,
        maker,
    };
    event_loop.run_return(|event, target, flow| {
        *flow = ControlFlow::Wait;
        let event = match event {
            LoopEvent::UserEvent(event) => Some(event),
            LoopEvent::WindowEvent {
                window_id, event, ..
            } => event::of_window(window_id == button.id(), &event),
            _ => None,
        };
        let mut on_target = OnTarget {
            windows: &mut windows,
            target,
        };
        if event.is_some_and(|event| shell.handle(event, &mut on_target).is_break()) {
            *flow = ControlFlow::Exit;
        }
    });
    Ok(())
}

/// A window and its page, which is closed first.
struct Surface {
    page: WebView,
    window: Window,
}

/// Creates the windows and their pages.
struct Maker {
    interface_url: String,
    /// Physical pixels per logical pixel of the main screen.
    scale_factor: f64,
    context: WebContext,
    events: EventLoopProxy<Event>,
}

impl Maker {
    fn address(&self, view: &View) -> String {
        view.address(&self.interface_url)
    }

    /// A window at `place`: transparent, without frame, above the game and out of the taskbar.
    /// It never takes the keyboard at its creation, and only if `focusable` afterwards.
    fn window(
        &self,
        target: &EventLoopWindowTarget<Event>,
        place: Place,
        visible: bool,
        focusable: bool,
    ) -> Result<Window, Failure> {
        // in physical pixels: a logical position could be on several screens
        let position: PhysicalPosition<i32> =
            LogicalPosition::new(place.left, place.top).to_physical(self.scale_factor);
        let window = WindowBuilder::new()
            .with_title("D2R Save Manager overlay")
            .with_decorations(false)
            .with_undecorated_shadow(false)
            .with_transparent(true)
            .with_always_on_top(true)
            .with_skip_taskbar(true)
            .with_resizable(false)
            .with_focusable(focusable)
            .with_focused(false)
            .with_visible(visible)
            .with_position(position)
            .with_inner_size(LogicalSize::new(place.width, place.height))
            .build(target)?;
        Ok(window)
    }

    /// The page at `address` in `window`, limited to the backend; its messages are those of
    /// `sender`.
    fn surface(
        &mut self,
        window: Window,
        sender: overlay::Window,
        address: &str,
    ) -> Result<Surface, Failure> {
        let events = self.events.clone();
        let backend = self.interface_url.clone();
        let page = WebViewBuilder::new_with_web_context(&mut self.context)
            .with_transparent(true)
            // without it, the page takes the keyboard at its creation
            .with_focused(false)
            .with_devtools(false)
            .with_hotkeys_zoom(false)
            .with_default_context_menus(false)
            .with_browser_accelerator_keys(false)
            .with_ipc_handler(move |request| {
                if let Some(event) = event::of_page(sender, request.body()) {
                    // refused once the loop has ended: nothing left to do
                    let _ = events.send_event(event);
                }
            })
            .with_navigation_handler(move |address| may_load(&address, &backend))
            .with_new_window_req_handler(|address, _| {
                refuse_new_window(&address);
                NewWindowResponse::Deny
            })
            .with_url(address)
            .build(&window)?;
        Ok(Surface { page, window })
    }
}

/// The windows that the commands change.
struct Windows<D> {
    desktop: D,
    panel: Surface,
    card: Option<Surface>,
    places: Places,
    maker: Maker,
}

/// The windows during an event of the loop, which `target` belongs to: a window can only be
/// created with it.
struct OnTarget<'a, D> {
    windows: &'a mut Windows<D>,
    target: &'a EventLoopWindowTarget<Event>,
}

impl<D: Desktop> OverlayWindows for OnTarget<'_, D> {
    fn show_panel(&mut self) -> Result<bool, Failure> {
        let Surface { page, window } = &self.windows.panel;
        self.windows.desktop.open(window, page)
    }

    fn hide_panel(&mut self) {
        self.windows.panel.window.set_visible(false);
    }

    fn load_in_panel(&mut self, address: &str) -> Result<(), Failure> {
        Ok(self.windows.panel.page.load_url(address)?)
    }

    /// The window is created with its card and removed with it: `tao` shows a new window
    /// without activating it, but activates one that it shows again, which would take the
    /// keyboard from the search.
    fn show_card(&mut self, address: &str) -> Result<(), Failure> {
        let Windows {
            card,
            places,
            maker,
            ..
        } = &mut *self.windows;
        if let Some(card) = card {
            return Ok(card.page.load_url(address)?);
        }
        let window = maker.window(self.target, places.card, D::VISIBLE, false)?;
        *card = Some(maker.surface(window, overlay::Window::Card, address)?);
        Ok(())
    }

    fn close_card(&mut self) {
        self.windows.card = None;
    }

    fn resize_panel(&mut self, height: f64) {
        let width = self.windows.places.panel.width;
        let window = &self.windows.panel.window;
        window.set_inner_size(LogicalSize::new(width, height));
    }

    fn resize_card(&mut self, height: f64) {
        let width = self.windows.places.card.width;
        if let Some(card) = &self.windows.card {
            card.window.set_inner_size(LogicalSize::new(width, height));
        }
    }
}
