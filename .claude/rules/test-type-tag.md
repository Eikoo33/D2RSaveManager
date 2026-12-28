# One type tag on every test

Every test, front end and backend, carries exactly one tag that says its type: `unit`, `component` (front end only), `integration`, `golden` or `measure` (backend only). User request of 2026-12-28 (TASK-228): "j'aimerai aussi que chaque test porte maintenant un tag pour son type".

**Why:** the user wants to know which types of tests run, how many there are and how long each type takes, and to run one type alone.

**How to apply:**
- choose the type test by test, not file by file: the user asked to watch the files that mix several types;
- Rust: `#[tag(unit)]` above each `#[test]` (form chosen by the user: one attribute per test);
- front end: `/** @module-tag unit */` on the first line of the file; in a file that mixes types, `{ tags: ['unit'] }` on each `describe` or test instead;
- the meaning of each type and the commands are in `doc/development/testing.md`, section "Types of the tests"; a new type is the user's decision;
- give this rule to the developers with each increment that adds tests, and check it when merging a branch that does not have the tags yet: Git can put a tag of `main` above the wrong test;
- a report on the tests gives the number and the duration of each type.
