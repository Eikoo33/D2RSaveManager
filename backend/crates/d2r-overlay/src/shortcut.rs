//! The shortcut that opens and folds the overlay: the one of the settings, taken from the
//! system. When the system refuses it, the overlay keeps the one it had.

use d2r_app::settings::overlay_shortcut::OverlayShortcut;
use global_hotkey::Error;
use global_hotkey::hotkey::HotKey;

/// `shortcut` as the system takes it: `global-hotkey` reads every text of an [`OverlayShortcut`].
fn hot_key(shortcut: OverlayShortcut) -> HotKey {
    let read = shortcut.to_string().parse();
    read.expect("a key of the shortcuts of the overlay")
}

/// The shortcut that the overlay listens to, and the one refused to it. `T` is what the system
/// gives with a shortcut, which gives it back once dropped.
pub(crate) struct Shortcut<T> {
    listened: Option<(OverlayShortcut, T)>,
    refused: Option<OverlayShortcut>,
}

impl<T> Shortcut<T> {
    /// No shortcut yet.
    pub(crate) fn none() -> Shortcut<T> {
        Shortcut {
            listened: None,
            refused: None,
        }
    }

    /// Listens to the shortcut `wanted` by the settings, that `take` takes from the system: the
    /// former one is given back only once the new one is taken. A shortcut refused is logged once
    /// and tried again at each call. Whether what [`Shortcut::order`] says has changed.
    pub(crate) fn follow(
        &mut self,
        wanted: OverlayShortcut,
        take: impl FnOnce(HotKey) -> Result<T, Error>,
    ) -> bool {
        let listened = self.listened();
        if listened == Some(wanted) {
            return self.refused.take().is_some();
        }
        match take(hot_key(wanted)) {
            Ok(taken) => {
                tracing::info!("The overlay listens to the shortcut {wanted}");
                self.listened = Some((wanted, taken));
                self.refused = None;
                true
            }
            Err(error) => {
                let said = self.refused.replace(wanted) == Some(wanted);
                if !said {
                    let kept =
                        listened.map_or("has none".to_owned(), |kept| format!("keeps {kept}"));
                    let reason = reason(&error);
                    tracing::warn!("Shortcut {wanted} refused, the overlay {kept}: {reason}");
                }
                !said
            }
        }
    }

    /// The order that tells the page the shortcut listened to and the one refused, in JSON.
    pub(crate) fn order(&self) -> String {
        let text =
            |shortcut: Option<OverlayShortcut>| shortcut.map(|shortcut| shortcut.to_string());
        serde_json::json!({
            "listened": text(self.listened()),
            "refused": text(self.refused),
            "type": "shortcut",
        })
        .to_string()
    }

    fn listened(&self) -> Option<OverlayShortcut> {
        self.listened.as_ref().map(|(shortcut, _)| *shortcut)
    }
}

/// Why the system refuses a shortcut (English text for the logs).
fn reason(error: &Error) -> String {
    match error {
        Error::AlreadyRegistered(_) => "another program uses it already".to_owned(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use d2r_app::settings::overlay_shortcut::OverlayShortcut;
    use d2r_app::testing::log_capture::{Logged, captured};
    use d2r_test_tag::tag;
    use global_hotkey::Error;
    use global_hotkey::hotkey::{Code, HotKey, Modifiers};
    use tracing::Level;

    use super::{Shortcut, hot_key};

    fn shortcut(text: &str) -> OverlayShortcut {
        OverlayShortcut::parse(text).expect(text)
    }

    #[tag(unit)]
    #[test]
    fn each_key_of_a_shortcut_is_that_of_the_keyboard() {
        use Code::{
            Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9, F1, F2,
            F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG,
            KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU,
            KeyV, KeyW, KeyX, KeyY, KeyZ, Space, Tab,
        };
        let letters = [
            KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN,
            KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ,
        ];
        let digits = [
            Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
        ];
        let functions = [F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12];
        let keys = [("Space".to_owned(), Space), ("Tab".to_owned(), Tab)]
            .into_iter()
            .chain(('A'..='Z').map(String::from).zip(letters))
            .chain(('0'..='9').map(String::from).zip(digits))
            .chain((1..=12).map(|number| format!("F{number}")).zip(functions));
        let mut count = 0;
        for (key, code) in keys {
            let HotKey { mods, key, .. } = hot_key(shortcut(&format!("Ctrl+{key}")));
            assert_eq!((mods, key), (Modifiers::CONTROL, code));
            count += 1;
        }
        assert_eq!(count, 50);
    }

    #[tag(unit)]
    #[test]
    fn each_set_of_modifiers_is_held_and_the_shortcut_is_not_repeated() {
        let (ctrl, alt, shift) = (Modifiers::CONTROL, Modifiers::ALT, Modifiers::SHIFT);
        for (text, modifiers) in [
            ("Ctrl+Space", ctrl),
            ("Alt+Space", alt),
            ("Ctrl+Alt+Space", ctrl | alt),
            ("Ctrl+Shift+Space", ctrl | shift),
            ("Alt+Shift+Space", alt | shift),
            ("Ctrl+Alt+Shift+Space", ctrl | alt | shift),
        ] {
            let hot_key = hot_key(shortcut(text));
            assert_eq!(hot_key, HotKey::new(Some(modifiers), Code::Space), "{text}");
            assert!(!hot_key.repeat, "{text}");
        }
    }

    /// What is done to the system, in its order.
    #[derive(Clone, Default)]
    struct System(Rc<RefCell<Vec<String>>>);

    /// A shortcut taken from the system, given back once dropped.
    struct Taken {
        key: HotKey,
        system: System,
    }

    impl Drop for Taken {
        fn drop(&mut self) {
            self.system
                .0
                .borrow_mut()
                .push(format!("give {} back", self.key));
        }
    }

    impl System {
        /// Takes `key`, unless it is refused with `refusal`.
        fn take(&self, key: HotKey, refusal: Option<Error>) -> Result<Taken, Error> {
            self.0.borrow_mut().push(format!("take {key}"));
            match refusal {
                Some(error) => Err(error),
                None => Ok(Taken {
                    key,
                    system: self.clone(),
                }),
            }
        }

        /// What was done since the last call.
        fn done(&self) -> Vec<String> {
            self.0.take()
        }
    }

    /// Follows the shortcut `text` that the system gives, or refuses with `refusal`: whether
    /// something changed, and what is logged.
    fn follow(
        followed: &mut Shortcut<Taken>,
        system: &System,
        text: &str,
        refusal: Option<Error>,
    ) -> (bool, Vec<Logged>) {
        captured(|| followed.follow(shortcut(text), |key| system.take(key, refusal)))
    }

    fn taken_already() -> Option<Error> {
        Some(Error::AlreadyRegistered(HotKey::new(None, Code::F1)))
    }

    fn info(text: &str) -> Vec<Logged> {
        vec![(Level::INFO, text.to_owned())]
    }

    fn warning(text: &str) -> Vec<Logged> {
        vec![(Level::WARN, text.to_owned())]
    }

    #[tag(unit)]
    #[test]
    fn the_shortcut_of_the_settings_is_taken_once() {
        let system = System::default();
        let mut followed = Shortcut::none();
        assert_eq!(
            followed.order(),
            r#"{"listened":null,"refused":null,"type":"shortcut"}"#
        );
        assert_eq!(
            follow(&mut followed, &system, "Alt+Space", None),
            (true, info("The overlay listens to the shortcut Alt+Space"))
        );
        assert_eq!(
            follow(&mut followed, &system, "Alt+Space", None),
            (false, vec![])
        );
        assert_eq!(system.done(), ["take alt+Space"]);
        assert_eq!(
            followed.order(),
            r#"{"listened":"Alt+Space","refused":null,"type":"shortcut"}"#
        );
    }

    #[tag(unit)]
    #[test]
    fn another_shortcut_is_taken_before_the_former_one_is_given_back() {
        let system = System::default();
        let mut followed = Shortcut::none();
        follow(&mut followed, &system, "Alt+Space", None);
        assert_eq!(
            follow(&mut followed, &system, "Ctrl+F5", None),
            (true, info("The overlay listens to the shortcut Ctrl+F5"))
        );
        assert_eq!(
            system.done(),
            ["take alt+Space", "take control+F5", "give alt+Space back"]
        );
        drop(followed);
        assert_eq!(system.done(), ["give control+F5 back"]);
    }

    #[tag(unit)]
    #[test]
    fn a_shortcut_refused_leaves_the_former_one_and_is_said_once() {
        let system = System::default();
        let mut followed = Shortcut::none();
        follow(&mut followed, &system, "Alt+Space", None);
        system.done();
        let refused = "Shortcut Ctrl+F5 refused, the overlay keeps Alt+Space: \
                       another program uses it already";
        assert_eq!(
            follow(&mut followed, &system, "Ctrl+F5", taken_already()),
            (true, warning(refused))
        );
        assert_eq!(
            followed.order(),
            r#"{"listened":"Alt+Space","refused":"Ctrl+F5","type":"shortcut"}"#
        );
        // tried again at the next reading of the settings, without a word
        assert_eq!(
            follow(&mut followed, &system, "Ctrl+F5", taken_already()),
            (false, vec![])
        );
        assert_eq!(system.done(), ["take control+F5", "take control+F5"]);
        // another one refused is said too
        let (changed, logs) = follow(&mut followed, &system, "Ctrl+F6", taken_already());
        assert!(changed);
        assert_eq!(logs.len(), 1, "{logs:?}");

        // the other program is gone
        let (changed, _) = follow(&mut followed, &system, "Ctrl+F6", None);
        assert!(changed);
        assert_eq!(
            followed.order(),
            r#"{"listened":"Ctrl+F6","refused":null,"type":"shortcut"}"#
        );
    }

    #[tag(unit)]
    #[test]
    fn a_first_shortcut_refused_leaves_the_overlay_without_any() {
        let system = System::default();
        let mut followed = Shortcut::none();
        let refusal = Some(Error::FailedToRegister("no".to_owned()));
        let refused = "Shortcut Ctrl+F5 refused, the overlay has none: \
                       Unable to register hotkey: no";
        assert_eq!(
            follow(&mut followed, &system, "Ctrl+F5", refusal),
            (true, warning(refused))
        );
        assert_eq!(
            followed.order(),
            r#"{"listened":null,"refused":"Ctrl+F5","type":"shortcut"}"#
        );
    }

    #[tag(unit)]
    #[test]
    fn the_setting_put_back_on_the_shortcut_listened_to_forgets_the_refusal() {
        let system = System::default();
        let mut followed = Shortcut::none();
        follow(&mut followed, &system, "Alt+Space", None);
        follow(&mut followed, &system, "Ctrl+F5", taken_already());
        system.done();
        assert_eq!(
            follow(&mut followed, &system, "Alt+Space", None),
            (true, vec![])
        );
        assert_eq!(system.done(), Vec::<String>::new());
        assert_eq!(
            followed.order(),
            r#"{"listened":"Alt+Space","refused":null,"type":"shortcut"}"#
        );
    }
}
