//! The notification area of the Windows session (`tray-icon`): the icon of the application
//! and its menu, their events read by the loop of [`crate::tray_loop`]. Kept to the calls of
//! `tray-icon` alone; its test shows the icon for an instant (`tests/notification_area.rs`).

use tray_icon::menu::{Menu, MenuEvent, MenuEventReceiver};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent, TrayIconEventReceiver};

use crate::tray::Tray;
use crate::tray_loop::{self, NotificationArea, TOOLTIP};

/// The notification area of the session, next to the clock.
pub struct ShellArea;

impl NotificationArea for ShellArea {
    type Icon = TrayIcon;

    fn create(&self, menu: Menu, icon: Icon) -> Result<TrayIcon, tray_icon::Error> {
        TrayIconBuilder::new()
            .with_icon(icon)
            .with_menu(Box::new(menu))
            .with_tooltip(TOOLTIP)
            .build()
    }

    fn menu_events(&self) -> &MenuEventReceiver {
        MenuEvent::receiver()
    }

    fn icon_events(&self) -> &TrayIconEventReceiver {
        TrayIconEvent::receiver()
    }
}

/// Shows the menu `tray` next to the clock, until the value returned is dropped.
pub fn show(tray: Tray) -> Box<dyn Send> {
    Box::new(tray_loop::show(ShellArea, tray))
}
