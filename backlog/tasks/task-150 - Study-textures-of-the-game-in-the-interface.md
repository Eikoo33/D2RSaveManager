---
id: TASK-150
title: 'Study: textures of the game in the interface'
status: In Progress
assignee: []
created_date: '2026-12-22T19:40:36Z'
updated_date: '2026-12-22T20:32:02Z'
labels:
  - frontend
  - docs
dependencies: []
type: spike
ordinal: 158000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The user wants the interface to be more textured, with the textures of the game (stone, metal, ornaments), beyond the flat fills of the graphic base (TASK-104). This study finds where the textures can come from, what each one would dress, and shows a textured mockup of one screen before any code.

User decisions (2026-12-22):
- the textures are fetched on the internet, not extracted from the user's own game files;
- game pictures and textures are allowed in the graphic base (limit of TASK-104 lifted on 2026-12-22); fonts stay free fonts.

First look (2026-12-22), nothing placed yet:

| Source | What it holds | Limits |
|---|---|---|
| Game archive, data/hd/global/ui/ (.sprite files; CascView then a sprite editor export PNG) | The original panels, frames, buttons, grid cells | Needs the game files: set aside by the user |
| Public site with the original textures as PNG | None found by two searches (no repository, no sprite resource site) | To search further: wikis, fan sites, mod pages |
| Mod packs (for example Ptmod, a collection of UI panels) | Panels reworked by modders, as .sprite | Not the originals; licence of each pack to read; conversion needed |
| Free pack 'Dark ARPG UI' of OpenGameArt (CC-BY 4.0, inspired by the remastered game): panel 496 x 128, golden frame, three buttons with their pressed state, divider, orbs | Free licence, attribution required; its sources file lists CC-BY 3.0, CC0 and free textures | Small and low definition: to check at the 1.45 zoom |

Legal point told to the user: the textures of the game belong to Blizzard; no rule found that clearly allows a fan tool to redistribute interface textures; the repository is public and the installer is distributed. The decision is the user's.

Three examples of menu textures given by the user are kept outside the repository (light stone with a gold edge, dark stone, dark ornament band with a corner). The free pack downloaded for the study is kept outside the repository too.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A table lists each source found on the internet, what it holds, its licence and its definition
- [ ] #2 A table says which texture would dress which element of the interface (window background, title band, grid cells, buttons, tabs, page background)
- [ ] #3 A mockup of one screen with textures exists in doc/design/, with screenshots at 1440 x 900 and 3840 x 2160 beside the current look
- [ ] #4 The contrast of the texts on each texture is measured and meets the levels of the graphic base
- [ ] #5 The licence and the attribution of each texture kept are written, and the user has decided which sources are allowed
- [ ] #6 The user has decided whether the textures go into the application; a task is created for it if so
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Deeper search and mockup (2026-12-22): doc/design/textured-mockup/ (pages textured-a, textured-b, compare; screenshots textured-a-1440.png, textured-b-1440.png, compare-1440.png, textured-a-3840.png; README with the tables of the textures, of the contrast and of the sources left aside).

| Result | Detail |
|---|---|
| Textures kept | Seven tiles, all CC0 1.0: ambientCG (Rock035, Rock030, Marble012, Metal013, Metal048C), Poly Haven (Floral Jacquard), OpenGameArt RPG Inventory (BlankSlot); 400 KB in all |
| Original textures of the game | No site publishes them as PNG under a stated licence; the pictures found in mod repositories have no licence; nothing downloaded |
| Not searched | Wikimedia Commons (search refused each time) and itch.io (lists refuse automatic reading) |
| Contrast | Lowest ratio 5.30 on the pages and 4.73 anywhere on a tile (red #ff4d4d); the stone must stay dark for that red |
| Advice of the agent | Variant A (restrained), with the very dark stone of the floating card of B |

Questions open for the user: variant A, B or a mix; sources accepted; credit in the About window; ornament band drawn or kept; lighter stone; textures into the application or not.

Decisions:

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | Variant B (stronger) is the one kept | user |
| 2026-12-22 | The tabs of the header and the secondary tabs stay without plate: plain small capitals, gold line and gem of the open tab. Mockup updated (5aa65fd7) | user |

Questions still open for the user: sources accepted; credit in the About window; ornament band drawn or kept; lighter stone; textures into the application or not.

| 2026-12-22 | The updated mockup of variant B (textured-b-1440.png, 5aa65fd7) is approved as the target look | user |
<!-- SECTION:NOTES:END -->
