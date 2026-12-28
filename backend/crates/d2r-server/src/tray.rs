//! The menu of the icon of the notification area, without its window: the actions it offers
//! (the folder of the logs opened like `POST /api/logs/open-folder`), run through the
//! application and the browser, and the status it shows (inbound adapter of
//! the session; the window and its event loop are in [`crate::tray_loop`]).

use std::net::SocketAddr;
use std::sync::Arc;

use d2r_app::backup::BackupError;
use d2r_app::inbound::TrayFacade;
use d2r_core::translations::{text, text_with};

use crate::browser::Browser;
use crate::single_instance::interface_url;

/// What the menu of the icon offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayAction {
    /// Opens the interface in the browser.
    Open,
    /// Backs up the saves now.
    BackupNow,
    /// Scans the saves again.
    Rescan,
    /// Opens the folder of the logs in the file explorer.
    OpenLogs,
    /// Stops the backend, like Ctrl+C.
    Quit,
}

/// The texts of the menu, in the language of the interface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrayTexts {
    /// Opens the interface.
    pub open: &'static str,
    /// Backs up now.
    pub backup_now: &'static str,
    /// Scans again.
    pub rescan: &'static str,
    /// Opens the folder of the logs.
    pub open_logs: &'static str,
    /// Stops the backend.
    pub quit: &'static str,
    /// Whether the game is running.
    pub game: &'static str,
    /// The last copy.
    pub last_copy: String,
}

/// Shows the menu given in the notification area, until the value returned is dropped.
pub type ShowTray = Box<dyn FnOnce(Tray) -> Box<dyn Send> + Send>;

/// The menu of the icon.
pub struct Tray {
    app: Arc<dyn TrayFacade>,
    browser: Arc<dyn Browser + Send + Sync>,
    url: String,
    quit: Box<dyn Fn() + Send + Sync>,
}

impl Tray {
    /// The menu of `app` served on `listening`, opened in `browser`; `quit` asks the backend
    /// to stop.
    pub fn new(
        app: Arc<dyn TrayFacade>,
        browser: Arc<dyn Browser + Send + Sync>,
        listening: SocketAddr,
        quit: Box<dyn Fn() + Send + Sync>,
    ) -> Tray {
        Tray {
            app,
            browser,
            url: interface_url(&listening.ip().to_string(), listening.port()),
            quit,
        }
    }

    /// The texts of the menu, in the language of the interface read now: its actions, the
    /// game, then the last copy.
    pub fn texts(&self) -> TrayTexts {
        let language = self.app.interface_language();
        let label = |key| text(language, key);
        let game = if self.app.game_running() {
            label("tray.gameRunning")
        } else {
            label("tray.gameNotRunning")
        };
        let last_copy = self.app.last_copy().map_or_else(
            || label("tray.noBackup").to_owned(),
            |last| {
                let local = last.at;
                let date = format!(
                    "{:04}-{:02}-{:02} {:02}:{:02}",
                    local.year, local.month, local.day, local.hour, local.minute
                );
                let key = if last.failed {
                    "tray.lastBackupFailed"
                } else {
                    "tray.lastBackup"
                };
                text_with(language, key, &[("date", &date)])
            },
        );
        TrayTexts {
            open: label("tray.open"),
            backup_now: label("tray.backupNow"),
            rescan: label("tray.rescan"),
            open_logs: label("tray.openLogs"),
            quit: label("tray.quit"),
            game,
            last_copy,
        }
    }

    /// Runs `action`; a failure is logged.
    pub fn run(&self, action: TrayAction) {
        match action {
            TrayAction::Open => self.browser.open(&self.url),
            TrayAction::BackupNow => match self.app.backup_now() {
                Ok(()) => {}
                Err(BackupError::NoBackupFolder) => {
                    tracing::warn!("Cannot back up now: no backup folder is configured");
                }
            },
            TrayAction::Rescan => self.app.rescan_now(),
            TrayAction::OpenLogs => self.app.open_logs_folder(),
            TrayAction::Quit => {
                tracing::info!("Quit asked from the notification area");
                (self.quit)();
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod fakes;

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::Ordering;

    use d2r_app::inbound::LastCopy;
    use d2r_app::testing::log_capture::captured;
    use d2r_app::time::local_time::DateTime;
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::fakes::{FakeApp, FakeBrowser, tray};
    use super::{TrayAction, TrayTexts};

    #[tag(unit)]
    #[test]
    fn the_status_shows_the_game_and_the_last_copy_in_local_time() {
        let browser = Arc::default();
        let app = FakeApp {
            game_running: true,
            // 2026-01-01T14:05:00 local time
            last_copy: Some(LastCopy {
                at: DateTime::of(1_767_276_300_000),
                failed: false,
            }),
            ..FakeApp::default()
        };
        let (tray, _, _) = tray(app, &browser, "127.0.0.1:8080");
        assert_eq!(
            tray.texts(),
            TrayTexts {
                open: "Open D2R Save Manager",
                backup_now: "Back up now",
                rescan: "Rescan",
                open_logs: "Open the logs folder",
                quit: "Quit",
                game: "Game running",
                last_copy: "Last backup: 2026-01-01 14:05".to_owned(),
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn a_failed_last_copy_is_shown_as_failed() {
        let browser = Arc::default();
        let app = FakeApp {
            last_copy: Some(LastCopy {
                at: DateTime::of(1_767_276_300_000),
                failed: true,
            }),
            ..FakeApp::default()
        };
        let (tray, _, _) = tray(app, &browser, "127.0.0.1:8080");
        assert_eq!(
            tray.texts().last_copy,
            "Last backup: 2026-01-01 14:05 (failed)"
        );
    }

    #[tag(unit)]
    #[test]
    fn the_status_before_any_copy_and_without_the_game() {
        let browser = Arc::default();
        let (tray, _, _) = tray(FakeApp::default(), &browser, "127.0.0.1:8080");
        let texts = tray.texts();
        assert_eq!(
            (texts.game, texts.last_copy.as_str()),
            ("Game not running", "No backup yet")
        );
    }

    #[tag(unit)]
    #[test]
    fn the_texts_follow_the_language_of_the_interface() {
        let browser = Arc::default();
        let app = FakeApp {
            game_running: true,
            last_copy: Some(LastCopy {
                at: DateTime::of(1_767_276_300_000),
                failed: true,
            }),
            ..FakeApp::default()
        };
        app.french.store(true, Ordering::SeqCst);
        let (tray, _, _) = tray(app, &browser, "127.0.0.1:8080");
        assert_eq!(
            tray.texts(),
            TrayTexts {
                open: "Ouvrir D2R Save Manager",
                backup_now: "Faire un backup maintenant",
                rescan: "Rescanner",
                open_logs: "Ouvrir le dossier des journaux",
                quit: "Quitter",
                game: "Jeu lancé",
                last_copy: "Dernier backup : 2026-01-01 14:05 (échec)".to_owned(),
            }
        );

        let app = FakeApp::default();
        app.french.store(true, Ordering::SeqCst);
        let (idle, _, _) = super::fakes::tray(app, &browser, "127.0.0.1:8080");
        let texts = idle.texts();
        assert_eq!(
            (texts.game, texts.last_copy.as_str()),
            ("Jeu non lancé", "Aucun backup")
        );
    }

    #[tag(unit)]
    #[test]
    fn open_shows_the_interface_on_the_address_listened_on() {
        let browser = Arc::new(FakeBrowser::default());
        for (listening, url) in [
            ("127.0.0.1:18191", "http://127.0.0.1:18191/"),
            ("[::1]:18191", "http://[::1]:18191/"),
            // a server listening on every address is reached on the local machine
            ("0.0.0.0:18191", "http://127.0.0.1:18191/"),
            ("[::]:18191", "http://[::1]:18191/"),
        ] {
            let (tray, _, _) = tray(FakeApp::default(), &browser, listening);
            tray.run(TrayAction::Open);
            assert_eq!(browser.opened.lock().unwrap().pop().as_deref(), Some(url));
        }
    }

    #[tag(unit)]
    #[test]
    fn back_up_now_and_rescan_go_to_the_application() {
        let browser = Arc::default();
        let (tray, app, quit) = tray(FakeApp::default(), &browser, "127.0.0.1:8080");
        let (_, logs) = captured(|| {
            tray.run(TrayAction::BackupNow);
            tray.run(TrayAction::Rescan);
        });
        assert_eq!(*app.asked.lock().unwrap(), ["backup", "rescan"]);
        assert!(logs.is_empty(), "{logs:?}");
        assert!(!quit.load(Ordering::SeqCst));
    }

    #[tag(unit)]
    #[test]
    fn open_the_logs_folder_goes_to_the_application() {
        let browser = Arc::default();
        let (tray, app, quit) = tray(FakeApp::default(), &browser, "127.0.0.1:8080");
        let (_, logs) = captured(|| tray.run(TrayAction::OpenLogs));
        assert_eq!(*app.asked.lock().unwrap(), ["logs"]);
        assert!(logs.is_empty(), "{logs:?}");
        assert!(browser.opened.lock().unwrap().is_empty());
        assert!(!quit.load(Ordering::SeqCst));
    }

    #[tag(unit)]
    #[test]
    fn a_copy_without_a_folder_is_logged() {
        let browser = Arc::default();
        let app = FakeApp {
            no_backup_folder: true,
            ..FakeApp::default()
        };
        let (tray, _, _) = tray(app, &browser, "127.0.0.1:8080");
        let (_, logs) = captured(|| tray.run(TrayAction::BackupNow));
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "Cannot back up now: no backup folder is configured".to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn quit_asks_the_backend_to_stop() {
        let browser = Arc::default();
        let (tray, app, quit) = tray(FakeApp::default(), &browser, "127.0.0.1:8080");
        let (_, logs) = captured(|| tray.run(TrayAction::Quit));
        assert!(quit.load(Ordering::SeqCst));
        assert!(app.asked.lock().unwrap().is_empty());
        assert_eq!(
            logs,
            [(
                Level::INFO,
                "Quit asked from the notification area".to_owned()
            )]
        );
    }
}
