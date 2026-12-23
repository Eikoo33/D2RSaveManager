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
  - [Layout panels](#layout-panels)
  - [Item list](#item-list)
  - [Character tab](#character-tab)
  - [Wearer blocks](#wearer-blocks)
  - [Mercenary card](#mercenary-card)
  - [Defense and damage of the mercenary](#defense-and-damage-of-the-mercenary)
  - [Statistics](#statistics)
  - [Detail of a value](#detail-of-a-value)
  - [Auras of the mercenary](#auras-of-the-mercenary)
  - [Skills tab](#skills-tab)
  - [A skill in a tree](#a-skill-in-a-tree)
  - [Skills from items](#skills-from-items)
  - [Chosen skill](#chosen-skill)
  - [Quests tab](#quests-tab)
  - [Right column of the Quests tab](#right-column-of-the-quests-tab)
  - [Right column of the Skills tab](#right-column-of-the-skills-tab)
  - [Floating cards of the Overview](#floating-cards-of-the-overview)
  - [Card column of the character sheet](#card-column-of-the-character-sheet)

## 7.3 Character sheet (`CharacterDetail`, `CharacterLayout`, `EquipmentDoll`, `ItemGrid`, `FreeSpacePanel`)

The sheet is a column of the drawer height (padding 16 × 18, gap 10). In a window 1200 px wide or less, its side padding is 10 px. Top → bottom:

1. **Header** (below).
2. The partial-read error line (`.error-text`), when the save was read partially. Then the **carry-limit warnings** (below).
3. **Modification line** (12 px, faint): "modified {date}" / « modifié le {date} ». The names of the files are in its tooltip.
4. **Tab bar**, across the whole sheet (see "Tabs" below).
5. **Body** (below):
   - on the Overview, the layout takes the whole width. The cards of the items float over it;
   - on the other tabs, the tab shown is on the left and the card column on the right. On a narrow sheet, the card column is under the tab.

The free-space strip is in the **Overview** tab. The action bar is in the **Items** tab.

### Frames of the character sheet

The sheet has three kinds of frames. Corners are square everywhere (`--radius` is 0). Only what floats over the page is rounded.

| Frame | Where | Look |
|---|---|---|
| window | around the whole sheet: the drawer of the Characters tab, and the window over the Backups tab that holds the sheet of a backup | the gold frame of the windows (`.window` of a page, `PopWindow` over the page, [ui-design.md](ui-design.md)) |
| thin box (`.panel`) | statistics columns, Auras, skill trees, skills from items, quest and waypoint tables, panels of the right column of the Skills and Quests tabs | 1 px `--border` border, `--panel` background, padding 10 × 12 |
| recessed grid | inventory, cube, personal stash, slots of the dolls | no box: a title above a dark well (see "Layout panels") |

The blocks of the item card have their own frame (see "Card column of the character sheet").

**Title of a thin box or of a grid** (`.panel-title`):

- the display font, 12.5 px, `--gold`, letter spacing 0.1em, 6 px below;
- a count in parentheses after it is in the body font, faint.

### Fonts of the character sheet

The sheet uses the two fonts of the application: the display font (`--display`, Cinzel) and the body font (`--body`, Source Sans 3).

| In the display font | Where |
|---|---|
| the name of the character | header of the sheet |
| the labels of the tabs | tab bar |
| the titles of the thin boxes and of the grids | every tab |
| the titles of the groups of the item list | Items tab |
| the act titles of the quest and waypoint tables | Quests and Waypoints tab |
| the name of the mercenary | mercenary card |
| the name of a skill, of an aura or of a quest | its detail in the right column |
| the small titles of the right column: a difficulty, "Level composition" | Skills and Quests tabs |
| the title bands of the item card: the name of a set, of a unique or of a runeword, "Favourite lists" | card column, floating cards |

Everything else is in the body font:

- the names of items in the list, on the card and in the copies;
- the names of skills in the trees;
- the names of quests in the tables;
- the values and the labels.

### Header of the character sheet

Left → right, aligned to the top, gap 14:

1. **Class portrait**, 76 px: square, 2 px border in the class colour, shadow. When there is no image, the abbreviation at 26 px.
2. **Title block** (takes the rest), top → bottom:
   - the name (h2, 22 px, class colour, display font, letter spacing 0.04em);
   - "class · level · game version" (muted);
   - a line of state badges (mule, dead, ladder, archived in…, then the badge of a character present in several folders), gap 6, wrapping, 8 px above;
   - the two **gold lines** (character, personal stash), on their own line, 6 px under the badges.
3. On an archived character, the **button that puts it back in play** ("Back to active mules" / "Back to active characters"):
   - a framed `primary` button, aligned to the top like the rest, visible on every tab;
   - it takes at most 40 % of the header width. In a narrow sheet, its label wraps onto two lines rather than squeezing the name and the badges;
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

A grid under the tab bar. It takes the remaining height, never less than its content (`flex: 1 0 auto`).

**On the Overview**, the body has one column at every width. No room is kept for a card at the right of the grids. An open card covers the grids beside its own.

**On the other tabs**, the width of the sheet chooses the columns:

| Width of the sheet | Body |
|---|---|
| 800 px or more | two columns: the **tab shown** on the left, the card column on the right |
| under 800 px | one column, over the full width: the tab shown, then the card column, 14 px under it |

- The width of the sheet is measured inside its padding, as for the tabs.
- In the drawer of the Characters tab, the sheet is 800 px wide in a window of about 1382 px. The 1382 px are computed from the widths of the columns.
- The sheet of a backup is as wide as its window over the Backups tab, 900 px at most. It is in two columns at that width.
- The other sections call the second column the "card column" or the "right column", whatever its place.

**Why 800 px.** A row of the item list is the widest content of the left column. It needs 384 px. In a narrower row, the status values and the buttons cover the name.

- 384 px + the 32 px gap + the 360 px card column + the 10 px scroll bar of the sheet = 786 px.
- This is rounded up to 800 px. Under that width, the tabs also take their small size.

**Columns of the two-column body** *(mercenary information)*:

| Window width | Left column | Card column (right) | Gap |
|---|---|---|---|
| more than 1200 px | `minmax(0, 1fr)`: all the width the card column leaves | **360 px** | 32 |
| **1200 px or less** | the same | 300 px | 14 |

The second row only applies to the sheet of a backup. In the drawer of the Characters tab, a window of 1200 px or less gives a sheet under 800 px. That sheet is in one column.

**Left column** *(character sheet in tabs)*, top → bottom, gap 10:

1. the `MoveSelectionBar` (the bar of the picked items), whatever the tab;
2. the panel of the tab shown.

While the sheet is read, every tab but Items shows "Loading…".

**Card column.** It holds the blocks of the item card (see "Card column of the character sheet").

| | Body in two columns | Body in one column |
|---|---|---|
| place of the card column | its top is level with the top of the left column | under the tab, over the full width |
| height of the card column | the whole height of the body | the height of its content |
| content of the card column | sticky | not sticky, scrolls with the sheet |
| height of the item list (Items tab) | the rest of the height, 300 px at least (`--list-min-height`) | 300 px |

- In two columns, the whole sheet scrolls when less than 300 px is left for the item list.
- In one column, the item list always has the same height. So choosing an item does not resize it.
- In one column, choosing an item does not scroll the sheet to its card. The card may be out of view, under a long tab.

### Tabs

The tab bar goes across the whole sheet. It sits under the modification line and above the body. Roles `role="tablist"` / `tab` / `tabpanel`.

**Look of the bar** (`.subtabs`). It is the look of the tabs of the application header, described in [ui-design.md](ui-design.md):

- plain text in the display font, muted, with no slab behind it;
- a tab turns `--gold-pale` when hovered;
- the open tab is `--gold-pale`. A 2 px gold line runs under it, with a blue gem set in gold in its middle;
- a divider runs under the whole bar: a strip of worn gold between two dark lines;
- the bar wraps onto a second line when its tabs do not fit.

**Sizes of the tabs.** The letters keep the size of the mockup. The side padding follows the width of the sheet, so that the six French tabs hold on one line. The width of the sheet is measured inside its padding.

| Width of the sheet | Letters | Letter spacing | Padding on each side of a tab |
|---|---|---|---|
| 868 px or more | 13.5 px | 0.1em | 12 px |
| from 800 to 868 px | 13.5 px | 0.1em | a twelfth of what the sheet has beyond 724 px: from about 6 to 12 px |
| under 800 px | 12 px | 0.04em | 7 px |

A tab has 6 px of padding above its text and 8 px below.

| Tab (en / fr) | Absent when | Content |
|---|---|---|
| Overview / Vue globale | — | free-space strip of a mule, then the layout |
| Character / Personnage | — | level and experience bar, doll, statistics |
| Mercenary / Mercenaire | no mercenary | identity card, doll, statistics |
| Skills / Compétences | a mule | skill trees (below) |
| Quests and Waypoints / Quêtes et points de passage | a mule | quests and waypoints (below) |
| Items / Objets | — | action bar, then the item list |

- The sheet always opens on **Overview**, also when another character is opened. The tab is not remembered.
- A Mercenary tab that disappears falls back on Overview.
- An item asked for by another view (`focus`) opens the Items tab to show its row.
- The selected item and the weapon set are shared by the tabs.
- The statistics and the layout are not collapsible.

**Overview**:

- the free-space strip of a mule;
- then three columns:
  1. the equipment doll of the character, with its weapon-set toggle I / II, and the doll of the mercenary right below it (no doll for a mule);
  2. the inventory, with the cube below it;
  3. the personal stash.
- The three columns sit on one row, with no empty band. They wrap on a narrow window.
- A click on an item opens its **floating card** (see "Floating cards of the Overview" below).

**Character**:

- its level and experience bar at the top. It is drawn as on the mercenary card, at the same width (460 px at most). It is absent when the experience is unknown;
- then its doll and its statistics.

**Mercenary**: its identity card, its doll and its statistics. There is no repeated "Character" / "Mercenary" title: the tab names them.

**Items**:

- the action bar: `MoveMenu`, then the filter field, taking the rest, 160 px at least;
- then the list, which takes the rest of the height (`flex: 1 0 var(--list-min-height)`). On a sheet in one column, it is 300 px high;
- ↑ / ↓ move through it when the focus is in this tab.

### Layout panels

`CharacterLayout`, in the Overview tab, with no collapsible title. The `MoveSelectionBar` *(item move)* is above the tab shown: at the top of the left column, or at the top of the body when it has one column.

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
- The left column of the body has a width of its own. On the Overview, it is the whole width of the sheet. So the Layout columns reach their 34 px width by themselves.
- The dolls of the wearer blocks force their ideal width. The width of the screen (`--screen-width`) is the width of the window divided by the zoom of the page. Their `.column` gets this width, capped by its maximum width. So their `max-content` is the 34 px width.

**Panel title.** The title of a grid (`.panel-title`, see "Frames of the character sheet"), followed by the count in parentheses.

**Weapon-set toggle of the doll.** The equipment title carries the **I / II** weapon-set toggle on its right end. The toggle appears only when a secondary weapon exists.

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

- With several cards open, the item shown is the one of the card focused last.
- The tick is a dark ✓ on an 11 px `--gold-pale` plate.
- The sheet of a backup shows no tick.

Each corner of a tile holds one mark:

| Corner | Mark |
|---|---|
| top left | the mark of a duplicated identifier |
| top right | the buffer mark |
| bottom left | the tick |
| bottom right | the favourite mark |

### Item list

In the Items tab, under the action bar. It scrolls. Its 12 px right padding keeps the scroll bar away from the buffer button.

**Groups** by location:

- Each **group title** is a full-width button. Left → right:
  - a 10 px chevron, turned −90° when collapsed;
  - the upper-case label in the display font: 11.5 px, muted, `--text` when hovered;
  - the count in parentheses, in the body font.
- 12 px between groups.
- The collapsed state is remembered. The belt is collapsed by default, and so is the equipment of a mule.

**Row.** Left → right, gap 4, padding 0 × 4, 1 px transparent border, square corners:

1. the pick checkbox (16 px, ticked in gold). When the item cannot be picked, an empty 16 px place keeps the rows aligned;
2. the item button. It takes the rest: padding 5 × 8, gap 8, no border nor background of its own. It holds:
   - a 26 px type icon;
   - a text column:
     - the name in its quality colour, in the body font. The marks follow it: the `BufferMark`, *(favourite lists)* the `FavouriteMark` and, for a duplicated identifier, the `DuplicateMark`;
     - under it, at 12 px faint, the base name or category, and for an equipped item " · slot";
   - `ItemBadges` (the status icons) on the right: 45 % of the row at most, wrapping;
3. the `BufferToggle` *(item move)*;
4. *(favourite lists)* the star (`ItemFavourites`), framed like the buffer button.

**States of the row.** The **whole row** carries the states. Checkbox, buffer button and star are inside the highlighted line.

| State | Look |
|---|---|
| hover | `--panel-3` background |
| shown item | a gold highlight over the whole row (a gradient from `rgba(120, 92, 40, 0.42)` to `rgba(70, 54, 26, 0.3)`), and a 3 px `--gold` mark on its left edge |
| picked item | its ticked checkbox, and no other mark |

- On the row of the shown item, the value of every status icon takes `--text`. The pictogram and the border of the icon keep their colour.
- A row never has a blue frame.

### Character tab

Top → bottom, the Character tab holds the level and experience bar, then two rows of framed statistics columns. It has no block title: the tab names it.

**Two rows**:

1. First row: its doll with the I / II toggle on the left, its main statistics next to it.
2. Second row, across the whole width of the tab and 12 px below: Resistances and Others side by side. They go one under the other on a narrow tab. There is never a horizontal scroll.

A mule has no doll and keeps both rows.

**Fixed widths**:

- The statistics columns have a fixed width. They are left-aligned and never stretched. So the "Base" / "With items" values stay close to their labels on a wide window.
- A column only shrinks below its width when the tab itself is narrower than it.
- The Mercenary tab uses the same widths.

Widths of the statistics columns, with the gaps of the grid (16 px between columns, 12 px between rows):

| Column | Width |
|---|---|
| Statistics | 340 px |
| Resistances | 440 px |
| Others | 340 px |

**Level and experience bar**. Drawn exactly as on the mercenary card, at the same width (460 px at most):

- "Level 90";
- the 6 px bar, with square ends;
- "Experience: 96,746,406 (28%)";
- full bar and "(max level)" at level 99.

**Framed statistics**. Each statistics column of the Character and Mercenary tabs is a thin box (`.panel`, see "Frames of the character sheet").

- Its title is inside the box. It has the panel-title style, like the title above the equipment doll next to it.
- It is aligned at the top with the title of the equipment.
- The widths above include the border and the padding of the box.

### Wearer blocks

*(mercenary information)* The Character tab and the Mercenary tab each hold one wearer block: the doll and the statistics of their wearer.

- **First row**: the doll, then the main statistics. They wrap. The doll keeps its ideal width (cells of 34 px). It shrinks down to cells of 18 px before the statistics go under it.
- **Second row**: Resistances and Others (see "Character tab" above).
- The Mercenary block starts with the identity card and ends with the Auras panel (below).

### Mercenary card

`MercenaryCard`, 460 px wide at most, so that the experience bar stays close to its labels. Top → bottom:

1. **Name** in gold (17 px, display font, letter spacing 0.04em), with the `dead` badge when dead, as on the character header.
2. **"Desert Mercenary · Act 2 · Hell"**: the hire difficulty at its end.
3. **Variant skill**:
   - its icon: 32 px, square, 1 px `--border` border, centred on the line;
   - the variant name as the tooltip of the icon;
   - then the level of that skill with its items: "lvl 20", in `--text`, in `--blue` when the items raise it, `help` cursor;
   - hovering the level opens the detail block of the statistics (`StatSources`). The left edge of the block is aligned on the left edge of the level. The level sits near the left of the card, so the block extends to the right;
   - "Prayer lvl 20" as text when the skill has no image;
   - the line is absent without variant nor level.
4. **"Level 94"** (13 px).
5. **Experience bar**, 6 px: square ends, `--panel-2` background, `--border` border, filled in `--gold-dim`. Under it, at 12 px in tabular figures, "Experience: 1,250,000 (50%)". Full bar and "(max level)" at the maximum level.

**Statistics of the mercenary.** They are laid out as the character's:

- Statistics (with its defense and damages) next to the doll;
- then Resistances and Others on a second row;
- the same fixed widths (340, 440, 340 px);
- the Auras panel below both, never past the right edge of the panels above.

### Defense and damage of the mercenary

*(mercenary information)* A small table without header (`table.stats.combat`). It sits between its main statistics and its resistances, and has the column widths of the statistics.

**Rows:**

- "Defense", with Base and With items (blue when raised).
- **One** "Damage" row, grouped, not separated by type:
  - the total of every type, "min–max", spanning both value columns;
  - in the colour of its largest elemental part (fire, cold, lightning or poison), as the game shows it. Example: Zanarhi's 591–3048 in poison green;
  - in the normal text colour without an elemental part.

How the largest elemental part is chosen:

- by its average;
- poison by its total;
- the first of the order fire, cold, lightning, poison on a tie;
- magic is not elemental.

**Hovering the defense** opens the detail block of the statistics.

**Hovering the damage** opens the same block, in two value columns with "Min" and "Max" headers:

- For each type, a section title row, in the colour of its type (`--dmg-*`). It holds:
  - its name: "Physical damage", "Fire damage", "Poison damage (5 s)". The length of the poison is in its name;
  - its minimum in the Min column;
  - its maximum in the Max column.
- Only the physical section lists its source lines under it: base, items, set bonuses, enhanced damage, strength / dexterity bonus, rounding.
- The other types show their title row alone. An item repeated under each type (Insight three times) would be confusing.
- The title rows are semi-bold.
- The physical source lines are indented 14 px, so that they read as belonging to it. Their label is in `--muted`, their values in the normal text colour. A set bonus keeps its colour: set green, or the game's gold.
- A final Total of every type.

### Statistics

*(character statistics)* `StatsPanel` draws the three statistics tables of a wearer, each in its thin box of the Character or Mercenary tab. In order: main statistics, resistances, then speeds, find and reductions (Others).

- 12.5 px, tabular figures, full width of their column.
- The Others table has no "Base" column, because its base is always 0. It shows only the label and the "With items" value, under its own "With items" header. It shows a faint `—` when every row is 0.

**Main statistics and Others tables:**

- labels on the left;
- "Base" (muted) and "With items" columns, right-aligned. The Others table, of the character and of the mercenary, has "With items" only;
- headers 11 px, muted;
- a fixed layout (each value column 24 % of the width), so that their columns line up.

**Resistances table** (6 px above and below):

- one column per difficulty, Normal / Nightmare / Hell (headers 11 px, muted), no difficulty switch;
- each cell reads "with items (base)", `-48 (-100)`, without the percent sign. The base in parentheses is 11 px and muted;
- padding 2 px on its labels and cells. The narrowest French table is 226 px, with `-110 (-100)` on a line;
- under each label, on its own line, the maximum resistance, faint, 11 px (`max 75%`);
- the label may wrap, the cells never do. So the table stays readable in a narrow column.

**Colours of a value:**

| Value | Colour |
|---|---|
| raised by the items | `--blue` |
| lowered by the items | `--red` |
| a resistance at its maximum | `--gold`, semi-bold |

For a resistance, the colour applies to the "with items" value only.

### Detail of a value

*(character statistics)* `StatSources`. A "with items" value that has a detail by source shows the `help` cursor. Hovering it opens a small floating block right under the value, aligned on its right edge.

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
| a charm source (whole row) | dark blue (`--charm`) |
| the Hellfire Torch | orange (`--q-crafted`) |
| Annihilus | yellow (`--q-rare`) |
| last row "Total" | semi-bold, under a 1 px `--border` rule |

The same rows have the same colours in the skill compositions and the skills summary.

**Behaviour:**

- The block does not take the mouse (`pointer-events: none`), so it never hides the neighbouring values.
- It disappears when the mouse leaves the value.
- It is a block of its own because the native `title` cannot hold a table.

### Auras of the mercenary

*(mercenary auras)* `MercenaryAuras`. On the Mercenary tab, a thin box like the statistics columns (`.panel`), titled "Auras" (`.panel-title`).

**Place:**

- **below the rows of the doll and the statistics**: below the second row (Resistances and Others), 12 px under them;
- from the left edge of the doll to the right edge of the statistics panels, and never past it. On a wide tab the free space stays empty on its right. When the statistics wrap under the doll, it is no wider than them;
- absent when the mercenary has no item aura.

**One line per aura:**

- its skill icon, as the variant icon of the card;
- its name;
- its level, "lvl 12", in `--blue` (a level given by items);
- under the name and aligned with it (38 px), the names of the items that give it, comma-separated. Each name is a `button.link` (gold and underlined on hover / focus). It selects the item and shows its card in the right column.

**Choice:**

- The icon (or the name, without an image) is a `button.pick` (`aria-pressed`).
- Hovered, the icon takes a `--gold-dim` border.
- The chosen aura is `.selected`. Its icon has a `--gold` border and a 1 px gold halo, as a chosen skill of `SkillTreesPanel`. Its name is in gold.
- Its detail in the right column is `SkillDetails`.

**Width of the panel.** It is the row's, never past the right edge of the statistics panel. The body of the Mercenary tab has an explicit width per tier of the tab.

| Width of the container | Rows | Width of the body | The Auras panel ends at |
|---|---|---|---|
| 796 px or more (default) | the second row (440 + 16 + 340) has Resistances and Others side by side | at most 796 px | the right edge of Others |
| under 796 px | the second row wraps | at most 560 px: the first row (doll of 6 columns, 204 px, + 16 + 340) | the right edge of Statistics |
| under 796 px, mule without doll | the second row wraps | at most 440 px: the Resistances | the right edge of Resistances |
| under 560 px | the first row wraps too: doll, then Statistics under it | at most 440 px, with or without doll | the right edge of Resistances, or of the tab when it is narrower |

- Under 560 px, the Resistances are the widest panel: wider than the doll, even with 8 columns (272 px).
- A width that fits the content is not used. It would count Resistances at their content width. Others would then wrap under Resistances, and the Auras panel would pass the Statistics panel.
- Known limit: the full 8-column doll (272 px) appears when a mercenary item is outside its four slots. Its first row needs 628 px (272 + 16 + 340). In a tab between 628 and 796 px wide, the body is still limited to 560 px, so that row does not get the width it needs.
- The CSS rules that set these widths: [frontend-character-sheet.md, `MercenaryAuras`](frontend-character-sheet.md#mercenaryauras).

### Skills tab

*(skill trees)* `SkillTreesPanel`. Labelled "Skills" / "Compétences", between Mercenary and Quests and Waypoints. Not offered for a mule.

**Weapon-set toggle.** Above the trees sits the I / II weapon-set toggle of the equipment doll. The set shown is shared with the other tabs. The toggle is the same shared view selector (`ViewSelector`), in its normal size:

- its name, "Weapon set" / « Jeu d'armes », is written above the buttons (12 px, muted);
- the two joined buttons are 31 px high;
- the button of the set shown has the `--chosen-bg` background, a `--gold` border and its text in `--gold-pale`.

Place of the toggle:

- It is **right-aligned on the right edge of the block of trees**, above the last tree of the first row, whatever the width. So it stays close to the trees on a wide window.
- The toggle and the trees share a block as wide as the trees (`width: fit-content`).
- Container queries on the tab cap this block to the width of the trees that fit on one row. Otherwise a block whose trees wrap would take the whole width of the tab:

  | Trees on one row | Width of the block |
  |---|---|
  | three | 686 px |
  | two | 452 px |
  | one | 218 px |

  A tree is 218 px (its width fixed by `width: min-content`), gap 16.
- The frame of skills from items is also inside this block, under the trees (see "Skills from items" below).

**The three trees side by side, as in the game.**

- Each tree is a thin box (`.panel`), of fixed width. Its panel title, centred, is the tree name.
- Each is a grid of 3 columns of 64 px × 6 rows of 84 px.
- They wrap onto several lines when the tab is narrower than the three (about 690 px), like the tables of the Quests tab (`flex-wrap`, gap 16).

Why rows of 84 px:

| Row height | Result |
|---|---|
| 72 px | too tight: after a cell's 58 px (40 px icon, 2 px gap, 16 px level square), only about 14 px of arrow stayed visible down to the next row |
| 96 px | stretched the trees too far down |
| 84 px | leaves about 26 px |

### A skill in a tree

**Icon.** 40 px, square, 1 px `--border` frame, `--panel-2` behind, 4 px from the top of its cell. The name is in the `title`. Without an image, the skill name is written small (9 px, muted) in the same frame.

**States of the icon:**

| State | Look |
|---|---|
| level 0 in the shown set | dimmed: partly greyed and darkened (`grayscale(0.7) brightness(0.45)`), like an unlearned skill in the game. Never transparent, so that the arrows stay hidden under it |
| level **only from items** (no point invested, level above 0 in the shown set) | icon **half-dimmed** (`grayscale(0.35) brightness(0.72)`, between the normal icon and the level-0 state); level square **dashed**, blue number kept |

**Arrows**:

- One straight line (2 px, `--gold-dim`, small arrowhead) from the **centre** of each prerequisite's icon to the **edge** of the skill's icon.
- Drawn under the icons. The SVG comes first, and the positioned skill cells are painted over it. So the line seems to come out of the prerequisite's icon.
- The end point is where the centre-to-centre segment enters the 40 px square of the skill's icon, so the head stays visible.
- A prerequisite on the same row gives a horizontal arrow. A prerequisite above gives a vertical arrow. Any other gives a diagonal.
- An arrow towards a skill with no point invested is **grey** (`--faint`, line and arrowhead), even when items give that skill a level. So the arrows leading to skills the character has not learned fade.
- The colour does not depend on the I / II toggle. An arrow towards a skill with points invested keeps `--gold-dim`.

**Level**, under the icon:

- 11 px, semi-bold, tabular figures;
- in a **small square in the interface colours**:
  - opaque `--panel-3` background, 1 px `--gold-dim` frame, square corners;
  - 16 px high and at least 16 px wide, so the square has the same size for 1 or 2 digits;
  - the number centred;
- painted over the arrows, so that an arrow passes behind it.

| Level | Shown |
|---|---|
| 0 | nothing, as in the game |
| equal to the points invested | `--text` |
| raised by items | **`--blue`**: the colour of a raised value of the statistics and of the mercenary's skill level |

In the frame of skills from items, the level sits in the same small square, dashed and always `--blue` (see "Skills from items" below).

**Tooltip.** Hovering or focusing a level (help cursor, focusable) shows its composition with `StatSources`, the detail of the statistics:

- one line per source: Base for the points invested, each item, an own set bonus in set green, a whole set in the game's gold;
- then the total.

Where it is anchored:

| Column of the skill | Anchor |
|---|---|
| first | the left edge of the level |
| last | the right edge of the level |
| other | centred under the level |

Centred under a skill of the first or last column, it would go past the edge of the tab. The column of the tab scrolls and would cut it.

### Skills from items

A frame below the three tree frames, inside the block of the trees. So it has its width and follows the same container layout: stacked under the trees when they wrap.

- In the style of a tree box (`.panel`, title centred): "Skills from items" / « Compétences des objets ».
- Shown only when items give skills outside the class with a level for the shown weapon set.
- A skill whose level is 0 in the shown set (given only by an item of the other set) is not shown at all.
- The frame disappears when none is left. The I / II toggle updates it.

**A cell.** Each skill is drawn like a tree cell (64 px wide):

- its 40 px icon;
- its level in the same small square: blue, dashed since no point is invested in it, with the same tooltip;
- then its name under the square (10 px, `--muted`, gold when chosen). There is no tree position to recognise it;
- no arrows.

**An aura given by an item** is a cell of the same frame, at the aura level. Under its name, the mention "Aura" / « Aura » (9 px, small capitals, `--faint`, interface language). A skill given both as a skill and as an aura shows two cells.

A skill chosen then hidden by the toggle keeps its detail in the right column.

**Rows.** A row holds as many cells as fit under the trees of one row:

| Trees on one row | Cells per row |
|---|---|
| three | 10 |
| two | 6 |
| one | 3 |

The tooltip is anchored left in the first cell of a row, right in the last, centred otherwise, as in a tree.

### Chosen skill

- The icon of a skill (in a tree or in the frame of skills from items) is a frameless, backgroundless button. The icon is the visual. Hovered, its frame turns `--gold-dim`. It has the focus outline of the buttons.
- The chosen skill is detailed in the right column. Its icon is framed in `--gold` with a 1 px `--gold` halo, the gold accent of a chosen quest. In the list of skills from items, its name is also in `--gold`.
- Clicking it again, or "Close", gives the column back to the summary of the skills.

### Quests tab

*(quests and waypoints)* `QuestsPanel`. Labelled "Quests and Waypoints" / "Quêtes et points de passage". It is the longest label of the tab bar.

**Two tables**: the quests, then the waypoints.

- They sit side by side when the tab is wide enough for both, stacked otherwise. This is CSS only (`flex-wrap` on the panel), so it follows the width of the tab, not the window. On a sheet in two columns, the tab shares the width with the item card.
- Each table is `flex: 1 1 calc(340px + var(--panel-frame))`, at most `620px + var(--panel-frame)` wide, gap 16.
- They sit side by side from a 748 px tab. Below, they are stacked.
- Both tables always have the same width.

At the threshold, the name column keeps 148 px. No quest or waypoint name takes more than two lines there, in French or in English. In a tab of 828 px, the name column has 188 px.

**Frame**. Each table is a thin box, like the statistics columns. The `table` itself carries the class `panel`:

- `--panel` background, 1 px `--border` border, square corners, padding 10 × 12;
- `border-collapse: separate` with no spacing, since a collapsed table loses the padding of its box;
- the column headers and the act titles are inside the box.

**Inside**, the tables keep the style of the statistics tables:

- 12.5 px, padding 2 × 4, `table-layout: fixed`;
- header 11 px, muted;
- first header upper case with letter spacing, left aligned;
- difficulty headers centred.

**Difficulty columns**. They are 64 px wide each:

- the width of their widest content, plus the padding. The widest content is the header "Cauchemar" (55 px at 11 px, "Nightmare" 52 px), ahead of the mark "✔ ★" (26 px);
- a fixed width lines them up from one table to the other;
- the name column takes the rest.

**Act title row.** Each act opens with a title row: display font, semi-bold, `--gold`, 10 px above, 1 px `--border` rule below. "Act I" … "Act V".

**Quest row:**

- a 36 px quest icon, 6 px before the name;
- a name too long for its column wraps onto a second line, never cut;
- the icon sits in the left padding of the name cell (46 px: 4 + 36 + 6). It has an absolute position and is vertically centred, so it stays beside the name on both lines;
- a quest row is at least 40 px high;
- then one centred cell per difficulty:

  | Mark | Meaning | Colour |
  |---|---|---|
  | **✔** | done | `--text` |
  | **◐** | started | `--muted` |
  | nothing | not started | |
  | **★**, 4 px after the mark | a reward still to collect | the notice yellow `--warn` |

- Every mark carries its meaning in words, in a `title` (help cursor) and an `aria-label` (`role="img"`).

**Waypoint row:** the name (it wraps the same way), then ✔ (`--text`) for an active waypoint, nothing otherwise.

**Hover and choice:**

- Hovered rows (not the act titles) take the `--panel-3` background.
- Quest rows are clickable (pointer cursor, focusable).
- The chosen quest keeps the `--panel-3` background, with a 2 px `--gold` edge on the left of its first cell (gold: selected).

Without quests read: a muted line.

### Right column of the Quests tab

*(quests and waypoints)* `QuestDetails`, instead of the item card: a summary, or the detail of the quest clicked.

**Summary** (nothing chosen): two thin boxes (`.panel`, gap 10), titled "Rewards to collect" then "Unfinished quests" (panel titles).

- In each, one block per difficulty that has something, under a small `--gold` title in the display font (12.5 px), like the act titles.
- Reward line: ★ in the notice yellow `--warn`, the quest name, and the reward label under it (11.5 px, muted, indented 16 px).
- Unfinished line: ◐ started or ○ not started (muted, `title` in words), then the name.
- A difficulty never started (no quest started nor done) holds one muted line, "27 quests not started", rather than 27 lines.
- A panel with nothing to show holds a muted line: "All rewards have been collected", "All quests are completed".

**Detail** (a quest chosen): one thin box, top → bottom:

1. the small framed button "← Summary". A click on the chosen row does the same;
2. the quest icon at 64 px, next to its name (display font, 16 px, `--gold`, letter spacing 0.04em) and its act (muted);
3. what the quest gives (13 px);
4. one row per difficulty: the difficulty (muted, 30 %), then the state in words, then " · " and the reward to collect. Rows are separated by 1 px `--border` rules.

**Legend**. A third thin box (`.panel`) sits on the right, below the summary and below the detail alike (gap 10). It is titled "Legend" / "Légende" (panel title, like the summary panels). It holds one line per mark. Each mark is in its colour of the tables, and the label is muted:

| Mark | Colour | Label |
|---|---|---|
| **✔** | `--text` | "Completed (waypoint: activated)" |
| **◐** | `--muted` | "Started" |
| **○** | `--muted` | "Not started" |
| **★** | notice yellow `--warn` | "Reward to collect" |

- The tables show nothing for "not started". The legend uses the ○ of the summary, so the mark it explains is the one the column shows.
- The marks are decorative there: no `title`, default cursor, hidden from screen readers. The text says it.
- Not shown without quests read.

### Right column of the Skills tab

*(skill trees)* `SkillDetails` (detail of a skill), `SkillsSummary` (summary). Clicking a skill shows information on its level in this column. Never the item card on this tab.

**Summary** (no skill chosen). It is built like the summary of the quests:

1. The muted invitation "Click a skill to see the detail of its level." (12.5 px).
2. Two thin boxes (`.panel`, gap 10), under panel titles:
   - **"Points invested" / « Points investis »**: one row per tree (its name, then its points right-aligned in tabular figures), then a semi-bold "Total" row;
   - **"Skill bonuses from items, weapon set I" / « Bonus de compétences des objets, jeu d'armes I »**: one row per bonus of the shown set, or a muted line "No skill bonus from items." when there is none.

A bonus row shows the bonus ("+2 to All Skills", "+1 to Sorceress Skills", "+2 to Fire Spells", "+1 to Teleport"), then its source, muted:

| Source | Example | Look | Clickable |
|---|---|---|---|
| an item | its name | muted | yes (`button.link`) |
| the own set bonus of an item | "Tal Rasha's Adjudication (set bonus)" | set green | yes |
| a whole set | "Tal Rasha's Wrappings (3 pieces)" | the game's gold | no |

The colours are those of the set lines of the statistics detail. A clickable source opens that item in the Items tab of the sheet, selected and scrolled into view, as an owner link does.

Rows are 12.5 px, separated by 1 px `--border` rules, like the detail of a quest.

**Detail** (a skill chosen). One thin box, built like the detail of a quest:

1. The small framed button "Close" / « Fermer ».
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
   - the block of the level tooltip (`StatSources`: one line per source, then the total), laid in the column instead of floating, with square corners and no shadow;
   - as wide as its text and aligned left (`width: fit-content`, same padding);
   - there, unlike in the tooltip, the item names are clickable links (`button.link`). They open the item in the Items tab. The base and a whole-set bonus stay text.

The hover tooltips of the trees stay non-interactive.

### Floating cards of the Overview

On the Overview, the card of an item floats over the layout. It is the shared card of the application (`ItemCardColumn`) in its floating look ([ui-design.md, 7.9](ui-design.md#itemcardcolumn)).

- **Width**: 300 px. In a window of 1300 px or less, 268 px.
- **Blocks**: the description, the favourite lists, then the set or the copies. They are rounded and 6 px apart. An item in no list has no block of favourite lists.
- **Description**: it is never cut. It has no scroll bar of its own.
- **Band**: it shows the owner, the place and the size of the item. The pin then ✕, both `ghost`, are at its right end.
- **Highlight**: only the tile of the card focused last is highlighted.

**Place of a card when it opens.** The card opens beside the grid or the doll that holds its item, 10 px from it.

| Case | Place of the card |
|---|---|
| the card fits on the right of the grid | on the right |
| it does not fit there | on the left |
| it fits above the bottom of the sheet | its top is level with the top of the grid |
| it would pass the bottom of the sheet | higher |
| it would open exactly on another card | shifted by 24 px, down and to the right |

The card never opens above the tab bar. The shift keeps the band of the other card visible. The card focused last is above the others.

How the user moves, pins and closes a card is in [ui-design.md, section 10](ui-design.md#floating-card-moved-by-its-band).

### Card column of the character sheet

On the Character, Mercenary and Items tabs, the card column shows the card of the selected item. It is on the right of the tab, or under it on a narrow sheet (see "Body of the character sheet"). The card is the shared card of the application (`ItemCardColumn`): a column of three blocks, gap 8, each in its own frame.

| Block | Content | Absent when |
|---|---|---|
| 1. description | a band with the size of the item (`ItemSize`), then the description of the item (`ItemTooltip`) | never. Without a known size, the band alone is absent |
| 2. favourite lists *(favourite lists)* | a band with "★ Favourite lists" and the number of lists, then one chip per list that holds the item (`ItemFavouriteLists`). The name in a chip is a link to this list in Transfer › Favourites | no list holds the item, or the sheet is the one of a backup |
| 3. set, unique or runeword | the pieces of the set of the item (`SetPanel`), or the copies of the unique (`UniquePanel`) or of the runeword on a base of the same family (`RunewordPanel`) | the item is none of these |

The chips of the favourite lists take three lines at most.

**Frame of a block** (`.card-block`). In the card column, the card is docked in its page. So its blocks are square:

- a 1 px `--gold-deep` border, with a 1 px black line around it;
- a near-black background (`rgba(6, 5, 5, 0.97)`) and a shadow.

**Band of the size.** At the top of the description block: "Inventory size: w × h cells", 13.5 px, on the `--panel` background, with a 1 px `--border` line under it.

**Title band** of the second and third blocks (`.card-band`):

- the name on the left, in the display font: 14 px, letter spacing 0.06em, `--gold-pale`, on a dark gradient;
- the name of a set, of a unique or of a runeword keeps the colour of its quality. A unique and a runeword have their 26 px picture before the name;
- the count on the right, in the body font: 12 px, muted. For a set, "n of total owned". For a unique or a runeword, the number of copies;
- a 1 px `--gold-deep` line under the band.

**Copies** (`CopyList`). Under the band of a unique or of a runeword, and under each piece of a set:

- one line per copy, 13 px, on the right of a 2 px `--gold-deep` rule;
- the owner, then the place of the item (muted). The owner is a link to its sheet;
- the folder badge of an archived owner;
- a line never wraps: a long place is cut with an ellipsis;
- the copy whose card is shown is bold, in `--gold-pale`.

**Pieces of a set.** One row per piece, separated by 1 px `--border` rules:

- its 26 px picture, its name (set green, 13.5 px, semi-bold) and its base (12 px, faint);
- its copies, or "Not owned" in italics;
- the piece whose card is shown has a 3 px set-green bar on its left and a light green background.

The description and the other looks of these blocks are in [ui-design.md, 7.9 Recurring blocks](ui-design.md#79-recurring-blocks).

Before a choice, an invitation (centred, faint): "Click an item to see its properties.".
