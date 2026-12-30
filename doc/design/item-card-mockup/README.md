# Mockup of the item card

This mockup is the reference of the headers of the item card (Backlog task TASK-257). The user chose it among several variants.

**The item and the numbers on the pictures are examples.** They only show the layout.

## Pictures

| Picture | What it shows | Variant chosen |
|---|---|---|
| `first-band.png` | the whole card, with three variants of its first header | 1, the first column |
| `favourite-lists.png` | the block of the favourite lists, as it was, then in five variants | F1, the second column |

## What it decides

- **Header**: every block of the card has the same one. It is a plate of worn metal, closed by a gold strip at the bottom.
- **Title**: it is in the title font. The number is on the right.
- **First header**: the portrait of the class of the owner is on the left. The lines are the item, the owner, the place and the size. The archive folder has a line of its own, with the name of the folder only.
- **Name of the item**: it is in the first header and under the picture of the item.
- **Copies**: the title is "Copies". It is no longer the name of the item.
- **Favourite lists**: one line per list, behind the same gold line as the copies. A star comes first, then the name, then the number of items of the list.

One point is not on the pictures. On the Items tab of a character sheet, the card has no portrait.

## Source

The two pages of `src/` draw the pictures. They read files that are not beside them. To open a page, copy it into an empty folder with these files:

| File | Where it comes from |
|---|---|
| `style.css`, `textures.css` | `frontend/src/` |
| `assets/textures/`, `assets/fonts/` | `frontend/src/assets/` |
| `barbarian.webp` | `frontend/src/assets/classes/` |
| `it.png` | any picture of an item, for example from `frontend/src/assets/uniques/` |
