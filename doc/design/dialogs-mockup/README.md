# Mockup of the questions, the open lists and the tips

Only this text is kept here. The pages and the pictures of the mockup are in the Git history, at the tag `1.10`. This command brings them back:

```bash
git restore --source=1.10 -- doc/design/dialogs-mockup ':!doc/design/dialogs-mockup/README.md'
```

The pages also need the folder `characters-tab-mockup`, for their pictures and their fonts. Bring it back the same way.

This is the mockup of the small elements that open over a page: the window of a question, the open list of a selector and the tip of an icon button. They were drawn in the graphic base of mockup E.

## What it shows

- a confirmation whose action is dangerous: the deletion of a dated backup;
- a confirmation whose action is the main one: the restore of a character. Its button is the gold button;
- a question with a field: the name of a new archive folder;
- a warning with one button: an item move refused while the game is running;
- the open list of a selector: the sort of the characters;
- the tip of an icon button: the button that reloads the saves.

## What the mockup decides

| Element | Look |
|---|---|
| Window of a question | A small window over a dark veil. It has the square frame of the panels, like the Settings and About windows. The question is the first line, in pale gold. The explanation follows. The buttons are at the bottom right, Cancel first |
| Button of a dangerous action | A red frame and a pale red text. It has no gem |
| Open list of a selector | A floating list under its field, with rounded corners. The current choice is gold, with a tick. The row under the pointer is lit |
| Tip of an icon button | A small rounded label under the button |

The styles of these elements are in `../common/components.css`. The [shared base](../common/README.md#components) lists the components.

## What is invented

The texts of the four windows are the texts of the application. The character, the day of the backup and the page behind the windows are examples.
