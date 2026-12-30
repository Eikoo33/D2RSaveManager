# Refactoring: study, work, control

Every refactoring follows three steps, whatever its size (user decision, 2026-12-31, after the trial on the crate `d2r-game-data`, TASK-259):

1. a Fable agent (`refactoring-architect`) studies the impact and defines the steps;
2. Opus agents (`rust-developer`, `frontend-developer`) do the work, checked by the runners as usual;
3. a **new** Fable agent (`refactoring-architect`) controls the result.

**Why:** the user asked for this method on 2026-12-30. In the trial, the study gave the right order: eleven increments were merged without going back. The control found no fault in the code, but wrong documents and dead code. I advised a threshold (several modules, or a boundary between crates). The user chose every refactoring.

**How to apply:**
- it covers a task of type `refactor`, and any work asked as a refactoring. The refactor step of a TDD cycle, inside an increment, is not one (my interpretation);
- the study comes before any code. Its open points go to the user through the question dialog (`questions-through-the-ui.md`). A long study is versioned in `doc/design/`, a short one is written in the Backlog task;
- the control never goes to the agent that wrote the study. It takes place at each stop point of the study, before the merge into `main`;
- the size of the study follows the size of the refactoring: a small one gets a short study;
- the numbers of a study are checked again by the developers: the trial had about ten small errors (counts of tests, public items);
- dead code found by the control goes through `dead-code-approval.md`.
