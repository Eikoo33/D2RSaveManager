# Interface design

[← Index](../../llm.md)

This document gathers the visual and interaction design of the web interface (`frontend/src/`) as it stands:

- palette and typography;
- buttons, panels, grids and their outlines;
- dialogs and messages;
- the recurring interaction patterns.

It is the reference to keep a new screen consistent with the others. The behaviour of each view and component is in [frontend.md](frontend.md). What the user must be able to do is in the [functional specification](../functional/functional-specification.md).

**Feature marks.** Some elements carry a mark in italics. The marks only locate them:

| Mark | Feature |
|---|---|
| *(item move)* | the item move (Transfer tab, buffer, "Move to…", pick checkboxes), delivered on 2026-12-13 |
| *(character statistics)*, or an increment `S…` | the character statistics, delivered with them |
| *(favourite lists)* | the favourite lists (Backlog task TASK-26) |
| *(mercenary information)* | the mercenary information |
| *(character sheet in tabs)* | the character sheet split into tabs |
| *(quests and waypoints)* | the Quests and Waypoints tab |
| *(skill trees)* | the Skills tab |

The short codes next to a mark (`9w`, `M16`, `T1`, `Q5`, `F2`…) are increments of a feature, kept to find them in the history.

## 1. Principles

- **A dark interface in the spirit of the game.** Dark brown backgrounds, warm borders, gold for what is active, item names in the colours of the game qualities.
- **One meaning per colour.** A colour is never reused for another meaning (section 4):

  | Colour | Meaning |
  |---|---|
  | gold | chosen / active |
  | blue | the item shown |
  | red | an unusable item, a footprint that does not fit, or an error |
  | cyan | the move buffer |
  | white | where a dragged item would land |
  | green | free room, or set items |

- **Shared styles, no local copy.** Colours are CSS variables of `style.css`. Error text, buttons, badges and quality colours are global classes. A component never redefines its own red, its own gold or its own button.
- **The game layout as reference.** Grids keep the size of the game: inventory 10×4, personal stash and shared stash tabs 10×10, Horadric Cube 3×4, equipment doll. Each item is shown at its real size and position.
- **Two languages everywhere.** Every text goes through i18n: `t()` for the interface, `tItem()` for an item card (in the item language). A layout must hold the French texts, which are longer. Labels stay on one line with `white-space: nowrap` where a wrap would break a button.

## 2. Palette

All colours are CSS variables of `:root` in `frontend/src/style.css`. The page declares `color-scheme: dark`.

### Backgrounds, borders and text

| Variable | Value | Use |
|---|---|---|
| `--bg` | `#0e0c0a` | page background, under two faint radial gradients: warm red at the top left, gold at the top right |
| `--panel` | `#16130f` | panels, text fields, lists |
| `--panel-2` | `#1e1914` | badges, `kbd` (keys), secondary blocks |
| `--panel-3` | `#272019` | buttons, active tab |
| `--border` | `#3a2f23` | ordinary borders, grid lines |
| `--border-strong` | `#5a4733` | button borders, active tab, scroll bars, rule between the two owner panels of the Transfer tab |
| `--text` | `#ece3d3` | text |
| `--muted` | `#a3967f` | secondary text, panel titles, `ghost` buttons |
| `--faint` | `#6f6453` | placeholders, faint text |

### Colours with a meaning

| Variable | Value | Meaning |
|---|---|---|
| `--gold` | `#d4ad62` | chosen / active |
| `--gold-dim` | `#8f7340` | border of a hovered button |
| `--red` | `#d9534a` | borders of what does not fit; the game's red. Never for error text |
| `--error` | `#ff6b5e` | text of an error message only |
| `--duplicate` | `#ff9a3c` | something duplicated |
| `--buffer` | `#4fc3d9` | *(item move)* the move buffer |
| `--footprint` | `#f4f1ea` | *(item move)* where a dragged item would land |
| `--unusable-bg` | `rgba(150, 18, 14, 0.62)` | an unusable item |
| `--selected` | `#4d8dff` | the item shown |
| `--blue` | `#6a8fd8` | secondary accent; a statistic raised by the items |
| `--q-set-bonus` | `#c7b377` | the bonus of a whole set |
| `--charm` | `#4a6fc4` | a source that is a charm |

Where each one is used:

- **`--gold`**:
  - the title, the active tab, the focus outline, the picked items;
  - *(character statistics)* a resistance at its maximum: `.capped` of `StatsPanel` (the statistics tables), semi-bold. It wins over the blue.
- **`--red`**:
  - borders: a footprint that does not fit;
  - the game's red: "Unidentified" on a card;
  - a requirement of a card that the given wearer does not meet: `.line.unmet` of `ItemTooltip` (the item card);
  - a statistic lowered by the items: `.lowered` of `StatsPanel`.
- **`--error`**: the text of an error message (`.error-text`). Its contrast is at least 5.7:1 on the panels (`ENF-06`).
- **`--duplicate`**:
  - *(TASK-49)* the duplicated identifier mark ⧉ (`DuplicateMark`);
  - *(TASK-50)* the badge of a character present in several folders (`HomonymBadge`).
- **`--buffer`** *(item move)*: everything related to the move buffer:
  - the buffer button when it is on;
  - the buffer mark;
  - the arriving items of the "Move to…" preview.
- **`--footprint`** *(item move)*:
  - the footprint of a dragged item where it would fit;
  - the frame of the buffer panel under a dragged item.
- **`--unusable-bg`** *(unusable items)*: the background of an item tile whose requirements its wearer does not meet (`.tile.unusable` of `ItemGrid` and `EquipmentDoll`), like the red background of the game.
  - It is kept on hover.
  - An unusable item that is also the item shown keeps this red background under the blue outline of `.sel`. The `.unusable` rule comes after `.sel`, with the same specificity.
  - Character sheet only (Overview, Character and Mercenary tabs), never in the Transfer tab.
- **`--selected`**: the item shown (selected, its card displayed) in a layout.
  - A 2 px outline of its tile (`.sel` of `ItemGrid` and `EquipmentDoll`), over a dark blue background `rgba(24, 40, 78, 0.9)`.
  - It is distinct from the gold of picked items, the cyan of the buffer and of arriving items, the white footprint and the red of unusable items.
  - It was red until 2026-12-16, which duplicated the unusable red background.
- **`--blue`**: a secondary accent. *(character statistics)* A statistic raised by the items: "With items" column of `StatsPanel`, like the blue of the game's character screen.
- **`--q-set-bonus`**: the bonus of a whole set, which depends on the number of pieces worn ("Tal Rasha's Wrappings (3 pieces)").
  - Used in the compositions: detail of a statistic, composition of a skill level, skills summary. Global class `.q-set-bonus`.
  - It is the game's gold: colour code `ÿc4` (the code the game puts in a text to switch to that colour) = rgb(199, 179, 119), with which the game writes these lines.
  - The own set bonus of an item stays set green (`q-set`), as in the game.
- **`--charm`** *(charm sources)*: the whole line (name and value) of a source that is a charm (small, large or grand charm, any quality) in a composition: detail of a statistic, composition of a skill level, item bonuses of the skills summary. Global class `.tone-charm`.
  - A **dark** blue, distinct from `--blue` (raised by items) and from the magic blue `--q-magic`.
  - Contrast: 4.2:1 on the tooltip background `rgba(8, 7, 6, 0.96)`, 3.9:1 on `--panel`, 3.6:1 on `--panel-2`.
  - In the same compositions, two other sources have their own tone:

    | Source | Class | Colour |
    |---|---|---|
    | Hellfire Torch | `.tone-torch` | orange, `--q-crafted` |
    | Annihilus | `.tone-annihilus` | yellow, `--q-rare` |

### Damage colours

*(mercenary information, M16)* One variable per damage type, as in the game:

| Variable | Value | Damage type |
|---|---|---|
| `--dmg-fire` | `#ff5a4a` | fire |
| `--dmg-cold` | `#6f8cff` | cold |
| `--dmg-lightning` | `#ffef5a` | lightning |
| `--dmg-poison` | `#3ee63e` | poison |
| `--dmg-magic` | `#ffa83a` | magic |

They colour:

- the value of a damage line of the mercenary, in the colour of its type (physical damage stays in `--text`);
- the element of a skill in its detail: "Type" row of `SkillDetails` (the detail of a chosen skill), 2026-12-15.

They never carry the meaning "raised" of `--blue`.

### Item qualities

Classes `.q-<quality>` of `style.css`, used for the names, the tile borders and the badges:

| Quality | Class | Colour |
|---|---|---|
| unique | `.q-unique` | `#c8b07a` |
| set | `.q-set` | `#4fd04f` |
| rare | `.q-rare` | `#f2e35a` |
| magic | `.q-magic` | `#8484ff` |
| crafted | `.q-crafted` | `#ffa53a` |
| tempered | `.q-tempered` | `#e08cff` |
| runeword | `.q-runeword` | `#c8b07a` |
| normal and superior | `.q-normal`, `.q-superior` | `#e6e6e6` |
| inferior | `.q-inferior` | `#8d8d8d` |

### Character classes

The name of a character is in the colour of its class, on the cards and in the title of the sheet. The class portrait has a border of that colour. The colours are `CLASS_COLOR` of `classIcons.ts` (one colour per class), read through `classColor` (the colour of a class id).

### Other fixed colours

| Colour | Where | Meaning |
|---|---|---|
| `#ffcc66` | text of a notice or of a `warn` badge | a warning (warnings stay yellow) |
| `#ffd98a` | text on the yellow banner | a warning |
| `#ffcc66` | ★ mark of a quest reward still to collect (*quests and waypoints, Q5*) | something to do in the game, never the gold of what is chosen |
| `#2f7a3a` dashed border, `rgba(24, 92, 38, 0.45)` background | free spots of a mule (dark green, dotted) | free room, distinct from the bright green of sets |
| `#ffb3ab`, `#ffd5d0` | text on a red background: banner "backend unreachable", error toast | the text stays light |
| `#9fd49a` | the detected git repository of the Backups settings, the outcome of a restore | a success: a soft green, paler than the green of sets |

## 3. Typography and general shapes

### Fonts

| Element | Style |
|---|---|
| text | `'Segoe UI', system-ui, …`, 14 px, line height 1.45 |
| titles (`h1`–`h3`) | serif `Georgia`, weight 600, letter spacing 0.02em |
| application title | gold, 19 px, next to the 32 px logo |
| *(favourite lists, TASK-26 F8a)* item names in a list (`.item-name`, global rule of `style.css`) | serif `Georgia`, weight 600 |
| panel titles (`.panel-title`, global rule of `style.css`) | 11.5 px, upper case, letter spacing 0.08em, `--muted`, 5 px below |
| keys (`kbd`) | monospace 11.5 px, framed, bottom border 2 px |

- **Item names in a list** are in Georgia 600 so that the colour of the quality reads: a unique is almost white, in a thin stroke. They are used in the rows of the Items tab, the entries of the Favourites sub-tab and of the favourites panel, and the results of the item search.
- **Panel titles** are global since T5 of the character sheet in tabs. The components only add their layout:
  - `CharacterLayout` (the item layout of an owner): a flex row for the I / II toggle;
  - `BufferPanel` (the buffer of the Transfer tab): no bottom margin in its head row.

  A count follows in parentheses: "Inventory (12)".

### Panels

`.panel` is a global rule of `style.css`:

- `--panel` background, 1 px `--border` border, radius `--radius` (8 px), padding 10 × 12.
- Every panel is framed:
  - the equipment, mercenary, inventory, cube and personal stash panels of `CharacterLayout` (character sheet and Transfer tab);
  - the statistics panels of the Character and Mercenary tabs of the sheet (T5);
  - the shared stash tabs of `OwnerPanel` (one owner of the Transfer tab);
  - the buffer panel and the card column of the Transfer tab.
- The frame takes `--panel-frame` (26 px: 2 × 12 padding + 2 × 1 border) of width. A width set from the content (cells of 34 px, card column of 360 px) adds `--panel-frame`, so that the cells keep their size.

### Radii and shadow

| Element | Radius |
|---|---|
| panels and toasts | 8 px (`--radius`) |
| dialogs | 10 px |
| buttons and fields | 6 px |
| grids | 4 px |
| tiles | 3 px |
| badges (pills) | 999 px |

What floats (toasts, dialogs, menus) has the shadow `--shadow` (`0 10px 30px rgba(0,0,0,0.5)`).

### Size variables

Besides the colours, `:root` (`style.css`) holds:

| Variable | Value | Use |
|---|---|---|
| `--radius` | 8 px | radius of panels and toasts |
| `--panel-frame` | 26 px | width taken by the frame of a panel |
| `--shadow` | `0 10px 30px rgba(0,0,0,0.5)` | shadow of what floats |
| `--list-min-height` | 200 px | minimum height of an item list on a sheet (section 7.1) |
| `--page-width` | 1180 px | width of the centred pages, `.centred-page` (section 7.8) |
| `--tile-width` / `--tile-height` / `--tile-gap` | 220 / 64 / 6 px | the item tiles of `.tile-grid` |

### Scrolling and empty lists

- Scrolling areas: class `.scroll` (thin scroll bar in `--border-strong`).
- An empty list shows a centred muted text (`.empty`).

## 4. Meaning of the outlines and marks

The same item can be shown, picked, in the buffer and dragged at the same time. Each state has its own mark, so they never hide each other.

### States of an item

| State | Mark | Where |
|---|---|---|
| Ordinary item | 1 px border in the colour of its quality (`currentColor`), dark background; hover lightens the background | `ItemGrid` (item grid), `EquipmentDoll` (equipment doll) |
| Item shown (selected, its card displayed) | **blue** outline in a layout, warm background in a list (details below) | sheets, layouts, Items tab |
| Ethereal item | tile at 70 % opacity | layouts |
| Hidden item of a grid, of the equipment or of a shared stash tab | a tile like any item (details below) | layouts |
| Cells taken by a hidden item that is not served (no record) | hatched cells, dashed border (`.hidden-cell`), tooltip "Miscellaneous item (not listed)" | layouts |
| Free spots of a size (mule room) | dark green dotted cells (`.spot`), shown while a size is hovered | character sheet of a mule |
| *(item move)* Item picked for a move | **gold** inset outline (`.picked`); gold border of its row | lists, layouts |
| *(TASK-49)* Duplicated identifier (`duplicateId`) | **orange** ⧉ mark (details below) | lists, layouts, buffer, Items tab |
| *(TASK-50)* Character present in several folders (`homonymFolders`) | **orange** badge "⧉ n copies" (details below) | character cards, character sheet |
| *(item move)* Item in the buffer | **cyan** inbox mark in the top right corner of its image (`BufferMark`), and on its banner (`×N` for a group of copies) | lists, layouts, Items tab |
| *(item move)* Arriving item in the "Move to…" preview | **cyan** 2 px outline (`.arriving`) | preview of the dialog |
| *(item move)* Item tile of the "Move to…" series | included, excluded or greyed (details below) | tiles of the dialog |
| *(item move)* Footprint of a dragged item | **white** 2 px frame (`--footprint`), **red** when it would not fit (details below) | every drag and drop: Transfer tab, "Move to…" preview |
| *(item move)* Buffer panel under a dragged item | frame outlined in **white** (details below) | Transfer tab |
| *(favourite lists, TASK-26)* Item in a favourite list (button) | the ★ of its row **full and gold** (`--gold`, `.star.on`); hollow ☆ in the muted colour of a `ghost` button otherwise; its tooltip names the lists | lists of the sheets, Items tab |
| *(favourite lists, TASK-26 F8b)* Item in a favourite list (mark) | **gold** ★ mark (details below) | lists, layouts, Items tab |
| *(favourite lists)* Entry of a list that holds the item asked by ★ | 1 px **gold** border of its line (`.entry.target`), while the lists are filtered on that item | Favourites sub-tab |
| *(favourite lists)* Entry not found in the saves | the whole line or tile at 50 % opacity (`.missing`), "Not found" under its name (details below) | Favourites sub-tab, favourites panel |

### Details of some marks

**Item shown.**

- In a layout: a **blue** 2 px outline of its tile (`.sel`, `--selected`, offset −1 px), on a dark blue background `rgba(24, 40, 78, 0.9)`.
- An unusable item keeps its red background (`--unusable-bg`) under the blue outline, so as not to duplicate the unusable red.
- In a list: a warm background `#2a2118` over the whole line, buffer button included. On the sheets the line also has a gold-dim border. In the Items tab it has a gold bar on the left.

**Hidden item.** A hidden item is a miscellaneous item (`RG-OBJ-01`: potion, tome, scroll, key, quiver…), neither listed nor counted.

- It is a tile like any item, with its image. An item without a game image has the pictogram of its category.
- It is selectable, draggable and pickable.
- It has no buffer button: hidden items have no row.

**Duplicated identifier** (`duplicateId`, two items with the same game identifier). The orange ⧉ mark is `DuplicateMark`, with `role="img"`. Its tooltip and label are the text `badge.duplicateId`. It is placed:

- after the name of its row;
- on the banner of its group of copies;
- in the top left corner of its image on layout and buffer tiles.

**Character present in several folders** (`homonymFolders`). The orange badge "⧉ n copies" is `HomonymBadge`:

- class `.badge.homonym`, colour and border `--duplicate`, `role="img"`;
- its tooltip is the text `badge.homonymFolders`, naming the other folders;
- its label is "{copies}. {also}";
- on a character card it comes among the badges, after the partial badge and before the item count;
- on the sheet header it is the last of the status badges.

**Item tiles of the "Move to…" series.**

| State | Look |
|---|---|
| included | ticked gold checkbox, 1 px **gold-dim** border |
| excluded | empty checkbox, 1 px **dashed** `--border` border, whole tile at 45 % opacity |
| greyed (included but refused or warned) | image and text in grey (`grayscale`, 60 % opacity); its reason underneath in its own colour: error text, or warning yellow |

**Footprint of a dragged item.**

- In a grid, a **white** 2 px frame (`--footprint`) on the cells the item would take. The hovered cell is its top left cell.
- The frame is **red** when the item would not fit: outside the grid, or over another item.
- On an equipment doll, the hovered slot is outlined in white. It is red when the slot is taken, or when the item does not fit that slot (`equipSlots`: the equipment slots that accept the item).

**Buffer panel under a dragged item.**

- While an item of a layout is dragged over the buffer panel, its frame is outlined in **white** (`--footprint`, 2 px: border colour plus a 1 px inset shadow, no change of size). It says that dropping the item there puts it in the buffer.
- The outline goes when the item leaves the panel, is dropped, or the drag ends.
- An entry dragged from the buffer itself does not outline it.

**Item in a favourite list (mark).** The gold ★ mark is `FavouriteMark`, with `role="img"`. Its tooltip and label are the text `favourite.in`, naming the lists. It is made like `BufferMark`:

- after the name of its row, after the buffer mark;
- on the banner of its group of copies: `★×N`, the copies in a list;
- in the **bottom right** corner of its image on layout tiles. The buffer mark is top right and ⧉ top left;
- none on the sheet of a backup (`readOnly`), which shows no buffer mark either.

**Entry not found in the saves.** Under its name, "Not found" is followed by " — last seen: owner · place" when a scan found it before (*TASK-26 F9*).

## 5. Buttons and controls

### Kinds of buttons

| Kind | Look | Used for |
|---|---|---|
| framed button (`button` of `style.css`) | `--panel-3` background, `--border-strong` border, gold-dim border on hover | every button that carries text |
| `small` | the compact version: padding 3×8 px, 12.5 px | compact buttons |
| `ghost` | transparent, muted, framed on hover | icon-only buttons |
| `primary` | brown-gold gradient, light text | the main action of a form or dialog |
| `danger` | dark red border, pink text | an action that removes something |
| `small buffer-toggle` (`BufferToggle`) | icon-only but framed | the buffer button *(item move)* |
| `a.button` | the frame of `button` | a link presented as a button |
| `button.link` | no frame, gold underline on hover | a button presented as a link |

### Rules

- **A button that carries text is framed.** A short label next to a field takes `white-space: nowrap`. The tests check that a text button never has the `ghost` class.
- **`ghost` is reserved for icon-only buttons**:
  - ✎ and 🗑 of the folders;
  - ✕ to close;
  - ⟳, ?, ⚙ and ⓘ of the header;
  - the I / II weapon-set toggle;
  - *(favourite lists, TASK-26)* ★ and + of an item row;
  - ✎ and the drawn bin of a favourite list (`small`);
  - ✕ that removes an entry from its list;
  - ✕ of the item filter;
  - ▸ / ▾ of the favourites panel (plain `ghost`, not `small`, so that it reads).
- **Exception: the buffer button** *(item move)*. `BufferToggle` is icon-only but **framed** (`small buffer-toggle`):
  - an 18 px inbox icon, about 28 px high;
  - grey when the item is not in the buffer;
  - icon and border cyan (`--buffer`) when it is, kept on hover.
- **A link presented as a button** (`a.button`, global rule of `style.css`, About window, A3 2026-12-13):
  - the same frame, hover, focus and `small` variant as `button`;
  - text colour `--text`, not underlined;
  - content inline (gap 6), so that an icon can follow the label.
- **A button presented as a link** (`button.link`, global rule of `style.css`, S6i 2026-12-15). It is used for the item names of the right column of the Skills tab. It is an exception to "a button that carries text is framed".
  - A real button: keyboard reachable, Enter and Space.
  - Neither frame nor background nor padding.
  - The font and colour of its text: muted, or the colour of a set line (set green, or the game's gold for a whole set).
  - On hover and keyboard focus, underlined in gold and the text turned `--gold`, as an owner name (`OwnerLink`).
  - No focus outline: the gold text and underline mark it.
- **Decorative icon.** A text button may start with a decorative SVG icon (`aria-hidden`), at the height of the neighbouring lists: "Select all" / "Unselect all" have a ticked and an empty box.
- **Titles of the item move buttons** *(item move)*. Every button of the item move interface has a native `title`: Transfer tab, buffer panel, selection bar, "Move to…" window.
  - It is a short sentence saying what happens: "Untick every selected item", "Remove every item from the buffer; the items stay in their saves"…
  - A button that can be disabled says why in its `title` while it is. Example: "Move" of "Move to…" says that a move is in progress, that the move stopped, or that no included item fits the destination.
  - An icon-only button's `title` is its action: "Close", "Remove from the buffer".

### States and fields

| Element | Look |
|---|---|
| disabled | 45 % opacity, default cursor |
| focus (`:focus-visible`) on buttons, fields and lists | 2 px gold outline |
| fields and native lists | `--panel` background, `--border` border, radius 6 px |

### Home-made lists and menus

- **Home-made lists** are used where a native `select` cannot draw the content: `SizeSelect` shows the shape of each item size. They have `role="listbox"` and are keyboard-operable (`ENF-06`).
- **Menus** are `ExportMenu` (export of the results) and *(favourite lists)* `FavouriteListMenu` (the favourite lists). They have `role="menu"`. They close on a second click, Escape, a click elsewhere or a choice.

## 6. Badges

Badges are pills `.badge`: 11.5 px, `--panel-2` background, `--border` border, muted text.

### Global variants (`style.css`)

| Variant | Look |
|---|---|
| `hc` | light red |
| `dead` | white on dark red |
| `archived` | light gold |
| `mule` | light blue |
| `warn` | yellow |

A badge that names an archive folder (`FolderBadge`) starts with the folder pictogram of the folder sidebar: 1em high, in the colour of its text, 4 px before the text.

### Variants scoped to their component

| Variant | Component | Use | Look |
|---|---|---|---|
| `homonym` | `HomonymBadge` | a character present in several folders (section 4) | `--duplicate` |
| `space` | `CharactersView` | free-room count of a mule card, with the item shape | light green on the dark green of the free spots |
| `copies` | Items tab | "N copies" of a group | gold on gold-dim |
| `trig` | `ScansView`, `BackupSettings` | trigger of a history row | see below |
| `new` | backup history | "new folder" of a backup run | soft green `#9fd49a` |
| `git` | backup history | git outcome of a backup run | soft green when committed or pushed, `--error` on an error |

Colours of a `trig` badge:

| Trigger | Colour |
|---|---|
| manual | gold |
| scheduled, daily | light blue `#9fc7e8` |
| live, game | warning yellow `#ffcc66` |

### Other pills

- Gold amounts are gold pills (sheets, stash cards).
- Stash cards carry quality-coloured pills: Runes, Gems, Materials, Uniques, Sets, Runewords, Gold. Each one is shown only when non-zero.
- Numbers go through `formatNumber` (`i18n.ts`), with the separators of the interface language.

## 7. Screen layout

What follows describes the disposition of each screen and recurring block as the templates and their styles draw it. Component names are in parentheses. Sizes are in px. "Left → right" and "top → bottom" give the order of the regions.

### Components named in this section

All are files of `frontend/src/components/`.

| Component | What it draws |
|---|---|
| `App` | the application frame: header, banner, tabs, toasts |
| `CharactersView` | the Characters tab: left menu, cards, sheet drawer |
| `FolderSidebar` | the left menu of the Characters tab: folders and sub-entries |
| `CharacterDetail` | the character sheet |
| `CharacterLayout` | the item layout of a character: equipment, mercenary, inventory, cube, personal stash |
| `EquipmentDoll` | an equipment doll (character or mercenary) |
| `ItemGrid` | a grid of items: inventory, cube, stash |
| `FreeSpacePanel` | the free-space strip of a mule |
| `CarryConflicts` | the carry-limit warnings of a character |
| `StatsPanel` | the statistics tables of the Character and Mercenary tabs |
| `StatSources` | the detail of a value by source (floating or laid in a column) |
| `MercenaryCard` | the identity card of the mercenary |
| `ExperienceBar` | a level and experience bar |
| `MercenaryAuras` | the Auras panel of the Mercenary tab |
| `SkillTreesPanel` | the Skills tab: the three trees and the skills from items |
| `SkillDetails`, `SkillsSummary` | the right column of the Skills tab: detail of a skill, summary |
| `QuestsPanel` | the Quests and Waypoints tab: the two tables |
| `QuestDetails` | the right column of the Quests tab: summary, detail, legend |
| `StashDetail` | the shared stash sheet |
| `ItemsView` | the Items tab |
| `SettingsDialog`, `AboutDialog` | the Settings dialog, the About window |
| `DialogHost` | the confirmation, alert and prompt dialogs |
| `ItemMoveDialog` | the "Move to…" window |
| `UpdateBanner` | the new version banner |
| `BackupView`, `BackupSettings`, `BackupRestore` | the Backups tab, its Settings and Restore sub-tabs |
| `ScansView` | the Scans tab |
| `HistoryPager` | the pager of a history |
| `TransferView` | the Transfer tab and its sub-tabs |
| `MoveView` | the Move sub-tab |
| `BufferPanel` | the buffer panel |
| `FavouritesPanel` | the favourites panel of the Move sub-tab |
| `OwnerPanel` | one owner of the Move sub-tab: its lists and its layout |
| `FavouritesView` | the Favourites sub-tab |
| `ItemTile` | the content of an item tile (buffer, favourites panel, "Move to…") |

The recurring blocks are described in section 7.9.

### 7.1 Application frame (`App`)

#### Whole page

The page is a column of the window height (`100vh`): header, banner (when needed), content.

- The content takes the rest of the height (`flex: 1`, `min-height: 0`).
- Each tab scrolls inside itself. The page never scrolls.

#### No content out of reach

*(S18)* Whatever the window height, every region whose content can exceed it is a scroll container with the thin `.scroll` bar (`--border-strong`):

- the left menu;
- the cards area;
- the character and stash sheets;
- the Items filters, list and preview;
- the Transfer, Backups and Scans tabs: each scrolls as a whole (for Backups, the panel under its sub-tab bar).

On a sheet, the item list keeps a minimum height (`--list-min-height`, 200 px, `style.css`) instead of collapsing to 0:

| Window | What happens |
|---|---|
| the statistics, the layout and this minimum do not fit | the **whole sheet scrolls** (`.detail.scroll`) and the list keeps its own scroll |
| tall enough | nothing changes: the list takes the rest of the height, the sheet does not scroll |

#### Header

Left → right, vertically centred, gap 16 (8 between lines), padding 10 × 18, bottom border, brown gradient:

1. **Brand**: 32 px logo, then the gold title (19 px), gap 10.
2. **Tabs** (12 px from the brand, gap 4): Characters, Items, *(item move)* Transfer, Backups, Scans.
   - Each tab is a button padded 6 × 14, muted and unframed.
   - The active one is gold, framed (`--border-strong`), on a `--panel-3` background.
3. A spacer pushes the rest to the right.
4. **Statistics** (12.5 px, muted).
5. The yellow **"game running"** badge, while the game runs.
6. **Four buttons**, all `ghost`:

   | Button | Action |
   |---|---|
   | ⟳ | rescan; its `title` gives the last and next scans |
   | ? | downloads the user guide as a PDF. It is a link `a.ghost`, drawn exactly like the ghost buttons, because it leads to a file rather than acting in the page |
   | ⚙ | settings |
   | ⓘ | about |

On a narrow window the header wraps (`flex-wrap`) instead of overflowing. The tabs, the statistics and the buttons go to the next line, and the tabs themselves wrap if needed.

#### Banner

Full width under the header, one line (padding 8 × 18, 13 px, gap 10):

| Banner | Background | Content |
|---|---|---|
| backend unreachable | red `#3a1714` | |
| saves folder missing | yellow `#33280f` | the path in `code`, and a small "Change" button that opens the settings |
| *(new version banner)* a newer version is published (`EF-ETAT-04`) | turquoise `#0f3236`, text `#8fe3dc` (9.3:1) | see below |

The new version banner (`UpdateBanner`) shows:

- the version;
- an underlined "Download" link (`#b5f0ea`, 10.9:1) to its GitHub release;
- at the right end, a ✕ (`ghost`, in the colour of the text) that ignores this version.

It comes after the red and yellow banners.

#### Content

- The five tabs are kept alive (`KeepAlive`): coming back to a tab finds it as it was left.
- The active tab is remembered (`localStorage`).
- A click on an owner name anywhere switches to Characters.

#### Toasts

- Fixed at the bottom right, 18 px from both edges.
- Stacked in a column (gap 8), 440 px wide at most, `z-index: 200`.
- Each toast is padded 10 × 14, radius 8, with a shadow.
- They slide up 8 px and fade in 0.2 s.

#### Dialogs

The Settings dialog, the About window and `DialogHost` are mounted at the end of the frame, above everything but the toasts (section 7.6).

### 7.2 Characters tab (`CharactersView`, `FolderSidebar`)

#### Columns

A CSS grid, full height:

| State | Columns |
|---|---|
| list alone | menu 240 · list `minmax(0, 1fr)` · (no sheet) |
| a character sheet open | menu 240 · list **300** · sheet `minmax(0, 1fr)` |
| Shared stash view with a stash sheet open | menu 240 · list `max-content` · sheet `minmax(0, 1fr)` |

There is no breakpoint: the menu stays 240 px and the list stays 300 px whatever the window width.

#### Left menu (`FolderSidebar`)

Top → bottom, padding 14 × 10, gap 8, right border, translucent panel background.

- It holds within the tab height. It scrolls on its own (`overflow-y: auto`, thin `.scroll` bar) when its entries exceed the window height (many folders, small window). The page never grows (S18).

Its content, top → bottom:

1. **Section title**: 11 px, upper case, faint.
2. **The folders**, one row each, gap 2 between rows. A row is padded 7 × 8, radius 6, gap 8. Left → right:
   1. 18 px icon: crossed swords for the active saves, a folder for an archive;
   2. label: takes the rest, ellipsis on one line;
   3. the fold chevron ▾: active saves only, turned −90° when folded;
   4. the character count (12 px, muted) at the right end. On an archive folder, hovering hides the count and shows ✎ and ✕ (`ghost small`) in its place.
3. **Sub-entries**, under the active saves, unless folded:
   - Played;
   - Mules, only when a mule pattern exists;
   - Shared stash, with 6 px below it.

   They are indented 22 px. "Folded" hides these sub-entries. The width of the menu never changes.
4. **The "New folder" button** (6 px above).
5. **A hint** (12 px, faint).

States of an entry:

| State | Look |
|---|---|
| current entry | warm background `#2e2419`, gold text |
| drop target | dashed gold border on a faint gold background |

#### List column (`main`)

Top → bottom:

1. **Toolbar**: one wrapping line (padding 14 18 8, gap 10, centred). Left → right:
   1. the title (h2, 20 px): folder, Played or Mules;
   2. the "invisible" badge, for an archive folder;
   3. a spacer;
   4. the filter field (search);
   5. the class list: gold border and text while it filters;
   6. `SizeSelect` (the item-size list): only when the shown folder holds mules and the view is not Played;
   7. the sort list, disabled while a size is chosen;
   8. **"Select all" / "Unselect all"**: a pair kept together, never split by the wrap. Text buttons padded 7 × 10, with a 14 px icon before the label. With a sheet open, the pair takes a line of its own under the filters, aligned left.
2. **Selection bar** (characters). It slides open (`max-height` 0 → 60 px, 0.18 s) as soon as one character is ticked.
   - Margin 0 × 18, padding 8 × 12, radius 8, warm background `#2a2118`, gold-dim border.
   - Left → right: "N selected", then `MoveMenu` (the "Move to…" / "Archive to…" list).
3. **Cards area**, the only part that scrolls (padding 10 18 24). In the active saves it has two sections, Played then Mules, each with an upper-case title and its count. There are 18 px between sections, and no title when only one kind is shown.
4. **Sheet column**: see below.

**Grid of cards**: `repeat(auto-fill, minmax(230px, 1fr))`, gap 10. One column (`minmax(0, 1fr)`) while a sheet is open.

**Character card**: left → right, padding 12, gap 12, radius 8, vertical gradient.

1. **Class portrait**, 44 px: radius 8, border in the class colour. When there is no image, the class abbreviation in a framed square.
2. **Info column**, top → bottom:
   - the name: Georgia 15.5 px, class colour, one line with ellipsis, 18 px kept on the right for the checkbox;
   - "class · level" (muted);
   - badges: wrapping, gap 4, 6 px above. In order: mule, free-room count with the item shape, HC (hardcore), dead, ladder, RotW (Reign of the Warlock, a save of game version 3), partial, item count;
   - the date (11.5 px, faint).
3. **Checkbox**, in the top right corner, 8 px from the edges. It is hidden at rest (see "Checkboxes shown on hover" in section 10).

States of a card:

| State | Look |
|---|---|
| hover | lifted by 1 px, with a shadow |
| ticked | gold border, warmer gradient |
| open | gold-dim inner ring |

**Shared stash view**:

- the toolbar holds only its title;
- the cards are in **one column as wide as the widest card, 230 px at least**, never truncating the name (no ellipsis);
- dashed border;
- a 30 px chest drawing instead of the portrait;
- badges: archive folder, partial, then the quality-coloured counts.

#### Sheet column (`aside.drawer`)

- Full height, left border, near-opaque background.
- `overflow: hidden`: the sheet scrolls inside itself, as a whole when it does not fit (S18).
- It slides in from 30 px on the right with a fade (0.18 s).
- It holds `CharacterDetail` or `StashDetail`.

**Closing.** On closing, the layout leaves its sheet mode at once, so the leaving drawer falls into the third (`auto`) column. It is held at `min(720px, 55vw)` while it slides out. Otherwise its content's max-content width (layout panels at 100vw) would crush the list.

### 7.3 Character sheet (`CharacterDetail`, `CharacterLayout`, `EquipmentDoll`, `ItemGrid`, `FreeSpacePanel`)

The sheet is a column of the drawer height (padding 16 × 18, gap 10). Top → bottom:

1. **Header** (below).
2. *(The action bar moved into the **Items** tab with T1 of the character sheet in tabs. See "Tabs" below.)*
3. The partial-read error line (`.error-text`), when the save was read partially. Then the **carry-limit warnings** (below).
4. **Files line** (12 px, faint): file names and date.
5. **Free-space strip** (below).
6. **Body** (below).

#### Header

Left → right, aligned to the top, gap 14:

1. **Class portrait**, 76 px: radius 10, 2 px border in the class colour, shadow. When there is no image, the abbreviation at 26 px.
2. **Title block** (takes the rest), top → bottom:
   - the name (h2, 22 px, class colour);
   - "class · level · game version" (muted);
   - a line of state badges (mule, hardcore, dead, ladder, archived in…), gap 6, wrapping, 8 px above;
   - the two **gold pills** (character, personal stash), on their own line.
3. ✕ (`ghost`) at the top right.

#### Carry-limit warnings

*(item move, 9ak)* `CarryConflicts`, `p.carry-conflict`.

- One line per game "carry1" group held several times in the inventory. A "carry1" group is the value of the `carry1` column of the game table `uniqueitems.txt`: the game lets a character carry only one unique of the same group.
- Warning yellow `#ffcc66`, a 3 px yellow bar on the left, padding-left 10, like the partial-move warning of "Move to…".
- Nothing when there is no conflict.

#### Free-space strip (`FreeSpacePanel`)

Mules only. In the **Overview** tab, above the grids, since T1.

- Full width, framed (radius 8, `--panel-2`), padding 8 × 10, 13 px.
- First wrapping line: "N free cells of M" in bold, then "Inventory a / b · Stash c / d" (muted).
- Second wrapping line: "Fits:" followed by one entry per item size (gap 12, 12 px). An entry shows:
  - the size drawn cell by cell (5 px cells);
  - "w×h";
  - the count in bold.
- A size that fits nowhere is at 45 % opacity.
- Hovering or focusing a size draws its free spots in the grids.

#### Body

A two-column grid that takes the remaining height, never less than its content (`flex: 1 0 auto`). The **tabs** are on the left. The item list of the Items tab keeps its minimum height (`--list-min-height`, 200 px). Below that, the whole sheet scrolls (S18).

**Columns** *(mercenary information, M5)*:

| Window width | Left column | Card column (right) | Gap |
|---|---|---|---|
| 1200 px and more | `minmax(0, 1fr)`: all the width the card column leaves | **360 px** | 32 |
| **under 1200 px** | the same | 300 px | 20 |

**Left column** *(character sheet in tabs, T1)*, top → bottom:

1. the tab bar;
2. the `MoveSelectionBar` (the bar of the picked items), right under it, whatever the tab;
3. the panel of the tab shown.

Without a layout (still loading), the list is alone in the left column.

**Card column.** It spans the whole height of the body, its top level with the tab bar. Its content is unchanged: card, size, set, unique panels, sticky.

#### Tabs

In the style of the header navigation tabs (`.tabs`, the active one gold, `.on`). Roles `role="tablist"` / `tab` / `tabpanel`.

| Tab (en / fr) | Absent when | Content |
|---|---|---|
| Overview / Vue globale | — | free-space strip of a mule, then the layout (T2) |
| Character / Personnage | — | level and experience bar, doll, statistics |
| Mercenary / Mercenaire | no mercenary | identity card, doll, statistics |
| Skills / Compétences | a mule | skill trees (below) |
| Quests and Waypoints / Quêtes et points de passage | a mule | quests and waypoints (below) |
| Items / Objets | — | action bar, then the item list |

- The sheet always opens on **Overview**, also when another character is opened. The tab is not remembered.
- A Mercenary tab that disappears falls back on Overview.
- An item asked for by another view (`focus`) opens the Items tab to show its row.
- The selection and the weapon set are shared by the tabs.
- The collapsible "Equipment and statistics" and "Layout" blocks of before are gone (T1).

**Overview** (T2):

- the free-space strip of a mule;
- then three columns, as the owner layout of the Transfer tab:
  1. the equipment doll of the character (weapon sets I / II), with the doll of the mercenary right below it (no doll for a mule);
  2. the inventory, with the cube below it;
  3. the personal stash.
- On one row, no empty band, wrapping on a narrow window.

**Character**:

- its level and experience bar at the top, as on the mercenary card and at its width (460 px at most). Absent when the experience is unknown (X2);
- then its doll and its statistics.

**Mercenary**: its identity card, its doll and its statistics. There is no repeated "Character" / "Mercenary" title: the tab names them.

**Items**:

- the action bar: "Restore" for an archived character, `MoveMenu`, then the filter field, taking the rest, 160 px at least;
- then the list, which takes the rest of the height (`flex: 1 0 var(--list-min-height)`);
- ↑ / ↓ move through it when the focus is in this tab.

#### Layout panels

`CharacterLayout`, in the Overview tab since T1. The collapsible "Layout" title is gone. The `MoveSelectionBar` *(item move)* is now under the tab bar.

**Panels in columns.** Flex, wrapping, aligned to the top. Gap 12 between rows of columns, 16 between columns, 10 px below.

| Where | Column order |
|---|---|
| sheet | [equipment] [mercenary] [inventory, then the Horadric Cube right below] [personal stash] |
| Transfer tab (`movable`) | [equipment, then the mercenary right below] [inventory + cube] [personal stash] |

Which panels appear:

| Panel | When |
|---|---|
| equipment, mercenary | on the sheet, never for a mule (`hide-equipment`) |
| equipment | in the Transfer tab, never for a mule |
| mercenary | when the character has a mercenary or mercenary items. In the Transfer tab, a mule's mercenary (when it has one) stays alone in the first column (9al) |
| cube | only for a non-mule character who owns a Horadric Cube (item code `box`), in the inventory or the personal stash |

**Panels inside a column.** Each panel is framed (`.panel`, section 3). Inside a column the panels stack (gap 12).

- The first panel gives the column its width.
- The following ones take their share of its content, frame excluded: `calc((100% − --panel-frame) × cols / first panel cols + --panel-frame)`.
- So the cube (3 columns) has 30 % of the inventory's content width, and both have the same cell size.

**Cell size.** Cells are **34 px at most and 18 px at least**, the same in every column, Layout grids and dolls alike.

- On the sheet, each column starts from the width of the panel frame (`flex-basis: var(--panel-frame)`). It grows in proportion to its number of cell columns (`flex-grow: cols`), between `cols × 18` px and `cols × max` px wide, plus the frame.
- Past 18 px the columns wrap to the next line.
- 64 px Layout cells were tried and dropped, on 2026-12-14: too big, the item list was pushed out of reach.
- In the Transfer tab, the columns have a fixed width of `cols × 34` px plus the frame, and wrap without shrinking.
- The Layout columns reach their 34 px width by themselves: the left column of the body has a width of its own.
- The dolls of the wearer blocks force their ideal width (`width: 100vw` on `.column`, whose `flex-basis` is fixed), so that their `max-content` is the 34 px width.

**Panel title.** 11.5 px, upper case, muted, 5 px below, followed by the count in parentheses. The equipment title carries the **I / II** weapon-set toggle on its right end, only when a secondary weapon exists: `ghost small`, 1 × 8 px, the active one gold.

**Equipment doll** (`EquipmentDoll`). A grid of **8 × 7** square cells, gap 3 px. The height follows the width through `aspect-ratio`. The slots, left → right as in the game:

| Slot | Size | Place |
|---|---|---|
| right hand | 2 × 4 | columns 1–2, rows 2–5 |
| head | 2 × 2 | top centre |
| amulet | 1 × 1 | |
| torso | 2 × 3 | |
| left hand | 2 × 4 | columns 7–8 |
| gloves | 2 × 2 | bottom rows |
| ring | | bottom rows |
| belt | 2 × 1 | bottom rows |
| ring | | bottom rows |
| boots | 2 × 2 | bottom rows |

- The **mercenary** doll is **6 × 5**: weapon 2 × 4, head 2 × 2 above torso 2 × 3, shield 2 × 4.
- It falls back to the full 8 × 7 doll when the mercenary holds an item outside these four slots.
- Each slot is framed (radius 4).
- The item tile keeps its inventory size inside the slot (a 1 × 3 weapon in a 2 × 4 hand slot), centred, never larger than the slot.

**Grids** (`ItemGrid`):

| Grid | Size |
|---|---|
| inventory | **10 × 4** |
| cube | **3 × 4** |
| personal stash | **10 × 10** |

- Square cells (`aspect-ratio`), gap 1 px, grid lines drawn by the background, framed (radius 4).
- Each item is a tile placed at its position and spanning its size.
- The tile picture fits inside: a pictogram is 80 % of the tile, 26 px at most.
- A potion of a character's grid is a tile like the others, with its image. The cells of a potion that is not served stay hatched.
- Hidden potion cells, free spots, the drag footprint and the marks are layered in the same grid (section 4).

#### Item list

In the Items tab since T1, under the action bar. It scrolls, with 12 px right padding, so that the scroll bar never touches the buffer button.

**Groups** by location:

- Each **group title** is a full-width button: 10 px chevron (turned −90° when collapsed), upper-case label (11.5 px, muted), count in parentheses.
- 12 px between groups.
- The collapsed state is remembered. The belt is collapsed by default, and so is the equipment of a mule.

**Row.** Left → right, gap 4, padding 0 × 4, 1 px transparent border, radius 6:

1. the pick checkbox (16 px), or an empty 16 px place, so that rows stay aligned when the item cannot be picked;
2. the item button. It takes the rest: padding 5 × 8, gap 8, no border nor background of its own. It holds:
   - a 26 px type icon;
   - a text column: the name in its quality colour, followed by the `BufferMark` and *(favourite lists)* the `FavouriteMark`. Under it, at 12 px faint, the base name or category, and for an equipped item " · slot";
   - `ItemBadges` (the status icons) on the right: 45 % of the row at most, wrapping;
3. the `BufferToggle` *(item move)*.

**States of the row.** The **whole row** carries the states (increment 9w). Checkbox and buffer button are inside the highlighted line.

| State | Look |
|---|---|
| hover | `--panel-3` background |
| shown item | `#2a2118` background, gold-dim border |
| picked item | gold border (it wins over gold-dim) |

#### Character tab

Since T1 of the character sheet in tabs, the Character and Mercenary blocks below are the content of their tabs, without their block title nor the collapsible "Equipment and statistics" title. Its layout came in steps:

| Step | Change to the Character tab |
|---|---|
| T3 | two rows (below) |
| T4 | statistics columns of fixed width (below) |
| X2 (2026-12-14) | the level and experience bar at the top (below) |
| T5 | each statistics column framed (below) |

**Two rows** (T3):

1. First row: its doll with the I / II toggle on the left, its main statistics next to it.
2. Second row, across the whole width of the tab and 12 px below: Resistances and Others side by side. They go one under the other on a narrow tab, never a horizontal scroll.

A mule has no doll and keeps both rows.

**Fixed widths** (T4):

- The statistics columns have a fixed width, left-aligned and never stretched, so that the "Base" / "With items" values stay close to their labels on a wide window.
- A column only shrinks below its width when the tab itself is narrower than it.
- The Mercenary tab is unchanged.

Widths of the statistics columns (T4), with the gaps of the grid (16 px between columns, 12 px between rows):

| Column | Width |
|---|---|
| Statistics | 340 px |
| Resistances | 440 px |
| Others | 340 px |

**Level and experience bar** (X2). Drawn exactly as on the mercenary card, at the same width (460 px at most):

- "Level 90";
- the 6 px bar;
- "Experience: 96,746,406 (28%)";
- full bar and "(max level)" at level 99.

**Framed statistics** (T5). Each statistics column of the Character and Mercenary tabs is a framed panel exactly like the equipment panel next to it (`.panel`).

- Its title is inside the frame, in the panel-title style (11.5 px, upper case, `--muted`), instead of the former small `--faint` 10.5 px subtitle.
- It is aligned at the top with the equipment panel.
- The widths above include the frame. The Mercenary column keeps its width rules.

#### Wearer blocks

*(mercenary information)* This describes the block of before the tabs. The statistics block below became "Equipment and statistics":

- a **Character** block: its doll, then two sub-columns, Statistics with Resistances 12 px below it, then Others (M14, to save room);
- a **Mercenary** block: identity card, its doll, then its statistics.

The two blocks were stacked, or side by side (3 fr / 2 fr) once the block was 1000 px wide. Inside each block, the doll and the statistics wrap. The Layout block kept only the inventory + cube and the personal stash columns.

#### Mercenary card

`MercenaryCard`, 460 px wide at most, so that the experience bar stays close to its labels. Top → bottom:

1. **Name** in gold (17 px), with the `dead` badge pill when dead, as on the character header.
2. **"Desert Mercenary · Act 2 · Hell"**: the hire difficulty at its end (M12).
3. **Variant skill**:
   - its icon: 32 px, 1 px `--border` border, radius 4, centred on the line;
   - the variant name as the tooltip of the icon (M8);
   - then the level of that skill with its items: "lvl 20", in `--text`, in `--blue` when the items raise it, `help` cursor;
   - hovering the level opens the detail block of the statistics (`StatSources`), aligned on its left edge, since the level sits near the left of the card (M10);
   - "Prayer lvl 20" as text when the skill has no image;
   - the line is absent without variant nor level.
4. **"Level 94"** (13 px).
5. **Experience bar**, 6 px: a pill, `--panel-2` background, `--border` border, filled in `--gold-dim`. Under it, at 12 px in tabular figures, "Experience: 1,250,000 (50%)". Full bar and "(max level)" at the maximum level.

**Statistics of the mercenary.** Since 2026-12-16, they are laid out as the character's:

- Statistics (with its defense and damages) next to the doll;
- then Resistances and Others on a second row;
- the same fixed widths (340, 440, 340 px);
- the Auras panel below both, never past the right edge of the panels above.

The description of the four sub-columns under "Statistics" below dates from before this change: the mercenary sub-column is now in the Mercenary block.

#### Defense and damage of the mercenary

*(M16)* A small table without header (`table.stats.combat`), between its main statistics and its resistances, with the column widths of the statistics.

**Rows:**

- "Defense", with Base and With items (blue when raised).
- **One** "Damage" row, grouped, not separated by type (M17):
  - the total of every type, "min–max", spanning both value columns;
  - in the colour of its largest elemental part (fire, cold, lightning or poison), as the game shows it (M20). Example: Zanarhi's 591–3048 in poison green;
  - in the normal text colour without an elemental part.

How the largest elemental part is chosen:

- by its average;
- poison by its total;
- the first of the order fire, cold, lightning, poison on a tie;
- magic is not elemental.

**Hovering the defense** opens the detail block of the statistics.

**Hovering the damage** opens the same block, in two value columns with "Min" and "Max" headers (M21):

- For each type, a section title row: its name ("Physical damage", "Fire damage", "Poison damage (5 s)": the length of the poison is in its name), its minimum in the Min column and its maximum in the Max column, in the colour of its type (`--dmg-*`).
- Only the physical section lists its source lines under it: base, items, set bonuses, enhanced damage, strength / dexterity bonus, rounding. The other types show their title row alone (M21): an item repeated under each type, Insight three times, was confusing.
- The title rows are semi-bold (M22).
- The physical source lines are indented 14 px, their label in `--muted`, their values in the normal text colour, so that they read as belonging to it (M22). A set bonus keeps its colour: set green, or the game's gold.
- A final Total of every type.

#### Statistics

*(Since T1, the statistics are in the Character and Mercenary tabs. Nothing is collapsible any more.)*

*(character statistics, S6a, S6c, S6d)* Before the tabs, the statistics were one collapsible "Statistics" block:

- its title styled as the group titles;
- folded by default for a mule;
- on the first row of the body, **above the layout** (in the left column only since M5);
- not sticky.

**Four sub-columns.** Unfolded, the block held **four sub-columns** side by side: Statistics, Resistances, Others, Mercenary (level N).

- Each had a small title: 10.5 px, upper case, `--faint`, letter spacing 0.08 em (the group title, smaller and quieter).
- Grid `repeat(auto-fit, minmax(230px, 1fr))`, gap 12 px between rows and 16 px between columns, no separator.
- The four sub-columns stay on **one line down to a block of 968 px** (4 × 230 + 3 × 16), labels wrapping onto two lines. A wrapped mercenary column made the block too tall at 1600 × 1000.
- They wrap only on a narrower window, never a horizontal scroll.
- The block has `contain: inline-size`, so that it takes the width of the body columns without widening them.
- The mercenary column is absent without a mercenary. The three others then share the width.
- The mercenary column stacked its three tables until 2026-12-16, when it took the three panels of the character. The stacked mode of `StatsPanel` was then removed.

**The three tables.** The character's three tables each take one sub-column. In order: main statistics, resistances, then speeds, find and reductions.

- 12.5 px, tabular figures, full width of their sub-column.
- The Others table has no "Base" column, its base being always 0 (S17). It shows only the label and the "With items" value, under its own "With items" header. It shows a faint `—` when every row is 0.

**Main statistics and Others tables:**

- labels on the left;
- "Base" (muted) and "With items" columns, right-aligned. The character's Others table has "With items" only. The mercenary's keeps both;
- headers 11 px, muted;
- a fixed layout (each value column 24 % of the width), so that their columns line up.

**Resistances table** (6 px above and below):

- one column per difficulty, Normal / Nightmare / Hell (headers 11 px, muted), no difficulty switch;
- each cell reads "with items (base)", `-48 (-100)`, without the percent sign. The base in parentheses is 11 px and muted;
- padding 2 px on its labels and cells. The narrowest French table is 226 px, with `-110 (-100)` on a line;
- under each label, on its own line, the maximum resistance, faint, 11 px (`max 75%`);
- the label may wrap, the cells never do: it stays readable in a narrow sub-column.

**Colours of a value:**

| Value | Colour |
|---|---|
| raised by the items | `--blue` |
| lowered by the items | `--red` |
| a resistance at its maximum | `--gold`, semi-bold |

For a resistance, the colour applies to the "with items" value only.

#### Detail of a value

*(S10)* `StatSources`. A "with items" value that has a detail by source shows the `help` cursor. Hovering it opens a small floating block right under the value, aligned on its right edge.

**Placement**: absolute in the cell, `z-index: 20`, 2 px below.

**Look**:

- the frame of `ItemTooltip`: near-black `rgba(8, 7, 6, 0.96)` background, `--border-strong` border, radius 8, shadow, as what floats;
- a compact padding of 6 × 10;
- text in `--text` (not the blue / red of the value), 12.5 px, tabular figures.

**Rows**, one line per row: the label on the left, the signed value right-aligned, 16 px between them, no wrap.

| Row | Colour |
|---|---|
| own set bonus | set green (`q-set`) |
| whole set | the game's gold (`q-set-bonus`, `--q-set-bonus`, the game's `ÿc4`) |
| a charm source (whole row) | dark blue (`--charm`) |
| the Hellfire Torch | orange |
| Annihilus | yellow |
| last row "Total" | semi-bold, under a 1 px `--border` rule |

The same rows have the same colours in the skill compositions and the skills summary.

**Behaviour:**

- The block does not take the mouse (`pointer-events: none`), so it never hides the neighbouring values.
- It disappears when the mouse leaves the value.
- The application had no hover-tooltip pattern besides the native `title`, which cannot hold a table: this block is the first one.

#### Auras of the mercenary

*(mercenary auras, 2026-12-16)* `MercenaryAuras`. On the Mercenary tab, a framed panel like the statistics panels, titled "Auras" (`.panel-title`).

**Place:**

- **below the rows of the doll and the statistics**: since 2026-12-16, below the second row (Resistances and Others), 12 px under them;
- from the left edge of the doll to the right edge of the statistics panels, and never past it. On a wide tab the free space stays empty on its right. When the statistics wrap under the doll, it is no wider than them;
- absent when the mercenary has no item aura.

**One line per aura:**

- its skill icon, as the variant icon of the card;
- its name;
- its level, "lvl 12", in `--blue` (a level given by items);
- under the name, aligned with it (38 px), the names of the items that give it, comma-separated. Each is a `button.link` (gold and underlined on hover / focus) that selects the item and shows its card in the right column.

**Choice:**

- The icon (or the name, without an image) is a `button.pick` (`aria-pressed`).
- The chosen aura is `.selected`: gold frame and glow, as a chosen skill of `SkillTreesPanel`, its name in gold.
- Its detail in the right column is `SkillDetails`.

#### Skills tab

*(skill trees, S6, 2026-12-15)* `SkillTreesPanel`. Labelled "Skills" / "Compétences", between Mercenary and Quests and Waypoints. Not offered for a mule.

**Weapon-set toggle.** Above the trees, the I / II weapon-set toggle of the equipment doll: the same buttons, the shown set in `--gold` with a `--gold-dim` border, shared with the other tabs.

- It is **right-aligned on the right edge of the block of trees** (S6e), above the last tree of the first row, whatever the width. Aligned on the right edge of the tab, it sat far from the trees on a wide window.
- The toggle and the trees share a block as wide as the trees (`width: fit-content`).
- Container queries on the tab cap this block to the width of the trees that fit on one row. Otherwise a block whose trees wrap would take the whole width of the tab:

  | Trees on one row | Width of the block |
  |---|---|
  | three | 686 px |
  | two | 452 px |
  | one | 218 px |

  A tree is 218 px (its width fixed by `width: min-content`), gap 16.
- The list of skills from items stays outside this block.

**The three trees side by side, as in the game.**

- Each tree is a framed `.panel`, of fixed width. Its panel title, centred, is the tree name.
- Each is a grid of 3 columns of 64 px × 6 rows of 84 px.
- They wrap onto several lines when the tab is narrower than the three (about 690 px), like the tables of the Quests tab (`flex-wrap`, gap 16).

Why rows of 84 px:

| Row height | Result |
|---|---|
| 72 px | a cell's 58 px (40 px icon, 2 px gap, 16 px level square) left only about 14 px of visible arrow down to the next row: too tight |
| 96 px (S6b) | stretched the trees too far down |
| 84 px | leaves about 26 px |

#### A skill in a tree

**Icon.** 40 px, 1 px `--border` frame, 4 px radius, `--panel-2` behind, 4 px from the top of its cell. The name is in the `title`. Without an image, the skill name is written small (9 px, muted) in the same frame.

**States of the icon:**

| State | Look |
|---|---|
| level 0 in the shown set | dimmed: partly greyed and darkened (`brightness(0.45)`), like an unlearned skill in the game. Never transparent, so that the arrows stay hidden under it |
| level **only from items** (no point invested, level above 0 in the shown set) | icon **half-dimmed** (`grayscale(0.35) brightness(0.72)`, between the normal icon and the level-0 state); level square **dashed**, blue number kept |

**Arrows** *(S6b)*:

- One straight line (2 px, `--gold-dim`, small arrowhead) from the **centre** of each prerequisite's icon to the **edge** of the skill's icon.
- Drawn under the icons: the SVG comes first, and the positioned skill cells are painted over it. So the line seems to come out of the prerequisite's icon.
- The end point is where the centre-to-centre segment enters the 40 px square of the skill's icon, so the head stays visible.
- A prerequisite on the same row gives a horizontal arrow, one above a vertical arrow, otherwise a diagonal.
- An arrow towards a skill with no point invested is **grey** (`--faint`, line and arrowhead, S8), even when items give that skill a level. So the arrows leading to skills the character has not learned fade.
- The colour does not depend on the I / II toggle. An arrow towards a skill with points invested keeps `--gold-dim`.

**Level**, under the icon *(S6b)*:

- 13 px, semi-bold, tabular figures;
- in a **small square in the interface colours**: opaque `--panel-3` background, 1 px `--gold-dim` frame, 3 px radius, 16 px high and at least 16 px wide, the number centred, 11 px. So the square has the same size for 1 or 2 digits. It replaced a light grey square judged too big and out of the theme;
- painted over the arrows, so that an arrow passes behind it.

| Level | Shown |
|---|---|
| 0 | nothing, as in the game |
| equal to the points invested | `--text` |
| raised by items | **`--blue`**: the colour of a raised value of the statistics and of the mercenary's skill level |

In the list of skills from items, the level keeps `--text` / `--blue`, with no square.

**Tooltip.** Hovering or focusing a level (help cursor, focusable) shows its composition with `StatSources`, the detail of the statistics:

- one line per source: Base for the points invested, each item, an own set bonus in set green, a whole set in the game's gold;
- then the total.

Where it is anchored (S6b):

| Column of the skill | Anchor |
|---|---|
| first | the left edge of the level |
| last | the right edge of the level |
| other | centred under the level |

Centred, it went past the edge of the tab, whose column scrolls and cut it.

#### Skills from items

A frame below the three tree frames, inside the block of the trees. So it has its width and follows the same container layout: stacked under the trees when they wrap.

- In the style of a tree frame (`panel`, title centred): "Skills from items" / « Compétences des objets ».
- Shown only when items give skills outside the class with a level for the shown weapon set.
- A skill whose level is 0 in the shown set (given only by an item of the other set) is not shown at all.
- The frame disappears when none is left. The I / II toggle updates it.

**A cell.** Each skill is drawn like a tree cell (64 px wide):

- its 40 px icon;
- its level in the same small square: blue, dashed since no point is invested in it, with the same tooltip;
- then its name under the square (10 px, `--muted`, gold when chosen), there being no tree position to recognise it;
- no arrows.

**An aura given by an item** is a cell of the same frame, at the aura level. Under its name, the mention "Aura" / « Aura » (9 px, small capitals, `--faint`, interface language). A skill given both as a skill and as an aura shows two cells.

A skill chosen then hidden by the toggle keeps its detail in the right column.

**Rows.** The cells are laid out in rows of 10, 6 or 3: the width of one, two or three rows of trees. The tooltip is anchored left in the first cell of a row, right in the last, centred otherwise, as in a tree.

#### Chosen skill

*(S6c)*

- The icon of a skill (in a tree or in the frame of skills from items) is a frameless, backgroundless button. The icon is the visual. Hovered, its frame turns `--gold-dim`. It has the focus outline of the buttons.
- The chosen skill, detailed in the right column, has its icon framed in `--gold` with a 1 px `--gold` halo: the gold accent of a chosen quest. In the list of skills from items, its name is also in `--gold`.
- Clicking it again, or "Close", gives the column back to the summary of the skills.

#### Quests tab

*(quests and waypoints, Q5, 2026-12-15)* `QuestsPanel`. Labelled "Quests and Waypoints" / "Quêtes et points de passage" (Q9). It is the longest label of the tab bar, which wraps onto a second line when the column is too narrow, unchanged.

**Two tables**: the quests, then the waypoints.

- Side by side when the tab is wide enough for both, stacked otherwise (Q7). CSS only, `flex-wrap` on the panel, so it follows the width of the tab, not the window. The tab shares the sheet with the item card.
- Each table is `flex: 1 1 calc(340px + var(--panel-frame))`, at most `620px + var(--panel-frame)` wide, gap 16.
- Side by side from 748 px of tab: about a 1720 px window with the character list open. Stacked below.
- Both tables always have the same width.

History of the base width:

| Increments | Base width |
|---|---|
| before Q10 | 340 px |
| Q10 to Q13 | 360 px |
| from Q13, with the narrower difficulty columns | 340 px |

At the threshold, the name column keeps 148 px, and no quest or waypoint name, French or English, takes more than two lines. At a 1800 px window (tab of about 828 px), the name column has 188 px.

**Frame** (Q10). Each table is framed like the panels of the sheet. The look of `.panel` is rewritten on the `table` itself:

- `--panel` background, 1 px `--border` border, `--radius` radius, padding 10 × 12;
- `border-collapse: separate` with no spacing, since a collapsed table loses its radius;
- the column headers and the act titles are inside the frame.

**Inside**, the tables keep the style of the statistics tables:

- 12.5 px, padding 2 × 4, `table-layout: fixed`;
- header 11 px, muted;
- first header upper case with letter spacing, left aligned;
- difficulty headers centred.

**Difficulty columns** (Q13). They are 64 px wide each (18 % before Q13):

- the width of their widest content, the header "Cauchemar" (55 px at 11 px, "Nightmare" 52 px), ahead of the mark "✔ ★" (26 px), plus the padding;
- a fixed width lines them up from one table to the other;
- the name column takes the rest.

**Act title row.** Each act opens with a title row: Georgia, `--gold`, 10 px above, 1 px `--border` rule below. "Act I" … "Act V".

**Quest row:**

- a 36 px quest icon, 6 px before the name (Q10). It was chosen among 32, 36 and 48 px. It was 24 px before;
- a name too long for its column wraps onto a second line, never cut (Q13). Before, it was cut with an ellipsis;
- the icon sits in the left padding of the name cell (46 px: 4 + 36 + 6, absolute position, vertically centred), so it stays beside the name on both lines;
- a quest row is at least 40 px high;
- then one centred cell per difficulty:

  | Mark | Meaning | Colour |
  |---|---|---|
  | **✔** | done | `--text` |
  | **◐** | started | `--muted` |
  | nothing | not started | |
  | **★**, 4 px after the mark | a reward still to collect | the notice yellow `#ffcc66` |

- Every mark carries its meaning in words, in a `title` (help cursor) and an `aria-label` (`role="img"`).

**Waypoint row:** the name (it wraps the same way), then ✔ (`--text`) for an active waypoint, nothing otherwise.

**Hover and choice:**

- Hovered rows (not the act titles) take the `--panel-3` background.
- Quest rows are clickable (pointer cursor, focusable).
- The chosen quest keeps the `--panel-3` background, with a 2 px `--gold` edge on the left of its first cell (gold: selected, Q11).

Without quests read: a muted line.

#### Right column of the Quests tab

*(Q11: summary + detail on click)* `QuestDetails`, instead of the item card.

**Summary** (nothing chosen): two framed panels (`.panel`, gap 10), titled "Rewards to collect" then "Unfinished quests" (panel titles).

- In each, one block per difficulty that has something, under a small Georgia `--gold` title (12.5 px), like the act titles.
- Reward line: ★ in the notice yellow `#ffcc66`, the quest name, and the reward label under it (11.5 px, muted, indented 16 px).
- Unfinished line: ◐ started or ○ not started (muted, `title` in words), then the name.
- A difficulty never started (no quest started nor done) holds one muted line, "27 quests not started", rather than 27 lines.
- A panel with nothing to show holds a muted line: "All rewards have been collected", "All quests are completed".

**Detail** (a quest chosen): one framed panel, top → bottom:

1. the small framed button "← Summary". A click on the chosen row does the same;
2. the quest icon at 64 px, next to its name (Georgia 16 px, `--gold`) and its act (muted);
3. what the quest gives (13 px);
4. one row per difficulty: the difficulty (muted, 30 %), then the state in words, then " · " and the reward to collect. Rows are separated by 1 px `--border` rules.

**Legend** *(Q12)*. Below the summary and below the detail alike (gap 10), on the right, a third framed panel (`.panel`), titled "Legend" / "Légende" (panel title, like the summary panels). One line per mark, each mark in its colour of the tables, the label muted:

| Mark | Colour | Label |
|---|---|---|
| **✔** | `--text` | "Completed (waypoint: activated)" |
| **◐** | `--muted` | "Started" |
| **○** | `--muted` | "Not started" |
| **★** | notice yellow `#ffcc66` | "Reward to collect" |

- The tables show nothing for "not started". The legend uses the ○ of the summary, so the mark it explains is the one the column shows.
- The marks are decorative there: no `title`, default cursor, hidden from screen readers. The text says it.
- Not shown without quests read.

#### Right column of the Skills tab

*(S6c: clicking a skill shows information on its level in the right column)* `SkillDetails` (detail of a skill), `SkillsSummary` (summary). Never the item card on this tab (S6g).

**Summary** (no skill chosen, S6g). It is built like the summary of the quests:

1. The muted invitation "Click a skill to see the detail of its level." (12.5 px).
2. Two framed panels (`.panel`, gap 10), under panel titles:
   - **"Points invested" / « Points investis »**: one row per tree (its name, then its points right-aligned in tabular figures), then a semi-bold "Total" row;
   - **"Skill bonuses from items, weapon set I" / « Bonus de compétences des objets, jeu d'armes I »**: one row per bonus of the shown set, or a muted line "No skill bonus from items." when there is none.

A bonus row shows the bonus ("+2 to All Skills", "+1 to Sorceress Skills", "+2 to Fire Spells", "+1 to Teleport"), then its source, muted:

| Source | Example | Look | Clickable |
|---|---|---|---|
| an item | its name | muted | yes (`button.link`, S6i) |
| the own set bonus of an item | "Tal Rasha's Adjudication (set bonus)" | set green | yes |
| a whole set | "Tal Rasha's Wrappings (3 pieces)" | the game's gold | no |

The colours are those of the set lines of the statistics detail. A clickable source opens that item in the Items tab of the sheet, selected and scrolled into view, as an owner link does.

Rows are 12.5 px, separated by 1 px `--border` rules, like the detail of a quest.

**Detail** (a skill chosen). One framed panel, built like the detail of a quest:

1. The small framed button "Close" / « Fermer ».
2. The skill icon at 64 px, in a 1 px `--border` frame with a 6 px radius. Without an image, its name is written in the frame. Next to it, its name (Georgia 16 px, `--gold`) and its origin (muted):
   - the tree name;
   - or "Given by items" / « Donnée par les objets »;
   - or "Aura given by an item" / « Aura donnée par un objet », for an item aura (no "Points invested" row).
3. Rows separated by 1 px `--border` rules: the label muted (55 %), the value in tabular figures. In order:

   | Row | When |
   |---|---|
   | "Type" / « Type » | a skill that deals elemental or magic damage |
   | "Required level" / « Niveau requis » | a tree skill |
   | "Prerequisites" / « Prérequis »: names, comma separated | a tree skill with prerequisites |
   | "Points invested" / « Points investis » | a tree skill |
   | "Level, weapon set I" and "… II" / « Niveau, jeu d'armes I / II » | always |

   - The "Type" row gives the element, "Fire", "Cold", "Lightning", "Poison", "Magic" / « Feu », « Froid », « Foudre », « Poison », « Magique », in the game colour of that damage (`--dmg-*`, as the damage detail of the mercenary). There is no row for a skill without such damage.
   - The level row of the shown set is highlighted like a chosen quest row: `--panel-3` background, 2 px `--gold` rule on the left.
4. Last, when the shown set gives a level:
   - a small Georgia `--gold` title, "Level composition, weapon set I" / « Composition du niveau, jeu d'armes I »;
   - the block of the level tooltip (`StatSources`: one line per source, then the total), laid in the column instead of floating;
   - as wide as its text and aligned left (`width: fit-content`, same padding). Before, it spanned the whole column;
   - there, unlike in the tooltip, the item names are clickable links (`button.link`, S6i) that open the item in the Items tab. The base and a whole-set bonus stay text.

The hover tooltips of the trees stay non-interactive.

#### Card column

The right column, top → bottom:

1. `ItemTooltip` (the item card);
2. `ItemSize`: a "Size: w × h" line, 13 px, 8 px above;
3. `SetPanel` (the set of the item);
4. `UniquePanel` (the copies of a unique).

Before a choice, an invitation (centred, faint).

### 7.4 Shared stash sheet (`StashDetail`)

Same frame as the character sheet (padding 16 × 18, gap 10). Top → bottom:

1. **Header**: no portrait. A title block, and ✕ at the top right. The title block holds:
   - the name (h2 22 px gold);
   - "N tabs, M items" (muted);
   - badges: archived in…, file name, gold.
2. **Actions**: one wrapping line (gap 8):
   - first the **tab chips**: pills, padding 3 × 9, 12.5 px, gap 5, wrapping. "All tabs", then one chip per tab with its count (faint, 11 px). The chosen chip is gold, an empty tab at 55 % opacity;
   - then the filter field: it takes the rest, 160 px at least.
3. `MoveSelectionBar` *(item move)*, the partial-read error line, the "modified" line (12 px, faint).
4. **Body** (below).

#### Body

A grid of two columns, as on the character sheet, gap 14:

| Window width | List column | Card column |
|---|---|---|
| 1200 px and more | `minmax(0, 1fr)` | **360 px** |
| under 1200 px | `minmax(0, 1fr)` | **300 px** |

Its rows are "layout" (natural height), then "rest": the list scrolls, 200 px at least (`--list-min-height`). Below that, the whole sheet scrolls, as on the character sheet (S18).

What the body shows depends on the tab chosen:

| Tab chosen | Body |
|---|---|
| **All tabs** or **one normal tab** | layout and list, placed by the width of the sheet (below) |
| **Runes, Gems or Materials** | no layout and no card column; the list takes the whole width |

The card column (`.preview-column`) holds the sticky card, which scrolls inside itself, as on the character sheet.

#### Placement by the width of the sheet

*(Backlog task TASK-51)* The placement depends on the width of the sheet's body, by the same rule in both views (all tabs, one tab). It goes through a container query: `.detail` is the `stash-sheet` container, whose content width is that of `.body`. There is no JavaScript measure.

| Sheet | Body width | Placement |
|---|---|---|
| **wide** | at least **766 px** | the layout is in the left column above the list, its grids wrapping within that column. The card column spans both rows |
| **narrow** | below 766 px | the layout spans both columns above them. Then the list and the card column side by side, in the second row |

**Wide sheet.**

- 766 px = two layout grids of 190 px (`minmax(190px, 1fr)` of `.layout-grids`) + their 12 px gap + the 14 px column gap of the body + the 360 px card column.
- The card column starts level with the layout, just under the selection bar and the "modified" line. It runs beside the layout and the list down the whole sheet, as on the character sheet.
- Under 1200 px of window width (300 px card column), the drawer never reaches this width, so a single threshold is enough.

**Narrow sheet.**

- Example: the drawer of the Characters tab at a 1440 px window is about 485 px.
- It is the placement used for all tabs before TASK-51.
- With the card beside it, the left column would be too narrow (74 px at 485 px), and the grids would run under the card.
- The one-tab view follows the same threshold, although its single grid (at most 340 px) would fit from about 564 px (190 + 14 + 360). So the placement does not jump when switching between one tab and all tabs. On a narrow sheet, the single grid gets the whole width instead of a squeezed left column.

#### Layout

- A collapsible "Layout" title, remembered (`localStorage` `stashLayout`).
- Then the 10 × 10 grids (`ItemGrid`), side by side: `repeat(auto-fill, minmax(190px, 1fr))`, gap 12, 10 px below.
- A single grid is limited to 340 px (`minmax(0, 340px)`).
- Above each grid, its tab name and count, as a button that selects that tab.

#### List

**Groups**: one group per tab, with the collapsible group titles of the character sheet (chevron, label, count).

- None is collapsed by default.
- The collapsed state is remembered (`localStorage` `d2r.collapsedGroups.stash`).
- Every group is expanded during a search.
- The group of an item asked for by another screen is opened, without remembering it.

**Rows** are as on the character sheet:

- the checkbox is always present: every item of a normal tab can be moved;
- the quantity `×N` follows the name.

**Stacks.** Runes / Gems / Materials are drawn as **stacks**:

- subgroups with a gold Georgia title (13.5 px, underlined by a border) and its total;
- then a grid of tiles, `repeat(auto-fill, minmax(170px, 1fr))`, gap 4;
- each tile: 28 px image, name (ellipsis), `×quantity` in bold gold on the right.

### 7.5 Items tab (`ItemsView`)

#### Columns

A grid, full height:

| Window width | Filters | Results | Card |
|---|---|---|---|
| 1200 px and more | **290** | `minmax(0, 1fr)` | **360** |
| **under 1200 px** | 250 | the same | 300 |

#### Filters column

On the left. It scrolls: padding 14, gap 16, right border, translucent panel background. Top → bottom:

1. **Search**: the search field (full width, 15 px, padding 9 × 12), the syntax help (11.5 px, faint), then the **example buttons** (`small`, wrapping, gap 4).
2. **Location**: a segmented control of three buttons of equal width (All, Active, Archived), joined. The chosen one is gold on brown.
3. **Quality**: chips (pills, wrapping, gap 5) coloured by quality, each with its count.
4. **Type**: chips. For a category with sub-types, a second row of chips (with a 26 px icon each), indented 8 px behind a 2 px left border.
5. **Options**:
   - the "ethereal only" checkbox;
   - the "minimum sockets" and "owner" lists, each a label followed by its list. The list takes the rest. The owner list is 180 px at most.
6. The "Reset" button.

Block titles: 11 px, upper case, faint.

#### Results column

In the centre. Top → bottom:

1. **Toolbar** (padding 12 × 16, bottom border, gap 10):
   - on the left, the count in bold and "searching…";
   - a spacer;
   - "Sort by" with its list;
   - `ExportMenu` (the export menu) at the right end.
2. **List**: the rest of the height, it scrolls.
3. **"More results"** button, centred at the bottom (padding 16), when more entries exist.

**Row.** A grid `34px · minmax(180px, 1.2fr) · minmax(0, 1.6fr) · minmax(150px, 1fr)`, gap 14, padding 8 × 16, a faint bottom border. Its cells:

1. a 32 px type icon;
2. the name (`.item-name`: Georgia, weight 600, quality colour), with the `×N` quantity, `BufferMark` and `FavouriteMark`. Under it (12 px, faint), "base · quality";
3. `ItemBadges`, clipped when too wide;
4. the owner (`OwnerLink`, archive-folder badge). Under it (12 px, faint), the location.

- The row is followed on its right by the `BufferToggle` *(item move)*, 16 px from the right edge (as the row's left padding), so that the scroll bar never covers it.
- Row and button are wrapped in a `div.result`. It carries the bottom rule and the background (hover `--panel-2`, a copy's darker background, selection). So the highlight covers the whole line, button included (increment 9w).
- **Under 1200 px** the badges column is hidden: `34px · minmax(0, 1.4fr) · minmax(0, 1fr)`.
- Selected row: a warm background `#2a2118` and a 3 px gold bar on the left, over the whole line (buffer button included).

**Group banner.** Several copies of one unique, set item, runeword… share a banner. It has the same grid:

- a 14 px chevron before the name, drawn in SVG (`.chevron`): a stroked `--faint` "v", 2.5 px stroke, 2 px right margin, turned −90° while closed. *(TASK-26 F8b)* The "▾" character it replaced is missing from Georgia: it fell small on the baseline and read as a comma once turned;
- `BufferMark` and `FavouriteMark`, with `×N`;
- the badges column is empty;
- the owner column shows a gold "N copies" badge, and under it the owners on one line (ellipsis, "+N" for the rest);
- no buffer button on the banner.

An open banner has a `--panel-2` background. Its copies follow, indented (left padding 34), on a darker background.

#### Card column

On the right: a framed block (radius 8, padding 16, margin 12). It takes the height of its content, at most the column height (`calc(100% − 24px)`), and then scrolls. Top → bottom:

1. `ItemTooltip`;
2. the "where" block (13 px, gap 4, 12 px above): owner link and class, location, size, archive badge;
3. `SetPanel`;
4. `UniquePanel`.

Before a choice, the invitation.

### 7.6 Dialogs (`SettingsDialog`, `AboutDialog`, `DialogHost`, `ItemMoveDialog`)

#### Common frame

All four dialogs share:

- a fixed backdrop over the whole window (60 % black);
- the dialog centred (`place-items: center`);
- `--panel-2` background, `--border-strong` border, radius 10, padding 20, shadow;
- content in one column;
- the buttons on the last line, **aligned right** (gap 8): Cancel (framed) first, the main button (`primary`, or `danger`) last;
- Escape or a click on the backdrop closes.

| Dialog | `z-index` | Width | Gap |
|---|---|---|---|
| Settings (`SettingsDialog`) | 90 | `min(620px, 100vw − 32px)` | 16 |
| About (`AboutDialog`) | 90 | `min(460px, 100vw − 32px)` | 12 |
| Confirmation, alert, prompt (`DialogHost`) | 100 | `min(440px, 100vw − 32px)` | 12 |
| *(item move)* "Move to…" (`ItemMoveDialog`) | 90 | `min(560px, 100vw − 32px)` | 14 |

#### Settings

Top → bottom:

1. the title;
2. the saves folder: label, field, and a hint with the Windows and WSL paths in `code`;
3. the interface language;
4. the item language and its hint;
5. the note that the scan settings moved to the Scans tab;
6. the mule pattern: the field is red-bordered when invalid, then the error or the hint;
7. Cancel / Save.

#### About

Top → bottom:

1. the title;
2. a **centred header** (column, gap 6), closed by a 1 px `--border` separator, 14 px below the header:
   - the application icon: the logo of the header, `/favicon.svg`, 64 px;
   - the name of the application in the title font (serif, 22 px, gold);
   - "Version x.y.z" as a `badge` pill;
3. the licence (centred);
4. the two links, GitHub repository and releases:
   - **framed compact buttons** side by side, centred, gap 8 (`a.button small`);
   - each ends with a 12 px muted external-link mark (`aria-hidden`);
   - opened in a new tab;
5. the sentence on the third-party components (muted, 12.5 px, centred);
6. a single framed "Close" button, aligned right. It has the focus on opening: the window has no field, so Escape closes it at once.

#### Confirmation, alert, prompt

`DialogHost`. Its backdrop is blurred 2 px, with a fade of 0.15 s. Top → bottom:

1. the title;
2. the message (muted);
3. the text field of a prompt;
4. Cancel (not for an alert) / OK (`primary` or `danger`).

#### "Move to…"

*(item move)* `ItemMoveDialog`. It sits under `DialogHost` (`z-index: 90`), so that the alert of a running game shows above it. Its height is `100vh − 32px` at most, and it scrolls inside. Top → bottom:

1. **Title.**
2. **The items of the series**, as tiles (9aa), always shown:
   - a grid of columns **220 px** wide at least, stretched to the width (`repeat(auto-fill, minmax(220px, 1fr))`, gap 6). Each tile is as high as its content, aligned to the top;
   - a tile is a clickable `label`: min height 64 px, padding 4 × 6, radius 6, gap 8, pointer cursor, `--panel-3` on hover;
   - in it, the checkbox (gold `accent-color`), then the content of a buffer tile (`ItemTile`): 32 px type icon, name in its quality colour, owner, then container, both muted 12 px;
   - states: section 4;
   - under a refused or warned tile (gap 3), its reason, 12 px, padding 0 × 6: the refusal in error text, or the warnings as a yellow list (indented 24 px).
3. **Read error**, if any.
4. **Destination**: two lists side by side, each `flex: 1 1 200px`, wrapping to two lines on a narrow dialog:
   - the owner list: a single list in three groups, active characters, mules, shared stashes. An empty group is not shown;
   - the place list. For a character: inventory, personal stash, cube, Equipment, and Mercenary when it has one. For a stash: its tabs. There is no entry per slot: the slot of each item is chosen automatically and can be changed by dragging in the preview.
5. **Layout preview**, centred, `cols × 34` px wide (8 or 6 columns for a doll, the grid width otherwise), never wider than the dialog:
   - an `EquipmentDoll` or an `ItemGrid`, with the items already there and the arriving ones outlined in cyan;
   - or, instead, the error that prevents drawing it;
   - above it, the message of a cancelled rearrangement (`.error-text`);
   - under it, while a rearrangement exists, the note that the items already there move only on "Move". It is muted, not a warning colour: it informs, it does not alert (9ap).
6. **Partial-move warning**, when only part of the included items can be moved (some refused or warned, at least one movable):
   - yellow text (`#ffcc66`, a warning, not the error red), a 3 px yellow bar on the left, padding-left 10, gap 4;
   - first line: the items that will be moved, "To be moved (1 of 3): Ring". Excluded items are not counted;
   - second line: the announcement of those that will not, "Not moved (left in place, still selected): the greyed tiles, reason underneath.";
   - the reasons are not repeated: they are under the tiles.
7. **The error that stopped a move.**
8. **Cancel / Move** (`primary`). "Move" is available as soon as one included item can be moved.

### 7.7 Backups and Scans tabs (`BackupView`, `BackupSettings`, `BackupRestore`, `ScansView`, `HistoryPager`)

#### Sub-tabs of the Backups tab

*(restore from a backup F2)* At the top of the tab, a sub-tab bar:

| Sub-tab (en / fr) | Content |
|---|---|
| **Settings** / « Paramétrage » | first, opened by default: the copy settings, the next copy, the history and git, described below |
| **Restore** / « Restauration » | the dated copies and their characters |

- The bar is in the style of the tabs of the character sheet and of the header (`.tabs`): buttons padded 6 × 14, muted and unframed, gap 4. The active one is gold, framed `--border-strong`, on a `--panel-3` background.
- Roles `role="tablist"` / `tab` / `tabpanel`.
- The bar is aligned on the page below it (1180 px at most, centred, padding 14 22 0). It stays in place: only the panel under it scrolls.
- The last sub-tab chosen is remembered.

#### Restore sub-tab

*(restore from a backup F5, 2026-12-16)* The lists use the page frame of the Settings sub-tab (1180 px at most, centred, padding 20 22 40), which scrolls on its own, without the card.

**Dated copies.** One framed list: `--panel` background, `--border` border, radius 8, one `--border` separator per copy.

- Each copy is a whole-row button without its own frame (padding 9 × 14): the date in full on the left, the number of characters on the right (muted).
- Hover: `--panel-3` background, and the date in gold.
- The empty state is the `.empty` text.
- An error is its `.error-text`, then the muted hint.

**Characters of a copy.**

- A head line (gap 14, 14 px below): "← All backups" (framed, `small`), then the title (h2 18 px gold).
- Then the sections and cards of the Characters tab. The section titles are upper case (11.5 px, muted), with their count and a bottom rule.
- The cards are on a grid `repeat(auto-fill, minmax(230px, 1fr))`, gap 10.
- The cards are read-only.

**Sheet of a backup character.**

A **copy banner** across the top: margin 12 18 0, padding 8 × 12, radius 8, with the warm background `#2a2118` and `--gold-dim` border of the selection bar. Left → right, gap 12:

1. "← Characters of the backup" (framed, `small`);
2. "Backup of {date}", in gold, 600 (it takes the rest);
3. **Restore** (`primary`): the main action of the screen. Not `danger`: the restore removes nothing.

Under it (8 px, margin 0 18), the outcome:

| Outcome | Shown |
|---|---|
| success | two lines (below) |
| refusal | one 13 px `.error-text` line |

On success, two lines 4 px apart, both 16 px, 600, in the success green `#9fd49a` (the green of a positive state, as the detected git repository of the Settings sub-tab):

1. "{name} restored to {folder}.";
2. where the replaced character was set aside, or that none was replaced. It names the set-aside folder by its full path, in a 14 px `code` that wraps anywhere and can be selected. The path is to be kept, so it stays on screen rather than in a toast.

The sheet takes the rest of the height and scrolls in itself, as in the drawer of the Characters tab.

#### Common frame

Both tabs share one frame:

- the whole tab scrolls (for Backups, the panel of the Settings sub-tab);
- a page **1180 px wide at most, centred**, padding 20 22 40;
- it holds one card: `--panel`, border, radius 10, padding 18 × 20.

#### Card head

Bottom border, 14 px below, gap 24:

- on the left, the title (h2 18 px gold) and the introduction (13 px, muted, 720 px at most);
- on the right, the **status lines**: right-aligned, one per line, 12.5 px, muted, 380 px at most, never shrinking.

#### Form

A column (gap 14, padding 16 0 18, bottom border).

**Backups**, top → bottom:

1. The main checkbox "Back up the saves automatically" (bold).
2. The backup folder: label, full-width field, hint with an example.
3. The **"When"** fieldset: border, radius 8, padding 10 14 12, gap 10. It is at 50 % opacity and disabled while the automatic copy is off. It holds:
   - the "at start-up" checkbox;
   - a line "While the game is running: at launch, every [number, 80 px] minutes and when it closes", with its hint;
   - a line "Every day at" (checkbox), then [hour] : [minute] (two lists), with its hint.
4. The **Git** fieldset: the same frame, disabled while the automatic copy is off. It holds:
   - the checkbox;
   - the repository line (it breaks anywhere);
   - the commit message: a field taking the line, then a small "default" button on the same line, then the hint;
   - the SSH key: field and hint;
   - the general hint.

   The fields of the Git fieldset are at 60 % opacity while Git is off.

**Scans**: two lines, each with its hint:

- "Automatic scan every [number, 80 px] minutes";
- "Continuous scan while the game is running, every [number, 80 px] seconds".

**Common to both:**

- Hints sit at the end of their line (6 px before them) and wrap with it.
- Actions are **aligned right**: "Back up now" / "Scan now" (framed), then "Save" (`primary`).

#### History

An upper-case title (14 px, muted, 16 px above), then the runs in one framed list (radius 8, one separator per run). A run with an error has a faint red background.

**Run row**: 13 px, padding 7 × 12, gap 12, on a grid **150 · 120 · minmax(120px, 1fr) · minmax(200px, 2fr) · 60**:

| Column | Backups | Scans |
|---|---|---|
| 1 | date, with ▸ / ▾ when the run expands | the same |
| 2 | trigger badge | the same |
| 3 | target folder (ellipsis, "new folder" badge) | content counts |
| 4 | result | the same |
| 5 | duration, right-aligned | the same |

**Expanded run**: its detail is indented 36 px.

| Tab | Detail |
|---|---|
| Backups | the copied files in columns (`columns: 3 220px`), the error and the git message |
| Scans | the re-read / cached line, and the files with their status (status label 74 px wide, `columns: 2 320px`) |

A Backups run with nothing to detail does not expand.

**Narrow window.** The row needs about 810 px of window. **Under 900 px** of width, it stacks on three lines (grid **150 · minmax(0, 1fr) · 60**, 4 px between lines):

1. date, trigger badge and duration;
2. the target folder (Backups) or the content counts (Scans);
3. the result.

#### Pager (`HistoryPager`)

Under the list, one line (gap 16, 8 px above, 12.5 px):

- on the left, "21–40 of 57" (faint);
- then, pushed to the right, « ‹ "page X / Y" (90 px, centred) › » (`small`);
- at the right end, the page-size list (20 / 50 / 100) and "per page".

### 7.8 Transfer tab *(item move)* (`TransferView`, `MoveView`, `BufferPanel`, `FavouritesPanel`, `OwnerPanel`, `FavouritesView`)

#### Sub-tabs

*(favourite lists, TASK-26 F1)* At the top of the tab, a sub-tab bar:

| Sub-tab (en / fr) | Content |
|---|---|
| **Move** / « Déplacer » | first, opened by default: the screen described below |
| **Favourites** / « Favoris » | the Favourites sub-tab, at the end of this section |

- The bar is drawn as the sub-tabs of the Backups tab (`.tabs`): buttons padded 6 × 14, muted and unframed, gap 4. The active one is gold, framed `--border-strong`, on a `--panel-3` background.
- It is aligned on the content of the sub-tab shown (padding top 14).
- The bar stays in place, and only the panel under it scrolls.
- The last sub-tab chosen is remembered.

#### Width

*(TASK-26 F11 took the ergonomics of the Backups tab. F12 gave Move back the full width.)*

| Part | Width |
|---|---|
| content of **Favourites** | **centred with a maximum width** of **1180 px** (`--page-width`, the width of the Backups and Scans pages), with 22 px at least on each side, as the Backups pages |
| content of **Move** | the **whole width** of the window, as before F11 (padding 14 × 18), since it shows two owner layouts side by side plus the buffer and the card column |
| sub-tab bar | centred on 1180 px on both sub-tabs (F12), like the Backups pages: it lines up with the content of Favourites, not with the full-width content of Move |

- The centring widens the side padding of the scroll container (`.centred-page` of `style.css`), so its scroll bar stays at the edge of the window.
- The columns keep their behaviour on a narrow window: the layouts wrap inside their half.

#### Move sub-tab

The whole tab scrolls: `.move-view`, `height: 100%`, `overflow: auto`, padding 14 × 18, the whole width (F12). It is the scroll container of the tab.

It has **two columns** (CSS grid, gap 16, 9r):

- on the left, everything below (`minmax(0, 1fr)`);
- on the right, the **card column**.

**Left column** (gap 12), top → bottom:

1. the **help line** (muted);
2. the read error, if any;
3. `MoveSelectionBar`;
4. the result of the last drop when it moved nothing: the refusal (error text), or "not moved" and the warnings (yellow list);
5. the **buffer panel** (`BufferPanel`), across the width of the left column;
6. *(favourite lists)* the **favourites panel** (`FavouritesPanel`), across the same width;
7. the **two owner panels** (`OwnerPanel`):
   - a grid of two equal columns (`minmax(0, 1fr)` each), aligned to the top;
   - separated by a **vertical rule** (9aj): 1 px `--border-strong` (a neutral border, no meaning) on the left of the right panel;
   - 24 px on each side of the rule: padding right of the left panel, padding left of the right panel;
   - the right panel stretches to the height of the row, so the rule goes down to the bottom of the taller of the two.

#### Card column

`aside.item-card.panel`, framed, with a fixed width of 360 px of content plus the frame: `calc(360px + var(--panel-frame))`. It is the only frame of the tab that shows an item card.

- It ends with its content (`align-self: start`). It used to stretch to the bottom of the tab (TASK-26 F12).
- It stays in view at the top while the tab scrolls: the column itself is `position: sticky; top: 0`.
- A card taller than the visible height is cut at the bottom until the tab is scrolled to its end.

It shows the `ItemTooltip` (and under it, *(favourite lists)*, `ItemFavouriteLists`) of the last item hovered:

| Item hovered | Click |
|---|---|
| a tile of the buffer | does nothing special |
| a tile of the favourites panel (a found item: its first copy) | does nothing |
| a tile of a layout | still picks it |

Hovering during a drag changes nothing. With nothing hovered yet, a muted invitation to hover one.

#### Buffer panel

Framed (`.panel`, section 3). Each block takes a line of its own (a flex column, gap 6). Top → bottom:

1. **Head**: the title "Buffer (N)" (panel-title style) on the left. On the right, the small "Clear" button, shown when entries or unverified references exist.
2. Read error and refusal lines.
3. **Notices**, one line each: the text (yellow, it takes the line), a small "Remove" button for an unverified reference, ✕ (`ghost`).
4. **Tiles** (below).

**Tile grid:**

- columns **220 px** wide at least, that stretch to fill the whole width of the panel (`repeat(auto-fill, minmax(220px, 1fr))`): as many tiles per row as fit, no empty band on the right;
- rows **64 px**, gap 6, wrapping over the available width;
- its height is **fixed at three rows** (`3 × 64 + 2 × 6` = 204 px). It scrolls inside past that.

**A tile**, left → right (padding 4 × 6, radius 6, border, gap 8, drag cursor):

1. a 32 px type icon;
2. a text column of three lines, each on one line with ellipsis:
   - the name, in its quality colour;
   - the owner;
   - the place (container).

   Owner and place are muted, 12 px, line height 1.3, so that the three lines hold in the 64 px row (9r);
3. ✕ (`ghost`).

Shared pieces:

| Piece | Shared with |
|---|---|
| icon and text: `ItemTile` | the tiles of "Move to…" and of the favourites panel |
| grid and frame: the global `.tile-grid` of `style.css` | sizes `--tile-width` / `--tile-height` / `--tile-gap` on `:root` |

Hovering a tile shows its card in the card column of the tab. No tile is outlined.

**Empty buffer** (9ae):

- The head keeps its own line.
- Under it, the muted invitation is centred, horizontally and vertically, in an area of exactly the height of the tiles: three rows, `--entries-height`, defined once on `.buffer-panel` from `--tile-height` and `--tile-gap`.
- So the panel keeps the same size with or without items. Notices and errors add their lines in both cases.

#### Owner panel

Top → bottom (gap 10):

1. **The owner lists** (9af): one per type, on one row (flex, gap 8, sharing the width equally, the usual `select` style):
   - active characters, mules, shared stashes. An empty list is not shown;
   - a list on its prompt ("Active character…", "Mule…", "Shared stash…") is muted (`--muted`, its options in `--text`);
   - only the list holding the chosen owner shows it.
2. For a character, the **carry-limit warnings** (9ak): the same yellow lines as on the character sheet (section 7.3).
3. Then one of:
   - the read error;
   - the character's `CharacterLayout` in `movable` mode: equipment with the mercenary below it, inventory with the cube below it, personal stash. A mule has neither the equipment nor the cube. Fixed column widths of `cols × 34` px plus the panel frame, wrapping;
   - the shared stash tabs: framed panels whose 10 × 10 grid is a fixed **340 px** (`flex: 0 0 calc(340px + var(--panel-frame))`), wrapping (gap 12 × 16), each under its title and count.

**Centring** (9t):

- The layout (the character's columns or the stash tabs) is **centred horizontally** in its half, wrapped rows included (`justify-content: safe center`).
- The owner lists stay above it.
- The character sheet keeps its layout aligned to the left.
- The panel stays inside its half of the tab. The panels wrap first. The half scrolls horizontally only when it is narrower than one panel. Then the layout starts at the left edge (`safe`), so the scroll reaches it.

#### Favourites panel

*(favourite lists, TASK-26 F4)* Framed (`.panel`), a flex column, gap 6.

- **Collapsed by default** (only its head). Its state is remembered.
- **Head**, on one line (gap 6): ▸ (collapsed) / ▾ (open), an icon-only `ghost` button (not `small`, F8a), then the title "Favourites" in the panel-title style (no margin).

**Open**, top → bottom:

1. a bar (gap 8): the list choice (a native `select`, 260 px at most) and the small "Put in the buffer";
2. the refusal line (error text);
3. the entries, as tiles **identical to the buffer tiles** (*F14*): the same grid `.tile-grid`, columns of 220 px at least, rows 64 px, gap 6, the same frame, the same `ItemTile` content.

Differences with the buffer tiles:

- no ✕: the panel is read-only;
- no drag cursor;
- the list has no fixed height: it grows with the list.

**A tile:**

- the 32 px image, taller for an item of three rows or more, as in the buffer;
- the name in its quality colour, in the interface font;
- `×N` in the orange `--duplicate`, 6 px after it, when the item has several copies;
- then the owner, then the place, each on its line with ellipsis (12 px, muted).

**Without a copy**, the tile is at 50 % opacity and its second line says "Not found". *F9*: "Not found — last seen: owner" when it has a last place, that place on the third line.

Hovering a found tile shows its card in the card column. A click does nothing.

#### Favourites sub-tab

*(favourite lists, TASK-26 F2)* The whole sub-tab scrolls: padding 14 at the top and bottom, centred on 1180 px at most (F11).

It has **three columns** (CSS grid, gap 16, aligned to the top):

| Column | Width |
|---|---|
| the lists | 240 px |
| the items of the chosen list | the rest |
| the card column | 360 px plus the frame, as in Move: it ends with its content and sticks to the top (F12) |

**Lists column**, top → bottom:

1. the title (h2);
2. the read error;
3. the filter of an item asked by ★, as a **pill**: radius 999, `--border-strong` border, gold text, 12 px, padding 2 4 2 10, gap 4. It reads "Lists of this item", then a `ghost small` ✕;
4. one line per list (below);
5. the refusal line (error text, 8 px above);
6. the new-list form (below).

**A list line** (gap 4, padding 5 × 8, radius 6, transparent border, pointer cursor, hover `--panel-3`):

- the name (ellipsis);
- its number of items (12 px, `--faint`);
- ✎ and a drawn bin (`ghost small`, gap 2).

| State | Look |
|---|---|
| chosen list | drawn as an active tab: gold text, `--border-strong` border, `--panel-3` background |
| being renamed | the line is a field |

The two tool buttons (*F8a*):

- `.tools button`: inline-flex, centred, 14 px, line height 1, padding 3 × 6, so both have the same size;
- the bin is an SVG `svg.bin`, 14 px, stroked in `currentColor`, so it takes the muted colour of the icon buttons. The 🗑 emoji kept its own colours.

**New-list form** (10 px above, gap 6, `align-items: stretch`):

- the field (`type="text"`, so it has the field style of `style.css`, like the rename field) takes the line;
- then the small "New list" button, on one line, as high as the field.

**Items column** (a flex column, gap 10), top → bottom:

1. a head line: the name (h3) on the left, the small "Put in the buffer" on the right;
2. the refusal line;
3. one line per entry (below);
4. "Add items" (h4) and the item search (below).

**An entry line** (gap 4, padding 4 × 6, 1 px `--border` border, radius 6, hover `--panel-3`, gap 8):

1. the 32 px image. When the item has several copies, the orange ⧉ (`DuplicateMark`) is in its top left corner, on a dark background, as the layout tiles;
2. a text column:
   - the name in its quality colour (`.item-name`), then `×N` in `--duplicate`;
   - one 12 px muted line per copy, "owner · place". It is written by `recordPlace` of `ownerLabel.ts` (the owner, then the place of an item), so an archived owner is followed by its folder;
   - "Not found" without a copy (*F9*: "Not found — last seen: owner · place" when it has a last place). The line is then at 50 % opacity;
3. ✕ (`ghost`), at the end.

The entry of a filtered item has a gold border.

**Item search**: a search field across the width, then one row per result (bottom rule).

- *(TASK-26 F10)* The **whole row is a button** (`button.pick`): no frame nor background of its own, like the item button of the sheet rows. Full width, padding 3 × 4, gap 8, left-aligned. Hover `--panel-3` background, focus the gold outline of the buttons.
- The row shows the 26 px image, then the name in its quality colour (`.item-name`, ellipsis) over "owner · place" (11.5 px, faint). It is written by `recordPlace`, so an archived owner shows its folder.
- There is no + any more.
- *(TASK-26 F13, replacing the menu of the lists of F10)* A click adds the item to the list shown, without a menu.

States of a result row:

| Item | Look | Click |
|---|---|---|
| already in the list shown | **marked**: at the end of its row, in gold, 11.5 px, without wrapping, "✓ Already in the list" (also its tooltip). Not greyed; it keeps its card on hover, but has no hover background and a default cursor | does nothing |
| a compact item | the row is disabled: 45 % opacity, its reason as tooltip | — |
| in other lists only | neither marked nor greyed | adds it |

Hovering or focusing a row shows its card in the card column.

**Card column.** As in Move. It shows the card of:

1. the hovered or focused search result;
2. otherwise, the first copy of the last hovered entry that has one;
3. otherwise, the muted invitation.

Leaving a result shows again what was there before.

### 7.9 Recurring blocks

#### `MoveSelectionBar`

*(item move)* The bar of the picked items. It is used by the character sheet, the stash sheet and the Transfer tab.

- Shown only while at least one item is picked.
- One line: gap 12, padding 6 × 12, gold-dim border, radius 8.
- Left → right: "N items selected", then three framed `small` buttons:

  | Button | Action |
  |---|---|
  | "Unselect all" | unticks every picked item |
  | "Move to…" | opens `ItemMoveDialog` |
  | *(favourite lists, TASK-26 F6)* "Add to a list…" | opens the menu of the lists (`FavouriteListMenu`) under it |

- That menu has one plain entry per list, with no tick, since the picked items may be in some lists and not others. Then "New list…".

#### Favourite buttons of a row

*(favourite lists, TASK-26 F3)* `FavouriteButtons`. At the right end of a list row, after the buffer button, never shrinking:

| Button | Look | Action |
|---|---|---|
| ★ | `ghost`; full and gold when the item is in a list, hollow ☆ otherwise | opens Transfer › Favourites, filtered on that item |
| + | `ghost` | opens the menu of the lists under it |

- On a compact item both stay, disabled (45 % opacity), their tooltip saying why. So the feature is seen and its absence explained.
- The item card carries no button: it follows the hover, and changes or disappears when the mouse goes to it. The lists of the item are a read-only box under the card (`ItemFavouriteLists`, below, F10), apart from what the game describes.

#### `ItemTooltip`

The item card. A framed block: near-black background, `--border-strong`, radius 8, padding 14 × 16, shadow. Text **centred**, 13.5 px. Top → bottom:

1. the picture: a real image at its inventory size (28 px per cell), or a pictogram in a 42 px square;
2. the name (Georgia 16 px, quality colour);
3. the runes of a runeword (26 px images in a row);
4. the base name;
5. the meta line (12 px, faint);
6. the lines: defense, durability, quantity, required level, and "unidentified" in red;
7. the properties (magic blue, 6 px above);
8. ethereal / socketed;
9. the set bonuses (set green, under a small upper-case title);
10. the socketed items.

#### `ItemFavouriteLists`

*(favourite lists, TASK-26 F10)* A separate box **under the card** of a read item, wherever one is shown: Items tab, sheets, Transfer › Move and Favourites.

**Place**, 8 px under the element above it:

| View | After |
|---|---|
| Items tab | the `.where` block (owner, location and size lines) |
| sheets | `ItemSize` (F12) |
| Transfer | right under the card |

It always comes before `SetPanel` / `UniquePanel`.

**Shown** only when the item is in at least one list.

**Look**: the frame of the card (near-black background, `--border-strong`, radius 8, `--shadow`), tighter (padding 10 × 16), centred, 13 px.

**Content**: a panel title (11.5 px, upper case, `--muted`), "★ Favourite lists", whose ★ is gold. Then one list name per line, in the order of the lists.

It is read-only: no button, since the card follows the hover. It replaced the muted line "★ In: {lists}" that ended the card.

#### `SetPanel` / `UniquePanel`

Under the card (12 px above), framed: radius 8, padding 10 × 12, dark background, 13 px.

**Title line**:

- the name on the left: set green / unique gold, Georgia 14.5 px. The unique has its 26 px icon;
- the count on the right: "n of N owned" / "N copies".

**`SetPanel`** (the members of a set): one block per member (gap 8), each with a 2 px left border (set green for the shown item):

- 26 px icon, name, base (faint);
- then its owners (12.5 px), or "none".

**`UniquePanel`** (the copies of a unique): "only copy" when alone, then the owners, behind a 2 px left border in the unique colour.

**An owner line** is an `OwnerLink` (a link that opens the owner's sheet) with its location and an archive-folder badge. The shown copy is gold and bold.

#### Small blocks

| Block | What it is | Look |
|---|---|---|
| `ItemBadges` | the status icons of an item | pills (padding 2 × 6, 11.5 px, gap 4 × 6) that wrap when they do not fit |
| `ItemTypeIcon` | the image of an item type | a framed square of 32 px (26 px `small`); the image at 82 % at most, a pictogram at 62 % |
| `BufferToggle` *(item move)* | puts an item in or out of the buffer | about 28 px high (18 px icon, padding 4 × 6), never shrinking, at the right end of a list row |
| `BufferMark` *(item move)* | the item is in the buffer | see below |
| `FavouriteMark` *(favourite lists, TASK-26 F8b)* | the item is in a favourite list | see below |

**`BufferMark`**:

- a 13 px cyan inbox icon, inline after the item name, with `×N` for a group;
- in the layouts, in the top right corner of the tile, 1 px from the edges, on a dark background.

**`FavouriteMark`**:

- a 13 px gold ★ (`--gold`), inline after the `BufferMark`. The `×N` of a group is 11 px, gap 1;
- in the layouts (`ItemGrid`, `EquipmentDoll`), in the bottom right corner of the tile (`.corner.corner-bottom`), 1 px from the edges, on the dark background of the corners.

Neither mark is drawn on the tiles nor rows of a backup sheet (`readOnly`).

#### Menus

| Menu | Trigger | Opens | Alignment |
|---|---|---|---|
| `ExportMenu` (export of the results) | a text button, on one line | 4 px under it | **its right edge** (the end of the toolbar) |
| `SizeSelect` (choice of an item size) | a trigger drawn like a field | 4 px under it | **its left edge** |
| `MoveMenu` (moves characters to another folder) | a native list | — | — |
| `FavouriteListMenu` *(favourite lists)* | + of a row, or "Add to a list…" | 4 px under its button | **its right edge** |

**`ExportMenu`**: its list is at least as wide as the button, `z-index: 30`, `--panel` background, radius 6, padding 4. Entries are padded 5 × 8.

**`SizeSelect`**:

- the trigger: 34 px high at least, padding 6 × 10, gap 10. It shows the label, the shape of the size cell by cell (4 px cells) and a 12 px chevron. It is gold while a size is chosen;
- its list has the same look as `ExportMenu`. Each option shows its label on the left and the shape on the right.

**`MoveMenu`**: **220 px at most**. Its first option is its label: "Move to…", "Archive to…".

**`FavouriteListMenu`**:

- the look of `ExportMenu`: `z-index: 30`, `--panel` background, `--border-strong` border, radius 6, padding 4, shadow `0 8px 24px rgba(0, 0, 0, 0.5)`;
- 180 px wide at least;
- entries padded 5 × 8, radius 4, on one line, hover and focus `--panel-3`, gap 2;
- under + of a row: one checkbox per list, ticked when the item is in it;
- under "Add to a list…": one plain entry per list;
- last, "New list…", which turns into a field and a small "Create" on one line (gap 4, padding 4);
- the keyboard focus goes to its first entry at opening.

## 8. Images and icons

### Item images

An item gets a real image when the game has one. It is chosen by `itemTypeIcon(code, category, hints)` of `itemTypeIcons.ts` (the image or pictogram of an item):

| Folder | Images |
|---|---|
| `assets/items/` | runes, gems, materials |
| `assets/bases/` | weapons, armour, misc |
| `assets/charms/`, `assets/jewelry/` | charms and jewellery, with the variant of the item |
| `assets/uniques/` | the own image of uniques and set items |

Otherwise, a line **pictogram** per category: SVG, stroke 1.5, round caps, in the quality colour. Charm pictograms follow the charm's height (1, 2 or 3 cells).

### Other icons

- **Status icons** of an item (ethereal, sockets, skill tab, resistances with their %, the main stats of a charm…): small coloured pictograms with a value. The backend says which statistics (`DescribedItem.badges`). `itemBadges.ts` holds one drawing per statistic.
- **Class portraits** on the cards and the sheets, with the class abbreviation when there is no image.
- **Quest icons** *(quests and waypoints, Q5)*: the game's quest-log icons (`assets/quests/<id>.png`, from diablo2.io).
  - 36 px (24 px before Q10) before the name of each quest in the Quests tab;
  - 64 px in the detail of a chosen quest (right column, Q11);
  - no image for an unknown quest.

### Accessibility of icons

- Decorative icons are `aria-hidden`.
- An icon-only button always has a `title` and an `aria-label`.

## 9. Dialogs, menus and messages

### Dialogs

| Dialog | `z-index` | Notes |
|---|---|---|
| `DialogHost`: confirmation, alert | 100 | over a backdrop; the "Cancel" button is framed |
| Settings | 90 | under them |
| *(item move)* "Move to…" | 90 | under them, so that the alert of a running game shows above it; a click on its backdrop closes it |

### Toasts

- At the bottom right (`z-index: 200`, 440 px at most). They fade in 0.2 s.
- Colours:

  | Toast | Colour |
  |---|---|
  | success | green |
  | error | red |
  | information | neutral (`--panel-3`) |

- *(favourite lists)* An action on several items ("Put in the buffer" of a list, "Add to a list…" of the pick bar) gives **one** toast. It sums up the fate of each item, one sentence per outcome that names items: "Put in the buffer: …", "Already in the buffer: …", "Not found: …"…
  - It is a success when at least one item was added.
  - It is an information otherwise.

### Text of the messages

- **Error text**: always the global class `.error-text` (`--error`). Never a local red (`ENF-06`).
- **Warnings** stay yellow.
- **A read failure of a panel** is a lasting error line in that panel.
- **Messages from the backend** are shown as received: they are already in the interface language.
- *(item move)* **Notices of the buffer** (removed or unverified references): one line each, yellow text, kept until closed by their ✕.

## 10. Interaction patterns

### Keyboard

- ↑ / ↓ walk through the items of a sheet and the rows of the Items tab, bounded to the first and the last.
- The selected row is brought into view without animation (`scrollIntoView({ block: 'nearest' })`), so as to keep up with key repeat.
- A click does not scroll the list.
- Arrows typed in a native list are left to it.

### Multiple selection of characters

- Checkboxes.
- Shift+click for a range.
- "Select all" / "Unselect all" are always present, and disabled when they would do nothing.

### Checkboxes shown on hover

The Gmail / Google Photos pattern. It applies to the checkboxes of the character cards, and of the item rows of the character and stash sheets.

| Situation | Checkbox |
|---|---|
| at rest | invisible: opacity 0, transition 0.1 s. Still in the layout and the tab order, never removed |
| its card or row is hovered, or holds the keyboard focus | appears |
| one box of the list is ticked | every box of the list stays visible |

Global rules of `style.css`:

| Class | Put on |
|---|---|
| `.hover-check` | the box |
| `.hover-check-host` | the card or row that reveals it on `:hover` / `:focus-within` |
| `.checking` | the list, while something is ticked |

Clicks:

- **Ctrl+click** on a card or a pickable row ticks or unticks it, without opening it.
- **Shift+click** on a card extends the range.

### Navigation

Every owner name is a link (`OwnerLink`). It opens the sheet, selects the item, and expands its group or tab.

### Drag and drop

- Characters onto a folder of the left menu (archive).
- *(item move)* Items:
  - between the grids and slots of the Transfer tab;
  - from and to the buffer panel;
  - inside the "Move to…" preview.
- The footprint (section 4) shows where the item would land before the drop.
- The drop is checked by the server preview. A refused drop, or one with warnings, moves nothing and says why.

### Favourites

*(favourite lists)*

| Action | Effect |
|---|---|
| ★ of a row | opens Transfer › Favourites, filtered on that item |
| + of a row | ticks or unticks the item in each list |
| "Add to a list…" | adds the picked items to one list |

| Failure | Shown as |
|---|---|
| a refusal of a row or of the pick bar | an error toast |
| a refusal in the Favourites sub-tab or panel | a lasting error line in its column, until the next action |
| a failure to read the lists | an error toast only |

### Picking

*(item move)*

- A checkbox per movable row.
- A click on a tile of the Transfer tab picks or unpicks it.
- The selection bar (count, "Unselect all", "Move to…") appears as soon as one item is picked.

### "Move to…" preview

*(item move)*

- Instead of text, the chosen place is drawn with the items already there, and the arriving items outlined in cyan, placed one after the other.
- An arriving item can be dragged to another cell or slot. So can an item already there (9ap: a rearrangement, moved only on "Move").
- Text remains only for warnings and refusals, each under the greyed tile of its item.
- The items without either are moved even when others cannot be, after a yellow warning that names what will and will not be moved.
- The items of the series are tiles that a click includes or excludes. All are included at first. The preview follows the included ones only.

### Periodic refresh

- The status and the current page of a history refresh every 5 s while their tab is shown.
- A form being typed is never overwritten.

## 11. Accessibility (`ENF-06`)

- Keyboard navigation in the lists.
- Keyboard-operable lists and menus.
- Visible gold focus.
- Error text contrast of at least 5.7:1.
- `title` and `aria-label` on icon-only buttons.
- `aria-pressed` on toggles (the buffer button).
- A real checkbox inside the clickable tile of each item of "Move to…".
- `aria-live` on the toasts.
