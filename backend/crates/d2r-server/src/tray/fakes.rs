//! Hand-written fakes of the ports of the menu of the icon.

use std::net::SocketAddr;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use d2r_app::backup::BackupError;
use d2r_app::inbound::{LastCopy, TrayFacade};
use d2r_core::language::Language;

use super::Tray;
use crate::browser::Browser;
use crate::overlay_control::OverlayControl;
use crate::overlay_control::fakes::control;

/// The application: its answers set by the test, what the menu asked recorded.
#[derive(Default)]
pub(crate) struct FakeApp {
    pub game_running: bool,
    pub last_copy: Option<LastCopy>,
    pub no_backup_folder: bool,
    /// The interface is in French, English otherwise.
    pub french: AtomicBool,
    /// What the menu asked: `status` for each read of the game, `backup`, `rescan`, `logs`.
    pub asked: Mutex<Vec<&'static str>>,
}

impl TrayFacade for FakeApp {
    fn game_running(&self) -> bool {
        self.asked.lock().unwrap().push("status");
        self.game_running
    }

    fn last_copy(&self) -> Option<LastCopy> {
        self.last_copy
    }

    fn interface_language(&self) -> Language {
        if self.french.load(Ordering::SeqCst) {
            Language::Fr
        } else {
            Language::En
        }
    }

    fn backup_now(&self) -> Result<(), BackupError> {
        self.asked.lock().unwrap().push("backup");
        if self.no_backup_folder {
            Err(BackupError::NoBackupFolder)
        } else {
            Ok(())
        }
    }

    fn rescan_now(&self) {
        self.asked.lock().unwrap().push("rescan");
    }

    fn open_logs_folder(&self) {
        self.asked.lock().unwrap().push("logs");
    }
}

/// The browser: the addresses opened.
#[derive(Default)]
pub(crate) struct FakeBrowser {
    pub opened: Mutex<Vec<String>>,
}

impl Browser for FakeBrowser {
    fn open(&self, url: &str) {
        self.opened.lock().unwrap().push(url.to_owned());
    }
}

/// The menu of `app` and `browser` served on `listening`, whose overlay never runs, and whether
/// it asked to quit.
pub(crate) fn tray(
    app: FakeApp,
    browser: &Arc<FakeBrowser>,
    listening: &str,
) -> (Tray, Arc<FakeApp>, Arc<AtomicBool>) {
    let nowhere = Path::new("no-data-folder");
    let overlay = Arc::new(control(&Arc::default(), listening, nowhere));
    tray_with(app, browser, overlay, listening)
}

/// [`tray`], with the overlay `overlay`.
pub(crate) fn tray_with(
    app: FakeApp,
    browser: &Arc<FakeBrowser>,
    overlay: Arc<OverlayControl>,
    listening: &str,
) -> (Tray, Arc<FakeApp>, Arc<AtomicBool>) {
    let app = Arc::new(app);
    let quit = Arc::new(AtomicBool::new(false));
    let asked = Arc::clone(&quit);
    let tray = Tray::new(
        app.clone(),
        browser.clone(),
        overlay,
        listening.parse::<SocketAddr>().unwrap(),
        Box::new(move || asked.store(true, Ordering::SeqCst)),
    );
    (tray, app, quit)
}
