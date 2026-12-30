# Mockup of the Backups tab

Only this text is kept here. The pages and the pictures of the mockup are in the Git history, at the tag `1.10`. This command brings them back:

```bash
git restore --source=1.10 -- doc/design/backups-tab-mockup ':!doc/design/backups-tab-mockup/README.md'
```

The pages also need two other folders. Bring them back the same way: `characters-tab-mockup` for the fonts, and `character-sheet-mockup` for the sheet of a character.

This is the mockup of the Backups tab in the graphic base of mockup E. The review of the tab produced it (Backlog task TASK-109). It is the model of the new layout of the Backups tab (Backlog task TASK-121).

## What it shows

- **The tab**: the state of the last backup, the Restore window, the History window with one failed run, and the Settings window on the right.
- **A dated backup open in the Restore window**: the way back to the backups, the day, then its characters, one group per folder.
- **A character of the backup open**: its read-only sheet in a window over the tab, at the size of the sheet. The sheet has the day of the backup, the mark Read only and the button Restore.

## What is invented

The rows are illustrative. The runs of the history, the dated backups, the paths and the failure are examples. They do not come from a real backup.

## Decisions

The decisions on this mockup are in the notes of Backlog task TASK-109. Backlog task TASK-121 applies them.

The mockup differs from the decisions on one point. It removes the introduction of the tab. The user keeps the introduction, folded.

The Git block stays whole, as the mockup draws it.

## Wide screens

The page grows with the window, by the steps of the [shared base](../common/README.md#wide-screens).
