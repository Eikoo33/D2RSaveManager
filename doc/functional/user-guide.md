# User guide

[← Index](../../llm.md)

What D2R Save Manager does, how to install it, get started and use it, its settings and its limits, for a user of the application. The [README](../../README.md) gives a summary of it.

The screenshots show the application in English, on the reference saves of the project (`backend/testdata/saves/`).

## Contents

- [The interface at a glance](#the-interface-at-a-glance)
- [What the application does](#what-the-application-does)
- [Installation](#installation)
- [Getting started](#getting-started)
- [Usage](#usage)
- [Settings and data](#settings-and-data)
- [Troubleshooting](#troubleshooting)
- [Known limitations](#known-limitations)

## The interface at a glance

The application opens in your browser, at http://127.0.0.1:8080/.

![The Characters tab](images/user-guide/characters.png)

*The Characters tab: the locations on the left, the cards of the active characters, played characters first, then the mules.*

- **Header:**
  - the six tabs: **Characters**, **Items**, **Collection**, **Transfer**, **Backups** and **Scans**. The Collection tab carries a badge when it has new finds;
  - on the right, the game mode shown (see [Game modes](#game-modes)), its two selectors and the **Switch** button. The counters are under them: active characters, archived characters, items;
  - a **Game running** badge while Diablo II: Resurrected runs;
  - four buttons, with a word under each sign:

    | Button | What it does |
    |---|---|
    | ⟳ **Scan** | rereads the saves at once |
    | ? **Guide** | downloads this guide as a PDF |
    | ⚙ **Settings** | opens the [settings](#settings-and-data) |
    | ⓘ **About** | opens the About window |

  - under the header, a banner when needed: red when the application cannot be reached, yellow when the saves folder is missing, turquoise when a new version is published.
- **Characters tab:** two or three windows side by side:
  - on the left, the **Locations**: active characters (played characters, mules), the shared stash, and the archive folders;
  - in the middle, the cards of the characters, with the filters and the sorting;
  - a click on a card opens the sheet of the character on the right. The cards then become a narrow list, with one row per character. ✕ closes the sheet and brings the cards back.
- **Items tab:** the **Search** window on the left, with its filters, and the results on the right. The card of the item you click is at the right of the rows.
- **Collection tab:** what you have found among the uniques, set items, runes and runewords of the game. The collections are on the left, the wall of every entry in the middle, the statistics on the right (see [Collection](#collection)).
- **Transfer tab:** three sub-tabs:
  - **Move**: two owners side by side, the move buffer between them, the favourites under them;
  - **Favourites**: your favourite lists of items;
  - **Sort out**: the copies that take up room for nothing, and the upgrades for what you wear (see [Sort out](#sort-out)).
- **Backups tab:** one screen with four windows: the state of the backups, **Restore**, **History** and **Settings**.
- **Scans tab:** the state of the scans and their history on the left, their settings on the right.
- **Size:** the windows fill the height of the browser window. Each list scrolls inside its own window. On a large window, the whole interface is enlarged.
- **Messages:** a short message at the bottom right tells the result of an action. It leaves by itself after a few seconds. A few messages stay until you close them with ✕.
- **Escape key:** each press closes the next thing, in this order:
  1. the window open over the page, or an open menu;
  2. the text of the search field you are in. The field empties. Nothing closes;
  3. in a sheet, all the item cards at once, even pinned, with the detail of a value that you opened with a click;
  4. the sheet of the character. The cards of the characters come back.

  The sheet of a backup is itself a window. Its filter, its item cards and the detail of a value go before this window.

  In the **Items** tab, Escape closes the card of the selected item. In the **Transfer** and **Collection** tabs, it closes one card at a time. The card you used last closes first.

  Escape never closes the sheet of a shared stash.

### New version

When a newer version of the application is published on GitHub, a turquoise banner under the header says so when the page opens. It also gives the version you have.

- **Download** opens its release page, where the installer is.
- **Ignore this version** closes the banner. It stays closed for that version, and comes back for the next one.
- A dot stays on the **About** button while a newer version exists, even when you ignored it.

The check needs internet access. Without it, the page shows neither the banner nor the dot. A development (beta) version never checks.

![The new version banner](images/user-guide/new-version.png)

*The turquoise banner of a new version, under the header.*

**The About window** gives the version of the application and tells whether it is the latest one. Its links are in two groups:

- **Help:** this guide, and the page to report a problem or ask a question;
- **Sources and licenses:** the licence, the third-party components, the GitHub repository and its releases.

## What the application does

The full, numbered list of requirements is in the [functional specification](functional-specification.md); the rules behind them are in [business-rules.md](business-rules.md). How the numbers of the character sheet are computed is in [calculation-engine.md](calculation-engine.md).

**Characters**
- **Cards:** class portrait with the level on it, name in the colour of the class, class, Mule, the red banner of a hardcore character (and **Dead** when it died), Ladder, number of items, date last played. A character whose name is also in another folder carries an orange **⧉ 2 copies** badge, on its card and its sheet. Hover it to see the other folders.
- **Row of a character beside an open sheet:** its portrait and its name. Its class and its level are under the name. Three signs warn you: ☠ a dead hardcore character, ⚠ a save read only in part, ⧉ a name that is also in another folder.
- **Filters and sorting:** filter by name and by class, sort by name, level or date last played. **Free space** finds the mules where an item of a given size still fits.
- **Header of the sheet:** the name, the class, the level, and the gold carried (**Character**) and stored (**Personal stash**). An archived character has the mark **Archived in** with its folder, and the button **Back to active characters**. The date of the save is under the header. Hover it to see the files of the character.
- **Character sheet in tabs:** a line on each tab says what a click does.

  | Tab | What it shows |
  |---|---|
  | **Overview** | every item at once: the equipment of the character and of its mercenary, the inventory, the cube and the personal stash. A summary of the key values is under the grids. The sheet opens on it |
  | **Character** | its level and experience, its equipment, the skills of its two buttons and its statistics |
  | **Mercenary** | its card, its equipment, its skills, its statistics and its auras. No tab without a mercenary |
  | **Skills** | the skill trees. Not for a mule |
  | **Quests and Waypoints** | the quests or the waypoints. Not for a mule |
  | **Items** | the list of the items, grouped by location: equipment, mercenary, inventory, belt, cube, stash, corpse, golem |

- **Bar of the Overview tab:** the list **Archive to…**, which moves the character to a folder (**Move to…** for an archived character), and a filter. The items that do not match the filter are dimmed.
- **Weapon set:** a choice **I** / **II** at the right of the Overview, Character and Skills tabs. The Mercenary tab has it too when an aura can act on the mercenary. These tabs share the choice. **I** and **II** are the two weapon tabs of the game. You can choose set **II** even when it is empty. The sheet then shows the values of the character with bare hands. Each character opens on the set it had in hand at the last save.
- **Sheet of a mule:** it draws no equipment, and has no choice of weapon set. The equipment of a mule is only in the list of the **Items** tab.
- **In-game layout:** the inventory (10 × 4) and the personal stash (10 × 10). The Horadric Cube is right below the inventory, when the character owns one and is not a mule. Each item is shown at its real size and position. A **Legend** line above the layout explains the marks of the items.
  - **Red background:** as in the game, it marks an item its wearer cannot use. The level, the strength or the dexterity of the wearer is too low, or the item is for another class. Such an item gives nothing to the statistics.
  - Removing an item that gave strength can make another one turn red.
- **Summary of the Overview tab:** the key values of the character, under the inventory and the personal stash. A mule has none.
  - It shows the life, the mana, the defense and the resistances in Hell. A negative resistance is red. A resistance at its maximum is gold.
  - It shows the skill of each mouse button, with its level. The attack rating and the damage follow when the skill has them.
  - It shows the attack speed, the cast rate, the run/walk speed and the chance of magic items that the items give.
  - The values are those of the **Character** tab. They follow the weapon set, the auras and the skills that you choose.
- **Item card:** on the Overview, Character and Mercenary tabs, a click on an item opens its card over the sheet, beside the grid or the equipment of the item.
  - Drag the card by its header to move it.
  - The buttons of the header fold it, pin it or close it. A folded card only keeps the picture, the name and the type of the item.
  - The next item you click replaces the card, unless it is pinned. So several cards can stay open, 10 at most. When an eleventh card opens, the oldest one closes, even pinned.
  - A click outside the cards closes those that are not pinned. Escape closes them all, even pinned.
- **Items tab of the sheet:** the list, with a line between the rows. Each row gives the place of the item, its status icons, the buffer button and the star of the favourite lists. A click on a row shows the card of the item in a column at the right of the list. This card cannot be moved. It shows no portrait, because the sheet already shows the character. ✕ or Escape closes it. The arrows ↑ and ↓ go from row to row. The filter keeps only the items that match.
- **Side window:** the Mercenary, Skills and Quests and Waypoints tabs show a summary or a detail in a window at the right of the tab. When the sheet is narrow, this window goes under the tab. Scroll down the sheet to see it. The Skills tab needs the most width, so its window is the first to go under.
- **Statistics of the character**, in three blocks:

  | Block | What it shows |
  |---|---|
  | **Statistics** | the attributes, life, mana and stamina, in two columns (**Base** and **With items**), the remaining points, then the defense, the attack rating and the damage |
  | **Resistances** | each resistance for Normal, Nightmare and Hell: its value with the items, then its base in brackets |
  | **Advanced statistics** | the lines of the Advanced Stats screen of the game: the speeds, the magic and gold find, the damage reductions and the rest. The application adds some lines and leaves out others (see **Advanced statistics** below) |

  - **Items counted:** those of the weapon set displayed, with their set bonuses, runewords and socketed items.
  - **Values with the skills:** they count the items, the passive skills of the character, the auras you choose and the skills you choose as active. **Choice of the auras** and **Active skills**, below, explain these two choices. Natural Resistance, Iron Skin and the mastery of the weapon are passive skills. A block shows these values only when a skill or an aura changes one of them. The words **With skills** mark them:

    | Block | Where the values with the skills are |
    |---|---|
    | **Statistics** | in a third column |
    | **Resistances** | in a row under each resistance that a skill or an aura changes |
    | **Advanced statistics** | under the title **With skills**: the lines that a skill or an aura changes or adds |

    The detail of such a value names each skill that counts, with its level. For example: "Levitation Mastery (level 5)". For an active aura, it also tells where the aura comes from. For example: "Might (level 18, mercenary)".
  - **Choice of the auras:** it is under the statistics of the **Character** and **Mercenary** tabs. It shows only when an aura can change a value.

    - The list **Other auras** holds the auras of the items, of the mercenary and of the items of the mercenary.
    - Each tab lists only the auras that have an effect there. For example, the Holy Shock of a character does nothing for its mercenary. So the **Mercenary** tab does not list it.
    - The active aura of the character is not in this list. It is the aura on its right button (see **Skills of the two buttons** below).
    - At the start, all the auras are ticked. Untick those that must not count.
    - The values change as soon as you change the choice.
    - The choice is the same in both tabs and for both weapon sets. Your browser remembers it for each character.
    - Each line tells where the aura comes from and who carries it. For an item, it also gives its place on the equipment. For example: "Fanaticism · lvl 1 (weapon set II) · Mania (Valhara, right hand)".
    - The level of an aura is blue when an item gives it.
    - The line gives the level of the aura with the weapon set displayed. It names this set when the other set gives another level or does not give the aura.
    - A weapon can give an aura with its own weapon set only. Display this set to see the aura in the list. It keeps its tick when you display the other set.
    - Four auras of a Paladin give a smaller bonus when they are not active: Blessed Aim, Resist Fire, Resist Cold and Resist Lightning.
      - The Paladin needs at least one point in the aura.
      - The bonus counts without any choice. When the aura is active, its full effect replaces the bonus.
      - The bonus is for the Paladin only, not for his mercenary.
      - In the detail of a value, its line says that it is a passive bonus. It gives the points invested in the aura, without the items. For example: "Blessed Aim, passive bonus (20 base points)".
  - **Active skills:** some skills last after you cast them, such as Battle Orders, Fade or Holy Shield. Your save does not tell which ones are active. Choose them in the list **Active skills**, under the auras.

    - The list holds the skills that your character can cast on itself. They come from its points or from its items. The list leaves out the skills that change no value of the sheet.
    - The list can change with the weapon set. Holy Shield needs a shield. Frenzy needs a melee weapon in each hand. The hexes of a Warlock need a weapon.
    - At the start, no skill is active.
    - The values **With skills** change as soon as you choose a skill. So do the values of the block **Skills**.
    - Most skills count with both weapon sets, because they stay active when you change weapons in the game. Holy Shield, Frenzy and the hexes of a Warlock count only with a set that holds what they need. The level of a skill is the highest one that your two sets give. The line names the set of this level when the sheet shows the other set. For example: "Battle Orders · lvl 6 (weapon set II)".
    - Some items cast a skill by themselves, such as Fortitude with Chilling Armor. Other items hold charges of a skill. The list holds these skills too. Choose one to see your values while it lasts.
    - When a skill comes from an item, the line names the item and what triggers the skill. Its level is the one written on the item. For example: "Chilling Armor · lvl 15 · Fortitude, 20% when struck". Your character can have the same skill itself. The list then shows two lines, each with its own level. Pick the one to count.
    - Most skills have a checkbox. You can tick several of them.
    - Some skills cannot be active together, such as Fade and Burst of Speed. A frame groups them. The heading of this one is **Shadow disciplines: only one at a time**. Pick one skill of the frame, or **None**.
    - The two shapes of a Druid are in such a frame. Feral Rage is under Werewolf, and Maul is under Werebear. Tick one of these two skills, and the application picks its shape too. Pick another shape or **None**, and the skill loses its tick. A Druid with only one shape has a checkbox for it.
    - The **Mercenary** tab has the list **Active skills of the character**. It holds the skills that also help your mercenary: Shout, Battle Orders and Battle Command. Your choice is the same in both tabs.
    - The items of your mercenary can cast skills too, such as Treachery with Fade and Venom. The **Mercenary** tab then has a second list, **Active skills of the mercenary**. It leaves out the charges, because a mercenary does not use them. Your choice there changes only the values of the mercenary. The link **Back to the skills of the game** does not change this choice.
    - Your browser remembers your choices for each character.
  - **Skills of the two buttons:** the block **Skills** is under the equipment of the **Character** tab. It has one card for the left button and one for the right button. At the start, they hold the skills of your save.

    | Part of a card | What it shows |
    |---|---|
    | the top | the skill, its level, then the points you invested, in brackets |
    | the values | the attack rating and the damage of the skill |
    | a sentence above the values | for Smite, whether Holy Shield counts. For a skill that a Druid can use in both shapes, the shape that counts |
    | a sentence under the values | the skill needs another weapon or a shield, it has no damage to show, or it is the active aura. On a card **Aura**, it says that the damage is around the character |

    - Click a skill to choose another one. The menu shows the skills that this button accepts, by tree. The skills that only your items give come last.
    - The level is blue when items raise it. Battle Command raises it too when you tick it in **Active skills**. The levels in the menu do not count Battle Command.
    - With two weapons, each weapon has its own values.
    - A spell has one line per type of damage. Some spells show their damage per second.
    - Click an underlined value to see where it comes from.
    - An aura on the right button is the active aura of the character. It counts in the values **With skills** of the character and of its mercenary.
    - A Druid can use some skills both as a werewolf and as a werebear. Pick the shape in **Active skills**. Without a shape, the values are those of the werewolf.
    - Smite counts the damage of Holy Shield when you tick it in **Active skills**. A sentence on the card tells whether it counts.
    - An item can give an aura that hurts the enemies around your character, such as the Holy Shock of Dream. A card **Aura** then comes after those of the two buttons. It shows the level and the damage of the aura. The maximum is for the closest enemies. To remove the card, untick the aura in **Other auras**. Sanctuary changes no other value of the sheet, so it has no checkbox there. Its card always shows.
    - Each weapon set has its own two skills.
    - Your browser remembers your choices for each character.
    - **Back to the skills of the game** forgets the skills you chose, for both weapon sets. It also makes all the **Active skills** inactive. It shows only after you changed a skill or chose an active skill. It does not change your choice of the auras.
    - Your choices change neither the game nor your save.
  - **Values in town:** the sheet gives the values outside town. In town, the game leaves out some auras. Untick them to see the values in town:

    | Values in town | Auras to untick |
    |---|---|
    | of the character | all the auras of the mercenary, those of its items included |
    | of the mercenary | its own aura only |

    For the mercenary, the auras of its items still count in town.

  - **Colours of a value:** the damage has its own colours (see **Damage** below). The other values have these:

    | Colour | When |
    |---|---|
    | blue | the items, the skills or the auras raise the value |
    | red | the items or the skills lower the value |
    | gold | a resistance is at its maximum |

  - **Detail of a value:** an underlined value has a detail. Hover it to see where it comes from, item by item. Click it to keep the detail open. A click on an item name in it then opens the card of the item.
  - **Colours of the detail**, the same in the Skills tab:

    | Colour | What it marks |
    |---|---|
    | green | the own set bonus of an item |
    | the game's gold | the bonus of a whole set |
    | dark blue | a charm |
    | orange | the Hellfire Torch |
    | yellow | Annihilus |

- **Defense, attack rating and damage:** these lines are at the end of the **Statistics** block. They follow the weapon set displayed. The game shows two lines of attack rating and two of damage. The application shows one of each with one weapon or bare hands.
  - **Two weapons:** a character can hold a weapon in each hand and use both. Each weapon then has its own attack rating and its own damage, under its name. So the block shows two lines of attack rating and two lines of damage. The right hand comes first. A click on the name opens the card of the weapon.
  - **Exchange the two weapons:** the hand of a weapon changes some values (see **Advanced statistics** below). The button **⇄** shows what the exchange would give. It is beside the weapon of the right hand.
    - The two weapons change places on the screen. They have a dashed outline. The values of the **Character** tab are computed again.
    - This is a simulation. **Your saves are not modified**. A message under the equipment says so. The weapons keep their places in the game.
    - The sign of the button stays yellow while the simulation is on. Click it again to put the weapons back.
    - Each weapon set has its own simulation. The other tabs keep the real values. The simulation ends when you close the sheet.
    - The button only shows with two weapons that the character can use.
- **Advanced statistics:** each line is written as in the game. It gives the total of the items counted (see **Items counted** above). Hover a line to see which items give it.
  - **Two weapons:** some statistics of the weapons count for the right hand only. They are the attack speed, the life stolen, the mana stolen and the other lines that act on the hits. The right hand is on the left of the equipment, because the character faces you. The other statistics of the two weapons add up, such as the cast rate. The block shows the chances to cast a spell of both weapons. The two swords of a mercenary follow the same rule.
  - **Critical strike and pierce:** a passive skill can give such a chance. The group **Passive skills**, at the end of this block, then shows it first. The line counts the skills and the items together. Click the line to see where the chance comes from.
    - **Several rolls:** a critical strike can have several chances, one after the other. The next one only counts when the first one fails. Example: Critical Strike gives 63%. The items give 33% of Deadly Strike. It counts for the rest only, so it adds 12%. The total is 75%.
    - **Two weapons:** each weapon counts its own mastery, its own Deadly Strike and its own pierce. When the chances of the two weapons differ, or come from two masteries, each weapon has its own line. The right hand comes first.
    - **Thrown weapons:** Throwing Mastery gives a line of its own, with the words "thrown weapons".
    - **Lines of the items:** Deadly Strike and Piercing Attack then leave the lines of the items, so that they show once only. Deadly Strike stays there beside a line for thrown weapons alone, because it also counts in melee.
  - **Passive skills:** the last group of this block, for a character only. After these chances, it gives the passive skills whose effect no other value shows, such as Dodge. Each row gives the skill, its level with the items and its effect. Example: "Dodge (level 7)", then "42% chance". A skill that needs a type of weapon shows only when the character holds this weapon. Example: Claw Mastery needs a claw. So the group can change with the weapon set.
  - **Lines without a number:** some lines have no number, such as "Monster Fire Immunity is Sundered". Their detail only names the items.
  - **Lines left out:** a statistic whose total is 0 has no line. The lines that change with the time of day in the game are left out too. No item gives them, so you miss nothing.
  - **Lines added:** the application adds the auras, the chances to cast a spell and the "Reanimate as" lines of the items. The game does not show them on its Advanced Stats screen. The effect of these auras counts only in the values with the skills.
- **Statistics of the mercenary:** the same, without vitality, energy, mana, stamina nor points. Its values with the skills count the auras you choose. They also count the Shout, the Battle Orders and the Battle Command of your character when you tick them. For a Barbarian with two swords, they also count Iron Skin.
  - **Two swords:** a Barbarian can hold two swords. When it can use both, each sword has its own attack rating and its own damage, under its name, as for a character with two weapons.
- **Skills of the mercenary:** the block **Skills** is under the equipment of the **Mercenary** tab.
  - The card **Attack** shows one attack skill, with its attack rating and its damage. At the start, it is the first skill that deals damage. Click it to choose another one.
  - The card **Aura** shows the aura of the mercenary, when it has one. This aura is always active. There is nothing to choose.
  - The number in brackets is the level of the skill without the items of the mercenary.
  - Your browser remembers the skill you chose. **Back to the default skill** forgets it. It shows only when you chose another skill.
  - The auras of the character depend on its weapon set. So the values of the mercenary follow the weapon set you choose for the character.
- **Damage:** the total of every type, for the character and for the mercenary. It has the same colour as in the game. The first line that applies gives the colour, whatever the size of each element:

  | The damage has | Colour |
  |---|---|
  | poison | green |
  | cold | blue |
  | lightning | yellow |
  | fire | red |
  | physical damage only | the usual colour of the text |

  - **Dragon Talon and Dragon Flight:** their damage is physical only, but it has the colour of the normal attack. The game does the same.
  - **Enchant:** tick it in **Active skills**, and the damage of the character with the skills turns red, whatever its other elements. The damage of the skills that hit with the weapon turns red too. The damage of the spells and of the auras keeps its colour.
  - **Magic damage of the items:** it is not counted. In the game, it only counts for a skill that deals magic damage.
  - **Detail of the damage:** the minimum and the maximum of each type, in the colour of the type. The poison also gives its duration. The item names of this detail are not links. Under each type come, in this order:
    1. The items that give it.
    2. For a character, the line "% to Fire Skill Damage". It shows when items raise the damage of the element, with a bonus such as "+10% to Fire Skill Damage". The other elements and the poison have the same kind of line.
    3. In a value with the skills, Fire Mastery or Lightning Mastery, under its element.
    4. In a value with the skills, the auras you choose. Each aura shows its level and where it comes from. For example: "Might (level 18, mercenary)".

    The physical damage has more lines. They come in this order:
    1. **Base**: the damage of the bare hands, or the mercenary's own damage.
    2. The items. The line of a weapon holds its base damage and its enhanced damage.
    3. **Strength**, then **Dexterity**.
    4. **Enhanced damage**: that of the items other than the weapon.
    5. In a value with the skills, the mastery of the weapon, then the auras you choose.

    The lines of a type add up exactly to its damage ([rule](calculation-engine.md#whole-points-of-the-parts)).
- **Mercenary card:** its name, its kind, its act and the difficulty it was hired in (Desert Mercenary · Act 2 · Hell). Under them come the icon and the name of its variant (Holy Freeze, Prayer…), with the level of that skill. This level is blue when its items raise it. Hover it to see the calculation. The card also gives the level of the mercenary, with an experience bar towards the next one. A **Dead** badge shows when the mercenary must be resurrected.
- **Auras of the mercenary:** the side window lists the auras its items give (Infinity's Conviction, Insight's Meditation…), each with its level and the items that give it. The levels of a same aura from several items add up. A click on an item name shows its card. A click on the icon of an aura shows its detail under the list: type, level and composition. **Close** closes the detail.
- **Skills:** the **Skills** tab draws the three skill trees of the class as in the game. Each skill is at its place, with its name under its icon and arrows from its prerequisites. An arrow is grey when the skill it leads to has no point invested.
  - **Level of a skill**, in a square on the corner of its icon, for the weapon set displayed:

    | Look | Meaning |
    |---|---|
    | normal square | the points invested |
    | **blue** square | raised by items: + all skills, + class skills, + a tree, + a skill |
    | dashed square, icon half-dimmed | given only by items, without any point invested |
    | no square, skill dimmed | no level |

  - **Hover a level** to see how it is made up: the points invested, then each item. The bubble closes when the pointer leaves the level.
  - **Summary:** the side window gives the points invested per tree and the skill bonuses of the items, each with its item.
  - **Detail:** a click on a skill shows it in the side window: its type (element), its required level, its prerequisites, its level with each weapon set and the composition of the level. **Summary** goes back to the summary, and so does a second click on the skill.
  - **Item names:** in the summary and in the detail, a click on an item name opens the item in the **Items** tab.
  - **Skills from items:** the skills that items give outside the class (Teleport of Enigma…) are in a block below the trees, each with its icon, level and name. The block shows only those that have a level with the weapon set displayed. An aura given by an item (Fanaticism of a weapon…) is there too, at its level, marked **Aura** under its name.
  - **Languages:** the texts that come from the game (skill, tree and item names, element, bonuses) follow the item language. The labels of the summary and of the detail follow the interface language.
- **Quests and waypoints:** the **Quests and Waypoints** tab shows one of the two at a time. The buttons **Quests** and **Waypoints** switch them, and give the number done out of the total. Each act has its block, with three columns, Normal, Nightmare and Hell. What is done is dimmed, what is left stands out.

  | Mark | Quest | Waypoint |
  |---|---|---|
  | ✔ | completed | activated |
  | ◐ | started | |
  | ○ | not started | not activated |
  | ★ | a reward still to collect: Charsi's imbue, Larzuk's socket, Anya's personalization, the scroll of resistance | |

  - **Summary:** the side window lists the rewards to collect and the unfinished quests of each difficulty, with the legend of the marks below.
  - **Detail:** a click on a quest shows what it gives and its state in each difficulty. **Summary** goes back to the summary.
  - The state is read from the save: confirm a reward in the game before relying on it.
- **Mules:** a character whose name matches a configurable pattern (`^(Mule|Toto)` by default) is a mule. It is listed separately. The Overview of its sheet shows its free space above the layout: the free cells, and how many items of each size (1×1 to 2×4) still fit. Hover a size to see where, outlined in green.


![The sheet of a character](images/user-guide/character-sheet.png)

*The **Character** tab of a sheet: under the header (class, level, gold) and the tabs, the level and experience of the character. Then come the legend of the colours, its equipment and the skills of its two buttons. Its statistics follow: base, with its items and with its skills. They end with the defense, then the attack rating and the damage of each of its two weapons. Under them is the block **Active skills**. Here, Shout, Battle Orders and Battle Command are ticked. The column **With skills** counts them. The last two skills, Blaze and Venom, come from items. The resistances for the three difficulties and the advanced statistics are below. The skills raise the four resistances of this Barbarian, so each one has a row **With skills**.*

![The exchange of the two weapons](images/user-guide/weapon-exchange.png)

*The simulation of the exchange. The sign of the button **⇄** is yellow, and the two weapons have a dashed outline. The message under the equipment says that the saves are not modified. Phase Blade is now in the right hand, so its values come first.*

![The detail of a statistic](images/user-guide/stat-sources.png)

*In the **Character** tab, a click on an underlined value shows where it comes from, and keeps the detail open. Here, the stamina with the skills: the base, each item, then the passive skill Increased Stamina with its level.*

![The menu of the skills](images/user-guide/selected-skills.png)

*The block **Skills** of a Paladin. The menu of the right button is open: its skills by tree, with their level. Concentration is on this button, so it is the active aura. It raises the damage of Blessed Hammer, the skill of the left button.*

![The mercenary of a character](images/user-guide/mercenary-sheet.png)

*The **Mercenary** tab: the card of the mercenary, its equipment, the cards **Attack** and **Aura** of its skills, then its statistics. Under them are the other auras and the active skills of the character.*

![The active skills of a mercenary](images/user-guide/mercenary-skills.png)

*The block **Active skills of the mercenary**, for the mercenary of a sorceress. Its armor, Treachery, can cast Fade and Venom. Both are ticked. Venom raises the damage **With skills**. Fade raises the resistances. In Hell, the fire resistance goes from 27 to 75, its maximum.*

![The choice of the auras](images/user-guide/aura-choice.png)

*The choice of the auras, under the statistics of the **Character** tab. Three auras can count for this Amazon. Her second weapon set gives Fanaticism. This aura is not in the list, because the sheet shows the first set. Might is the aura of her mercenary. Concentration comes from an item of the mercenary. The damage with the skills counts the last two. Under the auras are the active skills that her items cast. Burst of Speed and Fade are in a group, because only one of them can be active.*

![The layout of a character](images/user-guide/character-layout.png)

*The **Overview** tab: the equipment of the character and of its mercenary, then the layout as in the game: inventory, Horadric Cube and personal stash. Under them is the summary of the key values. Clicking an item opens its card over the sheet, here the card of Flame Rift. Eikar lacks the dexterity and the strength that the staff and the boots require. They are on a red background and give nothing, as in the game. The helm and the belt are in favourite lists: they carry a small gold ★ in their bottom right corner.*

![The skills of a character](images/user-guide/skills-summary.png)

*The **Skills** tab: the three trees of a sorceress. A golden line separates them. The level of each skill is on the corner of its icon, blue when items raise it. The sheet is narrow here, so the side window is under the trees. It gives the points invested per tree and the skill bonuses of her items. Each bonus names its item, with a link to it.*

![The bubble of a skill level](images/user-guide/skill-level-bubble.png)

*Hovering the level of **Fire Arrow**, with weapon set I: the bubble gives the 20 points invested (**Base**), then each item that raises the level. Highlord's Wrath gives +1, and so does each of the four Fletcher's Grand Charms. The total is 25.*

![The detail of a skill](images/user-guide/skills.png)

*Clicking **Nova** shows its detail in the side window: 16 points invested, raised to 24 with weapon set I. The composition names what raises it: Tal Rasha's Adjudication, the set bonus of Tal Rasha's Lidless Eye, Spirit, and the bonus of the five pieces of the set.*

![The quests of a character](images/user-guide/quests.png)

*The **Quests and Waypoints** tab, on the quests: one block per act, for the three difficulties. Charsi's imbue is still to collect in Normal and Nightmare (★). Clicking **Tools of the Trade** shows its detail in the side window, above the legend.*

![The Items tab of a character sheet](images/user-guide/sheet-items.png)

*The **Items** tab of a sheet: the items in groups, here the equipment then the inventory, with a line between the rows. Each row gives the status icons of the item with their words, its place, the buffer button and the star of the favourite lists.*

![The sheet of a mule](images/user-guide/mule-space.png)

*The sheet of a mule: its free cells, and how many items of each size still fit.*

**Shared stash**
- **Opening it:** a click on **Shared stash**, in the locations, opens the sheet of the shared stash of the game mode shown. The sheet has no ✕: choose another location to leave it.
- **Header:** the number of tabs and of items, the gold, and the date of the last change.
- **Tabs of the sheet**, each with its number of items:

  | Tab | What it shows |
  |---|---|
  | **Overview** | the grids of all the tabs of the stash together, numbered as in the game, each with its number of free cells |
  | **Items** | the list of the items, one group per tab of the stash, with the card of the chosen item at the right |
  | **Runes** (El to Zod), **Gems**, **Materials** | the stacks of the materials tab of Reign of the Warlock, each with its quantity |

- **Filter:** in the Overview tab, it dims the items that do not match, and a sentence says which tabs of the stash hold the items found. In the other tabs, only the items found stay in the list.
- **Item card:** in the Overview tab, a click on an item opens a floating card, as on the sheet of a character.


![The sheet of a shared stash](images/user-guide/stash-sheet.png)

*The sheet of a shared stash: its header, its tabs, with the Runes, Gems and Materials tabs of Reign of the Warlock.*

![The Runes tab of a shared stash](images/user-guide/stash-runes.png)

*The **Runes** tab of the sheet: one tile per rune, from El to Zod, with its quantity. The line beside the filter gives the number of types and the total.*

**Items**
- **Index:** every item of every save, active and archived characters, mercenaries and shared stashes included.
- **Miscellaneous items:** potions, tomes, scrolls, keys, arrows and bolts, throwing potions, ears and quest items. By default, they are neither listed, searched nor counted.
  - The Horadric Cube, the keys of Terror, Hate and Destruction, the organs, essences and the other uber materials stay listed.
  - The layouts still draw them with their image: in the grids, on the equipment for a quiver, in the shared stash tabs. Select one to see its card. You can move it like any item, with one limit: while these items are hidden, they go neither to a shared stash nor into the buffer.
  - The setting **Show miscellaneous items in the item lists** of ⚙ Settings lists them like any item. They then also go to a shared stash and into the buffer.
  - The layouts do not show the belt: its items are only in the lists.
- **Description as in the game:**
  - name, base type and tier;
  - defence, durability, quantity, and the requirements as the game computes them: class, dexterity, strength and level (on a character's sheet, in red when the character or its mercenary does not meet them);
  - properties, with the bonuses of the gems, runes and jewels in its sockets added as in the game (a Harlequin Crest at 50 % magic find with a Perfect Topaz shows 74 %), and set bonuses;
  - socketed items, ethereal, sockets;
  - runes of a runeword;
  - inventory size.
- **Real images:**
  - runes, gems, materials, weapons, armour, charms, rings, amulets and jewels, in the variant the game gave each copy;
  - own image of the uniques and set items that have one;
  - otherwise, a pictogram tinted by quality.
- **Full-text search** with filters (saves, quality, type, ethereal, in the move buffer, sockets, owner) and sorting. Copies of the same unique or set item are grouped on one row. So are the copies of a runeword made in the same kind of base: weapon, body armour, helm or shield.
- **Full export of the inventory** from the Items tab, as CSV files (in a zip), JSON or an Excel workbook: every item of every character and stash, archived ones included, sorted into sheets by type.
- **Status icons in the lists:** ethereal, sockets, resistances, damage, speeds, life, mana, gold and magic find… They let you compare charms and jewellery without opening their card. Each icon shows its number. Its meaning is written beside it when the row is wide enough, and always shows when you hover it. These words are in the item language.
- **Card of an item:** its header shows the portrait of the owner. Beside it are the name of the item, its owner, its location and its size in the inventory. An archived owner also has the name of the archive folder. For an item of the shared stash, a chest replaces the portrait. The description comes under the header. The favourite lists that hold the item come next. The last part shows its copies, its rolls or its set. When the item has several of them, each one has its tab: **Copies**, **Rolls** and **Set**. When the item has only one, there is no tab. Its box shows directly. The tab you choose stays open for the next item that has it. In the **Transfer** tab, the card shows the rolls only. It shows neither the copies nor the set.
- **Rolls:** some values of a unique, of a set item or of a runeword are not fixed. The game picks each one in a range. The box **Rolls** of the card lists them. A bar shows where each value stands. A full bar is the best value. The value and its range are beside the bar. Two words can take the place of the bar:
  - **out of range**: the value is outside the current range of the game. The value and the range stay beside the word;
  - **missing**: the item does not have the property. Only the range is beside the word.
- **Sets, uniques and runewords:** two parts of the card concern them. In both, a mule has the badge **Mule** after its name.
  - **Set**, for a set item, lists every item of the set and who owns it.
  - **Copies** lists the copies of the item, and where they are:
    - for a unique, all its copies;
    - for a set item, all its copies, when you own it several times;
    - for a runeword, all its copies made in the same kind of base. A Phoenix made in a shield lists the other Phoenix shields. It does not list a Phoenix made in a weapon.
- **Navigation:** the underlined name of a character or of a stash is a link. It opens the sheet on the item concerned.


![The Items tab](images/user-guide/items.png)

*The Items tab: every item of every save, the filters on the left and the status icons in the rows. At the end of the row of an item, the buffer button and the star of the favourite lists. The row of a group has neither, and a stack of runes or gems has no buffer button. The star is gold when the item is in a list. Aldur's Stony Gaze is in one: a small ★ also follows its name. The group of Andariel's Visage shows ★×2, because both copies are in a list. The menu of the lists is open on the star of Aldur's Stony Gaze.*

**Moving items**
- **Between characters and shared stashes**, or inside one save (inventory, personal stash, cube, equipment, mercenary, normal stash tabs): the item leaves its place and appears at its destination, unchanged; it is never copied.
- **Three ways:**
  - pick items and use **Move to…**, which previews where they will land;
  - drag and drop in the **Transfer** tab, two owners side by side;
  - use the **move buffer**, which keeps items aside to drop them later.
- **Undo:** after a drop in the Transfer tab, the message of the move has an **Undo** button for 10 seconds, or until another message arrives.
- **Runes, gems and other compact items stay in their save:** runes, gems and skulls, drinkable potions, elixirs, scrolls of town portal and identify, most quest items of the acts (Horadric Scroll, Khalim's organs…) and ears, which the game saves without an identifier, move only inside their own character (inventory, personal stash, cube, equipment) or between the tabs of their shared stash, and never go into the buffer. A rune or a gem in a socket moves with its item.
- **Duplicated items:** every other item keeps the identifier the game gave it, wherever it moves. When several items share one identifier (a duplicated item), each carries an orange **⧉** mark, on its row, its tile, its buffer tile and the banner of its group of copies; it still moves like any item.
- **Safeguards:**
  - a move is refused while the game is running. It cannot be forced;
  - each rewritten save has a safety copy (`.bak`). A move is all or nothing;
  - the warnings are checked before anything is written: class, level, strength, dexterity;
  - so are the game's rules: free room, equipment slots, one Annihilus / Torch / Gheed's per inventory…
  - a refusal always says its reason.

**Favourite lists**
- **Named lists of items:** keep the items you care about in lists of your own ("Magic find", "For Ilda"…), to find them again or to gather them in the move buffer in one click.
- **A list follows its items:** an entry is a precise item, found again wherever it is moved. Each scan updates where it is. An item no longer in the saves stays in its list, marked **Not found**, with the last place it was seen in.
- **Everywhere an item is listed:**
  - a small gold ★, on its image in the layouts and after its name in the rows;
  - a star button at the end of each item row;
  - **Add to a list…** in the selection bar;
  - a box on the item card, which names its lists;
  - the Favourites panel of the Transfer tab.

**Sort out**
- **Not as good or the same:** you may own the same unique, set item or runeword several times. The application finds the copies that you do not need. You keep another one, as good or better.
- **Upgrades:** it also finds the stored copies that are better than the one a character or a mercenary wears.
- **Two cards side by side:** they show the two copies and highlight the lines that differ.
- **Nothing moves by itself:** you choose what to do with each copy.

**Collection**
- **Everything there is to find:** the **Collection** tab follows what you have found among every unique, set item, rune and runeword of the game (the "Holy Grail"), one global collection per game mode.
- **Started by itself:** the global collection of a game mode starts at the first scan that finds saves of that mode. It takes over what the game's Chronicle and your saves already hold.
- **Kept up to date by the scans:** a scan records each item it sees for the first time, with its date. An item found stays found, even when it is no longer in the saves. The tab carries a badge with the number of new finds.
- **Dated collections:** a dated collection counts only what you find after its start. When it is complete at 100 %, it becomes a trophy. A new one can then start.
- **A wall and statistics:** every entry by its picture, found in colour and missing greyed, sorted by category, type and tier; the percentage found, the last finds and the progress over time. A click on a found entry says where its copies are.

**Archiving**
- **Archive folders:** these are the subfolders of the saves folder. The game does not see the characters they contain.
- **Moving:** by drag and drop or through the "Move to…" menu. All the files of a character move together.
- **Safeguards:**
  - refused while the game is running, with an option to force;
  - no file is ever overwritten;
  - every check is made before the first move;
  - rollback to the initial state on error.

**Backups and scans**
- **Dated backups, one folder per game mode (`YYYYMMDD-ROTW`, `YYYYMMDD-EXPANSION`, with `-HC` for hardcore):** at startup, while playing, daily at a fixed time or on demand. Only new or modified files are copied. A character keeps a single copy in the backup of the day, the most recent one: when you archive it or give it back to the game, its older copy in the other folder is removed from the backup of the day. Each game mode keeps its 10 most recent dated backups (the number can be changed, 0 keeps them all): the older ones are deleted. After the backup, a commit and push of the saves folder are possible if it is a git repository.
- **Scans:** at startup, every 10 minutes (configurable) and continuously while the game is running. A saved game shows up within 2 to 4 seconds, and the interface reloads by itself.
- **Restore from a backup:** browse a dated backup, open the sheet of one of its characters, read-only, and restore it. The current character of that name is not deleted but set aside in the data folder of the application.
- **Backup folders at hand:** open the backup folder, or the folder of one dated backup, in the Windows Explorer; delete a dated backup you no longer need, which goes to the Windows Recycle Bin.
- **History:** backups and scans each have their own history, viewable in the interface.
- **Collections kept with the backups:** each backup also copies the collection, the dated collection and the trophies of a game mode, when there is something to keep. The backup of a collection can be put back from the Collection tab.
- **Export and import of the data:** the settings, the collections, the dated collections, the trophies, the favourite lists and the histories go into one zip file, from ⚙ Settings. The file can be imported on this computer or on another one.

**Languages**
- **Two independent settings, in French or English:** the interface language and the item language, both English by default. Item texts come from the game's language files.

## Installation

### Windows: the installer

Download `D2RSaveManager-setup-<version>.exe` from the [releases page](https://github.com/Eikoo33/D2RSaveManager/releases) and run it. It installs the application for your Windows account, without administrator rights.

- **Installation folder:** you choose it. The installer proposes `%LOCALAPPDATA%\Programs\D2R Save Manager`, or the folder of the installed version.
- **Update:** when a version is already installed, the installer says which one and where before doing anything. It stops the running application first.
  - **OK** uninstalls that version, then installs the new one. If you picked another folder, the old one is deleted too.
  - **Cancel** stops the installation without touching anything.
- **Your data:** the settings, histories and logs are kept, in the [data folder](#data-folder-of-the-installation) you choose.
- **Game mode:** at the first installation, the **Game mode** page asks which [game mode](#game-modes) the application shows at its first start: Reign of the Warlock or Expansion, softcore or hardcore. An update does not change the mode you use.
- **Git:** it is not included. To commit and push the saves after a backup, install [Git for Windows](https://git-scm.com/download/win), with `git` on the `PATH`. Everything else works without it.
- **Start:** the application starts when you log on to Windows, with an icon in the notification area. The Start menu shortcut opens the interface.
- **Version 0.17 or older:** it is a separate application for Windows. The installer neither removes it nor takes over its settings.

To build the installer yourself, run `installer/windows/build.sh`. Details: [windows-installer.md](../installation/windows-installer.md).

#### Data folder of the installation

The installer asks, on its **Data folder** page, where the application keeps its data: settings, histories, logs, favourite lists and the characters set aside by a restore (see [Settings and data](#settings-and-data)). The page is shown at each installation, updates included.

- **Folder proposed:** the data folder already in use, or `%USERPROFILE%\.d2r-save-manager` at the first installation. Keep it unless you want your data elsewhere, on another drive for example.
- **Folders the installer refuses**, with a message that tells why:
  - a path without its drive letter;
  - the root of a drive (`D:\`) or of a network share: choose a sub-folder;
  - the game saves folder, or a folder inside it;
  - the installation folder, or a folder inside it;
  - a folder that cannot be written to;
  - a folder that already holds files but is not a data folder of the application: choose an empty folder, a new folder or an existing data folder.

**Changing the data folder.** Run the installer again and choose another folder on the **Data folder** page. If the folder in use holds data, the installer asks whether to move them:

| Answer | What happens |
|---|---|
| **Yes** | your data are moved to the new folder, then the old folder is deleted |
| **No** | the old folder is left as it is, and the application starts in the new folder |
| **Cancel** | you are back on the **Data folder** page |

- **The new folder already holds data.** The settings of the two folders are merged: those of the old folder win, and the settings only the new folder has are kept. For the other files of the same name (a history, a favourite list, a log…), the installer lists them and asks once for all: **Yes** replaces them with those of the old folder, **No** keeps those of the new folder.
- **Nothing is lost if the move fails.** Each file is copied and checked before the old folder is deleted. If a file cannot be moved, a message names it, the old folder stays as it was and the application keeps using it.
- **The old folder could not be deleted entirely.** A message says so: your data are in the new folder, and what is left of the old one can be deleted by hand.

#### Uninstalling

Uninstall D2R Save Manager from the Windows settings. The uninstaller stops the application, then asks whether to also delete the application data, naming their folder:

| Answer | What happens |
|---|---|
| **No** (default) | the data folder is kept; a later installation proposes it again and finds your settings, histories and favourite lists |
| **Yes** | the data folder is deleted, with the characters set aside by a restore |

The uninstaller only removes the application and, on **Yes**, the data folder: your saves stay where they are.

### From source

Requirements, on Windows: the Rust toolchain (rustup; the version is pinned in `backend/rust-toolchain.toml`), Visual Studio Build Tools (C++), and **Node.js 20+**.

```bat
start.cmd
```
or, from WSL, `./start.sh`. The script builds what is missing or out of date (the Rust release build, the front-end dependencies and `npm run build`), then starts the server in the console on your real data, on port 8080. Variables: `D2R_SAVES_DIR` (saves folder), `D2R_PORT`, `REBUILD=1` (rebuild the front end); extra arguments are passed to the server. `node_modules` is specific to the system that installed it: if you switch between `start.cmd` and `start.sh`, delete it first.

Then open http://127.0.0.1:8080/. The backend serves the interface and the API on a single port, listening on `127.0.0.1` only, shows an icon in the notification area and stops with Ctrl+C or Quit in the icon menu. `d2r-save-manager.exe`, built alongside, is the same program without a console, for the launch at logon. A second launch only opens the interface of the running one.

## Getting started

1. **Saves folder.** It is found automatically (`%USERPROFILE%\Saved Games\Diablo II Resurrected`). Otherwise, choose it in ⚙ Settings.
2. **Languages.** Also in ⚙ Settings: interface language and item language. Search uses the item language: search for `"all resistances"` in English, `"toutes les résistances"` in French.
3. **Mules.** If your mules are named neither "Mule…" nor "Toto…", adjust the mule pattern in ⚙ Settings. An empty pattern turns the separation off.
4. **Miscellaneous items.** Potions, tomes, scrolls, keys, arrows, bolts, throwing potions, ears and quest items are hidden from the item lists and the search, and only drawn in the layouts. To list them, tick "Show miscellaneous items in the item lists" in ⚙ Settings.
5. **Backups.** In the **Settings** window of the **Backups** tab, tick **Back up the saves automatically** and choose a backup folder **outside** the saves folder. Then click **Save**.

![The Settings window](images/user-guide/settings.png)

*The ⚙ Settings window, General tab: saves folder, interface and item languages, mule pattern, miscellaneous items, lock of the game mode, dated collections, log level. The Log tab shows the [log](#logs). The Data tab [exports and imports the data](#exporting-and-importing-the-data).*

## Usage

### Game modes

The game keeps its characters apart, by kind of game (Expansion, Reign of the Warlock) and by softcore or hardcore: four game modes, which never meet. The application does the same and shows one mode at a time.

Each character is described with the rules of its kind of game, so the same item can show a different required level in the Expansion and in Reign of the Warlock.

Classic, the game without its expansions, is not supported: the application exists to pass items between characters, and the game gives Classic no way to do it (no shared stash). Classic characters are ignored.

1. Read the mode shown in the header, written in full: for example **Reign of the Warlock · Softcore**.
2. To see another mode, choose the kind of game and **Softcore** or **Hardcore** in the two selectors under it.
3. Press **Switch**. Every tab then shows that mode: characters, shared stash, items, search, transfer, buffer, favourite lists, copies to sort out.

| What | Rule |
|---|---|
| at the first start | the application shows the mode chosen in the installer, Reign of the Warlock softcore when none was chosen |
| a mode without saves | it can be chosen and stays shown, with empty tabs, until you switch |
| characters and shared stash | only those of the mode shown are listed, searched and counted |
| moving items | never between two modes: such a move is refused, and the reason names both modes |
| dead hardcore character | no item leaves it nor enters it |
| buffer and favourite lists | each mode has its own; switching loses nothing |
| backups | each mode has its own dated folder, `YYYYMMDD-ROTW`, `YYYYMMDD-ROTW-HC`, `YYYYMMDD-EXPANSION` or `YYYYMMDD-EXPANSION-HC`; every backup fills the folder of each mode that has something to back up |
| restores | only the backups of the mode shown are offered |
| archiving | it covers every mode |
| archive folder | its count is that of the mode shown; a folder that only holds saves of other modes cannot be deleted |

- **Locking the mode:** if you only play one mode, tick **Lock the game mode** in ⚙ Settings. The selectors and **Switch** leave the header. The mode shown stays written, after a small padlock. Untick it to switch again.
- **Hardcore characters** carry a small red banner with a skull in the corner of their card and of their sheet, as in the game.

### Searching for an item

| Example | Meaning |
|---|---|
| `harlequin` | items with a word starting with "harlequin" |
| `fire resist` | both terms (AND) |
| `ber\|jah` | either one (OR), without spaces around `\|` |
| `ring -magic` | excludes "magic" |
| `"faster run/walk"` | exact phrase |
| `sockets` | items with sockets, whatever their number |
| `2 sockets` | items with exactly 2 sockets, filled or empty |
| `"2 sockets\|3 sockets"` | items with exactly 2 or exactly 3 sockets |

Every search ignores the accents and the capitals:
- this search, in the Items tab;
- **Add items**, in the favourite lists of the Transfer tab;
- the search field of the **Sort out** sub-tab;
- the filter of the characters;
- the filter of the sheet of a character or of the shared stash;
- **Find by name** in the Collection tab.

In all of them, you can type `oeil` or `œil`. Both find "Œil". It is the same for `ae` and `æ`.

In the French names of the game, the apostrophe is nearly always curly, as in "L’Œil d’Etlich". You can type the straight one of your keyboard: `l'oeil` finds this name. You can also type a space in its place: `l oeil` finds it too.

Search covers:
- the name, base type and quality;
- the properties, set bonuses included;
- the sockets, in English and in French;
- socketed items;
- the owner, its location, its class and its archive folder.

The words of the sockets are:
- in English: `socket`, `sockets` and `socketed`;
- in French: `serti`, `châsse`, `châsses`, `emplacement` and `emplacements`.

Type the number of sockets before the word. For two numbers, write the word after each one. Then put quotes around the whole.

The search field is at the top of the **Search** window. Under it, the buttons of examples replace the text of the field.

**Filters.** They are under the search field.

- **Saves** keeps all the items, or those of the active or archived characters.
- **Quality** and **Type** give the number of items of each value. A value without item stays in its place, dimmed. A second click on a value removes it.
- When the **Charms** type is selected, a row of sub-filters separates small, large and grand charms.
- **Options** holds **Ethereal only**, **In the buffer only**, the minimum number of sockets and the owner.
- The active filters are written above the results. ✕ removes one of them. **Reset filters** removes them all, the searched text included.

**Results.**

- The line above the rows gives the number of items and of rows, and the sorting: name, quality, owner or required level. A name that starts with "Œ" is among the names in "O".
- The next rows load by themselves when you scroll near the end of the list. The line under the rows gives the number of rows shown. **Show more** gives the number that remains. It also loads the next rows, for example after an error.
- **Copies:** a click on a group of copies opens it, a second click closes it. Each copy then shows the lines of its description that differ from the other copies.
- **Card:** a click on a row shows the card of the item, in a column at the right of the rows. ✕ or Escape closes it. In a narrow window, an open card takes the place of the status icons of the rows.
- **Keyboard:** ↑ and ↓ go from row to row. When they reach a group of copies, the group opens and they go through its copies. It closes when they leave it. A group that you opened with a click stays open.

![A search](images/user-guide/item-search.png)

*A search for "harlequin": the five copies of the unique are grouped on one row. The header of the card shows the portrait of the owner. It also gives the item, its owner, its location and its size in the inventory. The description follows. The box **Favourite lists** names the two lists that hold the item: For Valhara and Magic find. The box **Copies** lists where each copy is.*

### Exporting the inventory

The button **Full export** is in the Items tab, at the bottom of the **Search** window. It downloads the whole inventory, whatever the search and the filters. Choose CSV (a zip with one file per sheet), JSON or Excel (`.xlsx`). The items are sorted into sheets: uniques, sets, runewords, rares, tempered, crafted, magic, normal, charms, then runes, gems and materials. Each row gives the name, quality, base type, category, owner, folder, location, levels, defense, sockets and properties of an item. The miscellaneous items hidden from the lists (see ⚙ Settings) are left out. Once listed, they are exported with the materials. The potions and the throwing potions are never exported.

![The Full export menu](images/user-guide/export.png)

***Full export** offers the three formats.*

### Moving items

**Picking items.** In the list of a character sheet or of the shared stash sheet (its **Items** tab), the box of a row appears when you hover it. **Ctrl+click** on a row ticks it too. In the **Move** sub-tab of the Transfer tab, a click on an item picks it: it gets a gold frame and a tick. The selection bar gives the number of items picked, with **Unselect all**, **Move to…** and **Add to a list…**.

**The Move to… window** moves the items picked.

1. Choose the owner and the place: inventory, personal stash, cube, equipment, mercenary or a stash tab.
2. The window draws the destination, with the arriving items outlined in cyan. Drag an arriving item to another cell or slot, or an item already there to make room. Click the tile of an item to leave it out.
3. Click **Move**. Every item that has no warning moves. The others stay in place, with their reason.

**Transfer tab.** Its **Move** sub-tab shows two owners, with the move buffer between them.

- **Choosing the owners:** each side has a list of the characters, a list of the mules and the button of the shared stash. The application remembers the two owners of each game mode.
- **Free room:** above the grids of a character, the free cells and how many items of each size still fit. Hover a size to see where.
- **Weapon set:** a choice **I** / **II**, beside the title of the equipment of a character. It opens on the set the character had in hand at the last save. A weapon dropped in a hand goes to the set displayed. You can display set **II** even when it is empty. You can then drop a first weapon there.
- **Shared stash:** it opens on **Overview**, with all its tabs together. A click on a tab shows this tab alone. An item dragged over a tab opens it too.
- **Moving:** drag an item onto a cell or a slot. The cells it would take are outlined in white, in red when it does not fit.
- **Undo:** the message of the move has an **Undo** button for 10 seconds. The button goes sooner when another message arrives, or when you change the game mode. It puts the item back in its place. Only the last move can be undone. The undo is refused when the game runs, or when another item has taken the place. There is no **Undo** after **Move to…**, nor for a hidden miscellaneous item taken out of a shared stash.
- **Refusal:** the item stays where it was. The reason is written at the top of the window of the owner that refused, and **refused here** stands beside the title of the grid. The message stays until you close it with ✕, drop another item, or choose another owner on that side. When the game is running, the reason comes in an alert window instead.
- **Item card:** hover an item to open its card. The card floats over the windows, beside the grid of the item. For an item of the Favourites panel, it opens above the panel. So the other items stay in reach. You can move it, fold it, pin it and close it, as on the sheet of a character. It does not list the other copies of the item. It closes by itself 0.5 second after the mouse leaves the item and the card. It stays open while the keyboard focus is on the item or in the card. It also closes when you drag an item. A pinned card stays open. In a low window, the card may not have enough room. Its header then hides the portrait, the owner and the place, so that you can still read the item. They come back when there is room.
- **Moving to the other side:** pick items of one owner only. A button then shows **Move to** and the name of the other owner. It opens **Move to…** on that other owner.

**Buffer.** It keeps items aside to drop them later.

- **Putting an item in it:** the buffer button at the end of the row of an item puts it in the buffer, or takes it out. In the Transfer tab, you can also drop an item on the buffer.
- **Putting several items in it at once:** two buttons do it. **Put in the buffer** is for a [favourite list](#favourite-lists). **Put all in the buffer** is for the copies of the [Sort out](#sort-out) sub-tab.
- **The item stays in its save** until you drag it from the buffer onto a grid.
- **Taking out:** ✕ takes an item out of the buffer. **Empty the buffer** takes them all out, after a confirmation.
- Runes, gems, potions and the other compact items have no buffer button: they only move inside their own save.
- **In the buffer only**, in the options of the Items tab, lists what the buffer holds.

**What stops a move.**

- **Game modes:** an item only moves between saves of the same game mode (see [Game modes](#game-modes)).
- **Rules and warnings:** a move refused by the game's rules is not made. Nor is a move with a warning (class, level, strength, dexterity). The reason is shown.
- **Game running:** quit the game before moving items.

![The Move to window](images/user-guide/move-to.png)

***Move to…** with two items of Eikar toward the personal stash of Ilda: the arriving items are outlined in cyan, and can still be dragged to another cell.*

![The Transfer tab](images/user-guide/transfer.png)

*The **Move** sub-tab of the Transfer tab: Eikar on the left, the mule MuleItemV on the right, and three items in the buffer between them. Magefist is picked: the selection bar is at the top. The Favourites panel, at the bottom, is open on the list "For Ilda", with the owner and the place of each item under its name. Two of its items are ticked for the buffer. The card of the hovered favourite floats over the windows, with the box of its lists and the box of its rolls. The items in a favourite list carry a small gold ★ on their image.*

![The Undo button after a move](images/user-guide/transfer-undo.png)

*After a drop in the **Move** sub-tab: Goblin Toe went from the personal stash of Lydia to the personal stash of Valhara. The message of the move, at the bottom right, has its **Undo** button.*

### Favourite lists

A favourite list is a named list of items. It can hold the items you are collecting for a character, or the runewords you want to keep together. Each entry is a precise item. The list finds it again wherever you move it. So a list helps you find items and gather them for a move.

**The Favourites sub-tab** of the Transfer tab has three windows.

- **Favourite lists**, on the left: each list with its number of items, and the number not found if any.
  - A click opens a list.
  - ✎ renames a list: Enter renames it, Escape or a click elsewhere cancels.
  - The bin deletes a list, after a confirmation. Its items stay in their saves.
  - To create a list, type its name under **New list**, then click **Create**.
- **The open list**, in the middle: its items, in the order they were added.
  - Each item gives the owner and the place of each of its copies: "Ilda · Personal stash", "Eikar · Equipment — Head". An archived owner is followed by its folder. A click on the line opens the sheet of the owner on the item.
  - The buffer button puts the item in the buffer, or takes it out.
  - A click elsewhere on the row ticks the item, to put it in the buffer (see below).
  - ✕ removes the item from the list. The message has an **Undo** button for a few seconds.
- **Add items**, on the right: type a name or a property (same search syntax as the Items tab).
  - A click on a result, or on its button **Add**, adds the item to the open list.
  - A result already in the open list is marked **✓ Already in the list**. An item can be in as many lists as you like: open another list to add it there too.
  - Runes, gems and the other compact items cannot be added: their results are disabled.

Hover an item or a result to open its card beside its row. The card floats, as in the **Move** sub-tab.

**The star of a row.** Each item row has a star at its end, on the sheets and in the Items tab. It is gold when the item is in at least one list, hollow otherwise. Hover a gold star to see the lists. A click on the star opens a menu:

- one box per list: tick a list to add the item to it, untick it to take the item out;
- a field and **Create**, which creates a list with the item in it;
- **Manage the lists**, which opens the Favourites sub-tab on the lists that hold the item. At the top of the window of the lists, a box then shows the name and the picture of this item. The button **Show every list** is above the box. It brings the other lists back.

**Adding several items.** **Add to a list…**, in the selection bar (sheets and Transfer tab), adds every picked item to the list chosen, or to a new one. A message says what was added and what was skipped.

**Where the favourites show.**

- **Box "Favourite lists"** on the card of an item: it comes right after the description. Its header gives the number of lists that hold the item. Each list has its own line. This line has a gold ★, the name of the list and its number of items. A click on a name opens that list in the Favourites sub-tab.
- **Gold ★ on an item:** an item in at least one list also carries a small gold ★. In the layouts of the sheets and of the Transfer tab, it is in the bottom right corner of the image. In the rows, it is after the name and the buffer mark. The row of a group of copies shows **★×N**, the number of copies in a list. Hover it to see the lists.
- **Favourites panel**, at the bottom of the **Move** sub-tab: ▸ opens it. It shows the items of the list you choose, each with the owner and the place of its first copy.

**Putting favourites in the buffer.** You choose the items, in the Favourites sub-tab or in the Favourites panel.

1. Click each item to put in the buffer. A ticked item turns gold, with a small tick.
2. Click **Put in the buffer**. The button gives the number of ticked items.

About the ticks:

- A second click unticks an item.
- **Select all** ticks every item found. **Unselect all** unticks everything.
- An item not found cannot be ticked.
- The ticks stay when you fold the panel.

What happens then:

- The items go after what the buffer already holds. Everything is unticked.
- A message names the items put in, those already there, and those not found. In the Favourites sub-tab, it stays until you close it, and its button **Open Move** shows the Move sub-tab.
- Then drag the items from the buffer onto a grid as usual.
- The list itself does not change.
- Nothing is written to the saves, so it works while the game is running.

**What to know about the lists.**

- **Always up to date:** each scan updates the name, quality and image of the items of the lists, and where each one is. A scan runs at start-up, at the scan interval, continuously while the game runs, or with ⟳. So a list always knows where its items are, even when you move them in the game.
- **Not found:** an item that a scan no longer finds stays in its list. It keeps its name, and its image is dimmed. You may have dropped or destroyed it in the game, or deleted its character. It can also be a miscellaneous item that the settings hide.
  - Its row gives the last place a scan saw it in: **Not found — last seen: Eikar · Inventory**. It says just **Not found** if no scan ever found it.
  - Only **Remove from the list** removes it, after a confirmation that this cannot be undone.
  - An item moved outside the application is found at the next scan.
- **Duplicated items:** when several items share one game identifier, the entry shows all of them (`×2`). The buffer takes the first one, and the row says so.
- **Not in a list:** runes, gems, potions and the other compact items (their star is disabled), and the miscellaneous items while they are hidden from the lists.
- **List names:** each list is a file of the data folder, so its name follows the rules of a Windows file name: up to 80 characters, none of `< > : " / \ | ? *`, no dot at the start or the end, not a name Windows keeps (`CON`, `NUL`, `COM1`…); two lists cannot have the same name, case ignored.

![The Favourites sub-tab](images/user-guide/favourites.png)

*The **Favourites** sub-tab: three lists on the left, the list "Magic find" open in the middle. Goblin Toe is found twice: it is a duplicated item. The Meat Scraper is no longer in the saves. It was last seen in the inventory of MuleItemVI. On the right, a search for "harlequin": **Add** adds a result to Magic find. Eikar's Harlequin Crest is already in it, so it is marked "✓ Already in the list". Two items are ticked, and the button **Put in the buffer** gives their number. The card of the hovered Harlequin Crest of shared stash tab 5 floats beside its row.*

### Sort out

You may own the same item several times. Each copy takes up room. The **Sort out** sub-tab of the Transfer tab helps you choose which copies to keep.

A **spare copy** is a copy that you do not need. You keep another copy of the same item. The copy you keep is as good or better on every value.

The sub-tab looks at every character, mule and shared stash of the game mode shown. It looks in the archive folders too.

**Nothing moves nor disappears by itself.** The application only shows the copies. You decide what to do with them.

**Which copies are compared.** Only the uniques, the set items and the runewords are compared. Two copies are compared only when they are alike:

- they have the same base;
- they have the same number of sockets;
- they are both ethereal, or neither is;
- they differ only by their variable values. For example, two Hellfire Torches of different classes are not compared.

**Which copies are never spare.**

| Copy | Why |
|---|---|
| an item worn by a character that is not a mule, or by its mercenary, on either weapon set | it is in use |
| a charm in the inventory of a character that is not a mule | it is in use |
| a copy that is better than the other one on at least one value | you would lose that value |
| a copy shown in the other window, **Upgrades** | you may want to wear it |
| a copy with a rune, a gem or a jewel in a socket | it is worth more than its own values |
| an item that is not identified | its values are not known yet |
| a unique used by a quest, like the Horadric Staff | you need it for the quest |
| an item on a corpse or on the mouse pointer | it is not stored |

The runes of a runeword do not count as runes in a socket.

What a mule or its mercenary wears counts as stored. So it can be spare. It takes no cell.

An old copy of a character in an archive folder holds the same items as the character itself. Such an item counts once.

**Searching.** Type in the field above the two windows. Both windows then show only the items found. The search is the one of the [Items tab](#searching-for-an-item). It looks at the copy of the row, not at the one it is compared with. Empty the field to see every row again.

**The two windows.**

- **Upgrades**, on the left: the stored copies that are better than the copy worn by a character or a mercenary.
  - What a mule wears does not count as worn here.
  - Each copy is better on at least one value and worse on none. When several copies are better, only the best ones are shown.
  - The sockets do not count here. So look at what the worn item has in its sockets before you change it.
- **Not as good or the same**, on the right: the spare copies. The title gives the number of cells to free. It counts only the cells of the rows shown.

**A row.**

- It gives the name of the copy, its owner and its place. A click on an owner opens the owner on the item.
- Under them, two lines compare the copy with the other one: **Worn** and **This one** on the left, **This one** and **Kept** on the right. They show only the values that differ. The worse copy is in amber. The better one is in green. Two equal copies have one line, with **same values**.
- A spare copy also gives the cells it takes in a grid.
- The buffer button puts the copy in the buffer, or takes it out.

**The two cards.** Hover a row to open the cards of its two copies, side by side. A band above each card names its copy:

| Window | Card in amber | Card in green |
|---|---|---|
| **Upgrades** | **Worn** | **This one**, better |
| **Not as good or the same** | **This one**, not as good | **Kept**, the best one |
| **Not as good or the same**, when the values are equal | **This one**, the same | **Kept**, same values |

- The lines that differ are highlighted. Each one gives the gap between the two copies: **▼ 5** on the amber card, **▲ 5** on the green one.
- The same lines face each other on both cards.
- Each card gives the owner and the place of its copy. The favourite lists and the rolls of the copy are under it.
- The two cards act as one. They move, fold, close and are pinned together.
- In a narrow window, one card is under the other.

**Freeing the cells.**

1. Click **Put all in the buffer**, under the right window. Every spare copy goes into the move buffer.
   - With a search, only the rows shown go into the buffer. The button gives their number, for example **Put these 12 in the buffer**. For one row, it says **Put 1 copy in the buffer**.
   - To take only some copies, use the buffer button of their rows.
2. Read the result above the button. It gives the number of items put in the buffer, and the number of those already there. It also names the items left out, with the reason. It stays until you close it with ✕ or use the button again.
3. Open the **Move** sub-tab and choose an owner, for example a mule. Drag the items from the buffer onto its grids. Their old cells are then free.

The first two steps write nothing to the saves. So they work while the game is running. Quit the game before the third one.

![The Sort out sub-tab](images/user-guide/spare-copies.png)

*The **Sort out** sub-tab, with a Demon Limb of Mule-OneHand hovered. Its two cards are open. The amber card is the copy of the row. The green card is the copy to keep, in the personal stash of Valhara. Three lines differ. The largest gap is on the enhanced damage, 181% against 216%. On the left, Valhara stores an Andariel's Visage that is better than the one worn by the mercenary of Ilda. On the right, the Dwarf Star has the same values as the one that Picsou wears.*

### Collection

The **Collection** tab follows what you have found among everything the game can drop or make: its uniques, set items, runes and runewords. Each game mode has its own global collection. The tab shows the one of the game mode shown (see [Game modes](#game-modes)). Each game mode can also have a [dated collection](#dated-collections), which counts only what you find after its start.

The tab has three windows: **Collections** on the left, the wall in the middle, under the name of the collection shown, and **Statistics** on the right.

| Game mode | Uniques | Set items | Runes | Runewords |
|---|---|---|---|---|
| Reign of the Warlock | 409 | 135 | 33 | 99 |
| Expansion | 385 | 127 | 33 | 94 |

The uniques that are quest items (the Horadric Staff, Khalim's Will…) are left out.

Each game mode only counts what exists in it:

- the uniques, set items and runewords added with Reign of the Warlock are not in the collections of the Expansion;
- the six original sunder charms (Cold Rupture, Flame Rift…) count in the Expansion only, and their latent and renewed versions in Reign of the Warlock only.

#### The global collection

You never start the global collection. It starts by itself at the first scan that finds saves of the game mode. That scan takes over what exists:

1. In Reign of the Warlock, it reads the game's Chronicle. Each find of the Chronicle keeps its date and what dropped it.
2. It then reads everything your characters, their mercenaries, your archives and your shared stash hold. What only they hold is marked **found before** and dated the day of the start.

- **Before any save of the mode is found,** the tab says how much there is to find, and that the collection will start by itself.
- **The global collection is never reset.** It keeps its finds and their dates.
- **Nothing of the start is new:** the finds of the start never count in the badge of new finds.

#### What counts as a find

- **After each scan** (at start-up, at the scan interval, continuously while the game runs, or ⟳), every item of the catalogue seen for the first time is recorded, with the date of the scan. Items worn by a mercenary, kept by a mule or an archived character, and items set in sockets count too.
- **In Reign of the Warlock,** the game's Chronicle is read at each scan: a find it holds takes its date and what dropped it (a monster, a chest…).
- **A find is never removed:** an item stays found, even when it is no longer in your saves.
- **A rune must be picked up:** a rune made in the Horadric Cube from lower runes is not a find. The application compares the runes of two scans: a rune that appears while the runes just below it are gone, in the number the cube needs (3 El for an Eld, 2 Ist for a Gul), was made in the cube. It stays missing on the wall until you pick one up. The runes your saves hold when the global collection starts all count.
- **While a save cannot be read,** no rune is recorded: the next scan that reads every save decides.
- **Every game mode is followed:** each scan records the finds of every game mode whose collection is started, whichever mode is shown. A find made in another mode is dated the scan that saw it, and shows as new when you switch to that mode.
- **No save is written:** the collection only reads your saves.

#### The wall

The wall, in the middle window, shows every entry by its picture, with its name: found entries in colour, missing ones greyed. A runeword is shown by its runes, side by side in the order they go into the item.

- **Sorted as in the game:**
  - four categories: **Uniques**, **Set items**, **Runes** and **Runewords**;
  - the uniques in three families, **Weapons**, **Armor**, and **Jewelry and charms**, then by type (axes, wands… helms, body armor… and the class items apart: Amazon, Sorceress, Barbarian, Necromancer…), then by tier: Normal, Exceptional, Elite;
  - the set items by set.
- **Counts:** each heading gives its entries found, its number of entries and the percentage: **Wands 7 / 10 (70%)**. The numbers are green when everything is found.
- **Folding:** a click on a heading folds or unfolds its group. **Expand all** and **Collapse all** unfold or fold everything at once. The application remembers what is folded.
- **Filter:** under **Show**, choose **All**, **Missing**, **Found** or **No longer owned**. Each button gives its number of entries. The counts of the headings follow the filter: with **Missing**, a heading counts its missing entries, **3 / 10 missing (30%)**.
- **Find by name:** the wall keeps only the entries whose name holds the text typed.
- **Legend:** a line above the wall explains the looks of the pictures: found, no longer owned, missing, new find.
- **No longer owned:** an entry found of which no copy is left in your saves keeps its colour, with a dashed outline and a small ⊘ mark.
- **New finds:** the Collection tab of the header carries a badge with the number of finds recorded since you last opened it. These finds are marked on the wall. Opening the tab clears the badge.
- **The badge and the dated collection:** while a dated collection is in progress, the badge counts its new finds. Opening the tab clears the new finds of both collections, whichever one is shown.

![The Collection tab](images/user-guide/collection.png)

*The Collection tab of a game mode without a dated collection. On the left, the collections with **New dated collection** under them, then the percentage found and its detail by category. In the middle, the wall, here the unique axes and wands by tier. The dashed tiles with ⊘ are found but no longer owned. The greyed ones are missing. On the right, the progress over time and the last finds with their origin.*

#### Statistics

- **Found**, under the collections in the left window: the number and the percentage of entries found, for the whole collection and for each category. Click a category to go to it on the wall.
- **Last finds**, in the right window: the most recent ones, 20 at most, as many as the window can show. Each has its date, its origin (**Chronicle** or **Scan**) and, for a find of the Chronicle, what dropped it. Click a find to show it on the wall, with its card. The entries found before the start are not listed there. They count everywhere else.
- **Progress**, in the right window: the number of entries found over time, against the number of entries to find. A sentence under the chart gives the number of finds of the last 30 days. **Period** changes this period, from 7 days to the whole collection. A trophy has no such sentence.

#### Where a found item is

Click a found entry: its card opens beside its picture, over the wall.

- **Its find:** the date, the origin (the game's Chronicle, a scan, or found before the global collection started) and what dropped it when the Chronicle says so.
- **Its copies:** each copy in your saves, with its owner and where it lies; a copy set in a socket names the item that holds it. A click on a line opens the sheet of its owner on the item.
- **No longer owned:** the card says that no copy is left in the saves.

Drag the card by its top band to move it. Pin it to keep it open while you click another entry. ✕, Escape or a click elsewhere closes it. A click elsewhere leaves a pinned card open.

A missing unique or set item has a card too. The card describes the item. A missing rune or runeword has no card.

![The detail of a found entry](images/user-guide/collection-entry.png)

*Harlequin Crest clicked on the wall: found on the date the Chronicle gives, dropped by a casket, and its four copies in the saves, each line opening the sheet of its owner.*

#### Dated collections

A dated collection counts only what you find after its start. The global collection goes on beside it, unchanged.

| | Global collection | Dated collection |
|---|---|---|
| What it counts | everything your saves and the Chronicle ever held | only what you find after its start |
| Start | by itself, at the first scan that finds saves of the mode | when you click **New dated collection** |
| How many | one per game mode | one in progress per game mode |
| End | never | it becomes a [trophy](#trophies) when complete at 100 %, or you delete it |

**To start a dated collection:**

1. Open the **Collection** tab of the game mode.
2. Click **New dated collection**, under the list of the collections. The button is there while the mode has no dated collection.
3. A window says what a dated collection is. Click **Start**.

The tab then shows the new dated collection.

The start is refused in the cases below. The tab shows why.

| Case | What to do |
|---|---|
| a save of the mode cannot be read | wait until every save can be read. The message names the save |
| no save of the mode is found | the start needs at least one save of the mode |
| a dated collection is in progress | complete it or delete it first |
| a dated collection is complete, but not a trophy yet | wait for the next scan: it makes it a trophy |
| a backup, a deletion of a backup, a restore of the collection or an import of the data runs | wait for its end. The message names what runs |

A save that cannot be read blocks the start because its items would count later as new finds.

**What counts in a dated collection.** After each scan, the dated collection of each game mode records what is new since its start, whether the mode is shown or not.

| Case | Counts |
|---|---|
| an item found after the start | yes |
| an item your saves held at the start, even moved to another character or to the shared stash | no |
| a runeword made after the start in a new base | yes |
| a runeword made after the start in a base you held at the start | no, unless the Chronicle dates its first find after the start |
| a rune picked up after the start | yes |
| a rune made in the Horadric Cube | no |
| a rune you held at the start | no |
| a find the Chronicle dates after the start, even if the item is gone since | yes |
| a find the Chronicle dates before the start | no |

- A dated collection takes nothing over: none of its finds is **found before**.
- A find stays found, as in the global collection.

![A dated collection](images/user-guide/collection-dated.png)

*A dated collection chosen in the list **Collection shown**, with the **Found** filter. Valhara came back into the saves after its start. So her items count as new finds, dated by the scan that saw them. **Delete the dated collection** is under the list.*

#### Trophies

A dated collection complete at 100 % becomes a trophy. This happens at the scan that finds its last entry.

- A trophy keeps its start date, its end date and its finds.
- A trophy is read-only. It is never deleted.
- Once the trophy is kept, a new dated collection can start.
- The list **Collection shown** gives each trophy with its start, its end and its duration in days and hours.

![A trophy](images/user-guide/collection-trophy.png)

*A trophy chosen in the list **Collection shown**. It started on September 1 and was complete on November 28, after 88 days and 4 hours. This trophy was made for the picture, because the reference saves cannot complete a collection.*

#### Deleting a dated collection

1. Choose the dated collection in the list **Collection shown**.
2. Click **Delete the dated collection**, under the list.
3. A confirmation names the game mode. It says that the finds and their dates will be lost. It also says that the global collection and the trophies do not change.
4. Click **Delete**.

- **Which collection it deletes:** the dated collection, never a trophy. The button is always there. It is disabled when it cannot be used, for example while another collection is shown. A line under it says why.
- **A complete dated collection** cannot be deleted: it becomes a trophy at the next scan.
- **After the deletion,** the tab says how many finds were lost and where the file was set aside. This message stays until you close it. The tab shows the global collection again.
- **The file is kept:** it goes to the `set-aside` folder of the data folder. The application never reads it back.
- **A dated collection that cannot be read** is not in the list. It can only be deleted. In that case, the button works whatever the collection shown. Its confirmation says so.
- **A new dated collection** can then start.
- **Refused while a backup, a deletion of a backup, a restore of the collection or an import of the data runs:** wait for its end, then delete again.

![The deletion of a dated collection](images/user-guide/collection-delete.png)

*The confirmation of the deletion of a dated collection.*

#### Choosing the collection shown

The list **Collection shown**, at the top of the left window, switches between the collections of the game mode. The wall, the statistics and the detail work the same for each of them. The tab shows **Global collection** by default.

| In the list | The tab shows |
|---|---|
| **Global collection** | its wall. **Restore a backup…** can be used |
| **Dated collection, since** its start date | its wall |
| the same, marked **(paused)** | its wall, and a line about the pause |
| the same, marked **(complete)** | its wall, and a line: it becomes a trophy at the next scan |
| **Trophy:** its start, its end and its duration | its wall, read-only |

- **The line about the pause:** it says that the dated collection resumes at the next scan that reads every save. It also says that what was found during the pause does not count.
- **A dated collection that cannot be read** is not listed. The tab says so, and that it can only be deleted.
- **Trophies that cannot be read:** the tab says so.
- **Back to the global collection:** the tab shows it again when you switch the game mode. It also does when the collection shown is gone: deleted, made a trophy, or turned off.

#### Turning the dated collections off

The setting **Dated collections**, in ⚙ Settings, is ticked by default. To turn the dated collections off:

1. Untick **Dated collections**, then click **Save**.
2. A warning says what you lose. Click **Turn off** to confirm, or **Cancel** to keep the setting.

While the setting is off:

- the Collection tab shows only the global collection. **Delete the dated collection** stays there, disabled, and a line says why;
- the dated collection in progress and the trophies are kept as they are;
- the dated collection is paused: nothing is recorded in it;
- the badge counts the new finds of the global collection.

Tick the setting again to resume. The dated collection resumes at the first scan that reads every save of the mode. While a save cannot be read, it stays paused.

What you find during the pause never counts in the dated collection, even after you turn the setting on again:

| Found during the pause | Counts in the dated collection |
|---|---|
| an item still in your saves when it resumes | never |
| an item no longer in your saves when it resumes | never |
| a rune picked up during the pause | never |
| a find the Chronicle dates in the pause | never, even later |

#### Restoring a backup of the collection

Each [backup of the saves](#backing-up-the-saves-with-git) also keeps the collection, the dated collection and the trophies of each game mode. An empty collection is not kept when its mode has no character. If a collection is lost or damaged, you can restore it from a backup.

1. Open the **Collection** tab of the game mode.
2. In the list **Collection shown**, choose **Global collection**. The button of the next step is disabled while another collection is shown.
3. Click **Restore a backup…**, under the list. The button works whether the global collection is started, not started or unreadable.
4. The window lists the backups that hold this collection, newest first. Each line gives the day of the backup, when its collection was started, and how many entries it has found. A second line gives when its dated collection was started, and its number of trophies.
5. Click a backup. A confirmation compares the backup with the current collection. It warns you when the backup has fewer finds.
6. Click **Restore**.
7. When the backup holds another dated collection than the one in progress, the window asks which one you keep. Pick an answer, then click **Restore**. The button stays disabled until you pick one.

The restore brings back the whole game mode:

| The backup holds | What the restore does |
|---|---|
| the global collection | it replaces the current one |
| trophies | each one is added, unless the mode has a trophy with the same start date |
| a trophy with the start date of the dated collection in progress | the dated collection in progress is set aside, then ended, without a question |
| a dated collection, and none is in progress | it is put back |
| a dated collection with the same start date as the one in progress | it replaces the one in progress, without a question |
| a dated collection, and another one is in progress | you choose: keep the one in progress, or take the one of the backup |
| a dated collection with the same start date as a trophy | it is not put back: it is already complete |
| a dated collection that cannot be read | it is not put back, but the rest is restored |

- **No trophy is lost.**
- **A dated collection already won:** a trophy of the backup can have the start date of the dated collection in progress. That dated collection was then already won. The line of the backup says so.

The message of the result gives:

- the day of the backup and the finds restored;
- what became of the dated collections;
- where each replaced file was set aside;
- how many trophies were added.

It stays on screen until you close it with ✕.

- **Nothing is lost:** the collection replaced is set aside in the `set-aside` folder of the data folder. So is a dated collection in progress that the restore replaces or ends. The message gives their paths.
- **An unreadable backup of the collection** is listed as such and cannot be chosen.
- **No backup listed:** no backup has been made since the collection was started, or no backup folder is set. Run a backup first. The collection may also be empty, in a game mode without a character. It is backed up once you find something or the mode has a character.
- **Refused while a backup, a deletion of a backup, an import of the data or another restore is running:** wait for its end, then restore again.
- **The setting Dated collections off:** the window and the message say nothing of the dated collections. The restore still brings them back. It still asks which one you keep when needed.
- **After the restore:** the next scan adds what your saves hold and the backup did not have. A dated collection put back can be chosen in the list at once.

![The backups of a collection](images/user-guide/collection-restore.png)

*The window of the backups of a collection: one line per backup that holds it, with the start of its dated collection and its number of trophies.*

![The choice between two dated collections](images/user-guide/collection-restore-choice.png)

*The backup holds another dated collection than the one in progress: the window asks which one you keep.*

### Archiving a character

Drag one or more characters onto a folder of the **Locations**, or tick them and use **Move to…**. The sheet of a character has the list **Archive to…** too, in its Overview tab.

- **Ticking characters:** the box of a card or of a line appears when you hover it. **Ctrl+click** ticks a character, Shift+click a range.
- **Putting a character back into the game:** drop it on **Active characters**. Or open its sheet and click **Back to active characters**, at the right of its header, on any tab. A mule has the same button.
- **Folders:** **New folder** creates one, ✎ renames it and ✕ deletes it. Only an empty folder can be deleted.
- **One folder per character:** a move to a folder that already holds a character of that name (case ignored) is refused, and the message names that folder.

![An archive folder](images/user-guide/archive.png)

*An archive folder: the characters it holds are hidden from the game.*

A character `Name` is made of the files `Name.d2s`, `.key`, `.keyo`, `.ctl`, `.ctlo`, `.map`, `.ma0`, `.ma1`… These are the files that move. Loot filters (`.fltr`), shared by all characters, stay in place.

### Backing up the saves, with git

Each backup goes to one folder per game mode, `<backup folder>/YYYYMMDD-ROTW`, `YYYYMMDD-ROTW-HC`, `YYYYMMDD-EXPANSION` and `YYYYMMDD-EXPANSION-HC` (see [Game modes](#game-modes)): the files of a character go to the folder of its mode, with its shared stash. Backups made on the same day update the same folders, and each file is written entirely or not at all. Hidden folders (`.git`) are ignored, and so are the `.bak` and `.tmp` files (safety copies of the item move): they are neither copied nor committed.

Each backup also copies the collections of each game mode into the dated folder of that mode:

| File of the backup | What it holds |
|---|---|
| `collection.json` | the global collection, once it is started |
| `collection-dated.json` | the dated collection, when the mode has one |
| `collection-trophies.json` | the trophies, when the mode has at least one |

- **One backup of the collections per day:** when a collection has changed, a later backup of the same day replaces its file.
- **An empty collection** is a collection, dated or not, in which nothing has been found yet. It is not copied when its mode has no character.
- **An unreadable collection file is not copied:** its last readable copy of that day is kept, and the log says so.
- **A mode without a character:** its trophies are still copied, and so is a collection that is not empty. The **Restore** window then lists its backup with no character.
- **A mode with nothing to back up** gets no dated folder. The log says so when the reason is an empty collection.
- **A character that cannot be read** is not copied, and does not count as a character of the mode. This happens, for example, when another program locks its file, when the start of the file is damaged, or when the application does not know its save format. The backup then ends with an error (see [Troubleshooting](#troubleshooting)).
- **A Classic character, or a character of an unknown version of the game,** is not copied either, and does not count. The backup skips it without a message.
- **A backup of the collections made earlier in the day** stays, even when the collection is no longer copied.
- **To restore a backup of the collection:** see [Restoring a backup of the collection](#restoring-a-backup-of-the-collection).

![The Backups tab](images/user-guide/backups.png)

*The Backups tab: the state of the backups with **Back up now**, the dated backups to restore, the history, and the settings at the right.*

The Backups tab shows four windows on one screen:

| Window | What it holds |
|---|---|
| **Backup of the saves** | the last backup and what started it, the next ones, **Back up now** with its result, **Open the backup folder** |
| **Restore** | the dated backups (see [Restoring a character from a backup](#restoring-a-character-from-a-backup)) |
| **History** | every backup, with its files copied and its result. A backup that failed writes the causes under its row. Click a row to see the files copied |
| **Settings** | the automatic backup, the backup folder, the number of backups kept, when to back up, and the git options |

- **Back up now** works even when the automatic backup is off, once a backup folder is saved. When the button is disabled, the reason is written under it.
- **Changes not saved** stands near **Save** while a setting is changed and not saved.
- **How the backups work**, at the top of the settings, unfolds a short explanation.

#### How many backups are kept

The setting **Dated backups kept per game mode** of the **Settings** window limits the number of dated backups (10 by default). Click **Save** after changing it. The application asks for a confirmation when fewer backups will be kept.

- **Counted per game mode:** each game mode keeps its own most recent dated backups, up to this number. With 10, you can have 10 backups of Reign of the Warlock, 10 of Reign of the Warlock hardcore, 10 of Expansion and 10 of Expansion hardcore.
- **When:** after each backup, automatic or started with **Back up now**, the older dated backups of each game mode are deleted. A backup that ends with an error deletes nothing. There is one exception: when its only errors are character files that are damaged or in an unknown save format, the older backups are still deleted.
- **Deleted for good:** these older backups do not go to the Windows Recycle Bin. Before lowering the number, copy elsewhere the backups you want to keep.
- **0 keeps everything:** with 0, or the field left empty, no backup is ever deleted this way.
- **Never the backup just made:** the backup that was just written is always kept.
- **Backups made before the game modes** (folders `YYYYMMDD` without a mode in their name) are counted together, as one more group: the most recent ones are kept, up to the same number.
- **Nothing else is touched:** any other folder or file you put in the backup folder is left alone.
- **A backup that cannot be deleted** is noted in the log, and the backup of the saves still succeeds.

#### Commit and push with git

The saves folder can be a git repository. With the git option, the changes of the saves folder are committed after each backup, **Back up now** included. They are also pushed if the branch tracks a remote branch. The option needs two things:

- the automatic backups enabled;
- [Git for Windows](https://git-scm.com/download/win) installed, with `git` on the `PATH` or the executable named by `D2R_GIT`. The installer does not include it. The **Settings** window of the Backups tab says so when git is missing.

Two settings go with it:

- **Commit message:** it can be edited. `{date}`, `{time}` and `{trigger}` are replaced in it. The default message follows the interface language (`D2R backup of {date} at {time} ({trigger})` in English, `Sauvegarde D2R du {date} à {time} ({trigger})` in French); a message you wrote yourself is never changed.
- **SSH:** git runs with your account, your configuration and your SSH keys. If your key needs a passphrase that no agent provides, the push fails at once instead of waiting. You can then set an **SSH key** without a passphrase in the same window.

Details: [windows-installer.md](../installation/windows-installer.md#commit--push-of-the-saves-git) and [business-rules.md](business-rules.md).

### Restoring a character from a backup

The **Restore** window of the **Backups** tab lists the dated backups of the game mode shown, newest first, with their number of characters. Click a backup to see its characters, grouped by folder (active characters, then the archive folders). **All backups** goes back to the list.

Three buttons act on the folders of the backups:

| Button | Where | What it does |
|---|---|---|
| **Open the backup folder** | in the window **Backup of the saves** | opens the backup folder in the Windows Explorer |
| the folder | on the row of a backup | opens the folder of that backup in the Windows Explorer |
| the bin | on the row of a backup | deletes that backup, after a confirmation |

- **Open the backup folder is greyed out** when no backup folder is set, or when the folder does not exist on the disk yet (before the first backup, for instance). Hover the button to read why.
- **Deleting a backup:** the confirmation names the day of the backup. Once you click **Delete**, the whole folder of that backup goes to the Windows Recycle Bin, from where you can put it back by hand; its characters can no longer be restored from the list.
- **Refused while a backup is running:** wait for its end, then delete again.
- **Only the backups of the list:** the application opens and deletes only these folders, those of the game mode shown.

![The dated backups of the Restore window](images/user-guide/restore-copies.png)

*The dated backups of the Restore window, with the buttons that open and delete them.*

![The characters of a backup](images/user-guide/restore-backup.png)

*The characters of a backup, in the Restore window.*

Click a character to open its sheet as it was in that backup. The sheet opens in a window over the tab, marked **Read only**. You can look at every tab and every item, but you cannot move anything. ✕ or a click outside closes it. Escape first closes the item cards and the detail of a value open in the sheet. The next Escape closes the window.

**Restore**, at the top of the sheet, asks for a confirmation. It then puts the character back:

| Case | Where the character goes |
|---|---|
| a character of that name is in the saves | where that character is now: active, or in its archive folder |
| there is none | in the folder it had in the backup |

![A character restored from a backup](images/user-guide/restore-character.png)

*A character restored: the message, at the top of its sheet, says where it went, and where the character it replaced was set aside.*

- **Nothing is lost:** the current character of that name is not deleted. Its files are moved out of the saves, into `set-aside\YYYYMMDD\<Name>-HHMMSS` in the [data folder](#settings-and-data) of the application (the day and time of the restore); the message gives the full path. The application never empties this folder: to go back, quit the game and move the files back into the saves by hand; once you no longer need them, delete them.
- **Refused:** while the game is running (quit it first, there is no option to force); when several characters have that name (for example one active and one archived).
- **All or nothing:** if a file cannot be written, everything is put back as it was. If even that fails, the message says where the replaced version is kept.

### Scans

A scan reads the saves. The **Scans** tab has two windows.

**Scans of the saves:**

- **State:** the last scan, what it read, and the next one. **Scan now** rereads the saves at once, like ⟳ **Scan** in the header.
- **History:** the scans, the most recent first, grouped by day. Each row gives the time, what started the scan, its result, the content read and the duration.
- **Detail:** click a row to see the characters and stashes added, modified, removed or unreadable. The unreadable ones come first, with their reason. A click on a name opens its sheet. **counted again** means that the scan counted every save, for example after a change of language.
- **Hide the unchanged scans**, above the history, keeps only the scans with a change. A scan with unreadable files stays in the list. The browser remembers your choice.
- The history has pages of 20, 50 or 100 scans.

**Settings:**

- the interval of the automatic scan (0 to 1,440 minutes, 0 = off);
- the continuous scan while the game is running (0 to 3,600 seconds, 0 = off).

Click **Save** after changing them.

![The Scans tab](images/user-guide/scans.png)

*The Scans tab: the state of the scans and their history, and the scan settings at the right.*

## Settings and data

The interface reads the settings once, when the page loads. It then follows their changes by itself: a setting changed in another browser tab shows a few seconds later.

The settings made in the interface are saved in `settings.json`. They take precedence over the environment variables and the `--name=value` arguments, which only provide the default values. The saves folder is the exception: the one given at the start of the application comes first.

**The ⚙ Settings window** has three tabs:

- **General:** the saves folder, the languages, the mule pattern, the miscellaneous items, the lock of the game mode, the dated collections and the log level;
- **Log:** the last events of the application (see [Logs](#logs));
- **Data:** the export and the import (see [Exporting and importing the data](#exporting-and-importing-the-data)).

The settings of the scans and of the backups are in their own tabs. Two links in the General tab lead there.

- **Saving:** the bottom of the window names the settings changed and not saved, on the three tabs. **Save** keeps them.
- **Closing:** ✕ at the right of the title, the button **Close** (or **Cancel**), Escape or a click outside closes the window. With changes not saved, a question comes first.
- **Saves folder greyed out:** the folder was given at the start of the application. The field shows the folder in use, and a line under it says that it cannot be changed here.

The data folder is the folder of `settings.json`: the one chosen during the [installation](#data-folder-of-the-installation), `%USERPROFILE%\.d2r-save-manager\` by default. To find it, open the logs folder, which is its `logs` sub-folder. The Data tab of ⚙ Settings has a button for that. The menu of the notification-area icon has an entry for it. The data folder holds:

| File | Content |
|---|---|
| `settings.json` | the settings |
| `history/scans.json`, `history/backups.json` | scan history and backup history |
| `logs/d2r-save-manager.log` | log, rolled by size (10 MiB, 5 older files kept), see [Logs](#logs) |
| `logs/d2r-overlay.log` | log of the overlay, rolled the same way |
| `d2r-save-manager.lock` | lock of the running instance |
| `known_hosts` | fingerprints of the git servers, with an SSH key |
| `move-buffer-<mode>.json` | the move buffer of a game mode (references to the items, never their content), one file per mode |
| `collection/<mode>.json` | the global collection of a game mode: when it was started and each entry found, with its date and origin; one file per mode, none while the collection of the mode is not started |
| `collection/<mode>-dated.json` | the dated collection of a game mode: its start, its finds, and what the saves held at its start; none when the mode has no dated collection |
| `collection/<mode>-trophies.json` | the trophies of a game mode; none before the first trophy |
| `favourites/<mode>/<list name>.json` | one file per favourite list (the game identifier of each item and how to show it, never its content), in one sub-folder per game mode: `rotw`, `rotw-hardcore`, `expansion`, `expansion-hardcore`. A list found directly in `favourites/`, where earlier versions wrote those of Reign of the Warlock softcore, is moved to `rotw` the next time these lists are used; when its name is already taken there, it becomes "<name> (2)" |
| `set-aside/YYYYMMDD/<Name>-HHMMSS/` | the files of each character replaced by a restore from a backup |
| `set-aside/YYYYMMDD/collection-<MODE>-HHMMSS.json` | each collection replaced by a restore from a backup. A second one in the same second ends with `-2`, then `-3` |
| `set-aside/YYYYMMDD/dated-collection-<MODE>-HHMMSS.json` | each dated collection you deleted, or that a restore or an import replaced or ended. A second one in the same second ends with `-2`, then `-3` |

There is no database. Each of these files can be deleted with no risk to the saves. Without a history file, that history starts again from scratch. Deleting `set-aside/` loses the replaced versions of your characters and of your collections. The saves already read are kept in memory only, and read again at each start (a fraction of a second).

The saves folder is chosen in this order:
1. `D2R_SAVES_DIR`;
2. the setting in ⚙ Settings;
3. automatic detection.

| Variable | Role | Default |
|---|---|---|
| `D2R_SAVES_DIR` | saves folder | detected |
| `D2R_LANGUAGE` / `D2R_ITEM_LANGUAGE` | interface / item language (`en` or `fr`) | `en` / `en` |
| `D2R_SCAN_INTERVAL` | scan interval, in minutes (`0` = off) | `10` |
| `D2R_LIVE_SCAN_SECONDS` | continuous scanning while playing, in seconds (`0` = off) | `2` |
| `D2R_MULE_REGEX` | mule pattern (case-insensitive; empty = no mules) | `^(Mule\|Toto)` |
| `D2R_BACKUP_ENABLED`, `D2R_BACKUP_DIR` | automatic backup, backup folder | `false`, empty |
| `D2R_BACKUP_ON_STARTUP` | backup at startup | `true` |
| `D2R_BACKUP_GAME_INTERVAL` | backup while playing, every N minutes (`0` = none) | `30` |
| `D2R_BACKUP_DAILY_TIME` | time of the daily backup (`HH:mm`, empty = none) | `22:00` |
| `D2R_BACKUP_GIT`, `D2R_BACKUP_GIT_MESSAGE`, `D2R_GIT` | commit / push after the backup, message template, git executable | `false`, see [configuration.md](../technical/configuration.md), `git` |
| `D2R_SETTINGS_FILE` | settings file, whose folder is the data folder; the installer sets it, for your Windows account, to the data folder chosen | `%USERPROFILE%\.d2r-save-manager\settings.json` |
| `D2R_LOG_MAX_SIZE_MB` | size of the log file before it rolls, in MiB | `10` |
| `D2R_LOG_MAX_FILES` | number of older log files kept | `5` |
| `D2R_TRAY` | notification-area icon | `true` |
| `D2R_PORT` / `D2R_ADDRESS` | port and listening address | `8080` / `127.0.0.1` |
| `D2R_WEB_DIR` | folder of the compiled front end served by the backend | none (API only) |

Full list and details: [configuration.md](../technical/configuration.md). Storage: [storage.md](../technical/storage.md).

### Exporting and importing the data

The **Data** tab of the ⚙ Settings window saves your data in one zip file, and reads such a file back. Use it to keep an archive, or to move to another computer.

| In the zip | Not in the zip |
|---|---|
| the settings | the move buffer |
| the collection, the dated collection and the trophies of each game mode | the versions set aside by the restores and the deletions |
| the favourite lists | the log of the application |
| the scan history and the backup history | your saves: they are covered by the backups |
| the log of the overlay | |

**To export:** click **Export the data…**. The browser downloads `d2r-save-manager-data-<date>-<time>.zip`.

**To import:**

1. Click **Import data…** and choose a zip made by the export.
2. A window opens with the name of the file and a warning: the files listed replace yours. It then lists what the file holds and what it replaces: the settings, each collection, each dated collection, each favourite list and each history. When the list is long, it scrolls, and the buttons stay at the bottom.
   - For a collection, it gives the finds of the file and those of the current collection. It warns you when the file has fewer.
   - For a dated collection, it gives its start and what will become of it.
   - For the trophies of each game mode, it gives how many the file holds and how many are new. A trophy is new when you have none with the same start date.
3. When a dated collection of the file is in conflict with the one in progress, the window asks which ones you keep: those in progress, or those of the file. The question is right under the warning. One answer covers the whole file. **Import** stays disabled until you pick one.
4. Click **Import**. Nothing is written before this click.

The dated collections and the trophies of the file follow the rules of a [restore](#restoring-a-backup-of-the-collection), for each game mode:

- the trophies of the file are added to yours: none is lost;
- a trophy of the file with the start date of the dated collection in progress ends it, even when the file holds no dated collection of that mode;
- a dated collection of the file with the same start date as the one in progress replaces it, without a question.

The message of the result gives what was written. For each game mode, it then gives what became of its dated collections and how many trophies were added. It stays on screen until you close it with ✕.

- **No copy of what is replaced:** the files of the zip replace yours for good. Export your current data first if you may want them back. One exception: a dated collection in progress that the import replaces or ends is set aside in the `set-aside` folder of the data folder.
- **The log of the overlay is only there to be read:** the import does not write it.
- **What the zip does not hold is kept:** a list or a collection that is not in the file stays as it is.
- **The setting Dated collections off:** the window and the message say nothing of the dated collections, nor of the trophies. The window still asks which ones you keep when needed.
- **No restart:** the application reads the imported data at once, then scans the saves.
- **Settings of another computer:** its folders are imported as they are. Check the saves folder and the backup folder after the import.
- **A file that is not such an export, or a damaged one, is refused whole.** Nothing is written.
- **Refused while a backup is running:** wait for its end, then import again.

![The Data tab of the Settings window](images/user-guide/data-tab.png)

*The Data tab of the ⚙ Settings window: what the export holds and does not hold, the import, and where the files are, with the button that opens the logs folder.*

![The window of an import](images/user-guide/data-import.png)

*The window of an import: what the file holds and what it replaces, before anything is written. The file holds another dated collection than the one in progress, so the window asks which ones you keep. It also says how many trophies of the file are new.*

### Logs

The application writes what it does to a log file: the scans, the backups, each git command and its result, each item moved or refused, and its own errors. It helps to understand what happened after a problem.

![The Log tab of the Settings window](images/user-guide/log.png)

*The Log tab of the Settings window, on the log of the application: the last events, filtered by level and by category.*

There are two logs, each in its sub-tab: **Application** and **Overlay**. The overlay is the window that the application shows above the game. Its log differs on two points:

- its events have no category;
- **Log level** has no effect on it. The overlay always writes the events from the level Information up.

The points below describe the log of the application.

- **Reading it.** Open ⚙ Settings, then the **Log** tab. It shows the last 200 events, the most recent on top, under the date of their day. Each row gives the time, the level, the category (scan, backup, git, move…) and the message. Errors are red and warnings yellow. A line above the table gives the number of events, errors and warnings shown. **Show more events**, under the oldest one, adds 200 events, up to 1,000. **Details** unfolds the rest of a long message, such as the error text of git.
- **Filtering.** Choose a **Minimum level** or a **Category** above the table. **Refresh** reads the log again. The level filter shows the level chosen and the more serious ones, in the order Error > Warning > Information > Debug: "Warning and more serious" shows the warnings and the errors. It opens on the level written at present.
- **Level written.** Under the filters, "Level written at present" recalls the log level of the General tab. **General** is a link to this setting. A filter entry marked "(not written at present)" is below it. Nothing new is written at that level: the filter only shows older lines, if any.
- **Opening the files.** **Open the logs folder** opens the folder in the Explorer. The folder holds both logs. The same button is in the **Data** tab, and the same entry in the menu of the notification-area icon.
- **Choosing what is written.** **Log level** in the **General** tab: Error, Warning, Information (the default) or Debug. Debug also writes each request of the interface: keep it for a diagnosis. The change applies as soon as you save.
- **Privacy.** The log stays on your machine. Your Windows user folder is written `%USERPROFILE%`, and the user name, password or token of a git address is never written. The names of your characters are written: check a log before sharing it.

## Troubleshooting

- **The saves folder cannot be changed in ⚙ Settings.** It was given at the start of the application, by the variable `D2R_SAVES_DIR` or by an argument. Remove it there, then start the application again.
- **A move or an archiving is refused: "the game is running".** Quit Diablo II: Resurrected first. The game keeps the saves open and would overwrite a change. Archiving can be forced; an item move cannot.
- **"The item cannot be moved out of its character."** Runes, gems, potions, scrolls, quest items and ears move only inside their own save (its grids, or the tabs of its shared stash). To move one to another character, do it in the game, through its shared stash.
- **A character or a shared stash is missing.** It belongs to another game mode: choose its kind of game and Softcore or Hardcore in the header, then **Switch** (see [Game modes](#game-modes)). A shared stash file lying in an archive folder is never shown: the game only keeps its shared stashes in the saves folder.
- **"The settings were changed elsewhere since this page read them…"** The settings were changed in another browser tab, or by another program, after this page read them. The page has read them again. The ⚙ Settings window keeps the fields you had changed. The settings of the Scans and Backups tabs take the values read. Check the values, then save again. Nothing was lost on the other side.
- **"The two saves are of different game modes."** Items never move between game modes, as in the game.
- **"… is a dead hardcore character."** No item leaves nor enters the save of a hardcore character that died.
- **An old backup has disappeared.** Each game mode keeps only its most recent dated backups, 10 by default: the older ones are deleted for good after each backup. Raise **Dated backups kept per game mode** in the **Backups** tab, or set it to 0 to keep them all (see [How many backups are kept](#how-many-backups-are-kept)). A backup you deleted yourself with the bin is in the Windows Recycle Bin.
- **"A backup is running: wait for its end before deleting a backup."** A backup cannot be deleted while the saves are being backed up: try again a few seconds later.
- **"A backup deletion is running: wait for its end before deleting a backup."** Only one backup is deleted at a time. Try again once the first deletion is done.
- **A character carries an orange "⧉ 2 copies" badge.** A character of the same name is in another folder. The tooltip names this folder. The character was copied outside the application, and its items are probably duplicated. Keep one copy: move the other out of the saves folder by hand, or delete it once you are sure it is not needed. Beside an open sheet, the line of the character only shows ⧉.
- **An item carries an orange ⧉.** Another item has the same game identifier: one of them is a duplicate (an item copied outside the game, or a save copied twice). Both stay usable and movable.
- **A character is listed as a mule, or a mule is not.** Change the mule pattern in ⚙ Settings: it is a regular expression matched against the name, case ignored (`^(Mule|Toto)` by default); an empty pattern turns the separation off.
- **The star of a row is disabled.** Runes, gems, potions and the other compact items have no identifier of their own in the game, so they cannot be favourites.
- **A favourite is marked "Not found".** The item is no longer in the saves, or it is a miscellaneous item hidden by ⚙ Settings. "Last seen" tells where it was at the last scan that found it. If it was moved outside the application, ⟳ rereads the saves and finds it. Otherwise **Remove from the list** takes it out of the list.
- **A list does not show.** Its file in the folder of its game mode, `favourites/<mode>/` (data folder), could not be read: it is left as it is and noted in the log, and its name stays taken. Fix or remove the file by hand. A file left directly in `favourites/` could not be read or moved to `rotw`: it is noted in the log once per start of the application, and moved as soon as it can be.
- **A search finds nothing.** The search is made in the item language (⚙ Settings): search `"all resistances"` in English, `"toutes les résistances"` in French. **Reset filters** clears the filters left on.
- **A save just written by the game does not show up.** While the game runs, the continuous scan picks it up within seconds; otherwise, ⟳ rereads the saves at once (see the **Scans** tab).
- **A card says "⚠ partial read".** The save could not be read entirely: an item that cannot be read hides the rest of its list (for a character, also the lists after it: corpse, mercenary, golem; for a shared stash, only that tab). The items read are still shown, and the error is on the sheet and in the scan history. When nothing could be read, the sheet shows no statistics, no legend of the colours and no **I** / **II** choice of weapon set.
- **Windows warns at the first launch.** The executables and the installer are not signed: Windows SmartScreen shows a warning, "More info" then "Run anyway" goes on.
- **A second launch opens a browser tab.** Only one instance runs per data folder: a second launch opens the interface of the running one.
- **"The dated collection cannot be read. It can only be deleted."** The file `collection/<mode>-dated.json` of the data folder is damaged. The application never overwrites it. It records nothing in it. Delete the dated collection from the Collection tab: its file is set aside first. Then start a new one.
- **"The trophies cannot be read."** The file `collection/<mode>-trophies.json` of the data folder is damaged. No trophy is added to it. A dated collection complete meanwhile stays as it is. Nothing is lost: it becomes a trophy at the first scan after the file can be read again.
- **A dated collection cannot start.** The tab gives the reason. The most common ones: a save of the mode cannot be read (the message names it), no save of the mode is found, or a dated collection is already in progress. The table of [Dated collections](#dated-collections) lists every case.
- **The dated collections have disappeared from the Collection tab.** The setting **Dated collections** is off in ⚙ Settings. Your dated collection and your trophies are kept. Tick the setting again to see them.
- **A backup ends with an error that names a character file.** The backup could not read this file. For example, another program locks it, the start of the file is damaged, or the application does not know its save format. The error gives the file and the reason, for example "Lydia.d2s: Not a valid .d2s file". The **History** window of the Backups tab lists the errors, up to 50. The line under **Back up now** and the log give only the first one.
  - The files of this character are not copied. The other characters are copied.
  - The error comes back at each backup while the file cannot be read.
  - The save format is unknown when the save is too old (before version 97), or when a patch of the game changed the format. A patch can affect all your characters at once. Update the application.
  - When the only errors are damaged files or unknown formats, the older backups are still deleted, beyond the number kept. The last good copy of a character can then be deleted too. Copy it elsewhere before that.
  - With any other error, for example a locked file, no older backup is deleted.
  - Close the program that locks the file. If the file is damaged, restore the character from an earlier backup, or move the file out of the saves folder.
- **"This view could not be loaded."** This message takes the place of a tab or of a character sheet. Most of the time, the application was updated while the page stayed open. Click **Reload the page**: the page comes back on the same tab. If the page no longer opens, the application is stopped: start it again.
- **Another problem, or a question.** ⓘ **About** in the header, then **Report a problem or ask a question**: it opens the issues of the GitHub repository, where you can describe it.

## Known limitations

- `.d2s` saves of versions 97 to 105 (from D2R 1.0 to Reign of the Warlock) and `.d2i` shared stashes.
- Classic characters (the game without its expansions) are not supported, by choice: the game gives them no shared stash, so no way to pass items between characters, which is what the application is for. Their saves are ignored: never listed, never backed up by the application.
- A save that cannot be read is not backed up either. The backup ends with an error.
- A shared stash file lying in an archive folder is not backed up, without a message.
- Backups made before the game modes (folders `YYYYMMDD` without a mode in their name) are not offered for a restore. Only the most recent ones are kept, like the other backups (see [How many backups are kept](#how-many-backups-are-kept)).
- The statistics of a character leave out some skills and some effects:
  - the auras that only act on the enemies, such as Conviction;
  - the effects of an aura that no value of the sheet shows, such as the life that Prayer gives back;
  - the skills you cast whose effect has no value on the sheet, such as Bone Armor;
  - the passive skills that only act on summoned monsters, on a shape or on other skills, such as Skeleton Mastery, Lycanthropy or Enhanced Entropy.
- The statistics of a mercenary leave out:
  - the skills it casts;
  - the same effects of the auras as for a character;
  - the stamina that Vigor gives and the mana regeneration that Meditation gives. The sheet of a mercenary shows neither stamina nor mana.
- The block **Skills** shows no damage for some skills, because their calculation is not known or depends on an item:
  - Thorns and Hunger;
  - Smite with an ethereal shield, or with a weapon that adds damage to every attack, such as Grief;
  - the kicks of an Assassin with ethereal boots;
  - the skill of a mercenary when one of its items raises the damage of the same element.
- Many damages of the block **Skills** were calculated from the tables of the game, and were not compared with the game yet.
- The game may let a Warlock with the skill Levitation Mastery use a weapon that the application shows as unusable.
- A rune made in the Horadric Cube is told from a rune picked up by comparing two scans: in case of doubt, a rune is found late rather than wrongly.
- A dated collection knows an item by its game identifier. So a runeword made in a base you held at its start does not count, unless the Chronicle dates its first find after the start.
- A trophy cannot be deleted.
- Windows only. The application runs while your session is open; when the session closes, Windows stops it without notice, and a backup in progress may stay partial (each file stays whole).
- The executables and the installer are not signed: Windows SmartScreen shows a warning at the first launch.
