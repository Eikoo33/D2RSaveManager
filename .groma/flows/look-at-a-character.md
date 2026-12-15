---
type: Groma Flow
title: Look at a character
groma:
  id: look-at-a-character
---

The player opens a character card; the sheet asks the API for the character detail, which the backend answers from the current snapshot of the saves, without reading the disk again while the snapshot is valid.

## Steps

| From | To | Action |
| --- | --- | --- |
| [Player](../actors/player.md "player") | [App shell and dialogs](../systems/d2rsavemanager/containers/frontend/components/app-shell.md "app-shell") | Opens the Characters tab |
| [App shell and dialogs](../systems/d2rsavemanager/containers/frontend/components/app-shell.md "app-shell") | [Characters view](../systems/d2rsavemanager/containers/frontend/components/characters-view.md "characters-view") | Shows the cards |
| [Characters view](../systems/d2rsavemanager/containers/frontend/components/characters-view.md "characters-view") | [Character sheet](../systems/d2rsavemanager/containers/frontend/components/character-sheet.md "character-sheet") | Opens the character |
| [Character sheet](../systems/d2rsavemanager/containers/frontend/components/character-sheet.md "character-sheet") | [API client](../systems/d2rsavemanager/containers/frontend/components/api-client.md "api-client") | Requests the character detail |
| [API client](../systems/d2rsavemanager/containers/frontend/components/api-client.md "api-client") | [REST API router](../systems/d2rsavemanager/containers/backend/components/rest-api.md "rest-api") | GET /api/characters/{id} |
| [REST API router](../systems/d2rsavemanager/containers/backend/components/rest-api.md "rest-api") | [Application facade and inbound ports](../systems/d2rsavemanager/containers/backend/components/application-facade.md "application-facade") | Asks for the detail |
| [Application facade and inbound ports](../systems/d2rsavemanager/containers/backend/components/application-facade.md "application-facade") | [Reads and item search](../systems/d2rsavemanager/containers/backend/components/reads-and-search.md "reads-and-search") | Reads it from the snapshot |
