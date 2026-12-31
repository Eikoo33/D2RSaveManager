---
id: TASK-232
title: >-
  Last finds: the ten last items discovered, with their date and the copies that
  are not as good
status: To Do
assignee: []
created_date: '2026-12-28T17:27:31Z'
updated_date: '2026-12-31T14:52:24Z'
labels:
  - backend
  - frontend
dependencies:
  - TASK-182
references:
  - doc/functional/business-rules.md
  - doc/technical/storage.md
  - doc/design/last-finds-mockup/README.md
type: feature
ordinal: 240000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
**MOCKUP TO BE REWORKED.** A first mockup is in `doc/design/last-finds-mockup/`. The user is not satisfied with it yet (2026-12-31). It is a draft, not a reference: do not build the screen from it. Ask the user what to change, draw it again, and get their approval before any code.

User's request (2026-12-28): follow the discovery date of the items, but only for the ten last scanned items that have a unique identifier. A tab shows them, in the overlay and in the application (user decision, 2026-12-28). It also tells whether a mule or a character holds a copy that is not as good, so that the player knows at once whether a find replaces something.

What was found in the save format when the user asked the question:

- An item holds no date. The Chronicle of Reign of the Warlock dates the first find of each unique, set item and runeword, never each copy.
- A complete item holds a 32-bit identifier (`Item.identifier`). It follows the item from one save to another. A compact item (rune, gem, potion) and an item bought from the player have none, so they are out of this task.
- An item can carry an optional block of 128 bits that the reader skips (`read_realm_data`). Its content was not checked.

So the date is the one of the first scan that sees the item. It is close to the real find only when the application runs during the game.

The comparison "not as good" exists since TASK-182 on feature/overlay only (rule RG-OBJ-08, `GET /api/spare`). It compares the copies of the same unique, set item or runeword.

Open points, to ask the user when the task is launched (proposals of the orchestrator):

| # | Question | Proposal |
|---|---|---|
| 1 | Release: the comparison is on feature/overlay (2.0). Wait for it, or bring the rule to main first | 2.0, on feature/overlay |
| 2 | Which items count: every quality, or only uniques, set items, runewords, and rare or magic items | every item with an identifier, except the hidden miscellaneous items |
| 3 | An item seen for the first time by the scan that starts the tracking | known items, without a date: they are never in the list |
| 4 | A character or an old save restored, or copied from another computer: its items look new | an identifier already seen keeps its date. The others count as finds |
| 5 | An item sold, dropped or lost since | it stays in the ten, marked as no longer in the saves |
| 6 | "Not as good" for a magic or rare item, which has no other copy to compare | no comparison is shown |
| 7 | Place in each of the two. Application: a tab of the header, or a sub-tab of Transfer beside Spare copies. Overlay: a tab of its own, or a part of the tab Mules | a sub-tab of Transfer, and a tab of its own in the overlay |
| 8 | Actions on a row: buffer button, favourite, opening of the owner | the same as in Spare copies |
| 9 | Ten items per game mode, or ten in all | per game mode |
| 10 | Should the skipped block of 128 bits be looked at first, in case it holds a date | yes, a short check on a copy of the saves before any code |
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The open points of the description are asked to the user before the development, and their answers are in the notes
- [ ] #2 The first scan that sees an item with an identifier records its date; the item keeps this date when it moves to another place, character or stash
- [ ] #3 The items already present when the tracking starts are not shown as finds
- [ ] #4 A tab lists the ten last items discovered, the newest first, each with its date, its owner and its place
- [ ] #5 Each row tells whether a mule or a character holds a copy of the same item that is not as good, with its owner, its place and the values that differ
- [ ] #6 The record of the dates survives a restart of the application, stays of a bounded size, and its format is in storage.md
- [ ] #7 A failed write of the record is logged and does not stop the scan
- [ ] #8 The list and its comparison are shown both in the overlay and in the application
- [ ] #9 The mockup doc/design/last-finds-mockup is reworked with the user and approved by them before any code
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
**State of the mockup (2026-12-31): to be reworked.** `doc/design/last-finds-mockup/` keeps the draft. The user did not say yet what does not suit them.

| Date | Decision | By |
|---|---|---|
| 2026-12-31 | The mockup is saved in `doc/design/`, but it is to be reworked: the user is not satisfied with it for the moment | user |
| 2026-12-31 | The list holds 50 finds, and this number can be changed. It replaces the ten items of the title, of the description and of criterion #4 | user |

| Point | State |
|---|---|
| Place in the application | Not decided. The user hesitated about a sub-tab of Collection. The mockup draws it there, on the advice of the orchestrator, instead of the sub-tab of Transfer proposed in point 7 |
| Record of the finds on the disk | Not decided. The user began to describe a separate file, then withdrew the request. To ask again |
| Largest number of finds | 200 in the mockup, a choice of the orchestrator. To confirm |
<!-- SECTION:NOTES:END -->
