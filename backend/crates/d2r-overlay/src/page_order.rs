//! What the overlay tells the pages of its windows, in JSON. The order of the shortcut is written
//! by [`crate::shortcut`].

/// The row `key` has no card any more, neither its own nor that of one of its copies. `key` is the
/// one that the page gave to open them.
pub(crate) fn card_closed(key: &str) -> String {
    serde_json::json!({ "itemId": key, "type": "cardClosed" }).to_string()
}

/// Whether the panel is open.
pub(crate) fn panel(open: bool) -> String {
    serde_json::json!({ "open": open, "type": "panel" }).to_string()
}

#[cfg(test)]
mod tests {
    use super::{card_closed, panel};

    #[test]
    fn a_closed_card_is_told_by_the_key_that_opened_it() {
        for (key, order) in [
            ("unique:7", r#"{"itemId":"unique:7","type":"cardClosed"}"#),
            (
                r#"runeword:L'été "\:weapon"#,
                r#"{"itemId":"runeword:L'été \"\\:weapon","type":"cardClosed"}"#,
            ),
        ] {
            assert_eq!(card_closed(key), order);
        }
    }

    #[test]
    fn the_panel_is_told_open_or_folded() {
        assert_eq!(panel(true), r#"{"open":true,"type":"panel"}"#);
        assert_eq!(panel(false), r#"{"open":false,"type":"panel"}"#);
    }
}
