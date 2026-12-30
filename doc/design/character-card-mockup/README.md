# Mockup of the cards and of the rows of the characters

Only this text is kept here. The pages and the pictures of the mockup are in the Git history, at the tag `1.10`. This command brings them back:

```bash
git restore --source=1.10 -- doc/design/character-card-mockup ':!doc/design/character-card-mockup/README.md'
```

This mockup is the reference of the card and of the row of a character (Backlog task TASK-236). It was one of three designs.

## What it shows

- the Characters tab without an open sheet: the cards, one of them ticked;
- the narrow list beside an open sheet: the rows, one of them ticked and another one open.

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
