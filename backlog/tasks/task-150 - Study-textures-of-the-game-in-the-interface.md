---
id: TASK-150
title: 'Study: textures of the game in the interface'
status: Done
assignee: []
created_date: '2026-12-22T19:40:36Z'
updated_date: '2026-12-23T08:24:53Z'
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
- [x] #1 A table lists each source found on the internet, what it holds, its licence and its definition
- [x] #2 A table says which texture would dress which element of the interface (window background, title band, grid cells, buttons, tabs, page background)
- [x] #3 A mockup of one screen with textures exists in doc/design/, with screenshots at 1440 x 900 and 3840 x 2160 beside the current look
- [x] #4 The contrast of the texts on each texture is measured and meets the levels of the graphic base
- [x] #5 The licence and the attribution of each texture kept are written, and the user has decided which sources are allowed
- [x] #6 The user has decided whether the textures go into the application; a task is created for it if so
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #2 groma scan and groma lint run after the merge and reported
- [x] #3 Final Summary with the merge commit and the release it ships in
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

End of the study (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | Sources accepted: ambientCG, Poly Haven and OpenGameArt, all the textures kept under CC0 1.0 | user |
| 2026-12-22 | No credit in the About window; the ornament band is kept; the stone stays as dark as the mockup | user |
| 2026-12-22 | The textures go into the application: TASK-151 | user |
| 2026-12-23 | The Definition of Done items about the runners and the user guide are removed: the study changed no code, and what it led to was checked in TASK-151 | orchestrator |

| Criterion | Where |
|---|---|
| 1, 5 | doc/design/textured-mockup/README.md: Textures used, Other free sources found, Pictures of the interface of the game, Choices made |
| 2 | same document: Texture and element |
| 3 | pages textured-a, textured-b, compare; screenshots textured-a-1440.png, textured-b-1440.png, compare-1440.png, textured-a-3840.png |
| 4 | same document: Contrast (lowest 5.30 on the pages, 4.73 anywhere on a tile) |
| 6 | TASK-151, Done |

Open point kept in the document: whether the pictures of the interface of the game found on the internet are set aside for good.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The study found no site that publishes the textures of the game under a stated licence. It kept seven free tiles under CC0 1.0 (ambientCG, Poly Haven, OpenGameArt) and showed them on the Characters tab in two variants, in doc/design/textured-mockup/, with the tables of the sources, of the elements and of the contrast. The user chose variant B, built by TASK-151. Mockup commits on main (5aa65fd7 for the approved variant B); its document was brought up to date by db84a468 and 04b6a8dc, merged by 1bb94fd7. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
