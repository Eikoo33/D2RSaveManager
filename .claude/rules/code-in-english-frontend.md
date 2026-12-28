# Code in English, front end too

On 2026-12-22 the user said that every text of the code must be in English, comments included ("et tous les textes du code doivent être en anglais", "dont les commentaires"). This ended the exception that kept `frontend/` in French.

**Why:** the user wants one language for the code; I had just briefed a developer to write French comments in `style.css`.

**How to apply:** brief every developer to write comments, test names and identifiers in English, in `frontend/` too. For the existing French, the user chose "translate along the tasks": each task translates the comments and test names of the files it touches, and updates the test names cited in `doc/`. Interface texts (`locales/fr.ts`) stay French. Recorded in CLAUDE.md and `.claude/agents/frontend-developer.md`.
