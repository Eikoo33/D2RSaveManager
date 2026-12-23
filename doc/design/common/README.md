# Shared base of the mockups

This folder holds what every mockup of `doc/design/` shares: the style layers and the graphic components. Each mockup keeps only its own style sheet and its pages. A component used by more than one mockup is written here, once.

## Files

| File | What it holds |
|---|---|
| `base.css` | the colours, the fonts, the header, the buttons, the fields and the item tooltip |
| `b.css`, `d.css`, `d2.css`, `e.css` | the layers of mockup E, in this order: the windows with a gold line, the header, the slab main button, the layout decisions |
| `components.css` | the components shared by the tabs: see the table below |
| `screen.css` | the growth of a page with the window. The mockup of the Transfer tab does not load it: it has its own rules |
| `drag.js` | the script that lets the pointer move a floating card. The build scripts of the Characters, Transfer, Favourites and Collection mockups put it in their pages |
| `cards.py` | the function `column()` that writes the floating card of an item for the build scripts, and the text of `drag.js` |
| `svgs.py` | the drawings the build scripts put in the style sheets: corner flourishes, bosses, noise |

A build script joins the layers in the order of the table, with the style sheet of its mockup between `components.css` and `screen.css`.

## Components

| Component | Classes | Used by |
|---|---|---|
| Top tabs of the header | `.top .tabs button`: plain small capitals without a slab. The open tab is gold with a gold line under it | every mockup |
| Gem of the open tab | `.tabs button.on::before`, `.subtabs button.on::after`: a blue stone set in gold, in the middle of the gold line of the open tab | every mockup |
| Main button | `button.primary`: a stone plate in a bevelled gold frame with cut corners, a blue gem set in gold at each end. An original drawing in CSS, no image of the game | every mockup |
| Header with the game mode locked | `.mode.locked`, `.padlock`: no selector, the mode shown larger, with a small padlock | Characters (page `e-locked.html`) |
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
| Gold of a character | `.gold-line` (in `base.css`): the picture of the gold, then where the gold is (Character, Personal stash, Stash), then the amount. The picture `img/gold.png` is the gold button of the game, given by the user | Characters, character sheet, and the pages that show a sheet behind a window |
| Gold line of a copy in a list | `.irow.child.sel`: the gold line of a selected copy sits on the line of its group, after the indent, not at the edge of the list | Items |
| Moving a floating card | `.cardcol.movable`, `.cardcol.dragging`: the top band of the card is the handle. Press it and drag. The card stops at the edges of the window. The card of a collection entry (`.c-card.movable`) moves the same way, by its head, which carries the same grip mark | Characters, Transfer, Favourites, Collection |
| Card of an item in a list | `.entry`, `.entry .thumb`, `.drop-hint`: rounded corners for the entries of the buffer, of the favourites strip and of a favourite list, and for the zone where an item is dropped | Transfer, Favourites |
| Copies of an item | `.cblock .copies`, `.cscroll`: one short line per copy, the copy shown in gold | Items, character sheet |
| Pieces of a set | `.members`, `.member`, `.m-icon`: each piece with its copies | Items |

## Variants kept in their mockup

| Variant | Where | Why it differs |
|---|---|---|
| Card of a collection entry | `collection.css` (`.c-card`, `.c-copies`) | it shows the find (date, origin, monster), not the description of an item |
| Screen growth of the Transfer tab | `t108.css` | the size of the cells follows the window |
| Marks of the item shown and of the picked items | `t108.css` (`.marks-a`, `.marks-b`) | two variants to compare, on the pages `t108-marks-a.html` and `t108-marks-b.html` of the Transfer mockup |

## Change a component

1. Change it in this folder.
2. Rebuild every mockup: run the build script of each `*-mockup/src/` folder.
3. Retake the screenshots of the pages that changed.
