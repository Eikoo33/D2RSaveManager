# Unusable items give no stats

Branch `feature/unusable-items`, started on 2026-12-14, from the in-game check of the open points of the character statistics (item "To confirm in the game" of [roadmap.md](../roadmap.md)).

## Finding (2026-12-14)

The character screen of Eikar in D2R (Warlock level 95) shows strength 54, dexterity 27, vitality 503, energy 27, life 1897, mana 325, stamina 658, Hell resistances fire −18, cold 46, lightning 32, poison 10. The application gave strength 68, vitality 513, energy 76, life 1927, mana 423, stamina 668, poison 57: it counted Ondal's Wisdom (requires 37 dexterity, Eikar has 27) and Sandstorm Trek (requires 81 strength, Eikar has 47 + 2 + 5 = 54 without them). Without these two items every value matches.

Also confirmed by the same screen: Anya's scrolls (bit 7 of the "Prison of Ice" word): the fire, cold and lightning resistances match in Hell.

## Decisions

- User decision (2026-12-14): as in the game, an equipped item whose requirements the wearer does not meet gives no stats.
- Orchestrator's choices:
  - requirements checked: required level, strength and dexterity (the complete values of the item card), class;
  - the strength and dexterity of the wearer for the check: its base plus the other counted items, never the item's own bonus;
  - fixed point: items are dropped until every counted item has its requirements met;
  - a dropped item gives nothing: its stats, its runeword, its sockets, its set bonuses;
  - applied where the active items are decided, so that the statistics, their detail, the mercenary skill, defense and damage, and the move warnings all follow.

## Increments

| Id | Content | State |
|---|---|---|
| U1 | Backend rule in `placement::attributes`, golden files | in progress |
