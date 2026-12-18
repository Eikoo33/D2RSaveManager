---
id: TASK-45
title: 'Refactor: backup intervals as a non-zero type'
status: To Do
assignee: []
created_date: '2026-12-16T19:02:30Z'
updated_date: '2026-12-18T09:23:33Z'
labels:
  - backend
dependencies: []
references:
  - backend/crates/d2r-app/src/settings.rs
type: refactor
ordinal: 45000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Optional increment F6 of the refactoring plan of 2026-12-11: intervals as a non-zero type instead of 0 = disabled (settings, schedulers, views). Advised against: the API and settings.json serve 0 anyway, so the gain is small.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | The task is archived without being done: the API and settings.json serve 0 anyway, the gain is too small | user |
<!-- SECTION:NOTES:END -->
