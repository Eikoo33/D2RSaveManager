---
id: TASK-233
title: 'Game check: attack rating and damage of the selected skills'
status: Done
assignee: []
created_date: '2026-12-28T17:53:13Z'
updated_date: '2026-12-29T14:11:34Z'
labels:
  - game-data
  - backend
milestone: m-15
dependencies:
  - TASK-220
type: game-check
ordinal: 241000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-220 gives the attack rating and the damage of the skill of each button, and of the skills of the mercenary. Only the auras of Clood were compared with captures of the game. The other values come from the tables of the game and are marked "to check" in business-rules.md. This task compares them with captures (user decision, 2026-12-28: a task of its own).

The values below come from the reference saves. The user's real characters may have changed since: read the value of the sheet at the time of the capture. Out of town, no party, no other active skill. A capture shows the Character screen with the skill on its button.

First, the captures that check a whole family of formulas:

| # | Character | Skill | Attack rating | Damage | What it checks |
| --- | --- | --- | --- | --- | --- |
| 1 | Picsou, set I | Berserk 25 | 6195 / 6195 | 807-933 and 402-503 | a hit with two weapons, damage converted to magic |
| 2 | Ilda, set I | Chain Lightning 28 | none | 15-6314 | a spell with synergies and mastery |
| 3 | Baltazar, set I, Concentration on the right button | Blessed Hammer 25 | none | 4658-4730 | the effect of Concentration. With another aura: 1709-1735 |
| 4 | Valhara, set I | Strafe 29 | 12939 | 1400-9613 | a hit with a bow |
| 5 | Valhara or any amazon | Multiple Shot | see the sheet | none given | what its share of 96/128 of the weapon applies to |
| 6 | Anjali, set I | Dragon Talon 17, Dragon Tail 15 | 5208, 2527 | 12-31, 35-96 (28-77 of fire included) | the kicks |
| 7 | Anjali, set I | Fists of Fire, Royal Strike | 4327 | 178-377 and 181-386, 198-454 and 201-463 | the charge-up skills |
| 8 | Clood, bare hands | Vengeance 3, Sanctuary 3 | 798, none | 4-13, 17-50 | a hit with elements, the aura without a capture |
| 9 | Qarom, set II | Smite 6, without then with Holy Shield 11 | none | 34-293, 125-394 | the shield and Holy Shield |
| 10 | Eikar, set I | Flame Wave 29 | none | 1085-1450 per second, 2772-3101 at once | a damage that lasts |
| 11 | a werebear druid | Shock Wave | none | see the sheet | the percent of the shape does not raise it |

The full list of values, second weapon sets and mercenaries included, is in the notes of TASK-220.

Points of rule to settle with the captures:

- the skills without a value: Hunger, Thorns, Lightning Bolt, Blade Fury, Echoing Strike, Blade Sentinel, Blade Shield;
- Charged Strike and Lightning Strike: the game may show the lightning alone;
- an aura that an item gives, put on a button;
- rounding of the diminishing values: Natural Resistance level 2 gives 21, or 22;
- order of the weapon sets: set I of Baltazar shows Blessed Hammer and Concentration;
- the mercenary: the game shows its normal attack only, so few values can be compared. Jab with a polearm, no synergy, no damage with a percent of the element.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each of the eleven captures of the description is compared with the sheet, and its result is noted in the task
- [x] #2 A value that differs from the game is corrected with a test on a reference save, or gets its own bug task
- [x] #3 business-rules.md no longer says to check for what the captures confirm
- [x] #4 Each skill without a value either gets its rule from a capture, or keeps its reason in business-rules.md
- [ ] #5 The values of the passive skills (TASK-219, table of the notes) are compared with the game, and the rules to check on the critical strike and the pierce are confirmed or corrected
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
Values of TASK-219 to check too (user decision, 2026-12-28). The tooltip of a skill in the skill tree gives its own chance at its current level.

| # | Character | Weapon set | What to capture | Value of the sheet |
| --- | --- | --- | --- | --- |
| 12 | Valhara | I or II | tooltips of Critical Strike, Dodge, Avoid, Evade, Pierce | level 15: 63 %; 7: 42 %; 7: 50 %; 7: 42 %; 8: 65 % |
| 13 | Picsou | I, two swords | tooltips of Blade Mastery and Increased Speed | level 6: 19 % of critical strike; level 6: +30 % |
| 14 | Picsou | II, two wands | tooltip of Increased Speed | level 8: +33 % |
| 15 | Anjali | I, two claws | tooltips of Claw Mastery and Weapon Block | level 7: 14 % of critical strike; level 7: 46 % |
| 16 | Valhara, Picsou | I | Advanced Stats screen of the game: is there a line for the critical strike, the Deadly Strike or the pierce, and which value | Valhara 75 % (63, then 33 of the rest) and 98 % (65 + 33); Picsou 35 % (19, then 20 of the rest) |

Points of rule to settle, when a capture allows it:

- the critical strike and the Deadly Strike are two successive rolls, and the chances to pierce add up;
- with two weapons, the Deadly Strike and the pierce of both weapons count together, or those of the weapon that hits alone (Picsou: his 20 % come from one of his two swords);
- two weapons of different masteries: each hit has the mastery of its own weapon;
- the chance of Throwing Mastery only counts for the throws.

Capture of the user, 2026-12-29: Anjali in town, tab II of the game, two Mosaic claws, no active skill.

| Value | Game | Application | Result |
| --- | --- | --- | --- |
| Attack damage, two claws | 198-454, 201-463 | the same | confirmed |
| Attack rating, two claws | 1608, 1608 | the same | confirmed |
| Dragon Talon 17, attack rating | 5362 | 5208 | wrong |
| Dragon Talon 17, damage | 98-146 | 12-31 | wrong |

Rules that give the values of the game exactly:

| Value | Rule found | Computation |
| --- | --- | --- |
| attack rating of a kick | the percent of attack rating of ONE Mosaic claw (20 %) counts too. The application leaves out the two claws | 766 x (100 + 580 + 20) % = 5362 |
| damage of a kick | strength and dexterity give a base damage: from (strength + dexterity - 20) / 4 to (strength + dexterity - 20) / 3. The percent of the skill raises it, the percent of the strength does not. The damage of the boots, as calculated today, is added | 160 / 4 = 40, 160 / 3 = 53; x 217 % = 86 and 115; + 12-31 of the boots = 98-146 |

- A kick without boots would then have a damage: the application gives none today.
- The formula of the base comes from this capture and from what is known of the older versions of the game. No table gives it. A second capture (Dragon Tail, or other attributes) would confirm it.
- The elemental damages do not count, as the application says. The game still draws the damage of the kick in blue, the colour of a cold damage. The application draws it without a colour: to check.
- Which claw gives its 20 % is not known: both give the same.
- The damage of Dragon Tail and Dragon Flight follows the same rule, so it is to correct too.

Capture of the user, 2026-12-29: Clood on the tab I of the game, Herald of Zakarum that he cannot use, bare hands.

| Value | Game | Application | Result |
| --- | --- | --- | --- |
| Fist of the Heavens 22, damage | 1836-1956 | 1836-1956 | confirmed |
| strength, dexterity, stamina, life, mana | 34, 94, 572, 1477, 267 | the same | confirmed |
| resistances in Hell | -56, -70, -59, -70 | the same | confirmed |

The game shows no attack rating for Fist of the Heavens. The synergy of 20 points in Holy Shock is so confirmed for this skill.

Tooltip of Dragon Talon of Anjali, capture of the user, 2026-12-29: level 17, 3 kicks, attack rating +580 %, kick damage +117 %. The two percents of the application are confirmed. The error is only in the claw left out and in the base damage of the kick.

Still wanted: Dragon Tail 15 of Anjali on a button. With the rules found, the sheet would show an attack rating of 2681 and a damage of 239-366 (application today: 2527 and 35-96).

Left to check in the game after TASK-235 (rules marked "to check" in business-rules.md):

| Case | What to look at |
| --- | --- |
| Feral Rage at its maximum charge | 52 % of life stolen at level 20 in the application, 88 % in its description |
| Venom with a percent of poison damage | the percent counts twice in the application; effect on the poison of the items |
| Holy Fire, Holy Freeze with a percent of their element | the percent counts twice, as for Holy Shock |
| Fire damage of the items with Fire Mastery and a percent of an item | the two percents are added |
| Holy Shield, Cloak of Shadows | their percent applies to the whole defense |
| Lycanthropy without a level | what the shape gives |
| Berserk with Concentrate | whether both count |
| Battle Command | whether it raises itself |
| Attack and run / walk speeds | whether the bonuses of the skills are added |
| Equipment changed after the cast | whether the skill stays active |
| Frenzy | two weapons to throw, one weapon |

**Skills cast by the items (TASK-241, TASK-242), left to check in the game**

| Rule | How |
| --- | --- |
| Battle Command does not raise the level of a skill cast by an item | a character with Battle Command and such an item |
| the synergies and the masteries of the character count for a skill cast by an item | Enchant of an item on a Sorceress with Fire Mastery |
| Mark of the Wolf, Mark of the Bear | Metamorphosis, on a Druid |
| Delirium | the user does not have the item |
| a mercenary does not use the charges of its items | a mercenary with such an item |

Captures of the user, 2026-12-29: Dragon Tail 15 of Anjali on a button, tab II, and its tooltip (level 15, attack rating +230 %, fire damage +330 %). They replace the line "Still wanted: Dragon Tail 15".

| Value | Game | Application today | Rules of the first capture | Result |
| --- | --- | --- | --- | --- |
| attack rating | 2681 | 2527 | 2681 | rule confirmed |
| damage | 222-386 | 35-96 | 239-366 | base confirmed, two rules of the elements to change |

| Part of the damage of Dragon Tail | Minimum | Maximum |
| --- | --- | --- |
| base of the strength and the dexterity: (82 + 98 - 20) / 4 and / 3 | 40 | 53 |
| boots 4-10, with the percent of the strength (98 %) | 7 | 19 |
| fire: 330 % of the kick (47 and 72), without the fire skill damage of the items (24 %) | 155 | 237 |
| cold of the items, with their percent | 18 | 54 |
| lightning of the items, with their percent | 2 | 23 |
| total | 222 | 386 |

- The fire skill damage of the items does not raise the fire of Dragon Tail on the character screen.
- The cold and the lightning of the items count for Dragon Tail. They do not count for Dragon Talon (98-146 is the physical damage alone).
- No capture shows Dragon Flight. It has no element of its own, like Dragon Talon: its damage is deduced from the one of Dragon Talon.
- The two totals of Dragon Tail and the two of Dragon Talon are found exactly with one same base.

**Kicks corrected**, on the branch `feature/active-skills`: work `a709feec`, merge `14fb84e9`. Runner: GATES OK, 4093 passed. Mutants of the diff: 119, 0 missed. The save of Anjali gives the values of the two captures.

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | the percent of attack rating of a kick comes from the weapon of the right hand, else from the one of the left hand | orchestrator, to check |
| 2026-12-29 | Dragon Flight has no elemental damage, like Dragon Talon | orchestrator, to check |
| 2026-12-29 | the poison, the fire of the items and the elements of the auras and of the active skills count for Dragon Tail | orchestrator, to check |
| 2026-12-29 | without boots, the flat damage of the items counts, without the percent of the strength | developer, to check |
| 2026-12-29 | the elemental damage of the weapon in hand does not count for Dragon Tail | developer, to check with a claw that has one |

| Left to check | How |
| --- | --- |
| colour of the damage of a mercenary when one of its items casts Enchant (red is not applied for now) | a mercenary with such an item |
| colour of the damage of a kick: the game draws Dragon Talon in blue, although its cold damage does not count | the captures of Anjali already show it: the application must decide |

Work goes on in the branch `feature/game-checks`, created from `main` after the merge `0d2e37d5`.

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | the damage of a kick takes the colour of the normal attack, as the game does | user |
| 2026-12-29 | a picture of the active skills of the mercenary of Ilda in the guide | user |

Captures of the user, 2026-12-29, in town, without an active skill:

| Character, tab | Skill | Game | Application | Result |
| --- | --- | --- | --- | --- |
| Valhara, I | Strafe 29 | 12939, 1400-9613 | the same | confirmed |
| Valhara, I | Multiple Shot 29 | 5446, 884-6066 | 5446, no damage | rule found |
| Eikar, I | Ring of Fire 29 | 1250-1450 | the same | confirmed |
| Eikar, I | Flame Wave 29 | 2772-3101 and 1085-1450 | the same | confirmed |

Rule of Multiple Shot: the part of 96/128 applies to the total, elemental damages included, and is rounded once. (108 x 1076 % + 17) x 0.75 = 884 and (744 x 1076 % + 83) x 0.75 = 6066. The 1076 % hold the 240 % of the synergy of Guided Arrow.

| Skills that keep a part of the weapon and have a damage of their own | Who has them |
| --- | --- |
| Blade Fury, Blade Sentinel, Blade Shield (level 31) | Vara |
| Lightning Bolt 24, with Charged Strike and Lightning Strike 32 | Tanya |
| Echoing Strike 27 | Eikrop, tab I |

| Character, tab | Skill | Game | Application | Result |
| --- | --- | --- | --- | --- |
| Baltazar, I, Concentration 20 | Blessed Hammer 25 | 4648-4719 | 4658-4730 | rounding found |
| Vara, II | Attack | 1667, 41-73 | the same | confirmed |
| Vara, II | Blade Shield 31 | 1667, 975-1144 | 1667, no damage | rule found |

- Blessed Hammer: whole points of the skill (1709-1735), then half of the percent of Concentration, rounded down (172 %).
- Blade Shield: its own damage counts in full, 189-218 with 400 % of synergies = 945-1090. Only the damage of the weapon has the part of 96/128: 30 and 54. Blade Sentinel and Blade Fury follow by deduction.

| Character, tab | Skill | Game | Application | Result |
| --- | --- | --- | --- | --- |
| Eikrop, I | Attack | 882, 285-367 | the same | confirmed |
| Eikrop, I | Echoing Strike 27 | 1892, 1609-2397 | 1892, no damage | rule found |

Echoing Strike: ((own damage 127-194 with 200 % of synergies) + base of the weapon 80-102 x 116/128 rounded down) x 355 % + elements. (381 + 72) x 3.55 + 1 = 1609 and (582 + 92) x 3.55 + 5 = 2397. The "Damage %" of its tooltip does not count on the character screen.

| Character, tab | What | Game | Application | Result |
| --- | --- | --- | --- | --- |
| Tanya, I | strength, dexterity, vitality, energy | 62, 106, 473, 33 | the same | confirmed |
| Tanya, I | life, mana, stamina, defense | 1655, 237, 630, 324 | the same | confirmed |
| Tanya, I | resistances in Hell: fire, cold, lightning, poison | -28, -5, -61, -23 | the same | confirmed |
| Tanya, I | Titan's Revenge (dexterity 109 asked, she has 106) and Spirit | red background | unusable | confirmed |
| Tanya, I | Charged Strike 32 with the unusable javelin | name of the skill, no value, red button | values of the bare hands: physical 1-19, cold 19-54, lightning 1-90, and 10-6191 apart | to correct |
| Tanya, I | Lightning Bolt 24 with the unusable javelin | name of the skill, no value, red button | no value (damage not known) | the rule of its damage is still to find, with a usable javelin |

Cause: a melee skill accepts the bare hands whatever its `itypea1` (section "Weapon of a selected skill" of business-rules.md, confirmed for Attack only). Charged Strike asks for `spea`: the capture shows that the bare hands do not suit it. Still to check before the correction: a skill whose `itypea1` is `mele` (Berserk, Zeal) with bare hands.

Second capture of Tanya, weapon set I: Superior Short Spear (one hand 2-14, thrown 10-23), the rest unchanged. The two skills show a damage and no attack rating.

| Skill | Game | Calculation | Result |
| --- | --- | --- | --- |
| Charged Strike 32, first value | 24-198 | physical 4-54 (2-24 x 226 %), cold 19-54, lightning 1-90: 24-198, computed by hand | the rule is confirmed: the elements of the items are in the hit |
| Charged Strike 32, second value | 1-6191 | 10-6191 | maximum confirmed, apart from the hit. The minimum is not raised by the synergies nor by the percent of the element: to correct |
| Lightning Bolt 24 | 18-1752 | own lightning 1-532, 240 % of synergies, 21 % of the items: maximum 2188 | rule not settled, see below |

Lightning Bolt: the maximum is 3/4 of 2336 = 2188 + 148. Two readings of the 148:

| Reading | Maximum | Minimum | Without the belt (Razortail) |
| --- | --- | --- | --- |
| 3/4 of the hit of the spear (198), then 3/4 of the total | 1752 | 14, does not fit | maximum about 1739 |
| 4 + the elements 54 + 90 (the physical part is nearly absent) | 1752 | 18 | maximum about 1752 |

The capture without the belt decides. Another one is needed to know whether the minimum of every lightning spell stays at 1: Chain Lightning of Ilda (application: 15-6314).

Capture of Qarom, weapon set I: Strong Tower Shield alone (Smite damage 1-5), no weapon, Holy Shield not active.

| What | Game | Application (rule) | Result |
| --- | --- | --- | --- |
| attributes, life, mana, stamina, resistances in Hell | 159, 154, 266, 31, 1002, 223, 432, -40 / -37 / -41 / -38 | the same | confirmed |
| Holy Fire 29 | 457-1144 | the same | confirmed |
| Smite 4 | 3-15, no attack rating | 3-22 | to correct: the +2 maximum damage of a charm does not count. (1-5) x 319 % = 3-15 |
| Smite without a shield | no line (said by the user) | no value | confirmed |

Correction given to the agent of `wt/hammer`. The flat damage of the items in the kicks stays to check.

Second capture of Qarom, weapon set I: the same, with Captain's Grand Charm of Quality (+2 maximum damage, +1 to Offensive Auras) out of the inventory.

| What | Game | Conclusion |
| --- | --- | --- |
| Smite 4 | 3-15, unchanged | the flat damage of the charm does not count in Smite: proved by the comparison |
| Holy Fire, one level less (28) | 428-1080 | the charm did count before. (The rule gives the same value) |

Third capture of Tanya, weapon set I: Superior Short Spear, without the belt Razortail (dexterity 91, no +10 maximum damage).

| Skill | With the belt | Without the belt | Rule |
| --- | --- | --- | --- |
| Charged Strike 32, first value | 24-198 | 24-173 | confirmed in both cases |
| Charged Strike 32, second value | 1-6191 | 1-6191 | the minimum is not raised: to correct |
| Lightning Bolt 24 | 18-1752 | 17-1734 | found, see below |

Lightning Bolt: (thrown physical damage + lightning of the items, without their percent + own lightning) x 96/128, rounded down.

| Case | Physical, thrown | Lightning of the items | Own lightning | Total x 3/4 |
| --- | --- | --- | --- | --- |
| with the belt, 225 % | 22-74 | 1-75 | 1-2188 | 18-1752 |
| without the belt, 214 % | 21-49 | 1-75 | 1-2188 | 17-1734 |

- The thrown damage of the javelin counts, not its one-hand damage.
- The cold of the items (19-54) does not count.
- The 21 % of lightning skill damage raise the own lightning, not the 1-75 of the Griffon's Eye.
- The minimum of the own lightning stays at 1.
- The two readings of the previous note were both wrong.

Capture of Picsou, weapon set II (two Suicide Branch), Barbarian level 75, in town.

| Skill | Game | Application | Result |
| --- | --- | --- | --- |
| Attack | 968 twice, 85-158 twice, green | the same | confirmed |
| Berserk | attack rating 5711 twice, damage 157-318 once, green | 5711 and 157-318 for each weapon | values and colour confirmed. The game shows a single damage: which weapon gives it is to check with two different weapons (weapon set I) |

Berserk has `descdam` 7 and `descatt` 2. Attack has `descdam` 1. So the calculation 7 may show the damage of one weapon only.

Capture of Picsou, weapon set II emptied: bare hands.

| Skill | Game | Rule | Result |
| --- | --- | --- | --- |
| Attack | 968, 75-134, green | elements 74-132 + 1-2 of the bare hands x 148 % | confirmed |
| Berserk, two levels less without the wands | 5420, 84-152, green | the values of the bare hands with the percents of the skill: elements 74-132 + 10-20 | confirmed: a skill whose `itypea1` is `mele` works with bare hands |

With the capture of Tanya (Charged Strike, `spea`, shows no value), the rule of the bare hands is settled: a skill that accepts any weapon (`weap`), any melee weapon (`mele`) or names no type works with bare hands. A skill that names a kind of weapon does not. Only the case `spea` is seen in the game, the other kinds are deduced.

Capture of Picsou, weapon set I: Shadowfang in the right hand (left side of the screen), Suicide Branch in the left hand.

| Skill | Right hand: Shadowfang | Left hand: Suicide Branch | Result |
| --- | --- | --- | --- |
| Attack | 1819, 92-199 | 968, 85-158 | two lines each. The left hand is as with the two wands. The right hand has one level more of mastery than in the save: 1819 instead of 1742 |
| Berserk | 6417, 127-356 | 5566, no damage shown | the single damage is the one of the right hand: elements 84-162 + (4-18) x about 1080 % |

So a skill of the calculation 7 (`descdam`) shows the attack rating of each weapon (`descatt` 2) but the damage of the right hand only. The other calculations are not seen.

Capture of Ilda, weapon set I, in town.

| Skill | Game | Application | Result |
| --- | --- | --- | --- |
| Attack | 175, 74-449, yellow | the same | confirmed |
| Chain Lightning 28 | 4-6314, on the screen and in its tooltip | 15-6314 | maximum confirmed. Minimum to correct: 1 x 4.86 (Lightning Mastery) = 4, without the 224 % of synergies |

The same rule gives the minimum of 1 of Charged Strike and of Lightning Bolt (1 x 1.21). To settle: is it true for every skill of lightning, or only when the minimum of the table never grows (`EMinLev` 0)? Tooltips of Ilda that decide:

| Skill | Synergies on the minimum | Without them |
| --- | --- | --- |
| Charged Bolt 28 | 261-283 | minimum about 118 |
| Nova 24 | 841-1173 | minimum about 801 |
| Lightning 28 | 26-12783 | 4-12783 |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | With two weapons, a skill of the calculation 7 shows an attack rating per weapon and the damage of the right hand only, as the game does | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | Replaces the decision above on two weapons: the application keeps the damage of each weapon for a skill such as Berserk. The game shows the right hand only. The documents say it | user |

Three captures of Ilda, weapon set I, on the screen and in the tooltips.

| Skill | Game | Application | Result |
| --- | --- | --- | --- |
| Charged Bolt 28 | 261-283 | the same | confirmed: the synergy raises the minimum |
| Nova 24 | 841-1173 | the same | confirmed: the synergy raises the minimum |
| Lightning 28 | 4-12783 in the tooltip, 4-13K on the screen | 26-12783 | maximum confirmed, minimum to correct |

Rule: the synergies do not raise the minimum of a skill whose minimum in the table is 1 and never grows (`EMinLev` 0): Lightning, Chain Lightning, Charged Strike, Lightning Bolt are seen. The percent of the element raises it. The game shortens a value from 10000 on its screen (13K).

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | The magic damage stays orange in the application. The game shows it in blue | user |

Two captures of Anjali, weapon set II (two Mosaic), in town, without a charge.

| Skill | Game | Application | Result |
| --- | --- | --- | --- |
| Fists of Fire 34 | 4327 twice, 198-454 and 201-463, blue | 4327 twice, 178-377 and 181-386 | attack rating confirmed. Damage to correct: the elemental damages of the items count (cold 18-54, lightning 2-23) |
| Phoenix Strike 34 | 4327, 198-454 | 4327, 198-454 for the right hand, 201-463 for the left hand | confirmed. The game shows the right hand only |
| Dragon Claw 15 | 4596 twice, 357-790 and 362-806 | the same | confirmed |
| Tiger Strike 15 | 2872, 198-454 | 2872, 198-454 for the right hand, 201-463 for the left hand | confirmed. The game shows the right hand only |

- The calculation 20 (Fists of Fire, Claws of Thunder, Blades of Ice) keeps the elemental damages. Seen for Fists of Fire, deduced for the two others.
- The calculations 5 and 18 show the damage of the right hand only, as the calculation 7. The application keeps both (user decision, 2026-12-29).
- Defense 308, stamina 788, life 1764, mana 249.

Increments of the corrections, on `feature/game-checks`:

| Increment | Work | Merge | Runner | State |
| --- | --- | --- | --- | --- |
| Colour of the kicks | `d219a55f` | `0f2f6215` | front end: 4602 passed, coverage and build OK | merged |
| Blessed Hammer with Concentration | `24b2448d` | see the branch, merge of `wt/hammer` | verify without mutants: GATES OK, 4098 passed, 2 ignored | merged |
| Smite without the flat damage of the items | `84478585` | the same merge | the same run | merged |
| Multiple Shot, blades, Echoing Strike, Lightning Bolt, minimum of the lightning, bare hands | `wt/multiple-shot` | | | in progress |
| Fists of Fire with the elemental damages | `wt/charges` | | | in progress |

Two captures of Qarom, weapon set I, Strong Tower Shield alone, before and after Holy Shield 9 is cast.

| Value | Before | After | Rule | Result |
| --- | --- | --- | --- | --- |
| Smite 4 | 3-15 | 66-89 | (1-5 of the shield + 20-23 of Holy Shield) x 319 % | confirmed: the percents raise the damage of Holy Shield too |
| Defense | 471 | 1153 | 471 x (100 + 145) % | confirmed: Holy Shield raises the whole defense |
| Holy Shield on a button | no value | no value | a skill without damage | confirmed |

Capture of Nekryo, weapon set I, a dagger bought or picked up in the right hand.

| Skill | Game | Application | Result |
| --- | --- | --- | --- |
| Poison Nova 25 | 3671-3925, green | the same | confirmed: first poison spell compared |
| Poison Dagger 25 | 1561, 10K-11K, green | 1561, 10119-10684, computed without the dagger | attack rating confirmed, damage consistent with the short form of the screen |
| Poison Dagger without a dagger | nothing (said by the user) | the values of the bare hands | to correct: `knif` does not work with bare hands. It confirms the rule deduced from `spea` |

The screen rounds to the nearest thousand from 10000: 10684 gives 11K, 12783 gives 13K.

Capture of Clood, weapon set I, bare hands (a shield that he cannot use), in town.

| Skill | Game | Application | Result |
| --- | --- | --- | --- |
| Vengeance 3 | 798, 4-14, yellow | 798, 4-14 | values confirmed. Colour to settle: the cold of the skill (0-1 here) should make it blue by our rule |
| Sanctuary 3 | 17-50, blue | 17-50, orange | values confirmed. The magic damage stays orange (user decision) |

Colour of Vengeance, two readings: the game drops a cold damage below one point, or it looks at the elements of the items only (here lightning 1-6), without the three parts of the skill. The weapon set II, whose cold part is larger, decides: blue for the first reading, yellow for the second.

Colour of Vengeance, settled by the user on Clood with bare hands: yellow with Serpent's Small Charm of Shock (1-6 lightning damage, his only item with an element), blue when the charm is out of the inventory.

| Case | Colour | Rule |
| --- | --- | --- |
| an item gives an element | the colour of the normal attack | the elements of the items decide first |
| no item gives an element | blue | the parts of the skill decide: the cold comes first |

The values stay the same. The correction is in the front end, as for the kicks (`wt/vengeance-colour`).

Three captures in town, every value equal to the one of the application:

| Character, weapon set | Skill | Attack rating | Damage |
| --- | --- | --- | --- |
| Valhara, I | Magic Arrow 10 | 7864 | 929-6312, blue |
| Valhara, I | Cold Arrow 10 | 7864 | 941-6325, blue |
| Yzurt, I | Arctic Blast 5 | none | 168-222 (per second), blue |
| Yzurt, I | Tornado 24 | none | 2310-2476, usual colour of the text |
| Urdyl, II | Firestorm 21 | none | 1183-1374 (per second), red |
| Urdyl, II | Armageddon 17 | none | 2994-3599, red |

Capture 21, Eikrud, weapon set I, Blood Boil 43 (calculation 23, no attack rating). The game shows two lines, the application one total of 6385-9360:

| Line | Game | Application |
| --- | --- | --- |
| first, blue | 252-350 | the plain attack of the staff: physical 225-259, fire 23-73, cold 3-6, lightning 1-12, so 252-350. It is not in the value of Blood Boil |
| second, red | 3315-4860 | the fire of Blood Boil, 3315-4860: equal |
| not on the sheet of the game | none | the physical damage of Blood Boil, 3070-4500 |

So the first line of the calculation 23 is the damage of the weapon, and the second one is the element of the skill. The tooltip of the skill (`descline5`, `pnma` and `pxma`) is expected to give the physical damage: to check. Rabies has the same calculation: its first line is to check. What the application shows is the decision of the user.

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | Blood Boil: the application keeps the total of the skill, physical and fire (6385-9360 for Eikrud). The documents say that the sheet of the game shows the plain attack, then the fire alone | user |

Capture 21 bis, tooltip of Blood Boil 43 of Eikrud, weapon set I: Damage 3070-4500, Fire Damage 3315-4860. Both parts are equal to the ones of the application, so its total of 6385-9360 is confirmed.

Capture 22, tooltips of the passive skills of Valhara, every value equal to the one of the application: Critical Strike 15, 63 %; Dodge 7, 42 %; Avoid 7, 50 %; Evade 7, 42 %. Pierce 8 (65 % in the application) was not captured.

Captures 26, 27 and 30, Tanya, weapon set I (Superior Short Spear), every value equal to the one of the application:

| Skill | Attack rating | First line of the game | Second line of the game | Application |
| --- | --- | --- | --- | --- |
| Plague Javelin 13 | 2457 | 41-193, the thrown weapon | 711-740, green | one total, 752-933 |
| Lightning Fury 32 | none | 41-193, the thrown weapon | 1-2414, yellow | one total, 42-2607 |
| Lightning Strike 32 | none | 24-173, the weapon | 1-4919, yellow | the same two values |

So the calculation 22 has two lines in the game, the thrown weapon then the own damage of the skill. The application adds them. The minimum of 1 of Lightning Fury and of Lightning Strike confirms the rule of the minimum.

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | Lightning Fury, Plague Javelin and Poison Javelin show two values, as the game: the thrown weapon, then the own damage of the skill | user |

Captures 23 and 24, Anjali, weapon set II, equal to the application with the correction of the calculation 20 (elements of the items kept):

| Skill | Attack rating | Damage of each claw |
| --- | --- | --- |
| Blades of Ice 37 | 4557 twice | 198-454 and 201-463, blue |
| Claws of Thunder 38 | 4634 twice | 198-454 and 201-463, blue |

The rule of the calculation 20 is now confirmed for its three skills.

Captures 28, 31 and 33, Eikard, weapon set I (Wizardspike), every value equal to the one of the application:

| Skill | Attack rating | Damage |
| --- | --- | --- |
| Cleave 1 | 2376 | 526-910, green (poison of the items) |
| Mirrored Blades 20 | 6567 | 504-867, green (poison of the items) |
| Eldritch Blast 20 | none | 1230-1276, blue (magic: the application keeps its orange, decision of the user) |

Blade Warp without a weapon: the game shows nothing (said by the user). The application gives no value either, since the skill asks for a melee weapon. The value with a weapon, 1664-1685 for Eikrop in weapon set I, is still to check.

Blade Warp with a weapon in red (its requirements are not met): the game shows nothing either (said by the user). The application does the same: a weapon that cannot be used counts as no weapon, as for Lydia with her bow, whose arrows ask for another weapon.

Capture 25, Eikrop, weapon set I (Ondal's Wisdom): Blade Warp 27 gives 1664-1685, blue, equal to the application. His plain attack in the same capture is 285-367, yellow, attack rating 882: the damage of the weapon does not count in Blade Warp.

Capture 29, Urdyl, weapon set II (bare hands), every value equal to the one of the application:

| Skill | Attack rating | Damage |
| --- | --- | --- |
| Attack | 170 | 220-223, green: physical 2-5 and poison 218 |
| Volcano 21 | none | 798-818, red: physical 352-361 and fire 446-457. The game shows one sum |

Capture 25, correction of the reading of the plain attack: 285-367 and 882 count Levitation Mastery 10 (+61 % of damage, +85 % of attack rating). The application gives the same.

Second capture 29, Urdyl, weapon set I (Heart of the Oak): Firestorm 24, 1601-1828 per second, red, equal to the application. Plain attack 223-293, green, attack rating 220, defense 119.

Capture 32, Zanya, weapon set I (Death's Fathom), every value equal to the one of the application: Blizzard 36, 9534-9944, blue; Ice Blast 34, 4635-4776, blue. The percent of the cold damage of the items counts in both. This was the last capture of the list.

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | `feature/game-checks` is merged into `main` without another question, once the checks of the merged result are green | user |

Increments of the corrections, merged into `feature/game-checks`:

| # | Agent | Content | Runner | State |
| --- | --- | --- | --- | --- |
| 1 | frontend-developer | colour of Dragon Talon and Dragon Flight | 4602 passed | merged |
| 2 | rust-developer | Blessed Hammer with Concentration, Smite without the flat damage of the items | 4098 passed | merged |
| 3 | frontend-developer | colour of Vengeance | 4605 passed | merged |
| 4 | rust-developer | Fists of Fire, Claws of Thunder, Blades of Ice: elements of the items | 4101 passed | merged |
| 5 | rust-developer | Multiple Shot, the three blades, Echoing Strike, Lightning Bolt, bare hands, minimum of the lightning, javelins in two values | 4122 passed | merged |
| 6 | frontend-developer | test of the own poison damage on a card | 4606 passed | merged |
| 7 | doc-reviewer | wording of business-rules.md and rules-implementation.md; picture and PDF of the guide | doc_links: 0 problem | merged |

Two criteria are not ticked, since a part of them has no capture:

- criterion 1: ten captures of eleven are done. Shock Wave asks for a Druid with this skill, which the user does not have;
- criterion 5: the passive skills of Valhara are confirmed, not the rolls of the critical strike nor the sum of the pierce.

Both are in the list of TASK-226.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The attack rating and the damage of the skills were compared with about forty captures of the game. Most values were right. Corrected: Blessed Hammer with Concentration, Smite, the charges of the Assassin, the minimum of the lightning, the skills with bare hands, the colour of two kicks and of Vengeance. Added: the damage of Multiple Shot, Blade Shield, Blade Sentinel, Blade Fury, Echoing Strike and Lightning Bolt, and a second value for the javelins. Checks on the merged result: backend 4122 passed, 0 failed, 2 ignored; front end 4606 passed, build right; coverage 100 %; groma lint: 32 findings, all accepted. Not done: Shock Wave, and the rules of the critical strike and of the pierce. They go on in TASK-226. Merge commit ac92cb7e on main, for release 1.10.
<!-- SECTION:FINAL_SUMMARY:END -->
