---
type: C4 Component
title: Notification-area icon
status: stable
groma:
  id: notification-icon
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-server/src/tray.rs
    - scanner: rust
      file: backend/crates/d2r-server/src/tray_loop.rs
    - scanner: rust
      file: backend/crates/d2r-server/src/notification_area.rs
  technology: Rust, crate d2r-server, tray-icon, winit
description: Tray icon and its menu
---

The icon of `d2r-save-manager.exe` in the Windows notification area, with its menu: open the interface, rescan, back up now, quit, and the last backup shown.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-server/src/tray.rs](../../../../../../backend/crates/d2r-server/src/tray.rs) | [backend/crates/d2r-app/src/facade.rs](../../../../../../backend/crates/d2r-app/src/facade.rs) | Rescans and backs up | TrayFacade port |
| [backend/crates/d2r-server/src/tray.rs](../../../../../../backend/crates/d2r-server/src/tray.rs) | [backend/crates/d2r-server/src/overlay_control.rs](../../../../../../backend/crates/d2r-server/src/overlay_control.rs) | Starts and stops the overlay | Rust |
