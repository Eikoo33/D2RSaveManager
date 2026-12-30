# Mockup of the two selected skills

This mockup is the reference of the Skills block of the character sheet (Backlog task TASK-220). The user chose it among three variants.

**The levels and the values of the skills on the pictures are invented.** They only show the layout. The rest of the sheet comes from the reference saves.

## Pictures

| Picture | What it shows |
|---|---|
| `character.png` | the Character tab: the Skills block, under the equipment |
| `skill-menu.png` | the menu that opens on a click on a skill |
| `mercenary.png` | the Mercenary tab: the same block, with the skills of the mercenary |

## What it decides

- **Block**: it is under the equipment. It holds one card for the left skill and one for the right skill.
- **Card**: the icon of the skill, its name, its level with the items, then the points invested in parentheses. The attack rating and the damage of the skill follow. With two weapons, each weapon has its own lines.
- **Skill without damage**: a short sentence replaces the values.
- **Aura**: the aura chosen as a skill is the active aura of the character. It counts in the column "With skills". The radio buttons "Active aura of the character" go away.
- **Menu**: the icons of the skills the character can use, by tree, with their levels. The skills given by the items come last. The passive skills are not in it.
- **Way back**: a link under the cards takes the skills of the game again.

## Source

`src/zz-shot.html` draws the block over the built application. To take the pictures again, follow the section [Screenshots of the user guide](../../development/development.md#screenshots-of-the-user-guide). The page reads the icons of the skills in a folder `mock/` of the copy of `dist/`: copy `frontend/src/assets/skills/*.png` there. Its parameters are `v=b`, `n=<character>`, `tab=Mercenaire` and `pick`.
