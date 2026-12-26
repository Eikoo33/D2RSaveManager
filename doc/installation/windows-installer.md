# Windows delivery: executables, launch at logon, installer

[← Index](../../llm.md)

The application is delivered for Windows only.

- The backend is a native Rust executable, with no runtime to install.
- It serves the compiled Vue front end itself, on a single port that only listens on `127.0.0.1`.

> **State**: the executables, the single instance, the clean stop, the notification-area icon and the installer of the Rust binary are delivered. `release.yml` builds that installer and publishes it with each release, as `D2RSaveManager-setup-<version>.exe` (for example `D2RSaveManager-setup-1.0.0.exe`).

## Executables

The crate `d2r-server` builds two executables. Both run the same code, `startup::launch`, which runs the backend until it stops:

| Executable | Subsystem | Use |
|---|---|---|
| `d2r-server.exe` | console | development, tests, `cargo xtask measure` and `cargo xtask compare`. Logs in the console, Ctrl+C stops it |
| `d2r-save-manager.exe` | `windows` (no console) | launch at logon by the installer |

`d2r-save-manager.exe`, started from a terminal:

- gives the prompt back at once;
- shows its logs only if its output is redirected. They are always in `logs/d2r-save-manager.log` of the data folder;
- ignores Ctrl+C;
- stops with Quit in the menu of its icon, `--quit` (see below), or `taskkill`.

A test reads the subsystem in the PE header of each executable (`crates/d2r-server/tests/startup.rs`).

## Life cycle

### Launch at logon

The backend is launched at logon, not as a Windows service.

- The program runs with the user's account. Their SSH keys, their git configuration, their "Saved Games" folder and their network drives are therefore available without any particular setting.
- It stops when the session closes.

### Single instance

- One backend per data folder, held by a lock on `d2r-save-manager.lock`.
- A second launch opens the interface of the running one in the browser and ends (see [configuration.md](../technical/configuration.md#single-instance)).

### Clean stop

| Event | What happens |
|---|---|
| Ctrl+C, Ctrl+Break, the console closing, Quit in the icon menu | the server waits for the requests, the scan or the backup in progress to end, then releases the lock |
| the console closes | Windows kills the process about 5 s after |
| the session closes | Windows kills the backend without notice |

- The session end is not captured, to keep `unsafe_code` forbidden.
- When the session closes, each file stays consistent: the backend writes a temporary file, then renames it.
- A backup in progress may stay partial, and a git `index.lock` may remain.

### `--quit`

Both executables accept it. It asks the instance running on the same data folder to stop cleanly.

1. It sends the request through a Windows named pipe, `\\.\pipe\d2r-save-manager-<FNV-1a hash of the canonical data folder>`. The instance creates this pipe once it holds the lock.
2. The instance logs `Stopping: asked by --quit`.
3. `--quit` waits until the instance has released its lock, for at most 10 s.

| Exit code | When |
|---|---|
| 0 | the instance stopped, or none was running |
| 1 | it still runs after 10 s, or the request failed |

- A pipe and not an HTTP route, because any web page could call an HTTP route.
- `--quit` sends no order to the overlay above the game. What becomes of the overlay depends on how it was started:
  - started by the application: Windows ends it at once, when the application ends;
  - started without the application: it stops by itself, about 20 s later.
- Only Quit in the menu of the icon stops the overlay before the application. The installer and the uninstaller stop the overlay themselves (see [Update and uninstallation](#update-and-uninstallation)).
- The overlay has its own pipe, `\\.\pipe\d2r-overlay-<same hash>` (see [Channel between the processes](../design/overlay-study.md#channel-between-the-processes)).
- `--quit` starts no server, scan or backup, and writes its logs to the console only.
- A second `--quit` sent at the same time waits for the stop already asked.
- If the pipe cannot be created, the instance logs it and keeps serving.
- The installer uses it before an update or an uninstallation. It passes `--d2r.settings-file` with the settings file of the data folder (see [Data folder](#data-folder)).

### Icon of the executables

Both executables carry the project icon, shown by the Explorer and the Task Manager. The icon file is `crates/d2r-server/icons/d2r-save-manager.ico`. `build.rs` and `resources.rc` embed it through `embed-resource`. `d2r-overlay.exe` carries the same icon. Its own `build.rs` and `resources.rc` embed the same file.

### `--open`

Both executables accept it.

- Once the server listens, the executable opens the interface in the default browser.
- Without it (launch at logon), nothing is opened.
- If an instance already runs on the data folder, the second launch opens its interface once, with or without `--open`.
- The Start menu shortcut and the launch at the end of the installation use it.

### Notification-area icon

- Its menu: open the interface, back up now, rescan, start or stop the overlay, open its settings, status (game, overlay, last backup), open the logs folder, quit.
- The executable looks for the program of the overlay, `d2r-overlay.exe`, in its own folder. It looks once, when it starts. It does not look when the setting `d2r.tray` is `false`.
- The setup installs this program. It can be missing, for example in a local build. The menu then shows nothing about the overlay. The application runs as if the overlay did not exist. When the executable looks for the program and does not find it, it writes one line in the log.
- The menu is in the interface language.
- Setting `d2r.tray`: see [configuration.md](../technical/configuration.md#notification-area-icon).

## Commit / push of the saves (git)

The backend runs git with the user's account. The user's identity, configuration and SSH keys apply.

What git does, its options, the author of the commit and the SSH key are described in:

- [business-rules.md](../functional/business-rules.md#git-of-the-saves): the rules;
- [rules-implementation.md](../technical/rules-implementation.md#git-of-the-saves): the commands and options.

### Which git

- `d2r.git` / `D2R_GIT` chooses the git executable. By default, `git` from the `PATH`.
- The installer does not include git.
- The commit / push needs Git for Windows installed on the computer by the user. An information page of the installer says so (see [Option pages](#option-pages)).

## Installer

`installer/windows/build.sh` builds the Inno Setup script `installer/windows/D2RSaveManager.iss` into `installer/dist/D2RSaveManager-setup-<version>.exe`. The version is the `version` of `[workspace.package]` in `backend/Cargo.toml`.

The script has no automated test. After every change of it, follow the manual procedure [installer-manual-test.md](../procedures/installer-manual-test.md) on a Windows test account.

### Installation per user

- **Without administrator rights** (`PrivilegesRequired=lowest`).
- Folder: `%LOCALAPPDATA%\Programs\D2R Save Manager`.
- Start menu of the user.
- Its own `AppId`, separate from that of the Java backend's setup (see [Former backend](#former-backend)).

### What is installed

- **`d2r-save-manager.exe`**, the application, without a console. The setup does not install `d2r-server.exe`;
- **`d2r-overlay.exe`**, the overlay above the game, in the same folder. The application starts it. It needs WebView2 (see [WebView2](#webview2));
- `web/`, the compiled front end, with the page of the overlay;
- the licences:
  - `LICENSE` of the project;
  - the `LICENSE-*.txt` of the game data;
  - `LICENSE-Cinzel.txt` and `LICENSE-SourceSans3.txt`, the licences of the two fonts of the interface. `build.sh` copies them from `frontend/src/assets/fonts/`;
  - `LICENSE-WebView2Loader.txt`, the licence of the loader of WebView2 (BSD 3-Clause, Microsoft). The crate `webview2-com-sys` links this small library into `d2r-overlay.exe`. This crate does not carry the licence of the library. The file is in `installer/windows/`;
  - `THIRD-PARTY-LICENSES.html`, the notice of the embedded crates. `cargo about` generates it at build time from `backend/about.toml` and `backend/about.hbs`. It starts from the crate `d2r-overlay`, which depends on `d2r-server`. The notice therefore covers both executables. It is not versioned.

No licence file ships for the textures of the interface. They are under CC0 1.0, which requires no notice. Their sources are in [ui-design.md, Textures](../technical/ui-design.md#textures).

### Launch at logon and shortcut

- **Launch at logon**: value `D2RSaveManager` of the `Run` key of `HKCU`. It runs `"{app}\d2r-save-manager.exe"` with:
  - the port (`--d2r.port`);
  - the front-end folder (`--d2r.web-dir`), written with `/`, so that no `\` precedes a closing quote;
  - no `--d2r.git`: the application uses `git` from the `PATH`;
  - no `--d2r.settings-file`: the application finds its data folder through the user variable `D2R_SETTINGS_FILE` (see [Data folder](#data-folder));
  - no `--open`: it is silent.
- **Start menu shortcut**: the same command with `--open`. If the application already runs, its interface opens.
- **"Start D2R Save Manager now" box** at the end of the installation: the command of the shortcut, plus `--d2r.settings-file` (function `LaunchArgs` of the script). The setup started before it wrote the variable. A process that the setup starts inherits the setup's environment.
- The icons of the shortcut and of the uninstallation are those of the exe. `installer/windows/d2r-save-manager.ico` is only the icon of the setup itself.

### Update and uninstallation

The procedure `StopRunning` of the script stops the running application, then the overlay:

1. First `"{app}\d2r-save-manager.exe" --quit "--d2r.settings-file=<data folder>\settings.json"`. It stops the instance of that data folder cleanly, in at most 10 s. The data folder is the one in use before the setup or the uninstaller changes anything.
2. Then it forces the stop of the `d2r-save-manager` / `d2r-server` processes whose path starts with `{app}\`. It never stops a development build.
3. Last, it stops the `d2r-overlay` processes whose path starts with `{app}\`:
   - it asks their windows to close, with `taskkill` without `/F`;
   - it waits for their end, 5 s at most;
   - it then ends by force those that still run;
   - it waits for their end again, 5 s at most.

The forced stop of step 2 also covers a version without `--quit`.

When the application ends, Windows already ends the overlay that the application started. Step 3 is needed for an overlay started without the application. Without this step, this overlay would run for about 20 s more. A running program cannot be replaced nor deleted.

- The overlay comes last. Only a running application starts it, so nothing starts it again.
- It is found by its path. An overlay started by hand from the installation folder is therefore stopped too, whatever its data folder.
- An overlay started from another folder goes on, like a development build. It does not hold the installed files. It may use the same data folder. It then holds its lock and the files of WebView2 there. A deletion of that folder is then not complete.

### WebView2

WebView2 is the engine of the Edge browser. It shows the pages of the overlay. The setup does not contain it. It offers to install it when it is missing ([`EF-INS-06`](../functional/functional-specification.md#ef-ins-06)).

**Finding it.** Microsoft documents the value `pv` of the key `Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}`. This value holds the version. WebView2 is missing when the value is absent, empty or `0.0.0.0` in all three places:

| Place | Installed for |
|---|---|
| `HKLM\SOFTWARE\WOW6432Node`, the 32-bit view | the computer. This is the usual place on a 64-bit Windows |
| `HKLM\SOFTWARE`, the 64-bit view | the computer |
| `HKCU\Software` | the user |

```mermaid
flowchart TD
    S[Wizard starts] --> M{WebView2 missing?}
    M -- no --> N[No box, nothing downloaded]
    M -- yes --> Q{Silent installation?}
    Q -- "yes, without /WEBVIEW2=true" --> N
    Q -- "yes, with /WEBVIEW2=true" --> D
    Q -- no --> B[Page of the additional tasks:<br/>box ticked]
    B -- unticked --> N
    B -- ticked --> D[Next on the ready page:<br/>download]
    D -- "stopped by the user" --> I
    D -- fails --> E[Message,<br/>none if silent] --> I
    D -- done --> I[Application installed,<br/>settings written]
    N --> I
    I --> R{Downloaded file there?}
    R -- no --> F[End of the setup]
    R -- yes --> X[Run it silently,<br/>then look for WebView2 again]
    X -- "still missing" --> G[Message,<br/>none if silent] --> F
    X -- found --> F
```

- The box is the task `webview2` of the section `[Tasks]`. The page "Select Additional Tasks" of Inno Setup shows it, before the ready page. Without this task, the page is not shown.
- The box is ticked each time it is offered. The setup does not remember a refusal (`UsePreviousTasks=no`).
- The download is the Evergreen bootstrapper of Microsoft, from `https://go.microsoft.com/fwlink/p/?LinkId=2124703`. It takes about 2 MB. It goes to the temporary folder of the setup.
- Microsoft replaces this file at that address over time. The setup therefore checks no hash. It relies on HTTPS.
- The setup runs this file with `/silent /install`. The bootstrapper then downloads WebView2 itself. This can take a few minutes. The setup waits for its end.
- The setup has no administrator rights. The bootstrapper then installs WebView2 for the user only.
- A silent installation shows no message of failure. The failure is only in the log of the setup. This log exists only when the setup is run with `/LOG`.
- No failure stops the setup. The application works without the overlay. Without WebView2, an overlay that starts logs the problem and stops.
- The uninstaller leaves WebView2 in place. Other programs may use it.

| Name in the `.iss` | What it is |
|---|---|
| `WebView2Missing` | tells whether WebView2 is missing |
| `WebView2In` | tells whether one place of the registry names a version |
| `OfferWebView2` | tells whether the box exists |
| `DownloadWebView2` | downloads the bootstrapper, on Next of the ready page. The download has its own page, with a Stop button |
| `InstallWebView2` | runs the downloaded file, once the settings are written |
| `WebView2FailedBox` | shows the message of a failure, except in a silent installation |

With `/LOG`, the setup writes a log. This log says how the download and the bootstrapper ended.

### No embedded git

- The setup installs no git.
- The application takes `git` from the `PATH`.
- An installation made by a setup of version 1.2 or earlier holds MinGit, a minimal git for Windows, in `{app}\git`. The application does not use it. The setup deletes this folder when it updates such an installation (`[InstallDelete]`).

### Installation folder page

- Inno Setup's "Select Destination Location" page is shown on every installation, updates included (`DisableDirPage=no`).
- It proposes the folder of the previous installation, otherwise the default one.

### Previous installation

The setup reads the folder, the uninstaller and the version of the previous installation from its own uninstall key, `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\{AppId}_is1`:

| Value | What it gives |
|---|---|
| `InstallLocation` | the folder |
| `UninstallString` | the uninstaller |
| `DisplayVersion` | the version |

The functions and messages of the script involved:

| Name in the `.iss` | What it is |
|---|---|
| `GetPreviousData` | reads a setting of the previous installation |
| `ConfirmPrevious` | asks the confirmation on Next of the folder page |
| `PreviousSame` | message: the previous installation is in the chosen folder |
| `PreviousElsewhere` | message: it is in another folder, which will be deleted |
| `CancelledByUser` | flag set when the user cancels in that confirmation |
| `CancelButtonClick` | skips Inno's "Exit Setup?" confirmation when that flag is set |
| `PrepareToInstall` | runs the previous uninstaller before installing |
| `OldDirDeletable` | the guard that allows the deletion of the old folder |
| `DeleteFolder` | deletes the old folder. The data folder is deleted the same way |

When a previous installation exists, in the chosen folder or in another one, the setup runs as follows:

```mermaid
flowchart TD
    S[Wizard starts:<br/>GetPreviousData reads the settings] --> N[Next on the folder page]
    N --> Q{Silent installation?}
    Q -- no --> C[ConfirmPrevious:<br/>OK / Cancel]
    C -- Cancel --> X[Setup ends,<br/>nothing touched]
    C -- OK --> O
    Q -- yes --> G
    O[Option pages: saves and port,<br/>data folder, languages] --> M{ModeKeyHeld:<br/>settings.json holds<br/>gameKind and hardcore?}
    M -- no --> P[Game mode page]
    M -- yes --> R[Page skipped<br/>by ShouldSkipPage]
    P --> G
    R --> G
    G[Scans and mules, Git, Ready:<br/>OldDirDeletable checked<br/>if another folder] --> U[PrepareToInstall:<br/>silent uninstallation]
    U -- fails --> F[Setup stops with a message]
    U -- succeeds --> D[Another folder: DeleteFolder,<br/>if the guard allowed it]
    D --> I[Install, then WriteSettings:<br/>the setup keys written again,<br/>the other lines kept]
    I --> W{Key of the game mode<br/>missing from settings.json?}
    W -- yes --> A[Key added with the value of the page,<br/>or of /GAMEKIND, /HARDCORE]
    W -- no --> K[Line kept as it is]
```

Without a previous installation, the option pages and the writing of the settings are the same. The setup only skips the confirmation, the uninstallation and the old folder.

1. **Settings read**: `GetPreviousData` reads the settings of the previous installation when the wizard starts, before the uninstallation removes the key. The setup writes them again afterwards. The game mode is not one of them (see [Game mode page](#game-mode-page)).
2. **Warning before any action**: on Next of the folder page, a confirmation (`ConfirmPrevious`):
   - names the installed version, its folder and the new version, with the message `PreviousSame` or `PreviousElsewhere`. `PreviousElsewhere` also names the new folder and says that the old one will be deleted;
   - uses a message without the version when `DisplayVersion` is missing;
   - says that the user's data and preferences (settings, histories, logs) are kept;
   - has the buttons OK and Cancel. OK goes on. Cancel ends the setup at once without touching anything (`WizardForm.Close`). The flag `CancelledByUser` then makes `CancelButtonClick` skip Inno's "Exit Setup?" confirmation;
   - offers no way back to the folder page;
   - is not asked in a silent installation.
3. **Uninstallation**: `PrepareToInstall` runs that uninstaller silently (`/VERYSILENT /SUPPRESSMSGBOXES /NORESTART`) before installing, in both cases:
   - the uninstaller stops the previous backend, then its overlay. A version without the overlay has none to stop;
   - its files, Run value and shortcuts are removed, then written again by the setup;
   - the data folder is kept. The uninstaller only asks about it when not silent;
   - this uninstallation is silent, so it keeps the user variable `D2R_SETTINGS_FILE` with the data folder. The setup then writes the variable again with the chosen folder. The setup read it before, when the wizard started (see [Data folder](#data-folder)).

   If that uninstallation fails, the setup stops with a message asking to uninstall the previous version from the Windows settings.
4. **Old folder** (another folder only): `DeleteFolder` then deletes it.
   - It uses `DelTree`, with up to 10 attempts half a second apart. The uninstaller removes its own executable after it ends.
   - A failure is not an error.
   - It deletes the folder only if the guard `OldDirDeletable` allows it. The guard is checked before the uninstallation and requires that:
     - the folder holds `d2r-save-manager.exe`;
     - it is not a drive root, nor `\\server\share`;
     - it contains neither the user profile, nor the data folder in use, nor the data folder chosen, nor the chosen installation folder.

   A wrong `InstallLocation` therefore never deletes anything.

When there is no uninstall key, a folder that still holds files gets the usual update (`StopRunning`).

### Option pages

1. Saves folder and port.
2. Data folder (see [Data folder](#data-folder)).
3. Languages.
4. Game mode, only while `settings.json` does not hold the mode (see [Game mode page](#game-mode-page)).
5. Scans and mules.
6. An information page **Git**:
   - the commit / push of the saves after a backup needs Git for Windows installed, with `git` on the `PATH`. Its download page is `https://git-scm.com/download/win`;
   - every other feature works without it;
   - the page is shown on every interactive installation. The setup does not detect git. The application says so in its Backups tab when git is missing.
7. The page of the additional tasks, only while WebView2 is missing (see [WebView2](#webview2)).

Silent parameters:

| Parameter | Setting |
|---|---|
| `/SAVESDIR` | saves folder |
| `/PORT` | port |
| `/DATADIR` | data folder (see [Silent installation](#silent-installation)) |
| `/LANGUAGE` | interface language |
| `/ITEMLANGUAGE` | item language |
| `/GAMEKIND` | [`gameKind`](../technical/configuration.md#gamekind), the kind of game shown: `rotw` or `expansion`. Only written when the file does not hold the key (see [Game mode page](#game-mode-page)) |
| `/HARDCORE` | [`hardcore`](../technical/configuration.md#hardcore), whether the mode shown is hardcore: `true` or `false`. Only written when the file does not hold the key |
| `/SCANINTERVAL` | [`scanIntervalMinutes`](../technical/configuration.md#scanintervalminutes): minutes between two periodic scans |
| `/LIVESCAN` | [`liveScanSeconds`](../technical/configuration.md#livescanseconds): seconds between two checks of the saves while D2R runs |
| `/MULEREGEX` | mule pattern |
| `/WEBVIEW2` | `true` downloads and installs WebView2 when it is missing. Without it, or with any other value, a silent installation does not install it |

### Game mode page

The application always shows the game mode of its settings. The setup asks which mode a new user starts on, and writes it once ([`EF-INS-05`](../functional/functional-specification.md#ef-ins-05)).

The page "Game mode" has two lists. Their labels are those of the selectors in the application's header:

| List | Choices, the first being the default | Key of `settings.json` | Values written |
|---|---|---|---|
| "Kind of game" | Reign of the Warlock, Expansion | [`gameKind`](../technical/configuration.md#gamekind) | `"rotw"`, `"expansion"` |
| "Softcore or hardcore" | Softcore, Hardcore | [`hardcore`](../technical/configuration.md#hardcore) | `false`, `true` |

#### When the mode is asked and written

The setup judges each of the two keys on its own. It looks at the `settings.json` that the installation ends with.

| `settings.json` | Page | What the setup writes |
|---|---|---|
| missing: a first installation, or a new data folder without a move | shown | both keys, with the values of the lists |
| holds neither key: a file written before the game modes | shown | both keys, with the values of the lists |
| holds one of the two keys | shown, with both lists | the missing key only. The list of the key held is ignored |
| holds both keys | not shown | nothing: both lines are kept as they are |

```mermaid
flowchart TD
    D[Data folder page:<br/>folder chosen, data move accepted or not] --> L[Languages page, Next]
    L --> H{For each of gameKind and hardcore:<br/>held by the settings.json of the chosen folder,<br/>or of the folder in use when its data are moved?}
    H -- both held --> S[Game mode page skipped]
    H -- one or none held --> P[Game mode page shown:<br/>lists start from /GAMEKIND and /HARDCORE,<br/>else Reign of the Warlock, Softcore]
    S --> N[Scans and mules page]
    P --> N
    N --> W[WriteSettings, after the data move:<br/>settings.json read again]
    W --> K1{gameKind held?}
    K1 -- no --> A1[gameKind written<br/>from the first list]
    K1 -- yes --> B1[line kept]
    W --> K2{hardcore held?}
    K2 -- no --> A2[hardcore written<br/>from the second list]
    K2 -- yes --> B2[line kept]
```

A silent installation shows no page. The lists keep the values of `/GAMEKIND` and `/HARDCORE`. The writing follows the same two tests.

- A key the file holds is never changed, whatever its value. The old value `"warlock"` of [`gameKind`](../technical/configuration.md#gamekind) is kept too. The application reads it as Reign of the Warlock.
- The lists never start from the previous installation (`GetPreviousData`) nor from the file. The user switches the mode in the application.
- [`gameModeLocked`](../technical/configuration.md#gamemodelocked), the lock of the mode, is neither read nor written by the setup.

#### Which file is read

| When | File read |
|---|---|
| the wizard reaches the page (`ShouldSkipPage`) | the `settings.json` of the folder typed on the data folder page. After an accepted data move, also the one of the folder in use, whose keys win in the merge |
| the settings are written (`WriteSettings`) | the `settings.json` of the data folder of the installation, after the data move. A key that appeared meanwhile is not written |

#### Parameters of the game mode

- `/GAMEKIND=expansion` selects the Expansion. Without the parameter, or with any other value, Reign of the Warlock.
- `/HARDCORE=true` selects hardcore. Without the parameter, or with any other value, softcore.
- The values are compared as typed, in lower case.
- Each parameter gives the value written when the setup writes its key. It is ignored when the file already holds the key.

The functions and constants of the script involved:

| Name in the `.iss` | What it is |
|---|---|
| `KindKey`, `HardcoreKey` | the two keys, with their quotes |
| `CreateModePage` | builds the page and its two lists |
| `InitialKindIndex`, `InitialHardcoreIndex` | the choice each list starts on, from `/GAMEKIND` and `/HARDCORE` |
| `ModeKeyHeld` | tells whether the settings the installation ends with hold a key of the mode |
| `ShouldSkipPage` | skips the page when both keys are held |
| `ChosenKind`, `ChosenHardcore` | the values of the lists, as written in `settings.json` |

### Data folder

The user chooses the data folder on a page of the setup ([`EF-INS-01`](../functional/functional-specification.md#ef-ins-01)). The data folder holds the settings, the histories and the logs (see [storage.md](../technical/storage.md#data-folder)). The page is shown on every installation, updates included.

The page proposes the first of:

1. the folder given by `/DATADIR`;
2. the data folder in use. It is the folder of the file named by the user variable `D2R_SETTINGS_FILE`, read from `HKCU\Environment`. A value that is not the absolute path of a file is ignored;
3. the backend's default, `%USERPROFILE%\.d2r-save-manager`.

The functions and variables of the script involved:

| Name in the `.iss` | What it is |
|---|---|
| `ExistingDataDir` | reads the data folder in use (items 2 and 3 above) |
| `OldDataDir` | that folder, kept from the start of the wizard or of the uninstaller |
| `ChosenDataDir` | the folder typed on the page, normalised by `NormalDir` |
| `NormalDir` | trims a path, reads `/` as `\`, resolves `.` and `..`, drops the trailing `\` |
| `DataDir` | the folder the installation uses: the chosen one, or `OldDataDir` after a failed move |
| `DataDirError` | the reason a folder is refused |
| `AskMove` | the questions of the data move |
| `MoveDataDir` | the data move itself |

#### Variable `D2R_SETTINGS_FILE`

- The setup writes the user variable `D2R_SETTINGS_FILE` = `<data folder>\settings.json` (value of `HKCU\Environment`, section `[Registry]`). The application reads it as its settings file (see [configuration.md](../technical/configuration.md#properties)).
- The setup always writes it, for the default folder too. So the next setup and the uninstaller find the data folder in a single place.
- The uninstaller keeps it when the data folder is kept. Otherwise it removes it (see [Uninstallation and the data folder](#uninstallation-and-the-data-folder)). The entry of `[Registry]` therefore has no `uninsdeletevalue` flag.
- `ChangesEnvironment=yes`: the setup and the uninstaller tell the running programs that the environment changed.
  - The Explorer reads its environment again on this message. A program that the Explorer starts afterwards, the Start menu shortcut included, inherits the new value of the variable.
  - A program that ignores this message only sees the variable once the session is opened again.
- A process started before the change keeps its old environment, the setup included. So the setup never relies on the variable for what it runs itself. The launch at the end of the installation and every `--quit` name the settings file with `--d2r.settings-file`.

#### Refused folders

On Next of the page, the setup checks `DataDirError`, in the order of the table below. A refusal shows a message and stays on the page ([`RG-INS-01`](../functional/functional-specification.md#rg-ins-01)).

| Refused folder | Why |
|---|---|
| a path that is not absolute (no drive letter, nor `\\server\share`) | the application would read it from its working folder. Inno Setup's own check of the field may refuse it first, with its own message |
| the root of a drive (`D:\`) or of a network share (`\\server\share`) | the uninstaller may delete the data folder |
| the game saves folder typed on the first page, the default one `%USERPROFILE%\Saved Games\Diablo II Resurrected`, or a folder inside either | the scan would read the data folder as an archive folder |
| the installation folder or a folder inside it | an update or an uninstallation removes it |
| a folder that cannot be created or written to | `IsWritable` creates it, writes then deletes a test file, and removes the folders it created |
| an existing folder that holds files or sub-folders but no `settings.json` | it is not a data folder, and the uninstaller may delete the data folder |

The folder already in use is never refused for what it holds. It is refused for the other reasons, like any folder.

#### Data move

`AskMove` asks two questions on Next of the page ([`EF-INS-02`](../functional/functional-specification.md#ef-ins-02)). It asks them when the chosen folder is not the one in use and the one in use holds files.

1. **Move the data?** Yes, No or Cancel. Cancel stays on the page.
2. **Which files to keep?** Asked only after Yes, and only when the chosen folder already holds files of the same names, `settings.json` excepted. The question lists these files: 15 at most, then the count of the others. It is asked once for all the files:
   - Yes replaces them with those of the old folder;
   - No keeps those of the new folder;
   - Cancel stays on the page.

| Answer | What happens |
|---|---|
| Yes | `PrepareToInstall` moves the data, once the previous installation is uninstalled and the application stopped |
| No | the old folder is left as it is, and the application starts in the new folder |

What is moved ([`RG-INS-02`](../functional/functional-specification.md#rg-ins-02)):

| Content of the old folder | What the move does |
|---|---|
| `settings.json`, when the new folder has one too | merged (`MergedSettings`). Every key of the old folder keeps its value. The keys that only the new folder has are added |
| `settings.json`, otherwise | copied |
| `d2r-save-manager.lock`, `d2r-overlay.lock` | not copied, deleted with the old folder |
| `webview2\`, the files of WebView2 | not copied, deleted with the old folder. WebView2 creates them again. What the pages of the overlay kept there is lost: the recent searches |
| a sub-folder that is, or holds, the new data folder or the installation folder | left where it is, and the old folder with it |
| every other file, sub-folders included | copied. A file that the new folder already holds follows the answer to the second question |

The setup leaves `webview2\` out for a reason. The processes of WebView2 may still hold some of these files just after the end of the overlay. A single file that cannot be read would make the whole move fail.

The steps of the move (`CopyData`, then `DeleteOldData`):

1. **Staging**: the setup writes each file in the new folder under a temporary name, with the suffix `.d2r-move`. It compares each copy with its source (SHA-1). Nothing of the new folder is replaced yet.
2. **Commit**: once every file is staged, each temporary file takes its final name.
3. **Deletion**: the setup deletes the old folder. A program may still hold files of a sub-folder. The setup then tries this sub-folder again, up to 10 attempts, half a second apart. If something of it cannot be deleted, a message says so and the installation goes on with the new folder.

When step 1 or 2 fails ([`RG-INS-03`](../functional/functional-specification.md#rg-ins-03)):

- a message names the file involved;
- the temporary files are deleted;
- the old folder is as it was. The move only reads it before step 3;
- the installation goes on **with the old folder**. The settings are written there, the variable names it, and the application starts on it;
- after a failure of step 1, the new folder holds the files it held, and possibly empty sub-folders. After a failure of step 2, the files already replaced stay replaced.

#### Silent installation

What a silent installation does with the data folder ([`EF-INS-03`](../functional/functional-specification.md#ef-ins-03)):

- With `/DATADIR=<folder>`: that folder is used, after the same checks. A refused folder stops the setup.
- Without it: the folder in use, else the default one.
- No question is asked and nothing is moved, even when `/DATADIR` names another folder than the one in use. The application then starts in the folder given. The old one is left as it is.
- No parameter asks for a data move: a silent installation never moves the data.

#### Uninstallation and the data folder

The uninstaller works in this order ([`EF-INS-04`](../functional/functional-specification.md#ef-ins-04)). The functions of the script involved are `InitializeUninstall` and `CurUninstallStepChanged`.

1. reads the data folder from the user variable when it starts;
2. stops the instance of that folder, then the overlay (see [Update and uninstallation](#update-and-uninstallation));
3. asks whether to delete that folder, before it removes the files of the application. The default answer is "No". The question names what the folder holds: settings, histories, logs, favourite lists and the characters set aside by a restore ([`RG-RST-04`](../functional/functional-specification.md#rg-rst-04));
4. removes the files of the application, then the data folder if the user asked for it. The processes of WebView2 may hold their files for a moment. The uninstaller therefore makes up to 10 attempts, half a second apart.

| Case | Data folder | Variable `D2R_SETTINGS_FILE` |
|---|---|---|
| answer "No" | kept | kept: the next installation proposes this folder |
| answer "Yes" | deleted | removed |
| silent uninstallation (no question), the update by a new setup included | kept | kept |
| the data folder does not exist | nothing to keep, no question | removed |

The script removes the variable at step 3, before the uninstaller tells the running programs that the environment changed.

### Former backend

An installation of the Java backend (`legacy` branch, a Windows service) is ignored entirely: no detection, no removal of its service, no carrying over of its settings.

The setup has its own `AppId`, different from that of the Java backend's setup. Windows therefore treats them as two separate applications.

### Icon of the setup

`installer/windows/make_icon.py` renders the application icon from its SVG drawings. It runs from WSL with the Python standard library and headless Edge. The drawings are in `frontend/public/`:

| Sizes | Drawing | Source |
|---|---|---|
| 16, 24 and 32 px | simplified, one tracing per size | `favicon-16.svg`, `favicon-24.svg`, `favicon-32.svg` |
| 48, 64 and 256 px | detailed | `favicon.svg` |

The script works in four steps:

1. Headless Edge draws every size from its source, in a single screenshot.
2. The script crops each size from that screenshot.
3. It writes the multi-size `.ico` **twice**:
   - `installer/windows/d2r-save-manager.ico`: the icon of the setup;
   - `backend/crates/d2r-server/icons/d2r-save-manager.ico`: the icon of the executables, `d2r-overlay.exe` included.
4. It writes the other files cropped from the same screenshot:
   - `backend/crates/d2r-server/icons/tray-32.rgba`: the icon of the notification area, the 32 px image as raw RGBA;
   - `frontend/public/favicon-16.png` and `favicon-32.png`: the icons of the browser tab.

Run it again whenever one of the four SVG files changes:

```bash
python3 installer/windows/make_icon.py
```

Then commit every file it writes.

`build.sh` stops if `cmp` finds the two `.ico` copies different.

### Release

`.github/workflows/release.yml` runs on the push of a tag `X.Y`, or `X.Y.Z` for a patch release.

1. It checks the tag. The tag must match the version of `backend/Cargo.toml`. Its commit must be on the branch of the release.

   | Tag | Version of `backend/Cargo.toml` | Branch of the release |
   |---|---|---|
   | `X.Y` | `X.Y.0` | `main` |
   | `X.Y.Z` | `X.Y.Z` | the patch branch `X.Y.x` |

2. It reruns the CI, without the full mutation run for now (`mutations: false`).
3. It builds the setup on `windows-latest`: toolchain of `rust-toolchain.toml`, `cargo-about` 0.9.3, Node 22, Inno Setup.
4. It publishes the release.

The parts that only a run on a real tag can check:

- rc.exe found by `embed-resource`;
- Inno Setup on the runner;
- the publication.

The procedure is in [release.md](../development/release.md).

### `settings.json`

The installer works on the `settings.json` of the data folder of the installation, after the data move when there is one. It rewrites the keys it sets and keeps the others. It re-reads the file line by line. This relies on the format that the backend writes: one key per line, non-ASCII escaped (see [configuration.md](../technical/configuration.md)). The merge of a data move reads both files the same way.

| Function in the `.iss` | What it does |
|---|---|
| `IsSetupKey` | tells the keys the setup always rewrites |
| `KeyLines` | reads the `"key" : value` lines of a file |
| `LineKey` | gives the key of such a line |
| `HasKey`, `FileHasKey` | tell whether such lines, or a file, hold a key |
| `SaveKeyLines` | writes such lines back as a settings file |
| `WriteSettings` | writes the file, in the order below |

What `WriteSettings` writes, in this order:

1. The six keys of `IsSetupKey`, with the values of the wizard: [`savesDir`](../technical/configuration.md#savesdir), [`language`](../technical/configuration.md#language), [`itemLanguage`](../technical/configuration.md#itemlanguage), [`scanIntervalMinutes`](../technical/configuration.md#scanintervalminutes), [`liveScanSeconds`](../technical/configuration.md#livescanseconds), [`muleRegex`](../technical/configuration.md#muleregex).
2. Every other line of the existing file, as it is. The keys of the game mode are among them when the file holds them.
3. Each key of the game mode the existing file does not hold, [`gameKind`](../technical/configuration.md#gamekind) then [`hardcore`](../technical/configuration.md#hardcore), with the values of the [Game mode page](#game-mode-page).

The keys of the game mode are not in `IsSetupKey`. A key of that list is dropped from the kept lines and written again at every installation.

## Signing and updates

- The executables and the installer are not signed: Windows SmartScreen shows a warning at the first launch.
- Automatic updates are a long-term idea, with a Tauri desktop client (Backlog task TASK-41).
