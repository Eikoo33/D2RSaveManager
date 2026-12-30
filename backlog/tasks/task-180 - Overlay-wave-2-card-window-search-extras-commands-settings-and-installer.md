---
id: TASK-180
title: 'Overlay wave 2: card window, search extras, commands, settings and installer'
status: In Progress
assignee: []
created_date: '2026-12-23T22:10:36Z'
updated_date: '2026-12-30T19:16:01Z'
labels:
  - frontend
  - backend
milestone: m-13
dependencies:
  - TASK-179
references:
  - doc/design/overlay-v1-mockup/README.md
type: feature
ordinal: 188000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Second wave: what moved out of the first wave (TASK-179) to keep it small: moving and pinning the card, several cards, recent searches, commands, the buffer and favourite buttons of the card, the settings of place, screen and shortcut, and the installer. Part of the overlay above the game (study and decisions: TASK-148; reference document: doc/design/overlay-study.md on feature/overlay). Work goes to the long-lived branch feature/overlay; main only gets it for 2.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The card window can be moved and pinned, and several cards can be open, up to the limit decided at the start of the wave
- [ ] #2 Recent searches are kept and offered again
- [ ] #3 Typing / lists the commands, each one arriving with the screen it opens
- [ ] #4 The settings view also edits the place (left, centre, right), the screen and the keyboard shortcut
- [ ] #5 The card has its Put in the buffer and Favourite buttons; nothing moves while the game runs
- [ ] #6 The setup installs d2r-overlay.exe, offers to install WebView2 when it is missing, and the licence notice and the manual test procedure are updated
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Waits for | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|---|
| A | 1 | rust-developer | Two settings in `settings.json`: place of the overlay (left, centre, right) and its keyboard shortcut (modifiers and one key, Ctrl+Space by default); settings route, `openapi.yaml`, golden files | TASK-179 increment 14b | `d28294cd` / `0d0e4fcd` | GATES OK, 3606 passed, 3 ignored | done |
| A | 7 | rust-developer | Several card windows, up to the limit of the application; a card can be pinned and then stays when the panel is folded, without taking the keyboard; a card can be moved; messages of the card page; places of the cards | TASK-179 increment 14b | `e5332f77` / `46160d5c` | GATES OK, 3640 passed, 3 ignored | done |
| A | 9 | rust-developer | The setup installs the program of the overlay, offers to install WebView2 when it is missing; licence notice generated again; manual test of the installer | TASK-179 increment 14b | `df2b08d6` / `354beb87` | GATES OK, 3589 passed, 3 ignored; the setup builds, never run | done |
| A | 10a | rust-developer | Icon of the application on `d2r-overlay.exe`; facts of the overlay documents corrected | 9 | `11b9dfc5` / `5cbeacd0` | GATES OK, 3607 passed, 3 ignored | done |
| B | 2, 3 | frontend-developer | Recent searches kept by the page and offered again in the empty field; typing "/" lists the 18 commands, `/fold` first, the ones without a screen greyed | TASK-179 increment 14c | `5b571982` / `a51595f5` | 4434 tests in 175 files, 100%, build green | done |
| B | 4 | frontend-developer | Settings view: place and capture of the shortcut; a letter or a digit follows the sign marked on the key | 1 | `02f5ed55` / `74dc70e7` | 4393 tests in 174 files, 100%, build green | done |
| B | 5a | rust-developer | The overlay follows the setting of the shortcut; a refused shortcut keeps the former one and is reported to the page; message `quit` of the page | 1, 7 | `5c27d6eb` / `822a4569` | GATES OK, 3654 passed, 3 ignored | done |
| B | 5b | rust-developer | The overlay goes to the screen of the game window at its start and at each opening; the panel folds by itself only towards the game | 1, 7 | `9fe57d22` / `3935022a` | GATES OK, 3691 passed, 3 ignored | done |
| B | 6 | rust-developer | The overlay follows the setting of its place; every open card follows the overlay to another screen | 5b | `91d38caa` / `47d9a178` | GATES OK, 3704 passed, 3 ignored | done |
| B | 8a | frontend-developer | Card: buttons "Put in the buffer" and "Favourite", on the first copy of the item; lists created in the application only | 7 | `2d4587cf` / `36215ec2` | 4468 tests in 176 files, 100%, build green | done |
| B | 11 | rust-developer | Corrections asked by the user: stop asked from the panel logged as an information; logs read and exported during a rotation; the backend refuses the same shortcuts as the capture; "1 socket" in the indexed text | 5a, 6 | `e590f897` / `5268e5c0` | GATES OK, 3714 passed, 3 ignored | done |
| B | 12 | rust-developer | Message `closeCards` of the panel: closes every card that is not pinned | 11 | `ad8a7d0f` / `eac05c42` | GATES OK, 3716 passed, 3 ignored | done |
| B | 8 | frontend-developer | Card page: pin, close, move by the head, several cards; commands `/close` and `/quit`; the settings view shows the shortcut that works, the one refused and a change not taken yet | 7, 5a, 12 | `9b42a828` / `ab4b2db5` | 4557 tests in 177 files, 100%, gate without gap, build green | done |
| C | 13 | frontend-developer, doc-reviewer | Five passages of the documents completed after the reviews (limit of the cards, text of an unknown command, recent searches on Enter, shortcut not told yet) | 8 | `c358c8a7` / `5b7f1ec5` | documents only, links checked: 0 problem | done |
| C | 10 | doc-reviewer, orchestrator | Wording of each document reviewed before its merge; merged result: Rust equal to the branch of increment 12 (3716 passed, 3 ignored), front equal to the branch of increment 8 (4557 tests); groma scan and lint (`4f1d3c5c`: 12 components created, 25 findings all accepted, none new) | 1 to 13 | `4f1d3c5c` | see increments 12 and 8 | done |
| C | 16 | rust-developer | The overlay stays unseen until it knows its place (no window in the centre of the screen first); first card at the left with a margin of 16 px; the Windows key refused in a shortcut | 10 | `fd286a7f` / `d3618564` | GATES OK, 3728 passed, 3 ignored | done |
| C | 14 | frontend-developer | Dead orders removed with the user's approval; `/quit` typed in full; `/set` renamed `/sets`; refusal texts without a reason; arrows of the fold; grip, pin and close visible on any background; row unselected after `/close` | 10 | `cc1b49fb` / `061c912f` | 4566 tests in 177 files, 100%, build green | done |
| C | 17, 19 | rust-developer | Band and its button put back on top at each opening and each fold (seen under the game by the user); settings read as soon as saved; orders `settingsSaved`, `askPanel`, `cardClosed`, `panel`; clicks through the pinned cards while the panel is folded; the overlay started in a job that ends it with the application | 16 | `7f030d29`, `762218b6`, `452a35d4` / `d98096f0` | GATES OK at `4ecb3675`, 3746 passed, 3 ignored | done |
| C | 18 | frontend-developer, doc-reviewer | Settings taken at once in the page; the fold arrow only on the band, down when folded and up when open; dot of the band green or red with the game; every button of a card hidden while the panel is folded; card that does not scroll (the copies, then the description); row of a closed card unselected; twelve facts of the documents fixed | 17 | `74a08c0e` … `26f45dee` / `cf52ab6a` | 4609 tests in 177 files, 100%, build green (at `23c9eea9`, documents only after) | done |
| C | 11 | user | Trial in game from a local build, with what TASK-179 added after its own trial (automatic fold, place under the band, forced end) | 10 | | | to do |
| D | 14 | developers | User guide, its screenshots and its PDF, at the end of the feature | 11 | | | to do |

Trial of increment 11 and what follows it:

| Wave | # | Agent | Content | Waits for | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|---|
| C | 11 | user | Trial in game of the waves 1 to 4, build of `2b5548b3`, folder `C:\dev\d2r-overlay-trial` | 10 | no code | every point of the checklist ticked by the user on 2026-12-29, with two remarks | done |
| D | 12 | rust-developer | Remarks of the trial: a card and a pair take the whole height of the screen under the band; the opacity chosen in the panel is passed on at once to the band, the cards and the list of the copies | 11 | `bd881eee` `7210ec63` `6e44af51` `5cdc60d0` `6ab2ec33` / `766ee06d` | rust-test-runner on `e2c4df5a`: GATES OK, 4422 passed, 0 failed, 3 ignored | done |
| D | 13 | frontend-developer | Remarks of the trial: the settings view sends the opacity at each change, the other pages apply it; the list of a tab of a card has no height limit of its own | 11 | `16d9e8ea` `e51b7a6a` `61c94bf4` `c9664730` / `e2c4df5a` | frontend-test-runner on `c9664730`: 5695 tests in 202 files, 100 % lines and branches, build green | done |
| D | 14 | doc-reviewer and orchestrator | Wording of the four documents changed, results of the trial in `overlay-study.md`, groma scan and lint | 12, 13 | `63a9783e` `dd91b139` | doc_links: 0 problems; groma lint: 34 findings, 34 accepted, 0 new | done |
| D | 15 | user | Second trial in game: the two remarks, build of `dd91b139` | 14 | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions:

| Date | Decision | By |
|---|---|---|
| 2026-12-26 | Wave 2 starts while the last increments of TASK-179 (14b, 14c) are checked; its Rust increments start from the branch of 14b | user ("enchaine sur la vague 2") |
| 2026-12-26 | Open cards: 10, the limit of the application (setting `maxFloatingCards`) | user |
| 2026-12-26 | A pinned card also stays on screen when the panel is folded (first criterion of TASK-185 brought into this wave); it never takes the keyboard | user |
| 2026-12-26 | Shortcut: free capture, at least Ctrl, Alt or Shift plus one key; Ctrl+Space stays the default; a shortcut already taken is refused with a message | user |
| 2026-12-26 | Screen: the overlay goes by itself to the screen of the game window | user |
| 2026-12-26 | The choices made during the wave are noted and asked to the user at the end of the wave, in one go, without stopping the development | user |
| 2026-12-26 | To confirm at the end: no screen setting left, main screen when the game window is not found; recent searches: the 8 last, kept by the page in the WebView2 folder of the data folder; commands of this wave: `/fold` and `/backup`; clicks through a pinned card stay in TASK-185 | orchestrator |

Decisions of the user during the wave (dialogs of 2026-12-26):

| Date | Decision | By |
|---|---|---|
| 2026-12-26 | Recent searches: the 8 last, kept by the page, as built | user |
| 2026-12-26 | Text of the settings: « L'overlay s'arrête à la fermeture du jeu. » | user |
| 2026-12-26 | The panel folds by itself only towards the game | user |
| 2026-12-26 | Forced end of the overlay after 5 seconds | user |
| 2026-12-26 | Commands: 18 commands proposed by the orchestrator and approved; the ones without a screen are shown greyed | user |
| 2026-12-26 | Alt+F4 stops the overlay | user |
| 2026-12-26 | A moved card keeps its place until it closes | user |
| 2026-12-26 | `d2r-overlay.exe` gets the icon of the application | user |
| 2026-12-26 | A pinned card keeps all its content | user |
| 2026-12-26 | A stop asked from the panel is logged as an information; an unexpected stop stays a warning | user |
| 2026-12-26 | The export of the data works during a rotation of the logs | user |
| 2026-12-26 | The text of the justification of a ledger line may be corrected (text only) | user |
| 2026-12-26 | The text of the pin keeps the word "fiche" | user |
| 2026-12-26 | Favourite lists are created in the application: no field in the card | user |
| 2026-12-26 | On a screen change, every open card follows the overlay (replaces the choice of the orchestrator: cards keep their screen) | user |
| 2026-12-26 | The folded band does not follow the game: the screen changes at the start and at each opening only | user |
| 2026-12-26 | No shortcut is shown until the backend answers | user |
| 2026-12-26 | The backend refuses Shift alone, Alt+Tab and Alt+F4, like the capture | user |
| 2026-12-26 | Rules of the cards confirmed: a card that is not pinned is replaced, the oldest one closes at the limit of 10 | user |
| 2026-12-26 | The overlay may read the process of the game through `sysinfo` to find its window | user |
| 2026-12-26 | The buttons of the card act on the first copy of the item | user |
| 2026-12-26 | An export refused by older versions is accepted | user |
| 2026-12-26 | Licence text of the Microsoft WebView2 loader and 11 `skip` lines of `deny.toml` approved | user |
| 2026-12-26 | Installer: `/WEBVIEW2=true` in silent mode, the folder `webview2/` is not moved | user |
| 2026-12-26 | "1 sockets" corrected in this wave | user |
| 2026-12-26 | The overlay lines of `CLAUDE.md` go in a commit of their own at the end of the wave | user |
| 2026-12-26 | Letters and digits of the shortcut are read from the sign marked on the key (French keyboard); AltGr combinations are refused | orchestrator, after a defect found by the developer |
| 2026-12-26 | `/fold` is the first command, so that "/" then Enter never starts a backup | orchestrator |
| 2026-12-26 | Increment 8 and its follow-up (`/close`, `/quit`, shortcut that works) share one branch and one check | orchestrator, told to the user |

Open points, kept for the user (questions stopped on 2026-12-26):

| # | Point |
|---|---|
| 1 | Dead code candidates, nothing removed: orders `showSearch`, `showSettings`, `showCard` and the function `orderedView` of `overlayShell.ts`, with a parameter of `followShell`, their tests and three rows of `frontend.md` |
| 2 | Code removed by increment 6 because the new rule made it useless (cards on several screens, screen and width per card, corner of `Places`, own height of the band button): shown to the user after the fact |
| 3 | Groma: 12 components created by the scans of the wave, not curated |
| 4 | `/c` then Enter runs `/close`; `/q` then Enter runs `/quit` without a confirmation; `/set` against `/settings` |
| 5 | Texts: the four texts of a refused or waiting shortcut (they say that another program uses it, the overlay does not know the reason); error of an invalid shortcut; `/quit` against the menu of the icon |
| 6 | Places: margin of 16 px; first card at the left when the overlay is at the right; the overlay shows centred then moves |
| 7 | Search: `sockets` no longer finds the items with one socket; the count of sockets is not indexed in French |
| 8 | Log and export: two rare cases of the export documented and not fixed; an unreadable log of the overlay fails the export, the import skips it; `LOG_NAME` written twice |
| 9 | Shortcut: the Windows key is refused; "Back to Ctrl + Space" always shown; "Ctrl + Espace" cut by a line break in the refusal line |
| 10 | Card: the six dots of the grip hardly show on a light background; after `/close` the chosen row stays |
| 11 | Another program that closes the open panel counts as the user |

Not checked by a test nor by hand: everything in real windows (cards, pin, move, shortcut refused by Windows, delay of a change, `/quit` from end to end, screen change), the Log tab against the real backend, the setup. They are in the trial of increment 11.

| 2026-12-26 | The fold arrow is only on the band: down to open, up to fold. | user |
| 2026-12-26 | The dot of the band is green when the game runs, red when it is stopped. | user |
| 2026-12-26 | A change of the shortcut or of the place is taken at once. | user |
| 2026-12-26 | The overlay ends when the application is killed. | user |
| 2026-12-26 | The clicks go through a pinned card while the panel is folded (criterion moved here from TASK-185). | user |
| 2026-12-26 | While the panel is folded, a pinned card shows none of its buttons. | user |
| 2026-12-26 | A card does not scroll as a whole: only its list of copies, then its description. | user |
| 2026-12-26 | `/quit` is typed in full; `/set` becomes `/sets`; its text is « Arrêter l'overlay »; a refusal gives no reason; the row is unselected when its card closes. | user |
| 2026-12-26 | The choice of a copy (side window, clickable list in the card, or both) is kept as a question for later; nothing is started. | user |
| 2026-12-26 | Groma (scan, lint, curation) is done at the very end of the overlay. | user |
| 2026-12-26 | Hidden buttons of a card keep their place; the red of the dot is `--error`; the tips of the band do not show in the real overlay (the mouse goes through it). | developer, to show to the user |

Remarks of the user after the trial in game (2026-12-29):

| Date | Decision | By |
|---|---|---|
| 2026-12-29 | The opacity must change at once on the other open cards. Cause: each page only read the settings again with the status, every 2 to 10 s | user |
| 2026-12-29 | A card has no scroll bar and shows whole, except when the screen is too small. Cause: windows limited to 728, list of a tab limited to 240 px | user |
| 2026-12-29 | The process passes the opacity on, rather than a channel between the pages (`BroadcastChannel`), which nobody has measured between two WebView2 windows | orchestrator |
| 2026-12-29 | The list of the copies and the panel keep their largest heights: the remark is about the cards | orchestrator |

**Merge into `main` (2026-12-30).** The user asked for it before the waves 5 to 8. `feature/overlay` is merged into `main` by `7db080dce`, version 2.0.0-beta.

| Check | Result |
|---|---|
| Rust, at `4b9e57358` (the backend did not change after it), without mutations | GATES OK, 4856 passed, 3 ignored |
| Front end, at `7d165359a` (the code did not change after it) | green, 6298 tests, 223 files |
| groma scan and lint, at `7db080dce` | map unchanged, 35 findings, 35 accepted, 0 new |

The task stays open until the second trial in the game.
<!-- SECTION:NOTES:END -->
