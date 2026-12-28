//! What the overlay does at each event: the state of its windows and the commands that change
//! them.
//!
//! These rules hold on the keyboard. [`Command::ShowPanel`] is the only command that gives it to
//! a window, and only a gesture of the player produces it: the shortcut, a click on the band
//! or the order "open the settings" of the notification-area icon. Hiding the panel is what gives
//! the keyboard back to the game. The panel hides by itself once the player goes back to the game.
//! A pinned card stays then: it is frozen. The clicks on it go to the game, and none gives it the
//! keyboard.

use std::collections::BTreeSet;
use std::num::NonZeroUsize;

use d2r_app::settings::overlay_place::OverlayPlace;
use d2r_app::settings::overlay_shortcut::OverlayShortcut;
use d2r_server::overlay_link::STOPPED_FROM_PANEL;
pub use d2r_server::overlay_link::TrayOrder;

use crate::page_message::{CopyKey, PageMessage};
use crate::placement::{Place, Places};
use crate::view::{CardItem, View};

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
    /// The backend says how many cards can be open at once.
    CardLimit(NonZeroUsize),
    /// The backend no longer answers.
    BackendLost,
    /// The panel is asked to close, by Alt + F4 or by another program.
    PanelClosed,
    /// The shortcut of the settings, given again at each reading of the settings.
    ShortcutChosen(OverlayShortcut),
    /// The place of the settings on the top edge of the screen, given again at each reading of
    /// the settings.
    PlaceChosen(OverlayPlace),
}

/// The window in the foreground, as far as the overlay needs to know it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Foreground {
    /// A window of the overlay.
    Overlay,
    /// The window of the game.
    Game,
    /// A window of another application.
    Other,
    /// None, for an instant while it changes.
    None,
}

/// The number of a card, given at its opening and never given again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardId(pub(crate) u32);

/// A window of the overlay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Window {
    /// The folded overlay.
    Band,
    /// The search or the settings.
    Panel,
    /// The list of the copies of a row of the search.
    Copies,
    /// The card of an item.
    Card(CardId),
}

/// Why the overlay stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopCause {
    /// The player asked for it in the panel.
    AskedInPanel,
    /// The band could not be created: nothing of the overlay would be seen.
    BandFailed,
    /// Anything else: an order of the application, the loss of the backend, a window closed from
    /// outside.
    Other,
}

impl StopCause {
    /// The code that the process ends with, read by the application that started it.
    pub(crate) fn exit_code(self) -> u8 {
        match self {
            StopCause::AskedInPanel => STOPPED_FROM_PANEL,
            StopCause::BandFailed => 1,
            StopCause::Other => 0,
        }
    }
}

/// What to do to the windows.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// Shows the panel, if it is hidden, and gives it the keyboard.
    ShowPanel,
    /// Hides the panel, which gives the keyboard back to the game.
    HidePanel,
    /// Moves the panel alone, without giving it the keyboard: the distances from the left side and
    /// from the top of the screen, in logical pixels.
    MovePanel(f64, f64),
    /// Loads this address in the panel, without giving it the keyboard.
    NavigatePanel(String),
    /// Creates the window of a card, without giving it the keyboard.
    ShowCard {
        /// The number of the card.
        card: CardId,
        /// What its page loads.
        address: String,
        /// Where it opens, at its height until its page gives that of its content.
        place: Place,
    },
    /// Loads this address in a card, without giving it the keyboard.
    NavigateCard(CardId, String),
    /// Puts the window of a card above the other ones, without giving it the keyboard.
    RaiseCard(CardId),
    /// Moves the window of a card: the distances from the left side and from the top of the
    /// screen, in logical pixels.
    MoveCard(CardId, f64, f64),
    /// Leaves the clicks on a card to the window under it, the game. Its page receives neither the
    /// mouse nor the keyboard.
    FreezeCard(CardId),
    /// Gives the clicks on a card back to its page, with the keyboard.
    UnfreezeCard(CardId),
    /// Closes the window of a card.
    CloseCard(CardId),
    /// Creates the window of the list of the copies, without giving it the keyboard.
    ShowCopies {
        /// What its page loads.
        address: String,
        /// Where it opens, at its largest height.
        place: Place,
    },
    /// Loads this address in the list of the copies, without giving it the keyboard.
    NavigateCopies(String),
    /// Puts the list of the copies above the other windows, without giving it the keyboard.
    RaiseCopies,
    /// Moves the window of the list of the copies: the distances from the left side and from the
    /// top of the screen, in logical pixels.
    MoveCopies(f64, f64),
    /// Closes the window of the list of the copies.
    CloseCopies,
    /// Gives the list of the copies this height, in logical pixels.
    ResizeCopies(f64),
    /// Gives the panel this height, in logical pixels. A hidden panel stays hidden.
    ResizePanel(f64),
    /// Gives the window of a card this height, in logical pixels.
    ResizeCard(CardId, f64),
    /// Gives the window of a pair this height, in logical pixels, and the width of a pair.
    ResizePair(CardId, f64),
    /// Listens to this shortcut in place of the former one, if the system gives it.
    TakeShortcut(OverlayShortcut),
    /// Puts the band, its button and the panel at this place of the top edge of the screen. The
    /// cards that follow the panel then get commands of their own.
    TakePlace(OverlayPlace),
    /// Shows the band and its button for the first time, without giving them the keyboard.
    ShowBand,
    /// Tells the page of the panel which shortcut the overlay listens to.
    TellShortcut,
    /// Tells the page of the panel that the row of this key has no card any more.
    TellCardClosed(String),
    /// Tells the page of the panel that this pair is closed.
    TellPairClosed(CardItem),
    /// Tells the page of the panel that the list of the copies no longer shows the row of this key.
    TellCopiesClosed(String),
    /// Tells the page of the list of the copies which key the player pressed in the panel for it.
    TellCopyKey(CopyKey),
    /// Tells the page of this window, the band or a card, whether the panel is open.
    TellPanel(Window, bool),
    /// Tells the page of this window, the band, a card or the list of the copies, the opacity to show
    /// at once, in percent.
    TellOpacity(Window, i32),
    /// Asks the backend for the settings at once, without waiting for the next reading.
    ReadSettings,
    /// Closes every window and ends the process.
    Stop(StopCause),
}

/// Where the overlay is.
#[derive(Clone, Copy, Debug)]
enum State {
    /// Nothing is shown: the settings have not said the place yet.
    Unplaced,
    /// The band, with the pinned cards.
    Folded,
    /// The panel is shown, with or without cards.
    Open,
    /// The windows are being closed: no event changes anything any more.
    Stopped,
}

/// What the looks at the foreground said since the last opening of the panel.
#[derive(Clone, Copy, Debug)]
enum Held {
    /// The overlay has not had the foreground yet: Windows gives it late, or refused it.
    NotYet,
    /// The overlay had it, and the game has not taken it back.
    Yes,
    /// The game has had it for one look: it may be for an instant.
    Doubtful,
}

/// How many cards can be open at once until the backend says it: the default value of the
/// setting `maxFloatingCards`.
const CARD_LIMIT: usize = 10;

/// The overlay. Nothing of it is shown until the settings say its place. It is then folded, its
/// hidden panel on [`View::Search`].
#[derive(Debug)]
pub struct Overlay {
    interface_url: String,
    state: State,
    /// The view loaded in the panel, kept while the overlay is folded.
    panel_view: View,
    /// Whether the open panel holds the foreground.
    foreground: Held,
    /// The height of the content of the panel, in logical pixels, once its page has given it.
    panel_content: Option<f64>,
    /// The cards shown, the oldest one first.
    cards: Vec<Card>,
    /// The list of the copies shown, only while the panel is open.
    copies: Option<Copies>,
    /// How many cards can be open at once.
    card_limit: usize,
    /// The number of the next card.
    next_card: u32,
    /// Where the setting and the screen put the windows.
    home: Places,
    /// The same, with the panel where it is now: elsewhere while the list of the copies or a pair
    /// needs it.
    places: Places,
}

/// The list of the copies shown.
#[derive(Debug)]
struct Copies {
    /// The key of the row of the search whose copies it lists.
    key: String,
    place: Place,
}

/// A card shown.
#[derive(Debug)]
struct Card {
    id: CardId,
    /// The row of the search that it shows, or one of its copies.
    item: CardItem,
    /// Whether it stays when the panel folds.
    pinned: bool,
    place: Place,
    /// The height of its content, in logical pixels, once its page has given it.
    content: Option<f64>,
    /// Where it was when the player grabbed it, none out of a move.
    grabbed: Option<Place>,
    /// Whether the player has moved it: it then stays there, whatever item it shows.
    moved: bool,
    /// The top of its last place beside the panel, until its page gives a height. Its former height
    /// may have kept it higher.
    top_beside_panel: Option<f64>,
}

impl Card {
    /// The address of its page, on the backend whose interface is at `interface_url`.
    fn address(&self, interface_url: &str) -> String {
        View::Card {
            item: self.item.clone(),
            pinned: self.pinned,
        }
        .address(interface_url)
    }

    /// Whether it goes where a new card would open when the windows around it change: neither
    /// pinned, nor moved by the player.
    fn is_loose(&self) -> bool {
        !self.pinned && !self.moved
    }

    /// Whether it is a pinned pair, two cards wide, that the panel of `places` covers.
    fn is_pair_under(&self, places: &Places) -> bool {
        let stays = self.pinned && !self.moved;
        stays && places.is_wide(self.place.width) && self.place.overlaps(places.panel)
    }

    /// Takes the place `to`: moves the window unless its corner is there already.
    fn go_to(&mut self, to: Place) -> Vec<Command> {
        let from = std::mem::replace(&mut self.place, to);
        if (from.left, from.top) == (to.left, to.top) {
            vec![]
        } else {
            vec![Command::MoveCard(self.id, to.left, to.top)]
        }
    }
}

/// The width of the window that shows `item` on the screen of `places`.
fn width_of(item: &CardItem, places: &Places) -> f64 {
    if item.with.is_some() {
        places.pair_width()
    } else {
        places.card.width
    }
}

impl Overlay {
    /// The overlay of the backend whose interface is at `interface_url`
    /// (`http://127.0.0.1:8080/`). Its windows start at `places`. The panel and the list of the copies
    /// never grow higher, and a card never higher than the screen under the band.
    pub fn new(interface_url: &str, places: &Places) -> Overlay {
        Overlay {
            interface_url: interface_url.to_owned(),
            state: State::Unplaced,
            panel_view: View::Search,
            foreground: Held::NotYet,
            panel_content: None,
            cards: vec![],
            copies: None,
            card_limit: CARD_LIMIT,
            next_card: 0,
            home: *places,
            places: *places,
        }
    }

    /// The overlay goes to `places`, on another screen or elsewhere on the same one: the panel never
    /// grows higher than there, nor a card higher than this screen lets it. The cards already open keep their place until
    /// [`Overlay::bring_cards`] or [`Overlay::arrange`]. Gives the height that the panel takes there, none while its page
    /// has not given that of its content.
    pub(crate) fn fit(&mut self, places: &Places) -> Option<f64> {
        self.home = *places;
        self.places = *places;
        self.panel_content
            .map(|height| height.min(places.panel.height))
    }

    /// The place of each open card on the screen that the overlay has just gone to
    /// ([`Overlay::fit`]): the same one, unless the card would leave the screen. A card takes the
    /// height of its content there, or that of a new card while its page has not given it.
    pub(crate) fn bring_cards(&mut self) -> Vec<(CardId, Place)> {
        let places = self.places;
        let highest = places.highest_card();
        for card in &mut self.cards {
            let sized = Place {
                width: width_of(&card.item, &places),
                height: card
                    .content
                    .map_or(places.card.height, |height| height.min(highest)),
                ..card.place
            };
            card.place = places.moved(sized, 0, 0);
        }
        // the caller moves the cards, then the panel
        self.make_way_for_pairs();
        let cards = self.cards.iter().map(|card| (card.id, card.place));
        cards.collect()
    }

    /// The corner of the panel once the cards are brought to another screen, when a pinned pair keeps
    /// it away from the place that [`Overlay::fit`] has given it.
    pub(crate) fn panel_away(&self) -> Option<(f64, f64)> {
        let Place { left, top, .. } = self.places.panel;
        (left != self.home.panel.left).then_some((left, top))
    }

    /// The commands to apply, in their order, after `event`.
    pub fn handle(&mut self, event: Event) -> Vec<Command> {
        match (self.state, event) {
            (State::Stopped, _) => vec![],
            // no key reaches a hidden panel: only another program can close it
            (_, Event::Page(Window::Panel, PageMessage::Quit))
            | (State::Open, Event::PanelClosed) => self.stop(StopCause::AskedInPanel),
            (_, Event::Tray(TrayOrder::Stop) | Event::BackendLost | Event::PanelClosed) => {
                self.stop(StopCause::Other)
            }
            // not kept for later: the panel would take the keyboard without a gesture
            (State::Unplaced, Event::ShortcutPressed | Event::Tray(TrayOrder::OpenSettings)) => {
                tracing::info!("Opening of the overlay ignored: its place is not known yet");
                vec![]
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
                | Event::Page(Window::Panel, PageMessage::Fold),
            ) => self.fold(),
            (
                State::Open,
                Event::Page(Window::Panel | Window::Copies, PageMessage::OpenCard(item)),
            ) => self.open_card(item),
            (State::Open, Event::Page(Window::Panel, PageMessage::OpenCopies(key))) => {
                self.open_copies(key)
            }
            // sent before the fold and received after it: the page already marks this row
            (State::Folded, Event::Page(Window::Panel, PageMessage::OpenCopies(key))) => {
                vec![Command::TellCopiesClosed(key)]
            }
            // the list never folds the overlay: its "escape" may come once it is closed
            (_, Event::Page(Window::Panel | Window::Copies, PageMessage::CloseCopies))
            | (_, Event::Page(Window::Copies, PageMessage::Escape)) => self.close_copies_alone(),
            (State::Open, Event::Page(Window::Panel, PageMessage::Escape)) => self.escape(),
            (_, Event::Page(Window::Panel, PageMessage::CopyKey(key))) => {
                // a list already closed takes no key
                let list = self.copies.iter();
                list.map(|_| Command::TellCopyKey(key)).collect()
            }
            (_, Event::Page(Window::Copies, PageMessage::ContentHeight(height))) => {
                let height = f64::from(height.get()).min(self.places.card.height);
                // a list already closed keeps no height
                let list = self.copies.iter();
                list.map(|_| Command::ResizeCopies(height)).collect()
            }
            (State::Open, Event::Page(Window::Panel, PageMessage::CloseCards)) => {
                let mut commands = self.close_unpinned();
                commands.extend(self.leave_room_of_closed());
                commands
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
                self.panel_content = Some(height);
                vec![Command::ResizePanel(height.min(self.places.panel.height))]
            }
            (_, Event::Page(Window::Card(id), message)) => self.card_asks(id, message),
            (State::Open, Event::Foreground(foreground)) => self.look_at(foreground),
            (_, Event::CardLimit(limit)) => {
                self.card_limit = limit.get();
                vec![]
            }
            // looked at before the fold
            (_, Event::Foreground(_)) => vec![],
            (_, Event::ShortcutChosen(shortcut)) => vec![Command::TakeShortcut(shortcut)],
            (State::Unplaced, Event::PlaceChosen(place)) => {
                self.state = State::Folded;
                vec![Command::TakePlace(place), Command::ShowBand]
            }
            (_, Event::PlaceChosen(place)) => vec![Command::TakePlace(place)],
            (_, Event::Page(Window::Panel, PageMessage::AskShortcut)) => {
                vec![Command::TellShortcut]
            }
            (_, Event::Page(Window::Band, PageMessage::AskPanel)) => {
                vec![self.tell_panel(Window::Band)]
            }
            // folded too: the answer to a save may come after the fold
            (_, Event::Page(Window::Panel, PageMessage::SettingsSaved)) => {
                vec![Command::ReadSettings]
            }
            (_, Event::Page(Window::Panel, PageMessage::Opacity(percent))) => {
                self.tell_opacity(percent)
            }
            // sent for another window, or sent before the fold and received after it
            (_, Event::Page(..)) => vec![],
        }
    }

    /// Stops the overlay for `cause`: no event changes anything any more.
    fn stop(&mut self, cause: StopCause) -> Vec<Command> {
        self.state = State::Stopped;
        vec![Command::Stop(cause)]
    }

    /// Shows the panel, on a gesture of the player only: it takes the keyboard.
    fn open(&mut self) -> Vec<Command> {
        self.foreground = Held::NotYet;
        if matches!(self.state, State::Open) {
            return vec![Command::ShowPanel];
        }
        self.state = State::Open;
        let unfrozen = self.cards.iter().map(|card| Command::UnfreezeCard(card.id));
        let mut commands: Vec<Command> = unfrozen.collect();
        commands.push(Command::ShowPanel);
        commands.extend(self.tell_panel_to_all());
        commands
    }

    /// Tells the page of `window` whether the panel is open.
    fn tell_panel(&self, window: Window) -> Command {
        Command::TellPanel(window, matches!(self.state, State::Open))
    }

    /// Tells the page of the band and that of each card whether the panel is open.
    fn tell_panel_to_all(&self) -> impl Iterator<Item = Command> {
        self.band_and_cards().map(|window| self.tell_panel(window))
    }

    /// Tells the opacity `percent` to every page but that of the panel, which shows it already. The
    /// overlay keeps nothing of it: the page of the panel saves the setting itself.
    fn tell_opacity(&self, percent: i32) -> Vec<Command> {
        let list = self.copies.iter().map(|_| Window::Copies);
        let pages = self.band_and_cards().chain(list);
        pages
            .map(|window| Command::TellOpacity(window, percent))
            .collect()
    }

    fn band_and_cards(&self) -> impl Iterator<Item = Window> {
        let cards = self.cards.iter().map(|card| Window::Card(card.id));
        std::iter::once(Window::Band).chain(cards)
    }

    /// Folds the open panel once the game has had the foreground for two looks in a row, after
    /// the overlay had it: the panel would take the clicks meant for the game. Another
    /// application leaves the panel open.
    fn look_at(&mut self, foreground: Foreground) -> Vec<Command> {
        self.foreground = match (foreground, self.foreground) {
            (Foreground::Overlay, _) => Held::Yes,
            (Foreground::Game, Held::Yes) => Held::Doubtful,
            (Foreground::Game, Held::Doubtful) => return self.fold(),
            // the two looks at the game have to be in a row
            (Foreground::Other, Held::Doubtful) => Held::Yes,
            (_, held) => held,
        };
        vec![]
    }

    /// Closes the list of the copies and the cards that are not pinned, freezes the other cards,
    /// then hides the panel. The panel keeps its view for the next opening.
    fn fold(&mut self) -> Vec<Command> {
        self.state = State::Folded;
        let mut commands = self.close_copies();
        for card in self.cards.iter_mut().filter(|card| card.pinned) {
            card.grabbed = None;
            // the clicks on it are for the game, and none may give it the keyboard
            commands.push(Command::FreezeCard(card.id));
        }
        commands.extend(self.close_unpinned());
        commands.push(Command::HidePanel);
        // once it is hidden: the player does not see it move
        commands.extend(self.make_way_for_pairs());
        commands.extend(self.tell_panel_to_all());
        commands
    }

    /// Does what Escape does in the panel or in a card: closes the list of the copies, or folds the
    /// overlay without one.
    fn escape(&mut self) -> Vec<Command> {
        if self.copies.is_some() {
            self.close_copies_alone()
        } else {
            self.fold()
        }
    }

    /// Opens the card of `item`, which stays the only one that is not pinned. A card already open
    /// goes above the others: a row and each of its copies have their own card. A new one takes the
    /// window of the card not pinned that was opened last. The other cards not pinned close. Beyond
    /// the limit, the oldest cards close, even pinned. The card stands where a new one would open,
    /// unless it is pinned or the player has moved it.
    fn open_card(&mut self, item: CardItem) -> Vec<Command> {
        let others = |card: &mut Card| !card.pinned && card.item != item;
        let mut others: Vec<Card> = self.cards.extract_if(.., others).collect();
        if let Some(card) = self.cards.iter().find(|card| card.item == item) {
            let mut commands = vec![Command::RaiseCard(card.id)];
            commands.extend(self.arrange(None));
            commands.extend(self.close(others));
            return commands;
        }
        let replaced = others.pop();
        let windows = others.iter().map(|card| Command::CloseCard(card.id));
        let mut commands: Vec<Command> = windows.collect();
        let mut closed: Vec<CardItem> = others.into_iter().map(|card| card.item).collect();
        while self.cards.len() >= self.card_limit {
            tracing::info!(
                "Oldest card closed: at most {} cards are open",
                self.card_limit
            );
            let oldest = self.cards.remove(0);
            commands.push(Command::CloseCard(oldest.id));
            closed.push(oldest.item);
        }
        let width = width_of(&item, &self.places);
        if let Some(mut card) = replaced {
            closed.push(std::mem::replace(&mut card.item, item));
            card.grabbed = None;
            commands.push(Command::RaiseCard(card.id));
            commands.push(Command::NavigateCard(
                card.id,
                card.address(&self.interface_url),
            ));
            let former = std::mem::replace(&mut card.place.width, width);
            let resized = (former != width).then(|| self.resize(card.id, card.place));
            if card.moved && resized.is_some() {
                // it stays there, unless it covers the panel with its new width: it then goes where
                // a new window opens
                let inside = self.places.moved(card.place, 0, 0);
                card.moved = !inside.overlaps(self.places.panel);
                if card.moved {
                    commands.extend(card.go_to(inside));
                }
            }
            self.cards.push(card);
            commands.extend(self.arrange(None));
            commands.extend(resized);
        } else {
            commands.extend(self.arrange(Some(width)));
            let list = self.copies.as_ref().map(|copies| copies.place);
            let mut open = self.places_of_cards();
            open.extend(list);
            let card = Card {
                id: CardId(self.next_card),
                item,
                pinned: false,
                place: self.places.next_place(width, &open, list),
                content: None,
                grabbed: None,
                moved: false,
                top_beside_panel: None,
            };
            self.next_card += 1;
            commands.push(Command::ShowCard {
                card: card.id,
                address: card.address(&self.interface_url),
                place: card.place,
            });
            self.cards.push(card);
        }
        // the new card, or another one, may show the same row
        commands.extend(self.tell_closed(closed.into_iter()));
        commands
    }

    /// Moves each card that `leaves` its place to where a new one would open now, beside the other
    /// cards and the list of the copies. The pinned ones choose first. A card too high for this place
    /// stays higher, just enough to be whole inside the screen.
    fn place_again(&mut self, leaves: impl Fn(&Card) -> bool) -> Vec<Command> {
        let list = self.copies.as_ref().map(|copies| copies.place);
        let cards = self.cards.iter_mut();
        let (mut leaving, staying): (Vec<_>, Vec<_>) = cards.partition(|card| leaves(card));
        leaving.sort_by_key(|card| !card.pinned);
        let mut open: Vec<Place> = staying.iter().map(|card| card.place).collect();
        open.extend(list);
        let mut commands = vec![];
        for card in leaving {
            let next = self.places.next_place(card.place.width, &open, list);
            let Place { left, top, .. } = next;
            card.top_beside_panel = Some(top);
            let there = Place {
                left,
                top,
                ..card.place
            };
            commands.extend(card.go_to(self.places.moved(there, 0, 0)));
            open.push(card.place);
        }
        commands
    }

    /// Lists the copies of the row `key`. A click on the row or on its count of copies calls it, and
    /// so does Enter on the row. The list closes when it shows this row already. Otherwise, it
    /// shows this row in its window. The list opens against the panel: only a card moved by the player
    /// keeps its place there. A pinned card in the way goes beside the list, and so does any card
    /// that is not pinned.
    fn open_copies(&mut self, key: String) -> Vec<Command> {
        let address = View::Copies(key.clone()).address(&self.interface_url);
        match &mut self.copies {
            Some(copies) if copies.key == key => self.close_copies_alone(),
            Some(copies) => {
                let left = std::mem::replace(&mut copies.key, key);
                vec![
                    Command::RaiseCopies,
                    Command::NavigateCopies(address),
                    Command::TellCopiesClosed(left),
                ]
            }
            None => {
                let (moved, place) = self.make_room(None);
                self.copies = Some(Copies { key, place });
                let mut commands = Vec::from_iter(moved);
                commands.push(Command::ShowCopies { address, place });
                commands.extend(self.place_beside(place));
                commands
            }
        }
    }

    /// Puts the panel where the list of the copies has room for itself and the cards, the one of the
    /// width `coming` included ([`Places::with_room`]). Gives the command that moves the panel, if it
    /// moves, and the place of the list.
    fn make_room(&mut self, coming: Option<f64>) -> (Option<Command>, Place) {
        let (moved, pinned, loose) = self.around_panel(coming);
        let (places, list) = self.home.with_room(&moved, &pinned, &loose);
        (self.move_panel(places), list)
    }

    /// The places without a list of the copies, with the panel where the pairs have room, the window
    /// `coming` too ([`Places::with_pairs`]).
    fn places_beside_pairs(&self, coming: Option<f64>) -> Places {
        let (moved, pinned, loose) = self.around_panel(coming);
        self.home.with_pairs(&moved, &pinned, &loose)
    }

    /// The places of the cards that the player has moved, those of the other pinned cards, then the
    /// widths of the cards that go where there is room, `coming` being that of the next one.
    fn around_panel(&self, coming: Option<f64>) -> (Vec<Place>, Vec<Place>, Vec<f64>) {
        let places_of = |wanted: fn(&Card) -> bool| -> Vec<Place> {
            let cards = self.cards.iter().filter(|card| wanted(card));
            cards.map(|card| card.place).collect()
        };
        let moved = places_of(|card| card.moved);
        let pinned = places_of(|card| card.pinned && !card.moved);
        let loose = places_of(Card::is_loose);
        let widths = loose.iter().map(|card| card.width).chain(coming);
        (moved, pinned, widths.collect())
    }

    /// Brings the panel back once a card is closed, as near its place as the pairs still open let it
    /// be. The card that is neither pinned nor moved by the player follows it. While the list of the
    /// copies is open, the panel stays beside it.
    pub(crate) fn leave_room_of_closed(&mut self) -> Vec<Command> {
        if self.copies.is_some() {
            return vec![];
        }
        let mut commands = self.make_way_for_pairs();
        if !commands.is_empty() {
            commands.extend(self.place_again(Card::is_loose));
        }
        commands
    }

    /// Puts the panel, without a list of the copies, where the pairs still open have their room
    /// ([`Places::with_pairs`]). A pinned pair that it cannot avoid goes beside it.
    fn make_way_for_pairs(&mut self) -> Vec<Command> {
        let places = self.places_beside_pairs(None);
        let mut commands = Vec::from_iter(self.move_panel(places));
        commands.extend(self.place_again(|card| card.is_pair_under(&places)));
        commands
    }

    /// Puts the panel at its place in `places`. Gives the command that moves it, none when it is
    /// there already. The cards stay where they are.
    fn move_panel(&mut self, places: Places) -> Option<Command> {
        let from = std::mem::replace(&mut self.places, places).panel;
        let Place { left, top, .. } = places.panel;
        (from.left != left).then_some(Command::MovePanel(left, top))
    }

    /// Puts each card where it goes beside the list of the copies, which is at `list`: those that are
    /// neither pinned nor moved by the player, and a pinned one that the list would cover. A pinned
    /// pair that the panel covers goes there too.
    fn place_beside(&mut self, list: Place) -> Vec<Command> {
        let places = self.places;
        self.place_again(|card| {
            let under_list = !card.moved && card.place.overlaps(list);
            card.is_loose() || under_list || card.is_pair_under(&places)
        })
    }

    /// Puts the panel, the list of the copies and the cards where they go now, before the opening of a
    /// window of the width `coming`, if there is one. Without a list, the panel only makes room for
    /// the pairs, and only the card that is neither pinned nor moved by the player goes to its place,
    /// against the panel.
    pub(crate) fn arrange(&mut self, coming: Option<f64>) -> Vec<Command> {
        let Some(mut copies) = self.copies.take() else {
            let places = self.places_beside_pairs(coming);
            let mut commands = Vec::from_iter(self.move_panel(places));
            commands
                .extend(self.place_again(|card| card.is_loose() || card.is_pair_under(&places)));
            return commands;
        };
        let (moved, place) = self.make_room(coming);
        let mut commands = Vec::from_iter(moved);
        if copies.place != place {
            commands.push(Command::MoveCopies(place.left, place.top));
        }
        copies.place = place;
        self.copies = Some(copies);
        commands.extend(self.place_beside(place));
        commands
    }

    /// Closes the list of the copies while the panel stays open: the panel comes back to its place,
    /// or to the one that a pair needs, and the card that is neither pinned nor moved by the player
    /// comes back against it.
    pub(crate) fn close_copies_alone(&mut self) -> Vec<Command> {
        let mut commands = self.close_copies();
        commands.extend(self.arrange(None));
        commands
    }

    /// Closes the list of the copies, if it is open.
    fn close_copies(&mut self) -> Vec<Command> {
        let closed = self.copies.take().into_iter();
        let commands = |copies: Copies| {
            let told = Command::TellCopiesClosed(copies.key);
            [Command::CloseCopies, told]
        };
        closed.flat_map(commands).collect()
    }

    fn places_of_cards(&self) -> Vec<Place> {
        self.cards.iter().map(|card| card.place).collect()
    }

    /// Closes the cards that are not pinned, the oldest one first. The panel stays as it is.
    fn close_unpinned(&mut self) -> Vec<Command> {
        let closed = self.cards.extract_if(.., |card| !card.pinned).collect();
        self.close(closed)
    }

    /// Closes the windows of the cards `closed`, which are no longer among the cards shown.
    fn close(&self, closed: Vec<Card>) -> Vec<Command> {
        let windows = closed.iter().map(|card| Command::CloseCard(card.id));
        let mut commands: Vec<Command> = windows.collect();
        commands.extend(self.tell_closed(closed.into_iter().map(|card| card.item)));
        commands
    }

    /// Tells the page of the panel which rows have no card any more, then each pair, among the
    /// `closed` ones. A row still has a card while one shows it or one of its copies. A pair does not
    /// count for its row.
    fn tell_closed(&self, closed: impl Iterator<Item = CardItem>) -> impl Iterator<Item = Command> {
        let (pairs, rows): (Vec<_>, Vec<_>) = closed.partition(|item| item.with.is_some());
        let rows: BTreeSet<String> = rows
            .into_iter()
            .map(|item| item.key)
            .filter(|key| self.is_without_card(key))
            .collect();
        let pairs = pairs.into_iter().map(Command::TellPairClosed);
        rows.into_iter().map(Command::TellCardClosed).chain(pairs)
    }

    fn is_without_card(&self, key: &str) -> bool {
        let mut items = self.cards.iter().map(|card| &card.item);
        !items.any(|item| item.key == key && item.with.is_none())
    }

    /// What the page of the card `id` asks for itself. A card already closed asks for nothing.
    fn card_asks(&mut self, id: CardId, message: PageMessage) -> Vec<Command> {
        let Some(index) = self.cards.iter().position(|card| card.id == id) else {
            return vec![];
        };
        let card = &mut self.cards[index];
        match (self.state, message) {
            // sent before the fold and received after it, "unpin" closes the card like the fold
            (_, PageMessage::CloseCard) | (State::Folded, PageMessage::UnpinCard) => {
                let closed = self.cards.remove(index);
                let mut commands = self.close(vec![closed]);
                commands.extend(self.leave_room_of_closed());
                commands
            }
            (State::Open, PageMessage::Escape) => self.escape(),
            (State::Open, PageMessage::PinCard) => self.pin(index, true),
            (State::Open, PageMessage::UnpinCard) => self.pin(index, false),
            (State::Open, PageMessage::GrabCard) => {
                card.grabbed = Some(card.place);
                vec![Command::RaiseCard(id)]
            }
            (State::Open, PageMessage::MoveCard(x, y)) => {
                let Some(Place { left, top, .. }) = card.grabbed else {
                    return vec![];
                };
                let from = Place {
                    left,
                    top,
                    ..card.place
                };
                let to = self.places.moved(from, x, y);
                let commands = card.go_to(to);
                card.moved |= !commands.is_empty();
                commands
            }
            (_, PageMessage::AskPanel) => vec![self.tell_panel(Window::Card(id))],
            (_, PageMessage::ContentHeight(height)) => {
                let height = f64::from(height.get());
                card.content = Some(height);
                let top = card.top_beside_panel.take().filter(|_| card.is_loose());
                let from = Place {
                    top: top.unwrap_or(card.place.top),
                    ..card.place
                };
                let to = self.places.resized(from, height);
                let mut commands = card.go_to(to);
                commands.push(self.resize(id, to));
                commands
            }
            _ => vec![],
        }
    }

    /// The command that gives the window of the card `id` the size of `place`.
    fn resize(&self, id: CardId, place: Place) -> Command {
        if self.places.is_wide(place.width) {
            Command::ResizePair(id, place.height)
        } else {
            Command::ResizeCard(id, place.height)
        }
    }

    /// Pins the card at `index`, or unpins it: its page learns it by its address.
    fn pin(&mut self, index: usize, pinned: bool) -> Vec<Command> {
        let card = &mut self.cards[index];
        if card.pinned == pinned {
            return vec![];
        }
        card.pinned = pinned;
        let address = card.address(&self.interface_url);
        vec![Command::NavigateCard(card.id, address)]
    }

    /// The band could not be created: no event changes anything any more. Gives why the overlay
    /// stops.
    pub(crate) fn band_failed(&mut self) -> StopCause {
        self.state = State::Stopped;
        StopCause::BandFailed
    }

    /// Forgets the card `id`, whose window could not be created or changed: its row can be
    /// chosen again. Gives the command that tells it to the page of the panel, none while the row
    /// has another card.
    pub(crate) fn forget(&mut self, id: CardId) -> Option<Command> {
        let index = self.cards.iter().position(|card| card.id == id)?;
        let forgotten = self.cards.remove(index).item;
        self.tell_closed(std::iter::once(forgotten)).next()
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
    use std::num::{NonZeroU32, NonZeroUsize};

    use d2r_app::settings::overlay_place::OverlayPlace;
    use d2r_app::settings::overlay_shortcut::OverlayShortcut;
    use d2r_app::testing::log_capture::captured;
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{CardId, Command, Event, Foreground, Overlay, StopCause, TrayOrder, Window};
    use crate::page_message::{CopyKey, PageMessage};
    use crate::placement::{Place, Places, Screen};
    use crate::view::{CardItem, View};

    const INTERFACE: &str = "http://127.0.0.1:8080/";
    const SEARCH: &str = "http://127.0.0.1:8080/overlay.html#/panel";
    const SETTINGS: &str = "http://127.0.0.1:8080/overlay.html#/settings";
    const CARD_1: &str = "http://127.0.0.1:8080/overlay.html#/card/%2FEikar%231";
    const CARD_2: &str = "http://127.0.0.1:8080/overlay.html#/card/%2FEikar%232";
    const PINNED_1: &str = "http://127.0.0.1:8080/overlay.html#/card/%2FEikar%231/pinned";

    /// The card of the copy `/Toto#3` of the row `/Eikar#1`.
    const COPY: &str = "http://127.0.0.1:8080/overlay.html#/card/%2FEikar%231/copy/%2FToto%233";

    const COPIES_1: &str = "http://127.0.0.1:8080/overlay.html#/copies/%2FEikar%231";
    const COPIES_2: &str = "http://127.0.0.1:8080/overlay.html#/copies/%2FEikar%232";

    /// The first card opened.
    const CARD: Window = Window::Card(CardId(0));

    const SHORTCUT: Event = Event::ShortcutPressed;
    const TOGGLE: Event = page(Window::Band, PageMessage::Toggle);
    const FOLD: Event = page(Window::Panel, PageMessage::Fold);
    const ESCAPE: Event = page(Window::Panel, PageMessage::Escape);
    const ESCAPE_FROM_CARD: Event = page(CARD, PageMessage::Escape);
    const ESCAPE_FROM_COPIES: Event = page(Window::Copies, PageMessage::Escape);
    const CLOSE_CARD: Event = page(CARD, PageMessage::CloseCard);
    const CLOSE_CARDS: Event = page(Window::Panel, PageMessage::CloseCards);
    const PIN: Event = page(CARD, PageMessage::PinCard);
    const UNPIN: Event = page(CARD, PageMessage::UnpinCard);
    const GRAB: Event = page(CARD, PageMessage::GrabCard);
    const CLOSE_COPIES: Event = page(Window::Panel, PageMessage::CloseCopies);
    const NEXT_COPY: Event = page(Window::Panel, PageMessage::CopyKey(CopyKey::Next));
    const OPEN_SETTINGS: Event = page(Window::Panel, PageMessage::OpenSettings);
    const OPEN_SEARCH: Event = page(Window::Panel, PageMessage::OpenSearch);
    const TRAY_SETTINGS: Event = Event::Tray(TrayOrder::OpenSettings);
    const TRAY_STOP: Event = Event::Tray(TrayOrder::Stop);
    const STOP: Command = Command::Stop(StopCause::Other);
    const OURS: Event = Event::Foreground(Foreground::Overlay);
    const GAME: Event = Event::Foreground(Foreground::Game);
    const OTHER: Event = Event::Foreground(Foreground::Other);
    const NOBODY: Event = Event::Foreground(Foreground::None);
    const ASK_SHORTCUT: Event = page(Window::Panel, PageMessage::AskShortcut);
    const SETTINGS_SAVED: Event = page(Window::Panel, PageMessage::SettingsSaved);
    const ASK_PANEL: Event = page(Window::Band, PageMessage::AskPanel);
    const QUIT: Event = page(Window::Panel, PageMessage::Quit);
    const CENTRE: Event = Event::PlaceChosen(OverlayPlace::Centre);

    /// What the opening of the panel does without a card.
    const OPENED: [Command; 2] = [Command::ShowPanel, Command::TellPanel(Window::Band, true)];
    /// What the fold does without a card.
    const FOLDED: [Command; 2] = [Command::HidePanel, Command::TellPanel(Window::Band, false)];

    fn shortcut_chosen() -> Event {
        Event::ShortcutChosen(OverlayShortcut::default())
    }

    const fn page(from: Window, message: PageMessage) -> Event {
        Event::Page(from, message)
    }

    fn open_card(id: &str) -> Event {
        page(Window::Panel, PageMessage::OpenCard(row(id)))
    }

    fn row(key: &str) -> CardItem {
        CardItem {
            key: key.to_owned(),
            copy: None,
            with: None,
        }
    }

    /// The first row, narrowed to one of its copies.
    fn copy() -> CardItem {
        CardItem {
            copy: Some("/Toto#3".to_owned()),
            ..row("/Eikar#1")
        }
    }

    /// The same copy beside another one, kept or worn.
    fn pair(with: &str) -> CardItem {
        CardItem {
            with: Some(with.to_owned()),
            ..copy()
        }
    }

    fn open_pair(with: &str) -> Event {
        page(Window::Panel, PageMessage::OpenCard(pair(with)))
    }

    fn told_pair(with: &str) -> Command {
        Command::TellPairClosed(pair(with))
    }

    fn open_copy() -> Event {
        page(Window::Panel, PageMessage::OpenCard(copy()))
    }

    /// A click on the count of the copies of the row `key`.
    fn open_copies(key: &str) -> Event {
        page(Window::Panel, PageMessage::OpenCopies(key.to_owned()))
    }

    /// The opening of the list of the copies of `/Eikar#1`, with its left side.
    fn show_copies(left: f64) -> Command {
        Command::ShowCopies {
            address: COPIES_1.to_owned(),
            place: card_at(left, 60.0, 304.0, 728.0),
        }
    }

    /// The end of the list of the copies of the row `key`.
    fn close_copies(key: &str) -> [Command; 2] {
        let told = Command::TellCopiesClosed(key.to_owned());
        [Command::CloseCopies, told]
    }

    /// The end of the list of the copies of `/Eikar#1`, with the first card, not pinned, that comes back
    /// against the panel.
    fn close_copies_beside_a_card() -> Vec<Command> {
        let back = Command::MoveCard(CardId(0), 1296.0, 60.0);
        [&close_copies("/Eikar#1")[..], &[back]].concat()
    }

    /// The address of the card of `item`, not pinned.
    fn address_of(item: &CardItem) -> String {
        let item = item.clone();
        View::Card {
            item,
            pinned: false,
        }
        .address(INTERFACE)
    }

    fn navigate(address: &str) -> Command {
        Command::NavigatePanel(address.to_owned())
    }

    /// The message of the card of this rank.
    const fn from_card(rank: u32, message: PageMessage) -> Event {
        page(Window::Card(CardId(rank)), message)
    }

    fn drag(x: i32, y: i32) -> Event {
        page(CARD, PageMessage::MoveCard(x, y))
    }

    fn limit(cards: usize) -> Event {
        Event::CardLimit(NonZeroUsize::new(cards).unwrap())
    }

    /// The opening of the first card.
    fn show_card(address: &str) -> Command {
        show_nth_card(0, address, (1296.0, 60.0))
    }

    /// The opening of the card of this rank, with its corner.
    fn show_nth_card(rank: u32, address: &str, (left, top): (f64, f64)) -> Command {
        Command::ShowCard {
            card: CardId(rank),
            address: address.to_owned(),
            place: Place {
                left,
                top,
                width: 304.0,
                height: 728.0,
            },
        }
    }

    fn navigate_card(address: &str) -> Command {
        Command::NavigateCard(CardId(0), address.to_owned())
    }

    /// What the choice of another row does to the first card, which shows `/Eikar#1`.
    fn replace_card(address: &str) -> [Command; 3] {
        [
            Command::RaiseCard(CardId(0)),
            navigate_card(address),
            told("/Eikar#1"),
        ]
    }

    fn told(key: &str) -> Command {
        Command::TellCardClosed(key.to_owned())
    }

    /// The end of the card of this rank, which shows `/Eikar#<rank + 1>`.
    fn close_card(rank: u32) -> [Command; 2] {
        let close = Command::CloseCard(CardId(rank));
        [close, told(&format!("/Eikar#{}", rank + 1))]
    }

    fn content_height(from: Window, height: u32) -> Event {
        let height = NonZeroU32::new(height).unwrap();
        page(from, PageMessage::ContentHeight(height))
    }

    /// The first card pinned, then a second one opened.
    fn two_cards() -> [Event; 4] {
        [SHORTCUT, open_card("/Eikar#1"), PIN, open_card("/Eikar#2")]
    }

    /// An overlay just started, which knows its place.
    fn started() -> Overlay {
        started_on(1920, 1080)
    }

    /// An overlay that knows its place, on a screen of this size without scaling.
    fn started_on(width: u32, height: u32) -> Overlay {
        let mut overlay = unplaced(width, height);
        overlay.handle(CENTRE);
        overlay
    }

    /// An overlay that does not know its place yet, on a screen of this size without scaling.
    fn unplaced(width: u32, height: u32) -> Overlay {
        let places = places_at(OverlayPlace::Centre, width, height);
        Overlay::new(INTERFACE, &places)
    }

    /// The places of an overlay at `place`, on a screen of this size without scaling.
    fn places_at(place: OverlayPlace, width: u32, height: u32) -> Places {
        let screen = Screen {
            width,
            height,
            scale_factor: 1.0,
        };
        Places::on(screen, place)
    }

    /// The commands of the last of `events`, received by [`started`].
    fn last_commands(events: &[Event]) -> Vec<Command> {
        let mut overlay = started();
        events
            .iter()
            .map(|event| overlay.handle(event.clone()))
            .last()
            .unwrap()
    }

    #[tag(unit)]
    #[test]
    fn the_band_waits_for_the_first_place_of_the_settings_then_shows_once() {
        for place in OverlayPlace::ALL {
            let mut overlay = unplaced(1920, 1080);
            let chosen = Event::PlaceChosen(place);
            let take = Command::TakePlace(place);
            assert_eq!(
                overlay.handle(chosen.clone()),
                [take.clone(), Command::ShowBand]
            );
            assert_eq!(overlay.handle(chosen), [take]);
            assert_eq!(overlay.handle(SHORTCUT), OPENED);
        }
    }

    #[tag(unit)]
    #[test]
    fn an_opening_asked_before_the_place_is_known_is_logged_and_forgotten() {
        for gesture in [SHORTCUT, TRAY_SETTINGS] {
            let mut overlay = unplaced(1920, 1080);
            let (commands, logs) = captured(|| overlay.handle(gesture.clone()));
            assert_eq!(commands, [], "{gesture:?}");
            let line = "Opening of the overlay ignored: its place is not known yet";
            assert_eq!(logs, [(Level::INFO, line.to_owned())]);
            // neither the panel nor its settings open once the place is known
            let shown = [Command::TakePlace(OverlayPlace::Centre), Command::ShowBand];
            assert_eq!(overlay.handle(CENTRE), shown);
            assert_eq!(overlay.handle(SHORTCUT), OPENED);
        }
    }

    #[tag(unit)]
    #[test]
    fn an_overlay_without_its_place_hears_its_page_its_shortcut_and_the_orders_to_stop() {
        for (event, command) in [
            (
                shortcut_chosen(),
                Command::TakeShortcut(OverlayShortcut::default()),
            ),
            (ASK_SHORTCUT, Command::TellShortcut),
            (SETTINGS_SAVED, Command::ReadSettings),
            (
                content_height(Window::Panel, 300),
                Command::ResizePanel(300.0),
            ),
            (
                page(Window::Panel, PageMessage::Opacity(35)),
                Command::TellOpacity(Window::Band, 35),
            ),
            (TRAY_STOP, STOP),
            (Event::BackendLost, STOP),
            (Event::PanelClosed, STOP),
        ] {
            let commands = unplaced(1920, 1080).handle(event.clone());
            assert_eq!(commands, [command], "{event:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_shortcut_or_a_click_on_the_band_opens_the_panel() {
        for gesture in [SHORTCUT, TOGGLE] {
            assert_eq!(last_commands(&[gesture]), OPENED);
        }
    }

    #[tag(unit)]
    #[test]
    fn the_shortcut_the_band_or_a_fold_hides_the_open_panel() {
        for gesture in [SHORTCUT, TOGGLE, FOLD] {
            assert_eq!(last_commands(&[SHORTCUT, gesture]), FOLDED);
        }
    }

    /// Each message is received by an overlay where it has an effect: the panel is open on the
    /// settings, with a card and the list of the copies.
    #[tag(unit)]
    #[test]
    fn a_page_only_acts_for_its_own_window() {
        use Window::{Band, Copies, Panel};
        let fold = [&close_copies("/Eikar#1")[..], &close_card(0), &FOLDED].concat();
        for (message, senders, commands) in [
            (PageMessage::Toggle, &[Band][..], &fold[..]),
            (PageMessage::Fold, &[Panel], &fold),
            (
                PageMessage::OpenCard(row("/Eikar#2")),
                &[Panel, Copies],
                &replace_card(CARD_2),
            ),
            (
                PageMessage::OpenCopies("/Eikar#2".to_owned()),
                &[Panel],
                &[
                    Command::RaiseCopies,
                    Command::NavigateCopies(COPIES_2.to_owned()),
                    Command::TellCopiesClosed("/Eikar#1".to_owned()),
                ],
            ),
            (
                PageMessage::CloseCopies,
                &[Panel, Copies],
                &close_copies_beside_a_card(),
            ),
            (
                PageMessage::Escape,
                &[Panel, Copies, CARD],
                &close_copies_beside_a_card(),
            ),
            (
                PageMessage::CopyKey(CopyKey::Choose),
                &[Panel],
                &[Command::TellCopyKey(CopyKey::Choose)],
            ),
            (PageMessage::CloseCard, &[CARD], &close_card(0)),
            (PageMessage::CloseCards, &[Panel], &close_card(0)),
            (PageMessage::PinCard, &[CARD], &[navigate_card(PINNED_1)]),
            (
                PageMessage::GrabCard,
                &[CARD],
                &[Command::RaiseCard(CardId(0))],
            ),
            (PageMessage::OpenSearch, &[Panel], &[navigate(SEARCH)]),
            (
                PageMessage::Opacity(35),
                &[Panel],
                &[
                    Command::TellOpacity(Band, 35),
                    Command::TellOpacity(CARD, 35),
                    Command::TellOpacity(Copies, 35),
                ],
            ),
        ] {
            for from in [Band, Panel, Copies, CARD] {
                let expected = if senders.contains(&from) {
                    commands
                } else {
                    &[]
                };
                let event = page(from, message.clone());
                assert_eq!(
                    last_commands(&[
                        TRAY_SETTINGS,
                        open_card("/Eikar#1"),
                        open_copies("/Eikar#1"),
                        event.clone()
                    ]),
                    expected,
                    "{event:?}"
                );
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn only_the_panel_goes_to_its_settings() {
        for (from, commands) in [
            (Window::Band, &[][..]),
            (Window::Panel, &[navigate(SETTINGS)]),
            (CARD, &[]),
        ] {
            let event = page(from, PageMessage::OpenSettings);
            assert_eq!(
                last_commands(&[SHORTCUT, open_card("/Eikar#1"), event]),
                commands,
                "{from:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn only_the_band_opens_the_folded_overlay() {
        for (from, commands) in [
            (Window::Band, &OPENED[..]),
            (Window::Panel, &[]),
            (CARD, &[]),
        ] {
            assert_eq!(
                last_commands(&[page(from, PageMessage::Toggle)]),
                commands,
                "{from:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_result_opens_its_card_in_place_of_the_one_shown() {
        assert_eq!(
            last_commands(&[SHORTCUT, open_card("/Eikar#1")]),
            [show_card(CARD_1)]
        );
        assert_eq!(
            last_commands(&[SHORTCUT, open_card("/Eikar#1"), open_card("/Eikar#2")]),
            replace_card(CARD_2)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_result_whose_card_is_open_puts_it_above_the_others() {
        let pinned = [SHORTCUT, open_card("/Eikar#1"), PIN];
        for before in [&pinned[..2], &pinned] {
            let events = [before, &[open_card("/Eikar#1")]].concat();
            assert_eq!(last_commands(&events), [Command::RaiseCard(CardId(0))]);
        }
        // closed, it opens again
        assert_eq!(
            last_commands(&[
                SHORTCUT,
                open_card("/Eikar#1"),
                CLOSE_CARD,
                open_card("/Eikar#1")
            ]),
            [show_nth_card(1, CARD_1, (1296.0, 60.0))]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_result_whose_card_is_open_closes_the_other_cards_that_are_not_pinned() {
        let two_unpinned = [&two_cards()[..], &[UNPIN]].concat();
        // the card closed leaves the place against the panel
        let against = Command::MoveCard(CardId(1), 1296.0, 60.0);
        for (before, asked, kept, moved, closed) in [
            (&two_cards()[..], "/Eikar#1", 0, &[][..], 1),
            (&two_unpinned, "/Eikar#1", 0, &[], 1),
            (&two_unpinned, "/Eikar#2", 1, &[against], 0),
        ] {
            let events = [before, &[open_card(asked)]].concat();
            let raise = Command::RaiseCard(CardId(kept));
            assert_eq!(
                last_commands(&events),
                [&[raise][..], moved, &close_card(closed)].concat(),
                "{asked}"
            );
        }
        // the pinned card stays
        let events = [&two_cards()[..], &[open_card("/Eikar#2")]].concat();
        assert_eq!(last_commands(&events), [Command::RaiseCard(CardId(1))]);
    }

    #[tag(unit)]
    #[test]
    fn a_result_opens_its_card_beside_the_pinned_ones() {
        assert_eq!(
            last_commands(&two_cards()),
            [show_nth_card(1, CARD_2, (1616.0, 60.0))]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_copy_of_a_row_has_a_card_of_its_own_beside_that_of_the_row() {
        let first = (1296.0, 60.0);
        let second = (1616.0, 60.0);
        assert_eq!(
            last_commands(&[SHORTCUT, open_copy()]),
            [show_nth_card(0, COPY, first)]
        );
        let both = [SHORTCUT, open_card("/Eikar#1"), PIN, open_copy()];
        assert_eq!(last_commands(&both), [show_nth_card(1, COPY, second)]);
        // each one is found again
        let raise = |card| Command::RaiseCard(CardId(card));
        // the copy is not pinned
        let close = Command::CloseCard(CardId(1));
        for (open, commands) in [
            (open_copy(), &[raise(1)][..]),
            (open_card("/Eikar#1"), &[raise(0), close]),
        ] {
            let events = [&both[..], &[open]].concat();
            assert_eq!(last_commands(&events), commands);
        }
        // and the copy is pinned like any card
        assert_eq!(
            last_commands(&[SHORTCUT, open_copy(), PIN]),
            [navigate_card(&format!("{COPY}/pinned"))]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_count_of_the_copies_opens_their_list_beside_the_panel_then_closes_it() {
        let open = open_copies("/Eikar#1");
        assert_eq!(
            last_commands(&[SHORTCUT, open.clone()]),
            [show_copies(1296.0)]
        );
        let closed = close_copies("/Eikar#1");
        let close_from_list = page(Window::Copies, PageMessage::CloseCopies);
        for close in [open.clone(), CLOSE_COPIES, close_from_list] {
            let events = [SHORTCUT, open.clone(), close];
            assert_eq!(last_commands(&events), closed);
            // closed for good: it opens again, and there is nothing left to close
            let again = [&events[..], std::slice::from_ref(&open)].concat();
            assert_eq!(last_commands(&again), [show_copies(1296.0)]);
            let twice = [&events[..], &[CLOSE_COPIES]].concat();
            assert_eq!(last_commands(&twice), []);
        }
    }

    #[tag(unit)]
    #[test]
    fn the_count_of_another_row_shows_its_copies_in_the_same_window() {
        let events = [SHORTCUT, open_copies("/Eikar#1"), open_copies("/Eikar#2")];
        assert_eq!(
            last_commands(&events),
            [
                Command::RaiseCopies,
                Command::NavigateCopies(COPIES_2.to_owned()),
                Command::TellCopiesClosed("/Eikar#1".to_owned()),
            ]
        );
        let closed = [&events[..], &[open_copies("/Eikar#2")]].concat();
        assert_eq!(last_commands(&closed), close_copies("/Eikar#2"));
    }

    #[tag(unit)]
    #[test]
    fn a_copy_chosen_in_the_list_opens_its_card_beside_it_and_the_list_stays() {
        let choose = page(Window::Copies, PageMessage::OpenCard(copy()));
        let events = [SHORTCUT, open_copies("/Eikar#1"), choose.clone()];
        assert_eq!(
            last_commands(&events),
            [show_nth_card(0, COPY, (1616.0, 60.0))]
        );
        // another choice takes the card that is not pinned
        let next = page(Window::Copies, PageMessage::OpenCard(row("/Eikar#1")));
        assert_eq!(
            last_commands(&[&events[..], &[next]].concat()),
            [Command::RaiseCard(CardId(0)), navigate_card(CARD_1)]
        );
        assert_eq!(
            last_commands(&[&events[..], &[CLOSE_COPIES]].concat()),
            close_copies_beside_a_card()
        );
    }

    /// The pair of these tests, not pinned.
    const WITH: &str = "spare:/Lydia#9";

    /// The opening of the pair in the window of this rank, with its left side.
    fn show_pair(rank: u32, left: f64) -> Command {
        Command::ShowCard {
            card: CardId(rank),
            address: address_of(&pair(WITH)),
            place: card_at(left, 60.0, 618.0, 728.0),
        }
    }

    /// The overlay open on a screen 1536 wide: a card has room at each side of the panel, a pair has
    /// none.
    fn open_on_narrow() -> Overlay {
        let mut overlay = started_on(1536, 864);
        overlay.handle(SHORTCUT);
        overlay
    }

    const fn panel_to(left: f64) -> Command {
        Command::MovePanel(left, 26.0)
    }

    const fn first_card_to(left: f64) -> Command {
        Command::MoveCard(CardId(0), left, 60.0)
    }

    #[tag(unit)]
    #[test]
    fn a_pair_opens_two_cards_wide_and_the_panel_makes_room_until_its_end() {
        assert_eq!(
            last_commands(&[SHORTCUT, open_pair(WITH)]),
            [show_pair(0, 1296.0)]
        );
        let mut overlay = open_on_narrow();
        for (rank, close) in [CLOSE_CARD, CLOSE_CARDS].into_iter().enumerate() {
            let rank = u32::try_from(rank).unwrap();
            assert_eq!(
                overlay.handle(open_pair(WITH)),
                [panel_to(262.0), show_pair(rank, 918.0)]
            );
            assert_eq!(
                overlay.handle(close),
                [
                    Command::CloseCard(CardId(rank)),
                    told_pair(WITH),
                    panel_to(448.0)
                ]
            );
        }
        overlay.handle(open_pair(WITH));
        assert_eq!(
            overlay.handle(FOLD),
            [
                Command::CloseCard(CardId(2)),
                told_pair(WITH),
                Command::HidePanel,
                panel_to(448.0),
                Command::TellPanel(Window::Band, false),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_pair_and_a_card_take_the_window_of_each_other_with_their_own_width() {
        let mut overlay = open_on_narrow();
        overlay.handle(open_card("/Eikar#1"));
        overlay.handle(content_height(CARD, 300));
        let address = address_of(&pair(WITH));
        assert_eq!(
            overlay.handle(open_pair(WITH)),
            [
                Command::RaiseCard(CardId(0)),
                navigate_card(&address),
                panel_to(262.0),
                first_card_to(918.0),
                Command::ResizePair(CardId(0), 300.0),
                told("/Eikar#1"),
            ]
        );
        // another pair keeps the width and the place
        let other = "better:/Lydia#9";
        assert_eq!(
            overlay.handle(open_pair(other)),
            [
                Command::RaiseCard(CardId(0)),
                navigate_card(&address_of(&pair(other))),
                told_pair(WITH),
            ]
        );
        assert_eq!(
            overlay.handle(open_card("/Eikar#2")),
            [
                Command::RaiseCard(CardId(0)),
                navigate_card(CARD_2),
                panel_to(448.0),
                first_card_to(1104.0),
                Command::ResizeCard(CardId(0), 300.0),
                told_pair(other),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_pair_takes_the_height_of_its_content_and_keeps_its_width() {
        let events = [SHORTCUT, open_pair(WITH), content_height(CARD, 300)];
        assert_eq!(
            last_commands(&events),
            [Command::ResizePair(CardId(0), 300.0)]
        );
    }

    /// The window stays where the player has put it, unless a pair would leave the screen or cover the
    /// panel there. It then goes where a new pair opens.
    #[tag(unit)]
    #[test]
    fn a_pair_that_takes_the_window_of_a_moved_card_leaves_neither_the_screen_nor_the_panel_its_room()
     {
        for (x, moves) in [
            (3, &[][..]),
            (100, &[first_card_to(1302.0)]),
            (-50, &[first_card_to(1296.0)]),
            (-996, &[first_card_to(1296.0)]),
        ] {
            let events = [
                SHORTCUT,
                open_card("/Eikar#1"),
                GRAB,
                drag(x, 0),
                open_pair(WITH),
            ];
            let commands = last_commands(&events);
            let resize = [Command::ResizePair(CardId(0), 728.0), told("/Eikar#1")];
            assert_eq!(commands[2..], [moves, &resize].concat(), "{x}");
        }
    }

    /// The pair of the next row takes the window that the player has moved.
    #[tag(unit)]
    #[test]
    fn a_pair_moved_by_the_player_still_keeps_the_panel_away() {
        let mut overlay = open_on_narrow();
        for event in [open_pair(WITH), GRAB, drag(-5, 0)] {
            overlay.handle(event);
        }
        let next = "spare:/B";
        assert_eq!(
            overlay.handle(open_pair(next)),
            [
                Command::RaiseCard(CardId(0)),
                navigate_card(&address_of(&pair(next))),
                told_pair(WITH),
            ]
        );
        assert!(overlay.handle(CLOSE_CARD).contains(&panel_to(448.0)));
    }

    /// The panel has no place away from it: it stays at its own, and the pair where the player put it.
    #[tag(unit)]
    #[test]
    fn a_pinned_pair_dragged_over_the_panel_stays_there() {
        let shown = [SHORTCUT, open_pair(WITH), PIN, GRAB, drag(-600, 0)];
        for next in [open_card("/Eikar#1"), open_copies("/Eikar#1")] {
            let commands = last_commands(&[&shown[..], std::slice::from_ref(&next)].concat());
            let stays = |command: &Command| !matches!(command, Command::MoveCard(CardId(0), ..));
            assert!(commands.iter().all(stays), "{next:?}: {commands:?}");
            assert!(!commands.is_empty());
        }
    }

    /// The panel is moved while it is hidden: it opens beside the pair.
    #[tag(unit)]
    #[test]
    fn a_pinned_pair_keeps_its_room_beside_the_panel_from_an_opening_to_the_next() {
        let mut overlay = open_on_narrow();
        overlay.handle(open_pair(WITH));
        overlay.handle(PIN);
        let folded = overlay.handle(FOLD);
        assert_eq!(
            folded[..2],
            [Command::FreezeCard(CardId(0)), Command::HidePanel]
        );
        assert!(!folded.contains(&panel_to(448.0)), "{folded:?}");
        let opened = overlay.handle(SHORTCUT);
        assert_eq!(
            opened[..2],
            [Command::UnfreezeCard(CardId(0)), Command::ShowPanel]
        );
        // the panel comes back to its place with the end of the pair, open or folded
        for before in [&[][..], &[FOLD]] {
            let mut overlay = open_on_narrow();
            for event in [&[open_pair(WITH), PIN], before].concat() {
                overlay.handle(event);
            }
            assert_eq!(
                overlay.handle(CLOSE_CARD),
                [
                    Command::CloseCard(CardId(0)),
                    told_pair(WITH),
                    panel_to(448.0)
                ]
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_card_against_the_panel_comes_back_with_it_when_a_pinned_pair_closes() {
        let mut overlay = started_on(1610, 900);
        overlay.fit(&places_at(OverlayPlace::Left, 1610, 900));
        for event in [SHORTCUT, open_pair(WITH), PIN] {
            overlay.handle(event);
        }
        assert_eq!(
            overlay.handle(open_card("/Eikar#1")),
            [panel_to(10.0), show_nth_card(1, CARD_1, (1306.0, 60.0))]
        );
        assert_eq!(
            overlay.handle(CLOSE_CARD),
            [
                Command::CloseCard(CardId(0)),
                told_pair(WITH),
                panel_to(16.0),
                Command::MoveCard(CardId(1), 672.0, 60.0)
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_pair_goes_beside_the_list_of_the_copies_and_comes_back_against_the_panel() {
        let mut overlay = started();
        overlay.handle(SHORTCUT);
        overlay.handle(open_pair(WITH));
        assert_eq!(
            overlay.handle(open_copies("/Eikar#1")),
            [panel_to(320.0), show_copies(976.0)]
        );
        // the list keeps the panel where it is, whatever closes beside it
        assert_eq!(
            overlay.handle(CLOSE_CARD),
            [Command::CloseCard(CardId(0)), told_pair(WITH)]
        );
        // a pair that opens beside the list
        assert_eq!(overlay.handle(open_pair(WITH)), [show_pair(1, 1296.0)]);
        let closed = [&close_copies("/Eikar#1")[..], &[panel_to(640.0)]].concat();
        assert_eq!(overlay.handle(CLOSE_COPIES), closed);
    }

    #[tag(unit)]
    #[test]
    fn a_pinned_pair_goes_to_another_screen_with_its_own_width_and_the_panel_leaves_it_its_room() {
        let mut overlay = started();
        for event in [SHORTCUT, open_pair(WITH), PIN] {
            overlay.handle(event);
        }
        for (width, height, place, panel) in [
            (
                1536,
                864,
                card_at(918.0, 60.0, 618.0, 728.0),
                Some((262.0, 26.0)),
            ),
            // too narrow for a pair beside the panel
            (1200, 900, card_at(896.0, 60.0, 304.0, 728.0), None),
            (
                1920,
                1080,
                card_at(896.0, 60.0, 618.0, 728.0),
                Some((6.0, 26.0)),
            ),
        ] {
            overlay.handle(FOLD);
            overlay.fit(&places_at(OverlayPlace::Centre, width, height));
            assert_eq!(overlay.bring_cards(), [(CardId(0), place)]);
            assert_eq!(overlay.panel_away(), panel, "{width}");
            overlay.handle(SHORTCUT);
        }
    }

    #[tag(unit)]
    #[test]
    fn the_panel_at_its_new_place_leaves_its_room_to_a_pinned_pair() {
        let mut overlay = started();
        for event in [SHORTCUT, open_pair(WITH), PIN] {
            overlay.handle(event);
        }
        // the pair is at 1296, where the panel would go
        overlay.fit(&places_at(OverlayPlace::Right, 1920, 1080));
        assert_eq!(overlay.arrange(None), [panel_to(646.0)]);
    }

    /// The panel has no other place: the pair leaves its own, like a pinned card under the list.
    #[tag(unit)]
    #[test]
    fn a_pinned_pair_that_the_panel_cannot_avoid_goes_beside_it() {
        let pinned = |width, height, place| {
            let mut overlay = started_on(width, height);
            overlay.fit(&places_at(place, width, height));
            for event in [SHORTCUT, open_pair(WITH), PIN] {
                overlay.handle(event);
            }
            overlay
        };
        // at another place of the same screen
        let mut overlay = pinned(1536, 864, OverlayPlace::Left);
        overlay.fit(&places_at(OverlayPlace::Right, 1536, 864));
        assert_eq!(overlay.arrange(None), [first_card_to(246.0)]);
        // on another screen
        let mut overlay = pinned(1920, 1080, OverlayPlace::Right);
        overlay.handle(FOLD);
        overlay.fit(&places_at(OverlayPlace::Right, 1536, 864));
        let place = card_at(246.0, 60.0, 618.0, 728.0);
        assert_eq!(overlay.bring_cards(), [(CardId(0), place)]);
        assert_eq!(overlay.panel_away(), None);
    }

    /// Runs every sequence of four of `events` in the open overlay, on three screens.
    /// Gives `check` the places and the windows after each event, and the text that says where it is.
    fn after_each_of(events: &[Event], check: impl Fn(&Places, &Windows, &str)) {
        let sequences = (0..4).fold(vec![vec![]], |shorter: Vec<Vec<Event>>, _| {
            let longer = |start: &Vec<Event>| {
                let next = |event: &Event| [&start[..], std::slice::from_ref(event)].concat();
                events.iter().map(next).collect::<Vec<_>>()
            };
            shorter.iter().flat_map(longer).collect()
        });
        for (place, width, height) in [
            (OverlayPlace::Centre, 1536, 864),
            (OverlayPlace::Left, 1280, 720),
            (OverlayPlace::Right, 1920, 1080),
        ] {
            let start = places_at(place, width, height);
            for sequence in &sequences {
                let mut home = start;
                let mut overlay = Overlay::new(INTERFACE, &home);
                let mut windows = Windows::at_start();
                windows.panel_left = home.panel.left;
                overlay.handle(CENTRE);
                for event in std::iter::once(&SHORTCUT).chain(sequence) {
                    let mut commands = overlay.handle(event.clone());
                    // what the shell does with a new place
                    if let [Command::TakePlace(place)] = commands[..] {
                        home = places_at(place, width, height);
                        windows.panel_left = home.panel.left;
                        overlay.fit(&home);
                        commands = overlay.arrange(None);
                    }
                    for command in commands {
                        windows.apply(&command);
                    }
                    let said = format!("{sequence:?} on {width}: {windows:?}");
                    check(&home, &windows, &said);
                }
            }
        }
    }

    /// The pairs with every event that opens, moves or closes a window beside them.
    #[tag(unit)]
    #[test]
    fn no_pair_left_by_the_player_covers_the_panel_which_moves_for_a_list_or_a_pair_only() {
        let events = [
            open_card("/Eikar#1"),
            open_pair(WITH),
            open_pair("better:/B"),
            open_copies("/Eikar#1"),
            CLOSE_COPIES,
            PIN,
            from_card(1, PageMessage::PinCard),
            UNPIN,
            CLOSE_CARD,
            CLOSE_CARDS,
            SHORTCUT,
            Event::PlaceChosen(OverlayPlace::Left),
            Event::PlaceChosen(OverlayPlace::Right),
        ];
        after_each_of(&events, |home, windows, said| {
            let panel = Place {
                left: windows.panel_left,
                ..home.panel
            };
            let is_pair = |card: &ShownCard| card.address.contains("/with/");
            let mut pairs = windows.cards.iter().filter(|card| is_pair(card));
            for pair in pairs.clone() {
                assert_eq!(pair.place.width, 618.0, "{said}");
                assert!(!pair.place.overlaps(panel), "{said}");
            }
            let away = panel.left != home.panel.left;
            let allowed = pairs.next().is_some() || windows.copies.is_some();
            assert!(away <= allowed, "{said}");
        });
    }

    #[tag(unit)]
    #[test]
    fn a_card_or_a_pair_of_any_height_stays_whole_between_the_band_and_the_bottom_of_the_screen() {
        let second = Window::Card(CardId(1));
        let events = [
            open_card("/Eikar#1"),
            open_pair(WITH),
            open_copies("/Eikar#1"),
            CLOSE_COPIES,
            PIN,
            content_height(CARD, 300),
            content_height(CARD, 929),
            content_height(second, 2000),
            SHORTCUT,
            Event::PlaceChosen(OverlayPlace::Right),
        ];
        after_each_of(&events, |home, windows, said| {
            for card in &windows.cards {
                let Place { top, height, .. } = card.place;
                assert!(top >= home.band.height, "{said}");
                assert!(top + height <= home.screen_height, "{said}");
            }
        });
    }

    /// The place of a card that the player has moved is his, even pinned.
    #[tag(unit)]
    #[test]
    fn the_list_of_the_copies_leaves_a_card_moved_by_the_player_where_it_is() {
        let first = [SHORTCUT, open_card("/Eikar#1"), GRAB, drag(0, 50)];
        for before in [&first[..], &[&first[..], &[PIN]].concat()] {
            let events = [before, &[open_copies("/Eikar#1")]].concat();
            assert_eq!(last_commands(&events), [show_copies(320.0)], "{before:?}");
        }
    }

    /// The list and the card never stand on both sides of the panel while one side has room for both.
    #[tag(unit)]
    #[test]
    fn without_room_for_both_at_the_right_the_list_and_the_card_open_at_the_left() {
        // the player has put the pinned card in one of the two columns at the right
        for x in [10, 320] {
            let moved = [SHORTCUT, open_card("/Eikar#1"), GRAB, drag(x, 0), PIN];
            let list = [&moved[..], &[open_copies("/Eikar#1")]].concat();
            assert_eq!(last_commands(&list), [show_copies(320.0)], "{x}");
            assert_eq!(
                last_commands(&[&list[..], &[open_card("/Eikar#2")]].concat()),
                [show_nth_card(1, CARD_2, (0.0, 60.0))],
                "{x}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn at_the_right_of_the_screen_the_list_and_the_cards_follow_the_same_rules_to_the_left() {
        let places = places_at(OverlayPlace::Right, 1920, 1080);
        let mut overlay = Overlay::new(INTERFACE, &places);
        let to = |left| Command::MoveCard(CardId(0), left, 60.0);
        for event in [CENTRE, SHORTCUT, open_card("/Eikar#1")] {
            overlay.handle(event);
        }
        // from the panel to the left: the list, then the card
        let opened = [show_copies(944.0), to(624.0)];
        assert_eq!(overlay.handle(open_copies("/Eikar#1")), opened);
        let back = [&close_copies("/Eikar#1")[..], &[to(944.0)]].concat();
        assert_eq!(overlay.handle(CLOSE_COPIES), back);
        overlay.handle(PIN);
        assert_eq!(overlay.handle(open_copies("/Eikar#1")), opened);
        assert_eq!(overlay.handle(CLOSE_COPIES), close_copies("/Eikar#1"));
    }

    #[tag(unit)]
    #[test]
    fn a_pinned_card_leaves_its_place_against_the_panel_to_the_list_of_the_copies() {
        let open = open_copies("/Eikar#1");
        let to = |id, left| Command::MoveCard(CardId(id), left, 60.0);
        let pinned = [SHORTCUT, open_card("/Eikar#1"), PIN];
        assert_eq!(
            last_commands(&[&pinned[..], std::slice::from_ref(&open)].concat()),
            [show_copies(1296.0), to(0, 1616.0)]
        );
        // with another card, there is no room for the three: the panel leaves it instead
        assert_eq!(
            last_commands(&[&two_cards()[..], std::slice::from_ref(&open)].concat()),
            [Command::MovePanel(320.0, 26.0), show_copies(976.0)]
        );
        // it stays there once the list is closed, and is no longer in the way of the next one
        let closed = [&pinned[..], &[open.clone(), CLOSE_COPIES]].concat();
        assert_eq!(last_commands(&closed), close_copies("/Eikar#1"));
        assert_eq!(
            last_commands(&[&closed[..], &[open]].concat()),
            [show_copies(1296.0)]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_card_beside_the_list_of_the_copies_comes_back_against_the_panel_with_its_end() {
        let open = open_copies("/Eikar#1");
        let shown = [SHORTCUT, open.clone(), open_copy()];
        let closed = close_copies("/Eikar#1");
        let close_from_list = page(Window::Copies, PageMessage::CloseCopies);
        for close in [
            CLOSE_COPIES,
            close_from_list,
            ESCAPE,
            ESCAPE_FROM_CARD,
            ESCAPE_FROM_COPIES,
            open,
        ] {
            let events = [&shown[..], std::slice::from_ref(&close)].concat();
            assert_eq!(
                last_commands(&events),
                close_copies_beside_a_card(),
                "{close:?}"
            );
        }
        // pinned, or moved by the player, it stays
        for gestures in [&[PIN][..], &[GRAB, drag(0, 50)]] {
            let events = [&shown[..], gestures, &[CLOSE_COPIES]].concat();
            assert_eq!(last_commands(&events), closed, "{gestures:?}");
        }
    }

    /// The panel, the list, then the card, from left to right.
    #[tag(unit)]
    #[test]
    fn a_list_of_copies_opens_against_the_panel_and_the_card_goes_beside_it() {
        let events = [SHORTCUT, open_card("/Eikar#2"), open_copies("/Eikar#1")];
        let beside = Command::MoveCard(CardId(0), 1616.0, 60.0);
        assert_eq!(last_commands(&events), [show_copies(1296.0), beside]);
        // the card of the first copy then takes this window
        let events = [&events[..], &[open_copy()]].concat();
        assert_eq!(
            last_commands(&events),
            [
                Command::RaiseCard(CardId(0)),
                navigate_card(COPY),
                told("/Eikar#2")
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn once_the_list_of_the_copies_is_closed_the_next_card_stands_against_the_panel() {
        let shown = [SHORTCUT, open_copies("/Eikar#1"), open_copy()];
        let next = open_card("/Eikar#2");
        let take = [
            Command::RaiseCard(CardId(0)),
            navigate_card(CARD_2),
            told("/Eikar#1"),
        ];
        // the card is there since the end of the list, or stays where the player has moved it
        for gestures in [&[][..], &[GRAB, drag(0, 50)]] {
            let events = [&shown[..], gestures, &[CLOSE_COPIES, next.clone()]].concat();
            assert_eq!(last_commands(&events), take, "{gestures:?}");
        }
        // a pinned card has stayed beside the place of the list
        let events = [&shown[..], &[PIN, CLOSE_COPIES, next]].concat();
        assert_eq!(
            last_commands(&events),
            [show_nth_card(1, CARD_2, (1296.0, 60.0))]
        );
    }

    /// The places of the panel, of the list and of the card. They are the same with or without a card
    /// before the list.
    #[tag(unit)]
    #[test]
    fn without_room_for_the_list_and_the_card_the_panel_goes_the_shorter_way() {
        use OverlayPlace::{Centre, Left, Right};
        for (place, width, height, panel, list, card) in [
            // room for both at the right, then a single column at each side of the panel
            (Centre, 1920, 1080, 640.0, 1296.0, 1616.0),
            (Centre, 1600, 1080, 320.0, 976.0, 1296.0),
            (Centre, 1536, 864, 256.0, 912.0, 1232.0),
            // the narrowest screen that has room for the three
            (Centre, 1280, 800, 0.0, 656.0, 976.0),
            (Left, 1280, 800, 0.0, 656.0, 976.0),
            // room for both at the left, where the overlay already opens them
            (Right, 1920, 1080, 1264.0, 944.0, 624.0),
            // a single one at its left: the way to the right is the shorter one
            (Right, 1280, 800, 640.0, 320.0, 0.0),
            (Right, 1295, 800, 640.0, 320.0, 0.0),
            (Right, 1296, 800, 640.0, 320.0, 0.0),
            (Right, 1300, 800, 644.0, 324.0, 4.0),
            // a single column in all, even with the panel at the side of the screen
            (Centre, 1279, 800, 319.0, 975.0, 943.0),
            (Centre, 1024, 800, 64.0, 720.0, 688.0),
        ] {
            for before in [&[][..], &[open_card("/Eikar#2")]] {
                let mut overlay = Overlay::new(INTERFACE, &places_at(place, width, height));
                let mut windows = Windows::at_start();
                windows.panel_left = places_at(place, width, height).panel.left;
                let open = [open_copies("/Eikar#1"), open_copy()];
                for event in [&[CENTRE, SHORTCUT], before, &open].concat() {
                    let commands = overlay.handle(event);
                    commands.iter().for_each(|command| windows.apply(command));
                }
                let lefts = (
                    windows.panel_left,
                    windows.copies.unwrap().1.left,
                    windows.cards[0].place.left,
                );
                assert_eq!(lefts, (panel, list, card), "{place:?} {width}, {before:?}");
            }
        }
    }

    /// On a screen with a single column at each side of the panel.
    #[tag(unit)]
    #[test]
    fn the_panel_comes_back_to_its_place_with_the_end_of_the_list_of_the_copies() {
        let panel = |left| Command::MovePanel(left, 26.0);
        let card = |left| Command::MoveCard(CardId(0), left, 60.0);
        let narrow = || {
            let mut overlay = started_on(1536, 864);
            overlay.handle(SHORTCUT);
            overlay.handle(open_card("/Eikar#1"));
            overlay
        };
        let list = Command::ShowCopies {
            address: COPIES_1.to_owned(),
            place: card_at(912.0, 60.0, 304.0, 728.0),
        };
        let mut overlay = narrow();
        // the panel first: the list never opens over it
        assert_eq!(
            overlay.handle(open_copies("/Eikar#1")),
            [panel(256.0), list.clone(), card(1232.0)]
        );
        let closed = close_copies("/Eikar#1");
        assert_eq!(
            overlay.handle(CLOSE_COPIES),
            [&closed[..], &[panel(448.0), card(1104.0)]].concat()
        );
        // a pinned card, or one moved by the player, does not move with the panel
        for gestures in [&[PIN][..], &[GRAB, drag(-10, 0)]] {
            let mut overlay = narrow();
            overlay.handle(open_copies("/Eikar#1"));
            for gesture in gestures {
                overlay.handle(gesture.clone());
            }
            assert_eq!(
                overlay.handle(CLOSE_COPIES),
                [&closed[..], &[panel(448.0)]].concat(),
                "{gestures:?}"
            );
        }
        // folded, the panel is hidden before it moves
        overlay.handle(open_copies("/Eikar#1"));
        assert_eq!(
            overlay.handle(FOLD),
            [
                &closed[..],
                &close_card(0),
                &[
                    Command::HidePanel,
                    panel(448.0),
                    Command::TellPanel(Window::Band, false)
                ]
            ]
            .concat()
        );
    }

    /// The card opened in the meantime takes the last column at the right.
    #[tag(unit)]
    #[test]
    fn a_card_that_has_no_room_beside_the_list_and_a_pinned_card_makes_the_panel_leave_its_own() {
        let shown = [SHORTCUT, open_copies("/Eikar#1"), open_copy(), PIN];
        let next = [&shown[..], &[open_card("/Eikar#2")]].concat();
        assert_eq!(
            last_commands(&next),
            [
                Command::MovePanel(320.0, 26.0),
                Command::MoveCopies(976.0, 60.0),
                show_nth_card(1, CARD_2, (1296.0, 60.0))
            ]
        );
        // the next one takes its window, and nothing moves any more
        let again = [&next[..], &[open_card("/Eikar#3")]].concat();
        assert_eq!(last_commands(&again).len(), 3);
        assert_eq!(
            last_commands(&[&next[..], &[CLOSE_COPIES]].concat()),
            [
                &close_copies("/Eikar#1")[..],
                &[Command::MovePanel(640.0, 26.0)]
            ]
            .concat()
        );
    }

    #[tag(unit)]
    #[test]
    fn the_list_of_the_copies_takes_the_height_of_its_content_up_to_that_of_a_card() {
        let open = [SHORTCUT, open_copies("/Eikar#1")];
        for (content, height) in [(1, 1.0), (728, 728.0), (729, 728.0)] {
            let resize = content_height(Window::Copies, content);
            assert_eq!(
                last_commands(&[&open[..], &[resize]].concat()),
                [Command::ResizeCopies(height)]
            );
        }
        // sent before the list closes and received after it
        let late = [CLOSE_COPIES, content_height(Window::Copies, 300)];
        assert_eq!(last_commands(&[&open[..], &late].concat()), []);
    }

    #[tag(unit)]
    #[test]
    fn folding_the_panel_closes_the_list_of_the_copies_first() {
        let open = [SHORTCUT, open_card("/Eikar#1"), open_copies("/Eikar#1")];
        for fold in [&[SHORTCUT][..], &[TOGGLE], &[FOLD], &[OURS, GAME, GAME]] {
            let folded = [&open[..], fold].concat();
            assert_eq!(
                last_commands(&folded),
                [&close_copies("/Eikar#1")[..], &close_card(0), &FOLDED].concat(),
                "{fold:?}"
            );
            assert_eq!(last_commands(&[&folded[..], &[SHORTCUT]].concat()), OPENED);
        }
    }

    #[tag(unit)]
    #[test]
    fn a_key_of_the_panel_goes_to_the_list_of_the_copies_only_while_it_is_open() {
        let open = [SHORTCUT, open_copies("/Eikar#1")];
        for key in [CopyKey::Previous, CopyKey::Next, CopyKey::Choose] {
            let press = page(Window::Panel, PageMessage::CopyKey(key));
            for (before, commands) in [
                // the same key again goes again
                (&[][..], &[Command::TellCopyKey(key)][..]),
                (std::slice::from_ref(&press), &[Command::TellCopyKey(key)]),
                (&[CLOSE_COPIES], &[]),
                (&[FOLD], &[]),
            ] {
                let events = [&open[..], before, std::slice::from_ref(&press)].concat();
                assert_eq!(last_commands(&events), commands, "{events:?}");
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn escape_closes_the_list_of_the_copies_then_folds_the_overlay() {
        let open = [SHORTCUT, open_card("/Eikar#1"), open_copies("/Eikar#1")];
        let fold = [&close_card(0)[..], &FOLDED].concat();
        for first in [ESCAPE, ESCAPE_FROM_CARD, ESCAPE_FROM_COPIES] {
            let closed = [&open[..], std::slice::from_ref(&first)].concat();
            assert_eq!(
                last_commands(&closed),
                close_copies_beside_a_card(),
                "{first:?}"
            );
            for (second, commands) in [
                (ESCAPE, &fold[..]),
                (ESCAPE_FROM_CARD, &fold),
                // sent before the list closes and received after it
                (ESCAPE_FROM_COPIES, &[]),
            ] {
                let events = [&closed[..], std::slice::from_ref(&second)].concat();
                assert_eq!(last_commands(&events), commands, "{first:?}, {second:?}");
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn escape_does_nothing_in_the_folded_overlay() {
        for escape in [ESCAPE, ESCAPE_FROM_CARD, ESCAPE_FROM_COPIES] {
            let events = [&two_cards()[..], &[FOLD, escape.clone()]].concat();
            assert_eq!(last_commands(&events), [], "{escape:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_folded_overlay_opens_neither_the_list_of_the_copies_nor_a_card_from_it() {
        for message in [
            PageMessage::OpenCopies("/Eikar#1".to_owned()),
            PageMessage::CloseCopies,
            PageMessage::OpenCard(copy()),
            PageMessage::ContentHeight(NonZeroU32::MIN),
        ] {
            let late = page(Window::Copies, message.clone());
            let events = [SHORTCUT, open_copies("/Eikar#1"), FOLD, late];
            assert_eq!(last_commands(&events), [], "{message:?}");
        }
    }

    /// The page marks its row as soon as it asks for the list.
    #[tag(unit)]
    #[test]
    fn a_list_of_copies_asked_once_the_overlay_is_folded_is_told_closed() {
        let asked = open_copies("/Eikar#2");
        let closed = Command::TellCopiesClosed("/Eikar#2".to_owned());
        for before in [
            &[][..],
            &[SHORTCUT, FOLD],
            &[SHORTCUT, open_copies("/Eikar#1"), FOLD],
        ] {
            let events = [before, std::slice::from_ref(&asked)].concat();
            let told = std::slice::from_ref(&closed);
            assert_eq!(last_commands(&events), told, "{before:?}");
        }
        // no panel shown yet, no row to click
        assert_eq!(unplaced(1920, 1080).handle(asked), []);
    }

    #[tag(unit)]
    #[test]
    fn the_list_of_the_copies_stays_beside_the_settings_and_after_the_cards_are_closed() {
        for event in [OPEN_SETTINGS, TRAY_SETTINGS, CLOSE_CARDS] {
            let events = [SHORTCUT, open_copies("/Eikar#1"), event, CLOSE_COPIES];
            assert_eq!(last_commands(&events), close_copies("/Eikar#1"));
        }
    }

    /// The setting of the place moves the panel, and the list stays beside it.
    #[tag(unit)]
    #[test]
    fn a_new_place_of_the_panel_takes_the_list_of_the_copies_with_it() {
        let mut overlay = started();
        let right = places_at(OverlayPlace::Right, 1920, 1080);
        overlay.fit(&right);
        assert_eq!(overlay.arrange(None), []);
        for event in [SHORTCUT, open_copies("/Eikar#1")] {
            overlay.handle(event);
        }
        overlay.fit(&places_at(OverlayPlace::Left, 1920, 1080));
        assert_eq!(overlay.arrange(None), [Command::MoveCopies(672.0, 60.0)]);
        // the next card opens beside it there
        assert_eq!(
            overlay.handle(open_card("/Eikar#1")),
            [show_nth_card(0, CARD_1, (992.0, 60.0))]
        );
        // and follows it
        overlay.fit(&right);
        assert_eq!(
            overlay.arrange(None),
            [
                Command::MoveCopies(944.0, 60.0),
                Command::MoveCard(CardId(0), 624.0, 60.0)
            ]
        );
        // the new place has just undone the move of the panel
        overlay.fit(&places_at(OverlayPlace::Centre, 1536, 864));
        assert_eq!(
            overlay.arrange(None),
            [
                Command::MovePanel(256.0, 26.0),
                Command::MoveCopies(912.0, 60.0),
                Command::MoveCard(CardId(0), 1232.0, 60.0)
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_list_of_copies_whose_window_failed_opens_again() {
        let mut overlay = started();
        overlay.handle(SHORTCUT);
        overlay.handle(open_copies("/Eikar#1"));
        assert_eq!(overlay.close_copies_alone(), close_copies("/Eikar#1"));
        assert_eq!(
            overlay.handle(open_copies("/Eikar#1")),
            [show_copies(1296.0)]
        );
    }

    /// The page of the panel would no longer mark the row, whose card is still in view.
    #[tag(unit)]
    #[test]
    fn a_row_is_told_closed_only_with_the_last_of_its_cards() {
        let raise = Command::RaiseCard(CardId(0));
        // the copy takes the card of its row, then the row the card of its copy
        for (first, next, address) in [
            (open_card("/Eikar#1"), open_copy(), COPY),
            (open_copy(), open_card("/Eikar#1"), CARD_1),
        ] {
            assert_eq!(
                last_commands(&[SHORTCUT, first, next]),
                [raise.clone(), navigate_card(address)]
            );
        }
        // the card of the row is pinned, that of the copy is not
        let both = [SHORTCUT, open_card("/Eikar#1"), PIN, open_copy()];
        let close_second = Command::CloseCard(CardId(1));
        assert_eq!(
            last_commands(&[&both[..], &[CLOSE_CARDS]].concat()),
            [close_second]
        );
        assert_eq!(
            last_commands(&[&both[..], &[CLOSE_CARDS, CLOSE_CARD]].concat()),
            close_card(0)
        );
        // the oldest card closes beyond the limit, for another copy of its row
        let opened = last_commands(&[&both[..3], &[limit(1), open_copy()]].concat());
        assert_eq!(
            opened,
            [
                Command::CloseCard(CardId(0)),
                show_nth_card(1, COPY, (1296.0, 60.0))
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_card_whose_window_failed_leaves_its_row_to_the_other_card_of_this_row() {
        let mut overlay = started();
        for event in [SHORTCUT, open_card("/Eikar#1"), PIN, open_copy()] {
            overlay.handle(event);
        }
        assert_eq!(overlay.forget(CardId(1)), None);
        assert_eq!(overlay.forget(CardId(0)), Some(told("/Eikar#1")));
    }

    /// Two cards can be unpinned at once: the one opened last leaves its window, the other one closes.
    /// The page can mark a row for its card and another one for its pair: neither closes for the other.
    #[tag(unit)]
    #[test]
    fn a_pair_is_told_closed_by_its_whole_name_whatever_card_shows_its_row() {
        let told_of = |events: &[Event]| -> Vec<Command> {
            let mut commands = last_commands(events);
            commands.retain(|command| {
                matches!(
                    command,
                    Command::TellCardClosed(_) | Command::TellPairClosed(_)
                )
            });
            commands
        };
        let open = [SHORTCUT, open_pair("spare:/Lydia#9")];
        let first = told_pair("spare:/Lydia#9");
        let alone = std::slice::from_ref(&first);
        for (next, told) in [
            (CLOSE_CARD, alone),
            (CLOSE_CARDS, alone),
            (FOLD, alone),
            // the row, its copy, or another pair takes the window
            (open_card("/Eikar#1"), alone),
            (open_copy(), alone),
            (open_pair("better:/Lydia#9"), alone),
            // still there
            (open_pair("spare:/Lydia#9"), &[]),
            (PIN, &[]),
        ] {
            let events = [&open[..], std::slice::from_ref(&next)].concat();
            assert_eq!(told_of(&events), told, "{next:?}");
        }
        // beside a pinned pair of the same row, the card of the row is told alone, and the reverse
        let beside = [&open[..], &[PIN, open_copy()]].concat();
        let close_second = from_card(1, PageMessage::CloseCard);
        assert_eq!(
            told_of(&[&beside[..], &[close_second]].concat()),
            [told("/Eikar#1")]
        );
        assert_eq!(told_of(&[&beside[..], &[CLOSE_CARD]].concat()), alone);
        // both at once
        let unpinned = [&beside[..], &[UNPIN, CLOSE_CARDS]].concat();
        assert_eq!(told_of(&unpinned), [told("/Eikar#1"), first]);
    }

    #[tag(unit)]
    #[test]
    fn a_pair_whose_window_failed_is_told_closed_whatever_card_shows_its_row() {
        let mut overlay = started();
        for event in [SHORTCUT, open_card("/Eikar#1"), PIN, open_pair("spare:/B")] {
            overlay.handle(event);
        }
        assert_eq!(overlay.forget(CardId(1)), Some(told_pair("spare:/B")));
    }

    #[tag(unit)]
    #[test]
    fn a_result_replaces_the_card_not_pinned_that_was_opened_last() {
        let open_3 = open_card("/Eikar#3");
        let address = "http://127.0.0.1:8080/overlay.html#/card/%2FEikar%233";
        let events = [&two_cards()[..], &[UNPIN, open_3.clone()]].concat();
        let second = CardId(1);
        assert_eq!(
            last_commands(&events),
            [
                Command::CloseCard(CardId(0)),
                Command::RaiseCard(second),
                Command::NavigateCard(second, address.to_owned()),
                Command::MoveCard(second, 1296.0, 60.0),
                told("/Eikar#1"),
                told("/Eikar#2"),
            ]
        );
        // the second card pinned in its turn: the first one is replaced, and becomes the last
        let pin_second = from_card(1, PageMessage::PinCard);
        let unpin_second = from_card(1, PageMessage::UnpinCard);
        let events = [&two_cards()[..], &[pin_second, UNPIN, open_3]].concat();
        assert_eq!(last_commands(&events), replace_card(address));
        let events = [&events[..], &[unpin_second, open_card("/Eikar#4")]].concat();
        let address = address.replace("233", "234");
        let [raise, navigate, _] = replace_card(&address);
        assert_eq!(
            last_commands(&events),
            [
                Command::CloseCard(second),
                raise,
                navigate,
                told("/Eikar#2"),
                told("/Eikar#3")
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn beyond_the_limit_the_oldest_card_closes_even_pinned() {
        let mut overlay = started();
        overlay.handle(SHORTCUT);
        for rank in 0..10 {
            let opened = overlay.handle(open_card(&format!("/Eikar#{}", rank + 1)));
            assert_eq!(opened.len(), 1, "{opened:?}");
            overlay.handle(from_card(rank, PageMessage::PinCard));
        }
        // ten cards until the backend says another limit
        let (opened, logs) = captured(|| overlay.handle(open_card("/Eikar#11")));
        assert_eq!(opened.len(), 3, "{opened:?}");
        assert_eq!([&opened[..1], &opened[2..]].concat(), close_card(0));
        assert!(matches!(
            opened[1],
            Command::ShowCard {
                card: CardId(10),
                ..
            }
        ));
        let line = "Oldest card closed: at most 10 cards are open".to_owned();
        assert_eq!(logs, [(Level::INFO, line)]);

        // a lower limit counts at the next opening. The card not pinned is replaced first
        assert_eq!(overlay.handle(limit(8)), []);
        let (opened, logs) = captured(|| overlay.handle(open_card("/Eikar#12")));
        assert_eq!(opened[..2], [1, 2].map(|id| Command::CloseCard(CardId(id))));
        assert!(matches!(opened[3], Command::NavigateCard(CardId(10), _)));
        let rows = ["/Eikar#11", "/Eikar#2", "/Eikar#3"];
        // the place of a card that closes is free
        assert_eq!(opened[4], Command::MoveCard(CardId(10), 1616.0, 60.0));
        assert_eq!(opened[5..], rows.map(told));
        assert_eq!(logs.len(), 2, "{logs:?}");
    }

    #[tag(unit)]
    #[test]
    fn a_card_is_pinned_then_unpinned_and_its_page_learns_it() {
        let open = [SHORTCUT, open_card("/Eikar#1")];
        for (events, command) in [
            (&[PIN][..], Some(navigate_card(PINNED_1))),
            (&[PIN, PIN], None),
            (&[UNPIN], None),
            (&[PIN, UNPIN], Some(navigate_card(CARD_1))),
        ] {
            let events = [&open[..], events].concat();
            assert_eq!(
                last_commands(&events),
                Vec::from_iter(command),
                "{events:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_pinned_card_stays_frozen_while_the_overlay_is_folded() {
        for gesture in [SHORTCUT, TOGGLE, FOLD] {
            let events = [&two_cards()[..], &[gesture]].concat();
            assert_eq!(
                last_commands(&events),
                [
                    &[Command::FreezeCard(CardId(0))],
                    &close_card(1)[..],
                    &FOLDED,
                    &[Command::TellPanel(CARD, false)],
                ]
                .concat()
            );
        }
        for (opening, commands) in [
            (SHORTCUT, &[][..]),
            (TOGGLE, &[]),
            (TRAY_SETTINGS, &[navigate(SETTINGS)]),
        ] {
            let events = [&two_cards()[..], &[FOLD, opening]].concat();
            let unfreeze = [Command::UnfreezeCard(CardId(0))];
            let tell = [Command::TellPanel(CARD, true)];
            assert_eq!(
                last_commands(&events),
                [commands, &unfreeze, &OPENED, &tell].concat()
            );
        }
        // already open: nothing to give back
        let events = [&two_cards()[..], &[TRAY_SETTINGS, TRAY_SETTINGS]].concat();
        assert_eq!(last_commands(&events), [Command::ShowPanel]);
    }

    /// The page of a card can send a message just before the fold, received after it.
    #[tag(unit)]
    #[test]
    fn a_pinned_card_unpinned_or_closed_too_late_closes_and_does_nothing_else() {
        let folded = [&two_cards()[..], &[FOLD]].concat();
        for (message, commands) in [
            (UNPIN, &close_card(0)[..]),
            (CLOSE_CARD, &close_card(0)),
            (PIN, &[]),
            (GRAB, &[]),
            (drag(5, 5), &[]),
        ] {
            let events = [&folded[..], std::slice::from_ref(&message)].concat();
            assert_eq!(last_commands(&events), commands, "{message:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_card_follows_the_mouse_from_where_it_was_grabbed() {
        let mut overlay = started();
        for event in [SHORTCUT, open_card("/Eikar#1"), content_height(CARD, 300)] {
            overlay.handle(event);
        }
        let to = |left: f64, top: f64| vec![Command::MoveCard(CardId(0), left, top)];
        // not grabbed yet
        assert_eq!(overlay.handle(drag(10, 10)), []);
        assert_eq!(overlay.handle(GRAB), [Command::RaiseCard(CardId(0))]);
        assert_eq!(overlay.handle(drag(0, 0)), []);
        assert_eq!(overlay.handle(drag(-10, 20)), to(1286.0, 80.0));
        assert_eq!(overlay.handle(drag(-10, 21)), to(1286.0, 81.0));
        assert_eq!(overlay.handle(drag(-11, 21)), to(1285.0, 81.0));
        // stopped by the corner of the screen, then back from where the mouse is
        assert_eq!(overlay.handle(drag(5000, 5000)), to(1616.0, 780.0));
        assert_eq!(overlay.handle(drag(6000, 6000)), []);
        assert_eq!(overlay.handle(drag(100, 700)), to(1396.0, 760.0));
        // the next move starts from the new place
        overlay.handle(GRAB);
        assert_eq!(overlay.handle(drag(1, 1)), to(1397.0, 761.0));
    }

    #[tag(unit)]
    #[test]
    fn a_fold_ends_the_move_of_a_pinned_card_which_keeps_its_place() {
        let events = [&two_cards()[..], &[GRAB, drag(-900, 0), FOLD, SHORTCUT]].concat();
        let late = [&events[..], &[drag(5, 5)]].concat();
        assert_eq!(last_commands(&late), []);
        let again = [&events[..], &[GRAB, drag(1, 0)]].concat();
        assert_eq!(
            last_commands(&again),
            [Command::MoveCard(CardId(0), 397.0, 60.0)]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_moved_card_that_grows_goes_up_to_stay_inside_the_screen() {
        let mut overlay = started();
        for event in [
            SHORTCUT,
            open_card("/Eikar#1"),
            content_height(CARD, 200),
            GRAB,
            drag(0, 5000),
        ] {
            overlay.handle(event);
        }
        assert_eq!(
            overlay.handle(content_height(CARD, 300)),
            [
                Command::MoveCard(CardId(0), 1296.0, 780.0),
                Command::ResizeCard(CardId(0), 300.0)
            ]
        );
        // it keeps its height while the player goes on with the move
        assert_eq!(
            overlay.handle(drag(0, 4000)),
            [],
            "the bottom of the screen still"
        );
    }

    /// Folds the overlay, takes it to a screen of this size and opens it again. Gives the places
    /// of the cards there.
    fn brought_to(overlay: &mut Overlay, width: u32, height: u32) -> Vec<(CardId, Place)> {
        overlay.handle(FOLD);
        overlay.fit(&places_at(OverlayPlace::Centre, width, height));
        let cards = overlay.bring_cards();
        overlay.handle(SHORTCUT);
        cards
    }

    const fn card_at(left: f64, top: f64, width: f64, height: f64) -> Place {
        Place {
            left,
            top,
            width,
            height,
        }
    }

    #[tag(unit)]
    #[test]
    fn every_open_card_goes_to_the_new_screen_at_the_same_place() {
        let mut overlay = started();
        for event in [
            SHORTCUT,
            open_card("/Eikar#1"),
            GRAB,
            drag(-1000, 100),
            PIN,
            open_card("/Eikar#2"),
            from_card(1, PageMessage::PinCard),
        ] {
            overlay.handle(event);
        }
        let cards = |first, second| vec![(CardId(0), first), (CardId(1), second)];
        assert_eq!(
            brought_to(&mut overlay, 2560, 1440),
            cards(
                card_at(296.0, 160.0, 304.0, 728.0),
                card_at(1296.0, 60.0, 304.0, 728.0)
            )
        );
        // whole inside a smaller screen, where a card is shorter
        assert_eq!(
            brought_to(&mut overlay, 1000, 500),
            cards(
                card_at(296.0, 26.0, 304.0, 474.0),
                card_at(696.0, 26.0, 304.0, 474.0)
            )
        );
        // and narrower
        assert_eq!(
            brought_to(&mut overlay, 480, 900),
            cards(
                card_at(296.0, 26.0, 152.0, 728.0),
                card_at(328.0, 26.0, 152.0, 728.0)
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_card_keeps_the_height_of_its_content_from_a_screen_to_another() {
        for (content, on_low, on_high) in [
            (300, 300.0, 300.0),
            (600, 474.0, 600.0),
            // higher than a card at its opening
            (929, 474.0, 929.0),
            (2000, 474.0, 1054.0),
        ] {
            let mut overlay = started();
            for event in [
                SHORTCUT,
                open_card("/Eikar#1"),
                content_height(CARD, content),
                PIN,
            ] {
                overlay.handle(event);
            }
            for (height, expected) in [(500, on_low), (1080, on_high)] {
                let cards = brought_to(&mut overlay, 1920, height);
                assert_eq!(cards[0].1.height, expected, "{content} on {height}");
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_card_too_high_for_the_place_of_a_new_card_goes_there_as_low_as_the_screen_lets_it() {
        let mut overlay = started();
        for event in [SHORTCUT, open_card("/Eikar#1")] {
            overlay.handle(event);
        }
        assert_eq!(
            overlay.handle(content_height(CARD, 1040)),
            [
                Command::MoveCard(CardId(0), 1296.0, 40.0),
                Command::ResizeCard(CardId(0), 1040.0)
            ]
        );
        assert_eq!(
            overlay.handle(open_copies("/Eikar#1")),
            [
                show_copies(1296.0),
                Command::MoveCard(CardId(0), 1616.0, 40.0)
            ]
        );
    }

    /// The page gives the height of the next item only once it shows it.
    #[tag(unit)]
    #[test]
    fn a_card_that_went_up_for_an_item_comes_back_to_its_opening_place_for_a_lower_one() {
        let to = |left: f64, top: f64| Command::MoveCard(CardId(0), left, top);
        let height = |height: f64| Command::ResizeCard(CardId(0), height);
        let next = [SHORTCUT, open_card("/Eikar#1"), content_height(CARD, 900)];
        let started_there = || {
            let mut overlay = started_on(1536, 864);
            let last = next.iter().map(|event| overlay.handle(event.clone()));
            assert_eq!(last.last().unwrap(), [to(1104.0, 26.0), height(838.0)]);
            // still too high to go down
            assert_eq!(overlay.handle(open_card("/Eikar#2")), replace_card(CARD_2));
            overlay
        };
        let mut overlay = started_there();
        let low = content_height(CARD, 300);
        assert_eq!(
            overlay.handle(low.clone()),
            [to(1104.0, 60.0), height(300.0)]
        );
        // the same item then keeps its top while it fits there
        overlay.handle(content_height(CARD, 900));
        assert_eq!(overlay.handle(low.clone()), [height(300.0)]);
        // until it is placed again
        let mut overlay = started_there();
        overlay.handle(open_copies("/Eikar#2"));
        assert_eq!(
            overlay.handle(low.clone()),
            [to(1232.0, 60.0), height(300.0)]
        );
        // a card that the player has pinned or moved in the meantime keeps it too
        for gestures in [&[PIN][..], &[GRAB, drag(-10, 0)]] {
            let mut overlay = started_there();
            for gesture in gestures {
                overlay.handle(gesture.clone());
            }
            let commands = overlay.handle(low.clone());
            assert_eq!(commands, [height(300.0)], "{gestures:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn on_the_new_screen_a_card_follows_the_same_rules_as_one_opened_there() {
        let mut overlay = started();
        for event in [SHORTCUT, open_card("/Eikar#1"), PIN] {
            overlay.handle(event);
        }
        brought_to(&mut overlay, 1920, 500);
        // it takes its room
        assert_eq!(
            overlay.handle(open_card("/Eikar#2")),
            [Command::ShowCard {
                card: CardId(1),
                address: CARD_2.to_owned(),
                place: card_at(1616.0, 26.0, 304.0, 474.0),
            }]
        );
        overlay.handle(from_card(1, PageMessage::CloseCard));
        // it grows within the limits of this screen
        assert_eq!(
            overlay.handle(content_height(CARD, 700)),
            [Command::ResizeCard(CardId(0), 474.0)]
        );
        overlay.handle(GRAB);
        assert_eq!(
            overlay.handle(drag(9999, 9999)),
            [Command::MoveCard(CardId(0), 1616.0, 26.0)]
        );
        // no longer pinned, its window takes the next item
        overlay.handle(UNPIN);
        assert_eq!(overlay.handle(open_card("/Eikar#2")), replace_card(CARD_2));
    }

    #[tag(unit)]
    #[test]
    fn a_card_follows_the_panel_to_its_new_place_unless_the_player_has_pinned_or_moved_it() {
        let beside = Command::MoveCard(CardId(0), 944.0, 60.0);
        for (gestures, moves) in [
            (&[][..], &[beside][..]),
            (&[PIN], &[]),
            (&[GRAB, drag(1, 0)], &[]),
        ] {
            let mut overlay = started();
            overlay.handle(SHORTCUT);
            overlay.handle(open_card("/Eikar#1"));
            for gesture in gestures {
                overlay.handle(gesture.clone());
            }
            overlay.fit(&places_at(OverlayPlace::Right, 1920, 1080));
            assert_eq!(overlay.arrange(None), moves, "{gestures:?}");
        }
    }

    /// The window of the card is still the one that the player has moved.
    #[tag(unit)]
    #[test]
    fn a_card_that_replaces_another_keeps_its_place() {
        let mut overlay = started();
        for event in [
            SHORTCUT,
            open_card("/Eikar#1"),
            GRAB,
            drag(100, 0),
            open_card("/Eikar#2"),
        ] {
            overlay.handle(event);
        }
        // the move ends with the card replaced
        assert_eq!(overlay.handle(drag(5, 0)), []);
        overlay.handle(GRAB);
        assert_eq!(
            overlay.handle(drag(1, 0)),
            [Command::MoveCard(CardId(0), 1397.0, 60.0)]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_card_whose_window_failed_opens_again() {
        let mut overlay = started();
        overlay.handle(SHORTCUT);
        overlay.handle(open_card("/Eikar#1"));
        assert_eq!(overlay.forget(CardId(1)), None);
        assert_eq!(
            overlay.handle(open_card("/Eikar#1")),
            [Command::RaiseCard(CardId(0))]
        );
        assert_eq!(overlay.forget(CardId(0)), Some(told("/Eikar#1")));
        assert_eq!(
            overlay.handle(open_card("/Eikar#1")),
            [show_nth_card(1, CARD_1, (1296.0, 60.0))]
        );
    }

    #[tag(unit)]
    #[test]
    fn closing_the_card_leaves_the_panel_open() {
        assert_eq!(
            last_commands(&[SHORTCUT, open_card("/Eikar#1"), CLOSE_CARD]),
            close_card(0)
        );
        assert_eq!(
            last_commands(&[SHORTCUT, open_card("/Eikar#1"), CLOSE_CARD, FOLD]),
            FOLDED
        );
    }

    #[tag(unit)]
    #[test]
    fn the_panel_closes_the_cards_that_are_not_pinned() {
        let mut overlay = started();
        for event in two_cards() {
            overlay.handle(event);
        }
        let (commands, logs) = captured(|| overlay.handle(CLOSE_CARDS));
        assert_eq!(commands, close_card(1));
        assert_eq!(logs, []);
        // the pinned card is still open where it was, the other one opens again
        assert_eq!(
            overlay.handle(open_card("/Eikar#1")),
            [Command::RaiseCard(CardId(0))]
        );
        assert_eq!(
            overlay.handle(open_card("/Eikar#2")),
            [show_nth_card(2, CARD_2, (1616.0, 60.0))]
        );

        let two_unpinned = [&two_cards()[..], &[UNPIN, CLOSE_CARDS]].concat();
        assert_eq!(
            last_commands(&two_unpinned),
            [
                Command::CloseCard(CardId(0)),
                Command::CloseCard(CardId(1)),
                told("/Eikar#1"),
                told("/Eikar#2"),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_panel_closes_nothing_without_a_card_that_is_not_pinned() {
        for before in [
            &[SHORTCUT][..],
            &[SHORTCUT, open_card("/Eikar#1"), PIN],
            &[&two_cards()[..], &[FOLD]].concat(),
        ] {
            let mut overlay = started();
            for event in before {
                overlay.handle(event.clone());
            }
            let nothing = captured(|| overlay.handle(CLOSE_CARDS));
            assert_eq!(nothing, (vec![], vec![]), "{before:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn folding_the_panel_closes_the_card_first() {
        for gesture in [SHORTCUT, TOGGLE, FOLD] {
            assert_eq!(
                last_commands(&[SHORTCUT, open_card("/Eikar#1"), gesture]),
                [&close_card(0)[..], &FOLDED].concat()
            );
        }
        assert_eq!(
            last_commands(&[SHORTCUT, open_card("/Eikar#1"), FOLD, SHORTCUT]),
            OPENED
        );
    }

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn the_view_already_shown_is_not_loaded_again() {
        assert_eq!(last_commands(&[SHORTCUT, OPEN_SEARCH]), []);
        assert_eq!(last_commands(&[SHORTCUT, OPEN_SETTINGS, OPEN_SETTINGS]), []);
    }

    #[tag(unit)]
    #[test]
    fn the_card_stays_beside_the_settings() {
        assert_eq!(
            last_commands(&[SHORTCUT, open_card("/Eikar#1"), OPEN_SETTINGS, CLOSE_CARD]),
            close_card(0)
        );
    }

    #[tag(unit)]
    #[test]
    fn the_panel_opens_again_on_the_last_view_it_showed() {
        for gesture in [SHORTCUT, TOGGLE] {
            let mut overlay = started();
            overlay.handle(SHORTCUT);
            overlay.handle(OPEN_SETTINGS);
            assert_eq!(overlay.handle(FOLD), FOLDED);
            assert_eq!(overlay.handle(gesture), OPENED);
            // the settings are still there: only the search has to be loaded
            assert_eq!(overlay.handle(OPEN_SETTINGS), []);
            assert_eq!(overlay.handle(OPEN_SEARCH), [navigate(SEARCH)]);
        }
    }

    #[tag(unit)]
    #[test]
    fn the_icon_opens_the_settings_even_when_the_overlay_is_folded() {
        assert_eq!(
            last_commands(&[TRAY_SETTINGS]),
            [&[navigate(SETTINGS)][..], &OPENED].concat()
        );
        assert_eq!(
            last_commands(&[SHORTCUT, TRAY_SETTINGS]),
            [navigate(SETTINGS), Command::ShowPanel]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_icon_gives_the_keyboard_again_to_the_settings_already_open() {
        assert_eq!(
            last_commands(&[TRAY_SETTINGS, TRAY_SETTINGS]),
            [Command::ShowPanel]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_icon_that_opens_the_settings_keeps_the_card() {
        assert_eq!(
            last_commands(&[SHORTCUT, open_card("/Eikar#1"), TRAY_SETTINGS, CLOSE_CARD]),
            close_card(0)
        );
    }

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn the_panel_takes_the_height_of_its_content_up_to_its_first_height_and_the_card_up_to_the_screen()
     {
        let mut overlay = started();
        overlay.handle(SHORTCUT);
        overlay.handle(open_card("/Eikar#1"));
        for (content, panel, card) in [
            (1, 1.0, 1.0),
            (543, 543.0, 543.0),
            (544, 544.0, 544.0),
            (545, 544.0, 545.0),
            (728, 544.0, 728.0),
            (729, 544.0, 729.0),
            (1020, 544.0, 1020.0),
        ] {
            assert_eq!(
                overlay.handle(content_height(Window::Panel, content)),
                [Command::ResizePanel(panel)]
            );
            assert_eq!(
                overlay.handle(content_height(CARD, content)),
                [Command::ResizeCard(CardId(0), card)]
            );
        }
        // no longer whole under its top
        assert_eq!(
            overlay.handle(content_height(CARD, u32::MAX)),
            [
                Command::MoveCard(CardId(0), 1296.0, 26.0),
                Command::ResizeCard(CardId(0), 1054.0)
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn no_window_grows_higher_than_a_small_screen() {
        let mut overlay = started_on(800, 400);
        overlay.handle(SHORTCUT);
        overlay.handle(open_card("/Eikar#1"));
        assert_eq!(
            overlay.handle(content_height(Window::Panel, 500)),
            [Command::ResizePanel(374.0)]
        );
        assert_eq!(
            overlay.handle(content_height(CARD, 500)),
            [Command::ResizeCard(CardId(0), 374.0)]
        );
    }

    #[tag(unit)]
    #[test]
    fn on_another_screen_the_windows_take_the_height_of_their_content_up_to_its_limits() {
        let mut overlay = started();
        let on = |width, height| places_at(OverlayPlace::Centre, width, height);
        assert_eq!(overlay.fit(&on(800, 400)), None);
        assert_eq!(
            overlay.handle(content_height(Window::Panel, 300)),
            [Command::ResizePanel(300.0)]
        );
        assert_eq!(
            overlay.handle(content_height(Window::Panel, 500)),
            [Command::ResizePanel(374.0)]
        );
        // the whole height of the content is kept for a higher screen
        assert_eq!(overlay.fit(&on(1920, 1080)), Some(500.0));
        assert_eq!(overlay.fit(&on(800, 300)), Some(274.0));
    }

    /// The hidden panel loads its page before its first opening: it then opens at the right size.
    #[tag(unit)]
    #[test]
    fn a_folded_overlay_takes_the_height_of_its_contents_too() {
        let folded = [&two_cards()[..], &[FOLD]].concat();
        for before in [&[][..], &folded] {
            let events = [before, &[content_height(Window::Panel, 300)]].concat();
            assert_eq!(last_commands(&events), [Command::ResizePanel(300.0)]);
        }
        let events = [&folded[..], &[content_height(CARD, 300)]].concat();
        assert_eq!(
            last_commands(&events),
            [Command::ResizeCard(CardId(0), 300.0)]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_card_already_closed_asks_for_nothing() {
        for closed in [CLOSE_CARD, FOLD] {
            for message in [
                content_height(CARD, 300),
                PIN,
                UNPIN,
                GRAB,
                CLOSE_CARD,
                ESCAPE_FROM_CARD,
            ] {
                let events = [SHORTCUT, open_card("/Eikar#1"), closed.clone(), message];
                assert_eq!(last_commands(&events), [], "{events:?}");
            }
        }
        // the open list of the copies stays
        let closed = [
            SHORTCUT,
            open_card("/Eikar#1"),
            open_copies("/Eikar#1"),
            CLOSE_CARD,
        ];
        let escape = [&closed[..], &[ESCAPE_FROM_CARD]].concat();
        assert_eq!(last_commands(&escape), []);
    }

    #[tag(unit)]
    #[test]
    fn the_band_keeps_its_height() {
        assert_eq!(last_commands(&[content_height(Window::Band, 300)]), []);
        assert_eq!(
            last_commands(&[SHORTCUT, content_height(Window::Band, 300)]),
            []
        );
    }

    #[tag(unit)]
    #[test]
    fn closing_a_card_when_none_is_shown_does_nothing() {
        assert_eq!(last_commands(&[SHORTCUT, CLOSE_CARD]), []);
    }

    #[tag(unit)]
    #[test]
    fn the_panel_folds_with_its_card_when_the_player_goes_back_to_the_game() {
        for gesture in [SHORTCUT, TOGGLE] {
            assert_eq!(last_commands(&[gesture, OURS, GAME, GAME]), FOLDED);
        }
        assert_eq!(
            last_commands(&[TRAY_SETTINGS, OURS, open_card("/Eikar#1"), GAME, GAME]),
            [&close_card(0)[..], &FOLDED].concat()
        );
        // folded for good: the shortcut opens it again
        assert_eq!(
            last_commands(&[SHORTCUT, OURS, GAME, GAME, GAME, SHORTCUT]),
            OPENED
        );
    }

    #[tag(unit)]
    #[test]
    fn a_foreground_lost_for_an_instant_does_not_fold_the_panel() {
        for looks in [
            &[OURS, GAME, OURS, GAME][..],
            &[OURS, OURS, OURS],
            &[OURS, GAME, NOBODY],
            &[OURS, NOBODY, NOBODY, NOBODY],
            // two looks at the game, but not in a row
            &[OURS, GAME, OTHER, GAME],
        ] {
            // still open: the shortcut folds it
            let events = [&[SHORTCUT], looks, &[SHORTCUT]].concat();
            assert_eq!(last_commands(&events), FOLDED, "{looks:?}");
        }
    }

    /// Windows may give the foreground late, or refuse it: the game then keeps the keyboard and
    /// the player folds the panel.
    #[tag(unit)]
    #[test]
    fn a_panel_that_has_not_had_the_foreground_since_its_opening_does_not_fold() {
        for before in [
            &[SHORTCUT][..],
            // opened again: what was seen before no longer counts
            &[SHORTCUT, OURS, GAME, SHORTCUT, SHORTCUT],
            &[SHORTCUT, OURS, GAME, TRAY_SETTINGS],
        ] {
            let events = [before, &[GAME, GAME, GAME, SHORTCUT]].concat();
            assert_eq!(last_commands(&events), FOLDED, "{before:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn another_application_than_the_game_leaves_the_panel_open_until_the_game_comes_back() {
        assert_eq!(last_commands(&[SHORTCUT, OURS, OTHER, OTHER, OTHER]), []);
        assert_eq!(
            last_commands(&[SHORTCUT, OURS, OTHER, OTHER, GAME, GAME]),
            FOLDED
        );
        // the overlay has not had the foreground: the player folds the panel
        assert_eq!(last_commands(&[SHORTCUT, OTHER, GAME, GAME, GAME]), []);
    }

    #[tag(unit)]
    #[test]
    fn the_overlay_stops_on_the_order_of_the_icon_or_without_its_backend() {
        for event in [TRAY_STOP, Event::BackendLost] {
            assert_eq!(last_commands(std::slice::from_ref(&event)), [STOP]);
            assert_eq!(
                last_commands(&[SHORTCUT, open_card("/Eikar#1"), event]),
                [STOP]
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn closing_the_panel_stops_the_overlay_as_asked_by_the_player_only_while_it_is_open() {
        let asked = [Command::Stop(StopCause::AskedInPanel)];
        assert_eq!(last_commands(&[SHORTCUT, Event::PanelClosed]), asked);
        // no key reaches a hidden panel: another program closes it
        assert_eq!(last_commands(&[Event::PanelClosed]), [STOP]);
        assert_eq!(last_commands(&[SHORTCUT, FOLD, Event::PanelClosed]), [STOP]);
    }

    #[tag(unit)]
    #[test]
    fn only_the_page_of_the_panel_stops_the_overlay_even_folded_since() {
        for (from, commands) in [
            (Window::Band, &[][..]),
            (Window::Panel, &[Command::Stop(StopCause::AskedInPanel)]),
            (Window::Card(CardId(0)), &[]),
        ] {
            let quit = page(from, PageMessage::Quit);
            for before in [&[][..], &[SHORTCUT, open_card("/Eikar#1")]] {
                let events = [before, std::slice::from_ref(&quit)].concat();
                assert_eq!(last_commands(&events), commands, "{events:?}");
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn the_shortcut_of_the_settings_is_taken_folded_or_open() {
        let taken = [Command::TakeShortcut(OverlayShortcut::default())];
        assert_eq!(last_commands(&[shortcut_chosen()]), taken);
        assert_eq!(last_commands(&[SHORTCUT, shortcut_chosen()]), taken);
    }

    #[tag(unit)]
    #[test]
    fn the_place_of_the_settings_is_taken_folded_or_open() {
        for place in OverlayPlace::ALL {
            let chosen = Event::PlaceChosen(place);
            let taken = [Command::TakePlace(place)];
            assert_eq!(last_commands(std::slice::from_ref(&chosen)), taken);
            assert_eq!(last_commands(&[SHORTCUT, chosen]), taken);
        }
    }

    #[tag(unit)]
    #[test]
    fn the_page_of_the_panel_alone_asks_the_shortcut_or_a_reading_of_the_settings() {
        for (message, command) in [
            (PageMessage::AskShortcut, Command::TellShortcut),
            (PageMessage::SettingsSaved, Command::ReadSettings),
        ] {
            for (from, commands) in [
                (Window::Band, &[][..]),
                (Window::Panel, std::slice::from_ref(&command)),
                (CARD, &[]),
            ] {
                let ask = page(from, message.clone());
                for before in [&[][..], &[SHORTCUT, open_card("/Eikar#1")]] {
                    let events = [before, std::slice::from_ref(&ask)].concat();
                    assert_eq!(last_commands(&events), commands, "{events:?}");
                }
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_stopped_overlay_does_nothing_more() {
        for event in [
            shortcut_chosen(),
            Event::PlaceChosen(OverlayPlace::Left),
            ASK_SHORTCUT,
            SETTINGS_SAVED,
            ASK_PANEL,
            from_card(0, PageMessage::AskPanel),
            page(Window::Panel, PageMessage::Opacity(35)),
            QUIT,
            CLOSE_CARDS,
            SHORTCUT,
            TRAY_SETTINGS,
            TRAY_STOP,
            Event::BackendLost,
            Event::PanelClosed,
            content_height(Window::Panel, 300),
            content_height(CARD, 300),
        ] {
            assert_eq!(last_commands(&[TRAY_STOP, event]), []);
        }
    }

    /// Every kind of event, with two rows of the search, a copy of the first one and the messages of the first card.
    fn every_event() -> Vec<Event> {
        vec![
            SHORTCUT,
            TOGGLE,
            page(Window::Panel, PageMessage::Toggle),
            FOLD,
            ESCAPE,
            ESCAPE_FROM_CARD,
            ESCAPE_FROM_COPIES,
            open_card("/Eikar#1"),
            open_card("/Eikar#2"),
            open_copy(),
            page(Window::Copies, PageMessage::OpenCard(copy())),
            open_copies("/Eikar#1"),
            open_copies("/Eikar#2"),
            CLOSE_COPIES,
            page(Window::Copies, PageMessage::CloseCopies),
            NEXT_COPY,
            content_height(Window::Copies, 300),
            limit(1),
            CLOSE_CARD,
            CLOSE_CARDS,
            PIN,
            UNPIN,
            GRAB,
            drag(-50, 50),
            OPEN_SETTINGS,
            OPEN_SEARCH,
            content_height(Window::Panel, 300),
            content_height(CARD, 300),
            TRAY_SETTINGS,
            TRAY_STOP,
            Event::BackendLost,
            Event::PanelClosed,
            OURS,
            GAME,
            OTHER,
            NOBODY,
            shortcut_chosen(),
            Event::PlaceChosen(OverlayPlace::Left),
            ASK_SHORTCUT,
            SETTINGS_SAVED,
            ASK_PANEL,
            from_card(0, PageMessage::AskPanel),
            QUIT,
        ]
    }

    /// Every sequence of `length` events.
    fn sequences(length: usize) -> Vec<Vec<Event>> {
        (0..length).fold(vec![vec![]], |shorter, _| {
            shorter
                .iter()
                .flat_map(|start| {
                    every_event().into_iter().map(|event| {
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
            | Command::MovePanel(..)
            | Command::NavigatePanel(_)
            | Command::ShowCard { .. }
            | Command::NavigateCard(..)
            | Command::RaiseCard(_)
            | Command::MoveCard(..)
            | Command::FreezeCard(_)
            | Command::UnfreezeCard(_)
            | Command::CloseCard(_)
            | Command::ShowCopies { .. }
            | Command::NavigateCopies(_)
            | Command::RaiseCopies
            | Command::MoveCopies(..)
            | Command::CloseCopies
            | Command::ResizeCopies(_)
            | Command::ResizePanel(_)
            | Command::ResizeCard(..)
            | Command::ResizePair(..)
            | Command::TakeShortcut(_)
            | Command::TakePlace(_)
            | Command::ShowBand
            | Command::TellShortcut
            | Command::TellCardClosed(_)
            | Command::TellPairClosed(_)
            | Command::TellCopiesClosed(_)
            | Command::TellCopyKey(_)
            | Command::TellPanel(..)
            | Command::TellOpacity(..)
            | Command::ReadSettings
            | Command::Stop(_) => None,
        }
    }

    /// A card, as the commands leave it.
    #[derive(Clone, Debug, PartialEq)]
    struct ShownCard {
        id: CardId,
        address: String,
        place: Place,
        frozen: bool,
    }

    impl ShownCard {
        fn is_pinned(&self) -> bool {
            self.address.ends_with("/pinned")
        }
    }

    /// The windows, as the commands leave them.
    #[derive(Clone, Debug, PartialEq)]
    struct Windows {
        band_shown: bool,
        panel_shown: bool,
        panel_address: String,
        /// The last one is above the others.
        cards: Vec<ShownCard>,
        /// The address of the list of the copies and its place, none when it is closed.
        copies: Option<(String, Place)>,
        panel_height: f64,
        panel_left: f64,
        /// The window that has the keyboard, the game when there is none.
        keyboard: Option<Window>,
        stopped: bool,
        /// What each page was told of the panel, in the order of the commands.
        told_open: Vec<(Window, bool)>,
    }

    impl Windows {
        fn at_start() -> Windows {
            Windows {
                band_shown: false,
                panel_shown: false,
                panel_address: SEARCH.to_owned(),
                cards: vec![],
                copies: None,
                panel_height: 544.0,
                panel_left: 640.0,
                keyboard: None,
                stopped: false,
                told_open: vec![],
            }
        }

        /// The addresses of the rows that have a card, in order, each one once.
        fn rows(&self) -> Vec<String> {
            let row = |card: &ShownCard| {
                let row = card.address.split("/copy/").next().unwrap();
                row.trim_end_matches("/pinned").to_owned()
            };
            let mut rows: Vec<_> = self.cards.iter().map(row).collect();
            rows.sort_unstable();
            rows.dedup();
            rows
        }

        /// The card `id`, which a command never names once it is closed.
        fn card(&mut self, id: CardId) -> &mut ShownCard {
            self.cards.iter_mut().find(|card| card.id == id).unwrap()
        }

        fn apply(&mut self, command: &Command) {
            self.keyboard = keyboard_given_to(command).or(self.keyboard);
            match command {
                Command::ShowPanel => self.panel_shown = true,
                Command::HidePanel => {
                    self.panel_shown = false;
                    self.keyboard = None;
                }
                Command::MovePanel(left, _) => self.panel_left = *left,
                Command::NavigatePanel(address) => self.panel_address.clone_from(address),
                Command::ShowCard {
                    card,
                    address,
                    place,
                } => self.cards.push(ShownCard {
                    id: *card,
                    address: address.clone(),
                    place: *place,
                    frozen: false,
                }),
                Command::NavigateCard(id, address) => self.card(*id).address.clone_from(address),
                Command::RaiseCard(id) => {
                    let raised = self.card(*id).clone();
                    self.cards.retain(|card| card.id != *id);
                    self.cards.push(raised);
                }
                Command::MoveCard(id, left, top) => {
                    let place = &mut self.card(*id).place;
                    (place.left, place.top) = (*left, *top);
                }
                Command::FreezeCard(id) => self.card(*id).frozen = true,
                Command::UnfreezeCard(id) => self.card(*id).frozen = false,
                Command::CloseCard(id) => {
                    self.card(*id);
                    self.cards.retain(|card| card.id != *id);
                }
                Command::ShowCopies { address, place } => {
                    // one list at most
                    assert_eq!(self.copies, None);
                    self.copies = Some((address.clone(), *place));
                }
                // a list that is closed takes no other command
                Command::NavigateCopies(address) => {
                    self.copies.as_mut().unwrap().0.clone_from(address);
                }
                Command::RaiseCopies => assert!(self.copies.is_some()),
                Command::MoveCopies(left, top) => {
                    let place = &mut self.copies.as_mut().unwrap().1;
                    (place.left, place.top) = (*left, *top);
                }
                Command::CloseCopies => assert!(self.copies.take().is_some()),
                Command::ResizeCopies(height) => {
                    self.copies.as_mut().unwrap().1.height = *height;
                }
                Command::ResizePanel(height) => self.panel_height = *height,
                Command::ResizeCard(id, height) => {
                    let place = &mut self.card(*id).place;
                    (place.width, place.height) = (304.0, *height);
                }
                Command::ResizePair(id, height) => {
                    let place = &mut self.card(*id).place;
                    (place.width, place.height) = (618.0, *height);
                }
                Command::TakeShortcut(_)
                | Command::TakePlace(_)
                | Command::TellShortcut
                | Command::TellCardClosed(_)
                | Command::TellPairClosed(_)
                | Command::TellCopiesClosed(_)
                | Command::TellOpacity(..)
                | Command::ReadSettings => {}
                Command::TellCopyKey(_) => assert!(self.copies.is_some()),
                Command::TellPanel(window, open) => self.told_open.push((*window, *open)),
                Command::ShowBand => self.band_shown = true,
                Command::Stop(_) => self.stopped = true,
            }
        }
    }

    /// Runs every sequence of three events after several starts, and gives `check` each event
    /// with the windows before it, its commands and the windows after it.
    fn at_each_event(check: impl Fn(&Event, &Windows, &[Command], &Windows)) {
        let sequences = sequences(3);
        let placed = [CENTRE];
        let one_card = [CENTRE, SHORTCUT, open_card("/Eikar#1")];
        let two_cards = [&placed[..], &two_cards()].concat();
        let folded = [&two_cards[..], &[FOLD]].concat();
        let two_unpinned = [&two_cards[..], &[UNPIN]].concat();
        let list = [&one_card[..], &[open_copies("/Eikar#1")]].concat();
        for start in [
            &[][..],
            &placed,
            &one_card,
            &two_cards,
            &folded,
            &two_unpinned,
            &list,
        ] {
            for sequence in &sequences {
                let mut overlay = unplaced(1920, 1080);
                let mut windows = Windows::at_start();
                for event in start.iter().chain(sequence) {
                    let before = windows.clone();
                    let commands = overlay.handle(event.clone());
                    for command in &commands {
                        windows.apply(command);
                    }
                    check(event, &before, &commands, &windows);
                }
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn no_window_takes_the_keyboard_without_a_gesture_of_the_player() {
        let gestures = [SHORTCUT, TOGGLE, TRAY_SETTINGS];
        at_each_event(|event, _, commands, _| {
            let given = commands.iter().filter_map(keyboard_given_to).count();
            assert!(given <= usize::from(gestures.contains(event)), "{event:?}");
        });
    }

    #[tag(unit)]
    #[test]
    fn nothing_opens_before_the_band_is_shown() {
        at_each_event(|event, before, _, after| {
            if !after.band_shown {
                let opened = (after.panel_shown, after.cards.len(), &after.copies);
                assert_eq!(opened, (false, 0, &None), "{event:?} from {before:?}");
            }
        });
    }

    #[tag(unit)]
    #[test]
    fn the_panel_has_the_keyboard_when_it_opens_and_the_game_when_it_is_folded() {
        at_each_event(|event, before, _, after| {
            let keyboard = after.panel_shown.then_some(Window::Panel);
            assert_eq!(after.keyboard, keyboard, "{event:?} from {before:?}");
        });
    }

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn the_folded_overlay_only_shows_pinned_cards_and_all_are_frozen() {
        at_each_event(|event, before, _, after| {
            for card in &after.cards {
                let expected = (true, !after.panel_shown);
                let is = (card.is_pinned() || after.panel_shown, card.frozen);
                assert_eq!(is, expected, "{event:?} from {before:?}");
            }
        });
    }

    #[tag(unit)]
    #[test]
    fn the_list_of_the_copies_is_never_open_without_the_panel() {
        at_each_event(|event, before, _, after| {
            let open = after.copies.is_some();
            assert!(open <= after.panel_shown, "{event:?} from {before:?}");
        });
    }

    #[tag(unit)]
    #[test]
    fn the_panel_leaves_its_place_only_for_a_list_of_the_copies_which_stands_against_it() {
        at_each_event(|event, before, _, after| {
            let beside_panel = |(_, list): &(String, Place)| {
                [656.0, -320.0].contains(&(list.left - after.panel_left))
            };
            let for_a_list = after.copies.as_ref().is_some_and(beside_panel);
            let expected = after.panel_left == 640.0 || for_a_list;
            assert!(expected, "{event:?} from {before:?} to {after:?}");
        });
    }

    /// Whatever closes the list, or shows another row in it. A list asked once the overlay is folded
    /// is told too: it does not open.
    #[tag(unit)]
    #[test]
    fn a_row_whose_copies_are_no_longer_listed_is_told_to_the_page_of_the_panel() {
        at_each_event(|event, before, commands, after| {
            let row = |windows: &Windows| windows.copies.as_ref().map(|(row, _)| row.clone());
            let folded = before.band_shown && !before.panel_shown && !before.stopped;
            let refused = match event {
                Event::Page(Window::Panel, PageMessage::OpenCopies(key)) if folded => {
                    Some(View::Copies(key.clone()).address(INTERFACE))
                }
                _ => None,
            };
            let left = row(before).filter(|_| row(before) != row(after));
            let told = commands.iter().filter_map(|command| match command {
                Command::TellCopiesClosed(key) => Some(View::Copies(key.clone())),
                _ => None,
            });
            let told: Vec<_> = told.map(|list| list.address(INTERFACE)).collect();
            assert_eq!(
                told,
                Vec::from_iter(left.or(refused)),
                "{event:?} from {before:?}"
            );
        });
    }

    #[tag(unit)]
    #[test]
    fn a_fold_closes_no_pinned_card() {
        at_each_event(|event, before, _, after| {
            if before.panel_shown && !after.panel_shown {
                let pinned = |windows: &Windows| {
                    let pinned = windows.cards.iter().filter(|card| card.is_pinned());
                    pinned.map(|card| card.id).collect::<Vec<_>>()
                };
                assert_eq!(pinned(before), pinned(after), "{event:?} from {before:?}");
            }
        });
    }

    #[tag(unit)]
    #[test]
    fn a_card_asked_for_is_the_only_one_that_is_not_pinned() {
        at_each_event(|event, before, _, after| {
            let open = before.panel_shown && !before.stopped;
            if let Event::Page(_, PageMessage::OpenCard(item)) = event
                && open
            {
                let asked = address_of(item);
                for card in &after.cards {
                    let expected = card.is_pinned() || card.address == asked;
                    assert!(expected, "{event:?} from {before:?}");
                }
            }
        });
    }

    #[tag(unit)]
    #[test]
    fn two_cards_never_show_the_same_row_nor_the_same_copy() {
        at_each_event(|event, before, _, after| {
            let mut items: Vec<&str> = after
                .cards
                .iter()
                .map(|card| card.address.trim_end_matches("/pinned"))
                .collect();
            items.sort_unstable();
            items.dedup();
            assert_eq!(items.len(), after.cards.len(), "{event:?} from {before:?}");
        });
    }

    #[tag(unit)]
    #[test]
    fn the_band_and_a_card_ask_whether_the_panel_is_open_and_the_panel_does_not() {
        let folded = [&two_cards()[..], &[FOLD]].concat();
        for (before, open) in [(&two_cards()[..], true), (&folded, false)] {
            for (from, told) in [
                (Window::Band, Some(Window::Band)),
                (CARD, Some(CARD)),
                (Window::Panel, None),
                // closed, or never opened
                (Window::Card(CardId(7)), None),
            ] {
                let ask = page(from, PageMessage::AskPanel);
                let events = [before, &[ask]].concat();
                let told = told.map(|window| Command::TellPanel(window, open));
                assert_eq!(last_commands(&events), Vec::from_iter(told), "{from:?}");
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn the_opacity_of_the_slider_goes_to_every_page_shown_but_the_panel_even_folded() {
        let folded = [&two_cards()[..], &[FOLD]].concat();
        let pair = [SHORTCUT, open_pair(WITH)];
        let second = Window::Card(CardId(1));
        for (before, pages) in [
            (&[][..], &[Window::Band][..]),
            (&two_cards(), &[Window::Band, CARD, second]),
            // the card that is not pinned closed with the fold
            (&folded, &[Window::Band, CARD]),
            (&pair, &[Window::Band, CARD]),
            (
                &[SHORTCUT, open_copies("/Eikar#1")],
                &[Window::Band, Window::Copies],
            ),
        ] {
            for percent in [10, 100] {
                let slider = page(Window::Panel, PageMessage::Opacity(percent));
                let told = pages
                    .iter()
                    .map(|page| Command::TellOpacity(*page, percent));
                // the same opacity again goes again: the overlay keeps nothing
                let events = [before, &[slider.clone(), slider]].concat();
                assert_eq!(last_commands(&events), Vec::from_iter(told), "{before:?}");
            }
        }
    }

    /// A page that was told, or that asked once loaded, always knows the state of the panel.
    #[tag(unit)]
    #[test]
    fn the_band_and_the_open_cards_are_told_when_the_panel_opens_or_folds() {
        at_each_event(|event, before, _, after| {
            let mut told = after.told_open[before.told_open.len()..].to_vec();
            if before.panel_shown == after.panel_shown {
                // only the page that asks
                let asks = matches!(event, Event::Page(_, PageMessage::AskPanel));
                assert!(told.len() <= usize::from(asks), "{event:?} from {before:?}");
            } else {
                let cards = after.cards.iter().map(|card| Window::Card(card.id));
                let pages = [Window::Band].into_iter().chain(cards);
                let mut expected: Vec<_> = pages.map(|page| (page, after.panel_shown)).collect();
                let by_page = |(page, _): &(Window, bool)| format!("{page:?}");
                expected.sort_by_key(by_page);
                told.sort_by_key(by_page);
                assert_eq!(told, expected, "{event:?} from {before:?}");
            }
        });
    }

    /// Whatever closes a card, or shows another item in its window. A row can have several cards,
    /// one of them for each of its copies: it is told with the last one.
    #[tag(unit)]
    #[test]
    fn every_row_left_without_a_card_is_told_once_to_the_page_of_the_panel() {
        at_each_event(|event, before, commands, after| {
            let open = after.rows();
            let mut closed = before.rows();
            closed.retain(|row| !open.contains(row));
            let mut told: Vec<_> = commands
                .iter()
                .filter_map(|command| match command {
                    Command::TellCardClosed(key) => Some(address_of(&row(key))),
                    _ => None,
                })
                .collect();
            told.sort_unstable();
            assert_eq!(told, closed, "{event:?} from {before:?}");
        });
    }

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn only_the_height_of_a_content_resizes_a_window() {
        let heights = [Window::Panel, Window::Copies, CARD].map(|from| content_height(from, 300));
        at_each_event(|event, before, _, after| {
            if heights.contains(event) {
                return;
            }
            assert_eq!(before.panel_height, after.panel_height, "{event:?}");
            for card in &before.cards {
                for same in after.cards.iter().filter(|other| other.id == card.id) {
                    assert_eq!(card.place.height, same.place.height, "{event:?}");
                }
            }
        });
    }

    #[tag(unit)]
    #[test]
    fn every_command_but_an_opening_a_raise_a_resize_the_place_or_the_shortcut_changes_the_windows()
    {
        at_each_event(|event, before, commands, _| {
            let mut windows = before.clone();
            for command in commands {
                let previous = windows.clone();
                windows.apply(command);
                // an opening gives the keyboard again, a card may be above the others already,
                // a page may give the same height twice, and the settings the same place
                if !matches!(
                    command,
                    Command::ShowPanel
                        | Command::RaiseCard(_)
                        | Command::ResizePanel(_)
                        | Command::ResizeCard(..)
                        | Command::ResizePair(..)
                        | Command::RaiseCopies
                        | Command::ResizeCopies(_)
                        | Command::TakeShortcut(_)
                        | Command::TakePlace(_)
                        | Command::TellShortcut
                        | Command::TellCardClosed(_)
                        | Command::TellPairClosed(_)
                        | Command::TellCopiesClosed(_)
                        | Command::TellCopyKey(_)
                        | Command::TellPanel(..)
                        | Command::ReadSettings
                ) {
                    assert_ne!(windows, previous, "{event:?} from {before:?}");
                }
            }
        });
    }

    #[tag(unit)]
    #[test]
    fn nothing_moves_once_the_overlay_is_stopped() {
        at_each_event(|event, before, commands, _| {
            if before.stopped {
                assert_eq!(commands, [], "{event:?}");
            }
        });
    }
}
