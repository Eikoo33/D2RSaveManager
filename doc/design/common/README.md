# Shared base of the mockups

This folder holds what every mockup of `doc/design/` shares: the style layers and the graphic components. Each mockup keeps only its own style sheet and its pages. A component used by more than one mockup is written here, once.

## Files

| File | What it holds |
|---|---|
| `base.css` | the colours, the fonts, the header, the buttons, the fields and the item tooltip |
| `b.css`, `d.css`, `d2.css`, `e.css` | the layers of mockup E, in this order: the windows with a gold line, the header, the slab main button, the layout decisions |
| `components.css` | the components shared by the tabs: see the table below |
| `screen.css` | the growth of a page with the window. The mockup of the Transfer tab does not load it: it has its own rules |
| `svgs.py` | the drawings the build scripts put in the style sheets: corner flourishes, bosses, noise |

A build script joins the layers in the order of the table, with the style sheet of its mockup between `components.css` and `screen.css`.

## Components

| Component | Classes | Used by |
|---|---|---|
| Scroll bar | every part that scrolls shows a thin gold bar | every mockup |
| Row of the item shown | `.irow.sel`, `.row.on`, `.entry.hovered`: gold highlight with a gold mark on the left | Items, character sheet, Transfer, Favourites |
| Tile of the item shown | `.c-tile.shown`, `.tile.selected`: gold frame and gold background | Collection, character sheet |
| Tick box of a row | `.card > input`, `.row > input`: shown under the pointer, with the keyboard focus, or once ticked | Characters, character sheet |
| Band of the favourite lists | `.favbox`, `.favbox-title`, `.favchip`: the title on the left, one chip per list | floating cards of Transfer and Favourites |
| Card of an item | `.fcard`, `.cwhere`: the owner and the place, then the description | Items, character sheet |
| Column of the card | `.cardcol`, `.cblock`, `.cblock-h`: three blocks, each with a title band | Items, character sheet |
| Copies of an item | `.cblock .copies`, `.cscroll`: one short line per copy, the copy shown in gold | Items, character sheet |
| Pieces of a set | `.members`, `.member`, `.m-icon`: each piece with its copies | Items |

## Variants kept in their mockup

| Variant | Where | Why it differs |
|---|---|---|
| Card of a collection entry | `collection.css` (`.c-card`, `.c-copies`) | it shows the find (date, origin, monster), not the description of an item |
| Screen growth of the Transfer tab | `t108.css` | the size of the cells follows the window |

## Change a component

1. Change it in this folder.
2. Rebuild every mockup: run the build script of each `*-mockup/src/` folder.
3. Retake the screenshots of the pages that changed.
