//! What the overlay does at each event: the state of its windows and the commands that change
//! them.
//!
//! Two rules hold on the keyboard. [`Command::ShowPanel`] is the only command that gives it to
//! a window, and only a gesture of the player produces it: the shortcut, a click on the band
//! or an order of the notification-area icon. Hiding the panel is what gives the keyboard back
//! to the game.

use crate::page_message::PageMessage;
use crate::view::View;

/// What happens to the overlay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The player pressed the shortcut.
    ShortcutPressed,
    /// The page of a window sent a message.
    Page(PageMessage),
    /// The player chose an entry in the menu of the notification-area icon.
    Tray(TrayOrder),
    /// The backend no longer answers.
    BackendLost,
}

/// An order of the menu of the notification-area icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayOrder {
    /// Opens the settings of the overlay.
    OpenSettings,
    /// Stops the overlay.
    Stop,
}

/// What to do to the windows.
#[derive(Clone, Debug, PartialEq, Eq)]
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

/// The overlay. It starts folded, its hidden panel on [`View::Search`].
#[derive(Debug)]
pub struct Overlay {
    interface_url: String,
    state: State,
    /// The view loaded in the panel, kept while the overlay is folded.
    panel_view: View,
    /// Whether a card is shown, always false while the overlay is folded.
    card_shown: bool,
}

impl Overlay {
    /// The overlay of the backend whose interface is at `interface_url`
    /// (`http://127.0.0.1:8080/`).
    pub fn new(interface_url: &str) -> Overlay {
        Overlay {
            interface_url: interface_url.to_owned(),
            state: State::Folded,
            panel_view: View::Search,
            card_shown: false,
        }
    }

    /// The commands to apply, in their order, after `event`.
    pub fn handle(&mut self, event: Event) -> Vec<Command> {
        match (self.state, event) {
            (State::Stopped, _) => vec![],
            (_, Event::Tray(TrayOrder::Stop) | Event::BackendLost) => {
                self.state = State::Stopped;
                vec![Command::Stop]
            }
            (_, Event::Tray(TrayOrder::OpenSettings)) => {
                let mut commands = self.navigate(View::Settings);
                commands.extend(self.open());
                commands
            }
            (State::Folded, Event::ShortcutPressed | Event::Page(PageMessage::Toggle)) => {
                self.open()
            }
            // sent before the fold, and received after it
            (State::Folded, Event::Page(_)) => vec![],
            (
                State::Open,
                Event::ShortcutPressed | Event::Page(PageMessage::Toggle | PageMessage::Fold),
            ) => self.fold(),
            (State::Open, Event::Page(PageMessage::OpenCard(id))) => {
                self.card_shown = true;
                vec![Command::ShowCard(
                    View::Card(id).address(&self.interface_url),
                )]
            }
            (State::Open, Event::Page(PageMessage::CloseCard)) => self.close_card(),
            (State::Open, Event::Page(PageMessage::OpenSettings)) => self.navigate(View::Settings),
            (State::Open, Event::Page(PageMessage::OpenSearch)) => self.navigate(View::Search),
        }
    }

    /// Shows the panel, on a gesture of the player only: it takes the keyboard.
    fn open(&mut self) -> Vec<Command> {
        self.state = State::Open;
        vec![Command::ShowPanel]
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
    use super::{Command, Event, Overlay, TrayOrder};
    use crate::page_message::PageMessage;

    const SEARCH: &str = "http://127.0.0.1:8080/overlay.html#/panel";
    const SETTINGS: &str = "http://127.0.0.1:8080/overlay.html#/settings";
    const CARD_1: &str = "http://127.0.0.1:8080/overlay.html#/card/%2FEikar%231";
    const CARD_2: &str = "http://127.0.0.1:8080/overlay.html#/card/%2FEikar%232";

    const SHORTCUT: Event = Event::ShortcutPressed;
    const TOGGLE: Event = Event::Page(PageMessage::Toggle);
    const FOLD: Event = Event::Page(PageMessage::Fold);
    const CLOSE_CARD: Event = Event::Page(PageMessage::CloseCard);
    const OPEN_SETTINGS: Event = Event::Page(PageMessage::OpenSettings);
    const OPEN_SEARCH: Event = Event::Page(PageMessage::OpenSearch);
    const TRAY_SETTINGS: Event = Event::Tray(TrayOrder::OpenSettings);
    const TRAY_STOP: Event = Event::Tray(TrayOrder::Stop);

    fn open_card(id: &str) -> Event {
        Event::Page(PageMessage::OpenCard(id.to_owned()))
    }

    fn navigate(address: &str) -> Command {
        Command::NavigatePanel(address.to_owned())
    }

    fn show_card(address: &str) -> Command {
        Command::ShowCard(address.to_owned())
    }

    fn started() -> Overlay {
        Overlay::new("http://127.0.0.1:8080/")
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
    fn closing_a_card_when_none_is_shown_does_nothing() {
        assert_eq!(last_commands(&[SHORTCUT, CLOSE_CARD]), []);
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
    fn a_stopped_overlay_does_nothing_more() {
        for event in [SHORTCUT, TRAY_SETTINGS, TRAY_STOP, Event::BackendLost] {
            assert_eq!(last_commands(&[TRAY_STOP, event]), []);
        }
    }

    /// Every event, with two cards.
    fn every_event() -> [Event; 11] {
        [
            SHORTCUT,
            TOGGLE,
            FOLD,
            open_card("/Eikar#1"),
            open_card("/Eikar#2"),
            CLOSE_CARD,
            OPEN_SETTINGS,
            OPEN_SEARCH,
            TRAY_SETTINGS,
            TRAY_STOP,
            Event::BackendLost,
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

    /// A window of the overlay that can be given the keyboard.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Surface {
        Panel,
    }

    /// The window that `command` gives the keyboard to. Every command is listed, so that a new
    /// one has to say it.
    fn keyboard_given_to(command: &Command) -> Option<Surface> {
        match command {
            Command::ShowPanel => Some(Surface::Panel),
            Command::HidePanel
            | Command::NavigatePanel(_)
            | Command::ShowCard(_)
            | Command::CloseCard
            | Command::Stop => None,
        }
    }

    /// The windows, as the commands leave them.
    #[derive(Clone, Debug, PartialEq)]
    struct Windows {
        panel_shown: bool,
        panel_address: String,
        card: Option<String>,
        /// The window that has the keyboard, the game when there is none.
        keyboard: Option<Surface>,
        stopped: bool,
    }

    impl Windows {
        fn at_start() -> Windows {
            Windows {
                panel_shown: false,
                panel_address: SEARCH.to_owned(),
                card: None,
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
            let keyboard = after.panel_shown.then_some(Surface::Panel);
            assert_eq!(after.keyboard, keyboard, "{event:?} from {before:?}");
        });
    }

    #[test]
    fn folding_always_gives_the_keyboard_back_to_the_game() {
        at_each_event(|event, before, _, after| {
            let open = before.panel_shown && !before.stopped;
            if open && [SHORTCUT, TOGGLE, FOLD].contains(event) {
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
    fn every_command_but_an_opening_changes_the_windows() {
        at_each_event(|event, before, commands, _| {
            let mut windows = before.clone();
            for command in commands {
                let previous = windows.clone();
                windows.apply(command);
                if !matches!(command, Command::ShowPanel | Command::ShowCard(_)) {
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
