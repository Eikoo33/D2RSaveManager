//! What the routes read, shared by all the requests ([`ApiState`]): the application, through
//! its inbound port [`Application`] of `d2r_app::inbound`, so that the router is tested with a
//! hand-written fake.

use std::sync::Arc;

use d2r_app::inbound::Application;

/// What the routes read, shared by all the requests.
#[derive(Clone)]
pub struct ApiState {
    /// The application.
    pub app: Arc<dyn Application>,
}
