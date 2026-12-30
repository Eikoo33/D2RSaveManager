//! The windows of the overlay from their creation to their end: which ones are created, in which
//! order, and what each event does to them. It only makes gestures on a [`System`], which the
//! real windows implement in [`crate::native`].

use std::cell::Cell;
use std::ops::ControlFlow;
use std::time::{Duration, Instant};

use d2r_app::settings::overlay_place::OverlayPlace;
use d2r_app::settings::overlay_shortcut::OverlayShortcut;
use global_hotkey::hotkey::HotKey;
use tao::dpi::{LogicalSize, PhysicalPosition};
use tao::event::WindowEvent;
use tao::event_loop::ControlFlow as LoopFlow;

use crate::event::{self, About};
use crate::game_window::{self, Area, Chosen, Monitor};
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

    /// Every screen, the main one included.
    fn monitors(&self, target: &Self::Target) -> Vec<Monitor>;

    /// The place of the window of the game, none without such a window in view.
    fn area_of_game(&self) -> Option<Area>;

    /// Creates a window.
    fn window(&self, target: &Self::Target, look: WindowLook) -> Result<Self::Window, Failure>;

    fn id(&self, window: &Self::Window) -> Self::Id;

    /// Creates the page of `window`.
    fn page(&mut self, window: &Self::Window, look: PageLook) -> Result<Self::Page, Failure>;

    /// Lets the mouse go through `window`.
    fn let_mouse_through(&self, window: &Self::Window) -> Result<(), Failure>;

    /// Whether the mouse goes through `window`, which may be shown already, unlike with
    /// [`System::let_mouse_through`].
    fn pass_clicks(&self, window: &Self::Window, through: bool);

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

    /// Asks the backend for the settings at once.
    fn read_settings(&self);

    fn now(&self) -> Instant;

    /// The handle of `window` in Windows.
    fn handle(&self, window: &Self::Window) -> isize;

    /// The handle of the window in the foreground, none for an instant while it changes.
    fn foreground(&self) -> Option<isize>;

    /// Whether the window of this handle is one of the game.
    fn is_of_game(&self, window: isize) -> bool;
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
    /// Creates the hidden panel of the overlay `launch`. The band and its button wait for the
    /// first place of the settings ([`Event::PlaceChosen`]), and the shortcut for that of the
    /// settings ([`Event::ShortcutChosen`]). The band, its button and the cards are visible as
    /// soon as they are created if `visible`. Fails without a screen, or if the panel cannot be
    /// created.
    pub(crate) fn start(
        mut system: S,
        target: &S::Target,
        launch: &Launch,
        visible: bool,
    ) -> Result<Session<S>, Failure> {
        let interface_url = &launch.interface_url;
        let chosen = chosen_screen(&system, target).ok_or("no main screen")?;
        let monitor = chosen.monitor;
        // the panel is hidden there until the settings say where to go
        let place = OverlayPlace::default();
        let places = monitor.places(place);
        let look = WindowLook::at(places.panel, &monitor, false, true);
        let panel = system.window(target, look)?;
        let address = View::Search.address(interface_url);
        let look = PageLook::of(Window::Panel, &address, interface_url);
        let page = system.page(&panel, look)?;
        let panel = Surface {
            page,
            window: panel,
        };

        let shell = Shell::start(interface_url, &places);
        tracing::info!("Overlay on {chosen}");
        Ok(Session {
            shell,
            windows: Windows {
                beside: vec![],
                panel,
                band: None,
                interface_url: interface_url.clone(),
                places,
                place,
                monitor,
                visible,
                next_look: None,
                last_asked: Cell::new(None),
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
                let id_of = |window| self.windows.system.id(window);
                let mut band = self.windows.band.iter();
                let about = if band.any(|band| id == id_of(&band.button)) {
                    About::Button
                } else if id == id_of(&self.windows.panel.window) {
                    About::Panel
                } else {
                    About::Other
                };
                event::of_window(about, &event)
            }
            Happened::Other => None,
        };
        let seen = self.windows.foreground().map(Event::Foreground);
        let mut windows = OnTarget {
            windows: &mut self.windows,
            target,
        };
        for event in event.into_iter().chain(seen) {
            if let ControlFlow::Break(cause) = self.shell.handle(event, &mut windows) {
                return LoopFlow::ExitWithCode(cause.exit_code().into());
            }
        }
        self.windows
            .next_look
            .map_or(LoopFlow::Wait, LoopFlow::WaitUntil)
    }
}

/// The screen of the window of the game, or the main one. None if there is no screen.
fn chosen_screen<S: System>(system: &S, target: &S::Target) -> Option<Chosen> {
    let main = system.screen(target)?;
    let monitors = system.monitors(target);
    Some(game_window::chosen(system.area_of_game(), &monitors, main))
}

/// A window and its page, which is closed first.
struct Surface<S: System> {
    page: S::Page,
    window: S::Window,
}

/// The band shown, and the button over it that receives the clicks.
struct Band<S: System> {
    surface: Surface<S>,
    button: S::Window,
}

/// A small window shown beside the panel: a card, or the list of the copies.
struct Beside<S: System> {
    /// Which one it is.
    window: Window,
    surface: Surface<S>,
}

/// The name in the logs of `window`, a card or the list of the copies.
fn name_beside(window: Window) -> &'static str {
    if window == Window::Copies {
        "the list of the copies"
    } else {
        "a card"
    }
}

/// The windows, then the system that they come from, closed after them.
struct Windows<S: System> {
    /// The cards and the list of the copies, the oldest window first.
    beside: Vec<Beside<S>>,
    panel: Surface<S>,
    /// None until its place is known. It then only moves.
    band: Option<Band<S>>,
    interface_url: String,
    places: Places,
    /// Where the band and the panel stand on the top edge of their screen.
    place: OverlayPlace,
    /// The screen of every window.
    monitor: Monitor,
    /// Whether the band, its button, a card and the list of the copies are visible at their
    /// creation.
    visible: bool,
    /// When to look at the foreground, only while the panel is shown.
    next_look: Option<Instant>,
    /// The last window that was asked whether it is one of the game since the opening of the
    /// panel, with the answer.
    last_asked: Cell<Option<(isize, bool)>>,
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
        let beside = self.beside.iter().map(|beside| &beside.surface.window);
        let band = self.band.iter();
        let mut ours = band
            .flat_map(|band| [&band.surface.window, &band.button])
            .chain([&self.panel.window])
            .chain(beside);
        if ours.any(|window| self.system.handle(window) == foreground) {
            Some(Foreground::Overlay)
        } else if self.is_of_game(foreground) {
            Some(Foreground::Game)
        } else {
            Some(Foreground::Other)
        }
    }

    /// Puts the band, its button and the panel at `place` of the top edge of `monitor`, and gives
    /// the new places of the windows. A band not created yet is left out. The open cards are not
    /// moved here.
    fn go_to(&mut self, monitor: Monitor, place: OverlayPlace) -> Places {
        let places = monitor.places(place);
        // on the same screen, they have their size already
        let resized = monitor != self.monitor;
        let band = self.band.iter().flat_map(|band| {
            [
                (&band.surface.window, places.band),
                (&band.button, places.button),
            ]
        });
        for (window, place) in band.chain([(&self.panel.window, places.panel)]) {
            let corner = look::corner(place.left, place.top, &monitor);
            self.system.move_to(window, corner);
            if resized {
                // after the move: a logical size follows the scale of the screen of its window
                let size = LogicalSize::new(place.width, place.height);
                self.system.resize(window, size);
            }
        }
        self.monitor = monitor;
        self.place = place;
        self.places = places;
        places
    }

    /// Whether `window`, in the foreground, is one of the game. Looking for its process is long:
    /// the answer is kept while no other window is asked about.
    fn is_of_game(&self, window: isize) -> bool {
        let known = self.last_asked.get().filter(|(asked, _)| *asked == window);
        let (_, of_game) = known.unwrap_or_else(|| (window, self.system.is_of_game(window)));
        self.last_asked.set(Some((window, of_game)));
        of_game
    }

    /// Puts the open panel in the foreground when `beside` has it. Closing this window would give
    /// the keyboard to any window, and hiding the panel would leave it to a pinned card. A hidden
    /// panel is left alone: it would keep the keyboard from the game.
    fn take_keyboard_back(&self, beside: &Beside<S>) {
        let system = &self.system;
        let panel_shown = self.next_look.is_some();
        let held = system.foreground() == Some(system.handle(&beside.surface.window));
        if panel_shown && held && !system.bring_to_front(&self.panel.window) {
            let name = name_beside(beside.window);
            tracing::warn!("Windows left the keyboard to {name} of the overlay");
        }
    }

    /// Puts the band, then its button, above the other windows. Windows can leave them under the
    /// game, though they are always on top. Showing the panel brings the panel back, not them.
    fn raise_band(&self) {
        let shown = self.band.iter();
        for window in shown.flat_map(|band| [&band.surface.window, &band.button]) {
            self.system.raise(window);
        }
    }

    /// Does `gesture` on `window`, a card or the list of the copies, unless it could not be
    /// created.
    fn on(&self, window: Window, gesture: impl Fn(&Self, &Beside<S>)) {
        for beside in self.beside.iter().filter(|beside| beside.window == window) {
            gesture(self, beside);
        }
    }

    fn load_beside(&self, window: Window, address: &str) -> Result<(), Failure> {
        self.beside
            .iter()
            .filter(|beside| beside.window == window)
            .try_for_each(|beside| self.system.load(&beside.surface.page, address))
    }

    fn raise_beside(&self, window: Window) {
        self.on(window, |windows, beside| {
            windows.system.raise(&beside.surface.window);
        });
    }

    fn move_beside(&self, window: Window, left: f64, top: f64) {
        self.on(window, |windows, beside| {
            let corner = look::corner(left, top, &windows.monitor);
            windows.system.move_to(&beside.surface.window, corner);
        });
    }

    fn resize_beside(&self, window: Window, width: f64, height: f64) {
        self.on(window, |windows, beside| {
            let size = LogicalSize::new(width, height);
            windows.system.resize(&beside.surface.window, size);
        });
    }

    fn close_beside(&mut self, window: Window) {
        self.on(window, Windows::take_keyboard_back);
        self.beside.retain(|beside| beside.window != window);
    }
}

/// The windows during an event of the loop, which `target` belongs to: a window can only be
/// created with it.
struct OnTarget<'a, S: System> {
    windows: &'a mut Windows<S>,
    target: &'a S::Target,
}

impl<S: System> OnTarget<'_, S> {
    /// Creates `window`, a card or the list of the copies, at `place` on the page `address`.
    ///
    /// The window is created when it opens and removed when it closes: `tao` shows a new window
    /// without activating it, but activates one that it shows again, which would take the
    /// keyboard from the search.
    fn show_beside(&mut self, window: Window, address: &str, place: Place) -> Result<(), Failure> {
        let Windows {
            beside,
            interface_url,
            monitor,
            visible,
            system,
            ..
        } = &mut *self.windows;
        let look = WindowLook::at(place, monitor, *visible, false);
        let created = system.window(self.target, look)?;
        system
            .never_activate(&created)
            .then_some(())
            .ok_or_else(|| format!("{} can take the keyboard", name_beside(window)))?;
        let page = system.page(&created, PageLook::of(window, address, interface_url))?;
        beside.push(Beside {
            window,
            surface: Surface {
                page,
                window: created,
            },
        });
        Ok(())
    }
}

impl<S: System> OverlayWindows for OnTarget<'_, S> {
    /// An open panel stays where it is, and so does everything when there is no screen.
    fn follow_game(&mut self) -> Option<Places> {
        let windows = &mut *self.windows;
        if windows.next_look.is_some() {
            return None;
        }
        let chosen = chosen_screen(&windows.system, self.target)
            .filter(|chosen| chosen.monitor != windows.monitor)?;
        tracing::info!("Overlay moved to {chosen}");
        Some(windows.go_to(chosen.monitor, windows.place))
    }

    /// Created visible, like a card (see [`OnTarget::show_beside`]).
    fn show_band(&mut self) -> Result<(), Failure> {
        let Windows {
            interface_url,
            places,
            monitor,
            visible,
            system,
            ..
        } = &mut *self.windows;
        let look = |place| WindowLook::at(place, monitor, *visible, false);
        let window = system.window(self.target, look(places.band))?;
        system.let_mouse_through(&window)?;
        let address = View::Band.address(interface_url);
        let page = system.page(&window, PageLook::of(Window::Band, &address, interface_url))?;
        system.enable(&page, false);
        let button = system.window(self.target, look(places.button))?;
        for window in [&window, &button] {
            system
                .never_activate(window)
                .then_some(())
                .ok_or("a window of the band can take the keyboard")?;
        }
        self.windows.band = Some(Band {
            surface: Surface { page, window },
            button,
        });
        Ok(())
    }

    fn show_panel(&mut self) -> Result<bool, Failure> {
        self.windows.next_look = Some(self.windows.system.now() + LOOK_PAUSE);
        self.windows.last_asked.set(None);
        let Windows { panel, system, .. } = &*self.windows;
        system.show(&panel.window);
        let given = system.bring_to_front(&panel.window);
        self.windows.raise_band();
        system.give_keyboard(&panel.page)?;
        Ok(given)
    }

    fn hide_panel(&mut self) {
        for beside in &self.windows.beside {
            self.windows.take_keyboard_back(beside);
        }
        self.windows.next_look = None;
        self.windows.system.hide(&self.windows.panel.window);
        self.windows.raise_band();
    }

    fn move_panel(&mut self, left: f64, top: f64) {
        let Windows {
            panel,
            monitor,
            system,
            ..
        } = &*self.windows;
        system.move_to(&panel.window, look::corner(left, top, monitor));
    }

    fn load_in_panel(&mut self, address: &str) -> Result<(), Failure> {
        self.windows.system.load(&self.windows.panel.page, address)
    }

    fn show_card(&mut self, card: CardId, address: &str, place: Place) -> Result<(), Failure> {
        self.show_beside(Window::Card(card), address, place)
    }

    fn load_in_card(&mut self, card: CardId, address: &str) -> Result<(), Failure> {
        self.windows.load_beside(Window::Card(card), address)
    }

    fn raise_card(&mut self, card: CardId) {
        self.windows.raise_beside(Window::Card(card));
    }

    fn move_card(&mut self, card: CardId, left: f64, top: f64) {
        self.windows.move_beside(Window::Card(card), left, top);
    }

    fn freeze_card(&mut self, card: CardId, frozen: bool) {
        self.windows.on(Window::Card(card), |windows, card| {
            windows.system.enable(&card.surface.page, !frozen);
            windows.system.pass_clicks(&card.surface.window, frozen);
        });
    }

    fn close_card(&mut self, card: CardId) {
        self.windows.close_beside(Window::Card(card));
    }

    fn show_copies(&mut self, address: &str, place: Place) -> Result<(), Failure> {
        self.show_beside(Window::Copies, address, place)
    }

    fn load_in_copies(&mut self, address: &str) -> Result<(), Failure> {
        self.windows.load_beside(Window::Copies, address)
    }

    fn raise_copies(&mut self) {
        self.windows.raise_beside(Window::Copies);
    }

    fn move_copies(&mut self, left: f64, top: f64) {
        self.windows.move_beside(Window::Copies, left, top);
    }

    fn close_copies(&mut self) {
        self.windows.close_beside(Window::Copies);
    }

    fn resize_copies(&mut self, height: f64) {
        // as wide as a card
        let width = self.windows.places.card.width;
        self.windows.resize_beside(Window::Copies, width, height);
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
        let width = self.windows.places.card.width;
        self.windows
            .resize_beside(Window::Card(card), width, height);
    }

    fn resize_pair(&mut self, card: CardId, height: f64) {
        let width = self.windows.places.pair_width();
        self.windows
            .resize_beside(Window::Card(card), width, height);
    }

    fn take_shortcut(&mut self, wanted: OverlayShortcut) -> bool {
        let Windows {
            shortcut, system, ..
        } = &mut *self.windows;
        shortcut.follow(wanted, |key| system.take_shortcut(key))
    }

    /// An open panel moves too.
    fn take_place(&mut self, place: OverlayPlace) -> Option<Places> {
        let windows = &mut *self.windows;
        if windows.place == place {
            return None;
        }
        tracing::info!("Overlay place: {}", place.key());
        Some(windows.go_to(windows.monitor, place))
    }

    fn tell_shortcut(&mut self) -> Result<(), Failure> {
        let order = self.windows.shortcut.order();
        self.tell(Window::Panel, &order)
    }

    /// An order is lost when the page is not loaded yet: the page asks for it once it is.
    fn tell(&mut self, window: Window, order: &str) -> Result<(), Failure> {
        let Windows {
            beside,
            panel,
            band,
            system,
            ..
        } = &*self.windows;
        let page = match window {
            Window::Band => band.as_ref().map(|band| &band.surface.page),
            Window::Panel => Some(&panel.page),
            Window::Copies | Window::Card(_) => {
                let mut beside = beside.iter();
                let beside = beside.find(|beside| beside.window == window);
                beside.map(|beside| &beside.surface.page)
            }
        };
        let script = format!("window.overlayShell?.receive({order})");
        page.map_or(Ok(()), |page| system.run_script(page, &script))
    }

    fn read_settings(&mut self) {
        self.windows.system.read_settings();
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

    use d2r_app::settings::overlay_place::OverlayPlace;
    use d2r_app::settings::overlay_shortcut::OverlayShortcut;
    use d2r_app::testing::log_capture::{Logged, captured};
    use d2r_test_tag::tag;
    use global_hotkey::hotkey::HotKey;
    use tao::dpi::{LogicalSize, PhysicalPosition};
    use tao::event::{ElementState, MouseButton, WindowEvent};
    use tao::event_loop::ControlFlow;
    use tracing::Level;

    use super::{Happened, LOOK_PAUSE, Session, System};
    use crate::game_window::{Area, Monitor};
    use crate::look::{PageLook, WindowLook};
    use crate::overlay::{CardId, Event, TrayOrder, Window};
    use crate::page_message::{CopyKey, PageMessage};
    use crate::placement::Screen;
    use crate::shell::Failure;
    use crate::startup::Launch;
    use crate::view::CardItem;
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
    /// Each card then has a name of its own, `card 0` for the first one. So does the list of the
    /// copies: nothing tells the system which one is created. Its page says it.
    const NAMES: [&str; 3] = ["the panel", "the band", "the button"];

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
        /// The handles of the windows asked whether they are of the game.
        asked: RefCell<Vec<isize>>,
        /// The place of the window of the game.
        game: Cell<Option<Area>>,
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

        fn monitors(&self, target: &Option<Screen>) -> Vec<Monitor> {
            let main = target.map(Monitor::main);
            main.into_iter().chain([SECOND]).collect()
        }

        fn area_of_game(&self) -> Option<Area> {
            self.game.get()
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

        fn pass_clicks(&self, window: &Part, through: bool) {
            let gesture = if through { "go through" } else { "reach" };
            self.done(&format!("the clicks {gesture} {}", window.name));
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

        fn read_settings(&self) {
            self.done("read the settings");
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

        fn is_of_game(&self, window: isize) -> bool {
            self.asked.borrow_mut().push(window);
            Some(window) == GAME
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
    const SHOW_PANEL: [&str; 6] = [
        "show the panel",
        "bring the panel to the front",
        "raise the band",
        "raise the button",
        "give the keyboard to the page of the panel",
        BAND_TOLD_OPEN,
    ];
    const BAND_TOLD_OPEN: &str = "run in the page of the band: \
                                  window.overlayShell?.receive({\"open\":true,\"type\":\"panel\"})";
    const BAND_TOLD_FOLDED: &str = "run in the page of the band: \
                                    window.overlayShell?.receive({\"open\":false,\"type\":\"panel\"})";

    const SCREEN: Screen = Screen {
        width: 1920,
        height: 1080,
        scale_factor: 1.0,
    };

    /// The second screen, at the right of [`SCREEN`], lower and with another scale.
    const SECOND: Monitor = Monitor {
        left: 1920,
        top: 100,
        screen: Screen {
            width: 2560,
            height: 1000,
            scale_factor: 2.0,
        },
    };

    /// A window of the game on [`SCREEN`], then on [`SECOND`].
    const GAME_ON_MAIN: Option<Area> = Some(Area {
        left: 100,
        top: 100,
        right: 1700,
        bottom: 1000,
    });
    const GAME_ON_SECOND: Option<Area> = Some(Area {
        left: 1920,
        top: 100,
        right: 4480,
        bottom: 1100,
    });

    /// The session started on `screen` where the gesture `refused` fails, with its gestures.
    fn started_on(
        screen: Option<Screen>,
        visible: bool,
        refused: &'static str,
    ) -> (Result<Session<FakeSystem>, Failure>, Gestures) {
        started_beside(None, screen, visible, refused)
    }

    /// The same, while the window of the game is at `game`.
    fn started_beside(
        game: Option<Area>,
        screen: Option<Screen>,
        visible: bool,
        refused: &'static str,
    ) -> (Result<Session<FakeSystem>, Failure>, Gestures) {
        let system = FakeSystem {
            refused,
            game: Cell::new(game),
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

    const CENTRE: Event = Event::PlaceChosen(OverlayPlace::Centre);

    /// A session whose band is shown at the centre, and whose gestures until then are forgotten.
    fn started(refused: &'static str) -> (Session<FakeSystem>, Gestures) {
        let (session, gestures) = started_on(Some(SCREEN), true, refused);
        let mut session = session.expect("the panel");
        follow(&mut session, &[CENTRE]);
        gestures.taken();
        (session, gestures)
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
        Event::Page(
            Window::Panel,
            PageMessage::OpenCard(CardItem {
                key: id.to_owned(),
                copy: None,
                with: None,
            }),
        )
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

    /// The gesture that tells the page of `window` whether the panel is open.
    fn told_panel(window: &str, open: bool) -> String {
        format!(
            "run in the page of {window}: window.overlayShell?.receive(\
             {{\"open\":{open},\"type\":\"panel\"}})"
        )
    }

    /// The gesture that tells the page of the panel that the card of the row `key` has closed.
    fn told_closed(key: &str) -> String {
        format!(
            "run in the page of the panel: window.overlayShell?.receive(\
             {{\"itemId\":\"{key}\",\"type\":\"cardClosed\"}})"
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

    #[tag(unit)]
    #[test]
    fn the_start_creates_the_hidden_panel_and_shows_nothing() {
        let ((session, gestures), logs) = captured(|| started_on(Some(SCREEN), true, ""));
        assert!(session.is_ok());
        assert_eq!(gestures.taken(), [CREATE_PANEL, CREATE_PANEL_PAGE]);
        let started = "Overlay started on http://127.0.0.1:8080/";
        let screen = "Overlay on the main screen, no window of the game found: 1920 x 1080 at 0, 0";
        assert_eq!(
            logs,
            [started, screen].map(|line| (Level::INFO, line.to_owned()))
        );
    }

    /// Created visible at its place, the band is neither moved nor shown again.
    #[tag(unit)]
    #[test]
    fn the_band_is_created_visible_once_its_place_is_known() {
        let (session, gestures) = started_on(Some(SCREEN), true, "");
        let mut session = session.unwrap();
        gestures.taken();
        follow(
            &mut session,
            &[Event::ShortcutPressed, height(Window::Panel, 300)],
        );
        assert_eq!(gestures.taken(), ["resize the panel to 640 x 300"]);
        let ((), logs) = captured(|| {
            follow(&mut session, &[Event::PlaceChosen(OverlayPlace::Left)]);
        });
        assert_eq!(
            gestures.taken(),
            [
                "move the panel to 16, 26",
                "create the band at 16, 0, 148 x 26, visible",
                "let the mouse through the band",
                CREATE_BAND_PAGE,
                "disable the page of the band",
                "create the button at 70, 0, 40 x 26, visible",
                "never activate the band",
                "never activate the button",
            ]
        );
        assert_eq!(
            logs,
            ["Overlay place: left", "Overlay shown"].map(|line| (Level::INFO, line.to_owned()))
        );
    }

    #[tag(unit)]
    #[test]
    fn the_band_is_shown_at_the_centre_too_only_once_the_settings_say_it() {
        let (session, gestures) = started_on(Some(SCREEN), true, "");
        let mut session = session.unwrap();
        gestures.taken();
        follow(&mut session, &[CENTRE]);
        let made = gestures.taken();
        assert_eq!(
            (made[0].as_str(), made[4].as_str()),
            (CREATE_BAND, CREATE_BUTTON)
        );
        follow(&mut session, &[CENTRE]);
        assert_eq!(gestures.taken(), Vec::<String>::new());
    }

    /// The window of the game may come while the backend has not answered yet.
    #[tag(unit)]
    #[test]
    fn the_band_is_shown_on_the_screen_where_the_game_is_by_then() {
        let (session, gestures) = started_on(Some(SCREEN), true, "");
        let mut session = session.unwrap();
        gestures.taken();
        session.windows.system.game.set(GAME_ON_SECOND);
        follow(&mut session, &[CENTRE]);
        assert_eq!(
            gestures.taken()[..3],
            [
                "move the panel to 2560, 152",
                "resize the panel to 640 x 474",
                "create the band at 3052, 100, 148 x 26, visible",
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_windows_are_created_on_the_screen_of_the_game() {
        let ((session, gestures), logs) =
            captured(|| started_beside(GAME_ON_SECOND, Some(SCREEN), true, ""));
        follow(
            &mut session.unwrap(),
            &[CENTRE, Event::ShortcutPressed, open_card("7")],
        );
        let gestures = gestures.taken();
        let created = |gesture: &&String| gesture.contains(" at ");
        let created: Vec<_> = gestures.iter().filter(created).collect();
        assert_eq!(
            created,
            [
                "create the panel at 2560, 152, 640 x 474, hidden, focusable",
                "create the band at 3052, 100, 148 x 26, visible",
                "create the button at 3160, 100, 40 x 26, visible",
                "create card 0 at 3872, 152, 304 x 474, visible",
            ]
        );
        let screen = "Overlay on the screen of the game: 2560 x 1000 at 1920, 100";
        assert_eq!(logs[1], (Level::INFO, screen.to_owned()));
    }

    #[tag(unit)]
    #[test]
    fn the_windows_follow_the_scale_of_the_screen() {
        let screen = Some(Screen {
            width: 3840,
            height: 2160,
            scale_factor: 1.5,
        });
        let (session, gestures) = started_on(screen, true, "");
        let mut session = session.unwrap();
        for event in [CENTRE, Event::ShortcutPressed, open_card("7")] {
            session.follow(Happened::Event(event), &screen);
        }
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

    #[tag(unit)]
    #[test]
    fn windows_that_must_not_be_seen_are_all_created_hidden() {
        let (session, gestures) = started_on(Some(SCREEN), false, "");
        follow(
            &mut session.unwrap(),
            &[CENTRE, Event::ShortcutPressed, open_card("7")],
        );
        let gestures = gestures.taken();
        let hidden = |gesture: &&String| gesture.contains(", hidden");
        assert_eq!(gestures.iter().filter(hidden).count(), 4, "{gestures:?}");
    }

    #[tag(unit)]
    #[test]
    fn without_a_screen_no_window_is_created() {
        let (session, gestures) = started_on(None, true, "");
        assert_eq!(session.err().unwrap().to_string(), "no main screen");
        assert_eq!(gestures.taken(), Vec::<String>::new());
    }

    /// The last gesture of `made` before the windows already created are closed.
    fn last_before_the_end(made: &[String]) -> Option<&str> {
        let last = made.iter().rfind(|made| !made.starts_with("end of "));
        last.map(String::as_str)
    }

    #[tag(unit)]
    #[test]
    fn a_panel_that_cannot_be_created_stops_the_start() {
        for gesture in [CREATE_PANEL, CREATE_PANEL_PAGE] {
            let (session, gestures) = started_on(Some(SCREEN), true, gesture);
            assert_eq!(session.err().expect(gesture).to_string(), "refused");
            assert_eq!(last_before_the_end(&gestures.taken()), Some(gesture));
        }
    }

    #[tag(unit)]
    #[test]
    fn a_band_that_cannot_be_created_whole_ends_the_loop_with_a_failure() {
        let activated = "a window of the band can take the keyboard";
        for (gesture, reason) in [
            (CREATE_BAND, "refused"),
            ("let the mouse through the band", "refused"),
            (CREATE_BAND_PAGE, "refused"),
            (CREATE_BUTTON, "refused"),
            ("never activate the band", activated),
            ("never activate the button", activated),
        ] {
            let (session, gestures) = started_on(Some(SCREEN), true, gesture);
            let mut session = session.unwrap();
            let chosen = Happened::Event(CENTRE);
            let (flow, logs) = captured(|| session.follow(chosen, &Some(SCREEN)));
            assert_eq!(flow, ControlFlow::ExitWithCode(1), "{gesture}");
            let failure = format!("Cannot show the band of the overlay: {reason}");
            assert_eq!(logs, [(Level::ERROR, failure)]);
            assert_eq!(last_before_the_end(&gestures.taken()), Some(gesture));
        }
    }

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn the_settings_saved_by_the_page_of_the_panel_are_read_at_once() {
        let saved = Event::Page(Window::Panel, PageMessage::SettingsSaved);
        let (gestures, logs) = after("", &[saved]);
        assert_eq!(gestures, ["read the settings"]);
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn a_page_that_asks_whether_the_panel_is_open_is_answered_alone() {
        let ask = |from| Event::Page(from, PageMessage::AskPanel);
        let (gestures, _) = after("", &[ask(Window::Band), ask(CARD)]);
        assert_eq!(gestures, [BAND_TOLD_FOLDED]);
        let events = [
            Event::ShortcutPressed,
            open_card("7"),
            from_card(PageMessage::PinCard),
            open_card("8"),
            ask(Window::Card(CardId(1))),
        ];
        let (gestures, _) = after("", &events);
        assert_eq!(gestures.last(), Some(&told_panel("card 1", true)));
    }

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn the_opening_shows_the_panel_then_gives_it_the_keyboard() {
        let (gestures, logs) = after("", &[Event::ShortcutPressed]);
        assert_eq!(gestures, SHOW_PANEL);
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn a_panel_kept_out_of_the_foreground_is_shown_and_its_page_waits_for_the_keyboard() {
        let (gestures, logs) = after("bring the panel to the front", &[Event::ShortcutPressed]);
        assert_eq!(gestures, SHOW_PANEL);
        assert_eq!(logs.len(), 1, "{logs:?}");
        assert_eq!(logs[0].0, Level::WARN);
    }

    /// Windows can leave the band under the game, though it is always on top: it was seen in the
    /// game. The panel alone came back above it.
    #[tag(unit)]
    #[test]
    fn the_band_then_its_button_come_back_above_the_game_at_each_opening_and_each_fold() {
        let (mut session, gestures) = started("");
        for _ in 0..2 {
            for shown in [SHOW_PANEL[0], "hide the panel"] {
                follow(&mut session, &[Event::ShortcutPressed]);
                let in_order = [shown, "raise the band", "raise the button"];
                let mut made = gestures.taken();
                made.retain(|gesture| in_order.contains(&gesture.as_str()));
                assert_eq!(made, in_order);
            }
        }
    }

    /// The gestures that move the overlay to [`SECOND`], and back to [`SCREEN`].
    const TO_SECOND: [&str; 6] = [
        "move the band to 3052, 100",
        "resize the band to 148 x 26",
        "move the button to 3160, 100",
        "resize the button to 40 x 26",
        "move the panel to 2560, 152",
        "resize the panel to 640 x 474",
    ];
    const TO_MAIN: [&str; 6] = [
        "move the band to 886, 0",
        "resize the band to 148 x 26",
        "move the button to 940, 0",
        "resize the button to 40 x 26",
        "move the panel to 640, 26",
        "resize the panel to 640 x 544",
    ];

    #[tag(unit)]
    #[test]
    fn each_opening_follows_the_game_to_its_screen_before_the_panel_is_shown() {
        let (session, gestures) = started_beside(GAME_ON_MAIN, Some(SCREEN), true, "");
        let mut session = session.unwrap();
        follow(&mut session, &[CENTRE]);
        gestures.taken();
        for (game, moved, line) in [
            (GAME_ON_MAIN, &[][..], None),
            (
                GAME_ON_SECOND,
                &TO_SECOND,
                Some("Overlay moved to the screen of the game: 2560 x 1000 at 1920, 100"),
            ),
            (GAME_ON_SECOND, &[], None),
            (
                None,
                &TO_MAIN,
                Some(
                    "Overlay moved to the main screen, no window of the game found: \
                     1920 x 1080 at 0, 0",
                ),
            ),
            // the same screen, for another reason
            (GAME_ON_MAIN, &[], None),
        ] {
            session.windows.system.game.set(game);
            let ((), logs) = captured(|| follow(&mut session, &[Event::ShortcutPressed]));
            assert_eq!(gestures.taken(), [moved, &SHOW_PANEL].concat(), "{game:?}");
            let line = line.map(|line| (Level::INFO, line.to_owned()));
            assert_eq!(logs, Vec::from_iter(line));
            follow(&mut session, &[Event::ShortcutPressed]);
            gestures.taken();
        }
    }

    #[tag(unit)]
    #[test]
    fn the_card_opens_on_the_screen_that_the_panel_followed() {
        let (mut session, gestures) = started("");
        session.windows.system.game.set(GAME_ON_SECOND);
        follow(&mut session, &[Event::ShortcutPressed, open_card("7")]);
        let card = "create card 0 at 3872, 152, 304 x 474, visible".to_owned();
        let gestures = gestures.taken();
        assert!(gestures.contains(&card), "{gestures:?}");
    }

    /// The main screen is narrow: its cards are too.
    #[tag(unit)]
    #[test]
    fn a_pinned_card_goes_with_the_overlay_to_another_screen_and_back() {
        let narrow = Some(Screen {
            width: 480,
            height: 800,
            scale_factor: 1.0,
        });
        let (session, gestures) = started_on(narrow, true, "");
        let mut session = session.unwrap();
        let mut done = |event: Event, game| {
            session.windows.system.game.set(game);
            gestures.taken();
            session.follow(Happened::Event(event), &narrow);
            gestures.taken()
        };
        done(CENTRE, None);
        done(Event::ShortcutPressed, None);
        let created = done(open_card("7"), None);
        assert_eq!(created[0], "create card 0 at 328, 60, 152 x 728, visible");
        done(from_card(PageMessage::PinCard), None);
        done(Event::ShortcutPressed, None);

        let of_card = |gestures: Vec<String>| {
            let mut gestures = gestures;
            gestures.retain(|gesture| gesture.contains("card 0"));
            gestures
        };
        assert_eq!(
            of_card(done(Event::ShortcutPressed, GAME_ON_SECOND)),
            [
                "enable the page of card 0",
                "the clicks reach card 0",
                "move card 0 to 2576, 152",
                "resize card 0 to 304 x 474",
                &told_panel("card 0", true),
            ]
        );
        // it then moves and grows on this screen
        done(from_card(PageMessage::GrabCard), GAME_ON_SECOND);
        let moved = done(from_card(PageMessage::MoveCard(-20, 0)), GAME_ON_SECOND);
        assert_eq!(moved, ["move card 0 to 2536, 152"]);
        let resized = done(height(CARD, 200), GAME_ON_SECOND);
        assert_eq!(resized, ["resize card 0 to 304 x 200"]);

        done(Event::ShortcutPressed, None);
        assert_eq!(
            of_card(done(Event::ShortcutPressed, None)),
            [
                "enable the page of card 0",
                "the clicks reach card 0",
                "move card 0 to 308, 26",
                "resize card 0 to 152 x 200",
                &told_panel("card 0", true),
            ]
        );
    }

    /// The second screen has the width of the panel and of a pair, almost to the pixel.
    #[tag(unit)]
    #[test]
    fn a_pair_is_two_cards_wide_on_each_screen() {
        let (mut session, gestures) = started("");
        let pair = PageMessage::OpenCard(CardItem {
            key: "7".to_owned(),
            copy: Some("a".to_owned()),
            with: Some("b".to_owned()),
        });
        let open = Event::Page(Window::Panel, pair);
        follow(&mut session, &[Event::ShortcutPressed, open]);
        let created = "create card 0 at 1296, 60, 618 x 728, visible".to_owned();
        assert!(gestures.taken().contains(&created));
        follow(&mut session, &[height(CARD, 200)]);
        assert_eq!(gestures.taken(), ["resize card 0 to 618 x 200"]);
        follow(
            &mut session,
            &[from_card(PageMessage::PinCard), Event::ShortcutPressed],
        );
        session.windows.system.game.set(GAME_ON_SECOND);
        gestures.taken();
        follow(&mut session, &[Event::ShortcutPressed]);
        let gestures = gestures.taken();
        let moved =
            |gesture: &&String| gesture.contains("card 0 to") || gesture.contains("the panel to ");
        assert_eq!(
            gestures.iter().filter(moved).collect::<Vec<_>>(),
            [
                "move the panel to 2560, 152",
                "resize the panel to 640 x 474",
                "move card 0 to 3244, 220",
                "resize card 0 to 618 x 200",
                "move the panel to 1932, 152",
                "bring the panel to the front",
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_open_panel_stays_on_its_screen_until_its_next_opening() {
        let (mut session, gestures) = started("");
        follow(&mut session, &[Event::ShortcutPressed]);
        session.windows.system.game.set(GAME_ON_SECOND);
        gestures.taken();
        // the icon asks for the settings: the panel only takes the keyboard again
        follow(&mut session, &[Event::Tray(TrayOrder::OpenSettings)]);
        assert_eq!(gestures.taken()[1..], SHOW_PANEL[..5]);
        follow(&mut session, &[Event::ShortcutPressed]);
        gestures.taken();
        follow(&mut session, &[Event::ShortcutPressed]);
        assert_eq!(gestures.taken()[..6], TO_SECOND);
    }

    #[tag(unit)]
    #[test]
    fn the_overlay_stays_where_it_is_while_there_is_no_screen() {
        let (mut session, gestures) = started("");
        session.follow(Happened::Event(Event::ShortcutPressed), &None);
        assert_eq!(gestures.taken(), SHOW_PANEL);
    }

    /// The page gives the height of its content once: it is kept for the other screens.
    #[tag(unit)]
    #[test]
    fn the_panel_takes_the_height_of_its_content_on_each_screen() {
        for (content, on_second, on_main) in [
            (
                500,
                "resize the panel to 640 x 474",
                "resize the panel to 640 x 500",
            ),
            (
                300,
                "resize the panel to 640 x 300",
                "resize the panel to 640 x 300",
            ),
            (
                900,
                "resize the panel to 640 x 474",
                "resize the panel to 640 x 544",
            ),
        ] {
            let (mut session, gestures) = started("");
            follow(&mut session, &[height(Window::Panel, content)]);
            for (game, resized) in [(GAME_ON_SECOND, on_second), (GAME_ON_MAIN, on_main)] {
                session.windows.system.game.set(game);
                gestures.taken();
                follow(&mut session, &[Event::ShortcutPressed]);
                let gestures = gestures.taken();
                let shown = gestures.iter().position(|gesture| gesture == SHOW_PANEL[0]);
                assert_eq!(gestures[shown.unwrap() - 1], resized, "{content}");
                follow(&mut session, &[Event::ShortcutPressed]);
            }
        }
    }

    /// The overlay is at the centre first. The windows keep their size, and an open panel moves too.
    #[tag(unit)]
    #[test]
    fn a_new_place_moves_the_band_its_button_and_the_panel_once_folded_or_open() {
        for opening in [&[][..], &[Event::ShortcutPressed]] {
            let (mut session, gestures) = started("");
            follow(&mut session, opening);
            for (place, moved) in [
                (OverlayPlace::Centre, None),
                (OverlayPlace::Left, Some(["16, 0", "70, 0", "16, 26"])),
                (OverlayPlace::Left, None),
                (
                    OverlayPlace::Right,
                    Some(["1756, 0", "1810, 0", "1264, 26"]),
                ),
                (OverlayPlace::Centre, Some(["886, 0", "940, 0", "640, 26"])),
            ] {
                gestures.taken();
                let chosen = Event::PlaceChosen(place);
                let ((), logs) = captured(|| follow(&mut session, &[chosen]));
                let moves = moved.map(|corners| {
                    let windows = ["the band", "the button", "the panel"].iter().zip(corners);
                    windows.map(|(name, corner)| format!("move {name} to {corner}"))
                });
                let moves: Vec<_> = moves.into_iter().flatten().collect();
                assert_eq!(gestures.taken(), moves, "{place:?}");
                let line = format!("Overlay place: {}", place.key());
                let line = moved.map(|_| (Level::INFO, line));
                assert_eq!(logs, Vec::from_iter(line));
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_card_opens_beside_the_panel_at_its_new_place_and_the_open_one_stays() {
        let events = [
            Event::ShortcutPressed,
            open_card("7"),
            from_card(PageMessage::PinCard),
            Event::PlaceChosen(OverlayPlace::Right),
            open_card("8"),
        ];
        let (gestures, _) = after("", &events);
        let moved = |gesture: &String| gesture.starts_with("move card");
        assert!(!gestures.iter().any(moved), "{gestures:?}");
        let second = "create card 1 at 944, 60, 304 x 728, visible".to_owned();
        assert!(gestures.contains(&second), "{gestures:?}");
    }

    #[tag(unit)]
    #[test]
    fn the_overlay_keeps_its_place_on_the_screen_of_the_game() {
        let (mut session, gestures) = started("");
        follow(&mut session, &[Event::PlaceChosen(OverlayPlace::Left)]);
        session.windows.system.game.set(GAME_ON_SECOND);
        gestures.taken();
        follow(&mut session, &[Event::ShortcutPressed]);
        assert_eq!(
            gestures.taken()[..6],
            [
                "move the band to 1952, 100",
                "resize the band to 148 x 26",
                "move the button to 2060, 100",
                "resize the button to 40 x 26",
                "move the panel to 1952, 152",
                "resize the panel to 640 x 474",
            ]
        );
        // changed there, it stays on that screen
        follow(&mut session, &[Event::PlaceChosen(OverlayPlace::Right)]);
        assert_eq!(
            gestures.taken(),
            [
                "move the band to 4152, 100",
                "move the button to 4260, 100",
                "move the panel to 3168, 152",
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_page_that_cannot_have_the_keyboard_is_a_failure_of_the_opening() {
        let refused = "give the keyboard to the page of the panel";
        let (gestures, logs) = after(refused, &[Event::ShortcutPressed]);
        assert_eq!(gestures, SHOW_PANEL);
        let failure = "Cannot show the panel of the overlay: refused";
        assert_eq!(logs, [(Level::ERROR, failure.to_owned())]);
    }

    #[tag(unit)]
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
            gestures[6..],
            [
                "load in the page of the panel: http://127.0.0.1:8080/overlay.html#/settings",
                "resize the panel to 640 x 300",
                "hide the panel",
                "raise the band",
                "raise the button",
                BAND_TOLD_FOLDED,
            ]
        );
    }

    #[tag(unit)]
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
            gestures[6..],
            [
                CREATE_CARD,
                NEVER_ACTIVATE_CARD,
                CREATE_CARD_PAGE,
                "resize card 0 to 304 x 200",
                "end of the page of card 0",
                "end of card 0",
                &told_closed("7"),
                "create card 1 at 1296, 60, 304 x 728, visible",
                "never activate card 1",
                "create the page of card 1, Page(Card(CardId(1)), Fold): \
                 http://127.0.0.1:8080/overlay.html#/card/7",
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_second_card_replaces_the_first_in_its_window() {
        let events = [Event::ShortcutPressed, open_card("7"), open_card("8")];
        let (gestures, _) = after("", &events);
        assert_eq!(
            gestures[9..],
            [
                "raise card 0",
                "load in the page of card 0: http://127.0.0.1:8080/overlay.html#/card/8",
                &told_closed("7"),
            ]
        );
    }

    #[tag(unit)]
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
            gestures[9..],
            [
                "load in the page of card 0: http://127.0.0.1:8080/overlay.html#/card/7/pinned",
                "create card 1 at 1616, 60, 304 x 728, visible",
                "never activate card 1",
                "create the page of card 1, Page(Card(CardId(1)), Fold): \
                 http://127.0.0.1:8080/overlay.html#/card/8",
                "disable the page of card 0",
                "the clicks go through card 0",
                "end of the page of card 1",
                "end of card 1",
                &told_closed("8"),
                "hide the panel",
                "raise the band",
                "raise the button",
                BAND_TOLD_FOLDED,
                &told_panel("card 0", false),
                "enable the page of card 0",
                "the clicks reach card 0",
                "show the panel",
                "bring the panel to the front",
                "raise the band",
                "raise the button",
                "give the keyboard to the page of the panel",
                BAND_TOLD_OPEN,
                &told_panel("card 0", true),
            ]
        );
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn a_card_moves_in_the_physical_pixels_of_the_screen() {
        let screen = Some(Screen {
            width: 3840,
            height: 2160,
            scale_factor: 1.5,
        });
        let (session, gestures) = started_on(screen, true, "");
        let mut session = session.unwrap();
        for event in [
            CENTRE,
            Event::ShortcutPressed,
            open_card("7"),
            from_card(PageMessage::GrabCard),
            from_card(PageMessage::MoveCard(-16, 41)),
        ] {
            session.follow(Happened::Event(event), &screen);
        }
        let made = gestures.taken();
        // 1616 - 16 and 60 + 41 logical pixels
        assert_eq!(
            made[made.len() - 2..],
            ["raise card 0", "move card 0 to 2400, 152"]
        );
    }

    /// Windows would give the keyboard to any window once the card closes, and a pinned card
    /// would keep it once the panel is hidden: the panel takes it back first.
    #[tag(unit)]
    #[test]
    fn the_keyboard_held_by_a_card_goes_back_to_the_panel_first() {
        let pin = from_card(PageMessage::PinCard);
        let close = from_card(PageMessage::CloseCard);
        let front = "bring the panel to the front";
        let told = &*told_closed("7");
        for (events, made) in [
            (
                &[close][..],
                &[front, "end of the page of card 0", "end of card 0", told][..],
            ),
            (
                &[Event::Page(Window::Panel, PageMessage::CloseCards)],
                &[front, "end of the page of card 0", "end of card 0", told],
            ),
            (
                &[Event::ShortcutPressed],
                &[
                    front,
                    "end of the page of card 0",
                    "end of card 0",
                    told,
                    "hide the panel",
                    "raise the band",
                    "raise the button",
                    BAND_TOLD_FOLDED,
                ],
            ),
            (
                &[pin, Event::ShortcutPressed],
                &[
                    "load in the page of card 0: http://127.0.0.1:8080/overlay.html#/card/7/pinned",
                    "disable the page of card 0",
                    "the clicks go through card 0",
                    front,
                    "hide the panel",
                    "raise the band",
                    "raise the button",
                    BAND_TOLD_FOLDED,
                    &told_panel("card 0", false),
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
    #[tag(unit)]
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
            [
                "end of the page of card 0",
                "end of card 0",
                &told_closed("7"),
            ]
        );
    }

    #[tag(unit)]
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
    #[tag(unit)]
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
            assert_eq!(gestures[6..6 + tried.len()], *tried);
            assert_eq!(
                gestures[6 + tried.len()..],
                [
                    &told_closed("7"),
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

    #[tag(unit)]
    #[test]
    fn a_card_that_cannot_load_its_page_closes() {
        let refused = "load in the page of card 0: http://127.0.0.1:8080/overlay.html#/card/8";
        let events = [Event::ShortcutPressed, open_card("7"), open_card("8")];
        let (gestures, logs) = after(refused, &events);
        assert_eq!(
            gestures[9..],
            [
                "raise card 0",
                refused,
                "end of the page of card 0",
                "end of card 0",
                &told_closed("8"),
                &told_closed("7"),
            ]
        );
        let failure = "Cannot change a card of the overlay: refused";
        assert_eq!(logs, [(Level::ERROR, failure.to_owned())]);
    }

    /// The gesture that creates the list of the copies, when no card is open.
    const CREATE_LIST: &str = CREATE_CARD;
    const CREATE_LIST_PAGE: &str = "create the page of card 0, Page(Copies, Fold): \
                                    http://127.0.0.1:8080/overlay.html#/copies/7";

    fn open_copies(key: &str) -> Event {
        Event::Page(Window::Panel, PageMessage::OpenCopies(key.to_owned()))
    }

    /// The gesture that tells the page of the panel that the list no longer shows the row `key`.
    fn told_copies_closed(key: &str) -> String {
        format!(
            "run in the page of the panel: window.overlayShell?.receive(\
             {{\"itemId\":\"{key}\",\"type\":\"copiesClosed\"}})"
        )
    }

    /// Like a card: visible without being shown, never activated, and destroyed at its end.
    #[tag(unit)]
    #[test]
    fn the_list_of_the_copies_is_created_at_its_opening_and_ends_with_its_page_first() {
        let close = Event::Page(Window::Copies, PageMessage::CloseCopies);
        let events = [
            Event::ShortcutPressed,
            open_copies("7"),
            height(Window::Copies, 200),
            open_copies("8"),
            Event::PlaceChosen(OverlayPlace::Left),
            close,
        ];
        let (gestures, logs) = after("", &events);
        assert_eq!(
            gestures[6..],
            [
                CREATE_LIST,
                NEVER_ACTIVATE_CARD,
                CREATE_LIST_PAGE,
                "resize card 0 to 304 x 200",
                "raise card 0",
                "load in the page of card 0: http://127.0.0.1:8080/overlay.html#/copies/8",
                &told_copies_closed("7"),
                "move the band to 16, 0",
                "move the button to 70, 0",
                "move the panel to 16, 26",
                "move card 0 to 672, 60",
                "end of the page of card 0",
                "end of card 0",
                &told_copies_closed("8"),
            ]
        );
        assert_eq!(logs.len(), 1, "the new place: {logs:?}");
    }

    /// Neither the band nor the keyboard moves with it, and the panel is neither hidden nor shown.
    #[tag(unit)]
    #[test]
    fn the_panel_only_moves_to_make_room_for_the_list_of_the_copies() {
        let (session, gestures) = started_beside(GAME_ON_SECOND, Some(SCREEN), true, "");
        let mut session = session.unwrap();
        follow(&mut session, &[CENTRE, Event::ShortcutPressed]);
        gestures.taken();
        follow(&mut session, &[open_copies("7"), open_copies("7")]);
        assert_eq!(
            gestures.taken(),
            [
                "move the panel to 1920, 152",
                "create card 0 at 3232, 152, 304 x 474, visible",
                NEVER_ACTIVATE_CARD,
                CREATE_LIST_PAGE,
                "end of the page of card 0",
                "end of card 0",
                &told_copies_closed("7"),
                "move the panel to 2560, 152",
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_key_of_the_panel_runs_in_the_page_of_the_list_of_the_copies() {
        let key = Event::Page(Window::Panel, PageMessage::CopyKey(CopyKey::Choose));
        let events = [
            Event::ShortcutPressed,
            open_card("7"),
            open_copies("7"),
            key,
        ];
        let (gestures, logs) = after("", &events);
        assert_eq!(
            gestures.last().unwrap(),
            "run in the page of card 1: \
             window.overlayShell?.receive({\"type\":\"chooseCopy\"})"
        );
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn a_gesture_on_the_list_of_the_copies_leaves_the_card_alone_and_the_reverse() {
        let events = [
            Event::ShortcutPressed,
            open_card("7"),
            open_copies("7"),
            height(Window::Copies, 200),
            height(CARD, 300),
            open_copies("7"),
            from_card(PageMessage::CloseCard),
        ];
        let (gestures, _) = after("", &events);
        assert_eq!(
            gestures[9..],
            [
                "create card 1 at 1296, 60, 304 x 728, visible",
                "never activate card 1",
                "create the page of card 1, Page(Copies, Fold): \
                 http://127.0.0.1:8080/overlay.html#/copies/7",
                "move card 0 to 1616, 60",
                "resize card 1 to 304 x 200",
                "resize card 0 to 304 x 300",
                "end of the page of card 1",
                "end of card 1",
                &told_copies_closed("7"),
                "move card 0 to 1296, 60",
                "end of the page of card 0",
                "end of card 0",
                &told_closed("7"),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_list_of_the_copies_that_cannot_be_created_is_logged_and_nothing_is_left_of_it() {
        let end = "end of card 0";
        for (refused, tried, reason) in [
            (CREATE_LIST, &[CREATE_LIST][..], "refused"),
            (
                NEVER_ACTIVATE_CARD,
                &[CREATE_LIST, NEVER_ACTIVATE_CARD, end],
                "the list of the copies can take the keyboard",
            ),
            (
                CREATE_LIST_PAGE,
                &[CREATE_LIST, NEVER_ACTIVATE_CARD, CREATE_LIST_PAGE, end],
                "refused",
            ),
        ] {
            let (gestures, logs) = after(refused, &[Event::ShortcutPressed, open_copies("7")]);
            let told = &*told_copies_closed("7");
            assert_eq!(gestures[6..], [tried, &[told]].concat());
            let failure = format!("Cannot show the list of the copies of the overlay: {reason}");
            assert_eq!(logs, [(Level::ERROR, failure)]);
        }
    }

    /// Its page may take the foreground, like that of a card.
    #[tag(unit)]
    #[test]
    fn the_keyboard_held_by_the_list_of_the_copies_goes_back_to_the_panel_first() {
        let front = "bring the panel to the front";
        let end = ["end of the page of card 0", "end of card 0"];
        for (event, made) in [
            (open_copies("7"), &[][..]),
            (
                Event::ShortcutPressed,
                &[
                    "hide the panel",
                    "raise the band",
                    "raise the button",
                    BAND_TOLD_FOLDED,
                ],
            ),
        ] {
            for (refused, line) in [
                ("", None),
                (
                    front,
                    Some("Windows left the keyboard to the list of the copies of the overlay"),
                ),
            ] {
                let (mut session, gestures) = started(refused);
                captured(|| follow(&mut session, &[Event::ShortcutPressed, open_copies("7")]));
                gestures.taken();
                session.windows.system.foreground.set(Some(FIRST_CARD));
                let ((), logs) = captured(|| follow(&mut session, std::slice::from_ref(&event)));
                let told = &*told_copies_closed("7");
                assert_eq!(
                    gestures.taken(),
                    [&[front][..], &end, &[told], made].concat()
                );
                let line = line.map(|line| (Level::WARN, line.to_owned()));
                assert_eq!(logs, Vec::from_iter(line));
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn the_list_of_the_copies_in_the_foreground_is_a_window_of_the_overlay() {
        let (mut session, gestures) = started("");
        follow(&mut session, &[Event::ShortcutPressed, open_copies("7")]);
        wake(&mut session, LOOK_PAUSE, PANEL);
        gestures.taken();
        for _ in 0..3 {
            wake(&mut session, LOOK_PAUSE, Some(FIRST_CARD));
        }
        assert_eq!(gestures.taken(), Vec::<String>::new());
        assert_eq!(session.windows.system.asked.take(), Vec::<isize>::new());
    }

    #[tag(unit)]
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

    #[tag(unit)]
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

    /// The handle of the window of the game.
    const GAME: Option<isize> = Some(77);
    /// The handle of a window of another application.
    const BROWSER: Option<isize> = Some(88);
    const PANEL: Option<isize> = Some(0);

    #[tag(unit)]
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

    #[tag(unit)]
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
                &told_closed("7"),
                "hide the panel",
                "raise the band",
                "raise the button",
                BAND_TOLD_FOLDED,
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

    #[tag(unit)]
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
        assert_eq!(session.windows.system.asked.take(), Vec::<isize>::new());
        wake(&mut session, LOOK_PAUSE, Some(FIRST_CARD));
        assert_eq!(session.windows.system.asked.take(), [FIRST_CARD]);
    }

    #[tag(unit)]
    #[test]
    fn another_application_than_the_game_leaves_the_panel_open() {
        let (mut session, gestures) = started("");
        follow(&mut session, &[Event::ShortcutPressed]);
        wake(&mut session, LOOK_PAUSE, PANEL);
        gestures.taken();
        for _ in 0..3 {
            wake(&mut session, LOOK_PAUSE, BROWSER);
        }
        assert_eq!(gestures.taken(), Vec::<String>::new());
        wake(&mut session, LOOK_PAUSE, GAME);
        wake(&mut session, LOOK_PAUSE, GAME);
        assert_eq!(
            gestures.taken(),
            [
                "hide the panel",
                "raise the band",
                "raise the button",
                BAND_TOLD_FOLDED
            ]
        );
    }

    /// Finding the process of a window costs far more than a look.
    #[tag(unit)]
    #[test]
    fn a_window_that_stays_in_the_foreground_is_asked_once_per_opening_whether_it_is_the_game() {
        let (mut session, _) = started("");
        for _ in 0..2 {
            follow(&mut session, &[Event::ShortcutPressed]);
            for window in [BROWSER, BROWSER, None, BROWSER, GAME, PANEL, GAME, BROWSER] {
                wake(&mut session, LOOK_PAUSE, window);
            }
            assert_eq!(session.windows.system.asked.take(), [88, 77, 88]);
            follow(&mut session, &[Event::ShortcutPressed]);
        }
    }

    #[tag(unit)]
    #[test]
    fn the_loop_ends_when_the_overlay_stops_or_when_a_window_is_closed() {
        for happened in [
            Happened::Event(Event::Tray(TrayOrder::Stop)),
            Happened::OfWindow("the button".to_owned(), WindowEvent::CloseRequested),
        ] {
            let (mut session, gestures) = started("");
            assert_eq!(session.follow(happened, &Some(SCREEN)), ControlFlow::Exit);
            assert_eq!(gestures.taken(), Vec::<String>::new());
        }
    }

    #[tag(unit)]
    #[test]
    fn the_loop_ends_with_a_code_of_its_own_when_the_player_stops_the_overlay_in_the_panel() {
        let quit = || Happened::Event(Event::Page(Window::Panel, PageMessage::Quit));
        let close =
            |window: &str| Happened::OfWindow(window.to_owned(), WindowEvent::CloseRequested);
        for (happened, code) in [
            (quit(), 10),
            (close("the panel"), 10),
            (close("the band"), 0),
            (close("card 0"), 0),
            (Happened::Event(Event::BackendLost), 0),
        ] {
            let (mut session, _) = started("");
            follow(&mut session, &[Event::ShortcutPressed, open_card("7")]);
            let flow = session.follow(happened, &Some(SCREEN));
            assert_eq!(flow, ControlFlow::ExitWithCode(code));
        }
    }

    #[tag(unit)]
    #[test]
    fn the_end_closes_each_page_before_its_window_then_gives_the_shortcut_back() {
        let (mut session, gestures) = started("");
        let shortcut = shortcut_chosen("Ctrl+Space");
        follow(
            &mut session,
            &[
                shortcut,
                Event::ShortcutPressed,
                open_card("7"),
                open_copies("7"),
            ],
        );
        gestures.taken();
        drop(session);
        assert_eq!(
            gestures.taken(),
            [
                "end of the page of card 0",
                "end of card 0",
                "end of the page of card 1",
                "end of card 1",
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
