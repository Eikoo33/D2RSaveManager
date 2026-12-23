//! Logic of the overlay shown above the game, without any window: what each event does
//! ([`Overlay`]), the messages of the page ([`PageMessage`]), the place of the windows
//! ([`Places`]) and the address each window loads ([`View`]).
//!
//! The logic receives events and returns the commands to apply to the windows. It reads
//! nothing from the game.

mod overlay;
mod page_message;
mod placement;
mod view;

pub use overlay::{Command, Event, Overlay, TrayOrder, Window};
pub use page_message::{PageMessage, RefusedMessage};
pub use placement::{Place, Places, Screen};
pub use view::View;
