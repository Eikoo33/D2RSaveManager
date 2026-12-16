---
id: TASK-42
title: 'Refactor: required level computed twice'
status: To Do
assignee: []
created_date: '2026-12-16T19:02:23Z'
updated_date: '2026-12-16T19:34:52Z'
labels:
  - backend
dependencies: []
references:
  - backend/crates/d2r-app/src/item_move/move_service.rs
type: refactor
ordinal: 42000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found on 2026-12-14 (unusable items): d2r-app item_move::move_service::required_level describes the whole item to read its required level; it could call ItemDescriber::item_required_level (d2r-core describe::required_level), which the statistics use. Code quality, no user-visible change.
<!-- SECTION:DESCRIPTION:END -->
