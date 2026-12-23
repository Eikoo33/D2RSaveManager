# Mockup of the Scans tab

This folder holds the mockup of the Scans tab in the graphic base of mockup E. The review of the tab produced it (Backlog task TASK-110). It is the model of the new layout of the Scans tab (Backlog task TASK-122).

The mockup is a set of static pages. It is not part of the application, and nothing builds it with the front end.

## Files

| File | What it shows |
|---|---|
| `scans.html`, `scans.png` | the tab at 1440 × 900: the state of the last scan with the "Scan now" button, the history with its headers, a scan with an unreadable file opened on its detail, and the Settings window |
| `scans-detail.html`, `scans-detail.png` | a close-up at scale 2 of the state and of the top of the history |
| `narrow/scans-1100.png` | the tab at 1100 px of width |
| `src/` | the sources of the page: the style sheet `scans.css` for this tab, the body `body-scans.html`, and the script `build.py` that builds the page |
| `img/` | the image of the page, copied from `frontend/public/` |
| `shot.sh` | the script that takes one screenshot with headless Edge |

Open `scans.html` in a browser to see the mockup. It loads nothing from the network.

## Rebuild and screenshots

1. Run `python3 -B src/build.py`. It writes `scans.html`.
2. `scans-detail.html` is not built. It is a copy of `scans.html` with one more style rule. This rule enlarges and moves the page. After a change, copy `scans.html` again and add this rule.
3. Run `./shot.sh <page> <png> [width] [height] [scale]` from WSL to retake a screenshot. For example `./shot.sh scans.html scans.png 1440 900`.
4. The close-up is `./shot.sh scans-detail.html scans-detail.png 2248 926`.

The script keeps the Edge profile in the Windows temporary folder, outside the repository.

## What is invented

The rows are illustrative. The scans, their counts, their durations and the unreadable file are examples. No page reads a save.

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

The style layer `src/screen.css` makes each page grow with the window. It enlarges the whole page by one factor, step by step.

| Width of the window | Factor |
|---|---|
| under 1800 px | 1 |
| from 1800 px | 1.15 |
| from 2200 px | 1.3 |
| from 2500 px | 1.45 |

A step also needs a window high enough, from 900 px for the first one to 1250 px for the last one. The folder `wide/` holds a screenshot of each page at 1920 × 1080, 2560 × 1440 and 3840 × 2160, named `<page>-<width>.png`.

The mockup of the Transfer tab has its own rules instead: see [its README](../transfer-tab-mockup/README.md#layout).

## Fonts

The folder has no fonts of its own. The pages load the fonts of [`../characters-tab-mockup/fonts/`](../characters-tab-mockup/README.md#fonts). The README of the Characters mockup lists the fonts and their licences.

The build script writes this path into the pages. The pages lose their fonts when the folder of the Characters mockup moves.

## Style layers

The shared style layers are in [`../common/`](../common/README.md): `base.css`, `b.css`, `d.css`, `d2.css`, `e.css`, `components.css`, `screen.css` and `svgs.py`. The build script reads them there. This folder keeps only the style sheet of this mockup. `base.css` still names `fonts/`. The build script replaces it by the shared path.
