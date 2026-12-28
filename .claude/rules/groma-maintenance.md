# Groma maintenance

On 2026-12-16 the user asked me to take Groma into account from now on: run `groma scan`, `groma lint` and curation regularly, keep `.groma/` up to date and listen to what Groma reports.

The user also asked, in the same message, for no initiative on my side. I report every result back to them, and every choice goes to them as a question.

**Why:** they want the architecture map to follow the code, and they want to decide every choice themselves. This is stricter than before: a refactor that Groma suggests is never started without their answer.

**How to apply:**
- Run `groma agent-instructions` and the guide for the job before scanning or curating.
- `.groma/` changes only through the `groma` CLI, and is committed alone as `docs: …` with `git add -A -- .groma` (see `user-files-in-working-tree.md`).
- After each scan, lint or curation, tell the user what changed and what Groma reported.
- Every Groma question, without exception, is asked with the question dialog (AskUserQuestion), never as a sentence at the end of a reply: the user repeated it on 2026-12-18 after I asked in text whether to describe a new component (`page-size`) and they did not understand the question. The dialog states what Groma did, in plain words, and what each option changes on the map.
- Every finding to act on (a duplicate, a component to create, move or describe) goes to the user as a choice in the question dialog (`questions-through-the-ui.md`), never acted on by default.
- Cadence chosen by the user (2026-12-16): `groma scan` then `groma lint` after each increment merged into a feature branch (runner green), with a short report each time; curation proposed at the end of each feature, as a list of new or moved elements with my proposal for each, the user choosing before the map is touched.
- `.groma/` changes are committed in a separate `docs:` commit holding only `.groma/`, on the current branch (user's answer, 2026-12-16).
- Related: `dead-code-approval.md`.
