# Improvement ideas

List of planned changes (drawn up on 2026-12-08). Tick a box when the idea is delivered, and remove it at the next release (it then moves to the version history of the [README](../../README.md)). A feature in progress has its own file in [roadmap/](roadmap/) (decisions, increments, state), moved to [roadmap/archive/](roadmap/archive/) once the feature is delivered and its rules moved to the documents of their category; an archived file is no longer maintained.

## Features

- [ ] **Restore from a backup**: browse a dated backup (`YYYYMMDD`), see its characters and items, restore a character with the safe move of archiving (nothing overwritten, rollback on error).
- [ ] **History of an item or a character** over the scans: where this item was yesterday, when an item was gained or lost, evolution of gold over the scans. The application keeps no copy of the content of the scans (only their history, in `history/scans.json`, see [storage.md](../technical/storage.md)): the storage of these records is to be decided.
- [ ] **Configurable cleanup of the histories** (user's idea, 2026-12-09): purge of the scan and backup histories (`history/scans.json`, `history/backups.json`, see [storage.md](../technical/storage.md)) according to settings editable in the interface, for example a retention period or a number of entries per history, instead of today's fixed limits (RG-BD-02 for the scans, `HISTORY` for the backups). Exact settings and default values to be decided with the user.
- [ ] **Compare two states** (two backups or two scans): items that appeared, disappeared or moved (check an exchange between mules).
- [ ] **Bonuses of socketed gems and runes** added to the properties of the parent item (current limit, see [business-rules.md](business-rules.md)).
- [ ] **Required level** taking magic and rare affixes into account (current limit).
- [ ] **Collection tracking** ("Holy Grail"): uniques and sets owned / missing, percentage.
- [ ] **Moving items between characters** (and shared stashes); plan under discussion in its working file, [roadmap/item-move.md](roadmap/item-move.md). It is a move, not a copy (user decision, 2026-12-11): the item leaves its source. One or more items are moved from one character to another, in two ways:
  - **directly**, when the source and the destination are both displayed;
  - **through an internal buffer** of the application, optional: it keeps the items while switching character (or moving several in a row), then they are dropped.

  Interface to design (proposal to validate before any development):
  - **dual view**: two characters side by side (source on the left, destination on the right), with their grids (inventory, personal stash, cube, shared stash tabs). An item is dragged and dropped from one grid to the other, as archiving drags a character;
  - **selection**: click on an item, Ctrl / Shift + click for several. **Move to…** actions (choice of the character and the location) and **Put in the buffer**; also from the Items tab (search result);
  - **buffer**: a collapsible panel, visible on all views, with the number of items and their icons. They are dropped by drag and drop or with **Drop all** into a chosen grid, and emptied one by one or all at once;
  - **drop**: the destination grid shows the free cells and the planned location live (green: there is room, red: there is no room). Automatic placement is offered in the first free spot;
  - **preview before writing**: the list of items, the destination and the files rewritten; one confirms, then a toast gives the result. The action is refused if D2R is running, and cannot be forced: a warning popup says so (user decisions, 2026-12-11).

  Technical points to plan:
  - **faithful move**: the raw bytes of each item, with its sockets, its properties and its socketed items. **The moved item is never modified**, unique identifier included: no byte is regenerated or rewritten, only the position (slot, column, row) changes. The item is removed from its source: it never exists twice;
  - **free space**: checked on the backend side (inventory size of `DescribedItem`, occupied cells, potions included);
  - **writing**: both files of a move are rewritten, or neither; each modified `.d2s` / `.d2i` is written through a temporary file then renamed, after a safety copy, with rollback on error;
  - **buffer**: it survives a restart (in a file of the data folder, next to `settings.json`). It only holds references to the items to move: an item stays in its save until it is dropped (user decision, 2026-12-11);
  - **first binary writer**: this is the first feature that would modify the content of the saves, whereas archiving only moves files. A writer tested both ways (read, write, identical re-read) is needed, and mutation tests on this code. This writer will go into the `d2r-save` library, whose writing is already designed.
- [ ] **Hide consumables and miscellaneous items in the item lists, show them in the layouts** (user's idea, 2026-12-11): by default, the Items tab (search) and the item lists of the characters and stashes do not show the miscellaneous items: potions, tomes, scrolls, keys, arrows and bolts…; **the layouts (inventory, personal stash, cube, belt) draw them as real tiles, with their image, like the other items** (user decision, 2026-12-11; today potions are only hatched cells); an option lets the user show them again when needed. Today potions are never listed (their cells are returned apart, `CharacterDetail.hiddenCells`), while tomes, scrolls, arrows and bolts are. To decide with the user:
  - the form of the option: a filter of the Items tab, a setting of the settings dialog (kept in `settings.json`), or both;
  - whether potions become visible too when the option is on;
  - the exact list of the miscellaneous items (by game category: `poti`, `book`, `scro`, `key`, `misl`…).
- [ ] **Languages taken from the game**: as an option, follow D2R's language settings instead of choosing them in the application. The game's text language gives the item language (`itemLanguage`), and the dialogue (voice) language gives the interface language (`language`) ([EF-LANG-01](functional-specification.md#411-languages)). A game language that the application does not offer (today en / fr) gives English (user's decision, 2026-12-08). It remains to find where the game stores these settings.

## Interface

- [ ] **Ergonomics review of the Vue front end**, before a possible Tauri desktop client ([long term](#long-term-not-decided)): journeys, readability, consistency of the views, with the `frontend-design` skill (user's idea, 2026-12-08). The findings become ideas to validate one by one before any development.
- [ ] **Horadric Cube in the character layout**: show the content of the cube (3 × 4 grid, each item at its real size and place) in the in-game layout of a character's sheet, next to the inventory and the personal stash (user's idea, 2026-12-09). The cube items are already read and listed (`location: 'cube'`, `x/y` in the 3 × 4 grid); only the layout is missing.
- [ ] **Archive icon in the folder badges** (user's idea, 2026-12-11): the badge that gives the archive folder of an archived owner (`badge archived`, for example `MuleItem` or `MuleToto` next to a location in the Items tab) shows an archive icon inside the badge, before the folder name, so that an archived owner is recognised at a glance. The same in every similar badge: results and item card of the Items tab, set and unique panels, character list, sheet of a character and of a shared stash.
- [ ] **About** in the interface (user's idea, 2026-12-11): a view or a window "About", reachable from the interface, that gives the name and the version of the application (the version of the backend, `build` of the status), its licence (Apache-2.0), the link to the GitHub repository and its releases, and the notices of the third-party components (the notice generated by `cargo about` that the installer ships). Exact content and place in the interface to decide with the user.
- [ ] **Checkboxes shown on hover** (user's idea and answers, 2026-12-12): in the Characters tab, the checkboxes of the item rows (character and stash sheets, added by the item move, branch `feature/item-move`) and of the character cards (selection for archiving) are **invisible at rest**; a box appears when its row or card is hovered or holds the keyboard focus (it stays focusable: hidden by opacity, not removed); as soon as one item (or one card) is checked, **every box of that list stays visible** until nothing is checked any more ("Unselect all", or after a move / an archiving). **Ctrl+click** on a row or a card checks or unchecks it without opening it; the existing Shift+click range of the cards is kept. The Gmail / Google Photos pattern. To develop after the item move is merged into `main`.
- [ ] **Spots of the hovered size outlined in white** (user's idea with a screenshot, 2026-12-12): in the free-space strip of a mule (`FreeSpacePanel`, `EF-MULE-02` / `EF-MULE-03`), when an item size is hovered or focused ("Room for: 1×2 22"), the dark green dotted cells keep their colour and **each spot counted** (`fits[].spots` of `freeSpace.ts`: one rectangle of the hovered size, w × h cells) is also drawn with a **white outline** around its whole footprint, as the footprint of an item being dragged in the item move, so that the 22 places for a 1×2 item are seen one by one.
- [ ] Sheet of a played character: the item list drops to ~0 px high in a 900 px window; give it a minimum height.
- [ ] Header: the "D2R Save Manager" title wraps onto two lines when the window is narrow (~1000 px).
- [ ] Icon: simplified variant for 16 / 32 px (browser tab); `.ico` for the Windows installer and the executables (the project icon is already embedded in the executables).

## Quality and technical

- [ ] Add Stryker (mutation tests) to the front end (open decision, see [testing.md](../development/testing.md)).
- [ ] **Log management** (user's request, 2026-12-10): to define with the user, then document in [configuration.md](../technical/configuration.md) and [storage.md](../technical/storage.md). Today: a single application log, `logs/d2r-save-manager.log` of the data folder (`%USERPROFILE%\.d2r-save-manager` by default), also on the console of `d2r-server.exe` (not of `d2r-save-manager.exe`, launched at logon without a console); INFO level, not settable; English, local time; rolled by size only (`d2r.log.max-size-mb`, 10 MiB by default, `.1.log` to `.5.log` kept, the oldest lost); the histories of the scans and backups are separate JSON files. Questions to settle:
  - **which logs**: what each level records (scans, backups, git commands and their output, HTTP requests, errors of the front end that are never logged today), and whether git or the HTTP access get their own file;
  - **where**: the folder (data folder, `%LOCALAPPDATA%`, a setting), and how the user finds it (link or "open the logs folder" in the interface or the icon menu, last lines shown in the interface);
  - **rolling and retention**: by size, by day or both, number of files kept, compression of the old ones, total size bounded;
  - **level**: settable (setting, variable, `RUST_LOG`-like filter per module) and changeable without restart, DEBUG on demand to investigate a problem;
  - **content**: format (text or JSON lines), personal data written (paths with the user name, character names, git remote URL), what the installer logs.
- [ ] **Debt (set aside on 2026-12-10)**: `d2r-infra` `git_process::tests::a_git_without_answer_is_stopped_with_its_children` fails intermittently when the machine is loaded (other cargo builds in parallel): a child of git (`sleep 3; echo late > late.txt`) sometimes survives the stop after the 1 s time-out and writes `late.txt`. It passes 20 times out of 20 on an idle machine. To find out whether `stop_with_children` can miss a child started late (a real bug: an orphaned ssh after a time-out) or only the test's timing is fragile, by simulating the delay in the test, never by loading the machine: the investigation must not drive the processor to 100% (user's request, 2026-12-10: no load generator, at most one cargo build at a time with limited jobs, for example `-j 2`, and bounded loops). Until then, a failure of this test alone in `cargo xtask verify` is rerun before concluding.

## Long term, not decided

- [ ] **Tauri desktop client** (formerly an optional step of the migration, removed from it on 2026-12-10; nothing decided). It merges the former "Thick client and notification area" item of the Platform section: the notification-area icon and its menu (open, back up now, rescan, status, quit), the single instance and the launch at session logon already came with step 8 of the migration, without Tauri (user decision, 2026-12-09). What would remain:
  - **prerequisite**: the ergonomics review of the Vue front end (Interface section);
  - **`d2r-desktop`** crate: a native WebView2 window showing the Vue front end instead of the browser, with the same assembly as `d2r-server` (the use cases of `d2r-app` and the adapters of `d2r-infra`); the existing notification-area icon, single instance and launch at logon carried over;
  - **Windows notifications**: backup done or failed, game detected;
  - **automatic update**: `tauri-plugin-updater`, each update verified with a free key pair generated by the project (no paid certificate; the private key stays outside the repository, given to `release.yml` by a GitHub secret); `release.yml` publishes the installer and the update manifest (`latest.json`) in the GitHub release, and the application offers the update at start-up or from the notification area;
  - **front end**: a single change, the transport of `api.ts`. The whole front end goes through `frontend/src/api.ts` (a single `fetch` client); a transport interface can be isolated there right now, in TDD, with `httpTransport` (`fetch`, current) and later `tauriTransport` (`invoke`). The views do not change;
  - **security**: strict CSP, capabilities limited to the application's commands, no remote resource.

  Two integration options:

  | Option | Principle | Advantages | Drawbacks |
  |---|---|---|---|
  | A. Embedded local HTTP | the Tauri application launches `d2r-http` on `127.0.0.1` (free port), and the window loads the front end from this server | no change to the front end; the API remains available for a browser or scripts | a port open on the machine; two paths (window and browser) to keep consistent |
  | B. Tauri commands (`invoke`) | each route becomes a Tauri command that calls the same `d2r-app` use case | no network port, Tauri security (capabilities); faster | `tauriTransport` transport to write on the front-end side; the REST API disappears, unless option A is kept too |

  Recommendation: **A first**, which is immediate and changes nothing in the front end; **B** if the port is to be removed. The hexagonal architecture (no logic in the inbound adapters, API DTOs in `d2r-app`, see [architecture.md](../technical/architecture.md)) allows both without touching the business logic.
