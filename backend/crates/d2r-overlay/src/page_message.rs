//! The messages the page sends to the overlay: a closed list, read from their JSON text.

use std::num::NonZeroU32;

use serde::Deserialize;
use thiserror::Error;

/// What the page of a window asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageMessage {
    /// A click on the band: opens the panel, or folds it.
    Toggle,
    /// Folds the panel (Escape, the arrow).
    Fold,
    /// Shows the card of a row of the search, whose key is given: one item (`item:/Eikar#0`), or
    /// the copies that the search groups (`unique:7`).
    OpenCard(String),
    /// Closes the card.
    CloseCard,
    /// Shows the settings in the panel.
    OpenSettings,
    /// Shows the search in the panel.
    OpenSearch,
    /// The height of the content of the window, in logical pixels.
    ContentHeight(NonZeroU32),
    /// Asks which shortcut the overlay listens to, and which one it was refused.
    AskShortcut,
    /// Stops the overlay.
    Quit,
}

impl PageMessage {
    /// The message written in `text`, refused when it is not exactly one of the list.
    pub fn parse(text: &str) -> Result<PageMessage, RefusedMessage> {
        let WrittenMessage {
            kind,
            item_id,
            height,
        } = serde_json::from_str(text).map_err(RefusedMessage::Unknown)?;
        match (kind, item_id, height) {
            (Kind::Toggle, None, None) => Ok(PageMessage::Toggle),
            (Kind::Fold, None, None) => Ok(PageMessage::Fold),
            (Kind::OpenCard, Some(id), None) if !id.is_empty() => Ok(PageMessage::OpenCard(id)),
            (Kind::CloseCard, None, None) => Ok(PageMessage::CloseCard),
            (Kind::OpenSettings, None, None) => Ok(PageMessage::OpenSettings),
            (Kind::OpenSearch, None, None) => Ok(PageMessage::OpenSearch),
            (Kind::ContentHeight, None, Some(height)) => Ok(PageMessage::ContentHeight(height)),
            (Kind::AskShortcut, None, None) => Ok(PageMessage::AskShortcut),
            (Kind::Quit, None, None) => Ok(PageMessage::Quit),
            _ => Err(RefusedMessage::Field),
        }
    }
}

/// Why a message of the page was refused.
#[derive(Debug, Error)]
pub enum RefusedMessage {
    /// The text is not JSON, or not a message of the list.
    #[error("not a message of the page: {0}")]
    Unknown(#[source] serde_json::Error),
    /// The message lacks its `itemId` or its height, or has one that belongs to another message.
    #[error("field missing, empty or unexpected")]
    Field,
}

/// A message as the page writes it: `{"type":"openCard","itemId":"item:/Eikar#0"}`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenMessage {
    #[serde(rename = "type")]
    kind: Kind,
    /// The key of the row whose card is to open.
    #[serde(rename = "itemId")]
    item_id: Option<String>,
    /// The height of the content of the window.
    height: Option<NonZeroU32>,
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
    ContentHeight,
    AskShortcut,
    Quit,
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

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
            (
                r#"{"type":"contentHeight","height":1}"#,
                PageMessage::ContentHeight(NonZeroU32::MIN),
            ),
            (
                r#"{"type":"contentHeight","height":4294967295}"#,
                PageMessage::ContentHeight(NonZeroU32::MAX),
            ),
            (r#"{"type":"askShortcut"}"#, PageMessage::AskShortcut),
            (r#"{"type":"quit"}"#, PageMessage::Quit),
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
            r#"{"type":"contentHeight","height":0}"#,
            r#"{"type":"contentHeight","height":-1}"#,
            r#"{"type":"contentHeight","height":300.5}"#,
            r#"{"type":"contentHeight","height":"300"}"#,
            r#"{"type":"contentHeight","height":4294967296}"#,
        ] {
            let refusal = parsed(text).unwrap_err();
            assert!(
                refusal.starts_with("not a message of the page: "),
                "{text}: {refusal}"
            );
        }
    }

    #[test]
    fn a_message_with_a_field_missing_empty_or_of_another_message_is_refused() {
        for text in [
            r#"{"type":"openCard"}"#,
            r#"{"type":"openCard","itemId":""}"#,
            r#"{"type":"toggle","itemId":"/Eikar#0"}"#,
            r#"{"type":"fold","itemId":"/Eikar#0"}"#,
            r#"{"type":"closeCard","itemId":"/Eikar#0"}"#,
            r#"{"type":"openSettings","itemId":"/Eikar#0"}"#,
            r#"{"type":"openSearch","itemId":"/Eikar#0"}"#,
            r#"{"type":"contentHeight"}"#,
            r#"{"type":"contentHeight","height":null}"#,
            r#"{"type":"contentHeight","height":300,"itemId":"/Eikar#0"}"#,
            r#"{"type":"toggle","height":300}"#,
            r#"{"type":"fold","height":300}"#,
            r#"{"type":"openCard","itemId":"/Eikar#0","height":300}"#,
            r#"{"type":"closeCard","height":300}"#,
            r#"{"type":"openSettings","height":300}"#,
            r#"{"type":"openSearch","height":300}"#,
            r#"{"type":"askShortcut","itemId":"/Eikar#0"}"#,
            r#"{"type":"askShortcut","height":300}"#,
            r#"{"type":"quit","itemId":"/Eikar#0"}"#,
            r#"{"type":"quit","height":300}"#,
        ] {
            assert_eq!(
                parsed(text),
                Err("field missing, empty or unexpected".to_owned()),
                "{text}"
            );
        }
    }
}
