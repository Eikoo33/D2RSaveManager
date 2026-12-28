---
type: C4 Component
title: Settings
status: stable
groma:
  id: settings
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/settings.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/settings/settings_store.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/settings/log_level.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/settings/settings_error_reports.rs
      symbol: to_error_report
    - scanner: rust
      file: backend/crates/d2r-app/src/settings/overlay_place.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/settings/overlay_shortcut.rs
  technology: Rust, crate d2r-app
description: Application settings and their validation
---

`AppSettings`: saves and backup folders, languages, mule pattern, scan and backup schedules, git options, miscellaneous-items display; detection of the default saves folder and validation of each update, through a `SettingsStore` port.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/settings.rs](../../../../../../backend/crates/d2r-app/src/settings.rs) | [backend/crates/d2r-infra/src/json_settings_store.rs](../../../../../../backend/crates/d2r-infra/src/json_settings_store.rs) | Loads and saves settings | SettingsStore port |
