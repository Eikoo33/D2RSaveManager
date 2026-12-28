# Architecture doc sync

The user insists that `doc/technical/architecture.md` stays up to date (2026-12-10: "oublie pas de mettre la doc d'architecture à jour"). Modules such as `quit`, `http_client`, `temp_dir`, `fakes` had been added without appearing in its tree.

**Why:** the tree drifted silently; the user reads this doc to understand the backend.

**How to apply:** at each increment integration, diff the module list (`find backend/crates/*/src -name '*.rs'`) against the tree of architecture.md, and keep the diagram and the crate table (dependencies from the Cargo.toml files) consistent. List it among the modified documents.
