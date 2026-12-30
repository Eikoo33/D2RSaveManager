//! The overlay shown above the game.
//!
//! Its logic has no window: what each event does ([`Overlay`]), the messages of the page
//! ([`PageMessage`]), the place of the windows ([`Places`]) and the address each window loads
//! ([`View`]). It receives events and returns the commands to apply to the windows. The module
//! `session` creates these windows and moves them through a trait. The real ones are in
//! [`native`].
//!
//! The overlay reads nothing from the game and never simulates a key. It asks Windows which window
//! is the one of the game and where it is (`game_window`), never what this window holds.

mod backend;
mod channel;
mod desktop;
mod event;
mod game_window;
mod look;
pub mod native;
mod overlay;
mod page_guard;
mod page_message;
mod page_order;
mod placement;
mod session;
mod settings_answer;
mod shell;
mod shortcut;
pub mod startup;
mod view;
mod win32;

pub use desktop::launch;
pub use overlay::{CardId, Command, Event, Foreground, Overlay, StopCause, TrayOrder, Window};
pub use page_message::{PageMessage, RefusedMessage};
pub use placement::{Place, Places, Screen};
pub use shell::Failure;
pub use view::{CardItem, View};
