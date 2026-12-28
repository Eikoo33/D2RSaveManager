//! What the overlay reads in the answer of the backend to `GET /api/settings`.

use std::num::NonZeroUsize;

use d2r_app::settings::overlay_place::OverlayPlace;
use d2r_app::settings::overlay_shortcut::OverlayShortcut;
use serde_json::Value;

/// The settings that the overlay follows, each one none when the answer does not hold it.
#[derive(Debug, PartialEq)]
pub(crate) struct Settings {
    /// The shortcut that opens and folds the overlay.
    pub(crate) shortcut: Option<OverlayShortcut>,
    /// Where the overlay stands on the top edge of its screen.
    pub(crate) place: Option<OverlayPlace>,
    /// How many cards can be open at once.
    pub(crate) card_limit: Option<NonZeroUsize>,
}

/// The settings in the HTTP answer `answer`: nothing for an error, or for an answer that is not
/// whole.
pub(crate) fn read(answer: &[u8]) -> Settings {
    let settings = body(answer).unwrap_or_default();
    let limit = settings["maxFloatingCards"].as_u64();
    Settings {
        shortcut: settings["overlayShortcut"]
            .as_str()
            .and_then(OverlayShortcut::parse),
        place: settings["overlayPlace"]
            .as_str()
            .and_then(OverlayPlace::from_key),
        card_limit: limit
            .and_then(|limit| limit.try_into().ok())
            .and_then(NonZeroUsize::new),
    }
}

/// The JSON body of the HTTP answer `answer`.
fn body(answer: &[u8]) -> Option<Value> {
    let (_, body) = std::str::from_utf8(answer).ok()?.split_once("\r\n\r\n")?;
    serde_json::from_str(body).ok()
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroUsize;

    use d2r_app::settings::overlay_place::OverlayPlace;
    use d2r_app::settings::overlay_shortcut::OverlayShortcut;
    use d2r_test_tag::tag;

    use super::{Settings, read};

    const NOTHING: Settings = Settings {
        shortcut: None,
        place: None,
        card_limit: None,
    };

    /// The settings read in an answer whose body is `body`.
    fn read_in(body: &str) -> Settings {
        let head = "HTTP/1.1 200 OK\r\ncontent-type: application/json";
        read(format!("{head}\r\n\r\n{body}").as_bytes())
    }

    /// The golden file of the route: the overlay reads what the backend writes.
    #[tag(integration)]
    #[test]
    fn the_settings_of_the_overlay_are_read_among_those_that_the_backend_serves() {
        let golden = include_str!("../../../testdata/golden/api/en/settings.json");
        let golden: serde_json::Value = serde_json::from_str(golden).unwrap();
        assert_eq!(
            read_in(&golden["response"]["body"].to_string()),
            Settings {
                shortcut: Some(OverlayShortcut::default()),
                place: Some(OverlayPlace::Centre),
                card_limit: NonZeroUsize::new(10),
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn a_setting_missing_or_invalid_leaves_the_other_ones() {
        let shortcut = Settings {
            shortcut: OverlayShortcut::parse("Alt+F5"),
            ..NOTHING
        };
        for limit in [
            "",
            r#","maxFloatingCards":0"#,
            r#","maxFloatingCards":"12""#,
        ] {
            let body = format!(r#"{{"overlayShortcut":"Alt+F5"{limit}}}"#);
            assert_eq!(read_in(&body), shortcut, "{body}");
        }
        let card_limit = Settings {
            card_limit: NonZeroUsize::new(4),
            ..NOTHING
        };
        for text in [
            "",
            r#","overlayShortcut":"alt+f5""#,
            r#","overlayShortcut":5"#,
        ] {
            let body = format!(r#"{{"maxFloatingCards":4{text}}}"#);
            assert_eq!(read_in(&body), card_limit, "{body}");
        }
        for (text, place) in [
            (r#""left""#, Some(OverlayPlace::Left)),
            (r#""right""#, Some(OverlayPlace::Right)),
            (r#""Left""#, None),
            (r#""top""#, None),
            ("1", None),
            ("null", None),
        ] {
            let body = format!(r#"{{"maxFloatingCards":4,"overlayPlace":{text}}}"#);
            let expected = Settings {
                place,
                card_limit: NonZeroUsize::new(4),
                ..NOTHING
            };
            assert_eq!(read_in(&body), expected, "{body}");
        }
    }

    #[tag(unit)]
    #[test]
    fn an_answer_that_is_not_whole_or_does_not_hold_the_settings_gives_nothing() {
        for body in [
            "",
            "[]",
            r#"{"overlayShortcut":"Alt+F5""#,
            r#"{"code":"NO"}"#,
        ] {
            assert_eq!(read_in(body), NOTHING, "{body:?}");
        }
        let settings = r#"{"overlayShortcut":"Alt+F5"}"#;
        for answer in [
            b"",
            settings.as_bytes(),
            b"HTTP/1.1 200 OK\r\n",
            b"\xff\r\n\r\n{}",
        ] {
            assert_eq!(read(answer), NOTHING, "{answer:?}");
        }
    }
}
