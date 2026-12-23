# Mockup of the Characters tab

This folder holds mockup E of the Characters tab. It is the reference of the graphic base (Backlog task TASK-104) and of the new layout of the Characters tab (Backlog task TASK-105). The decisions behind it are in the notes of Backlog task TASK-34.

The mockup is a static page. It is not part of the application, and nothing builds it with the front end.

## Files

| File | What it shows |
|---|---|
| `e.html`, `e.png` | the tab with a mule open and the item card open on an item of the personal stash, at 1440 × 900 |
| `e-nocard.html`, `e-nocard.png` | the same screen with no item chosen |
| `e-locked.html`, `e-locked.png` | the same screen with the game mode locked in the settings: the two selectors and "Switch" leave the header. The mode shown stays written, larger, with a small padlock before it |
| `e-detail.png` | a close-up at scale 2 |
| `narrow/e-1100.png` | the tab at 1100 px of width |
| `src/` | the sources of the pages: the bodies and the script `build.py` that builds the pages. The style sheets in layers are in [`../common/`](../common/README.md) |
| `fonts/` | the fonts of the mockup, each with its licence text |
| `img/` | the images of the page, copied from `frontend/src/assets/` and `frontend/public/` |

Open `e.html` in a browser to see the mockup. It loads nothing from the network.

The card of the item chosen in a grid floats on the right of its grid. It is the column of three blocks of the [shared base](../common/README.md): the owner and the place, the description, the favourite lists, the copies. The item chosen has a gold highlight. Press the top band of the card and drag to move it: a screenshot cannot show this, open `e.html` to try it.

The tick box of a character shows only while the pointer is on its row, with the keyboard focus, or once ticked. The pages draw the row of Ilda under the pointer.

## Difference with the application

Some pages and screenshots show "In no list" in the card of an item that is in no favourite list. The application does not. It hides the block of the favourite lists of such an item. The pages and the screenshots stay as they are.

## What the mockup takes from the game

The mockup follows the spirit of the interfaces of Diablo II: Resurrected. The frames, the corner flourishes, the slabs and the gems are drawn for this project. No font of the game is copied.

One picture comes from the game: the gold button `img/gold.png`, shown before the gold of a character. Pictures and textures of the game may be used in the graphic base (Backlog task TASK-104).

One colour value comes from the game: the red `#ff4d4d`, used for the unmet requirements and for the Warlock class.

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

| Font | Use | Licence |
|---|---|---|
| Cinzel | titles | SIL Open Font License 1.1 |
| Source Sans 3 | text and numbers | SIL Open Font License 1.1 |
| Marcellus SC | titles of the earlier mockups, still declared by the style sheets | SIL Open Font License 1.1 |

Source Sans carries the reserved font name "Source". A subset or a modified version of it must take another name.

The other mockups of `doc/design/` have no fonts of their own. Their pages load the fonts of this folder. They lose their fonts when this folder moves.
