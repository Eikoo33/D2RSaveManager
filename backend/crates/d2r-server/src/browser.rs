//! Opening of the interface in the default browser of the user, and of a folder in the file
//! explorer (`FolderOpener` port of `d2r-app`), both by `explorer.exe`.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use d2r_app::folder_opener::FolderOpener;

/// What opens an address of the interface, or a folder.
pub trait Browser {
    /// Opens `url` (or a folder, by its path), without waiting for it.
    fn open(&self, url: &str);
}

/// The folders opened by a browser: `explorer.exe` opens a folder given by its path like an
/// address.
pub struct InExplorer(pub Arc<dyn Browser + Send + Sync>);

impl FolderOpener for InExplorer {
    /// Creates `folder` if it is missing, then opens it; a folder that cannot be created is
    /// logged, and not opened.
    fn open(&self, folder: &Path) {
        match fs::create_dir_all(folder) {
            Ok(()) => self.0.open(&folder.display().to_string()),
            Err(error) => {
                tracing::warn!("Cannot create the folder {}: {error}", folder.display());
            }
        }
    }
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
    use std::fs;
    use std::sync::Arc;

    use d2r_app::folder_opener::FolderOpener;
    use d2r_app::testing::log_capture::captured;
    use d2r_test_tag::tag;
    use tempfile::TempDir;
    use tracing::Level;

    use super::{Browser, InExplorer, Program};
    use crate::tray::fakes::FakeBrowser;

    #[tag(unit)]
    #[test]
    fn a_folder_is_created_if_missing_then_opened_by_the_browser() {
        let dir = TempDir::new().expect("temporary folder");
        let browser = Arc::new(FakeBrowser::default());
        let logs = dir.path().join("data").join("logs");
        let ((), logged) = captured(|| InExplorer(browser.clone()).open(&logs));
        assert!(logs.is_dir());
        // an existing folder is opened as it is
        InExplorer(browser.clone()).open(&logs);
        let path = logs.display().to_string();
        assert_eq!(*browser.opened.lock().unwrap(), [path.clone(), path]);
        assert_eq!(logged, []);
    }

    #[tag(unit)]
    #[test]
    fn a_folder_that_cannot_be_created_is_logged_and_not_opened() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(dir.path().join("data"), "a file").unwrap();
        let browser = Arc::new(FakeBrowser::default());
        let logs = dir.path().join("data").join("logs");
        let ((), logged) = captured(|| InExplorer(browser.clone()).open(&logs));
        assert_eq!(*browser.opened.lock().unwrap(), [""; 0]);
        assert_eq!(logged.len(), 1, "{logged:?}");
        assert_eq!(logged[0].0, Level::WARN);
        let refusal = format!("Cannot create the folder {}: ", logs.display());
        assert!(logged[0].1.starts_with(&refusal), "{logged:?}");
    }

    #[tag(unit)]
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

    #[tag(integration)]
    #[test]
    fn a_program_launched_logs_nothing() {
        // a harmless program of Windows in place of a browser
        let ((), logged) = captured(|| Program("where.exe").open("http://h:1/"));
        assert_eq!(logged, []);
    }
}
