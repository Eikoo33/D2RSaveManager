---
id: TASK-68
title: >-
  Bug: arrows in a drop-down list of the Items tab move the selected item, and
  two shared helpers
status: In Progress
assignee: []
created_date: '2026-12-17T21:18:50Z'
updated_date: '2026-12-17T21:19:01Z'
labels:
  - frontend
  - backend
milestone: m-4
dependencies: []
priority: medium
type: bug
ordinal: 76000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the analysis of the 32 findings of groma lint on 2026-12-17. (1) ItemsView.vue: onKey is listened to on the whole layout and does not spare the select elements (sockets, owner, sort): with one of them focused, the up and down arrows change the selected item and the default action is prevented, so the option does not change. CharacterDetail.vue already ignores a SELECT target. Found by reading the code. (2) The item id of a request body is parsed the same way in router/buffer.rs, router/favourites.rs and router/item_move.rs, whose parse_item_id can be shared. (3) itemOwner of ItemMoveDialog.vue duplicates recordOwner of ownerLabel.ts. The 29 other findings are kept as they are: same shape, different role, or one to five lines in independent modules.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With a drop-down list of the Items tab focused, the up and down arrows leave the selected item unchanged and their default action is not prevented
- [ ] #2 From the search field and the results, the arrows still move the selection
- [ ] #3 The item id of a request body is parsed by one function, with unchanged answers (golden files unchanged)
- [ ] #4 ItemMoveDialog uses recordOwner of ownerLabel.ts, with the same owner texts
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
