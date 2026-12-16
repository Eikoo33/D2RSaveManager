---
id: TASK-23
title: Configurable cleanup of the histories
status: To Do
assignee: []
created_date: '2026-12-16T19:01:35Z'
updated_date: '2026-12-16T19:34:47Z'
labels:
  - backend
  - frontend
milestone: m-4
dependencies: []
references:
  - doc/technical/storage.md
type: feature
ordinal: 23000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's idea (2026-12-09): purge the scan and backup histories (history/scans.json, history/backups.json) according to settings editable in the interface, for example a retention period or a number of entries per history, instead of today's fixed limits (RG-BD-02 for the scans, HISTORY for the backups). The exact settings and their default values are to be decided with the user.
<!-- SECTION:DESCRIPTION:END -->
