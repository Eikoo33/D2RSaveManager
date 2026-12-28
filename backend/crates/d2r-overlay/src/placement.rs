//! The place of the windows of the overlay on their screen.

use std::ops::RangeInclusive;

use d2r_app::settings::overlay_place::OverlayPlace;

/// Width and height of the band.
const BAND: (f64, f64) = (148.0, 26.0);
/// Width of the button of the band, around the arrow drawn in its middle. It is as high as the
/// band.
const BUTTON_WIDTH: f64 = 40.0;
/// Width and largest height of the panel.
const PANEL: (f64, f64) = (640.0, 544.0);
/// Width of the card, and its height at its opening. Its content can make it higher
/// ([`Places::highest_card`]). It is the largest height of the list of the copies.
const CARD: (f64, f64) = (304.0, 728.0);
/// Width of a pair, whose two cards are 10 apart.
const PAIR_WIDTH: f64 = 2.0 * CARD.0 + 10.0;
/// Distance between the panel and the card.
const CARD_GAP: f64 = 16.0;
/// Distance between a side of the screen and the band or the panel that stands at this side.
const SIDE_MARGIN: f64 = CARD_GAP;
/// Distance between the top of the screen and the card.
const CARD_TOP: f64 = 60.0;
/// Distance between the corners of two cards that share a column.
const CASCADE: f64 = 32.0;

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

impl Place {
    /// Whether the two windows share a part of the screen. Two windows side by side do not.
    pub(crate) fn overlaps(self, other: Place) -> bool {
        self.left < other.left + other.width
            && other.left < self.left + self.width
            && self.top < other.top + other.height
            && other.top < self.top + self.height
    }

    /// Whether none of `others` shares a part of the screen with this window.
    fn is_free_of(self, others: &[Place]) -> bool {
        !others.iter().any(|other| other.overlaps(self))
    }

    /// Whether this card is so close to `other` that the two cannot be told apart.
    fn hides_head_of(self, other: Place) -> bool {
        (self.left - other.left).abs() < CASCADE && (self.top - other.top).abs() < CASCADE
    }
}

/// A side of the panel.
#[derive(Clone, Copy)]
enum Side {
    Right,
    Left,
}

/// `start`, then one `step` further each time.
fn steps(start: f64, step: f64) -> impl Iterator<Item = f64> {
    std::iter::successors(Some(start), move |place| Some(place + step))
}

/// The place of each window at its start. The panel and the card then take the height of their
/// content. The panel never exceeds the height given here. The card can: its limit is
/// [`Places::highest_card`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Places {
    /// The band, at the top of the screen.
    pub band: Place,
    /// The button that opens the panel, in the middle of the band. The mouse goes through the
    /// rest of the band.
    pub button: Place,
    /// The panel, right under the band and never over it.
    pub panel: Place,
    /// The first card, beside the panel and never over it nor over the band. It is at the right
    /// of the panel, or at its left when the overlay is at the right of the screen.
    pub card: Place,
    /// Width of the screen.
    pub screen_width: f64,
    /// Height of the screen.
    pub screen_height: f64,
}

impl Places {
    /// The places on `screen`, for an overlay at `place` of its top edge.
    pub fn on(screen: Screen, place: OverlayPlace) -> Places {
        let screen_width = f64::from(screen.width) / screen.scale_factor;
        let screen_height = f64::from(screen.height) / screen.scale_factor;
        // where a window of this width starts at its place, with its margin at a side
        let start = |width: f64| match place {
            OverlayPlace::Left => SIDE_MARGIN,
            OverlayPlace::Centre => (screen_width - width) / 2.0,
            OverlayPlace::Right => screen_width - width - SIDE_MARGIN,
        };
        let band_width = BAND.0.min(screen_width);
        let band = Place {
            left: start(band_width).min(screen_width - band_width).max(0.0),
            top: 0.0,
            width: band_width,
            height: BAND.1.min(screen_height),
        };
        let button_width = BUTTON_WIDTH.min(band.width);
        // on a screen too narrow for the panel and the card, both and their gap shrink alike
        let narrowing = (screen_width / (PANEL.0 + CARD_GAP + CARD.0)).min(1.0);
        let [panel_width, gap, card_width] =
            [PANEL.0, CARD_GAP, CARD.0].map(|width| width * narrowing);
        // at its place, or further from the side of the card to leave the card its room
        let beside = gap + card_width;
        let (panel_left, card_left) = if place == OverlayPlace::Right {
            let left = start(panel_width).max(beside);
            (left, left - beside)
        } else {
            let left = start(panel_width).min(screen_width - panel_width - beside);
            (left, left + panel_width + gap)
        };
        // what the computation loses must not put it out of the screen
        let card_left = card_left.min(screen_width - card_width);
        let card_top = CARD_TOP.min(screen_height - CARD.1).max(band.height);
        Places {
            band,
            button: Place {
                left: band.left + (band.width - button_width) / 2.0,
                width: button_width,
                ..band
            },
            panel: Place {
                left: panel_left,
                top: band.height,
                width: panel_width,
                height: PANEL.1.min(screen_height - band.height),
            },
            card: Place {
                left: card_left,
                top: card_top,
                width: card_width,
                height: CARD.1.min(screen_height - card_top),
            },
            screen_width,
            screen_height,
        }
    }

    /// The width of a pair of cards: two cards wide when the screen holds the panel and the pair side
    /// by side, otherwise one card wide.
    pub(crate) fn pair_width(&self) -> f64 {
        if PAIR_WIDTH + CARD_GAP <= self.screen_width - self.panel.width {
            PAIR_WIDTH
        } else {
            self.card.width
        }
    }

    /// Whether a window of this `width` is wider than a card.
    pub(crate) fn is_wide(&self, width: f64) -> bool {
        width > self.card.width
    }

    /// The place of a new window of this `width`, a card or a pair, when the windows at `open` are
    /// shown: the rule of [`Places::next_card`], except without a free column. A pair then goes lower
    /// against the panel, never over it. The panel has made room for it before
    /// ([`Places::with_pairs`], [`Places::with_room`]).
    pub(crate) fn next_place(&self, width: f64, open: &[Place], list: Option<Place>) -> Place {
        if !self.is_wide(width) {
            return self.next_card(open, list);
        }
        let columns = self.columns_from(width, list);
        let mut lower = columns.iter().flat_map(|column| self.lower(*column));
        self.free_place(width, open, list)
            .or_else(|| lower.find(|place| !open.iter().any(|card| card.hides_head_of(*place))))
            .or_else(|| columns.first().copied())
            .unwrap_or(self.card)
    }

    /// The columns of a window of this `width`, those of the side of `list` first.
    fn columns_from(&self, width: f64, list: Option<Place>) -> Vec<Place> {
        let mut sides = self.columns(width);
        if list.is_some_and(|list| list.left < self.panel.left) {
            sides.reverse();
        }
        sides.concat()
    }

    /// The first free column for a window of this `width`.
    fn free_place(&self, width: f64, open: &[Place], list: Option<Place>) -> Option<Place> {
        let mut columns = self.columns_from(width, list).into_iter();
        columns.find(|column| column.is_free_of(open))
    }

    /// `from`, then the places lower and lower under it that stay inside the screen.
    fn lower(&self, from: Place) -> impl Iterator<Item = Place> {
        let last = self.screen_height;
        steps(from.top, CASCADE)
            .take_while(move |top| top + from.height <= last)
            .map(move |top| Place { top, ..from })
    }

    /// The place of a new card when the windows at `open`, cards or list of copies, are shown: the
    /// first free column among those at the right of the panel, then those at its left. The side of
    /// `list`, the list of the copies, comes first. Without a free column, the place of the first
    /// card, or a few steps lower then further towards the panel, so that the head of the card
    /// below stays in view.
    pub(crate) fn next_card(&self, open: &[Place], list: Option<Place>) -> Place {
        let towards_panel = CASCADE.copysign(self.panel.left - self.card.left);
        self.free_place(self.card.width, open, list)
            .or_else(|| {
                steps(self.card.left, towards_panel)
                    .take_while(|left| self.lefts(self.card.width).contains(left))
                    .flat_map(|left| self.lower(Place { left, ..self.card }))
                    .find(|place| !open.iter().any(|card| card.hides_head_of(*place)))
            })
            .unwrap_or(self.card)
    }

    /// These places, with the panel moved when the list of the copies and what goes beside it have no
    /// room, and the place of the list. The band stays where it is. The cards at `moved`, moved by
    /// the player, and those at `pinned` stay where they are, except a pinned card under the list,
    /// which goes beside it like the other cards, whose widths are `loose`. One column is kept for
    /// the next card.
    ///
    /// The list opens at the right of the panel when this side has room for the list and a card,
    /// otherwise at the left when that side has. The panel then only moves away from this side. When
    /// neither side has room, the panel goes the shorter way, to the left if both are as long, and
    /// the list opens on the side that it leaves.
    ///
    /// When the screen is too narrow for every card, only the list and one card count. When it is
    /// too narrow for these two, the panel stays where it is, or where a pair needs it
    /// ([`Places::with_pairs`]).
    pub(crate) fn with_room(
        &self,
        moved: &[Place],
        pinned: &[Place],
        loose: &[f64],
    ) -> (Places, Place) {
        let has_two = |side| self.free_columns(side, self.card.width, moved).len() >= 2;
        let sides = if has_two(Side::Right) {
            &[Side::Right][..]
        } else if has_two(Side::Left) {
            &[Side::Left][..]
        } else {
            &[Side::Right, Side::Left][..]
        };
        let with_side = |side: &Side| {
            let side = *side;
            let ways = self.further_from(side, 2.0 * self.column_step());
            ways.map(move |places| (side, places))
        };
        let ways = self.shorter_first(sides.iter().flat_map(with_side));
        let shortest = |pinned: &[Place], loose: &[f64]| {
            ways.iter().find_map(|(side, places)| {
                let list = places.list_with_room(*side, moved, pinned, loose);
                list.map(|list| (*places, list))
            })
        };
        shortest(pinned, loose)
            .or_else(|| shortest(&[], &[]))
            .unwrap_or_else(|| {
                let places = self.with_pairs(moved, pinned, loose);
                (places, places.copies(moved))
            })
    }

    /// These places without a list of the copies, with the panel moved when a pair has no room beside
    /// it. The band stays where it is. The cards at `moved`, moved by the player, and those at `pinned`
    /// stay where they are. The panel leaves its place for a pair only: it covers no pair, and leaves a
    /// free column to each window that is to come, whose widths are `loose`.
    ///
    /// The panel goes the shorter way, to the left if both are as long. When there is no room for
    /// everything, only the pairs count, then only those that the player has not moved. When there is
    /// still none, the panel leaves its room to one pair: the pairs at `pinned` that it covers then have
    /// to go elsewhere.
    pub(crate) fn with_pairs(&self, moved: &[Place], pinned: &[Place], loose: &[f64]) -> Places {
        let pairs_of = |cards: &[Place]| -> Vec<Place> {
            let pairs = cards.iter().filter(|card| self.is_wide(card.width));
            pairs.copied().collect()
        };
        let (moved_pairs, pinned_pairs) = (pairs_of(moved), pairs_of(pinned));
        let pairs = loose.iter().copied().filter(|width| self.is_wide(*width));
        let pairs: Vec<f64> = pairs.collect();
        // those that go elsewhere when the panel covers them
        let one_pair = if pinned_pairs.is_empty() && pairs.is_empty() {
            vec![]
        } else {
            vec![self.pair_width()]
        };
        if one_pair.is_empty() && moved_pairs.is_empty() {
            return *self;
        }
        let step = self.column_step();
        // a pair, or two columns, is what stands at the side of the screen
        let rooms = [PAIR_WIDTH + self.gap(), 2.0 * step];
        let ways = [Side::Right, Side::Left].into_iter().flat_map(|side| {
            let ways = rooms.map(|room| self.further_from(side, room));
            ways.into_iter().flatten().map(move |places| (side, places))
        });
        let ways = self.shorter_first(ways);
        let staying = [moved, pinned].concat();
        let kept = [&moved_pairs[..], pinned].concat();
        let kept_pairs = [&moved_pairs[..], &pinned_pairs].concat();
        // the windows that keep their place, those that the panel covers not, and those to come
        let tries = [
            (&staying, &kept, loose),
            (&kept_pairs, &kept_pairs, &pairs[..]),
            (&pinned_pairs, &pinned_pairs, &pairs),
            (&vec![], &vec![], &one_pair),
        ];
        let shortest = tries.iter().find_map(|(staying, kept, loose)| {
            let mut ways = ways.iter().map(|(_, places)| places);
            ways.find(|places| places.panel.is_free_of(kept) && places.has_columns(staying, loose))
        });
        shortest.copied().unwrap_or(*self)
    }

    /// Whether windows of the widths `loose` have each a free column beside the cards at `staying`.
    fn has_columns(&self, staying: &[Place], loose: &[f64]) -> bool {
        let mut open = staying.to_vec();
        loose.iter().all(|width| {
            let free = self.free_place(*width, &open, None);
            open.extend(free);
            free.is_some()
        })
    }

    /// `ways`, those that move the panel the least first. Two ways as long keep their order.
    fn shorter_first(&self, ways: impl Iterator<Item = (Side, Places)>) -> Vec<(Side, Places)> {
        let mut ways: Vec<_> = ways.collect();
        let way = |places: &Places| (places.panel.left - self.panel.left).abs();
        ways.sort_by(|(_, one), (_, other)| way(one).total_cmp(&way(other)));
        ways
    }

    /// These places, then the same with the panel further and further from `side`, as far as the
    /// other side of the screen. The panel leaves `room` on `side`, then one column more each time.
    fn further_from(&self, side: Side, room: f64) -> impl Iterator<Item = Places> + use<> {
        let here = *self;
        let step = self.column_step();
        let last = self.screen_width - self.panel.width;
        let rooms = steps(room, step).take_while(move |room| *room <= last);
        let further = rooms.map(move |room| {
            let (panel, card) = match side {
                Side::Right => (last - room, last - room + here.panel.width + here.gap()),
                Side::Left => (room, room - step),
            };
            Places {
                panel: Place {
                    left: panel,
                    ..here.panel
                },
                card: Place {
                    left: card,
                    ..here.card
                },
                ..here
            }
        });
        let further = further.filter(move |places| match side {
            Side::Right => places.panel.left < here.panel.left,
            Side::Left => places.panel.left > here.panel.left,
        });
        std::iter::once(here).chain(further)
    }

    /// The place of the list of the copies on `side`, if this side has room for what
    /// [`Places::with_room`] says and the panel covers no pinned card.
    fn list_with_room(
        &self,
        side: Side,
        moved: &[Place],
        pinned: &[Place],
        loose: &[f64],
    ) -> Option<Place> {
        let columns = self.free_columns(side, self.card.width, moved);
        let (list, others) = columns.split_first()?;
        let (under_list, staying): (Vec<Place>, Vec<Place>) =
            pinned.iter().partition(|card| card.overlaps(*list));
        let under_list = under_list.iter().map(|card| card.width);
        let mut open = [moved, &staying, &[*list]].concat();
        let have_columns = under_list.chain(loose.iter().copied()).all(|width| {
            let free = self.free_columns(side, width, &open).first().copied();
            open.extend(free);
            free.is_some()
        });
        let has_room = !others.is_empty() && have_columns && self.panel.is_free_of(pinned);
        has_room.then_some(*list)
    }

    /// The place of the list of the copies when the cards at `cards` stay where they are. The list
    /// takes the free column nearest to the panel on the side that has room for the list and a card:
    /// at the right first, otherwise at the left. When neither side has room for both, it takes the
    /// nearest free column of the two sides. Without one, the place of the first card. The list is
    /// as wide as a card, and never over the panel.
    pub(crate) fn copies(&self, cards: &[Place]) -> Place {
        let free = |side: Vec<Place>| {
            let ranked = side.into_iter().enumerate();
            let free = ranked.filter(|(_, column)| column.is_free_of(cards));
            free.collect::<Vec<_>>()
        };
        let sides = self.columns(self.card.width).map(free);
        let nearest = || sides.iter().flatten().min_by_key(|(rank, _)| *rank);
        let with_room = sides.iter().find(|side| side.len() >= 2);
        let column = with_room.map_or_else(nearest, |side| side.first());
        column.map_or(self.card, |(_, column)| *column)
    }

    /// The columns of `side` for a window of this `width` ([`Places::columns`]) that no card at
    /// `cards` touches.
    fn free_columns(&self, side: Side, width: f64, cards: &[Place]) -> Vec<Place> {
        let [right, left] = self.columns(width);
        let columns = match side {
            Side::Right => right,
            Side::Left => left,
        };
        let free = columns
            .into_iter()
            .filter(|column| column.is_free_of(cards));
        free.collect()
    }

    /// The columns inside the screen for a window of this `width`, a card or a pair: those at the
    /// right of the panel, then those at its left. On each side, the nearest one to the panel comes
    /// first. The next one is the width of a card further.
    fn columns(&self, width: f64) -> [Vec<Place>; 2] {
        let lefts = self.lefts(width);
        let step = self.column_step();
        let right = self.panel.left + self.panel.width + self.gap();
        let left = self.panel.left - (width + self.gap());
        [(right, step), (left, -step)].map(|(start, step)| {
            let inside = steps(start, step).take_while(|left| lefts.contains(left));
            let place = |left| Place {
                left,
                width,
                ..self.card
            };
            inside.map(place).collect()
        })
    }

    /// The distance between two windows side by side, as narrowed as the card.
    fn gap(&self) -> f64 {
        CARD_GAP * self.card.width / CARD.0
    }

    /// The distance between the left sides of two neighbouring columns.
    fn column_step(&self) -> f64 {
        self.card.width + self.gap()
    }

    /// Where the left side of a window of this `width` can be inside the screen.
    fn lefts(&self, width: f64) -> RangeInclusive<f64> {
        0.0..=self.screen_width - width
    }

    /// The card at `from` moved by `x` to the right and `y` down, kept inside the screen.
    pub(crate) fn moved(&self, from: Place, x: i32, y: i32) -> Place {
        let inside = |start: f64, by: i32, size: f64, screen: f64| {
            (start + f64::from(by)).min(screen - size).max(0.0)
        };
        Place {
            left: inside(from.left, x, from.width, self.screen_width),
            top: inside(from.top, y, from.height, self.screen_height),
            ..from
        }
    }

    /// The largest height of a card or a pair: the whole screen under the band.
    pub(crate) fn highest_card(&self) -> f64 {
        self.screen_height - self.band.height
    }

    /// The card at `place` with this height, up to [`Places::highest_card`]. It keeps its top while
    /// the bottom of the screen lets it. Otherwise, it goes up, just enough, and never over the band.
    pub(crate) fn resized(&self, place: Place, height: f64) -> Place {
        let height = height.min(self.highest_card());
        Place {
            top: place.top.min(self.screen_height - height),
            height,
            ..place
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_app::settings::overlay_place::OverlayPlace;
    use d2r_test_tag::tag;

    use super::{Place, Places, Screen};

    fn places(width: u32, height: u32, scale_factor: f64) -> Places {
        places_at(OverlayPlace::Centre, width, height, scale_factor)
    }

    fn places_at(place: OverlayPlace, width: u32, height: u32, scale_factor: f64) -> Places {
        let screen = Screen {
            width,
            height,
            scale_factor,
        };
        Places::on(screen, place)
    }

    fn place(left: f64, top: f64, width: f64, height: f64) -> Place {
        Place {
            left,
            top,
            width,
            height,
        }
    }

    #[tag(unit)]
    #[test]
    fn the_panel_is_right_under_the_band_and_the_card_beside_the_panel() {
        assert_eq!(
            places(1920, 1080, 1.0),
            Places {
                band: place(886.0, 0.0, 148.0, 26.0),
                button: place(940.0, 0.0, 40.0, 26.0),
                panel: place(640.0, 26.0, 640.0, 544.0),
                card: place(1296.0, 60.0, 304.0, 728.0),
                screen_width: 1920.0,
                screen_height: 1080.0,
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn the_windows_keep_their_logical_size_on_a_scaled_screen() {
        assert_eq!(
            places(3840, 2160, 1.5),
            Places {
                band: place(1206.0, 0.0, 148.0, 26.0),
                button: place(1260.0, 0.0, 40.0, 26.0),
                panel: place(960.0, 26.0, 640.0, 544.0),
                card: place(1616.0, 60.0, 304.0, 728.0),
                screen_width: 2560.0,
                screen_height: 1440.0,
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn a_panel_too_centred_for_the_card_moves_to_the_left_under_the_band() {
        // the last width where the panel stays centred
        assert_eq!(places(1280, 800, 1.0).panel.left, 320.0);
        let places = places(1024, 800, 1.0);
        assert_eq!(places.band, place(438.0, 0.0, 148.0, 26.0));
        assert_eq!(places.panel, place(64.0, 26.0, 640.0, 544.0));
        assert_eq!(places.card, place(720.0, 60.0, 304.0, 728.0));
    }

    #[tag(unit)]
    #[test]
    fn the_panel_and_the_card_share_a_screen_too_narrow_for_both() {
        let places = places(480, 800, 1.0);
        assert_eq!(places.panel, place(0.0, 26.0, 320.0, 544.0));
        assert_eq!(places.card, place(328.0, 60.0, 152.0, 728.0));
    }

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn the_band_takes_the_size_of_a_smaller_screen() {
        let places = places(200, 40, 2.0);
        assert_eq!(places.band, place(0.0, 0.0, 100.0, 20.0));
        assert_eq!(places.button, place(30.0, 0.0, 40.0, 20.0));
    }

    #[tag(unit)]
    #[test]
    fn at_the_left_or_at_the_right_the_windows_keep_a_margin_and_the_card_opens_beside_the_panel() {
        let left = places_at(OverlayPlace::Left, 1920, 1080, 1.0);
        assert_eq!(left.band, place(16.0, 0.0, 148.0, 26.0));
        assert_eq!(left.button, place(70.0, 0.0, 40.0, 26.0));
        assert_eq!(left.panel, place(16.0, 26.0, 640.0, 544.0));
        assert_eq!(left.card, place(672.0, 60.0, 304.0, 728.0));
        // the only place for the card is at the left of the panel
        let right = places_at(OverlayPlace::Right, 1920, 1080, 1.0);
        assert_eq!(right.band, place(1756.0, 0.0, 148.0, 26.0));
        assert_eq!(right.button, place(1810.0, 0.0, 40.0, 26.0));
        assert_eq!(right.panel, place(1264.0, 26.0, 640.0, 544.0));
        assert_eq!(right.card, place(944.0, 60.0, 304.0, 728.0));
    }

    #[tag(unit)]
    #[test]
    fn the_margin_of_the_panel_gives_its_room_to_the_card_on_a_narrow_screen() {
        for (width, left, right) in [
            (1024, (16.0, 672.0), (368.0, 48.0)),
            (976, (16.0, 672.0), (320.0, 0.0)),
            (970, (10.0, 666.0), (320.0, 0.0)),
            (960, (0.0, 656.0), (320.0, 0.0)),
            (480, (0.0, 328.0), (160.0, 0.0)),
        ] {
            for (place, expected) in [(OverlayPlace::Left, left), (OverlayPlace::Right, right)] {
                let places = places_at(place, width, 800, 1.0);
                assert_eq!((places.panel.left, places.card.left), expected, "{width}");
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_card_goes_to_the_left_first_only_beside_a_list_that_starts_before_the_panel() {
        let places = places(1920, 1080, 1.0);
        for (list, left) in [(639.0, 320.0), (640.0, 1296.0)] {
            let list = Place {
                left: list,
                ..places.card
            };
            assert_eq!(places.next_card(&[], Some(list)).left, left, "{list:?}");
        }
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

    #[tag(unit)]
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
                for place in OverlayPlace::ALL {
                    let screen_width = f64::from(width) / scale_factor + NOTHING;
                    let screen_height = f64::from(height) / scale_factor + NOTHING;
                    let places = places_at(place, width, height, scale_factor);
                    let Places {
                        band,
                        button,
                        panel,
                        card,
                        ..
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
                    assert!(panel.left <= button.left, "{places:?}");
                    if place != OverlayPlace::Right {
                        assert!(panel.left <= band.left, "{places:?}");
                    }
                    assert!(panel.left + panel.width > button.left, "{places:?}");
                    let first = places.next_card(&[], None);
                    assert!((first.left - card.left).abs() < NOTHING, "{places:?}");
                    assert_eq!(
                        Place {
                            left: card.left,
                            ..first
                        },
                        card
                    );
                }
            }
        }
    }

    /// The corners of the first `count` cards opened on `places`, none of them moved.
    fn opened(places: &Places, count: usize) -> Vec<(f64, f64)> {
        let mut open = vec![];
        for _ in 0..count {
            open.push(places.next_card(&open, None));
        }
        open.iter().map(|card| (card.left, card.top)).collect()
    }

    #[tag(unit)]
    #[test]
    fn the_next_cards_open_at_the_right_then_at_the_left_of_the_panel() {
        let places = places(1920, 1080, 1.0);
        assert_eq!(places.next_card(&[], None), places.card);
        assert_eq!(
            opened(&places, 4),
            [(1296.0, 60.0), (1616.0, 60.0), (320.0, 60.0), (0.0, 60.0)]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_next_cards_open_on_the_only_side_that_the_panel_leaves_free() {
        for (place, columns) in [
            (OverlayPlace::Left, [672.0, 992.0, 1312.0]),
            (OverlayPlace::Right, [944.0, 624.0, 304.0]),
        ] {
            let places = places_at(place, 1920, 1080, 1.0);
            let mut expected = columns.map(|left| (left, 60.0)).to_vec();
            // then lower than the first one
            expected.push((columns[0], 92.0));
            assert_eq!(opened(&places, 4), expected, "{place:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn once_there_is_no_free_column_the_cards_step_towards_the_panel() {
        for (place, lefts) in [
            (OverlayPlace::Left, [672.0, 640.0, 608.0]),
            (OverlayPlace::Right, [48.0, 80.0, 112.0]),
        ] {
            // no room for a step down
            let places = places_at(place, 1024, 800, 1.0);
            let expected = lefts.map(|left| (left, 60.0));
            assert_eq!(opened(&places, 3), expected, "{place:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn once_there_is_no_free_column_the_cards_open_lower_then_further_left() {
        // one column: 10 pixels are missing at the left of the panel. And room for two steps down
        assert_eq!(
            opened(&places(1270, 852, 1.0), 6),
            [
                (966.0, 60.0),
                (966.0, 92.0),
                (966.0, 124.0),
                (934.0, 60.0),
                (934.0, 92.0),
                (934.0, 124.0),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_new_card_takes_the_place_left_by_a_closed_or_a_moved_one() {
        let places = places(1920, 1080, 1.0);
        let card = |left: f64, top: f64| place(left, top, 304.0, 728.0);
        let (first, second) = (card(1296.0, 60.0), card(1616.0, 60.0));
        assert_eq!(places.next_card(&[second], None), first);
        // moved over the second column: the third card goes to the left of the panel
        let moved = card(1500.0, 300.0);
        assert_eq!(places.next_card(&[moved], None), card(320.0, 60.0));
        // under the first card once it takes the height of its content
        let low = place(1296.0, 788.0, 304.0, 100.0);
        assert_eq!(places.next_card(&[low], None), first);
        assert_eq!(
            places.next_card(&[Place { top: 787.0, ..low }], None),
            second,
            "one pixel shared"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_card_that_only_touches_a_column_leaves_it_free() {
        let places = places(1920, 1080, 1.0);
        let first = places.card;
        for (left, next) in [
            (992.0, 1296.0),
            (993.0, 320.0),
            (1600.0, 1296.0),
            (1599.0, 320.0),
        ] {
            // over the second column too in the last two cases
            let open = [
                Place { left, ..first },
                Place {
                    left: 1616.0,
                    ..first
                },
            ];
            assert_eq!(places.next_card(&open, None).left, next, "{left}");
        }
        // moved to the top of the screen, right above the column or over its first pixel
        for (height, next) in [(60.0, 1296.0), (61.0, 1616.0)] {
            let open = [Place {
                top: 0.0,
                height,
                ..first
            }];
            assert_eq!(places.next_card(&open, None).left, next, "{height}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_card_never_opens_so_close_to_another_that_it_hides_its_head() {
        let places = places(1270, 852, 1.0);
        let card = |left: f64, top: f64| place(left, top, 304.0, 728.0);
        for (open, corner) in [
            (card(966.0, 91.0), (966.0, 124.0)),
            (card(966.0, 92.0), (966.0, 60.0)),
            (card(935.0, 60.0), (966.0, 92.0)),
            (card(934.0, 60.0), (966.0, 60.0)),
        ] {
            let next = places.next_card(&[open], None);
            assert_eq!((next.left, next.top), corner, "{open:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn ten_cards_open_inside_any_screen_and_never_one_exactly_over_another() {
        for (width, height, scale_factor) in [
            (3840, 2160, 1.0),
            (1920, 1080, 1.0),
            (1366, 768, 1.0),
            (800, 600, 1.0),
            (480, 400, 1.0),
            // widths whose computations are not exact
            (1366, 768, 1.5),
            (1280, 720, 1.75),
            (1080, 1920, 1.25),
            (1080, 1920, 1.75),
            (1200, 1600, 1.4),
            (800, 600, 1.3),
        ] {
            for place in OverlayPlace::ALL {
                let places = places_at(place, width, height, scale_factor);
                let mut open: Vec<Place> = vec![];
                for _ in 0..10 {
                    let next = places.next_card(&open, None);
                    assert!(next.left >= 0.0, "{next:?}");
                    assert!(next.top >= places.band.height, "{next:?}");
                    assert!(next.left + next.width <= places.screen_width + NOTHING);
                    assert!(next.top + next.height <= places.screen_height);
                    assert!(!open.contains(&next), "{next:?} on {places:?}");
                    open.push(next);
                }
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn without_any_place_left_a_card_opens_at_the_place_of_the_first_one() {
        // the first card is at 87.5: two steps to the left, none down
        let places = places(128, 200, 1.0);
        let corners = opened(&places, 4);
        assert!(!corners[1..3].contains(&corners[0]), "{corners:?}");
        assert_eq!(corners[3], corners[0]);
    }

    /// The corners of the lists opened on `places` beside the first cards, none of them moved, from
    /// no card to `count` cards.
    fn lists(places: &Places, count: usize) -> Vec<(f64, f64)> {
        let mut open = vec![];
        let mut lists = vec![];
        for _ in 0..=count {
            let list = places.copies(&open);
            assert_eq!(
                (list.width, list.height),
                (places.card.width, places.card.height)
            );
            lists.push((list.left, list.top));
            open.push(places.next_card(&open, None));
        }
        lists
    }

    #[tag(unit)]
    #[test]
    fn the_list_of_the_copies_takes_the_free_column_nearest_to_the_panel() {
        // the cards open at 1296, 1616, 320 then 0
        assert_eq!(
            lists(&places(1920, 1080, 1.0), 3),
            [(1296.0, 60.0), (320.0, 60.0), (320.0, 60.0), (0.0, 60.0)]
        );
        for (place, columns) in [
            (OverlayPlace::Left, [672.0, 992.0, 1312.0]),
            (OverlayPlace::Right, [944.0, 624.0, 304.0]),
        ] {
            let places = places_at(place, 1920, 1080, 1.0);
            assert_eq!(lists(&places, 2), columns.map(|left| (left, 60.0)));
        }
    }

    /// The left sides of the panel and of the list of the copies that make room for `loose` cards,
    /// beside the cards moved by the player and the pinned ones, each at its left side.
    fn room(places: &Places, moved: &[f64], pinned: &[f64], loose: usize) -> (f64, f64) {
        let cards = |lefts: &[f64]| -> Vec<Place> {
            let card = |left: &f64| Place {
                left: *left,
                ..places.card
            };
            lefts.iter().map(card).collect()
        };
        let moved = cards(moved);
        let (roomy, list) =
            places.with_room(&moved, &cards(pinned), &vec![places.card.width; loose]);
        (roomy.panel.left, list.left)
    }

    #[tag(unit)]
    #[test]
    fn the_panel_leaves_its_place_by_what_the_list_and_the_cards_need() {
        let wide = places(1920, 1080, 1.0);
        let between = places(2200, 1080, 1.0);
        let narrow = places(1536, 864, 1.0);
        let at_right = places_at(OverlayPlace::Right, 1920, 1080, 1.0);
        let narrow_right = places_at(OverlayPlace::Right, 1280, 800, 1.0);
        for (places, moved, pinned, loose, expected) in [
            // there is room, or the pinned card goes beside the list
            (&wide, &[][..], &[][..], 0, (640.0, 1296.0)),
            (&wide, &[], &[1296.0], 0, (640.0, 1296.0)),
            (&wide, &[], &[1616.0], 0, (640.0, 1296.0)),
            // three windows, then four
            (&wide, &[], &[1296.0], 1, (320.0, 976.0)),
            (&wide, &[], &[1296.0, 1616.0], 1, (0.0, 656.0)),
            // the pinned card, which stays, is across two columns
            (&between, &[], &[1756.0], 1, (280.0, 936.0)),
            // the panel would cover a pinned card
            (&wide, &[], &[320.0, 1296.0], 1, (640.0, 1296.0)),
            // not even the left side of the screen makes room for the three
            (&narrow, &[], &[1104.0], 1, (256.0, 912.0)),
            // a card moved by the player takes a column at the right: the list goes to the left, the
            // panel to the right if needed, or nothing moves when no side can have room
            (&wide, &[1600.0], &[], 1, (640.0, 320.0)),
            (&narrow, &[1232.0], &[], 1, (640.0, 320.0)),
            (&narrow, &[200.0, 1232.0], &[], 1, (448.0, 1104.0)),
            // the list is at the left already: the panel goes to the right
            (&at_right, &[], &[944.0], 1, (1264.0, 944.0)),
            (&at_right, &[], &[944.0, 624.0], 1, (1280.0, 960.0)),
            // the shorter way is to the right
            (&narrow_right, &[], &[], 1, (640.0, 320.0)),
        ] {
            let is = room(places, moved, pinned, loose);
            assert_eq!(is, expected, "{moved:?}, {pinned:?}, {loose}");
        }
    }

    /// The panel has made room for the list and the pinned card only.
    #[tag(unit)]
    #[test]
    fn once_the_panel_has_moved_a_card_without_a_column_opens_over_the_list() {
        for (place, panel, list, pinned) in [
            (OverlayPlace::Centre, 0.0, 656.0, 976.0),
            (OverlayPlace::Right, 640.0, 320.0, 0.0),
        ] {
            let places = places_at(place, 1280, 1000, 1.0);
            let pinned = Place {
                left: pinned,
                ..places.card
            };
            let (roomy, beside) = places.with_room(&[], &[pinned], &[places.card.width]);
            assert_eq!((roomy.panel.left, beside.left), (panel, list));
            let card = roomy.next_card(&[beside, pinned], Some(beside));
            assert_eq!((card.left, card.top), (list, 92.0), "{place:?}");
        }
    }

    /// The last column ends exactly at the side of the screen: no rounding may lose it.
    #[tag(unit)]
    #[test]
    fn the_panel_makes_room_at_any_scale() {
        for scale_factor in [1.1, 1.25, 1.3, 1.5, 1.6, 1.7, 1.75, 1.9] {
            for width in 2500..2600 {
                let places = places(width, 1600, scale_factor);
                let (roomy, list) = places.with_room(&[], &[], &[places.card.width]);
                let card = roomy.next_card(&[list], Some(list));
                assert_eq!(card.left, list.left + 320.0, "{width} at {scale_factor}");
                let lefts = 0.0..=places.panel.left;
                assert!(lefts.contains(&roomy.panel.left), "{roomy:?}");
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_pair_is_two_cards_wide_on_a_screen_that_holds_the_panel_beside_it() {
        for (width, height, scale_factor, pair) in [
            (3840, 2160, 1.5, 618.0),
            (1920, 1080, 1.0, 618.0),
            (1920, 1080, 1.5, 618.0),
            // 640 of the panel, 16 between the two, 618 of the pair
            (1274, 800, 1.0, 618.0),
            (1273, 800, 1.0, 304.0),
            (1920, 1080, 2.0, 304.0),
            // as narrow as any card
            (480, 800, 1.0, 152.0),
        ] {
            for place in OverlayPlace::ALL {
                let places = places_at(place, width, height, scale_factor);
                assert_eq!(places.pair_width(), pair, "{width} at {scale_factor}");
            }
        }
    }

    /// The left side of the panel and the place of a pair opened on `places`, while the cards at
    /// `moved`, moved by the player, and those at `pinned` stay. Each one is given by its left side
    /// and its width.
    fn beside_pair(places: &Places, moved: &[(f64, f64)], pinned: &[(f64, f64)]) -> (f64, Place) {
        let stay = |cards: &[(f64, f64)]| -> Vec<Place> {
            let card = |(left, width): &(f64, f64)| Place {
                left: *left,
                width: *width,
                ..places.card
            };
            cards.iter().map(card).collect()
        };
        let (moved, pinned) = (stay(moved), stay(pinned));
        let width = places.pair_width();
        let roomy = places.with_pairs(&moved, &pinned, &[width]);
        let pair = roomy.next_place(width, &[moved, pinned].concat(), None);
        (roomy.panel.left, pair)
    }

    #[tag(unit)]
    #[test]
    fn a_pair_opens_against_the_panel_which_leaves_it_its_room() {
        use OverlayPlace::{Centre, Left, Right};
        for (place, width, height, scale_factor, panel, pair) in [
            (Centre, 1920, 1080, 1.0, 640.0, 1296.0),
            (Left, 1920, 1080, 1.0, 16.0, 672.0),
            (Right, 1920, 1080, 1.0, 1264.0, 630.0),
            // the panel goes the shorter way, to the left if both are as long
            (Centre, 1920, 1080, 1.25, 262.0, 918.0),
            (Left, 1920, 1080, 1.25, 16.0, 672.0),
            (Right, 1920, 1080, 1.25, 880.0, 246.0),
            (Centre, 1920, 1080, 1.5, 6.0, 662.0),
            (Left, 1920, 1080, 1.5, 6.0, 662.0),
            (Right, 1920, 1080, 1.5, 634.0, 0.0),
            (Centre, 2560, 1440, 1.0, 960.0, 1616.0),
            (Left, 2560, 1440, 1.0, 16.0, 672.0),
            (Right, 2560, 1440, 1.0, 1904.0, 1270.0),
            (Centre, 3840, 2160, 1.5, 960.0, 1616.0),
            (Left, 3840, 2160, 1.5, 16.0, 672.0),
            (Right, 3840, 2160, 1.5, 1904.0, 1270.0),
            // the narrowest screen that holds both
            (Centre, 1274, 800, 1.0, 0.0, 656.0),
            (Left, 1274, 800, 1.0, 0.0, 656.0),
            (Right, 1274, 800, 1.0, 634.0, 0.0),
            // one card wide, it takes the place of a card and the panel stays
            (Centre, 1273, 800, 1.0, 313.0, 969.0),
            (Left, 1273, 800, 1.0, 16.0, 672.0),
            (Right, 1273, 800, 1.0, 617.0, 297.0),
        ] {
            let places = places_at(place, width, height, scale_factor);
            let (panel_is, pair_is) = beside_pair(&places, &[], &[]);
            let expected = Place {
                left: pair,
                width: places.pair_width(),
                ..places.card
            };
            assert_eq!(
                (panel_is, pair_is),
                (panel, expected),
                "{place:?}, {width} at {scale_factor}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_pair_has_its_room_beside_the_cards_and_the_pairs_that_stay() {
        let card = |left| (left, 304.0);
        let pair = |left| (left, 618.0);
        let wide = places(1920, 1080, 1.0);
        let at_left = places_at(OverlayPlace::Left, 1920, 1080, 1.0);
        let at_right = places_at(OverlayPlace::Right, 1920, 1080, 1.0);
        let narrow = places(1536, 864, 1.0);
        for (places, moved, pinned, panel, corner) in [
            // on the other side of the panel
            (&wide, &[][..], &[card(1296.0)][..], 640.0, (6.0, 60.0)),
            (&wide, &[], &[pair(1296.0)], 640.0, (6.0, 60.0)),
            (&wide, &[pair(1300.0)], &[], 640.0, (6.0, 60.0)),
            // or on the same side, past what stays there, once the panel has moved
            (&at_left, &[], &[card(672.0)], 16.0, (992.0, 60.0)),
            (&at_left, &[], &[pair(672.0)], 6.0, (1302.0, 60.0)),
            (&at_right, &[], &[pair(630.0)], 1274.0, (0.0, 60.0)),
            // no room for both: lower than what stays, never over the panel
            (&narrow, &[], &[pair(918.0)], 262.0, (918.0, 92.0)),
            (&narrow, &[], &[card(1104.0)], 262.0, (918.0, 60.0)),
            (&narrow, &[card(1000.0)], &[], 634.0, (0.0, 60.0)),
            (
                &wide,
                &[],
                &[pair(1296.0), pair(6.0)],
                640.0,
                (1296.0, 92.0),
            ),
            // the panel would cover a pinned card
            (
                &wide,
                &[],
                &[card(1296.0), card(320.0)],
                640.0,
                (1296.0, 92.0),
            ),
        ] {
            let (panel_is, pair) = beside_pair(places, moved, pinned);
            assert_eq!(
                (panel_is, (pair.left, pair.top)),
                (panel, corner),
                "{moved:?}, {pinned:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_pinned_pair_keeps_the_panel_away_and_a_card_has_its_room_too() {
        let narrow = places(1536, 864, 1.0);
        let at_left = places_at(OverlayPlace::Left, 1610, 900, 1.0);
        let pinned = |left| Place {
            left,
            width: 618.0,
            ..narrow.card
        };
        let one = [304.0];
        for (places, moved, pinned, loose, panel) in [
            (&narrow, &[][..], &[pinned(918.0)][..], &[][..], 262.0),
            // no room for the card, but the pair is still there
            (&narrow, &[], &[pinned(918.0)], &one, 262.0),
            (&at_left, &[], &[pinned(672.0)], &one, 10.0),
            // moved by the player, it keeps the panel away too, as long as the panel has a place
            (&narrow, &[pinned(918.0)], &[], &one, 262.0),
            (&narrow, &[pinned(898.0)], &[], &[], 256.0),
            (&narrow, &[pinned(600.0)], &[], &[], 448.0),
            // one that has no such place does not count for the others
            (&narrow, &[pinned(600.0)], &[pinned(918.0)], &[], 262.0),
        ] {
            let roomy = places.with_pairs(moved, pinned, loose);
            assert_eq!(roomy.panel.left, panel, "{moved:?}, {pinned:?}, {loose:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_list_of_the_copies_and_a_pair_share_a_side_of_the_panel() {
        let pair = 618.0;
        for (width, height, panel, list, corner) in [
            (2560, 1440, 960.0, 1616.0, (1936.0, 60.0)),
            (1920, 1080, 320.0, 976.0, (1296.0, 60.0)),
            (1600, 1080, 0.0, 656.0, (976.0, 60.0)),
            // the pair covers a part of the list, not the panel
            (1536, 864, 256.0, 912.0, (912.0, 92.0)),
            (1274, 864, 0.0, 656.0, (656.0, 92.0)),
        ] {
            let places = places(width, height, 1.0);
            let (roomy, beside) = places.with_room(&[], &[], &[pair]);
            assert_eq!((roomy.panel.left, beside.left), (panel, list), "{width}");
            let next = roomy.next_place(pair, &[beside], Some(beside));
            assert_eq!((next.left, next.top), corner, "{width}");
        }
        // pinned under the list, it goes beside it
        let places = places(1920, 1080, 1.0);
        let pinned = Place {
            width: pair,
            ..places.card
        };
        let (roomy, beside) = places.with_room(&[], &[pinned], &[]);
        assert_eq!((roomy.panel.left, beside.left), (320.0, 976.0));
    }

    /// Up to four windows, each one pinned as soon as it is open.
    #[tag(unit)]
    #[test]
    fn a_pair_never_covers_the_panel_nor_the_band_nor_leaves_the_screen() {
        for (width, height) in [
            (3840, 2160),
            (3440, 1440),
            (2560, 1440),
            (2560, 1080),
            (1920, 1200),
            (1920, 1080),
            (1680, 1050),
            (1366, 768),
            (1274, 700),
            (1273, 700),
            (1080, 1920),
            (800, 600),
        ] {
            for scale_factor in [1.0, 1.1, 1.25, 1.3, 1.5, 1.75, 2.0] {
                for place in OverlayPlace::ALL {
                    let home = places_at(place, width, height, scale_factor);
                    for kinds in 0..16 {
                        opened_and_pinned(&home, kinds);
                    }
                }
            }
        }
    }

    /// Opens then pins four windows on `home`: the bit of each rank in `kinds` says whether it is a pair.
    fn opened_and_pinned(home: &Places, kinds: u32) {
        let mut open: Vec<Place> = vec![];
        for rank in 0..4 {
            let is_pair = kinds >> rank & 1 == 1;
            let width = if is_pair {
                home.pair_width()
            } else {
                home.card.width
            };
            let places = home.with_pairs(&[], &open, &[width]);
            let next = places.next_place(width, &open, None);
            open.push(next);
            let said = format!("{open:?} on {places:?}");
            assert_eq!(next.width, width, "{said}");
            assert!(next.left >= -NOTHING, "{said}");
            assert!(
                next.left + next.width <= home.screen_width + NOTHING,
                "{said}"
            );
            assert!(
                next.top + next.height <= home.screen_height + NOTHING,
                "{said}"
            );
            let panel = places.panel;
            assert!(panel.left >= -NOTHING, "{said}");
            assert!(
                panel.left + panel.width <= home.screen_width + NOTHING,
                "{said}"
            );
            for pair in open.iter().filter(|card| card.width > home.card.width) {
                assert!(!overlap(*pair, panel), "{said}");
                assert!(!overlap(*pair, places.band), "{said}");
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn without_a_free_column_the_list_of_the_copies_covers_the_first_card_not_the_panel() {
        for (place, left) in [(OverlayPlace::Left, 672.0), (OverlayPlace::Right, 48.0)] {
            let places = places_at(place, 1024, 800, 1.0);
            assert_eq!(lists(&places, 3), [(left, 60.0); 4], "{place:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_list_of_the_copies_never_covers_the_panel_nor_the_band_nor_leaves_the_screen() {
        for (width, height, scale_factor) in [
            (3840, 2160, 1.5),
            (1920, 1080, 1.0),
            (1366, 768, 1.5),
            (1280, 720, 1.75),
            (1080, 1920, 1.25),
            (800, 600, 1.3),
            (320, 200, 2.0),
        ] {
            for place in OverlayPlace::ALL {
                let places = places_at(place, width, height, scale_factor);
                let mut open = vec![];
                for _ in 0..6 {
                    let list = places.copies(&open);
                    assert!(!overlap(list, places.panel), "{list:?} on {places:?}");
                    assert!(!overlap(list, places.band), "{list:?} on {places:?}");
                    assert!(list.left >= -NOTHING, "{list:?}");
                    assert!(list.left + list.width <= places.screen_width + NOTHING);
                    assert!(list.top + list.height <= places.screen_height + NOTHING);
                    open.push(places.next_card(&open, None));
                }
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_moved_card_stays_inside_the_screen() {
        let places = places(1920, 1080, 1.0);
        let from = place(1296.0, 60.0, 304.0, 500.0);
        for (by, corner) in [
            ((0, 0), (1296.0, 60.0)),
            ((-100, 40), (1196.0, 100.0)),
            ((320, 520), (1616.0, 580.0)),
            ((321, 521), (1616.0, 580.0)),
            ((-1296, -60), (0.0, 0.0)),
            ((-1297, -61), (0.0, 0.0)),
            ((i32::MAX, i32::MIN), (1616.0, 0.0)),
        ] {
            let expected = place(corner.0, corner.1, 304.0, 500.0);
            assert_eq!(places.moved(from, by.0, by.1), expected, "{by:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_card_takes_the_height_of_its_content_and_goes_up_to_stay_inside_the_screen() {
        let places = places(1920, 1080, 1.0);
        for (top, height, expected) in [
            (60.0, 300.0, (60.0, 300.0)),
            // whole under its top, then just high enough, then as high as the room under the band
            (60.0, 1020.0, (60.0, 1020.0)),
            (60.0, 1021.0, (59.0, 1021.0)),
            (60.0, 1054.0, (26.0, 1054.0)),
            (60.0, 1055.0, (26.0, 1054.0)),
            // put over the band by the player: it stays there while it can
            (0.0, 1054.0, (0.0, 1054.0)),
            (0.0, 1055.0, (0.0, 1054.0)),
            (780.0, 300.0, (780.0, 300.0)),
            (781.0, 300.0, (780.0, 300.0)),
            (900.0, 5000.0, (26.0, 1054.0)),
        ] {
            let resized = places.resized(place(8.0, top, 304.0, 50.0), height);
            assert_eq!(resized, place(8.0, expected.0, 304.0, expected.1), "{top}");
        }
    }
}
