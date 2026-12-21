---
id: TASK-47.1
title: 'Refactoring batch A: Remove Shared<T>'
status: Done
assignee: []
created_date: '2026-12-16T19:07:12Z'
updated_date: '2026-12-16T19:34:54Z'
labels:
  - backend
milestone: m-5
dependencies: []
parent_task_id: TASK-47
type: refactor
ordinal: 48000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
### Remove

Done (batch A, 2026-12-11): the four ports are implemented for `Arc<T>` in `d2r-app`, `d2r-server/src/shared.rs` is removed and `Services` passes its `Arc`s directly.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Batch A: Remove Shared<T>

Done (2026-12-11): A1 and A2 (the ports implemented for `Arc<T>` in `d2r-app`), A3 (`shared.rs` removed).
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Done on 2026-12-11, published in release 1.1 (see the parent task for the decisions and the progress of every batch).
<!-- SECTION:FINAL_SUMMARY:END -->
