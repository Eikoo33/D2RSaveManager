//! The place of the windows of the overlay on the main screen.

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

/// The main screen, whose top left corner is the origin of the places.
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
    /// The panel, at the top centre.
    pub panel: Place,
    /// The card, at the right of the panel.
    pub card: Place,
}

impl Places {
    /// The places on `screen`.
    pub fn on(screen: Screen) -> Places {
        let screen_width = f64::from(screen.width) / screen.scale_factor;
        let screen_height = f64::from(screen.height) / screen.scale_factor;
        // the size wanted, reduced then moved back inside the screen
        let inside = |left: f64, top: f64, (width, height): (f64, f64)| {
            let width = width.min(screen_width);
            let height = height.min(screen_height);
            Place {
                left: left.min(screen_width - width),
                top: top.min(screen_height - height),
                width,
                height,
            }
        };
        let top_centre = |size: (f64, f64)| {
            let left = (screen_width - size.0) / 2.0;
            inside(left.max(0.0), 0.0, size)
        };
        let panel = top_centre(PANEL);
        Places {
            band: top_centre(BAND),
            button: top_centre(BUTTON),
            panel,
            card: inside(panel.left + panel.width + CARD_GAP, CARD_TOP, CARD),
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
    fn the_band_its_button_and_the_panel_are_at_the_top_centre_and_the_card_beside_the_panel() {
        assert_eq!(
            places(1920, 1080, 1.0),
            Places {
                band: place(886.0, 0.0, 148.0, 26.0),
                button: place(940.0, 0.0, 40.0, 26.0),
                panel: place(640.0, 0.0, 640.0, 544.0),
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
                panel: place(960.0, 0.0, 640.0, 544.0),
                card: place(1616.0, 60.0, 304.0, 728.0),
            }
        );
    }

    #[test]
    fn a_card_without_room_beside_the_panel_is_moved_back_inside_the_screen() {
        let places = places(1024, 768, 1.0);
        assert_eq!(places.panel, place(192.0, 0.0, 640.0, 544.0));
        assert_eq!(places.card, place(720.0, 40.0, 304.0, 728.0));
    }

    #[test]
    fn a_window_larger_than_the_screen_takes_the_size_of_the_screen() {
        assert_eq!(
            places(200, 40, 2.0),
            Places {
                band: place(0.0, 0.0, 100.0, 20.0),
                button: place(30.0, 0.0, 40.0, 20.0),
                panel: place(0.0, 0.0, 100.0, 20.0),
                card: place(0.0, 0.0, 100.0, 20.0),
            }
        );
    }

    #[test]
    fn no_window_leaves_the_screen() {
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
                let screen_width = f64::from(width) / scale_factor;
                let screen_height = f64::from(height) / scale_factor;
                let Places {
                    band,
                    button,
                    panel,
                    card,
                } = places(width, height, scale_factor);
                for window in [band, button, panel, card] {
                    assert!(window.left >= 0.0, "{window:?}");
                    assert!(window.top >= 0.0, "{window:?}");
                    assert!(window.left + window.width <= screen_width, "{window:?}");
                    assert!(window.top + window.height <= screen_height, "{window:?}");
                }
            }
        }
    }
}
