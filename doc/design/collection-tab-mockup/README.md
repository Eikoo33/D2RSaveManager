# Mockup of the Collection tab

This folder holds the mockup of the Collection tab in the graphic base of mockup E. The review of the tab produced it (Backlog task TASK-107). It is the model of the new layout of the Collection tab (Backlog task TASK-118).

The mockup is a set of static pages. It is not part of the application, and nothing builds it with the front end.

## Files

| File | What it shows |
|---|---|
| `collection.html`, `collection.png` | the global collection with one entry shown: its card opens next to its tile, at 1440 × 900. The tile shown has a gold highlight. The row under the filters starts with the word Legend: its small squares are samples of the tiles, not boxes to tick. The card lists the copies on one short line each, the owner then its place. Press the head of the card and drag to move it: a screenshot cannot show this, open the page to try it |
| `collection-dated.html`, `collection-dated.png` | the dated collection, filtered on the entries found, at 1440 × 900 |
| `collection-docked.html`, `collection-docked.png` | a variant that was not kept: the card of the entry is docked at the top of the Statistics window |
| `collection-detail.png` | a close-up at scale 2 of the legend, of the selected tile and of its card, cut out of `collection.html` by `src/shots.sh` |
| `collection-closeup.html` | the page of the close-ups of the wide screens |
| `narrow/collection-1100.png`, `narrow/collection-dated-1100.png` | the global and the dated collection at 1100 px of width |
| `src/` | the sources of the pages: the style sheet `collection.css` for this tab, the script `build.py` that builds the pages, and the script `shots.sh` that takes the screenshots |
| `img/` | the images of the pages, copied from `frontend/src/assets/` and `frontend/public/` |

Open `collection.html` in a browser to see the mockup. It loads nothing from the network.

## Rebuild and screenshots

1. Run `python3 -B src/build.py`. It writes the four pages.
2. Run `src/shots.sh` from WSL. It retakes the six screenshots with headless Edge.

The script keeps the Edge profile in the Windows temporary folder, outside the repository.

## What is invented

The content is illustrative. The counts, the dates, the finds and the progress curve are examples. No page reads a save.

## Difference with the application

| Element | Mockup | Application |
|---|---|---|
| the card of an entry | a head without a pin | a pin and a ✕ in the corner. Several pinned cards can be open |
| the copies in the card | the whole list | beyond about ten copies, the list scrolls inside the card |
| the progress | the chart and one sentence | the pace of the finds too, over a period chosen by the user |
| the last finds | five rows | as many whole rows as the window holds, 20 at most |
| the count of a group under the filter "Found" | the numbers alone | the numbers and what they count |
| the summary | one category highlighted | no category highlighted |
| the list of the collections | the collections, "Restore a backup…" and "Delete the dated collection" | also "New dated collection", and the messages about the state of the dated collection |

The pages and the screenshots stay as they are.

## Decisions

The decisions on this mockup are in the notes of Backlog task TASK-107. Backlog task TASK-118 applies them.

`collection-docked` shows a variant that was not kept. The model is `collection`.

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
