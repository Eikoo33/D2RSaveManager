# Mockup of the trial of an item

This mockup is the reference of the trial of an item on a character (Backlog task TASK-249). Nothing of it is built.

The player tries items on a character without moving them. The screen says what changes, and which items stop working. Nothing is written to the saves.

The texts of the mockup are in French.

## Open the mockup

Open a page in a browser. The pages are clickable and load nothing from the network. They are drawn for a window 1440 px wide.

| Page | What it shows |
|---|---|
| `start.html` | the places where a trial starts |
| `trial.html` | the trial screen |
| `messages.html` | the cases that the messages of the trial cover |

The address can end with a state: `trial.html?start=several`.

| Page | State | Screenshot | What it shows |
|---|---|---|---|
| `start.html` | `owner` | [start-owner](shots/start-owner.webp) | the menu of an item that a character owns |
| `start.html` | `shared` | [start-shared](shots/start-shared.webp) | the menu of an item of the shared stash |
| `start.html` | `filter` | [start-filter](shots/start-filter.webp) | the menu, filtered by class |
| `start.html` | `closed` | none | the list of the items, without the menu |
| `trial.html` | `change` | [trial-change](shots/trial-change.webp) | one amulet replaced, two items that stop working |
| `trial.html` | `several` | [trial-several](shots/trial-several.webp) | an amulet and three charms changed |
| `trial.html` | `fine` | [trial-fine](shots/trial-fine.webp) | one ring replaced, every other item still works |
| `trial.html` | `two-handed` | [trial-two-handed](shots/trial-two-handed.webp) | a two-handed weapon that takes the shield off |
| `trial.html` | `empty` | [trial-empty](shots/trial-empty.webp) | no change yet |
| `messages.html` | none | [messages](shots/messages.webp) | the six cases |

## What it decides

### Where a trial starts

- **Row of an item**: a button "Try on…" comes before the buffer button and the star. Its icon is a tunic.
- **Lists that have it**: the Items tab, the items of a character sheet, the favourites and "Sort out".
- **Card of an item**: it has no such button.
- **Runes and gems**: they have no such button. A character cannot wear them.
- **Character sheet**: a button "Try items" opens the trial of this character, with no item chosen.

### Menu "Try on…"

- It opens over the list, like the menu of the favourite lists.
- It lists the played characters on two columns. A field filters them by name or by class.
- The mules are not in it. A [mule](../../functional/business-rules.md#mules) is known by its name.
- The owner of the item is not in it.
- The archived characters are not in it.
- Each character has one line that says what the trial would give.
- A click on a character opens the trial with the item in place.

### Trial screen

| Place | What it holds |
|---|---|
| Top | the name of the character, "Cancel all", "Send to the buffer" and "Leave the trial" |
| Left | the items to try, with a search and the result of each one |
| Middle | the equipment, the inventory and the Horadric Cube, laid out as on the character sheet. The messages are under them |
| Right | the statistics before, in the trial, and the difference |

- **Charms**: the charms of the inventory count. A click on a charm takes it off. The charms of the cube and of the stash do not count.
- **Item with unmet requirements**: it can be tried. It turns red and gives nothing.
- **Marks**: a red background for unmet requirements, a gold frame for a tried item, a dashed frame for an item taken off.

### Messages

They stand under the equipment and the inventory, in two parts.

1. **What you change**: the item before, the item tried, what is lost and what is gained.
2. **The items that give nothing any more**: one red block per item. It says what is missing, the cause, then what is lost.

- Each red block has a number. The same number is on the item in the equipment.
- An item can stop working because of another red item. The message then gives the number of that item.
- One green line replaces the red blocks when every other item still works.

### Icons

The buttons have the icons of the application. The tunic is new.

## What the mockup leaves open

| Point | Question |
|---|---|
| Second weapon set | How is it chosen in the trial? |
| Mercenary | Can an item be tried on the mercenary, in this task or later? |
| Item never found | Can a reference card of the Collection be tried? |

## What is invented

The equipment, the statistics and the places of the items are examples. No page reads a save. The buttons of the header, "Leave the trial" and the opening of the trial from the menu do nothing.

The menu of `start.html` holds results written by hand. The trial screen computes its own values from its example data.

## Files

| File | What it holds |
|---|---|
| `start.html`, `trial.html`, `messages.html` | the style, the markup, the example data and the behaviour of a page |
| `src/runtime.js` | the small script that fills the markup with the data and runs the clicks |
| `src/shots.sh` | the script of the screenshots. Run it from WSL |
| `shots/` | the screenshots |
| `img/` | the pictures, copied from `frontend/src/assets/` and `frontend/public/` |

The fonts and the textures come from the [shared base](../common/README.md). The mockup loses them if this folder moves.
