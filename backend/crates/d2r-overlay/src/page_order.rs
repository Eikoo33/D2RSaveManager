//! What the overlay tells the pages of its windows, in JSON. The order of the shortcut is written
//! by [`crate::shortcut`].

use crate::page_message::CopyKey;

/// The row `key` has no card any more, neither its own nor that of one of its copies. `key` is the
/// one that the page gave to open them.
pub(crate) fn card_closed(key: &str) -> String {
    serde_json::json!({ "itemId": key, "type": "cardClosed" }).to_string()
}

/// The list of the copies of the row `key` has closed, or shows another row.
pub(crate) fn copies_closed(key: &str) -> String {
    serde_json::json!({ "itemId": key, "type": "copiesClosed" }).to_string()
}

/// The player pressed `key` in the panel, for the list of the copies: the text of the message of the
/// panel.
pub(crate) fn copy_key(key: CopyKey) -> String {
    let kind = match key {
        CopyKey::Previous => "previousCopy",
        CopyKey::Next => "nextCopy",
        CopyKey::Choose => "chooseCopy",
    };
    serde_json::json!({ "type": kind }).to_string()
}

/// Whether the panel is open.
pub(crate) fn panel(open: bool) -> String {
    serde_json::json!({ "open": open, "type": "panel" }).to_string()
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{card_closed, copies_closed, copy_key, panel};
    use crate::page_message::{CopyKey, PageMessage};

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn a_closed_list_of_copies_is_told_by_the_key_of_its_row() {
        assert_eq!(
            copies_closed("unique:7"),
            r#"{"itemId":"unique:7","type":"copiesClosed"}"#
        );
    }

    #[tag(unit)]
    #[test]
    fn a_key_for_the_list_of_the_copies_is_told_as_the_panel_sent_it() {
        for (key, order) in [
            (CopyKey::Previous, r#"{"type":"previousCopy"}"#),
            (CopyKey::Next, r#"{"type":"nextCopy"}"#),
            (CopyKey::Choose, r#"{"type":"chooseCopy"}"#),
        ] {
            assert_eq!(copy_key(key), order);
            let sent = PageMessage::parse(order).unwrap();
            assert_eq!(sent, PageMessage::CopyKey(key));
        }
    }

    #[tag(unit)]
    #[test]
    fn the_panel_is_told_open_or_folded() {
        assert_eq!(panel(true), r#"{"open":true,"type":"panel"}"#);
        assert_eq!(panel(false), r#"{"open":false,"type":"panel"}"#);
    }
}
