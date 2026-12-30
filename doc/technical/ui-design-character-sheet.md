# Interface design: character sheet

[← Index](../../llm.md)

The visual and interaction design of the character sheet. It is section 7.3 of [ui-design.md](ui-design.md), which holds the palette, the buttons and the other screens. Its components are described in [frontend-character-sheet.md](frontend-character-sheet.md).

## Contents

- [7.3 Character sheet (`CharacterDetail`, `CharacterLayout`, `EquipmentDoll`, `ItemGrid`, `FreeSpacePanel`)](#73-character-sheet-characterdetail-characterlayout-equipmentdoll-itemgrid-freespacepanel)
  - [Frames of the character sheet](#frames-of-the-character-sheet)
  - [Fonts of the character sheet](#fonts-of-the-character-sheet)
  - [Header of the character sheet](#header-of-the-character-sheet)
  - [Carry-limit warnings](#carry-limit-warnings)
  - [Free-space strip (`FreeSpacePanel`)](#free-space-strip-freespacepanel)
  - [Body of the character sheet](#body-of-the-character-sheet)
  - [Tabs](#tabs)
  - [Bar under the tabs](#bar-under-the-tabs)
  - [Legends of the sheet](#legends-of-the-sheet)
  - [Help sentences of the sheet](#help-sentences-of-the-sheet)
  - [Layout panels](#layout-panels)
  - [Summary of the Overview](#summary-of-the-overview)
  - [Item list](#item-list)
  - [Character tab](#character-tab)
  - [Wearer blocks](#wearer-blocks)
  - [Mercenary card](#mercenary-card)
  - [Defense, attack rating and damage](#defense-attack-rating-and-damage)
  - [Statistics](#statistics)
  - [Skills of the buttons](#skills-of-the-buttons)
  - [Choice of the auras](#choice-of-the-auras)
  - [Choice of the active skills](#choice-of-the-active-skills)
  - [Detail of a value](#detail-of-a-value)
  - [Auras of the mercenary](#auras-of-the-mercenary)
  - [Skills tab](#skills-tab)
  - [A skill in a tree](#a-skill-in-a-tree)
  - [Skills from items](#skills-from-items)
  - [Chosen skill](#chosen-skill)
  - [Quests tab](#quests-tab)
  - [Side window of the Quests tab](#side-window-of-the-quests-tab)
  - [Side window of the Skills tab](#side-window-of-the-skills-tab)
  - [Floating cards of the sheet](#floating-cards-of-the-sheet)
  - [Docked card of the Items tab](#docked-card-of-the-items-tab)

## 7.3 Character sheet (`CharacterDetail`, `CharacterLayout`, `EquipmentDoll`, `ItemGrid`, `FreeSpacePanel`)

The sheet is a column of the drawer height (padding 16 × 18, gap 10). In a window 1200 px wide or less, its side padding is 10 px. Top → bottom:

1. **Header** (below).
2. The partial-read error line (`.error-text`), when the save was read partially. Then the **carry-limit warnings** (below).
3. **Modification line** (12 px, faint): "modified {date}" / « modifié le {date} ». The names of the files are in its tooltip.
4. **Tab bar**, across the whole sheet (see "Tabs" below).
5. **Bar under the tabs**, on some tabs: the filter, the experience, the choice of the weapon set (see "Bar under the tabs" below).
6. **Body** (below): the tab shown and, on some tabs, a side window at its right.

The free-space strip is in the **Overview** tab.

### Frames of the character sheet

The sheet has four kinds of frames. Corners are square everywhere (`--radius` is 0). Only what floats over the page is rounded.

| Frame | Where | Look |
|---|---|---|
| window | around the whole sheet: the drawer of the Characters tab, and the window over the Backups tab that holds the sheet of a backup | the gold frame of the windows (`.window` of a page, `PopWindow` over the page, [ui-design.md](ui-design.md)) |
| block (`.panel`) | the summary of the Overview, statistics columns, Skills block, skill trees, skills from items, blocks of the acts, panels of the side window | a gold strip on its top edge, no visible border, a dark veil that fades towards the bottom ([ui-design.md, Panels](ui-design.md#panels)) |
| block inside a block (`.panel .panel`) | the cards of the Skills block | a 1 px `--border` border, a darker background, no gold strip |
| recessed grid | inventory, cube, personal stash, slots of the dolls | no box: a title above a dark well (see "Layout panels") |

The blocks of the item card have their own frame (see "Docked card of the Items tab").

**Title of a block or of a grid** (`.panel-title`):

- the display font, 12.5 px, `--gold`, letter spacing 0.1em, 6 px below;
- a count in parentheses after it is in the body font, faint.

### Fonts of the character sheet

The sheet uses the two fonts of the application: the display font (`--display`, Cinzel) and the body font (`--body`, Source Sans 3).

| In the display font | Where |
|---|---|
| the name of the character | header of the sheet |
| the labels of the tabs | tab bar |
| the titles of the blocks and of the grids | every tab |
| the titles of the groups of the item list | Items tab |
| the act titles | Quests and Waypoints tab |
| the name of the mercenary | mercenary card |
| the name of a skill, of an aura or of a quest | its detail in the side window |
| the small titles of the side window: a difficulty, "Level composition" | Skills and Quests tabs |
| the headers of the item card: the name of a set, "Copies", "Favourite lists" | docked card, floating cards |

Everything else is in the body font:

- the names of items in the list, on the card and in the copies;
- the names of skills in the trees;
- the names of quests and of waypoints;
- the values and the labels.

### Header of the character sheet

Left → right, aligned to the top, gap 14:

1. **Class portrait**, 76 px: square, 2 px border in the class colour, shadow. When there is no image, the abbreviation at 26 px.
2. **Title block** (takes the rest), top → bottom:
   - the name (h2, 22 px, class colour, display font, letter spacing 0.04em);
   - "class · level · game version" (muted);
   - a line of state badges, gap 6, wrapping, 8 px above. In order: mule, dead, ladder, "Archived in {folder}" / « Archivé dans {folder} », then the badge of a character present in several folders;
   - the two **gold lines** (character, personal stash), on their own line, 6 px under the badges.
3. On an archived character, the **button that puts it back in play** ("Back to active characters" / « Remettre dans les personnages actifs »):
   - the button is the same for a mule;
   - a framed `primary` button, aligned to the top like the rest, visible on every tab;
   - it starts with the crossed arrows of the entry "Active characters" ([Rules](ui-design.md#rules));
   - it takes at most 40 % of the header width, plus the 25 px of its icon and of the gap after it. In a narrow sheet, its label wraps onto two lines rather than squeezing the name and the badges;
   - absent on an active character and on the read-only sheet of a backup.

   The read-only sheet of a backup adds to this header the day of the backup and the mark "Read only" after the state badges, the button "Restore" at this place, and the result of a restore in a band under the header ([ui-design.md, section 7.7](ui-design.md#sheet-of-a-backup-character)).
4. On a hardcore character, the **hardcore banner**: 26 × 37 px, with the drawing and colours of section 7.2. It hangs from the top edge of the sheet, just before ✕.
5. ✕ (`ghost`) at the top right.

**Gold line** (`GoldLine`). One line per place where the character keeps gold. Left → right:

1. the picture of the gold, 20 px. It is the gold button of the game. Its text for screen readers is "Gold" / « Or »;
2. the place: "Character:" / « Personnage : », or "Personal stash:" / « Coffre personnel : »;
3. the amount, semi-bold, in `--gold-pale`.

The line is a small box: 1 px `--border` border, `--panel-2` background, padding 1 × 8, 13 px, muted, never wrapped.

### Carry-limit warnings

*(item move)* `CarryConflicts`, `p.carry-conflict`.

- One line per game "carry1" group held several times in the inventory. A "carry1" group is the value of the `carry1` column of the game table `uniqueitems.txt`. The game lets a character carry only one unique of the same group.
- Warning yellow `--warn`, a 3 px bar of the same yellow on the left, padding-left 10, like the partial-move warning of "Move to…".
- Nothing when there is no conflict.

### Free-space strip (`FreeSpacePanel`)

On the character sheet, for mules only: in the **Overview** tab, above the grids. In the Transfer tab, for every character: above its grids, without the frame, and with the help line on one side only ([ui-design.md, Owner window](ui-design.md#owner-window)). The list below describes the strip of the sheet.

- Full width, in a 1 px `--border` border on a `--panel-2` background, padding 8 × 10, 13 px.
- First wrapping line: "N free cells of M" in bold, then "Inventory a / b · Stash c / d" (muted).
- Second wrapping line: "Room left for:" / « Place pour : », followed by one entry per item size (gap 12, 12 px). An entry shows:
  - the size drawn cell by cell (5 px cells);
  - "w×h";
  - the count in bold.
- Then a **help line**, always visible (12.5 px, muted): "How many more items of each size still fit. Hover a size to see where."
- A size that fits nowhere is at 45 % opacity.
- Hovering or focusing a size draws its free spots in the grids. The size itself turns to the green of the spots (`--spot-line`).
- A free spot has a thick dashed outline (2 px, `--spot-line`) over a very light fill (`--spot-bg`). The grid stays visible underneath ([ui-design.md, section 4](ui-design.md#states-of-an-item)).

### Body of the character sheet

A grid under the tab bar, or under the bar of the tab when there is one.

| Tab | Side window | Card of an item |
|---|---|---|
| Overview, Character | none | floats over the tab |
| Mercenary | the auras, when the mercenary has some | floats over the tab |
| Skills | the summary, or the chosen skill | none |
| Quests and Waypoints | the summary, or the chosen quest | none |
| Items | none | docked at the right of the list |

- Without a side window, the tab takes the whole width at every size. No room is kept for a card. An open card covers what is beside its item.
- With a side window, the width of the sheet chooses the columns:

| Width of the sheet | Body |
|---|---|
| 800 px or more | two columns: the **tab shown** on the left, the side window on the right |
| under 800 px, or under 1000 px on the Skills tab | one column, over the full width: the tab shown, then the side window, 14 px under it |

- The width of the sheet is measured inside its padding, as for the tabs.
- In the drawer of the Characters tab, the sheet is 800 px wide in a window of about 1382 px.
- On the Skills tab, the limit is 1000 px. The side window stays at the side only when the columns of the trees have 76 px. In the drawer, it takes a window of about 1582 px.
- The sheet of a backup is as wide as its window over the Backups tab, 900 px at most. It is in two columns at that width, except on the Skills tab.
- 800 px is also the width under which the tabs take their small size.

**The two columns:**

| Element | Width |
|---|---|
| the tab | all the width the side window leaves |
| the side window | **250 px**, in every window, when it is at the side |
| the gap, on the Skills tab | 16 px: the trees take the room |
| the gap, on the other tabs | 32 px. The sheet of a backup has 14 px in a window of 1200 px or less |

In the side window, a long name of a source goes on two lines.

**The tab** holds, top → bottom, gap 10:

1. the `MoveSelectionBar` (the bar of the picked items), whatever the tab;
2. the panel of the tab shown.

While the sheet of another character is read, every tab shows "Loading…". The Items tab shows it in its list, under the filter. When the same character is read again, the tab stays shown until the new data arrives, then changes in place.

**The side window:**

| | Body in two columns | Body in one column |
|---|---|---|
| place | its top is level with the top of the tab | under the tab, over the full width |
| height | the whole height of the body | the height of its content |
| content | sticky. It scrolls inside itself when it is longer than the window | not sticky, scrolls with the sheet |

In one column, the side window may be out of view, under a long tab. The choice of a skill or of a quest then scrolls the sheet smoothly to its detail, no further than needed. The sheet does not move in two cases:

- the whole detail is already visible;
- the user removes the choice.

The choice of an aura does not scroll the sheet: the auras are already in the side window.

**What scrolls:**

- On the Items tab, only the list and the card scroll, each on its own. The header, the tabs and the filter stay in view.
- In a very low window, the list of the Items tab keeps 300 px (`--list-min-height`). The whole sheet then scrolls.
- On the other tabs, the whole sheet scrolls.

### Tabs

The tab bar goes across the whole sheet. It sits under the modification line and above the body. Roles `role="tablist"` / `tab` / `tabpanel`.

**Look of the bar** (`.subtabs`). It is the look of the tabs of the application header, described in [ui-design.md](ui-design.md):

- plain text in the display font, muted, with no slab behind it;
- a tab turns `--gold-pale` when hovered;
- the open tab is `--gold-pale`. A 2 px gold line runs under it, with a blue gem set in gold in its middle;
- a divider runs under the whole bar: a strip of worn gold between two dark lines;
- the bar wraps onto a second line when its tabs do not fit.

**Sizes of the tabs.** The side padding follows the width of the sheet, so that the six French tabs hold on one line from 800 px. The width of the sheet is measured inside its padding.

| Width of the sheet | Letters | Letter spacing | Padding on each side of a tab |
|---|---|---|---|
| 893 px or more | 13.5 px | 0.1em | 12 px |
| from 800 to 893 px | 13.5 px | 0.1em | a twelfth of what the sheet has beyond 749 px: from about 4 to 12 px |
| under 800 px | 12 px | 0.04em | 7 px |

A tab has 6 px of padding above its text and 8 px below.

At the small size, the six tabs need about 540 px in English and 680 px in French. In a window of 1100 px the sheet has 552 px. There, the French tabs take two lines.

| Tab (en / fr) | Absent when | Content |
|---|---|---|
| Overview / Vue d'ensemble | — | free-space strip of a mule, the legend of the marks, the layout, then the summary of the key values |
| Character / Personnage | — | level and experience, doll, statistics |
| Mercenary / Mercenaire | no mercenary | identity card, doll, statistics, auras |
| Skills / Compétences | a mule | skill trees (below) |
| Quests and Waypoints / Quêtes et points de passage | a mule | quests and waypoints (below) |
| Items / Objets | — | filter, item list, card of the chosen item |

- The sheet always opens on **Overview**, also when another character is opened. The tab is not remembered.
- A Mercenary tab that disappears falls back on Overview.
- An item asked for by another view (`focus`) opens the Items tab to show its row.
- The selected item, the weapon set and the text of the filter are shared by the tabs.
- Another character opens on the weapon set it had in hand at the last save.
- The statistics and the layout are not collapsible.

**Overview**, top → bottom:

- the free-space strip of a mule;
- the legend of the marks of a tile (see "Legends of the sheet" below);
- then three columns:
  1. the equipment doll of the character, and the doll of the mercenary right below it (no doll for a mule);
  2. the inventory, with the cube below it;
  3. the personal stash;
- the summary of the key values (see "Summary of the Overview" below).

The three columns sit on one row, with no empty band. They wrap on a narrow window.

A click on an item opens its **floating card** (see "Floating cards of the sheet" below).

**Character**: the legend of the colours, its doll and its statistics. The level and the experience are in the bar under the tabs.

**Mercenary**: its identity card, its doll and its statistics. There is no repeated "Character" / "Mercenary" title: the tab names them.

**Items**:

- the filter, 160 px at least, then the help sentence beside it. The sentence goes under the filter when the list is narrow;
- then the list, which takes the rest of the height;
- the card of the chosen item at the right of both;
- ↑ / ↓ move through the list when the focus is in this tab.

### Bar under the tabs

This bar is a line between the tab bar and the body. It takes the whole width of the sheet. So its controls stay at the same place from one tab to the next. It wraps, with a gap of 8. Its elements are aligned at the bottom.

| Tab | At the left | At the right end |
|---|---|---|
| Overview | "Archive to…" or "Move to…" (`MoveMenu`), then the filter: 220 px, 160 px at least | the choice of the weapon set |
| Character | the level and the experience | the choice of the weapon set |
| Mercenary | nothing | the choice of the weapon set, when an aura can act on the mercenary |
| Skills | the help sentence, on two lines when it is too long | the choice of the weapon set |

The other tabs have no bar. The bar is also absent when it has nothing to show.

**The filter** is a text field. Its placeholder is the same on the Overview and on the Items tab.

- On the Overview, the tiles that do not match are dimmed (see "Layout panels").
- On the Items tab, the list keeps the matching rows.

**The choice of the weapon set** is the shared view selector (`ViewSelector`), in its normal size:

- its name, "Weapon set" / « Jeu d'armes », is written above the buttons (12 px, muted);
- two joined buttons, **I** and **II**, 31 px high. Their tooltips are "Weapon set I" and "Weapon set II";
- the button of the set shown has the `--chosen-bg` background, a `--gold` border and its text in `--gold-pale`;
- it shows even when the second set is empty. It never shows for a mule, nor for a save that cannot be read.

**The level and the experience** are drawn as on the mercenary card, at the same width (460 px at most):

- "Level 90";
- the 6 px bar, with square ends;
- "Experience: 96,746,406 (28%)";
- a full bar and "(max level)" at level 99.

They are absent when the experience is unknown.

### Legends of the sheet

A legend is a line of samples that starts with the word "Legend" (`LegendRow`, [ui-design.md](ui-design.md)). Two tabs have one at their top.

**Overview** (`LayoutLegend`): the marks of a tile. The Overview of the stash sheet has the same legend, without "Requirements not met".

| Sample | Words | On the sheet of a backup |
|---|---|---|
| an 11 px square with the red background of an unusable tile, `--red` border | "Requirements not met" / « Conditions non remplies » | shown |
| ★ in `--gold` | "Favourite" / « Favori » | absent |
| the drawing of the buffer, 13 px, in `--buffer` | "In the buffer" / « Dans le tampon » | absent |
| ⧉ in `--duplicate` | "Duplicate" / « Doublon » | shown |

**Character**: the colours of a value, each on an 11 px square.

| Colour | Words |
|---|---|
| `--blue` | "Raised by items or skills" / « Augmenté par les objets ou les compétences » |
| `--red` | "Lowered by items or skills" / « Diminué par les objets ou les compétences » |
| `--gold` | "At its maximum" / « À son maximum » |

The marks of the quests have their legend in the side window (see "Side window of the Quests tab").

Each legend ends with the help sentence of its tab, at the right end of the line. The sentence goes on the next line when it does not fit.

### Help sentences of the sheet

Each tab says in one line what a click does. The sentence is 12.5 px, in `--muted`. It is near what it explains:

| Tab | Place |
|---|---|
| Overview, Character | at the end of the legend |
| Mercenary | under the card of the mercenary, 10 px above the doll |
| Skills | above the trees, in the bar under the tabs. It explains the blue and the dashed levels |
| Quests and Waypoints | beside the choice of the view |
| Items | beside the filter |

- The Character tab does not repeat the colours: its legend gives them.
- The Mercenary tab has no legend, only the sentence.
- The sentences are in the interface language. Their texts are in [`EF-PERS-05`](../functional/functional-specification.md#ef-pers-05).

### Layout panels

`CharacterLayout`, in the Overview tab, with no collapsible title. The `MoveSelectionBar` *(item move)* is above the tab shown.

**Panels in columns.** Flex, wrapping, aligned to the top. Gap 12 between rows of columns, 16 between columns, 10 px below.

| Where | Column order |
|---|---|
| sheet | [equipment, then the mercenary right below] [inventory, then the Horadric Cube right below] [personal stash] |
| Transfer tab (`movable`) | [equipment, then the mercenary right below] [inventory, then the personal stash, then the Horadric Cube] |

Which panels appear:

| Panel | When |
|---|---|
| equipment, mercenary | on the sheet, never for a mule |
| equipment | in the Transfer tab, never for a mule |
| mercenary | when the character has a mercenary or mercenary items. In the Transfer tab, a mule's mercenary (when it has one) stays alone in the first column |
| cube | only for a non-mule character who owns a Horadric Cube (item code `box`), in the inventory or the personal stash |

**Panels inside a column.** A panel is a title above its grid or its doll, with no box around them. Inside a column the panels stack (gap 12).

- The first panel gives the column its width.
- The following ones take their share of it: `calc(100% × cols / first panel cols)`.
- So the cube (3 columns) has 30 % of the inventory's width, and both have the same cell size.
- The title of the cube is wider than its three cells. It stays on one line and goes past them.

**Cell size.** On the sheet, cells are **34 px at most and 18 px at least**, the same in every column, Layout grids and dolls alike.

- On the sheet, each column starts from nothing (`flex-basis: 0`). It grows in proportion to its number of cell columns (`flex-grow: cols`). Its width stays between `cols × 18` px and `cols × 34` px.
- Past 18 px the columns wrap to the next line.
- Larger cells (64 px) would be too big: they push the item list out of reach.
- In the Transfer tab, the cells go from **24 to 34 px** with the width of the owner window. The columns have a width of `cols` cells, and wrap without shrinking.
- The Overview takes the whole width of the sheet. So its columns reach their 34 px width by themselves.
- The doll of the Character tab and the Skills block under it have a set width of 272 px. They only shrink when the tab is narrower (see "Character tab").
- On the Mercenary tab, the doll and the Skills block share one column (`.equipment-column`). It is 272 px wide at most and shrinks to 204 px, the width of a doll with cells of 34 px. So the statistics stay beside it as long as this doll fits (see "Wearer blocks").

**Panel title.** The title of a grid (`.panel-title`, see "Frames of the character sheet"), followed by the count in parentheses.

**Weapon-set toggle of the doll.** In the Transfer tab, the equipment title carries the **I / II** weapon-set toggle on its right end. The toggle shows even when set II is empty, so that a first weapon can be dropped there. On the sheet, the choice is in the bar under the tabs instead.

- It is the shared view selector (`ViewSelector`) in its low size: two joined buttons, 20 px high, padding 0 × 8, 11 px.
- The button of the set shown has the `--chosen-bg` background, a `--gold` border and its text in `--gold-pale`.
- The group of the two buttons is named "Weapon set" / « Jeu d'armes » for screen readers. Each button has its full name as a tooltip: "Weapon set I", "Weapon set II".
- The buttons carry no count.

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
- Each slot is a recessed well, like a grid:
  - a `--well` background;
  - a 1 px black border;
  - a shadow under its top edge;
  - a 1 px `#3f3933` rim, drawn in the gap between two slots.
- The item tile keeps its inventory size inside the slot (a 1 × 3 weapon in a 2 × 4 hand slot), centred, never larger than the slot.

**Grids** (`ItemGrid`):

| Grid | Size |
|---|---|
| inventory | **10 × 4** |
| cube | **3 × 4** |
| personal stash | **10 × 10** |

- Square cells (`aspect-ratio`), gap 1 px.
- The grid is recessed, with no box around it:
  - a `--well` background, each cell a little lighter in its middle;
  - grid lines in `#2a251f`, drawn by the background;
  - a shadow under the top edge;
  - a 1 px black border, then a rim of three lines around it: black, `#3f3933`, black. The rim is drawn outside the size of the grid.
- Each item is a tile placed at its position and spanning its size.
- A tile has a 1 px border in the colour of the quality of its item. Its background is dark (`rgba(30, 25, 19, 0.85)`), lighter when hovered. In a grid, a rune takes the border of its quality, not the orange of its name.
- The tile picture fits inside: a pictogram is 80 % of the tile, 26 px at most.
- A potion of a character's grid is a tile like the others, with its image. The cells of a potion that is not served stay hatched.
- Hidden potion cells, free spots, the drag footprint and the marks are layered in the same grid (section 4).

**Item shown and items picked.** A tile of a grid or of a doll never has a blue frame.

| State of the tile | Look |
|---|---|
| the item shown (its card is open) | a `--gold` border doubled by a 1 px gold line inside, on a gold background (a gradient from `rgba(120, 92, 40, 0.55)` to `rgba(70, 54, 26, 0.35)`) |
| an item picked for a move | the same gold frame and background, and a tick in its bottom left corner (`PickMark`) |
| an unusable item, shown or picked | the gold frame, on its red background (`--unusable-bg`) |
| an item that the filter of the Overview leaves out | the tile at 22 % opacity. It can still be clicked |

- With several cards open, the item shown is the one of the card focused last.
- The tick is a dark ✓ on an 11 px `--gold-pale` plate.
- The sheet of a backup shows no tick.

Each corner of a tile holds one mark:

| Corner | Mark |
|---|---|
| top left | the mark of a duplicate |
| top right | the buffer mark |
| bottom left | the tick |
| bottom right | the favourite mark |

### Summary of the Overview

`OverviewSummary` is the last block of the Overview tab. It is a `.panel` with its gold strip. It has no title of its own. Screen readers name it "Key values" / « Valeurs clés ». A mule has no summary. A save that cannot be read has none either.

**Place.** The width of the tab chooses it, through a container query:

| Width of the tab | Place of the summary |
|---|---|
| 536 px or more: the three columns hold on one row | under the inventory and the personal stash, at the right of the mercenary. Its edges are those of these two columns |
| under 536 px | under all the grids, over the full width |

- It is 12 px under the longest of the two columns. A long column of dolls does not push it down.
- 536 px is the width of 28 cells of 18 px and two gaps of 16 px.
- The grids keep the sizes they have without the summary. In a low window, the summary can make the sheet scroll. The scroll bar then takes 10 px of the width.
- In a window of 1610 × 900, five lines per part hold without scrolling. More lines make the sheet scroll. So does a line added above the tabs, such as a warning or a badge.

**Parts.** Five parts side by side, each with a `.panel-title` of 11.5 px. A thin `--border` line separates them.

- They hold on one row from about 600 px. Under this width, they wrap.
- The two buttons take most of the free width, for the names of the weapons.
- A part is never narrower than its longest word beside its value.
- A part is 260 px wide at most.
- A row is 17 px high, in 12 px letters. Its name is muted, on the left. Its value is semi-bold, on the right.
- A long name goes on under itself. A value is never cut nor broken.
- The first row of a button is its skill: its name in semi-bold, its level on the right.

**Colours:**

| Value | Colour |
|---|---|
| life, mana, defense | `--blue` when raised, `--red` when lowered, as on the Character tab |
| resistance | `--red` under zero, `--gold` at its maximum, otherwise the colour of the text |
| level of a skill, attack rating | `--blue` when raised |
| damage | the colour of its card in the Skills block |
| speeds, magic items | the colour of the text |

Nothing in it can be clicked. No value is underlined.

### Item list

In the Items tab, under the filter. It scrolls on its own. Its 12 px right padding keeps the scroll bar away from the buffer button.

**Groups** by location:

- Each **group title** is a full-width button. Left → right:
  - a 10 px chevron, turned −90° when collapsed;
  - the upper-case label in the display font: 11.5 px, muted, `--text` when hovered;
  - the count in parentheses, in the body font.
- 12 px between groups.
- The collapsed state is remembered. The belt is collapsed by default, and so is the equipment of a mule.

**Row.** Left → right, gap 4, padding 0 × 4, square corners. Its border is 1 px, transparent on three sides. The bottom side is the line under the row (below):

1. the pick checkbox (16 px, ticked in gold). When the item cannot be picked, an empty 16 px place keeps the rows aligned;
2. the item button. It takes the rest: padding 5 × 8, gap 8, no border nor background of its own. It holds:
   - a 26 px type icon;
   - a text column:
     - the name in its quality colour, in the body font. The marks follow it: the `BufferMark`, *(favourite lists)* the `FavouriteMark` and, for a duplicated identifier, the `DuplicateMark`;
     - under it, at 12 px faint, the base name or category;
   - `ItemBadges` (the status icons), with their words when the list is wide enough (below);
   - the **place** of the item in its group, in a column of 84 px, 12 px faint, right-aligned. It is the name of the slot for a worn item, "column 3, row 2" / « colonne 3, ligne 2 » in a grid. A long place wraps;
3. the `BufferToggle` *(item move)*;
4. *(favourite lists)* the star (`ItemFavourites`), framed like the buffer button.

**Line under a row.** A 1 px `--border` line stands under every row. The last row of a group has it too. The rows of the general Items tab have the same line ([ui-design.md, section 7.5](ui-design.md#75-items-tab-itemsview)). One rule draws both (`.item-line` of `style.css`). The line stays the same on a hovered row and on the row of the shown item.

**Words of the status icons.** The words are those of the general Items tab: "faster cast", "life", "sockets". The width of the rows decides:

| Width of the rows | Status icons |
|---|---|
| under 632 px | without words, on the right of the item, 45 % of its width at most, wrapping |
| 632 px and more | in a column on the right of the name, aligned left in this column. The name keeps 180 px at least |

In this column, the words show from the same widths as in the general Items tab ([ui-design.md, section 7.9](ui-design.md#79-recurring-blocks)): 200 px for one or two icons, 360 px for three or more.

On the character sheet, the words therefore need a wide window. The table gives its smallest width:

| Card of an item | Words of one or two icons | Words of three or more icons |
|---|---|---|
| closed | about 1210 px | about 1400 px |
| open | about 1560 px | about 1750 px |

These widths are measured without the zoom of the page. Two examples:

- At 1440 px, the words show while no card is open.
- At 1920 × 1080, the page is enlarged. With a card open, only the items with one or two icons keep their words.

The sheet of the shared stash uses the same list. It is wider, so its words show in narrower windows. At 1440 px with a card open, only the items with one or two icons keep their words.

**Narrow list.** A list under 454 px has no room for a whole row. This is the case beside the card in a narrow window. The row then changes:

- the status icons are hidden;
- the place goes under the name, aligned with it;
- the buffer button and the star go under the item, on the right.

**States of the row.** The **whole row** carries the states. Checkbox, buffer button and star are inside the highlighted line.

| State | Look |
|---|---|
| hover | `--panel-3` background |
| shown item | a gold highlight over the whole row (a gradient from `rgba(120, 92, 40, 0.42)` to `rgba(70, 54, 26, 0.3)`), and a 2 px `--gold` bar on its left edge |
| picked item | its ticked checkbox, and no other mark |

- On the row of the shown item, the value of every status icon takes `--text`. The pictogram and the border of the icon keep their colour.
- A row never has a blue frame.

### Character tab

The tab holds the legend of the colours, then its blocks. It has no block title: the tab names it.

| Block | Width |
|---|---|
| the doll, with the Skills block under it | 272 px (cells of 34 px) |
| Statistics | 340 px |
| Resistances | 440 px |
| Advanced statistics | 340 px |

- The gaps are 16 px between two blocks and 12 px between two rows.
- A save that cannot be read has no legend and no statistics block. Only the doll stays. The red error line at the top of the sheet says why.
- The width of the tab chooses the rows:

  | Width of the tab | Rows |
  |---|---|
  | 1084 px or more | the doll, Statistics, then Resistances above Advanced statistics |
  | from 796 to 1084 px, as in a window of 1440 px | the doll and Statistics, then Resistances and Advanced statistics |
  | from 628 to 796 px | the doll and Statistics, then Resistances, then Advanced statistics |
  | under 628 px, as in a window of 1100 px | one block per row |

- When the rows are higher than the window, the whole sheet scrolls. There is never a horizontal scroll.
- A mule has neither the doll nor the Skills block.
- The values stay close to their labels, since no block passes its width.

**Exchange of the two weapons.** The button (`WeaponExchange`) stands on the equipment doll, in the free cells between the right hand and the armor. It changes neither the size nor the place of the doll.

| Part | Look |
|---|---|
| button | framed, on the stone plate of a text button. As wide as one cell, in the proportion 7 : 5. In the middle of the height of the right hand. No padding |
| sign | two opposite arrows (⇄), an inline SVG as wide as half the button. It has the colour of the text |
| sign during the simulation | `--gold-bright`. The background and the frame of the button do not change |
| the two weapons during the simulation | each one in the cell of the other, at its own size. A 2 px dashed `--gold` outline lies over the border. A tile that has the keyboard focus shows the outline of the focus instead |
| notice during the simulation | under the doll, above the Skills block. A dark band (34 % black) with a `--gold` bar on its left edge (`--selection-bar`). The word "Simulation." is bold, in `--gold` |

The button is icon-only but framed. It has a `title` and an `aria-label`, which say what the next click does.

**Blocks of statistics**. Each statistics column of the Character and Mercenary tabs is a block (`.panel`, see "Frames of the character sheet").

- Its title is inside the block. It has the panel-title style, like the title above the equipment doll next to it.
- Its width includes the transparent border and the padding of the block.

### Wearer blocks

*(mercenary information)* The Character tab and the Mercenary tab each hold one wearer block. It is made of the doll and the statistics of their wearer. Both tabs have the same blocks, in the same places:

1. the doll, with the Skills block under it;
2. Statistics;
3. Resistances, then Advanced statistics.

The Mercenary tab has the identity card and the help sentence above them. The widths of the blocks of statistics and the gaps are the same on both tabs (see "Character tab" above). A block of statistics is never stretched. It only shrinks when the tab itself is narrower than it.

**The doll of the mercenary** has a width of its own. It is 272 px wide, as on the Character tab. It shrinks to 204 px before another block goes to the next row. The Skills block follows its width.

**Rows by width.** The width of the Mercenary tab chooses its rows. The side window of the auras is not part of this width.

| Width of the tab | Rows |
|---|---|
| 1084 px or more | the doll, Statistics, then Resistances above Advanced statistics |
| from 1016 to 1084 px | the same row, with a narrower doll (204 + 16 + 340 + 16 + 440 = 1016) |
| from 796 to 1016 px | the doll and Statistics, then Resistances and Advanced statistics (440 + 16 + 340 = 796) |
| from 560 to 796 px | the doll and Statistics, then Resistances, then Advanced statistics |
| under 560 px | one block per row (204 + 16 + 340 = 560) |

**Windows with a single row.** In the Characters tab, the width of the browser window decides. The page is enlarged in a large window. It then holds fewer pixels of the sheet:

| Enlargement of the page | Character | Mercenary without auras | Mercenary with the side window of the auras |
|---|---|---|---|
| none | 1676 px or more | 1608 px or more | 1890 px or more, in a window under 900 px high |
| 115% | 1926 px or more | 1848 px or more | 2172 px or more |
| 130% | always | always | 2454 px or more |
| 145% | always | always | 2736 px or more |

The sheet of a backup is 900 px wide at most. It never has a single row, except for a mule without auras.

- The mercenary of a mule has no doll. Its statistics are on a single row from 796 px.
- A mercenary with an item outside its four slots has the full doll of 8 columns (272 px). Its cells shrink when the tab is under 628 px, or between 1016 and 1084 px.
- The CSS rules of these blocks: [frontend-character-sheet.md, Mercenary tab](frontend-character-sheet.md#mercenary-tab).

### Mercenary card

`MercenaryCard`, 460 px wide at most, so that the experience bar stays close to its labels. Top → bottom:

1. **Name** in gold (17 px, display font, letter spacing 0.04em), with the `dead` badge when dead, as on the character header.
2. **"Desert Mercenary · Act 2 · Hell"**: the hire difficulty at its end.
3. **Variant skill**, on one line:
   - its icon: 32 px, square, 1 px `--border` border, centred on the line;
   - the variant name;
   - then the level of that skill with its items: "lvl 20", in `--text`, in `--blue` when the items raise it;
   - the level opens its detail like a statistic (see "Detail of a value"). The left edge of the block is aligned on the left edge of the level. The level sits near the left of the card, so the block extends to the right;
   - the line has no icon when the skill has no image. It is absent without variant nor level.
4. **"Level 94"** (13 px).
5. **Experience bar**, 6 px: square ends, `--panel-2` background, `--border` border, filled in `--gold-dim`. Under it, at 12 px in tabular figures, "Experience: 1,250,000 (50%)". Full bar and "(max level)" at the maximum level.

The statistics of the mercenary, its defense, its attack rating and its damage are under the card (see "Wearer blocks" above).

### Defense, attack rating and damage

*(mercenary information, character statistics)* The character and the mercenary each have a small table without header (`table.stats.combat`). It sits under the main statistics, in the same box. It has the column widths of the statistics.

**Rows:**

- "Defense", with Base and With items (blue when raised).
- "Attack rating", with the same two columns and the same colours.
- **One** "Damage" row, grouped, not separated by type:
  - the total of every type, "min–max", spanning both value columns;
  - in the colour of one of its elements, as the game shows it (see the table below);
  - in the normal text colour with physical damage alone.

**Two weapons.** A character or a mercenary with a usable weapon in each hand has one group of rows per weapon. The weapon of the right hand comes first. A group holds:

- the name of the weapon, on its own row, with 6 px above it. The name is a link, gold when hovered. At rest, it is underlined in `--gold-deep`, like the item names of a detail. A click opens the card of the weapon;
- its "Attack rating" and its "Damage", with labels indented 14 px. They have the columns and the colours above.

These groups replace the single rows of the attack rating and of the damage.

**Values with the skills.** They are in the column "With skills" (see "Statistics" below). The damage has the colour of one of its elements there too. Each of the two values follows its own elements. So the two columns can have different colours.

The colour of a damage follows a fixed order. The first line that applies gives the colour:

| The damage has | Colour | Variable |
|---|---|---|
| poison | green | `--dmg-poison` |
| cold | blue | `--dmg-cold` |
| lightning | yellow | `--dmg-lightning` |
| fire | red | `--dmg-fire` |
| physical damage alone | the normal text colour | `--text` |

The size of each element does not matter. Example: fire 13–46 with lightning 1–30 is yellow. With cold 3–7 added, it is blue.

**Enchant active.** The fire then comes first in this order. So the damage is red, even with poison. The game does the same. This only applies to the damages of a character that count Enchant:

| Damage | Colour with Enchant active |
|---|---|
| the column "With skills" | red |
| the card of a skill that hits with the weapon | red |
| the column "With items" | the order of the table above |
| a spell, the own damage of a skill, the aura of an item | the order of the table above |
| the mercenary, which the Enchant of the character does not reach | the order of the table above |

**Dragon Talon and Dragon Flight.** The damage of these two kicks is physical only. On their card, it has the colour of the normal attack of the same weapon set, as in the game. So it is blue when the normal attack counts cold, and red when it counts an active Enchant. With two weapons, the elements of both count. The detail of the kick keeps the normal text colour, because it only holds physical damage. Dragon Tail follows the general order, with its own elements.

**Vengeance.** Its damage has the colour of the normal attack too, when this attack has an element. So it is yellow when the normal attack counts lightning alone, and red with an active Enchant. When the normal attack is physical only, Vengeance follows the general order, with its own elements. It is then blue. Its detail keeps the colour of each type.

**The defense and the attack rating** open the detail block of the statistics (see "Detail of a value").

**The damage** opens the same block, in two value columns with "Min" and "Max" headers:

- For each type, a section title row. It holds:
  - its name: "Physical damage", "Fire damage", "Poison damage (5 s)". The length of the poison is in its name;
  - its minimum in the Min column;
  - its maximum in the Max column.
- The minimum and the maximum of a title row are in the colour of their type (`--dmg-*`). Those of the physical damage keep the normal text colour.
- Each section lists its source lines under its title. Each line has its minimum and its maximum. The sources depend on the type:
  - physical damage: base, items, set bonuses, strength / dexterity bonus, enhanced damage, mastery and auras;
  - fire, cold and lightning: items, set bonuses, percent of the element, Fire Mastery (fire) or Lightning Mastery (lightning), auras;
  - poison: items, set bonuses, percent of the poison.
- The lines of a type add up exactly to its title row ([Whole points of the parts](../functional/calculation-engine.md#whole-points-of-the-parts)).
- The lines "percent of the element" and "percent of the poison" exist for a character only. The detail of a mercenary never has them.
- The label of the percent of an element is the text of the items. Examples: "% to Fire Skill Damage", "% aux dégâts de Feu".
- In a value with the skills, the physical section also names the mastery and the auras, with their levels. Examples: "Blade Mastery (level 6)", "Might (level 18, mercenary)".
- In a value with the skills, the fire section also names Fire Mastery. The lightning section also names Lightning Mastery. Example: "Fire Mastery (level 11)".
- The line of an aura looks the same under every type. It gives the level and the origin. Example: "Holy Fire (level 5, character)".
- An item that gives several types has a line under each one.
- The title rows are semi-bold.
- The source lines are indented 14 px. The indent shows that they belong to their title.
- The label of a source line is in `--muted`. Its values are in the normal text colour. Two kinds of source have their own colour (see "Detail of a value"):
  - a set bonus: its label and its values are in set green, or in the game's gold;
  - a charm, the Hellfire Torch or Annihilus: only its values have the colour. Its label stays in `--muted`.
- A final Total of every type.

### Statistics

*(character statistics)* The statistics of a wearer are in three blocks of the Character or Mercenary tab. In order: main statistics, resistances, advanced statistics. `StatsPanel` draws the tables of the first two. `AdvancedStats` draws the list of the third one.

- 12.5 px, tabular figures, full width of their column.

**Main statistics table:**

- labels on the left;
- "Base" (muted) and "With items" columns, right-aligned;
- headers 11 px, muted;
- a third column "With skills" / « Avec compétences », only when a skill or an aura changes a value. The value is in this table or in the table of the defense, the attack rating and the damage. A cell without such a value is empty;
- a fixed layout. Each value column takes 27 % of the width. With the third column, the value columns take 19, 22 and 26 %. So the columns line up with those of the table of the defense, the attack rating and the damage;
- the points still to spend, stat and skill, are written once, in the "With items" column. They are `--gold` and semi-bold above 0.

**Resistances table** (6 px above and below):

- one column per difficulty, Normal / Nightmare / Hell (headers 11 px, muted), no difficulty switch;
- the first header says how to read a cell: "with items (base)" / « avec objets (base) »;
- each cell reads "with items (base)", `-48 (-100)`, without the percent sign. The base in parentheses is 11 px and muted;
- padding 2 px on its labels and cells. The narrowest French table is about 227 px, with `-110 (-100)` on a line;
- under each label, on its own line, the maximum resistance, faint, 11 px (`max 75%`). When an aura raises it, the raised maximum is written;
- under a resistance, a row "With skills" / « Avec compétences »:
  - it shows when a skill or an aura changes the resistance in at least one difficulty;
  - it also shows when only the detail changes. Example: the resistance was already at its maximum;
  - the other resistances have no such row;
  - its label is in `--muted`, indented 14 px;
  - its cells give the value alone, without the base;
- the label may wrap, the cells never do. So the table stays readable in a narrow column.

**Advanced statistics list:**

- one line per statistic and parameter, in one column. So each aura, each skill cast at a level and each reanimated monster has its own line. The text of a line is the text of the game;
- 2 px above and below the text, 4 px on its sides;
- the text in `--text`. It is never blue, because a line has no base to compare with;
- after the lines of the items, the lines that a skill or an aura changes or adds. Their title is "With skills" / « Avec compétences », 11 px, in `--muted`, 8 px above. Without such a line, there is no title;
- then the passive skills of a character. Their title is "Passive skills" / « Compétences passives », in the same style. Without any row, there is no title;
- in this group, first the chances of critical strike and of pierce, one row per chance:
  - the text is the text of the game, underlined with muted dots. The row opens its detail;
  - two rows can have the same text. Words in parentheses tell them apart, in `--muted`. For the thrown weapons, they are "(thrown weapons)", not underlined;
  - when two weapons have different chances, each row names its weapon in these parentheses: "(Grief)", "(thrown weapons, Grief)". The name is a link in `--muted`, underlined in `--gold-deep` like in the main statistics. A click opens the card of the weapon, not the detail of the row;
- in this group, then the skills whose effect no other value shows:
  - one row per skill, in `--text`. The name and the level are on the left: "Dodge (level 7)". What the skill gives is on the right: "42% chance";
  - several lines of a skill are one under the other, aligned on the right;
  - when both sides do not fit on the row, the right side goes under the name. It stays aligned on the right;
  - the row of a skill has no detail. It is not underlined and a click does nothing;
- the text of the first two groups and of the chances underlined with muted dots, like any value that has a detail. The whole line opens the detail;
- a long text wraps. There is never a horizontal scroll;
- the box has no scroll of its own. It takes the height of its lines. The whole sheet scrolls;
- a faint `—` when the items give no line.

**Colours of a value:**

| Value | Colour |
|---|---|
| raised by the items, or by the skills | `--blue` |
| lowered by the items or by a skill | `--red` |
| a resistance at its maximum | `--gold`, semi-bold |
| points still to spend | `--gold`, semi-bold |

- For a resistance, the colour never applies to the base in parentheses.
- A value with the skills is compared with the value with the items.
- A resistance at its maximum is gold, even when it is raised or lowered.
- A damage is never blue nor red for being raised or lowered. It has the colour of one of its elements.

### Skills of the buttons

`SelectedSkills`, on the Character and Mercenary tabs. It is a block (`.panel`), 12 px under the doll. It is 272 px wide, less in a narrow tab. It holds one card per skill. The cards are 10 px apart.

| Wearer | Cards |
|---|---|
| a character | "Left", "Right", then one "Aura" per aura of an item with damage around the character |
| a mercenary | "Attack", "Aura" |

The [mockup](../design/selected-skills-mockup/README.md) is its model.

**Card** (`SelectedSkillCard`). A block inside the block: a thin border, a darker background and no gold strip. Its padding is 7 × 8 px. From top to bottom:

1. the head;
2. a sentence in `--muted`, when the values depend on an [active skill](#choice-of-the-active-skills). Its forms are in the table below;
3. the values, 12.5 px, one row per value. The name is at the left, the value at the right;
4. a sentence in `--muted`, for an aura or for a skill without a value.

The sentence above the values has three forms:

| Skill of the card | Sentence |
|---|---|
| Smite, Holy Shield ticked | "With Holy Shield, ticked in “Active skills”." |
| Smite, Holy Shield not ticked | "Without Holy Shield. To count it, tick it in “Active skills”." |
| a skill that a Druid can use in both shapes | "Values with Werewolf. The shape is chosen in “Active skills”." |

**Head of the card.** It holds, in this order:

- the icon, 44 px;
- the name of the card, in `--muted`;
- the name of the skill, in semi-bold;
- the level that the values count. It includes Battle Command;
- a number in parentheses;
- a ▾ at the right. It tells that the head opens a menu.

| Skill of the card | Level | Number in parentheses |
|---|---|---|
| a skill of a character | yes | the points invested |
| a skill of a mercenary | yes | the level without its items |
| the aura of an item | yes | none |
| Attack and the throws | none | none |

The border of the icon turns `--gold` on hover and while the menu is open. The aura of a mercenary and the aura of an item have no menu. Their head has no ▾ and does not react.

**Values and colours of the card.**

- The level is `--blue` when the items or Battle Command raise it, as in the skill trees.
- An attack rating is `--blue` when something raises it above its base. A damage has the colour of its element, as in the statistics. With Enchant active, the damage of a hit with the weapon is red. The damage of Dragon Talon, of Dragon Flight and of Vengeance has the colour of the normal attack. When this attack has no element, the damage has the colour of its own elements.
- With two weapons, the name of each weapon is a link. Its rows are set back by 14 px, as in the statistics.
- The detail of a value opens under its row, from the left edge of the row. The card is at the left of the sheet. So the edge of the sheet would cut a detail aligned on the right.
- The card keeps its former values until the new ones are there. So the sheet does not flicker.

**Way back.** A gold link under the cards. It is there only when there is something to go back to.

| Wearer | Link | Shown when |
|---|---|---|
| a character | "Back to the skills of the game" | a skill is changed in either weapon set, or an active skill is ticked |
| a mercenary | "Back to the default skill" | the attack skill is changed |

The link of a character also unticks the active skills at once. Its tooltip says it. The link of a mercenary has no tooltip.

**Menu** (`SkillMenu`). It floats under the head of the card, 330 px wide at most, with the look of a menu. It is never higher than the sheet. Its icons scroll, and its last line stays in view.

- The icons are 40 px, 6 px apart. Their level is in the bottom right corner. It is `--blue` when the items raise it.
- The skill of the card has a gold outline.
- The last line names the icon under the pointer or with the focus: "Concentration · lvl 20 · aura". Without one, it names the skill of the card.
- Attack and the throws have no image. Each has a gold pictogram drawn by the project.

The icons of a character are in groups, in this order:

1. Attack and the throws;
2. each tree, under its name in `--gold`;
3. the skills of the items, under the title "Skills from items" in `--gold`.

The icons of a mercenary are in one group without a title.

### Choice of the auras

`AuraChoice`. A compact block for the box of the main statistics. It is under the tables, on the Character and Mercenary tabs. The user chooses there the auras that count in the values with the skills. When the choice changes, the former values stay until the new ones are there. So the sheet does not flicker.

The block is 10 px under the tables. Its title is "Other auras" / « Autres auras ». It has one checkbox per aura, because these auras act together. The active aura of the character is not there, because it is the skill of its right button. Sanctuary is not there either, because it changes no value of the sheet. An item that gives it still adds its card "Aura" to the [skills](#skills-of-the-buttons).

- The block has no frame, because it goes inside a box that has one.
- Its title is 11 px, bold, in `--gold`.
- A tab lists only the auras that act on its wearer with the weapon set shown. Example: the Holy Shock of a character is not on the Mercenary tab.
- Without any aura to list, the block is absent.

**One line per aura**, 12.5 px, like the statistics:

- the checkbox, 14 px, gold `accent-color`;
- the name of the aura, in `--text`;
- its level, in `--blue` when an item gives the aura, otherwise in `--muted`;
- its origin, in `--muted`. It names what gives the aura. The parentheses then give who carries it and the place of the item.

The parts are separated by " · ", in `--muted`.

Examples: "Might · lvl 22 · mercenary (Ilzan)", "Fanaticism · lvl 1 (weapon set II) · Mania (Valhara, right hand)".

- The blue of a level has the same meaning as in the panel "Auras" of the mercenary: the level comes from an item.
- A long line wraps under the name, not under the checkbox.

The whole line is the label of its choice. So a click on the text works too. The keyboard reaches the choices as in any form.

**Weapon set.** A line gives only the level of the weapon set shown. It names this set in two cases: the other set gives another level, or it does not have the aura. Example: "lvl 30 (weapon set II)". The origin leaves out the items in the hands of the other set.

Example of an aura that two items give:

| Weapon set shown | Line |
|---|---|
| I | "Holy Shock · lvl 15 (weapon set I) · Dream (Azula, head)" |
| II | "Holy Shock · lvl 30 (weapon set II) · Dream (Azula, head), Dream (Azula, left hand)" |

The list leaves out an aura that the set shown does not have. The aura comes back with the other set. Its box keeps its state.

### Choice of the active skills

`TimedSkillChoice`. Some skills have a duration, such as Battle Orders. The user chooses there the ones that are active. The block is 10 px under the choice of the auras. It has the same look (`ChoiceList`): no frame around it, the same style of title, the same lines and the same checkboxes.

- Its title is "Active skills" / « Compétences actives ». On the Mercenary tab, it is "Active skills of the character" / « Compétences actives du personnage ».
- On the Mercenary tab, a second block follows, 10 px under: "Active skills of the mercenary" / « Compétences actives du mercenaire ». It lists the skills that the items of the mercenary cast. It has the same look.
- A tooltip on the title says why the user chooses: "The save does not tell which skills are active. Choose the ones to count."
- The Mercenary tab lists only the skills that change the values of the mercenary: Shout, Battle Orders and Battle Command.
- No skill is active at first.
- Without any skill to offer, the block is absent.

**One line per skill**: the checkbox or the radio button, the name in `--text`, then the level in `--muted`. Example: "Battle Orders · lvl 32". When the level comes from the other weapon set, the line names it: "Battle Orders · lvl 6 (weapon set II)". When the skill comes from an item, its name and what triggers the skill follow, in `--muted`: "Chilling Armor · lvl 15 · Fortitude, 20% when struck". A long line wraps under the name of the skill.

The lines are in one column, without icons. So a long list stays easy to read in a narrow column. The word "lvl" and its number stay on the same line.

**Skills that exclude each other.** They form a group, under the checkboxes. The group must be understood without a click:

- a thin frame surrounds it: 1 px, `--gold-deep`, 8 px under the line above. Its left side is aligned with the checkboxes;
- its heading is cut into the top line of the frame, 11 px, in `--gold`, in normal weight. So it stays under the bold title of the block. It names the group, then gives the rule: "Cold armors: only one at a time" / « Armures de froid : une seule à la fois »;
- each choice has a radio button, 14 px, gold `accent-color`, on its own line;
- the first choice is "None" / « Aucune » (« Aucun » for the hexes), in `--muted`. It is selected at first;
- the line of the selected skill has the background `--chosen-bg`. "None" never has it: nothing is active then.

The same skill can come from the character and from an item. The two lines are then in a group, the one of the item right under the other. A skill of no other group gets a frame of its own, with its name: "Venom: only one source at a time" / « Venin : une seule source à la fois ».

A skill alone in its group keeps its checkbox, without a frame.

**Skill that needs a shape.** Feral Rage and Maul have a checkbox under the line of their shape. The checkbox starts under the name of the shape. So the eye reads the skill as a part of the shape. A tick on the skill also selects its shape. Another shape or "None" unticks the skill. When a single shape is offered, the shape has a checkbox and its skill stays under it.

**Ticked skill that does not count.** This happens when the choice of the browser holds Feral Rage without its shape. The name turns to `--muted`. The reason stands under it, in italics: "Needs Werewolf active".

The box stays ticked and can be clicked. So the line is not faded like a disabled control.

### Detail of a value

*(character statistics)* `StatSources`. Some values have a detail by source. They are values with the items or values with the skills. Such a value is underlined with muted dots, 3 px under it. It has the `help` cursor and keeps its colour. When it is hovered or focused, the dots turn `--gold`. Its detail is a small floating block right under the value, aligned on its right edge. Under a line of the advanced statistics, the block is aligned on the left edge of the line.

**Placement**: absolute in the cell, `z-index: 20`, 2 px below.

**Look**:

- the page background `--bg` at 96 % opacity, a 1 px `--border-strong` border, a shadow (`--shadow`);
- rounded corners of 12 px (`--radius-float`), as what floats over the page;
- a compact padding of 6 × 10;
- text in `--text` (not the blue / red of the value), 12.5 px, tabular figures.

**Rows**, one line per row: the label on the left, the signed value right-aligned, 16 px between them, no wrap.

| Row | Colour |
|---|---|
| own set bonus | set green (`q-set`) |
| whole set | the game's gold (`q-set-bonus`, `--q-set-bonus`, the game's `ÿc4`) |
| a charm source | dark blue (`--charm`) |
| the Hellfire Torch | orange (`--q-crafted`) |
| Annihilus | yellow (`--q-rare`) |
| last row "Total" | semi-bold, under a 1 px `--border` rule |

The colour of a charm, of the Hellfire Torch or of Annihilus covers the whole row. In the detail of a damage, it covers only the values.

The same rows have the same colours in the skill compositions and the skills summary.

The row of a passive skill gives its name and its level: "Levitation Mastery (level 5)". The row of an aura also tells where the aura comes from: "Might (level 18, mercenary)". Such a row is not a link. It is in the normal text colour. In the detail of a damage, its label is in `--muted`, like the other sources.

The detail of a chance of critical strike or of pierce gives percents. When the chance is the one of a single weapon of two, the name of this weapon is above the rows, semi-bold, on the left. A critical strike can have several rolls. Each roll after the first one has these rows:

- a row in the normal text colour, with what the roll adds to the chance: "Deadly Strike: 33% of the rest", "+12%";
- under it, its sources, indented 14 px. Their label and their percent are in `--muted`, without a sign. So the reader does not add them to the other rows.

Some texts of the advanced statistics have no number, such as "Monster Fire Immunity is Sundered". The block of such a text shows only the names of its sources. It has neither value nor "Total" row.

**Behaviour:**

| The user | The block |
|---|---|
| puts the mouse on the value | shows, and leaves with the mouse |
| clicks the value, or reaches it with the keyboard | stays open until the focus leaves it |
| presses Escape, with the focus in the cell of the value | closes, with every item card of the sheet. The sheet stays open |

- A block shown by the mouse lets the mouse through. So it never hides the neighbouring values.
- In a block that stays open, the names of the items become links, gold and underlined.
- One block at a time stays open. The block of a value hovered meanwhile opens above it.
- A click on the name of an item opens its card over the tab.
- It is a block of its own because the native `title` cannot hold a table.

### Auras of the mercenary

*(mercenary auras)* `MercenaryAuras`. The auras are in the side window of the Mercenary tab. They have a block like the statistics columns (`.panel`), titled "Auras" (`.panel-title`). Without an aura, there is no side window. The tab then takes the whole width.

**One line per aura:**

- its skill icon, as the variant icon of the card;
- its name;
- its level, "lvl 12", in `--blue` (a level given by items);
- under the name and aligned with it (38 px), the names of the items that give it, comma-separated. Each name is a `button.link` (gold and underlined on hover / focus). It opens the floating card of the item.

**Choice:**

- The icon (or the name, without an image) is a `button.pick` (`aria-pressed`).
- Hovered, the icon takes a `--gold-dim` border.
- The chosen aura is `.selected`. Its icon has a `--gold` border and a 1 px gold halo, as a chosen skill of `SkillTreesPanel`. Its name is in gold.
- Its detail (`SkillDetails`) opens 10 px under the list, which stays in view. Its button "Close" / « Fermer » closes it.

### Skills tab

*(skill trees)* `SkillTreesPanel`. Labelled "Skills" / "Compétences", between Mercenary and Quests and Waypoints. Not offered for a mule.

The choice of the weapon set is in the bar under the tabs. The frame of skills from items is under the trees (see "Skills from items" below).

**The three trees side by side, as in the game.**

- Each tree is a block (`.panel`). Its panel title is the tree name.
- Each is a grid of 3 columns × 6 rows. The three trees have the same width. On one row, their gold strips make a single strip.
- Three marks tell the trees apart:

  | Mark | Look |
  |---|---|
  | line between two neighbours | vertical, 2 px, `--gold`. It starts at the gold strip and fades out at the very bottom |
  | band of the title | as wide as the tree: a light gold gradient on a dark veil, closed by a 1 px `--gold-dim` line. The title is centred, in `--gold-pale` |
  | middle tree | a very slightly lighter background, tinted with gold |

- A long title takes two lines in a narrow tab. All the bands of its row then take the same height. Their titles are centred in height. So the first icons of the row stay aligned.
- A tree that starts a row has no line at its left. So there is no line at all when the trees stand one per row.
- The trees take all the width of the tab. Beside the side window, they also take all the free height of the sheet. The room goes into the cells, never into the icons:

  | Window | Column | Row |
  |---|---|---|
  | 1100 px wide, summary under the trees | 61 px | 84 px |
  | 1440 × 900, summary under the trees | 90 px | 84 px |
  | 1610 × 900, summary at the side | 80 px | 90 px |
  | 1920 × 1080, summary at the side, sizes before the zoom of the page | 86 px | 96 px |

- A column is never narrower than 60 px, nor a row lower than 84 px. In a window that is too low, the whole sheet scrolls.
- The block stops growing at 1030 px wide and 722 px high: columns and rows of about 110 px. Beyond, the arrows would only get longer.
- A tree has a side margin of 6 px. It has none in a tab narrower than 580 px. The band of the title covers this margin.
- They wrap when the tab is narrower than 544 px. Each tree is then 182 px wide:

  | Trees on one row | Width of the block |
  |---|---|
  | three | 544 px or more |
  | two | 363 px |
  | one | 182 px |

- The trees and the skills from items share this block. So the frame of the skills from items is as wide as the trees of one row.
- A row leaves room for the name under the icon, on one to three lines, and for the arrow to the next row.

### A skill in a tree

**Icon.** 40 px, square, 1 px `--border` frame, `--panel-2` behind, 4 px from the top of its cell. Without an image, the skill name is written small (9 px, muted) in the same frame.

**Name.** Under the icon, 10 px, centred:

- It leaves 8 px of its column free. A long name wraps, so it stays apart from its neighbours.
- A word is never cut. The longest ones, as « Immobilisation », take their whole column.
- In a tab narrower than 562 px, its letters are 0.2 px closer. Otherwise two long words side by side would touch.
- It is `--faint` at level 0 and `--gold` on the chosen skill.
- It has no background of its own: the background of the block shows behind it.

**States of the icon:**

| State | Look |
|---|---|
| level 0 in the shown set | dimmed: partly greyed and darkened (`grayscale(0.7) brightness(0.45)`), like an unlearned skill in the game. Never transparent |
| level **only from items** (no point invested, level above 0 in the shown set) | icon **half-dimmed** (`grayscale(0.35) brightness(0.72)`, between the normal icon and the level-0 state); level square **dashed**, blue number kept |

**Arrows**:

- A line (2 px, `--gold-dim`, small arrowhead) goes from each prerequisite to the **edge** of the skill's icon, so the head stays visible.
- It starts 2 px **under the name** of the prerequisite. No arrow passes behind a name.
- Its shape follows the place of the skill:

  | The skill is | Arrow |
  |---|---|
  | in the same column | vertical |
  | on the next row, in another column | diagonal |
  | more than one row lower, in another column | vertical down to 10 px above the row of the skill, then diagonal |
  | on the same row | horizontal, from icon to icon |

  The vertical then diagonal arrow goes round the skills between the two.

- Drawn under the icons and the names.
- An arrow towards a skill with no point invested is **grey** (`--faint`, line and arrowhead), even when items give that skill a level. So the arrows leading to skills the character has not learned fade.
- The colour does not depend on the I / II toggle. An arrow towards a skill with points invested keeps `--gold-dim`.

**Level**, on the bottom right corner of the icon:

- 11 px, semi-bold, tabular figures;
- in a **small square in the interface colours**:
  - opaque `--panel-3` background, 1 px `--gold-dim` frame, square corners;
  - 16 px high and at least 18 px wide, so the square has the same size for 1 or 2 digits;
  - the number centred;
- painted over the arrows, so that an arrow passes behind it.

| Level | Shown |
|---|---|
| 0 | nothing, as in the game |
| equal to the points invested | `--text` |
| raised by items | **`--blue`**: the colour of a raised value of the statistics and of the mercenary's skill level |

In the frame of skills from items, the level sits in the same small square, dashed and always `--blue` (see "Skills from items" below).

**Composition of the level**, under the pointer:

- It uses the block of the [detail of a value](#detail-of-a-value), without links. A level without a source has no block.
- The block opens on the right of the square, 4 px from it. Its top is level with the top of the square.
- It opens on the left when the right has no room. When neither side has room, it can cover the square.
- It goes up near the bottom of the sheet.
- Its room is the visible part of the sheet, less 12 px on each side. A block that fits in this room stays inside it.
- A block higher than the room starts at its top and passes its bottom. A block wider than the room starts at its left and passes its right.
- It covers the frames of the trees.
- It leaves with the pointer. It lets the pointer through.

The square differs from the other values that have a detail:

| Subject | Other values | Level of a skill | Why |
|---|---|---|---|
| underline | muted dots | none | the square of 16 px has no room for it |
| cursor | `help` | the pointer cursor, like the icon | a click chooses the skill |
| click | pins the detail | chooses the skill. On the chosen skill, it goes back to the summary | the side window of a chosen skill shows the same composition, and keeps it |

The pointer on the level turns the frame of the icon `--gold-dim`, like the pointer on the icon.

### Skills from items

A block below the three trees, inside the block of the trees. So it has its width and follows the same container layout: stacked under the trees when they wrap.

- It is a block (`.panel`). Its title is "Skills from items" / « Compétences des objets ». The title is centred, in `--gold`, without the band of a tree.
- Shown only when items give skills outside the class with a level for the shown weapon set.
- A skill whose level is 0 in the shown set (given only by an item of the other set) is not shown at all.
- The frame disappears when none is left. The I / II toggle updates it.

**A cell.** Each skill is drawn like a tree cell, 60 px wide at least. It has its 40 px icon, its level on the corner and its name under the icon. The level is blue and its square dashed, since no point is invested in the skill. There are no arrows.

**An aura given by an item** is a cell of the same frame, at the aura level. Under its name, the mention "Aura" / « Aura » (9 px, small capitals, `--faint`, interface language). A skill given both as a skill and as an aura shows two cells.

A skill chosen then hidden by the toggle keeps its detail in the side window.

**Rows.** A row holds as many cells as fit under the trees of one row:

| Trees on one row | Cells per row |
|---|---|
| three | 9 or more |
| two | 6 |
| one | 3 |

### Chosen skill

- The icon of a skill (in a tree or in the frame of skills from items) is a frameless, backgroundless button. The icon is the visual. Hovered, its frame turns `--gold-dim`. It has the focus outline of the buttons.
- The chosen skill is detailed in the side window. Its icon is framed in `--gold` with a 1 px `--gold` halo, the gold accent of a chosen quest. Its name is also in `--gold`.
- Clicking it again, or "Summary", gives the side window back to the summary of the skills.

### Quests tab

*(quests and waypoints)* `QuestsPanel`. Labelled "Quests and Waypoints" / "Quêtes et points de passage". It is the longest label of the tab bar.

**Two views**: the quests, or the waypoints. The shared view selector (`ViewSelector`) chooses one, 10 px above the blocks:

- its name, "Show" / « Afficher », is written above the buttons;
- each button gives what is done over what there is, for the three difficulties together: "Quests 54 / 81".

The tab always opens on the quests.

**One block per act.** Each act is a block (`.panel`), with 16 px between the blocks.

- The blocks fill a column, then the next one. The gap between two columns is 16 px.
- There are two columns when the tab has room for two blocks of 366 px (340 px and their frame). Otherwise there is one.
- In a window of 1440 px, there is one column, and the sheet scrolls.
- A block is never cut between two columns.

**Header of a block:**

- the act title on the left: "Act I" … "Act V", display font, 12.5 px, semi-bold, `--gold`;
- then the three difficulties, 11 px, muted, centred.

**Difficulty columns**. They are 64 px wide each. A set width lines them up from one block to the other. The name column takes the rest.

**Quest row** (13 px, 40 px high at least):

- a 36 px quest icon at the left, vertically centred, 6 px before the name;
- a name too long for its column wraps onto a second line, never cut;
- then one centred cell per difficulty.

**Waypoint row** (12.5 px, 20 px high at least): the name on one line. A long name ends with "…", and its tooltip gives it whole. Then one centred cell per difficulty.

**Marks.** What is done is dimmed. What is left stands out.

| Mark | Quest | Waypoint | Look |
|---|---|---|---|
| **✔** | done | activated | `--text` at 45 % opacity |
| **◐** | started | | `--text`, semi-bold |
| **○** | not started | not activated | `--text` |
| **★**, 3 px after the mark | a reward still to collect | | the notice yellow `--warn` |

Every mark carries its meaning in words, in a `title` (help cursor) and an `aria-label` (`role="img"`).

**Hover and choice:**

- Hovered rows take the `--panel-3` background.
- Quest rows are clickable (pointer cursor, focusable).
- The chosen quest keeps the `--panel-3` background, with a 2 px `--gold` edge on the left of its first cell (gold: selected).

Without quests read: a muted line.

### Side window of the Quests tab

*(quests and waypoints)* `QuestDetails`: a summary, or the detail of the quest clicked. The summary is the same in the two views.

**Summary** (nothing chosen): two blocks (`.panel`, gap 10), titled "Rewards to collect" then "Unfinished quests" (panel titles).

- In each, one block per difficulty that has something, under a small `--gold` title in the display font (12.5 px), like the act titles.
- Reward line: ★ in the notice yellow `--warn`, the quest name, and the reward label under it (11.5 px, muted, indented 16 px).
- Unfinished line: ◐ started or ○ not started (muted, `title` in words), then the name.
- A difficulty never started (no quest started nor done) holds one muted line, "27 quests not started", rather than 27 lines.
- A panel with nothing to show holds a muted line: "All rewards have been collected", "All quests are completed".

**Detail** (a quest chosen): one block, top → bottom:

1. the back button "Summary". A click on the chosen row does the same;
2. the quest icon at 64 px, next to its name (display font, 16 px, `--gold`, letter spacing 0.04em) and its act (muted);
3. what the quest gives (13 px);
4. one row per difficulty: the difficulty (muted, 30 %), then the state in words, then " · " and the reward to collect. Rows are separated by 1 px `--border` rules.

**Legend**. It is the last block (`.panel`), below the summary and below the detail alike (gap 10). It is titled "Legend" / « Légende » (panel title, like the summary panels). It holds one line per mark of the view shown. Each mark has the look of the blocks, and the label is muted:

| View | Mark | Label |
|---|---|---|
| quests | **✔** | "Completed" |
| quests | **◐** | "Started" |
| quests | **○** | "Not started" |
| quests | **★** | "Reward to collect" |
| waypoints | **✔** | "Activated" |
| waypoints | **○** | "Not activated" |

- The marks are decorative there: no `title`, default cursor, hidden from screen readers. The text says it.
- Not shown without quests read.

### Side window of the Skills tab

*(skill trees)* `SkillDetails` (detail of a skill), `SkillsSummary` (summary). Clicking a skill shows information on its level there. The tab never shows the card of an item.

**Summary** (no skill chosen). It is built like the summary of the quests:

Two blocks (`.panel`, gap 10), under panel titles:

- **"Points invested" / « Points investis »**: one row per tree (its name, then its points right-aligned in tabular figures), then a semi-bold "Total" row;
- **"Skill bonuses from items, weapon set I" / « Bonus de compétences des objets, jeu d'armes I »**: one row per bonus of the shown set, or a muted line "No skill bonus from items." when there is none.

A bonus row shows the bonus ("+2 to All Skills", "+1 to Sorceress Skills", "+2 to Fire Spells", "+1 to Teleport"), then its source under it, muted:

| Source | Example | Look | Clickable |
|---|---|---|---|
| an item | its name | muted | yes (`button.link`) |
| the own set bonus of an item | "Tal Rasha's Adjudication (set bonus)" | set green | yes |
| a whole set | "Tal Rasha's Wrappings (3 pieces)" | the game's gold | no |

The colours are those of the set lines of the statistics detail. A clickable source opens that item in the Items tab of the sheet, selected and scrolled into view, as an owner link does.

Rows are 12.5 px, separated by 1 px `--border` rules, like the detail of a quest.

**Detail** (a skill chosen). One block, built like the detail of a quest:

1. The back button "Summary" / « Résumé », as for a quest. For an aura of the mercenary, it is a plain small button "Close" / « Fermer ».
2. The skill icon at 64 px, in a square 1 px `--border` frame. Without an image, its name is written in the frame. Next to it, its name (display font, 16 px, `--gold`, letter spacing 0.04em) and its origin (muted):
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

   - The "Type" row gives the element: "Fire", "Cold", "Lightning", "Poison", "Magic" / « Feu », « Froid », « Foudre », « Poison », « Magique ». It is in the game colour of that damage (`--dmg-*`), as in the damage detail of the mercenary. There is no row for a skill without such damage.
   - The level row of the shown set is highlighted like a chosen quest row: `--panel-3` background, 2 px `--gold` rule on the left.
4. Last, when the shown set gives a level:
   - a small `--gold` title in the display font (12.5 px), "Level composition, weapon set I" / « Composition du niveau, jeu d'armes I »;
   - the block of the detail of a value (`StatSources`): one line per source, then the total. It does not float: it is laid in the side window, with square corners and no shadow;
   - this block is as wide as its text and aligned left (`width: fit-content`, same padding). A long source wraps;
   - the item names are clickable links (`button.link`). They open the item in the Items tab. The base and a whole-set bonus stay text.

### Floating cards of the sheet

On the Overview, Character and Mercenary tabs, the card of an item floats over the tab. It is the shared card of the application (`ItemCardColumn`) in its floating look ([ui-design.md, 7.9](ui-design.md#itemcardcolumn)).

- **Width**: 300 px. In a window of 1300 px or less, 268 px.
- **Blocks**: the description, the favourite lists, then the set or the copies. They are rounded and 6 px apart. An item in no list has no block of favourite lists.
- **Description**: it is never cut. It has no scroll bar of its own.
- **Band**: it shows the portrait of the owner, the item, the owner, the place and the size. For an archived owner, it also shows the folder. The fold button, the pin and ✕, all `ghost`, are at the right end of its first line.
- **Highlight**: only the tile of the card focused last is highlighted.
- **From one tab to the next**: an open card stays open. It opens beside the doll or the grid of the new tab, unless the user has moved it.

**Place of a card when it opens.** The card opens beside the grid or the doll that holds its item, 10 px from it.

| Case | Place of the card |
|---|---|
| the card fits on the right of the grid | on the right |
| it does not fit there | on the left |
| it fits above the bottom of the sheet | its top is level with the top of the grid |
| it would pass the bottom of the sheet | higher |
| it would open exactly on another card | shifted by 24 px, down and to the right. It goes up or to the left when there is no room. When the next place is taken too, the shift grows by steps of 24 px |
| the tab does not draw the item | beside the whole layout, or beside the tab when it has no layout |

The card never opens above the tab bar. The shift keeps the band of the other card visible. The card focused last is above the others.

How the user moves, pins and closes a card is in [ui-design.md, section 10](ui-design.md#floating-card-moved-by-its-band).

### Docked card of the Items tab

On the Items tab, the card of the chosen item is docked at the right of the list. It is the shared card of the application (`ItemCardColumn`): a column of blocks, gap 8, each in its own frame.

- **Width**: 336 px. It is 306 px when the tab is 1002 px wide or less. The card stays beside the list at every width.
- **Height**: the one of the tab. The card scrolls on its own.
- **✕**: at the right end of the first line of the band. It closes the card. The list then takes the whole width.
- Without a chosen item there is no card.

| Block | Content | Absent when |
|---|---|---|
| 1. description | a band without a portrait, with the item, its owner, its place and its size. For an archived owner, it also shows the folder. Then the description of the item (`ItemTooltip`) | never |
| 2. favourite lists *(favourite lists)* | a header with "Favourite lists" and the number of lists, then one line per list that holds the item (`ItemFavouriteLists`) | no list holds the item, or the sheet is the one of a backup |
| 3. tabs | "Copies", "Rolls" and "Set" ([Tabs of the item card](ui-design.md#tabs-of-the-item-card)) | the item has fewer than two of them |
| 4. open tab | the copies of the item (`UniquePanel`, `RunewordPanel`, `CopiesPanel`), its rolls (`RollsPanel`, see [`RollsList`](ui-design.md#rollslist)) or the pieces of its set (`SetPanel`) | the item has none of these |

In the block of the favourite lists, a line gives the name of the list and its number of items. The name is a link to this list in Transfer › Favourites. The block shows four lines at most. Beyond four, the lines scroll.

**Frame of a block** (`.card-block`). The card is docked in its page. So its blocks are square:

- a 1 px `--gold-deep` border, with a 1 px black line around it;
- a near-black background (`rgba(6, 5, 5, 0.97)`) and a shadow.

**Header** of the blocks under the description (`.card-band`). It is a plate of worn metal closed by a gold strip:

- the title is on the left: "Favourite lists", the name of the set, "Copies" or "Rolls";
- the count is on the right. For a set, it is "n of total owned". For a runeword, the family of the bases comes before it ("Shields · 2").

The sizes are in [ui-design.md, 7.9 Recurring blocks](ui-design.md#79-recurring-blocks).

**Copies** (`CopyList`). The list is under the header of the copies of a unique, of a runeword, or of a piece of a set that has two copies or more. It is also under each piece in the tab "Set". Its look:

- one line per copy, 13 px, on the right of a 2 px `--gold-deep` rule;
- the owner, then the place of the item (muted). The owner is a link to its sheet;
- the badge "Mule" of a mule;
- the folder badge of an archived owner. It takes 50 % of the line at most. A longer name is cut with an ellipsis;
- a line never wraps: a long place is cut with an ellipsis;
- the copy whose card is shown is bold, in `--gold-pale`.

**Pieces of a set.** One row per piece, separated by 1 px `--border` rules:

- its 26 px picture, its name (set green, 13.5 px, semi-bold) and its base (12 px, faint);
- its copies, or "Not owned" in italics;
- the piece whose card is shown has a 3 px set-green bar on its left and a light green background.

The description and the other looks of these blocks are in [ui-design.md, 7.9 Recurring blocks](ui-design.md#79-recurring-blocks).
