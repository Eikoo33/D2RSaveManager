# Ten parallel agents

On 2026-12-17 the user said "tu peux prendre plus d'agents que 7, on va jusqu'à 10": up to 10 agents may run in parallel, for every task (developers, runners, docs agents together). Earlier: 7 (2026-12-13), 5 for one feature (2026-12-12).

**Why:** speed.
**How to apply:** fill free slots with independent increments or docs work, each agent in its own git worktree (from the feature branch, or from main for docs), runners checking each worktree; merge back after the runner's green (docs-only work without runner). Never more than 10 agents at once. CLAUDE.md states the same rule.
