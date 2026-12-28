//! What the overlay tells the pages of its windows, in JSON. The order of the shortcut is written
//! by [`crate::shortcut`].

use crate::page_message::CopyKey;
use crate::view::CardItem;

/// The row `key` has no card any more, neither its own nor that of one of its copies. `key` is the
/// one that the page gave to open them.
pub(crate) fn card_closed(key: &str) -> String {
    serde_json::json!({ "itemId": key, "type": "cardClosed" }).to_string()
}

/// `pair` has no card any more. Its three parts are those that the page gave to open it.
pub(crate) fn pair_closed(pair: &CardItem) -> String {
    let CardItem { key, copy, with } = pair;
    serde_json::json!({ "copy": copy, "itemId": key, "type": "cardClosed", "with": with })
        .to_string()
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

/// The opacity to show at once, in percent.
pub(crate) fn opacity(percent: i32) -> String {
    serde_json::json!({ "percent": percent, "type": "opacity" }).to_string()
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{card_closed, copies_closed, copy_key, opacity, pair_closed, panel};
    use crate::page_message::{CopyKey, PageMessage};
    use crate::view::CardItem;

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
    fn a_closed_pair_is_told_by_what_opened_it() {
        let pair = CardItem {
            key: "unique:7".to_owned(),
            copy: Some("/Eikar#0".to_owned()),
            with: Some("spare:/Toto#3".to_owned()),
        };
        assert_eq!(
            pair_closed(&pair),
            r#"{"copy":"/Eikar#0","itemId":"unique:7","type":"cardClosed","with":"spare:/Toto#3"}"#
        );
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

    #[tag(unit)]
    #[test]
    fn an_opacity_is_told_in_percent() {
        for (percent, order) in [
            (10, r#"{"percent":10,"type":"opacity"}"#),
            (100, r#"{"percent":100,"type":"opacity"}"#),
        ] {
            assert_eq!(opacity(percent), order);
        }
    }
}
