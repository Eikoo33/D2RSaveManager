# Mockup of the first version of the overlay

This folder holds the mockup of the first version of the overlay above the game. It belongs to the study of Backlog task TASK-148.

The state of each part of the overlay:

| Part | State |
|---|---|
| the [page of the overlay](../../technical/frontend.md#page-of-the-overlay) | its views exist |
| the search, the settings view and the card | they work |
| the tabs | Search, Mules and Lists exist ([`EF-OVL-09`](../../functional/functional-specification.md#ef-ovl-09)) |
| the [logic of the overlay](../../technical/architecture.md#d2r-overlay-modules) | written, in a crate of its own |
| the windows above the game | the band, the panel and the card exist. They were tried in the game |

The overlay is a small window of its own, above Diablo II: Resurrected. The player searches an item of the saves, judges a find and prepares the storage without leaving the game.

The [first sketch of the overlay](../overlay-mockup/README.md) shows four states only. This mockup is the reference.

The [study of the overlay](../overlay-study.md) says how to build it: technology, architecture, measurements, and what is missing for each state.

## Open the mockup

Open `overlay.html` in a browser. The page is clickable and loads nothing from the network. It is drawn for a screen of 1920 × 1080.

| Address | What it opens |
|---|---|
| `overlay.html` | the overlay at rest |
| `overlay.html?start=card` | one state, named as in the tables below |
| `overlay.html?start=card&crop` | the same state, reduced to the middle of the screen (1280 × 800) |

The state `card` shows the search with the card of an item. It is the best start.

## States

### Search

| State | Screenshot | What it shows |
|---|---|---|
| `rest` | [rest](shots/rest.webp) | the folded band at the top of the screen |
| `search` | [search](shots/search.webp) | the empty field, the recent searches |
| `card` | [card](shots/card.webp) | the results of a search and the card of an item, with its copies |
| `commands` | [commands](shots/commands.webp) | the commands typed after "/". The overlay lists more commands, in another order ([`EF-OVL-07`](../../functional/functional-specification.md#ef-ovl-07)) |
| `settings` | [settings](shots/settings.webp) | the settings of the overlay, with its opacity |

### Judge a find

| State | Screenshot | What it shows |
|---|---|---|
| `missing` | [missing](shots/missing.webp) | "Do I already have it?" for an item never found |
| `reference` | [reference](shots/reference.webp) | the card of an item never found, with the ranges of its values |
| `rolls` | [rolls](shots/rolls.webp) | each variable value between its minimum and its maximum, and a score |
| `tryon` | [tryon](shots/tryon.webp) | the item compared with the one a character wears |
| `set` | [set](shots/set.webp) | the pieces of a set, with their owners |

### Craft and tidy

| State | Screenshot | What it shows |
|---|---|---|
| `runes` | [runes](shots/runes.webp) | the runes in stock and the runewords they allow |
| `cube` | [cube](shots/cube.webp) | the runes to upgrade with the Horadric Cube |
| `room` | [room](shots/room.webp) | the mules that have room for an item of a given size. The overlay has this view, in the tab Mules ([`EF-OVL-10`](../../functional/functional-specification.md#ef-ovl-10)) |
| `spare` | [spare](shots/spare.webp) | the spare copies, and the copies better than the one worn. The overlay has this view, in the tab Mules ([`EF-OVL-11`](../../functional/functional-specification.md#ef-ovl-11)). It shows the values that differ in place of the score. Each list has its own part, and the spare copies come first |
| `buffer` | [buffer](shots/buffer.webp) | the items put in the buffer, to move once the game is closed. The overlay has this view, in the tab Lists |

### Follow the progress

| State | Screenshot | What it shows |
|---|---|---|
| `character` | [character](shots/character.webp) | the resistances, the speed steps and the quests of a character |
| `collection` | [collection](shots/collection.webp) | the progress of the Collection and the missing items |
| `goals` | [goals](shots/goals.webp) | the goals of the player. The overlay leaves the goals out |
| `session` | [session](shots/session.webp) | the runs, the gains of the session and the backup |
| `favourites` | [favourites](shots/favourites.webp) | the favourite lists. The overlay has this view, without the button "Put in the buffer" |

### While fighting, band folded

| State | Screenshot | What it shows |
|---|---|---|
| `pinned` | [pinned](shots/pinned.webp) | a card that stays on the screen, on the left, with one goal on the right |
| `hud` | [hud](shots/hud.webp) | several goals on the screen. The overlay leaves them out |
| `toast` | [toast](shots/toast.webp) | the alert for a new find of the Collection |

## Limits of the overlay

- The overlay reads nothing inside the game: no memory, no content of its window, no network. It only asks Windows [which window is the one of the game](../overlay-study.md#questions-to-windows).
- It shows the data of the save files, through the backend. This data is as old as the last save of the game.
- It never moves an item while the game runs.

## What the mockup decides

| Part | Choice |
|---|---|
| Look | the art direction of the application: see [Textures](../../technical/ui-design.md#textures) |
| Transparency | every surface is transparent. The texts, the pictures of the items and the gold lines stay opaque |
| Opacity setting | one setting for every surface. The user can change it. It is 50 % by default |
| Texts | a dark shadow keeps them readable above a bright scene |

## What the mockup leaves open

| Point | Question |
|---|---|
| Life bar of an enemy | The game may show it at the top centre of the screen, under the open band. Is the setting left / centre / right enough? |
| Keyboard | Does the game get the keyboard back when the band folds? |
| Reading | Do the texts read well above a bright scene of the game? |

## What is invented

The items, the owners, the places, the counts and the time are examples. No page reads a save.

The speed steps and the cube recipes were written from memory. They must be checked against a source before they become rules.

The background is a placeholder. No page holds an image of the game screen.

## Files

| File | What it holds |
|---|---|
| `overlay.html` | the style, the markup, the example data and the behaviour of the mockup |
| `src/runtime.js` | the small script that fills the markup with the data and runs the clicks |
| `src/shots.sh` | the script of the screenshots |
| `shots/` | one screenshot per state: 1920 × 1080 for `card` and `pinned`, 1280 × 800 for the others |
| `img/` | the pictures of the items, copied from `frontend/src/assets/` |
| `img/frame.svg` | the frame of a window, drawn for this mockup |

`overlay.html` is written by hand. There is no build.

Two parts come from the [shared base](../common/README.md). The mockup loses them if this folder moves.

| Part | Folder | Licences |
|---|---|---|
| Fonts | `../common/fonts/` | [README of the shared base](../common/README.md#fonts) |
| Textures | `../common/img/` | [README of the textured mockup](../textured-mockup/README.md#textures-used) |

## Retake the screenshots

Run `src/shots.sh` from WSL. It retakes every screenshot with headless Edge. To retake only some states, give their names. For example: `src/shots.sh rest rolls`.

The script keeps its Edge profiles in `C:\Users\Public\layout-shots\`, outside the repository.
