# Task questions at start

When the user adds a new Backlog task ("nouvelle tâche"), write the open points and my proposals in the task (description, plus an acceptance criterion saying they are asked before development), and do not ask them at creation. Ask them through the question dialog when the task is launched.

**Why:** on 2026-12-19, after the creation of TASK-91 (favourite lists folder), I listed the open points and asked for confirmation; the user answered "tu me poseras les questions quand on lancera la tâche, retiens-les".

**How to apply:** at creation, report the task and say its questions are kept in it; at launch, read the task and ask every recorded point with `questions-through-the-ui.md` before delegating any code. My interpretation: this covers tasks the user adds for later, not a task they ask to start at once. See also `new-task-on-main-backlog.md`, `backlog-ac-dod.md`.
