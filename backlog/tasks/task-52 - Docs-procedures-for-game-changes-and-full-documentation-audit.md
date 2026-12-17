---
id: TASK-52
title: 'Docs: procedures for game changes and full documentation audit'
status: In Progress
assignee: []
created_date: '2026-12-17T17:50:03Z'
updated_date: '2026-12-17T18:00:07Z'
labels:
  - docs
milestone: m-4
dependencies: []
type: docs
ordinal: 60000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Goal: a human can apply any change of the game (new item type, quality or field, location, class or skills, save format, language, patch data) by following a manual procedure in doc/procedures/, with its impact on each layer (backend internal, front/back contract, front internal), the behaviour today with unknown values, the steps with the tests to write first and a checklist. Then a full pass over the documentation (inconsistencies, omissions, outdated statements), the code being the reference.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 doc/procedures/ holds game-data-update.md and the six procedures new-item-type, new-item-quality-or-field, new-item-location, new-class-or-skills, new-save-format, new-language, each indexed in llm.md
- [ ] #2 Each procedure gives the impact by layer, the behaviour today with an unknown value (file:line), numbered steps naming files, functions and tests to write first, contract and golden files, checks, documents to update, pitfalls and a checklist
- [ ] #3 CLAUDE.md requires keeping the procedures up to date with the code
- [ ] #4 Every document of doc/ (except doc/archive/), README.md, CLAUDE.md and llm.md was audited against the code; clear errors are fixed and links resolve
- [ ] #5 Every decision raised by the audit was answered by the user and applied, or moved to its own Backlog task
- [ ] #6 Both openapi.yaml copies are identical and the runners are green if the contract changed
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | P1 | general-purpose | `game-data-update.md`: impact by layer, where each table is read, general procedure, cases 1 and 2, description functions, item images, checklist | 21bccfa / 5268d79 | n/a (docs only) | Done |
| 1 | P2 | general-purpose | `new-item-type.md` | 767de24 / 1ff91c6 | n/a | Done |
| 1 | P3 | general-purpose | `new-item-quality-or-field.md` | 06b8641 / e465a2c | n/a | Done |
| 1 | P4 | general-purpose | `new-item-location.md` | c336b01 / 35c546f | n/a | Done |
| 1 | P5 | general-purpose | `new-class-or-skills.md` | 1e2d798 / 217b55f | n/a | Done |
| 1 | P6 | general-purpose | `new-save-format.md` | 578cf57 / e583ae7 | n/a | Done |
| 1 | P7 | general-purpose | `new-language.md` | 4379a78 / 7bdfbab | n/a | Done |
| 1 | P8 | orchestrator | Maintenance rule of the procedures in CLAUDE.md; index of the six new procedures in llm.md | 791eafc, 630b98e | n/a | Done |
| 2 | A1 | general-purpose | Audit functional: user-guide.md, functional-specification.md, business-rules.md | 31b9c9b / 7e584fa | n/a (docs only); user guide PDF regenerated (de178fa) | Done |
| 2 | A2 | general-purpose | Audit contract and data: api.md, both openapi.yaml, data-model.md, storage.md, configuration.md | a5d28f9 / 71ed32e | rust-test-runner: 2410 passed, 0 failed, 1 ignored; openapi copies identical | Done |
| 2 | A3 | general-purpose | Audit architecture and front: architecture.md, frontend.md, ui-design.md | 58b0749 / b4651a6 | n/a (docs only) | Done |
| 2 | A4 | general-purpose | Audit dev and installation: development.md, testing.md, release.md, windows-installer.md, versions, golden README | a38ef21 / e67c3c3 | n/a (docs only) | Done |
| 2 | A5 | general-purpose | Audit entry points and procedures: README.md, CLAUDE.md, llm.md, the seven procedures | c767994 / 7737f4e | n/a (docs only) | Done |
| 3 | Q | orchestrator | User decisions on the questions raised by the audit: CLAUDE.md release steps renumbered like release.md (d6c3ed0); follow-up tasks TASK-56 to TASK-59 | d6c3ed0, backlog | n/a | Done |
| 3 | B | orchestrator | Latent front-end bugs found by the audit moved to their own tasks: TASK-53, TASK-54, TASK-55 (milestone 1.5) | backlog | n/a | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | Write one manual procedure per kind of game change, detailed enough for a human to apply it (impact by layer: backend internal, front/back, front internal) | user |
| 2026-12-17 | Fixed file names: game-data-update.md (overview) plus new-item-type, new-item-quality-or-field, new-item-location, new-class-or-skills, new-save-format, new-language | orchestrator |
| 2026-12-17 | CLAUDE.md rule: the procedures are kept up to date with the code in the same task as any rename or flow change they describe | user |
| 2026-12-17 | Full audit of the documentation (inconsistencies, omissions), split in five areas, one agent each, code as the reference; decisions go to the user | user |
| 2026-12-17 | Up to 10 agents in parallel | user |
| 2026-12-17 | One Backlog task for the procedures and the audit, milestone 1.5 | user |
| 2026-12-17 | No audit log inside a procedure: the gaps section of new-item-type.md removed, useful facts kept as plain statements in the steps | user |
| 2026-12-17 | The three latent front-end bugs become tasks TASK-53, TASK-54, TASK-55 in milestone 1.5 | user |
| 2026-12-17 | Release steps of CLAUDE.md numbered like release.md: the finished-tasks rule joins step 1, step 6 = workflow failure | user |
| 2026-12-17 | Favourite lists box hidden on the read-only backup sheet: TASK-56 (1.5) | user |
| 2026-12-17 | Golden files for Ilda added: TASK-57 (1.5); outdated code comments fixed: TASK-58 (1.5) | user |
| 2026-12-17 | Language contract vs server gap: instead of patching it, simplify adding a language (one list, unknown codes refused): TASK-59 (1.5) | user |
<!-- SECTION:NOTES:END -->
