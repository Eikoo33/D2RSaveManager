//! The Win32 calls of the windows that `tao` and `wry` do not offer. It is the only module of
//! the project allowed to hold `unsafe` code, and it holds nothing else.
#![allow(unsafe_code)]

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GWL_EXSTYLE, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect,
    GetWindowThreadProcessId, HWND_TOP, IsIconic, IsWindowVisible, MA_NOACTIVATE, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, WM_MOUSEACTIVATE,
    WS_EX_LAYERED, WS_EX_TRANSPARENT,
};
use windows::core::BOOL;

use crate::game_window::Area;

/// Number of the subclass of [`never_activate`], its own among those of a window.
const NEVER_ACTIVATE: usize = 1;

/// Asks Windows to put `window` in the foreground, which gives it the keyboard. False when
/// Windows refuses. No key is ever simulated, unlike `Window::set_focus` of `tao`, which sends a
/// left Alt after a refusal.
pub(crate) fn take_foreground(window: HWND) -> bool {
    // SAFETY: the call takes no pointer to data, and refuses a window that does not exist.
    unsafe { SetForegroundWindow(window) }.as_bool()
}

/// The handle of the window in the foreground, none for an instant while it changes.
pub(crate) fn foreground() -> Option<isize> {
    // SAFETY: the call takes nothing and only returns a handle.
    let window = unsafe { GetForegroundWindow() };
    (!window.is_invalid()).then_some(window.0 as isize)
}

/// The windows of every program, without those inside another window. Those that are shown come
/// from the front to the back.
pub(crate) fn top_level_windows() -> Vec<isize> {
    let mut windows: Vec<isize> = vec![];
    // SAFETY: `add` has the signature expected and is only called during this call, on this
    // thread, with the address of `windows`, that nothing else uses meanwhile.
    let _ = unsafe { EnumWindows(Some(add), LPARAM(&raw mut windows as isize)) };
    windows
}

/// Adds `window` to a list, then asks for the next one.
///
/// # Safety
///
/// Called by Windows only, for [`top_level_windows`]: `list` is the address of its list.
unsafe extern "system" fn add(window: HWND, list: LPARAM) -> BOOL {
    // SAFETY: see above, the list exists and nothing else uses it.
    unsafe { &mut *(list.0 as *mut Vec<isize>) }.push(window.0 as isize);
    true.into()
}

/// The identifier of the process that owns `window`, 0 if the window does not exist.
pub(crate) fn owner(window: isize) -> u32 {
    let mut process = 0;
    // SAFETY: the call only writes in `process`, which lives longer than it, and refuses a window
    // that does not exist.
    unsafe { GetWindowThreadProcessId(HWND(window as *mut _), Some(&raw mut process)) };
    process
}

/// Whether `window` is visible and not minimised.
pub(crate) fn is_shown(window: isize) -> bool {
    let window = HWND(window as *mut _);
    // SAFETY: the calls take no pointer to data, and refuse a window that does not exist.
    unsafe { !IsIconic(window).as_bool() && IsWindowVisible(window).as_bool() }
}

/// The place of `window` on the desktop, none if it does not exist.
pub(crate) fn area(window: isize) -> Option<Area> {
    let mut place = RECT::default();
    // SAFETY: the call only writes in `place`, which lives longer than it, and refuses a window
    // that does not exist.
    unsafe { GetWindowRect(HWND(window as *mut _), &raw mut place) }.ok()?;
    Some(Area {
        left: place.left,
        top: place.top,
        right: place.right,
        bottom: place.bottom,
    })
}

/// Enables or disables `window`: disabled, it receives neither the mouse nor the keyboard.
pub(crate) fn enable(window: HWND, enabled: bool) {
    // SAFETY: the call takes no pointer to data, and refuses a window that does not exist. Its
    // answer only says whether the window was disabled before.
    let _ = unsafe { EnableWindow(window, enabled) };
}

/// Whether the mouse goes through `window` and what it holds, to the window under it, even one of
/// another program. `Window::set_ignore_cursor_events` of `tao` sets the same styles, then shows
/// the window again, in a way that activates it.
pub(crate) fn pass_clicks(window: HWND, through: bool) {
    // SAFETY: the call only reads a number, and refuses a window that does not exist.
    let mut style = unsafe { GetWindowLongPtrW(window, GWL_EXSTYLE) };
    for skipped in [WS_EX_TRANSPARENT.0 as isize, WS_EX_LAYERED.0 as isize] {
        style = if through {
            style | skipped
        } else {
            style & !skipped
        };
    }
    // SAFETY: the value is a style, no pointer. Windows refuses a window that does not exist.
    unsafe { SetWindowLongPtrW(window, GWL_EXSTYLE, style) };
}

/// Puts `window` above the others of its kind (those always on top, for the overlay), without
/// activating it.
pub(crate) fn raise(window: HWND) {
    let only_the_order = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
    // SAFETY: the call takes no pointer to data, and refuses a window that does not exist.
    let _ = unsafe { SetWindowPos(window, Some(HWND_TOP), 0, 0, 0, 0, only_the_order) };
}

/// Makes `window` refuse to be activated by a click, which would take the keyboard. The style
/// `WS_EX_NOACTIVATE` is not enough between two windows of one process. False when Windows
/// refuses the change.
pub(crate) fn never_activate(window: HWND) -> bool {
    // SAFETY: `refuse_activation` lives for the whole program, has the signature expected and
    // reads no data of the subclass. Windows refuses a window that does not exist.
    unsafe { SetWindowSubclass(window, Some(refuse_activation), NEVER_ACTIVATE, 0) }.as_bool()
}

/// Answers "do not activate" to a click, and leaves every other message to the window.
///
/// # Safety
///
/// Called by Windows only, for a window given to [`never_activate`].
unsafe extern "system" fn refuse_activation(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    if message == WM_MOUSEACTIVATE {
        return LRESULT(MA_NOACTIVATE as isize);
    }
    // SAFETY: the arguments are those Windows gave for this message of this window.
    unsafe { DefSubclassProc(window, message, wparam, lparam) }
}

/// What only `unsafe` code can give, for the tests of the other modules.
#[cfg(test)]
pub(crate) mod samples {
    use tao::event::{DeviceId, ElementState, MouseButton, WindowEvent};
    use windows::Win32::UI::WindowsAndMessaging::GetDesktopWindow;

    /// The window of the desktop itself, always shown and never changed by a test.
    pub(crate) fn desktop() -> isize {
        // SAFETY: the call takes nothing and only returns a handle.
        unsafe { GetDesktopWindow() }.0 as isize
    }

    /// The button of a mouse pressed or released.
    pub(crate) fn mouse(state: ElementState, button: MouseButton) -> WindowEvent<'static> {
        WindowEvent::MouseInput {
            // SAFETY: the identifier is only stored in an event read by the tests, never given
            // to a function of `tao`.
            device_id: unsafe { DeviceId::dummy() },
            state,
            button,
            modifiers: tao::keyboard::ModifiersState::empty(),
        }
    }
}

/// These tests use message-only windows: Windows never shows them, and they never get the
/// keyboard. One test needs a window of the desktop: it stays hidden too. [`take_foreground`] has no test: calling it could take the keyboard of the user.
#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, GW_CHILD, GW_HWNDNEXT, GWL_EXSTYLE, GWL_STYLE,
        GetForegroundWindow, GetWindow, GetWindowLongPtrW, GetWindowRect, HWND_MESSAGE, IsIconic,
        MA_ACTIVATE, MA_NOACTIVATE, SendMessageW, SetWindowLongPtrW, WINDOW_EX_STYLE,
        WM_GETTEXTLENGTH, WM_MOUSEACTIVATE, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TRANSPARENT,
        WS_MINIMIZE, WS_POPUP,
    };
    use windows::core::w;

    use super::samples::desktop;
    use super::{
        area, enable, foreground, is_shown, never_activate, owner, pass_clicks, raise,
        top_level_windows,
    };

    /// A window never shown, whose text is `seven..`, destroyed once dropped.
    struct Hidden(HWND);

    impl Hidden {
        /// A message-only window.
        fn new() -> Hidden {
            Hidden::inside(Some(HWND_MESSAGE))
        }

        /// A window of the desktop: Windows refuses `WS_EX_LAYERED` to a message-only one.
        fn of_the_desktop() -> Hidden {
            Hidden::inside(None)
        }

        fn inside(parent: Option<HWND>) -> Hidden {
            // SAFETY: every argument is valid: a class of the system, texts that live for the
            // whole program, no pointer to data. Without `WS_VISIBLE`, the window stays hidden.
            let window = unsafe {
                CreateWindowExW(
                    WS_EX_NOACTIVATE,
                    w!("STATIC"),
                    w!("seven.."),
                    WS_POPUP,
                    3,
                    4,
                    50,
                    60,
                    parent,
                    None,
                    None,
                    None,
                )
            };
            Hidden(window.expect("a hidden window"))
        }

        /// The answer of the window to `message`.
        fn answer(&self, message: u32) -> LRESULT {
            // SAFETY: the window belongs to this thread and the messages sent carry no pointer.
            unsafe { SendMessageW(self.0, message, Some(WPARAM(0)), Some(LPARAM(0))) }
        }

        /// Gives the window the style of a minimised one. It stays hidden.
        fn mark_minimised(&self) {
            // SAFETY: the window belongs to this thread, and the value is a style, no pointer.
            unsafe { SetWindowLongPtrW(self.0, GWL_STYLE, WS_MINIMIZE.0 as isize) };
            // SAFETY: the window exists until `self` is dropped.
            assert!(unsafe { IsIconic(self.0) }.as_bool());
        }

        fn extended_style(&self) -> WINDOW_EX_STYLE {
            // SAFETY: the window exists until `self` is dropped.
            let style = unsafe { GetWindowLongPtrW(self.0, GWL_EXSTYLE) };
            WINDOW_EX_STYLE(style.try_into().expect("32 bits"))
        }

        fn enabled(&self) -> bool {
            // SAFETY: the window exists until `self` is dropped.
            unsafe { IsWindowEnabled(self.0) }.as_bool()
        }
    }

    impl Hidden {
        /// Where the window is, and its size.
        fn place(&self) -> RECT {
            let mut place = RECT::default();
            // SAFETY: the window exists until `self` is dropped, and the call only writes in
            // `place`, which lives longer than it.
            unsafe { GetWindowRect(self.0, &mut place) }.expect("the place of the window");
            place
        }

        /// Whether the window comes before `other`, from the top to the bottom.
        fn is_above(&self, other: &Hidden) -> bool {
            let next = |window: HWND| {
                // SAFETY: the call only reads the order of the windows, and refuses a window
                // that no longer exists.
                unsafe { GetWindow(window, GW_HWNDNEXT) }.ok()
            };
            std::iter::successors(Some(self.0), |window| next(*window)).any(|it| it == other.0)
        }
    }

    impl Drop for Hidden {
        fn drop(&mut self) {
            // SAFETY: the window was created by this thread and is destroyed once.
            unsafe { DestroyWindow(self.0) }.expect("the end of the window");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_disabled_window_no_longer_receives_the_mouse_until_it_is_enabled() {
        let window = Hidden::new();
        assert!(window.enabled());
        enable(window.0, false);
        assert!(!window.enabled());
        enable(window.0, true);
        assert!(window.enabled());
    }

    /// Windows skips a window that has these two styles, with its children, when it looks for the
    /// one under the mouse.
    #[tag(unit)]
    #[test]
    fn the_clicks_go_through_a_window_until_they_reach_it_again() {
        let window = Hidden::of_the_desktop();
        let clickable = window.extended_style();
        assert!(clickable.contains(WS_EX_NOACTIVATE));
        for (through, style) in [
            (true, clickable | WS_EX_TRANSPARENT | WS_EX_LAYERED),
            (true, clickable | WS_EX_TRANSPARENT | WS_EX_LAYERED),
            (false, clickable),
            (false, clickable),
        ] {
            pass_clicks(window.0, through);
            assert_eq!(window.extended_style(), style, "{through}");
            assert!(!is_shown(window.0.0 as isize));
        }
    }

    /// The other tests also create windows: only the order of these two counts.
    #[tag(unit)]
    #[test]
    fn a_raised_window_goes_above_the_others() {
        let [one, other] = [Hidden::new(), Hidden::new()];
        for (above, below) in [(&one, &other), (&other, &one), (&one, &other)] {
            let place = above.place();
            raise(above.0);
            assert_eq!(above.place(), place);
            assert!(above.is_above(below));
            assert!(!below.is_above(above));
        }
    }

    #[tag(unit)]
    #[test]
    fn a_click_no_longer_activates_the_window_and_its_other_messages_go_on() {
        let window = Hidden::new();
        assert_eq!(
            window.answer(WM_MOUSEACTIVATE),
            LRESULT(MA_ACTIVATE as isize)
        );
        assert!(never_activate(window.0));
        assert_eq!(
            window.answer(WM_MOUSEACTIVATE),
            LRESULT(MA_NOACTIVATE as isize)
        );
        assert_eq!(window.answer(WM_GETTEXTLENGTH), LRESULT(7));
    }

    /// The foreground is only read: nothing changes on the desktop of the user.
    #[tag(unit)]
    #[test]
    fn the_window_in_the_foreground_is_the_one_windows_gives() {
        let given = || {
            // SAFETY: the call takes nothing and only returns a handle, never used as a window.
            let window = unsafe { GetForegroundWindow() };
            (!window.is_invalid()).then_some(window.0 as isize)
        };
        // read again when the foreground changes between the two calls
        assert!((0..100).any(|_| foreground() == given()));
    }

    /// The windows of the desktop are only listed. Windows puts hidden ones, those of its text
    /// input, at the end of the list.
    #[tag(unit)]
    #[test]
    fn the_windows_of_every_program_are_listed_the_shown_ones_from_the_front_to_the_back() {
        let next = |window: HWND, which| {
            // SAFETY: the call only reads the order of the windows, and refuses a window that no
            // longer exists.
            unsafe { GetWindow(window, which) }.ok()
        };
        let listed = || {
            let front = next(HWND(desktop() as *mut _), GW_CHILD);
            let in_order: Vec<isize> =
                std::iter::successors(front, |window| next(*window, GW_HWNDNEXT))
                    .map(|window| window.0 as isize)
                    .collect();
            let windows = top_level_windows();
            let shown = |windows: &[isize]| -> Vec<isize> {
                let shown = windows.iter().filter(|window| is_shown(**window));
                shown.copied().collect()
            };
            (windows.len(), shown(&windows)) == (in_order.len(), shown(&in_order))
        };
        assert!(top_level_windows().len() > 1);
        // read again when the windows change meanwhile
        assert!((0..100).any(|_| listed()));
    }

    #[tag(unit)]
    #[test]
    fn a_window_is_owned_by_the_process_that_created_it() {
        assert_eq!(owner(Hidden::new().0.0 as isize), std::process::id());
        assert_eq!(owner(0), 0);
    }

    #[tag(unit)]
    #[test]
    fn a_window_is_shown_unless_it_is_hidden_or_minimised() {
        assert!(is_shown(desktop()));
        let window = Hidden::new();
        assert!(!is_shown(window.0.0 as isize));
        window.mark_minimised();
        assert!(!is_shown(window.0.0 as isize));
        assert!(!is_shown(0));
    }

    /// The desktop covers the main screen, whose corner is at 0, 0, and the other ones.
    #[tag(unit)]
    #[test]
    fn the_place_of_a_window_is_in_pixels_of_the_desktop() {
        let place = area(desktop()).expect("the place of the desktop");
        assert!(place.left.max(place.top) <= 0, "{place:?}");
        assert!(place.right.min(place.bottom) > 1, "{place:?}");
        assert_eq!(area(0), None);
    }

    #[tag(unit)]
    #[test]
    fn a_window_that_does_not_exist_is_not_changed() {
        assert!(!never_activate(HWND::default()));
    }
}
