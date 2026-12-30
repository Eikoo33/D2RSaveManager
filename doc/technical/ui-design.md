# Interface design

[← Index](../../llm.md)

This document gathers the visual and interaction design of the web interface (`frontend/src/`) as it stands:

- palette and typography;
- windows, buttons, tabs, grids and their marks;
- the windows that open over the page, and the messages;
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
  - [Contrast of the texts](#contrast-of-the-texts)
- [3. Typography and general shapes](#3-typography-and-general-shapes)
  - [Fonts](#fonts)
  - [Windows of a page](#windows-of-a-page)
  - [Panels](#panels)
  - [Radii and shadow](#radii-and-shadow)
  - [Floating elements](#floating-elements)
  - [Textures](#textures)
  - [Size variables](#size-variables)
  - [Growth of the page with the screen](#growth-of-the-page-with-the-screen)
  - [Scrolling and empty lists](#scrolling-and-empty-lists)
  - [Surfaces of the overlay](#surfaces-of-the-overlay)
- [4. Meaning of the outlines and marks](#4-meaning-of-the-outlines-and-marks)
  - [Recessed grids](#recessed-grids)
  - [States of an item](#states-of-an-item)
  - [Details of some marks](#details-of-some-marks)
- [5. Buttons and controls](#5-buttons-and-controls)
  - [Kinds of buttons](#kinds-of-buttons)
  - [Rules](#rules)
  - [States and fields](#states-and-fields)
  - [Tabs and sub-tabs](#tabs-and-sub-tabs)
  - [Choice among views](#choice-among-views)
  - [Home-made lists and menus](#home-made-lists-and-menus)
- [6. Badges](#6-badges)
  - [Global variants (`style.css`)](#global-variants-stylecss)
  - [Variants scoped to their component](#variants-scoped-to-their-component)
  - [Other badges and rows](#other-badges-and-rows)
- [7. Screen layout](#7-screen-layout)
  - [Components named in this section](#components-named-in-this-section)
  - [7.1 Application frame (`App`)](#71-application-frame-app)
  - [7.2 Characters tab (`CharactersView`, `FolderSidebar`)](#72-characters-tab-charactersview-foldersidebar)
  - [7.3 Character sheet (`CharacterDetail`, `CharacterLayout`, `EquipmentDoll`, `ItemGrid`, `FreeSpacePanel`)](#73-character-sheet-characterdetail-characterlayout-equipmentdoll-itemgrid-freespacepanel)
  - [7.4 Shared stash sheet (`StashDetail`)](#74-shared-stash-sheet-stashdetail)
  - [7.5 Items tab (`ItemsView`)](#75-items-tab-itemsview)
  - [7.6 Dialogs (`SettingsDialog`, `AboutDialog`, `DialogHost`, `ItemMoveDialog`)](#76-dialogs-settingsdialog-aboutdialog-dialoghost-itemmovedialog)
  - [7.7 Backups and Scans tabs (`BackupView`, `BackupState`, `BackupRestore`, `BackupHistory`, `BackupSettings`, `BackupSheet`, `ScansView`, `HistoryPager`)](#77-backups-and-scans-tabs-backupview-backupstate-backuprestore-backuphistory-backupsettings-backupsheet-scansview-historypager)
  - [7.8 Transfer tab *(item move)* (`TransferView`, `MoveView`, `BufferPanel`, `FavouritesPanel`, `OwnerPanel`, `FavouritesView`)](#78-transfer-tab-item-move-transferview-moveview-bufferpanel-favouritespanel-ownerpanel-favouritesview)
  - [7.9 Recurring blocks](#79-recurring-blocks)
  - [7.10 Collection tab: windows, collection not started yet](#710-collection-tab-windows-collection-not-started-yet)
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
  - [Keyboard and screen reader in a window](#keyboard-and-screen-reader-in-a-window)
  - [Toasts](#toasts)
  - [Text of the messages](#text-of-the-messages)
- [10. Interaction patterns](#10-interaction-patterns)
  - [Keyboard](#keyboard)
  - [Multiple selection of characters](#multiple-selection-of-characters)
  - [Checkboxes shown on hover](#checkboxes-shown-on-hover)
  - [Navigation](#navigation)
  - [Drag and drop](#drag-and-drop)
  - [Floating card moved by its band](#floating-card-moved-by-its-band)
  - [Favourite lists](#favourite-lists)
  - [Picking](#picking)
  - ["Move to…" preview](#move-to-preview)
  - [Periodic refresh](#periodic-refresh)
- [11. Accessibility (`ENF-06`)](#11-accessibility-enf-06)

## 1. Principles

- **A dark interface in the spirit of the game.** Near-black panels, gold hairlines, a gold double frame around each window, titles in a display font, item names in the colours of the game qualities. Stone, worn metal and an ornament band dress the main surfaces (section 3, [Textures](#textures)).
- **One meaning per colour.** A colour is never reused for another meaning (section 4):

  | Colour | Meaning |
  |---|---|
  | gold | chosen, open, shown or picked |
  | red | an unusable item, a footprint that does not fit, a dangerous action, or an error |
  | cyan | the move buffer |
  | white | where a dragged item would land |
  | green | free room, a success, or set items |

  A blue frame never marks anything. Blue is the gem of the open tab and of the main button, and the colour of a value raised by the items.
- **Shared styles, no local copy.** Colours are CSS variables of `style.css`. Windows, title strips, buttons, tabs, badges, error text, quality colours and the marks of an item are global rules. A component never redefines its own red, its own gold, its own frame or its own button. The test file `localStyles.test.ts` holds the exact list of the literal colours, radii and fonts a component may keep, each with its reason.
- **Square for the page, rounded for what floats.** What is part of the page has square corners. Only what floats over the page is rounded (section 3).
- **The game layout as reference.** Grids keep the size of the game: inventory 10×4, personal stash and shared stash tabs 10×10, Horadric Cube 3×4, equipment doll. Each item is shown at its real size and position.
- **Two languages everywhere.** Every text goes through i18n: `t()` for the interface, `tItem()` for an item card (in the item language). A layout must hold the French texts, which are longer. Labels stay on one line with `white-space: nowrap` where a wrap would break a button.

## 2. Palette

All colours are CSS variables of `:root` in `frontend/src/style.css`. The page declares `color-scheme: dark`.

### Backgrounds, borders and text

| Variable | Value | Use |
|---|---|---|
| `--bg` | `#0b0a09` | background of `body`, under two faint radial gradients: warm red at the top left, gold at the top right. The stone of the page covers it ([Textures](#textures)) |
| `--panel` | `#141210` | windows, text fields, lists |
| `--panel-2` | `#1d1a17` | badges, `kbd` (keys), chips, gauges, a hovered row of a list of results or of a history, a result of "Add items" in the Favourites sub-tab. It is also under the gold of the item shown: a tile of the buffer or of the favourites panel, a row of the open list |
| `--panel-3` | `#26221d` | a hovered `ghost` button, a hovered row of a sheet, of a menu of folders, of the window of the lists or of the results of "Add items", a chosen line |
| `--well` | `#080706` | recessed cells: item grids, equipment slots, tiles of the collection wall |
| `--black` | `#000` | edges and inner shadow of the recessed cells, rim of what floats |
| `--border` | `#3a3127` | ordinary borders, separators, the border of a block inside a block of the character sheet |
| `--border-strong` | `#5a4a30` | a few stronger borders: `kbd`, class portrait, the frame of a character card, a hovered character row, a framed question inside a window |
| `--text` | `#e9dcc0` | text |
| `--muted` | `#bcb09a` | secondary text, `ghost` buttons, tabs at rest |
| `--faint` | `#b4ac9e` | faint text: placeholders, hints under a field, dates, counts of a chip, the "base · quality" line of a row, the place after an owner name, the titles of the filter blocks of the Items tab |
| `--veil` | `rgba(0, 0, 0, 0.6)` | veil over the page, behind a window that opens |
| `--mark-bg` | `rgba(8, 7, 6, 0.8)` | background of a mark in the corner of an item, and of the level in the corner of a skill of the menu |

### Colours with a meaning

| Variable | Value | Meaning |
|---|---|---|
| `--gold` | `#c9a45c` | chosen, open, shown or picked; the frame of a window |
| `--gold-pale` | `#e3c98a` | a highlighted title: title strip, open tab, hovered tab, the title of a skill tree, the current copy of an item |
| `--gold-dim` | `#8a6d3b` | a quieter gold border; the fill of a gauge |
| `--gold-deep` | `#6e5630` | the thin lines of the frames: text buttons, item cards, scroll bars |
| `--gold-bright` | `#ffc433` | the sign of a simulation that is on |
| `--red` | `#d9534a` | borders of what does not fit or is invalid; a value lowered by the items or by a skill; "Unidentified". Never for the text of an error message |
| `--game-red` | `#ff4d4d` | the red of the texts of the game |
| `--error` | `#ff6b5e` | text of an error message; the dot of the band of the overlay while the game does not run |
| `--ok` / `--ok-border` | `#9fd49a` / `#35603a` | what went well, and the border of its badge; the dot of the band of the overlay while the game runs |
| `--warn` / `--warn-border` | `#ffcc66` / `#6b5320` | a warning that does not stop the action, and the border of its badge |
| `--worse` / `--worse-border` / `--worse-bg` | `#f0b765` / `#c98a35` / `#3a2a12` | the worse of two copies compared: its texts, the frame of its card, the background of its band and of its lines |
| `--better-border` / `--better-bg` | `#58a05c` / `#16301a` | the better of two copies compared: the frame and the background. Its texts are in `--ok` |
| `--automatic` / `--automatic-border` | `#9fc7e8` / `#2f4a61` | what the application does by itself, and the border of its badge |
| `--duplicate` | `#ff9a3c` | something duplicated |
| `--buffer` | `#4fc3d9` | *(item move)* the move buffer |
| `--footprint` | `#f4f1ea` | *(item move)* where a dragged item would land |
| `--unusable-bg` | `rgba(150, 18, 14, 0.62)` | an unusable item |
| `--chosen-bg` | `#2a2118` | warm background of what is chosen or open |
| `--spot-line` / `--spot-bg` | `#3f9a4c` / `rgba(60, 170, 80, 0.06)` | free room of a size in the grids |
| `--blue` | `#6a8fd8` | a statistic or a skill level raised by the items |
| `--q-set-bonus` | `#c7b377` | the bonus of a whole set |
| `--charm` | `#4a6fc4` | a source that is a charm |

Where each one is used:

- **`--gold`**:
  - the 1 px border of every window, the line of the open tab, the focus outline;
  - the frame of the item shown and of the picked items, and the mark of the row of the item shown (section 4);
  - the titles of panels and of sections, the name in the header of a sheet;
  - *(character statistics)* a resistance at its maximum: `.capped` of `StatsPanel` (the statistics tables) and of `OverviewSummary` (the summary of the Overview), semi-bold. It wins over the blue.
  - *(character statistics)* the points still to spend: `.remaining` of `StatsPanel`, semi-bold.
- **`--gold-pale`**:
  - the title of a window in its strip, the header of a block of an item card, and the title band of a skill tree;
  - the open tab, a hovered tab, the application name;
  - the open view of a view selector, the hovered line of a floating menu;
  - the copy whose card is shown, in a list of copies;
  - the amount of a gold line, the plate of the pick mark.
- **`--gold-dim`**: the rim of what floats, the selection bars, the "N copies" badge, the fill of the experience and collection bars, the arrows of the skill trees, the line under the title of a skill tree.
- **`--gold-deep`**: the hairline of a text button, the frame and the bands of an item card, the left rule of a list of copies, the thumb of the scroll bars, the lower line of the header.
- **`--gold-bright`**: the sign ⇄ of the exchange of the two weapons (`WeaponExchange`) during the simulation, and nothing else. It is brighter than the other golds, so that it stands out on the stone of its button.
- **`--red`**:
  - borders: a footprint that does not fit, an invalid field, a hovered dangerous button;
  - "Unidentified" on a card;
  - a statistic lowered by the items or by a skill: `.lowered` of `StatsPanel` and of `OverviewSummary`;
  - a negative resistance in the summary of the Overview: `.lowered` of `OverviewSummary` too;
  - the faint background of a scan of the history with an error (6 % of `--red`).
- **`--game-red`**: the red the game writes with, colour code `ÿc1`. The colour code is what the game puts in a text to switch to that colour. It is used in three places:
  - a failed run of the history of the backups: the causes of the failure, the bar on the left of the row and its faint background (7 % of `--game-red`);
  - a requirement of a card that the given wearer does not meet: `.line.unmet` of `ItemTooltip` (the item card);
  - the Warlock class: the name of a Warlock and the border of its portrait (`CLASS_COLOR` of `classIcons.ts`).
- **`--error`**: the text of an error message (`.error-text`), and the dot of the [band of the overlay](#surfaces-of-the-overlay) while the game does not run. Its ratios are in [Contrast of the texts](#contrast-of-the-texts) ([`ENF-06`](../functional/functional-specification.md#enf-06)).
- **`--ok`**: a soft green, paler than the green of sets. It is used for:
  - the detected git repository of the Backups settings;
  - the result of a backup that copied files;
  - the outcome of a restore;
  - a history run that changed something;
  - the bar and the percentage of a complete collection or category;
  - the dot of the [band of the overlay](#surfaces-of-the-overlay) while the game runs.
- **`--warn`**: the text of a notice, of a `warn` badge and of a warning line; the ★ of a quest reward still to collect. It is never the gold of what is chosen.
- **`--duplicate`**:
  - *(TASK-49)* the duplicated identifier mark ⧉ (`DuplicateMark`);
  - *(TASK-50)* the badge of a character present in several folders (`HomonymBadge`);
  - the `×N` of a favourite that has several copies.
- **`--buffer`** *(item move)*: everything related to the move buffer:
  - the buffer button when it is on;
  - the buffer mark;
  - the arriving items of the "Move to…" preview.
- **`--footprint`** *(item move)*:
  - the footprint of a dragged item where it would fit;
  - the frame of the buffer window under a dragged item.
- **`--unusable-bg`** *(unusable items)*: the background of an item tile when its wearer does not meet the item's requirements (`.tile.unusable` of `ItemGrid` and `EquipmentDoll`). It is like the red background of the game.
  - It is kept on hover.
  - An unusable item that is also shown or picked keeps this red background inside its gold frame.
  - Character sheet only (Overview, Character and Mercenary tabs), never in the Transfer tab.
- **`--chosen-bg`**: the open view of a view selector, a chosen chip, the bar of the ticked characters, the hovered line of a floating menu.
- **`--spot-line`, `--spot-bg`**: the free spots of a size in the grids of a character (section 4). The hovered size of the free-space strip takes `--spot-line` too.
- **`--blue`**: *(character statistics)* a statistic raised by the items: "With items" column of `StatsPanel`, like the blue of the game's character screen. It also marks a value raised by the skills: "With skills" column and rows of `StatsPanel`. It also marks the level of a skill or of an aura raised by the items, and an attack rating raised in the Skills block. The summary of the Overview (`OverviewSummary`) uses it in the same cases.
- **`--q-set-bonus`**: the bonus of a whole set, which depends on the number of pieces worn ("Tal Rasha's Wrappings (3 pieces)").
  - Used in the compositions: detail of a statistic, composition of a skill level, skills summary. Global class `.q-set-bonus`.
  - Used in the text of a reference item, for the bonuses of its whole set.
  - It is the game's gold, rgb(199, 179, 119): the game writes these lines with it.
  - Its colour code is `ÿc4`.
  - The own set bonus of an item stays set green (`q-set`), as in the game.
- **`--charm`** *(charm sources)*: the whole line (name and value) of a source that is a charm, in a composition. Global class `.tone-charm`.
  - A charm is a small, large or grand charm, of any quality.
  - The compositions are: detail of a statistic, composition of a skill level, item bonuses of the skills summary.
  - A **dark** blue, distinct from `--blue` (raised by items) and from the magic blue `--q-magic`.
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
| `--dmg-magic` | `#ffa83a` | magic, for the skills only. The magic damage of the items does not count |

They colour:

- the damage of the character and of the mercenary, in the colour of one of its elements ([rule](ui-design-character-sheet.md#defense-attack-rating-and-damage)). Physical damage alone stays in `--text`;
- the title of each type in the detail of a damage;
- the element of a skill in its detail: "Type" row of `SkillDetails` (the detail of a chosen skill).

They never carry the meaning "raised" of `--blue`.

### Item qualities

The classes `.q-<quality>` of `style.css` colour the names, the tile borders and the badges. These colours are those of the game. `qualityClass` (`store.ts`) gives the class of an item. So every screen that shows an item name follows the same rule:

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

The name of a character is in the colour of its class, on the cards, on the rows and in the header of the sheet. The class portrait of the sheet has a border of that colour. On a card and on a row, the portrait has a bar of that colour on its left edge. The colours are in `CLASS_COLOR` of `classIcons.ts`, one colour per class. `classColor` reads them: it gives the colour of a class id.

| Class | Colour |
|---|---|
| Amazon | gold `#d9b04e` |
| Sorceress | blue `#6fa8ff` |
| Necromancer | green `#9bd17a` |
| Paladin | ivory `#f3e7c4` |
| Barbarian | orange `#e8894f` |
| Druid | turquoise `#4fc4b0` |
| Assassin | purple `#c58ae6` |
| Warlock | the red of the game, `--game-red` |

### Other fixed colours

A component keeps a literal colour only when `localStyles.test.ts` lists it with its reason. A colour written in three components or more gets a variable. The main ones:

| Colour | Where | Meaning |
|---|---|---|
| `#211d1a` → `#161412`, `#0c0b0a` | the header (`App`) | its plain plate, and the dark line under it. The worn metal and the gold strip cover them ([Textures](#textures)) |
| `#c9b48c`, `#f0d48a` | the tabs of the header | a tab at rest, the open tab |
| `#3a1714` with text `#ffb3ab` | banner "backend unreachable" | an error over the full width |
| `#33280f` with text `#ffd98a` | banner "saves folder missing" | a warning over the full width |
| `#0f3236` with texts `#8fe3dc` and `#d4f7f3`, borders `#1d5b61` and `#3d8f96` | new version banner (`UpdateBanner`), state "a newer version" of the About window | a notice, in turquoise |
| `#5fd6cc` | the dot of the About button, the mark and the left bar of the state "a newer version" of the About window | the same notice, on a small mark |
| `#9fc7e8` on a `#2f4a61` border | `mule` badge, scheduled trigger of a scan, a modified file of a scan | a light blue, for what is automatic. The trigger badge of a backup takes the same blue from `--automatic` |
| `#a6e0a6` on `#2f7a3a`, background `rgba(24, 92, 38, 0.35)` | free-room badge of a mule card | free room |
| `#9fc4d6` | ethereal status icon | the spectral blue of the ethereal state |
| `#f6ecd4` | text of the main button | light, on its plate |
| `#ffb3ad` on `#1c0f0d`, border `#8a332d` | dangerous button | the text stays light |
| `#1a1408` | the tick of the pick mark | dark, on its gold plate |
| `#d42a1c`, `#7d140c`, `#f4ecdc`, `#3b0d08` | hardcore banner (section 7.2) | the colours of the game's banner |

### Contrast of the texts

The ratios below follow the relative luminance formula of WCAG 2. They are computed from the values of `style.css`. Each ratio is cut after two decimals, never rounded up.

- A translucent background is painted over what lies under it.
- A gradient counts by its lightest stop, where a light text has the least contrast.

**The secondary text (`--muted`) reaches 7:1 on every panel.** Its lowest ratio on a background of the palette is 7.38:1, on `--panel-3` and on `--chosen-bg`. It is under 7:1 in two places that are not panels: the gold highlight of the row of the item shown, and a folder under dragged characters.

**The faint text (`--faint`) reaches 7:1 on every background of the palette too.** Its lowest ratio is 7.02:1, on `--panel-3` and on `--chosen-bg`. It is under 7:1 in one place that is not a panel: the gold highlight of the row of the item shown.

These places are listed below, with the pairs under 7:1.

| Text | `--bg` | `--panel` | `--panel-2` | `--panel-3` | `--well` | floating | `--chosen-bg` | item card |
|---|---|---|---|---|---|---|---|---|
| `--text` | 14.56 | 13.76 | 12.75 | 11.63 | 14.82 | 14.21 | 11.63 | 14.95 |
| `--muted` | 9.24 | 8.73 | 8.09 | 7.38 | 9.40 | 9.02 | 7.38 | 9.49 |
| `--faint` | 8.79 | 8.30 | 7.70 | 7.02 | 8.94 | 8.58 | 7.02 | 9.02 |
| `--gold` | 8.42 | 7.96 | 7.38 | 6.73 | 8.57 | 8.22 | 6.73 | 8.65 |
| `--gold-pale` | 12.23 | 11.55 | 10.71 | 9.77 | 12.44 | 11.94 | 9.77 | 12.56 |
| `--error` | 7.08 | 6.68 | 6.20 | 5.65 | 7.20 | 6.91 | 5.65 | 7.26 |
| `--game-red` | 6.04 | 5.71 | 5.29 | 4.83 | 6.15 | 5.90 | 4.83 | 6.20 |
| `--red` | 4.97 | 4.70 | 4.36 | 3.97 | 5.06 | 4.86 | 3.97 | 5.11 |
| `--ok` | 11.64 | 10.99 | 10.19 | 9.29 | 11.84 | 11.36 | 9.29 | 11.95 |
| `--warn` | 13.26 | 12.53 | 11.61 | 10.59 | 13.49 | 12.94 | 10.59 | 13.61 |
| `--blue` | 6.15 | 5.81 | 5.38 | 4.91 | 6.26 | 6.00 | 4.91 | 6.31 |
| `--charm` | 4.10 | 3.88 | 3.59 | 3.28 | 4.18 | 4.01 | 3.28 | 4.21 |
| `--buffer` | 9.55 | 9.02 | 8.36 | 7.63 | 9.71 | 9.32 | 7.62 | 9.80 |
| `--duplicate` | 9.36 | 8.84 | 8.19 | 7.47 | 9.52 | 9.13 | 7.47 | 9.61 |
| `--q-unique`, `--q-runeword` | 9.36 | 8.85 | 8.20 | 7.48 | 9.53 | 9.14 | 7.48 | 9.61 |
| `--q-set` | 9.86 | 9.31 | 8.63 | 7.87 | 10.03 | 9.62 | 7.87 | 10.12 |
| `--q-set-bonus` | 9.55 | 9.02 | 8.36 | 7.63 | 9.72 | 9.32 | 7.63 | 9.80 |
| `--q-rare` | 14.98 | 14.15 | 13.12 | 11.97 | 15.24 | 14.62 | 11.97 | 15.38 |
| `--q-magic` | 6.33 | 5.98 | 5.54 | 5.06 | 6.44 | 6.18 | 5.05 | 6.50 |
| `--q-crafted`, `--q-rune` | 10.07 | 9.51 | 8.82 | 8.04 | 10.25 | 9.83 | 8.04 | 10.34 |
| `--q-tempered` | 8.82 | 8.33 | 7.72 | 7.04 | 8.97 | 8.61 | 7.04 | 9.05 |
| `--q-normal` | 15.84 | 14.97 | 13.87 | 12.66 | 16.12 | 15.47 | 12.65 | 16.27 |
| `--q-inferior` | 5.96 | 5.63 | 5.21 | 4.76 | 6.06 | 5.81 | 4.76 | 6.11 |
| `--dmg-fire` | 6.41 | 6.06 | 5.61 | 5.12 | 6.53 | 6.26 | 5.12 | 6.58 |
| `--dmg-cold` | 6.47 | 6.11 | 5.66 | 5.17 | 6.58 | 6.31 | 5.16 | 6.64 |
| `--dmg-lightning` | 16.71 | 15.79 | 14.63 | 13.35 | 17.00 | 16.31 | 13.35 | 17.16 |
| `--dmg-poison` | 11.86 | 11.20 | 10.38 | 9.47 | 12.06 | 11.57 | 9.47 | 12.17 |
| `--dmg-magic` | 10.28 | 9.71 | 9.00 | 8.21 | 10.46 | 10.03 | 8.21 | 10.55 |

The two last columns are not variables:

| Column | Background |
|---|---|
| floating | the background of what floats (`.floats`): `rgba(16, 13, 11, 0.98)` at its lightest, over `--panel-3` |
| item card | the background of a block of an item card (`.card-block`): `rgba(6, 5, 5, 0.97)` over `--panel` |

`--gold-dim` and `--gold-deep` colour no text: they draw borders and gauges.

Other backgrounds a text sits on:

| Text | Background | Ratio |
|---|---|---|
| `--muted` (counters of the header) | the header, `#211d1a` at its lightest | 7.81 |
| `--faint` | the header, `#211d1a` at its lightest | 7.43 |
| tab of the header at rest, `#c9b48c` | the header | 8.27 |
| open tab of the header, `#f0d48a` | the header | 11.54 |
| `--gold-pale` (title) | a title strip, `#0f0d0b` at its lightest | 11.99 |
| `--muted` (count of a header) | the header of a block of an item card, `#262828` at its lightest | 6.93 |
| the name of an item, in the colour of its quality | the first band of an item card, `#262828` at its lightest | 4.5 at least. `--q-inferior`, a colour of the game: 4.46 |
| `--text` | a text button, `#100e0c` | 14.18 |
| `--text` | a hovered text button, `#1c1813` | 13.00 |
| text of the main button, `#f6ecd4` | its plate, `#4b4741` at its lightest | 7.84 |
| text of a dangerous button, `#ffb3ad` | `#1c0f0d` | 10.95 |
| the tick of the pick mark, `#1a1408` | `--gold-pale` | 11.31 |
| `#ffb3ab` | the red banner `#3a1714` | 9.36 |
| `#ffd98a` | the yellow banner `#33280f` | 10.71 |
| `#8fe3dc`, and `#d4f7f3` | the new version banner `#0f3236` | 9.27, and 12.03 |
| `mule` badge, `#9fc7e8` | `--panel-2` | 9.74 |
| free-room badge, `#a6e0a6` | its green over `--panel-2` | 9.19 |
| ethereal status icon, `#9fc4d6` | `--panel` | 10.09 |
| `--text` (the value of every status icon, and the pictogram of the socket icon) | the gold highlight of the row of the item shown, at its lightest | 9.31. Hovered: 8.67 in the Items tab, 8.07 on a sheet |
| `--muted` | a history run with an error (6 % of `--red` over `--panel`) | 8.28 |
| `--muted` | the piece shown of a set (7 % of `--q-set` over the item card) | 8.79 |

**Pairs under 7:1.** Each one is listed with the place where it is used and its reason.

| Text | Background, and ratio | Where | Reason |
|---|---|---|---|
| status icons of a statistic, each in the colour that `itemBadges.ts` gives it | `--panel`: 6.10 for `life` and `lifeLeech` (`#ff5a5a`), 5.89 for `mana`, `manaPerKill` and `manaLeech` (`#5a8cff`), 6.50 for `magicFind` (`#8c8cff`) | the pictogram and the value of a status icon on a row of a list | one colour per statistic: the colour tells the statistics apart |
| `--muted` | a folder under dragged characters (14 % of `--gold` over `--panel`): 6.95 | the character count of that folder in the left menu | a transient state: it lasts while the characters are dragged over the folder |
| `--gold` | `--panel-3` and `--chosen-bg`: 6.73 | the line of the open list among the favourite lists, the star of a row with its menu open | gold marks what is chosen. It is an accent on a warm background, not the secondary text |
| `--error` | `--panel` 6.68, `--panel-2` 6.20, floating 6.91, `--panel-3` 5.65 | error messages (`.error-text`), the failure text of a message of the last action, the ✕ of a refused drop (on `--panel-3` when hovered) | a red light enough to read as text and red enough to read as an error |
| `--game-red` | `--panel` 5.71, `--panel-2` 5.29, `--panel-3` 4.83, item card 6.20 | an unmet requirement on an item card, the name of a Warlock, the cause of a failed backup in the history | a colour of the game, kept as the game writes it |
| `--red` | `--panel` 4.70, item card 5.11 | "Unidentified" on an item card, a statistic lowered by the items or by a skill | the red of the game for these two lines |
| `--blue` | `--panel` 5.81, `--panel-3` 4.91 | a statistic or a level raised by the items | the blue of the game's character screen |
| `--charm` | `--panel` 3.88, `--panel-2` 3.59, the composition of a value 4.08 | the line of a charm source in a composition | a dark blue, kept distinct from `--blue` and from `--q-magic` |
| `--q-magic` | `--panel` 5.98, item card 6.50 | names of magic items, the properties of an item card, the text of the status icon of a skill tab bonus on a row of a list | a colour of the game |
| `--q-inferior` | `--panel` 5.63, item card 6.11 | names of inferior items, the base name of a runeword or of a normal item on its card | a colour of the game |
| `--dmg-fire`, `--dmg-cold` | `--panel` 6.06 and 6.11 | a fire or cold damage value | colours of the game |
| `--faint` | the metal of a character card, at its lightest: 6.76 | the number of items and the date of the save on a card | the metal shows under the texts. The ratio stays close to 7:1 |
| class colours of the Barbarian, of the Assassin, of the Sorceress and of the Warlock | the metal of a character card or row, then a ticked one (below). On the row of the open sheet (`--panel-2`): 6.69 for the Barbarian, 6.72 for the Assassin, 5.29 for the Warlock | the name of a character on its card and on its row | one hue per class. The name is in the display font, semi-bold, 12 to 15.5 px |
| text of the main button, `#f6ecd4` | its hovered plate, `#57524b` at its lightest: 6.58 | the label of a hovered main button | the lightest stop is the top edge of the plate. Behind the label, in the middle, the ratio is 10.04 |

**Pairs under 7:1 on the row of the item shown.** The background is the gold highlight of the row, over `--panel`. The highlight is a mark laid over the panel, not a panel. It is a passing state. It tints one row at a time, the one whose card is open beside it.

A dash marks a ratio that is not given here.

| Text or pictogram | Left end | Right end | Hovered, Items tab | Hovered, sheet |
|---|---|---|---|---|
| `--faint`: the "base · quality" line, the owners and the place | 5.62 | 7.44 | 5.23 | 4.87 |
| pictogram of the ethereal status icon, `#9fc4d6` | 6.83 | — | 6.36 | 5.92 |
| pictogram of `mana`, `manaPerKill` and `manaLeech` | 3.99 | — | 3.72 | 3.46 |
| pictogram of `life` and `lifeLeech` | 4.13 | — | — | — |
| pictogram of `magicFind` | 4.40 | — | — | — |
| pictogram of `fireResist` | 4.89 | — | — | — |
| pictogram of `castRate` | 5.16 | — | — | — |
| pictogram of `enhancedDamage` | 5.44 | — | — | — |
| pictogram of `coldResist` | 6.90 | — | — | — |
| name and marks of the item: quality colours (except the four below), `--buffer`, `--duplicate`, `--gold` | 5.38 to 6.44 | — | — | 4.67 to 5.58 |
| name in `--q-magic`, lines that differ (below) | 4.05 | — | — | 3.51 |
| name in `--q-inferior` | 3.81 | — | — | 3.30 |
| name in `--q-rare` or `--q-normal` | above 9 | — | — | above 8 |

- A pictogram is a graphic element: its floor is 3:1.
- The pictogram of a statistic keeps the colour that `itemBadges.ts` gives it. The row does not repaint it, so the colour still tells the statistics apart. The mana colour has the lowest ratio, hovered too.
- The lines that differ are in the Items tab. They are the lines of a copy that are not the same on the other copies. They are in `--q-magic`, like the name of a magic item.
- On this row, the value and the words of a status icon are in `--text`.
- The star of the favourite lists is not in this table. It stands on its own flat plate, `#100e0c`, not on the highlight. On this plate, the hollow ☆ (`--muted`) has a ratio of 9.00 and the full ★ (`--gold`) a ratio of 8.21.
- The ethereal status icon has no value. It keeps the spectral blue of the ethereal state.
- The name of the item is semi-bold.

States that dim a text are not text levels. They lower any ratio by design:

| State | Opacity |
|---|---|
| a disabled button, except the main button, which turns grey | 45 % |
| a disabled field or list of the backup settings, and the disabled search field of the items to add to a favourite list | 45 % |
| a tile of the favourites panel not found in the saves | 50 % |
| the image of an item not found, in the Favourites sub-tab | 35 % |
| an excluded tile of "Move to…" | 45 % |
| a size without free room, in the free-space strip of a mule | 45 % |

**On a texture.** The ratios above hold on the plain colours of the palette. A texture has lighter and darker points.

- The texture layer changes no text colour.
- The stone and the metal that carry text are darkened. So the red of the game keeps 4.5:1 on their lightest point.
- The look comes from a mockup. The ratios on each tile were measured on it. The section [Contrast](../design/textured-mockup/README.md#contrast) of its document gives them.
- A surface keeps its plain background when its texts would lose too much contrast ([Textures](#textures)).

**On a card and on a row of a character.** The first column gives the ratios on the lightest pixel of the metal, `rgb(43, 45, 46)`. The lightest end of the veil (16 % black) covers this pixel. A hovered card or row has the same background.

| Text | Metal, at rest and hovered | Ticked card (`--panel-3`) or row (`--chosen-bg`) | Row of the open sheet (`--panel-2`) |
|---|---|---|---|
| `--muted`: class, level of a row | 7.11 | 7.38 | 8.09 |
| `--faint`: number of items, date | 6.76 | 7.02 | 7.70 |
| Amazon | 7.44 | 7.72 | 8.47 |
| Sorceress | 6.32 | 6.56 | 7.19 |
| Necromancer | 8.55 | 8.87 | 9.72 |
| Paladin | 12.35 | 12.81 | 14.05 |
| Barbarian | 5.89 | 6.11 | 6.69 |
| Druid | 7.14 | 7.41 | 8.12 |
| Assassin | 5.91 | 6.13 | 6.72 |
| Warlock (`--game-red`) | 4.65 | 4.83 | 5.29 |

- Every text keeps 4.5:1 or more. A guard test checks the metal.
- The level of a card lies on the portrait, over a black veil of 70 %. The lightest real portrait is the one of the Sorceress.

| Part of the level | On a white portrait | On the portrait of the Sorceress |
|---|---|---|
| its number (`#fff`) | 8.52 | 8.60 |
| its word (`--text`) | 6.27 | 6.33 |

<a id="contrast-of-an-item-tile"></a>**On a tile of an item of the Transfer tab or of "Move to…".** The lightest pixel of the button stone is `rgb(91, 90, 93)`. The lightest end of the veil (58 % black) turns it into `#262627`. A hovered tile has the same background.

| Text | Ratio at the lightest point |
|---|---|
| `--q-inferior` | 4.56 |
| `--q-magic` | 4.84 |
| the names in the other quality colours | 6.74 to 12.11 |
| `--muted`: owner and place | 7.07 |
| `--faint`: place of a copy, in the open list | 6.72 |
| `--duplicate`, `--buffer`, `--warn`, `--gold` | 6.44 to 10.14 |

A guard test checks these colours. With a veil that starts at 55 % black, `--q-inferior` falls to 4.42.

**On a block of the character sheet.** The veil of a block lies over the stone of the window ([Panels](#panels)). Its extreme points are:

| Column | Point | Colour |
|---|---|---|
| darkest | the darkest point of the stone, under the top of the veil | `#080605` |
| lightest | the lightest point of the stone, under the bottom of the veil | `#201f1d` |
| inner, lightest | the lightest point of the stone, under a block inside a block, at the bottom | `#151413` |

| Text | darkest | lightest | inner, lightest |
|---|---|---|---|
| `--text` | 14.86 | 12.13 | 13.51 |
| `--muted` | 9.43 | 7.70 | 8.57 |
| `--faint` | 8.97 | 7.32 | 8.15 |
| `--gold` | 8.60 | 7.02 | 7.81 |
| `--blue` | 6.28 | 5.12 | 5.70 |
| `--red` | 5.08 | 4.14 | 4.61 |
| `--warn` | 13.53 | 11.05 | 12.30 |
| `--charm` | 4.19 | 3.42 | 3.81 |
| `--q-set` | 10.06 | 8.21 | 9.14 |
| `--q-set-bonus` | 9.75 | 7.96 | 8.86 |
| `--q-crafted` | 10.28 | 8.39 | 9.34 |
| `--q-rare` | 15.29 | 12.48 | 13.90 |
| `--dmg-fire` | 6.55 | 5.34 | 5.95 |
| `--dmg-cold` | 6.60 | 5.39 | 6.00 |
| `--dmg-lightning` | 17.06 | 13.92 | 15.50 |
| `--dmg-poison` | 12.10 | 9.88 | 11.00 |
| `--dmg-magic` | 10.49 | 8.56 | 9.53 |

- The main texts and the titles keep 7:1 everywhere.
- Every ratio stays above the one of the same text on `--panel-3`, the lightest background of the palette.
- `--red`, `--blue`, `--charm`, `--dmg-fire` and `--dmg-cold` are under 7:1 on `--panel` too. The reasons are in "Pairs under 7:1" above. On the lightest point, their ratios are a little lower than on `--panel`. The lowest are `--charm` (3.42) and `--red` (4.14). These values are accepted: they are reached at a few points of the bottom edge only, and the veil lets the stone show.

## 3. Typography and general shapes

### Fonts

Two fonts ship with the application, in `frontend/src/assets/fonts/`. Each file has the text of its licence next to it (SIL Open Font License). `style.css` declares them with `@font-face` from these files. The page asks nothing from the network.

| Font | File | Variable | Role |
|---|---|---|---|
| Cinzel | `cinzel-var.ttf` (weights 400 to 900) | `--display` | the display font: titles and tabs. Its lower-case letters are small capitals |
| Source Sans 3 | `sourcesans3-var.ttf` (weights 200 to 900) | `--body` | the body font: every other text, and the numbers |

- `--display` falls back to a serif font of the system. `--body` falls back to `'Segoe UI'`, then to the system font.
- The text is 14 px, line height 1.45.
- The numbers have lining, tabular figures everywhere (`font-variant-numeric: lining-nums tabular-nums` on `:root`). So the digits align in the columns.

**One shared rule gives the display font.** It is a single rule of `style.css`, semi-bold (600). A component never sets the display font itself. The class gives the font, never the tag: a heading without one of these classes stays in the body font.

| In the display font | Class or selector |
|---|---|
| the application name (header, About window) | `.app-name` |
| the tabs of the header and every sub-tab | `button[role='tab']` |
| the title of a window, in its strip | `.window-title`, `.title-strip > h2`, `.title-strip > h3`, `.dialog-title` |
| the title of a panel or of a grid | `.panel-title` |
| the title of a part of a window: a group of characters, a history | `.section-title` |
| the titles of the groups of a list of a sheet | `.group-title`, `.subgroup-title` |
| the titles of the filter blocks of the Items tab | `.block-title` |
| the categories of the collection wall | `.depth-0 > .group-head` |
| the name in the header of a sheet: character, shared stash | `.sheet-name` |
| the name of the mercenary, of a skill and of a quest in their detail | `.detail-name` |
| the small titles inside the detail of a quest or of a skill | `.sub-title` |
| the title of an act, in the quests table | `.act-title` |
| the title of a block of an item card, and of the menu of the favourite lists | `.card-band` |
| the word "Legend" of a legend row | `.legend-title` |
| the name of a character, on its card and on its row | `.character-name` |
| the title above the copies of a collection entry | `.copies-title` |

Everything else is in the body font: names of the items in the lists, on the tiles and on the item card. The name of a collection entry in its card is in the body font too.

Three details keep the display font readable:

- `.sheet-name` and `.detail-name` have a letter spacing of 0.04em.
- A count next to a title is in the body font: "Equipment (10)". It is the `.faint` inside the title.
- The chevron "▾" of a foldable title is in the body font: Cinzel has no such character.

Other text styles:

| Element | Style |
|---|---|
| application name | `--gold-pale`, 19 px, letter spacing 0.06em, next to the 30 px logo |
| title of a window, in its strip | `--gold-pale`, 15 px, letter spacing 0.1em, centred |
| panel titles (`.panel-title`) | `--gold`, 12.5 px, letter spacing 0.1em, 6 px below |
| section titles (`.section-title`) | `--gold`, 13 px, letter spacing 0.1em, on a divider: a strip of worn gold between two dark lines ([Textures](#textures)) |
| *(favourite lists, TASK-26)* item names in a list (`.item-name`) | body font, weight 600 |
| keys (`kbd`) | monospace 11.5 px, framed in `--border-strong`, bottom border 2 px, `--panel-2` background |

- **Item names in a list** are semi-bold so that the colour of the quality reads: a unique is almost white, in a thin stroke. They are used in the rows of the Items tab, the items of the open list in the Favourites sub-tab, and the results of the item search.
- **Panel titles** are a global rule of `style.css`. In a title strip (`.title-strip`), another global rule removes their bottom margin and gives them the look of the strip. One component adds its layout: `CharacterLayout` (the item layout of an owner) keeps room on the right of the title of the equipment, for the choice of the weapon set.

  A count follows in parentheses: "Inventory (12)".

### Windows of a page

A window is a column or a big block of a tab. It carries the class `.window` (`style.css`). The windows that open over the page share the same frame, through the class `.dialog` (section 9).

**The frame.**

- `--panel` background, a 1 px `--gold` border, square corners.
- Over the background, a texture: dark stone with pale veins. A side window is in worn metal instead ([Textures](#textures)).
- Over the border, a second drawing: a deep gold hairline inside the first one, and a flourish at each corner.
- This drawing is one image, `assets/frame.svg`. A pseudo-element of the window lays it with `border-image`, cut in nine slices: four corners of 24 px, four sides. It needs no extra markup.
- The pseudo-element cancels the zoom of the page (`zoom: calc(1 / var(--z))`). Inside an element zoomed by CSS `zoom`, Firefox cuts a `border-image` at the wrong places. It stretches the corners along the sides.
- The inset and the border of the pseudo-element are multiplied by `--z`. So the frame keeps the size it has in the zoomed page.
- The image cannot read the variables, so its golds are written in it. A test checks that they are those of the palette.
- A window never sits inside a window.
- The frame belongs to the window, never to what it holds. An inner block is a panel (below).

**The title strip.** A window with a title shows it in a strip at its top.

- The strip runs between the inner hairlines, over the whole width.
- The title is in the display font, 15 px, `--gold-pale`, letter spacing 0.1em.
- The title is centred. Two strips of Transfer › Move start at the left instead: the title of an owner and the head of the favourites panel (section 7.8).
- Its background is the ornament band: a row of embossed ornaments, as high as the strip, darker at its top and bottom.
- A strip of worn gold closes it, between two dark lines. A `--gold-deep` line runs under them.
- The title has a black shadow, so that it reads on the ornaments.
- `.window-title` is a strip that holds the title alone. After "Add items", "to {list}" is a muted note in the body font, 13 px. The title of an owner in Transfer › Move also holds a portrait, the level and a badge.
- `.title-strip` is a strip that also holds a button. The favourites panel has such a strip. The button stays on one line. A long title wraps.

**Scrolling.** A window never scrolls: its frame would scroll away. Its content scrolls inside the frame, in `.window-body`.

**Padding.** `--window-pad` is the padding of a window: 4 px, the inside of the frame. A window raises it when its content needs more. The title strip takes it back, so that it always touches the frame.

**Gaps.** `--window-gap` (8 px) separates two windows of a page, and the windows from the edges of the tab.

The windows of each tab:

| Tab | Windows | Title strip |
|---|---|---|
| Characters | the left menu, the list, the sheet | "Locations"; the name of the folder or of the view shown; none on the sheet |
| Items | the search, the items | "Search", "Items" |
| Collection | the collections, the wall, the statistics | "Collections"; the name of the collection shown; "Statistics" |
| Transfer › Move | each of the two owners, the buffer, the favourites panel | the name of the owner, under its choice; "Buffer (N)"; "Favourites" |
| Transfer › Favourites | the lists, the open list, the search of items to add | "Favourite lists"; the name of the list, or "Favourite list" without a list; "Add items · to {list}", or "Add items" without a list |
| Backups | the state, the restore, the history, the settings | "Backup of the saves", "Restore", "History", "Settings" |
| Scans | the scans, the settings | "Scans of the saves", "Settings" |

In the Items tab, the card of the item is not a window. It is a column of the window "Items".

**Side windows.** A side window carries the class `side` after `window`.

| Tab | Side windows |
|---|---|
| Characters | the left menu, the list |
| Items | the search |
| Collection | the collections, the statistics |
| Transfer › Favourites | the lists, the search of items to add |

No other tab has such a window.

The character sheet has a **side window** too, on three of its tabs (section 7.3). It is a column inside the window of the sheet, not a `.window`. It has no frame of its own, and no class `side`.

The floating card of an item is never a window (section 7.9).

### Panels

A panel (`.panel`) is a block of the character sheet. Only the sheet has panels. The [mockup of the blocks](../design/sheet-blocks-mockup/README.md) is their model.

- **Top edge**: a panel opens with a gold strip, 3 px high, over its whole width.
- **Border**: none is visible. Corners are square.
- **Background**: a dark veil. It is 82 % `--well` at the top, 62 % at 70 % of the height and 34 % at the bottom. So the stone of the window shows more and more towards the bottom.
- **Shade**: a soft shadow under the bottom edge.
- **Title**: a `.panel-title`, on the left above the content. A panel has neither the gold frame nor the title strip of a window.
- **Panel inside a panel**: a thin 1 px `--border` border and a darker background, 34 % black. It has no gold strip and no shade. The cards of the Skills block are such panels.

The panels are:

- the statistics panels of the Character and Mercenary tabs;
- the Skills block of these two tabs, and the auras of the mercenary;
- the skill trees and the skills from items;
- the blocks of the acts;
- the panels of the right column of the Skills and Quests tabs.

A grid of items has no block at all: only its `.panel-title` above the recessed grid (section 4).

**Where it is written.** One shared rule draws every panel. No tab has a copy of it.

| File | What it holds |
|---|---|
| `style.css` | the padding (12 × 12, 13 at the bottom) and the border |
| `textures.css` | the gold strip, the veil and the shade |

**Width.** The 1 px border of a panel is transparent, but it still takes its room. A panel takes `--panel-frame` of width: 26 px, that is 2 × 12 of padding and 2 × 1 of border. A width set from the content adds `--panel-frame`, so that the content keeps its size.

### Radii and shadow

| Variable | Value | For |
|---|---|---|
| `--radius` | 0 | everything that is part of the page: windows, panels, buttons, fields, badges, grids, tiles, character cards, an item card docked in its page |
| `--radius-float` | 12 px | what floats over the page (below) |

Two other radii exist, both inside something else:

- the lines of a floating menu: 8 px (`--radius-float` minus the 4 px of padding of the menu), 6 px in the list of sizes;
- circles: the gems of the main button, the class icon of a status badge.

| Shadow | Value | For |
|---|---|---|
| `--shadow-float` | a 1 px black rim, `0 14px 30px rgba(0, 0, 0, 0.8)`, and a faint gold line inside the top edge | what floats |
| the shadow of a window that opens | `0 18px 48px rgba(0, 0, 0, 0.85)` | `.dialog` |
| the shadow of a block of an item card | `0 10px 24px rgba(0, 0, 0, 0.75)` | `.card-block` |
| `--shadow` | `0 10px 30px rgba(0, 0, 0, 0.5)` | the composition of a value (`StatSources`) |

### Floating elements

What floats over the page shares one look, the class `.floats` of `style.css`:

- a 1 px `--gold-dim` border, corners of `--radius-float`;
- a near-black gradient, `rgba(16, 13, 11, 0.98)` to `rgba(6, 5, 5, 0.98)`;
- the shadow `--shadow-float`.

| Floating element | How it gets the look |
|---|---|
| the message of the last action (section 9) | `.floats`, with a full `--gold` border |
| the open list of a selector: `SizeSelect` | `.floats` |
| the menus: `ExportMenu`, `FavouriteListMenu` | `.floats` |
| the periods of the pace of the finds (`CollectionProgressChart`) | `.floats` |
| the blocks of a floating item card, on the Overview, Character and Mercenary tabs of the character sheet and in the sub-tabs of Transfer | `.card-column.floating > .card-block`, the same rule. Very dark stone replaces the gradient ([Textures](#textures)) |
| the card of a collection entry, over the wall | `.floats`, on the same very dark stone |
| the entries of the buffer and of the favourites panel | rounded only: `.tile-grid > li` has its own `--gold-dim` line and its stone ([Buffer panel](#buffer-panel)). It has no shadow |
| the tiles of the window "Move to…" | rounded only, by the same rule. They carry the class `.item-frame`. Section 4 gives the look of each state |
| the items of the open list, in the Favourites sub-tab, and the rows of the Sort out sub-tab | rounded only, with the line and the background of the entries of the buffer |
| the composition of a value (`StatSources`), shown on hover or on a click | rounded, `--border-strong`, the shadow `--shadow`. Laid in the side window of the character sheet, it is square and has no shadow |

A floating element being moved has a full `--gold` border (`.dragging`).

Windows that open over the page are not floating elements: Settings, About and the questions keep the square frame.

### Textures

A style layer, `frontend/src/textures.css`, dresses the main surfaces with stone, worn metal, an ornament band and a gold strip.

- The application reads it right after `style.css`. It completes the rules of that file.
- A texture is written in this layer and nowhere else.
- The layer changes backgrounds and shadows. It changes no text colour and no size.
- The look is variant B of the [textured mockup](../design/textured-mockup/README.md).

**Textured elements.** A tile is one image file of `frontend/src/assets/textures/`, repeated over its surface.

| Element | Selector | Tile | Drawn size of one tile |
|---|---|---|---|
| page background | `#app > .app` | `stone-page.webp`, dark stone | 512 × 512 px |
| header | `#app > .app > .top` | `metal-worn.webp`, worn metal, under a dark veil | 512 × 512 px |
| bottom edge of the header | the same | `gold-trim.webp`, a strip of worn gold | 128 × 3 px |
| window of a page | `.window` | `stone-window.webp`, dark stone with pale veins | 768 × 768 px |
| side window | `.window.side` | `metal-worn.webp`, under a faint dark veil | 512 × 512 px |
| title strip of a window or of a dialog | `.window > .window-title`, `.window > .title-strip`, `.dialog > .dialog-title` | `band-ornament.webp`, a row of embossed ornaments | the height of the strip |
| bottom edge of a title strip | the same | `gold-trim.webp` | 128 × 2 px |
| card and row of a character, except a ticked one and the row of the open sheet | `.character-card`, `.character-row` | `metal-worn.webp`, under a veil that gets darker towards the right (16 % to 42 % black) | 512 × 512 px |
| headers of an item card, its first band included, and header of the menu of the favourite lists | `.card-band`, `.description > .where` | `metal-worn.webp`, under a veil that gets darker towards the bottom (12 % to 50 % black) | 512 × 512 px |
| bottom edge of this header | the same | `gold-trim.webp` | 128 × 2 px |
| top edge of a block of the character sheet | `.panel`, except a panel inside a panel | `gold-trim.webp` | 128 × 3 px |
| band and head of the panel of the overlay | `.overlay-texture.metal` | `metal-worn.webp`, under a dark veil (10 % black at the top, 45 % at the bottom), closed by `gold-trim.webp` | 512 × 512 px, 128 × 3 px |
| content of the panel of the overlay | `.overlay-texture.stone` | `stone-window.webp` | 768 × 768 px |
| head of a card of the overlay | `.overlay-texture.ornament` | `band-ornament.webp` | the height of the head |
| content of a card of the overlay | `.overlay-texture.dark-stone` | `stone-page.webp`, under a dark veil | 512 × 512 px |
| button | `button` and `a.button`, except the buttons without a plate (below) | `stone-button.webp`, a lighter stone | 256 × 256 px |
| main button | `button.primary`, `a.button.primary` | `stone-button.webp`, inside its gold frame | 256 × 256 px |
| grid of items | `.grid.cells` | `cell-slot.png`, one stone slot | one cell of the grid |
| floating item card, floating collection entry | `.card-column.floating > .card-block`, `.entry-detail.floats` | `stone-page.webp`, under a dark veil | 512 × 512 px |
| item of the Transfer tab or of "Move to…", except the item shown: buffer, favourites panel, "Move to…", open list of the Favourites sub-tab | `.tile-grid > li`, `.item-frame`, `.favourites-view .entries > li` | `stone-button.webp`, under a veil that gets darker towards the bottom (58 % to 72 % black) | 256 × 256 px |
| divider under a group title | `.section-title` | `gold-trim.webp` | 128 × 2 px |
| divider under a bar of sub-tabs | `.subtabs` | `gold-trim.webp` | 128 × 2 px |

**Sizes.**

- Each file is at least twice as fine as its drawn size. So a tile stays sharp when the page grows by 1.45 (`--z`).
- A tile has a size in px. It never follows the size of the window.
- Two tiles follow their element instead. The ornament band is as high as its strip. The slot is as wide as its cell: 18 to 34 px. Its file is 64 px wide.

**Veils.** A veil is a black gradient laid over a tile. It only darkens the tile, so no light text loses contrast.

- Two wide dark veils shade the stone of a window. Without them, a large window would show its tile as a regular pattern. The periods of the veils are 1310 × 890 px and 870 × 1430 px. They differ from the period of the tile.
- A window that follows another one starts at another place of the tile. So two neighbours do not show the same veins.
- A dark inner shadow follows the edges of a window.

**Gold strip.** Under a title or a bar of sub-tabs, the strip of worn gold lies between two dark lines. The strip and its lines are 4 px high in all.

- It takes the place of the line that closed the element in `style.css`. The height of the element does not change.
- Under the header, it replaces the double line.
- On the top edge of a block of the character sheet, it is alone: 3 px high, without a dark line ([Panels](#panels)).

**Veils in place of a plain background.** Some plain backgrounds become a dark veil. The texture shows through it.

| Element | Veil | What shows through |
|---|---|---|
| the current entry of the left menu, the open favourite list, the collection shown in its list | 42 % black | the metal of their side window |
| the gold line (`GoldLine`, section 6), wherever it stands | 45 % black | the stone of the sheet that holds it |
| a block of the character sheet (`.panel`) | 82 % to 34 % of `--well`, from top to bottom | the stone of the sheet |

An entry of the left menu that receives a drop keeps its gold background.

**Surfaces without a texture.** The layer leaves these surfaces as `style.css` and their component draw them.

| Surface | Why |
|---|---|
| the tabs of the header and the sub-tabs | a tab has no plate: plain text, the gold line and the gem of the open tab (section 5) |
| the `ghost` icon buttons, a button presented as a link (`button.link`) | they have no background |
| the buffer button (`.buffer-toggle`) and the star of the favourite lists (`.star`) | they stand side by side on an item row, so they look alike: both are flat (below) |
| the chips (`.chip`), the choices of a view selector (`.views`), the shared stash button of an owner panel (`.stash-owner`), the button of `SizeSelect` (`.trigger`), the `danger` buttons | their texts are too dark for the button stone (below) |
| the band of the overlay (`.overlay-band`) | its texture is on a layer of its own. That layer takes the opacity ([Surfaces of the overlay](#surfaces-of-the-overlay)) |
| the buttons that their component draws as a row, an item, a tile or a title (`.row`, `.item`, `.tile`, `.copy`, `.pick`, `.fold`, `.group-title`) | they are not plates |
| the body and the foot of a dialog, the window of a question (it has no title strip) | they open over the page. Only the title strip of a dialog has the band |
| menus, open lists, toasts, tooltips | they open over the page, with the look of what floats |
| fields and native lists, banners | they keep the plain background of the palette, under texts of every colour |
| an item card docked in its page | only a floating card is in stone |
| equipment slots, the grid of the skills | only a grid of items (`.grid.cells`) has the stone slot |

- **The buffer button and the star** have the plain dark plate and the hairline of `style.css`. With its menu open, the star has the background `--chosen-bg`.
- **The contrast on the button stone** is too low for some texts. On its lightest point, a gold text falls to 3.2:1 and a secondary text to 3.5:1. The tiles of the items of the Transfer tab and of "Move to…" use this stone under a dark veil ([ratios](#contrast-of-an-item-tile)).

A table, a list or a text without a background of its own stands on the stone or the metal of its window.

**Rules for a new screen.**

1. A new side window carries the class `side` after `window`. It then gets the worn metal.
2. A new button without a plate goes into the `:not(…)` list of the button rule of `textures.css`. Otherwise the plate covers the background that its component gives it. A guard test fails in that case (see [testing.md](../development/testing.md#guard-tests-of-the-styles)).

**Sources and licences of the tiles.** The seven tiles come from the internet. No file comes from the game. Every tile is under CC0 1.0, which requires no attribution. No credit appears in the interface.

| File | Source | Author | Licence | Change made |
|---|---|---|---|---|
| `stone-page.webp` | [Rock035, ambientCG](https://ambientcg.com/a/Rock035) | ambientCG | CC0 1.0 | colour map at 2048 px reduced to 1024 px, grey levels darkened to 0-36, warm tint |
| `stone-window.webp` | [Rock030, ambientCG](https://ambientcg.com/a/Rock030) | ambientCG | CC0 1.0 | colour map at 2048 px reduced to 1536 px, grey levels darkened to 4-43, warm tint |
| `stone-button.webp` | [Marble012, ambientCG](https://ambientcg.com/a/Marble012) | ambientCG | CC0 1.0 | colour map at 2048 px reduced to 512 px, grey levels darkened to 26-91 |
| `metal-worn.webp` | [Metal013, ambientCG](https://ambientcg.com/a/Metal013) | ambientCG | CC0 1.0 | colour map at 2048 px reduced to 1024 px, grey levels darkened to 9-45, cold tint |
| `gold-trim.webp` | [Metal048C, ambientCG](https://ambientcg.com/a/Metal048C) | ambientCG | CC0 1.0 | colour map at 2048 px reduced to 512 px, a strip of 16 rows kept, gold tint |
| `band-ornament.webp` | [Floral Jacquard, Poly Haven](https://polyhaven.com/a/floral_jacquard) | colormass (photography), Rico Cilliers (processing) | CC0 1.0 | colour map at 2048 × 3106 px reduced to 256 px of width, one row of motifs of 96 rows kept, grey levels darkened to 5-62, warm tint |
| `cell-slot.png` | [RPG Inventory, OpenGameArt](https://opengameart.org/content/rpg-inventory), file `BlankSlot.png` | itsmars | CC0 1.0 | none: 64 × 64 px, as downloaded |

The same files are in the folder `img/` of the [shared base of the mockups](../design/common/README.md#textures). The document of the [textured mockup](../design/textured-mockup/README.md) tells how to get back the script that made them.

### Size variables

Besides the colours, `:root` (`style.css`) holds:

| Variable | Value | Use |
|---|---|---|
| `--radius` | 0 | radius of what is part of the page |
| `--radius-float` | 12 px | radius of what floats |
| `--panel-frame` | 26 px | width taken by the box of a panel |
| `--window-gap` | 8 px | gap between two windows of a page, and around them |
| `--shadow`, `--shadow-float` | see above | shadows |
| `--list-min-height` | 300 px | minimum height of an item list on a sheet (section 7.1) |
| `--tile-width` / `--tile-height` / `--tile-gap` | 220 / 72 / 6 px | the item tiles of `.tile-grid`. The tiles of "Move to…" use them too. The open list of the Favourites sub-tab and the Sort out sub-tab use the height and the gap for their rows |
| `--selection-bar` | 2 px | width of the vertical gold bar of a selection (section 4) |
| `--z` | 1 to 1.45 | zoom of the page (below) |
| `--screen-width` / `--screen-height` | the window, in the unit of the zoomed page | every measure of the window by a component (below) |

### Growth of the page with the screen

The whole page grows on a large screen. `--z` is the zoom of the page. `#app` applies it once (`zoom: var(--z)`), so the layouts, the text, the windows that open and the messages grow together. Only the drawing of the frame of a window cancels this zoom and sets its sizes itself ([Windows of a page](#windows-of-a-page)).

A step needs a window both wide enough and high enough:

| Window width | Window height | Zoom `--z` |
|---|---|---|
| under 1800 px, or lower than the first step | | 1 |
| 1800 px and more | 900 px and more | 1.15 |
| 2200 px and more | 1100 px and more | 1.3 |
| 2500 px and more | 1250 px and more | 1.45 |

The zoom stops at 1.45. A larger zoom makes the page too big on a 4K screen.

The heights are those of a maximised browser: about 950 px on a 1920 × 1080 screen.

**No `vh` nor `vw` in a component.** In the zoomed page, `100vh` is `--z` times too tall. A component measures the window with two variables:

| Variable | Value |
|---|---|
| `--screen-width` | `calc(100vw / var(--z))` |
| `--screen-height` | `calc(100vh / var(--z))` |

The test file `screen.test.ts` refuses a `vh`, `vw`, `vmin` or `vmax` unit in `App.vue` and in every component. It also checks the steps and that the zoom is applied once.

**Media queries see the real window**, not the zoomed page. From the first step, the page is never narrower than 1565 px (1800 / 1.15). So the rules for a narrow window do not apply on a zoomed page. There is one exception. Up to 1900 px, the application name leaves the header.

**Narrow windows.** No rule sets a minimum width. The widths at which a layout changes are:

| Window width | What changes |
|---|---|
| 1900 px and less | the application name leaves the header, the logo stays (section 7.1) |
| about 1582 px and less | in the character sheet of the Characters tab, the side window of the Skills tab goes under the trees (section 7.3) |
| about 1584 px and less | in the Items tab of the character sheet, the card takes 306 px instead of 336 px (section 7.3) |
| 1439 px and less | the tabs of the header tighten (section 7.1) |
| about 1382 px and less | in the character sheet of the Characters tab, the side window of the other tabs goes under the tab. The tabs take their small size (section 7.3) |
| 1300 px and less | in the Items tab, the card takes 306 px instead of 336 px (section 7.5) |
| 1300 px and less | in the Items tab, the columns of the rows are narrower. An open card hides the status icons of the rows (section 7.5) |
| 1300 px and less | the rows of the characters beside an open sheet take 236 px instead of 264 px (section 7.2) |
| 1300 px and less | a floating card of the character sheet takes 268 px instead of 300 px (section 7.3) |
| 1300 px and less | in Transfer › Favourites, the side windows and the floating cards are narrower. The note of a duplicated identifier is only a tooltip (section 7.8) |
| 1300 px and less | in the Collection tab, the window "Statistics" takes 244 px instead of 264 px (section 7.10) |
| 1300 px and less | a card of the collection wall takes 272 px instead of 292 px (section 7.12) |
| 1270 px and less | the header tightens again: its sides, its tabs and its four buttons (section 7.1) |
| 1200 px and less | in the character sheet of a backup, the gap between a tab and its side window narrows from 32 to 14 px. It stays at 16 px on the Skills tab. In the Characters tab, the side window is already under the tab (section 7.3) |
| 1200 px and less | the sheets take 10 px of side padding |
| 900 px and less | a history row stacks on three lines (section 7.7) |

The threshold of the Items tab is measured on the room of the rows and the card, not on the window.

The screens are checked at 1440 px and at 1100 px of width. Under that, the header and the bars wrap on several lines. While the game runs, the header can wrap a little earlier (section 7.1).

### Scrolling and empty lists

- Every part that scrolls shows a thin gold bar: `scrollbar-width: thin`, thumb `--gold-deep` on a near-black track `#0a0908`. The rule is on every element. The overlay is the exception. Its page has no bar around the surfaces ([Surfaces of the overlay](#surfaces-of-the-overlay)).
- Scrolling areas carry the class `.scroll` (`overflow: auto`), or are the `.window-body` of a window.
- An empty list shows a centred muted text (`.empty`).
- When the mode shown has no save at all, that text names the mode instead: "No save in Reign of the Warlock, Hardcore."
  - It replaces the text of the list: characters, shared stashes, items, dated backups.
  - So the user never reads "no result for this search" in a mode that is empty.
  - The Move sub-tab of Transfer shows the same sentence as a muted line above its windows. Otherwise its owner windows would stay blank.

### Surfaces of the overlay

The overlay above the game has the look of the application: its colours, its fonts, its frame and its textures. The reference is the [mockup of the overlay](../design/overlay-v1-mockup/README.md).

The panel shows its three tabs (Search, Mules and Lists) or the settings.

| Surface | Outline |
|---|---|
| the folded band | a `--gold-dim` line, without a top side |
| the panel | the gold frame of a window, square corners |
| the card of an item, the list of the copies | a `--gold-dim` line, corners of `--radius-float` |

| Part of a surface | Texture |
|---|---|
| the folded band | worn metal, closed by the gold strip |
| the head of the panel | worn metal, closed by the gold strip |
| the content of the panel | the stone of a window |
| the head of the card and of the list of the copies | the ornament band |
| the content of the card and of the list of the copies | very dark stone |

**Band.** A dot is on its left, an arrow in the middle and the place of a count on its right.

| Dot | Colour | Tip |
|---|---|---|
| the game runs | `--ok` | "The game is running." / "Le jeu est lancé." |
| the game does not run | `--error` | "The game is not running." / "Le jeu n'est pas lancé." |
| nothing is known yet | `--muted` | none |

- The dot is 8 px wide.
- `--error` is the red that goes with `--ok`. It is the lighter red. So the dot stays visible above a dark scene. `--red` is for the borders.
- The tips of the band show only when the page is open in a browser.
- In the real overlay, the mouse goes through the band. Its tips never show. The colour of the dot is then the only signal on the screen.

**Card of an item.** The card is 304 px wide.

The card has up to five parts, from top to bottom:

1. The head names the item, then tells where the copy described is.
   - The name of the item is the title, semi-bold, in the [colour of its quality](#item-qualities). A runeword is gold, like a unique. A rune is orange. A long name wraps. It never goes under the pin.
   - The owner is under the name, semi-bold. The badges of a mule and of an archive folder are beside it.
   - The place is under the owner, in `--muted`.
   - The ✕ is in the corner. The pin is at its left. These are the buttons of the floating cards of the application.
   - The pin and the ✕ are `--gold-pale`, with a `--black` outline of 1 px. So they show on a light place and on a dark one. A pinned pin is filled and `--gold`, even under the pointer. The ✕ and a pin that is not pinned are `--text` under the pointer.
   - The head is a grip. It has the six dots at its left edge, and the move cursor. The user drags the card by it.
   - The dots are `--gold-pale`, with a `--black` rim. The game shows through the head. The light dots show on a dark place. The rim shows on a light one. The dots are bigger than the ones of the application.
   - A `--gold-deep` line closes the head. The content of a single tab has the same line above it.
2. The description is the one of the item card of the application. It keeps the name of the item under its image.
3. Two text buttons are under the description.
   - The first one says "Put in the buffer". When the item is in the buffer, the button says "In the buffer". Its text and its border are then in `--buffer`.
   - The second one says "☆ Favourite". When the item is in a list, the button turns gold and its star is filled. The button is also gold while its menu is open.
   - Together they take the whole width. A longer text gets more of it. A button alone takes the whole width.
   - The menu of the lists opens under the buttons and pushes the tabs down. It has one line per list, and no field. The card has no text field at all.
   - Without any list, a click on the second button shows a centred line in place of the menu.
   - A refusal is a red line under the buttons.
4. The tab bar is under the buttons. The tab "Rolls" / "Tirages" comes first, then "Set" / "Ensemble".
   - It is a [sub-tab bar](#tabs-and-sub-tabs), with its gold strip and its gem.
   - Its tabs are 36 px high. They share the width of the card.
   - The spacing of their letters is 0.03em, like the tabs of the header. The default of a sub-tab is 0.1em.
   - A tab exists only when it has something to show.
   - A single tab has no bar. A `--gold-deep` line then separates the buttons from its content.
5. The content of the open tab comes last.
   - **Rolls**: this tab exists only for an item that has rolls. Its title is "Rolls" / "Tirages", in `--gold`, then their number alone, in the body font and in `--muted`. The [lines of the rolls](#rollslist) follow.
   - **Set**: this tab exists only for an item of a set.
     - When the pieces cannot be read again, the reason is a red line above the pieces already there.
     - The name of the set is in the green of the sets, in the display font. The number of pieces owned follows it, in `--muted`.
     - The name of a piece is semi-bold. A hairline separates two pieces.
     - The name of a piece owned is in the green of the sets. Its owners are under it, one line per copy, behind a `--gold-deep` vertical line. The owners have no underline, because a click on them does nothing. A mule has the badge "Mule".
     - The name of a piece not owned is in `--muted`, like a missing entry on the collection wall. "Not owned" / "Non possédé" is under it, in `--muted` too.
     - The mockup shows a piece not owned in red. The application keeps this red for the errors.

In the tab "Set", the piece described has the gold bar of a selection at its left. It has no background, because a background would hide the game. Among its owners, the line of the copy described is in bold and `--gold-pale`.

The card shows whole, without a scroll bar, as long as the screen has room. The list of a tab has no limit of height.

**Fixed card.** The card never slides inside its window. Its head, its two buttons and its tab bar always stay in view. When the window is too low:

1. The list of the open tab gets shorter first, down to a line and a half.
2. If this is not enough, the description scrolls in its own area, between the head and the buttons. Its bar is over its right padding.
3. An open menu of the favourite lists scrolls last. It keeps at least one list in view.

A message can take the place of the item in three cases:

- the item is loading;
- the item is gone;
- an error occurred.

The message is centred, and the card shrinks to it. The head then shows the title "Item card" / "Carte de l'objet" in place of the name, of the owner and of the place. The gold line under the head stays.

**Card of an item without a copy to show.** It has the look of the card of an item, with three parts:

1. The head gives the name of the item, in the colour of its quality. The grip, the pin, the ✕ and the gold line under the head are the same. Nothing is between the name and the line.
2. The description is at the same place as the description of a copy. [`ReferenceItemText`](#referenceitemtext) gives its colours. The line of a property whose value varies is in `--gold`. A range of the defense or of the sockets keeps the colour of its line.
3. A last line can be under the description, at the place of the buttons.
   - When the saves hold no copy, it says "No copy in the saves." / "Aucun exemplaire dans les sauvegardes.".
   - When every copy is in a socket, it says "Only socketed in another item." / "Seulement serti dans un autre objet.".
   - Otherwise, the card has no such line.
   - The line is centred, in 13 px and in `--muted`. A `--gold-deep` line separates it from the description. It stays in view when the description scrolls.

**List of the copies.** It is a menu in a window of its own, beside the panel. It has the look of a card: its width, its outline and its textures. It has no gold line under its head, unlike a card.

- The head gives the name of the item, in the colour of its quality. The ✕ is in the corner. The head has no dots, because the window does not move.
- The number of copies follows, in `--gold`, in the display font.
- Each copy has two lines. The first one gives the owner, with the badge of a mule and the folder of an archived character. The second one gives the place, in `--muted`. A hairline separates two copies.
- The whole line is a button, without a frame nor a plate. Under the pointer, it has a veil of 12 % gold.
- One copy is highlighted, for the arrows and Enter. The first one is highlighted when the list opens. Its card opens too. The highlighted copy looks like the [chosen row](#marks-of-a-row) of the search: a veil of 28 % gold and the gold bar on its left. It keeps this look under the pointer.
- The head stays in view. The lines scroll when the window is too low.

**Two cards in one window.** A row of the spare copies or of the upgrades opens the [two cards side by side](#two-cards-side-by-side) of the application.

- The window is 618 px wide: two cards of 304 px and a gap of 10 px. On a narrow screen, it is 304 px wide. The second card is then under the first one.
- The pin and the ✕ are in the band of the second card. When the cards are one under the other, the pin and the ✕ stay in the corner of the window. The band under these buttons keeps their room.
- The two text buttons are in a block of their own, between the description and the rolls. Only one card has this block: the one of the copy that the row shows. On the other card, the description is longer by the height of the block.
- Each block has the very dark stone of a card. This stone is on a layer, and the opacity applies to that layer. The game shows between the blocks. The cards have no shadow, because the window would cut it.
- The bands and the highlighted lines stay opaque. The texts scroll under the bands.
- Sometimes only one card can show. It then takes the whole width of the window, because an empty part would take the clicks of the game.
- While the overlay is folded, the pin, the ✕, the dots and the two text buttons do not show.

**Pinned card.** Its pin is filled and `--gold`. The pin of the other cards is only an outline, in the colour of the ✕. The pin has no background, because a background would hide the game. Like every icon of the overlay, it stays opaque.

**Card without buttons.** While the overlay is folded, a card shows no button at all: no pin, no ✕, no text button, no tab. Its head has no dots. The clicks go through the card to the game, so a button would be a false promise.

- The two buttons under the description leave no empty band. The card gets shorter. Without any tab, it ends right after the last line of the item. The buttons come back when the overlay opens.
- A message under these buttons stays.
- The tab bar leaves no empty band either. The open tab keeps its content, under a `--gold-deep` line, as with a single tab. The bar comes back when the overlay opens.
- The pin and the ✕ keep their room. So the head and the description do not move.
- An open menu of the lists closes.

**Opacity.** `--overlay-opacity` sets the opacity of all the surfaces. It goes from 10 % to 100 %. It is 50 % by default. The user chooses it in the settings of the overlay. Below 100 %, the game shows through every surface.

- The opacity applies to the texture of a surface, with its gold strip.
- It also applies to the stone plate of a text button.
- It also applies to the dark background of these parts:
  - the search field;
  - the small grids of the view Mules;
  - the quick filters and the sizes that are not chosen.
- It does not apply to the gold veils of these parts:
  - the chosen quick filter, the chosen size and the chosen place;
  - the chosen row and the row under the pointer;
  - the highlighted copy;
  - the ticked list of a card.
- The texts, the icons and the outlines stay opaque.
- The page around the surfaces has no background.

**Tabs of the panel.** They are a [sub-tab bar](#tabs-and-sub-tabs), right under the head. The tabs share its width equally. The bar stays in view with every tab.

**Search.** From top to bottom:

1. The field is in the head, in place of the title.
   - It has a magnifier and a `--gold-dim` outline.
   - It has a ✕ when it holds text.
   - Its outline is `--gold` when it has the keyboard.
2. The quick filters are flat buttons, side by side, under the tabs. When one line is too short, they continue on a second line.
   - The chosen one has a `--gold` outline, a veil of 28 % gold and a `--gold-pale` text.
3. The rows are the results. A row is about 48 px high.
   - The image comes first.
   - The name follows, in the colour of its quality ([Item qualities](#item-qualities)). A runeword is gold, like a unique. A rune is orange.
   - A quantity of two or more follows the name, in `--faint`.
   - The owner is in the middle.
   - The number of copies is on the right, when there are at least two. An entry of the Collection with a single result has its answer there instead (see "Do I own it?" below).
   - On a result with at least two copies, the number is a [button presented as a link](#5-buttons-and-controls). Dots underline it. It has a veil of 28 % gold while the list of these copies is open. The number on the line of an entry stays plain text.
   - The number of copies stays on one line: "×12 copies" / "×12 exemplaires". Its column is at least 90 px wide. A longer text widens the column. The name then has less room.
   - The row has a second line, smaller and in `--muted`. Under the name, it gives the base and the quality. For a single item, it also gives the place under the owner.
   - While the field is blank, the rows are the recent searches. Each one is a line of plain text, about 35 px high. All 8 show without scrolling.
   - A text that is too long ends with "…".
4. The foot says when the saves were read. When the search finds more rows than the list shows, the number of rows shown is on its right.

**"Do I own it?"** When an entry of the Collection has one result, this result shows its answer. The other entries that the text names have a line. The lines and the results scroll together, in this order:

1. the lines of the entries that have a copy but no result, such as an item in a socket or an item whose copies the text leaves out;
2. the results. When there are more than 100, the first 100 can miss an item that the text names. The results of these missing items then come first. This holds for 5 items at most. An entry with several results has its line just above the first one;
3. the lines of the entries without a copy;
4. the number of the entries left out.

**The answer on a result.** The row keeps its height and its look.

- The answer is on the right of the row. It looks like the answer of a line.
- A rune does not show its quantity after its name. The answer gives the number of copies.
- The column of the owners is narrower. The owners of several copies can continue on a second line. They take two lines at most.

**The lines of the entries.**

- A line is 41 px high, a little less than a result. The picture comes first. It has no frame. An image is 26 px high at most. A pictogram, for an entry without an image, is 28 px high. The name follows, in the colour of its quality. The base is in `--muted`.
- A runeword shows its runes, 24 px each, in place of a picture. It has no base.
- The answer is on the right, in 13 px. The first line gives the number of copies, semi-bold and `--gold-pale`. Zero copies are in `--muted`. The second line gives the state of the Collection, in `--muted`. An entry without a state has no second line.
- When more than 5 entries need a line, "and 7 more" / "et 7 autres" ends the list. This text is on the right, in `--muted`. The entries with their answer on a result do not count.
- The lines have the veil of the fields behind them. A `--gold-deep` line separates the results from the lines above and below them. The line of an entry with several results only has the thin `--border` line of a row.
- A line that opens a card has the light gold veil under the pointer. The other lines have the default cursor.
- The line of a unique or of a set item without a result opens a card. This line is above or below the results. Once chosen, it looks like a chosen row. It has a veil of 28 % gold and the gold bar on its left.

**Recent searches and commands.** Each list has a gold title in the display font (`.section-title`). A small `--muted` line under the recent searches says how to list the commands.

The row of a command has three parts:

| Part | Look |
|---|---|
| its name | semi-bold, in `--gold-pale` |
| what it does | the colour of the text |
| a mention on the right | small, in `--muted`: "Enter" / "Entrée" on the chosen row, "soon" / "bientôt" on a command that is not available |

- A command that is not available is greyed. Its name and its text are at 45 % opacity, like a disabled button. Its mention stays readable, because it gives the reason. The row has the default cursor and no veil under the pointer.
- While the commands show, the quick filters are hidden.
- The list of the commands is too long for the panel. It shows nearly ten rows, then scrolls. The cut row shows that the list goes on.
- The result of the commands `/backup` and `/scan` is a line above the list. The reason of a failure is in the error red. A long result scrolls inside a height of 56 px.

**Field of the panel.** It stays above the tabs. It filters the list of the tabs "Mules" and "Lists". Its placeholder then says what it filters, such as "Filter these copies…". Its look does not change. The ✕ empties it.

**Mules.** The three parts, "Free room", "Not as good or the same" and "Upgrades", are flat buttons with the look of the quick filters.

**Free room.** From top to bottom, under these buttons:

1. The question is a gold title in the display font (`.section-title`).
2. The seven sizes are flat buttons of the same width, with the look of the quick filters. Each one shows the shape of the size, cell by cell, above its text. A cell is 6 px wide.
3. A line in 13 px and in `--muted` says what the order and the green mean. The names of the two grids are on its right, above their columns.
4. The rows are the mules. A row with its grids is 90 px high. The row of a mule that cannot be read has no grid and is lower.
   - The name is semi-bold. The badge of the folder of an archived mule is beside it.
   - The line that gives the room for the size is in `--ok`. Without room, this line is in `--muted`.
   - The number of free cells is under this line, in 13 px and in `--muted`.
   - The inventory and the personal stash are on the right. A cell is 8 px wide. A taken cell is in `--gold-dim`. A free one shows the dark background of a field.
   - A free spot of the size has a dashed `--ok` outline and a `--spot-line` fill at 45 %. The cells are small and the game shows through. So the fill is stronger than on the layout of a sheet.
   - A mule that cannot be read has no grid. The reason is in the error red.

A row has no veil under the pointer, because a click on it does nothing.

**Not as good or the same.** From top to bottom, under the buttons of the parts:

1. The sentence that says which copies you do not need, in `--muted`.
2. The result of "Put all in the buffer", when there is one. It is the block of the [Sort out sub-tab](#sort-out-sub-tab).
3. The gold title in the display font (`.section-title`), with the cells to free. It has no number when there is no cell to free. The text button "Put all in the buffer" is at its end. With a filter, its text gives the number of rows, so it never says "all" wrongly.
4. The rows. They scroll under the title. A long result scrolls too, inside its own block.

**Upgrades.** This part shows its sentence, in `--muted`, then the rows. It has no title, because its button already names it.

In "Not as good or the same" and in "Upgrades", a row is the same as in the view Lists, without the ✕:

- The [comparison of the two copies](#sort-out-sub-tab) is under the name, up to the end of the row. In this comparison, the owner is plain text.
- The number of cells of a spare copy is in 13 px and in `--muted`, aligned to the right. The buffer button follows. A copy worn by a mule has no number. Its place stays empty, so the owners and the buttons stay aligned.

**Lists.** From top to bottom:

1. The two parts, "Favourites" and "Move buffer", are flat buttons with the look of the quick filters.
2. The favourites have a second line of the same buttons, one per list. A name wider than 200 px ends with "…". The buttons take two lines at most, then scroll.
3. The buffer has a sentence in place of this second line, in `--muted`.
4. The rows are the items. A row is about 48 px high, like a row of the search.
   - The image, the name and the base are on the left, like in the search.
   - The owner and the place are on the right, on two lines. The badge of a mule and the folder of an archived character follow the owner.
   - The ✕ is at the end of the row. It is an icon button, without a frame.
   - An item without a copy has its image at 35 % opacity. The text that says so is in `--warn`. Its name stays readable.
   - The question before the removal of such an item is under its row. It has a `.danger` button and "Cancel" / "Annuler".
   - A message about an item of the buffer is a row in `--warn`, with a ✕.

A click anywhere on a row opens the card of the first copy. The row has the [marks of a row](#marks-of-a-row). When an item has several copies, only the copy whose card is open is marked.

<a id="marks-of-a-row"></a>**Marks of a row.** Two rows stand out. The game shows through both.

| Row | Mark |
|---|---|
| the row under the pointer | a veil of 12 % gold |
| the chosen row | a veil of 28 % gold, and the gold bar on its left |

The head, the tabs, the filters and the foot never scroll. The whole panel fits in its window of 640 × 544 px.

**Scroll bars.** No surface of the overlay has a scroll bar around it. Twelve parts scroll with a bar:

- the list of the panel, with the results and the lines of the entries;
- the rows of the part "Free room" of the view Mules. The bar keeps its room when nothing scrolls. So the names of the grids stay above their columns;
- the items of the view Lists;
- the rows of the spare copies, and those of the copies better than a worn one;
- the result of "Put all in the buffer", beyond 80 px;
- the names of the favourite lists, beyond two lines;
- a long result of a command;
- the open tab of a card: the rolls, or the pieces of a set;
- the description of a card, when the window is too low;
- the two cards of a row, together, when the window is too low;
- the lines of the list of the copies, when the window is too low;
- the menu of the favourite lists of a card.

**Readable texts.** A dark shadow surrounds the texts. They stay readable above a bright scene of the game.

**Settings.** The settings view has one row per setting. A `--border` line separates two rows.

- The opacity is a slider. Its name is on the left and its value on the right.
- The surfaces follow the slider at once. So the user judges the result above the game.
- The place has three flat buttons: left, centre, right. There is no gap between them. They have the look of the quick filters. The chosen one has a `--gold` outline and a veil of 28 % gold.
- The shortcut is a text button. During the capture, it says "Press the keys (Esc cancels)" / "Pressez les touches (Échap annule)".
  - A smaller button beside it gives the default shortcut back. It shows only when the saved shortcut is not the default one.
  - The line under them is in `--muted`. It turns red to say what is expected, or to give a refusal of the backend.
  - The name of a shortcut always stays on one line.
  - A second line shows only when Windows refused the saved shortcut. It is in `--error`.
- The [mockup](../design/overlay-v1-mockup/README.md) also shows three checkboxes for the pinned cards, the mouse and the new finds. They do not exist yet.
- There is no choice of the screen.
- There is no "Save" button. A choice is saved as soon as it is made.
- A refusal is a red line under the settings. A refusal of the shortcut is under its field.

**Arrows.** An arrow that opens points down. An arrow that folds points up.

| Where the arrow is | Direction |
|---|---|
| the band, while the panel is folded | down. The tip says "Open the overlay" / "Ouvrir l'overlay" |
| the band, while the panel is open | up. The tip says "Fold the overlay (Esc)" / "Replier l'overlay (Échap)" |

These two tips show only in a browser, like the tips of the dot.

The band is the only place with an arrow. The search and the settings have no button that folds.

**Buttons.** The band and the icon buttons have no plate, even under the pointer. A plate would be an opaque surface above the game.

The section [Textures](#textures) gives the tiles and their drawn sizes.

## 4. Meaning of the outlines and marks

The same item can be shown, picked, in the buffer and dragged at the same time. Each state has its own mark, so they never hide each other.

### Recessed grids

The grids of items are sunk into the page.

| Part | Look |
|---|---|
| grid (`.cells` of `ItemGrid`) | one stone slot per cell, over a `--well` background, with a black line between the cells ([Textures](#textures)). A 1 px black border, a black shadow under the top edge, and a double rim around it: black, `#3f3933`, black |
| equipment slot (`.slot` of `EquipmentDoll`) | each slot is a well of its own: `--well` background, black border, black inner shadow, and a `#3f3933` rim drawn in the 3 px gap between two slots |
| item tile | a 1 px border in the colour of its quality, a dark brown background `rgba(30, 25, 19, 0.85)`, lighter on hover |
| corners | square everywhere |

A grid has no box around it. Its title is a `.panel-title` above it.

### States of an item

| State | Mark | Where |
|---|---|---|
| Ordinary item | 1 px border in the colour of its quality (`currentColor`), dark background, lighter on hover. A rune keeps the white border of a normal item | `ItemGrid` (item grid), `EquipmentDoll` (equipment doll) |
| Item shown (selected, its card displayed) | on a tile, a **gold** frame and a gold background. On a row, a **gold** highlight and a gold bar on the left (details below) | sheets, layouts, Items tab, collection wall, Favourites sub-tab |
| Ethereal item | tile at 70 % opacity | layouts |
| Item that does not match the filter | tile at 22 % opacity, still clickable | Overview of the character sheet |
| Hidden item of a grid, of the equipment or of a shared stash tab | a tile like any item (details below) | layouts |
| Cells taken by a hidden item that is not served (no record) | hatched cells, dashed border (`.hidden-cell`), tooltip "Miscellaneous item (not listed)" | layouts |
| Free spots of a size | cells outlined with 2 px **green dashes** (`--spot-line`) over a very light green fill (`--spot-bg`), shown while a size is hovered (`.spot`). The border is drawn inside the spot, so the spot keeps the size of its cells | character sheet of a mule, Transfer tab |
| *(item move)* Item picked for a move | the same **gold** frame and background as the item shown, plus a **gold tick** in the bottom left corner of its tile (`PickMark`). In a list: its ticked checkbox | lists, layouts |
| *(favourite lists)* Ticked favourite | the look of a picked item: gold frame, gold background, gold tick | favourites panel, Favourites sub-tab |
| *(TASK-49)* Duplicated identifier (`duplicateId`) | **orange** ⧉ mark (details below) | lists, layouts, buffer, Items tab |
| *(TASK-50)* Character present in several folders (`homonymFolders`) | **orange** badge "⧉ n copies" (details below). On a row of the narrow list, the sign ⧉ alone | character cards and rows, character sheet |
| *(item move)* Item in the buffer | **cyan** inbox mark in the top right corner of its image (`BufferMark`), and on its banner (`×N` for a group of copies) | lists, layouts, Items tab |
| *(item move)* Arriving item in the "Move to…" preview | **cyan** 2 px outline (`.arriving`) | preview of the dialog |
| *(item move)* Item tile of the "Move to…" series | included, excluded or greyed (details below) | tiles of the dialog |
| *(item move)* Footprint of a dragged item | **white** 2 px frame (`--footprint`), **red** when it would not fit (details below) | every drag and drop: Transfer tab, "Move to…" preview |
| *(item move)* Buffer window under a dragged item | frame outlined in **white** (details below) | Transfer tab |
| *(favourite lists, TASK-26)* Item in a favourite list (button) | the ★ of its row is **full and gold** (`--gold`, `.star.on`), otherwise a hollow ☆, muted. Its tooltip names the lists | lists of the sheets, Items tab |
| *(favourite lists, TASK-26)* Item in a favourite list (mark) | **gold** ★ mark (details below) | lists, layouts, Items tab |
| *(favourite lists)* Entry not found in the saves | its image dimmed in the sub-tab, its whole tile dimmed in the panel, "Not found" under its name (details below) | Favourites sub-tab, favourites panel |

### Details of some marks

**Vertical gold bar of a selection.** A `--gold` bar on the left edge tells which line of a list is selected.

- It is 2 px wide everywhere. The variable `--selection-bar` of `style.css` gives this width. A guard test refuses any other width.
- One bar is not a selection: the notice of the simulated exchange of the two weapons has the same bar.
- It takes no room: the text of the line does not move.
- On a line with a border, the bar starts at the outer edge of the border. It covers the 1 px of the border and 1 px inside the line. A gold border does not make the bar wider.

| Line | Component |
|---|---|
| the row of the item shown | none: the rule of `style.css` for the rows of items, described below |
| the current entry of the left menu | `FolderSidebar` |
| the open favourite list | `FavouriteLists` |
| a list that holds the item, in the menu of the star | `FavouriteListMenu` |
| the chosen row of the search of the overlay | `OverlaySearch` |
| the item whose card is open, in the view Lists and in the parts "Not as good or the same" and "Upgrades" of the overlay | `OverlayListRow` |
| the highlighted copy, in the list of the copies of the overlay | `OverlayCopiesList` |
| the piece described, in the tab "Set" of the card of the overlay | `OverlayCardSet` |
| the collection shown | `CollectionSelector` |
| the chosen quest | `QuestsPanel` |
| the level row of the shown weapon set, in the detail of a skill | `SkillDetails` |
| the chosen result of the overlay | `OverlayResult` |

These two vertical lines are not this bar:

- the line on the left of a list of copies. It is `--gold-deep` and marks the whole list, not a selection;
- the bar of the current piece of a set in `SetPanel`, on the item card of the application. It is green, the colour of the sets. The tab "Set" of the card of the overlay has the gold bar.

**Item shown and item picked.** Both have the same gold mark. Only a picked item has a tick in addition. The rules are global, in `style.css`: no component draws its own mark, and none is blue.

- **A tile** (grid, equipment, collection wall), shown (`.sel`, `.shown`) or picked (`.picked`):
  - a `--gold` border, doubled by a 1 px `--gold` line inside it;
  - a gold-brown background, `rgba(120, 92, 40, 0.55)` to `rgba(70, 54, 26, 0.35)`;
  - an unusable item keeps its red background (`--unusable-bg`) inside the gold frame.
- **The pick mark** (`PickMark`): a `--gold-pale` plate of 11 px with a dark ✓.
  - It sits in the bottom left corner of the tile, on the dark background of the corners (`--mark-bg`). The other corners are taken: ⧉ top left, the buffer mark top right, ★ bottom right.
  - It is decorative (`aria-hidden`). The tile tells its state to a screen reader with `aria-pressed`.
  - The read-only sheet of a backup shows no pick: neither the tick nor the frame.
- **A row** of a list whose item is shown:
  - the vertical `--gold` bar described above, on its left, 2 px wide;
  - a gold highlight over the whole line, buttons included: `rgba(120, 92, 40, 0.42)` on the left to `rgba(70, 54, 26, 0.3)` on the right.
  - On this row, the value of every status icon is written in `--text`. The pictogram and the border of the icon keep their colour.
  - The bar and the highlight apply to these rows:
    - a row of a sheet;
    - a row of the Items tab;
    - a closed group banner that holds the item shown;
    - a row of the open list, in the Favourites sub-tab (its border is also `--gold`);
    - a result of "Add items", in the same sub-tab;
    - a row of the Sort out sub-tab (its border is also `--gold`).
  - In the Items tab, a copy listed under its group is indented. Its bar and its highlight start after the 20 px indent, on the line of the group.
- **A picked row** has no frame: its ticked checkbox tells it (gold `accent-color`).

**Hidden item.** A hidden item is a miscellaneous item ([`RG-OBJ-01`](../functional/functional-specification.md#rg-obj-01): potion, tome, scroll, key, quiver…), neither listed nor counted.

- It is a tile like any item, with its image. An item without a game image has the pictogram of its category.
- It is selectable, draggable and pickable.
- It has no buffer button: hidden items have no row.

**Duplicated identifier** (`duplicateId`, two items with the same game identifier). The orange ⧉ mark is `DuplicateMark`, with `role="img"`. Its tooltip and label are the text `badge.duplicateId`. It is placed:

- after the name of its row;
- on the banner of its group of copies;
- in the top left corner of its image on layout and buffer tiles;
- in the top left corner of its image in the open list of the Favourites sub-tab.

**Character present in several folders** (`homonymFolders`). The orange badge "⧉ n copies" is `HomonymBadge`:

- class `.badge.homonym`, colour and border `--duplicate`, `role="img"`;
- its tooltip is the text `badge.homonymFolders`, naming the other folders;
- its label is "{copies}. {also}";
- on a character card it is the last badge, after the partial badge;
- on the sheet header it is the last of the status badges.

**Item tiles of the "Move to…" series.**

| State | Look |
|---|---|
| included | ticked gold checkbox, 1 px **gold-dim** border, as any tile |
| excluded | empty checkbox, 1 px **dashed** `--border` border (`--gold-dim` on hover), whole tile at 45 % opacity |
| greyed (included but refused or warned) | image and text in grey (`grayscale`, 60 % opacity). Its reason underneath, in error text or in warning yellow |

**Footprint of a dragged item.**

- In a grid, a **white** 2 px frame (`--footprint`) on the cells the item would take. The hovered cell is its top left cell.
- The frame is **red** when the item would not fit: outside the grid, or over another item.
- On an equipment doll, the hovered slot is outlined in white. It is red when the slot is taken, or when the item does not fit that slot (`equipSlots`: the equipment slots that accept the item).

**Buffer window under a dragged item.**

- While an item of a layout is dragged over the buffer window, the frame of the window is outlined in **white** (`--footprint`, 2 px). The gold double frame is hidden meanwhile.
- The outline says that dropping the item there puts it in the buffer.
- It is made of the border colour plus a 1 px inset shadow, so the window keeps its size.
- The outline goes when the item leaves the window, is dropped, or the drag ends.
- An entry dragged from the buffer itself does not outline it.

**Item in a favourite list (mark).** The gold ★ mark is `FavouriteMark`, with `role="img"`. Its tooltip and label are the text `favourite.in`, naming the lists. It is made like `BufferMark`:

- after the name of its row, after the buffer mark;
- on the banner of its group of copies: `★×N`, the copies in a list;
- in the **bottom right** corner of its image on layout tiles;
- none on the sheet of a backup (`readOnly`), which shows no buffer mark either.

**Entry not found in the saves.** Under its name, "Not found" is followed by " — last seen: owner · place" when a scan found it before (*TASK-26*).

| Where | What is dimmed | "Not found" |
|---|---|---|
| Favourites sub-tab | the image alone, at 35 % | in `--warn` |
| favourites panel | the whole tile, at 50 % | muted |

In the sub-tab, the texts say what to do. So they stay readable.

## 5. Buttons and controls

### Kinds of buttons

| Kind | Look | Used for |
|---|---|---|
| text button (`button` of `style.css`) | a plate of lighter stone with one `--gold-deep` hairline, square (below). On hover the hairline turns `--gold` | every button that carries text |
| `primary` | the main button (below) | the main action of a screen, of a form or of a window |
| `danger` | a red frame `#8a332d` on a dark red plate `#1c0f0d`, light text `#ffb3ad`, no gem. On hover the frame turns `--red` | an action that cannot be undone from its window |
| `small` | the compact version: padding 3×8 px, 12.5 px | compact buttons |
| `ghost` | transparent, muted, no frame. On hover: `--text`, `--panel-3` background, `--border` frame | icon-only buttons, and the four buttons of the header |
| `small star` (`FavouriteButtons`) | icon-only but framed: the hairline of a text button, on a flat plate | the star of an item row *(favourite lists)* |
| `small buffer-toggle` (`BufferToggle`) | icon-only but framed: the hairline of a text button, on a flat plate | the buffer button *(item move)* |
| `a.button` | the plate and the hairline of `button` | a link presented as a button |
| `button.link` | no frame, gold underline on hover | a button presented as a link |

A tab is a button too, with its own look (below). The rule of the text buttons leaves the tabs out.

**The plate of a text button.** The texture layer draws it ([Textures](#textures)).

| State | Look |
|---|---|
| at rest | the button stone, darker towards the bottom. A dark groove follows the border. The top and left edges catch the light, the bottom edge is in the shade |
| hovered | the light of the top edge is stronger |
| pressed | the plate sinks: the stone is darker, a black inner shadow replaces the light of the edges |

- The text has a thin black shadow.
- Some buttons keep the flat plate `#100e0c` of `style.css` or the background of their component. They are listed in [Textures](#textures).

**The main button** (`button.primary`). Its frame, its corners and its gems are drawn in CSS. Its plate is a texture.

- **Plate**: the button stone, darker towards the bottom ([Textures](#textures)).
- **Frame**: 3 px, bevelled. It is a gold gradient at 135°, from light gold to dark gold and back. A dark line and a faint gold line follow inside it.
- **Cut corners**: each corner is cut at 6 px (`clip-path`).
- **Gems**: a round blue gem set in gold at each end, 11 px, 10 px from the edge. Only the main button has gems.
- **Text**: `#f6ecd4`, letter spacing 0.05em, with a black shadow under it. Padding 8 × 34, so that the text clears the gems.
- **Hover**: the frame lightens.
- **Pressed**: the plate sinks. It is darker, under a black inner shadow.
- **Focus**: the cut corners would cut an outline drawn outside. So the gold outline is drawn inside the frame, in `--gold-pale`.
- **Disabled**: it keeps its full opacity, and turns grey and darker (`grayscale(0.7) brightness(0.75)`).
- **Link**: a link can have the same look (`a.button.primary`). "Download" of the About window is such a link. It opens a page.
- It is taller than the other buttons. In the foot of a window, each button keeps its own height, centred on the line.

### Rules

- **The main action of a screen or of a window is `primary`.** Examples: "Save" of a form, "Move" of "Move to…", "Restore" of a backup character, "Put in the buffer" of the open favourite list, the confirm button of a question. In the Backups tab, the main action is "Save" of the settings. "Back up now" is a plain framed button. The Scans tab has one main action per window. "Scan now" is the main action of the scans window. "Save" is the main action of the settings window. "Export the data…" is the main action of the Data tab of the Settings dialog.
- **A dangerous action is `danger`, never `primary`.** Examples: the deletion of a folder, of a backup or of a dated collection, the import of the data.
- **A button that carries text has the hairline.** A short label next to a field takes `white-space: nowrap`. A text button never has the `ghost` class. There is one exception: the four buttons of the header. They carry a word under their sign, and they are `ghost`.
- **`ghost` is reserved for icon-only buttons**, and for the four buttons of the header:
  - ✎ and 🗑 of the folders;
  - ✕ to close, to empty the search field, to remove an active filter;
  - the drawn chevron and the drawn pin of a floating item card;
  - ⟳, ?, ⚙ and ⓘ of the header, each with a word under its sign. They stay without frame, like the tabs beside them;
  - ✎ and the drawn bin of a favourite list (`small`);
  - ✕ that removes an item from its favourite list;
  - ▸ / ▾ of the favourites panel (plain `ghost`, not `small`, so that it reads);
  - the drawn folder and the drawn bin of a dated backup, in the Restore window of the Backups tab.
- **The I / II choice of the weapon set** is a view selector (below), not a pair of `ghost` buttons.
- **Exception: the buffer button** *(item move)*. `BufferToggle` is icon-only but **framed** (`small buffer-toggle`):
  - the flat dark plate of `style.css`, without the button stone;
  - an 18 px inbox icon, about 28 px high;
  - muted when the item is not in the buffer;
  - icon and border cyan (`--buffer`) when it is, kept on hover.
- **Exception: the exchange of the two weapons.** `WeaponExchange` is icon-only but **framed**, on the stone plate of a text button. Its look: [ui-design-character-sheet.md, Character tab](ui-design-character-sheet.md#character-tab).
- **Exception: the star of an item row** *(favourite lists)*. `FavouriteButtons` is icon-only but **framed** (`small star`). It has the size of the buffer button beside it. Its look:
  - the same flat dark plate, without the button stone;
  - 32 × 28 px, the star at 15 px;
  - a hollow ☆, muted, when the item is in no list;
  - a full ★ with a gold border when it is in a list;
  - with its menu open: gold too, on `--chosen-bg`.
- **A link presented as a button** (`a.button`, global rule of `style.css`).

  It is used for:
  - "Download" of the new version banner;
  - the export of the data.

  "Download" of the About window is a link too, but it has the look of the main button (`a.button.primary`, above).

  Its look:
  - the same stone plate, hover, focus and `small` variant as `button`;
  - text colour `--text`, not underlined;
  - content inline (gap 6), so that an icon can follow the label.
- **A button presented as a link** (`button.link`, global rule of `style.css`). It is an exception to "a button that carries text has the hairline".

  On the character sheet, it is used for:
  - the item names in the side windows of the Skills and Mercenary tabs;
  - the item names in the pinned detail of a value;
  - a value that has a detail. This one is underlined with dots (section 7.3).

  In the search of the overlay, it is used for the number of copies of a row. This one is underlined with dots.

  With the favourite lists, it is used for:
  - the names of the lists under an item card;
  - "Manage the lists" in the menu of the star.

  Its look:
  - A real button: keyboard reachable, Enter and Space.
  - Neither frame nor background nor padding. There is one exception for the background: the number of copies of a row of the overlay has a veil of 28 % gold while its list is open.
  - The font and colour of its text: muted, or the colour of a set line (set green, or the game's gold for a whole set).
  - On hover and keyboard focus, it is underlined in gold and its text turns `--gold`. An owner name (`OwnerLink`) looks the same on hover.
  - No focus outline: the gold text and underline mark it. There is one exception: the number of copies has a `--gold` outline of 1 px at keyboard focus.
- **Decorative icon.** A text button may start with a decorative SVG icon (`aria-hidden`), at the height of the neighbouring lists: "Select all" / "Unselect all" have a ticked and an empty box of 14 px. "Unselect all" is the same button in the toolbar of the characters and in the bar of the picked items (section 7.9).
- **Icon of an action.** Some text buttons start with the icon of their action (`ButtonIcon`). The same action has the same icon on every text button:

  | Icon | Meaning | Buttons |
  |---|---|---|
  | a cell and an arrow to the right | move items | "Move to…", "Move to {owner}" |
  | the outline of a star | add to a favourite list | "Add to a list…" |
  | an arrow down between two lines | unfold every group | "Expand all" |
  | an arrow up between two lines | fold every group | "Collapse all" |
  | the tray of the buffer, with its arrow | put in the buffer | "Put in the buffer" (favourites panel, Favourites sub-tab), "Put all in the buffer" (Sort out sub-tab) |
  | the tray of the buffer, with a cross | empty the buffer | "Empty the buffer" |
  | a floppy disk | back up the saves | "Back up now" |
  | a clock with an arrow that goes back | restore a backup | "Restore a backup…" (Collection tab), "Restore" (sheet of a backup character, choice between two dated collections) |
  | a calendar with a plus | start a dated collection | "New dated collection" |
  | a bin | delete | "Delete the dated collection" |
  | an open folder | open a folder in the Explorer | "Open the backup folder", "Open the logs folder" (Log tab and Data tab) |
  | a folder with a plus | create an archive folder | "New folder" (Characters tab) |
  | the crossed arrows of the entry "Active characters" | put an archived character back in the game | "Back to active characters" |
  | a file with an arrow down | export | "Full export" (Items tab), "Export the data…" |
  | a file with an arrow up | import | "Import data…" |
  | a funnel with a cross | remove every filter | "Reset filters" |
  | an arrow in a frame | open another screen | "Open Move" |
  | a cross | remove from a list or from the buffer | "Remove from the list" (item not found), "Remove from the buffer" (notice of an item that could not be checked) |
  | a plus | add an item to the open list, or a new list | "Add" (window "Add items"), "Create" (field "New list", menu of the lists) |
  | an arrow that turns back | put the default text back | "Default message" |
  | a round arrow, like the sign of "Scan" in the header | read again | "Scan now", "Refresh" (Log tab), "Retry" (search that failed), "Reload the page" (view that could not be loaded) |
  | an arrow with two right angles | go back | the back buttons (below) |

  - The icon is an SVG of 16 px, 8 px before the text. The tray of the buffer and the crossed arrows are 17 px. The arrow of the back buttons is a little smaller (see "Back button" below).
  - The lines are thin, with square ends and sharp corners. The tray keeps the rounded lines of the buffer button of the rows. The bin keeps the rounded lines of the icon-only bins.
  - The icon has the colour of the text of its button, also when the button is disabled. It is decorative (`aria-hidden`).
  - The icon does not change the height of the button. In a button wider than its text, the icon and the text are centred together.
  - The icon takes the place of a "+" in the text. So "New folder" and "Add" have no "+". The choice "+ New folder…" of a drop-down list keeps its "+". A drop-down list cannot hold an icon.
  - The buttons that end a dialog have no icon. They are "Cancel", "Close", "Save", "Move" and the confirm button of a question. "Create" of a new folder is such a confirm button. "Restore" of the choice between two dated collections has its icon, because it does not end the dialog.
  - On the main button, the icon is between the left gem and the text.
- **Back button.** A small text button goes back to what was shown before (`BackButton`). It starts with an arrow with two right angles. The arrow is an SVG of 15 px, 7 px before the text. These buttons are "Show every list", "All backups" and "Summary". A button that closes, undoes, turns a page or gives a character back to the game does not carry this sign.
- **Titles of the item move buttons** *(item move)*. Every button of the item move interface has a native `title`: Transfer tab, buffer window, selection bar, "Move to…" window.
  - It is a short sentence saying what happens: "Untick every selected item", "Remove every item from the buffer; the items stay in their saves"…
  - A disabled button says why in its `title`. Example: while "Move" of "Move to…" is disabled, its `title` says one of:
    - a move is in progress;
    - the move stopped;
    - no included item fits the destination.
  - An icon-only button's `title` is its action: "Close", "Remove from the buffer".

### States and fields

| Element | Look |
|---|---|
| disabled button | 45 % opacity, default cursor. The main button turns grey instead (above) |
| focus (`:focus-visible`) on buttons, fields and lists | 2 px `--gold` outline, 1 px away |
| fields and native lists | `--panel` background, `--border` border, square, padding 6 × 10 |
| placeholder of a field | `--faint` |
| checkboxes and radio buttons | gold `accent-color` |

### Tabs and sub-tabs

A tab is a `button` with `role="tab"`. One shared rule of `style.css` draws every tab of the application: the six tabs of the header and the tabs of every sub-tab bar.

| State | Look |
|---|---|
| at rest | plain text in the display font: no plate, no frame, `--muted`, 13.5 px, letter spacing 0.1em. Padding: 6 px above, 8 px below, 14 px on each side |
| hovered | `--gold-pale` |
| open (`aria-selected="true"`) | `--gold-pale`, and a 2 px `--gold` line under it. In the middle of the line, a **blue gem** set in gold: a small diamond of 8 px, the same blue as the gems of the main button |

The gem and the line rely on `aria-selected`: a test checks that every tab bar sets it.

**Sub-tab bars** carry the class `.subtabs`. The tabs are in a row that wraps, on a divider as wide as their content. The divider is a strip of worn gold between two dark lines, 4 px high ([Textures](#textures)). The gold line and the gem of the open tab lie on it. None styles its tabs locally. The bars are those of:

- the Transfer tab;
- a shared stash shown on a side of the Transfer tab;
- the Settings window;
- the Log tab of the Settings window;
- the character sheet;
- the sheet of a shared stash, in the Characters tab;
- the panel of the overlay ([Surfaces of the overlay](#surfaces-of-the-overlay));
- a card of the overlay ([Surfaces of the overlay](#surfaces-of-the-overlay)).

A bar changes the look of its tabs with variables only:

| Variable | What it sets | Default |
|---|---|---|
| `--tab-color` | text of a tab at rest | `--muted` |
| `--tab-open-color` | text of the open tab | `--gold-pale` |
| `--tab-inset` | gap between the sides of the open tab and its gold line | 0 |
| `--tab-side` | padding on each side | 14 px |
| `--tab-size` | size of the letters | 13.5 px |
| `--tab-spacing` | spacing of the letters | 0.1em |

**Tabs of the header.** They are larger than the sub-tabs, on the worn metal of the header. Like the sub-tabs, they have no plate. They are 38 px high, with 11 px on each side. Their letters are 15.5 px, with a spacing of 0.03em. Their text is `#c9b48c` at rest and `#f0d48a` when open. Their gold line stops 11 px from each side. Section 7.1 gives the widths at which they tighten.

**Sub-tabs of the character sheet.** Their bar runs across the whole sheet, above its body.

- The side padding of each tab follows the width of the sheet. Both languages hold on one line in a sheet of 800 px or more. In a window of 1100 px, the French tabs take two lines.
- The sizes are in ["Tabs" of ui-design-character-sheet.md](ui-design-character-sheet.md#tabs).

### Choice among views

`ViewSelector` is the choice among a few views, one open at a time. It is used wherever the user picks one view out of two to five.

- Joined `small` buttons, 31 px high. Each one covers the edge of the previous one.
- The open view: `--chosen-bg` background, `--gold` border, `--gold-pale` text. Its border shows on both sides, above its neighbours.
- A view can show its count after its label: `--muted`, `--gold` on the open view. A total can follow the count: "Quests 54 / 81".
- The buttons are a group named by a label (`role="group"`). The open one is pressed (`aria-pressed`).

| Variant | Look | Used by |
|---|---|---|
| label shown | the label above the buttons, 12 px, `--muted` | the filter of the collection wall. On the character sheet: the weapon set, in the bar under the tabs, and the choice between the quests and the waypoints |
| wide | the buttons share the full width of their column | the Saves choice of the Items tab |
| stacked | the buttons one under the other | the period of the pace of the finds |
| compact | 20 px high, 11 px, to hold in the line of a title | the I / II choice of the weapon set in the Transfer tab. It is at the right of the title of the equipment. The shape of a Druid, on the card of a skill (wide too) |

The I and II of the weapon set show their full name on hover: "Weapon set I". Their group is named "Weapon set".

### Home-made lists and menus

- **Home-made lists** are used where a native `select` cannot draw the content: `SizeSelect` shows the shape of each item size. They have `role="listbox"` and are keyboard-operable ([`ENF-06`](../functional/functional-specification.md#enf-06)).
- **Menus** are `ExportMenu` (export of the inventory), *(favourite lists)* `FavouriteListMenu` (the favourite lists) and `SkillMenu` (the skills of a button, on the character sheet). They have `role="menu"`. They close on a second click, Escape, a click elsewhere or a choice.
- An open list and a menu float: they have the rounded look of section 3. Section 7.9 gives their lines.

**Examples.**

- Text buttons: "Select all" / "Unselect all", "Default message", "Cancel" of the questions and of the settings, "Reset filters" and the search examples of the Items tab.
- Icon-only `ghost` buttons: ✕ to close (`ghost close`), and "?" (a link styled as a ghost button).

## 6. Badges

Badges are small square boxes `.badge`: 11.5 px, padding 1 × 7, `--panel-2` background, `--border` border, muted text, on one line.

### Global variants (`style.css`)

| Variant | Look |
|---|---|
| `dead` | white on dark red `#6b2a25`, border `#8b3a33` |
| `archived` | `--gold-pale`, border `--gold-deep` |
| `mule` | light blue `#9fc7e8`, border `#2f4a61` |
| `warn` | `--warn`, border `--warn-border` |
| `trigger-badge` | the trigger of a backup or of a scan, in the state and in the history of the Backups and Scans tabs (`BackupState`, `BackupHistory`, `ScanState`, `ScanHistory`). Its colours are given below |

A badge that names an archive folder (`FolderBadge`) starts with the folder pictogram of the folder sidebar: 1em high, in the colour of its text, 4 px before the text.

- It is never wider than its place. A name that is too long ends with "…". The tooltip of an archive folder gives it whole. So the badge never goes out of a card nor under the buttons of a row.
- In a line of copies, it takes 50 % of the line at most. In the card of a collection entry, it takes 40 % at most. The name of the owner stays readable.

### Variants scoped to their component

| Variant | Component | Use | Look |
|---|---|---|---|
| `homonym` | `HomonymBadge` | a character present in several folders (section 4) | `--duplicate` |
| `space` | `CharactersView` | free-room count of a mule card or row, with the item shape | light green `#a6e0a6` on a dark green |
| `copies` | Items tab | "×N copies" of a group | `--gold` on a `--gold-dim` border |
| `novelties` | header (`App.vue`) | on the Collection tab, the number of finds of the collection not seen yet. Tooltip and label: "N new finds", or "1 new find" | `--gold` on a `--gold-dim` border, like `copies`, in the body font. The count draws the eye but is not a warning |
| `new` | backup history | "new folder" of a backup run | `--ok`, border `--ok-border` |
| `git` | backup history | git outcome of a backup run | `--ok` when committed or pushed, `--error` on an error |
| `origin` | `CollectionStats` | origin of a find, in the list of the last finds | the plain badge, smaller (12 px) |

Colours of a `trigger-badge`:

| Trigger | Who started the backup or the scan | Colour, border |
|---|---|---|
| manual | the user | `--gold-pale`, `--gold-deep` |
| daily; automatic scan | the application alone | `--automatic`, `--automatic-border` |
| game launched, during the game, game closed; continuous scan | the game | `--warn`, `--warn-border` |
| start-up; change | | the plain badge |

The trigger "change" / « Changement » is that of a scan that follows an action of the application:

- a character moved to a folder, or a folder created, renamed or deleted;
- items moved;
- a character restored from a backup;
- data imported;
- a change of the saves folder, of a language, of the miscellaneous items, of the game mode, or of the setting of the dated collections.

### Other badges and rows

- **The gold line** (`GoldLine`) gives the gold of a character or of a shared stash, on one line. Its background is a dark veil (45 % black) over what lies under it. The line shows:
  - the picture of the gold, 20 px: the gold button of the game (`assets/gold.png`). Its text alternative is "Gold";
  - where the gold is: "Character:", "Personal stash:" or "Stash:", in `--muted`;
  - the amount, semi-bold, in `--gold-pale`.

  It has the box of a badge: `--border` line, 13 px. A character sheet shows two of them, a stash sheet one.
- Numbers go through `formatNumber` (`i18n.ts`), with the separators of the interface language.
- **The legend row** (`LegendRow`) starts with the word "Legend", in the display font and `--gold-pale`, before a row of samples. So the small squares and marks read as samples, not as boxes to tick. The row is 12.5 px, `--muted`, between two `--border` lines. The collection wall uses it for the looks of its tiles (section 7.12). The character sheet uses it for the marks of a tile and for the colours of a value (section 7.3). The stash sheet uses it for the marks of a tile (section 7.4).

## 7. Screen layout

What follows describes the disposition of each screen and recurring block as the templates and their styles draw it. Component names are in parentheses. Sizes are in px. "Left → right" and "top → bottom" give the order of the regions.

### Components named in this section

All but `App` are files of `frontend/src/components/`. [architecture.md](architecture.md#front-end-components) gives the folder of each one.

| Component | What it draws |
|---|---|
| `App` | the application frame: header, banner, tabs, messages of the last action |
| `CharactersView` | the Characters tab: left menu, cards or rows of the characters, sheet drawer |
| `CharacterCard`, `CharacterRow` | a character of the list: a card over the full width, a row beside an open sheet |
| `FolderSidebar` | the left menu of the Characters tab: folders and sub-entries |
| `CharacterDetail` | the character sheet: header, tabs, bar under the tabs, side window, floating cards |
| `SheetOverview`, `SheetCharacter`, `SheetMercenary`, `SheetItems` | the Overview, Character, Mercenary and Items tabs of the character sheet |
| `OverviewSummary` | the summary of the key values, under the grids of the Overview |
| `LayoutLegend` | the legend of the marks of a tile, on the Overview of a character and of a shared stash |
| `CharacterLayout` | the item layout of a character: equipment, mercenary, inventory, cube, personal stash |
| `EquipmentDoll` | an equipment doll (character or mercenary) |
| `ItemGrid` | a grid of items: inventory, cube, stash |
| `FreeSpacePanel` | the free-space strip of a character |
| `CarryConflicts` | the carry-limit warnings of a character |
| `StatsPanel` | the statistics tables of the Character and Mercenary tabs |
| `SelectedSkills`, `SelectedSkillCard` | the Skills block of the Character and Mercenary tabs, and its card of a skill |
| `SkillMenu`, `SkillPicture` | the menu of a card of the Skills block, the picture of a skill |
| `AuraChoice`, `TimedSkillChoice` | the choice of the auras and of the active skills that count, under the statistics |
| `ChoiceList`, `ChoiceLine` | their list of checkboxes and of groups of radio buttons, and one line of it |
| `AdvancedStats` | the list of the advanced statistics of the Character and Mercenary tabs |
| `SourcedValue` | an underlined value that opens its detail by source |
| `StatSources` | the detail of a value by source (floating or laid in the side window) |
| `MercenaryCard` | the identity card of the mercenary |
| `ExperienceBar` | a level and experience bar |
| `MercenaryAuras` | the Auras panel, in the side window of the Mercenary tab |
| `SkillTreesPanel` | the Skills tab: the three trees and the skills from items |
| `SkillArrows` | the arrows of a skill tree |
| `SkillLevel` | the level of a skill, and its composition under the pointer |
| `SkillDetails`, `SkillsSummary` | the side window of the Skills tab: detail of a skill, summary. `SkillDetails` also serves an aura of the mercenary |
| `QuestsPanel` | the Quests and Waypoints tab: the choice of the view, one block per act |
| `QuestDetails` | the side window of the Quests tab: summary, detail, legend |
| `StashDetail` | the shared stash sheet: header, tabs, floating cards |
| `StashOverview` | the Overview tab of the shared stash sheet |
| `StashStacks` | the Runes, Gems and Materials tabs of the shared stash sheet |
| `ItemsView` | the Items tab |
| `SettingsDialog`, `AboutDialog` | the Settings dialog, the About window |
| `DataPanel`, `DataImportDialog`, `ImportRule` | the Data tab of the Settings dialog, the window "Import data", the framed rule of the import that both show |
| `DialogHost` | the confirmation, alert and prompt dialogs |
| `ItemMoveDialog` | the "Move to…" window |
| `UpdateBanner` | the new version banner |
| `BackupView` | the Backups tab: one page of four windows |
| `BackupState`, `BackupRestore`, `BackupHistory`, `BackupSettings` | the four windows of the Backups tab: the state with "Back up now", the dated backups and their characters, the history, the settings |
| `BackupSheet` | the window over the Backups tab that holds the read-only sheet of a character of a backup |
| `ScansView` | the Scans tab: one page of two windows |
| `ScanState`, `ScanHistory`, `ScanSettings` | the parts of the Scans tab: the state with "Scan now", the history, the settings window |
| `HistoryPager` | the pager of a history |
| `TransferView` | the Transfer tab: its strip and its sub-tabs |
| `MoveView` | the Move sub-tab |
| `BufferPanel` | the buffer panel |
| `FavouritesPanel` | the favourites panel of the Move sub-tab |
| `OwnerPanel` | the window of an owner of the Move sub-tab |
| `OwnerPicker`, `OwnerTitle` | the choice of the owner and the title of this window |
| `StashTabs` | the tabs of a shared stash in this window |
| `StashGrids` | the grids of these tabs: all of them together (overview), or one alone. The Overview of the stash sheet uses it too |
| `RefusedDrop`, `RefusedHere` | the message of a refused drop, the words "refused here" next to the title of a grid |
| `FavouritesView` | the Favourites sub-tab: its three windows and its floating cards |
| `FavouriteLists`, `ListRename` | the window of the lists, the renaming of a list |
| `FavouriteEntries` | the window of the open list |
| `FavouriteAddItems`, `ItemSearchPicker` | the window "Add items", its search |
| `SpareView` | the Sort out sub-tab: its search field, its two windows and its floating cards |
| `SpareRow` | a row of the Sort out sub-tab |
| `SpareValues` | the comparison of two copies. The overlay uses it too |
| `SpareOutcome` | the result of "Put all in the buffer". The overlay uses it too |
| `GrowingRows` | the rows of a long list, drawn as the user goes down. The three sub-tabs of Transfer and the views Mules and Lists of the overlay use it. It has no look of its own. The scroll bar gets shorter as the rows come |
| `ItemTile` | the content of an item tile (buffer, favourites panel, "Move to…") |
| `CollectionView` | the Collection tab: its three windows |
| `CollectionSummary`, `CollectionBar` | the summary of the collection under the list of the collections, the bar of a percentage |
| `CollectionStats`, `CollectionProgressChart` | the statistics of the Collection tab: the last finds, the progress chart with the pace of the finds |
| `CollectionWall`, `CollectionTile`, `CollectionEntryDetail` | the wall of the Collection tab, one of its tiles, the card of a found entry |
| `CollectionReferenceCard` | the card of a missing unique or set item of the wall |
| `CollectionPicture`, `NotOwnedMark` | the picture of a collection entry, the mark of an entry no longer owned |
| `CollectionRestoreDialog` | the window "Restore a backup…" of the Collection tab: the backups of the collection |
| `CollectionSelector` | the top of the left window of the Collection tab: the list of the collections, the buttons and the state of the dated collection |
| `BackButton` | the button that goes back to what was shown before |
| `ButtonIcon` | the icon of an action, before the text of a button |
| `PopWindow` | the window that opens over a page: veil, frame, title strip, content, foot |
| `ItemCardColumn` | the card of an item: a column of blocks |
| `CardTools` | the fold button, the pin and the ✕ in the corner of a card |
| `ItemPairCard` | the two cards of a row of the Sort out sub-tab, side by side |
| `ComparedCards`, `CardBand`, `ComparedLine` | the parts of these two cards: the grid of both, a band, a line that differs. The overlay uses them too |
| `CardPlace` | the band above the description of an item: the portrait of its owner, then its lines (item, owner, place, size, folder) |
| `OwnerPortrait` | the portrait of the owner in the band of a card: a class, or a chest for a shared stash |
| `ItemTooltip` | the description of an item, the first block of its card |
| `ReferenceItemText` | the text of a unique or of a set item described from the game tables |
| `CopiesPanel`, `CopyList` | the block of the copies of a unique, of a runeword or of a piece of a set; the list of the copies, one line each |
| `ViewSelector` | the choice among a few views |
| `GoldLine` | the gold of a character or of a shared stash, on one line |
| `LegendRow` | a row of samples that starts with the word "Legend" |
| `PickMark` | the tick of an item picked for a move, and of a ticked favourite |
| `FavouriteTick` | the button that ticks a favourite, stretched over its tile or its row |

The recurring blocks are described in section 7.9.

### 7.1 Application frame (`App`)

#### Whole page

The page is a column of the window height: header, banner (when needed), content. Its height is `--screen-height`, the height of the window in the unit of the zoomed page (section 3).

- The content takes the rest of the height (`flex: 1`, `min-height: 0`).
- Each tab scrolls inside itself. The page never scrolls.

#### No content out of reach

Whatever the window height, every region whose content can exceed it scrolls, with the thin gold scroll bar:

- the left menu;
- the cards area;
- the character and stash sheets;
- the Items filters, list and preview;
- the Move sub-tab: the body of each window scrolls inside its frame;
- the Favourites sub-tab: the body of each window scrolls inside its frame;
- the Sort out sub-tab: the body of each window scrolls inside its frame;
- the Collection tab: the content of the left window, the groups of the wall in the middle. In the right window, the last finds never scroll: the list shows only the rows that fit (section 7.11);
- the Scans tab: in the main window, only the list of the scans scrolls. The settings window scrolls inside its frame;
- the Backups tab: each of its four windows scrolls inside its frame.

On a sheet, the item list keeps a minimum height (`--list-min-height`, 300 px, `style.css`) instead of collapsing to 0:

| Window | What happens |
|---|---|
| the statistics, the layout and this minimum do not fit | the **whole sheet scrolls** (`.detail.scroll`) and the list keeps its own scroll |
| tall enough | nothing changes: the list takes the rest of the height, the sheet does not scroll |

On a sheet in one column, the list is 300 px high. The item card is under it (sections 7.3 and 7.4).

#### Header of the application

Left → right, vertically centred, 80 px high at least. Gap 18 (8 between lines), padding 4 × 16 × 7.

- **Background**: worn metal, darker towards the bottom ([Textures](#textures)).
- **Along its bottom edge**: a strip of worn gold, 3 px high, above a 1 px black line.

Its content:

1. **Brand**: the 30 px logo, then the application name: display font, 19 px, `--gold-pale`, gap 10.
2. **Tabs** (gap 2): Characters, Items, Collection, *(item move)* Transfer, Backups, Scans.
   - Each tab is plain text. The open one is pale gold, over a gold line that carries a blue gem (section 5).
   - Collection carries the badge of its **novelties** (`novelties`, section 6), after its label and a space. The badge counts the finds of the collection of the mode shown that the user has not seen yet.
   - The badge is absent at 0. It disappears as soon as the user consults the tab. This holds also when a scan records a find while the tab is shown.
3. A spacer pushes the rest to the right.
4. **The game mode block** (`.mode`), three lines, aligned right:
   1. the mode shown, written in full ("Reign of the Warlock · Softcore"): `--gold-pale`, 12.5 px;
   2. the two selectors (kind of game, softcore or hardcore) and the `small` text button "Switch":
      - a switch shows the mode asked, even without any save;
      - if the status still shows another mode, a message names the mode asked and the mode shown instead;
   3. the **statistics** (12.5 px, muted).
5. The yellow **"game running"** badge (`warn`), while the game runs.
6. **Four buttons**, all `ghost`, 2 px apart. They stay together on the right when the header takes several lines. Each one holds a sign (17 px), with a word under it (12 px). Each one is 52 px wide, whatever its word:

   | Button and word | Action |
   |---|---|
   | ⟳ "Scan" | "Scan now". Its `title` gives this name, then the last and next scans. It is disabled while a scan asked by the user runs, like "Scan now" of the Scans tab |
   | ? "Guide" | downloads the user guide as a PDF. It is a link `a.ghost`, drawn exactly like the ghost buttons: it leads to a file rather than acting in the page |
   | ⚙ "Settings" | settings |
   | ⓘ "About" | about. Its sign can carry a dot (below) |

   While a newer version exists, the sign ⓘ carries a turquoise dot. The dot is 8 px, `#5fd6cc`, with a ring in the dark colour of the header. It stays even when the user ignored the notice.

**Locked game mode.** While the mode is locked, the line of the selectors is absent. The mode shown is larger (15 px) and follows a small gold padlock (13 px). The padlock has a tip, which is also its accessible name: "The game mode is locked. Unlock it in the settings."

**Widths at which the header changes.** In a window of about 1180 px or more, the header stays on one line. This holds in French, with the badge of the new finds and the "game running" badge.

| Window width | Header |
|---|---|
| more than 1900 px | the logo and the application name. Tabs of 15.5 px, 11 px on each side. Gap 18 |
| 1900 px and less | the application name leaves the screen and the logo stays alone. A screen reader still reads the name |
| 1439 px and less | tighter tabs: 13 px, 7 px on each side. Gap 10 |
| 1270 px and less | side padding 8. Tabs with 5 px on each side, without gap. Buttons 44 px wide, without gap, their word at 11 px |

- With its name, the header needs up to 1651 px to stay on one line. At the first zoom step, a window of 1900 px gives a page of 1652 px.
- With the tabs at their normal size, the header needs up to 1435 px to stay on one line. So the tabs keep this size in a window of 1440 px.
- In a window of 1100 px, the French header stays on one line with the badge of the new finds. With the "game running" badge, it takes two lines.

When the room is short, the header wraps (`flex-wrap`) instead of overflowing. The tabs themselves wrap if needed.

#### Banner

Full width under the header, one line (padding 8 × 18, 13 px, gap 10):

| Banner | Background | Content |
|---|---|---|
| backend unreachable | red `#3a1714` | |
| saves folder missing | yellow `#33280f` | the path in `code`, and a small "Change" button that opens the settings |
| *(new version banner)* a newer version is published ([`EF-ETAT-04`](../functional/functional-specification.md#ef-etat-04)) | turquoise `#0f3236`, text `#8fe3dc` (9.27:1) | see below |

The new version banner (`UpdateBanner`) shows:

- the new version, semi-bold in `#d4f7f3`;
- then the running version, in the text colour of the banner;
- "Download", a framed `small` button with the mark of an external link. It opens the GitHub release;
- at the right end, "Ignore this version", a framed `small` text button.

The two buttons keep the stone plate. Their border and their text are turquoise. On hover, the border turns gold. "Ignore this version" is quieter. Its border is darker (`#1d5b61`). Its text has the text colour of the banner.

The new version banner comes after the red and yellow banners.

#### Content

- Each tab already loaded is kept alive (`KeepAlive`): coming back to it finds it as it was left.
- The active tab is remembered (`localStorage`).
- A click on an owner name anywhere switches to Characters.
- **A view that loads** (a tab, or the sheet in its window) shows "Loading…" in its place. The text appears only after 200 ms. It is centred at the top, in `--muted` (`.empty`). A shorter load shows nothing. The text has no minimum time: a load just over 200 ms shows it briefly.
- **A view that could not be loaded** shows its error in the same place, in `.error-text`. The small framed button "Reload the page" is 12 px under the error. It starts with a round arrow.

#### Place of the toasts

- Fixed at the bottom right, 18 px from both edges.
- Stacked in a column (gap 8), 440 px wide at most, `z-index: 200`.
- Each toast has the look of what floats (section 3), with a full `--gold` hairline. It is padded 10 × 14.
- A toast that stays until closed has a ✕ button at its top right (section 9).
- They slide up 8 px and fade in 0.2 s.

#### Place of the dialogs

The Settings window, the About window and `DialogHost` are mounted at the end of the frame, above everything but the toasts (section 7.6).

### 7.2 Characters tab (`CharactersView`, `FolderSidebar`)

#### Columns of the Characters tab

A CSS grid, full height. Each column is a window (section 3). The windows are 8 px apart (`--window-gap`), and 8 px from the edges of the tab.

| State | Columns |
|---|---|
| list alone | menu 240 · list `minmax(0, 1fr)` · (no sheet) |
| a character sheet open | menu 240 · list **264** · sheet `minmax(0, 1fr)` |
| the same, in a window of 1300 px or less | menu 240 · list **236** · sheet `minmax(0, 1fr)` |
| Shared stash | menu 240 · stash sheet `minmax(0, 1fr)`, no list |

- The menu stays 240 px whatever the window width, so its labels keep their room.
- The Shared stash entry opens the sheet at once. A game mode has one shared stash, so there is nothing to choose.
- During the first load, or without a shared stash, the window has the title strip "Shared stash" and a text in the place of the sheet.

#### Left menu (`FolderSidebar`)

A side window, in worn metal (section 3), with the title strip "Locations". Its content is a column: padding 12 × 6, gap 8.

- It holds within the tab height. The page never grows.
- Its content scrolls inside the frame when its entries exceed the window height: many folders, or a small window.

Its content, top → bottom:

1. **The folders**, one row each, gap 2 between rows. A row is square, padded 7 × 8, gap 8. Left → right:
   1. 18 px icon: crossed swords for the active saves, a folder for an archive;
   2. label: takes the rest, ellipsis on one line;
   3. the fold chevron ▾: active saves only, turned −90° when folded;
   4. the character count (12 px, muted) at the right end. On an archive folder, hovering hides the count and shows ✎ and ✕ (`ghost small`) in its place. ✕ is disabled on a folder that lists characters or holds saves of other game modes. Its `title` then gives the reason.
2. **Sub-entries**, under the active saves, unless folded:
   - Played;
   - Mules, only when a mule pattern exists;
   - Shared stash, with 6 px below it.

   They are indented 22 px. "Folded" hides these sub-entries. The width of the menu never changes.
3. **The "New folder" button** (6 px above).
4. **A hint** (12 px, faint).

States of an entry:

| State | Look |
|---|---|
| hovered | `--panel-3` background |
| current entry | a dark veil over the metal (42 % black), gold text, a `--gold` bar on its left edge (`--selection-bar`, 2 px) |
| drop target | dashed gold border on a faint gold background, without the gold bar |

The open list of the [Favourites sub-tab](#favourites-sub-tab) carries the same gold bar. On an entry of the menu, the first pixel of the bar replaces the 1 px transparent left border. The second pixel is inside the entry. So the text does not move when an entry becomes the current one.

#### List column (`main`)

A side window, in worn metal (section 3). Its title strip names what is listed: the folder, "Played" or "Mules". Top → bottom:

1. **Toolbar**: one wrapping line (padding 12 14 8, gap 10). Its controls are aligned at the bottom, whether they have a label above them or not. Left → right:
   1. the "invisible" badge, for an archive folder;
   2. the filter field (search);
   3. the class list: gold border and text while it filters;
   4. `SizeSelect` (the item-size list), under its label "Free space". It is shown only when the folder shown holds mules and the view is not Played;
   5. the sort list, under its label "Sort". It is disabled while a size is chosen;
   6. **"Select all" / "Unselect all"**: two text buttons padded 7 × 10, with a 14 px icon before the label. The bar of the picked items has the same "Unselect all" (section 7.9). The wrap never splits the pair. With a sheet open, the pair takes a line of its own under the filters, aligned left.

   A label above a list is 12 px, `--muted`, 2 px over it. The list is as wide as its longest value, so a value is never cut. With a sheet open:
   - the name and the class take a line each;
   - "Free space" and "Sort" share the next line, side by side. In a window of 1300 px or less, their side padding goes from 10 to 4 px;
   - the two buttons go one under the other when their labels are too long.
2. **Selection bar** (characters). It slides open (`max-height` 0 → 60 px, 0.18 s) as soon as one character is ticked.
   - Margin 0 × 14, padding 8 × 12, square, warm background `--chosen-bg`, `--gold-dim` border.
   - Left → right: "N selected", then `MoveMenu` (the "Move to…" / "Archive to…" list).
3. **Cards area**, or rows area beside an open character sheet (padding 10 14 24). It is the only part that scrolls. In the active saves it has two sections, Played then Mules, 18 px apart. Each one has a section title (`.section-title`) with its count. When only one kind is shown, it has no title.
4. **Sheet column**: see below.

**Grid of cards**: `repeat(auto-fill, minmax(270px, 1fr))`, gap 10.

The card and the row of a character follow their [mockup](../design/character-card-mockup/README.md).

**Long names.** A name of the game has 15 characters at most. On a card and on a row, a name of 12 characters or more is smaller, so that it keeps one line.

| Place | Up to 11 characters | 12 or 13 | 14 or 15 |
|---|---|---|---|
| card | 15.5 px | 14 px | 13 px |
| card of a hardcore character (its banner takes room) | 15.5 px | 13 px | 12 px |
| row, in the list of 264 px and in the Restore window | 14 px | 13 px | 13 px |
| row, in the list of 236 px | 14 px | 13 px | 12 px |

- The letter spacing is 0.02em up to 13 characters, and -0.01em from 14 characters on.
- The line keeps its height, whatever the size of the name.
- A name of very wide letters may still not fit. It wraps, and the card or the row grows. It is never cut.

**Character row** (`CharacterRow`), beside an open character sheet:

- it has two lines and is 46 px high at least;
- two rows are 3 px apart;
- it is in worn metal ([Textures](#textures)), with a 1 px `--border` frame and a dark groove inside it.

Left → right:

1. **Class portrait**, 65 px wide, on the whole height.
   - A 3 px bar in the class colour runs on its left edge.
   - The portrait melts into the metal on its right.
   - In the list of 236 px, it is 56 px wide and the gaps are tighter.
   - When there is no image, the class abbreviation takes its place.
   - Its tooltip is the class.
2. **Texts**, on two lines:
   - the name: display font, 14 px, semi-bold, class colour. It is smaller when it is long (see "Long names" above);
   - "class · level" (12 px, `--muted`), then the alert marks and the free room of a mule during a room search;
3. **Checkbox**, 16 px, centred on the height. It is hidden at rest (see "Checkboxes shown on hover" in section 10).

The alert marks are small badges with a sign and a tooltip:

| Sign | Meaning | Look |
|---|---|---|
| ☠ | dead hardcore character | `dead` (section 6) |
| ⚠ | save partly read | `warn` (section 6) |
| ⧉ | the name is in several folders | `homonym` (section 6) |

The free room is the shape of the size and the number, in the `space` badge.

Nothing is cut on a row. A name that does not fit at its smaller size wraps. The marks that do not fit beside the class go under it. The row then grows, and its portrait with it.

A row has no hardcore banner, no mark of Ladder nor Mule, no item count and no date. Only the alerts have a mark.

| State of a row | Look |
|---|---|
| hovered | `--border-strong` frame |
| ticked | flat `--chosen-bg` background |
| open | `--gold` frame, doubled by a `--gold-dim` line inside it, on a flat `--panel-2` background |
| open and ticked | the frame of the open row, on the background of a ticked row |

**Character card** (`CharacterCard`):

- it is 104 px high at least, with square corners;
- it is in worn metal ([Textures](#textures)), with a `--border-strong` frame and a dark groove inside it.

Left → right:

1. **Class portrait**, 100 px wide, on the whole height.
   - A 3 px bar in the class colour runs on its left edge.
   - The portrait melts into the metal on its right.
   - The image stays 100 px high, the size of its file. In a taller card, it lies at the bottom and its top edge fades.
   - When there is no image, the class abbreviation takes its place. It is 28 px, in the colour of the name.
   - The **level** lies at the bottom left of the portrait, over a black veil of 70 %. Its word is 11 px. Its number is 20 px, bold, in white.
2. **Info column**, top → bottom:
   - the name: display font, 15.5 px, semi-bold, class colour. It is smaller when it is long (see "Long names" above). It keeps 20 px on the right for the checkbox;
   - the class (`--muted`), then the badges beside it. The badges wrap. Their order: mule, free-room count with the item shape, dead, ladder, partial, copies in several folders;
   - the number of items, then the date, each on its own line (12 px, `--faint`). They stay at the bottom of the card.
3. **Checkbox**, in the top right corner, 10 px from the edges. It is hidden at rest (see "Checkboxes shown on hover" in section 10).
4. **Hardcore banner**, on a hardcore character only: a red banner with a white skull, torn at the bottom, as in the character list of the game. 20 × 28 px, hanging from the top edge, 8 px from the right edge. The checkbox then stands to its left, 35 px from the right edge. The name keeps 44 px on its right.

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
| hover | lifted by 1 px, with a shadow and a `--gold-dim` frame |
| ticked | `--gold` frame, doubled by a `--gold-dim` line inside it, on a flat gradient (`--panel-3` to `--panel-2`) |

#### Sheet column (`aside.drawer`)

- A window, full height, without a title strip.
- The sheet scrolls inside its frame, as a whole when it does not fit.
- It slides in from 30 px on the right with a fade (0.18 s) when it opens. It does not slide again for another character, nor when the tab is shown again.
- It holds `CharacterDetail`. The stash sheet is not a drawer. It takes the place of the list.

**Closing.**

- ✕ closes the sheet. Escape closes the sheet of a character too. What is open in the sheet or above it closes first (section 10, "Keyboard").
- The sheet has no closing animation. It disappears at once, and the cards take the full width in the same render.
- A sheet that stayed for an animation would take room beside the cards. They would then be arranged twice.

### 7.3 Character sheet (`CharacterDetail`, `CharacterLayout`, `EquipmentDoll`, `ItemGrid`, `FreeSpacePanel`)

Described in [ui-design-character-sheet.md](ui-design-character-sheet.md#73-character-sheet-characterdetail-characterlayout-equipmentdoll-itemgrid-freespacepanel).

### 7.4 Shared stash sheet (`StashDetail`)

The sheet is in a window of stone, beside the left menu. It has the same layout as the character sheet, without a side window. Its padding is 16 × 18 and its gap 10. In a window of 1200 px or less, the padding at the sides is 10 px. Top → bottom:

1. **Header**: no portrait and no ✕. It holds:
   - the name: display font, 22 px, `--gold` (`.sheet-name`);
   - "N tabs · M items" (muted);
   - the gold line (`GoldLine`, section 6): "Stash:" and the amount.
2. The partial-read error line, when there is one.
3. The "modified" line (12 px, faint). Its tooltip is the name of the file.
4. **Tabs** (`.subtabs`): Overview, then Items. Runes, Gems and Materials follow when the stash has a materials tab. The count follows the name: body font, 12 px, muted.
5. `MoveSelectionBar` *(item move)*, when items are picked.
6. The tab shown (below).

#### Overview of the stash sheet

Top → bottom, gap 10:

1. **Filter**: a field of 220 px, 160 px at least. The result of the filter is beside it (12.5 px, muted).
2. **Legend** (`LayoutLegend`): Favourite, In the buffer, Duplicate, then the help sentence at the right end.
3. **Free cells** of the whole stash.
4. **Grids** (`StashGrids`): the same overview as in the Transfer tab (section 7.8), but aligned on the left. A row holds three grids. It holds two when the tab is under 524 px wide, one under 348 px. The cells go from 16 to 34 px.

- A tile that the filter leaves out is dimmed, as on the character sheet.
- The whole sheet scrolls when the grids do not fit. At 1440 × 900, the cells have their full size. The second row of grids is then partly out of view.
- The card of an item floats beside its grid. It is 300 px wide, or 268 px in a window of 1300 px or less.

#### Items tab of the stash sheet

It is the same as the Items tab of the character sheet. It holds the filter, its help sentence and the list by group, with the same line under every row. The docked card is at the right.

- Each tab of the stash has its own group. Each unknown place also has its own group, after those of the tabs.
- No group is collapsed by default. The browser remembers the collapsed groups. A search expands every group.
- The quantity `×N` follows the name.
- The list and the card scroll apart. The header stays in view. In a very low window, the whole sheet scrolls, header included.

#### Runes, Gems and Materials tabs

Top → bottom:

1. **Filter**, with "N types · M in total" beside it.
2. **Stacks**. Their list scrolls alone.

Look of the stacks:

- The gems and the materials are in subgroups. The runes have none, so they have no title.
- Each subgroup has a title and its total. The title is gold, in the display font, 13.5 px, underlined by a border.
- The tiles are on a grid, `repeat(auto-fill, minmax(170px, 1fr))`, gap 4.
- Each tile has square corners, a `--panel-2` background and a `--border` line.
- A tile holds a 28 px image, the name (ellipsis), and `×quantity` in bold gold on the right.

### 7.5 Items tab (`ItemsView`)

#### Columns of the Items tab

Two windows side by side, as high as the tab: "Search" and "Items", each with its title strip (section 3). They are 8 px apart (`--window-gap`), and 8 px from the edges of the tab. The card of the chosen item is a column inside the window "Items".

| Window width | Search | Items | Card, inside "Items" |
|---|---|---|---|
| more than 1300 px | **264** | the rest | **336** |
| **1300 px and less** | 264 | the rest | 306 |

The threshold is measured on the room of the rows and the card together. This room is 1002 px wide at the threshold. So the zoom of the page does not matter.

#### Search window

On the left. It is a side window, in worn metal (section 3). Top → bottom:

1. **Search field**, always visible: full width, 15 px, padding 9 × 12. A `ghost` ✕ stands at its right end while it holds text.
2. **Filters**: the only part that scrolls. Padding 6 × 10 × 14, gap 16. Its blocks are below.
3. **Foot**, always visible, under a `--border` line: `ExportMenu` over the whole width, then its explanation (12.5 px, `--muted`).

The blocks of the filters:

1. **Help**: the syntax of the search, 12.5 px, `--muted`. Each sign is in a small box with a `--border` line, in the font of the text. A rule never breaks between two lines. Under it, the **example buttons** (`small`, wrapping, gap 4).
2. **Saves**: a view selector (`ViewSelector`, section 5) of three buttons that share the width: All, Active, Archived.
3. **Quality**: chips (square, wrapping, gap 5) coloured by quality, each with its count.
4. **Type**: chips. For the charms, a second row of chips gives the sizes, with a 26 px icon each. It is indented 8 px behind a 2 px left border.
5. **Options**:
   - the "Ethereal only" checkbox;
   - the "In the buffer only" checkbox;
   - the "Min. sockets" and "Owner" lists, side by side, each under its label (12 px). The first one is 84 px wide, the second takes the rest.

| Chip | Look |
|---|---|
| with items | `--panel-2` background, `--border` line, its count in `--faint` |
| chosen | a gold outline, 2 px in all, without a fill |
| without item | `--faint`, the count 0, disabled (45 % opacity) |

A chip without item keeps its place. It stays clickable when it is chosen.

Block titles: display font, 11 px, upper case, faint.

#### Items window

Top → bottom:

1. **Toolbar** (padding 8 × 16 × 6, gap 10): the count "12 items · 7 rows" and "searching…" on the left, "Sort by" with its list on the right.
2. **Active filters** (13 px, `--muted`, a `--border` line under them):
   - "Filters:", then one chip per filter: its name in `--muted`, its value in `--text`, a small `ghost` ✕;
   - then the small "Reset filters" button;
   - or "No filter." alone;
   - at the right end, the help line "Click a row to see the item. ↑ ↓ to navigate." (12.5 px). It goes under the filters when the width is too short.
3. **Rows**: the rest of the height. They scroll. The card stands at their right. After a new search that failed, a centred block (`.empty`) takes the place of the rows. It holds the error in `.error-text`. The small framed button "Retry" is 12 px under the error. It starts with a round arrow.
4. **Foot** (13 px, `--muted`, 42 px high at least, a `--border` line above it): "7 of 7 rows shown", then the small "Show more" button while rows remain. The next rows load by themselves near the end of the list. The foot stays in place. Its numbers follow each load. The foot has the same height with and without the button. After a new search that failed, the foot stays, but it is empty.

**Row.** A grid `36px · minmax(190px, 1.15fr) · minmax(0, 1.35fr) · minmax(150px, 0.9fr)`, gap 12, 46 px high at least, a `--border` line under it. Its cells:

1. a 32 px type icon;
2. the name (`.item-name`: body font, weight 600, quality colour), with the `×N` quantity, `BufferMark` and `FavouriteMark`. Under it (12 px, faint), "base · quality";
3. `ItemBadges`, with their words when the column is wide enough (section 7.9);
4. the owner (`OwnerLink`, archive-folder badge). Under it (12 px, faint), the location.

The buttons follow in a last column of 68 px: the buffer button, then the star, 32 px each.

- The column is always there, even empty. It is the same on every row and on a group banner. So the owners start at the same place on every row.
- The buttons are at the right of the column. A missing buffer button leaves its hole on the left.
- A `div.result` wraps the row and this column. It carries the line under the row and the background: hover `--panel-2`, the darker background of a copy, the selection. So the highlight covers the whole width, buttons included.
- The line is 1 px. The rows of the character sheet and of the stash sheet have the same one (`.item-line` of `style.css`).
- Selected row: the gold highlight and the 2 px gold bar on its left (section 4).

**In a window of 1300 px or less**:

| Card | Row |
|---|---|
| closed | the columns are narrower: `36px · minmax(170px, 1.15fr) · minmax(0, 1.1fr) · minmax(140px, 0.9fr)` |
| open | three columns stay: `36px · minmax(0, 1.3fr) · minmax(0, 1fr)` |

In such a window, an open card hides the status icons of the rows. The lines that differ between copies go under the name and the owner.

**Group banner.** Several copies of one unique, set item, runeword… share a banner. It has the same grid:

- a 14 px chevron before the name, drawn in SVG (`.chevron`). It is a `--faint` "v" with a 2.5 px stroke and a 2 px right margin, turned −90° while closed. *(TASK-26)* It is a drawing, not the character "▾": the character sits small on the baseline and reads as a comma once turned;
- `BufferMark` and `FavouriteMark`, with `×N`;
- the column of the status icons is empty;
- the owner column shows a gold "×N copies" badge, and under it the owners on one line (ellipsis, "+N" for the rest);
- no button. The whole line opens and closes the group.

An open banner has a `--panel-2` background. Its copies follow, indented (left padding 30), on a darker background.

**Lines that differ.** A copy of an open group shows the lines that are not the same on every copy. They stand under its status icons. They are 12.5 px, in the blue of the magic properties, separated by a faint "·".

#### Card column of the Items tab

At the right of the rows, inside the window "Items". Without a chosen item, there is no column and the rows take the whole width.

It holds the card of the selected item: an `ItemCardColumn` docked in its page, with its square frames (section 7.9). It cannot be moved. Top → bottom:

1. the description block. Its band gives the owner link and the class, the location, the size and the archive badge. A `ghost` ✕ in its corner closes the card. `ItemTooltip` follows;
2. the favourite lists of the item (`ItemFavouriteLists`), when a list holds it;
3. the [tabs](#tabs-of-the-item-card) "Copies", "Rolls" and "Set", when the item has at least two of them;
4. the content of the open tab.

The column never leaves the window. When the blocks are too high, they shrink in this order:

1. the content of the open tab, down to its header and two lines of text (94 px). Its list scrolls;
2. the description, down to 160 px. It scrolls;
3. then the whole column scrolls.

The favourite lists keep their height.

### 7.6 Dialogs (`SettingsDialog`, `AboutDialog`, `DialogHost`, `ItemMoveDialog`)

#### Common frame of the dialogs

Every dialog opens in the shared window `PopWindow`. No other component draws a veil, a frame or a dialog role: a test checks it. Section 9 gives its keyboard and screen reader behaviour.

| Part | Look |
|---|---|
| veil | fixed over the whole window, `--veil` (60 % black) |
| window | the gold double frame of the windows of a page (section 3), square, with a deep shadow. Its background is the plain `--panel`, without texture. Centred |
| width | its own width in px, or the window width minus 32 px when that is less |
| height | the window height minus 32 px at most |
| title strip | the centred title, as on a window of a page: the ornament band, closed by the gold strip. A question has none |
| head | optional, above the content: the tab bar of the Settings window |
| content | one column, gap 12, padding 16 × 18. It scrolls alone, inside the frame |
| foot | under a 1 px `--border` line, padding 10 × 18 × 12. It stays visible while the content scrolls |

The Settings window has a `ghost` ✕ at the right end of its title strip. No other dialog has a ✕ in its title strip.

The foot holds, top → bottom:

1. a message line, when there is one: a progress text or a refusal;
2. the buttons, **aligned right** (gap 10): Cancel (text button) first, the main button (`primary`, or `danger`) last.

Escape or a press on the veil closes the window.

| Dialog | `z-index` | Width | Position |
|---|---|---|---|
| Settings (`SettingsDialog`) | 90 | 1000 px, the same on its three tabs | centred, at the full height of the page (below) |
| Import of the data (`DataImportDialog`, opened from the Data tab of the Settings) | 90, inside the Settings window, above it | 640 px | centred |
| About (`AboutDialog`) | 90 | 540 px | centred |
| Confirmation, alert, prompt (`DialogHost`) | 100 | 500 px | centred |
| *(item move)* "Move to…" (`ItemMoveDialog`) | 90 | 560 px | centred |
| Restore of a backup of the collection (`CollectionRestoreDialog`, section 7.13) | 90 | 520 px | centred |
| Sheet of a backup character (`BackupSheet`, section 7.7) | 90 | 900 px, and 730 px high | centred |

Size of the Settings window:

- It fills the height of the page, less 36 px above and 36 px below.
- It keeps the same place and the same size on its three tabs.
- When the content of the General tab or of the Data tab is taller, the tab scrolls inside the frame.
- In the Log tab, only the table of the events scrolls. The tab keeps a height of 240 px at least. When the window is too low for this height, the tab scrolls too.
- The foot stays at the bottom of the window, even under a short content.

#### Settings

Top → bottom:

1. the title, with the ✕ at its right end. The ✕ does the same as "Close" or "Cancel";
2. the three tabs: General, Log and Data. They are a sub-tab bar (`.subtabs`, section 5), in the head of the window;
3. the content of the tab;
4. the foot, the same on the three tabs.

The window keeps the same width on every tab, so that it does not move when the tab changes. The width is the one the table of the Log tab needs.

**Foot.** It names the changes not saved. So the user never loses a change without knowing it.

| State | Left | Buttons |
|---|---|---|
| no change | "No change to save", `--muted` | "Close" |
| changes | a gold dot, "2 changes not saved:", then the names of the settings | "Cancel", then "Save" (`primary`) |

- "2 changes not saved:" is in `--gold-pale`. The names of the settings are semi-bold, in the colour of the text.
- The application can read the settings again while the window is open. One more line then shows above, in the colour of the text. It says that only the fields not changed were replaced. The buttons stay the same.
- A changed setting has a small framed "changed" beside its label, in `--gold-pale` on a `--gold-deep` line.
- The General tab has a gold dot after its name while there is a change. The dot shows from the other tabs too.
- Closing with changes asks first. The confirm button is "Close without saving" (`primary`).

**General tab.** It has two columns, gap 32. Each column stacks titled groups. A group title is in small gold capitals, 13 px, over a `--border` line. Every setting is in view in a page of 1440 × 900.

| Column | Group | Content |
|---|---|---|
| left | Saves | the saves folder, with the Windows path in `code` |
| left | Languages | the two lists side by side, their hint under them |
| left | Characters and items | the mule pattern, the miscellaneous items checkbox |
| right | Game mode | the checkbox of its lock |
| right | Collection | the dated collections checkbox |
| right | Log | the log level |

A boxed note closes the right column. It says that the scan settings are in the Scans tab and the backup settings in the Backups tab. Both names are links. They are inside a sentence, so they are underlined at rest, in `--gold-deep`.

- The label is above its field. The hint is under the field, in `--muted` (`.field-hint`). It is readable at rest.
- The field of an invalid mule pattern is red-bordered. The error takes the place of the hint.
- A text field takes the whole column, because a Windows path is long.
- The saves folder can be set when the application starts. Its field is then disabled:
  - Its text is in `--muted`, on a `--panel-3` background. The cursor is "not allowed".
  - It is not dimmed to 45 %, unlike the disabled fields of the backup settings. The user still reads the path. The contrast ratio of the path is 7.39.
  - Its hint takes the place of the example of a Windows path. This example only helps to type a path.
- The list of the log level takes 220 px at least, aligned left.

When the user unticks "Dated collections", Save first asks a confirmation. Its confirm button is "Turn off" (`primary`). The confirmation says what is kept, and what never counts while the setting is off.

**Log tab.** It has two sub-tabs, Application and Overlay. Application is open first. They are a sub-tab bar (`.subtabs`, section 5), at the top of the tab. The bar stays in view while the table of the events scrolls. In a very low window, the whole tab scrolls, and the bar scrolls with it. Each sub-tab shows one log.

A sub-tab, top → bottom:

1. the line of the filters:
   - the filter by lowest level, the filter by category, then the text button "Refresh";
   - at the right end, "Open the logs folder";
2. the summary line, in `--muted`, 13 px:
   - the number of events shown;
   - the numbers of errors and warnings, in bold. They are not buttons;
   - the level written at present, with a link to the General tab;
3. the table of the events, in a zone boxed by a `--border` line. The zone takes the height left. Only the zone scrolls. In a very low window, the tab scrolls too. The header of the table is sticky;
4. after the oldest event, "Show more events", centred. It shows while the log may hold others. It disappears at 1000 events, the limit.

The Overlay sub-tab has the same look. It leaves out what would be false or useless there:

- It has no filter by category, and no column of the category in the table. Every event of the overlay has the same category.
- It has no level written at present, and no mark on the entries of the filter. The setting of the log level does not concern the overlay.

The filter by level of the Log tab is a minimum, and says so:

- It opens on the level written at present. While this level is not known yet, it opens on Debug. On the Overlay sub-tab, it opens on Information.
- Each entry names what it shows ("Warning and more serious", "Error only"). An entry never names a single level: it would read as an exact filter.
- An entry below the level written is marked "(not written at present)". It stays selectable. Nothing new is written at that level, but the file may hold older lines.

| Element of the table | Look | Why |
|---|---|---|
| day | one row on `--panel-2`, in `--muted`, above its events | the date does not repeat on every row |
| time | the row of an event gives the time, without the date | the row of the day gives the date |
| row of an Error | a 3 px red edge on the left (`--game-red`), a light red tint, the level and the message in error text (`.error-text`). The level is semi-bold | the user finds a failure at a glance while scrolling |
| row of a Warning | a 3 px yellow edge on the left, the level in `--warn` | a warning (warnings stay yellow) |
| levels Information and Debug | the colour of the text | nothing to notice |
| continuation lines | folded. A `small` text button "Details (n)" unfolds them under the event, in a muted `pre` under its message | the error text of git is long and rarely needed |
| order | the most recent event on top | like the histories of the Scans and Backups tabs |

**Data tab.** It has three boxed blocks (`--border` line, padding 14 × 16, gap 14). Export and Import are side by side. "Where the files are" is under them.

1. **Export**:
   - two lists side by side. The first one gives what the export holds, each line with a green ✓ (`--ok`). The second one gives what it does not hold, in `--muted` with a ✕;
   - "Export the data…", the main button of the tab (`primary`). The browser downloads the zip. The backend gives its name. The hint beside the button says "One zip file, downloaded by the browser.";
2. **Import**:
   - how the import works;
   - the rule of the import, framed (below);
   - "Import data…", a text button. It opens the file picker, zip only;
   - "Reading the file…", `--muted`, beside the button, while the application reads the file chosen. "Export the data…" and "Import data…" are disabled meanwhile;
   - the message of a refused file, `.error-text`. No window opens;
3. **Where the files are**: what the data folder holds, and "Open the logs folder".

**Rule of the import** (`ImportRule`). It says what the import replaces and what it keeps. Its frame is light red, with a 3 px red edge on the left (`--game-red`) and a light red tint. "without a copy of what they replace" is semi-bold. The rule is the same in the Data tab and at the top of the import window.

The import of the data never starts from the tab. The file chosen first opens the window "Import data".

**Window "Import data"** (`DataImportDialog`). It shares the common frame of the dialogs. It has two parts:

- the content, items 1 to 6 below. It scrolls on a short screen;
- the foot, items 7 to 9. It stays at the bottom, under a `--border` line. The buttons are always in view.

The window always opens at its top: the title, the file, the rule and the question are in view. Top → bottom:

1. the title;
2. the name of the file, then the date of the export and the version of the application that made it, `--muted`, 13.5 px;
3. the rule of the import, framed (above);
4. the choice between the dated collections, whatever the setting (see below). It shows in two cases:
   - the file brings a dated collection for a game mode, and the user must choose between it and the one in progress there. This is the case "your choice above" of the table below. The list "Dated collections" shows this case only while the setting is on;
   - the application asks for the choice at the import;
5. "Settings": one row, like those of the other lists. It has one of two texts:
   - "replace the current settings", with "the paths of another computer are imported as they are" under the element;
   - "not in the file: the current settings are kept";
6. "Collections", "Favourite lists", "Histories". Each one shows only when the file holds one. Each one is a `--muted` heading over a boxed list: a square `--border` line, rows separated by a `--border` line, padding 5 × 12.

   Every row has the same parts:

   - the element, on the left;
   - what becomes of it, on the right. This text is in the warning yellow `--warn` when the import replaces something, otherwise in `--muted`;
   - the details, under the element, in `--muted`, 13 px.

   | List | Element | On the right | Details |
   |---|---|---|---|
   | Collections | the game mode | "replaces the current one", or nothing (below) | the imported collection, then the current one of that mode |
   | Favourite lists | the game mode, the name | "replaces the existing list" or "new" | |
   | Histories | the history | "replaces the current history" or "new" | |
   | Dated collections | the game mode | what becomes of its dated collection (below) | the start of the dated collection of the file, then the one in progress when the user must choose |
   | Trophies | the game mode, the number of trophies in the file ("3 trophies in the file") | the number of new ones ("2 new"), or "already there" when none is new | |

   In a row of "Collections":

   - "replaces the current one" shows in two cases:
     - the current collection has another start date or another number of finds;
     - the current collection cannot be read;
   - the imported collection gives its start and its finds;
   - the current one gives its start and its finds, "not started" or "cannot be read".

   "Dated collections" comes after "Collections", only while the setting "Dated collections" is on. Its rows have the parts of every row:

   - the game mode, on the left;
   - what becomes of the dated collection, on the right;
   - the details, stacked under the game mode.

   When the file brings only trophies for a mode, the row shows the game mode alone. A warning line follows when a trophy of the file ends the dated collection in progress.

   What becomes of a dated collection:

   | Case | Text on the right |
   |---|---|
   | a trophy has its start date | "not put back: a trophy has its start date" |
   | another one in progress | "your choice above" |
   | the one in progress has the same start date | "replaces the one in progress, which has the same start date" |
   | otherwise | "put back" |

   With "your choice above", the details of the row describe the one in progress: "another one is in progress, started on …" or "another one is in progress and cannot be read".

   "Trophies" comes after "Dated collections", only while the setting "Dated collections" is on. It has one row per game mode that has trophies in the file. A mode with no trophy in the file has no row. A mode can have a row here without a row in "Dated collections". A count of 1 takes the singular: "1 trophy in the file", "1 new".

7. while the import runs, "Importing the data…", `--muted`, `role="status"`;
8. the message of a refused import, `.error-text`. It wraps anywhere, so a long path stays in the window. The window stays open;
9. the line of the buttons:
   - on the left, a gold dot and "Choose which dated collections you keep.", while "Import" waits for this choice;
   - on the right, Cancel (text button), then "Import" (`danger`). Cancel has the focus at opening. This focus does not scroll the content.

- **Warning of a collection that loses finds**: the imported collection holds fewer finds than the current one. Its row then gets one more line that gives both numbers. The line is in the warning yellow `--warn`, with a 3 px yellow left border, like the carry-limit warnings.
- **Warning of a dated collection that ends**: a trophy of the file has the start date of the dated collection in progress. The row gets one more line, in the same warning look. This line says that the dated collection in progress ends and is set aside.
- **Choice between the dated collections**: a boxed block (a square `--gold` line, `--chosen-bg` background, padding 10 × 12, gap 6), right under the rule. It holds the question, then two radio buttons, one per line:
  - "Keep those in progress";
  - "Take those of the zip. Those in progress are set aside."

  One answer covers the whole file. No answer is picked at opening. "Import" stays disabled until the user picks one. The foot says why. When the block shows at opening, Cancel keeps the focus it takes at opening. The block also appears when the application asks for the choice at the import. Its first radio button then takes the focus. No error is shown then: the block is the question. When the application refuses again after an answer, its message is shown as for any refusal.
- **"Import" is `danger`**: nothing is set aside, unlike the restore of a character or of a collection. What is replaced is lost.
- **Escape** closes the import window only, never the Settings window under it.
- **Success**:
  - a toast gives the settings replaced or kept, and the number of collections, favourite lists and histories written;
  - it then says, per game mode, what became of the dated collections: "Game mode {mode}. {sentences}". It says nothing of them while the setting is off, unless the user picked an answer;
  - under the same condition, a game mode that got trophies adds "Trophies added: {count}." to its sentences. A mode that got only trophies gets its own "Game mode {mode}." after the others;
  - the toast stays until the user closes it (section 9);
  - the window closes;
  - the interface follows the settings imported, its language included, without reloading the page.

#### About

Top → bottom:

1. the title;
2. a header, on the left:
   - the application icon: the logo of the header, `/favicon.svg`, 64 px;
   - on its right, the name of the application in the display font (21 px, `--gold-pale`);
   - under the name, "Version x.y.z" (17 px, semi-bold);
3. the state of the version, in a framed line. It is absent while the check is running. It holds a round mark (18 px) and a text. Two states have a second line (12.5 px). The look depends on the state:

   | State | Look | Second line |
   |---|---|---|
   | the latest version | `--panel-2`, a `--border` frame, a tick in `--ok` | none |
   | a newer version | the turquoise of the banner, a 3 px bar on the left, an arrow down, "Download" on the right | `#8fe3dc`, the text colour of the banner |
   | not checked | `--panel-2`, a `--border` frame, a dash and a text in `--muted` | `--muted` |

   - "Download" is a `primary` button. It is the main action of the window.
   - The state "not checked" stays muted, because nothing is wrong.

4. two groups of links, "Help" then "Sources and licenses":
   - the title of a group is a `.section-title`;
   - one link per line, `--gold-pale` and underlined. Its hint is at the right end (muted, 12.5 px);
   - a `--border` line separates two links;
   - a link that opens another site ends with a 12 px arrow in its colour (`aria-hidden`);
5. a single "Close" text button, in the foot. It has the focus on opening. The window has no field, so Escape closes it at once.

The whole window shows without a scroll at 1440 × 900 and at 1100 × 800. In a lower window, the content scrolls inside the frame.

#### Confirmation, alert, prompt

`DialogHost`: the window of a question. It opens with a fade of 0.15 s, above the other windows. It has no title strip: the question is the first line of the window. So it carries no texture. Top → bottom:

1. the question: 17 px, semi-bold, `--gold-pale`, in the body font;
2. the message (muted, line height 1.5);
3. the text field of a prompt;
4. in the foot: Cancel (not for an alert), then OK (`primary`, or `danger` for a dangerous action).

The content is 20 px from the top of the frame and 24 px from its sides.

#### "Move to…"

*(item move)* `ItemMoveDialog`. It sits under `DialogHost` (`z-index: 90`), so that the alert of a running game shows above it. Its height is the window height minus 32 px at most. Its content scrolls inside the frame. Top → bottom:

1. **Title**, in the title strip.
2. **The items of the series**, as tiles, always shown:
   - a grid of columns **220 px** wide at least (`--tile-width`), stretched to the width, gap 6 (`--tile-gap`). Each tile is as high as its content, aligned to the top;
   - a tile is a clickable `label` with a pointer cursor. It has the look of a tile of the [buffer](#buffer-panel): same frame, same stone, same hover, corners of 12 px, padding 5 × 8, gap 8;
   - a tile is 72 px high at least (`--tile-height`);
   - a tile holds the checkbox (gold `accent-color`), then the content of a buffer tile (`ItemTile`): image, name in semi-bold in its quality colour, owner, then container. Owner and container are muted, 12 px;
   - the image has the area of the buffer: 40 × 56 px, without a frame. So the image of a tall item stays inside its tile;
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
   - yellow text (`--warn`, a warning, not the error red), a 3 px yellow bar on the left, padding-left 10, gap 4;
   - first line: the items that will be moved, "To be moved (1 of 3): Ring". Excluded items are not counted;
   - second line: the announcement of those that will not, "Not moved (left in place, still selected): the greyed tiles, reason underneath.";
   - the reasons are not repeated: they are under the tiles.
7. **The error that stopped a move.**
8. **Cancel / Move** (`primary`), in the foot. "Move" is available as soon as one included item can be moved.

### 7.7 Backups and Scans tabs (`BackupView`, `BackupState`, `BackupRestore`, `BackupHistory`, `BackupSettings`, `BackupSheet`, `ScansView`, `HistoryPager`)

#### Page of the Backups tab

The tab is one screen without sub-tabs. It shows four windows together, each with its title strip:

| Window | Title (en / fr) | Place |
|---|---|---|
| state | "Backup of the saves" / « Backup des sauvegardes » | top left |
| restore | "Restore" / « Restauration » | top, right of the state |
| history | "History" / « Historique » | under the state and the restore |
| settings | "Settings" / « Paramétrage » | a column on the right, at the full height of the tab |

- The page fills the tab. The same gap (`--window-gap`) surrounds the windows and separates them.
- The settings column is 488 px wide. The state window is 372 px wide. The restore window takes the rest of the row.
- **Narrow page.** In a page of 1300 px or less, the settings column is 380 px wide and the state window 256 px. This width is that of the page, not of the browser window.
- **Heights.** The first row is as high as its content. It takes half of the height at most. The history takes the rest. While a backup is open, the first row takes the height that its characters need. The history then keeps at least its title, three rows and its pager.
- Each window scrolls inside its frame. The page never scrolls.

#### State window of the Backups tab

A column (padding 12 × 14, gap 10), top → bottom:

1. **The facts**, one per line, 14 px. The label is in `--muted`. The value follows in semi-bold.

   | Fact | Value |
   |---|---|
   | "Last backup:" | its date, then the badge of its trigger (section 6). "No backup yet." without one |
   | "Next daily backup:" | its date. Shown only when one is planned |
   | "Next backup during the game:" | its date. Shown only when one is planned |

   In a narrow page, each value goes under its label.
2. "Automatic backup disabled", a hint line, while the automatic backups are off.
3. **Back up now**: a plain framed text button. It is not `primary`: the main button of the tab is "Save".
4. **The reason of a disabled button.** While **Back up now** is disabled, a hint line under it gives one of these reasons:
   - the state is being read;
   - a backup is in progress;
   - no backup folder is set.
5. **The result of the last backup**, 13.5 px, under the button. It stays until the next backup.

   | Last backup | Line |
   |---|---|
   | it copied files and did not fail | in the success green `--ok`: the number of files copied and the backup folder. The folder is a 12 px `code` on the same line |
   | it failed, as a whole or for some files | its first cause, in `.error-text` |
   | it copied nothing | "No change (N files up to date)", in the colour of the text |
   | git failed | one more `.error-text` line with the git message |

   No toast tells the result of a backup.
6. **"Open the backup folder"**, a `small` text button at the bottom of the window. It looks like "Open the logs folder" of the Log tab of the Settings window.
   - The button is disabled when no folder is set, or when the folder is missing on the disk. Its `title` then says why.
   - A refused opening shows one 13 px `.error-text` line under the button.

#### Restore window of the Backups tab

*(restore from a backup)* The content of the window scrolls inside its frame (padding 14 16 18, 12 × 10 in a narrow page).

**Game mode.** The list holds the backups of one game mode. The first line names this mode: the game, then softcore or hardcore. It is 13 px, in `--gold-pale`. A thin `--border-strong` line separates the two names.

**Help line.** Under it, a hint line says what a click does: "Click a backup to see its characters and restore one." It is not shown when the list is empty.

**Dated backups.** One list in the window, without a box of its own: one `--border` separator between two backups.

- Each dated backup is a row (gap 8):
  1. a button without its own frame. It takes the rest of the row. It holds the date in full (14.5 px, 600), the number of characters (13 px, muted) and the mark "›" in `--gold`. The mark says that the row opens;
  2. a folder, an icon-only `ghost` button. It opens the folder of the backup ([`EF-RST-03`](../functional/functional-specification.md#ef-rst-03));
  3. a bin, an icon-only `ghost` button. It deletes the backup ([`EF-RST-04`](../functional/functional-specification.md#ef-rst-04)).
- The folder and the bin each have a `title` and an `aria-label` that name the date of the backup.
- The deletion asks a confirmation. Its OK button is `danger`, like the one for the deletion of a folder. The confirmation names the day. It says that the backup goes to the Windows Recycle Bin.
- The folder and the bin are drawn icons of 18 px, in a button of 30 × 28 px. They have the colour of the text, `--text`, so they read as well as the text of the row. A hovered icon is in `--gold-pale`.
- Hover of the row: `--panel-3` background, and the date in `--gold-pale`.
- A long date is cut with an ellipsis. The mark and the two icons keep their place at every width.
- The empty state is the `.empty` text.
- An error of the list shows its `.error-text`, then the muted hint.
- One `.error-text` line above the list serves two refusals: the opening of a folder and the deletion of a backup.

**Characters of a backup.** A click on a dated backup lists its characters inside the same window, in place of the backups.

- Under the game mode, one line (gap 12): the back button "All backups", then "Backup of {date}" (14.5 px, `--gold-pale`).
- Then a hint line: "Click a character to see its sheet as it was that day, and restore it."
- Then one section per folder: the active characters, then each archive folder. The section titles are `.section-title`, with their count and a bottom rule. Sections are 12 px apart.
- Each character is a [row of the Characters tab](#columns-of-the-characters-tab) (`CharacterRow`), 3 px under the previous one. The mark "›" follows the row, in `--gold`, outside its frame.
- The rows are read-only: no checkbox, no drag.
- Hover of a row or of its mark: the frame of the row turns to `--border-strong`. A row that has the keyboard focus has a 2 px `--gold` outline inside its edges. Enter and Space open it like a click.
- The window grows with the characters. The history shrinks, down to its three rows.

#### Sheet of a backup character

A click on a character opens its sheet in a window over the tab (`PopWindow`, section 7.6). The window is 900 px wide and 730 px high, the size of the sheet. It shrinks when the page is too small. It does not fill the screen. The tab stays visible around it, under the veil.

- The window has no title strip and no foot. The sheet fills it and scrolls inside it, as in the drawer of the Characters tab.
- The header of the sheet holds, after the status badges of the character:
  1. the day of the backup, "Backup of {date}", in a folder badge;
  2. the mark "Read only" / « Lecture seule », a badge in `--gold-pale` on a `--gold-deep` border, like "Archived in…".
- **Restore** (`primary`) is the main action of the window. It sits right of the title block, before the hardcore banner and ✕. It is not `danger`: the restore removes nothing.
- ✕, Escape and a press on the veil close the window. Escape first closes what is open in the sheet (section 10, "Keyboard"). The focus returns to the row of the character.

**Result of a restore.** The result shows in a band across the header of the sheet, under everything else. The band is square: padding 8 × 12, `--panel-2` background, 14 px.

| Result | Band |
|---|---|
| success | `--ok-border` border, two lines 4 px apart, in the success green `--ok`, 600 |
| refusal | `--red` border, the message in `.error-text` |

The two lines of a success:

1. "{name} restored to {folder}.";
2. where the replaced character was set aside, or that none was replaced:
   - the line names the set-aside folder by its full path;
   - the path is in a `code` that wraps anywhere and can be selected;
   - the user must keep the path, so it stays on screen rather than in a toast.

#### Settings window of the Backups tab

The body of the window scrolls (padding 10 × 16, 10 × 12 in a narrow page). The foot stays visible under it.

**Introduction.** The first line, "How the backups work", is a link button in `--muted`, 13 px. A chevron ▾ stands before it. The chevron points to the right while the introduction is folded. A click unfolds the introduction under the line (13 px, muted). The introduction is folded at first. The choice is remembered.

**Form.** A column (gap 7), top → bottom:

1. The main checkbox "Back up the saves automatically" (600, 15 px).
2. The backup folder: label, full-width field, hint with an example.
3. The number of dated backups kept per game mode ([`EF-COP-04`](../functional/functional-specification.md#ef-cop-04)): label, number field (64 px), then its hint under it, always visible.
   - The hint has three sentences:
     - the count is per game mode, in `--muted`;
     - the older dated backups are permanently deleted after each backup, in the colour of the text, semi-bold;
     - 0 keeps them all, in `--muted`.
   - The field is outside the two blocks and never disabled: **Back up now** also deletes the older dated backups.
4. The **"When"** block. It holds:
   - the "at start-up" checkbox;
   - a line "While the game is running: at launch, every [number, 64 px] minutes and when it closes", with its hint;
   - a line "Every day at" (checkbox), then [hour] : [minute] (two lists), with its hint.
5. The **Git** block. It holds:
   - the checkbox;
   - the repository line (12.5 px). It breaks anywhere. It is green `--ok` for a usable repository, `.error-text` for an error, semi-bold otherwise;
   - the commit message: a field taking the line, then a small "default" button on the same line, then the hint;
   - the SSH key: field and hint;
   - the general hint.

Shapes of the form:

- **A field** is a label (12.5 px, `--muted`) above its input, then its hint (12.5 px, `--muted`) under it.
- **A block** has no frame. Its title is in `--gold`, 13 px, on a 1 px `--border` line as wide as the block.
- **A disabled block.** Both blocks are disabled while the automatic backup is off. Each then starts with a reason line: "Automatic backups are off." Only the fields and lists are dimmed (45 % opacity). The labels, the hints and the reason line keep their colour, so they stay readable.
- The fields of the commit message and of the SSH key are dimmed the same way while Git is off.
- A long path wraps anywhere. It never widens the window.

**Foot.** One line under a `--border` line (padding 8 × 14, 13 px):

- on the left, the mark "Changes not saved" in `--gold-pale`, after a `--gold` dot ●. It shows while a setting is changed and not saved. It wraps in a narrow window;
- on the right, **Save** (`primary`): the main button of the tab. It is disabled while nothing is changed.

**Confirmation of a lower number.** When the number of dated backups kept goes down, "Save" first asks a confirmation (`DialogHost`, section 9). A change from 0 to any number counts too, because 0 keeps them all. The OK button of the confirmation is "Save", `danger`: the next backup deletes the older dated backups for good.

#### History window of the Backups tab

The runs are in one list, with one `--border` separator between two runs. The pager is the foot of the window.

- A run that copied nothing and did not fail has its date and its folders in `--muted`.
- A run with an error has a faint red background (7 % of `--game-red`) and a 2 px `--game-red` bar on its left.
- A hovered run that expands has a `--panel-2` background.

**Run row**: 13 px, padding 7 × 12, gap 12, on a grid **150 · 120 · minmax(120px, 1fr) · minmax(200px, 2fr) · 60**:

1. the date, with ▸ / ▾ when the run expands;
2. the trigger badge;
3. the dated folders (ellipsis, "new folder" badge);
4. the result;
5. the duration, right-aligned.

**Causes of a failure.** Every cause is written under the row, not only the first one. Each cause has its own line, which starts at the third column. It is 13 px, in the game red `--game-red`. A long cause wraps anywhere.

**Expanded run**: its detail is indented 36 px. It holds the folders filled, the copied files in columns (`columns: 3 220px`) and the git message. It does not repeat the causes of a failure. A run with nothing to detail does not expand.

**Narrow page.** In a page of 1300 px or less, a row takes two lines (grid **162 · minmax(0, 1fr) · 60**):

1. date, trigger badge and duration;
2. the dated folders, which wrap, then the result.

Each cause then takes the full width of the row.

#### Page of the Scans tab

The tab is one screen. It shows two windows side by side. Each one has the full height of the tab and its own title strip:

| Window | Title (en / fr) | Place |
|---|---|---|
| main | "Scans of the saves" / « Scans des sauvegardes » | on the left: the state, then the history |
| settings | "Settings" / « Paramétrage » | a column on the right |

- The same gap (`--window-gap`) surrounds the windows and separates them.
- The settings column is 300 px wide. The main window takes the rest.
- **Narrow page.** In a page of 1300 px or less, the settings column is 264 px wide.
- In the main window, only the list of the scans scrolls. The state, the title of the history, the box of its filter, the hint on the counts, the headers and the pager stay visible. The page never scrolls.

#### State of the scans

A block at the top of the main window: `--panel-2` background, 1 px `--border` border, padding 12 × 16, gap 24.

On the left, three lines, 6 px apart:

1. the last scan: its date (18 px, 600, `--gold-pale`), then the badge of its trigger (section 6);
2. its result (14.5 px): the unreadable files in `.error-text`, if any, then the content read;
3. the next scan (13 px, `--muted`).

On the right, **Scan now** (`primary`), then its hint, centred under it.

- **Unreadable files.** When the last scan left some, the block has a `--game-red` border, and a 2 px bar of the same colour on its left.
- **Introduction.** Under the block, a 13 px muted text says what a scan does. It is always visible.
- **Narrow page.** The padding is 10 × 14 and the gap 16. The last scan is 16 px high, its result 14 px.

#### History of the Scans tab

Top → bottom:

1. the section title "Scan history" (`.section-title`);
2. the box "Hide the unchanged scans";
3. a hint: what the counts cover;
4. the headers of the columns (12 px, muted);
5. the list;
6. the pager.

**Box of the filter.** It is a 15 px checkbox (gold `accent-color`), then its label, 8 px apart. Its hint follows on the same line, 14 px further. The hint goes under the box when the window is too narrow. The box stays in place when the list is empty. It is the only way back to the hidden scans.

**Day.** A line names the day, above the scans of that day. It is 12.5 px, `--muted`, on a `--panel` background.

**Row of a scan**: 13 px, padding 7 × 12, gap 12, on a grid **116 · 110 · minmax(250px, 1.2fr) · minmax(210px, 1fr) · 60**:

1. the time with its seconds, with ▸ / ▾;
2. the trigger badge;
3. the result: the saves changed and removed in semi-bold, or "unchanged" (faint), then the unreadable files in `.error-text`;
4. the content read, muted;
5. the duration, faint, right-aligned.

- One `--border` separator stands between two rows. A hovered row has a `--panel-2` background.
- A scan without change has its time in `--muted`.
- A scan with unreadable files has the look of a failed run: a faint red background and a 2 px `--game-red` bar on its left.
- No result is green: a scan that found no change is as normal as one that found some.

**Narrow page.** In a page of 1300 px or less, a row takes two lines (grid **116 · 110 · minmax(0, 1fr) · 60**, 3 px between them):

1. time, trigger badge, result and duration;
2. the content read, under the result. Its header is hidden.

#### Detail of a scan

The detail opens under its row. It starts under the trigger badge (140 px from the left, 13 px).

1. The unreadable files, one per line, each with its reason in `.error-text`.
2. The other files, in columns (`columns: 3 220px`).
3. "No save added, modified or removed.", faint, when both lists are empty.
4. A faint line (12.5 px): the saves read from disk and from the cache, "Every save was counted again" when it applies, then the saves folder.

Each file has its status before its name (12 px, 92 px wide at least):

| Status | Colour |
|---|---|
| added | `--text` |
| modified, counted again | `--automatic` |
| removed | `--gold-pale` |
| unreadable | `--error` |

A name that opens a sheet is in `--gold-pale`. The other names have the colour of the text.

#### Settings window of the Scans tab

The window has the stone texture of a main window, like the settings of the Backups tab.

- **Fields.** The window has two fields, 14 px apart. Each has its label, a number input (80 px) with its unit, then its hint.
- **Foot.** The foot is the same as in the Backups tab. The mark "Changes not saved" is on the left, **Save** (`primary`) on the right. **Save** is disabled while nothing is changed.

#### Pager (`HistoryPager`)

The pager is one line under the list, below a 1 px `--border` line (gap 14, padding 8 × 14, 13 px). It is the foot of the History window in the Backups tab, and of the main window in the Scans tab. It stays visible while the runs scroll.

- on the left, "21–40 of 57" (faint);
- then, pushed to the right, « ‹ "page X / Y" (90 px, centred) › » (`small`);
- at the right end, the page-size list (20 / 50 / 100) and "per page".

### 7.8 Transfer tab *(item move)* (`TransferView`, `MoveView`, `BufferPanel`, `FavouritesPanel`, `OwnerPanel`, `FavouritesView`)

#### Sub-tabs of the Transfer tab

*(favourite lists, TASK-26)* A strip stands under the header. It holds the bar of the sub-tabs:

| Sub-tab (en / fr) | Content |
|---|---|
| **Move** / « Déplacer » | first, opened by default: the screen described below |
| **Favourites** / « Favoris » | the [Favourites sub-tab](#favourites-sub-tab) |
| **Sort out** / « Faire le tri » | the [Sort out sub-tab](#sort-out-sub-tab) |

- The bar is a shared sub-tab bar (`.subtabs`, section 5), at the left of the strip.
- The strip also holds the help line of the sub-tab (muted, 13 px).
- On Move, `MoveSelectionBar` follows.
- The strip is at least 44 px high (padding 8 px at the top, 12 px on each side, none at the bottom; gap 4 × 18). It wraps in a narrow window.
- The strip stays in place. Only what is under it scrolls.
- The last sub-tab chosen is remembered.

#### Width of the Transfer tab

| Part | Width |
|---|---|
| strip of the sub-tabs | the **whole width**, with its sides level with the windows |
| content of each sub-tab | the **whole width** of the window, 12 px on each side |

#### Move sub-tab

The windows fill the height under the strip (`.move-view`). The gap between them is `--window-gap`. The sub-tab never scrolls as a whole. A tall floating card scrolls inside itself ([`ItemCardColumn`](#itemcardcolumn)).

Top → bottom:

1. the read error, if any, then the line of a mode without any save;
2. the message of a drop that the buffer refused. The message of a refused undo also stands here, when no side shows the owner of origin;
3. three windows side by side, in the height left: **owner, buffer, owner**;
4. *(favourite lists)* the **favourites panel**, over the whole width.

| Width of the sub-tab | Buffer | Each owner |
|---|---|---|
| more than 1300 px | 16 % of the width, from 232 to 300 px | half of the rest |
| 1300 px or less | 212 px | half of the rest |

**Gold lines on one level.** The gold lines of the three windows run level, because their bands have the same heights:

| Height | Owner window | Buffer |
|---|---|---|
| 46 px | the choice of the owner | the title |
| 48 px | the title | the note |

In a narrow window, the choice of an owner takes several rows. The gold lines are then no longer level.

#### Floating cards of the Transfer tab

In each sub-tab, hovering an item opens its **floating card** over the windows (`ItemCardColumn`, section 7.9). No column is kept for the cards. Section 10 gives the gestures.

| Width of the sub-tab | Width of a card in Move and in Favourites |
|---|---|
| more than 1300 px | 300 px |
| 1300 px or less | 268 px |

The Sort out sub-tab opens [two cards side by side](#two-cards-side-by-side).

A card holds:

1. the band. It gives the portrait of the owner, the item, the owner, the place and the size. The fold button, the pin and the ✕ are in its corner;
2. the description (`ItemTooltip`);
3. *(favourite lists)* the favourite lists of the item (`ItemFavouriteLists`).

It has no block of copies.

The sub-tab marks the item of the front card in gold. The mark goes away with the card. The sub-tab shows it everywhere it draws this item:

| Where | Mark |
|---|---|
| a tile of a grid or of a doll | the gold mark of the item shown (section 4) |
| an entry of the buffer or of the favourites panel | the same frame and gold background, on `.tile-grid > li.shown`. The gold lies over `--panel-2` |
| a row of the Favourites sub-tab or of the Sort out sub-tab | the background of the row of the item shown. The gold lies over the background of the row. It stays on hover |

A row of the open list also has a `--gold` border. So does a row of the Sort out sub-tab.

#### Buffer panel

A window (section 3), with 12 px of padding, gap 8. Top → bottom:

1. **Title**: "Buffer (N)", centred in its title strip.
2. **Note**: a band over the whole width, 12.5 px, on `--bg`. It says that the items stay in their save.
3. Read error and refusal lines.
4. The part that scrolls:
   - the **notices** (below);
   - the **tiles** (below).
5. **Invitation** to drop an item (below).
6. The small **"Empty the buffer"** button, as wide as the window, when entries or unverified references exist.

**A notice**, left → right:

1. the text, in yellow;
2. a small "Remove" button, for an unverified reference;
3. ✕ (`ghost`).

In a narrow window, the buttons go under the text.

**The invitation:**

- Its text is muted, 12.5 px. It turns to `--text` while an item is dragged over the buffer. It stays muted for a compact item (rune, gem, potion) and for an item of the buffer itself.
- Its frame is a dashed `--border-strong` line with rounded corners.
- It comes right under the tiles. It always stays in view.

**Tile grid:** the global `.tile-grid`, rows of **72 px**, gap 6. The buffer shows one tile per row. A tile is never wider than the window.

**The look of a tile:**

- padding 5 × 8, gap 8;
- a 1 px `--gold-dim` line, corners of 12 px as what floats;
- the stone of the buttons, under a dark veil ([Textures](#textures));
- on hover, the line turns to `--gold`. The stone does not change. A lighter stone would lower the contrast of the names;
- the tile of the item shown has no stone. It has a flat gold background. This background stays on hover;
- a drag cursor.

**The image of a tile:**

- Its area is 40 × 56 px, whatever the size of the item. It has no frame nor background of its own.
- The image is centred in this area. It is whole and keeps its proportions.

**A tile**, left → right:

1. the image. The orange ⧉ of a duplicated identifier is in its top left corner;
2. a text column of three lines, each on one line with ellipsis:
   - the name, in semi-bold, in its quality colour;
   - the owner;
   - the place (container).

   Owner and place are muted, 12 px, line height 1.3, so that the three lines hold in the 72 px row;
3. ✕ (`ghost`).

Shared pieces:

| Piece | Shared with |
|---|---|
| icon and text: `ItemTile` | the tiles of "Move to…" and of the favourites panel |
| grid: the global `.tile-grid` of `style.css` | the tiles of the favourites panel |
| frame and padding of a tile: the global rule `:is(.tile-grid > li, .item-frame)` of `style.css` | the tiles of the favourites panel and of "Move to…" |
| stone of a tile: `textures.css` | the tiles of the favourites panel and of "Move to…", the rows of the open list in the Favourites sub-tab, the rows of the Sort out sub-tab |
| area of the image: the rule `#app :is(.tile-grid, .item-frame, .favourites-view .entries, .spare-view .entry) .type-icon` of `style.css` | the tiles of the favourites panel and of "Move to…", the rows of the open list in the Favourites sub-tab, the rows of the Sort out sub-tab |

The class `.item-frame` is for a tile that is not a direct child of a `.tile-grid`.

The sizes of the grid are `--tile-width`, `--tile-height` and `--tile-gap`, on `:root`.

#### Owner window

Top → bottom:

1. **the choice of the owner**;
2. **the title strip**, when an owner is shown;
3. **the body**, which scrolls.

**The choice of the owner** is a band on `--bg`, closed by a gold line (gap 6, padding 6 × 10). It holds:

1. two lists in the usual `select` style: the active characters, then the mules. An empty list is not shown;
2. one text button per shared stash, named after the stash. It is never stretched.

The two lists share the width. Each one keeps at least 165 px, the width of its prompt. So the band takes several rows in a narrow window.

| Control | Look |
|---|---|
| a list on its prompt ("Active character…", "Mule…") | `--muted`, its options in `--text` |
| the list of the owner shown | `--gold-pale` text, `--gold` border and lower line |
| the button of a stash | muted |
| the button of the stash shown | gold, with a `--gold-dim` border |

**The title strip** is aligned to the left, like the head of the favourites panel. For a shared stash, it holds only its name, 17 px. For a character, it holds:

1. the portrait, 30 px, with a border in the colour of the class;
2. the name, 17 px, in the colour of the class. A long name wraps;
3. the class and the level, 13.5 px, in `--text`;
4. the "Mule" badge, for a mule.

**The body** (padding 10, gap 10), top → bottom:

1. the message of a refused drop (below);
2. the **carry-limit warnings** of a character: the same yellow lines as on the character sheet (section 7.3);
3. the read error, or the free room of a character (below);
4. the grids.

**The free room** is the free-space strip of the character sheet ([ui-design-character-sheet.md](ui-design-character-sheet.md#free-space-strip-freespacepanel)), in a plain form (`.free-space.plain`):

- no frame, no background, no padding;
- 4 px between its lines, and a gap of 4 × 6 between the sizes;
- the help line shows once for both owners: on the right, or on the left when the right shows no character.

**The message of a refused drop** has a red frame, thicker on its left. Its warnings are yellow. Its ✕ closes it. The look of this ✕:

- it is a small icon-only button (`ghost small`), at the right of the text;
- it is centred on the first line of the text, whatever the number of lines;
- it stays inside the frame. The text never goes under it. A long word wraps;
- it has the red of the error texts (`--error`), at rest and on hover.

The words "refused here" follow the title of the grid, in error text of 12.5 px.

**Grids:**

| Owner | Grids |
|---|---|
| a character | two columns, 16 px apart (below) |
| a mule | the same, without the equipment nor the cube. The mercenary stays when the mule has one |
| a shared stash | its tabs together, or one at a time (below) |

The columns of a character:

1. the equipment, with the mercenary below it;
2. the inventory, the personal stash, then the cube.

A shared stash, top → bottom:

1. the sub-tab bar;
2. the sentence of the free cells;
3. the grids.

| Open tab | Free cells in the sentence | Grids shown |
|---|---|---|
| "Overview" | those of all the tabs | all of them |
| a normal tab | its own | its own |

The sub-tab bar:

- "Overview" comes first, then the normal tabs.
- A stash opens on Overview.
- The number of free cells follows the name of each normal tab, in `--faint`.
- The tabs have 8 px on each side (`--tab-side`). So the bar holds on one line at 1440 px in English. It wraps in French and in a narrower window.

The title of a grid is above it. It holds, in this order:

1. the name of the tab and its number of items: "Tab 1 (12)";
2. in Overview only, its free cells, in `--faint`: "33 free";
3. "refused here", when this tab refused the last drop.

The grids of Overview:

- **Three per row**, with cells from **16 to 34 px**. A narrow window has two per row, then one. A cell is never under 16 px.
- The gap is 16 px between two grids of a row, 12 px between two rows.
- The grids follow the order of the tabs. Each row starts on the left. The grids of a row are aligned at their bottom.
- At 1440 px, a cell is 17 px. The five grids are in view in a window 900 px high, with the favourites panel collapsed. With this panel open, a short scroll reaches the end of the second row.
- At 1100 px, there are two grids per row, with cells of about 18 px. The window scrolls to the third row.
- What does not fit scrolls inside the window, never the page.
- An image is always whole inside its tile.
- In cells under 24 px, the tile has no padding. The marks of its corners are drawn at 60 %. Each mark stays in its corner.

Size and place of the grids:

- **Size of the cells**: from **24 to 34 px** (`--cell`). It follows the width of the window. So the 8 cells of the equipment and the 10 cells of the inventory stay side by side.
- In a window too narrow for this, the columns wrap.
- The Overview of a stash has its own sizes of cells (above).
- The grids are **centred horizontally** (`safe center`). For a character, the wrapped rows are centred too. The character sheet keeps its layout aligned to the left.
- The window scrolls sideways only when it is narrower than one grid. Then the grid starts at the left edge (`safe`), so the scroll reaches it.

#### Favourites panel

*(favourite lists, TASK-26)* A window (section 3), with 12 px of padding.

- **Collapsed by default**: only its title strip, down to the frame. Its state is remembered.
- **Head**: the title strip, over the whole width. From its left edge:
  1. ▸ (collapsed) / ▾ (open), an icon-only `ghost` button (not `small`);
  2. the title "Favourites";
  3. open only, the list choice (a native `select`, 170 px), then "Select all", "Unselect all" and the small "Put in the buffer". The three buttons have the same height. The last one gives the number of ticked items: "Put in the buffer (2)".

**Open**, under the head:

1. the refusal line (error text);
2. the entries, as tiles like those of the buffer.

The tiles have the same frame, background, height (72 px) and `ItemTile` content as in the buffer. They are on **one row**. Each one is from 212 to 262 px wide. A long list scrolls sideways.

Differences with the buffer tiles:

- no ✕: the panel does not change the list;
- no drag cursor: a tile cannot be dragged. A click ticks it.

**A tile:**

- the image, in the same area as in the buffer;
- the name in semi-bold, in its quality colour, in the body font;
- `×N` in the orange `--duplicate`, 6 px after it, when the item has several copies;
- then the owner, then the place, each on its line with ellipsis (12 px, muted).

**Without a copy**, the tile is at 50 % opacity. Its second line says "Not found". When the item has a last place, the second line says "Not found — last seen: owner", and that place is on the third line.

Hovering a found tile opens the floating card of its first copy. A click ticks the item, or unticks it.

**A ticked item**, here and in the Favourites sub-tab, has the look of an item picked in a grid (section 4):

- the 2 px `--gold` frame and the gold background, in place of the stone;
- the pick mark, 4 px from the bottom left corner, clear of its curve;
- no empty box on the other items.

With the keyboard, the focused item has a 2 px `--gold` outline inside its frame, 4 px from its edge. An item not found takes neither the tick nor the focus.

#### Favourites sub-tab

*(favourite lists, TASK-26)* Three windows side by side (section 3) fill the height under the strip. The gap between them is `--window-gap`. The content of each window scrolls. The sub-tab never scrolls as a whole. A tall floating card scrolls inside itself ([`ItemCardColumn`](#itemcardcolumn)).

| Window | Width | At 1300 px or less |
|---|---|---|
| the lists, a side window | 272 px | 232 px |
| the open list | the rest | the rest |
| "Add items", a side window | 348 px | 300 px |

- The 1300 px are measured on the width of the sub-tab.
- Without any list, the three windows stay, each with a muted sentence:

  | Window | What it shows |
  |---|---|
  | the lists | the sentence takes the place of the lists. The field "New list" stays in the foot |
  | the open list | the sentence takes the place of the items. The foot is empty |
  | "Add items" | the search field stays, disabled. The sentence is under it |

- The feet of the first two windows have the same height, 74 px. So their top lines are level. When the sub-tab is 1050 px wide or less, they are 110 px high (below). The feet do not scroll.
- A refusal of the server is an error text that does not scroll. In the window of the lists, it is above the foot. In the window of the open list, it is above the items.

**Window of the lists**, in worn metal, with the title strip "Favourite lists", padding 10 × 10 × 12. Top → bottom:

1. when the filter of an item is on, two elements that do not scroll:
   - the back button "Show every list", at its own width, on the left;
   - 8 px under it, a box in a `--gold-dim` line, padding 7 × 10:
     - on the left, the picture of the item (`ItemTypeIcon`), without a frame nor a background. The picture is whole in an area of 40 × 52 px;
     - 10 px on its right, two lines, centred on the picture. The first one is "Lists of {item}", in `--gold-pale`, the name in semi-bold. The second one is "2 of 5 lists hold this item." (muted, 12.5 px);
     - a long name wraps inside the box;
2. one line per list (below);
3. in the foot, the field "New list". Its label is above it. The button "Create" is beside it. This button starts with a plus.

**A list line** (square, padding 5 × 8, transparent border, pointer cursor, hover `--panel-3`, 4 px between two lines). Left → right, 8 px apart:

- the name (ellipsis). Under it, the number of items (12 px, `--faint`). When some are not found, "· 1 not found" follows in `--warn`;
- ✎ and a drawn bin (`ghost small`, gap 2).

| State | Look |
|---|---|
| open list | gold text, `--border-strong` border, a dark veil over the metal (42 % black), a 2 px gold bar on its left edge, like the current entry of the [left menu](#left-menu-foldersidebar) |
| being renamed | the field takes the width of the line. Under it: the keys to use (12 px, muted), the small button "Rename", ✕. The open list keeps its gold bar |

The two tool buttons:

- `.tools button`: inline-flex, centred, 14 px, line height 1, padding 3 × 6, so both have the same size;
- the bin is an SVG `svg.bin`, 14 px, stroked in `currentColor`. So it takes the muted colour of the icon buttons. A 🗑 emoji would keep its own colours.

**Window of the open list**, in stone, padding 10 × 14 × 12. Its title is the name of the list, or "Favourite list" without a list. Top → bottom:

1. the summary: the number of items in bold, the number found, the number not found in `--warn`, then a muted sentence that gives the order. "Select all" and "Unselect all" are at the right of this line. They go under it when there is no room;
2. one line per item (below);
3. the outcome of "Put in the buffer", between the items and the foot (below);
4. in the foot, a muted sentence (13 px), then **"Put in the buffer"** (`primary`), the main action of the sub-tab. The sentence says what the button does, or why it is disabled. The button gives the number of ticked items. When the sub-tab is 1050 px wide or less, the sentence is above the button. The button then takes the whole width.

**The look of an item line** is the one of a tile of the [buffer](#buffer-panel):

- padding 5 × 8, gap 8, 6 px between two lines (`--tile-gap`);
- a 1 px `--gold-dim` border, corners of 12 px as what floats;
- the same darkened stone and the same hover;
- 72 px high at least (`--tile-height`). So the size of the item does not change the height of the line. Only its texts can make a line higher. The lines of two copies still fit, those of three copies do not.

**An item line**, left → right:

1. the image, in the same area as in a tile of the buffer. When the item has several copies, the orange ⧉ (`DuplicateMark`) is in its top left corner, on a dark background, as the layout tiles;
2. a text column:
   - the name in semi-bold, in its quality colour (`.item-name`), then `×N` in `--duplicate`;
   - after `×N`, the note "Duplicated identifier: the first copy goes to the buffer" (12.5 px, `--duplicate`). At 1300 px or less, this note is hidden. The tooltip of the row gives it;
   - one 12 px line per copy: an `OwnerLink`, with the owner then the place. When the copy is in the buffer, "In the buffer" follows in `--buffer`;
3. the buffer button of the first copy, then ✕ (`ghost`).

An item **not found** differs:

- its image is dimmed (section 4);
- "Not found — last seen: owner · place" is in `--warn`. Under it, a muted line says why;
- a small text button "Remove from the list" takes the place of the two buttons. This removal cannot be undone. So its button is in words, and the application asks for a confirmation. When the sub-tab is 1050 px wide or less, this button goes under the texts, at the right, if there is no room beside them.

Each state of a line has its own look:

| State | Look |
|---|---|
| hovered | 1 px `--gold` border |
| item shown in the front card | 1 px `--gold` border, gold bar on the left (2 px, border included), gold highlight in place of the stone |
| ticked | `--gold` frame of 2 px, gold background in place of the stone, pick mark. It keeps this look when it is the item shown |
| item of the filter | `--gold` frame of 2 px, on the stone |
| item of the filter, shown in the front card | `--gold` frame of 2 px, gold highlight in place of the stone |
| not found | image dimmed, same frame and stone |

**The outcome of "Put in the buffer"** is a block with a square `--ok-border` line, 13.5 px:

- one line per outcome: added in `--ok`, not found in `--warn`, the others in the colour of the text;
- at its right, the small button "Open Move", then ✕ (`ghost small`);
- the lines take 112 px at most, then they scroll. So the items keep their room.

**Window "Add items"**, in worn metal, padding 10 × 10 × 12. Top → bottom:

1. a search field across the width, under its label;
2. one line that depends on the search (below);
3. one row per result, with a flat `--panel-2` background and a bottom rule.

| Search | Line under the field |
|---|---|
| the field is blank, with a list open | "Type a name or a property." (muted, 12.5 px) |
| it has results | the number of results (muted, 12.5 px) |
| it has no result | the text that says so (`--faint`) |
| it fails | the message of the error (`.error-text`) |

A result row:

- *(TASK-26)* The row is a button (`button.pick`): no frame nor background of its own, like the item button of the sheet rows. Padding 3 × 4, gap 8, left-aligned. Hovering the button lights the whole line of the result with the `--panel-3` background. Hovering "Add" does not. A compact item and an item already in the list never light their line. On focus, the button has its gold outline.
- The button stays transparent. So the background and the gold bar of the line show through.
- The row shows the 26 px image. With a real image, its frame is 39 px high for an item of three rows, 52 px for four. With a pictogram, the frame stays 26 px high. The row grows with the frame. So the frame never leaves the row.
- After the image comes the name in its quality colour (`.item-name`, ellipsis) over "owner · place" (11.5 px, faint). `recordPlace` writes "owner · place", so an archived owner shows its folder.
- The button "Add" is at the end of the row. It does the same as the row. It shows that the row can be clicked.
- A click adds the item to the open list, without a menu (TASK-26).

States of a result row:

| Item | Look | Click |
|---|---|---|
| already in the open list | **marked** with "✓ Already in the list" (below), without "Add" | does nothing |
| a compact item | the row and "Add" are disabled: 45 % opacity, the reason as tooltip | — |
| in other lists only | neither marked nor greyed | adds it |

The mark of an item already in the open list:

- "✓ Already in the list" stands at the end of its row, in gold, 11.5 px, without wrapping. The tooltip of the row says the same without the ✓;
- the row is not greyed. It keeps its card on hover;
- it keeps its `--panel-2` background on hover;
- it has a default cursor.

Without a list, the field is disabled: 45 % opacity.

**Floating cards.** Hovering an item found opens its card beside its row. Hovering or focusing a result does the same ([Floating cards of the Transfer tab](#floating-cards-of-the-transfer-tab)). Section 10 gives the gestures.

#### Sort out sub-tab

A search field is under the strip, above the left window. It is 420 px wide at most. It has the look of the other search fields. Two windows in stone, side by side, fill the height under it. The left one takes two fifths of the width, the right one three fifths. The gap between them is `--window-gap`. The content of each window scrolls. The sub-tab never scrolls as a whole.

| Window | Title | Foot |
|---|---|---|
| left | "Upgrades" | none |
| right | "Not as good or the same: 102 cells to free", or "Not as good or the same" alone when there is no cell to free | a muted sentence (13 px), then **"Put all in the buffer"** (`primary`), the main action of the sub-tab. With a filter, its text gives the number of rows |

**A row** has the look of an item line of the [open list](#favourites-sub-tab), with its height, its gap and its backgrounds. Left → right:

1. the image, in the same area as in a tile of the buffer: 40 × 56 px, without a frame;
2. a text column:
   - the name in its quality colour;
   - an `OwnerLink`, with the owner then the place;
   - the comparison of the two copies (below);
3. for a spare copy, the number of cells, muted. A copy worn by a mule has none;
4. the buffer button.

**The comparison of two copies** (`SpareValues`, 13 px) has one line per copy:

- The word and the values of the worse copy are in `--worse`. Those of the better copy are in `--ok`. The [two cards](#two-cards-side-by-side) of the row have the same colours, in the application and in the overlay.
- The values start at the same place, one above the other. So the user compares them at a glance.
- Only the values that differ show.
- The better copy is always the last line.
- The owner and the place of the other copy follow its values.
- Two equal copies have one line: "Kept", then "same values" in `--ok`.

<a id="two-cards-side-by-side"></a>**Two cards side by side** (`ItemPairCard`). Hovering a row opens the cards of its two copies, over the other window. They look like the other floating cards, with a band above each one.

| Part | First card | Second card |
|---|---|---|
| tone | amber | green |
| text of the band and of the highlighted lines | `--worse` | `--ok` |
| background of the band and of the highlighted lines | `--worse-bg` | `--better-bg` |
| frame of the band and of the description | `--worse-border` | `--better-border` |
| gap of a line | "▼ 5" | "▲ 5" |
| note of the band | "not as good" for a spare copy, or "the same" when the values are equal. No note for a worn copy | "the best one" for a kept copy, or "same values" when the values are equal. "better" for an upgrade |

- **The band** is 31 px high. Its title is the word that names the copy in the row. This title is in the display font, 14 px, in capitals. A note is on its right, in 13 px. Both stay on one line. Six dots are on the left of the band. They show that it moves the cards.
- **The buttons** are at the right end of the top band: fold, pin, ✕. There is one set for both cards.
- **A highlighted line** has rounded corners of 4 px. The gap is the difference with the other copy. It follows the text of the line, in bold. A line with several values has several gaps, separated by " / ". The colour is never alone: the arrow and the band say the same thing.
- **The rolls and the favourite lists** keep the gold frame of the other cards.

**Alignment.** The two cards have the same top, the same width and the same bottom. Each of these parts starts at the same height on both:

- the band, the owner and the place;
- the picture, the name, the base and each line;
- the favourite lists, the rolls and each roll.

A part can be longer on one card, or be on one card only. It then leaves an empty space on the other card. Cards one under the other do not follow this rule.

**Width.** The cards leave the row that opens them in view, at the usual widths of the window.

| Window of the row | Width of the pair | Cards one under the other, 320 px wide |
|---|---|---|
| "Not as good or the same" | the room on the left of the row, 618 px at most | in a sub-tab narrower than 1245 px |
| "Upgrades" | the room on the right of the row, 618 px at most | in a sub-tab narrower than 860 px |

A pair of 618 px has two cards of 304 px and a gap of 10 px. The thresholds keep 250 px or more for each card.

**Cards one under the other.** The band of the second card stays at the bottom of the visible part until the user reaches it. So the user sees that a second card exists. The band then goes up with its card. It takes the place of the first band. The blocks of a card are 6 px apart. The second card is 10 px under the first one.

**Height.** A pair is never higher than the sub-tab. When the cards need more height, they scroll together. Their bands and their buttons stay in view.

**Contrast.** The lowest ratio of each text is over 4.5:1:

| Text | On its band and its lines | On a row | On a hovered row | On the row of the open cards |
|---|---|---|---|---|
| `--worse` | 7.68 | 9.62 | 8.78 | 6.13 |
| `--ok` | 8.40 | 10.19 | 9.30 | 6.49 |

**The result of "Put all in the buffer"** (`SpareOutcome`) is a block with a square `--ok-border` line, 13.5 px, above the foot. It has one line per outcome:

| Outcome | Colour of the line |
|---|---|
| added | `--ok` |
| already there | the colour of the text |
| changed meanwhile | `--warn` |
| refused | `--warn` |

- A ✕ (`ghost small`) is at its right.
- The lines take 80 px at most, then they scroll. So the rows keep their room.

**An empty window** shows a muted sentence. The button "Put all in the buffer" is disabled while there is no spare copy. It is also disabled while the items go in, with the text "Putting in the buffer…".

### 7.9 Recurring blocks

#### `MoveSelectionBar`

*(item move)* The bar of the picked items. It is used by the character sheet, the stash sheet and the Transfer tab.

- On the sheets, the bar is shown only while at least one item is picked.
- In the Transfer tab, the bar is always in place. Its buttons are disabled when nothing is picked.
- The frame is square: padding 6 × 12, `--gold-dim` border. The gap is 12 px between two parts and 6 px between two lines.
- The bar holds on one line when it has room. In a narrow sheet or a narrow window, whole buttons go to the next line.
- "Unselect all" is the button of the toolbar of the characters: an empty box of 14 px before its label, 45 % opacity when disabled.
- Each of the other buttons has the icon of its action ([Rules](#rules)). They have the same padding (7 × 10), so every button has the same height.
- Left → right: "N items selected", then `small` text buttons:

  | Button | Action |
  |---|---|
  | "Unselect all" | unticks every picked item |
  | "Move to…" | opens `ItemMoveDialog` |
  | "Move to {owner}" (below) | opens `ItemMoveDialog` on this owner |
  | *(favourite lists, TASK-26)* "Add to a list…" | opens the menu of the lists (`FavouriteListMenu`) under it |

- "Move to {owner}" exists in the Transfer tab only. It is shown when exactly one of the owners shown holds no picked item.
- The menu of the lists opens from the left of its button. Near the right end of the bar, it ends with the bar instead. It never goes out of the bar on the sides.
- The menu of the lists has one plain line per list, then the field of a new list. The lines have no tick: the picked items may be in some lists and not others.

#### Star of a row

*(favourite lists, TASK-26)* `FavouriteButtons` is one framed star at the right end of a list row, after the buffer button. It never shrinks. Its look is in section 5. A click opens the menu of the lists under it (`FavouriteListMenu`, below).

- On a compact item the star stays, disabled (45 % opacity). Its tooltip says why. So the feature is seen and its absence explained.
- The item card carries no favourite button. The star stays on the row.
- The lists of the item are a block of the card (`ItemFavouriteLists`, below), apart from what the game describes. The block changes no list.

#### `ItemCardColumn`

The card of an item, wherever the application shows one. It is a column of blocks, each in its own frame (`.card-block` of `style.css`). The gap between two blocks is 8 px on a docked card and 6 px on a floating card (`--card-gap`).

| Block | Content | Shown |
|---|---|---|
| 1. description | a band, then `ItemTooltip` (below) | always |
| 2. favourite lists | `ItemFavouriteLists` (below) | when the item is in a list, never on a read-only sheet |
| 3. tabs | "Copies", "Rolls", "Set" (below) | when the item has at least two of them |
| 4. open tab | the copies, the rolls or the set (below) | when the item has at least one of them. The Transfer tab only shows the rolls |

<a id="tabs-of-the-item-card"></a>**Tabs of the item card.** They are the tabs of the card of the overlay, with the same names and the same order.

- The bar is a [sub-tab bar](#tabs-and-sub-tabs), with its gold strip and its gem.
- Its tabs are 36 px high. They share the width of the card.
- The bar has the frame and the background of a block. It touches the content of the open tab, without a gap. A 1 px black line separates them. This line is the black edge of the content. It covers the gold line of the bar, so no gold line shows there.
- On a floating card, the bar and the content have round corners on the outside only.
- A single tab has no bar. Its block then stands alone, at the usual gap under the one before.
- The content keeps its header under the tabs. The header gives the title and the count.

The description is never cut and has no scroll bar of its own, except on two kinds of card:

- a card beside a list, in the Items tab (section 7.5) and in the Items tab of the character sheet;
- a floating card of the Transfer tab, when it is too tall for its place. The limit is the height of the sub-tab. For the card of a favourite in Transfer › Move, it is the space above the Favourites panel ([Floating card moved by its band](#floating-card-moved-by-its-band)).

**The tall card of the Transfer tab.** The card stays inside the window. Its blocks shrink. Each one scrolls inside its frame, with the thin gold scroll bar.

- The rolls shrink first, down to their band and one roll. The description shrinks next, then the favourite lists.
- The bands never scroll. So the owner, the place, the size, the grip and the buttons of the card stay in view.
- The name of the item scrolls with the description.

**The short band of the Transfer tab.** With less than 420 px of free height, a card that does not fit loses the portrait and the lines of its band.

- The band keeps its metal plate, its grip and its buttons. It is 35 px high, like the band of a folded card.
- The text of the item takes this room. The favourite lists then shrink before the description.
- In Sort out, both cards lose their portrait and the lines of their band together. The lines of their texts stay level. Their colour bands stay, with the buttons.
- The whole band comes back from 420 px. A card that fits in less height keeps its whole band.

**The band of the description** tells what the item is and where it is. It is the plate of the other headers: worn metal closed by a gold strip (section 3, [Textures](#textures)). Its text is 13.5 px. Its padding is 9 × 14 × 11.

- **On the left**, the portrait of the owner: 64 × 84 px, 11 px from the lines. It is 52 × 68 px in a card of 306 px or less.
  - A character has the image of its class. The 1 px border has the colour of the class. Without an image, it has the two letters of the class.
  - While the class is not known, the frame is empty. It keeps its place, so the lines do not move.
  - A shared stash has a gold chest drawn in lines. Its border is `--gold-deep`.
- **On the right**, one line per fact. The label is muted. The value is semi-bold:
  1. "Item" and its name, in the colour of its quality;
  2. "Owner", the owner link, then the class in parentheses, muted;
  3. "Location" and the place;
  4. "Inventory size" and the size (`ItemSize`);
  5. for an archived owner, the badge of the folder alone, with the folder icon. Its tooltip is the whole sentence, "Archived in “x”".
- A long name of item or of owner wraps inside the band. A long name of folder ends with an ellipsis.

| Where | Card | Band |
|---|---|---|
| Items tab | docked | portrait, item, owner, place, size |
| character sheet: Overview, Character, Mercenary | floating, several at the same time | portrait, item, owner, place, size |
| character sheet: Items | docked | the same lines, without the portrait: it is already at the top of the sheet |
| stash sheet: Overview | floating, several at the same time | portrait, item, owner, place, size |
| stash sheet: Items | docked | portrait, item, owner, place, size |
| Transfer › Move | floating, several at the same time | portrait, item, owner, place, size |
| Transfer › Favourites | floating, several at the same time | portrait, item, owner, place, size |
| Transfer › Sort out | floating, two cards side by side | portrait, item, owner, place, size |

| Card | Frame of each block |
|---|---|
| docked in its page | square: a 1 px `--gold-deep` line with a black line around it, a near-black background `rgba(6, 5, 5, 0.97)`, a shadow |
| floating | the look of what floats (section 3): `--gold-dim` line, corners of 12 px, the shadow `--shadow-float`. The blocks are 6 px apart |

**The grip of a floating card.** The band of a floating card is the grip that moves it (section 10).

- It carries a mark of six `--gold-deep` dots at its left edge, and the move cursor.
- The band leaves 20 px on its left for the mark.
- A floating card has its band when its page gives it the place of the item. The sub-tabs of Transfer always give it, even for an item of the buffer.
- A card without a band has no grip: it cannot be moved.
- While the card is moved, its blocks have a full `--gold` line.

**The buttons of the band.** They are `ghost` icon buttons in the top right corner of the band. They are 21 px high. They stand on the first line of the band. This line keeps room for them, so no text runs under them. The next lines take the whole width.

- **The fold button**, at the left of the pin, on the same floating cards: a drawn chevron of 14 px. It points up on a whole card, and down on a folded card. Its tooltip is "Fold the card", or "Unfold the card" on a folded card.
- **The pin**, on the floating cards of the character sheet and of the sub-tabs of Transfer: a drawn pin of 14 px. On a pinned card, it is filled and `--gold`. Its tooltip is "Pin this card", or "Unpin this card" on a pinned card.
- **✕**, at the right of the pin.
- The docked cards of the Items tab and of the Items tab of the character sheet have a ✕, no pin and no fold button.

**The folded card.** It takes less room when several cards are open. It shows one block only, the description.

- The band has no portrait and no text. It keeps its metal plate, its grip and its buttons. It is at least 35 px high.
- Under the band, `ItemTooltip` shows only its items 1 to 5 (below): the picture, the name, the runes of a runeword, the base name and the meta line. As on a whole card, the base name shows only when it differs from the name.
- The card keeps its width.
- When the user folds it, its top left corner does not move. So the button stays under the pointer.
- When the user unfolds it near the bottom of the window, the card goes up to stay inside. The button can then leave the pointer.
- Its height depends on the picture. It is about 160 px for an item one cell high, and 245 px for an item four cells high. A row of runes adds 32 px.

#### `ItemTooltip`

The description of an item: the first block of its card. Its frame is the one of the block. Padding 10 × 14 × 12. Text **centred**, 13.5 px. Top → bottom:

1. the picture: a real image at its inventory size (28 px per cell), or a pictogram in a 42 px square;
2. the name: body font, 17 px, semi-bold, quality colour;
3. the runes of a runeword (26 px images in a row);
4. the base name (14.5 px), when it differs from the name;
5. the meta line: the quality, the type, the tier and the item level (12.5 px, muted);
6. the lines: defense, durability, quantity, the requirements. A requirement that the given wearer does not meet is in `--game-red`. "Unidentified" is in `--red`;
7. the properties (magic blue, 6 px above);
8. ethereal / socketed;
9. the set bonuses (set green, under a small upper-case muted title);
10. the socketed items.

#### `ReferenceItemText`

The text of a unique or of a set item described from the game tables. It has the look of `ItemTooltip`. The picture, the sizes and the colours are the same. It has no frame of its own. Top → bottom:

1. the picture, the name, the base name and the meta line, as above. The base name always shows. There is no item level;
2. the lines before the properties: defense, damage in one hand, in two hands and when thrown, durability, requirements, sockets, ethereal. The defense, the damage and the durability are the ones of the base. The required level is the highest of three levels: the one of the item, the one of its base and the one of the skills it gives. No requirement is red, because nobody wears the item. An item that is always ethereal has other values:

   | Value | Always ethereal |
   |---|---|
   | defense and damage | half more than the base, rounded down |
   | durability | half the one of the base, rounded down, plus 1. An indestructible item has no such line |
   | required strength and dexterity | 10 less |

3. the properties, 6 px above;
4. the set bonuses, in two blocks 8 px apart. Each block has its small upper-case muted title:

   | Block | Title | Colour of its lines |
   |---|---|---|
   | the bonuses of the item | "Set bonuses" / "Bonus d'ensemble" | set green, as on the card of an owned item |
   | the bonuses of its whole set | "Bonuses of the whole set" / "Bonus de tout l'ensemble" | the game's gold, `--q-set-bonus` |

   In a block, a muted line (12.5 px) says what the next bonuses ask for: "2 pieces" / "2 pièces", or "Full set" / "Ensemble complet". Both blocks can have "2 pieces". Their titles tell them apart without the colour;
5. the note of what could not be described, in `--muted`, 8 px above: "1 property could not be described." Its number counts the properties and the set bonuses.

| Property | Colour |
|---|---|
| its value is fixed, or grows with the level | the blue of the properties, `--q-magic` |
| its value varies, with one range in the line | `--gold`, the gold of the bars of [`RollsList`](#rollslist) |
| two values vary: "Adds (10-12)-(15-25) fire damage" | the blue of the properties. The backend gives `min` and `max` only for a line with one range |

- This table holds for the properties only. A set bonus with a range keeps the colour of its block: "+(21-22) to Mana (with Civerb's Icon)" is set green.
- The whole line is gold, so the eye finds the ranges.
- The colour is never the only sign. The text holds the range itself: "+(150-180)% Enhanced Defense".
- There is no bar, because the item has no value to place in the range.
- The note is not red, because it is not an error.

#### `ItemFavouriteLists`

*(favourite lists, TASK-26)* The second block of the card of a read item, wherever one is shown: Items tab, sheets, and the three sub-tabs of the Transfer tab. It always comes before the tabs.

**Shown** only when the item is in at least one list.

**Content**:

- a header (`.card-band`, below). On its left, the title "Favourite lists". On its right, the number of lists alone;
- under the header, one line per list, in the order of the lists. The lines stand behind the 2 px `--gold-deep` rule of the copies;
- a line is 22 px high, with a text of 13 px. It has a gold ★, then the name of the list. The ★ is decorative;
- the number of items is at the right end of the line: "12 items", 12.5 px, muted;
- a long name is shortened before the number. Its tooltip gives it whole;
- the block shows four lines at most (88 px), then they scroll.

The name of a list is a link (`button.link`), with the permanent thin underline of an owner. A click opens the Favourites sub-tab on this list. The sub-tab then shows only the lists of the item. The block changes no list.

#### `RollsList`

The rolls of a unique, of a set item or of a runeword: the values that the game picked in a range. They are in the tab "Rolls" of the card. On the card of the application, a header is above them. It has "Rolls" / "Tirages" on the left and their number alone on the right, like the header of the favourite lists.

Each roll has two lines. A `--border` hairline separates two rolls.

1. The text of the property, 13 px, in the blue of the properties (`--q-magic`). A long text wraps.
2. The figures, 13 px, from left to right:
   - a bar, which takes the room left. It is 6 px high, with a `--border-strong` line. Its track is black at 50 %, so the game shows through it in the overlay. Its `--gold` fill goes from the left up to the place of the value. An empty bar is the lowest value. A full bar is the best one;
   - the value, semi-bold;
   - the range, in `--muted`: "30–50".

The bars of all the lines end at the same place.

| Case | Look |
|---|---|
| value out of its range | "out of range" / "hors plage" takes the place of the bar, in `--muted` italic. Its tooltip says "Outside the current range of the game." / "Hors de la plage actuelle du jeu." |
| property that the item does not have | "missing" / "absent" takes the place of the bar, in the same look. The text of the property is in `--muted`. There is no value. The tooltip says "The item does not have this property." / "L’objet n’a pas cette propriété." |

- Neither case is an error. So neither is red.
- The colour of the bar does not judge the value. There is no score of the item.
- Many rolls can make a floating card taller than the window. On the sheet of a character or of a stash, the card keeps its height and the sheet scrolls. In the Transfer tab, the card scrolls inside itself ([`ItemCardColumn`](#itemcardcolumn)).

#### `SetPanel` / `UniquePanel` / `RunewordPanel`

The tabs "Set" and "Copies" of the card of an item.

**Header** (`.card-band` of `style.css`): every block has the same one. It is a plate of worn metal closed by a gold strip (section 3, [Textures](#textures)). Its padding is 7 × 13. It is 9 px at the bottom, where the strip lies. Its texts have a black shadow.

- the title on the left, in the display font: 14.5 px, letter spacing 0.05em, `--gold-pale`. It is the name of the set, "Copies" or "Rolls";
- the count on the right, in the body font: 13 px, semi-bold, muted. A set has "n of N owned". The copies have their number alone;
- for a runeword, the family of the bases (weapon, body armour, helm, shield) before the number, in normal weight: "Shields · 2";
- a screen reader reads the whole count: "2 copies", "Shields · 2 copies", "3 lists";
- a long title wraps on the left of the count. It never covers the count.

**`SetPanel`** (the members of a set): one block per member, separated by a `--border` line.

- 26 px icon, name (13.5 px, semi-bold, set green), base (12 px, faint);
- then its owners, or "Not owned" / "Non possédé" (faint, italic);
- the member whose card is shown has a 3 px set green mark on its left, and a faint green background.

**`UniquePanel`** shows the copies of a unique. **`RunewordPanel`** shows the copies of a runeword on a base of the same family. Both share one block, `CopiesPanel`: "only copy" when alone (12 px, faint), then the owners. A piece of a set uses this block too when it has two copies or more. A single copy of a piece has no block.

**The owners** are a `CopyList`: one line per copy, 13 px, behind a 2 px `--gold-deep` rule on the left.

- A line is an `OwnerLink` (a link that opens the owner's sheet): the owner, then the place in muted. It never takes more than one line: a long place is shortened. The name has its permanent thin underline.
- The badge "Mule" follows a mule. An archive-folder badge follows an archived owner. A badge does not make its line higher.
- The copy whose card is shown is `--gold-pale` and bold.
- On a read-only sheet, the lines are plain text without a link.

#### Small blocks

| Block | What it is | Look |
|---|---|---|
| `ItemBadges` | the status icons of an item | small square boxes (padding 2 × 6, 11.5 px, gap 4 × 6) that wrap when they do not fit. Colours: see below |
| `ItemTypeIcon` | the image of an item type | a square of 32 px (26 px `small`) with a `--border` line. The image fills 82 % at most, a pictogram 62 %. The frame is taller for a real image of an item of three rows or more, given through the prop `item` (its `invHeight`). It stays square with a pictogram, or with an item given through `code`. The items of the Transfer tab and of "Move to…" show the image without the frame, in an area of 40 × 56 px (section 7.8): buffer, favourites panel, "Move to…", open list of the Favourites sub-tab. The box of the item above the lists shows the image without the frame (same section) |
| `BufferToggle` *(item move)* | puts an item in or out of the buffer | about 28 px high (18 px icon, padding 4 × 6), never shrinking, at the right end of a list row |
| `BufferMark` *(item move)* | the item is in the buffer | see below |
| `FavouriteMark` *(favourite lists, TASK-26)* | the item is in a favourite list | see below |

**`ItemBadges`**:

- Each icon has a colour of its own, for its pictogram and its value.
- A statistic, the ethereal state and a skill tab bonus have a border in that colour, softened to 40 %.
- The socket icon is in `--text`, with a `--border` line.
- On the row of the item shown, every value and its words take `--text`.
- In the results of the Items tab and in the list of a sheet, short words follow the number: "faster cast", "life", "2 sockets". They show when the column is wide enough: 200 px for one or two icons, 360 px from three icons on. A skill tab icon has no words, since its text says it.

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
| `ExportMenu` (export of the inventory) | a text button as wide as the search window | 4 px **above** it | both edges |
| `SizeSelect` (choice of an item size) | a trigger drawn like a field | 4 px under it | **its left edge** |
| `MoveMenu` (moves characters to another folder) | a native list | — | — |
| `FavouriteListMenu` *(favourite lists)* | the star of a row, or "Add to a list…" | 4 px under its button | **its right edge** |

**`ExportMenu`**:

- its list is as wide as the button;
- the frame: the look of what floats (section 3), `z-index: 30`, padding 4;
- entries padded 5 × 8, corners of 8 px, on one line. Hover and focus: `--chosen-bg` background, `--gold-pale` text.

**`SizeSelect`**:

- the trigger: square, 36 px high at least, padding 5 × 10, gap 10. It shows the size, or "any", then the shape of the size cell by cell (4 px cells). A 12 px chevron stands at its right end. The trigger is gold while a size is chosen;
- its list has the floating look of `ExportMenu`. Each option shows its label on the left and the shape on the right;
- the option under the pointer or the keys has the `--chosen-bg` background and `--gold-pale` text;
- the current choice is gold, with a ✓ at its right end.

**`MoveMenu`**: **220 px at most**. Its first option is its label: "Move to…", "Archive to…".

**`FavouriteListMenu`**:

- the look of what floats (section 3), 264 px wide, `z-index: 30`, 13.5 px;
- first, the header of a block of an item card (`.card-band`): a gold ★ and "Favourite lists";
- then one line per list: the name, and the number of items at the right end (12 px, muted). A line has a padding of 6 × 12. `--border` lines separate the lists. Beyond 300 px, the lines of the lists scroll;
- under the star of a row, each line starts with a checkbox. The line of a list that holds the item is `--gold-pale` on `--chosen-bg`, with a 2 px gold bar on its left;
- under "Add to a list…", a line has no checkbox;
- hovered or focused, a line has the `--chosen-bg` background;
- then the field of a new list and a small "Create" with its plus, on one line. They stay visible, under a `--gold-deep` line;
- under the star of a row only, last, a link "Manage the lists";
- the keyboard focus goes to its first field or button at opening.

<a id="710-collection-tab-collection-not-started-yet"></a>

### 7.10 Collection tab: windows, collection not started yet

#### Windows of the Collection tab

The tab has three windows side by side ([`EF-COL-18`](../functional/functional-specification.md#ef-col-18)). They are as high as the tab, 8 px apart (`--window-gap`).

| Window | Width | Title strip | Content |
|---|---|---|---|
| left, a side window | 232 px | "Collections" | the list of the collections and its buttons (section 7.14), a `--border` line, the summary (section 7.11) |
| middle | the rest | the name of the collection shown | the wall (section 7.12), or the message that takes its place |
| right, a side window | 264 px, 244 px in a browser window of 1300 px or less | "Statistics" | the progress and the last finds (section 7.11) |

- Without a started collection, the summary is absent. The window "Statistics" is empty.
- A message can take the place of the wall. It is "Loading…", an error, or the message below.

#### Message of a collection not started yet

A global collection starts by itself at the first scan that finds saves of its game mode. Until then, the window in the middle shows these blocks, top → bottom, 14 px apart:

1. the sentence "No save of this game mode has been found yet. The collection will start by itself at the first scan that finds one.";
2. the list of what there is to find, one bulleted line per category ("Uniques: 409 to find").

There is no button to start the global collection: the user never starts it. Only a dated collection starts on request (section 7.14).

### 7.11 Collection tab: statistics (`CollectionStats`, `CollectionBar`, `CollectionProgressChart`)

The numbers of a started collection are in the two side windows ([`EF-COL-08`](../functional/functional-specification.md#ef-col-08)). The wall between them keeps its whole height.

#### Layout of the statistics

| Place | Top → bottom |
|---|---|
| left window, under the buttons | the summary: the found count and its bar, one row per category, then a line of help |
| right window | the progress chart with the pace of the finds, then the last finds |

- In the right window, each of the two blocks has a panel title. 16 px separate them.
- The chart keeps its height. The last finds take the rest of the window.
- The names of the categories and of the finds are links. They are underlined at rest. A click leads to the wall ([`EF-COL-19`](../functional/functional-specification.md#ef-col-19)). A `--muted` line of help says so under each list.

#### Bars of the collection

| Part | Look |
|---|---|
| found count | "675 / 676 found (99%)", 15.5 px, semi-bold, `--gold-pale` |
| bar | 6 px high, square, `--border` border, `--panel-2` background, filled in `--gold-dim` up to the percentage, as the experience bar |
| category row | 13.5 px, on two lines, closed by a `--border` line |
| first line of a category row | the name (`--gold-pale`), the count (13 px, `--muted`), then the percentage (semi-bold, on the right) |
| second line of a category row | the bar, over the whole width |
| complete (100 %) | the fill of the bar and the percentage in the success green `--ok` |

The success green marks a complete collection or category.

- The percentage is rounded down, so 100 % only means everything is found.
- When something is found but the percentage rounds down to 0, it shows "< 1%" ("< 1 %" in French). Only 0 found shows "0%".
- There is no new colour: completion is a success. The green of sets stays for set items.

#### List of the last finds

- One row per find. A `--border` line separates the rows. A row holds:
  - the name on its own line, 14 px, semi-bold, in the colour of its kind: unique gold, set green, runeword gold, rune orange. It is underlined at rest, in the same colour, softened;
  - under it, the date and time (`--muted`), the origin as a small `.badge`, and the source. This second line is 12.5 px and wraps.
- The date is absolute, date and time, as in the histories. The list holds finds of several months, and a relative form ("3 days ago") would change while the tab stays open.
- The list takes the height left in the window. It shows as many whole rows as this height holds. No row is cut. The list has no scroll bar.
- Empty: one short muted sentence, "No find yet.".

#### Progress chart

| Part | Look |
|---|---|
| curve | a step line, 1.5 px gold, over its area in `--gold-dim` at 35 % opacity. The last point is a gold dot |
| frame | two dashed `--border` lines: the total at the top, 0 at the bottom |
| labels | 11.5 px, faint, tabular figures (below) |
| caption | the numbers in a sentence, 12 px, muted, under the dates |
| pace | under the caption, 13 px: the sentence of the pace on the left, the button "Period" (`small`) on the right. Both are absent on a trophy |
| choice of the period | a stacked view selector in a floating block, 4 px under its button, aligned with its right edge. The period chosen is gold |
| size | the SVG takes the width of its block through its `viewBox` (300 × 100). Its height follows |

The labels of the chart:

- the total and 0 on the left;
- the found count of the last point on the right, at its height, in gold;
- the first and last dates under the chart.

- **A step curve**: the count is cumulative and only rises on the days that hold a find. A sloped line would show finds between two days where there were none.
- **A real time scale**: two points a month apart are a month apart on the chart. So a pause in the hunt reads as a flat step.
- **The full height is the total of the catalogue**: the height of the curve reads as the share of the collection found, not as a growth that always fills the chart.
- One day only: the dot alone, in the middle, with its value. No day: one short muted sentence.

### 7.12 Collection tab: the wall (`CollectionWall`, `CollectionTile`, `CollectionEntryDetail`)

The wall of a started collection ([`EF-COL-05`](../functional/functional-specification.md#ef-col-05) to [`EF-COL-07`](../functional/functional-specification.md#ef-col-07)), in the window in the middle of the tab. Top → bottom:

1. the **bar**, on one line. It wraps on a narrow window. Left → right:
   - the **filter**: a view selector (`ViewSelector`, section 5) of four joined buttons, with its label above it. The open view is gold on `--chosen-bg`, with a gold border;
   - the **search** "Find by name": a field of 170 px, with its label above it;
   - the buttons "Expand all" and "Collapse all", at the right end (see below);
2. the **legend**: a legend row (section 6) with one sample of 16 px per look of a tile: found, no longer owned, missing, new find;
3. the **groups**, in the order of the tree, each a heading then its tiles.

The bar and the legend stay in place. Only the groups scroll. The card of an entry floats over them.

#### Expand all, collapse all

| Aspect | Choice |
|---|---|
| Buttons | two text buttons, `small`, 6 px apart. They are 31 px high, like the filter |
| Disabled | a button that can change nothing |

A search unfolds every group. So "Collapse all" is also disabled during a search.

#### Group headings

| Depth | Look | Indent |
|---|---|---|
| category | display font, 16 px, `--gold` | none |
| sub-group: a family of the uniques, a set | 14 px, semi-bold, text colour | 16 px |
| type: a type of the uniques (axes, helms…) | 13 px, semi-bold | 32 px |
| tier and deeper: the tier of a type (normal, exceptional, elite). A deeper group keeps this look | 12 px, semi-bold, `--muted` | 48 px |

- Each level above the group has a vertical `--border` rule. The rule is under the chevron of the heading of that level. The rules of two consecutive groups join.

- The heading is a button without a frame. Left → right:
  1. a 14 px chevron, the one of the group banners of the Items tab, turned −90° while folded;
  2. the label;
  3. the count, in 12 px `--muted`. Its text follows the filter (below).
- The count follows the filter:

  | Filter | Count |
  |---|---|
  | All, Found | the found entries |
  | Missing | the missing entries |
  | No longer owned | the entries no longer owned |

- The percentage is that of the count shown. It shows "< 1%" when the count is above 0 and its percentage rounds down to 0.
- Under "All", the text is "count / total (percent%)": "7 / 10 (70%)". Under another filter, it also names what is counted: "3 / 10 missing (30%)".
- The `title` of the heading always names what is counted, on hover and for a screen reader.
- When every entry of the group is found, the count of the found entries is in the success green `--ok`.
- Hovering the heading turns its label gold.
- The tiles of a group follow its heading. They start under its chevron and wrap. The gaps are 10 px between rows and 6 px between tiles.

#### Tile

A compact tile: square, 86 px wide, at least 86 px high, padding 6 × 4 × 5, 1 px `--border` border, recessed `--well` background.

- **Picture**: 44 px high, at most 64 px wide, kept in its proportions.
- **Name under the picture**, always visible: body font, 11.5 px, semi-bold, two lines at most, centred. It has the colour of its quality: unique gold `q-unique`, set green `q-set`, rune orange `q-rune`, runeword `q-runeword`.
  - Most uniques have no picture of their own and show the picture of their base. The picture alone would not tell two uniques of the same base apart. So the name is under the picture rather than on hover.
  - The full name and the state are also its `title` and its accessible name.
  - A long word can be wider than the tile. The browser does not break a word, so it would leave the tile on both sides. Such a name is written smaller:

    | Widest word of the name, at 11.5 px | Size of the name |
    |---|---|
    | 76 px or less (the room inside the padding) | 11.5 px |
    | wider | 10.5 px |

  - The widest word counts the width of each letter in Source Sans 3 semi-bold. The name breaks at spaces and after a hyphen, so a hyphen ends a word.
  - A missing tile takes the same size as a found one, although its normal weight is narrower.
- **Runeword**: no picture of its own. Its runes are shown side by side, in the order they go into the item, at 24 px each. The tile widens to hold them, six runes at most. Its name is below. The tile also widens for a long name, so its name keeps 11.5 px.
- A tile that opens a card is a button. It is a found tile, or the tile of a missing unique or set item. On hover, it has a `--panel-2` background and a gold-dim border. On focus, it has the gold outline of every button.

#### The three states, the novelty and the entry shown

| State | Look | Why |
|---|---|---|
| missing | picture in grey (`filter: grayscale(1)`) at 40 % opacity. Name in `--muted`, normal weight. The tile of a rune or of a runeword is not clickable | absent but still readable: the name keeps a 9.40:1 contrast on the tile |
| found, owned | picture and name in colour | the ordinary look of an item |
| found, no longer owned | in colour, dashed `--border-strong` border, and a 12 px circle crossed out in `--muted` in the top right corner | a discreet mark: the entry still counts as found |
| new find (any found state) | gold border, and a small "New" label astride the top edge: 9.5 px gold text, gold-dim border, `--panel-2` background | the gold of the novelties badge of the tab: it draws the eye but is not a warning |
| card of the entry in front | the **gold** frame and the gold background of the item shown (section 4) | the meaning "item shown" of the layouts |

The tile of a missing unique or set item opens its card. The tile stays grey. The tile of a missing rune or runeword opens nothing. Its only information is its name, which is already on the tile.

#### Card of an entry

The card of a found entry floats over the wall, with the look of what floats (section 3). The wall does not move.

- **Width**: 292 px, 272 px in a browser window of 1300 px or less.
- **Place**: 10 px on the right of its tile, level with its top. When the right has no room, the card opens on the left. When it would pass the bottom, it opens higher. It then scrolls with its tile.
- **Head**: the picture of the entry (40 px), then its name (body font, 17 px, semi-bold, colour of its quality). A runeword shows its runes. When they take too much width, the name goes under them. The head is the grip that moves the card.
- **Corner**: the pin and the ✕ (`ghost`), as on the card of an item. This card has no fold button.
- **Content**, under the head, top → bottom:
  1. the find: "Found on", "Origin", "Dropped by" (labels in `--muted`, values in text colour);
  2. the title of the copies: display font, 12.5 px, `--gold`, letter spacing 0.08em, under a 1 px `--border` hairline;
  3. one line per copy (12.5 px), behind a 2 px `--gold-deep` left rule:
     - a line holds the owner in `--gold-pale`, its place in `--muted`, the class in faint, the archive-folder badge;
     - a long place ends with an ellipsis. Its tooltip gives the owner and the place whole;
     - the copies socketed in the same item share one line, followed by "×2" in faint, as a quantity of the Items tab;
     - the list scrolls by itself above 232 px, about ten lines;
  4. a `--muted` line of help.
- **No copy left**: "No copy left in the saves.", in `--muted`, takes the place of items 2 to 4.
- **Focus**: the card takes the focus when it opens (gold outline). When it closes, it gives the focus back to its tile.
- The gestures are in section 10, [Floating card moved by its band](#floating-card-moved-by-its-band).

#### Card of a missing unique or set item

It has the width, the place, the corner, the focus and the gestures of the card of a found entry.

- **Band**: the word "Missing" / "Manquant", in `--muted`, over a `--border` hairline. The band is the grip.
- **Content**: the text of the item, as [`ReferenceItemText`](#referenceitemtext) draws it. The band does not repeat the picture nor the name.
- **Before the answer, or after a failure**: the name of the entry, centred. It has the size and the colour of the name in the text of the item. Under it comes "Loading…" in `--muted`, or the message in `.error-text`.

### 7.13 Collection tab: restore of a backup (`CollectionRestoreDialog`)

The way back after a loss of the collection ([`EF-COL-11`](../functional/functional-specification.md#ef-col-11)).

#### Button of the tab

- "Restore a backup…": a text button, `small`, over the whole width of the left window, under the list of the collections.
- It is always there. Once the global collection is read, the button works in each of its states: started, not started, unreadable. A backup helps precisely when the collection is unreadable or lost.
- It is disabled in two cases. A `--muted` line under the buttons then says why:

  | Case | Line |
  |---|---|
  | the dated collection or a trophy is shown | "A backup is restored from the global collection." |
  | nothing is read, or the last read failed | "A backup can be restored once the collection is read." |

  The second case has a reason: the window needs the collection read, to compare the backup with it.

- The restore still brings back the dated collection and the trophies of the backup ([`EF-COL-11`](../functional/functional-specification.md#ef-col-11)).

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
7. "Close", a text button, in the foot. It has the focus at opening.

The look of the list of the backups:

- a boxed block: a square `--border` line, `--panel` background;
- one row per backup;
- rows separated by a `--border` line;
- a 2 px `--gold` outline when Tab reaches the list.

The list is never cut: it keeps its whole height. When it is too tall, the content of the window scrolls. The title and "Close" stay visible.

Tab reaches the list even when no backup can be chosen. The arrows then scroll the content.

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
| a trophy of the backup has the start date of the dated collection in progress | a warning on its own line, in the warning yellow `--warn`: restoring it ends the dated collection in progress |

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

- a boxed block: a square `--border-strong` line, `--panel` background, padding 12 × 14, gap 8;
- the question, with the start date of the dated collection of the backup;
- two radio buttons, one per line:
  - "Keep the dated collection in progress";
  - "Take the one of the backup. The one in progress is set aside.";
- no answer is picked when the block opens;
- the first radio button takes the focus each time the block opens: after the confirmation, and when the application asks for the choice. So the block scrolls into view, and Escape still closes the window;
- "Cancel" then "Restore", text buttons, on the right. "Restore" stays disabled until an answer is picked. "Cancel" hides the block and sends nothing.

The block also appears when the application asks for the choice. It asks when the setting is off, or when the dated collection changed since the tab read it. No error is shown then: the block is the question. When the application refuses again after an answer, its message is shown as for any refusal.

#### Outcome of the restore

- **Success**:
  - a toast (section 9) names the backup restored and its number of finds;
  - when a collection was replaced, the toast then gives the full path where it was set aside;
  - it then says what became of the dated collections and how many trophies were added. It says nothing of them while the tab does not show the dated collections, unless the user picked an answer;
  - the toast stays until the user closes it (section 9);
  - the window closes, and the tab shows the collection restored.
- **Refusal**: the message stays in the window, under the list. The backups can be chosen again.

### 7.14 Collection tab: dated collection and trophies (`CollectionSelector`)

The choice of the collection shown, and the start and deletion of the dated collection ([`EF-COL-12`](../functional/functional-specification.md#ef-col-12) to [`EF-COL-17`](../functional/functional-specification.md#ef-col-17)).

#### Place and layout

At the top of the left window, top → bottom, 6 px apart, each over the whole width:

1. the label "Collection shown", then the list of the collections;
2. "New dated collection", when it applies (below);
3. the message of the state, 13 px, when there is one;
4. "Restore a backup…" (section 7.13);
5. "Delete the dated collection";
6. for each of these last two buttons, when it is disabled, one `--muted` line that says why;
7. the message of a refusal, when there is one.

#### The list

A click on a line shows that collection. The title of the window in the middle, the summary, the wall and the statistics follow.

- A line holds a 16 px icon and the label, 13.5 px. A long label wraps. A `--border` line closes it.
- The icon tells the kind: a grid for the global collection, a calendar for the dated one, a cup for a trophy.
- The line of the collection shown has `--gold-pale` text and a 2 px `--gold` mark on its left. Its background is the dark veil of the open row of a side window.
- Hovering another line gives it a `--panel-3` background.

| Entry | Label |
|---|---|
| the global collection, always first | "Global collection" |
| the dated collection, in progress | "Dated collection, since 12/01/2026, 10:00 AM" (date and time of its start) |
| the dated collection, paused or complete | the same, followed by "(paused)" or "(complete)" |
| each trophy, in the order of their start | "Trophy: 01/01/2026, 08:00 AM to 01/04/2026, 01:30 PM (3 d 5 h)": its start, its end, its duration in days and hours |

- The list is always shown. It holds the global collection alone when there is nothing else, or when the dated collections are turned off.
- An unreadable dated collection is not in the list: it cannot be shown.
- The list comes back to the global collection when the game mode shown changes, and when the collection chosen is gone.

#### Buttons

| Button | Kind | When |
|---|---|---|
| "New dated collection" | text button, `small` | the mode has no dated collection. The button is absent while the dated collections are turned off or not read |
| "Delete the dated collection" | `danger`, `small`: it removes something | always. It is disabled when it does not apply (below) |

"Delete the dated collection" is disabled in these cases:

| Case | Line |
|---|---|
| the dated collection is in progress or paused, and another collection is shown | "To delete the dated collection, show it first." |
| no dated collection | "There is no dated collection to delete." |
| the dated collection is complete: the next scan makes it a trophy | "A complete dated collection cannot be deleted." |
| the dated collections are turned off | "The dated collections are turned off in the settings." |
| the dated collection is not read | "The dated collection has not been read." |

- An unreadable dated collection is not in the list. Its deletion works whatever the collection shown.
- While a start or a deletion runs, both buttons are disabled.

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

#### Outcome of an action on a dated collection

- **Start**: the list shows the new dated collection at once.
- **Deletion**: a toast gives the finds lost, then the full path where the file was set aside. The toast stays until the user closes it (section 9). The tab shows the global collection.
- **Refusal**: the message of the backend stays under the buttons, until the next action or a change of the game mode shown. The tab then reads the dated collection, the trophies and the collection shown again. The list and the buttons follow this new read. So they show what the refusal reveals.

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
  - The **detailed** drawing (`favicon.svg`) serves the logo of the header (30 px), the About window (64 px) and the `.ico` from 48 px.
  - A **simplified** drawing serves the small sizes: the browser tab, the notification area and the `.ico` at 16, 24 and 32 px.
  - The simplified drawing has flat-colour flames and one tracing per size, aligned on the pixels. The detailed one would blur at these sizes.
- **Status icons** of an item (ethereal, sockets, skill tab, resistances with their %, the main stats of a charm…): small coloured pictograms with a value. The backend says which statistics (`DescribedItem.badges`). `itemBadges.ts` holds one drawing per statistic.
- **Class portraits** on the cards and the sheets, with the class abbreviation when there is no image.
- **The picture of the gold** (`assets/gold.png`): the gold button of the game, 20 px, before the gold of a character or of a shared stash (`GoldLine`, section 6).
- **Quest icons** *(quests and waypoints)*: the game's quest-log icons (`assets/quests/<id>.png`, from diablo2.io).
  - 36 px before the name of each quest in the Quests tab;
  - 64 px in the detail of a chosen quest (right column);
  - no image for an unknown quest.

### Accessibility of icons

- Decorative icons are `aria-hidden`.
- An icon-only button always has a `title` and an `aria-label`.

## 9. Dialogs, menus and messages

### Dialogs

Every dialog opens in the shared window `PopWindow` (section 7.6): a veil, then a square framed window with its title strip, its content and its foot. The title strip has the ornament band of a window of a page. The content and the foot stay plain.

| Dialog | `z-index` | Notes |
|---|---|---|
| `DialogHost`: confirmation, alert, prompt | 100 | above the other windows, whatever the order in which they opened |
| Settings | 90 | under them |
| *(item move)* "Move to…" | 90 | under them, so that the alert of a running game shows above it |
| Restore of a backup of the collection | 90 | under them, so that its confirmation shows above it |
| Sheet of a backup character | 90 | under them, so that the confirmation of a restore shows above it. It has no title strip and no foot |
| Import of the data | 90 | inside the Settings window, above it. Escape and a press on its veil close it alone |

**Stacked windows.** Two windows can be open at once: a question over "Move to…", the import of the data over the Settings.

- Only the window on top answers the keyboard.
- Escape closes the window on top only. The sheet of a backup character first closes what is open in it.
- A press on the veil of a window closes that window.

### Keyboard and screen reader in a window

`PopWindow` gives every dialog the same behaviour. The focus rules are in `focusTrap.ts`.

| Aspect | Behaviour |
|---|---|
| role | `role="dialog"` and `aria-modal="true"`. An alert has `role="alertdialog"` |
| name | the title of the strip names the window (`aria-labelledby`). A question has no strip: its first line names it (`aria-label`). The sheet of a backup character has no strip either: the name of the character and the day of the backup name it |
| focus at opening | the element of the content marked for it takes the focus (below). Without such an element, the window itself takes it |
| no outline on the window | the window that took the focus by itself shows no outline. A button or a field that has the focus keeps its gold outline |
| Tab kept inside | Tab and Shift+Tab stay in the window on top. From its last element, Tab goes to its first one. When the focus was lost outside the window, Tab brings it back inside |
| focus given back | at closing, the focus goes back to the element that had it before the window opened |
| the opener is gone | when that element is gone or disabled, the focus goes to the window underneath |
| press on the veil | it closes the window. The focus still goes back to the opener |
| opening | the focus moves without scrolling the content |

The element marked to take the focus at opening:

| Window | Element |
|---|---|
| About | "Close" |
| restore of a backup of the collection | "Close" |
| import of the data | Cancel |
| question | the confirm button |
| prompt | its field, whose text is selected |

The Settings window, "Move to…" and the sheet of a backup character take the focus when they open, so Escape works at once. Escape closes "Move to…". It closes the sheet when no item card and no pinned detail is open in it. It also closes the Settings window. When changes are not saved, a question comes first.

### Toasts

A toast is the message of the last action.

- At the bottom right (`z-index: 200`, 440 px at most). They fade in 0.2 s.
- **Look**: every toast has the same dark look, whatever its kind. It is the look of what floats (section 3): a near-black background, corners of 12 px, a deep shadow. Its hairline is the full `--gold`.
- **A failure** is told by its text alone: it is red (`.error-text`). No toast has a coloured background.
- How long they stay:

  | Toast | Stays |
  |---|---|
  | a toast, by default | 4.5 s |
  | error | 7 s |
  | a drop of the Transfer tab that can be undone | 10 s |
  | some information toasts | their own time, for example 2 s after a reload of the saves |
  | success of a restore of a backup of the collection (section 7.13) | until the user closes it |
  | success of an import of the data (section 7.6) | until the user closes it |
  | success of the deletion of a dated collection (section 7.14) | until the user closes it |

- *(favourite lists)* A toast can offer an action. It is a small framed button after its text. In the Favourites sub-tab, the ✕ of an item found gives a toast with "Undo". Unticking a list in the menu of a star gives no toast. The button disappears with the toast, after 4.5 s.
- *(item move)* The toast of a drop in the Transfer tab has the same "Undo" button. It stays 10 s. The user needs time to look at the result.
  - Any newer toast replaces it. At most one "Undo" of a move is shown.
  - The toast of the undo itself has no button.
  - The toast of a hidden item taken out of a shared stash has no button either. It stays 4.5 s.
  - A refused undo looks like a refused drop (section 7.8).
- A toast that stays until closed can be long, with full paths. The user needs time to read it.
- Its close button is an icon-only ✕ (`ghost`), at the top right of the toast. Its accessible name is "Close the message". It is a real button, reached with Tab.
- A long path wraps inside the toast.
- *(favourite lists)* An action on several items gives **one** toast. Such actions are "Put in the buffer" of the favourites panel and "Add to a list…" of the pick bar.
  - The toast sums up the fate of each item.
  - It has one sentence per outcome that names items: "Put in the buffer: …", "Already in the buffer: …", "Not found: …"…
  - In the Favourites sub-tab, "Put in the buffer" gives no toast. The same sentences stay in the window of the list (section 7.8).

### Text of the messages

- **Error text**: always the global class `.error-text` (`--error`). Never a local red ([`ENF-06`](../functional/functional-specification.md#enf-06)).
- **Warnings** stay yellow (`--warn`).
- **A read failure of a panel** is a lasting error line in that panel.
- **Messages from the backend** are shown as received: they are already in the interface language.
- *(item move)* **Notices of the buffer** (removed or unverified references): one line each, yellow text, kept until closed by their ✕.

**Where the error text is used.**

- The class `.error-text` is used by:
  - the failed rows of the histories;
  - the sheet read errors;
  - the view that could not be loaded;
  - the invalid mule regex;
  - the git repository line in error;
  - the refusal of the start of a collection;
  - the refusal of a file to import or of an import;
  - the reason of a refused drop, and the ✕ of its message.
- The "unreadable" status of the scans also uses `var(--error)`.
- Examples of yellow warnings: the "folder not found" banner, the "partial" badge, an imported collection that holds fewer finds than the current one.

## 10. Interaction patterns

### Keyboard

- ↑ / ↓ walk through the items of a sheet and the rows of the Items tab, bounded to the first and the last.
- In the Items tab, an arrow that arrives on a closed group of copies opens it. The group closes when an arrow leaves it. A group opened by a click stays open. The arrows only undo what they did.
- The selected row is brought into view without animation (`scrollIntoView({ block: 'nearest' })`), so as to keep up with key repeat.
- A click does not scroll the list.
- Arrows typed in a native list are left to it.
- In the Items tab, ✕ of the card gives the focus back to the row of the item. The arrows go on from it.
- In the Items tab, a click on the banner of a group can leave no item chosen. The arrows then go on from this group.
- In the Items tab of a sheet, a click on the title of a place never changes the chosen item. The arrows go on from this place in two cases:
  - no item is chosen;
  - the click closes the place of the chosen item.
- In the menu of the favourite lists, the arrows do nothing, and the list behind does not move.
- In the overlay, the arrows and Enter act in the list of the copies while it is open. The keyboard stays in the search field. The arrows stop at the first and at the last copy, like in the search. Escape closes this list first, then folds the overlay.
- **Escape closes what is on top first.** Each press does one step:
  1. the window that has the focus, or the open menu or list, with or without the focus;
  2. the text of the search field that has the focus. The field empties. Nothing closes;
  3. on the sheet of a character, of the shared stash or of a backup, everything open in the sheet at once;
  4. the sheet of a character, like its ✕ ([`EF-PERS-05`](../functional/functional-specification.md#ef-pers-05)).
- Step 3 closes every item card, floating or docked, even pinned. It also closes the pinned detail of a value. The item is no longer selected.
- The sheet of a backup character is in a window. Steps 2 and 3 come before the closing of this window.
- In the Items tab of the application, Escape closes the docked card, like its ✕. The row of the item takes the focus. When the item has no row, the list takes it.
- In the Transfer and Collection tabs, Escape closes one floating card at a time, the one focused last.
- A window that has lost the focus does not close with Escape. While it is open, all that is under it stays open too: menus, lists, floating cards and the sheet.
- A toast does not listen to Escape. With the focus on a button of a toast, the order stays the same.
- The mouse alone can open the detail of a value. Escape does not count this detail as open. The key goes to the next thing to close.
- Escape never closes the sheet of the shared stash. This sheet has no ✕. The user leaves it by another location of the left column.
- Step 2 is the same on every tab: Characters, Items, Collection, Transfer and Backups.

### Multiple selection of characters

- Checkboxes.
- Shift+click for a range.
- "Select all" / "Unselect all" are always present, and disabled when they would do nothing.

### Checkboxes shown on hover

The Gmail / Google Photos pattern. It applies to the checkboxes of the character cards and rows, and of the item rows of the character and stash sheets.

| Situation | Checkbox |
|---|---|
| at rest | invisible: opacity 0, transition 0.1 s. Still in the layout and the tab order, never removed |
| its card or row is hovered | appears |
| Tab reaches the box itself | appears |
| the focus is on another part of its row | stays invisible |
| the box was clicked, then unticked, and the pointer has left the row | invisible, even if the box still has the focus |
| one box of the list is ticked | every box of the list stays visible |

Global rules of `style.css`:

| Class | Put on |
|---|---|
| `.hover-check` | the box |
| `.hover-check-host` | the card or row that reveals it on `:hover` |
| `.checking` | the list, while something is ticked |

The box also shows on its own `:focus-visible`, but only when Tab moved the focus last. After any key, the browser applies `:focus-visible` to a box focused with the mouse too. So `lastInput.ts` puts the attribute `data-pointer-focus` on the page at each press of the pointer. It removes it at each Tab. The box does not show on its focus while the page has this attribute.

Clicks:

- **Ctrl+click** on a card or a pickable row ticks or unticks it, without opening it.
- **Shift+click** on a card or a row of a character extends the range.

### Navigation

Every owner name is a link (`OwnerLink`). It has a permanent 1 px underline, in `--gold-deep`. On hover and keyboard focus, the text and the underline turn `--gold`. The place that follows the name is underlined only then. The link opens the sheet, selects the item, and expands its group or tab.

### Drag and drop

- Characters onto a folder of the left menu (archive).
- *(item move)* Items:
  - between the grids and slots of the Transfer tab;
  - from and to the buffer panel;
  - inside the "Move to…" preview.
- The footprint (section 4) shows where the item would land before the drop.
- The server preview checks the drop. A refused drop, or one with warnings, moves nothing. The reason is shown at the top of the window of the owner that refused it. A refusal of the buffer is shown above the windows.
- An item dragged over a tab of a shared stash opens this tab.

### Floating card moved by its band

The floating card of an item can be moved, so that it never hides what the user looks at. `useDraggableCard` of `draggableCard.ts` holds the behaviour. It applies to:

- the cards of the Overview, Character and Mercenary tabs of the character sheet;
- the cards of the Overview of the stash sheet;
- the cards of the collection wall;
- the cards of Transfer › Move;
- the cards of Transfer › Favourites.

**On every screen:**

- **By its band.** The user presses the top band of the card and drags. The band shows a grip of six dots and the move cursor (section 7.9). A link or a button of the band keeps its click.
- **It stops at the edges.** The card stays inside the window. It also stops at the edges of its sheet, of its sub-tab or of the wall, which would cut it there. So its band never slides under the header.
- **The band stays in reach.** For a card taller than its room, the left and top edges win: the band stays in view.
- **It keeps the place** where the user moved it. When the window gets smaller, or the card taller, the card comes back inside. A card that still fits does not move.
- **The distance is exact on a zoomed page**: the card follows the pointer at every zoom step (section 3).
- **Pointer only.** The card has no keyboard way to be moved.

**On the character sheet** (Overview, Character and Mercenary tabs), a click on an item opens its card. A click on the name of an item opens its card too. These names are in the detail of a value and in the auras of the mercenary. On the Overview of the stash sheet, a click on an item opens its card in the same way. `useFloatingCards` of `floatingCards.ts` holds the behaviour ([`EF-PERS-12`](../functional/functional-specification.md#ef-pers-12)).

| Gesture | Effect |
|---|---|
| click on another item | its card replaces the card without a pin. It opens beside its own grid or doll |
| the pin of the band | the card stays open. The next item clicked opens another card |
| the fold button of the band | folds the card. The folded card is described in section 7.9. The same button unfolds it |
| click on an item whose card is open | the card comes to the front, where it is |
| click, or keyboard focus, in a card | the card comes to the front |
| ✕ of the band | closes the card, even pinned |
| Escape | closes every card, even pinned. It closes no card while another window is open |
| click outside the cards | closes the cards without a pin. A click on a tab of the sheet closes none |

- Escape first empties a search field that has the focus and holds a text.
- The move of a replaced card is forgotten.
- On another tab of the sheet, each open card finds a new place, unless the user has moved it:
  - beside the grid or the doll that holds its item;
  - beside the whole layout, when the tab does not draw the item;
  - beside the tab, when it has no layout (Character and Mercenary tabs of a mule).
- At most 10 cards are open. The next one closes the oldest, even pinned. The number is changed [in the settings file only](configuration.md#number-of-floating-cards).
- A card takes the keyboard focus when it opens. When it closes, it gives the focus back to the item in the layout.
- After a scan, the cards of the items still there stay as they were. A folded card stays folded.
- A card that the user has not moved goes up when its content grows past the bottom. It goes up just enough to show this content.
- A card taller than its room starts at the top, never above the tab bar. It then passes the bottom. The card of a favourite in Transfer › Move scrolls instead (below).

**In Transfer › Move**, the hover of an item opens its card ([`EF-DEP-04`](../functional/functional-specification.md#ef-dep-04)). The gestures are those of the character sheet. The differences are:

- a click picks the item. So the hover opens the card, not the click;
- a card opened by a hover takes the focus only when its tile had it;
- the card closes by itself once the pointer has been off the item and off the card for 0.5 second;
- a pinned card does not close by itself. A card also stays while its item or its content has the keyboard focus;
- the gold mark of the item goes away with its card, however the card closes. When another card is still open, the item of that card gets the mark;
- a picked or ticked item keeps its gold frame and its tick without a card;
- Escape closes one card at a time, the one focused last;
- a resize, a message above the grids, another stash tab or a change of the buffer can move the grid or the tile. The card then stays beside it and inside the window. The card of a favourite stays above the Favourites panel. A card moved by the user keeps its place;
- a card is never taller than the sub-tab. A tall card scrolls inside itself (section 7.9);
- the card of the item hovered may already be open. It then comes to the front, without the focus;
- for an item of the buffer, the card opens beside its tile;
- for an item of the Favourites panel, the card opens 10 px above the panel, level with the left side of its tile. It does not cover the panel, unless the user moves it. So a click reaches the next tile and the buttons of the strip;
- the card of a favourite is never taller than the space above the panel. When it needs more, its blocks shrink and scroll. With very little space, its band is short (section 7.9);
- the start of a drag closes the card without a pin. It does not come back;
- an item just moved does not open its card the first time the pointer is on it. This also holds when the item arrives beside the pointer. The card opens again once the pointer has left the item and come back, or has been on another item;
- the cards of the sub-tab are counted apart.

**In Transfer › Favourites**, the hover of a row opens the card of its item ([`EF-FAV-02`](../functional/functional-specification.md#ef-fav-02)). The gestures are those of Move. The differences are:

- the card opens beside its row;
- the scroll of a window closes the card without a pin, since its row goes away;
- the hover of an item not found closes this card too;
- a click on a result adds it to the list. It does not close the cards.

**On the collection wall**, a click on a tile that is a button opens the card of the entry ([`EF-COL-07`](../functional/functional-specification.md#ef-col-07)). The gestures are those of the character sheet. The differences are:

- the card opens beside its tile, not beside a grid;
- it scrolls with its tile;
- a resize, a fold, the filter or the search can move the tiles. The card then stays beside its tile, unless the user has moved the card;
- a click on a last find opens a card too;
- Escape closes one card at a time, the one focused last;
- the cards of the wall and those of the character sheet are counted apart.

### Favourite lists

*(favourite lists)*

| Action | Effect |
|---|---|
| ★ of a row | opens the menu of the lists |
| a line of this menu | adds the item to the list, or removes it. The menu closes |
| the field of this menu | creates a list and adds the item to it. The menu closes |
| "Manage the lists" of this menu | opens the Favourites sub-tab on the lists of the item. The menu closes |
| the name of a list, under an item card | opens the Favourites sub-tab on this list, among the lists of the item |
| ✕ of an item found | removes it from the list at once. "Undo" of the toast puts it back at its place |
| "Remove from the list" of an item not found | asks for a confirmation, since nothing can put the item back |
| "Add to a list…" | adds the picked items to one list |

| Failure | Shown as |
|---|---|
| a refusal of a row or of the pick bar | an error toast |
| a refused addition from "Add items" | an error toast |
| a refused "Undo", when its list is not on the screen | an error toast |
| another refusal in the Favourites sub-tab, or in the panel | a lasting error line in its window ([`EF-FAV-02`](../functional/functional-specification.md#ef-fav-02), [`EF-FAV-04`](../functional/functional-specification.md#ef-fav-04)) |
| a failure to read the lists | an error toast only |

### Picking

*(item move)*

- A checkbox per movable row.
- A click on a tile of the Transfer tab picks or unpicks it. A picked tile has the gold frame and its tick (section 4).
- On the sheets, the selection bar (count, "Unselect all", "Move to…") appears as soon as one item is picked. In the Transfer tab, it is always in place.

### "Move to…" preview

*(item move)*

- Instead of text, the preview draws the chosen place with the items already there. The arriving items are outlined in cyan, placed one after the other.
- An arriving item can be dragged to another cell or slot. So can an item already there: this is a rearrangement, moved only on "Move".
- Text remains only for warnings and refusals, each under the greyed tile of its item.
- The items without a warning or a refusal are moved, even when others cannot be. A yellow warning first names what will and will not be moved.
- The items of the series are tiles that a click includes or excludes. All are included at first. The preview follows the included ones only.

### Periodic refresh

- The state and the current page of a history refresh every 5 s while their tab is shown. In the Backups tab, two parts are updated when a backup ends: the result under "Back up now" and the list of the dated backups.
- A form being typed is never overwritten.

## 11. Accessibility (`ENF-06`)

- Keyboard navigation in the lists.
- Keyboard-operable lists and menus.
- Visible gold focus. The main button shows it inside its frame.
- Secondary text and faint text at 7:1 at least on every panel. The pairs under 7:1 are listed with their reason ([Contrast of the texts](#contrast-of-the-texts)).
- Error text contrast of 5.65:1 at least on the backgrounds of the palette, 6.68:1 on the windows.
- Windows that open over the page: a dialog role, a name, the focus kept inside and given back (section 9).
- `role="tab"` and `aria-selected` on the tabs.
- `aria-pressed` on the open view of a view selector and on a picked tile.
- `title` and `aria-label` on icon-only buttons.
- `aria-pressed` on toggles (the buffer button).
- A real checkbox inside the clickable tile of each item of "Move to…".
- `aria-live` on the toasts.
- The application name stays readable by a screen reader when the header hides it.
- The page grows with the screen, text included (section 3).
