---
id: TASK-147
title: User guide screenshots, PDF and README gallery retaken on the new graphic base
status: Done
assignee: []
created_date: '2026-12-22T14:57:58Z'
updated_date: '2026-12-23T19:11:07Z'
labels:
  - docs
  - frontend
milestone: m-11
dependencies:
  - TASK-104
type: docs
ordinal: 155000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The graphic base (TASK-104) and the layouts of the tabs (TASK-105 and the following layout tasks) change every screen. The screenshots of the user guide, its PDF and the README gallery are retaken once, after the layouts, before release 1.8 (user decision of 2026-12-22: this criterion left TASK-104).

Also to bring in line: lines 58, 62 and 78 of doc/functional/user-guide.md still say 'on the right' for the card column, which goes under the tab in a narrow window.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every screenshot of doc/functional/images/user-guide/ is retaken on the reference saves, English interface, neutral paths, following the procedure of development.md
- [x] #2 The text of the user guide matches the screens: no passage places the card column on the right without saying it goes under the tab in a narrow window
- [x] #3 frontend/public/user-guide.pdf is regenerated with npm run user-guide:pdf and committed
- [x] #4 The README gallery shows the new thumbnails, three per row, each a link to the full image
- [x] #5 The text of the user guide describes the ten layouts delivered by TASK-105, 117, 118, 119, 121, 122, 128, 129, 130 and 131 (their own user-guide criterion moved here)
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
| 1 | A | general-purpose | Screenshots of list A retaken on the new interface (17 of 17) | a498f22e | images only | Done |
| 1 | B | general-purpose | Screenshots of list B retaken (15 of 16; new-version.png left for wave 2) | 26c2776c, f0fd4a85 | images only | Done |
| 1 | text | general-purpose | Text of user-guide.md rewritten for the ten layouts | 9fbb1b23, 01b253b2, 051e1969 | documents only | Done |
| 2 | C | general-purpose | Four new screenshots (transfer-undo, sheet-items, skill-level-bubble, stash-runes) and new-version.png retaken with a simulated version | 3c74d5a1 | images only | Done |
| 2 | palette | orchestrator | The 37 screenshots stored as palette PNG (sharp, quality 50): 46.7 MB to 10.2 MB | 977568e2 | images only | Done |
| 2 | text | general-purpose | The four images in the guide, README gallery (37 thumbnails), development.md (palette step, capture of the new-version banner), PDF | 4652d4f0, 1779b743 | documents only | Done |
| 3 | review | doc-reviewer | Wording of user-guide.md (about 37 passages, three tables), development.md, README gallery checked image by image | b636bb07 | documents only | Done |
| 3 | facts | general-purpose | Seven facts of the reviewers corrected (README captions, mule sheet, Undo, refusal, cards, filters); PDF regenerated after the merge of main | bbf78609, 074a0c83 / merge 6d0b0168 | PASS on 1cac1be2 (main merged into the branch): 4035 tests in 162 files, 100% lines and branches, ledger empty, build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-22 | The layout tasks do not touch the user guide: its text, screenshots and PDF are all brought in line here, once the screens no longer move | user |

Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The screenshots are stored as palette PNG, light setting (about 0.44 MB instead of 1.94 MB for the character sheet), after a before / after sample | user |
| 2026-12-23 | The new-version banner is captured with a simulated version: a server built in a copy with version 1.8.0, and the capture page answering in place of GitHub that a release 1.9 exists; nothing of it is committed | user |
| 2026-12-23 | Four more screenshots: the Undo message of the Transfer tab, the Items tab of a sheet, the bubble of a skill level, the Runes tab of the stash | user |
| 2026-12-23 | The PDF weighs 14.2 MB (5.5 MB before, 62 pages, 37 images): kept as it is; Edge writes each image uncompressed, so the palette does not lighten it | user |
| 2026-12-23 | The card of an item never goes under the tab: only the side window does, in a narrow sheet; the guide says so (criterion 2 read that way) | text agent, checked in the code |
| 2026-12-23 | The Backups tab has no sub-tabs: the guide and the README caption say "Restore window" | reviewer, checked in the code |

| Check | Result |
|---|---|
| Final runner | PASS on 1cac1be2: 4035 tests in 162 files, 100% lines and branches, ledger empty, build OK |
| Images | 37 files in the folder, 37 cited in the guide, 37 in the README gallery (12 rows of three and one row of one); every caption of the gallery compared with its image by the reviewer |
| Screenshots | reference saves, English interface, paths under C:\Users\Public; the test servers of the agents stopped with their own settings file and their folders deleted |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge, result in the report of the orchestrator |
| Rust | not touched by the task |

Not proved: nobody looked at the pages of the PDF (no PDF rendering tool on the machine; counted in the file: 62 pages, 37 images 1440 px wide). The three sentences added to the guide after the review (mule sheet, Undo, refusal, cards) were not read again by the doc-reviewer. In sheet-items.png the last visible row is cut by the bottom of the scrolling list. Left open: RG-SKL-01 does not list the title "Skills from items" among the texts in the item language.

Documents modified: user-guide.md, its 37 screenshots, frontend/public/user-guide.pdf, README.md (gallery), development.md (screenshots procedure, PDF size).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The user guide describes the interface of release 1.8: its text is rewritten for the new layouts, its 37 screenshots are retaken (four of them new) and stored as palette PNG, its PDF is regenerated and the README gallery shows them all. Merge commit 6d0b0168 on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
