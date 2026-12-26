//! What the overlay reads in the answer of the backend to `GET /api/settings`.

use d2r_app::settings::overlay_shortcut::OverlayShortcut;
use serde::Deserialize;

/// The shortcut of the overlay in the HTTP answer `answer`, none when the answer does not hold
/// it: an error, or an answer that is not whole.
pub(crate) fn shortcut(answer: &[u8]) -> Option<OverlayShortcut> {
    let end_of_head = answer.windows(4).position(|bytes| bytes == b"\r\n\r\n")?;
    let settings: Settings = serde_json::from_slice(&answer[end_of_head + 4..]).ok()?;
    OverlayShortcut::parse(&settings.overlay_shortcut)
}

/// The settings that the overlay reads, among all those served.
#[derive(Deserialize)]
struct Settings {
    #[serde(rename = "overlayShortcut")]
    overlay_shortcut: String,
}

#[cfg(test)]
mod tests {
    use super::shortcut;

    /// The text of the shortcut read in `answer`.
    fn read(answer: &str) -> Option<String> {
        shortcut(answer.as_bytes()).map(|shortcut| shortcut.to_string())
    }

    #[test]
    fn the_shortcut_is_read_among_the_other_settings() {
        // the settings that the backend serves
        let golden = include_str!("../../../testdata/golden/api/en/settings.json");
        let golden: serde_json::Value = serde_json::from_str(golden).unwrap();
        let served = golden["response"]["body"].to_string();
        let answer =
            |body: &str| format!("HTTP/1.1 200 OK\r\ncontent-type: application/json\r\n\r\n{body}");
        assert_eq!(read(&answer(&served)).as_deref(), Some("Ctrl+Space"));
        let other = r#"{"overlayPlace":"left","overlayShortcut":"Alt+F5"}"#;
        assert_eq!(read(&answer(other)).as_deref(), Some("Alt+F5"));
    }

    #[test]
    fn an_answer_without_a_whole_and_valid_shortcut_gives_none() {
        for answer in [
            "",
            "HTTP/1.1 200 OK\r\n",
            "HTTP/1.1 200 OK\r\n\r\n",
            "{\"overlayShortcut\":\"Alt+F5\"}",
            "HTTP/1.1 200 OK\r\n\r\n{\"overlayShortcut\":\"Alt+F5\"",
            "HTTP/1.1 200 OK\r\n\r\n{\"overlayShortcut\":\"alt+f5\"}",
            "HTTP/1.1 200 OK\r\n\r\n{\"overlayShortcut\":5}",
            "HTTP/1.1 503 Service Unavailable\r\n\r\n{\"code\":\"NO\"}",
        ] {
            assert_eq!(read(answer), None, "{answer:?}");
        }
    }
}
