# Mockup of the Transfer tab

This folder holds the mockup of the Transfer tab in the graphic base of mockup E. The review of the tab produced it (Backlog task TASK-108). It is the model of the new layout of the Transfer tab (Backlog task TASK-119).

The mockup is a set of static pages. It is not part of the application, and nothing builds it with the front end.

## Files

| File | What it shows |
|---|---|
| `t108.html`, `t108.png` | the tab with one item picked and a refused drop: the reason is shown at the top of the target panel, at 1440 × 900 |
| `t108-card.html`, `t108-card.png` | the card of a hovered favourite and the message of the last move with its "Undo" button, at 1440 × 900. The favourite of the card has a gold highlight. The card ends with the band of the favourite lists of the item |
| `t108-detail.png` | a close-up at scale 2 of the target panel of `t108.html` |
| `t108-marks-a.html`, `t108-marks-a.png` | variant A of the marks of a grid, at 1440 × 900. The item shown has a gold frame and a gold background. A picked item has a gold line inside its tile, without the gold background. An item shown and picked has both. |
| `t108-marks-b.html`, `t108-marks-b.png` | variant B of the marks of a grid, at 1440 × 900. The item shown and a picked item have the same mark: a gold frame and a gold background. |
| `t108-marks-a-detail.png`, `t108-marks-b-detail.png` | a close-up at scale 2 of the grids of the left owner of each variant. This side shows the marks alone. |
| `t108-marks-a-detail-tick.png`, `t108-marks-b-detail-tick.png` | a close-up at scale 2 of the grids of the right owner of each variant. This side adds a tick to each picked item. |
| `narrow/t108-1100.png`, `narrow/t108-card-1100.png` | the two pages at 1100 px of width |
| `wide/t108-1920.png`, `wide/t108-2560.png`, `wide/t108-3840.png` | `t108.html` at 1920 × 1080, 2560 × 1440 and 3840 × 2160 |
| `wide/t108-card-1920.png`, `wide/t108-card-2560.png`, `wide/t108-card-3840.png` | `t108-card.html` at the same three sizes |
| `src/` | the sources of the pages: the style sheet `t108.css` for this tab, the script `build.py` that builds the pages, and the script `crop.py` that cuts a rectangle out of a PNG |
| `img/` | the images of the pages, copied from `frontend/src/assets/` and `frontend/public/` |
| `shot.sh` | the script that takes one screenshot with headless Edge |

Open `t108.html` in a browser to see the mockup. It loads nothing from the network.

## Pages of the marks

The two pages `t108-marks-a.html` and `t108-marks-b.html` compare two ways to mark the items of a grid. No variant uses a blue frame.

Each side shows the same four cases. A line above the grids names the item of each case.

| Case | Left owner | Right owner |
|---|---|---|
| Shown, not picked | Crown | Full Helm |
| Picked, not shown | Boots, Amulet, Small Charm of the inventory | Gloves, Ring, Crown of the inventory |
| Shown and picked | Chain Gloves | Breast Plate |

The left owner shows the marks alone. The right owner shows the same marks with a tick on each picked item. The other pages of this mockup mark a picked item with a gold outline and this tick.

The styles of the two variants are in `src/t108.css`, under the classes `.marks-a` and `.marks-b` of the page.

## Layout

| Place | What it holds |
|---|---|
| Left and right | One owner on each side. |
| Middle | The buffer, between the two owners. |
| Bottom | The favourites, in a strip on the whole width. |

- **Choice of an owner.** Each side has three controls above its title, as in the application: the list of the active characters, the list of the mules and one button per shared stash. The control of the owner shown is gold.
- **Favourites.** The title of the strip holds the choice of the list and the button "Put in the buffer". The entries are on one row. The row scrolls sideways when the list is long.
- **Size of the cells.** The cells follow the window, between 24 and 110 px: they are as large as the height and the width of an owner allow. The space between the grids grows with them.
- **Size of the texts.** The texts grow with the window, step by step. The factor is 1 under 1800 px of width, then 1.15, 1.3, and 1.45 from 2500 px. It applies to everything that is not a grid of cells.
- **Buffer.** Its width follows the window, between 232 and 300 px, times the factor of the texts. It has the same two bands as an owner, at the same heights: its title beside the choice of the owner, and its note beside the name of the owner. The gold lines of the three windows run level.

## Rebuild and screenshots

1. Run `python3 -B src/build.py`. It writes `t108.html`, `t108-card.html`, `t108-marks-a.html` and `t108-marks-b.html`. It also copies the item images it uses into `img/` again. It takes them from `frontend/src/assets/` of the repository.
2. Run `./shot.sh <page> <png> <width> <height> [scale]` from WSL to retake a screenshot. For example `./shot.sh t108.html t108.png 1440 900`.
3. The close-up is a screenshot of `t108.html` at scale 2 (`./shot.sh t108.html t108-detail.png 1440 900 2`). Cut it with `python3 -B src/crop.py t108-detail.png t108-detail.png 1684 262 2868 1504`.
4. The close-ups of a page of the marks are cut from a screenshot at scale 2 too. The rectangle is `550 650 1080 1490` for the left owner and `2010 650 2540 1490` for the right owner.

The script keeps the Edge profile in the Windows temporary folder, outside the repository.

## What is invented

The characters and the layout of their grids follow the screenshot `transfer.png` of the user guide where it shows them. The rest is illustrative. The buffer, the favourites, the refused drop and the message of the last move are examples. No page reads a save.

## Difference with the application

| Element | Mockup | Application |
|---|---|---|
| the size of the cells | from 24 to 110 px, by the width and the height | from 24 to 34 px, by the width only |
| the cube of a character | not drawn | under the personal stash |
| a shared stash | not drawn as an owner | a bar of tabs, one grid at a time |
| the card of an item | one card | a pin and a ✕ in the corner. Several pinned cards can be open |
| the card of a favourite | above the strip, on the left | beside its tile |
| the message of the last move | an "Undo" button | no "Undo" button |
| the picked items | a gold outline and a tick | the gold frame and background of variant B, and a tick |
| the message of a refused drop | a red background | a red frame, without a red background |

The pages and the screenshots stay as they are.

## Decisions

The decisions on this mockup are in the notes of Backlog task TASK-108. Backlog task TASK-119 applies them.

## Fonts

The folder has no fonts of its own. The pages load the fonts of [`../characters-tab-mockup/fonts/`](../characters-tab-mockup/README.md#fonts). The README of the Characters mockup lists the fonts and their licences.

The build script writes this path into the pages. The pages lose their fonts when the folder of the Characters mockup moves.

## Style layers

The shared style layers are in [`../common/`](../common/README.md): `base.css`, `b.css`, `d.css`, `d2.css`, `e.css`, `components.css`, `screen.css` and `svgs.py`. The build script reads them there. This folder keeps only the style sheet of this mockup. `base.css` still names `fonts/`. The build script replaces it by the shared path.
