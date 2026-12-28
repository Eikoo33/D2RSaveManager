//! Keyboard shortcut that opens and folds the overlay (`overlayShortcut` setting).

use std::fmt;

/// The keys of a shortcut, as its text writes them. Esc folds the panel and Enter opens a
/// result of the search: neither is one of them.
const KEYS: [&str; 50] = [
    "Space", "Tab", "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P",
    "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z", "0", "1", "2", "3", "4", "5", "6", "7", "8",
    "9", "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12",
];

/// The keys that Windows takes with Alt: Tab changes the window, F4 closes it.
const TAKEN_WITH_ALT: [&str; 2] = ["Tab", "F4"];

/// A shortcut of the overlay: Ctrl, Alt or both, with or without Shift, then one key. Its
/// `Display` is its only accepted text: `Ctrl+Alt+F5`. The page of the overlay follows the same
/// rule (`frontend/src/overlayShortcut.ts`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OverlayShortcut {
    /// Ctrl is held.
    ctrl: bool,
    /// Alt is held.
    alt: bool,
    /// Shift is held.
    shift: bool,
    /// The key, as the text writes it, one of [`KEYS`].
    key: &'static str,
}

impl OverlayShortcut {
    /// The shortcut whose text is exactly `text`, none for any other text: another case,
    /// another order of the modifiers, a key alone, or a key the overlay does not take. Shift
    /// alone with a key is refused: it would take the capital letters from every program.
    pub fn parse(text: &str) -> Option<OverlayShortcut> {
        let (ctrl, rest) = without_modifier(text, "Ctrl+");
        let (alt, rest) = without_modifier(rest, "Alt+");
        let (shift, rest) = without_modifier(rest, "Shift+");
        let key = KEYS.into_iter().find(|key| *key == rest)?;
        let taken_by_windows = alt && TAKEN_WITH_ALT.contains(&key);
        ((ctrl || alt) && !taken_by_windows).then_some(OverlayShortcut {
            ctrl,
            alt,
            shift,
            key,
        })
    }
}

/// Whether `text` starts with `modifier`, and what follows it.
fn without_modifier<'a>(text: &'a str, modifier: &str) -> (bool, &'a str) {
    match text.strip_prefix(modifier) {
        Some(rest) => (true, rest),
        None => (false, text),
    }
}

impl Default for OverlayShortcut {
    /// Ctrl + Space.
    fn default() -> OverlayShortcut {
        OverlayShortcut {
            ctrl: true,
            alt: false,
            shift: false,
            key: "Space",
        }
    }
}

impl fmt::Display for OverlayShortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (held, name) in [
            (self.ctrl, "Ctrl"),
            (self.alt, "Alt"),
            (self.shift, "Shift"),
        ] {
            if held {
                write!(f, "{name}+")?;
            }
        }
        f.write_str(self.key)
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{KEYS, OverlayShortcut};

    /// The shortcut `text` read, then written.
    fn written(text: &str) -> Option<String> {
        OverlayShortcut::parse(text).map(|shortcut| shortcut.to_string())
    }

    #[tag(unit)]
    #[test]
    fn the_default_shortcut_is_ctrl_and_space() {
        assert_eq!(OverlayShortcut::default().to_string(), "Ctrl+Space");
        assert_eq!(
            OverlayShortcut::parse("Ctrl+Space"),
            Some(OverlayShortcut::default())
        );
    }

    #[tag(unit)]
    #[test]
    fn every_set_of_modifiers_with_ctrl_or_alt_is_accepted_in_the_fixed_order() {
        for text in [
            "Ctrl+A",
            "Alt+A",
            "Ctrl+Alt+A",
            "Ctrl+Shift+A",
            "Alt+Shift+A",
            "Ctrl+Alt+Shift+A",
        ] {
            assert_eq!(written(text).as_deref(), Some(text));
        }
    }

    #[tag(unit)]
    #[test]
    fn the_keys_are_space_tab_the_letters_the_digits_and_the_function_keys() {
        let keys = ["Space", "Tab"].map(str::to_owned).into_iter();
        let keys = keys
            .chain(('A'..='Z').map(String::from))
            .chain(('0'..='9').map(String::from))
            .chain((1..=12).map(|number| format!("F{number}")));
        for key in keys {
            let text = format!("Ctrl+{key}");
            assert_eq!(written(&text), Some(text));
        }
    }

    #[tag(unit)]
    #[test]
    fn shift_as_the_only_modifier_is_refused() {
        for key in KEYS {
            let text = format!("Shift+{key}");
            assert_eq!(OverlayShortcut::parse(&text), None, "{text:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn alt_with_tab_or_f4_is_refused_whatever_the_other_modifiers() {
        for key in KEYS {
            for modifiers in ["Alt", "Ctrl+Alt", "Alt+Shift", "Ctrl+Alt+Shift"] {
                let text = format!("{modifiers}+{key}");
                let accepted = !["Tab", "F4"].contains(&key);
                assert_eq!(
                    OverlayShortcut::parse(&text).is_some(),
                    accepted,
                    "{text:?}"
                );
            }
        }
        assert_eq!(written("Ctrl+Shift+F4").as_deref(), Some("Ctrl+Shift+F4"));
    }

    #[tag(unit)]
    #[test]
    fn another_key_is_refused() {
        for key in [
            "", "Esc", "Escape", "Enter", "F0", "F13", "F01", "F+1", "AB", "10", "a", "f1",
            "space", "É", "@", "[", "/", ":", "+", "Ctrl", "Shift", "Win",
        ] {
            let text = format!("Ctrl+{key}");
            assert_eq!(OverlayShortcut::parse(&text), None, "{text:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_text_that_is_not_the_canonical_one_is_refused() {
        for text in [
            "",
            " ",
            "+",
            // no modifier
            "Space",
            "F5",
            "+Space",
            // no key, or two
            "Ctrl",
            "Ctrl+",
            "Ctrl+A+B",
            // another case, order or number of modifiers
            "ctrl+space",
            "CTRL+Space",
            "Alt+Ctrl+Space",
            "Shift+Alt+Space",
            "Ctrl+Ctrl+Space",
            // an unknown modifier
            "Win+A",
            "Ctrl+Win+A",
            "Control+A",
            // other separators and spaces
            "Ctrl + Space",
            " Ctrl+Space",
            "Ctrl+Space ",
            "Ctrl-Space",
            "Ctrl++A",
        ] {
            assert_eq!(OverlayShortcut::parse(text), None, "{text:?}");
        }
    }
}
