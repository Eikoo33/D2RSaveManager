---
id: TASK-267
title: TypeScript 7 for the front end, once the tools of Vue support it
status: To Do
assignee: []
created_date: '2026-12-30T13:04:42Z'
labels:
  - frontend
dependencies: []
references:
  - https://github.com/vuejs/language-tools/discussions/6121
priority: low
type: chore
ordinal: 275000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The user asked on 2026-12-30 for a quick study of TypeScript 7. A trial in a throwaway copy gave this:

| Tried | Result |
|---|---|
| vue-tsc 3.4.4 with TypeScript 7.1.2 | does not start: `ERR_PACKAGE_PATH_NOT_EXPORTED`, it patches the old JavaScript compiler, which no longer exists |
| `tsc` 7.1.2 alone | reads no `.vue` file, so it cannot check the project. 3 other errors, in `skillRows.ts`, come from the types of a `.vue` file it could not read |
| `vite build` with TypeScript 7.1.2 installed | works: the build does not use TypeScript to check |
| vue-tsc 3.4.4 with TypeScript 6.0.3 | no error: taken in TASK-266 |

TypeScript 7.1 has an entry point for the files that are not TypeScript, called content mappers. According to a blog post, the version 4 of the tools of Vue is built on it, and was in alpha at the end of 2026. vue-tsgo, by another author, does the same work, but it is not the official tool.

The gain is the speed of the type check. It takes about 7 seconds today. The application delivered does not change.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The tools of Vue used are official and in a stable version that supports TypeScript 7
- [ ] #2 The type check covers the .vue files and the test files as before: an error added in each is refused
- [ ] #3 No option of strictness is lost
- [ ] #4 The duration of the type check before and after is given to the user
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
