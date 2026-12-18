# Front end (Vue)

[← Index](../../llm.md)

Behaviour of the web application (`frontend/src/`): its components, its global state and its conventions.

| Topic | Where |
|---|---|
| what the user must be able to do, without the component detail | [functional specification](../functional/functional-specification.md) |
| visual design (palette, outlines, buttons, layout, patterns) | [ui-design.md](ui-design.md) |
| front-end tests (Vitest, `src/**/*.test.ts`, coverage gate) | [testing.md](../development/testing.md) |

## Characters tab

(`EF-PERS-01` to `EF-PERS-04`, `EF-PERS-07`, `EF-COF-01`, `EF-ARC-02`)

### Left-hand menu

The left-hand menu lists:

- Active characters, with the Played characters / Mules views;
- Shared stash;
- the archive folders.

It collapses. It scrolls on its own when there are many folders, so the page does not grow. Characters can be dropped onto it by drag and drop.

### Character card (`CharacterCard`)

`CharacterCard` is the card of one character. It was extracted from `CharactersView` on 2026-12-16 (increment F3 of the restore from a backup), so that the Restore sub-tab of the Backups tab shows the characters of a backup with the same cards.

| Prop or event | What it is |
|---|---|
| prop `character` | the character shown (`CharacterInfo`) |
| prop `selectable` | shows the selection checkbox and makes the card a `.hover-check-host` |
| prop `draggable` | the card can be dragged |
| prop `selected` | the card is ticked |
| prop `open` | the card is the one whose sheet is open |
| event `click` | click on the card |
| event `toggle` | click on the checkbox, which does not reach the card |
| event `dragstart` | start of a drag |
| default slot | placed after the Mule badge; receives the `.badge.space` free-space badge of `CharactersView` |

- The parent decides what the events do.
- Without `selectable` nor `draggable`, the card is read-only: no checkbox, `draggable="false"`. This is the variant used for a backup.
- The stash cards stay in `CharactersView`, with a copy of the card styles.

### Content of the cards

A character card carries:

- the class portrait;
- the name in the class colour (`classColor` / `CLASS_COLOR` of `classIcons.ts`: one colour per class id; also used for the title of `CharacterDetail`);
- the HC, Ladder, RotW and **Mule** badges;
- the item count.

A name that is too long is cut with "…".

The Shared stash view differs:

- it stacks its cards in a single column, all as wide as the widest (at least 230 px), with the stash name in full on one line;
- under "N tabs · N items", a stash card carries `.badge` pills, which wrap (`stashBadges`, keys `stash.card.*`, fields of `StashInfo`, numbers through `formatNumber`). Each pill is shown only if its value is non-zero:

  | Pill | Value | Colour class |
  |---|---|---|
  | Runes | quantity, stacks counted by quantity | |
  | Gems | quantity, stacks counted by quantity | |
  | Materials | quantity, stacks counted by quantity | |
  | Uniques | count | `q-unique` |
  | Sets | count | `q-set` |
  | Runewords | count | `q-runeword` |
  | Gold | amount | |

- once a sheet is open, this column takes the width of its content instead of 300 px (`stash-view` class of `.layout`).

### Multiple selection

Checkboxes select several cards (`selection`).

| Action | Effect |
|---|---|
| hover a card | its checkbox shows (the card is a `.hover-check-host`, its `label.check` a `.hover-check`) |
| at least one card ticked | the `.grid-wrap` of the characters gets `.checking`; the `.selection-bar` shows, with the counter and `MoveMenu` |
| click on a card with Ctrl | `toggle` (through `onCardClick`) |
| click on a card with Shift | `toggle`, extending the range |
| plain click on a card | `openCharacter` |

The toolbar always carries two buttons, gathered in `.select-actions` so that line wrapping never separates them:

| Button | Function | Disabled when |
|---|---|---|
| "Select all" | `selectAll()`: ticks the cards of `ordered`, so the filters are respected | everything is already selected, or the list is empty |
| "Unselect all" | `unselectAll()` | the selection is empty |

- They are framed buttons (`small`, not `ghost`), preceded by a decorative SVG icon (ticked box / empty box, `aria-hidden`).
- They have the height of the neighbouring drop-down lists, with the label on a single line (`white-space: nowrap`).
- When a sheet is open, `.select-actions` takes its own line under the filters, left-aligned.

When a sheet is open, the list moves to a 300 px column and the sheet takes the rest of the width.

### Room search on mules

(`EF-MULE-04`)

The "Room for" selector (`SizeSelect`, value `spaceSize`) keeps only the mules that have room for an item size. It is hidden in the Played characters view.

- `SizeSelect` is a home-made drop-down list (`role="listbox"`, keyboard-operable), because a native list cannot draw the shape of each size.
- Its opening, its closing and the click elsewhere that closes it come from `useDropdown(root)` of `dropdown.ts`, shared with `ExportMenu`. The page's `mousedown` is listened to only while the list is open.
- For each mule of the current folder, `CharactersView` reads its sheet (`api.character`) and computes `freeSpace()` (`freeSpace.ts`: the free spots of the grids, for the sizes of `ITEM_SIZES`).
- The counts are kept per character until `store.revision` changes.
- The list keeps only the mules where the size fits, sorted by decreasing number of spots. The chosen sort is disabled.
- Each mule kept gets a `.badge.space` badge. The i18n keys are `chars.space*`.

## Character sheet

(`CharacterDetail`, `EF-PERS-05`, `EF-PERS-06`)

### Header of the sheet

From left to right, then top to bottom:

1. the class portrait at 76 px, at the top left (`CLASS_IMAGE`, `classColor` border; the first two letters of the class name when there is no image);
2. the name in the class colour;
3. the level;
4. the status badges: Mule, Hardcore, dead, Ladder, Archived in …. The `.badges` line is rendered only if one of them is shown;
5. on a separate line below (`.badges.gold`, 6 px under the status badges), two gold pills, numbers through `formatNumber`:
   - "Gold on character" (`detail.goldCharacter`);
   - "Gold in personal stash" (`detail.goldStash`).

Under the header come, in order:

1. the partial-read line;
2. `CarryConflicts`: a warning, one line per "one per inventory" group of the game that the inventory holds several times, with the names of its items; nothing without conflict (see [Carry-limit warnings](#carry-limit-warnings));
3. the files line;
4. the body (`.body`): a grid of two columns, the tabs on the left (`.tabs-column`), the item preview on the right, which stays visible when scrolling.

### Tabs of the sheet

(character sheet in tabs, T1)

The tab bar is a `div.tabs` with `role="tablist"`. Each tab is a button with `role="tab"` and `aria-selected`; the shown one has the class `on`. Its style is the one of the tabs of the application header, copied from `App.vue`.

| Tab (en / fr) | i18n key | Shown when |
|---|---|---|
| Overview / Vue globale | `detail.tab.overview` | always |
| Character / Personnage | `detail.tab.character` | always |
| Mercenary / Mercenaire | `detail.tab.mercenary` | the character has a mercenary block (`showMercenary`: `mercenary`, `mercenaryStats`, `hasMercenary` or mercenary items); hidden otherwise, not disabled |
| Skills / Compétences | `detail.tab.skills` | not a mule (`isMule`); skill trees, S6 |
| Quests and Waypoints / Quêtes et points de passage | `detail.tab.quests` | not a mule (`isMule`); quests and waypoints, Q5, renamed in Q9 |
| Items / Objets | `detail.tab.items` | always |

Under the tab bar come `MoveSelectionBar` (the bar of the move selection, see [Selection of the items to move](#selection-of-the-items-to-move)), then one panel (`div.tab-panel`, `role="tabpanel"`).

Which tab is shown:

- the chosen tab (`tab`) is not remembered: it is Overview when the sheet opens and whenever the character id changes. A reload of the same character keeps it;
- the shown tab (`shownTab`) is Overview when the chosen tab is no longer offered: Mercenary of a character that has none any more, Skills or Quests of a character that has become a mule.

While the sheet is read, every tab but Items shows "Loading…" (`loading`).

### Panels

#### Overview

(T2)

1. For a mule, the free-space strip (`FreeSpacePanel`) comes first.
2. Then one whole `CharacterLayout`, with no `part` and no `movable`. It receives `hidden`, `hidden-items`, `has-mercenary`, `highlight`, `v-model:weapon-set`, `selected-id` and `@select`.

The layout has three columns, as the owner layout of the Transfer tab:

| Column | Content |
|---|---|
| 1 | the character's doll, with its I / II toggle, and the mercenary's doll right below it |
| 2 | the inventory, with the Horadric Cube right below it |
| 3 | the personal stash |

- The mercenary's doll is shown only when the character has a mercenary or mercenary items.
- The cube is shown only when the character owns one.
- A mule has no doll at all: only the inventory and personal stash columns.
- The columns stand on one row (no empty band between dolls and grids).
- Cells measure from 18 to 34 px, the same size in every column.

#### Character

The character's wearer block (`section.wearer.character`), rendered once `stats` is read. See [Wearer blocks](#wearer-blocks).

#### Mercenary

The mercenary's wearer block (`section.wearer.mercenary`).

### Skills

(skill trees, S6, 2026-12-15)

#### Components of the tab

| Component | Props and events | What it does |
|---|---|---|
| `SkillTreesPanel` | `skills`: `CharacterDetail.skills`, read with the sheet; `v-model:weapon-set`: the `weaponSet` of the sheet, shared with the other tabs; `selectedId`; event `select` | draws the weapon-set toggle, the three trees and the frame of the skills from items |
| `SkillsSummary` | `skills`, `weaponSet`, `classId` (`character.classId`); event `pick` | right column when no skill is chosen |
| `SkillDetails` | `skill`: the `SkillCell` or `ItemSkillLine`; `tree`: its `SkillTree`, `null` for a skill from items; `weaponSet`: the set shown; events `back`, `pick` | right column for the chosen skill |
| `StatSources` | the source lines (`sources[weaponSet]` here) and the `total`; `pickable`; `itemTexts` | the composition of a level, in a tooltip or laid in the column |

#### Weapon-set toggle

- Above the trees stands the I / II toggle of the weapon set (`.swap`). Its buttons and titles are those of the equipment doll (`layout.weaponSet`).
- It is right-aligned with the trees: the toggle and the trees share a `.trees-block` as wide as the trees.
- The width of `.trees-block` is capped by `@container skill-trees` queries to the trees of the first row (S6e, see `ui-design.md`).
- The list of skills from items stays outside `.trees-block`.

#### Trees

- The three trees (`skills.trees`) stand side by side and wrap (`flex-wrap`).
- Each tree is a framed `.panel` titled with the tree name.
- Its grid is fixed: 3 columns of 64 px × 6 rows of 84 px.
  - The row height is the `ROW` constant, passed to the CSS as the `--row` variable of `.grid`, so that the arrows and the grid share one row height.
  - 72 px was too tight and 96 px too stretched.
- Each skill is placed by `grid-area: row / column`.
- Its icon measures 40 px (`skillIcon(icon)`, the skill name as `alt` and `title`).
- Without an image, the name is written in the same frame (`.no-image`).
- The icon is dimmed (`.unlearned`) when the level is 0 for the weapon set shown.

#### Arrows

- An SVG of the size of the grid draws the arrows, under the skill cells.
- One arrow (`line.arrow`, arrowhead `marker`) goes from the centre of the icon of each prerequisite (`requires`) to the point where the centre-to-centre segment enters the skill's icon (S6b).
- An arrow whose target skill has no point invested gets `.inactive` (grey, `--faint`) and the tree's second marker, `skill-arrow-<k>-inactive`, with a grey head (S8). "No point invested" means `base` 0, even with a level from items, whatever the weapon set shown.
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
- its cell has the class `item-aura` and, under its name, the mention `span.aura` `skills.aura` ("Aura" / « Aura », interface language).

The same skill id may come twice (the skill from items, then the aura). Each cell has its own key, tooltip and selection.

#### Selection of a skill

(S6c)

`SkillTreesPanel` has the prop `selectedId` and the event `select`.

- The icon of each tree skill (learned or not), and the icon of each skill from items, are wrapped in a real `button.pick` (`type="button"`, `aria-pressed`). Enter and Space work natively.
- A click emits `select` with the selection key of the skill, or `null` on the skill already chosen.
- The chosen cell (`.skill`) or line (`.item-skill`) has the class `selected`.

The selection key is `skillKey(skill)` of `skillKeys.ts`:

| Skill | Key |
|---|---|
| tree skill | `tree-<id>` |
| skill from items | `item-<id>` |
| item aura | `aura-<id>` |

So a skill and the aura of the same id, or a tree skill and an item aura of its class, are chosen apart. The `v-for` keys and the hovered tooltip of the frame use this key too.

`CharacterDetail` keeps the key (`selectedSkill`):

- it is reset by the same watcher on `shownTab` as `selectedQuest`: leaving the tab or changing character forgets it;
- `chosenSkill` looks it up by `skillKey` in the skills of the sheet just read (the trees first, then `itemSkills`), so a reload follows it;
- a key no longer present gives the column back to the summary;
- a chosen skill from items hidden by a switch of weapon set stays detailed (it is still in `itemSkills`), and is shown chosen again in the frame when its set comes back.

#### Right column on the Skills tab

(S6c, S6g)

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
- the source of a bonus with an `itemId` (an item, or the own set bonus of an item) is a `button.link` that emits `pick` with that id (S6i);
- a whole-set bonus (`itemId` null) stays plain text.

#### `SkillDetails`

From top to bottom:

1. the framed button `skills.detail.close`, which emits `back`;
2. the icon at 64 px (`skillIcon`, or the name written in the frame, `.no-image`), next to the name (`h4`) and its origin (`.origin`):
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

   The value of the type row is `skills.element.<element>`: "Fire" / « Feu », "Cold" / « Froid », "Lightning" / « Foudre », "Poison" / « Poison », "Magic" / « Magique ». It is a `td.damage.<element>`, a global class of `style.css` with the `--dmg-*` colour.

   An aura, like any skill from items, has no "Points invested" row;
4. when the level of the shown set is not 0, `.composition`:
   - the title `skills.detail.composition`;
   - `StatSources` (`sources[weaponSet]`, the level as total), the component of the tooltip, laid in the column (`position: static`, no shadow, `pointer-events: auto`);
   - with its prop `pickable`, the name of an item line is a `button.link`, and `SkillDetails` re-emits its `pick`.

#### Clickable items

(S6i)

- `SourceLine.itemId` and `SkillBonus.itemId` carry the `ItemRecord.id` of the item for the sources `item` and `ownSetBonus`. They are null for `setBonus` and `base`.
- `CharacterDetail` handles the `pick` of `SkillsSummary` and `SkillDetails` with `showItem(itemId)`. This is the path shared with the `focus` prop (an item asked by another screen):
  1. the Items tab opens;
  2. the filter is cleared;
  3. the item's group opens;
  4. the item is selected and scrolled into view.
- An id absent from the list does nothing.
- The tooltips of the trees and of the list of skills from items leave `pickable` off: their compositions stay plain text.

#### Language

(S6c)

The site texts follow the interface language (`t`); the game texts follow the item language (`tItem`).

| Text | Language |
|---|---|
| the title `skills.fromItems` | item |
| the game texts of `SkillsSummary` (S6g): `skills.bonus.*`, `skills.class.*`, the source labels | item |
| the invitation of `SkillsSummary` and its titles and labels `skills.summary.*` (points, total, bonuses, noBonus) | interface |
| the element value of `SkillDetails` (`skills.element.*`) | item |
| the compositions, of the tooltips and of the detail | item: `StatSources` with its prop `itemTexts`, which renders all its labels with `tItem` instead of `t` |
| the tab name, the I / II weapon-set toggle, the mention `skills.aura` of an item aura, "Close" (`skills.detail.close`), the invitation `skills.detail.pick` at the top of the summary | interface: they belong to the site |
| every label of `SkillDetails`: `skills.detail.fromItems`, `skills.detail.aura`, `element`, `requiredLevel`, `requires`, `base`, `level` and the heading `composition` | interface |
| the skill, tree and prerequisite names, the element value and the composition lines | item |

- The Statistics tab and the mercenary card leave `itemTexts` off.
- The skill and tree names come from the backend.

### Quests

(quests and waypoints, Q5, 2026-12-15)

`QuestsPanel` has the prop `quests`: `CharacterDetail.quests`, read with the sheet.

#### Two tables

- `table.quests` and `table.waypoints` stand side by side when the panel is wide enough, stacked otherwise (`flex-wrap`).
- Each is framed like a `.panel`. The frame is written on the `table` in the scoped style (Q10, see `ui-design.md`).
- Both have the style of the statistics tables:
  - `table-layout: fixed`;
  - three difficulty columns of 64 px in both (Q13), headed `stats.normal` / `stats.nightmare` / `stats.hell`;
  - names wrap onto a second line rather than being cut. The quest icon is absolutely positioned in the left padding of `th.name`.

`table.quests` (first header `quests.quest`):

- one `tbody` per act. Its first row `tr.act` is the act title (`quests.act`, Roman numeral: "Act I" / "Acte I");
- then one row per quest:
  1. its icon (`img.quest-icon`, `alt` = the name), 36 px since Q10 (24 px before);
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
- The reward mark has `title` and `aria-label` `quests.reward.pending` / `imbue` / `socket` / `scroll` / `personalize`. The last one is Anya's personalization (Q7).

`table.waypoints` (first header `quests.waypoints`) is grouped by act the same way. An active waypoint has a cell ✔ (`title` / `aria-label` `quests.waypoint.active` / `inactive`).

Empty `quests` (sections not read) gives the muted line `quests.none` "Quests unreadable for this character".

#### Selection of a quest

(Q11)

`QuestsPanel` has the prop `selectedId` and the event `select`.

- Each quest row (`tr`, not the act titles nor the waypoints) has `tabindex="0"` and `aria-selected`. The chosen quest has the class `selected`.
- A click, Enter or Space (default scrolling prevented) emits `select` with its id, or `null` on the quest already chosen (back to the summary).
- `CharacterDetail` keeps the id (`selectedQuest`), reset by a watcher on `shownTab`. Leaving the tab forgets it, and so does a change of character (the sheet goes back to the Overview).

#### Right column on the Quests tab

(Q11)

`QuestDetails` (props `quests`, `selectedId`; event `back`) replaces the item card (`ItemTooltip`…, or the invitation `detail.pick`).

| Case | Right column |
|---|---|
| no quests read | the same muted `quests.none`; no legend |
| no quest chosen, or an id absent from `quests` | the summary, then the legend |
| a quest chosen | its detail, then the legend |

The `.column` wraps the summary or detail and the legend: flex column, gap 10.

**Summary**:

1. a `.rewards` panel (`quests.summary.rewards`):
   - one `.difficulty` block per difficulty that has some rewards (`h5` `stats.*`);
   - one line per quest whose `reward` is set: ★, its name, and under it the reward label `quests.reward.*`;
   - otherwise the muted `quests.summary.noReward`;
2. an `.unfinished` panel (`quests.summary.unfinished`):
   - per difficulty, the quests whose state is not `done`, with their mark and name. The mark is a `span.state` (`role="img"`, `title` / `aria-label` `quests.state.*`): ◐ started, ○ not started;
   - otherwise `quests.summary.allDone`;
   - a difficulty where **no quest is started nor done** (never played, typically Hell) holds a single muted line `quests.summary.untouched` "{count} quests not started" instead of 27 lines.

**Detail** (`.quest-detail`):

1. the framed small button `quests.summary.back` "← Summary", which emits `back`;
2. the icon at 64 px;
3. the name;
4. the act (`quests.act`);
5. what the quest gives and who gives it (`quests.rewardOf.<id>`, one key per quest `a1q1` … `a5q6`, see `business-rules.md`);
6. one table row per difficulty: `stats.*`, and the state in words followed by the reward to collect (`Completed · Charsi’s imbue available`).

**Legend** (`.legend` panel, Q12), below the summary or the detail, in both modes:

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
   - "Restore to the game", for an archived character;
   - `MoveMenu`;
   - the filter `input.filter`;
2. the list (`.list`).

The up / down arrows are listened to on this panel only (`@keydown="onKey"`).

### Selection and width of the columns

#### Shared state of the tabs

- The selected item (`selected`) is shared by every tab. Selecting an item in a doll, the grids or the list shows its preview in the right column, and the selection survives a tab change.
- An item asked for by another screen (`focus`) switches to the Items tab.
- The weapon set (`weaponSet`) is shared by the two dolls of the character (Overview and Character).

#### Scrolling

| Element | Behaviour |
|---|---|
| the list (`.list.scroll`) | scrolls inside itself; takes the rest of the height of the Items tab, 200 px at least (`flex: 1 0 var(--list-min-height)`, `contain: size`) |
| the whole sheet (`section.detail.scroll`) | scrolls when a tab does not fit in the window (S18) |
| the preview column (`.preview-column`, `contain: size`) | spans the whole height of the body (M5) |
| the preview (`.preview`) | sticks to the top of the visible part (`position: sticky`, `max-height: min(100%, 100cqh)`); scrolls inside itself when the item is longer |

#### Widths

- The left column takes all the width the preview leaves (`minmax(0, 1fr)`, M5).
- The Layout grids keep cells from 18 to 34 px like every part (`MIN_CELL_PX` / `MAX_CELL_PX` of `CharacterLayout`).
  - 64 px was tried in M5 and dropped in M13: too big, the list was pushed down.
  - Their columns grow by themselves to their maximum width, the left column having a width of its own.
- The dolls of the wearer blocks keep their 34 px ideal width through the `.wearer-doll :deep(.column)` rule of `CharacterDetail`.

On a narrower screen, the layout shrinks:

1. the cells shrink down to 18 px;
2. then the panels wrap.

The preview has a fixed width of 360 px (300 px below 1200 px of width). The preview of the Items tab has the same width; it is a framed block that only takes the height of its content.

### Backup mode

(restore from a backup F4, 2026-12-16)

A read-only sheet of a character of a dated backup, shown by the Restore sub-tab of the Backups tab.

#### Reading

- The optional prop `backupDay` is a dated folder of the copies (`AAAAMMJJ`, year, month, day).
- With it, the sheet is read with `api.backupCharacter(backupDay, character.folder, character.name)` instead of `api.character`.
- Without `backupDay`, the sheet is unchanged.

#### What stays and what goes

The sheet is then read-only, decided once at set-up (`readOnly`).

| Stays | Goes |
|---|---|
| every tab | the "Restore to the game" button and `MoveMenu` (the filter stays) |
| selecting an item: list, dolls, grids (Ctrl+click only selects it) | the selection checkbox, and its empty `.pick` cell |
| the item card, size, and the Skills / mercenary details | `MoveSelectionBar` |
| | `BufferToggle` and `BufferMark` |
| | the favourite buttons (`ItemFavourites`, TASK-26) and `FavouriteMark` |
| | the favourite lists box under the card (`ItemFavouriteLists`, TASK-56) |

#### Layouts and panels

- The sheet passes `readOnly` to its layouts: `CharacterLayout`, which hands it to `ItemGrid` and `EquipmentDoll`, and the mercenary's `EquipmentDoll`.
- So their tiles carry neither `BufferMark` nor `FavouriteMark` (TASK-26 F8b). Until then, the buffer mark of the tiles still showed on a backup sheet.
- `SetPanel` / `UniquePanel` show without navigation. Their prop `readOnly` (passed `true`) renders the owners, who are those of the current saves, as plain text: `OwnerLink` with `plain` shows the name and the detail, with no `.owner-link`, no `role`, `tabindex`, `title`, click nor Enter.
- The set members and the copies are still listed.
- The layouts of the sheet are never `movable`, in either mode.

#### Selection and buffer untouched

The move selection (`selection.ts`) and the buffer (`moveBuffer.ts`) are never touched:

- no `prunePicks` after the read, since an item of the backup can have the id of an item of the live character;
- no `isPicked` (`.row.picked`, `.list.checking`);
- no `followBuffer`: the buffer is not read;
- no `followFavourites`: the favourite lists are not read.

### Free-space strip

(`EF-MULE-02`, `EF-MULE-03`, `RG-MULE-01`)

The free-space strip of a mule is `FreeSpacePanel`, computed by `freeSpace.ts`.

- Each item size is drawn cell by cell.
- When a size is hovered (or focused), its spots (`fits[].spots`) are sent by the `highlight` event to `CharacterLayout`.
- `CharacterLayout` draws them in `ItemGrid` (`highlight` prop), in dark green, dotted, distinct from the green of sets.

### Layouts

The layouts are drawn by `CharacterLayout`, in the Overview, Character and Mercenary tabs. Each item is drawn at its real size and position.

#### Panels of a layout

| Panel | Size | Shown when |
|---|---|---|
| equipment doll (`EquipmentDoll`) | 8×7 grid, with an I / II toggle for the weapon sets | not a mule |
| mercenary doll (`EquipmentDoll`) | 6×5: weapon, head, torso, left hand; full doll if an item is elsewhere | the character has a mercenary (`hasMercenary`) or mercenary items, except for a mule |
| inventory | 10×4 | always |
| Horadric Cube | 3×4, right below the inventory | see below |
| personal stash | 10×10 | always |

- Panels have 18 to 34 px per cell, and wrap if the column is narrow.
- In `EquipmentDoll`, each item keeps its inventory size `invWidth × invHeight`, capped to that of the slot and centred (`tileSize`).
- `CharacterLayout` takes the required `name` of the character. The cube panel is shown only if an item of code `box` (the Horadric Cube) is among the items (inventory or personal stash) and the name is not a mule's (`isMule`), as in every view.

#### Grid sizes repeated in the front end

The grid sizes are defined once in the backend (`d2r-core` `placement::Grid`) but are not served. The front end repeats them in five places, to change together:

| File | Where |
|---|---|
| `CharacterLayout.vue` | `grid('inventory', …, 10, 4)`, `grid('cube', …, 3, 4)` and `grid('stash', …, 10, 10)` |
| `StashDetail.vue` | `STASH_COLS` / `STASH_ROWS` |
| `OwnerPanel.vue` | `STASH_COLS` / `STASH_ROWS` |
| `ItemMoveDialog.vue` | `GRID_SIZES` |
| `freeSpace.ts` | `GRIDS` |

#### Hidden items

(features "potion images" and "hidden consumables", `RG-OBJ-01`, `RG-DEP-18`)

`CharacterLayout` takes `hiddenItems` (`CharacterDetail.hiddenItems`). They are the miscellaneous items hidden by the `showMiscItems` setting: potions, tomes, scrolls, keys, quivers, throwing potions, ears and real quest items. `CharacterDetail`, `OwnerPanel` and `ItemMoveDialog` read them.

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

- a hidden cell that is the cell of a served hidden item is not hatched (`hiddenItems.ts` `unservedCells`: compares location, x and y);
- the other hidden cells stay hatched (title `layout.hidden`, "Miscellaneous item (not listed)" / "Objet divers (non listé)") and count as taken.

#### Counts in the panel titles

- Each panel title shows the number of items it holds, "(N)" (`span.faint`): equipment, mercenary, inventory, cube and personal stash.
- The equipment counts every equipped item, both weapon sets included, whichever set is shown.
- Hidden items are never counted.

#### Centred pages

(TASK-26 F11)

`style.css` defines `--page-width` (1180 px) and the class `.centred-page`.

- `.centred-page` centres the content of an element on `--page-width` by widening its left and right padding: `max(22px, calc((100% - max) / 2 + 22px))`.
- The element keeps its full width, so a scroll container keeps its scroll bar at the edge of the window.
- A sub-tab bar with the same class lines up with the content below it.
- It is used by the Transfer tab. The Backups and Scans pages keep their own `max-width: 1180px` frame.

#### Frames and columns

- Every panel is framed by the global `.panel` rule of `style.css`: `--panel` background, `--border` border, radius `--radius`, padding 10 × 12.
- The frame width `--panel-frame`, 26 px, is added to the widths computed from the cells, so that the cells keep their size.
- The panels are laid out in columns (`.column`). The width of a column comes from the cell columns of its first panel, plus the frame. A panel under the first one takes its share of it, so its cells keep the same size.
- The columns are [equipment + mercenary] [inventory + cube] [personal stash], on the Overview of the sheet as with `movable` (Transfer tab; T2, 2026-12-14).
- For a mule, the full layout has no doll on the sheet. With `movable`, it shows only the mercenary's doll, when it has one.
- The `:deep(.column)` rule of `CharacterDetail` gives each column its ideal width.

#### Parts

(mercenary information, M2)

The optional prop `part: 'equipment' | 'mercenary'` renders one part only.

| `part` | Renders | Used by |
|---|---|---|
| `equipment` | the character's doll; none for a mule | Character tab |
| `mercenary` | the mercenary's doll, titled "Equipment (N)" (`layout.equipment`), inside the Mercenary block; nothing without a mercenary | Mercenary tab |
| none | everything | Overview of the sheet, Transfer tab, `OwnerPanel`, `ItemMoveDialog` |

- The sheet mounts one instance at a time and relays its `select` event.
- The former `part="grids"`, unused since T2, was removed.

#### Unusable items

(feature "unusable items")

`CharacterLayout` takes two lists:

| Prop | Source | Goes to |
|---|---|---|
| `unusable` | `CharacterStats.unusableItems`, one list of item ids per weapon set | the list of the weapon set shown goes, as the `unusable` prop, to the character's doll and to the grids (only inventory charms can be in it) |
| `mercenaryUnusable` | `MercenaryStats.unusableItems` | the mercenary's doll |

- `ItemGrid` and `EquipmentDoll` give these tiles the class `unusable`: red background `--unusable-bg`, see `ui-design.md`.
- Only `CharacterDetail` passes them (its three tabs). The Transfer tab, `OwnerPanel` and `ItemMoveDialog` never do.

### List of items by location

The Items tab lists the items by location, in collapsible groups.

- The belt is collapsed by default, and so is the equipment for a mule.
- The state of the groups is kept in `localStorage`, key `d2r.collapsedGroups`, or `d2r.collapsedGroups.mule` for a mule.

Keyboard:

- the up / down arrows (`onKey`, on the panel of the Items tab, including from the filter) walk through the items of the expanded groups in the displayed order (`navigable`);
- the walk is bounded to the first and the last item;
- ↓ with no selection takes the first item;
- the `.item.sel` row of the `listEl` list is brought into view by `scrollIntoView({ block: 'nearest' })` after `nextTick`;
- the preview and the layout follow the selection;
- arrows pressed in the "Move to…" list (`<select>` of `MoveMenu`) are left to it.

### Wearer blocks

(mercenary information, M2)

Each wearer has its own tab since T1 (character sheet in tabs, 2026-12-14). These elements were removed then:

- the collapsible block "Equipment and statistics" and its key `wearers.title`;
- its fold toggle (key `stats` of the folded groups);
- its `section.wearers-block` container;
- the `.wearer-title` titles.

#### Character tab

From top to bottom:

1. the character's level and experience (X2, character sheet in tabs, 2026-12-14), only when `CharacterDetail.experience` is not null:
   - `div.character-xp`, with the flex column, 2 px gap, 13 px font and 460 px maximum width of the mercenary card, 10 px under it;
   - `ExperienceBar` with the level `character.level` and the three numbers of `experience`;
2. `.wearer.character`, in two rows (T3):
   - first row, `.wearer-body`: the character's doll and its I / II toggle on the left, then its main statistics next to it (one `.stats-column.stats-main`, title "Statistics", `StatsPanel only="main"`);
   - second row, across the whole width of the tab and 12 px under the first: `div.stats-columns.stats-row`, with Resistances and Others side by side. They come from `STAT_ROW`, each a `.stats-column` with its title and `StatsPanel`, plus the class of its part, `stats-resistances` / `stats-others`.

For a mule: no doll, and the same two rows.

#### Stat panels

(T5)

- Every stat column of the Character and Mercenary tabs is a framed panel like the equipment panel next to it (`.stats-column.panel`, global `.panel` frame of `style.css`).
- Its title is inside it, as its first child: `h4.panel-title`. The global `.panel-title` rule of `style.css` is the equipment panel title: 11.5 px, upper case, `--muted`; margin and weight reset for an `h4`.
- The panels are aligned at the top with the equipment panel.
- The widths below include the frame (`box-sizing: border-box`).

#### Widths of the stat columns

(T4)

The columns of the Character tab have a fixed width, left-aligned and never stretched, so that the "Base" / "With items" values stay close to their labels on a wide window. `.character .stats-columns` is a wrapping flex, `flex: 0 1 <width>`:

| Column | Width |
|---|---|
| `stats-main` | 340 px |
| `stats-resistances` | 440 px |
| `stats-others` | 340 px |

- The container of the main statistics next to the doll is based on 340 px.
- The columns wrap one under the other when the tab is narrower, without horizontal scroll.
- A column shrinks below its width only when the tab itself is narrower.
- Since the mercenary statistics layout (2026-12-16), the Mercenary tab has the same rows and widths: the rules are shared by both tabs.
- Inside each block, the doll and the statistics are a wrapping flex: `.stats-columns` is a wrapping flex in both tabs, and `.wearer-body > .stats-columns` is `flex: 0 1 340px`.

#### Mercenary tab

Shown when the character has a mercenary (`mercenary`, `mercenaryStats`, `hasMercenary` or mercenary items). It holds `.wearer.mercenary`, from top to bottom:

1. `MercenaryCard`, when `mercenary` is not null;
2. `div.merc-body`, with the rows of the Character tab:
   - the `.wearer-body`, with its doll and `.stats-column.panel.stats-main` (`stats.main`, `StatsPanel only="main"`). This panel is the only one given `defense` and `damage`, for the combat table;
   - then `div.stats-columns.stats-row` with Resistances and Others (`STAT_ROW`, `StatsPanel :only`), from `mercenaryStats.base`, `.equipped` and `.equippedSources`: a single weapon set;
   - then `MercenaryAuras`.

No doll for a mule.

#### `MercenaryCard`

Prop `mercenary: MercenaryInfo`. From top to bottom:

1. the name (gold title, 17 px);
2. the `badge dead` pill when the mercenary is dead;
3. "{kind} · Act {act} · {difficulty}" (`.merc-kind`, `mercenary.kindLine`, M12). The hire difficulty is worded through `stats.normal` / `stats.nightmare` / `stats.hell`;
4. the variant line (`.merc-hire`), not rendered when there is neither variant nor skill level:
   - the icon of the variant skill (`img.skill-icon`, 32 px, `skillIcon(variantSkill)` of `skillIcons.ts`, the variant name as `title` and `alt`; M8);
   - without an image, the variant name as text ("Jab lvl 20"); the variant is omitted when empty;
   - then the level of the variant skill with its items (`span.skill-level.detailed`, `chars.level` "lvl 20", `--text`). It is `raised`, in `--blue`, when above `variantSkillLevel`, and hidden at 0;
   - hovering the level opens `StatSources` over `variantSkillLevelSources` (M10), with the `mouseenter` / `mouseleave` of `StatsPanel`. It opens to the right: `.skill-level :deep(.sources) { right: auto; left: 0 }`;
5. "Level {n}" (`experience.level`), then its `ExperienceBar`.

#### `ExperienceBar`

| Prop | What it is |
|---|---|
| `level` | the level |
| `experience` | the experience points |
| `levelExperience` | the experience at the start of the level |
| `nextLevelExperience: number \| null` | the experience of the next level; null at the maximum level |

- It is shared by `MercenaryCard` and the Character tab since X2.
- It is a fragment: its elements are the direct children of its parent.
- Its keys `experience.*` serve both (renamed from `mercenary.*`, 2026-12-14).

It renders:

1. "Level {n}" (`.xp-level`, `experience.level`);
2. a `role="progressbar"` bar (`.xp-bar` / `.xp-fill`, `experience.bar`) from `levelExperience` to `nextLevelExperience`, percent rounded down;
3. "Experience: {xp} ({percent}%)" (`.xp-text`, `experience.text`, `formatNumber`).

At the maximum level (`nextLevelExperience` null): a full bar and "Experience: {xp} (max level)" (`experience.max`).

#### `MercenaryAuras`

(mercenary auras, 2026-12-16)

| Prop or event | What it is |
|---|---|
| prop `auras: MercenaryAura[]` | the auras of the mercenary |
| prop `selectedId?: string \| null` | the `skill` of the chosen aura, highlighted `.selected` (increment 5) |
| event `pick: [itemId]` | a source of an aura was clicked |
| event `select: [skill: string \| null]` | an aura was chosen; `null` on the chosen aura again (increment 5) |

Placement:

- rendered by the Mercenary tab inside `.wearer.mercenary`, right after `.wearer-body`, both wrapped in `div.merc-body` (`.merc-auras-row`, 12 px above);
- only when `mercenary` is not null;
- nothing is rendered when `auras` is empty.

Content: a framed `div.panel.merc-auras`, titled `h4.panel-title` (`mercenary.auras`, "Auras" in both languages), then one `.aura` per aura, in the order of the API:

1. `.aura-head`:
   - the icon `skillIcon(aura.skill)`, the aura name as `alt`, or the name alone without an image;
   - the name, in the item language as served;
   - the level `chars.level`, in `--blue`;
2. `.aura-sources`, indented 38 px under the name: one `button.link` per source, comma-separated. A click emits `pick` with its `itemId`.

`CharacterDetail` answers `pick` with `selectItem(itemId)`: the item is selected on the mercenary doll and its card is shown in the right column. The tab is unchanged.

Selection of an aura (increment 5):

- the icon (or the name without an image) is a `button.pick` with `aria-pressed`;
- `CharacterDetail` keeps `selectedAura`. It is cleared by the watch of `shownTab`, so on leaving the tab or changing character;
- `chooseAura` clears the selected item; `selectMercenaryItem` / `selectItem` clear the aura;
- `chosenAura` reads it back from the reloaded sheet. When it is gone, the usual column comes back;
- on the Mercenary tab, `.preview` shows `SkillDetails` instead of the item card.

Width of the panel: it is the row's, never past the right edge of the statistics panel. `.merc-body` has an explicit width per tier of the tab. `fit-content` was not used: it counted Resistances (`flex: 0 1 440px`) at their content width, so Others wrapped under Resistances and the Auras panel passed the Statistics panel.

| Width of the container | Rows | Width of `.merc-body` | The Auras panel ends at |
|---|---|---|---|
| 796 px or more (default) | the second row (440 + 16 + 340) has Resistances and Others side by side | `min(100%, 796px)` | the right edge of Others |
| under 796 px | the second row wraps | `min(100%, 586px)`: the first row (doll of 6 columns, 230 px, + 16 + 340) | |
| under 796 px, mule without doll (`.merc-body:not(:has(.wearer-doll))`) | | `min(100%, 440px)`: the Resistances | the right edge of Resistances |
| under 586 px | the first row wraps too: doll, then Statistics under it | `min(100%, 440px)`, with or without doll | the right edge of Resistances, or of the tab when it is narrower |

- `.mercenary` is the `merc-wearer` inline-size container.
- The rule under 586 px is a second `@container merc-wearer (width < 586px)` rule, after the first, so that it wins.
- Under 586 px, the Resistances are the widest panel: wider than the doll, even with 8 columns.
- Known limit: with the full 8-column doll (298 px, when a mercenary item is outside its four slots) and a tab between 654 and 796 px wide, the doll is slightly shrunk to fit the 586 px.

#### `SkillDetails` for an aura

`SkillDetails` accepts a `MercenaryAura` as `skill`, recognised by `'skill' in s`. Then `tree` and `weaponSet` are optional, `null` and `0` by default.

- the icon comes from `skill`;
- the origin is `skills.detail.aura`;
- the Type row shows when `element` is not null;
- one level row (`skills.detail.levelNoSet`, "Level" / « Niveau »);
- the composition (`skills.detail.compositionNoSet`, "Level composition" / « Composition du niveau », `StatSources` `pickable`);
- no weapon-set nor tree rows.

### Statistics

(character statistics, S6a, S6c, S6d; inside the wearer blocks since M2, in the Character and Mercenary tabs since T1, no longer collapsible)

#### Columns

The statistics are rendered once the sheet is read, in sub-columns (`.stats-columns`).

- `.stats-columns` is a fixed-width wrapping flex: in both tabs since 2026-12-16, in the Character tab since T4. It wraps on a narrow window.
- Each sub-column is a framed `.stats-column.panel` with an `h4.panel-title` (T5).
- Each holds a `StatsPanel` with `only` set to its part.

| Column | Key | Data |
|---|---|---|
| Statistics | `stats.main` | `CharacterDetail.stats`: `base`, `equipped[weaponSet]`, unused stat and skill points |
| Resistances | `stats.resistances` | the same; generated from `STAT_ROW` |
| Others | `stats.others` | the same; generated from `STAT_ROW` |
| Mercenary (level N), when `mercenaryStats` is not null | `stats.mercenary` | its `base` and `equipped`, without points; laid out as the character's since 2026-12-16 (a `StatsPanel` per part, see [Wearer blocks](#wearer-blocks)) |

- A `mercenaryStats` key left in `localStorage` by an older version is ignored.
- The weapon set is the one of the I / II toggle of the character's doll, shared by the Overview and Character tabs. `CharacterLayout` exposes it as `v-model:weapon-set` (`defineModel`, 0 by default). The sheet keeps it in `weaponSet`, also used for the wearer of the preview (see [Preview](#preview)).

#### `StatsPanel`

| Prop | What it is |
|---|---|
| `base` | the values without items |
| `equipped` | the values with items |
| `points` (optional) | the unused stat and skill points |
| `only: 'main' \| 'resistances' \| 'others'` (required) | renders that part alone. The stacked mode without `only` was removed on 2026-12-16, once every caller passed it |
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
| `only: 'others'` (the "Others" panel of the Character and Mercenary tabs) | no "Base" column, since its base is always 0 (S17). Its own header has only "With items" (`stats.equipped`) over the values, still coloured `raised` / `lowered` against the base and detailed on hover |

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

(S10)

`StatsPanel` takes an optional `sources: StatBreakdown`. The types `SourceKind`, `SourceLine` and `StatBreakdown` are in `api.ts`.

- `CharacterDetail` passes `stats.equippedSources[weaponSet]` to the three character columns.
- It passes `mercenaryStats.equippedSources` to the mercenary column.

Each "With items" value whose list of lines is not empty has the class `detailed`. These values are a cell of the main and other tables, and `resistances.<element>[difficulty]` for each resistance cell.

Hovering a `detailed` value (`mouseenter` / `mouseleave`, one value at a time, `hovered` key `<stat>` or `<element>.<difficulty>`) renders `StatSources` (`div.sources`, `role="tooltip"`, inside the cell):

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

- `quest` is for resistances only: +10 per scroll of Anya's quest read, right after the base (S15).
- Item and set names are shown as received, already in the item language.

Values:

- through `formatNumber`, with `+` before a positive part;
- the base and the total unsigned;
- for a percent statistic (speeds, find, damage reduced %), each value through `stats.percent`;
- resistances without the sign, as in their table.

Colours of the rows:

- `ownSetBonus` rows carry the global class `q-set` (set green);
- `setBonus` rows carry `q-set-bonus` (`--q-set-bonus`, the game's gold `ÿc4`, in which the game writes the bonuses of a whole set).

With the prop `pickable` (S6i, only the right column of the Skills tab), the label of a line with an `itemId` is a `button.link`, and a click emits `pick` with that id. Without it (statistics, mercenary card, tree tooltips), every label is text.

#### Charm sources

`charmTones.ts` gives the colour of a source by the `itemId` of its line. `charmTone(item)` returns:

| Item | Tone |
|---|---|
| an item of category `char` (small, large or grand charm, any quality) | `charm` |
| the unique 400 (Hellfire Torch) | `torch` |
| the unique 381 (Annihilus) | `annihilus` |
| anything else | null |

The uniques are identified by `*ID` of `uniqueitems.txt`, the `DescribedItem.uniqueId`, never by the name, which depends on the language.

How the tone reaches the compositions:

1. `CharacterDetail` calls `provideSourceTones(items)`: a Vue `provide` of a resolver over the items of the sheet, the mercenary's included;
2. `StatSources` and `SkillsSummary` read it with `useSourceTone()` (`inject`; no class without a provider);
3. so every composition under the sheet (statistics, mercenary, skill tooltips and detail, skills summary) gets it without a prop through its parents;
4. the row (`tr`) of the line gets the global class `tone-charm` / `tone-torch` / `tone-annihilus` (`style.css`: `--charm`, `--q-crafted`, `--q-rare`), colouring its label and its value.

- A damage part (`DamageSourceLine`, no `itemId`), the base and a whole-set bonus get no tone.
- In `SkillsSummary`, the muted source cell takes the colour of the row, as for a set bonus.

### Defense and damage of the mercenary

(mercenary information, M16)

`StatsPanel` takes two optional props, passed by `CharacterDetail` to the mercenary only:

- `defense` (`MercenaryStats.defense`);
- `damage` (`MercenaryStats.damage`).

They draw `table.stats.combat`, between the main table and the resistances:

| Row | Content |
|---|---|
| "Defense" (`stats.defense`) | base and with items, `raised` / `lowered`; hover → `StatSources` with `enhanced="defense"` |
| "Damage" (M17; `stats.damage.total` "Damage" / "Dégâts", M21) | the sum of the minimums and maximums of every `DamageLine`, poison with its total; `colspan="2"`, `detailed`; none without damage |

- The damage range goes through `formatRange` (`i18n.ts`): `stats.damage.range` "{min}–{max}", or a single number when the minimum equals the maximum (M18).
- The Damage row has the classes `damage <kind>` of its largest elemental part (M20):
  - the elements are fire, cold, lightning or poison, compared by `(min + max)`;
  - on a tie, the first of that order;
  - none without an elemental part.
- The `.damage.*` colour rules are global in `style.css`, shared with `StatSources`.

#### Lines of `StatSources`

`StatSources` accepts:

- `SourceLine` or `DamageSourceLine` lines;
- or `damage: DamageLine[]`, one section per type;
- and a `total` that is a number or `{ min, max }`. The second switches it to two value columns ("Min" / "Max" headers, `stats.source.min` / `max`).

Each damage section (M21):

1. `tr.section`, titled `stats.damage.<kind>` (`physical`: "Physical damage" / "Dégâts physiques"), or for poison `stats.damage.poisonLength` "Poison damage ({seconds} s)";
2. its minimum and its maximum, in the Min and Max columns, each in its own `td.damage.<kind>` coloured by `--dmg-*`, through `formatNumber`. Both are shown even when equal;
3. its sources, for the physical section only. The elemental and magic sections show their title alone.

Style of the sections (M22):

- the section titles are semi-bold (600);
- the physical source rows carry `tr.sub`: their label is indented 14 px and in `--muted`. A set bonus keeps its colour, `q-set` or `q-set-bonus`;
- values are in the text colour;
- a tooltip without `damage` has neither.

`enhanced` labels:

- a `percent` line "Enhanced defense" / "Enhanced damage" (`stats.source.enhanced.*`);
- `strength` / `dexterity` lines `stats.source.strength` / `dexterity`.

### Preview

The preview of the selected item is made of:

| Component | What it shows |
|---|---|
| `ItemTooltip` | the card of the item |
| `ItemSize` | the size of the item in the inventory, under its card |
| `SetPanel` | the items of the set of the item, and who owns them (characters and stashes, active and archived) |
| `UniquePanel` | every copy of the unique item, and where they are (characters and stashes, active and archived) |

#### `ItemTooltip`

- The item image is above the name, at 28 px per cell, or a pictogram.
- After defense, durability and quantity come the requirements, in the game's order, each shown only when set and non-zero, in the item language:
  1. class restriction `tip.classOnly`, "(Amazon Only)" / "(Amazone uniquement)", from `DescribedItem.requiredClass.name`;
  2. `tip.dexterityReq`;
  3. `tip.strengthReq`;
  4. `tip.levelReq`.

#### Requirements not met

`ItemTooltip` has the optional prop `wearer: Wearer` (`{ level, strength, dexterity, classId? }`, a type exported by the component).

| Case | Display |
|---|---|
| a requirement the wearer does not meet | the class `unmet`, drawn in the game's red `--red` |
| no `wearer` | nothing is red |
| a wearer without class (`classId` null or absent: the mercenary) | the class requirement is never red |

Only the preview of the character sheet passes a wearer (`CharacterDetail`, computed `wearer` of the selected item):

| Selected item | Wearer |
|---|---|
| an item of the character | `{ level: character.level, strength / dexterity: stats.equipped[weaponSet], classId: character.classId }` |
| an item of the mercenary (`location: 'mercenary'`) | `{ level, strength / dexterity of mercenaryStats.equipped, classId: null }`; no wearer when `mercenaryStats` is null |
| anywhere else (Items tab, shared stash, Transfer tab, buffer) | none |

- `weaponSet` is the weapon set shown by the layout. `CharacterLayout` exposes its I / II toggle as `v-model:weapon-set` (`defineModel`, local when unbound).
- The data come from `CharacterDetail.stats` / `mercenaryStats` of `GET /api/character`. The types `CharacterDetail`, `StatValues`, `CharacterStats` and `MercenaryStats` are in `api.ts`.

## Selection of the items to move

(item move; `selection.ts`, `MoveSelectionBar`)

### Pick checkbox

In the item list of `CharacterDetail` and `StashDetail`, each row (`.row`, also `.hover-check-host`) starts with a checkbox `input.pick` (also `.hover-check`; `aria-label` and `title` `pick.toggle`).

- The checkbox is there only for an item that can be moved (`isPickable`): equipped, mercenary, inventory, personal stash, cube, normal tabs of a shared stash.
- Other rows keep an empty `span.pick`, for the alignment.
- The `.list` gets `.checking` while one of its own items is picked. An item picked on another sheet does not count.
- Ctrl+click on the item button of a pickable row toggles its pick without selecting it.
- A picked item has the class `picked`: a gold border in the list, and a gold inset outline of its tile in `ItemGrid` and `EquipmentDoll`. This is distinct from the blue outline `.sel` (`--selected`) of the selected item.

### The selection (`selection.ts`)

The selection is a `shallowReactive` `Map` of the API id to its `ItemRecord`, in the order of the picks. It is kept across sheets.

| Function | What it does |
|---|---|
| `isPicked` | tells whether an item is picked |
| `togglePick` | picks or unpicks an item |
| `clearPicks` | empties the selection |
| `pickCount` | the number of picked items |
| `pickedItems` | the picked items, in the order of the picks |
| `unpick` | removes one item |
| `prunePicks` | called when a sheet is loaded: empties the selection if a picked item of that owner has disappeared |

### `MoveSelectionBar`

It appears only with at least one picked item:

- on the character sheet, right under the tab bar, whatever the tab (character sheet in tabs, T1);
- on the stash sheet, under the action bar.

It holds, in order:

1. the count (`pick.count` / `pick.countOne`);
2. a framed `small` button "Unselect all" (`chars.unselectAll`), which calls `clearPicks`;
3. a framed `small` button "Move to…" (`move.to`), which opens `ItemMoveDialog` with the picked items;
4. a framed `small` button "Add to a list…" (favourite lists, TASK-26 F6, `EF-FAV-06`; `favourite.addSelection`, `title` `favourite.addSelectionHint`, `aria-haspopup="menu"`, `aria-expanded`).

"Add to a list…" opens `FavouriteListMenu` under it, without `checked`:

- one plain button per list, then "New list…";
- it uses `useDropdown`;
- it closes on Escape (which gives the focus back to the button), on a click elsewhere, on a second click, and after each choice;
- the list chosen, or created, receives the picked items through `addToFavouriteList(list, pickedItems(), create)`;
- the selection stays.

The bar calls `followFavourites()` to get the names of the lists.

## "Move to…" window

(`ItemMoveDialog`, keys `itemMove.*`)

The labels 9aa, 9ag… are the increments of the item move feature.

### Window

- A `div role="dialog"` over a backdrop.
- `z-index: 90`, under `DialogHost`, so that the alert of a running game shows above it.
- A click on the backdrop closes it.

### Owner and place

Two `select` choose the destination.

The owner is a single list in three `optgroup` (9ag):

1. active characters (`activeCharacters`, names not matching `muleRegex`);
2. mules (`chars.mules`, `isMule`);
3. shared stashes (`itemMove.stashes`).

- Each group is in the order received.
- An empty group is not rendered.
- Archived ones are shown as "Bob (Mules)".

The place (9v, `group.*` keys), without one entry per slot:

| Owner | Places offered |
|---|---|
| a character | inventory, personal stash |
| | the cube, only when it has one (`hasCube` of `CharacterSummary`, 9x) and is not a mule (9al) |
| | "Equipment", except for a mule (9y: a name matching `muleRegex`, `isMule` of `store.ts`); its other places stay |
| | "Mercenary", only when it has one (`hasMercenary`) |
| a stash | its tabs |

Changing the owner empties the place, so a place the new owner lacks is never kept.

### Items of the series

(9aa)

Under the title there is always one tile per picked item, before a destination is chosen too.

- The tiles are `ul.series` / `li.member`, a CSS grid of `auto-fill` columns of 220 px at least, as the buffer.
- Each tile is a `label` that wraps a checkbox and an `ItemTile`: reduced image, name in its quality colour, owner as in the owner list (`Bob (Mules)` for an archived one), container `locationLabel`.
- Every item is **included** at opening.
- A click anywhere on the tile (or Space on its checkbox) excludes it (`li.excluded`), or includes it again.

Only the included items are sent to the series preview.

- The preview is asked again at each toggle, once a place is chosen.
- The server places the remaining items again, so an excluded item gives back the slot or the cells it took. Two rings for one free ring slot: the one kept gets it.
- The exclusions are kept when the destination changes.

An excluded item:

- is not moved;
- keeps its pick;
- loses its place chosen by dragging;
- when it already lies in the chosen place, is drawn there as an item of the place, not as arriving.

With no item included, no preview is asked, because the server refuses an empty series (`BAD_REQUEST`, the API code of an invalid request). Nothing arrives and "Move" stays unavailable.

A refused item, or one with warnings, has its tile **greyed** (`li.blocked`), with its **reason under it**:

- refused: `p.reason.refused.error-text`, the message of the server alone, since the tile names the item;
- warnings: `ul.reason.warnings`, one line per warning, in yellow.

Excluding another item may let the server accept it; its tile then becomes active again.

### Destination and series preview

The destination sent is `{ owner, place }`, never a slot nor a cell.

- The server puts each item at the first free cell.
- For the equipment and the mercenary, it puts it at the first free slot that accepts it by all the rules of the game. The slots of the previous accepted items of the series count as taken.
- It refuses the item with its message when no slot accepts it.
- The slot chosen is read from the `x` of each item's preview.

As soon as a place is chosen, two requests are made together:

- the owner is read (`api.character` / `api.stash`, both giving `items`, `hiddenCells` and `hiddenItems`: the hidden items are drawn and their cells are not hatched);
- **one series preview** (`api.previewItemMoveSeries(destination, items)`, `POST /api/items/move/preview-series`): each item is placed after the previous ones.

### Layout preview

The layout preview (`.preview-layout`, width columns × 34 px) shows only the chosen place, with `movable`:

| Place | Drawn as |
|---|---|
| inventory, personal stash, cube, a tab | an `ItemGrid` (10×4, 10×10, 3×4, a tab 10×10), with the hidden cells of the place |
| equipment, mercenary | an `EquipmentDoll` (8×7, 6×5 for the mercenary); weapon set II when an arriving item's slot is 11 or 12; slots from `dollSlots.ts` |

It draws:

1. the items already there (the picked items left out of their place);
2. then the arriving items, at their cells of arrival, outlined in cyan (`arriving` prop of `ItemGrid` / `EquipmentDoll`, `.tile.arriving`, `var(--buffer)`).

Dragging in the layout preview:

- only an arriving item can be dragged. `.preview-layout.dragging` makes the tiles transparent to the pointer, and `dragend` cancels;
- dropped on a cell or slot, its `cell` / `slot` is kept and the series preview is asked again;
- dropped on the cell or slot it already has in the preview, nothing is asked again (`isOwnSpot` against its `MovePreview`, 9u);
- the chosen places are forgotten when the owner or the place changes.

### Messages

- Text is shown only for an item refused or warned, under its tile. There is no separate list of messages.
- A failure of the whole preview other than `GAME_RUNNING` (refusal because D2R is running) refuses each included item with that message.
- An unreadable owner gives `.layout-error.error-text`.
- A `GAME_RUNNING` answer opens an alert (`alertDialog`, `role="alertdialog"`, a single OK button). The move cannot be forced.
- A failure to read the owners (`api.characters` / `api.stashes`) is shown as a lasting `.load-error.error-text`, with the text of the error, and no destination is offered.

### Movable items and the "Move" button

An **included** item is **movable** when its preview is accepted **without warning** (9z). A refused item, or one with warnings (which still block its own move), is not moved.

| Case | "Move" button (`primary`, `type="button"`) |
|---|---|
| **at least one** included item is movable, and no series is running or stopped | available |
| no movable item | unavailable |
| after a `GAME_RUNNING` during the series | available again, to retry once the game is closed |

While only part of the **included** items is movable, a warning `.partial` sits under the layout preview (yellow `#ffcc66` text, 3 px yellow bar on the left):

1. `itemMove.partialMoved`: "To be moved ({n} of {total}): {names}" / "À déplacer ({n} sur {total}) : {names}". The names are the movable items, in the order of the picks; `total` counts the included items only;
2. `itemMove.partialNotMoved`: "Not moved (left in place, still selected): the greyed tiles, reason underneath." / "Non déplacés (laissés en place, toujours sélectionnés) : les tuiles grisées, raison dessous."

The reasons are written once, under the greyed tiles (9aa: the former `.previews` list is gone).

### Running the series

1. The series moves the **movable** items only, one by one, in the order of the picks. The others stay picked.
2. Each move is `api.moveItem`, with the `contentHash` of the item and the **cell or slot of its preview**, so that each item lands where shown.
3. Before each item after the first, the source sheet is read again and the item is found by its `contentHash`, skipping those the series just put at the destination. An item no longer there gives `itemMove.notFound`.
4. A moved item leaves the selection.
5. The first refusal stops the series with `itemMove.stopped` (`.error-text`).
6. If at least one item moved, the views are refreshed (`changed()`).
7. When all the movable items moved, a toast shows and the window closes.

| Toast | When |
|---|---|
| `itemMove.doneOne` | one item moved; named after the item moved |
| `itemMove.done` | every included item moved |
| `itemMove.donePartial` | otherwise: "{n} of {total} items moved to {owner}" / "Objets déplacés vers {owner} : {n} sur {total}", `total` counting the included items |

Only the arriving items leave the selection and count in the toast.

### Placing order

(9an)

`inPlacingOrder` sorts a copy of the series, with the key `placingKey`:

1. chosen place first;
2. then height, descending;
3. then area, descending;
4. then the order of the series;
5. an item without a size last.

- The sort is stable.
- It is used for the request of `previewSeries` (whose answers are mapped back in the order sent) and for the moves of `move()`.
- The tiles keep the order of the series, and so do the names of the partial-move warning.

### Rearrangements

(9ap)

Every item drawn in the preview is draggable: arriving or already at the place, hidden items included. The hidden cells left hatched are not.

- An item already at the place dropped elsewhere becomes a rearrangement: a map item → cell/slot, in the order of the drops. An item dropped again goes last.
- Rearrangements are sent before the series in `previewSeries`, and moved first by `move()`.
- The answers are mapped back in the order sent: rearrangements, then the series.
- A refused or warned rearrangement is removed, and the preview is asked again until none is refused. Its message (`itemMove.refused`) shows in `p.rearrange-error.error-text`, above the preview.
- While a rearrangement exists, the note `itemMove.rearrangeNote` (`p.rearrange-note.muted`) shows under the preview.
- If the whole preview request fails, the rearrangements are kept but drawn at their original places.

## Transfer tab

(item move; `MoveView`, `OwnerPanel`, `itemDrag.ts`, keys `tab.transfer`, `moveView.*`)

### Sub-tabs

The tab "Transfer" / "Transfert" (id `transfer`, kept like the others) comes after Items.

Since TASK-26, the tab is `TransferView`, with two sub-tabs (`EF-FAV-01`):

| Sub-tab | Component | i18n key |
|---|---|---|
| **Move** / « Déplacer » | `MoveView`, described here | `transfer.tab.move` |
| **Favourites** / « Favoris » | `FavouritesView`, see [Favourite lists](#favourite-lists) | `transfer.tab.favourites` |

- The bar is a `div.tabs` (`role="tablist"`, buttons `role="tab"` with `aria-selected`, the shown one `on`), in the style of the sub-tabs of the Backups tab.
- The bar is always centred with the global class `.centred-page` of `style.css`, on both sub-tabs (TASK-26 F11, F12). It lines up with the content of Favourites; Move keeps the whole width.
- Then comes `div.tab-panel` (`role="tabpanel"`), holding both views in a `KeepAlive`: the owners chosen and the hovered card of Move survive a trip through Favourites.
- The last sub-tab chosen is kept in `localStorage`, key `transferTab`: `move` or `favourites`. Any other value falls back on Move.
- A request of `openFavourites` (`store.ts`) switches to Favourites, even made before the tab was mounted (`immediate` watch).

### Layout of the Move sub-tab

(9r)

`MoveView` has two columns.

The left column holds, in order:

1. a help line (`moveView.help`);
2. the `MoveSelectionBar`, with "Move to…" and "Add to a list…";
3. the buffer panel;
4. the favourites panel (`FavouritesPanel`, see [Favourite lists](#favourite-lists));
5. two `OwnerPanel` side by side, separated by a vertical rule (9aj): a `--border-strong` border on the left of the right panel, which stretches to the height of the row, 24 px on each side.

The right column is the card column (see [Card column](#card-column)).

### Owner panels (`OwnerPanel`)

Each panel is empty at opening (not remembered). It has one owner `select` per type, side by side on one row (9af):

1. active characters (non-mules);
2. mules (`isMule`);
3. shared stashes.

- Each list has its own muted prompt option: `itemMove.chooseActive` / `chooseMule` / `chooseStash`, "Active character…", "Mule…", "Shared stash…".
- The characters are in their order, archived ones as in `ItemMoveDialog`.
- An empty list is not rendered.
- All lists drive the same `owner`: the list holding the chosen owner shows it, the others stay on their prompt (`.owner.unset`).

What a panel draws:

| Owner | Content |
|---|---|
| a character | `CharacterLayout` with `movable`: equipment with the mercenary below it, inventory with the cube below it, personal stash |
| a mule (9al, `isMule` of the `name` prop) | no equipment panel nor cube; the mercenary alone in its column when it has one. Neither is a drop target, as in "Move to…" |
| a stash | one 10×10 grid per normal tab, empty ones included ("Tab N") |

The Overview of the character sheet, without `movable`, shows no doll at all for a mule.

### Reading the owners

- A panel reads its owner again when `store.revision` changes, and calls `prunePicks`.
- A read failure is a lasting `.load-error.error-text`, the grids hidden behind it.
- Both owners are read the same way: `items`, `hiddenCells`, `hiddenItems` of `api.character` or `api.stash`.
  - The hidden items of a character (`CharacterLayout` `hidden-items`) and of the normal tabs of a shared stash are drawn in their grid or doll, and never counted.
  - The hidden cells without a served item stay hatched and taken (red footprint).
  - `items(list)` includes the hidden items.

**No blink** (9s):

- a reread of the same owner (after a move, `changed()`) keeps the items and hidden cells shown until the answer, then replaces them. The read error too stays until the answer;
- choosing another owner (or none) empties the grids and the error at once;
- only the last read started counts (`lastRead` counter). A late answer of an older read (owner changed meanwhile, or a newer reread) is ignored, without `prunePicks` nor `items`.

Nothing else re-mounts the grids:

- `MoveView` replaces its `characters` / `stashes` arrays on each `loadOwners`, but `OwnerPanel` finds its owner by id;
- `CharacterLayout` has no `key` and stays shown (`v-else-if`);
- the panels, columns, stash tabs and tiles are keyed by stable keys (place, `stash-tab-N`, item id), so they are patched in place.

A click on a tile picks or unpicks the item (`togglePick`). Its name is in the `title`.

### Drag and drop

Native HTML5 drag and drop. With `movable`:

| Component | Role |
|---|---|
| `ItemGrid` / `EquipmentDoll` | their tiles are `draggable` (`startItemDrag`: the id as `text/plain`, effect `move`) and emit `drag` |
| `ItemGrid` | lays one invisible `.drop-cell` per cell under the tiles, emitting `drop({ x, y })`: the top left cell of the item |
| `EquipmentDoll` | emits `drop(slot)`: the slot of the weapon set shown (II gives 11 / 12) |
| `CharacterLayout` | relays `drop({ place, slot \| cell })` |
| `OwnerPanel` | adds the `owner` |

#### Footprint

(9j)

`itemDrag.ts` keeps a shared drag state:

| Part of the state | What it is |
|---|---|
| the dragged item | `{ id, width, height, equipSlots }`, given by `startItemDrag(e, id, width, height, equipSlots)`: the inventory size of the tile, or `invWidth` / `invHeight` of a buffer entry. An unknown size counts as one cell |
| the hovered zone | one `Symbol` per grid or doll, so only one footprint shows at a time |
| an enter / leave counter | a `dragleave` of the old cell after the `dragenter` of the new one does not clear it |

`endItemDrag` clears it on `dragend` of the source (tile or buffer row) and on drop.

`ItemGrid` draws a `div.footprint` over the cells the item would occupy:

- the hovered cell is its top left cell;
- it is cut to the grid;
- `.footprint.bad` (red, `var(--red)`) when it would go out of the grid, or cover another item or a hidden cell. The dragged item leaves its own cells;
- otherwise white (`var(--footprint)`, `#f4f1ea`, `style.css`);
- `pointer-events: none`, so that the drop reaches the cells.

`EquipmentDoll` outlines the hovered slot (`.slot.footprint`). It is red (`.bad`) when:

- another item occupies it in the weapon set shown;
- or the slot does not accept the item: its number (11 / 12 for weapon set II) is not in the `equipSlots` of the dragged item, carried by the drag state.

The same check runs on the mercenary doll; the mercenary's own weapon rules stay with the server.

This is a local check only: the server preview stays the reference at the drop. It works in every `ItemGrid` / `EquipmentDoll` with `movable` (Transfer tab and the preview of "Move to…").

While dragging, `.move-view.dragging` makes the tiles transparent to the pointer, so that the drop reaches the cells. Checked under Edge on a copy of the saves: during a drag, the point under a tile is its `.drop-cell` or its `.slot`.

#### Widths with `movable`

The panels of `CharacterLayout` have fixed widths with 34 px cells, and wrap instead of shrinking. The character sheet keeps its flexible panels.

| Panel | Content width |
|---|---|
| equipment | 272 px |
| mercenary | 204 px |
| inventory | 340 px |
| personal stash | 340 px |
| cube | 102 px |

- The panel frame `--panel-frame` is added to these widths.
- The stash tabs are framed panels whose grid is 340 px wide, and wrap.
- An owner panel keeps its content in its half (`overflow-x: auto`) and centres it, wrapped rows included (9t): `justify-content: safe center` on `.tabs` and, through `:deep`, on the `.layout-panels` of its `CharacterLayout`. The owner lists stay above, across the width. The character sheet is unchanged.
- An empty buffer keeps the size of three rows of tiles (9ae, see [Move buffer](#move-buffer)).

#### What a drop does

Each drop is checked by `api.previewItemMove`.

| Answer of the preview | What happens |
|---|---|
| accepted without warning | `api.moveItem` with the `contentHash`, then the toast `itemMove.doneOne`, `unpick`, `changed()`, and both panels are read again |
| warnings | nothing moves; `.drop-result` says "{name} not moved:" / "Objet non déplacé : {name}" (`moveView.notMoved`), followed by the warnings |
| refusal | `itemMove.refused` (`.refused.error-text`) |
| `GAME_RUNNING` | the alert opens; no way to force |

- A drop without a dragged item, or after `dragend`, is ignored.

**A drop on its own place does nothing** (9u):

- it is a drop where the destination has the owner (`ownerId`), the place (`location`) and the cell (`x`, `y`) or the slot (`x` of an equipped item) of the dragged item. The dragged item is a layout tile, or a buffer entry whose place is kept at `dragstart`;
- no route is called: no preview, no move, no `changed()`, no toast, no message;
- the selection is unchanged, and a buffer entry stays in the buffer;
- the message of the previous drop stays shown, as after an ignored drop: only a drop that reaches the server clears it;
- a drop on another cell, even overlapping its current place, stays a real move checked by the server;
- the check is `isOwnSpot(target, at)` (`itemDrag.ts`): `slot === x`, or `cell` equal to `(x, y)`.

### Card column

(9m, then 9r)

The card column is the only frame of the tab that shows an item card.

- `MoveView` is a CSS grid of two columns: `.main` (everything else) and, on the right, a framed column of 360 px plus the frame (`aside.item-card.panel`, `calc(360px + var(--panel-frame))`).
- The column ends with its content and sticks to the top (`align-self: start`, `position: sticky; top: 0`). Until TASK-26 F12, it stretched to the bottom of the tab, with its content `.sticky` inside.
- The scroll container of the tab is `.move-view` itself (`height: 100%`, `overflow: auto`, inside the `.content` of `App`; padding 14 × 18, the whole width). TASK-26 F12 put it back as before the centring of F11.
- So the column stays in view while the tab scrolls.

What it shows:

- the card (`ItemTooltip`) of the last hovered tile: of the buffer panel, of the favourites panel (a found item only: the card of its first copy), or of the two owner panels;
- while none was hovered, a muted invitation `moveView.hoverHint` ("Hover an item to see its card" / "Survolez un objet pour voir sa fiche").

Hover events:

| Component | Event |
|---|---|
| `ItemGrid`, `EquipmentDoll` | `hover(item)` on `mouseenter` of a tile, in every mode (no listener outside the Transfer tab); relayed by `CharacterLayout` and `OwnerPanel` |
| `BufferPanel` | `hover(entry)` on `mouseenter` of a tile |
| `FavouritesPanel` | `hover(entry)` |

- `MoveView` ignores them during a drag (`itemDrag.item`).
- Leaving the tile keeps the card.
- The click still picks a layout tile, and does nothing special on a buffer tile.

How the card follows the item:

1. `OwnerPanel` emits `items(list)` at the end of each read (none without an owner, or when the read fails).
2. `MoveView` keeps the key of the hovered item:
   - `{ id }` of a layout item;
   - `{ reference }` of a buffer entry;
   - `{ favourite }`: the game identifier of an entry of the favourites panel, looked up in every list of `favourites.ts`.
3. It shows the item of that key among the items last read by the two panels, or among the buffer entries. The card follows the new description after a reread.
4. When the key is no longer there (moved, owner changed, item gone, entry out of the buffer, favourite with no copy left or removed), the card is forgotten, and does not come back if the item returns.

## Carry-limit warnings

(item move, 9ak, 2026-12-12; `RG-DEP-02`; `CarryConflicts`, key `itemMove.carryConflict`)

`api.character` returns `inventoryCarryConflicts`, always present:

- it is an array of `CarryConflict { itemIds }`;
- one entry per game "carry1" group held 2 or more times in the character's own inventory. `carry1` is a column of `uniqueitems.txt`: a group of uniques of which an inventory holds one at most.

`CarryConflicts` (props `conflicts`, `items`) renders one `p.carry-conflict` per entry:

- "Inventory: the game allows only one of these, this character holds several: {names}." / "Inventaire : un seul de ce type est permis par le jeu, ce personnage en a plusieurs : {names}.";
- `names` is the `item.name` of the items of the answer whose `id` is listed (item language, as in the lists), joined by ", ";
- nothing when the array is empty.

Where it is shown:

| View | Place |
|---|---|
| `CharacterDetail` | right after the partial-read line |
| `OwnerPanel`, for a character | under the owner lists and above the grids; emptied with the grids when the owner changes |
| `OwnerPanel`, for a shared stash, no owner or a read failure | none |

It is text only: no outline of the tiles (style: `ui-design.md`).

## Tooltips of the item move buttons

(9ai, 2026-12-12; rule in `ui-design.md`)

Every button of `MoveSelectionBar`, `BufferPanel` and `ItemMoveDialog` has a `title`.

New keys:

| Key | Button | English | French |
|---|---|---|---|
| `pick.clearHint` | "Unselect all" | "Untick every selected item" | "Décoche tous les objets sélectionnés" |
| `pick.moveHint` | "Move to…" | "Choose where to move the selected items" | "Choisir où déplacer les objets sélectionnés" |
| `buffer.clearHint` | "Empty the buffer" | "Remove every item from the buffer; the items stay in their saves" | "Retire tous les objets du tampon ; ils restent dans leurs sauvegardes" |
| `buffer.removeUnverifiedHint` | framed "Remove from the buffer" of an unverified reference's notice | "Remove this unchecked item from the buffer; it stays in its save" | "Retire du tampon cet objet non vérifié ; il reste dans sa sauvegarde" |
| `itemMove.cancelHint` | "Cancel" | "Close this window without moving the items" | "Ferme cette fenêtre sans déplacer les objets" |

The `title` of "Move" (`moveHint`, computed in `ItemMoveDialog`) follows its state. The first case that applies wins:

| State | Key | English | French |
|---|---|---|---|
| series running | `itemMove.submitRunning` | "Move in progress…" | "Déplacement en cours…" |
| series stopped | `itemMove.submitStopped` | "The move stopped: see the reason above" | "Le déplacement s'est arrêté : voir la raison au-dessus" |
| no movable included item (no destination yet, or every included item refused or warned) | `itemMove.submitNoRoom` | "Choose a destination where at least one included item fits" | "Choisissez une destination où au moins un objet inclus a sa place" |
| otherwise | `itemMove.submitHint` | "Move the included items to the chosen destination" | "Déplace les objets inclus vers la destination choisie" |

Buttons that already had a `title` keep it:

| Button | `title` |
|---|---|
| ✕ of a notice | `close` |
| ✕ of a buffer entry | `buffer.remove` |
| `BufferToggle` | `buffer.put` / `buffer.remove` |
| I / II of the weapon sets | `layout.weaponSet` |
| item tiles | the item name |

`MoveView` and `OwnerPanel` have no button of their own: their lists are `select`.

## Compact items and duplicated identifiers

(Backlog task TASK-49, `RG-DEP-19`)

The fields are `ItemRecord.compact`, `ItemRecord.duplicateId` and `BufferedItem.duplicateId`. The item id stays an opaque string.

A compact item:

- has no buffer button (`BufferToggle`: `isPickable(item) && !item.compact`);
- keeps its pick checkbox;
- is not offered the drop on the buffer panel: no white outline, `dragover` not accepted, no server call;
- turns the footprint red on a grid or doll of another owner:
  - `itemDrag.item.stayIn` keeps the owner of a dragged compact item (`null` otherwise);
  - `outOfFile(owner)` compares it with the prop `owner` of `ItemGrid` and `EquipmentDoll`, given by `CharacterLayout` and `OwnerPanel`. An absent `owner` counts as another owner.

A duplicated identifier is shown by `DuplicateMark` (orange ⧉, key `badge.duplicateId`):

- after the name of a row (`ItemsView`, `StashDetail`, `CharacterDetail`);
- on the banner of a group of copies, when one copy has `duplicateId`;
- in the top left corner of layout tiles and of buffer tiles (`ItemTile` prop `duplicateId`).

## Character present in several folders

(Backlog task TASK-50, `RG-ARC-06`)

`CharacterInfo.homonymFolders` lists the other folders that hold a character of the same name. `''` stands for the active characters.

`HomonymBadge` (prop `folders`) shows "⧉ {n} copies" (`badge.homonymCopies`, n = folders + 1).

- Its tooltip is `badge.homonymFolders`, "Also in: {folders}". The active characters are named by `activeCharacters`, and the folders are joined with ", ".
- `CharacterCard` places it after the partial badge.
- `CharacterDetail` places it last of its header status badges. The line of badges shows even when it is the only one.
- Nothing is shown when the list is empty (characters of a backup).

## Move buffer

(item move; `moveBuffer.ts`, `BufferPanel`, keys `buffer.*`)

### State and actions (`moveBuffer.ts`)

`moveBuffer.ts` is shared like `selection.ts`. It holds the state of the buffer and its actions.

| State | What it is |
|---|---|
| `entries` | the items in the buffer |
| `unverified` | the unverified references |
| `notices` | the open messages |
| `loadError` | the error of the last read |

| Action | What it does |
|---|---|
| `readBuffer` | reads the buffer |
| `putInBuffer(item)` | adds one item; returns the refusal (item named) or null; never changes the selection |
| `takeOutOfBuffer` | removes an entry by its reference |
| `emptyBuffer` | empties the buffer |
| `closeNotice` | closes a message |
| `toggleBuffer` | adds the item, or removes it when it is in the buffer |
| `bufferEntryOf` | the buffer entry of an item, if any |
| `followBuffer` | reads the buffer when a view opens, and counts the open views |

Every route answers the whole view, applied as received:

- the entries and the unverified references are replaced;
- the messages of removed and unverified references are **added** to those still open, without duplicates. The keys are `removed|<name>|<reason>` and `unverified|<reference>`;
- a closed message comes back if a later read gives it again;
- each message is closed by its ✕ "Close";
- messages keep their data, not their text, so they follow a change of language.

### Buffer button (`BufferToggle`)

(9f)

An icon-only **framed** button `.buffer-toggle`:

- class `small`, not `ghost`: an exception to the rule of icon-only buttons;
- inbox pictogram `BUFFER_ICON` of 18 px, about 28 px high;
- grey; icon and border cyan `var(--buffer)` with the class `on` when the item is in the buffer, kept on hover;
- `aria-pressed`, `title` / `aria-label` `buffer.put` or `buffer.remove`, `@click.stop`.

It is rendered only for a movable item (`isPickable`):

- after the item button of each row of the lists of `CharacterDetail` and `StashDetail`. In the sheets, the `.row` itself carries the frame and background (`.row:has(> .item.sel)`), and the list has a 12 px right padding;
- after each result or unfolded copy of `ItemsView`. Each is wrapped in a `div.result` that carries the bottom rule, the right padding of 16 px that keeps the button away from the scroll bar, and the background (hover, copy, selection through `.result:has(> .row.sel)`), so the highlight covers the button (increment 9w).

A click toggles (`toggleBuffer`):

| Case | What happens |
|---|---|
| the item is in the buffer (`bufferEntryOf`) | it is removed by its reference, without toast |
| otherwise | it is added, with the toast `buffer.putOne` |
| refusal | an error toast `itemMove.refused` (7 s) |

- The selection is never touched: a checked item stays checked.
- No `changed()`.
- No alert while D2R runs.
- The selection bar no longer has a buffer button.

### Buffer mark (`BufferMark`)

(9g)

A cyan `span.buffer-mark` (`role="img"`, `title` / `aria-label` `buffer.in` "In the buffer" / "Dans le tampon").

- On the top right corner of the tile, in `ItemGrid` and `EquipmentDoll` (class `corner`).
- Next to the item name, in the lists and the Items results.
- Given a list of ids (banner of a group of copies in the Items tab, which has no button), it shows `×N`, the number of copies in the buffer, and nothing at 0.

The colour is the CSS variable `--buffer` (`#4fc3d9`, `style.css`).

### Reading the buffer

- `followBuffer()` is called by `CharacterDetail`, `StashDetail`, `ItemsView` and `BufferPanel`. It reads the buffer when a view opens and counts the open views.
- A single module-level `watch` of `store.revision` reads it again while at least one view is open.

### Buffer panel (`BufferPanel`)

In the Transfer tab, `BufferPanel` stands above the two owner panels. Its title is "Buffer (N)" / "Tampon (N)".

The entries are **tiles** side by side (9o):

- `ul.entries`, a CSS grid of `auto-fill` columns of 220 px at least, stretched to fill the width of the panel (`minmax(220px, 1fr)`), rows of 64 px, wrapping over the width;
- each tile is draggable;
- `BufferedItem.item` is the item described like `ItemRecord.item`.

A tile holds:

1. the reduced image (`ItemTypeIcon :item`, as in the item lists);
2. the name of the described item (`item.name`, in today's item language), in its quality colour (`qualityClass`);
3. the owner (`.owner`; the `ownerId` while the owners are not read) and, below it, the place (`.place`, `locationLabel`), on two lines (9r);
4. its ✕ (`ghost`).

The image and three lines are the component `ItemTile` (9aa), shared with the item tiles of "Move to…" and of `FavouritesPanel`:

| Prop | What it is |
|---|---|
| `item` | a `DescribedItem` or a `FavouriteItem`; its icon goes through the same `ItemTypeIcon` `item` prop |
| `owner` | the owner line |
| `place` | the place line |
| `duplicateId` (optional) | shows the `DuplicateMark` |
| `times` (optional) | the ×N after the name |

- The grid and the frame of the tiles are the global `.tile-grid` of `style.css`, with the sizes `--tile-width`, `--tile-height`, `--tile-gap` on `:root` (TASK-26 F14).
- The fixed height, the drag and the ✕ stay in `BufferPanel`.
- The list is 3 tile rows high (fixed height, rows plus gaps) and scrolls inside past that.
- The panel has no card of its own (9r): hovering a tile emits `hover(entry)`, and `MoveView` shows its card in the card column of the tab.
- A click on a tile chooses nothing.

Empty buffer:

- no tiles; the head keeps its line;
- the invitation (`p.empty`, `buffer.empty`) is centred in an area of the height of the list (9ae: `--entries-height`, three tile rows plus two gaps, defined once on `.buffer-panel`);
- so the panel keeps the same size with or without items.

Other content:

- an unverified reference has its message and a framed "Remove from the buffer" button;
- "Empty the buffer" asks a confirmation (`confirmDialog`, not `danger`: the items stay in their saves). It is hidden when there is nothing to empty. It closes the messages of the unverified references only;
- the panel reads the buffer at opening and when `store.revision` changes (`followBuffer`);
- a read failure is a lasting `.load-error.error-text`;
- a failed removal or emptying is a `.refused.error-text`.

### Drops on the buffer panel

- An item dropped on the panel is put in the buffer. A refusal shows in `.drop-result .refused`.
- An entry dropped back on it is ignored.

Outline while an item of a layout is dragged over the panel (9ad):

- the panel is a drop zone of `itemDrag.ts`, with its own `Symbol`: `enterDropZone` on `dragenter`, `leaveDropZone` on `dragleave`. The enter / leave counter keeps the outline while the pointer crosses the tiles;
- it carries the class `.drop-target`, a white frame (`var(--footprint)`): border colour plus a 1 px inset `box-shadow`, so 2 px without changing the size of the panel;
- the outline goes away when the item leaves the panel, at the drop (`endItemDrag`) and at `dragend`;
- an entry dragged from the buffer itself does not outline it (a flag set at its `dragstart`, cleared at its `dragend`).

An entry dropped on a cell or slot:

1. goes through the preview and the move like a dragged item;
2. then its reference is removed (`takeOutOfBuffer`), before `changed()` and the toast;
3. if that removal fails after a successful move, the move is still refreshed and confirmed, and the failure is shown.

## Favourite lists

(Backlog task TASK-26, `EF-FAV-01` to `EF-FAV-06`, `RG-FAV-01` to `RG-FAV-07`)

| File or component | What it does |
|---|---|
| `favourites.ts` | shared module: the lists, their reading and their actions |
| `TransferView` | the Transfer tab, with its Move and Favourites sub-tabs |
| `FavouritesView` | the Favourites sub-tab: lists, items of the chosen list, card |
| `FavouritesPanel` | the favourites panel of Transfer › Move |
| `ItemFavourites` | the favourite buttons of an item row, wired to the module |
| `FavouriteButtons` | the ★ and + buttons, pure |
| `FavouriteListMenu` | the menu of the lists, pure |
| `ItemSearchPicker` | the search of items to add to a list |
| `ItemFavouriteLists` | the lists box under a card |

| Key prefix | Texts |
|---|---|
| `transfer.*` | the two sub-tabs |
| `favourites.*` | the sub-tab, the panel, and the summary of "Put in the buffer" |
| `favourite.*` | the buttons of a row, the menu of the lists, "Add to a list…" and its summary, the title of the lists box under a card |

### Shared module

(`favourites.ts`, built like `moveBuffer.ts`)

#### State and reading

- The reactive `favourites` holds `lists`: the `FavouriteList[]` of the API.
- Every route of the favourites answers the whole `FavouritesView` (the view of the API), which replaces the lists.

`followFavourites()` is called in the `setup` of each view that shows the lists: `CharacterDetail` outside the backup mode, `StashDetail`, `ItemsView`, `MoveSelectionBar`, `FavouritesView`, `FavouritesPanel`. It counts the open views:

- the first one mounted reads the lists (`api.favourites()`);
- a view opened next to another reads nothing;
- a single module-level `watch` of `store.revision` reads them again once per change of the saves while at least one view is open, since the copies of the items may have changed;
- a failed read is an error toast only (no line in the views), and the lists stay as they were.

| Read function | What it returns |
|---|---|
| `listNames()` | the names, in the order of the backend: by name regardless of case |
| `listsOf(itemId)` | the lists one of whose entries has a copy with that `ItemRecord.id` |

#### Actions

There are two families of actions, by where the refusal shows.

For the item rows and the pick bar, each refusal is an error toast (`toastError`, the message of the backend):

| Action | What it does |
|---|---|
| `toggleFavourite(list, record, on)` | adds the item by its `id`, or removes the entry that holds that copy, by its game identifier `FavouriteItem.id` |
| `createFavouriteList(name, record?)` | creates the list, then adds the item; a refused list receives nothing |
| `addToFavouriteList(list, records, create?)` | adds several items, see below |

For the favourites views, each refusal is thrown, so that the view shows it in place: `createList`, `renameList`, `deleteList`, `addToList`, `removeFromList` and `favouritesToBuffer`.

`addToFavouriteList`:

1. creates the list first, when `create`;
2. then adds the items one by one, skipping a compact item and an item already in the list. An item added earlier in the same series is skipped too (two copies of an item);
3. then one toast sums up. Each part shows only when it names items:
   - `favourite.addedTo` ("Added to {list}: {names}.");
   - `favourite.alreadyInNames`;
   - `favourite.cannotNames`;
4. the toast is a success (`ok`) when at least one item was added, an information otherwise.

A refusal of the backend is an error toast and stops the series (no summary). The lists keep what was already added.

`favouritesToBuffer(list)` (`api.favouritesToBuffer`):

1. applies the lists received;
2. shows the new buffer (`showBuffer` of `moveBuffer.ts`, which applies a `BufferView` like the routes of the buffer);
3. sums up in a toast, with the parts `favourites.added`, `favourites.alreadyInBuffer`, `favourites.notFoundNames`, `favourites.firstCopyOnly`:
   - `{names}` are joined by ", ";
   - each part shows only when it names items, and the parts are joined by a space;
   - a success when `added` is not empty, an information otherwise.

#### Lists box under a card

`ItemFavouriteLists` (TASK-26 F10) has the prop `itemId` (`ItemRecord.id`). It replaced the line "★ In: {lists}" that ended `ItemTooltip`, whose prop `itemId` was removed.

It is placed right after the `ItemTooltip` of every view that shows a card of a read item:

| View | Item | Position |
|---|---|---|
| `CharacterDetail`, `StashDetail` | the selected item | after `ItemSize`, before `SetPanel` / `UniquePanel` (TASK-26 F12) |
| `ItemsView` | the selected item | after the owner, location and size lines `.where`, before `SetPanel` / `UniquePanel` |
| Transfer › Move | the hovered item, buffer entry (`BufferedItem.itemId`) or first copy of a favourite | |
| Transfer › Favourites | the hovered entry or search result | |

Its content:

- a framed `section.item-favourite-lists`, with the frame of the card: near-black background, 1 px `--border-strong`, radius 8, `--shadow`; padding 10 × 16, centred, 13 px, 8 px under the card;
- a `h4.panel-title.title`: a gold `span.star` ★ (`aria-hidden`), then `t('favourite.listsTitle')`, in the interface language, since the box is not part of the card;
- one `li` per list of `listsOf(itemId)`, in the order of the lists;
- nothing when the item is in no list;
- read-only.

It does not read the lists itself: the view around it calls `followFavourites()`.

### Buttons of an item row

(`EF-FAV-03`)

#### `ItemFavourites`

Prop `item: ItemRecord`. It stands right after `BufferToggle` on each row of:

- `CharacterDetail`, not in the backup mode (neither is rendered there);
- `StashDetail`;
- `ItemsView`: each result and each unfolded copy.

It gives `FavouriteButtons`:

- `listsOf(item.id)`;
- `listNames()`;
- `disabled` = `item.compact`.

It answers the events of `FavouriteButtons`:

| Event | Answer |
|---|---|
| `open` | `openFavourites(item.id)` |
| `toggle` | `toggleFavourite` |
| `create` | `createFavouriteList(name, item)` |

The view calls `followFavourites()` once for all its rows.

#### `FavouriteButtons`

Pure: props `inLists`, `lists`, `disabled`; events `open`, `toggle`, `create`.

It is a `span.favourite-buttons` whose clicks stop there (`@click.stop`): a row is never selected nor picked by them.

| Button | Look | What it does |
|---|---|---|
| ★ (`button.ghost.star`) | `★` with the class `on` when `inLists` is not empty, `☆` otherwise; `title` and `aria-label` `favourite.in` with the lists joined by ", ", or `favourite.inNone` | emits `open` |
| + (`button.ghost.add`, `favourite.add`, `aria-haspopup="menu"`, `aria-expanded`) | | opens or closes `FavouriteListMenu`, with `checked` = `inLists` |

- The menu uses `useDropdown` of `dropdown.ts`: a click outside closes it.
- Escape closes it and gives the focus back to +.
- Each `toggle` or `create` closes it.
- Disabled, both buttons stay visible, with the `title` / `aria-label` `favourite.cannot`.

#### `FavouriteListMenu`

Pure: props `lists`, `checked?`; events `toggle`, `add`, `create`, `escape`.

It is a `div.menu` (`role="menu"`), under its button and aligned on its right edge.

| Mode | One entry per list | Emits |
|---|---|---|
| with `checked` | a `label` (`role="menuitemcheckbox"`, `aria-checked`) wrapping a checkbox | `toggle(list, checked)` |
| without it (several items, the pick bar) | a `button.ghost.list` (`role="menuitem"`) | `add(list)` |

- Then comes `button.ghost.new` "New list…" (`favourite.newList`). On click, it is replaced by a form:
  - a field (`aria-label` `favourite.newList`, focused);
  - a `small` "Create" (`favourite.create`), disabled while the field is blank, which emits `create` with the trimmed name.
- At its opening, the keyboard focus goes to its first field or button.
- Escape emits `escape`.

### Navigation to the favourites

`openFavourites(itemId?)` (`store.ts`) sets `store.openFavourites` to a new object `{ itemId }` on each request. Then:

1. `App` opens the Transfer tab;
2. `TransferView` opens its Favourites sub-tab;
3. `FavouritesView` filters its lists on the item.

All three watch it with `immediate`, so a request made before a view was mounted still applies.

### Favourites sub-tab

(`FavouritesView`, `EF-FAV-02`)

The sub-tab is a CSS grid of three columns (`240px minmax(0, 1fr) calc(360px + var(--panel-frame))`, gap 16) that scrolls as a whole. With `.centred-page` (TASK-26 F11), its content is centred, 1180 px at most.

#### Lists column

`aside.lists-column` holds, in order:

1. the title `favourites.title`;
2. the filter of an item asked by ★ (`itemFilter`: the `itemId` of the last `openFavourites` request, null without one):
   - `div.item-filter` `favourites.itemFilter`, with a `ghost small` ✕ `favourites.itemFilterClear` that clears it;
   - only the lists that hold the item are shown;
   - `favourites.itemInNoList` when none does;
3. `ul.lists`, one `li` per list shown (the chosen one `on`; a click chooses it):
   - its name;
   - its number of entries (`.count`);
   - ✎ (`ghost small rename`, `favourites.rename`), see below;
   - a bin (`ghost small delete`), see below;
4. without any list, `favourites.empty`;
5. the refusal of the last action on the lists (`.refused.error-text`);
6. the form `.new-list`:
   - a field (`type="text"`, like `.rename-input`, so that both take the field style of `style.css`; `favourites.newPlaceholder`);
   - a `small` submit `favourites.create`, disabled while blank;
   - the created list becomes the chosen one.

Renaming with ✎: the name becomes a field `.rename-input`.

| Action | Result |
|---|---|
| Enter | renames |
| Escape | cancels |
| an empty or unchanged name | cancels |
| a refusal | keeps the field open |
| a renamed chosen list | stays chosen |

Deleting with the bin:

- the bin is an inline `svg.bin`, 14 px, stroked in `currentColor`, instead of the 🗑 emoji, which kept its own colours;
- its hint is `favourites.deleteHint`;
- it asks a `confirmDialog`: `favourites.deleteTitle` / `favourites.deleteText` / `favourites.delete`, `danger`.

The chosen list (`chosenName`) is kept while the sub-tab stays mounted, not in `localStorage`. When it is not (or no longer) shown, the chosen list is the first shown.

#### Items column

`section.entries-column` is shown only with a chosen list. It holds:

1. the name (`h3`) and the `small` "Put in the buffer" (`buffer.put`, `title` `favourites.toBufferHint`), disabled when no entry has a copy;
2. the refusal of the last action on the items, cleared when another list is chosen;
3. `ul.entries`, one `li.entry` per entry, in the order of the API, or `favourites.listEmpty` without entries;
4. under them, the `h4` `favourites.addItems` and `ItemSearchPicker`.

An entry (`li.entry`) holds:

- `ItemTypeIcon`, from the snapshot of the entry (`code`, `category`, `quality`, the entry as hints), with `DuplicateMark` in its top left corner when it has several copies;
- the name in its quality colour, with the global class `.item-name` (Georgia, weight 600, `style.css`);
- `×N` (`.times`, `--duplicate`) when it has several copies;
- one line per copy (`recordPlace(copy)`);
- without a copy, `notFoundText(entry)` (TASK-26 F9: `favourites.notFoundLastSeen` with the last place, `favourites.notFound` without one) and the class `missing`;
- the class `target` when it holds the filtered item;
- a `ghost` ✕ (`favourites.remove`).

`ItemSearchPicker` in this column (TASK-26 F13, which replaced the menu of the lists of F10):

- its default `exclude`: only a compact item is refused (`favourite.cannot`);
- `marked` gives `favourites.alreadyInList` when one of the entries of the shown list has this copy (`ItemRecord.id`) among its copies;
- `pick` adds the result to the shown list with `toggleFavourite(list, record, true)`. Its refusal is an error toast (the module's; no line in the column);
- an item in other lists only is neither marked nor refused, since an entry is only a reference that may be in any number of lists.

#### Card column of the sub-tab

`aside.item-card.panel`, itself `position: sticky; top: 0` and `align-self: start` (F12). It shows the `ItemTooltip` and `ItemFavouriteLists` of, by priority:

1. the search result hovered or focused (`hover` of the picker);
2. otherwise, the first copy of the last hovered entry of the chosen list that has a copy;
3. otherwise, `moveView.hoverHint`.

Leaving the result gives back what was shown before.

### Search of items to add

(`ItemSearchPicker`)

| Prop or event | What it is | Default |
|---|---|---|
| `placeholder?` | the text of the empty field | `items.search` |
| `exclude?` | the reason to refuse an item | a compact item, `favourite.cannot` |
| `marked?` | the reason to mark an item | none |
| event `pick(record)` | a result was chosen | |
| event `hover(record \| null)` | a result is hovered or focused, or none | |

TASK-26 F10 replaced the + of each row by the whole row. F13 replaced its menu slot `menu` by the event `pick` and the prop `marked`.

#### Searching

- A `type="search"` field (`aria-label` `items.searchLabel`).
- The search runs 220 ms after the last keystroke, with `api.items({ q, page: 0, size: 20 })`.
- Only the last request counts.
- A blank field searches nothing.
- The items of every group of the page are flattened: one copy per row `li.result`.
- `items.none` after a search without result.
- The error of the search shows in `.error-text`.
- It keeps nothing.

#### A result row

The whole row is a `button.pick` (`type="button"`, so Enter and Space work). It holds:

1. `ItemTypeIcon` `small`;
2. the name in its quality colour (`.item-name`);
3. `recordPlace(record)` in `.place`;
4. for a marked row, `span.mark`: an `aria-hidden` ✓, a space, the reason.

| Row | `title` | Click |
|---|---|---|
| excluded | the reason of `exclude` | disabled |
| marked | the reason of `marked` | not disabled (it keeps its look, its focus and its card), but `aria-disabled="true"` and its click emits nothing |
| other | `favourite.add` | emits `pick(record)` |

`hover` emits the record on `mouseenter` / `focusin` of its row, and `null` on `mouseleave` / `focusout` and at each new search (the hovered row may disappear).

### Favourites panel

(`FavouritesPanel`, `EF-FAV-04`)

#### Head and state

- A `section.panel` under `BufferPanel` in `MoveView`.
- Head: a `ghost` ▸ / ▾ (not `small`, F8a; `favourites.panelShow` / `favourites.panelHide`, `aria-expanded`), then the `panel-title` `favourites.panelTitle`.
- Its state is in `localStorage`, key `favouritesPanel`: `open`, anything else collapsed. So it is collapsed by default.

#### Open panel

| Case | Content |
|---|---|
| no list at all | `favourites.empty` |
| a list without entries | the list selector and "Put in the buffer", then `favourites.listEmpty` |
| otherwise | the list selector, "Put in the buffer", then the entries as tiles |

- The list selector is a `select` of the lists (`title` `favourites.panelList`). The choice is kept in `localStorage`, key `favouritesPanelList`. The first list is taken when it no longer exists.
- The `small` "Put in the buffer" (`buffer.put`, `favourites.toBufferHint`) is disabled when no entry has a copy. Its refusal (`.refused.error-text`) stays until another list is chosen or the next put.

The entries are tiles laid out like those of the buffer (TASK-26 F14):

- `ul.entries.tile-grid`, each `li.entry` holding an `ItemTile` with the favourite snapshot as `item`, no ✕;
- the name in its quality colour (UI font, no `.item-name`), followed by `×N` (`times`, from two copies on);
- then `.owner` (`recordOwner` of the first copy) and `.place` (`locationLabel` of its location), on their own lines.

Without a copy:

- the tile is `missing`;
- `.owner` is `favourites.notFound`, or `favourites.notFoundLastSeen` with the owner of `lastSeen`;
- the place of `lastSeen` is on the `.place` line, empty without `lastSeen`.

Hovering a found entry emits `hover(entry)`, for the card column of `MoveView`.

#### Favourite mark (`FavouriteMark`)

(TASK-26 F8b)

Prop `itemId: string | string[]`. Built like `BufferMark`:

- a gold `span.favourite-mark` (`role="img"`, `title` / `aria-label` `favourite.in` with the lists joined by ", ");
- the ★ in `span.glyph`, 13 px;
- nothing when the item is in no list (`listsOf(id)`);
- given a list of ids (banner of a group of copies in the Items tab), it shows `×N`, the number of copies in a list, and names each list once.

It is shown wherever `BufferMark` is, right after it:

- the tiles of `ItemGrid` and `EquipmentDoll`, with the classes `corner corner-bottom`: bottom right corner. The buffer mark is top right, `DuplicateMark` top left;
- the rows of `CharacterDetail` (not in the backup mode), `StashDetail` and `ItemsView` (results and group banners).

- `ItemGrid`, `EquipmentDoll` and `CharacterLayout` take the optional `readOnly` (a backup sheet): neither mark is rendered on their tiles.
- It does not read the lists itself: the views around it call `followFavourites()`. In Transfer › Move, `FavouritesPanel`, always mounted under the buffer, does it for the tiles of `OwnerPanel`.

## Shared stash

(`StashDetail`, `EF-COF-02` to `EF-COF-04`)

### Header of the stash sheet

The header shows the file name and a "Gold in stash" pill (`stash.gold`, `StashInfo.gold`: the total gold of the tabs).

### Layout block

A collapsible "Layout" block shows the normal tabs as 10 × 10 grids (`ItemGrid`, shared with `CharacterLayout`): all of them, or the chosen tab.

It is placed by the width of the sheet (Backlog task TASK-51), in CSS only: a container query `@container stash-sheet (width >= 766px)`, `.detail` being the `stash-sheet` size container (see `ui-design.md` 7.4).

| Width | Arrangement |
|---|---|
| wide | two columns from top to bottom: layout then list on the left, item card column on the right, from the top |
| narrow | the layout over the whole width, then the list and the card column side by side |

The body has no layout variant class, only `.full` for the Runes, Gems and Materials tabs.

### Items and hidden items

`api.stash` returns `StashDetail { items, hiddenCells, hiddenItems }`.

- The list, the tab counts and the chips read `items` only.
- Each grid also draws the hidden items of its tab. They are selectable, with their card. A selected or picked hidden item survives a reread.
- Each grid gets the hidden cells of its tab without a served item (`unservedCells`), hatched and taken.

### Tabs of the stash

- The tabs are: the normal tabs (empty ones included), then Runes, Gems and Materials, with subcategories and stacks.
- Changing tab deselects the item.
- An item whose location is none of the expected tabs stays visible (TASK-54). It gets its own tab, named by its `locationLabel`, after the known tabs and without a layout grid.
- A `stash-tab-N` beyond `normalTabs` is a normal tab, at its number.

### Preview and scrolling

- The item preview has the width of that of the character sheet: 360 px (300 px below 1200 px of width). The list takes the rest.
- As on the character sheet, the list scrolls inside itself (200 px at least).
- The whole sheet scrolls when the layout and that minimum do not fit. The preview sticks at the top of the visible part (`.preview-column`, S18).

### Collapsible groups

- The groups of the list (one per tab) are collapsible like those of the character sheet: same `group-title` button and chevron.
- None is collapsed by default.
- Their state is kept in `localStorage`, under its own key `d2r.collapsedGroups.stash`.
- As on the character sheet, a search expands every group, and the item asked for by another screen opens its group without remembering it.
- The collapsed-groups logic is shared by both sheets: `useCollapsedGroups` of `collapsedGroups.ts`. It handles the `localStorage` reading and writing, the groups opened by force, and the search.

## Items tab

(`EF-RECH-01` to `EF-RECH-06`, `EF-OBJ-03`, `EF-OBJ-04`)

### Search and filters

- Search with facets.
- For the Charms type, Small / Large / Grand Charm sub-filters (`code` parameter, `SUB_TYPE_CATEGORIES` list).
- The empty filters are the constant `NO_FILTER`: the initial state of the query, restored by "Reset filters". The sort stays.

The Options block holds, under "Ethereal only", the checkbox "In the buffer only" / "Dans le tampon uniquement" (`items.bufferedOnly`; 9ac):

- it is sent as `buffered=true`, only when checked, like `ethereal`;
- the server keeps only the items of the move buffer. The text and the other filters, the sort, the paging and the counts apply as usual;
- while it is checked, a change of the buffer (the `itemId`s of `moveBuffer.entries`: an item put in or taken out) runs the search again;
- when it is not checked, a change of the buffer does nothing more.

### Results

- Each row has a type-icon column and status icons.
- The image of an item comes from `itemTypeIcon(code, category, hints)`. `hints` is the item itself (`graphic`, `uniqueId`, `setItemId`): it picks the variant of a charm, ring, amulet or jewel, or the own image of a unique or set piece.

Copies of the same unique, set item or runeword are grouped in an expandable banner:

- its chevron is an inline SVG (`svg.chevron`, 14 px, stroked in `--faint`, turned −90° while closed);
- it replaced the "▾" character (TASK-26 F8b), which is missing from Georgia, the font of `.item-name`, and read as a comma;
- after the name come `BufferMark` and `FavouriteMark`, given the ids of the copies.

### Keyboard

- The up / down arrows (`onKey`, on `.layout`) walk through the visible rows (`navigable`: the single item, the collapsed banner, or the copies of an expanded banner).
- After each keyboard move, the selected row (`.row.sel` of the `listEl` list) is brought into view by `scrollIntoView({ block: 'nearest' })` after `nextTick`, without animation, so as to keep up with key repeat.
- A click does not scroll the list.
- Arrows pressed in a drop-down list of the tab (`<select>`: sockets, owner, sort) are left to it (TASK-68).

### Inventory export

(`ExportMenu`, `EF-EXP-01`)

- A framed **Full export** button (`Export complet` in French, key `items.export`), at the end of the toolbar, after the sort, with the hint `items.exportHint`.
- `white-space: nowrap`, so that the label stays on one line.
- The button is always active. The export ignores the search and the filters.
- It opens a menu under it (`role="menu"`), with the same pattern as the list of `SizeSelect`, without the arrow keys: the links are reached with Tab.
- The menu closes on a second click, Escape, a click elsewhere, or the choice of a format.
- Each format of `EXPORT_FORMATS` (`api.ts`: `csv`, `json`, `xlsx`, type `ExportFormat`) is a download link `<a :href="api.exportUrl(format)" download>` to `/api/items/export?format=…`, without `fetch`: the backend names the file.
- Keys `items.export`, `items.exportHint`, `items.exportFormat.*`.

## Backups tab

(`BackupView`, restore from a backup F2, 2026-12-16)

`BackupView` is a shell with two sub-tabs (`role="tablist"` / `tab` / `tabpanel`):

| Sub-tab | Component | Key |
|---|---|---|
| **Settings** / « Paramétrage », first and opened by default | `BackupSettings`, see [Settings sub-tab](#settings-sub-tab-of-the-backups-tab) | `backup.tab.settings` |
| **Restore** / « Restauration » | `BackupRestore`, see [Restore sub-tab](#restore-sub-tab-of-the-backups-tab) | `backup.tab.restore` |

- The last sub-tab chosen is kept in `localStorage`, key `backupTab`: `settings` or `restore`. Any other value falls back on Settings.
- Both panels are kept alive by a `KeepAlive`: what was typed and not saved in the Settings form survives a trip through Restore.
- The Settings polling stops while Restore is shown, and refreshes on return, like when leaving the Backups tab (`usePolling`). Only the commit message follows that refresh.

## Restore sub-tab of the Backups tab

(`BackupRestore`, restore from a backup F5, 2026-12-16; `EF-RST-01`, `RG-RST-*`; keys `restore.*`)

Three levels in one panel, none remembered:

```mermaid
flowchart LR
  A[Dated copies] -- click on a copy --> B[Characters of a copy]
  B -- click on a card --> C[Sheet]
  B -- "← All backups" --> A
  C -- "← Characters of the backup" or ✕ --> B
```

### Dated copies

`api.backupCopies()` is read on mount and again each time the sub-tab is shown again (`onActivated` after the first mount), so that a copy made or a copies folder set meanwhile in Settings appears. There is no polling.

It shows a framed list, one button `.copy` per copy, in the order received (newest first):

- its date in full, in the interface locale (`.date`, `toLocaleDateString(locale, { dateStyle: 'full' })` of `BackupCopy.date`): "Wednesday, December 16, 2026" / « mercredi 16 décembre 2026 »;
- its number of characters (`.count`, `restore.characters` / `restore.charactersOne`).

| Case | Display |
|---|---|
| reading | "Loading…" |
| refused read | the API message in `.error-text` |
| refused with `BAD_REQUEST` (no copies folder set) | the API message, followed by the hint `restore.noFolder` (`.hint`: "Choose the backup folder in the Settings sub-tab.") |
| no copy | `restore.none` (`.empty`) |

### Characters of a copy

A click on a copy reads `api.backupCharacters(day)`. The level shows:

1. a "← All backups" button (`button.back small`, `restore.backToCopies`);
2. the title "Backup of {date}" (`restore.backupOf`, h2);
3. one section per folder of the copy: the active characters first (`activeCharacters`), then each archive folder in alphabetical order (`localeCompare`). The sections are titled like the sections of the Characters tab, with their count;
4. the cards in the order received: `CharacterCard` read-only (neither `selectable` nor `draggable`).

- While reading: "Loading…". A refusal: the API message (`.error-text`). An empty copy: `restore.noCharacters`.
- Each opening of a copy has its request number. An answer or a refusal that comes after another opening is ignored, so the list is always that of the copy shown (TASK-61).

### Sheet

(a click on a card)

Above the sheet, the banner of the copy (`.backup-banner`):

1. "← Characters of the backup" (`button.back small`, `restore.backToCharacters`). The ✕ of the sheet does the same, without reading the characters again;
2. "Backup of {date}" (`.label`);
3. **Restore** (`button.restore primary`, `restore.restore`).

Then comes `CharacterDetail`, with `backupDay` (the day of the copy) and `folders: []`, in the read-only [backup mode](#backup-mode), in a `.sheet` that takes the rest of the height.

**Restore** opens a `confirmDialog`:

- title `restore.confirmTitle`, "Restore {name}?";
- text `restore.confirmText`: the backup version replaces the current character of that name, which is not deleted but moved into the `set-aside` folder of the data folder, from where it can be put back by hand;
- OK "Restore", not `danger`: nothing is removed.

| Answer | What happens |
|---|---|
| refused | nothing |
| accepted | the outcome of the previous restore is cleared (TASK-63), then `api.restoreCharacter(day, character.folder, character.name)` is called (the folder of the character in the copy), with the button disabled until the answer |

Outcome:

| Outcome | Display |
|---|---|
| success | under the banner, two lines; then `changed()` (`store.revision` + status), as after an archiving, so that the views of the saves read them again |
| failure (game running, several characters of that name, file left, interrupted…) | the API message in `.error-text` under the banner; no refresh. `GAME_RUNNING` is not forced (`RG-RST-01`) |

The two lines of a success:

1. `restore.done`, "{name} restored to {folder}.". The folder is named like the moves, by `folderLabel` of `dialogs.ts`: `activeCharacters` or `folder.quoted`;
2. under it, `restore.setAside`, "The character it replaced was set aside in {path}.", with the full path of `RestoreResult.setAside` in a `code.path` (the text is cut around `{path}`). When `setAside` is null, `restore.notReplaced` instead.

Both lines are cleared when another character is opened.

## Settings sub-tab of the Backups tab

(`BackupSettings`, everything the Backups tab showed before F2; `EF-COP-02`, `EF-COP-03`, `EF-GIT-02`, `EF-GIT-03`, `RG-GIT-01`)

### Form

1. The enable checkbox.
2. The backup folder, with an example of the day's folder (`…/YYYYMMDD`) under the field.
3. "When": at startup, during the game every N minutes, every day at a time (in two 24 h lists).
4. The "Git" block, see below.
5. The **Back up now** (`POST /api/backup/run`) and **Save** (`PUT /api/backup`) buttons.

At the top right: the next backup during the game, the next daily backup, or "disabled".

### Git block

The "Git" block is a `fieldset`, greyed out as long as automatic backup is not ticked, with an explanation. It holds:

| Field | What it does |
|---|---|
| `git` checkbox | enables the git commit; disabled if no repository is detected |
| "Commit message" field `gitMessage` | 200 characters; see below |
| "SSH key (push)" field `gitSshKey` | path of a private key without a passphrase; disabled like the message when `git` is not ticked; empty = the ssh configuration of the account running the application |
| line of the detected repository `gitRepo` | root, branch, remote branch or "commit only" (in green); "not in a git repository" (in grey); "git not found" / detection error (in red, `error-text`) |

The help text `backup.gitSshKeyHint` still says the SSH key is required for the Windows service, a service the application no longer has.

Default commit message:

- it is `defaultGitMessage` of `BackupOverview`, served by the backend in the interface language. There is no constant on the front end;
- it is followed after each `GET` / `PUT /api/backup` and `POST /api/backup/run` response;
- it is used as the placeholder, by the "Default message" button (disabled when the field already holds it), and by the `gitMessageExample` preview of an empty field;
- the preview is computed like the backend message (`git_sync` of `d2r-app`), with today's date and the "Manual" trigger.

The message field itself follows the `gitMessage` of the periodic re-read, of the return to the tab and of the **Back up now** response, as long as it still holds the last value received (`receivedGitMessage`, `followGitMessage`). So a message being typed is never overwritten.

The other fields of the form are only filled at load and after **Save**.

### History

One `<details>` per backup:

- date;
- trigger (coloured badge);
- dated folder and "new folder";
- files copied and size (`formatBytes`);
- up-to-date files;
- failures;
- duration (`formatDuration`);
- git badge (`gitLabel`: nothing to commit, commit, pushed, push failed, error), with the git message in a tooltip.

A backup that copied files or has a git message expands: list of files, git message.

A git error after **Back up now** is also shown as a toast.

## Scans tab

(`ScansView`, `EF-SCAN-04`, `EF-SCAN-05`, `EF-SCAN-08`)

The tab holds:

- the scan interval (min) and the live scan (s);
- the **Scan now** and **Save** buttons (`PUT /api/settings`, partial fields);
- the last and next scan;
- the history, from `GET /api/scans`: trigger, content read, files rewritten / removed or "unchanged", errors, duration.

Each scan expands, from `ScanRun.details`:

1. saves re-read from disk / taken from the cache;
2. "whole database rewritten" (`scans.fullRewrite`, wording kept from the former backend: every save counted as rewritten, see [storage.md](storage.md));
3. folder read;
4. one line per file: added, modified, rewritten, removed, unreadable with its error.

## History of the Backups and Scans tabs

### Paging

- In these two tabs, the history is paginated on the server side (`HistoryPager`: "21–40 of 57", "« ‹ page 2 / 3 › »").
- 20 / 50 / 100 rows per page. The size is kept in `localStorage`: `d2r.backupPageSize`, `d2r.scanPageSize`.
- A new backup or a manual scan returns to the first page.
- Under 900 px of window width, a history row stacks on three lines instead of overflowing: date, trigger and duration; target folder or content; result.

### Refresh

- The forms are filled once, on load.
- After that, only the status and the current page of the history are refreshed, every 5 s while the tab is displayed (`onActivated` / `onDeactivated`: the tabs are in the `KeepAlive`).

### Shared composables

| Composable | File | What it does |
|---|---|---|
| `usePagedHistory(storageKey, fetchPage)` | `pagedHistory.ts` | the page read, the current page and the size; `load()` goes back to the last page when the current one became empty, and rejects when the API fails; `setPage` / `setSize` for `HistoryPager`, which show the error; `setSize` keeps the first displayed row visible |
| `usePolling(load, refresh)` | `polling.ts` | `load()` on mount, then `refresh()` every 5 s; the timer stops when the tab is deactivated or unmounted, and the tab is refreshed at once when it comes back |

The scan interval is no longer in ⚙ Settings: `SettingsDialog` points to the Scans tab.

## Settings

(`SettingsDialog`, ⚙ of the header)

### Fields

| Field | What it does |
|---|---|
| saves folder | the folder of the saves |
| interface language | one `<option>` per entry of `LANGUAGES` |
| item language | one `<option>` per entry of `LANGUAGES` |
| mule pattern | checked in the browser too: an invalid pattern shows its `.error-text` and is not saved |
| checkbox `settings.showMiscItems` (`label.check`, hint `settings.showMiscItemsHint` under it) | bound to the `showMiscItems` setting (`false` by default): lists the miscellaneous items (potions, tomes, scrolls, keys, arrows and bolts, throwing potions, ears, quest items) in the item lists |

The lists are filtered by the backend through the scan; the front end only sends the setting.

### Buttons of the dialog

- **Save** sends every field of the form in one `PUT /api/settings`, then refreshes the status and closes.
- Cancel, Escape and a click on the backdrop close without saving.
- Scan and backup settings are in their tabs (`settings.scanMoved`).

## About

(`AboutDialog`, `EF-ETAT-03`)

The ⓘ button of the header (`ghost`, right after ⚙, `title` and `aria-label` `about`) opens a window (`role="dialog"`, same backdrop and frame as `SettingsDialog`, `z-index: 90`).

From top to bottom:

1. the title `about`;
2. a centred `header`:
   - the application icon (`/favicon.svg`, as the logo of `App`, `aria-hidden`);
   - the name "D2R Save Manager" (`h2.name`), not translated, like the title of the header;
   - "Version {version}" (`span.version.badge`, `about.version`, `Status.version`), absent as long as no status was read;
3. the licence (`about.license`, "License: Apache-2.0" / "Licence : Apache-2.0");
4. three links, presented as framed compact buttons (`a.button small`, global rule of `style.css`, with a decorative external-link SVG `.external`), opened in a new tab (`target="_blank"`, `rel="noopener"`):

   | Link | Key | Target |
   |---|---|---|
   | the GitHub repository | `about.repository` | `https://github.com/Eikoo33/D2RSaveManager` |
   | its releases | `about.releases` | `…/releases` |
   | its issues: "Report a problem or ask a question" / "Signaler un problème ou poser une question" | `about.issues` | `…/issues` |

5. one sentence saying the third-party components and their licences are listed in the repository (`about.thirdParty`). No notice is listed nor served;
6. a framed "Close" button (`close`). It takes the focus on opening, so that Escape closes the window at once.

Escape and a click on the backdrop close it too.

## New version

(`UpdateBanner`, `updateCheck.ts`, `EF-ETAT-04`)

### When it checks

- `UpdateBanner` is mounted in `App`, right after the red (`banner.offline`) and yellow (`banner.noSaves`) banners.
- It checks once per page load, when the store status first gives `version`. A later status, even with another version, asks nothing.

### `latestRelease(version)`

`latestRelease(version)` (`updateCheck.ts`):

1. asks `https://api.github.com/repos/Eikoo33/D2RSaveManager/releases/latest` (`fetch`, `Accept: application/vnd.github+json`);
2. reads `tag_name` and `html_url`;
3. returns the release only when `isNewer(tag, version)`.

`isNewer`: both versions are made of numbers separated by dots (`/^\d+(\.\d+)*$/`), compared number by number; missing numbers count as 0.

| Case | Result |
|---|---|
| the current version has a pre-release part (`0.9.0-beta`) | no request |
| a network error, a non-2xx answer, a body that is not JSON or lacks the two strings | `null`, without any message nor console output |

### The banner

`.banner.update` has the shape of `.banner` in `App`, which applies to the root of the component.

| Element | Colour | Contrast |
|---|---|---|
| background | `#0f3236` | |
| text | `#8fe3dc` | 9.3:1 |
| link | `#b5f0ea` | 10.9:1 |

It holds:

1. `update.available`: "Version {version} is available." / "La version {version} est disponible.";
2. a link `update.download` ("Download" / "Télécharger", `html_url`, `target="_blank"`, `rel="noopener"`, underlined);
3. pushed to the right, an icon-only `ghost` ✕ (`title` and `aria-label` `update.dismiss`, "Ignore this version" / "Ignorer cette version", in the colour of the banner text).

The ✕ hides the banner and stores the version in `localStorage` (`d2r.dismissedVersion`, `dismissVersion` / `dismissedVersion`). The banner is not shown again for that version, only for a newer one.

## Navigation

(`EF-NAV-01`, `EF-NAV-02`)

- Every owner name is an `OwnerLink`: a clickable character or shared stash name that opens its sheet.
- In the read-only sheet of a backup, it is plain text, with its `plain` prop (see the [backup mode](#backup-mode) of the character sheet).
- `openOwner(type, id, itemId?)` opens the sheet, selects the item and expands its group or tab.

## Archive badges

(`FolderBadge`, `FolderIcon`; 2026-12-14)

Every badge that names an archive folder is a `FolderBadge`. It renders:

1. the `span.badge.archived`;
2. the folder pictogram `FolderIcon` (`aria-hidden`, 1em, stroke `currentColor`, 4 px before the text through the `gap` of `.badge`);
3. its text (default slot, unchanged, so `.text()` reads the same).

A `title` passes through.

It is used by:

- the headers of `CharacterDetail` and `StashDetail` ("Archived: …");
- the stash cards and the hidden-folder badge of `CharactersView`;
- the result rows and the selected card of `ItemsView`;
- the copies of `SetPanel` and `UniquePanel`.

`FolderIcon` (the closed folder, `viewBox 0 0 20 20`) is the single drawing of an archive folder. `FolderSidebar` also uses it for its archive entries (class `icon`).

## Header

(`App.vue`, `EF-ETAT-01`, `EF-ETAT-02`)

The header carries ⟳ (rescan), ⚙ (settings), ⓘ (about, `EF-ETAT-03`) and the "?" of the user guide.

The "?" is a link, not a button:

- `<a class="ghost" href="/user-guide.pdf" download="D2R-Save-Manager-user-guide.pdf">`;
- the browser downloads the PDF served with the front end (`frontend/public/user-guide.pdf`), without any script;
- its `title` and `aria-label` are `userGuide`: "User guide (PDF)", "Guide utilisateur (PDF, en anglais)", since the guide exists only in English.

`style.css` gives `a.ghost` the look of `button.ghost`: padding, radius, transparent frame, muted colour, framed on hover, gold focus outline.

## Buttons

| Kind | Style | Examples |
|---|---|---|
| a button that carries text | framed (`button` style of `style.css`; `small` for the compact version; `white-space: nowrap` for a short label next to a field) | "Select all" / "Unselect all", "Default message", "Cancel" of the dialog boxes and of the settings, "Reset filters" and the search examples of the Items tab |
| an icon-only button | the `ghost` class (transparent background and border) | ✎ / 🗑 of the folders and of the favourite lists, ★ / + of the favourites of a row, + of the item search, ▸ / ▾ of the favourites panel, ✕ to close (`ghost close`), ⟳, ? (a link styled as a ghost button), ⚙ and ⓘ of the header, I / II weapons of `CharacterLayout` |

The tests check that a text button does not have the `ghost` class.

## Error messages

(`ENF-06`)

- A single red is used for the text of an error: `--error` (`#ff6b5e`, contrast ≥ 5.7:1 on the panels) in `style.css`, applied by the global `.error-text` class.
- It is used by: failed rows of the histories, sheet read errors, invalid mule regex, git repository line in error.
- The "error" git badge and the "unreadable" status of the scans also use `var(--error)`.
- On a red background (the "backend unreachable" banner, error toasts), the text stays light: `#ffb3ab`, `#ffd5d0`.
- Do not redefine a local red for an error message.
- `--red` stays reserved for borders and the game's red ("Unidentified" in `ItemTooltip`).
- Warnings (the "folder not found" banner, the "partial" badge) stay yellow.

## User guide as a PDF

(`public/user-guide.pdf`)

The [user guide](../functional/user-guide.md) and its screenshots as an A4 PDF, served by Vite and by the backend at `/user-guide.pdf`, like any file of `public/`.

It is generated by `npm run user-guide:pdf` (`scripts/user-guide-pdf.mjs`):

1. Markdown → HTML, with the devDependency `marked` (MIT);
2. the screenshots are embedded as `data:` URIs;
3. the links to the other documents are turned into GitHub links;
4. a title page carries the version of `package.json`;
5. HTML → PDF, with headless Edge.

The PDF is committed. It is generated again whenever the guide or its screenshots change (see [development.md](../development/development.md#user-guide-as-a-pdf)).

## Skill icons

(`skillIcons.ts`, skill trees S5, 2026-12-15)

`skillIcon(skill)` gives the image of a skill from its identifier (the `skill` column of `skills.txt`, or the icon key of the API), lower-cased and without spaces. It returns `undefined` without an image.

The images:

- are `src/assets/skills/<key>.png` (`import.meta.glob`, embedded in the build);
- are the 240 game icons of the 30 skills of the 8 classes (Warlock included);
- come from [diablo2.io](https://diablo2.io/skills/) (`styles/zulu/theme/images/items/<site image>_graphic.png`, the site image name read on its skills page);
- are saved under the internal key, even when the displayed name differs:

  | Internal key | Displayed name |
  |---|---|
  | `wearwolf` | Werewolf |
  | `dopplezon` | Decoy |
  | `royalstrike` | Phoenix Strike |

- measure 100 × 100, or 112 × 112 for the Warlock (see `src/assets/skills/README.md`).

Used by `MercenaryCard` (variant skill) and the skill trees.

## Shared helpers

(duplicates reported by `groma lint`, 2026-12-15)

A function needed by several components lives in one module of `src/`, never copied into each component.

| Function | Module | What it does | Used by |
|---|---|---|---|
| `normalizeSearchText(s)` | `searchText.ts` | gives the text as the filters compare it: NFD, combining marks removed, lower case; spaces kept | the character filter of `CharactersView`, the item filters of `CharacterDetail` and `StashDetail` |
| `ownerLabel(owner)` | `ownerLabel.ts` | names an owner in the owner lists: its name, or `itemMove.archivedOwner` ("name (folder)") when it is archived | `ItemMoveDialog`, `OwnerPanel`, `BufferPanel` |
| `recordPlace(place)` | `ownerLabel.ts` (TASK-26 F8a, F9) | says where an item is, see below | `ItemSearchPicker` (its results), `FavouritesView` (each copy of an entry) |
| `recordOwner(place)` | `ownerLabel.ts` | the owner part of `recordPlace` alone | `recordPlace`, `FavouritesPanel` |
| `locationLabel(location, x)` | `ownerLabel.ts` (F9) | names a location key, see below | |
| `notFoundText(entry)` | `ownerLabel.ts` (F9) | the mention of a favourite without a copy, see below | |
| `startRecordDrag(event, record)` | `itemDrag.ts` | starts the drag of an `ItemRecord`: `startItemDrag` with its id, inventory size and equipment slots | `ItemGrid`, `EquipmentDoll`, which keep their own `drag` event |
| `recordIcon(record)` | `itemTypeIcons.ts` | gives the icon of an `ItemRecord`: `itemTypeIcon` with its code, category and image hints | `ItemGrid`, `EquipmentDoll` |

`recordPlace(place)`:

- `place` is an `ItemRecord` or the `lastSeen` of a favourite (`FavouriteLastSeen`, which has the same fields);
- it gives `ownerLabel` of its owner (`ownerName`, `folder`, `archived`), " · ", then `locationLabel(location, x)`: "Bob (Mules) · Inventory";
- `FavouritesPanel` shows the owner (`recordOwner`) and `locationLabel` of the first copy of a tile, or of its last place after `favourites.notFoundLastSeen`, on two lines.

`locationLabel(location, x)` names a location key on the front, in the interface language, so that a last place read from the favourites file follows the language:

| Key | Label |
|---|---|
| `stash-tab-N` | `stash.tabN` |
| another `stash-*` key | `stash.<rest>` |
| `equipped` | `group.equipped`, followed by " — " and the slot of `x`, named like the doll (`layout.slot.<key>` of `SLOTS`, `dollSlots.ts`) |
| `equipped`, slot of the second weapon set | the same, plus " (`layout.weaponSet` 2)": "Equipment — Right hand (Weapon set 2)" |
| `equipped`, slot number outside the game | `group.equipped` alone |
| any other key | `group.<key>` |

`notFoundText(entry)`:

- `favourites.notFoundLastSeen` ("Not found — last seen: {place}", `place` = `recordPlace(entry.lastSeen)`) when it has a last place;
- `favourites.notFound` otherwise.

## Global state

(`store.ts`)

The reactive `store`:

| Field | What it is |
|---|---|
| `status` | the last `GET /api/status` |
| `offline` | the backend is unreachable (error code `OFFLINE`) |
| `revision` | incremented by `changed()` after each change, so that the views read again; `changed()` also refreshes the status |
| `toasts` | the toasts shown |
| `navigate` | the sheet to open, set by `openOwner(ownerType, ownerId, itemId?)` |
| `openFavourites` | set by `openFavourites(itemId?)`, see [Favourite lists](#favourite-lists) |

| Function | What it does |
|---|---|
| `refreshStatus()` | reads the status and keeps its language in `localStorage` (`lang`) |
| `toast(text, kind, ms)` | shows a toast; `kind` is `ok`, `error` or `info`; 4.5 s by default |
| `toastError(e)` | shows an error toast (7 s) |
| `muleRegex()` / `isMule(name)` | the mule pattern of the status, case-insensitive, cached while the setting does not change; `null` when blank or invalid |
| `qualityClass(quality, runeword)` | the `q-*` class of a name |

The polling of the status is in `App.vue`: every 10 s, every 2 s while the game runs.

## REST client

(`api.ts`)

`api` has one function per route, through `request`.

### Routes of the restore

(routes of `/api/backup/copies`, see the Backlog task TASK-14)

| Function | Answer |
|---|---|
| `backupCopies()` | `BackupCopy[]` `{ day, date, characterCount }`, newest first |
| `backupCharacters(day)` | the `CharacterInfo[]` of that copy |
| `backupCharacter(day, folder, name)` | the `CharacterDetail` of a character of the copy |
| `restoreCharacter(day, folder, name)` | POST `{ folder, name }`; `RestoreResult` `{ name, folder, replaced, setAside, files }` |

`day`, `folder` and `name` are encoded with `encodeURIComponent`.

### Routes of the favourite lists

(routes of `/api/favourites`, TASK-26)

| Function | Argument |
|---|---|
| `favourites()` | |
| `createFavouriteList(name)` | |
| `renameFavouriteList(name, newName)` | |
| `deleteFavouriteList(name)` | |
| `addFavourite(list, itemId)` | the `ItemRecord.id` |
| `removeFavourite(list, id)` | the game identifier `FavouriteItem.id` |
| `favouritesToBuffer(list)` | |

- Each of the first six answers the whole `FavouritesView`: `{ lists: FavouriteList[] }`, a `FavouriteList` being `{ name, entries: FavouriteItem[] }`.
- A `FavouriteItem` carries, besides its snapshot and its `copies`, `lastSeen: FavouriteLastSeen | null` (TASK-26 B7, F9):
  - its fields are `ownerType`, `ownerId`, `ownerName`, `folder`, `archived`, `location`, `x`, `y`;
  - it is where the last scan that found it saw its first copy;
  - null until a scan finds it.
- `favouritesToBuffer(list)` answers `FavouritesBufferResult`: `favourites`, `buffer`, and the names `added`, `alreadyInBuffer`, `notFound`, `firstCopyOnly`.
- The list names are encoded with `encodeURIComponent`.

### Errors

Every error of the backend, application and HTTP layer alike, has the body `ApiErrorBody` `{ code, message, timestamp }`. `code` is an `ApiErrorCode`, one of the values of [api.md](api.md).

| Case | `ApiError` built by `request` |
|---|---|
| an error body of the backend | `status`, `code`, and `message` shown as is, already in the interface language |
| a body that is not JSON, or JSON without a text `code` and `message` (answer of an intermediary) | the code `ERROR` and the translated text `httpError` (`Error 502` / `Erreur 502`) |
| an unreachable backend | the status 0, the code `OFFLINE` and the text `offline` |

### Dates

- Dates written as text by the API (`startedAt` of the histories, `timestamp` of the errors) have the type `ApiInstant`: RFC 3339 UTC with three fraction digits, `2026-01-01T10:15:30.120Z`. They are read by `instantMs` (`Date.parse`).
- The other dates (`scannedAt`, `nextScanAt`, `nextDailyAt`, `nextGameAt`, `lastModified`) are numbers of milliseconds.

## i18n

(`EF-LANG-01`)

### Two functions

| Function | Language | Used for |
|---|---|---|
| `t(key, params)` | interface | site texts |
| `tItem(key, params)` | item | the labels of an item's sheet (`ItemTooltip`); the texts of the Skills tab (see [Skills](#skills)) |

Every key must exist in every language.

### One file per language

`src/locales/<code>.ts`, like `backend/crates/d2r-core/translations/<code>.json` on the backend. It exports by default a `LanguageDef` (`i18n.ts`):

| Field | What it is |
|---|---|
| `name` | the name of the language, written in that language (`English`, `Français`); offered by the two lists of `SettingsDialog` |
| `locale` | used for numbers and dates (`en-US`, `fr-FR`) |
| `messages` | the dictionary |
| `searchExamples` | the clickable search examples of the Items tab |
| `byteUnits` | the size units of `formatBytes` (`B`… / `o`, `Ko`…) |

The units of `formatDuration` are the keys `duration.ms` and `duration.s`.

### Checks

- `locales/en.ts` is the reference: its keys define the `Key` type.
- Every other language types its dictionary `Record<Key, string>`, so that `vue-tsc` rejects a missing or extra key.
- `i18n.test.ts` (`liste des langues`) checks at run time that every language has the same keys as English, no empty text, and the same `{param}` placeholders.

### Single list

`LANGUAGES` in `i18n.ts` (`{ en, fr }`, in the order of the settings lists) is the only list of the languages. Everything derives from it:

- the `Lang` type, also used by `Status` / `Settings` in `api.ts` and by `SettingsDialog`;
- the dictionaries;
- the locale;
- the search examples;
- the units;
- the `<option>`s of the two language lists of the settings (`v-for`).

Nothing else in the front end depends on the language:

- the status icons come from `DescribedItem.badges`;
- the class abbreviation is the start of the class name sent by the backend (2026-12-17);
- a language code that is not in the list falls back to English, for the interface and for the items.

### Adding a language

1. Copy `locales/fr.ts` to `locales/<code>.ts` and translate it: name, locale, messages, examples, units.
2. Add `<code>` to `LANGUAGES`.
3. The backend needs its own changes too (`Language` variant, translation file, a column of the game string tables), since it only accepts `en` / `fr` in its settings (`language`, `itemLanguage`, see [configuration.md](configuration.md)).

The whole procedure, step by step: [new-language.md](../procedures/new-language.md).

### Writing texts

- There is no plural rule in `t()`. The singular has its own key, suffixed `One` (`chars.spaceBadgeOne`, `badge.socketCountOne`, `badge.socketsFilledOne`), chosen by the caller when the number is 1.
- So the sockets tooltip (`badge.sockets`, "{total} ({used})") assembles the number of sockets and the number of filled sockets, each agreed separately.
- No visible text is written directly in a component, badges and `title` included: everything goes through `t()`.

### Character status badges

They use the French terms of the game (`ui.json`, a string table of the game embedded in `d2r-core`):

| Key | English | French | Where |
|---|---|---|---|
| `hardcore` | "Hardcore" | "Extrême" | sheet header |
| `hardcoreShort` | "HC" | "Extrême" | cards of `CharactersView`; the game has no French abbreviation, so the full word is kept |
| `ladder` | "Ladder" | "Tournoi" | |
| `rotw` | "RotW" | "RotW" | proper name, identical in both languages |
| `rotwTitle` | "Reign of the Warlock" | "Reign of the Warlock" | the tooltip of `rotw`; the game does not translate it either |

### Untranslated texts

Only these remain untranslated:

- the language names of the settings (`LanguageDef.name`, each written in its own language);
- two placeholders that are sample values, not text: the backup folder `D:\D2R Backups` and the mule regular expression `^(Mule|Toto)`.

### Search examples

The clickable search examples (`searchExamples` of the language) follow the item language. The first one finds the unique Harlequin Crest: `harlequin` in English and `arlequin` in French (its French game name is "Cimier arlequin").
