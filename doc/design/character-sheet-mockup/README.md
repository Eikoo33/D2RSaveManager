# Mockup of the character sheet and of the shared stash sheet

This folder holds the mockup of the character sheet and of the shared stash sheet in the graphic base of mockup E. The review of the sheets produced it (Backlog task TASK-127). It is the model of their new layout (Backlog task TASK-131).

The mockup is a set of static pages. It is not part of the application, and nothing builds it with the front end.

This mockup complements the [mockup of the Characters tab](../characters-tab-mockup/README.md). Mockup E settles the header of the sheet, the floating item card and the Overview of a mule. This mockup draws the sub-tabs of the sheet.

## Files

Each page has a screenshot at 1440 × 900 and one at 1100 × 900 in `narrow/`.

| File | What it shows |
|---|---|
| `overview.html`, `overview.png` | the Overview sub-tab of a played character: the filter, the weapon set, the help line of the marks, and the grids |
| `character.html`, `character.png` | the Character sub-tab: the statistics and the sources of a value |
| `mercenary.html`, `mercenary.png` | the Mercenary sub-tab |
| `skills.html`, `skills.png` | the Skills sub-tab: the three trees side by side with the names of the skills, and the detail of a skill in a side window |
| `skills-detail.html`, `skills-detail.png` | a close-up at scale 2 of the skill trees |
| `quests.html`, `quests.png` | the Quests and Waypoints sub-tab, quests shown |
| `waypoints.html`, `waypoints.png` | the same sub-tab, waypoints shown |
| `items.html`, `items.png` | the Items sub-tab: the list of the items, the card of one item, and the foot with "Archive to…". The card is the column of the [mockup of the Items tab](../items-tab-mockup/README.md), beside the list: the description, the favourite lists of the item, and its copies. The row of the item shown has a gold highlight. The tick box of a row shows only while the pointer is on it, with the keyboard focus, or once ticked: the page draws the row of Mara's Kaleidoscope under the pointer |
| `archived.html`, `archived.png` | the Overview of an archived character: its folder is open in the left menu, a light gold badge names the folder, and the main button "Back to active characters" puts it back in play |
| `restore-sheet.html` | the sheet alone, as a dated backup holds it: the day of the backup, the mark Read only and the button Restore. The Backups mockup shows it in a window (`backups-restore-sheet.html`). It has no screenshot of its own |
| `archived-mule.html`, `archived-mule.png` | the sheet of an archived mule: the marks Mule and Archived in Retired side by side, the button Back to active characters, the three sub-tabs of a mule and its free room |
| `stash.html`, `stash.png` | the sheet of the shared stash: sub-tabs as for a character, and a filter that dims the grids |
| `src/` | the sources of the pages: the style sheet `sheet.css` for the sheets, the body `body-e.html` of mockup E, and the script `build.py` that builds the pages |
| `img/` | the images of the pages, copied from `frontend/src/assets/` and `frontend/public/`. `img/skills/` holds the skill icons and `img/quests/` the quest icons. |
| `shot.sh` | the script that takes one screenshot with headless Edge |

Open `overview.html` in a browser to see the mockup. It loads nothing from the network.

## Rebuild and screenshots

1. Run `python3 -B src/build.py`. It writes the nine pages.
2. `skills-detail.html` is not built. It is a copy of `skills.html` with a changed style. One rule moves the page. The narrow layout is turned off. After a rebuild, copy `skills.html` again and redo these changes.
3. Run `./shot.sh <page> <png> [width] [height] [scale]` from WSL to retake a screenshot. For example `./shot.sh skills.html skills.png 1440 900`.
4. The close-up is `./shot.sh skills-detail.html skills-detail.png 904 630 2`.

The script keeps the Edge profile in the Windows temporary folder, outside the repository.

## What is invented

- The whole Mercenary page is invented. No screenshot of this sub-tab exists.
- The other values are illustrative. No page reads a save.

The names of the waypoints and the arrows of the skill trees are not invented. The application already shows both, from the game data.

## Decisions

The decisions on this mockup are in the notes of Backlog task TASK-127. Backlog task TASK-131 applies them.

The mockup differs from the decisions on four points:

| Subject | The mockup | The decision |
|---|---|---|
| sub-tab shown | nothing says it | the sub-tab is not remembered from one character to the next |
| "Archive to…" | a fixed foot on the Items page | the action bar of the Overview sub-tab |
| legend of Quests and Waypoints | one legend for both views | the legend changes with the view shown |
| sheet of the shared stash | a column that chooses the shared stash | the column is removed, because a game mode has one shared stash |

## What the application does differently

The application follows the mockup, except on these points of the character sheet:

| Subject | The mockup | The application |
|---|---|---|
| help sentences | the one of the Character page explains the colours | the legend of the tab explains them. The sentence only says what a click does |
| scroll of the Items page at 1100 px | the whole sheet | the list and the card, each apart |
| place of the weapon set | three places | always at the right end of the bar under the tabs |
| marks explained on the Overview | two | the four marks of a tile |
| rows of the Items page | the tick box, the name, the place | also the status icons with their words in a wide window, the buffer button and the star |
| line between the rows of the Items page | `#221e19` | the ordinary border colour, `--border`, as in the general Items tab |
| auras of the mercenary | in the page, under its card | in a side window |
| waypoints counted per difficulty | a box in the side window | no box. The choice of the view gives the total |
| tabs in French at 1100 px | not drawn | on two lines |
| side window of the Skills page at 1440 px | at the right of the trees | under the trees, which are wider. It is at the right in a window of about 1580 px |
| composition of the level of a skill | in the side window | also in a bubble under the pointer |
| Quests page at 1440 px | two columns of acts, small rows | one column, rows of 40 px. The sheet scrolls |
| Character page at 1440 px | three blocks on one line | two rows, the doll at its full size |

It also differs from the mockup on these points of the sheet of the shared stash:

| Subject | The mockup | The application |
|---|---|---|
| ✕ of the sheet | in the top right corner | none. Another location leaves the sheet |
| legend of the Overview | not drawn | under the filter. It holds the marks of a tile and the help sentence |
| card of an item on the Overview | not drawn | a floating card, as on the character sheet |
| size of the cells at 1440 px | 23 px, all the grids in view | 34 px. The sheet scrolls |
| free cells | not drawn | above the grids, and in the title of each one |

The visual design of the application is in [ui-design-character-sheet.md](../../technical/ui-design-character-sheet.md).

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

The shared style layers are in [`../common/`](../common/README.md): `base.css`, `b.css`, `d.css`, `d2.css`, `e.css`, `components.css`, `screen.css` and `svgs.py`. The build script reads them there. This folder keeps only the style sheet of this mockup. `src/body-e.html` is an unchanged copy of the file of [`../characters-tab-mockup/src/`](../characters-tab-mockup/README.md). `base.css` still names `fonts/`. The build script replaces it by the shared path.
