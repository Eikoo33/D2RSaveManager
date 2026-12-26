//! The Win32 calls of the windows that `tao` and `wry` do not offer. It is the only module of
//! the project allowed to hold `unsafe` code, and it holds nothing else.
#![allow(unsafe_code)]

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, HWND_TOP, MA_NOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SetForegroundWindow, SetWindowPos, WM_MOUSEACTIVATE,
};

/// Number of the subclass of [`never_activate`], its own among those of a window.
const NEVER_ACTIVATE: usize = 1;

/// Asks Windows to put `window` in the foreground, which gives it the keyboard. False when
/// Windows refuses. No key is ever simulated, unlike `Window::set_focus` of `tao`, which sends a
/// left Alt after a refusal.
pub(crate) fn take_foreground(window: HWND) -> bool {
    // SAFETY: the call takes no pointer to data, and refuses a window that does not exist.
    unsafe { SetForegroundWindow(window) }.as_bool()
}

/// The handle of the window in the foreground, none for an instant while it changes. It is only
/// compared with those of the overlay: nothing is asked about the window itself.
pub(crate) fn foreground() -> Option<isize> {
    // SAFETY: the call takes nothing and only returns a handle.
    let window = unsafe { GetForegroundWindow() };
    (!window.is_invalid()).then_some(window.0 as isize)
}

/// Enables or disables `window`: disabled, it receives neither the mouse nor the keyboard.
pub(crate) fn enable(window: HWND, enabled: bool) {
    // SAFETY: the call takes no pointer to data, and refuses a window that does not exist. Its
    // answer only says whether the window was disabled before.
    let _ = unsafe { EnableWindow(window, enabled) };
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

/// Events that only `unsafe` code can build, for the tests of the other modules.
#[cfg(test)]
pub(crate) mod samples {
    use tao::event::{DeviceId, ElementState, MouseButton, WindowEvent};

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
/// keyboard. [`take_foreground`] has no test: calling it could take the keyboard of the user.
#[cfg(test)]
mod tests {
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, GW_HWNDNEXT, GetForegroundWindow, GetWindow, GetWindowRect,
        HWND_MESSAGE, MA_ACTIVATE, MA_NOACTIVATE, SendMessageW, WINDOW_EX_STYLE, WINDOW_STYLE,
        WM_GETTEXTLENGTH, WM_MOUSEACTIVATE,
    };
    use windows::core::w;

    use super::{enable, foreground, never_activate, raise};

    /// A message-only window whose text is `seven..`, destroyed once dropped.
    struct Hidden(HWND);

    impl Hidden {
        fn new() -> Hidden {
            // SAFETY: every argument is valid: a class of the system, texts that live for the
            // whole program, no pointer to data.
            let window = unsafe {
                CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    w!("STATIC"),
                    w!("seven.."),
                    WINDOW_STYLE(0),
                    3,
                    4,
                    50,
                    60,
                    Some(HWND_MESSAGE),
                    None,
                    None,
                    None,
                )
            };
            Hidden(window.expect("a message-only window"))
        }

        /// The answer of the window to `message`.
        fn answer(&self, message: u32) -> LRESULT {
            // SAFETY: the window belongs to this thread and the messages sent carry no pointer.
            unsafe { SendMessageW(self.0, message, Some(WPARAM(0)), Some(LPARAM(0))) }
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

    #[test]
    fn a_disabled_window_no_longer_receives_the_mouse_until_it_is_enabled() {
        let window = Hidden::new();
        assert!(window.enabled());
        enable(window.0, false);
        assert!(!window.enabled());
        enable(window.0, true);
        assert!(window.enabled());
    }

    /// The other tests also create windows: only the order of these two counts.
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

    #[test]
    fn a_window_that_does_not_exist_is_not_changed() {
        assert!(!never_activate(HWND::default()));
    }
}
