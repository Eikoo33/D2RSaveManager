# Mockup of the runeword workshop

This mockup is the reference of the runeword workshop (Backlog task TASK-250). Nothing of it is built.

The workshop says which runewords can be made with the runes and the bases owned. It says what is missing for the others. A base is the item that receives the runes. Nothing is written to the saves: the runeword is made in the game.

The texts of the mockup are in French.

## Open the mockup

Open a page in a browser. The pages are clickable and load nothing from the network. They are drawn for a window 1440 px wide.

| Page | What it shows |
|---|---|
| `start.html` | the places that open the workshop |
| `workshop.html` | the runewords of the Collection tab, then the workshop. The buttons go from one to the other |
| `shared-stash.html` | the Runes tab of the shared stash, with its link |
| `messages.html` | the cases that the messages of the workshop cover |

The address can end with a state: `workshop.html?start=ready`.

| Page | State | Screenshot | What it shows |
|---|---|---|---|
| `start.html` | `base` | [start-base](shots/start-base.webp) | the menu of a base |
| `start.html` | `rune` | [start-rune](shots/start-rune.webp) | the menu of a rune |
| `start.html` | `closed` | none | the list of the items, without the menu |
| `workshop.html` | `missing` | [workshop-missing](shots/workshop-missing.webp) | the card of a missing runeword, one rune short |
| `workshop.html` | `missing-cube` | [workshop-missing-cube](shots/workshop-missing-cube.webp) | the same card, when the cube can give the rune |
| `workshop.html` | `wall` | none | the runewords of the Collection, without a card |
| `workshop.html` | `ready` | [workshop-ready](shots/workshop-ready.webp) | a runeword that can be made |
| `workshop.html` | `rune-missing` | [workshop-rune-missing](shots/workshop-rune-missing.webp) | a runeword one rune short |
| `workshop.html` | `same-rune-twice` | [workshop-same-rune-twice](shots/workshop-same-rune-twice.webp) | a runeword that asks for the same rune twice |
| `workshop.html` | `drill` | [workshop-drill](shots/workshop-drill.webp) | a base that has no socket yet |
| `workshop.html` | `bases` | [workshop-bases](shots/workshop-bases.webp) | the choice of another base |
| `shared-stash.html` | none | [shared-stash](shots/shared-stash.webp) | the link of the Runes tab |
| `messages.html` | none | [messages](shots/messages.webp) | the six cases |

## What it decides

### Where the workshop opens

| Place | What opens it |
|---|---|
| Collection tab | a sub-tab "Runeword workshop", next to the wall of the collection. It is the main entry |
| Title "Runewords" of the wall | a button "Open the workshop", after the count |
| Card of a missing runeword | a button "See in the workshop". The workshop opens on this runeword |
| Runes tab of the shared stash | a button on the right of the filter, with the number of runewords ready |
| Row of an item | a button with the icon of a rune. It opens a menu of the runewords that use the item |

- **Rows that have the button**: a rune, and a base of normal or superior quality whose sockets are empty or not made yet.
- **Rows without it**: a magic, rare or unique item, and an item with a filled socket.

### Card of a missing runeword

- A click on a missing runeword of the wall opens its card. The application opens no card for it today.
- The card has the form of the card of a found runeword: the runes, the name, two lines, then a separator.
- The two lines are the state ("Missing") and the kind of base with its number of sockets.
- Under the separator, one line says what is missing. The button comes after it.
- The card does not list the properties. The workshop shows them.
- The tiles of the wall and the card of a found runeword do not change.

### Workshop

| Place | What it holds |
|---|---|
| Left | the runes in stock. A click on a rune keeps the runewords that use it. A gold frame marks the runes of the chosen runeword |
| Middle | the runewords, with a search, a filter by kind of base and a box "Never found only" |
| Right | the chosen runeword: the message, the preview, the runes in order, the base and the actions |

The runewords are in four groups. An arrow on the left folds a group. Two buttons unfold or fold them all.

1. **Ready**: the runes and a base are there.
2. **Runes gathered**: only the base is missing, or it has no socket yet.
3. **One rune missing**: the runewords that the cube can complete come first.
4. **Further away**: two runes or more are missing.

- **Preview**: the runes are drawn on the picture of the base, without a black square. Its background is the dark metal of the band of an item card.
- **Value that varies**: its range is written in purple between square brackets, like `[25-35]`. A line under the properties explains the brackets.
- **Name of a rune**: it is orange, without a black background behind the picture.
- **Rune in order**: each line says where the rune is and how many stay after the making.
- **Same rune twice**: the runeword asks for two of them in stock.

### Choice of the base

- A button "Choose another base" replaces the list of the runewords by the bases owned.
- The word is "owned" ("possédée"). Only an owned base can be chosen.
- The bases are in three groups: ready, sockets to make, and not suitable. The last group is greyed and cannot be chosen.
- A field filters them by name or by place. A selector keeps those that one character can wear.
- The message follows the chosen base.

### Messages

| Case | Colour | What the message says |
|---|---|---|
| Everything is there | green | what to gather, what stays in place, the order of the runes |
| The base is missing | orange | the kind of base to find, with its number of sockets |
| The base has no socket yet | orange | where the base is, and what the quest of Larzuk would give |
| The cube can give the rune | orange | the recipe, and the stock for it |
| A rune is missing | red | what the cube would need |
| The same rune is asked for twice | red | how many are there out of two |

### Actions

- **To the buffer**: the button counts only what can move. A stack of the Runes tab stays in place ([RG-DEP-03](../../functional/functional-specification.md#rg-dep-03)).
- **Try on…**: it opens the [trial of an item](../try-item-mockup/README.md).
- **Favourites**: it adds the items to a favourite list.

### Icons

The buttons have the icons of the application. The rune icon and the two arrows of "Choose another base" are new.

## What the mockup leaves open

| Point | Question |
|---|---|
| Archived characters | Do their runes and their bases count? |
| Quest of Larzuk | How many sockets does it give for each base? The number shown is the maximum of the base. To check in the game tables |
| Recipes of the cube | They are written by hand. To check in the game tables |
| Runewords limited to a kind of game | Which ones are left out? |
| Values that vary | The [card of an item without a copy](../../functional/functional-specification.md#card-of-an-item-without-a-copy) has another style. Which one is common to both? |

## What is invented

The stock of runes, the bases, their places, the characters and the runewords already found are examples. No page reads a save. The tabs of the header do nothing. The buttons of `start.html` and of `shared-stash.html` that open the workshop do nothing.

The wall is simplified: its two side columns and its legend are not drawn. They do not change.

The groups, the messages and the bases offered are computed from the example data.

## Files

| File | What it holds |
|---|---|
| `start.html`, `workshop.html`, `shared-stash.html`, `messages.html` | the style, the markup and the behaviour of a page |
| `src/rules.js` | the example data and the rules shared by the pages |
| `src/runtime.js` | the small script that fills the markup with the data and runs the clicks |
| `src/shots.sh` | the script of the screenshots. Run it from WSL |
| `shots/` | the screenshots |
| `img/` | the pictures, copied from `frontend/src/assets/` and `frontend/public/` |

The fonts and the textures come from the [shared base](../common/README.md). The mockup loses them if this folder moves.
