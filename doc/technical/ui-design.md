# Interface design

[← Index](../../llm.md)

This document gathers the visual and interaction design of the web interface (`frontend/src/`) as it stands: palette, typography, buttons, panels, grids and their outlines, dialogs, messages and the recurring interaction patterns. It is the reference to keep a new screen consistent with the others. The behaviour of each view and component is in [frontend.md](frontend.md); what the user must be able to do is in the [functional specification](../functional/functional-specification.md). The choices listed here were made by the user or validated with them; the date of the decision is given when it is known.

Elements marked *(item move)* belong to the item move (Transfer tab, buffer, "Move to…", pick checkboxes), delivered on 2026-12-13; those marked *(character statistics)* or with an increment `S…` to the character statistics, delivered with it. The marks only locate them.

## 1. Principles

- **A dark interface in the spirit of the game**: dark brown backgrounds, warm borders, gold for what is active, item names in the colours of the game qualities.
- **One meaning per colour**: gold = chosen / active, red = the item shown or an error, cyan = the move buffer, white = where a dragged item would land, green = free room or set items. A colour is never reused for another meaning (section 4).
- **Shared styles, no local copy**: colours are CSS variables of `style.css`; error text, buttons, badges and quality colours are global classes. A component never redefines its own red, its own gold or its own button.
- **The game layout as reference**: grids keep the size of the game (inventory 10×4, personal stash and shared stash tabs 10×10, Horadric Cube 3×4, equipment doll), each item at its real size and position.
- **Two languages everywhere**: every text goes through i18n (`t()` for the interface, `tItem()` for an item card); a layout must hold the French texts, which are longer (labels on one line with `white-space: nowrap` where a wrap would break a button).

## 2. Palette

All colours are CSS variables of `:root` in `frontend/src/style.css`; `color-scheme: dark`.

| Variable | Value | Use |
|---|---|---|
| `--bg` | `#0e0c0a` | page background, under two faint radial gradients (warm red at the top left, gold at the top right) |
| `--panel` | `#16130f` | panels, text fields, lists |
| `--panel-2` | `#1e1914` | badges, `kbd`, secondary blocks |
| `--panel-3` | `#272019` | buttons, active tab |
| `--border` | `#3a2f23` | ordinary borders, grid lines |
| `--border-strong` | `#5a4733` | button borders, active tab, scroll bars, rule between the two owner panels of the Transfer tab |
| `--text` | `#ece3d3` | text |
| `--muted` | `#a3967f` | secondary text, panel titles, `ghost` buttons |
| `--faint` | `#6f6453` | placeholders, faint text |
| `--gold` | `#d4ad62` | title, active tab, focus outline, picked items; *(character statistics)* a resistance at its maximum (`.capped` of `StatsPanel`, semi-bold, wins over the blue) |
| `--gold-dim` | `#8f7340` | border of a hovered button |
| `--red` | `#d9534a` | borders: the item shown (`.sel`), a footprint that does not fit; the game's red ("Unidentified" on a card, a requirement of a card that the given wearer does not meet: `.line.unmet` of `ItemTooltip`; a statistic lowered by the items: `.lowered` of `StatsPanel`). Never for error text |
| `--error` | `#ff6b5e` | text of an error message only (`.error-text`), contrast ≥ 5.7:1 on the panels (`ENF-06`) |
| `--buffer` | `#4fc3d9` | *(item move)* everything related to the move buffer: buffer button when on, buffer mark, arriving items of the "Move to…" preview |
| `--dmg-fire`, `--dmg-cold`, `--dmg-lightning`, `--dmg-poison`, `--dmg-magic` | `#ff5a4a`, `#6f8cff`, `#ffef5a`, `#3ee63e`, `#ffa83a` | *(mercenary information, M16)* the value of a damage line of the mercenary in the colour of its type, as in the game (physical damage in `--text`); never the meaning "raised" of `--blue` |
| `--footprint` | `#f4f1ea` | *(item move)* footprint of a dragged item where it would fit; frame of the buffer panel under a dragged item |
| `--blue` | `#6a8fd8` | secondary accent; *(character statistics)* a statistic raised by the items ("With items" column of `StatsPanel`, like the blue of the game's character screen) |

**Item qualities** (classes `.q-<quality>` of `style.css`, used for the names, the tile borders and the badges): unique `#c8b07a`, set `#4fd04f`, rare `#f2e35a`, magic `#8484ff`, crafted `#ffa53a`, tempered `#e08cff`, runeword `#c8b07a`, normal and superior `#e6e6e6`, inferior `#8d8d8d`.

**Character classes**: the name of a character is in the colour of its class (`CLASS_COLOR` / `classColor` of `classIcons.ts`), on the cards and in the title of the sheet; the class portrait has a border of that colour.

**Other fixed colours**: warnings stay yellow (`#ffcc66` for the text of a notice or a `warn` badge, `#ffd98a` on the yellow banner); free spots of a mule are dark green dotted (`#2f7a3a` dashed border, `rgba(24, 92, 38, 0.45)` background), distinct from the bright green of sets; on a red background (banner "backend unreachable", error toast) the text stays light (`#ffb3ab`, `#ffd5d0`, user's choice).

## 3. Typography and general shapes

- Text: `'Segoe UI', system-ui, …`, 14 px, line height 1.45.
- Titles (`h1`–`h3`): serif `Georgia`, weight 600, letter spacing 0.02em; the application title is gold, 19 px, next to the 32 px logo.
- Panel titles (`.panel-title`): 11.5 px, upper case, letter spacing 0.08em, `--muted`; a count follows in parentheses, "Inventory (12)".
- Keys: `kbd`, monospace 11.5 px, framed, bottom border 2 px.
- **Panels** (`.panel`, global rule of `style.css`; user decision, 2026-12-12): `--panel` background, 1 px `--border` border, radius `--radius` (8 px), padding 10 × 12. Every panel is framed: the equipment, mercenary, inventory, cube and personal stash panels of `CharacterLayout` (character sheet and Transfer tab), the shared stash tabs of `OwnerPanel`, the buffer panel and the card column of the Transfer tab. The frame takes `--panel-frame` (26 px: 2 × 12 padding + 2 × 1 border) of width; a width set from the content (cells of 34 px, card column of 360 px) adds `--panel-frame`, so that the cells keep their size.
- Radii: 8 px for panels and toasts (`--radius`), 10 px for dialogs, 6 px for buttons and fields, 4 px for grids, 3 px for tiles, 999 px for badges (pills). Shadow `--shadow` (`0 10px 30px rgba(0,0,0,0.5)`) for what floats (toasts, dialogs, menus).
- Scrolling areas: class `.scroll` (thin scroll bar in `--border-strong`).
- An empty list shows a centred muted text (`.empty`).

## 4. Meaning of the outlines and marks

The same item can be shown, picked, in the buffer and dragged at the same time; each state has its own mark, so they never hide each other.

| State | Mark | Where |
|---|---|---|
| Ordinary item | 1 px border in the colour of its quality (`currentColor`), dark background; hover lightens the background | `ItemGrid`, `EquipmentDoll` |
| Item shown (selected, its card displayed) | in a layout: **red** 2 px outline of its tile (`.sel`), dark red background; in a list: warm background `#2a2118` over the whole line, buffer button included, with a gold-dim border (sheets) or a gold bar on the left (Items tab) | sheets, layouts, Items tab |
| Ethereal item | tile at 70 % opacity | layouts |
| Potion of a character's grid (not listed, not counted) | a tile like any item, with the image of the potion (pictogram for the Elixir), selectable, draggable and pickable; no buffer button (potions have no row) | layouts |
| Cells taken by a potion that is not served (no record) | hatched cells, dashed border (`.hidden-cell`) | layouts |
| Free spots of a size (mule room) | dark green dotted cells (`.spot`), shown while a size is hovered | character sheet of a mule |
| *(item move)* Item picked for a move | **gold** inset outline (`.picked`); gold border of its row | lists, layouts |
| *(item move)* Item in the buffer | **cyan** inbox mark in the top right corner of its image (`BufferMark`), and on its banner (`×N` for a group of copies) | lists, layouts, Items tab |
| *(item move)* Arriving item in the "Move to…" preview | **cyan** 2 px outline (`.arriving`) | preview of the dialog |
| *(item move)* Item tile of the "Move to…" series: included / excluded / greyed | included: ticked gold checkbox, 1 px **gold-dim** border; excluded: empty checkbox, 1 px **dashed** `--border` border, whole tile at 45 % opacity; greyed (included but refused or warned): image and text in grey (`grayscale`, 60 % opacity), its reason underneath in its own colour (error text, or warning yellow) | tiles of the dialog |
| *(item move)* Footprint of a dragged item | **white** 2 px frame (`--footprint`) on the cells it would take, the hovered cell being its top left cell; **red** when it would not fit (outside the grid, over another item); on an equipment doll, the hovered slot in white, red when it is taken or when the item does not fit that slot (`equipSlots`) | every drag and drop: Transfer tab, "Move to…" preview |
| *(item move)* Buffer panel under a dragged item | while an item of a layout is dragged over the buffer panel, its frame is outlined in **white** (`--footprint`, 2 px: border colour plus a 1 px inset shadow, no change of size), to say that dropping it there puts it in the buffer; gone when the item leaves the panel, is dropped or the drag ends; an entry dragged from the buffer itself does not outline it | Transfer tab |

## 5. Buttons and controls

- **A button that carries text is framed** (`button` of `style.css`: `--panel-3` background, `--border-strong` border, gold-dim border on hover); `small` for the compact version (3×8 px, 12.5 px); `white-space: nowrap` for a short label next to a field. The tests check that a text button never has the `ghost` class.
- **`ghost`** (transparent, muted, framed on hover) is reserved for **icon-only buttons**: ✎ and 🗑 of the folders, ✕ to close, ⟳, ?, ⚙ and ⓘ of the header, the I / II weapon-set toggle.
- **Exception** *(item move, user decision 2026-12-11)*: the buffer button (`BufferToggle`) is icon-only but **framed** (`small buffer-toggle`), with an 18 px inbox icon, about 28 px high; grey when the item is not in the buffer, icon and border cyan (`--buffer`) when it is, kept on hover.
- **A link presented as a button** (`a.button`, global rule of `style.css`, About window, A3 2026-12-13): the same frame, hover, focus and `small` variant as `button`, text colour `--text`, not underlined, content inline (gap 6) so that an icon can follow the label.
- `primary`: brown-gold gradient, light text, for the main action of a form or dialog. `danger`: dark red border, pink text, for an action that removes something.
- A text button may start with a decorative SVG icon (`aria-hidden`), at the height of the neighbouring lists ("Select all" / "Unselect all", ticked and empty box).
- *(item move, user request 2026-12-12)* **Every button of the item move interface has a native `title`** (Transfer tab, buffer panel, selection bar, "Move to…" window): a short sentence saying what happens ("Untick every selected item", "Remove every item from the buffer; the items stay in their saves"…); a button that can be disabled says why in its `title` while it is ("Move" of "Move to…": move in progress, move stopped, or no included item fits the destination). An icon-only button's `title` is its action ("Close", "Remove from the buffer").
- Disabled: 45 % opacity, default cursor.
- Focus: 2 px gold outline (`:focus-visible`) on buttons, fields and lists.
- Fields and native lists: `--panel` background, `--border` border, radius 6 px.
- **Home-made lists** where a native `select` cannot draw the content (`SizeSelect`, the shape of each item size): `role="listbox"`, keyboard-operable (`ENF-06`). Menus (`ExportMenu`): `role="menu"`, closed by a second click, Escape, a click elsewhere or a choice.

## 6. Badges

Pills `.badge` (11.5 px, `--panel-2` background, `--border` border, muted text), with variants: `hc` (light red), `dead` (white on dark red), `archived` (light gold; a badge that names an archive folder starts with the folder pictogram of the folder sidebar, 1em high, in the colour of its text, 4 px before the text: `FolderBadge`), `mule` (light blue), `warn` (yellow). Gold pills for gold amounts (sheets, stash cards). Stash cards carry quality-coloured pills (Runes, Gems, Materials, Uniques, Sets, Runewords, Gold), each only when non-zero. Numbers go through `formatNumber` (separators of the interface language).

## 7. Screen layout

What follows describes the disposition of each screen and recurring block as the templates and their styles draw it (component names in parentheses). Sizes are in px; "left → right" and "top → bottom" give the order of the regions.

### 7.1 Application frame (`App`)

- **Whole page**: a column of the window height (`100vh`): header, banner (when needed), content. The content takes the rest of the height (`flex: 1`, `min-height: 0`); each tab scrolls inside itself, the page never scrolls.
- **No content out of reach** *(S18, user request 2026-12-13)*: whatever the window height, every region whose content can exceed it is a scroll container with the thin `.scroll` bar (`--border-strong`): the left menu, the cards area, the character and stash sheets, the Items filters, list and preview, the Transfer, Backups and Scans tabs (each scrolls as a whole). On a sheet, the item list keeps a minimum height (`--list-min-height`, 200 px, `style.css`) instead of collapsing to 0: when the statistics, the layout and this minimum do not fit, the **whole sheet scrolls** (`.detail.scroll`) and the list keeps its own scroll; when the window is tall enough, nothing changes (the list takes the rest of the height, the sheet does not scroll).
- **Header**, left → right, vertically centred, gap 16 (8 between lines), padding 10 × 18, bottom border, brown gradient:
  - brand: 32 px logo, then the gold title (19 px), gap 10;
  - tabs (12 px from the brand, gap 4): Characters, Items, *(item move)* Transfer, Backups, Scans; each tab is a button padded 6 × 14, muted and unframed; the active one gold, framed (`--border-strong`), `--panel-3` background;
  - a spacer pushes the rest to the right;
  - statistics (12.5 px, muted), then the yellow "game running" badge while the game runs, then ⟳ (rescan, its `title` gives the last and next scans), ? (downloads the user guide as a PDF: a link `a.ghost`, drawn exactly like the ghost buttons, because it leads to a file rather than acting in the page) ⚙ (settings) and ⓘ (about, user decision 2026-12-13), all four `ghost`.
  - On a narrow window the header wraps (`flex-wrap`) instead of overflowing: the tabs, the statistics and the buttons go to the next line, and the tabs themselves wrap if needed.
- **Banner**, full width under the header, one line (padding 8 × 18, 13 px, gap 10): red (`#3a1714`) when the backend is unreachable; yellow (`#33280f`) when the saves folder is missing, with the path in `code` and a small "Change" button that opens the settings.
- **Content**: the five tabs are kept alive (`KeepAlive`): coming back to a tab finds it as it was left. The active tab is remembered (`localStorage`); a click on an owner name anywhere switches to Characters.
- **Toasts**: fixed at the bottom right (18 px from both edges), stacked in a column (gap 8), 440 px wide at most, `z-index: 200`; each toast padded 10 × 14, radius 8, shadow; they slide up 8 px and fade in 0.2 s.
- **Dialogs**: the Settings dialog, the About window and `DialogHost` are mounted at the end of the frame, above everything but the toasts (section 7.6).

### 7.2 Characters tab (`CharactersView`, `FolderSidebar`)

**Columns** (CSS grid, full height):

| State | Columns |
|---|---|
| list alone | menu 240 · list `minmax(0, 1fr)` · (no sheet) |
| a character sheet open | menu 240 · list **300** · sheet `minmax(0, 1fr)` |
| Shared stash view with a stash sheet open | menu 240 · list `max-content` · sheet `minmax(0, 1fr)` |

There is no breakpoint: the menu stays 240 px and the list stays 300 px whatever the window width.

**Left menu** (`FolderSidebar`), top → bottom, padding 14 × 10, gap 8, right border, translucent panel background; it holds within the tab height and scrolls on its own (`overflow-y: auto`, thin `.scroll` bar) when its entries exceed the window height (many folders, small window), the page never grows (S18):
- section title (11 px, upper case, faint);
- the folders, one row each (gap 2 between rows): row padded 7 × 8, radius 6, gap 8; left → right: 18 px icon (crossed swords for the active saves, a folder for an archive), label (takes the rest, ellipsis on one line), the fold chevron ▾ (active saves only, turned −90° when folded), the character count (12 px, muted) at the right end. On an archive folder, hovering hides the count and shows ✎ and ✕ (`ghost small`) in its place;
- under the active saves, unless folded: the sub-entries Played and Mules (only when a mule pattern exists) and Shared stash, indented 22 px, the last one with 6 px below it. "Folded" hides these sub-entries; the width of the menu never changes;
- the "New folder" button (6 px above), then a hint (12 px, faint).
- The current entry has a warm background (`#2e2419`) and gold text; a drop target a dashed gold border on a faint gold background.

**List column** (`main`), top → bottom:
1. **Toolbar**, one wrapping line (padding 14 18 8, gap 10, centred): title (h2, 20 px: folder, Played or Mules), the "invisible" badge for an archive folder, a spacer, then the filter field (search), the class list (gold border and text while it filters), `SizeSelect` (only when the shown folder holds mules and the view is not Played), the sort list (disabled while a size is chosen), then **"Select all" / "Unselect all"**, a pair kept together (never split by the wrap; text buttons padded 7 × 10, 14 px icon before the label). With a sheet open, the pair takes a line of its own under the filters, aligned left.
2. **Selection bar** (characters): slides open (`max-height` 0 → 60 px, 0.18 s) as soon as one character is ticked; margin 0 × 18, padding 8 × 12, radius 8, warm background `#2a2118`, gold-dim border; left → right: "N selected", then `MoveMenu`.
3. **Cards area**, the only part that scrolls (padding 10 18 24): in the active saves, two sections, Played then Mules, each with an upper-case title and its count (18 px between sections; no title when only one kind is shown).
   - **Grid**: `repeat(auto-fill, minmax(230px, 1fr))`, gap 10; one column (`minmax(0, 1fr)`) while a sheet is open.
   - **Character card**, left → right, padding 12, gap 12, radius 8, vertical gradient: class portrait 44 px (radius 8, border in the class colour; class abbreviation in a framed square when there is no image), then the info column: name (Georgia 15.5 px, class colour, one line with ellipsis, 18 px kept on the right for the checkbox), "class · level" (muted), badges (wrapping, gap 4, 6 px above: mule, free-room count with the item shape, HC, dead, ladder, RotW, partial, item count), date (11.5 px, faint). The checkbox sits in the top right corner (8 px from the edges), at 35 % opacity until the card is hovered or ticked. Hover lifts the card by 1 px with a shadow; a ticked card has a gold border and a warmer gradient; the open card a gold-dim inner ring.
   - **Shared stash view**: the toolbar holds only its title; the cards are in **one column as wide as the widest card, 230 px at least**, never truncating the name (no ellipsis); dashed border; a 30 px chest drawing instead of the portrait; badges: archive folder, partial, then the quality-coloured counts.
4. **Sheet column** (`aside.drawer`): full height, left border, near-opaque background, `overflow: hidden` (the sheet scrolls inside itself, as a whole when it does not fit, S18); it slides in from 30 px on the right with a fade (0.18 s). On closing, the layout leaves its sheet mode at once, so the leaving drawer falls into the third (`auto`) column: it is held at `min(720px, 55vw)` while it slides out, since its content's max-content width (layout panels at 100vw) would otherwise crush the list. It holds `CharacterDetail` or `StashDetail`.

### 7.3 Character sheet (`CharacterDetail`, `CharacterLayout`, `EquipmentDoll`, `ItemGrid`, `FreeSpacePanel`)

The sheet is a column of the drawer height (padding 16 × 18, gap 10), top → bottom:

1. **Header**, left → right, aligned to the top, gap 14: class portrait 76 px (radius 10, 2 px border in the class colour, shadow; abbreviation 26 px when there is no image); the title block (takes the rest): name (h2, 22 px, class colour), "class · level · game version" (muted), a line of state badges (mule, hardcore, dead, ladder, archived in…; gap 6, wrapping, 8 px above), then the two **gold pills** (character, personal stash) on their own line; ✕ (`ghost`) at the top right.
2. **Actions**, one wrapping line (gap 8): "Restore" (`primary`, archived characters only), `MoveMenu` ("Archive to…" / "Move to…"), the filter field (takes the rest, 160 px at least).
3. The partial-read error line (`.error-text`), when the save was read partially; then the **carry-limit warnings** *(item move, 9ak)*: one line per game "carry1" group held several times in the inventory (`CarryConflicts`, `p.carry-conflict`): warning yellow `#ffcc66`, a 3 px yellow bar on the left, padding-left 10, like the partial-move warning of "Move to…"; nothing when there is no conflict.
4. Files line (12 px, faint): file names and date.
5. **Free-space strip** (`FreeSpacePanel`, mules only), full width: framed (radius 8, `--panel-2`), padding 8 × 10, 13 px, two wrapping lines: "N free cells of M" in bold then "Inventory a / b · Stash c / d" (muted); then "Fits:" followed by one entry per item size (gap 12, 12 px): the size drawn cell by cell (5 px cells), "w×h" and the count in bold; a size that fits nowhere is at 45 % opacity; hovering or focusing a size draws its free spots in the grids.
6. **Body**: a two-column grid that takes the remaining height, never less than its content (`flex: 1 0 auto`): wearer blocks, layout and the list at its minimum height (`--list-min-height`, 200 px); below that, the whole sheet scrolls (S18).
   - Columns *(mercenary information, M5, user decision 2026-12-14)*: left `minmax(0, 1fr)`, all the width the card column leaves; right the card column **360 px**; gap 32. **Under 1200 px** of window width: card 300 px, gap 20.
   - Rows of the left column: the **wearer blocks** ("Equipment and statistics", natural height), then the layout (natural height), the item list below it (the rest of the height, 200 px at least; it scrolls inside itself, and its height never follows its content: `contain: size`). The card column spans **every row** (M5, user decision 2026-12-14; it spanned the layout and list rows before): the card is a column of the whole sheet, its top level with the wearer blocks. The card column (`.preview-column`, `contain: size`: the card never makes the rows taller) holds the card (`.preview`), `sticky` (top 0) in it: when the whole sheet scrolls, the card stays at the top of the visible part next to the list; it is as tall as the column and as the visible part of the sheet at most (`min(100%, 100cqh)`, the sheet being a size container), and scrolls inside itself when the card is longer.
   - Without a layout (still loading), the list is alone in the left column.

**Layout block** (left column, row 1): a collapsible title "Layout" (same style as the group titles below), then `CharacterLayout`, then the `MoveSelectionBar` *(item move)* when items are picked: below the grids (which end with their 10 px margin), 10 px above the item list; when the layout is folded, it stays shown right under the title (user decision, 2026-12-12).
- **Panels in columns** (flex, wrapping, aligned to the top; gap 12 between rows of columns, 16 between columns; 10 px below). Column order on the sheet: [equipment] [mercenary] [inventory, then the Horadric Cube right below] [personal stash]. In the Transfer tab (`movable`): [equipment, then the mercenary right below] [inventory + cube] [personal stash].
  - On the sheet, a mule (`hide-equipment`) has no equipment nor mercenary column; in the Transfer tab, a mule has no equipment panel, its mercenary (when it has one) stays alone in the first column (9al); the cube panel appears only for a non-mule character who owns a Horadric Cube (code `box`, in the inventory or the personal stash); the mercenary panel appears when the character has a mercenary or mercenary items.
  - Each panel is framed (`.panel`, section 3). Inside a column the panels stack (gap 12); the first panel gives the column its width and the following ones take their share of its content, frame excluded (`calc((100% − --panel-frame) × cols / first panel cols + --panel-frame)`): the cube (3 columns) has 30 % of the inventory's content width, so both have the same cell size.
- **Cell size**: on the sheet each column starts from the width of the panel frame (`flex-basis: var(--panel-frame)`) and grows in proportion to its number of cell columns (`flex-grow: cols`), between `cols × 18` px and `cols × max` px wide plus the frame: cells are **34 px at most and 18 px at least**, the same in every column (Layout grids and dolls alike: 64 px Layout cells were tried and dropped, user decision 2026-12-14: too big, the item list was pushed out of reach); past 18 px the columns wrap to the next line. In the Transfer tab the columns have a fixed width of `cols × 34` px plus the frame and wrap without shrinking. The Layout columns reach their 34 px width by themselves (the left column of the body has a width of its own); the dolls of the wearer blocks force their ideal width (`width: 100vw` on `.column`, whose `flex-basis` is fixed) so that their `max-content` is the 34 px width.
- **Panel title**: 11.5 px, upper case, muted, 5 px below, followed by the count in parentheses; the equipment title carries the **I / II** weapon-set toggle (`ghost small`, 1 × 8 px, the active one gold) on its right end, only when a secondary weapon exists.
- **Equipment doll** (`EquipmentDoll`): a grid of **8 × 7** square cells (gap 3 px, the height follows the width through `aspect-ratio`), slots left → right as in the game: right hand 2 × 4 (column 1–2, rows 2–5), head 2 × 2 (top centre), amulet 1 × 1, torso 2 × 3, left hand 2 × 4 (columns 7–8), then on the bottom rows gloves 2 × 2, ring, belt 2 × 1, ring, boots 2 × 2. The **mercenary** doll is **6 × 5** (weapon 2 × 4, head 2 × 2 above torso 2 × 3, shield 2 × 4); it falls back to the full 8 × 7 doll when the mercenary holds an item outside these four slots. Each slot is framed (radius 4); the item tile keeps its inventory size inside the slot (a 1 × 3 weapon in a 2 × 4 hand slot), centred, never larger than the slot.
- **Grids** (`ItemGrid`): inventory **10 × 4**, cube **3 × 4**, personal stash **10 × 10**; square cells (`aspect-ratio`), gap 1 px, grid lines drawn by the background, framed (radius 4). Each item is a tile placed at its position and spanning its size; the tile picture fits inside (a pictogram is 80 % of the tile, 26 px at most). A potion of a character's grid is a tile like the others, with its image; the cells of a potion that is not served stay hatched. Hidden potion cells, free spots, the drag footprint and the marks are layered in the same grid (section 4).

**Item list** (left column, row 2, scrolls, 12 px right padding, so that the scroll bar never touches the buffer button):
- Groups by location; each **group title** is a full-width button: 10 px chevron (turned −90° when collapsed), upper-case label (11.5 px, muted), count in parentheses; 12 px between groups. Collapsed state remembered (the belt collapsed by default, and the equipment of a mule).
- **Row**, left → right (gap 4, padding 0 × 4, 1 px border transparent, radius 6): the pick checkbox (16 px, or an empty 16 px place so that rows stay aligned when the item cannot be picked); the item button (takes the rest; padding 5 × 8, gap 8, no border nor background of its own): 26 px type icon, text column (name in its quality colour followed by the `BufferMark`; under it, 12 px faint, the base name or category, and for an equipped item " · slot"), `ItemBadges` on the right (45 % of the row at most, wrapping); then the `BufferToggle` *(item move)*.
- The **whole row** carries the states (increment 9w): hover `--panel-3` background; shown item `#2a2118` background and gold-dim border; picked item gold border (it wins over gold-dim). Checkbox and buffer button are inside the highlighted line.

**Wearer blocks** *(mercenary information, user decision 2026-12-13)*: the statistics block below became "Equipment and statistics": a **Character** block (its doll, then two sub-columns: Statistics with Resistances 12 px below it, then Others; M14, user decision 2026-12-14, to save room) and a **Mercenary** block (identity card, its doll, then its statistics), stacked, or side by side (3 fr / 2 fr) once the block is 1000 px wide; inside each block, the doll and the statistics wrap. The Layout block keeps only the inventory + cube and the personal stash columns. **Mercenary card**: name in gold (17 px), the `dead` badge pill when dead (as on the character header), then the lines "Desert Mercenary · Act 2 · Hell" (the hire difficulty at its end, M12, user decision 2026-12-14), the icon of the variant skill (32 px, 1 px `--border` border, radius 4, centred on the line; the variant name as its tooltip, M8) followed by the level of that skill with its items ("lvl 20", `--text`, in `--blue` when the items raise it, `help` cursor; hovering it opens the detail block of the statistics, `StatSources`, aligned on its left edge since the level sits near the left of the card; M10) ("Prayer lvl 20" as text when the skill has no image; the line is absent without variant nor level), "Level 94" (13 px), and a 6 px experience bar (pill: `--panel-2` background, `--border` border, filled in `--gold-dim`) with, 12 px in tabular figures, "Experience: 1,250,000 (50%)" under it; full bar and "(max level)" at the maximum level. **Defense and damage of the mercenary** (M16, user request 2026-12-14): a small table without header (`table.stats.combat`) between its main statistics and its resistances, with the column widths of the statistics: "Defense" with Base and With items (blue when raised), then **one** "Damage" row (M17, user decisions 2026-12-14: "one single damage line", "grouped, not separated"): the total of every type, "min–max" spanning both value columns, in the colour of its largest elemental part (fire, cold, lightning or poison, by its average; poison by its total; the first of that order on a tie; magic is not elemental), as the game shows it (M20, user request 2026-12-14: Zanarhi's 591–3048 in poison green), in the normal text colour without an elemental part. Hovering the defense opens the detail block of the statistics; hovering the damage opens the same block in two value columns, "Min" and "Max" headers: for each type a section title row, its name ("Physical damage", "Fire damage", "Poison damage (5 s)": the length of the poison in its name) then its minimum in the Min column and its maximum in the Max column, in the colour of its type (`--dmg-*`; M21, user request 2026-12-14: "the damage in the right columns"); only the physical section lists its source lines under it (base, items, set bonuses, enhanced damage, strength / dexterity bonus, rounding), the other types their title row alone (M21, user decision 2026-12-14: an item repeated under each type, Insight three times, was confusing); the title rows are semi-bold and the physical source lines are indented 14 px with their label in `--muted` (a set bonus keeps its set green), their values in the normal text colour, so that they read as belonging to it (M22, user remark 2026-12-14); and a final Total of every type. The card and the mercenary's statistics are 460 px wide at most (two sub-columns of 230 px), so that on a stacked block the experience bar and the value columns stay close to their labels. The description of the four sub-columns below dates from before this change: the mercenary sub-column is now in the Mercenary block.

**Statistics** *(character statistics, S6a, S6c, S6d)*: one collapsible "Statistics" block (title styled as the group titles; folded by default for a mule) on the first row of the body, **above the layout** (user decision, 2026-12-13; in the left column only since M5); it is not sticky. Unfolded, it holds **four sub-columns** side by side, each with a small title (10.5 px, upper case, `--faint`, letter spacing 0.08 em: the group title, smaller and quieter): Statistics, Resistances, Others, Mercenary (level N); grid `repeat(auto-fit, minmax(230px, 1fr))`, gap 12 px between rows and 16 px between columns, no separator: the four sub-columns stay on **one line down to a block of 968 px** (4 × 230 + 3 × 16; user decision, 2026-12-13: a wrapped mercenary column made the block too tall at 1600 × 1000), labels wrapping onto two lines; they wrap only on a narrower window, never a horizontal scroll; the block has `contain: inline-size`, so that it takes the width of the body columns without widening them; the mercenary column is absent without a mercenary, the three others then share the width. The character's three tables each take one sub-column (the Others table has no "Base" column, its base being always 0 (S17, user decision 2026-12-13): only the label and the "With items" value, under its own "With items" header; it shows a faint `—` when every row is 0); the mercenary column stacks its three tables. The tables are 12.5 px, tabular figures, full width of their sub-column: main statistics, resistances, then speeds, find and reductions. The first and the last have labels on the left and "Base" (muted) and "With items" columns right-aligned (the character's Others table: "With items" only; the mercenary's keeps both) (headers 11 px, muted), with a fixed layout (each value column 24 % of the width) so that their columns line up. The resistances table (6 px above and below) has one column per difficulty, Normal / Nightmare / Hell (headers 11 px, muted), no difficulty switch; each cell reads "with items (base)", `-48 (-100)`, without the percent sign, the base in parentheses at 11 px and muted, padding 2 px on its labels and cells (narrowest French table 226 px, `-110 (-100)` on a line); under each label, on its own line, the maximum resistance, faint, 11 px (`max 75%`); the label may wrap, the cells never do: it stays readable in a narrow sub-column. A value raised by the items in `--blue`, lowered in `--red`, a resistance at its maximum in `--gold` semi-bold: for a resistance, on the "with items" value only. **Detail of a value** *(S10, choice of the developer, 2026-12-13)*: a "with items" value that has a detail by source shows the `help` cursor; hovering it opens a small floating block right under the value, aligned on its right edge (`StatSources`, absolute in the cell, `z-index: 20`, 2 px below): the frame of `ItemTooltip` (near-black `rgba(8, 7, 6, 0.96)` background, `--border-strong` border, radius 8, shadow, as what floats) with a compact padding of 6 × 10, text in `--text` (not the blue / red of the value), 12.5 px, tabular figures, one line per row: the label on the left, the signed value right-aligned (16 px between them, no wrap); set bonus rows in set green (`q-set`); a last row "Total", semi-bold, under a 1 px `--border` rule. The block does not take the mouse (`pointer-events: none`), so it never hides the neighbouring values; it disappears when the mouse leaves the value. The application had no hover-tooltip pattern besides the native `title`, which cannot hold a table: this block is the first one.

**Card column** (right), top → bottom: `ItemTooltip`, `ItemSize` (a "Size: w × h" line, 13 px, 8 px above), `SetPanel`, `UniquePanel`; before a choice, an invitation (centred, faint).

### 7.4 Shared stash sheet (`StashDetail`)

Same frame as the character sheet (padding 16 × 18, gap 10), top → bottom:
1. **Header**: no portrait; title block (name, h2 22 px gold; "N tabs, M items" muted; badges: archived in…, file name, gold) and ✕ at the top right.
2. **Actions**, one wrapping line (gap 8): the **tab chips** first (pills, padding 3 × 9, 12.5 px, gap 5, wrapping): "All tabs" then one chip per tab with its count (faint, 11 px); the chosen chip gold, an empty tab at 55 % opacity; then the filter field (takes the rest, 160 px at least).
3. `MoveSelectionBar` *(item move)*, the partial-read error line, the "modified" line (12 px, faint).
4. **Body**: a grid of two columns, the list `minmax(0, 1fr)` and the card column **360 px** (**300 px under 1200 px** of window width), as on the character sheet; gap 14; rows "layout" (natural height) then "rest" (the list scrolls; 200 px at least, `--list-min-height`, the whole sheet scrolling below that, as on the character sheet, S18):
   - **All tabs** (several normal tabs shown): the layout spans **both columns** on top; the list is below on the left, the card below on the right (it starts under the layout).
   - **One normal tab**: the layout is in the left column above the list; the card column spans both rows, so it starts level with the layout (as on the character sheet).
   - **Runes, Gems or Materials** tab: no layout and no card column; the list takes the whole width.
   - The card column (`.preview-column`) holds the sticky card, which scrolls inside itself, as on the character sheet.
- **Layout**: a collapsible "Layout" title (remembered, `localStorage` `stashLayout`), then the 10 × 10 grids (`ItemGrid`) side by side: `repeat(auto-fill, minmax(190px, 1fr))`, gap 12, 10 px below; a single grid is limited to 340 px (`minmax(0, 340px)`). Above each grid, its tab name and count, as a button that selects that tab.
- **List**: one group per tab, with the collapsible group titles of the character sheet (chevron, label, count); none collapsed by default, collapsed state remembered (`localStorage` `d2r.collapsedGroups.stash`), every group expanded during a search, the group of an item asked for by another screen opened without remembering it. Rows as on the character sheet, the checkbox always present (every item of a normal tab can be moved), the quantity `×N` after the name. Runes / Gems / Materials are drawn as **stacks**: subgroups with a gold Georgia title (13.5 px, underlined by a border) and its total, then a grid of tiles `repeat(auto-fill, minmax(170px, 1fr))`, gap 4; each tile: 28 px image, name (ellipsis), `×quantity` in bold gold on the right.

### 7.5 Items tab (`ItemsView`)

**Columns** (grid, full height): filters **290** · results `minmax(0, 1fr)` · card **360**. **Under 1200 px**: 250 · results · 300.

**Filters column** (left), scrolls, padding 14, gap 16, right border, translucent panel background, top → bottom:
1. Search field (full width, 15 px, padding 9 × 12), the syntax help (11.5 px, faint), then the **example buttons** (`small`, wrapping, gap 4).
2. **Location**: a segmented control of three buttons of equal width (All, Active, Archived), joined, the chosen one gold on brown.
3. **Quality**: chips (pills, wrapping, gap 5) coloured by quality, each with its count.
4. **Type**: chips; for a category with sub-types, a second row of chips (with a 26 px icon each), indented 8 px behind a 2 px left border.
5. **Options**: "ethereal only" checkbox; "minimum sockets" and "owner" lists, each a label followed by its list (the list takes the rest; owner list 180 px at most).
6. The "Reset" button.

Block titles: 11 px, upper case, faint.

**Results column** (centre), top → bottom:
- **Toolbar** (padding 12 × 16, bottom border, gap 10): count in bold and "searching…" on the left; a spacer; "Sort by" with its list, then `ExportMenu` at the right end.
- **List** (the rest of the height, scrolls). **Row**: a grid `34px · minmax(180px, 1.2fr) · minmax(0, 1.6fr) · minmax(150px, 1fr)`, gap 14, padding 8 × 16, a faint bottom border:
  1. 32 px type icon;
  2. name (Georgia, weight 600, quality colour, `×N` quantity, `BufferMark`), and under it (12 px, faint) "base · quality";
  3. `ItemBadges` (clipped when too wide);
  4. owner (`OwnerLink`, archive-folder badge) and under it the location (12 px, faint).
  - The row is followed on its right by the `BufferToggle` *(item move)*, 16 px from the right edge (as the row's left padding), so that the scroll bar never covers it; row and button are wrapped in a `div.result` that carries the bottom rule and the background (hover `--panel-2`, a copy's darker background, selection), so the highlight covers the whole line, button included (increment 9w).
  - **Under 1200 px** the badges column is hidden: `34px · minmax(0, 1.4fr) · minmax(0, 1fr)`.
- **Group banner** (several copies of one unique, set item, runeword…): the same grid; a 14 px chevron before the name (turned −90° while closed), `BufferMark` with `×N`; the badges column is empty; the owner column shows a gold "N copies" badge and, under it, the owners on one line (ellipsis, "+N" for the rest). No buffer button on the banner. An open banner has a `--panel-2` background; its copies follow, indented (left padding 34) on a darker background.
- Selected row: warm background `#2a2118` and a 3 px gold bar on the left, over the whole line (buffer button included).
- "More results" button centred at the bottom (padding 16), when more entries exist.

**Card column** (right): a framed block (radius 8, padding 16, margin 12) that takes the height of its content, at most the column height (`calc(100% − 24px)`), and then scrolls. Top → bottom: `ItemTooltip`, the "where" block (13 px, gap 4, 12 px above: owner link and class, location, size, archive badge), `SetPanel`, `UniquePanel`; before a choice, the invitation.

### 7.6 Dialogs (`SettingsDialog`, `AboutDialog`, `DialogHost`, `ItemMoveDialog`)

All four: a fixed backdrop over the whole window (60 % black), the dialog centred (`place-items: center`), `--panel-2` background, `--border-strong` border, radius 10, padding 20, shadow, content in one column; the buttons on the last line, **aligned right** (gap 8), Cancel (framed) first and the main button (`primary`, or `danger`) last. Escape or a click on the backdrop closes.

- **Settings** (`SettingsDialog`, `z-index: 90`): width `min(620px, 100vw − 32px)`, gap 16. Top → bottom: title; saves folder (label, field, hint with the Windows and WSL paths in `code`); interface language; item language and its hint; the note that the scan settings moved to the Scans tab; the mule pattern (field red-bordered when invalid, then the error or the hint); Cancel / Save.
- **About** (`AboutDialog`, `z-index: 90`): width `min(460px, 100vw − 32px)`, gap 12. Top → bottom: title; a **centred header** (column, gap 6), closed by a 1 px `--border` separator (14 px below the header): the application icon (the logo of the header, `/favicon.svg`, 64 px), the name of the application in the title font (serif, 22 px, gold), "Version x.y.z" as a `badge` pill; the licence (centred); the two links (GitHub repository, releases) as **framed compact buttons** side by side, centred, gap 8 (`a.button small`, each ending with a 12 px muted external-link mark, `aria-hidden`), opened in a new tab; the sentence on the third-party components (muted, 12.5 px, centred); a single framed "Close" button, aligned right, which has the focus on opening (choice of the developer, 2026-12-13: the window has no field, so Escape closes it at once).
- **Confirmation, alert, prompt** (`DialogHost`, `z-index: 100`, backdrop blurred 2 px, fade 0.15 s): width `min(440px, 100vw − 32px)`, gap 12. Title; message (muted); the text field of a prompt; Cancel (not for an alert) / OK (`primary` or `danger`).
- *(item move)* **"Move to…"** (`ItemMoveDialog`, `z-index: 90`, under `DialogHost` so that the alert of a running game shows above it): width `min(560px, 100vw − 32px)`, height `100vh − 32px` at most, scrolls inside; gap 14. Top → bottom:
  1. title;
  2. the **items of the series** as tiles (9aa), always shown: a grid of columns **220 px** wide at least stretched to the width (`repeat(auto-fill, minmax(220px, 1fr))`, gap 6, each tile as high as its content, aligned to the top). A tile is a clickable `label` (min height 64 px, padding 4 × 6, radius 6, gap 8, pointer cursor, `--panel-3` on hover): the checkbox (gold `accent-color`), then the content of a buffer tile (`ItemTile`: 32 px type icon, name in its quality colour, owner, then container, both muted 12 px). States: section 4. Under a refused or warned tile (gap 3), its reason, 12 px, padding 0 × 6: the refusal in error text, or the warnings as a yellow list (indented 24 px);
  3. read error, if any;
  4. **destination**: the owner list (a single list in three groups: active characters, mules, shared stashes; an empty group is not shown) then the place list (for a character: inventory, personal stash, cube, Equipment, Mercenary when it has one; for a stash: its tabs; no entry per slot, the slot of each item is chosen automatically and can be changed by dragging in the preview), side by side, each `flex: 1 1 200px`, wrapping to two lines on a narrow dialog;
  5. the **layout preview**, centred, `cols × 34` px wide (8 or 6 columns for a doll, the grid width otherwise), never wider than the dialog: an `EquipmentDoll` or an `ItemGrid` with the items already there and the arriving ones outlined in cyan; or, instead, the error that prevents drawing it. Above it, the message of a cancelled rearrangement (`.error-text`); under it, while a rearrangement exists, the note that the items already there move only on "Move" (muted, not a warning colour: it informs, it does not alert; 9ap);
  6. when only part of the included items can be moved (some refused or warned, at least one movable), the **partial-move warning**: yellow text (`#ffcc66`, a warning, not the error red), a 3 px yellow bar on the left, padding-left 10, gap 4; first line the items that will be moved ("To be moved (1 of 3): Ring", excluded items not counted), second line the announcement of those that will not ("Not moved (left in place, still selected): the greyed tiles, reason underneath."): the reasons are not repeated, they are under the tiles;
  7. the error that stopped a move;
  8. Cancel / Move (`primary`, available as soon as one included item can be moved).

### 7.7 Backups and Scans tabs (`BackupView`, `ScansView`, `HistoryPager`)

Both tabs share one frame: the whole tab scrolls; a page **1180 px wide at most, centred**, padding 20 22 40, holds one card (`--panel`, border, radius 10, padding 18 × 20).

- **Card head** (bottom border, 14 px below): on the left the title (h2 18 px gold) and the introduction (13 px, muted, 720 px at most); on the right the **status lines**, right-aligned, one per line (12.5 px, muted, 380 px at most, never shrinking); gap 24.
- **Form** (a column, gap 14, padding 16 0 18, bottom border):
  - Backups, top → bottom: the main checkbox "Back up the saves automatically" (bold); the backup folder (label, full-width field, hint with an example); the **"When"** fieldset (border, radius 8, padding 10 14 12, gap 10; at 50 % opacity and disabled while the automatic copy is off): "at start-up" checkbox, a line "While the game is running: at launch, every [number, 80 px] minutes and when it closes" with its hint, a line "Every day at" (checkbox) then [hour] : [minute] (two lists) with its hint; the **Git** fieldset (same frame, disabled while the automatic copy is off): checkbox, the repository line (breaks anywhere), the commit message (field taking the line, then a small "default" button on the same line, then the hint), the SSH key (field and hint), the general hint. Fields of the Git fieldset are at 60 % opacity while Git is off.
  - Scans: two lines, "Automatic scan every [number, 80 px] minutes" and "Continuous scan while the game is running, every [number, 80 px] seconds", each with its hint.
  - Hints sit at the end of their line (6 px before them) and wrap with it.
  - Actions **aligned right**: "Back up now" / "Scan now" (framed), then "Save" (`primary`).
- **History**: an upper-case title (14 px, muted, 16 px above), then the runs in one framed list (radius 8, one separator per run); a run with an error has a faint red background. Each run is a row (13 px, padding 7 × 12, gap 12) on a grid **150 · 120 · minmax(120px, 1fr) · minmax(200px, 2fr) · 60**: date (with ▸ / ▾ when the run expands), trigger badge, target folder (Backups; ellipsis, "new folder" badge) or content counts (Scans), result, duration (right-aligned). An expanded run shows its detail indented 36 px: Backups, the copied files in columns (`columns: 3 220px`), the error and the git message; Scans, the re-read / cached line and the files with their status (status label 74 px wide, `columns: 2 320px`). A Backups run with nothing to detail does not expand. The row needs about 810 px of window; **under 900 px** of width it stacks on three lines (grid **150 · minmax(0, 1fr) · 60**, 4 px between lines): date, trigger badge and duration, then the target folder (Backups) or content counts (Scans), then the result.
- **Pager** (`HistoryPager`), under the list, one line (gap 16, 8 px above, 12.5 px): on the left "21–40 of 57" (faint); then, pushed to the right, « ‹ "page X / Y" (90 px, centred) › » (`small`); at the right end the page-size list (20 / 50 / 100) and "per page".

### 7.8 Transfer tab *(item move)* (`MoveView`, `BufferPanel`, `OwnerPanel`)

The whole tab scrolls (`.move-view`, `height: 100%`, `overflow: auto`, padding 14 × 18: it is the scroll container of the tab) and has **two columns** (CSS grid, gap 16; 9r, user request, 2026-12-12): on the left everything below (`minmax(0, 1fr)`), on the right the **card column**. Left column (gap 12), top → bottom:
1. the **help line** (muted);
2. the read error, if any;
3. `MoveSelectionBar`;
4. the result of the last drop when it moved nothing: the refusal (error text), or "not moved" and the warnings (yellow list);
5. the **buffer panel** (`BufferPanel`), across the width of the left column;
6. the **two owner panels** (`OwnerPanel`): a grid of two equal columns (`minmax(0, 1fr)` each), aligned to the top, separated by a **vertical rule** (9aj, user request, 2026-12-12): 1 px `--border-strong` (a neutral border, no meaning) on the left of the right panel, with 24 px on each side of it (padding right of the left panel, padding left of the right panel); the right panel stretches to the height of the row, so the rule goes down to the bottom of the taller of the two.

**Card column** (`aside.item-card.panel`, framed, a fixed width of 360 px of content plus the frame: `calc(360px + var(--panel-frame))`): the only frame of the tab that shows an item card. It takes the whole height of the tab (the single grid row stretches to the height of the tab at least, and follows the left column when it is taller); its content (`.sticky`, `position: sticky; top: 0`) stays in view while the tab scrolls, without leaving the column. It shows the `ItemTooltip` of the last item hovered, a tile of the buffer or of a layout (a click on a layout tile still picks it; a click on a buffer tile does nothing special; hovering during a drag changes nothing), or a muted invitation to hover one (user decisions, 2026-12-12). A card taller than the visible height is cut at the bottom until the tab is scrolled to its end.

**Buffer panel**: framed (`.panel`, section 3); each block takes a line of its own (a flex column, gap 6):
- **head**: the title "Buffer (N)" (panel-title style) on the left, the small "Clear" button on the right (shown when entries or unverified references exist);
- read error and refusal lines;
- the **notices**, one line each: text (yellow, takes the line), a small "Remove" button for an unverified reference, ✕ (`ghost`);
- the **tiles**: a grid of columns **220 px** wide at least that stretch to fill the whole width of the panel (`repeat(auto-fill, minmax(220px, 1fr))`: as many tiles per row as fit, no empty band on the right; user request, 2026-12-12), rows **64 px**, gap 6, wrapping over the available width; its height is **fixed at three rows** (`3 × 64 + 2 × 6` = 204 px) and it scrolls inside past that. A tile, left → right (padding 4 × 6, radius 6, border, gap 8, drag cursor): 32 px type icon, a text column of three lines (icon and text: `ItemTile`, shared with the tiles of "Move to…"), each on one line with ellipsis: the name in its quality colour, the owner, then the place (container) below it (both muted, 12 px, line height 1.3, so that the three lines hold in the 64 px row; 9r), ✕ (`ghost`). Hovering a tile shows its card in the card column of the tab; no tile is outlined.
- **Empty buffer** (9ae, user request, 2026-12-12): the head keeps its own line, and under it the muted invitation is centred (horizontally and vertically) in an area of exactly the height of the tiles (three rows, `--entries-height`, defined once on `.buffer-panel` with `--tile-height` and `--tile-gap`), so the panel keeps the same size with or without items (notices and errors add their lines in both cases).

**Owner panel**, top → bottom (gap 10): the owner lists, one per type on one row (flex, gap 8, sharing the width equally, the usual `select` style; 9af, user request, 2026-12-12): active characters, mules, shared stashes, an empty list not shown; a list on its prompt ("Active character…", "Mule…", "Shared stash…") is muted (`--muted`, its options in `--text`), only the list holding the chosen owner shows it, then, for a character, the carry-limit warnings (9ak, same yellow lines as on the character sheet, section 7.3), then either the read error, or the character's `CharacterLayout` in `movable` mode (equipment with the mercenary below it, inventory with the cube below it, personal stash; a mule has neither the equipment nor the cube; fixed column widths of `cols × 34` px plus the panel frame, wrapping), or the shared stash tabs: framed panels whose 10 × 10 grid is a fixed **340 px** (`flex: 0 0 calc(340px + var(--panel-frame))`), wrapping (gap 12 × 16), each under its title and count. The layout (the character's columns or the stash tabs) is **centred horizontally** in its half, wrapped rows included (`justify-content: safe center`, 9t, user request, 2026-12-12); the owner lists stay above it. The character sheet keeps its layout aligned to the left. The panel stays inside its half of the tab: the panels wrap first, and the half scrolls horizontally only when it is narrower than one panel (then the layout starts at the left edge, `safe`, so the scroll reaches it).

### 7.9 Recurring blocks

- **`MoveSelectionBar`** *(item move)*: shown only while at least one item is picked; one line (gap 12, padding 6 × 12, gold-dim border, radius 8): "N items selected", then "Unselect all" and "Move to…" (`small`); it opens `ItemMoveDialog`. Used by the character sheet, the stash sheet and the Transfer tab.
- **`ItemTooltip`** (item card): a framed block (near-black background, `--border-strong`, radius 8, padding 14 × 16, shadow), text **centred**, 13.5 px. Top → bottom: the picture (a real image at its inventory size, 28 px per cell; a pictogram in a 42 px square), the name (Georgia 16 px, quality colour), the runes of a runeword (26 px images in a row), the base name, the meta line (12 px, faint), the lines (defense, durability, quantity, required level; "unidentified" in red), the properties (magic blue, 6 px above), ethereal / socketed, the set bonuses (set green, under a small upper-case title), the socketed items.
- **`SetPanel`** / **`UniquePanel`**: under the card (12 px above), framed (radius 8, padding 10 × 12, dark background, 13 px). Title line: name on the left (set green / unique gold, Georgia 14.5 px; the unique with its 26 px icon), count on the right ("n of N owned" / "N copies"). `SetPanel`: one block per member (gap 8), each with a 2 px left border (set green for the shown item): 26 px icon, name, base (faint), then its owners (12.5 px) or "none". `UniquePanel`: "only copy" when alone, then the owners behind a 2 px left border in the unique colour. An owner line is an `OwnerLink` with its location, an archive-folder badge; the shown copy is gold and bold.
- **`ItemBadges`**: pills (padding 2 × 6, 11.5 px, gap 4 × 6) that wrap when they do not fit.
- **`ItemTypeIcon`**: a framed square of 32 px (26 px `small`), the image at 82 % at most, a pictogram at 62 %.
- **`BufferToggle`** *(item move)*: about 28 px high (18 px icon, padding 4 × 6), never shrinking, at the right end of a list row.
- **`BufferMark`** *(item move)*: a 13 px cyan inbox icon inline after the item name (with `×N` for a group); in the layouts, in the top right corner of the tile (1 px from the edges, on a dark background).
- **Menus**:
  - `ExportMenu`: a text button (on one line); its list opens 4 px under it, **aligned on its right edge** (the end of the toolbar), at least as wide as the button, `z-index: 30`, `--panel` background, radius 6, padding 4; entries padded 5 × 8.
  - `SizeSelect`: a trigger drawn like a field (34 px high at least, padding 6 × 10, gap 10): label, the shape of the size cell by cell (4 px cells), a 12 px chevron; gold while a size is chosen. Its list opens 4 px under it, **aligned on its left edge**, same look as `ExportMenu`; each option shows its label on the left and the shape on the right.
  - `MoveMenu`: a native list, **220 px at most**, whose first option is its label ("Move to…", "Archive to…").

## 8. Images and icons

- **Item images**: real images when the game has one (`assets/items/` runes, gems, materials; `assets/bases/` weapons, armour, misc; `assets/charms/`, `assets/jewelry/` with the variant of the item; `assets/uniques/` for the own image of uniques and set items), chosen by `itemTypeIcon(code, category, hints)`; otherwise a line **pictogram** per category (SVG, stroke 1.5, round caps, in the quality colour). Charm pictograms follow the charm's height (1, 2 or 3 cells).
- **Status icons** of an item (ethereal, sockets, skill tab, resistances with their %, the main stats of a charm…): small coloured pictograms with a value, one rule each in `itemBadges.ts`.
- **Class portraits** on the cards and the sheets, with the class abbreviation when there is no image.
- Decorative icons are `aria-hidden`; an icon-only button always has a `title` and an `aria-label`.

## 9. Dialogs, menus and messages

- **Dialogs** (`DialogHost`: confirmation, alert): over a backdrop, `z-index: 100`; the "Cancel" button is framed. The Settings dialog sits under them (`z-index: 90`), and so does *(item move)* the "Move to…" window (`z-index: 90`), so that the alert of a running game shows above it; a click on its backdrop closes it.
- **Toasts**: at the bottom right (`z-index: 200`, 440 px at most), green for a success, red for an error, neutral (`--panel-3`) for an information; they fade in 0.2 s.
- **Error text**: always the global class `.error-text` (`--error`); never a local red (`ENF-06`). Warnings stay yellow. A read failure of a panel is a lasting error line in that panel.
- **Messages from the backend** are shown as received: they are already in the interface language.
- *(item move)* **Notices of the buffer** (removed or unverified references): one line each, yellow text, kept until closed by their ✕.

## 10. Interaction patterns

- **Keyboard**: ↑ / ↓ walk through the items of a sheet and the rows of the Items tab, bounded to the first and the last; the selected row is brought into view without animation (`scrollIntoView({ block: 'nearest' })`), so as to keep up with key repeat. A click does not scroll the list. Arrows typed in a native list are left to it.
- **Multiple selection** of characters: checkboxes, Shift+click for a range, "Select all" / "Unselect all" always present and disabled when they would do nothing.
- **Navigation**: every owner name is a link (`OwnerLink`) that opens the sheet, selects the item and expands its group or tab.
- **Drag and drop**: characters onto a folder of the left menu (archive). *(item move)* Items between the grids and slots of the Transfer tab, from and to the buffer panel, and inside the "Move to…" preview; the footprint (section 4) shows where the item would land before the drop; the drop is checked by the server preview, and a refused drop or one with warnings moves nothing and says why.
- *(item move)* **Picking**: a checkbox per movable row, a click on a tile of the Transfer tab picks or unpicks it; the selection bar (count, "Unselect all", "Move to…") appears as soon as one item is picked.
- *(item move)* **"Move to…" preview**: instead of text, the chosen place is drawn with the items already there and the arriving items outlined in cyan, placed one after the other; an arriving item, or an item already there (9ap: a rearrangement, moved only on "Move"), can be dragged to another cell or slot; text remains only for warnings and refusals, each under the greyed tile of its item; the items without either are moved even when others cannot be, after a yellow warning that names what will and will not be moved. The items of the series are tiles that a click includes or excludes (all included at first); the preview follows the included ones only.
- Periodic refresh: the status and the current page of a history refresh every 5 s while their tab is shown; a form being typed is never overwritten.

## 11. Accessibility (`ENF-06`)

Keyboard navigation in the lists, keyboard-operable lists and menus, visible gold focus, error text contrast of at least 5.7:1, `title` and `aria-label` on icon-only buttons, `aria-pressed` on toggles (the buffer button), a real checkbox inside the clickable tile of each item of "Move to…", `aria-live` on the toasts.
