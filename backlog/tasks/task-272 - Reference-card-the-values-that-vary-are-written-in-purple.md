---
id: TASK-272
title: 'Reference card: the values that vary are written in purple'
status: To Do
assignee: []
created_date: '2026-12-31T13:44:46Z'
updated_date: '2026-12-31T14:58:12Z'
labels:
  - frontend
  - docs
milestone: m-13
dependencies: []
references:
  - frontend/src/components/common/item-card/ReferenceItemText.vue
  - frontend/src/components/collection/CollectionReferenceCard.vue
documentation:
  - doc/technical/ui-design.md
type: enhancement
ordinal: 280000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-31: write in purple the fields whose value can vary, in the Collection tab, on the missing items. The user first asked for turquoise, then chose purple the same day.

Today, the card of a missing unique or set item (CollectionReferenceCard, text drawn by ReferenceItemText) writes a property with a range in the gold of the rolls (--gold), among the blue of the fixed properties. Gold is also the colour of the names of the uniques and of what is chosen in the interface, so a value that varies does not stand out enough (reason deduced, the user only gave the colour).

Points to ask the user before development, with a proposal for each:

1. Shade. The only purple of the interface today is the one of the Assassin (#c58ae6, classIcons.ts). ui-design.md says that a colour never has two meanings. Proposal: a variable of its own in style.css, a purple distinct from the one of the Assassin, compared on a screenshot with the blue of the fixed properties and readable on the dark background.
2. Defense and sockets. Their range is shown today in the colour of an ordinary line, without any mark. Proposal: purple too when the minimum and the maximum differ.
3. Whole line or range alone. Today the whole line is coloured. Proposal: keep the whole line.
4. Overlay. Its reference card (OverlayReferenceCard) uses the same component. Proposal: the same colour there.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The four points of the description are asked to the user before development, and the answers are written in the notes
- [ ] #2 On the card of a missing unique or set item of the Collection tab, a property whose value varies is written in purple
- [ ] #3 On the same card, a property whose value is fixed keeps its present colour
- [ ] #4 The purple is a colour variable of style.css, and no component writes its literal value
- [ ] #5 ui-design.md gives the colour and its meaning, and the passage of functional-specification.md on the reference card agrees with it
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
