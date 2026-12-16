---
id: TASK-43
title: 'Refactor: owner fields copied in each ItemRecord'
status: To Do
assignee: []
created_date: '2026-12-16T19:02:25Z'
labels:
  - refactoring
dependencies: []
references:
  - backend/crates/d2r-app/src/models/items.rs
ordinal: 43000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ItemRecord copies owner_name, owner_class and folder for each item; an Arc<str> would do if memory matters. Code quality, no user-visible change.
<!-- SECTION:DESCRIPTION:END -->
