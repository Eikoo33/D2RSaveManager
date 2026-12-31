---
id: TASK-86
title: 'Collection: global collection and dated collections'
status: Done
assignee: []
created_date: '2026-12-19T16:51:00Z'
updated_date: '2026-12-21T13:43:52Z'
labels:
  - backend
  - frontend
  - docs
milestone: m-10
dependencies:
  - TASK-25
type: feature
ordinal: 94000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Idea discussed with the user on 2026-12-19 while testing TASK-25. Nothing here is decided beyond the lines marked "user".

Why: in TASK-25 the choice "New collection" does not start from nothing. The first scan after the start sees everything the saves and the Chronicle already hold and records it at once (560 finds on the reference saves, as many as a take-over, all marked new). A collection that really starts at a date needs a rule of its own.

Two kinds of collection per game mode (user):

| | Global collection | Dated collection |
|---|---|---|
| Content | everything the saves and the Chronicle ever held | only what is found after its start date |
| Start | automatic, by take-over of what exists; no choice screen any more | on request, button "New collection" |
| Number | one, permanent | one in progress at a time |
| End | never | complete at 100 %, or deleted by the user |

Rule given by the user: a new dated collection can be started only when the previous one is complete, or after deleting it.

Proposal of the orchestrator, not validated:

- A selector at the top of the Collection tab switches between the global collection and the dated one ("Since 12/19/2026"). The wall, the statistics and the detail are the same for both.
- "Found after the date" is decided by a snapshot taken at the start of the dated collection: the game identifier of every item present in the saves. Later, an item counts only if its identifier is not in the snapshot.
  - Moving an old item from one character to another does not count (same identifier).
  - Runes are compact items without identifier: the snapshot keeps how many of each rune the saves hold, and a rune counts when that number goes above the number of the snapshot. A rune made in the cube therefore counts; a rune spent then found again does not count until the number exceeds the start.
  - A runeword made after the date counts (new item), even with old runes.
- The Chronicle cannot date a second find: it seems to record only the first find of each item (to check in the game).
- Alternative set aside: tie the dated collection to characters created after the date; the shared stash gets around it.
- Finished dated collections kept as trophies (start date, end date, duration), read-only.
- The novelties badge counts the dated collection when there is one, the global one otherwise.

What it changes in TASK-25: the screen "New collection / Take over what exists" disappears (the global collection is always a take-over); TASK-85 (restart of a collection) becomes "delete the dated collection".

Open questions for the user:

1. Is the start snapshot by item identifier accepted, with its compromise on runes?
2. Does a rune made in the cube count as found?
3. Separate task after TASK-25 (TASK-25 delivered with the global collection alone and its automatic start), or inside TASK-25 before its merge?
4. Are finished dated collections kept as trophies?
5. Which milestone?
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The open questions of the description are answered by the user and recorded in the notes before any development
- [x] #2 Each game mode has one global collection, started without a choice screen by the take-over of what exists
- [x] #3 A dated collection counts only what is found after its start date, and nothing the saves held at that date
- [x] #4 A new dated collection is refused while another one is in progress and not complete, and allowed after its deletion
- [x] #5 The Collection tab lets the user switch between the global collection and the dated one
- [x] #6 The rules, the API, the storage and the user guide describe both kinds of collection
- [x] #7 The dated collection of the game mode shown is deleted from the Collection tab only after a danger confirmation that names the mode and says the finds and their dates are lost; the global collection and the collections of the other modes are unchanged (taken over from TASK-85)
- [x] #8 Deleting a dated collection that does not exist is refused with an error code; the deletion is logged at INFO in the collection category and a failed write at ERROR (taken over from TASK-85)
- [x] #9 No text of the interface says any more that a started collection cannot be reset (taken over from TASK-85)
- [x] #10 A setting turns the dated collections off: the interface then shows nothing about them, the dated collection in progress records nothing, and the user is warned of it when turning the setting off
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
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | rust-developer | Domain, pure: identity of an item, start snapshot, dated collection (items outside the snapshot, runes picked up, Chronicle finds dated after the start, complete at 100 %) | 76094564 | GATES OK, 3089 passed | done |
| 1 | 2 | rust-developer | Global collection started without a choice by the take-over at the first scan that finds saves of the mode; start route and choice removed | 1999d52b / c30cf401 | GATES OK, 3059 passed | done |
| 2 | 3 | rust-developer | The scan carries the identity of every item of each mode (ItemIdentities, mode shown and modes not shown) | 4072ae38 / 87910771 | GATES OK, 3095 passed | done |
| 2 | 4 | rust-developer | Storage: port DatedCollectionStore, files <mode>-dated.json and <mode>-trophies.json, Trophy, keep_as_trophy | 2327ad16 / aa14db12 | on the merged branch aa14db12: GATES OK, 3119 passed | done |
| 2 | 8a | frontend-developer | Collection tab without the start screen; message of a mode without saves | 2883ea19 / c4231bc5 | 104 files, 1778 tests, 100 %, build OK (also on aa14db12) | done |
| 3 | 5 | rust-developer | Setting that turns the dated collections off; use cases: start, record at each scan, completion into a trophy, deletion with the file set aside, novelties, readings for the routes; pause while the setting is off; logs; business rules | 3219b497, 69dfa133, fb8633d7, 0ddb8e07, 8e4499c9 / merged before 8a4cb066 | alone: GATES OK, 3172 passed; merged with 6a at 8a4cb066: GATES OK, 3191 passed | done |
| 3 | 6a | rust-developer | Each backup copies the dated collection and the trophies; the data zip exports and imports them (trophies merged) | d90138c4 / 8a4cb066 | alone: GATES OK, 3138 passed; merged at 8a4cb066: GATES OK, 3191 passed | done |
| 3 | main | rust-developer, frontend-developer | main merged into the feature branch (TASK-100, backup wording); texts and documents of TASK-86 aligned with it | d129d888 | GATES OK, 3191 passed; front end 104 files, 1779 tests, 100 %, build OK | done |
| 4 | 6b | rust-developer | Wiring of the backups; restore of a backup: whole of the mode, trophies added, dated collection with the choice of the user (DatedChoice, DATED_COLLECTION_CHOICE_REQUIRED); same for the import of a zip; in-memory dated collection forgotten after a restore or an import; start and deletion refused while a backup, a deletion, a restore or an import runs | e7723e7c / 1eddd07b | developer: GATES OK, 3231 passed; runner on 8463c401: GATES OK, 3277 passed | done |
| 4 | 7 | rust-developer | View and routes: which collection is shown (global, dated, a trophy), list for the selector, start, deletion; error codes and messages en / fr, contract, golden files | c3a9f43b / 2cc42869 | GATES OK, 3208 passed | done |
| 4 | 7b | rust-developer | Inspection of a backup and of a zip: what it holds of the dated collection and of the trophies, and whether a choice is required | 858874b3 / 1eddd07b | developer: GATES OK, 3254 passed; runner on 8463c401: GATES OK, 3277 passed | done |
| 4 | 7c | rust-developer | Outcome of a restore and of an import for the dated collection (none, restored, kept, replaced, already a trophy, unreadable), trophies added | 82525952 / 1eddd07b | developer: GATES OK, 3272 passed; runner on 8463c401: GATES OK, 3277 passed | done |
| 4 | 7d | rust-developer | A trophy brought with the start of the dated collection in progress ends it; deletion of an unreadable dated collection accepted while the setting is off; contract and golden files | 94b00f2e, ade12bde, 54b5af1b, f96e20be, 5d14e87d | runner on 8463c401: GATES OK, 3277 passed | done |
| 4 | main | orchestrator | main merged into the feature branch (TASK-35, TASK-37) | 8463c401 | GATES OK, 3277 passed, 2 ignored | done |
| 5 | 8b1 | frontend-developer | Collection tab: selector, start and deletion of the dated collection with the danger confirmation, trophies read-only, unreadable dated collection and trophies; setting "Collections datées" in the Settings window with its warning; texts en / fr | a51bbc59 / cb5631cb | 105 files, 1855 tests, 100 %, build OK | done |
| 5 | 8b2 | frontend-developer | Choice of the dated collection to keep at a restore of a backup and at an import of the data; lines of a backup and of a zip; result sentences; texts en / fr | 4b3d604e … c66b44cc / 13afcdb6 | 106 files, 1912 tests, 100 %, build OK | done |
| 6 | 9 | frontend-developer, doc-reviewer | Documents: front-end documents, user guide with its screenshots and PDF (collection-entry.png included); wording review of every document changed; substance fixes found by the reviews | 1c4cb658 … e67517ed / 7add8735 | GATES OK, 3277 passed, 2 ignored; front end 106 files, 1912 tests, 100 %, build OK | done |
| 7 | 10a | rust-developer | A file set aside whose name is taken in the same second gets a number, -2 to -100 (set_aside_in_free_file); restore, import and deletion share it | 7417794f / 171f646d | GATES OK, 3283 passed | done |
| 7 | 10b | frontend-developer | Delete button only while the dated collection is shown (or unreadable); result messages of the restore and of the import kept until closed; import window opened at its top with fixed buttons | 9340752b / 0dec1f85 | 106 files, 1918 tests, 100 %, build OK | done |
| 7 | 10c | frontend-developer | Four small defects: text of the Data tab, "< 1 %" for a group with finds, row of a backup, alignment of the button with the list | 8212c65b / d1710a3e | 106 files, 1935 tests, 100 %, build OK | done |
| 7 | 10d | rust-developer | Numbered set-aside name in the contract, the golden files and the replay (d2r-replay) | 0b461978 / dea628c2 | GATES OK, 3285 passed | done |
| 7 | 10e | rust-developer, frontend-developer | Trophy counts of the data import: inspection (trophies of the file, new ones) and result (trophies added), log line; block "Trophies" of the import window and sentence of the result | a1d76c65 / 61bd05a1, c1853db3 / ac7749d8 | GATES OK, 3288 passed, 2 ignored; front end 106 files, 1945 tests, 100 %, build OK | done |
| 8 | 11 | frontend-developer, doc-reviewer | Seven screenshots of the guide retaken; ten checks in the browser; second wording review of the nine documents changed since increment 9 | 3bd6d8d9 / 350d4550; 7da38d48, ade94060, f4dc6d0c, 68498994 | images and documents only | done |
| 8 | 12 | frontend-developer | Refusals of the import and of the restore wrap anywhere; message of the deletion of a dated collection kept until closed | 80d91d86 / 9f5a5ea1 | 106 files, 1945 tests, 100 %, build OK | done |
| 8 | main | orchestrator | PDF of the guide regenerated (50 pages); main merged into the feature branch | b99b7987, e43028c1 | on e43028c1: GATES OK, 3288 passed, 2 ignored; front end 106 files, 1945 tests, 100 %, build OK | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision or finding | By |
|---|---|---|
| 2026-12-19 | Question 2 answered: a rune made in the cube does not count; a rune must be picked up to be valid | user |
| 2026-12-19 | Difficulty to solve in the design: a rune is a compact item without identifier nor origin, so a save does not say whether a rune was picked up or made in the cube. Lead to study: between two scans, a rune that appears while the rune just below loses the number the cube recipe takes (3, or 2 for the high runes, with a gem) is taken as made in the cube and not counted | orchestrator |

| 2026-12-19 | Question 1 answered: the start snapshot by item identifier is accepted; for the runes, the number of each rune and the deduction between two scans of TASK-25 (a rune that appears while the rune just below loses what the cube recipe takes is not counted) | user |

| 2026-12-19 | The snapshot keeps the unique identifier of every item of the saves, so that none of them can enter the new collection | user |
| 2026-12-19 | To handle in the design: an identifier is not always unique (two different runewords of the user's saves both carried the identifier 00000000 until they were fixed by hand on 2026-12-19, and two real pairs of copied items remain); a new item that carries an identifier of the snapshot would be taken for an old one | orchestrator |

| 2026-12-19 | When the identifier of an item is zero, the snapshot also compares the content of the item: an item with identifier zero is an old one only if the snapshot holds an item with identifier zero and the same content | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-19 | TASK-85 (restart the collection of a game mode) is merged into this task: the reset asked there becomes the deletion of the dated collection. Its requirements are taken over as acceptance criteria: danger confirmation naming the mode and saying the finds and their dates are lost, collections of the other modes unchanged, refusal with an error code when there is nothing to delete, INFO log of the deletion and ERROR log of a failed write, the confirmation of the start no longer saying a started collection cannot be reset | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-20 | Question 3: separate task (TASK-25 is delivered); question 5: milestone 1.7 | user |
| 2026-12-20 | Question 4: a dated collection complete at 100 % is kept as a trophy (start date, end date, duration, read-only); a new dated collection can then start | user |
| 2026-12-20 | Interface: a selector at the top of the Collection tab switches between the global collection, the dated one and the trophies; same wall, statistics and detail; the novelties badge counts the dated collection in progress when there is one, the global one otherwise | user |
| 2026-12-20 | The collection already started of a mode becomes its global collection, with its finds and dates; a mode without one gets its global collection automatically at the first scan that finds saves of it, by take-over, without novelties | user |
| 2026-12-20 | The copy at each backup and the data zip of TASK-88 cover the global collection, the dated one in progress and the trophies; the restore of a copy puts back the whole of the mode | user |
| 2026-12-20 | Development starts after TASK-88 is merged into main | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-20 | An item whose identifier is in the start snapshot never counts, whatever it became: a runeword made after the start in a base that existed at the start does not count | user |
| 2026-12-20 | A find of the Chronicle dated after the start enters the dated collection, even when the item is no longer in the saves; a find dated before the start never counts | user |
| 2026-12-20 | The start of a dated collection is refused while a save of the mode cannot be read; the message names the save | user |
| 2026-12-20 | A trophy is read-only and can never be deleted | user |
| 2026-12-20 | Consequence of the two rules above: a runeword made in an old base enters the dated collection only through the Chronicle, when the Chronicle dates its first find after the start | orchestrator |
| 2026-12-20 | The start snapshot keeps the identifier of every item of the mode, catalogue entry or not, socketed items included, so that a base cannot count once it becomes a runeword | orchestrator |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-20 | A setting of the Settings window turns the dated collections off: nothing about them is then shown in the interface (no selector, no button, no trophy). Enabled by default | user |
| 2026-12-20 | When the setting is turned off, the dated collection in progress and the trophies are kept and frozen: the dated collection records nothing until the setting is turned on again. The user is warned of it when turning the setting off | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-20 | Restore of a backup that holds no dated collection: the dated collection in progress is kept. When the backup holds one, it replaces the one in progress, which is set aside first | user (second sentence: orchestrator) |
| 2026-12-20 | The trophies of a restored backup or of an imported zip are added to those of the mode; a trophy with the same start date is not doubled; no trophy is ever lost | user |
| 2026-12-20 | Import of a zip without a dated collection: the dated collection in progress is kept, as every file the zip does not hold | user |
| 2026-12-20 | An unreadable dated collection can be deleted from the Collection tab after a confirmation; its file is set aside first | user |
| 2026-12-20 | The end date of a dated collection is the date of the scan that finds its last entry | developer, accepted by the orchestrator |
| 2026-12-20 | Storage: collection/<mode>-dated.json and collection/<mode>-trophies.json next to the file of the global collection, which is unchanged; a port of its own (DatedCollectionStore); a complete collection becomes a trophy by: written complete, trophy added, dated file deleted | developer, accepted by the orchestrator |
| 2026-12-20 | The move buffer only keeps references: its items stay in their save and are in the start snapshot like the others | developer (finding) |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | What is found while the setting is off is lost for the dated collection: at the reactivation, everything the saves hold joins the start snapshot, and nothing of the pause counts (items, runes, Chronicle finds dated in the pause) | user |
| 2026-12-21 | Restore of a backup that holds a dated collection while another one is in progress: the application asks the user which one to keep | user |
| 2026-12-21 | A dated collection brought back by a restore or an import whose start date is that of a trophy already won is not put back; the message says so | user |
| 2026-12-21 | Unreadable trophies file: an import with trophies is refused before any write; a complete dated collection stays as it is and becomes a trophy once the file is repaired or removed by hand; the Collection tab says the trophies cannot be read | user |
| 2026-12-21 | Increment 6a verified alone: GATES OK, 3138 passed; not wired yet into the real backups (increment 6b) | orchestrator |

| Date | State when the work stopped | By |
| --- | --- | --- |
| 2026-12-21 | Branch feature/dated-collections at aa14db12: increments 1, 2, 3, 4 and 8a merged and verified (Rust GATES OK, 3119 passed; front end 1778 tests, 100 %) | orchestrator |
| 2026-12-21 | Branch worktree-t86-files at d90138c4: increment 6a, verified alone (GATES OK, 3138 passed), not merged, not wired into the real backups (BackupService::with_dated_collections is not called by the facade) | orchestrator |
| 2026-12-21 | Branch worktree-t86-service: increment 5, commits 3219b497 (setting), 69dfa133 (use cases), fb8633d7 (documents), not verified by the runner; the pause rule (what is found while the setting is off is lost) was being written by the developer, uncommitted in the worktree /mnt/c/dev/D2RSaveManager-wt/t86a when the work stopped | orchestrator |
| 2026-12-21 | To do when the work resumes: finish and verify increment 5, merge it then 6a into the feature branch (conflict expected in facade/tests/data_import.rs and on CollectionCopy::NotStarted renamed Nothing), runner on the result; then 6b (restore of a backup with the question to the user, same-start trophy never overwritten, wiring of the backups, a facade test that a backup writes the three files, the double WARN of an unreadable file removed, in-memory dated collection forgotten after an import or a restore), 7, 8b, 9 | orchestrator |
| 2026-12-21 | Still to ask the user: the inspection of a zip before an import does not say that the dated collection in progress will be replaced | orchestrator |
| 2026-12-21 | For increment 9: collection-start.png, its section of the guide and its cell of the README gallery go; architecture.md still describes the removed start screen (near its line 1709); collection-entry.png shows the old button text; the list of what increment 2 removed is to be shown to the user | orchestrator |

| Date | State when the work stopped (replaces the lines above on increment 5) | By |
| --- | --- | --- |
| 2026-12-21 | Increment 5 finished and verified alone on worktree-t86-service at 8e4499c9 (commits 3219b497, 69dfa133, fb8633d7, 0ddb8e07, 8e4499c9): GATES OK, 3172 passed, 2 ignored; golden: settings.json gains datedCollections only; pushed; not merged into the feature branch yet | orchestrator |
| 2026-12-21 | The pause starts at the first scan made with the setting off; a change of the setting runs a scan at once (trigger CHANGE), added by the developer: to validate with the user | developer |
| 2026-12-21 | Open points of increment 5 for the next increments: the Chronicle dates to the minute (a find in the minute of a pause edge may fall on the wrong side); the start is refused while a complete collection is not a trophy yet; the trophies are read whatever the setting (increment 7 hides them); the start and the deletion do not go through copies.unless_running (increment 6b); the label of the setting in configuration.md is provisional; facade methods for increment 7: start_dated_collection, delete_dated_collection, dated_collections, dated_collection, trophy; errors DatedCollectionError | developer |

| Date | Decision or finding | By |
| --- | --- | --- |
| 2026-12-21 | main (TASK-100 included) is merged into the feature branch before increments 6b, 7, 8b and 9, as a merge of its own with its own runner pass | user |
| 2026-12-21 | A change of the setting of the dated collections runs a scan at once: validated | user |
| 2026-12-21 | Import of a zip that holds a dated collection while another one is in progress: the application asks the user which one to keep, as for the restore of a backup | user |
| 2026-12-21 | Label of the setting in the Settings window: "Collections datées" / "Dated collections", a checkbox, checked by default | user |
| 2026-12-21 | Increments 5 and 6a merged into feature/dated-collections at 8a4cb066 (conflicts in collection_copies.rs, json_collection_store.rs and architecture.md resolved by the developer; his run: 3191 passed, 2 ignored) | orchestrator |
| 2026-12-21 | Finding of the merge, for increment 6b: after an import that replaces the dated collection, the service still holds the old one in memory (forget_dated is called by no use case) and the next scan may write it over the imported one | developer |
| 2026-12-21 | Finding of the merge, for increment 6b: storage.md says nothing else than the start of a pause writes the dated files while the setting is off, but the import writes them whatever the setting | developer |
| 2026-12-21 | Finding of the merge: a backup copies the dated collection and the trophies from the files, the global collection from what the service holds in memory | developer |

| Date | Decision or finding | By |
| --- | --- | --- |
| 2026-12-21 | main merged into the feature branch at d129d888: runners green (Rust GATES OK, 3191 passed; front end 1779 tests, 100 %, build OK) | orchestrator |
| 2026-12-21 | Contract of the choice at a restore or an import, shared by increments 6b, 7 and 8b: the use case takes an optional choice (keep the one in progress, or replace it); without a choice while two different dated collections meet, the request is refused before any write with the code DATED_COLLECTION_CHOICE_REQUIRED (409); the list of the backups and the inspection of a zip say enough for the interface to ask before the request; one choice for all the modes of a zip | orchestrator |

| Date | Decision or finding | By |
| --- | --- | --- |
| 2026-12-21 | Increment 7 delivered on worktree-t86-service at c3a9f43b (cb5df7b5, 6d843e97, c3a9f43b); developer run: GATES OK, 3208 passed; runner check in progress | orchestrator |
| 2026-12-21 | Contract of increment 7: GET /collection?which=global, dated or trophy (with started); GET /collection/dated (overview for the selector); POST /collection/dated (201); DELETE /collection/dated; codes DATED_COLLECTIONS_TURNED_OFF, DATED_COLLECTION_IN_PROGRESS, DATED_COLLECTION_NOT_TROPHY_YET, DATED_COLLECTION_UNREADABLE_SAVE, DATED_COLLECTION_NO_SAVES, DATED_COLLECTION_NOT_FOUND, TROPHY_NOT_FOUND, TROPHIES_UNREADABLE | developer |
| 2026-12-21 | To validate with the user: the deletion of an unreadable dated collection is refused while the setting is off; xtask compare replays the start and the deletion of a dated collection with --writes | developer |

| Date | Decision or finding | By |
| --- | --- | --- |
| 2026-12-21 | Increment 7 verified by the runner at c3a9f43b (GATES OK, 3208 passed) and merged into the feature branch at 2cc42869 (same tree) | orchestrator |
| 2026-12-21 | Increment 8b split: 8b1 (selector, start, deletion, trophies, setting) started from 2cc42869; 8b2 (choice at a restore and at an import) after 6b | orchestrator |
| 2026-12-21 | Increment 6b delivered on worktree-t86-files at e7723e7c (09859649, ff095b9f, 3d56e417, 9bdcc77b, a6861ce5, 762be5a8, e7723e7c); developer run: GATES OK, 3231 passed; mutants of the diff: 50 caught, 0 missed | orchestrator |
| 2026-12-21 | Contract of 6b: restore body gains dated (keep or replace); CollectionRestored gains dated (none, restored, kept, replaced, alreadyTrophy, unreadable), datedSetAside, trophiesAdded; CollectionBackup gains datedStartedAt, datedUnreadable, trophies; DataImportInspection and DataImportResult gain datedCollections per mode | developer |
| 2026-12-21 | Transitional after 6b: the import route sends no choice yet, so a zip in conflict is refused; increment 7b adds the parameter dated=keep or replace, with the merge of 6b and 7 | orchestrator |
| 2026-12-21 | Choices of 6b accepted: a dated collection in progress that cannot be read counts as a conflict (the choice is asked); same start date on both sides: replaced without a question, set aside first; order of the writes: set-asides, trophies, dated collection, global collection | developer, accepted by the orchestrator |

| Date | Decision or finding | By |
| --- | --- | --- |
| 2026-12-21 | Restore of a backup whose dated collection cannot be read: the global collection and the trophies are restored, the dated collection in progress is not touched, and the message says the one of the backup cannot be read | user |
| 2026-12-21 | A backup or a zip brings a trophy whose start date is that of the dated collection in progress: the trophy is added, and the dated collection in progress, already won, is set aside then removed, so that a new one can start | user |
| 2026-12-21 | While the setting is off, the deletion of an unreadable dated collection stays accepted by the API; the interface does not offer it | user |
| 2026-12-21 | Increment 8b1 delivered on worktree-t86-front at a51bbc59 (4512fbc4, c3728eca, 2913daa9, 7fe3742c, a51bbc59); developer run: 105 files, 1855 tests, 100 %, build OK; runner check in progress | orchestrator |
| 2026-12-21 | Choices of 8b1 to show to the user: the warning of the Settings window is shown at every untick, whatever the mode shown holds; a consultation of the tab clears the novelties the status counts, never on a trophy; an unreadable dated collection is not in the list; the texts en / fr of the selector and of the setting | developer |
| 2026-12-21 | For increment 9: user-guide.md still says a started collection cannot be started again (section "Starting a collection"); screenshots to retake: collection-start.png (to remove), collection.png, settings.png, probably collection-restore.png and collection-entry.png | developer |

| Date | Decision or finding | By |
| --- | --- | --- |
| 2026-12-21 | Increment 8b1 verified by the runner at a51bbc59 (105 files, 1855 tests, 100 %, build OK; first run not conclusive: worker start timeouts, machine loaded) and merged into the feature branch at cb5631cb | orchestrator |
| 2026-12-21 | Merge of 6b with 7 and increment 7b on worktree-t86-files (1f539f26, 74a7eedf, 7db8a0b4, ba980e9d, d9b315ac, 858874b3): POST /data/import?dated=keep or replace; the four codes of a running work declared on the start and the deletion; own message when the dated collection in progress cannot be set aside; developer run: GATES OK, 3254 passed | developer |
| 2026-12-21 | Increment 7c on worktree-t86-files (38b9224c, edf08934, 49eda845, 82525952): the three decisions of the user built; new fields datedWonAsTrophy, wonAsTrophy, currentWonAsTrophy; developer run: GATES OK, 3272 passed | developer |
| 2026-12-21 | Choices of 7c accepted: two booleans instead of a new outcome value; only a brought trophy ends the dated collection in progress, never one the mode already holds; an unreadable dated collection in progress is never ended; when the brought dated collection cannot be read and a brought trophy has the start date of the one in progress, the one in progress is set aside and removed | developer, accepted by the orchestrator |
| 2026-12-21 | Increment 7d started with the merge of the backend into the feature branch: the inspection of a zip announces, per mode, that the dated collection in progress will end, even when the zip brings only trophies; the service forgets every mode ended by an import, even when a later deletion fails | orchestrator |

| Date | Decision or finding | By |
| --- | --- | --- |
| 2026-12-21 | Backend increments 6b, 7b and 7c merged into the feature branch at 1eddd07b; increment 7d on it (94b00f2e, ade12bde, 54b5af1b, f96e20be, 5d14e87d): the inspection of a zip and the list of the backups say when trophies end the dated collection in progress (startedAt may be null in the inspection, currentWonAsTrophy on each backup); an import forgets a dated collection it deleted before a later failure; developer run: GATES OK, 3277 passed | developer |
| 2026-12-21 | main (TASK-35, TASK-37) merged into the feature branch at 8463c401; runner Rust in progress on it | orchestrator |
| 2026-12-21 | Increment 8b2 started from 8463c401; the front end is red until it lands (api.test.ts: the code DATED_COLLECTION_CHOICE_REQUIRED of the contract is unknown to api.ts) | orchestrator |

| Date | Decision or finding | By |
| --- | --- | --- |
| 2026-12-21 | Feature branch verified by the Rust runner at 8463c401: GATES OK, 3277 passed, 2 ignored | orchestrator |
| 2026-12-21 | Increment 8b2 delivered on worktree-t86-front at c66b44cc (4b3d604e, d3e4963d, bb7ab437, d1c4424d, 89197b12, 6c62b0a4, c66b44cc): the choice of the dated collection to keep in the restore window and in the import window; developer run: 106 files, 1912 tests, 100 %, build OK; runner check in progress | orchestrator |
| 2026-12-21 | Choices of 8b2 to show to the user: the question is a block with two radio buttons inside each window, after the existing confirmation; the result stays a toast of 4.5 s although it now holds paths and one sentence per mode; with the setting off, the question is still asked but nothing else about dated collections is said; layout not checked on screen | developer |
| 2026-12-21 | For increment 9: collection-restore.png and data-import.png to retake; two new screenshots useful (the choice in the restore and in the import) | developer |

End of the task (increments 9 to 12):

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The delete button of the dated collection shows only while the list shows the dated collection, or when it is unreadable | user |
| 2026-12-21 | A file set aside whose name is taken in the same second gets a number, -2 to -100; past it the action is refused; the limit is kept | user |
| 2026-12-21 | The result messages of the restore and of the import stay until the user closes them | user |
| 2026-12-21 | The import window opens at its top, its buttons fixed at the bottom | user |
| 2026-12-21 | Small defects fixed: text of the Data tab, "< 1 %" for a group with finds, row of a backup, alignment of the button; the dates to the minute are not changed | user |
| 2026-12-21 | The plurals written with "(s)" go to TASK-111; only the result sentence of the restore is fixed here | user |
| 2026-12-21 | The import counts the trophies: those of the file and the new ones at the inspection, those added in the result | user |
| 2026-12-21 | The block "Trophies" of the import is hidden while the setting is off; a mode with no trophy in the file has no row | orchestrator |
| 2026-12-21 | The message of the deletion of a dated collection stays until closed too, as the two other messages that hold full paths | orchestrator |
| 2026-12-21 | The refusals of the import and of the restore wrap anywhere, so a long path stays in the window | orchestrator |

| Check | Result |
| --- | --- |
| Ten checks in the browser on a copy of the reference saves (increment 11) | all pass; review screenshots kept in the session scratchpad |
| Rust runner on e43028c1 (feature branch with main merged) | GATES OK, 3288 passed, 2 ignored, openapi copies identical |
| Front runner on e43028c1 | 106 files, 1945 tests, 100 % statements, branches and lines, gate without a gap, build OK |
| Tree of the merge commit 7a61e657 on main | identical to e43028c1 |
| groma scan and lint on main after the merge | scan: 12 created, 92 refreshed; lint: 34 findings, 30 accepted, 4 new, 0 stale lines |

| Known limit, not fixed | Detail |
| --- | --- |
| Row of the import after a late choice | when a dated collection starts between the inspection and the click on Import, the row still says "put back" while the question below asks the choice; a fix needs a new text or an API change |
| Separator alone at the end of a line | in the restore window, on a screen narrower than about 470 px |
| Unreadable trophies at the inspection | every trophy of the zip is announced as new; the import itself is refused |
| Trophies file rewritten | the import rewrites it even when no trophy is added |
| Other plurals | "0 trouvés", "4 COPY(IES)", "find(s) lost": TASK-111 |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Each game mode has a global collection that starts by itself, and can have a dated collection that counts only what is found after its start. A complete dated collection becomes a trophy. The dated collection can be deleted (its file is set aside), turned off by a setting, and travels with the backups, the restore of a backup and the data export / import, with the choice of the user on a conflict. Verified by the runners on the merged result (GATES OK, 3288 Rust tests; 1945 front tests, 100 %, build OK) and by ten checks in the browser. Merge commit 7a61e657 on main; ships in release 1.7. Follow-ups: plurals in TASK-111; the known limits are listed in the notes.
<!-- SECTION:FINAL_SUMMARY:END -->
