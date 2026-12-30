# Mockup of the two selected skills

Only this text is kept here. The pages and the pictures of the mockup are in the Git history, at the tag `1.10`. This command brings them back:

```bash
git restore --source=1.10 -- doc/design/selected-skills-mockup ':!doc/design/selected-skills-mockup/README.md'
```

This mockup is the reference of the Skills block of the character sheet (Backlog task TASK-220). It was one of three variants.

## What it shows

- the Character tab, with the Skills block under the equipment;
- the menu that opens on a click on a skill;
- the Mercenary tab, with the same block for the skills of the mercenary.

## What it decides

- **Block**: it is under the equipment. It holds one card for the left skill and one for the right skill.
- **Card**: the icon of the skill, its name, its level with the items, then the points invested in parentheses. The attack rating and the damage of the skill follow. With two weapons, each weapon has its own lines.
- **Skill without damage**: a short sentence replaces the values.
- **Aura**: the aura chosen as a skill is the active aura of the character. It counts in the column "With skills". The radio buttons "Active aura of the character" go away.
- **Menu**: the icons of the skills the character can use, by tree, with their levels. The skills given by the items come last. The passive skills are not in it.
- **Way back**: a link under the cards takes the skills of the game again.
