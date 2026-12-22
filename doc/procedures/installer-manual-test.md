# Manual test of the Windows installer

[← Index](../../llm.md)

This procedure checks the Windows setup by hand. The script of the setup is `installer/windows/D2RSaveManager.iss`. It has no automated test. Follow this procedure after every change of that script, and before a release that changes it.

What the installer does is in [windows-installer.md](../installation/windows-installer.md). What the user sees is in the [functional specification](../functional/functional-specification.md):

- [`EF-INS-01`](../functional/functional-specification.md#ef-ins-01) to [`EF-INS-04`](../functional/functional-specification.md#ef-ins-04) and [`RG-INS-01`](../functional/functional-specification.md#rg-ins-01) to [`RG-INS-03`](../functional/functional-specification.md#rg-ins-03): installation and data folder;
- [`EF-INS-05`](../functional/functional-specification.md#ef-ins-05): game mode;
- [`ENF-05`](../functional/functional-specification.md#enf-05): operation.

Each case below names the requirement it checks.

## Contents

- [Rules](#rules)
- [Prerequisites](#prerequisites)
- [How to observe](#how-to-observe)
- [Part 1: installation and options](#part-1-installation-and-options)
- [Part 2: data folder](#part-2-data-folder)
- [Part 3: silent installation](#part-3-silent-installation)
- [Part 4: uninstallation](#part-4-uninstallation)
- [Part 5: updates and unusual layouts](#part-5-updates-and-unusual-layouts)
- [Part 6: game mode](#part-6-game-mode)
- [Checklist](#checklist)

## Rules

- **Never on the real account of the user.** The setup installs the real application, launched at logon, and the cases below move and delete data folders. Use a Windows account made for the test, or a virtual machine.
- **Never on the real saves.** The saves folder typed in the setup is a copy of saves, or an empty folder.
- A case that fails is a bug of the script: note the case, what was expected and what happened.

## Prerequisites

1. A Windows test account, without D2R Save Manager installed and without the user variable `D2R_SETTINGS_FILE`.
2. The setup to test, built by `installer/windows/build.sh`: `installer/dist/D2RSaveManager-setup-<version>.exe`. Copy it to the test account.
3. For the update cases, the setup of an earlier version: the last release, and a release up to 1.5, which does not know the data folder page.
4. A folder of saves for the test: a copy of saves, or an empty folder.
5. A second drive or a second folder tree to hold the data folders of the cases. They are written `D:\…` below; any writable location does.

Between two cases, go back to the state the case asks for. "Clean state" means:

1. the application is uninstalled;
2. the user variable `D2R_SETTINGS_FILE` does not exist;
3. the data folders of the previous cases are deleted, `%USERPROFILE%\.d2r-save-manager` included.

## How to observe

| What to check | How |
|---|---|
| the user variable `D2R_SETTINGS_FILE` | `reg query HKCU\Environment /v D2R_SETTINGS_FILE` in a command prompt. "Unable to find" means it does not exist. Its value is the path of `settings.json`. The folder of that file is the data folder |
| the data folder the application runs on | the line `Data folder: <folder>` written at each start in the log |
| the log | `logs\d2r-save-manager.log` of the data folder |
| a clean stop asked by the setup or the uninstaller | the line `Stopping: asked by --quit` in the log |
| the running instance | the file `d2r-save-manager.lock` of the data folder cannot be deleted while it runs. Its icon is in the notification area |
| the launch at logon | `reg query HKCU\Software\Microsoft\Windows\CurrentVersion\Run /v D2RSaveManager` |
| the settings | `settings.json` of the data folder, one key per line |
| to remove the variable by hand | `reg delete HKCU\Environment /v D2R_SETTINGS_FILE /f`, then close and open the session |

To fill a data folder with content worth moving:

1. start the application and let it scan;
2. create a favourite list;
3. put an item in the move buffer;
4. enable the automatic backup in the settings. Its key of `settings.json` is one that the setup does not set.

## Part 1: installation and options

These cases check what the setup did before the data folder page existed. Start each from the clean state unless said otherwise.

### Case 1.1: pages of the wizard (`ENF-05`)

**Steps**

1. Run the setup and go through the pages with Next, without installing.

**Expected**

1. The pages come in this order: installation folder, saves folder and port, data folder, languages, game mode, scans and mules, Git, ready to install.
2. The installation folder proposed is `%LOCALAPPDATA%\Programs\D2R Save Manager`.
3. No administrator right is asked.
4. The texts are in the language of Windows when it is French, in English otherwise.

### Case 1.2: refused values of the option pages (`ENF-05`)

Each value is refused on Next with its message, and the wizard stays on the page.

| # | Page | Value typed | Expected message |
|---|---|---|---|
| a | saves folder and port | port `0`, `70000`, `abc` or empty | "The port must be a number between 1 and 65535." |
| b | scans and mules | interval `-1`, `1441` or `abc` | "The interval must be a number between 0 and 1440." |
| c | scans and mules | continuous scan `3601` or `abc` | "The continuous scan must be a number of seconds between 0 and 3600." |
| d | saves folder and port | a saves folder that does not exist | the question "This folder does not exist: … Continue anyway?". No stays on the page. Yes goes on |

### Case 1.3: installation with chosen options (`ENF-05`, `EF-INS-01`)

**Steps**

1. Run the setup. Type the test saves folder, the port `18080`, French for the interface, English for the items, an interval of `5`, a continuous scan of `3` and the mule pattern `^(Mule|Test)`.
2. Keep the data folder proposed.
3. Install, and leave "Start D2R Save Manager now" ticked.

**Expected**

1. The interface opens in the browser on `http://127.0.0.1:18080/`, in French.
2. `settings.json` holds [`savesDir`](../technical/configuration.md#savesdir), [`language`](../technical/configuration.md#language) = `fr`, [`itemLanguage`](../technical/configuration.md#itemlanguage) = `en`, [`scanIntervalMinutes`](../technical/configuration.md#scanintervalminutes) = `5`, [`liveScanSeconds`](../technical/configuration.md#livescanseconds) = `3` and [`muleRegex`](../technical/configuration.md#muleregex), with the values typed. It also holds the two keys of the game mode (see [Part 6](#part-6-game-mode)).
3. The Run value `D2RSaveManager` holds `--d2r.port=18080` and `--d2r.web-dir`, without `--open` and without `--d2r.settings-file`.
4. The Start menu has the shortcut of the application and the shortcut of its uninstallation.
5. The icon of the application is in the notification area.
6. The installation folder holds the licences: `LICENSE`, `THIRD-PARTY-LICENSES.html`, the `LICENSE-*.txt` of the game data, and `LICENSE-Cinzel.txt` and `LICENSE-SourceSans3.txt` for the two fonts of the interface.
7. The titles of the interface are in Cinzel and the texts in Source Sans 3. The Network tab of the browser tools shows the two font files loaded from `127.0.0.1` only.

### Case 1.4: launch at logon and shortcut (`ENF-05`, `EF-INS-01`)

Start from the end of case 1.3.

**Steps**

1. Click the Start menu shortcut while the application runs.
2. Close the Windows session and open it again. Do not start anything.
3. Click the Start menu shortcut.

**Expected**

1. Step 1: a browser tab opens on the running instance. No second instance starts.
2. Step 2: the application runs (icon in the notification area) and no browser tab opened.
3. Step 2: the last `Data folder:` line of the log names the data folder chosen in the setup.
4. Step 3: the interface opens.

### Case 1.5: update in the same installation folder (`ENF-05`)

Start with an earlier version installed and running, with the automatic backup enabled in its settings.

**Steps**

1. Run the setup to test. Keep the installation folder proposed and click Next.
2. Answer Cancel to the confirmation. Run the setup again, and answer OK.
3. Go through the pages and install.

**Expected**

1. The installation folder proposed is the one of the earlier version.
2. The confirmation names the installed version, its folder and the new version, and says that the data and preferences are kept.
3. Cancel ends the setup at once, without the "Exit Setup?" question. Nothing changes: the earlier version still runs.
4. The option pages are filled with the values of the earlier installation. The game mode page is not one of them: it follows [Part 6](#part-6-game-mode).
5. After the installation, `settings.json` still holds the keys the setup does not set (the backup keys).
6. The log holds `Stopping: asked by --quit` at the time of the update.
7. No question about deleting the data is asked during the update.

### Case 1.6: update to another installation folder (`ENF-05`)

Start with an earlier version installed.

**Steps**

1. Run the setup, type another installation folder, click Next and answer OK.
2. Install.

**Expected**

1. The confirmation says that the earlier version will be uninstalled and its folder deleted.
2. After the installation, the old installation folder no longer exists.
3. The application runs from the new folder. The Run value and the shortcut name that folder.
4. The data folder and its content are unchanged.

### Case 1.7: Git page (`ENF-05`)

**Steps**

1. Run the setup up to the Git page.

**Expected**

1. The page says that the commit and push of the saves need Git for Windows. It gives the download address of Git for Windows. It says that every other feature works without it.
2. The page is shown whether git is installed or not.

## Part 2: data folder

### Case 2.1: first installation, default folder (`EF-INS-01`)

Start from the clean state.

**Steps**

1. Run the setup and go to the data folder page.
2. Keep the folder proposed and install, with "Start D2R Save Manager now" ticked.
3. Click the Start menu shortcut.

**Expected**

1. The page proposes `%USERPROFILE%\.d2r-save-manager`.
2. The variable is `%USERPROFILE%\.d2r-save-manager\settings.json`, with `%USERPROFILE%` expanded.
3. `settings.json` is written there with the six keys the setup always writes, and the two keys of the game mode.
4. The application runs on that folder. It holds the lock there, and the log has the `Data folder:` line.
5. Step 3 opens the interface of the same instance.

### Case 2.2: first installation, another folder (`EF-INS-01`)

Start from the clean state. `D:\D2RData` does not exist.

**Steps**

1. Run the setup, type `D:\D2RData` on the data folder page, and install with "Start D2R Save Manager now" ticked.
2. Without closing the session, quit the application from its icon, then click the Start menu shortcut.
3. Close the session and open it again.

**Expected**

1. The folder is accepted and no question about a move is asked.
2. The variable is `D:\D2RData\settings.json`. The application writes in `D:\D2RData`.
3. `%USERPROFILE%\.d2r-save-manager` is not created, at any step.
4. Step 2: the application starts on `D:\D2RData` (`Data folder:` line). If it starts on the default folder, the shortcut did not see the variable.
5. Step 3: the application started at logon runs on `D:\D2RData`.

### Case 2.3: update, same data folder (`EF-INS-01`)

Start from the end of case 2.2. The application runs, and the automatic backup is enabled in its settings.

**Steps**

1. Run the setup, go through the pages without changing the data folder, and install.

**Expected**

1. The data folder page is shown, filled with `D:\D2RData`.
2. Next asks no question about a move.
3. The variable is unchanged.
4. `settings.json` still holds the keys the setup does not set.
5. The log holds `Stopping: asked by --quit`.

### Case 2.4: move accepted, no file of the same name (`EF-INS-02`, `RG-INS-02`)

Start with the application installed on `D:\D2RData`. That folder holds settings, histories, logs, a favourite list and a move buffer. `D:\New` does not exist, or is empty.

**Steps**

1. Run the setup, type `D:\New` on the data folder page and click Next.
2. Answer Yes, then install.

**Expected**

1. The question names both folders and offers Yes, No and Cancel.
2. No second question is asked.
3. `D:\New` holds `settings.json`, `history\`, `logs\`, `favourites\`, the `move-buffer-*.json` files and `set-aside\` when the old folder had one.
4. `D:\New` holds no file ending with `.d2r-move`. If it holds a `d2r-save-manager.lock`, that lock belongs to the instance started after the installation.
5. `D:\D2RData` no longer exists.
6. The variable is `D:\New\settings.json`.
7. The application starts on `D:\New` with its histories, its favourite list and its buffer.

### Case 2.5: move accepted, files of the same name (`EF-INS-02`, `RG-INS-02`)

Start with the application installed on `D:\D2RData`, as in case 2.4. Prepare `D:\Other` with:

- a `settings.json` with two keys:
  - one key that the old folder does not have;
  - one key that the old folder has, with another value;
- a file `history\scans.json`;
- a file `favourites\rotw\<list>.json`, with the name of a list of the old folder. `favourites\rotw\` holds the lists of Reign of the Warlock softcore.

Run the case twice, from the same start.

**Steps**

1. Run the setup, type `D:\Other`, click Next and answer Yes to the move.
2. Answer the second question: Yes for the run a, No for the run b.
3. Install.

**Expected, both runs**

1. The second question lists `history\scans.json` and `favourites\rotw\<list>.json`, and not `settings.json`.
2. In `settings.json` of `D:\Other`, the key both folders had keeps the value of the old folder. The key only the new folder had is still there.
3. `settings.json` is valid JSON. Each line but the last ends with a comma, and the closing `}` is there.
4. The files without a file of the same name are copied.
5. `D:\D2RData` no longer exists. The variable is `D:\Other\settings.json`.

| Run | Answer | Expected for the two listed files |
|---|---|---|
| a | Yes | they are those of the old folder |
| b | No | they are those `D:\Other` held before |

### Case 2.6: Cancel on the questions of the move (`EF-INS-02`, `RG-INS-02`)

Start as in case 2.5.

**Steps**

1. Type `D:\Other`, click Next, and answer Cancel to the first question.
2. Click Next again, answer Yes, then Cancel to the second question.
3. Cancel the setup.

**Expected**

1. Each Cancel goes back to the data folder page.
2. Both folders, the variable and the installed application are unchanged.

### Case 2.7: move refused (`EF-INS-02`)

Start with the application installed on `D:\D2RData`. `D:\New` does not exist.

**Steps**

1. Run the setup, type `D:\New`, click Next, answer No, and install.

**Expected**

1. `D:\D2RData` is unchanged, file by file.
2. The variable is `D:\New\settings.json`.
3. The application starts on `D:\New`, with the settings typed in the setup and none of the old data.

### Case 2.8: failed move (`RG-INS-03`)

Start with the application installed on `D:\D2RData`, holding a file `move-buffer-<mode>.json`. In `D:\New`, create a `settings.json`. Also create there a **folder** with the same name as that file. The file then cannot be put in its place.

**Steps**

1. Run the setup, type `D:\New`, click Next and answer Yes. No file of the same name is listed.
2. Install.

**Expected**

1. A message says that the data could not be moved. It names `D:\New`, the file involved and `D:\D2RData`.
2. The installation goes on to its end.
3. `D:\D2RData` holds everything it held.
4. `D:\New` holds no file ending with `.d2r-move`.
5. The variable is `D:\D2RData\settings.json`.
6. The application starts on `D:\D2RData`.

### Case 2.9: refused folders (`RG-INS-01`)

Start from any state. Type each folder on the data folder page. For a refused folder, Next shows the message followed by the folder, and the wizard stays on the page.

| # | Folder typed | Expected |
|---|---|---|
| a | `data` (no drive letter) | refused: not a full path. The message comes from the application, or from Inno Setup for an invalid path |
| b | the saves folder typed on the previous page, then a sub-folder of it | refused: "The data folder cannot be in the game save folder:" |
| c | `%USERPROFILE%\Saved Games\Diablo II Resurrected\x` typed in full, while another saves folder is typed on the previous page | refused, same message |
| d | the installation folder, then `<installation folder>\data` | refused: "The data folder cannot be in the installation folder:" |
| e | `C:\Windows\x`, then `Z:\x` on a drive that does not exist | refused: "This folder cannot be written to:". No folder `x` is left behind |
| f | an existing folder with files and no `settings.json`, such as `Documents` | refused: "This folder holds files but no settings.json…" |
| g | an existing empty folder, then a folder that holds a `settings.json` | accepted |
| h | `D:\`, then `D:/`, then `\\server\share` if a share is available. Each one may be empty or hold a `settings.json` | refused in every case: "The data folder cannot be the root of a drive or of a network share. Choose a sub-folder:". `D:\x` is accepted |

After the accepted folders of the row g, go Back or cancel the setup.

## Part 3: silent installation

Run the setup from a command prompt: `D2RSaveManager-setup-<version>.exe /VERYSILENT` followed by the parameters of the case. Wait for the process to end.

### Case 3.1: no parameter, a data folder in use (`EF-INS-03`)

Start with the application installed on `D:\D2RData`.

**Steps**

1. Run the setup with `/VERYSILENT`.

**Expected**

1. No window and no question.
2. The variable and `D:\D2RData` are unchanged, apart from the keys of the setup in `settings.json`.
3. Nothing is moved.

### Case 3.2: no parameter, first installation (`EF-INS-03`)

Start from the clean state.

**Steps**

1. Run the setup with `/VERYSILENT`.

**Expected**

1. The variable is `%USERPROFILE%\.d2r-save-manager\settings.json`, and `settings.json` is written there.

### Case 3.3: `/DATADIR` naming another folder than the one in use (`EF-INS-03`)

Start with the application installed on `D:\D2RData`. `D:\Silent` does not exist.

**Steps**

1. Run the setup with `/VERYSILENT /DATADIR=D:\Silent`.

**Expected**

1. The variable is `D:\Silent\settings.json`, and `settings.json` is written there.
2. `D:\D2RData` is unchanged, file by file: nothing is moved.

### Case 3.4: `/DATADIR` naming a refused folder (`EF-INS-03`, `RG-INS-01`)

Start with an earlier version installed on `D:\D2RData`. Run the case twice: with a folder inside the saves folder, then with `D:\`.

**Steps**

1. Run the setup with `/VERYSILENT /DATADIR=<refused folder>`.

**Expected**

1. The setup ends without installing.
2. The earlier version is still installed, and the variable is unchanged.

### Case 3.5: the other parameters (`ENF-05`)

Start from the clean state.

**Steps**

1. Run the setup with `/VERYSILENT /SAVESDIR=<test saves> /PORT=18081 /LANGUAGE=fr /ITEMLANGUAGE=fr /SCANINTERVAL=7 /LIVESCAN=4 "/MULEREGEX=^(Mule|Test)"`.

**Expected**

1. `settings.json` holds the six values given.
2. The Run value holds `--d2r.port=18081`.
3. The setup does not start the application.

## Part 4: uninstallation

### Case 4.1: interactive uninstallation (`EF-INS-04`)

Start with the application installed and running on `D:\D2RData`. Run the case twice.

**Steps**

1. Uninstall from the Start menu shortcut or from the installed apps of Windows.
2. Answer the question about the data: No for the run a, Yes for the run b.

**Expected, both runs**

1. The uninstaller asks the question before it removes the files of the application.
2. The question names `D:\D2RData`, not the default folder. Its default answer is No.
3. The log holds `Stopping: asked by --quit`. The application no longer runs.
4. The installation folder, the Run value and the shortcuts are removed.

| Run | Answer | Data folder | Variable |
|---|---|---|---|
| a | No | unchanged | still there, unchanged |
| b | Yes | deleted | removed |

### Case 4.2: silent uninstallation (`EF-INS-04`)

Start with the application installed on `D:\D2RData`.

**Steps**

1. Run `unins000.exe /VERYSILENT` from the installation folder.

**Expected**

1. No question.
2. `D:\D2RData` is unchanged, and the variable is still there.

### Case 4.3: installation after the data were kept (`EF-INS-04`, `EF-INS-01`)

Start from the end of case 4.1 run a, or of case 4.2.

**Steps**

1. Run the setup and go to the data folder page.
2. Click Next and install.

**Expected**

1. The page proposes `D:\D2RData`.
2. No question about a move.
3. The application starts with its settings, its histories and its favourite lists.

### Case 4.4: installation after the data were deleted (`EF-INS-04`, `EF-INS-01`)

Start from the end of case 4.1 run b.

**Steps**

1. Run the setup and go to the data folder page.

**Expected**

1. The page proposes `%USERPROFILE%\.d2r-save-manager`.

### Case 4.5: uninstallation when the data folder no longer exists (`EF-INS-04`)

Start with the application installed on `D:\D2RData`. Quit the application and delete `D:\D2RData` by hand.

**Steps**

1. Uninstall from the Start menu shortcut.

**Expected**

1. No question about the data.
2. The variable is removed.

## Part 5: updates and unusual layouts

### Case 5.1: update from a version without the data folder page (`EF-INS-01`)

Start from the clean state, then install a release up to 1.5 and start it. The variable does not exist.

**Steps**

1. Run the setup to test, keep the data folder proposed, and install.

**Expected**

1. The page proposes `%USERPROFILE%\.d2r-save-manager`.
2. The earlier version is stopped and uninstalled.
3. The variable is `%USERPROFILE%\.d2r-save-manager\settings.json`.
4. The application starts with the data it had.

### Case 5.2: update with a change of data folder (`EF-INS-01`, `EF-INS-02`)

Start with the version to test installed on `D:\D2RData`. The setup then runs the uninstaller of the same version.

**Steps**

1. Run the setup, type `D:\New`, answer Yes to the move, and install.

**Expected**

1. The page proposes `D:\D2RData`.
2. During the update, no question about deleting the data is asked.
3. After the installation, the variable is `D:\New\settings.json`. The data are in `D:\New`, and `D:\D2RData` no longer exists.

### Case 5.3: installation folder inside the old data folder (`RG-INS-02`)

Start with the application installed in `D:\D2RData\app`, on the data folder `D:\D2RData`.

**Steps**

1. Run the setup and keep the installation folder.
2. Type `D:\New` as the data folder.
3. Answer Yes to the move, and install.

**Expected**

1. The data are in `D:\New`.
2. `D:\D2RData\app` still exists and holds the application. The setup neither copied nor deleted it.
3. `D:\D2RData` holds nothing else.
4. The application starts on `D:\New`.

## Part 6: game mode

The setup asks the game mode and writes it only while `settings.json` does not hold it ([`EF-INS-05`](../functional/functional-specification.md#ef-ins-05)). The two keys are [`gameKind`](../technical/configuration.md#gamekind) (`"rotw"` or `"expansion"`) and [`hardcore`](../technical/configuration.md#hardcore) (`true` or `false`).

To prepare a `settings.json` by hand:

1. quit the application first;
2. edit the file with a text editor;
3. keep one key per line, with a comma after each line but the last.

### Case 6.1: first installation, each mode (`EF-INS-05`)

Start from the clean state. Run the case four times, once per row.

**Steps**

1. Run the setup and go to the game mode page. It comes after the languages page.
2. Choose the values of the row, and install with "Start D2R Save Manager now" ticked.

**Expected, every run**

1. The page is titled "Game mode". It has the lists "Kind of game:" and "Softcore or hardcore:". They start on Reign of the Warlock and Softcore.
2. `settings.json` holds the two lines of the row, once each, and is valid JSON.
3. The header of the application writes the mode of the row, even when the test saves hold no save of that mode.

| Run | Kind of game | Softcore or hardcore | Lines expected in `settings.json` | Mode written in the header |
|---|---|---|---|---|
| a | Reign of the Warlock | Softcore | `"gameKind" : "rotw"` and `"hardcore" : false` | Reign of the Warlock · Softcore |
| b | Reign of the Warlock | Hardcore | `"gameKind" : "rotw"` and `"hardcore" : true` | Reign of the Warlock · Hardcore |
| c | Expansion | Softcore | `"gameKind" : "expansion"` and `"hardcore" : false` | Expansion · Softcore |
| d | Expansion | Hardcore | `"gameKind" : "expansion"` and `"hardcore" : true` | Expansion · Hardcore |

### Case 6.2: update, the mode is already in the settings (`EF-INS-05`)

Start from the end of case 6.1 run a. In the application, switch to Expansion · Hardcore with the selectors of the header. Note the three lines [`gameKind`](../technical/configuration.md#gamekind), [`hardcore`](../technical/configuration.md#hardcore) and [`gameModeLocked`](../technical/configuration.md#gamemodelocked) of `settings.json`.

**Steps**

1. Run the setup, keep the data folder, and go through the pages with Next and Back.
2. Install.

**Expected**

1. The game mode page is not shown, forwards or backwards. Next on the languages page goes to the scans and mules page.
2. After the installation, the three lines noted are unchanged, and each key is there once.
3. The application starts on Expansion · Hardcore.

### Case 6.3: settings written before the game modes (`EF-INS-05`)

Start with the application installed. Quit it, and remove the lines [`gameKind`](../technical/configuration.md#gamekind), [`hardcore`](../technical/configuration.md#hardcore) and [`gameModeLocked`](../technical/configuration.md#gamemodelocked) from `settings.json`.

**Steps**

1. Run the setup, keep the data folder, and go to the game mode page.
2. Choose Expansion and Hardcore, and install.

**Expected**

1. The page is shown, on Reign of the Warlock and Softcore.
2. `settings.json` holds `"gameKind" : "expansion"` and `"hardcore" : true`, and every other line it held.

### Case 6.4: only one key, and the old value of the kind (`EF-INS-05`)

Start with the application installed. Quit it. Run the case twice, each from a `settings.json` prepared by hand.

| Run | `settings.json` prepared | Chosen on the page | Expected |
|---|---|---|---|
| a | the line `"gameKind" : "expansion"`, no [`hardcore`](../technical/configuration.md#hardcore) line | Reign of the Warlock, Hardcore | the page is shown. [`gameKind`](../technical/configuration.md#gamekind) is still `"expansion"`, and `"hardcore" : true` is added |
| b | the lines `"gameKind" : "warlock"` and `"hardcore" : true` | nothing | the page is not shown. Both lines are unchanged. The application starts on Reign of the Warlock · Hardcore |

### Case 6.5: the page follows the data folder chosen (`EF-INS-05`, `EF-INS-02`)

Start with the application installed on `D:\D2RData`. Its `settings.json` holds the mode Expansion · Softcore. `D:\New` does not exist. Run the case twice.

**Steps**

1. Run the setup, type `D:\New` on the data folder page and click Next.
2. Answer the question of the move with the answer of the run.
3. Go on with Next. When the game mode page is shown, choose Reign of the Warlock and Hardcore.
4. Install.

| Run | Answer to the move | Game mode page | Mode in `D:\New\settings.json` |
|---|---|---|---|
| a | Yes | not shown | the one of the old folder: `"expansion"`, `false` |
| b | No | shown | the one chosen: `"rotw"`, `true` |

In the run b, `D:\D2RData\settings.json` is unchanged.

### Case 6.6: silent installation and the mode (`EF-INS-05`, `EF-INS-03`)

Run each row from its own start, with `/VERYSILENT` and the parameters of the row.

| Run | Start | Parameters | Expected in `settings.json` |
|---|---|---|---|
| a | clean state | none | `"gameKind" : "rotw"` and `"hardcore" : false` |
| b | clean state | `/GAMEKIND=expansion /HARDCORE=true` | `"gameKind" : "expansion"` and `"hardcore" : true` |
| c | clean state | `/GAMEKIND=classic /HARDCORE=yes` | the defaults: `"rotw"` and `false` |
| d | the end of the run b | `/GAMEKIND=rotw /HARDCORE=false` | unchanged: `"expansion"` and `true`, each key once |

## Checklist

- [ ] Run on a Windows test account, never on the real account, with test saves
- [ ] Part 1: cases 1.1 to 1.7 (pages, refused values, options, logon and shortcut, the two updates, Git page)
- [ ] Part 2: cases 2.1 to 2.8, and the rows a to h of case 2.9
- [ ] Part 3: cases 3.1 to 3.5
- [ ] Part 4: cases 4.1 (runs a and b) to 4.5
- [ ] Part 5: cases 5.1 to 5.3
- [ ] Part 6: cases 6.1 (runs a to d), 6.2, 6.3, 6.4 (runs a and b), 6.5 (runs a and b) and 6.6 (runs a to d)
- [ ] Every failed case reported with what was expected and what happened
- [ ] The test account brought back to the clean state
