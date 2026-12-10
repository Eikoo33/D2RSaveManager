//! Opening of the interface in the default browser of the user.

use std::process::Command;

/// What opens an address of the interface.
pub trait Browser {
    /// Opens `url`, without waiting for it.
    fn open(&self, url: &str);
}

/// A program launched with the address as its argument.
pub struct Program(pub &'static str);

/// The default browser of the user, opened by `explorer.exe`.
pub const DEFAULT: Program = Program("explorer.exe");

impl Browser for Program {
    /// Launches the program on `url`; a program that cannot be launched is logged.
    fn open(&self, url: &str) {
        let program = self.0;
        if let Err(error) = Command::new(program).arg(url).spawn() {
            tracing::warn!("Cannot open {url} with {program}: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_app::testing::log_capture::captured;
    use tracing::Level;

    use super::{Browser, Program};

    #[test]
    fn a_program_that_cannot_be_launched_is_logged() {
        let ((), logged) = captured(|| Program("d2r-missing-browser.exe").open("http://h:1/"));
        assert_eq!(logged.len(), 1, "{logged:?}");
        assert_eq!(logged[0].0, Level::WARN);
        assert!(
            logged[0]
                .1
                .starts_with("Cannot open http://h:1/ with d2r-missing-browser.exe: "),
            "{logged:?}"
        );
    }

    #[test]
    fn a_program_launched_logs_nothing() {
        // a harmless program of Windows in place of a browser
        let ((), logged) = captured(|| Program("where.exe").open("http://h:1/"));
        assert_eq!(logged, []);
    }
}
