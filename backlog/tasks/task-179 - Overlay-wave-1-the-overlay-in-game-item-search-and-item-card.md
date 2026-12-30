---
id: TASK-179
title: 'Overlay wave 1: the overlay in game, item search and item card'
status: In Progress
assignee: []
created_date: '2026-12-23T22:10:31Z'
updated_date: '2026-12-30T19:16:00Z'
labels:
  - backend
  - frontend
  - installer
milestone: m-13
dependencies:
  - TASK-177
references:
  - doc/design/overlay-v1-mockup/README.md
modified_files:
  - CLAUDE.md
  - backend/.cargo/mutants.toml
  - backend/Cargo.lock
  - backend/crates/d2r-app/src/facade/tests/settings_commands.rs
  - backend/crates/d2r-app/src/settings.rs
  - backend/crates/d2r-app/src/settings/settings_error_reports.rs
  - backend/crates/d2r-app/src/settings/settings_store.rs
  - backend/crates/d2r-app/src/testing/settings_store.rs
  - backend/crates/d2r-core/translations/en.json
  - backend/crates/d2r-core/translations/fr.json
  - backend/crates/d2r-http/src/fakes.rs
  - backend/crates/d2r-http/src/router.rs
  - backend/crates/d2r-http/src/router/settings_update.rs
  - backend/crates/d2r-http/src/router/tests.rs
  - backend/crates/d2r-http/src/views/state.rs
  - backend/crates/d2r-infra/src/json_settings_store.rs
  - backend/crates/d2r-overlay/Cargo.toml
  - backend/crates/d2r-overlay/src/lib.rs
  - backend/crates/d2r-overlay/src/overlay.rs
  - backend/crates/d2r-overlay/src/page_message.rs
  - backend/crates/d2r-overlay/src/placement.rs
  - backend/crates/d2r-overlay/src/view.rs
  - backend/testdata/golden/api/en/settings.json
  - backend/testdata/golden/api/fr/settings.json
  - backend/testdata/openapi.yaml
  - doc/design/overlay-study.md
  - doc/development/development.md
  - doc/development/testing.md
  - doc/functional/functional-specification.md
  - doc/index.md
  - doc/technical/api.md
  - doc/technical/architecture.md
  - doc/technical/configuration.md
  - doc/technical/data-model.md
  - doc/technical/frontend.md
  - doc/technical/openapi.yaml
  - doc/technical/ui-design.md
  - frontend/overlay.html
  - frontend/package.json
  - frontend/src/components/OverlayApp.test.ts
  - frontend/src/components/OverlayApp.vue
  - frontend/src/components/OverlayBand.vue
  - frontend/src/components/OverlayButton.vue
  - frontend/src/components/OverlayCard.vue
  - frontend/src/components/OverlayPanel.vue
  - frontend/src/components/OverlaySettings.vue
  - frontend/src/components/OverlayStage.vue
  - frontend/src/components/OverlaySurface.vue
  - frontend/src/components/OverlayTexture.vue
  - frontend/src/locales/en.ts
  - frontend/src/locales/fr.ts
  - frontend/src/overlay.test.ts
  - frontend/src/overlay.ts
  - frontend/src/overlayFakeShell.test.ts
  - frontend/src/overlayFakeShell.ts
  - frontend/src/overlayHtml.test.ts
  - frontend/src/overlayOpacity.test.ts
  - frontend/src/overlayOpacity.ts
  - frontend/src/overlayShell.test.ts
  - frontend/src/overlayShell.ts
  - frontend/src/overlayViews.test.ts
  - frontend/src/overlayViews.ts
  - frontend/src/style.css
  - frontend/src/textures.css
  - frontend/src/textures.test.ts
  - frontend/vite.overlay.config.ts
  - start.sh
type: feature
ordinal: 187000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
First wave of the overlay above the game: the overlay opens in game from end to end, searches an item and shows its card. Part of the overlay above the game (study and decisions: TASK-148; reference document: doc/design/overlay-study.md on feature/overlay). The overlay is the executable d2r-overlay.exe (Rust, tao, wry / WebView2), a new crate of the backend workspace, showing a dedicated page of the Vue front end; it reads nothing from the game and never moves an item while the game runs. Work goes to the long-lived branch feature/overlay; main only gets it for 2.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A new crate d2r-overlay builds d2r-overlay.exe: a folded band that never takes the keyboard and a panel, both transparent and always on top, at the top centre of the main screen
- [ ] #2 Ctrl+Space and a click on the band open the panel; Esc, Ctrl+Space or the arrow fold it, and the game gets the keyboard back without a click; a shortcut already taken by another program is reported
- [ ] #3 No window of the overlay takes the keyboard without a gesture of the user (checked by a test)
- [ ] #4 The panel searches the items as the Items tab does, with the quick filters All, Unique, Set, Runeword, Magic and rare, Bases; arrows and Enter choose a result with the keyboard
- [ ] #5 A result opens the card of the item in its own window beside the panel, with its copies and their owners; one card at a time, which can be closed
- [ ] #6 The freshness line shows when the saves were read, and what is shown is read again when the revision changes
- [ ] #7 The menu of the existing notification-area icon starts the overlay, stops it and opens its settings, and shows whether the overlay runs; no second icon
- [ ] #8 The overlay starts when the game runs and stops when it closes, according to a setting
- [ ] #9 A settings view inside the overlay edits the opacity and the start with the game; the opacity applies to every surface, 50 % by default
- [ ] #10 The backend serves the overlay page; a second Vite entry and a shell bridge with a fake let the page run and be tested in an ordinary browser
- [ ] #11 The WebView2 data folder is inside the data folder; --disable-gpu is tried in game and the result decides the default
- [ ] #12 Start, stop and crash of the overlay, a refused shortcut, a missing WebView2 and a written overlay setting are logged
- [ ] #13 The overlay is tried from a local build: the installer is not changed by this wave
- [ ] #14 The overlay never simulates a key press: giving the keyboard to the panel does not go through a path that sends input to Windows (checked by a test)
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
| A | 1 | rust-developer | New crate `d2r-overlay`: the pure logic of the overlay, without a window (states folded, open, card, settings; messages of the page; orders of the tray icon; place of the windows) | `8752f64c` `0574d3db` `61ac00ed` / `787632dc` | rust-test-runner: GATES OK, 3423 passed, 0 failed, 2 ignored; merged result 3430 passed | done |
| A | 2 | rust-developer | Two settings in `settings.json`: opacity of the overlay and start with the game; settings route, `openapi.yaml`, golden files | `5149d9ee` `b80b04db` `2f30cbd0` `f7de3fe2` `68882472` / `6ee10191` | rust-test-runner: GATES OK, 3397 passed, 0 failed, 2 ignored; merged result 3430 passed | done |
| A | 3 | frontend-developer | Second Vite entry `overlay.html`; bridge between the page and the window, with its fake; empty band and panel with the textures of the application; opacity applied to every surface | `0dca5e3f` `97d173e9` `8a51759c` `a9b6a353` `39774f93` `32fdd4c4` `9cf0ac52` `e678ba22` / `4116eda6` | frontend-test-runner: 4151 tests in 169 files, 100 % lines and branches, gate without gap, build green (before and after the merge) | done |
| A | 4 | rust-developer, outside the repository | Keyboard trial on the throw-away prototype: give the keyboard to the panel without a simulated key, explain why the band took the keyboard; tried in game by the user | go-ahead of the user | outside the repository | hand test in D2R by the user: 20 openings, 20 folds, the band never in front, no simulated key | done |
| A | 1b | rust-developer | Follow-up of the logic after the decisions of 2026-12-24: reopening on the last view, the event names the window that sent the message, height of a window given by its page, documents aligned (the overlay always stops with the game) | 1 | / `3915e09c` | rust-test-runner: GATES OK, 3439 passed | done |
| A | 7a | rust-developer | Parameter `key` of `GET /api/items`: one row of the search by its grouping key, for the card | 1 | `3abb7854` `44ad7297` / `40ca6217` | rust-test-runner: GATES OK, 3436 passed on its branch | done |
| B | 6b | rust-developer | `quality` and `category` of `GET /api/items` take lists of values separated by commas, so that a quick filter makes one request sorted by quality | 7a | `773300e7` `318ce4eb` `84225b48` `51eb97cb` `28ada676` / `5987df25` | rust-test-runner: GATES OK, 3448 passed, 0 failed, 2 ignored | done |
| B | 5 | rust-developer | The real windows behind a trait: band, button of the band, panel, card; transparency, always on top, Ctrl+Space, fold that gives the keyboard back; page limited to the address of the backend; WebView2 data folder in the data folder; `tao`, `wry`, `global-hotkey` added and their licences checked; then the code that cannot be covered without a window reduced to direct calls of the libraries (`look.rs`, `session.rs` with the thin trait `System`) | 1, 4 | `00baefbc` `5d9280c4` `9b889a01` `cd897e4d` `9d1a2c15` `b1ff1d5e` `325ba9d2` `5b872924` `8940d283` `d603cf56` `5009dd44` `616e3bf8` / `744bd3a5` | rust-test-runner: GATES OK, 3503 passed, 0 failed, 3 ignored; four files of `d2r-overlay` in the coverage ledger (`native.rs`, `desktop.rs`, `main.rs`, `win32.rs`), lines approved by the user; mutations of the moved code: none missed | done; no real window was ever opened, `native_windows` stays ignored |
| B | 6 | frontend-developer | Search in the panel: field, six quick filters, results, choice with the arrows and Enter, freshness line, reading again when the revision changes, one request per filter, new try after a failed reading, height of the panel sent to its window | 3, 6b, 7 | `9e00bf44` `0f15988a` `ce06e504` `8bd00b90` `c89d2892` `d51539ae` `2284f9d1` `a6b352e9` `b605bf7e` `a4abd357` `45a94ed9` `415f5f78` `1786092e` `b0299500` `8c92489f` `2d9c04a0` / `689b1a8f` | frontend-test-runner: 4250 tests in 173 files, 100 % lines and branches, gate without gap, build green (on its branch and on the merged result) | done |
| B | 7 | frontend-developer | Card of an item in its window, with its copies and their owners; one card at a time, which can be closed; height of the card sent to its window; new try after a failed reading | 3, 7a | `be4bdf38` `c5d71485` `b417f6e8` `8f0948ab` `62d34e71` `63196baf` `c10dac65` `653be367` / `f730ea23` | frontend-test-runner: 4208 tests in 172 files, 100 % lines and branches, gate without gap, build green | done |
| B | 8 | frontend-developer | Settings view of the overlay: opacity and start with the game; reading of the status shared by the application and the overlay page | 2, 3 | `fb620cec` `69f6a58b` `50983b48` `c758227e` `eaf920f1` `e54c24d5` / `685de3ed` | frontend-test-runner: 4170 tests in 170 files, 100 % lines and branches, gate without gap, build green (after a 90 s time limit for the test of the overlay entry, which timed out under load) | done |
| C | 9 | rust-developer | Channel between the tray icon and the overlay (open the settings, stop); one instance of the overlay per data folder; one resize function for the panel and the card (Groma lint) | 5 | `050cccf0` `1321bb11` `09b399ca` `f0d8c5d2` `3e275b74` `98ba5f99` `e644a56e` / `29eead9e` | rust-test-runner: GATES OK, 3522 passed, 0 failed, 3 ignored | done |
| C | 10 | rust-developer | Start of the overlay by the application; menu of the tray icon: start, stop, settings, state shown; Quit stops the overlay first; start when the game starts and stop when it closes, according to the setting; an end of the overlay that nobody asked is logged; the lock is read without being taken; a second stop forces nothing | 2, 9, 11 | `7ed2fc38` to `ee58f6f9`, `2bab660e` `7869023d` `3944ab32` / `cdc65a81` | rust-test-runner: GATES OK, 3554 passed, 0 failed, 3 ignored; frontend-test-runner: 4252 tests in 173 files, 100 % lines and branches, build green (both on the branch that holds every increment) | done |
| C | 11 | rust-developer | The overlay stops by itself when the backend no longer answers (one request every 5 s, stop after 3 failures in a row); the detection of a crash went to increment 10 | 9 | `8dca9166` `6c0e4b75` `deb475b4` / `67f38544` | rust-test-runner: GATES OK, 3528 passed, 0 failed, 3 ignored | done |
| C | 14a | frontend-developer | Facts of the documents of the overlay pages corrected after the reviews (search, card, parameters of `GET /api/items`, coverage sentence of the README and of `ENF-07`); two guard tests | 6, 7 | `8f1cbb82` `1c81238c` `3ec93869` `b7e5427b` `9fad6c68` `50010246` `24b58e7e` / `0d9acd6e` | frontend-test-runner: 4252 tests in 173 files, 100 % lines and branches, build green | done |
| D | 12 | user | Trial in game from a local build: the three display modes, the keyboard, the band, the search and the card | 5 to 11 | trial folder outside the repository, build of `cdc65a81` | hand trial by the user in D2R: accepted ("12 c'est bon"); the click on the button of the band and the opening of a card work | done |
| D | 13 | user and orchestrator | Trial of `--disable-gpu` in game; the result sets the default | 12 | no code | measured in game: private memory 225 MB in normal mode, 196 MB with `--disable-gpu`; same look for the user: the normal mode stays the default, no setting | done |
| D | 14b | rust-developer, then doc-reviewer | Panel right under the band and no window over another; the open panel folds by itself when the player leaves it; an overlay that does not end 5 s after its stop was asked is ended by force, and Quit waits 5 s at most; without the program of the overlay the application hides everything about it; result of `--disable-gpu` and facts of the Rust-side documents | 12, 13 | `5589c3d0` `cc7184b8` `eff4a5ff` `881e388e` `f815ddb4` `7ec88698` `5e8b609b` `34c3b059` `82690b4b` `c249e5db` / `bc9f3293` | rust-test-runner: GATES OK, 3589 passed, 0 failed, 3 ignored; diff mutations of the developer: 0 missed, 0 timeout | done |
| D | 14c | frontend-developer, then doc-reviewer | Arrows of the band and of the panel turned over; no scroll bar around the surfaces; chosen row, emptied field and stacks of the card; hint sentence of the blank field; text of the stop with the game; facts of the front-end documents | 12 | `8361654b` `c0abb631` `3ff43ee0` `bbb05683` `882319bf` `27ef6b31` `b60579b1` / `2216aad5` | frontend-test-runner: 4334 tests in 173 files, 100 % lines and branches, build green | done |
| D | 15 | orchestrator | Full check by the two runners on the merged result, groma scan and lint | 14b, 14c | `0621409d` (main merged, release 1.8.1), `22166a20` (groma scan) | on `2216aad5`: rust-test-runner GATES OK, 3589 passed, 0 failed, 3 ignored; frontend-test-runner 4334 tests in 173 files, 100 %, build green; groma lint: 25 findings, 25 accepted, 0 new | done |

Events to log: overlay started, stopped, crashed; shortcut refused; WebView2 missing; overlay setting written; order received from the tray icon.

Increments 1, 2 and 3 ran in parallel, each in its own worktree created from `feature/overlay`; the wording of each changed document was reviewed by doc-reviewer before the merge. Increments 6, 7, 8 and 1b ran in parallel after their merge, then 5, 6 and 6b. The merged result of `feature/overlay` was checked by the runners at `689b1a8f` (front 4250 tests in 173 files, Rust GATES OK with 3448 passed) and increment 5 on its branch merged with it (`616e3bf8`, Rust GATES OK with 3503 passed). No window is opened on the user's desktop without their go-ahead (increments 4, 12, 13).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Scope of the first wave, decided by the user on 2026-12-23

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The first wave gives the overlay in game, the search of an item and its card | user |
| 2026-12-23 | In the wave: menu of the icon (start, stop, settings), start with the game, opacity setting | user |
| 2026-12-23 | Out of the wave: the installer; the overlay is tried from a local build | user |
| 2026-12-23 | The card shows the item and its copies; the buffer and favourite buttons come later | user |
| 2026-12-23 | One card at a time, opened and closed; moving, pinning and several cards come later | user |
| 2026-12-23 | The settings are edited inside the overlay, in its own settings view | user |
| 2026-12-23 | Shortcut Ctrl+Space, fixed for this wave | user |
| 2026-12-23 | Search with the quick filters and keyboard choice; recent searches, the already-owned line and Find room come later | user |
| 2026-12-23 | Place: top centre of the main screen, fixed for this wave | user |
| 2026-12-23 | The study document (TASK-177) is finished and reviewed before any code of this wave | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Acceptable: the window library asks Windows which window is in the foreground only to compare it with its own; nothing of the game is read nor kept; the documentation says so | user |
| 2026-12-23 | The overlay must never simulate a key press: the wave finds a way to give the keyboard to the panel that does not go through the simulated left Alt of `tao` `set_focus` | user |
| 2026-12-23 | The band took the keyboard at three moments of the in-game test: the wave finds why and tests it | finding of the developer, kept by the orchestrator |
| 2026-12-23 | The tray menu needs its own channel to the overlay: the named pipe of `--quit` carries no message | finding of the developer |

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The executable is a new crate `backend/crates/d2r-overlay/` of the existing Cargo workspace; the page is a second entry of `frontend/`; no top-level `overlay/` folder | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Increments table approved; increments 1, 2 and 3 launched | user |

Decisions of 2026-12-24 (after increments 1, 2 and 3):

| Date | Decision | By |
|---|---|---|
| 2026-12-24 | The overlay always stops when the game closes; the setting only decides whether it starts with the game | user |
| 2026-12-24 | Folding closes a card that is not pinned; a pinned card stays shown. Wave 1 has no pinned card, so folding closes the card | user |
| 2026-12-24 | Ctrl+Space reopens the overlay on the last view shown, not always the search | user |
| 2026-12-24 | Opacity from 10 to 100 %, default 50 % | user |
| 2026-12-24 | The page of the overlay has its own Vite build, run after the build of the application (one build with two entries changed the order of the style sheets of the application) | developer, accepted by the orchestrator |
| 2026-12-24 | The event of a page names the window that sent it; each window may only send its own messages | orchestrator |
| 2026-12-24 | A page gives the height of its content to its window, so that a window never covers the game with an empty transparent part | orchestrator |
| 2026-12-24 | A value of the opacity outside its range in the file is brought back to the nearest limit; the API refuses it (400 `BAD_REQUEST`) | developer, accepted by the orchestrator |

Still to confirm with the user: the golden lines follow the opacity (the mockup keeps them opaque); the settings replace the search in the panel through an icon button (the mockup has tabs); the page receives orders of the shell (`receive`) and also follows its address: one mechanism to keep.

State saved on 2026-12-24 when the session stopped:

| # | State | Commits |
|---|---|---|
| 4 | done: hand test in D2R by the user, 20 openings and 20 folds, the band never in front, no simulated key | outside the repository |
| 1b | merged, runner green (3439 passed) | merge `3915e09c` |
| 7a | merged, runner green (3436 passed on its branch) | merge `40ca6217` |
| 8 | developer finished, documents reviewed; runner not green yet (stopped; its first full run failed, cause unknown) | branch `wt/t179-8`, `eaf920f1` |
| 6 | unfinished, no report | branch `wt/t179-6`, `c89d2892` |
| 7 | unfinished, saved as one `wip:` commit, never verified | branch `wt/t179-7`, `be4bdf38` |

| Date | Decision | By |
|---|---|---|
| 2026-12-24 | `unsafe` is allowed in one module of the overlay only (the Win32 calls of its windows); forbidden everywhere else | user |
| 2026-12-24 | The band is shown with a small button to open; the cursor of the game should stay over the band | user |
| 2026-12-24 | When Windows refuses the foreground, the panel shows without the keyboard, with one log line; never a simulated key | user |
| 2026-12-24 | The card loads its group with a new parameter `key` of `GET /api/items`; it describes the first copy of the group | orchestrator |

Findings of the keyboard trial: the band took the keyboard on a click while the panel was in front; fixed by a non-focusable window, the container of its page disabled, and `MA_NOACTIVATE`; the panel takes the keyboard by its own `SetForegroundWindow` after a gesture, never by `set_focus` of `tao` (which may send a left Alt). Incident: during the first automated run, D2R very probably received a simulated Alt, because the driver did not stop when the user went back to the game.

Decisions of 2026-12-24, second session:

| Date | Decision | By |
|---|---|---|
| 2026-12-24 | The quick filter "Bases" lists the weapons and every armour (categories `weap`, `tors`, `helm`, `shld`, `glov`, `boot`, `belt`) of quality superior, normal or inferior | user |
| 2026-12-24 | A quick filter makes one request to the backend, sorted by quality, 100 rows at most; the backend accepts several qualities and several categories (increment 6b) | user |
| 2026-12-24 | "Magic and rare" follows the same form (one request, rare first, 100 rows); every quick filter asks 100 rows | orchestrator and developer, told to the user |
| 2026-12-24 | Increment 5 starts without waiting for 6 and 7; no visible window without a new go-ahead | user |
| 2026-12-24 | Increment 5, coverage: the code that cannot be covered without a window is first reduced to direct calls of the libraries; the user then approves each ledger line | user |
| 2026-12-24 | `native.rs`, `desktop.rs`, `main.rs` of `d2r-overlay` and the mutants of `take_foreground` leave the mutations: a mutant could show a window or take the keyboard | user |
| 2026-12-24 | The test of the overlay entry gets a 90 s time limit, like the test of the application entry: its dynamic import timed out under load | orchestrator |
| 2026-12-24 | `quality` and `category` become a text with a pattern in the contract, like `code`; the contract no longer checks their values | developer, to confirm with the user |
| 2026-12-24 | Search and card try a failed reading again at each status received; found as a defect of both views | developer, accepted by the orchestrator |

Still to confirm with the user, besides the points above: the card says the item is gone when a plain item becomes a duplicate or back, or when a duplicate changes owner; the card has one frame and no gold background on the described copy; the nine choices of increment 5 (button of the band, panel over the band, card window created at each opening, own log file, no icon…); the schema `QualityFacetKey` of `openapi.yaml` is a dead-code candidate.

Decisions of 2026-12-25:

| Date | Decision | By |
|---|---|---|
| 2026-12-25 | The four lines of the coverage ledger are accepted: `native.rs`, `desktop.rs`, `main.rs` and `take_foreground` of `win32.rs` of `d2r-overlay` only call `tao`, `wry`, `global-hotkey` and Win32 on real windows | user |
| 2026-12-25 | Trying these tests on the GitHub CI is a task of its own (TASK-189, milestone 2.0) | user |
| 2026-12-25 | Trait `Desktop`: `open` replaced by three gestures (`show`, `bring_to_front`, `give_keyboard`), so that their order is tested; closing order card, panel, band, button, then shortcut | developer, to confirm at the in-game trial |

To show the user at the in-game trial, found by the reviewers: the open panel covers the button of the band, so a click on it cannot fold the panel; what a click in the card does to the keyboard is not tried; the Log tab offers the category `overlay` but does not read `d2r-overlay.log`; an invalid configuration of the overlay is written on a console the executable does not have. Facts of the documents found incomplete are kept for increment 14.

Decisions of 2026-12-26:

| Date | Decision | By |
|---|---|---|
| 2026-12-26 | Increment 12 accepted; the click on the button of the band and the opening of a card were tried in game and work | user |
| 2026-12-26 | `--disable-gpu`: same look in game, the normal mode stays the default, no setting | user |
| 2026-12-26 | An overlay frozen after taking the stop order is ended by force by the application that started it; the delay of 5 s is confirmed | user |
| 2026-12-26 | Without the program of the overlay beside the application, everything about the overlay is hidden | user |
| 2026-12-26 | Text under the setting of the start with the game: "The overlay stops when the game closes.", without "always" (done in TASK-180) | user |
| 2026-12-26 | The automatic fold must happen only when the player goes to the game, not to any other application (done in TASK-180) | user |
| 2026-12-26 | Alt+F4 or a window closed by Windows stops the overlay, as built | user |
| 2026-12-26 | The Log tab reads the log of the overlay in its own list: TASK-192 | user |
| 2026-12-26 | The rule `max-width: 100%` of `.floats` (`OverlaySurface.vue`) is dead code and is removed (done in TASK-180) | user |
| 2026-12-26 | The program of the overlay gets the icon of the application (done in TASK-180) | user |

Still open before the task is closed: the automatic fold, the place under the band and the forced end were never seen in real windows; they are tried by the user with the trial of TASK-180. The acceptance criteria are checked after that trial.

**Merge into `main` (2026-12-30).** The user asked for it before the waves 5 to 8. `feature/overlay` is merged into `main` by `7db080dce`, version 2.0.0-beta.

| Check | Result |
|---|---|
| Rust, at `4b9e57358` (the backend did not change after it), without mutations | GATES OK, 4856 passed, 3 ignored |
| Front end, at `7d165359a` (the code did not change after it) | green, 6298 tests, 223 files |
| groma scan and lint, at `7db080dce` | map unchanged, 35 findings, 35 accepted, 0 new |

The task stays open until the second trial in the game.
<!-- SECTION:NOTES:END -->
