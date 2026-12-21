---
id: TASK-103
title: 'Study: break the dependency cycle between the modules of d2r-app'
status: In Progress
assignee: []
created_date: '2026-12-21T07:23:34Z'
updated_date: '2026-12-21T17:18:31Z'
labels:
  - backend
  - docs
milestone: m-11
dependencies:
  - TASK-102
type: spike
ordinal: 111000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: a reading of the `crate::…` references of `backend/crates/d2r-app/src` on main (2026-12-21, tests left out, top-level modules) shows that the twelve domain modules form one single cycle: `archive`, `backup`, `collection`, `data`, `error_messages`, `export`, `favourites`, `history`, `item_move`, `models`, `scan`, `settings`. They hold about 15,000 of the 16,400 lines of code of the crate. Only small utility modules are outside (`time`, `save_store`, `page_size`, `saves_write_lock`, `error_chain`, `folder_opener`, `logs`), with `facade` and `inbound` above everything.

Consequences: no domain can leave the crate (Rust forbids cycles between crates), and a change in one domain may reach all the others.

Where the cycle seems to come from (to confirm):

| Link | Measure (files that cite) |
|---|---|
| `scan` cites what should depend on it | `scan` → `models` 8, `item_move` 5, `settings` 3, `history` 2, `backup` 1; twelve modules cite `scan` |
| `scan` and `item_move` cite each other | 5 one way, 4 the other |
| `models` (the API DTOs) mixes the domains | cites `scan`, `item_move`, `favourites`, `settings`, `error_messages`; cited by eleven modules |
| `error_messages` knows every domain and is cited back | by `item_move` and `models` |
| `backup` and `collection` cite each other | 2 and 1; TASK-86 adds to it |

Limits of that reading: it is textual, it does not say whether a link carries a simple type or logic, and no build time was measured.

Request of the user (2026-12-21): a study to break this cycle, once the facade is split (TASK-102). It is a study: its result is a proposal and follow-up tasks, not code.

Open questions, to ask the user when the task is launched:

1. Which milestone?
2. Is the goal only modules with clean borders inside `d2r-app`, or also the way to separate crates later?
3. Should a check keep the cycle from coming back (a test or a gate of `xtask verify` on the dependencies between modules)?
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The open questions of the description are answered by the user and recorded in the notes
- [ ] #2 The dependency graph between the modules of d2r-app is measured again after TASK-102 and after TASK-86, with for each link of the cycle what it carries (type, function, trait) and the items that cite it
- [ ] #3 For each link to cut, the study names the way (shared type moved to a neutral module, port, DTO moved to its domain, dependency reversed), its cost and its risk
- [ ] #4 The study gives the target graph, without cycle, and the order of the refactorings in small independent tasks
- [ ] #5 The study says, with the build and mutation times measured, whether separate crates would bring something or not
- [ ] #6 The user has chosen what is kept, and each refactoring kept is created as a Backlog task
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 The study is written in the task (tables) and shown to the user
- [ ] #2 Each refactoring kept by the user is a Backlog task of its own, with its acceptance criteria
- [ ] #3 No code changed by this task
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The goal is a code that is easy to maintain: modules with clear borders, a change that stays in its domain, files a person can read. Separate crates are not a goal in themselves | user |

| 2026-12-21 | Consequence for open question 2: the study aims at clean borders inside d2r-app first; separate crates are only looked at if they make the code easier to maintain | orchestrator |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | Goal: clean borders between the modules inside d2r-app; the study says for each cut whether it opens the way to a separate crate later. No crate is created by the follow-up tasks | user |
| 2026-12-21 | A check that keeps the cycle from coming back: the study compares the forms (test, gate of xtask verify) and their cost; the user decides on its proposal | user |
| 2026-12-21 | Milestone of the follow-up tasks: decided after the study, on its estimates | user |
<!-- SECTION:NOTES:END -->
