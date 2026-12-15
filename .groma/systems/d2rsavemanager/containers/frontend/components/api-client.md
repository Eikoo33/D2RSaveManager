---
type: C4 Component
title: API client
status: stable
groma:
  id: api-client
  parent: frontend
  code:
    - scanner: typescript
      file: frontend/src/api.ts
    - scanner: vue
      file: frontend/src/api.ts
  technology: TypeScript, fetch
description: TypeScript types of the API and the REST calls
---

The types of every DTO the backend serves and the functions that call each route; the views mock it in their tests.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | [backend/crates/d2r-http/src/router.rs](../../../../../../backend/crates/d2r-http/src/router.rs) | Calls the API | HTTP, JSON |
