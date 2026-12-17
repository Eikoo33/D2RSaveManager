---
type: Groma Flow
title: Refresh the favourite lists after a scan
groma:
  id: refresh-the-favourite-lists-after-a-scan
---

Every scan, whatever its trigger, ends with a step the facade registered on the recorded scans: the favourite lists are read again, each entry whose item is found in the new snapshot is taken from its first copy (description in the item language and where it lies), and only the lists that changed are written back. An entry found nowhere keeps its last known place. A list that cannot be read or written is logged and skipped.

## Steps

| From | To | Action |
| --- | --- | --- |
| [Application facade and inbound ports](../systems/d2rsavemanager/containers/backend/components/application-facade.md "application-facade") | [Save scan](../systems/d2rsavemanager/containers/backend/components/save-scan.md "save-scan") | Scans the saves |
| [Save scan](../systems/d2rsavemanager/containers/backend/components/save-scan.md "save-scan") | [Favourite lists](../systems/d2rsavemanager/containers/backend/components/favourites.md "favourites") | Refreshes the lists from the snapshot |
| [Favourite lists](../systems/d2rsavemanager/containers/backend/components/favourites.md "favourites") | [Data folder JSON stores](../systems/d2rsavemanager/containers/backend/components/json-stores.md "json-stores") | Writes the changed lists |
