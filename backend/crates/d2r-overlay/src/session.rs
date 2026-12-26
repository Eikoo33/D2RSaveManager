//! The windows of the overlay from their creation to their end: which ones are created, in which
//! order, and what each event does to them. It only makes gestures on a [`System`], which the
//! real windows implement in [`crate::native`].

use std::time::{Duration, Instant};

use d2r_app::settings::overlay_shortcut::OverlayShortcut;
use global_hotkey::hotkey::HotKey;
use tao::dpi::{LogicalSize, PhysicalPosition};
use tao::event::WindowEvent;
use tao::event_loop::ControlFlow as LoopFlow;

use crate::event;
use crate::look::{self, PageLook, WindowLook};
use crate::overlay::{CardId, Event, Foreground, Window};
use crate::placement::{Place, Places, Screen};
use crate::shell::{Failure, OverlayWindows, Shell};
use crate::shortcut::Shortcut;
use crate::startup::Launch;
use crate::view::View;

/// The gestures on the windows, one call of the system each. None of them decides anything.
pub(crate) trait System {
    /// What the event loop gives at each event, needed to create a window.
    type Target;
    /// A window, closed once dropped.
    type Window;
    /// What tells a window from the others.
    type Id: PartialEq;
    /// The page of a window, closed once dropped.
    type Page;
    /// The shortcut, taken until dropped.
    type Shortcut;

    /// The main screen, none if there is no screen.
    fn screen(&self, target: &Self::Target) -> Option<Screen>;

    /// Creates a window.
    fn window(&self, target: &Self::Target, look: WindowLook) -> Result<Self::Window, Failure>;

    fn id(&self, window: &Self::Window) -> Self::Id;

    /// Creates the page of `window`.
    fn page(&mut self, window: &Self::Window, look: PageLook) -> Result<Self::Page, Failure>;

    /// Lets the mouse go through `window`.
    fn let_mouse_through(&self, window: &Self::Window) -> Result<(), Failure>;

    /// Whether `page` receives the mouse and the keyboard.
    fn enable(&self, page: &Self::Page, enabled: bool);

    /// Makes `window` refuse to be activated by a click. False when Windows refuses the change.
    fn never_activate(&self, window: &Self::Window) -> bool;

    /// Takes the shortcut `key` from the system.
    fn take_shortcut(&self, key: HotKey) -> Result<Self::Shortcut, global_hotkey::Error>;

    fn show(&self, window: &Self::Window);

    fn hide(&self, window: &Self::Window);

    /// Puts `window` in the foreground. False when Windows refuses.
    fn bring_to_front(&self, window: &Self::Window) -> bool;

    /// Gives the keyboard of its window to `page`.
    fn give_keyboard(&self, page: &Self::Page) -> Result<(), Failure>;

    fn load(&self, page: &Self::Page, address: &str) -> Result<(), Failure>;

    /// Runs `script` in `page`.
    fn run_script(&self, page: &Self::Page, script: &str) -> Result<(), Failure>;

    fn resize(&self, window: &Self::Window, size: LogicalSize<f64>);

    /// Moves the top left corner of `window`, without activating it.
    fn move_to(&self, window: &Self::Window, corner: PhysicalPosition<i32>);

    /// Puts `window` above the other ones, without activating it.
    fn raise(&self, window: &Self::Window);

    fn now(&self) -> Instant;

    /// The handle of `window` in Windows.
    fn handle(&self, window: &Self::Window) -> isize;

    /// The handle of the window in the foreground, none for an instant while it changes. Nothing
    /// else is asked about this window, which can be the one of the game.
    fn foreground(&self) -> Option<isize>;
}

/// The pause between two looks at the foreground while the panel is open.
const LOOK_PAUSE: Duration = Duration::from_millis(100);

/// What the event loop says.
pub(crate) enum Happened<'a, Id> {
    /// An event of the overlay: the shortcut or a message of a page.
    Event(Event),
    /// What the system says of the window of this identifier.
    OfWindow(Id, WindowEvent<'a>),
    /// Anything else.
    Other,
}

/// The overlay and its windows.
pub(crate) struct Session<S: System> {
    shell: Shell,
    windows: Windows<S>,
}

impl<S: System> Session<S> {
    /// Creates the windows of the overlay `launch`. The band and its button are visible at once
    /// if `visible`, and so is a card at its opening. The shortcut waits for the settings
    /// ([`Event::ShortcutChosen`]). Fails without a screen, or if a window cannot be created.
    pub(crate) fn start(
        mut system: S,
        target: &S::Target,
        launch: &Launch,
        visible: bool,
    ) -> Result<Session<S>, Failure> {
        let interface_url = &launch.interface_url;
        let screen = system.screen(target).ok_or("no main screen")?;
        let places = Places::on(screen);
        let window = |system: &S, place: Place, visible: bool, focusable: bool| {
            let look = WindowLook::at(place, screen.scale_factor, visible, focusable);
            system.window(target, look)
        };

        // created visible: shown later, a window would be activated by `tao`
        let band = window(&system, places.band, visible, false)?;
        system.let_mouse_through(&band)?;
        let address = View::Band.address(interface_url);
        let look = PageLook::of(Window::Band, &address, interface_url);
        let page = system.page(&band, look)?;
        let band = Surface { page, window: band };
        system.enable(&band.page, false);
        let button = window(&system, places.button, visible, false)?;
        for window in [&band.window, &button] {
            system
                .never_activate(window)
                .then_some(())
                .ok_or("a window of the band can take the keyboard")?;
        }
        let panel = window(&system, places.panel, false, true)?;
        let address = View::Search.address(interface_url);
        let look = PageLook::of(Window::Panel, &address, interface_url);
        let page = system.page(&panel, look)?;
        let panel = Surface {
            page,
            window: panel,
        };

        Ok(Session {
            shell: Shell::start(interface_url, &places),
            windows: Windows {
                cards: vec![],
                panel,
                band,
                button,
                interface_url: interface_url.clone(),
                places,
                scale_factor: screen.scale_factor,
                visible,
                next_look: None,
                shortcut: Shortcut::none(),
                system,
            },
        })
    }

    /// Does what `happened` asks to the windows, looks at the foreground when it is time to, and
    /// says whether the loop goes on and when it wakes up by itself.
    pub(crate) fn follow(&mut self, happened: Happened<'_, S::Id>, target: &S::Target) -> LoopFlow {
        let event = match happened {
            Happened::Event(event) => Some(event),
            Happened::OfWindow(id, event) => {
                let on_button = id == self.windows.system.id(&self.windows.button);
                event::of_window(on_button, &event)
            }
            Happened::Other => None,
        };
        let seen = self.windows.foreground().map(Event::Foreground);
        let mut windows = OnTarget {
            windows: &mut self.windows,
            target,
        };
        for event in event.into_iter().chain(seen) {
            if self.shell.handle(event, &mut windows).is_break() {
                return LoopFlow::Exit;
            }
        }
        self.windows
            .next_look
            .map_or(LoopFlow::Wait, LoopFlow::WaitUntil)
    }
}

/// A window and its page, which is closed first.
struct Surface<S: System> {
    page: S::Page,
    window: S::Window,
}

/// The windows, then the system that they come from, closed after them.
struct Windows<S: System> {
    /// The cards, the oldest window first.
    cards: Vec<(CardId, Surface<S>)>,
    panel: Surface<S>,
    /// Kept open: no command changes it.
    band: Surface<S>,
    button: S::Window,
    interface_url: String,
    places: Places,
    /// Physical pixels per logical pixel of the main screen.
    scale_factor: f64,
    /// Whether a card is visible at its opening.
    visible: bool,
    /// When to look at the foreground, only while the panel is shown.
    next_look: Option<Instant>,
    shortcut: Shortcut<S::Shortcut>,
    system: S,
}

impl<S: System> Windows<S> {
    /// The window in the foreground, none when it is not time to look.
    fn foreground(&mut self) -> Option<Foreground> {
        let now = self.system.now();
        self.next_look.filter(|at| *at <= now)?;
        self.next_look = Some(now + LOOK_PAUSE);
        let Some(foreground) = self.system.foreground() else {
            return Some(Foreground::None);
        };
        let cards = self.cards.iter().map(|(_, card)| &card.window);
        let mut ours = [&self.band.window, &self.button, &self.panel.window]
            .into_iter()
            .chain(cards);
        if ours.any(|window| self.system.handle(window) == foreground) {
            Some(Foreground::Overlay)
        } else {
            Some(Foreground::Other)
        }
    }

    /// Puts the open panel in the foreground when `card` has it. Closing the card would give the
    /// keyboard to any window, and hiding the panel would leave it to a pinned card. A hidden
    /// panel is left alone: it would keep the keyboard from the game.
    fn take_keyboard_back(&self, card: &Surface<S>) {
        let system = &self.system;
        let panel_shown = self.next_look.is_some();
        let held = system.foreground() == Some(system.handle(&card.window));
        if panel_shown && held && !system.bring_to_front(&self.panel.window) {
            tracing::warn!("Windows left the keyboard to a card of the overlay");
        }
    }

    /// Does `gesture` on the window of `card`, unless it could not be created.
    fn on_card(&self, card: CardId, gesture: impl Fn(&Self, &Surface<S>)) {
        for (_, surface) in self.cards.iter().filter(|(id, _)| *id == card) {
            gesture(self, surface);
        }
    }
}

/// The windows during an event of the loop, which `target` belongs to: a window can only be
/// created with it.
struct OnTarget<'a, S: System> {
    windows: &'a mut Windows<S>,
    target: &'a S::Target,
}

impl<S: System> OverlayWindows for OnTarget<'_, S> {
    fn show_panel(&mut self) -> Result<bool, Failure> {
        self.windows.next_look = Some(self.windows.system.now() + LOOK_PAUSE);
        let Windows { panel, system, .. } = &*self.windows;
        system.show(&panel.window);
        let given = system.bring_to_front(&panel.window);
        system.give_keyboard(&panel.page)?;
        Ok(given)
    }

    fn hide_panel(&mut self) {
        for (_, card) in &self.windows.cards {
            self.windows.take_keyboard_back(card);
        }
        self.windows.next_look = None;
        self.windows.system.hide(&self.windows.panel.window);
    }

    fn load_in_panel(&mut self, address: &str) -> Result<(), Failure> {
        self.windows.system.load(&self.windows.panel.page, address)
    }

    /// The window is created with its card and removed with it: `tao` shows a new window
    /// without activating it, but activates one that it shows again, which would take the
    /// keyboard from the search.
    fn show_card(&mut self, card: CardId, address: &str, place: Place) -> Result<(), Failure> {
        let Windows {
            cards,
            interface_url,
            scale_factor,
            visible,
            system,
            ..
        } = &mut *self.windows;
        let look = WindowLook::at(place, *scale_factor, *visible, false);
        let window = system.window(self.target, look)?;
        system
            .never_activate(&window)
            .then_some(())
            .ok_or("a card can take the keyboard")?;
        let look = PageLook::of(Window::Card(card), address, interface_url);
        let page = system.page(&window, look)?;
        cards.push((card, Surface { page, window }));
        Ok(())
    }

    fn load_in_card(&mut self, card: CardId, address: &str) -> Result<(), Failure> {
        let Windows { cards, system, .. } = &*self.windows;
        cards
            .iter()
            .filter(|(id, _)| *id == card)
            .try_for_each(|(_, card)| system.load(&card.page, address))
    }

    fn raise_card(&mut self, card: CardId) {
        self.windows
            .on_card(card, |windows, card| windows.system.raise(&card.window));
    }

    fn move_card(&mut self, card: CardId, left: f64, top: f64) {
        let corner = look::corner(left, top, self.windows.scale_factor);
        self.windows.on_card(card, |windows, card| {
            windows.system.move_to(&card.window, corner);
        });
    }

    fn freeze_card(&mut self, card: CardId, frozen: bool) {
        self.windows.on_card(card, |windows, card| {
            windows.system.enable(&card.page, !frozen);
        });
    }

    fn close_card(&mut self, card: CardId) {
        self.windows.on_card(card, Windows::take_keyboard_back);
        self.windows.cards.retain(|(id, _)| *id != card);
    }

    fn resize_panel(&mut self, height: f64) {
        let Windows {
            panel,
            places,
            system,
            ..
        } = &*self.windows;
        let size = LogicalSize::new(places.panel.width, height);
        system.resize(&panel.window, size);
    }

    fn resize_card(&mut self, card: CardId, height: f64) {
        let size = LogicalSize::new(self.windows.places.card.width, height);
        self.windows.on_card(card, |windows, card| {
            windows.system.resize(&card.window, size);
        });
    }

    fn take_shortcut(&mut self, wanted: OverlayShortcut) -> bool {
        let Windows {
            shortcut, system, ..
        } = &mut *self.windows;
        shortcut.follow(wanted, |key| system.take_shortcut(key))
    }

    /// The order is lost when the page is not loaded yet: the page asks for it once it is.
    fn tell_shortcut(&mut self) -> Result<(), Failure> {
        let Windows {
            panel,
            shortcut,
            system,
            ..
        } = &*self.windows;
        let order = shortcut.order();
        system.run_script(
            &panel.page,
            &format!("window.overlayShell?.receive({order})"),
        )
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::num::NonZeroU32;
    use std::path::PathBuf;
    use std::rc::Rc;
    use std::sync::LazyLock;
    use std::time::{Duration, Instant};

    use d2r_app::settings::overlay_shortcut::OverlayShortcut;
    use d2r_app::testing::log_capture::{Logged, captured};
    use global_hotkey::hotkey::HotKey;
    use tao::dpi::{LogicalSize, PhysicalPosition};
    use tao::event::{ElementState, MouseButton, WindowEvent};
    use tao::event_loop::ControlFlow;
    use tracing::Level;

    use super::{Happened, LOOK_PAUSE, Session, System};
    use crate::look::{PageLook, WindowLook};
    use crate::overlay::{CardId, Event, TrayOrder, Window};
    use crate::page_message::PageMessage;
    use crate::placement::Screen;
    use crate::shell::Failure;
    use crate::startup::Launch;
    use crate::win32::samples::mouse;

    /// The gestures made, in their order.
    #[derive(Clone, Default)]
    struct Gestures(Rc<RefCell<Vec<String>>>);

    impl Gestures {
        fn add(&self, gesture: String) {
            self.0.borrow_mut().push(gesture);
        }

        /// The gestures made since the last call.
        fn taken(&self) -> Vec<String> {
            self.0.take()
        }
    }

    /// A window, a page or the shortcut, whose end is a gesture.
    struct Part {
        name: String,
        gestures: Gestures,
    }

    impl Drop for Part {
        fn drop(&mut self) {
            self.gestures.add(format!("end of {}", self.name));
        }
    }

    /// The windows of the overlay, in the order of their creation.
    /// Each card then has a name of its own, `card 0` for the first one.
    const NAMES: [&str; 3] = ["the band", "the button", "the panel"];

    /// The handle of the first card: see [`FakeSystem::handle`].
    const FIRST_CARD: isize = 3;

    /// The time when the tests start.
    fn start() -> Instant {
        static START: LazyLock<Instant> = LazyLock::new(Instant::now);
        *START
    }

    /// A system without windows, that notes its gestures. The gesture `refused` fails.
    #[derive(Default)]
    struct FakeSystem {
        gestures: Gestures,
        refused: &'static str,
        created: Cell<usize>,
        /// The time since [`start`].
        elapsed: Cell<Duration>,
        /// The handle of the window in the foreground: see [`FakeSystem::handle`].
        foreground: Cell<Option<isize>>,
    }

    impl FakeSystem {
        /// Notes `gesture`: whether it succeeds.
        fn done(&self, gesture: &str) -> bool {
            self.gestures.add(gesture.to_owned());
            gesture != self.refused
        }

        /// Notes `gesture`, which fails if it is refused.
        fn tried(&self, gesture: &str) -> Result<(), Failure> {
            self.done(gesture).then_some(()).ok_or("refused".into())
        }

        fn part(&self, name: String) -> Part {
            Part {
                name,
                gestures: self.gestures.clone(),
            }
        }
    }

    impl System for FakeSystem {
        type Target = Option<Screen>;
        type Window = Part;
        type Id = String;
        type Page = Part;
        type Shortcut = Part;

        fn screen(&self, target: &Option<Screen>) -> Option<Screen> {
            *target
        }

        /// The gesture says the physical place of the window, and whether it can be seen and
        /// take the keyboard.
        fn window(&self, _: &Option<Screen>, look: WindowLook) -> Result<Part, Failure> {
            let window = look.attributes.window;
            let PhysicalPosition { x, y } = window.position.unwrap().to_physical::<i32>(1.0);
            let LogicalSize { width, height } = window.inner_size.unwrap().to_logical::<f64>(1.0);
            let rank = self.created.replace(self.created.get() + 1);
            let name = match NAMES.get(rank) {
                Some(name) => (*name).to_owned(),
                None => format!("card {}", rank - NAMES.len()),
            };
            let seen = if window.visible { "visible" } else { "hidden" };
            let keyboard = if window.focusable { ", focusable" } else { "" };
            self.tried(&format!(
                "create {name} at {x}, {y}, {width} x {height}, {seen}{keyboard}"
            ))?;
            Ok(self.part(name))
        }

        fn id(&self, window: &Part) -> String {
            window.name.clone()
        }

        /// The gesture says what a message of the page gives, hence its sender.
        fn page(&mut self, window: &Part, look: PageLook) -> Result<Part, Failure> {
            assert!(look.gate.may_load(&look.address));
            let mut sent = None;
            look.gate
                .received(r#"{"type":"fold"}"#, |event| sent = Some(event));
            let name = format!("the page of {}", window.name);
            self.tried(&format!(
                "create {name}, {:?}: {}",
                sent.unwrap(),
                look.address
            ))?;
            Ok(self.part(name))
        }

        fn let_mouse_through(&self, window: &Part) -> Result<(), Failure> {
            self.tried(&format!("let the mouse through {}", window.name))
        }

        fn enable(&self, page: &Part, enabled: bool) {
            let gesture = if enabled { "enable" } else { "disable" };
            self.done(&format!("{gesture} {}", page.name));
        }

        fn never_activate(&self, window: &Part) -> bool {
            self.done(&format!("never activate {}", window.name))
        }

        fn take_shortcut(&self, key: HotKey) -> Result<Part, global_hotkey::Error> {
            self.done(&format!("take the shortcut {key}"))
                .then(|| self.part(format!("the shortcut {key}")))
                .ok_or(global_hotkey::Error::FailedToRegister("no".to_owned()))
        }

        fn show(&self, window: &Part) {
            self.done(&format!("show {}", window.name));
        }

        fn hide(&self, window: &Part) {
            self.done(&format!("hide {}", window.name));
        }

        fn bring_to_front(&self, window: &Part) -> bool {
            self.done(&format!("bring {} to the front", window.name))
        }

        fn give_keyboard(&self, page: &Part) -> Result<(), Failure> {
            self.tried(&format!("give the keyboard to {}", page.name))
        }

        fn load(&self, page: &Part, address: &str) -> Result<(), Failure> {
            self.tried(&format!("load in {}: {address}", page.name))
        }

        fn run_script(&self, page: &Part, script: &str) -> Result<(), Failure> {
            self.tried(&format!("run in {}: {script}", page.name))
        }

        fn resize(&self, window: &Part, size: LogicalSize<f64>) {
            let LogicalSize { width, height } = size;
            self.done(&format!("resize {} to {width} x {height}", window.name));
        }

        fn move_to(&self, window: &Part, corner: PhysicalPosition<i32>) {
            let PhysicalPosition { x, y } = corner;
            self.done(&format!("move {} to {x}, {y}", window.name));
        }

        fn raise(&self, window: &Part) {
            self.done(&format!("raise {}", window.name));
        }

        fn now(&self) -> Instant {
            start() + self.elapsed.get()
        }

        /// The rank of the window: in [`NAMES`], then in the order of the cards.
        fn handle(&self, window: &Part) -> isize {
            match window.name.strip_prefix("card ") {
                Some(rank) => FIRST_CARD + rank.parse::<isize>().unwrap(),
                None => {
                    let rank = NAMES.iter().position(|name| *name == window.name);
                    rank.unwrap().try_into().unwrap()
                }
            }
        }

        fn foreground(&self) -> Option<isize> {
            self.foreground.get()
        }
    }

    const CREATE_BAND: &str = "create the band at 886, 0, 148 x 26, visible";
    const CREATE_BAND_PAGE: &str = "create the page of the band, Page(Band, Fold): \
                                    http://127.0.0.1:8080/overlay.html#/band";
    const CREATE_BUTTON: &str = "create the button at 940, 0, 40 x 26, visible";
    const CREATE_PANEL: &str = "create the panel at 640, 26, 640 x 544, hidden, focusable";
    const CREATE_PANEL_PAGE: &str = "create the page of the panel, Page(Panel, Fold): \
                                     http://127.0.0.1:8080/overlay.html#/panel";
    const CREATE_CARD: &str = "create card 0 at 1296, 60, 304 x 728, visible";
    const NEVER_ACTIVATE_CARD: &str = "never activate card 0";
    const CREATE_CARD_PAGE: &str = "create the page of card 0, Page(Card(CardId(0)), Fold): \
                                    http://127.0.0.1:8080/overlay.html#/card/7";
    const SHOW_PANEL: [&str; 3] = [
        "show the panel",
        "bring the panel to the front",
        "give the keyboard to the page of the panel",
    ];

    const SCREEN: Screen = Screen {
        width: 1920,
        height: 1080,
        scale_factor: 1.0,
    };

    /// The session started on `screen` where the gesture `refused` fails, with its gestures.
    fn started_on(
        screen: Option<Screen>,
        visible: bool,
        refused: &'static str,
    ) -> (Result<Session<FakeSystem>, Failure>, Gestures) {
        let system = FakeSystem {
            refused,
            ..FakeSystem::default()
        };
        let gestures = system.gestures.clone();
        let launch = Launch {
            interface_url: "http://127.0.0.1:8080/".to_owned(),
            webview_dir: PathBuf::new(),
            data_dir: PathBuf::new(),
        };
        (Session::start(system, &screen, &launch, visible), gestures)
    }

    /// A session started, whose gestures of the start are forgotten.
    fn started(refused: &'static str) -> (Session<FakeSystem>, Gestures) {
        let (session, gestures) = started_on(Some(SCREEN), true, refused);
        gestures.taken();
        (session.expect("the windows"), gestures)
    }

    /// Follows `events`, none of which stops the loop.
    fn follow(session: &mut Session<FakeSystem>, events: &[Event]) {
        for event in events {
            let flow = session.follow(Happened::Event(event.clone()), &Some(SCREEN));
            assert_ne!(flow, ControlFlow::Exit);
        }
    }

    /// The gestures that `events` ask to a session just started, where the gesture `refused`
    /// fails, and what is logged meanwhile.
    fn after(refused: &'static str, events: &[Event]) -> (Vec<String>, Vec<Logged>) {
        let (mut session, gestures) = started(refused);
        let ((), logs) = captured(|| follow(&mut session, events));
        (gestures.taken(), logs)
    }

    fn open_card(id: &str) -> Event {
        Event::Page(Window::Panel, PageMessage::OpenCard(id.to_owned()))
    }

    fn shortcut_chosen(text: &str) -> Event {
        Event::ShortcutChosen(OverlayShortcut::parse(text).unwrap())
    }

    /// The gesture that tells the page of the panel the shortcut `listened` to and the one
    /// `refused`, in JSON.
    fn told(listened: &str, refused: &str) -> String {
        format!(
            "run in the page of the panel: window.overlayShell?.receive(\
             {{\"listened\":{listened},\"refused\":{refused},\"type\":\"shortcut\"}})"
        )
    }

    const CARD: Window = Window::Card(CardId(0));

    /// The message of the first card.
    fn from_card(message: PageMessage) -> Event {
        Event::Page(CARD, message)
    }

    fn height(window: Window, height: u32) -> Event {
        let height = NonZeroU32::new(height).unwrap();
        Event::Page(window, PageMessage::ContentHeight(height))
    }

    #[test]
    fn the_windows_are_created_in_order_and_the_shortcut_waits_for_the_settings() {
        let ((session, gestures), logs) = captured(|| started_on(Some(SCREEN), true, ""));
        assert!(session.is_ok());
        assert_eq!(
            gestures.taken(),
            [
                CREATE_BAND,
                "let the mouse through the band",
                CREATE_BAND_PAGE,
                "disable the page of the band",
                CREATE_BUTTON,
                "never activate the band",
                "never activate the button",
                CREATE_PANEL,
                CREATE_PANEL_PAGE,
            ]
        );
        let started = "Overlay started on http://127.0.0.1:8080/";
        assert_eq!(logs, [(Level::INFO, started.to_owned())]);
    }

    #[test]
    fn the_windows_follow_the_scale_of_the_screen() {
        let screen = Some(Screen {
            width: 3840,
            height: 2160,
            scale_factor: 1.5,
        });
        let (session, gestures) = started_on(screen, true, "");
        follow(
            &mut session.unwrap(),
            &[Event::ShortcutPressed, open_card("7")],
        );
        let gestures = gestures.taken();
        for created in [
            "create the band at 1809, 0, 148 x 26, visible",
            "create the button at 1890, 0, 40 x 26, visible",
            "create the panel at 1440, 39, 640 x 544, hidden, focusable",
            "create card 0 at 2424, 90, 304 x 728, visible",
        ] {
            assert!(
                gestures.iter().any(|gesture| gesture == created),
                "{gestures:?}"
            );
        }
    }

    #[test]
    fn windows_that_must_not_be_seen_are_all_created_hidden() {
        let (session, gestures) = started_on(Some(SCREEN), false, "");
        follow(
            &mut session.unwrap(),
            &[Event::ShortcutPressed, open_card("7")],
        );
        let gestures = gestures.taken();
        let hidden = |gesture: &&String| gesture.contains(", hidden");
        assert_eq!(gestures.iter().filter(hidden).count(), 4, "{gestures:?}");
    }

    #[test]
    fn without_a_screen_no_window_is_created() {
        let (session, gestures) = started_on(None, true, "");
        assert_eq!(session.err().unwrap().to_string(), "no main screen");
        assert_eq!(gestures.taken(), Vec::<String>::new());
    }

    #[test]
    fn a_window_that_cannot_be_created_stops_the_start() {
        let activated = "a window of the band can take the keyboard";
        for (gesture, reason) in [
            (CREATE_BAND, "refused"),
            ("let the mouse through the band", "refused"),
            (CREATE_BAND_PAGE, "refused"),
            (CREATE_BUTTON, "refused"),
            ("never activate the band", activated),
            ("never activate the button", activated),
            (CREATE_PANEL, "refused"),
            (CREATE_PANEL_PAGE, "refused"),
        ] {
            let (session, gestures) = started_on(Some(SCREEN), true, gesture);
            assert_eq!(session.err().expect(gesture).to_string(), reason);
            let made = gestures.taken();
            // then the windows already created are closed
            let last = made.iter().rfind(|made| !made.starts_with("end of "));
            assert_eq!(last.map(String::as_str), Some(gesture));
        }
    }

    #[test]
    fn the_shortcut_of_the_settings_is_taken_then_told_to_the_page_of_the_panel() {
        let ask = Event::Page(Window::Panel, PageMessage::AskShortcut);
        let events = [
            shortcut_chosen("Ctrl+Space"),
            // the next reading of the settings
            shortcut_chosen("Ctrl+Space"),
            ask,
            shortcut_chosen("Alt+F5"),
        ];
        let (gestures, logs) = after("", &events);
        assert_eq!(
            gestures,
            [
                "take the shortcut control+Space",
                &told(r#""Ctrl+Space""#, "null"),
                &told(r#""Ctrl+Space""#, "null"),
                "take the shortcut alt+F5",
                "end of the shortcut control+Space",
                &told(r#""Alt+F5""#, "null"),
            ]
        );
        assert_eq!(logs.len(), 2, "{logs:?}");
    }

    #[test]
    fn a_shortcut_refused_leaves_the_former_one_and_the_page_knows_both() {
        let events = [shortcut_chosen("Ctrl+Space"), shortcut_chosen("Alt+F5")];
        let (gestures, logs) = after("take the shortcut alt+F5", &events);
        assert_eq!(
            gestures[2..],
            [
                "take the shortcut alt+F5",
                &told(r#""Ctrl+Space""#, r#""Alt+F5""#),
            ]
        );
        assert_eq!(logs.len(), 2, "{logs:?}");
        assert_eq!(logs[1].0, Level::WARN);
    }

    #[test]
    fn the_opening_shows_the_panel_then_gives_it_the_keyboard() {
        let (gestures, logs) = after("", &[Event::ShortcutPressed]);
        assert_eq!(gestures, SHOW_PANEL);
        assert_eq!(logs, []);
    }

    #[test]
    fn a_panel_kept_out_of_the_foreground_is_shown_and_its_page_waits_for_the_keyboard() {
        let (gestures, logs) = after("bring the panel to the front", &[Event::ShortcutPressed]);
        assert_eq!(gestures, SHOW_PANEL);
        assert_eq!(logs.len(), 1, "{logs:?}");
        assert_eq!(logs[0].0, Level::WARN);
    }

    #[test]
    fn a_page_that_cannot_have_the_keyboard_is_a_failure_of_the_opening() {
        let refused = "give the keyboard to the page of the panel";
        let (gestures, logs) = after(refused, &[Event::ShortcutPressed]);
        assert_eq!(gestures, SHOW_PANEL);
        let failure = "Cannot show the panel of the overlay: refused";
        assert_eq!(logs, [(Level::ERROR, failure.to_owned())]);
    }

    #[test]
    fn the_panel_changes_its_view_and_its_height_then_hides() {
        let (gestures, _) = after(
            "",
            &[
                Event::ShortcutPressed,
                Event::Page(Window::Panel, PageMessage::OpenSettings),
                height(Window::Panel, 300),
                Event::ShortcutPressed,
            ],
        );
        assert_eq!(
            gestures[3..],
            [
                "load in the page of the panel: http://127.0.0.1:8080/overlay.html#/settings",
                "resize the panel to 640 x 300",
                "hide the panel",
            ]
        );
    }

    #[test]
    fn a_card_is_created_at_its_opening_and_ends_with_its_page_first() {
        let events = [
            Event::ShortcutPressed,
            open_card("7"),
            height(CARD, 200),
            from_card(PageMessage::CloseCard),
            open_card("7"),
        ];
        let (gestures, _) = after("", &events);
        assert_eq!(
            gestures[3..],
            [
                CREATE_CARD,
                NEVER_ACTIVATE_CARD,
                CREATE_CARD_PAGE,
                "resize card 0 to 304 x 200",
                "end of the page of card 0",
                "end of card 0",
                "create card 1 at 1296, 60, 304 x 728, visible",
                "never activate card 1",
                "create the page of card 1, Page(Card(CardId(1)), Fold): \
                 http://127.0.0.1:8080/overlay.html#/card/7",
            ]
        );
    }

    #[test]
    fn a_second_card_replaces_the_first_in_its_window() {
        let events = [Event::ShortcutPressed, open_card("7"), open_card("8")];
        let (gestures, _) = after("", &events);
        assert_eq!(
            gestures[6..],
            [
                "raise card 0",
                "load in the page of card 0: http://127.0.0.1:8080/overlay.html#/card/8",
            ]
        );
    }

    #[test]
    fn a_pinned_card_keeps_its_window_and_the_next_one_has_its_own() {
        let events = [
            Event::ShortcutPressed,
            open_card("7"),
            from_card(PageMessage::PinCard),
            open_card("8"),
            Event::ShortcutPressed,
            Event::ShortcutPressed,
        ];
        let (gestures, logs) = after("", &events);
        assert_eq!(
            gestures[6..],
            [
                "load in the page of card 0: http://127.0.0.1:8080/overlay.html#/card/7/pinned",
                "create card 1 at 1616, 60, 304 x 728, visible",
                "never activate card 1",
                "create the page of card 1, Page(Card(CardId(1)), Fold): \
                 http://127.0.0.1:8080/overlay.html#/card/8",
                "disable the page of card 0",
                "end of the page of card 1",
                "end of card 1",
                "hide the panel",
                "enable the page of card 0",
                "show the panel",
                "bring the panel to the front",
                "give the keyboard to the page of the panel",
            ]
        );
        assert_eq!(logs, []);
    }

    #[test]
    fn a_card_moves_in_the_physical_pixels_of_the_screen() {
        let screen = Some(Screen {
            width: 3840,
            height: 2160,
            scale_factor: 1.5,
        });
        let (session, gestures) = started_on(screen, true, "");
        let mut session = session.unwrap();
        follow(
            &mut session,
            &[
                Event::ShortcutPressed,
                open_card("7"),
                from_card(PageMessage::GrabCard),
                from_card(PageMessage::MoveCard(-16, 41)),
            ],
        );
        let made = gestures.taken();
        // 1616 - 16 and 60 + 41 logical pixels
        assert_eq!(
            made[made.len() - 2..],
            ["raise card 0", "move card 0 to 2400, 152"]
        );
    }

    /// Windows would give the keyboard to any window once the card closes, and a pinned card
    /// would keep it once the panel is hidden: the panel takes it back first.
    #[test]
    fn the_keyboard_held_by_a_card_goes_back_to_the_panel_first() {
        let pin = from_card(PageMessage::PinCard);
        let close = from_card(PageMessage::CloseCard);
        let front = "bring the panel to the front";
        for (events, made) in [
            (
                &[close][..],
                &[front, "end of the page of card 0", "end of card 0"][..],
            ),
            (
                &[Event::ShortcutPressed],
                &[
                    front,
                    "end of the page of card 0",
                    "end of card 0",
                    "hide the panel",
                ],
            ),
            (
                &[pin, Event::ShortcutPressed],
                &[
                    "load in the page of card 0: http://127.0.0.1:8080/overlay.html#/card/7/pinned",
                    "disable the page of card 0",
                    front,
                    "hide the panel",
                ],
            ),
        ] {
            let (mut session, gestures) = started("");
            follow(&mut session, &[Event::ShortcutPressed, open_card("7")]);
            gestures.taken();
            session.windows.system.foreground.set(Some(FIRST_CARD));
            let ((), logs) = captured(|| follow(&mut session, events));
            assert_eq!(gestures.taken(), made);
            assert_eq!(logs, []);
        }
    }

    /// The panel is hidden: in the foreground, it would keep the keyboard from the game.
    #[test]
    fn a_card_that_closes_while_the_overlay_is_folded_leaves_the_panel_alone() {
        let (mut session, gestures) = started("");
        follow(
            &mut session,
            &[
                Event::ShortcutPressed,
                open_card("7"),
                from_card(PageMessage::PinCard),
                Event::ShortcutPressed,
            ],
        );
        gestures.taken();
        session.windows.system.foreground.set(Some(FIRST_CARD));
        follow(&mut session, &[from_card(PageMessage::CloseCard)]);
        assert_eq!(
            gestures.taken(),
            ["end of the page of card 0", "end of card 0"]
        );
    }

    #[test]
    fn a_keyboard_that_windows_leaves_to_a_card_is_logged() {
        let (mut session, _) = started("bring the panel to the front");
        let ((), _) = captured(|| {
            follow(
                &mut session,
                &[
                    Event::ShortcutPressed,
                    open_card("7"),
                    from_card(PageMessage::PinCard),
                ],
            );
        });
        session.windows.system.foreground.set(Some(FIRST_CARD));
        let ((), logs) = captured(|| follow(&mut session, &[Event::ShortcutPressed]));
        let line = "Windows left the keyboard to a card of the overlay".to_owned();
        assert_eq!(logs, [(Level::WARN, line)]);
    }

    /// Nothing is left of a card that failed: the next opening creates it whole.
    #[test]
    fn a_card_that_cannot_be_created_is_logged_and_tried_again_at_the_next_opening() {
        let end = "end of card 0";
        for (refused, tried, reason) in [
            (CREATE_CARD, &[CREATE_CARD][..], "refused"),
            (
                NEVER_ACTIVATE_CARD,
                &[CREATE_CARD, NEVER_ACTIVATE_CARD, end],
                "a card can take the keyboard",
            ),
            (
                CREATE_CARD_PAGE,
                &[CREATE_CARD, NEVER_ACTIVATE_CARD, CREATE_CARD_PAGE, end],
                "refused",
            ),
        ] {
            let events = [Event::ShortcutPressed, open_card("7"), open_card("7")];
            let (gestures, logs) = after(refused, &events);
            assert_eq!(gestures[3..3 + tried.len()], *tried);
            assert_eq!(
                gestures[3 + tried.len()..],
                [
                    "create card 1 at 1296, 60, 304 x 728, visible",
                    "never activate card 1",
                    "create the page of card 1, Page(Card(CardId(1)), Fold): \
                     http://127.0.0.1:8080/overlay.html#/card/7",
                ]
            );
            let failure = format!("Cannot show a card of the overlay: {reason}");
            assert_eq!(logs, [(Level::ERROR, failure)]);
        }
    }

    #[test]
    fn a_card_that_cannot_load_its_page_closes() {
        let refused = "load in the page of card 0: http://127.0.0.1:8080/overlay.html#/card/8";
        let events = [Event::ShortcutPressed, open_card("7"), open_card("8")];
        let (gestures, logs) = after(refused, &events);
        assert_eq!(
            gestures[6..],
            [
                "raise card 0",
                refused,
                "end of the page of card 0",
                "end of card 0"
            ]
        );
        let failure = "Cannot change a card of the overlay: refused";
        assert_eq!(logs, [(Level::ERROR, failure.to_owned())]);
    }

    #[test]
    fn a_left_click_opens_the_panel_on_the_button_of_the_band_only() {
        for (window, gestures_made) in [("the button", &SHOW_PANEL[..]), ("the panel", &[])] {
            let (mut session, gestures) = started("");
            let click = mouse(ElementState::Pressed, MouseButton::Left);
            let happened = Happened::OfWindow(window.to_owned(), click);
            assert_ne!(session.follow(happened, &Some(SCREEN)), ControlFlow::Exit);
            assert_eq!(gestures.taken(), gestures_made, "{window}");
        }
    }

    #[test]
    fn the_loop_waits_when_nothing_of_the_overlay_happens() {
        let (mut session, gestures) = started("");
        let flow = session.follow(Happened::Other, &Some(SCREEN));
        assert_eq!(flow, ControlFlow::Wait);
        assert_eq!(gestures.taken(), Vec::<String>::new());
    }

    /// The loop wakes up after `pause`, while the window of this handle is in the foreground.
    fn wake(
        session: &mut Session<FakeSystem>,
        pause: Duration,
        foreground: Option<isize>,
    ) -> ControlFlow {
        let system = &session.windows.system;
        system.elapsed.set(system.elapsed.get() + pause);
        system.foreground.set(foreground);
        session.follow(Happened::Other, &Some(SCREEN))
    }

    /// The handle of a window that is not of the overlay.
    const GAME: Option<isize> = Some(77);
    const PANEL: Option<isize> = Some(2);

    #[test]
    fn the_loop_wakes_up_again_and_again_while_the_panel_is_open_only() {
        let (mut session, _) = started("");
        let shortcut = || Happened::Event(Event::ShortcutPressed);
        let until = |pauses: u32| ControlFlow::WaitUntil(start() + LOOK_PAUSE * pauses);

        assert_eq!(session.follow(shortcut(), &Some(SCREEN)), until(1));
        let short = LOOK_PAUSE / 2;
        assert_eq!(wake(&mut session, short, PANEL), until(1));
        assert_eq!(wake(&mut session, short, PANEL), until(2));
        assert_eq!(wake(&mut session, LOOK_PAUSE, PANEL), until(3));
        assert_eq!(session.follow(shortcut(), &Some(SCREEN)), ControlFlow::Wait);
        assert_eq!(wake(&mut session, LOOK_PAUSE, PANEL), ControlFlow::Wait);
    }

    #[test]
    fn a_click_in_the_game_folds_the_panel_at_the_second_look() {
        let (mut session, gestures) = started("");
        follow(&mut session, &[Event::ShortcutPressed, open_card("7")]);
        wake(&mut session, LOOK_PAUSE, PANEL);
        gestures.taken();

        wake(&mut session, LOOK_PAUSE, GAME);
        // woken up by something else before the time of the next look
        wake(&mut session, LOOK_PAUSE / 2, GAME);
        assert_eq!(gestures.taken(), Vec::<String>::new());
        let flow = wake(&mut session, LOOK_PAUSE / 2, GAME);
        assert_eq!(
            gestures.taken(),
            [
                "end of the page of card 0",
                "end of card 0",
                "hide the panel"
            ]
        );
        assert_eq!(flow, ControlFlow::Wait);

        // the next opening starts from nothing: the game keeps the foreground for an instant
        follow(&mut session, &[Event::ShortcutPressed]);
        gestures.taken();
        wake(&mut session, LOOK_PAUSE, GAME);
        wake(&mut session, LOOK_PAUSE, GAME);
        assert_eq!(gestures.taken(), Vec::<String>::new());
    }

    #[test]
    fn the_foreground_that_goes_between_the_windows_of_the_overlay_folds_nothing() {
        let (mut session, gestures) = started("");
        follow(&mut session, &[Event::ShortcutPressed, open_card("7")]);
        wake(&mut session, LOOK_PAUSE, PANEL);
        gestures.taken();
        let pin = from_card(PageMessage::PinCard);
        follow(&mut session, &[pin, open_card("8")]);
        gestures.taken();
        for window in (0..FIRST_CARD + 2).map(Some) {
            // two looks: a window taken for another application would fold the panel
            wake(&mut session, LOOK_PAUSE, window);
            wake(&mut session, LOOK_PAUSE, window);
            assert_eq!(gestures.taken(), Vec::<String>::new(), "{window:?}");
        }
        // no window at all, while the foreground changes
        wake(&mut session, LOOK_PAUSE, None);
        wake(&mut session, LOOK_PAUSE, None);
        assert_eq!(gestures.taken(), Vec::<String>::new());
        // the handle of a card already closed is no longer one of the overlay
        follow(&mut session, &[from_card(PageMessage::CloseCard)]);
        gestures.taken();
        wake(&mut session, LOOK_PAUSE, Some(FIRST_CARD));
        wake(&mut session, LOOK_PAUSE, Some(FIRST_CARD));
        assert_eq!(
            gestures.taken(),
            [
                "end of the page of card 1",
                "end of card 1",
                "hide the panel"
            ]
        );
    }

    #[test]
    fn the_loop_ends_when_the_overlay_stops_or_when_a_window_is_closed() {
        for happened in [
            Happened::Event(Event::Tray(TrayOrder::Stop)),
            Happened::OfWindow("the panel".to_owned(), WindowEvent::CloseRequested),
        ] {
            let (mut session, gestures) = started("");
            assert_eq!(session.follow(happened, &Some(SCREEN)), ControlFlow::Exit);
            assert_eq!(gestures.taken(), Vec::<String>::new());
        }
    }

    #[test]
    fn the_end_closes_each_page_before_its_window_then_gives_the_shortcut_back() {
        let (mut session, gestures) = started("");
        let shortcut = shortcut_chosen("Ctrl+Space");
        follow(
            &mut session,
            &[shortcut, Event::ShortcutPressed, open_card("7")],
        );
        gestures.taken();
        drop(session);
        assert_eq!(
            gestures.taken(),
            [
                "end of the page of card 0",
                "end of card 0",
                "end of the page of the panel",
                "end of the panel",
                "end of the page of the band",
                "end of the band",
                "end of the button",
                "end of the shortcut control+Space",
            ]
        );
    }
}
