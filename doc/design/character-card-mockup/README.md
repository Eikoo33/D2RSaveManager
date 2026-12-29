# Mockup of the cards and of the rows of the characters

This mockup is the reference of the card and of the row of a character (Backlog task TASK-236). The user chose it among three designs.

The characters come from the reference saves. The interface is in French.

## Pictures

| Picture | What it shows |
|---|---|
| `cards.png` | the Characters tab without an open sheet: the cards, one of them ticked |
| `list.png` | the narrow list beside an open sheet: the rows, one of them ticked and another one open |

## What it decides

- **Portrait**: it takes the whole height of the card or of the row, and melts into worn metal. A bar in the colour of the class runs on its left edge.
- **Level**: on a card, it is in large on the bottom of the portrait.
- **Name**: it is in the display font, in the colour of the class.
- **Texts of a card**: the class with the badges beside it, then the number of items, then the date of the save.
- **Texts of a row**: two lines, the name, then the class and the level.
- **Kind of game**: a card has no "RotW" badge.
- **Width**: a card is at least 270 px wide.
- **Restore window**: the characters of a backup have the same row.

## What the application changed since

| Element | Mockup | Application |
|---|---|---|
| name of 12 characters or more | the size of the other names | smaller, so that it keeps one line |
| veil on the metal, at its left end | 10 % black | 16 % black. The red of the Warlock then has a contrast of 4.65 instead of 4.49 |
| veil under the level of a card | a gradient up to 80 % black at the bottom edge | 70 % black behind the whole level |

The values of the application are in [ui-design.md](../../technical/ui-design.md#columns-of-the-characters-tab).

## Source

`src/zz-shot.html` opens the Characters tab of the application, then lays `src/b2.css` over it. It rewrites the cards and the rows that the application had before this task. So it needs a front end built from a commit before the task.

To take the pictures again, follow the section [Screenshots of the user guide](../../development/development.md#screenshots-of-the-user-guide). Copy the two files and `frontend/src/assets/textures/metal-worn.webp` at the root of the copy of `dist/`.

| Picture | Parameters of the page |
|---|---|
| `cards.png` | `v=b2&states` |
| `list.png` | `v=b2&states&open&row=2` |
