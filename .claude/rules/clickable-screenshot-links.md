# Clickable screenshot links

When I show the user a screenshot (or any file to open), give it as a clickable markdown link, `[name.png](/absolute/path/name.png)`, not as a bare path in backticks (user request, 2026-12-15).

**Why:** the user opens them from the VS Code chat; a path in backticks is not clickable.

**How to apply:** every screenshot or scratchpad file I mention gets a markdown link with its complete absolute path; workspace files keep relative links. Related: `questions-through-the-ui.md`.
