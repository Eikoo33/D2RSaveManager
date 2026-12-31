---
id: TASK-260
title: 'Floating item card: the name of the item gets more room beside the buttons'
status: To Do
assignee: []
created_date: '2026-12-29T23:05:08Z'
updated_date: '2026-12-31T14:59:22Z'
labels:
  - frontend
milestone: m-13
dependencies:
  - TASK-257
references:
  - backlog/assets/item-card-buttons.png
  - doc/design/item-card-mockup/README.md
priority: low
type: enhancement
ordinal: 268000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-30, after TASK-257: keep the header as it is for now, and keep the proposals here.

On a floating card, 300 px wide, the three buttons (fold, pin, close) take 82 px at the right of the first line. A name of medium length then wraps: "Item: Harlequin / Crest". The name stays whole and readable. It is also written in large letters under the picture of the item. So this is a comfort, not a fault. A docked card only has the ✕ and does not have this problem.

![Four variants of the buttons of the floating card, beside the state of today](/assets/item-card-buttons.png)

The picture is `backlog/assets/item-card-buttons.png`. Its first column is the state of today.

| Variant | Harlequin Crest | Coral Small Charm of Vita | Drawback |
|---|---|---|---|
| 1. Buttons closer to each other | one line | two lines | smaller buttons to aim at |
| 2. Buttons on a line of their own, with the grip | one line | one line | about 26 px more in height when the name already fitted |
| 3. Fold and pin on the left, under the grip | one line | two lines | the inventory size wraps in turn |
| 4. No label "Item:" | one line | two lines | the user asked for this label in TASK-257 |

**Open point, to ask the user when the task starts.** Which variant? Advice of the orchestrator: variant 2. The name has the whole width, and the bar shows where to hold the card to move it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The open point of the description is asked to the user through the question dialog before any code
- [ ] #2 On a floating card, the names Harlequin Crest and Coral Small Charm of Vita wrap as on the variant chosen by the user, in French and in English
- [ ] #3 The buttons fold, pin and close and the grip work as today, with the mouse and with the keyboard, folded card or not
- [ ] #4 A docked card does not change
- [ ] #5 A long name of item, of owner or of folder never goes under the buttons nor out of the card, at the narrowest width
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
