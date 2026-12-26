//! The place of the windows of the overlay on their screen.

/// Width and height of the band.
const BAND: (f64, f64) = (148.0, 26.0);
/// Width and height of the button of the band, around the arrow drawn in its middle.
const BUTTON: (f64, f64) = (40.0, 26.0);
/// Width and largest height of the panel.
const PANEL: (f64, f64) = (640.0, 544.0);
/// Width and largest height of the card.
const CARD: (f64, f64) = (304.0, 728.0);
/// Distance between the panel and the card.
const CARD_GAP: f64 = 16.0;
/// Distance between the top of the screen and the card.
const CARD_TOP: f64 = 60.0;

/// The screen of the overlay, whose top left corner is the origin of the places.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    /// Width in physical pixels.
    pub width: u32,
    /// Height in physical pixels.
    pub height: u32,
    /// Physical pixels per logical pixel (1.5 for a Windows scale of 150 %).
    pub scale_factor: f64,
}

/// The place of a window, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// Distance from the left side of the screen.
    pub left: f64,
    /// Distance from the top of the screen.
    pub top: f64,
    /// Width of the window.
    pub width: f64,
    /// Height of the window.
    pub height: f64,
}

/// The place of each window at its start. The panel and the card then take the height of their
/// content, which never exceeds the one given here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Places {
    /// The band, at the top centre.
    pub band: Place,
    /// The button that opens the panel, in the middle of the band. The mouse goes through the
    /// rest of the band.
    pub button: Place,
    /// The panel, right under the band and never over it.
    pub panel: Place,
    /// The card, at the right of the panel and never over it nor over the band.
    pub card: Place,
}

impl Places {
    /// The places on `screen`.
    pub fn on(screen: Screen) -> Places {
        let screen_width = f64::from(screen.width) / screen.scale_factor;
        let screen_height = f64::from(screen.height) / screen.scale_factor;
        let top_centre = |(width, height): (f64, f64)| Place {
            left: ((screen_width - width) / 2.0).max(0.0),
            top: 0.0,
            width: width.min(screen_width),
            height: height.min(screen_height),
        };
        let band = top_centre(BAND);
        // on a screen too narrow for the panel and the card, both and their gap shrink alike
        let narrowing = (screen_width / (PANEL.0 + CARD_GAP + CARD.0)).min(1.0);
        let [panel_width, gap, card_width] =
            [PANEL.0, CARD_GAP, CARD.0].map(|width| width * narrowing);
        // at the centre, or further left to leave the card its room
        let left =
            ((screen_width - panel_width) / 2.0).min(screen_width - panel_width - gap - card_width);
        let card_top = CARD_TOP.min(screen_height - CARD.1).max(band.height);
        Places {
            band,
            button: top_centre(BUTTON),
            panel: Place {
                left,
                top: band.height,
                width: panel_width,
                height: PANEL.1.min(screen_height - band.height),
            },
            card: Place {
                left: left + panel_width + gap,
                top: card_top,
                width: card_width,
                height: CARD.1.min(screen_height - card_top),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Place, Places, Screen};

    fn places(width: u32, height: u32, scale_factor: f64) -> Places {
        Places::on(Screen {
            width,
            height,
            scale_factor,
        })
    }

    fn place(left: f64, top: f64, width: f64, height: f64) -> Place {
        Place {
            left,
            top,
            width,
            height,
        }
    }

    #[test]
    fn the_panel_is_right_under_the_band_and_the_card_beside_the_panel() {
        assert_eq!(
            places(1920, 1080, 1.0),
            Places {
                band: place(886.0, 0.0, 148.0, 26.0),
                button: place(940.0, 0.0, 40.0, 26.0),
                panel: place(640.0, 26.0, 640.0, 544.0),
                card: place(1296.0, 60.0, 304.0, 728.0),
            }
        );
    }

    #[test]
    fn the_windows_keep_their_logical_size_on_a_scaled_screen() {
        assert_eq!(
            places(3840, 2160, 1.5),
            Places {
                band: place(1206.0, 0.0, 148.0, 26.0),
                button: place(1260.0, 0.0, 40.0, 26.0),
                panel: place(960.0, 26.0, 640.0, 544.0),
                card: place(1616.0, 60.0, 304.0, 728.0),
            }
        );
    }

    #[test]
    fn a_panel_too_centred_for_the_card_moves_to_the_left_under_the_band() {
        // the last width where the panel stays centred
        assert_eq!(places(1280, 800, 1.0).panel.left, 320.0);
        let places = places(1024, 800, 1.0);
        assert_eq!(places.band, place(438.0, 0.0, 148.0, 26.0));
        assert_eq!(places.panel, place(64.0, 26.0, 640.0, 544.0));
        assert_eq!(places.card, place(720.0, 60.0, 304.0, 728.0));
    }

    #[test]
    fn the_panel_and_the_card_share_a_screen_too_narrow_for_both() {
        let places = places(480, 800, 1.0);
        assert_eq!(places.panel, place(0.0, 26.0, 320.0, 544.0));
        assert_eq!(places.card, place(328.0, 60.0, 152.0, 728.0));
    }

    #[test]
    fn the_card_moves_up_then_shrinks_on_a_low_screen_and_the_panel_only_shrinks() {
        for (height, panel, card) in [
            (768, (26.0, 544.0), (40.0, 728.0)),
            (600, (26.0, 544.0), (26.0, 574.0)),
            (400, (26.0, 374.0), (26.0, 374.0)),
        ] {
            let places = places(1920, height, 1.0);
            assert_eq!((places.panel.top, places.panel.height), panel, "{height}");
            assert_eq!((places.card.top, places.card.height), card, "{height}");
        }
    }

    #[test]
    fn the_band_takes_the_size_of_a_smaller_screen() {
        let places = places(200, 40, 2.0);
        assert_eq!(places.band, place(0.0, 0.0, 100.0, 20.0));
        assert_eq!(places.button, place(30.0, 0.0, 40.0, 20.0));
    }

    /// Far less than a pixel: what the computations lose.
    const NOTHING: f64 = 1e-6;

    /// Whether two windows share a part of the screen. Two windows side by side do not.
    fn overlap(one: Place, other: Place) -> bool {
        let shared = |start: f64, size: f64, other_start: f64, other_size: f64| {
            (start + size).min(other_start + other_size) - start.max(other_start) > NOTHING
        };
        shared(one.left, one.width, other.left, other.width)
            && shared(one.top, one.height, other.top, other.height)
    }

    #[test]
    fn no_window_leaves_the_screen_nor_covers_another() {
        for (width, height) in [
            (3840, 2160),
            (2560, 1080),
            (1920, 1080),
            (1366, 768),
            (1280, 720),
            (1080, 1920),
            (800, 600),
            (320, 200),
        ] {
            for scale_factor in [1.0, 1.25, 1.5, 2.0] {
                let screen_width = f64::from(width) / scale_factor + NOTHING;
                let screen_height = f64::from(height) / scale_factor + NOTHING;
                let places = places(width, height, scale_factor);
                let Places {
                    band,
                    button,
                    panel,
                    card,
                } = places;
                for window in [band, button, panel, card] {
                    assert!(window.left >= -NOTHING, "{window:?}");
                    assert!(window.top >= 0.0, "{window:?}");
                    assert!(window.left + window.width <= screen_width, "{window:?}");
                    assert!(window.top + window.height <= screen_height, "{window:?}");
                }
                assert!(!overlap(band, panel), "{places:?}");
                assert!(!overlap(band, card), "{places:?}");
                assert!(!overlap(panel, card), "{places:?}");
                // the panel hangs from the band
                assert_eq!(panel.top, band.height);
                assert!(panel.left <= band.left, "{places:?}");
                assert!(panel.left + panel.width > button.left, "{places:?}");
            }
        }
    }
}
