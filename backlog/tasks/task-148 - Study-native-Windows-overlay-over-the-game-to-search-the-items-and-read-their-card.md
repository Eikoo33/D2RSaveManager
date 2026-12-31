---
id: TASK-148
title: >-
  Study: native Windows overlay over the game to search the items and read their
  card
status: To Do
assignee: []
created_date: '2026-12-22T17:57:31Z'
updated_date: '2026-12-31T15:03:26Z'
labels:
  - backend
  - frontend
  - installer
milestone: m-13
dependencies: []
references:
  - doc/technical/architecture.md
  - https://claude.ai/artifact/CttoyA5xhwxoMGGmbiVEMf
  - doc/design/overlay-v1-mockup/README.md
priority: low
type: spike
ordinal: 156000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Long-term idea of the user (2026-12-22), not decided: a native Windows interface that shows above the game, with transparency, to search the items and read the card of one of them. The goal is to know quickly what is in stock without leaving the game.

What the user asked for:
- a native Windows window, shown above Diablo II: Resurrected, partly transparent;
- at least: the item search and the card of an item.

This task is a study: it says whether the overlay is feasible, what it costs and how it would be built. It writes no feature code. A feature task follows if the user keeps the idea.

Related: TASK-41 (Tauri desktop client) studies a native window for the whole application. The two ideas may share the same shell.

Open points to ask the user when the task is launched:
- how the overlay is called and dismissed: a global keyboard shortcut, the notification-area icon, always visible in a corner;
- what it shows beyond the search and the card: the copies of an item, the favourite lists, the free room of the mules;
- whether it only reads, or can also put an item in the buffer;
- its size and its place: a narrow band at the side, a centred window, movable or not;
- whether it must take the keyboard (typing a search steals the keys from the game) or stay click-through until called.

Points the study must check:
- display modes of the game: an always-on-top transparent window shows above a borderless or windowed game; exclusive full screen may hide it or minimise the game;
- the overlay must be a separate window that reads the saves through the existing backend. It must not inject into the game process nor read its memory: that would break the terms of the game and the rule of the project (saves read from the files only);
- the saves on disk are only up to date when the game writes them (save and exit, periodic save): what the overlay shows during a game session may be older than the game;
- technology: a small WebView2 window showing a dedicated page of the Vue front end (with TASK-41 or without it), or a native window drawn in Rust; global shortcut, transparency, click-through and focus on Windows; the `unsafe_code = forbid` rule of the backend and the allowed licences;
- how it starts: with the notification-area executable, launched at logon, or on demand;
- cost in memory and in start-up time, measured with `cargo xtask measure`.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A document of doc/ says whether an always-on-top transparent window shows above the game in each of its display modes, checked by hand on the user's machine
- [ ] #2 The study compares at least two ways to build the overlay (WebView2 page of the Vue front end, native Rust window) with their cost, their dependencies and their licences
- [ ] #3 The study states what the overlay reads and how fresh it is during a game session, and that it never touches the game process
- [ ] #4 The open points of the description are asked to the user and their answers recorded in the task
- [ ] #5 The study ends with a recommendation and, if the user keeps the idea, a feature task with its acceptance criteria
- [ ] #6 The feature task that follows the study requires a transparency the user can adjust: one opacity setting for every surface of the overlay, kept between two launches, 50% by default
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
First look of 2026-12-22 (orchestrator, a quick search, nothing tried on the machine):

| Point | What was found | Level of proof |
|---|---|---|
| Display modes of the game | Players report that the Fullscreen option of D2R is a borderless window, not an exclusive full screen. An always-on-top window should then show above it | forum posts, not Blizzard; to try on the user's machine |
| Window crate already in the backend | `winit` 0.30 (used by the notification-area loop) has a transparent window, the level always on top and `set_cursor_hittest(false)` for click-through. It draws nothing by itself: a drawing crate would be needed | documentation of winit; not tried on Windows |
| WebView2 window | Tauri v2, or `tao` + `wry` under it, gives a transparent, undecorated, always-on-top window that shows a page of the Vue front end, with `tauri-plugin-global-shortcut`. Known traps: click-through and hover do not combine well in WebView2, a shortcut already taken fails silently | blog posts and Tauri issues |
| `winit` limit | one event loop per process: the overlay window would live in the loop of the notification-area executable, or in its own process | rule already in CLAUDE.md |
| Terms of the game | No official text found on an overlay that only shows data and never reads the game. Blizzard's terms speak of unauthorized programs that read or change the game; the overlay would read the save files through the backend only | no official source found: to read in the terms of use before any release |

First opinion: feasible as a separate always-on-top window, most likely a small WebView2 window showing a dedicated page of the front end (search field, results, card), called by a global shortcut. The cheapest proof is a throw-away window of 50 lines tried above the game in each display mode.

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | The overlay uses only the backend of the project. It shows no data from outside the save files: nothing read from the game process, its memory, its window or its network | user |

Interface the user has in mind (2026-12-22, first sketch in words, to draw as a mockup before any code):

| Step | What shows |
|---|---|
| At rest | a small band at the top of the screen, not over its whole width, with a down-arrow icon |
| Click on the arrow | the band grows and shows a search field |
| Typing in the field | a small list of the items found appears under the field |
| Click on a row of the list | a small card of the item appears, independent of the band |

This answers three open points of the description: the overlay is always visible as a small band (not only on a shortcut), its place is the top of the screen, and it shows the search, a short list and the card of an item. Still open: whether the band can be moved or hidden, a keyboard shortcut to open it, how the card closes and whether several cards can stay open, what the list shows per row (name, owner, place), and whether it can put an item in the buffer.

Mockup of the four states (2026-12-22): doc/design/overlay-mockup/ (pages overlay-rest, overlay-search, overlay-results, overlay-card, overlay-all, screenshots at 1920 x 1080). Drawing choices of the mockup still to be validated by the user: bar at rest 124 x 20 px, magnifier in the field, group row with its owners and a x4 chip, line 'Saves read at 21:14', a click on a group opens the card of the first copy, card without the favourite lists block, card 16 px right of the bar. Open points listed in its README.

Screenshots of the mockup (1920 x 1080), in doc/design/overlay-mockup/: overlay-all-1920.png (the four states side by side), overlay-rest-1920.png (1. at rest), overlay-search-1920.png (2. after a click on the arrow), overlay-results-1920.png (3. while typing), overlay-card-1920.png (4. after a click on a row).

Ideas of other elements proposed by the orchestrator (2026-12-22), none decided by the user yet. All of them use our backend and the saves only.

| # | Element | What it brings in game |
|---|---|---|
| 1 | Do I already have it? | The user types the name of a found item; one line answers: number of copies and their owners |
| 2 | Compare with my copies | The card shows the differences between two copies (properties, defense), as in the Items tab |
| 3 | Free room of the mules | A short list: each mule and the largest item it can still receive |
| 4 | Runes and gems in stock | A compact table of the quantities, all characters together |
| 5 | Runewords that can be made | The runewords the runes in stock allow; a new rule to write in the backend |
| 6 | Missing items of the Collection | The user types a unique or set item name: found or missing |
| 7 | Favourite lists | A list selector instead of the search: the marked items with their place |
| 8 | Recent searches | The last five queries under the empty field; a click runs the search again |
| 9 | Quick filters | Three or four chips under the field: Uniques, Sets, Runes, With sockets |
| 10 | Pinned card | A pinned card stays shown while the bar is folded |
| 11 | Freshness of the data | A coloured dot on the bar at rest: green when the saves were just read, grey otherwise |
| 12 | Keyboard shortcut | A key opens the bar with the cursor in the field; Escape closes it and gives the keyboard back to the game |
| 13 | Move and hide | The bar slides along the top edge; a right click hides it until the next shortcut |
| 14 | Opacity setting | A transparency setting |

Limit to keep in mind: the game writes its saves only at times, so the overlay shows the state of the last save, not the present instant (element 11 makes it visible).
Advice of the orchestrator for a first version: 1, 8, 11, 12 and 13; then 3, 4 and 7 as views of the same bar.

Scope of a first version of the overlay (2026-12-22). Interactive mockup, private to the user: https://claude.ai/artifact/CttoyA5xhwxoMGGmbiVEMf (row "V1 retenue"). It extends doc/design/overlay-mockup/.

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | The first version holds three functions: the search with the card of an item, "Do I already have it?", and the free room of the mules | user |
| 2026-12-22 | The other functions drawn in the mockup are left out of the first version: runes and runewords, Collection view, favourite lists, buffer, pinned card, settings | user (consequence of the choice above) |

Drawing choices of the V1 mockup, still to be validated by the user:

| Part | Choice |
|---|---|
| Views | Two tabs under the field: Search and Mule room. The field stays visible in both |
| "Do I already have it?" | One line above the results, for a unique or a set item: the number of copies, or "you never found it" from the Collection |
| Link between the functions | A button of this line opens Mule room at the size of the item |
| Copies in the card | The list of the copies compares two values of each copy, the best one in green. A click on a copy shows its card |
| Mule room | The seven sizes of EF-MULE-04, then the mules from the most room to the least, with the grid of the inventory and of the stash and the places where the item fits |
| Freshness | The time of the last reading of the saves is always shown at the bottom |

Point to check on the user's machine: the game may show the life bar of an enemy at the top centre of the screen. The open band would cover it. The full mockup has a left / centre / right setting for this.

Scope of the first version extended (2026-12-23). It now holds six functions. This table replaces the decision "The first version holds three functions" of 2026-12-22.

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Three functions are added to the first version: the quality of the rolls of an item, the reference card of an item never found, the pieces of a set with their owners | user |
| 2026-12-23 | The buttons "Set as a goal", "Put in the buffer" and "Favourite" of the full mockup stay out of the first version, with the goals, the buffer and the favourite lists | orchestrator (consequence of the choices above, to be confirmed by the user) |

| Function added | What it shows | What exists today | What is missing |
|---|---|---|---|
| Quality of the rolls | A tab "Rolls" of the card: each variable value between its minimum and its maximum, and one score for the item | The columns min and max of uniqueitems.txt and setitems.txt are embedded in d2r-core | No route gives them. A rule for the score is to be written in business-rules.md |
| Reference card | The card of a unique or a set item never found, with its ranges ("+20 to 30 to Strength") | The Collection lists the missing entries, without their properties | A description of an item from the tables alone, without a copy in the saves |
| Pieces of a set | A tab "Set" of the card: each piece, its owner and its place, or "Missing" | The card of the application already has a block for the pieces of the set | To check: whether its content is enough for the overlay |

Points to decide or to check for the rolls:
- how the score is computed: the mockup takes the plain mean of the values;
- the values that must not count as a roll: those changed by a socketed rune, gem or jewel, by the ethereal state or by the level of the character;
- whether the runewords have a score too. The magic, rare and crafted items are not covered by the mockup.

Mockup updated: the row "V1 retenue : six fonctions" of https://claude.ai/artifact/CttoyA5xhwxoMGGmbiVEMf has three more screens (V1Reference, V1Rolls, V1Set). The figures of its items are examples.

Pieces of a set, checked on 2026-12-23: EF-OBJ-02 already gives everything the tab needs (all the pieces, the number owned, the holders and the place of each one, archives included). Nothing is missing in the rules; only the display in the overlay is new.

Scope of the first version widened to the whole mockup (2026-12-23). This replaces the scopes of three then six functions, and the line that left the buttons "Set as a goal", "Put in the buffer" and "Favourite" out.

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Every function of the full mockup is in the first version ("tout dans la v1") | user |

| Group | Functions | Known need in the backend |
|---|---|---|
| Search | Folded band, recent searches, search with card, commands typed after "/", settings of the overlay | Storage of the settings and of the recent searches |
| Judge a drop | "Do I already have it?", reference card, quality of the rolls, try on a character, pieces of a set | Ranges and score of the rolls, card without a copy, comparison with the item worn |
| Craft and tidy | Runewords that can be made, cube upgrades, free room of the mules, spare copies, buffer | Rule of the runewords that can be made, cube recipes, rule of the spare copies |
| Progress | Character, Collection, goals, session, favourite lists | Breakpoints of the speeds, storage of the goals, run counter and comparison of a session |
| While fighting | Pinned card, goals on screen, alert for a new find of the Collection | None known for the pinned card; the goals and the finds above |

The breakpoints and the cube recipes of the mockup were written from memory. They must be checked against a source before they become rules.

The limits do not change: the overlay reads nothing from the game, its data are those of the last save, and an item is never moved while the game runs.

Mockup: the board Main of https://claude.ai/artifact/CttoyA5xhwxoMGGmbiVEMf is now the reference of the first version. The row of the former reduced version is kept, with a title that says so.

Look of the overlay (2026-12-23).

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The overlay follows the art direction of the Vue interface: ui-design.md, sections "Textures", "Windows of a page", "Floating elements" and "Tabs and sub-tabs" | user |

| Part of the overlay | Look taken from the application |
|---|---|
| Folded band, search field and tabs | worn metal closed by the gold strip; tabs with the gold line and the blue gem |
| Open band | a window: stone with pale veins, gold frame with a flourish at each corner, square corners |
| Item card, goals on screen, alert | floating elements: rounded corners, very dark stone, ornament band as title |
| Buttons | stone plate; the main button of a view has the gold frame and the two gems |
| Selected row | gold bar on the left and gold highlight |

Choice of the mockup, to be validated by the user: the opacity setting fades the stone only. The frame, the texts and the metal of the header stay opaque.

Transparency of the overlay (2026-12-23). It replaces the choice on the opacity noted above.

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Every surface of the overlay is transparent ("Tout rendre transparent"): folded band, metal of the header, window, cards, goals, alert, buttons, cells and fields | user |

Choices of the mockup, to be validated by the user:
- one setting drives them all, from 30% to 100%, 50% by default;
- the texts, the images of the items and the gold lines stay opaque. The texts have a dark shadow;
- the game is not blurred behind the overlay.

Point to check on the user's machine: how the texts read above a bright scene of the game.

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The opacity of the overlay is 50% by default | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The overlay is more transparent than 50% ("plus de transparence"), asked after the test window was available | user |

Choice of the mockup that follows, to be validated by the user: 30% by default in place of 50%, a setting from 10% to 100%, a stronger dark shadow under the texts.

Test window, throw-away and out of Git: .run/overlay-test/ (lancer-essai.cmd). A WPF window, transparent and always on top, with a picture of the overlay at five opacities, the shortcut Ctrl + Space and a real text field. Checked without the game only: it shows, stays on top and gets its shortcut. The check above the game is still to be done by the user.

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Back to 50% by default for the opacity of the overlay ("revenir a 50"), in place of the 30% tried above | user |

Kept from the 30% trial, to be validated by the user: the setting from 10% to 100% and the stronger dark shadow under the texts. The mockup and the test window start at 50%.

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The transparency of the overlay must be adjustable by the user. It is a requirement of the first version, no longer a choice of the mockup | user |

State of the look to build: one opacity setting for every surface of the overlay, 50% by default. The range from 10% to 100% is the one of the mockup, still to be validated by the user. The setting is in the board Settings of https://claude.ai/artifact/CttoyA5xhwxoMGGmbiVEMf.

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The mockup of the first version is kept in the repository: doc/design/overlay-v1-mockup/ (clickable page, one screenshot per state, README) | user |

It copies the board Main of the online canvas. The boards of the former reduced version are not copied.

Study carried out on 2026-12-23. The French working note of the study is outside git (`.run/overlay-study/etude-overlay.md`, with the throw-away prototype). Its English version goes into `doc/design/` with the first task of the overlay milestone.

Results of the study

| Topic | Result | Evidence |
|---|---|---|
| Feasibility | feasible without touching the game | prototype above Diablo II: Resurrected |
| Technology | Rust, `tao` 0.38 (windows), `wry` 0.58 (WebView2), `global-hotkey` 0.11, showing a dedicated page of the Vue front end | licences and bans pass `deny.toml` unchanged (12 duplicate `windows*` crates as warnings); Tauri v2 needs MPL-2.0, egui four licences, hand-drawn Rust one (BSD-2-Clause) |
| Unsafe code | none needed, `#![forbid(unsafe_code)]` holds | prototype compiles |
| Display above the game | visible and see-through in borderless, windowed and full-screen modes of D2R | user test, 2026-12-23 |
| Keyboard | hiding the panel window gives the keyboard back to the game at once, nothing read from the game window | user test and prototype log |
| Mouse | a click goes through a pinned window to the game; click-through is per whole window, never per pixel, so one small window per surface | user test, `tao` sources |
| Frame rate | stable, judged by eye, with three small windows on empty pages | user test |
| Memory | 190 MB private for an empty window; 277 to 365 MB with the real application page, two thirds in the WebView2 GPU process; 117 MB with `--disable-gpu`; +18 to 56 MB per extra window | measured once per case |
| Start-up | page shown 0.5 to 1 s after the process starts | measured |
| Hidden window | frees nothing by itself after 11 s | measured |
| Pitfall | `wry` gives the keyboard to the page at creation by default: every window must be built with `with_focused(false)` on the webview too | found during the measurements |
| WebView2 data folder | created next to the executable by default, refused in `Program Files`: it must be given in the data folder | Microsoft documentation, seen with the prototype |
| Game tables | cube recipes (`cubemain.txt`) and speed breakpoints are not embedded | search in `backend/crates/*/donnees` |

Not measured yet: memory with the low memory level, with the suspended hidden page, after destroying and recreating the panel; dialogue between two windows (`BroadcastChannel`); transparency with `--disable-gpu`; frame rate with a counter and the real page. Two keyboard anomalies of the prototype log are unexplained: the band took the keyboard once at start-up, and the open panel sometimes loses then takes the keyboard again.

Decisions

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | All-web interface: Rust, `tao`, `wry` (WebView2), a dedicated page of the Vue front end | user |
| 2026-12-23 | A third executable `d2r-overlay.exe`, in its own process | user |
| 2026-12-23 | One notification-area icon only, the existing one: its menu starts the overlay, stops it and opens its settings; the two processes talk through a named pipe of the data folder, like `--quit` and `--open` | user need, design by the orchestrator |
| 2026-12-23 | The overlay starts when the game runs and stops when it closes; this is a setting, and the menu of the icon starts or stops it by hand | user |
| 2026-12-23 | `--disable-gpu` is tried in the first wave and becomes the default if transparency and smoothness hold in game | user |
| 2026-12-23 | The window first: skeleton, then search and card, then the new rules wave by wave | user |
| 2026-12-23 | The new backend rules are shown in the overlay and in the ordinary application | user |
| 2026-12-23 | Runs of a session are guessed from the save writes; a short study comes first, since nothing is read from the game | user |
| 2026-12-23 | When WebView2 is missing, the setup offers to install it | user |
| 2026-12-23 | The whole overlay ships at once in version 2.0, nothing before | user |
| 2026-12-23 | A long-lived branch `feature/overlay`: each wave is merged into it, `main` is merged into it regularly, and `main` only gets the overlay for 2.0 | user |
| 2026-12-23 | One Backlog task per wave, in the milestone 2.0 | user |

Points kept for the start of their wave: number of open cards, opacity range, keyboard shortcut, screen, lifetime of a session, score of a roll, source of the speed breakpoints, putting an item in the buffer from the overlay.

Corrections after the check of the study against the repository and the prototype log (TASK-177)

| Statement of the notes above | Corrected fact | Evidence |
|---|---|---|
| The two processes talk through a named pipe like `--quit` and `--open` | only `--quit` uses the named pipe, and it carries no message: a connection stops the backend. The tray menu needs a second channel to give orders to the overlay | code of `d2r-server` |
| The band took the keyboard once at start-up | the band took the keyboard at three moments of the in-game test, each after an opening of the panel, probably on a click on the band; twice it still had the keyboard when the panel folded | prototype log |
| A non-focusable window and `with_focused(false)` are enough | they are not enough for the band: the first wave must find why and test it | prototype log |
| Nothing exists for the cube, the free room and the new-find alert | `cube_upgrade` already gives the number of runes (the gems are missing); the sort, the count and the free spots of the mules exist for the shown folder; each scan already records the finds | repository |
| The game tables give the minimum and maximum of each value | the columns are in the embedded files, the code does not read them yet | repository |
| The backend must serve the overlay page | it already serves every file of its web folder; only the Vite entry is missing | repository |

Two more findings, read in the sources of `tao` 0.38 and not observed in game: `Window::set_focus` asks Windows which window is in the foreground (`GetForegroundWindow`) to compare it with its own, and when Windows refuses the foreground it simulates a press of the left Alt key (`SendInput`), which the game could receive. `wry` does not support the suspension of a hidden page on Windows (`with_background_throttling` is unsupported there).

Decision of the user (2026-12-31): the goals leave the overlay (their view, their storage, the goals on screen and the button "Set as a goal"). It replaces their lines in the tables above. TASK-184 and TASK-185 are updated.
<!-- SECTION:NOTES:END -->
