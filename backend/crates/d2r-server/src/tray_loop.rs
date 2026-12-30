//! The icon of the notification area and its menu, on a thread of their own: the menu built
//! with `tray-icon`, the icon created by a [`NotificationArea`], and the Windows message loop
//! (`winit`) that receives their events. The actions of the menu run on the blocking threads
//! of the runtime, never on the loop.

use std::sync::Arc;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};

use tokio::runtime::Handle;
use tray_icon::menu::{
    IsMenuItem, Menu, MenuEvent, MenuEventReceiver, MenuId, MenuItem, PredefinedMenuItem,
};
use tray_icon::{Icon, TrayIconEventReceiver};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::platform::windows::EventLoopBuilderExtWindows;
use winit::window::WindowId;

use crate::tray::{Tray, TrayAction};

/// Name of the application, the tooltip of the icon.
pub const TOOLTIP: &str = "D2R Save Manager";

/// Side of the icon, in pixels.
const ICON_SIZE: u32 = 32;

/// The pixels of the icon, RGBA, rows top to bottom: the simplified drawing
/// (`frontend/public/favicon-32.svg`) at 32×32, written by `installer/windows/make_icon.py`.
const ICON_PIXELS: &[u8] = include_bytes!("../icons/tray-32.rgba");

/// What the loop of the icon receives.
#[derive(Debug)]
pub enum TrayEvent {
    /// An item of the menu was chosen.
    Menu(MenuEvent),
    /// The pointer is on the icon: the status is read again.
    Pointer,
    /// The backend stops: the icon goes away.
    Close,
}

/// Where the icon is shown.
pub trait NotificationArea: Send + 'static {
    /// The icon shown, removed once dropped.
    type Icon;

    /// Shows `icon` with `menu`.
    fn create(&self, menu: Menu, icon: Icon) -> Result<Self::Icon, tray_icon::Error>;

    /// Where the items chosen in the menu arrive.
    fn menu_events(&self) -> &MenuEventReceiver;

    /// Where the events of the pointer on the icon arrive.
    fn icon_events(&self) -> &TrayIconEventReceiver;
}

/// The events of the menu and of the icon of `area` not read yet (read on the thread of the
/// icon, once the loop has handled the messages of its window).
fn pending<A: NotificationArea>(area: &A) -> Vec<TrayEvent> {
    let chosen = area.menu_events().try_iter().map(TrayEvent::Menu);
    let pointed = area.icon_events().try_iter().map(|_| TrayEvent::Pointer);
    chosen.chain(pointed).collect()
}

/// The icon of the application.
fn app_icon() -> Icon {
    Icon::from_rgba(ICON_PIXELS.to_vec(), ICON_SIZE, ICON_SIZE).expect("the pixels of the icon")
}

/// The menu of the icon: its items, and the action of each one.
struct TrayMenu {
    menu: Menu,
    open: MenuItem,
    backup_now: MenuItem,
    rescan: MenuItem,
    open_logs: MenuItem,
    quit: MenuItem,
    game: MenuItem,
    /// None when the program of the overlay is not installed.
    overlay: Option<OverlayItems>,
    last_copy: MenuItem,
}

/// The items of the menu on the overlay.
struct OverlayItems {
    start: MenuItem,
    stop: MenuItem,
    settings: MenuItem,
    status: MenuItem,
}

impl TrayMenu {
    /// The menu of `tray`, its texts read now.
    fn new(tray: &Tray) -> TrayMenu {
        let item = |enabled| MenuItem::new("", enabled, None);
        let menu = TrayMenu {
            menu: Menu::new(),
            open: item(true),
            backup_now: item(true),
            rescan: item(true),
            open_logs: item(true),
            quit: item(true),
            // the status: lines that cannot be chosen
            game: item(false),
            overlay: tray.has_overlay().then(|| OverlayItems {
                start: item(true),
                stop: item(true),
                settings: item(true),
                status: item(false),
            }),
            last_copy: item(false),
        };
        let [first, second, third] = [(); 3].map(|()| PredefinedMenuItem::separator());
        let mut items: Vec<&dyn IsMenuItem> =
            vec![&menu.open, &menu.backup_now, &menu.rescan, &first];
        if let Some(OverlayItems {
            start,
            stop,
            settings,
            status,
        }) = &menu.overlay
        {
            items.extend([
                start as &dyn IsMenuItem,
                stop,
                settings,
                &second,
                &menu.game,
                status,
            ]);
        } else {
            items.push(&menu.game);
        }
        items.extend([
            &menu.last_copy as &dyn IsMenuItem,
            &third,
            &menu.open_logs,
            &menu.quit,
        ]);
        menu.menu
            .append_items(&items)
            .expect("the items of a new menu");
        menu.refresh(tray);
        menu
    }

    /// Shows the texts of `tray`: the status, and the language of the interface. A command of the
    /// overlay that has no effect in its state is greyed.
    fn refresh(&self, tray: &Tray) {
        let texts = tray.texts();
        self.open.set_text(texts.open);
        self.backup_now.set_text(texts.backup_now);
        self.rescan.set_text(texts.rescan);
        if let Some((items, texts)) = self.overlay.as_ref().zip(texts.overlay) {
            items.start.set_text(texts.start);
            items.start.set_enabled(!texts.running);
            items.stop.set_text(texts.stop);
            items.stop.set_enabled(texts.running);
            items.settings.set_text(texts.settings);
            items.settings.set_enabled(texts.running);
            items.status.set_text(texts.status);
        }
        self.open_logs.set_text(texts.open_logs);
        self.quit.set_text(texts.quit);
        self.game.set_text(texts.game);
        self.last_copy.set_text(texts.last_copy);
    }

    /// The action of the item `id`, none for a line of the status.
    fn action(&self, id: &MenuId) -> Option<TrayAction> {
        let of_overlay = self.overlay.iter().flat_map(|items| {
            [
                (&items.start, TrayAction::StartOverlay),
                (&items.stop, TrayAction::StopOverlay),
                (&items.settings, TrayAction::OverlaySettings),
            ]
        });
        [
            (&self.open, TrayAction::Open),
            (&self.backup_now, TrayAction::BackupNow),
            (&self.rescan, TrayAction::Rescan),
            (&self.open_logs, TrayAction::OpenLogs),
            (&self.quit, TrayAction::Quit),
        ]
        .into_iter()
        .chain(of_overlay)
        .find(|(item, _)| item.id() == id)
        .map(|(_, action)| action)
    }
}

/// The loop of the icon: the menu of `tray` and its icon, shown in `area`, until
/// [`TrayEvent::Close`].
struct TrayLoop<A: NotificationArea> {
    area: A,
    tray: Arc<Tray>,
    runtime: Handle,
    menu: TrayMenu,
    icon: Option<A::Icon>,
}

impl<A: NotificationArea> TrayLoop<A> {
    /// Handles `event`; true once the loop must end.
    fn handle(&mut self, event: TrayEvent) -> bool {
        match event {
            TrayEvent::Menu(chosen) => {
                if let Some(action) = self.menu.action(&chosen.id) {
                    let tray = Arc::clone(&self.tray);
                    self.runtime.spawn_blocking(move || tray.run(action));
                }
            }
            TrayEvent::Pointer => self.menu.refresh(&self.tray),
            TrayEvent::Close => {
                self.icon.take();
                return true;
            }
        }
        false
    }
}

// the icon has no window of winit: nothing to do when the loop starts or for a window
impl<A: NotificationArea> ApplicationHandler<TrayEvent> for TrayLoop<A> {
    fn resumed(&mut self, _: &ActiveEventLoop) {}

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}

    fn user_event(&mut self, active: &ActiveEventLoop, event: TrayEvent) {
        if self.handle(event) {
            active.exit();
        }
    }

    // the messages of the window of the icon are handled: its events are read
    fn about_to_wait(&mut self, active: &ActiveEventLoop) {
        for event in pending(&self.area) {
            self.user_event(active, event);
        }
    }
}

/// The icon shown, until dropped.
pub struct ShownIcon {
    running: Option<(EventLoopProxy<TrayEvent>, JoinHandle<()>)>,
}

impl Drop for ShownIcon {
    fn drop(&mut self) {
        if let Some((events, thread)) = self.running.take() {
            // the loop removes the icon, then ends
            let _ = events.send_event(TrayEvent::Close);
            let _ = thread.join();
        }
    }
}

/// Shows the menu `tray` in `area`, on a thread of its own, until the value returned is
/// dropped; a failure is logged and the backend goes on without the icon. Called from the
/// runtime, which runs the actions of the menu.
pub fn show<A: NotificationArea>(area: A, tray: Tray) -> ShownIcon {
    show_with::<A, TrayLoop<A>>(area, tray)
}

/// [`show`], the loop driven by the handler `H` made of the [`TrayLoop`].
fn show_with<A, H>(area: A, tray: Tray) -> ShownIcon
where
    A: NotificationArea,
    H: From<TrayLoop<A>> + ApplicationHandler<TrayEvent>,
{
    let runtime = Handle::current();
    let (started, start) = mpsc::channel();
    let thread = thread::spawn(move || run_loop::<A, H>(area, Arc::new(tray), runtime, &started));
    match start.recv().expect("the start of the loop of the icon") {
        Ok(events) => ShownIcon {
            running: Some((events, thread)),
        },
        Err(error) => {
            let _ = thread.join();
            tracing::warn!("Cannot show the icon in the notification area: {error}");
            ShownIcon { running: None }
        }
    }
}

/// Shows the icon of `tray` in `area`, says on `started` whether it is shown (with the
/// sender of the events of its loop), then runs the loop, driven by `H`, until
/// [`TrayEvent::Close`].
fn run_loop<A, H>(
    area: A,
    tray: Arc<Tray>,
    runtime: Handle,
    started: &mpsc::Sender<Result<EventLoopProxy<TrayEvent>, String>>,
) where
    A: NotificationArea,
    H: From<TrayLoop<A>> + ApplicationHandler<TrayEvent>,
{
    let menu = TrayMenu::new(&tray);
    let icon = match area.create(menu.menu.clone(), app_icon()) {
        Ok(icon) => icon,
        Err(error) => {
            let _ = started.send(Err(error.to_string()));
            return;
        }
    };
    // the loop runs on this thread, which owns the icon and its window
    let event_loop = match EventLoop::<TrayEvent>::with_user_event()
        .with_any_thread(true)
        .build()
    {
        Ok(event_loop) => event_loop,
        Err(error) => {
            let _ = started.send(Err(error.to_string()));
            return;
        }
    };
    let _ = started.send(Ok(event_loop.create_proxy()));
    let mut handler = H::from(TrayLoop {
        area,
        tray,
        runtime,
        menu,
        icon: Some(icon),
    });
    let _ = event_loop.run_app(&mut handler);
}

#[cfg(test)]
mod tests {
    use std::mem::ManuallyDrop;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex, mpsc};
    use std::time::Duration;

    use crossbeam_channel::{Sender, unbounded};
    use d2r_app::testing::log_capture::captured;
    use d2r_test_tag::tag;
    use tracing::Level;
    use tray_icon::dpi::PhysicalPosition;
    use tray_icon::menu::{Menu, MenuEvent, MenuEventReceiver, MenuId};
    use tray_icon::{Icon, Rect, TrayIconEvent, TrayIconEventReceiver, TrayIconId};
    use winit::application::ApplicationHandler;
    use winit::event::WindowEvent;
    use winit::event_loop::ActiveEventLoop;
    use winit::window::WindowId;

    use super::{NotificationArea, ShownIcon, TrayEvent, TrayLoop, TrayMenu, app_icon, show_with};
    use crate::overlay_control::fakes::{FakeProgram, control};
    use crate::overlay_link::fakes::order_sent_by;
    use crate::tray::fakes::{FakeApp, FakeBrowser, tray, tray_with};
    use crate::tray::{Tray, TrayAction};
    use tempfile::TempDir;

    /// What the fake area saw: the texts and the ids of the items of the menu.
    type Shown = Vec<(String, MenuId)>;

    /// Where a test sends the events of the menu and of the icon of the fake area.
    struct Pending {
        menu: Sender<MenuEvent>,
        icon: Sender<TrayIconEvent>,
    }

    /// The texts of the menu when its icon was removed, none while it is shown.
    type Removed = Arc<Mutex<Option<Vec<String>>>>;

    /// An area that sends the menu it shows, gives the pending events, and notes the texts
    /// of the menu when its icon is removed; refused if `refused`.
    struct FakeArea {
        refused: bool,
        shown: mpsc::Sender<Shown>,
        menu_events: MenuEventReceiver,
        icon_events: TrayIconEventReceiver,
        removed: Removed,
    }

    /// The texts of the items of `menu`, `-` for a separator.
    fn texts(menu: &Menu) -> Vec<String> {
        menu.items()
            .iter()
            .map(|item| {
                item.as_menuitem()
                    .map_or("-".to_owned(), |item| item.text())
            })
            .collect()
    }

    /// The icon of the fake area, with its menu.
    struct FakeIcon {
        menu: Menu,
        removed: Removed,
    }

    impl Drop for FakeIcon {
        fn drop(&mut self) {
            *self.removed.lock().unwrap() = Some(texts(&self.menu));
        }
    }

    impl NotificationArea for FakeArea {
        type Icon = FakeIcon;

        fn create(&self, menu: Menu, _icon: Icon) -> Result<FakeIcon, tray_icon::Error> {
            if self.refused {
                return Err(tray_icon::Error::OsError(std::io::Error::other("no shell")));
            }
            let ids = menu
                .items()
                .iter()
                .map(|item| item.id().clone())
                .collect::<Vec<_>>();
            let items = texts(&menu).into_iter().zip(ids).collect();
            self.shown.send(items).unwrap();
            Ok(FakeIcon {
                menu,
                removed: Arc::clone(&self.removed),
            })
        }

        fn menu_events(&self) -> &MenuEventReceiver {
            &self.menu_events
        }

        fn icon_events(&self) -> &TrayIconEventReceiver {
            &self.icon_events
        }
    }

    /// A fake area, refused if `refused`, and what it will see.
    fn area(refused: bool) -> (FakeArea, mpsc::Receiver<Shown>, Pending, Removed) {
        let (shown, seen) = mpsc::channel();
        let ((menu, menu_events), (icon, icon_events)) = (unbounded(), unbounded());
        let removed = Removed::default();
        let area = FakeArea {
            refused,
            shown,
            menu_events,
            icon_events,
            removed: Arc::clone(&removed),
        };
        (area, seen, Pending { menu, icon }, removed)
    }

    /// The item `id` chosen in the menu.
    fn chosen(id: MenuId) -> TrayEvent {
        TrayEvent::Menu(MenuEvent { id })
    }

    /// Waits until `done` holds, five seconds at most.
    fn wait_until(done: impl Fn() -> bool) {
        (0..500)
            .take_while(|_| !done())
            .for_each(|_| std::thread::sleep(Duration::from_millis(10)));
        assert!(done(), "not done after five seconds");
    }

    /// The loop of the icon, which also receives an event of a window when it starts (the
    /// icon has none: no window of winit sends one).
    struct WithWindowEvent<A: NotificationArea>(TrayLoop<A>);

    impl<A: NotificationArea> From<TrayLoop<A>> for WithWindowEvent<A> {
        fn from(tray_loop: TrayLoop<A>) -> Self {
            WithWindowEvent(tray_loop)
        }
    }

    impl<A: NotificationArea> ApplicationHandler<TrayEvent> for WithWindowEvent<A> {
        fn resumed(&mut self, active: &ActiveEventLoop) {
            self.0.resumed(active);
            self.window_event(active, WindowId::dummy(), WindowEvent::Focused(true));
        }

        fn window_event(&mut self, active: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
            self.0.window_event(active, id, event);
        }

        fn user_event(&mut self, active: &ActiveEventLoop, event: TrayEvent) {
            self.0.user_event(active, event);
        }

        fn about_to_wait(&mut self, active: &ActiveEventLoop) {
            self.0.about_to_wait(active);
        }
    }

    /// [`super::show`] in `area`, its loop also receiving an event of a window, which the icon
    /// has not. The only way the tests show an icon: the coverage of a generic function is
    /// that of its best instantiation, which must therefore run every path.
    fn show(area: FakeArea, tray: Tray) -> ShownIcon {
        show_with::<_, WithWindowEvent<_>>(area, tray)
    }

    #[tag(unit)]
    #[test]
    fn the_icon_of_the_application_is_drawn_at_32_pixels() {
        // a valid icon: the pixels are as many as its side asks
        let _ = app_icon();
        assert_eq!(super::ICON_PIXELS.len(), 32 * 32 * 4);
    }

    #[tag(unit)]
    #[test]
    fn the_loop_ends_on_close_once_the_icon_is_removed() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let (fake, _seen, _, removed) = area(false);
        let browser = Arc::new(FakeBrowser::default());
        let (tray, _, _) = tray(FakeApp::default(), &browser, "127.0.0.1:18191");
        let menu = TrayMenu::new(&tray);
        let icon = fake.create(menu.menu.clone(), app_icon()).unwrap();
        let mut tray_loop = TrayLoop {
            area: fake,
            tray: Arc::new(tray),
            runtime: runtime.handle().clone(),
            menu,
            icon: Some(icon),
        };

        assert!(!tray_loop.handle(TrayEvent::Pointer));
        assert!(!tray_loop.handle(chosen(MenuId::new("unknown"))));
        assert_eq!(*removed.lock().unwrap(), None);
        assert!(tray_loop.handle(TrayEvent::Close));
        assert!(removed.lock().unwrap().is_some());
    }

    #[tag(unit)]
    #[test]
    fn the_commands_of_the_overlay_follow_its_state() {
        let data = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram::default());
        let overlay = Arc::new(control(&program, "127.0.0.1:18191", data.path()));
        let browser = Arc::default();
        let (tray, _, _) = tray_with(FakeApp::default(), &browser, overlay, "127.0.0.1:18191");
        let menu = TrayMenu::new(&tray);
        let items = menu.overlay.as_ref().unwrap();
        let enabled = || [&items.start, &items.stop, &items.settings].map(|item| item.is_enabled());
        assert_eq!(enabled(), [true, false, false]);

        tray.run(TrayAction::StartOverlay);
        menu.refresh(&tray);
        assert_eq!(enabled(), [false, true, true]);

        program.end(0);
        menu.refresh(&tray);
        assert_eq!(enabled(), [true, false, false]);
    }

    #[tag(unit)]
    #[test]
    fn without_the_program_of_the_overlay_the_menu_is_the_one_of_the_application_alone() {
        let browser = Arc::default();
        let (tray, _, _) = tray_with(FakeApp::default(), &browser, None, "127.0.0.1:18191");
        let menu = TrayMenu::new(&tray);
        assert_eq!(
            texts(&menu.menu),
            [
                "Open D2R Save Manager",
                "Back up now",
                "Rescan",
                "-",
                "Game not running",
                "No backup yet",
                "-",
                "Open the logs folder",
                "Quit",
            ]
        );
        assert_eq!(menu.action(menu.quit.id()), Some(TrayAction::Quit));
    }

    // a single test runs the loop: winit allows one event loop per process
    #[tag(unit)]
    #[test]
    fn the_menu_runs_its_actions_until_the_icon_is_dropped() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let _context = runtime.enter();

        // an area that refuses the icon: logged, no loop is started
        let (refusing, _, _, _) = area(true);
        let browser = Arc::new(FakeBrowser::default());
        let (menu, _, _) = tray(FakeApp::default(), &browser, "127.0.0.1:18191");
        let (refused, logs) = captured(|| show(refusing, menu));
        drop(refused);
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "Cannot show the icon in the notification area: no shell".to_owned()
            )]
        );

        // the icon, its menu, then its actions
        let (fake, seen, pending, removed) = area(false);
        let app = FakeApp {
            game_running: AtomicBool::new(true),
            ..FakeApp::default()
        };
        let data = TempDir::new().expect("temporary folder");
        let program = Arc::new(FakeProgram::default());
        let overlay = Arc::new(control(&program, "127.0.0.1:18191", data.path()));
        let (menu, app, quit) = tray_with(app, &browser, overlay, "127.0.0.1:18191");
        // not dropped if the test fails: a loop that would not end must not hold the test
        let shown = ManuallyDrop::new(show(fake, menu));
        let items = seen.recv_timeout(Duration::from_secs(5)).unwrap();
        let events = shown.running.as_ref().unwrap().0.clone();
        let texts: Vec<&str> = items.iter().map(|(text, _)| text.as_str()).collect();
        assert_eq!(
            texts,
            [
                "Open D2R Save Manager",
                "Back up now",
                "Rescan",
                "-",
                "Start the overlay",
                "Stop the overlay",
                "Overlay settings",
                "-",
                "Game running",
                "Overlay not running",
                "No backup yet",
                "-",
                "Open the logs folder",
                "Quit",
            ]
        );
        let id = |index: usize| items[index].1.clone();
        let asked = |what: &str| {
            let app = Arc::clone(&app);
            let what = what.to_owned();
            move || app.asked.lock().unwrap().iter().any(|asked| *asked == what)
        };

        events.send_event(chosen(id(0))).unwrap();
        wait_until(|| !browser.opened.lock().unwrap().is_empty());
        assert_eq!(*browser.opened.lock().unwrap(), ["http://127.0.0.1:18191/"]);
        // an item chosen in the menu of the area, read once the loop has handled its messages
        pending.menu.send(MenuEvent { id: id(1) }).unwrap();
        events.send_event(chosen(MenuId::new("elsewhere"))).unwrap();
        wait_until(asked("backup"));
        events.send_event(chosen(id(2))).unwrap();
        wait_until(asked("rescan"));
        events.send_event(chosen(id(12))).unwrap();
        wait_until(asked("logs"));
        // the overlay: started, then its orders
        events.send_event(chosen(id(4))).unwrap();
        wait_until(|| program.started() == 1);
        for (index, order) in [(6, "open-settings"), (5, "stop")] {
            let choose = || events.send_event(chosen(id(index))).unwrap();
            assert_eq!(order_sent_by(data.path(), choose), order);
        }
        // a status line or an unknown item does nothing
        events.send_event(chosen(id(8))).unwrap();
        events.send_event(chosen(id(9))).unwrap();
        events.send_event(chosen(MenuId::new("unknown"))).unwrap();
        // the pointer on the icon reads the status again, in the language of the interface
        app.asked.lock().unwrap().clear();
        app.french.store(true, Ordering::SeqCst);
        let entered = TrayIconEvent::Enter {
            id: TrayIconId::new("icon"),
            position: PhysicalPosition::new(0.0, 0.0),
            rect: Rect::default(),
        };
        pending.icon.send(entered).unwrap();
        events.send_event(chosen(MenuId::new("elsewhere"))).unwrap();
        wait_until(asked("status"));
        // Quit waits for the end of the overlay
        program.end(0);
        events.send_event(chosen(id(13))).unwrap();
        wait_until(|| quit.load(Ordering::SeqCst));
        assert_eq!(*app.asked.lock().unwrap(), ["status"]);
        assert_eq!(*removed.lock().unwrap(), None);

        drop(ManuallyDrop::into_inner(shown));
        assert_eq!(
            *removed.lock().unwrap(),
            Some(
                [
                    "Ouvrir D2R Save Manager",
                    "Faire un backup maintenant",
                    "Rescanner",
                    "-",
                    "Lancer l'overlay",
                    "Arrêter l'overlay",
                    "Réglages de l'overlay",
                    "-",
                    "Jeu lancé",
                    "Overlay lancé",
                    "Aucun backup",
                    "-",
                    "Ouvrir le dossier des journaux",
                    "Quitter",
                ]
                .map(str::to_owned)
                .to_vec()
            )
        );
        assert!(events.send_event(TrayEvent::Pointer).is_err());

        // a second loop cannot be started in the process: logged, the icon goes away
        let (again, _seen, _, removed_again) = area(false);
        let (menu, _, _) = tray(FakeApp::default(), &browser, "127.0.0.1:18191");
        let (second, logs) = captured(|| show(again, menu));
        drop(second);
        assert_eq!(logs.len(), 1, "{logs:?}");
        assert!(
            logs[0]
                .1
                .starts_with("Cannot show the icon in the notification area: "),
            "{logs:?}"
        );
        assert!(removed_again.lock().unwrap().is_some());
    }
}
