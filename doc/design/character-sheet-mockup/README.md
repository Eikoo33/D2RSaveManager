# Mockup of the character sheet and of the shared stash sheet

Only this text is kept here. The pages and the pictures of the mockup are in the Git history, at the tag `1.10`. This command brings them back:

```bash
git restore --source=1.10 -- doc/design/character-sheet-mockup ':!doc/design/character-sheet-mockup/README.md'
```

The pages also need the folder `characters-tab-mockup`, for their fonts. Bring it back the same way.

This is the mockup of the character sheet and of the shared stash sheet in the graphic base of mockup E. The review of the sheets produced it (Backlog task TASK-127). It is the model of their new layout (Backlog task TASK-131).

This mockup complements the [mockup of the Characters tab](../characters-tab-mockup/README.md). Mockup E settles the header of the sheet, the floating item card and the Overview of a mule. This mockup draws the sub-tabs of the sheet.

## What it shows

| Screen | What the mockup draws |
|---|---|
| Overview of a played character | the filter, the weapon set, the help line of the marks, and the grids |
| Character | the statistics and the sources of a value |
| Mercenary | the whole sub-tab |
| Skills | the three trees side by side with the names of the skills, and the detail of a skill in a side window |
| Quests and Waypoints | the quests, then the waypoints |
| Items | the list of the items, the card of one item, and the foot with "Archive to…". The card is the column of the [mockup of the Items tab](../items-tab-mockup/README.md), beside the list. The row of the item shown has a gold highlight. The tick box of a row shows only while the pointer is on it, with the keyboard focus, or once ticked |
| Overview of an archived character | its folder is open in the left menu. A light gold badge names the folder. The main button "Back to active characters" puts it back in play |
| sheet of an archived mule | the marks Mule and "Archived in Retired" side by side, the button "Back to active characters", the three sub-tabs of a mule and its free room |
| sheet of a character in a dated backup | the day of the backup, the mark Read only and the button Restore |
| sheet of the shared stash | sub-tabs as for a character, and a filter that dims the grids |

## What is invented

- The whole Mercenary page is invented. No screenshot of this sub-tab exists.
- The other values are illustrative. They do not come from a save.

The names of the waypoints and the arrows of the skill trees are not invented. The application already shows both, from the game data.

## Decisions

The decisions on this mockup are in the notes of Backlog task TASK-127. Backlog task TASK-131 applies them.

The mockup differs from the decisions on four points:

| Subject | The mockup | The decision |
|---|---|---|
| sub-tab shown | nothing says it | the sub-tab is not remembered from one character to the next |
| "Archive to…" | a fixed foot on the Items page | the action bar of the Overview sub-tab |
| legend of Quests and Waypoints | one legend for both views | the legend changes with the view shown |
| sheet of the shared stash | a column that chooses the shared stash | the column is removed, because a game mode has one shared stash |

## What the application does differently

The application follows the mockup, except on these points of the character sheet:

| Subject | The mockup | The application |
|---|---|---|
| help sentences | the one of the Character page explains the colours | the legend of the tab explains them. The sentence only says what a click does |
| scroll of the Items page at 1100 px | the whole sheet | the list and the card, each apart |
| place of the weapon set | three places | always at the right end of the bar under the tabs |
| marks explained on the Overview | two | the four marks of a tile |
| rows of the Items page | the tick box, the name, the place | also the status icons with their words in a wide window, the buffer button and the star |
| line between the rows of the Items page | `#221e19` | the ordinary border colour, `--border`, as in the general Items tab |
| auras of the mercenary | in the page, under its card | in a side window |
| waypoints counted per difficulty | a box in the side window | no box. The choice of the view gives the total |
| tabs in French at 1100 px | not drawn | on two lines |
| side window of the Skills page at 1440 px | at the right of the trees | under the trees, which are wider. It is at the right in a window of about 1580 px |
| composition of the level of a skill | in the side window | also in a bubble under the pointer |
| Quests page at 1440 px | two columns of acts, small rows | one column, rows of 40 px. The sheet scrolls |
| Character page at 1440 px | three blocks on one line | two rows, the doll at its full size |

It also differs from the mockup on these points of the sheet of the shared stash:

| Subject | The mockup | The application |
|---|---|---|
| ✕ of the sheet | in the top right corner | none. Another location leaves the sheet |
| legend of the Overview | not drawn | under the filter. It holds the marks of a tile and the help sentence |
| card of an item on the Overview | not drawn | a floating card, as on the character sheet |
| size of the cells at 1440 px | 23 px, all the grids in view | 34 px. The sheet scrolls |
| free cells | not drawn | above the grids, and in the title of each one |

The visual design of the application is in [ui-design-character-sheet.md](../../technical/ui-design-character-sheet.md).

## Wide screens

The page grows with the window, by the steps of the [shared base](../common/README.md#wide-screens).
