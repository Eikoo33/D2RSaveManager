# Interface design: character sheet

[← Index](../../llm.md)

The visual and interaction design of the character sheet. It is section 7.3 of [ui-design.md](ui-design.md), which holds the palette, the buttons and the other screens. Its components are described in [frontend-character-sheet.md](frontend-character-sheet.md).

## Contents

- [7.3 Character sheet (`CharacterDetail`, `CharacterLayout`, `EquipmentDoll`, `ItemGrid`, `FreeSpacePanel`)](#73-character-sheet-characterdetail-characterlayout-equipmentdoll-itemgrid-freespacepanel)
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
  - [Card column of the character sheet](#card-column-of-the-character-sheet)

## 7.3 Character sheet (`CharacterDetail`, `CharacterLayout`, `EquipmentDoll`, `ItemGrid`, `FreeSpacePanel`)

The sheet is a column of the drawer height (padding 16 × 18, gap 10). Top → bottom:

1. **Header** (below).
2. The partial-read error line (`.error-text`), when the save was read partially. Then the **carry-limit warnings** (below).
3. **Files line** (12 px, faint): file names and date.
4. **Free-space strip** (below).
5. **Body** (below).

The action bar is in the **Items** tab (see "Tabs" below).

### Header of the character sheet

Left → right, aligned to the top, gap 14:

1. **Class portrait**, 76 px: radius 10, 2 px border in the class colour, shadow. When there is no image, the abbreviation at 26 px.
2. **Title block** (takes the rest), top → bottom:
   - the name (h2, 22 px, class colour);
   - "class · level · game version" (muted);
   - a line of state badges (mule, dead, ladder, archived in…), gap 6, wrapping, 8 px above;
   - the two **gold pills** (character, personal stash), on their own line.
3. On an archived character, the **button that puts it back in play** ("Back to active mules" / "Back to active characters"):
   - a framed `primary` button, aligned to the top like the rest, visible on every tab;
   - it takes at most 40 % of the header width. In a narrow sheet, its label wraps onto two lines rather than squeezing the name and the badges;
   - absent on an active character and on the read-only sheet of a backup.
4. On a hardcore character, the **hardcore banner**: 26 × 37 px, with the drawing and colours of section 7.2. It hangs from the top edge of the sheet, just before ✕.
5. ✕ (`ghost`) at the top right.

### Carry-limit warnings

*(item move)* `CarryConflicts`, `p.carry-conflict`.

- One line per game "carry1" group held several times in the inventory. A "carry1" group is the value of the `carry1` column of the game table `uniqueitems.txt`. The game lets a character carry only one unique of the same group.
- Warning yellow `#ffcc66`, a 3 px yellow bar on the left, padding-left 10, like the partial-move warning of "Move to…".
- Nothing when there is no conflict.

### Free-space strip (`FreeSpacePanel`)

Mules only. In the **Overview** tab, above the grids.

- Full width, framed (radius 8, `--panel-2`), padding 8 × 10, 13 px.
- First wrapping line: "N free cells of M" in bold, then "Inventory a / b · Stash c / d" (muted).
- Second wrapping line: "Fits:" followed by one entry per item size (gap 12, 12 px). An entry shows:
  - the size drawn cell by cell (5 px cells);
  - "w×h";
  - the count in bold.
- A size that fits nowhere is at 45 % opacity.
- Hovering or focusing a size draws its free spots in the grids.

### Body of the character sheet

A two-column grid that takes the remaining height, never less than its content (`flex: 1 0 auto`). The **tabs** are on the left. The item list of the Items tab keeps its minimum height (`--list-min-height`, 300 px). Below that, the whole sheet scrolls.

**Columns** *(mercenary information)*:

| Window width | Left column | Card column (right) | Gap |
|---|---|---|---|
| 1200 px and more | `minmax(0, 1fr)`: all the width the card column leaves | **360 px** | 32 |
| **under 1200 px** | the same | 300 px | 20 |

**Left column** *(character sheet in tabs)*, top → bottom:

1. the tab bar;
2. the `MoveSelectionBar` (the bar of the picked items), right under it, whatever the tab;
3. the panel of the tab shown.

Without a layout (still loading), the list is alone in the left column.

**Card column.** It spans the whole height of the body, its top level with the tab bar. Its content is sticky: card, size, set and unique panels (see "Card column of the character sheet").

### Tabs

In the style of the header navigation tabs (`.tabs`, the active one gold, `.on`). Roles `role="tablist"` / `tab` / `tabpanel`.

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
- The selection and the weapon set are shared by the tabs.
- The statistics and the layout are not collapsible.

**Overview**:

- the free-space strip of a mule;
- then three columns, as the owner layout of the Transfer tab:
  1. the equipment doll of the character (weapon sets I / II), with the doll of the mercenary right below it (no doll for a mule);
  2. the inventory, with the cube below it;
  3. the personal stash.
- The three columns sit on one row, with no empty band. They wrap on a narrow window.

**Character**:

- its level and experience bar at the top. It is drawn as on the mercenary card, at the same width (460 px at most). It is absent when the experience is unknown;
- then its doll and its statistics.

**Mercenary**: its identity card, its doll and its statistics. There is no repeated "Character" / "Mercenary" title: the tab names them.

**Items**:

- the action bar: `MoveMenu`, then the filter field, taking the rest, 160 px at least;
- then the list, which takes the rest of the height (`flex: 1 0 var(--list-min-height)`);
- ↑ / ↓ move through it when the focus is in this tab.

### Layout panels

`CharacterLayout`, in the Overview tab, with no collapsible title. The `MoveSelectionBar` *(item move)* is under the tab bar.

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
| mercenary | when the character has a mercenary or mercenary items. In the Transfer tab, a mule's mercenary (when it has one) stays alone in the first column |
| cube | only for a non-mule character who owns a Horadric Cube (item code `box`), in the inventory or the personal stash |

**Panels inside a column.** Each panel is framed (`.panel`, section 3). Inside a column the panels stack (gap 12).

- The first panel gives the column its width.
- The following ones take their share of its content, frame excluded: `calc((100% − --panel-frame) × cols / first panel cols + --panel-frame)`.
- So the cube (3 columns) has 30 % of the inventory's content width, and both have the same cell size.

**Cell size.** Cells are **34 px at most and 18 px at least**, the same in every column, Layout grids and dolls alike.

- On the sheet, each column starts from the width of the panel frame (`flex-basis: var(--panel-frame)`). It grows in proportion to its number of cell columns (`flex-grow: cols`). Its width stays between `cols × 18` px and `cols × max` px, plus the frame.
- Past 18 px the columns wrap to the next line.
- Larger cells (64 px) would be too big: they push the item list out of reach.
- In the Transfer tab, the columns have a fixed width of `cols × 34` px plus the frame, and wrap without shrinking.
- The left column of the body has a width of its own. So the Layout columns reach their 34 px width by themselves.
- The dolls of the wearer blocks force their ideal width with `width: 100vw` on `.column`, whose `flex-basis` is fixed. So their `max-content` is the 34 px width.

**Panel title.** 11.5 px, upper case, muted, 5 px below, followed by the count in parentheses. The equipment title carries the **I / II** weapon-set toggle on its right end. The toggle appears only when a secondary weapon exists. Its buttons are `ghost small`, 1 × 8 px, the active one gold.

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

### Item list

In the Items tab, under the action bar. It scrolls. Its 12 px right padding keeps the scroll bar away from the buffer button.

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

**States of the row.** The **whole row** carries the states. Checkbox and buffer button are inside the highlighted line.

| State | Look |
|---|---|
| hover | `--panel-3` background |
| shown item | `#2a2118` background, gold-dim border |
| picked item | gold border (it wins over gold-dim) |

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
- the 6 px bar;
- "Experience: 96,746,406 (28%)";
- full bar and "(max level)" at level 99.

**Framed statistics**. Each statistics column of the Character and Mercenary tabs is a framed panel exactly like the equipment panel next to it (`.panel`).

- Its title is inside the frame, in the panel-title style (11.5 px, upper case, `--muted`).
- It is aligned at the top with the equipment panel.
- The widths above include the frame.

### Wearer blocks

*(mercenary information)* The Character tab and the Mercenary tab each hold one wearer block: the doll and the statistics of their wearer.

- **First row**: the doll, then the main statistics. They wrap. The doll keeps its ideal width (cells of 34 px). It shrinks down to cells of 18 px before the statistics go under it.
- **Second row**: Resistances and Others (see "Character tab" above).
- The Mercenary block starts with the identity card and ends with the Auras panel (below).

### Mercenary card

`MercenaryCard`, 460 px wide at most, so that the experience bar stays close to its labels. Top → bottom:

1. **Name** in gold (17 px), with the `dead` badge pill when dead, as on the character header.
2. **"Desert Mercenary · Act 2 · Hell"**: the hire difficulty at its end.
3. **Variant skill**:
   - its icon: 32 px, 1 px `--border` border, radius 4, centred on the line;
   - the variant name as the tooltip of the icon;
   - then the level of that skill with its items: "lvl 20", in `--text`, in `--blue` when the items raise it, `help` cursor;
   - hovering the level opens the detail block of the statistics (`StatSources`). The left edge of the block is aligned on the left edge of the level. The level sits near the left of the card, so the block extends to the right;
   - "Prayer lvl 20" as text when the skill has no image;
   - the line is absent without variant nor level.
4. **"Level 94"** (13 px).
5. **Experience bar**, 6 px: a pill, `--panel-2` background, `--border` border, filled in `--gold-dim`. Under it, at 12 px in tabular figures, "Experience: 1,250,000 (50%)". Full bar and "(max level)" at the maximum level.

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

*(character statistics)* `StatsPanel` draws the three statistics tables of a wearer, each in its framed column of the Character or Mercenary tab. In order: main statistics, resistances, then speeds, find and reductions (Others).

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
- It is a block of its own because the native `title` cannot hold a table.

### Auras of the mercenary

*(mercenary auras)* `MercenaryAuras`. On the Mercenary tab, a framed panel like the statistics panels, titled "Auras" (`.panel-title`).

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
- The chosen aura is `.selected`. It has a gold frame and glow, as a chosen skill of `SkillTreesPanel`, and its name is in gold.
- Its detail in the right column is `SkillDetails`.

**Width of the panel.** It is the row's, never past the right edge of the statistics panel. The body of the Mercenary tab has an explicit width per tier of the tab.

| Width of the container | Rows | Width of the body | The Auras panel ends at |
|---|---|---|---|
| 796 px or more (default) | the second row (440 + 16 + 340) has Resistances and Others side by side | at most 796 px | the right edge of Others |
| under 796 px | the second row wraps | at most 586 px: the first row (doll of 6 columns, 230 px, + 16 + 340) | |
| under 796 px, mule without doll | | at most 440 px: the Resistances | the right edge of Resistances |
| under 586 px | the first row wraps too: doll, then Statistics under it | at most 440 px, with or without doll | the right edge of Resistances, or of the tab when it is narrower |

- Under 586 px, the Resistances are the widest panel: wider than the doll, even with 8 columns.
- A width that fits the content is not used. It would count Resistances at their content width. Others would then wrap under Resistances, and the Auras panel would pass the Statistics panel.
- Known limit: the full 8-column doll (298 px) appears when a mercenary item is outside its four slots. With that doll and a tab between 654 and 796 px wide, the doll is slightly shrunk to fit the 586 px.
- The CSS rules that set these widths: [frontend.md](frontend.md).

### Skills tab

*(skill trees)* `SkillTreesPanel`. Labelled "Skills" / "Compétences", between Mercenary and Quests and Waypoints. Not offered for a mule.

**Weapon-set toggle.** Above the trees sits the I / II weapon-set toggle of the equipment doll. It has the same buttons, with the shown set in `--gold` and a `--gold-dim` border. It is shared with the other tabs.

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

- Each tree is a framed `.panel`, of fixed width. Its panel title, centred, is the tree name.
- Each is a grid of 3 columns of 64 px × 6 rows of 84 px.
- They wrap onto several lines when the tab is narrower than the three (about 690 px), like the tables of the Quests tab (`flex-wrap`, gap 16).

Why rows of 84 px:

| Row height | Result |
|---|---|
| 72 px | too tight: after a cell's 58 px (40 px icon, 2 px gap, 16 px level square), only about 14 px of arrow stayed visible down to the next row |
| 96 px | stretched the trees too far down |
| 84 px | leaves about 26 px |

### A skill in a tree

**Icon.** 40 px, 1 px `--border` frame, 4 px radius, `--panel-2` behind, 4 px from the top of its cell. The name is in the `title`. Without an image, the skill name is written small (9 px, muted) in the same frame.

**States of the icon:**

| State | Look |
|---|---|
| level 0 in the shown set | dimmed: partly greyed and darkened (`brightness(0.45)`), like an unlearned skill in the game. Never transparent, so that the arrows stay hidden under it |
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
  - opaque `--panel-3` background, 1 px `--gold-dim` frame, 3 px radius;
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

- In the style of a tree frame (`panel`, title centred): "Skills from items" / « Compétences des objets ».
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

*(quests and waypoints)* `QuestsPanel`. Labelled "Quests and Waypoints" / "Quêtes et points de passage". It is the longest label of the tab bar, which wraps onto a second line when the column is too narrow.

**Two tables**: the quests, then the waypoints.

- They sit side by side when the tab is wide enough for both, stacked otherwise. This is CSS only (`flex-wrap` on the panel), so it follows the width of the tab, not the window. The tab shares the sheet with the item card.
- Each table is `flex: 1 1 calc(340px + var(--panel-frame))`, at most `620px + var(--panel-frame)` wide, gap 16.
- They sit side by side from a 748 px tab, which is about a 1720 px window with the character list open. Below, they are stacked.
- Both tables always have the same width.

At the threshold, the name column keeps 148 px, and no quest or waypoint name, French or English, takes more than two lines. At a 1800 px window (tab of about 828 px), the name column has 188 px.

**Frame**. Each table is framed like the panels of the sheet. The look of `.panel` is rewritten on the `table` itself:

- `--panel` background, 1 px `--border` border, `--radius` radius, padding 10 × 12;
- `border-collapse: separate` with no spacing, since a collapsed table loses its radius;
- the column headers and the act titles are inside the frame.

**Inside**, the tables keep the style of the statistics tables:

- 12.5 px, padding 2 × 4, `table-layout: fixed`;
- header 11 px, muted;
- first header upper case with letter spacing, left aligned;
- difficulty headers centred.

**Difficulty columns**. They are 64 px wide each:

- the width of their widest content, plus the padding. The widest content is the header "Cauchemar" (55 px at 11 px, "Nightmare" 52 px), ahead of the mark "✔ ★" (26 px);
- a fixed width lines them up from one table to the other;
- the name column takes the rest.

**Act title row.** Each act opens with a title row: Georgia, `--gold`, 10 px above, 1 px `--border` rule below. "Act I" … "Act V".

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
  | **★**, 4 px after the mark | a reward still to collect | the notice yellow `#ffcc66` |

- Every mark carries its meaning in words, in a `title` (help cursor) and an `aria-label` (`role="img"`).

**Waypoint row:** the name (it wraps the same way), then ✔ (`--text`) for an active waypoint, nothing otherwise.

**Hover and choice:**

- Hovered rows (not the act titles) take the `--panel-3` background.
- Quest rows are clickable (pointer cursor, focusable).
- The chosen quest keeps the `--panel-3` background, with a 2 px `--gold` edge on the left of its first cell (gold: selected).

Without quests read: a muted line.

### Right column of the Quests tab

*(quests and waypoints)* `QuestDetails`, instead of the item card: a summary, or the detail of the quest clicked.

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

**Legend**. A third framed panel (`.panel`) sits on the right, below the summary and below the detail alike (gap 10). It is titled "Legend" / "Légende" (panel title, like the summary panels). It holds one line per mark. Each mark is in its colour of the tables, and the label is muted:

| Mark | Colour | Label |
|---|---|---|
| **✔** | `--text` | "Completed (waypoint: activated)" |
| **◐** | `--muted` | "Started" |
| **○** | `--muted` | "Not started" |
| **★** | notice yellow `#ffcc66` | "Reward to collect" |

- The tables show nothing for "not started". The legend uses the ○ of the summary, so the mark it explains is the one the column shows.
- The marks are decorative there: no `title`, default cursor, hidden from screen readers. The text says it.
- Not shown without quests read.

### Right column of the Skills tab

*(skill trees)* `SkillDetails` (detail of a skill), `SkillsSummary` (summary). Clicking a skill shows information on its level in this column. Never the item card on this tab.

**Summary** (no skill chosen). It is built like the summary of the quests:

1. The muted invitation "Click a skill to see the detail of its level." (12.5 px).
2. Two framed panels (`.panel`, gap 10), under panel titles:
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

   - The "Type" row gives the element: "Fire", "Cold", "Lightning", "Poison", "Magic" / « Feu », « Froid », « Foudre », « Poison », « Magique ». It is in the game colour of that damage (`--dmg-*`), as in the damage detail of the mercenary. There is no row for a skill without such damage.
   - The level row of the shown set is highlighted like a chosen quest row: `--panel-3` background, 2 px `--gold` rule on the left.
4. Last, when the shown set gives a level:
   - a small Georgia `--gold` title, "Level composition, weapon set I" / « Composition du niveau, jeu d'armes I »;
   - the block of the level tooltip (`StatSources`: one line per source, then the total), laid in the column instead of floating;
   - as wide as its text and aligned left (`width: fit-content`, same padding);
   - there, unlike in the tooltip, the item names are clickable links (`button.link`). They open the item in the Items tab. The base and a whole-set bonus stay text.

The hover tooltips of the trees stay non-interactive.

### Card column of the character sheet

The right column, top → bottom:

1. `ItemTooltip` (the item card);
2. `ItemSize`: a "Size: w × h" line, 13 px, 8 px above;
3. `SetPanel` (the set of the item);
4. `UniquePanel` (the copies of a unique);
5. `RunewordPanel` (the copies of a runeword on a base of the same family).

Before a choice, an invitation (centred, faint).
