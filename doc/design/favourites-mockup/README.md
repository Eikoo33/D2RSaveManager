# Mockup of the Favourites sub-tab

This folder holds the mockup of the Favourites sub-tab of the Transfer tab in the graphic base of mockup E. The review of the sub-tab produced it (Backlog task TASK-126). It is the model of its new layout (Backlog task TASK-129).

The mockup is a set of static pages. It is not part of the application, and nothing builds it with the front end.

## Files

| File | What it shows |
|---|---|
| `t126.html`, `t126.png` | the list "Magic find" open at 1440 × 900: one item not found, one duplicated identifier, the card of a hovered item, and the result of "Put in the buffer". The row of this item has a gold highlight. The card ends with the band of the favourite lists of the item. The feet of the panels have one height, and the result floats above its foot |
| `t126-star.html`, `t126-star.png` | the sub-tab opened by the star of an item: the lists of that item, a rename in progress, a search for items to add, and a removal that can be undone |
| `t126-detail.png` | a close-up at scale 2 of the open list. It shows another look than the page: its rows have straight corners, and the row of the hovered item is blue |
| `narrow/t126-1100.png`, `narrow/t126-star-1100.png` | the two pages at 1100 px of width |
| `src/` | the sources of the pages: the style sheet `t126.css` for this sub-tab, the script `build.py` that builds the pages, and the script `crop.py` that cuts a rectangle out of a PNG |
| `img/` | the images of the pages, copied from `frontend/src/assets/` and `frontend/public/` |
| `shot.sh` | the script that takes one screenshot with headless Edge |

Open `t126.html` in a browser to see the mockup. It loads nothing from the network.

## Rebuild and screenshots

1. Run `python3 -B src/build.py`. It writes `t126.html` and `t126-star.html`. It also copies the item images it uses into `img/` again. It takes them from `frontend/src/assets/` of the repository.
2. Run `./shot.sh <page> <png> <width> <height> [scale]` from WSL to retake a screenshot. For example `./shot.sh t126.html t126.png 1440 900`.
3. The close-up is a screenshot of `t126.html` at scale 2. Cut it with `python3 -B src/crop.py <in.png> <out.png> <x0> <y0> <x1> <y1>`. The rectangle used was not recorded.

The script keeps the Edge profile in the Windows temporary folder, outside the repository.

## What is invented

The rows are illustrative. The lists, their items, the owners and the messages are examples. No page reads a save.

## Decisions

The decisions on this mockup are in the notes of Backlog task TASK-126. Backlog task TASK-129 applies them.

The mockup does not draw two things that were decided:

- The confirmation for removing an item that is not found.
- The creation of a list under the filter of an item.

The application differs from the mockup on these points:

| Point | In the application |
|---|---|
| Card of an item | It has a pin beside its ✕, like the cards of the Move sub-tab |
| Name of an item not found | It keeps its colour: only the image is dimmed |
| Row of an item not found | It has the plain border of the other rows, not a dashed one |
| Corners of an item row | They have a radius of 12 px, not 9 px |
| Row of an item, in the open list | It is 72 px high at least. Its background is lighter. The tiles of the buffer have the same one |
| Image of an item, in the open list | Its frame is taller than 40 px for an item of three rows or more, up to 60 px. The frame has straight corners |
| Row of a result, in "Add items" | It has the same background as a row of the open list |
| Image of a result, in "Add items" | Its frame is 26 px wide, not 30 px. It is taller for an item of three rows or more |
| Numbers of a list | A "·" separates them |
| Result of "Put in the buffer" | It stands between the items and the foot, and covers no item |

The [functional specification](../../functional/functional-specification.md#ef-fav-02) describes the behaviour of the sub-tab. Its look is in [ui-design.md](../../technical/ui-design.md#favourites-sub-tab).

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
