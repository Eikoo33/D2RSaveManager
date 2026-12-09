# Windows setup and service

[← Index](../../llm.md)

The `D2RSaveManager-setup-<version>.exe` setup installs the application on Windows and runs it as a service, with no Java or Node to install. It is built under WSL by `installer/windows/build.sh` (or under Git Bash on Windows, as the GitHub release does: see [development.md](../development/development.md#ci-and-release-github-actions)), from the Inno Setup script `installer/windows/D2RSaveManager.iss`.

## What is installed

| Location | Content |
|---|---|
| `{app}` (default `C:\Program Files\D2R Save Manager`) | `runtime\` (Java 27 reduced by jlink), `app\d2r-save-manager.jar`, `web\` (compiled front end), `git\` (MinGit, see below), `D2RSaveManagerService.exe` (WinSW 2.12) and its configuration `D2RSaveManagerService.xml` (including `D2R_GIT={app}\git\cmd\git.exe`) |
| `C:\ProgramData\D2RSaveManager` | `settings.json`, `parse-cache.bin`, `db\` (default H2 database), `logs\` (service logs, 10 MB × 5) |
| Start menu | shortcut `D2R Save Manager.url` to `http://127.0.0.1:<port>/`, and "Désinstaller D2R Save Manager" (`{uninstallexe}`) |

The `D2RSaveManager` service runs under the system account (LocalSystem), with delayed automatic start, and restarts after a crash. The backend itself serves the compiled front end (`SPRING_WEB_RESOURCES_STATIC_LOCATIONS=file:{app}/web/`). There is therefore only one port, and it only listens on `127.0.0.1`.

## Settings pages

| Page | Settings | Destination |
|---|---|---|
| Installation folder | `{app}` | standard Inno Setup page |
| Application | saves folder (default `%USERPROFILE%\Saved Games\Diablo II Resurrected`), port (8080) | `settings.json` (`savesDir`), `PORT` variable |
| Languages | interface, items (en / fr) | `settings.json` |
| Scans and mules | interval (0–1440 min), live scan (0–3600 s), mule pattern | `settings.json` (`liveScanSeconds` included), `D2R_LIVE_SCAN_SECONDS` variable |
| Database | embedded H2 (file path, H2 console) or PostgreSQL, MySQL / MariaDB, SQL Server (server, port, database, user, password) | `D2R_DB_URL`, `D2R_DB_USER`, `D2R_DB_PASSWORD`, `D2R_H2_CONSOLE` variables |

JDBC URLs built: `jdbc:h2:file:<path>`, `jdbc:postgresql://host:port/database`, `jdbc:mariadb://host:port/database` (MySQL too), `jdbc:sqlserver://host:port;databaseName=database;encrypt=true;trustServerCertificate=true`. The three drivers are included in the jar. Databases other than H2 have not been tested.

Rules:
- **System account.** The saves folder cannot be detected: the service's profile is not the player's. The setup therefore writes it to `settings.json`.
- **Rewriting `settings.json`.** On each installation, the setup rewrites the keys it sets (`savesDir`, `language`, `itemLanguage`, `scanIntervalMinutes`, `liveScanSeconds`, `muleRegex`): a value changed in the interface is replaced by the setup's. The other keys of the existing file, such as the backup settings (`backup…`), are kept as they are (`WriteSettings`, `IsSetupKey`). The re-reading is done line by line: it relies on the format written by the application, one key per line and in ASCII (accents escaped), because `LoadStringsFromFile` reads a file without a BOM as ANSI.
- **Backup of the saves.** The setup does not configure it: it is set in the "Backups" tab. The service runs under the system account, which does not see the network drives mounted by the user: choose a local folder (or a UNC path accessible to the machine account). The git option of that tab uses the MinGit installed with the application, under the system account: see [Commit / push of the saves](#commit--push-of-the-saves-git) (fallback identity, `safe.directory`, SSH key to fill in for the push). An error is shown in the history.
- **Pre-filled values.** They come from the previous installation (`SetPreviousData`, in the registry uninstall key), except the database password, which is never remembered.
- **Database password.** It is in clear text in `D2RSaveManagerService.xml`. The rights on this file are restricted to the system and the administrators (`icacls`).
- **Update.** The installer stops the service before replacing the files. Then it creates the service (`install`) or updates its configuration (`refresh`), starts it, then waits up to 2 minutes for `/api/status` to respond.
- **Uninstallation.** It is launched from the Start menu shortcut or from Windows' "Installed apps". The service is stopped then deleted, as are the files of `{app}` and the shortcuts. The setup asks whether `C:\ProgramData\D2RSaveManager` should also be deleted (not by default).

## Commit / push of the saves (git)

The service runs under the system account (LocalSystem). For the commit / push of the saves folder to work without installing anything:
- the setup embeds **MinGit** in `{app}\git` and the service's `D2R_GIT` variable points to its `git.exe` (a git from the `PATH` is no longer needed);
- the application passes `-c safe.directory=*` to git (the saves folder belongs to the user, not to the system account: git would refuse it, "dubious ownership") and `-c core.autocrlf=false` (MinGit's system configuration enables `autocrlf`);
- the system account has no git identity: without a `user.email` configured in the repository, the commit is signed "D2R Save Manager";
- the system account does not have the user's SSH keys: to push to an SSH repository (`git@github.com:…`), fill in the **SSH key** in the Backups tab (path of a private key **without a passphrase**, for example `C:\Users\<you>\.ssh\id_ed25519`). MinGit's `ssh.exe` uses it; the server fingerprint is accepted on the first connection and kept in `known_hosts` of the data folder.

## Silent installation

```
D2RSaveManager-setup-0.17.0.exe /VERYSILENT /SUPPRESSMSGBOXES /SAVESDIR="D:\Saves" /PORT=8090
```

Parameters, all optional: `/SAVESDIR=`, `/PORT=`, `/LANGUAGE=en|fr`, `/ITEMLANGUAGE=en|fr`, `/SCANINTERVAL=`, `/LIVESCAN=`, `/MULEREGEX=`, `/DBTYPE=h2|postgresql|mariadb|sqlserver`, `/H2PATH=`, `/DBHOST=`, `/DBPORT=`, `/DBNAME=`, `/DBUSER=`, `/DBPASSWORD=`, `/H2CONSOLE=0|1`. They are read by hand (`CmdParam`), because Inno's `{param:…}` constant does not tolerate `|` or `}` in the value. The standard Inno Setup parameters also apply (`/DIR=`, `/LOG=`…).

## Building the setup

```bash
installer/windows/build.sh                 # installer/dist/D2RSaveManager-setup-<version>.exe
SKIP_BUILD=1 installer/windows/build.sh    # without recompiling the jar or the front end
```

Prerequisites:
- **Inno Setup 6.** `ISCC.exe` is searched for in `C:\Users\*\AppData\Local\Programs\Inno Setup 6`, then in `Program Files`, or given by the `ISCC` variable.
- **Local tools.** The JDK of the pom's version (`java.version`, `jdk-27.*`), Maven and Node from `~/.local/opt`, as for `start.sh`.

Steps:
1. **Compilation.** `mvn package` and `npm run build`.
2. **Windows Java.** Since Java 24 (JEP 493), the Temurin JDKs no longer have `jmods`, and the Linux jlink can no longer produce a Windows runtime. The script therefore downloads the full Windows Temurin JDK once, **of the exact same version** as the local JDK, into `installer/.cache/jdk-win-<version>/`. It then runs its `jlink.exe` through WSL: this one starts from the runtime image of its own JDK (no `--module-path`), with Windows paths (`wslpath -w`). The extracted `.exe` files are made executable (`chmod +x`), otherwise WSL refuses to run them. The list of modules is in the script's `MODULES` variable. Under Git Bash (native Windows, CI), the local JDK is already a Windows JDK: its `jlink.exe` is used directly, paths go through `cygpath -w`, and `MSYS_NO_PATHCONV=1`, set on the ISCC call only, stops Git Bash from converting its `/Q`, `/D…` options into paths (exported for the whole script, it breaks Maven's launcher: "Could not find or load main class …Launcher").
3. **WinSW.** `WinSW-x64.exe` v2.12.0 is downloaded into `installer/.cache/`, then copied under the name `D2RSaveManagerService.exe`.
4. **MinGit.** `MinGit-<version>-64-bit.zip` (portable Git for Windows, made to be embedded: `cmd\git.exe`, `usr\bin\ssh.exe`, `sh`) is downloaded into `installer/.cache/`, checked against its SHA-256 sum (the script's `MINGIT_VERSION`, `MINGIT_URL`, `MINGIT_SHA256` variables, to be changed together, from the official release notes), then extracted into `stage/git` (python under WSL, `Expand-Archive` under Git Bash). It adds about 50 MB to the setup.
5. **Staging.** The files to install are gathered in `installer/build/stage/`.
6. **Setup compilation.** `ISCC.exe` receives `AppVersion` (the version of `pom.xml`), `StageDir` and `OutputDir`. The paths are converted by `wslpath -w`.

`installer/.cache/`, `installer/build/` and `installer/dist/` are ignored by git.

## Testing without installing

The prepared Windows runtime can be run from WSL, on a copy of the saves and another port. It must be done from a Windows folder, for example `%TEMP%`. Environment variables go through `WSLENV`. From WSL, `curl` does not reach Windows' `127.0.0.1`: use `/mnt/c/Windows/System32/curl.exe`.
