---
id: TASK-226
title: 'Game check: what TASK-197 left to check on the sheet'
status: Done
assignee: []
created_date: '2026-12-28T08:05:00Z'
updated_date: '2026-12-29T22:29:58Z'
labels:
  - game-data
  - docs
milestone: m-15
dependencies: []
type: game-check
ordinal: 234000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-197 (2026-12-28) compared the rules of the sheet with captures of the game. Four cases stay marked "to check" in business-rules.md because no capture proves them. User decision (2026-12-28): they are followed in this task, for the release after 1.9.

1. Enhanced damage of a weapon with two weapons: it should count for that weapon only. The capture of Anjali (two Mosaic claws, Attack Damage 198-454 and 201-463) may already prove it: the computation is to make before asking for a capture.
2. A weapon the character cannot use with the other hand EMPTY: attack rating and damage. No compared capture covers it: Eikar held a grimoire and Picsou held Grief. business-rules.md cites Eikard with Buriza (1251, 163-298, two identical lines), not compared with the application.
3. Enhanced defense of an own set bonus (rule 26 of TASK-197): the capture of Ilda does not prove it, no piece of Tal Rasha's set has one. An armour such as Milabrega's Robe or Sigon's Sabot is needed.
4. An aura together with an attack rating percent of the items or of a mastery: marked in business-rules.md, absent from the table "To check in the game" of RG-PERS-07.

Points of wording found by the reviewers, to settle with the documents of this task: the functional specification says that any unusable item in the other hand of a Barbarian keeps the one-hand damage of his two-handed sword without saying that only the shield is seen in the game; the fact "two identical lines with an unusable weapon and an empty other hand" left the table of RG-PERS-07; the mastery of the Warlock is "Levitation Mastery" in the specification and "Levitate" in business-rules.md; in the table "Weapon in hand", the row "a shield in the other hand" overlaps the row "a shield he cannot use"; the comparison of the advanced statistics leaves out what the skills give without naming the auras (Meditation of the mercenary).

Open points to ask the user when the task starts: which characters and items to use for cases 2 and 3 (a move in the real saves is done on his request only).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The open points are asked to the user through the question dialog before any work
- [x] #2 Each of the four cases is compared with a capture of the game, or with an existing capture when it proves it, and noted confirmed or wrong
- [x] #3 A rule found wrong gets its bug task
- [x] #4 business-rules.md and the table To check in the game of RG-PERS-07 say the same thing for each case, without the mark on a confirmed one
- [x] #5 The five points of wording are settled in the documents
- [x] #6 Every proven point of section 1 of the pass of 2026-12-29 is written as confirmed in the documents
- [x] #7 Each test of section 2 has a result in the notes: confirmed, wrong or left out by the user
- [x] #8 The rule of Warmth is found, or its disagreement stays described with the new captures
- [x] #9 The user has chosen what to do with the tests of section 3
- [x] #10 Every result of the checks in the game, right or different, is written in the document of its rule with its proof: the character, the weapon set and the values read (user request, 2026-12-29)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Two more points of wording, found while closing TASK-227 (2026-12-28): api.md, in the description of the sources of a damage, cites the rounding line for the physical damage and the poison only, while the fire, cold and lightning damage of a character can have one too; functional-specification.md (RG-PERS-06 and the table of the Character tab) and user-guide.md say that the lines that vary with the time of day in the game are left out, without saying that it is not checked whether the game shows them.

Three more points of wording (2026-12-28, reviewer of TASK-227): in business-rules.md the row "any other item in the other hand, usable or not" of the table "Weapon in hand" says "deduced from the game" and, read to the letter, covers the item of unknown base, which is a choice of the application; no document says that the bonuses of an item of unknown base count for nothing (the test checks it for the maximum damage); the user guide says that a rounding line can end each type, which is true for a character but not for the fire, cold and lightning damage of a mercenary.

## Complete pass of 2026-12-29: what is left to check in the game

Request of the user: one complete list, kept here. Source: every "to check", "not checked" and "deduced" of `business-rules.md` and `functional-specification.md`, on the branch of TASK-233. The expected values come from the application, on a copy of the saves of 2026-12-29. They are for a character in town, without mercenary and without aura, unless the row says so. They change when an item, a point or a level changes: calculate them again before the test if the character was played.

### 1. Already proven by a capture: only the documents are to correct

| Point | Proof |
| --- | --- |
| case 1 of the description: the enhanced damage of a weapon counts for this weapon only | the two Mosaic of Anjali have the same base (Scissors Quhab) and 223 % and 230 %. The game shows 198-454 and 201-463, as the application. With a shared percent the two lines would be the same |
| the bonus of attack rating against demons does not count | Urdyl holds Heart of the Oak (+100 against demons). The game shows 220, as the application, which leaves it out |
| base of the defense of a Paladin | Qarom, set I: 471 in the game and in the application, 30 of base |
| Levitation Mastery raises the attack rating and the damage | Eikrop, set I: 882 and 285-367, with +85 % and +61 % |
| the percent of a mastery adds to the percent of the items (attack rating) | Eikrop: 374 x (100 + 51 + 85) / 100 = 882 |
| two weapons: each button has its two lines | captures of Anjali (Blades of Ice and Claws of Thunder) and of Picsou |
| Enchant: attack rating, fire with Fire Mastery, red colour | confirmed earlier on Ella (EF-PERS on the skills with a duration) |

### 2. To do with the present items

**First choice: a rule that no capture shows**

| # | Character, set | What to do | What to read | Expected | Rule proven |
| --- | --- | --- | --- | --- | --- |
| 34 | Picsou, I | nothing, then Battle Orders | life, mana, stamina | 1707, 181, 1135, then 3750, 368, 1770 | percent of the life and of the mana of an active skill, with the 10 % of mana of an item |
| 35 | Picsou, I | Shout in addition | defense | 374, then 788 | Shout and Iron Skin add up |
| 36 | Picsou, I | Battle Command first, then Battle Orders and Shout | life, mana, stamina, defense | 3799, 372, 1862, 827 | Battle Command raises the skills cast after it |
| 37 | Eikard, II | Attack. Buriza-Do Kyanon is in red and the other hand is empty | attack rating, damage | 1251, 281-416 | case 2 of the description |
| 38 | Vara, I | Venom | Attack | 1667, 41-73 without Venom, 343-395 with it | Venom gives its length to the poison of the items |
| 39 | Eikrop, I | Venom, from the charges of Arachnid Mesh | Attack | 882, 285-367 without Venom, 425-538 with it | the poison percent of Trang-Oul's Claws counts twice in Venom |
| 40 | Qarom, II | Smite, without then with Holy Shield | damage, defense | 34-286 and 604, then 125-387 and 1661 | Smite with another shield |
| 41 | Qarom, II | Holy Fire on the right button | second line of damage | 514-1274 | rounding of the damage around the bearer |
| 42 | Valhara, II | Multiple Shot | attack rating, damage | 5549, 273-1169 (281-1169 would mean that the part is taken after the percents) | order of the 96/128 |
| 43 | Baltazar, I | Defiance on the right button | defense | 27, then 45 | percent of an aura on the defense |
| 44 | Zanya or Eikrud, I | with their mercenary, who has Defiance | defense | Zanya 1568, then 5331. Eikrud 1315, then 4734 | the same, from a mercenary |
| 45 | Eikrop, I | with his mercenary, who has Might | Attack | 485-622 | Might adds to the percent of a mastery |
| 46 | Eikrop, I | Hex: Bane | attack rating | 882, then 1832 | the percent of a hex adds to those of the items and of the mastery. The nearest test of case 4 without moving an item |
| 47 | Eikar or Eikrop, I | Consume (a demon is needed) | life | Eikar 1897, then 2081. Eikrop 1504, then 1804 | percent of the life of Consume |
| 48 | Eikrud, II | Battle Orders of Call to Arms, then the same after Battle Command | life, mana, stamina | 3254, 625, 1119 with both | a skill of an item. If Battle Command raises Battle Orders, the application is wrong |
| 49 | Azula, I | one cold armour at a time | defense | 1429 without, Frozen Armor 2357, Shiver Armor 2672, Chilling Armor 3186 | percent of defense of each armour |
| 50 | Zanya, I | Frozen Armor, then Chilling Armor | defense | 3136, then 4625 | the same, at a higher level |
| 51 | Anjali, II | Cloak of Shadows | defense | 308, then 403 | percent of defense of the skill |

**Second choice: another value of a calculation already confirmed**

| # | Character, set | Skill | Attack rating | Damage |
| --- | --- | --- | --- | --- |
| 52 | Anjali, I | Dragon Talon 13, Dragon Tail 11 | 4136, 2068 | 86-128, 181-315 |
| 53 | Baltazar, I | Blessed Hammer 25, without Concentration | none | 1709-1735 |
| 54 | Baltazar, I | Attack with Blessed Aim, with Concentration, with Might on the right button | 2415, 1050, 1050 | 3-6, 6-13, 3-7 |
| 55 | Clood, II | Fist of the Heavens 22, Holy Bolt 22 | none | 1836-1956, 2442-2750 |
| 56 | Kara, I | Nova 24 (Lightning Mastery and +5 % of an item: the sum of the two percents) | none | 1405-1959 |
| 57 | Valhara, II | Strafe 26 | 12452 | 438-1818 |
| 58 | Valhara, I | Guided Arrow 29 | none | 1390-9546 |
| 59 | Qarom, II | Zeal 25, Sacrifice 8, no aura on the right button | 3797, 1833 | 21-71, 22-76 |
| 60 | Tanya, I | Power Strike 32, Jab 13 | 4332, 2309 | 25-15662, 24-176 |
| 61 | Tanya, I | Poison Javelin 13 | 1439 | 41-193, then 1062-1187 |
| 62 | Picsou, I | Bash 7, Stun 7, Concentrate 7 | 2352, 2303, 2981 | right hand 116-234, 92-200, 104-253 |
| 63 | Eikar, I | Ring of Fire 29, Apocalypse 27 | none | 1250-1450, 6990-8000 |
| 64 | Urdyl, I | Molten Boulder 24, Fissure 24 | none | 1055-1230 (physical and fire), 1653-1722 |
| 65 | Yzurt, I | Twister 24, Hurricane 24 | none | 687-697, 1168-1283 |
| 66 | Nekryo, I | Teeth 6, Poison Explosion 25 | none | 7-9, 18079-20617 |
| 67 | Zanya, I | Glacial Spike 34, Ice Bolt 34, Frost Nova 15 | none | 2159-2280, 1558-1853, 250-295 |
| 68 | Azula, I | Fire Ball 7, Thunder Storm 13 | none | 88-115, 1533-2787 |
| 69 | Vara, I | Fire Blast 12, Shock Web 12 | none | 42-62, 1-73 |

**On the screen Advanced Stats**

| # | Character | What to read | Why |
| --- | --- | --- | --- |
| 70 | Azula, Ella, Kara, Zanya | "Regenerate Mana x%" | Warmth does not agree with the game on Ilda (75 % seen, 183 % by the rule). Several levels of Warmth are needed to find the rule: Azula 11, Ella 28 (20 points), Kara 9, Zanya 12 |
| 71 | Valhara, Lydia, Picsou | chance of critical strike, pierce | the successive rolls, the sum of the pierce |
| 72 | Anjali with Burst of Speed, Baltazar with Vigor | speeds, stamina | the sum of the speeds. Vigor gives 3337 of stamina to Baltazar |
| 73 | any character, by day then by night | a line that changes with the time | the four statistics that vary with the time of day |

**On a tooltip or on the panel of the mercenary**

| # | What | Expected |
| --- | --- | --- |
| 74 | panel of the mercenary of Baltazar, Eikrud or Eikrop: defense, damage | compare with the Mercenary tab |
| 75 | panel of the mercenary of Qarom: fire resistance | the 20 points of Qarom in Resist Fire raise the maximum of his mercenary by 20 |
| 76 | panel of the mercenary of Urdyl, with an elemental aura near | no element of the character in the damage |
| 77 | tooltip of the runeword Authority of Eikzar, in his stash | 47 of strength: the -15 % of a Hel rune in an armour |
| 78 | Throwing Mastery, tooltip | the order of its lines. No character has it today |

### 3. To do only with an item to move, or a character to create

A move in the real saves is done on the request of the user only.

| Rule | What is needed |
| --- | --- |
| case 3 of the description: enhanced defense of an own set bonus | Milabrega's Robe or Orb, Immortal King's Soul Cage or Detail. Sigon's Sabot has no such bonus in the tables. TotoXV has Immortal King's Soul Cage and Picsou wears Immortal King's Will: the bonus of the armour (+50 %) comes from its fifth level, so more pieces are needed |
| case 4 of the description: an aura and an attack rating percent of an item | an item with "x% Bonus to Attack Rating" on Baltazar with Blessed Aim, for example Herald of Zakarum, if his strength allows it |
| masteries of the axe, the mace, the pole arm and the spear | a Barbarian with a point in one of them |
| weapon that cannot be used and mastery | Picsou with a sword in red |
| normal damage (+400) with bare hands, with Smite, with a kick, on a mercenary | Grief in the other set, or on the mercenary |
| flat damage of the items for a kick | a charm with a maximum damage on Anjali |
| Vengeance with a weapon: base and rounding | a weapon that Clood can use |
| Blade Sentinel, Blade Fury | a weapon that Vara can use |
| Exploding, Immolation and Freezing Arrow, Fire Arrow, Ice Arrow | a bow that Lydia can use |
| fire, poison and auras with Lightning Bolt and with Dragon Tail | an item with fire or poison damage on Tanya, on Anjali |
| Echoing Strike with fewer points in Mirrored Blades | other points: 10 instead of 20 give 96 % |
| enhanced damage of a jewel in an armour or a helm (three readings) | the three jewels of the table of "Physical damage" |
| two poisons in one item | a Trident of Blight with a Tal rune |
| Hel rune in an item that is not a runeword | such an item: none in the saves of the characters |
| bonuses per level against demons or undead, percent of attack rating per level | such an item |
| Penetrate or Critical Strike with another weapon, Weapon Block with one claw | another weapon in hand |
| Rabies, Maul, Feral Rage, Fire Claws, Shock Wave, the shapes | a Druid with these skills |
| Leap Attack, Whirlwind, Double Swing, Frenzy, Double Throw, Throwing Mastery | a Barbarian with these skills |
| Inferno, Blaze, Fire Wall, Meteor, Miasma, Abyss | a Sorceress or a Warlock with these skills |
| Dragon Flight | a point in it |
| auras not listed above, Metamorphosis, Delirium | the skill or the item |
| resistances after one or two scrolls of Malah, state of a quest | a character at this point of the game |

### 4. The game does not show it: nothing to do

These points stay "deduced" in the documents. They are not tests.

- the symbols of the formulas and the meaning of the columns: they are proven one by one by the values above;
- the attack rating of a mercenary, and the values of its skills;
- a bonus "+N to Cold Skills", an item that raises the level of an item aura: no such item exists;
- the length of the elemental damage of a missile, the missiles of the monsters;
- the choices of the application, such as the item of an unknown base.

### 5. Order proposed to the user

1. First evening: 34 to 39. They prove the active skills and case 2.
2. Then 40 to 51, character by character.
3. 70, to find the rule of Warmth: the only known disagreement that is still open.
4. 52 to 69 when a character is played anyway.
5. The table of the items to move: the user chooses.

Correction of section 3, set bonuses read in `setitems.txt`: the own enhanced defense comes with 2 pieces for Milabrega's Robe (+100 %), 3 for Milabrega's Orb (+50 %), 4 for Immortal King's Detail (+100 %) and 6 for Immortal King's Soul Cage (+50 %). Milabrega's Robe with one other piece is the easiest test. The user has a French copy of this list, to tick while playing.

Added from TASK-233: capture 11 (Shock Wave of a werebear, the percent of the shape must not raise it), and the rounding of the diminishing values (Natural Resistance 2 gives 21 or 22), with a Barbarian who has this skill. The passive skills of Valhara are already confirmed by their tooltips: Critical Strike, Dodge, Avoid, Evade.

**Results of the checks in the game**

| Date | # | Result | Seen in the game |
| --- | --- | --- | --- |
| 2026-12-29 | 34 | right, confirmed by the user | Picsou, set I, Battle Orders: life, mana and stamina 1707 / 181 / 1135, then 3750 / 368 / 1770 |
| 2026-12-29 | 35 | right, confirmed by the user | Picsou, set I, Shout added: defense 374, then 788 |
| 2026-12-29 | 36 | right, confirmed by the user | Picsou, set I, Battle Command first, then Battle Orders and Shout: 3799 / 372 / 1862, defense 827 |
| 2026-12-29 | 37 | right, confirmed by the user | Eikard, set II, normal attack with Buriza in red and the other hand empty: 1251, 281-416 |
| 2026-12-29 | 38 | right, confirmed by the user | Vara, set I, normal attack: 1667, 41-73, then 343-395 with Venom |
| 2026-12-29 | 39 | right, confirmed by the user ("all of Eikrop") | Eikrop, set I, Venom by the charges of Arachnid Mesh: 882, 285-367, then 425-538 |
| 2026-12-29 | 45 | right, confirmed by the user ("all of Eikrop") | Eikrop, set I, with the aura Might of the mercenary: 485-622 |
| 2026-12-29 | 46 | right, confirmed by the user ("all of Eikrop") | Eikrop, set I, Hex: Bane: 882, then 1832 |
| 2026-12-29 | 47 | right, confirmed by the user ("all of Eikrop") | Eikrop, set I, Consume: life 1504, then 1804 |
| 2026-12-29 | 40 | right (two captures) | Qarom, set I instead of II. Without Holy Shield: Smite 3-15, defense 471. With Holy Shield cast from set I (level 9): Smite 66-89, defense 1153, as the rule gives at level 9: 471 x 2.45 = 1153, (1 + 20) x 3.19 = 66, (5 + 23) x 3.19 = 89. The sheet shows 86-108 and 1295 on set I, because it takes the level 11 of set II, the best one: this capture proves that the level is the one of the set in hand at the cast |
| 2026-12-29 | 41 | right (capture) | Qarom, set I instead of II: Holy Fire of level 29 gives 457-1144, as calculated. The attributes, life 1002, mana 223, stamina 432 and the resistances in Hell -40 / -37 / -41 / -38 are right too |
| 2026-12-29 | 42 | **different**, corrected by TASK-252 (two captures) | Valhara without her Annihilus. Set I: Magic Arrow 929-6312 and 7864, Multiple Shot 884-6066 and 5446, as calculated. Set II with her aura Fanaticism: Attack 312-1301 and 6632, as calculated; Multiple Shot 293-1220 and 6632, the application gives 285-1220 |
| 2026-12-29 | 43 | right, confirmed by the user | Baltazar, set I, Defiance on the right button: defense 27, then 45 |
| 2026-12-29 | 50 | right, confirmed by the user | Zanya, set I: defense 1568, 3136 with Frozen Armor, 4625 with Chilling Armor |
| 2026-12-29 | 44 | right for Zanya, confirmed by the user; Eikrud left | Zanya, set I, with the aura Defiance of her mercenary: defense 5331 |
| 2026-12-29 | 44 | right for Eikrud too, confirmed by the user | Eikrud, set I, with the aura Defiance of his mercenary: defense 1315, then 4734 |
| 2026-12-29 | 48 | right, confirmed by the user ("Eikrud confirmed") | Eikrud, set II, Battle Command then Battle Orders of Call to Arms: 3254 / 625 / 1119. Battle Orders alone was asked too: the user did not say what it gives |
| 2026-12-29 | 49 | Frozen Armor right (capture); Shiver and Chilling left | Azula, Frozen Armor cast from set I: defense 2286. This is level 7: 1429 x 1.60 = 2286. The sheet gives 2357, with the level 8 of set II (Lidless Wall). Left at level 7: Shiver Armor 2586, Chilling Armor 3058. Second proof, after the check 40, that the level is the one of the set in hand at the cast |
| 2026-12-29 | 70 | to read, values that tell the rules apart | Regenerate Mana, with all the levels / with the points only / with level 1: Azula 157 / 85 / 37 (set I), Kara 161 / 101 / 65, Ella 354 / 258 / 30, Zanya 162 / 30 / 30 (set I) |
| 2026-12-29 | 49 | right for the three armours (one capture, two readings confirmed by the user) | Azula, set I, level 7: Shiver Armor 2586, Chilling Armor 3058 and 37-43 of damage, all as calculated |
| 2026-12-29 | 70 | **different**, rule found, TASK-253 (capture) | Azula, set I, in town: Regenerate Mana 85 % = 7 of the items + 78 for her 5 points in Warmth. The application gives 157 %. The 13 other whole lines of the screen are right |
| 2026-12-29 | 51 | right, confirmed by the user | Anjali, set II, Cloak of Shadows: defense 308, then 403 |
| 2026-12-29 | 72 | **different**, TASK-254 (capture) | Anjali, set II, two Mosaic: +60 % of attack speed and 7 % of life stolen, the application gives 80 % and 14 %. The rest is right: Dragon Talon 98-146 and 5362 (level 17), defense 308, life, mana, stamina, attributes, resistances and the other lines. Burst of Speed adds nothing to the lines of speed: the application shows it apart, 41 % and 47 % |
| 2026-12-29 | 52 | Dragon Talon right (same capture, set II instead of I); Dragon Tail left | 98-146 and 5362 at level 17 |
| 2026-12-29 | 72 | rule found for TASK-254 (two captures) | Picsou, set I. Shadowfang right, Suicide Branch left: 9 % of life and mana stolen. Weapons exchanged: both lines disappear, the other visible lines do not change. The statistics on the hits come from the right hand only. Berserk shows 127-356 and 6417 / 5566, then 155-316 and 5566 / 6417: not compared yet, the save read held no weapon in set I |
| 2026-12-29 | 72 | right (same two captures) | Picsou, set I, Berserk level 26 with two weapons: Shadowfang 127-356 and 6417, Suicide Branch 155-316 and 5566. The game shows the damage of the right hand only, and the two attack ratings, right hand first |
| 2026-12-29 | 71 | the part of the items is right, the totals cannot be read on the screen (two captures) | Valhara, set I. The game shows +33 % Deadly Strike and +33 % Piercing Attack: the items alone (Highlord, Razortail). It counts neither Critical Strike 15 (63 %) nor Pierce 8 (65 %), and shows no total. So 75 % and 98 % stay a computation of the application: the successive rolls and the sum of the pierce are not proven. All the other lines, the attributes, life, mana, defense and resistances are right. Magic Arrow 929-6312 and 7864, Multiple Shot 884-6066 and 5446 are right too |
| 2026-12-29 | 72 | right (capture) | Baltazar with Vigor: stamina 3337, Heal Stamina Plus 525 %, Blessed Hammer 1709-1735 (level 25). Attributes, life 1379, mana 169, defense 27, resistances and the other lines are right too. The game shows no line for the speed of Vigor: the application adds it apart, +43 % |
| 2026-12-29 | 73 | left out: it cannot be tested | In the tables of the game 3.4, only two suffixes use a property by time of day, "of Dawn" and "of Sunlight". Their `spawnable` is empty and their `frequency` is 0 in `magicsuffix.txt`, so no item gets them. No unique, set, runeword, gem nor recipe uses such a property |
| 2026-12-29 | 74 | Baltazar: right, Eikrud and Eikrop left | Ilzan, level 86, without a weapon: damage 184-208, defense 2303, life 1956, strength 207, dexterity 155, resistances 73 / 75 / 73 / 73 in Hell. All equal to the application. The panel shows the normal attack, not Jab (214-243) |
| 2026-12-29 | 75 | without the aura: right; with Resist Fire: left | Mercenary of Qarom, level 82, in the camp, with a helm only: damage 159-182, defense 1368, life 1770, strength 185, dexterity 149, four resistances at 64 in Hell. All equal to the application. His aura Might does not show in the damage there. The maximum of the fire resistance cannot be seen at 64: Resist Fire must be active, out of the town |
| 2026-12-29 | 75 | right | Mercenary of Qarom with Resist Fire 23 of Qarom active: fire resistance 95, as the application. The 20 points of Qarom raise the maximum by 20. The damage stays 159-182: Might of the mercenary does not show. To see with the mercenary of Eikrop, near a monster, his aura visible |
| 2026-12-29 | 74 | Eikrud without the aura: right | Jemali, level 96, with Infinity, Chains of Honor and Cure: damage 894-3319, defense 2779, life 2383, strength 229, dexterity 170, resistances 75 in Hell. All equal to the application without the aura Defiance. With the aura, the application gives 10004 of defense: not seen yet |
| 2026-12-29 | 74 | Eikrop without the aura: right | Zanarhi, level 97, with Insight, Fortitude and Andariel's Visage: damage 957-4923 (877-4818 physical, 5-30 fire, 75 poison), defense 4753, life 2419, strength 245, dexterity 177, resistances 75 / 75 / 80 / 85 in Hell. All equal to the application without the aura Might. With the aura, the application gives 1297-6790: not seen yet |
| 2026-12-29 | – | Eikrop, set I: right | Character screen in the camp: damage 285-367, attack rating 882, defense 1210, life 1504, mana 276, stamina 582, strength 110, dexterity 64, vitality 405, energy 65, resistances 27 / 15 / -26 / 2 in Hell. All equal to the application without the aura Might of the mercenary. So this aura does not reach the character in the camp |
| 2026-12-29 | 74 | Eikrop with the aura: right | Zanarhi with his aura Might 22 visible at his feet, in the camp: damage 1297-6790, as the application. The other rows do not change. So the panel counts the aura of the mercenary, in the camp too. This corrects the row of the Character screen of Eikrop above: in that capture no aura shows at the feet of Eikrop, so the aura did not reach him. The camp is not the reason |
| 2026-12-29 | 74 | Eikrud with the aura: right. Check 74 done | Jemali with his aura Defiance 20 active, out of the town: defense 10004, as the application. The other rows do not change |
| 2026-12-29 | 77 | right | Authority on a Mage Plate of Eikzar: 47 of strength, Requirements -15%. 55 - 8 (55 x 15 / 100 truncated). The -15 % of a Hel rune in a body armour is confirmed |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The rules of the character sheet were compared with captures of the game. Every result is written beside its rule, with the character, the weapon set and the values read.

- Four differences were found and corrected in 1.10: TASK-252 (part of the weapon of Multiple Shot), TASK-253 (Warmth), TASK-254 (two weapons), and the test made possible by TASK-255 (exchange of the two weapons). They were merged by e06d03d27.
- The enhanced defense of an own set bonus was not compared: it needs an armour of a set that the user does not wear. The rule stays marked "to check".
- User decision of 2026-12-29: the task is closed. The checks left, all optional, are in doc/procedures/game-checks.md.

No code in this task itself. Runners green on the code of the four tasks: 4148 Rust tests, 4730 front-end tests. Ships in 1.10.
<!-- SECTION:FINAL_SUMMARY:END -->
