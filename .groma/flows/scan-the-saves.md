---
type: Groma Flow
title: Scan the saves
groma:
  id: scan-the-saves
---

A timer (start-up, schedule, or live check while the game runs) asks the facade to scan: the library reads each save through the parse cache, describes the items, computes the statistics and publishes a new snapshot, then the scan is recorded in its history.

## Steps

| From | To | Action |
| --- | --- | --- |
| [Job timers](../systems/d2rsavemanager/containers/backend/components/job-timers.md "job-timers") | [Application facade and inbound ports](../systems/d2rsavemanager/containers/backend/components/application-facade.md "application-facade") | Runs the scan job |
| [Application facade and inbound ports](../systems/d2rsavemanager/containers/backend/components/application-facade.md "application-facade") | [Save scan](../systems/d2rsavemanager/containers/backend/components/save-scan.md "save-scan") | Scans the saves |
| [Save scan](../systems/d2rsavemanager/containers/backend/components/save-scan.md "save-scan") | [Save store ports](../systems/d2rsavemanager/containers/backend/components/save-store-ports.md "save-store-ports") | Lists and reads the files |
| [Save scan](../systems/d2rsavemanager/containers/backend/components/save-scan.md "save-scan") | [Save file reader](../systems/d2rsavemanager/containers/backend/components/save-reader.md "save-reader") | Parses changed saves |
| [Save scan](../systems/d2rsavemanager/containers/backend/components/save-scan.md "save-scan") | [Item describer](../systems/d2rsavemanager/containers/backend/components/item-describer.md "item-describer") | Describes the items |
| [Save scan](../systems/d2rsavemanager/containers/backend/components/save-scan.md "save-scan") | [Wearer statistics](../systems/d2rsavemanager/containers/backend/components/wearer-statistics.md "wearer-statistics") | Computes the statistics |
| [Save scan](../systems/d2rsavemanager/containers/backend/components/save-scan.md "save-scan") | [Histories](../systems/d2rsavemanager/containers/backend/components/histories.md "histories") | Records the scan |
| [Histories](../systems/d2rsavemanager/containers/backend/components/histories.md "histories") | [Data folder JSON stores](../systems/d2rsavemanager/containers/backend/components/json-stores.md "json-stores") | Writes history/scans.json |
