//! The text of an error for the logs: its own text, then that of each of its causes.

use std::error::Error;
use std::fmt;

/// Writes an error, then the chain of its `source()`, separated by `": "`
/// (`text: source: source of the source`). The text of an error does not repeat its cause,
/// so a log that writes an error goes through it so as not to lose that cause.
pub struct ErrorChain<'a>(pub &'a dyn Error);

impl fmt::Display for ErrorChain<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)?;
        let mut cause = self.0.source();
        while let Some(source) = cause {
            write!(f, ": {source}")?;
            cause = source.source();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::ErrorChain;

    #[derive(Debug, thiserror::Error)]
    #[error("no backup folder configured")]
    struct Alone;

    #[derive(Debug, thiserror::Error)]
    #[error("move interrupted")]
    struct Wrapping(#[source] Alone);

    #[tag(unit)]
    #[test]
    fn an_error_is_followed_by_its_source() {
        assert_eq!(
            ErrorChain(&Wrapping(Alone)).to_string(),
            "move interrupted: no backup folder configured"
        );
    }

    #[derive(Debug, thiserror::Error)]
    #[error("archive failed")]
    struct Outer(#[source] Wrapping);

    #[tag(unit)]
    #[test]
    fn every_source_of_the_chain_follows_in_order() {
        assert_eq!(
            ErrorChain(&Outer(Wrapping(Alone))).to_string(),
            "archive failed: move interrupted: no backup folder configured"
        );
    }

    #[tag(unit)]
    #[test]
    fn an_error_without_source_is_written_alone() {
        assert_eq!(
            ErrorChain(&Alone).to_string(),
            "no backup folder configured"
        );
    }
}
