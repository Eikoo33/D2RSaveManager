---
id: TASK-104
title: Graphic base in the spirit of D2R for the whole application
status: Done
assignee: []
created_date: '2026-12-21T11:27:22Z'
updated_date: '2026-12-22T15:46:08Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
references:
  - doc/design/characters-tab-mockup/README.md
modified_files:
  - .claude/agents/frontend-developer.md
  - .claude/agents/rust-developer.md
  - .claude/agents/rust-test-runner.md
  - CLAUDE.md
  - README.md
  - doc/development/testing.md
  - doc/functional/functional-specification.md
  - doc/functional/user-guide.md
  - doc/installation/windows-installer.md
  - doc/procedures/installer-manual-test.md
  - doc/technical/architecture.md
  - doc/technical/frontend-character-sheet.md
  - doc/technical/frontend-item-move.md
  - doc/technical/frontend.md
  - doc/technical/ui-design-character-sheet.md
  - doc/technical/ui-design.md
  - frontend/src/App.test.ts
  - frontend/src/App.vue
  - frontend/src/assets/fonts/cinzel-OFL.txt
  - frontend/src/assets/fonts/cinzel-var.ttf
  - frontend/src/assets/fonts/sourcesans3-OFL.txt
  - frontend/src/assets/fonts/sourcesans3-var.ttf
  - frontend/src/assets/frame.svg
  - frontend/src/assets/gold.png
  - frontend/src/bufferPlace.ts
  - frontend/src/classIcons.test.ts
  - frontend/src/classIcons.ts
  - frontend/src/collectionWall.test.ts
  - frontend/src/collectionWall.ts
  - frontend/src/components/AboutDialog.test.ts
  - frontend/src/components/AboutDialog.vue
  - frontend/src/components/BackupRestore.vue
  - frontend/src/components/BackupSettings.vue
  - frontend/src/components/BackupView.vue
  - frontend/src/components/BufferPanel.vue
  - frontend/src/components/CarryConflicts.vue
  - frontend/src/components/CharacterCard.vue
  - frontend/src/components/CharacterDetail.test.ts
  - frontend/src/components/CharacterDetail.vue
  - frontend/src/components/CharacterLayout.test.ts
  - frontend/src/components/CharacterLayout.vue
  - frontend/src/components/CharactersView.test.ts
  - frontend/src/components/CharactersView.vue
  - frontend/src/components/CollectionBar.vue
  - frontend/src/components/CollectionEntryDetail.test.ts
  - frontend/src/components/CollectionEntryDetail.vue
  - frontend/src/components/CollectionRestoreDialog.vue
  - frontend/src/components/CollectionStats.vue
  - frontend/src/components/CollectionTile.test.ts
  - frontend/src/components/CollectionTile.vue
  - frontend/src/components/CollectionView.vue
  - frontend/src/components/CollectionWall.test.ts
  - frontend/src/components/CollectionWall.vue
  - frontend/src/components/CopiesPanel.vue
  - frontend/src/components/CopyList.vue
  - frontend/src/components/DataImportDialog.test.ts
  - frontend/src/components/DataImportDialog.vue
  - frontend/src/components/DialogHost.test.ts
  - frontend/src/components/DialogHost.vue
  - frontend/src/components/EquipmentDoll.test.ts
  - frontend/src/components/EquipmentDoll.vue
  - frontend/src/components/ExperienceBar.vue
  - frontend/src/components/ExportMenu.vue
  - frontend/src/components/FavouriteListMenu.vue
  - frontend/src/components/FavouritesPanel.vue
  - frontend/src/components/FavouritesView.test.ts
  - frontend/src/components/FavouritesView.vue
  - frontend/src/components/FolderSidebar.test.ts
  - frontend/src/components/FolderSidebar.vue
  - frontend/src/components/FreeSpacePanel.vue
  - frontend/src/components/GoldLine.test.ts
  - frontend/src/components/GoldLine.vue
  - frontend/src/components/ItemBadges.test.ts
  - frontend/src/components/ItemBadges.vue
  - frontend/src/components/ItemCardColumn.test.ts
  - frontend/src/components/ItemCardColumn.vue
  - frontend/src/components/ItemFavouriteLists.test.ts
  - frontend/src/components/ItemFavouriteLists.vue
  - frontend/src/components/ItemGrid.test.ts
  - frontend/src/components/ItemGrid.vue
  - frontend/src/components/ItemMoveDialog.vue
  - frontend/src/components/ItemSize.test.ts
  - frontend/src/components/ItemSize.vue
  - frontend/src/components/ItemTile.vue
  - frontend/src/components/ItemTooltip.test.ts
  - frontend/src/components/ItemTooltip.vue
  - frontend/src/components/ItemTypeIcon.vue
  - frontend/src/components/ItemsView.test.ts
  - frontend/src/components/ItemsView.vue
  - frontend/src/components/LegendRow.test.ts
  - frontend/src/components/LegendRow.vue
  - frontend/src/components/LogPanel.vue
  - frontend/src/components/MercenaryAuras.vue
  - frontend/src/components/MercenaryCard.vue
  - frontend/src/components/MoveSelectionBar.vue
  - frontend/src/components/MoveView.test.ts
  - frontend/src/components/MoveView.vue
  - frontend/src/components/OwnerPanel.test.ts
  - frontend/src/components/OwnerPanel.vue
  - frontend/src/components/PickMark.vue
  - frontend/src/components/PopWindow.test.ts
  - frontend/src/components/PopWindow.vue
  - frontend/src/components/QuestDetails.vue
  - frontend/src/components/QuestsPanel.vue
  - frontend/src/components/RunewordPanel.test.ts
  - frontend/src/components/RunewordPanel.vue
  - frontend/src/components/ScansView.vue
  - frontend/src/components/SetPanel.test.ts
  - frontend/src/components/SetPanel.vue
  - frontend/src/components/SettingsDialog.test.ts
  - frontend/src/components/SettingsDialog.vue
  - frontend/src/components/SizeSelect.test.ts
  - frontend/src/components/SizeSelect.vue
  - frontend/src/components/SkillDetails.vue
  - frontend/src/components/SkillTreesPanel.test.ts
  - frontend/src/components/SkillTreesPanel.vue
  - frontend/src/components/StashDetail.test.ts
  - frontend/src/components/StashDetail.vue
  - frontend/src/components/StatSources.vue
  - frontend/src/components/TransferView.vue
  - frontend/src/components/UniquePanel.test.ts
  - frontend/src/components/UniquePanel.vue
  - frontend/src/components/ViewSelector.test.ts
  - frontend/src/components/ViewSelector.vue
  - frontend/src/dialogs.ts
  - frontend/src/draggableCard.test.ts
  - frontend/src/draggableCard.ts
  - frontend/src/focusTrap.test.ts
  - frontend/src/focusTrap.ts
  - frontend/src/localStyles.test.ts
  - frontend/src/locales/en.ts
  - frontend/src/locales/fr.ts
  - frontend/src/screen.test.ts
  - frontend/src/style.css
  - frontend/src/style.test.ts
  - frontend/src/weaponSets.ts
  - frontend/src/windows.test.ts
  - frontend/vitest.config.ts
  - installer/windows/D2RSaveManager.iss
  - installer/windows/build.sh
type: enhancement
ordinal: 112000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The user finds the look of the application much too close to the default look of a Vite application and wants an interface that looks like the interfaces of D2R (TASK-34). Mockup E was kept on 2026-12-21: the header of mockup A (stone plate, slab tabs) on the windows of mockup B (flat near-black panels, gold double hairline with a corner flourish, centred title strip), without any carved frame around the work area. This task applies the part of mockup E that is common to every tab. The layout of each tab is not changed here. Limits: pictures and textures of the game may be used (limit lifted by the user on 2026-12-22, see the notes); no font of the game, free fonts shipped with the application. Mockups (static pages and screenshots, outside git): C:\Users\Alexandre\AppData\Local\Temp\t34-mockups (e.html, e.png, src/). Decisions: notes of TASK-34.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The colours, the borders and the radius 0 of mockup E are the variables of style.css, and no component keeps a local value that contradicts them
- [x] #2 The titles use Cinzel and the text and the numbers use Source Sans 3 with tabular figures; both fonts ship with the application with their OFL text, and no request leaves the machine to load a font
- [x] #3 Each window of each tab and each dialog has the gold double hairline frame with its corner flourish, drawn without extra markup, and a centred title strip where it has a title
- [x] #4 The red of unmet requirements and of the Warlock class is #ff4d4d, the red of the game
- [x] #5 The secondary text reaches a contrast of 7:1 on every panel; the pairs under 7:1 are listed in ui-design.md with their reason
- [x] #6 Every tab and every dialog is checked on a screenshot at 1440 px and at 1100 px: no text cut, no control overlapping another
- [x] #7 ui-design.md describes the new palette, fonts, frames and buttons; the licences of the fonts are listed with the other licences
- [x] #8 The header is the one of the mockups: plain text tabs, the open one gold with a gold line that carries a blue gem; the same gem marks the open sub-tab; the gold double hairline under the header; the game mode and the counters stay where they are
- [x] #9 The main action of a screen is the button with a gold bevelled frame, cut corners and a blue gem at each end; every other text button keeps the gold hairline; icon-only buttons stay ghost; a dangerous action has a red-framed button without gem
- [x] #10 The grids of items are recessed as in mockup E; the quality colours and the green dashed free spots keep their meaning; the item shown or selected has a gold highlight, never a blue frame
- [x] #11 Rounded corners are kept for what floats (floating card of an item, card of a collection entry, entries of the buffer and of the favourites, message of the last action, menu of the star, open list of a selector, tip of an icon button); panels, windows that open and a card that is part of its page keep the square frame
- [x] #12 One shared component draws each of these, used by every tab: the card of an item in three blocks, the window that opens over a page, the window of a question, the choice among views with their counts, the legend row that starts with the word Legend, the gold line with the picture of the gold
- [x] #13 A floating card of an item is moved by its top band and stays inside the window
- [x] #14 The layouts and the text size grow with the screen at 1920, 2560 and 3840 px of width
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Branch: feature/graphic-base. Events to log: none (front end and documents only).

| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | 1 | frontend-developer | Variables of style.css from mockup E (common/base.css, e.css): colours, radius 0, game red #ff4d4d; fonts Cinzel and Source Sans 3 shipped with their OFL text, tabular figures, no font loaded from the network; comments of the touched files translated | 25110613 / 90b54c43 | green: 107 files, 2047 tests, 100% lines and branches, build passes | done |
| 1 | 2 | frontend-developer | Frame of the panels and of the dialogs: gold double hairline, corner flourish without extra markup, centred title strip (common/b.css), one image frame.svg | f7c3e92d / f568f3b5 | green on the result merged with increment 4: 107 files, 2097 tests, 100% lines and branches, build passes | done |
| 1 | 3 | frontend-developer | Buttons: gold bevelled main button with gems, red-framed dangerous button, gold hairline text buttons, ghost icon buttons; thin gold scroll bars (components.css, d2.css); tabs left out of the plate | 6f88b7c4, 5dc27d5b, 5c7dc48e / f568f3b5 | same run | done |
| 1 | 4 | frontend-developer | Header: plain text tabs, gold open tab with its line and blue gem, same gem on the open sub-tab, double hairline under the header, look of the locked game mode (d.css, components.css); comments and test names of the touched files translated | d474bf5f / e6b3f43b | green: 107 files, 2064 tests, 100% lines and branches, build passes | done |
| 2 | 5 | frontend-developer x N | Local values of the components that contradict the variables (radius, colours, fonts), two halves with disjoint files, guard tests localStyles.test.ts and localStylesB.test.ts, name widths of the collection wall measured again for Source Sans 3 | aeb74e1c, 1b4a7031 / 06ba41a4; 2cd140c8 / 73f5cacd | green on the three results of the wave joined: 109 files, 2299 tests, 100% lines and branches, build passes | done |
| 2 | 6 | frontend-developer | Recessed item grids, red of unmet requirements and of the Warlock class | 5b160472 / 955f1527 | green: 108 files, 2229 tests, 100% lines and branches, build passes | done |
| 2 | 7 | frontend-developer | Marks of the item shown and of the item picked, same gold frame and background, gold tick on a picked item only, kept inside the grid, bottom left corner (component PickMark) | 5be88d10 / 955f1527 | same run | done |
| 2b | 18 | frontend-developer | Correction asked by the user on the first screenshot: the gold frame and the title strip go to the windows of the page, as the mockups draw them (the columns of a tab: Locations, list, sheet; three or four per screen, class win of the mockups), not to each inner panel. The grids of a sheet lose their frame and their strip: a plain small-capitals title above a recessed grid; shared classes window and dialog, test windows.test.ts | 3f90fe50, c68a1f40 / cfce63b3 | green on the result merged with increment 19: 110 files, 2328 tests, 100% lines and branches, build passes | done |
| 2b | 19 | frontend-developer | Header: under about 1560 px of width the title D2R Save Manager leaves and the logo stays alone (today under 1300 px), so that the header stays on one line; tip on the padlock of the locked game mode, in English and in French (threshold 1560 px, key gameMode.locked) | 0c85b24a / fc4eb9cd | green: 109 files, 2303 tests, 100% lines and branches, build passes | done |
| 2b | 20 | frontend-developer | Consolidation of the cleaning: one guard test for every component, the files of the grids and marks under it (names still in Georgia, literal colours), variables --ok and --warn, guard of the tick on a read-only sheet, threshold of the title raised to 1600 px, sub-tabs of the sheet at the sizes of the mockup (one line needs the bar across the whole sheet: left to TASK-105) | 44b16433 to 37b667c9 / c551e85f | green: 109 files, 2422 tests, 100% lines and branches, build passes | done |
| 3 | 8 | frontend-developer | Shared window that opens over a page, component PopWindow, wired in the six dialogs | adce9398 to eac39923 / dc1d681b | green alone (110 files, 2428 tests) and joined with increments 10 and 11 (113 files, 2455 tests), 100% lines and branches, build passes; each first run lost workers to the load of the machine, second run clean | done |
| 3 | 9 | frontend-developer | Window of a question (confirm, alert, prompt, dangerous action), kept in DialogHost on the shared window | 15cfc3ee, eac39923 / dc1d681b | same runs | done |
| 3 | 10 | frontend-developer | Choice among views with their counts, component ViewSelector, wired in the Items location, the Collection filter and the two weapon set choices; no Quests / Waypoints switch exists today | 8cb40f0d / dc1d681b | same joined run | done |
| 3 | 11 | frontend-developer | Legend row and gold line with the picture of the gold, components LegendRow (no legend row exists today: wired nowhere) and GoldLine (wired in the two sheets) | 2943f867, 4a82cbc3, 503b3eaf / dc1d681b | same joined run | done |
| 3 | 12 | frontend-developer | Card of an item in three blocks (ItemCardColumn, CopyList), wired where the card exists today | f7a2bc19 / 38d75ad5 | PASS: 116 files, 2604 tests, 100% lines and branches, build PASS | done |
| 3 | 13 | frontend-developer | Floating elements rounded (cards, buffer and favourites entries, toast, star menu, open list, tip); floating card moved by its top band, kept inside the window (useDraggableCard) | f7a2bc19 / 38d75ad5 | PASS: 116 files, 2604 tests, 100% lines and branches, build PASS | done |
| 3b | 21 | frontend-developer | Sub-tab bar of the sheet across the whole sheet, above its two columns, sides of the tabs following the width; message of the last action dark with a gold hairline, text of a failure in red; Cinzel by one shared rule, where the mockup puts it | a245e108, a8b47529 / 24f5ac97 | PASS: 117 files, 2646 tests, 100% lines and branches, build PASS; screenshots EN and FR at 1440, 1280 and 1100 px | done |
| 4 | 14 | frontend-developer | Growth of the layouts and of the text at 1920, 2560 and 3840 px (common/screen.css): zoom steps of the page, no vh / vw in the components, header tabs tighter up to 1345 px, class at-top of the shared window (Settings window centred again) | ac196e5b / 08953e4c | PASS: 114 files, 2544 tests, 100% lines and branches, build PASS | done |
| 4 | 22 | frontend-developer | Height thresholds of the zoom steps lowered to 900, 1100, 1250, 1500 and 1900 px, so that a maximised browser is enlarged on a 1080p, 1440p and 4K screen | 90ed60f5 / 6da553e2 | PASS: 116 files, 2604 tests, 100% lines and branches, build PASS | done |
| 4 | 23 | frontend-developer | Keyboard and screen reader help of the shared window: dialog role, label from the title, focus kept inside, focus given back to the element that opened it | 85129f07 / ce1a032e | PASS: 117 files, 2635 tests, 100% lines and branches, build PASS; focus checked in Edge on the Settings window | done |
| 4 | 24 | frontend-developer | Fix: the floating card of Transfer and Favourites has no band in the application (no place nor size given), so it cannot be moved; the band exists whenever the card floats | a4b14b26 / cd1f993a | PASS: 117 files, 2657 tests, 100% lines and branches, build PASS; move probed in Edge at zoom 1 and 1.15 (distance exact, stops at the edges, above the panels) | done |
| 5 | 25 | frontend-developer | Dead code approved by the user removed (seven items); band of a buffer item with its owner and place; title above the copies of a collection entry in Cinzel; frame of the windows drawn outside the zoom of the page (Firefox cut it wrong) | 4cebaa29, 64f4cb22, 888a6bb7, ac45707e / 2883c580 | PASS: 117 files, 2662 tests, 100% lines and branches, build PASS; frame seen in Firefox on the application at zoom 1.45 and 2, in Edge at 1, 1.15 and 1.45 | done |
| 5 | 26 | frontend-developer | Faint text lightened to 7:1; main text colour for the status values on the highlighted row; title above the copies in gold with its hairline; dead code 8 and 9 removed (--sapphire, floating card with the size alone); stale comments of style.css | 4ab93887, 0706dda2, 6ae7e9a1, 3c13d6ec / ff2c4d40 | PASS: 117 files, 2667 tests, 100% lines and branches, build PASS | done |
| 5 | 27 | frontend-developer | Fix: in a narrow window the body of the character sheet (under 800 px of sheet) and of the shared stash (under 776 px) goes to one column, the card under the tab; found on the screenshots of criterion 6 | 53a0e014 / 374941ea | PASS: 117 files, 2677 tests, 100% lines and branches, build PASS; screenshots at 1100 and 1280 px seen | done |
| 5 | 28 | frontend-developer | Fix: on the row of the item shown the value of every status mark takes the main text colour, the pictogram and the border keep the colour of the statistic (increment 26 changed no mark that has a colour of its own; found by the documentation pass) | 1a5c2fae / 97e067a6 | PASS on the second pass: 117 files, 2668 tests, 100%, build PASS (first pass: one test file not started by Vitest, no failed test); screenshot of the Items tab seen | done |
| 5 | 29 | frontend-developer | Dead code 10 approved by the user removed (--preview-width of the 1200 px block of StashDetail.vue) | aa101cd0 / e56c38f5 | PASS on the second pass: 117 files, 2677 tests, 100%, build PASS. Full check of the branch at e56c38f5: 117 files, 2678 tests, 100% lines and branches, build PASS, one pass | done |
| 5 | 30 | frontend-developer | Dead code 11 approved by the user removed (color: var(--muted) of .item-badge in ItemBadges.vue: every mark has its own colour); test that the box sets no colour and each mark class sets one | 5fc920f5 / 8d26932c | PASS in one pass: 117 files, 2679 tests, 100% lines and branches, ledger empty, build PASS | done |
| 5 | 31 | frontend-developer + orchestrator | Fix asked by the user on a 4K screen: page zoom capped at 1.45 (steps 1.7 and 2 removed), test of the cap; mockup pages, their READMEs and their 43 screenshots at 3840 px aligned; functional-specification.md, ui-design.md, frontend.md, testing.md | ec3f1ec1 / 13455679, mockups ce67ffcb, documents bec590f5 | PASS in one pass: 117 files, 2680 tests, 100% lines and branches, ledger empty, build PASS; screenshot of the application at 3840 x 2160 seen | done |
| 4 | 15 | orchestrator | Font licences shipped by the installer as LICENSE-Cinzel.txt and LICENSE-SourceSans3.txt, listed in the README; manual test of the installer completed | 24da1682 | no test: installer script and documents; the setup was not built | done |
| 5 | 16 | orchestrator + doc-reviewer | ui-design.md (palette, fonts, frames, buttons, contrast pairs computed), frontend.md, testing.md | | | to do |
| 5 | 17 | orchestrator | Screenshots of every tab and dialog at 1440 and 1100 px on a test server; user guide screenshots, PDF, README gallery | | | to do |
| M | - | general-purpose | Mockup of the Transfer tab with the two variants of the marks shown / picked, for the user's choice | 1b3b4fbc / e68debb5 | pages seen by the user, variant B with the tick chosen | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | Mockup E is kept in the repository, in doc/design/characters-tab-mockup/ (pages, screenshots, sources, fonts). It replaces the temporary folder named in the description | user |

Decisions of 2026-12-22 on the mockups (doc/design/, shared base in doc/design/common/README.md):

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | The graphic components are written once in the shared base doc/design/common/ (components.css) and every mockup reads them. The application follows the same rule: one component per element, no copy per tab | user |
| 2026-12-22 | Top menu: plain text tabs, the open one gold, with a gold line that carries a blue gem. The same gem marks the open sub-tab | user |
| 2026-12-22 | Main button: gold bevelled frame, cut corners, a blue gem at each end. Original drawing, no texture of the game | user |
| 2026-12-22 | Selection: a gold highlight (row or tile), never a blue frame | user |
| 2026-12-22 | The tick box of a row (character, item) shows only while the pointer is on the row | user |
| 2026-12-22 | Rounded corners are kept for what floats: the floating card of an item, the card of a collection entry, the entries of the buffer and of the favourites, the message of the last action, the menu of the star, the open list of a selector, the tip of an icon button. Panels, windows that open (Settings, About, questions) and an item card that is part of its page keep the square frame | user |
| 2026-12-22 | A floating card is moved by pressing its top band and dragging. It stays inside the window | user |
| 2026-12-22 | Card of an item: a column of three blocks (description, favourite lists, copies or set pieces). The description is never cut and has no inner scroll bar. Copies are one line each, owner then place, the current one gold and bold. The header of a runeword is like the one of a unique | user |
| 2026-12-22 | Window of a question (confirm, alert, prompt): mockup doc/design/dialogs-mockup/. Square frame, question first, Cancel then the action at the bottom right. A dangerous action has a red-framed button without gem | user |
| 2026-12-22 | Open list of a selector and tip of an icon button: rounded, drawn in doc/design/dialogs-mockup/ (seen and accepted by the user) | user |
| 2026-12-22 | A row of samples starts with the word Legend, so that its squares do not read as boxes to tick (Collection wall, layouts of a sheet) | user |
| 2026-12-22 | Screen adaptation: the layouts and the text size grow with the screen (1920, 2560, 3840 wide), rules in common/screen.css | user |
| 2026-12-22 | Scroll bars are thin and gold everywhere | orchestrator |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | The limit "original drawings only, no texture nor frame of the game" is lifted: pictures and textures of the game may be used in the graphic base. First use: the gold button before the gold of a character. Three menu textures given by the user wait for their use. The fonts stay free fonts shipped with the application | user |
| 2026-12-22 | Gold of a character: the picture of the gold, then Character or Personal stash, then the amount | user |
| 2026-12-22 | The choice among a few views is one shared selector (label above, joined buttons, the open one gold): Collection filter, Quests and Waypoints, weapon set, location of the Items tab | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | Scope of the shared components (criteria 13 and 14): TASK-104 writes and tests each shared component and wires it only where the element already exists today. The new placements stay in the layout tasks TASK-105 to TASK-131 | user |
| 2026-12-22 | Item shown and item picked in a grid: the user chooses on a mockup of the Transfer tab that draws two variants (two different gold marks, or the same gold). The increment of the marks waits for this choice | user |
| 2026-12-22 | Marcellus SC is not shipped: criterion 2 names Cinzel and Source Sans 3 only | orchestrator |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | Marks in a grid, chosen on the pages t108-marks-a and t108-marks-b of doc/design/transfer-tab-mockup/: the item shown and the item picked have the same gold frame and gold background, and only a picked item carries a gold tick in its corner. Never a blue frame | user |
| 2026-12-22 | Language of the code: every comment, test name and identifier added or modified in frontend/ is in English, and each task translates the French comments and test names of the files it touches (rule written in CLAUDE.md) | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | The gem and the gold line of the open tab are one shared rule on button[role=tab]; the four sub-tab bars use the class subtabs and lose their local copies | developer, to be accepted by the user |
| 2026-12-22 | Open, to ask on the first screenshot of the application: the header on two lines at 1440 px in French with the badge of the new finds; the tip of the locked game mode (new texts); how much Cinzel; the names still in Georgia | orchestrator |
| 2026-12-22 | Dead-code candidate, not removed: the class on of the tabs styles nothing any more, only tests use it | developer |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | Seen by the user on the first screenshot of the application (sheet.png): this is not the design of the mockups. Increment 2 framed every inner panel (each grid of a sheet got the double hairline and a title strip). In the mockups the frame belongs to the windows of the page (three or four per screen) and the grids inside have a plain title. Corrected by increment 18 | user |
| 2026-12-22 | Header too wide at 1440 px in French: under about 1560 px the title leaves and the logo stays alone; the tabs keep the sizes of the mockup | user |
| 2026-12-22 | Locked game mode: a tip on the padlock. English: The game mode is locked. Unlock it in the settings. French: Le mode de jeu est verrouillé. Déverrouillez-le dans les paramètres. | user |
| 2026-12-22 | The list of the collection restore window that cannot be scrolled is a bug of its own: TASK-146, created on main, milestone 1.8 | user |
| 2026-12-22 | Fonts: the names of items and of characters follow the mockup (Source Sans 3, not Georgia), and Cinzel stays where the mockup puts it. To be confirmed by the user on the screenshots after wave 2 | orchestrator |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | The tick of a picked item sits in the bottom left corner of its tile, the only free corner (duplicate top left, buffer top right, favourite bottom right); the mockup drew it top left. To be shown to the user on a screenshot | developer, to be accepted by the user |
| 2026-12-22 | Floating elements share the variable --radius-float (12 px) | developer |
| 2026-12-22 | Dead-code candidates, not removed: the variable --selected and its comment; the class picked of the rows of the two sheets; the class on of the tabs; the name sizes smallest and tightest of the collection wall with their two rules | developers |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | The frame is carried by the shared classes window and dialog; panel is a thin box. Each tab frames the blocks it has today; where the mockup has more or fewer windows (Items 2 for 3, Collection 3 for 1, Favourites 3 for 2, Scans 2 for 1), the layout tasks settle it | developer, to be accepted by the user |
| 2026-12-22 | Side effect: the long list of the collection restore window now scrolls (the defect of TASK-146), checked by the developer at 500 px of height | developer |
| 2026-12-22 | Header: between 1300 and 1344 px the French header still wraps in its widest state, as before the task; open question to the user (tabs tighter from 1345 px) | orchestrator |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | A read-only sheet of a backup shows no pick on its tiles: the items of a backup have the ids of the live ones, so the tick, the gold frame and the pressed state could appear there (shown by two tests) | developer |
| 2026-12-22 | Shared variables for the repeated colours: ok, warn, chosen-bg, spot-line, spot-bg, veil, well, mark-bg; a test refuses a literal written in three components or more | developer |
| 2026-12-22 | Title of the header hidden up to 1600 px, to keep a margin over the 1560 px measured in French | orchestrator |
| 2026-12-22 | Sub-tabs of the sheet: at the sizes of the mockup they still take two lines at 1440 px, because their bar sits in the left column of the sheet (410 px for 533 px in English, 660 px in French). One line needs the bar across the whole sheet, as the mockup draws it: a layout change proposed for TASK-105, to be confirmed by the user | orchestrator |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | Accepted on the screenshot transfer-picked.png: the tick of a picked item sits in the bottom left corner of its tile | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | Header: the tabs take their tighter sizes up to 1345 px of width instead of 1300 px, so that the French header stays on one line in its widest state. Chosen on the screenshots header-1320.png and header-1320-ex.png | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | The bar of the sub-tabs of the character sheet moves now, in TASK-104, across the whole sheet above its two columns (one line at 1440 px), without waiting for TASK-105 | user |
| 2026-12-22 | Message of the last action: dark with a gold hairline for every message; the text of a failure is red | user |
| 2026-12-22 | Fonts: follow the mockup. Cinzel for the window titles, the tabs, the titles of grids and of groups; every name (item, character, collection entry, quest, skill) in Source Sans 3 | user |
| 2026-12-22 | TASK-146 is kept in milestone 1.8, reduced to its regression test and its screenshots | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | Every dialog opens in the shared window PopWindow; a guard test forbids another veil, frame or aria-modal elsewhere. Each dialog keeps its behaviour of today (focus at opening, Escape, role). Buttons sit in a fixed foot; widths of the mockups: question 500, About 540, import 640 px; no blur behind a question | developer, to be accepted by the user |
| 2026-12-22 | Not added, to ask the user: focus kept inside a dialog, focus given back at closing, label read from the title, and a dialog role for the Settings window (none of them exists today) | orchestrator |
| 2026-12-22 | New texts to confirm: alternative text of the gold picture (Gold / Or), name of the weapon set choice (Weapon set / Jeu d armes) | developer, to be accepted by the user |
| 2026-12-22 | Dead-code candidates, not removed: the i18n keys detail.goldCharacter, detail.goldStash and stash.gold, replaced by GoldLine | developer |

| 2026-12-22 | The shared window names its top placement at-top: the class top took the scoped header rule of App.vue (window off-centre, no veil); a guard test checks that no style of App.vue nor of the dialogs reaches the veil | developer, accepted by the orchestrator |
| 2026-12-22 | An increment that touches a window or a layout is looked at on a screenshot of the application before its merge | orchestrator |

| 2026-12-22 | Height thresholds of the zoom steps lowered to 900, 1100, 1250, 1500 and 1900 px: a maximised browser on a 1920 x 1080 screen is about 950 px high and stayed at 100% | user |
| 2026-12-22 | The keyboard and screen reader help of the dialogs (dialog role, label, focus kept inside, focus given back) is done in TASK-104, in the shared window | user |
| 2026-12-22 | New texts accepted: Gold / Or (image of the gold), Weapon set / Jeu d'armes (group of the buttons I / II) | user |

| 2026-12-22 | A press on the veil closes the window and its default action is prevented, so that the focus goes back to the opener; when the opener is gone or disabled, the focus goes to the window underneath; the listener of Tab is on the document, so Tab comes back into the window when the focus was lost; the box focused by program has no outline | developer, accepted by the orchestrator |
| 2026-12-22 | Settings and Move to… take the focus when they open (Escape closes them at once): behaviour change | developer, accepted by the orchestrator |

| 2026-12-22 | Display font: the mockup decides. In Cinzel: titles of windows, grids and groups, tabs, application name, and the names in the header of a sheet (character, shared stash), of the mercenary, of a skill and of a quest in their detail (the quest follows the skill, the mockup does not draw it), of a unique, runeword or set in its band. In the body font: names in lists, tiles, character cards, item card, detail of a collection entry | user (follow the mockup), detail by the developer |
| 2026-12-22 | Sub-tabs of the sheet: letters at the size of the mockup, side padding from 12 px down to 6 px with the width of the sheet (7 px at 1440 px, where the mockup draws 12 px), small size under a sheet of 800 px; both languages on one line at 1440 px | developer, accepted by the orchestrator, to show to the user |

| 2026-12-22 | Probes in Edge on the merged branch: the question window carries its name (aria-label on the box) and gives the focus back; the messages of the last action are dark with the gold hairline, the failure text red; the floating card of Transfer has no band, criterion 14 is not met in the application (increment 24) | orchestrator |

| 2026-12-22 | The floating card of Transfer and Favourites starts in the right column and is dragged from there; opening next to the item belongs to TASK-119 and TASK-129. It stops at the top of its tab, so that its band never slides under the header. Its layer is above the frames of the windows. The band of a buffer item shows the size alone (to ask the user) | developer, accepted by the orchestrator |

| 2026-12-22 | Dead code removed, the seven candidates approved: variable --selected; class picked of the rows of the sheets; class on of the tabs; name sizes smallest / tightest of the collection wall; text keys detail.goldCharacter, detail.goldStash, stash.gold; null value of the role of the shared window; classes ok / info / error of the message of the last action | user |
| 2026-12-22 | The mockups of doc/design take the new height thresholds of the zoom steps (pages and README) | user |
| 2026-12-22 | The screenshots of the user guide and its PDF are retaken after the layout tasks, in a task of its own before release 1.8: acceptance criterion 8 leaves TASK-104 | user |
| 2026-12-22 | The band of the card of a buffer item shows its owner and place too, like the other cards | user |
| 2026-12-22 | Sub-tabs of the sheet: side padding that follows the width (7 px at 1440 px) accepted | user |
| 2026-12-22 | Look of the floating card (12 px corners, shadow, band with the grip mark) accepted | user |
| 2026-12-22 | The title above the copies of a collection entry takes Cinzel now, as in the mockup | user |

| 2026-12-22 | Firefox cuts a border-image at the wrong places inside an element zoomed by CSS zoom (slight at 1.15, obvious from 1.45): the frame of a window is drawn outside the zoom, its inset and border multiplied by the zoom. Reproduced in headless Firefox on a static page; percentage slices do not fix it | developer, after the report of the user |
| 2026-12-22 | Contrast: the secondary text reaches 7:1 on every panel (lowest 7.38). The faint text is lightened to reach 7:1 | user |
| 2026-12-22 | On the highlighted row of the item shown, the status values take the main text colour (the secondary text had 5.91, 5.12 hovered) | user |
| 2026-12-22 | Title above the copies of a collection entry: gold with the hairline above it, as in the mockup; two lines in French accepted | user |
| 2026-12-22 | Dead code removed, two more candidates approved: variable --sapphire; case of a floating card with the size alone in its band | user |

| 2026-12-22 | The faint text stays at 7:1 (#b4ac9e), close to the secondary text; the mockups take the same value | user |
| 2026-12-22 | The specification asks 5.6:1 for the error text (measured 5.65 on the lightest panel); its colour does not change | user |

| 2026-12-22 | Narrow window: the shared stash goes to one column like the sheet (layout, list, card), replacing the narrow arrangement of TASK-51 in EF-COF-02 | user |
| 2026-12-22 | In one column the page does not scroll to the card after a click (as the mockup) | user |
| 2026-12-22 | Dead code 10 (--preview-width of the 1200 px block of StashDetail.vue) is removed | user |
| 2026-12-22 | Increment 28: the value of a status mark takes the main text colour on the row shown, the pictogram and the border keep the colour of the statistic | orchestrator, from the user's choice "clear text on the row" |

| 2026-12-22 | Criterion 8 (user guide screenshots, PDF, README gallery) leaves this task: it is TASK-147, done once after the layout tasks and before release 1.8 | user |

Checks of the acceptance criteria (branch feature/graphic-base at 8337b2d7):

| Criterion | Evidence |
| --- | --- |
| 1 to 4, 9 to 12 | guard tests style.test.ts, localStyles.test.ts, windows.test.ts, screen.test.ts in the full front run: 117 files, 2678 tests, 100% lines and branches, build PASS (runner, e56c38f5); screenshots of every tab |
| 5 | ratios computed from style.css (contrast guard in style.test.ts, floors 7 for the text colours); pairs under 7:1 listed in ui-design.md |
| 6 | 44 screenshots at 1440 and 1100 px on the build of e56c38f5 (22 scenarios), read by the orchestrator; the sheet and the stash in a narrow window fixed by increment 27 |
| 7 | ui-design.md rewritten and wording reviewed; font licences listed |
| 13 (was 14) | shared components mounted by the tabs; LegendRow exists and is tested but no view shows a legend yet (wired by the layout tasks) |
| 14 (was 15) | Edge probe of the drag at zoom 1 and 1.15 (increment 24) |
| 15 (was 16) | screenshots at 1920, 2560 and 3840 px of width on the final build |

Not verified: a real mouse drag of an item under the page zoom; the frame fix in the user's own Firefox (checked in headless Firefox only); the native lists of the selectors under zoom. Rust: cargo xtask verify --without-mutants GATES OK, 3338 passed, no backend source changed.

Correction of the evidence table above: its rows use the numbers of the original list (1 to 15). The rows labelled 13, 14 and 15 are the original criteria 13 (shared components), 14 (floating card) and 15 (growth with the screen); ignore the "was" labels. Since criterion 8 left, the original 9 to 15 are numbered 8 to 14.

Decisions of 2026-12-22 on the four open points of the final report:

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | Transfer tab: the sub-tab bar stays centred on the page width on both sub-tabs, inset above the full-width content of Move (as ui-design.md describes) | user |
| 2026-12-22 | Names of magic (4.05:1) and inferior (3.81:1) items on the row of the item shown: left as they are, listed in the contrast table of ui-design.md | user |
| 2026-12-22 | "Active characters" in English on the French screenshot: no defect, the capture page switched the language in the browser only and the backend still labelled in English | orchestrator |
| 2026-12-22 | Dead code 11 (color: var(--muted) of .item-badge) removed: increment 30 | user |
| 2026-12-22 | --preview-width: 300px of the 1200 px block of CharacterDetail.vue is not a dead-code candidate until checked: the restore sheet may still read it | orchestrator |

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | Page zoom capped at 1.45: on a 4K screen the page enlarged twice is far too big (increment 31, after the first merge into main) | user |
| 2026-12-22 | main pushed at eff2d6a9 before the zoom fix, on the user's choice | user |

Checks of the first merge into main (eff2d6a9): front end PASS in one pass (117 files, 2679 tests, 100% lines and branches, build PASS). Rust: two runs failed while the front-end runner ran in parallel, each on a different test of xtask compare with Windows socket error 10055; the run alone gave GATES OK, 3338 passed, 0 failed, 2 ignored.

Checks at the end (2026-12-22):

| Check | Result |
|---|---|
| Front end on the code of main (ddc92978; its frontend/ tree is the one of ec3f1ec1, checked by the runner) | PASS in one pass: 117 files, 2680 tests, 100% lines and branches, ledger empty, build PASS |
| Rust on main (backend/ unchanged since eff2d6a9) | GATES OK, 3338 passed, 0 failed, 2 ignored |
| groma scan | created 0, refreshed 134, matched 0, findings 31 |
| groma lint (tools/groma_lint.py) | 31 findings, 31 accepted, 0 new, 0 stale lines |
| Definition of Done 3 (user guide, screenshots, PDF) | not done here: moved to TASK-147 on the user's decision (after the layout tasks) |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Graphic base of the whole application, in the spirit of D2R: palette, Cinzel and Source Sans 3 fonts, gold frames of the windows of a page, buttons, sub-tabs, messages, page zoom by window size (1.45 at most), and the shared components the layout tasks build on (PopWindow, DialogHost, ViewSelector, GoldLine, PickMark, ItemCardColumn, CopyList, focusTrap, draggableCard, bufferPlace, weaponSets). 31 increments, front end and documents only; the backend is unchanged.

- Merge commits into main: eff2d6a9 (pushed) and ddc92978 (zoom capped at 1.45 and mockups aligned).
- Ships in release 1.8.
- Checks: front end 117 files, 2680 tests, 100% lines and branches, build PASS; Rust GATES OK, 3338 tests; groma lint 0 new finding.
- Documents: ui-design.md, ui-design-character-sheet.md, frontend.md, functional-specification.md, testing.md, windows-installer documents for the font licences, the mockups of doc/design.
- Left open: the user guide, its screenshots, its PDF and the README gallery are retaken by TASK-147 after the layout tasks. Names of magic and inferior items on the row of the item shown stay under 4.5:1 (user decision, listed in ui-design.md). Not checked by hand: a real mouse drag under zoom, the frame fix in the user's own Firefox, the build of the installer.
<!-- SECTION:FINAL_SUMMARY:END -->
