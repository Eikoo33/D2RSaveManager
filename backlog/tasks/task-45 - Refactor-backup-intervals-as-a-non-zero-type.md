---
id: TASK-45
title: 'Refactor: backup intervals as a non-zero type'
status: To Do
assignee: []
created_date: '2026-12-16T19:02:30Z'
updated_date: '2026-12-16T19:34:53Z'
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
