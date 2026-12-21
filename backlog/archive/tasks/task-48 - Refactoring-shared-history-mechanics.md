---
id: TASK-48
title: 'Refactoring: shared history mechanics'
status: Done
assignee: []
created_date: '2026-12-16T19:07:33Z'
updated_date: '2026-12-16T19:34:54Z'
labels:
  - backend
milestone: m-8
dependencies: []
type: refactor
ordinal: 56000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
### Histories repeating the same mechanics

Done (2026-12-15, user request after `groma lint` reported the duplicates). `ScanHistory` and `BackupHistory` each loaded their content from the store (an unreadable history logged and started empty), kept it in a `Mutex` and recovered a poisoned lock. This is now `history::guarded::Guarded<D>` (`loaded(read, name)`, `lock()`), private to `d2r-app`; the public API of the two histories is unchanged.

- Left in each history, on purpose: `page` (one line, `page_of` over its own `runs`; sharing it would need a trait over the two contents, heavier than the line it removes), the records, the numbering, the retention and the store calls.
- Not shared (judged not worth it): `is_directory` of the two file adapters of `d2r-infra`, and `decimal` / `unsigned_integer` across crates.
<!-- SECTION:DESCRIPTION:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Done on 2026-12-15 (user request after groma lint reported the duplicates), merge commit c02eb6c, published in release 1.4.
<!-- SECTION:FINAL_SUMMARY:END -->
