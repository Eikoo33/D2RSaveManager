# Mockup of the Scans tab

Only this text is kept here. The pages and the pictures of the mockup are in the Git history, at the tag `1.10`. This command brings them back:

```bash
git restore --source=1.10 -- doc/design/scans-tab-mockup ':!doc/design/scans-tab-mockup/README.md'
```

The pages also need the folder `characters-tab-mockup`, for their fonts. Bring it back the same way.

This is the mockup of the Scans tab in the graphic base of mockup E. The review of the tab produced it (Backlog task TASK-110). It is the model of the new layout of the Scans tab (Backlog task TASK-122).

## What it shows

- the state of the last scan, with the button "Scan now";
- the history with its headers;
- a scan with an unreadable file, open on its detail;
- the Settings window.

## What is invented

The rows are illustrative. The scans, their counts, their durations and the unreadable file are examples. They do not come from a save.

## Decisions

The decisions on this mockup are in the notes of Backlog task TASK-110. Backlog task TASK-122 applies them.

The application differs from the mockup on these points:

| Point | Mockup | Application |
|---|---|---|
| Settings window | on the left | on the right, as in the Backups tab |
| scans without change | folded into one row, "Automatic × 3" | one row each |
| filter of the history | none | a box under the title of the history hides the unchanged scans |
| time of a scan | hours and minutes | hours, minutes and seconds |
| result of a scan | "rewritten" files | "changed" and "removed" saves, "counted again" in the detail |

The delivered tab is described in [ui-design.md](../../technical/ui-design.md#page-of-the-scans-tab).

## Wide screens

The page grows with the window, by the steps of the [shared base](../common/README.md#wide-screens).
