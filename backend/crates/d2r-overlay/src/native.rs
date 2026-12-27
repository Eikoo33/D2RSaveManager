//! The real windows of the overlay: `tao` creates them and runs their event loop, `wry` places a
//! page of the backend in each one. Every function only passes a gesture of [`crate::session`],
//! which decides, on to `tao`, `wry` or [`crate::win32`]. What the user can see or feel on the
//! desktop goes through [`Desktop`].

use std::time::Instant;

use global_hotkey::hotkey::HotKey;
use tao::dpi::{LogicalSize, PhysicalPosition};
use tao::event::Event as LoopEvent;
use tao::event_loop::{EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget};
use tao::monitor::MonitorHandle;
use tao::platform::run_return::EventLoopExtRunReturn;
use tao::platform::windows::{
    EventLoopBuilderExtWindows, WindowBuilderExtWindows, WindowExtWindows,
};
use tao::window::{Window, WindowId};
use windows::Win32::Foundation::HWND;
use wry::{
    NewWindowResponse, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows,
    WebViewExtWindows,
};

use crate::backend::{self, ReadNow};
use crate::channel;
use crate::game_window::{self, Area, Monitor, UserWindows};
use crate::look::{PageLook, WindowLook};
use crate::overlay::Event;
use crate::page_guard::refuse_new_window;
use crate::placement::Screen;
use crate::session::{Happened, Session, System};
use crate::shell::Failure;
use crate::startup::Launch;
use crate::win32;

/// What the windows do to the desktop of the user: being seen, taking the keyboard, taking a
/// shortcut from the other programs. A test gives a desktop that does none of it.
pub trait Desktop {
    /// Whether the band, its button, a card and the list of the copies are visible as soon as they
    /// are created.
    const VISIBLE: bool;

    /// The shortcut, taken until dropped.
    type Shortcut;

    /// Takes the shortcut `key`: each press sends its event to `events`.
    fn take_shortcut(
        &self,
        key: HotKey,
        events: EventLoopProxy<Event>,
    ) -> Result<Self::Shortcut, global_hotkey::Error>;

    /// Shows `window`.
    fn show(&self, window: &Window);

    /// Puts `window` in the foreground. False when Windows refuses.
    fn bring_to_front(&self, window: &Window) -> bool;

    /// Gives the keyboard of its window to `page`.
    fn give_keyboard(&self, page: &WebView) -> Result<(), Failure>;
}

/// The handle of `window` for the Win32 calls.
pub(crate) fn handle(window: &Window) -> HWND {
    HWND(window.hwnd() as *mut _)
}

/// The size and the scale of `monitor`.
fn screen(monitor: &MonitorHandle) -> Screen {
    Screen {
        width: monitor.size().width,
        height: monitor.size().height,
        scale_factor: monitor.scale_factor(),
    }
}

/// Creates the windows of the overlay on `desktop`, then runs them until the overlay stops. Gives
/// the code of the end of their loop.
pub fn run<D: Desktop>(desktop: D, launch: &Launch) -> Result<i32, Failure> {
    let mut event_loop = EventLoopBuilder::<Event>::with_user_event()
        .with_any_thread(true)
        .build();
    let events = event_loop.create_proxy();
    let _channel = channel::listen(&launch.data_dir, move |event| {
        // refused once the loop has ended: nothing left to do
        let _ = events.send_event(event);
    });
    let (read_now, readings_asked) = ReadNow::new();
    let system = Native {
        desktop,
        // one folder and one set of processes of WebView2 for every window
        context: WebContext::new(Some(launch.webview_dir.clone())),
        events: event_loop.create_proxy(),
        read_now,
        windows: UserWindows::new(),
    };
    let mut session = Session::start(system, &event_loop, launch, D::VISIBLE)?;
    let events = event_loop.create_proxy();
    let send = move |event| {
        // refused once the loop has ended: nothing left to do
        let _ = events.send_event(event);
    };
    backend::watch(&launch.interface_url, backend::PACE, readings_asked, send);
    Ok(event_loop.run_return(|event, target, flow| {
        let happened = match event {
            LoopEvent::UserEvent(event) => Happened::Event(event),
            LoopEvent::WindowEvent {
                window_id, event, ..
            } => Happened::OfWindow(window_id, event),
            _ => Happened::Other,
        };
        *flow = session.follow(happened, target);
    }))
}

/// The windows of `tao` and the pages of `wry`, on a desktop.
struct Native<D> {
    desktop: D,
    context: WebContext,
    events: EventLoopProxy<Event>,
    read_now: ReadNow,
    /// The windows of every program, among which is the one of the game.
    windows: UserWindows,
}

impl<D: Desktop> System for Native<D> {
    type Target = EventLoopWindowTarget<Event>;
    type Window = Window;
    type Id = WindowId;
    type Page = WebView;
    type Shortcut = D::Shortcut;

    fn screen(&self, target: &Self::Target) -> Option<Screen> {
        target.primary_monitor().as_ref().map(screen)
    }

    fn monitors(&self, target: &Self::Target) -> Vec<Monitor> {
        target
            .available_monitors()
            .map(|monitor| Monitor {
                left: monitor.position().x,
                top: monitor.position().y,
                screen: screen(&monitor),
            })
            .collect()
    }

    fn area_of_game(&self) -> Option<Area> {
        game_window::area_of_game(&self.windows)
    }

    fn window(&self, target: &Self::Target, look: WindowLook) -> Result<Window, Failure> {
        Ok(look
            .attributes
            .with_skip_taskbar(look.skip_taskbar)
            .with_undecorated_shadow(look.undecorated_shadow)
            .build(target)?)
    }

    fn id(&self, window: &Window) -> WindowId {
        window.id()
    }

    fn page(&mut self, window: &Window, look: PageLook) -> Result<WebView, Failure> {
        let events = self.events.clone();
        let messages = look.gate.clone();
        Ok(WebViewBuilder::new_with_web_context(&mut self.context)
            .with_transparent(look.transparent)
            .with_focused(look.focused)
            .with_devtools(look.devtools)
            .with_hotkeys_zoom(look.hotkeys_zoom)
            .with_default_context_menus(look.default_context_menus)
            .with_browser_accelerator_keys(look.browser_accelerator_keys)
            .with_ipc_handler(move |request| {
                messages.received(request.body(), |event| {
                    // refused once the loop has ended: nothing left to do
                    let _ = events.send_event(event);
                });
            })
            .with_navigation_handler(move |address| look.gate.may_load(&address))
            .with_new_window_req_handler(|address, _| {
                refuse_new_window(&address);
                NewWindowResponse::Deny
            })
            .with_url(look.address)
            .build(window)?)
    }

    fn let_mouse_through(&self, window: &Window) -> Result<(), Failure> {
        Ok(window.set_ignore_cursor_events(true)?)
    }

    fn pass_clicks(&self, window: &Window, through: bool) {
        win32::pass_clicks(handle(window), through);
    }

    fn enable(&self, page: &WebView, enabled: bool) {
        win32::enable(page.hwnd(), enabled);
    }

    fn never_activate(&self, window: &Window) -> bool {
        win32::never_activate(handle(window))
    }

    fn take_shortcut(&self, key: HotKey) -> Result<D::Shortcut, global_hotkey::Error> {
        self.desktop.take_shortcut(key, self.events.clone())
    }

    fn show(&self, window: &Window) {
        self.desktop.show(window);
    }

    fn hide(&self, window: &Window) {
        window.set_visible(false);
    }

    fn bring_to_front(&self, window: &Window) -> bool {
        self.desktop.bring_to_front(window)
    }

    fn give_keyboard(&self, page: &WebView) -> Result<(), Failure> {
        self.desktop.give_keyboard(page)
    }

    fn load(&self, page: &WebView, address: &str) -> Result<(), Failure> {
        Ok(page.load_url(address)?)
    }

    fn run_script(&self, page: &WebView, script: &str) -> Result<(), Failure> {
        Ok(page.evaluate_script(script)?)
    }

    fn resize(&self, window: &Window, size: LogicalSize<f64>) {
        window.set_inner_size(size);
    }

    fn move_to(&self, window: &Window, corner: PhysicalPosition<i32>) {
        window.set_outer_position(corner);
    }

    fn raise(&self, window: &Window) {
        win32::raise(handle(window));
    }

    fn read_settings(&self) {
        self.read_now.ask();
    }

    fn now(&self) -> Instant {
        Instant::now()
    }

    fn handle(&self, window: &Window) -> isize {
        window.hwnd()
    }

    fn foreground(&self) -> Option<isize> {
        win32::foreground()
    }

    fn is_of_game(&self, window: isize) -> bool {
        game_window::is_of_game(&self.windows, window)
    }
}
