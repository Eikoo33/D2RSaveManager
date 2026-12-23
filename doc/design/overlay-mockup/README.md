# Mockup of the overlay above the game

This folder holds the mockup of an interface shown above the game. It belongs to the study of Backlog task TASK-148.

It is a first sketch. The reference is the [mockup of the first version](../overlay-v1-mockup/README.md).

The overlay is a small window of its own, above Diablo II: Resurrected. The player searches an item of the saves and reads its card without leaving the game. The overlay asks everything to the backend of the project. It shows only data of the save files.

The mockup is a set of static pages. It is not part of the application, and nothing builds it with the front end.

## Files

Each page is a fake game screen of 1920 × 1080 with the overlay on it.

| Page | Screenshot | State |
|---|---|---|
| `overlay-rest.html` | `overlay-rest-1920.png` | At rest. A small band hangs from the top edge of the screen, in the middle. It holds a down arrow and nothing else |
| `overlay-search.html` | `overlay-search-1920.png` | After a click on the arrow. The band is wider and shows a search field with the cursor in it. The arrow points up: it folds the band |
| `overlay-results.html` | `overlay-results-1920.png` | While typing "shako". A short list of the items found shows under the field |
| `overlay-card.html` | `overlay-card-1920.png` | After a click on the first row. The card of the item shows apart from the band. The row stays marked in the list |
| `overlay-all.html` | `overlay-all-1920.png` | The four states side by side. Each cell shows the top of its page at scale 0.8 |

| Other file | What it holds |
|---|---|
| `src/overlay.css` | the style sheet of the overlay and of the fake game screen |
| `src/build.py` | the script that builds the five pages |
| `img/cap.png` | the image of the item, copied from `frontend/src/assets/bases/` |
| `shot.sh` | the script that takes one screenshot with headless Edge |

Open `overlay-all.html` in a browser to see the mockup. It loads nothing from the network.

## Nothing comes from the game

The background of each page is a placeholder. It is a dark gradient with a few blurred shapes and the words "Game (placeholder)". No page holds an image of the game screen.

The shapes are there to judge the overlay. A bright warm shape sits under the band, and a pale one under the card. They are the worst cases for the reading.

The overlay itself shows what the application already shows: the name of an item, its base, its owner, its place, its description and its copies. All of it is read from the save files by the backend.

## What the mockup decides

| Part | Choice |
|---|---|
| Place of the band | It hangs from the top edge of the screen, in the middle. Only its lower corners are rounded |
| Band at rest | 124 × 20 px. Its background is 55 % opaque. It holds the down arrow only |
| Open band | 520 px wide. It holds the search field and the up arrow |
| Background of the open parts | Dark, 86 % opaque, with a light blur of what is behind. A thin gold rim |
| Row of the list | One row per item, or per group of copies. A small image, the name in the colour of its quality, the base and the quality under it, then the owner and the place |
| Group of copies | The row gives the owners on one line and the number of copies in a round mark (×4) |
| Length of the list | Seven rows, then the line "5 more…" |
| Last line of the list | It also gives the time of the last reading of the saves. What the overlay shows may be older than the game |
| Row whose card is open | The gold highlight of the application, with its gold mark on the left |
| Card | The floating card of the shared base: rounded blocks, a gold rim. Its top band gives the owner and the place. It is the handle that moves the card, and it carries the ✕ that closes it |
| Content of the card | The description of the item as in the application, then the list of its copies: the owner, then the place. The copy shown is gold and bold |
| Card of a group | A click on a group opens the card of its first copy |
| Texts and colours | The text colours and the quality colours of the application. The texts are in English |

## What the mockup leaves open

| Point | Question |
|---|---|
| Moving the band | Can the player move the band along the top edge, or to another edge? |
| Hiding the band | Can the player hide the band, and how does it come back? |
| Keyboard shortcut | Does a shortcut open and fold the band? Typing in the field takes the keys from the game |
| Several cards | Does a second click replace the card, or open a second one? |
| Copies in the card | Does a click on a copy of the list show the card of that copy? |
| Line "5 more…" | Does it lengthen the list, or open the Items tab of the application? |
| Buffer | Can the player put an item in the buffer from the row or from the card? The mockup draws no button for it |
| Favourite lists | The card of the application has a block for the favourite lists. The mockup leaves it out |
| Size on a large screen | The pages are drawn for 1920 × 1080. Nothing says yet how the overlay grows on a larger screen |
| Blur | The blur behind the overlay depends on the technology of the window. The overlay must stay readable without it |

## What is invented

The rows are illustrative. The items, the owners, the places, the counts, the properties and the time are examples. No page reads a save.

## Rebuild and screenshots

1. Run `python3 -B src/build.py`. It writes the five pages.
2. Run `./shot.sh <page> <png>` from WSL to retake a screenshot at 1920 × 1080. For example `./shot.sh overlay-card.html overlay-card-1920.png`.

The script deletes the old screenshot first. It keeps the Edge profile in `C:\Users\Public\layout-shots\`, outside the repository.

## Fonts

The folder has no fonts of its own. The pages load the fonts of [`../characters-tab-mockup/fonts/`](../characters-tab-mockup/README.md#fonts). The README of the Characters mockup lists the fonts and their licences.

The build script writes this path into the pages. The pages lose their fonts when the folder of the Characters mockup moves.

## Style layers

The shared style layers are in [`../common/`](../common/README.md): `base.css`, `b.css`, `d.css`, `d2.css`, `e.css`, `components.css` and `svgs.py`. The build script reads them there and writes them into each page, as the other mockups do. This folder keeps only the style sheet of the overlay.

The pages do not load `screen.css`. That layer enlarges the whole page, and it would enlarge the fake game screen too.

The card is the floating column of `components.css` (`.cardcol.float`). The script `drag.js` of the shared base moves it. The style sheet of the overlay only changes its place and makes its blocks half transparent.
