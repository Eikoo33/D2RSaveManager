# Mockup of the Characters tab

Only this text is kept here. The pages and the pictures of the mockup are in the Git history, at the tag `1.10`. This command brings them back:

```bash
git restore --source=1.10 -- doc/design/characters-tab-mockup ':!doc/design/characters-tab-mockup/README.md'
```

This is mockup E of the Characters tab. It is the reference of the graphic base (Backlog task TASK-104) and of the new layout of the Characters tab (Backlog task TASK-105). The decisions behind it are in the notes of Backlog task TASK-34.

## What it shows

- **The tab**: a mule is open. The item card is open on an item of the personal stash.
- **The card**: it floats on the right of its grid. It is the column of blocks of the [shared base](../common/README.md#components): the owner and the place, the description, the favourite lists, the copies. The user drags its top band to move it. The item chosen has a gold highlight.
- **The tick box of a character**: it shows only while the pointer is on its row, with the keyboard focus, or once ticked.
- **The game mode locked in the settings**: the two selectors and "Switch" leave the header. The mode shown stays written, larger, with a small padlock before it.

## Difference with the application

The mockup writes "In no list" in the card of an item that is in no favourite list. The application hides the block of the favourite lists of such an item.

## What the mockup takes from the game

The mockup follows the spirit of the interfaces of Diablo II: Resurrected. The frames, the corner flourishes, the slabs and the gems are drawn for this project. No font of the game is copied.

One picture of the mockup came from the game: the gold button, shown before the gold of a character. Pictures and textures of the game may be used in the graphic base (Backlog task TASK-104).

One colour value comes from the game: the red `#ff4d4d`, used for the unmet requirements and for the Warlock class.

## Wide screens

The page grows with the window, by the steps of the [shared base](../common/README.md#wide-screens).

## Fonts

The titles are in Cinzel. The texts and the numbers are in Source Sans 3. The files and their licences are in the [shared base](../common/README.md#fonts).
