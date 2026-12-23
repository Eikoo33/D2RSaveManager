# Mockup of the Items tab

This folder holds the mockup of the Items tab in the graphic base of mockup E. The review of the tab produced it (Backlog task TASK-106). It is the model of the new layout of the Items tab (Backlog task TASK-117).

The mockup is a set of static pages. It is not part of the application, and nothing builds it with the front end.

## Files

| File | What it shows |
|---|---|
| `items.html`, `items-1440.png` | a search with five terms, a group of copies open, and the card of one copy of a runeword on the right, at 1440 × 900. The card column has the same three blocks: the description, the favourite lists, the copies of the runeword |
| `items-set.html`, `items-set-1440.png` | the same search with a set item chosen, at 1440 × 900. The column of the card has three blocks, each in its own frame: the description, the favourite lists of the item, and the pieces of the set with the places of their copies. When the window is too low, the second and the third block give their height first and scroll. The description scrolls only after them. Each part that scrolls shows a thin gold bar |
| `items-unique.html`, `items-unique-1440.png` | the same search with a copy of a unique chosen, at 1440 × 900. The third block lists every copy of the unique on one short line, the owner then its place. The copy shown is gold and bold |
| `items-star.html`, `items-star-1440.png` | the same page with the menu of the star open on the chosen copy, at 1440 × 900: one line per favourite list, ticked when the item is in it, then the field that creates a list |
| `items-lists.html`, `items-lists-1440.png` | the card of an item that is in ten favourite lists, at 1440 × 900. The band gives the number of lists. The lists wrap under it on three lines at most, then they scroll |
| `items-1100.png` | the same page at 1100 px of width |
| `items-all.html`, `items-all-1440.png` | the tab with no search and no item chosen, with the line "Show more" at the bottom, at 1440 × 900 |
| `items-all-1100.png` | the same page at 1100 px of width |
| `detail.html`, `items-detail.png` | a close-up at scale 2 of the open group and of its two copies |
| `src/` | the sources of the pages: the style sheet `items.css` for this tab, and the script `build_items.py` that builds the pages |
| `img/` | the images of the pages, copied from `frontend/src/assets/` and `frontend/public/` |
| `shot.sh` | the script that takes one screenshot with headless Edge |

Open `items.html` in a browser to see the mockup. It loads nothing from the network.

The card column is part of the page: it has the square frames of the panels and does not move. The rounded corners are kept for the floating cards of the other tabs.

## Rebuild and screenshots

1. Run `python3 -B src/build_items.py`. It writes `items.html`, `items-all.html` and the other pages of the table. `detail.html` is a hand-written page. It shows `items.html` in a moved frame.
2. Run `./shot.sh <page> <png> <width> <height> [scale]` from WSL to retake a screenshot. For example `./shot.sh items.html items-1440.png 1440 900`.
3. The close-up is `./shot.sh detail.html items-detail.png 1150 250 2`.

The script keeps the Edge profile in the Windows temporary folder, outside the repository.

## What is invented

The rows are illustrative. The items, the owners, the counts and the properties are examples. No page reads a save.

## Difference with the application

Some pages and screenshots show "In no list" in the card of an item that is in no favourite list. The application does not. It hides the block of the favourite lists of such an item. The pages and the screenshots stay as they are.

Two other points differ:

| Element | Mockup | Application |
|---|---|---|
| a copy of an open group | its base, with the name of the item under it | the name of the item, with its base under it |
| the block All / Active / Archived | "Location" | "Saves" |

## Decisions

The decisions on this mockup are in the notes of Backlog task TASK-106. Backlog task TASK-117 applies them.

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
