# Checking the values of the sheet in the game

[← Index](../../llm.md)

Manual procedure. It compares the values that the application computes with those that the game shows. It also keeps the list of the checks still to do.

**Why it is manual**: only the game knows the right value. A person has to read it on the screen.

**When to follow it**:

- a character of the list below is played anyway;
- a character gets an item or a skill of the second list;
- a patch of the game changes a skill or an item, after [Updating the game data after a D2R patch](game-data-update.md).

None of these checks blocks a release. The first list only gives another example of a calculation already confirmed. The rules of the second list are marked "to check" in [calculation-engine.md](../functional/calculation-engine.md) and in [business-rules.md](../functional/business-rules.md).

## Before a check

1. Play the character once, then quit the game. The game writes the save, and the application reads the present items.
2. Open the sheet of the character, on the **Character** tab.
3. Choose the same weapon set as in the game, I or II.
4. In the game, stay in town, without a mercenary.
5. Put a skill without an aura on the right button, unless the check asks for an aura.
6. In the sheet, untick the auras and the active skills that are not active in the game.

Reading the values never changes a save. Moving an item for a check does: only do it at the request of the owner of the saves.

## Comparing

1. Put the skill on a button of the game, and the same skill on the same button of the sheet.
2. Open the Character screen of the game with the key C. Its second page is the Advanced Stats screen.
3. Compare the attack rating, the damage and the other values.
4. Take a capture, even when the values are the same.

Three points explain most of the false differences:

- **Level of a skill cast before.** The game uses the level of the weapon set in hand when the skill was cast. The sheet takes the best level of the two sets.
- **Large numbers.** From 10000, the game can round to the thousand. It writes 15662 as "16K".
- **Changed items.** One item or one skill point more changes the values. Compare with the sheet of the day, not with the values below.

## After a check

| Result | What to do |
|---|---|
| the same values | write them in `calculation-engine.md`, beside the rule: the character, the weapon set and the values read. Remove the words "to check". Remove the row from this page |
| other values | keep the capture and the tooltip of the skill. Create a task of type `bug`, with the values of the game and of the sheet |
| the game does not show the value | write it beside the rule, which stays deduced. Remove the row from this page |

`functional-specification.md` also has tables "To check in the game". They must say the same thing as `calculation-engine.md`.

## Checks with the present items

These calculations are already confirmed on another skill or another character. The values are those of the application on 2026-12-29, without a mercenary.

| Character, weapon set | Skill | Attack rating | Damage |
|---|---|---|---|
| Anjali, I | Dragon Tail 11 | 2068 | 181–315 |
| Baltazar, I | Attack, with Blessed Aim on the right button | 2415 | 3–6 |
| Baltazar, I | Attack, with Concentration on the right button | 1050 | 6–13 |
| Baltazar, I | Attack, with Might on the right button | 1050 | 3–7 |
| Clood, II | Fist of the Heavens 22 | none | 1836–1956 |
| Clood, II | Holy Bolt 22 | none | 2442–2750 |
| Kara, I | Nova 24 | none | 1405–1959 |
| Valhara, II | Strafe 26 | 12452 | 438–1818 |
| Valhara, I | Guided Arrow 29 | none | 1390–9546 |
| Qarom, II | Zeal 25 | 3797 | 21–71 |
| Qarom, II | Sacrifice 8 | 1833 | 22–76 |
| Tanya, I | Power Strike 32 | 4332 | 25–15662 |
| Tanya, I | Jab 13 | 2309 | 24–176 |
| Tanya, I | Poison Javelin 13 | 1439 | 41–193, then 1062–1187 |
| Picsou, I | Bash 7, right hand | 2352 | 116–234 |
| Picsou, I | Stun 7, right hand | 2303 | 92–200 |
| Picsou, I | Concentrate 7, right hand | 2981 | 104–253 |
| Eikar, I | Ring of Fire 29 | none | 1250–1450 |
| Eikar, I | Apocalypse 27 | none | 6990–8000 |
| Urdyl, I | Molten Boulder 24 | none | 1055–1230 |
| Urdyl, I | Fissure 24 | none | 1653–1722 |
| Yzurt, I | Twister 24 | none | 687–697 |
| Yzurt, I | Hurricane 24 | none | 1168–1283 |
| Nekryo, I | Teeth 6 | none | 7–9 |
| Nekryo, I | Poison Explosion 25 | none | 18079–20617 |
| Zanya, I | Glacial Spike 34 | none | 2159–2280 |
| Zanya, I | Ice Bolt 34 | none | 1558–1853 |
| Zanya, I | Frost Nova 15 | none | 250–295 |
| Azula, I | Fire Ball 7 | none | 88–115 |
| Azula, I | Thunder Storm 13 | none | 1533–2787 |
| Vara, I | Fire Blast 12 | none | 42–62 |
| Vara, I | Shock Web 12 | none | 1–73 |

## Checks that need another item or another character

No present character shows these rules. Each one needs an item in other hands, or a skill that no character has.

| Rule to check | What is needed |
|---|---|
| enhanced defense given by the own bonus of a set item | Milabrega's Robe with one other piece of its set |
| an aura together with a percent of attack rating of an item | an item with "x% Bonus to Attack Rating" on Baltazar, with Blessed Aim |
| Axe Mastery, Mace Mastery, Pole Arm Mastery and Spear Mastery | a Barbarian with a point in one of them |
| the masteries do not count for a weapon that cannot be used | Picsou with a sword shown in red |
| the bonus "+400 Damage" with bare hands, with Smite, with a kick or on a mercenary | Grief |
| the damage added by the items on a kick | a charm with a maximum damage on Anjali |
| Vengeance with a weapon: its base and its rounding | a weapon that Clood can use |
| Blade Sentinel and Blade Fury | a weapon that Vara can use |
| Fire Arrow, Exploding Arrow, Immolation Arrow, Ice Arrow and Freezing Arrow | a bow that Lydia can use |
| the fire and the poison of the items with Lightning Bolt and with Dragon Tail | an item with fire or poison damage on Tanya or Anjali |
| Echoing Strike with fewer points in Mirrored Blades | other points: 10 instead of 20 give 96 % |
| two poisons in one item | a Trident of Blight with a Tal rune |
| a Hel rune in an item that is not a runeword, a helm or a shield | such an item |
| the bonuses per level: attack rating in percent, attack rating against demons or undead | an item with one of them |
| Penetrate or Critical Strike with another weapon, Weapon Block with one claw | another weapon in hand |
| the skills of the shapes (Rabies, Maul, Feral Rage, Fire Claws, Shock Wave) | a Druid with these skills. The percent of the shape must not raise Shock Wave |
| the rounding of Natural Resistance 2: 21 or 22 | a Barbarian with this skill |
| Leap Attack, Whirlwind, Double Swing, Frenzy, Double Throw, and the order of the lines of Throwing Mastery | a Barbarian with these skills |
| Inferno, Blaze, Fire Wall, Meteor, Miasma and Abyss | a Sorceress or a Warlock with these skills |
| Dragon Flight | an Assassin with a point in it |
| Resist Cold and Resist Lightning raise the maximum of the mercenary | a Paladin with points in them, and his mercenary |
| no element of an aura of the character in the damage of its mercenary | Urdyl with an elemental aura, and his mercenary |
