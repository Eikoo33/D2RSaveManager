//! What the overlay tells the pages of its windows, in JSON. The order of the shortcut is written
//! by [`crate::shortcut`].

/// The card of the row `key` has closed. `key` is the one that the page gave to open the card.
pub(crate) fn card_closed(key: &str) -> String {
    serde_json::json!({ "itemId": key, "type": "cardClosed" }).to_string()
}

#[cfg(test)]
mod tests {
    use super::card_closed;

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
}
