---
id: TASK-76
title: 'Game modes: one mode shown at a time, no item exchange between modes'
status: Done
assignee: []
created_date: '2026-12-18T15:28:16Z'
updated_date: '2026-12-18T20:55:03Z'
labels:
  - backend
  - frontend
  - docs
milestone: m-9
dependencies: []
type: feature
ordinal: 84000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The game keeps its characters in separate modes: the kind of game (Classic, Expansion, Reign of the Warlock) and, in each, softcore or hardcore. Characters of two different modes never exchange items, and each mode has its own shared stash. The application mixes them all today, and its item move does not check the mode.

1. A mode of the application. Two selectors of the header (kind of game; softcore / hardcore) decide what is shown: characters, shared stashes, search, counts of copies, move buffer, favourite lists. One mode at a time.
2. No exchange. Every move whose origin and destination are not of the same mode is refused by the backend, through the move buffer included; a dead hardcore character is refused as origin and as destination.

Facts read in the user's saves (version 105): the kind of game is the game version of the character (1 classic, 2 Expansion, 3 Reign of the Warlock), hardcore its flag 0x04. The shared stashes named ModernSharedStash…V2.d2i belong to Reign of the Warlock, those named SharedStash…V2.d2i to the Expansion (the game wrote them when Expansion characters were created); creating Classic characters wrote no shared stash file: Classic is taken as having no shared stash, to confirm in the game.

Reference saves added with the user's approval: TestHardcore.d2s, Testexpension.d2s, TestExpensionHC.d2s, ModernSharedStashHardCoreV2.d2i, SharedStashHardCoreV2.d2i.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A move between a softcore character and a hardcore character is refused, in both directions, and neither save is modified
- [x] #2 A move between a character and the shared stash of the other mode is refused, in both directions
- [x] #3 A move between the softcore shared stash and the hardcore shared stash is refused, in both directions
- [x] #4 An item put into the move buffer from one mode cannot be dropped into the other mode
- [x] #5 The preview of a move gives the same refusal as the move itself, with its own error code and a text in English and in French
- [x] #6 Moves inside one mode (character, its stash, the shared stash of its mode) work as before
- [x] #7 Each refusal writes its line in the log (Move refused, with the code), checked by a test
- [x] #8 business-rules.md, rules-implementation.md, functional-specification.md, api.md, openapi.yaml, frontend-item-move.md and the user guide describe the rule; golden files up to date
- [x] #9 A selector is hidden while the saves hold a single value of it (one kind of game, or one of softcore / hardcore)
- [x] #10 Each mode has its own move buffer and its own favourite lists; what existed before belongs to Reign of the Warlock softcore
- [x] #11 The mode chosen is a setting of the application, kept from one start to the next; changing it is logged
- [x] #12 A dead hardcore character is refused as the origin and as the destination of a move, with its own error code
- [x] #13 The mode, its settings and the refusals are described in api.md, openapi.yaml, data-model.md, storage.md and configuration.md, with golden files up to date
- [x] #14 A setting of the Settings window locks the mode shown; while locked, the header shows the mode without its selectors nor its button
- [x] #15 The header always writes the mode shown in full
- [x] #16 A hardcore character shows the red banner with a skull in the top right corner of its card and of its sheet, in place of the pill HC
- [x] #17 doc/procedures/new-game-mode.md gives, step by step, what to change by hand to add a new kind of game after Reign of the Warlock: every file, function, type, table, setting value, translation key and test, checked against the code
- [x] #18 A shared stash file found in an archive folder is ignored and logged once (WARN), not at every scan
- [x] #19 Classic is not supported: a Classic character save is ignored (never listed, searched nor counted, never the origin nor the destination of a move), logged once per file as a warning, and named in the known limitations of the user guide; the kinds of game offered are the Expansion and Reign of the Warlock
- [x] #20 A backup copies the saves of each game mode into its own dated folder, YYYYMMDD-ROTW, YYYYMMDD-ROTW-HC, YYYYMMDD-EXPANSION or YYYYMMDD-EXPANSION-HC; every backup fills the folders of all the modes that have saves; a file that belongs to no supported mode is not copied; the Restore sub-tab lists the dated copies of the mode shown, and the older YYYYMMDD folders without a suffix are left alone and not listed
- [x] #21 Two selectors of the header choose the mode: the kind of game (Expansion, Reign of the Warlock) and softcore / hardcore; characters, shared stashes, search and its counts of copies only hold the saves of the mode chosen
- [x] #22 A move between the two kinds of game (Expansion, Reign of the Warlock) is refused like a move between softcore and hardcore
- [x] #23 In the Transfer tab the shared stash of the mode shown is chosen with a button carrying its name, not a drop-down list
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits (work / merge) | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer A | Mode of a save: kind of game and softcore / hardcore of a character (game version, hardcore flag) and of a shared stash (file name); seven reference saves of the other modes | 2674ab59 / 69a1b5ef | wave 1: GATES OK, 2567 passed, 1 ignored | Done |
| 1 | 2 | rust-developer A | Settings gameKind and hardcore, read, written, validated; change logged | d55dcfd8 / 69a1b5ef | same run | Done |
| 1 | 3 | rust-developer A | The scan keeps the saves of the mode shown and tells which modes exist; status, contract, golden files | 4e5592d4 / 69a1b5ef | same run | Done |
| 2 | 4 | rust-developer B | Moves refused between two modes and with a dead hardcore character: codes, preview, buffer drop, texts, logs | a19ace9b, b0be6a0b / cc2bac6c | wave 2 integrated: GATES OK, 2622 passed, 1 ignored | Done |
| 2 | 5 | rust-developer C | One move buffer per mode; what exists goes to Reign of the Warlock softcore | 936c805f, 25499088 / cc2bac6c | GATES OK, 2577 passed, 1 ignored; then the integrated run | Done |
| 2 | 6 | rust-developer D | Favourite lists per mode; what exists goes to Reign of the Warlock softcore | d2ac76be / e9056a39 | GATES OK, 2572 passed, 1 ignored | Done |
| 2 | 7 | rust-developer E | Count of a folder on the mode shown, deletion refused with saves of other modes; homonyms on every mode; Expansion stash no longer labelled legacy | fb954c39, e7d3f5dd, 572d6162, 2417a16e / cc2bac6c | the integrated run | Done |
| 2 | 8 | frontend-developer | Two selectors and a validation button in the header, always visible; reload of the whole application on a switch | a32bc8ea, 8af747ac, e912fcea, 47a36a8b / 6271397a | 85 files, 1508 tests, gate without any gap, build green | Done |
| 2 | 9 | rust-developer | Lock of the mode (setting gameModeLocked, change refused while locked, logged) | 6ee24d2b / cc2bac6c | the integrated run | Done |
| 2 | 10 | rust-developer | Personal stash of a Classic character 6 x 4, size served by the sheet | a958ff72 / cc2bac6c | the integrated run | Done |
| 2 | 11 | rust-developer | Shared stash of an archive folder ignored by the scan, logged once | f9d8e094 / cc2bac6c | the integrated run (on f9d8e094) | Done |
| 3 | 12 | frontend-developer | French labels Softcore / Hardcore | aed41be8 / 32d7bfa4 | round 2 on 99869ab3: 86 files, 1535 tests, gate 96 files without any gap, build green | Done |
| 3 | 13 | frontend-developer | Mode shown written in full in the header | cfdab869 / 32d7bfa4 | same run | Done |
| 3 | 14 | frontend-developer | Lock of the mode in the Settings window; selectors and button hidden while locked | b22c7f04 / 32d7bfa4 | same run | Done |
| 3 | 15 | frontend-developer | Folder that holds saves of other modes not deletable in the sidebar | ae841724 / 32d7bfa4 | same run | Done |
| 3 | 16 | frontend-developer | Hardcore banner on the card and the sheet, HC pill removed | 09fb8d78 / 32d7bfa4 | same run | Done |
| 3 | 17 | frontend-developer | Classic mode: personal stash drawn from the size served, no shared stash | dbec636f / 32d7bfa4 | same run | Done |
| 3 | 18 | frontend-developer | Transfer tab: shared stash chosen with a button | 99869ab3 / 32d7bfa4 | same run | Done |
| 4 | 19 | orchestrator | Documents of the backend and of the interface, procedure new-game-mode.md | eca22389, e3469862, fb7275de | none needed (documents) | Done |
| 5 | 20 | rust-developer | Facade: favourite lists and move buffer of the mode shown reached through one function each (two groma findings) | 919b678d / c9eb3215 | integrated run on 935ab257: GATES OK, 2622 passed, 1 ignored | Done |
| 5 | 21 | rust-developer | Shared stash without the folder and archived fields (dead code approved), contract, golden files | 37f0b02c / 7104c512 | same run | Done |
| 5 | 22 | frontend-developer | The same fields removed from the types and the screen | 846d7077 / 935ab257 | 86 files, 1535 tests, gate without any gap, build green | Done |
| 6 | 23 | rust-developer | Classic is not supported: Classic characters ignored by the scan, the move and the buffer, logged; four modes; personal stash back to a fixed 10 x 10 | b8443e41, d07d5caa, 0576734a, 919b5aa3 / 2a0b5f15 | GATES OK, 2621 passed, 1 ignored | Done |
| 6 | 24 | frontend-developer | Classic removed from the selector, shared stash always shown, personal stash fixed | f981e6a2, 581c2a93, aa5710bc / 31e61d19 | 86 files, 1522 tests, gate without any gap, build green | Done |
| 7 | 25 | rust-developer | Backup and restore by game mode: one dated folder per mode, files of no supported mode not copied, restore limited to the mode shown, targetDirs list, is_left_out removed | 4b170825, 9159fbc3, a8cbcb10, 4d6496b7, 21bae947 / 146cb988 | first run red (one line of mode_files.rs not covered), second run GATES OK, 2634 passed, 1 ignored | Done |
| 7 | 26 | frontend-developer | Backups per mode on the front end: folders as a list, copies named by their date, list read again on a change of mode, intro and example | c12520cf, fd5980cd / bb2b7152 | 86 files, 1530 tests, gate without any gap, build green | Done |
| 7 | 27 | orchestrator | Documents of the Classic choice and of the backups per mode; groma scan and lint clean (28 findings, 28 accepted); check on a copy of the reference saves (four dated folders, Classic not copied, old folder not listed, other-mode copy 404, planted character refused 409) | 148f37a9, 97cff1e0, 80ef5d9f | none needed | Done |
| 8 | 28 | orchestrator | User guide screenshots retaken and PDF, final runners on the merged result, check on a copy of the user's saves, merge into main | | | To do |

Events to log: change of the mode (INFO, settings: 'Game mode: Expansion, hardcore'; WARN 'Unknown game kind ignored' at start); 'Game mode locked' / 'Game mode unlocked' (INFO, settings); Move refused (code) for the two new refusals (INFO, move); shared stash ignored in an archive folder (WARN, once); Classic character ignored (WARN, once per file); backup naming the dated folders filled (INFO); restore refused because of the mode (INFO).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | A selector of mode at the level of the application replaces the filter of the search first asked for | user, on the orchestrator's advice |
| 2026-12-18 | A selector is hidden while the saves hold a single value of it | user |
| 2026-12-18 | One mode at a time: no view mixing the modes | user |
| 2026-12-18 | One move buffer per mode | user |
| 2026-12-18 | A dead hardcore character: no move at all, as origin or as destination; to review once checked on a real dead character (a web search gave no official answer on what the game does with its save; the save format has a 'died' flag) | user |
| 2026-12-18 | The mode chosen is kept in the settings of the application, not in the browser | user |
| 2026-12-18 | The favourite lists are separate per mode | user |
| 2026-12-18 | The mode is the kind of game (Classic, Expansion, Reign of the Warlock) and softcore / hardcore: up to six modes | user |
| 2026-12-18 | Two selectors in the header: kind of game, softcore / hardcore | user |
| 2026-12-18 | Classic has no shared stash (the user's statement, to verify; the files agree: creating the two Classic characters wrote no shared stash file, creating the Expansion ones wrote SharedStash…V2.d2i at the same second) | user |
| 2026-12-18 | Reference saves added to the repository: TestHardcore.d2s, Testexpension.d2s, TestExpensionHC.d2s, ModernSharedStashHardCoreV2.d2i, SharedStashHardCoreV2.d2i; not the user's softcore Expansion stash; the Classic characters are not covered by this approval | user |
| 2026-12-18 | The mode is an input of the scan, like the hidden miscellaneous items: the snapshot only holds the saves of the mode shown, so every list, search and count follows; changing the mode scans again | orchestrator |
| 2026-12-18 | Mode shown: the one of the settings when it has saves, otherwise the first mode that has some (Reign of the Warlock, Expansion, Classic; softcore before hardcore); what existed in the buffer and the favourite lists before goes to Reign of the Warlock softcore | orchestrator |

| 2026-12-18 | Reference saves: TestClassic.d2s and TestClassicHC.d2s added too | user |
| 2026-12-18 | The mode is not a setting of the Settings window: two selectors (kind of game; hardcore or not) and a validation button, general to the application, switch from one mode to the other, and every feature shows the data of the mode validated. The mode validated is still written to the settings file, to be found at the next start | user |

| 2026-12-18 | The count of characters of an archive folder counts the mode shown; a folder that still holds characters of another mode cannot be deleted, and the refusal says so | user |
| 2026-12-18 | The homonym warning is computed on the saves of every mode | user |
| 2026-12-18 | The shared stash of the Expansion is no longer labelled 'legacy' | user |
| 2026-12-18 | The two selectors and their validation button are always visible, even with a single mode | user |
| 2026-12-18 | A character whose file cannot be read has no known mode: it is listed in every mode, with its error; an unreadable shared stash keeps the mode of its file name. The view of a dated backup copy follows the mode shown too | developer, accepted by the orchestrator |

| 2026-12-18 | In French the second selector reads Softcore / Hardcore, like in English (the badge of a character is unchanged) | user |
| 2026-12-18 | The mode shown is always written in full in the header (e.g. Reign of the Warlock · Softcore), whatever the selectors hold | user |
| 2026-12-18 | A setting of the Settings window locks the mode shown: while it is locked, the selectors and their button do not appear in the header | user |
| 2026-12-18 | Favourite lists: the lists of Reign of the Warlock softcore stay in the folder favourites itself, the other modes get a sub-folder; no file is moved. Move buffer: one file per mode, the old file is read as the Reign of the Warlock softcore buffer and replaced at its first write | developers, accepted by the orchestrator |
| 2026-12-18 | Refusals: both answer 409; the mode is checked as soon as both saves are read, before the existing rules; a dead hardcore character is refused even for a move inside its own save; a dead softcore character moves its items as before; a character of unknown game version is refused with any save of a known mode | developer, accepted by the orchestrator |

| 2026-12-18 | A hardcore character carries a small red banner with a white skull, as in the game, hanging from the top right corner of its card and of the header of its sheet; it is a vector drawing made for the application (no file of the game); the pill HC of the card is removed, the banner replaces it | user |

| 2026-12-18 | Classic: the personal stash of a character is smaller, 6 columns by 4 rows (game table inventory.txt, rows Bank Page 1 and Bank Page2, columns gridX and gridY; 10 by 10 for the rows Big Bank Page of the Expansion), and the interface shows no shared stash, Classic having none | user (the size read in the game table by the orchestrator) |

| 2026-12-18 | At the end of the task, a manual procedure is written for the addition of a new kind of game after Reign of the Warlock (doc/procedures/new-game-mode.md, indexed in llm.md and doc/index.md, kept up to date with the code like the other procedures for game changes) | user |

| 2026-12-18 | Transfer tab: the drop-down list of the shared stashes is replaced by a button named after the shared stash of the mode shown (softcore or hardcore); none in Classic | user |
| 2026-12-18 | One button per shared stash of the mode shown: the one of the saves folder first, then those of the archive folders if any, so that no stash becomes unreachable from the Transfer tab | orchestrator |

| 2026-12-18 | A shared stash lying in an archive folder is ignored by the application (not listed, not searched, not an owner of a move) and a line of the log says so; this replaces the orchestrator's choice of one button per archived stash in the Transfer tab | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-18 | Groma finding changed_favourites + add_favourite of facade.rs: factorised, not accepted | user |
| 2026-12-18 | Groma finding list_buffer + remove_from_buffer + clear_buffer (+ restore_character) of facade.rs: factorised, not accepted | user |
| 2026-12-18 | Dead code removed: folder and archived of a shared stash (StashInfo, StashView, contract, golden files, front end), and the folder parameter of stash_scan | user |
| 2026-12-18 | Procedure doc/procedures/new-game-mode.md written, kept up to date with the code like the other procedures | user request, orchestrator |
| 2026-12-18 | Not merged into main yet: the user has feedback to give first | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-18 | No transfer in Classic: every move is refused, inside one character included (Classic saves are read-only for items) | user |
| 2026-12-18 | In the Classic mode the interface hides what no longer serves instead of refusing at the click | user |
| 2026-12-18 | In the Classic mode the Transfer tab keeps its Favourites sub-tab only: the favourite lists are not moves | orchestrator, to confirm |

| Date | Decision | By |
|---|---|---|
| 2026-12-18 | Online check of Classic against the Expansion and Reign of the Warlock (thechaossanctuary.org, Amazon Basin wiki, Blizzard forum; no official source): four acts only, five classes, stash of 24 cells, no shared stash, no weapon swap, mercenary without items, no runes / jewels / charms / ethereal / class items, resistance penalties -20 / -50, block without Dexterity | orchestrator |
| 2026-12-18 | Classic is not supported: its rules differ too much (acts, stash, statistics). Classic character saves are ignored by the application; this replaces the Classic mode, its 6 x 4 personal stash, the hidden shared stash, the refusal of every move in Classic and the review of the Quests tab | user |
| 2026-12-18 | Ignored like a shared stash of an archive folder: never listed, searched nor counted, one warning in the log per file, a line in the known limitations; the backup of the files still copies them | user |
| 2026-12-18 | Dead code removed with it: the Classic kind (selector, setting, API: four modes), the 6 x 4 personal stash and personalStashSize, the hiding of the shared stash in Classic, the Classic buffer and favourite lists; TestClassic.d2s and TestClassicHC.d2s stay as reference saves, to test that they are ignored | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-18 | The choice not to support Classic is stated in the documents (README limitations, user guide, functional specification, business rules), with its reason: the game gives Classic no way to pass items between characters (no shared stash), so the application has no purpose there | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-18 | Backup per game mode (the user saw while testing that the backup did not follow the mode): one dated folder per mode, named YYYYMMDD-ROTW, YYYYMMDD-ROTW-HC, YYYYMMDD-EXPANSION, YYYYMMDD-EXPANSION-HC | user |
| 2026-12-18 | Every backup (startup, daily, while playing, button) fills the folders of all the modes at once | user |
| 2026-12-18 | A file that belongs to no supported mode (Classic character, unreadable save, any other file) is not copied | user |
| 2026-12-18 | The existing YYYYMMDD folders without a suffix are not taken into account: neither listed in Restore, nor renamed, nor deleted | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-18 | Backup history: the folders filled by a backup are a real list, targetDirs, in the API and in backups.json; the older entries with a single targetDir stay read | user |
| 2026-12-18 | Accepted: a save the disk refuses to read fails the backup, an unreadable format is only skipped; a linked folder is followed like an archive folder; an unreadable character of a copy cannot be restored; the text 'No backup of the day' is kept with the full folder name | developer, accepted by the user |
| 2026-12-18 | Dead code removed: backup::is_left_out and its test (LEFT_OUT_EXTENSIONS stays, used by the git commit) | user |
| 2026-12-18 | Leaks found by reading the code, closed by the backup per mode: a dated copy without a save of the mode listed another mode (fallback), a copy was read with the mode chosen instead of the mode shown, the count of a copy covered every mode, a restore did not check the mode | orchestrator |

Final checks on the merge into main (1efa34ba): rust-test-runner on 1ee8c9b8 (same backend tree) GATES OK, 2634 passed, 0 failed, 1 ignored, openapi copies identical; frontend-test-runner on 1efa34ba 86 files, 1530 tests, coverage gate without any gap, build green; groma scan and lint after the merge: 28 findings, 28 accepted, 0 new, 0 stale lines. User guide: six screenshots retaken (Characters, Settings, Transfer, Backups, backup opened, character restored), the others keep the header of before the mode selector; PDF regenerated. Not done: check on a copy of the user's own saves (done on the reference saves only).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Game modes merged into main by 1efa34ba (feature/game-modes), shipped in release 1.6. The application shows one of four game modes at a time (Reign of the Warlock or Expansion, softcore or hardcore), chosen in the header and lockable in the settings; items never move between modes nor into or out of a dead hardcore character; each mode has its own move buffer and favourite lists; Classic saves are ignored and logged (not supported, by choice); backups and restore work per mode in folders YYYYMMDD-ROTW, -ROTW-HC, -EXPANSION, -EXPANSION-HC. Verification: cargo xtask verify --without-mutants GATES OK (2634 tests), front 1530 tests with the coverage gate without any gap, build green, behaviour checked on a copy of the reference saves. Follow-ups: TASK-77 (delete backups), TASK-78 (character twice in the backup of the day); dead-code candidates left for the user's approval; backups written before the modes (YYYYMMDD) are no longer listed.
<!-- SECTION:FINAL_SUMMARY:END -->
