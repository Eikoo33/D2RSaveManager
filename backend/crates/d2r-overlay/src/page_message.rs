//! The messages the page sends to the overlay: a closed list, read from their JSON text.

use serde::Deserialize;
use thiserror::Error;

/// What the page of a window asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageMessage {
    /// A click on the band: opens the panel, or folds it.
    Toggle,
    /// Folds the panel (Escape, the arrow).
    Fold,
    /// Shows the card of the item of this id.
    OpenCard(String),
    /// Closes the card.
    CloseCard,
    /// Shows the settings in the panel.
    OpenSettings,
    /// Shows the search in the panel.
    OpenSearch,
}

impl PageMessage {
    /// The message written in `text`, refused when it is not exactly one of the list.
    pub fn parse(text: &str) -> Result<PageMessage, RefusedMessage> {
        let WrittenMessage { kind, item_id } =
            serde_json::from_str(text).map_err(RefusedMessage::Unknown)?;
        match (kind, item_id) {
            (Kind::Toggle, None) => Ok(PageMessage::Toggle),
            (Kind::Fold, None) => Ok(PageMessage::Fold),
            (Kind::OpenCard, Some(id)) if !id.is_empty() => Ok(PageMessage::OpenCard(id)),
            (Kind::CloseCard, None) => Ok(PageMessage::CloseCard),
            (Kind::OpenSettings, None) => Ok(PageMessage::OpenSettings),
            (Kind::OpenSearch, None) => Ok(PageMessage::OpenSearch),
            _ => Err(RefusedMessage::ItemId),
        }
    }
}

/// Why a message of the page was refused.
#[derive(Debug, Error)]
pub enum RefusedMessage {
    /// The text is not JSON, or not a message of the list.
    #[error("not a message of the page: {0}")]
    Unknown(#[source] serde_json::Error),
    /// The card asked for has no item id, or another message has one.
    #[error("item id missing, empty or unexpected")]
    ItemId,
}

/// A message as the page writes it: `{"type":"openCard","itemId":"/Eikar#0"}`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenMessage {
    #[serde(rename = "type")]
    kind: Kind,
    /// The item of the card to open.
    #[serde(rename = "itemId")]
    item_id: Option<String>,
}

/// The kinds of message, the closed list.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum Kind {
    Toggle,
    Fold,
    OpenCard,
    CloseCard,
    OpenSettings,
    OpenSearch,
}

#[cfg(test)]
mod tests {
    use super::PageMessage;

    /// The message read, or the text of its refusal.
    fn parsed(text: &str) -> Result<PageMessage, String> {
        PageMessage::parse(text).map_err(|refused| refused.to_string())
    }

    #[test]
    fn each_message_of_the_list_is_read() {
        for (text, message) in [
            (r#"{"type":"toggle"}"#, PageMessage::Toggle),
            (r#"{"type":"fold"}"#, PageMessage::Fold),
            (
                r#"{"type":"openCard","itemId":"Archive/Lydia#51"}"#,
                PageMessage::OpenCard("Archive/Lydia#51".to_owned()),
            ),
            (r#"{"type":"closeCard"}"#, PageMessage::CloseCard),
            (r#"{"type":"openSettings"}"#, PageMessage::OpenSettings),
            (r#"{"type":"openSearch"}"#, PageMessage::OpenSearch),
        ] {
            assert_eq!(parsed(text), Ok(message), "{text}");
        }
    }

    #[test]
    fn a_text_that_is_not_a_message_of_the_list_is_refused() {
        for text in [
            "",
            "toggle",
            "null",
            "[]",
            "{}",
            r#""toggle""#,
            r#"{"type":"toggle""#,
            r#"{"type":"toggle"} {"type":"toggle"}"#,
            r#"{"type":"Toggle"}"#,
            r#"{"type":"stop"}"#,
            r#"{"type":7}"#,
            r#"{"type":"fold","type":"toggle"}"#,
            r#"{"type":"fold","then":"toggle"}"#,
            r#"{"type":"openCard","itemId":51}"#,
        ] {
            let refusal = parsed(text).unwrap_err();
            assert!(
                refusal.starts_with("not a message of the page: "),
                "{text}: {refusal}"
            );
        }
    }

    #[test]
    fn only_the_opening_of_a_card_has_an_item_id_and_it_is_not_empty() {
        for text in [
            r#"{"type":"openCard"}"#,
            r#"{"type":"openCard","itemId":""}"#,
            r#"{"type":"toggle","itemId":"/Eikar#0"}"#,
            r#"{"type":"fold","itemId":"/Eikar#0"}"#,
            r#"{"type":"closeCard","itemId":"/Eikar#0"}"#,
            r#"{"type":"openSettings","itemId":"/Eikar#0"}"#,
            r#"{"type":"openSearch","itemId":"/Eikar#0"}"#,
        ] {
            assert_eq!(
                parsed(text),
                Err("item id missing, empty or unexpected".to_owned()),
                "{text}"
            );
        }
    }
}
