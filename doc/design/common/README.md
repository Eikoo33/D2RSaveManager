# Shared base of the mockups

This folder holds what the mockups of `doc/design/` share: the style layers, the graphic components, the fonts and the textures.

Once its screen is finished, a mockup keeps only its README. Only five mockups still read this folder:

| Mockup | What it reads |
|---|---|
| [first sketch of the overlay](../overlay-mockup/README.md) | the style layers (without `screen.css`), `cards.py`, `drag.js`, `svgs.py` and the fonts |
| [first version of the overlay](../overlay-v1-mockup/README.md) | the fonts and the textures |
| [trial of an item](../try-item-mockup/README.md) | the fonts and the textures |
| [runeword workshop](../runeword-workshop-mockup/README.md) | the fonts and the textures |
| [last finds](../last-finds-mockup/README.md) | the fonts and the textures |

The other files stay with them, because the tables below describe the look that the finished mockups decided.

## Files

| File | What it holds |
|---|---|
| `base.css` | the colours, the fonts, the header, the buttons, the fields and the item tooltip |
| `b.css`, `d.css`, `d2.css`, `e.css` | the layers of mockup E, in this order: the windows with a gold line, the header, the slab main button, the layout decisions |
| `components.css` | the components shared by the tabs: see the table below |
| `screen.css` | the growth of a page with the window: see [Wide screens](#wide-screens). None of the kept pages loads it |
| `drag.js` | the script that lets the pointer move a floating card |
| `cards.py` | the function `column()` that writes the floating card of an item for the build scripts, and the text of `drag.js` |
| `svgs.py` | the drawings that a build script puts in the style sheets: corner flourishes, bosses, noise |
| `fonts/` | the fonts, each with its licence text: see [Fonts](#fonts) |
| `img/` | the seven texture tiles: see [Textures](#textures) |

A build script joins the layers in the order of the table, with the style sheet of its mockup between `components.css` and `screen.css`.

## Fonts

| Font | Use | Licence |
|---|---|---|
| Cinzel | titles | SIL Open Font License 1.1 |
| Source Sans 3 | text and numbers | SIL Open Font License 1.1 |
| Marcellus SC | titles of the earlier mockups, still declared by `base.css` | SIL Open Font License 1.1 |

Source Sans carries the reserved font name "Source". A subset or a modified version of it must take another name.

The pages of the four mockups load the fonts from this folder. They lose their fonts when this folder moves.

## Textures

The seven tiles of `img/` are `stone-page.webp`, `stone-window.webp`, `stone-button.webp`, `metal-worn.webp`, `gold-trim.webp`, `band-ornament.webp` and `cell-slot.png`. They come from the internet, under CC0 1.0. No file comes from the game. The [textured mockup](../textured-mockup/README.md#textures-used) gives the source, the author and the change made for each one.

## Wide screens

`screen.css` makes a page grow with the window. It enlarges the whole page by one factor, step by step. A step needs a window wide enough and high enough.

| Width of the window | Height of the window | Factor |
|---|---|---|
| under 1800 px | any | 1 |
| from 1800 px | from 900 px | 1.15 |
| from 2200 px | from 1100 px | 1.3 |
| from 2500 px | from 1250 px | 1.45 |

The finished mockups stop at 1.45. The file still holds two more steps, 1.7 and 2, that they do not have. The Transfer tab had its own rules: see [its layout](../transfer-tab-mockup/README.md#layout).

## Components

The last column names the mockups that show the component. The pages of the overlay mockups are in the repository. Those of the finished mockups are in the Git history. The README of each finished mockup gives the command that brings them back.

| Component | Classes | Used by |
|---|---|---|
| Top tabs of the header | `.top .tabs button`: plain small capitals without a slab. The open tab is gold with a gold line under it | every mockup |
| Gem of the open tab | `.tabs button.on::before`, `.subtabs button.on::after`: a blue stone set in gold, in the middle of the gold line of the open tab | every mockup |
| Main button | `button.primary`: a stone plate in a bevelled gold frame with cut corners, a blue gem set in gold at each end. An original drawing in CSS, no image of the game | every mockup |
| Header with the game mode locked | `.mode.locked`, `.padlock`: no selector, the mode shown larger, with a small padlock | Characters |
| Scroll bar | every part that scrolls shows a thin gold bar | every mockup |
| Row of the item shown | `.irow.sel`, `.row.on`, `.entry.hovered`: gold highlight with a gold mark on the left, 3 px wide. In the application, this mark is 2 px wide, like every gold bar of a selection | Items, character sheet, Transfer, Favourites |
| Tile of the item shown or selected | `.c-tile.shown`, `.tile.selected`, `.item.selected`: gold frame and gold background. No mockup uses a blue frame | Collection, character sheet, Characters |
| Tick box of a row | `.card > input`, `.row > input`: shown under the pointer, with the keyboard focus, or once ticked | Characters, character sheet |
| Card of an item | `.fcard`, `.cwhere`: the owner and the place, then the description | Items, character sheet |
| Column of the card | `.cardcol`, `.cblock`, `.cblock-h`: three blocks, each with a title band | Items, character sheet |
| Floating column | `.cardcol.float`: the same blocks, floating next to the item. The Transfer tab and its Favourites sub-tab show two blocks: the card and the favourite lists, without the copies | Characters (Overview of a sheet), Transfer, Favourites |
| Look of a floating card | `.cardcol:not(.docked)`: rounded blocks, a lighter gold rim, a deeper shadow, the lists as round chips. A column docked in its page (`.docked`) keeps the square frames of the panels: the rounded corners are kept for what floats | floating in Characters, Transfer, Favourites; docked in Items and in the character sheet |
| Other floating elements | `.c-card`, `.toast`, `.starmenu`: rounded corners for the card of a collection entry, the message of the last action and the menu of the star | Collection, Transfer, Favourites, Items |
| Window that opens over a page | `.pop-veil`, `.win.pop`: a dark veil over the page, then a window with the square frame and the corner ornaments of the panels, and a deep shadow. The variable `--pop-w` gives its width. The rounded corners are kept for the cards of an item | Settings, About, the windows of a question, the sheet of a backup character |
| Window of a question | `.win.pop.dlg`, `.dlg-q`, `.dlg-text`, `.dlg-foot`: the small window of a confirmation, a warning or a question with a field, built on the shared window. `.dlg button.danger` is the button of a dangerous action, with a red frame | Questions, open lists and tips |
| Open list of a selector | `.droplist`, with `.drop-open` on its field: a floating rounded list. The current choice (`.on`) is gold with a tick, the row under the pointer (`.hover`) is lit | Questions, open lists and tips |
| Tip of an icon button | `.tip`, with `.tip-open` on its button: a small rounded label under the button | Questions, open lists and tips |
| Title of a legend row | `.legend-t`: the word Legend before the samples of a legend row, so that the squares read as samples and not as boxes to tick | Collection, character sheet |
| Choice among views with their counts | `.c-field`, `.c-seg`: a label above, joined buttons, each with its count. The open one is gold, its count too `.c-seg.wide` fills the width of its column | Collection, character sheet (Quests and Waypoints, weapon set), Items (location) |
| Gold of a character | `.gold-line` (in `base.css`): the picture of the gold, then where the gold is (Character, Personal stash, Stash), then the amount. The picture is the gold button of the game, given by the user. It is not kept here | Characters, character sheet, and the pages that show a sheet behind a window |
| Gold line of a copy in a list | `.irow.child.sel`: the gold line of a selected copy sits on the line of its group, after the indent, not at the edge of the list | Items |
| Moving a floating card | `.cardcol.movable`, `.cardcol.dragging`: the top band of the card is the handle. Press it and drag. The card stops at the edges of the window. The card of a collection entry (`.c-card.movable`) moves the same way, by its head, which carries the same grip mark | Characters, Transfer, Favourites, Collection |
| Card of an item in a list | `.entry`, `.entry .thumb`, `.drop-hint`: rounded corners for the entries of the buffer, of the favourites strip and of a favourite list, and for the zone where an item is dropped | Transfer, Favourites |
| Copies of an item | `.cblock .copies`, `.cscroll`: one short line per copy, the copy shown in gold | Items, character sheet |
| Pieces of a set | `.members`, `.member`, `.m-icon`: each piece with its copies | Items |

## Variants of one mockup

These variants were not in the shared base. Their style sheets are in the Git history.

| Variant | Where | Why it differs |
|---|---|---|
| Card of a collection entry | [Collection](../collection-tab-mockup/README.md) (`.c-card`, `.c-copies`) | it shows the find (date, origin, monster), not the description of an item |
| Screen growth | [Transfer](../transfer-tab-mockup/README.md) | the size of the cells follows the window |
| Marks of the item shown and of the picked items | [Transfer](../transfer-tab-mockup/README.md) (`.marks-a`, `.marks-b`) | two variants to compare |

## Change a component

1. Change it in this folder.
2. Rebuild the sketch of the overlay: run `python3 -B src/build.py` in `overlay-mockup/`.
3. Retake the screenshots of the pages that changed.
