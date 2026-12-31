# Front end (Vue)

[← Index](../../llm.md)

Behaviour of the web application (`frontend/src/`): its components, its global state and its conventions.

| Topic | Where |
|---|---|
| what the user must be able to do, without the component detail | [functional specification](../functional/functional-specification.md) |
| visual design (palette, outlines, buttons, layout, patterns) | [ui-design.md](ui-design.md) |
| front-end tests (Vitest, `src/**/*.test.ts`, coverage gate) | [testing.md](../development/testing.md) |

## Contents

- [Characters tab](#characters-tab)
- [Character sheet](#character-sheet)
- [Selection of the items to move](#selection-of-the-items-to-move)
- ["Move to…" window](#move-to-window)
- [Transfer tab](#transfer-tab)
- [Carry-limit warnings](#carry-limit-warnings)
- [Tooltips of the item move buttons](#tooltips-of-the-item-move-buttons)
- [Compact items and duplicated identifiers](#compact-items-and-duplicated-identifiers)
- [Character present in several folders](#character-present-in-several-folders)
- [Move buffer](#move-buffer)
- [Favourite lists](#favourite-lists)
- [Spare copies](#spare-copies)
- [Shared stash](#shared-stash)
- [Items tab](#items-tab)
- [Collection tab](#collection-tab)
- [Backups tab](#backups-tab)
- [Restore window of the Backups tab](#restore-window-of-the-backups-tab)
- [Settings window of the Backups tab](#settings-window-of-the-backups-tab)
- [Scans tab](#scans-tab)
- [History of the Backups and Scans tabs](#history-of-the-backups-and-scans-tabs)
- [Settings](#settings)
- [About](#about)
- [New version](#new-version)
- [Navigation](#navigation)
- [Views loaded on demand](#views-loaded-on-demand)
- [Archive badges](#archive-badges)
- [Header](#header)
- [Buttons](#buttons)
- [Error messages](#error-messages)
- [Folders of the components](#folders-of-the-components)
- [Shared components](#shared-components)
- [Global styles](#global-styles)
- [Application icon](#application-icon)
- [User guide as a PDF](#user-guide-as-a-pdf)
- [Skill icons](#skill-icons)
- [Shared helpers](#shared-helpers)
- [Global state](#global-state)
- [REST client](#rest-client)
- [i18n](#i18n)
- [Page of the overlay](#page-of-the-overlay)

## Characters tab

([`EF-PERS-01`](../functional/functional-specification.md#ef-pers-01) to [`EF-PERS-04`](../functional/functional-specification.md#ef-pers-04), [`EF-PERS-07`](../functional/functional-specification.md#ef-pers-07), [`EF-PERS-13`](../functional/functional-specification.md#ef-pers-13), [`EF-COF-01`](../functional/functional-specification.md#ef-cof-01), [`EF-ARC-02`](../functional/functional-specification.md#ef-arc-02))

### Columns of the Characters tab

`CharactersView` is a grid (`.layout`) of two or three windows. `opened` is the character whose sheet is open. When a character sheet is open, `.layout` has the class `has-drawer`.

| State | List | Characters drawn by |
|---|---|---|
| no sheet | the rest of the width, in a `.grid` of cards | `CharacterCard` |
| a character sheet open | a `.rows` block, `--list-width` wide: 264 px, or 236 px in a window of 1300 px or less | `CharacterRow` |
| the Shared stash location | none: `main.main.window` holds `StashDetail`, over the rest of the width | none |

- The left-hand menu is 240 px wide in every state.
- `stash` is the shared stash shown. It is the first one of `api.stashes()`. A game mode has one at most.
- Without a shared stash, the window holds its title `stash.section` and a text: `loading`, `noSaveInMode` or `stash.none`.
- `focus` is the item that another screen asks for. A change of location clears it.
- One `<component :is>` draws the card or the row. Both get the same `character` and `selected`, the same events and the same default slot. Only the row gets `open`.
- `.layout` has the height of the tab. Each window scrolls inside its frame.
- `aside.drawer` is in a `<Transition name="slide">`. This transition animates the opening only. Its `@leave` hook calls `done` at once. Vue then removes the sheet in the render that brings the cards back.

### Reading of the lists

`load` of `CharactersView` reads the folders, the characters and the shared stashes together. It runs when the tab opens for the first time, then at each change of `store.revision`. The tab is in the `KeepAlive`, so opening it again reads nothing. The readings are numbered, because two of them can cross:

| Case | What happens |
|---|---|
| a reading succeeds | its lists show, unless a later reading has already given its own (`shownReading`) |
| a reading fails after a later one has succeeded | nothing |
| a reading fails, and no later one has succeeded | an error toast. The lists shown stay |

`loading` is true while a reading runs and no list has been read yet. "Loading…" then shows. If every reading has failed, "Loading…" shows again at the next one.

With a room search, "Loading…" also shows while the first counts are read (`spaceLoading`).

In the other cases, an empty list shows one of these texts:

| View | Text |
|---|---|
| the Shared stash location | `noSaveInMode`, or `stash.none` |
| the list of characters, with a room search, when no mule has room | `chars.spaceNone` |
| the list of characters, with a room search, when the filter by name hides the mules that have room | `chars.noMatch` |
| the list of characters, filtered by name or by class, or limited to the played characters or to the mules | `chars.noMatch` |
| the list of characters, without any of these | `noSaveInMode`, or `chars.empty` |

The text stays while the lists are read again. In an archive folder, without a filter by name or by class, `chars.dropHint` follows the text.

### Escape and the character sheet

([`EF-PERS-05`](../functional/functional-specification.md#ef-pers-05))

A first Escape closes everything open in the sheet. The next one closes the sheet. Before both, Escape empties a search field that has the focus and holds a text.

```mermaid
flowchart TD
  key["Escape"] --> above{"another window, a menu or a list open?"}
  above -- yes --> other["it uses the key, or nothing closes under it"]
  above -- no --> field{"focus in a search field that holds a text?"}
  field -- yes --> empties["emptiesSearch empties the field, nothing closes"]
  field -- no --> opened{"a card or a pinned detail shown in the sheet?"}
  opened -- yes --> all["closeOpened: all of them close, no item is selected"]
  opened -- no --> which{"which sheet?"}
  which -- character --> sheet["CharactersView: opened = null"]
  which -- "shared stash" --> stays["the sheet stays"]
  which -- backup --> window["PopWindow emits close: BackupSheet closes"]
```

**The search field first.** `inFilledSearch(target)` of `escape.ts` tells whether the target of the key is an `input type="search"` that holds a text. When it is one, `emptiesSearch(event)` of `escape.ts` does this:

1. It empties the field.
2. It sends an `input` event from the field, so `v-model` follows.
3. It prevents the default action of the key.

Some browsers empty the field themselves. Others do not. With these steps, the result is the same in all of them.

Two functions call `emptiesSearch`. When it empties the field, they close nothing:

- `useFloatingCards` also stops the event. So the window of a backup and the sheet stay open.
- `useTabEscape` does not call `close`.

When the field is empty, Escape closes the cards at once.

**What is open in the sheet.** One listener of [`useFloatingCards`](#several-floating-cards-usefloatingcards) hears the key for the sheet. It calls `closeOpened` of `useSheetCards`, for `CharacterDetail` and for `StashDetail`. `closeOpened` works in this order:

1. It reads the parts of the sheet that are open.
2. It closes the front card with `closeFront`, when the tab draws floating cards. The tile of its item takes the focus.
3. It closes the parts read in step 1.
4. It empties `cards`, pinned cards included. So `selected` reads `null`.
5. It gives the focus to the window that holds the sheet, when the focus has left this window. Without this step, the window would not hear the next key.

When the tab shows nothing to close, `closeOpened` returns false. The event then goes on.

A part is a component of the sheet that can be open beside the floating cards. Two functions of `escape.ts` link it to the sheet:

| Function | Called by | What it does |
|---|---|---|
| `provideSheetParts()` | `useSheetCards` | returns a function that lists the open parts of the sheet |
| `useSheetPart({ isOpen, close })` | `SheetItems` (docked card), `SourcedValue` (pinned detail) | gives a part to the sheet, until the component leaves the page |

**The sheet itself.** `CharactersView` calls `useTabEscape` of `escape.ts`. It passes a function that sets `opened` to null, like the event `close` of the sheet. `useTabEscape(close)` listens to `keydown` on `window`. The other listeners are on an element of the page or on `document`. So `useTabEscape` hears the key last, whatever the order in which the components are mounted. `ItemsView` uses it too, for its [docked card](#keyboard).

`useTabEscape` does not call `close` in these cases:

| Case | How `useTabEscape` knows it |
|---|---|
| the key has just closed something else | the code that used the key marks the event (next table) |
| a menu has the focus | `floatingAround(target)` of `escape.ts` finds it |
| a window is open, but the focus is out of it | `openWindows()` of `escape.ts` finds an element `[aria-modal]` in the page |
| the focus is in a search field that holds a text | `inFilledSearch(target)` of `escape.ts` finds it |

The code that uses the key can mark the event in two ways:

- it stops the event, so `useTabEscape` does not hear the key;
- it prevents the default action, so `useTabEscape` reads `defaultPrevented` as true.

| What has just closed | Code that used the key | Mark |
|---|---|---|
| everything open in a sheet | `useFloatingCards`, with `closeOpened` | stops the event |
| a floating card of another page | `useFloatingCards` | stops the event |
| nothing: the key empties a search field, on a page with floating cards | `useFloatingCards`, with `emptiesSearch` | prevents the default action and stops the event |
| a menu of the favourite lists that has the focus | `FavouriteListMenu` | stops the event |
| the menu of a skill of the character sheet that has the focus | `SkillMenu` | stops the event |
| a menu that does not have the focus | `useDropdown` | prevents the default action and stops the event |
| the menu of the export that has the focus | `ExportMenu` | none: `floatingAround` finds the menu |
| a window | `PopWindow` | prevents the default action |
| a window inside another window (`nested`) | `PopWindow` | prevents the default action and stops the event |
| the list of the item sizes that has the focus | `SizeSelect` | prevents the default action |
| the list of the item sizes that does not have the focus | `useDropdown` | prevents the default action and stops the event |

Three functions of `escape.ts` tell what goes first:

| Function | What it gives | Used by |
|---|---|---|
| `openWindows()` | the windows open in the page (`[aria-modal]`), with or without the focus | `useTabEscape`, `useDropdown`, `useFloatingCards` |
| `floatingAround(target)` | the window or the floating element (`.floats`) that holds the target of the key | `useTabEscape`, `useDropdown`, `useFloatingCards` |
| `inFilledSearch(target)` | true when the target is a search field that holds a text | `emptiesSearch`, which `useTabEscape` and `useFloatingCards` call |

Nothing under an open window closes. `floatingAround` ignores a toast. A toast has the class `.floats` too, but it has no use for Escape.

- **Sheet of a backup.** `PopWindow` holds this sheet and closes on Escape. So `useFloatingCards` listens on the dialog of this window, not on `document`. It hears the key before `PopWindow`. It stops the event when it closes something. It also stops the event when it empties a search field. In both cases, the window stays open.
- **Sheet of the shared stash.** `StashDetail` depends on `folder`, not on `opened`. So `useTabEscape` changes nothing there. `closeOpened` closes the cards, as on the other sheets.
- A new component that closes something with Escape in this tab must stop the event or prevent its default action.
- A component inside a sheet can also have something to close, like the pinned detail of a value. It calls `useSheetPart` and does not listen to the key. The sheet then closes it with the item cards.
- The tab is kept alive behind the others (`KeepAlive`). It listens to the key only while it is shown.
- When the sheet closes, the focus does not move, as with ✕. The cards and the rows of the characters cannot take the focus.

### Toolbar of the list

| Control | State | Label |
|---|---|---|
| filter by name (`input type="search"`), read by `nameFilter` (see [Shared helpers](#shared-helpers)) | `filter` | its placeholder `chars.filter` |
| list of the classes | `classFilter`, -1 for all | its `title` `chars.classFilter` |
| `SizeSelect`, see [Room search on mules](#room-search-on-mules) | `spaceSize` | `chars.spaceLabel` ("Free space" / « Place libre ») above it |
| sort list | `sort`: `name`, `level` or `date` | `chars.sort` ("Sort" / « Trier ») above it |

- A control with a label above it is a `.form-field`: a one-column grid, with its `.field-label`. Its column follows its longest value, so no value is cut.
- With a sheet open, the name and the class take one line each. The two labelled controls share the next line. In a window of 1300 px or less, they have tighter paddings.

### Left-hand menu

The left-hand menu lists:

- Active characters, with the Played characters / Mules views;
- Shared stash;
- the archive folders.

The ✕ of an archive folder is disabled in two cases. Its `title` says which:

| Case | `title` |
|---|---|
| the folder lists characters (`characterCount > 0`) | "Only an empty folder can be deleted" |
| the folder holds saves of other game modes only (`FolderInfo.holdsOtherModes`, [`RG-MOD-06`](../functional/functional-specification.md#rg-mod-06)) | `folder.deleteOtherModes`, "This folder holds saves of other game modes" |

It collapses. It scrolls on its own when there are many folders, so the page does not grow. Characters can be dropped onto it by drag and drop.

### Character card (`CharacterCard`)

`CharacterCard` is the card of one character. `CharactersView` uses it while no character sheet is open.

| Prop or event | What it is |
|---|---|
| prop `character` | the character shown (`CharacterInfo`) |
| prop `selected` | the card is ticked |
| event `click` | click on the card |
| event `toggle` | click on the checkbox, which does not reach the card |
| event `dragstart` | start of a drag |
| default slot | placed after the Mule badge; receives the `.badge.space` free-space badge of `CharactersView` |

- The parent decides what the events do.
- The card is always a `.hover-check-host` with a selection checkbox. It is always `draggable="true"`.
- A hardcore character carries a `HardcoreBanner` in the top right corner of its card ([`EF-MOD-04`](../functional/functional-specification.md#ef-mod-04)), see [Hardcore banner](#hardcore-banner). On such a card the checkbox stands to the left of the banner.

### Content of the cards

A character card carries:

1. the class portrait (`.portrait`), over the whole height of the card:
   - the bar on its left edge is in the class colour. `classColor` of `classIcons.ts` gives one colour per class id, and gold for an unknown class;
   - without an image, the portrait shows the first two letters of the class name;
2. the name in the class colour (`.name`). The class `character-name` gives it the display font;
3. a line `.tags`: the class (`.class`), then the `.badge` pills, in this order:

   | Badge | Shown when |
   |---|---|
   | **Mule** (`mule.badge`) | the name matches the mule pattern (`isMule`) |
   | the default slot | the parent fills it (free space of a mule) |
   | Dead (`dead`, class `dead`) | the character is hardcore and dead |
   | Ladder (`ladder`) | the character is a ladder character |
   | "⚠ partial read" (`partial`, class `warn`, `title` the error) | the save was read with an error (`error`) |
   | `HomonymBadge` | the character is also in other folders (`homonymFolders`), see [Character present in several folders](#character-present-in-several-folders) |

4. the number of items (`.items`, `count.items` chosen by `tCount`), in plain text;
5. the date of the save (`.date`).

**Level.** The level (`.level`, `chars.level`) is drawn on the portrait.

- In the page, the level comes after the class. A screen reader reads the name, the class, then the level.
- The image of the portrait has an empty `alt`, because the class is written beside it. Its `title` names the class.
- The number of the level is larger than its word. `levelText` cuts the translated text around the number. The word can then come before or after the number.

**Kind of game.** The card has no mark of *Reign of the Warlock*. The header of the application names the mode shown.

A hardcore character has no HC badge: its `HardcoreBanner` shows it, see [Character card](#character-card-charactercard).

The title of `CharacterDetail` uses the same class colour.

**Long name.** A long name is written smaller, to keep one line. The card and the row share this rule:

1. `nameSize(name)` of `characterName.ts` gives a class by the length of the name: `long` from 12 characters, `longest` from 14. A name of the game has 15 characters at most.
2. `.character-name` of `style.css` reads the size of each step in a variable: `--name`, `--name-long`, `--name-longest`.
3. `CharacterCard` and `CharacterRow` set these variables. Two places give smaller values:
   - a hardcore card, for `long` and `longest`, because its banner takes room;
   - a row in the list of 236 px, for `longest` only (container query `character-row`, under 210 px).

Nothing measures the text in JavaScript. A name is never cut. A name that still does not fit wraps (`overflow-wrap: anywhere`). The card or the row then grows. The sizes are in [ui-design.md](ui-design.md#columns-of-the-characters-tab).

### Character row (`CharacterRow`)

`CharacterRow` is the row of one character in a narrow list. Two views use it:

- `CharactersView`, for the list beside an open character sheet;
- the Restore window of the Backups tab, for the characters of a backup (see [Characters of a backup](#characters-of-a-backup)).

It is an `article.character-row.hover-check-host`. From left to right:

1. the class portrait (`.portrait`), over the whole height of the row, with a bar in the class colour (`classColor`):
   - its `title` is the class name;
   - without an image, the portrait shows the first two letters of the class name;
2. the texts (`.texts`), on two lines:
   - the name in the class colour (`.name`), in the display font (`character-name`). Its `title` repeats it;
   - the line `.second`: the class and the level (`.class`, `chars.level`), the alert marks, then the default slot. `CharactersView` puts the free spots of a mule in this slot. What does not fit goes on one more line;
3. the checkbox (`label.check.hover-check`).

Each alert mark is a `.badge` with `role="img"`, a `title` and an `aria-label`:

| Mark | Shown when |
|---|---|
| ☠ (`.dead`, "Dead", key `dead`) | the character is hardcore and dead |
| ⚠ (`.warn`, `detail.partial`) | the save was only partly read (`character.error`) |
| `HomonymBadge` with `compact` | the character is also in other folders (`homonymFolders`) |

| Prop or event | What it is |
|---|---|
| prop `character` | the character shown (`CharacterInfo`) |
| prop `selected` | the row is ticked |
| prop `open` | the row is the one whose sheet is open: a gold frame |
| event `click` | click on the row |
| event `toggle` | click on the checkbox, which does not reach the row |
| event `dragstart` | start of a drag |

- The parent decides what the events do, as for the card.
- The row is `draggable="true"` by default. A parent that gives `draggable="false"` replaces it.
- The other states of a character have no mark on the row. Mule and Ladder are on the card and on the sheet. "Archived" is on the sheet only.

### Multiple selection

Checkboxes select several characters (`selection`). The cards and the rows follow the same rules. In the tables below, "card" stands for both.

| Action | Effect |
|---|---|
| hover a card, or reach its checkbox with Tab | its checkbox shows (the card is a `.hover-check-host`, its `label.check` a `.hover-check`) |
| at least one card ticked | the `.grid-wrap` of the characters gets `.checking`; the `.selection-bar` shows, with the counter and `MoveMenu` |
| click on a card with Ctrl | `toggle` (through `onCardClick`) |
| click on a card with Shift | `toggle`, extending the range |
| plain click on a card | `openCharacter` |

The toolbar always carries two buttons, gathered in `.select-actions` so that line wrapping never separates them:

| Button | Function | Disabled when |
|---|---|---|
| "Select all" | `selectAll()`: ticks the cards of `ordered`, so the filters are respected | everything is already selected, or the list is empty |
| "Unselect all" | `unselectAll()` | the selection is empty |

- Each one is a [`SelectAllButton`](#selectallbutton). It is a `small` button, with a decorative SVG icon before its label (ticked box / empty box, `aria-hidden`). Look: [ui-design.md, Rules](ui-design.md#rules) (framed text button, decorative icon).
- They have the height of the neighbouring drop-down lists, with the label on a single line (`white-space: nowrap`).
- When a sheet is open, `.select-actions` takes its own line under the filters, left-aligned. The two buttons have tighter paddings. They wrap one under the other when their labels are too long.

### Room search on mules

([`EF-MULE-04`](../functional/functional-specification.md#ef-mule-04))

The "Free space" list (`SizeSelect`, value `spaceSize`) keeps only the mules that have room for an item size. It is hidden in the Played characters view.

- `SizeSelect` is a home-made drop-down list (`role="listbox"`, keyboard-operable), because a native list cannot draw the shape of each size.
- Its first value is `chars.spaceAny` ("any" / « toutes »): no search.
- Its props `id` and `labelId` tie it to the label that its parent writes above it. `id` is the id of its button. The `for` of the label uses it. `labelId` is the id of the label. The name of the button is the label, then the value chosen (`aria-labelledby`).
- `useDropdown(root)` of `dropdown.ts` opens the list and closes it. A click elsewhere closes it too. `ExportMenu`, `FavouriteButtons`, `MoveSelectionBar`, `OverlayCardActions`, `CollectionProgressChart` and `SelectedSkillCard` also use `useDropdown`. `useDropdown` listens to the `mousedown` and the `keydown` of the page only while the list is open.
- Escape closes the list even when the list does not have the focus. `useDropdown` listens to the key on `document`, in the capture phase. So it hears the key before everything else. It then stops the event. It also prevents the default action. So a search field that has the focus keeps its text. It leaves the key alone in these cases:

  | Case | What closes |
  |---|---|
  | the focus is in the list itself | the list, by its own component |
  | a window above the list is open and has the focus | the window |
  | a window above the list is open and has lost the focus | nothing |
  | the focus is in another floating element: another menu, a card of the collection wall | this element, by its own code |

- A window that holds the list is not above it. Escape closes the list first.
- A toast does not listen to Escape. With the focus in a toast, Escape closes the list.
- `OverlayCardActions` uses `useDropdown` for the menu of the favourite lists, in the card of the overlay. Escape closes this menu. The key does not reach `OverlayApp`. So the overlay does not fold.
- When the list has the focus, `SizeSelect` closes it on Escape and prevents the default action of the key. The character sheet stays open, whether `SizeSelect` or `useDropdown` closes the list ([Escape and the character sheet](#escape-and-the-character-sheet)).
- For each mule of the current folder, `CharactersView` reads its sheet (`api.character`) and computes `freeSpace()` (`freeSpace.ts`: the free spots of the grids, for the sizes of `ITEM_SIZES`).
- The counts are kept per character (`spaceCounts`). When `store.revision` changes, the sheets are read again. The former counts stay shown until the answer.
- "Loading…" shows while the first counts of the mules shown are read (`spaceLoading`). It stops as soon as the list has a mule to show. The filter by name can hide a mule with room. "Loading…" then stays until the end of the reading, because this reading can still give another mule. A mule that a scan has just found leaves the list as it is. Once counted, the mule joins the list if it has room for the chosen size.
- Two readings can cross. This happens when the folder, the class filter or the size changes, or after a scan.
- The readings are numbered. `countedBy` keeps the number of the reading that gave the count of each mule. An older reading never replaces this count.
- When an older reading gives a mule with room, this mule shows at once, without "Loading…".
- `firstReadings` holds readings that still run. Each one started when none of its mules had a count. "Loading…" lasts while one of them reads a mule shown.
- A reading that succeeds removes itself and the older ones from `firstReadings`. A reading that fails only removes itself. So "No mule has room…" does not show while an older reading can still give the first counts.
- A reading that fails shows an error toast. The former counts stay. If there is no count and no other reading runs, "No mule has room…" shows.
- The list keeps only the mules where the size fits, sorted by decreasing number of spots. The chosen sort is disabled.
- Each mule kept gets a `.badge.space` badge, in the default slot of its card or of its row. The badge starts with the shape of the size. The i18n keys are `chars.space*`:

  | Drawn by | Text after the shape |
  |---|---|
  | `CharacterCard` | `chars.spaceBadge`: "{n} free spots" |
  | `CharacterRow` | the number alone (`formatNumber`) |

  Its `title` is `chars.spaceCount` in both cases.

## Character sheet

Described in [frontend-character-sheet.md](frontend-character-sheet.md#character-sheet).

## Selection of the items to move

Described in [frontend-item-move.md](frontend-item-move.md#selection-of-the-items-to-move).

## "Move to…" window

Described in [frontend-item-move.md](frontend-item-move.md#move-to-window).

## Transfer tab

Described in [frontend-item-move.md](frontend-item-move.md#transfer-tab).

## Carry-limit warnings

Described in [frontend-item-move.md](frontend-item-move.md#carry-limit-warnings).

## Tooltips of the item move buttons

Described in [frontend-item-move.md](frontend-item-move.md#tooltips-of-the-item-move-buttons).

## Compact items and duplicated identifiers

Described in [frontend-item-move.md](frontend-item-move.md#compact-items-and-duplicated-identifiers).

## Character present in several folders

(Backlog task TASK-50, [`RG-ARC-06`](../functional/functional-specification.md#rg-arc-06))

`CharacterInfo.homonymFolders` lists the other folders that hold a character of the same name. `''` stands for the active characters.

`HomonymBadge` (prop `folders`) shows "⧉ {n} copies" (`badge.homonymCopies`, n = folders + 1). With its prop `compact`, it shows the sign ⧉ alone. Its tooltip and its `aria-label` stay the same.

- Its tooltip is `badge.homonymFolders`, "Also in: {folders}". The active characters are named by `activeCharacters`, and the folders are joined with ", ".
- `CharacterCard` places it last among its badges, after the partial badge.
- `CharacterRow` places it after the partial mark, with `compact`.
- `CharacterDetail` places it last of its header status badges. The line of badges shows even when it is the only one.
- Nothing is shown when the list is empty (characters of a backup).

## Move buffer

Described in [frontend-item-move.md](frontend-item-move.md#move-buffer).

## Favourite lists

Described in [frontend-item-move.md](frontend-item-move.md#favourite-lists).

## Spare copies

Described in [frontend-item-move.md](frontend-item-move.md#spare-copies).

## Shared stash

(`StashDetail`, [`EF-COF-02`](../functional/functional-specification.md#ef-cof-02) to [`EF-COF-05`](../functional/functional-specification.md#ef-cof-05))

`StashDetail` is the sheet of a shared stash. It reads `api.stash` and keeps the state that its tabs share.

| Prop | What it is |
|---|---|
| `stash` | the `StashInfo` of the stash |
| `focus` | the item that another screen asks for |

The parent replaces `stash` on each scan. `StashDetail` then reads the sheet again.

### Header of the stash sheet

From top to bottom:

1. the name;
2. "N tabs · M items";
3. a `GoldLine` with `place="stash"`. Its amount is `StashInfo.gold`, the total gold of the tabs. See [Gold line](#gold-line-goldline);
4. `p.partial` (`detail.partial`), only when the stash was read with an error (`StashInfo.error`);
5. `.files`, the date of the last change (`detail.modified`). Its `title` is the name of the file.

### Tabs of the stash sheet

`tab` is the tab shown. The sheet opens on `overview`. It goes back to `overview` when it shows another stash.

| Tab | Shown when | Component | Items |
|---|---|---|---|
| `overview` | always | `StashOverview` | `listedItems`, and the hidden items |
| `items` | always | `SheetItems` | `listedItems` |
| `runes`, `gems`, `materials` | `StashInfo.materialsTab` | `StashStacks` | the stacks of the tab. `STACK_TABS` gives their location |

- `listedItems` holds the items of the normal tabs and those of an unknown place. It leaves out the items of the Runes, Gems and Materials tabs.
- Each tab shows its count once the stash is read. The Overview and the Items tab have the same count.
- Every tab shares `filter`, the text of the filter.
- The Overview and the Items tab share `selected`, the chosen item. `useSheetCards` of `sheetCards.ts` gives it, as on the character sheet (see [Shared state of the tabs](frontend-character-sheet.md#shared-state-of-the-tabs)).
- `applyFocus` shows the item that another screen asks for:
  1. it empties the filter;
  2. it opens the tab of the stack of the item, or the Items tab;
  3. in the Items tab, it opens the group of the item with `forceOpen`. This opening is not remembered;
  4. in the Items tab, it then selects the item and scrolls to its row.

### Overview of the stash (`StashOverview`)

From top to bottom:

1. the filter. Beside it, `p.help-line` gives its result (`stash.found`, `detail.noItems`);
2. `LayoutLegend` with `no-wearer`;
3. all the grids together, in [`StashGrids`](frontend-item-move.md#grids-of-a-shared-stash-stashgrids) without `movable`.

How it works:

- `leftOut` of `itemMatch.ts` gives the tiles to dim. The filter also dims the hidden items. It never counts them.
- The panel is the query container (`container-type: inline-size`) that sizes the cells of the grids.
- `StashDetail` draws the floating cards over the tab, in `.item-cards`. The character sheet does the same. See [Several floating cards](#several-floating-cards-usefloatingcards).

### Items tab of the stash

It is the `SheetItems` of the character sheet, with two more props:

| Prop | Value | Effect |
|---|---|---|
| `places` | the places that hold items | they are the groups of the list |
| `quantities` | true | the quantity `×N` of a stack follows its name |

- The name of a group is the `locationLabel` that the API sends.
- The normal tabs of the stash come first, by number. The unknown places come after them (TASK-54).
- No group is collapsed by default. `localStorage` keeps the state of the groups, under the key `d2r.collapsedGroups.stash`. The character sheet has other keys.
- A search expands every group.
- The browser may still hold the key `stashLayout`. Nothing reads it.
- Both sheets use `useCollapsedGroups` of `collapsedGroups.ts` for the collapsed groups. It handles the `localStorage` reading and writing, the groups opened by force, and the search.
- `setCollapsed` of `useCollapsedGroups` replaces every folded group at once. Only the wall of the collection uses it.

### Runes, Gems and Materials tabs (`StashStacks`)

`StashStacks` draws the stacks of one tab. A click does not select a stack.

| Function or list | What it does |
|---|---|
| `stackOrder` | gives the order of the stacks |
| `subgroupOf` | gives the sub-group of a stack |
| `MATERIALS` | lists the codes of the materials, by sub-group |

The total of the stacks shown is beside the filter (`stash.stackSummary`).

### Items and hidden items

`api.stash` returns `StashDetail { items, hiddenCells, hiddenItems }`.

- The list and the tab counts read `items` only.
- Each grid also draws the hidden items of its tab. They can be selected, and they have a card. A selected or picked hidden item survives a reread.
- `unservedCells` gives the hidden cells of a tab that have no served item. The grid draws them hatched and taken.

### Scrolling of the stash sheet

| Tab | What scrolls |
|---|---|
| Overview | the whole sheet (`section.detail.scroll`), when the grids do not fit in the window |
| Items | the list and the docked card, each apart |
| Runes, Gems, Materials | the list |

Outside the Overview, the body has the class `own-scroll`, as on the [character sheet](frontend-character-sheet.md#scrolling). The body has a minimum height. When the window is too low for it, the whole sheet scrolls.

## Items tab

([`EF-RECH-01`](../functional/functional-specification.md#ef-rech-01) to [`EF-RECH-10`](../functional/functional-specification.md#ef-rech-10), [`EF-OBJ-03`](../functional/functional-specification.md#ef-obj-03), [`EF-OBJ-04`](../functional/functional-specification.md#ef-obj-04))

### Parts of the tab

`ItemsView` holds the query, the results and the item chosen. The other files:

| File of `src/` | What it does |
|---|---|
| `components/items/ItemFilters.vue` | the "Search" window: the text, its help, its examples, the filters and the export |
| `components/items/ItemResultRow.vue` | a result: its row, then the column of its buttons |
| `components/items/itemRow.css` | the columns of a row. `ItemsView` (banner of a group) and `ItemResultRow` both load it in their scoped style |
| `itemFilters.ts` | the empty filters, and the values that the filters can take |
| `copyDifferences.ts` | the lines that differ between the copies of a group |

The two windows:

| Window | Title | Scrolls |
|---|---|---|
| `aside.filters-window.window.side` (`ItemFilters`) | `items.searchLabel`: "Search" / « Recherche » | `.filters`, between the search field and the export |
| `main.results.window` | `tab.items`: "Items" / « Objets » | `.list`, between the active filters and the foot |

In `main.results`, the list and the card of the chosen item stand side by side in `.card-beside` (see [Card beside a list](#card-beside-a-list-card-beside)).

`ItemFilters` keeps no value:

| Prop or event | Type | What it is |
|---|---|---|
| `filters` | `ItemFilterValues` | the values of the filters |
| `facets` | the `qualities`, `categories`, `codes` and `owners` of the last results, or null | the values found, null before the first results and after a new search that failed |
| `ownerName` | `string`, optional | the name of the chosen owner, which `ItemsView` keeps in `labels` |
| event `change` | `Partial<ItemFilterValues>` | the filter that changes, alone, with its new value |

While `facets` is null, the blocks Quality and Type are absent. The list of the owners only offers "All" and the chosen owner. The numbers of the other values would be those of another search. The active filters stay above the results, each with its ✕.

### Search and filters

- `NO_FILTER` of `itemFilters.ts` holds the empty value of every filter. It is the initial state of the query. "Reset filters" restores it. The type `ItemFilterValues` comes from it. The sort is not a filter, so it stays.
- The search runs 220 ms after the last keystroke, and at once after another change. Only the answer of the last request counts.
- The search field takes the focus when the tab opens. Its ✕ (`items.clearSearch`) shows only when the field holds a text. It empties the field and gives it the focus. The style hides the ✕ of the browser.
- The help (`items.help`) holds HTML. Each sign is in a `kbd`. Each rule is in a `span` that never breaks.
- An example button (`searchExamples` of the item language) replaces the text.
- The block All / Active / Archived is a [`ViewSelector`](#view-selector-viewselector) named `items.location`: "Saves" / « Sauvegardes ».
- For the Charms type (`SUB_TYPE_CATEGORY`, category `char`), the block Type also offers the sizes: Small, Large, Grand Charm (`code` parameter).
- A change of the type clears the size, in a single search.

**Values without item.** The API does not serve a value that no item has. So the front end reads the whole list of the values itself.

1. `useReferenceValues()` of `itemFilters.ts` sends two searches without text, of one item each. The first has no filter. The second is inside the category of the charms, because the API gives the sizes only there.
2. It sends them when the view opens, at each `store.revision` and when the item language changes. A failure keeps the values already read, without a message.
3. `withReference(reference, served)` gives every value of the reference, in the order of the reference. Each value has its number of items in the last results, or 0. The values that the reference does not know yet come after.
4. `sameValue(a, b)` compares two values. The key of a size joins the bases found, so `cm3` (grand charm) and `cm3,cs2` (with the Sunder Charm) are the same size.

| Chip | Class | Clickable |
|---|---|---|
| with items | | yes |
| at 0 | `zero` | no (`disabled`) |
| chosen | `on` | yes, even at 0, so that a click removes it |

The list of the owners offers the owners of the results. The chosen owner stays in the list even when the results do not hold it (`missingOwner`). It then has no number.

**"In the buffer only"** / « Dans le tampon uniquement » (`items.bufferedOnly`), under "Ethereal only":

- it is sent as `buffered=true`, only when checked, like `ethereal`;
- the server keeps only the items of the move buffer. The text and the other filters, the sort, the paging and the counts apply as usual;
- while it is checked, a change of the buffer reads the results again, in place ([Results read again](#results-read-again)). A change is an item put in or taken out (the `itemId`s of `moveBuffer.entries`);
- when it is not checked, a change of the buffer does nothing more.

### Results bar and foot

Above the list:

| Element | Content |
|---|---|
| `.toolbar` | the count, "searching…" while a new search or the next page waits for its answer, the sort |
| `.filter-strip` | the active filters, then the help line `items.listHelp` |

- The count joins two texts. `items.count` gives the items, the `total` of the answer. `items.rows` gives the rows, its `entryTotal`. A group is one row, open or not. Before the first answer, and after a new search that failed, it shows "… items".
- `activeFilters` lists the filters that have a value, in the order of the search window. Each one is a `li` of a `.chip-list`. It holds the name of the filter when its value needs it, then the value, then a ✕ (`button.ghost.remove`, `items.removeFilter`).
- The label of a chosen value comes from the results already read (`labels`). The last results may stop offering this value.
- "Reset filters" (`items.reset`) follows them. Without any filter, `items.noFilter` stands there.
- A ✕ or "Reset filters" leaves the page with its filter. So the list takes the focus, and the arrows keep working.

Under the list, `.results-foot` stays visible:

- `items.rowsShown` with the rows shown and `entryTotal`, once the first answer is there. After a new search that failed, the foot is empty;
- "Show more" (`items.more`) while rows remain. It loads the next page of 150 rows and adds it to the list. The next page also [loads by itself](#next-page-loaded-by-itself). The button serves the keyboard. It also serves to try again after a failure.

### Results read again

`readFrom(first)` of `ItemsView` reads the pages from `first` to the last one asked for (`askedPage`). It calls `api.items` once per page. Three functions call `readFrom`:

| Function | When | Pages read | "searching…" | Open groups |
|---|---|---|---|---|
| `search` | the user changes the text, a filter or the sort, or clicks "Retry" | the first one | shown | closed |
| `showMore` | "Show more", or the end of the list comes near | the next one, added to the list | shown | kept |
| `showMore`, rows `outdated` | "Show more", when `readAgain` has not succeeded yet | every page shown and the next one, in place of the list | shown | kept |
| `showMore`, text just typed | "Show more", during the 220 ms after a keystroke (`timer`) | the first one, through `search`, which cancels the wait | shown | closed |
| `readAgain` | `store.revision` changes, or the buffer changes under "In the buffer only" | every page shown | not shown | kept |
| `readAgain`, last search failed | the same, after a new search that failed | the first one | not shown | closed |

- With `readAgain`, the rows stay until the answer. Vue then updates them in place, by their keys. So the list keeps its scroll position.
- `readAgain` can start before the answer of a search or of "Show more". It then replaces that read, and reads the pages asked for. "searching…" stays until the answer of `readAgain`. If the replaced read was a new search (`newSearch`), the groups still close.
- The user can click "Show more" before the answer of `readAgain`. The rows shown are then `outdated`. So `showMore` reads every page again, with the next one.
- After a failure, the page asked for is forgotten. `askedPage` goes back to the last page shown, or to the first page when a new search failed. So the next `readAgain` adds no page.
- After a new search that failed, `dropResults` empties the results, the rows and the chosen item. It keeps the message in `failure`. The list then shows this message in `.error-text`, with `role="alert"`, and the button "Retry" (`items.retry`). No toast shows.
- "Retry" gives the focus to the list and calls `search`. The message is hidden while `search` waits for its answer. The message and "Retry" stay while `readAgain` waits for its answer. The next read that succeeds removes them.
- `readAgain` can fail after a new search that failed. `dropResults` then shows the new message, without a toast.
- `readAgain` and "Show more" can also fail while the rows of the search are shown. `toastError` then shows the error, and the rows stay.
- When a new search succeeds, `replaceEntries` puts the list back at its top (`scrollTop = 0`). Without this, the list would keep the scroll position of the former search. This position could be near the end of the new list. The next page would then load.
- When a new search succeeds, `replaceEntries` also adds 1 to `searches`, the `data-shows` of the list. See [Scroll position kept behind another tab](#scroll-position-kept-behind-another-tab).
- Only the answer of the last read started counts (`requestId`).
- `foundAgain` looks for the chosen item in the new results. It first uses [`rereadItem`](#item-found-again-after-a-read-rereaditemts). It then looks for the item's own identifier at another owner. The card shows the item as it is now. The card closes when the item is not found.

### Next page loaded by itself

`useNearEnd(list, end, ready, load)` of `nearEnd.ts` calls `load` when the end of the list is near. `ItemsView` gives it `showMore`.

- `end` is an empty element after the last row (`endEl`). An `IntersectionObserver` looks at it.
- The margin of the observer is one height of the list, under the visible rows. So the page arrives before the user reaches the end.
- The browser checks the place of `end` after each layout. So a scroll, an arrow, a closed group and a higher window all count.
- The observer runs only while `ready()` is true. Each time the observer starts, the browser gives it the place of `end`. So another page follows when the rows do not fill the list.
- Behind another tab, the page no longer holds the list, so nothing loads. The browser gives the place of `end` again when the tab comes back.
- Nothing loads while the list has no height.

`ready()` is true while rows remain and `settled` is true:

| Event | `settled` |
|---|---|
| a read starts (`readFrom`) | false |
| the user types in the search field | false until the answer of the search |
| the last read started brings rows | true, except while a typed text waits to be searched |
| the last read started brings no row | false |
| the last read started fails | false |

So one page loads at a time. A load that failed does not start again by itself. "Show more", a new search or `readAgain` puts `settled` back to true when it brings rows.

### Results

`ItemResultRow` is a `div.result`: a `button.row`, then the column of the buttons `.row-buttons` beside it. A button cannot hold another one.

| Prop or event | Type | What it is |
|---|---|---|
| `record` | `ItemRecord` | the item |
| `selected` | `boolean`, optional | its card is shown: class `sel` |
| `child` | `boolean`, optional | a copy of an open group: class `child` |
| `differences` | `string[]`, optional | its lines that are not the same on every copy |
| event `select` | | a click on the row |

- The columns of a row are the image, the name, the status icons (`.col-props`), the owner.
- `.row-buttons` has a fixed width and is always there: `BufferToggle`, then `ItemFavourites`. So the other columns line up on every row, the banner of a group included.
- `.col-props` is the query container `badge-words`. It lets `ItemBadges` write the words of the icons (see [Words of the status icons](#words-of-the-status-icons)).
- The image of an item comes from `itemTypeIcon(code, category, hints)`. `hints` is the item itself (`graphic`, `uniqueId`, `setItemId`): it picks the variant of a charm, ring, amulet or jewel, or the own image of a unique or set piece.

Copies of the same unique, set item or runeword are grouped in an expandable banner. The copies of a runeword are grouped by family of their base (weapon, body armour, helm, shield): Spirit on a sword and Spirit on a shield are two banners. The key of a row (`ItemGroup.key`) is opaque to the front end, which never builds nor reads it.

The banner of a group:

- its chevron is an inline SVG (`svg.chevron`, 14 px, stroked in `--faint`, turned −90° while closed);
- it is not the "▾" character. Once turned, that character fell small on the baseline and read as a comma (TASK-26);
- `BufferMark` and `FavouriteMark` follow the name. They get the ids of the copies. `DuplicateMark` follows too when a copy has a `duplicateId`;
- its column of buttons is empty.

A click anywhere on the line of the banner calls `toggleGroup`:

| Group | What happens |
|---|---|
| closed | it opens. Nothing is selected, and the card shown stays |
| open | it closes. When the selected item is one of its copies, the selection goes, and the card with it |

A new search closes every group. A next page leaves them open. The arrows open and close groups too ([Keyboard](#keyboard)).

`copyDifferences(copies)` gives the lines of each copy that are not on every copy, by the id of the copy:

- it compares the defense, then the properties, as the card of the item writes them;
- it compares the texts and never parses them;
- it leaves out the durability and the requirements.

`ItemResultRow` writes these lines in one text, under the status icons. A "·" separates them.

### Words of the status icons

`ItemBadge.words` of `itemBadges.ts` is the meaning of an icon in short words (keys `badge.words.*`): "faster cast", "life", "sockets". `ItemBadges` writes it after the number, in `span.words`. The badge of a skill tree has no words: its text already says it.

Every text of an icon is in the item language, whatever the interface language:

| Text | Where it comes from |
|---|---|
| the words | `tItem`, and `tItemCount` for the sockets |
| the tooltip and `aria-label` of the ethereal state | `tItem` |
| the tooltip and `aria-label` of the sockets | `tItem`, and `tItemCount` for its two numbers |
| the tooltip and `aria-label` of a statistic | its line of `DescribedItem.properties`, sent by the backend |
| the text of a skill tree | `ItemStatBadge.text`, sent by the backend. When the class has no image, it is the whole line of `DescribedItem.properties` |

The words are hidden, unless a container declares `container: badge-words / inline-size;`. They then follow the width of this container:

| Icons of the item | The words show from |
|---|---|
| one or two | 200 px |
| three or more | 360 px |

Two lists declare this container:

- the results of the Items tab, on `.col-props` (`itemRow.css`);
- the list of a sheet, on the element of `ItemBadges` itself, when its rows are 632 px wide or more (`SheetItems`, see [List of items by location](frontend-character-sheet.md#list-of-items-by-location)).

### Copies of a unique or a runeword

Three blocks list every copy of the same item and where it is. They show in the tab "Copies" of the item card. `ItemCardColumn` leaves them out when its prop `copies` is false (see [Item card](#item-card-itemcardcolumn)). So they show in the card of:

- the Items tab (`ItemsView`);
- the character sheet (`CharacterDetail`, with `readOnly` on a dated backup);
- the shared stash (`StashDetail`).

The floating cards of the Transfer tab do not show them.

| Component | Shown for | API call | Count | Alone |
|---|---|---|---|---|
| `UniquePanel` | a unique (`uniqueId` not null) | `api.unique(uniqueId)` (`GET /api/unique`) | `unique.copies` ("N copies"), `unique.copiesOne` ("1 copy") | `unique.only` |
| `RunewordPanel` | an item with a runeword (`runeword` true) | `api.runeword(name, category)` (`GET /api/runeword`): the copies of the runeword whose base is of the same family | `runeword.copies` ("Family · N copies"), `runeword.copiesOne` ("Family · 1 copy"). The family is `categoryLabel` of the answer | `runeword.only` |
| `CopiesPanel`, without `only` | a piece of a set (`setItemId`) that has two copies or more | none of its own: its copies are the owners of the piece in the answer of `SetPanel` | `unique.copies` | no block: the band of the card tells where the single copy is |

An item matches one row of this table at most. So at most one of the three blocks shows. `tCount` chooses the text of the count by the number of copies. `UniquePanel` and `RunewordPanel` load their copies through `useCopiesLoading(key, fetch)` of `copiesLoading.ts`. Each one gives only its request key and its API call:

| Panel | Request key (`key`) | API call (`fetch`) |
|---|---|---|
| `UniquePanel` | `uniqueId`, null for an item that is not a unique | `api.unique(uniqueId)` |
| `RunewordPanel` | the runeword `name` and the `category` of its base, null for an item without a runeword | `api.runeword(name, category)` |

The composable returns the answer (`info`) and the loading flag (`loading`), given to `CopiesPanel`. It:

1. empties the answer when the key changes. It asks nothing while the key is null;
2. loads again when the key changes and at each `store.revision` (a scan or a write). At a new revision, the former answer stays shown until the new one;
3. shows the loading text while there is no answer yet;
4. reports a failure with `toastError` (an error toast). The former answer of the same key stays shown. Without a former answer, the block is empty.

Only the last request started counts. The composable drops the answer or the failure of an older one, even when both have the same key.

The block itself is `CopiesPanel`, a presentational component. It is a `section.copies-panel.card-block`. It shows, in this order:

1. the header (`.card-band`): the title `copies.title` ("Copies"), then the count (`BandCount`). The description of the item, above, already gives its name and its image;
2. the "only copy" sentence, when there is a single copy;
3. the copies, as a `CopyList` (see [List of copies](#list-of-copies-copylist)).

| Prop of `CopiesPanel` | Type | What it does |
|---|---|---|
| `loading` | `boolean` | shows "Loading…" while there is no answer yet |
| `info` | `{ owners }` or null | the copies; null before the answer |
| `count` | `string` | the whole text of the count, read by a screen reader |
| `note` | optional `string` | a discreet word before the number. `RunewordPanel` gives the family of the bases (`categoryLabel`) |
| `only` | `string`, optional | the sentence shown when there is one copy. A piece of a set gives none: its single copy has no block |
| `itemId`, `readOnly` | optional | given to `CopyList` |

- `BandCount` is the count on the right of a header. It shows the number alone (`n`), after `note`. This visible part is `aria-hidden`. A screen reader reads the whole text (`label`) instead, in a `.sr-only`. `ItemFavouriteLists`, `RollsPanel` and the tab "Rolls" of `OverlayCard` use it too.
- The global class `card-band` of `style.css` gives the header the display font.
- `UniquePanel` and `RunewordPanel` use `CopiesPanel`. `ItemCardColumn` uses it too, for a piece of a set with several copies.

`SetPanel` is built the same way: a `section.card-block`, a header with the name of the set and `set.owned`, then one `CopyList` per piece of the set that has an owner. It does not use `useCopiesLoading`. It loads its set with `useSetInfo(setKey, onFailure)` of `setInfo.ts`. The [card of the overlay](#tabs-of-the-card) uses the same function.

What `useSetInfo` returns:

| Field | Content |
|---|---|
| `info` | the set, its pieces and their owners (`SetInfo`), or `null` |
| `loading` | the set shown is being read |
| `failure` | the message of the error when the set shown could not be read, empty otherwise |
| `load` | reads the set shown again |

How `useSetInfo` reads the set (`api.set(setKey)`):

- It keeps one answer per set (`cache`). Each new `store.revision` empties this cache. A set already read is not asked again before the next revision.
- Only the last request of each set since the last revision counts (`requests`). `useSetInfo` drops the answer and the failure of an older request. It neither shows nor keeps this answer.
- An answer can come once another set is shown. If it answers the last request of its set, `useSetInfo` keeps it for later.
- When the item changes to another set, `useSetInfo` forgets the pieces of the former one at once (`lastKey`).
- At a new revision, the pieces shown stay until the new answer.
- `loading` becomes false at once when the item goes to a set already read, or to no set.
- `onFailure` is optional. It receives the failure of the last request of a set, even when this set is no longer shown. `SetPanel` gives `toastError`. The card of the overlay gives nothing and reads `failure`.

`ownedPieces(set)` of the same file counts the pieces that have at least one owner.

What `SetPanel` shows:

- "Loading…" shows while the panel has nothing to show and waits for the set of the item. The answer for another set does not end it.
- A failure shows an error toast. If the panel already shows the pieces of this set, they stay. Otherwise, the panel is empty.

`SetPanel` exposes `info`. `ItemCardColumn` reads the owners of the piece shown in `info`. These owners are the copies of the piece.

### Keyboard

- The up / down arrows (`onKey` of `useListKeys`, on `.layout`) walk through `navigable`. This list holds the items of the rows loaded (`entries`), the copies of the closed groups included.
- The arrows stop at the last row loaded. They scroll the list, so the [next page loads](#next-page-loaded-by-itself) before they reach this row. ↓ then goes on with the new rows. After a load that failed, ↓ stops there until another read succeeds.
- Each move calls `goTo`. It opens the group of the item reached. It can also close the group left (table below).
- After each keyboard move, `scrollIntoView({ block: 'nearest' })` brings the selected row (`.row.sel` of the `listEl` list) into view, after `nextTick`. It runs without animation, so as to keep up with key repeat.
- A click does not scroll the list.
- Arrows pressed in a drop-down list of the tab (`<select>`: sockets, owner, sort) are left to it (TASK-68).

`expanded` holds the keys of the open groups. `openedByArrow` holds the keys of those that an arrow opened:

| Event | `expanded` | `openedByArrow` |
|---|---|---|
| an arrow arrives on a closed group | the key goes in | the key goes in |
| an arrow leaves a group of `openedByArrow` | the key goes out | the key goes out |
| an arrow leaves another open group | no change | no change |
| a click on a banner (`toggleGroup`) | the key goes in or out | the key goes out |
| a click on a row | no change | no change |
| a new search | emptied | emptied |
| the results read again after a scan, or after a change of the buffer under "In the buffer only" | no change | no change |

A group that closes can take away the row that had the focus. The arrows would then no longer reach `.layout`. So `keepArrows` runs after each arrow. It gives the focus to the list when nothing has it any more.

The ✕ of the card clears the selection, so the card and its ✕ leave the page. Before that, `closeCard` moves the focus:

| Item of the card | The focus goes to |
|---|---|
| it has a row | this row |
| the first copy of a group that a new search closed | the banner |
| another copy of such a group | the list |

While this row or this banner keeps the focus, the arrows go on from it.

Escape runs `closeCard` too, while an item is chosen. `useTabEscape` of `escape.ts` calls it, wherever the focus is. A window, a menu or a search field that holds a text keeps the key ([Escape and the character sheet](#escape-and-the-character-sheet)).

A click on a banner can leave no item chosen. The arrows then go on from the group of this banner. `toggled` keeps the key of the group whose banner was clicked last. `startOf(step)` gives the position in `navigable` that the arrow goes on from:

| Arrow | Group | Position given | Item reached |
|---|---|---|---|
| ↑ | open or closed | its first copy | the item before the group |
| ↓ | open | just before its first copy (-1 when the group is first) | its first copy |
| ↓ | closed | its last copy | the item after the group |

At an end of the loaded rows, the arrow stays on the group:

- ↑ reaches its first copy when the group is first;
- ↓ reaches its last copy when a closed group is last.

A closed group then opens.

- `toggled` does not depend on the focus.
- `startOf` looks for the group in `entries`. When new results no longer hold it, `startOf` gives the position of the item of `resumeFrom`.
- When `resumeFrom` gives no item, `startOf` gives -1. The arrow then takes the first item.
- `toggleGroup` sets `toggled` and forgets the card closed by the ✕.
- `closeCard` empties `toggled`. A new search that removes the chosen item empties it too.

New results can remove the row that has the focus. The list then takes it.

### Inventory export

(`ExportMenu`, [`EF-EXP-01`](../functional/functional-specification.md#ef-exp-01))

- A framed **Full export** button (`Export complet` in French, key `items.export`) stands at the bottom of the "Search" window. It is as wide as the window. `items.exportHint` is its tooltip. `ItemFilters` also writes this text under the button.
- `white-space: nowrap`, so that the label stays on one line.
- The button is always active. The export ignores the search and the filters.
- It opens a menu above it (`role="menu"`). The menu has the same pattern as the list of `SizeSelect`, but without the arrow keys. Tab reaches the links.
- The menu closes on a second click, Escape, a click elsewhere, or the choice of a format.
- Each format of `EXPORT_FORMATS` (`api.ts`: `csv`, `json`, `xlsx`, type `ExportFormat`) is a download link `<a :href="api.exportUrl(format)" download>` to `/api/items/export?format=…`, without `fetch`: the backend names the file.
- Keys `items.export`, `items.exportHint`, `items.exportFormat.*`.

## Collection tab

(`CollectionView`)

The tab of the collection: the uniques, set items, runes and runewords found and missing.

`div.layout` is a grid of three windows, as high as the tab ([`EF-COL-18`](../functional/functional-specification.md#ef-col-18)). Each window scrolls inside its frame (see [Windows of a page](#windows-of-a-page)).

| Window | Width | Title | Key of the title | Content |
|---|---|---|---|---|
| `aside.collections.window.side` | 232 px | "Collections" | `collection.window.collections` | `CollectionSelector`, then `CollectionSummary` |
| `main.wall-window.window` | the rest | the label of the collection shown, given by `shownCollectionLabel` of `collection.ts` | none: the label of its line in the list | `CollectionWall`, or the message that takes its place (see [States of the view](#states-of-the-view)) |
| `aside.statistics.window.side` | 264 px, 244 px in a browser window of 1300 px or less | "Statistics" / « Statistiques » | `collection.window.statistics` | `CollectionStats` |

`CollectionSummary` and `CollectionStats` show only when the state is `started` and the last read did not fail (`collection.error` null). Otherwise the summary is absent and the window "Statistics" is empty.

`CollectionView` links the windows:

| Event | What `CollectionView` does |
|---|---|
| `restore` of `CollectionSelector` | opens the window of the backups, see [Restore of a backup of the collection](#restore-of-a-backup-of-the-collection) |
| `category` of `CollectionSummary` | calls `showCategory` of the wall, with the key of the category |
| `find` of `CollectionStats` | calls `showEntry` of the wall, with the key of the find |

`showCategory` and `showEntry` are in [Ways to the wall](#ways-to-the-wall).

### State of the collection

(`collection.ts`, [`EF-COL-04`](../functional/functional-specification.md#ef-col-04), [`EF-COL-05`](../functional/functional-specification.md#ef-col-05))

The view never calls the API itself: it goes through `collection.ts`, in the style of `favourites.ts`.

Its exports:

- `collection`: the reactive state.

  | Field | What it holds |
  |---|---|
  | `view` | the last `CollectionView` read; null until a read succeeds |
  | `loading` | a read is running |
  | `error` | the message of the last failed read, in the interface language; null after a read that succeeds |
  | `choice` | the collection shown, a `CollectionChoice`: `{ which: 'global' }` (the default), `{ which: 'dated' }` or `{ which: 'trophy', started }` |
  | `dated` | the `DatedCollections` of the mode shown: its dated collection and its trophies; null until read, and when the last read failed |

- `loadCollection()` reads the collection chosen (`api.collection(choice)`). A failure keeps its message in `error` and leaves the previous view in place. It returns the code of the refusal, or null.
- `chooseCollection(choice)` sets `choice`, then consults the collection.
- `startDatedCollection()`:
  1. sends `POST /api/collection/dated` (`api.startDatedCollection()`);
  2. chooses the dated collection;
  3. calls `changed()` of `store.ts`. The revision moves, so the tab consults again. The status is read again, for the badge of the novelties.

  On a refusal, it first consults again. The dated collection may have changed since it was read: started elsewhere, or the setting turned off. Then it throws the refusal, and nothing else changes.
- `deleteDatedCollection()`:
  1. sends `DELETE /api/collection/dated` (`api.deleteDatedCollection()`);
  2. chooses the global collection;
  3. calls `changed()`, as above;
  4. returns the `DatedCollectionDeleted` `{ found, setAside }`.

  On a refusal, it first consults again, as for the start. Then it throws the refusal.
- `restoreCollection(day, dated?)`:
  1. sends `POST /api/collection/restore` with `{ day, dated }` (`api.restoreCollection(day, dated)`). `dated` is the choice of the user between two dated collections: `keep` or `replace`. It is absent when no choice was asked;
  2. **consults** the collection, as `followCollection()` does: the tab shows it, so its novelties are cleared;
  3. returns the `CollectionRestored`.

  A refusal ([`COLLECTION_COPY_NOT_FOUND`](api.md#collection-copy-not-found), [`COLLECTION_COPY_UNREADABLE`](api.md#collection-copy-unreadable), [`DATED_COLLECTION_CHOICE_REQUIRED`](api.md#dated-collection-choice-required), [`BACKUP_RUNNING`](api.md#backup-running), [`BACKUP_DELETION_RUNNING`](api.md#backup-deletion-running), [`DATA_IMPORT_RUNNING`](api.md#data-import-running), [`COLLECTION_RESTORE_RUNNING`](api.md#collection-restore-running), [`IO_ERROR`](api.md#io-error)) is thrown, without a new read.
- `markCollectionSeen()`:
  1. sends `POST /api/collection/seen` (`api.markCollectionSeen()`);
  2. sets `collectionNovelties` of the status to 0, so that the badge of the tab disappears without waiting for the next status.

  The view read keeps the novelties it shows. A refusal is thrown and the count stays.
- `followCollection()` is called in the `setup` of `CollectionView`, see below.
- `collectionOptions()` gives the lines of the list of the collections (`CollectionOption`: a `key`, the `choice` and its `label`). The global collection is always first. The dated collection follows when it can be shown, then each trophy. The last two need `dated` read and `enabled` true.
- `collectionKey(choice)` gives the key of a collection in this list: `global`, `dated` or `trophy:<start>`.
- `shownCollectionLabel()` gives the label of the collection shown, the one of its line in the list. A dated collection just started is chosen before it is read. Until it is read, the function gives the label of the global collection.
- `collectionPercent(found, total)` gives the percentage found, **rounded down** to a whole number. So 100 % only means everything is found: 675 / 676 gives 99. It gives 0 when there is nothing to find.
- `collectionPercentText(found, total)` writes that percentage in the format of the language: "82%" in English, "82 %" in French (`stats.percent`). When something is found but the percentage is 0, it writes "< 1%" / "< 1 %". Every percentage of a collection shown as text goes through it. The other end needs no special case. Rounded down, 675 / 676 already gives 99 %.
- `collectionSummary(startedAt, found)` writes a started collection in one line: "started on {started}, {found} found". It uses the text `collection.restore.summary`, with `formatDate` and `formatNumber` of `i18n.ts`. It has a singular text, `collection.restore.summaryOne`: "{found} found" in English, "{found} trouvé" in French. `tCount` chooses between the two texts by the number of finds.
- `currentCollectionSummary(collection)` writes the current collection of a mode. It takes a `CurrentCollection`. A `CollectionView` fits too. A started collection gives `collectionSummary`. Otherwise it gives "not started" (`collection.restore.notStarted`) or "cannot be read" (`collection.restore.unreadable`).

- `datedOutcomeSentences(outcome, setAside, wonAsTrophy)` tells in sentences what a restore or an import did with the dated collections of a mode. It gives an empty list when nothing changed:

  | Input | Sentence | Key |
  |---|---|---|
  | `outcome` `none` | none | |
  | `outcome` `restored`, `kept`, `replaced`, `alreadyTrophy` or `unreadable` | what became of the dated collection brought | `collection.datedOutcome.<outcome>` |
  | `wonAsTrophy` true | the dated collection in progress ends, because a trophy has its start date | `collection.datedOutcome.won` |
  | `setAside` not null | it was set aside in that path | `collection.datedOutcome.setAside` |

The restore window (`CollectionRestoreDialog`) and the import window (`DataImportDialog`) both use these functions. So they always describe a collection, and what became of a dated collection, the same way.

`followCollection()` **consults** the collection. A consultation runs these steps:

1. It reads the dated collection and the trophies of the mode shown (`api.datedCollections()`) into `dated`. A failure sets `dated` to null. The tab then shows nothing about them, and shows the global collection.
2. It falls back to the global collection when the one chosen cannot be shown (table below).
3. It reads the collection chosen (`loadCollection()`).
4. A dated collection or a trophy refused because it is gone ([`DATED_COLLECTIONS_TURNED_OFF`](api.md#dated-collections-turned-off), [`DATED_COLLECTION_NOT_FOUND`](api.md#dated-collection-not-found), [`TROPHY_NOT_FOUND`](api.md#trophy-not-found)) starts a new consultation on the global collection. The global collection is never refused with these codes, so this does not loop.
5. When the read succeeded, it clears the novelties with `markCollectionSeen()`. It does so when the view has some (`novelties > 0`), or when the status counts some (`collectionNovelties > 0`). The status counts those of the dated collection in progress. The global collection shown may have none of them, and the clearing covers both collections. It never clears them for a trophy: a trophy is read-only.

```mermaid
flowchart TD
  overview["api.datedCollections()"] -->|read| keep["dated = the answer"]
  overview -->|failed| none["dated = null"]
  keep --> shown{"the collection chosen can be shown?"}
  none --> shown
  shown -->|no| global["choice = global"]
  shown -->|yes| read["loadCollection()"]
  global --> read
  read -->|"refused: gone, choice not global"| again["choice = global, new consultation"]
  read -->|other refusal| error["error shown, previous view kept"]
  read -->|read| seen{"not a trophy, and novelties in the view or in the status?"}
  seen -->|yes| mark["markCollectionSeen()"]
  seen -->|no| done["nothing cleared"]
```

| Collection chosen | Shown when |
|---|---|
| global | always |
| dated | `dated.enabled`, and `dated.dated.state` is `inProgress`, `paused` or `complete`. An unreadable dated collection cannot be shown |
| trophy | `dated.enabled`, and a trophy of `dated.trophies` has that start date |

| When | What happens |
|---|---|
| the tab is shown (first mount, or return to the kept-alive view) | one consultation |
| the saves change (`store.revision`), while the tab is shown | one consultation, on the collection chosen |
| the game mode shown changes | the global collection is chosen. One consultation, while the tab is shown |
| the same, while another tab is shown | nothing: the next showing consults |
| the view read has no novelty and the status counts none | nothing is cleared |
| the read failed, or a trophy is shown | nothing is cleared |
| the clearing is refused | no message: the count of the status stays, and the next consultation tries again |

So only a successful read clears the novelties:

- never at every poll of the status;
- never when neither the view nor the status counts a novelty;
- a find that a scan records while the tab is shown is cleared by the read that follows that scan.

### States of the view

The window of the wall shows one of these contents:

| Condition | The window of the wall shows | Keys |
|---|---|---|
| a read failed | the message of the error (`.error-text`), instead of the view read before, which may be of another mode | none: the message of `ApiError` |
| nothing read yet | `.loading`: "Loading…" | `loading` |
| `state` `unreadable` | an error text (`.error-text`) | `collection.unreadable` |
| `state` `notStarted` | the message of a collection not started yet, see [Collection not started yet](#collection-not-started-yet) | `collection.notStarted`, `collection.toFind` |
| `state` `started` | the wall (`CollectionWall`), see [Wall of the collection](#wall-of-the-collection) | `collection.wall.*`, `collection.detail.*` |

In the last case only, the left window also shows the [summary](#summary-of-the-collection) and the right one the [statistics](#statistics-of-the-collection).

The same view shows the dated collection and a trophy. The backend answers them with the `state` `started` or `unreadable`.

### Dated collection and trophies

(`CollectionSelector`, [`EF-COL-12`](../functional/functional-specification.md#ef-col-12) to [`EF-COL-17`](../functional/functional-specification.md#ef-col-17))

`CollectionSelector` is at the top of the left window. It reads `collection.dated`, `collection.choice` and `collection.view`. It goes through `collection.ts` for every action on the dated collection. It emits `restore` when the user clicks "Restore a backup…".

From top to bottom:

| Element | When | Content | Keys |
|---|---|---|---|
| `p.choices-label` | always | the label "Collection shown" | `collection.choice.label` |
| `ul.choices` | always | one `li` per line of `collectionOptions()`. Each holds a `button.choice` with an icon and the label | `collection.choice.global`, `collection.choice.dated`, `collection.choice.trophy` |
| `button.start` (`small`) | `state` `none`, the setting on | "New dated collection" | `collection.dated.start` |
| `p.state` (`muted`) | `state` `complete` | it becomes a trophy at the next scan | `collection.dated.complete` |
| `p.state` (`muted`) | `state` `paused` | it resumes at the next scan that reads every save. What was found during the pause does not count | `collection.dated.paused` |
| `p.error-text` | `state` `unreadable` | it cannot be read and can only be deleted | `collection.dated.unreadable` |
| `p.error-text` | `trophiesReadable` false | the trophies cannot be read | `collection.dated.trophiesUnreadable` |
| `button.restore` (`small`) | always | "Restore a backup…" | `collection.restore.open` |
| `button.delete` (`danger small`) | always | "Delete the dated collection" | `collection.dated.delete` |
| `p.help` (`field-hint`), one per disabled button | see the two tables below | why the button cannot be used | `collection.restore.help*`, `collection.dated.deleteHelp.*` |
| `p.error-text` | the last start or deletion was refused | the message of the backend | none: the message of `ApiError` |

The labels of the list:

| Collection | Label |
|---|---|
| global | "Global collection" |
| dated | "Dated collection, since {date}" (`formatDate`), followed by "(paused)" or "(complete)" (`collection.choice.paused`, `collection.choice.complete`) |
| trophy | "Trophy: {start} to {end} ({duration})": the dates by `formatDate`, the duration by `formatDays` of `i18n.ts` |

- The line of the collection shown has the class `on`. Its button has `aria-current`. A click on it does nothing.
- A click on another line calls `chooseCollection`.
- The icon tells the kind: a grid, a calendar or a cup.
- The list keeps its global line while `dated` is null or the setting is off (`enabled` false).

"Restore a backup…" is disabled in these cases:

| Case | Line of help | Key |
|---|---|---|
| the dated collection or a trophy is shown | "A backup is restored from the global collection." | `collection.restore.helpGlobal` |
| nothing is read, or the last read failed | "A backup can be restored once the collection is read." | `collection.restore.helpNotRead` |

It works in every state of the global collection read: started, not started or unreadable. The restore still brings back the dated collection and the trophies of the backup ([`EF-COL-11`](../functional/functional-specification.md#ef-col-11)).

"Delete the dated collection" is disabled in these cases:

| Case | Line of help | Key |
|---|---|---|
| `dated` is null | "The dated collection has not been read." | `collection.dated.deleteHelp.notRead` |
| the setting is off | "The dated collections are turned off in the settings." | `collection.dated.deleteHelp.off` |
| `state` `none` | "There is no dated collection to delete." | `collection.dated.deleteHelp.none` |
| `state` `complete` | "A complete dated collection cannot be deleted." | `collection.dated.deleteHelp.complete` |
| `state` `inProgress` or `paused`, another collection shown | "To delete the dated collection, show it first." | `collection.dated.deleteHelp.notShown` |

An unreadable dated collection is not in the list. So its deletion works whatever the collection shown.

The buttons of the start and of the deletion are disabled while a start or a deletion waits for its answer. The next action clears the message of a refusal. A change of the game mode shown clears it too. After a refusal, the dated collection is read again.

**Start.**

1. A confirmation (`confirmDialog`) says what a dated collection is. Keys `collection.dated.startTitle`, `collection.dated.startText`, `collection.dated.startOk`. It says that:
   - it counts only what is found from now on;
   - nothing the saves hold today counts;
   - it becomes a trophy when complete.
2. Confirmed, `startDatedCollection()` runs. The list then shows the new dated collection.

**Deletion.**

1. A danger confirmation (`confirmDialog` with `danger`) names the game mode shown (`modeName` of `gameMode.ts`). Keys `collection.dated.deleteTitle`, `collection.dated.deleteText`, `collection.dated.deleteUnreadableText`, `collection.dated.deleteOk`. It says that:
   - the finds and their dates are lost;
   - the file is set aside in the data folder;
   - the global collection and the trophies do not change.

   For an unreadable dated collection, it uses another text (`collection.dated.deleteUnreadableText`). It says that:
   - it cannot be read;
   - its file is set aside in the data folder, then deleted;
   - the finds and their dates are lost;
   - the global collection and the trophies do not change.
2. Confirmed, `deleteDatedCollection()` runs. The global collection is shown.
3. A toast gives:
   - the finds lost (`collection.dated.deletedFound`, `collection.dated.deletedFoundOne`), or `collection.dated.deleted` when they are unknown;
   - then where the file was set aside (`collection.dated.setAside`), when there was a file.

   The toast stays until the user closes it (`toast` with `ms` null), with or without a path.

### Collection not started yet

([`EF-COL-01`](../functional/functional-specification.md#ef-col-01))

The global collection of a game mode starts by itself. The first scan that finds saves of the mode starts it. So the state `notStarted` means that no scan has found a save of the mode shown yet. `CollectionView` then shows a message and what there is to find. The message is in the window of the wall. The view offers no button to start the global collection. Only a dated collection starts on request, see [Dated collection and trophies](#dated-collection-and-trophies).

| Element | Content | Keys |
|---|---|---|
| `.state` | no save of this game mode has been found yet. The collection will start by itself at the first scan that finds one | `collection.notStarted` |
| `.to-find` | one line per category, "Uniques: 409 to find" (label from the backend, number in the format of the language) | `collection.toFind` |

### Restore of a backup of the collection

(`CollectionRestoreDialog`, [`EF-COL-11`](../functional/functional-specification.md#ef-col-11))

`CollectionView` mounts the window while it is open. Its prop `current` is the `CollectionView` read by the tab (`collection.view`): the collection the backup would replace. It emits `close`.

The window is a `PopWindow`, 520 px wide (see [Window over the page](#window-over-the-page-popwindow)). Its title is the title strip of the `PopWindow`. Its "Close" button is in the foot.

| Element | Content | Keys |
|---|---|---|
| title of the window | "Restore a backup of the collection" | `collection.restore.title` |
| `.intro` | what the backups of the collection are: each save backup keeps the collection of the mode as it was that day | `collection.restore.intro` |
| `.loading` | while `api.collectionCopies()` is read | `loading` |
| `.error-text` | the message of a refused read | none: the message of `ApiError` |
| `.empty` | no backup holds the collection yet: it is copied at each save backup | `collection.restore.none` |
| `.copies`, one `button.copy` per backup of the collection, in the order received (newest first) | `.date`: the date of the backup (`formatDay` of `i18n.ts`); `.summary`: "started on {started}, {found} found" (`collectionSummary` of `collection.ts`) | `collection.restore.summary`, `collection.restore.summaryOne` |
| `button.copy` of an unreadable backup of the collection (`readable: false`) | the date, then "cannot be read" in `.error-text`. The button is disabled, so this backup cannot be chosen | `collection.restore.unreadable` |
| `.extra .dated`, in a `button.copy`, on its own line (only while the tab shows the dated collections, see below) | "dated collection started on {started}" (`datedStartedAt`), or "dated collection: cannot be read" in `.error-text` (`datedUnreadable`). None when the backup holds no dated collection | `collection.restore.dated`, `collection.restore.datedUnreadable` |
| `.extra .trophies` (same condition) | "trophies: {count}", or "trophies: cannot be read" in `.error-text` (`trophies` null). None when the backup holds no trophy | `collection.restore.trophies`, `collection.restore.trophiesUnreadable` |
| `.extra .separator` (same condition) | a "·" between the dated collection and the trophies, only when both are shown. It is `aria-hidden` | none |
| `.extra .won` (same condition) | a warning: restoring this backup ends the dated collection in progress, since a trophy of the backup has its start date (`currentWonAsTrophy`) | `collection.restore.won` |
| `.dated-choice` (only while a choice is asked, see below) | the choice between two dated collections, detailed under this table. Every `button.copy` is disabled meanwhile | `collection.restore.choiceQuestion`, `collection.restore.choiceKeep`, `collection.restore.choiceReplace`, `cancel`, `restore.restore` |
| `.progress` (`role="status"`) | while a restore runs; every `button.copy` is disabled meanwhile | `collection.restore.running` |
| `.restore-error.error-text` | the message of the last refused restore. It wraps anywhere (`overflow-wrap: anywhere`), so a long path stays in the window | none: the message of `ApiError` |
| "Close" button, in the foot | closes the window; it is marked `autofocus`, so it takes the focus at opening | `close` |

Escape and a press on the veil close the window too.

The list of the backups, `ul.copies`, can be taller than the window:

- The list keeps its whole height. The content of the `PopWindow` scrolls. The title and "Close" stay visible.
- The list has `tabindex="0"`, so Tab reaches it even when every `button.copy` is disabled. The arrows then scroll the content.
- Its `aria-label` is `collection.restore.title`.

The block `.dated-choice` holds:

- `.question`: the start date of the dated collection of the backup, and the question;
- two radio buttons: "Keep the dated collection in progress" (`keep`) and "Take the one of the backup" (`replace`);
- `button.cancel-choice` "Cancel";
- `button.restore-choice` "Restore", disabled until a radio button is chosen.

**The dated collections are shown** when `collection.dated` of `collection.ts` is read and its `enabled` is true. That is, the setting "Dated collections" is on. Otherwise the window says nothing of them: no `.extra`, and no dated sentence in the result. One exception: the window always asks the choice the backend asks for (see below). A restore writes the dated collection and the trophies whatever the setting.

A click on a readable backup of the collection runs these steps:

1. **Confirmation** (`confirmDialog` of `dialogs.ts`, above the window):
   - title `collection.restore.confirmTitle`, naming the date of the backup;
   - text `collection.restore.confirmText`: the backup (`{copy}`, `collection.restore.summary`) replaces the current collection (`{current}`). The current collection is set aside in the `set-aside` folder of the data folder;
   - `{current}` is `currentCollectionSummary` of `collection.ts`: `collection.restore.summary` for a started collection, `collection.restore.notStarted` or `collection.restore.unreadable` otherwise;
   - when the current collection is started and the backup holds fewer finds (`found`), the warning `collection.restore.fewer` is added after the text;
   - confirm button "Restore" (`restore.restore`), not `danger`, like the restore of a character.

   Refused, nothing is sent.
2. **Choice between two dated collections**, only when the window can tell one is needed. All these conditions must hold:
   - `collection.dated` is read;
   - the backup holds a readable dated collection (`datedStartedAt` not null);
   - no trophy of the backup ends the one in progress (`currentWonAsTrophy` false);
   - no trophy of the mode has the start date of the one of the backup;
   - a dated collection is in progress (state other than `none`), with another start date, or unreadable.

   The window then shows `.dated-choice`. Its first radio button takes the focus. So the block scrolls into view, and Escape still closes the window. "Cancel" hides it and sends nothing. "Restore" sends the choice.
3. **Restore**: `restoreCollection(day, dated)` of `collection.ts`. `dated` is the choice, absent when none was asked. A previous `.restore-error` is cleared.
4. **Outcome**:

| Outcome | What the user sees |
|---|---|
| success | a success toast, made of the sentences below, in this order. It stays until the user closes it (`toast` with `ms` null). The window closes. The tab shows the collection read again. Its list of the collections shows the dated collection and the trophies read again |
| refusal [`DATED_COLLECTION_CHOICE_REQUIRED`](api.md#dated-collection-choice-required), no choice sent | the backend needs the choice: the setting is off, or the dated collection changed since the tab read it. The window shows `.dated-choice`, then sends the choice like at step 2. No `.restore-error` |
| any other refusal | the message in `.restore-error`. The window stays open and the backups can be chosen again |

| Sentence of the success toast | When | Key |
|---|---|---|
| the date of the backup and the finds of the collection restored | always | `collection.restore.done` or `collection.restore.doneOne`, chosen by `tCount` on the number of finds |
| where the collection replaced was set aside | `setAside` not null | `collection.restore.setAside` |
| what became of the dated collections (`datedOutcomeSentences` of `collection.ts`, from `dated`, `datedSetAside` and `datedWonAsTrophy`) | the dated collections are shown, or the user made a choice | `collection.datedOutcome.*` |
| the number of trophies added | the same, and `trophiesAdded` above 0 | `collection.restore.trophiesAdded` |

The window checks whether the dated collections are shown before it sends the request. The restore then reads the dated collection again, and the result must match what the user saw.

```mermaid
flowchart TD
  click["click on a readable backup"] --> confirm{"confirmation"}
  confirm -->|refused| nothing["nothing sent"]
  confirm -->|confirmed| needed{"another dated collection in progress,<br/>as the tab read it?"}
  needed -->|yes| choice[".dated-choice: keep or replace"]
  needed -->|no| send["restoreCollection(day)"]
  choice -->|Cancel| nothing
  choice -->|Restore| sendChoice["restoreCollection(day, dated)"]
  send -->|DATED_COLLECTION_CHOICE_REQUIRED| choice
  send -->|other refusal| error[".restore-error, window open"]
  sendChoice -->|refusal| error
  send -->|success| toast["toast kept until closed: collection, dated collection, trophies; window closed"]
  sendChoice -->|success| toast
```

### Summary of the collection

(`CollectionSummary`, `CollectionBar`, [`EF-COL-08`](../functional/functional-specification.md#ef-col-08))

`CollectionSummary` is under the selector, in the left window. Its prop `view` is the `CollectionView` read. From top to bottom:

1. `.found`: "675 / 676 found (99%)" (`collection.found`);
2. the bar of the whole collection;
3. `.categories`: one row per category, in the order of `categories`. A row holds:
   - `button.label.link`, the name of the category. A click emits `category` with the `CollectionGroup`;
   - `.count` "408 / 409" (`collection.stats.count`) and `.percent` "99%";
   - its bar, under them;
4. `.help`: "Click a category to go to it on the wall." (`collection.stats.categoriesHelp`).

- Every bar takes `collectionPercent` (rounded down, 0 when the total is 0).
- Every percentage shown as text is `collectionPercentText`: "< 1%" when something is found but the rounded percentage is 0.
- Numbers go through `formatNumber`.
- A category whose percentage is 100 gets the class `complete` on its row: its bar and its percentage turn to the success green.

#### Bar of a percentage

`CollectionBar` (props `label`, `percent`) is a `role="progressbar"`:

- `aria-valuemin` is 0 and `aria-valuemax` is 100;
- `aria-valuenow` is the percentage;
- `aria-label` is the label: "Collection" for the whole, the category label otherwise.

At 100 it gets the class `complete`. The whole collection uses the label of the tab (`tab.collection`).

### Statistics of the collection

(`CollectionStats`, `CollectionProgressChart`, `collectionChart.ts`, `wholeRows.ts`, [`EF-COL-08`](../functional/functional-specification.md#ef-col-08))

`CollectionStats` fills the window "Statistics". Its prop `view` is the `CollectionView` read. It has two blocks, each a `section`:

| Block | Content | Height | Keys |
|---|---|---|---|
| `.progress` | title "Progress", then the chart `CollectionProgressChart` and the pace of the finds | the height of its content | `collection.stats.progress`, `collection.pace.*` |
| `.recent` | title "Last finds", then the last finds | the rest of the window | `collection.stats.lastFinds`, `collection.stats.noFinds`, `collection.stats.findsHelp` |

#### Last finds

`.last-finds` holds the `lastFinds` of the view in the order received, most recent first. The backend leaves out the finds found before. When the list is empty, the block shows `.no-finds` "No find yet.". This is the case right after a take-over. Under the list, `.help` says "Click a find to show it on the wall.".

Each row of `.last-finds` gives:

1. `button.name.link`: the name of the find (item language), in the colour of its kind. The prefix of its `key` gives the kind. A click emits `find` with the `RecentFind`;
2. `time`: its date and time, `formatDate(foundAt)`, the absolute format of the histories;
3. `.badge.origin`: its origin, the label of `originLabels` (interface language);
4. `.source`: its source (item language), only when `source` is not null.

| Prefix of `key` | Class of the name |
|---|---|
| `unique:` | `q-unique` |
| `set:` | `q-set` |
| `rune:` | `q-rune` |
| `runeword:` | `q-runeword` |

The list neither scrolls nor cuts a row. `useWholeRows(list, rows)` of `wholeRows.ts` gives the number of rows that the list shows whole in its height.

| Argument | What it is |
|---|---|
| `list` | the template ref of the list. The list is positioned and has one child per row |
| `rows` | a function that gives what the list shows. When it changes, the new rows are measured |

- The rows from this number on get the class `cut`: `visibility: hidden`. They keep their place, and the keyboard cannot reach them.
- A `ResizeObserver` watches the list and each row. So the number follows the size of the window and the loading of the fonts.
- Every row is shown until the first measure.

#### Progress chart

`CollectionProgressChart` (props `progress`, `total`, `startedAt`) draws the cumulative finds over time. `startedAt` is the moment the collection started, for the pace of the finds.

| `progress` | The chart shows | Keys |
|---|---|---|
| empty | `.no-progress`: "No find to chart yet.", no SVG | `collection.stats.noProgress` |
| one day | the point alone, in the middle, without line; one date under it | `collection.stats.chartOne` |
| several days | the area and the step line, the last point marked; the first and the last date under it | `collection.stats.chart` |

- The SVG has `role="img"` and an `aria-label` that states the numbers: "From 12/01/2026 to 12/31/2026: 60 / 100 found", or "On 12/01/2026: 25 / 100 found". The same sentence is the visible `figcaption`.
- Left of the chart: the total (`.y-total`, top) and 0 (`.y-zero`, bottom). Right of it: the found count of the last point (`.y-found`), at the height of that point.
- Dates of the days go through `formatDay` (`i18n.ts`): a `YYYY-MM-DD` day in the date format of the language, without time nor time zone shift.
- The chart draws the finds of every day, the day of the take-over included. It gives no caption for the jump of that day. Only the pace leaves that day out, see [Pace of the finds](#pace-of-the-finds).

`collectionChart.ts` holds the pure functions of the chart, in the coordinates of the `viewBox` `0 0 CHART_WIDTH CHART_HEIGHT` (300 × 100):

| Function | What it does |
|---|---|
| `chartPoints(progress, total)` | one point per day, see below |
| `stepLine(points)` | the step path: `M x0 y0`, then `H x V y` per point (the count of a day holds until the next day, then rises) |
| `stepArea(points)` | the same path closed on the base line: `… V 100 H x0 Z` |
| `foundSince(progress, days, today, takeOver)` | the number of finds of the last `days` days, for the pace, see below |

The points of `chartPoints`:

- `x` is a real time scale: the first day at 0, the last at `CHART_WIDTH`, by the number of calendar days. Days are counted in UTC, so that a change of the clock does not shift a day. A single day is in the middle.
- `y` is `CHART_HEIGHT` for 0 found, and 0 for `total`.
- Values are rounded to the hundredth.

#### Pace of the finds

The block `.pace` is under the chart. It gives the number of finds of a period, and the button that chooses the period.

| Element | Content | Keys |
|---|---|---|
| `.pace-text` | "12 finds in the last 30 days", or "No find in the last 30 days" | `collection.pace.finds`, `collection.pace.findsOne`, `collection.pace.none`, `collection.pace.during.*` |
| `button.period-button` | "Period". It opens the list of the periods and has `aria-expanded` | `collection.pace.period` |
| `.periods.floats` | the list of the five periods, one under the other: a `ViewSelector` with `stacked` | `collection.pace.choice.*` |

`PACE_DAYS` of `collectionChart.ts` lists the periods:

| Period | Days |
|---|---|
| `days7` | 7 |
| `days30`, the default | 30 |
| `days90` | 90 |
| `year` | 365 |
| `all` | every day (`Infinity`) |

- The period chosen is kept in `localStorage`, key `d2r.collectionPacePeriod`. An unknown value gives `days30`.
- A choice closes the list. Escape and a click outside close it too.
- `useDropdown` of `dropdown.ts` opens and closes this home-made list.

`foundSince` adds up the finds of the days counted:

- `today` is a moment of the current day. The period holds `days` calendar days, today included.
- `takeOver` is a moment of the day the collection took over the items already owned. That day does not count at all, so a real find of that day does not count either. `takeOver` is null when the collection took nothing over.

| Collection shown | `takeOver` | `.pace` |
|---|---|---|
| global | `startedAt` | shown |
| dated | null: every find counts | shown |
| trophy | null | absent: a trophy is over |

The block is absent too when `progress` is empty.

### Wall of the collection

(`CollectionWall`, [`EF-COL-05`](../functional/functional-specification.md#ef-col-05), [`EF-COL-06`](../functional/functional-specification.md#ef-col-06); look in [ui-design.md](ui-design.md#712-collection-tab-the-wall-collectionwall-collectiontile-collectionentrydetail))

In the `started` state, `CollectionView` shows `CollectionWall` in the window of the wall, with the view read (`collection.view`).

| Component | Props | Events | What it shows |
|---|---|---|---|
| `CollectionWall` | `view: CollectionView` | none. It exposes `showEntry(key)` and `showCategory(key)`, see [Ways to the wall](#ways-to-the-wall) | the bar, the legend, the tree of `view.categories`, and the cards opened |
| `CollectionTile` | `entry: CollectionEntry`, `shown?: boolean` (its card had the focus last) | `open`: an entry that has a card was clicked | one entry: its picture and its name |
| `CollectionEntryDetail` | see [Detail of a found entry](#detail-of-a-found-entry) | `close`, `pin` | the find of the entry and where its copies are |
| `CollectionReferenceCard` | see [Card of a missing entry](#card-of-a-missing-entry) | `close`, `pin` | the item of a missing unique or set entry, described from the game tables |
| `CollectionPicture` | `entry: CollectionEntry \| CatalogueMatch` | none | the picture of an entry, on its tile, in its card and in the panel of the overlay |
| `NotOwnedMark` | none | none | the crossed circle of an entry no longer owned, on its tile and in the legend |

From top to bottom:

1. `.bar`: the filter, the field `.search`, then the buttons "Expand all" and "Collapse all";
2. `.legend`, a [`LegendRow`](#legend-row-legendrow);
3. `.body`, the part that scrolls: the tree, and the cards over it.

**The tree.** The wall renders the groups the backend gives, at any depth, without naming any group in the code:

- each group is a heading whose level follows its depth: `h3` for a category, `h4` for a sub-group, `h5` and `h6` below (`h6` at most). The uniques use all four: category, family (weapons), type (axes), tier (elite);
- each group carries the class of its depth, `depth-0` to `depth-3`: a category, a family, a type, a tier. Each depth is one step further in, its tiles with it. A deeper group keeps `depth-3`. Look and indent of each: [ui-design.md, 7.12 Collection tab: the wall](ui-design.md#712-collection-tab-the-wall-collectionwall-collectiontile-collectionentrydetail);
- the heading is a button that folds the group (`aria-expanded`). It shows its label, then its count. The percentage is `collectionPercentText` on the count shown, so "< 1%" for a small count above 0. The count and its text follow the filter (see the table of the filter below);
- a group's own entries follow its heading, as tiles, then its sub-groups.

The tree is flattened by a `computed` into rows (group, depth, path of keys such as `uniques/weapons/axes/elite`), so no tile has a watcher of its own.

**Folded groups.** `useCollapsedGroups` of `collapsedGroups.ts`, under the `localStorage` key `d2r.collapsedGroups.collection`. A group is remembered by its path of keys, unique in the tree. None is folded by default. A folded group hides its tiles and its sub-groups, not its heading.

**Expand all, collapse all.** Two text buttons (`small`) stand at the right end of the bar.

- Both go through `setCollapsed` of `useCollapsedGroups`. It replaces the folded groups at once and remembers them under the same key, as a fold made by hand.

| Button | Key | Folded groups afterwards | Disabled when |
|---|---|---|---|
| Expand all | `collection.wall.expandAll` | none | no group of the tree is folded, or a search runs |
| Collapse all | `collection.wall.collapseAll` | every group of the tree, at every depth | every group of the tree is folded, or a search runs |

After Collapse all, only the categories are left, folded. A category unfolded by hand shows its sub-groups folded.

The groups counted are those of the whole tree received (`view.categories`, `allPaths`), not only those the filter shows. So a group hidden by the filter is folded too. It does not come back unfolded when the filter changes.

**The filter.** The filter is a `ViewSelector` with `show-label` (see [View selector](#view-selector-viewselector)). It has four buttons (`aria-pressed`) in a `role="group"` named "Show" (`collection.wall.filterLabel`). Each button shows its count: the number of entries the choice shows in the whole collection.

| Choice | Key | Entries kept |
|---|---|---|
| All | `collection.wall.filter.all` | every entry |
| Missing | `collection.wall.filter.missing` | `state` `missing` |
| Found | `collection.wall.filter.found` | `owned` and `notOwned` |
| No longer owned | `collection.wall.filter.notOwned` | `notOwned` |

- `filterGroups(groups, filter)` of `collectionWall.ts` prunes the tree: a group left without any entry, in itself or in its sub-groups, is removed.
- The number of each heading follows the filter (`groupCount` of `collectionWall.ts`), on the `total` of the group:

  | Filter | Count of the heading | Percentage | Text that names the count (`kind`) |
  |---|---|---|---|
  | All, Found | `found` of the group | of the found ones | `collection.wall.countTitle.found`: "7 / 10 found (70%)" |
  | Missing | `total - found` of the group | of the missing ones: 3 / 10 gives 30%, recomputed on the count shown | `collection.wall.countTitle.missing`: "3 / 10 missing (30%)" |
  | No longer owned | entries `notOwned` of the group and of all its sub-groups, at any depth | of those no longer owned | `collection.wall.countTitle.notOwned`: "2 / 10 no longer owned (20%)" |

  | Filter | Visible text of the heading |
  |---|---|
  | All | "7 / 10 (70%)" (`collection.wall.count`) |
  | any other | the text that names the count, as in the table above |

  The `title` of the heading button always names what is counted. It shows on hover, and a screen reader reads it as the description of the button.
- The count gets the class `complete`, in the success green, when it counts the found entries and every entry of the group is found.
- The numbers of the summary (`CollectionSummary`) never follow the filter.
- When no group is left, `.empty`: "No entry matches this filter." (`collection.wall.empty`). A search without result shows the same text.
- The choice is not remembered: the wall opens on "All".

**The search.** The field "Find by name" (`collection.wall.search`, placeholder `collection.wall.searchPlaceholder`) keeps the entries whose name holds the text typed.

- `filterByName(groups, text)` of `collectionWall.ts` prunes the tree that the filter left. `nameFilter` of `searchText.ts` tells which names match: see [Shared helpers](#shared-helpers).
- The counts of the headings and of the filter do not follow the search.
- `useCollapsedGroups` shows every group unfolded while a search runs. The groups remembered do not change.
- The text is not remembered.

**The legend.** One sample per look of a tile, each with its text:

| Look | Key |
|---|---|
| found | `collection.wall.legend.owned` |
| found, no longer owned | `collection.wall.legend.notOwned` |
| missing | `collection.wall.legend.missing` |
| new find | `collection.wall.legend.novelty` |

**The cards.** A click on a tile opens its card over the tiles. The entry decides which card:

| Entry | Card |
|---|---|
| found, whatever its category | [`CollectionEntryDetail`](#detail-of-a-found-entry) |
| missing, a unique or a set item (`hasReference`) | [`CollectionReferenceCard`](#card-of-a-missing-entry) |
| missing, a rune or a runeword | none |

The wall holds its cards with [`useFloatingCards`](#several-floating-cards-usefloatingcards): several cards, the pin, the limit, the closing.

- The card is in `.body`, so it scrolls with its tile. The edge of `.body` cuts it.
- The tiles move when `.body` changes its size, and when a fold, the filter or the search changes the rows. The wall then calls `follow`, so each card stays beside its tile. A `ResizeObserver` watches `.body`.
- Each card keeps the key of its entry. At each new view, the wall looks the entry up again. The card then shows the entry read again. It closes when the lookup finds nothing:

  | Card of | Lookup | The card closes when |
  |---|---|---|
  | a found entry | `findFound` | the entry is no longer found |
  | a missing entry | `findMissing` | the entry is now found, or it is no longer in the view |

- The tile of the front card gets `shown`.
- A card stays open when the filter, the search or a fold hides its tile.

#### Ways to the wall

([`EF-COL-19`](../functional/functional-specification.md#ef-col-19))

`CollectionWall` exposes two functions. `CollectionView` calls them for the side windows.

| Function | Called for |
|---|---|
| `showEntry(key)` | a click on a last find |
| `showCategory(key)` | a click on a category of the summary |

`showEntry`:

1. empties the filter and the search when they hide the entry;
2. unfolds the groups that hold the entry. `parentPaths` of `collectionWall.ts` gives their paths. `forceOpen` of `useCollapsedGroups` opens them without remembering it;
3. scrolls the tile to the middle of the wall;
4. gives the focus to the tile;
5. opens its card. The card takes the focus.

`showCategory`:

1. empties the filter and the search when they hide the category;
2. scrolls the heading of the category to the top of the wall;
3. gives the focus to the heading. A folded category stays folded.

#### Functions of the wall (`collectionWall.ts`)

| Export | What it does |
|---|---|
| `WallFilter` | `'all' \| 'missing' \| 'found' \| 'notOwned'` |
| `filterGroups(groups, filter)` | the tree reduced to the entries the filter keeps; `all` returns the tree itself |
| `filterByName(groups, text)` | the tree reduced to the entries whose name holds `text` (`nameFilter`). A blank text returns the tree itself |
| `CountKind` | `'found' \| 'missing' \| 'notOwned'`: what the heading of a group counts |
| `groupCount(group, filter)` | `{ kind, count }`: the number of the heading of a group under that filter: `found` for All and Found, `total - found` for Missing, the `notOwned` entries of the group and its sub-groups at any depth for No longer owned |
| `findFound(groups, key)` | the found entry (`owned` or `notOwned`) of that key, at any depth; null when it is missing or absent |
| `findMissing(groups, key)` | the missing entry of that key, at any depth; null when it is found or absent |
| `hasReference(entry)` | true when the game tables describe the entry, so its card opens even when it is missing. It is a unique or a set item. Its key starts with `unique:` or `set:` |
| `parentPaths(groups, key)` | the paths of keys of the groups that hold the entry of that key, the outer one first; none when the entry is not on the wall |
| `entryTone(key)` | the quality class of the name of an entry, from the prefix of its key: `unique:` → `q-unique`, `set:` → `q-set`, `rune:` → `q-rune`, `runeword:` → `q-runeword`; also used for the names of the last finds (`CollectionStats`) |
| `nameFit(name)` | the size class of the name of a tile: `''` for the normal size, `'smaller'` for the reduced size. The rules are under this table |
| `groupCopies(copies)` | the lines of the detail (`CopyLine`: a copy and its `count`), in the order received. The copies socketed in the same item share the line of the first one. A copy that is not socketed always has its own line |

How `nameFit` chooses the size:

- It estimates the widest word of the name. The name keeps the normal size when this word fits in the 76 px of the tile at that size.
- Words end at spaces and after a hyphen, where the browser breaks the line.
- The estimate uses a table of the widths of the letters, in em. They are the advance widths of the font file of Source Sans 3 at weight 600, the semi-bold of a found entry.
- An accented letter takes the width of its base letter.
- A character outside the table counts 0.54 em.

### Tile of an entry

(`CollectionTile`)

| State | Element | Accessible name and `title` |
|---|---|---|
| `missing`, a unique or a set item | a `button` that emits `open` | "Name (missing)" |
| `missing`, a rune or a runeword | a `div` with `role="img"`: nothing to open | "Name (missing)" |
| `owned` | a `button` that emits `open` | "Name (found)" |
| `notOwned` | the same, with the mark `NotOwnedMark` (`.gone`, `aria-hidden`) | "Name (found, no longer owned)" |
| any, with `find.novelty` | the pill `.new`, "New" (`aria-hidden`) | "Name (found, new find)" |

- The name is `collection.wall.tile` or, for a novelty, `collection.wall.tileNew`. The state is `collection.wall.state.<state>`.
- `CollectionPicture` draws the picture. `itemTypeIcon(code, category, entry)` of `itemTypeIcons.ts` gives the first of these pictures that exists:
  1. the own picture of the unique or set item (`uniqueId`, `setItemId`);
  2. the picture of its base;
  3. the pictogram of its category.
- An entry has no picture variant. So a ring, an amulet, a jewel or a charm without an own picture shows its first variant.
- A runeword (`runes` not empty) shows the pictures of its runes side by side, in the order of `runes` (`itemTypeIcon(code, 'rune')`). Its tile gets the class `.runeword`.
- The name is under the picture, in the class of `entryTone`, clamped to two lines.
- The name also gets the class of `nameFit(name)` of `collectionWall.ts`. A runeword keeps its size: its tile widens for its name.
- A tile with `shown` gets the class `shown` and `aria-current`. The class gives it the gold mark of the item shown (see [Marks of the item shown and of the picked items](#marks-of-the-item-shown-and-of-the-picked-items)).

### Detail of a found entry

(`CollectionEntryDetail`, [`EF-COL-06`](../functional/functional-specification.md#ef-col-06), [`EF-COL-07`](../functional/functional-specification.md#ef-col-07))

| Prop | What it is |
|---|---|
| `entry` | a found entry (`CollectionEntry`) |
| `originLabels` | the labels of the origins, those of the view |
| `pinned` | optional: the card is pinned |
| `onPin` | optional: the listener of `pin`. The pin is drawn only when its page gives this listener |
| `offset` | optional: the move of the card, kept by its page (see [Floating card moved by its band](#floating-card-moved-by-its-band-usedraggablecard)) |

| Element | Content | Key |
|---|---|---|
| `CollectionPicture` | the picture of the entry, 40 px. A runeword shows its runes | none |
| `h3` | the name, in the class of `entryTone`; it names the panel (`aria-labelledby`) | none |
| `CardTools` | the pin and the ✕, see [Buttons of a card](#buttons-of-a-card-cardtools) | `itemCard.pin`, `itemCard.unpin`, `close` |
| `.facts` "Found on" | `formatDate(find.foundAt)` | `collection.detail.foundAt` |
| `.facts` "Origin" | `originLabels[find.origin]`, the label the backend gives (Chronicle, Scan, Found before) | `collection.detail.origin` |
| `.facts` "Dropped by" | `find.source`, only when there is one | `collection.detail.source` |
| `h4.copies-title` | "2 copies in the saves", or "1 copy in the saves": the number of copies, not of lines. The shared rule of `style.css` gives it the display font. The component sets its size, its gold colour and the hairline above it | `collection.detail.copies`, `collection.detail.copiesOne` |
| `.copies` | one line per copy, or per item holding several copies (`groupCopies`), see below. Above 232 px, about ten lines, it scrolls by itself | `collection.detail.socketedIn` |
| `.help` | "Click a line to open the sheet of its owner on the item." | `collection.detail.help` |
| `.no-copy` | instead of the copies, when there is none: "No copy left in the saves." | `collection.detail.noCopy` |

The detail always floats:

- It has the class `floats` of `style.css`, and `role="dialog"`.
- Its head is the grip of `useDraggableCard`, which moves it (see [Floating card moved by its band](#floating-card-moved-by-its-band-usedraggablecard)).

A line of `.copies` holds:

1. `OwnerLink`: the owner name, then its place. It gets the `itemId`, so the click opens the sheet on the item. A long line is shortened with an ellipsis. Its `title` gives the owner and the place whole;
2. `.times` "×2" (faint, real text), when the line holds several copies;
3. the class of the owner in parentheses, when known;
4. `FolderBadge` with the folder of an archived owner, shortened when it is long.

The place of a copy is its `locationLabel`. A copy in a socket adds "socketed in {item}", the name of the item that holds it (`socketedIn`, in the item language): "Equipped — Left hand · socketed in Spirit".

Two copies are socketed in the same item when:

- both are socketed (`socketedIn` not null);
- they share the owner (`ownerType`, `ownerId`);
- they share the `itemId`. The `itemId` of a socketed copy is the identifier of the item that holds it.

So a runeword with the same rune twice (Infinity: Ber + Mal + Ber + Ist) gives one line "Eikrud · Mercenary · socketed in Infinity ×2".

- The name of the holding item is never used to tell two items apart: two Infinity of one owner stay on two lines.
- Copies that are not socketed are never grouped, since each one opens its own item.

### Card of a missing entry

(`CollectionReferenceCard`, [`EF-COL-07`](../functional/functional-specification.md#ef-col-07))

The card shows the item of a missing unique or set entry, as the game tables describe it.

Its props are those of `CollectionEntryDetail`, without `originLabels`. Its `entry` is a missing entry.

| Element | Content | Key |
|---|---|---|
| `.head` | the word "Missing", in the interface language, then `CardTools` with the pin and the ✕ | `collection.wall.legend.missing` |
| `ReferenceItemText` | the item read, see [Text of a reference item](#text-of-a-reference-item-referenceitemtext) | `tip.*` |
| `.name` | the name of the entry, in the class of `entryTone`, when the text of the item does not show. That text already has the name | none |
| `.loading` | "Loading…" under the name, until the first answer | `loading` |
| `.error-text` | under the name, the message of a failed read. For a refused key, this message comes from the backend | none |

- The card reads the item with [`api.reference(entry.key)`](#routes-of-the-collection) when it opens. It reads the item again when `store.revision` changes. A change of the saves or of the settings changes it. The item language is one of these settings.
- The request holds no language. The backend answers in the item language of the settings.
- During a new read, the text shown stays until the answer. When the new read fails, the name and the message replace the text.
- Only the last request counts. The card drops the late answer or failure of an older one.
- The card floats like `CollectionEntryDetail`. It has the class `floats` and `role="dialog"`. Its head is the grip.
- The accessible name of the card is the name of the entry (`aria-label`).

## Backups tab

(`BackupView`; [`EF-COP-03`](../functional/functional-specification.md#ef-cop-03), [`EF-RST-02`](../functional/functional-specification.md#ef-rst-02))

`BackupView` is one page of four windows, without sub-tabs. The four windows show together.

| Window | Component | Classes of the window | Title | Key of the title |
|---|---|---|---|---|
| state | `BackupState`, see [State window](#state-window-of-the-backups-tab) | `section.state.window` | "Backup of the saves" | `backup.title` |
| restore | `BackupRestore`, see [Restore window](#restore-window-of-the-backups-tab) | `section.restore.window` | "Restore" / « Restauration » | `backup.tab.restore` |
| history | `BackupHistory`, see [History window](#history-window-of-the-backups-tab) | `section.history.window` | "History" / « Historique » | `backup.history` |
| settings | `BackupSettings`, see [Settings window](#settings-window-of-the-backups-tab) | `section.settings.window` | "Settings" / « Paramétrage » | `backup.tab.settings` |

### Layout of the Backups tab

The page uses the shared classes of a page with a settings column (see [Shared classes](#shared-classes)).

| Element | What it holds | Size |
|---|---|---|
| `.backup-view` | the page, and the sheet of a character of a backup when one is open | the height of the tab |
| `.settings-page` > `.settings-grid` | two columns: `.work`, then the Settings window | the Settings column is 488 px (`--side-width`), 380 px in a narrow page (`--side-width-narrow`) |
| `.work` | two rows: `.top-row`, then the History window | see the table below |
| `.top-row` | the State window, then the Restore window | the State window is 372 px wide, 256 px in a narrow page |

A narrow page is a `.settings-page` of 1300 px or less. The container query `settings-page` measures the page, not the browser window.

The rows of `.work`:

| Case | First row | History |
|---|---|---|
| the dated backups are listed | the height of its content, half of `.work` at most (`fit-content(50%)`) | the rest |
| a backup is open (`.work:has(.copy-head)`) | the height that its characters need (`auto`) | the rest, `--history-min` at least |

`--history-min` is the height of the History window with its title, three rows and its pager. It is 210 px, and 270 px in a narrow page, where a row takes two lines.

Each window scrolls inside its frame. The page itself never scrolls.

### Reading of the state and of the history

`BackupView` reads the state and the history for its four windows. No window reads them by itself.

- `usePolling(load, refresh)` of `polling.ts` calls `readBackups` of `backups.ts`:
  - on mount;
  - then every 5 s while the tab is shown;
  - at once when the tab comes back.
- The first read that fails shows its error in a toast (`toastError`).
- A later read that fails stays silent, and the last state read is kept. The banner of the header already says that the backend is stopped.
- The Settings window fills its form from the configuration kept ([Configuration kept by the front end](#configuration-kept-by-the-front-end)), never from this read. So this read never replaces what is typed and not saved.

A late read never replaces a newer state. A read becomes outdated when one of these events comes after its start:

- another read starts;
- the answer of a save of the backup settings arrives;
- the answer of "Back up now" arrives.

`readBackups` drops the state of an outdated read. It does not pass on the failure of an outdated read. `keepOverview` always keeps the answer of a save or of "Back up now".

The page of the history read in the same call follows its own rule: only its last request started counts (`usePagedHistory`, see [Shared composables](#shared-composables)). So an outdated read can still bring a new page of the history.

Known limit: the backend can prepare the answer of a save before the end of a backup. This answer can arrive after a read, or after the answer of "Back up now", that already showed this backup. The older state then comes back until the next read, and `finishedRuns` counts this backup again.

### Shared state of the backups (`backups.ts`)

`backups` is a reactive object. Each window of the tab reads it, and none keeps a copy.

| Field of `backups` | What it is |
|---|---|
| `overview` | the last `BackupOverview` read, null before the first read |
| `runs` | the history of the runs, a `usePagedHistory` whose page size is kept in `localStorage` under `d2r.backupPageSize` |
| `finishedRuns` | a counter raised each time a new last run is seen, manual or automatic |

| Function | What it does |
|---|---|
| `newBackups()` | builds the state before the first read |
| `keepOverview(overview)` | keeps a `BackupOverview` served by the API: a read, or the answer of a save or of a run. It raises `finishedRuns` when the `id` of `lastRun` changed. The first state known raises nothing. The reads still awaited become outdated |
| `readBackups()` | reads `api.backup()` and the current page of the history together. It rejects when one of them fails, unless the read is outdated |
| `runBackup()` | calls `api.runBackup()`, keeps the answer, goes back to the first page of the history and reads it |
| `causes(run)` | the causes of the failures of a run: `BackupRun.failures` |
| `nothingCopied(run)` | the result of a run that copied no file: "No change ({n} files up to date)" (`backup.nothing`, `backup.nothingOne`, chosen by `tCount` on `unchangedFiles`) |
| `copyDay(copy)` | the day of a dated backup in full, in the interface locale: `toLocaleDateString(locale, { dateStyle: 'full' })` of `BackupCopy.date`. "Wednesday, December 16, 2026" / « mercredi 16 décembre 2026 » |
| `triggerLabel(run)` | what started a run, as its badge says it (`backup.trigger.<triggerType>`) |

### State window of the Backups tab

(`BackupState`; [`EF-COP-03`](../functional/functional-specification.md#ef-cop-03), [`EF-RST-03`](../functional/functional-specification.md#ef-rst-03), [`RG-GIT-01`](../functional/functional-specification.md#rg-git-01))

The window only shows `backups.overview`. Until the first read, it shows its buttons alone.

From top to bottom:

1. the facts `dl.state-facts`, one line per fact;
2. the line `p.automatic-off.field-hint`, "Automatic backup disabled" (`backup.off`), when the automatic backups are off;
3. the button **Back up now** (`button.run`, `backup.runNow`), a framed text button;
4. the reason `p.run-reason.field-hint`, while the button is disabled;
5. the result of the last run (`p.run-result`);
6. at the bottom of the window, `.folder`: the button "Open the backup folder" and its error line.

The automatic backups are on when `enabled` is true and `dir` is not empty.

| Fact | Label (key) | Value | Shown |
|---|---|---|---|
| last backup | "Last backup:" (`backup.last`) | the date of `lastRun.startedAt` (`formatDate`), then the badge of its trigger (`.badge.trigger-badge`, `triggerLabel`). Without a run: "No backup yet." (`backup.historyEmpty`) | always |
| next daily backup | "Next daily backup:" (`backup.nextDaily`) | the date of `nextDailyAt` | the automatic backups are on and `nextDailyAt` is not 0 |
| next backup during the game | "Next backup during the game:" (`backup.nextGame`) | the date of `nextGameAt` | the automatic backups are on and `nextGameAt` is not 0 |

#### Back up now

A click calls `runBackup` of `backups.ts` (`POST /api/backup/run`). The backend uses the saved settings, not what is typed in the form.

The button is disabled in three cases. The reason is written under it:

| Case | Reason |
|---|---|
| the state is not read yet | "Loading…" (`loading`) |
| a backup was asked here and its answer is awaited, or `running` is true | "Backup in progress…" (`backup.running`) |
| no backup folder is set (`dir` empty) | "No backup folder is set. Choose one in the Settings window." (`restore.folderNotSet`) |

A backup refused by the API is not recorded, so no run can be written under the button. A toast shows its message (`toastError`).

#### Result under the button

The result is that of `overview.lastRun`, whatever started that run. So the tab already shows it when it opens. An automatic run replaces it. It is hidden while a backup runs. No toast tells the result of a run.

| Last run | Line `p.run-result` |
|---|---|
| it copied files and has no `error` | in `--ok` (`.copied`): "{copied} files copied to {dir}" (`backup.done`, `backup.doneOne`, chosen by `tCount`) |
| it has an `error` | the `error` in `.error-text`: the first cause. The History window gives every cause |
| it copied nothing, without `error` | `nothingCopied(run)`: "No change ({n} files up to date)" |

`{dir}` is a `code`. It holds the backup folder `overview.dir`, or "—" when the run names no dated folder. The text is cut around `{dir}`.

When `gitStatus` is `ERROR`, a second line `p.run-result.error-text` gives `gitMessage`. A git error is written there only ([`RG-GIT-01`](../functional/functional-specification.md#rg-git-01)).

#### Open the backup folder

([`EF-RST-03`](../functional/functional-specification.md#ef-rst-03), Backlog task TASK-79)

`button.open-folder` (`small`, `restore.openFolder`) opens the backup folder of the settings in the Windows Explorer (`api.openBackupFolder()`). The field `dirExists` of the state says whether it can be opened.

| State of the backups | Button |
|---|---|
| not read yet | enabled, no `title` |
| `dirExists` true | enabled, no `title` |
| no folder set (`dir` empty) | disabled, `title` `restore.folderNotSet`: "No backup folder is set. Choose one in the Settings window." |
| folder set but missing on the disk | disabled, `title` `restore.folderMissing`: "The backup folder {dir} was not found on the disk." |

A refused opening shows the API message in `p.open-error.error-text` under the button. The next attempt clears it.

### History window of the Backups tab

(`BackupHistory`; [`EF-COP-03`](../functional/functional-specification.md#ef-cop-03))

The window shows the page of `backups.runs` read by the tab. Its pager `HistoryPager` is in the foot of the window (see [History of the Backups and Scans tabs](#history-of-the-backups-and-scans-tabs)). The pager is shown as soon as the history holds one run.

An empty history shows "No backup yet." (`backup.historyEmpty`, `.list-empty`).

Otherwise the window lists the runs in `ol.runs`. Each run is one `li.history-row`, which holds one `<details>`:

| Class of the row | When |
|---|---|
| `error` | the run has an `error` |
| `idle` | the run has no `error` and copied no file: its date and its folders are muted |

The `summary` is a grid of five columns:

| Column | Content |
|---|---|
| date (`.when-col`) | `formatDate` of `startedAt` |
| trigger | `.badge.trigger-badge`, with the trigger in lower case as a class (`triggerLabel`) |
| dated folders (`.target`) | the folders of `targetDirs`, then the badge "new folder", see below |
| result (`.result`) | see below |
| duration (`.dur`) | `formatDuration` of `durationMs` |

**Dated folders.** The column shows the last segment of each folder of `targetDirs`, joined by ", " (`20261208-ROTW, 20261208-EXPANSION-HC`). The `title` gives the full paths, one per line. When the list is empty, the column shows "—" without a `title`. The badge "new folder" (`.badge.new`, `backup.newFolder`) follows when `createdFolder` is true.

**Result.** The result holds, in this order:

1. the files copied and their size in `--ok` (`backup.copied`, `formatBytes`), then the up-to-date files (`backup.unchanged`). When no file was copied: `nothingCopied(run)`, muted;
2. the failures (`backup.failed`, `backup.failedOne`, in `.error-text`), when `failedFiles` is not 0;
3. the git badge (`.badge.git`, `gitLabel`: nothing to commit, commit, pushed, push failed, error), with the git message as its `title`.

A run that failed as a whole has an `error`. It counts no file, copied or up to date. Its result holds "Failed" (`backup.runFailed`, in `.error-text`), then the git badge.

**Causes of the failures.** Under these columns, the `summary` holds one `span.history-cause` per cause of `causes(run)`. Each one is on its own line of the grid, from the third column. The backend serves at most 50 causes, then a last one "…" (see [data-model.md](data-model.md)).

**Detail.** A run that has `copiedNames` or a `gitMessage` expands. Its `summary` then starts with ▸, or ▾ once open. The detail `.files` holds:

1. the title "Copied files" (`backup.files`), the folders filled (`ul.dirs`, one path per line) and the list of the files (`ul.names`), when files were copied;
2. the git message (`.git-msg`), in `.error-text` when `gitStatus` is `ERROR`.

The detail does not repeat the causes of a failure. They are already under the row.

A run with nothing to detail has the class `plain` and does not expand.

**Narrow page.** In a `.settings-page` of 1300 px or less, a row takes two lines. The first line holds the date, the trigger and the duration. The second line holds the dated folders and the result. Each cause then takes the full width.

## Restore window of the Backups tab

(`BackupRestore`, restore from a backup; [`EF-RST-01`](../functional/functional-specification.md#ef-rst-01) to [`EF-RST-04`](../functional/functional-specification.md#ef-rst-04), `RG-RST-*`; keys `restore.*`)

The window has two levels. Neither is remembered. The sheet of a character opens over the tab.

```mermaid
flowchart LR
  A[Dated backups] -- click on a dated backup --> B[Characters of a backup]
  B -- "All backups" --> A
  B -- click on a row --> C["Sheet, in a window over the tab (BackupSheet)"]
  C -- "✕, a press on the veil, or Escape when nothing is open in the sheet" --> B
```

At both levels, the content `.page.window-body` starts with the game mode shown (`p.mode-line`), from `store.status.gameMode`. The line gives the game (`gameMode.kind.*`, "Reign of the Warlock"), then "Softcore" or "Hardcore" (`gameMode.hardcore.*`). It is absent while the status is not read.

The content is a new element at each change of level (`:key` on the day of the open backup). So each level starts at its top.

### Dated backups

The window reads `api.backupCopies()`:

| When | Condition |
|---|---|
| on mount | |
| each time the tab comes back (`onActivated`) | |
| a run ends (`backups.finishedRuns` raised) | the tab is shown |
| another backup folder is set (`backups.overview.dir` changed) | the tab is shown, and a state was already known |
| the game mode shown changes (`store.status.gameMode`) | |
| a dated backup was deleted | |

- The backend only gives the dated backups of the game mode shown ([`RG-MOD-10`](../functional/functional-specification.md#rg-mod-10)). When the mode shown changes, the open backup closes too.
- A dated backup is named by its `date`, never by its `day`: `day` is the name of its folder (`20261216-ROTW`), used as the key of the list and as the parameter of the routes.
- The tab reads the state of the backups, not the window.

Above the list, the help line `p.help.field-hint` says: "Click a backup to see its characters and restore one." (`restore.help`).

The list has one row `.copy-row` per dated backup, in the order received (newest first). The row holds:

1. a button `.copy` that opens the backup, with:
   - its date in full (`.date`, `copyDay` of `backups.ts`);
   - its number of characters (`.count`, `count.characters`, chosen by `tCount`);
   - the mark "›" (`.go`, `aria-hidden`), which says that the row opens;
2. a folder button (`button.ghost.open-copy-folder`, icon `FolderIcon`). It opens the folder of that backup in the Windows Explorer (`api.openBackupCopyFolder(day)`). It does not open the backup. Its `title` and `aria-label` are `restore.openCopyFolder`, "Open the folder of the backup of {date}";
3. a bin button (`button.ghost.delete-copy`, icon `BinIcon`). It deletes that backup without opening it (see [Delete a backup](#delete-a-backup)). Its `title` and `aria-label` are `restore.deleteCopy`, "Delete the backup of {date}" / « Supprimer le backup du {date} ».

`BinIcon` is the drawn bin of the buttons that delete something. `FavouriteLists` uses it too, for a favourite list. Both icons take the colour of their button.

| Case | Display |
|---|---|
| reading | "Loading…" |
| refused read | the API message in `.error-text` |
| refused with [`BAD_REQUEST`](api.md#bad-request) (no backup folder set) | the API message, followed by the hint `restore.noFolder` (`.hint`: "Choose the backup folder in the Settings window.") |
| no backup | `restore.none` (`.empty`). In a mode shown without any save, `noSaveInMode` instead (see [Mode shown without any save](#mode-shown-without-any-save)). No help line |

A refused action on a dated backup (opening of its folder, deletion) shows the API message in `p.action-error.error-text` above the list. The next attempt clears it.

#### Delete a backup

([`EF-RST-04`](../functional/functional-specification.md#ef-rst-04), [`RG-RST-08`](../functional/functional-specification.md#rg-rst-08), Backlog task TASK-77)

The bin button of a dated backup opens a `confirmDialog`:

- title `restore.deleteTitle`, "Delete the backup of {date}?" / « Supprimer le backup du {date} ? »;
- text `restore.deleteText`: the backup is sent to the Windows Recycle Bin, from where it can be put back by hand. Its characters can no longer be restored from the list;
- OK `restore.delete`, "Delete" / « Supprimer », `danger`.

| Answer | What happens |
|---|---|
| refused | nothing: no call, the list is not read again |
| accepted | `api.deleteBackupCopy(day)`, then the list of backups is read again (`readCopies`) |
| accepted, then refused by the backend ([`NOT_FOUND`](api.md#not-found), [`BAD_REQUEST`](api.md#bad-request), [`BACKUP_RUNNING`](api.md#backup-running), [`BACKUP_DELETION_RUNNING`](api.md#backup-deletion-running), [`DATA_IMPORT_RUNNING`](api.md#data-import-running), [`COLLECTION_RESTORE_RUNNING`](api.md#collection-restore-running), [`IO_ERROR`](api.md#io-error)) | the API message in `p.action-error.error-text`, and the list is not read again |

### Characters of a backup

A click on a dated backup reads `api.backupCharacters(day)`. The characters replace the list inside the Restore window. Under the game mode, the level shows:

1. `.copy-head`: the [`BackButton`](#back-button-backbutton) "All backups" (`restore.backToCopies`), then the title "Backup of {date}" (`h3.copy-day`, `restore.backupOf`);
2. the help line `p.help.field-hint`: "Click a character to see its sheet as it was that day, and restore it." (`restore.helpCharacters`);
3. one section per folder of the backup, with its title and its count. The active characters come first (`activeCharacters`), then each archive folder in alphabetical order (`localeCompare`);
4. in each section, one row `.character` per character, in the order received.

A row `.character` holds a [`CharacterRow`](#character-row-characterrow) with `draggable="false"`, then the mark "›" (`.go`). The checkbox of the `CharacterRow` is hidden: nothing is selected here. The frame of the `CharacterRow` lights up when the pointer is over `.character`, even over the mark "›".

- The row is a `role="button"` with `tabindex="0"`. A click, Enter or Space emits `open` with the character and the backup.
- `BackupView` listens to `open` and shows the sheet (see [Sheet of a character of a backup](#sheet-of-a-character-of-a-backup)). The characters stay listed under the sheet.

| Case | Display |
|---|---|
| reading | "Loading…" |
| refusal | the API message (`.error-text`) |
| empty backup | `restore.noCharacters` |

In these three cases, the help line is not shown.

- Each opening of a backup has its request number. An answer or a refusal that comes after another opening is ignored, so the list is always that of the backup shown (TASK-61).

### Sheet of a character of a backup

(`BackupSheet`; [`EF-RST-02`](../functional/functional-specification.md#ef-rst-02), [`RG-RST-01`](../functional/functional-specification.md#rg-rst-01))

`BackupView` mounts `BackupSheet` while a character is open, with the props `character` and `copy` (the dated backup). It unmounts it on `close`.

`BackupSheet` is mounted next to `.settings-page`, not inside it. Some browsers place a fixed element in its query container, not in the page.

The window is a `PopWindow` 900 px wide and 730 px high (prop `height`, see [Window over the page](#window-over-the-page-popwindow)). It has no title strip. Its `aria-label` is the name of the character, then "Backup of {date}".

It holds `CharacterDetail` in the read-only [backup mode](frontend-character-sheet.md#backup-mode). It gives it `backupDay` (the `day` of the backup) and `folders: []`. The two slots of the header of the sheet receive:

| Slot of `CharacterDetail` | Content |
|---|---|
| `marks` | a `FolderBadge` "Backup of {date}" (`restore.backupOf`, `copyDay`), then the badge "Read only" / « Lecture seule » (`span.badge.archived`, `restore.readOnly`) |
| `actions` | the button **Restore** (`button.restore.primary`, `restore.restore`), then the result of a restore |

The window closes (`close`) in three cases:

| Case | How |
|---|---|
| ✕ of the sheet | `close` of `CharacterDetail` |
| Escape, or a press on the veil | `close` of `PopWindow` |
| the game mode shown changes | a watcher of `store.status.gameMode`: the backup is no longer of the mode |

When it closes, `PopWindow` gives the focus back to the row of the character.

**Restore** opens a `confirmDialog`:

- title `restore.confirmTitle`, "Restore {name}?";
- text `restore.confirmText`: the backup version replaces the current character of that name. The current character is not deleted: it is moved into the `set-aside` folder of the data folder, from where it can be put back by hand;
- OK "Restore", not `danger`: nothing is removed.

| Answer | What happens |
|---|---|
| refused | nothing: the result of the previous restore stays |
| accepted | the window clears the result of the previous restore (TASK-63), then calls `api.restoreCharacter(day, character.folder, character.name)`. The button is disabled until the answer |

`character.folder` is the folder of the character in the backup.

While the restore runs, the window itself takes the focus. Otherwise the focus would stay on a disabled button, and the window would no longer hear Escape.

The result is a band `.outcome` in the slot `actions`. It takes a line of its own, the full width of the header, under everything else.

| Result | Display |
|---|---|
| success | `div.outcome.restored`, two lines in `--ok`. Then `changed()` (`store.revision` + status), as after an archiving: the views of the saves read them again |
| failure (game running, several characters of that name, file left, interrupted…) | the API message in `p.outcome.error-text`, and no refresh. [`GAME_RUNNING`](api.md#game-running) is not forced ([`RG-RST-01`](../functional/functional-specification.md#rg-rst-01)) |

The two lines of a success:

1. `restore.done`, "{name} restored to {folder}.". The folder is named like the moves, by `folderLabel` of `dialogs.ts`: `activeCharacters` or `folder.quoted`;
2. under it, `restore.setAside`, "The character it replaced was set aside in {path}.", with the full path of `RestoreResult.setAside` in a `code.path` (the text is cut around `{path}`). When `setAside` is null, `restore.notReplaced` instead.

## Settings window of the Backups tab

(`BackupSettings`; [`EF-COP-02`](../functional/functional-specification.md#ef-cop-02) to [`EF-COP-05`](../functional/functional-specification.md#ef-cop-05), [`EF-GIT-02`](../functional/functional-specification.md#ef-git-02), [`EF-GIT-03`](../functional/functional-specification.md#ef-git-03))

### Form

The body of the window scrolls. From top to bottom:

1. The introduction, folded behind one line (see below).
2. The enable checkbox (`label.check.main`, `backup.enabled`).
3. The backup folder. Under the field, an example shows the day's folder of the mode shown, `…/20261218-ROTW`: the date, then the suffix of the mode (`ROTW`, `ROTW-HC`, `EXPANSION`, `EXPANSION-HC`). The suffix is `ROTW` while the status is not read. The example follows a change of the mode shown.
4. The number of dated backups kept per game mode (`label.form-field.kept`, `keptCopies`), see [Backups kept](#backups-kept).
5. "When" (`fieldset.block`): at startup, during the game every N minutes, every day at a time (in two 24 h lists).
6. The "Git" block, see below.

Each field is a `.form-field`: its label `.field-label`, its input, its hint `.field-hint` (see [Shared classes](#shared-classes)).

**Introduction.** `button.link.intro-line`, "How the backups work" (`backup.introLine`), unfolds the text `p.intro` (`backup.intro`). Its `aria-expanded` follows. The choice is kept in `localStorage`, key `backupIntro`: `open` or `closed`. Any other value leaves it folded.

**Disabled blocks.** The "When" and "Git" blocks are disabled while the enable checkbox is not ticked (`fieldset[disabled]`). Each one then starts with the reason line `small.block-off.field-hint`: "Automatic backups are off." (`backup.automaticOff`). Only the fields and lists of a disabled block are dimmed (opacity 0.45). Its labels, its hints and its reason line keep their colour.

### Save and the mark of unsaved changes

The foot of the window (`.window-foot`) holds:

1. the mark `span.unsaved`, "Changes not saved" / « Modifications non enregistrées » (`backup.unsaved`), while the form is modified;
2. the button **Save** (`button.primary`, `backup.save`). The `form` scrolls, and the button stands outside it. The `form` attribute of the button names the `form`.

`typed` holds the settings that the form would send. `received` holds those it was filled with. The form is modified when the two differ. **Save** is disabled while the form is not modified, and while a save runs.

**Save** runs these steps:

1. When fewer dated backups will be kept, it asks a confirmation (see [Backups kept](#backups-kept)). A refusal stops here.
2. It sends the form with `saveBackup` of `config.ts` (`PUT /api/backup`).
3. On success, it keeps the answer with `keepOverview`, fills the form again and shows the toast "Backup settings saved" (`backup.saved`).
4. On a refusal, it shows the message in a toast (`toastError`). When the settings were modified elsewhere (`settingsChanged`), the form takes the configuration read again.

### Backups kept

([`EF-COP-04`](../functional/functional-specification.md#ef-cop-04), [`RG-COP-08`](../functional/functional-specification.md#rg-cop-08), Backlog task TASK-77)

The field `keptCopies` is a number field (`type="number"`, `min="0"`, `step="1"`). It stands outside the "When" and "Git" blocks, so it stays editable while automatic backup is not ticked. The reason is that the deletion also follows **Back up now**.

| Element | Key | English / French |
|---|---|---|
| label | `backup.keptCopies` | "Dated backups kept per game mode" / « Backups datés gardés par mode de jeu » |
| hint, first sentence | `backup.keptCopiesHint` | "Counted per game mode: each game mode keeps its most recent dated backups, up to this number." / « Décompte par mode de jeu : chaque mode de jeu garde ses backups datés les plus récents, jusqu’à ce nombre. » |
| hint, second sentence, in a `strong` | `backup.keptCopiesDeleted` | "After each backup, the older ones are permanently deleted (not sent to the Recycle Bin)." / « Après chaque backup, les plus anciens sont supprimés définitivement (sans passer par la corbeille). » |
| hint, third sentence | `backup.keptCopiesAll` | "0 = keep all backups." / « 0 = garder tous les backups. » |

- The hint is always visible under the field (`small.field-hint`). Its `strong` is in the colour of the text, semi-bold.
- The field is filled from the configuration kept by the front end, like the other fields (10 while no configuration is read).
- **Save** sends it with the other backup settings, as `Number(value) || 0`, like the interval of "When". So an empty field is sent as 0, and all dated backups are kept.
- The introduction (`backup.intro`) also says that, beyond this number, the oldest dated backups of each game mode are deleted.

**Confirmation of a lower number.** **Save** compares the number typed with `keptCopies` of the configuration kept (`confirmKeptCopies`):

| Number kept before | Number typed | Confirmation |
|---|---|---|
| any | 0 | none: every dated backup is kept |
| 0 | above 0 | asked |
| above 0 | lower | asked |
| above 0 | the same, or higher | none |

The confirmation is a `confirmDialog`:

- title `backup.keepFewerTitle`, "Keep fewer dated backups?" / « Garder moins de backups datés ? »;
- text `backup.keepFewerText` or `backup.keepFewerTextOne`, chosen by `tCount` on the number typed: each game mode will keep its {n} most recent dated backups. The older ones will be permanently deleted at the next backup, without the Recycle Bin;
- OK "Save" (`backup.save`), `danger`.

### Git block

The "Git" block is a `fieldset`. While automatic backup is not ticked, it is disabled and shows its reason line. It holds:

| Field | What it does |
|---|---|
| `git` checkbox | enables the git commit; disabled if no repository is detected |
| line of the detected repository `gitRepo` | the repository detected, see below |
| "Commit message" field `gitMessage` | 200 characters; see below |
| "SSH key (push)" field `gitSshKey` | path of a private key without a passphrase. Empty: the ssh configuration of the account running the application. Disabled like the message when `git` is not ticked |

The hint `backup.gitHint` ends the block. It says that the user must install Git for Windows, what is committed and when the push happens.

The line of the detected repository (`small.git-repo`) shows one of three texts:

| Text | Look |
|---|---|
| root, branch, remote branch or "commit only" | green (`--ok`) |
| "not in a git repository" | semi-bold, without a colour of its own |
| "git not found" / detection error | red (`error-text`) |

Default commit message:

- it is `defaultGitMessage` of `backups.overview`, served by the backend in the interface language. There is no constant on the front end;
- it is used as the placeholder, by the "Default message" button (disabled when the field already holds it), and by the `gitMessageExample` preview of an empty field;
- the preview is computed like the backend message (`git_sync` of `d2r-app`), with today's date and the "Manual" trigger;
- the word of this trigger comes from the key `backup.gitMessageExampleTrigger`. It is the word the backend writes in the message: "Manuelle" in French. The history of the backups shows the trigger in the masculine ("Manuel", key `backup.trigger.MANUAL`). The preview keeps the backend word on purpose.

The form follows the configuration kept (`config.backup`). It changes after a save, and when another interface language is saved:

| Form | What follows a new configuration |
|---|---|
| not modified | every field (`fillBackupForm`) |
| modified | the commit message alone, and only if the user did not modify it (`followGitMessage`) |

So a message being typed is never overwritten.

## Scans tab

([`EF-SCAN-04`](../functional/functional-specification.md#ef-scan-04), [`EF-SCAN-05`](../functional/functional-specification.md#ef-scan-05), [`EF-SCAN-08`](../functional/functional-specification.md#ef-scan-08), [`EF-SCAN-09`](../functional/functional-specification.md#ef-scan-09))

The tab is one page of two windows, in the shared layout [`.settings-page`](#shared-classes).

| Component | What it shows |
|---|---|
| `ScansView` | the page. It holds the main window "Scans of the saves" (`scans.title`) and `ScanSettings` |
| `ScanState` | the head of the main window: the last scan, the next one, **Scan now**, the introduction `scans.intro` |
| `ScanHistory` | the rest of the main window: the title, the box that hides the unchanged scans, the headers, the list of the scans, the pager |
| `ScanSettings` | the settings window: the scan interval, the live scan, **Save** |

Only the list of the scans scrolls (`.window-body`). The state, the title, the box, the hint on the counts, the headers and the pager stay visible.

### Reading of the scans

`scans.ts` holds the state shared by the parts of the tab. `scans` is a reactive object with six fields:

| Field | What it holds |
|---|---|
| `runs` | the paged history (`usePagedHistory`, see [Shared composables](#shared-composables)) |
| `hideUnchanged` | the history leaves out the unchanged scans (see [Filter of the scans](#filter-of-the-scans)) |
| `last` | the last scan recorded, whatever the page and the filter of the history. It is `null` before the first reading, or without a scan |
| `owners` | the owners that the Characters tab can open: those of the game mode shown. The key is the identifier of the owner, the value its type (`character` or `stash`) |
| `opened` | the Scans tab asked for the history at least once. `readScans()` sets it |
| `scanning` | an immediate scan was asked, and its answer is awaited |

| Function | What it does |
|---|---|
| `readScans()` | reads the current page of the history and, at the same time, the first line of the whole history (`api.scans(0, 1)`, never filtered). It rejects when one of the two readings fails |
| `refreshScans()` | does the same. On a failure, what was known stays, without a message |
| `setHideUnchanged(hide)` | turns the filter of the history on or off (see [Filter of the scans](#filter-of-the-scans)) |
| `readOwners()` | reads `api.characters()` and `api.stashes()`. On a failure, the known owners stay, without a message |
| `scanNow()` | the immediate scan, for **Scan now** and for the ⟳ button of the header (see [Immediate scan](#immediate-scan)) |
| `triggerLabel(trigger)` | the text of a trigger. An unknown trigger is written as it is |
| `contentRead(run)` | the content read by a scan: "3 characters · 1 stash · 1,234 items" |

Only the last reading started counts, for the history, for `last` and for `owners`. The late answer or failure of an older reading is dropped.

`ScansView` calls the readings:

| Reading | When |
|---|---|
| `readScans()` | when the tab is mounted. A failure shows an error toast |
| `refreshScans()` | every 5 s while the tab is shown, and at once when the user comes back to the tab (`usePolling`). `scanNow()` calls it too, once the tab was opened |
| `readOwners()` | when the tab is mounted, then at each new `store.revision`: the saves or the game mode changed. It reads two whole lists, so it does not run every 5 s |

### State of the scans

| Line | Content |
|---|---|
| `.last` | "Last scan: {date}" (`scan.last`), then the badge of the trigger |
| `.outcome` | "⚠ {n} unreadable files" (`scans.errors`, `.error-text`) if any, then `contentRead` |
| `.next` | the next automatic scan (`scan.next`), the continuous scan while the game runs (`scan.live`), or "automatic scan disabled" (`scan.off`) |

- The date and the trigger come from `scans.last`. They come from the status of the application (`store.status`) until the history is read.
- The block has the class `error` when the last scan has unreadable files.
- **Scan now** (`button.scan-now.primary`, `scans.runNow`) calls `scanNow()`. The hint under it is `scans.runNowHint`.
- The ⟳ button of the header has the same name and calls the same function. Its `title` has three lines: `scans.runNow`, the last scan, the next one. It has only the first line while the status is not known.

### Immediate scan

`scanNow()` serves two buttons: **Scan now** of the tab (`ScanState`) and ⟳ of the header (`App.vue`). It never rejects.

1. It sets `scans.scanning`. Both buttons are disabled while it is true.
2. It calls `api.rescan()`.
3. It has the views reload (`changed()` of `store.ts`).
4. It goes back to the first page of the history. It reads the history again (`refreshScans()`) only when the tab was opened (`scans.opened`).
5. It shows the toast "Scan done" (`rescan.done`).
6. It clears `scans.scanning`.

When the scan fails, an error toast replaces steps 3 to 5. The page shown stays the same.

### Filter of the scans

The box **Hide the unchanged scans** (`.filter`, `scans.hideUnchanged`) stands under the title of the history. Its hint is `scans.hideUnchangedHint`. The box is always shown, even above an empty list.

`setHideUnchanged(hide)` turns the filter on or off:

1. It sets `scans.hideUnchanged`.
2. It writes `true` or `false` in `localStorage`, key `d2r.scanHideUnchanged`.
3. It reads the first page of the history (`setPage(0)`).

When this reading fails, an error toast shows. The box keeps its new state, and the browser remembers it. The list and the pager still show the last page read, until a reading succeeds. The refresh every 5 s tries again.

When the interface loads, only the stored value `true` turns the filter on. Any other value leaves it off.

The server does the filtering:

- `api.scans(page, size, hideUnchanged)` sends `hideUnchanged=true` when the filter is on. It sends nothing when the filter is off.
- The server filters the scans before it cuts the pages ([api.md](api.md#histories)). So `HistoryPager` counts only the scans shown.

### Rows of the scans

Above the list, a hint (`scans.countsHint`) says what the counts cover:

- the content read is that of the game mode shown during the scan;
- the changed and removed saves count every mode.

The headers of the columns follow the hint (`scans.column.*`). While the history is empty, the hint and the headers are hidden. The list then gives one of these texts:

| Filter | Text |
|---|---|
| off | "No scan recorded." (`scans.historyEmpty`) |
| on | "No recorded scan has a change." (`scans.changedEmpty`) |

`li.day` gives the day of the scans under it (`formatDayOf`). It stands above the first scan of each day in the page.

A scan is a `li.history-row`. It holds a `details`. The `summary.row` of this `details` has five columns:

| Column | Content |
|---|---|
| Time | the local time with its seconds (`formatTime`) |
| Trigger | the badge `.trigger-badge` |
| Result | "16 changed, 0 removed" (`scans.written`, `scans.removed`), or "unchanged" (`scans.unchanged`). Then "⚠ 1 unreadable file" (`scans.errors`) if any |
| Content read (mode shown) | `contentRead` |
| Duration | `formatDuration` |

- A scan without change has the class `idle`. A scan with unreadable files has the class `error`.
- The headers and the list both reserve the room of the scroll bar (`scrollbar-gutter: stable`). So the headers stay over their columns.
- In a page of 1300 px or less, the content read goes on a second line (see [Paging](#paging)).

### Detail of a scan

`ScanRun.details` is a text of one line per file ([data-model.md](data-model.md#histories-and-backups)). `ScanHistory` turns it into two lists:

1. `ul.problems`: the unreadable files, one per line, each with its reason;
2. `ul.others`: the other files, in columns.

| Status of the API | Key | Text (en / fr) |
|---|---|---|
| `NEW` | `scans.status.NEW` | "added" / « ajoutée » |
| `MODIFIED` | `scans.status.MODIFIED` | "modified" / « modifiée » |
| `REWRITTEN` | `scans.status.REWRITTEN` | "counted again" / « recomptée » |
| `REMOVED` | `scans.status.REMOVED` | "removed" / « retirée » |
| `ERROR` | `scans.status.ERROR` | "unreadable" / « illisible » |

- **Name of a file.** It is an `OwnerLink` when `scans.owners` holds its identifier. Otherwise it is a plain text (`.owner`). It is shown without the leading "/" of the root folder.
- **Detail cut by the server.** Its last line is "…".
- **No detail.** `scans.noFileChange` says "No save added, modified or removed."
- **Last line** (`.files-title`):
  1. the saves read from disk and those taken from the cache;
  2. "Every save was counted again" (`scans.fullRewrite`) when `fullRewrite` is true (see [storage.md](storage.md));
  3. the saves folder.

### Settings of the scans

- Each setting is a `.form-field`: its label, its number input with its unit, its hint.
- The form is filled from the configuration kept, not from a request of its own ([Configuration kept by the front end](#configuration-kept-by-the-front-end)).
- **Save** sends the two settings with `saveSettings` of `config.ts` (`PUT /api/settings`, partial fields).
- **Save** stands in the foot of the window, outside the `form`. Its `form` attribute names the form.
- The form is modified when the settings it would send differ from those it was filled with. The mark `span.unsaved` then shows (`backup.unsaved`).
- **Save** is disabled while the form is not modified, and while a save runs.

## History of the Backups and Scans tabs

### Paging

- In these two tabs, the history is paginated on the server side (`HistoryPager`: "21–40 of 57", "« ‹ page 2 / 3 › »").
- The root of `HistoryPager` carries the shared class `.window-foot` (see [Shared classes](#shared-classes)). In the Backups tab, it is the foot of the History window. In the Scans tab, it is the foot of the main window.
- 20 / 50 / 100 rows per page (`PAGE_SIZES` of `pagedHistory.ts`, shared with `HistoryPager`). The size is kept in `localStorage`: `d2r.backupPageSize`, `d2r.scanPageSize`.
- A size read from `localStorage` is used only if it is one of `PAGE_SIZES`. Otherwise the size is 20. The API refuses a size outside 1 to 100 ([api.md](api.md#page-and-size-out-of-range)), so a stale or hand-edited value must not reach it.
- **Back up now** returns to the first page. So do **Scan now** of the Scans tab and the ⟳ button of the header.
- A history row stacks on several lines in a page of 1300 px or less (container query `settings-page`):

  | Tab | Lines |
  |---|---|
  | Scans | time, trigger, result and duration; then the content read, under the result |
  | Backups | date, trigger and duration; dated folders and result; then one line per cause of a failure |

  In the Scans tab, the header of the content read is then hidden.

### Refresh

- The forms are filled from the configuration kept, not from the refresh ([Configuration kept by the front end](#configuration-kept-by-the-front-end)).
- Only the state and the current page of the history are refreshed, every 5 s while the tab is displayed (`onActivated` / `onDeactivated`: the tabs are in the `KeepAlive`).
- In the Backups tab, `BackupView` holds this refresh for its four windows ([Reading of the state and of the history](#reading-of-the-state-and-of-the-history)).
- In the Scans tab, `ScansView` holds it for its two windows ([Reading of the scans](#reading-of-the-scans)).

### Shared composables

| Composable | File | What it does |
|---|---|---|
| `useCopiesLoading(key, fetch)` | `copiesLoading.ts` | loads the copies of the item under its card |
| `useListKeys(navigable, selected, listEl, rowSelector, resume)` | `listKeys.ts` | gives the `onKey` handler of the up / down arrows on a list of items, or of other lines that have an `id` |
| `useListSteps(navigable, selected, listEl, rowSelector, resume)` | `listKeys.ts` | gives the function `move(step)`. `useListKeys` uses this function. The list of the copies of the overlay calls `move` without a key event |
| `useNearEnd(list, end, ready, load)` | `nearEnd.ts` | calls `load()` when the end of a list is near. See [Next page loaded by itself](#next-page-loaded-by-itself) |
| `usePagedHistory(storageKey, fetchPage)` | `pagedHistory.ts` | holds the page read, the current page and the size |
| `usePolling(load, refresh)` | `polling.ts` | calls `load()` on mount, then `refresh()` every 5 s |
| `useSetInfo(setKey, onFailure)` | `setInfo.ts` | loads the pieces of a set and their owners, for `SetPanel` and the card of the overlay |
| `useStatusPolling()` | `statusPolling.ts` | reads the status regularly, then updates what follows it: the settings and `store.revision` |

`App` and `OverlayApp`, the roots of the two pages, use `useStatusPolling`.

`useCopiesLoading` is used by `UniquePanel` and `RunewordPanel` ([Copies of a unique or a runeword](#copies-of-a-unique-or-a-runeword)). It:

- calls `fetch(key())` when the key is not null, again on a new key and at each `store.revision`;
- empties the answer on a new key only;
- drops the answer and the failure of an older request;
- sends the failure of the last request to `toastError`.

`useListKeys` is used by `SheetItems`, `ItemsView` and `OverlaySearch`. Its handler:

- selects the previous or the next item of `navigable()`;
- stops at the first and at the last item;
- when `navigable()` holds no selected item, goes on from the position that `resume(step)` gives in this list (cases below);
- scrolls the row `rowSelector` of `listEl` into view;
- leaves its arrows to a drop-down list (`SELECT`).

`step` is 1 for ↓ and -1 for ↑. Two positions given by `resume` are outside the list:

| Position | Item taken |
|---|---|
| -1 | the first item, with ↓ and with ↑ |
| just after the last item | the last item, with ↑ |

`ItemsView` passes a computed as `selected`. Its setter is `goTo`. Only the arrows go through it. A click on a row sets the selection directly, so it opens and closes no group.

The `resume` of `OverlaySearch` always gives -1. The two other components give their own `resume`:

| Component | Function | First position it looks for | Otherwise |
|---|---|---|---|
| `ItemsView` | `startOf` | around the group whose banner was clicked last | the item of `resumeFrom` |
| `SheetItems` | `startOf` | the row that has the focus, even when no card was closed | around the group whose title was clicked last |

- In `ItemsView`, `resumeFrom` gives the item whose card the ✕ has just closed, while its row keeps the focus. When it gives no item, `startOf` gives -1. The arrow then takes the first item. The section [Keyboard](#keyboard) gives the cases of `startOf`.
- In `SheetItems`, a chosen item in a folded group is not in `navigable()`. `startOf` then gives the position around this group. The cases of `startOf` are in [List of items by location](frontend-character-sheet.md#list-of-items-by-location).

`usePagedHistory`:

- `load()` goes back to the last page when the current one became empty. It rejects when the API fails;
- only the last request started counts;
- the late answer of an older request is dropped. It changes neither the rows nor the page;
- the late failure of an older request is dropped too. `load()` does not reject, and no error is shown;
- `setPage` / `setSize` serve `HistoryPager`, and they show the error;
- `setSize` keeps the first displayed row visible.

`usePolling`:

- the timer stops when the tab is deactivated or unmounted;
- the tab is refreshed at once when it comes back.

The scan interval is not in ⚙ Settings: `SettingsDialog` points to the Scans tab.

## Settings

(`SettingsDialog`, ⚙ of the header)

### Configuration kept by the front end

(`config.ts`, [`EF-REG-03`](../functional/functional-specification.md#ef-reg-03))

The front end reads the settings once and keeps them in `config`, a reactive state of `config.ts`:

| Field | Content |
|---|---|
| `loaded` | the configuration has been read |
| `settings` | the `Settings` of `GET /api/settings` |
| `backup` | the backup settings of `GET /api/backup` |
| `version` | the `settingsVersion` they were read at (see [api.md](api.md#version-of-the-settings)) |

**When the configuration is read.** The application and the overlay both use `useStatusPolling` of `statusPolling.ts`. After each reading of the status, it calls `ensureConfig(status.settingsVersion)`:

| Situation | What `ensureConfig` does |
|---|---|
| nothing read yet | reads `api.settings()` and `api.backup()` together |
| the version of the status is the one kept | nothing |
| the version of the status differs (a change made elsewhere, or the backend restarted: its number starts again at 1) | reads both again, once, without a message |
| the reading fails (backend stopped) | keeps what it had and tries again at the next status |
| the two readings answer two different versions | keeps nothing and tries again at the next status |

`reloadConfig()` reads both again, whatever the version kept. It serves after an import of the data, whose answer does not carry the settings (see [Data tab](#data-tab)). A failure keeps what it had, like `ensureConfig`.

No other code calls `api.settings()`: showing a screen, switching the game mode, a change of `store.revision` and the periodic refresh send no request for the settings.

**Saves.** Every save goes through `config.ts`, which sends the version kept in `settingsVersion`:

| Function | Used by | What it keeps |
|---|---|---|
| `saveSettings(patch)` | the Settings window, the Scans tab, `GameModePicker`, `OverlaySettings` | the `Settings` answered and their version. When the interface language changed, it also reads `api.backup()` again, because the default commit message follows the language |
| `saveBackup(patch)` | `BackupSettings` | the backup settings answered and their version |

**A save refused with [`SETTINGS_CHANGED`](api.md#settings-changed)** (`settingsChanged(e)` recognises it):

1. `config.ts` reads the configuration again;
2. the error goes on to the form;
3. the form shows the message of the backend in an error toast, and fills itself with the configuration read again. The Settings window keeps the fields that the user changed.

`GameModePicker` puts its selectors back on the mode shown. `OverlaySettings` shows the message in its view, without a toast.

**How each form follows the configuration kept:**

| Form | When `config` is replaced |
|---|---|
| Settings window | only the fields that the user did not change take the new values. The foot says so (see [Changes not saved](#changes-not-saved)) |
| Scans tab | it is filled again only when the scan interval or the live scan changed |
| `BackupSettings` | a form without change is filled again entirely. Of a modified form, only the commit message follows, and only if it was not edited |
| `GameModePicker`, `LogList` | they read [`gameModeLocked`](configuration.md#gamemodelocked) and [`logLevel`](configuration.md#loglevel) in `config.settings` |

`useFloatingCards` reads [`maxFloatingCards`](configuration.md#maxfloatingcards) in `config.settings`, at each opening of a card. No form changes this key.

### Window of the settings

The window is a `PopWindow` with `tall` and `closable`, 1000 px wide on every tab (see [Window over the page](#window-over-the-page-popwindow)).

- It is a `role="dialog"`, named by its title "Settings" (`settings.title`).
- It takes the focus when it opens. So Escape works at once, and Tab stays inside it.
- Escape closes it when nothing has changed. With changes not saved, a question comes first (see [Changes not saved](#changes-not-saved)).
- Its tab bar is in the slot `head` of the `PopWindow`: it stays above the content, which scrolls.
- Its buttons are in the slot `foot`: they stay visible under the content.
- With `tall`, the window fills the height of the page. It does not move when the height of a tab changes.
- It emits `close` when it closes.
- It also emits `openTab`, with `scans` or `backup`, when the user follows a link of the note `settings.scanMoved`. `App.vue` then opens this tab.

### Tabs of the Settings window

The window has three tabs:

- they form a `div.subtabs` with `role="tablist"` (see [Tabs and sub-tabs](#tabs-and-sub-tabs));
- each tab is a `role="tab"` button with `aria-selected`;
- the content is in a `role="tabpanel"`;
- keyboard: Tab, then Enter or Space.

| Tab | Key | Content |
|---|---|---|
| General / Général | `settings.tab.general` | the form of the settings (below); open first |
| Log / Journal | `settings.tab.log` | `LogPanel` (below) |
| Data / Données | `settings.tab.data` | `DataPanel` (below) |

- The tab chosen is not remembered: the window always opens on General.
- The form stays mounted under the other tabs (`v-show`). So it keeps what was typed and not saved. **Save**, in the foot, submits the form from every tab.
- `LogPanel` and `DataPanel` are mounted only while their tab is shown (`v-if`). So each opening of the Log tab reads the log again. The tab then shows the log of the application, with its first filters.
- On the Log tab, the `role="tabpanel"` has the class `fills`. It takes the height of the content, so only the table scrolls. Under 240 px, the tab scrolls too.

### Fields

The form is a grid of two columns (`.columns`). Each column holds groups. A group is a `section.group` with its title in a `h4.group-title`:

| Column | Groups |
|---|---|
| left | `settings.group.saves`, `settings.group.languages`, `settings.group.characters` |
| right | `settings.group.gameMode`, `settings.group.collection`, `settings.group.log`, then the note `settings.scanMoved` |

- A text field or a list is in a `.form-field`. Its label is a `.field-label`. Its hint is a `.field-hint`.
- A checkbox is in a `.form-field` too. Its label is a `label.check`, without `.field-label`. Its hint is a `.field-hint`.
- The two languages share one `.field-hint`. It is under them, outside their `.form-field`.
- The hint of the saves folder gives the Windows path only. A folder given at the start has another hint ([below](#saves-folder-given-at-the-start)).
- The note is a `SlottedText`. Its two tab names are `button.link` (see [Text with elements inside it](#text-with-elements-inside-it-slottedtext)).

| Field | What it does |
|---|---|
| saves folder | the folder of the saves. It is disabled when the folder is [given at the start](#saves-folder-given-at-the-start) |
| interface language | one `<option>` per entry of `LANGUAGES` |
| item language | one `<option>` per entry of `LANGUAGES` |
| mule pattern | checked in the browser too: an invalid pattern shows its `.error-text` and is not saved |
| log level (`settings.logLevel`, hint `settings.logLevelHint`) | one `<option>` per entry of `LOG_LEVELS` of `api.ts` (`error`, `warn`, `info`, `debug`), named by `log.level.<level>`, see below |
| checkbox `settings.showMiscItems` (`label.check`, hint `settings.showMiscItemsHint` under it) | bound to the [`showMiscItems`](configuration.md#showmiscitems) setting (`false` by default): lists the miscellaneous items (potions, tomes, scrolls, keys, arrows and bolts, throwing potions, ears, quest items) in the item lists |
| checkbox `settings.gameModeLocked` (`input.lock`, hint `settings.gameModeLockedHint` under it) | bound to the [`gameModeLocked`](configuration.md#gamemodelocked) setting: "Lock the game mode" ([`EF-MOD-03`](../functional/functional-specification.md#ef-mod-03)). The window sends neither `gameKind` nor `hardcore` |
| checkbox `settings.datedCollections` (`input.dated`, hint `settings.datedCollectionsHint` under it) | bound to the [`datedCollections`](configuration.md#datedcollections) setting (`true` by default, and until the settings are read): "Dated collections" ([`EF-COL-16`](../functional/functional-specification.md#ef-col-16)) |

The log level field:

- is bound to the [`logLevel`](configuration.md#loglevel) setting, `info` until the settings are read ([`EF-JRN-02`](../functional/functional-specification.md#ef-jrn-02));
- has a hint that gives the hierarchy of the levels (Error > Warning > Information > Debug).

For the miscellaneous items, the backend filters the item lists through the scan. The front end only sends the setting.

### Saves folder given at the start

([`EF-REG-05`](../functional/functional-specification.md#ef-reg-05))

`savesDirImposed` of the `Settings` says that the folder was [given at the start](configuration.md#priority) of the application. `SettingsDialog` reads it in `config.settings` (`imposed`).

| Part | Without a given folder | With a given folder |
|---|---|---|
| field | editable | `disabled`. It shows the `savesDir` of the settings, the folder in use |
| hint | the Windows path, inside the `label` | `settings.savesDirImposed`, under the `label` |
| link from the field to the hint | none: the hint is a part of the `label` | `aria-describedby` |
| `changes` | the folder counts like any field | the folder never counts |
| Save | sends the folder | sends the other fields, without `savesDir` |

### Changes not saved

`SettingsDialog` keeps two copies of its eight fields (`FIELDS`):

| State | Content |
|---|---|
| `form` | what the fields show |
| `received` | the values of the configuration when they were last read |

`changes` lists the fields that differ between the two, in the order of the screen. The spaces around the mule pattern do not count. A saves folder [given at the start](#saves-folder-given-at-the-start) does not count either. The text `settings.<field>` gives the name of a field.

| Place | Display | Keys |
|---|---|---|
| foot, left, with changes | `.unsaved`: the number of changes, then the names of the fields in bold | `settings.unsaved`, `settings.unsavedOne` |
| foot, left, without a change | `.no-change` | `settings.noChange` |
| beside the label of a changed field | `.badge.changed` | `settings.changed` |
| General tab | `.tab-mark`: a gold dot, `role="img"` with a name | `backup.unsaved` |

**Closing.** `requestClose()` closes the window. These actions call it:

- Cancel and Close;
- the ✕ of the title;
- Escape;
- a press on the veil;
- the links of the note.

With changes, it asks a confirmation first (`confirmDialog`). Keys `settings.closeTitle`, `settings.closeText`, `settings.closeConfirm`. When the user cancels, the window stays open.

**Configuration read again.** The window watches `config.settings`. When it is replaced:

1. each field that the user changed keeps its value. A typed saves folder is lost when the folder is now [given at the start](#saves-folder-given-at-the-start);
2. every other field takes the new value;
3. `.reread` (`role="status"`, key `settings.reread`) appears above the buttons when a field of the form has another value in the new configuration than in the previous one.

`.reread` is hidden while a save runs. The answer of a save is not a change made elsewhere.

```mermaid
flowchart TD
  replaced["config.settings replaced"] --> each{"field changed by the user?"}
  each -->|yes| given{"saves folder, now given at the start?"}
  given -->|no| kept["it keeps what was typed"]
  given -->|yes| taken
  each -->|no| taken["it takes the new value"]
  replaced --> differs{"a field of the form has a new value?"}
  differs -->|yes| note[".reread in the foot"]
  differs -->|no| silent["nothing is said"]
```

### Buttons of the dialog

- **Save** sends every field of the form in one `PUT /api/settings` (`saveSettings` of `config.ts`), then refreshes the status and closes. It does not send a saves folder [given at the start](#saves-folder-given-at-the-start). A save refused with [`SETTINGS_CHANGED`](api.md#settings-changed) leaves the window open. The untouched fields take the settings read again.
- **Turning the dated collections off.** When the setting kept is on and the box is unticked, Save first asks a confirmation (`confirmDialog`). Keys `settings.datedCollectionsOffTitle`, `settings.datedCollectionsOffText`, `settings.datedCollectionsOff`. It says that:
  - the dated collection in progress and the trophies are kept;
  - nothing is recorded in them while the setting is off;
  - what is found meanwhile never counts.

  Cancelled, nothing is saved and the window stays open. Turning them on, or leaving them as they are, saves without a confirmation.
- After a save, `changed()` moves the revision: the Collection tab consults again. The backend scans at once when `datedCollections` changes.
- Cancel, the ✕ of the title, Escape and a press on the veil close without saving. With changes, a question comes first (see [Changes not saved](#changes-not-saved)).
- Scan and backup settings are in their tabs (`settings.scanMoved`).
- The foot of the window is the same on the three tabs. Its buttons depend on the changes:

  | Changes | Buttons of the foot |
  |---|---|
  | at least one, or a save running | "Cancel", then "Save" (`primary`) |
  | none | a framed "Close" button |

- The form of the General tab has the id `settings-form`. "Save" stands outside the form, in the foot. It is a `type="submit"` button with `form="settings-form"`, so it submits the form.
- The window has the height of the page. When the content of a tab is taller, the content scrolls inside the window and the buttons stay visible. Figures: [ui-design.md, Dialogs](ui-design.md#76-dialogs-settingsdialog-aboutdialog-dialoghost-itemmovedialog).

### Log tab

(`LogPanel`, `LogList`, [`EF-JRN-03`](../functional/functional-specification.md#ef-jrn-03), [`EF-JRN-04`](../functional/functional-specification.md#ef-jrn-04))

`LogPanel` holds a sub-tab bar (`.subtabs`). The bar has one sub-tab per entry of `LOG_SOURCES` of `api.ts`:

| Sub-tab | Key | Log shown |
|---|---|---|
| Application / Application, open first | `log.source.application` | the log of the application |
| Overlay / Overlay | `log.source.overlay` | the log of the overlay |

- `LogList` shows one log. Its prop `source` names it.
- Each sub-tab has its own `LogList`, in a `<KeepAlive>`. So each one keeps its filters while the Log tab stays open.
- A `LogList` reads its log each time its sub-tab opens (`onActivated`).

What `LogList` shows:

| Part | What it does |
|---|---|
| filter "Minimum level" / "Niveau minimal" (`log.minLevel`) | the four levels, see below |
| `.summary` | one line under the filters. The next three rows are its three parts |
| number of events (`log.shown`, `log.shownOne`) | "The last 200 events, the most recent on top." Hidden before the first answer, for an empty answer, and when the reading fails |
| counts (`log.errors`, `log.warnings` and their `One` keys) | the errors and the warnings of the events shown, in bold. Hidden in the same cases |
| level written (`log.writtenLevel`, a `SlottedText`) | "Level written at present: Information (General tab)", see below |
| filter "Category" / "Catégorie" (`log.category`) | "All categories" (`log.allCategories`, not sent), then the `categories` of the answer |
| "Refresh" (`log.refresh`) | reads the log again |
| "Open the logs folder" (`log.openFolder`) | `api.openLogFolder()` (`POST /api/logs/open-folder`); a failure is shown as an error toast, a success shows nothing |
| table | one block per day, the most recent on top, see below |
| rows `tr.entry.error` and `tr.entry.warn` | a red or yellow edge. The level and the message of an error are in `.error-text` |
| "Show more events" (`log.showMore`, `button.more`) | asks for 200 more events, see below |
| "Details (n)" (`log.details`) | on an event that has continuation lines: a `small` framed button with `aria-expanded` that unfolds them in a row under the event |

What differs on the Overlay sub-tab:

| Part | Application | Overlay |
|---|---|---|
| filter "Category", column "Category" of the table | shown | not shown. `category` is not sent, and the `categories` of the answer are not used |
| filter "Minimum level", when it opens | on the level written | on Information. The overlay always writes from this level |
| level written, marks "(not written at present)" | shown | not shown. The [`logLevel`](configuration.md#loglevel) setting has no effect on the overlay |
| `source` in the request | not sent | `overlay` |
| empty answer | `log.empty` | `log.overlayEmpty` or `log.empty`, see the states below |

The "Minimum level" filter of the Application sub-tab:

- opens on the level written, or on Debug while the settings are not read;
- is always sent to the API (`level=debug`);
- names each entry as a minimum (`log.minLevel.<level>`), as on the Overlay sub-tab: "Debug and more serious", "Information and more serious", "Warning and more serious", "Error only";
- wraps an entry below the level written in `log.notWritten` ("… (not written at present)"). That entry stays selectable.

The level written:

- is the [`logLevel`](configuration.md#loglevel) setting;
- is shown only once the settings are read;
- names the General tab in a `button.link`, which emits `openGeneral`. `SettingsDialog` then opens the General tab and focuses the field of the log level.

A block of the table holds:

- a row `tr.day` with the date;
- one row per event, with its time, level, category and message. The Overlay sub-tab has no category.

The API answers the oldest event first. `LogList` reverses the list.

The "Show more events" button:

- stands after the oldest event;
- is shown only when the answer is full;
- disappears at `MAX_LOG_LINES` events. This constant of `api.ts` is 1000, the limit of the route.

How the panel works:

- **Loading.** `LogList` calls `api.logs(filter)` (`GET /api/logs`) when its sub-tab opens, when a filter changes, on "Show more events" and on Refresh.
  - The level written is the [`logLevel`](configuration.md#loglevel) of the configuration kept (`config.settings`).
  - While the settings are not read, the lines still show, without the level written and without marks on the entries. No error message is added.
  - Each reading folds the details again.
  - `LogList` always sends the parameter `lines`. It is 200 at first. It keeps its value when a filter changes and on Refresh.
- **Level.** The level of a line is shown translated (`log.level.<level>`), not as the `ERROR` of the file.
- **Entries below the level written.** The order of the levels is the order of `LOG_LEVELS` of `api.ts`, from the most to the least serious. An entry is marked when it comes after the level written in that list. It is not disabled: the file may hold older lines, written when the setting was lower.
- **States.**

  | State | Display |
  |---|---|
  | before the first answer | `loading` |
  | empty answer | `log.empty` ("No lines" / "Aucune ligne") |
  | empty answer on the Overlay sub-tab, filter on Information or Debug | `log.overlayEmpty` ("The overlay has not written any event yet." / "L'overlay n'a encore écrit aucun événement."). At these levels, the filter hides nothing that the overlay writes |
  | the reading fails | `log.loadError` in `.error-text`, cleared by the next successful reading |

- **`api.ts`.** `LogLevel` and `LOG_LEVELS`, `LogSource` and `LOG_SOURCES`, `LogEntry`, `LogView { entries, categories }`, `LogFilter { source?, level?, category?, lines? }`, `MAX_LOG_LINES`. `request()` answers `undefined` to a 204, the answer of `openLogFolder`.

### Data tab

(`DataPanel`, `DataImportDialog`, `dataImport.ts`)

The export and the import of the data of the application: the settings, the collections (dated collections and trophies included), the favourite lists and the histories of the scans and of the backups. The export also holds the log of the overlay. The import leaves it out. The export does not hold the move buffer, the versions set aside nor the log of the application.

| Element | Content | Key |
|---|---|---|
| `.export` | block "Export": what the export holds (`.held`), then what it does not hold (`.left-out`). The log of the overlay is in the first list. The log of the application and the saves of the game are in the second one | `data.group.export`, `data.holds`, `data.holds.*`, `data.leavesOut`, `data.leavesOut.*` |
| `.export button.primary` | "Export the data…": clicks the hidden link of the export, see below | `data.export`, `data.exportHint` |
| `.import` | block "Import": how the import works, then the rule (`ImportRule`). The rule is shown before a file is chosen | `data.group.import`, `data.importText`, `data.import.rules`, `data.import.noCopy` |
| `.import button` | "Import data…": clicks the hidden `input[type=file]` (`accept=".zip,application/zip"`) | `data.import` |
| `.files` | block "Where the files are": what the data folder holds, then "Open the logs folder" (`api.openLogFolder()`). A failure is shown as an error toast | `data.group.files`, `data.filesText`, `log.openFolder` |
| `.progress` (`role="status"`) | "Reading the file…", while the zip is inspected | `data.inspecting` |
| `.inspect-error.error-text` | the message of a refused inspection; no window is opened | none: the message of `ApiError` |

The hidden link is `<a :href="api.dataExportUrl()" download>`. It points to `GET /api/data/export` and uses no `fetch`. The backend names the file (`Content-Disposition`).

While an inspection runs, the buttons of the export and of the import are disabled.

A file chosen runs these steps:

1. **Reset of the field**: the `input` is emptied at once, so that the same file can be chosen again (otherwise no `change` comes).
2. **Inspection**: `api.inspectDataImport(file)` (`POST /api/data/import/inspect`). Nothing is written. A previous `.inspect-error` is cleared.
3. **Window**: `DataImportDialog` opens with the file and the `DataImportInspection` answered.
4. **Import**, on "Import" only: `importData(file, dated)` of `dataImport.ts`, the same file. `dated` is the choice between the dated collections, absent when none was asked.

```mermaid
flowchart TD
  choose["file chosen, field emptied"] --> inspect["api.inspectDataImport: nothing written"]
  inspect -->|refused| inspectError[".inspect-error in the tab, no window"]
  inspect -->|answered| dialog["DataImportDialog: content and what it replaces"]
  dialog -->|Cancel, Escape, veil| closed["window closed, nothing written"]
  dialog -->|"a dated collection in conflict"| choice[".dated-choice: Import waits for the choice"]
  choice -->|"Import, once chosen"| run
  dialog -->|Import| run["importData of dataImport.ts"]
  run -->|"DATED_COLLECTION_CHOICE_REQUIRED, no choice sent"| choice
  run -->|success| reread1["settings, status and views read again"]
  reread1 --> toast["success toast with the counts, kept until closed; window closed"]
  run -->|DATA_IMPORT_WRITE_FAILED| reread2["settings, status and views read again"]
  reread2 --> importError[".import-error in the window, kept open"]
  run -->|other refusal| importError
```

**Window `DataImportDialog`.** Its props are `file` and `inspection`. `file` is the zip, a `File`. The window shows its name. The window emits `close`. It is mounted inside the Settings window.

The window is a `PopWindow` with `nested`, 640 px wide (see [Window over the page](#window-over-the-page-popwindow)):

- with `nested`, Escape closes the import window only, not the Settings window under it;
- when the import window closes, the focus returns into the Settings window (see [Focus kept in a window](#focus-kept-in-a-window-focustrapts)).

The window has three parts:

| Part | Slot of `PopWindow` | What it holds |
|---|---|---|
| the content, which scrolls | default | every element from `.file-name` to `.histories` |
| the messages, above the buttons | `message` | `.progress` and `.import-error` |
| the buttons | `foot` | `.waiting`, `button.cancel` and `button.danger` |

`button.cancel` is marked `autofocus`. The `PopWindow` gives it the focus without scrolling. So the window opens at its top, on the title, the file, the rule and the question.

| Element | Content | Keys |
|---|---|---|
| title of the window | "Import data" | `data.import.title` |
| `.file-name` | the name of the zip | none |
| `.origin` | the date of the export (`formatDate` of `exportedAt`) and the version of the application that made it | `data.import.origin` |
| `ImportRule` (`.replaces`) | the two rules of the import, in a frame with a red edge, see below | `data.import.rules`, `data.import.noCopy` |
| `.dated-choice` (when a row has `choiceRequired`, or when the backend asked for the choice, whatever the setting) | `.question`, then two radio buttons: "Keep those in progress" (`keep`) and "Take those of the zip. Those in progress are set aside." (`replace`). One choice for the whole file. "Import" stays disabled until a radio button is chosen | `data.import.choiceQuestion`, `data.import.choiceKeep`, `data.import.choiceReplace` |
| `.settings` | one row, detailed under this table | `data.import.settings`, `data.import.settings.true`, `data.import.settings.false`, `data.import.settingsPaths` |
| `.collections` (only when the file holds one) | one row per collection: `.mode` (`modeName` of `gameMode.ts`), `.imported` (`collectionSummary` of `collection.ts`: start and finds of the file), `.current` (`currentCollectionSummary` of `collection.ts`: start and finds of the current collection of that mode, or "not started", or "cannot be read") | `data.import.collections`, `data.import.imported`, `data.import.current`, `collection.restore.summary`, `collection.restore.summaryOne`, `collection.restore.notStarted`, `collection.restore.unreadable` |
| `.fate` in a collection row | "replaces the current one", or nothing, see below | `data.import.replacesCollection` |
| `.fewer` in a collection row | when the current collection is started and the imported one holds fewer finds: a warning with both numbers | `data.import.fewer` |
| `.dated` (only when the file holds a dated collection or trophies that end one, and the setting "Dated collections" is on) | one row per game mode, in the order of `datedCollections`, detailed under this table | `data.import.dated`, `data.import.datedImported`, `data.import.datedFate.*`, `data.import.datedWon` |
| `.trophies` (only when the setting "Dated collections" is on and a mode of `trophies` holds at least one trophy) | one row per game mode, in the order of `trophies`, detailed under this table | `data.import.trophies`, `data.import.trophiesInFile`, `data.import.trophiesInFileOne`, `data.import.trophiesNew`, `data.import.trophiesNewOne`, `data.import.trophiesNoneNew` |
| `.lists` (only when the file holds one) | one row per favourite list: `.mode`, `.name`, `.fate`: "replaces the existing list" (`exists`) or "new" | `data.import.lists`, `data.import.list.true`, `data.import.list.false` |
| `.histories` (only when the file holds one) | one row per history: `.name` (scans or backups), `.fate`: "replaces the current history" or "new" | `data.import.histories`, `data.import.history.<history>`, `data.import.historyFate.true`, `data.import.historyFate.false` |
| `.progress` (`role="status"`) | "Importing the data…", while the import runs; both buttons are disabled meanwhile | `data.import.running` |
| `.import-error.error-text` | the message of the last refused import, cleared by the next try. It wraps anywhere (`overflow-wrap: anywhere`), so a long path stays in the window | none: the message of `ApiError` |
| `.waiting` | why "Import" is disabled, at the left of the buttons, until a radio button is chosen. It describes the button (`aria-describedby`) | `data.import.choiceMissing` |
| `button.cancel` | "Cancel": closes without writing. It takes the focus at opening, without scrolling. So Enter does not start the import, and Escape closes at once | `cancel` |
| `button.danger` | "Import": the import, `danger` since nothing is kept of what is replaced | `data.import.confirm` |

Escape and a press on the veil close the window too, without writing.

The two rules of `ImportRule`:

- the files listed replace those of the application, without a copy of what they replace;
- what the file does not hold is kept.

Every row has the same grid:

- the element is on the left;
- `.fate` is on the right. `.fate.replaced` is in `--warn`. It marks what replaces something. It also marks the text "your choice above" of a dated collection;
- the details (`.sub`) are under the element.

The row of `.settings`:

| The file | `.fate` | Details |
|---|---|---|
| holds the settings | "replace the current settings" | the note on the paths of another computer |
| does not hold them | "not in the file: the current settings are kept" | none |

`.fate` of a collection row:

| Current collection | Text |
|---|---|
| cannot be read | "replaces the current one" |
| has another start or another number of finds | "replaces the current one" |
| not started, or the same | none |

A row of `.dated` holds:

- `.mode`;
- `.imported`: the start of the dated collection of the file. None when the file brings only trophies (`startedAt` null);
- `.fate`: what becomes of it (table below);
- `.in-progress`: the dated collection in progress, when the user chooses between the two (`data.import.datedInProgress`, `data.import.datedInProgressUnreadable`);
- `.won`: a warning, when a trophy of the file ends the dated collection in progress (`currentWonAsTrophy`).

`.fate` of a row of `.dated`, the first case that matches:

| Case | Text | Key |
|---|---|---|
| `alreadyTrophy` | not put back: a trophy has its start date | `data.import.datedFate.alreadyTrophy` |
| `choiceRequired` | your choice above | `data.import.datedFate.choice` |
| same start date as the one in progress | replaces the one in progress | `data.import.datedFate.sameStart` |
| otherwise | put back | `data.import.datedFate.putBack` |

A row of `.trophies` holds:

- `.mode`;
- `.count`: the number of trophies of the file for that mode, such as "3 trophies in the file" or "1 trophy in the file";
- `.fate`, in `--muted`: how many of them are new, such as "2 new" or "1 new". It says "already there" when none is new.

A mode with 0 trophies in the file has no row. A mode can have a row here without a row in `.dated`.

A known limit comes from the backend. When the trophies of the data folder cannot be read, the inspection counts them as none. The window then shows every trophy of the file as new. The import is then refused, and its message shows in `.import-error`.

The setting is read from `config.settings` when the window opens. An import can change it, and the result must match what the user saw.

| Outcome of the import | What the user sees |
|---|---|
| success | a success toast, detailed under this table. The toast stays until the user closes it (`toast` with `ms` null). The window closes |
| refusal [`DATED_COLLECTION_CHOICE_REQUIRED`](api.md#dated-collection-choice-required), no choice sent | a dated collection started since the inspection. The window shows `.dated-choice`, and its first radio button takes the focus. "Import" waits for the choice, then sends it. No `.import-error`. Nothing is read again |
| refusal [`DATA_IMPORT_WRITE_FAILED`](api.md#data-import-write-failed) (some files may have been written) | the message in `.import-error`. The window stays open. The front end reads everything again, as after a success |
| any other refusal ([`DATA_IMPORT_NOT_AN_EXPORT`](api.md#data-import-not-an-export), [`DATA_IMPORT_UNREADABLE_FILE`](api.md#data-import-unreadable-file), [`DATA_IMPORT_RUNNING`](api.md#data-import-running), [`BACKUP_RUNNING`](api.md#backup-running), [`BACKUP_DELETION_RUNNING`](api.md#backup-deletion-running), [`COLLECTION_RESTORE_RUNNING`](api.md#collection-restore-running), [`PAYLOAD_TOO_LARGE`](api.md#payload-too-large)…) | the message in `.import-error`. The window stays open. Nothing is read again |

The success toast `data.import.done` holds, in this order:

1. the settings "replaced" or "kept" (`data.import.doneSettings.<settings>`);
2. the number of collections, favourite lists and histories written;
3. one sentence group per game mode, when the dated collections are shown or the user made a choice. Each group reads "Game mode {mode}. {outcome}" (`data.import.doneDated`).

How the groups are built:

- The groups follow the rows of `datedCollections`. Their sentences come from `datedOutcomeSentences` of `collection.ts`.
- A mode of `trophies` with `trophiesAdded` above 0 adds "Trophies added: {count}." (`collection.restore.trophiesAdded`, the sentence of the restore). It goes at the end of the group of its mode.
- A mode without a row in `datedCollections` gets its own group after the others.
- A mode with nothing to say has no group.
- The outcome sentences start with a capital, so the mode is a sentence of its own.

**What is read again after an import that wrote** (`importData` of `dataImport.ts`), without reloading the page, in this order:

1. the settings and the backup settings: `reloadConfig()` of `config.ts`. The forms that follow `config` fill themselves again. In the General tab of the Settings window, a field changed and not saved keeps its value;
2. the status: `refreshStatus()` of `store.ts`. Its language becomes the interface language, as after a save of the settings, so the toast is already in that language;
3. every view that follows `store.revision`: `changed()`:

   | Store or view | What happens |
   |---|---|
   | `collection.ts` | the Collection tab consults the collection again when it is shown, otherwise at its next showing |
   | `favourites.ts` | the favourite lists are read again while a view follows them, otherwise when the first one mounts |
   | histories of the Scans and Backups tabs | refreshed when their tab is shown again (`usePolling`) |
   | sheets and lists | read again, like after any change |

## About

(`AboutDialog`, [`EF-ETAT-03`](../functional/functional-specification.md#ef-etat-03))

The ⓘ button of the header opens a window.

- The button is `ghost`, right after ⚙ (see [Header](#header)).
- The window is a `PopWindow`, 540 px wide (see [Window over the page](#window-over-the-page-popwindow)). It is a `role="dialog"` named by its title.

From top to bottom:

1. the title `about`, in the title strip of the window;
2. a `header`:
   - the application icon (`/favicon.svg`, as the logo of `App`, `aria-hidden`);
   - the name "D2R Save Manager" (`h2.name.app-name`), not translated, like the title of the header;
   - "Version {version}" (`p.version`, `about.version`, `Status.version`), absent as long as no status was read;
3. the state of the version (`.state`). It comes from `versionState` (see [New version](#new-version)). It is absent while the check is running:

   | `versionState` | Text | Second line, around a link to the releases | Button |
   |---|---|---|---|
   | `latest` | `about.latest` | none | none |
   | `newer` | `update.available` | `about.newerHint` | "Download" (`update.download`), a link `a.button.primary` to the page of the release |
   | `unchecked` | `about.unchecked` | `about.uncheckedHint` | none |

   The text of the second line holds the mark `{releases}`. The link takes the place of this mark. Its label is `about.releases`;
4. two groups of links (`GROUPS`). Each group has a title (`h4.section-title`) and a list (`ul.links`). The title names the list. A row holds the link, then its hint (`.where`):

   | Group | Link | Hint | Target |
   |---|---|---|---|
   | `about.help` | `userGuide` | `about.guideHint` | `/user-guide.pdf`, downloaded (`USER_GUIDE` of `links.ts`) |
   | | `about.issues` | `about.issuesHint` | `…/issues` |
   | `about.sources` | `about.license` | `about.licenseHint` | `…/blob/main/LICENSE`, the text of the licence |
   | | `about.thirdParty` | `about.thirdPartyHint` | `…#sources-and-licences`, the section of the README that lists the components and their licences |
   | | `about.repository` | `about.repositoryHint` | the GitHub repository (`REPOSITORY` of `links.ts`) |
   | | `about.releases` | `about.releasesHint` | `…/releases` |

5. in the foot of the window, a framed "Close" button (`close`). It is marked `autofocus`, so it takes the focus on opening.

- The link to the guide downloads a file. Every other link opens in a new tab (`target="_blank"`, `rel="noopener"`).
- In the groups, a link that opens in a new tab ends with the arrow `ExternalIcon` (`aria-hidden`).
- The backend serves no licence. That is why the links to the licences lead to GitHub.
- The anchor `#sources-and-licences` comes from the title "Sources and licences" of the README. If this title changes, the address in `AboutDialog` must change too.

Escape and a press on the veil close the window too.

## New version

(`UpdateBanner`, `updateCheck.ts`, [`EF-ETAT-04`](../functional/functional-specification.md#ef-etat-04))

### When it checks

- `UpdateBanner` is mounted in `App`, right after the red (`banner.offline`) and yellow (`banner.noSaves`) banners.
- It calls `checkForUpdate(version)` once per page load, when the store status first gives `version`. A later status, even with another version, asks nothing.

### State of the check

`updateCheck.ts` keeps the result in `updateCheck`. The banner, the About window and the header read it through two computed values:

| Value | What it gives |
|---|---|
| `newerRelease` | the published release when it is newer than `Status.version`, even if the user ignored it. Otherwise `null` |
| `versionState` | `latest`, `newer` or `unchecked`. `null` while the check is running |

Both values follow the version of the status. The user can install the update while the page is open. `newerRelease` then becomes `null` without a new request.

### `latestRelease(version)`

`latestRelease(version)` (`updateCheck.ts`):

1. asks `https://api.github.com/repos/Eikoo33/D2RSaveManager/releases/latest` (`fetch`, `Accept: application/vnd.github+json`);
2. reads `tag_name` and `html_url`;
3. returns the release.

| Case | Result |
|---|---|
| the current version has a pre-release part (`0.9.0-beta`) | `null`, no request |
| a network error, a non-2xx answer, a body that is not JSON or lacks the two strings, a tag that is not made of numbers | `null`, without any message nor console output |

`isNewer` compares two versions made of numbers separated by dots (`/^\d+(\.\d+)*$/`). It compares them number by number. Missing numbers count as 0.

### The banner

`.banner.update` has the shape of `.banner` in `App`, which applies to the root of the component. Its colours and contrasts: [ui-design.md, Banner](ui-design.md#banner).

It holds:

1. the text (`.said`), made of two sentences:
   - `update.available`, in semi-bold: "Version {version} is available." / "La version {version} est disponible.";
   - `update.current`: "You have version {version}." / "Vous avez la version {version}.";
2. a framed link (`a.button.small`), `update.download` ("Download" / "Télécharger"). It opens `html_url` in a new tab;
3. pushed to the right, a text button (`button.small.ignore`), `update.dismiss` ("Ignore this version" / "Ignorer cette version").

"Ignore this version" hides the banner and stores the version in `localStorage` (`d2r.dismissedVersion`, `dismissVersion` / `dismissedVersion`). The banner is not shown again for that version, only for a newer one. The dot of the header does not read this key. So it stays (see [Header](#header)).

## Navigation

([`EF-NAV-01`](../functional/functional-specification.md#ef-nav-01), [`EF-NAV-02`](../functional/functional-specification.md#ef-nav-02))

- Every owner name is an `OwnerLink`: a clickable character or shared stash name that opens its sheet.
- The name has a permanent thin underline. The place that follows it (`detail`) is underlined only on hover and focus.
- In the read-only sheet of a backup, it is plain text, with its `plain` prop (see the [backup mode](frontend-character-sheet.md#backup-mode) of the character sheet).
- `openOwner(type, id, itemId?)` opens the sheet, selects the item and expands its group or tab.

## Views loaded on demand

([`ENF-09`](../functional/functional-specification.md#enf-09))

A build puts each tab and the character sheet in a JavaScript file of its own. The browser loads this file the first time the view is shown.

| Module | What it does |
|---|---|
| `views` (`views.ts`) | names the file of each view, as an `import()`: `characters`, `items`, `collection`, `transfer`, `backup`, `scans`, `characterSheet` |
| `onDemand(loader)` (`onDemand.ts`) | makes a component from one of these entries, with `defineAsyncComponent` of Vue. The component takes the props and the events of the view |
| `ViewLoading` | the text "Loading…" (`loading`) |
| `ViewFailed` | the error (`view.failed`) and the button "Reload the page" (`view.reload`) |

```mermaid
flowchart TD
  A[A view is shown for the first time] --> B[The browser asks for its file]
  B --> C{Loaded within 200 ms?}
  C -- yes --> D[The view]
  C -- not yet --> E[ViewLoading]
  E -- loaded --> D
  B -- failed --> F[ViewFailed]
  E -- failed --> F
  F -- Reload the page --> G[The page starts again on the same tab]
```

**Where they are used.** `App` makes the six tabs. `CharactersView` makes the character sheet. `BackupSheet` imports `CharacterDetail` directly. So the file of the sheet comes with the Backups tab.

**First tab.** The tab shown at the start is the last one chosen. So no tab is in the two files loaded at the start (see "Shared code" below). The application asks for the file of the first tab as soon as it starts.

**Measured time.** A load from the same machine ends well before the 200 ms. So "Loading…" does not show. The measure:

- **How:** a build served by `d2r-server` on the same machine, opened five times in headless Edge. Each time, the browser had an empty cache.
- **First tab:** its files arrive in 9 to 14 ms.
- **Each other tab and the character sheet:** 6 to 31 ms from the click to the view in the page.
- **"Loading…"** never showed after a click.

**Failure.** The usual cause is an update of the application while the page is open. The files of the former build are gone, and the page still asks for them. Asking again would fail again. Only a new page knows the new names. So the button reloads the page (`location.reload()`). The browser always checks `index.html` with the server before it uses it (`cache_rule` of `d2r-server`).

**Opening a view on a target.** `store.navigate` and `store.openFavourites` keep the request until the view reads it (see [Global state](#global-state)). A view that is not loaded yet reads it after its load:

- `TransferView` reads `store.openFavourites` as soon as it is mounted.
- `CharactersView` first reads its lists of characters and shared stashes. It then reads `store.navigate` and opens the sheet (`applyNavigation`).

The prop `focus` gives the character sheet the item to select. The sheet selects this item once it has read its items.

**Tab left before its file is loaded.** The `KeepAlive` of `App` has `:include="/./"`. This pattern matches every name. A view has no name before its file is loaded. So it is not kept alive yet, and leaving the tab removes it. Without this pattern, Vue would mount the view behind the tab shown. The Collection tab would then mark its finds as seen. A loaded view is kept alive.

**Styles.** The style sheets are not split with the views. `vite.config.ts` puts them in two files. Both are loaded with the page, in this order:

1. `component-styles`, the scoped styles of the components;
2. `global-styles`, `style.css` then `textures.css`.

So a rule of `style.css` or `textures.css` wins over an equally specific rule of a component. A style sheet loaded with its view would come last, and its rule would win. The development server loads the style sheets that way. A page can then look different there. The build is right.

**Shared code.** The code that several views use goes into files of its own. The build names each of these files after one of its modules.

The page of the application loads two JavaScript files at the start:

- `index-*.js`: the header, the settings, the dialogs;
- `ButtonIcon-*.js`: Vue, the texts of the interface and the shared modules `i18n.ts`, `api.ts` and `store.ts`. It is the largest file.

The other shared files are loaded with the first view that needs them (see [Size of the JavaScript files](../development/development.md#size-of-the-javascript-files)).

## Archive badges

(`FolderBadge`, `FolderIcon`)

Every badge that names an archive folder is a `FolderBadge`. It renders:

1. the `span.badge.archived`;
2. the folder pictogram `FolderIcon` (`aria-hidden`, 1em, stroke `currentColor`, 4 px before the text through the `gap` of `.badge`);
3. its text (`span.folder-name`).

Its text comes from one of two places:

| Given by the parent | Text shown | Tooltip |
|---|---|---|
| the prop `folder` | the name of the folder alone | the sentence `items.archivedIn` ("Archived in “x”"). A `.sr-only` text gives it to a screen reader too |
| the default slot | the slot | the `title` of the parent, if any |

The badge is never wider than its place. A text that is too long ends with "…". In a line of copies, the badge has a maximum width:

| List of copies | Maximum width of the badge |
|---|---|
| `CopyList` | 50 % of the line |
| `CollectionEntryDetail` | 40 % of the line, which also holds the class of the owner |

So the owner stays readable beside the badge.

It is used by:

- the header of `CharacterDetail`, with the slot: "Archived in {folder}" / « Archivé dans {folder} », and the same text as `title`;
- the hidden-folder badge of `CharactersView`, with the slot;
- the sheet of a backup (`BackupSheet`), with the slot: "Backup of {date}";
- the result rows of the Items tab (`ItemResultRow`);
- the top band of an item card (`ItemCardColumn`), for an item of an archived owner;
- the copies of `SetPanel`, `UniquePanel` and `RunewordPanel` (through `CopyList`);
- the copies of a collection entry (`CollectionEntryDetail`).

The other places give the prop `folder`.

`FolderIcon` (the closed folder, `viewBox 0 0 20 20`) is the single drawing of an archive folder. `FolderSidebar` also uses it for its archive entries (class `icon`).

## Header

(`App.vue`, [`EF-ETAT-01`](../functional/functional-specification.md#ef-etat-01), [`EF-ETAT-02`](../functional/functional-specification.md#ef-etat-02))

The block `.icons` of the header carries three buttons (`button.ghost`) and one link (`a.ghost`, the "?"). They look the same. Each one holds its sign (`span.sign`, `aria-hidden`), then its word (`span.word`).

| Sign | Word | What it opens or does |
|---|---|---|
| ⟳ | `header.scan`, "Scan" / "Scanner" | "Scan now", the first line of its `title` (see [Immediate scan](#immediate-scan)) |
| ? | `header.guide`, "Guide" | the user guide (below) |
| ⚙ | `settings` | the settings |
| ⓘ | `about` | the [About](#about) window |

The ⓘ button carries a dot (`span.news`, `role="img"`) while `newerRelease` is not `null`:

- the dot stays when the user ignores the version;
- the `title` and `aria-label` of the dot are `update.available`;
- the button itself has no `aria-label`, because it would hide the dot from a screen reader.

### Tabs of the header

The tabs of the header are the buttons of `nav.tabs` (`role="tablist"`), one per entry of `TABS` of `App.vue`, in this order:

| Tab | View | Key of its label |
|---|---|---|
| Characters | `CharactersView` | `tab.characters` |
| Items | `ItemsView` | `tab.items` |
| Collection | `CollectionView` | `tab.collection` |
| Transfer | `TransferView` | `tab.transfer` |
| Backups | `BackupView` | `tab.backup` |
| Scans | `ScansView` | `tab.scans` |

- Each tab is a `role="tab"` button. The tab shown has `aria-selected="true"`, which gives it the look of the open tab (see [Tabs and sub-tabs](#tabs-and-sub-tabs)).
- The file of a view is loaded the first time its tab opens (see [Views loaded on demand](#views-loaded-on-demand)).
- The loaded views stay alive between two tabs (`KeepAlive`).
- Their scroll positions are kept too. See [Scroll position kept behind another tab](#scroll-position-kept-behind-another-tab).
- The Collection tab carries the **badge of the novelties** of the collection of the mode shown, see below.
- The last tab chosen is kept in `localStorage`, key `tab`, and opened again at the next start. An unknown value falls back on Characters.
- A request to open a sheet (`store.navigate`) switches to Characters.
- A request to open the favourites (`store.openFavourites`) switches to Transfer. The callers are in [Navigation to the favourites](frontend-item-move.md#navigation-to-the-favourites).

The badge of the novelties:

- shows `collectionNovelties` of the status, only when it is greater than 0;
- is a `span.badge.novelties` with `role="img"`, after the label and a space;
- has the number as its text. Its `title` and `aria-label` say it in words: "3 new finds" (`collection.novelties`), or "1 new find" (`collection.noveltiesOne`). So the name of the tab reads "Collection 3 new finds";
- is cleared by consulting the tab (see [State of the collection](#state-of-the-collection)).

The "?" is a link, not a button:

- `<a class="ghost" href="/user-guide.pdf" download="D2R-Save-Manager-user-guide.pdf">`. The attributes `href` and `download` come from `USER_GUIDE` of `links.ts`. The About window uses them too;
- the browser downloads the PDF served with the front end (`frontend/public/user-guide.pdf`), without any script;
- its `title` and `aria-label` are `userGuide`: "User guide (PDF)", "Guide utilisateur (PDF, en anglais)", since the guide exists only in English.

`style.css` gives `a.ghost` the look of `button.ghost` (see [ui-design.md, Header of the application](ui-design.md#header-of-the-application)).

### Scroll position kept behind another tab

([`EF-NAV-03`](../functional/functional-specification.md#ef-nav-03))

The browser forgets the scroll position of an element that leaves the page. `App.vue` keeps the positions of the whole tab, with the functions of `keptScroll.ts`. A component has nothing to do for its areas that scroll, unless their content can be replaced (`data-shows`, below).

1. The user clicks a tab, or a link of the settings window to a tab. `setTab` calls `keepScroll(root)` before the view leaves the page. `root` is `div.content`. `keepScroll` notes the position of each element that is not at its top left.
2. Vue shows the other view.
3. `putBackScroll(root)` runs after `nextTick`, before the browser draws. It puts the elements of the view back at the position noted.

A `WeakMap` holds the positions, by element. An element removed meanwhile is forgotten with its position. Nothing listens to the scrolls.

| Case | Position on the way back |
|---|---|
| the results or the saves were read again | the one the user left |
| `data-shows` of the element has changed | the top |
| the game mode shown has changed (`forgetScroll`) | the top, for every tab behind the one shown |
| the tab is opened by `store.navigate` or `store.openFavourites` | the top |

In the last case, `openTab` shows the view without `putBackScroll`. After `store.navigate`, the view then scrolls to what was asked for. After `store.openFavourites`, it shows the list asked for from its top.

An element can stay in the page when its content is replaced. Such an element says what it shows in the attribute `data-shows`:

| Element | `data-shows` |
|---|---|
| grid of the characters (`CharactersView`) | the folder |
| sheet of a character (`CharacterDetail`) | the tab shown |
| results of the Items tab (`ItemsView`) | `searches`, the number of new searches shown |
| items of a favourite list (`FavouriteEntries`) | the name of the list |

A new area whose content can be replaced behind another tab gets this attribute too.

The Collection tab reads its collection after its return. When the collection chosen no longer exists, the global one takes its place at the position kept.

### Game mode

([`EF-MOD-01`](../functional/functional-specification.md#ef-mod-01) to [`EF-MOD-03`](../functional/functional-specification.md#ef-mod-03))

The block `.mode` of the header, shown once the status is read, holds three lines:

| Line | Content |
|---|---|
| `.mode-shown` | the mode shown, read from `status.gameMode`, written in full: "Reign of the Warlock · Softcore". Its `title` is `gameMode.shown`. A choice not yet switched never changes it. When the game mode is locked, a padlock comes before the mode (see below) |
| `GameModePicker` | the two selectors and the "Switch" button |
| the counters | characters, stashes and items of the mode shown |

`GameModePicker`:

| Element | What it does |
|---|---|
| `select.kind` | one option per entry of `GAME_KINDS` of `api.ts` (`expansion`, `rotw`), named by `gameMode.kind.<kind>` |
| `select.hardcore` | "Softcore" / "Hardcore" (`gameMode.hardcore.false` / `.true`), the same words in both languages |
| button "Switch" / "Basculer" (`gameMode.switch`) | `switchMode()`: saves `{ gameKind, hardcore }` with `saveSettings` of `config.ts`, reads the status again, then `changed()` so that every view reads again. Disabled while the selectors hold the mode shown, and during the switch |

- The status is the reference: after a switch, the selectors take the mode of `status.gameMode`, even when it is not the mode asked.
- When the status shows another mode than the one asked, an info toast (7 s) names both: `gameMode.notShown`, "Expansion, Hardcore could not be shown: Reign of the Warlock, Softcore is shown instead." / « Expansion, Hardcore n'a pas pu être affiché : Reign of the Warlock, Softcore est affiché à la place. ». A mode asked and shown, even without any save, gives no message.
- The selectors follow the mode shown each time it changes.
- The lock: `GameModePicker` reads [`gameModeLocked`](configuration.md#gamemodelocked) in the configuration kept (`config.settings`). The selectors and the button are rendered only when it is `false`: nothing before the settings are read. A save of the Settings window replaces the configuration kept, so the header follows at once.

The padlock of a locked game mode:

- `App.vue` reads the same setting (`modeLocked`). The mode counts as not locked while the settings are not read.
- When the mode is locked, the block `.mode` gets the class `locked`, and `.mode-shown` starts with `span.padlock`.
- The padlock is an inline SVG in a `span` with `role="img"`. The tip is on the `span`, because a browser ignores the `title` of an `svg`.
- Its `title` and `aria-label` are `gameMode.locked`: "The game mode is locked. Unlock it in the settings." / « Le mode de jeu est verrouillé. Déverrouillez-le dans les paramètres. »

#### Mode shown without any save

`gameMode.ts` holds what the views share about the mode:

| Export | What it gives |
|---|---|
| `modeName(mode)` | the name of a mode in the interface language, `gameMode.name` built from `gameMode.kind.*` and `gameMode.hardcore.*`: "Reign of the Warlock, Hardcore" |
| `sameMode(a, b)` | true when both modes have the same kind of game and the same hardcore flag |
| `noSaveInMode` | a computed text, `gameMode.noSave`: "No save in Reign of the Warlock, Hardcore." / « Aucune sauvegarde en Reign of the Warlock, Hardcore. », when the mode shown (`status.gameMode`) is absent from the modes that have saves (`status.gameModes`). `null` otherwise, and while the status is not read |

Where an empty mode would leave a blank area or a misleading text, the view shows `noSaveInMode` instead:

| View | Place | Text replaced |
|---|---|---|
| Characters, active folder or archive folder | the `.empty` text of the cards (the drop hint of an archive folder stays under it) | `chars.empty` |
| Characters, shared stash | the `.empty` text in the place of the sheet | `stash.none` |
| Items | the `.empty` text of the results | `items.none` |
| `ItemSearchPicker` (Transfer › Favourites, adding items) | the `.empty` text after a search | `items.none` |
| Transfer › Move | `p.no-save` (muted) above the windows, since the owner panels have nothing to offer | nothing (a new line) |
| Backups, Restore window | the `.empty` text of the dated backups, when there is none | `restore.none` |

The other empty texts stay, since they are right in an empty mode:

- the buffer (`buffer.empty`);
- the favourite lists (`favourites.empty`): each mode has its own;
- the Collection: each mode has its own collection, started or not;
- the Scans history: it covers every mode.

### Hardcore banner

(`HardcoreBanner.vue`, [`EF-MOD-04`](../functional/functional-specification.md#ef-mod-04))

An inline SVG (`viewBox 0 0 24 34`): a red banner torn at the bottom, with a white skull. It is `role="img"`. Its `aria-label` and `<title>` are `t('hardcore')`.

| Where | Size | Place |
|---|---|---|
| `CharacterCard` | 20 × 28 px | hanging from the top edge, 8 px from the right edge |
| header of `CharacterDetail`, the read-only sheet of a dated backup included | 26 × 37 px | hanging from the top edge, just before ✕ |

It replaces the "HC" / "Hardcore" pills. The "Dead" pill stays.

## Buttons

| Kind | Class |
|---|---|
| a button that carries text | the `button` style of `style.css`; `small` for the compact version |
| an icon-only button | `ghost` |

- Which button takes which kind, and the exceptions: [ui-design.md, Buttons and controls](ui-design.md#5-buttons-and-controls).
- The tests check that a text button does not have the `ghost` class.

## Error messages

([`ENF-06`](../functional/functional-specification.md#enf-06))

- The text of an error takes the global class `.error-text`, which applies the variable `--error` of `style.css`.
- Do not redefine a local red for an error message.
- The colours (`--error`, `--red`, the light text on a red background, the yellow of warnings) and where each is used: [ui-design.md, Colours with a meaning](ui-design.md#colours-with-a-meaning) and [Text of the messages](ui-design.md#text-of-the-messages).

## Folders of the components

The components are in `frontend/src/components/`, one folder per screen. The folder `common/` holds what several screens share. No component is at the root of `components/`.

| Folder | What goes there |
|---|---|
| `shell/` | the application itself: the choice of the game mode, the About window, the new version banner |
| `characters/` | the Characters tab: its list, its cards, its left-hand menu |
| `character-sheet/` | the sheet of a character: its frame and its Overview, Character, Mercenary and Quests tabs |
| `character-sheet/skills/` | the Skills tab of the sheet |
| `character-sheet/statistics/` | the statistics of the sheet and the detail of a value |
| `stash/` | the sheet of a shared stash |
| `items/` | the Items tab: its search, its results, its export |
| `collection/` | the Collection tab |
| `transfer/` | the Transfer tab itself. It holds the three sub-tabs. The folder also holds what the Move and Favourites sub-tabs share |
| `transfer/move/` | the Move sub-tab: the owners, the buffer, the panel of the favourites |
| `transfer/favourites/` | the Favourites sub-tab |
| `transfer/spare/` | the Sort out sub-tab |
| `backups/` | the Backups tab |
| `scans/` | the Scans tab |
| `settings/` | the Settings window |
| `overlay/` | the overlay above the game, the page `overlay.html` |
| `common/` | the general parts: a window, a pager, an icon, the text of a view that loads. They know no item and no character |
| `common/owner/` | the characters and the shared stashes on several screens: their rows, names, folders and badges |
| `common/item-card/` | the card of an item and its blocks |
| `common/item-layout/` | the grids, the dolls and the layouts of items |
| `common/item-list/` | the list of items, and the marks, icons and buttons of an item |
| `common/item-move/` | the move of the picked items |

To choose the folder of a new component, take the first case that applies:

| Case | Folder |
|---|---|
| it is a general part, which knows no item and no character | `common/`, even with one screen today |
| one screen uses it | the folder of this screen |
| two screens or more use it | the folder of its topic in `common/` |

- A component used only by another one stays with it. The Backups tab opens the whole character sheet, but the parts of the sheet stay in `character-sheet/`.
- A component that gets a second screen moves to `common/`.
- The test `<name>.test.ts` stays beside its component. A style sheet in a file of its own stays beside the components that load it.
- Two components never have the same name, even in two folders. A test of `localStyles.test.ts` checks it.
- A new tab goes into `views.ts` too. See [Views loaded on demand](#views-loaded-on-demand).

## Shared components

Several screens draw the same elements. Each of these elements exists once, as one component or one module of `frontend/src/`. Every screen that shows the element uses it. Their look is in [ui-design.md](ui-design.md).

| Component or module | What it draws or does |
|---|---|
| `PopWindow.vue` | the window that opens over the page |
| `focusTrap.ts` | the keyboard focus kept in the window on top |
| `lastInput.ts` | what moved the focus last, the pointer or Tab, for the checkboxes shown on hover |
| `escape.ts` | what Escape may have to close first: an open window, a floating element that has the focus. The search field that Escape empties. Escape on a tab. The parts of a sheet that Escape closes together |
| `DialogHost.vue` | the window of a question: confirmation, warning, question with a field |
| `ViewSelector.vue` | the choice among a few views, with their counts |
| `LegendRow.vue` | a row of samples that starts with the word "Legend" |
| `GoldLine.vue` | the gold of a character or of a shared stash, on one line |
| `PickMark.vue` | the tick of an item picked for a move, on its tile, and of a ticked favourite |
| `ItemCardColumn.vue` | the card of an item, a column of blocks |
| `ItemPicture.vue` | the picture above the name of an item. See [Text of a reference item](#text-of-a-reference-item-referenceitemtext) |
| `ReferenceItemText.vue` | the text of a [reference item](#text-of-a-reference-item-referenceitemtext), described from the game tables |
| `CardTools.vue` | the fold button, the pin and the ✕ in the corner of a card |
| `OwnerPortrait.vue` | the portrait of the owner in the band of a card: a class, or a chest for a shared stash |
| `CopyList.vue` | the copies of an item, one line each |
| `draggableCard.ts` | a floating card moved by its top band |
| `floatingPlace.ts` | the place where a floating card opens, beside what it describes or above its window |
| `floatingCards.ts` | several floating cards on one page: opening, pin, fold, limit, front card, closing |
| `sheetCards.ts` | the cards and the chosen item of a sheet (character or shared stash). See [Several floating cards](#several-floating-cards-usefloatingcards) |
| `hoverCards.ts` | the floating cards that open at the hover of an item. See [Cards of the hovered items](#cards-of-the-hovered-items-usehovercards) |
| `cardAutoClose.ts` | the closing of a card 0.5 second after it is left. See [Card that closes by itself](#card-that-closes-by-itself-usecardautoclose) |
| `rereadItem.ts` | an item found again in a new read of its owner |
| `keptScroll.ts` | the scroll positions of a tab, kept behind another one. See [Scroll position kept behind another tab](#scroll-position-kept-behind-another-tab) |
| `nearEnd.ts` | the next rows of a list, loaded when its end is near. See [Next page loaded by itself](#next-page-loaded-by-itself) |
| `wholeRows.ts` | the number of rows that a list shows whole, without a scroll. See [Last finds](#last-finds) |
| `bufferPlace.ts` | the owner and the place of an item of the buffer, for its tile and for its card. See [frontend-item-move.md](frontend-item-move.md#place-of-a-buffer-entry-bufferplacets) |
| `weaponSets.ts` | the two views of the choice of the weapon set, and a text or a level with its set |
| `BinIcon.vue` | the drawn bin of a button that deletes something: a favourite list, a dated backup |
| `BackButton.vue` | the button that goes back to what was shown before. See [Back button](#back-button-backbutton) |
| `ButtonIcon.vue` | the icon of an action, before the text of a button. See [Icon of a text button](#icon-of-a-text-button-buttonicon) |
| `SelectAllButton.vue` | the button "Select all" or "Unselect all" of a selection. See [`SelectAllButton`](#selectallbutton) |
| `ExternalIcon.vue` | the arrow after the text of a link that opens another site: About window, new version banner |

### `SelectAllButton`

`SelectAllButton` is the button "Select all" or "Unselect all" of a selection. It holds the drawing of the box, the label and the style.

| Prop | Without it | With it |
|---|---|---|
| `ticked` | "Unselect all" (`chars.unselectAll`), with an empty box | "Select all" (`chars.selectAll`), with a ticked box |

- The parent gives the `title`, the `disabled` state and the click.
- `CharactersView`, `FavouriteEntries` and `FavouritesPanel` use both forms. `MoveSelectionBar` uses "Unselect all".
- `CharactersView` tightens the sides of the button in its narrow list.

### Back button (`BackButton`)

`BackButton` goes back to what was shown before. It is a `button.back.small`. It holds the icon `back` of [`ButtonIcon`](#icon-of-a-text-button-buttonicon), then its text (slot). The icon is an arrow with two right angles. Its size is 15 px. It is 7 px before the text. The parent listens to its `click`.

| Used by | Text | Goes back to |
|---|---|---|
| `FavouriteLists` | `favourites.itemFilterClear`, "Show every list" | every favourite list |
| `BackupRestore` | `restore.backToCopies`, "All backups" | the dated backups |
| `QuestDetails` | `quests.summary.back`, "Summary" | the summary of the quests |
| `SkillDetails`, on the Skills tab | `quests.summary.back`, "Summary" | the summary of the skills |

For an aura of the mercenary, `SkillDetails` shows a plain button "Close" instead. This button closes a detail.

### Icon of a text button (`ButtonIcon`)

`ButtonIcon` draws the icon of an action. It holds every drawing, one per name. Its only prop is `name`, of the type `ButtonIconName`. The look and the meaning of each icon are in [ui-design.md, Rules](ui-design.md#rules).

| `name` | Used by |
|---|---|
| `move` | `MoveSelectionBar`: "Move to…" and "Move to {owner}" |
| `addToList` | `MoveSelectionBar`: "Add to a list…" |
| `unfold`, `fold` | `CollectionWall`: "Expand all" and "Collapse all" |
| `buffer` | `FavouritesPanel` and `FavouriteEntries`: "Put in the buffer". `SpareView`: "Put all in the buffer" |
| `emptyBuffer` | `BufferPanel`: "Empty the buffer" |
| `backUp` | `BackupState`: "Back up now" |
| `restore` | `CollectionSelector`: "Restore a backup…". `CollectionRestoreDialog` and `BackupSheet`: "Restore" |
| `newDated` | `CollectionSelector`: "New dated collection" |
| `delete` | `CollectionSelector`: "Delete the dated collection" |
| `newFolder` | `FolderSidebar`: "New folder" |
| `toActive` | `CharacterDetail`: "Back to active characters" |
| `exportFile` | `ExportMenu`: "Full export". `DataPanel`: "Export the data…" |
| `importFile` | `DataPanel`: "Import data…" |
| `resetFilters` | `ItemsView`: "Reset filters" |
| `openScreen` | `FavouriteEntries`: "Open Move" |
| `remove` | `FavouriteEntries`: "Remove from the list", the text button of an item not found. `BufferPanel`: "Remove from the buffer", the text button of an unverified reference |
| `add` | `ItemSearchPicker`: "Add". `FavouriteLists` and `FavouriteListMenu`: "Create" |
| `defaultText` | `BackupSettings`: "Default message" |
| `refresh` | `ScanState`: "Scan now". `LogList`: "Refresh". `ItemsView`: "Retry". `ViewFailed`: "Reload the page" |
| `openFolder` | `BackupState`: "Open the backup folder". `LogList` and `DataPanel`: "Open the logs folder" |
| `back` | `BackButton` |

- The icon is the first child of its `<button>`, before the text. The rule `button:has(> .button-icon)` of `style.css` then sets both on one line. A button needs no class for it.
- `moveBuffer.ts` holds the drawings of the buffer. `BUFFER_TRAY` is the tray alone. `BUFFER_ICON` is the tray with its arrow. The icon `emptyBuffer` of `ButtonIcon` adds a cross to `BUFFER_TRAY`.
- `sharedIcons.ts` holds two drawings. `ButtonIcon` shares each one with another component. `BIN_ICON` is the bin of `BinIcon` and of the icon `delete`. `ACTIVE_CHARACTERS_ICON` is the crossed arrows of `FolderSidebar` and of the icon `toActive`.
- The files loaded at the start hold `ViewFailed`. So they hold `ButtonIcon` too. The icon of "Reload the page" shows even when the file of a view cannot be loaded.
- A new action gets a new name in `ButtonIcon`. An action that already has an icon takes the same name.
- `BinIcon` is the bin of the icon-only buttons.
- `SelectAllButton`, `FolderIcon`, `ExternalIcon` and `BufferToggle` keep their own drawings.

### Text with elements inside it (`SlottedText`)

`SlottedText` writes a text of the dictionaries with elements inside it, such as a link or a word in bold.

- Its prop `text` is the text, read with `t()`.
- The slot `name` takes the place of each `{name}` left in the text.
- The sentence stays whole in each dictionary. So each language orders it as it needs.

```vue
<SlottedText :text="t('settings.scanMoved')">
  <template #scans><button type="button" class="link">…</button></template>
  <template #backups><button type="button" class="link">…</button></template>
</SlottedText>
```

### Window over the page (`PopWindow`)

`PopWindow` is the only window that opens over the page. Every dialog of the application is built on it (see [The seven windows](#the-seven-windows)). No other component draws a veil, the frame of a dialog nor `aria-modal`.

It renders, from the outside in:

1. `div.backdrop`: the veil, which covers the page;
2. the window `.dialog`: a `div`, or a `form` with `tag="form"`. It has `tabindex="-1"`, its `role` and `aria-modal="true"`;
3. `h3.dialog-title`: the title strip, only with a `title`;
4. `button.ghost.close`: the ✕ over the right end of the strip, only with `closable`. Its name is "Close" (`close`), as `aria-label` and `title`;
5. the slot `head`;
6. `div.dialog-body`: the content, which scrolls inside the window;
7. `div.dialog-foot`: the slot `message`, then `div.actions` with the slot `foot`. The foot stays visible. A window with a `height` has no foot.

| Prop | Type | What it does |
|---|---|---|
| `width` | number, required | the width of the window in px. The window is narrower in a page that is too narrow |
| `height` | number, optional | the height of the window in px, for a content that is a whole sheet. The window is lower when the page is not high enough. Without it, the window has the height of its content |
| `title` | text, optional | the title of the strip. It names the window (`aria-labelledby`). Without it, there is no strip and the caller gives an `aria-label` |
| `closable` | boolean | shows the ✕ of the title strip. It is used with a `title` |
| `tag` | `'div'` (default) or `'form'` | with `form`, the window is a form, submitted by a button of its foot |
| `role` | `'dialog'` (default) or `'alertdialog'` | the role of the window |
| `nested` | boolean | the window is inside another window: Escape closes this one only (the event is stopped) |
| `above` | boolean | the window is above the other windows, and keeps the focus over a window opened after it |
| `tall` | boolean | the window fills the height of the page, less 72 px. Its foot stays at the bottom. It does not move when the height of its content changes |

| Slot | Where it goes |
|---|---|
| `head` | above the content, out of the scroll: a tab bar, for instance |
| default | the content, which scrolls |
| `message` | above the buttons, in the foot |
| `foot` | the buttons |

| Event | When |
|---|---|
| `close` | Escape, a press on the veil, or a click on the ✕. A press inside the window does not close it |

- The sheet of a backup can keep Escape for itself, when something is open in it. It also keeps the key when its filter has the focus and holds a text. `PopWindow` then does not hear the key.
- `PopWindow` prevents the default action of Escape. So the character sheet under the window stays open ([Escape and the character sheet](#escape-and-the-character-sheet)).
- The attributes and the other listeners that the caller gives go to the window, not to the veil. This is how `DialogHost` gives its `aria-label` and its `@submit`.
- The layer of the veil is `z-index: 90`, and 100 with `above`.
- The size of the window is counted with `--screen-width` and `--screen-height` (see [Zoom of the page](#zoom-of-the-page)).
- With a `height`, the window has the class `sized`. Its `.dialog-body` fills the window, has no padding and does not scroll: the sheet inside has its own padding and its own scroll.

The focus:

1. When the window opens, it focuses the element of its content marked `autofocus`. When this element is a field, its text is selected.
2. Without such an element, the window itself takes the focus.
3. While the window is on top, Tab and Shift+Tab stay inside it (`trapFocus` of `focusTrap.ts`).
4. When the window closes, the focus returns to the element that had it before.

`PopWindow` prevents the default action of the press on the veil. Otherwise the browser would take the focus from the element that has just got it back.

### Focus kept in a window (`focusTrap.ts`)

`trapFocus(box, first, above)` keeps the keyboard focus in the window `box` while it is the window on top. `PopWindow` calls it when it is mounted.

| Argument or result | What it is |
|---|---|
| `box` | the element of the window |
| `first` | the element that takes the focus: an element of the window, or the window itself |
| `above` | the window stays over the windows opened after it |
| result | the function to call once the window is closed |

How it works:

- The module keeps the list of the open windows, in the order they were opened.
- The window on top is the last one opened with `above`. Without one, it is the last one opened.
- `first` takes the focus only when the window is on top.
- The module listens to the keys on the document, not on the window. The focus can be lost when the element that has it goes away or is disabled. Tab then comes back into the window.

What Tab does in the window on top:

| Where the focus is | Tab | Shift+Tab |
|---|---|---|
| on an element that has a next one, or a previous one, in the window | the browser moves the focus | the browser moves the focus |
| on the last element | goes to the first element | the browser moves the focus |
| on the first element | the browser moves the focus | goes to the last element |
| on the window itself, or outside the window | goes to the first element | goes to the last element |
| anywhere, in a window without any element to focus | stays on the window | stays on the window |

The elements counted are the links, buttons, fields, lists, text areas and elements with a `tabindex`. An element is left out when it is disabled, hidden, not visible or has `tabindex="-1"`.

What the result does, when the window closes:

1. It removes the window from the list and stops listening to the keys.
2. When the window was not on top, it does nothing more.
3. Otherwise it gives the focus back to the element that had it when the window opened.
4. When this element has left the page or is disabled, the focus goes to the window under this one.

`PopWindow` calls the result after the window has left the page, not before. A nested window can close together with the window around it. Thanks to this order, it then does not give the focus back inside that window.

### Window of a question (`DialogHost`)

`DialogHost` shows the question asked with `confirmDialog`, `alertDialog` or `promptDialog` of `dialogs.ts`. `App.vue` mounts it once. It shows a `PopWindow` while `dialog.current` is not null.

| Setting of the `PopWindow` | Value |
|---|---|
| `tag` | `form`: the action button submits it, so Enter answers |
| `role` | `alertdialog` for a warning (`alertDialog`), `dialog` otherwise |
| name | `aria-label`, the question (`title` of the dialog state). The window has no title strip |
| `width` | 500 |
| `above` | yes: a question opens above any other window, such as "Move to…" |
| `key` | the `id` of the question: a question that replaces another one opens a new window, which takes the focus |

Its content, from top to bottom:

1. the question, an `h3`: the first line of the window;
2. the text of the question (`p.muted`), when there is one;
3. for `promptDialog`, a text field. It is marked `autofocus`, so it takes the focus and its text is selected;
4. in the foot, "Cancel", except for a warning, then the action button.

The action button:

- is a `type="submit"` button;
- has the class `danger` for a dangerous action, `primary` otherwise;
- is marked `autofocus`, except for `promptDialog`, where the field takes the focus.

| Action of the user | Answer of the promise |
|---|---|
| the action button, or Enter | `'ok'`, or the text of the field for `promptDialog` |
| "Cancel", Escape, a press on the veil | `null` |

`dialogs.ts` gives each question its own `id` (`DialogState.id`), a number that grows with each question.

### The seven windows

Seven components open a `PopWindow`. A guard test of `style.test.ts` holds this list (see [testing.md](../development/testing.md#front-test-conventions)).

| Component | Width | Title strip | Other props | Takes the focus at opening | Buttons of the foot |
|---|---|---|---|---|---|
| `AboutDialog` | 540 | `about` | | "Close" | "Close" |
| `BackupSheet` | 900 | none: named by the character and the day of its backup | `height` 730 | the window itself | none: the window has no foot |
| `CollectionRestoreDialog` | 520 | `collection.restore.title` | | "Close" | "Close" |
| `DataImportDialog` | 640 | `data.import.title` | `nested` | "Cancel" | "Cancel", "Import" (`danger`) |
| `DialogHost` | 500 | none: named by its question | `tag="form"`, `above`, `role` | the field of a prompt, otherwise the action button | "Cancel", the action button |
| `ItemMoveDialog` | 560 | `itemMove.title` or `itemMove.titleOne` | | the window itself | "Cancel", "Move" (`primary`) |
| `SettingsDialog` | 1000 | `settings.title` | `tall`, `closable` | the window itself | "Cancel" and "Save" (`primary`) with changes, otherwise "Close" |

- Every window is a dialog named by its title, by its question, or by its `aria-label`.
- `SettingsDialog`, `ItemMoveDialog` and `BackupSheet` mark no element `autofocus`. The window itself takes the focus, so Escape works at once.
- Escape closes `ItemMoveDialog`. It closes `BackupSheet` when nothing is open in its sheet. `SettingsDialog` first asks a question when it holds changes not saved.
- `DataImportDialog` opens inside `SettingsDialog`. When it closes, the focus returns into the Settings window.

### View selector (`ViewSelector`)

`ViewSelector` is the choice among a few views, one open at a time. It is a generic component: the value of a view is a text or a number.

It renders joined buttons in a `div.views` with `role="group"`, named by `label` (`aria-label`). The button of the open view has the class `on` and `aria-pressed="true"`.

| Prop | Type | What it is |
|---|---|---|
| `v-model` | a `string` or a `number`, required | the value of the open view |
| `label` | `string` | the name of the choice, for a screen reader |
| `options` | `{ value, label, count?, total?, title? }[]` | the views, in the order of the buttons |
| `showLabel` | `boolean`, optional | writes `label` above the buttons too (`span.selector-label`, `aria-hidden`) |
| `wide` | `boolean`, optional | the buttons share the full width of the column |
| `compact` | `boolean`, optional | low buttons, which hold in the line of a title |
| `stacked` | `boolean`, optional | the buttons one under the other, for long labels in a narrow place |

- An option with a `count` shows it after its label, in `span.count`, through `formatNumber`. With a `total` too, it shows "count / total".
- The `title` of an option is the full name of a view whose label is short. It shows on hover.
- A click on a button sets the model to its value.

| Where | Model | Options | Props |
|---|---|---|---|
| `ItemFilters`, block "Saves" | the saves of the search (`scope` of the filters) | All, Active, Archived (`items.all`, `items.active`, `items.archived`), without counts | `wide`, `label` `items.location` |
| `CollectionWall` | the filter of the wall | All, Missing, Found, No longer owned, each with its count | `show-label`, `label` `collection.wall.filterLabel` |
| `CollectionProgressChart` | the period of the pace of the finds | 7 days, 30 days, 90 days, 1 year, Since the beginning, without counts | `stacked`, `label` `collection.pace.period` |
| `CharacterLayout`, in the title of the equipment | the weapon set shown | `weaponSetOptions()` | `compact`, `label` `layout.weaponSets` |
| `CharacterDetail`, in the bar under the tabs | the weapon set of the sheet | `weaponSetOptions()` | `show-label`, `label` `layout.weaponSets` |
| `QuestsPanel` | the view of the tab | Quests, Waypoints (`quests.quests`, `quests.waypoints`), each with its count and its total | `show-label`, `label` `quests.show` |

The character sheet hides the selector of `CharacterLayout` (`hideWeaponSets`).

### Legend row (`LegendRow`)

`LegendRow` is a row of samples. It starts with the word "Legend" (`legend.title`, « Légende »). So the small squares and marks read as samples, not as boxes to tick.

- It is a `div.legend-row` with `role="note"`, named by `legend.title`.
- It has no prop and no event.
- The samples go in its default slot. Each sample and its text stay on one line.
- The slot `help` is optional. It ends the row with a sentence (`span.help`) that says what a click does. The sentence is at the right end of the row, or on the next line when it does not fit.

Three components mount it:

| Component | What the samples explain |
|---|---|
| `CollectionWall` | the looks of its tiles |
| `LayoutLegend` | the marks of a tile, on the Overview of the character sheet |
| `SheetCharacter` | the colours of the values, on the Character tab of the character sheet |

### Gold line (`GoldLine`)

`GoldLine` writes the gold of a character or of a shared stash on one line (`span.gold-line`):

1. the picture of the gold, `assets/gold.png`. Its `alt` is `gold.picture`: "Gold" / « Or »;
2. where the gold is, a text chosen by `place`;
3. the amount, in a `b`, through `formatNumber`.

| Prop | Type | What it is |
|---|---|---|
| `place` | `'character' \| 'personalStash' \| 'stash'` | where the gold is. It chooses the text `gold.<place>` |
| `amount` | `number` | the amount of gold |

It emits no event.

| `place` | Key | English / French | Used by, and the amount it gets |
|---|---|---|---|
| `character` | `gold.character` | "Character:" / « Personnage : » | the header of `CharacterDetail`, with the field `gold` of the character |
| `personalStash` | `gold.personalStash` | "Personal stash:" / « Coffre personnel : » | the header of `CharacterDetail`, with the field `stashGold` of the character |
| `stash` | `gold.stash` | "Stash:" / « Coffre : » | the header of `StashDetail`, with `StashInfo.gold` |

### Pick mark (`PickMark`)

`PickMark` is the tick of an item picked for a move, on its tile. It is a `span.pick-mark` with a "✓", `aria-hidden`. It has no prop and emits no event.

- `ItemGrid` and `EquipmentDoll` place it in the bottom left corner of the tile (classes `corner corner-left corner-bottom`), only on a picked item (`isPicked` of `selection.ts`).
- `FavouriteTick` places it in the same corner of a ticked favourite. See [Ticks](frontend-item-move.md#ticks).
- A screen reader reads the state from the tile, not from the mark. `aria-pressed` tells a picked item. `aria-current` tells the item shown.
- A read-only sheet of a backup shows no pick. The items of a backup have the ids of the live items, so a pick made elsewhere must not show there.
- The gold mark shared with the item shown is described in [Marks of the item shown and of the picked items](#marks-of-the-item-shown-and-of-the-picked-items).

### Item card (`ItemCardColumn`)

`ItemCardColumn` is the card of an item, wherever the application shows one. It is a `div.card-column`: a column of blocks, each a `.card-block` of `style.css`.

| Block | Content | Absent when |
|---|---|---|
| 1. description (`div.card-block.description`) | a top band (`CardPlace`, a `div.where`), then `ItemTooltip`. The description is never cut. It scrolls in two cases only. The first one is a card [beside a list](#card-beside-a-list-card-beside). The second one is a card [in the Transfer tab](#card-kept-inside-its-page-in-view), when it is too tall for its place | never |
| 2. favourite lists | `ItemFavouriteLists`: the lists that hold the item | `readOnly`, or the item is in no list |
| 3. tab bar | `CardTabs`, in a `div.card-block.card-tabs` | there are fewer than two tabs |
| 4. open tab | the panel of the open tab, see [Tabs of the item card](#tabs-of-the-item-card) | there is no tab |

| Prop | Type | What it is |
|---|---|---|
| `item` | `DescribedItem` | the item shown |
| `itemId` | `string` | the `ItemRecord.id` of the item, for the favourite lists and the copy to mark |
| `wearer` | `Wearer`, optional | the wearer, given to `ItemTooltip` for the unmet requirements |
| `readOnly` | `boolean`, optional | read-only sheet of a backup: no favourite lists, and the copies as plain text |
| `place` | `ItemPlace`, optional | where the item is: the band shows its owner, its place and its size |
| `portrait` | `boolean`, true by default | false leaves the portrait of the owner out of the band. All the lines stay |
| `copies` | `boolean`, true by default | false removes the tabs "Copies" and "Set". The rolls stay |
| `floating` | `boolean`, optional | the card floats over the page, and its band moves it |
| `pinned` | `boolean`, optional | the card is pinned: its pin is pressed |
| `folded` | `boolean`, optional | the card is folded: see [Folded card](#folded-card) |
| `offset` | `Ref<Offset>`, optional | the move of the card, kept by a page that shows the card again later |
| `onClose`, `onPin`, `onFold` | functions, optional | the listeners of the events `close`, `pin` and `fold` |

| Event | Sent by | The button shows |
|---|---|---|
| `close` | ✕ of the band (`button.ghost.close`) | when the page listens to `close` |
| `pin` | the pin of the band (`button.ghost.pin`, `aria-pressed`), left of ✕ | when the card floats and the page listens to `pin` |
| `fold` | the fold button of the band (`button.ghost.fold-card`, `aria-expanded`), left of the pin | when the card floats and the page listens to `fold` |

- `onClose`, `onPin` and `onFold` are declared as props, so that the card knows whether its page listens.
- The title of the pin is `itemCard.pin` ("Pin this card" / « Épingler cette fiche »). On a pinned card, it is `itemCard.unpin` ("Unpin this card" / « Détacher cette fiche »).
- The title of the fold button is `itemCard.fold` ("Fold the card" / « Replier la fiche »). On a folded card, it is `itemCard.unfold` ("Unfold the card" / « Déplier la fiche »).
- A floating card has `role="dialog"` and the name `itemCard.label` ("Item card" / « Carte de l'objet »).
- `ItemPlace` is a type of `bufferPlace.ts`. It holds the fields of an `ItemRecord` that the band reads: `id`, `ownerType`, `ownerId`, `ownerName`, `ownerClass`, `ownerClassId`, `folder`, `archived`, `locationLabel`. So an `ItemRecord` is an `ItemPlace`.

The top band:

| Case | Band |
|---|---|
| `place` given | the portrait, the item, the owner, the place, the size and the archive folder (see below) |
| otherwise | no band, even on a floating card |

A floating card without a band has no grip, no fold button, no pin and no ✕. So it cannot be moved. Every floating card of the application gets a `place`.

With `place`, the band shows the portrait of the owner on the left (`OwnerPortrait`, below). On the right, `div.lines` holds one line each:

1. the item (`items.itemLabel`), its name in the colour of its quality (`qualityClass`);
2. the owner (`items.ownerLabel`), an `OwnerLink`, with the class of the owner in parentheses. With `readOnly`, the owner is plain text;
3. the place (`items.locationLabel`, `locationLabel`);
4. the size (`ItemSize`);
5. for an archived owner, a `FolderBadge` with the prop `folder` (see [Archive badges](#archive-badges)): the name of the folder alone.

The buttons lie over the end of the first line. A floated box, `.lines::before`, keeps their room on this line. The variable `--tools` gives its width, the one of the buttons. The next lines take the whole width.

`OwnerPortrait` (`common/owner/`) is decorative: `aria-hidden`, or an empty `alt`. The first case that applies counts:

| Props | What it draws |
|---|---|
| `stash` true | a gold chest, an inline SVG |
| `classId` with an image | the image of the class (`CLASS_IMAGE`), its border in the colour of the class (`classColor`). `draggable="false"`: a drag moves the card |
| `classId` without an image | the first two letters of `className`, in the colour of the class |
| `classId` null | an empty frame |

The class of the owner of a buffer entry is not known until the page has read the characters. The empty frame keeps the place of the portrait. So the lines do not move when the class comes.

The component recognises the class by its identifier (`ownerClassId`), never by its text.

The two looks:

| `floating` | Look | Band |
|---|---|---|
| absent | docked in its page, the square frame of `.card-block` | plain |
| true | the class `floating`: the rounded look of what floats (see [Shared classes](#shared-classes)) | has the class `grip`, and moves the card (`useDraggableCard`) |

The page places the column and gives its width. A moved card keeps its place when another item is shown. The new card may be higher, so the column calls `keepInside` after each change of `item`.

| Where | Props given |
|---|---|
| `ItemsView`, card of the selected item | `place`, `onClose` |
| `CharacterDetail`, cards of the Overview, Character and Mercenary tabs | `place`, `wearer`, `read-only`, `floating`, then what `bind` of [`useFloatingCards`](#several-floating-cards-usefloatingcards) gives: `pinned`, `folded`, `offset`, `onPin`, `onFold`, `onClose` |
| `SheetItems`, card of the chosen item | `place`, `wearer`, `read-only`, `portrait`, `onClose`. `CharacterDetail` gives `portrait` false: the portrait is already at the top of its sheet. `StashDetail` keeps the chest |
| `StashDetail`, cards of the Overview | `place`, `floating`, then what `bind` of `useFloatingCards` gives. Neither `wearer` nor `read-only`: no one wears these items, and a backup has no stash sheet |
| `MoveView`, cards of the hovered items | `place`, `copies` false, `floating`, then what `bind` of [`useHoverCards`](#cards-of-the-hovered-items-usehovercards) gives. The `place` of a buffer entry comes from `bufferPlace` |
| `FavouritesView`, cards of the hovered items and results | `place`, `copies` false, `floating`, then what `bind` of `useHoverCards` gives |

#### Tabs of the item card

`tabs` of `ItemCardColumn` lists the tabs that have something to show, in this order:

| Tab | When it exists | Panel |
|---|---|---|
| `copies` | the prop `copies` is true. The item is a unique, a runeword, or a piece of a set with two copies or more | `UniquePanel`, `RunewordPanel` or `CopiesPanel` |
| `rolls` | the item has `rolls` | `RollsPanel`: the [rolls](#rolls-of-an-item-rollslist) |
| `set` | the prop `copies` is true, and the item has a `setKey` | `SetPanel` |

- `SetPanel` reads the set of the item. The owners of the piece in this set are its copies. So the tab `copies` of a piece adds no request. It comes with the answer for the set.
- A closed panel stays in the page with the attribute `hidden`. So it does not read its data again when the user comes back to its tab.
- The [card of the overlay](#tabs-of-the-card) uses `CardTabs` and `useCardTabs` too.

`useCardTabs(tabs, last)` of `cardTabs.ts` holds the open tab. It returns:

| Field | Content |
|---|---|
| `open` | the tab chosen last, when the item has it. Otherwise, the first tab |
| `role` | the role of the content of the tab: `tabpanel` when there is a bar, undefined otherwise |

- The choice stays when the card takes another item. It also stays while the chosen tab is gone.
- A floating card holds a single item. Another item has another card, a new instance of the component. So the choice also goes into `lastCardTab`, a `ref` of the module:
  - `ItemCardColumn` gives `lastCardTab` as `last`. A new card starts with this tab;
  - a click on a tab writes it in the card and in `lastCardTab`. The cards already open keep their own tab;
  - `lastCardTab` lasts as long as the page. After a reload, a card starts with its first tab.
- `OverlayCard` gives no `last`. A new card of the overlay starts with its first tab.
- The labels are `itemCard.tab.copies`, `itemCard.tab.rolls` and `itemCard.tab.set`, in the interface language.
- A tab is a button. The Tab key reaches it and the Enter key opens it.
- `CardTabs` draws nothing for a single tab.

#### Folded card

With `folded`, the card keeps its band and the top of its description. `v-if` removes the rest from the page.

| Part | Folded |
|---|---|
| the band | keeps `CardTools`, the grip and the metal plate, without its portrait nor its lines |
| `ItemTooltip` | gets `compact`: only `.picture`, `.name`, `.runes`, `.base` and `.meta` stay |
| `ItemFavouriteLists`, the tabs and their panels | removed. The chosen tab is kept |

- `.runes` is there for a runeword only.
- `.base` is there only when the base name differs from the name.
- `.meta` is the meta line: the quality, the type, the tier and the item level.
- The class `folded` gives the band a minimum height of 35 px (`min-height`).
- An unfolded card draws the removed blocks again. So it reads the set or the copies again.
- The card does not hold its own fold state. `useFloatingCards` holds `folded` with the other fields of the card (see [Several floating cards](#several-floating-cards-usefloatingcards)).
- A docked card has no fold button. Its page never gives `folded`.

#### Short band (`short`)

A floating card of the Transfer tab can have very little height. Its band is then short. It loses the portrait and the lines. The text of the item takes their room.

| Part | With `short` |
|---|---|
| the band of `ItemCardColumn` | keeps `CardTools`, the grip and the metal plate. It has the class `short` and a minimum height of 35 px |
| the pair `ItemPairCard` | both cards lose the slot `place` together. Their colour bands stay, with the buttons and the grips |
| the other blocks | stay |

`chooseBand` of `floatingCards.ts` decides, on a page with `still` only:

```mermaid
flowchart TD
  size["the card is drawn, its size changes, or the page calls follow"] --> low{"free height under 420 px?"}
  low -- no --> whole["whole band"]
  low -- yes --> already{"band already short?"}
  already -- yes --> short["short band"]
  already -- no --> full{"does the card fill the free height?"}
  full -- yes --> short
  full -- no --> whole
```

- The free height (`freeHeight` of `floatingPlace.ts`) is the space between the ceiling and the floor. Without a floor, it goes down to the bottom of the window. The height of the card does not count in it.
- So a card made lower by its short band does not take its whole band back. The two states cannot alternate.
- 420 px is the constant `SHORT_BAND`. Under it, the whole band would leave less than three lines to the text, beside the favourite lists and the rolls.
- The choice is made before the browser draws the card.
- When the short card is lower than the space above its floor, `putOnFloor` puts it back on this floor.
- The overlay does not use `short`. The place of a copy has two lines there, without a portrait.

#### Card beside a list (`.card-beside`)

`.card-beside` of `style.css` puts a docked card at the right of a list. Its first child is the list. Its second child is the `ItemCardColumn`. Two components use it: `ItemsView`, and `SheetItems` for the Items tab of the character sheet.

- It takes the height left in its window. The list and the card scroll apart.
- Without a card, the list has the whole width.
- It is the query container `card-beside`, measured on its width. So the threshold does not depend on the zoom of the page.

| Width of `.card-beside` | Window, for `ItemsView` | Window, for `SheetItems` in the Characters tab | Card |
|---|---|---|---|
| more than 1002 px | more than 1300 px | more than about 1584 px | 336 px |
| 1002 px or less | 1300 px or less | about 1584 px or less | 306 px |

The sheet of a backup is 900 px wide at most. Its card always takes 306 px.

When the blocks are higher than the room, they shrink in this order:

1. the panel of the open tab, down to 94 px: its header and two lines of text. Its list scrolls. The tab bar keeps its height;
2. the description, down to 160 px. It scrolls;
3. then the whole column scrolls.

The favourite lists keep their height.

#### Card kept inside its page (`.in-view`)

`MoveView` and `FavouritesView` never scroll as a whole. They give the class `in-view` to their floating cards. The rules of this class are in `style.css`. The two cards of `SpareView` have their own rule: they [scroll together](#two-cards-side-by-side-itempaircard).

- The `max-height` of the card is the variable `--card-limit`, or `100cqh` without it:

  | Card | `max-height` |
  |---|---|
  | above a window | `--card-limit`. `bind` of [`useFloatingCards`](#several-floating-cards-usefloatingcards) writes it in the style of the card. Its value is the [`maxHeight`](#opening-place-of-a-floating-card-floatingplacets) of its place |
  | beside its anchor | `100cqh`, the height of the view without its padding. The root of each view is a size container (`container-type: size`). So no script computes this height, and the zoom of the page does not change it |

- When the blocks are higher than this limit, they shrink in this order. Each block has two lowest heights. The smaller one applies:

  | Order | Block | Lowest height in px | Lowest height in % of `--shared` |
  |---|---|---|---|
  | 1 | the rolls | 93 px: the band and one roll | 24 % |
  | 2 | the description | 210 px: the band with the portrait, and some lines of the text | 50 % |
  | 3 | the favourite lists | 78 px: the band and one line of lists | 20 % |

- The description of a folded card has no lowest height.
- Under a [short band](#short-band-short), the favourite lists shrink with the rolls, before the description. The lowest height of both is 78 px or 24 % of `--shared`.
- `--shared` is a variable of the card. It is the limit less 60 px. These 60 px are for the tabs and the gaps. So the card fits in a very low window too.
- The tab bar (`.card-tabs`) keeps its height. It has nothing to scroll.
- Each block scrolls under its band. The element that scrolls is `.tooltip` in the description, and `ul` in the other blocks.
- The band of the description (`.where`) stays in view, with the owner, the grip and the buttons. A short band has no owner.
- The name of the item is in `ItemTooltip`. So it scrolls with the description.
- `useHoverCards` keeps the card inside the window, with the option `still` (see [Several floating cards](#several-floating-cards-usefloatingcards)).

### Two cards side by side (`ItemPairCard`)

`ItemPairCard` shows two copies of an item side by side, and what differs between them ([`EF-DEP-08`](../functional/functional-specification.md#ef-dep-08)). Only `SpareView` uses it. The overlay shows the same cards with [`OverlayPair`](#two-cards-in-the-overlay-overlaypair).

```mermaid
flowchart TD
  pair["cardPair(copy, other, against)"] --> view["ItemPairCard: dialog, move, buttons"]
  view --> cards["ComparedCards: the grid of both cards"]
  cards --> band["CardBand"]
  cards --> tooltip["ItemTooltip, with compared"]
  tooltip --> line["ComparedLine"]
  cards --> rolls["RollsPanel"]
  view -- "slot tools" --> tools["CardTools"]
  view -- "slot place" --> place["CardPlace"]
  view -- "slot lists" --> lists["ItemFavouriteLists"]
```

`cardPair(copy, other, against)` of `cardPair.ts` compares the copies. `against` is `kept` or `worn`, as in [`SpareValues`](frontend-item-move.md#comparison-of-two-copies-sparevalues). `cardPair` gives a `CardPair`:

| Field | What it is |
|---|---|
| `sides` | the first card, then the second one |
| `rows` | the rows of the grid, as a value of `grid-template-rows` |

Each row of the grid has the name of its part. Two variables of `ComparedCards` give heights to these rows. `--band` is the height of the band. `--block-gap` is the gap between two blocks.

Each card of `sides` has these fields:

| Field | What it is |
|---|---|
| `record` | the copy |
| `tone` | `worse` or `better` |
| `title`, `note` | the keys of the words of its band |
| `lines.gaps` | the lines that differ, by part. `defense` is the defence. `properties-3` is the line 3 of `properties` |
| `lines.rows` | the row of each line of a list, by part |

**The words of the bands.** `ROW_SIDES` holds the keys of the title and of the note, the tone and the order of both copies. `SpareValues` reads the same constant. So a row and its cards always have the same words. When both copies have the same values, `SAME_NOTES` gives the two notes instead: `spare.same` and `spare.sameValues`.

**The gaps.** They come from `comparedValues` of `spareCopies.ts`: the defence, then the rolls.

- A gap is the absolute difference of two values. The arrow follows the card: ▼ on the first one, ▲ on the second one.
- `gaps` has one number per compared value of the line: a roll or the defense. A line without any difference is not in `lines.gaps`.
- `bare` holds the compared values, when the line also counts what the socketed items add.
- A roll without a line on the card gives no gap. The backend compares no copy with a missing roll.
- `ComparedLine` draws the line. A screen reader does not read the arrow. It reads `tip.gap.worse` ("5 less") or `tip.gap.better` ("5 more").

**The alignment.** Both cards share the rows of one grid. No script measures a height.

1. Each part has its own row, down to each line of the description and of the rolls. When a card lacks a part, the row of this part stays empty on this card.
2. Every level of a card is a subgrid (`grid-template: subgrid / subgrid`). `ItemTooltip` puts each line in the row of its name.
3. The portrait of the owner is out of the rows. It stands at the left of the lines of the place, with a fixed size of 52 × 68 px.
4. The description ends above the next block of its card. So both cards have the same bottom.

A level must be a subgrid in both directions. With columns of its own, the browser counts its lines in a column without any width, and the rows get too high.

The name of a row never ends in `-start` or `-end`. CSS gives these names another meaning.

**The lines of a list.** The lists are `properties`, `setBonuses` and `socketed`. `cardPair` matches their lines in their order. It matches as many lines as possible. Two lines match in one of these cases:

- they show the same roll;
- they have the same text once their numbers are left out.

A line without a match gets a row of its own. So the next lines stay level.

**`ComparedCards`** draws both cards. `ItemPairCard` and `OverlayPair` share it:

| Prop, event or slot | What it is |
|---|---|
| `pair` | the `CardPair` |
| `folded?` | shows only the bands and what `compact` leaves of `ItemTooltip`, on the rows `FOLDED_ROWS` |
| `press` | the pointer is down on a band. The page starts the move |
| slot `tools` | the buttons, in the top right corner |
| slot `place` | optional: where the copy is, in a root with the class `where`. It has five lines at most: the children of the root, or those of its element `lines` beside a portrait |
| slot `lists` | the block between the description and the rolls. Its root has the class `item-favourite-lists` or `card-actions` |
| `cards` (exposed) | the element that holds both cards, whole |

- Under 510 px of width, the second card goes under the first one. Each card then has its own rows. This rule is a container query. So the component follows its own width.
- One under the other, the cards are `display: contents`. A band is `sticky` inside its containing block only. So this block must hold both cards. The band of the second card can then stay at the bottom (`bottom: 0`) while the first card shows.
- A page limits the height with the variable `--pair-height`. Both cards then scroll together, and their bands stay in view.
- Each card is a `role="group"`. Its name (`itemCard.compared`) holds the words of its band and the name of the item.

**`isPair(copy, other, against)`** of `cardPair.ts` says whether the bands would be true. It follows the rule of the backend ([Spare copies](../functional/business-rules.md#spare-copies)): a higher value is always the better one. The overlay calls it, because its cards stay open after a change of the saves.

| `against` | Both copies make a pair when |
|---|---|
| `kept` | no value of `other` is lower than the one of `copy` |
| `worn` | `other` is worn by a character or a mercenary. No value of `copy` is lower, and one at least is higher |

In both cases, both copies have the same number of values. No roll is missing nor out of its range, except the sockets, which are not looked at.

**`ItemPairCard`** is a `role="dialog"` with the name `itemCard.pair`. It takes what `bind` of [`useHoverCards`](#cards-of-the-hovered-items-usehovercards) gives. It moves with [`useDraggableCard`](#floating-card-moved-by-its-band-usedraggablecard).

An `ItemTooltip` without `compared` has neither the class `aligned`, nor a row, nor a gap. A test compares its HTML with a snapshot.

### Rolls of an item (`RollsList`)

A roll is a value that the game picked in a range when it made a unique, a set item or a runeword ([rule](../functional/business-rules.md#ranges-of-the-variable-values-of-an-item)). The backend gives the rolls in `DescribedItem.rolls` ([`RolledValue`](data-model.md#rolledvalue)). An item without a roll has no such field.

| Part | Where | Role |
|---|---|---|
| `rollLines(item)` | `rolls.ts` | gives the content of each line |
| `RollsList` | `components/common/item-card/` | draws the lines, in a `ul.rolls` |
| `RollsPanel` | `components/common/item-card/` | the tab "Rolls" of the [item card](#tabs-of-the-item-card): a `section.card-block`, a header with `rolls.title` and the number of rolls (`BandCount`, read as `rolls.count`), then `RollsList` |
| `OverlayCard` | `components/overlay/` | the tab "Rolls" of the [card of the overlay](#tabs-of-the-card): the count, then `RollsList` |

What `rollLines` gives for each roll, in the order of the backend:

| Field | Content |
|---|---|
| `text` | the line `line` of `properties` or of `setBonuses`. Without `line`, the `text` of the roll. Undefined for the sockets |
| `value`, `min`, `max` | the numbers of the roll |
| `position` | the place of the value in its range, from 0 (`min`) to 1 (`max`). `null` when the value is out of its range or missing |

`max` is the best value, also in a negative range: -70 in -90 to -70 has the position 1.

What `RollsList` draws for each roll:

```mermaid
flowchart TD
    A[a roll] --> B{"does it have a position?"}
    B -->|yes| C["the bar .track, filled up to the position"]
    B -->|no| D{"is the value null?"}
    D -->|no| E["the word tip.rolls.outOfRange"]
    D -->|yes| F["the word tip.rolls.missing. No value shows"]
```

- The text comes first. The sockets have no text in the game: the label is `tip.rolls.sockets`.
- Under it are the bar or the word, the value, then the range ("30–50"). A negative range has spaces around its dash: "-90 – -70".
- The value is the one of the item alone. The text of the line can give a higher number, because it adds the socketed items.
- A minimum and a maximum damage are two rolls. They can have the same text. Their values tell them apart.
- The text of a missing roll gives the lowest value of the range. The class `missing` greys it, because the item does not have this value.
- The tooltip of the word gives the reason (`tip.rolls.outOfRangeHelp`, `tip.rolls.missingHelp`).
- The labels of the lines are in the item language (`tItem()`), like `ItemTooltip`. The titles and the counts are in the interface language.
- A socketed unique jewel has its own `rolls`. The card does not show them.

### Text of a reference item (`ReferenceItemText`)

A reference item is a unique or a set item described from the game tables. The user may own it or not. It has no value of its own. The text shows the range of each value that varies. Two cards use the component:

- the [card of a missing entry](#card-of-a-missing-entry) of the Collection tab;
- the [reference card of the overlay](#reference-card-of-the-overlay).

The route [`GET /api/reference`](api.md#item-described-from-the-tables) describes the item.

| Part | Where | Role |
|---|---|---|
| `ReferenceItem` | `api.ts` | the answer of [`reference(key)`](#routes-of-the-collection) |
| `ReferenceItemText` | `components/common/item-card/` | draws the text. Its only prop is `item: ReferenceItem` |
| `ItemPicture` | `components/common/item-card/` | the picture above the name: the image of the item at 28 px per cell, or a pictogram. `ItemTooltip` uses it too |
| `itemText.css` | `components/common/item-card/` | the style that `ItemTooltip` and `ReferenceItemText` share. Both load it in their scoped style |
| `referenceItem.fixture.ts` | `src/` | the data of the tests. The items in constants are answers of the route, copied from the backend. `referenceItem(over)` gives a bare item, which is not an answer. `REFUSALS` holds the status, the code and the message of the refusals |

`ReferenceItem` takes from `DescribedItem` the fields that have the same meaning. So the helpers of an owned item work with it:

- `itemTypeIcon(code, category, hints)` gets the code and the category, then the whole item as `hints`;
- `qualityClass(quality, runeword, category)` gets the quality, `false` and the category. A reference item is never a runeword.

These fields have another form than in `DescribedItem`:

| Field | In `ReferenceItem` |
|---|---|
| `invWidth`, `invHeight` | always a number |
| `quality` | `unique` or `set` |
| `defense`, `sockets` | a `ValueRange` `{ min, max }`, or `null` |
| `properties` | a list of `ReferenceProperty` `{ text, min?, max? }` |
| `setBonuses` | a list of `ReferenceSetBonus` `{ own, pieces?, full, lines }`, one per group of bonuses |

`DescribedItem` does not have these fields:

| Field | In `ReferenceItem` |
|---|---|
| `key` | the key of the entry of the catalogue, `unique:<id>` or `set:<id>` |
| `oneHandDamage`, `twoHandDamage` | a `ValueRange`, or `null` |
| `throwDamage` | the damage of a throwing weapon when it is thrown: a `ValueRange`, or `null` |
| `undescribed` | the number of properties and of set bonuses that the backend could not describe |

- The defense, the damage and the durability are the ones of the base. The required level counts the skills that the item gives.
- The backend already applies the rules of an item that is always ethereal. They change its defense, its damage, its durability, its required strength and its required dexterity (see [data-model.md](data-model.md#referenceitem)).
- The `text` of a property already holds its ranges. `min` and `max` are there only when the text has exactly one range. Example: the line "Adds (10-12)-(15-25) fire damage" of Griswold's Edge has two ranges. It has neither field.

The component writes these parts, from top to bottom. It leaves out a line without a value.

| Part | Content |
|---|---|
| heading | the picture, the name, the base, then the quality, the type and the tier |
| lines before the properties | the defense, the damage in one hand, the damage in two hands, the damage when thrown, the durability, the class, the dexterity, the strength, the level, the sockets, the ethereal state |
| properties | one line each. A line with a `min` has the class `variable` |
| set bonuses | two blocks: the bonuses of the item, then those of its whole set |
| note | `tip.undescribed`, when `undescribed` is not 0 |

- A range of the defense or of the sockets is written "410-517". The hyphen is the one of the ranges of the properties. Two equal ends give one number.
- The damage uses the words of the game: "One-Hand Damage: 25 to 65".
- The durability uses the key of `ItemTooltip`, with the same number twice: "Durability: 60 of 60".
- Every text is in the item language (`tItem()`, `tItemCount()`).
- The component has no button and shows no owner.

The field `own` tells the two blocks of set bonuses apart. The component leaves out a block without a group.

| `own` | Block | Title | Colour |
|---|---|---|---|
| true | `.set`: the bonuses of the item itself | `tip.setBonuses`: "Set bonuses", as in `ItemTooltip` | set green |
| false | `.set.q-set-bonus`: the bonuses of its whole set | `tip.wholeSetBonuses`: "Bonuses of the whole set" | the game's gold, `--q-set-bonus` |

In a block, the groups keep the order of the backend. Above its lines, each group says what it asks for (`.pieces`):

```mermaid
flowchart TD
    A[a group of set bonuses] --> B{"full?"}
    B -->|yes| C["tip.fullSet: Full set"]
    B -->|no| D{"does it have pieces?"}
    D -->|yes| E["tip.pieces: 2 pieces"]
    D -->|no| F["nothing: the lines are right under the title of the block"]
```

### Buttons of a card (`CardTools`)

`CardTools` draws the buttons in the top right corner of a card. `ItemCardColumn`, `CollectionEntryDetail`, `CollectionReferenceCard`, `OverlayCard`, `OverlayReferenceCard` and `OverlayCopiesList` use it. `OverlayCopiesList` only asks for the ✕ (`closable`). The band of the card is positioned, so the buttons sit in its corner.

| Prop | What it does |
|---|---|
| `foldable` | shows the fold button: `button.fold-card`, `aria-expanded` is false when `folded` |
| `folded` | the chevron of the fold button points down. Its text is "Unfold the card" (`itemCard.unfold`) instead of "Fold the card" (`itemCard.fold`) |
| `pinnable` | shows the pin: `button.pin`, `aria-pressed` follows `pinned` |
| `pinned` | the pin is gold and filled. Its text is "Unpin this card" (`itemCard.unpin`) instead of "Pin this card" (`itemCard.pin`) |
| `closable` | shows the ✕: `button.close` (`close`) |

It emits `fold`, `pin` and `close`. Without `foldable`, `pinnable` nor `closable`, it draws nothing. `CollectionEntryDetail` and `CollectionReferenceCard` never give `foldable`.

### List of copies (`CopyList`)

`CopyList` lists the copies of an item, one line each (`ul.owners`). `CopiesPanel` uses it for a unique, a runeword and a piece of a set. `SetPanel` and `OverlayCardSet` use it for each piece of a set.

| Prop | Type | What it is |
|---|---|---|
| `owners` | `SetOwner[]` | the copies: owner, place, folder of an archived owner |
| `itemId` | `string`, optional | the copy whose card is shown: its line gets the class `self` |
| `readOnly` | `boolean`, optional | the owners as plain text, without a link (`OwnerLink` with `plain`) |

It emits no event.

A line is a `li`. It holds:

1. an `OwnerLink`: the owner, then its place (`locationLabel`) as `detail`. It gets the `itemId` of the copy, so the click opens the sheet on the item. A place that is too long is cut with "…";
2. the badge "Mule" (`mule.badge`), when the owner is a character and `isMule` recognises its name. A shared stash never has this badge;
3. a `FolderBadge` with the folder of an archived owner, shortened when it is long.

### Floating card moved by its band (`useDraggableCard`)

`useDraggableCard(card, floating, offset)` of `draggableCard.ts` lets the pointer move a floating card by its top band.

| Argument | What it is |
|---|---|
| `card` | the template ref of the card |
| `floating` | a function that tells whether the card floats. A card docked in its page does not move |
| `offset` | optional: a ref of the move (`Offset`: `{ x, y }`, or null for a card not moved) |

A page can take the card away and show it again. It then keeps the move of the card in `offset`.

| Result | What the component does with it |
|---|---|
| `startDrag` | the handler of `pointerdown` on the band |
| `style` | the style of the card: its translation (`transform: translate(…)`), null until the card is moved |
| `dragging` | true while the card is moved; the card takes the class `dragging` |
| `keepInside` | brings a moved card back inside |

The composable itself calls `keepInside` when the size of the card changes. A component can also call it when it changes the content of the card.

How a move runs:

1. `startDrag` ignores the press in three cases:
   - the card does not float;
   - the button is not the main button;
   - the press is on a button or a link of the band. These keep their click.
2. The band captures the pointer (`setPointerCapture`), then follows `pointermove`.
3. `pointerup` or `pointercancel` ends the move.
4. The card keeps its place until it is closed. The next move starts from that place.

The limits of the move:

- The card stays inside the window of the browser.
- Some elements around the card scroll or cut their content (`overflow` `auto`, `scroll`, `hidden` or `clip`). The card also stays inside each of them. Such an element would cut the band. In the Transfer tab this is the tab itself, so the band never slides under the header.
- The left and top edges win. A card taller than its room keeps its band in view.
- A window made smaller brings a moved card back inside (`resize` of the window).
- A card that grows brings a moved card back inside too. A `ResizeObserver` watches the size of the card, from its mount to its unmount. A card that still fits keeps its place.
- `useDraggableCard` leaves a card that was never moved at the place its page gives. On the character sheet, in the Collection tab and in the Transfer tab, `useFloatingCards` raises such a card (see [Several floating cards](#several-floating-cards-usefloatingcards)).

The zoom of the page:

- The pointer gives distances in pixels of the window. The translation of the card counts pixels of the page, before the zoom (see [Zoom of the page](#zoom-of-the-page)).
- So `useDraggableCard` divides each distance by the zoom of the card. It reads this zoom from `currentCSSZoom` of the element of the card. A browser without this field counts 1.

The move is for the pointer only: there is no keyboard way.

| Component | The card | The grip |
|---|---|---|
| `ItemCardColumn` with `floating` | the column | the top band `.where` |
| `CollectionEntryDetail` | the detail | its head |
| `CollectionReferenceCard` | the whole card | its head |

The band of a card has the class `grip` of `style.css`. The class draws a mark of six dots at its left edge and gives the move cursor. `OverlaySurface` changes this mark on the cards of the overlay. Its dots are bigger and lighter, with a dark rim. `OverlaySurface` also gives the pin and the ✕ of these cards a light colour and a dark outline.

The module also exports two functions, shared with `floatingPlace.ts`:

| Function | What it gives |
|---|---|
| `visibleRoom(el)` | the part of the window where the element can be seen, inside everything that scrolls or cuts its content around it |
| `cssZoom(el)` | the zoom of the page around the element, 1 in a browser without `currentCSSZoom` |

### Opening place of a floating card (`floatingPlace.ts`)

| Function | What it does |
|---|---|
| `floatingPlace({ anchor, card, room, ceiling, floor, gap, taken })` | computes the place of the card, as its style (`left`, `top`, and `maxHeight` with a floor) |
| `raisedPlace(place, { card, room, ceiling, floor })` | gives the place of an open card whose height has changed: the same `left`, and the same `top` or a higher one |
| `measureFloating(card, anchor, origin, bar, under)` | measures the anchor, the card, the room, the ceiling and the floor in the page |

- The first two functions read no element of the page.
- The measures are in pixels before the zoom. They count from `origin`, the element that places the card.
- `SkillLevel` also uses `floatingPlace` and `measureFloating`, for its bubble. See [Level square](frontend-character-sheet.md#level-square).

The values that these functions use:

| Value | What it is |
|---|---|
| `anchor` | the box beside which the card opens |
| `card` | the width and the height of the card |
| `room` | the part of the page where the card can be seen: `visibleRoom` |
| `ceiling` | the top of `bar`. The card never opens above it |
| `floor` | optional: 10 px (`GAP`) above the top of `under`, the window above which the card opens. The card never goes below it |
| `gap` | the distance between the card and its anchor |
| `taken` | the places of the cards already open |

How `floatingPlace` chooses:

1. on the right of the anchor when the card fits there, otherwise on its left;
2. level with the top of the anchor, or higher when the card would pass the bottom;
3. never above the ceiling, nor out of the left and top edges of the room. A card taller than the room starts at its top and passes its bottom;
4. when another card has this place, 24 px further right and down. The shift goes on step by step until a place is free. Near an edge, it goes the other way. Without a free place, the card covers the other.

With a `floor`, two choices change:

- the card is level with the left side of its anchor. Its bottom is on the floor;
- `maxHeight` is the space between the ceiling and the floor. A card taller than this space takes this height. Its blocks then shrink and scroll like those of any [card kept inside its page](#card-kept-inside-its-page-in-view).

How `raisedPlace` chooses the `top`:

| Card | `top` |
|---|---|
| its bottom is in the room, and above the floor if there is one | unchanged |
| it passes the bottom of the room, or the floor | raised just enough to show its bottom |
| it is taller than the room | the top of the room, or the ceiling when it is lower. The card passes the bottom. With a floor, `maxHeight` stops it there |

#### Card that closes by itself (`useCardAutoClose`)

`useCardAutoClose(page)` of `cardAutoClose.ts` closes a card 0.5 second after it is left. Only `useHoverCards` calls it. So the rule holds in `MoveView`, `FavouritesView` and `SpareView`. It holds for every source: grids, dolls, buffer, favourites, search results and spare copies. The other pages keep their cards open.

**What `useHoverCards` gives** (`AutoClosePage`):

| Field | What it gives |
|---|---|
| `root` | the element of the page that holds the items and the cards |
| `cards` | the open cards |
| `elementOf(card)` | the element drawn for a card |
| `close(card)` | removes the card |

`close` gives the focus to no element. A click can leave the focus inside the card. This focus goes away with the card.

**A card is held** in these cases:

- it is pinned;
- the pointer is on the card, or on an element whose `data-item-id` is the id of its item;
- the keyboard focus (`:focus-visible`) is on one of them.

A click of the mouse also leaves a focus. This focus does not match the selector, so it does not hold the card.

`update()` looks at each open card. Each card has its own timer:

```mermaid
flowchart TD
  event["update()"] --> away{"has another tab taken the page away?"}
  away -- yes --> nothing["nothing is counted"]
  away -- no --> held{"is the card held?"}
  held -- yes --> stop["its timer stops"]
  held -- no --> running{"is its timer already running?"}
  running -- yes --> go["the timer goes on"]
  running -- no --> start["its timer starts, for 0.5 second"]
  start --> close["at the end, the card closes"]
  close --> front{"was it the front card?"}
  front -- no --> same["the mark does not change"]
  front -- yes --> other{"is another card open?"}
  other -- yes --> next["its item gets the mark"]
  other -- no --> none["no item has the mark"]
```

| What calls `update` | When |
|---|---|
| `mouseover` on `root` | the pointer goes on another element |
| `mouseleave` of `root` | the pointer goes out of the page, or over a window above it |
| `focusin`, `focusout` on `root` | the focus moves |
| a watcher of `cards` | a card opens, closes, shows another item, or its pin changes |
| `onActivated` | the page comes back from behind another tab |

- When another tab takes the page away, the timers stop (`onDeactivated`). The page also forgets where the pointer was.
- When the page is unmounted, the timers stop.
- A card can close in another way, by Escape for example. Its timer then stops too. So it never closes the next card.
- Escape can [empty a search field](#escape-and-the-character-sheet) instead of closing a card. No timer starts nor stops then.

**Mark of the item.** `shownId` is the id of the item of the front card. It is `undefined` without an open card. So the mark goes away with the card, whatever closes it.

### Several floating cards (`useFloatingCards`)

`useFloatingCards(page)` of `floatingCards.ts` holds the floating cards of a page. Each page has its own cards and its own count. Only `CollectionWall` calls it directly. The other pages go through another function:

| Page | Function | What it adds |
|---|---|---|
| `MoveView`, `FavouritesView`, `SpareView` | [`useHoverCards`](#cards-of-the-hovered-items-usehovercards) of `hoverCards.ts` | the opening at the hover of an item |
| `CharacterDetail`, `StashDetail` | `useSheetCards` of `sheetCards.ts` | the chosen item that the tabs share. See [Shared state of the tabs](frontend-character-sheet.md#shared-state-of-the-tabs) |

The cards of each page:

| Page | Card | What it shows |
|---|---|---|
| `CharacterDetail`, on the Overview, Character and Mercenary tabs ([`EF-PERS-12`](../functional/functional-specification.md#ef-pers-12)) | `ItemCardColumn` | an item |
| `StashDetail`, on the Overview ([`EF-COF-02`](../functional/functional-specification.md#ef-cof-02)) | `ItemCardColumn` | an item |
| `CollectionWall` ([`EF-COL-07`](../functional/functional-specification.md#ef-col-07)) | `CollectionEntryDetail`, `CollectionReferenceCard` | a found entry of the collection; a missing unique or set item |
| `MoveView` ([`EF-DEP-04`](../functional/functional-specification.md#ef-dep-04)) | `ItemCardColumn` | an item of an owner, of the buffer or of the favourites panel |
| `FavouritesView` ([`EF-FAV-02`](../functional/functional-specification.md#ef-fav-02)) | `ItemCardColumn` | an item of the open list, or a result of the search |
| `SpareView` ([`EF-DEP-08`](../functional/functional-specification.md#ef-dep-08)) | `ItemPairCard` | the two copies of a row |

**What the page gives** (`CardsPage`):

| Field | What it gives | In `useSheetCards` | In `CollectionWall` | In `useHoverCards` |
|---|---|---|---|---|
| `origin` | the positioned element that places the cards | `.body` | `.body`, which also scrolls | `root` of the view |
| `bar` | optional: an element of the page. No card opens above its top | the tab bar `.subtabs` | none | `root` of the view |
| `opener` | the element that opens the card of an item, found by its id | the `.tile` whose `data-item-id` is the id (`ItemGrid`, `EquipmentDoll`) | the `button.tile` whose `data-key` is the key of the entry | the element of `openers` whose `data-item-id` is the id |
| `anchor` | the element beside which the card opens | the `.grid` around the tile. Without a tile, the whole layout. Without a layout, the panel of the tab | the tile | the closest element that matches `anchor`. Without any, `root` |
| `above` | optional: the window above which the card of an item opens. The top of this window gives the floor | none | none | `above` of the view |
| `keep` | the selector of what can be clicked without closing the cards | `.tile, .link, .subtabs` | the tiles that open a card and the names of the last finds | `keep` of the view |
| `still` | optional: the page never scrolls as a whole. `follow` then keeps the cards in the window, and their band can be [short](#short-band-short) | left out | left out | `true` |
| `onEscape` | optional: what Escape closes instead of the front card. It returns true when it has closed something | `closeOpened` | none | none |

The values of `MoveView`, `FavouritesView` and `SpareView` are in [Cards of the hovered items](#cards-of-the-hovered-items-usehovercards).

**What it returns:**

| Result | What it is |
|---|---|
| `cards` | the open cards, the oldest first. The next table gives their fields |
| `front` | the card that had the focus last. It is drawn above the others |
| `open(item)` | opens the card of an item (diagram below) |
| `closeUnpinned()` | closes the cards without a pin |
| `close(card)` | closes this card, pinned or not. `useSheetCards` calls it for the ✕ of the docked card of the Items tab |
| `closeFront()` | closes the front card. It returns false when the page draws no card |
| `hold()` | to call before a read that takes the cards away |
| `refresh(find)` | to call after a new read of the items |
| `follow()` | to call when the page has moved what opens the cards. `CollectionWall`, `MoveView`, `FavouritesView` and `SpareView` call it, see below |
| `bind(card)` | the props, the style and the listeners of the component that draws a card |
| `elementOf(card)` | the element drawn for a card. `undefined` while the page does not draw it |

| Field of a card | What it is |
|---|---|
| `item` | the item shown |
| `pinned` | the card is pinned |
| `folded` | the card is folded. False when it opens |
| `short` | its band is [short](#short-band-short), for lack of height |
| `rank` | the higher it is, the more recently the card had the focus |
| `place` | the place of the card, as its style |
| `offset` | its move by its band |
| `height` | the height for which its place was chosen |
| `held` | the card was drawn when a read took it away |
| `level` | what the card follows, for the place chosen: its floor, or the top of its anchor without a floor |

**A card opens:**

```mermaid
flowchart TD
  click["open(item)"] --> already{"card of this item already open?"}
  already -- yes --> front["it comes to the front with the focus"]
  already -- no --> unpinned{"a card without a pin?"}
  unpinned -- yes --> replace["the one opened last closes, the new one opens"]
  unpinned -- no --> add["the new one opens in addition"]
  replace --> limit{"more cards than maxFloatingCards?"}
  add --> limit
  limit -- yes --> oldest["the oldest closes, even pinned"]
  limit -- no --> place["place computed beside its anchor, or above its window"]
  oldest --> place
```

- The limit is [`maxFloatingCards`](configuration.md#maxfloatingcards) of `config.settings`. While the settings are not read, it is 10.
- The place is computed when the card is drawn (`floatingPlace`, gap 10 px). A new item gets a new card, so the move of the replaced card is forgotten.

**A card grows** (its copies arrive, a list is added, it is unfolded): a `ResizeObserver` watches the size of each drawn card.

| Card | What happens |
|---|---|
| never moved, higher than its `height` by 1 px or more | `raisedPlace` gives its new place, and `height` takes the new value |
| never moved, not higher | it keeps its place. This is also the case of a tab left then shown again |
| moved by its band | `useDraggableCard` brings it back inside |

**A card is folded or unfolded** (`onFold` of `bind`): `folded` changes, and `height` goes back to 0. So the next size of the card counts as a growth. The window may have become smaller while the card was folded. The unfolded card still stays inside.

While the card is not folded, `bind` gives `folded` as `undefined`. The card of the collection wall has no `folded` prop. So it gets no `folded` attribute.

**The page moves its items** (`follow`): each card that the user has not moved stays beside its anchor, or above its window.

| Direction | Place |
|---|---|
| across, beside an anchor | the side of the anchor that has room, as at the opening |
| across, above a window | the left side of the anchor, as at the opening |
| down, beside an anchor | the card moves as much as its anchor, even out of view. It never passes the top of the page |
| down, above a window | the card moves as much as the top of this window. `raisedPlace` then keeps it above this window, with the new `maxHeight` |

On a `still` page, `raisedPlace` then puts the card back in the window.

A card keeps its place in two cases:

- the page does not draw its opener. On a `still` page, the card goes up all the same when it passes the bottom of the window;
- the page is out of the document (another tab).

**A card closes:**

| Cause | Cards closed | Focus |
|---|---|---|
| ✕ (`close`) | this card | back to the tile of its item |
| Escape, while no window is open over the page | `front`. In a sheet, all of them (`onEscape`) | back to the tile of the item of `front` |
| click outside the cards and outside `keep` | those without a pin | stays on the control clicked. When nothing took it, back to the tile |

- In `MoveView`, `FavouritesView` and `SpareView`, a card also closes 0.5 second after it is left ([Card that closes by itself](#card-that-closes-by-itself-usecardautoclose)).
- A card is known by its drawn element, whatever its component.
- These callers also use `closeUnpinned`:

  | Caller | When |
  |---|---|
  | `MoveView` | at the start of a drag |
  | `FavouritesView`, `SpareView` | when a window scrolls |
  | `useHoverCards` | at the hover of a source without an item: an entry not found of `FavouritesView` |

- `useFloatingCards` listens to Escape on the document. When a window holds the page, it listens on this window instead. This is the case of the sheet of a backup.
- Escape closes no card while another window (`[aria-modal]`) is open, wherever the focus is.
- Escape closes no card either when its target is in another window or in a menu (`floatingAround` of `escape.ts`). These close first. The window that holds the page does not count.
- Escape closes no card when its target is a search field that holds a text (`inFilledSearch` of `escape.ts`). The application empties the field first.
- The key may have just closed a window. This window is then gone from the page, but it is still a parent of the target. So the code looks for a window among the parents of the target too.
- A toast has the class `.floats` too, but it is not a menu. So Escape pressed in a toast closes the front card.
- A card of the wall has the look `.floats` too, but it does not count as a menu. So Escape pressed in a card of the wall closes the front card.
- A press can start inside a card and end outside. It is not a click outside, so the user can select the text of a card.
- When Escape closes something, the listener stops the event. It also stops the event when it empties a search field. Nothing closes then. In both cases, the character sheet stays open ([Escape and the character sheet](#escape-and-the-character-sheet)).
- Escape does nothing while the page is out of the document, behind another tab of the application.
- While the page draws no card, a click closes none. Escape closes none either, with one exception. On the Items tab of a sheet, it closes the docked card and every other card.

**After a new read of the collection**, `CollectionWall` calls `refresh` alone: its cards stay drawn.

**After a new read in `MoveView`, `FavouritesView` or `SpareView`**, the view calls `refresh` alone: its cards stay drawn.

| View | What is read |
|---|---|
| `MoveView` | the items of the owners shown, the buffer, the favourite lists, or the lists of characters and of shared stashes. These two lists give the place of a buffer item |
| `FavouritesView` | the favourite lists |
| `SpareView` | the spare copies |

**After a new read of the owner**, in `CharacterDetail` (a scan, for example):

1. The sheet and its cards stay drawn while the same character is read again.
2. After the read, `load` calls `reread(all)` of `useSheetCards`, with the items and the hidden items of the sheet. `reread` calls `refresh((r) => rereadItem(r, all))`.
3. A card whose item is found shows the item as it is now. Its place, its move, its pin, its fold and its rank stay.
4. A card whose item is not found closes.

**When another character is read**, `load` first calls `hold()`. The cards leave the page while its sheet is read:

| What happens next | The cards |
|---|---|
| the reading succeeds | they all close |
| the reading fails | they all close, since the sheet no longer shows their character |
| the user chooses the former character again before the answer | they come back at their places after the new read of this character |

When the cards come back, the card that had the focus gets it back, unless another element took it meanwhile.

`StashDetail` calls `reread`, without `hold`. Its grids and its cards stay drawn during the read.

### Cards of the hovered items (`useHoverCards`)

`useHoverCards(page)` of `hoverCards.ts` holds the floating cards that open at the hover of an item. `MoveView`, `FavouritesView` and `SpareView` use it. It is built on [`useFloatingCards`](#several-floating-cards-usefloatingcards).

A **source** tells where an item was hovered. It names a window, and what finds the item in that window. Each view has its own type `Source`.

**What the page gives** (`HoverPage`):

| Field | What it gives | In `MoveView` | In `FavouritesView` | In `SpareView` |
|---|---|---|---|---|
| `root` | the element that places the cards. No card opens above its top | `.move-view` | `.favourites-view` | `.spare-view` |
| `describe(source)` | the item of the source, with its `id` and its `source`. `undefined` without an item. The next table tells which item | `Described` | `Shown` | `Shown` |
| `openers(source)` | the elements drawn where the source was hovered | `tilesOf`: the visible tiles of the window | `rowsOf`: the rows of the open list, or those of the results | the rows of the hovered window |
| `anchor` | the selector of the element beside which the card opens | `.grid, .entry` | `.entry, .result` | `.entry` |
| `above(source)`, optional | the window above which the card opens. `undefined`: the card opens beside its anchor | `.favourites-panel` for a favourite, `undefined` for the other sources | left out | left out |
| `keep` | the selector of what can be clicked without closing the cards | `.tile, .entry` | `.entry, .result` | `.entry` |
| `idAt(spot)`, optional | the id of the item read at this spot. `undefined` without an item. It serves the [items just moved](#items-just-moved-justmoved) | among the items read by the two sides, the one that has this owner, place, cell and content. Hidden items and the items of a closed stash tab count too | left out: nothing is moved in this view | left out, for the same reason |

The item that `describe` gives:

| View | Source | Item |
|---|---|---|
| `MoveView` | a tile of an owner | the item as the last read gives it (`rereadItem`) |
| `MoveView` | an entry of the buffer | the entry as it is now |
| `MoveView`, `FavouritesView` | an entry of a favourite list | its first copy as it is now |
| `FavouritesView` | a search result | the record received at the hover, always the same |
| `SpareView` | a row | its two copies as the last reading gives them (`cardPair`). The `id` is the one of the row, not of a copy |

The element that opens a card is the one of `openers` whose `data-item-id` is the id of the item. The card opens beside the first of these elements that exists:

1. the element that opens the card, when it matches `anchor`;
2. the closest element around it that matches `anchor`;
3. `root`.

**What it returns:** it passes on `cards`, `closeUnpinned`, `follow` and `bind` of `useFloatingCards`. It adds the other results:

| Result | What it is |
|---|---|
| `shownId` | the id of the item to mark. See [Card that closes by itself](#card-that-closes-by-itself-usecardautoclose) |
| `hover(source)` | decides whether a card opens (diagram below). No other function decides it |
| `refresh()` | to call after a new read of the items. It calls `describe` again for each card. The card shows the item given, or closes without one. The card of a search result never changes nor closes here, since `describe` gives the same record |

**An item is hovered:**

```mermaid
flowchart TD
  hover["hover(source)"] --> drag{"an item is being dragged?"}
  drag -- yes --> nothing["nothing changes"]
  drag -- no --> item{"does describe give an item?"}
  item -- no --> close["the cards without a pin close"]
  item -- yes --> moved{"has it just been moved, without being forgotten since?"}
  moved -- yes --> nothing
  moved -- no --> already{"card of this item already open?"}
  already -- yes --> front["it comes to the front, without the focus"]
  already -- no --> open["open(item) of useFloatingCards"]
```

- The dragged item is `itemDrag.item`.
- An open card comes to the front through the `onMousedown` of its `bind`. `open` would also give it the focus.

**Key of a card.** The page draws the cards with the key `card.item.key`. This key is a number of the card, not the id of the item. A read can give the id of a closed card to another item. With the id as key, the removal of a card would then fail.

#### Items just moved (`justMoved`)

After a drop, the moved item arrives under the pointer or beside it:

- **Under the pointer**: the browser fires `mouseenter`, although the user has not hovered anything. `hover` ignores this item until the pointer has left it.
- **Beside the pointer**: `hover` ignores this item the first time the pointer goes on it.

`justMoved(items)` of `hoverCards.ts` names the items just moved. It replaces the ones named before. Every page shares them, since "Move to…" is a window outside `MoveView`.

Each item is a `MovedItem`. `from` is its former place. `to` is its new place. Both are optional.

Each place is an `ItemSpot`. It gives the owner (`ownerId`), the place (`location`), the cell or the slot (`x`, `y`) and the content (`contentHash`). It does not hold the id, because the id can change with the place. The content does not change with a move.

| Caller | When | What it gives |
|---|---|---|
| `MoveView`, `drop` | at the drop | `from`: the former place |
| `MoveView`, `drop` | the move is done | `from`: the former place. `to`: the place that `api.moveItem` answers |
| `MoveView`, `drop` | the item has not moved | an empty list, which forgets the former place |
| `MoveView`, `undo` | the undo is done | `from`: the place where the drop had put it. `to`: its place of origin |
| `MoveView`, `putDragged` | the item is in the buffer | `to`: its place in its save |
| `ItemMoveDialog` | the series has ended or a refusal has stopped it, and at least one item has moved | `to`: the new place of each item moved. The items rearranged in the place of arrival are included |

- While the move is awaited, the item can still be drawn under the pointer at its former place.
- An item does not move when the preview gives a warning, when the move is refused or when the game is running. The item then opens its card as usual.
- When no item of a series has moved, `ItemMoveDialog` does not call `justMoved`.
- An item put in the buffer has not moved in its save.

**When an item is forgotten.** `pointAt(pointed)` of `useHoverCards` decides it. `pointed` is the id of the item under the pointer. It is `undefined` over empty ground. `useHoverCards` calls `pointAt` at each `mousemove` on `root`, and at each hover of an item. `pointAt` looks at each item just moved:

```mermaid
flowchart TD
  point["pointAt(pointed)"] --> from{"does idAt find it at its former place?"}
  from -- yes --> keep["it is kept"]
  from -- no --> to{"does idAt find it at its new place?"}
  to -- no --> keep
  to -- yes --> on{"what is under the pointer?"}
  on -- this item --> reached["it is kept, and marked as reached"]
  on -- another item --> forget["it is forgotten: the next hover opens its card"]
  on -- no item --> was{"has it been reached before?"}
  was -- no --> keep
  was -- yes --> forget
```

- The item has arrived when two conditions are met. No side reads it at its former place any more. One side reads it at its new place. The two sides can be read in any order.
- Before the arrival, no move of the mouse counts. The mouse is never quite still after a drop.
- After the arrival, the mouse can be over empty ground. The item is then forgotten only if the mouse has been on it before.
- `pointAt` drops the former place as soon as `idAt` no longer finds the item there. An item that comes back there later opens its card as usual.

The item is kept when `idAt` does not find it at its new place. This happens in these cases:

- the new place is not known yet. At the drop, `drop` gives `from` alone;
- the page has not read it there yet;
- the reading of its owner has failed;
- no side shows its owner;
- the item has left this place since, for example in the game. A new move in the application replaces the whole list instead;
- the page gives no `idAt`, like `FavouritesView` and `SpareView`.

Two more facts:

- While the pointer is over a window above the page, such as "Move to…", no item is forgotten. This window is outside `root`.
- `pointAt` of `hoverCards.ts` uses no timer. `cardAutoClose.ts` has another function named `pointAt`: it starts and stops the timers of the [cards that close by themselves](#card-that-closes-by-itself-usecardautoclose).

### Item found again after a read (`rereadItem.ts`)

`rereadItem(previous, items)` gives the item `previous` in a new read of its owner, or `undefined`. It only looks at the items of the same `ownerId`.

| `ItemRecord.id` | Found by |
|---|---|
| without `#`: the identifier that the game gave to the item | the same id, wherever the item is |
| with `#`: a compact item, or a duplicated identifier | the same `location`, `x`, `y` and `contentHash` |

- When an id without `#` is not found, `rereadItem` also looks for the item by its place and its content. The reason is that the id gets a `#` when a copy of the item appears elsewhere.
- The number of a compact item changes when the save is written. So this number does not tell the item.

### Weapon set options (`weaponSets.ts`)

`weaponSetOptions()` gives the two views of the choice of the weapon set, for a `ViewSelector`:

| Value | Label | `title` |
|---|---|---|
| 0 | "I" | `layout.weaponSet` with `{ n: 'I' }`: "Weapon set I" / « Jeu d'armes I » |
| 1 | "II" | `layout.weaponSet` with `{ n: 'II' }`: "Weapon set II" / « Jeu d'armes II » |

These options have no `count`.

`layout.weaponSets` names the group of the two buttons: "Weapon set" / « Jeu d'armes ». `CharacterLayout` and `CharacterDetail` use it.

`withSet(text, set)` writes a text with its weapon set: "Right hand (weapon set II)" / « Main droite (jeu d'armes II) ». `slotName` and `levelInSet` use it.

`levelInSet(level, set)` writes a level with its weapon set: "lvl 6 (weapon set II)" / « niv. 6 (jeu d'armes II) ». `AuraChoice` and `TimedSkillChoice` use it. `levelText(n)` of `i18n.ts` writes the level alone. A no-break space keeps its number on the line of its word.

The sets I and II are the two weapon tabs of the game. `CharacterDetail.weaponSetInHand` of the API is the set in hand at the last save, 1 or 2.

| Set | Slots of the equipment |
|---|---|
| I | 4 and 5 |
| II | 11 and 12 |

The sheet of a character and the Transfer tab offer the choice even when both slots are empty. They offer none for a mule, nor for a save that could not be read. See [Owner panels](frontend-item-move.md#owner-panels-ownerpanel) and [Layout preview](frontend-item-move.md#layout-preview).

## Global styles

(`style.css` then `textures.css`, imported by `main.ts`)

`style.css` holds what every screen shares: the fonts, the variables, the zoom of the page, and the shared classes. A component keeps in its scoped style only what is its own. `textures.css` lays the textures over these rules (see [Texture layer](#texture-layer)). The values and the meaning of the colours are in [ui-design.md](ui-design.md).

### Fonts

The application ships its two fonts in `src/assets/fonts/`. It asks no font and no style sheet from the network.

| File | What it is |
|---|---|
| `cinzel-var.ttf` | Cinzel, a variable font (weights 400 to 900) |
| `cinzel-OFL.txt` | its licence, the SIL Open Font License |
| `sourcesans3-var.ttf` | Source Sans 3, a variable font (weights 200 to 900) |
| `sourcesans3-OFL.txt` | its licence, the SIL Open Font License |

`style.css` declares both with `@font-face` and `font-display: swap`.

| Variable | Font | Used for |
|---|---|---|
| `--display` | Cinzel | the titles and the tabs |
| `--body` | Source Sans 3 | the text and the numbers. It is the font of `:root`, with lining and tabular figures (`font-variant-numeric: lining-nums tabular-nums`) |

One rule of `style.css` gives the display font. Nothing else gives it. The rule lists the texts in the display font:

| Text | Selector |
|---|---|
| the name of the application | `.app-name` |
| the title of a window | `.window-title`, `.dialog-title`, the title of a `.title-strip` |
| the title of a block | `.panel-title`, `.section-title`, `.card-band`, `.band-title` |
| the title of a group | the classes of the titles of groups |
| a tab | `button[role='tab']` |
| the name that opens a sheet (character, shared stash) | `.sheet-name` |
| the name that opens a detail (mercenary, quest, skill) | `.detail-name` |
| the name of a character, on its card and on its row | `.character-name` |

How to use it:

- The class gives the font, never the tag. A heading without one of these classes keeps the body font.
- No component writes `var(--display)`. To put a text in the display font, give it one of the classes of the rule, or add its class to the rule.
- Every other name keeps the body font: items in lists, tiles and cards, and the name of a collection entry. The class `.item-name` gives the name of an item the body font in semi-bold.

Two rules bring the body font back inside a title:

- the count next to a title, in `.faint`: "Equipment (10)";
- the chevron of a foldable title (`.chevron`): Cinzel has no "▾".

### Zoom of the page

The whole application grows with the window. `style.css` sets the variable `--z`. The rule `#app { zoom: var(--z); }` enlarges the page, with the windows over it and the toasts.

| Window, width × height at least | `--z` |
|---|---|
| smaller | 1 |
| 1800 × 900 px | 1.15 |
| 2200 × 1100 px | 1.3 |
| 2500 × 1250 px | 1.45 |

Each step needs both the width and the height. The steps are media queries on `:root`. No step goes above 1.45.

What a component must know:

- In the enlarged page, `100vh` is `--z` times too tall. A component never measures the window in `vh` nor `vw`.
- It uses `--screen-width` and `--screen-height` instead. They are the size of the window in the unit of the enlarged page: `calc(100vw / var(--z))` and `calc(100vh / var(--z))`.
- `App.vue` gives `.app` the height `--screen-height`. `PopWindow` limits its window with both variables.
- A media query sees the real window, not the enlarged page. From the first step, the page is never narrower than 1565 px (1800 / 1.15).
- The property `zoom` enlarges the page once, on `#app`. Only one other rule writes `zoom`: the frame of a window, which cancels the zoom of the page (see [Windows of a page](#windows-of-a-page)).
- A script that compares a pointer distance with a distance of the page divides by the zoom (see [Floating card moved by its band](#floating-card-moved-by-its-band-usedraggablecard)).

### Windows of a page

A window is a column or a big block of a tab. It has the class `window` of `style.css`, which draws the gold frame. The frame belongs to the windows of the page, never to what they hold. A window never holds another window.

| Class | What it is |
|---|---|
| `.window` | a window of a page: the gold frame. It never scrolls by itself |
| `.window.side` | a side window: `side` comes after `window`. `textures.css` gives it the worn metal instead of the stone |
| `.window-title` | the title strip of a window, a direct child of `.window` |
| `.title-strip` | a title strip that holds a title (`h2`, `h3` or `.panel-title`) and a button, a direct child of `.window` |
| `.window-body` | the part of a window that scrolls inside its frame |
| `.window-foot` | the foot of a window, after its `.window-body`: a thin line above it, its content on the right. It stays visible while the body scrolls (**Save**, the pager of a history) |
| `.dialog` | the window that opens over the page: the same frame, with a shadow. Only `PopWindow` uses it, with its title strip `.dialog-title`. The strip has the ornament band of `.window-title`. The rest of the dialog has no texture |

- The frame is one image, `assets/frame.svg`: two gold hairlines and a flourish at each corner. `border-image` cuts it in nine slices. A pseudo-element `::before` of the window draws it over the 1 px border, so the window needs no extra markup.
- The `::before` cancels the zoom of the page: `zoom: calc(1 / var(--z))`. Its `inset` (-1 px) and its `border` (24 px) are multiplied by `--z`. So the frame keeps its size in the enlarged page.
- The frame cancels the zoom because of Firefox. Inside an element zoomed by CSS `zoom`, it cuts a `border-image` at the wrong places. It then stretches the corners along the sides.
- An image cannot read the CSS variables. The golds of `frame.svg` are written in the file, and a test checks that they are the golds of the palette.
- The frame is drawn in the box of the window. It would scroll away with the content, so the content scrolls, not the window.
- `--window-pad` is the padding of a window: 4 px by default, the inside of the frame. A window sets a larger value for its content. The title strip takes the padding back, so it always touches the frame.

The windows of each tab:

| View | Windows, in the order of the page |
|---|---|
| `CharactersView` | `FolderSidebar` (title `sidebar.title`), the list `main`, and the sheet `aside.drawer` when one is open |
| `ItemsView` | the search (`ItemFilters`, title `items.searchLabel`) and the results (title `tab.items`). The card of the item is a column inside the results, not a window |
| `CollectionView` | the collections (title `collection.window.collections`), the wall (title: the collection shown) and the statistics (title `collection.window.statistics`). The cards of the entries are not windows |
| `ScansView` | the scans (title `scans.title`) and the settings (`ScanSettings`, title `backup.tab.settings`), in a `.settings-page` |
| `BackupView` | the state (`BackupState`), the backups to restore (`BackupRestore`), the history (`BackupHistory`) and the settings (`BackupSettings`), in a `.settings-page`. The sheet of a character of a backup opens in a `PopWindow`, so it is not a window of the page |
| `MoveView` | the left owner (`OwnerPanel`, title: the owner shown), the buffer (title `buffer.title`), the right owner, the favourites panel (title `favourites.panelTitle`). The cards of the hovered items are not windows |
| `FavouritesView` | the lists (`FavouriteLists`, title `favourites.title`), the open list (`FavouriteEntries`, title: its name, or `favourites.panelList` without a list) and the search (`FavouriteAddItems`, title `favourites.addItems`, then "·" and `favourites.addItemsTo` when a list is open). The cards of the hovered items are not windows |
| `SpareView` | the copies better than a worn one (title `spare.better`) and the spare copies (title `spare.title`, or `spare.titleAlone` when there is no cell to free). The cards of the hovered items are not windows |

Seven of these windows are side windows:

| View | Side windows | Element |
|---|---|---|
| `CharactersView` | `FolderSidebar` and the list | `aside.sidebar`, `main.main` |
| `ItemsView` | the search | `aside.filters-window` |
| `CollectionView` | the collections and the statistics | `aside.collections`, `aside.statistics` |
| `FavouritesView` | the lists and the search | `aside.lists-column`, `aside.add-items` |

### Shared classes

| Class | What it gives |
|---|---|
| `.panel` | a block of the character sheet: a gold strip on its top edge and a dark veil, no gold frame and no title strip. A `.panel` inside another one has a thin border and no strip. Its title is a `.panel-title` |
| `.panel-title` | the title of an inner block: a panel, a grid of items, the favourite lists of an item |
| `.section-title` | the title of a part of a window, on a divider: a group of characters, a history |
| `.card-block` | a block of an item card (`ItemCardColumn`), in its own frame. An empty block is hidden |
| `.card-band` | the header of a `.card-block`, and of the menu of the favourite lists (`FavouriteListMenu`): its title on the left, its count on the right. A long title wraps. The count never moves nor wraps |
| `.sr-only` | a text for a screen reader alone, off the screen |
| `.chip-list` | names shown as chips: the active filters of the Items tab |
| `.item-line` | the line under a row of a list of items: 1 px, `--border`. It is on the results and the group banners of the Items tab (`ItemResultRow`, `ItemsView`) and on the rows of a sheet (`SheetItems`). Its rule starts with `#app`: it wins over the transparent border of a row of a sheet |
| `.help-line` | the help sentence of a tab of the character sheet: 12.5 px, `--muted`, no margin |
| `.card-beside` | a list with the docked card of an item at its right (see [Card beside a list](#card-beside-a-list-card-beside)) |
| `.in-view` | a floating card never higher than its page (see [Card kept inside its page](#card-kept-inside-its-page-in-view)) |
| `.floats` | the look of what floats over the page: an open list, a menu, a floating collection entry, a toast. The blocks of a floating item card (`.card-column.floating > .card-block`) share the same rule. `textures.css` puts the floating item card and the floating collection entry on very dark stone |
| `.grip` | the top band by which a floating card is moved: the move cursor and a mark of six dots |
| `.tile-grid` | a grid of item tiles: the buffer, the favourites panel. Its rule for the image also covers the rows of `FavouriteEntries` and of `SpareRow` |
| `.item-frame` | the same tile outside a `.tile-grid`: the tiles of `ItemMoveDialog` |
| `.subtabs` | a bar of sub-tabs (see [Tabs and sub-tabs](#tabs-and-sub-tabs)) |
| `.settings-page`, `.settings-grid` | the page of a tab with its settings in a column on the right, see below |
| `.form-field` | a field of a form: its label above, its input, its hint under it. A text input takes the full width |
| `.field-label` | the label of a field, in `--muted` |
| `.field-hint` | the hint under a field or under a row of a form, in `--muted`. A `strong` inside it is the part that must be read: semi-bold, in the colour of the text |
| `.state-facts` | the facts of a state, a `dl`: one line per fact, its label (`dt`, `--muted`) then its value (`dd`, semi-bold). A badge can follow the value |
| `.unsaved` | the mark of the changes not saved, in the foot of a settings window: a gold dot, then its text. It takes the room on the left of **Save**. The import window uses it to ask for the missing choice |
| `.history-row` | a row of a history. With `.error`, a run that failed: a red tint and a red bar on its left (`--game-red`) |
| `.history-cause` | why a run failed: a line of its own in the grid of the row, from the third column, in `--game-red` |
| `.trigger-badge` | the badge of what started a backup or a scan, see below |
| `.hover-check`, `.hover-check-host`, `.checking` | the checkboxes shown on hover (see [ui-design.md](ui-design.md#checkboxes-shown-on-hover)) |
| `.error-text` | the text of an error (see [Error messages](#error-messages)) |

A floating card being moved has the class `dragging`, on `.floats` or on `.card-column`.

**Page with a settings column.** `BackupView` and `ScansView` use it.

- `.settings-page` fills the tab. It is the query container `settings-page`, measured on its width.
- `.settings-grid` is its only child. It has two children: the main part, then the settings window. The row has the height of the tab, so each window scrolls inside its frame.
- The view sets two variables on `.settings-page`: `--side-width`, the width of the settings column, and `--side-width-narrow`, its width in a page of 1300 px or less.
- A `PopWindow` goes next to `.settings-page`, not inside it. Some browsers place a fixed element in its query container, not in the page.

**Badge of a trigger.** The element carries `badge trigger-badge`, then the trigger of the API in lower case.

| Trigger class | Who started the run | Colour, border |
|---|---|---|
| `manual` | the user | `--gold-pale`, `--gold-deep` |
| `daily`, `scheduled` | the application alone | `--automatic`, `--automatic-border` |
| `game_start`, `game`, `game_stop`, `live` | the game | `--warn`, `--warn-border` |
| any other | | the colours of `.badge` |

### Texture layer

(`textures.css`, imported by `main.ts` and `overlay.ts` right after `style.css`)

`textures.css` lays the textures over the rules of `style.css`. A texture is written in this file and nowhere else. The look, the table of the textured elements and the sources of the tiles are in [ui-design.md, Textures](ui-design.md#textures).

What the file holds:

| Part | What it does |
|---|---|
| `--plate-top`, `--plate-bottom`, `--plate-relief` | variables of `:root`: the veil and the relief of the plate of a button. The hovered and pressed states only change these variables |
| `#app .overlay-surface`, `#app .overlay-band` | the shadow of the surfaces of the overlay, and the dark shadow of their texts. A framed surface has no background |
| `.overlay-texture.metal`, `.stone`, `.ornament`, `.dark-stone` | the textures of the overlay, on a layer under the texts. A framed surface has two of them: one for its head, one for its content (see [Opacity of the surfaces](#opacity-of-the-surfaces)) |
| `#app > .app`, `#app > .app > .top` | the stone of the page and the metal of the header. The page stone is on the root of the application, not on `body`, which the zoom leaves out |
| `.window`, `.window.side` | the stone of a window, the metal of a side window |
| `.window > :is(.window-title, .title-strip)`, `.dialog > .dialog-title` | the ornament band of the title strips |
| `.card-band`, `.description > .where` | the headers of an item card, its first band included, and the header of the menu of the favourite lists: worn metal closed by a gold strip. The rule only paints |
| the button rule | the stone plate of `button` and `a.button`. Its `:not(…)` list names the buttons that keep no plate |
| `#app :is(button, a).primary` | the stone plate of the main button, or of a link that takes its look, in the gold frame of `style.css` |
| `#app .grid.cells` | the stone slot of each cell of a grid of items (`ItemGrid`). The slot follows `--cols` and `--rows` of the grid |
| `.card-column.floating > .card-block`, `.entry-detail.floats` | the very dark stone of a floating card |
| `#app .tile-grid > li:not(.shown, .picked)`, `#app .item-frame`, `#app .favourites-view .entries > li:not(.shown, .picked)`, `#app .spare-view .entry:not(.shown)` | the darkened stone of an item of the Transfer tab or of "Move to…". The item shown and a ticked favourite stay flat, under their gold |
| `.section-title`, `.subtabs` | the gold strip of the dividers |
| `#app :is(.character-card, .character-row):not(.selected, .open)` | the metal of the card and of the row of a character. A ticked card or row, and the row of the open sheet, keep the flat background of their component |

How it is written:

- The files of the tiles are in `src/assets/textures/`: six `.webp` files and `cell-slot.png`. The layer uses every file of the folder, and no other image.
- A selector that must win over the scoped rule of a component starts with `#app`, as in `style.css`.
- The layer writes no text colour. Its only colours are the variables, black veils, white lights and the gold frame of the main button, copied from `style.css`.
- The layer uses no unit that follows the window (`vh`, `vw`) and no `--screen-` variable.

The `:not(…)` list of the button rule:

| Entry | Buttons left without a plate |
|---|---|
| `[role='tab']` | the tabs |
| `.ghost`, `.link` | the icon buttons, the buttons presented as links |
| `.primary` | the main button, which has its own rule |
| `.danger` | the buttons of an action that cannot be undone |
| `.chip`, `.stash-owner`, `.trigger` | the chips, the shared stash button of `OwnerPicker`, the button of `SizeSelect` |
| `.buffer-toggle`, `.star` | the buffer button (`BufferToggle`) and the star of the favourite lists (`FavouriteButtons`). They keep the flat plate and the hairline of `style.css` |
| `.copy`, `.fold`, `.group-title`, `.item`, `.pick`, `.row`, `.tile` | buttons that their component draws as a row, an item, a tile or a title |
| `.overlay-band` | the folded band of the overlay. Its texture is on its own layer |
| `:not(.views) >` before the button | the choices of a `ViewSelector`, by their parent `.views` |

Two rules for a new screen:

1. A new side window gets the class `side` after `window`. Add it to the test of the side windows in `windows.test.ts`.
2. A new button that its component draws without a plate goes into the `:not(…)` list. A test of `textures.test.ts` fails otherwise (see [testing.md](../development/testing.md#guard-tests-of-the-styles)).

### Tabs and sub-tabs

One rule of `style.css` gives the look of a tab. It is on the attribute of the button, not on a class:

| Selector | What it gives |
|---|---|
| `button[role='tab']` | a tab: plain text in the display font, without the plate of the other buttons |
| `button[role='tab'][aria-selected='true']` | the open tab: its colour, the gold line under it (`::before`) and the gem in the middle of the line (`::after`) |
| `.subtabs` | a bar of sub-tabs, on a thin line. `textures.css` turns the line into a gold strip. It moves the gold line and the gem of the open tab up by 1 px, onto the strip |

So a tab bar only needs `role="tablist"`, and `role="tab"` with `aria-selected` on its buttons. The tabs carry no class for their state.

The front end has eight tab bars:

| Bar | Component | Class of the bar |
|---|---|---|
| the tabs of the header | `App.vue` | `nav.tabs` |
| the tabs of the character sheet | `CharacterDetail` | `.subtabs` |
| the tabs of the stash sheet | `StashDetail` | `.subtabs` |
| the tabs of the Settings window | `SettingsDialog` | `.subtabs` |
| the sub-tabs of the Transfer tab | `TransferView` | `.subtabs` |
| the tabs of a shared stash in the Transfer tab | `StashTabs` | `.subtabs` |
| the sub-tabs of the Log tab | `LogPanel` | `.subtabs` |
| the tabs of the card of an item, in the application and in the overlay | `CardTabs` | `.subtabs` |

A bar changes the look of its tabs with these variables, set on the bar:

| Variable | What it changes |
|---|---|
| `--tab-color` | the colour of a tab |
| `--tab-open-color` | the colour of the open tab |
| `--tab-inset` | the gap between the sides of the open tab and its gold line |
| `--tab-side` | the padding on each side of a tab |
| `--tab-size` | the size of the letters |
| `--tab-spacing` | the spacing of the letters |

### Marks of the item shown and of the picked items

`style.css` holds the marks of the items. Its rules start with `#app`. So they win over the scoped rules of the components, on hover too.

| What | Selector | Mark |
|---|---|---|
| a tile of the item shown | `.tile.sel` (`ItemGrid`, `EquipmentDoll`), `.tile.shown` (`CollectionTile`) | a gold frame and a gold background |
| a tile of a picked item | `.tile.picked` (`ItemGrid`, `EquipmentDoll`) | the same gold frame and background, and the tick `PickMark` |
| a tile of the item shown, in the buffer and in the favourites panel | `.tile-grid > li.shown` | the same gold frame and background |
| a ticked favourite | `.tile-grid > li.picked` (favourites panel), `.favourites-view li.picked` (open list) | the same gold frame and background, and the tick `PickMark`. In the open list, they replace the mark of the row shown |
| a row of the item shown | `.result:has(> .row.sel)` of the Items tab, `.row:has(> .item.sel)` of the sheets, `li.shown` in `.favourites-view` (open list and results of "Add items") and in `.spare-view` (both windows) | a gold highlight, and a gold bar on its left (`--selection-bar`). The status icons change too, see below |
| a row of a picked item, in a sheet | none | its ticked checkbox `input.pick` tells it |

- In the Items tab, the banner of a closed group has the bar and the highlight too, when the item shown is one of its copies.
- An unusable item (`.unusable`) keeps its red background under the gold frame.
- A copy listed under its group (`.row.child.sel`) has its bar after the indent.
- The bar starts at the edge of the row, under its border (`background-origin: border-box`). So the gold border of a row of the open list does not make the bar wider.
- No mark is a blue frame.

Every vertical gold bar of a selection reads its width from the variable `--selection-bar` of `style.css`. The list of these bars is in [ui-design.md, Details of some marks](ui-design.md#details-of-some-marks).

The status icons (`ItemBadges`) on the row of the item shown:

| Part of the icon | Colour on this row | Why |
|---|---|---|
| the value (`.text`) | `--text`, for every status icon | the row sets `--badge-color` to `--text`, and the value reads this variable |
| the pictogram and the border | the colour of the icon, unchanged | the box of the icon (`.item-badge`) does not read `--badge-color` |

The colour of the icon comes from the inline colour of a statistic, or from the class `.badge-ethereal`, `.badge-skilltab` or `.badge-sockets`.

### Variables

[ui-design.md](ui-design.md) lists the variables of `:root` with their values. A component uses a variable, not a literal:

| Family | Variables |
|---|---|
| golds | `--gold`, `--gold-pale`, `--gold-dim`, `--gold-deep` |
| what went well, and a warning | `--ok`, `--ok-border`, `--warn`, `--warn-border` |
| what the application does by itself | `--automatic`, `--automatic-border`: the badge of a scheduled scan or of a daily backup |
| chosen or open | `--chosen-bg`, the warm background of what is chosen or open |
| free room of a size in a grid | `--spot-line`, `--spot-bg` |
| recessed cells | `--well`, `--black`, `--mark-bg` (the background of a mark in the corner of an item) |
| red of the game texts | `--game-red`: unmet requirements, Warlock class |
| windows | `--veil` (the veil behind a `PopWindow`), `--window-gap` (the gap between two windows of a page) |
| corners | `--radius` (0: square corners) and `--radius-float` (the rounded corners of what floats) |
| shadow of what floats | `--shadow-float` |
| fonts | `--display`, `--body` |
| zoom | `--z`, `--screen-width`, `--screen-height` |

Guard tests keep these rules (see [testing.md](../development/testing.md#front-test-conventions)):

- a colour, a rounded corner or a font written in a component must be in the exact list of the allowed literals of `localStyles.test.ts`;
- a literal colour written in three components or more must become a variable;
- a rule for the hover sets no size: no width, height, margin, padding, border width, font size nor line height.

<a id="no-size-in-a-hover"></a>**No size in a rule for the hover.** An element that shrinks under the mouse loses the hover. It takes its size back, is hovered again, and so on: it flickers. A size that the hover only repeats has the same risk. The rule of the hover is more precise, so it wins over the size that a view gives to the same element. A rule shared with the hover holds only what the hover of `style.css` would change, such as the background.

## Application icon

(`public/favicon*.svg`, `public/favicon-*.png`, `index.html`)

The icon has two drawings:

| Drawing | Files | Used by |
|---|---|---|
| detailed | `favicon.svg` | the logo of the header, the About window, the `.ico` from 48 px |
| simplified | `favicon-16.svg`, `favicon-24.svg`, `favicon-32.svg` | the browser tab, the notification area, the `.ico` at 16, 24 and 32 px |

- Each simplified SVG is drawn pixel by pixel for its own size.
- The browser tab shows two PNG files: `favicon-16.png` and `favicon-32.png`.
- The script `installer/windows/make_icon.py` renders them from these SVGs.
- A tab is 16 px wide. A HiDPI screen draws it with 32 pixels.
- `index.html` declares only these two PNG files, as `<link rel="icon">` with their `sizes`.
- It declares no SVG icon. A browser prefers an SVG icon to PNG files, so it would show the detailed drawing.
- The test `indexHtml.test.ts` checks these declarations and that each file exists in `public/`.

The backend serves these files like any file of `public/`, with `no-cache` (see [architecture.md](architecture.md#http)).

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

(`skillIcons.ts`, skill trees)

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

(duplicates reported by `groma lint`)

A function needed by several components lives in one module of `src/`, never copied into each component.

| Function | Module | What it does | Used by |
|---|---|---|---|
| `plainText(s)` | `searchText.ts` | gives the text as `normalize` of the backend does: the replacements of `normalizeSearchText`, except those of the ligatures | `normalizeSearchText`, `groupKey` |
| `normalizeSearchText(s)` | `searchText.ts` | gives the text as the filters compare it: NFD, combining marks removed, lower case, `’` → `'`, no-break space → space, ligatures as two letters (`œ` → `oe`, `æ` → `ae`). The backend makes the same replacements for the item search. The function keeps the spaces. No sort uses it | `nameFilter`, `itemFilter` |
| `nameFilter(text)` | `searchText.ts` | gives the filter by name for a text, see below | the character filter of `CharactersView`, the search by name of the collection wall (`filterByName` of `collectionWall.ts`), the mules and the lost favourites of the overlay (`OverlayRooms`, `OverlayFavourites`) |
| `itemFilter(text)` | `itemMatch.ts` | gives the filter of the items for a text, see below | `SheetItems`, `StashStacks`, `leftOut` |
| `leftOut(text, items)` | `itemMatch.ts` | gives the ids of the items that the filter leaves out. An empty text leaves none out | `CharacterLayout` and `StashOverview` (the dimmed tiles) |
| `itemPlace(record)` | `itemPlace.ts` | gives the place of an item in its group, see below | `SheetItems` |
| `slotName(slot)` | `ownerLabel.ts` | names an equipment slot (1 to 12), followed by " (weapon set II)" for the slots 11 and 12 (`withSet`) | `itemPlace`, `locationLabel` |
| `ownerLabel(owner)` | `ownerLabel.ts` | names an owner in the owner lists: its name, or `itemMove.archivedOwner` ("name (folder)") when it is archived | `ItemMoveDialog`, `OwnerPicker`, `OwnerTitle`, `MoveView`, `BufferPanel` |
| `recordPlace(place)` | `ownerLabel.ts` (TASK-26) | says where an item is, see below | `ItemSearchPicker` (its results), `notFoundText` |
| `recordOwner(place)` | `ownerLabel.ts` | the owner part of `recordPlace` alone | `recordPlace`, `FavouritesPanel`, `FavouriteEntries` (each copy of an entry), `ItemMoveDialog` |
| `locationLabel(location, x)` | `ownerLabel.ts` | names a location key, see below | |
| `notFoundText(entry)` | `ownerLabel.ts` | the mention of a favourite without a copy, see below | |
| `startRecordDrag(event, record)` | `itemDrag.ts` | starts the drag of an `ItemRecord`: `startItemDrag` with its id, inventory size and equipment slots | `ItemGrid`, `EquipmentDoll`, which keep their own `drag` event |
| `recordIcon(record)` | `itemTypeIcons.ts` | gives the icon of an `ItemRecord`: `itemTypeIcon` with its code, category and image hints | `ItemGrid`, `EquipmentDoll` |

`nameFilter(text)` gives a function. This function tells whether a name holds the text. It works in these steps:

1. It cuts the text into parts, at the spaces. A no-break space counts as a space.
2. It turns each part, and the name, into words of letters and digits separated by one space. `l'oeil` becomes `l oeil`.
3. It looks for each part anywhere in the name. The words of one part must follow each other. The parts can be in any order.

A text without words keeps every name.

The item search of the backend cuts the text in the same way (`word_list` and `parse_query` of `d2r-core` `search.rs`). Four things differ:

| Text typed | Item search | `nameFilter` |
|---|---|---|
| `quin` | looks at the start of a word only. It does not find "Harlequin" | looks inside a word too. It finds "Harlequin" |
| `-` before a word | leaves out what holds the word | ignores the `-` |
| double quotes, or `\|` between words | looks for a phrase, or for one of the words | reads these signs as separators of words only |
| a number, then a word of the sockets: `2 sockets` | joins them into one phrase (`join_socket_counts`, same file). It finds the items with exactly 2 sockets | reads two parts, as for any other text |

`itemFilter(text)` gives a function. This function tells whether an item matches the text:

- every word of the text must be in the name, the base or the properties of the item;
- an empty text keeps every item.

`itemPlace(record)` depends on where the item is:

| Item | Place |
|---|---|
| worn | its slot (`slotName`) |
| in a grid | its column and its row (`detail.place`). `GRID` lists the locations that are grids |
| elsewhere | nothing |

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
| `equipped`, slot of the weapon set II (11, 12) | the same, plus the set (`withSet`): "Equipment — Right hand (weapon set II)" |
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
| `toasts` | the toasts shown. A toast has `closable` true when it stays until the user closes it |
| `navigate` | the sheet to open, set by `openOwner(ownerType, ownerId, itemId?)` |
| `openFavourites` | the request to open the favourites: `{ item?, list? }`. `openFavourites(item?, list?)` sets it. A request with an `item` also filters the lists, until the request is `null`. See [Navigation to the favourites](frontend-item-move.md#navigation-to-the-favourites) |

| Function | What it does |
|---|---|
| `refreshStatus()` | reads the status and keeps its language in `localStorage` (`lang`) |
| `toast(text, kind, ms, action?)` | shows a toast. `kind` is `ok` (the default), `error` or `info`. It goes after `ms`, 4.5 s by default. With `ms` null, it stays until the user closes it. `action` adds a button, see below. It returns the id of the toast |
| `closeToast(id)` | removes the toast `id`, if it is still shown |
| `toastError(e)` | shows an error toast (7 s) |
| `muleRegex()` / `isMule(name)` | the mule pattern of the status, case-insensitive, cached while the setting does not change; `null` when blank or invalid |
| `qualityClass(quality, runeword, category)` | the `q-*` class of a name: `q-runeword` for a runeword, `q-rune` for an item of category `rune`, otherwise `q-<quality>`. `ItemGrid` calls it with an empty category for the border of a tile, so a rune tile is not orange |

`App` shows the toasts at the bottom right, in a `.toasts` area with `aria-live="polite"`.

- Each toast is a `div.toast.floats`. The class `floats` of `style.css` gives it the look of what floats over the page (see [Shared classes](#shared-classes)).
- Every toast has the same look, whatever its `kind`. A toast carries no class for its kind.
- Each toast puts its text in `.text`. The text of an `error` toast also has the class `.error-text`. This is the only difference between the kinds.
- A toast with `closable` true also has `button.close`. It is an icon-only button ✕ (`ghost`). Its name is "Close the message" (`toast.close`), as `aria-label` and `title`. A click on it calls `closeToast`.
- A toast with an `action` also has `button.action` (`small`). The `action` is a `ToastAction`: `{ label, run }`. The button shows the `label`. A click on it closes the toast, then calls `run`. The removal of a favourite uses it for "Undo". So does the [drop of an item](frontend-item-move.md#undo-of-a-drop).

Three toasts stay until closed:

- the success of a restore of a backup of the collection;
- the success of an import of the data;
- the success of the deletion of a dated collection.

They can hold full paths.

`useStatusPolling` (`statusPolling.ts`) reads the status every 10 s, or every 2 s while the game runs.

## REST client

(`api.ts`)

`api` has one function per route, through `request`.

### Routes of the restore

(routes of `/api/backup/copies`, see the Backlog task TASK-14)

| Function | Answer |
|---|---|
| `backupCopies()` | `BackupCopy[]` `{ day, date, characterCount }`, newest first |
| `backupCharacters(day)` | the `CharacterInfo[]` of that backup |
| `backupCharacter(day, folder, name)` | the `CharacterDetail` of a character of the backup |
| `restoreCharacter(day, folder, name)` | POST `{ folder, name }`; `RestoreResult` `{ name, folder, replaced, setAside, files }` |
| `openBackupFolder()` | POST `/api/backup/open-folder`, 204: opens the backup folder of the settings in the Windows Explorer |
| `openBackupCopyFolder(day)` | POST `/api/backup/copies/{day}/open-folder`, 204: opens the folder of that backup in the Windows Explorer |
| `deleteBackupCopy(day)` | DELETE `/api/backup/copies/{day}`, 204: sends that backup to the Windows Recycle Bin |

`day`, `folder` and `name` are encoded with `encodeURIComponent`.

### Routes of the collection

| Function | Route and answer |
|---|---|
| `collection(choice?)` | GET `/api/collection`, with `?which=dated` for the dated collection, or `?which=trophy&started=<startedAt>` for a trophy; `CollectionView`. Without `choice`, the global collection |
| `datedCollections()` | GET `/api/collection/dated`; `DatedCollections` `{ enabled, total, dated: { state, startedAt, endedAt, found }, trophies: [{ startedAt, endedAt, found }], trophiesReadable }` |
| `startDatedCollection()` | POST `/api/collection/dated`; 201 `{ startedAt }` |
| `deleteDatedCollection()` | DELETE `/api/collection/dated`; `DatedCollectionDeleted` `{ found, setAside }` (`found` null for an unreadable dated collection, `setAside` null without a file) |
| `markCollectionSeen()` | POST `/api/collection/seen`; `{ seen }` |
| `collectionCopies()` | GET `/api/collection/copies`; `CollectionBackup[]` `{ day, date, readable, startedAt, found, datedStartedAt, datedUnreadable, trophies, currentWonAsTrophy }`, newest first (`startedAt` and `found` null for an unreadable backup of the collection; `datedStartedAt` null without a readable dated collection; `trophies` null when they cannot be read) |
| `reference(key)` | GET `/api/reference?key=<key>`. `key` is the key of an entry of the catalogue, `unique:<id>` or `set:<id>`. Answer: `ReferenceItem` (see [Text of a reference item](#text-of-a-reference-item-referenceitemtext)). The backend refuses a key that names no unique nor set item of the game kind shown, with [`NOT_FOUND`](api.md#not-found). The cases are in [api.md](api.md#item-described-from-the-tables). The message of this error is in the interface language |
| `restoreCollection(day, dated?)` | POST `/api/collection/restore` `{ day, dated }` (`dated`: `DatedChoice`, `keep` or `replace`, absent without a choice); `CollectionRestored` `{ day, startedAt, found, setAside, dated, datedSetAside, datedWonAsTrophy, trophiesAdded }` (`setAside` null when the mode had no collection file; `dated`: `DatedOutcome`) |

### Routes of the data

| Function | Route and answer |
|---|---|
| `dataExportUrl()` | `/api/data/export`: the URL of the download link, never fetched by the client |
| `inspectDataImport(zip)` | POST `/api/data/import/inspect`; `DataImportInspection` `{ exportedAt, applicationVersion, settings, collections, favouriteLists, histories, datedCollections, trophies }` (`datedCollections`: `ImportedDatedCollection[]` `{ mode, startedAt, currentStartedAt, currentUnreadable, alreadyTrophy, currentWonAsTrophy, choiceRequired }`; `trophies`: `ImportedTrophies[]` `{ mode, trophies, trophiesAdded }`, one per trophies file of the zip) |
| `importData(zip, dated?)` | POST `/api/data/import`, with `?dated=keep` or `?dated=replace` when the user chose; `DataImportResult` `{ settings, collections, favouriteLists, histories, datedCollections, trophies }` (counts; `datedCollections`: `DatedImported[]` `{ mode, dated, setAside, wonAsTrophy }`; `trophies`: `TrophiesImported[]` `{ mode, trophiesAdded }`, one per trophies file of the zip, 0 when none was new) |

- `request` sends a `Blob` body (the zip) as is, and forces the header `Content-Type: application/zip`. A browser may label a `File` `application/x-zip-compressed`, which the backend refuses (415). No `FormData`.
- `ImportedCollection` is `{ mode, startedAt, found, current }`. Its `current` is a `CurrentCollection` `{ state, startedAt, found }`:
  - `state` is `notStarted`, `started` or `unreadable`;
  - `startedAt` and `found` are null outside `started`.
- `ImportedFavouriteList` is `{ mode, name, exists }`.
- `ImportedHistory` is `{ history, exists }`, with `history` `scans` or `backups`.
- In both, `exists` says the file replaces one of the application.

### Route of the spare copies

`spare()` reads `GET /api/spare`. It takes no argument. It answers `SpareItems` ([data-model.md](data-model.md#spare-copies-of-an-item)): `better`, `spare` and `cells`.

### Routes of the favourite lists

(routes of `/api/favourites`, TASK-26)

| Function | Argument |
|---|---|
| `favourites()` | |
| `createFavouriteList(name)` | |
| `renameFavouriteList(name, newName)` | |
| `deleteFavouriteList(name)` | |
| `addFavourite(list, itemId, position?)` | the `ItemRecord.id`, then the index of the entry in the list. Without `position`, the item goes at the end |
| `removeFavourite(list, id)` | the game identifier `FavouriteItem.id` |
| `favouritesToBuffer(list, entryIds)` | the game identifiers `FavouriteItem.id` of the chosen items, in the body `{ entryIds }` |

- Each of the first six answers the whole `FavouritesView`: `{ lists: FavouriteList[] }`, a `FavouriteList` being `{ name, entries: FavouriteItem[] }`.
- A `FavouriteItem` carries, besides its snapshot and its `copies`, `lastSeen: FavouriteLastSeen | null` (TASK-26):
  - its fields are `ownerType`, `ownerId`, `ownerName`, `folder`, `archived`, `location`, `x`, `y`;
  - it is where the last scan that found it saw its first copy;
  - null until a scan finds it.
- `favouritesToBuffer(list, entryIds)` answers `FavouritesBufferResult`: `favourites`, `buffer`, and the names `added`, `alreadyInBuffer`, `notFound`, `firstCopyOnly`.
- The list names are encoded with `encodeURIComponent`.

### Errors

Every error of the backend, application and HTTP layer alike, has the body `ApiErrorBody` `{ code, message, timestamp }`. `code` is an `ApiErrorCode`, one of the values of [api.md](api.md). The constant `API_ERROR_CODES` of `api.ts` lists the codes once. The type `ApiErrorCode` is taken from this list. A test checks that this list holds exactly the codes of the contract `openapi.yaml`.

| Case | `ApiError` built by `request` |
|---|---|
| an error body of the backend | `status`, `code`, and `message` shown as is, already in the interface language |
| a body that is not JSON, or JSON without a text `code` and `message` (answer of an intermediary) | the code `ERROR` and the translated text `httpError` (`Error 502` / `Erreur 502`) |
| an unreachable backend | the status 0, the code `OFFLINE` and the text `offline` |

### Dates

- Dates written as text by the API (`startedAt` of the histories, `timestamp` of the errors) have the type `ApiInstant`: RFC 3339 UTC with three fraction digits, `2026-01-01T10:15:30.120Z`. They are read by `instantMs` (`Date.parse`).
- The other dates (`scannedAt`, `nextScanAt`, `nextDailyAt`, `nextGameAt`, `lastModified`) are numbers of milliseconds.

## i18n

([`EF-LANG-01`](../functional/functional-specification.md#ef-lang-01))

### Four functions

| Function | Language | Used for |
|---|---|---|
| `t(key, params)` | interface | site texts |
| `tCount(key, n, params)` | interface | site texts with a count |
| `tItem(key, params)` | item | the labels of an item's sheet (`ItemTooltip`); the words and tooltips of the status icons (`itemBadges.ts`); the texts of the Skills tab (see [Skills](frontend-character-sheet.md#skills)); the names of the statistics, of the resistances and of the types of damage of a sheet (see [Formats and labels](frontend-character-sheet.md#formats-and-labels)) |
| `tItemCount(key, n, params)` | item | the texts with a count that describe an item: the sockets of the status icons |

Every key must exist in every language.

`tCount` is `t()` for a text with a count. `tItemCount` is `tItem()` for such a text. Both choose the singular or the plural text (see [Writing texts](#writing-texts)).

### One file per language

`src/locales/<code>.ts`, like `backend/crates/d2r-core/translations/<code>.json` on the backend. It exports by default a `LanguageDef` (`i18n.ts`):

| Field | What it is |
|---|---|
| `name` | the name of the language, written in that language (`English`, `Français`); offered by the two lists of `SettingsDialog` |
| `locale` | used for numbers and dates (`en-US`, `fr-FR`) |
| `messages` | the dictionary |
| `searchExamples` | the clickable search examples of the Items tab |
| `byteUnits` | the size units of `formatBytes` (`B`… / `o`, `Ko`…) |

Three functions write an instant in local time. The rows of the scans use `formatTime` and `formatDayOf`. The overlay uses `formatHour` and `formatDayOf`.

| Function | What it writes |
|---|---|
| `formatTime` | the time with its seconds: "15:04:09" in French, "03:04:09 PM" in English |
| `formatHour` | the time without its seconds: "15:04" in French, "03:04 PM" in English |
| `formatDayOf` | the day |

The units of `formatDuration` are the keys `duration.ms` and `duration.s`. `formatDays` writes a long duration, such as the duration of a trophy. It counts whole days and hours, rounded down:

| Key | Example or use |
|---|---|
| `duration.dh` | "3 d 5 h" |
| `duration.d` | "2 d" |
| `duration.h` | "23 h" |
| `duration.underHour` | a duration under an hour |

### Checks

- `locales/en.ts` is the reference: its keys define the `Key` type.
- Every other language types its dictionary `Record<Key, string>`, so that `vue-tsc` rejects a missing or extra key.
- `i18n.test.ts` (`list of the languages`) checks at run time that every language has the same keys as English, no empty text, and the same `{param}` placeholders.
- The same file refuses a plural written with brackets, such as "file(s)", in every dictionary.
- The same file refuses a digit in a `One` text, in every dictionary. Its test is `writes the real number in the singular, never a fixed "1" (0 is singular too in French)`. The number of a `One` text always comes from a parameter.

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
- the class abbreviation is the start of the class name sent by the backend;
- a language code that is not in the list falls back to English, for the interface and for the items.

### Adding a language

1. Copy `locales/fr.ts` to `locales/<code>.ts` and translate it: name, locale, messages, examples, units.
2. Add `<code>` to `LANGUAGES`.
3. The backend needs its own changes too: a `Language` variant, a translation file, a column of the game string tables. It only accepts `en` / `fr` in its settings ([`language`](configuration.md#language), [`itemLanguage`](configuration.md#itemlanguage), see [configuration.md](configuration.md)).

The whole procedure, step by step: [new-language.md](../procedures/new-language.md).

### Writing texts

- No text writes a plural with brackets, such as "file(s)". A text with a count has two keys. The plural has the key itself (`backup.failed`, "{n} failures"). The singular has the same key suffixed `One` (`backup.failedOne`, "{n} failure").
- `tCount(key, n, params)` and `tItemCount(key, n, params)` of `i18n.ts` choose between the two keys:
  - they ask `Intl.PluralRules` for the plural category of `n`. `tCount` uses the locale of the interface language, `tItemCount` the locale of the item language;
  - they take the `One` key when the category is `one`: 1 in English, 0 and 1 in French;
  - they take the plural key otherwise.
- `n` only chooses the form. The number shown is still a parameter (`{ n }`). A `One` text keeps its placeholder too.
- The type `CountKey` holds the keys that have a `One` twin. `vue-tsc` refuses `tCount` and `tItemCount` with any other key.
- A sentence with two counts has one key per count, so that each count takes its own form. The scan history writes "16 changed, 0 removed" with `scans.written` and `scans.removed`.
- The sockets tooltip (`badge.sockets`, "{total} ({used})") follows the same rule. It assembles the number of sockets (`badge.socketCount`) and the number of filled sockets (`badge.socketsFilled`). These two texts describe the item, so `tItemCount` chooses their form.
- Every text that agrees with a number goes through one of these two functions: `tItemCount` when it describes an item, `tCount` otherwise. `t()` and `tItem()` have no plural rule. One text is an exception: the toast of the favourites panel ([below](#one-keys-chosen-by-the-caller)).
- A text whose number is always 2 or more needs no `One` key for its number. It is read with `t()`:

  | Key | Why its number is 2 or more |
  |---|---|
  | `badge.homonymCopies` | `HomonymBadge` shows only when the character is in another folder too. It counts this folder and the others |
  | `items.copies` | the banner of a group shows from two copies on |
  | `itemMove.title`, `itemMove.done` | a single item takes the `One` key, which names it ([below](#one-keys-chosen-by-the-caller)) |
  | `tip.pieces` | the bonuses by number of pieces start at 2 in the game tables. The partial bonuses of a set are in the columns `PCode2a` to `PCode5b` of `sets.txt`. A piece whose `add func` is 2 in `setitems.txt` gives its list `n` with `n + 1` pieces (rules: [own bonuses](../functional/calculation-engine.md#own-set-bonuses-of-a-set-item), [bonuses of the set](../functional/calculation-engine.md#bonuses-of-the-whole-set)) |
  | `quests.summary.untouched` | it counts every quest of a difficulty where none is started |

- A `One` text never writes its number as a digit. The number is a parameter, because French also puts 0 in the singular.
- No visible text is written directly in a component, badges and `title` included. Every text goes through `t()`, or through `tItem()` when it describes an item.

### `One` keys chosen by the caller

Four `One` keys do not agree with a number they show. Their text names one thing instead. The caller chooses them with `t()`, not with `tCount`.

| Key | Text | Chosen when | Caller |
|---|---|---|---|
| `itemMove.titleOne` | "Move {name}": the title of the move window names the item | one item is moved | `ItemMoveDialog.vue` |
| `itemMove.doneOne` | "{name} moved to {owner}": the toast names the item | one item was moved | `ItemMoveDialog.vue`, `MoveView.vue` |
| `buffer.putOne` | "{name} put in the buffer": the toast names the item | always: `toggleBuffer` puts one item at a time | `moveBuffer.ts` |
| `collection.stats.chartOne` | "On {date}: {found} / {total} found": the summary of the chart names one date | the progress holds one day | `CollectionProgressChart.vue` |

`favourites.notFoundNamesOne` ("Not found: {names}.") shows no number either. It names the items. Two components write such a sentence:

- `FavouriteEntries.vue` calls `tCount` with the number of names. Only the French text changes: "Introuvable" or "Introuvables";
- `FavouritesPanel.vue` always reads the plural key, with `t()`. This is the exception to the rule of `tCount`: its toast is a brief message. In French, it says "Introuvables : {names}." even for one name.

### Shared count texts

Six keys write one number with its noun. Each has its `One` key.

| Key | English, plural and singular | French, plural and singular |
|---|---|---|
| `count.active` | "{n} active", "{n} active" | "{n} actifs", "{n} actif" |
| `count.archived` | "{n} archived", "{n} archived" | "{n} archivés", "{n} archivé" |
| `count.characters` | "{n} characters", "{n} character" | "{n} personnages", "{n} personnage" |
| `count.stashes` | "{n} stashes", "{n} stash" | "{n} coffres", "{n} coffre" |
| `count.tabs` | "{n} tabs", "{n} tab" | "{n} onglets", "{n} onglet" |
| `count.items` | "{n} items", "{n} item" | "{n} objets", "{n} objet" |

A view that shows several numbers calls `tCount` once per number. It joins the texts with " · " in its template. So each number takes its own form.

| View | Where | Keys, in order |
|---|---|---|
| `App.vue` | the header | `count.active`, `count.archived`, `count.items` |
| `ScanState.vue`, `ScanHistory.vue` | the content read by a scan (`contentRead` of `scans.ts`) | `count.characters`, `count.stashes`, `count.items` |
| `StashDetail.vue` | the header of the stash sheet | `count.tabs`, `count.items` |
| `StashOverview.vue` | the result of its filter | `stash.found` |
| `StashStacks.vue` | the total of its stacks | `stash.stackSummary` |
| `CharacterCard.vue` | the number of items of a character card | `count.items` |
| `BackupRestore.vue` | the row of a dated backup | `count.characters` |
| `FavouriteLists.vue` | the row of a favourite list | `count.items` (`itemCount` of `favourites.ts`), `favourites.notFoundCount` |
| `ItemFavouriteLists.vue`, `FavouriteListMenu.vue` | the line of a favourite list, in the card of an item and in the menu of the star | `count.items` (`itemCount`) |
| `FavouriteEntries.vue` | the summary of the open list | `count.items` (`itemCount`), `favourites.foundCount`, `favourites.notFoundCount` |
| `FavouriteEntries.vue`, `FavouritesPanel.vue` | what "Put in the buffer" does | `favourites.toBufferHelp` (`help` of `favouriteTicks.ts`) |

### Character status badges

They use the French terms of the game (`ui.json`, a string table of the game embedded in `d2r-game-data`):

| Key | English | French | Where |
|---|---|---|---|
| `hardcore` | "Hardcore" | "Extrême" | the text alternative of the hardcore banner |
| `ladder` | "Ladder" | "Tournoi" | |

### Untranslated texts

Only these remain untranslated:

- the language names of the settings (`LanguageDef.name`, each written in its own language);
- two placeholders that are sample values, not text: the backup folder `D:\D2R Backups` and the mule regular expression `^(Mule|Toto)`.

### Search examples

The clickable search examples (`searchExamples` of the language) follow the item language. The first one finds the unique Harlequin Crest: `harlequin` in English and `arlequin` in French (its French game name is "Cimier arlequin").

## Page of the overlay

`overlay.html` is the second page of the front end. The windows of the overlay above the game load it. The [study of the overlay](../design/overlay-study.md) describes these windows. `d2r-overlay.exe` is the program that opens them. The page also runs in an ordinary browser (see [development.md](../development/development.md#page-of-the-overlay-in-a-browser)).

- Its entry `overlay.ts` imports `OverlayApp`, then `style.css` and `textures.css`. Then it mounts `OverlayApp`.
- The page has neither the tabs nor the header of the application. It shares modules with the application, for example `i18n.ts`, `store.ts` and `config.ts`. It also shares the component `CardTools`.
- `OverlayApp` reads the status regularly, like the application ([`useStatusPolling`](#shared-composables)). The status gives the language of the user. While the backend does not answer, the page keeps the last known language.
- The settings follow the status ([Configuration kept by the front end](#configuration-kept-by-the-front-end)).
- The page has no background. The class `overlay` of its `<html>` removes the background of `style.css`. The game shows around the surfaces.

### Views of the overlay

One window shows one view. The hash of the address names the view. `viewOf(hash)` of `overlayViews.ts` reads it.

| Address | Component | Width × height |
|---|---|---|
| `overlay.html#/band` | `OverlayBand`: the [band](#band-of-the-overlay) | 148 × 26 px |
| `overlay.html#/panel` | `OverlayPanel`: the [tabs](#tabs-of-the-panel), with the search, the mules or the lists | 640 px × its content |
| `overlay.html#/settings` | `OverlaySettings`: the settings of the overlay | 640 px × its content |
| `overlay.html#/card/<key>/copy/<id>` | `OverlayCard`: the [card of one copy](#card-of-an-item-in-the-overlay) | 304 px × its content |
| `overlay.html#/card/<key>/copy/<id>/pinned` | `OverlayCard`: the same card, pinned | 304 px × its content |
| `overlay.html#/card/<key>/copy/<id>/with/<with>`, with or without `/pinned` | `OverlayCard`: the [two cards](#two-cards-in-the-overlay-overlaypair) of a copy and of the one it is compared with | 618 px × its content, or 304 px on a narrow screen |
| `overlay.html#/card/reference%3Aunique%3A<id>`, `overlay.html#/card/reference%3Aset%3A<id>` | `OverlayReferenceCard`: the [reference card](#reference-card-of-the-overlay) of an item without a copy to show | 304 px × its content |
| the same address, then `/pinned` | `OverlayReferenceCard`: the same card, pinned | 304 px × its content |
| `overlay.html#/copies/<list>` | `OverlayCopiesList`: the [list of the copies](#list-of-the-copies-of-a-row) of a row | 304 px × its content |
| any other address | `OverlayBand` | 148 × 26 px |

- `<key>` is the key of a row of the search results ([`ItemGroup.key`](api.md#item-search)). `<id>` is the [`id`](data-model.md#forms-of-id) of a copy of this row.
- `<list>` is the name of a list. It holds the key of a row, `?q=`, then the text of the search. Example: `unique:248?q=shako`. See [The text of the search in the list](#the-text-of-the-search-in-the-list).
- `encodeURIComponent` encodes these parts in the address, so they hold no `/`. An address with an empty or badly encoded part names no card and no list. The address of a card can only end with `/pinned` after these parts. Nothing can follow `<list>`.
- The type `CardId` of `overlayViews.ts` names a card by its content. Its `itemId` is the key. Its `copy` is the `id` of the copy. Only a reference card has no `copy`. `viewOf` refuses the address of any other card without a copy. The page then shows the band. Two copies of a row have two different cards. `d2r-overlay` has another type `CardId`. It is the number that the shell gives to a card.
- On a screen less than 960 logical pixels wide, the window of the card is narrower than 304 px. `max-width: 100%` in `OverlaySurface` then gives the card the width of its window. So its ✕ is never cut.
- An unknown address shows the band, never an empty view. An empty view would be an invisible window that takes the clicks of the game.
- The page follows a change of its address. The shell shows the copies of another row in this way. When only `/pinned` changes, the card stays. It does not read its item again.

`OverlaySurface` draws the frame of the panel, of the settings, of the card and of the list of the copies. The frame has a head, then the content. The head holds the title and the buttons. The slot `title` replaces the written title. The search puts its field there. Each press on the head gives the event `press`. Only the card listens to it. Only the head of a card has the class `grip`. The property `bare` hides every button of the surface and removes the class `grip`. The card gives it [while the panel is folded](#card-while-the-panel-is-folded). The property `fixed` only removes the class `grip`. The list of the copies gives it, because its window does not move.

### Band of the overlay

(`OverlayBand`, [`EF-OVL-02`](../functional/functional-specification.md#ef-ovl-02))

The band is one button, with three parts: a dot, an arrow and the place of a count. A click sends the message `toggle`. The count is not read yet. The band shows "–" in its place.

**The arrow.** It follows `panelOpen` of `overlayOrders.ts`:

| `panelOpen` | Arrow | Tip and `aria-label` of the button |
|---|---|---|
| `true` | up | `overlay.fold` |
| `false` | down | `overlay.open` |
| `null`: the shell has not answered yet | down | `overlay.open` |

**The dot.** It follows `gameRunning` of the status (`store.status`):

| Status | Class of the dot | Tip of the dot |
|---|---|---|
| the game runs | `on`: green | `overlay.gameRunning` |
| the game does not run | `off`: red | `overlay.gameStopped` |
| no status yet | none: muted | none |

- The band has no timer of its own. [`useStatusPolling`](#shared-composables) reads the status every 2 s while the game runs, every 10 s otherwise. The delay starts again after each answer. So the dot turns red about 2 s after the end of the game. It turns green about 10 s after its start, often sooner. It can take longer when the answer waits for a scan.
- When the backend does not answer, the dot keeps the last known state.
- `aria-describedby` gives the tip of the dot to a screen reader, after the name of the button.
- In the real overlay, the mouse goes through the window of the band ([windows of the overlay](../design/overlay-study.md#one-small-window-per-surface)). So the two tips only show in an ordinary browser.

### Tabs of the panel

(`OverlayPanel`, `OverlayTabs`, `overlayPanelView.ts`, [`EF-OVL-09`](../functional/functional-specification.md#ef-ovl-09))

`OverlayPanel` draws the field, the tab bar, the view of the open tab, then the foot. Its constant `TABS` lists the tabs. Each entry has three fields:

| Field | Role |
|---|---|
| `id` | the name of the tab, of the type `OverlayTab` |
| `label` | the key of its text |
| `component` | its view. The search has none |

- To add a tab, add its name to `OverlayTab` and its entry to `TABS`.
- `OverlayPanel` gives the class `tab-view` to the root of each view. This class limits the height of the view to 390 px. So the panel fits in the 544 px of its window. The rows of a view scroll inside it.
- A press of the mouse in a view leaves the keyboard in the field.
- `overlayPanelView` is in a module. So its state is still there when the panel shows again. It holds:
  - the open tab;
  - the part shown in the view Mules;
  - the size looked for on the mules;
  - the part shown in the view Lists;
  - the name of the chosen favourite list.
- The tabs have no address. The shell only knows `#/panel`.
- `OverlaySearch` stays mounted behind another view (`v-show`). It keeps its choice and follows the saves. The other views are mounted only while their tab is open.
- An `input` event of the field opens the tab of the search only when the text is a command (`isCommand`). Any other text, and the ✕, leave the open tab.
- `fieldText` gives the placeholder and the `aria-label` of the field. In the search, they are `items.search` and `items.searchLabel`. In another tab, both are the key `overlay.filterBy.<part>` of the part shown.
- While another tab is open, the field has no `aria-activedescendant` and its `aria-expanded` is `false`.
- `OverlayTabs` is a `tablist`. Only the open tab has the `tabindex` 0.
- ←, →, Home and End act on the bar only when a tab has the focus. They open another tab and give it the focus. The bar ignores ↑ and ↓.
- `usePostedHeight` watches the whole surface. So the page posts the new height at each change of tab.
- `openSearch` of `OverlaySettings` opens the tab of the search before it sends the message `openSearch`.

### Filter of the lists of the overlay

(`foundItems.ts`, `listFilter` of `overlaySearch.ts`, [`EF-OVL-09`](../functional/functional-specification.md#ef-ovl-09))

`listFilter()` gives the text that filters the views Mules and Lists. It is the text of the field, without its outer spaces. It is empty for a command.

| Part | How it filters |
|---|---|
| `OverlayRooms` | `nameFilter(listFilter())` on the name of the mule. It asks the backend for nothing |
| `OverlaySpare`, `OverlayBetter` | `shownSpare` and `shownBetter` of `spareCopies.ts`. `OverlaySpareList` calls `followFoundItems(listFilter)` for both |
| `OverlayFavourites` | an item with a copy that `isFound` accepts. An item without a copy goes through `nameFilter`, on its name and its base |
| `OverlayBuffer` | `isFound(itemId)` |

- [Items found for a text](frontend-item-move.md#items-found-for-a-text) describes `foundItems`, which the Transfer tab uses too.
- `OverlayFavourites` gives `foundItems.text` to `nameFilter`, not the text of the field. So all its rows change together.
- The list has the text for `key`. So the rows of a new text are a new element, which starts from its top.
- `emptyText(list, none)` gives the message of a list without a row.
- `OverlayRooms` looks at every mule to say that none has room. So the filter cannot make this sentence false.
- `OverlaySearch` still follows the text behind another tab. Its results are ready when the user comes back.

### Search of the overlay

(`OverlaySearch`, `OverlayPanel`, `OverlayResult`, `OverlayAnswer`, `OverlayEntry`, `OverlayCopies`, `OverlayCopyCount`, `overlaySearch.ts`, `overlayRecent.ts`, `overlayCommands.ts`, [`EF-OVL-03`](../functional/functional-specification.md#ef-ovl-03), [`EF-OVL-06`](../functional/functional-specification.md#ef-ovl-06), [`EF-OVL-07`](../functional/functional-specification.md#ef-ovl-07), [`EF-OVL-08`](../functional/functional-specification.md#ef-ovl-08))

The text of the field decides which list the panel shows. `mode` of `OverlaySearch` names this list:

| Text, without its outer spaces | `mode` | List shown |
|---|---|---|
| empty | `recent` | the [recent searches](#recent-searches-of-the-overlay) |
| starts with "/" (`isCommand`) | `commands` | the [commands](#commands-of-the-overlay) |
| any other text | `results` | the results of the search |

`overlaySearch` holds the text, the filter, the chosen line, the results, the entries of the catalogue and the reasons of the failures. This state is in a module, not in the component. So it is still there when the panel closes, then opens again.

**The requests.** `searchOverlay()` sends a request with `api.items`, like the Items tab. It asks for the first page of 100 rows. It also sends one with `api.catalogue`, for the [entries of the catalogue](#entries-of-the-catalogue-in-the-search). It sends this second one only when the filter keeps a kind of entry and the text names something. So "Magic and rare", "Bases" and a text made only of exclusions send one request.

- A blank text and a command send no request.
- `QUICK_FILTERS` gives the parameters that each filter adds:

  | Filter | `quality` | `category` | `sort` |
  |---|---|---|---|
  | "All" | – | – | – |
  | "Unique" | `unique` | – | – |
  | "Set" | `set` | – | – |
  | "Runeword" | `runeword` | – | – |
  | "Magic and rare" | `rare,magic` | – | `quality` |
  | "Bases" | `superior,normal,inferior` | `weap,tors,helm,shld,glov,boot,belt` | `quality` |

- The categories of "Bases" are the weapons and the pieces of armour. Without them, the quality `normal` would also give the runes and the gems.
- The backend sorts the rows ([Order of the rows](api.md#order-of-the-rows)). Without `sort`, it sorts them by name.
- `searchOverlay()` drops a late answer. `requestId` numbers the requests.

| When `OverlaySearch` searches | Why |
|---|---|
| 220 ms after the last key | the text changed |
| at once, when the text becomes blank or a command | nothing is asked. The rows and the message of a failed search leave without delay |
| at once, when the filter alone changes | the user clicked on a filter |
| when `store.revision` changes | the saves changed |
| when one of the two last requests failed and the backend answers its status (`store.status`) | the backend may answer the search now |
| when the panel shows | the saves may have changed while it was closed |

[`useStatusPolling`](#shared-composables) changes `store.revision` and `store.status`.

| Case | What the panel shows |
|---|---|
| the answer has not come yet | the rows already on screen |
| `api.items` failed (`error`) | its message, in place of the results. The [entries of the catalogue](#entries-of-the-catalogue-in-the-search) stay under it, on 5 lines at most |
| `api.catalogue` failed (`catalogueError`) | its message, above the results. No row has an answer and no entry has a line |
| both failed | the message of `api.items` only |
| only the status gets no answer (`store.offline`) | the text `offline`, above the rows |

The computed `failure` chooses the message, in the order `error`, `catalogueError`, `offline`. So the search shows one red message at a time. The lines of the [commands](#commands-of-the-overlay) are apart, in `.report`. They can be red at the same time. The message of a failed request stays until a search succeeds, or until the text becomes blank or a command.

**The keyboard.** The field keeps the keyboard, except while the user moves in the tab bar with the keyboard.

- The field takes the focus when the panel shows and at each `focus` event of the window. The page stays loaded while its window is hidden.
- A click anywhere in the panel gives the focus back to the field. A press on a row leaves the focus in the field.
- `OverlayPanel` draws the field. It gives each key to `onKey` of `OverlaySearch`, only while the tab of the search is open.
- The field is a `combobox` and the list a `listbox`. `aria-activedescendant` names the chosen line.
- The three lists share one `listbox`. `shown` holds the name of the list, its lines and the key of the chosen line. Each line has an `id`. A line that can be chosen also has a function `run`.
- `useListKeys` moves the choice among the lines that have a `run`.
- `chosenLine` holds the key of the chosen recent search or of the chosen command. A change of the text empties it.
- On a search, `shown` takes its lines from `cardLines`. They are the rows and the lines that open a [reference card](#entries-of-the-catalogue-in-the-search). The arrows go through them from top to bottom: the lines above the rows, the rows, then the lines below them.
- `overlaySearch.selected` holds the key of the chosen line. It is the key of a row, or the `itemId` of a reference card.
  - The panel empties it when `cardLines` changes and no longer holds this key.
  - So a blank text or a command empties it too.
  - A failed search keeps it. When only `api.catalogue` failed, the panel keeps the `itemId` of a reference card.
- Enter calls the `run` of the chosen line. On a search, `run` opens what a click on this line opens. The table below gives the case of a row. Without a chosen line, Enter sends nothing.
- While the [list of the copies](#list-of-the-copies-of-a-row) is open, ↑, ↓ and Enter act in this list. The panel sends them to the shell. `COPY_KEYS` gives the message of each key. The chosen line of the panel stays the same.
- On a search, Enter adds the text to the [recent searches](#recent-searches-of-the-overlay), even without a chosen line. It does not do so while the list of the copies is open.
- Escape closes the [list of the copies](#list-of-the-copies-of-a-row) when it is open. Otherwise, it folds the overlay. A repeated Escape does nothing.
- The field has the type `text`, not `search`. In a field of type `search`, the browser would also empty the field on Escape.

**The choice of a row.** Enter on the chosen row calls `openRow`. A click on a row calls `clickRow`. This function calls `openRow` too, with [one exception](#second-click-on-a-row). `openRow` adds the text to the recent searches. The row becomes the chosen one. The message then depends on the copies in the results (`group.items`):

| Copies in the results | What `openRow` sends |
|---|---|
| one | `closeCopies` when a list is open, then `openCard` with the key of the row and the `id` of this copy |
| several, and their list is closed | `openCopies` with the name of their list, then `openCard` for the first copy. The shell opens this list, in place of the one of another row |
| several, and their list is open | `openCopies` with the same name, then `closeCards`. The shell closes this list |

- The first copy of `group.items` is also the first line of the list. Both requests have the same order. They also have the same text, except just after a keystroke. The rows are then still those of the former text. The list already reads the copies of the new text.
  - `overlaySearch.answered` holds the text of the last search answered. The panel watches it.
  - The panel reacts only when this text changes. So it reacts only for a list opened just after a keystroke, before the answer.
  - When the new results do not hold the row, the panel sends `closeCopies`. A failed search gives no results. So the panel also sends `closeCopies` when the search of the new text fails.
  - After a change of the saves, the text is the same. A row that leaves the results does not close its list. The list reads its copies apart, with its key and its text. So it still shows them when the row is only beyond the first 100 results. When the search finds no copy any more, the list shows `items.none`.
  - When the new results still hold the row, the panel sends nothing. The list itself [opens the card](#list-of-the-copies-of-a-row) of its first copy. The user may already have chosen another card in the list. This card always stays.
- The shell puts a new card in place of the last card that is not pinned. It closes the other cards that are not pinned. So the card of the former row leaves. The panel sends no message for that.
- `openRow` builds the name of the list with `copiesId(key, q)` of `overlayViews.ts`. This name holds the key of the row and the text of the search, without its outer spaces.
- It writes this name in `openCopiesList` of `overlayOrders.ts` before it sends the message.
- A line that opens a reference card calls `openReference`. It sends `closeCopies` when a list is open, then `openCard` with the `itemId` of the [reference card](#reference-card-of-the-overlay).

<a id="second-click-on-a-row"></a>**Second click on a row with one copy, or on the line of a reference card.** `openedCard` of `overlayOrders.ts` holds the card that this row or this line has opened. It is the key of the row and the `id` of the copy, or the `itemId` of the reference card.

- When `openedCard` names the row and its copy, `clickRow` sends `closeCards`. A pinned card therefore stays. `clickRow` then empties `openedCard`, so the next click opens the card again.
- `clickReference` does the same for the line of a reference card. Without a card to close, it calls `openReference`.
- A row with several copies empties `openedCard`. The order `cardClosed` for its key empties it too. Another row or another line puts its own card in it.
- Enter calls `openRow` or `openReference` directly. So Enter never closes a card, even held down.

**The row.** `OverlayResult` writes the owners as plain text. It does not use `OwnerLink`, because `OwnerLink` opens a sheet of the application. `itemGroups.ts` gives the base and the owners in short. The Items tab uses this module too. The column of the number of copies is `minmax(90px, max-content)`. Its text never wraps. The French "×12 exemplaires" is 90 px wide. So the owners start at the same place in every plain row, as long as the number has one or two digits.

**The number of copies.** `OverlayCopyCount` writes it at the end of a line. With the property `listOf`, the key of a row, it draws a `button.link`. Without it, it draws plain text.

| Line | What it shows |
|---|---|
| a row with two copies or more in the results | the button |
| a row with one copy, with the answer of its entry | plain text |
| a row with one copy, without an entry | no number: the row does not draw `OverlayCopyCount` |
| the line of an entry (`OverlayAnswer`) | plain text |

The copies in the results (`group.items`) decide for the button. The number of an entry (`copyCount`) does not.

- The button has no action of its own. Its click reaches the row. The row then opens or closes the list.
- `aria-expanded` is `true` while `openCopiesList` holds the name of the list of this row.
- The line of an entry with several rows keeps plain text. Its number covers all these rows, and a list shows the copies of one row only.

#### Entries of the catalogue in the search

`api.catalogue(q)` ([`GET /api/catalogue`](api.md#search-of-the-catalogue)) gives the uniques, the set items, the runes and the runewords that the text names ([`CatalogueMatch`](data-model.md#collection)). The panel says whether the player owns them.

```mermaid
flowchart TD
    A[a text to search] --> B[api.items]
    A --> C{"does the filter keep a kind of entry, and the text name something?"}
    C -->|yes| D[api.catalogue]
    C -->|no| E[no entry]
    B --> S{"are there more rows than the page of 100?"}
    S -->|no| F[both answers show together]
    S -->|yes| T["rowsNamed reads the rows of the first 5 owned entries that have none"]
    T --> V{"does an entry with a copy outside a socket still have no row?"}
    V -->|yes| X["this entry leaves: it has no line"]
    D --> S
    V -->|no| F
    X --> F
    E --> F
    F --> H["one row OverlayResult per result"]
    F --> I{"how many rows does the entry have?"}
    I -->|one| J["its row also shows OverlayCopies"]
    I -->|none or several| K["the entries owned come first. The first 5 entries get a line OverlayAnswer"]
    K --> L{"which rows and copies?"}
    L -->|several rows| M["line just above the first row"]
    L -->|"no row, a copy"| N["line above all the rows"]
    N --> P
    L -->|"no row, no copy"| O["line below all the rows, then the number left"]
    O --> P{"which kind of entry?"}
    P -->|"unique or set item"| Q["the line opens the reference card"]
    P -->|"rune or runeword"| R["the line opens nothing"]
```

- `CATALOGUE_KINDS` gives the kinds that each quick filter keeps. "Magic and rare" and "Bases" keep none, so the route is not asked.
- `namesSomething` refuses a text made only of exclusions, so the route is not asked. Such a text names nearly the whole catalogue. A group of alternatives with an exclusion, such as `jah|-zod`, counts as an exclusion too.
- Both answers show together. So the results do not move under the mouse.
- An answer holds 100 rows at most. A text of one letter finds more. The rows of an entry that the text names can then be after the page.
  - `searchOverlay` looks for the owned entries without a row in the page. An entry whose copies are all in a socket does not count.
  - `rowsNamed` asks `api.items` for the first 5 of them. The text is the name of the entry in quotes, then the text typed. It keeps the rows whose `catalogueKey` is the key of the entry.
  - These rows go before the rows of the page. They are rows like the others.
  - An entry whose rows are still missing leaves `overlaySearch.catalogue`. It has no line, because the panel cannot tell whether the search finds a copy of it.
  - A failure of these requests shows no message. The entry then has no line.
- When one request fails, the answer of the other one shows. `catalogueError` holds the message of `api.catalogue`. `failure` keeps one message only. The message of the results comes first.

| Part | What it shows |
|---|---|
| `OverlayEntry` | the picture (`CollectionPicture`), the name in its colour (`entryTone`), the base when it differs from the name |
| `OverlayCopies` | the number of copies (`copyCount`), how many of them are in a socket (`socketedCount`) and the `state` |
| `OverlayAnswer` | an `OverlayEntry`, then `OverlayCopies` |
| `OverlayResult`, with its property `entry` | the row of the result. `OverlayCopies` takes the place of its number of copies. The quantity after the name is absent |

On a row, `OverlayCopies` also receives `found`, the number of copies in the results. This number matters only when the row has a list (`listOf`):

| Copies found | Text |
|---|---|
| every copy that is not in a socket (`copyCount` − `socketedCount`) | `copyCount`, then `socketedCount` |
| fewer | `found` alone, like the list |

The search never finds a copy set in a socket. So `OverlayCopies` removes `socketedCount` before it compares. Otherwise, a socketed copy would count as a copy that the search leaves out.

- `rowsOf` finds the rows of an entry in the results. A row (`ItemGroup`) carries the key of its entry in [`catalogueKey`](api.md#item-search). `rowsOf` compares it with the `key` of the entry. It never compares the names shown.

  | Entry | Its `key` | Its rows |
  |---|---|---|
  | a unique | `unique:<id>` | one |
  | a set item | `set:<id>` | one |
  | a runeword | `runeword:<English name>`, in lower case and without accents (`runeword:spirit`) | one per family of bases |
  | a rune | `rune:<code>` | one per item or stack |

- The item language does not change `catalogueKey`. So a runeword finds its rows in every language.
- A row without an entry has a null `catalogueKey`. It is a plain row, like a magic item.
- `rowsOf` sees the first page of the results, which holds 100 rows. It also sees the rows that `rowsNamed` adds. Beyond 100 rows, an entry can seem to have fewer rows. An owned entry without any row then has no line. An owned entry whose copies are all in a socket keeps its line. `copyCount` stays right, because the backend counts it.
- `merged` holds the entries that have exactly one row. The key of the row gives its entry. The panel gives this entry to the `OverlayResult` of the row.
- `unmerged` holds the other entries. They have no row, or several rows. Each one needs a line `OverlayAnswer`. The entries with a copy (`copyCount`) come first.
- `MAX_ANSWERS` is the largest number of these lines: 5. The entries of `merged` do not count. `answers` holds the entries that get a line. `moreAnswers` is the number of entries left. Three values place the lines:

  | Value | Entries | Place |
  |---|---|---|
  | `answersAbove` | no row, at least one copy | above the rows |
  | `totals` | several rows | just above the first row of the entry |
  | `answersBelow` | no copy | below the rows, before `moreAnswers` |

- On a click or on Enter, a merged row does the same as any other row.
- A click on a line of `totals` calls `clickRow` for the first row of the entry. A click on this row does the same. The line has the class `opens`.
- `answerLine` gives the attributes of a line of `answersAbove` or of `answersBelow`:

  | Entry (`kind`) | Role | A click, or Enter on the chosen line |
  |---|---|---|
  | `unique`, `setItem` | `option` | opens the card `referenceId(key)`. A click calls `clickReference`, and Enter calls `openReference` |
  | `rune`, `runeword` | `presentation` | does nothing |

  The `itemId` of this message is `reference:unique:<id>` or `reference:set:<id>`.

- `referencesOf` keeps the lines that open a card. `lineOfRow` gives the place of a row among the options. It counts the options above the rows.
- The `state` of the entry does not count. An entry already found has a reference card too. So does an entry without a Collection.
- An entry without a row has its line only. The results hold the items of the saves that the text finds.
- The `listbox` holds the lines above the rows, the rows, then the lines below them. The lines above and the lines below are each in a `group`.
- A line of `totals` is between the rows. It has the role `presentation`.
- Each option has an identifier `overlay-line-<i>`. `<i>` is its place in `cardLines`. The arrows go through the options only.
- The scroller `.results` holds the `listbox`. It goes back to its top when the text changes.

### Recent searches of the overlay

(`overlayRecent.ts`, [`EF-OVL-06`](../functional/functional-specification.md#ef-ovl-06))

| Name | Role |
|---|---|
| `recentSearches` | the texts of the last searches, the newest first |
| `rememberSearch(text)` | puts a text at the top, without its outer spaces. It removes the same text in another case, then keeps the first 8 |

- `OverlaySearch` calls `rememberSearch` when the user:
  - presses Enter on a search;
  - clicks a row, or a line that opens a card or the list of the copies;
  - chooses a recent search.
- While the list of the copies is open, Enter acts in this list. It adds no text to the recent searches.

- When the user chooses a recent search, the panel writes its text in the field and sets the filter `all`. One watcher follows both. So the page sends one request only.
- The page keeps the list in its `localStorage`, under the key `d2r.overlay.recentSearches`. The value is a JSON list of texts. No route and no file of the application hold it. [Files of WebView2](storage.md#files-of-webview2) says where this storage is.
- A value that is not a list of texts gives an empty list.
- When the browser refuses the storage, the list lasts as long as the page.

### Commands of the overlay

(`overlayCommands.ts`, [`EF-OVL-07`](../functional/functional-specification.md#ef-ovl-07))

`COMMANDS` holds the 17 commands. The available ones come first. `/fold` leads them, because Enter runs the first available command. A command has four fields:

| Field | Role |
|---|---|
| `name` | what the user types, with its "/" |
| `label` | the key of its text |
| `run` | what it does. It receives the text typed after the name. It returns the reason when it refuses this text. The field is missing while the command is not available |
| `inFull` | `true` for `/quit` only. The start of its name is not enough for Enter to run it |

- To make a command available, add its `run`. It then goes up with the available ones by itself.
- `matchingCommands(text)` gives the commands whose name starts with the first word of the text.
- `defaultCommand(text)` gives the command that Enter runs when the user has chosen no other one:

  | Text | Command given |
  |---|---|
  | an available command, typed in full | this command |
  | a command that is not available, typed in full | none |
  | any other text | the first available command of `matchingCommands(text)` that has no `inFull` |
  | any other text, when there is no such command, for example `/q` | none |

- `runCommand` of `OverlaySearch` gives `run` the text typed after the name (`typedAfterName`). It does nothing for a command without `run`.

  | Answer of `run` | What `runCommand` does |
  |---|---|
  | none | it empties the field |
  | a reason | it keeps the text of the field. The reason shows under the list (`refused`) |

- When the field becomes empty, `chosenLine` and `overlaySearch.selected` become empty too. So no row stays chosen.
- A command without `run` has `aria-disabled`.
- `/quit` runs in three cases:
  - the user types it in full, then presses Enter;
  - the user chooses its row with the arrows, then presses Enter;
  - the user clicks its row.
- When there is no command to run, the text shown depends on `matchingCommands(text)`:

  | `matchingCommands(text)` | Text shown | When it shows |
  |---|---|---|
  | at least one command that is not available | `overlay.commandNotYet`, under the list (`refused`) | when the user presses Enter |
  | `/quit` alone, for example for `/q` | none | – |
  | no command | `overlay.commandUnknown`, in place of the list (`message`) | as soon as the text is typed |

  - For `/q`, the row of `/quit` stays in the list, not chosen.
  - `overlay.commandNotYet` leaves when the text changes.
  - While `overlay.commandUnknown` shows, Enter does nothing.

- The list has the `key` of the `mode`. So the list of the commands starts from its top, even when the results were scrolled.

| Command | What its `run` does |
|---|---|
| `/fold` | sends the message `fold` |
| `/backup` | calls `api.runBackup()`, the route of the Backups tab. The backend logs the backup as a manual one |
| `/room` | reads the size (`room`), then calls `showRoom(size)`. The [free room of the mules](#free-room-of-the-mules) opens. See below for the size |
| `/spare` | calls `showSpare()`. The [spare copies](#spare-copies-of-the-overlay) open |
| `/scan` | calls `api.rescan()`, the route of "Scan now", then `changed()` of `store.ts` |
| `/settings` | sends the message `openSettings` |
| `/close` | sends the message `closeCards` |
| `/quit` | sends the message `quit` |
| `/buffer`, `/fav` | call `showLists(part)`. This part of the [view Lists](#lists-of-the-overlay) opens |

**The size of `/room`.** `room` compares the size typed with those of `ITEM_SIZES`, as `sizeText` writes them. It refuses an unknown size with the text `overlay.unknownSize`. Without a size, the tab opens with the last size chosen.

**After a scan.** `changed()` reads the status and raises `store.revision`. The field is empty by then, so the panel sends no search. If the user has typed a search during the scan, the panel sends it again.

**Result of `/backup` and of `/scan`.** `overlayBackup` and `overlayScan` hold these results. They are in a module, so the results outlive the panel. Both have the same fields:

| Field | Content |
|---|---|
| `running` | the request runs. The same command does nothing meanwhile |
| `answer` | the answer of the API. A backup that failed is an answer too |
| `refusal` | the message of a refused request |

`reports` of `OverlaySearch` turns the results into lines above the list:

| Case | `/backup` | `/scan` |
|---|---|---|
| `running` | `backup.running` | `overlay.scanning` |
| `refusal` | this text, in `.error-text` | this text, in `.error-text` |
| `answer` | `overlay.backedUp` with the time and the number of files, or `overlay.backedUpNothing` | `overlay.scanned`, with the time of the scan |
| the run has an `error` | this text alone, in `.error-text` | – |
| the `gitStatus` of the run is `ERROR` | its `gitMessage` in `.error-text`, under the result of the copy | – |

`forgetAnswers()` removes the answers and the refusals. The panel calls it as soon as the field holds a new text. A new `/backup` or `/scan` calls it too.

### Free room of the mules

(`OverlayMules`, `OverlayParts`, `OverlayRooms`, `OverlayRoomRow`, `OverlayRoomGrid`, `muleRooms.ts`, `freeSpace.ts`, [`EF-OVL-10`](../functional/functional-specification.md#ef-ovl-10), [`RG-MULE-01`](../functional/functional-specification.md#rg-mule-01))

`OverlayMules` is the view of the tab. It shows one part at a time, the one of `overlayPanelView.mulesPart`:

| Part | Component |
|---|---|
| `room` | `OverlayRooms`: the choice of a size, then one `OverlayRoomRow` per mule |
| `spare` | `OverlaySpare`: the [spare copies](#spare-copies-of-the-overlay) |
| `better` | `OverlayBetter`: the copies [better than a worn one](#spare-copies-of-the-overlay) |

`OverlayParts` draws the buttons of the parts, then the part chosen. The view Lists uses it too. To add a part to a view, add its entry to the prop `parts` of `OverlayParts`. An entry has an `id`, a `label` and a `component`.

- `freeSpace` computes the room of a mule from its sheet, hidden cells included. No component computes it again.
- `OverlayRoomGrid` draws a grid: its taken cells (`taken`) and the `spots` of the size.
- A change of size only sorts the rows. It asks the backend for nothing.
- `overlayPanelView.size` holds the size, as `sizeText` writes it (`2×3`).

**The readings.** `muleRooms` of `muleRooms.ts` holds what is read. It is in a module, so it outlives the view. `followMuleRooms()` reads while the view is mounted:

```mermaid
flowchart TD
  start["the view shows, the saves change, a status comes, or an answer comes"] --> mounted{"is the view mounted?"}
  mounted -- no --> stop["ask for nothing"]
  mounted -- yes --> list{"are the characters those of this revision?"}
  list -- no --> characters["ask for api.characters()"]
  list -- yes --> missing{"is there a mule not read at this revision?"}
  missing -- no --> stop
  missing -- yes --> sheets["ask for api.character(), four sheets at a time at most"]
  characters --> same{"is the revision still the same?"}
  sheets --> same
  same -- yes --> keep["keep the answer"] --> start
  same -- no --> drop["drop the answer"] --> start
```

- `muleRooms.ts` keeps the room of a mule with its revision (`store.revision`). It reads the room again only when the revision changes. The former room stays shown until the new answer.
- When the reading of a sheet fails, the row of the mule shows the reason. The reading of the other sheets goes on. Each new `store.status` asks again for what has failed.
- `CharacterInfo.error` tells that a save cannot be read. `muleRooms.ts` does not ask for the sheet of this save. This sheet has no item, so the mule would look empty.
- `muleRooms.error` tells why the list of the characters cannot be read. `OverlayRooms` shows it in red, above the rows.
- The panel does not know that the overlay is folded. An open view stays mounted then, and still follows the saves.

`CharactersView` has its own reading (`loadSpaces`). The two readings only share `freeSpace`:

| | `loadSpaces` | `muleRooms.ts` |
|---|---|---|
| What it reads | the sheets of one folder, at once | four sheets at a time at most |
| What shows | all the counts together | each mule as it comes |
| A failure | in a toast | in the row of the mule |

### Spare copies of the overlay

(`OverlaySpare`, `OverlayBetter`, `OverlaySpareList`, `SpareValues`, `SpareOutcome`, `spareCopies.ts`, [`EF-OVL-11`](../functional/functional-specification.md#ef-ovl-11), [`RG-OBJ-08`](../functional/functional-specification.md#rg-obj-08))

Two parts of the view Mules show the lists of `spareCopies`. They share their readings and their comparison with the Transfer tab. [Spare copies](frontend-item-move.md#spare-copies) describes these shared parts.

| Component | What it shows |
|---|---|
| `OverlaySpareList` | the frame of both parts: the sentence (prop `help`), the messages in red, then its slot |
| `OverlaySpare` | `shownSpare`: `SpareOutcome`, the title (`spareTitle()`) with the button (`toBufferText()`), the rows |
| `OverlayBetter` | `shownBetter`: the rows |

- The slot of `OverlaySpareList` receives `lists` once they are read. Before that, the frame shows `loading`. When the first reading fails, it shows only the reason, in red. In a mode without any save, it shows `noSaveInMode`.
- `OverlaySpareList` calls `followSpareCopies()`. The answer is in a module. So a change of part asks the backend for the lists only in three cases: the saves have changed, the setting [`muleRegex`](configuration.md#muleregex) has changed, or the last reading failed.
- The rows are [`OverlayListRow`](#lists-of-the-overlay), without a ✕. In `OverlaySpare`, the slot `end` holds the cells and `BufferToggle`. A copy worn by a mule takes no cell. Its `.cells` stays, without text, so the rows stay aligned.
- Only `OverlaySpare` reads the buffer, with `useOverlayList(readBuffer, …)`. It reads it when it shows, and when a card or the application may have changed it. So the buffer buttons of the rows stay up to date.
- [`GrowingRows`](frontend-item-move.md#rows-drawn-little-by-little-growingrows) draws the rows of both lists little by little.
- A click on a row opens the [two cards](#two-cards-in-the-overlay-overlaypair) of its copies. The prop `comparedWith` of `OverlayListRow` names the other copy.
- The prop `toggle` of `BufferToggle` goes through `act`. The page has no toast. So `OverlaySpare` gives the refusals to the frame (prop `errors`).

### Lists of the overlay

(`OverlayLists`, `OverlayFavourites`, `OverlayBuffer`, `OverlayListRow`, `OverlayNotice`, `overlayList.ts`, `overlayCards.ts`, [`EF-OVL-09`](../functional/functional-specification.md#ef-ovl-09))

`OverlayLists` shows one part at a time, the one of `overlayPanelView.part`:

| Part | Component | State and actions |
|---|---|---|
| `favourites` | `OverlayFavourites` | `favourites`, `readFavourites`, `removeFromList` of `favourites.ts` |
| `buffer` | `OverlayBuffer` | `moveBuffer`, `readBuffer`, `takeOutOfBuffer`, `closeNotice` of `moveBuffer.ts` |

**The readings.** `useOverlayList(read, failures)` of `overlayList.ts` reads the list of the part shown:

- when the part shows;
- when `store.revision` or `store.status` changes;
- at each `focus` event of the window.

A card of the overlay is another page. When it changes the buffer or a list, `store.revision` does not change. That is why the part also follows `store.status`. The status comes every 2 s while the game runs, every 10 s otherwise.

| Result of `useOverlayList` | Role |
|---|---|
| `answered` | the first reading has ended. The messages of an empty list wait for it |
| `errors` | the messages in red, each once: the refusal of the last action, the failures of the readings, the text `offline` |
| `act(action)` | runs an action and keeps its refusal. After a refusal, it reads the list again |

A reading can start before a removal and end after it. `readFavourites` and `readBuffer` drop the answer of a reading older than the list shown ([Order of the answers](frontend-item-move.md#order-of-the-answers)). So a removed item does not come back for a moment.

**A row.** `OverlayListRow` shows an item and its copies.

- An item in the saves is described by its first copy. An item without a copy is described by the snapshot of the favourite.
- A click on a copy sends `openCard`. A second click sends `closeCards`. The functions of `overlayCards.ts` send these messages. The search uses them too.
- The button of the first copy covers the whole row (`::after`). The ✕ and the other copies are above it.
- The card needs the key of the row of the search. The routes of the favourites and of the buffer do not give this key. `groupKey` of `itemGroups.ts` computes it with the rule of `group_key` of the backend ([Copies of a runeword](rules-implementation.md#copies-of-a-runeword)).
- `aria-current` marks the copy whose card is open (`openedCard`).
- `removeLabel` is the tooltip of the ✕. Without this prop, the row has no ✕.
- The slot `lost` takes the place of the copies when the item has none. `OverlayFavourites` writes there where the item was last seen.
- The slot `end` is before the ✕. The default slot is under the row. The [spare copies](#spare-copies-of-the-overlay) use both.

**The rows of both lists.** [`GrowingRows`](frontend-item-move.md#rows-drawn-little-by-little-growingrows) draws them little by little. The computed `found` holds all the items that the text finds. The message of an empty list reads `found`, not the rows drawn. The rows start again from the top when the text or the favourite list changes.

**Favourites.** `overlayPanelView.list` holds the name of the chosen list. When no list has this name, the first one shows. The ✕ of an item without a copy opens a question under the row. The page of the overlay has no `DialogHost`, so it cannot use `confirmDialog`.

**Buffer.**

- `bufferPlace` gives the name of the owner, from `api.characters()` and `api.stashes()`. The part reads both once per `store.revision`, and again after a failure. Until then, the identifier of the owner stands for its name.
- `moveBuffer.notices` gives the items that have left the buffer. The backend tells them once, to the first page that reads the buffer.
- `moveBuffer.unverified` gives the items whose save cannot be read.

### List of the copies of a row

(`OverlayCopiesList`, [`EF-OVL-04`](../functional/functional-specification.md#ef-ovl-04))

The list is a window beside the panel. It works like a menu. A [row with several copies](#search-of-the-overlay) opens it.

| Part | Content |
|---|---|
| head | the name of the item, in the colour of its quality, then the ✕ of [`CardTools`](#buttons-of-a-card-cardtools) |
| title | the number of copies (`unique.copies`) |
| lines | one button per copy, in the order of the API. `OverlayPlace` gives the owner and the place, as on the card |

- Without a copy to show, the head shows the text `overlay.copiesList` in place of the name.
- A click on a line sends `openCard` with the key of the row and the `id` of the copy. It does not send the text of the search. So the card is the same as without a search. The list stays open.
- The ✕ sends `closeCopies`. The page changes nothing by itself.
- `useItemCopies(itemId, { q })` of `overlayItemCopies.ts` reads the copies. The card uses it too, with `copyId` and without `q`. So the list reads the copies in the [same cases](#when-the-card-reads-its-item) as the card. Only `copyId` gives a value to `described`, the copy to describe.
- The list shows the same [texts in place of the copies](#texts-in-place-of-an-item) as the card, with one exception. Without any copy, the list shows `items.none`, and the card shows `overlay.itemGone`. The saves can still hold copies that the search does not find.
- The page sends `contentHeight`, like the card. In a window too low, the lines scroll under the head.
- The list does not ask for the state of the panel (`askPanel`). It never stays open while the panel is folded.

**The card of the first copy.** At its first answer that holds a copy, the list sends `openCard` for its first copy. This is a later answer when the first reading fails or finds no copy.

- The panel has already sent the same message. So the card opens without waiting for the list. When the list sends its message, the card is already open. The shell only puts it above the others.
- Just after a keystroke, the first copy of the panel can still be the one of the former text. The card of the list then takes its place.
- Before this answer, the list has no line. So the user cannot have chosen another copy, and this message never replaces a chosen card.
- After this answer, no other reading of the same list opens a card.

**The highlighted copy.** One line is highlighted as soon as the list shows a copy. It has `aria-current`. `chosen` holds the `id` of this copy. The first answer that holds a copy writes the `id` of the first copy in it. An arrow or a click then writes the `id` of another copy.

| Event | Highlighted copy |
|---|---|
| the list opens, or takes another row | the first one |
| ↑ or ↓ | the previous or the next one. At the first and at the last one, it does not move |
| a click on a copy | this copy. The arrows then go on from it |
| the pointer goes over a copy | the same as before. The copy under the pointer only has a light veil |
| the saves change | the same copy, even at another place. When it is gone, the first one |
| this copy comes back in a later reading, before any arrow or click | this copy again. `chosen` keeps its `id` while it is gone |

- The panel keeps the keyboard while the list is open. It sends the keys to the shell. The shell gives them to the list as [orders](#bridge-to-the-window).
- `receiveOrder` writes each of these orders in `copyKey` of `overlayOrders.ts`. The list watches it with `flush: 'sync'`. So two keys typed very fast both count.
- `useListSteps` of `listKeys.ts` moves the highlight and scrolls to its line. `useListKeys` of the panel uses it too. So both lists stop at their ends in the same way.
- Enter does what a click on the highlighted copy does.
- While the list is open, the panel ignores a repeated Enter (`event.repeat`). Otherwise, an Enter held down on a row would open the list, then choose its first copy again and again. Without an open list, a repeated Enter still runs the chosen line.
- A key does nothing while no copy shows. This happens during the first reading, after a failure, or when no copy is left.
- A press on a line leaves the focus in the field of the panel. This matters in an ordinary browser, where one page holds both.

<a id="the-text-of-the-search-in-the-list"></a>**The text of the search in the list.** The window of the list is another page. It does not know the field of the panel. So the `itemId` of `openCopies` holds the text of the search. The shell reads nothing in this `itemId`. It only copies it into the address of the list.

| Function of `overlayViews.ts` | Role |
|---|---|
| `copiesId(key, q)` | gives the name of a list: the key, `?q=`, then the text |
| `copiesOf(id)` | gives the key and the text of this name. A key alone has no text |

- The list sends `api.items({ key, q })`. The backend keeps the copies of this row that the text finds. The number of the row counts the same copies, with two exceptions:
  - The number of an entry can include copies set in a socket. The list never shows them.
  - After a keystroke, the panel waits 220 ms, then it waits for the answer. Until then, the rows are still those of the former text. A click on a row already asks for the list of the new text. The list then [opens the card of its own first copy](#list-of-the-copies-of-a-row).
- The key of a row with several copies never holds `?q=`. So the first `?q=` always ends the key.
- The quick filter is not in the name. All the copies of a row have the same quality, so a filter keeps them all or none.
- A key alone only comes from an address typed by hand. The list then shows every copy.

`OverlaySearch` keeps the list and the rows together:

| What changes while the list is open | What happens |
|---|---|
| the text of the search. Its outer spaces do not count | the panel sends `closeCopies` at once |
| the quick filter | the panel sends `closeCopies` at once |
| the panel shows the settings | `OverlaySearch` sends `closeCopies` when it leaves the page (`onUnmounted`), whatever has opened the settings |
| another tab opens | `OverlaySearch` sends `closeCopies` at once |
| the user chooses a row with one copy, or a line that opens a reference card | the panel sends `closeCopies`, then `openCard` |
| the answer to a new text, for a list opened before it | the panel sends `closeCopies` when the row is not in the results, or when the search failed |
| `store.revision` | the panel and the list both read again, with the same text. The list stays open, even when its row leaves the results |

After `closeCopies`, the panel empties `openCopiesList` at once. It does not wait for the order `copiesClosed`. So the next key acts in the panel again.

**Escape.** `onEscape` of `OverlayApp` sends `escape` in every view. It ignores a repeated Escape (`event.repeat`). Otherwise, an Escape held down would close the list, then fold the overlay. The page of a card does not know that a list is open. So the shell chooses:

| When the key is pressed | What the shell does |
|---|---|
| the list of the copies is open | closes the list |
| no list is open, and the message comes from the panel or from an open card | folds the overlay |
| no list is open, and the message comes from the window of the list | nothing |
| the overlay is folded | nothing |
| the message comes from the band | nothing, in every case |

### Card of an item in the overlay

This section describes the card of an item that the saves hold. A unique or a set item without a copy to show has a [reference card](#reference-card-of-the-overlay).

`OverlayCard` receives the key of a row of the search results. It asks for the copies of this row with `api.items({ key })`. This request is `GET /api/items?key=<key>`, without any other parameter. It answers one row at most. The card never sends a blank key, because the search would then answer every item.

What the card shows, from top to bottom:

| Part | Component | Content |
|---|---|---|
| head | `OverlayPlace`, [`CardTools`](#buttons-of-a-card-cardtools) | the name of the item (`.item-name`), then the owner and the place of the copy described. The pin and the ✕ are in the corner |
| description (`.text`) | `ItemTooltip` | the copy described, in the item language. It is [the one of the address](#card-of-one-copy) |
| buttons | `OverlayCardActions` | the [buffer and the favourite lists](#buttons-of-the-card) of the copy described |
| tab bar, when there are two tabs or more | `CardTabs` | the [tabs](#tabs-of-the-card) |
| tab "Rolls", for an item that has rolls | `RollsList` | the [rolls](#rolls-of-an-item-rollslist) of the copy described |
| tab "Set", for an item of a set | `OverlayCardSet` | the pieces of the set, each one with its owners |

- `OverlayPlace` shows the badge "Mule" of a mule and the folder of an archived character. It is plain text: the overlay opens no sheet.
- The card does not list the other copies. The [list beside the panel](#list-of-the-copies-of-a-row) shows them.
- `qualityClass` gives the colour of the name, in the head and in the description.
- The name wraps (`overflow-wrap: anywhere`). The head keeps 56 px at its right for the pin and the ✕.
- When there is no copy to describe, the head shows the title `itemCard.label` alone. The accessible name of the card is always this text.

<a id="card-of-one-copy"></a>**Card of one copy.** The property `copyId` of `OverlayCard` is the `id` of a copy. It comes from the address. The panel and the list of the copies always give it. An address without a copy only names a [reference card](#reference-card-of-the-overlay).

- The request stays the same. The card reads every copy of the row. It then describes the copy that has this `id`, not the first one.
- The head, the buttons, the rolls and the mark in the set are those of this copy.
- When no copy has this `id`, the card shows `overlay.itemGone`. It never shows another copy in its place.
- A key or an `id` can also stop naming its item. "Keys that do not last" below gives the cases.

**Pin and ✕.** The property `pinned` comes from the address. The pin sends `pinCard`, or `unpinCard` on a pinned card. The ✕ sends `closeCard`. The page changes nothing by itself. The shell loads the new address, or closes the window.

**Move.** `moveWindow(down, send)` of `overlayMove.ts` follows the pointer. The card calls it at each press on its head.

1. `moveWindow` ignores a press on a button of the head. It also ignores a press with a mouse button other than the main one.
2. The head captures the pointer. The page sends `grabCard`.
3. At each move of the pointer, the page sends `moveCard` with the distance from the point of the press. It computes this distance from `screenX` and `screenY`, then rounds it.
4. The page sends nothing when the distance is the same as in the last message. The window can move under a still pointer. The browser can then report a move.
5. The page stops at `pointerup`, `pointercancel` or `lostpointercapture`. It sends no message.

`useDraggableCard` does not fit here. It moves an element inside its page. Here, the whole window moves.

**No keyboard.** The window of a card is made not to take the keyboard. So nothing in the card needs a key. The page can still get the keyboard by accident while the panel is open (see [The keyboard and the cards](../design/overlay-study.md#the-keyboard-and-the-cards)). `OverlayApp` therefore still listens to Escape in this view. Escape also serves in an ordinary browser.

<a id="when-the-card-reads-its-item"></a>**When the card reads its item.** The card reads its item with `useItemCopies` of `overlayItemCopies.ts`. It reads it in four cases:

- The card opens.
- The key or the copy changes. The previous item leaves at once.
- `store.revision` changes. The item stays in view during the reading.
- The last reading failed, and the backend answers its status (`store.status`). The reason of the failure does not matter. The error stays in view until the new answer.

The card ignores the answer of an older reading.

<a id="texts-in-place-of-an-item"></a>**What the card shows in place of an item:**

| Case | Text |
|---|---|
| the first answer is not there yet | `loading` |
| no copy is left, the chosen copy is gone, or the key is blank | `overlay.itemGone` |
| the reading failed | the message of the error, in the class `.error-text` |

**Keys that do not last.** Some keys can stop naming the item of the card:

- **`copyId` that ends with `#<n>`.** `<n>` is the number of the copy in its file ([forms of `id`](data-model.md#forms-of-id)). After the next save, this number can name another item.
  - So the card compares `contentHash` with the one of its first reading. When they differ, the card considers that no copy is left.
  - A stack of compact items is the exception. A new `quantity` changes its `contentHash`. The card keeps the stack as long as `item.code` is the same.
  - The first reading may have found no item. The card then never takes the item that gets this number later.
  - The part before `#` holds the folder of the character. When the character changes folder, the `id` names nothing any more.
- **`copyId` of 8 hex digits**, alone or after `<ownerId>#`. It names one item. The card follows this item even when its content changes.
- **Key of a runeword.** This key holds the name of the runeword in the item language. After a change of this language, the card may find no copy left.
- **Item that becomes duplicated.** The 8 hex digits are the game identifier of the item. Another item of the saves can get the same identifier. The `id` of both items then changes. A key `item:<id>` changes with it. The new `id` is:
  - `<ownerId>#<8 hex digits>` when several saves hold them;
  - `<ownerId>#<n>` when one save holds both.

  The old `id` then names nothing. The card shows `overlay.itemGone`, but the item is still in the saves. The same happens in three other cases:
  - a duplicated item becomes the only one;
  - a duplicated item goes to another owner;
  - a character with a duplicated item changes folder (`<ownerId>` holds the folder).

#### Tabs of the card

`tabs` of `OverlayCard` lists the tabs that have something to show, in this order:

| Tab | Label | When it exists |
|---|---|---|
| `rolls` | `itemCard.tab.rolls` | the item has `rolls` |
| `set` | `itemCard.tab.set` | the item has a `setKey` |

- `CardTabs` draws the bar, like on the [item card of the application](#tabs-of-the-item-card). It draws nothing for a single tab. The content of this tab then shows right under the buttons.
- Without any tab, the card ends with its buttons.
- `useCardTabs` holds the open tab. It is the tab clicked last, when the item has it. Otherwise, it is the first tab.
- The choice stays when the card takes another item. So a user who compares sets stays on the tab "Set".
- The labels are in the interface language (`t()`).
- The [item card of the application](#tabs-of-the-item-card) has a tab `copies` too.
- Only a click changes the tab. No tab listens to a key. In an ordinary browser, a tab is a button like any other. The Tab key reaches it and the Enter key opens it.
- The bar has the role `tablist`, and its buttons the role `tab`. The content has the role `tabpanel` only when there is a bar.

**Tab "Rolls".** Its title is `rolls.title`, then the number of rolls alone (`BandCount`). A screen reader reads `rolls.count` ("2 rolls"). [`RollsList`](#rolls-of-an-item-rollslist) follows.

**Tab "Set".** `OverlayCardSet` shows the set that `useSetInfo` gives to `OverlayCard` (see [Copies of a unique or a runeword](#copies-of-a-unique-or-a-runeword)):

- The title gives the name of the set, then the number of pieces owned (`set.owned`).
- Each piece has its name, in the item language.
- `CopyList` with `readOnly` lists the owners of the piece, in the order of the API. The active owners come first. The archived ones follow, with their folder.
- A piece without an owner shows `set.none`.
- `aria-current` marks the piece described. The class `self` marks the copy described among its owners.
- A click on a piece or on an owner does nothing.
- `OverlayCard` reads the set as soon as it knows the item, even when the tab "Set" is not open. So a change of tab does not wait.

When the answer is not there, or when the reading failed:

| Case | What the tab shows |
|---|---|
| the first answer is not there yet | `loading` |
| the first reading failed | the message of the error, in the class `.error-text` |
| a later reading failed | the message of the error, then the pieces read before |

After a failed reading, the card reads the set again at the next `store.status`.

`overlayCardPart.css` holds the style that the parts of a card share: the scroll of the description, the message in place of an item, the title and the list of a tab. `OverlayCard`, `OverlayCardSet`, `OverlayCopiesList` and `OverlayReferenceCard` load it in their scoped style.

One rule of this file draws a `--gold-deep` line above each of these parts:

- the description;
- a message in place of the item;
- the part of a tab, when the card has no tab bar. Under a tab bar, `.subtabs + .card-part` removes this line. The bar has its own gold strip.

So the head of a card always has a line under it. `OverlayCopiesList` removes this line.

#### Card while the panel is folded

Only a pinned card stays while the panel is folded. The mouse then goes through it, to the game. So the card shows no button.

- The card follows `panelOpen` of `overlayOrders.ts`. `null` counts as open.
- While `panelOpen` is `false`, the card gives `bare` to `OverlaySurface`:
  - every button left in the card has `visibility: hidden`: the pin, the ✕ and the ✕ of a message;
  - the head has no grip.
- `OverlayCardActions` does not draw the two buttons under the description (`reachable`). Its whole block leaves the card (`v-show`) when it holds no message. So no empty band stays.
- `usePostedHeight` then sends the new height, and the window gets lower. It sends the former height when the panel opens again. The shell takes the height of a card while the overlay is folded too.
- `OverlayCard` does not draw `CardTabs` (`folded`). The content of the open tab stays, under a `--gold-deep` line, as with a single tab. It has no role `tabpanel` meanwhile. `useCardTabs` keeps the chosen tab. So the bar comes back on the same tab.
- The hidden buttons keep their room. So the head does not move.
- `OverlayCardActions` closes the menu of the lists at each change of `panelOpen`. The menu stays closed when the panel opens again.
- The messages under the buttons stay.

#### Height of a card

The page of a card never scrolls. The head, the two buttons and the tab bar always stay in view.

`OverlaySurface` limits the card to the height of its window (`--screen-height`). It adds one pixel. The window can round its height down to a pixel of the screen. Without this pixel, a scroll bar would then show for nothing.

The window grows with its card. Its largest height is the one of the screen without the band. So the card shows whole, without a scroll bar, unless the screen is too low. No part of a card has its own limit of height.

When the window is too low, the parts give their height in this order:

```mermaid
flowchart TD
    A["the card needs more height than its window has"] --> B["the list of the open tab shrinks and scrolls, down to a line and a half"]
    B --> C{"is it enough?"}
    C -->|yes| D["the description shows whole"]
    C -->|no| E["the description shrinks too, and scrolls in its own area"]
    E --> F{"is it enough?"}
    F -->|yes| G["an open menu of the lists shows whole"]
    F -->|no| H["an open menu of the lists shrinks and scrolls, down to one list"]
```

- Each area has its own scroll bar.
- The order comes from `flex-shrink`. It is 10,000,000,000 for the list of the tab, 100,000 for the description and 1 for the open menu. These values are far apart. So a part does not lose a pixel before its turn.
- The bar of the description is over its padding (`100cqw` in `overlayCardPart.css`). So the lines of the text break at the same places with or without the bar. Otherwise, the bar would change the height of the text. The text would then change the bar.
- In a card without any tab, the description shrinks first, then the open menu of the lists.
- An open menu of the lists adds its height to the card. With many lists, the description can shrink a lot. It takes its height back when the menu closes.
- `OverlayCardActions` removes the limit of 300 px that `FavouriteListMenu` gives to its lines.

**The height sent to the window.** `usePostedHeight(surface, contents)` of `overlayHeight.ts` posts the message `contentHeight` when the surface is shown, then at each change. The cards, the list of the copies, the panel and the settings use this function. The height is in logical pixels, rounded up. It is the height that the surface needs, not the height of its window.

- The function measures the surface without its limit of height. It puts the limit back at once, with the scroll of each area. Otherwise, a card limited by its window would send the height of this window. The window could then never grow again.
- A `ResizeObserver` watches the surface. In a window too low, a content can grow while the card keeps its size. So the card also gives its `contents` to watch: the description, the buttons with their menu, and the list of the open tab.
- The height sent is the sum of the contents. So it is the same in a high window and in a low one.
- A change of tab puts another list in the card. The observer watches this list at once. So the card posts its new height.
- The card can also change its surface, between [two cards](#two-cards-in-the-overlay-overlaypair) and one. The observer then leaves the former surface for the new one.

**No scroll bar around a surface.** `:root.overlay` of `style.css` has `scrollbar-width: none`. A window has the size of its surface, so it has no room for a bar. But the height of a window has a limit:

| Window | Largest height |
|---|---|
| the panel | 544 |
| the list of the copies | 728 |
| a card, a pair | the height of the screen, less the 26 of the band |

The limit is lower on a low screen. Without this rule, a window too low for an instant would keep two bars:

1. A vertical bar shows. It takes some of the width.
2. So a horizontal bar shows too. It takes some of the height.
3. Both bars then stay.

In a window too low for the search or the settings, the page still scrolls, without a bar. The page of a card does not (`overflow: hidden`). The lists inside a surface keep their own bar.

#### Two cards in the overlay (`OverlayPair`)

A row of the [spare copies](#spare-copies-of-the-overlay) opens the cards of its two copies in one window ([`EF-OVL-11`](../functional/functional-specification.md#ef-ovl-11)).

```mermaid
flowchart TD
  address["address .../copy/id/with/spare:other"] --> card["OverlayCard: reads the copies of the row"]
  card --> copy{"is the copy of the row there?"}
  copy -- no --> gone["overlay.itemGone, as for any card"]
  copy -- yes --> pair{"is the other copy there, and is isPair() true?"}
  pair -- yes --> both["OverlayPair: both cards"]
  pair -- no --> single["the card of the copy alone, as wide as a pair"]
```

- `viewOf` of `overlayViews.ts` reads the address. It decodes `with`. A text that it cannot decode is left out, and the card is the one of the copy alone.
- `withOther(against, other)` writes the field `with`. `comparisonOf(text)` reads it. It gives nothing for a text that it does not know.
- `useItemCopies` finds the other copy with `otherId`. It makes no other request, because both copies are in the same row.
- The card works out the pair again at each reading. So it goes from a pair to a single card and back. The single card keeps the width of a pair.
- The card does not read `GET /api/spare`. This answer holds every row of the two lists, and `isPair` needs only two copies.
- The pair does not follow the choice of the backend. A third copy can become the kept one. The pair stays, because its bands are still true.
- `OverlayPair` gives `ComparedCards` the slots of the overlay: `CardTools`, `OverlayPlace` and `OverlayCardActions`. `OverlayCardActions` is only on the card of the copy of the row.
- A pair does not show the pieces of the set. So the card does not read them.
- Its messages are those of a single card. `usePostedHeight` posts the height of both cards.
- When the pair gives way to a single card, the surface of the window is another element. `usePostedHeight` watches this new surface and posts its height, even the same one.
- The surface has the limit of height of a card. In a window too low, `.scroll` of `ComparedCards` then scrolls both cards.
- In `textures.css`, the stone of each block is on a `::before` layer that takes `--overlay-opacity`.

#### Buttons of the card

`OverlayCardActions` receives the copy described (`ItemRecord`). It follows the rules of the buttons of an item row (`BufferToggle` and `FavouriteButtons`, see [frontend-item-move.md](frontend-item-move.md#buffer-button-buffertoggle)).

| Button | Text | When it shows | A click |
|---|---|---|---|
| `.buffer` | `buffer.put`, or `buffer.in` when the item is in the buffer | when `isBufferable` accepts the item | puts the item in the buffer or removes it (`changeBuffer`) |
| `.favourite` | ☆ or ★, then `overlay.cardFavourite` | always. It is disabled on a compact item | opens or closes the menu of the lists |

- The menu is `FavouriteListMenu`, with `unmanaged`. It only ticks and unticks lists.
  - It has no field to create a list. The window of the card is made not to take the keyboard, so a field would receive no key.
  - It has no link "Manage the lists", because the overlay has no view for them.
- Without any list, a click on `.favourite` shows no menu. The line `overlay.noFavouriteList` takes the place of the menu. This line does not show when the lists could not be read.
- The buttons read the lists again when the menu opens. The user may have created one in the application.
- The menu is in the flow of the card, not over it. The window has the height of the card, so it would cut a floating menu. The card grows with the menu, and `contentHeight` follows. Beyond the limit of the window, [the list of the open tab shrinks, then the description, then the menu](#height-of-a-card).
- The menu closes after each choice, on a click outside the buttons, and when the panel folds or opens. In a browser, Escape closes it too, without folding the overlay.
- When the copy described changes, the card gets new buttons. The menu closes and the refusal leaves.

**Reading.** The buttons call `followBuffer()` and `followFavourites()`. They read the buffer and the lists when they show, then at each change of `store.revision`. They also read the lists when the menu opens. After a refusal, they read both again, because another window may have changed them.

**Messages.** The page of the overlay shows no toast. The messages are under the buttons:

| Message | Source | When it leaves |
|---|---|---|
| a refused action, in `.error-text` | the error of the action | at the next action, or when `store.revision` changes |
| a failed reading, in `.error-text` | `moveBuffer.loadError`, `favourites.loadError` | when the reading succeeds |
| an item that left the buffer, `buffer.removed` | the notices `removed` of `moveBuffer` | on its ✕ |

- After a failed reading, each new `store.status` starts the reading again.
- The same text shows once, even when two sources give it.
- The backend gives a removed item only once, to the first page that reads the buffer. This page can be the card, so the card shows the message.
- The card does not show the unverified references. The buffer keeps them, and the application shows them.

**No move.** No source of the page calls a route of the item move. A test of `overlay.test.ts` follows the imports of `overlay.ts` and checks it.

### Reference card of the overlay

(`OverlayReferenceCard`, [`EF-OVL-04`](../functional/functional-specification.md#ef-ovl-04))

The card describes a unique or a set item from the game tables. The [line of this item](#entries-of-the-catalogue-in-the-search) in the search opens it. Such a line exists when the search finds no copy of the item. There are three cases:

- the saves hold no copy;
- every copy is in a socket;
- the text leaves out every copy. When the search finds more than 100 rows, such an item has [no line](#entries-of-the-catalogue-in-the-search).

**Its key.** The `itemId` of the card is `reference:`, then the key of the entry of the catalogue. The shell reads nothing in this key. So it treats the card like any other. Three functions of `overlayViews.ts` handle the prefix:

| Function | What it does |
|---|---|
| `referenceId(catalogueKey)` | gives the `itemId` of the card of an entry |
| `isReference(itemId)` | says whether an `itemId` names a reference card |
| `catalogueKeyOf(itemId)` | gives the key of the entry again, without the prefix |

`OverlayApp` and `OverlayStage` choose the component with `isReference`.

What the card shows, from top to bottom:

| Part | Component | Content |
|---|---|---|
| head | [`CardTools`](#buttons-of-a-card-cardtools) | the name of the item in the colour of its quality, then the pin and the ✕ |
| description (`.text`) | [`ReferenceItemText`](#text-of-a-reference-item-referenceitemtext) | the item described from the game tables, in the item language |
| last line (`.no-copy`) | none | `overlay.noCopy`, while the saves hold no copy. `overlay.onlySocketed`, while every copy is in a socket |

- The card has no owner, no tab, no buffer button and no favourite button. All of them belong to one copy.
- The pin, the ✕, the move, the folded panel and the height work as on [the card of an item](#card-of-an-item-in-the-overlay).

**When the card reads its item.** The card reads its item with `api.reference(key)`. It reads it in the [same cases](#when-the-card-reads-its-item) as the card of an item. Each revision counts, because the text follows the item language. A change of this setting makes the backend scan again, and `store.revision` goes up. Before the first answer, the card shows `loading`. After a failed reading, it shows the message of the error. This message takes the place of the description and of the last line. For a refused key, it comes from the backend.

The head depends on the readings of this item. The same rule applies during a reading and after a failure:

| Readings of this item | Head |
|---|---|
| none has succeeded yet | the title `itemCard.label` |
| one has succeeded | the name of the item, as read last |

**The last line.** It needs two answers:

- `useItemCopies` reads the copies of the key `unique:<id>` or `set:<id>`. This answer never holds a copy set in a socket. It decides whether the line shows.
- `api.catalogue` gives the number of copies in a socket (`socketedCount`). After each answer of `api.reference`, the card searches the catalogue for the name of the item, in quotes. It keeps the entry that has its own key. `isSocketed` chooses the text of the line. A failure counts as a failed reading of the item.

| Case | The last line |
|---|---|
| `useItemCopies` finds no copy, and no copy is in a socket | shows `overlay.noCopy` |
| the text of the search leaves out every copy | does not show. The card reads the copies without this text |
| the user pins the card, then finds the item | leaves. The description stays |
| no reading of the copies has succeeded yet | does not show |
| a reading of the copies failed after one that succeeded | still follows the last answer |
| `useItemCopies` finds no copy, and a copy is in a socket | shows `overlay.onlySocketed` |
| `api.catalogue` has not answered yet for this item | does not show |

After a failed reading of the copies, the card reads them again at the next status.

### Settings view of the overlay

(`OverlaySettings`, [`EF-OVL-01`](../functional/functional-specification.md#ef-ovl-01))

| Field | Setting | When it is saved |
|---|---|---|
| a slider from 10 to 100 %, in steps of 5, with its value | [`overlayOpacity`](configuration.md#overlayopacity) | when the user releases the slider (event `change`) |
| three radio buttons, `left`, `centre` and `right` (`OVERLAY_PLACES` of `api.ts`) | [`overlayPlace`](configuration.md#overlayplace) | at the choice |
| `OverlayShortcut`: the shortcut, a button that gives the default back, a line under them, and a second line when [Windows refused the shortcut](#shortcut-that-works) | [`overlayShortcut`](configuration.md#overlayshortcut) | at the end of the [capture](#capture-of-the-shortcut), or at the click on the button |
| a checkbox, with a line of help | [`overlayStartWithGame`](configuration.md#overlaystartwithgame) | at the click |

- The view shows no field until the settings are read. If the backend does not answer during that time, the view shows the text `offline` in red.
- `chosen` holds the values chosen and not saved yet. The view shows them in place of the saved ones.
- The view saves with `saveSettings` of `config.ts`. It sends only the values chosen.
- One save runs at a time, because each save sends the version of the settings.
- A choice made during a save waits. The next save sends it, with the last value of each field.
- After each successful save, the view sends the message `settingsSaved`. The program of the overlay then reads its settings again at once. A refused save sends nothing.
- The view sends the message `opacity` each time the opacity that it shows changes. The other windows follow the slider at once. See [Opacity of the surfaces](#opacity-of-the-surfaces).
- When a save is refused, the view shows the message of the backend in `.error-text`. It shows the saved values again. The message disappears at the next save.
- `shortcutSent` says whether the last save carried the shortcut. If it did, the message shows under the field of the shortcut, not under the settings. The message also disappears at the next capture.
- The radio buttons are transparent, not removed. So the arrows of the keyboard go from one place to the next.
- The labels of the radio buttons show the state. The label of the chosen place has a gold veil of 28 %, like the chosen quick filter. The opacity does not change this veil.
- The page only saves the place and the shortcut. The program of the overlay applies them, right after `settingsSaved`. See [Place on the top edge](../design/overlay-study.md#place-on-the-top-edge) and [Keyboard and mouse](../design/overlay-study.md#keyboard-and-mouse).
- There is no setting for the screen.

#### Capture of the shortcut

The field is a button. A click, Enter or Space starts the capture. The field then receives the keys. It calls `preventDefault` and `stopPropagation` on each `keydown`. So Escape does not reach `OverlayApp`. Otherwise, `OverlayApp` would fold the overlay.

```mermaid
flowchart TD
    A["field: the shortcut"] -->|"click, Enter or Space"| B["capture: the field waits for the keys"]
    B --> C{"which key?"}
    C -->|"modifier alone, pressed"| B
    C -->|"modifier released without a key"| E["red line: what is expected"]
    C -->|"Escape alone, or loss of the keyboard"| A
    C -->|"other keys"| D{"does shortcutOf give a text, from the letter marked on the key?"}
    D -->|no| E
    E --> B
    D -->|yes| F["the shortcut is saved"]
    F --> A
```

`overlayShortcut.ts` holds the rules:

| Function | What it does |
|---|---|
| `isModifier(e)` | says whether the key is Ctrl, Alt, Shift or the Windows key |
| `shortcutOf(e)` | gives the text of the combination in the [form of the setting](configuration.md#shortcut-of-the-overlay), or `null` when it is refused |

- A letter or a digit comes from `event.keyCode`. In the browser of the overlay, it is the virtual key of Windows: 65 to 90 for A to Z, 48 to 57 for 0 to 9. Windows listens to this same virtual key.
  - The virtual key follows the letter marked on the key. On a French keyboard, the key marked A gives `A`, and the key marked M gives `M`.
  - The digits of a French keyboard give 48 to 57 too, without Shift.
- Space, Tab and F1 to F12 come from `event.code`. Their place is the same on every keyboard.
- `shortcutOf` refuses:
  - a combination without Ctrl or Alt;
  - a combination with the Windows key;
  - Alt with Tab or F4;
  - a combination that writes a character with AltGr, such as `€`. The browser then gives neither Ctrl nor Alt;
  - a key that the setting does not accept, such as Enter or Escape.
- The field ignores a key held down (`event.repeat`). So it does not refuse the Enter that starts the capture.
- The field shows the text of the setting. It translates `Shift` and `Space` (`overlay.key.shift`, `overlay.key.space`).
- Every text of this view writes the name of a shortcut with no-break spaces. So a line break never cuts this name.
- The button `overlay.shortcutDefault` saves the default shortcut (`DEFAULT_SHORTCUT`). It is in the page only when the saved shortcut is another one.

#### Shortcut that works

The saved shortcut is not always the one that opens the overlay. Another program may already use it. Only the program of the overlay knows which shortcut works.

1. `OverlayShortcut` sends `askShortcut` when it shows. It sends this message again each time the saved shortcut changes.
2. The program answers with the order `shortcut`. It also sends this order by itself when something changes.
3. `receiveOrder` of `overlayOrders.ts` keeps the last order in `shortcutState` of `overlayShortcut.ts`. The order has two fields:
   - `listened` is the shortcut that opens the overlay;
   - `refused` is the one that Windows refused.
4. When `refused` is the saved shortcut, `works` of `OverlayShortcut` gives a second line under the field, in `.error-text`. Otherwise, there is no second line.

```mermaid
flowchart TD
    A["order shortcut, or new saved shortcut"] --> B{"is refused the saved shortcut?"}
    B -->|"no, or no order has come"| N["no second line"]
    B -->|yes| C{"is listened a shortcut?"}
    C -->|yes| R["overlay.shortcutRefused: the former one still opens the overlay"]
    C -->|"no: it is null"| S["overlay.shortcutRefusedNone: the overlay has no shortcut"]
```

**After a save.** The field shows the new shortcut at once, before the request. If the backend refuses it, the field shows the saved shortcut again. If the backend accepts it, the program of the overlay reads the settings, then sends the order `shortcut`. Until this order, the view shows no second line. The former shortcut still works. If Windows refuses the new one, the red line shows when the order comes.

- In an ordinary browser, the [fake shell](#fake-shell) answers with the saved shortcut. So no line shows.

### Bridge to the window

`overlayShell.ts` is the only module that talks to the native shell. The shell is the program that owns the windows.

**From the page to the shell.** `sendToShell(message)` posts JSON text through `window.ipc.postMessage`. The library `wry` gives this object to the pages of its windows. The list of messages is closed (type `PageMessage`):

| Message | What it asks | Who sends it |
|---|---|---|
| `{"type":"toggle"}` | open the panel, or fold it when it is open | a click on the band |
| `{"type":"fold"}` | fold the overlay | the command `/fold` |
| `{"type":"escape"}` | close the list of the copies when it is open. Otherwise, fold the overlay | Escape in any view. From the list, the shell never folds the overlay |
| `{"type":"openSearch"}` | show the search in the panel | the search button of the settings |
| `{"type":"openSettings"}` | show the settings in the panel | the settings button of the search, the command `/settings` |
| `{"type":"openCard","itemId":"…"}` | show the card of an item | the choice of the line of a unique or set item without a row |
| `{"type":"openCard","itemId":"…","copy":"…"}` | show the card of one copy of this item | the choice of a result, for its first copy found. The first answer of the list of the copies that holds a copy, for its first copy. The choice of a copy in this list |
| `{"type":"openCard","itemId":"…","copy":"…","with":"…"}` | show the [two cards](#two-cards-in-the-overlay-overlaypair) of this copy and of another one | the choice of a row of the spare copies, or of the copies better than a worn one |
| `{"type":"openCopies","itemId":"…"}` | show this [list of copies](#the-text-of-the-search-in-the-list), or close it when it is already open | the choice of a result with several copies found |
| `{"type":"closeCopies"}` | close the list of the copies | the ✕ of the list. While the list is open, a change of the text or of the quick filter, the choice of a line without a list, and the opening of the settings. Also the answer to a new text, when it fails or does not hold the row of the list |
| `{"type":"previousCopy"}` | give ↑ to the list of the copies | ↑ in the search, while the list is open |
| `{"type":"nextCopy"}` | give ↓ to the list of the copies | ↓ in the search, while the list is open |
| `{"type":"chooseCopy"}` | give Enter to the list of the copies | Enter in the search, while the list is open |
| `{"type":"closeCards"}` | close every card that is not pinned | the command `/close`. The [second click](#second-click-on-a-row) on a row with one copy, or on the line of a reference card. The choice of a row with several copies whose list is open |
| `{"type":"askShortcut"}` | tell which shortcut works. The answer is the order `shortcut` | the settings, when they show and when the saved shortcut changes |
| `{"type":"settingsSaved"}` | read the settings of the overlay again at once | the settings, after each successful save |
| `{"type":"opacity","percent":70}` | give this opacity to the other windows at once. `percent` is an integer from 10 to 100 | the settings, when the opacity that they show changes. They also send it when they close, if the other windows do not have the saved opacity |
| `{"type":"askPanel"}` | tell whether the panel is open. The answer is the order `panel` | the band and the card, once, when `window.overlayShell` is ready |
| `{"type":"quit"}` | stop the overlay | the command `/quit` |
| `{"type":"closeCard"}` | close this card | the ✕ of the card |
| `{"type":"pinCard"}` | pin this card | the pin of a card that is not pinned |
| `{"type":"unpinCard"}` | unpin this card | the pin of a pinned card |
| `{"type":"grabCard"}` | start a move of this card | a press on the head of the card |
| `{"type":"moveCard","x":-16,"y":41}` | move this card with the pointer | the pointer that moves after this press |
| `{"type":"contentHeight","height":520}` | give the window this height, in logical pixels | the search, the settings, the card and the list of the copies, when they are shown and when their height changes |

The fields of `openCard` and of `openCopies`:

- **`itemId`** is the key of a row of the search results. In `openCard`, it can also be the one of a [reference card](#reference-card-of-the-overlay), for example `reference:unique:7`. In `openCopies`, the [text of the search](#the-text-of-the-search-in-the-list) follows the key, for example `unique:7?q=shako`.
- **`copy`**, in `openCard` only, is the [`id`](data-model.md#forms-of-id) of one copy of this row, for example `/Eikar#0`. Every `openCard` has this field, except the one of a reference card.
- **`with`**, in `openCard` only, names the other copy of a pair. It is `spare:<id>` for the kept copy, for example `spare:/Toto#3`. It is `better:<id>` for the worn copy. It is a part of the identity of the card. So a pair and the card of its copy can be open together.

The new card takes the place of the last card that is not pinned. The shell closes the other cards that are not pinned. It does so even when the card asked for is already open. When every card is pinned, one more card opens ([`EF-OVL-04`](../functional/functional-specification.md#ef-ovl-04)). The shell alone chooses the place of the card.

The setting [`maxFloatingCards`](configuration.md#maxfloatingcards) limits the number of open cards. It is 10 by default. When a new card would go beyond this limit, the oldest card closes, even pinned.

The `x` and `y` of `moveCard` are the distances from the point of the press, to the right and down. They are integers, in logical pixels.

The messages of a card do not name it. The shell knows which window sent them. The fake shell has every card in one page, so it cannot know. A card therefore gives its `CardId` as the second argument of `sendToShell`. This argument never goes into the message.

A view never changes by itself after a message. The shell changes it with a new address. It can also close the window.

**From the shell to the page.** The shell runs a script in the page: `window.overlayShell.receive({"type":"shortcut","listened":"Ctrl+Space","refused":null})`. This function is the only entry point. `followShell` opens it when `OverlayApp` is mounted. Before that, `window.overlayShell` does not exist. `receiveOrder` of `overlayOrders.ts` does what the order asks. The shell sends these orders (type `ShellOrder`):

| Order | What the page does |
|---|---|
| `{"type":"shortcut","listened":"Ctrl+Space","refused":null}` | keeps [the shortcut that works](#shortcut-that-works) in `shortcutState` |
| `{"type":"cardClosed","itemId":"…"}` | empties `overlaySearch.selected` and [`openedCard`](#second-click-on-a-row) when they hold this key. The line is then no longer chosen. The page of the panel receives this order |
| `{"type":"cardClosed","itemId":"…","copy":"…","with":"…"}` | empties `openedCard` when it holds this pair. The chosen line of the search stays chosen |
| `{"type":"copiesClosed","itemId":"…"}` | empties `openCopiesList` of `overlayOrders.ts` when it holds this list. The count of the row is then no longer marked. The page of the panel receives this order |
| `{"type":"previousCopy"}`, `{"type":"nextCopy"}`, `{"type":"chooseCopy"}` | keeps the key in `copyKey`. The page of the list receives this order. It acts on its [highlighted copy](#list-of-the-copies-of-a-row) |
| `{"type":"panel","open":true}` | keeps `open` in `panelOpen`. The [band](#band-of-the-overlay) turns its arrow. The [card](#card-while-the-panel-is-folded) shows or hides its buttons |
| `{"type":"opacity","percent":70}` | draws its surfaces at [this opacity](#opacity-of-the-surfaces), saved or not. The band, the cards, the pairs and the list of the copies receive this order |

- [Order of the shortcut](architecture.md#order-of-the-shortcut) gives the meaning of `listened` and `refused`.
- `cardClosed` also comes when a card takes an item of another row. It then holds the key of the former row. The row just chosen has another key, so it stays chosen.
- `cardClosed` does not come while another card shows the same item. A pair does not count among these cards. It has its own order, with `copy` and `with`.
- `copiesClosed` also comes when the window takes another list. It then holds the name of the former list. The page then keeps the name of the new one.
- `copiesClosed` also comes when the shell receives `openCopies` while the overlay is folded. No list opens then.
- `copiesClosed` does not come when the overlay stops.
- `panelOpen` is `null` until the first order `panel`.

The page ignores any other order. An order never changes the view. Only a new address does.

### Fake shell

In an ordinary browser, `window.ipc` does not exist. `overlayFakeShell.ts` then receives the messages in place of the shell.

`OverlayStage` shows the open surfaces in one page:

| Surface | Place | When it shows |
|---|---|---|
| the band | at the top | until `quit` |
| the search or the settings | under the band | when the panel is open |
| the list of the copies | at the left of the panel | when `fakeShell.copies` holds a key |
| the cards | side by side, at the right of the panel | when a card is open. A pinned card also shows while the overlay is folded |

- `fakeShell` holds what is open. `receiveMessage` does what a message asks.
- The fake shell follows the rules of the shell:
  - While the overlay is folded, only `toggle` does something. `askPanel` still gets its answer. `openCopies` gets the order `copiesClosed`.
  - `escape` closes the list of the copies when it is open. Otherwise, it folds the overlay.
  - `previousCopy`, `nextCopy` and `chooseCopy` go to the list of the copies as they are.
  - Each opening and each fold gives the order `panel`.
  - A card that closes or takes another item gives the order `cardClosed`, unless another card shows the same item. A pair gives its own order, with `copy` and `with`, whatever the other cards show. Two events give no `cardClosed`: `quit`, and a new address that replaces the cards.
  - `openCard` closes every other card that is not pinned. The pinned cards stay. When a card with the same item, the same copy and the same `with` is already open, it stays, pinned or not. Otherwise, a new card opens after the others.
  - `fakeShell.copies` holds the name of the open list of copies.

    | Event | List of the copies |
    |---|---|
    | `openCopies`, without an open list | opens |
    | `openCopies` for the open list | closes |
    | `openCopies` for another list | gives its place to this other list |
    | `closeCopies`, `escape` or a fold | closes |
    | a new address | closes |
    | the new address `#/copies/<list>` | closes, then the list of this address opens |
    | `quit` | closes, without the order `copiesClosed` |
    | `openSettings` or `closeCards` | stays open. For the settings, the panel sends `closeCopies` itself |

    A list that closes or gives its place to another one gives the order `copiesClosed`. There are two exceptions: `quit`, and a new address. The new address writes `openCopiesList` itself, because no click has done it.
  - `closeCard`, `pinCard` and `unpinCard` act on the card that sends them. From the panel, they do nothing.
  - `closeCards` closes the cards that are not pinned. The panel stays open.
  - `askShortcut` and `settingsSaved` give the saved shortcut as the one that works. Nothing is ever refused here.
  - `quit` removes every surface, the band and the pinned cards included (`stopped`). The page stays empty. A reload or a new address brings the surfaces back.
  - Folding closes the cards that are not pinned. The pinned ones stay. The attribute `inert` then keeps the mouse and the keyboard away from them. Their buttons are hidden.
  - The next opening shows the last view again: the search or the settings. The first opening shows the search.
- An address opens the page on a view, with what this view needs. For example, `#/card/<key>/copy/<id>` opens the panel and the card.
- An address shows its view alone. It closes every other card, even pinned.
- `opacity` does nothing here. All the surfaces share one page, so they follow the slider already.
- `contentHeight` does nothing here. In one page, a surface already has the height of its content.
- A card never goes below the bottom of the page. To see a card in a window too low, make the browser window lower.
- `grabCard` and `moveCard` do nothing here. The cards have no window to move.
- The number of cards has no limit here.
- A [reference card](#reference-card-of-the-overlay) follows the same rules as any card. Only `OverlayStage` tells it apart. It draws this card with `OverlayReferenceCard`.
- The views are the same components as in the windows. They only know `sendToShell`.

### Opacity of the surfaces

`applyOverlayOpacity(percent)` of `overlayOpacity.ts` writes the CSS variable `--overlay-opacity` on the root of the page. `percent` goes from 10 to 100, like the setting [`overlayOpacity`](configuration.md#overlayopacity). The variable goes from 0.1 to 1. While the settings are not read, the opacity is 50 %.

| When | Who calls it | Opacity written |
|---|---|---|
| the page starts, then each time the saved opacity changes | `OverlayApp`, in every view | the saved one |
| the slider of the settings moves | `OverlaySettings` | the one of the slider |
| the order `opacity` comes | `receiveOrder` of `overlayOrders.ts` | the one of the order |
| the save of the opacity is refused | `OverlaySettings` | the saved one |
| the settings view closes | `OverlaySettings` | the saved one |

**The other windows.** Each window of the overlay is a page of its own. The program of the overlay passes the opacity of the slider on to the other pages:

```mermaid
sequenceDiagram
  participant Settings as Settings (panel)
  participant Overlay as Program of the overlay
  participant Pages as Band, cards, pairs, list of the copies
  Settings->>Overlay: opacity 70 (the slider moves)
  Overlay->>Pages: opacity 70
  Pages->>Pages: applyOverlayOpacity(70)
```

`told`, in `OverlaySettings`, holds the opacity that the other windows have. It starts with the saved opacity.

| Event | Message `opacity` |
|---|---|
| the settings are read | none. Each page reads them itself |
| the slider moves | the opacity of the slider |
| the slider is released | none. The other windows have this opacity already. The view saves it |
| the save is refused | the saved opacity |
| the view closes, and the saved opacity is not `told` | the saved opacity |

A page also learns from the status that another one saved the opacity. So a window that missed an order still gets the saved opacity. A window opened later gets it too:

1. The save raises the version of the settings by 1 (`settingsVersion` of the status).
2. The other pages read the status every 2 s while the game runs, every 10 s otherwise.
3. `ensureConfig` sees that this version differs from the one kept. It reads the settings again.
4. `OverlayApp` applies the new opacity.

Three places read this variable:

| Where | What takes the opacity |
|---|---|
| `OverlayTexture` | the texture of a surface, on a layer under its texts |
| the button rule of the overlay, in `textures.css` | the stone plate of a text button, on its `::before` layer |
| `--overlay-veil`, in `textures.css` | the dark background of a field, of a small grid of the view Mules, or of a button that is not chosen: a quick filter, a part of a view, a favourite list, a size, a place |

The texts, the icons and the outlines stay opaque. The gold strip is part of the texture `metal`, so it takes the opacity. The band and the head of the panel have this texture. The head of the card has no gold strip.

Some backgrounds are a gold veil. The opacity does not change them:

| Element | Veil |
|---|---|
| the chosen quick filter, the chosen part of a view, the chosen favourite list, the chosen size, the chosen place, the chosen row, a ticked line of the menu of the lists | 28 % |
| the row under the pointer, the line of this menu under the pointer or with the focus | 12 % |

A new surface of the overlay follows two rules:

1. It has no background of its own. It holds an `OverlayTexture` in an element that is positioned and isolated (`isolation: isolate`).
   - In `OverlayBand`, this element is the band itself.
   - In `OverlaySurface`, the head and the content are two such elements. Each one holds its own `OverlayTexture`.
2. The tile of the texture is written in `textures.css`.

A new field or a new flat button of the overlay takes `background: var(--overlay-veil)`. A new flat button also goes into the `:not(…)` lists of `textures.css`. The button rule of the application and the one of the overlay hold the same list.

### Build of the overlay page

`npm run build` runs two builds, one after the other, into `frontend/dist/`:

| Build | Configuration | Page |
|---|---|---|
| the application | `vite.config.ts` | `index.html` |
| the overlay | `vite.overlay.config.ts`, over `vite.config.ts` | `overlay.html` |

Both builds put the style sheets in the same two groups, `component-styles` then `global-styles` (see [Views loaded on demand](#views-loaded-on-demand)). So each page reads `style.css` after the styles of its components. Some rules of equal weight rely on this order.

A single build of the two pages would keep this order. But it would have two drawbacks:

- each page would load the styles of the components of both pages;
- the build would cut the code that both pages use into more files. The application would load one more file at its start.
