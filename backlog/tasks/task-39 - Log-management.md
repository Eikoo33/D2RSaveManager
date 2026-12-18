---
id: TASK-39
title: Log management
status: In Progress
assignee: []
created_date: '2026-12-16T19:02:15Z'
updated_date: '2026-12-18T13:24:35Z'
labels:
  - backend
  - frontend
  - installer
milestone: m-9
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

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A setting 'log level' (error, warn, info, debug; info by default) of the Settings tab changes what is written at once, without a restart
- [ ] #2 The number of rolled log files kept is a property (d2r.log.max-files, 5 by default), like the size of a file
- [ ] #3 Every git command of the backup is logged with its exit code and its error output; the URL of the remote is never written with a user name, a password or a token
- [ ] #4 Every HTTP request of the API writes one DEBUG line: method, path, status, duration
- [ ] #5 Every item moved writes one INFO line (item, origin, destination) and every refused move one line with its code
- [ ] #6 The folder of the Windows user is written %USERPROFILE% in every line of the log, in the file and on the console
- [ ] #7 The Settings window has two tabs, Settings and Log; the Log tab shows the last lines of the log, with a filter by level and a refresh button
- [ ] #8 A button of the Log tab and an entry of the menu of the notification-area icon open the logs folder in the Explorer
- [ ] #9 There is still a single log file, in text lines of the same format, rolled by size
- [ ] #10 configuration.md, storage.md, api.md, openapi.yaml, data-model.md, frontend.md, ui-design.md, architecture.md, functional-specification.md and the user guide (screenshots, PDF) describe the feature
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits (work / merge) | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer A | Format of a line: compact date, aligned level, category in brackets, continuation lines indented | | | In progress |
| 1 | 2 | rust-developer A (after 1) | Log level: setting `logLevel`, applied without a restart | | | To do |
| 1 | 3 | rust-developer A (after 2) | Property `d2r.log.max-files` | | | To do |
| 1 | 4 | rust-developer A (after 3) | Folder of the user written `%USERPROFILE%` in every line | | | To do |
| 1 | 5 | rust-developer B | git commands logged, URL of the remote without credentials | | | In progress |
| 1 | 6 | rust-developer C | One DEBUG line per HTTP request | | | In progress |
| 1 | 7 | rust-developer D | Item moves and refusals logged | | | In progress |
| 1 | 8 | frontend-developer | Settings window in two tabs (Settings, Log) | | | In progress |
| 1 | 9 | frontend-developer (after 8) | Log level in the Settings tab; Log tab: table, filters, refresh, open the folder | | | To do |
| 2 | 10 | rust-developer | Routes GET /api/logs and POST /api/logs/open-folder; entry of the tray menu | | | To do |
| 3 | 11 | orchestrator | Documents, user guide, screenshots, PDF | | | To do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | Logged in addition: git commands and their output, HTTP requests, item moves (not the errors of the front end) | user |
| 2026-12-18 | Access: a button that opens the logs folder (interface and tray menu) and the last lines in the interface (no archive download) | user |
| 2026-12-18 | Rolling by size kept; the number of files kept becomes settable | user |
| 2026-12-18 | Level: a setting, applied without a restart | user |
| 2026-12-18 | A single log file | user |
| 2026-12-18 | The Settings window gets two tabs, 'Journal' (Log) and 'Paramètres' (Settings); the last lines are in the Log tab | user |
| 2026-12-18 | The folder of the Windows user is masked (%USERPROFILE%); no secret, the git URL without credentials | user |
| 2026-12-18 | Release 1.6, text lines as today | user |
| 2026-12-18 | HTTP requests at DEBUG only; the number of files kept is a start-up property like the size, not a setting of the window; the Settings tab comes first and opens by default | orchestrator |

| 2026-12-18 | Format of a line: local date and time without offset, level aligned, a short category in brackets instead of the Rust module, the message: `2026-12-18 13:20:56.508 INFO  [scan]    Scan (SCHEDULED): …` | user |
| 2026-12-18 | An output of several lines: the first line carries the date and the level, the next ones are indented by four spaces | user |
| 2026-12-18 | The message stays a short English sentence; the existing messages are not rewritten | user |
| 2026-12-18 | The Log tab is a table: time, level (coloured), category (a filter), message; the continuation lines folded under their event | user |
| 2026-12-18 | Contract: GET /api/logs (lines 1 to 1000, 200 by default; level; category; out of range refused in 400) answers entries (time, level, category, message, details) and the categories; POST /api/logs/open-folder answers 204 | orchestrator |

| 2026-12-18 | A git command that fails keeps two lines: the INFO line of every ended command, then the WARN with its output | user |
| 2026-12-18 | git that does not start or does not answer writes a WARN; the git message shown in the interface is not masked | user |
| 2026-12-18 | A failure of a move is written 'Move failed (CODE)' at WARN; a refusal by a rule stays 'Move refused (CODE)' at INFO | user |
| 2026-12-18 | The Settings window is 1000 px wide on both tabs; the most recent lines of the Log tab are on top | user |
| 2026-12-18 | The category column is 12 characters wide (the longest category); an adapter of d2r-infra takes the category of its domain; the folder of the user is masked only when followed by a separator or the end of a name; the 8.3 short form of a path is not masked | developer (width), orchestrator |
| 2026-12-18 | The previews of a move are not logged, only the executions; the removal of a reference from the buffer is not logged | developer, accepted by the orchestrator |
| 2026-12-18 | The static files of the front end are not logged, only the requests that reach the API router | developer, accepted by the orchestrator |
<!-- SECTION:NOTES:END -->
