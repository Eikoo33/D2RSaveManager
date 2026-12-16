---
id: TASK-37
title: 'Icon: simplified variant for 16 / 32 px'
status: To Do
assignee: []
created_date: '2026-12-16T19:02:10Z'
updated_date: '2026-12-16T19:34:51Z'
labels:
  - frontend
  - installer
dependencies: []
references:
  - installer/windows/make_icon.py
type: enhancement
ordinal: 37000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The browser tab (favicon.svg) and the 16 and 32 px entries of the .ico show the detailed drawing (chest and flame) reduced, hard to read at that size. A simplified drawing for the small sizes, used by the tab and by those .ico entries (installer/windows/make_icon.py). The multi-size .ico (16 to 256 px) already exists and is embedded in the setup and the executables (checked on 2026-12-14).
<!-- SECTION:DESCRIPTION:END -->
