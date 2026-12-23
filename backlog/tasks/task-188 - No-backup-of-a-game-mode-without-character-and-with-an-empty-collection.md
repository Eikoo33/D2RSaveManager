---
id: TASK-188
title: No backup of a game mode without character and with an empty collection
status: To Do
assignee: []
created_date: '2026-12-23T23:43:32Z'
updated_date: '2026-12-23T23:44:39Z'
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
