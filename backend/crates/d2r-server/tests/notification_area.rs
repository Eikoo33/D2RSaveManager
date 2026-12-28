//! The icon of the application in the real notification area of the session, shown for an
//! instant then removed (its own process: winit allows one event loop per process).

use std::sync::Arc;

use d2r_app::backup::BackupError;
use d2r_app::inbound::{LastCopy, TrayFacade};
use d2r_app::testing::log_capture::captured;
use d2r_core::language::Language;
use d2r_server::browser::Browser;
use d2r_server::notification_area;
use d2r_server::tray::Tray;
use d2r_test_tag::tag;

/// An application whose menu is never used.
struct Idle;

impl TrayFacade for Idle {
    fn game_running(&self) -> bool {
        false
    }

    fn last_copy(&self) -> Option<LastCopy> {
        None
    }

    fn interface_language(&self) -> Language {
        Language::En
    }

    fn backup_now(&self) -> Result<(), BackupError> {
        Ok(())
    }

    fn rescan_now(&self) {}

    fn open_logs_folder(&self) {}
}

/// A browser that is never opened.
struct NoBrowser;

impl Browser for NoBrowser {
    fn open(&self, _url: &str) {}
}

#[tag(integration)]
#[test]
fn the_icon_is_shown_in_the_notification_area_then_removed() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let _context = runtime.enter();
    let tray = Tray::new(
        Arc::new(Idle),
        Arc::new(NoBrowser),
        "127.0.0.1:1".parse().unwrap(),
        Box::new(|| {}),
    );

    // removed at once: dropping the value returned removes the icon, also on a failure
    let (shown, logs) = captured(|| notification_area::show(tray));
    drop(shown);

    assert_eq!(logs, []);
}
