# Mockup of the Characters tab

This folder holds mockup E of the Characters tab. It is the reference of the graphic base (Backlog task TASK-104) and of the new layout of the Characters tab (Backlog task TASK-105). The decisions behind it are in the notes of Backlog task TASK-34.

The mockup is a static page. It is not part of the application, and nothing builds it with the front end.

## Files

| File | What it shows |
|---|---|
| `e.html`, `e.png` | the tab with a mule open and the item card open on an item of the personal stash, at 1440 × 900 |
| `e-nocard.html`, `e-nocard.png` | the same screen with no item chosen |
| `e-detail.png` | a close-up at scale 2 |
| `narrow/e-1100.png` | the tab at 1100 px of width |
| `src/` | the sources of the pages: the style sheets in layers, the bodies, and the script `build.py` that builds the pages |
| `fonts/` | the fonts of the mockup, each with its licence text |
| `img/` | the images of the page, copied from `frontend/src/assets/` and `frontend/public/` |

Open `e.html` in a browser to see the mockup. It loads nothing from the network.

## What the mockup takes from the game

The mockup follows the spirit of the interfaces of Diablo II: Resurrected. Every drawing is original: the frames, the corner flourishes, the slabs and the gems are drawn for this project. No texture, frame nor font of the game is copied.

One colour value comes from the game: the red `#ff4d4d`, used for the unmet requirements and for the Warlock class.

## Fonts

| Font | Use | Licence |
|---|---|---|
| Cinzel | titles | SIL Open Font License 1.1 |
| Source Sans 3 | text and numbers | SIL Open Font License 1.1 |
| Marcellus SC | titles of the earlier mockups, still declared by the style sheets | SIL Open Font License 1.1 |

Source Sans carries the reserved font name "Source". A subset or a modified version of it must take another name.

The other mockups of `doc/design/` have no fonts of their own. Their pages load the fonts of this folder. They lose their fonts when this folder moves.
