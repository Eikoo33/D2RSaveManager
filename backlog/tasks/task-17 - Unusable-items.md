---
id: TASK-17
title: Unusable items
status: Done
assignee: []
created_date: '2026-12-16T19:00:20Z'
updated_date: '2026-12-16T19:34:45Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-8
dependencies: []
type: feature
ordinal: 17000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
an equipped item the wearer cannot use (level, class, strength, dexterity) gives no stats and is drawn on a red background, as in the game; in-game checks of Eikar and Ilda.

Branch `feature/unusable-items`, started on 2026-12-14, from the in-game check of the open points of the character statistics (item "To confirm in the game" of roadmap.md (Backlog board)).

### Finding (2026-12-14)

The character screen of Eikar in D2R (Warlock level 95) shows strength 54, dexterity 27, vitality 503, energy 27, life 1897, mana 325, stamina 658, Hell resistances fire −18, cold 46, lightning 32, poison 10. The application gave strength 68, vitality 513, energy 76, life 1927, mana 423, stamina 668, poison 57: it counted Ondal's Wisdom (requires 37 dexterity, Eikar has 27) and Sandstorm Trek (requires 81 strength, Eikar has 47 + 2 + 5 = 54 without them). Without these two items every value matches.

Also confirmed by the same screen: Anya's scrolls (bit 7 of the "Prison of Ice" word): the fire, cold and lightning resistances match in Hell; the percent of maximum mana on the base value only (Arachnid Mesh, 5 %): mana 325 once Ondal's Wisdom is dropped; the requirement of an ethereal item (Sandstorm Trek, 91 − 10 = 81 strength, as the game shows it).

Ilda in the game (2026-12-14, weapon set I): strength 167, dexterity 45, vitality 361, energy 45, life 1229, mana 525, stamina 515, Hell resistances 64 / 75 / 75 / 75: every value equals the application (all her items usable; Sandstorm Trek needs 91, she has 153 without its +14). This confirms again that `item_stamina_perlevel` is not added (515, not 515 + 91) and must stay unchanged after the rule.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Increments

| Id | Content | State |
|---|---|---|
| U1 | Backend rule in `placement::attributes`, golden files | done (2026-12-14): 2092 Rust tests, `GATES OK`, mutations of the diff 38 caught, 20 unviable, 0 missed; Eikar weapon set I equals the game, Ilda unchanged |
| U2 | API: `unusableItems` of the character (per weapon set) and of the mercenary, contract and golden files | done (2026-12-14): 2095 Rust tests, `GATES OK`, mutations of the diff 19 caught, 9 unviable, 0 missed |
| U3 | Front: red background of the unusable items in the layouts of the character sheet | done (2026-12-14): 1037 front tests, 100 % lines and branches, build OK |

Merged branch (2026-12-14): Rust 2095 tests (1 ignored), `GATES OK`, both `openapi.yaml` identical; front 1037 tests in 51 files, 100 % lines and branches, empty ledger, build OK. Visual check: Eikar's Ondal's Wisdom and Sandstorm Trek on a red background in the Overview and Character tabs, his statistics 54 / 27 / 503 / 27, life 1897, Hell resistances −18 / 46 / 32 / 10; screenshots `character-sheet`, `character-layout` and `stat-sources` of the guide retaken.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions

- User decision (2026-12-14): as in the game, an equipped item whose requirements the wearer does not meet gives no stats.
- Orchestrator's choices:
  - requirements checked: required level, strength and dexterity (the complete values of the item card), class;
  - the strength and dexterity of the wearer for the check: its base plus the other counted items, never the item's own bonus;
  - fixed point: items are dropped until every counted item has its requirements met;
  - a dropped item gives nothing: its stats, its runeword, its sockets, its set bonuses;
  - applied where the active items are decided, so that the statistics, their detail, the mercenary skill, defense and damage, and the move warnings all follow.
- User's request (2026-12-14, screenshots of Eikar's inventory): as in the game, an item not counted is drawn with a **red background** in the layouts of the character sheet (equipment of the character for the weapon set shown, inventory charms, equipment of the mercenary). The game screenshot also confirms the requirement value: Eikar's ethereal Sandstorm Trek requires 81 strength (91 − 10), as the application computes.
- API (orchestrator's choice): `CharacterStats.unusableItems: string[][]` parallel to `equipped` (one list of `ItemRecord.id` per weapon set), `MercenaryStats.unusableItems: string[]`.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered: published in release 1.4, merge commit 3413d47. Its decisions are in the implementation notes and its increments in the implementation plan, taken from its former working file (doc/functional/roadmap/archive/, removed when the roadmap moved to Backlog.md on 2026-12-16).
<!-- SECTION:FINAL_SUMMARY:END -->
