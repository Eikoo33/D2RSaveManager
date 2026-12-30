//! The addresses a window of the overlay may show: those of the backend, and nothing else.

/// Whether a window may load `address`: only a page of the backend whose interface is at
/// `interface_url` (`http://127.0.0.1:8080/`). A refusal is logged.
pub(crate) fn may_load(address: &str, interface_url: &str) -> bool {
    let backend = interface_url.trim_end_matches('/');
    let allowed = address
        .strip_prefix(backend)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
    if !allowed {
        tracing::warn!("Page refused, not the backend: {}", site(address));
    }
    allowed
}

/// Logs that a page asked for a new window on `address`: no window is ever opened.
pub(crate) fn refuse_new_window(address: &str) {
    tracing::warn!("New window refused: {}", site(address));
}

/// The site of `address`, for the logs: its scheme and its host, without credentials, path nor
/// query. An address without a host gives its scheme alone.
fn site(address: &str) -> String {
    let end = |text: &str, stops: &[char]| text.find(stops).unwrap_or(text.len());
    let Some((scheme, rest)) = address.split_once("://") else {
        return format!("{}:", &address[..end(address, &[':'])]);
    };
    let authority = &rest[..end(rest, &['/', '?', '#', '\\'])];
    let host = authority.rfind('@').map_or(0, |at| at + 1);
    format!("{scheme}://{}", &authority[host..])
}

#[cfg(test)]
mod tests {
    use d2r_app::testing::log_capture::captured;
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{may_load, refuse_new_window};

    const INTERFACE: &str = "http://127.0.0.1:8080/";

    #[tag(unit)]
    #[test]
    fn a_page_of_the_backend_is_loaded_without_a_log() {
        for address in [
            "http://127.0.0.1:8080/overlay.html#/band",
            "http://127.0.0.1:8080/",
            "http://127.0.0.1:8080",
        ] {
            let (allowed, logs) = captured(|| may_load(address, INTERFACE));
            assert!(allowed, "{address}");
            assert_eq!(logs, [], "{address}");
        }
    }

    /// The refusal logged names the site alone: neither credentials, nor path, nor query.
    #[tag(unit)]
    #[test]
    fn any_other_address_is_refused_and_logged_without_its_details() {
        for (address, site) in [
            ("https://example.com/a?token=1#b", "https://example.com"),
            ("https://127.0.0.1:8080/", "https://127.0.0.1:8080"),
            ("http://127.0.0.1:8081/", "http://127.0.0.1:8081"),
            ("http://127.0.0.1:80801/", "http://127.0.0.1:80801"),
            ("http://127.0.0.1:8080.evil/", "http://127.0.0.1:8080.evil"),
            ("http://127.0.0.1:8080@evil/", "http://evil"),
            ("http://user:secret@evil?q=1", "http://evil"),
            ("file:///C:/Windows/win.ini", "file://"),
            ("data:text/html,<b>secret</b>", "data:"),
            ("", ":"),
        ] {
            let (allowed, logs) = captured(|| may_load(address, INTERFACE));
            assert!(!allowed, "{address}");
            assert_eq!(
                logs,
                [(
                    Level::WARN,
                    format!("Page refused, not the backend: {site}")
                )]
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_new_window_is_logged() {
        let ((), logs) = captured(|| refuse_new_window("https://example.com/a?token=1"));
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "New window refused: https://example.com".to_owned()
            )]
        );
    }
}
