# Extracting the data of the game

[← Index](../../llm.md)

This manual procedure takes the tables and the texts out of the installed game. It then shows what changed since the application was last updated.

**When to follow it**: when a new version of Diablo II: Resurrected is installed. It is the first step of [Updating the game data after a D2R patch](game-data-update.md).

Two scripts do the work, in `tools/game-data/`:

| Script | What it does |
|---|---|
| `extract.sh` | copies the archives of the game, takes the files out of the copy, runs the comparison, then deletes the copy |
| `compare.sh` | compares the extracted files with those of the application |

The scripts only read the game folder. They change nothing in the application. They write a report.

## Before you start

1. Update the game with the Battle.net launcher. Wait for the end of the update.
2. Close the game.
3. Check the free space. The copy of the archives takes about 30 GB for a few minutes.
4. Check the tools, in a WSL terminal:

   ```bash
   git --version && g++ --version && python3 --version
   ```

   When one is missing, run `sudo apt install git g++ python3`.

The first run needs the internet. It does two things:

1. It downloads the source code of [CascLib](https://github.com/ladislav-zezula/CascLib). This library reads the archives of the game.
2. It builds the extractor. This program takes the files out of the archives.

The script keeps the extractor in `~/.cache/d2r-game-data`. The next runs use it again.

## Extracting

1. Open a WSL terminal in the repository:

   ```bash
   cd /mnt/c/dev/D2RSaveManager
   ```

2. Start the script:

   ```bash
   ./tools/game-data/extract.sh
   ```

3. Answer its questions. You can write a folder as Windows does (`C:\dev`) or as WSL does (`/mnt/c/dev`).

   | Question | What to answer | Example |
   |---|---|---|
   | Folder of the game | the folder that holds `D2R.exe`. The script only asks when it does not find the game by itself | `E:\Diablo II Resurrected` |
   | Folder for the copy of the game files | a folder of a disk with 30 GB free. The script creates `d2r-game-copy` in it, and deletes it at the end | `C:\dev` |
   | Folder for the extracted files | the folder that keeps the result, outside the repository | `C:\dev\d2r-game-data` |

4. Wait for the line `Extracted: …`, then for the summary of the comparison.

You can also give the folders on the command line. The script then asks nothing:

```bash
./tools/game-data/extract.sh --game 'E:\Diablo II Resurrected' --copy 'C:\dev' --out 'C:\dev\d2r-game-data'
```

`--no-compare` leaves the comparison out. `--help` lists the options.

```mermaid
flowchart TD
    start[extract.sh] --> game{Game found?}
    game -->|no| askgame[Asks the folder of the game]
    game -->|yes| folders[Asks the folder of the copy<br/>and the folder of the result]
    askgame --> folders
    folders --> known{Version already extracted?}
    known -->|yes| stop[Stops, nothing written]
    known -->|no| copy[Copies the archives]
    copy --> extract[Takes the files out of the copy]
    extract --> compare[Compares with the application]
    compare --> delete[Deletes the copy]
    copy -->|error or Ctrl+C| delete
    extract -->|error or Ctrl+C| delete
```

## What you get

The result is in a sub-folder named after the version of the game, for example `C:\dev\d2r-game-data\3.4.95032`:

| File | Content |
|---|---|
| `excel/*.txt` | the tables of Reign of the Warlock |
| `excel/base/*.txt` | the tables of the Expansion |
| `strings/*.json` | the texts of the game, in every language |
| `manifest.txt` | the version of the game, the version of CascLib and the SHA-256 sum of each file |
| `comparison.txt` | the differences with the application |

The script does not extract the images of the items. The application takes them from another source. The section [Item images](game-data-update.md#item-images-front-end) describes it.

## Reading the comparison

`comparison.txt` has one section per file that differs. A file without a difference is not listed. The last line counts the files compared.

| Line | Meaning |
|---|---|
| `== excel/expansion/runes.txt` | the file of the application that differs |
| `row added`, `row removed` | the game added or removed this row |
| `row changed: cap, cost: 10 -> 15` | in the row `cap`, the column `cost` went from 10 to 15 |
| `row changed: row 12, …` | the same, in a table where the position of a row matters |
| `column removed` | the game no longer has a column of the application |
| `columns the application does not have` | columns of the game that are not in the file of the application |
| `text added`, `text removed`, `text changed` | the same for the texts, in English and French |
| `rows not compared: the key column … is missing` | the game renamed the column that names the rows. Compare this table by hand |
| `the game no longer has this file` | the file moved or disappeared |

The name after `==` tells where the file of the application is:

| Start of the name | Folder |
|---|---|
| `codec/` | `backend/crates/d2r-save/donnees/` |
| any other | `backend/crates/d2r-core/donnees/` |

Two points help to read the lines:

- When the position of the rows matters, one row inserted in the middle changes every row after it.
- In a text, `\n` stands for a line break.

Run the comparison again after a change of the files of the application:

```bash
./tools/game-data/compare.sh /mnt/c/dev/d2r-game-data/3.4.95032
```

| Exit code | When |
|---|---|
| 0 | no difference |
| 1 | differences |
| 2 | the folder cannot be read |

### Differences that are normal

These lines appear even when the application is up to date:

| File | Line | Why |
|---|---|---|
| `gems.txt`, `properties.txt`, `charstats.txt` | `columns the application does not have` | the application keeps only some columns, and does not read these |
| `strings/ui.json` | the texts `GoOnlineNotification`, `DesktopModeSettingName`, `DesktopModeSettingTooltip`, `HandheldTitle` | texts of the menus of the game, which the application does not show |
| `strings/skills.json` | `StrSkillChainMaxCount` | a text the application does not show |
| `strings/item-modifiers.json` | `ChronicleItemModifierClassSkillRandom`, in French | a text of the Chronicle, which the application does not show |

These cases were seen with version 3.4.95032. Any other line is a change of the game.

## Afterwards

1. Follow the [general procedure after a patch](game-data-update.md#general-procedure-after-a-patch) from its step 4. It says which differences matter, and how to put the new files in the application.
2. Keep the folder of the previous version until the update is finished. Two versions of the game can then be compared, for example with `diff -r`.

## When something goes wrong

| Message or symptom | What to do |
|---|---|
| `not the folder of the game` | give the folder that holds `D2R.exe`, `.build.info` and `Data` |
| `several games found` | choose one with `--game` |
| `already extracted` | this version is already in the folder of the result. Delete its sub-folder to extract it again |
| `… GB needed, … GB free` | choose a folder on another disk for the copy |
| `was not created by this script` | a folder `d2r-game-copy` already exists and holds something else. Move it, or choose another folder |
| `the copy failed` | the game or its update is running. Close them and start again |
| `the game was updated during the copy` | wait for the end of the update, then start again |
| `could not be deleted` | delete the folder `d2r-game-copy` by hand. Never delete the folder of the game |
| the window was closed during the copy | start the script again with the same folder. It deletes the copy that was left |
| `no file, the game may have moved them` | the game changed the place of its tables. Update the list `WANTED` of `tools/game-data/casc_extract.cpp` |
| `cannot be opened (error …)` | CascLib may be too old for the new archives. [Take a new version](#the-version-of-casclib) |
| `the build of CascLib failed` | read the lines above the message. With a new version of CascLib, keep the previous one |
| `… bytes written, … expected` | CascLib did not read the whole file: [take a new version](#the-version-of-casclib) |
| `could not be downloaded` | check the internet connection, then the identifier given in `CASCLIB_COMMIT` |

## External tools

The scripts use these tools. None of them is part of the application, nor of its installer.

| Tool | Role | Where it comes from | When to update it |
|---|---|---|---|
| [CascLib](https://github.com/ladislav-zezula/CascLib) (MIT licence) | reads the archives of the game | downloaded and built by `extract.sh`, at a fixed version | only when the game changes its archives |
| `git` | downloads CascLib | a package of WSL | with the updates of WSL |
| `g++` | builds the extractor | a package of WSL | with the updates of WSL |
| `python3` | compares the files | a package of WSL | with the updates of WSL |
| `robocopy.exe` | copies the archives | part of Windows | never |

Two commands manage the packages of WSL:

| To do | Command |
|---|---|
| install the three packages | `sudo apt install git g++ python3` |
| update WSL | `sudo apt update && sudo apt upgrade` |

### The version of CascLib

The version is a commit of the GitHub repository of CascLib. A commit is one saved state of the source code. Its identifier has 40 characters.

The identifier is written in `CASCLIB_COMMIT`, at the top of `extract.sh`. It does not change by itself. So the same script always gives the same result. You have nothing to download by hand.

**When to take a new version**: when the extraction no longer works after an update of the game. One of these messages appears:

- `cannot be opened (error …)`;
- `… bytes written, … expected`;
- `no file, the game may have moved them`, when the tables did not move.

When the extraction works, keep the current version.

**How to take a new version**:

1. Get the identifier of the last commit:

   ```bash
   git ls-remote https://github.com/ladislav-zezula/CascLib.git HEAD
   ```

2. Read what changed since the version of the script, on `https://github.com/ladislav-zezula/CascLib/commits/master`. The script downloads this code, builds it and runs it on your computer.
3. Try this version without changing the script. Give another folder for the result:

   ```bash
   CASCLIB_COMMIT=<identifier> ./tools/game-data/extract.sh --out 'C:\dev\d2r-game-data-try'
   ```

4. Check the result. If the same version of the game was already extracted, compare both folders with the command below. Only the line `casclib` of `manifest.txt` may differ. `comparison.txt` differs too when the files of the application changed between the two runs.

   ```bash
   diff -r /mnt/c/dev/d2r-game-data/<version> /mnt/c/dev/d2r-game-data-try/<version>
   ```

5. Replace the identifier in `CASCLIB_COMMIT` of `extract.sh`. Then commit the change.

If the last version does not work either, CascLib does not support the new archives yet. Look at its [issues](https://github.com/ladislav-zezula/CascLib/issues). In the meantime, use the [other sources](game-data-update.md#sources-of-the-game-tables).

To start again from nothing, delete the folder `~/.cache/d2r-game-data`. The next run downloads and builds CascLib again.

## Changing the scripts

The tests are in `tools/test_game_data.py`. They use a false game in a temporary folder:

```bash
python3 -m unittest discover tools
```

They do not cover the reading of real archives. After a change of `casc_extract.cpp` or of `CASCLIB_COMMIT`, run `extract.sh` on the installed game.
