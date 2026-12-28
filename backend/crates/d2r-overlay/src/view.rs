//! The views of the overlay page: each window of the overlay loads one of them, by its address.

/// What a card shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardItem {
    /// The key of a row of the search: one item (`item:/Eikar#0`), or the copies that the search
    /// groups (`unique:7`).
    pub key: String,
    /// The identifier of the copy shown (`/Eikar#0`), none for the whole row.
    pub copy: Option<String>,
}

/// What a window of the overlay shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum View {
    /// The band, the folded overlay.
    Band,
    /// The search, in the panel.
    Search,
    /// The settings of the overlay, in the panel.
    Settings,
    /// The card of a row of the search, or of one of its copies.
    Card {
        /// The row, with the copy if there is one.
        item: CardItem,
        /// Whether the card stays when the panel folds, which its page shows.
        pinned: bool,
    },
    /// The list of the copies of the row of this key.
    Copies(String),
}

impl View {
    /// The address of the view, on the backend whose interface is at `interface_url`
    /// (`http://127.0.0.1:8080/`).
    pub fn address(&self, interface_url: &str) -> String {
        let fragment = match self {
            View::Band => "band".to_owned(),
            View::Search => "panel".to_owned(),
            View::Settings => "settings".to_owned(),
            View::Copies(key) => format!("copies/{}", encoded(key)),
            View::Card { item, pinned } => {
                let pinned = if *pinned { "/pinned" } else { "" };
                let copy = item.copy.iter();
                let copy: String = copy.map(|id| format!("/copy/{}", encoded(id))).collect();
                format!("card/{}{copy}{pinned}", encoded(&item.key))
            }
        };
        let interface = interface_url.trim_end_matches('/');
        format!("{interface}/overlay.html#/{fragment}")
    }
}

/// `text` as one part of an address: every byte of its UTF-8 is written `%XX`, except the
/// ASCII letters and digits and `-`, `.`, `_`, `~`. `decodeURIComponent` of the page reads it
/// back.
fn encoded(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                char::from(byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{CardItem, View};

    const INTERFACE: &str = "http://127.0.0.1:8080/";

    fn card(key: &str, pinned: bool) -> View {
        card_of(key, None, pinned)
    }

    fn card_of(key: &str, copy: Option<&str>, pinned: bool) -> View {
        let item = CardItem {
            key: key.to_owned(),
            copy: copy.map(str::to_owned),
        };
        View::Card { item, pinned }
    }

    #[tag(unit)]
    #[test]
    fn each_view_has_its_address_on_the_overlay_page() {
        for (view, address) in [
            (View::Band, "http://127.0.0.1:8080/overlay.html#/band"),
            (View::Search, "http://127.0.0.1:8080/overlay.html#/panel"),
            (
                View::Settings,
                "http://127.0.0.1:8080/overlay.html#/settings",
            ),
            (
                card("unique:7", false),
                "http://127.0.0.1:8080/overlay.html#/card/unique%3A7",
            ),
            (
                card("unique:7", true),
                "http://127.0.0.1:8080/overlay.html#/card/unique%3A7/pinned",
            ),
            (
                View::Copies("set:Été/3".to_owned()),
                "http://127.0.0.1:8080/overlay.html#/copies/set%3A%C3%89t%C3%A9%2F3",
            ),
        ] {
            assert_eq!(view.address(INTERFACE), address);
        }
    }

    /// The page splits the address at each `/`, then decodes each part.
    #[tag(unit)]
    #[test]
    fn the_card_of_a_copy_adds_its_identifier_to_the_address_of_the_row() {
        for (copy, pinned, end) in [
            ("/Eikar#0", false, "copy/%2FEikar%230"),
            ("/Eikar#0", true, "copy/%2FEikar%230/pinned"),
            ("Archive/Été#51", false, "copy/Archive%2F%C3%89t%C3%A9%2351"),
        ] {
            assert_eq!(
                card_of("unique:7", Some(copy), pinned).address(INTERFACE),
                format!("http://127.0.0.1:8080/overlay.html#/card/unique%3A7/{end}")
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_interface_address_without_its_last_slash_gives_the_same_address() {
        assert_eq!(
            View::Band.address("http://127.0.0.1:8080"),
            View::Band.address(INTERFACE)
        );
    }

    #[tag(unit)]
    #[test]
    fn the_key_of_a_row_is_encoded_in_the_address_of_its_card() {
        for (id, encoded) in [
            ("/Eikar#0", "%2FEikar%230"),
            ("Archive/Lydia#51", "Archive%2FLydia%2351"),
            (
                "Été 100%/A-b_c.d~e#1",
                "%C3%89t%C3%A9%20100%25%2FA-b_c.d~e%231",
            ),
            ("../?a=1&b", "..%2F%3Fa%3D1%26b"),
        ] {
            assert_eq!(
                card(id, false).address(INTERFACE),
                format!("http://127.0.0.1:8080/overlay.html#/card/{encoded}")
            );
        }
    }
}
