//! The messages the page sends to the overlay: a closed list, read from their JSON text.

use std::num::NonZeroU32;

use d2r_app::settings::{MAX_OVERLAY_OPACITY, MIN_OVERLAY_OPACITY};
use serde::Deserialize;
use thiserror::Error;

use crate::view::CardItem;

/// What the page of a window asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageMessage {
    /// A click on the band: opens the panel, or folds it.
    Toggle,
    /// Folds the panel.
    Fold,
    /// The player pressed Escape: closes the list of the copies, or folds the panel without one.
    Escape,
    /// Shows the card of a row of the search, of one of its copies, or of a pair of copies.
    OpenCard(CardItem),
    /// Shows the list of the copies of the row of this key, or closes it when it shows them already.
    OpenCopies(String),
    /// Closes the list of the copies.
    CloseCopies,
    /// The player pressed this key in the panel, for the list of the copies.
    CopyKey(CopyKey),
    /// Closes the card that sends it.
    CloseCard,
    /// Closes every card that is not pinned.
    CloseCards,
    /// Pins the card that sends it: it stays when the panel folds.
    PinCard,
    /// Unpins the card that sends it.
    UnpinCard,
    /// The player presses the head of the card that sends it: a move starts from where it is.
    GrabCard,
    /// The player drags the card that sends it: how far the mouse is from where it grabbed the
    /// card, in logical pixels, to the right then down.
    MoveCard(i32, i32),
    /// Shows the settings in the panel.
    OpenSettings,
    /// Shows the search in the panel.
    OpenSearch,
    /// The height of the content of the window, in logical pixels.
    ContentHeight(NonZeroU32),
    /// The player moves the slider of the opacity: the opacity to show at once, in percent.
    Opacity(i32),
    /// Asks which shortcut the overlay listens to, and which one it was refused.
    AskShortcut,
    /// Asks whether the panel is open.
    AskPanel,
    /// Says that the settings of the overlay have just been saved.
    SettingsSaved,
    /// Stops the overlay.
    Quit,
}

/// A key for the list of the copies, whose window never has the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyKey {
    /// Goes to the copy above.
    Previous,
    /// Goes to the copy below.
    Next,
    /// Chooses the copy.
    Choose,
}

impl PageMessage {
    /// The message written in `text`, refused when it is not exactly one of the list.
    pub fn parse(text: &str) -> Result<PageMessage, RefusedMessage> {
        let WrittenMessage {
            kind,
            item_id,
            copy,
            with,
            height,
            x,
            y,
            percent,
        } = serde_json::from_str(text).map_err(RefusedMessage::Unknown)?;
        match (kind, item_id, copy, with, height, x, y, percent) {
            (Kind::OpenCard, Some(key), copy, with, None, None, None, None)
                if !key.is_empty()
                    && copy.as_deref() != Some("")
                    && with.as_deref() != Some("")
                    && (copy.is_some() || with.is_none()) =>
            {
                Ok(PageMessage::OpenCard(CardItem { key, copy, with }))
            }
            (Kind::OpenCopies, Some(key), None, None, None, None, None, None)
                if !key.is_empty() =>
            {
                Ok(PageMessage::OpenCopies(key))
            }
            (Kind::ContentHeight, None, None, None, Some(height), None, None, None) => {
                Ok(PageMessage::ContentHeight(height))
            }
            (Kind::MoveCard, None, None, None, None, Some(x), Some(y), None) => {
                Ok(PageMessage::MoveCard(x, y))
            }
            (Kind::Opacity, None, None, None, None, None, None, Some(percent))
                if (MIN_OVERLAY_OPACITY..=MAX_OVERLAY_OPACITY).contains(&percent) =>
            {
                Ok(PageMessage::Opacity(percent))
            }
            (kind, None, None, None, None, None, None, None) => match kind {
                Kind::Toggle => Ok(PageMessage::Toggle),
                Kind::Fold => Ok(PageMessage::Fold),
                Kind::Escape => Ok(PageMessage::Escape),
                Kind::CloseCopies => Ok(PageMessage::CloseCopies),
                Kind::PreviousCopy => Ok(PageMessage::CopyKey(CopyKey::Previous)),
                Kind::NextCopy => Ok(PageMessage::CopyKey(CopyKey::Next)),
                Kind::ChooseCopy => Ok(PageMessage::CopyKey(CopyKey::Choose)),
                Kind::CloseCard => Ok(PageMessage::CloseCard),
                Kind::CloseCards => Ok(PageMessage::CloseCards),
                Kind::PinCard => Ok(PageMessage::PinCard),
                Kind::UnpinCard => Ok(PageMessage::UnpinCard),
                Kind::GrabCard => Ok(PageMessage::GrabCard),
                Kind::OpenSettings => Ok(PageMessage::OpenSettings),
                Kind::OpenSearch => Ok(PageMessage::OpenSearch),
                Kind::AskShortcut => Ok(PageMessage::AskShortcut),
                Kind::AskPanel => Ok(PageMessage::AskPanel),
                Kind::SettingsSaved => Ok(PageMessage::SettingsSaved),
                Kind::Quit => Ok(PageMessage::Quit),
                Kind::OpenCard
                | Kind::OpenCopies
                | Kind::ContentHeight
                | Kind::MoveCard
                | Kind::Opacity => Err(RefusedMessage::Field),
            },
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
    /// The message lacks a field of its own, or has one that belongs to another message. Or
    /// its opacity is outside the limits of the setting.
    #[error("field missing, empty or unexpected")]
    Field,
}

/// A message as the page writes it: `{"type":"openCard","itemId":"item:/Eikar#0"}`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenMessage {
    #[serde(rename = "type")]
    kind: Kind,
    /// The key of the row whose card, or the list of whose copies, is to open.
    #[serde(rename = "itemId")]
    item_id: Option<String>,
    /// The identifier of the copy whose card is to open, instead of that of its row.
    copy: Option<String>,
    /// The other copy that the card shows beside `copy`, for a pair. Only the page reads this text.
    with: Option<String>,
    /// The height of the content of the window.
    height: Option<NonZeroU32>,
    /// How far the card is dragged to the right, then down.
    x: Option<i32>,
    y: Option<i32>,
    /// The opacity of the surfaces, in percent.
    percent: Option<i32>,
}

/// The kinds of message, the closed list.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum Kind {
    Toggle,
    Fold,
    Escape,
    OpenCard,
    OpenCopies,
    CloseCopies,
    PreviousCopy,
    NextCopy,
    ChooseCopy,
    CloseCard,
    CloseCards,
    PinCard,
    UnpinCard,
    GrabCard,
    MoveCard,
    OpenSettings,
    OpenSearch,
    ContentHeight,
    Opacity,
    AskShortcut,
    AskPanel,
    SettingsSaved,
    Quit,
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use d2r_test_tag::tag;

    use super::{CopyKey, PageMessage};
    use crate::view::CardItem;

    /// The message read, or the text of its refusal.
    fn parsed(text: &str) -> Result<PageMessage, String> {
        PageMessage::parse(text).map_err(|refused| refused.to_string())
    }

    #[tag(unit)]
    #[test]
    fn each_message_of_the_list_is_read() {
        for (text, message) in [
            (r#"{"type":"toggle"}"#, PageMessage::Toggle),
            (r#"{"type":"fold"}"#, PageMessage::Fold),
            (r#"{"type":"escape"}"#, PageMessage::Escape),
            (
                r#"{"type":"openCard","itemId":"Archive/Lydia#51"}"#,
                PageMessage::OpenCard(CardItem {
                    key: "Archive/Lydia#51".to_owned(),
                    copy: None,
                    with: None,
                }),
            ),
            (
                r#"{"type":"openCard","itemId":"unique:7","copy":"/Eikar#0"}"#,
                PageMessage::OpenCard(CardItem {
                    key: "unique:7".to_owned(),
                    copy: Some("/Eikar#0".to_owned()),
                    with: None,
                }),
            ),
            // like any field without a value, it is not there
            (
                r#"{"type":"openCard","itemId":"unique:7","copy":null}"#,
                PageMessage::OpenCard(CardItem {
                    key: "unique:7".to_owned(),
                    copy: None,
                    with: None,
                }),
            ),
            (
                r#"{"type":"openCopies","itemId":"unique:7"}"#,
                PageMessage::OpenCopies("unique:7".to_owned()),
            ),
            (r#"{"type":"closeCopies"}"#, PageMessage::CloseCopies),
            (
                r#"{"type":"previousCopy"}"#,
                PageMessage::CopyKey(CopyKey::Previous),
            ),
            (
                r#"{"type":"nextCopy"}"#,
                PageMessage::CopyKey(CopyKey::Next),
            ),
            (
                r#"{"type":"chooseCopy"}"#,
                PageMessage::CopyKey(CopyKey::Choose),
            ),
            (r#"{"type":"closeCard"}"#, PageMessage::CloseCard),
            (r#"{"type":"closeCards"}"#, PageMessage::CloseCards),
            (r#"{"type":"pinCard"}"#, PageMessage::PinCard),
            (r#"{"type":"unpinCard"}"#, PageMessage::UnpinCard),
            (r#"{"type":"grabCard"}"#, PageMessage::GrabCard),
            (
                r#"{"type":"moveCard","x":-12,"y":0}"#,
                PageMessage::MoveCard(-12, 0),
            ),
            (
                r#"{"type":"moveCard","x":2147483647,"y":-2147483648}"#,
                PageMessage::MoveCard(i32::MAX, i32::MIN),
            ),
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
            (
                r#"{"type":"opacity","percent":10}"#,
                PageMessage::Opacity(10),
            ),
            (
                r#"{"type":"opacity","percent":100}"#,
                PageMessage::Opacity(100),
            ),
            (r#"{"type":"askShortcut"}"#, PageMessage::AskShortcut),
            (r#"{"type":"askPanel"}"#, PageMessage::AskPanel),
            (r#"{"type":"settingsSaved"}"#, PageMessage::SettingsSaved),
            (r#"{"type":"quit"}"#, PageMessage::Quit),
        ] {
            assert_eq!(parsed(text), Ok(message), "{text}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_pair_names_its_other_copy_after_its_own() {
        let card = |with: &str| {
            let text = format!(
                r#"{{"type":"openCard","itemId":"unique:7","copy":"/Eikar#0","with":{with}}}"#
            );
            parsed(&text)
        };
        let opened = |with: Option<&str>| {
            Ok(PageMessage::OpenCard(CardItem {
                key: "unique:7".to_owned(),
                copy: Some("/Eikar#0".to_owned()),
                with: with.map(str::to_owned),
            }))
        };
        assert_eq!(card(r#""spare:/Toto#3""#), opened(Some("spare:/Toto#3")));
        // the page alone knows what this text says
        assert_eq!(card(r#""better:Été""#), opened(Some("better:Été")));
        // like any field without a value, it is not there
        assert_eq!(card("null"), opened(None));
    }

    #[tag(unit)]
    #[test]
    fn a_pair_without_a_whole_name_is_refused() {
        for text in [
            r#"{"type":"openCard","itemId":"unique:7","copy":"/Eikar#0","with":""}"#,
            r#"{"type":"openCard","itemId":"unique:7","with":"spare:/Toto#3"}"#,
            r#"{"type":"openCard","itemId":"unique:7","copy":"","with":"spare:/Toto#3"}"#,
            r#"{"type":"openCard","copy":"/Eikar#0","with":"spare:/Toto#3"}"#,
            // only the opening of a card names one
            r#"{"type":"openCopies","itemId":"unique:7","with":"spare:/Toto#3"}"#,
            r#"{"type":"closeCard","with":"spare:/Toto#3"}"#,
            r#"{"type":"pinCard","with":"spare:/Toto#3"}"#,
            r#"{"type":"moveCard","x":1,"y":1,"with":"spare:/Toto#3"}"#,
            r#"{"type":"contentHeight","height":300,"with":"spare:/Toto#3"}"#,
        ] {
            assert_eq!(
                parsed(text),
                Err("field missing, empty or unexpected".to_owned()),
                "{text}"
            );
        }
        for with in ["7", "true", r#"["spare:/Toto#3"]"#] {
            let text = format!(
                r#"{{"type":"openCard","itemId":"unique:7","copy":"/Eikar#0","with":{with}}}"#
            );
            let refusal = parsed(&text).unwrap_err();
            assert!(refusal.contains("expected a string"), "{text}: {refusal}");
        }
    }

    #[tag(unit)]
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
            r#"{"type":"openCard","itemId":"unique:7","copy":0}"#,
            r#"{"type":"contentHeight","height":0}"#,
            r#"{"type":"contentHeight","height":-1}"#,
            r#"{"type":"contentHeight","height":300.5}"#,
            r#"{"type":"contentHeight","height":"300"}"#,
            r#"{"type":"contentHeight","height":4294967296}"#,
            r#"{"type":"opacity","percent":50.5}"#,
            r#"{"type":"opacity","percent":"50"}"#,
            r#"{"type":"opacity","percent":2147483648}"#,
            r#"{"type":"moveCard","x":1.5,"y":0}"#,
            r#"{"type":"moveCard","x":"1","y":0}"#,
            r#"{"type":"moveCard","x":0,"y":2147483648}"#,
        ] {
            let refusal = parsed(text).unwrap_err();
            assert!(
                refusal.starts_with("not a message of the page: "),
                "{text}: {refusal}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_message_with_a_field_missing_empty_or_of_another_message_is_refused() {
        for text in [
            r#"{"type":"openCard"}"#,
            r#"{"type":"openCard","itemId":""}"#,
            r#"{"type":"openCard","itemId":"unique:7","copy":""}"#,
            r#"{"type":"openCard","copy":"/Eikar#0"}"#,
            r#"{"type":"openCopies"}"#,
            r#"{"type":"openCopies","itemId":""}"#,
            r#"{"type":"openCopies","itemId":"unique:7","copy":"/Eikar#0"}"#,
            r#"{"type":"openCopies","itemId":"unique:7","height":300}"#,
            r#"{"type":"closeCopies","itemId":"unique:7"}"#,
            r#"{"type":"escape","itemId":"unique:7"}"#,
            r#"{"type":"previousCopy","itemId":"unique:7"}"#,
            r#"{"type":"nextCopy","height":300}"#,
            r#"{"type":"chooseCopy","copy":"/Eikar#0"}"#,
            r#"{"type":"openCard","itemId":"unique:7","copy":"/Eikar#0","height":300}"#,
            r#"{"type":"toggle","copy":"/Eikar#0"}"#,
            r#"{"type":"closeCard","copy":"/Eikar#0"}"#,
            r#"{"type":"contentHeight","height":300,"copy":"/Eikar#0"}"#,
            r#"{"type":"moveCard","x":1,"y":1,"copy":"/Eikar#0"}"#,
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
            r#"{"type":"closeCards","itemId":"/Eikar#0"}"#,
            r#"{"type":"closeCards","height":300}"#,
            r#"{"type":"openSettings","height":300}"#,
            r#"{"type":"openSearch","height":300}"#,
            r#"{"type":"askShortcut","itemId":"/Eikar#0"}"#,
            r#"{"type":"askShortcut","height":300}"#,
            r#"{"type":"askPanel","itemId":"/Eikar#0"}"#,
            r#"{"type":"askPanel","height":300}"#,
            r#"{"type":"settingsSaved","itemId":"/Eikar#0"}"#,
            r#"{"type":"settingsSaved","height":300}"#,
            r#"{"type":"quit","itemId":"/Eikar#0"}"#,
            r#"{"type":"quit","height":300}"#,
            r#"{"type":"moveCard"}"#,
            r#"{"type":"moveCard","x":1}"#,
            r#"{"type":"moveCard","y":1}"#,
            r#"{"type":"moveCard","x":1,"y":null}"#,
            r#"{"type":"moveCard","x":1,"y":1,"height":300}"#,
            r#"{"type":"moveCard","x":1,"y":1,"itemId":"/Eikar#0"}"#,
            r#"{"type":"grabCard","x":1,"y":1}"#,
            r#"{"type":"pinCard","itemId":"/Eikar#0"}"#,
            r#"{"type":"unpinCard","height":300}"#,
            r#"{"type":"toggle","x":1}"#,
            r#"{"type":"fold","y":1}"#,
            r#"{"type":"opacity"}"#,
            r#"{"type":"opacity","percent":null}"#,
            r#"{"type":"opacity","percent":50,"height":300}"#,
            r#"{"type":"opacity","percent":50,"x":1}"#,
            r#"{"type":"opacity","percent":50,"itemId":"/Eikar#0"}"#,
            r#"{"type":"fold","percent":50}"#,
            r#"{"type":"openCard","itemId":"/Eikar#0","percent":50}"#,
            r#"{"type":"openCopies","itemId":"/Eikar#0","percent":50}"#,
            r#"{"type":"contentHeight","height":300,"percent":50}"#,
            r#"{"type":"moveCard","x":1,"y":1,"percent":50}"#,
        ] {
            assert_eq!(
                parsed(text),
                Err("field missing, empty or unexpected".to_owned()),
                "{text}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_opacity_outside_the_limits_of_the_setting_is_refused() {
        for percent in [i32::MIN, -50, 0, 9, 101, i32::MAX] {
            let text = format!(r#"{{"type":"opacity","percent":{percent}}}"#);
            let refusal = "field missing, empty or unexpected".to_owned();
            assert_eq!(parsed(&text), Err(refusal), "{percent}");
        }
    }
}
