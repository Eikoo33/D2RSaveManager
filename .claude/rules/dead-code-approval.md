# Dead code approval

Before removing any dead code, show the user the list of candidates (file, item, evidence it is dead, what goes with it) and ask which ones to remove; agents only report, they do not remove.

**Why:** user request on 2026-12-12 during a dead-code pass on main ("avant tout suppression de code mort tu montre et tu demande").

**How to apply:** dead-code passes produce a numbered candidate list (B1…, F1…); ask through the question dialog (`questions-through-the-ui.md`), then delegate only the approved removals.
