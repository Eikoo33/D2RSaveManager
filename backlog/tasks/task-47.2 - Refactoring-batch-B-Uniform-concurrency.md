---
id: TASK-47.2
title: 'Refactoring batch B: Uniform concurrency'
status: Done
assignee: []
created_date: '2026-12-16T19:07:15Z'
updated_date: '2026-12-16T19:34:54Z'
labels:
  - backend
milestone: m-5
dependencies: []
parent_task_id: TASK-47
type: refactor
ordinal: 49000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
### Concurrency

Done in `d2r-app` (B1 and B2, 2026-12-11): `AppSettings` recovers a poisoned lock, and `ArchiveService` takes `&self` with an internal `exclusive: Mutex<()>`, like `BackupService`. `Services` no longer wraps `ArchiveService` in a `Mutex` (B3).
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Batch B: Uniform concurrency

Done (2026-12-11): B1 (`AppSettings` survives a poisoned lock; the in-memory settings keep the modified value if the write panics, as when it fails without panicking), B2 (`ArchiveService` takes `&self` and locks itself), B3 (`Services` holds the `ArchiveService` without a `Mutex`).
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Done on 2026-12-11, published in release 1.1 (see the parent task for the decisions and the progress of every batch).
<!-- SECTION:FINAL_SUMMARY:END -->
