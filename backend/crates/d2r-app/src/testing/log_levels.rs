//! Hand-written switch of the level of the logs for the tests: every level applied is kept,
//! shared by the clones of the switch.

use std::sync::{Arc, Mutex};

use crate::settings::log_level::{LogLevel, LogLevelSwitch};

/// Switch of the level of the logs that only notes the levels applied.
#[derive(Clone, Default)]
pub struct FakeLogLevels(Arc<Mutex<Vec<LogLevel>>>);

impl FakeLogLevels {
    /// The levels applied, in order.
    pub fn applied(&self) -> Vec<LogLevel> {
        self.0.lock().expect("levels").clone()
    }
}

impl LogLevelSwitch for FakeLogLevels {
    fn set(&self, level: LogLevel) {
        self.0.lock().expect("levels").push(level);
    }
}
