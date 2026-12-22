# Mockup of the Backups tab

This folder holds the mockup of the Backups tab in the graphic base of mockup E. The review of the tab produced it (Backlog task TASK-109). It is the model of the new layout of the Backups tab (Backlog task TASK-121).

The mockup is a static page. It is not part of the application, and nothing builds it with the front end.

## Files

| File | What it shows |
|---|---|
| `backups.html`, `backups-1440.png` | the tab at 1440 × 900: the state of the last backup, the Restore window, the History window with one failed run, and the Settings window on the right |
| `backups-restore.html`, `backups-restore-1440.png` | a dated backup is open in the Restore window: the way back to the backups, the day, then its characters, one group per folder |
| `backups-restore-sheet.html`, `backups-restore-sheet-1440.png` | a character of the backup is open: its read-only sheet in a window over the tab, at the size of the sheet, with the day of the backup, the mark Read only and the button Restore. The sheet is the page `restore-sheet.html` of the character sheet mockup, shown in a frame |
| `backups-1440x1080.png` | the same page at 1440 × 1080 |
| `backups-1100.png` | the same page at 1100 × 800 |
| `backups-detail.png` | a close-up at scale 2 of the top of the page |
| `src/` | the sources of the page: the style sheet `t109.css` for this tab, the body `body-backups.html`, the script `build_t109.py` that builds the page, and the script `shot.sh` that takes one screenshot |
| `img/` | the image of the page, copied from `frontend/public/` |

Open `backups.html` in a browser to see the mockup. It loads nothing from the network.

## Rebuild and screenshots

1. Run `python3 -B src/build_t109.py`. It writes `backups.html`.
2. Run `src/shot.sh <png> <width> <height> [scale] [page]` from WSL to retake a screenshot. For example `src/shot.sh backups-1440.png 1440 900`.
3. The close-up is `src/shot.sh backups-detail.png 1440 640 2`.

The script keeps the Edge profile in the Windows temporary folder, outside the repository.

## What is invented

The rows are illustrative. The runs of the history, the dated backups, the paths and the failure are examples. No page reads a backup.

## Decisions

The decisions on this mockup are in the notes of Backlog task TASK-109. Backlog task TASK-121 applies them.

The mockup differs from the decisions on one point. It removes the introduction of the tab. The user keeps the introduction, folded.

The Git block stays whole, as the mockup draws it.

## Wide screens

The style layer `src/screen.css` makes each page grow with the window. It enlarges the whole page by one factor, step by step.

| Width of the window | Factor |
|---|---|
| under 1800 px | 1 |
| from 1800 px | 1.15 |
| from 2200 px | 1.3 |
| from 2500 px | 1.45 |
| from 3000 px | 1.7 |
| from 3600 px | 2 |

A step also needs a window high enough, from 1000 px for the first one to 2000 px for the last one. The folder `wide/` holds a screenshot of each page at 1920 × 1080, 2560 × 1440 and 3840 × 2160, named `<page>-<width>.png`.

The mockup of the Transfer tab has its own rules instead: see [its README](../transfer-tab-mockup/README.md#layout).

## Fonts

The folder has no fonts of its own. The pages load the fonts of [`../characters-tab-mockup/fonts/`](../characters-tab-mockup/README.md#fonts). The README of the Characters mockup lists the fonts and their licences.

The build script writes this path into the pages. The pages lose their fonts when the folder of the Characters mockup moves.

## Style layers

The shared style layers are in [`../common/`](../common/README.md): `base.css`, `b.css`, `d.css`, `d2.css`, `e.css`, `components.css`, `screen.css` and `svgs.py`. The build script reads them there. This folder keeps only the style sheet of this mockup. `base.css` still names `fonts/`. The build script replaces it by the shared path.
