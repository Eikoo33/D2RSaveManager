# Mockup of the Transfer tab

Only this text is kept here. The pages and the pictures of the mockup are in the Git history, at the tag `1.10`. This command brings them back:

```bash
git restore --source=1.10 -- doc/design/transfer-tab-mockup ':!doc/design/transfer-tab-mockup/README.md'
```

The pages also need the folder `characters-tab-mockup`, for their fonts. Bring it back the same way.

This is the mockup of the Transfer tab in the graphic base of mockup E. The review of the tab produced it (Backlog task TASK-108). It is the model of the new layout of the Transfer tab (Backlog task TASK-119).

## What it shows

- **A refused drop**: one item is picked. The reason of the refusal is at the top of the target panel.
- **The card of a hovered favourite**: the favourite has a gold highlight. The card ends with the band of the favourite lists of the item.
- **The message of the last move**, with its "Undo" button.
- **The marks of a grid**, in two variants. No variant has a blue frame.

| Variant | Item shown | Picked item |
|---|---|---|
| A | a gold frame and a gold background | a gold line inside its tile, without the gold background. An item shown and picked has both |
| B | a gold frame and a gold background | the same mark as the item shown |

The mockup drew each variant with and without a tick on the picked items. The application has the variant B, with a tick.

## Layout

| Place | What it holds |
|---|---|
| Left and right | One owner on each side. |
| Middle | The buffer, between the two owners. |
| Bottom | The favourites, in a strip on the whole width. |

- **Choice of an owner.** Each side has three controls above its title, as in the application: the list of the active characters, the list of the mules and one button per shared stash. The control of the owner shown is gold.
- **Favourites.** The title of the strip holds the choice of the list and the button "Put in the buffer". The entries are on one row. The row scrolls sideways when the list is long.
- **Size of the cells.** The cells follow the window, between 24 and 110 px: they are as large as the height and the width of an owner allow. The space between the grids grows with them.
- **Size of the texts.** The texts grow with the window, step by step. The factor is 1 under 1800 px of width, then 1.15, 1.3, and 1.45 from 2500 px. It applies to everything that is not a grid of cells.
- **Buffer.** Its width follows the window, between 232 and 300 px, times the factor of the texts. It has the same two bands as an owner, at the same heights: its title beside the choice of the owner, and its note beside the name of the owner. The gold lines of the three windows run level.

## What is invented

The content is illustrative. The buffer, the favourites, the refused drop and the message of the last move are examples. They do not come from a save.

## Difference with the application

| Element | Mockup | Application |
|---|---|---|
| the size of the cells | from 24 to 110 px, by the width and the height | from 24 to 34 px, by the width only |
| the cube of a character | not drawn | under the personal stash |
| a shared stash | not drawn as an owner | a bar of tabs, one grid at a time |
| the card of an item | one card | a pin and a ✕ in the corner. Several pinned cards can be open |
| the card of a favourite | above the strip, on the left | above the panel, level with its tile |
| the picked items | a gold outline and a tick | the gold frame and background of variant B, and a tick |
| the message of a refused drop | a red background | a red frame, without a red background |

## Decisions

The decisions on this mockup are in the notes of Backlog task TASK-108. Backlog task TASK-119 applies them.
