//! The window of the game: which one it is, and the screen it is on.
//!
//! A window is the one of the game when its process has the image of the game. Only the process
//! that owns a window, its place and whether it is shown are asked to Windows: never its title
//! nor its content.

use std::fmt::{self, Display, Formatter};

use d2r_app::settings::overlay_place::OverlayPlace;
use d2r_infra::game_probe::ProcessProbe;

use crate::placement::{Places, Screen};
use crate::win32;

/// A rectangle of the desktop, in physical pixels. The main screen starts at 0, 0: another one
/// can start at negative coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Area {
    pub(crate) left: i32,
    pub(crate) top: i32,
    pub(crate) right: i32,
    pub(crate) bottom: i32,
}

impl Area {
    /// How many pixels the two areas share.
    fn shared_with(self, other: Area) -> i64 {
        let shared = |start: i32, end: i32, other_start: i32, other_end: i32| {
            (i64::from(end.min(other_end)) - i64::from(start.max(other_start))).max(0)
        };
        shared(self.left, self.right, other.left, other.right)
            * shared(self.top, self.bottom, other.top, other.bottom)
    }
}

/// A screen and its place on the desktop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Monitor {
    /// Physical pixels between the left side of the main screen and that of this one.
    pub(crate) left: i32,
    /// Physical pixels between the top of the main screen and that of this one.
    pub(crate) top: i32,
    pub(crate) screen: Screen,
}

impl Monitor {
    /// The main screen, where Windows puts the origin of the desktop.
    pub(crate) fn main(screen: Screen) -> Monitor {
        Monitor {
            left: 0,
            top: 0,
            screen,
        }
    }

    /// The places of the windows on this screen, for an overlay at `place` of its top edge.
    pub(crate) fn places(self, place: OverlayPlace) -> Places {
        Places::on(self.screen, place)
    }

    fn area(self) -> Area {
        Area {
            left: self.left,
            top: self.top,
            right: self.left.saturating_add_unsigned(self.screen.width),
            bottom: self.top.saturating_add_unsigned(self.screen.height),
        }
    }
}

/// The monitor that the overlay goes to. Its text is for the logs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Chosen {
    pub(crate) monitor: Monitor,
    /// Whether the window of the game is on it, or was not found.
    game_found: bool,
}

impl Display for Chosen {
    fn fmt(&self, text: &mut Formatter<'_>) -> fmt::Result {
        let Monitor { left, top, screen } = self.monitor;
        let which = if self.game_found {
            "the screen of the game"
        } else {
            "the main screen, no window of the game found"
        };
        let (width, height) = (screen.width, screen.height);
        write!(text, "{which}: {width} x {height} at {left}, {top}")
    }
}

/// The one of `monitors` that holds the largest part of the window of the game, at `game`. The
/// `main` screen when there is no such window, or when it is on none of them.
pub(crate) fn chosen(game: Option<Area>, monitors: &[Monitor], main: Screen) -> Chosen {
    let of_game = game.and_then(|game| {
        monitors
            .iter()
            .map(|monitor| (monitor.area().shared_with(game), *monitor))
            .filter(|(shared, _)| *shared > 0)
            .max_by_key(|(shared, _)| *shared)
    });
    Chosen {
        monitor: of_game.map_or(Monitor::main(main), |(_, monitor)| monitor),
        game_found: of_game.is_some(),
    }
}

/// What is asked about the windows of every program, one question each. A window is given by its
/// handle.
pub(crate) trait AllWindows {
    /// The windows that are not inside another one. Those that are shown come from the front to
    /// the back.
    fn top_level(&self) -> Vec<isize>;

    /// Whether `window` is visible and not minimised.
    fn is_shown(&self, window: isize) -> bool;

    /// The identifier of the process that owns `window`.
    fn owner(&self, window: isize) -> u32;

    /// Those of `processes`, given by their identifiers, that are the game. One question costs
    /// about 10 ms, whatever the number of processes.
    fn game_among(&self, processes: &[u32]) -> Vec<u32>;

    /// The place of `window`, none if it no longer exists.
    fn area(&self, window: isize) -> Option<Area>;
}

/// Whether `window` is one of the game.
pub(crate) fn is_of_game(windows: &impl AllWindows, window: isize) -> bool {
    !windows.game_among(&[windows.owner(window)]).is_empty()
}

/// The place of the window of the game, the front one if it has several. None when the game does
/// not run or when its window is minimised.
pub(crate) fn area_of_game(windows: &impl AllWindows) -> Option<Area> {
    let mut shown = windows.top_level();
    shown.retain(|window| windows.is_shown(*window));
    let owners: Vec<u32> = shown.iter().map(|window| windows.owner(*window)).collect();
    let game = windows.game_among(&owners);
    let front = owners.iter().position(|owner| game.contains(owner))?;
    windows.area(shown[front])
}

/// The windows of the Windows session.
pub(crate) struct UserWindows {
    game: ProcessProbe,
}

impl UserWindows {
    pub(crate) fn new() -> UserWindows {
        UserWindows {
            game: ProcessProbe::d2r(),
        }
    }
}

impl AllWindows for UserWindows {
    fn top_level(&self) -> Vec<isize> {
        win32::top_level_windows()
    }

    fn is_shown(&self, window: isize) -> bool {
        win32::is_shown(window)
    }

    fn owner(&self, window: isize) -> u32 {
        win32::owner(window)
    }

    fn game_among(&self, processes: &[u32]) -> Vec<u32> {
        self.game.among(processes)
    }

    fn area(&self, window: isize) -> Option<Area> {
        win32::area(window)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::env;
    use std::process;

    use d2r_infra::game_probe::ProcessProbe;
    use d2r_test_tag::tag;

    use super::{AllWindows, Area, Chosen, Monitor, UserWindows, area_of_game, chosen, is_of_game};
    use crate::placement::Screen;
    use crate::win32::samples::desktop;

    const fn area(left: i32, top: i32, right: i32, bottom: i32) -> Area {
        Area {
            left,
            top,
            right,
            bottom,
        }
    }

    const MAIN: Monitor = Monitor {
        left: 0,
        top: 0,
        screen: Screen {
            width: 1920,
            height: 1080,
            scale_factor: 1.0,
        },
    };
    const RIGHT: Monitor = Monitor {
        left: 1920,
        top: -200,
        screen: Screen {
            width: 2560,
            height: 1440,
            scale_factor: 1.0,
        },
    };
    const LEFT: Monitor = Monitor {
        left: -1280,
        top: 0,
        screen: Screen {
            width: 1280,
            height: 1024,
            scale_factor: 1.0,
        },
    };
    const ALL: [Monitor; 3] = [LEFT, MAIN, RIGHT];

    fn chosen_for(game: Option<Area>) -> Chosen {
        chosen(game, &ALL, MAIN.screen)
    }

    #[tag(unit)]
    #[test]
    fn the_screen_is_the_one_that_holds_the_largest_part_of_the_window_of_the_game() {
        for (game, monitor) in [
            // without a border, over a whole screen
            (area(0, 0, 1920, 1080), MAIN),
            (area(1920, -200, 4480, 1240), RIGHT),
            (area(-1280, 0, 0, 1024), LEFT),
            // in a window over two screens
            (area(1000, 100, 2800, 900), MAIN),
            (area(1100, 100, 2900, 900), RIGHT),
            (area(-900, 100, 800, 900), LEFT),
            // over all of them, and partly out of the desktop
            (area(-9000, -9000, 9000, 9000), RIGHT),
            (area(-1300, 1023, -1279, 2000), LEFT),
        ] {
            let expected = Chosen {
                monitor,
                game_found: true,
            };
            assert_eq!(chosen_for(Some(game)), expected, "{game:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_screen_is_the_main_one_without_a_window_of_the_game_in_view() {
        for game in [
            None,
            // where Windows puts a minimised window
            Some(area(-32000, -32000, -31840, -31972)),
            // right beside the screens, and without a size
            Some(area(4480, 0, 5000, 500)),
            Some(area(0, 1080, 500, 1500)),
            Some(area(2000, 100, 2000, 100)),
        ] {
            let expected = Chosen {
                monitor: MAIN,
                game_found: false,
            };
            assert_eq!(chosen_for(game), expected, "{game:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_logs_name_the_screen_by_its_size_and_its_place() {
        assert_eq!(
            chosen_for(Some(area(1920, 0, 3000, 900))).to_string(),
            "the screen of the game: 2560 x 1440 at 1920, -200"
        );
        assert_eq!(
            chosen_for(None).to_string(),
            "the main screen, no window of the game found: 1920 x 1080 at 0, 0"
        );
    }

    /// The process of the game in [`FakeWindows`].
    const GAME: u32 = 40;

    /// Windows given by their handle, whether they are shown and the process that owns them.
    /// Notes the processes of each question.
    struct FakeWindows {
        windows: Vec<(isize, bool, u32)>,
        looked_at: RefCell<Vec<Vec<u32>>>,
    }

    impl FakeWindows {
        fn new(windows: &[(isize, bool, u32)]) -> FakeWindows {
            FakeWindows {
                windows: windows.to_vec(),
                looked_at: RefCell::default(),
            }
        }

        fn find(&self, window: isize) -> (isize, bool, u32) {
            let found = self.windows.iter().find(|(handle, ..)| *handle == window);
            *found.expect("a window of the list")
        }
    }

    impl AllWindows for FakeWindows {
        fn top_level(&self) -> Vec<isize> {
            self.windows.iter().map(|(handle, ..)| *handle).collect()
        }

        fn is_shown(&self, window: isize) -> bool {
            self.find(window).1
        }

        fn owner(&self, window: isize) -> u32 {
            self.find(window).2
        }

        fn game_among(&self, processes: &[u32]) -> Vec<u32> {
            self.looked_at.borrow_mut().push(processes.to_vec());
            let game = processes.iter().filter(|process| **process == GAME);
            game.copied().collect()
        }

        /// The left side is the handle of the window.
        fn area(&self, window: isize) -> Option<Area> {
            let left = window.try_into().unwrap();
            Some(area(left, 0, 1920, 1080))
        }
    }

    #[tag(unit)]
    #[test]
    fn the_window_of_the_game_is_the_front_one_that_its_process_shows() {
        let windows = [
            (1, true, 7),
            (2, false, GAME),
            (3, true, GAME),
            (4, true, GAME),
        ];
        let windows = FakeWindows::new(&windows);
        assert_eq!(area_of_game(&windows), Some(area(3, 0, 1920, 1080)));
        // one question for all the windows, without the hidden ones
        assert_eq!(windows.looked_at.take(), [[7, GAME, GAME]]);
    }

    #[tag(unit)]
    #[test]
    fn no_window_of_the_game_is_found_when_it_does_not_run_or_when_it_is_minimised() {
        for windows in [&[][..], &[(1, true, 7)], &[(1, true, 7), (2, false, GAME)]] {
            let windows = FakeWindows::new(windows);
            assert_eq!(area_of_game(&windows), None);
        }
    }

    #[tag(unit)]
    #[test]
    fn a_window_is_of_the_game_by_the_process_that_owns_it() {
        let windows = FakeWindows::new(&[(1, true, 7), (2, true, GAME)]);
        assert!(!is_of_game(&windows, 1));
        assert!(is_of_game(&windows, 2));
    }

    /// The test program takes the place of the game.
    #[tag(unit)]
    #[test]
    fn the_process_of_the_game_is_recognised_by_its_image() {
        let test = env::current_exe().unwrap();
        let windows = UserWindows {
            game: ProcessProbe::named(test.file_name().unwrap().to_str().unwrap()),
        };
        assert_eq!(windows.game_among(&[process::id()]), [process::id()]);
        let none = UserWindows::new().game_among(&[process::id()]);
        assert_eq!(none, Vec::<u32>::new());
    }

    /// The desktop itself is a window, always shown, that covers the main screen at least. It is
    /// only read.
    #[tag(unit)]
    #[test]
    fn the_real_windows_are_listed_with_their_place() {
        let windows = UserWindows::new();
        assert!(windows.top_level().len() > 1);
        let desktop = desktop();
        assert!(windows.owner(desktop) > 1);
        assert!(windows.is_shown(desktop));
        assert!(!windows.is_shown(0));
        let place = windows.area(desktop).expect("the place of the desktop");
        assert!(place.right > place.left);
        assert!(place.bottom > place.top);
        assert_eq!(windows.area(0), None);
    }
}
