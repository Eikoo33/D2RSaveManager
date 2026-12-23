---
id: TASK-173
title: 'Backups tab: the git hint no longer says that the setup provides git'
status: Done
assignee: []
created_date: '2026-12-23T18:27:35Z'
updated_date: '2026-12-23T18:36:24Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: bug
ordinal: 181000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while rewriting the user guide (2026-12-23). The text backup.gitHint of locales/en.ts and fr.ts says that git is provided by the Windows setup. It is false: windows-installer.md and ENF-05 say the setup does not install git; the player installs Git for Windows.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 backup.gitHint says in English and French that git must be installed by the player (Git for Windows), in short plain words
- [x] #2 No other text of the interface nor of the backend says that the setup provides git (grep)
- [x] #3 The documents that quote the hint are updated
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
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | `backup.gitHint` of `locales/en.ts` and `fr.ts`; EF-GIT-02, Git block of frontend.md, HTML of the Backups tab mockup | dec6599a | PASS on dec6599a: 3982 tests in 162 files, 100% lines (4848) and branches (3708), ledger empty, build OK | Done |
| 2 | review | doc-reviewer | Wording of functional-specification.md (one sentence split) and frontend.md (nothing to change) | be71f0e8 / merge 4070dc14 | documents only | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Fix the hint (answer "Oui, les trois" to the proposed fixes) | user |
| 2026-12-23 | The other sentences of the hint are true and are kept; the hint has four sentences, one on installing git | developer, shown to the user |
| 2026-12-23 | No test pins the text; the parity test of the locales and vue-tsc cover the change | developer |

| Check | Result |
|---|---|
| Final runner | PASS on dec6599a: 3982 tests in 162 files, 100% lines and branches, ledger empty, build OK; the commit after it holds one document only |
| Same claim elsewhere | none in the other texts of locales/, in the translations of the backend, in README.md nor doc/; the version history and the note of 1.0 speak of the git bundled by the old versions and stay |
| User guide | its git paragraph was already right and does not quote the hint; backups.png does not show the hint |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge: 25 findings, 25 accepted, 0 new, 0 stale |

Not proved: no look in a real browser (the hint is a little longer). Left open: the screenshots of the Backups tab mockup still show the old text (their HTML is fixed). Noted by the reviewers, older than the task: frontend.md says the git box is disabled when no repository is detected, while a ticked box stays active; EF-GIT-02 does not say that the repository line shows the error returned when git finds no repository.

Documents modified: functional-specification.md (EF-GIT-02), frontend.md (Git block), four HTML files of doc/design/backups-tab-mockup. Definition of Done item 3: nothing to change in the user guide.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The hint under the git settings of the Backups tab now says that the player must install Git for Windows, since the setup does not include it. Merge commit 4070dc14 on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
