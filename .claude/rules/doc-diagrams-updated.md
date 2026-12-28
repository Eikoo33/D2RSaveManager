# Doc diagrams updated

When a task updates a document of `doc/`, the diagrams (Mermaid) of that document are updated too whenever the change touches what they show, in the same task. User request of 2026-12-20: "il faut même mettre à jour les schémas si nécessaire".

**Why:** in TASK-93 the installer agent updated the text and tables of `doc/installation/windows-installer.md` (new Game mode page) but left the flow diagram of the setup unchanged; the user had to ask for it.

**How to apply:** when briefing a developer or agent on documentation, and when reviewing its report, `grep -n mermaid` the documents touched and check each diagram against the change; add a diagram when the new behaviour is a flow with branches. Related: `architecture-doc-sync.md`.
