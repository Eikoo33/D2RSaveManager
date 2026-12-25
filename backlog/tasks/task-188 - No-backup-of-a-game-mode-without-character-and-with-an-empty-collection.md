---
id: TASK-188
title: No backup of a game mode without character and with an empty collection
status: In Progress
assignee: []
created_date: '2026-12-23T23:43:32Z'
updated_date: '2026-12-25T21:07:49Z'
labels:
  - backend
milestone: m-14
dependencies: []
type: bug
ordinal: 196000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User report of 2026-12-24, on main: when the Expansion game mode has zero character and its full collection is empty, a backup still writes a dated folder for that mode (`<backup folder>/YYYYMMDD-<mode>`) with the collection in it. Wanted: an empty collection is not backed up, and a game mode that has nothing to back up gets no dated folder at all. Open points to ask at the start: (1) the same rule for every game mode, not only Expansion; (2) what counts as nothing: zero character active and archived, shared stash empty or absent, full collection empty, and also the dated collection and the trophies of the mode; (3) whether an empty collection is skipped even when the mode has characters; (4) what happens to the dated folders of that kind already written (left as they are, or cleaned); (5) whether the Restore window and the count of kept backups per mode need a change.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A backup writes no dated folder for a game mode that has no character and an empty collection
- [ ] #2 An empty collection is not copied into a backup
- [ ] #3 A game mode with at least one character or a collection that is not empty is backed up as before
- [ ] #4 The backup history and the log say which game modes were backed up, and a skipped mode is logged at INFO
- [ ] #5 The rule is written in business-rules.md and functional-specification.md (EF-COP-01), with its tests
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
Decisions at the start (2026-12-25):

| Date | Decision | By |
|---|---|---|
| 2026-12-25 | An empty collection is left out only when its game mode has no character, active or archived; with at least one character it is copied as before | user |
| 2026-12-25 | The dated collection in progress follows the same rule; the trophies are unchanged (copied when there is at least one) | user |
| 2026-12-25 | A mode without character but with a shared stash file keeps its dated folder, the file copied as it is | user |
| 2026-12-25 | Dated folders already written are left as they are; no cleaning | user |
| 2026-12-25 | Same rule for every game mode; the Restore window and the count of kept backups do not change | orchestrator, from the answers |
| 2026-12-25 | Fixed on the patch branch 1.8.x, created from the tag 1.8, for the release 1.8.1 | user |

State: fix merged into 1.8.x (28539c34); rust-test-runner GATES OK, 3397 passed, 2 ignored; mutations of the diff: 17 mutants, none missed; documents reviewed by doc-reviewer. Choices of the developer still to confirm with the user: a mode whose only character cannot be read counts as without character; the INFO line comes at each backup and names only the modes that get no folder at all; a copy of the day already written stays, but its folder is no longer listed for that backup. Passages of the user guide to fix before the release.

Choices of the developer confirmed by the user on 2026-12-25, no code changed:

| Date | Decision | By |
|---|---|---|
| 2026-12-25 | A mode whose only character cannot be read counts as without character; confirmed again once known that a damaged content raises no error (that silence is TASK-191) | user |
| 2026-12-25 | The INFO line of the modes left out is written at each backup | user |
| 2026-12-25 | The line names only the modes that get no dated folder at all | user |
| 2026-12-25 | A copy of the day already written stays; the backup that leaves the collection out does not list its folder | user |

Documents completed and merged into 1.8.x (4f87a207): exact cases in the specification, the business rules and their implementation, description of targetDirs in openapi.yaml, four passages of the user guide. The PDF of the user guide is regenerated at the release.
<!-- SECTION:NOTES:END -->
