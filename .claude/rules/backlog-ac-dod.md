# Backlog AC and DoD

Every Backlog task created from 2026-12-16 gets its acceptance criteria (`--ac`, one testable line each) and the Definition of Done: the project defaults (`definition_of_done` in `backlog/config.yml`, five items taken from CLAUDE.md) plus `--dod` items of its own when needed. Check both at the end of the task, before Done.

**Why:** the user asked on 2026-12-16 that tasks manage acceptance criteria and DoD from now on. They chose "new tasks only", so the open tasks TASK-22 to 46 are not backfilled.

**How to apply:** write the acceptance criteria when creating a task; tick the criteria and DoD items (`backlog task edit --check-ac / --check-dod`) when finishing it. See `groma-maintenance.md` for the Groma item of the DoD.
