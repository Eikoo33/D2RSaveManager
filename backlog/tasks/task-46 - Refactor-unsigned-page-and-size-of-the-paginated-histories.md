---
id: TASK-46
title: 'Refactor: unsigned page and size of the paginated histories'
status: To Do
assignee: []
created_date: '2026-12-16T19:02:33Z'
updated_date: '2026-12-16T19:34:53Z'
labels:
  - backend
dependencies: []
references:
  - backend/crates/d2r-app/src/history.rs
type: refactor
ordinal: 46000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Left out of batch F of the refactoring plan (2026-12-11): moving page / size to unsigned types. What page_of does with a negative value has not been read, and that behaviour may be frozen by the golden files (backend/testdata/golden).
<!-- SECTION:DESCRIPTION:END -->
