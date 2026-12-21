---
type: Groma Group
title: Application core
description: Facade, ports and shared services of the application
groma:
  id: backend-application-core
---

What every use case relies on: the facade implementing the inbound ports, the API data model, error codes and texts, settings, histories, time, game detection, the saves write lock and the save store ports.

## Members

- [Application facade and inbound ports](../systems/d2rsavemanager/containers/backend/components/application-facade.md "application-facade")
- [Scan data model](../systems/d2rsavemanager/containers/backend/components/api-models.md "api-models")
- [Error reporting](../systems/d2rsavemanager/containers/backend/components/error-reporting.md "error-reporting")
- [Settings](../systems/d2rsavemanager/containers/backend/components/settings.md "settings")
- [Histories](../systems/d2rsavemanager/containers/backend/components/histories.md "histories")
- [Time](../systems/d2rsavemanager/containers/backend/components/time.md "time")
- [Game detection](../systems/d2rsavemanager/containers/backend/components/game-detection.md "game-detection")
- [Saves write lock](../systems/d2rsavemanager/containers/backend/components/saves-write-lock.md "saves-write-lock")
- [Save store ports](../systems/d2rsavemanager/containers/backend/components/save-store-ports.md "save-store-ports")
- [Folder opener port](../systems/d2rsavemanager/containers/backend/components/folder-opener.md "folder-opener")
- [Exclusive work](../systems/d2rsavemanager/containers/backend/components/exclusive-work.md "exclusive-work")
- [Storage layout](../systems/d2rsavemanager/containers/backend/components/storage-layout.md "storage-layout")
- [Save files and folders](../systems/d2rsavemanager/containers/backend/components/save-files.md "save-files")
