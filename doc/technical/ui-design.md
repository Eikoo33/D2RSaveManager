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
| *(item move)* | the item move (Transfer tab, buffer, "Move to…", pick checkboxes) |
| *(character statistics)* | the character statistics |
| *(favourite lists)* | the favourite lists (Backlog task TASK-26) |
| *(mercenary information)* | the mercenary information |
| *(character sheet in tabs)* | the character sheet split into tabs |
| *(quests and waypoints)* | the Quests and Waypoints tab |
| *(skill trees)* | the Skills tab |

## Contents

- [1. Principles](#1-principles)
- [2. Palette](#2-palette)
  - [Backgrounds, borders and text](#backgrounds-borders-and-text)
  - [Colours with a meaning](#colours-with-a-meaning)
  - [Damage colours](#damage-colours)
  - [Item qualities](#item-qualities)
  - [Character classes](#character-classes)
  - [Other fixed colours](#other-fixed-colours)
- [3. Typography and general shapes](#3-typography-and-general-shapes)
  - [Fonts](#fonts)
  - [Panels](#panels)
  - [Radii and shadow](#radii-and-shadow)
  - [Size variables](#size-variables)
  - [Scrolling and empty lists](#scrolling-and-empty-lists)
- [4. Meaning of the outlines and marks](#4-meaning-of-the-outlines-and-marks)
  - [States of an item](#states-of-an-item)
  - [Details of some marks](#details-of-some-marks)
- [5. Buttons and controls](#5-buttons-and-controls)
  - [Kinds of buttons](#kinds-of-buttons)
  - [Rules](#rules)
  - [States and fields](#states-and-fields)
  - [Home-made lists and menus](#home-made-lists-and-menus)
- [6. Badges](#6-badges)
  - [Global variants (`style.css`)](#global-variants-stylecss)
  - [Variants scoped to their component](#variants-scoped-to-their-component)
  - [Other pills](#other-pills)
- [7. Screen layout](#7-screen-layout)
  - [Components named in this section](#components-named-in-this-section)
  - [7.1 Application frame (`App`)](#71-application-frame-app)
  - [7.2 Characters tab (`CharactersView`, `FolderSidebar`)](#72-characters-tab-charactersview-foldersidebar)
  - [7.3 Character sheet (`CharacterDetail`, `CharacterLayout`, `EquipmentDoll`, `ItemGrid`, `FreeSpacePanel`)](#73-character-sheet-characterdetail-characterlayout-equipmentdoll-itemgrid-freespacepanel)
  - [7.4 Shared stash sheet (`StashDetail`)](#74-shared-stash-sheet-stashdetail)
  - [7.5 Items tab (`ItemsView`)](#75-items-tab-itemsview)
  - [7.6 Dialogs (`SettingsDialog`, `AboutDialog`, `DialogHost`, `ItemMoveDialog`)](#76-dialogs-settingsdialog-aboutdialog-dialoghost-itemmovedialog)
  - [7.7 Backups and Scans tabs (`BackupView`, `BackupSettings`, `BackupRestore`, `ScansView`, `HistoryPager`)](#77-backups-and-scans-tabs-backupview-backupsettings-backuprestore-scansview-historypager)
  - [7.8 Transfer tab *(item move)* (`TransferView`, `MoveView`, `BufferPanel`, `FavouritesPanel`, `OwnerPanel`, `FavouritesView`)](#78-transfer-tab-item-move-transferview-moveview-bufferpanel-favouritespanel-ownerpanel-favouritesview)
  - [7.9 Recurring blocks](#79-recurring-blocks)
  - [7.10 Collection tab: collection not started yet](#710-collection-tab-collection-not-started-yet)
  - [7.11 Collection tab: statistics (`CollectionStats`, `CollectionBar`, `CollectionProgressChart`)](#711-collection-tab-statistics-collectionstats-collectionbar-collectionprogresschart)
  - [7.12 Collection tab: the wall (`CollectionWall`, `CollectionTile`, `CollectionEntryDetail`)](#712-collection-tab-the-wall-collectionwall-collectiontile-collectionentrydetail)
  - [7.13 Collection tab: restore of a backup (`CollectionRestoreDialog`)](#713-collection-tab-restore-of-a-backup-collectionrestoredialog)
  - [7.14 Collection tab: dated collection and trophies (`CollectionSelector`)](#714-collection-tab-dated-collection-and-trophies-collectionselector)
- [8. Images and icons](#8-images-and-icons)
  - [Item images](#item-images)
  - [Other icons](#other-icons)
  - [Accessibility of icons](#accessibility-of-icons)
- [9. Dialogs, menus and messages](#9-dialogs-menus-and-messages)
  - [Dialogs](#dialogs)
  - [Toasts](#toasts)
  - [Text of the messages](#text-of-the-messages)
- [10. Interaction patterns](#10-interaction-patterns)
  - [Keyboard](#keyboard)
  - [Multiple selection of characters](#multiple-selection-of-characters)
  - [Checkboxes shown on hover](#checkboxes-shown-on-hover)
  - [Navigation](#navigation)
  - [Drag and drop](#drag-and-drop)
  - [Favourite lists](#favourite-lists)
  - [Picking](#picking)
  - ["Move to…" preview](#move-to-preview)
  - [Periodic refresh](#periodic-refresh)
- [11. Accessibility (`ENF-06`)](#11-accessibility-enf-06)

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
- **`--error`**: the text of an error message (`.error-text`). Its contrast is at least 5.7:1 on the panels ([`ENF-06`](../functional/functional-specification.md#enf-06)).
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
- **`--unusable-bg`** *(unusable items)*: the background of an item tile when its wearer does not meet the item's requirements (`.tile.unusable` of `ItemGrid` and `EquipmentDoll`). It is like the red background of the game.
  - It is kept on hover.
  - An unusable item that is also the item shown keeps this red background under the blue outline of `.sel`. The `.unusable` rule comes after `.sel`, with the same specificity.
  - Character sheet only (Overview, Character and Mercenary tabs), never in the Transfer tab.
- **`--selected`**: the item shown (selected, its card displayed) in a layout.
  - A 2 px outline of its tile (`.sel` of `ItemGrid` and `EquipmentDoll`), over a dark blue background `rgba(24, 40, 78, 0.9)`.
  - It is distinct from the gold of picked items, the cyan of the buffer and of arriving items, the white footprint and the red of unusable items.
  - The same outline marks the tile of the collection wall whose detail is open (section 7.12).
- **`--blue`**: a secondary accent. *(character statistics)* A statistic raised by the items: "With items" column of `StatsPanel`, like the blue of the game's character screen.
- **`--q-set-bonus`**: the bonus of a whole set, which depends on the number of pieces worn ("Tal Rasha's Wrappings (3 pieces)").
  - Used in the compositions: detail of a statistic, composition of a skill level, skills summary. Global class `.q-set-bonus`.
  - It is the game's gold, rgb(199, 179, 119): the game writes these lines with it.
  - Its colour code is `ÿc4`: the code the game puts in a text to switch to that colour.
  - The own set bonus of an item stays set green (`q-set`), as in the game.
- **`--charm`** *(charm sources)*: the whole line (name and value) of a source that is a charm, in a composition. Global class `.tone-charm`.
  - A charm is a small, large or grand charm, of any quality.
  - The compositions are: detail of a statistic, composition of a skill level, item bonuses of the skills summary.
  - A **dark** blue, distinct from `--blue` (raised by items) and from the magic blue `--q-magic`.
  - Contrast: 4.2:1 on the tooltip background `rgba(8, 7, 6, 0.96)`, 3.9:1 on `--panel`, 3.6:1 on `--panel-2`.
  - In the same compositions, two other sources have their own tone:

    | Source | Class | Colour |
    |---|---|---|
    | Hellfire Torch | `.tone-torch` | orange, `--q-crafted` |
    | Annihilus | `.tone-annihilus` | yellow, `--q-rare` |

### Damage colours

*(mercenary information)* One variable per damage type, as in the game:

| Variable | Value | Damage type |
|---|---|---|
| `--dmg-fire` | `#ff5a4a` | fire |
| `--dmg-cold` | `#6f8cff` | cold |
| `--dmg-lightning` | `#ffef5a` | lightning |
| `--dmg-poison` | `#3ee63e` | poison |
| `--dmg-magic` | `#ffa83a` | magic |

They colour:

- the value of a damage line of the mercenary, in the colour of its type (physical damage stays in `--text`);
- the element of a skill in its detail: "Type" row of `SkillDetails` (the detail of a chosen skill).

They never carry the meaning "raised" of `--blue`.

### Item qualities

Classes `.q-<quality>` of `style.css`, used for the names, the tile borders and the badges. The class of an item comes from `qualityClass` (`store.ts`), so every screen that shows an item name follows the same rule:

1. a runeword takes `.q-runeword`;
2. otherwise a rune (category `rune`) takes `.q-rune`, whatever its quality: the game writes rune names in orange;
3. otherwise the item takes the class of its quality.

The tile of an item in a grid takes its border from `qualityClass` called without the category. So a rune keeps the border of an ordinary item (`.q-normal`). Only its name is orange. The grids (`ItemGrid`) are the inventory, personal stash, cube, shared stash tabs, Transfer tab and Move to preview.

| Quality | Class | Colour |
|---|---|---|
| unique | `.q-unique` | `#c8b07a` |
| set | `.q-set` | `#4fd04f` |
| rare | `.q-rare` | `#f2e35a` |
| magic | `.q-magic` | `#8484ff` |
| crafted | `.q-crafted` | `#ffa53a` |
| tempered | `.q-tempered` | `#e08cff` |
| runeword | `.q-runeword` | `#c8b07a` |
| rune | `.q-rune` | `--q-rune`, which is `var(--q-crafted)`: the orange of crafted items, `#ffa53a` |
| normal and superior (gems and other normal items included) | `.q-normal`, `.q-superior` | `#e6e6e6` |
| inferior | `.q-inferior` | `#8d8d8d` |

### Character classes

The name of a character is in the colour of its class, on the cards and in the title of the sheet. The class portrait has a border of that colour. The colours are in `CLASS_COLOR` of `classIcons.ts`, one colour per class. `classColor` reads them: it gives the colour of a class id.

### Other fixed colours

| Colour | Where | Meaning |
|---|---|---|
| `#ffcc66` | text of a notice or of a `warn` badge | a warning (warnings stay yellow) |
| `#ffd98a` | text on the yellow banner | a warning |
| `#ffcc66` | ★ mark of a quest reward still to collect (*quests and waypoints*) | something to do in the game, never the gold of what is chosen |
| `#2f7a3a` 2 px dashed border, `rgba(24, 92, 38, 0.45)` background | free spots of a mule (dark green, dotted) | free room, distinct from the bright green of sets |
| `#ffb3ab`, `#ffd5d0` | text on a red background: banner "backend unreachable", error toast | the text stays light |
| `#9fd49a` | the detected git repository of the Backups settings, the outcome of a restore, the bar and the percentage of a complete collection or category | a success: a soft green, paler than the green of sets |

## 3. Typography and general shapes

### Fonts

| Element | Style |
|---|---|
| text | `'Segoe UI', system-ui, …`, 14 px, line height 1.45 |
| titles (`h1`–`h3`) | serif `Georgia`, weight 600, letter spacing 0.02em |
| application title | gold, 19 px, next to the 32 px logo |
| *(favourite lists, TASK-26)* item names in a list (`.item-name`, global rule of `style.css`) | serif `Georgia`, weight 600 |
| panel titles (`.panel-title`, global rule of `style.css`) | 11.5 px, upper case, letter spacing 0.08em, `--muted`, 5 px below |
| keys (`kbd`) | monospace 11.5 px, framed, bottom border 2 px |

- **Item names in a list** are in Georgia 600 so that the colour of the quality reads: a unique is almost white, in a thin stroke. They are used in the rows of the Items tab, the entries of the Favourites sub-tab and of the favourites panel, and the results of the item search.
- **Panel titles** are a global rule of `style.css`. The components only add their layout:
  - `CharacterLayout` (the item layout of an owner): a flex row for the I / II toggle;
  - `BufferPanel` (the buffer of the Transfer tab): no bottom margin in its head row.

  A count follows in parentheses: "Inventory (12)".

### Panels

`.panel` is a global rule of `style.css`:

- `--panel` background, 1 px `--border` border, radius `--radius` (8 px), padding 10 × 12.
- Every panel is framed:
  - the equipment, mercenary, inventory, cube and personal stash panels of `CharacterLayout` (character sheet and Transfer tab);
  - the statistics panels of the Character and Mercenary tabs of the sheet;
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
| `--list-min-height` | 300 px | minimum height of an item list on a sheet (section 7.1) |
| `--page-width` | 1180 px | width of the centred pages, `.centred-page` (section 7.8) |
| `--tile-width` / `--tile-height` / `--tile-gap` | 220 / 64 / 6 px | the item tiles of `.tile-grid` |

### Scrolling and empty lists

- Scrolling areas: class `.scroll` (thin scroll bar in `--border-strong`).
- An empty list shows a centred muted text (`.empty`).
- When the mode shown has no save at all, that text names the mode instead: "No save in Reign of the Warlock, Hardcore."
  - It replaces the text of the list: characters, shared stashes, items, dated backups.
  - So the user never reads "no result for this search" in a mode that is empty.
  - The Move sub-tab of Transfer shows the same sentence as a muted line under its help. Otherwise its owner panels would stay blank.

## 4. Meaning of the outlines and marks

The same item can be shown, picked, in the buffer and dragged at the same time. Each state has its own mark, so they never hide each other.

### States of an item

| State | Mark | Where |
|---|---|---|
| Ordinary item | 1 px border in the colour of its quality (`currentColor`), dark background, lighter on hover. A rune keeps the white border of a normal item | `ItemGrid` (item grid), `EquipmentDoll` (equipment doll) |
| Item shown (selected, its card displayed) | **blue** outline in a layout, warm background in a list (details below) | sheets, layouts, Items tab |
| Ethereal item | tile at 70 % opacity | layouts |
| Hidden item of a grid, of the equipment or of a shared stash tab | a tile like any item (details below) | layouts |
| Cells taken by a hidden item that is not served (no record) | hatched cells, dashed border (`.hidden-cell`), tooltip "Miscellaneous item (not listed)" | layouts |
| Free spots of a size (mule room) | dark green cells with a 2 px dotted border (`.spot`), shown while a size is hovered. The border is drawn inside the spot, so the spot keeps the size of its cells | character sheet of a mule |
| *(item move)* Item picked for a move | **gold** inset outline (`.picked`); gold border of its row | lists, layouts |
| *(TASK-49)* Duplicated identifier (`duplicateId`) | **orange** ⧉ mark (details below) | lists, layouts, buffer, Items tab |
| *(TASK-50)* Character present in several folders (`homonymFolders`) | **orange** badge "⧉ n copies" (details below) | character cards, character sheet |
| *(item move)* Item in the buffer | **cyan** inbox mark in the top right corner of its image (`BufferMark`), and on its banner (`×N` for a group of copies) | lists, layouts, Items tab |
| *(item move)* Arriving item in the "Move to…" preview | **cyan** 2 px outline (`.arriving`) | preview of the dialog |
| *(item move)* Item tile of the "Move to…" series | included, excluded or greyed (details below) | tiles of the dialog |
| *(item move)* Footprint of a dragged item | **white** 2 px frame (`--footprint`), **red** when it would not fit (details below) | every drag and drop: Transfer tab, "Move to…" preview |
| *(item move)* Buffer panel under a dragged item | frame outlined in **white** (details below) | Transfer tab |
| *(favourite lists, TASK-26)* Item in a favourite list (button) | the ★ of its row is **full and gold** (`--gold`, `.star.on`), otherwise a hollow ☆, muted like a `ghost` button. Its tooltip names the lists | lists of the sheets, Items tab |
| *(favourite lists, TASK-26)* Item in a favourite list (mark) | **gold** ★ mark (details below) | lists, layouts, Items tab |
| *(favourite lists)* Entry of a list that holds the item asked by ★ | 1 px **gold** border of its line (`.entry.target`), while the lists are filtered on that item | Favourites sub-tab |
| *(favourite lists)* Entry not found in the saves | the whole line or tile at 50 % opacity (`.missing`), "Not found" under its name (details below) | Favourites sub-tab, favourites panel |

### Details of some marks

**Item shown.**

- In a layout: a **blue** 2 px outline of its tile (`.sel`, `--selected`, offset −1 px), on a dark blue background `rgba(24, 40, 78, 0.9)`.
- An unusable item keeps its red background (`--unusable-bg`) under the blue outline, so as not to duplicate the unusable red.
- In a list: a warm background `#2a2118` over the whole line, buffer button included. On the sheets the line also has a gold-dim border. In the Items tab it has a gold bar on the left.

**Hidden item.** A hidden item is a miscellaneous item ([`RG-OBJ-01`](../functional/functional-specification.md#rg-obj-01): potion, tome, scroll, key, quiver…), neither listed nor counted.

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
| greyed (included but refused or warned) | image and text in grey (`grayscale`, 60 % opacity). Its reason underneath, in error text or in warning yellow |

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

**Entry not found in the saves.** Under its name, "Not found" is followed by " — last seen: owner · place" when a scan found it before (*TASK-26*).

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
  - ▸ / ▾ of the favourites panel (plain `ghost`, not `small`, so that it reads);
  - 📂 and 🗑 of a dated backup, in the Restore sub-tab of the Backups tab.
- **Exception: the buffer button** *(item move)*. `BufferToggle` is icon-only but **framed** (`small buffer-toggle`):
  - an 18 px inbox icon, about 28 px high;
  - grey when the item is not in the buffer;
  - icon and border cyan (`--buffer`) when it is, kept on hover.
- **A link presented as a button** (`a.button`, global rule of `style.css`, About window):
  - the same frame, hover, focus and `small` variant as `button`;
  - text colour `--text`, not underlined;
  - content inline (gap 6), so that an icon can follow the label.
- **A button presented as a link** (`button.link`, global rule of `style.css`). It is used for the item names of the right column of the Skills tab. It is an exception to "a button that carries text is framed".
  - A real button: keyboard reachable, Enter and Space.
  - Neither frame nor background nor padding.
  - The font and colour of its text: muted, or the colour of a set line (set green, or the game's gold for a whole set).
  - On hover and keyboard focus, underlined in gold and the text turned `--gold`, as an owner name (`OwnerLink`).
  - No focus outline: the gold text and underline mark it.
- **Decorative icon.** A text button may start with a decorative SVG icon (`aria-hidden`), at the height of the neighbouring lists: "Select all" / "Unselect all" have a ticked and an empty box.
- **Titles of the item move buttons** *(item move)*. Every button of the item move interface has a native `title`: Transfer tab, buffer panel, selection bar, "Move to…" window.
  - It is a short sentence saying what happens: "Untick every selected item", "Remove every item from the buffer; the items stay in their saves"…
  - A disabled button says why in its `title`. Example: while "Move" of "Move to…" is disabled, its `title` says one of:
    - a move is in progress;
    - the move stopped;
    - no included item fits the destination.
  - An icon-only button's `title` is its action: "Close", "Remove from the buffer".

### States and fields

| Element | Look |
|---|---|
| disabled | 45 % opacity, default cursor |
| focus (`:focus-visible`) on buttons, fields and lists | 2 px gold outline |
| fields and native lists | `--panel` background, `--border` border, radius 6 px |

### Home-made lists and menus

- **Home-made lists** are used where a native `select` cannot draw the content: `SizeSelect` shows the shape of each item size. They have `role="listbox"` and are keyboard-operable ([`ENF-06`](../functional/functional-specification.md#enf-06)).
- **Menus** are `ExportMenu` (export of the results) and *(favourite lists)* `FavouriteListMenu` (the favourite lists). They have `role="menu"`. They close on a second click, Escape, a click elsewhere or a choice.

**Examples.**

- Text buttons, framed: "Select all" / "Unselect all", "Default message", "Cancel" of the dialog boxes and of the settings, "Reset filters" and the search examples of the Items tab.
- Icon-only `ghost` buttons: ✕ to close (`ghost close`), and "?" (a link styled as a ghost button).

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
| `novelties` | header (`App.vue`) | on the Collection tab, the number of finds of the collection not seen yet. Tooltip and label: "N new finds", or "1 new find" | gold on gold-dim, like `copies`. The count draws the eye but is not a warning |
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
| `DataPanel`, `DataImportDialog` | the Data tab of the Settings dialog, the window "Import data" |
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
| `CollectionWall`, `CollectionTile`, `CollectionEntryDetail` | the wall of the Collection tab, one of its tiles, the detail of a found entry |
| `CollectionRestoreDialog` | the window "Restore a backup…" of the Collection tab: the backups of the collection |
| `CollectionSelector` | the top of the card of the Collection tab: the list of the collections shown, the buttons and the state of the dated collection |

The recurring blocks are described in section 7.9.

### 7.1 Application frame (`App`)

#### Whole page

The page is a column of the window height (`100vh`): header, banner (when needed), content.

- The content takes the rest of the height (`flex: 1`, `min-height: 0`).
- Each tab scrolls inside itself. The page never scrolls.

#### No content out of reach

Whatever the window height, every region whose content can exceed it is a scroll container with the thin `.scroll` bar (`--border-strong`):

- the left menu;
- the cards area;
- the character and stash sheets;
- the Items filters, list and preview;
- the Transfer, Backups and Scans tabs: each scrolls as a whole (for Backups, the panel under its sub-tab bar).

On a sheet, the item list keeps a minimum height (`--list-min-height`, 300 px, `style.css`) instead of collapsing to 0:

| Window | What happens |
|---|---|
| the statistics, the layout and this minimum do not fit | the **whole sheet scrolls** (`.detail.scroll`) and the list keeps its own scroll |
| tall enough | nothing changes: the list takes the rest of the height, the sheet does not scroll |

#### Header of the application

Left → right, vertically centred, gap 16 (8 between lines), padding 10 × 18, bottom border, brown gradient:

1. **Brand**: 32 px logo, then the gold title (19 px), gap 10.
2. **Tabs** (12 px from the brand, gap 4): Characters, Items, Collection, *(item move)* Transfer, Backups, Scans.
   - Each tab is a button padded 6 × 14, muted and unframed.
   - The active one is gold, framed (`--border-strong`), on a `--panel-3` background.
   - Collection carries the badge of its **novelties** (`novelties`, section 6), after its label and a space. The badge counts the finds of the collection of the mode shown that the user has not seen yet.
   - The badge is absent at 0. It disappears as soon as the user consults the tab. This holds also when a scan records a find while the tab is shown.
3. A spacer pushes the rest to the right.
4. **The game mode block** (`.mode`), three lines:
   1. the mode shown, written in full ("Reign of the Warlock · Softcore"): gold, 12.5 px;
   2. the two selectors (kind of game, softcore or hardcore) and the framed `small` button "Switch":
      - this line is absent while the mode is locked;
      - a switch shows the mode asked, even without any save;
      - if the status still shows another mode, an info toast names the mode asked and the mode shown instead;
   3. the **statistics** (12.5 px, muted).
5. The yellow **"game running"** badge, while the game runs.
6. **Four buttons**, all `ghost`:

   | Button | Action |
   |---|---|
   | ⟳ | rescan; its `title` gives the last and next scans |
   | ? | downloads the user guide as a PDF. It is a link `a.ghost`, drawn exactly like the ghost buttons: it leads to a file rather than acting in the page |
   | ⚙ | settings |
   | ⓘ | about |

On a narrow window the header wraps (`flex-wrap`) instead of overflowing. The tabs, the statistics and the buttons go to the next line, and the tabs themselves wrap if needed.

#### Banner

Full width under the header, one line (padding 8 × 18, 13 px, gap 10):

| Banner | Background | Content |
|---|---|---|
| backend unreachable | red `#3a1714` | |
| saves folder missing | yellow `#33280f` | the path in `code`, and a small "Change" button that opens the settings |
| *(new version banner)* a newer version is published ([`EF-ETAT-04`](../functional/functional-specification.md#ef-etat-04)) | turquoise `#0f3236`, text `#8fe3dc` (9.3:1) | see below |

The new version banner (`UpdateBanner`) shows:

- the version;
- an underlined "Download" link (`#b5f0ea`, 10.9:1) to its GitHub release;
- at the right end, a ✕ (`ghost`, in the colour of the text) that ignores this version.

It comes after the red and yellow banners.

#### Content

- The six tabs are kept alive (`KeepAlive`): coming back to a tab finds it as it was left.
- The active tab is remembered (`localStorage`).
- A click on an owner name anywhere switches to Characters.

#### Place of the toasts

- Fixed at the bottom right, 18 px from both edges.
- Stacked in a column (gap 8), 440 px wide at most, `z-index: 200`.
- Each toast is padded 10 × 14, radius 8, with a shadow.
- A toast that stays until closed has a ✕ button at its top right (section 9).
- They slide up 8 px and fade in 0.2 s.

#### Place of the dialogs

The Settings dialog, the About window and `DialogHost` are mounted at the end of the frame, above everything but the toasts (section 7.6).

### 7.2 Characters tab (`CharactersView`, `FolderSidebar`)

#### Columns of the Characters tab

A CSS grid, full height:

| State | Columns |
|---|---|
| list alone | menu 240 · list `minmax(0, 1fr)` · (no sheet) |
| a character sheet open | menu 240 · list **300** · sheet `minmax(0, 1fr)` |
| Shared stash view with a stash sheet open | menu 240 · list 300 · sheet `minmax(0, 1fr)`: the same columns as with a character sheet open, so that the layouts of the sheet get the width |

There is no breakpoint: the menu stays 240 px and the list stays 300 px whatever the window width.

#### Left menu (`FolderSidebar`)

Top → bottom, padding 14 × 10, gap 8, right border, translucent panel background.

- It holds within the tab height. The page never grows.
- It scrolls on its own (`overflow-y: auto`, thin `.scroll` bar) when its entries exceed the window height: many folders, or a small window.

Its content, top → bottom:

1. **Section title**: 11 px, upper case, faint.
2. **The folders**, one row each, gap 2 between rows. A row is padded 7 × 8, radius 6, gap 8. Left → right:
   1. 18 px icon: crossed swords for the active saves, a folder for an archive;
   2. label: takes the rest, ellipsis on one line;
   3. the fold chevron ▾: active saves only, turned −90° when folded;
   4. the character count (12 px, muted) at the right end. On an archive folder, hovering hides the count and shows ✎ and ✕ (`ghost small`) in its place. ✕ is disabled on a folder that lists characters or holds saves of other game modes. Its `title` then gives the reason.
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
   - badges: wrapping, gap 4, 6 px above. In order: mule, free-room count with the item shape, dead, ladder, RotW (Reign of the Warlock, a save of game version 3), partial, item count;
   - the date (11.5 px, faint).
3. **Checkbox**, in the top right corner, 8 px from the edges. It is hidden at rest (see "Checkboxes shown on hover" in section 10).
4. **Hardcore banner**, on a hardcore character only: a red banner with a white skull, torn at the bottom, as in the character list of the game. 20 × 28 px, hanging from the top edge, 8 px from the right edge. The checkbox then stands to its left (34 px from the right edge), and the name keeps 44 px on its right.

   | Part of the banner | Colour |
   |---|---|
   | cloth | `#d42a1c` |
   | edge | `#7d140c` |
   | skull | `#f4ecdc` |
   | eye sockets, nose and teeth | `#3b0d08` |

   These colours are those of the game's banner. They are not variables of the theme.

States of a card:

| State | Look |
|---|---|
| hover | lifted by 1 px, with a shadow |
| ticked | gold border, warmer gradient |
| open | gold-dim inner ring |

**Shared stash view**:

- the toolbar holds only its title;
- without an open sheet, the cards are in **one column as wide as the widest card, 230 px at least**, with the name on one line;
- with a stash sheet open, the cards take the **300 px** of the list column. The badges wrap on several lines, and a long name wraps inside the card;
- the name is never truncated (no ellipsis);
- dashed border;
- a 30 px chest drawing instead of the portrait;
- badges: archive folder, partial, then the quality-coloured counts.

#### Sheet column (`aside.drawer`)

- Full height, left border, near-opaque background.
- `overflow: hidden`: the sheet scrolls inside itself, as a whole when it does not fit.
- It slides in from 30 px on the right with a fade (0.18 s).
- It holds `CharacterDetail` or `StashDetail`.

**Closing.**

- On closing, the layout leaves its sheet mode at once. So the leaving drawer falls into the third (`auto`) column.
- While it slides out, the drawer is held at `min(720px, 55vw)`. Otherwise the max-content width of its content (layout panels at 100vw) would crush the list.

### 7.3 Character sheet (`CharacterDetail`, `CharacterLayout`, `EquipmentDoll`, `ItemGrid`, `FreeSpacePanel`)

Described in [ui-design-character-sheet.md](ui-design-character-sheet.md#73-character-sheet-characterdetail-characterlayout-equipmentdoll-itemgrid-freespacepanel).

### 7.4 Shared stash sheet (`StashDetail`)

Same frame as the character sheet (padding 16 × 18, gap 10). Top → bottom:

1. **Header**: no portrait. A title block, and ✕ at the top right. The title block holds:
   - the name (h2 22 px gold);
   - "N tabs · M items" (muted);
   - badges: archived in…, file name, gold.
2. **Actions**: one wrapping line (gap 8):
   - first the **tab chips**: pills, padding 3 × 9, 12.5 px, gap 5, wrapping. "All tabs", then one chip per tab with its count (faint, 11 px). The chosen chip is gold. An empty tab is at 55 % opacity;
   - then the filter field: it takes the rest, 160 px at least.
3. `MoveSelectionBar` *(item move)*, the partial-read error line, the "modified" line (12 px, faint).
4. **Body** (below).

#### Body of the stash sheet

A grid of two columns, as on the character sheet, gap 14:

| Window width | List column | Card column |
|---|---|---|
| 1200 px and more | `minmax(0, 1fr)` | **360 px** |
| under 1200 px | `minmax(0, 1fr)` | **300 px** |

Its rows are "layout" (natural height), then "rest". The list scrolls and keeps 300 px at least (`--list-min-height`). Below that height, the whole sheet scrolls, as on the character sheet.

What the body shows depends on the tab chosen:

| Tab chosen | Body |
|---|---|
| **All tabs** or **one normal tab** | layout and list, placed by the width of the sheet (below) |
| **Runes, Gems or Materials** | no layout and no card column. The list takes the whole width |

The card column (`.preview-column`) holds the sticky card, which scrolls inside itself, as on the character sheet.

#### Placement by the width of the sheet

*(Backlog task TASK-51)* The placement depends on the width of the sheet's body. Both views (all tabs, one tab) follow the same rule.

- A container query chooses the placement. There is no JavaScript measure.
- `.detail` is the `stash-sheet` container. Its content width is that of `.body`.

| Sheet | Body width | Placement |
|---|---|---|
| **wide** | at least **766 px** | the layout is in the left column above the list. Its grids wrap within that column. The card column spans both rows |
| **narrow** | below 766 px | the layout spans both columns above them. In the second row, the list and the card column are side by side |

**Wide sheet.**

- 766 px = two layout grids of 190 px (`minmax(190px, 1fr)` of `.layout-grids`) + their 12 px gap + the 14 px column gap of the body + the 360 px card column.
- The card column starts level with the layout, just under the selection bar and the "modified" line. It runs beside the layout and the list down the whole sheet, as on the character sheet.
- Under 1200 px of window width, the card column is 300 px. The drawer then never reaches 766 px, so a single threshold is enough.

**Narrow sheet.**

- Example: the drawer of the Characters tab at a 1440 px window is about 485 px.
- With the card beside it, the left column would be too narrow: 74 px at 485 px. The grids would run under the card.
- The one-tab view follows the same 766 px threshold. Its single grid (at most 340 px) would fit from about 564 px (190 + 14 + 360), but the same threshold keeps the placement from jumping when switching between one tab and all tabs.
- On a narrow sheet, the single grid gets the whole width instead of a squeezed left column.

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

#### Columns of the Items tab

A grid, full height:

| Window width | Filters | Results | Card |
|---|---|---|---|
| 1200 px and more | **290** | `minmax(0, 1fr)` | **360** |
| **under 1200 px** | 250 | the same | 300 |

#### Filters column

On the left. It scrolls. Padding 14, gap 16, right border, translucent panel background. Top → bottom:

1. **Search**: the search field (full width, 15 px, padding 9 × 12), the syntax help (11.5 px, faint), then the **example buttons** (`small`, wrapping, gap 4).
2. **Location**: a segmented control of three buttons of equal width (All, Active, Archived), joined. The chosen one is gold on brown.
3. **Quality**: chips (pills, wrapping, gap 5) coloured by quality, each with its count.
4. **Type**: chips. For a category with sub-types, a second row of chips (with a 26 px icon each), indented 8 px behind a 2 px left border.
5. **Options**:
   - the "ethereal only" checkbox;
   - the "minimum sockets" and "owner" lists. Each is a label followed by its list. The list takes the rest. The owner list is 180 px at most.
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

- The `BufferToggle` *(item move)* follows the row on its right. It stands 16 px from the right edge, like the row's left padding, so that the scroll bar never covers it.
- A `div.result` wraps the row and the button. It carries the bottom rule and the background: hover `--panel-2`, the darker background of a copy, the selection. So the highlight covers the whole line, button included.
- **Under 1200 px** the badges column is hidden: `34px · minmax(0, 1.4fr) · minmax(0, 1fr)`.
- Selected row: a warm background `#2a2118` and a 3 px gold bar on the left, over the whole line (buffer button included).

**Group banner.** Several copies of one unique, set item, runeword… share a banner. It has the same grid:

- a 14 px chevron before the name, drawn in SVG (`.chevron`): a stroked `--faint` "v", 2.5 px stroke, 2 px right margin, turned −90° while closed. *(TASK-26)* It is drawn because Georgia has no "▾" character. The character then falls small on the baseline and reads as a comma once turned;
- `BufferMark` and `FavouriteMark`, with `×N`;
- the badges column is empty;
- the owner column shows a gold "N copies" badge, and under it the owners on one line (ellipsis, "+N" for the rest);
- no buffer button on the banner.

An open banner has a `--panel-2` background. Its copies follow, indented (left padding 34), on a darker background.

#### Card column of the Items tab

On the right: a framed block (radius 8, padding 16, margin 12). It takes the height of its content. Its height stops at the column height (`calc(100% − 24px)`), and then it scrolls. Top → bottom:

1. `ItemTooltip`;
2. the "where" block (13 px, gap 4, 12 px above): owner link and class, location, size, archive badge;
3. `SetPanel`;
4. `UniquePanel`;
5. `RunewordPanel`.

Before a choice, the invitation.

### 7.6 Dialogs (`SettingsDialog`, `AboutDialog`, `DialogHost`, `ItemMoveDialog`)

#### Common frame of the dialogs

All the dialogs share:

- a fixed backdrop over the whole window (60 % black);
- the dialog centred (`place-items: center`), except the Settings window (see the table);
- `--panel-2` background, `--border-strong` border, radius 10, padding 20, shadow;
- content in one column;
- the buttons on the last line, **aligned right** (gap 8): Cancel (framed) first, the main button (`primary`, or `danger`) last;
- Escape or a click on the backdrop closes.

| Dialog | `z-index` | Width | Gap | Position |
|---|---|---|---|---|
| Settings (`SettingsDialog`) | 90 | `min(1000px, 100vw − 32px)`, the same on its three tabs | 16 | centred horizontally, 112 px from the top (below) |
| Import of the data (`DataImportDialog`, opened from the Data tab of the Settings) | 95, inside the Settings window | `min(560px, 100vw − 32px)`, `100vh − 32px` high at most. The content scrolls, the buttons stay at the bottom | 12 | centred |
| About (`AboutDialog`) | 90 | `min(460px, 100vw − 32px)` | 12 | centred |
| Confirmation, alert, prompt (`DialogHost`) | 100 | `min(440px, 100vw − 32px)` | 12 | centred |
| *(item move)* "Move to…" (`ItemMoveDialog`) | 90 | `min(560px, 100vw − 32px)` | 14 | centred |
| Restore of a backup of the collection (`CollectionRestoreDialog`, section 7.13) | 90 | `min(520px, 100vw − 32px)`, `100vh − 32px` high at most, scrolling inside | 12 | centred |

Position of the Settings window:

- It is centred horizontally, at 112 px from the top. It is not centred vertically.
- It keeps the same position on its three tabs.
- It is at most `100vh − 224px` high: the same 112 px are kept under it.
- When the panel of the tab is taller, the panel scrolls inside. The buttons stay visible at the bottom while it scrolls.
- The buttons stick to the bottom of the panel (`position: sticky`). Their line has the opaque `--panel-2` background and 16 px of padding above, so the scrolled content does not show through.

#### Settings

Top → bottom:

1. the title;
2. the three tabs, Settings, Log and Data, in the style of the sub-tabs of the Backups tab (`.tabs`);
3. the content of the tab.

The window keeps the same width on every tab, so that it does not move when the tab changes. The width is the one the table of the Log tab needs.

**Settings tab**, top → bottom:

1. the saves folder: label, field, and a hint with the Windows and WSL paths in `code`;
2. the interface language;
3. the item language and its hint;
4. the note that the scan settings are in the Scans tab and the backup settings in the Backups tab;
5. the mule pattern: the field is red-bordered when invalid, then the error or the hint;
6. the miscellaneous items checkbox and its hint;
7. the lock of the game mode checkbox and its hint;
8. the dated collections checkbox and its hint;
9. the log level and its hint;
10. Cancel / Save.

When the user unticks "Dated collections", Save first asks a confirmation. Its confirm button is "Turn off" (`primary`). The confirmation says what is kept, and what never counts while the setting is off.

- A text field (saves folder, mule pattern) takes the whole width: a Windows path is long.
- A drop-down list (languages, log level) takes the width of its content, 220 px at least, aligned left. Its choices are short: a list stretched over the whole window would be an empty bar.

**Log tab**, top → bottom:

1. one line: the filter by lowest level, the filter by category, then the framed buttons "Refresh" and "Open the logs folder";
2. two faint lines: the hierarchy of the levels, then the level written at present;
3. the table of the events, in a zone at most 60 % of the window height. The zone scrolls under a sticky header;
4. Close, framed, aligned right.

The filter by level of the Log tab is a minimum, and says so:

- each entry names what it shows ("Warning and more serious", "Error only"). It never names a single level, which would read as an exact filter;
- an entry below the level written is marked "(not written at present)". It stays selectable: nothing new is written at that level, but the file may hold older lines.

| Element of the table | Look | Why |
|---|---|---|
| level Error | error text (`.error-text`) | a failure |
| level Warning | warning yellow `#ffcc66` | a warning (warnings stay yellow) |
| levels Information and Debug | the colour of the text | nothing to notice |
| continuation lines | folded. A `small` framed button "Details (n)" unfolds them under the event, in a grey `pre` over the four columns | the error text of git is long and rarely needed |
| order | the most recent event on top | like the histories of the Scans and Backups tabs |

**Data tab**, top → bottom:

1. one sentence on what the export holds and does not hold:
   - it holds the settings, the collections, the favourite lists, the histories;
   - it does not hold the move buffer, the versions set aside, the logs;
2. one line, gap 8, with two framed text buttons:
   - "Export the data…": a link `a.button`. The browser downloads the zip named by the backend;
   - "Import data…": opens the file picker, zip only;
3. while the file chosen is read, "Reading the file…", `--muted`. Both buttons are inactive meanwhile: the link is dimmed to 0.5 and its click cancelled;
4. the message of a refused file, `.error-text`. No window opens;
5. Close, framed, aligned right.

The import of the data never starts from the tab: the file chosen first opens the window "Import data".

**Window "Import data"** (`DataImportDialog`). It shares the common frame of the dialogs. It has two parts:

- the content, items 1 to 6 below. It scrolls on a short screen;
- the foot, items 7 to 9. It stays at the bottom, under a `--border` line. The buttons are always in view.

The window always opens at its top: the title, the origin and the rules are in view. Top → bottom:

1. the title;
2. the origin, `--muted`: the date of the export and the version of the application that made it;
3. the two rules, in the colour of the text:
   - what is listed replaces the files of the application, **without a copy** of what is replaced;
   - what the file does not hold is kept;
4. the settings: either replaced, the paths of another computer imported as they are, or not in the file and kept;
5. "Collections", "Favourite lists", "Histories", each shown only when the file holds one. Each is a `--muted` heading over a framed list: `--border`, `--radius`, `--panel` background, rows separated by a `--border` line, padding 8 × 14.

   | List | Row |
   |---|---|
   | Collections | the game mode, then the imported collection (start, finds), then the current one of that mode in `--muted` (start and finds, "not started" or "cannot be read") |
   | Favourite lists | the game mode in `--muted`, the name, then on the right in `--muted` "replaces the existing list" or "new" |
   | Histories | the history, then on the right in `--muted` "replaces the current history" or "new" |
   | Dated collections | the game mode, then the start of the dated collection of the file, then what becomes of it in `--muted` |
   | Trophies | the game mode, the number of trophies in the file ("3 trophies in the file"), then on the right in `--muted` the number of new ones ("2 new"), or "already there" when none is new |

   "Dated collections" comes after "Collections", only while the setting "Dated collections" is on. Its rows stack their parts, like the rows of "Collections". A file that brings only trophies for a mode shows the game mode alone. A warning line follows when a trophy of the file ends the dated collection in progress. What becomes of a dated collection:

   | Case | Text |
   |---|---|
   | a trophy has its start date | "not put back: a trophy has its start date" |
   | another one in progress, unreadable | "another one is in progress and cannot be read: your choice below" |
   | another one in progress | "another one is in progress, started on …: your choice below" |
   | the one in progress has the same start date | "replaces the one in progress, which has the same start date" |
   | otherwise | "put back" |

   "Trophies" comes after "Dated collections", only while the setting "Dated collections" is on. It has one row per game mode that has trophies in the file. A mode with no trophy in the file has no row. A mode can have a row here without a row in "Dated collections". A count of 1 takes the singular: "1 trophy in the file", "1 new".

6. the choice between the dated collections, whatever the setting (see below). It shows in two cases:
   - the file brings a dated collection for a game mode, and the import must choose between it and the one in progress there. These are the two cases "your choice below" of the table above. The list "Dated collections" shows them only while the setting is on;
   - the application asks for the choice at the import;
7. while the import runs, "Importing the data…", `--muted`, `role="status"`;
8. the message of a refused import, `.error-text`. It wraps anywhere, so a long path stays in the window. The window stays open;
9. Cancel (framed) then "Import" (`danger`), on the right. Cancel has the focus at opening. This focus does not scroll the content.

- **Warning of a collection that loses finds**: the imported collection holds fewer finds than the current one. Its row then gets one more line that gives both numbers. The line is in the warning yellow `#ffcc66`, with a 3 px yellow left border, like the carry-limit warnings.
- **Warning of a dated collection that ends**: a trophy of the file has the start date of the dated collection in progress. The row gets one more line, in the same warning look. This line says that the dated collection in progress ends and is set aside.
- **Choice between the dated collections**: a framed block (`--border-strong`, `--radius`, `--panel` background, padding 12 × 14, gap 8) above the progress line. It holds the question, then two radio buttons, one per line:
  - "Keep those in progress";
  - "Take those of the zip. Those in progress are set aside."

  One answer covers the whole file. No answer is picked at opening. "Import" stays disabled until one is. When the block shows at opening, Cancel keeps the focus it takes at opening. The block also appears when the application asks for the choice at the import. Its first radio button then takes the focus. No error is shown then: the block is the question. When the application refuses again after an answer, its message is shown as for any refusal.
- **"Import" is `danger`**: nothing is set aside, unlike the restore of a character or of a collection. What is replaced is lost.
- **Escape** closes the import window only, never the Settings window under it.
- **Success**:
  - a success toast gives the settings replaced or kept, and the number of collections, favourite lists and histories written;
  - it then says, per game mode, what became of the dated collections: "Game mode {mode}. {sentences}". It says nothing of them while the setting is off, unless the user picked an answer;
  - under the same condition, a game mode that got trophies adds "Trophies added: {count}." to its sentences. A mode that got only trophies gets its own "Game mode {mode}." after the others;
  - the toast stays until the user closes it (section 9);
  - the window closes;
  - the interface follows the settings imported, its language included, without reloading the page.

#### About

Top → bottom:

1. the title;
2. a **centred header** (column, gap 6). A 1 px `--border` separator closes it, 14 px below:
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
2. **The items of the series**, as tiles, always shown:
   - a grid of columns **220 px** wide at least, stretched to the width (`repeat(auto-fill, minmax(220px, 1fr))`, gap 6). Each tile is as high as its content, aligned to the top;
   - a tile is a clickable `label`: min height 64 px, padding 4 × 6, radius 6, gap 8, pointer cursor, `--panel-3` on hover;
   - in it, the checkbox (gold `accent-color`), then the content of a buffer tile (`ItemTile`): 32 px type icon, name in its quality colour, owner, then container. Owner and container are muted, 12 px;
   - states: section 4;
   - under a refused or warned tile (gap 3), its reason, 12 px, padding 0 × 6. A refusal is in error text. Warnings are a yellow list, indented 24 px.
3. **Read error**, if any.
4. **Destination**: two lists side by side, each `flex: 1 1 200px`, wrapping to two lines on a narrow dialog:
   - the owner list: a single list in three groups, active characters, mules, shared stashes. An empty group is not shown;
   - the place list. For a character: inventory, personal stash, cube, Equipment, and Mercenary when it has one. For a stash: its tabs. There is no entry per slot. The slot of each item is chosen automatically, and dragging in the preview changes it.
5. **Layout preview**, centred, never wider than the dialog. Its width is `cols × 34` px: 8 or 6 columns for a doll, the grid width otherwise. It shows:
   - an `EquipmentDoll` or an `ItemGrid`, with the items already there and the arriving ones outlined in cyan;
   - or, instead, the error that prevents drawing it;
   - above it, the message of a cancelled rearrangement (`.error-text`);
   - under it, while a rearrangement exists, a note: the items already there move only on "Move". The note is muted, not in a warning colour: it informs, it does not alert.
6. **Partial-move warning**, when only part of the included items can be moved: some are refused or warned, and at least one is movable:
   - yellow text (`#ffcc66`, a warning, not the error red), a 3 px yellow bar on the left, padding-left 10, gap 4;
   - first line: the items that will be moved, "To be moved (1 of 3): Ring". Excluded items are not counted;
   - second line: the announcement of those that will not, "Not moved (left in place, still selected): the greyed tiles, reason underneath.";
   - the reasons are not repeated: they are under the tiles.
7. **The error that stopped a move.**
8. **Cancel / Move** (`primary`). "Move" is available as soon as one included item can be moved.

### 7.7 Backups and Scans tabs (`BackupView`, `BackupSettings`, `BackupRestore`, `ScansView`, `HistoryPager`)

#### Sub-tabs of the Backups tab

*(restore from a backup)* At the top of the tab, a sub-tab bar:

| Sub-tab (en / fr) | Content |
|---|---|
| **Settings** / « Paramétrage » | first, opened by default: the backup settings, the next backup, the history and git, described below |
| **Restore** / « Restauration » | the dated backups and their characters |

- The bar is in the style of the tabs of the character sheet and of the header (`.tabs`): buttons padded 6 × 14, muted and unframed, gap 4. The active one is gold, framed `--border-strong`, on a `--panel-3` background.
- Roles `role="tablist"` / `tab` / `tabpanel`.
- The bar is aligned on the page below it (1180 px at most, centred, padding 14 22 0). It stays in place: only the panel under it scrolls.
- The last sub-tab chosen is remembered.

#### Restore sub-tab

*(restore from a backup)* The lists use the page frame of the Settings sub-tab, without the card: 1180 px at most, centred, padding 20 22 40. The frame scrolls on its own.

**Header.** One line above the list, 14 px below, aligned right. It holds the framed text button "Open the backup folder" ([`EF-RST-03`](../functional/functional-specification.md#ef-rst-03)), like "Open the logs folder" of the Log tab of the Settings window.

- The button is disabled when the folder cannot be opened: none is set, or it is missing on the disk.
- Its `title` then says why.

**Dated backups.** One framed list: `--panel` background, `--border` border, radius 8, one `--border` separator per backup.

- Each dated backup is a row (padding right 8):
  1. a button without its own frame (padding 9 × 14) that takes the rest of the row: the date in full on the left, the number of characters on the right (muted);
  2. a 📂 icon-only `ghost` button that opens the folder of the backup ([`EF-RST-03`](../functional/functional-specification.md#ef-rst-03)), with a `title` and an `aria-label` naming its date;
  3. a 🗑 icon-only `ghost` button that deletes the backup ([`EF-RST-04`](../functional/functional-specification.md#ef-rst-04)), with a `title` and an `aria-label` naming its date. Its confirmation has a `danger` OK button, like the deletion of a folder. The confirmation names the day and says the backup goes to the Windows Recycle Bin.
- Hover of the row: `--panel-3` background, and the date in gold.
- The empty state is the `.empty` text.
- An error of the list is its `.error-text`, then the muted hint.
- A refused opening of a folder and a refused deletion of a backup share one `.error-text` line, under the header.

**Characters of a backup.**

- A head line (gap 14, 14 px below): "← All backups" (framed, `small`), then the title (h2 18 px gold).
- Then the sections and cards of the Characters tab. The section titles are upper case (11.5 px, muted), with their count and a bottom rule.
- The cards are on a grid `repeat(auto-fill, minmax(230px, 1fr))`, gap 10.
- The cards are read-only.

**Sheet of a backup character.**

A **backup banner** across the top: margin 12 18 0, padding 8 × 12, radius 8. It has the warm background `#2a2118` and the `--gold-dim` border of the selection bar. Left → right, gap 12:

1. "← Characters of the backup" (framed, `small`);
2. "Backup of {date}", in gold, 600 (it takes the rest);
3. **Restore** (`primary`): the main action of the screen. Not `danger`: the restore removes nothing.

Under it (8 px, margin 0 18), the outcome:

| Outcome | Shown |
|---|---|
| success | two lines (below) |
| refusal | one 13 px `.error-text` line |

On success, two lines 4 px apart, both 16 px, 600. They are in the success green `#9fd49a`, the green of a positive state, as the detected git repository of the Settings sub-tab:

1. "{name} restored to {folder}.";
2. where the replaced character was set aside, or that none was replaced:
   - the line names the set-aside folder by its full path;
   - the path is in a 14 px `code` that wraps anywhere and can be selected;
   - the user must keep the path, so it stays on screen rather than in a toast.

The sheet takes the rest of the height and scrolls in itself, as in the drawer of the Characters tab.

#### Common frame of the Backups and Scans pages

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
3. The number of dated backups kept per game mode ([`EF-COP-04`](../functional/functional-specification.md#ef-cop-04)): label, number field (80 px), then its hint under it, always visible.
   - The hint says three things: the count is per game mode, the older dated backups are permanently deleted after each backup, and 0 keeps them all.
   - The field is outside the fieldsets and never greyed out: **Back up now** also deletes the older dated backups.
4. The **"When"** fieldset: border, radius 8, padding 10 14 12, gap 10. It is at 50 % opacity and disabled while the automatic backup is off. It holds:
   - the "at start-up" checkbox;
   - a line "While the game is running: at launch, every [number, 80 px] minutes and when it closes", with its hint;
   - a line "Every day at" (checkbox), then [hour] : [minute] (two lists), with its hint.
5. The **Git** fieldset: the same frame, disabled while the automatic backup is off. It holds:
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

#### Sub-tabs of the Transfer tab

*(favourite lists, TASK-26)* At the top of the tab, a sub-tab bar:

| Sub-tab (en / fr) | Content |
|---|---|
| **Move** / « Déplacer » | first, opened by default: the screen described below |
| **Favourites** / « Favoris » | the Favourites sub-tab, at the end of this section |

- The bar is drawn as the sub-tabs of the Backups tab (`.tabs`): buttons padded 6 × 14, muted and unframed, gap 4. The active one is gold, framed `--border-strong`, on a `--panel-3` background.
- It is aligned on the content of the sub-tab shown (padding top 14).
- The bar stays in place, and only the panel under it scrolls.
- The last sub-tab chosen is remembered.

#### Width of the Transfer tab

| Part | Width |
|---|---|
| content of **Favourites** | **centred**, **1180 px** at most (`--page-width`, the width of the Backups and Scans pages). At least 22 px on each side, as the Backups pages |
| content of **Move** | the **whole width** of the window (padding 14 × 18). It shows two owner layouts side by side, plus the buffer and the card column |
| sub-tab bar | centred on 1180 px on both sub-tabs, like the Backups pages. It lines up with the content of Favourites, not with the full-width content of Move |

- The centring widens the side padding of the scroll container (`.centred-page` of `style.css`). So the scroll bar stays at the edge of the window.
- The columns keep their behaviour on a narrow window: the layouts wrap inside their half.

#### Move sub-tab

The whole tab scrolls: `.move-view`, `height: 100%`, `overflow: auto`, padding 14 × 18, the whole width. It is the scroll container of the tab.

It has **two columns** (CSS grid, gap 16):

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
   - separated by a **vertical rule**: 1 px `--border-strong` (a neutral border, no meaning) on the left of the right panel;
   - 24 px on each side of the rule: padding right of the left panel, padding left of the right panel;
   - the right panel stretches to the height of the row. So the rule goes down to the bottom of the taller of the two.

#### Card column of the Transfer tab

`aside.item-card.panel`, framed. Its width is fixed: 360 px of content plus the frame, `calc(360px + var(--panel-frame))`. It is the only frame of the tab that shows an item card.

- It ends with its content (`align-self: start`), not at the bottom of the tab (TASK-26).
- It stays in view at the top while the tab scrolls: the column itself is `position: sticky; top: 0`.
- A card taller than the visible height is cut at the bottom until the tab is scrolled to its end.

It shows the `ItemTooltip` of the last item hovered. *(favourite lists)* `ItemFavouriteLists` follows under it. The items it follows, and what a click on them does:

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

- columns **220 px** wide at least, stretched to fill the whole width of the panel (`repeat(auto-fill, minmax(220px, 1fr))`). As many tiles per row as fit, and no empty band on the right;
- rows **64 px**, gap 6, wrapping over the available width;
- its height is **fixed at three rows** (`3 × 64 + 2 × 6` = 204 px). It scrolls inside past that.

**A tile**, left → right (padding 4 × 6, radius 6, border, gap 8, drag cursor):

1. a 32 px type icon;
2. a text column of three lines, each on one line with ellipsis:
   - the name, in its quality colour;
   - the owner;
   - the place (container).

   Owner and place are muted, 12 px, line height 1.3, so that the three lines hold in the 64 px row;
3. ✕ (`ghost`).

Shared pieces:

| Piece | Shared with |
|---|---|
| icon and text: `ItemTile` | the tiles of "Move to…" and of the favourites panel |
| grid and frame: the global `.tile-grid` of `style.css` | sizes `--tile-width` / `--tile-height` / `--tile-gap` on `:root` |

Hovering a tile shows its card in the card column of the tab. No tile is outlined.

**Empty buffer**:

- The head keeps its own line.
- Under it, the muted invitation is centred, horizontally and vertically, in an area of exactly the height of the tiles: three rows.
- That height is `--entries-height`, defined once on `.buffer-panel` from `--tile-height` and `--tile-gap`.
- So the panel keeps the same size with or without items. Notices and errors add their lines in both cases.

#### Owner panel

Top → bottom (gap 10):

1. **The owners**, on one row (flex, gap 8):
   - two lists, active characters and mules, sharing the width equally, in the usual `select` style. An empty list is not shown;
   - a list on its prompt ("Active character…", "Mule…") is muted (`--muted`, its options in `--text`);
   - only the list holding the chosen owner shows it;
   - one framed text button per shared stash, never stretched, named after the stash. The button of the stash shown is gold with a `--gold-dim` border.
2. For a character, the **carry-limit warnings**: the same yellow lines as on the character sheet (section 7.3).
3. Then one of:
   - the read error;
   - the character's `CharacterLayout` in `movable` mode: equipment with the mercenary below it, inventory with the cube below it, personal stash. A mule has neither the equipment nor the cube. The columns wrap and have fixed widths: `cols × 34` px plus the panel frame;
   - the shared stash tabs, each a framed panel under its title and count. Its 10 × 10 grid is a fixed **340 px** (`flex: 0 0 calc(340px + var(--panel-frame))`). The panels wrap (gap 12 × 16).

**Centring**:

- The layout (the character's columns or the stash tabs) is **centred horizontally** in its half, wrapped rows included (`justify-content: safe center`).
- The owner lists stay above it.
- The character sheet keeps its layout aligned to the left.
- The panel stays inside its half of the tab. The panels wrap first. The half scrolls horizontally only when it is narrower than one panel. Then the layout starts at the left edge (`safe`), so the scroll reaches it.

#### Favourites panel

*(favourite lists, TASK-26)* Framed (`.panel`), a flex column, gap 6.

- **Collapsed by default** (only its head). Its state is remembered.
- **Head**, on one line (gap 6): ▸ (collapsed) / ▾ (open), an icon-only `ghost` button (not `small`), then the title "Favourites" in the panel-title style (no margin).

**Open**, top → bottom:

1. a bar (gap 8): the list choice (a native `select`, 260 px at most) and the small "Put in the buffer";
2. the refusal line (error text);
3. the entries, as tiles **identical to the buffer tiles**: the same grid `.tile-grid`, columns of 220 px at least, rows 64 px, gap 6, the same frame, the same `ItemTile` content.

Differences with the buffer tiles:

- no ✕: the panel is read-only;
- no drag cursor;
- the list has no fixed height: it grows with the list.

**A tile:**

- the 32 px image, taller for an item of three rows or more, as in the buffer;
- the name in its quality colour, in the interface font;
- `×N` in the orange `--duplicate`, 6 px after it, when the item has several copies;
- then the owner, then the place, each on its line with ellipsis (12 px, muted).

**Without a copy**, the tile is at 50 % opacity. Its second line says "Not found". When the item has a last place, the second line says "Not found — last seen: owner", and that place is on the third line.

Hovering a found tile shows its card in the card column. A click does nothing.

#### Favourites sub-tab

*(favourite lists, TASK-26)* The whole sub-tab scrolls: padding 14 at the top and bottom, centred on 1180 px at most.

It has **three columns** (CSS grid, gap 16, aligned to the top):

| Column | Width |
|---|---|
| the lists | 240 px |
| the items of the chosen list | the rest |
| the card column | 360 px plus the frame, as in Move: it ends with its content and sticks to the top |

**Lists column**, top → bottom:

1. the title (h2);
2. the read error;
3. the filter of an item asked by ★, as a **pill**: radius 999, `--border-strong` border, gold text, 12 px, padding 2 4 2 10, gap 4. It reads "Lists of this item", then a `ghost small` ✕;
4. one line per list (below);
5. the refusal line (error text, 8 px above);
6. the new-list form (below).

**A list line** (padding 5 × 8, radius 6, transparent border, pointer cursor, hover `--panel-3`):

- 4 px between two lines;
- 8 px between the parts of a line, below.

The parts of a line, left → right:

- the name (ellipsis);
- its number of items (12 px, `--faint`);
- ✎ and a drawn bin (`ghost small`, gap 2).

| State | Look |
|---|---|
| chosen list | drawn as an active tab: gold text, `--border-strong` border, `--panel-3` background |
| being renamed | the line is a field |

The two tool buttons:

- `.tools button`: inline-flex, centred, 14 px, line height 1, padding 3 × 6, so both have the same size;
- the bin is an SVG `svg.bin`, 14 px, stroked in `currentColor`. So it takes the muted colour of the icon buttons. A 🗑 emoji would keep its own colours.

**New-list form** (10 px above, gap 6, `align-items: stretch`):

- the field takes the line. It is `type="text"`, so it has the field style of `style.css`, like the rename field;
- then the small "New list" button, on one line, as high as the field.

**Items column** (a flex column, gap 10), top → bottom:

1. a head line: the name (h3) on the left, the small "Put in the buffer" on the right;
2. the refusal line;
3. one line per entry (below);
4. "Add items" (h4) and the item search (below).

**An entry line** (4 px between lines, padding 4 × 6, 1 px `--border` border, radius 6, hover `--panel-3`, gap 8):

1. the 32 px image. When the item has several copies, the orange ⧉ (`DuplicateMark`) is in its top left corner, on a dark background, as the layout tiles;
2. a text column:
   - the name in its quality colour (`.item-name`), then `×N` in `--duplicate`;
   - one 12 px muted line per copy, "owner · place". `recordPlace` of `ownerLabel.ts` writes it: the owner, then the place of an item. So an archived owner is followed by its folder;
   - without a copy, "Not found", or "Not found — last seen: owner · place" when the item has a last place. The line is then at 50 % opacity;
3. ✕ (`ghost`), at the end.

The entry of a filtered item has a gold border.

**Item search**: a search field across the width, then one row per result (bottom rule).

- *(TASK-26)* The **whole row is a button** (`button.pick`): no frame nor background of its own, like the item button of the sheet rows. Full width, padding 3 × 4, gap 8, left-aligned. Hover `--panel-3` background, focus the gold outline of the buttons.
- The row shows the 26 px image, then the name in its quality colour (`.item-name`, ellipsis) over "owner · place" (11.5 px, faint). `recordPlace` writes "owner · place", so an archived owner shows its folder.
- A click adds the item to the list shown, without a menu (TASK-26). The row has no + button.

States of a result row:

| Item | Look | Click |
|---|---|---|
| already in the list shown | **marked** with "✓ Already in the list" (below) | does nothing |
| a compact item | the row is disabled: 45 % opacity, its reason as tooltip | — |
| in other lists only | neither marked nor greyed | adds it |

The mark of an item already in the list shown:

- "✓ Already in the list" stands at the end of its row, in gold, 11.5 px, without wrapping. It is also the tooltip of the row;
- the row is not greyed. It keeps its card on hover;
- it has no hover background and a default cursor.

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
  | *(favourite lists, TASK-26)* "Add to a list…" | opens the menu of the lists (`FavouriteListMenu`) under it |

- That menu has one plain entry per list, then "New list…". The entries have no tick: the picked items may be in some lists and not others.

#### Favourite buttons of a row

*(favourite lists, TASK-26)* `FavouriteButtons`. At the right end of a list row, after the buffer button, never shrinking:

| Button | Look | Action |
|---|---|---|
| ★ | `ghost`. Full and gold when the item is in a list, hollow ☆ otherwise | opens Transfer › Favourites, filtered on that item |
| + | `ghost` | opens the menu of the lists under it |

- On a compact item both buttons stay, disabled (45 % opacity). Their tooltip says why. So the feature is seen and its absence explained.
- The item card carries no button. The card follows the hover, so it changes or disappears when the mouse goes to it.
- The lists of the item are a read-only box under the card (`ItemFavouriteLists`, below), apart from what the game describes.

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

*(favourite lists, TASK-26)* A separate box **under the card** of a read item, wherever one is shown: Items tab, sheets, Transfer › Move and Favourites.

**Place**, 8 px under the element above it:

| View | After |
|---|---|
| Items tab | the `.where` block (owner, location and size lines) |
| sheets | `ItemSize` |
| Transfer | right under the card |

It always comes before `SetPanel` / `UniquePanel` / `RunewordPanel`.

**Shown** only when the item is in at least one list.

**Look**: the frame of the card (near-black background, `--border-strong`, radius 8, `--shadow`), tighter (padding 10 × 16), centred, 13 px.

**Content**: a panel title (11.5 px, upper case, `--muted`), "★ Favourite lists", whose ★ is gold. Then one list name per line, in the order of the lists.

It is read-only: no button, since the card follows the hover.

#### `SetPanel` / `UniquePanel` / `RunewordPanel`

Under the card (12 px above), framed: radius 8, padding 10 × 12, dark background, 13 px.

**Title line**:

- the name on the left: set green / unique gold / runeword colour, Georgia 14.5 px. The unique and the runeword have their 26 px icon;
- the count on the right: "n of N owned" / "N copies" / "Family · N copies" (the family of the base: weapon, body armour, helm, shield).

**`SetPanel`** (the members of a set): one block per member (gap 8), each with a 2 px left border (set green for the shown item):

- 26 px icon, name, base (faint);
- then its owners (12.5 px), or "none".

**`UniquePanel`** (the copies of a unique): "only copy" when alone, then the owners. A 2 px left border in the unique colour runs beside them.

**`RunewordPanel`** (the copies of a runeword on a base of the same family): the same box, with the runeword colour for the name and the left border.

**An owner line** is an `OwnerLink` (a link that opens the owner's sheet) with its location and an archive-folder badge. The shown copy is gold and bold.

#### Small blocks

| Block | What it is | Look |
|---|---|---|
| `ItemBadges` | the status icons of an item | pills (padding 2 × 6, 11.5 px, gap 4 × 6) that wrap when they do not fit |
| `ItemTypeIcon` | the image of an item type | a framed square of 32 px (26 px `small`). The image fills 82 % at most, a pictogram 62 % |
| `BufferToggle` *(item move)* | puts an item in or out of the buffer | about 28 px high (18 px icon, padding 4 × 6), never shrinking, at the right end of a list row |
| `BufferMark` *(item move)* | the item is in the buffer | see below |
| `FavouriteMark` *(favourite lists, TASK-26)* | the item is in a favourite list | see below |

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

**`ExportMenu`**:

- its list is at least as wide as the button;
- the frame: `z-index: 30`, `--panel` background, `--border-strong` border, radius 6, padding 4, shadow `0 8px 24px rgba(0, 0, 0, 0.5)`;
- entries padded 5 × 8, radius 4, on one line, hover and focus `--panel-3`.

**`SizeSelect`**:

- the trigger: 34 px high at least, padding 6 × 10, gap 10. It shows the label, the shape of the size cell by cell (4 px cells) and a 12 px chevron. It is gold while a size is chosen;
- its list has the same look as `ExportMenu`. Each option shows its label on the left and the shape on the right.

**`MoveMenu`**: **220 px at most**. Its first option is its label: "Move to…", "Archive to…".

**`FavouriteListMenu`**:

- the frame and the entries of `ExportMenu`;
- 180 px wide at least;
- 2 px between two entries, 6 px between the checkbox and the name inside an entry;
- under + of a row: one checkbox per list, ticked when the item is in it;
- under "Add to a list…": one plain entry per list;
- last, "New list…", which turns into a field and a small "Create" on one line (gap 4, padding 4);
- the keyboard focus goes to its first entry at opening.

### 7.10 Collection tab: collection not started yet

A global collection starts by itself at the first scan that finds saves of its game mode. Until then, the card of the Collection tab shows the blocks below. They come under its title and introduction, top → bottom, 14 px apart:

1. the sentence "No save of this game mode has been found yet. The collection will start by itself at the first scan that finds one.";
2. the list of what there is to find, one bulleted line per category ("Uniques: 409 to find").

There is no button to start the global collection: the user never starts it. Only a dated collection starts on request (section 7.14).

### 7.11 Collection tab: statistics (`CollectionStats`, `CollectionBar`, `CollectionProgressChart`)

The statistics of a started collection sit above the wall, in the card of the tab ([`EF-COL-08`](../functional/functional-specification.md#ef-col-08)). They stay compact, so that the wall is reached without a long scroll.

#### Layout of the statistics

Three panels (`.panel`, gap 12, 14 under the intro), left → right:

1. the summary: the found count and its bar, then the bars of the categories;
2. the last finds;
3. the progress chart.

- The panels sit side by side while each keeps 280 px (`repeat(auto-fit, minmax(280px, 1fr))`). They stack on a narrow window.
- They align at the top. Each keeps its own height.

#### Bars of the collection

| Part | Look |
|---|---|
| found count | "675 / 676 found (99%)", 15 px, gold, like the summary of the tab |
| bar | 6 px high, pill, `--border` border, `--panel-2` background, filled in `--gold-dim` up to the percentage, as the experience bar |
| category row | 12.5 px, numbers in tabular figures. Four columns: label, bar, count (muted), percentage. The rows share one grid, so that they align |
| complete (100 %) | the fill of the bar and the percentage in the success green `#9fd49a` |

The success green marks a complete collection or category.

- The percentage is rounded down, so 100 % only means everything is found.
- When something is found but the percentage rounds down to 0, it shows "< 1%" ("< 1 %" in French). Only 0 found shows "0%".
- There is no new colour: completion is a success. The green of sets stays for set items.

#### List of the last finds

- One row per find. A `--border` line separates the rows. A row holds:
  - the name on its own line, 13 px, in the colour of its kind: unique gold, set green, runeword gold, rune orange;
  - then, 12 px and wrapping: the date and time (faint), the origin as a small `.badge`, and the source (muted).
- The date is absolute, date and time, as in the histories. The list holds finds of several months, and a relative form ("3 days ago") would change while the tab stays open.
- The list scrolls inside its panel beyond 200 px (`.scroll`).
- Empty: one short muted sentence, "No find yet.".

#### Progress chart

| Part | Look |
|---|---|
| curve | a step line, 1.5 px gold, over its area in `--gold-dim` at 35 % opacity. The last point is a gold dot |
| frame | two dashed `--border` lines: the total at the top, 0 at the bottom |
| labels | 11.5 px, faint, tabular figures (below) |
| caption | the numbers in a sentence, 12 px, muted, under the dates |
| size | the SVG takes the width of its panel through its `viewBox` (300 × 100). Its height follows |

The labels of the chart:

- the total and 0 on the left;
- the found count of the last point on the right, at its height, in gold;
- the first and last dates under the chart.

- **A step curve**: the count is cumulative and only rises on the days that hold a find. A sloped line would show finds between two days where there were none.
- **A real time scale**: two points a month apart are a month apart on the chart. So a pause in the hunt reads as a flat step.
- **The full height is the total of the catalogue**: the height of the curve reads as the share of the collection found, not as a growth that always fills the chart.
- One day only: the dot alone, in the middle, with its value. No day: one short muted sentence.

### 7.12 Collection tab: the wall (`CollectionWall`, `CollectionTile`, `CollectionEntryDetail`)

The wall of a started collection ([`EF-COL-05`](../functional/functional-specification.md#ef-col-05) to [`EF-COL-07`](../functional/functional-specification.md#ef-col-07)), under the summary of the tab. Top → bottom:

1. the **filter**: a segmented control of four `small` buttons, joined, like the Location control of the Items tab.
   - The chosen one is gold on brown (`#4a3622`, gold-dim border).
   - On the same line, 16 px to its right, come the two icon buttons "Expand all" and "Collapse all" (see below), 2 px apart.
   - The line wraps on a narrow window;
2. the **groups**, in the order of the tree, each a heading then its tiles;
3. on the right, while an entry is open, the **detail** column.

#### Expand all, collapse all

| Aspect | Choice |
|---|---|
| Button | icon only, `ghost small` (no frame until hovered), 3 px × 5 px padding, centred on the line of the filter |
| Icon | inline SVG, 16 px: a double chevron down for "Expand all", a double chevron up for "Collapse all" (below) |
| Text | none visible: the label is the tooltip (`title`) and the accessible name (`aria-label`) |
| Disabled | when it can change nothing. The global disabled opacity dims the icon |

The icon has the same 2.5 stroke with round caps as the chevron of the group headings. It takes the colour of the button: `--muted`, `--text` on hover.

#### Group headings

| Depth | Look | Indent |
|---|---|---|
| category | Georgia 16 px, gold | none |
| sub-group: a family of the uniques, a set | 14 px, semi-bold, text colour | 12 px |
| type: a type of the uniques (axes, helms…) | 13 px, semi-bold | 24 px |
| tier and deeper: the tier of a type (normal, exceptional, elite). A deeper group keeps this look | 12 px, semi-bold, `--muted` | 36 px |

- The heading is a button without a frame. Left → right:
  1. a 14 px chevron, the one of the group banners of the Items tab, turned −90° while folded;
  2. the label;
  3. "count / total (percent%)" in 12 px `--muted`.
- The count follows the filter:

  | Filter | Count |
  |---|---|
  | All, Found | the found entries |
  | Missing | the missing entries |
  | No longer owned | the entries no longer owned |

- The percentage is that of the count shown. It shows "< 1%" when the count is above 0 and its percentage rounds down to 0.
- The text keeps the same short form under every filter: the pressed filter button says what is shown.
- The `title` of the heading names what is counted ("3 / 10 missing (30%)"), on hover and for a screen reader.
- Hovering the heading turns its label gold.
- The tiles of a group follow its heading, 22 px in, wrapping, with gaps of 10 px between rows and 6 px between tiles.

#### Tile

A compact tile: 86 px wide, at least 86 px high, padding 6 × 4, radius 6, 1 px `--border` border, dark background `rgba(8, 7, 6, 0.55)`.

- **Picture**: 44 px high, at most 64 px wide, kept in its proportions.
- **Name under the picture**, always visible: Georgia 11.5 px semi-bold, two lines at most, centred, in the colour of its quality (unique gold `q-unique`, set green `q-set`, rune orange `q-rune`, runeword `q-runeword`).
  - Most uniques have no picture of their own and show the picture of their base. The picture alone would not tell two uniques of the same base apart. So the name is under the picture rather than on hover.
  - The full name and the state are also its `title` and its accessible name.
  - A long word can be wider than the tile. The browser does not break a word, so it would leave the tile on both sides. Such a name is written smaller:

    | Widest word of the name, at 11.5 px | Size of the name |
    |---|---|
    | 76 px or less (the room inside the padding) | 11.5 px |
    | wider, but 76 px or less at 10.5 px | 10.5 px |
    | wider, but 76 px or less at 10 px | 10 px |
    | wider still | 9.5 px |

  - The widest word counts the width of each letter in Georgia semi-bold. The name breaks at spaces and after a hyphen, so a hyphen ends a word.
  - A missing tile takes the same size as a found one, although its normal weight is narrower.
  - Three names need 9.5 px: "Messerschmidt's Reaver", "Thunderstroke" and "Écorcheur de Messerschmidt". At 9.5 px, "Messerschmidt's" is still 3 px wider than the room on each side. It stays inside the padding.
- **Runeword**: no picture of its own. Its runes are shown side by side, in the order they go into the item, at 24 px each. The tile widens to hold them, six runes at most. Its name is below. The tile also widens for a long name, so its name keeps 11.5 px.
- A found tile is a button: hover gives a `--panel-2` background and a gold-dim border, focus the gold outline of every button.

#### The three states, the novelty and the entry shown

| State | Look | Why |
|---|---|---|
| missing | picture in grey (`filter: grayscale(1)`) at 40 % opacity. Name in `--muted`, normal weight. Not clickable | absent but still readable: the name keeps a 6.7:1 contrast on the tile |
| found, owned | picture and name in colour | the ordinary look of an item |
| found, no longer owned | in colour, dashed `--border-strong` border, and a 12 px circle crossed out in `--muted` in the top right corner | a discreet mark: the entry still counts as found |
| new find (any found state) | gold border, and a "New" pill astride the top edge: 9.5 px gold text, gold-dim border, `--panel-2` background | the gold of the novelties badge of the tab: it draws the eye but is not a warning |
| detail open | **blue** 2 px outline (`--selected`, offset −1 px) on a dark blue background `rgba(24, 40, 78, 0.9)` | the meaning "item shown" of the layouts |

A missing tile opens nothing: its only information, its name, is already on the tile.

#### Detail column

- A 300 px column on the right of the wall, 16 px apart. The wall keeps the rest, and its tiles wrap again. Without an open entry, the wall takes the whole width.
- The column sticks to the top of the page while the wall scrolls (`position: sticky`, 12 px from the top). It scrolls by itself when it is taller than the window.
- A framed block, as the card column of the Items tab: radius 8, padding 14 × 16, dark background, 13 px.
- Top → bottom:
  1. the name (Georgia 15 px, colour of its quality) and the ✕ (`ghost`) on the right;
  2. the find: "Found on", "Origin", "Dropped by" (labels in `--muted`, values in text colour);
  3. the title of the copies (11 px, upper case, faint), then one line per copy, behind a 2 px `--border-strong` left border:
     - a line holds the owner link with its place, the class in faint, the archive-folder badge;
     - the copies socketed in the same item share one line, followed by "×2" in faint, as a quantity of the Items tab;
  4. or "No copy left in the saves." in `--muted`.
- The panel takes the focus when it opens (gold outline). Escape or ✕ closes it and gives the focus back to its tile.

### 7.13 Collection tab: restore of a backup (`CollectionRestoreDialog`)

The way back after a loss of the collection ([`EF-COL-11`](../functional/functional-specification.md#ef-col-11)).

#### Button of the tab

- "Restore a backup…": a framed text button, `small`, on the right of the header of the card, at the height of the title. The title and the introduction keep the rest of the width (gap 14).
- Shown in every state of the global collection read: started, not started, unreadable. A backup helps precisely when the collection is unreadable or lost.
- Hidden while nothing is read, and when the last read failed. The window needs the collection read, to compare the backup with it.
- Hidden while the dated collection or a trophy is shown. The restore is offered from the global collection only. It still brings back the dated collection and the trophies of the backup ([`EF-COL-11`](../functional/functional-specification.md#ef-col-11)).

#### Window of the backups

It shares the common frame of the dialogs (section 7.6). Top → bottom:

1. the title "Restore a backup of the collection";
2. the introduction, `--muted`: what a backup of the collection is;
3. one of:
   - "Loading…", `--muted`;
   - the message of a refused read, `.error-text`;
   - when no backup holds the collection, one `--muted` sentence. It says that no backup holds the collection yet, and that each save backup copies it;
   - the list of the backups of the collection;
4. the choice between two dated collections, only while it is asked (see below);
5. while a restore runs, "Restoring the collection…", `--muted`, `role="status"`;
6. the message of a refused restore, `.error-text`. It wraps anywhere, so a long path stays in the window. The window stays open;
7. "Close", framed, on the right. It has the focus at opening.

The list of the backups takes the look of the list of the Restore sub-tab of the Backups tab (section 7.7):

- a framed block: `--border`, `--radius`, `--panel` background;
- one row per backup;
- rows separated by a `--border` line.

| Row | Look |
|---|---|
| readable backup of the collection | a button over the whole row, without frame, padding 9 × 14. The date on the left, "started on …, N found" in `--muted` on the right ("1 found" for one find). Hover gives `--panel-3` and turns the date gold |
| unreadable backup of the collection | the date, then "cannot be read" in `.error-text`. The button is disabled, dimmed by the global disabled opacity. It has no hover: it cannot be chosen |
| while a restore runs, or while the choice is asked | every row disabled, so that a second restore cannot be sent |

Under the date, a second line tells what else the backup holds. It is `--muted`, 0.92 em. A "·" separates its two parts, as between two facts elsewhere in the application. The parts and the dot are 8 px apart:

| Part | Text |
|---|---|
| its dated collection | "dated collection started on …", or "dated collection: cannot be read" in `.error-text`. Nothing when it holds none |
| its trophies | "trophies: N", or "trophies: cannot be read" in `.error-text`. Nothing when it holds none |
| a trophy of the backup has the start date of the dated collection in progress | a warning on its own line, in the warning yellow `#ffcc66`: restoring it ends the dated collection in progress |

This line is shown only while the tab shows the dated collections: the setting is on and they could be read. Otherwise the row looks as before the dated collections.

#### Confirmation

Choosing a backup opens the confirmation dialog (`DialogHost`, section 9), above the window:

- the title names the date of the backup;
- the text compares both collections:
  - the backup of the collection: start, finds;
  - then the current one: start and finds, or "not started", or "cannot be read";
- the text also says that the current collection is set aside in the data folder, not deleted;
- when the backup holds fewer finds than the current collection, one more sentence says so, with both numbers. It starts with "Warning:";
- the confirm button is "Restore", `primary`, not `danger`. As for the restore of a character, nothing is destroyed: the collection replaced is set aside.

#### Choice between two dated collections

The backup can hold another dated collection than the one in progress. In that case, after the confirmation, the window asks which one to keep. The project's dialogs have no question with two answers and Cancel. So the question sits inside the window, under the list:

- a framed block: `--border-strong`, `--radius`, `--panel` background, padding 12 × 14, gap 8;
- the question, with the start date of the dated collection of the backup;
- two radio buttons, one per line:
  - "Keep the dated collection in progress";
  - "Take the one of the backup. The one in progress is set aside.";
- no answer is picked when the block opens;
- the first radio button takes the focus each time the block opens: after the confirmation, and when the application asks for the choice. So the block scrolls into view, and Escape still closes the window;
- "Cancel" then "Restore", framed, on the right. "Restore" stays disabled until an answer is picked. "Cancel" hides the block and sends nothing.

The block also appears when the application asks for the choice. It asks when the setting is off, or when the dated collection changed since the tab read it. No error is shown then: the block is the question. When the application refuses again after an answer, its message is shown as for any refusal.

#### Outcome

- **Success**:
  - a success toast (section 9) names the backup restored and its number of finds;
  - when a collection was replaced, the toast then gives the full path where it was set aside;
  - it then says what became of the dated collections and how many trophies were added. It says nothing of them while the tab does not show the dated collections, unless the user picked an answer;
  - the toast stays until the user closes it (section 9);
  - the window closes, and the tab shows the collection restored.
- **Refusal**: the message stays in the window, under the list. The backups can be chosen again.

### 7.14 Collection tab: dated collection and trophies (`CollectionSelector`)

The choice of the collection shown, and the start and deletion of the dated collection ([`EF-COL-12`](../functional/functional-specification.md#ef-col-12) to [`EF-COL-17`](../functional/functional-specification.md#ef-col-17)).

#### Place and layout

- Under the header of the card (title, introduction, "Restore a backup…"), 14 px below it.
- One line, wrapped on a narrow window, aligned at the bottom (gap 8 × 14):
  1. the list "Collection shown": a native `select`, 220 px at least. Its label is above it, `--muted`, 12.5 px;
  2. the button of the dated collection, when there is one.
- The `select` takes the padding and the font of a `small` button (3 × 8, 12.5 px), as the game mode picker of the header does. So the button has the same height as the list. Their texts share one baseline. The label above the list is not part of this alignment.
- Under the line, the message of the state, 8 px apart, 13 px.
- While the dated collections are turned off, nothing of this section is shown. The tab then looks as before the dated collections.

#### The list

The list switches the whole card: the statistics and the wall show the collection chosen. It is a native `select`: its entries are plain text.

| Entry | Label |
|---|---|
| the global collection, always first | "Global collection" |
| the dated collection, in progress | "Dated collection, since 12/01/2026, 10:00 AM" (date and time of its start) |
| the dated collection, paused or complete | the same, followed by "(paused)" or "(complete)" |
| each trophy, in the order of their start | "Trophy: 01/01/2026, 08:00 AM to 01/04/2026, 01:30 PM (3 d 5 h)": its start, its end, its duration in days and hours |

- The list is shown only when there is something besides the global collection. Otherwise only the button is shown.
- An unreadable dated collection is not in the list: it cannot be shown.
- The list comes back to the global collection when the game mode shown changes, and when the collection chosen is gone.

#### Buttons

| Button | Kind | When |
|---|---|---|
| "New dated collection" | framed, `small` | no dated collection |
| "Delete the dated collection" | `danger`, `small`: it removes something | the list shows the dated collection in progress or paused, or the dated collection is unreadable |

- An unreadable dated collection is not in the list. Its delete button then shows whatever the list shows.
- No button for a complete dated collection: the next scan makes it a trophy.
- No button while the list shows the global collection or a trophy. A trophy is read-only.
- Both buttons are disabled while their request runs.

#### Messages of the state

| State | Line | Look |
|---|---|---|
| complete | it becomes a trophy at the next scan | `--muted` |
| paused | it resumes at the next scan that reads every save. What was found during the pause does not count | `--muted` |
| unreadable | it cannot be read and can only be deleted | `.error-text` |
| the trophies cannot be read | the trophies cannot be read | `.error-text` |
| a start or a deletion refused | the message of the backend | `.error-text` |

#### Confirmations

Both go through the confirmation dialog (`DialogHost`, section 9).

| Action | Title | Confirm button |
|---|---|---|
| start | "Start a dated collection?" | "Start", `primary` |
| deletion | "Delete the dated collection of {mode}?". It names the game mode shown | "Delete", `danger` |

The text of the start says what a dated collection is:

- it counts only what is found from now on, nothing the saves hold today;
- once complete, it becomes a trophy.

The text of the deletion says:

- the finds and their dates are lost;
- the file is set aside in the data folder;
- the global collection and the trophies do not change.

For an unreadable dated collection, the text of the deletion is another one. It says:

- it cannot be read;
- its file is set aside in the data folder, then deleted;
- the finds and their dates are lost;
- the global collection and the trophies do not change.

#### Outcome

- **Start**: the list shows the new dated collection at once.
- **Deletion**: a success toast gives the finds lost, then the full path where the file was set aside. The toast stays until the user closes it (section 9). The tab shows the global collection.
- **Refusal**: the message of the backend stays under the line, until the next action or a change of the game mode shown. The tab then reads the dated collection, the trophies and the collection shown again. The list and the buttons follow this new read. So they show what the refusal reveals.

## 8. Images and icons

### Item images

An item gets a real image when the game has one. `itemTypeIcon(code, category, hints)` of `itemTypeIcons.ts` chooses the image or the pictogram of an item:

| Folder | Images |
|---|---|
| `assets/items/` | runes, gems, materials |
| `assets/bases/` | weapons, armour, misc |
| `assets/charms/`, `assets/jewelry/` | charms and jewellery, with the variant of the item |
| `assets/uniques/` | the own image of uniques and set items |

Otherwise, a line **pictogram** per category: SVG, stroke 1.5, round caps, in the quality colour. Charm pictograms follow the charm's height (1, 2 or 3 cells).

### Other icons

- **Application icon**: a dark rounded square, a thin gold frame, flames, a wooden chest with gold edges and a red gem.
  - The **detailed** drawing (`favicon.svg`) serves the logo of the header (32 px), the About window (64 px) and the `.ico` from 48 px.
  - A **simplified** drawing serves the small sizes: the browser tab, the notification area and the `.ico` at 16, 24 and 32 px.
  - The simplified drawing has flat-colour flames and one tracing per size, aligned on the pixels. The detailed one would blur at these sizes.
- **Status icons** of an item (ethereal, sockets, skill tab, resistances with their %, the main stats of a charm…): small coloured pictograms with a value. The backend says which statistics (`DescribedItem.badges`). `itemBadges.ts` holds one drawing per statistic.
- **Class portraits** on the cards and the sheets, with the class abbreviation when there is no image.
- **Quest icons** *(quests and waypoints)*: the game's quest-log icons (`assets/quests/<id>.png`, from diablo2.io).
  - 36 px before the name of each quest in the Quests tab;
  - 64 px in the detail of a chosen quest (right column);
  - no image for an unknown quest.

### Accessibility of icons

- Decorative icons are `aria-hidden`.
- An icon-only button always has a `title` and an `aria-label`.

## 9. Dialogs, menus and messages

### Dialogs

| Dialog | `z-index` | Notes |
|---|---|---|
| `DialogHost`: confirmation, alert | 100 | over a backdrop. The "Cancel" button is framed |
| Settings | 90 | under them |
| *(item move)* "Move to…" | 90 | under them, so that the alert of a running game shows above it. A click on its backdrop closes it |
| Restore of a backup of the collection | 90 | under them, so that its confirmation shows above it. A click on its backdrop closes it |
| Import of the data | 95 | inside the Settings window, above it. Escape and a click on its backdrop close it alone |

### Toasts

- At the bottom right (`z-index: 200`, 440 px at most). They fade in 0.2 s.
- How long they stay:

  | Toast | Stays |
  |---|---|
  | a toast, by default | 4.5 s |
  | error | 7 s |
  | some information toasts | their own time, for example 2 s after a reload of the saves |
  | success of a restore of a backup of the collection (section 7.13) | until the user closes it |
  | success of an import of the data (section 7.6) | until the user closes it |
  | success of the deletion of a dated collection (section 7.14) | until the user closes it |

- A toast that stays until closed can be long, with full paths. The user needs time to read it.
- Its close button is an icon-only ✕ (`ghost`), at the top right of the toast. Its accessible name is "Close the message". It is a real button, reached with Tab.
- A long path wraps inside the toast.
- Colours:

  | Toast | Colour |
  |---|---|
  | success | green |
  | error | red |
  | information | neutral (`--panel-3`) |

- *(favourite lists)* An action on several items gives **one** toast. Such actions are "Put in the buffer" of a list and "Add to a list…" of the pick bar.
  - The toast sums up the fate of each item.
  - It has one sentence per outcome that names items: "Put in the buffer: …", "Already in the buffer: …", "Not found: …"…
  - It is a success when at least one item was added.
  - It is an information otherwise.

### Text of the messages

- **Error text**: always the global class `.error-text` (`--error`). Never a local red ([`ENF-06`](../functional/functional-specification.md#enf-06)).
- **Warnings** stay yellow.
- **A read failure of a panel** is a lasting error line in that panel.
- **Messages from the backend** are shown as received: they are already in the interface language.
- *(item move)* **Notices of the buffer** (removed or unverified references): one line each, yellow text, kept until closed by their ✕.

**Where the error text is used.**

- The class `.error-text` is used by:
  - the failed rows of the histories;
  - the sheet read errors;
  - the invalid mule regex;
  - the git repository line in error;
  - the refusal of the start of a collection;
  - the refusal of a file to import or of an import.
- The "unreadable" status of the scans also uses `var(--error)`.
- Examples of yellow warnings: the "folder not found" banner, the "partial" badge, an imported collection that holds fewer finds than the current one.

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
- The server preview checks the drop. A refused drop, or one with warnings, moves nothing and says why.

### Favourite lists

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

- Instead of text, the preview draws the chosen place with the items already there. The arriving items are outlined in cyan, placed one after the other.
- An arriving item can be dragged to another cell or slot. So can an item already there: this is a rearrangement, moved only on "Move".
- Text remains only for warnings and refusals, each under the greyed tile of its item.
- The items without a warning or a refusal are moved, even when others cannot be. A yellow warning first names what will and will not be moved.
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
