# Mockup of the Favourites sub-tab

Only this text is kept here. The pages and the pictures of the mockup are in the Git history, at the tag `1.10`. This command brings them back:

```bash
git restore --source=1.10 -- doc/design/favourites-mockup ':!doc/design/favourites-mockup/README.md'
```

The pages also need the folder `characters-tab-mockup`, for their fonts. Bring it back the same way.

This is the mockup of the Favourites sub-tab of the Transfer tab in the graphic base of mockup E. The review of the sub-tab produced it (Backlog task TASK-126). It is the model of its new layout (Backlog task TASK-129).

## What it shows

- **A list open**: one item not found, one duplicated identifier, the card of a hovered item, and the result of "Put in the buffer". The row of the hovered item has a gold highlight. The card ends with the band of the favourite lists of the item. The feet of the panels have one height.
- **The sub-tab opened by the star of an item**: the lists of that item, a rename in progress, a search for items to add, and a removal that can be undone.

## What is invented

The rows are illustrative. The lists, their items, the owners and the messages are examples. They do not come from a save.

## Decisions

The decisions on this mockup are in the notes of Backlog task TASK-126. Backlog task TASK-129 applies them.

The mockup does not draw two things that were decided:

- The confirmation for removing an item that is not found.
- The creation of a list under the filter of an item.

The application differs from the mockup on these points:

| Point | In the application |
|---|---|
| Card of an item | It has a pin beside its ✕, like the cards of the Move sub-tab |
| Name of an item not found | It keeps its colour: only the image is dimmed |
| Row of an item not found | It has the plain border of the other rows, not a dashed one |
| Corners of an item row | They have a radius of 12 px, not 9 px |
| Row of an item, in the open list | It is 72 px high at least. Its background is lighter. The tiles of the buffer have the same one |
| Image of an item, in the open list | Its frame is taller than 40 px for an item of three rows or more, up to 60 px. The frame has straight corners |
| Row of a result, in "Add items" | It has the same background as a row of the open list |
| Image of a result, in "Add items" | Its frame is 26 px wide, not 30 px. It is taller for an item of three rows or more |
| Numbers of a list | A "·" separates them |
| Result of "Put in the buffer" | It stands between the items and the foot, and covers no item |

The [functional specification](../../functional/functional-specification.md#ef-fav-02) describes the behaviour of the sub-tab. Its look is in [ui-design.md](../../technical/ui-design.md#favourites-sub-tab).

## Wide screens

The page grows with the window, by the steps of the [shared base](../common/README.md#wide-screens).
