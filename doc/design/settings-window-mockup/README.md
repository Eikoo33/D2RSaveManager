# Mockup of the Settings window

This folder holds the mockup of the Settings window in the graphic base of mockup E. The review of the window produced it (Backlog task TASK-124). It is the model of the new layout of the Settings window (Backlog task TASK-130).

The mockup is a set of static pages. It is not part of the application, and nothing builds it with the front end.

## Files

| File | What it shows |
|---|---|
| `settings-general.html`, `settings-general.png` | the General tab at 1440 × 900: the settings in groups on two columns, two fields marked "changed", and the foot that names the changes not saved |
| `settings-general-detail.html`, `settings-general-detail.png` | a close-up at scale 2 of the General tab |
| `settings-log.html`, `settings-log.png` | the Log tab: the filters, the counts of errors and warnings, and the events with one error and one opened detail |
| `settings-data.html`, `settings-data.png` | the Data tab: the export, the import and the place of the files |
| `settings-data-import.html`, `settings-data-import.png` | the import window over the Data tab: the warning and the question on the dated collections at the top |
| `narrow/settings-*-1100.png` | the four pages at 1100 px of width |
| `src/` | the sources of the pages: the style sheet `t124.css` for this window, one `dlg-*.html` file per page, the script `build.py` that builds the pages, and the script `shot.sh` that takes one screenshot |
| `img/` | the images of the pages, copied from `frontend/src/assets/` and `frontend/public/` |

Open `settings-general.html` in a browser to see the mockup. It loads nothing from the network.

## Rebuild and screenshots

1. Run `python3 -B src/build.py`. It writes the four `settings-*.html` pages. `settings-general-detail.html` is a hand-written page. It shows `settings-general.html` in a moved frame.
2. Run `src/shot.sh <page> <png> [width] [height] [scale]` from WSL to retake a screenshot. For example `src/shot.sh settings-general.html settings-general.png 1440 900`.
3. The close-up is `src/shot.sh settings-general-detail.html settings-general-detail.png 1000 830 2`.

The script keeps the Edge profile in the Windows temporary folder, outside the repository.

## What is invented

The content is illustrative. The values of the settings, the events of the log, the zip file and its collections are examples. No page reads the data folder.

The application behind the window is the Characters tab of mockup E.

## Decisions

The decisions on this mockup are in the notes of Backlog task TASK-124. Backlog task TASK-130 applies them.

The mockup does not draw two things that the user asked for:

- The mockup shows no confirmation at closing.
- The mockup shows no "show more" control in the log.

The counts of the log are not buttons.

## Differences of the application

| Point | Mockup | Application |
|---|---|---|
| closing with changes not saved | not drawn | a question names the changes that will be lost |
| saves folder set when the application starts | not drawn | the field is greyed. A hint says that it cannot be changed here |
| events of the log | 200 | 200, then 200 more with each "Show more events", up to 1000. The button is under the oldest event |
| settings read again while the window is open | not drawn | a line above the buttons says that only the fields not changed were replaced. It names no field |
| thousandths of a second in the log | dimmed | in the colour of the time |
| import window | as high as the page | as high as its content, up to the page |
| frame and buttons | those of the mockup | the textures of the application |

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

The shared style layers are in [`../common/`](../common/README.md): `base.css`, `b.css`, `d.css`, `d2.css`, `e.css`, `components.css`, `screen.css` and `svgs.py`. The build script reads them there. This folder keeps only the style sheet of this mockup. `src/body-e-nocard.html` is an unchanged copy of the file of [`../characters-tab-mockup/src/`](../characters-tab-mockup/README.md). `base.css` still names `fonts/`. The build script replaces it by the shared path.
