---
id: TASK-31
title: 'Game check: poison damage of a mercenary with two poison sources'
status: Done
assignee: []
created_date: '2026-12-16T19:01:55Z'
updated_date: '2026-12-27T20:53:58Z'
labels:
  - game-data
milestone: m-12
dependencies: []
type: game-check
ordinal: 31000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Only if the case exists. Hypothesis: the damages add up and the length is the mean of the lengths. Procedure: a 2-socket weapon the act 2 mercenary can use, socketed with Tal and a Perfect (or Flawless) Emerald; note its "Adds X poison damage over Y seconds" line and the mercenary's damage, then save, quit and compare with the application. This also settles the item card, which today sums the poison lengths of the item and of its socketed gems and runes (expected: about 176 over 6 s if averaged, 353 over 12 s if summed).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The game's poison line and mercenary damage are noted and compared with the application and the item card
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Check in the game | Poison sources | Game | Result |
|---|---|---|---|---|
| 2026-12-27 | Hoku, two swords and Wormskull | War Sword of Blight (+7 over 3 s), Wormskull (+80 over 8 s) | second line 352-528 | confirmed: rates added, lengths averaged |
| 2026-12-27 | Eikard, bare hands | Amber Grand Charm of Venom (15 over 4 s), Wormskull (80 over 8 s) | 230-365, poison 82 | confirmed: 94 if the damages were added |
| 2026-12-27 | Eikard, bare hands | the same and a Small Charm of Anthrax (50 over 6 s) | 281-416, poison 133 | confirmed: 144 if the damages were added |
| 2026-12-27 | Picsou, Grief and Phase Blade | two poison charms (21 over 75 frames, 86 over 150 frames) | 541-632, poison 46 | confirmed |

| Point of the task | State |
|---|---|
| Damage with several poison sources: the rates add up and the length is the mean of the lengths | verified by the four checks above, each source on another item |
| Poison line of the card of one item socketed with two sources (Tal and an emerald), where the application sums the lengths | not verified: no check showed such an item |
| Damage of a mercenary of act 2 with such a weapon | not verified |

User decision (2026-12-27): the task stays open, with what is verified written in it.

Game check of 2026-12-27 on Urdyl: a Trident with a Tal rune and a Perfect Emerald shows '+176 poison damage over 6 seconds' in the game. The mercenary Durga deals 191-215 without weapon and 391-430 with it. The hypothesis is confirmed: inside one item too, the damages add up and the length is the mean. The application shows '+353 poison damage over 12 seconds' and a poison of 352 for the mercenary: wrong, see the bug task TASK-223. The physical part of the application, 215-254, is right.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Game check done on 2026-12-27. No code in this task. The rule is confirmed by the game; the application is wrong for two poison sources in the sockets of one item, fixed by TASK-223 (release 1.9).
<!-- SECTION:FINAL_SUMMARY:END -->
