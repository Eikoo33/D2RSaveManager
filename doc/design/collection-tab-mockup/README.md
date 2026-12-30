# Mockup of the Collection tab

Only this text is kept here. The pages and the pictures of the mockup are in the Git history, at the tag `1.10`. This command brings them back:

```bash
git restore --source=1.10 -- doc/design/collection-tab-mockup ':!doc/design/collection-tab-mockup/README.md'
```

The pages also need the folder `characters-tab-mockup`, for their fonts. Bring it back the same way.

This is the mockup of the Collection tab in the graphic base of mockup E. The review of the tab produced it (Backlog task TASK-107). It is the model of the new layout of the Collection tab (Backlog task TASK-118).

## What it shows

- **The global collection, with one entry shown**: its card opens next to its tile. The tile has a gold highlight. The card lists the copies on one short line each, the owner then its place. The user drags the head of the card to move it.
- **The legend**: the row under the filters starts with the word Legend. Its small squares are samples of the tiles, not boxes to tick.
- **The dated collection**, filtered on the entries found.

## What is invented

The content is illustrative. The counts, the dates, the finds and the progress curve are examples. They do not come from a save.

## Difference with the application

| Element | Mockup | Application |
|---|---|---|
| the card of an entry | a head without a pin | a pin and a ✕ in the corner. Several pinned cards can be open |
| the copies in the card | the whole list | beyond about ten copies, the list scrolls inside the card |
| the progress | the chart and one sentence | the pace of the finds too, over a period chosen by the user |
| the last finds | five rows | as many whole rows as the window holds, 20 at most |
| the count of a group under the filter "Found" | the numbers alone | the numbers and what they count |
| the summary | one category highlighted | no category highlighted |
| the list of the collections | the collections, "Restore a backup…" and "Delete the dated collection" | also "New dated collection", and the messages about the state of the dated collection |

## Decisions

The decisions on this mockup are in the notes of Backlog task TASK-107. Backlog task TASK-118 applies them.

The mockup also drew a variant that was not kept. The card of the entry was docked at the top of the Statistics window.

## Wide screens

The page grows with the window, by the steps of the [shared base](../common/README.md#wide-screens).
