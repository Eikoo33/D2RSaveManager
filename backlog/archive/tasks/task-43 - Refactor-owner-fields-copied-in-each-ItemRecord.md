---
id: TASK-43
title: 'Refactor: owner fields copied in each ItemRecord'
status: To Do
assignee: []
created_date: '2026-12-16T19:02:25Z'
updated_date: '2026-12-18T09:38:47Z'
labels:
  - backend
dependencies: []
references:
  - backend/crates/d2r-app/src/models/items.rs
type: refactor
ordinal: 43000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ItemRecord copies owner_name, owner_class and folder for each item; an Arc<str> would do if memory matters. Code quality, no user-visible change.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | The task is archived without being done: the gain is estimated at about 0.3 MB for 2,939 items (90 to 120 bytes per item, computed from the sizes of the types, not measured), for a change that touches every place that builds or reads these fields | user |
<!-- SECTION:NOTES:END -->
