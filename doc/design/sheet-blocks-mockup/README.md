# Mockup of the blocks of the character sheet

Only this text is kept here. The pages and the pictures of the mockup are in the Git history, at the tag `1.10`. This command brings them back:

```bash
git restore --source=1.10 -- doc/design/sheet-blocks-mockup ':!doc/design/sheet-blocks-mockup/README.md'
```

This mockup is the reference of the framed blocks of the character sheet (Backlog task TASK-231). It is variant C of three.

## What it shows

- the Character, Mercenary, Skills, and Quests and Waypoints tabs;
- the sheet before the change, then the variants A, B and C.

Only the frame and the background of the blocks change.

## What it decides

- **Frame**: a block has no border. It opens with the gold strip of the header, on its top edge.
- **Background**: a dark veil lets the stone of the window show. It gets lighter towards the bottom.
- **Block inside a block**: the cards of the skills have a thin border and a darker background. They have no gold strip.
- **Title and tables**: they do not change.
- **Scope**: the character sheet only. The other screens keep their blocks.
