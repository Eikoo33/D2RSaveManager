# Mockup of the Transfer tab

This folder holds the mockup of the Transfer tab in the graphic base of mockup E. The review of the tab produced it (Backlog task TASK-108). It is the model of the new layout of the Transfer tab (Backlog task TASK-119).

The mockup is a set of static pages. It is not part of the application, and nothing builds it with the front end.

## Files

| File | What it shows |
|---|---|
| `t108.html`, `t108.png` | the tab with one item picked and a refused drop: the reason is shown at the top of the target panel, at 1440 × 900 |
| `t108-card.html`, `t108-card.png` | the card of a hovered favourite, the open list of the owners, and the message of the last move with its "Undo" button, at 1440 × 900 |
| `t108-detail.png` | a close-up at scale 2 of the target panel of `t108.html` |
| `narrow/t108-1100.png`, `narrow/t108-card-1100.png` | the two pages at 1100 px of width |
| `src/` | the sources of the pages: the style sheets in layers, `t108.css` for this tab, the script `build.py` that builds the pages, and the script `crop.py` that cuts a rectangle out of a PNG |
| `img/` | the images of the pages, copied from `frontend/src/assets/` and `frontend/public/` |
| `shot.sh` | the script that takes one screenshot with headless Edge |

Open `t108.html` in a browser to see the mockup. It loads nothing from the network.

## Rebuild and screenshots

1. Run `python3 -B src/build.py`. It writes `t108.html` and `t108-card.html`. It also copies the item images it uses into `img/` again. It takes them from `frontend/src/assets/` of the repository.
2. Run `./shot.sh <page> <png> <width> <height> [scale]` from WSL to retake a screenshot. For example `./shot.sh t108.html t108.png 1440 900`.
3. The close-up is a screenshot of `t108.html` at scale 2. Cut it with `python3 -B src/crop.py <in.png> <out.png> <x0> <y0> <x1> <y1>`. The rectangle used was not recorded.

The script keeps the Edge profile in the Windows temporary folder, outside the repository.

## What is invented

The characters and the layout of their grids follow the screenshot `transfer.png` of the user guide where it shows them. The rest is illustrative. The buffer, the favourites, the refused drop and the message of the last move are examples. No page reads a save.

## Decisions

The decisions on this mockup are in the notes of Backlog task TASK-108. Backlog task TASK-119 applies them.

## Fonts

The folder has no fonts of its own. The pages load the fonts of [`../characters-tab-mockup/fonts/`](../characters-tab-mockup/README.md#fonts). The README of the Characters mockup lists the fonts and their licences.

The build script writes this path into the pages. The pages lose their fonts when the folder of the Characters mockup moves.

## Style layers

`src/base.css`, `b.css`, `d.css`, `d2.css`, `e.css` and `svgs.py` are unchanged copies of the files of [`../characters-tab-mockup/src/`](../characters-tab-mockup/README.md). They stay here so that the mockup builds alone. `base.css` still names `fonts/`. The build script replaces it by the shared path.
