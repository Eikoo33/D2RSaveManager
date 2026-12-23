# Mockup of the About window and of the new version notice

This folder holds the mockup of the About window and of the new version notice in the graphic base of mockup E. The review of these screens produced it (Backlog task TASK-125). It is the model of their new layout (Backlog task TASK-128).

The mockup is a set of static pages. It is not part of the application, and nothing builds it with the front end.

## Files

| File | What it shows |
|---|---|
| `about-update.html`, `about-update-1440.png` | the About window when a new version exists, with the notice under the header, at 1440 × 900 |
| `about-uptodate.html`, `about-uptodate-1440.png` | the About window when the version is the latest |
| `about-unchecked.html`, `about-unchecked-1440.png` | the About window when the latest version could not be checked |
| `about-detail.html`, `about-detail.png` | a close-up at scale 2 of the About window alone |
| `banner.html`, `banner-1440.png` | the new version notice under the header, with no window open |
| `banner-ignored.html`, `banner-ignored-1440.png` | the header once the notice is ignored: only the dot on the About button stays |
| `header-detail.html`, `header-detail.png` | a close-up at scale 2 of the header buttons: today, in the graphic base, proposal A and proposal B |
| `narrow/about-update-1100.png`, `narrow/banner-1100.png` | two pages at 1100 px of width |
| `src/` | the sources of the pages: the style sheet `about.css` for these screens, and the script `build.py` that builds the pages |
| `img/` | the images of the pages, copied from `frontend/src/assets/` and `frontend/public/`. `new-version.png` is the screenshot of the user guide. |
| `shot.sh` | the script that takes one screenshot with headless Edge |

Open `about-update.html` in a browser to see the mockup. It loads nothing from the network.

## Rebuild and screenshots

1. Run `python3 -B src/build.py`. It writes the seven pages.
2. Run `./shot.sh <page> <png> [width] [height] [scale]` from WSL to retake a screenshot. For example `./shot.sh about-update.html about-update-1440.png 1440 900`.
3. The close-ups are `./shot.sh about-detail.html about-detail.png 580 600 2` and `./shot.sh header-detail.html header-detail.png 720 660 2`.
4. The narrow screenshots are 1100 × 800.

The script keeps the Edge profile in the Windows temporary folder, outside the repository.

## What is invented

The versions 1.6 and 1.7 are illustrative. The links of the window lead nowhere.

The application behind the window is the Characters tab of mockup E.

## Decisions

The decisions on this mockup are in the notes of Backlog task TASK-125. Backlog task TASK-128 applies them.

`header-detail` shows two proposals for the header buttons. The user kept the four buttons, each with a word under it. The single "Help" button with a menu is not kept.

## Differences in the application

The application follows this mockup, except on these points:

- The buttons have the stone plate of the application. The mockup is older than the textures.
- The header buttons are 52 px wide, not 58 px. So the French header stays on one line at 1440 px. In a window of 1270 px or less, they are 44 px wide.
- The header hides the name of the application at 1900 px or less. The mockup shows this name at 1440 px, but its header buttons have no words.
- The French label of the guide already says that it is in English. So its French hint only says « télécharge le guide ».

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
