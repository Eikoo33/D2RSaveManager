//! What the overlay does at each event: the state of its windows and the commands that change
//! them.
//!
//! These rules hold on the keyboard. [`Command::ShowPanel`] is the only command that gives it to
//! a window, and only a gesture of the player produces it: the shortcut, a click on the band
//! or the order "open the settings" of the notification-area icon. Hiding the panel is what gives
//! the keyboard back to the game. The panel hides by itself once the player goes back to another
//! application.

use d2r_app::settings::overlay_shortcut::OverlayShortcut;
pub use d2r_server::overlay_link::TrayOrder;

use crate::page_message::PageMessage;
use crate::placement::Places;
use crate::view::View;

/// What happens to the overlay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The player pressed the shortcut.
    ShortcutPressed,
    /// The page of this window sent a message. The window says what its page may ask for.
    Page(Window, PageMessage),
    /// The player chose an entry in the menu of the notification-area icon.
    Tray(TrayOrder),
    /// Which window Windows puts in the foreground, looked at again and again while the panel is
    /// open.
    Foreground(Foreground),
    /// The backend no longer answers.
    BackendLost,
    /// The shortcut of the settings, given again at each reading of the settings.
    ShortcutChosen(OverlayShortcut),
}

/// The window in the foreground, as far as the overlay needs to know it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Foreground {
    /// A window of the overlay.
    Overlay,
    /// A window of another application: the game, most often.
    Other,
    /// None, for an instant while it changes.
    None,
}

/// A window of the overlay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Window {
    /// The folded overlay.
    Band,
    /// The search or the settings.
    Panel,
    /// The card of an item.
    Card,
}

/// What to do to the windows.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// Shows the panel, if it is hidden, and gives it the keyboard.
    ShowPanel,
    /// Hides the panel, which gives the keyboard back to the game.
    HidePanel,
    /// Loads this address in the panel, without giving it the keyboard.
    NavigatePanel(String),
    /// Loads this address in the window of the card and shows it, without giving it the
    /// keyboard.
    ShowCard(String),
    /// Hides the window of the card.
    CloseCard,
    /// Gives the panel this height, in logical pixels. A hidden panel stays hidden.
    ResizePanel(f64),
    /// Gives the window of the card this height, in logical pixels. A hidden card stays hidden.
    ResizeCard(f64),
    /// Listens to this shortcut in place of the former one, if the system gives it.
    TakeShortcut(OverlayShortcut),
    /// Tells the page of the panel which shortcut the overlay listens to.
    TellShortcut,
    /// Closes every window and ends the process.
    Stop,
}

/// Where the overlay is.
#[derive(Clone, Copy, Debug)]
enum State {
    /// The band only.
    Folded,
    /// The panel is shown, with or without a card.
    Open,
    /// The windows are being closed: no event changes anything any more.
    Stopped,
}

/// What the looks at the foreground said since the last opening of the panel.
#[derive(Clone, Copy, Debug)]
enum Held {
    /// The overlay has not had the foreground yet: Windows gives it late, or refused it.
    NotYet,
    /// The overlay had it at the last look.
    Yes,
    /// Another application has had it for one look: it may be for an instant.
    Doubtful,
}

/// The overlay. It starts folded, its hidden panel on [`View::Search`].
#[derive(Debug)]
pub struct Overlay {
    interface_url: String,
    state: State,
    /// The view loaded in the panel, kept while the overlay is folded.
    panel_view: View,
    /// Whether the open panel holds the foreground.
    foreground: Held,
    /// Whether a card is shown, always false while the overlay is folded.
    card_shown: bool,
    /// The largest height of the panel, in logical pixels.
    panel_max_height: f64,
    /// The largest height of the card, in logical pixels.
    card_max_height: f64,
}

impl Overlay {
    /// The overlay of the backend whose interface is at `interface_url`
    /// (`http://127.0.0.1:8080/`). Its windows start at `places`, and never grow higher.
    pub fn new(interface_url: &str, places: &Places) -> Overlay {
        Overlay {
            interface_url: interface_url.to_owned(),
            state: State::Folded,
            panel_view: View::Search,
            foreground: Held::NotYet,
            card_shown: false,
            panel_max_height: places.panel.height,
            card_max_height: places.card.height,
        }
    }

    /// The commands to apply, in their order, after `event`.
    pub fn handle(&mut self, event: Event) -> Vec<Command> {
        match (self.state, event) {
            (State::Stopped, _) => vec![],
            (
                _,
                Event::Tray(TrayOrder::Stop)
                | Event::BackendLost
                | Event::Page(Window::Panel, PageMessage::Quit),
            ) => {
                self.state = State::Stopped;
                vec![Command::Stop]
            }
            (_, Event::Tray(TrayOrder::OpenSettings)) => {
                let mut commands = self.navigate(View::Settings);
                commands.extend(self.open());
                commands
            }
            (
                State::Folded,
                Event::ShortcutPressed | Event::Page(Window::Band, PageMessage::Toggle),
            ) => self.open(),
            (
                State::Open,
                Event::ShortcutPressed
                | Event::Page(Window::Band, PageMessage::Toggle)
                | Event::Page(Window::Panel | Window::Card, PageMessage::Fold),
            ) => self.fold(),
            (State::Open, Event::Page(Window::Panel | Window::Card, PageMessage::CloseCard)) => {
                self.close_card()
            }
            (State::Open, Event::Page(Window::Panel, PageMessage::OpenCard(id))) => {
                self.card_shown = true;
                vec![Command::ShowCard(
                    View::Card(id).address(&self.interface_url),
                )]
            }
            (State::Open, Event::Page(Window::Panel, PageMessage::OpenSettings)) => {
                self.navigate(View::Settings)
            }
            (State::Open, Event::Page(Window::Panel, PageMessage::OpenSearch)) => {
                self.navigate(View::Search)
            }
            // from a hidden window too, which then opens at the right size
            (_, Event::Page(Window::Panel, PageMessage::ContentHeight(height))) => {
                let height = f64::from(height.get());
                vec![Command::ResizePanel(height.min(self.panel_max_height))]
            }
            (_, Event::Page(Window::Card, PageMessage::ContentHeight(height))) => {
                let height = f64::from(height.get());
                vec![Command::ResizeCard(height.min(self.card_max_height))]
            }
            (State::Open, Event::Foreground(foreground)) => self.look_at(foreground),
            // looked at before the fold
            (State::Folded, Event::Foreground(_)) => vec![],
            (_, Event::ShortcutChosen(shortcut)) => vec![Command::TakeShortcut(shortcut)],
            (_, Event::Page(Window::Panel, PageMessage::AskShortcut)) => {
                vec![Command::TellShortcut]
            }
            // sent for another window, or sent before the fold and received after it
            (_, Event::Page(..)) => vec![],
        }
    }

    /// Shows the panel, on a gesture of the player only: it takes the keyboard.
    fn open(&mut self) -> Vec<Command> {
        self.state = State::Open;
        self.foreground = Held::NotYet;
        vec![Command::ShowPanel]
    }

    /// Folds the open panel once another application has had the foreground, taken from the
    /// overlay, for two looks in a row: the panel would take the clicks meant for the game.
    fn look_at(&mut self, foreground: Foreground) -> Vec<Command> {
        self.foreground = match (foreground, self.foreground) {
            (Foreground::Overlay, _) => Held::Yes,
            (Foreground::Other, Held::Yes) => Held::Doubtful,
            (Foreground::Other, Held::Doubtful) => return self.fold(),
            (Foreground::Other, Held::NotYet) | (Foreground::None, _) => return vec![],
        };
        vec![]
    }

    /// Closes the card, then hides the panel. The panel keeps its view for the next opening.
    fn fold(&mut self) -> Vec<Command> {
        self.state = State::Folded;
        let mut commands = self.close_card();
        commands.push(Command::HidePanel);
        commands
    }

    /// Closes the card, if one is shown.
    fn close_card(&mut self) -> Vec<Command> {
        if std::mem::take(&mut self.card_shown) {
            vec![Command::CloseCard]
        } else {
            vec![]
        }
    }

    /// Loads `view` in the panel, unless it is there already.
    fn navigate(&mut self, view: View) -> Vec<Command> {
        if self.panel_view == view {
            return vec![];
        }
        let address = view.address(&self.interface_url);
        self.panel_view = view;
        vec![Command::NavigatePanel(address)]
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use d2r_app::settings::overlay_shortcut::OverlayShortcut;

    use super::{Command, Event, Foreground, Overlay, TrayOrder, Window};
    use crate::page_message::PageMessage;
    use crate::placement::{Places, Screen};

    const SEARCH: &str = "http://127.0.0.1:8080/overlay.html#/panel";
    const SETTINGS: &str = "http://127.0.0.1:8080/overlay.html#/settings";
    const CARD_1: &str = "http://127.0.0.1:8080/overlay.html#/card/%2FEikar%231";
    const CARD_2: &str = "http://127.0.0.1:8080/overlay.html#/card/%2FEikar%232";

    const SHORTCUT: Event = Event::ShortcutPressed;
    const TOGGLE: Event = page(Window::Band, PageMessage::Toggle);
    const FOLD: Event = page(Window::Panel, PageMessage::Fold);
    const FOLD_FROM_CARD: Event = page(Window::Card, PageMessage::Fold);
    const CLOSE_CARD: Event = page(Window::Card, PageMessage::CloseCard);
    const CLOSE_CARD_FROM_PANEL: Event = page(Window::Panel, PageMessage::CloseCard);
    const OPEN_SETTINGS: Event = page(Window::Panel, PageMessage::OpenSettings);
    const OPEN_SEARCH: Event = page(Window::Panel, PageMessage::OpenSearch);
    const TRAY_SETTINGS: Event = Event::Tray(TrayOrder::OpenSettings);
    const TRAY_STOP: Event = Event::Tray(TrayOrder::Stop);
    const OURS: Event = Event::Foreground(Foreground::Overlay);
    const OTHER: Event = Event::Foreground(Foreground::Other);
    const NOBODY: Event = Event::Foreground(Foreground::None);
    const ASK_SHORTCUT: Event = page(Window::Panel, PageMessage::AskShortcut);
    const QUIT: Event = page(Window::Panel, PageMessage::Quit);

    fn shortcut_chosen() -> Event {
        Event::ShortcutChosen(OverlayShortcut::default())
    }

    const fn page(from: Window, message: PageMessage) -> Event {
        Event::Page(from, message)
    }

    fn open_card(id: &str) -> Event {
        page(Window::Panel, PageMessage::OpenCard(id.to_owned()))
    }

    fn navigate(address: &str) -> Command {
        Command::NavigatePanel(address.to_owned())
    }

    fn show_card(address: &str) -> Command {
        Command::ShowCard(address.to_owned())
    }

    fn content_height(from: Window, height: u32) -> Event {
        let height = NonZeroU32::new(height).unwrap();
        page(from, PageMessage::ContentHeight(height))
    }

    fn started() -> Overlay {
        started_on(1920, 1080)
    }

    /// An overlay just started on a screen of this size, without scaling.
    fn started_on(width: u32, height: u32) -> Overlay {
        let places = Places::on(Screen {
            width,
            height,
            scale_factor: 1.0,
        });
        Overlay::new("http://127.0.0.1:8080/", &places)
    }

    /// The commands of the last of `events`, received by an overlay just started.
    fn last_commands(events: &[Event]) -> Vec<Command> {
        let mut overlay = started();
        events
            .iter()
            .map(|event| overlay.handle(event.clone()))
            .last()
            .unwrap()
    }

    #[test]
    fn the_shortcut_or_a_click_on_the_band_opens_the_panel() {
        for gesture in [SHORTCUT, TOGGLE] {
            assert_eq!(last_commands(&[gesture]), [Command::ShowPanel]);
        }
    }

    #[test]
    fn the_shortcut_the_band_or_a_fold_hides_the_open_panel() {
        for gesture in [SHORTCUT, TOGGLE, FOLD] {
            assert_eq!(last_commands(&[SHORTCUT, gesture]), [Command::HidePanel]);
        }
    }

    /// Each message is received by an overlay where it has an effect: the panel is open on the
    /// settings, with a card.
    #[test]
    fn a_page_only_acts_for_its_own_window() {
        use Window::{Band, Card, Panel};
        let fold = [Command::CloseCard, Command::HidePanel];
        for (message, senders, commands) in [
            (PageMessage::Toggle, &[Band][..], &fold[..]),
            (PageMessage::Fold, &[Panel, Card], &fold),
            (
                PageMessage::OpenCard("/Eikar#2".to_owned()),
                &[Panel],
                &[show_card(CARD_2)],
            ),
            (
                PageMessage::CloseCard,
                &[Panel, Card],
                &[Command::CloseCard],
            ),
            (PageMessage::OpenSearch, &[Panel], &[navigate(SEARCH)]),
        ] {
            for from in [Band, Panel, Card] {
                let expected = if senders.contains(&from) {
                    commands
                } else {
                    &[]
                };
                let event = page(from, message.clone());
                assert_eq!(
                    last_commands(&[TRAY_SETTINGS, open_card("/Eikar#1"), event.clone()]),
                    expected,
                    "{event:?}"
                );
            }
        }
    }

    #[test]
    fn only_the_panel_goes_to_its_settings() {
        for (from, commands) in [
            (Window::Band, &[][..]),
            (Window::Panel, &[navigate(SETTINGS)]),
            (Window::Card, &[]),
        ] {
            let event = page(from, PageMessage::OpenSettings);
            assert_eq!(
                last_commands(&[SHORTCUT, open_card("/Eikar#1"), event]),
                commands,
                "{from:?}"
            );
        }
    }

    #[test]
    fn only_the_band_opens_the_folded_overlay() {
        for (from, commands) in [
            (Window::Band, &[Command::ShowPanel][..]),
            (Window::Panel, &[]),
            (Window::Card, &[]),
        ] {
            assert_eq!(
                last_commands(&[page(from, PageMessage::Toggle)]),
                commands,
                "{from:?}"
            );
        }
    }

    #[test]
    fn a_result_opens_its_card_in_place_of_the_one_shown() {
        assert_eq!(
            last_commands(&[SHORTCUT, open_card("/Eikar#1")]),
            [show_card(CARD_1)]
        );
        assert_eq!(
            last_commands(&[SHORTCUT, open_card("/Eikar#1"), open_card("/Eikar#2")]),
            [show_card(CARD_2)]
        );
    }

    #[test]
    fn closing_the_card_leaves_the_panel_open() {
        assert_eq!(
            last_commands(&[SHORTCUT, open_card("/Eikar#1"), CLOSE_CARD]),
            [Command::CloseCard]
        );
        assert_eq!(
            last_commands(&[SHORTCUT, open_card("/Eikar#1"), CLOSE_CARD, FOLD]),
            [Command::HidePanel]
        );
    }

    #[test]
    fn folding_the_panel_closes_the_card_first() {
        for gesture in [SHORTCUT, TOGGLE, FOLD] {
            assert_eq!(
                last_commands(&[SHORTCUT, open_card("/Eikar#1"), gesture]),
                [Command::CloseCard, Command::HidePanel]
            );
        }
        assert_eq!(
            last_commands(&[SHORTCUT, open_card("/Eikar#1"), FOLD, SHORTCUT]),
            [Command::ShowPanel]
        );
    }

    #[test]
    fn the_panel_goes_from_the_search_to_the_settings_and_back() {
        assert_eq!(
            last_commands(&[SHORTCUT, OPEN_SETTINGS]),
            [navigate(SETTINGS)]
        );
        assert_eq!(
            last_commands(&[SHORTCUT, OPEN_SETTINGS, OPEN_SEARCH]),
            [navigate(SEARCH)]
        );
    }

    #[test]
    fn the_view_already_shown_is_not_loaded_again() {
        assert_eq!(last_commands(&[SHORTCUT, OPEN_SEARCH]), []);
        assert_eq!(last_commands(&[SHORTCUT, OPEN_SETTINGS, OPEN_SETTINGS]), []);
    }

    #[test]
    fn the_card_stays_beside_the_settings() {
        assert_eq!(
            last_commands(&[SHORTCUT, open_card("/Eikar#1"), OPEN_SETTINGS, CLOSE_CARD]),
            [Command::CloseCard]
        );
    }

    #[test]
    fn the_panel_opens_again_on_the_last_view_it_showed() {
        for gesture in [SHORTCUT, TOGGLE] {
            let mut overlay = started();
            overlay.handle(SHORTCUT);
            overlay.handle(OPEN_SETTINGS);
            assert_eq!(overlay.handle(FOLD), [Command::HidePanel]);
            assert_eq!(overlay.handle(gesture), [Command::ShowPanel]);
            // the settings are still there: only the search has to be loaded
            assert_eq!(overlay.handle(OPEN_SETTINGS), []);
            assert_eq!(overlay.handle(OPEN_SEARCH), [navigate(SEARCH)]);
        }
    }

    #[test]
    fn the_icon_opens_the_settings_even_when_the_overlay_is_folded() {
        assert_eq!(
            last_commands(&[TRAY_SETTINGS]),
            [navigate(SETTINGS), Command::ShowPanel]
        );
        assert_eq!(
            last_commands(&[SHORTCUT, TRAY_SETTINGS]),
            [navigate(SETTINGS), Command::ShowPanel]
        );
    }

    #[test]
    fn the_icon_gives_the_keyboard_again_to_the_settings_already_open() {
        assert_eq!(
            last_commands(&[TRAY_SETTINGS, TRAY_SETTINGS]),
            [Command::ShowPanel]
        );
    }

    #[test]
    fn the_icon_that_opens_the_settings_keeps_the_card() {
        assert_eq!(
            last_commands(&[SHORTCUT, open_card("/Eikar#1"), TRAY_SETTINGS, CLOSE_CARD]),
            [Command::CloseCard]
        );
    }

    #[test]
    fn a_page_of_the_folded_overlay_only_opens_the_panel_by_the_band() {
        for message in [
            FOLD,
            open_card("/Eikar#1"),
            CLOSE_CARD,
            OPEN_SETTINGS,
            OPEN_SEARCH,
        ] {
            assert_eq!(last_commands(&[message]), []);
        }
    }

    #[test]
    fn the_panel_and_the_card_take_the_height_of_their_content_up_to_their_first_height() {
        let mut overlay = started();
        for (content, panel, card) in [
            (1, 1.0, 1.0),
            (543, 543.0, 543.0),
            (544, 544.0, 544.0),
            (545, 544.0, 545.0),
            (728, 544.0, 728.0),
            (729, 544.0, 728.0),
            (u32::MAX, 544.0, 728.0),
        ] {
            assert_eq!(
                overlay.handle(content_height(Window::Panel, content)),
                [Command::ResizePanel(panel)]
            );
            assert_eq!(
                overlay.handle(content_height(Window::Card, content)),
                [Command::ResizeCard(card)]
            );
        }
    }

    #[test]
    fn no_window_grows_higher_than_a_small_screen() {
        let mut overlay = started_on(800, 400);
        assert_eq!(
            overlay.handle(content_height(Window::Panel, 500)),
            [Command::ResizePanel(374.0)]
        );
        assert_eq!(
            overlay.handle(content_height(Window::Card, 500)),
            [Command::ResizeCard(374.0)]
        );
    }

    /// The hidden panel loads its page before its first opening, and a card can be closed before
    /// its page gives its height: both windows then open at the right size.
    #[test]
    fn a_hidden_window_takes_the_height_of_its_content_too() {
        let card_closed = [SHORTCUT, open_card("/Eikar#1"), CLOSE_CARD];
        let folded = [SHORTCUT, open_card("/Eikar#1"), FOLD];
        for before in [&[][..], &card_closed, &folded] {
            for (from, command) in [
                (Window::Panel, Command::ResizePanel(300.0)),
                (Window::Card, Command::ResizeCard(300.0)),
            ] {
                let mut events = before.to_vec();
                events.push(content_height(from, 300));
                assert_eq!(last_commands(&events), [command], "{events:?}");
            }
        }
    }

    #[test]
    fn the_band_keeps_its_height() {
        assert_eq!(last_commands(&[content_height(Window::Band, 300)]), []);
        assert_eq!(
            last_commands(&[SHORTCUT, content_height(Window::Band, 300)]),
            []
        );
    }

    #[test]
    fn closing_a_card_when_none_is_shown_does_nothing() {
        assert_eq!(last_commands(&[SHORTCUT, CLOSE_CARD]), []);
    }

    #[test]
    fn the_panel_folds_with_its_card_when_another_application_takes_the_foreground() {
        for gesture in [SHORTCUT, TOGGLE] {
            assert_eq!(
                last_commands(&[gesture, OURS, OTHER, OTHER]),
                [Command::HidePanel]
            );
        }
        assert_eq!(
            last_commands(&[TRAY_SETTINGS, OURS, open_card("/Eikar#1"), OTHER, OTHER]),
            [Command::CloseCard, Command::HidePanel]
        );
        // folded for good: the shortcut opens it again
        assert_eq!(
            last_commands(&[SHORTCUT, OURS, OTHER, OTHER, OTHER, SHORTCUT]),
            [Command::ShowPanel]
        );
    }

    #[test]
    fn a_foreground_lost_for_an_instant_does_not_fold_the_panel() {
        for looks in [
            &[OURS, OTHER, OURS, OTHER][..],
            &[OURS, OURS, OURS],
            &[OURS, OTHER, NOBODY],
            &[OURS, NOBODY, NOBODY, NOBODY],
        ] {
            // still open: the shortcut folds it
            let events = [&[SHORTCUT], looks, &[SHORTCUT]].concat();
            assert_eq!(last_commands(&events), [Command::HidePanel], "{looks:?}");
        }
    }

    /// Windows may give the foreground late, or refuse it: the game then keeps the keyboard and
    /// the player folds the panel.
    #[test]
    fn a_panel_that_has_not_had_the_foreground_since_its_opening_does_not_fold() {
        for before in [
            &[SHORTCUT][..],
            // opened again: what was seen before no longer counts
            &[SHORTCUT, OURS, OTHER, SHORTCUT, SHORTCUT],
            &[SHORTCUT, OURS, OTHER, TRAY_SETTINGS],
        ] {
            let events = [before, &[OTHER, OTHER, OTHER, SHORTCUT]].concat();
            assert_eq!(last_commands(&events), [Command::HidePanel], "{before:?}");
        }
    }

    #[test]
    fn the_overlay_stops_on_the_order_of_the_icon_or_without_its_backend() {
        for event in [TRAY_STOP, Event::BackendLost] {
            assert_eq!(last_commands(std::slice::from_ref(&event)), [Command::Stop]);
            assert_eq!(
                last_commands(&[SHORTCUT, open_card("/Eikar#1"), event]),
                [Command::Stop]
            );
        }
    }

    #[test]
    fn only_the_page_of_the_panel_stops_the_overlay_even_folded_since() {
        for (from, commands) in [
            (Window::Band, &[][..]),
            (Window::Panel, &[Command::Stop]),
            (Window::Card, &[]),
        ] {
            let quit = page(from, PageMessage::Quit);
            for before in [&[][..], &[SHORTCUT, open_card("/Eikar#1")]] {
                let events = [before, std::slice::from_ref(&quit)].concat();
                assert_eq!(last_commands(&events), commands, "{events:?}");
            }
        }
    }

    #[test]
    fn the_shortcut_of_the_settings_is_taken_folded_or_open() {
        let taken = [Command::TakeShortcut(OverlayShortcut::default())];
        assert_eq!(last_commands(&[shortcut_chosen()]), taken);
        assert_eq!(last_commands(&[SHORTCUT, shortcut_chosen()]), taken);
    }

    #[test]
    fn the_shortcut_is_told_to_the_page_of_the_panel_that_asks_it() {
        for (from, commands) in [
            (Window::Band, &[][..]),
            (Window::Panel, &[Command::TellShortcut]),
            (Window::Card, &[]),
        ] {
            let ask = page(from, PageMessage::AskShortcut);
            for before in [&[][..], &[SHORTCUT, open_card("/Eikar#1")]] {
                let events = [before, std::slice::from_ref(&ask)].concat();
                assert_eq!(last_commands(&events), commands, "{events:?}");
            }
        }
    }

    #[test]
    fn a_stopped_overlay_does_nothing_more() {
        for event in [
            shortcut_chosen(),
            ASK_SHORTCUT,
            QUIT,
            SHORTCUT,
            TRAY_SETTINGS,
            TRAY_STOP,
            Event::BackendLost,
            content_height(Window::Panel, 300),
            content_height(Window::Card, 300),
        ] {
            assert_eq!(last_commands(&[TRAY_STOP, event]), []);
        }
    }

    /// Every event, with two cards. The messages come from each window that may send them, and
    /// one comes from a window that may not.
    fn every_event() -> [Event; 22] {
        [
            SHORTCUT,
            TOGGLE,
            page(Window::Panel, PageMessage::Toggle),
            FOLD,
            FOLD_FROM_CARD,
            open_card("/Eikar#1"),
            open_card("/Eikar#2"),
            CLOSE_CARD,
            CLOSE_CARD_FROM_PANEL,
            OPEN_SETTINGS,
            OPEN_SEARCH,
            content_height(Window::Panel, 300),
            content_height(Window::Card, 300),
            TRAY_SETTINGS,
            TRAY_STOP,
            Event::BackendLost,
            OURS,
            OTHER,
            NOBODY,
            shortcut_chosen(),
            ASK_SHORTCUT,
            QUIT,
        ]
    }

    /// Every sequence of `length` events.
    fn sequences(length: usize) -> Vec<Vec<Event>> {
        (0..length).fold(vec![vec![]], |shorter, _| {
            shorter
                .iter()
                .flat_map(|start| {
                    every_event().map(|event| {
                        let mut sequence = start.clone();
                        sequence.push(event);
                        sequence
                    })
                })
                .collect()
        })
    }

    /// The window that `command` gives the keyboard to. Every command is listed, so that a new
    /// one has to say it.
    fn keyboard_given_to(command: &Command) -> Option<Window> {
        match command {
            Command::ShowPanel => Some(Window::Panel),
            Command::HidePanel
            | Command::NavigatePanel(_)
            | Command::ShowCard(_)
            | Command::CloseCard
            | Command::ResizePanel(_)
            | Command::ResizeCard(_)
            | Command::TakeShortcut(_)
            | Command::TellShortcut
            | Command::Stop => None,
        }
    }

    /// The windows, as the commands leave them.
    #[derive(Clone, Debug, PartialEq)]
    struct Windows {
        panel_shown: bool,
        panel_address: String,
        card: Option<String>,
        panel_height: f64,
        card_height: f64,
        /// The window that has the keyboard, the game when there is none.
        keyboard: Option<Window>,
        stopped: bool,
    }

    impl Windows {
        fn at_start() -> Windows {
            Windows {
                panel_shown: false,
                panel_address: SEARCH.to_owned(),
                card: None,
                panel_height: 544.0,
                card_height: 728.0,
                keyboard: None,
                stopped: false,
            }
        }

        fn apply(&mut self, command: &Command) {
            self.keyboard = keyboard_given_to(command).or(self.keyboard);
            match command {
                Command::ShowPanel => self.panel_shown = true,
                Command::HidePanel => {
                    self.panel_shown = false;
                    self.keyboard = None;
                }
                Command::NavigatePanel(address) => self.panel_address.clone_from(address),
                Command::ShowCard(address) => self.card = Some(address.clone()),
                Command::CloseCard => self.card = None,
                Command::ResizePanel(height) => self.panel_height = *height,
                Command::ResizeCard(height) => self.card_height = *height,
                Command::TakeShortcut(_) | Command::TellShortcut => {}
                Command::Stop => self.stopped = true,
            }
        }
    }

    /// Runs every sequence of four events, and gives `check` each event with the windows before
    /// it, its commands and the windows after it.
    fn at_each_event(check: impl Fn(&Event, &Windows, &[Command], &Windows)) {
        for sequence in sequences(4) {
            let mut overlay = started();
            let mut windows = Windows::at_start();
            for event in sequence {
                let before = windows.clone();
                let commands = overlay.handle(event.clone());
                for command in &commands {
                    windows.apply(command);
                }
                check(&event, &before, &commands, &windows);
            }
        }
    }

    #[test]
    fn no_window_takes_the_keyboard_without_a_gesture_of_the_player() {
        let gestures = [SHORTCUT, TOGGLE, TRAY_SETTINGS];
        at_each_event(|event, _, commands, _| {
            let given = commands.iter().filter_map(keyboard_given_to).count();
            assert!(given <= usize::from(gestures.contains(event)), "{event:?}");
        });
    }

    #[test]
    fn the_panel_has_the_keyboard_when_it_opens_and_the_game_when_it_is_folded() {
        at_each_event(|event, before, _, after| {
            let keyboard = after.panel_shown.then_some(Window::Panel);
            assert_eq!(after.keyboard, keyboard, "{event:?} from {before:?}");
        });
    }

    #[test]
    fn folding_always_gives_the_keyboard_back_to_the_game() {
        at_each_event(|event, before, _, after| {
            let open = before.panel_shown && !before.stopped;
            if open && [SHORTCUT, TOGGLE, FOLD, FOLD_FROM_CARD].contains(event) {
                let windows = (after.panel_shown, after.keyboard);
                assert_eq!(windows, (false, None), "{event:?} from {before:?}");
            }
        });
    }

    #[test]
    fn the_folded_overlay_shows_no_card() {
        at_each_event(|event, before, _, after| {
            if !after.panel_shown {
                assert_eq!(after.card, None, "{event:?} from {before:?}");
            }
        });
    }

    #[test]
    fn only_a_request_for_a_view_changes_the_view_of_the_panel() {
        let requests = [OPEN_SETTINGS, OPEN_SEARCH, TRAY_SETTINGS];
        at_each_event(|event, before, _, after| {
            if !requests.contains(event) {
                let addresses = (&before.panel_address, &after.panel_address);
                assert_eq!(addresses.0, addresses.1, "{event:?} from {before:?}");
            }
        });
    }

    #[test]
    fn only_the_height_of_a_content_resizes_a_window() {
        let heights = [Window::Panel, Window::Card].map(|from| content_height(from, 300));
        at_each_event(|event, before, _, after| {
            if !heights.contains(event) {
                let sizes = |windows: &Windows| (windows.panel_height, windows.card_height);
                assert_eq!(sizes(before), sizes(after), "{event:?} from {before:?}");
            }
        });
    }

    #[test]
    fn every_command_but_an_opening_a_resize_or_the_shortcut_changes_the_windows() {
        at_each_event(|event, before, commands, _| {
            let mut windows = before.clone();
            for command in commands {
                let previous = windows.clone();
                windows.apply(command);
                // an opening gives the keyboard again or replaces the card, and a page may
                // give the same height twice
                if !matches!(
                    command,
                    Command::ShowPanel
                        | Command::ShowCard(_)
                        | Command::ResizePanel(_)
                        | Command::ResizeCard(_)
                        | Command::TakeShortcut(_)
                        | Command::TellShortcut
                ) {
                    assert_ne!(windows, previous, "{event:?} from {before:?}");
                }
            }
        });
    }

    #[test]
    fn nothing_moves_once_the_overlay_is_stopped() {
        at_each_event(|event, before, commands, _| {
            if before.stopped {
                assert_eq!(commands, [], "{event:?}");
            }
        });
    }
}
