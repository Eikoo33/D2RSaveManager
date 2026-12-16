---
id: TASK-41
title: Tauri desktop client
status: To Do
assignee: []
created_date: '2026-12-16T19:02:20Z'
updated_date: '2026-12-16T19:34:52Z'
labels:
  - backend
  - frontend
  - installer
dependencies: []
references:
  - doc/technical/architecture.md
type: feature
ordinal: 41000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Long term, not decided (formerly an optional step of the migration, removed from it on 2026-12-10). The notification-area icon, the single instance and the launch at logon already exist without Tauri. Prerequisite: the ergonomics review of the Vue front end. What would remain:
- a d2r-desktop crate: a native WebView2 window showing the Vue front end, with the same assembly as d2r-server;
- Windows notifications: backup done or failed, game detected;
- automatic update with tauri-plugin-updater, each update verified with a free key pair of the project (private key in a GitHub secret given to release.yml), release.yml publishing the installer and latest.json;
- front end: only the transport of api.ts changes (httpTransport today, tauriTransport later);
- security: strict CSP, capabilities limited to the application's commands, no remote resource.

Two integration options: A. embedded local HTTP (the window loads the front end from d2r-http on a free port; no front-end change, the API stays available, but a port stays open and two paths must stay consistent); B. Tauri commands (each route becomes an invoke command calling the same use case; no port, faster, but a tauriTransport to write and the REST API disappears unless A is kept). Recommendation: A first, B if the port is to be removed; the hexagonal architecture allows both without touching the business logic.
<!-- SECTION:DESCRIPTION:END -->
