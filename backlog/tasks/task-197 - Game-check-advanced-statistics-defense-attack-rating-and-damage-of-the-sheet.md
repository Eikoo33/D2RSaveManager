---
id: TASK-197
title: >-
  Game check: advanced statistics, defense, attack rating and damage of the
  sheet
status: Done
assignee: []
created_date: '2026-12-26T15:19:26Z'
updated_date: '2026-12-28T08:02:59Z'
labels:
  - game-data
milestone: m-12
dependencies: []
type: game-check
ordinal: 205000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User decision (2026-12-26, TASK-194): the rules of the advanced statistics, of the defense, of the attack rating and of the damage that no capture of the game confirms are delivered marked "deduced from the game, to check" in business-rules.md. This task checks them in the game. Confirmed already (reference Warlock Eikar, weapon set II): the 12 advanced lines, defense 259, attack rating 209, damage 2-10.

Screens to capture: the Character screen, its Advanced Stats, or the panel of the mercenary.

Advanced statistics
1. Lines of the mercenary: the mercenary of Ilda.
2. Own bonuses of a set and bonuses of the whole set: a character wearing several pieces of a set that gives one of these statistics.
3. A per level statistic counted in its target: a worn item with magic find or gold per level (one line expected).
4. Auras: Valhara, set II, "Level 1 Fanaticism Aura When Equipped"; two items with the same aura for the sum.
5. Chances to cast: Valhara, set II (Enchant 10 at 2 %, Firestorm 10 at 5 %, Burst of Speed 1 at 5 %, Chilling Armor 15 at 20 %, Fade 15 at 1 %); two items with the same spell and level for the sum.
6. Reanimate: a worn item with "Reanimate as".
7. A sum at zero gives no line: a bonus and a malus that cancel.

Damage of the character
8. A weapon the character cannot use counts as bare hands: Eikar, set I (2-10 expected).
9. One usable weapon and one unusable in hand.
10. One-handed weapon, with then without a shield (sheet and card of the weapon).
11. Two-handed weapon.
12. Two-handed weapon with a grimoire: a Warlock, with then without the grimoire.
13. Bow or crossbow: Valhara, set I (Eternity): physical 955-6584, fire 13-46, cold 3-7, lightning 1-30 expected.
14. Sword for one or two hands held by a Barbarian, the other hand empty (the code takes the one-hand columns; the two-hand ones are as likely).
15. The same sword held by another class.
16. Ethereal weapon.
17. One rounding after the three percents (capture 13).
18. Flat damage of the items raised by the attributes: with then without an item "+N maximum damage".
19. Enhanced damage of the weapon on its base only, that of the other items on the whole sum (capture 13).
20. Maximum damage per level counted as flat damage (capture 13).
21. Elemental rules taken from the mercenary, poison included: a character with two sources of poison.
22. Cold, lightning, poison and magic counted in the single line of the game (fire is confirmed).
23. Bare hands: base 1-2 and strength factor 100 are confirmed only together by the 2-10 of Eikar: a character without any item and a known strength.

Defense of the character
24. No own defense of the classes other than the Warlock: a character without items per class (dexterity / 4 expected).
25. Shield or grimoire in hand: Eikar, set I (383 expected; his staff of set I carries +525 defense and must not count).
26. Own set bonuses of an armour.
27. Defense per level: an item that gives it, with then without.

Attack rating of the character
28. Class bonus (ToHitFactor) for the classes other than the Warlock: a character per class, without items.
29. Attack rating per level.
30. Percents added, per level included: two items with a percent.
31. The percent applied to the whole, base included: an item with a percent, with then without.
32. Bonuses against demons or undead left out.
33. Total of the weapon set I of Eikar (209 expected).

Attack rating of the mercenary
34. Base of the type, AR + AR/Lvl x (L - Level): a mercenary without items (the one of Eikar).
35. The term 5 x (dexterity - 7), and no class bonus: the same capture.
36. Full computation with items: the mercenary of Ilda. 7137 expected; 4966 if only the dexterity of the items counts; 4895 without dexterity.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each numbered rule is compared with a capture of the game and noted confirmed or wrong
- [x] #2 A rule found wrong gets its bug task
- [x] #3 business-rules.md loses the mark "to check" on each confirmed rule
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | the 36 rules in business-rules.md and functional-specification.md: marks removed, lines the application adds, values the game does not show | 9974cc85 | doc_links: 0 problems | done |
| 1 | 2 | doc-reviewer | wording of the two documents | d220d773 (with the merge of main) | - | done |
| 2 | 3 | rust-developer | four more marks removed, the other documents and the two openapi.yaml aligned, user guide (with the sentences of TASK-224) | 233606ce, ffd57a98 | doc_links: 0 problems, the two contracts identical | done |
| 2 | 4 | rust-developer, frontend-developer | comments of the advanced statistics in the code | ff41e700, 42b93524 | - | done |
| 2 | 5 | doc-reviewer | wording of the documents of the second pass | aa1ed544, 86136136 | - | done |
| 3 | 6 | rust-developer | four last marks removed, precisions of the reviewers, detail of the damage in the user guide | dbd06ebe | doc_links: 0 problems | done |
| 3 | 7 | frontend-developer | PDF of the user guide regenerated | 04519397 | 67 pages, version unchanged | done |
| 4 | 8 | orchestrator | merge into main with the fix of TASK-225, groma scan and lint | ea1690d7 | GATES OK, 3698 passed, 2 ignored; front end 4298 tests in 166 files, coverage gate without gap, build without warning; groma: one new finding (held_weapons), accepted by the user | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Rule | Check in the game | Game | Result |
|---|---|---|---|---|
| 2026-12-27 | 8. A weapon the character cannot use counts as bare hands | Eikar, weapon set I, staff not usable | Attack Damage 2-10 | confirmed |
| 2026-12-27 | 25. Shield or grimoire in hand; the defense of the staff does not count | Eikar, weapon set I | Defense 383 | confirmed |
| 2026-12-27 | 33. Total of the weapon set I of Eikar | Eikar, weapon set I | Attack Rating 209 | confirmed |
| 2026-12-27 | 34 and 35. Base attack rating of a mercenary without items | none | the game does not show the attack rating of a mercenary | cannot be checked in the game (user) |
| 2026-12-27 | 9. One usable weapon and one unusable in hand | Picsou, Grief and a Blade of Ali Baba made unusable (strength 48 for 70), in each hand in turn | one line, Attack Damage 541-632, Attack Rating 1742, in both cases | confirmed: the unusable weapon is ignored, the sheet is the one of Grief alone; the application gives the same on the save (one line, 541-632, 1742) |
| 2026-12-27 | Normal damage and mastery with one weapon | Picsou, Grief alone | 541-632, 1742 | confirmed |
| 2026-12-27 | Percent of maximum mana: the percents are added, one rounding down | Picsou, two Suicide Branch and a charm of +25 mana | Mana 196 | confirmed (195 per item, 197 to the nearest) |
| 2026-12-27 | 13. Bow | Valhara in town, tab I of the game (Eternity), Attack on the left button | Attack Damage 919-6302, Attack Rating 5446, Defense 2132 | confirmed: the application gives physical 902-6219, fire 13-46, cold 3-7, lightning 1-30, total 919-6302; attack rating 5446 with Penetrate; defense 2132 |
| 2026-12-27 | 17. One rounding after the three percents | the same capture | 919-6302 | confirmed (exact on both bounds) |
| 2026-12-27 | 19. Enhanced damage of the weapon on its base, that of the other items on the whole sum | the same capture | 919-6302 | confirmed |
| 2026-12-27 | 20. Maximum damage per level counted as flat damage | the same capture; Urdyl, Civerb's Cudgel alone | 919-6302; 21-348 | confirmed on both |
| 2026-12-27 | 22. Elements counted in the single line of the game | the same capture | 919-6302 holds fire, cold and lightning | confirmed for fire, cold and lightning; poison and magic not seen on a character |
| 2026-12-27 | 18. Flat damage of the items raised by the attributes | Valhara, tab I: ten items and charms with minimum or maximum damage, the dexterity raises them | Attack Damage 919-6302 | confirmed by the exact total of the capture of rule 13 (no capture "with then without") |
| 2026-12-27 | 4. Line of an aura in the advanced statistics | Valhara, tab II of the game (Mania, "Level 1 Fanaticism Aura When Equipped"), whole list scrolled | no line of the aura: "+33% Deadly Strike" is followed by "40% Slower Stamina Drain" | WRONG: the game shows no line for an aura; the application shows "Level 1 Fanaticism Aura When Equipped" |
| 2026-12-27 | 5. Lines of the chances to cast in the advanced statistics | Valhara, tabs I and II, whole list scrolled | no such line: the list ends with "Monster Physical Immunity is Sundered" then "-18% to Enemy Physical Damage Resistance" | WRONG: the game shows no chance to cast; the application shows 4 lines on tab I and 5 on tab II |
| 2026-12-27 | Plain lines and their order | Valhara, tabs I and II | 25 lines on tab I, 20 on tab II | confirmed: the same lines, texts, values and order as the application, once the aura and the chances to cast are left out |
| 2026-12-27 | The aura of an item acts in town | Valhara, tab II, in town | Attack Damage 312-1301, Attack Rating 6632, Defense 2134 | the application gives the same with Fanaticism 1 alone (physical 279-1150 + 16-68, elements 17-83; 6632 with Penetrate and Fanaticism); the auras of the mercenary (Might, Concentration) do not count in the capture |
| 2026-12-27 | 23. Bare hands: base 1-2, strength factor 100 | Urdyl without items, strength 170 | Attack Damage 2-5 | confirmed: 1 x 2.7 and 2 x 2.7, rounded down |
| 2026-12-27 | 24. No own defense of the class | Urdyl (Druid) without items, dexterity 56; Valhara (Amazon) with her items | Defense 14; 2132 and 2134 | confirmed for the Druid; exact total for the Amazon |
| 2026-12-27 | 28. Class bonus of the attack rating | Urdyl (Druid) without items, dexterity 56; Valhara (Amazon) with her items | Attack Rating 250; 5446 and 6632 | confirmed for the Druid (5 x 49 + 5); exact total for the Amazon |
| 2026-12-27 | 31. The percent applied to the whole, base included | Urdyl, Civerb's Cudgel then the whole set (+25 %) | Attack Rating 325 then 406 | confirmed: 325 x 1.25 = 406 |
| 2026-12-27 | 16. Ethereal weapon | Urdyl, a plain ethereal Berserker Axe (base 24-71, requirements 138 / 59); Ethereal Edge | card "One-Hand Damage: 36 to 106", strength 128, dexterity 49; card "Two-Hand Damage: 238 to 422" | confirmed: half more base damage, rounded down (71 x 1.5 = 106.5 gives 106); requirements lowered by 10 |
| 2026-12-27 | 10. One-handed weapon, with then without a shield | Urdyl, the same axe alone, then with Civerb's Ward; strength 170, dexterity 54 | 97-286 and Attack Rating 240 in both cases; Defense 13 then 40 | confirmed: 36 x 2.7 = 97 and 106 x 2.7 = 286, rounded down; the shield changes no damage; its defense 27 is added (rule of the shield in hand) |
| 2026-12-27 | 11. Two-handed weapon | Urdyl, Ethereal Edge, strength 170, dexterity 79 | Attack Damage 642-1139, Attack Rating 691, Defense 119 | confirmed: the application gives 642-1139, 691 and 119 on the save |
| 2026-12-27 | 15. Sword for one or two hands held by another class than the Barbarian | Urdyl (Druid), an ethereal The Patriarch (Great Sword, +117 %), strength 180, dexterity 79 | card "Two-Hand Damage: 80 to 136", the sword takes both hands; Attack Damage 224-380, Attack Rating 365 | confirmed by the arithmetic: two-hand base 25-42, ethereal 37-63, x 2.17 = 80-136, x 2.8 = 224-380; the application gives 224-380, 365 and defense 119 on the save |
| 2026-12-27 | 31. The percent applied to the whole, base included | Urdyl, dexterity 54, Atma's Scarab alone (20 %) | Attack Rating 288 (240 without it) | confirmed: 240 x 1.20 = 288 |
| 2026-12-27 | 30. Percents added | Urdyl, Atma's Scarab (20 %) and Grim Master (5 %, +33) | Attack Rating 341 | confirmed: (240 + 33) x 1.25 = 341.25; the product 1.20 x 1.05 would give 343 |
| 2026-12-27 | 32. Bonuses against demons or undead left out | Urdyl, Gravepalm alone (+195 against undead) | Attack Rating 240, Defense 110 | confirmed: the attack rating does not move |
| 2026-12-27 | 27. Defense per level | Urdyl, Darksight Helm alone, card "Defense: 261" and "+180 Defense (Based on Character Level)" | Defense 274 (13 without it) | the defense per level counts once: 13 + 261, the 180 being inside the 261 of the card; 180 = floor(16 x 90 / 8) |
| 2026-12-27 | 3. A per level statistic counted in its target | Urdyl, an ethereal Skullder's Ire alone, card "112% Better Chance of Getting Magic Items (Based on Character Level)" | Advanced Stats: one line "131% Better Chance of Getting Magic Items" (112 + 19 of the other items); Defense 1100 | confirmed: one line, the value per level inside it |
| 2026-12-27 | 22. Poison counted in the single line of the game | Urdyl, bare hands, Atma's Scarab ("+40 poison damage over 4 seconds") | Attack Damage 41-44, written in green (2-5 without it) | confirmed for the poison: 39 is added to both bounds; the application gives poison 39-39 over 4 seconds too |
| 2026-12-27 | 29. Attack rating per level | Urdyl, Angelic Halo alone | Attack Rating unchanged (365) | not tested: the attack rating per level of this ring is a bonus of its set with two pieces; to redo with Sigon's Visor |
| 2026-12-27 | 21. Elemental rules, poison with two sources | Durga, mercenary of Urdyl, Trident with Tal and a Perfect Emerald | 391-430 | confirmed for a mercenary after TASK-223 (physical 215-254, poison 176); not seen on a character |
| 2026-12-27 | 24 and 28 for the Necromancer | Nekryo, level 75, no weapon in hand, a few items worn, strength 78, dexterity 45 | Attack Damage 1-5, Attack Rating 256, Defense 78, Life 928, Mana 250 | confirmed: the application gives the same five values on the save |
| 2026-12-27 | 2 and 26. Own bonuses of a set and bonuses of the whole set, in the lines and in the defense | Ilda, the whole Tal Rasha's set | Defense 1647, Life 1229, Mana 525; 19 lines of Advanced Stats | confirmed: the application gives the same defense and the same 16 lines of the items, in the same order (220 % magic find, +105 % hit recovery, +106 % cast rate) |
| 2026-12-27 | 24 for the Sorceress | Ilda with her items | Defense 1647 | exact total; her attack rating is not on the sheet (Chain Lightning on the left button) |
| 2026-12-27 | 1. Lines of the mercenary | Zanarhi, mercenary of Ilda: Insight, Andariel's Visage, Treachery | the mercenary has an Advanced Stats screen: Regenerate Mana 575%, 9% Life stolen, 50% Extra Gold, 23% magic find, +65% attack speed, +20% hit recovery, +35% cast rate, +2 to Mana after each Kill | confirmed: the application gives the same seven lines of the items, in the same order; the 575 % is his Meditation 12, which the application does not count in the lines of the mercenary; its aura and chance to cast lines are the kept addition |
| 2026-12-27 | Sheet of the mercenary of Ilda | the same capture | Life 2030, Strength 230, Dexterity 166, Damage 591-3048, Defense 2568, resistances 27 / 75 / 57 / 85 | the application gives the same values; 591-3048 is physical 511-2943 + fire 5-30 + poison 75 |
| 2026-12-27 | Skills in the Advanced Stats of the game (for TASK-219) | Ilda, in town with her mercenary | Regenerate Mana 75%, +100% to Fire Skill Damage, +386% to Lightning Skill Damage, -65% to Enemy Cold Resistance | the masteries equal the application with skills; the mana differs: 75 in the game, 45 of the items + 138 of Warmth 10 = 183 in the application without Meditation. Open: the game seems to count Warmth for 30. Meditation of the mercenary does not count for Ilda in this capture |
| 2026-12-28 | 29. Attack rating per level | Urdyl, Pus Spitter alone (+5 per level, +150 poison over 8 seconds), dexterity 54 | Attack Rating 690, Attack Damage 239-337 in green | confirmed: the application gives 690, physical 89-187 and poison 150 |
| 2026-12-28 | 24 and 28 for the Assassin, two weapons in hand | Anjali, two Mosaic claws, Attack on the right button | Attack Rating 1608 and 1608, Defense 308, Life 1764, Mana 249; Attack Damage 198-454 and 201-463 | attack rating, defense, life and mana confirmed (the application gives the same, Claw Mastery 7 included); the damage is WRONG in the application: 195-440 and 198-449. The game raises the cold and the lightning of the items by the "% to Cold / Lightning Skill Damage" of the two Mosaic: bug TASK-224 |
| 2026-12-28 | 28 for the Sorceress; masteries on the elemental damage of the items | Ilda, Attack on the right button | Attack Rating 175, Attack Damage 74-449 | attack rating confirmed (175 in the application); the damage is 48-112 physical + fire 1-6 x 2.00 (Fire Mastery, +100 %) + lightning 5-67 x 4.86 (Lightning Mastery, +386 %): 74-449. The application gives 54-185: same bug TASK-224, for a mastery skill |
| 2026-12-28 | 12. Two-handed weapon of a Warlock with a grimoire | Eikrud, Mang Song's Lesson (Archon Staff), with then without his grimoire | Attack Damage 265-365 and Attack Rating 415 in both cases; Defense 1771 then 1425; Life 2188 then 2044 | confirmed: the grimoire changes neither the damage nor the attack rating. The application gives physical 238-274, 415, 1425 and 2044 on the save without the grimoire; its total 264-360 lacks the +8 % to Fire Skill Damage on the fire 22-68 (23-73 in the game): bug TASK-224 |
| 2026-12-27 | Lot 3 replayed in the application | the six states of Urdyl set on a copy of his save (test server of main) | 288, 341, 240 and defense 110, defense 274, defense 1100 and one line of 131 % | the application gives the same six results |
| 2026-12-28 | 14. Two-handed sword held by a Barbarian, the other hand empty | Picsou, Shadowfang (Two-Handed Sword) alone | card: One-Hand Damage 4 to 18, Two-Hand Damage 16 to 34; Attack Damage 116-230, Attack Rating 1742, Defense 354 | attack rating and defense confirmed (1742 and 354 in the application, Blade Mastery 6 and Iron Skin 6 included); the damage is WRONG in the application: 92-198, computed from the one-hand damage 4-18. The game takes the two-hand damage: 16-34 x 2.01 = 32-68, plus 84-162 of elements = 116-230. Bug TASK-225 |
| 2026-12-28 | 7. A line of the game's list that the application leaves out (Light Radius) | Urdyl, Goblin Toe and Lenymo | Advanced Stats: Regenerate Mana 30%, Damage Reduced by 1, Magic Damage Reduced by 1, 19% Better Chance of Getting Magic Items, +5% Faster Hit Recovery, +10% Faster Cast Rate, +25% Chance of Crushing Blow; Attack Damage 2-5, Attack Rating 170, Defense 45 | confirmed: the same seven lines in the same order in the application, no Light Radius line in the game although Goblin Toe gives -1 to Light Radius; 2-5, 170 and 45 in the application too |
| 2026-12-28 | 14, second case: two-handed sword of a Barbarian with a shield in the other hand | Picsou, Shadowfang and Stormguild | Attack Damage 93-204, Attack Rating 1742, Defense 450 | confirmed: the game takes the one-hand damage 4-18 as soon as the other hand holds an item. The application gives the same three values. This case bounds the fix TASK-225 |
| 2026-12-28 | 6. Reanimate line, on a mercenary (no character of the user can hold the item) | Durga, mercenary of Urdyl, Tomb Reaver (10% Reanimate as: Returned) and Ormus' Robes | Damage 532-1773, Defense 1,923; Advanced Stats: Regenerate Mana 14%, 68% Better Chance of Getting Magic Items, +11 Life after each Kill, +4 to Light Radius, +60% Increased Attack Speed, +20% Faster Cast Rate, +162% Damage to Undead, +10% to Fire Skill Damage, +15% to Lightning Skill Damage, +11% to Cold Skill Damage | WRONG for the reanimate line: the game lists no 'Reanimate as' line. The application gives the same ten lines in the same order, plus '10% Reanimate as: Returned' after the damage to undead. 532-1773 and 1923 are the values of the application. The game shows '+4 to Light Radius' here, as the application does |
| 2026-12-28 | Mercenary and the percent to the skill damage of an element (open point of TASK-224) | Durga, Demon's Arch (fire 232-323, lightning 23-333) and Ormus' Robes (+10% fire, +15% lightning) | Damage 808-1526, Defense 1,923 | the mercenary screen does not raise the elements by the percent: 553-870 + 232-323 + 23-333 = 808-1526, the value of the application before TASK-224. The fix of TASK-224 must leave the mercenary out |

All the rules are checked. 34, 35 and 36 cannot be checked.

| Date | Decision | By |
|---|---|---|
| 2026-12-27 | The lines of the auras and of the chances to cast stay in the advanced statistics of the application, although the game does not list them. The documents say that they are an addition of the application. No bug task for rules 4 and 5 | user |
| 2026-12-28 | The 'Reanimate as' line stays in the advanced statistics of the application, although the game does not list it. The documents say that it is an addition of the application. No bug task for rule 6 | user |

| 2026-12-28 | The marks "to check" of four cases outside the 36 rules are removed when the captures prove them: terms 5 and 7 of the attack rating, values of the mercenary of Ilda, dexterity bonus of a one-handed weapon with Claw Mastery, bonus of Trang-Oul's Claws | user |
| 2026-12-28 | The user guide, data-model.md, api.md, architecture.md and openapi.yaml say too that the aura, chance to cast and reanimate lines are an addition of the application | user |

| 2026-12-28 | Four more marks are removed: class bonus of the attack rating of the Paladin, attack rating percent of an aura with Penetrate, attack rating percent of a weapon for that weapon only, strength and dexterity of one mercenary type at one level | user |
| 2026-12-28 | Rule 14 checked a third time: Picsou, Shadowfang and a Monarch he cannot use: 92-198. Fixed by TASK-225 | user (capture) |

Left open, told to the user: the enhanced damage of a weapon with two weapons (the capture of Anjali may prove it, not computed); an unusable weapon with an empty other hand (no compared capture: a new one is needed); the aura with an attack rating percent of the items, marked in business-rules.md but absent from the table of RG-PERS-07.

Correction of the note of rules 2 and 26: the capture of Ilda (whole Tal Rasha's set) confirms the own bonuses and the bonuses of the whole set in the lines and in the defense, but not the enhanced defense of an own set bonus: no piece of that set has one (setitems.txt gives only a fixed +60 defense on the belt). business-rules.md keeps that case marked to check, and the table of RG-PERS-07 lists it. Rule 26 is proved in part.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The 36 rules of the advanced statistics, the defense, the attack rating and the damage of the sheet are compared with captures of the game. business-rules.md and functional-specification.md lose the mark "to check" on each rule a capture proves, and say exactly what stays open. Rules 34 to 36 cannot be checked: the game does not show the attack rating of a mercenary. Two rules were wrong and got their bug task: TASK-224 (percent to the skill damage of an element) and TASK-225 (two-handed sword of a Barbarian). The lines of the auras, of the chances to cast and "Reanimate as" stay in the advanced statistics on the user's decision; every document, the contract and the comments of the code now say they are an addition of the application.

Merge commit: ea1690d7 on main. Ships in release 1.9.

Checks: cargo xtask verify --without-mutants GATES OK, 3698 tests passed, 2 ignored; front end 4298 tests, coverage gate without gap, build; doc_links 0 problems; the two openapi.yaml identical; groma scan and lint run, one finding accepted by the user.

Documents modified: business-rules.md, functional-specification.md, user-guide.md and its PDF, api.md, data-model.md, architecture.md, ui-design-character-sheet.md, game-data-update.md, openapi.yaml and its copy.
<!-- SECTION:FINAL_SUMMARY:END -->
