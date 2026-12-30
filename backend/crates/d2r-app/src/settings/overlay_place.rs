//! Place of the overlay at the top of the screen (`overlayPlace` setting).

/// Where the band and the panel of the overlay sit at the top of the screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OverlayPlace {
    /// At the left end.
    Left,
    /// In the middle.
    #[default]
    Centre,
    /// At the right end.
    Right,
}

impl OverlayPlace {
    /// Every place, from left to right.
    pub const ALL: [OverlayPlace; 3] = [
        OverlayPlace::Left,
        OverlayPlace::Centre,
        OverlayPlace::Right,
    ];

    /// Key of the place in `settings.json` and in the API: `left`, `centre` or `right`.
    pub const fn key(self) -> &'static str {
        match self {
            OverlayPlace::Left => "left",
            OverlayPlace::Centre => "centre",
            OverlayPlace::Right => "right",
        }
    }

    /// The place whose key is exactly `key`, none for any other text.
    pub fn from_key(key: &str) -> Option<OverlayPlace> {
        OverlayPlace::ALL
            .into_iter()
            .find(|place| place.key() == key)
    }

    /// The keys of every place, in the order of [`OverlayPlace::ALL`], separated by commas:
    /// the values the setting accepts.
    pub fn accepted_keys() -> String {
        OverlayPlace::ALL.map(OverlayPlace::key).join(", ")
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::OverlayPlace::{self, Centre, Left, Right};

    #[tag(unit)]
    #[test]
    fn the_key_of_a_place_is_its_lower_case_name() {
        assert_eq!(OverlayPlace::ALL, [Left, Centre, Right]);
        assert_eq!(
            OverlayPlace::ALL.map(OverlayPlace::key),
            ["left", "centre", "right"]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_place_is_found_by_its_exact_key_only() {
        for place in [Left, Centre, Right] {
            assert_eq!(OverlayPlace::from_key(place.key()), Some(place));
        }
        for other in ["Centre", " left", "center", "top", ""] {
            assert_eq!(OverlayPlace::from_key(other), None, "{other:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_accepted_keys_are_those_of_every_place_in_order() {
        assert_eq!(OverlayPlace::accepted_keys(), "left, centre, right");
    }

    #[tag(unit)]
    #[test]
    fn the_default_place_is_the_centre() {
        assert_eq!(OverlayPlace::default(), Centre);
    }
}
