# Mockup of the blocks of the character sheet

This mockup is the reference of the framed blocks of the character sheet (Backlog task TASK-231). The user chose the variant C among three.

The values come from the reference saves. Only the frame and the background of the blocks change.

## Pictures

| Picture | What it shows |
|---|---|
| `character.png` | the Character tab |
| `mercenary.png` | the Mercenary tab |
| `skills.png` | the Skills tab |
| `quests.png` | the Quests and Waypoints tab |
| `variants.png` | the sheet before the change (top left), then the variants A, B and C |

## What it decides

- **Frame**: a block has no border. It opens with the gold strip of the header, on its top edge.
- **Background**: a dark veil lets the stone of the window show. It gets lighter towards the bottom.
- **Block inside a block**: the cards of the skills have a thin border and a darker background. They have no gold strip.
- **Title and tables**: they do not change.
- **Scope**: the character sheet only. The other screens keep their blocks.

## To correct in the code

In the Skills tab, a skill name on two lines has a flat background. It shows on the new block. It must follow the background of the block.

## Source

`src/zz-shot.html` opens a character and a tab of the built application, then lays `src/variants.css` over it. To take the pictures again, follow the section [Screenshots of the user guide](../../development/development.md#screenshots-of-the-user-guide). Copy the two files at the root of the copy of `dist/`, and `frontend/src/assets/textures/` in its folder `t/`. The parameters are `v=c`, `n=<character>` and `tab=<name of the tab>`.
