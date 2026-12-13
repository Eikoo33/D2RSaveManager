# Windows delivery: executables, launch at logon, installer

[← Index](../../llm.md)

The application is delivered for Windows only. The backend is a native Rust executable, with no runtime to install; it serves the compiled Vue front end itself, on a single port that only listens on `127.0.0.1`.

> **State (2026-12-10)**: the executables, the single instance, the clean stop, the notification-area icon and the installer of the Rust binary are delivered; `release.yml` builds that installer, published since version 1.0 (`D2RSaveManager-setup-1.0.0.exe`).

## Executables

The crate `d2r-server` builds two executables with the same code (`startup::launch`):

| Executable | Subsystem | Use |
|---|---|---|
| `d2r-server.exe` | console | development, tests, `cargo xtask measure` and `cargo xtask compare`: logs in the console, Ctrl+C stops it |
| `d2r-save-manager.exe` | `windows` (no console) | launch at logon by the installer: started from a terminal, it gives the prompt back at once, shows its logs only if its output is redirected (they are always in `logs/d2r-save-manager.log` of the data folder) and ignores Ctrl+C; it stops with Quit in the menu of its icon, or `taskkill` |

A test reads the subsystem in the PE header of each executable (`crates/d2r-server/tests/startup.rs`).

## Life cycle

- **Launch at logon** (instead of the former Windows service): the program runs with the user's account, so their SSH keys, their git configuration, their "Saved Games" folder and their network drives are available without any particular setting. It stops when the session closes.
- **Single instance**: one backend per data folder (lock on `d2r-save-manager.lock`); a second launch opens the interface of the running one in the browser and ends (see [configuration.md](../technical/configuration.md#single-instance)).
- **Clean stop**: Ctrl+C, Ctrl+Break, the console closing, Quit in the icon menu: the server waits for the requests in progress, a scan or a backup in progress ends, then the lock is released. Windows kills the process about 5 s after its console closes; when the session closes, Windows kills the backend without notice (session end not captured, user decision 2026-12-10, to keep `unsafe_code` forbidden): each file stays consistent (temporary file then rename), but a backup in progress may stay partial and a git `index.lock` may remain.
- **`--quit`** (either executable): asks the instance running on the same data folder to stop cleanly, then waits until it has released its lock, for at most 10 s; exit code 0 if it stopped or if none was running, 1 if it still runs after 10 s or if the request failed. It starts no server, scan or backup and writes its logs to the console only. The request goes through a Windows named pipe, `\\.\pipe\d2r-save-manager-<FNV-1a hash of the canonical data folder>`, created by the instance once it holds the lock (user decision, 2026-12-10: a pipe and not an HTTP route, which any web page could call); the instance logs `Stopping: asked by --quit`. A second `--quit` sent at the same time waits for the stop already asked. If the pipe cannot be created, the instance logs it and keeps serving. Used by the installer before an update or an uninstallation.
- **Icon**: both executables carry the project icon (`crates/d2r-server/icons/d2r-save-manager.ico`, embedded by `build.rs` and `resources.rc` through `embed-resource`), shown by the Explorer and the Task Manager.
- **`--open`** (either executable): once the server listens, the interface is opened in the default browser; without it (launch at logon) nothing is opened. If an instance already runs on the data folder, the second launch opens its interface once, with or without `--open`. Used by the Start menu shortcut and at the end of the installation.
- **Notification-area icon**: open the interface, back up now, rescan, status (game running, last backup), quit; menu in the interface language (`d2r.tray`, see [configuration.md](../technical/configuration.md#notification-area-icon)).

## Commit / push of the saves (git)

The backend runs git with the user's account: the user's identity, configuration and SSH keys apply. Every git process is detached from the console (it does not receive the console's stop events). Every call receives `-c safe.directory=*` and `-c core.autocrlf=false` (the save files are never transformed). Without a `user.email` in the repository, the commit is signed "D2R Save Manager". Without an SSH key set and without an ssh command chosen by the user (`core.sshCommand`, `GIT_SSH_COMMAND`), the push runs ssh in `BatchMode=yes`: a passphrase or an unknown host key makes it fail at once instead of waiting for the time limit. An **SSH key** can still be set in the Backups tab (path of a private key without a passphrase); the server fingerprint is then accepted on the first connection and kept in `known_hosts` of the data folder. Details: [business-rules.md](../functional/business-rules.md).

`d2r.git` / `D2R_GIT` chooses the git executable; by default, `git` from the `PATH`. The installer no longer embeds git (user decision, 2026-12-13; the setups up to 1.2 embedded MinGit): the commit / push needs Git for Windows installed on the computer, which an information page of the installer says.

## Installer

Inno Setup script `installer/windows/D2RSaveManager.iss`, built by `installer/windows/build.sh` into `installer/dist/D2RSaveManager-setup-<version>.exe` (version = `version` of `[workspace.package]` in `backend/Cargo.toml`). User decisions of 2026-12-10:
- installation **per user, without administrator rights** (`PrivilegesRequired=lowest`): `%LOCALAPPDATA%\Programs\D2R Save Manager`, Start menu of the user; its own `AppId`, distinct from the former backend's;
- only **`d2r-save-manager.exe`** (no console) is installed, with `web/` (the compiled front end) and the licences: `LICENSE` of the project, the `LICENSE-*.txt` of the game data, and `THIRD-PARTY-LICENSES.html`, the notice of the embedded crates generated at build time by `cargo about` from `backend/about.toml` and `backend/about.hbs` (not versioned);
- **launch at logon**: value `D2RSaveManager` of the `Run` key of `HKCU`, running `"{app}\d2r-save-manager.exe"` with the port (`--d2r.port`), and the front-end folder (`--d2r.web-dir`, written with `/`, so that no `\` precedes a closing quote); no `--d2r.git`: the application uses `git` from the `PATH`; silent (no `--open`);
- **Start menu shortcut** and the "Launch D2R Save Manager now" box at the end of the installation: the same command with `--open` (if the application already runs, its interface opens);
- the icons of the shortcut and of the uninstallation are those of the exe; `installer/windows/d2r-save-manager.ico` is only the icon of the setup itself;
- **update and uninstallation** (`StopRunning`): `"{app}\d2r-save-manager.exe" --quit` first (clean stop, at most 10 s), then a forced stop of the `d2r-save-manager` / `d2r-server` processes whose path starts with `{app}\` only (never a development build); this also covers a version without `--quit`;
- **no embedded git** (user decision, 2026-12-13): the setups up to 1.2 installed MinGit in `{app}\git`; the setup no longer does, and deletes that folder when it updates such an installation (`[InstallDelete]`);
- **installation folder page** (user's request, 2026-12-13): Inno Setup's "Select Destination Location" page is shown on every installation, updates included (`DisableDirPage=no`); it proposes the folder of the previous installation, otherwise the default one;
- **previous installation in another folder** (user's request, 2026-12-13): the setup reads the folder and the uninstaller of the previous installation from its own uninstall key (`HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\{AppId}_is1`, values `InstallLocation` and `UninstallString`); if the chosen folder is different (compared case-insensitively, without trailing `\`), the folder page asks for a confirmation when Next is clicked (both folders named, data kept; "No" stays on the page; user's request, 2026-12-13; no question in a silent installation), then the setup runs that uninstaller silently (`/VERYSILENT /SUPPRESSMSGBOXES /NORESTART`) before installing: the previous backend is stopped, its files, Run value and shortcuts are removed (then written again by the setup), and the data folder is kept (the uninstaller only asks about it when not silent). If that uninstallation fails, the setup stops with a message asking to uninstall the previous version from the Windows settings. Same folder: the usual update (`StopRunning`);
- option pages: saves folder and port, languages, scans and mules; then an information page **Git**: the commit / push of the saves after a backup needs Git for Windows installed (`git` on the `PATH`, download page `https://git-scm.com/download/win`), every other feature works without it; shown on every interactive installation, without detecting git (the application says so in its Backups tab when git is missing); silent parameters `/SAVESDIR /PORT /LANGUAGE /ITEMLANGUAGE /SCANINTERVAL /LIVESCAN /MULEREGEX`; the data folder is the backend's default (`%USERPROFILE%\.d2r-save-manager`), and the uninstaller asks whether to delete it ("No" by default);
- an earlier installation of the former backend (Windows service) is ignored entirely: no detection, no removal of its service, no carrying over of its settings.

**Icon**: `installer/windows/make_icon.py` (Python standard library and headless Edge, from WSL) renders `frontend/public/favicon.svg` into a multi-size `.ico` and writes **both** copies, `installer/windows/d2r-save-manager.ico` and `backend/crates/d2r-server/icons/d2r-save-manager.ico`; `build.sh` stops if `cmp` finds them different.

**Release**: `.github/workflows/release.yml`, on the push of a tag `X.Y` (it must match `X.Y.0` of `backend/Cargo.toml`, and its commit must be on `main`: a release is always made from `main`), reruns the CI (without the full mutation run for now: `mutations: false`, user decision of 2026-12-10), then builds the setup on `windows-latest` (toolchain of `rust-toolchain.toml`, `cargo-about` 0.9.3, Node 22, Inno Setup) and publishes the release. Its first run, for version 1.0 on 2026-12-10, checked the parts that only a real tag can check: rc.exe found by `embed-resource`, Inno Setup on the runner and the publication. The procedure is in [release.md](../development/release.md).

The installer rewrites the keys of `settings.json` it sets and keeps the others: it re-reads the file line by line, which relies on the format written by the backend (one key per line, non-ASCII escaped; see [configuration.md](../technical/configuration.md)).

## Signing and updates

The executables and the installer are not signed (decision of the migration): Windows SmartScreen shows a warning at the first launch. Automatic updates are a long-term idea, with a Tauri desktop client ([roadmap](../functional/roadmap.md#long-term-not-decided)).
