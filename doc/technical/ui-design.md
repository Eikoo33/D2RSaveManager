# Interface design

[← Index](../../llm.md)

This document gathers the visual and interaction design of the web interface (`frontend/src/`) as it stands: palette, typography, buttons, panels, grids and their outlines, dialogs, messages and the recurring interaction patterns. It is the reference to keep a new screen consistent with the others. The behaviour of each view and component is in [frontend.md](frontend.md); what the user must be able to do is in the [functional specification](../functional/functional-specification.md). The choices listed here were made by the user or validated with them; the date of the decision is given when it is known.

Elements marked *(item move)* belong to the feature in development on the `feature/item-move` branch: they are not in a release yet.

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
| `--border-strong` | `#5a4733` | button borders, active tab, scroll bars |
| `--text` | `#ece3d3` | text |
| `--muted` | `#a3967f` | secondary text, panel titles, `ghost` buttons |
| `--faint` | `#6f6453` | placeholders, faint text |
| `--gold` | `#d4ad62` | title, active tab, focus outline, picked items |
| `--gold-dim` | `#8f7340` | border of a hovered button |
| `--red` | `#d9534a` | borders: the item shown (`.sel`), a footprint that does not fit; the game's red (unmet requirements of a card). Never for error text |
| `--error` | `#ff6b5e` | text of an error message only (`.error-text`), contrast ≥ 5.7:1 on the panels (`ENF-06`) |
| `--green` | `#5cb85c` | success |
| `--buffer` | `#4fc3d9` | *(item move)* everything related to the move buffer: buffer button when on, buffer mark, arriving items of the "Move to…" preview |
| `--footprint` | `#f4f1ea` | *(item move)* footprint of a dragged item where it would fit |
| `--blue` | `#6a8fd8` | secondary accent |

**Item qualities** (classes `.q-<quality>` of `style.css`, used for the names, the tile borders and the badges): unique `#c8b07a`, set `#4fd04f`, rare `#f2e35a`, magic `#8484ff`, crafted `#ffa53a`, tempered `#e08cff`, runeword `#c8b07a`, normal and superior `#e6e6e6`, inferior `#8d8d8d`.

**Character classes**: the name of a character is in the colour of its class (`CLASS_COLOR` / `classColor` of `classIcons.ts`), on the cards and in the title of the sheet; the class portrait has a border of that colour.

**Other fixed colours**: warnings stay yellow (`#ffcc66` for the text of a notice or a `warn` badge, `#ffd98a` on the yellow banner); free spots of a mule are dark green dotted (`#2f7a3a` dashed border, `rgba(24, 92, 38, 0.45)` background), distinct from the bright green of sets; on a red background (banner "backend unreachable", error toast) the text stays light (`#ffb3ab`, `#ffd5d0`, user's choice).

## 3. Typography and general shapes

- Text: `'Segoe UI', system-ui, …`, 14 px, line height 1.45.
- Titles (`h1`–`h3`): serif `Georgia`, weight 600, letter spacing 0.02em; the application title is gold, 19 px, next to the 32 px logo.
- Panel titles (`.panel-title`): 11.5 px, upper case, letter spacing 0.08em, `--muted`; a count follows in parentheses, "Inventory (12)".
- Keys: `kbd`, monospace 11.5 px, framed, bottom border 2 px.
- Radii: 8 px for panels, dialogs and toasts (`--radius`), 6 px for buttons and fields, 4 px for grids, 3 px for tiles, 999 px for badges (pills). Shadow `--shadow` (`0 10px 30px rgba(0,0,0,0.5)`) for what floats (toasts, dialogs, menus).
- Scrolling areas: class `.scroll` (thin scroll bar in `--border-strong`).
- An empty list shows a centred muted text (`.empty`).

## 4. Meaning of the outlines and marks

The same item can be shown, picked, in the buffer and dragged at the same time; each state has its own mark, so they never hide each other.

| State | Mark | Where |
|---|---|---|
| Ordinary item | 1 px border in the colour of its quality (`currentColor`), dark background; hover lightens the background | `ItemGrid`, `EquipmentDoll` |
| Item shown (selected, its card displayed) | in a layout: **red** 2 px outline of its tile (`.sel`), dark red background; in a list: warm background `#2a2118` with a gold-dim border (sheets) or a gold bar on the left (Items tab) | sheets, layouts, Items tab |
| Ethereal item | tile at 70 % opacity | layouts |
| Cells taken by potions (not listed) | hatched cells, dashed border (`.hidden-cell`) | layouts |
| Free spots of a size (mule room) | dark green dotted cells (`.spot`), shown while a size is hovered | character sheet of a mule |
| *(item move)* Item picked for a move | **gold** inset outline (`.picked`); gold border of its row | lists, layouts |
| *(item move)* Item in the buffer | **cyan** inbox mark in the top right corner of its image (`BufferMark`), and on its banner (`×N` for a group of copies) | lists, layouts, Items tab |
| *(item move)* Arriving item in the "Move to…" preview | **cyan** 2 px outline (`.arriving`) | preview of the dialog |
| *(item move)* Footprint of a dragged item | **white** 2 px frame (`--footprint`) on the cells it would take, the hovered cell being its top left cell; **red** when it would not fit (outside the grid, over another item); on an equipment doll, the hovered slot in white, red when it is taken or when the item does not fit that slot (`equipSlots`) | every drag and drop: Transfer tab, "Move to…" preview |

## 5. Buttons and controls

- **A button that carries text is framed** (`button` of `style.css`: `--panel-3` background, `--border-strong` border, gold-dim border on hover); `small` for the compact version (3×8 px, 12.5 px); `white-space: nowrap` for a short label next to a field. The tests check that a text button never has the `ghost` class.
- **`ghost`** (transparent, muted, framed on hover) is reserved for **icon-only buttons**: ✎ and 🗑 of the folders, ✕ to close, ⟳ and ⚙ of the header, the I / II weapon-set toggle.
- **Exception** *(item move, user decision 2026-12-11)*: the buffer button (`BufferToggle`) is icon-only but **framed** (`small buffer-toggle`), with an 18 px inbox icon, about 28 px high; grey when the item is not in the buffer, icon and border cyan (`--buffer`) when it is, kept on hover.
- `primary`: brown-gold gradient, light text, for the main action of a form or dialog. `danger`: dark red border, pink text, for an action that removes something.
- A text button may start with a decorative SVG icon (`aria-hidden`), at the height of the neighbouring lists ("Select all" / "Unselect all", ticked and empty box).
- Disabled: 45 % opacity, default cursor.
- Focus: 2 px gold outline (`:focus-visible`) on buttons, fields and lists.
- Fields and native lists: `--panel` background, `--border` border, radius 6 px.
- **Home-made lists** where a native `select` cannot draw the content (`SizeSelect`, the shape of each item size): `role="listbox"`, keyboard-operable (`ENF-06`). Menus (`ExportMenu`): `role="menu"`, closed by a second click, Escape, a click elsewhere or a choice.

## 6. Badges

Pills `.badge` (11.5 px, `--panel-2` background, `--border` border, muted text), with variants: `hc` (light red), `dead` (white on dark red), `archived` (light gold), `mule` (light blue), `warn` (yellow). Gold pills for gold amounts (sheets, stash cards). Stash cards carry quality-coloured pills (Runes, Gems, Materials, Uniques, Sets, Runewords, Gold), each only when non-zero. Numbers go through `formatNumber` (separators of the interface language).

## 7. Screen layout

- **Header**: brown gradient, bottom border; logo and gold title, the tabs (muted, the active one gold, framed, `--panel-3` background), then on the right the statistics, ⟳ and ⚙. Under it, a full-width **banner** when needed: red (`#3a1714`) when the backend is unreachable, yellow (`#33280f`) when the saves folder is missing.
- **Tabs**: Characters, Items, *(item move)* Transfer, Backups, Scans; ⚙ Settings is a dialog. The tabs stay alive (`KeepAlive`): coming back to a tab finds it as it was left.
- **List and sheet**: when a sheet is open, the list moves to a 300 px column and the sheet takes the rest; the Shared stash view stacks its cards in one column as wide as the widest (230 px at least).
- **Character sheet**: class portrait 76 px at the top left, then name, level and badges, gold pills on their own line. Two columns: left the layout then the list of items, right the **item card**, level with the layout, which stays visible while scrolling. The card column is 360 px (300 px under 1200 px of width); the left column takes the width of the layout, at least 600 px when there is room.
- **Layout grids**: cells of **34 px** at most, down to 18 px on a narrow screen, then the panels wrap. Panels are laid out in columns: [equipment] [mercenary] [inventory + cube right below] [personal stash] on the sheet; in the Transfer tab the mercenary goes under the equipment. The cube is shown only for a character who owns a Horadric Cube, and never for a mule (user decision, 2026-12-11).
- **Item card** (`ItemTooltip`): the item image above the name, 28 px per cell (20 px in `compact` mode), or the pictogram of its category; name in the quality colour, properties, requirements (unmet ones in the game's red), then size, set and unique panels. The card of the Items tab has the same width; it is a framed block that only takes the height of its content.
- **Collapsible groups**: the list of a sheet is grouped by location; the belt is collapsed by default (and the equipment of a mule); the state is remembered (`localStorage`).
- **Histories** (Backups, Scans): paginated (20 / 50 / 100 per page, remembered), "21–40 of 57", each run expandable.
- *(item move)* **Transfer tab**: a help line, the selection bar, the **buffer panel** across the width, then two owner panels side by side, each with its owner list and its grids (34 px cells, fixed widths, wrapping). The buffer shows its items as **tiles** of 220 px side by side, wrapping over the width (image of 32 px, name in its quality colour, owner and place, ✕), at least 3 tiles high and scrolling inside past that; a column of 360 px always kept on its right shows the card of the clicked tile, or an invitation to click one (user decisions, 2026-12-12); the chosen tile takes the mark of the item shown in a list (warm background, gold-dim border). A later column on the right will show the card of an item clicked in a layout. An empty buffer is a single compact line (title and invitation).

## 8. Images and icons

- **Item images**: real images when the game has one (`assets/items/` runes, gems, materials; `assets/bases/` weapons, armour, misc; `assets/charms/`, `assets/jewelry/` with the variant of the item; `assets/uniques/` for the own image of uniques and set items), chosen by `itemTypeIcon(code, category, hints)`; otherwise a line **pictogram** per category (SVG, stroke 1.5, round caps, in the quality colour). Charm pictograms follow the charm's height (1, 2 or 3 cells).
- **Status icons** of an item (ethereal, sockets, skill tab, resistances with their %, the main stats of a charm…): small coloured pictograms with a value, one rule each in `itemBadges.ts`.
- **Class portraits** on the cards and the sheets, with the class abbreviation when there is no image.
- Decorative icons are `aria-hidden`; an icon-only button always has a `title` and an `aria-label`.

## 9. Dialogs, menus and messages

- **Dialogs** (`DialogHost`: confirmation, alert): over a backdrop, `z-index: 100`; the "Cancel" button is framed. *(item move)* The "Move to…" window sits under them (`z-index: 90`), so that the alert of a running game shows above it; a click on its backdrop closes it.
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
- *(item move)* **"Move to…" preview**: instead of text, the chosen place is drawn with the items already there and the arriving items outlined in cyan, placed one after the other; an arriving item can be dragged to another cell or slot; text remains only for warnings and refusals, each naming its item.
- Periodic refresh: the status and the current page of a history refresh every 5 s while their tab is shown; a form being typed is never overwritten.

## 11. Accessibility (`ENF-06`)

Keyboard navigation in the lists, keyboard-operable lists and menus, visible gold focus, error text contrast of at least 5.7:1, `title` and `aria-label` on icon-only buttons, `aria-pressed` on toggles (the buffer button), `aria-live` on the toasts.
