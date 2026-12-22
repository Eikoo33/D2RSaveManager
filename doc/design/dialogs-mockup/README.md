# Mockup of the questions, the open lists and the tips

This folder holds the mockup of the small elements that open over a page: the window of a question, the open list of a selector and the tip of an icon button. They are drawn in the graphic base of mockup E. No other mockup shows them.

The mockup is a set of static pages. It is not part of the application, and nothing builds it with the front end.

## Files

| File | What it shows |
|---|---|
| `confirm-danger.html`, `confirm-danger-1440.png` | a confirmation whose action is dangerous: the deletion of a dated backup. The button of the action has a red frame |
| `confirm.html`, `confirm-1440.png` | a confirmation whose action is the main one: the restore of a character. The button of the action is the gold button |
| `prompt.html`, `prompt-1440.png` | a question with a field: the name of a new archive folder |
| `alert.html`, `alert-1440.png` | a warning with one button: an item move refused while the game is running |
| `list-open.html`, `list-open-1440.png` | the open list of a selector: the sort of the characters |
| `tip.html`, `tip-1440.png` | the tip of an icon button: the button that reloads the saves |
| `narrow/`, `wide/` | the same pages at 1100 × 800, 1920 × 1080 and 2560 × 1440 |
| `src/build.py` | the script that builds the six pages |
| `shot.sh` | the script that takes one screenshot with headless Edge |

Open a page in a browser to see the mockup. It loads nothing from the network.

## What the mockup decides

| Element | Look |
|---|---|
| Window of a question | A small window over a dark veil. It has the square frame of the panels, like the Settings and About windows. The question is the first line, in pale gold. The explanation follows. The buttons are at the bottom right, Cancel first |
| Button of a dangerous action | A red frame and a pale red text. It has no gem |
| Open list of a selector | A floating list under its field, with rounded corners. The current choice is gold, with a tick. The row under the pointer is lit |
| Tip of an icon button | A small rounded label under the button |

The styles of these elements are in `../common/components.css`. The table of the components is in the [README of the shared base](../common/README.md).

## Rebuild and screenshots

1. Run the build script of the Characters mockup first. The pages of this folder start from its built page `e-nocard.html`.
2. Run `python3 -B src/build.py`. It writes the six pages.
3. Run `./shot.sh <page> <png> <width> <height> [scale]` from WSL to retake a screenshot. For example `./shot.sh confirm.html confirm-1440.png 1440 900`.

The script keeps the Edge profile in the Windows temporary folder, outside the repository.

The pages load their pictures and their fonts from the folder of the Characters mockup. They lose them when that folder moves.

## What is invented

The texts of the four windows are the texts of the application. The character, the day of the backup and the page behind the windows are examples.

A browser draws the open list of a selector and the tip of a button itself. A screenshot cannot show them. The mockup draws them as elements of the page, to show the look to reach.
