//! What the routes read, shared by all the requests ([`ApiState`]): the application, through
//! its inbound port [`Application`] of `d2r_app::inbound`, so that the router is tested with a
//! hand-written fake, and the describer of the items.

use std::sync::Arc;

use d2r_app::inbound::Application;
use d2r_core::describe::item_describer::ItemDescriber;

/// What the routes read, shared by all the requests.
#[derive(Clone)]
pub struct ApiState {
    /// The application.
    pub app: Arc<dyn Application>,
    /// Describer of the items (members of a set): static game data, not a state of the
    /// application.
    pub describer: ItemDescriber<'static>,
}
