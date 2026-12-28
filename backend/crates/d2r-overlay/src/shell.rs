//! The overlay on its windows: each event goes to the logic ([`Overlay`]), then the commands it
//! gives are applied to the windows ([`OverlayWindows`]). What Windows refuses is logged and the
//! overlay goes on, except without its band.

use std::collections::VecDeque;
use std::ops::ControlFlow;

use d2r_app::settings::overlay_place::OverlayPlace;
use d2r_app::settings::overlay_shortcut::OverlayShortcut;

use crate::overlay::{CardId, Command, Event, Overlay, StopCause, Window};
use crate::page_message::PageMessage;
use crate::page_order;
use crate::placement::{Place, Places};

/// Why a window could not be created or changed (English text for the logs).
pub type Failure = Box<dyn std::error::Error>;

/// The windows of the overlay. The panel starts hidden, on the search; there is neither a band, nor
/// a list of copies, nor a card at first.
pub(crate) trait OverlayWindows {
    /// Moves the band, its button and the panel to the screen of the game before the band or the
    /// panel is shown.
    /// Gives their new places, none when they stay where they are. From then on, the cards are
    /// moved and resized on this screen.
    fn follow_game(&mut self) -> Option<Places>;

    /// Creates the band and its button, which are shown from then on, without giving them the
    /// keyboard.
    fn show_band(&mut self) -> Result<(), Failure>;

    /// Shows the panel and gives it the keyboard. False when Windows refuses the keyboard: the
    /// panel is shown all the same.
    fn show_panel(&mut self) -> Result<bool, Failure>;

    /// Hides the panel: Windows gives the keyboard back to the game.
    fn hide_panel(&mut self);

    /// Moves the panel alone to this place from the left side and the top of the screen, in logical
    /// pixels, without giving it the keyboard. The places that [`OverlayWindows::follow_game`] and
    /// [`OverlayWindows::take_place`] give do not count this move.
    fn move_panel(&mut self, left: f64, top: f64);

    /// Loads `address` in the panel.
    fn load_in_panel(&mut self, address: &str) -> Result<(), Failure>;

    /// Creates the window of `card` at `place`, on the page `address`, without giving it the
    /// keyboard.
    fn show_card(&mut self, card: CardId, address: &str, place: Place) -> Result<(), Failure>;

    /// Loads `address` in the window of `card`.
    fn load_in_card(&mut self, card: CardId, address: &str) -> Result<(), Failure>;

    /// Puts `card` above the other windows, without giving it the keyboard.
    fn raise_card(&mut self, card: CardId);

    /// Moves `card` to this place from the left side and the top of the screen, in logical
    /// pixels.
    fn move_card(&mut self, card: CardId, left: f64, top: f64);

    /// Leaves the clicks on `card` to the window under it if `frozen`, or gives them to its page,
    /// with the keyboard.
    fn freeze_card(&mut self, card: CardId, frozen: bool);

    /// Removes `card`, if its window exists.
    fn close_card(&mut self, card: CardId);

    /// Creates the window of the list of the copies at `place`, on the page `address`, without
    /// giving it the keyboard.
    fn show_copies(&mut self, address: &str, place: Place) -> Result<(), Failure>;

    /// Loads `address` in the list of the copies.
    fn load_in_copies(&mut self, address: &str) -> Result<(), Failure>;

    /// Puts the list of the copies above the other windows, without giving it the keyboard.
    fn raise_copies(&mut self);

    /// Moves the list of the copies to this place from the left side and the top of the screen,
    /// in logical pixels.
    fn move_copies(&mut self, left: f64, top: f64);

    /// Removes the list of the copies, if its window exists.
    fn close_copies(&mut self);

    /// Gives the list of the copies this height, in logical pixels.
    fn resize_copies(&mut self, height: f64);

    /// Gives the panel this height, in logical pixels.
    fn resize_panel(&mut self, height: f64);

    /// Gives `card` this height, in logical pixels, and the width of a card.
    fn resize_card(&mut self, card: CardId, height: f64);

    /// Gives `card`, a pair, this height, in logical pixels, and the width of a pair.
    fn resize_pair(&mut self, card: CardId, height: f64);

    /// Listens to the shortcut `wanted`, or keeps the former one if the system refuses it.
    /// Whether what [`OverlayWindows::tell_shortcut`] says has changed.
    fn take_shortcut(&mut self, wanted: OverlayShortcut) -> bool;

    /// Puts the band, its button and the panel at `place` of the top edge of their screen. Gives
    /// their new places, none when they are there already.
    fn take_place(&mut self, place: OverlayPlace) -> Option<Places>;

    /// Tells the page of the panel the shortcut listened to and the one refused.
    fn tell_shortcut(&mut self) -> Result<(), Failure>;

    /// Gives `order`, in JSON, to the page of `window`, if this window exists.
    fn tell(&mut self, window: Window, order: &str) -> Result<(), Failure>;

    /// Asks the backend for the settings at once.
    fn read_settings(&mut self);
}

/// The overlay, started on its windows.
pub(crate) struct Shell {
    overlay: Overlay,
}

impl Shell {
    /// The overlay of the backend whose interface is at `interface_url`, its panel just created
    /// at `places`.
    pub(crate) fn start(interface_url: &str, places: &Places) -> Shell {
        tracing::info!("Overlay started on {interface_url}");
        Shell {
            overlay: Overlay::new(interface_url, places),
        }
    }

    /// Does what `event` asks to `windows`. Breaks once the overlay must stop, with the
    /// reason.
    pub(crate) fn handle(
        &mut self,
        event: Event,
        windows: &mut impl OverlayWindows,
    ) -> ControlFlow<StopCause> {
        let quit = event == Event::Page(Window::Panel, PageMessage::Quit);
        let mut commands = VecDeque::from(self.overlay.handle(event));
        while let Some(command) = commands.pop_front() {
            match command {
                Command::ShowPanel => {
                    self.follow_game(windows);
                    let shown = windows.show_panel();
                    if done("show the panel", shown) == Some(false) {
                        tracing::warn!("Windows refused the keyboard to the panel of the overlay");
                    }
                }
                Command::HidePanel => windows.hide_panel(),
                Command::MovePanel(left, top) => windows.move_panel(left, top),
                Command::NavigatePanel(address) => {
                    let loaded = windows.load_in_panel(&address);
                    done("change the view of the panel", loaded);
                }
                Command::ShowCard {
                    card,
                    address,
                    place,
                } => {
                    let shown = windows.show_card(card, &address, place);
                    if done("show a card", shown).is_none() {
                        self.end_failed(card, &mut commands, windows);
                    }
                }
                Command::NavigateCard(card, address) => {
                    let loaded = windows.load_in_card(card, &address);
                    if done("change a card", loaded).is_none() {
                        self.end_failed(card, &mut commands, windows);
                    }
                }
                Command::RaiseCard(card) => windows.raise_card(card),
                Command::MoveCard(card, left, top) => windows.move_card(card, left, top),
                Command::FreezeCard(card) => windows.freeze_card(card, true),
                Command::UnfreezeCard(card) => windows.freeze_card(card, false),
                Command::CloseCard(card) => windows.close_card(card),
                Command::ShowCopies { address, place } => {
                    let shown = windows.show_copies(&address, place);
                    commands.extend(self.end_copies_unless("show the list of the copies", shown));
                }
                Command::NavigateCopies(address) => {
                    let loaded = windows.load_in_copies(&address);
                    commands
                        .extend(self.end_copies_unless("change the list of the copies", loaded));
                }
                Command::RaiseCopies => windows.raise_copies(),
                Command::MoveCopies(left, top) => windows.move_copies(left, top),
                Command::CloseCopies => windows.close_copies(),
                Command::ResizeCopies(height) => windows.resize_copies(height),
                Command::ResizePanel(height) => windows.resize_panel(height),
                Command::ResizeCard(card, height) => windows.resize_card(card, height),
                Command::ResizePair(card, height) => windows.resize_pair(card, height),
                Command::TakeShortcut(wanted) => {
                    if windows.take_shortcut(wanted) {
                        tell_shortcut(windows);
                    }
                }
                Command::TakePlace(place) => {
                    if let Some(places) = windows.take_place(place) {
                        self.overlay.fit(&places);
                        commands.extend(self.overlay.arrange(None));
                    }
                }
                Command::ShowBand => {
                    self.follow_game(windows);
                    if done("show the band", windows.show_band()).is_none() {
                        return ControlFlow::Break(self.overlay.band_failed());
                    }
                    tracing::info!("Overlay shown");
                }
                Command::TellShortcut => tell_shortcut(windows),
                Command::TellCardClosed(key) => {
                    tell_card_closed(&page_order::card_closed(&key), windows);
                }
                Command::TellPairClosed(pair) => {
                    tell_card_closed(&page_order::pair_closed(&pair), windows);
                }
                Command::TellCopiesClosed(key) => tell_copies_closed(&key, windows),
                Command::TellCopyKey(key) => {
                    let told = windows.tell(Window::Copies, &page_order::copy_key(key));
                    done("tell a key to the list of the copies", told);
                }
                Command::TellPanel(window, open) => {
                    let told = windows.tell(window, &page_order::panel(open));
                    done("tell the state of the panel to a page", told);
                }
                Command::TellOpacity(window, percent) => {
                    let told = windows.tell(window, &page_order::opacity(percent));
                    done("tell the opacity to a page", told);
                }
                Command::ReadSettings => windows.read_settings(),
                Command::Stop(cause) => {
                    if quit {
                        tracing::info!("Order of the panel page received: quit");
                    }
                    return ControlFlow::Break(cause);
                }
            }
        }
        ControlFlow::Continue(())
    }

    /// Brings the windows to the screen of the game: gives the panel and the open cards their size
    /// there, and moves the cards.
    fn follow_game(&mut self, windows: &mut impl OverlayWindows) {
        let Some(places) = windows.follow_game() else {
            return;
        };
        if let Some(height) = self.overlay.fit(&places) {
            windows.resize_panel(height);
        }
        for (card, place) in self.overlay.bring_cards() {
            windows.move_card(card, place.left, place.top);
            // after the move: a logical size follows the scale of the screen of its window
            if places.is_wide(place.width) {
                windows.resize_pair(card, place.height);
            } else {
                windows.resize_card(card, place.height);
            }
        }
        if let Some((left, top)) = self.overlay.panel_away() {
            windows.move_panel(left, top);
        }
    }

    /// Closes and forgets `card`, whose window failed, so that its row can be chosen again. The page
    /// of the panel is told first. The panel, moved for a pair, comes back after the `commands` that
    /// still wait: one of them may move it for this pair.
    fn end_failed(
        &mut self,
        card: CardId,
        commands: &mut VecDeque<Command>,
        windows: &mut impl OverlayWindows,
    ) {
        windows.close_card(card);
        let told = self.overlay.forget(card);
        told.into_iter().for_each(|told| commands.push_front(told));
        commands.extend(self.overlay.leave_room_of_closed());
    }

    /// The commands that close the list of the copies when `result` is a failure, so that it can be
    /// opened again. None after a success.
    fn end_copies_unless(&mut self, action: &str, result: Result<(), Failure>) -> Vec<Command> {
        match done(action, result) {
            Some(()) => vec![],
            None => self.overlay.close_copies_alone(),
        }
    }
}

/// Tells the page of the panel the shortcut of the overlay.
fn tell_shortcut(windows: &mut impl OverlayWindows) {
    done("tell the shortcut to the settings", windows.tell_shortcut());
}

/// Gives the page of the panel `order`, which says that a row or a pair has no card any more.
fn tell_card_closed(order: &str, windows: &mut impl OverlayWindows) {
    let told = windows.tell(Window::Panel, order);
    done("tell a closed card to the panel", told);
}

/// Tells the page of the panel that the list of the copies no longer shows the row `key`.
fn tell_copies_closed(key: &str, windows: &mut impl OverlayWindows) {
    let told = windows.tell(Window::Panel, &page_order::copies_closed(key));
    done("tell a closed list of the copies to the panel", told);
}

/// What `result` gives; its failure is logged, `action` naming what was asked.
fn done<T>(action: &str, result: Result<T, Failure>) -> Option<T> {
    result
        .inspect_err(|error| tracing::error!("Cannot {action} of the overlay: {error}"))
        .ok()
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;
    use std::ops::ControlFlow;

    use d2r_app::settings::overlay_place::OverlayPlace;
    use d2r_app::settings::overlay_shortcut::OverlayShortcut;
    use d2r_app::testing::log_capture::{Logged, captured};
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{Failure, OverlayWindows, Shell};
    use crate::overlay::{CardId, Event, StopCause, TrayOrder, Window};
    use crate::page_message::{CopyKey, PageMessage};
    use crate::placement::{Place, Places, Screen};
    use crate::view::CardItem;

    const INTERFACE: &str = "http://127.0.0.1:8080/";

    /// Windows that note what they are asked. Windows (the system) refuses them the keyboard
    /// if `keyboard_refused`, and every change that can fail if `broken`.
    #[derive(Default)]
    struct FakeWindows {
        keyboard_refused: bool,
        broken: bool,
        /// What fails alone.
        refused: &'static str,
        /// Where the windows go before the opening of the panel.
        moved: Option<Places>,
        /// Where a new place puts the windows.
        placed: Option<Places>,
        /// Whether a shortcut taken changes what the page knows.
        shortcut_changed: bool,
        asked: Vec<String>,
    }

    impl FakeWindows {
        fn note<T>(&mut self, asked: String, done: T) -> Result<T, Failure> {
            let refused = self.broken || asked == self.refused;
            self.asked.push(asked);
            if refused {
                Err("broken".into())
            } else {
                Ok(done)
            }
        }
    }

    impl OverlayWindows for FakeWindows {
        fn follow_game(&mut self) -> Option<Places> {
            self.moved
        }

        fn show_band(&mut self) -> Result<(), Failure> {
            self.note("show the band".to_owned(), ())
        }

        fn show_panel(&mut self) -> Result<bool, Failure> {
            let given = !self.keyboard_refused;
            self.note("show the panel".to_owned(), given)
        }

        fn hide_panel(&mut self) {
            self.asked.push("hide the panel".to_owned());
        }

        fn move_panel(&mut self, left: f64, top: f64) {
            self.asked.push(format!("move the panel to {left}, {top}"));
        }

        fn load_in_panel(&mut self, address: &str) -> Result<(), Failure> {
            self.note(format!("panel: {address}"), ())
        }

        fn show_card(&mut self, card: CardId, address: &str, place: Place) -> Result<(), Failure> {
            let Place { left, top, .. } = place;
            self.note(format!("{card:?} at {left}, {top}: {address}"), ())
        }

        fn load_in_card(&mut self, card: CardId, address: &str) -> Result<(), Failure> {
            self.note(format!("{card:?}: {address}"), ())
        }

        fn raise_card(&mut self, card: CardId) {
            self.asked.push(format!("raise {card:?}"));
        }

        fn move_card(&mut self, card: CardId, left: f64, top: f64) {
            self.asked.push(format!("move {card:?} to {left}, {top}"));
        }

        fn freeze_card(&mut self, card: CardId, frozen: bool) {
            self.asked.push(format!("{card:?} frozen: {frozen}"));
        }

        fn close_card(&mut self, card: CardId) {
            self.asked.push(format!("close {card:?}"));
        }

        fn show_copies(&mut self, address: &str, place: Place) -> Result<(), Failure> {
            let Place { left, top, .. } = place;
            self.note(format!("copies at {left}, {top}: {address}"), ())
        }

        fn load_in_copies(&mut self, address: &str) -> Result<(), Failure> {
            self.note(format!("copies: {address}"), ())
        }

        fn raise_copies(&mut self) {
            self.asked.push("raise the copies".to_owned());
        }

        fn move_copies(&mut self, left: f64, top: f64) {
            self.asked.push(format!("move the copies to {left}, {top}"));
        }

        fn close_copies(&mut self) {
            self.asked.push("close the copies".to_owned());
        }

        fn resize_copies(&mut self, height: f64) {
            self.asked.push(format!("copies height: {height}"));
        }

        fn resize_panel(&mut self, height: f64) {
            self.asked.push(format!("panel height: {height}"));
        }

        fn resize_card(&mut self, card: CardId, height: f64) {
            self.asked.push(format!("{card:?} height: {height}"));
        }

        fn resize_pair(&mut self, card: CardId, height: f64) {
            self.asked
                .push(format!("{card:?} height of a pair: {height}"));
        }

        fn take_shortcut(&mut self, wanted: OverlayShortcut) -> bool {
            self.asked.push(format!("take {wanted}"));
            self.shortcut_changed
        }

        fn take_place(&mut self, place: OverlayPlace) -> Option<Places> {
            self.asked.push(format!("take the place {}", place.key()));
            self.placed
        }

        fn tell_shortcut(&mut self) -> Result<(), Failure> {
            self.note("tell the shortcut".to_owned(), ())
        }

        fn tell(&mut self, window: Window, order: &str) -> Result<(), Failure> {
            self.note(format!("tell {window:?}: {order}"), ())
        }

        fn read_settings(&mut self) {
            self.asked.push("read the settings".to_owned());
        }
    }

    /// The places on a screen 1920 wide and this high.
    fn places(height: u32, place: OverlayPlace) -> Places {
        let screen = Screen {
            width: 1920,
            height,
            scale_factor: 1.0,
        };
        Places::on(screen, place)
    }

    /// A shell that does not know its place yet.
    fn unplaced() -> Shell {
        let places = places(1080, OverlayPlace::Centre);
        Shell::start(INTERFACE, &places)
    }

    /// A shell whose band is shown, at the centre.
    fn started() -> Shell {
        let mut shell = unplaced();
        let placed = shell.handle(
            Event::PlaceChosen(OverlayPlace::Centre),
            &mut FakeWindows::default(),
        );
        assert!(placed.is_continue());
        shell
    }

    /// What `events` ask to `windows`, and what is logged once the band is shown; no event stops
    /// the overlay.
    fn after(windows: FakeWindows, events: &[Event]) -> (Vec<String>, Vec<Logged>) {
        followed(started(), windows, events)
    }

    /// What `events` ask to `windows` through `shell`, and what is logged; none stops the overlay.
    fn followed(
        mut shell: Shell,
        mut windows: FakeWindows,
        events: &[Event],
    ) -> (Vec<String>, Vec<Logged>) {
        let ((), logs) = captured(|| {
            for event in events {
                assert_eq!(
                    shell.handle(event.clone(), &mut windows),
                    ControlFlow::Continue(())
                );
            }
        });
        (windows.asked, logs)
    }

    const CARD: Window = Window::Card(CardId(0));

    /// The band told that the panel opens.
    const TOLD_OPEN: &str = r#"tell Band: {"open":true,"type":"panel"}"#;

    fn open_card(key: &str) -> Event {
        Event::Page(
            Window::Panel,
            PageMessage::OpenCard(CardItem {
                key: key.to_owned(),
                copy: None,
                with: None,
            }),
        )
    }

    fn open_copies(key: &str) -> Event {
        Event::Page(Window::Panel, PageMessage::OpenCopies(key.to_owned()))
    }

    fn from_card(message: PageMessage) -> Event {
        Event::Page(CARD, message)
    }

    fn height(window: Window, height: u32) -> Event {
        Event::Page(
            window,
            PageMessage::ContentHeight(NonZeroU32::new(height).unwrap()),
        )
    }

    #[tag(unit)]
    #[test]
    fn the_start_is_logged() {
        let (_, logs) = captured(unplaced);
        assert_eq!(
            logs,
            [(
                Level::INFO,
                "Overlay started on http://127.0.0.1:8080/".to_owned()
            )]
        );
    }

    /// The game may have come, or changed screen, since the start.
    #[tag(unit)]
    #[test]
    fn the_band_is_shown_at_the_first_place_on_the_screen_of_the_game() {
        let left = OverlayPlace::Left;
        let events = [height(Window::Panel, 500), Event::PlaceChosen(left)];
        for (moved, resized) in [
            (None, &[][..]),
            (Some(places(400, left)), &["panel height: 374"]),
        ] {
            let windows = FakeWindows {
                moved,
                ..FakeWindows::default()
            };
            let (asked, logs) = followed(unplaced(), windows, &events);
            let first = ["panel height: 500", "take the place left"];
            assert_eq!(asked, [&first, resized, &["show the band"]].concat());
            assert_eq!(logs, [(Level::INFO, "Overlay shown".to_owned())]);
        }
    }

    #[tag(unit)]
    #[test]
    fn a_band_that_cannot_be_shown_is_logged_and_stops_the_overlay() {
        let mut windows = FakeWindows {
            broken: true,
            ..FakeWindows::default()
        };
        let mut shell = unplaced();
        let chosen = Event::PlaceChosen(OverlayPlace::Centre);
        let (flow, logs) = captured(|| shell.handle(chosen, &mut windows));
        assert_eq!(flow, ControlFlow::Break(StopCause::BandFailed));
        let failure = "Cannot show the band of the overlay: broken";
        assert_eq!(logs, [(Level::ERROR, failure.to_owned())]);
        // an event already on its way opens nothing
        windows.asked.clear();
        let flow = shell.handle(Event::ShortcutPressed, &mut windows);
        assert!(flow.is_continue());
        assert_eq!(windows.asked, Vec::<String>::new());
    }

    #[tag(unit)]
    #[test]
    fn each_command_of_the_overlay_is_applied_to_its_window_in_order() {
        let events = [
            height(Window::Panel, 300),
            Event::ShortcutPressed,
            Event::Page(Window::Panel, PageMessage::OpenSettings),
            open_card("unique:7"),
            height(CARD, 200),
            from_card(PageMessage::PinCard),
            from_card(PageMessage::GrabCard),
            from_card(PageMessage::MoveCard(-6, 5)),
            Event::ShortcutPressed,
            Event::ShortcutPressed,
            from_card(PageMessage::CloseCard),
            Event::Page(Window::Panel, PageMessage::SettingsSaved),
        ];
        let (asked, logs) = after(FakeWindows::default(), &events);
        assert_eq!(
            asked,
            [
                "panel height: 300",
                "show the panel",
                r#"tell Band: {"open":true,"type":"panel"}"#,
                "panel: http://127.0.0.1:8080/overlay.html#/settings",
                "CardId(0) at 1296, 60: http://127.0.0.1:8080/overlay.html#/card/unique%3A7",
                "CardId(0) height: 200",
                "CardId(0): http://127.0.0.1:8080/overlay.html#/card/unique%3A7/pinned",
                "raise CardId(0)",
                "move CardId(0) to 1290, 65",
                "CardId(0) frozen: true",
                "hide the panel",
                r#"tell Band: {"open":false,"type":"panel"}"#,
                r#"tell Card(CardId(0)): {"open":false,"type":"panel"}"#,
                "CardId(0) frozen: false",
                "show the panel",
                r#"tell Band: {"open":true,"type":"panel"}"#,
                r#"tell Card(CardId(0)): {"open":true,"type":"panel"}"#,
                "close CardId(0)",
                r#"tell Panel: {"itemId":"unique:7","type":"cardClosed"}"#,
                "read the settings",
            ]
        );
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn a_panel_that_opens_on_another_screen_first_takes_its_height_there() {
        let windows = || FakeWindows {
            moved: Some(places(400, OverlayPlace::Centre)),
            ..FakeWindows::default()
        };
        let (asked, _) = after(windows(), &[Event::ShortcutPressed]);
        assert_eq!(asked, ["show the panel", TOLD_OPEN]);
        let (asked, _) = after(
            windows(),
            &[height(Window::Panel, 500), Event::ShortcutPressed],
        );
        assert_eq!(
            asked,
            [
                "panel height: 500",
                "panel height: 374",
                "show the panel",
                TOLD_OPEN
            ]
        );
    }

    /// Neither the panel, whose height does not change, nor the open card is touched.
    #[tag(unit)]
    #[test]
    fn the_next_card_opens_beside_the_panel_at_its_new_place() {
        let left = OverlayPlace::Left;
        let events = [
            height(Window::Panel, 300),
            Event::ShortcutPressed,
            open_card("7"),
            from_card(PageMessage::PinCard),
            Event::PlaceChosen(left),
            open_card("8"),
        ];
        for (placed, corner) in [(Some(places(1080, left)), "672, 60"), (None, "1616, 60")] {
            let windows = FakeWindows {
                placed,
                ..FakeWindows::default()
            };
            let (asked, _) = after(windows, &events);
            let card = "http://127.0.0.1:8080/overlay.html#/card/8";
            assert_eq!(
                asked[5..],
                [
                    "take the place left".to_owned(),
                    format!("CardId(1) at {corner}: {card}")
                ]
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_open_card_that_is_not_pinned_follows_the_panel_to_its_new_place() {
        let left = OverlayPlace::Left;
        let events = [
            Event::ShortcutPressed,
            open_card("7"),
            Event::PlaceChosen(left),
        ];
        for (placed, moved) in [
            (Some(places(1080, left)), &["move CardId(0) to 672, 60"][..]),
            (None, &[]),
        ] {
            let windows = FakeWindows {
                placed,
                ..FakeWindows::default()
            };
            let (asked, _) = after(windows, &events);
            assert_eq!(asked[3..], [&["take the place left"], moved].concat());
        }
    }

    #[tag(unit)]
    #[test]
    fn the_pinned_cards_come_to_the_new_screen_before_the_panel_is_shown() {
        let mut windows = FakeWindows {
            moved: Some(places(400, OverlayPlace::Centre)),
            ..FakeWindows::default()
        };
        let mut shell = started();
        for event in [
            Event::ShortcutPressed,
            open_card("7"),
            from_card(PageMessage::PinCard),
            Event::ShortcutPressed,
        ] {
            assert!(shell.handle(event, &mut windows).is_continue());
        }
        windows.asked.clear();
        assert!(
            shell
                .handle(Event::ShortcutPressed, &mut windows)
                .is_continue()
        );
        assert_eq!(
            windows.asked,
            [
                "CardId(0) frozen: false",
                "move CardId(0) to 1296, 26",
                "CardId(0) height: 374",
                "show the panel",
                TOLD_OPEN,
                r#"tell Card(CardId(0)): {"open":true,"type":"panel"}"#,
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_change_of_the_shortcut_is_told_to_the_page_at_once_or_when_it_asks() {
        let chosen = Event::ShortcutChosen(OverlayShortcut::default());
        let asked = Event::Page(Window::Panel, PageMessage::AskShortcut);
        for (shortcut_changed, event, expected) in [
            (true, &chosen, &["take Ctrl+Space", "tell the shortcut"][..]),
            (false, &chosen, &["take Ctrl+Space"]),
            (false, &asked, &["tell the shortcut"]),
        ] {
            let windows = FakeWindows {
                shortcut_changed,
                ..FakeWindows::default()
            };
            let (done, logs) = after(windows, std::slice::from_ref(event));
            assert_eq!(done, expected);
            assert_eq!(logs, []);
        }
    }

    #[tag(unit)]
    #[test]
    fn the_keyboard_refused_by_windows_is_logged_once_per_opening() {
        let windows = FakeWindows {
            keyboard_refused: true,
            ..FakeWindows::default()
        };
        let (asked, logs) = after(windows, &[Event::ShortcutPressed]);
        assert_eq!(asked, ["show the panel", TOLD_OPEN]);
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "Windows refused the keyboard to the panel of the overlay".to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_window_that_cannot_be_changed_is_logged_and_the_overlay_goes_on() {
        let windows = FakeWindows {
            broken: true,
            ..FakeWindows::default()
        };
        let events = [
            Event::ShortcutPressed,
            Event::Page(Window::Panel, PageMessage::OpenSettings),
            open_card("7"),
            open_card("7"),
            Event::Page(Window::Panel, PageMessage::AskShortcut),
        ];
        let (asked, logs) = after(windows, &events);
        // nothing is left of a card that failed: its row opens it again
        assert_eq!(
            asked[4..],
            [
                "close CardId(0)",
                r#"tell Panel: {"itemId":"7","type":"cardClosed"}"#,
                "CardId(1) at 1296, 60: http://127.0.0.1:8080/overlay.html#/card/7",
                "close CardId(1)",
                r#"tell Panel: {"itemId":"7","type":"cardClosed"}"#,
                "tell the shortcut",
            ]
        );
        let failure = |what: &str| (Level::ERROR, format!("Cannot {what}: broken"));
        assert_eq!(
            logs,
            [
                failure("show the panel of the overlay"),
                failure("tell the state of the panel to a page of the overlay"),
                failure("change the view of the panel of the overlay"),
                failure("show a card of the overlay"),
                failure("tell a closed card to the panel of the overlay"),
                failure("show a card of the overlay"),
                failure("tell a closed card to the panel of the overlay"),
                failure("tell the shortcut to the settings of the overlay"),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_closed_pair_is_told_to_the_panel_by_what_opened_it() {
        let pair = CardItem {
            key: "unique:7".to_owned(),
            copy: Some("/Eikar#0".to_owned()),
            with: Some("spare:/Toto#3".to_owned()),
        };
        let open = Event::Page(Window::Panel, PageMessage::OpenCard(pair));
        let events = [
            Event::ShortcutPressed,
            open,
            from_card(PageMessage::CloseCard),
        ];
        let (asked, logs) = after(FakeWindows::default(), &events);
        assert_eq!(
            asked[asked.len() - 2..],
            [
                "close CardId(0)",
                r#"tell Panel: {"copy":"/Eikar#0","itemId":"unique:7","type":"cardClosed","with":"spare:/Toto#3"}"#,
            ]
        );
        assert_eq!(logs, []);
    }

    fn pair() -> Event {
        let pair = CardItem {
            key: "7".to_owned(),
            copy: Some("a".to_owned()),
            with: Some("b".to_owned()),
        };
        Event::Page(Window::Panel, PageMessage::OpenCard(pair))
    }

    const PAIR: &str = "http://127.0.0.1:8080/overlay.html#/card/7/copy/a/with/b";
    const PAIR_CLOSED: &str =
        r#"tell Panel: {"copy":"a","itemId":"7","type":"cardClosed","with":"b"}"#;

    /// On a screen 1536 wide, where the panel leaves its place to a pair.
    fn narrow() -> Option<Places> {
        let screen = Screen {
            width: 1536,
            height: 864,
            scale_factor: 1.0,
        };
        Some(Places::on(screen, OverlayPlace::Centre))
    }

    #[tag(unit)]
    #[test]
    fn a_pair_that_cannot_be_shown_leaves_the_panel_at_its_place() {
        let show = format!("CardId(0) at 918, 60: {PAIR}");
        let windows = FakeWindows {
            refused: show.clone().leak(),
            placed: narrow(),
            ..FakeWindows::default()
        };
        let centre = Event::PlaceChosen(OverlayPlace::Centre);
        let (asked, logs) = after(windows, &[centre, Event::ShortcutPressed, pair()]);
        assert_eq!(
            asked[3..],
            [
                "move the panel to 262, 26",
                &show,
                "close CardId(0)",
                PAIR_CLOSED,
                "move the panel to 448, 26",
            ]
        );
        let failure = "Cannot show a card of the overlay: broken";
        assert_eq!(logs, [(Level::ERROR, failure.to_owned())]);
    }

    /// The panel is asked to make room after the page has failed: it still comes back.
    #[tag(unit)]
    #[test]
    fn a_card_that_cannot_become_a_pair_leaves_the_panel_at_its_place() {
        let windows = FakeWindows {
            refused: concat!(
                "CardId(0): http://127.0.0.1:8080/overlay.html",
                "#/card/7/copy/a/with/b"
            ),
            placed: narrow(),
            ..FakeWindows::default()
        };
        let centre = Event::PlaceChosen(OverlayPlace::Centre);
        let events = [centre, Event::ShortcutPressed, open_card("7"), pair()];
        let (asked, _) = after(windows, &events);
        let panel = asked.iter().rfind(|asked| asked.contains("the panel to"));
        assert_eq!(panel.unwrap(), "move the panel to 448, 26");
        assert_eq!(
            asked.iter().filter(|asked| *asked == PAIR_CLOSED).count(),
            1
        );
    }

    #[tag(unit)]
    #[test]
    fn a_pinned_pair_comes_to_the_new_screen_and_the_panel_leaves_it_its_room_before_it_is_shown() {
        let mut windows = FakeWindows::default();
        let mut shell = started();
        for event in [
            Event::ShortcutPressed,
            pair(),
            height(CARD, 200),
            from_card(PageMessage::PinCard),
            Event::ShortcutPressed,
        ] {
            assert!(shell.handle(event, &mut windows).is_continue());
        }
        assert!(
            windows
                .asked
                .contains(&"CardId(0) height of a pair: 200".to_owned())
        );
        windows.asked.clear();
        windows.moved = narrow();
        let opened = shell.handle(Event::ShortcutPressed, &mut windows);
        assert!(opened.is_continue());
        assert_eq!(
            windows.asked[1..5],
            [
                "move CardId(0) to 918, 60",
                "CardId(0) height of a pair: 200",
                "move the panel to 262, 26",
                "show the panel",
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_card_that_cannot_change_its_page_is_logged_and_closed() {
        let mut windows = FakeWindows::default();
        let mut shell = started();
        for event in [Event::ShortcutPressed, open_card("7")] {
            assert!(shell.handle(event, &mut windows).is_continue());
        }
        windows.refused = "CardId(0): http://127.0.0.1:8080/overlay.html#/card/8";
        windows.asked.clear();
        let (_, logs) = captured(|| shell.handle(open_card("8"), &mut windows));
        assert_eq!(
            windows.asked,
            [
                "raise CardId(0)",
                "CardId(0): http://127.0.0.1:8080/overlay.html#/card/8",
                "close CardId(0)",
                r#"tell Panel: {"itemId":"8","type":"cardClosed"}"#,
                r#"tell Panel: {"itemId":"7","type":"cardClosed"}"#,
            ]
        );
        let failure = "Cannot change a card of the overlay: broken";
        assert_eq!(logs, [(Level::ERROR, failure.to_owned())]);
    }

    /// The panel tells its row that the list is closed, whatever closed it.
    const COPIES_CLOSED: &str = r#"tell Panel: {"itemId":"7","type":"copiesClosed"}"#;

    #[tag(unit)]
    #[test]
    fn each_command_of_the_list_of_the_copies_is_applied_to_its_window_in_order() {
        let events = [
            Event::ShortcutPressed,
            open_copies("7"),
            height(Window::Copies, 200),
            open_copies("8"),
            Event::Page(Window::Copies, PageMessage::CloseCopies),
        ];
        let (asked, logs) = after(FakeWindows::default(), &events);
        assert_eq!(
            asked[2..],
            [
                "copies at 1296, 60: http://127.0.0.1:8080/overlay.html#/copies/7",
                "copies height: 200",
                "raise the copies",
                "copies: http://127.0.0.1:8080/overlay.html#/copies/8",
                COPIES_CLOSED,
                "close the copies",
                r#"tell Panel: {"itemId":"8","type":"copiesClosed"}"#,
            ]
        );
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn the_list_of_the_copies_follows_the_panel_to_its_new_place() {
        let left = OverlayPlace::Left;
        let open = [
            Event::ShortcutPressed,
            open_copies("7"),
            Event::PlaceChosen(left),
        ];
        for (placed, moved) in [
            (
                Some(places(1080, left)),
                &["move the copies to 672, 60"][..],
            ),
            (None, &[]),
        ] {
            let windows = FakeWindows {
                placed,
                ..FakeWindows::default()
            };
            let (asked, _) = after(windows, &open);
            assert_eq!(asked[3..], [&["take the place left"], moved].concat());
        }
    }

    #[tag(unit)]
    #[test]
    fn a_list_of_the_copies_that_cannot_be_shown_is_logged_and_opens_again() {
        let show = "copies at 1296, 60: http://127.0.0.1:8080/overlay.html#/copies/7";
        let windows = FakeWindows {
            refused: show,
            ..FakeWindows::default()
        };
        let events = [Event::ShortcutPressed, open_copies("7"), open_copies("7")];
        let (asked, logs) = after(windows, &events);
        let failed = [show, "close the copies", COPIES_CLOSED];
        assert_eq!(asked[2..], [failed, failed].concat());
        let failure = "Cannot show the list of the copies of the overlay: broken";
        assert_eq!(logs, vec![(Level::ERROR, failure.to_owned()); 2]);
    }

    /// On a screen where the panel has to make room for the list and the card.
    #[tag(unit)]
    #[test]
    fn the_panel_moves_for_the_list_of_the_copies_and_comes_back_even_when_it_cannot_be_shown() {
        let screen = Screen {
            width: 1536,
            height: 864,
            scale_factor: 1.0,
        };
        let show = "copies at 912, 60: http://127.0.0.1:8080/overlay.html#/copies/7";
        for refused in ["", show] {
            let windows = FakeWindows {
                refused,
                placed: Some(Places::on(screen, OverlayPlace::Centre)),
                ..FakeWindows::default()
            };
            let events = [
                Event::PlaceChosen(OverlayPlace::Centre),
                Event::ShortcutPressed,
                open_copies("7"),
                Event::Page(Window::Panel, PageMessage::CloseCopies),
            ];
            let (asked, _) = after(windows, &events);
            assert_eq!(
                asked[3..],
                [
                    "move the panel to 256, 26",
                    show,
                    "close the copies",
                    COPIES_CLOSED,
                    "move the panel to 448, 26",
                ],
                "{refused}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_list_of_the_copies_that_cannot_change_its_page_is_logged_and_closed() {
        let load = "copies: http://127.0.0.1:8080/overlay.html#/copies/8";
        let windows = FakeWindows {
            refused: load,
            ..FakeWindows::default()
        };
        let events = [Event::ShortcutPressed, open_copies("7"), open_copies("8")];
        let (asked, logs) = after(windows, &events);
        assert_eq!(
            asked[3..],
            [
                "raise the copies",
                load,
                COPIES_CLOSED,
                "close the copies",
                r#"tell Panel: {"itemId":"8","type":"copiesClosed"}"#,
            ]
        );
        let failure = "Cannot change the list of the copies of the overlay: broken";
        assert_eq!(logs, [(Level::ERROR, failure.to_owned())]);
    }

    /// The player goes on: the next key may arrive.
    #[tag(unit)]
    #[test]
    fn a_key_of_the_panel_is_told_to_the_list_of_the_copies_and_a_failure_is_logged() {
        let next = Event::Page(Window::Panel, PageMessage::CopyKey(CopyKey::Next));
        let events = [Event::ShortcutPressed, open_copies("7"), next.clone(), next];
        let told = r#"tell Copies: {"type":"nextCopy"}"#;
        let failure = "Cannot tell a key to the list of the copies of the overlay: broken";
        for (refused, failures) in [("", 0), (told, 2)] {
            let windows = FakeWindows {
                refused,
                ..FakeWindows::default()
            };
            let (asked, logs) = after(windows, &events);
            assert_eq!(asked[3..], [told, told]);
            assert_eq!(logs, vec![(Level::ERROR, failure.to_owned()); failures]);
        }
    }

    /// The slider sends many of them: only a failure is logged.
    #[tag(unit)]
    #[test]
    fn the_opacity_of_the_slider_is_told_to_each_page_and_only_a_failure_is_logged() {
        let slider = Event::Page(Window::Panel, PageMessage::Opacity(35));
        let events = [
            Event::ShortcutPressed,
            open_card("7"),
            open_copies("7"),
            slider,
        ];
        let told = [
            r#"tell Band: {"percent":35,"type":"opacity"}"#,
            r#"tell Card(CardId(0)): {"percent":35,"type":"opacity"}"#,
            r#"tell Copies: {"percent":35,"type":"opacity"}"#,
        ];
        let failure = "Cannot tell the opacity to a page of the overlay: broken";
        for (refused, failures) in [("", 0), (told[1], 1)] {
            let windows = FakeWindows {
                refused,
                ..FakeWindows::default()
            };
            let (asked, logs) = after(windows, &events);
            assert_eq!(asked[asked.len() - 3..], told);
            assert_eq!(logs, vec![(Level::ERROR, failure.to_owned()); failures]);
        }
    }

    #[tag(unit)]
    #[test]
    fn a_closed_list_of_the_copies_that_cannot_be_told_is_logged() {
        let windows = FakeWindows {
            refused: COPIES_CLOSED,
            ..FakeWindows::default()
        };
        let events = [Event::ShortcutPressed, open_copies("7"), open_copies("7")];
        let (_, logs) = after(windows, &events);
        let failure = "Cannot tell a closed list of the copies to the panel of the overlay: broken";
        assert_eq!(logs, [(Level::ERROR, failure.to_owned())]);
    }

    #[tag(unit)]
    #[test]
    fn the_order_to_stop_ends_the_overlay_without_touching_its_windows() {
        for event in [Event::Tray(TrayOrder::Stop), Event::BackendLost] {
            let mut windows = FakeWindows::default();
            assert_eq!(
                started().handle(event, &mut windows),
                ControlFlow::Break(StopCause::Other)
            );
            assert_eq!(windows.asked, Vec::<String>::new());
        }
    }

    #[tag(unit)]
    #[test]
    fn a_stop_asked_by_the_panel_is_logged_and_one_of_another_page_is_ignored() {
        let quit = |from| {
            let event = Event::Page(from, PageMessage::Quit);
            let mut shell = started();
            captured(|| shell.handle(event, &mut FakeWindows::default()))
        };
        let asked = "Order of the panel page received: quit".to_owned();
        assert_eq!(
            quit(Window::Panel),
            (
                ControlFlow::Break(StopCause::AskedInPanel),
                vec![(Level::INFO, asked)]
            )
        );
        for from in [Window::Band, Window::Copies, Window::Card(CardId(0))] {
            assert_eq!(quit(from), (ControlFlow::Continue(()), vec![]));
        }
    }
}
