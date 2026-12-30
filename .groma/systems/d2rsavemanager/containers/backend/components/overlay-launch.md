---
type: C4 Component
title: Overlay launch
status: stable
groma:
  id: overlay-launch
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-server/src/overlay_control.rs
    - scanner: rust
      file: backend/crates/d2r-server/src/overlay_link.rs
    - scanner: rust
      file: backend/crates/d2r-server/src/game_follower.rs
  technology: Rust
description: Starts and stops the overlay from the application, with the game when the setting asks for it
---

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-server/src/overlay_control.rs](../../../../../../backend/crates/d2r-server/src/overlay_control.rs) | [backend/crates/d2r-overlay/src/main.rs](../../../../../../backend/crates/d2r-overlay/src/main.rs) | Starts the program | Windows process |
| [backend/crates/d2r-server/src/overlay_link.rs](../../../../../../backend/crates/d2r-server/src/overlay_link.rs) | [backend/crates/d2r-overlay/src/channel.rs](../../../../../../backend/crates/d2r-overlay/src/channel.rs) | Sends the icon's orders | Named pipe |
| [backend/crates/d2r-server/src/game_follower.rs](../../../../../../backend/crates/d2r-server/src/game_follower.rs) | [backend/crates/d2r-app/src/inbound.rs](../../../../../../backend/crates/d2r-app/src/inbound.rs) | Asks whether the game runs | TrayFacade port |
