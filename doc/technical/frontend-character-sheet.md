# Front end: character sheet

[← Index](../../llm.md)

The character sheet of the web application: its components, their props and events. It is a part of [frontend.md](frontend.md), which describes the rest of the front end. Its visual design is in [ui-design-character-sheet.md](ui-design-character-sheet.md).

## Contents

- [Character sheet](#character-sheet)
  - [Structure of the sheet](#structure-of-the-sheet)
  - [Header of the sheet](#header-of-the-sheet)
  - [Tabs of the sheet](#tabs-of-the-sheet)
  - [Bar under the tabs](#bar-under-the-tabs)
  - [Help sentences](#help-sentences)
  - [Panels](#panels)
    - [Overview](#overview)
    - [`OverviewSummary`](#overviewsummary)
    - [Character](#character)
    - [Mercenary](#mercenary)
  - [Skills](#skills)
    - [Components of the tab](#components-of-the-tab)
    - [Trees](#trees)
    - [Arrows](#arrows)
    - [Level square](#level-square)
    - [Skills from items](#skills-from-items)
    - [Selection of a skill](#selection-of-a-skill)
    - [Side window of the Skills tab](#side-window-of-the-skills-tab)
    - [`SkillsSummary`](#skillssummary)
    - [`SkillDetails`](#skilldetails)
    - [Clickable items](#clickable-items)
    - [Language](#language)
  - [Quests](#quests)
    - [Two views](#two-views)
    - [Blocks of the acts](#blocks-of-the-acts)
    - [Selection of a quest](#selection-of-a-quest)
    - [Side window of the Quests tab](#side-window-of-the-quests-tab)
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
    - [Frames and columns](#frames-and-columns)
    - [Parts](#parts)
    - [Unusable items](#unusable-items)
  - [List of items by location](#list-of-items-by-location)
  - [Wearer blocks](#wearer-blocks)
    - [Character tab](#character-tab)
    - [Mercenary tab](#mercenary-tab)
    - [Stat panels](#stat-panels)
    - [`MercenaryCard`](#mercenarycard)
    - [`ExperienceBar`](#experiencebar)
    - [`MercenaryAuras`](#mercenaryauras)
    - [`SkillDetails` for an aura](#skilldetails-for-an-aura)
  - [Statistics](#statistics)
    - [Columns](#columns)
    - [`StatsPanel`](#statspanel)
    - [Values with the skills](#values-with-the-skills)
    - [Auras chosen (`auraChoice.ts`)](#auras-chosen-aurachoicets)
    - [Skills chosen (`skillChoice.ts`)](#skills-chosen-skillchoicets)
    - [Active skills chosen (`timedSkillChoice.ts`)](#active-skills-chosen-timedskillchoicets)
    - [`SelectedSkills`](#selectedskills)
    - [`SelectedSkillCard`](#selectedskillcard)
    - [`SkillMenu`](#skillmenu)
    - [Choices kept in the browser (`storedChoice.ts`)](#choices-kept-in-the-browser-storedchoicets)
    - [`AuraChoice`](#aurachoice)
    - [`TimedSkillChoice`](#timedskillchoice)
    - [`ChoiceList`](#choicelist)
    - [`AdvancedStats`](#advancedstats)
    - [Formats and labels](#formats-and-labels)
    - [Detail by source](#detail-by-source)
    - [`SourcedValue`](#sourcedvalue)
    - [Charm sources](#charm-sources)
  - [Defense, attack rating and damage](#defense-attack-rating-and-damage)
    - [Two weapons in hand](#two-weapons-in-hand)
    - [Exchange of the two weapons](#exchange-of-the-two-weapons)
    - [Lines of `StatSources`](#lines-of-statsources)
  - [Floating cards of the sheet](#floating-cards-of-the-sheet)
  - [Docked card of the Items tab](#docked-card-of-the-items-tab)
    - [`ItemTooltip`](#itemtooltip)
    - [Requirements not met](#requirements-not-met)
  - [Shared components of the sheet](#shared-components-of-the-sheet)
    - [`ItemCardColumn`](#itemcardcolumn)
    - [`CopyList` and `CopiesPanel`](#copylist-and-copiespanel)
    - [`GoldLine`](#goldline)
    - [`ViewSelector` and `weaponSets.ts`](#viewselector-and-weaponsetsts)
    - [`LegendRow` and `LayoutLegend`](#legendrow-and-layoutlegend)
    - [`PickMark`](#pickmark)

## Character sheet

(`CharacterDetail`, [`EF-PERS-05`](../functional/functional-specification.md#ef-pers-05), [`EF-PERS-06`](../functional/functional-specification.md#ef-pers-06))

### Structure of the sheet

`CharacterDetail` renders one `section.detail`. It holds the header, the tab bar, a bar under the tabs, then the body. It keeps the state that the tabs share. One component draws each tab:

| Tab | Component | What it draws |
|---|---|---|
| Overview | `SheetOverview` | the free-space strip of a mule, the legend of the marks, the whole layout, the summary of the key values |
| Character | `SheetCharacter` | the legend of the colours, the doll, the skills of the buttons, the statistics |
| Mercenary | `SheetMercenary` | the card of the mercenary, its doll, its skills, its statistics |
| Skills | `SkillTreesPanel` | the skill trees and the skills from items |
| Quests and Waypoints | `QuestsPanel` | the quests or the waypoints |
| Items | `SheetItems` | the filter, the list of the items, the docked card of the chosen item |

The body has one or two columns. The second column is the **side window** (`.preview-column`):

| Tab | Side window | Cards of the items |
|---|---|---|
| Overview | none | floating |
| Character | none | floating |
| Mercenary | the auras, when the mercenary has some | floating |
| Skills | the summary of the skills, or the chosen skill | none |
| Quests and Waypoints | the summary of the quests, or the chosen quest | none |
| Items | none | docked at the right of the list, inside the tab |

```mermaid
flowchart TD
  sheet["CharacterDetail: section.detail"]
  sheet --> header["header: portrait, name, badges and slot marks, two GoldLine, restore button, slot actions, HardcoreBanner, close button"]
  sheet --> lines["partial-read line, CarryConflicts, modification line"]
  sheet --> tabbar["div.subtabs: the tab bar"]
  sheet --> bar["div.sheet-bar: MoveMenu and filter on the Overview, ExperienceBar on the Character tab, help sentence on the Skills tab, ViewSelector of the weapon set. The ViewSelector is hidden while a character is read for the first time. The Mercenary tab has the ViewSelector only when an aura can act. No ViewSelector for a mule nor for a save that could not be read"]
  sheet --> body["div.body: one column, or two with a side window; one under 800 px of sheet, 1000 px on the Skills tab"]
  body --> left["div.tabs-column"]
  body -- "Overview, Character, Mercenary" --> floating["div.item-cards: one floating ItemCardColumn per open card"]
  body -- "Skills, Quests, Mercenary with auras" --> right["div.preview-column: the side window"]
  left --> pickbar["MoveSelectionBar"]
  left --> panel["the tab shown, role tabpanel"]
  panel --> overview["SheetOverview: FreeSpacePanel of a mule, LayoutLegend, CharacterLayout"]
  overview -- "slot summary of CharacterLayout, except for a mule and for a save that could not be read" --> summary["OverviewSummary: the key values, without a detail"]
  panel --> character["SheetCharacter: LegendRow, CharacterLayout part equipment with WeaponExchange, notice of the simulation, SelectedSkills, StatsPanel main with the combat table, AuraChoice, TimedSkillChoice, StatsPanel resistances, AdvancedStats. Only CharacterLayout for a save that could not be read"]
  panel --> mercenary["SheetMercenary: MercenaryCard, CharacterLayout part mercenary, SelectedSkills, StatsPanel main with the combat table, AuraChoice, TimedSkillChoice for the character then for the mercenary, StatsPanel resistances, AdvancedStats"]
  panel --> skills["SkillTreesPanel: one SkillArrows per tree, one SkillLevel per level"]
  panel --> quests["QuestsPanel: ViewSelector, one block per act"]
  panel --> items["SheetItems: filter, list, docked ItemCardColumn"]
  character --> values["StatsPanel: each value in a SourcedValue"]
  character --> cards["SelectedSkills: one SelectedSkillCard per skill, each value in a SourcedValue"]
  mercenary --> cards
  cards -- "click on the head of a card, except the aura of the mercenary" --> menu["SkillMenu: the skills that can take its place"]
  mercenary --> values
  character --> advanced["AdvancedStats: each line in a SourcedValue, then the chances of a character in a SourcedValue each, then its passive skills as plain text"]
  mercenary --> advanced
  mercenary --> skilllevel["MercenaryCard: the level of the skill in a SourcedValue"]
  right --> rquests["Quests tab: QuestDetails"]
  right --> rskills["Skills tab: SkillDetails or SkillsSummary"]
  right --> raura["Mercenary tab: MercenaryAuras, then SkillDetails of the chosen aura"]
```

`SheetCharacter` and `SheetMercenary` both load `components/character-sheet/wearer.css` in their scope. This file places their doll and their blocks of statistics.

The sheet stands in a window of its page. The parent gives the frame, with the global class `window` of `style.css`:

| Parent | Element |
|---|---|
| `CharactersView` | `aside.drawer.window`. Escape closes it: see [frontend.md](frontend.md#escape-and-the-character-sheet) |
| `BackupSheet` | a `PopWindow` with a set height: the dialog is the frame. Escape first closes what is open in the sheet |

### Header of the sheet

From left to right, then top to bottom:

1. the class portrait at 76 px, at the top left (`CLASS_IMAGE`, `classColor` border). Without an image, it shows the first two letters of the class name;
2. the name in the class colour (`h2.sheet-name`). The global class `sheet-name` of `style.css` gives it the display font;
3. the level;
4. the status badges: Mule, dead (for a hardcore character), Ladder, `FolderBadge`, `HomonymBadge`. `FolderBadge` marks an archived character. Its text is `detail.archived`: "Archived in {folder}" / « Archivé dans {folder} ». `HomonymBadge` marks a character present in several folders. The `.badges` line is rendered only if one of them is shown;
   - a hardcore character has no badge. It carries the `HardcoreBanner` (26 × 37 px). The banner hangs from the top edge of the header, just before ✕ ([`EF-MOD-04`](../functional/functional-specification.md#ef-mod-04), see [frontend.md](frontend.md#hardcore-banner));
5. on a separate line below (`.badges.gold`, 6 px under the status badges), two [`GoldLine`](#goldline):

   | `place` | `amount` | Text (en / fr) |
   |---|---|---|
   | `character` | `character.gold` | "Character:" / « Personnage : » |
   | `personalStash` | `character.stashGold` | "Personal stash:" / « Coffre personnel : » |

6. for an archived character, the button that puts it back in play (`button.primary.restore`, [EF-ARC-02](../functional/functional-specification.md#ef-arc-02)). The read-only mode of a backup has no such button ([Backup mode](#backup-mode)). The button stands right of the title block, before the hardcore banner and ✕. It shows on every tab:
   - its label is `detail.backToActiveCharacters`: "Back to active characters" / « Remettre dans les personnages actifs ». A mule has the same label;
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
5. the [bar under the tabs](#bar-under-the-tabs) (`div.sheet-bar`), on the tabs that have something to put in it;
6. the body (`.body`), a grid. Its classes tell its shape:

   | Class | When | Shape |
   |---|---|---|
   | `whole` | no side window (`hasSide` is false) | one column. The [floating cards](#floating-cards-of-the-sheet) are over it |
   | none of them | a side window (`hasSide` is true) | two columns: the tab (`.tabs-column`), then the side window (`.preview-column`) |
   | `beside-trees` | the Skills tab | the same two columns, with a narrower gap. The side window goes under the tab sooner |
   | `own-scroll` | the Items tab, with `whole` | exactly the height left by the header |

   In a sheet narrower than 800 px, or 1000 px on the Skills tab, the side window goes under the tab (see [Selection and width of the columns](#selection-and-width-of-the-columns)).

This document calls `.preview-column` the side window, whatever its place.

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
| `--tab-side` | padding on each side of a tab | 14 px | `clamp(4px, calc((100cqi - 749px) / 12), 12px)` | 7 px |
| `--tab-size` | size of the letters | 13.5 px | the default | 12 px |
| `--tab-spacing` | letter spacing | 0.1em | the default | 0.04em |

- `100cqi` is the width of the sheet. `section.detail` is the query container (`container-type: size`).
- The narrow case is an unnamed container query, `@container (width < 800px)`, on the same container. The same query puts the body in one column.
- The widths and the reason of the formula: [ui-design-character-sheet.md, Tabs](ui-design-character-sheet.md#tabs).

| Tab (en / fr) | i18n key | Shown when |
|---|---|---|
| Overview / Vue d'ensemble | `detail.tab.overview` | always |
| Character / Personnage | `detail.tab.character` | always |
| Mercenary / Mercenaire | `detail.tab.mercenary` | the character has a mercenary block (`showMercenary`: `mercenary`, `mercenaryStats`, `hasMercenary` or mercenary items); hidden otherwise, not disabled |
| Skills / Compétences | `detail.tab.skills` | not a mule (`isMule`); skill trees |
| Quests and Waypoints / Quêtes et points de passage | `detail.tab.quests` | not a mule (`isMule`); quests and waypoints |
| Items / Objets | `detail.tab.items` | always |

At the small size, the six French tabs need about 680 px, and the English ones about 540 px. In a narrower sheet, the bar takes two lines. This is the case in French in a window of 1100 px.

The column of the tab (`.tabs-column`) holds, from top to bottom:

1. `MoveSelectionBar`, the bar of the move selection (see [Selection of the items to move](frontend.md#selection-of-the-items-to-move));
2. one panel (`role="tabpanel"`).

Which tab is shown:

- the chosen tab (`tab`) is not remembered. It is Overview when the sheet opens and whenever the character id changes. A reload of the same character keeps it;
- the shown tab (`shownTab`) is Overview when the chosen tab is no longer offered:
  - Mercenary, when the character has no mercenary any more;
  - Skills or Quests, when the character has become a mule.

While another character is read, every tab shows "Loading…" (`loading`). The first opening of the sheet is the same case. The Items tab shows it in its list, under its filter.

`load` empties the sheet before this reading (`fill(NOTHING_READ)`). So nothing of the former character stays. This holds for:

- the warning `CarryConflicts`;
- the Mercenary tab;
- the side windows;
- the experience.

No side window is drawn while the sheet holds no character. `hasSide` is then false, because `stats` is null. This is also the case after the reading of another character has failed.

During the reading, the Mercenary tab shows only if the new character has a mercenary. The list of characters gives this fact (`hasMercenary`). During the reading, the Items tab shows no docked card (`docked`).

When the character shown is read again, the tab stays drawn until the answer. `shownId` holds the `id` of the character whose data the sheet holds. It is empty when the sheet holds none. `load` compares it with the `id` of the character to read, to tell the two cases apart.

Two readings can cross, and a reading can fail:

| Case | What the sheet does |
|---|---|
| an older reading answers or fails after a newer one has started | drops this answer or this failure (`lastReading`) |
| the character shown cannot be read again | keeps its data and shows an error toast |
| another character cannot be read | stays empty, closes the cards and shows an error toast |

The values depend on three choices that the browser remembers for the character:

- the skills of the buttons and the attack skill of the mercenary ([Skills chosen](#skills-chosen-skillchoicets));
- the active skills with a duration ([Active skills chosen](#active-skills-chosen-timedskillchoicets));
- the auras that count ([Auras chosen](#auras-chosen-aurachoicets)).

The skills of the buttons and the active skills are known before any reading. So every request of `load` carries them (`skillChoice` and `timedSkillsParameter`). For the auras, the sheet must be read first to know which ones exist.

So `load` works in this order:

1. It reads the sheet with these skills, without a choice of auras. The answer counts the default choice of the backend. `auraChoice.ts` has the same default choice.
2. It takes the auras of the answer. For these auras, it compares the remembered choice of the character with the default choice (`chosenAuras`).
3. When the two choices differ, it reads the sheet again with the same skills and the remembered auras. The sheet shows only this second answer.

When the user changes the auras, `chooseAuras` calls `load` with the new choice. One reading is then enough. The tab stays drawn with its former values until the answer. The checkbox changes at once.

The user can also change a skill of the buttons, the attack skill of the mercenary or an active skill. The choice is stored first, by `skillChoice.ts` or by `timedSkillChoice.ts`. `CharacterDetail` then calls `load` with the auras of the last reading. One reading is enough here too. The former values stay until the answer.

`AuraChoice` also emits `change` when it is created, so each time its tab opens. `chooseAuras` ignores a choice equal to the one of the last reading (`countedAuras`). So opening the tab does not read the sheet again. After a reading that failed, `countedAuras` is null. The next `change` then reads the sheet again, even with the same choice.

- When two readings cross, "Loading…" stays until the end of the last one.
- A late answer still has one effect. It empties the move selection when a picked item has disappeared (`prunePicks`). The sheet of a backup copy (`readOnly`) never calls `prunePicks`.
- When another character cannot be read, the sheet is the same as after a first reading that fails. `shownId` is empty. So the next reading shows "Loading…", even for the character shown before.

### Bar under the tabs

`div.sheet-bar` is a child of the sheet, between the tab bar and the body. So its controls stay at the same place, whatever the columns of the body. It is drawn only when it holds something. From left to right:

| Tab | What the bar holds |
|---|---|
| Overview | `MoveMenu`, the filter (`input.filter`), the choice of the weapon set |
| Character | the level and the experience (`div.character-xp`), the choice of the weapon set |
| Mercenary | the choice of the weapon set, when an aura can act on the mercenary (`weaponSetTabs`, see below). Otherwise, no bar |
| Skills | the help sentence `skills.detail.pick` (`p.help-line`), the choice of the weapon set |
| the others | no bar |

`weaponSetTabs` gives the tabs that depend on the weapon set. The Mercenary tab is one of them in two cases:

- one of the `auras` has `reachesMercenary`;
- a right button holds an aura.

**`MoveMenu`** is the list that moves the character. Its label is `move.archiveTo` ("Archive to…") for an active character, `move.to` ("Move to…") for an archived one. The sheet closes after the move. The sheet of a backup has no such list.

**The filter** has the placeholder `detail.filter`. Its text (`filter`) belongs to `CharacterDetail`. The Overview and the Items tab share it.

- On the Overview, `CharacterLayout` dims the tiles that do not match.
- On the Items tab, the list keeps the rows that match. The field is then in the tab, above the list.
- `itemFilter` of `itemMatch.ts` decides for both (see [frontend.md, Shared helpers](frontend.md#shared-helpers)).

**The level and the experience** are shown when `CharacterDetail.experience` is not null. `div.character-xp` holds an [`ExperienceBar`](#experiencebar). It is a flex column: 460 px at most, 13 px letters, a 2 px gap. The mercenary card (`.merc-card`) has the same values.

**The choice of the weapon set** is a [`ViewSelector`](#viewselector-and-weaponsetsts) with `show-label`, at the right end of the bar. It is bound to `weaponSet`.

- `offersWeaponSets` tells whether the tab shown offers the choice. The content of the second set does not matter. With an empty set II, the doll shows empty hands. The values are those with bare hands.
- A mule has no choice, since its sheet shows no equipment. Its `weaponSet` is always 0: the tabs show the set I.
- A save that could not be read has no choice either. Its character has no class (`classId` -1). The bar of its Skills tab holds the help sentence alone. Its Character tab has no bar.
- A save read in part keeps the choice.
- I and II are the two weapon tabs of the game.
- `chosenWeaponSet` keeps the set chosen. It takes these values:

  | When | `chosenWeaponSet` |
  |---|---|
  | the first reading of a character is answered | the set in hand at the last save: `weaponSetInHand - 1` of the answer |
  | the same character is read again: new scan, choice of an aura or of a skill, other language | the set chosen, whatever `weaponSetInHand` says |
  | another character is not read yet, or its reading failed | 0 |

- `load` sets it in the same step as the rest of the sheet (`fill`). So the sheet never shows one set, then the other.
- While a character is read for the first time (`loading`), the selector is hidden (`visibility: hidden`). It keeps its place in the bar.
- The chosen tab goes back to the Overview when the character id changes.
- `weaponSetTabs` lists the tabs that offer the choice: Overview, Character and Skills. Mercenary joins them in two cases:
  - there is an aura to choose (`auras`);
  - the right button of a weapon set holds an aura (`hasOwnAura`).
- The mercenary has a single set. But the auras of the character act on the mercenary. These auras depend on the weapon set of the character.

### Help sentences

Each tab says in one line what a click does. The texts are in the interface language.

| Tab | Key | Place |
|---|---|---|
| Overview | `detail.pick` | slot `help` of the `LegendRow` of `LayoutLegend` |
| Character | `stats.help` | slot `help` of the `LegendRow` of `SheetCharacter`. Absent for a save that could not be read |
| Mercenary | `stats.help` | `p.help-line` of `SheetMercenary`, under the card. Absent without statistics |
| Skills | `skills.detail.pick` | `p.help-line` of the bar under the tabs |
| Quests and Waypoints | `quests.help.quests` or `quests.help.waypoints`, by the view shown | `p.help-line` of `QuestsPanel`, beside the `ViewSelector` |
| Items | `detail.help.tick`, then `detail.help.row` | `p.help-line` of `SheetItems`, beside the filter. With `readOnly`, `detail.help.row` alone |

- `.help-line` is a global class of `style.css`: 12.5 px, `--muted`, no margin.
- The free-space strip of a mule has its own sentence (see [Free-space strip](#free-space-strip)).

### Panels

#### Overview

`SheetOverview` holds, from top to bottom:

1. for a mule, the free-space strip (`FreeSpacePanel`);
2. the legend of the marks of a tile ([`LayoutLegend`](#legendrow-and-layoutlegend));
3. one whole `CharacterLayout`, with no `part` and no `movable`. It receives `filter` and `hide-weapon-sets`;
4. in the slot `summary` of this layout, [`OverviewSummary`](#overviewsummary).

The layout has three columns:

| Column | Content |
|---|---|
| 1 | the character's doll, and the mercenary's doll right below it |
| 2 | the inventory, with the Horadric Cube right below it |
| 3 | the personal stash |

- The mercenary's doll is shown only when the character has a mercenary or mercenary items.
- The cube is shown only when the character owns one.
- A mule has no doll at all: only the inventory and personal stash columns.
- The columns stand on one row (no empty band between dolls and grids).
- They take the whole width of the sheet. No column is reserved for a card. An open card covers the grids beside its own.
- Cells measure from 18 to 34 px, the same size in every column.

`highlight` holds the free spots that the strip shows in green. `CharacterDetail` keeps it, and `SheetOverview` takes it as `v-model:highlight`.

A click on an item opens its card over the layout (see [Floating cards of the sheet](#floating-cards-of-the-sheet)).

#### `OverviewSummary`

`OverviewSummary` draws the summary of the key values ([`EF-PERS-14`](../functional/functional-specification.md#ef-pers-14)). It is a pure component: it emits nothing.

| Prop | What it holds |
|---|---|
| `stats` | the `CharacterStats` of the sheet |
| `weaponSet` | the weapon set shown |
| `cards` | the cards of the two buttons (`characterSkillCards`), those that the Character tab shows |

`CharacterDetail` computes the cards (`skillCards`) and passes them to `SheetOverview`. The cards are null for a save that could not be read. `SheetOverview` fills the slot only when it has cards. It never fills it for a mule.

| Part | Where its values come from |
|---|---|
| life and mana | `withSkills[set]`, otherwise `equipped[set]` |
| defense | `withSkills[set]`, otherwise `defense[set].withItems` |
| resistances | `withSkills[set]`, otherwise `equipped[set]`. The summary reads the third value of each resistance, the one of Hell, and its maximum |
| buttons | `summaryRows` of `skillRows.ts` |
| speeds and luck | `attackSpeed`, `castRate`, `runWalk` and `magicFind` of `equipped[set]` |

- The lines `attackrate` and `velocitypercent` of the skills are not added to the speeds ([Speeds of the skills](../functional/calculation-engine.md#speeds-of-the-skills)).
- A new choice of an aura or of a skill reads the sheet again. The summary then shows the values of the new answer.
- `change` and `capped` of `statTone.ts` give the classes `raised`, `lowered` and `capped`. `StatsPanel` uses them too.
- The block is a named `section`. Each part has an `h4`. Its rows are a `dl`: the name in a `dt`, the value in a `dd`.
- The keys `overview.*` hold its titles and the names of the speeds. The names of the resistances are the keys `skills.element.*`. The other names are the keys `stats.*`, shared with the Character tab.

**Rows of a skill.** `skillRows.ts` makes the rows of the card (`cardSections`) and those of the summary (`summaryRows`) from the same functions. So the values and the colours are the same. The summary has fewer words:

| Values | Rows of the summary |
|---|---|
| two hits with the same attack rating | one row "Attack rating" |
| two hits with different ones | one row per weapon: "Attack rating (Grief)" |
| damage of two hits | one row per weapon, named by the weapon |
| `converted` | no row |
| a single `damage`, without `perSecond` | "Damage", in the colour of its type |

**Place.** `CharacterLayout` gets the class `with-summary` when its slot `summary` is filled. The tab panel of `SheetOverview` is the query container `overview`.

- From 536 px, the layout is a grid. Its columns are 8, 10 and 10 cells wide. A cell is `min(34px, (100% - 32px) / 28)`: the size that the flex rules give.
- The dolls span the two rows of the grid. When they are higher than the other columns, the second row (`1fr`) takes the extra height. So no gap opens above the summary.
- Under 536 px, the layout keeps its flex rules. The summary takes a full row.

Without the slot, the layout does not change. The Transfer tab never fills it.

#### Character

`SheetCharacter` draws the wearer block of the character (`section.wearer.character`), once `stats` is read. See [Wearer blocks](#wearer-blocks).

#### Mercenary

`SheetMercenary` draws the wearer block of the mercenary (`section.wearer.mercenary`). Its auras are in the side window ([`MercenaryAuras`](#mercenaryauras)).

### Skills

(skill trees)

#### Components of the tab

| Component | What it does |
|---|---|
| `SkillTreesPanel` | draws the three trees and the frame of the skills from items |
| `SkillArrows` | draws the arrows of one tree, under its cells |
| `SkillLevel` | draws the level square of a skill, and its composition under the pointer |
| `SkillsSummary` | side window when no skill is chosen |
| `SkillDetails` | side window for the chosen skill |
| `StatSources` | the composition of a level, laid in the side window or in the bubble of `SkillLevel` |

Their props and events:

| Component | Prop or event | What it is |
|---|---|---|
| `SkillTreesPanel` | prop `skills` | `CharacterDetail.skills`, read with the sheet |
| `SkillTreesPanel` | prop `weaponSet` | the weapon set of the sheet |
| `SkillTreesPanel` | prop `selectedId`, event `select` | the chosen skill |
| `SkillArrows` | props `tree`, `index` | the tree and its number |
| `SkillLevel` | prop `level` | the level for the weapon set shown |
| `SkillLevel` | prop `lines` | its composition, `sources[weaponSet]` |
| `SkillLevel` | prop `raised` | true when the items raise the level |
| `SkillLevel` | event `choose` | the level was clicked |
| `SkillsSummary` | props `skills`, `weaponSet` | the same as for `SkillTreesPanel` |
| `SkillsSummary` | prop `classId` | `character.classId` |
| `SkillsSummary` | event `pick` | an item was clicked |
| `SkillDetails` | prop `skill` | the `SkillCell` or `ItemSkillLine` |
| `SkillDetails` | prop `tree` | its `SkillTree`, `null` for a skill from items |
| `SkillDetails` | prop `weaponSet` | the set shown |
| `SkillDetails` | event `back` | the button at the top was clicked |
| `SkillDetails` | event `pick` | an item was clicked |
| `StatSources` | the source lines | `sources[weaponSet]` here |
| `StatSources` | prop `total` | the level |
| `StatSources` | prop `pickable` | the item names are links. Off in the bubble |
| `StatSources` | prop `itemTexts` | the labels are in the item language |

#### Trees

- The three trees (`skills.trees`) stand in the CSS grid `.trees`: three equal columns of 181 px at least. The container queries give it two columns under 544 px of tab, and one column under 363 px.
- A row of trees is two rows of this grid (`grid-auto-rows: auto 1fr`): the titles, then the skills. Each tree takes both through `subgrid`. So the bands of a row have the same height, and the first icons are aligned.
- Each tree is a `.panel` titled with the tree name. It is 1 px wider than its column (`margin-right: -1px`), so the transparent borders of two neighbours overlap. The last tree goes over the 1 px padding of `.trees`.
- The gold line between two neighbours is `.tree + .tree::before`. It lies over the border they share. The container queries remove it from a tree that starts a row.
- `--side` of `.tree` is its side padding: 6 px, or 0 under 580 px of tab. The title cancels this padding with a negative margin. So its band is as wide as the tree.
- The trees and the frame of the skills from items stand in a `.trees-block`. The block is as wide as the trees of its first row, through the container `skill-trees` (see [ui-design-character-sheet.md, Skills tab](ui-design-character-sheet.md#skills-tab)).
- `.skill-trees`, `.trees-block` and `.trees` are flex children that grow (`flex: 1 0 auto`). The row of the skills takes the free height of `.trees` (`1fr`). So the trees fill the free width of the tab, and its free height when the body has two columns.
- The grid of a tree has 3 equal columns and 6 equal rows of 84 px at least (`grid-template`). A column of `.trees` has 181 px at least, so a column of this grid has 60 px at least.
- Under 544 px of tab, the columns of `.trees` have a fixed width of 181 px. So each tree is 182 px wide. The trees wrap.
- Each skill is placed by `grid-area: row / column`.

A cell (`.skill`) holds, in order:

1. the icon, 40 px (`skillIcon(icon)`, the skill name as `alt` and `title`). Without an image, the name is written in the same frame (`.no-image`);
2. the level square (`.level` of `SkillLevel`), on the bottom right corner of the icon;
3. the name of the skill (`.name`), under the icon.

The icon is dimmed (`.unlearned`) when the level is 0 for the weapon set shown.

#### Arrows

`SkillArrows` draws the arrows of one tree. Its props are the `tree` and its `index`, which makes the ids of the arrowheads unique.

- It renders an SVG that covers the grid, under the skill cells.
- The cells follow the free room, and a name takes one to three lines. So `SkillArrows` measures the size of the grid and the bottom of each `.name`:
  - when it is mounted;
  - when the grid changes size (`ResizeObserver`, disconnected when the tab closes);
  - when the tree changes, for example after a change of the item language.
- The measures are divided by the zoom of the page (`cssZoom` of `draggableCard.ts`).
- One arrow (`polyline.arrow`, arrowhead `marker`) goes from under the name of each prerequisite (`requires`) to the edge of the icon of the skill. It turns once when the skill is more than one row lower in another column. The shapes are in [ui-design-character-sheet.md, A skill in a tree](ui-design-character-sheet.md#a-skill-in-a-tree).
- When the target skill has no point invested, its arrow gets `.inactive` (grey, `--faint`). It also gets the tree's second marker, `skill-arrow-<k>-inactive`, whose head is grey.
- "No point invested" means `base` 0, even with a level from items, whatever the weapon set shown.
- A prerequisite that is not in the tree has no arrow.

#### Level square

`SkillLevel` writes the level `levels[weaponSet]` in a small square on the corner of the icon, over the arrows.

| Case | Display |
|---|---|
| level 0 | nothing |
| level above `base` | `.raised` (blue) |
| `base` 0 and level above 0 | `.from-items` on the cell: icon half-dimmed, level square dashed |

| Action on the square | Effect |
|---|---|
| the pointer enters it, with `lines` not empty | the bubble shows the composition: `StatSources` with the class `.bubble` |
| the pointer enters it, with `lines` empty | no bubble |
| the pointer leaves it | the bubble goes away |
| a click | `SkillLevel` emits `choose`. `SkillTreesPanel` then chooses the skill, as for a click on the icon |

The square is not a button and takes no focus. The keyboard reaches the same composition through the icon and the side window.

A click on a [`SourcedValue`](#sourcedvalue) pins its detail. So `SkillLevel` does not use it.

**Bubble:**

- It stands beside the square in the cell, not inside it. Inside, the squares of the other skills would cover it.
- It lets the pointer through (`pointer-events: none` of `StatSources`).
- `measureFloating` and `floatingPlace` give its place. See [Opening place of a floating card](frontend.md#opening-place-of-a-floating-card-floatingplacets).
- The anchor is the square, with a gap of 4 px. The origin is the cell (`.skill`).
- The room is the visible part of the sheet, less 12 px on each side. The scroll bar of the sheet takes 10 px, so a bubble that fits in the room does not touch it.
- The place is measured again when the lines change, for example with the weapon set.

#### Skills from items

The frame `section.item-skills.panel` "Skills from items" / « Compétences des objets » (`skills.fromItems`) stands under the trees, inside `.trees-block`.

- It lists the computed `itemSkills`: the skills of `skills.itemSkills` whose `levels[weaponSet]` is above 0.
- A skill given only by an item of the other set is not shown.
- The frame disappears when no skill is left. Switching the set updates it.
- Its cells `.skill.item-skill` form a grid `.cells` of equal columns, 60 px at least. A row holds as many as the width of the trees allows.
- Each cell holds, in order:
  1. the `button.pick` icon;
  2. the `.level` square (`SkillLevel`), always `.raised`. The cell is always `.from-items`, since an `ItemSkillLine` has no points;
  3. the `.name`.

An item aura is a cell of the same frame:

- it is an `ItemSkillLine` whose `aura` is true, from the game stat `item_aura` (the aura that an item gives when equipped);
- its level is the one written on the item: "Level 1 Fanaticism Aura When Equipped" is shown as an out-of-class skill;
- its cell has the class `item-aura`;
- under its name, the cell shows the mention `span.aura` `skills.aura` ("Aura" / « Aura », interface language).

The same skill id may come twice (the skill from items, then the aura). Each cell has its own key and selection.

#### Selection of a skill

`SkillTreesPanel` has the prop `selectedId` and the event `select`.

- A real `button.pick` (`type="button"`, `aria-pressed`) wraps the icon of each tree skill, learned or not. It also wraps the icon of each skill from items.
- Enter and Space work natively.
- A click on the icon or on the level emits `select` with the selection key of the skill, or `null` on the skill already chosen.
- The chosen cell (`.skill`) or line (`.item-skill`) has the class `selected`.

The selection key is `skillKey(skill)` of `skillKeys.ts`:

| Skill | Key |
|---|---|
| tree skill | `tree-<id>` |
| skill from items | `item-<id>` |
| item aura | `aura-<id>` |

So a skill and the aura of the same id are chosen apart. So are a tree skill and an item aura of its class. The `v-for` keys of the frame use this key too.

`CharacterDetail` keeps the key (`selectedSkill`):

- the watcher on `shownTab` that resets `selectedQuest` resets it too. Leaving the tab or changing character forgets it;
- `chosenSkill` looks it up by `skillKey` in the skills of the sheet just read: the trees first, then `itemSkills`. So a reload follows it;
- a key no longer present gives the side window back to the summary;
- a switch of weapon set can hide a chosen skill from items. The skill stays detailed, since it is still in `itemSkills`. The frame shows it chosen again when its set comes back.

#### Side window of the Skills tab

| Case | Side window |
|---|---|
| a chosen skill is found | `SkillDetails` |
| otherwise | `SkillsSummary` |

"Summary" in `SkillDetails` goes back to the summary. The tab never shows the card of an item.

#### `SkillsSummary`

From top to bottom:

1. a panel `.points`, titled `skills.summary.points` ("Points invested"), holding `table.points`:
   - one row per tree: its name and the sum of the `base` of its skills;
   - then `tr.total` (`skills.summary.total`) with their sum;
2. a panel `.bonuses`, titled `skills.summary.bonuses` ("Skill bonuses from items, weapon set {set}", `{set}` = I / II), holding `table.bonuses`:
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

1. a button that emits `back`. It is a [`BackButton`](frontend.md#back-button-backbutton) with `quests.summary.back` ("Summary" / « Résumé »), the same as on the Quests tab. For an aura of the mercenary, it is a plain framed button without an arrow. Its label is then `skills.detail.close` ("Close" / « Fermer »);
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
   - `StatSources` (`sources[weaponSet]`, the level as total). It is the component of the detail of a statistic, laid in the side window (`position: static`, no shadow, `pointer-events: auto`). A long source wraps there;
   - with its prop `pickable`, the name of an item line is a `button.link`, and `SkillDetails` re-emits its `pick`.

#### Clickable items

- `SourceLine.itemId` and `SkillBonus.itemId` carry the `ItemRecord.id` of the item for the sources `item` and `ownSetBonus`. They are null for `setBonus` and `base`.
- `CharacterDetail` handles the `pick` of `SkillsSummary` and `SkillDetails` with `showItem(itemId)`. This is the path shared with the `focus` prop (an item asked by another screen):
  1. the Items tab opens;
  2. the filter is cleared;
  3. the item's group opens;
  4. the item is selected and scrolled into view.
- An id absent from the list does nothing.

#### Language

The site texts follow the interface language (`t`). The game texts follow the item language (`tItem`).

| Text | Language |
|---|---|
| the title `skills.fromItems` | item |
| the game texts of `SkillsSummary`: `skills.bonus.*`, `skills.class.*`, the source labels | item |
| the titles and labels of `SkillsSummary`, `skills.summary.*` (points, total, bonuses, noBonus) | interface |
| the element value of `SkillDetails` (`skills.element.*`) | item |
| the composition of a level | item: `StatSources` with its prop `itemTexts`, which renders all its labels with `tItem` instead of `t` |
| the tab name, the choice of the weapon set, the mention `skills.aura` of an item aura, "Summary" (`quests.summary.back`), the help sentence `skills.detail.pick` above the trees | interface: they belong to the site |
| every label of `SkillDetails`: `skills.detail.fromItems`, `skills.detail.aura`, `element`, `requiredLevel`, `requires`, `base`, `level` and the heading `composition` | interface |
| the skill, tree and prerequisite names, the element value and the composition lines | item |

- The statistics and the mercenary card leave `itemTexts` off.
- The skill and tree names come from the backend.

### Quests

(quests and waypoints)

`QuestsPanel` shows the quests or the waypoints of the character, one view at a time.

| Prop, model or event | What it is |
|---|---|
| prop `quests` | `CharacterDetail.quests`, read with the sheet: the quests and the waypoints of each act |
| prop `selectedId` | the id of the chosen quest |
| `v-model:view` | the view shown (`QuestView`): `quests` or `waypoints` |
| event `select` | a quest was chosen; `null` on the chosen quest again |

#### Two views

A [`ViewSelector`](#viewselector-and-weaponsetsts) with `show-label` chooses the view. Its label is `quests.show` ("Show" / « Afficher »).

| View | Label (en / fr) | Count | Total |
|---|---|---|---|
| `quests` | "Quests" / « Quêtes » | the quests done | the quests |
| `waypoints` | "Waypoints" / « Points de passage » | the active waypoints | the waypoints |

- The counts add up the three difficulties.
- `CharacterDetail` keeps the view (`questView`). The tab always opens on the quests: leaving the tab forgets the view.
- A change of view forgets the chosen quest.

#### Blocks of the acts

Each act is a block (`section.act.panel`) with one table. The blocks fill two columns when each block has room for 340 px and its padding. Otherwise, they fill one column. The rule is `columns: calc(340px + var(--panel-frame)) 2`. A block is never cut between two columns.

The header row of the table holds:

1. the act (`th.act-title`). Its text is `quests.act`, with a Roman numeral: "Act I" / « Acte I »;
2. the three difficulties (`stats.normal` / `stats.nightmare` / `stats.hell`).

**A row of a quest**:

1. its icon (`img.quest-icon`, `alt` = the name), 36 px, and its name. A long name wraps;
2. one cell per difficulty, holding the state mark and, when `reward` is set, the reward mark.

The quest icon comes from `questIcon(id)` of `questIcons.ts`, built like `skillIcons.ts`. The images are `src/assets/quests/<id>.png`, named after the API id `a1q1` … `a5q6` (act 1 quest 1 … act 5 quest 6). An unknown id has no image.

**A row of a waypoint**: its name on one line, then one cell per difficulty with its mark. A long name ends with "…". Its `title` gives the whole name.

| Mark | Element | Quest | Waypoint |
|---|---|---|---|
| ✔ | `span.state.done`, dimmed | done | active |
| ◐ | `span.state.started` | started | |
| ○ | `span.state.notStarted` | not started | not active |
| ★ | `span.reward` | a reward to collect | |

- Each mark has `role="img"`. Its `title` and its `aria-label` say it in words: `quests.state.*`, `quests.waypoint.active` / `inactive`.
- The words of the reward mark are `quests.reward.pending` / `imbue` / `socket` / `scroll` / `personalize`. The last one is Anya's personalization.

When `quests` is empty (sections not read), the panel shows the muted line `quests.none` "Quests unreadable for this character".

#### Selection of a quest

- Each quest row (`tr`, not the waypoints) has `tabindex="0"` and `aria-selected`. The chosen quest has the class `selected`.
- A click, Enter or Space emits `select` with its id. The default scrolling is prevented.
- On the quest already chosen, it emits `null`, which goes back to the summary.
- `CharacterDetail` keeps the id (`selectedQuest`). A watcher on `shownTab` resets it. Leaving the tab forgets it. A change of character forgets it too, since the sheet goes back to the Overview.

#### Side window of the Quests tab

`QuestDetails` draws it. Its props are `quests`, `selectedId` and `view`. Its event is `back`. The summary is the same in both views.

| Case | Side window |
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

1. the [`BackButton`](frontend.md#back-button-backbutton) `quests.summary.back` "Summary", which emits `back`;
2. the icon at 64 px;
3. the name (`h4.detail-name`);
4. the act (`quests.act`);
5. what the quest gives and who gives it (`quests.rewardOf.<id>`, one key per quest `a1q1` … `a5q6`, see `business-rules.md`);
6. one table row per difficulty: `stats.*`, and the state in words followed by the reward to collect (`Completed · Charsi’s imbue available`).

**Legend** (`.legend` panel), below the summary or the detail:

- title `quests.legend` "Legend" / « Légende »;
- one `li` per mark of the view shown: the mark (`span`, `aria-hidden="true"`, with the classes of the blocks), then its label.

| View | Mark | Label |
|---|---|---|
| quests | ✔ | `quests.state.done` |
| quests | ◐ | `quests.state.started` |
| quests | ○ | `quests.state.notStarted` |
| quests | ★ | `quests.reward.pending` |
| waypoints | ✔ | `quests.waypoint.active` "Activated" / « Activé » |
| waypoints | ○ | `quests.waypoint.inactive` "Not activated" / « Non activé » |

### Items

`SheetItems` draws the Items tab. Its root is a `div.card-beside`, the global class of `style.css` that puts a list and a docked card side by side:

1. `.filtered-list`: the filter (`input.filter`), then the list (`.list`, see [List of items by location](#list-of-items-by-location));
2. the [docked card](#docked-card-of-the-items-tab) of the chosen item, when there is one.

| Prop, model or event | What it is |
|---|---|
| prop `items` | the items of the sheet |
| prop `loading` | shows "Loading…" in the list (cases below) |
| prop `isCollapsed` | tells whether a group is folded |
| prop `selected` | the chosen item |
| prop `wearer` | the wearer of the chosen item, for its card |
| prop `readOnly` | the sheet of a backup |
| `v-model:filter` | the text of the filter |
| prop `places` | the groups of the list, in their order. Only `StashDetail` gives it. By default, the groups of a character (`ORDER`) |
| prop `quantities` | the quantity of a stack follows its name. Only `StashDetail` gives it |
| event `select` | an item was chosen |
| event `toggleGroup` | the title of a group was clicked |
| event `close` | the ✕ of the card was clicked |

Each sheet sets `loading` in its own case:

| Sheet | When it sets `loading` |
|---|---|
| `CharacterDetail` | while [another character is read](#tabs-of-the-sheet) |
| `StashDetail` | while a reading runs and none has succeeded yet (`!read && loading`) |

In `StashDetail`, a first reading that fails takes "Loading…" away until the next reading. After a success, "Loading…" no longer shows, even when another stash is read.

The sheet (`CharacterDetail` or `StashDetail`) holds the filter, the folded groups and the chosen item. So they stay when the tab changes.

### Selection and width of the columns

#### Shared state of the tabs

**The chosen item** (`selected`) is shared by every tab. `useSheetCards` of `sheetCards.ts` gives it. It is a computed value over the open cards of [`useFloatingCards`](frontend.md#several-floating-cards-usefloatingcards):

- reading it gives the item of `front`, the card that had the focus last;
- writing an item opens the card of this item. `null` is never written.

So a click on an item, in a doll, a grid or the list, always opens a card:

| Tab | The card |
|---|---|
| Overview, Character, Mercenary | floats over the tab (see [Floating cards of the sheet](#floating-cards-of-the-sheet)) |
| Items | is docked beside the list (see [Docked card of the Items tab](#docked-card-of-the-items-tab)) |
| Skills, Quests and Waypoints | no card |

From one tab to the next:

- the item stays chosen, and the pinned cards stay open;
- the Items tab docks the card of the item chosen elsewhere. The other tabs show the item chosen in the list on a floating card.

**The docked card closed by its ✕** (`undocked`):

1. `closeDocked` closes the card of its item, pinned or not, through `close` of `useFloatingCards`;
2. `undocked` becomes true. `selected` then reads `null`, even when another card is pinned;
3. a new choice, or another tab (`tabChanged`), puts `undocked` back to false.

**Everything closed by Escape.** `closeOpened` of `useSheetCards` closes every card, even pinned. It also closes the pinned detail of a value. `selected` then reads `null`. See [Escape and the character sheet](frontend.md#escape-and-the-character-sheet).

**The other shared values:**

- `weaponSet` is the weapon set shown. The Overview, Character, Mercenary and Skills tabs share it (see [Bar under the tabs](#bar-under-the-tabs));
- `filter` is the text of the filter. The Overview and Items tabs share it;
- `focus` is an item asked for by another screen. It switches to the Items tab.

#### Scrolling

| Tab | What scrolls |
|---|---|
| Items | the list and the docked card, each inside itself. The header stays in view |
| the others | the whole sheet (`section.detail.scroll`), when the tab does not fit in the window. The floating cards scroll with it |

**The Items tab.** The body has the class `own-scroll`:

| Element | CSS | Effect |
|---|---|---|
| `.body.own-scroll` | `flex: 1 1 0`, one row `minmax(0, 1fr)` | it takes exactly the height that the header leaves |
| `.body.own-scroll` | `min-height: calc(var(--list-min-height) + 48px)` | in a very low window, it keeps the filter (38 px), its gap (10 px) and a list of 300 px. The whole sheet then scrolls. The list is a little lower when the help sentence goes under the filter |
| `.list` of `SheetItems` | `flex: 1 1 0`, `min-height: 0` | it takes the height left under the filter |
| the docked card | the shared rule [`.card-beside`](frontend.md#card-beside-a-list-card-beside) | it has the height of the tab |

**The side window** of the Mercenary, Skills and Quests tabs:

| Element | Sheet of 800 px or more, 1000 px on the Skills tab (two columns) | Narrower sheet (one column) |
|---|---|---|
| place of the side window (`.preview-column`) | right of the tab | under the tab, 14 px lower |
| its height | the whole height of the body, without enlarging it | the height of its content |
| its content (`.preview`) | sticks to the top of the visible part | scrolls with the sheet |
| a content longer than the visible part | scrolls inside itself | scrolls with the sheet |

The CSS that does it:

| Element | Two columns | One column |
|---|---|---|
| `.body` | | `align-content: start`, `row-gap: 14px` |
| `.preview-column` | `contain: size` | `contain: none` |
| `.preview` | `position: sticky`, `max-height: min(100%, 100cqh)` | `position: static`, `max-height: none` |

In one column, `align-content: start` keeps the rows of the body at the height of their content.

**The detail of a choice.** A watcher of `CharacterDetail` on `selectedSkill` and `selectedQuest` brings the detail into view, once it is drawn (`flush: 'post'`):

1. Without a choice, it does nothing.
2. It compares the top of `.preview-column` with the bottom of `.tabs-column`. The side window is under the tab when its top is lower.
3. Under the tab, it calls `scrollIntoView({ behavior: 'smooth', block: 'nearest' })` on `.preview`. `nearest` leaves the sheet where it is when the whole detail is already visible.

The waypoints have no detail, so they scroll nothing.

#### Widths

| Element | Width |
|---|---|
| the tab, without a side window | the whole sheet |
| the tab, with a side window | what the side window leaves (`minmax(0, 1fr)`) |
| the side window (`--preview-width` of `.body`) | 250 px, in every window, when it is at the side |
| the gap between them (`--column-gap`) | 32 px |
| the same gap, on the Skills tab (`.body.beside-trees`) | 16 px |
| the same gap, on the other tabs, in a window 1200 px wide or less | 14 px. Only the sheet of a backup shows it: in the Characters tab, the side window is already under the tab |
| the docked card of the Items tab | 336 px |
| the same card, when the tab is 1002 px wide or less | 306 px |

In a layout, the cells measure from 18 to 34 px (`MIN_CELL_PX` / `MAX_CELL_PX` of `CharacterLayout`). On a narrower screen:

1. the cells shrink down to 18 px;
2. then the panels wrap.

**One column.** Under 800 px of sheet, the body is a single column (`grid-template-columns: minmax(0, 1fr)` in `@container (width < 800px)`). The side window then takes the full width of the sheet.

- The query measures the content of `section.detail`, its scroll bar included.
- The Skills tab has its own query, `@container (width < 1000px)`, on `.body.beside-trees`. 1000 px is the sum of these widths:
  - the three trees, with columns of 76 px: 724 px;
  - the gap: 16 px;
  - the side window: 250 px;
  - the scroll bar: 10 px.
- 800 px is also the width under which the tabs take their small size (see [Tabs of the sheet](#tabs-of-the-sheet)).
- The Items tab does not change: its card stays beside its list.
- In `CharactersView`, the sheet is under 800 px when the window is under about 1382 px. It is under 1000 px when the window is under about 1582 px.
- In `BackupSheet`, the sheet has the width of its window, 900 px at most. It keeps two columns at that width, except on the Skills tab.

### Backup mode

(restore from a backup)

A read-only sheet of a character of a dated backup. `BackupSheet` shows it in a window over the Backups tab (see [frontend.md](frontend.md#sheet-of-a-character-of-a-backup)).

#### Reading

- The optional prop `backupDay` is the name of the folder of a dated backup (`YYYYMMDD-<mode>`: year, month, day, then the game mode).
- With it, the sheet is read with `api.backupCharacter(backupDay, character.folder, character.name)` instead of `api.character`. Both take the auras and the skills chosen.
- Without `backupDay`, the sheet is unchanged.
- `BackupSheet` fills the slots `marks` and `actions` of the header (see [Header of the sheet](#header-of-the-sheet)). The sheet itself has no button that restores the character.

#### What stays and what goes

The sheet is then read-only. This is decided once, at set-up (`readOnly`).

| Stays | Goes |
|---|---|
| every tab, and the bar under the tabs with its filter | the header button that puts an archived character back in play, and `MoveMenu` |
| selecting an item: list, dolls, grids (Ctrl+click only selects it) | the selection checkbox, and its empty `.pick` cell |
| the item cards, floating or docked, with their band (the owner is plain text), and the Skills / mercenary details | `MoveSelectionBar` |
| the choice of the auras and of the skills, written only in the browser | |
| the legend of the marks, with "Requirements not met" and "Duplicate" | `BufferToggle` and `BufferMark`, and the buffer in the legend |
| | the star of the favourite lists (`ItemFavourites`) and `FavouriteMark`, and the favourite in the legend |
| | the favourite lists block of the card (`ItemFavouriteLists`) |

#### Layouts and panels

- The sheet passes `readOnly` to its layouts: each `CharacterLayout` hands it to its `ItemGrid` and `EquipmentDoll`.
- So their tiles carry neither `BufferMark` nor `FavouriteMark`. They carry no [`PickMark`](#pickmark) either, and their `aria-pressed` stays false.
- The sheet passes `readOnly` to `ItemCardColumn`:
  - the card has no `ItemFavouriteLists` block;
  - its band names the owner without a link. A floating card keeps its fold button, its pin, its ✕ and its move. A docked card keeps its ✕;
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

The free-space strip is `FreeSpacePanel`, computed by `freeSpace.ts`. The sheet shows it for a mule only. The Transfer tab shows it for every character (see [Owner panels](frontend-item-move.md#owner-panels-ownerpanel)). The overlay draws the same computation in its [tab Mules](frontend.md#free-room-of-the-mules).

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
| equipment doll (`EquipmentDoll`) | 8×7 grid. In the Transfer tab, an I / II toggle for the weapon sets in its title | not a mule |
| mercenary doll (`EquipmentDoll`) | 6×5: weapon, head, torso, left hand; full doll if an item is elsewhere | the character has a mercenary (`hasMercenary`) or mercenary items, except for a mule |
| inventory | 10×4 | always |
| Horadric Cube | 3×4, right below the inventory on the sheet, below the personal stash in the Transfer tab | see below |
| personal stash | 10×10 | always |

- Panels have 18 to 34 px per cell on the sheet, 24 to 34 px in the Transfer tab. They wrap if the column is narrow.
- The I / II toggle is a [`ViewSelector`](#viewselector-and-weaponsetsts) with the prop `compact`, in the `.swap` of the equipment title. The prop `hideWeaponSets` hides it. An empty set II does not hide it. Two parents pass this prop:
  - the sheet always passes it, since the choice is in its [bar under the tabs](#bar-under-the-tabs);
  - `OwnerPanel` of the Transfer tab passes it until the character is read. It also passes it for a save that could not be read.
- The prop `filter` dims the items that do not match the text. `CharacterLayout` gives their ids to `ItemGrid` and `EquipmentDoll` (prop `dimmed`). The tile gets the class `dimmed`, with an opacity of 0.22. It can still be clicked. The hidden items are filtered too.
- In `EquipmentDoll`, each item keeps its inventory size `invWidth × invHeight`, capped to that of the slot and centred (`tileSize`).
- `CharacterLayout` takes the required `name` of the character.
- As in every view, the cube panel is shown only when both hold:
  - an item of code `box` (the Horadric Cube) is among the items (inventory or personal stash);
  - the name is not a mule's (`isMule`).

#### Grid sizes repeated in the front end

The backend defines the grid sizes once (`d2r-core` `placement::Grid`). It does not serve them. The front end repeats them in four places. These places must change together:

| File | Where |
|---|---|
| `CharacterLayout.vue` | `grid('inventory', …, 10, 4)`, `grid('cube', …, 3, 4)` and `grid('stash', …, 10, 10)` |
| `ItemMoveDialog.vue` | `GRID_SIZES` |
| `freeSpace.ts` | `GRIDS`, and `STASH_COLS` / `STASH_ROWS` for the tabs of a shared stash |
| `StashGrids.vue` | its style is written for 10 columns: the width of a grid, the size of a cell in the overview, and the widths 524, 348 and 240 px of its container queries |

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
- those of the equipment (a quiver in a hand: slots 5 / 12, or 4 / 11), on the character's doll, for the weapon set they belong to;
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

#### Frames and columns

- A panel of a layout is a `section.grid-block`: a `div.panel-title`, then its `ItemGrid` or its `EquipmentDoll`. It has no frame. The recessed look belongs to the grid and to the slots of the doll (see [ui-design-character-sheet.md, Layout panels](ui-design-character-sheet.md#layout-panels)).
- The global `.panel` rule draws the other blocks of the sheet: the summary of the Overview, the statistics columns, the Skills block, the Auras panel, the skill trees, the quest tables. `style.css` holds its padding and its border, `textures.css` its gold strip and its background (see [ui-design.md, Panels](ui-design.md#panels)). `--panel-frame` is the width its transparent border and its padding take (26 px).
- The panels are laid out in columns (`.column`). `columnStyle` gives a column its width from the cell columns of its first panel. `panelWidth` gives a panel under the first one its share of this width. So its cells keep the same size.
- The columns depend on `movable`:

  | Where | Columns |
  |---|---|
  | Overview of the sheet | [equipment + mercenary] [inventory + cube] [personal stash] |
  | Transfer tab (`movable`) | [equipment + mercenary] [inventory + personal stash + cube] |

- For a mule, the full layout has no doll on the sheet. With `movable`, it shows only the mercenary's doll, when it has one.
- On the Character and Mercenary tabs, the doll takes the width of its column, `.equipment-column` (see [Character tab](#character-tab) and [Mercenary tab](#mercenary-tab)).

#### Parts

(mercenary information)

The optional prop `part: 'equipment' | 'mercenary'` renders one part only.

| `part` | Renders | Used by |
|---|---|---|
| `equipment` | the character's doll; none for a mule | Character tab |
| `mercenary` | the mercenary's doll, titled "Equipment (N)" (`layout.equipment`); nothing without a mercenary | Mercenary tab |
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
- Only the sheet passes them, through `SheetOverview`, `SheetCharacter` and `SheetMercenary`. The Transfer tab, `OwnerPanel` and `ItemMoveDialog` never do.

### List of items by location

The Items tab (`SheetItems`) lists the items by location, in collapsible groups.

- `ORDER` is the order of the groups of a character. `groups` holds the groups that have an item after the filter.
- The belt is collapsed by default, and so is the equipment for a mule.
- The state of the groups is kept in `localStorage`, key `d2r.collapsedGroups`, or `d2r.collapsedGroups.mule` for a mule. `CharacterDetail` keeps it (`useCollapsedGroups`) and gives `isCollapsed` to the tab.

**A row** shows, from left to right:

1. the checkbox of the move selection;
2. the icon, the name with its marks, the base or the category;
3. the status icons (`ItemBadges`);
4. the place of the item in its group (`.place`, 84 px, on the right), given by `itemPlace` of `itemPlace.ts`;
5. the buttons of the buffer (`BufferToggle`) and of the favourites (`ItemFavourites`).

The row has the global class `item-line`. This class draws the line under the row, as in the Items tab of the application (see [Shared classes](frontend.md#shared-classes)).

`itemPlace` gives:

| Location of the item | Text |
|---|---|
| worn by the character or by the mercenary | the name of the slot (`slotName` of `ownerLabel.ts`) |
| a grid: inventory, personal stash, cube, tab of a shared stash | `detail.place`: "column {x}, row {y}" / « colonne {x}, ligne {y} ». Both numbers start at 1 |
| anywhere else | nothing |

**In a wide list** (`@container item-rows (width >= 632px)`), `ItemBadges` takes a column of its own. This column is the query container `badge-words`. The words of the icons then show as in the Items tab of the application (see [Words of the status icons](frontend.md#words-of-the-status-icons)). In a list under 632 px, the icons have no words.

**In a narrow list**, a container query on the list (`@container item-rows (width < 454px)`) changes the row. This happens in a narrow window, when the card is beside the list.

- The status icons are hidden.
- The place goes under the name.
- The buttons go under the item.

**Keyboard:**

- the up / down arrows walk through the items of the expanded groups, in the displayed order (`navigable`);
- `onKey`, given by `useListKeys`, listens to them on the panel of the tab, including from the filter;
- the walk is bounded to the first and the last item;
- when no item is chosen, or when the chosen item has no row, `startOf` gives the position in `navigable` that the walk goes on from (cases below);
- after `nextTick`, `scrollIntoView({ block: 'nearest' })` brings the `.item.sel` row of the `listEl` list into view;
- the docked card follows the chosen item.

`toggled` keeps the location of the group whose title was clicked last. The function `toggle` sets it, then emits `toggleGroup`. `startOf(step)` takes the first case that applies:

| Case | Position given | Item reached |
|---|---|---|
| an item is chosen, in a folded group | around this group | the item after the group with ↓, before it with ↑ |
| an item is chosen, but the filter hides it | -1 | the first item |
| a row has the focus (`focusedRow`) | this row | the next or the previous item |
| `groups` holds `toggled` | around this group | given by the next table |
| any other case | -1 | the first item |

Around a group, the position depends on the arrow:

| Arrow | Position given | Item reached |
|---|---|---|
| ↓ | just before the group | the first item of the group when it is open, otherwise the item after the group |
| ↑ | just after the items before the group | the item before the group |

- The items of a folded group are not in `navigable`. So an arrow never opens a group.
- A click on a title never changes the chosen item. Its card stays open when its group is folded.
- At an end of the list, the handler of `useListKeys` stays on the first or on the last item of `navigable`.
- Choosing an item empties `toggled`. A watch on the id of the chosen item does it.
- `closeCard` empties `toggled` when the item of the card has a row. Without a row, `toggled` stays. The last click can be the one that folded the group of this item.

### Wearer blocks

(mercenary information)

Each wearer has its own tab (character sheet in tabs).

#### Character tab

`SheetCharacter` draws, from top to bottom:

1. the legend of the colours of the values, a [`LegendRow`](#legendrow-and-layoutlegend);
2. `section.wearer.character.wearer-body`: three blocks in a wrapping flex, with gaps of 12 and 16 px. The class `wearer-body` and the blocks take their rules from `wearer.css`, like the Mercenary tab.

| Block | Content | `flex` |
|---|---|---|
| `.equipment-column` | the doll of the character with the button [`WeaponExchange`](#exchange-of-the-two-weapons), the notice of its simulation, then the slot `skills` with the block [`SelectedSkills`](#selectedskills) | `0 1 272px` |
| `.stats-main` | the main statistics, the [combat table](#defense-attack-rating-and-damage), then [`AuraChoice`](#aurachoice) and [`TimedSkillChoice`](#timedskillchoice) | `0 1 340px` |
| `.stats-side` | a wrapping flex too: `.stats-resistances` (`0 1 440px`) and `.stats-advanced` (`0 1 340px`) | `1 1 440px` |

- Beside the two others, `.stats-side` has no room for its two parts on one line. The two parts then stack. Below the two others, they stand side by side. The rows by width are in [ui-design-character-sheet.md, Character tab](ui-design-character-sheet.md#character-tab).
- A mule has no `.equipment-column`. So it has neither doll nor skills.
- A save that could not be read has no legend, no `.stats-main` and no `.stats-side`. It has no skills either. The API gives null for them. Only the doll stays. Its character has no class (`classId` -1). The API gives zeros for its values.
- A save read in part has a class. `SheetCharacter` draws its legend and its statistics, although `character.error` is set.
- The level and the experience of the character are in the [bar under the tabs](#bar-under-the-tabs).

#### Mercenary tab

The tab is shown when the character has a mercenary (`mercenary`, `mercenaryStats`, `hasMercenary` or mercenary items). `SheetMercenary` draws `section.wearer.mercenary`, from top to bottom:

1. `MercenaryCard`, when `mercenary` is not null;
2. the [help sentence](#help-sentences), when the statistics are known;
3. `div.wearer-body`, with the same three blocks as the [Character tab](#character-tab): `.equipment-column`, `.stats-main` and `.stats-side`.

- `.equipment-column` holds the doll, then the slot `skills` with the block [`SelectedSkills`](#selectedskills). The mercenary of a mule has neither doll nor skills.
- Only the `StatsPanel` of `.stats-main` receives `defense`, `attackRating`, `damage` and `weapons`, for the combat table. [`AuraChoice`](#aurachoice) and [`TimedSkillChoice`](#timedskillchoice) come under it, in the same panel.
- `.stats-side` holds the resistances (`.stats-resistances`), then the advanced statistics (`.stats-advanced`).

When `mercenaryStats` is null, the tab has no statistics. So it has neither `AuraChoice`, nor `TimedSkillChoice`, nor skills. The bar under the tabs still offers the weapon set when an aura can act.

The layout comes from `components/character-sheet/wearer.css`, which both tabs load. `SheetMercenary` changes one rule, the width of `.equipment-column`:

| Tab | `flex` of `.equipment-column` | Effect |
|---|---|---|
| Character | `0 1 272px` | the doll keeps its width while another block is beside it |
| Mercenary | `999 1 204px`, 272 px at most | the doll shrinks to 204 px before a block goes to the next row |

The large `999` gives the free room of the row to the doll first. `.stats-side` grows too. It takes the rest.

The rows by width are in [ui-design-character-sheet.md, Wearer blocks](ui-design-character-sheet.md#wearer-blocks).

The auras are in the side window ([`MercenaryAuras`](#mercenaryauras)).

#### Stat panels

- Every stat column of the Character and Mercenary tabs is a `.stats-column.panel` (global `.panel` rule).
- Its title is its first child, `h4.panel-title`. The global `.panel-title` rule of `style.css` styles it, with margin and weight reset for an `h4`.
- The widths include the frame (`box-sizing: border-box`).
- Look and alignment: [ui-design-character-sheet.md, Character tab](ui-design-character-sheet.md#character-tab).

#### `MercenaryCard`

| Prop or event | What it is |
|---|---|
| prop `mercenary: MercenaryInfo` | the mercenary |
| event `pick: [itemId]` | an item was clicked in the detail of the skill level |

From top to bottom:

1. the name (`h3.merc-name.detail-name`), a gold title of 17 px. The global class `detail-name` gives it the display font;
2. the `dead` badge (`span.badge.dead`) when the mercenary is dead;
3. "{kind} · Act {act} · {difficulty}" (`.merc-kind`, `mercenary.kindLine`). The hire difficulty is worded through `stats.normal` / `stats.nightmare` / `stats.hell`;
4. the variant line (`.merc-hire`), not rendered when there is neither variant nor skill level:
   - the icon of the variant skill (`img.skill-icon`, 32 px, `skillIcon(variantSkill)` of `skillIcons.ts`). Its `alt` is empty, since the name is beside it. Without an image, there is no icon;
   - the name of the variant, omitted when empty;
   - the level of the variant skill with its items (`span.skill-level`, `chars.level` "lvl 20", `--text`). It is `raised`, in `--blue`, when above `variantSkillLevel`. It is hidden at 0;
   - the level is a [`SourcedValue`](#sourcedvalue) over `variantSkillLevelSources`. Its detail opens to the right: `.skill-level :deep(.sources) { right: auto; left: 0 }`;
5. "Level {n}" (`experience.level`), then its `ExperienceBar`.

#### `ExperienceBar`

| Prop | What it is |
|---|---|
| `level` | the level |
| `experience` | the experience points |
| `levelExperience` | the experience at the start of the level |
| `nextLevelExperience: number \| null` | the experience of the next level; null at the maximum level |

- It is shared by `MercenaryCard` and by the bar under the tabs, on the Character tab.
- It is a fragment: its elements are the direct children of its parent.
- Its keys `experience.*` serve both.

It renders:

1. "Level {n}" (`.xp-level`, `experience.level`);
2. a `role="progressbar"` bar (`.xp-bar` / `.xp-fill`, `experience.bar`) from `levelExperience` to `nextLevelExperience`, percent rounded down;
3. "Experience: {xp} ({percent}%)" (`.xp-text`, `experience.text`, `formatNumber`).

At the maximum level (`nextLevelExperience` null): a full bar and "Experience: {xp} (max level)" (`experience.max`).

#### `MercenaryAuras`

| Prop or event | What it is |
|---|---|
| prop `auras: MercenaryAura[]` | the auras of the mercenary |
| prop `selectedId?: string \| null` | the `skill` of the chosen aura, highlighted `.selected` |
| event `pick: [itemId]` | a source of an aura was clicked |
| event `select: [skill: string \| null]` | an aura was chosen; `null` on the chosen aura again |

Placement:

- it is in the side window of the Mercenary tab, at the top;
- the side window is there only when the mercenary has an aura. Otherwise the tab takes the whole width.

Content: a `div.panel.merc-auras`, titled `h4.panel-title` (`mercenary.auras`, "Auras" in both languages). Then comes one `.aura` per aura, in the order of the API:

1. `.aura-head`:
   - the icon `skillIcon(aura.skill)`, the aura name as `alt`, or the name alone without an image;
   - the name, in the item language as served;
   - the level `chars.level`, in `--blue`;
2. `.aura-sources`, indented 38 px under the name. It holds one `button.link` per source, comma-separated. A click emits `pick` with its `itemId`.

`CharacterDetail` answers `pick` with `selectItem(itemId)`: the floating card of the item opens over the tab. The tab and the chosen aura are unchanged.

Selection of an aura:

- the icon (or the name without an image) is a `button.pick` with `aria-pressed`;
- `CharacterDetail` keeps `selectedAura`. The watch of `shownTab` clears it, so leaving the tab or changing character forgets it;
- `chosenAura` reads it back from the reloaded sheet. When it is gone, its detail goes away;
- the detail of the chosen aura is a `SkillDetails` (`.aura-detail`), 10 px under the list. The list stays in view.

The look is in [ui-design-character-sheet.md, Auras of the mercenary](ui-design-character-sheet.md#auras-of-the-mercenary).

#### `SkillDetails` for an aura

`SkillDetails` accepts a `MercenaryAura` as `skill`, recognised by `'skill' in s`. Then `tree` and `weaponSet` are optional, `null` and `0` by default.

- the button at the top says `skills.detail.close`. It emits `back`, which closes the detail;
- the icon comes from `skill`;
- the origin is `skills.detail.aura`;
- the Type row shows when `element` is not null;
- one level row (`skills.detail.levelNoSet`, "Level" / « Niveau »);
- the composition (`skills.detail.compositionNoSet`, "Level composition" / « Composition du niveau », `StatSources` `pickable`);
- no weapon-set nor tree rows.

### Statistics

(character statistics; in the Character and Mercenary tabs, not collapsible)

#### Columns

The statistics are rendered once the sheet is read. The sheet shows none for a character whose save could not be read (see [Character tab](#character-tab)).

- Each block is a `.stats-column.panel` with an `h4.panel-title`. See [Character tab](#character-tab) and [Mercenary tab](#mercenary-tab) for their places and widths.
- The Statistics and Resistances blocks each hold a `StatsPanel`, with `only` set to their part.
- The Advanced statistics block holds an [`AdvancedStats`](#advancedstats).

| Column | Key | Data |
|---|---|---|
| Statistics | `stats.main` | `CharacterDetail.stats`: `base`, `equipped[weaponSet]`, `equippedSources[weaponSet]`, `defense[weaponSet]`, `attackRating[weaponSet]`, `damage[weaponSet]`, `withSkills[weaponSet]`, `twoWeapons[weaponSet]`, unused stat and skill points |
| Resistances | `stats.resistances` | `CharacterDetail.stats`: `base`, `equipped[weaponSet]`, `equippedSources[weaponSet]`, `withSkills[weaponSet]` |
| Advanced statistics | `stats.advanced` | `CharacterDetail.stats`: `advanced[weaponSet]`, `withSkills[weaponSet].advanced`, `passiveChances[weaponSet]`, `passiveSkills[weaponSet]` |

The Mercenary tab has the same three columns, under the same keys, when `mercenaryStats` is not null. Their data are these fields of `mercenaryStats`: `base`, `equipped`, `equippedSources`, `defense`, `attackRating`, `damage`, `twoWeapons` and `advanced`. `withSkills[weaponSet]` gives the values that the skills change: the auras, the passive skill of the mercenary and the active skills of the character that reach it. `twoWeapons[].withSkills[weaponSet]` gives those of each sword. `mercenaryStats` holds neither points, nor `passiveChances`, nor `passiveSkills` (see [Wearer blocks](#wearer-blocks)).

The weapon set of the character is the `weaponSet` of the sheet, chosen in the [bar under the tabs](#bar-under-the-tabs). The mercenary has a single one. Its values with the skills are those of the weapon set of the character.

#### `StatsPanel`

| Prop | What it is |
|---|---|
| `base` | the values without items |
| `equipped` | the values with items |
| `points` (optional) | the unused stat and skill points |
| `only: 'main' \| 'resistances'` (required) | renders that part alone |
| `sources: StatBreakdown` (optional) | the detail by source, see below |
| `defense: DetailedValue`, `attackRating: DetailedValue`, `damage: DamageLine[]` (optional) | the combat table, see [Defense, attack rating and damage](#defense-attack-rating-and-damage) |
| `withSkills: StatsWithSkills \| null` (optional) | the values that the passive skills, the auras and the active skills change, see [Values with the skills](#values-with-the-skills) |
| `weapons: WeaponStats[] \| null` (optional) | the values of each of two weapons in hand, see [Two weapons in hand](#two-weapons-in-hand) |
| `enchanted: boolean` (optional) | Enchant is active. The damage with the skills is then red, see [Defense, attack rating and damage](#defense-attack-rating-and-damage) |

- `damage` is never null. An absent `damage` is an empty list.
- `weapons` is null or absent without two usable weapons.

Its event `pick: [itemId]` gives the item that the user clicked. The click is on an item in the detail of a value, or on the name of a weapon.

Main table: "Base" / "With items" (`stats.base`, `stats.equipped`). A third column can follow them ([Values with the skills](#values-with-the-skills)). Without it, each of the two columns takes 27% of the table. The rows of the main table are in the order of the game's character screen:

1. Strength, Dexterity, Vitality, Energy. A row whose value is null is hidden: vitality, energy, mana and stamina of a mercenary;
2. Stat points remaining, Skill points remaining (only with `points`). The items do not change them, so the number is written once, in the column "With items". The label takes the two first columns (`colspan`). Above 0, the number has the class `remaining`: gold and semi-bold;
3. Stamina, Life, Mana.

Resistances: the four resistances in their own table (`table.resistances`).

- One column per difficulty Normal / Nightmare / Hell (`stats.normal`, `stats.nightmare`, `stats.hell`).
- The header of the labels says how to read a cell: `stats.withItemsBase`, "with items (base)" / « avec objets (base) ».
- Each cell is "with items (base)", e.g. `52 (0)`, `12 (-40)`, `-48 (-100)`, numbers through `formatNumber`, without the percent sign.
- Each label has its maximum under it, faint (`stats.max`, "max 75%").
- A row of values with the skills can follow each resistance ([Values with the skills](#values-with-the-skills)).

#### Values with the skills

`StatsWithSkills` of `api.ts` holds the values that the passive skills and the auras change ([`RG-PERS-03`](../functional/functional-specification.md#rg-pers-03)). It also counts the active skills with a duration ([`RG-PERS-10`](../functional/functional-specification.md#rg-pers-10)). A value that none of them changes is null. `SheetCharacter` passes `stats.withSkills[weaponSet]`. `SheetMercenary` passes `mercenaryStats.withSkills[weaponSet]`. The values of a mercenary count:

- the auras;
- the passive skill of the mercenary (Iron Skin of a Barbarian);
- the active skills of the character that reach its mercenary.

In this section, "skill" also means an aura.

| Block | What it shows | When |
|---|---|---|
| Statistics, both tables of `StatsPanel` | a column `td.skilled`, headed `stats.withSkills`: "With skills" / « Avec compétences » | a skill changes the stamina, the life, the mana, the defense, an attack rating or a damage |
| Resistances | a row `tr.skilled`, labelled `stats.withSkills`, under the resistance | the API gives values with the skills for this resistance |
| Advanced statistics | a title `h5` with the same text, then the lines changed or added | the list `advanced` is not empty |

- The API gives values with the skills for a resistance in two cases. A skill changes the resistance in at least one difficulty, or it changes only its detail.
- A block without any such value looks the same as without skills.
- `withSkills` can hold advanced lines only. It is then not null, but the two tables of `StatsPanel` have no column of the skills.
- One value, `skilled`, tells whether both tables of `StatsPanel` have this column. So their columns stay aligned.
- With this column, each table has the class `with-skills`. Its three columns of values then take 19, 22 and 26% of the width.
- The cell of a row that no skill changes stays empty.
- `maxResistances` holds the maximum of each resistance that an aura raises. The label of the resistance then shows this maximum.
- A value with the items is gold when it reaches the maximum with the items. A value with the skills is gold when it reaches the maximum of the label.
- The class `raised` or `lowered` compares the value with the skills to the value with the items. The exceptions are in [Formats and labels](#formats-and-labels).
- Each value is a [`SourcedValue`](#sourcedvalue). In its detail, the line of a skill gives the name of the skill and its level. Example: "Levitation Mastery (level 5)". The line of an active aura also tells where it comes from. The line of an aura that is not active says that it is a passive bonus ([Lines of `StatSources`](#lines-of-statsources)).

#### Auras chosen (`auraChoice.ts`)

This module remembers in the browser which auras count for a character. [`AuraChoice`](#aurachoice) reads and writes the choice. The active aura of the character itself is not in this choice. It is the skill of its right button ([Skills chosen](#skills-chosen-skillchoicets)).

Each aura has a key. Its form is `<origin>:<skill id>`. The skill id is the column `*Id` of `skills.txt`. Example: `mercenary:98` is Might, the aura of the mercenary.

The origin is one of these:

| Origin | Where the aura comes from |
|---|---|
| `item` | an item of the character |
| `mercenary` | the mercenary |
| `mercenaryItem` | an item of the mercenary |

Each aura is switched on or off separately.

The choice is an `AuraChoice`. Its only field is `off`. It holds the keys of the auras switched off. By default, `off` is empty. Every aura then counts.

The functions of the module:

| Function | What it does |
|---|---|
| `auraChoice(mode, characterId)` | gives the choice remembered for the character |
| `switchAura(mode, characterId, key, on)` | switches an aura on or off |
| `countedAuras(available, choice)` | gives the available keys that count, as a set |
| `aurasParameter(counted)` | writes these keys as one text, sorted and separated by commas |
| `chosenAuras(options, choice)` | gives the text of `aurasParameter` for the auras offered and a choice. Without a choice, it takes the default one |

- `aurasParameter` gives an empty text when no aura counts.
- `countedAuras` ignores a key of the choice that is not available. The key stays in the choice. It applies again when the aura is back.
- A stored choice can also hold a field `own`, the own aura of the character. `auraChoice` ignores this field and keeps `off`.

The browser keeps the choice as told in [Choices kept in the browser](#choices-kept-in-the-browser-storedchoicets).

#### Skills chosen (`skillChoice.ts`)

This module remembers in the browser the skills chosen for a character:

- the skills of its two buttons ([`RG-PERS-08`](../functional/functional-specification.md#rg-pers-08));
- the attack skill of its mercenary ([`RG-PERS-09`](../functional/functional-specification.md#rg-pers-09)).

`CharacterDetail` puts the choice in the request of the sheet.

The choice is a `SkillChoice`. Its fields are the parameters of the request ([Skills of the buttons](api.md#skills-of-the-buttons)):

| Field | What it holds |
|---|---|
| `leftSkill1`, `rightSkill1`, `leftSkill2`, `rightSkill2` | the skill of a button with the weapon set I or II. 0 is Attack |
| `mercenarySkill` | the attack skill of the mercenary |

The module stores only what the user changed. A field left out follows the save, or the default of the backend.

| Function | What it does |
|---|---|
| `skillChoice(mode, characterId)` | gives the choice remembered for the character |
| `chooseSkill(mode, characterId, button, skillId, savedSkillId)` | chooses the skill of a button. With the skill of the save (`savedSkillId`), the button follows the save again |
| `hasChosenSkills(choice)` | tells whether a button was changed |
| `backToSavedSkills(mode, characterId)` | gives the four buttons back to the save. The skill of the mercenary stays |
| `chooseMercenarySkill(mode, characterId, skillId, defaultSkillId)` | chooses the attack skill of the mercenary. With the default skill (`defaultSkillId`), the module forgets the choice |

The API refuses the whole sheet for a value that it cannot read. So `skillChoice` checks each field. When one field is wrong, it gives the default choice. It leaves out an unknown field.

#### Active skills chosen (`timedSkillChoice.ts`)

This module remembers in the browser the skills with a duration that the user says are active ([`RG-PERS-10`](../functional/functional-specification.md#rg-pers-10)). [`TimedSkillChoice`](#timedskillchoice) reads and writes the choice. `CharacterDetail` puts it in the request of the sheet, in the parameter [`timedSkills`](api.md#active-skills-with-a-duration). The skills that the items of the mercenary cast have a choice of their own. It goes in the parameter `mercenaryTimedSkills`.

The choice is a list of ids, the field `id` of `TimedSkillOption`. By default the list is empty. No skill is then active.

| `id` | What it is |
|---|---|
| `"60"` | the skill of the character. The number is the column `*Id` of `skills.txt` |
| `"60i"` | the same skill, from an item |

Example: `["149", "60i"]` is Battle Orders of the character and Chilling Armor of an item.

| Function | What it does |
|---|---|
| `timedSkillChoice(mode, characterId, what)` | gives the skills remembered for the character |
| `switchTimedSkill(mode, characterId, skill, on, what)` | makes a skill active or not. A skill made active takes away those that it excludes (`excludes`) |
| `forgetTimedSkills(mode, characterId)` | makes every skill of the character inactive. The choice of the mercenary stays |
| `timedSkillsParameter(ids)` | writes the ids as one text, separated by commas. It gives undefined without a skill, so the request has no parameter |
| `timedSkillGroups(options)` | puts the skills offered in groups. A single skill of a group can be active. A skill alone in its group excludes nothing |

`what` (`TimedSkillsOf` of `storedChoice.ts`) tells whose skills the choice holds. Each value has its own storage key, which holds its name. Each value also has its own parameter in the request, of the same name:

| `what` | Skills |
|---|---|
| `timedSkills` (default) | those of the character |
| `mercenaryTimedSkills` | those that the items of the mercenary cast |

`timedSkillGroups` makes the groups from the fields `excludes` and `asksFor` of the options. It knows no skill by its name nor by its id. In a group, the options of the same `skillId` follow each other. So the skill of an item is right under the same skill of the character.

A group is a list of `SkillBranch`:

| Field | What it is |
|---|---|
| `option` | a skill of the group |
| `dependents` | the skills that ask for this one (`asksFor`). Example: Feral Rage for Werewolf. They have no group of their own |

- A skill of the choice can be missing from the sheet. Example: its item was moved. The skill stays in the choice, and the API ignores it. It counts again when it is back.
- The stored list can hold a number. It is read as the id of the skill of the character: 60 gives `"60"`.
- A stored value that is not a list of ids gives an empty choice.
- `timedSkillChoice` is reactive. A computed value that reads it changes with each choice made on the page. So the boxes follow the link "Back to the skills of the game" at once.

#### `SelectedSkills`

`SelectedSkills` is the Skills block of a wearer. The Character and Mercenary tabs use it. It draws a title, one card per selected skill, and a link back to the first skills. It does not read the API. It receives the cards and emits the choices.

| Prop or event | What it is |
|---|---|
| prop `cards: SkillCard[]` | the cards, in their order |
| prop `back: string \| null` | the text of the link back. Null hides the link |
| prop `backHint: string` (optional) | the tooltip of the link back |
| prop `enchanted: boolean` (optional) | Enchant is active. Each card receives it |
| prop `attack: DamageLine[]` (optional) | the damage of the normal attack. Each card receives it. Only the Character tab gives it |
| event `choose: [key, skillId]` | a skill was chosen on the card `key` |
| event `reset` | the link was clicked |
| event `pick: [itemId]` | an item was clicked in the values |

`skillCards.ts` holds the type `SkillCard` and makes the cards:

- `characterSkillCards(buttons, set, trees)` gives one card for the left button and one for the right button. `trees` are the names of the trees of the class;
- `itemAuraCards(buttons)` gives one card per aura of `SkillButtons.auras`. These are the auras of the items that deal a damage around the character. `CharacterDetail` puts them after the two buttons;
- `mercenarySkillCards(skills, set)` gives the card of the attack skill, then the card of the aura. A mercenary without an aura has one card.

`set` is the weapon set of the character shown, 0 or 1. It chooses the values of the attack skill of the mercenary too.

| Field | Character | Mercenary |
|---|---|---|
| `key` | the button and its weapon set, as `skillChoice.ts` names them: `leftSkill1`… | `attack` or `aura` |
| `side` | `selectedSkills.left` or `selectedSkills.right` | `selectedSkills.attack` or `selectedSkills.auraCard` |
| `skill` | the skill of the button, taken from `SkillButtons.usable` | the skill, taken from `MercenarySkills.usable` |
| `button` | its `SkillButton`. The card reads its `values` and its `level` | its values and its level |
| `counted` | the sentence above the values, see the next table | none |
| `baseHint` | the title of the number in parentheses: the points invested (`selectedSkills.points`) | `selectedSkills.withoutItems`: "Level without its items" |
| `groups` | the skills that this button accepts, in the groups of the [menu](#skillmenu) | its attack skills, in one group without a name. None for the aura |
| `note` | for an aura, `selectedSkills.activeAura` | for the aura, `selectedSkills.alwaysActive`: "It is always active." |

A card of `itemAuraCards` differs from the two others of the character:

| Field | Value |
|---|---|
| `key` | `aura` and the id of the skill: `aura118` |
| `side` | `selectedSkills.auraCard`: "Aura" |
| `skill` | made from the aura. Its `base` is 0, because no point is invested in it |
| `button` | the level and the values of the aura |
| `baseHint`, `groups`, `counted` | none. So the card has no number after the level and no menu |
| `note` | `selectedSkills.around`: "Damage around the character. The maximum is for the closest enemies." |

`counted` tells what the values count of the [active skills](#timedskillchoice). `{block}` is the title of their block, `timedSkills.title`. The first case that applies gives the sentence:

| Case | Key | Text |
|---|---|---|
| `holyShield` is true | `selectedSkills.withSkill` | "With Holy Shield, ticked in “Active skills”." |
| `holyShield` is false | `selectedSkills.withoutSkill` | "Without Holy Shield. To count it, tick it in “Active skills”." |
| `shapes` holds more than one shape | `selectedSkills.inShape` | "Values with Werewolf. The shape is chosen in “Active skills”." |
| any other | none | none |

`holyShield` is null when the skill is not Smite, or when the weapon set does not offer Holy Shield.

`CharacterDetail` fills the slot `skills` of the two tabs:

| Tab | When there is no block | Text of the link back | When the link shows |
|---|---|---|---|
| Character | `stats.skillButtons[weaponSet]` is null | `selectedSkills.reset`: "Back to the skills of the game" | a button of either weapon set was changed (`hasChosenSkills`), or an active skill is ticked |
| Mercenary | `mercenaryStats` is null | `selectedSkills.resetMercenary`: "Back to the default skill" | `skillId` of `MercenaryAttack` is not `defaultSkillId` |

The API ignores a remembered skill that the mercenary does not have. This happens after another mercenary was hired. The default skill is then shown, without the link.

The link of the Character tab also unticks the active skills of the character (`forgetTimedSkills`). Those of the mercenary stay. Its tooltip (`selectedSkills.resetHint`) says so: "This also unticks all the active skills." The auras do not change. The link of the Mercenary tab only forgets the attack skill of the mercenary. It has no tooltip.

#### `SelectedSkillCard`

`SelectedSkillCard` draws one card. Its head holds the picture, the side, the name, the level and the number in parentheses. With `groups`, the head is a button that opens the menu (`useDropdown`). Without them, it is a plain element without the ▾. A choice, Escape or a press outside closes the menu. The focus then goes back to the head.

The card shows two numbers:

- the level is `button.level`. The values count this level. An active Battle Command raises it;
- the number in parentheses is `skill.base`. Without `baseHint`, the card does not write it.

The level has the class `raised` when it is above `skill.base`. The level of `skill` does not count Battle Command. Only the menu shows it.

When the card has a sentence `counted`, it follows the head. The card has no control for it. The user changes the active skills in [`TimedSkillChoice`](#timedskillchoice).

The rows of the values follow. Each value is a [`SourcedValue`](#sourcedvalue), so it has its detail.

| Values of the skill | Rows |
|---|---|
| `hits` | the attack rating and the damage of each hit. A row without a value is left out. With two hits, the name of the weapon stands above its rows, as a link |
| `converted` | "Physical damage → Magic damage" and the percent, without a detail |
| `ownDamage` | "Damage of the skill itself" (`stats.damage.own`), in the colour of its type. Examples: the lightning of Charged Strike, the poison of Plague Javelin. The detail of a poison gives its duration, as for a weapon |
| `perSecond` | "Fire damage per second" (`stats.damage.perSecond`) |
| `damage` | one row per type, named by the type. With `perSecond`, the name says "at once" (`stats.damage.atOnce`) |

The attack rating is `raised` when it is above the sum of its `base` lines.

At most one sentence stands under the values. The first case that applies gives it:

| Case | Sentence |
|---|---|
| the card has a `note` | the note |
| `kind` is `otherWeapon` | `selectedSkills.otherWeapon`: "This skill needs another weapon or a shield." |
| there is no row | `selectedSkills.noDamage`: "No damage to show for this skill." |

`selectedSkills.noDamage` also stands for a skill whose calculation is not known.

`cardSections` of `skillRows.ts` makes these rows. The [summary of the Overview](#overviewsummary) takes its rows from the same module.

`damageText.ts` gives the text, the colour and the name of a damage. `StatsPanel`, `StatSources` and `skillRows.ts` share it.

With the prop `enchanted`, the damage of each hit takes the [colour of Enchant](#defense-attack-rating-and-damage). The rows of `ownDamage`, `perSecond` and `damage` keep the colour of their type. So the card of a spell and the card of an aura do not change.

The damage of Dragon Talon, of Dragon Flight and of Vengeance takes the [colour of the normal attack](../functional/calculation-engine.md#colour-of-the-damage) when this attack has an element:

- `COLORED_BY_ATTACK` of `damageText.ts` holds the ids of these three skills: 255, 275 and 111.
- `attackDamage(stats, set)` of `damageText.ts` gives the damage lines of the normal attack with a weapon set. `CharacterDetail` passes them to `SelectedSkills` in the prop `attack`. `OverviewSummary` calls it too.
- For these three skills, `skillRows.ts` calls `damageColor` with the lines of `attack`. When it gives no colour, the damage keeps the colour of the lines of the hit. The two kicks then have no colour, and Vengeance is blue. The text and the detail always come from the hit.

`attackDamage` reads the statistics that the sheet already has:

| Weapons in hand | Lines |
|---|---|
| two | those of each weapon of `stats.twoWeapons[set]`, put together |
| any other case | those of the weapon set |

In both cases, it takes `withSkills.damage`. When the skills do not change the damage, `withSkills` or its `damage` is null. It then takes `damage`, the value with the items.

#### `SkillMenu`

`SkillMenu` is the menu of a card (`role="menu"`, class `floats`). It draws the skills of the `groups` of the card as icons. For a character, `skillCards.ts` makes these groups, in this order. It leaves out a group without a skill.

1. Attack and the throws, without a title. They are the skills whose `level` is null;
2. one group per tree, sorted by row then by column (`cell`);
3. "Skills from items" (`skills.fromItems`): the skills with a level but without a `cell`.

- Each icon is a `menuitemradio`. Its label gives the name, then the level, then "aura" for an aura. The line at the bottom shows the same words for the icon under the pointer or with the focus.
- The skill of the button takes the focus when the menu opens. `trapFocus` keeps the focus in the menu.
- An arrow goes to the previous or to the next icon, across the groups. After the last icon comes the first.
- Escape emits `escape`. The other keys do not reach the sheet, except Tab.

`SkillPicture` draws the picture of a skill, on the card and in the menu. `skillIcons.ts` gives it:

| Skill | Picture |
|---|---|
| it has an image | `skillIcon(icon)` |
| Attack, Throw, Left Hand Throw | `skillPaths(icon)`: a pictogram drawn by the project |
| any other | its name |

#### Choices kept in the browser (`storedChoice.ts`)

`auraChoice.ts`, `skillChoice.ts` and `timedSkillChoice.ts` keep their choices in `localStorage` through this module:

| Function | What it does |
|---|---|
| `choiceKey(what, mode, characterId)` | gives the storage key. `what` is `auras`, `skills`, `timedSkills` or `mercenaryTimedSkills` |
| `storedChoice(key)` | reads the value of a key. It gives null when there is none or when it cannot be read |
| `storeChoice(key, choice)` | writes a choice in JSON |

- The storage key is `d2r.<what>.<gameKind>.<softcore or hardcore>.<character id>`.
- The character id is `CharacterInfo.id`. Its form is `<folder>/<name>`. The folder is empty for an active character. Example: `/Eikar`.
- The id changes when the character moves to another folder. The choice does not follow the character.
- The moved character takes the choice already stored for its new id. Without one, it takes the default.
- A move erases no choice. So a character put back in its first folder finds its old choice again.
- A malformed value gives the default. A storage that cannot be read gives the default too.
- A write is not guarded, as in most other modules that use `localStorage`. When the browser refuses it, the function that changes the choice throws the error of the browser. The stored choice does not change.

#### `AuraChoice`

`AuraChoice` lets the user choose the auras that count. It keeps the choice through [`auraChoice.ts`](#auras-chosen-aurachoicets). `CharacterDetail` gives it to the slot `counted` of `SheetCharacter` and of `SheetMercenary`, under the main statistics. On its event `change`, `CharacterDetail` reads the sheet again, unless the last reading already has this choice ([Tabs of the sheet](#tabs-of-the-sheet)).

| Prop or event | What it is |
|---|---|
| prop `options: AuraOption[]` | all the auras of the answer, `CharacterDetail.auras`, in the order they are drawn |
| prop `mode: GameMode` | the game mode of the character |
| prop `characterId: string` | the `CharacterInfo.id` of the character |
| prop `weaponSet: number` | the weapon set shown by the sheet: 0 for the set I, 1 for the set II |
| prop `characterName: string` | the name of the character |
| prop `mercenaryName: string \| undefined` | the name of its mercenary, undefined when the mercenary is not known |
| prop `mercenary: boolean` (optional) | the block is on the Mercenary tab |
| event `change: [auras: string]` | the keys of the auras that count, as `aurasParameter` writes them |

Without a known mercenary, there is no aura of a mercenary.

The type `AuraOption` is in `api.ts`:

| Field | What it holds |
|---|---|
| `key` | the key of the aura |
| `skillId` | the skill. The component does not use it |
| `name` | the name of the skill, in the item language |
| `origin` | `item`, `mercenary` or `mercenaryItem` |
| `levels` | the level with each weapon set, I then II. The active skills can change it, so `CharacterDetail` takes the options of each answer |
| `sources` | the items that give the aura, for `item` and `mercenaryItem` |
| `levelSources` | the items that only raise the level. The component does not use them |
| `reachesCharacter`, `reachesMercenary` | whether the aura has an effect on the character, on its mercenary |

An item of `sources` (`AuraSource`) has a `name`, an `itemId` and a `slot`. The `slot` is the number of its place on the equipment (1 to 12). It is null for a charm and for the bonuses of a set.

- The component shows `name` as received.
- A level is null for a weapon set without the aura. At least one level is known.

The block is a [`ChoiceList`](#choicelist). Its title is `auras.others`, "Other auras" / « Autres auras ». It has one checkbox per aura, ticked by default. Without any aura to draw, there is no block.

An aura is drawn when both conditions are true:

- it has an effect on the wearer of the tab: `reachesCharacter` on the Character tab, `reachesMercenary` on the Mercenary tab;
- the weapon set shown has it: `levels[weaponSet]` is not null.

The API gives no option for Sanctuary, which changes no value of the sheet. So Sanctuary has a card (`itemAuraCards`) but no checkbox.

An aura that is not drawn keeps its state in the stored choice. The text of `change` counts all the `options`. So the key of a ticked aura stays in it, even when the aura is not drawn. A change of tab or of weapon set then asks for no new reading. The choice is the same for both tabs and both sets.

Each line gives the name, the level, then the origin. The level is a `span.level`. When an item gives the aura (origins `item` and `mercenaryItem`), the level has the class `from-item`. This class colours it in `--blue`.

The level:

| Case | Text |
|---|---|
| same level with both weapon sets | "lvl 20" (`chars.level`) |
| the other set gives another level, or does not have the aura | the level of the set shown, with its name: "lvl 30 (weapon set II)" (`levelInSet` of `weaponSets.ts`) |

The origin:

| Case | Text |
|---|---|
| aura of an item | "Mania (Valhara, right hand)" |
| aura of the mercenary | "mercenary (Ilzan)" (`auras.mercenary`) |
| aura of an item of the mercenary | "Pride (Ilzan, right hand)" |

- The carrier comes first in the parentheses, then the place of the item.
- The place comes from `slot`, through `SLOTS` of `dollSlots.ts`. Its text is the one of the equipment doll (`layout.slot.*`). Its first letter becomes lower case.
- For an aura of the character's items, the component leaves out the items in the hands of the other weapon set. With the set I, these are the slots 11 and 12. With the set II, these are the slots 4 and 5.
- The mercenary has a single set. So the component leaves out none of its items.
- An item without a `slot` has no place: "Mania (Valhara)".
- Several items are separated by ", ". Each one has its own parentheses.
- The names of the aura and of the items are in the item language, as received. The other words are in the interface language (`t()`), like the rest of the block.

The component sends the event `change`:

- once when it is created, even without an option. Without an option, the text is empty;
- then each time the text changes. New options that give the same text send nothing.

The component reads the stored choice again in these cases:

- the user makes a choice;
- the character, the mode or the options change.

#### `TimedSkillChoice`

`TimedSkillChoice` lets the user say which skills with a duration are active. It keeps the choice through [`timedSkillChoice.ts`](#active-skills-chosen-timedskillchoicets). `CharacterDetail` puts it in the slot `counted` of `SheetCharacter` and of `SheetMercenary`, after `AuraChoice`. On its event `change`, `CharacterDetail` reads the sheet again.

| Prop or event | What it is |
|---|---|
| prop `options: TimedSkillOption[]` | the skills offered, in the order they are drawn: `stats.timedSkills[weaponSet]` for the weapon set shown, or `stats.mercenaryTimedSkills` |
| prop `mode: GameMode` | the game mode of the character |
| prop `characterId: string` | the `CharacterInfo.id` of the character |
| prop `weaponSet: number` | the weapon set shown by the sheet: 0 for the set I, 1 for the set II |
| prop `mercenary: boolean` (optional) | the block is on the Mercenary tab |
| prop `what: TimedSkillsOf` (optional) | whose skills they are: `timedSkills` by default, or `mercenaryTimedSkills` |
| event `change` | the remembered choice changed |

The type `TimedSkillOption` is in `api.ts`. Its fields are in [data-model.md](data-model.md) and in [api.md](api.md#timedskills-of-stats).

The block is a [`ChoiceList`](#choicelist). `timedSkillGroups` gives the control of each skill:

| Skill | Where it is drawn |
|---|---|
| alone in its group | a checkbox (prop `rows`) |
| in a group of two skills or more | a radio button (prop `groups`) |
| in the `dependents` of another skill | a checkbox under the line of that skill (`under`) |

The Mercenary tab filters the skills first, then makes the groups. Without any skill, the component draws nothing.

| Tab | Title | Skills |
|---|---|---|
| Character | `timedSkills.title`: "Active skills" / « Compétences actives » | all the options |
| Mercenary | `timedSkills.titleMercenary`: "Active skills of the character" / « Compétences actives du personnage » | those that also change the values of the mercenary (`reachesMercenary`) |
| Mercenary, second block | `timedSkills.titleCastByMercenary`: "Active skills of the mercenary" / « Compétences actives du mercenaire » | `stats.mercenaryTimedSkills`, with `what="mercenaryTimedSkills"` |

- The tooltip of the title is `timedSkills.hint`: "The save does not tell which skills are active. Choose the ones to count."
- Each line gives the name of the skill, then its level: "Battle Orders · lvl 32".
- The level can come from the weapon set that is not shown. The line then names this set: "lvl 6 (weapon set II)" (`levelInSet` of `weaponSets.ts`). The second block of the Mercenary tab never names a set.
- An item can give the skill: it casts the skill or holds charges of it. The field `item` then holds this item (`SkillItem` of `api.ts`). The field is null for a skill of the character.
- The line of such a skill ends with the text of the `trigger` of the item: "Chilling Armor · lvl 15 · Fortitude, 20% when struck".

The texts of the triggers:

| `trigger` | Key | Text |
|---|---|---|
| `attack` | `timedSkills.item.attack` | "Fortitude, 20% on attack" |
| `striking` | `timedSkills.item.striking` | "Fortitude, 20% on striking" |
| `kill` | `timedSkills.item.kill` | "Fortitude, 20% on kill" |
| `struck` | `timedSkills.item.struck` | "Fortitude, 20% when struck" / « Fortitude, 20 % quand vous êtes touché » |
| `struck`, item of the mercenary | `timedSkills.item.mercenaryStruck` | "Fortitude, 20% when struck" / « Fortitude, 20 % quand il est touché » |
| `charges` | `timedSkills.item.charges` | "Demon Limb, charges" (`chance` is null) |

The name of the item is in the item language, as received. The rest is in the interface language.

**Choice.** The state of a line comes from the choice of the browser. So it changes at once, before the answer of the API. Each action emits `change` once:

| Action | Effect on the choice |
|---|---|
| tick a box, or pick a radio button | adds the skill, without those that it excludes |
| tick a skill that asks for a shape | adds its shape too |
| untick a box | removes the skill, with its `dependents` |
| pick "None" | removes every skill of the group, with their `dependents` |

**Several skills of a group.** The browser can hold several of them. Example: a skill leaves the list, the user picks another one, then the first one comes back. The list then selects the first of them, in the order of the options. The API counts the same one.

**Heading of a group.** The field `group` of the first skill chooses the text. Its value is the column `group` of `states.txt`, for the state of the skill. This field only names the group. The field `excludes` makes the groups.

| `group` | Key | Text |
|---|---|---|
| 1 | `timedSkills.coldArmors` | "Cold armors: only one at a time" / « Armures de froid : une seule à la fois » |
| 2 | `timedSkills.shadowDisciplines` | "Shadow disciplines: only one at a time" / « Disciplines de l'ombre : une seule à la fois » |
| 3 | `timedSkills.shapes` | "Shapes: only one at a time" / « Métamorphoses : une seule à la fois » |
| 6 | `timedSkills.hexes` | "Hexes: only one at a time" / « Maléfices : un seul à la fois » |
| another one, or null, with a single `skillId` in the group | `timedSkills.oneSource` | "Venom: only one source at a time" / « Venin : une seule source à la fois » |
| another one, or null, in the other cases | `timedSkills.oneAtATime` | "Only one at a time" / « Une seule à la fois » |

Each text is a whole sentence, because its grammar depends on the group. The first line of a group is `timedSkills.none`, "None" / « Aucune ». For the hexes, it is `timedSkills.noHex`, "None" / « Aucun ».

**Skill without its shape.** The choice of the browser can hold a skill without the shape that it asks for (`asksFor`). The API does not count this skill. Its line stays ticked, and its text is greyed (class `inactive`). The reason (`span.reason`) stands under the text: `timedSkills.needs`, "Needs Werewolf active". The reason goes away as soon as the user picks the shape or unticks the skill.

```mermaid
flowchart TD
  tick["The user clicks a box or a radio button"] --> kind{"What does the click do?"}
  kind -- "makes a skill active" --> store["switchTimedSkill: adds the skill and its shape, removes the excluded skills"]
  kind -- "unticks a skill" --> untick["switchTimedSkill: removes the skill and its dependents"]
  kind -- "None" --> leave["switchTimedSkill: removes the skills of the group and their dependents"]
  store --> box["The lines change at once"]
  untick --> box
  untick --> change
  leave --> box
  leave --> change
  store --> change["Event change"]
  change --> load["CharacterDetail reads the sheet with timedSkills and mercenaryTimedSkills"]
  load --> values["New values with the skills, in the two tabs"]
```

#### `ChoiceList`

`ChoiceList` draws the list of `AuraChoice` and of `TimedSkillChoice`. The checkboxes come first, then the groups of radio buttons. The component keeps no choice.

| Prop, event or slot | What it is |
|---|---|
| prop `title: string` | the `legend` of its `fieldset` |
| prop `hint: string` (optional) | the tooltip of the title |
| prop `rows` | the lines with a checkbox. Each one has a `key` and `checked`. With `under`, the line is indented under the one above |
| prop `groups` (optional) | the lines that exclude each other. Each group has a `key`, a `title`, the text `none` of its first line and its `rows`. A line has a radio button, or a checkbox with `under` |
| event `switch: [key, on]` | the user clicked the box or the radio button of a line |
| event `none: [key]` | the user picked "None" in the group of this key |
| default slot, with `row` | the text of a line |

- Without a line nor a group, it draws nothing.
- A group is a `fieldset` inside the `fieldset` of the list. Its `legend` is its `title`.
- The first line of a group is its `none`. It is selected when no other radio button of the group is selected.
- The radio buttons of a group share a `name`. This name joins `useId()` and the key of the group. So two lists of the page never share a group.
- `ChoiceLine` draws one line. The line is a `label`. It holds a checkbox or a radio button, then the text.

#### `AdvancedStats`

`AdvancedStats` draws the [advanced statistics](../functional/calculation-engine.md#advanced-statistics) of a wearer. `SheetCharacter` and `SheetMercenary` use it.

| Prop or event | What it is |
|---|---|
| prop `lines: AdvancedStatLine[]` | the lines of the items, in the order of the API |
| prop `withSkills: AdvancedStatLine[]` (optional) | the lines that the skills change or add, in the order of the API |
| prop `passiveChances: PassiveChance[]` (optional) | the chances of critical strike and of pierce of the passive skills and of the items, in the order of the API. Only `SheetCharacter` gives it |
| prop `passiveSkills: PassiveSkill[]` (optional) | the passive skills whose effect no other value shows, in the order of the API. Only `SheetCharacter` gives it |
| event `pick: [itemId]` | an item was clicked in the detail of a line |

- The lines are a list (`ul`), one `li` per line. The key of a line is its `stat` and its `layer`, because two auras have the same `stat`.
- The component shows the `text` of a line as received. It is a complete text of the game, in the item language. No i18n key names a statistic.
- Each line is a [`SourcedValue`](#sourcedvalue) with `tag="span"`. Its `lines` are the `sources` of the line. The whole row opens the detail.
- The detail opens on the left, under the start of the text: `li :deep(.sources) { right: auto; left: 0 }`.
- Without any line of the items, a faint dash `—` replaces their list (`p.none`).
- The lines of `withSkills` make a second list, under its title ([Values with the skills](#values-with-the-skills)).
- The chances and the passive skills make the last list ([`RG-PERS-06`](../functional/functional-specification.md#rg-pers-06)):
  - its title is an `h5` too, with the key `stats.passiveSkills`: "Passive skills" / « Compétences passives »;
  - it has no title when both are empty;
  - the chances come first, see [Chances of critical strike and of pierce](#chances-of-critical-strike-and-of-pierce);
  - each skill is one `li.passive`. `.skill` holds its name and its level, with the key `stats.source.skill`: "Dodge (level 7)". `.given` holds its `lines`, one under the other;
  - the row of a skill is plain text. The API gives no source for it, so it has no detail.

The field `numbered` tells whether the text of the line shows a number. It decides what the detail shows:

| `numbered` | `total` given to `SourcedValue` | Detail |
|---|---|---|
| true | `value` | each source with its share, then the total |
| false, for example "Monster Fire Immunity is Sundered" | null | the names of the sources only |

The shares and the total of a line have no percent sign. The API does not give the unit of a line.

##### Chances of critical strike and of pierce

Each `PassiveChance` is one `li`. It is a [`SourcedValue`](#sourcedvalue) that shows the `text` as received. Its `rolls` give the detail ([Rolls of a chance](#rolls-of-a-chance)).

With two weapons whose chances differ, the API gives one chance per weapon, the right hand first. Each one then has the field `weapon`: the `name` of the weapon in the item language, and its `itemId`. Without this field, the chance holds for every hit.

Two chances can have the same text. Words in parentheses then follow the text, in `.precision`:

| Chance | Words | Example |
|---|---|---|
| with `weapon` | the name of the weapon | "98% Chance to Pierce (Grief)" |
| `thrownCriticalStrike` with `weapon` | the key `stats.thrownWeapons`, then the name of the weapon | "19% Chance of Critical Strike (thrown weapons, Grief)" |
| `thrownCriticalStrike` | the key `stats.thrownWeapons` | "19% Chance of Critical Strike (thrown weapons)" / « (armes lancées) » |
| any other | none | "98% Chance to Pierce" |

- The name of a weapon is a `button.link`. A click emits `pick` with its `itemId`, so `CharacterDetail` opens the card of the weapon.
- Its click and its focus do not reach the `SourcedValue` of the row. So they do not pin the detail of the chance.
- The detail names the weapon too: `SourcedValue` gives the prop `weapon` to `StatSources`, which writes it in a `caption` above the lines.
- The key of a chance is its place in the list, because the same `kind` can come twice.

#### Formats and labels

- The maximum of a resistance goes through `stats.percent` (`{n}%`, `{n} %` in French).
- Numbers go through `formatNumber`.
- The labels use the keys `stats.*`. Their French texts are those of the French game: Force, Dextérité, Vitalité, Énergie, Points de stat. restants, Endurance, Vie, Mana, Résistance au feu / au froid / à la foudre / au poison, Cauchemar, Enfer.

The texts of the statistics are in two languages:

| Text | Language |
|---|---|
| the names of the rows of `StatsPanel`: Strength to Mana, Defense, Attack rating, Damage | item (`tItem`) |
| the names of the resistances | item (`tItem`) |
| the maximum of a resistance ("max 75%") | item (`tItem`) |
| the lines of the advanced statistics | item, as received |
| the names of the skills, of the auras and of the items | item, as received |
| the lines `strength` and `dexterity` of a detail, named like the rows | item (`tItem`) |
| the names of the types of damage, in the detail of a damage | item (`tItem`) |
| the titles of the blocks | interface (`t`) |
| the headings of the columns | interface (`t`) |
| "With skills", everywhere | interface (`t`) |
| the title "Passive skills" | interface (`t`) |
| the chances of critical strike and of pierce: the text and the names of the skills | item, as received |
| the chances of critical strike and of pierce: "thrown weapons", and "Deadly Strike" in their detail | item (`tItem`) |
| the detail of a chance: "of the rest" | interface (`t`) |
| the rows of the passive skills: the name and the lines | item, as received |
| the rows of the passive skills: "(level 7)" | item (`tItem`) |
| the legend of the colours and the help sentence | interface (`t`) |
| the other words of a detail: "Base", "Total", "(level 5)", "(set bonus)"… | interface (`t`) |
| the words of [`AuraChoice`](#aurachoice) and of [`TimedSkillChoice`](#timedskillchoice) | interface (`t`) |
| the names of the auras and of the active skills | item, as received |
| in the [Skills block](#selectedskills): the names of the rows, of the shapes and of Holy Shield, the title "Skills from items" | item (`tItem`) |
| in the Skills block: its title, "Left", "Right", the level, "aura", the sentences and the link | interface (`t`) |

A "With items" value is the cell, or the value before the parentheses of a resistance. A "With skills" value is the whole cell. The next table gives the classes of both. Their colours are in `ui-design-character-sheet.md`.

| Class | "With items" value | "With skills" value |
|---|---|---|
| `raised` | above the base | above the value with the items |
| `lowered` | below the base | below the value with the items |
| `capped` | a resistance at its maximum | a resistance at its maximum |

Exceptions:

- A damage never has `raised` nor `lowered`. Each value has the classes `damage <kind>` of one of its own elements ([Defense, attack rating and damage](#defense-attack-rating-and-damage)).
- A resistance at its maximum can have `capped` together with `raised` or `lowered`. The rule of `capped` comes last in the styles of `StatsPanel` and of `OverviewSummary`. So the value is gold.
- The base in parentheses keeps the class `base` only.

The legends of the raised values and of the lowered values name the items and the skills. An active skill can lower a value. Example: Berserk brings the defense to 0.

#### Detail by source

`StatsPanel` takes an optional `sources: StatBreakdown`. The types `SourceKind`, `SourceLine` and `StatBreakdown` are in `api.ts`.

- `SheetCharacter` passes `stats.equippedSources[weaponSet]` to its two panels.
- `SheetMercenary` passes `mercenaryStats.equippedSources` to its two panels.

A [`SourcedValue`](#sourcedvalue) draws each "With items" value. It opens the detail `StatSources` (`div.sources`, `role="tooltip"`, under the value). The detail holds:

1. one row per `SourceLine`, in the order received: label, then value;
2. a total row (`tr.total`, `stats.source.total`), equal to the value.

The parts received add up exactly to the value ([Whole points of the parts](../functional/calculation-engine.md#whole-points-of-the-parts)). The component computes no part and adds no row for a difference.

A value with an empty list, the unused points and every value without `sources` have no detail.

Labels of the lines are `stats.source.<kind>`, with `{name}` / `{pieces}`:

| Kind | English | French |
|---|---|---|
| `base` | "Base" | |
| `quest` | "Anya’s quest" | "Quête d’Anya" |
| `item` | the name as received | the name as received |
| `ownSetBonus` | "{name} (set bonus)" | "{name} (bonus de set)" |
| `setBonus` | "{name} ({pieces} pieces)" | "{name} ({pieces} pièces)" |
| `skill` | "{name} (level {level})" | "{name} (niveau {level})" |
| `skill` with `passiveAuraPoints` | "{name}, passive bonus ({points} base points)" | "{name}, bonus passif ({points} points de base)" |
| `percent` | "% of the maximum" | "% du maximum" |
| `penalty` | "Difficulty penalty" | "Pénalité de difficulté" |
| `cap` | "Cap" | "Plafond" |

- `quest` is for resistances only: +10 per scroll of Anya's quest read, right after the base.
- Item, set and skill names are shown as received, already in the item language.
- A line of a skill always names the skill. Example: "Blade Mastery (level 6)".

Values:

- through `formatNumber`, with `+` before a positive part;
- the base and the total unsigned;
- resistances without the percent sign, as in their table.

When `total` is null, the detail shows no value and no total row. It only names the sources. [`AdvancedStats`](#advancedstats) uses this for its lines without a number.

Colours of the rows:

- `ownSetBonus` rows carry the global class `q-set` (set green);
- `setBonus` rows carry `q-set-bonus` (`--q-set-bonus`, the game's gold `ÿc4`). The game writes the bonuses of a whole set in this gold.

With the prop `pickable`, the label of a line with an `itemId` is a `button.link`. A click emits `pick` with that id. Without it, every label is text.

| Where | `pickable` | A click on the item |
|---|---|---|
| bubble of a level (`SkillLevel`) | never | none: the name is text |
| side window of the Skills tab | always | opens the Items tab on this item (`showItem`) |
| detail of the chosen aura | always | opens the card of the item over the tab (`selectItem`) |
| detail of a value (`SourcedValue`) | when the detail is pinned, never for the damage | opens the card of the item over the tab (`selectItem`) |

`selectItem` also finds the hidden items, for example a quiver.

#### `SourcedValue`

A value and its detail by source. Four components use it:

- `StatsPanel`, for its values;
- [`AdvancedStats`](#advancedstats), for its lines and for the chances of critical strike and of pierce;
- `MercenaryCard`, for the level of the skill;
- [`SelectedSkillCard`](#selectedskillcard), for the values of a skill.

| Prop, slot or event | What it is |
|---|---|
| `tag` | the element of the cell: `td` (default) or `span` |
| `lines` | the sources. Without any line, the value is plain text |
| `damage` | the damage of the wearer, character or mercenary, by type. It replaces `lines` |
| `rolls` | the rolls of a chance, in percent. They replace `lines` |
| `total` | the value, or `{ min, max }` for damage. Null for a text without a number |
| `enhanced: 'defense' \| 'attackRating' \| 'damage'` | chooses the label of the `percent` line, see [Lines of `StatSources`](#lines-of-statsources) |
| `weapon: string` | the name of the weapon that has this value, written above the lines of the detail. Only for a [chance of one of two weapons](#chances-of-critical-strike-and-of-pierce) |
| default slot | the value |
| slot `after` | what follows the value in the cell: the base of a resistance |
| event `pick: [itemId]` | an item was clicked in the detail |

A value with a detail is a `button.link.value`, underlined with dots. Its cell has the class `detailed`.

| Action | Effect |
|---|---|
| the pointer enters the cell | the detail shows. It leaves with the pointer. It holds no link and lets the clicks through |
| a click in the cell, or the focus by the keyboard | the detail is pinned (class `pinned`). It stays until the focus leaves the cell. Its item names are links |
| Escape, with the focus in the cell | the sheet closes the detail with every item card. The focus goes back to the value |

- `SourcedValue` does not listen to Escape. It gives its pinned detail to the sheet with `useSheetPart` ([Escape and the character sheet](frontend.md#escape-and-the-character-sheet)).
- The focus is in one cell at a time, so one detail is pinned at a time.
- A detail shown by the pointer opens above the pinned one (`z-index` 21 over 20).
- `aria-expanded` of the button tells whether the detail is open.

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
3. so every composition under the sheet (statistics, mercenary, skill detail, skills summary) gets it without a prop through its parents;
4. the row (`tr`) of the line gets the global class `tone-charm` / `tone-torch` / `tone-annihilus` (`style.css`: `--charm`, `--q-crafted`, `--q-rare`). This class colours the label and the value of the line. In the detail of a damage, it colours only the value. `tr.sub` keeps the label in `--muted`.

- A damage part (`DamageSourceLine`) gets the tone of its charm too. The base and a whole-set bonus get no tone.
- In `SkillsSummary`, the muted source cell takes the colour of the row, as for a set bonus.

### Defense, attack rating and damage

(mercenary information, statistics of the character)

`StatsPanel` takes four optional props for these values. `SheetCharacter` and `SheetMercenary` pass them to the `StatsPanel` of the main statistics only.

`withSkills` goes further. Both components pass it to the `StatsPanel` of the main statistics and to the one of the resistances. They pass its list `advanced` to `AdvancedStats`.

| Prop | Type | Character | Mercenary |
|---|---|---|---|
| `defense` | `DetailedValue` | `stats.defense[weaponSet]` | `mercenaryStats.defense` |
| `attackRating` | `DetailedValue` | `stats.attackRating[weaponSet]` | `mercenaryStats.attackRating` |
| `damage` | `DamageLine[]` | `stats.damage[weaponSet]`, or an empty list when it is null | `mercenaryStats.damage`, or an empty list when it is null |
| `weapons` | `WeaponStats[] \| null` | `stats.twoWeapons[weaponSet]` | `mercenaryStats.twoWeapons` |

A `DetailedValue` (`api.ts`) holds three fields:

- `base`, the value without items;
- `withItems`, the value with items;
- `sources`, the detail by source of `withItems`.

These props draw `table.stats.combat`, under the main table:

| Row | Content |
|---|---|
| "Defense" (`stats.defense`) | base and with items, `raised` / `lowered` |
| "Attack rating" (`stats.attackRating`) | base and with items, `raised` / `lowered` |
| "Damage" (`stats.damage.total` "Damage" / "Dégâts") | the sum of the minimums and maximums of every `DamageLine`, poison with its total |

- The `SourcedValue` of the Defense row has `enhanced="defense"`. The one of the Attack rating row has `enhanced="attackRating"`.
- The cell of the Damage row is a `SourcedValue` with `colspan="2"`, `damage` and `enhanced="damage"`. Its detail names no item as a link.
- The Damage row is not drawn when `damage` is empty.
- With two usable weapons in hand, the API gives a null damage. `SheetCharacter` and `SheetMercenary` then pass an empty `damage`. The rows come from `weapons` ([Two weapons in hand](#two-weapons-in-hand)).
- The API also gives a null damage for a save that could not be read. `SheetCharacter` draws no statistics for it (see [Character tab](#character-tab)).
- The value with the skills takes its own column ([Values with the skills](#values-with-the-skills)).
- The damage range goes through `formatRange` (`i18n.ts`): `stats.damage.range` "{min}–{max}", or a single number when the minimum equals the maximum.
- The Damage row can show a value with the items and a value with the skills. Each value has the classes `damage <kind>` of one of its own elements (`damageColor`):
  - this element is the first one present, in the order poison, cold, lightning, fire, magic (`ELEMENTS` of `damageText.ts`);
  - the values of the elements do not matter;
  - without an element, the value has none of these classes.
- Enchant changes this order for the damage with the skills. `damageColor(lines, enchanted)` then puts `fire` first. A damage without fire does not count Enchant, so it keeps its colour.
  - `isEnchanted(options)` of `damageText.ts` tells whether Enchant is active. It looks for the `skillId` 52 with `active` true.
  - `SheetCharacter` gives it `stats.timedSkills[weaponSet]` for the `StatsPanel` of the main statistics. `CharacterDetail` does the same for the `SelectedSkills` of the character. During the [exchange of the two weapons](#exchange-of-the-two-weapons), these values are the simulated ones.
  - The value with the items never receives `enchanted`. The Mercenary tab does not pass it either, because Enchant does not reach the mercenary.
- The two values of the Damage row can have different colours. Example: an aura adds cold damage to a physical damage. Only the value with the skills is then blue.
- The kind `magic` of `DamageKind` (`api.ts`) never comes in this row. Only a skill of the buttons has it. The magic damage of the items does not count.
- The `.damage.*` colour rules are global in `style.css`, shared with `StatSources`.

#### Two weapons in hand

The prop `weapons` holds the values of each weapon:

| Component | Value of `weapons` | Without two usable weapons | Requirement |
|---|---|---|---|
| `SheetCharacter` | `stats.twoWeapons[weaponSet]` | absent or null | [`RG-PERS-07`](../functional/functional-specification.md#rg-pers-07) |
| `SheetMercenary` | `mercenaryStats.twoWeapons` | absent | [`EF-PERS-09`](../functional/functional-specification.md#ef-pers-09) |

The mercenary has one weapon set. So its `twoWeapons` is a single list. But the `withSkills` of each sword (`MercenaryWeaponStats`) has one element per weapon set of the character. `SheetMercenary` gives `StatsPanel` the element of `weaponSet`.

With two weapons, each weapon has its own rows. They replace the single rows "Attack rating" and "Damage". The weapons are in the order received. The rows of a weapon are:

1. `tr.weapon`: the name of the weapon, a `button.link` in a cell that takes the whole row. A click emits `pick` with the `itemId` of the weapon. `CharacterDetail` then opens its card;
2. "Attack rating": `attackRating` of the weapon, then its `withSkills.attackRating`;
3. "Damage": `damage` of the weapon, then its `withSkills.damage`.

The last two rows look like those of a single weapon. Their labels are indented 14 px.

For a mercenary, the `withSkills` of a sword counts the auras and the active skills of the character that reach the mercenary. Among these skills, only Battle Command can change an attack rating or a damage. It raises the level of the auras that come from a skill. `withSkills` is null when nothing changes the values of the sword.

#### Exchange of the two weapons

The Character tab simulates the exchange of the two weapons in hand ([`EF-PERS-15`](../functional/functional-specification.md#ef-pers-15)). The front end only reads. Nothing goes to the saves, to the settings nor to the storage of the browser.

**Components**

| Component | Its part |
|---|---|
| `WeaponExchange` | the button. Prop `exchanged`: the simulation is on. Event `toggle`: a click. It has `aria-pressed`. Its `title` and its `aria-label` are `exchange.start` or `exchange.stop` |
| `SheetCharacter` | puts the button in the slot `hands` of `CharacterLayout` when `stats.twoWeapons` has the weapon set shown. Draws the notice (`p.simulation`) while its prop `exchanged` is true. Relays the click with its event `exchange` |
| `CharacterLayout` | gives its slot `hands` and its prop `exchanged` to the doll of the character. No other parent uses them |
| `EquipmentDoll` | draws the slot `hands` in its grid. With `exchanged`, draws the item of each hand in the slot of the other hand, with the class `exchanged` |
| `CharacterDetail` | keeps the state and reads the simulated values |

`EquipmentDoll` only changes the place of the two tiles. The `ItemRecord` stays the same, with its real `x`. So the event `select` gives the right item with its real slot.

**State of `CharacterDetail`**

| Name | What it holds |
|---|---|
| `exchanges` | for each weapon set, whether the user asked for the exchange |
| `simulation` | the statistics of the last simulated answer, and the weapon sets exchanged in it |
| `exchanged` | whether the exchange of the weapon set shown is drawn: asked, and present in `simulation` |
| `characterTabStats` | the statistics of the Character tab: those of `simulation` when `exchanged`, else `stats` |
| `characterTabCards` | the cards of the Skills block, made from `characterTabStats` |

The other tabs use `stats`, which always holds the real values.

**Reading**

The request of the sheet takes two more parameters, `exchangedHands1` and `exchangedHands2` (`SheetChoice`). They are sent only when they are true. `load` reads the real sheet first, then the simulated one with the same choices. It shows both answers in the same step. So the tiles never move without their values.

```mermaid
flowchart TD
  click["click on the button"] --> on{"simulation of this set on?"}
  on -- yes --> stop["the set goes back to stats, without a request"]
  on -- no --> real["load reads the real sheet"]
  other["new scan, choice of an aura or of a skill"] --> real
  real --> asked{"a set exchanged that still has twoWeapons?"}
  asked -- no --> show["the sheet shows the real answer"]
  asked -- yes --> simulated["load reads the simulated sheet"]
  simulated -- answer --> both["the sheet takes both answers, the Character tab shows the simulated one"]
  simulated -- failure --> error["message of the error, every simulation stops"]
  error --> show
```

- The number of the last reading (`lastReading`) makes `load` ignore a late answer and a late failure.
- When the real sheet cannot be read, the former values stay. An exchange that has no values yet is given up.
- Another character empties `exchanges` and `simulation`.

#### Lines of `StatSources`

`StatSources` accepts:

- `SourceLine` or `DamageSourceLine` lines;
- or `damage: DamageLine[]`, one section per type;
- or `rolls: ChanceRoll[]`, the rolls of a chance (see [Rolls of a chance](#rolls-of-a-chance));
- and a `total`: a number, `{ min, max }` or null.
  - A `{ min, max }` total switches it to two value columns ("Min" / "Max" headers, `stats.source.min` / `max`).
  - A null total shows no value and no total row.

In the type `DamageLine` (`api.ts`), only a poison has a duration (`seconds`). A poison always has one. Under one second, the API also gives the duration in tenths of a second (`tenths`). The text then shows the tenths: "Poison damage (0.4 s)".

Each damage section:

1. `tr.section`, titled `stats.damage.<kind>` (`physical`: "Physical damage" / "Dégâts physiques"), or for poison `stats.damage.poisonLength` "Poison damage ({seconds} s)". The title is always in the item language;
2. its minimum and its maximum, in the Min and Max columns, through `formatNumber`. Each is in its own `td.damage.<kind>`, coloured by `--dmg-*`. The physical kind has no such colour and keeps the one of the text. Both are shown even when equal;
3. its `sources`, each with its minimum and its maximum.

Style of the sections:

- the section titles are semi-bold (600);
- the source rows carry `tr.sub`: their label is indented 14 px and in `--muted`. A set bonus keeps its colour, `q-set` or `q-set-bonus`;
- values are in the text colour. The values of a charm and of a set bonus keep their own colour;
- a tooltip without `damage` has neither.

The label of a `skill` line depends on its `origin` and on its `passiveAuraPoints`. The name is in the item language. The other words are in the interface language.

| `origin` | Key | Example |
|---|---|---|
| none: a passive skill or a mastery | `stats.source.skill` | "Levitation Mastery (level 5)" |
| none, with `passiveAuraPoints`: the bonus of an aura that is not active | `stats.source.passiveAura`, or `stats.source.passiveAuraOne` for one point | "Blessed Aim, passive bonus (20 base points)" |
| `own` | `stats.source.aura.own` | "Concentration (level 20, character)" |
| `item` | `stats.source.aura.item` | "Fanaticism (level 1, item)" |
| `mercenary` | `stats.source.aura.mercenary` | "Might (level 18, mercenary)" |
| `mercenaryItem` | `stats.source.aura.mercenaryItem` | "Concentration (level 20, item of the mercenary)" |

`passiveAuraPoints` holds the points invested in the aura, without the items. The bonus depends on these points alone. So the label gives them, not the `level` of the line. `tCount` chooses the singular or the plural text. Only a `SourceLine` has this field, never a `DamageSourceLine`.

Only the damage of a skill of the buttons has a `synergy` line. Its label is `stats.source.synergy`, or `stats.source.synergyOne` for one point. It gives the name of the other skill and the points invested in it (`points`). Example: "Teeth, synergy (20 base points)" / « Dents, synergie (20 points de base) ».

An aura can add elemental damage. Its line is then in the section of this damage. Example: "Holy Fire (level 5, character)".

The component keeps the order of the API for the lines of an elemental damage:

1. the items and the set bonuses;
2. the `percent` line;
3. Fire Mastery or Lightning Mastery;
4. the auras.

##### Rolls of a chance

With `rolls`, every number is a percent, through `stats.percent` ("63%", « 63 % »). A roll after the first one only counts when the ones before it failed. So the detail holds:

1. the sources of the first roll, as in an ordinary detail;
2. for each next roll:
   1. a row with what the roll adds to the chance (`value`). Its label is `stats.source.ofTheRest`: "{name}: {chance} of the rest" / « {name} : {chance} du reste »;
   2. its sources, in rows `tr.sub.part`. They are indented and in `--muted`. Their percent has no sign, because they add up to the `chance` of the roll;
3. the total, equal to the whole chance.

The `{name}` of a next roll depends on its sources:

| Sources of the roll | Name |
|---|---|
| at least one skill | the skills with their levels, separated by commas: "Blade Mastery (level 6)" |
| items and set bonuses only | `stats.source.deadlyStrike`, in the item language: "Deadly Strike" / « Coup mortel » |

Example, the reference character Valhara:

| Label | Value |
|---|---|
| Critical Strike (level 15) | +63% |
| Deadly Strike: 33% of the rest | +12% |
| Highlord's Wrath (indented) | 33% |
| Total | 75% |

A chance with a single roll, such as the pierce, has an ordinary detail with percents.

##### Labels of the percent lines

The prop `enhanced` chooses the label of a `percent` line, among the keys `stats.source.enhanced.*`:

| `enhanced` | Label |
|---|---|
| `defense` | "Enhanced defense" |
| `attackRating` | "Attack rating bonus" |
| `damage` | "Enhanced damage", for the physical damage |

The section of an element ignores `enhanced`. Its `percent` line takes the key of the element. The label is the text of the items, without the number:

| Section | Key | English | French |
|---|---|---|---|
| fire | `stats.source.enhanced.fire` | "% to Fire Skill Damage" | "% aux dégâts de Feu" |
| cold | `stats.source.enhanced.cold` | "% to Cold Skill Damage" | "% aux dégâts de Froid" |
| lightning | `stats.source.enhanced.lightning` | "% to Lightning Skill Damage" | "% aux dégâts de Foudre" |
| poison | `stats.source.enhanced.poison` | "% to Poison Skill Damage" | "% aux dégâts de Poison" |
| magic | `stats.source.enhanced.magic` | "% to Magic Skill Damage" | "% aux dégâts magiques" |

These labels are in the interface language, like the other `percent` labels.

The labels of the `strength` and `dexterity` lines are `stats.source.strength` / `dexterity`. They are always in the item language, like the rows of these statistics in `StatsPanel`.

### Floating cards of the sheet

([`EF-PERS-12`](../functional/functional-specification.md#ef-pers-12))

On the Overview, Character and Mercenary tabs (`FLOATING_TABS`), `CharacterDetail` draws one floating [`ItemCardColumn`](#itemcardcolumn) per open card. `useSheetCards` of `sheetCards.ts` gives the cards, and `useFloatingCards` of `floatingCards.ts` holds them. [frontend.md, Several floating cards](frontend.md#several-floating-cards-usefloatingcards) describes how they open, are pinned, are folded and close.

The elements:

| Element | What it is |
|---|---|
| `.body` | the positioned element from which the places count |
| `.item-cards` | an empty box in the top left corner of `.body`, which holds the cards |
| `.item-card` | the class of a card on this page: 300 px wide, 268 px in a window of 1300 px or less |

- `.item-cards` is above the grids and below the menus and the windows (`z-index` 5).
- It is not drawn while another character is read.
- Its key is the tab shown. So another tab draws the cards again, each one beside the layout of that tab. A card that the user has moved keeps its place.

The props of each card:

| Prop | Value |
|---|---|
| `item`, `item-id` | the `item` and the `id` of the record of the card |
| `place` | the record itself: the band shows the portrait of the owner, the item, the owner, the place and the size. For an archived owner, it also shows the folder. |
| `wearer` | `wearerOf` of the item (see [Requirements not met](#requirements-not-met)) |
| `read-only` | `readOnly` |
| `floating` | true |
| the others | given by `bind` |

Where a card opens:

| Item | Its card opens beside |
|---|---|
| an item with a tile | the `.grid` that holds it: a grid of items or a doll |
| an item without a tile, for example an item of the belt or of the weapon set not shown | the whole layout (`.layout-panels`) |
| an item on a tab without a layout: the Character and Mercenary tabs of a mule | the panel of the tab (`[role="tabpanel"]`) |

What happens next:

- The layout highlights the tile of `selected` only.
- A click on a tile (`.tile`), on a link (`.link`) or on the tab bar (`.subtabs`) does not close the cards. A click elsewhere closes the cards without a pin. The choice of the weapon set is such a click.
- `load` reads the sheet. When it reads another character, it first calls `hold` of `useSheetCards`. After the answer, it calls `reread` of `useSheetCards`, which keeps the cards of the items still there.
- A card that grows stays inside the visible part of the sheet:
  - `useFloatingCards` raises a card that was never moved. It never raises it above `.subtabs`;
  - `useDraggableCard` brings back a card that was moved.

### Docked card of the Items tab

On the Items tab, `SheetItems` docks the card of the chosen item at the right of the list. It is one [`ItemCardColumn`](#itemcardcolumn), without `floating`. `.card-beside` of `style.css` places it (see [frontend.md, Card beside a list](frontend.md#card-beside-a-list-card-beside)).

| Prop or event | Value on the sheet |
|---|---|
| `item`, `item-id` | the `item` and the `id` of the chosen record |
| `place` | the record itself: the band shows the item, the owner, the place and the size. For an archived owner, it also shows the folder. |
| `portrait` | false: the portrait is already at the top of the sheet |
| `wearer` | `wearerOf(selected)` (see [Requirements not met](#requirements-not-met)) |
| `read-only` | `readOnly`: true on the sheet of a backup |
| `@close` | the ✕ of the band |

The ✕ closes the card:

1. the row of the item takes the focus, or the list when it does not show the item;
2. `SheetItems` emits `close`, and `CharacterDetail` runs `closeDocked` (see [Shared state of the tabs](#shared-state-of-the-tabs)).

Escape does the same, then closes the other cards. `SheetItems` gives its docked card to the sheet with `useSheetPart`.

Without a chosen item there is no card. The list takes the whole width.

The card is made of these components. The parts are numbered like the [blocks of the item card](frontend.md#item-card-itemcardcolumn). Part 4 shows one [tab](frontend.md#tabs-of-the-item-card) at a time:

| Part | Component | What it shows |
|---|---|---|
| 1 | `ItemCardColumn` itself | the band at the top of the block, without a portrait (`portrait` false): the item, the owner, the place, the folder of an archived owner |
| 1 | `ItemSize` | the size of the item in the inventory, in this band |
| 1 | `ItemTooltip` | the description of the item |
| 2 | `ItemFavouriteLists` | the favourite lists that hold the item, each one a link to the Favourites sub-tab |
| 3 | `CardTabs` | the tab bar: "Copies", "Rolls" and "Set". No bar for a single tab |
| 4, tab "Copies" | `UniquePanel` | every copy of the unique item, and where they are (characters and stashes, active and archived) |
| 4, tab "Copies" | `RunewordPanel` | every copy of the runeword whose base is of the same family (weapon, body armour, helm, shield), and where they are |
| 4, tab "Copies" | `CopiesPanel` | every copy of the piece of a set, and where they are. Shown for two copies or more |
| 4, tab "Rolls" | `RollsPanel` | the rolls of a unique, a set item or a runeword, see [Rolls of an item](frontend.md#rolls-of-an-item-rollslist) |
| 4, tab "Set" | `SetPanel` | the items of the set of the item, and who owns them (characters and stashes, active and archived) |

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

Only the cards of the character sheet have a wearer, floating or docked. The function `wearerOf(item)` of `CharacterDetail` gives the wearer of the item of a card. `ItemCardColumn` hands it to `ItemTooltip`:

| Item | Wearer |
|---|---|
| an item of the character | `{ level: character.level, strength / dexterity: stats.equipped[weaponSet], classId: character.classId }` |
| an item of the mercenary (`location: 'mercenary'`) | `{ level, strength / dexterity of mercenaryStats.equipped, classId: null }`; no wearer when `mercenaryStats` is null |
| the cards of the other screens (Items tab of the application, shared stash, Transfer tab, buffer) | none |

- `weaponSet` is the weapon set of the sheet. The sheet passes it to `CharacterLayout` one way (`:weapon-set`). In the Transfer tab, `OwnerPanel` binds its own set to it (`v-model:weapon-set`).
- The data come from `CharacterDetail.stats` / `mercenaryStats` of `GET /api/character`. The types `CharacterDetail`, `StatValues`, `CharacterStats` and `MercenaryStats` are in `api.ts`.

### Shared components of the sheet

Other screens use these components and this module too. [frontend.md, Shared components](frontend.md#shared-components) describes each of them once: its role, its props and its events. This section only tells how the sheet uses them.

#### `ItemCardColumn`

The card of an item. See [frontend.md, Item card](frontend.md#item-card-itemcardcolumn).

- `CharacterDetail` renders it floating, once per open card, on the Overview, Character and Mercenary tabs (see [Floating cards of the sheet](#floating-cards-of-the-sheet)).
- `SheetItems` renders it docked, for the chosen item (see [Docked card of the Items tab](#docked-card-of-the-items-tab)).
- In both, its band shows the item, the owner, the place and the size. For an archived owner, it also shows the folder. Only the floating one shows the portrait of the owner.
- On the stash sheet, `StashDetail` renders it floating on the Overview. `SheetItems` renders it docked, as on the character sheet. There, both cards show the drawing of a chest in place of the portrait.

#### `CopyList` and `CopiesPanel`

`CopyList` lists the copies of an item. `CopiesPanel` is the block of the copies of a unique, of a runeword, or of a piece of a set with two copies or more. See [frontend.md, List of copies](frontend.md#list-of-copies-copylist) and [frontend.md, Copies of a unique or a runeword](frontend.md#copies-of-a-unique-or-a-runeword).

- They show in the tab "Copies" of the card of the selected item.
- On the sheet of a backup, `readOnly` reaches `CopyList`. The owners are then plain text (see [Layouts and panels](#layouts-and-panels)).

#### `GoldLine`

The gold of a character or of a shared stash, on one line. See [frontend.md, Gold line](frontend.md#gold-line-goldline).

| Used by | `place` |
|---|---|
| the header of `CharacterDetail` | `character`, then `personalStash` (see [Header of the sheet](#header-of-the-sheet)) |
| the header of `StashDetail` | `stash` |

#### `ViewSelector` and `weaponSets.ts`

`ViewSelector` is the choice among a few views. `weaponSets.ts` holds these functions:

- `weaponSetOptions()` gives the two options of the weapon set, I and II;
- `levelInSet(level, set)` writes a level with its set: "lvl 6 (weapon set II)";
- `withSet(text, set)` writes a text with its set: "Right hand (weapon set II)".

See [frontend.md, View selector](frontend.md#view-selector-viewselector) and [frontend.md, Weapon set options](frontend.md#weapon-set-options-weaponsetsts).

Where the sheet uses `ViewSelector`:

| Component | Choice | Props | Model |
|---|---|---|---|
| `CharacterDetail`, in the bar under the tabs | the weapon set | `label` `layout.weaponSets`, `show-label`, `options` `weaponSetOptions()` | `weaponSet` |
| `QuestsPanel` | quests or waypoints | see [Two views](#two-views) | its `view` |

`CharacterLayout` also has one in the title of the equipment. The sheet hides it (`hide-weapon-sets`). It serves the Transfer tab.

#### `LegendRow` and `LayoutLegend`

`LegendRow` is a row of samples with their words. See [frontend.md, Legend row](frontend.md#legend-row-legendrow). The sheet has two of them: one on the Overview, one on the Character tab. Both end with a [help sentence](#help-sentences).

**`LayoutLegend`**, on the Overview, explains the marks of a tile. It mounts a `LegendRow` with these samples:

| Sample | Key | Text (en / fr) | With `readOnly` |
|---|---|---|---|
| the red background | `layout.legend.unusable` | "Requirements not met" / « Conditions non remplies » | shown |
| ★ | `layout.legend.favourite` | "Favourite" / « Favori » | not shown |
| the drawing of the buffer (`BUFFER_ICON` of `moveBuffer.ts`) | `buffer.in` | "In the buffer" / « Dans le tampon » | not shown |
| ⧉ | `layout.legend.duplicate` | "Duplicate" / « Doublon » | shown |

A second prop, `noWearer`, leaves out "Requirements not met". The sheet of a shared stash gives this prop, because no one wears its items.

**The legend of the Character tab** is a `LegendRow` of `SheetCharacter`. It explains the colours of the values:

| Sample | Key | Text (en / fr) |
|---|---|---|
| blue | `stats.legend.raised` | "Raised by items or skills" / « Augmenté par les objets ou les compétences » |
| red | `stats.legend.lowered` | "Lowered by items or skills" / « Diminué par les objets ou les compétences » |
| gold | `stats.legend.capped` | "At its maximum" / « À son maximum » |

#### `PickMark`

The tick on the tile of an item picked for a move. See [frontend.md, Pick mark](frontend.md#pick-mark-pickmark).

- `ItemGrid` and `EquipmentDoll` render it on the tile of a picked item, in its bottom left corner.
- They never render it with `readOnly`.
- The gold frame of the tile is not in the component. See [frontend.md, Marks of the item shown and of the picked items](frontend.md#marks-of-the-item-shown-and-of-the-picked-items).
