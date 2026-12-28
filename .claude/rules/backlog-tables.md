# Backlog tables

In every Backlog task in progress, write the increments and the decisions as detailed tables, never as plain lines:
- Implementation Plan: an increments table (wave, #, agent, content, commits work / merge, runner result, state); add a table for any key format (e.g. id forms);
- Implementation Notes: a decisions table (date, decision, by: user / orchestrator / developer accepted), plus tables of changed behaviour and of checks when useful.

**Why:** the user asked on 2026-12-17 for "plus de détail comme tu le faisais avant et sous forme de tableau", then "il faut toujours que cela soit fait comme ça". TASK-14 and TASK-49 are the models.

**How to apply:** update the tables after each validated increment (commits and runner result filled in). See `backlog-ac-dod.md`.
