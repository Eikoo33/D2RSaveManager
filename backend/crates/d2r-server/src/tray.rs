//! The menu of the icon of the notification area, without its window: the actions it offers,
//! run through the application and the browser, and the status it shows (inbound adapter of
//! the session; the window and its event loop are in [`crate::tray_loop`]).

use std::net::SocketAddr;
use std::sync::Arc;

use d2r_app::backup::BackupError;
use d2r_app::time::local_time::DateTime;
use d2r_core::language::Language;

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
    /// Stops the backend, like Ctrl+C.
    Quit,
}

/// What the menu reads and runs in the application.
pub trait TrayFacade: Send + Sync {
    /// Whether the game is running.
    fn game_running(&self) -> bool;
    /// The last copy, none before the first one.
    fn last_copy(&self) -> Option<LastCopy>;
    /// The language of the interface (setting `language`).
    fn interface_language(&self) -> Language;
    /// Copies the saves now (`Manual`).
    fn backup_now(&self) -> Result<(), BackupError>;
    /// Scans the saves again (`Manual`).
    fn rescan_now(&self);
}

/// The last copy, as the menu shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LastCopy {
    /// Start, in milliseconds since 1970 on the clocks of the machine's time zone (local
    /// time).
    pub local_at: i64,
    /// The copy, or one of its files, failed.
    pub failed: bool,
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
        let text = |english, french| pick(language, english, french);
        let game = if self.app.game_running() {
            text("Game running", "Jeu lancé")
        } else {
            text("Game not running", "Jeu non lancé")
        };
        let last_copy = self.app.last_copy().map_or_else(
            || text("No backup yet", "Aucune copie").to_owned(),
            |last| {
                let local = DateTime::of(last.local_at);
                let label = text("Last backup:", "Dernière copie :");
                let failed = if last.failed {
                    text(" (failed)", " (échec)")
                } else {
                    ""
                };
                format!(
                    "{label} {:04}-{:02}-{:02} {:02}:{:02}{failed}",
                    local.year, local.month, local.day, local.hour, local.minute
                )
            },
        );
        TrayTexts {
            open: text("Open D2R Save Manager", "Ouvrir D2R Save Manager"),
            backup_now: text("Back up now", "Sauvegarder maintenant"),
            rescan: text("Rescan", "Rescanner"),
            quit: text("Quit", "Quitter"),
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
            TrayAction::Quit => {
                tracing::info!("Quit asked from the notification area");
                (self.quit)();
            }
        }
    }
}

/// `english` or `french`, following `language`.
fn pick(language: Language, english: &'static str, french: &'static str) -> &'static str {
    match language {
        Language::En => english,
        Language::Fr => french,
    }
}

#[cfg(test)]
pub(crate) mod fakes;

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::Ordering;

    use d2r_app::testing::log_capture::captured;
    use tracing::Level;

    use super::fakes::{FakeApp, FakeBrowser, tray};
    use super::{LastCopy, TrayAction, TrayTexts};

    #[test]
    fn the_status_shows_the_game_and_the_last_copy_in_local_time() {
        let browser = Arc::default();
        let app = FakeApp {
            game_running: true,
            // 2026-01-01T14:05:00 local time
            last_copy: Some(LastCopy {
                local_at: 1_767_276_300_000,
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
                quit: "Quit",
                game: "Game running",
                last_copy: "Last backup: 2026-01-01 14:05".to_owned(),
            }
        );
    }

    #[test]
    fn a_failed_last_copy_is_shown_as_failed() {
        let browser = Arc::default();
        let app = FakeApp {
            last_copy: Some(LastCopy {
                local_at: 1_767_276_300_000,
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

    #[test]
    fn the_texts_follow_the_language_of_the_interface() {
        let browser = Arc::default();
        let app = FakeApp {
            game_running: true,
            last_copy: Some(LastCopy {
                local_at: 1_767_276_300_000,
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
                backup_now: "Sauvegarder maintenant",
                rescan: "Rescanner",
                quit: "Quitter",
                game: "Jeu lancé",
                last_copy: "Dernière copie : 2026-01-01 14:05 (échec)".to_owned(),
            }
        );

        let app = FakeApp::default();
        app.french.store(true, Ordering::SeqCst);
        let (idle, _, _) = super::fakes::tray(app, &browser, "127.0.0.1:8080");
        let texts = idle.texts();
        assert_eq!(
            (texts.game, texts.last_copy.as_str()),
            ("Jeu non lancé", "Aucune copie")
        );
    }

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
