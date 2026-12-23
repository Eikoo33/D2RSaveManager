# Front end: character sheet

[← Index](../../llm.md)

The character sheet of the web application: its components, their props and events. It is a part of [frontend.md](frontend.md), which describes the rest of the front end. Its visual design is in [ui-design-character-sheet.md](ui-design-character-sheet.md).

## Contents

- [Character sheet](#character-sheet)
  - [Structure of the sheet](#structure-of-the-sheet)
  - [Header of the sheet](#header-of-the-sheet)
  - [Tabs of the sheet](#tabs-of-the-sheet)
  - [Panels](#panels)
    - [Overview](#overview)
    - [Character](#character)
    - [Mercenary](#mercenary)
  - [Skills](#skills)
    - [Components of the tab](#components-of-the-tab)
    - [Weapon-set toggle](#weapon-set-toggle)
    - [Trees](#trees)
    - [Arrows](#arrows)
    - [Level square](#level-square)
    - [Skills from items](#skills-from-items)
    - [Selection of a skill](#selection-of-a-skill)
    - [Right column on the Skills tab](#right-column-on-the-skills-tab)
    - [`SkillsSummary`](#skillssummary)
    - [`SkillDetails`](#skilldetails)
    - [Clickable items](#clickable-items)
    - [Language](#language)
  - [Quests](#quests)
    - [Two tables](#two-tables)
    - [Selection of a quest](#selection-of-a-quest)
    - [Right column on the Quests tab](#right-column-on-the-quests-tab)
  - [Items](#items)
  - [Selection and width of the columns](#selection-and-width-of-the-columns)
    - [Shared state of the tabs](#shared-state-of-the-tabs)
    - [Scrolling](#scrolling)
    - [Widths](#widths)
  - [Backup mode](#backup-mode)
    - [Reading](#reading)
    - [What stays and what goes](#what-stays-and-what-goes)
    - [Layouts and panels](#layouts-and-panels)
    - [Selection and buffer untouched](#selection-and-buffer-untouched)
  - [Free-space strip](#free-space-strip)
  - [Layouts](#layouts)
    - [Panels of a layout](#panels-of-a-layout)
    - [Grid sizes repeated in the front end](#grid-sizes-repeated-in-the-front-end)
    - [Hidden items](#hidden-items)
    - [Counts in the panel titles](#counts-in-the-panel-titles)
    - [Centred pages](#centred-pages)
    - [Frames and columns](#frames-and-columns)
    - [Parts](#parts)
    - [Unusable items](#unusable-items)
  - [List of items by location](#list-of-items-by-location)
  - [Wearer blocks](#wearer-blocks)
    - [Character tab](#character-tab)
    - [Stat panels](#stat-panels)
    - [Widths of the stat columns](#widths-of-the-stat-columns)
    - [Mercenary tab](#mercenary-tab)
    - [`MercenaryCard`](#mercenarycard)
    - [`ExperienceBar`](#experiencebar)
    - [`MercenaryAuras`](#mercenaryauras)
    - [`SkillDetails` for an aura](#skilldetails-for-an-aura)
  - [Statistics](#statistics)
    - [Columns](#columns)
    - [`StatsPanel`](#statspanel)
    - [Formats and labels](#formats-and-labels)
    - [Detail by source](#detail-by-source)
    - [Charm sources](#charm-sources)
  - [Defense and damage of the mercenary](#defense-and-damage-of-the-mercenary)
    - [Lines of `StatSources`](#lines-of-statsources)
  - [Floating cards of the Overview](#floating-cards-of-the-overview)
  - [Preview](#preview)
    - [`ItemTooltip`](#itemtooltip)
    - [Requirements not met](#requirements-not-met)
  - [Shared components of the sheet](#shared-components-of-the-sheet)
    - [`ItemCardColumn`](#itemcardcolumn)
    - [`CopyList` and `CopiesPanel`](#copylist-and-copiespanel)
    - [`GoldLine`](#goldline)
    - [`ViewSelector` and `weaponSets.ts`](#viewselector-and-weaponsetsts)
    - [`PickMark`](#pickmark)

## Character sheet

(`CharacterDetail`, [`EF-PERS-05`](../functional/functional-specification.md#ef-pers-05), [`EF-PERS-06`](../functional/functional-specification.md#ef-pers-06))

### Structure of the sheet

`CharacterDetail` renders one `section.detail`. The tab bar is a child of the sheet, above the body. The number of columns of the body depends on the tab and on the width of the sheet:

| Tab | Sheet of 800 px or more | Sheet narrower than 800 px |
|---|---|---|
| Overview | one column | one column |
| the other tabs | two columns | one column |

On the Overview, the cards of the items float over the body.

```mermaid
flowchart TD
  sheet["CharacterDetail: section.detail"]
  sheet --> header["header: portrait, name, badges and slot marks, two GoldLine, restore button, slot actions, HardcoreBanner, close button"]
  sheet --> lines["partial-read line, CarryConflicts, modification line"]
  sheet --> bar["div.subtabs: the tab bar"]
  sheet --> body["div.body: one column on the Overview; two columns on the other tabs, one under 800 px of sheet"]
  body --> left["div.tabs-column"]
  body -- "Overview" --> floating["div.item-cards: one floating ItemCardColumn per open card"]
  body -- "other tabs" --> right["div.preview-column"]
  left --> pickbar["MoveSelectionBar"]
  left --> panel["div.tab-panel: the tab shown"]
  panel --> overview["Overview: FreeSpacePanel, CharacterLayout"]
  panel --> character["Character: ExperienceBar, CharacterLayout part equipment, three StatsPanel"]
  panel --> mercenary["Mercenary: MercenaryCard, CharacterLayout part mercenary, three StatsPanel, MercenaryAuras"]
  panel --> skills["Skills: SkillTreesPanel"]
  panel --> quests["Quests and Waypoints: QuestsPanel"]
  panel --> items["Items: MoveMenu, filter, list"]
  right --> rquests["Quests tab: QuestDetails"]
  right --> rskills["Skills tab: SkillDetails or SkillsSummary"]
  right --> raura["Mercenary tab, aura chosen: SkillDetails"]
  right --> rcard["otherwise: ItemCardColumn, or the invitation"]
```

The sheet stands in a window of its page. The parent gives the frame, with the global class `window` of `style.css`:

| Parent | Element |
|---|---|
| `CharactersView` | `aside.drawer.window` |
| `BackupSheet` | a `PopWindow` with a set height: the dialog is the frame |

### Header of the sheet

From left to right, then top to bottom:

1. the class portrait at 76 px, at the top left (`CLASS_IMAGE`, `classColor` border). Without an image, it shows the first two letters of the class name;
2. the name in the class colour (`h2.sheet-name`). The global class `sheet-name` of `style.css` gives it the display font;
3. the level;
4. the status badges: Mule, dead (for a hardcore character), Ladder, Archived in …, `HomonymBadge`. The last one marks a character present in several folders. The `.badges` line is rendered only if one of them is shown;
   - a hardcore character has no badge. It carries the `HardcoreBanner` (26 × 37 px). The banner hangs from the top edge of the header, just before ✕ ([`EF-MOD-04`](../functional/functional-specification.md#ef-mod-04), see [frontend.md](frontend.md#hardcore-banner));
5. on a separate line below (`.badges.gold`, 6 px under the status badges), two [`GoldLine`](#goldline):

   | `place` | `amount` | Text (en / fr) |
   |---|---|---|
   | `character` | `character.gold` | "Character:" / « Personnage : » |
   | `personalStash` | `character.stashGold` | "Personal stash:" / « Coffre personnel : » |

6. for an archived character, the button that puts it back in play (`button.primary.restore`, [EF-ARC-02](../functional/functional-specification.md#ef-arc-02)). The read-only mode of a backup has no such button ([Backup mode](#backup-mode)). The button stands right of the title block, before the hardcore banner and ✕. It shows on every tab:
   - its label depends on `mule` (`isMule(name)` of `store.ts`):

     | Character | Key | English / French |
     |---|---|---|
     | mule | `detail.backToActiveMules` | "Back to active mules" / "Remettre dans les mules actives" |
     | other | `detail.backToActiveCharacters` | "Back to active characters" / "Remettre dans les personnages actifs" |

   - a click calls `restore()`, which runs `moveCharacters` of `dialogs.ts`: the move to the active folder `''`, its message, the offer to force while the game runs, or the refusal;
   - once the move is done, the sheet emits `close`.

**Slots of the header.** The window that shows the sheet can add to its header through two named slots:

| Slot | Where it goes | What `BackupSheet` puts there |
|---|---|---|
| `marks` | in the line of the status badges, after them. The `.badges` line is then rendered even without a status badge | the day of the backup and the mark "Read only" |
| `actions` | right of the title block, after the button that puts an archived character back in play, before the hardcore banner and ✕ | the button **Restore** and the result of a restore |

- The header wraps (`flex-wrap`). So an element of the full width in `actions` goes on a line of its own, under the others.
- `CharactersView` fills neither slot.

Under the header come, in order:

1. the partial-read line;
2. `CarryConflicts`: a warning. It has one line per "one per inventory" group of the game that the inventory holds several times. Each line names the items of the group. Without a conflict, nothing shows (see [Carry-limit warnings](frontend.md#carry-limit-warnings));
3. the modification line (`div.files`). Its text is `detail.modified` ("modified {date}" / « modifié le {date} »). Its `title` is `detail.fileList` ("Files: {files}" / « Fichiers : {files} »). It lists the files of the character;
4. the tab bar (`div.subtabs`), across the whole sheet;
5. the body (`.body`):
   - on the Overview, it has one column (class `whole`). The [floating cards](#floating-cards-of-the-overview) are over it;
   - on the other tabs, it is a grid of two columns. The tab shown is on the left (`.tabs-column`). The item preview is on the right (`.preview-column`) and stays visible when scrolling;
   - on the other tabs of a sheet narrower than 800 px, it has one column. The preview is then under the tab (see [Selection and width of the columns](#selection-and-width-of-the-columns)).

This document calls `.preview-column` the right column, whatever its place.

### Tabs of the sheet

(character sheet in tabs)

The tab bar is a `div.subtabs` with `role="tablist"`. It is a direct child of the sheet, between the modification line and `.body`. Each tab is a button with `role="tab"` and `aria-selected`. Only `aria-selected="true"` tells the open tab.

Style of the bar:

| Rule | Where | What it does |
|---|---|---|
| `button[role='tab']` | `style.css`, global | the look of a tab, shared with the tabs of the application header: plain text in the display font, the gold line and the gem of the open tab |
| `.subtabs` | `style.css`, global | a wrapping flex, on a line as wide as its content |
| `.subtabs` | `textures.css`, global | the line becomes a gold strip, 4 px high. The gold line and the gem of the open tab move up by 1 px to lie on it |
| `.subtabs` | scoped style of `CharacterDetail` | the sizes of the tabs of the sheet, through the variables below |

The global rule reads three variables. The sheet sets them:

| Variable | What it sets | Default of `style.css` | On the sheet | Sheet narrower than 800 px |
|---|---|---|---|---|
| `--tab-side` | padding on each side of a tab | 14 px | `clamp(6px, calc((100cqi - 724px) / 12), 12px)` | 7 px |
| `--tab-size` | size of the letters | 13.5 px | the default | 12 px |
| `--tab-spacing` | letter spacing | 0.1em | the default | 0.04em |

- `100cqi` is the width of the sheet. `section.detail` is the query container (`container-type: size`).
- The narrow case is an unnamed container query, `@container (width < 800px)`, on the same container. The same query puts the body in one column.
- The widths and the reason of the formula: [ui-design-character-sheet.md, Tabs](ui-design-character-sheet.md#tabs).

| Tab (en / fr) | i18n key | Shown when |
|---|---|---|
| Overview / Vue globale | `detail.tab.overview` | always |
| Character / Personnage | `detail.tab.character` | always |
| Mercenary / Mercenaire | `detail.tab.mercenary` | the character has a mercenary block (`showMercenary`: `mercenary`, `mercenaryStats`, `hasMercenary` or mercenary items); hidden otherwise, not disabled |
| Skills / Compétences | `detail.tab.skills` | not a mule (`isMule`); skill trees |
| Quests and Waypoints / Quêtes et points de passage | `detail.tab.quests` | not a mule (`isMule`); quests and waypoints |
| Items / Objets | `detail.tab.items` | always |

The left column of the body (`.tabs-column`) holds, from top to bottom:

1. `MoveSelectionBar`, the bar of the move selection (see [Selection of the items to move](frontend.md#selection-of-the-items-to-move));
2. one panel (`div.tab-panel`, `role="tabpanel"`).

Which tab is shown:

- the chosen tab (`tab`) is not remembered. It is Overview when the sheet opens and whenever the character id changes. A reload of the same character keeps it;
- the shown tab (`shownTab`) is Overview when the chosen tab is no longer offered:
  - Mercenary, when the character has no mercenary any more;
  - Skills or Quests, when the character has become a mule.

While the sheet is read, every tab but Items shows "Loading…" (`loading`).

### Panels

#### Overview

1. For a mule, the free-space strip (`FreeSpacePanel`) comes first.
2. Then one whole `CharacterLayout`, with no `part` and no `movable`. It receives `hidden`, `hidden-items`, `has-mercenary`, `highlight`, `v-model:weapon-set`, `selected-id` and `@select`.

The layout has three columns:

| Column | Content |
|---|---|
| 1 | the character's doll, with its I / II weapon-set toggle, and the mercenary's doll right below it |
| 2 | the inventory, with the Horadric Cube right below it |
| 3 | the personal stash |

- The mercenary's doll is shown only when the character has a mercenary or mercenary items.
- The cube is shown only when the character owns one.
- A mule has no doll at all: only the inventory and personal stash columns.
- The columns stand on one row (no empty band between dolls and grids).
- They take the whole width of the sheet. No column is reserved for a card. An open card covers the grids beside its own.
- Cells measure from 18 to 34 px, the same size in every column.

A click on an item opens its card over the layout (see [Floating cards of the Overview](#floating-cards-of-the-overview)).

#### Character

The character's wearer block (`section.wearer.character`), rendered once `stats` is read. See [Wearer blocks](#wearer-blocks).

#### Mercenary

The mercenary's wearer block (`section.wearer.mercenary`).

### Skills

(skill trees)

#### Components of the tab

| Component | Props and events | What it does |
|---|---|---|
| `SkillTreesPanel` | `skills`: `CharacterDetail.skills`, read with the sheet; `v-model:weapon-set`: the `weaponSet` of the sheet, shared with the other tabs; `selectedId`; event `select` | draws the weapon-set toggle (a [`ViewSelector`](#viewselector-and-weaponsetsts)), the three trees and the frame of the skills from items |
| `SkillsSummary` | `skills`, `weaponSet`, `classId` (`character.classId`); event `pick` | right column when no skill is chosen |
| `SkillDetails` | `skill`: the `SkillCell` or `ItemSkillLine`; `tree`: its `SkillTree`, `null` for a skill from items; `weaponSet`: the set shown; events `back`, `pick` | right column for the chosen skill |
| `StatSources` | the source lines (`sources[weaponSet]` here) and the `total`; `pickable`; `itemTexts` | the composition of a level, in a tooltip or laid in the column |

#### Weapon-set toggle

- Above the trees stands the I / II toggle of the weapon set (`.swap`). It is a [`ViewSelector`](#viewselector-and-weaponsetsts) bound to `weaponSet`. Its options come from `weaponSetOptions()`, like those of the toggle of the equipment doll.
- Its prop `show-label` writes its name above the buttons: `layout.weaponSets`, "Weapon set" / « Jeu d'armes ».
- It is right-aligned with the trees: the toggle and the trees share a `.trees-block` as wide as the trees.
- `@container skill-trees` queries cap the width of `.trees-block` to the trees of the first row (see [ui-design.md, Skills tab](ui-design-character-sheet.md#skills-tab)).
- The frame of the skills from items is inside `.trees-block` too, under the trees.

#### Trees

- The three trees (`skills.trees`) stand side by side and wrap (`flex-wrap`).
- Each tree is a framed `.panel` titled with the tree name.
- Its grid is fixed: 3 columns of 64 px × 6 rows of 84 px.
  - The row height is the `ROW` constant, passed to the CSS as the `--row` variable of `.grid`, so that the arrows and the grid share one row height.
  - Why 84 px: [ui-design.md, Skills tab](ui-design-character-sheet.md#skills-tab).
- Each skill is placed by `grid-area: row / column`.
- Its icon measures 40 px (`skillIcon(icon)`, the skill name as `alt` and `title`).
- Without an image, the name is written in the same frame (`.no-image`).
- The icon is dimmed (`.unlearned`) when the level is 0 for the weapon set shown.

#### Arrows

- An SVG of the size of the grid draws the arrows, under the skill cells.
- One arrow (`line.arrow`, arrowhead `marker`) goes from the centre of the icon of each prerequisite (`requires`) to the point where the centre-to-centre segment enters the skill's icon.
- When the target skill has no point invested, its arrow gets `.inactive` (grey, `--faint`). It also gets the tree's second marker, `skill-arrow-<k>-inactive`, whose head is grey.
- "No point invested" means `base` 0, even with a level from items, whatever the weapon set shown.
- A prerequisite that is not in the tree has no arrow (TASK-55).

#### Level square

Under each icon, the level `levels[weaponSet]` is written in a small square, in the interface colours, over the arrows.

| Case | Display |
|---|---|
| level 0 | nothing |
| level above `base` | `.raised` (blue) |
| `base` 0 and level above 0 | `.from-items` on the cell: icon half-dimmed, level square dashed |

- Hovering or focusing the square (`tabindex="0"`) shows `StatSources` with `sources[weaponSet]` and the level as total, one at a time.
- The tooltip is anchored left in column 1 (`.anchor-left`), right in column 3 (`.anchor-right`), centred otherwise.
- The level square keeps its own focus and tooltip, outside the selection button.

#### Skills from items

The frame `section.item-skills.panel` "Skills from items" / « Compétences des objets » (`skills.fromItems`) stands under the trees, inside `.trees-block`.

- It lists the computed `itemSkills`: the skills of `skills.itemSkills` whose `levels[weaponSet]` is above 0.
- A skill given only by an item of the other set is not shown.
- The frame disappears when no skill is left. Switching the set updates it.
- Its cells `.skill.item-skill` form a grid `.cells` of 64 px columns: 10, 6 or 3 per row by container query.
- The tooltip is anchored by `:nth-child` on the first and last cell of a row.
- Each cell holds, in order:
  1. the `button.pick` icon;
  2. the `.level` square, always `.raised`, with the same tooltip. The cell is always `.from-items`, since an `ItemSkillLine` has no points;
  3. the `.name`.

An item aura is a cell of the same frame:

- it is an `ItemSkillLine` whose `aura` is true, from the game stat `item_aura` (the aura that an item gives when equipped);
- its level is the one written on the item: "Level 1 Fanaticism Aura When Equipped" is shown as an out-of-class skill;
- its cell has the class `item-aura`;
- under its name, the cell shows the mention `span.aura` `skills.aura` ("Aura" / « Aura », interface language).

The same skill id may come twice (the skill from items, then the aura). Each cell has its own key, tooltip and selection.

#### Selection of a skill

`SkillTreesPanel` has the prop `selectedId` and the event `select`.

- A real `button.pick` (`type="button"`, `aria-pressed`) wraps the icon of each tree skill, learned or not. It also wraps the icon of each skill from items.
- Enter and Space work natively.
- A click emits `select` with the selection key of the skill, or `null` on the skill already chosen.
- The chosen cell (`.skill`) or line (`.item-skill`) has the class `selected`.

The selection key is `skillKey(skill)` of `skillKeys.ts`:

| Skill | Key |
|---|---|
| tree skill | `tree-<id>` |
| skill from items | `item-<id>` |
| item aura | `aura-<id>` |

So a skill and the aura of the same id are chosen apart. So are a tree skill and an item aura of its class. The `v-for` keys and the hovered tooltip of the frame use this key too.

`CharacterDetail` keeps the key (`selectedSkill`):

- the watcher on `shownTab` that resets `selectedQuest` resets it too. Leaving the tab or changing character forgets it;
- `chosenSkill` looks it up by `skillKey` in the skills of the sheet just read: the trees first, then `itemSkills`. So a reload follows it;
- a key no longer present gives the column back to the summary;
- a switch of weapon set can hide a chosen skill from items. The skill stays detailed, since it is still in `itemSkills`. The frame shows it chosen again when its set comes back.

#### Right column on the Skills tab

| Case | Right column |
|---|---|
| a chosen skill is found | `SkillDetails` |
| otherwise | `SkillsSummary`; never the card of the item chosen before, which the other tabs show again |

- "Close" in `SkillDetails` goes back to the summary.
- The empty-column invitation `detail.pick` is kept by the other tabs.

#### `SkillsSummary`

From top to bottom:

1. the invitation `skills.detail.pick` ("Click a skill to see the detail of its level." / « Cliquez sur une compétence pour voir le détail de son niveau. », `p.hint`);
2. a framed panel `.points`, titled `skills.summary.points` ("Points invested"), holding `table.points`:
   - one row per tree: its name and the sum of the `base` of its skills;
   - then `tr.total` (`skills.summary.total`) with their sum;
3. a framed panel `.bonuses`, titled `skills.summary.bonuses` ("Skill bonuses from items, weapon set {set}", `{set}` = I / II), holding `table.bonuses`:
   - one row per `SkillBonus` of `skills.bonuses[weaponSet]`, in the order received;
   - each row gives the bonus worded by kind, then its source;
   - without bonus, the muted line `skills.summary.noBonus` ("No skill bonus from items.", `.none`) replaces the table.

Wording of a bonus, by kind:

| Key | Text | Use |
|---|---|---|
| `skills.bonus.allSkills` | "+{value} to All Skills" | all skills |
| `skills.bonus.classSkills` | "+{value} to {cls} Skills" | `{cls}` is the class of the character, from `skills.class.<class>` (`amazon` … `warlock`, by `classId`) |
| `skills.bonus.anyClassSkills` | "+{value} to class skills" | a class id outside the eight |
| `skills.bonus.tree`, `skills.bonus.skill`, `skills.bonus.otherSkill` | "+{value} to {target}" | |
| `skills.bonus.elementSkills` | "+{value} {target}" | kind `elementSkills` (see below) |
| `skills.bonus.aura` | "Level {value} {target} Aura When Equipped" / « Aura {target} de niveau {value} quand équipé » | kind `aura` (see below) |

- Kind `elementSkills` comes from the game stat `item_elemskill`, which raises every skill of a damage element. Its `target` is the game text without the value, e.g. "to Fire Skills" / « aux compétences de Feu ».
- Kind `aura` gives one row per item that gives an aura. Its `target` is the skill name and its `value` the aura level. This is the game wording.

Source of a bonus:

- it uses the keys of the statistics detail: `stats.source.item` / `ownSetBonus` / `setBonus`, with `{name}` and `{pieces}`;
- an own set bonus row is `.q-set`;
- a whole set row is `.q-set-bonus`, in the game's gold (`ÿc4`, the colour code of the game texts);
- the source of a bonus with an `itemId` (an item, or the own set bonus of an item) is a `button.link`. It emits `pick` with that id;
- a whole-set bonus (`itemId` null) stays plain text.

#### `SkillDetails`

From top to bottom:

1. the framed button `skills.detail.close`, which emits `back`;
2. the icon at 64 px (`skillIcon`, or the name written in the frame, `.no-image`), next to the name (`h4.detail-name`) and its origin (`.origin`). The global class `detail-name` gives the name the display font. The origin is:
   - a tree skill: the tree name;
   - a skill from items: `skills.detail.fromItems`;
   - an item aura: `skills.detail.aura`, "Aura given by an item" / « Aura donnée par un objet », interface language;
3. `table.facts`, with these rows in order:

   | Row | Key | Shown when |
   |---|---|---|
   | type of damage | `skills.detail.element` ("Type" / « Type ») | `element` is not null, for any skill, of a tree or from items |
   | required level | `skills.detail.requiredLevel` | tree skill |
   | prerequisites | `skills.detail.requires`: the names of `requires`, comma separated | tree skill with prerequisites |
   | points invested | `skills.detail.base` | tree skill |
   | level, one `tr.level` per weapon set | `skills.detail.level`, `{set}` = I / II; the shown set is `.shown` | always |

   The value of the type row is `skills.element.<element>`: "Fire" / « Feu », "Cold" / « Froid », "Lightning" / « Foudre », "Poison" / « Poison », "Magic" / « Magique ». Its cell is a `td.damage.<element>`. This global class of `style.css` gives it the `--dmg-*` colour.

   An aura, like any skill from items, has no "Points invested" row;
4. when the level of the shown set is not 0, `.composition`:
   - the title `skills.detail.composition` (`h5.sub-title`);
   - `StatSources` (`sources[weaponSet]`, the level as total). It is the component of the tooltip, laid in the column (`position: static`, no shadow, `pointer-events: auto`);
   - with its prop `pickable`, the name of an item line is a `button.link`, and `SkillDetails` re-emits its `pick`.

#### Clickable items

- `SourceLine.itemId` and `SkillBonus.itemId` carry the `ItemRecord.id` of the item for the sources `item` and `ownSetBonus`. They are null for `setBonus` and `base`.
- `CharacterDetail` handles the `pick` of `SkillsSummary` and `SkillDetails` with `showItem(itemId)`. This is the path shared with the `focus` prop (an item asked by another screen):
  1. the Items tab opens;
  2. the filter is cleared;
  3. the item's group opens;
  4. the item is selected and scrolled into view.
- An id absent from the list does nothing.
- The tooltips of the trees and of the list of skills from items leave `pickable` off: their compositions stay plain text.

#### Language

The site texts follow the interface language (`t`). The game texts follow the item language (`tItem`).

| Text | Language |
|---|---|
| the title `skills.fromItems` | item |
| the game texts of `SkillsSummary`: `skills.bonus.*`, `skills.class.*`, the source labels | item |
| the invitation of `SkillsSummary` and its titles and labels `skills.summary.*` (points, total, bonuses, noBonus) | interface |
| the element value of `SkillDetails` (`skills.element.*`) | item |
| the compositions, of the tooltips and of the detail | item: `StatSources` with its prop `itemTexts`, which renders all its labels with `tItem` instead of `t` |
| the tab name, the I / II weapon-set toggle, the mention `skills.aura` of an item aura, "Close" (`skills.detail.close`), the invitation `skills.detail.pick` at the top of the summary | interface: they belong to the site |
| every label of `SkillDetails`: `skills.detail.fromItems`, `skills.detail.aura`, `element`, `requiredLevel`, `requires`, `base`, `level` and the heading `composition` | interface |
| the skill, tree and prerequisite names, the element value and the composition lines | item |

- The Statistics tab and the mercenary card leave `itemTexts` off.
- The skill and tree names come from the backend.

### Quests

(quests and waypoints)

`QuestsPanel` has the prop `quests`: `CharacterDetail.quests`, read with the sheet.

#### Two tables

- `table.quests` and `table.waypoints` stand side by side when the panel is wide enough, stacked otherwise (`flex-wrap`).
- Each `table` carries the global class `panel` of `style.css`, which frames it (see [ui-design.md, Quests tab](ui-design-character-sheet.md#quests-tab)).
- Both have the style of the statistics tables:
  - `table-layout: fixed`;
  - three difficulty columns of 64 px in both, headed `stats.normal` / `stats.nightmare` / `stats.hell`;
  - names wrap onto a second line rather than being cut. The quest icon is absolutely positioned in the left padding of `th.name`.

`table.quests` (first header `quests.quest`):

- one `tbody` per act. Its first row `tr.act` is the act title (`th.act-title`, `quests.act`, Roman numeral: "Act I" / "Acte I");
- then one row per quest:
  1. its icon (`img.quest-icon`, `alt` = the name), 36 px;
  2. its name;
  3. one cell per difficulty, holding the state mark and, when `reward` is set, the reward mark.

The quest icon comes from `questIcon(id)` of `questIcons.ts`, built like `skillIcons.ts`. The images are `src/assets/quests/<id>.png`, named after the API id `a1q1` … `a5q6` (act 1 quest 1 … act 5 quest 6). An unknown id has no image.

| Mark | Element | Meaning |
|---|---|---|
| ✔ | `span.state.<state>` | done |
| ◐ | `span.state.<state>` | started |
| nothing | | not started |
| ★ | `span.reward` | a reward to collect |

- The state mark has `role="img"`, and `title` and `aria-label` in words (`quests.state.*`).
- The reward mark has `title` and `aria-label` `quests.reward.pending` / `imbue` / `socket` / `scroll` / `personalize`. The last one is Anya's personalization.

`table.waypoints` (first header `quests.waypoints`) is grouped by act the same way. An active waypoint has a cell ✔ (`title` / `aria-label` `quests.waypoint.active` / `inactive`).

When `quests` is empty (sections not read), the panel shows the muted line `quests.none` "Quests unreadable for this character".

#### Selection of a quest

`QuestsPanel` has the prop `selectedId` and the event `select`.

- Each quest row (`tr`, not the act titles nor the waypoints) has `tabindex="0"` and `aria-selected`. The chosen quest has the class `selected`.
- A click, Enter or Space emits `select` with its id. The default scrolling is prevented.
- On the quest already chosen, it emits `null`, which goes back to the summary.
- `CharacterDetail` keeps the id (`selectedQuest`). A watcher on `shownTab` resets it. Leaving the tab forgets it. A change of character forgets it too, since the sheet goes back to the Overview.

#### Right column on the Quests tab

`QuestDetails` (props `quests`, `selectedId`; event `back`) replaces the item card (`ItemCardColumn`, or the invitation `detail.pick`).

| Case | Right column |
|---|---|
| no quests read | the same muted `quests.none`; no legend |
| no quest chosen, or an id absent from `quests` | the summary, then the legend |
| a quest chosen | its detail, then the legend |

The `.column` wraps the summary or detail and the legend: flex column, gap 10.

**Summary**:

1. a `.rewards` panel (`quests.summary.rewards`):
   - one `.difficulty` block per difficulty that has some rewards (`h5.sub-title`, `stats.*`);
   - one line per quest whose `reward` is set: ★, its name, and under it the reward label `quests.reward.*`;
   - otherwise the muted `quests.summary.noReward`;
2. an `.unfinished` panel (`quests.summary.unfinished`):
   - per difficulty, the quests whose state is not `done`, with their mark and name. The mark is a `span.state` (`role="img"`, `title` / `aria-label` `quests.state.*`): ◐ started, ○ not started;
   - otherwise `quests.summary.allDone`;
   - a difficulty where **no quest is started nor done** (never played, typically Hell) holds a single muted line `quests.summary.untouched` "{count} quests not started" instead of 27 lines.

**Detail** (`.quest-detail`):

1. the framed small button `quests.summary.back` "← Summary", which emits `back`;
2. the icon at 64 px;
3. the name (`h4.detail-name`);
4. the act (`quests.act`);
5. what the quest gives and who gives it (`quests.rewardOf.<id>`, one key per quest `a1q1` … `a5q6`, see `business-rules.md`);
6. one table row per difficulty: `stats.*`, and the state in words followed by the reward to collect (`Completed · Charsi’s imbue available`).

**Legend** (`.legend` panel), below the summary or the detail, in both modes:

- title `quests.legend` "Legend" / "Légende";
- one `li` per mark: the mark (`span`, `aria-hidden="true"`, with the classes of the tables), then its label.

| Mark | Classes | Label |
|---|---|---|
| ✔ | `state done` | `quests.legend.done` "Completed (waypoint: activated)" / "Terminée (point de passage : activé)" |
| ◐ | `state started` | `quests.state.started` (existing key) |
| ○ | `state notStarted` | `quests.state.notStarted` (existing key) |
| ★ | `reward` | `quests.reward.pending` (existing key) |

### Items

The Items tab (`.tab-panel.items`) holds, from top to bottom:

1. the action bar (`.actions`):
   - `MoveMenu` ("Archive to…" for an active character, "Move to…" for an archived one);
   - the filter `input.filter`;
2. the list (`.list`).

The up / down arrows are listened to on this panel only (`@keydown="onKey"`). `onKey` comes from `useListKeys` (`listKeys.ts`), shared with the stash sheet and the Items view ([frontend.md](frontend.md)).

### Selection and width of the columns

#### Shared state of the tabs

- The selected item (`selected`) is shared by every tab.
- Selecting an item in a doll, the grids or the list shows its card. The card floats on the Overview. It is in the right column on the other tabs.
- `selected` is a computed value over the floating cards:
  - reading it gives the item of `front`, the card that had the focus last;
  - writing an item opens the card of this item;
  - writing `null` closes the cards without a pin.
- So the item chosen on any tab has its card on the Overview.
- The pinned cards are kept from one tab to the next.
- The selection survives a tab change.
- An item asked for by another screen (`focus`) switches to the Items tab.
- The weapon set (`weaponSet`) is shared by the two dolls of the character (Overview and Character) and by the Skills tab.

#### Scrolling

The tables below are about the tabs with a right column. The Overview has no right column. Its whole sheet scrolls, and the floating cards scroll with it.

What each element does:

| Element | Sheet of 800 px or more (two columns) | Sheet narrower than 800 px (one column) |
|---|---|---|
| the list (`.list.scroll`) | scrolls inside itself | scrolls inside itself |
| height of the list | the rest of the height of the Items tab, 300 px at least | 300 px |
| the whole sheet (`section.detail.scroll`) | scrolls when a tab does not fit in the window | scrolls when the tab and the preview do not fit in the window |
| place of the right column (`.preview-column`) | right of the tab | under the tab, 14 px lower |
| height of the right column | the whole height of the body, without enlarging it | the height of its content |
| the preview (`.preview`) | sticks to the top of the visible part | scrolls with the sheet |
| a preview longer than the visible part | scrolls inside itself | scrolls with the sheet |

The CSS that does it:

| Element | Two columns | One column |
|---|---|---|
| `.list` | `flex: 1 0 var(--list-min-height)`, `contain: size` | the same |
| `.body` | | `align-content: start`, `row-gap: 14px` |
| `.preview-column` | `contain: size` | `contain: none` |
| `.preview` | `position: sticky`, `max-height: min(100%, 100cqh)` | `position: static`, `max-height: none` |

In one column, `align-content: start` keeps the rows of the body at the height of their content. This is why the list is 300 px high.

In one column, selecting an item does not scroll the sheet to the preview.

#### Widths

- The left column takes all the width the preview leaves (`minmax(0, 1fr)`). On the Overview, it takes the whole width.
- The Layout grids keep cells from 18 to 34 px like every part (`MIN_CELL_PX` / `MAX_CELL_PX` of `CharacterLayout`).
  - Their columns grow by themselves to their maximum width, because the left column has a width of its own.
- The dolls of the wearer blocks keep their 34 px ideal width through the `.wearer-doll :deep(.column)` rule of `CharacterDetail`.

On a narrower screen, the layout shrinks:

1. the cells shrink down to 18 px;
2. then the panels wrap.

The preview has a fixed width of 360 px. In a window 1200 px wide or less, it is 300 px (`--preview-width` of `.body`). Its blocks only take the height of their content.

**One column.** Under 800 px of sheet, the body is a single column (`grid-template-columns: minmax(0, 1fr)` in `@container (width < 800px)`). The preview then takes the full width of the sheet.

- The query measures the content of `section.detail`, its scroll bar included.
- A row of the item list needs 384 px. The threshold leaves this width to the left column.
- The sum is 384 + 32 (`--column-gap`) + 360 (`--preview-width`) + 10 (scroll bar) = 786 px. It is rounded up to 800 px.
- In `CharactersView`, the sheet is under 800 px when the window is under about 1382 px. This width is computed from the widths of the CSS.
- In `BackupSheet`, the sheet has the width of its window, 900 px at most. It keeps two columns at that width.

### Backup mode

(restore from a backup)

A read-only sheet of a character of a dated backup. `BackupSheet` shows it in a window over the Backups tab (see [frontend.md](frontend.md#sheet-of-a-character-of-a-backup)).

#### Reading

- The optional prop `backupDay` is the name of the folder of a dated backup (`YYYYMMDD-<mode>`: year, month, day, then the game mode).
- With it, the sheet is read with `api.backupCharacter(backupDay, character.folder, character.name)` instead of `api.character`.
- Without `backupDay`, the sheet is unchanged.
- `BackupSheet` fills the slots `marks` and `actions` of the header (see [Header of the sheet](#header-of-the-sheet)). The sheet itself has no button that restores the character.

#### What stays and what goes

The sheet is then read-only. This is decided once, at set-up (`readOnly`).

| Stays | Goes |
|---|---|
| every tab | the header button that puts an archived character back in play, and `MoveMenu` (the filter stays) |
| selecting an item: list, dolls, grids (Ctrl+click only selects it) | the selection checkbox, and its empty `.pick` cell |
| the item cards, with their band (the owner is plain text), and the Skills / mercenary details | `MoveSelectionBar` |
| | `BufferToggle` and `BufferMark` |
| | the star of the favourite lists (`ItemFavourites`, TASK-26) and `FavouriteMark` |
| | the favourite lists block of the card (`ItemFavouriteLists`, TASK-56) |

#### Layouts and panels

- The sheet passes `readOnly` to its layouts: each `CharacterLayout` hands it to its `ItemGrid` and `EquipmentDoll`.
- So their tiles carry neither `BufferMark` nor `FavouriteMark` (TASK-26). They carry no [`PickMark`](#pickmark) either, and their `aria-pressed` stays false.
- The sheet passes `readOnly` to `ItemCardColumn`:
  - the card has no `ItemFavouriteLists` block;
  - the band of a floating card names the owner without a link. The card keeps its pin, its ✕ and its move;
  - it hands `readOnly` to `SetPanel`, `UniquePanel` and `RunewordPanel`. These panels then show without navigation;
  - their `CopyList` renders the owners as plain text. These owners are those of the current saves;
  - `OwnerLink` with `plain` shows the name and the detail, with no `.owner-link`, no `role`, `tabindex`, `title`, click nor Enter.
- The set members and the copies are still listed.
- The layouts of the sheet are never `movable`, in either mode.

#### Selection and buffer untouched

The move selection (`selection.ts`) and the buffer (`moveBuffer.ts`) are never touched:

- no `prunePicks` after the read, since an item of the backup can have the id of an item of the live character;
- no `isPicked`: no ticked checkbox, no `.list.checking`, no tick on a tile;
- no `followBuffer`: the buffer is not read;
- no `followFavourites`: the favourite lists are not read.

### Free-space strip

([`EF-MULE-02`](../functional/functional-specification.md#ef-mule-02), [`EF-MULE-03`](../functional/functional-specification.md#ef-mule-03), [`RG-MULE-01`](../functional/functional-specification.md#rg-mule-01))

The free-space strip is `FreeSpacePanel`, computed by `freeSpace.ts`. The sheet shows it for a mule only. The Transfer tab shows it for every character (see [Owner panels](frontend-item-move.md#owner-panels-ownerpanel)).

- Each item size is drawn cell by cell.
- `mule.fits` ("Room left for:" / « Place pour : ») starts the line of the sizes.
- On the sheet, a help line is always visible under the sizes (`p.fits-help`, key `mule.fitsHelp`). It says what the numbers mean and how to see the spots. The Transfer tab shows it on one side only (`help` prop).
- On the sheet, the strip has a frame. The Transfer tab removes it (`plain` prop).
- Hovering or focusing a size sends its spots (`fits[].spots`) to `CharacterLayout` through the `highlight` event.
- `CharacterLayout` draws them in `ItemGrid` (`highlight` prop): a 2 px dashed green border (`--spot-line`) on a very light green fill (`--spot-bg`). This green is distinct from the green of sets.

### Layouts

The layouts are drawn by `CharacterLayout`, in the Overview, Character and Mercenary tabs. Each item is drawn at its real size and position.

#### Panels of a layout

| Panel | Size | Shown when |
|---|---|---|
| equipment doll (`EquipmentDoll`) | 8×7 grid, with an I / II toggle for the weapon sets in its title | not a mule |
| mercenary doll (`EquipmentDoll`) | 6×5: weapon, head, torso, left hand; full doll if an item is elsewhere | the character has a mercenary (`hasMercenary`) or mercenary items, except for a mule |
| inventory | 10×4 | always |
| Horadric Cube | 3×4, right below the inventory on the sheet, below the personal stash in the Transfer tab | see below |
| personal stash | 10×10 | always |

- Panels have 18 to 34 px per cell on the sheet, 24 to 34 px in the Transfer tab. They wrap if the column is narrow.
- The I / II toggle is a [`ViewSelector`](#viewselector-and-weaponsetsts) with the prop `compact`, in the `.swap` of the equipment title. It is rendered only when slot 11 or 12 of the doll holds an item (`hasSwap`). Hidden items count.
- In `EquipmentDoll`, each item keeps its inventory size `invWidth × invHeight`, capped to that of the slot and centred (`tileSize`).
- `CharacterLayout` takes the required `name` of the character.
- As in every view, the cube panel is shown only when both hold:
  - an item of code `box` (the Horadric Cube) is among the items (inventory or personal stash);
  - the name is not a mule's (`isMule`).

#### Grid sizes repeated in the front end

The backend defines the grid sizes once (`d2r-core` `placement::Grid`), but does not serve them. The front end repeats them in five places, which must change together:

| File | Where |
|---|---|
| `CharacterLayout.vue` | `grid('inventory', …, 10, 4)`, `grid('cube', …, 3, 4)` and `grid('stash', …, 10, 10)` |
| `StashDetail.vue` | `STASH_COLS` / `STASH_ROWS` |
| `StashTabs.vue` | `STASH_COLS` / `STASH_ROWS` |
| `ItemMoveDialog.vue` | `GRID_SIZES` |
| `freeSpace.ts` | `GRIDS` |

#### Hidden items

(features "potion images" and "hidden consumables", [`RG-OBJ-01`](../functional/functional-specification.md#rg-obj-01), [`RG-DEP-18`](../functional/functional-specification.md#rg-dep-18))

`CharacterLayout` takes `hiddenItems` (`CharacterDetail.hiddenItems`). They are the miscellaneous items hidden by the [`showMiscItems`](configuration.md#showmiscitems) setting: potions, tomes, scrolls, keys, quivers, throwing potions, ears and real quest items. `CharacterDetail`, `OwnerPanel` and `ItemMoveDialog` read them.

Each one is drawn as an item tile, with its image (`itemTypeIcon`: `assets/bases/index.json`). Without a game image, the tile shows the pictogram of its category. These have no game image:

| Code | Item |
|---|---|
| `elx` | the Elixir |
| `bkd` | the Key to the Cairn Stones |
| `g34` | The Golden Bird |
| `luv` | The Black Tower Key |
| `0sc` | the Scroll of Knowledge |

Where they are drawn:

- those of the grids, in their grid;
- those of the equipment (a quiver in a hand: slots 5 / 12, or 4 / 11), on the character's doll, for the weapon set they belong to. A hidden item in slot 11 or 12 shows the I / II toggle;
- with the red background of `unusable` when listed there;
- the Character tab passes them too, for its doll.

What can be done with them:

- they are selectable: their card shows on the sheet, and when hovered in the Transfer tab;
- they are draggable and pickable for "Move to…" like any tile;
- a pick kept across tabs survives the reread of its owner: `prunePicks` receives items and hidden items;
- `ItemMoveDialog` finds a picked hidden item again among the hidden items of the reread sheet or stash;
- dropping a hidden item on the buffer panel, a shared stash or a doll shows the backend refusal like any refused drop.

What they never get:

- a row in the list;
- a pick checkbox;
- a buffer button (`BufferToggle` is only on the rows);
- a place in a count (panel titles, equipment count included).

Hatched cells:

- a hidden cell that holds a served hidden item is not hatched. `unservedCells` of `hiddenItems.ts` finds these cells by comparing location, x and y;
- the other hidden cells stay hatched (title `layout.hidden`, "Miscellaneous item (not listed)" / "Objet divers (non listé)") and count as taken.

#### Counts in the panel titles

- Each panel title shows the number of items it holds, "(N)" (`span.faint`): equipment, mercenary, inventory, cube and personal stash.
- The equipment counts every equipped item, both weapon sets included, whichever set is shown.
- Hidden items are never counted.

#### Centred pages

(TASK-26)

`style.css` defines `--page-width` (1180 px) and the class `.centred-page`.

- `.centred-page` centres the content of an element on `--page-width` by widening its left and right padding: `max(22px, calc((100% - max) / 2 + 22px))`.
- The element keeps its full width, so a scroll container keeps its scroll bar at the edge of the window.
- A sub-tab bar with the same class lines up with the content below it.
- It is used by the Transfer tab. The Backups and Scans pages use the class `window-page`, which has the same maximum width.

#### Frames and columns

- A panel of a layout is a `section.grid-block`: a `div.panel-title`, then its `ItemGrid` or its `EquipmentDoll`. It has no frame. The recessed look belongs to the grid and to the slots of the doll (see [ui-design-character-sheet.md, Layout panels](ui-design-character-sheet.md#layout-panels)).
- The global `.panel` rule of `style.css` frames the other blocks of the sheet: the statistics columns, the Auras panel, the skill trees, the quest tables. `--panel-frame` is the width its border and its padding take (26 px).
- The panels are laid out in columns (`.column`). `columnStyle` gives a column its width from the cell columns of its first panel. `panelWidth` gives a panel under the first one its share of this width. So its cells keep the same size.
- The columns depend on `movable`:

  | Where | Columns |
  |---|---|
  | Overview of the sheet | [equipment + mercenary] [inventory + cube] [personal stash] |
  | Transfer tab (`movable`) | [equipment + mercenary] [inventory + personal stash + cube] |

- For a mule, the full layout has no doll on the sheet. With `movable`, it shows only the mercenary's doll, when it has one.
- The `.wearer-doll :deep(.column)` rule of `CharacterDetail` gives the column of a wearer's doll its ideal width.

#### Parts

(mercenary information)

The optional prop `part: 'equipment' | 'mercenary'` renders one part only.

| `part` | Renders | Used by |
|---|---|---|
| `equipment` | the character's doll; none for a mule | Character tab |
| `mercenary` | the mercenary's doll, titled "Equipment (N)" (`layout.equipment`), inside the Mercenary block; nothing without a mercenary | Mercenary tab |
| none | everything | Overview of the sheet, `OwnerPanel` of the Transfer tab |

- The sheet mounts one instance at a time and relays its `select` event.

#### Unusable items

(feature "unusable items")

`CharacterLayout` takes two lists:

| Prop | Source | Goes to |
|---|---|---|
| `unusable` | `CharacterStats.unusableItems`, one list of item ids per weapon set | the list of the weapon set shown goes, as the `unusable` prop, to the character's doll and to the grids. In the grids, only the charms of the inventory can be in this list |
| `mercenaryUnusable` | `MercenaryStats.unusableItems` | the mercenary's doll |

- `ItemGrid` and `EquipmentDoll` give these tiles the class `unusable`: red background `--unusable-bg`, see `ui-design.md`.
- Only `CharacterDetail` passes them (its three tabs). The Transfer tab, `OwnerPanel` and `ItemMoveDialog` never do.

### List of items by location

The Items tab lists the items by location, in collapsible groups.

- The belt is collapsed by default, and so is the equipment for a mule.
- The state of the groups is kept in `localStorage`, key `d2r.collapsedGroups`, or `d2r.collapsedGroups.mule` for a mule.

Keyboard:

- the up / down arrows walk through the items of the expanded groups, in the displayed order (`navigable`);
- `onKey` listens to them on the panel of the Items tab, including from the filter;
- the walk is bounded to the first and the last item;
- ↓ with no selection takes the first item;
- after `nextTick`, `scrollIntoView({ block: 'nearest' })` brings the `.item.sel` row of the `listEl` list into view;
- the preview and the layout follow the selection;
- arrows pressed in the "Move to…" list (`<select>` of `MoveMenu`) are left to it.

### Wearer blocks

(mercenary information)

Each wearer has its own tab (character sheet in tabs).

#### Character tab

From top to bottom:

1. the character's level and experience (character sheet in tabs), only when `CharacterDetail.experience` is not null:
   - `div.character-xp`: a flex column, with a 2 px gap, a 13 px font, a 460 px maximum width and a 10 px bottom margin. The mercenary card (`.merc-card` of `MercenaryCard`) has the same five values;
   - `ExperienceBar` with the level `character.level` and the three numbers of `experience`;
2. `.wearer.character`, in two rows:
   - first row, `.wearer-body`: the character's doll and its I / II toggle on the left, then its main statistics next to it (one `.stats-column.stats-main`, title "Statistics", `StatsPanel only="main"`);
   - second row, across the whole width of the tab and 12 px under the first: `div.stats-columns.stats-row`, with Resistances and Others side by side. They come from `STAT_ROW`. Each is a `.stats-column` with its title, its `StatsPanel` and the class of its part, `stats-resistances` / `stats-others`.

For a mule: no doll, and the same two rows.

#### Stat panels

- Every stat column of the Character and Mercenary tabs is a `.stats-column.panel` (global `.panel` frame of `style.css`).
- Its title is its first child, `h4.panel-title`. The global `.panel-title` rule of `style.css` styles it, with margin and weight reset for an `h4`.
- The widths include the frame (`box-sizing: border-box`).
- Look and alignment: [ui-design.md, Character tab](ui-design-character-sheet.md#character-tab).

#### Widths of the stat columns

- `.character .stats-columns` is a wrapping flex. Each column is `flex: 0 1 <width>`, its width set by its class `stats-main`, `stats-resistances` or `stats-others`.
- The widths, and why they are fixed: [ui-design.md, Character tab](ui-design-character-sheet.md#character-tab).
- The container of the main statistics next to the doll is based on 340 px.
- The columns wrap one under the other when the tab is narrower, without horizontal scroll.
- A column shrinks below its width only when the tab itself is narrower.
- The Mercenary tab has the same rows and widths: the rules are shared by both tabs.
- Inside each block, the doll and the statistics are a wrapping flex.
- `.stats-columns` is a wrapping flex in both tabs.
- `.wearer-body > .stats-columns` is `flex: 0 1 340px`.

#### Mercenary tab

Shown when the character has a mercenary (`mercenary`, `mercenaryStats`, `hasMercenary` or mercenary items). It holds `.wearer.mercenary`, from top to bottom:

1. `MercenaryCard`, when `mercenary` is not null;
2. `div.merc-body`, with the rows of the Character tab:
   - the `.wearer-body`, with its doll and `.stats-column.panel.stats-main` (`stats.main`, `StatsPanel only="main"`). This panel is the only one given `defense` and `damage`, for the combat table;
   - then `div.stats-columns.stats-row`, with Resistances and Others (`STAT_ROW`, `StatsPanel :only`). Their data are `mercenaryStats.base`, `.equipped` and `.equippedSources`, for a single weapon set;
   - then `MercenaryAuras`.

No doll for a mule.

#### `MercenaryCard`

Prop `mercenary: MercenaryInfo`. From top to bottom:

1. the name (`h3.merc-name.detail-name`), a gold title of 17 px. The global class `detail-name` gives it the display font;
2. the `dead` badge (`span.badge.dead`) when the mercenary is dead;
3. "{kind} · Act {act} · {difficulty}" (`.merc-kind`, `mercenary.kindLine`). The hire difficulty is worded through `stats.normal` / `stats.nightmare` / `stats.hell`;
4. the variant line (`.merc-hire`), not rendered when there is neither variant nor skill level:
   - the icon of the variant skill (`img.skill-icon`, 32 px, `skillIcon(variantSkill)` of `skillIcons.ts`, the variant name as `title` and `alt`);
   - without an image, the variant name as text ("Jab lvl 20"); the variant is omitted when empty;
   - then the level of the variant skill with its items (`span.skill-level.detailed`, `chars.level` "lvl 20", `--text`). It is `raised`, in `--blue`, when above `variantSkillLevel`. It is hidden at 0;
   - hovering the level opens `StatSources` over `variantSkillLevelSources`, with the `mouseenter` / `mouseleave` of `StatsPanel`. It opens to the right: `.skill-level :deep(.sources) { right: auto; left: 0 }`;
5. "Level {n}" (`experience.level`), then its `ExperienceBar`.

#### `ExperienceBar`

| Prop | What it is |
|---|---|
| `level` | the level |
| `experience` | the experience points |
| `levelExperience` | the experience at the start of the level |
| `nextLevelExperience: number \| null` | the experience of the next level; null at the maximum level |

- It is shared by `MercenaryCard` and the Character tab.
- It is a fragment: its elements are the direct children of its parent.
- Its keys `experience.*` serve both.

It renders:

1. "Level {n}" (`.xp-level`, `experience.level`);
2. a `role="progressbar"` bar (`.xp-bar` / `.xp-fill`, `experience.bar`) from `levelExperience` to `nextLevelExperience`, percent rounded down;
3. "Experience: {xp} ({percent}%)" (`.xp-text`, `experience.text`, `formatNumber`).

At the maximum level (`nextLevelExperience` null): a full bar and "Experience: {xp} (max level)" (`experience.max`).

#### `MercenaryAuras`

(mercenary auras)

| Prop or event | What it is |
|---|---|
| prop `auras: MercenaryAura[]` | the auras of the mercenary |
| prop `selectedId?: string \| null` | the `skill` of the chosen aura, highlighted `.selected` |
| event `pick: [itemId]` | a source of an aura was clicked |
| event `select: [skill: string \| null]` | an aura was chosen; `null` on the chosen aura again |

Placement:

- the Mercenary tab renders it inside `div.merc-body`, after `.wearer-body` and the `.stats-row` (`.merc-auras-row`, 12 px above);
- only when `mercenary` is not null;
- nothing is rendered when `auras` is empty.

Content: a framed `div.panel.merc-auras`, titled `h4.panel-title` (`mercenary.auras`, "Auras" in both languages). Then comes one `.aura` per aura, in the order of the API:

1. `.aura-head`:
   - the icon `skillIcon(aura.skill)`, the aura name as `alt`, or the name alone without an image;
   - the name, in the item language as served;
   - the level `chars.level`, in `--blue`;
2. `.aura-sources`, indented 38 px under the name. It holds one `button.link` per source, comma-separated. A click emits `pick` with its `itemId`.

`CharacterDetail` answers `pick` with `selectItem(itemId)`: the item is selected on the mercenary doll and its card is shown in the right column. The tab is unchanged.

Selection of an aura:

- the icon (or the name without an image) is a `button.pick` with `aria-pressed`;
- `CharacterDetail` keeps `selectedAura`. The watch of `shownTab` clears it, so leaving the tab or changing character forgets it;
- `chooseAura` clears the selected item;
- `selectMercenaryItem` / `selectItem` clear the aura;
- `chosenAura` reads it back from the reloaded sheet. When it is gone, the usual column comes back;
- on the Mercenary tab, `.preview` shows `SkillDetails` instead of the item card.

Width of the panel:

- `.merc-body` has an explicit width per tier of the tab. The widths, the tiers and the known limit are in [ui-design.md, Auras of the mercenary](ui-design-character-sheet.md#auras-of-the-mercenary).
- `.mercenary` is the `merc-wearer` inline-size container.
- The first rule is `@container merc-wearer (width < 796px)`.
- The rule under 560 px is a second `@container merc-wearer (width < 560px)` rule, after the first, so that it wins.

#### `SkillDetails` for an aura

`SkillDetails` accepts a `MercenaryAura` as `skill`, recognised by `'skill' in s`. Then `tree` and `weaponSet` are optional, `null` and `0` by default.

- the icon comes from `skill`;
- the origin is `skills.detail.aura`;
- the Type row shows when `element` is not null;
- one level row (`skills.detail.levelNoSet`, "Level" / « Niveau »);
- the composition (`skills.detail.compositionNoSet`, "Level composition" / « Composition du niveau », `StatSources` `pickable`);
- no weapon-set nor tree rows.

### Statistics

(character statistics; in the Character and Mercenary tabs, not collapsible)

#### Columns

The statistics are rendered once the sheet is read, in sub-columns (`.stats-columns`).

- In both tabs, `.stats-columns` is a fixed-width wrapping flex. It wraps on a narrow window.
- Each sub-column is a framed `.stats-column.panel` with an `h4.panel-title`.
- Each holds a `StatsPanel` with `only` set to its part.

| Column | Key | Data |
|---|---|---|
| Statistics | `stats.main` | `CharacterDetail.stats`: `base`, `equipped[weaponSet]`, unused stat and skill points |
| Resistances | `stats.resistances` | the same; generated from `STAT_ROW` |
| Others | `stats.others` | the same; generated from `STAT_ROW` |

The Mercenary tab has the same three columns, under the same keys, when `mercenaryStats` is not null. Their data are the `base` and `equipped` of `mercenaryStats`, without points (see [Wearer blocks](#wearer-blocks)).

- The weapon set is the one of the I / II toggle of the character's doll. The Overview, Character and Skills tabs share it. `CharacterLayout` exposes it as `v-model:weapon-set` (`defineModel`, 0 by default). The sheet keeps it in `weaponSet`. The wearer of the preview uses it too (see [Preview](#preview)).

#### `StatsPanel`

| Prop | What it is |
|---|---|
| `base` | the values without items |
| `equipped` | the values with items |
| `points` (optional) | the unused stat and skill points |
| `only: 'main' \| 'resistances' \| 'others'` (required) | renders that part alone |
| `sources: StatBreakdown` (optional) | the detail by source, see below |
| `defense`, `damage` (optional) | the mercenary's combat table, see [Defense and damage of the mercenary](#defense-and-damage-of-the-mercenary) |

Main table: "Base" / "With items" (`stats.base`, `stats.equipped`). Its rows are in the order of the game's character screen:

1. Strength, Dexterity, Vitality, Energy. A row whose value is null is hidden: vitality, energy, mana and stamina of a mercenary;
2. Stat points remaining, Skill points remaining (only with `points`);
3. Stamina, Life, Mana.

Resistances: the four resistances in their own table (`table.resistances`).

- One column per difficulty Normal / Nightmare / Hell (`stats.normal`, `stats.nightmare`, `stats.hell`).
- Each cell is "with items (base)", e.g. `52 (0)`, `12 (-40)`, `-48 (-100)`, numbers through `formatNumber`, without the percent sign.
- Each label has its maximum under it, faint (`stats.max`, "max 75%").

Others: a last table, aligned on the first, with these rows:

- increased attack speed;
- faster cast rate;
- faster hit recovery;
- faster run/walk;
- faster block rate;
- magic find;
- gold find;
- damage reduced;
- damage reduced (%);
- magic damage reduced.

| Case | Display |
|---|---|
| a row of this group is 0 both in base and with items | **the row is hidden** |
| every row is hidden | the table is replaced by a faint dash `—` (`p.none`) |

With `only: 'others'` (the "Others" panel of the Character and Mercenary tabs):

- the table has no "Base" column, since its base is always 0;
- its own header has only "With items" (`stats.equipped`) over the values;
- the values are still coloured `raised` / `lowered` against the base, and detailed on hover.

#### Formats and labels

- Percentages go through `stats.percent` (`{n}%`, `{n} %` in French), numbers through `formatNumber`.
- Labels are interface texts (`t()`, keys `stats.*`), French as in the French game: Force, Dextérité, Vitalité, Énergie, Points de stat. restants, Endurance, Vie, Mana, Résistance au feu / au froid / à la foudre / au poison, Cauchemar, Enfer.

The "With items" value (the cell, or the value before the parentheses of a resistance) gets a class (colours in `ui-design.md`):

| Class | When |
|---|---|
| `raised` | value above the base |
| `lowered` | value below the base |
| `capped` | a resistance at its maximum |

The base in parentheses keeps the class `base` only.

#### Detail by source

`StatsPanel` takes an optional `sources: StatBreakdown`. The types `SourceKind`, `SourceLine` and `StatBreakdown` are in `api.ts`.

- `CharacterDetail` passes `stats.equippedSources[weaponSet]` to the three character columns.
- It passes `mercenaryStats.equippedSources` to the mercenary column.

Each "With items" value whose list of lines is not empty has the class `detailed`. These values are a cell of the main and other tables, and `resistances.<element>[difficulty]` for each resistance cell.

Hovering a `detailed` value renders `StatSources` (`div.sources`, `role="tooltip"`, inside the cell). The hover goes through `mouseenter` / `mouseleave`, one value at a time. Its `hovered` key is `<stat>` or `<element>.<difficulty>`. The tooltip holds:

1. one row per `SourceLine`, in the order received: label, then value;
2. a total row (`tr.total`, `stats.source.total`), equal to the value.

A value with an empty list, the unused points and every value without `sources` show no tooltip.

Labels of the lines are `stats.source.<kind>`, with `{name}` / `{pieces}`:

| Kind | English | French |
|---|---|---|
| `base` | "Base" | |
| `quest` | "Anya’s quest" | "Quête d’Anya" |
| `item` | the name as received | the name as received |
| `ownSetBonus` | "{name} (set bonus)" | "{name} (bonus de set)" |
| `setBonus` | "{name} ({pieces} pieces)" | "{name} ({pieces} pièces)" |
| `percent` | "% of the maximum" | "% du maximum" |
| `rounding` | "Rounding" | "Arrondi" |
| `penalty` | "Difficulty penalty" | "Pénalité de difficulté" |
| `cap` | "Cap" | "Plafond" |

- `quest` is for resistances only: +10 per scroll of Anya's quest read, right after the base.
- Item and set names are shown as received, already in the item language.

Values:

- through `formatNumber`, with `+` before a positive part;
- the base and the total unsigned;
- for a percent statistic (speeds, find, damage reduced %), each value through `stats.percent`;
- resistances without the sign, as in their table.

Colours of the rows:

- `ownSetBonus` rows carry the global class `q-set` (set green);
- `setBonus` rows carry `q-set-bonus` (`--q-set-bonus`, the game's gold `ÿc4`). The game writes the bonuses of a whole set in this gold.

Only the right column of the Skills tab sets the prop `pickable`. With it, the label of a line with an `itemId` is a `button.link`. A click emits `pick` with that id. Without it (statistics, mercenary card, tree tooltips), every label is text.

#### Charm sources

`charmTones.ts` gives the colour of a source by the `itemId` of its line. `charmTone(item)` returns:

| Item | Tone |
|---|---|
| an item of category `char` (small, large or grand charm, any quality) | `charm` |
| the unique 400 (Hellfire Torch) | `torch` |
| the unique 381 (Annihilus) | `annihilus` |
| anything else | null |

`charmTone` identifies the uniques by `*ID` of `uniqueitems.txt`, which is `DescribedItem.uniqueId`. It never uses the name, which depends on the language.

How the tone reaches the compositions:

1. `CharacterDetail` calls `provideSourceTones(items)`. This Vue `provide` gives a resolver over the items of the sheet, the mercenary's included;
2. `StatSources` and `SkillsSummary` read it with `useSourceTone()` (`inject`). Without a provider, they add no class;
3. so every composition under the sheet (statistics, mercenary, skill tooltips and detail, skills summary) gets it without a prop through its parents;
4. the row (`tr`) of the line gets the global class `tone-charm` / `tone-torch` / `tone-annihilus` (`style.css`: `--charm`, `--q-crafted`, `--q-rare`), colouring its label and its value.

- A damage part (`DamageSourceLine`, no `itemId`), the base and a whole-set bonus get no tone.
- In `SkillsSummary`, the muted source cell takes the colour of the row, as for a set bonus.

### Defense and damage of the mercenary

(mercenary information)

`StatsPanel` takes two optional props, passed by `CharacterDetail` to the mercenary only:

- `defense` (`MercenaryStats.defense`);
- `damage` (`MercenaryStats.damage`).

They draw `table.stats.combat`, between the main table and the resistances:

| Row | Content |
|---|---|
| "Defense" (`stats.defense`) | base and with items, `raised` / `lowered`; hover → `StatSources` with `enhanced="defense"` |
| "Damage" (`stats.damage.total` "Damage" / "Dégâts") | the sum of the minimums and maximums of every `DamageLine`, poison with its total. Its cell has `colspan="2"` and the class `detailed`. The row is not drawn when `damage` is empty |

- The damage range goes through `formatRange` (`i18n.ts`): `stats.damage.range` "{min}–{max}", or a single number when the minimum equals the maximum.
- The Damage row has the classes `damage <kind>` of its largest elemental part:
  - the elements are fire, cold, lightning or poison, compared by `(min + max)`;
  - on a tie, the first of that order;
  - none without an elemental part.
- The `.damage.*` colour rules are global in `style.css`, shared with `StatSources`.

#### Lines of `StatSources`

`StatSources` accepts:

- `SourceLine` or `DamageSourceLine` lines;
- or `damage: DamageLine[]`, one section per type;
- and a `total` that is a number or `{ min, max }`. A `{ min, max }` total switches it to two value columns ("Min" / "Max" headers, `stats.source.min` / `max`).

Each damage section:

1. `tr.section`, titled `stats.damage.<kind>` (`physical`: "Physical damage" / "Dégâts physiques"), or for poison `stats.damage.poisonLength` "Poison damage ({seconds} s)";
2. its minimum and its maximum, in the Min and Max columns, through `formatNumber`. Each is in its own `td.damage.<kind>`, coloured by `--dmg-*`. Both are shown even when equal;
3. its sources, for the physical section only. The elemental and magic sections show their title alone.

Style of the sections:

- the section titles are semi-bold (600);
- the physical source rows carry `tr.sub`: their label is indented 14 px and in `--muted`. A set bonus keeps its colour, `q-set` or `q-set-bonus`;
- values are in the text colour;
- a tooltip without `damage` has neither.

`enhanced` labels:

- a `percent` line "Enhanced defense" / "Enhanced damage" (`stats.source.enhanced.*`);
- `strength` / `dexterity` lines `stats.source.strength` / `dexterity`.

### Floating cards of the Overview

([`EF-PERS-12`](../functional/functional-specification.md#ef-pers-12))

On the Overview, `CharacterDetail` draws one floating [`ItemCardColumn`](#itemcardcolumn) per open card. `useFloatingCards` of `floatingCards.ts` holds the cards. [frontend.md, Several floating cards](frontend.md#several-floating-cards-usefloatingcards) describes how they open, are pinned and close.

The elements:

| Element | What it is |
|---|---|
| `.body` | the positioned element from which the places count |
| `.item-cards` | an empty box in the top left corner of `.body`, which holds the cards |
| `.item-card` | the class of a card on this page: 300 px wide, 268 px in a window of 1300 px or less |

- `.item-cards` is above the grids and below the menus and the windows (`z-index` 5).
- It is not drawn while the sheet is read.

The props of each card:

| Prop | Value |
|---|---|
| `item`, `item-id` | the `item` and the `id` of the record of the card |
| `place` | the record itself: the band shows the owner, the place and the size |
| `wearer` | `wearerOf` of the item (see [Requirements not met](#requirements-not-met)) |
| `read-only` | `readOnly` |
| `floating` | true |
| the others | given by `bind` |

Where a card opens:

| Item | Its card opens beside |
|---|---|
| an item with a tile | the `.grid` that holds it: a grid of items or a doll |
| an item without a tile, for example an item of the belt or of the weapon set not shown | the whole layout |

What happens next:

- The layout highlights the tile of `selected` only.
- `load` reads the sheet. It keeps the cards of the items still there, with `hold`, `refresh` and `rereadItem`.
- A card that grows stays inside the visible part of the sheet:
  - `useFloatingCards` raises a card that was never moved. It never raises it above `.subtabs`;
  - `useDraggableCard` brings back a card that was moved.

### Preview

On the Character, Mercenary and Items tabs, the preview of the selected item is one [`ItemCardColumn`](#itemcardcolumn). Every screen shares this card of an item. `CharacterDetail` renders it in `.preview` with these props:

| Prop | Value on the sheet |
|---|---|
| `item` | `selected.item` |
| `item-id` | `selected.id` |
| `wearer` | `wearerOf(selected)` (see [Requirements not met](#requirements-not-met)) |
| `read-only` | `readOnly`: true on the sheet of a backup |
| `size` | set: the band of the card shows the size alone |

The card is made of these components, in three blocks:

| Block | Component | What it shows |
|---|---|---|
| 1 | `ItemSize` | the size of the item in the inventory, in the band at the top of the block |
| 1 | `ItemTooltip` | the description of the item |
| 2 | `ItemFavouriteLists` | the favourite lists that hold the item, each one a link to the Favourites sub-tab |
| 3 | `SetPanel` | the items of the set of the item, and who owns them (characters and stashes, active and archived) |
| 3 | `UniquePanel` | every copy of the unique item, and where they are (characters and stashes, active and archived) |
| 3 | `RunewordPanel` | every copy of the runeword whose base is of the same family (weapon, body armour, helm, shield), and where they are |

Without a selected item, `.preview` shows the invitation `detail.pick`.

#### `ItemTooltip`

- It has no frame of its own. Its block in `ItemCardColumn` gives it its frame.
- The item image is above the name, at 28 px per cell, or a pictogram.
- The requirements come after defense, durability and quantity, in the game's order and in the item language. Each is shown only when set and non-zero:
  1. class restriction `tip.classOnly`, "(Amazon Only)" / "(Amazone uniquement)", from `DescribedItem.requiredClass.name`;
  2. `tip.dexterityReq`;
  3. `tip.strengthReq`;
  4. `tip.levelReq`.

#### Requirements not met

`ItemTooltip` has the optional prop `wearer: Wearer` (`{ level, strength, dexterity, classId? }`, a type exported by the component).

| Case | Display |
|---|---|
| a requirement the wearer does not meet | the class `unmet`, drawn in the red of the game texts `--game-red` |
| no `wearer` | nothing is red |
| a wearer without class (`classId` null or absent: the mercenary) | the class requirement is never red |

Only the cards of the character sheet have a wearer, floating or in the preview. The function `wearerOf(item)` of `CharacterDetail` gives the wearer of the item of a card. `ItemCardColumn` hands it to `ItemTooltip`:

| Item | Wearer |
|---|---|
| an item of the character | `{ level: character.level, strength / dexterity: stats.equipped[weaponSet], classId: character.classId }` |
| an item of the mercenary (`location: 'mercenary'`) | `{ level, strength / dexterity of mercenaryStats.equipped, classId: null }`; no wearer when `mercenaryStats` is null |
| anywhere else (Items tab, shared stash, Transfer tab, buffer) | none |

- `weaponSet` is the weapon set shown by the layout. `CharacterLayout` exposes its I / II toggle as `v-model:weapon-set` (`defineModel`, local when unbound).
- The data come from `CharacterDetail.stats` / `mercenaryStats` of `GET /api/character`. The types `CharacterDetail`, `StatValues`, `CharacterStats` and `MercenaryStats` are in `api.ts`.

### Shared components of the sheet

Other screens use these components and this module too. [frontend.md, Shared components](frontend.md#shared-components) describes each of them once: its role, its props and its events. This section only tells how the sheet uses them.

#### `ItemCardColumn`

The card of an item. See [frontend.md, Item card](frontend.md#item-card-itemcardcolumn).

- `CharacterDetail` renders it in two places:
  - floating, once per open card, on the Overview (see [Floating cards of the Overview](#floating-cards-of-the-overview)). Its band shows the owner, the place and the size;
  - docked, for the selected item, on the Character, Mercenary and Items tabs (see [Preview](#preview)). Its band shows the size alone.
- `StashDetail` renders it docked for the selected item, with `size`. Its band shows the size alone.

#### `CopyList` and `CopiesPanel`

`CopyList` lists the copies of an item. `CopiesPanel` is the block of the copies of a unique or of a runeword. See [frontend.md, List of copies](frontend.md#list-of-copies-copylist) and [frontend.md, Copies of a unique or a runeword](frontend.md#copies-of-a-unique-or-a-runeword).

- They show in the third block of the card of the selected item.
- On the sheet of a backup, `readOnly` reaches `CopyList`. The owners are then plain text (see [Layouts and panels](#layouts-and-panels)).

#### `GoldLine`

The gold of a character or of a shared stash, on one line. See [frontend.md, Gold line](frontend.md#gold-line-goldline).

| Used by | `place` |
|---|---|
| the header of `CharacterDetail` | `character`, then `personalStash` (see [Header of the sheet](#header-of-the-sheet)) |
| the header of `StashDetail` | `stash` |

#### `ViewSelector` and `weaponSets.ts`

`ViewSelector` is the choice among a few views. `weaponSetOptions()` of `weaponSets.ts` gives the two options of the weapon-set toggle, I and II. See [frontend.md, View selector](frontend.md#view-selector-viewselector) and [frontend.md, Weapon set options](frontend.md#weapon-set-options-weaponsetsts).

Where the sheet uses them:

| Component | Props of `ViewSelector` | Model |
|---|---|---|
| `CharacterLayout`, in the title of the equipment | `label` `layout.weaponSets`, `compact`, `options` `weaponSetOptions()` | its `weaponSet` |
| `SkillTreesPanel`, above the trees | `label` `layout.weaponSets`, `show-label`, `options` `weaponSetOptions()` | its `weaponSet` |

Both models are bound to the `weaponSet` of `CharacterDetail`.

#### `PickMark`

The tick on the tile of an item picked for a move. See [frontend.md, Pick mark](frontend.md#pick-mark-pickmark).

- `ItemGrid` and `EquipmentDoll` render it on the tile of a picked item, in its bottom left corner.
- They never render it with `readOnly`.
- The gold frame of the tile is not in the component. See [frontend.md, Marks of the item shown and of the picked items](frontend.md#marks-of-the-item-shown-and-of-the-picked-items).
