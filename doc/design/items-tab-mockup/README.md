# Mockup of the Items tab

Only this text is kept here. The pages and the pictures of the mockup are in the Git history, at the tag `1.10`. This command brings them back:

```bash
git restore --source=1.10 -- doc/design/items-tab-mockup ':!doc/design/items-tab-mockup/README.md'
```

The pages also need the folder `characters-tab-mockup`, for their fonts. Bring it back the same way.

This is the mockup of the Items tab in the graphic base of mockup E. The review of the tab produced it (Backlog task TASK-106). It is the model of the new layout of the Items tab (Backlog task TASK-117).

## What it shows

| Screen | What the mockup draws |
|---|---|
| a search with five terms | a group of copies open, and the card of one copy of a runeword on the right |
| a set item chosen | the third block of the card holds the pieces of the set, with the places of their copies |
| a copy of a unique chosen | the third block lists every copy on one short line, the owner then its place. The copy shown is gold and bold |
| the menu of the star open on a copy | one line per favourite list, ticked when the item is in it, then the field that creates a list |
| an item in ten favourite lists | the band gives the number of lists. The lists wrap under it on three lines at most, then they scroll |
| no search and no item chosen | the line "Show more" is at the bottom |

**The column of the card.** It has three blocks, each in its own frame: the description, the favourite lists of the item, then its copies or the pieces of its set.

- When the window is too low, the second and the third block give their height first and scroll. The description scrolls only after them. Each part that scrolls shows a thin gold bar.
- The column is part of the page. It has the square frames of the panels and does not move. The rounded corners are kept for the floating cards of the other tabs.

## What is invented

The rows are illustrative. The items, the owners, the counts and the properties are examples. They do not come from a save.

## Difference with the application

The mockup writes "In no list" in the card of an item that is in no favourite list. The application hides the block of the favourite lists of such an item.

Two other points differ:

| Element | Mockup | Application |
|---|---|---|
| a copy of an open group | its base, with the name of the item under it | the name of the item, with its base under it |
| the block All / Active / Archived | "Location" | "Saves" |

## Decisions

The decisions on this mockup are in the notes of Backlog task TASK-106. Backlog task TASK-117 applies them.

## Wide screens

The page grows with the window, by the steps of the [shared base](../common/README.md#wide-screens).
