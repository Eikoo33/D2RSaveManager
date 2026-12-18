# Windows delivery: executables, launch at logon, installer

[← Index](../../llm.md)

The application is delivered for Windows only.

- The backend is a native Rust executable, with no runtime to install.
- It serves the compiled Vue front end itself, on a single port that only listens on `127.0.0.1`.

> **State (2026-12-10)**: the executables, the single instance, the clean stop, the notification-area icon and the installer of the Rust binary are delivered. `release.yml` builds that installer, published since version 1.0 (`D2RSaveManager-setup-1.0.0.exe`).

## Executables

The crate `d2r-server` builds two executables with the same code, `startup::launch`, which runs the backend until it stops:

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

It replaces the former Windows service.

- The program runs with the user's account. Their SSH keys, their git configuration, their "Saved Games" folder and their network drives are therefore available without any particular setting.
- It stops when the session closes.

### Single instance

- One backend per data folder, held by a lock on `d2r-save-manager.lock`.
- A second launch opens the interface of the running one in the browser and ends (see [configuration.md](../technical/configuration.md#single-instance)).

### Clean stop

| Event | What happens |
|---|---|
| Ctrl+C, Ctrl+Break, the console closing, Quit in the icon menu | the server waits for the requests in progress, a scan or a backup in progress ends, then the lock is released |
| the console closes | Windows kills the process about 5 s after |
| the session closes | Windows kills the backend without notice |

- The session end is not captured, to keep `unsafe_code` forbidden.
- Then each file stays consistent (temporary file then rename), but a backup in progress may stay partial and a git `index.lock` may remain.

### `--quit`

Accepted by either executable. It asks the instance running on the same data folder to stop cleanly.

1. It sends the request through a Windows named pipe, `\\.\pipe\d2r-save-manager-<FNV-1a hash of the canonical data folder>`. The instance creates this pipe once it holds the lock.
2. The instance logs `Stopping: asked by --quit`.
3. `--quit` waits until the instance has released its lock, for at most 10 s.

| Exit code | When |
|---|---|
| 0 | the instance stopped, or none was running |
| 1 | it still runs after 10 s, or the request failed |

- A pipe and not an HTTP route, because any web page could call an HTTP route.
- `--quit` starts no server, scan or backup, and writes its logs to the console only.
- A second `--quit` sent at the same time waits for the stop already asked.
- If the pipe cannot be created, the instance logs it and keeps serving.
- The installer uses it before an update or an uninstallation.

### Icon of the executables

Both executables carry the project icon, shown by the Explorer and the Task Manager. It is `crates/d2r-server/icons/d2r-save-manager.ico`, embedded by `build.rs` and `resources.rc` through `embed-resource`.

### `--open`

Accepted by either executable.

- Once the server listens, the interface is opened in the default browser.
- Without it (launch at logon), nothing is opened.
- If an instance already runs on the data folder, the second launch opens its interface once, with or without `--open`.
- Used by the Start menu shortcut and at the end of the installation.

### Notification-area icon

- Its menu: open the interface, back up now, rescan, status (game running, last backup), quit.
- The menu is in the interface language.
- Setting `d2r.tray`: see [configuration.md](../technical/configuration.md#notification-area-icon).

## Commit / push of the saves (git)

The backend runs git with the user's account: the user's identity, configuration and SSH keys apply.

- Every git process is detached from the console: it does not receive the console's stop events.
- Every call receives `-c safe.directory=*` and `-c core.autocrlf=false`: the save files are never transformed.
- Without a `user.email` in the repository, the commit is signed "D2R Save Manager".
- **ssh without a key set**: when neither an SSH key nor an ssh command chosen by the user (`core.sshCommand`, `GIT_SSH_COMMAND`) is set, the push runs ssh in `BatchMode=yes`. A passphrase or an unknown host key then makes it fail at once, instead of waiting for the time limit.
- **SSH key**: one can still be set in the Backups tab, as the path of a private key without a passphrase. The server fingerprint is then accepted on the first connection and kept in `known_hosts` of the data folder.

Details: [business-rules.md](../functional/business-rules.md).

### Which git

- `d2r.git` / `D2R_GIT` chooses the git executable. By default, `git` from the `PATH`.
- The installer no longer embeds git. The setups up to 1.2 embedded MinGit.
- The commit / push needs Git for Windows installed on the computer. An information page of the installer says so.

## Installer

The Inno Setup script `installer/windows/D2RSaveManager.iss` is built by `installer/windows/build.sh` into `installer/dist/D2RSaveManager-setup-<version>.exe`. The version is the `version` of `[workspace.package]` in `backend/Cargo.toml`.

### Installation per user

- **Without administrator rights** (`PrivilegesRequired=lowest`).
- Folder: `%LOCALAPPDATA%\Programs\D2R Save Manager`.
- Start menu of the user.
- Its own `AppId`, distinct from the former backend's.

### What is installed

- only **`d2r-save-manager.exe`** (no console);
- `web/`, the compiled front end;
- the licences:
  - `LICENSE` of the project;
  - the `LICENSE-*.txt` of the game data;
  - `THIRD-PARTY-LICENSES.html`, the notice of the embedded crates, generated at build time by `cargo about` from `backend/about.toml` and `backend/about.hbs` (not versioned).

### Launch at logon and shortcut

- **Launch at logon**: value `D2RSaveManager` of the `Run` key of `HKCU`. It runs `"{app}\d2r-save-manager.exe"` with:
  - the port (`--d2r.port`);
  - the front-end folder (`--d2r.web-dir`), written with `/`, so that no `\` precedes a closing quote;
  - no `--d2r.git`: the application uses `git` from the `PATH`;
  - no `--open`: it is silent.
- **Start menu shortcut**, and the "Launch D2R Save Manager now" box at the end of the installation: the same command with `--open`. If the application already runs, its interface opens.
- The icons of the shortcut and of the uninstallation are those of the exe. `installer/windows/d2r-save-manager.ico` is only the icon of the setup itself.

### Update and uninstallation

The procedure `StopRunning` of the script stops the running application:

1. `"{app}\d2r-save-manager.exe" --quit` first: clean stop, at most 10 s.
2. Then a forced stop of the `d2r-save-manager` / `d2r-server` processes whose path starts with `{app}\` only, never a development build.

This also covers a version without `--quit`.

### No embedded git

- The setups up to 1.2 installed MinGit in `{app}\git`. The setup no longer does.
- It deletes that folder when it updates such an installation (`[InstallDelete]`).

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
| `DeleteOldDir` | deletes the old folder |

Whenever a previous installation exists, in the chosen folder or in another one, it goes as follows:

```mermaid
flowchart TD
    S[Wizard starts:<br/>GetPreviousData reads the settings] --> N[Next on the folder page]
    N --> Q{Silent installation?}
    Q -- no --> C[ConfirmPrevious:<br/>OK / Cancel]
    C -- Cancel --> X[Setup ends,<br/>nothing touched]
    C -- OK --> G
    Q -- yes --> G[OldDirDeletable checked<br/>if another folder]
    G --> U[PrepareToInstall:<br/>silent uninstallation]
    U -- fails --> F[Setup stops with a message]
    U -- succeeds --> D[Another folder: DeleteOldDir,<br/>if the guard allowed it]
    D --> I[Install, settings written again]
```

1. **Settings read**: the settings of the previous installation (`GetPreviousData`) are read when the wizard starts, before the uninstallation removes the key. They are written again afterwards.
2. **Warning before any action**: on Next of the folder page, a confirmation (`ConfirmPrevious`):
   - names the installed version, its folder and the new version: `PreviousSame`, or `PreviousElsewhere` with the new folder and the deletion of the old one;
   - uses a message without the version when `DisplayVersion` is missing;
   - says that the user's data and preferences (settings, histories, logs) are kept;
   - has the buttons OK and Cancel. OK goes on. Cancel ends the setup at once without touching anything (`WizardForm.Close`). The flag `CancelledByUser` then makes `CancelButtonClick` skip Inno's "Exit Setup?" confirmation;
   - offers no way back to the folder page;
   - is not asked in a silent installation.
3. **Uninstallation**: `PrepareToInstall` runs that uninstaller silently (`/VERYSILENT /SUPPRESSMSGBOXES /NORESTART`) before installing, in both cases:
   - the previous backend is stopped;
   - its files, Run value and shortcuts are removed, then written again by the setup;
   - the data folder is kept. The uninstaller only asks about it when not silent.

   If that uninstallation fails, the setup stops with a message asking to uninstall the previous version from the Windows settings.
4. **Old folder** (another folder only): it is then deleted by `DeleteOldDir`.
   - `DelTree`, up to 10 attempts half a second apart, as the uninstaller removes its own executable after it ends.
   - A failure is not an error.
   - Only if the guard `OldDirDeletable`, checked before the uninstallation, allows it:
     - the folder holds `d2r-save-manager.exe`;
     - it is not a drive root, nor `\\server\share`;
     - it contains neither the user profile, nor the data folder, nor the chosen folder.

   A wrong `InstallLocation` therefore never deletes anything.

Without uninstall key, a folder still holding files gets the usual update (`StopRunning`).

### Option pages

1. Saves folder and port.
2. Languages.
3. Scans and mules.
4. An information page **Git**:
   - the commit / push of the saves after a backup needs Git for Windows installed (`git` on the `PATH`, download page `https://git-scm.com/download/win`);
   - every other feature works without it;
   - shown on every interactive installation, without detecting git. The application says so in its Backups tab when git is missing.

Silent parameters:

| Parameter | Setting |
|---|---|
| `/SAVESDIR` | saves folder |
| `/PORT` | port |
| `/LANGUAGE` | interface language |
| `/ITEMLANGUAGE` | item language |
| `/SCANINTERVAL` | `scanIntervalMinutes`: minutes between two periodic scans |
| `/LIVESCAN` | `liveScanSeconds`: seconds between two checks of the saves while D2R runs |
| `/MULEREGEX` | mule pattern |

### Data folder

- It is the backend's default: `%USERPROFILE%\.d2r-save-manager`.
- The uninstaller asks whether to delete it, "No" by default.
- The question names what it holds: settings, histories, logs, favourite lists and the characters set aside by a restore (`RG-RST-04`).

### Former backend

An earlier installation of the former backend (Windows service) is ignored entirely: no detection, no removal of its service, no carrying over of its settings.

### Icon of the setup

`installer/windows/make_icon.py` (Python standard library and headless Edge, from WSL):

1. renders `frontend/public/favicon.svg` into a multi-size `.ico`;
2. writes **both** copies, `installer/windows/d2r-save-manager.ico` and `backend/crates/d2r-server/icons/d2r-save-manager.ico`.

`build.sh` stops if `cmp` finds them different.

### Release

`.github/workflows/release.yml` runs on the push of a tag `X.Y`.

1. The tag must match `X.Y.0` of `backend/Cargo.toml`, and its commit must be on `main`: a release is always made from `main`.
2. It reruns the CI, without the full mutation run for now (`mutations: false`).
3. It builds the setup on `windows-latest`: toolchain of `rust-toolchain.toml`, `cargo-about` 0.9.3, Node 22, Inno Setup.
4. It publishes the release.

Its first run, for version 1.0 on 2026-12-10, checked the parts that only a real tag can check:

- rc.exe found by `embed-resource`;
- Inno Setup on the runner;
- the publication.

The procedure is in [release.md](../development/release.md).

### `settings.json`

The installer rewrites the keys of `settings.json` it sets and keeps the others. It re-reads the file line by line, which relies on the format written by the backend: one key per line, non-ASCII escaped (see [configuration.md](../technical/configuration.md)).

## Signing and updates

- The executables and the installer are not signed: Windows SmartScreen shows a warning at the first launch.
- Automatic updates are a long-term idea, with a Tauri desktop client (Backlog task TASK-41).
