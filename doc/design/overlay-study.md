# Study of the overlay above the game

[← Index](../../llm.md)

This document is the reference for building the overlay above Diablo II: Resurrected. It gives the technology, the architecture, the measurements, the missing parts and the risks.

The program `d2r-overlay.exe` exists. It opens the band, the panel and the cards. It was tried above the game, with several cards, a pinned card and a moved pair (see [Test of the overlay in the game](#test-of-the-overlay-in-the-game)). The section [d2r-overlay modules](../technical/architecture.md#d2r-overlay-modules) describes its crate. The page of the overlay exists. Its search and its settings work. Its card shows an item. The section [Page of the overlay](../technical/frontend.md#page-of-the-overlay) describes this page. The [mockup of the first version](overlay-v1-mockup/README.md) shows what the overlay looks like. The decisions and their dates are in the Backlog task TASK-148.

## Contents

- [How to read this document](#how-to-read-this-document)
- [The overlay and its constraints](#the-overlay-and-its-constraints)
- [Technology](#technology)
- [Architecture](#architecture)
- [What was measured and tested](#what-was-measured-and-tested)
- [The 23 states of the mockup](#the-23-states-of-the-mockup)
- [New rules and their sources](#new-rules-and-their-sources)
- [Waves](#waves)
- [Open points](#open-points)
- [Risks](#risks)
- [Sources](#sources)

## How to read this document

Each result has a level of proof.

| Level | Meaning |
|---|---|
| measured | a program gave the figure on one machine |
| tested in game | the person who played tried the prototype or the overlay above the game, then answered |
| read in the sources | the code of the library, or of this repository, says it |
| documented | a page of Microsoft says it |
| deduced | it follows from other facts, and nobody tried it |
| estimated | an order of magnitude without a measurement |
| not verified | nobody checked it |

Two throw-away programs gave the results. They are not in the repository.

| Program | What it does |
|---|---|
| the prototype | shows a band, a panel with a text field and pinned cards. Its pages are nearly empty |
| the lab program | opens one window on a given page, and prints times. A script reads the memory of its processes |

The names of files, views and modules marked "proposed" do not exist yet.

## The overlay and its constraints

The overlay is a set of small windows above the game. The player searches an item of the saves, judges a find and prepares the storage without leaving the game.

| Constraint | Consequence |
|---|---|
| The overlay reads nothing inside the game: no memory, no content of its window, no network | all its data come from the backend of the application. The overlay also asks Windows [a few questions](#questions-to-windows) about the windows and the screens |
| The overlay never simulates a key press | the panel gets the keyboard by another way than `set_focus` of `tao`: see [A key sent by the window library](#a-key-sent-by-the-window-library) |
| The overlay only talks to our backend | its page loads nothing from the internet |
| An item never moves while the game runs ([`RG-DEP-10`](../functional/functional-specification.md#rg-dep-10)) | the overlay prepares a move. The player does it once the game is closed |
| Every surface is transparent | one opacity setting drives them all. It goes from 10 to 100 %. The default is 50 % |
| The overlay follows the look of the application | it uses the [textures](../technical/ui-design.md#textures) and the components of the front end |

The backend looks for the process `D2R.exe` to know whether the game runs. The overlay looks for the same name to recognise the window of the game. Neither reads anything inside that process.

The data are as old as the last save written by the game. The overlay always shows when the saves were read.

### Questions to Windows

**The window in the foreground.** The question is "which window is in the foreground?". That window can be the one of the game. The window library and the overlay both ask it. Each one first compares the answer with the windows of the overlay.

| Who asks | When | Why |
|---|---|---|
| the window library | in its function `set_focus`. The overlay never calls it | to know whether its window is already in front |
| the overlay | every 100 ms, only while the panel is open | to [fold the panel](#automatic-folding) when the player goes back to the game |

**The overlay also asks which window is the one of the game.** A window is the one of the game when its process is `D2R.exe`. The table lists the questions that find this window:

| Question | About which windows | When | Why |
|---|---|---|---|
| which process owns the window? What is the name of this process? | the window in the foreground, when it is not one of the overlay | while the panel is open, unless the overlay [still has the answer](#automatic-folding) | to fold the panel only towards the game |
| which windows exist? Is each one visible? Is it minimised? | the windows of every program | at the start of the overlay, when the band shows for the first time and at each opening of the folded panel | to find the window of the game |
| which process owns the window? What is the name of this process? | the visible windows that are not minimised | at the same moments | the same |
| where is the window? | the window of the game | at the same moments | to go [to its screen](#screen-of-the-overlay) |

- The overlay asks neither the title nor the content of a window.
- It reads nothing in the memory of the game.
- It never changes the window of the game.
- The crate `sysinfo` gives the names of the processes, as in the backend. To do so, this crate opens the process of each window looked at. It reads the start time of the process. The rights it asks for would also allow reading the memory. The crate reads no memory with the options used here (read in the sources).

**The overlay also asks for the list of the screens.** It asks for the place, the size and the scale of each screen. It also asks which screen is the main one. It asks at its start, when the band shows for the first time and at each opening of the folded panel. The answers give [the screen of the overlay](#screen-of-the-overlay).

## Technology

### The choice

The overlay is written in Rust with three crates. Its interface is a page of the existing Vue front end.

| Crate | Version studied | Role |
|---|---|---|
| `tao` | 0.38.0 | creates the windows and runs their event loop. It is a relative of `winit`, the crate behind the notification-area icon |
| `wry` | 0.58.2 | places a web page in a window, with WebView2 |
| `global-hotkey` | 0.11.0 | registers a keyboard shortcut that works in all of Windows |

WebView2 is the engine of the Edge browser. Windows installs it apart from the applications. The overlay does not ship it.

### Comparison of the options

The licence results come from `cargo deny check licenses`, run in throw-away projects with the current `backend/deny.toml`. This file lists the licences the project accepts.

| Option | Crates | Licences | Memory | Reuses the front end | Mouse going through |
|---|---|---|---|---|---|
| `tao` + `wry` + `global-hotkey`, with a Vue page | 103 | all accepted as they are | 213 MB for two windows (measured) | yes | per whole window |
| Tauri v2, with a Vue page | 269 | MPL-2.0 refused (5 crates) | the same engine, so the same order (deduced) | yes | per whole window |
| Rust drawn by hand: `winit`, `softbuffer`, `tiny-skia`, `cosmic-text` | 92 | BSD-2-Clause refused | 30 to 50 MB (estimated) | no | per pixel |
| egui, through `eframe` | 224 | BSL-1.0, ISC, OFL-1.1 and Ubuntu-font-1.0 refused | 80 to 150 MB (estimated) | no | not verified |
| WPF, in C# | not concerned | outside the checks of the project | 60 to 100 MB (estimated) | no | not verified |

A second check added the window crates of the backend to the first option. `cargo deny check bans licenses` accepts the whole. It warns about 12 `windows*` crates present in two versions. `backend/deny.toml` only warns about duplicates.

The crates of the options not kept:

| Crate | What it is |
|---|---|
| `winit` | creates windows. The backend uses it already |
| `softbuffer` | puts an image computed by the processor in a window |
| `tiny-skia` | draws shapes, a small part of the Skia library |
| `cosmic-text` | lays out text over several lines |
| `eframe` | the framework that runs an egui interface in a window |

### Why this option

1. **One interface to maintain.** The item card, the badges, the languages, the textures and the fonts exist already.
2. **No new licence.** Tauri, the hand-drawn option and egui each need one.
3. **Little `unsafe` code.** The module `win32` of `d2r-overlay` holds all of it. This module makes the Win32 calls that `tao` and `wry` do not offer (see [The keyboard pitfall](#the-keyboard-pitfall), [Automatic folding](#automatic-folding) and [Window properties](#window-properties)). The rule `unsafe_code = "forbid"` holds in every other crate.
4. **A small executable.** The prototype weighs 0.94 MB (measured).

This option has two costs:

- memory, detailed in [Memory](#memory);
- a mouse setting per whole window. It decides the [cutting into windows](#one-small-window-per-surface).

The choice does not close the desktop client of Backlog task TASK-41. Tauri is built on `tao` and `wry`.

### Routes not kept

**All native.** A native interface can call the same HTTP routes as the front end.

| Reused | To build again |
|---|---|
| the descriptions of the items, made by the backend | the 23 states of the mockup: layout, scrolling, text input, tabs, grids |
| the pictures of the items and the textures | the item card, which exists in Vue |
| | the texts of the interface, which are in the front end |
| | the look, which is in CSS, and its alignment with the application at each change |

Its gains are a lower memory, a mouse setting per pixel and no need for WebView2. This route suits a band, a card and a search. It costs too much for the 23 states. It also leaves two interfaces to maintain.

**Mixed.** The parts that stay on the screen while fighting would be native. The panel and the open cards would be web pages. The pinned card would then exist twice, once in each technology. This route stays possible if the memory is a problem in game.

**WPF.** It adds a second language to the project, outside its tests and its coverage.

## Architecture

### Processes

```mermaid
flowchart TB
    Player(["Player"])
    Game["Diablo II: Resurrected"]
    Saves[("Save files")]
    subgraph Main["d2r-save-manager.exe"]
        Icon["Notification-area icon"]
        Control["Control of the overlay"]
        Backend["Backend, port 8080"]
    end
    subgraph Overlay["d2r-overlay.exe"]
        Loop["Window loop and global shortcut"]
        Watch["Watch of the backend, on its own thread"]
        Band["Band window and its button"]
        Panel["Panel window"]
        Cards["Card windows"]
        Hud["Goals and alert windows, to build"]
    end
    Engine["WebView2 processes"]
    Player -->|"menu"| Icon
    Player -->|"shortcut, click"| Loop
    Player -->|"plays"| Game
    Backend -->|"the game starts or closes"| Control
    Icon -->|"start, stop, settings"| Control
    Control -->|"starts it, watches its end, ends it by force if needed"| Loop
    Control -->|"pipe of the overlay: stops it, opens its settings"| Loop
    Main -.->|"ends: Windows ends the overlay it started"| Overlay
    Loop --> Band
    Loop --> Panel
    Loop --> Cards
    Loop --> Hud
    Band --> Engine
    Panel --> Engine
    Cards --> Engine
    Hud --> Engine
    Engine -->|"page and /api, 127.0.0.1"| Backend
    Watch -->|"does it still answer? which shortcut, which place, how many cards?"| Backend
    Watch -->|"shortcut, place, limit of the cards"| Loop
    Watch -->|"no longer: stop"| Loop
    Game -->|"writes"| Saves
    Backend -->|"reads"| Saves
```

No arrow goes from the overlay to the game.

The overlay is a third executable, `d2r-overlay.exe`, in its own process.

| Reason | Detail | Proof |
|---|---|---|
| the event loops | the icon runs on `winit`. `winit` allows one loop per process. `tao` needs a loop too | a reasoned fear: the two were not tried together |
| the failures | when WebView2 crashes or freezes, only the overlay falls. The scans and the backups go on | deduced |
| the memory | the overlay takes memory only while it runs | measured for its cost |
| the dependencies | the backend does not depend on `wry` | deduced |

### One icon

The existing icon of `d2r-save-manager.exe` is the only one. Its menu has three commands for the overlay.

| Command | What it does |
|---|---|
| start the overlay | starts `d2r-overlay.exe` with three properties of the backend: `--d2r.address`, `--d2r.port` and `--d2r.settings-file` |
| stop the overlay | sends the order `stop` to the overlay |
| open its settings | sends the order `open-settings` to the overlay |

- The application looks for `d2r-overlay.exe` beside its own executable. It looks once, when it starts. With [`d2r.tray`](../technical/configuration.md#notification-area-icon) at `false`, it does not look. The log says nothing of it.
- Without this program, the menu has no command and no line on the overlay. The application does not look at the game to start or stop the overlay. The log says so once, at the start.
- A program installed later is seen at the next start of the application.
- A line of the menu says whether the overlay runs.
- A command without effect in the current state is greyed. "Start the overlay" is greyed while the overlay runs. The other two are greyed while it does not run.
- An overlay started without the application counts too. The menu sees it, stops it and opens its settings.
- When the program is there but cannot be started, the log says why. Nothing else changes.

### Channel between the processes

Two processes of one machine can talk through a named pipe. This is a channel of Windows, opened by its name like a file. The application has two named pipes.

**The pipe of `--quit`.** The backend creates one pipe per data folder. Its name is `\\.\pipe\d2r-save-manager-` followed by a hash of the path of the folder. The module `quit` of `d2r-server` writes it. The document [Windows installer](../installation/windows-installer.md#--quit) describes it.

- The pipe carries no message. A connection alone asks the backend to stop.
- Only `--quit` uses it.
- `--open` does not use it. A second launch opens the interface in the browser by itself, at the address of its own configuration.

**The pipe of the overlay.** The orders of the icon go to the overlay through a second pipe. Its name is `\\.\pipe\d2r-overlay-` followed by the same hash. Two installations therefore do not mix.

The overlay listens on it. The icon connects to it, writes one order, then closes it. The whole text written is the order:

| Text | What the overlay does |
|---|---|
| `open-settings` | it opens the panel on the settings |
| `stop` | it stops |

- The overlay refuses any other text and logs the refusal. The log never holds the text itself.
- The overlay reads 64 bytes at most.
- The icon has 1 s to write its order and to close the pipe. After that, the overlay refuses the order and goes on.
- The pipe only takes writes. Windows lets the user of the overlay and the administrators write.
- If the pipe cannot be created, the overlay logs it and goes on without the orders of the icon.
- If the pipe stops working later, the overlay does the same.

The icon learns what became of its order:

| Answer | When |
|---|---|
| received | the whole order is in the pipe of an overlay that listens |
| not running | no overlay runs on the data folder |
| failure | the overlay runs but takes no order for 2 s, or Windows refuses the pipe |

"Received" does not mean "done". The overlay does not confirm that it has carried out the order.

The function `send` of the module `overlay_link` sends the orders. The module `overlay_control` calls it for the menu, for the end of the game and for Quit (see [d2r-server modules](../technical/architecture.md#d2r-server-modules)). `send` can wait 2 s. It never runs on the loop of the icon.

A pipe is better than an HTTP route here. Any web page could call an HTTP route.

### One overlay per data folder

The overlay holds a lock on the file `d2r-overlay.lock` of the data folder while it runs. The backend has its own lock file. The overlay and the backend can therefore run together.

- A second overlay on the same folder creates no window. It logs a line and ends with success.
- If the lock cannot be taken for another reason, the overlay creates no window. It logs the error and ends with a failure.
- The lock also tells whether the overlay runs. The menu of the icon reads it. Reading it starts nothing and sends nothing.
- The application never takes the lock to look at it. It reads a byte of the file. Windows refuses this read while another process holds the lock. An overlay that starts at this moment therefore gets its lock.

### When the overlay runs

The backend already knows whether the game runs. The field `gameRunning` of `GET /api/status` says it. The module `game_follower` of `d2r-server` looks at the game every second. The answer it gets is up to 3 s old.

| Event | What happens |
|---|---|
| the game starts | the overlay starts when its setting [`overlayStartWithGame`](../technical/configuration.md#overlaystartwithgame) asks for it |
| the game closes | the application asks the overlay to stop, even when the player started it from the menu or without the application |
| the player starts the overlay from the menu of the icon | the overlay starts, unless one already runs |
| the player stops the overlay from the menu of the icon | the application asks the overlay to stop |
| the player stops the overlay from its panel (message `quit`), or closes the open panel with Alt + F4 | the overlay stops by itself. Its exit code tells the application that the player asked for it |
| the application ends without Quit: a kill, a crash, `--quit` or Ctrl+C | Windows ends at once the overlay that the application started. An overlay started without the application stops by itself, about 20 s later |
| the backend no longer answers | the overlay stops by itself |
| the player quits the application from its icon | the application stops the overlay, then quits |

The setting [`overlayStartWithGame`](../technical/configuration.md#overlaystartwithgame) only decides whether the overlay starts with the game. It has no effect on the stop.

This table assumes that `d2r-overlay.exe` is installed. Without it, the application does nothing for the overlay (see [One icon](#one-icon)).

The overlay also stops when one of its windows is asked to close (see [development.md](../development/development.md#running-the-overlay)).

```mermaid
flowchart TB
    Look["Every second: look at the overlay, then at the game"] --> Ended{"Has the overlay started by the application ended without being asked by the application?"}
    Ended -->|"yes"| Panel{"Does its exit code say that the player stopped it from the panel?"}
    Panel -->|"yes"| Told["Log it as information. Do not start it again"]
    Panel -->|"no"| Warn["Log a warning with its exit code. Do not start it again"]
    Ended -->|"no"| Late{"Does it still run 5 s after its stop was asked?"}
    Late -->|"yes"| ForceLate["End its process by force"]
    Late -->|"no"| Change
    Told --> Change{"What changed for the game?"}
    Warn --> Change
    ForceLate --> Change
    Change -->|"nothing"| Wait["Wait 1 s"]
    Change -->|"it started"| Setting{"overlayStartWithGame?"}
    Setting -->|"no"| Wait
    Setting -->|"yes"| Runs{"An overlay already runs?"}
    Runs -->|"yes"| Wait
    Runs -->|"no"| Start{"Can the program be started?"}
    Change -->|"it closed"| Stop["Stop the overlay: see the next diagram"]
    Stop --> Wait
    Start -->|"yes, the overlay starts"| Wait
    Start -->|"no"| Missing["Log the reason"]
    Missing --> Wait
    Wait --> Look
```

- Only a change of the game counts. An overlay that stops during the game is not started again before the next game.
- A game that already runs when the application starts counts as a start of the game.
- An overlay started without the game goes on until a game closes.
- **With [`d2r.tray`](../technical/configuration.md#notification-area-icon) at `false`**, the application neither starts nor stops the overlay. A test server started this way therefore never opens it above the game of the person who plays. Only this property counts, not the icon shown. Windows can refuse the icon while the property is `true`. The overlay then still follows the game.

**A stop.** The menu, the end of the game and Quit stop the overlay in the same way:

```mermaid
flowchart TB
    Asked["Stop asked by the menu, the end of the game or Quit"] --> Mine{"Did the application start the overlay?"}
    Mine -->|"yes"| Second{"Was its stop already asked?"}
    Second -->|"yes"| Log["Log it. Send nothing"]
    Second -->|"no"| Order["Send the order stop"]
    Mine -->|"no"| Order2["Send the order stop, if an overlay runs"]
    Order --> Taken{"Order taken within 2 s?"}
    Taken -->|"yes"| Closing{"Has it ended within 5 s?"}
    Log --> Closing
    Taken -->|"no"| Force["End its process by force"]
    Closing -->|"yes"| Done["Stopped"]
    Closing -->|"no"| Force
    Force --> Done
    Order2 --> Taken2{"Order taken within 2 s?"}
    Taken2 -->|"yes"| Alone["The overlay stops by itself"]
    Taken2 -->|"no"| Refused["Log the failure. The overlay goes on"]
```

| Case | Overlay started by the application | Overlay started without it |
|---|---|---|
| it takes no order for 2 s, or Windows refuses its pipe | the application ends its process by force | the log says so. The overlay goes on, even after the end of the game |
| it takes the order but does not end | the application ends its process by force, 5 s after the stop was asked | the application does nothing more |
| a second stop | the application sends nothing and gives no more time | the application sends the order again |

- An overlay that the application has just started may not hold its lock yet. It cannot receive an order. The application then ends its process by force at once.
- The 5 s start when the stop is asked. They include the wait for the order to be taken.
- The application looks at the overlay every second. The end by force can therefore come 1 s later.
- **Quit** waits for the end of an overlay started by the application. If the overlay still runs 5 s after its stop was asked, Quit ends it by force. For an overlay started without the application, Quit only waits until the overlay takes the order. It waits 2 s at most.
- `--quit` and Ctrl+C send no order and do not wait. The paragraph "When the application ends without Quit" below says what becomes of the overlay.

**An end that nobody asked for.** The application watches the process that it started. The process may end without an order, without the end of the game and without Quit. The log then gives a warning with its exit code.

A stop asked in the panel is not such an end. The overlay then ends with the exit code 10. The log gives a line of information. Two gestures count as a stop asked in the panel:

- the message `quit` of its page;
- a request to close the open panel. Alt + F4 sends this request. Another program can send it too. The overlay cannot tell the difference.

A hidden panel receives no key. A request to close it comes from another program. The end then counts as one that nobody asked for.

An end that nobody asked for has one of these causes:

- a crash;
- a window closed from outside, except the open panel;
- a process ended from outside, for example by the Task Manager;
- a start that fails: WebView2 is missing, the lock cannot be taken or the panel cannot be created;
- a band that cannot be created, after the start. The overlay ends with the exit code 1;
- another overlay that took the lock first;
- the backend that no longer answered for a while.

The table [Exit code of a stop](../technical/architecture.md#exit-code-of-a-stop) gives the codes of the stops that the overlay decides itself. A start that fails also gives the code 1.

The log of the overlay often gives the cause. It says nothing of a crash. The application does not see the exit code of an overlay started without it.

**When the application ends without Quit.** The application then sends no order to the overlay. There are three cases:

- the application is killed, for example by the Task Manager;
- it crashes;
- `--quit` or Ctrl+C stops it.

What becomes of the overlay depends on how it was started:

| Overlay | What becomes of it |
|---|---|
| started by the application | Windows ends it at once, with its WebView2 processes |
| started without the application | it sees that the backend no longer answers. It stops by itself, about 20 s later |

The application starts the overlay in a job. A job is a group of processes that Windows handles together. The application holds the only handle of this job. When the application ends, Windows closes the handle and ends every process of the job. The application runs no code for this.

- An overlay ended this way does not close its windows itself. Its log says nothing of this end.
- After Quit, the overlay has already ended when the application ends. It ended by itself. If it still ran 5 s after its stop was asked, the application ended it by force. Windows then ends only its WebView2 processes that are still closing.
- When an overlay stops while the application runs, Windows ends nothing. The WebView2 processes of the overlay close by themselves.
- Windows can refuse the job. The overlay then starts without it, and the log gives a warning. This overlay stops by itself, like an overlay started without the application.

**When the application starts again within about 15 s.** This case only concerns an overlay outside a job. It was started without the application, or Windows refused its job. The case does not come after Quit, the setup or the uninstaller, because they stop the overlay. The overlay does not have the time to see that the backend is lost. It goes on. The new application treats it as an overlay started without the application. It never ends this overlay by force. It does not log an end that nobody asked for.

**When the backend is lost.** The overlay sends a request to the backend again and again. The backend is lost when several requests in a row get no answer.

| Point | Choice | Reason |
|---|---|---|
| request | `GET /api/settings` | this route is light and never waits for a scan |
| answer | any answer counts, even an error | a backend that refuses still runs |
| pause before each request | 5 s | the overlay stops soon after the backend |
| longest wait for an answer, once connected | 5 s | a frozen backend counts as lost |
| longest wait for the connection | none of its own | Windows refuses by itself a port where nobody listens |
| failures in a row | 3 | a busy or restarted backend does not stop the overlay |

- One answer sets the count of failures back to zero.
- `GET /api/status` does not suit, because it can wait for a scan.
- An overlay started without the application stops about 20 s after the end of the backend. Windows takes about 2 s to refuse each request.
- It stops about 30 s after the last answer of a frozen backend.
- The overlay sends a first request as soon as its hidden panel is created. The answer gives its [place](#place-on-the-top-edge) and its [shortcut](#keyboard-and-mouse). The overlay needs its place to show. A failure of this request does not count.
- The next requests follow the rule of the table. A backend that is not ready yet has at least 15 s to answer.
- A thread of its own sends the requests. The windows never wait for it.
- The overlay sends one more request as soon as its page has saved the settings. This request does not replace the next one of the table. Its failure does not count.

`--quit` keeps its rule. It targets the backend of a data folder, not the overlay.

### The page

| Part | Choice | State |
|---|---|---|
| Entry | a second page of the front end, `overlay.html`, built by Vite after the first one | exists. `npm run build` writes it. It has a build of its own ([why](../technical/frontend.md#build-of-the-overlay-page)) |
| Serving | the backend serves every file of its web folder outside `/api` | exists. `overlay.html` needs no new route |
| Views | one address per view, see the table of the views below | all exist, except the one of the goals. The table below gives the state of each view |
| Shell bridge | a module `overlayShell.ts` between the page and its window | exists. See its [messages and its orders](../technical/frontend.md#bridge-to-the-window) |
| Shared screen state | `BroadcastChannel`, a channel of the browser between pages of one address | not verified. The fallback is a relay by the process |

**The views.** `View` of `d2r-overlay` writes every address of this table, except the one of the goals.

| Address | What the view shows | State |
|---|---|---|
| `#/band` | the band | built, without its count. The band shows "–" in its place. The dot is green while the game runs, red while it does not run, grey before the first status |
| `#/panel` | the tabs of the panel: the search and the lists | built |
| `#/settings` | the settings, in the panel | built |
| `#/card/<key>/copy/<id>` | the card of one copy of a row of the search results. The address holds the encoded key of the row and the encoded identifier of the copy | built |
| `#/card/<key>/copy/<id>/pinned` | the same card, pinned | built |
| `#/card/<key>/copy/<id>/with/<with>`, with or without `/pinned` | a [pair](#place-of-a-pair): two copies of an item, side by side. `<with>` is the encoded text of the field `with` of the message `openCard` | built |
| `#/card/reference%3A<key>`, with or without `/pinned` | the card of an item without a copy to show. `<key>` is the encoded key of its entry in the Collection | built |
| `#/copies/<key>` | the list of the copies of this row. `<key>` is an encoded identifier. It holds the key of the row and the text of the search: `<key>?q=<text>`. A click on a copy opens its card | built |
| `#/hud` (proposed name) | the goals | to build |

The page can reuse these parts of the front end:

| Part | Role |
|---|---|
| `api.ts` | the client of the API |
| `i18n.ts` | the texts in English and French |
| `ItemTooltip` | the text of an item, as in the game |
| `setInfo.ts` | the reading of the pieces of a set |
| `CopyList` | the list of the owners of a piece |
| `RollsList` | the rolls of an item, with their ranges |
| `textures.css` | the textures |
| `itemBadges.ts` | the status icons. The page does not use them yet |
| `copyDifferences.ts` | the lines that differ between the copies of an item. The page does not use it yet |
| `freeSpace.ts` | the free room of a grid, for each item size |

**The shell bridge.** The page asks its window to open, fold, pin or move. The bridge carries these requests. It has two forms:

| Form | Where | What it does |
|---|---|---|
| real | in the overlay | sends a message to the process, through the handler of `with_ipc_handler` of `wry` |
| fake | in an ordinary browser | shows every surface in one page, like the mockup |

The fake lets the front end of the overlay be written, tested and captured without any window.

**The messages.** The page sends a JSON text. `PageMessage` of `d2r-overlay` reads it. It accepts only the messages of this table. It refuses any other text.

| Message | What the page asks or says | Windows that may send it |
|---|---|---|
| `{"type":"toggle"}` | open the panel, or fold it | band |
| `{"type":"fold"}` | fold the panel | panel |
| `{"type":"escape"}` | Escape was pressed. Close the list of the copies when it is open. Otherwise, fold the panel | panel, card, list of the copies |
| `{"type":"openSearch"}` | show the search in the panel | panel |
| `{"type":"openSettings"}` | show the settings in the panel | panel |
| `{"type":"openCard","itemId":"<key>"}` | show the card of an item without a copy to show. The key is `reference:unique:<id>` or `reference:set:<id>`. Only the panel sends this form. The process also accepts it from the list, and with the key of a row. The page shows no card for the key of a row alone | panel, list of the copies |
| `{"type":"openCard","itemId":"<key>","copy":"<id>"}` | show the card of one copy of the row that has this key. An example of `<key>`: `unique:7`. An example of `<id>`: `/Eikar#0` | panel, list of the copies |
| `{"type":"openCard","itemId":"<key>","copy":"<id>","with":"<with>"}` | show a [pair](#place-of-a-pair): the copy `<id>` and another copy of the item, in one window. An example of `<with>`: `spare:/Toto#3` | panel, list of the copies |
| `{"type":"openCopies","itemId":"<key>?q=<text>"}` | show the list of the copies of this row that the text of the search finds. If the list already shows this row for the same text, close it. If it shows another row or another text, its window takes the new list | panel |
| `{"type":"closeCopies"}` | close the list of the copies | panel, list of the copies |
| `{"type":"previousCopy"}`, `{"type":"nextCopy"}`, `{"type":"chooseCopy"}` | give ↑, ↓ or Enter to the page of the list of the copies, with [an order](../technical/architecture.md#order-of-a-key-for-the-list-of-the-copies) | panel |
| `{"type":"closeCard"}` | close the card that sends it | card |
| `{"type":"closeCards"}` | close every card that is not pinned | panel |
| `{"type":"pinCard"}` | pin the card that sends it | card |
| `{"type":"unpinCard"}` | unpin the card that sends it | card |
| `{"type":"grabCard"}` | start a move of the card that sends it | card |
| `{"type":"moveCard","x":<integer>,"y":<integer>}` | move the card that sends it | card |
| `{"type":"contentHeight","height":<integer>}` | the height of the content of the window | panel, card, list of the copies |
| `{"type":"opacity","percent":<integer>}` | show this opacity in the other windows at once, with [an order](../technical/architecture.md#order-of-the-opacity) | panel |
| `{"type":"askShortcut"}` | which shortcut the overlay listens to. The process answers with [an order](../technical/architecture.md#order-of-the-shortcut) | panel |
| `{"type":"askPanel"}` | whether the panel is open. The process answers with [an order](../technical/architecture.md#order-of-the-panel) | band, card |
| `{"type":"settingsSaved"}` | the settings of the overlay have just been saved. The process reads them at once | panel |
| `{"type":"quit"}` | stop the overlay | panel |

Only `openCard` names a card. The messages of a card about itself, such as `pinCard` or `moveCard`, name nothing. They are the same for a pair.

The process does not read the text of `with`. It only gives it back to the page. It refuses these messages:

- a message with an empty `with`;
- a message whose `with` is not a text;
- a message with a `with` but without `copy`.

The process knows which window sent a message. A page cannot act for another window. A message has no effect when its window may not send it.

While the overlay is folded, only these messages have an effect:

- `toggle` opens the panel. A `toggle` can leave the page before a fold and reach the process after it. The panel then opens again.
- `contentHeight` changes the height of the hidden panel. The panel stays hidden. This message also changes the height of a pinned card.
- `closeCard` closes a pinned card. `unpinCard` closes it too: only a pinned card stays while the overlay is folded. The page sent these messages just before the fold.
- `askShortcut` and `askPanel` get their answer. The panel stays hidden.
- `openCopies` gets the order `copiesClosed`. No list opens.
- `settingsSaved` makes the process read the settings. The panel stays hidden.
- `opacity` reaches the other pages. The panel stays hidden.
- `quit` stops the overlay. The page can send it just before a fold. The process then reads it after the fold.

**The orders.** The process runs a script in a page to tell it something. The orders are in this table:

| Order | What the process says | Page that receives it |
|---|---|---|
| [`shortcut`](../technical/architecture.md#order-of-the-shortcut) | which shortcut works, and which one was refused | panel |
| [`cardClosed`](../technical/architecture.md#order-of-a-closed-card) | which row has just lost its last card, or which pair has just closed. It is then no longer the chosen one | panel |
| [`copiesClosed`](../technical/architecture.md#order-of-a-closed-list-of-the-copies) | which row the list of the copies no longer shows. This row is then no longer marked | panel |
| [`previousCopy`, `nextCopy`, `chooseCopy`](../technical/architecture.md#order-of-a-key-for-the-list-of-the-copies) | which key the player typed in the panel for the list | list of the copies |
| [`panel`](../technical/architecture.md#order-of-the-panel) | whether the panel is open. The arrow of the band points up or down. The buttons of a pinned card show or not | band, card |
| [`opacity`](../technical/architecture.md#order-of-the-opacity) | which opacity to show at once | band, card, list of the copies |

**The opacity.** The player moves the slider of the opacity in the settings. The other windows follow the slider while it moves.

1. The page of the panel sends `opacity` each time the value of the slider changes.
2. The process gives the value to the other pages. It does not keep the value.
3. The page of the panel saves the setting itself. The process does not save it.

The value is an integer from 10 to 100, like the setting [`overlayOpacity`](../technical/configuration.md#overlayopacity). The process refuses a message with any other value.

**The pin.** The page of a card learns from its address whether the card is pinned.

1. A new card is not pinned. Its address is `#/card/<key>/copy/<id>`. The address of the card of an item without a copy to show is `#/card/reference%3A<key>`. The address of a pair is `#/card/<key>/copy/<id>/with/<with>`.
2. The page sends `pinCard`. The page changes nothing by itself.
3. The process loads the same address with `/pinned` at its end. Only the part after `#` changes. The page therefore stays and receives the event `hashchange`. The pin works in the game.
4. The page shows the card as pinned. It does not read the item again. `unpinCard` works in the same way, in the other direction.

The encoded parts of the address never hold a `/`. A `/copy/`, a `/with/` or a `/pinned` of the address is therefore never inside one of them.

**The move.** The page follows the mouse. The process moves the window.

1. The player presses the head of the card, outside its buttons. The page captures the pointer. It keeps `screenX` and `screenY`, then sends `grabCard`.
2. At each move of the pointer, the page sends `moveCard`. `x` and `y` are the distances to the right and down from the point of the press. They are not the distances from the previous message.
3. The page sends nothing at the end of the move. It stops when the pointer is released or when the capture is lost.

- The page takes `screenX` and `screenY`, not `clientX` and `clientY`. The page moves with its window. `clientX` therefore hardly changes.
- The distances are integers, in logical pixels. The page rounds them.
- The page does not send the same distances twice in a row. The window can move under a still pointer. The browser can then report a move.
- Without `grabCard`, `moveCard` does nothing. A fold ends the move. Another item in the same card ends it too.

**The height of the content.** The empty part of a transparent window takes the clicks meant for the game. The panel, the card and the list of the copies therefore take the height of their content. The search and the settings of the panel send `contentHeight`. The card and the list send it too. These rules apply:

- The height is a positive integer, in logical pixels. A logical pixel is a CSS pixel of the page. The page rounds a decimal height up.
- The page sends the height that its content needs, not the height of the window.
- The page sends the height once its view is drawn. It sends it again each time the height changes. A hidden page sends it too.
- The band and its button keep their height.
- The process limits the height. The section [One small window per surface](#one-small-window-per-surface) gives the largest height of each window. A card is cut only when its content is higher than the screen under the band. It then [scrolls its open tab, then its description](../technical/frontend.md#height-of-a-card). The search and the settings scroll as a whole.

### One small window per surface

Windows lets the mouse go through a whole window, or not at all. `tao` sets it with `set_ignore_cursor_events`. This function gives the window the styles `WS_EX_TRANSPARENT` and `WS_EX_LAYERED`. `wry` places WebView2 in an ordinary child window. A setting per pixel would need the other hosting mode of WebView2. `wry` does not offer it.

| Option | For | Against |
|---|---|---|
| one window over the whole screen | one page, no state to share | it takes every click of the game |
| **one small window per surface** | the game keeps its clicks everywhere else | one more page process per window, a state to share |

The small windows are therefore the only choice with this technology.

The first five windows exist. The goals and the alert are to build. One part of the table is only a proposal: the alert never takes the keyboard. Nobody has decided it.

| Window | Content | Takes the keyboard | Mouse |
|---|---|---|---|
| band | the folded overlay, on the top edge of the [screen of the game](#screen-of-the-overlay), at the [chosen place](#place-on-the-top-edge) | never | goes through it |
| button of the band | nothing. The band draws the arrow under it | never | a click opens the panel, or folds it |
| panel | search, views, settings | when the player opens it | normal |
| card | the card of an item. Each card has its window | never by itself. See [The keyboard and the cards](#the-keyboard-and-the-cards) | normal while the panel is open. The mouse goes through a pinned card while the overlay is folded |
| list of the copies | the copies of a row of the search. It works like a menu. A click or Enter in the panel opens it | never by itself. It has the measures of a card. The panel sends it the arrows and Enter | normal. The list closes when the overlay folds |
| goals | the goals shown while playing | never | the mouse goes through it, according to a setting |
| alert | a new find | never | undecided. The mockup has a close button on the alert. This button needs a window that receives the mouse |

**Places.** `Places` of `d2r-overlay` computes the size and the place of each window. The figures are in logical pixels. At a Windows scale of 150 %, one logical pixel is 1.5 physical pixels. The table gives the places of an overlay at the centre. [Place on the top edge](#place-on-the-top-edge) gives the places at the left and at the right.

| Window | Width × height | Place |
|---|---|---|
| band | 148 × 26 | top centre |
| button of the band | 40 × 26 | top centre, over the arrow of the band |
| panel | 640 × 544 at most | centred, right under the band |
| first card | 304 × 728 at its opening, then the height of its content | 16 to the right of the panel, 60 below the top of the screen |
| pair | 618 × 728 at its opening, then the height of its content | 16 to the right of the panel, 60 below the top of the screen. See [Place of a pair](#place-of-a-pair) |
| list of the copies | 304 × 728 at most | the free column nearest to the panel. See [The list of the copies](#list-of-the-copies) |

- The widths come from the mockup. So does the place of the card.
- The heights of the panel and of the card come from the state `card` of the mockup. These two windows start at these heights. The panel never grows taller. A card can.
- The panel and the card then take the height of their content. The message `contentHeight` gives it (see [The page](#the-page)).
- The band, the panel and the first card do not overlap at their opening. The button of the band can therefore be clicked while the panel is open.
- The overlay creates the window of a card when the card opens. It destroys this window when the card closes. No card window waits hidden, because each window costs memory (see [Memory](#memory)).
- Another reason is in `tao` (read in the sources). `tao` shows a new window without activating it. It activates a window that it shows again. A card window shown again would then take the keyboard from the search.
- An open card can take a new item. It then keeps its window.
- The height that a card needs depends on its item. Some cards need more than 728 (see [Height of the cards](#height-of-the-cards)).
- The [height of a card](#height-of-a-card) follows its content. A pair has the same rule.

<a id="height-of-a-card"></a>**The height of a card.** A card shows whole, unless the screen is too low. Its largest height is that of the screen minus that of the band. On a screen 1080 high, it is 1054.

```mermaid
flowchart TB
    Content["The page gives the height of its content"] --> Fits{"Does the content fit between the top of the card and the bottom of the screen?"}
    Fits -->|"yes"| Keeps["The card keeps its top"]
    Fits -->|"no"| Room{"Is the content higher than the screen under the band?"}
    Room -->|"no"| Up["The card goes up, just enough"]
    Room -->|"yes"| Cut["The card goes up to the bottom of the band. It ends at the bottom of the screen. Its page scrolls"]
```

- A card never goes over the band because of its height. Only the player can put it there. The card then keeps its top while its content fits.
- The overlay chooses the place of a new card for a height of 728. The page has not given its height yet.
- When the windows around it change, the card that is not pinned goes to the place of a new card, unless the player has moved it. If it is too high for this place, it stands higher, just enough.
- A card that went up can come down again, in this order:
  1. The overlay gives the card a new place, for another item or beside the list of the copies.
  2. The page of the card gives its next height.
  3. The card comes down as far as its content lets it. It never goes lower than the top of its new place.
- A card that the player has pinned or moved does not come down.
- Without a new place, a card that went up keeps its top when its content gets lower.
- A card that goes up can cover the head of a card behind it. This happens only when the two cards share a column.

<a id="on-a-small-screen"></a>**On a small screen.** The sizes of the screen in the table below are in logical pixels. At a Windows scale of 200 %, a screen of 1920 × 1080 has 960 × 540 logical pixels.

| Screen | What `Places` does |
|---|---|
| at least 1280 wide | nothing: the card fits beside the panel |
| 960 to 1280 wide, overlay at the centre | it moves the panel to the left, just enough for the card. The panel stays under the band |
| 976 to 1280 wide, overlay at the left or at the right | nothing: the card fits beside the panel |
| 960 to 976 wide, overlay at the left or at the right | it reduces the margin of the panel, just enough for the card |
| less than 960 wide | it narrows the panel, the gap and the card in the same proportion. The panel has no margin left |
| less than 788 high | it moves the card up, no higher than the bottom of the band |
| less than 754 high | it also shortens the card at its opening |
| less than 570 high | it also shortens the panel |

- The panel has the same place with or without a card. Only the [list of the copies](#side-of-the-list) and a [pair](#place-of-a-pair) can move it.
- A pair is one card wide on a screen less than 1274 wide.
- `Places` keeps every window inside the screen.
- The heights of the table are those of the opening. A card with a higher content can [go up](#height-of-a-card) on a higher screen too.

**Several cards.** The overlay follows the rule of the [floating cards](../technical/frontend.md#several-floating-cards-usefloatingcards) of the application, with one difference. In the overlay, the choice of an item closes every other card that is not pinned. This diagram starts when the player chooses an item in the search:

```mermaid
flowchart TB
    Asked["A copy, or an item without a copy to show, is chosen"] --> Same{"Is its card already open?"}
    Same -->|"yes"| Raise["Put this card above the others, at the place of a new card. Close every other card that is not pinned"]
    Same -->|"no"| Unpinned{"Is there a card that is not pinned?"}
    Unpinned -->|"yes"| Take["The one opened last will show the new item, at the place of a new card. Every other card that is not pinned closes"]
    Unpinned -->|"no"| New["The new item will have its own window"]
    Take --> Limit
    New --> Limit{"Would there be more cards than maxFloatingCards?"}
    Limit -->|"yes"| Oldest["Close the oldest card, even pinned, and log it"]
    Oldest --> Limit
    Limit -->|"no"| Show["Show the item"]
```

A pinned card that is already open keeps its place. So does a card that the player has moved.

- Each copy of a row has a card of its own. Two of these cards can be open at once.
- A [pair](#place-of-a-pair) is one card. It opens, moves, is pinned and closes as a whole. It counts for one in the limit.
- A pair is not the card of its copy. The two can be open at once. Two pairs of the same copy are two cards too, when their `with` differs.
- The limit is the setting [`maxFloatingCards`](../technical/configuration.md#maxfloatingcards) of the application, 10 by default.
- The overlay asks the backend again and again whether it still answers (see [When the overlay runs](#when-the-overlay-runs)). It reads the limit in these answers. It uses 10 until the first answer that holds a valid limit. It sends the first request at its start.
- A lower limit closes no card at once. It applies at the next opening of a card.

<a id="several-cards-place"></a>**Place of a new card.** `Places` takes the first of these places:

1. The columns at the right of the panel, from the nearest one.
2. The columns at the left of the panel, from the nearest one.
3. The place of the first card, moved down by steps of 32. When the bottom of the screen stops it, the same steps start again 32 further towards the panel.

- While the list of the copies stands at the left of the panel, the columns at the left come first.
- A column is free when neither a card nor the [list of the copies](#list-of-the-copies) covers a part of it.
- A place of the third kind is taken when the corner of a card or of the list is less than 32 away, both across and down. Otherwise, it is free. The head of the window below therefore stays in view.
- Without any free place, the card opens at the place of the first one.
- A column that would pass a side of the screen does not count. An overlay at the right therefore opens its first card at the left of the panel.
- On a screen of 1920 × 1080, the number of columns depends on the place of the overlay:

  | Place | Columns |
  |---|---|
  | left | three, at the right of the panel |
  | centre | four: two at the right of the panel and two at its left |
  | right | three, at the left of the panel |

<a id="place-of-a-pair"></a>**Place of a pair.** A pair shows two copies in one window. This window is 618 wide: two cards of 304 and 10 between them. It stands against the panel, like a card. When a pinned window is already there, the pair opens further away.

```mermaid
flowchart TB
    Opens["A pair opens"] --> Holds{"Is the screen at least 1274 wide?"}
    Holds -->|"no"| One["The pair is one card wide: 304, or less on a very narrow screen. It takes the place of a card. The page puts its two cards one above the other"]
    Holds -->|"yes"| Free{"Is there room for the pair beside the panel, at the right, then at the left?"}
    Free -->|"yes"| Beside["The pair goes there. The panel stays at its place"]
    Free -->|"no"| Shift{"Would there be room with the panel moved?"}
    Shift -->|"yes"| Moves["The panel goes the shorter way. It goes to the left if both ways have the same length. The pair stands against it"]
    Shift -->|"no"| Over["Only the pairs count. The panel makes room for the pair. The pair can cover a part of a card. If needed, it goes down by steps of 32"]
```

- 1274 is the width of the panel, of the gap of 16 and of the pair.
- The width of a pair depends on the screen only. The other windows do not change it.
- The process does not give this width to the page. The page follows the width of its window.
- A pair never opens over the panel nor over the band. Only the player can put it there.
- The next card is 22 away from the pair, not 16. The columns keep their step of 320.

The table gives the places without another card and without the list of the copies. The figures are the distances from the left side of the screen, in logical pixels.

| Screen | Overlay | Panel without a pair | Panel with a pair | Pair |
|---|---|---|---|---|
| 1920 × 1080 at 100 %, 1920 wide | left | 16 | 16 | 672 |
| | centre | 640 | 640 | 1296 |
| | right | 1264 | 1264 | 630 |
| 1920 × 1080 at 125 %, 1536 wide | left | 16 | 16 | 672 |
| | centre | 448 | 262 | 918 |
| | right | 880 | 880 | 246 |
| 1920 × 1080 at 150 %, 1280 wide | left | 16 | 6 | 662 |
| | centre | 320 | 6 | 662 |
| | right | 624 | 634 | 0 |
| 2560 × 1440 at 100 % or 3840 × 2160 at 150 %, 2560 wide | left | 16 | 16 | 672 |
| | centre | 960 | 960 | 1616 |
| | right | 1904 | 1904 | 1270 |

**The panel and the other windows, while a pair is open.**

- The panel makes room for the pinned cards too. It also makes room for the card that opens beside a pinned pair. When there is no room for all, only the pairs count.
- The panel keeps away from every open pair that is two cards wide, pinned or moved by the player. A pinned pair keeps it away after a fold and at the next opening too.
- Sometimes the panel has no place away from a pinned pair. This can happen when the setting or the screen changes. The pair then goes beside the panel.
- The panel comes back to its place when the pair closes. If the list of the copies is open, the panel waits until the list closes.
- The card that is not pinned follows the panel, unless the player has moved this card.
- The player can put a pair where the panel has no place away from it. The panel then takes the place that it would have without this pair. It can overlap the pair.
- The list of the copies stands between the panel and the pair. The three fit side by side on a screen at least 1600 wide. On a narrower screen, the pair covers a part of the list.
- A pair can take the window of a card that is not pinned. In the same way, a card can take the window of a pair. The window then takes its new width.
- A window that the player has moved keeps its place when its width changes. If it would leave the screen, it moves to stay whole inside it. If it would cover the panel, it goes where a new window would open.
- On another screen, a pinned pair takes the width of a pair there.

<a id="list-of-the-copies"></a>**The list of the copies.** A row of the search can stand for several copies. A click on this row, or Enter on it, opens the list of these copies in a window of its own. It also opens the card of the first copy.

```mermaid
flowchart TB
    Row["Click on a row with several copies"] --> Open{"Is the list open?"}
    Open -->|"no"| Show["Open the list against the panel. The cards in its way go beside it, except those that the player has moved"]
    Open -->|"yes"| Same{"Does it show this row, for the same text?"}
    Same -->|"yes"| Close["Close the list and the cards that are not pinned"]
    Same -->|"no"| Take["Show the copies of this row in the same window"]
    Show --> First["Open the card of the first copy"]
    Take --> First
    First --> Choose["Click on a copy, or the arrows then Enter: its card opens. The list stays open"]
```

- Only one list is open at a time. It does not count in the limit of the cards.
- The card of a copy is a card like the others. It takes the window of the last card that is not pinned. Every other card that is not pinned closes.
- Enter on a row opens the list too. While the list is open, Enter opens the card of the highlighted copy. It never closes the list.
- The panel keeps the keyboard while the list is open. It sends the arrows and Enter to the list.
- The list closes with its close button, with Escape, or with a second click on the row.
- It closes when the player chooses a row with a single copy, or an item without a copy to show. The arrows then go through the rows again.
- It closes when the settings open. The panel would no longer give it the keys.
- It closes when the text of the search or the quick filter changes. Its copies would no longer be those of the row.
- It also closes each time the overlay folds. The folded overlay never shows it.
- The message that closes the cards leaves the list open.
- The list is as wide as a card. Its largest height is 728, the height of a card at its opening. A higher list scrolls.
- The [side of the list](#side-of-the-list) depends on the free columns.
- A new card does not take the column of the list, as long as another column is free. Without a free column, the new card opens near the place of the first card, by steps of 32. It can then cover a part of the list.
- On a small screen, there may be no free column. The list then takes the place of the first card, above the cards. It never covers the panel nor the band.
- With a single column in the whole screen, a new card opened from the list covers almost all of the list. The card of the first copy does so as soon as the list opens. On a screen of 1024 × 800, only 32 pixels of the list stay in view, out of a width of 304. The card also covers 16 pixels of the panel. The player can move this card.
- This happens only on a screen less than 1280 wide. On a wider screen, the panel can [make room](#side-of-the-list) for the list and the card.
- When the setting moves the panel to another place of the top edge, the list goes beside the panel again. The cards follow the rules of [the opening of the list](#side-of-the-list).
- An open panel stays on its screen. The list therefore never changes screen.

<a id="side-of-the-list"></a>**Side of the list and of its card.** The list stands against the panel. The card stands on the other side of the list. On a screen at least 1280 wide, the two are on the same side of the panel. Only a card that the player has pinned or moved can prevent it. The panel moves when neither side has room for both.

```mermaid
flowchart TB
    Opens["The list opens"] --> Right{"Are two columns free at the right of the panel?"}
    Right -->|"yes"| AtRight["Panel, list, card, from left to right"]
    Right -->|"no"| Left{"Are two columns free at the left of the panel?"}
    Left -->|"yes"| AtLeft["Card, list, panel, from left to right"]
    Left -->|"no"| Shift{"Would two columns be free on one side, with the panel moved?"}
    Shift -->|"no"| Nearest["The panel stays at its place. The list takes the free column nearest to it, at the right if both sides are as near. The card takes the next free place"]
    Shift -->|"yes"| Way{"Which way is the shorter one for the panel?"}
    Way -->|"to the left, or both ways have the same length"| MovesLeft["The panel goes to the left. Then panel, list, card, from left to right"]
    Way -->|"to the right"| MovesRight["The panel goes to the right. Then card, list, panel, from left to right"]
```

- Here, only a card that the player has moved can take a column. The other cards leave their place to the list.
- On a screen less than 1280 wide, the panel, the list and the card do not fit side by side. The panel stays at its place. The card covers a part of the list.
- The list and the card need two free columns on the same side of the panel. Cards that the player has moved can leave no such pair of columns, even with the panel moved. The panel then stays at its place. The list and the card can stand on both sides of the panel.

**The panel makes room.** An overlay at the centre has one column at each side of the panel, on a screen from 1280 to 1919 wide. A screen of 1920 × 1080 at a Windows scale of 125 % is 1536 wide.

With an overlay at the left or at the right, the list and one card make the panel move only on a screen from 1280 to 1295 wide. The margin of the overlay takes the room that the card needs. On a wider screen, the panel can still move when a card is pinned or moved by the player. For example, two pinned cards stand against the panel of an overlay at the right, on a screen 1920 wide. The panel then goes from 1264 to 1280 to make room for the list and a third card.

The table gives the places without a pinned card and without a card moved by the player.

| Overlay | Width of the screen | Panel without a list | Panel with a list | List | Card |
|---|---|---|---|---|---|
| centre | 1920 | 640 | 640 | 1296 | 1616 |
| centre | 1600 | 480 | 320 | 976 | 1296 |
| centre | 1536 | 448 | 256 | 912 | 1232 |
| centre | 1280 | 320 | 0 | 656 | 976 |
| centre | 1024 | 64 | 64 | 720 | 688, over the list |
| left | 1280 | 16 | 0 | 656 | 976 |
| right | 1920 | 1264 | 1264 | 944 | 624 |
| right | 1280 | 624 | 640 | 320 | 0 |

The figures are the distances from the left side of the screen, in logical pixels.

- The panel moves when the list opens. It moves even without an open card, because the card of the first copy follows.
- A card without a list never moves the panel, unless a [pair](#place-of-a-pair) is open.
- The panel goes the shorter way. It goes no further than needed. It never leaves the screen.
- For an overlay at the centre, both ways have the same length. The panel then goes to the left. It goes to the right when a card that the player has moved takes the room at the right.
- The band and its button stay where they are. On a narrow screen, a part of the panel is then no longer under the band.
- The panel comes back to its place when the list closes, whatever closes it. A [pair](#place-of-a-pair) still open can keep it away from this place. When the overlay folds, the panel comes back once it is hidden.
- At its next opening, the panel takes the place that the setting gives. A pinned [pair](#place-of-a-pair) can keep it away from this place. The overlay does not remember the place that the list needed.
- Windows moves the panel without activating it. The window that has the keyboard keeps it.
- The game can go to another screen, or its window can move. An open panel does not follow it. The rules of [the screen of the overlay](#screen-of-the-overlay) do not change.
- When the setting changes the place of the overlay, the panel goes to its new place. It then makes room again if the list needs it there.

**The panel makes room for a pinned card too.** A pinned card can take a column that the other card needs.

- The panel then goes further away, in the direction opposite to the list. The list, the pinned card and the other card all fit on the side of the list. With an overlay at the centre of a screen 1920 wide, the panel goes from 640 to 320.
- When one side has room for the list and a card, the list opens on this side. The panel only moves away from it.
- This can happen when the list opens, or when a card opens while the list is open. In the second case, the list moves with the panel.
- To make this room, the panel does not go over a pinned card.
- When there is no room for every card, the panel only makes room for the list and one card. The card that is not pinned then takes [the next free place](#several-cards-place).

| Open card | When the list opens | When the list closes and the panel stays open |
|---|---|---|
| not pinned | it goes beside the list | it comes back against the panel, if this place is free |
| pinned, on the place of the list | it goes beside the list, before the cards that are not pinned | it stays where it is |
| pinned, elsewhere | it stays where it is | it stays where it is |
| moved by the player, pinned or not | it stays where it is | it stays where it is |

When the panel makes room for the list, it pushes no card. The cards only move by the table above. The panel can therefore overlap a card that stands on the side where it goes. The panel can also overlap a card when it comes back, if the player has pinned or moved this card in the meantime. The player can move this card.

A change of the setting has [its own rules](#place-on-the-top-edge): the card that is not pinned then follows the panel.

**A moved card.**

- The whole card stays inside its screen.
- It keeps its place until it closes. If the overlay goes to another screen, the card keeps [the same place there](#screen-of-the-overlay). Once the card is closed, the overlay does not remember its place.
- When a growing card would pass the bottom of the screen, it [goes up](#height-of-a-card).
- The card can take the item of another row. It then stays where the player has put it, unless it [becomes a pair](#place-of-a-pair). Neither the opening nor the end of the list moves it.
- When the player grabs a card, it goes above the others. It also goes above the band, until the next opening or fold.

The cards can use the whole screen of the overlay. `tao` does not say which part the taskbar leaves free. The game covers the taskbar.

### Place on the top edge

The setting [`overlayPlace`](../technical/configuration.md#overlayplace) puts the band, its button and the panel at the left, at the centre or at the right of the top edge. The centre is the default. The figures are in logical pixels.

| Place | Band | Panel | First card |
|---|---|---|---|
| `left` | 16 from the left side of the screen | 16 from the left side | 16 to the right of the panel |
| `centre` | in the middle | in the middle, on a screen at least 1280 wide | 16 to the right of the panel |
| `right` | 16 from the right side of the screen | 16 from the right side | 16 to the left of the panel |

- The button is always in the middle of the band. The panel is always right under the band.
- The margin at the side of the screen is 16, like the gap between the panel and the card.
- The place does not change the size of the windows.
- On a narrower screen, the panel can move to leave room for the card. The table [On a small screen](#on-a-small-screen) gives each case.

**The overlay follows the setting.** It reads the place in the answers that also give the [shortcut](#keyboard-and-mouse). A change made in the settings view takes effect at once, without a restart. Any other change of the file takes effect within about 5 s.

**Nothing shows before the first place.** The overlay would otherwise show at the centre, then jump to its place. The rule is the same for the three places.

```mermaid
flowchart TB
    Read["The settings are read"] --> Valid{"Do they hold a valid place?"}
    Valid -->|"no"| Stay["Nothing changes"]
    Valid -->|"yes"| Shown{"Does the band show already?"}
    Shown -->|"no"| First["The band and its button show for the first time, at this place on the screen of the game"]
    Shown -->|"yes"| Same{"Is the overlay already at this place?"}
    Same -->|"yes"| Stay
    Same -->|"no"| Move["Log the place. The band, its button and the panel go there. The list of the copies goes beside the panel again. So does the card that is neither pinned nor moved by the player. A pinned card on the new place of the list goes beside the list, unless the player has moved it. The panel keeps away from a pinned pair"]
```

- An open panel moves too. The player then sees the effect of the setting at once. The panel does not take the keyboard again.
- The card that is not pinned follows the panel, unless the player has moved it. It goes where [a new card](#several-cards-place) would open.
- A card that the player has moved stays where it is, pinned or not.
- Any other pinned card that is one card wide stays where it is too, with one exception. When it stands on the new place of the list, it goes [beside the list](#side-of-the-list).
- The panel can overlap a card that stays where it is. The player can move this card.
- The panel does not go over a pinned [pair](#place-of-a-pair) that is two cards wide. When the pair is on the new place of the panel, the panel stands as near this place as it can. When the panel has no place away from the pair, the pair goes beside the panel.
- The [list of the copies](#list-of-the-copies) moves with the panel.
- The cards opened afterwards follow the rule of a new card (see [One small window per surface](#one-small-window-per-surface)). They take the places around the panel at its new place.
- A card that is not pinned can take a new item. It then goes beside the panel, unless the player has moved it.
- The overlay asks for the settings as soon as it starts. If the backend does not answer, the overlay asks again about every 5 s. Nothing shows in the meantime.
- An answer without a valid place shows nothing either. The overlay waits for the next one. The application always gives a valid place with its settings.
- Without any answer, the overlay stops by the [rule of the lost backend](#when-the-overlay-runs). It has then shown nothing.
- Before the first answer, the overlay has taken no shortcut from Windows. A press of the keys does not reach it. The log says nothing of it.
- One answer gives the shortcut, then the place. The overlay takes them in this order. A press can therefore reach the overlay before the band shows. The overlay ignores this press, and its log says so. There are two cases:
  - the press comes between the shortcut and the place. This lasts an instant;
  - the answer holds a valid shortcut without a valid place.
- The order "open the settings" of the icon can come at any time before the band shows. The overlay ignores it, and its log says so.
- The overlay does not keep these requests for later: its panel would take the keyboard from the game.
- The overlay creates the band visible, at its place. It never hides the band to show it again later: `tao` would activate its window.
- If the band cannot be created, the overlay stops with the [exit code 1](../technical/architecture.md#exit-code-of-a-stop). Its log gives the reason. If the application started the overlay, the log of the application holds a warning too (see [When the overlay runs](#when-the-overlay-runs)).
- The overlay keeps its place when it goes to another screen. The open cards follow it there (see [Screen of the overlay](#screen-of-the-overlay)).

### Screen of the overlay

The overlay goes by itself to the screen of the game. No setting chooses the screen.

```mermaid
flowchart TB
    When["Start of the overlay, first show of the band, or opening of the folded panel"] --> Found{"Does the game have a visible window that is not minimised?"}
    Found -->|"no"| Main["Main screen"]
    Found -->|"yes"| On{"Is a part of this window on a screen?"}
    On -->|"no"| Main
    On -->|"yes"| Largest["Screen that holds the largest part of the window"]
    Main --> Same{"Is the overlay already there?"}
    Largest --> Same
    Same -->|"yes"| Stay["Nothing moves"]
    Same -->|"no"| Move["The band, its button, the panel and the open cards go there"]
```

**When the overlay moves.**

- The overlay moves before the band shows for the first time, and before the panel shows.
- An open panel stays on its screen. The order "open the settings" does not move it either.
- A folded overlay does not follow the game. The band goes to the new screen of the game at the next opening.
- The overlay can start before the window of the game exists. It looks for this window again just before the band shows. If there is still none, the band shows on the main screen. The overlay then goes to the game at the first opening.
- The log gives the screen at the start, then at each change.

**Which window of the game counts.**

- If the game has several windows, the front one counts.
- The overlay looks at all the windows, not only at the one in the foreground. The player can open the panel from a browser, or from the menu of the icon. The game is then not in the foreground. The overlay still finds its screen.

**The band and the panel on the new screen.**

- The rules of the places are the same on every screen. They use the size and the scale of the screen of the overlay.
- The overlay keeps its [place on the top edge](#place-on-the-top-edge).
- The panel keeps the height of its content. If the screen is not high enough, the panel is shorter.

**The cards.**

- Every open card goes to the new screen with the overlay. Only pinned cards are open at this moment. The other cards close when the panel folds.
- A card keeps the same distances from the left side and from the top of the screen, in logical pixels. The rule is the same for a card that the player has moved. There is one exception: a pinned [pair](#place-of-a-pair) that the panel cannot avoid goes beside the panel.
- A card that would leave the new screen moves just enough to be whole inside it. Two cards can then overlap.
- A card takes the width of the cards of the new screen. A pair takes the width of a pair there. The panel then [makes room](#place-of-a-pair) for it. The card and the pair keep the height of their content. If the screen under the band is not high enough, they are [shorter](#height-of-a-card).
- From then on, the card follows the limits of the new screen when it moves and grows.
- A small screen can force a card to move. On the next screen, this card does not go back to its former place.
- The distances start from the corner of the whole screen, like every place of the overlay. The taskbar does not count.

**A screen that changes.**

- A screen whose size or scale changed counts as another screen. At the next opening, the band, its button, the panel and the open cards follow the rules above.
- The player can unplug the screen of the overlay while a card is pinned. At the next opening, the overlay goes to a screen that exists. The card goes with it. Nobody has tried this case. What Windows does with the windows before this opening is an [open point](#open-points).

### Window properties

| Need | `tao` or `wry` | Effect on Windows |
|---|---|---|
| no frame | `with_decorations(false)`, `with_undecorated_shadow(false)` | no title bar, no shadow |
| above the game | `with_always_on_top(true)` | style `WS_EX_TOPMOST` |
| not in the taskbar | `with_skip_taskbar(true)` | the taskbar does not list the window |
| never the keyboard | `with_focusable(false)` | style `WS_EX_NOACTIVATE`. It is not enough: see [The keyboard pitfall](#the-keyboard-pitfall) |
| mouse going through the band | `set_ignore_cursor_events(true)` | styles `WS_EX_TRANSPARENT` and `WS_EX_LAYERED` |
| mouse going through a pinned card, while the overlay is folded | none. `SetWindowLongPtrW` of Win32, in `win32` | the same two styles. The function of `tao` sets them too, but then shows the window again. This activates the window (read in its sources) |
| place on the screen of the game | `with_position`, then `set_outer_position`, in physical pixels of the desktop | the window opens on this screen, then moves without being activated |
| transparent window and page | `with_transparent(true)` on both | the background of the page is fully transparent |
| moved by the player | `set_outer_position`, at each message `moveCard` | the window moves without being activated |
| panel that makes room for the list of the copies or for a pair | `set_outer_position` | the window moves without being activated. Its place above or under the other windows does not change (read in the sources of `tao`) |
| put above the other windows: a card, the band and its button | none. `SetWindowPos` of Win32, in `win32` | the window goes above without being activated |

**The band can go under the game.** The style `WS_EX_TOPMOST` is not enough to keep a window above the game.

- This was seen in the game, by reading the order of the windows. The band and its button still had the style. The window of the game does not have it. The band and its button were under this window. The panel was above it.
- The cause is not known.
- The overlay therefore puts the band, then its button, above the other windows at each opening and at each fold. This does not activate them.
- This was measured on windows never shown: `SetWindowPos` with `HWND_TOP` brings such a window back above the game.
- While the overlay is folded, nothing brings the band back before the next opening.
- The player can move a pinned card over the band. After the next opening or fold, the card is under the band.

`with_position` receives physical pixels. A place in logical pixels can belong to two screens of different scales. `tao` could then choose the wrong one.

`tao` also has `drag_window`. The overlay does not use it. This function hands the move to a loop of Windows. The overlay would then not decide the place. Nobody knows whether this loop activates the window.

The background of a WebView2 page is opaque or fully transparent, with nothing between. The opacity is therefore a matter of CSS. The setting [`overlayOpacity`](../technical/configuration.md#overlayopacity) gives its value, from 10 to 100 %. Each surface of the page draws itself at the chosen opacity. While the player moves the slider, the process gives the value to the other pages with the [order `opacity`](../technical/architecture.md#order-of-the-opacity).

### Keyboard and mouse

| Situation | Behaviour | Means |
|---|---|---|
| before the overlay has read its place | nothing shows. The overlay has no shortcut yet | see [Place on the top edge](#place-on-the-top-edge) |
| band folded | visible, never takes the keyboard. A click on its button opens the panel | three measures: see [The keyboard pitfall](#the-keyboard-pitfall) |
| opening | the shortcut, or a click on the button of the band. The search field receives the keys | the panel is shown, then it takes the keyboard without any simulated key |
| opening refused by Windows | the panel is shown without the keyboard | the log records the refusal. The overlay simulates no key |
| choosing a result | the arrows and Enter choose a result. Its card opens. With several copies, the [list of its copies](#list-of-the-copies) opens too | the page of the panel |
| folding | Escape, the shortcut, the arrow of the band or a [return to the game](#automatic-folding). When the list of the copies is open, Escape closes the list first. The shortcut, the arrow and the return to the game fold at once, and the list closes too. An Escape held down acts once. The cards that are not pinned close at the fold | the panel is hidden. Windows gives the keyboard to another window. In the test, it was the game |
| pinned card | it stays on the screen. While the overlay is folded, it receives neither the mouse nor the keyboard. The clicks on it go to the game | see [The keyboard and the cards](#the-keyboard-and-the-cards) |
| goals | they stay on the screen, and the mouse goes through them | window that ignores the mouse |
| shortcut already taken by another program | the log records the refusal. The overlay keeps its former shortcut. If Windows has granted none since the start of the overlay, it goes on without a shortcut. The page can show the refusal | `register` of `global-hotkey` answers the error `AlreadyRegistered` |

The panel opens on its last view. This view is the search or the settings.

**The shortcut follows the setting [`overlayShortcut`](../technical/configuration.md#overlayshortcut).** Its default is Ctrl + Space. Once Windows has granted the shortcut to the overlay, no other program receives it.

1. The overlay reads the setting in the answers of `GET /api/settings`. It already sends this request to know [whether the backend answers](#when-the-overlay-runs).
2. The overlay sends the first request at its start, then one about every 5 s. It sends one more as soon as the settings view has saved a change. This change therefore takes effect at once.
3. The overlay takes the new shortcut first. It then gives the former one back.
4. When Windows refuses the new shortcut, the overlay keeps the former one, if it has one. It tries again at each reading of the settings. While the same refusal goes on, the log records it once.
5. The overlay tells the page which shortcut works and which one was refused. It does so each time one of the two changes. The page can also ask for them. The [order of the shortcut](../technical/architecture.md#order-of-the-shortcut) gives the exact form.

An answer without a valid shortcut changes nothing.

```mermaid
flowchart TB
    Read["The settings are read"] --> Same{"Is it the shortcut that already works?"}
    Same -->|"yes"| Forget["Forget the last refusal, if there is one"]
    Same -->|"no"| Take{"Does Windows give the new shortcut?"}
    Take -->|"yes"| Back["Give the former one back. Log the new one"]
    Take -->|"no"| Keep["Keep the former one, if there is one"]
    Keep --> Known{"Is this refusal already known?"}
    Known -->|"no"| Log["Log the refusal"]
    Known -->|"yes"| Wait["Wait for the next reading"]
    Forget --> Tell["Tell the page, if something changed"]
    Back --> Tell
    Log --> Tell
    Tell --> Wait
```

The overlay never gives the keyboard to the window of the game. In the test, hiding the panel was enough while the panel had the keyboard.

```mermaid
sequenceDiagram
    actor Player
    participant Win as Windows
    participant Shell as d2r-overlay.exe
    participant Page as Panel page
    participant Api as Backend
    participant Game
    Note over Game: the game has the keyboard
    Player->>Win: presses the shortcut
    Win->>Shell: global shortcut
    Shell->>Win: show the panel and ask for the foreground
    alt Windows accepts
        Win-->>Game: loses the keyboard
    else Windows refuses
        Shell->>Shell: log the refusal, simulate no key
        Note over Game: keeps the keyboard, the panel is shown
    end
    Player->>Page: types a search
    Page->>Api: GET /api/items
    Api-->>Page: results
    alt Escape
        Player->>Page: presses Escape
        Page->>Shell: message "escape"
        Note over Shell: an open list of the copies closes instead
    else the arrow of the band
        Player->>Shell: clicks the button of the band
    else the shortcut
        Player->>Win: presses it again
        Win->>Shell: global shortcut
    else a click in the game
        Player->>Game: clicks
        Game-->>Win: takes the foreground
        Shell->>Win: which window is in the foreground?
        Win-->>Shell: the window of the game, twice in a row
    end
    Shell->>Win: hide the panel
    Win-->>Game: gets the keyboard back, or keeps it
    Note over Game: no click needed
```

### The keyboard and the cards

A pinned card stays above the game. It must never take the keyboard from the game.

| Measure | When | Effect |
|---|---|---|
| `with_focusable(false)` on the window | always | the style `WS_EX_NOACTIVATE` |
| the answer `MA_NOACTIVATE` to the message `WM_MOUSEACTIVATE` | always. A card is not shown if Windows refuses this measure | a click does not activate the window |
| `with_focused(false)` on the page | always | the page does not take the keyboard at its creation |
| `EnableWindow(false)` on the window that holds the page | while the overlay is folded | the page receives neither the mouse nor the keyboard |
| the styles `WS_EX_TRANSPARENT` and `WS_EX_LAYERED` on the window | while the overlay is folded | the mouse goes through the card, to the game |

- The band has the same measures. Its measures for the mouse never stop (see [The keyboard pitfall](#the-keyboard-pitfall)).
- The list of the copies has the same measures as a card. It closes at the fold. The last two measures therefore never apply to it.
- A card has no text field, because the field would receive no key.
- Only pinned cards stay while the overlay is folded. The mouse goes through all of them. A card cannot be pinned while the overlay is folded.
- While the overlay is folded, a pinned card can therefore not be moved, unpinned nor closed. The player opens the overlay first. The page of the card then works again at once.
- While the panel is open, a card can still get the foreground. This happens if its page takes it. The overlay then puts the panel in the foreground before it closes this card or hides the panel. It does the same for the list of the copies. Hiding the panel then gives the keyboard back to the game. Without this step, a pinned card would keep the keyboard.
- When Windows refuses this step, the log records it.
- A pinned card can close just after a fold. The overlay then leaves the hidden panel alone.

These measures work in the game (see [Test of the overlay in the game](#test-of-the-overlay-in-the-game)). With a card open, the keys still go to the search. With a pinned card and the overlay folded, the clicks go through the card and the game keeps the keyboard.

### Automatic folding

The open panel takes the clicks meant for the game under it. The character of the player then does not move. The panel therefore folds by itself when the player goes back to the game. It folds as with the shortcut. The list of the copies and the cards that are not pinned close too.

While the panel is open, the overlay asks Windows every 100 ms which window is in the foreground. It folds the panel when two looks in a row find the game. A click in the game therefore folds the panel after 100 to 200 ms.

```mermaid
flowchart TB
    Look["Every 100 ms while the panel is open: which window is in the foreground?"] --> Which{"Whose window is it?"}
    Which -->|"the overlay"| Ours["The overlay has the foreground. The count goes back to zero"]
    Which -->|"none"| Nothing["This look does not count"]
    Which -->|"another application"| Reset["The count goes back to zero"]
    Which -->|"the game"| Had{"Has the overlay had the foreground since the opening?"}
    Had -->|"no"| Nothing
    Had -->|"yes"| Count{"Is it the second look at the game in a row?"}
    Count -->|"no"| One["Count one look"]
    Count -->|"yes"| Fold["Fold the panel"]
```

| Window in the foreground | What happens |
|---|---|
| the panel, a card, the band or the button of the band | the panel stays open |
| the game, at one look only | the panel stays open. The loss may last an instant |
| the game, at two looks in a row | the panel folds |
| another application, such as a browser | the panel stays open. The count of the looks at the game goes back to zero |
| none | this look does not count. Windows gives this answer while the foreground changes |
| never the overlay since the opening of the panel | the panel stays open. The player folds it |

- Only the game folds the panel. Alt + Tab to the game folds it too.
- The player can go to a browser, then to the game. The panel folds once the game is in front.
- The overlay looks for the process of a window. The process tells whether the window is one of the game. This takes about 10 ms.
- The overlay keeps the answer for one window only, the last one that it asked about. A question about another window replaces this answer. For the first window, the overlay must then look for the process again.
- The overlay keeps the answer even when one of its own windows comes to the front. It forgets the answer at the next opening of the panel.
- The last case of the table has two causes. Windows has not given the foreground to the panel yet, or has refused it.
- At each opening, the overlay forgets what it saw before. The order "open the settings" of the icon counts as an opening.
- A folded overlay does not look at the foreground.
- The overlay cannot use the message `Focused` of `tao` for this. `tao` sends `Focused(false)` at the opening of the panel, when its page takes the keyboard (seen with the prototype). It sends nothing when the panel then loses the foreground (read in the sources).

**Rules for the tests.** A test checks each of these rules:

| Rule | Why |
|---|---|
| no window of the overlay takes the keyboard without a gesture of the player | [The keyboard pitfall](#the-keyboard-pitfall) |
| the overlay never simulates a key press | [A key sent by the window library](#a-key-sent-by-the-window-library) |

### Freshness of the data

1. While the game runs, the backend checks the saves every few seconds. It reads those that changed ([`EF-SCAN-05`](../functional/functional-specification.md#ef-scan-05)). The setting [`liveScanSeconds`](../technical/configuration.md#livescanseconds) gives the interval.
2. The page reads `GET /api/status` every few seconds.
3. When the field `revision` changes, the page reads again what it shows.
4. The field `scannedAt` gives the line "Saves read at 21:14".

The game writes its saves only from time to time. The overlay shows the last save, not the present instant. The alert for a new find comes after a save of the game, not when the item is picked up.

### Settings and files

| Data | Where |
|---|---|
| opacity, start with the game | the keys [`overlayOpacity`](../technical/configuration.md#overlayopacity) and [`overlayStartWithGame`](../technical/configuration.md#overlaystartwithgame) of `settings.json` |
| number of open cards | the key [`maxFloatingCards`](../technical/configuration.md#maxfloatingcards), shared with the application |
| shortcut | the key [`overlayShortcut`](../technical/configuration.md#overlayshortcut) of `settings.json` |
| place | the key [`overlayPlace`](../technical/configuration.md#overlayplace) of `settings.json` |
| alert | new keys of `settings.json` |
| place of a moved card, pin of a card | the memory of the overlay, until the card closes |
| recent searches | the local storage of the page |
| goals | one file per game mode in the data folder, like the move buffer |
| session: runs, state at its start | the memory of the backend. How long it lasts is an [open point](#open-points) |
| files of WebView2 | the folder `webview2` of the data folder |
| log of the overlay | `logs/d2r-overlay.log` of the data folder |
| lock of the running overlay | `d2r-overlay.lock` of the data folder |

The setup does not set the keys of the overlay. Its list `IsSetupKey` therefore does not change.

The player edits these settings in a view of the overlay.

There is no setting for the screen. The overlay goes by itself to the [screen of the game](#screen-of-the-overlay).

| Settings | Task |
|---|---|
| opacity, start with the game | TASK-179 |
| place, shortcut | TASK-180 |

**The folder of WebView2.** WebView2 keeps a cache and the local storage of the pages in a folder.

- By default, it creates this folder beside the executable (documented, and seen with the prototype).
- It cannot write in `Program Files`. It then does not start (documented).
- The overlay gives the folder `webview2` of the data folder with `WebContext::new` of `wry`.
- The [export of the data](../technical/storage.md#export-of-the-data) leaves this folder out. The export only takes the files it knows.
- The setup does not copy it when the user moves the data ([`RG-INS-02`](../functional/functional-specification.md#rg-ins-02)). WebView2 creates it again. The local storage of the pages is then lost.

### Security of the page

The page comes from the backend only.

| Setting of `wry` | Value | Effect |
|---|---|---|
| `with_devtools` | `false` | no developer tools in the delivered version |
| `with_default_context_menus` | `false` | no menu on a right click |
| `with_browser_accelerator_keys` | `false` | no browser shortcut, such as F5 or Ctrl + P |
| `with_hotkeys_zoom` | `false` | no zoom by the keyboard |
| `with_navigation_handler` | a function | refuses every address other than the backend, and logs the refusal |
| `with_new_window_req_handler` | a function | refuses every new window, and logs the refusal |
| `with_ipc_handler` | a function | accepts a closed list of messages, each one checked. A refusal is logged |

The log names the scheme and the host of a refused address. It never writes the credentials, the path nor the query of this address.

The backend sends no security header with its pages, such as `Content-Security-Policy`. This is true of the whole application, not only of the overlay.

### Tests and coverage

The tests follow the pattern of the notification-area icon. The logic is pure. The windows are behind a trait.

The rule of 100 % holds for everything that decides. Only the direct calls to the windows, to the shortcut and to the foreground stay out of the coverage and of the mutations. The [coverage ledger](../development/testing.md#the-ledgers) lists the four files that hold these calls. It gives a reason for each file.

| Part | Test |
|---|---|
| logic: folded, open, cards, places, messages | pure functions, without a window |
| properties of each window and of its page (`look.rs`) | the tests compare them before any window is created |
| creation of the windows, their order, opening, card, end (`session.rs`) | behind the trait `System`, with a fake written by hand |
| calls to `tao`, `wry`, `global-hotkey` and Win32 (`native.rs`, `desktop.rs`, `main.rs` and `take_foreground` of `win32.rs`) | no automatic test covers them. This code decides nothing |
| shortcut of the settings (`shortcut.rs`, `settings_answer.rs`) | every key and every set of modifiers that the setting accepts. A fake system gives or refuses the shortcuts. No test takes a real one |
| loss of the backend, reading of the settings, limit of the cards (`backend.rs`) | a fake backend on a free port, which answers, answers too late or closes the connection |
| orders of the icon (`channel.rs`, and `overlay_link.rs` of `d2r-server`) | real named pipes, named after a temporary folder |
| start, stop and end of the overlay (`overlay_control.rs` and `game_follower.rs` of `d2r-server`) | the program is behind the trait `OverlayProgram`, with a fake written by hand. The real start is tried with programs of Windows. No test starts `d2r-overlay.exe` |
| clicks through a pinned card (`overlay.rs`, `session.rs`, `win32.rs`) | the fake system gives the gestures. The styles are checked on a hidden window. No real click was tried |
| real windows | one integration test, `native_windows.rs`, alone in its process |
| automatic folding (`overlay.rs`, `session.rs`) | the fake system gives the time and the window in the foreground. No real click was tried |
| window and screen of the game (`game_window.rs`) | fake windows and fake screens. The real questions to Windows are tested on the desktop, on a hidden window and on the process of the test. No real game nor second screen was tried |
| opening of the panel, shortcut | no automatic test. It would take the keyboard of the user. They are tried by hand |
| no simulated key, `unsafe` code in one module | a test reads the sources (`sources.rs`) |
| front end | Vitest, with the fake bridge |

The windows of the test `native_windows.rs` stay hidden. This test starts WebView2 on the desktop of the user. It is therefore ignored by default.

The presence of WebView2 on the machine of the CI is not verified.

### Installer

The setup installs the overlay. The details are in [windows-installer.md](../installation/windows-installer.md#webview2).

| Point | State |
|---|---|
| program | `d2r-overlay.exe` is installed beside the application |
| running overlay | the setup and the uninstaller stop it before they touch its files |
| licence notice | `cargo about` covers the crates of the overlay. All their licences were already allowed |
| WebView2 | the setup looks for it and offers to install it |
| tests | by hand, with the [manual test of the installer](../procedures/installer-manual-test.md#part-7-overlay-and-webview2) |

| WebView2 | What is known |
|---|---|
| Windows 11 | it comes with the system (documented) |
| Windows 10 | its presence is not confirmed |
| finding it from the setup | the setup reads the value `pv` of the registry. It gives the version (documented) |
| finding it from the overlay | `webview_version` of `wry` answers the version, or an error |
| when it is missing | the setup offers to install it. It then downloads and runs the small installer of Microsoft, about 2 MB |
| updates | Windows updates the engine by itself. A newer engine may change a behaviour |

The value `pv` may be absent although WebView2 is there. The setup then offers to install it for nothing.

The application works without the overlay when WebView2 is absent.

## What was measured and tested

### Conditions

| Condition | Value |
|---|---|
| Date | 2026-12-23 |
| System | Windows 11, 10.0.26300 |
| WebView2 | 159.0.4402.78. Its files take 852 MB per version, managed by Windows |
| Number of measurements | one per case |

### Test in the game

The user tried the prototype above Diablo II: Resurrected for 10 minutes, in borderless full screen.

| Question | Result | Proof |
|---|---|---|
| Are the band and the pinned card visible above the game? | yes, and the game shows through them | tested in game |
| Does the shortcut open and close the panel? | yes, 38 times | log of the prototype |
| Does the panel take the keyboard, then release it? | yes | log of the prototype |
| Does the band stay without the keyboard? | no: it took the keyboard at three moments | log of the prototype |
| Do the keys go back to the game without a click? | yes, at once | tested in game |
| Does a click through the pinned card reach the game? | yes | tested in game |
| Does the frame rate hold? | it looks stable | tested in game, judged by eye |

| Display mode of the game | Result |
|---|---|
| borderless full screen | the answers above |
| windowed | the user says it works, without detail |
| full screen | the user says it works, without detail |

**Limits of this test:**

- the pages were nearly empty, without the textures of the application;
- no counter measured the frame rate;
- no answer covers a click on the band. The log suggests that some clicks took place;
- nobody checked whether the band covers the life bar of an enemy.

### Test of the overlay in the game

The user tried `d2r-overlay.exe` above the game, on a screen of 3840 × 2160, with a copy of the saves.

| What was tried | Result |
|---|---|
| a click in the game while the panel is open | the panel folds. The character answers the keyboard at once |
| Escape and the shortcut | they fold the panel. The game gets the keyboard back |
| a key typed with a card open | it goes to the search |
| a pinned card with the overlay folded | the card stays. The clicks go through it. The game keeps the keyboard |
| a pair | it opens beside the panel, whole, with its lines aligned. It moves, is pinned and closes as one card |
| the move of a pair | it follows the mouse well |
| several cards | they open together |
| the texts above a bright scene | they read well |
| the place, the opacity and the shortcut in the settings | they change |
| the command `/quit`, then a start from the menu of the icon | the overlay stops, then starts again |
| the end of the game | the overlay stops by itself |

**Limits of this test:**

- the results were judged by eye, without any measurement;
- the opacity then reached the other cards late, and a high card scrolled. The order `opacity` and [the height of a card](#the-height-of-a-card) come from these two remarks. Nobody has tried them in the game yet.

### Memory

WebView2 starts its own processes: a browser, a graphics process, helpers, and one page process per window. The windows of the overlay share all of them except the page process.

**Prototype.** Its pages are nearly empty. The memory was read 6 seconds after the start.

| Windows | Private memory |
|---|---|
| a band and a panel | 213 MB. The working set, shared memory included, is 370 MB |
| the same and three cards | 267 MB, so 18 MB per card |

**Lab program.** It opens one window of 640 × 540. The "application page" is the current front end, served by a test backend on a copy of the reference saves. The argument `--in-process-gpu` moves the graphics work into the browser process.

| Case | Private memory | Graphics process | Page process |
|---|---|---|---|
| empty page | 188 to 192 MB | 114 to 118 MB | 18 MB |
| application page | 277 MB | 178 MB | 41 MB |
| application page, not transparent | 283 MB | 182 MB | 43 MB |
| application page, another launch | 365 MB | 251 MB | 56 MB |
| application page, with `--disable-gpu` | 117 MB | 14 MB | 44 MB |
| application page, with `--in-process-gpu` | 241 MB | none. The browser process takes 174 MB | 41 MB |
| application page, window hidden for 11 s | 367 MB | 249 MB | 56 MB |

What these figures say:

- About two thirds of the memory go to the graphics process.
- The same page took 277 MB, then 365 MB. One measurement is not enough to give a figure.
- Transparency adds no visible cost.
- `--disable-gpu` divides the memory of this page by two or three. This argument of the browser engine moves the drawing to the processor. In the game, the gain is much smaller (see below).
- A hidden window gives nothing back by itself.
- At rest, the application page used 110 ms of processor in 6 s. That is about 2 % of one core.

**Overlay in the game.** The user ran the overlay above the game, with its real pages. The first case is the normal mode. The second case is the mode with `--disable-gpu`. One more page was open in the second case.

| Case | Private memory | Graphics process | Working set |
|---|---|---|---|
| normal mode | 225 MB | 112 MB | 430 MB |
| with `--disable-gpu` | 196 MB | 15 MB | 561 MB |

- The graphics process nearly disappears.
- The pages become heavier. The gain is small.
- The working set grows.
- The user saw no difference in the transparency nor in the smoothness.

**Decision:** the overlay keeps the normal mode. No setting changes it.

### Start-up

| Step | Time |
|---|---|
| window created | 0.04 to 0.15 s after the start of the process |
| WebView2 ready | 0.32 to 0.66 s more |
| application page loaded | about 0.13 s more |
| **total** | **0.5 to 1 s** |

### Height of the cards

Edge drew one card for each of 232 rows of search results. It ran without a window. The rows come from answers of `/items`. The golden files (`backend/testdata/golden/`) hold these answers. They are the reference answers of the API. A small server gave these answers in place of the backend.

| Result | Value |
|---|---|
| cards higher than 728 | 5 of 232 |
| highest card | 929, the runeword Ice with two copies |

The heights are in logical pixels. They were measured before the card had its two buttons. The buttons add 46 to each card. The highest card therefore needs about 975. This is deduced: nobody has measured the cards again.

728 is only the height of a card at its opening. The card then takes [the height of its content](#height-of-a-card). The highest card shows whole on a screen 1080 high. On a screen of 1920 × 1080 at a Windows scale of 125 %, the room under the band is 838. The highest card is cut there.

### Ways to lower the memory

| Way | What it does | State |
|---|---|---|
| `--disable-gpu` | removes most of the graphics process | not kept. In the game, it takes 29 MB off the private memory and adds 131 MB to the working set (see [Memory](#memory)) |
| low memory level, `set_memory_usage_level` of `wry` | asks WebView2 to give memory back. The page goes on | documented as a best effort, not measured |
| suspending the hidden page | the page stops | not measured. `wry` does not offer it on Windows, see below |
| destroying the panel at each fold | gives back the page process | not measured. A reopening of about 0.5 s is expected |
| a light page | fewer textures in the band and in the pinned cards | to design |
| fewer windows | 18 MB less per empty page, 41 to 56 MB less per application page | deduced from the page processes |

Microsoft asks to choose between the low level and the suspension, without mixing them.

**Suspension.** WebView2 has a function for it, `TrySuspendAsync`. The setting `with_background_throttling` of `wry` looks like it. Its documentation says "Unsupported" for Windows. The function `TrySuspend` of the crate `webview2-com-sys` is `unsafe`. Calling it needs `unsafe` code, or a crate that wraps the call.

**Arguments of the engine.** `with_additional_browser_args` of `wry` passes `--disable-gpu`. It has two traps:

- it replaces the default arguments of `wry`. The overlay has to pass them again;
- two pages with different arguments need two different WebView2 folders.

### The keyboard pitfall

The windows of the lab program took the keyboard of the user. The cause is in `wry`.

1. The attribute `focused` of a page is true by default.
2. At its creation, the page then takes the keyboard.
3. `with_focused(false)` on the window alone does not prevent it.

The remedy has two parts:

- `with_focused(false)` on the page too, not only on the window;
- a non-focusable window for every surface that the player does not type in.

**The band took the keyboard in the game.** The window of the band was non-focusable, and `with_focused(false)` was set on its page. The log of the prototype still showed three moments when the band had the keyboard.

- The cause is a click on the band while the panel is in front. Both windows belong to one process. The style `WS_EX_NOACTIVATE` is then not enough.
- Three measures together prevent it (measured with the prototype, and tested in game):

  | Measure | Effect |
  |---|---|
  | `with_focusable(false)` on the window | the style `WS_EX_NOACTIVATE` |
  | `EnableWindow(false)` on the window that holds the page | the page receives neither the mouse nor the keyboard any more |
  | the answer `MA_NOACTIVATE` to the message `WM_MOUSEACTIVATE` | Windows does not activate the window that receives the click |

- The page of the band no longer sees the mouse. The window therefore reads the click, instead of the page.
- In `d2r-overlay`, the mouse goes through the whole band. A second window receives the clicks on the arrow. This window is transparent and has no page. It takes the first and the third measure.
- In the test in game, the panel opened 20 times and folded 20 times. The band never took the keyboard.
- In this test, the band was a single window, which received the clicks. The separate button of `d2r-overlay` was tried in the game later. A click on it works.

**The open panel sometimes loses the keyboard, then takes it again.** The cause is not known. The [automatic folding](#automatic-folding) therefore waits for two looks in a row.

### A key sent by the window library

`set_focus` of `tao` works in three steps (read in the sources):

1. It asks Windows which window is in the foreground. It only checks whether that window is its own.
2. It asks Windows to put its window in the foreground.
3. When Windows refuses, it simulates a press of the left Alt key, then asks again.

The prototype calls `set_focus` when the panel opens. After a refusal, the game could receive an Alt key that the player did not press. In the game, Alt shows the items on the ground. Nobody saw it happen, and nobody looked for it.

| Step of `set_focus` | For the overlay |
|---|---|
| the question about the foreground window | accepted: see [Questions to Windows](#questions-to-windows) |
| the simulated Alt key | forbidden |

The overlay therefore never calls `set_focus` of `tao`. It opens the panel in three steps:

1. `set_visible(true)` of `tao` shows the panel.
2. `SetForegroundWindow` asks Windows for the foreground. The module `win32` of the overlay makes this call.
3. `focus` of `wry` gives the keyboard to the page. It sends no key.

| Case | Answer of Windows | Proof |
|---|---|---|
| after the shortcut or a click | the panel gets the keyboard, 20 times out of 20 | tested in game, with the prototype |
| without a gesture of the player | refused. The keys stay in the game | measured, with a window in place of the game |

When Windows refuses, the panel is shown without the keyboard. The log records the refusal.

A test checks that no source of the overlay calls `set_focus` or a function that sends keys.

`tao` can send the message `Focused(false)` for the panel. This message does not mean that the panel lost the keyboard. The page of the panel took it. No rule relies on this message.

### What remains to measure

| Measurement | Question | Task |
|---|---|---|
| low memory level on a hidden window | how much memory comes back? | TASK-177 |
| suspended page | the same, and how long the page takes to wake up. A way to suspend it is needed first | TASK-177 |
| panel destroyed, then created again | how much memory comes back, and how long does the reopening take? | TASK-177 |
| `BroadcastChannel` and local storage between two windows | do the windows share a state without the process? | TASK-177 |
| the keyboard lost by the open panel | what causes it? | TASK-177 |
| the rest of the band in game | does the cursor of the game stay over it? | no task yet |
| opening of a card in game | how long does the card take to show? | no task yet |
| memory of ten cards | the real cost with the real pages | TASK-186 |
| life bar of an enemy | does the band cover the bar? | no task yet |
| start-up with the real pages, and memory over a long game | the real cost | TASK-186 |
| frame rate with a counter | the real cost for the game | TASK-186 |

The opening of a card was tried in the game. It works.

The study found no reliable source on the frame rate cost of a WebView2 window above a game.

## The 23 states of the mockup

The column "Exists" was checked in this repository. A requirement is linked when it describes the part.

### Search states

| State | Exists | Missing |
|---|---|---|
| `rest` | the time of the last scan, the move buffer (`/buffer`) | the window |
| `search` | the search `/items` ([`EF-RECH-02`](../functional/functional-specification.md#ef-rech-02)), the search in the panel ([`EF-OVL-03`](../functional/functional-specification.md#ef-ovl-03)), the recent searches ([`EF-OVL-06`](../functional/functional-specification.md#ef-ovl-06)) | the number of items found beside each recent search |
| `card` | the search, the item card, the list of the copies, the card of the overlay with its buffer button and its favourite button ([`EF-OVL-04`](../functional/functional-specification.md#ef-ovl-04)). The application also shows the lines that differ between copies | the lines that differ, in the card of the overlay, two chosen values shown for each copy |
| `commands` | the list of the 18 commands ([`EF-OVL-07`](../functional/functional-specification.md#ef-ovl-07)). Ten work: `/fold`, `/backup`, `/room`, `/spare`, `/scan`, `/settings`, `/close`, `/quit`, `/buffer` and `/fav` | the 8 other commands. The list shows them greyed, with "soon" |
| `settings` | the opacity, the place, the shortcut and the start with the game, in the settings view of the overlay ([`EF-OVL-01`](../functional/functional-specification.md#ef-ovl-01)) | the other settings of the mockup |

The front end reads the commands. Each command works once the view or the function it needs exists. Until then, the list shows it greyed. The available commands come first, `/fold` before `/backup`. So "/" then Enter never starts a backup. To run `/quit`, the user types it in full or chooses its row. The start of its name, such as "/q", is not enough. Enter then does nothing.

| Command | What it does | What it needs |
|---|---|---|
| `/run` | counts one more run | the counter of runs, which is missing |
| `/backup` | backs up the saves now | nothing: it works |
| `/room 2x3` | finds a mule with room for this size | nothing: it works |
| `/spare` | lists the spare copies | nothing: it works |
| `/cube` | lists the runes to upgrade | the list of the possible upgrades, which is missing |
| `/goals` | opens the goals | the goals, which are missing |
| `/char` | opens the character | the view of the character |
| `/fold` | folds the overlay | nothing: it works |
| `/scan` | reads the saves again now | nothing: it works |
| `/settings` | opens the settings of the overlay | nothing: it works |
| `/close` | closes every card that is not pinned | nothing: it works |
| `/quit` | stops the overlay | nothing: it works |
| `/buffer` | lists the items put in the buffer | nothing: it works |
| `/fav` | opens the favourite lists | nothing: it works |
| `/rw` | lists the runewords that can be made with the runes in stock | the [runewords that can be made](#runewords-that-can-be-made), a rule to build |
| `/grail` | shows what the Collection still misses | the view of the Collection. The backend gives each entry, found or not |
| `/sets` | shows the owned and the missing pieces of a set | the view of a set. The route `/set` exists |
| `/last` | shows the last finds seen by the scans | the view of the last finds |

### States that judge a find

| State | Exists | Missing |
|---|---|---|
| `missing` | the collection gives each entry, found or not, with its copies ([`EF-COL-06`](../functional/functional-specification.md#ef-col-06)) | nothing: the search answers with the number of copies and the state of the Collection ([`EF-OVL-08`](../functional/functional-specification.md#ef-ovl-08)) |
| `reference` | the name, the base and the required level of each unique and set item. The route `/reference` describes the item from the game tables alone, with the ranges of its values. The search opens the card of an item without a copy to show ([`EF-OVL-04`](../functional/functional-specification.md#ef-ovl-04)) | the button "Set as a goal" |
| `rolls` | the rolls of a unique, of a set item or of a runeword, each one placed in its range, in the tab "Rolls" of the card ([`EF-OVL-04`](../functional/functional-specification.md#ef-ovl-04)) and on the item card of the application ([`EF-OBJ-07`](../functional/functional-specification.md#ef-obj-07)) | nothing. There is no score of the item |
| `tryon` | the statistics with and without items, the requirements of an item ([`EF-OBJ-05`](../functional/functional-specification.md#ef-obj-05)) and whether its wearer meets them ([`RG-OBJ-05`](../functional/functional-specification.md#rg-obj-05)) | computing the statistics again with one item in place of another |
| `set` | the pieces of a set, their holders and their places (`SetInfo` of `/set`, [`EF-OBJ-02`](../functional/functional-specification.md#ef-obj-02)) | nothing: the tab "Set" of the card shows them ([`EF-OVL-04`](../functional/functional-specification.md#ef-ovl-04)) |

### States that craft and tidy

| State | Exists | Missing |
|---|---|---|
| `runes` | the runes of a shared stash, the runes of each runeword | the runes counted over every owner, the runewords that can be made, those one rune short |
| `cube` | the number of runes each upgrade takes, used by the collection ([`EF-COL-09`](../functional/functional-specification.md#ef-col-09)) | the gem of each recipe, the gems in stock, the list of the possible upgrades |
| `room` | the seven sizes, the mules sorted by room, the number of items that still fit ([`EF-MULE-04`](../functional/functional-specification.md#ef-mule-04)), the free spots in green ([`EF-MULE-03`](../functional/functional-specification.md#ef-mule-03)). The tab Mules shows them for every folder ([`EF-OVL-10`](../functional/functional-specification.md#ef-ovl-10)) | nothing. The cells of the small grids are 8 px wide instead of 10, so that three mules show |
| `spare` | the spare copies and the copies better than what is worn ([`RG-OBJ-08`](../functional/functional-specification.md#rg-obj-08)). The route `/spare` gives both lists. The tab Mules shows each list in its own part ([`EF-OVL-11`](../functional/functional-specification.md#ef-ovl-11)). So does the Transfer tab of the application ([`EF-DEP-08`](../functional/functional-specification.md#ef-dep-08)) | nothing. The values that differ show in place of the score of the mockup |
| `buffer` | everything. The buffer works while the game runs ([`RG-DEP-10`](../functional/functional-specification.md#rg-dep-10)). The view Lists shows it ([`EF-OVL-09`](../functional/functional-specification.md#ef-ovl-09)) | nothing |

### States that follow the progress

| State | Exists | Missing |
|---|---|---|
| `character` | the resistances, the speeds, the magic find, the gold, the quests with a pending reward, the waypoints, the experience of the level and of the next one (`CharacterDetail`) | the speed breakpoints, the display |
| `collection` | the progress, the last finds, the missing entries | the display |
| `goals` | nothing | the storage and the computing of the goals: a runeword, a set, a level |
| `session` | a backup now, the last backup | the [counter of runs](#runs-of-a-session), the gains, the new items of the saves |
| `favourites` | the favourite lists, in the view Lists ([`EF-OVL-09`](../functional/functional-specification.md#ef-ovl-09)) | the button that puts a list in the buffer. It stays in the application |

### States seen while fighting

| State | Exists | Missing |
|---|---|---|
| `pinned` | the item card, its window and the button that pins it. The window of a pinned card stays when the overlay is folded. The mouse then goes through it | nothing |
| `hud` | nothing | the window of the goals, and the goals themselves |
| `toast` | each scan records the new finds ([`EF-COL-03`](../functional/functional-specification.md#ef-col-03)) and marks them as new ([`EF-COL-04`](../functional/functional-specification.md#ef-col-04)) | the window, and showing each find once |

## New rules and their sources

These rules serve the overlay and the ordinary application. Each one goes into [business-rules.md](../functional/business-rules.md) with its source. A rule without a source does not enter the application.

| Rule | Possible source | Risk |
|---|---|---|
| ranges of the values | the columns `min1` to `max12` of `uniqueitems.txt`, `min1` to `max9` of `setitems.txt`, `T1Min1` to `T1Max7` of `runes.txt` | low: the code reads the columns of the three tables |
| score of the rolls | the ranges | medium: to define with the user, in Backlog task TASK-200 |
| reference card | the ranges | medium: a second way to describe an item, without a real item |
| try-on | the [statistics of a wearer](../functional/business-rules.md#statistics-of-a-wearer) | high: the whole computing runs again with one item replaced |
| runewords that can be made | the runes and the bases of the saves, compared with the recipes of `runes.txt`: see [Runewords that can be made](#runewords-that-can-be-made) | medium: the code reads the runes of a recipe, not its base types |
| cube upgrades | `cubemain.txt`, the cube recipes of the game, to embed with its licence | low |
| [spare copies](../functional/business-rules.md#spare-copies) | a choice of the application: the rolls of two copies compared one by one, without a score | low: the rule is written |
| speed breakpoints | not in the embedded tables. Tables known to the players, to cite as a source | high: they depend on the class, the shape and the weapon |
| goals | a choice of the application | medium |
| runs of a session | the writes of the saves: see [Runs of a session](#runs-of-a-session) | high: no reliable sign is known |
| gains of a session | the state at its start, compared with the present one | medium |

Three points need care:

- **Speeds and cube.** The mockup wrote these figures from memory. They are not a source.
- **Rune Pul.** The mockup takes 2 Pul for one Um. The [rule of the collection](../functional/business-rules.md#a-rune-made-in-the-horadric-cube-is-not-a-find) takes 3. The table `cubemain.txt` has to settle it.
- **Score.** Some values are not rolls: those changed by a socketed item, by the ethereal state or by the level of the character.

### Runewords that can be made

The rule compares what the saves hold with the recipes of the game.

| What is needed | Where it comes from |
|---|---|
| the runes in stock | the items of the saves, over every owner. A stack of the materials tab counts its quantity |
| the runes of a runeword, in order | the columns `Rune1` to `Rune6` of `runes.txt`. The code reads them |
| the base types it accepts | the columns `itype1` to `itype6` of `runes.txt`. They hold type codes of `itemtypes.txt`, such as `tors` for a body armour. The code does not read them |
| the base types it refuses | the columns `etype1` to `etype3` of `runes.txt`. They are empty in both embedded files |
| the free bases | the items of the saves, with their number of sockets and nothing in them |

The role of the `etype` columns comes from general knowledge of the game files. No embedded row confirms it.

### Runs of a session

A run is one game played by a character. Nothing is read from the game, so the counter can only rely on the writes of the saves.

**The counter to build:**

- each character has its own counter;
- the player can always count by hand, whatever the detection is worth;
- if the detection works, the application proposes a count. The player corrects it with +1 or -1;
- a visit to a mule does not count as a run.

**What TASK-178 found:**

| Fact | Proof |
|---|---|
| no known field of a save says that the player left the game | read in the sources and in the reference saves |
| the reference saves cannot settle the question: each character exists at one moment only | read in the repository |
| the seed of the map is probably not usable offline. The map would stay the same at the same difficulty | general knowledge, not verified |
| the date of the last save probably changes at each write, periodic saves included | general knowledge, not verified |
| the last write can be seen late. The live scan stops with the game | read in the sources |
| two writes between two checks count as one | read in the sources |
| the application writes saves too, for an archive or a restore. These writes must not count | read in the sources |

**What is missing.** A capture during play has to show which files the game writes, and when. No detection rule is chosen before it. The most promising sign is a file written only when the player leaves the game. Nobody knows yet whether one exists.

## Waves

The work is cut into eight waves. Each wave is one Backlog task. The task holds its acceptance criteria.

| Task | Content | Waits for |
|---|---|---|
| TASK-177 | this study and the remaining measurements | |
| TASK-178 | study: can the writes of the saves tell a run? | |
| TASK-179 | wave 1, the overlay in game, item search and item card | TASK-177 |
| TASK-180 | wave 2, card window, search extras, commands, settings and installer | TASK-179 |
| TASK-181 | wave 3, judge a find: already owned, reference card, rolls, try-on, sets | TASK-180 |
| TASK-182 | wave 4, store: free room, buffer, favourites, spare copies | TASK-181 |
| TASK-183 | wave 5, craft: runes, runewords, cube | TASK-180 |
| TASK-184 | wave 6, follow: character, breakpoints, collection, goals, session | TASK-183, TASK-178 |
| TASK-185 | wave 7, while fighting: goals on screen, alert | TASK-184 |
| TASK-186 | wave 8, finish: several screens, measurements, user guide, release | TASK-182, TASK-185 |

```mermaid
flowchart LR
    T177["TASK-177 study"] --> T179["TASK-179 overlay, search and card"]
    T179 --> T180["TASK-180 extras and installer"]
    T180 --> T181["TASK-181 judge a find"]
    T181 --> T182["TASK-182 store"]
    T180 --> T183["TASK-183 craft"]
    T183 --> T184["TASK-184 follow"]
    T178["TASK-178 runs study"] --> T184
    T184 --> T185["TASK-185 while fighting"]
    T182 --> T186["TASK-186 finish"]
    T185 --> T186
```

### The first two waves

| Part | TASK-179 | TASK-180 |
|---|---|---|
| windows | band and panel, at the top centre of the main screen | choice of the place. The overlay goes to the screen of the game by itself |
| folding | by Escape, the shortcut or the arrow. Also by itself, towards any other application | by itself towards the game only |
| shortcut | Ctrl + Space, fixed | choice of the shortcut |
| search | quick filters All, Unique, Set, Runeword, Magic and rare, Bases. Choice of a result with the keyboard | recent searches, list of the commands. Four commands work: `/fold`, `/backup`, `/scan` and `/settings` |
| card | one at a time, with its copies and their owners. It opens and closes | moving, pinning, several cards. The mouse goes through a pinned card while the overlay is folded. Buttons "Put in the buffer" and "Favourite" |
| freshness | time of the last reading, content read again when it changes | |
| menu of the icon | start, stop, settings | |
| start | with the game, according to a setting | |
| settings view | opacity, start with the game | place, shortcut |
| installation | tried from a local build | the setup installs the overlay, and offers to install WebView2 |

### Dependencies between the parts

| Part | Needs |
|---|---|
| reference card | the ranges of the values |
| score of the rolls (Backlog task TASK-200) | the ranges of the values |
| spare copies | the ranges of the values |
| goal on a runeword | the runewords that can be made |
| goals on screen | the goals |
| a command typed after "/" | the view it opens |

The rules of the backend do not need the window. They can be built before it.

### Events to log

| Task | Events |
|---|---|
| TASK-179 | overlay started, stopped, ended by force or crashed. Program of the overlay not installed. Second start refused. Lock that cannot be taken. Backend that no longer answers. Order of the icon received or refused. Pipe that cannot be created or that stops working. Shortcut refused. WebView2 missing. Settings of the overlay written |
| TASK-180 | shortcut taken or refused. Place taken. Band shown for the first time. Band that cannot be shown. Opening ignored before the band shows. Stop asked in the panel. Settings of the overlay written. Card closed by the limit. Card that cannot be shown or changed. Keyboard left to a card by Windows. Item put in the buffer from the overlay (nothing to add). The backend already logs each addition (`Item added to the buffer`, category `move`) |
| TASK-184 | goal created, changed or deleted. Session started. Run proposed, with its reason. Count of runs corrected. Backup asked from the overlay |
| TASK-185 | alert of a new find shown |

The study found no event to log for the other waves.

**The log file.** The overlay writes its own file, `logs/d2r-overlay.log`, in the category `overlay`. The backend writes `d2r-save-manager.log` and renames it when it is full. Two processes on one file could disturb each other. The overlay rolls its file with the same rules as the backend. The backend reads the file of the overlay for the Log tab. The tab shows it in a list of its own (Backlog task TASK-192). The export of the data holds the file of the overlay. The application also writes in the file of the backend what it does with the overlay. It writes the starts, the orders, the ends by force and an end that nobody asked for. The [table of the logs](../technical/configuration.md#what-the-logs-record) lists the events.

## Open points

Each point is asked at the start of its wave. The proposal is the starting point of the question, not a decision.

| Point | Proposal | Task |
|---|---|---|
| score of a roll | the plain mean of the variable values, runewords included | TASK-200 |
| source of the speed breakpoints | the tables known to the players, cited and validated by the user | TASK-184 |
| detection rule of a run | none before the capture | TASK-178 |
| how long a session lasts | it is lost when the application stops | TASK-184 |
| mouse on the alert | none yet | TASK-185 |
| a screen unplugged while the overlay is on it | nothing until the next opening. The overlay and its cards then go to another screen. The player can plug the screen in again before this opening. The overlay then moves nothing, even if Windows has moved its windows. Nobody has tried these cases | TASK-180 |

## Risks

| Risk | Level | Answer |
|---|---|---|
| the keyboard does not go back to the game | low when the panel has it: it goes back in the test. The band no longer takes it in the test | to try again in game with the real windows |
| a window of the overlay takes the keyboard without being asked | low for the band: its cause is known and corrected. Low for the cards: the game and the search kept the keyboard in the [test](#test-of-the-overlay-in-the-game) | a card is not focusable and refuses the activation by a click. A pinned card is frozen while the overlay is folded. The mouse then goes through it. Tests check these measures |
| the game receives an Alt key when the panel opens | none: the overlay does not call the function of `tao` that sends it | a test reads the sources of the overlay |
| Windows refuses the foreground to the panel, and the keys stay in the game | low: never observed after a gesture of the player | the panel is shown without the keyboard, and the log records the refusal |
| the full-screen mode of the game hides the overlay | low: the three display modes work on one machine | try again after an update of the game or of WebView2 |
| the overlay costs frames | low with three small, nearly empty windows, judged by eye | small windows, then a counter with the real pages |
| the memory during the game | medium: 225 MB of private memory measured with the real pages | run only during the game. `--disable-gpu` brings too little |
| the terms of use of the game | to read: no official text was found on this case | read them before the release. The overlay neither reads nor changes the game |
| the detection of the runs is wrong | high: no reliable sign is known | the count is only proposed, and the count by hand always exists |
| rules written from memory | medium | a rule has a source, or it does not enter |
| the size of the first version | high | waves. The first one already gives the search and the card |

The new crates also make the build and the licence notice longer. This is a cost, not a risk.

## Sources

### Pages of Microsoft

| Subject | Page |
|---|---|
| low memory level | [MemoryUsageTargetLevel](https://learn.microsoft.com/en-us/dotnet/api/microsoft.web.webview2.core.corewebview2.memoryusagetargetlevel) |
| suspension of a page | [TrySuspendAsync](https://learn.microsoft.com/en-us/dotnet/api/microsoft.web.webview2.core.corewebview2.trysuspendasync) |
| distribution of WebView2 | [Distribute your app and the WebView2 Runtime](https://learn.microsoft.com/microsoft-edge/webview2/concepts/distribution) |
| folder of WebView2 | [Manage user data folders](https://learn.microsoft.com/microsoft-edge/webview2/concepts/user-data-folder) |
| transparent background | [DefaultBackgroundColor](https://learn.microsoft.com/en-us/dotnet/api/microsoft.web.webview2.core.corewebview2controlleroptions.defaultbackgroundcolor) |

### Crates read

| Crate | Files |
|---|---|
| `wry` 0.58.2 | `lib.rs`, `webview2/mod.rs`, `web_context.rs` |
| `tao` 0.38.0 | `window.rs`, `platform/windows.rs`, and `window.rs` and `window_state.rs` of `platform_impl/windows/` |
| `global-hotkey` 0.11.0 | `lib.rs`, `error.rs`, `platform_impl/windows/mod.rs` |

### Another experience

The author of Construct reports that the [overlay of Steam does not show well above WebView2](https://construct.net/en/blogs/ashleys-blog-2/trying-show-steam-overlay-1861). This does not concern our overlay directly.
