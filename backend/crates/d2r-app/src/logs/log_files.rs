//! The log files of a process (the backend or the overlay), read line by line (`LogFiles` port); the adapter lives in
//! `d2r-infra`.

/// The log files: the current one, then the rolled ones, from the most recent.
pub trait LogFiles {
    /// The lines of the log file `number` (0 the current one, 1 the most recently rolled…),
    /// without their line feeds; none if it does not exist, no line for an unreadable one.
    fn lines(&self, number: usize) -> Option<Vec<String>>;
}
