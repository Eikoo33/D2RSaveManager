---
id: TASK-47.8
title: 'Refactoring batch I: Application facade in d2r-app'
status: Done
assignee: []
created_date: '2026-12-16T19:07:31Z'
updated_date: '2026-12-16T19:34:56Z'
labels:
  - backend
milestone: m-5
dependencies: []
parent_task_id: TASK-47
type: refactor
ordinal: 55000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
### Histories fed

Done (batch I, 2026-12-11): the channels and `record_received()` are removed. `RecordedScans` and `RecordedBackups` record each run before the call that made it returns, and the facade of `d2r-app` goes through them. The first proposal (a `ScanObserver` called by the library) was set aside: the scan would have depended on the history.

### Application logic

Found on 2026-12-11, when the backlog was reviewed against the [hexagonal architecture](../../doc/technical/architecture.md#hexagonal-architecture). These are the two clearest gaps, and § 1 to 8 did not list them.

Done (batch I, 2026-12-11). `Services` held application logic (it sequenced "scan, then record the history" and its tests checked behaviours), the inbound ports were defined by their adapters, and the `status` route counted the characters itself. The application now has a facade in `d2r-app` (`AppFacade`), which implements the inbound ports of `d2r_app::inbound`, composes the use cases and is tested with the fakes of the ports; the assembly only builds it.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Batch I: Application facade in d2r-app

Done (2026-12-11). Added after the review against the hexagonal architecture (§ 9), it replaced batch C (histories without a channel).

- I1, I2: `RecordedScans` (`scan/recorded_scans.rs`) and `RecordedBackups` (`backup/recorded_backups.rs`) compose a use case and its history under their own `recording` lock: a run is in the history when the call that made it returns. A backup stays running until it is recorded, so a read never sees "not running" with the previous `lastRun`.
- I3a: the inbound ports are defined in `d2r_app::inbound` and stay separate traits, one per inbound adapter (`Application` with its command traits, `Jobs`, `TrayFacade`), so that each adapter only sees what it calls (choice of the orchestrator; the point was left open). `d2r-http/src/ports.rs` only keeps `ApiState`.
- I3b: `d2r_app::facade::AppFacade` implements every inbound port and composes the use cases; `d2r-server/src/services.rs` only chooses the real adapters (`ServerPorts`) and builds it.
- I4: the `mpsc` channels between the use cases and the histories, `record_received()` and `BackupService::is_running` are removed.
- I5: the counts and the revision of the status are built by `read_queries::snapshot_status`.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Done on 2026-12-11, published in release 1.1 (see the parent task for the decisions and the progress of every batch).
<!-- SECTION:FINAL_SUMMARY:END -->
