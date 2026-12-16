---
id: TASK-39
title: Log management
status: To Do
assignee: []
created_date: '2026-12-16T19:02:15Z'
updated_date: '2026-12-16T19:34:51Z'
labels:
  - backend
  - installer
dependencies: []
references:
  - doc/technical/configuration.md
  - doc/technical/storage.md
type: feature
ordinal: 39000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's request (2026-12-10): to define with the user, then document in configuration.md and storage.md. Today: a single application log, logs/d2r-save-manager.log of the data folder (%USERPROFILE%\.d2r-save-manager by default), also on the console of d2r-server.exe (not of d2r-save-manager.exe); INFO level, not settable; English, local time; rolled by size only (d2r.log.max-size-mb, 10 MiB, .1.log to .5.log kept); the scan and backup histories are separate JSON files.

Questions to settle:
- which logs: what each level records (scans, backups, git commands and their output, HTTP requests, front-end errors never logged today), and whether git or the HTTP access get their own file;
- where: the folder (data folder, %LOCALAPPDATA%, a setting), and how the user finds it ("open the logs folder" in the interface or the icon menu, last lines shown in the interface);
- rolling and retention: by size, by day or both, number of files kept, compression, total size bounded;
- level: settable (setting, variable, per-module filter) and changeable without restart, DEBUG on demand;
- content: format (text or JSON lines), personal data written (paths with the user name, character names, git remote URL), what the installer logs.
<!-- SECTION:DESCRIPTION:END -->
