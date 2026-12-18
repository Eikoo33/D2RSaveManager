---
id: TASK-39
title: Log management
status: In Progress
assignee: []
created_date: '2026-12-16T19:02:15Z'
updated_date: '2026-12-18T14:22:10Z'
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
| Wave | # | Agent | Content | Commits (work / merge into the feature branch) | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer A | Format of a line: compact date, aligned level, category in brackets, continuation lines indented | e110db4e / bacd0db1 | merged wave 1: GATES OK, 2506 passed, 1 ignored | Done |
| 1 | 2 | rust-developer A | Log level: setting `logLevel`, applied without a restart; contract and golden files | 33e3212d / bacd0db1 | same run | Done |
| 1 | 3 | rust-developer A | Property `d2r.log.max-files` | f33b05e8 / bacd0db1 | same run | Done |
| 1 | 4 | rust-developer A | Folder of the user written `%USERPROFILE%` in every line | 25d0f795, 477516ad / bacd0db1 | same run | Done |
| 1 | 5 | rust-developer B | git commands logged, URL of the remote without credentials | 7827523e / 6837bcce | GATES OK in its worktree | Done |
| 1 | 6 | rust-developer C | One DEBUG line per HTTP request | 30050693 / ed23bf54 | GATES OK in its worktree | Done |
| 1 | 7 | rust-developer D | Item moves, refusals and buffer additions logged | a3b10ecc / f1d8e90a | GATES OK, 2477 passed | Done |
| 1 | 8 | frontend-developer | Settings window in two tabs (Settings, Log) | d85defe6 / 6afb6572 | 84 files, 1488 tests, no gap, build OK | Done |
| 1 | 9 | frontend-developer | Log level in the Settings tab; Log tab: table, filters, refresh, open the folder | acad5917 / 6afb6572 | same run | Done |
| 2 | 10 | rust-developer | Categories of the adapters, masking only a whole folder name | 2aa3e7f5 / 9545b2e2 | final run: GATES OK, 2547 passed, 1 ignored | Done |
| 2 | 11 | rust-developer | Routes GET /api/logs and POST /api/logs/open-folder; contract and golden files (185 requests per language) | 599f8b4d, 8183fb7e, b3620c20 / 9545b2e2 | same run | Done |
| 2 | 12 | rust-developer | Entry 'Open the logs folder' of the tray menu | 68ff966b / 9545b2e2 | same run | Done |
| 2 | 13 | rust-developer | git that does not start logged; a failed move written 'Move failed' at WARN | 4bd39a91, 36d1bed8 / 1b243e58 | GATES OK, 2509 passed | Done |
| 2 | 14 | frontend-developer | Settings window 1000 px wide on both tabs | 1492b935 / eb093795 | 84 files, 1488 tests, no gap, build OK | Done |
| 2 | 15 | rust-developer | xtask compare never sends the opening of the logs folder; fake left out of the mutants | ad0b33a5 / 38e2e490 | final run on 38e2e490: GATES OK, 2547 passed; front end 84 files, 1488 tests | Done |
| 3 | 16 | orchestrator | Documents, user guide | 75055a43 | | Done |
| 3 | 17 | frontend-developer | Label 'Open the logs folder', buttons aligned with the filters | | | In progress |
| 3 | 18 | orchestrator | Screenshots, PDF, README gallery | | | In progress |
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

| 2026-12-18 | xtask compare --writes never sends POST /api/logs/open-folder: it would open a window of the Explorer on the machine | orchestrator |
| 2026-12-18 | GET /api/logs: a line out of format joins the event before it; the reading stops at the first missing file; the folder is created before it is opened and the route answers 204 even when it cannot be | developer, accepted by the orchestrator |
| 2026-12-18 | The English label of the button of the Log tab is the one of the tray menu, 'Open the logs folder' | orchestrator |
<!-- SECTION:NOTES:END -->
