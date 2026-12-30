# Functional specification

[← Index](../../llm.md)

> What D2R Save Manager does, as the user sees it. The how (crates, binary formats, tests) is in the other documents of [doc/](../../llm.md).
>
> Each requirement has an identifier so that it can be referred to: `EF-…` for a functional requirement, `RG-…` for a business rule, `ENF-…` for a non-functional requirement. Identifiers are never renumbered. A requirement that no longer applies stays, marked removed.

## 1. Purpose and scope

D2R Save Manager is a **local** manager for the saves of *Diablo II: Resurrected* (D2R). It lets you:

- browse characters and shared stashes, with their items described as in the game;
- put characters away in archive folders, invisible to the game, and put them back in play;
- search for an item across all saves;
- find a mule that still has room;
- regularly back up the saves into dated folders, with an optional git commit and push;
- move items between characters and shared stashes, or inside a save (section 4.14);
- keep named lists of favourite items, and tick some of these items to put them in the move buffer (section 4.16);
- see the statistics of a character and of its mercenary, base and with their items, and the requirements of an item (sections 4.2 and 4.5).

Out of scope:

- modifying the content of a save (items, statistics, gold);
- playing or communicating with the game;
- sharing data online.

Only exception: **moving** items between saves and inside a save (section 4.14), which changes only where an item lies. Copying (duplicating) or editing an item stays out of scope.

## 2. Actors and context

| Actor | Role |
|---|---|
| Player | sole user: browses, organises, searches and configures the application from their browser |
| D2R game | writes the `.d2s` (characters) and `.d2i` (shared stashes). Its process, `D2R.exe`, conditions archiving and triggers scans and backups |
| Internal schedulers | trigger the automatic scan, the live scan and the backups |
| Git (optional) | versions and pushes the saves folder after a backup. The user installs Git for Windows: the installer does not include it |

Delivery:

- a native Windows executable, launched at session logon;
- installed by a Windows installer (see [windows-installer.md](../installation/windows-installer.md)), or built from the sources;
- Windows only: there is no Linux delivery.

The interface is a web application, served on the user's machine by the backend, with a notification-area icon.

## 3. Glossary

| Term | Definition |
|---|---|
| Saves folder | folder where D2R reads and writes its saves (`Saved Games/Diablo II Resurrected` by default) |
| Active character | character whose files are at the root of the saves folder: the game sees it |
| Archive folder | direct, non-hidden subfolder of the saves folder: the game does not see the characters it contains |
| Mule | character whose name matches the mule pattern; used for storage |
| Shared stash | `.d2i` file, common to the characters of a mode (softcore / hardcore), in tabs |
| Materials tab | tab of the modern stash (*Reign of the Warlock*) made of stacks: runes, gems, materials |
| Scan | reading the saves, describing the items, updating the index and the scan history |
| Backup | duplication of the saves folder into `<backup folder>/YYYYMMDD-<mode>`: the date of the day (year, month, day), then the suffix of the game mode |
| Copies (of an item) | several items of the same unique, the same set piece or the same runeword made in a base of the same kind ([`RG-OBJ-06`](#rg-obj-06)) |

## 4. Functional requirements

### 4.1 Reading the saves (scan)

- <a id="ef-scan-01"></a>**EF-SCAN-01** The system reads all the `.d2s` and `.d2i` at the root of the saves folder and in its direct, non-hidden subfolders.

- <a id="ef-scan-02"></a>**EF-SCAN-02** Supported formats:
  - `.d2s` of versions 97 to 105 (D2R 1.0 to *Reign of the Warlock*);
  - `.d2i` with normal tabs and the modern materials tab.

- <a id="ef-scan-03"></a>**EF-SCAN-03** An unreadable save does not interrupt the scan.
  - **Unreadable save**: it is reported (error per file) and the others are read.
  - **Save whose items cannot all be read**: it is read partially:

    | File | What is lost | What is kept |
    |---|---|---|
    | `.d2s` | the item list of the unreadable item, and the lists after it (in this order: character, corpses, mercenary, iron golem) | the lists before it |
    | `.d2i` | the items of the tab of the unreadable item | the other tabs |

  - **Shown**: its card carries a "⚠ partial read" badge, and its sheet shows the error.
  - **Rules**: [business-rules.md](business-rules.md), "Read error in an item list".

- <a id="ef-scan-04"></a>**EF-SCAN-04** A scan takes place:
  - at startup;
  - then every N minutes. N is the setting "Automatic scan every … minutes" of the Scans tab ([settings](../technical/configuration.md#settings-editable-in-the-interface-settingsjson)): 0 to 1,440, 10 by default, 0 = disabled;
  - on demand: the ⟳ button of the header, or the button of the Scans tab. Both have the same name, "Scan now" / « Scanner maintenant », and do the same thing: the saves are read, the history of the scans goes back to its first page, and a message says "Scan done" / « Scan terminé ».

- <a id="ef-scan-05"></a>**EF-SCAN-05** Live scan: as long as `D2R.exe` is running, the system checks the date and size of the saves, and only rereads those that changed.
  - The check runs every N seconds. N is the setting "Continuous scan while the game is running, every … seconds" of the Scans tab ([settings](../technical/configuration.md#settings-editable-in-the-interface-settingsjson)): 0 to 3,600, 2 by default, 0 = disabled.
  - A save written by the game appears in the interface within a few seconds.

- <a id="ef-scan-06"></a>**EF-SCAN-06** An unchanged save (date, size) is not reread: it is taken from an in-memory cache. The cache does not survive a restart: every save is read again at start-up (about 40 ms for 91 files).

- <a id="ef-scan-07"></a>**EF-SCAN-07** When a scan detects a change, the interface reloads by itself (revision number).
  - **In place**: what a view shows stays until the new data arrive. The new data then replace it at once. The view is never empty in between, and never shows "Loading…" / "Chargement…".
  - **Kept**: the scroll position, the open groups, the chosen item and its card stay.
  - **Card**: it closes when the new data no longer hold its item. In the Items tab, it also closes when its item no longer matches the filters, or is no longer in the rows shown. It stays when its item is in a closed group of these rows.
  - **First display**: a view that has shown nothing yet can say "Loading…". The sheet of another character and the pieces of another set can say it too.
  - **Crossed answers**: a late answer never replaces the data of a newer one. This holds for the list of characters, the sheet of a character, the free spots of the mules, the results of the Items tab and the pieces of a set.
  - **Another character or another set**: nothing of the former one stays during the reading. "Loading…" shows instead.
  - **Unreadable sheet of another character**: the interface shows an error message. The tabs of the sheet are then empty. The header keeps the name of the new character.

- <a id="ef-scan-08"></a>**EF-SCAN-08** Each scan is recorded in the history, with:
  - its trigger;
  - the content read: characters, stashes, items;
  - the saves changed and the saves removed since the previous scan. A changed save is new, modified or counted again;
  - the errors;
  - its duration;
  - the detail per save, with its status. An unreadable save can have two lines: "unreadable", then "added", "modified" or "counted again".

    | Status (en / fr) | Meaning |
    |---|---|
    | "added" / « ajoutée » | the previous scan did not see this save |
    | "modified" / « modifiée » | its date or its size changed. For a character, a companion file added or removed counts too |
    | "counted again" / « recomptée » | the scan counts every save as changed ([RG-LANG-01](#rg-lang-01)) |
    | "removed" / « retirée » | the save is no longer there |
    | "unreadable" / « illisible » | the save cannot be read, or only in part. The reason follows |

  The counts of a scan do not cover the same saves:

  | Count | What it covers |
  |---|---|
  | characters, stashes, items | the game mode shown during the scan. The characters whose game mode cannot be read are counted too |
  | unreadable files | the same saves |
  | saves changed, saves removed | every game mode |

  So a scan can report more changed saves than characters and stashes read. A note above the rows of the history says so.

  A box of the Scans tab hides the unchanged scans of the history ([EF-SCAN-09](#ef-scan-09)). An unchanged scan with unreadable files is still shown. The pages then count only the scans shown.

- <a id="ef-scan-09"></a>**EF-SCAN-09** The Scans tab is one screen. It shows two windows together:

  | Window (en / fr) | Content |
  |---|---|
  | "Scans of the saves" / « Scans des sauvegardes » | the state of the scans, then their history |
  | "Settings" / « Paramétrage » | the two settings of the scans ([EF-SCAN-04](#ef-scan-04), [EF-SCAN-05](#ef-scan-05)) |

  - **State.** It stays visible while the history scrolls. It shows:
    - the last scan: its date, its trigger, the unreadable files if any, the content read;
    - the next scan, as one of these:
      - its date;
      - the continuous scan is running;
      - the automatic scan is disabled;
    - "Scan now".
  - **History.** The most recent scan comes first. The scans are grouped by day. Each row gives:
    - the time, with its seconds;
    - the trigger;
    - the result: the saves changed and removed, or "unchanged". The unreadable files follow, if any;
    - the content read;
    - the duration.
  - **Filter of the history.** The box "Hide the unchanged scans" / « Masquer les scans inchangés » stands above the list. It follows the rule of [EF-SCAN-08](#ef-scan-08).
    - It is not ticked at the first opening. The browser then remembers the choice of the user.
    - A note beside it says that a scan with unreadable files stays in the list.
    - When the user ticks or unticks it, the history goes back to the first page.
    - The pager counts only the scans shown. The tab does not give the number of hidden scans.
    - The box stays visible above an empty list. The text of the empty list depends on the box only:

      | Box | Text (en / fr) |
      |---|---|
      | not ticked | "No scan recorded." / « Aucun scan enregistré. » |
      | ticked | "No recorded scan has a change." / « Aucun scan enregistré ne contient de changement. » |

      So the second text also shows when no scan was ever recorded. The list is empty too until the history is read for the first time.
    - The box does not change the state above the history. The state always shows the last scan, even a hidden one.
  - **Detail of a scan.** A click on a row opens it. The unreadable saves come first, each with its reason. The other saves follow.
    - When the scan has neither, the detail says "No save added, modified or removed." / « Aucune sauvegarde ajoutée, modifiée ou retirée. »
    - The last line gives the number of saves read from disk, the number taken from the cache, and the saves folder. It also says "Every save was counted again" / « Toutes les sauvegardes ont été recomptées » when it is the case ([RG-LANG-01](#rg-lang-01)).
  - **Links.** The name of a character or of a shared stash opens its sheet in the Characters tab. The name stays plain text when the game mode shown does not hold the save, or no longer holds it.
  - **Settings.** "Save" is disabled while nothing is changed. The mark "Changes not saved" / « Modifications non enregistrées » shows while a change is not saved.

### 4.2 Characters

- <a id="ef-pers-01"></a>**EF-PERS-01** List of characters. Without an open character sheet, the list has the full width and shows cards. Beside an open character sheet, it is narrow and shows one row per character ([`EF-PERS-07`](#ef-pers-07)). Each card shows:
  - the class portrait, with the level on it;
  - the name in the class colour:
    - a name of 12 characters or more is written smaller, to keep one line;
    - a name that still does not fit wraps. It is never cut;
  - the class;
  - the badges Dead (hardcore character), Ladder and Mule;
  - the banner of a hardcore character ([`EF-MOD-04`](#ef-mod-04));
  - a "⚠ partial read" badge ([EF-SCAN-03](#ef-scan-03));
  - the number of items;
  - the date of the save;
  - an orange "⧉ n copies" badge when the name is also in another folder ([`RG-ARC-06`](#rg-arc-06)).

- <a id="ef-pers-02"></a>**EF-PERS-02** Filters and sort of the list:

  | Control | Label above it (en / fr) | Values (en / fr) |
  |---|---|---|
  | name | none | a text typed |
  | class | none | "All classes" / "Toutes les classes", then each class with its number of characters |
  | size of the room search on the mules ([`EF-MULE-04`](#ef-mule-04)) | "Free space" / "Place libre" | "any" / "toutes", then each item size |
  | sort | "Sort" / "Trier" | "Name" / "Nom", "Level" / "Niveau", "Last played" / "Dernière partie" |

  The list keeps the characters whose name holds the text typed:
  - Case and accents do not count.
  - "œ" and "oe" are the same text, and so are "æ" and "ae" ([business-rules.md](business-rules.md#ligatures-in-the-searched-text)).
  - The spaces cut the text into parts. The name must hold every part, in any order.
  - A part is found anywhere in the name, even in the middle of a word.
  - The apostrophes `’` and `'` are the same.
  - An apostrophe, a hyphen or an underscore in the name can also be typed as a space. So `l'oeil` and `l oeil` both find "L’Œil".
  - An apostrophe cannot be left out: `loeil` does not find "L’Œil".

  The values of "Free space" and "Sort" are never cut. Beside an open sheet, these two controls stand side by side on one line.

- <a id="ef-pers-03"></a>**EF-PERS-03** Left menu:
  - *Active characters*, with the *Played characters* and *Mules* views, and their counts;
  - *Shared stash*, which opens the sheet of the stash ([EF-COF-01](#ef-cof-01));
  - then each archive folder.

  The menu collapses, and its choices are remembered in the browser.

- <a id="ef-pers-04"></a>**EF-PERS-04** Multiple selection (feature "Checkboxes shown on hover").
  - **Same rules** for the cards and for the rows beside an open sheet.
  - **Ways to select**: checkbox, Shift+click for a range, "Select all" on the displayed characters, "Unselect all".
  - **Checkboxes hidden at rest**: a box appears when its card or row is hovered or holds the keyboard focus. Every box stays visible while at least one character is ticked.
  - **Ctrl+click** on a card or a row ticks or unticks it without opening it.
  - **Shift+click** on a card or a row extends the range like its checkbox.

- <a id="ef-pers-05"></a>**EF-PERS-05** Character sheet.
  - **Header**: portrait, name, level, badges, gold carried and gold in the personal stash. An archived character has the badge "Archived in {folder}" / « Archivé dans {folder} ». On every tab of its sheet, a button on the right puts it back in play ([EF-ARC-02](#ef-arc-02)). The sheet of a backup has no such button.
  - **Closing**: ✕ closes the sheet. The list of the characters then takes the full width again. Escape does the same when nothing else uses the key:

    | Case when the user presses Escape | Result |
    |---|---|
    | a window is open and has the focus | the window closes. The sheet stays |
    | a window is open and has lost the focus | nothing closes, neither the window nor what is under it |
    | a menu or the list of the item sizes is open, with or without the focus | it closes. The sheet and the text of a search field stay |
    | the focus is in a search field that holds a text, in the sheet or in the list | the field empties. Nothing closes |
    | the tab shows an item card, floating or docked, or the pinned detail of a value | everything open in the sheet closes at once. The sheet stays |
    | any other case | the sheet closes |

    - When several cases apply, the first one of the table counts.
    - **Everything open in the sheet** is:
      - every item card, even pinned ([`EF-PERS-12`](#ef-pers-12));
      - the pinned detail of a value ([`RG-PERS-05`](#rg-pers-05)).
    - A detail that only the mouse shows does not count as open.
    - When Escape closes everything open in the sheet, the item of the card is no longer selected. The next Escape closes the sheet.
    - The Skills tab and the Quests and Waypoints tab show no item card. There, Escape closes the sheet at once, even when cards are open on another tab.
    - A message of the last action does not change this order, even when one of its buttons has the focus.
    - The sheet of a shared stash follows the same rule. But Escape never closes this sheet ([`EF-COF-01`](#ef-cof-01)).
    - The sheet of a backup follows the same rule. The next Escape closes its window ([EF-RST-02](#ef-rst-02)).
  - **Tabs**: the sheet always opens on **Overview**. The bar of the tabs goes across the whole sheet, above its content.

    | Tab | Content | Requirement |
    |---|---|---|
    | **Overview** | the filter, the dolls and the grids of the layout, every item at once, then a summary of the key values | below, [`EF-PERS-14`](#ef-pers-14) |
    | **Character** | its level and its experience, its equipment doll, the skills of its two buttons and its statistics | [`EF-PERS-08`](#ef-pers-08) |
    | **Mercenary** | its card, its doll, its skills, its statistics and its auras. No tab without a mercenary | [`EF-PERS-09`](#ef-pers-09), [`EF-PERS-10`](#ef-pers-10), [`EF-PERS-11`](#ef-pers-11) |
    | **Skills** | the skill trees | [`RG-SKL-01`](#rg-skl-01) |
    | **Quests and Waypoints** | the quests or the waypoints, per difficulty | [`RG-QUE-01`](#rg-que-01) |
    | **Items** | the filter and the list of the items | below |

  - **Bar under the tabs**: a line at the same place on every tab that needs it.

    | Tab | What the bar holds |
    |---|---|
    | Overview | the list "Archive to…" or "Move to…", the filter, the weapon set |
    | Character | the level and the experience, the weapon set |
    | Mercenary | the weapon set, when an aura can count ([`RG-PERS-03`](#rg-pers-03)) |
    | Skills | the help sentence, the weapon set |

    The list "Archive to…" or "Move to…" moves the character. The sheet of a backup has no such list.
  - **Help sentences**: each tab says in one line what a click does.

    | Tab | Sentence (en / fr) | Place |
    |---|---|---|
    | Overview | "Click an item to see its properties." / « Cliquez sur un objet pour voir ses propriétés. » | at the end of the legend |
    | Character | "Click an underlined value to see where it comes from." / « Cliquez sur une valeur soulignée pour voir d'où elle vient. » | at the end of the legend. Not shown for a save that cannot be read |
    | Mercenary | the same as on the Character tab | under the card of the mercenary |
    | Skills | "Click a skill to see the detail of its level. Blue: raised by items. Dashed: from items only." / « Cliquez sur une compétence pour voir le détail de son niveau. Bleu : augmenté par les objets. Pointillés : donné seulement par les objets. » | above the trees |
    | Quests | "Click a quest to see what it gives. What is done is dimmed. What is left stands out." / « Cliquez sur une quête pour voir ce qu'elle donne. Ce qui est fait est estompé. Ce qui reste ressort. » | beside the choice of the view |
    | Waypoints | "What is done is dimmed. What is left stands out." / « Ce qui est fait est estompé. Ce qui reste ressort. » | beside the choice of the view |
    | Items | "Tick items to move them. Click a row to see the item and where it sits." / « Cochez des objets pour les déplacer. Cliquez sur une ligne pour voir l'objet et son emplacement. » | beside the filter |

    On the sheet of a backup, the sentence of the Items tab leaves out the ticks: nothing can be moved there.
  - **Weapon set**: a choice I / II at the right end of this bar. The Overview, Character, Mercenary and Skills tabs share it.
    - On the Mercenary tab, it is the weapon set of the character. The auras of the character depend on this set. They also act on its mercenary. The mercenary itself has a single set.
    - It is shown even when the second set is empty. With the empty set, the equipment doll shows empty hands. The values are then those with bare hands.
    - It is never shown for a mule.
    - It is not shown for a save that cannot be read. It is shown for a save read in part ([`EF-SCAN-03`](#ef-scan-03)).
    - Set I is the tab I of the game, and set II its tab II ([The two tabs of weapons](calculation-engine.md#the-two-tabs-of-weapons)).
    - The name of a hand of set II gives the set: "Right hand (weapon set II)" / « Main droite (jeu d'armes II) ». The name of a hand of set I does not: "Right hand" / « Main droite ».
    - The sheet opens on the set in hand at the last save. This set has the same number as in the game. The sheet does the same when another character is opened.
    - The sheet keeps the set chosen as long as it shows the same character. A change of tab or a new scan does not change it.
  - **Filter**: a text, shared by the Overview and the Items tab. An item matches when its name, its base or its properties hold every word of the text. Case and accents do not count. "œ" and "oe" are the same text, and so are "æ" and "ae". The apostrophes `’` and `'` are the same too ([business-rules.md](business-rules.md#ligatures-in-the-searched-text)).

    | Tab | Items that do not match |
    |---|---|
    | Overview | they are dimmed, and can still be clicked |
    | Items | they leave the list |

  - **Legend of the Overview**: a line explains each mark of an item.

    | English | French | Sheet of a backup |
    |---|---|---|
    | "Requirements not met" | « Conditions non remplies » | shown |
    | "Favourite" | « Favori » | not shown |
    | "In the buffer" | « Dans le tampon » | not shown |
    | "Duplicate" | « Doublon » | shown |

    The sheet of a backup has neither the favourites nor the buffer.

  - **Layout of the Overview tab**: it reproduces the game layout, in three columns:
    1. the dolls, the mercenary's under the character's;
    2. the inventory and the cube;
    3. the personal stash.

    It holds:
    - the equipment doll, for the weapon set chosen;
    - the mercenary doll, if the character has one;
    - the 10 × 4 inventory;
    - the 3 × 4 Horadric Cube right below the inventory, only if the character owns a cube in its inventory or its personal stash, and never for a mule;
    - the 10 × 10 personal stash;
    - each item at its real size and position.
  - **Hidden items** ([RG-OBJ-01](#rg-obj-01)) in the layout: drawn with their image (a quiver on the doll, in its weapon set), selectable with their card and movable, never counted ([RG-DEP-18](#rg-dep-18)).
  - **Items that do not count**: an item does not count when its wearer cannot use it ([`RG-PERS-01`](#rg-pers-01)). It is drawn on a red background, as in the game. This covers an equipped item of the weapon set displayed, a charm of the inventory, an item of the mercenary. The red background is shown in the Overview, Character and Mercenary tabs, never in the Transfer tab.
  - **List of the Items tab**: the items by location (equipment, mercenary, inventory, belt, cube, stash, corpse, golem). Each row gives the place of the item. For a worn item, it is its slot. In a grid, it is "column 3, row 2" / « colonne 3, ligne 2 ». The groups are collapsible, and their state is remembered. The belt is collapsed by default, and the equipment too for a mule.
  - **Card of the selected item** (§ 4.5). The tabs share the selected item. Its card depends on the tab:

    | Tab | Card |
    |---|---|
    | Overview, Character, Mercenary | a floating card, over the tab ([`EF-PERS-12`](#ef-pers-12)) |
    | Items | a card docked at the right of the list |
    | Skills, Quests and Waypoints | none |

    The docked card gives the name of the item, its owner, its place and its size. For an archived character, it also gives the archive folder. It shows no portrait. The portrait of the character is already at the top of the sheet. Its ✕ closes it. Escape closes it with every other card. The list then takes the whole width.

  - **Side window**: three tabs have a side window.

    | Tab | Side window |
    |---|---|
    | Mercenary | the auras given by its items ([`EF-PERS-11`](#ef-pers-11)). No window without an aura |
    | Skills | the summary, or the chosen skill ([`RG-SKL-03`](#rg-skl-03)) |
    | Quests and Waypoints | the summary, or the chosen quest ([`RG-QUE-02`](#rg-que-02)) |

    Its place depends on the width of the sheet:

    | Sheet | Place of the side window |
    |---|---|
    | wide | at the right of the tab. It stays at the top of the visible part |
    | narrow | under the tab, over the whole width |

    On the Skills tab, the side window goes under the trees sooner. The trees thus keep their room.

    When the side window is under the tab, choosing a skill or a quest scrolls the sheet to its detail. The sheet does not scroll when the detail is already visible.
  - **What scrolls**: on the Items tab, the list and the card scroll separately. The header stays in view. On the other tabs, the whole sheet scrolls.
  - **Modification date**: one short line under the header, "modified {date}" / "modifié le {date}". The names of the files of the character are in its tooltip: "Files: {files}" / "Fichiers : {files}".

- <a id="ef-pers-06"></a>**EF-PERS-06** Keyboard navigation in the Items tab of the sheet: ↑ / ↓ move through the items of the expanded groups. The list scrolls, and the card follows. When the ✕ has closed the card, the arrows go on from the row of its item.
  - **Arrows after a click on the title of a place**: when no item is chosen, the arrows go on from the place whose title was clicked last.

    | State of the place | ↓ goes to | ↑ goes to |
    |---|---|---|
    | open | its first item | the row before the place |
    | closed | the row after the place | the row before the place |

    - The arrows skip the items of a closed place. They never open it.
    - When no row comes before the place, ↑ goes to the first row of the list.
    - When no row comes after a closed place, ↓ goes to the last row of the list.
    - The arrows also go on from the place when the focus is elsewhere in the tab, for example in the filter field.
    - When the row of an item has the focus, the arrows go on from this row instead.
    - When the filter leaves no item of the place, the arrows start at the first row.
    - When an item is chosen after this click, the arrows no longer go on from the place, even once the card is closed.
  - **Click on a title while an item is chosen**: the item stays chosen, and its card stays open. The arrows depend on the row of the item:

    | Row of the chosen item | The arrows go on from | After the ✕ closes the card |
    |---|---|---|
    | visible | this row | this row |
    | in a closed place | this closed place | the place whose title was clicked last |

    - Around a closed place, the arrows go to the rows that the first table gives for a closed place.
    - When the ✕ closes the card of an item whose row is visible, the place whose title was clicked is forgotten.
    - The chosen item can be in a closed place although no title was clicked since its choice. This happens when the filter that showed it is emptied. After the ✕, the arrows then start at the first row.
    - When the filter hides the chosen item, the arrows start at the first row.
    - After the ✕, when the filter hides the item, the arrows go on from the last title clicked since its choice. If there is none, or if the filter leaves no item of this place, they start at the first row.

- <a id="ef-pers-07"></a>**EF-PERS-07** An open sheet reduces the list to a narrow column of fixed width. The sheet takes the rest of the width. Closing the sheet brings the cards back over the full width.
  - **Characters**: each character takes one row. A small portrait of the class is on its left. The checkbox ([`EF-PERS-04`](#ef-pers-04)) is on its right. Between them, the row has two lines:
    1. the name in the class colour;
    2. the class, the level, the alert marks listed below, then the free spots of a mule during a room search ([`EF-MULE-04`](#ef-mule-04)).
  - **Long name**: a name of 12 characters or more is written smaller, to keep one line.
  - **Nothing is cut**: a name that still does not fit wraps. The marks and the free spots that do not fit go on one more line. The row then grows.
  - **Alert marks**: each one is a sign, explained by its tooltip.

    | Sign | Meaning |
    |---|---|
    | ☠ | dead hardcore character: "Dead" / "Mort" |
    | ⚠ | save read only in part ([EF-SCAN-03](#ef-scan-03)) |
    | ⧉ | the name is also in another folder ([`RG-ARC-06`](#rg-arc-06)) |

  - **Not on a row**: Hardcore, Ladder, Mule, the number of items and the date. The cards show them.
  - **Open character**: its row has a gold frame.

- <a id="ef-pers-08"></a>**EF-PERS-08** Statistics of the character, in two or three columns:

  | Column | Values |
  |---|---|
  | **Base** | the values of the save, without items |
  | **With its items** | with the items counted by [`RG-PERS-01`](#rg-pers-01) |
  | **With the skills** ("With skills" / « Avec compétences ») | with its items, its passive skills, the auras that count ([`RG-PERS-03`](#rg-pers-03)) and its active skills ([`RG-PERS-10`](#rg-pers-10)) |

  The column "With the skills" shows only when a skill or an aura changes a value of these columns.

  - **Statistics shown**:

    | Group | Statistics |
    |---|---|
    | Attributes | strength, dexterity, vitality, energy, unused stat points, unused skill points |
    | Maxima | maximum life, mana and stamina ([`RG-PERS-04`](#rg-pers-04)) |
    | Combat | defense, attack rating, damage ([`RG-PERS-07`](#rg-pers-07)) |
    | Resistances | fire, cold, lightning and poison, for the three difficulties side by side ([`RG-PERS-02`](#rg-pers-02)) |
    | Advanced statistics ("Advanced statistics" / « Statistiques avancées ») | the lines of the Advanced Stats screen of the game: speeds, magic and gold find, reductions… The application leaves out the statistics that vary with the time of day in the game. No item gives them. It adds the auras, the chances to cast and the reanimations ([`RG-PERS-06`](#rg-pers-06)) |

  - **Resistances**: one column each for Normal, Nightmare and Hell. Each cell gives the value with its items, then the base in parentheses. The header of the table says it: "with items (base)" / « avec objets (base) ». The maximum resistance is shown by each label. An aura can raise the maximum. The bonus of an aura that is not active can raise it too ([`RG-PERS-03`](#rg-pers-03)). The label then shows the raised maximum. A row "With skills" / « Avec compétences » follows a resistance when a skill or an aura changes it in at least one difficulty. The row also shows when only the detail changes. Example: a resistance that was already at its maximum. The other resistances have no such row.
  - **Advanced statistics**: one line of text per statistic. They have no base column. The lines of the items come first. The lines that a skill or an aura changes or adds come next. Their title is "With skills" / « Avec compétences ». The title shows only when there is such a line. A click on a line of these two groups opens its detail by source. For a character, a last group gives the passive skills whose effect no other value shows. Its title is "Passive skills" / « Compétences passives ». Its rows have no detail. Without such a skill, there is no title ([`RG-PERS-06`](#rg-pers-06)).
  - **Languages**: each text follows one of the two languages ([`EF-LANG-01`](#ef-lang-01)). The rule is the same for the mercenary.

    | Text | Language |
    |---|---|
    | the names of the statistics and of the resistances | item language |
    | the names of the types of damage ("Fire damage" / « Dégâts de feu ») | item language |
    | the maximum of a resistance | item language |
    | the lines of the advanced statistics, passive skills included | item language |
    | the names of the skills, of the auras and of the items | item language |
    | the titles of the blocks and the headings of the columns | interface language |
    | the legend | interface language |
    | the words of the choice of the auras and of the active skills | interface language |
    | in the Skills block: the names of the values, of the shapes and of Holy Shield | item language |
    | in the Skills block: the title, "Left" and "Right", the levels and the sentences | interface language |
    | the other words of a detail | interface language |

  - **Two weapons**: each weapon has its own attack rating and its own damage, under its name. A click on the name opens the card of the weapon ([`RG-PERS-07`](#rg-pers-07)).
  - **Exchange of the two weapons**: a button simulates it ([`EF-PERS-15`](#ef-pers-15)).
  - **Skills of the two buttons**: a block under the equipment doll ([`RG-PERS-08`](#rg-pers-08)).
  - **Choice of the auras**: it is under the main statistics ([`RG-PERS-03`](#rg-pers-03)).
  - **Choice of the active skills**: it is under the choice of the auras ([`RG-PERS-10`](#rg-pers-10)).
  - **Weapon set**: it is chosen in the bar under the tabs ([`EF-PERS-05`](#ef-pers-05)). Switching the set switches these values:
    - the values "with its items";
    - the values "with the skills";
    - the damage;
    - the skills of the two buttons;
    - the advanced statistics.
  - **Save that cannot be read**: the tab shows no skills, no statistics, no resistances and no advanced statistics. The values of the character are not known. The tab also hides the legend of the colours and its help sentence. The equipment doll stays, except for a mule. The sheet of a mule never draws the equipment, so this tab is then empty. The error stays at the top of the sheet.
  - **Save read in part** ([`EF-SCAN-03`](#ef-scan-03)): the statistics are shown. They only count the items read.
  - **Unused points**: the items do not change them. Their number is written once, in gold above 0.
  - **Detail**: a value with its items or with the skills gives its detail by source ([`RG-PERS-05`](#rg-pers-05)).
  - **Colours**: a legend at the top of the tab explains them.

    | Colour | Meaning (en / fr) |
    |---|---|
    | blue | "Raised by items or skills" / « Augmenté par les objets ou les compétences » |
    | red | "Lowered by items or skills" / « Diminué par les objets ou les compétences » |
    | gold | "At its maximum" / « À son maximum » |

    A value with its items is compared with the base. A value with the skills is compared with the value with its items.

    Two values do not follow the blue and the red:
    - A damage has the colour that the game gives it, with its items and with the skills ([`EF-PERS-09`](#ef-pers-09)). When Enchant is active, a damage of the character that counts it is red, whatever its other elements ([rule](calculation-engine.md#colour-of-the-damage)). Two damages count Enchant: the damage "With skills" and the damage of a skill that hits with the weapon. The damage of Dragon Talon and of Dragon Flight is physical only. It has the colour of the damage of the normal attack, with the same weapon set ([rule](calculation-engine.md#colour-of-the-damage)). The damage of Vengeance has this colour too when the normal attack has an elemental damage. Otherwise it is blue, because Vengeance adds cold.
    - A resistance at its maximum is gold, even when it is raised or lowered.

    An active skill can lower a value. Example: Berserk brings the defense to 0.

  - **Level and experience**: the bar under the tabs shows the level, an experience bar and the percent reached towards the next level.
  - **Placement**: in the **Character** tab of the sheet ([`EF-PERS-05`](#ef-pers-05)), in this order:
    1. its equipment doll;
    2. its statistics;
    3. its resistances;
    4. its advanced statistics.

    A mule has no doll. The blocks keep their size. The width of the window decides the number of rows.

    The mercenary's are in the **Mercenary** tab. Nothing of it is collapsible.

- <a id="ef-pers-09"></a>**EF-PERS-09** Statistics of the mercenary, when the character has a mercenary whose type and experience are known.
  - **Base**: the values of its type at its level, from the game's table of mercenaries: life, strength, dexterity, resistances ([Base values at level L](calculation-engine.md#base-values-at-level-l)).
  - **With its items**: the items it wears. It has no second weapon set.
  - **With the skills**: with its items, its passive skill, the auras that count ([`RG-PERS-03`](#rg-pers-03)) some active skills of the character and the active skills that its items cast ([`RG-PERS-10`](#rg-pers-10)). The values have the same places as those of the character. The column, the rows and the lines show only when a skill or an aura changes a value.
  - **Skills**: a block under the equipment doll ([`RG-PERS-09`](#rg-pers-09)).
  - **Choice of the auras**: it is under the main statistics. It lists only the auras that have an effect on the mercenary. It is the same choice as on the Character tab.
  - **Choice of the active skills**: it is under the choice of the auras. It offers only the skills that change the values of the mercenary. It is the same choice as on the Character tab ([`RG-PERS-10`](#rg-pers-10)).
  - **Choice of the active skills of the mercenary**: it is under the previous one. It offers the skills that the items of the mercenary cast ([`RG-PERS-10`](#rg-pers-10)).
  - **Not shown**: it has no vitality, energy, mana, stamina nor unused points.
  - **Advanced statistics**: the lines given by the items it wears ([`RG-PERS-06`](#rg-pers-06)). An aura of its items appears in this panel and in the side window.
  - **Defense**: base and with its items. Its detail gives its composition, source by source ([`RG-PERS-05`](#rg-pers-05)).
  - **Attack rating**: base and with its items. Its detail gives its composition, like the defense.
  - **Damage**: on one line, the total of every type (physical, fire, cold, lightning, poison over its duration). The magic damage of the items does not count ([rule](calculation-engine.md#magic-damage-of-the-items)). A bonus such as "+x% to Fire Skill Damage" does not raise the damage of a mercenary. The game shows this for the fire and the lightning. The same rule is deduced for the cold and the poison ([rule](calculation-engine.md#elements-of-a-mercenary)).
    - It has the same colour as in the game. The first case that applies gives the colour:

      | Damage that counts | Colour |
      |---|---|
      | poison | green |
      | cold | blue |
      | lightning | yellow |
      | fire | red |
      | physical only | the usual colour of the text |

      For the character only, an active Enchant comes before all these cases. The damage that counts it is red. The Enchant of the character does not reach the mercenary. The largest element does not decide. Example: a damage with fire 13–46, lightning 1–30 and cold 3–7 is blue ([rule](calculation-engine.md#colour-of-the-damage)).
    - The line is written as one value when its minimum equals its maximum.
    - Its detail gives:
      - each type in the game's colour of the type, with its minimum and maximum in two columns ("Physical damage", "Fire damage", "Poison damage (5 s)"). The name of the type is in the item language;
      - under the physical damage, its sources (base, items, strength…);
      - under each other type, its sources (items, set bonuses, auras), with their minimum and maximum. The line of an aura also gives its level and where it comes from;
      - the total. The lines of each type are in whole points and add up exactly to the damage of the type ([rule](calculation-engine.md#whole-points-of-the-parts));
    - The bonus "+400 Damage" of Grief and the poison of several items follow the rules of the character. The game confirms the rule of the poison for a mercenary. The bonus of Grief is to check for a mercenary.
    - Rules in [business-rules.md](calculation-engine.md#damage-of-the-mercenary).
  - **Two swords**: a Barbarian can hold two swords. When it can use both, each sword has its own attack rating and its own damage.
    - These values replace the single attack rating and the single damage.
    - The sword of the right hand comes first.
    - The name of each sword is above its values. A click on the name opens the card of the sword ([`EF-PERS-12`](#ef-pers-12)).
    - No skill counts, except the auras. A sword has values with the skills only when an aura changes them.
    - The game confirms the damage of each sword and the order of the two swords. The bonus "+400 Damage" of a sword such as Grief is to check ([rules](calculation-engine.md#two-weapons-of-a-mercenary)). The game does not show the attack rating of a mercenary. So the attack rating of each sword cannot be checked.
  - **Layout**:
    1. its identity card;
    2. its equipment doll with its skills under it;
    3. a **Statistics** panel, with its defense, its attack rating and its damage;
    4. **Resistances**;
    5. **Advanced statistics**.

    The blocks have the same places as in the **Character** tab. In a wide window, the resistances and the advanced statistics are at the right of the statistics. In a narrower window, they go under the statistics.

    Its auras are in the side window ([`EF-PERS-11`](#ef-pers-11)).

    It has no collapse toggle of its own.

- <a id="ef-pers-10"></a>**EF-PERS-10** Identity of the mercenary: the Mercenary block starts with a card. Texts are in the interface language.
  - **Name**: from the game's name lists.
  - **Kind, act and difficulty it was hired in**, on one line: "Desert Mercenary · Act 2 · Nightmare".
  - **Variant**:
    - the icon of its variant skill, when the skill has an image;
    - the name of the variant;
    - then the level of that skill with its items ("lvl 20"), in blue when its items raise it. This level gives its detail by source ([`RG-PERS-05`](#rg-pers-05));
    - the line is omitted when there is neither variant nor skill level.
  - **"Dead" badge**, when it is dead.
  - **Level and experience bar**: its experience and the percent reached towards the next level ("max level" at level 98).
  - **Rules**: [business-rules.md](business-rules.md) ("Mercenary identity").

- <a id="ef-pers-11"></a>**EF-PERS-11** Auras of the mercenary's items (Backlog task TASK-9).
  - **Where**: an **Auras** panel in the side window of the **Mercenary** tab ([`EF-PERS-05`](#ef-pers-05)).
  - **What**: the auras the items it wears give when equipped (Infinity's Conviction, Insight's Meditation, Doom's Holy Freeze…). Per aura:
    - its icon;
    - its name, in the item language;
    - its level;
    - the items that give it, each a link that selects the item on the doll and opens its floating card ([`EF-PERS-12`](#ef-pers-12)).
  - **Levels**: the levels of a same aura given by several items add up ([`RG-SKL-02`](#rg-skl-02)).
  - **Requirements**: an item whose requirements it does not meet gives none ([`RG-PERS-01`](#rg-pers-01)).
  - **Its own aura** (the variant of an act 2 mercenary) stays in its card ([`EF-PERS-10`](#ef-pers-10)).
  - **No side window** when it has no item aura. The tab then takes the whole width.
  - **Detail of an aura**: a click on the icon of an aura chooses it and highlights it in gold. Without an image, a click on its name does the same, and so do Enter / Space. Its detail then opens under the panel, which stays in view. The detail holds:
    - icon and name;
    - "Aura given by an item";
    - its type: the element of its damage in its game colour, none without one;
    - "Level" and the "Level composition": one line per item, its name a link that selects the item on the doll and opens its card;
    - no weapon-set rows.
  - **Close the detail**: "Close" / « Fermer », or a click on the chosen aura again.
  - **Forgotten**: the choice is forgotten when leaving the tab or changing character. Choosing an item keeps it.
  - **Rules**: [calculation-engine.md](calculation-engine.md#item-auras-of-the-mercenary) ("Item auras of the mercenary").

- <a id="ef-pers-12"></a>**EF-PERS-12** Floating item cards of the Overview, Character and Mercenary tabs. A click on an item opens its card over the sheet, beside the grid or the doll of the item. A click on the name of an item opens its card too, in three places: the detail of a value ([`RG-PERS-05`](#rg-pers-05)), the values of two weapons in hand ([`RG-PERS-07`](#rg-pers-07)) and the auras of the mercenary ([`EF-PERS-11`](#ef-pers-11)).
  - **Content**: the card is a column of rounded blocks. Its top band shows the portrait of the owner. Beside it, the band gives the name of the item, its owner, its place, its size and the folder of an archived owner. Under the band come:
    1. the description, never cut;
    2. the favourite lists that hold the item ([EF-FAV-03](#ef-fav-03)). An item in no list has no such block;
    3. one tab at a time: its copies, its rolls or the pieces of its set ([EF-OBJ-02](#ef-obj-02)).
  - **Place at the opening**:

    | Case | Place |
    |---|---|
    | enough room on the right of the grid | on the right of the grid, level with its top |
    | otherwise | on the left of the grid |
    | the card would pass the bottom | higher. It never opens above the bar of the tabs |
    | the place is taken by another card | shifted, so that the band of the other card stays visible |
    | the layout does not draw the item | beside the whole layout |
    | the tab has no layout (a mule) | beside the content of the tab |

  - **Move**: the user drags the card by its top band. The card stays inside the visible part of the sheet. A card taller than this part passes the bottom. Its band stays in view.
  - **A card that grows**: the content of a card can grow after the opening. This happens when the copies arrive, or when the item enters a favourite list. The card stays inside the window when it can:

    | Card | What happens |
    |---|---|
    | it passes the bottom | it goes up, just enough to show its bottom |
    | it is taller than the room | it starts at the top and passes the bottom. Its band stays in view |
    | it still fits | it keeps its place |

  - **Pin**: a button of the band keeps the card open when another item is chosen. So several cards can be open at the same time. The button is "Pin this card" / "Épingler cette fiche". On a pinned card, it is "Unpin this card" / "Détacher cette fiche".
  - **Fold**: a button of the band folds the card. A folded card takes less room. The button is "Fold the card" / "Replier la fiche". On a folded card, it is "Unfold the card" / "Déplier la fiche".

    | Part of the card | Folded card |
    |---|---|
    | the picture and the name of the item | shown |
    | the runes of a runeword, under the name | shown |
    | the name of the base, when it differs from the name of the item | shown |
    | the line with the quality, the type, the tier and the level of the item | shown |
    | the grip, the fold button, the pin and ✕ | shown |
    | in the band: the portrait, the name of the item, the owner, the place, the size and the archive folder | hidden |
    | the defence, the durability, the quantity and the requirements | hidden |
    | the line of an unidentified item | hidden |
    | the properties and the set bonuses | hidden |
    | the line of an ethereal item or of an item with sockets | hidden |
    | the list of the socketed items | hidden |
    | the favourite lists, the tabs and their content | hidden |

    - Each card folds on its own. A new card always opens unfolded.
    - The card stays folded until the user unfolds it or closes it. A move, the pin, another tab of the sheet and a scan do not unfold it.
    - The card keeps its place when the user folds it.
    - When the user unfolds it, the card goes up if it would pass the bottom of the window.
  - **Another item clicked**:

    | Case | Result |
    |---|---|
    | its card is already open | this card comes to the front and stays where it is |
    | one card without a pin is open | the new card replaces it |
    | several cards without a pin are open | the new card replaces the one opened last |
    | every open card is pinned | the new card opens in addition |

    The new card opens at its own place, not at the place of the card it replaces.

  - **Limit**: 10 cards at the same time. The next one closes the oldest card, even pinned. The limit is changed in the settings file only ([Number of floating cards](../technical/configuration.md#number-of-floating-cards)). The same limit applies to the cards of the Collection tab ([EF-COL-07](#ef-col-07)) and of the Transfer tab ([EF-DEP-04](#ef-dep-04)). Each tab counts its own cards.
  - **Close**:

    | Action | Cards closed |
    |---|---|
    | ✕ of the band | this card, even pinned |
    | Escape | all, even pinned |
    | click outside the cards | the cards without a pin |
    | another character opened | all |

    Escape closes the pinned detail of a value too. The next Escape closes the sheet ([`EF-PERS-05`](#ef-pers-05)). A menu open above the sheet closes first. A search field that has the focus and holds a text empties first. While a window is open, Escape closes no card, even when the window has lost the focus.

    A click on the bar of the tabs closes no card.
  - **Highlight**: the layout highlights the item of the card focused last. The other tabs show this item as the selected one.
  - **Keyboard**: a card takes the focus when it opens. Tab then goes through its buttons and its links. When the card closes, the focus goes back to the item in the layout.
  - **Change of tab**: the cards stay open, with their pins. A floating card that was folded stays folded.

    | Tab opened | The cards |
    |---|---|
    | Overview, Character, Mercenary | each one stands beside its item on this tab. A card moved by the user keeps its place |
    | Items | the card of the selected item is docked beside the list. It is always whole and has no fold button. Its ✕ closes it, even pinned |
    | Skills, Quests and Waypoints | none is shown. They come back with the next tab that shows them |

  - **After a scan**: the card of an item still on the character stays open, at the same place on the screen, with its pin. It shows the item as it is now. A card closes when its item is not found again on the character.

    | Item | Recognised by |
    |---|---|
    | with its own game identifier | this identifier, wherever the item is on the character |
    | compact, or with a duplicated identifier | the same content at the same place. So its card closes when the item was moved |

  - **Backup**: the read-only sheet of a character of a backup has the same cards. They have no favourite lists, and their owners are not links ([EF-RST-02](#ef-rst-02)). Escape closes all these cards. The next Escape closes the window of the sheet.

- <a id="ef-pers-13"></a>**EF-PERS-13** Windows of the Characters tab. The locations, the list and the sheet are three windows side by side. The *Shared stash* view has two windows: the locations and the sheet of the stash ([EF-COF-01](#ef-cof-01)).
  - They fill the height of the browser window. The content of each one scrolls inside its frame. A higher screen shows more rows.
  - The windows of the locations and of the list have a fixed width. An open sheet takes the rest.

- <a id="ef-pers-14"></a>**EF-PERS-14** Summary of the key values of a character, at the bottom of the Overview tab. It has five parts, in this order:

  | Part (en / fr) | Values |
  |---|---|
  | "Survival" / « Survie » | life, mana, defense |
  | "Hell res." / « Rés. Enfer » | the resistances to fire, cold, lightning and poison in Hell |
  | "Left button" / « Bouton gauche » | the skill of the left button, its level and its values |
  | "Right button" / « Bouton droit » | the same for the right button |
  | "Speed and luck" / « Vitesses et chance » | the bonuses of the items to the attack speed, the cast rate, the run/walk speed and the chance of magic items |

  - **Values**: those of the Character tab ([`EF-PERS-08`](#ef-pers-08)). The summary shows the value with the skills. When there is none, it shows the value with the items. The summary follows the weapon set shown. It also follows the auras, the active skills and the skills of the buttons that the user chooses.
  - **Speeds**: the speeds that a skill or an aura gives are not added. They keep their own lines in the advanced statistics of the Character tab ([`RG-PERS-06`](#rg-pers-06)).
  - **Colours of the resistances**: a negative one is red. One at its maximum is gold.
  - **Other colours**: those of the Character tab.
  - **Skill of a button**: the values of its card, with fewer words.

    | Skill | What the summary shows |
    |---|---|
    | Attack | no level |
    | with one weapon | the attack rating, then the damage |
    | with two weapons | the attack rating, then the damage of each weapon under its name. When the two attack ratings differ, there is one per weapon |
    | a spell | its damage, without an attack rating. With several types of damage, one line per type |
    | a damage that lasts | the damage per second, then the damage dealt at once |
    | a part of the damage dealt as another type | nothing more. This part is only on the card of the skill, on the Character tab |
    | a skill with a damage of its own | "Damage of the skill itself", after the damage of the weapons |
    | without a value | its name and its level only |

  - **Languages**: the titles of the parts and the levels are in the interface language. The names of the rows, of the skills and of the weapons are in the item language.
  - **Place**: under the inventory and the personal stash, at the right of the mercenary. In a narrow window, the columns wrap. The summary then goes under all the grids, and its parts wrap too.
  - **Read only**: a click on the summary does nothing. The detail of a value is on the Character tab.
  - **No summary**: a mule and a save that cannot be read have none. The sheet of a backup has one.

- <a id="ef-pers-15"></a>**EF-PERS-15** Simulated exchange of the two weapons in hand, in the Character tab. The hand of a weapon changes the values of the character. This simulation shows them with the two weapons exchanged. It never writes a save.
  - **Button**: it stands on the equipment doll, between the right hand and the armor. Its sign is ⇄. It is there when the weapon set shown has two weapons that the character can use ([`RG-PERS-07`](#rg-pers-07)). It is on the sheet of a backup too.
  - **Tooltip**: it says what a click does, in the interface language.

    | State | Text (en / fr) |
    |---|---|
    | no simulation | "Simulate the exchange of the two weapons: the values of this tab are computed again. Your saves are not modified." / « Simuler l'échange des deux armes : les valeurs de cet onglet sont recalculées. Vos sauvegardes ne sont pas modifiées. » |
    | simulation | "Stop the simulation: put the two weapons back in place." / « Arrêter la simulation : remettre les deux armes à leur place. » |

  - **During the simulation**:
    - each weapon is drawn in the hand of the other one;
    - all the values of the tab count the exchange: the statistics, the resistances, the advanced statistics, the skills and their details;
    - a notice under the doll says "Simulation. The two weapons are exchanged. Your saves are not modified." / « Simulation. Les deux armes sont échangées. Vos sauvegardes ne sont pas modifiées. ».
  - **Choices**: the auras, the active skills and the skills of the buttons count in the simulation as they do without it.
  - **Other tabs**: they keep the real equipment and the real values.
  - **Items**: a weapon keeps its real slot. A click on it opens its own card.
  - **Weapon set**: each weapon set is simulated apart. The simulation of a set is still there when the user comes back to it.
  - **End**: a second click puts the weapons back. The simulation of a set also stops when a new scan no longer finds two usable weapons in it. The application does not remember the simulation. A sheet opened again, or another character, starts with the real equipment.
  - **Failure**: when the simulated values cannot be read, the tab shows the real equipment and the real values. A message gives the error.

- <a id="rg-pers-01"></a>**RG-PERS-01** Items counted in the statistics "with its items": the active items of [`RG-DEP-08`](#rg-dep-08), as in the game.
  - **For the character**:
    - the items it wears, with the weapon set displayed. Set I is the tab I of the game, and set II its tab II;
    - the charms of its inventory;
    - the own set bonuses, and those of the whole set by the pieces active in that set;
    - the runeword bonuses;
    - the runes, gems and jewels in sockets;
    - the "per character level" bonuses, resolved at its level.
  - **For the mercenary**: the items it wears only.
  - **Only usable items count** (checked in the game): when the wearer does not meet the level, class, strength or dexterity of an item, the item gives nothing, not even as a piece of its set.
    - Its strength and dexterity are counted without the item's own bonus.
    - Dropping one item can make another one drop.
  - **Detail**: [calculation-engine.md](calculation-engine.md) ("Active items", "Statistics of a wearer", "Base of a mercenary").

- <a id="rg-pers-02"></a>**RG-PERS-02** Resistances.
  - **Per difficulty**: each resistance is shown for Normal, Nightmare and Hell, with the penalty of the difficulty applied to the base value plus the items:

    | Difficulty | Penalty |
    |---|---|
    | Normal | 0 |
    | Nightmare | −40 |
    | Hell | −100 |

  - **Anya's scrolls**: the base value of the character counts them. Each scroll of resistance of Anya's quest ("Prison of Ice", act 5) gives +10 to every resistance once read. It counts in every difficulty. The difficulty where it was read does not matter. The mercenary gets nothing from them.
  - **Caps**: the result is capped at 75 % plus the maximum resistance given by the items for that element, never above 95 %, and never below −100 %.

- <a id="rg-pers-03"></a>**RG-PERS-03** Passive skills, masteries and auras.
  - **Two values**: the values "with its items" never count the skills. The passive skills of the character, the passive skill of the mercenary, the auras and the active skills give a second value, "with the skills".
  - **Weapon set**: each weapon set has its own value with the skills. The level of a skill is the one that the Skills tab shows with this set. An active Battle Command raises it ([`RG-PERS-10`](#rg-pers-10)). The Skills tab does not count Battle Command.
  - **When it exists**: a statistic has a value with the skills only when a passive skill, an aura or an active skill ([`RG-PERS-10`](#rg-pers-10)) changes it.
  - **Which skills**: a passive skill counts when it asks for no weapon and its level with the items is 1 or more. A skill without a point invested counts too when the items raise it.
  - **Masteries of a weapon**: the mastery of a weapon asks for a type of weapon. It counts when the character holds a weapon of this type and can use it. With bare hands, no mastery counts. With two weapons, each weapon has its own mastery ([`RG-PERS-07`](#rg-pers-07)).
  - **What they change**:

    | Statistic | Passive skill |
    |---|---|
    | maximum stamina | Increased Stamina |
    | the four resistances | Natural Resistance |
    | defense | Iron Skin |
    | attack rating | Penetrate, and the mastery of the weapon |
    | damage | the mastery of the weapon |
    | fire damage of the items, of Holy Fire and of Enchant | Fire Mastery |
    | lightning damage of the items and of Holy Shock | Lightning Mastery |
    | advanced statistics | Warmth, Fire Mastery, Lightning Mastery, Cold Mastery |

  - **Lines of the passive skills**: some passive skills have an effect that no value of the sheet shows. A group of its own lists them under the advanced statistics of the character ([`RG-PERS-06`](#rg-pers-06)).
  - **Auras that can count**: an aura can count when it helps the character or its mercenary. It must also change a value of the sheet.

    | Where the aura comes from | Before any choice |
    |---|---|
    | the character: a skill of level 1 or more, by its points or by its items | it counts with a weapon set when the right skill button of this set holds it ([`RG-PERS-08`](#rg-pers-08)) |
    | an item of the character | it counts |
    | the mercenary, dead or alive | it counts |
    | an item of the mercenary | it counts |

    - They change the attack rating, the damage, the defense, the resistances and their maximums, the maximum stamina and some advanced statistics.
    - Blessed Aim, Resist Fire, Resist Cold and Resist Lightning also give the character a smaller bonus when they are not active. This bonus depends on the points invested ([details](calculation-engine.md#what-an-aura-gives-when-it-is-not-active)). It counts without any choice.
    - An aura can help only the character, or only its mercenary. Example: the Holy Freeze of a mercenary changes nothing for the character.
    - Rules: [Auras that act on a character](calculation-engine.md#auras-that-act-on-a-character) and [Auras that act on the mercenary](calculation-engine.md#auras-that-act-on-the-mercenary).

  - **Choice of the auras**: the user chooses the auras of the items and of the mercenary that count. The choice is under the main statistics of the Character and Mercenary tabs, in the part "Other auras" / « Autres auras ». Each aura is ticked or not.
    - A character has one active aura of its own at a time. This list does not show it. It follows the skill buttons.
    - **Auras of the list**: each tab lists an aura under two conditions. The aura has an effect on the wearer of the tab with one of the two weapon sets at least. It has a level with the weapon set shown. Examples:
      - the Holy Shock that an item gives to the character is not on the Mercenary tab;
      - the Holy Freeze of the mercenary is not on the Character tab;
      - an aura that only a weapon of the weapon set II gives is not listed while the sheet shows the weapon set I.
    - An aura that is not listed keeps its tick. It comes back in the other tab or with the other set.
    - Each line gives the name of the aura, its level and where it comes from. The last parentheses name the one who carries the aura. For an item, they also give its place on the equipment.

      | Where the aura comes from | Example (en / fr) |
      |---|---|
      | an item of the character | "Fanaticism · lvl 1 (weapon set II) · Mania (Valhara, right hand)" / « Fanatisme · niv. 1 (jeu d'armes II) · Mania (Valhara, main droite) » |
      | the mercenary | "Might · lvl 18 · mercenary (Ilzan)" / « Puissance · niv. 18 · mercenaire (Ilzan) » |
      | an item of the mercenary | "Concentration · lvl 20 · Pride (Ilzan, right hand)" / « Concentration · niv. 20 · Fierté (Ilzan, main droite) » |

    - When several items give the same aura, the line names each one with its place. It leaves out the items in the hands of the other weapon set.
    - The line does not name the items that only raise the level of an aura.
    - The level is blue when an item gives the aura.
    - The level is the one of the weapon set shown. The line names this set when the other set gives another level or does not give the aura: "lvl 30 (weapon set II)" / « niv. 30 (jeu d'armes II) ».
    - Without any aura to list, there is no block.
    - The values are always those outside town. In town, the game does not count the own aura of a mercenary. It counts the auras of the mercenary's items for the mercenary, but not for the character. A choice of auras gives the values of the town ([details](calculation-engine.md#auras-in-town)):

      | Values in town | Auras to untick |
      |---|---|
      | of the character | all the auras of the mercenary, those of its items included |
      | of the mercenary | its own aura only |

    - The choice is the same for the character, for its mercenary and for both weapon sets.
    - The same aura can come from two places. When both are chosen, only the one with the highest level acts. When only one is chosen, that one acts.
    - A change of the choice computes the values again. The former values stay until the new ones are there.
    - The browser remembers the choice, per game mode, per folder and per character. A character moved to another folder does not keep its choice.
    - A chosen aura can disappear, for example with an item. It is then ignored. It counts again when it comes back.
    - The sheet of a backup offers the same choice. It shares the choice of the character of the same name, in the same folder.

  - **Skills with a duration**: a skill that is cast counts when the user says that it is active ([`RG-PERS-10`](#rg-pers-10)). Example: Battle Orders.
  - **Left out** (limits of the application, see § 7):
    - The attack rating and the damage of Throwing Mastery. The statistics do not give the values of a thrown weapon. They count only for a throwing skill of the buttons ([`RG-PERS-08`](#rg-pers-08)).
    - The lower requirements that Levitation Mastery gives a Warlock. A line gives their percent, but the application does not apply it. The game may let him use a weapon that the application shows as unusable.
    - The auras that only act on the enemies, such as Conviction.
    - The effects of an aura that no value of the sheet shows, such as the life that Prayer gives back.
    - The length of the poison that Cleansing shortens. The formula of the game data does not give the number that the game describes.
    - The skills that give a statistic to the summoned creatures, such as Summon Resist.
    - The skills without a passive statistic in the game data, such as Skeleton Mastery or Lycanthropy.
  - **Warmth**: this skill raises the mana regeneration by its invested points only. The levels that the items add do not count, as in the game. The detail shows the invested points as the level ([details](calculation-engine.md#warmth-counts-the-invested-points-only)).
  - **Mercenary**: its values with the skills count the auras and its passive skill. Only a Barbarian with two swords has a passive skill. This skill is Iron Skin. It raises the defense of the mercenary. The skills that it casts do not count. Some skills that the character casts count ([`RG-PERS-10`](#rg-pers-10)).
  - **Interface**: the Character and Mercenary tabs show the values with the skills beside or under the values with the items ([`EF-PERS-08`](#ef-pers-08), [`EF-PERS-09`](#ef-pers-09)). The detail names the skill or the aura. For a passive skill, it gives the level. For an active aura, it gives the level and tells where the aura comes from. For an aura that is not active, it says "passive bonus" and gives the points invested, not the level. Sometimes a resistance changes for one reason alone: its maximum is higher. Its detail then names no skill and no aura.
  - **Rules**: [Passive skills in the statistics](calculation-engine.md#passive-skills-in-the-statistics).

- <a id="rg-pers-04"></a>**RG-PERS-04** Life, mana and stamina.
  - **Base**: the maxima of the save.
  - **With the items**:
    - the life, mana and stamina bonuses of the items are added;
    - not the stamina "based on character level", which the game does not add to the maximum stamina;
    - the vitality and energy given by the items are turned into life, mana and stamina by the rates of the class, as the game does ([Life, mana and stamina](calculation-engine.md#life-mana-and-stamina));
    - a percent of the maximum life or mana raises the base and the bonuses of the items. It does not raise what the vitality or the energy gives. It does not raise the bonuses "based on character level" either ([rule](calculation-engine.md#percent-of-the-life-and-of-the-mana)).
  - **With the skills**: the maximum stamina has a second value with the skill Increased Stamina or the aura Vigor ([`RG-PERS-03`](#rg-pers-03)). They give a percent of the stamina of the save and of the stamina bonus of the items. They do not raise the stamina that the vitality of the items gives. No passive skill and no aura changes the maximum life nor the maximum mana. Some [skills with a duration](#rg-pers-10) change them.
  - **For the mercenary**: the base life is that of its type and level ([Mercenaries](business-rules.md#mercenaries)).
  - **Exact formula**: [calculation-engine.md](calculation-engine.md) ("Statistics of a wearer").

- <a id="rg-pers-05"></a>**RG-PERS-05** Detail by source: a value "with its items" or "with the skills" gives its detail. The detail has one line per source. The lines add up to the value. Only a value that has a detail is underlined.
  - **Opening**:

    | Action | Detail |
    |---|---|
    | the mouse over the value | it shows. It closes when the mouse leaves |
    | a click on the value, or the focus by the keyboard | it stays open until the focus leaves it. Only one stays open at a time |
    | Escape, with the focus in the cell of the value | it closes, with every item card of the sheet ([`EF-PERS-05`](#ef-pers-05)). The sheet stays open |

  - **Item links**: in a detail that stays open, the name of an item is a link. A click opens the card of the item over the tab ([`EF-PERS-12`](#ef-pers-12)). The detail of the damage has no such link.
  - **Where**:
    - the statistics of the character, with the weapon set displayed;
    - the statistics of its mercenary;
    - for both, each resistance cell and each line of the advanced statistics.
  - **Lines, in this order**. The damage has its own lines ([`EF-PERS-09`](#ef-pers-09)).
    1. the base value. The advanced statistics have none;
    2. for a resistance of the character, the "Anya's quest" line: +10 per scroll read, the same in every difficulty;
    3. each active item, by its name in the item language: its own stats, those of its runeword and of what is in its sockets;
    4. right after the item, its own set bonuses: "<item> (set bonus)", in set green;
    5. then each whole set: "<set> (N pieces)", in the game's gold, the colour the game gives to the bonuses of a whole set (colour code `ÿc4` in the game texts);
    6. for the defense and the attack rating, what the dexterity of the items adds. The word "Dexterity" is in the item language, like the row of this statistic;
    7. for life and mana, the percent of the maximum. For the attack rating, the percent bonus of the items;
    8. in a value with the skills ([`RG-PERS-03`](#rg-pers-03)), each passive skill, then each bonus of an aura that is not active, then each active aura. For the defense, they come after the dexterity. The name is in the item language, the other words in the interface language:

       | Line | Example (en / fr) |
       |---|---|
       | a passive skill | "Levitation Mastery (level 5)" / « Maîtrise de la lévitation (niveau 5) » |
       | the bonus of an aura that is not active | "Blessed Aim, passive bonus (20 base points)" / « Tir béni, bonus passif (20 points de base) » |
       | an aura of the character | "Concentration (level 20, character)" / « Concentration (niveau 20, personnage) » |
       | an aura of an item | "Fanaticism (level 1, item)" / « Fanatisme (niveau 1, objet) » |
       | the aura of the mercenary | "Might (level 18, mercenary)" / « Puissance (niveau 18, mercenaire) » |
       | an aura of an item of the mercenary | "Concentration (level 20, item of the mercenary)" / « Concentration (niveau 20, objet du mercenaire) » |

       The base points are the points invested in the aura, without the items. The bonus depends on these points, not on the level.

    9. for a resistance, the penalty of the difficulty and the cap;
    10. a "Total" line closes the detail.
  - **Whole points**: every line is a whole number. The lines add up exactly to the value shown. The points that the decimals make go to the lines with the largest decimals ([rule](calculation-engine.md#whole-points-of-the-parts)).
  - **Text without a number**: some advanced statistics show no number, for example "Monster Fire Immunity is Sundered". Their detail only names the sources. It shows neither value nor total.
  - **Left out**: a line at 0 (the "Anya's quest" line included). A value without any line shows no detail.
  - **Charm sources**: the whole line (name and value) is coloured:

    | Source | Colour |
    |---|---|
    | a charm (small, large or grand charm, any quality) | dark blue |
    | the Hellfire Torch | orange |
    | Annihilus | yellow |

  - **Level of the mercenary's variant skill** ([`EF-PERS-10`](#ef-pers-10)): the same detail: its base level, then each item and set bonus that adds levels (+ all skills, + that skill), and a "Total" line.
  - **Computation**: [calculation-engine.md](calculation-engine.md) ("Statistics of a wearer").

- <a id="rg-pers-06"></a>**RG-PERS-06** Advanced statistics of the character and of its mercenary. They are the lines of the Advanced Stats screen of the game, with the differences below.
  - **Lines of the game**: the application shows the statistics of this screen. The strength, the life and the resistances are not on it.
  - **Lines left out by the application**: the statistics that vary with the time of day in the game. This is a choice of the application. No item of the game gives them, so no line is missing ([rule](calculation-engine.md#advanced-statistics-left-out)).
  - **Lines added by the application**: the auras, the chances to cast and the reanimations. The game does not show these lines on its screen. This is a choice of the application.
  - **Mana regeneration of the mercenary**: a weapon with the runeword Insight gives the Meditation aura to the mercenary. The game counts this aura in the line "Regenerate Mana" of the mercenary. The application does not count it.
  - **Order**: the order of the game.
  - **Text**: the text of the game, in the item language. Its value is the sum of the active items ([`RG-PERS-01`](#rg-pers-01)).
  - **Two weapons in hand**: some statistics of a weapon act on its hits only, such as the attack speed and the life stolen. They count for the weapon of the right hand only, as in the game. The other statistics of the two weapons add up. The chances to cast a spell and the reanimations of both weapons stay too. The two swords of a mercenary follow the same rule. This is deduced from the character ([details](calculation-engine.md#what-the-sheet-gives-once)).
  - **With the skills**: a passive skill, an aura or an active skill can change a line or add one. This gives a second value, apart from the sum of the items ([`RG-PERS-03`](#rg-pers-03)).
  - **Passive skills**: a group of its own gives what the passive skills of the character do and no other value shows. Example: the chance of Dodge.
    - Each skill has its name, its level with the items, then its lines. The texts are those of the game, in the item language.
    - A skill counts from level 1, by its points or by its items.
    - A skill that asks for a type of weapon counts when the character holds such a weapon and can use it. Weapon Block asks for a claw in each hand.
    - A skill that gives nothing is not listed.
    - The mercenary has no such group. Its only passive skill, Iron Skin, is in its defense.
    - Rules: [Lines of the passive skills](calculation-engine.md#lines-of-the-passive-skills).
  - **Speeds of the skills**: the passive skills, the auras that act on the wearer and the active skills ([`RG-PERS-10`](#rg-pers-10)) can give an attack speed and a speed of movement. Each of the two speeds has its line, with its detail. These speeds are not those of the items. The game has no line for them. The application does not add them to the speeds of the items. Rules: [Speeds of the skills](calculation-engine.md#speeds-of-the-skills).
  - **Critical strike and pierce**: when a passive skill of the character gives such a chance, one line groups the skills and the items.
    - The critical strike of a thrown weapon has a line of its own. Only Throwing Mastery gives it.
    - A critical strike is made of successive rolls: Critical Strike, the mastery of the weapon, then the Deadly Strike of the items. A roll only counts when the ones before it failed. The line gives the whole chance and the part of each roll.
    - A hit uses one weapon. With two weapons, each one counts its own mastery, its own Deadly Strike and its own pierce. When their chances differ, each weapon has its line, with its name. The right hand comes first. When they are the same, there is one line.
    - The chances to pierce add up, at most 100 %.
    - The game shows the part of the items alone, on two lines: Deadly Strike and Piercing Attack. It shows no total with the skills. So the whole chances are a computation of the application. They cannot be read in the game.
    - The line replaces those of the skills. It also replaces the line Deadly Strike or Piercing Attack of the items. With two weapons, these two lines are those of the right hand. They stay when the right hand has no such chance. The line of a thrown weapon does not replace Deadly Strike: this chance also acts on the hits in the hand.
    - Without such a skill, the line of the items stays among the advanced statistics. This is always the case of the mercenary.
    - Rules: [Critical strike and pierce](calculation-engine.md#critical-strike-and-pierce).
  - **Sum of 0**: a statistic whose sum is 0 has no line. A sum that the text would show as 0 has no line either. A panel without any line shows a dash.
  - **Auras**: one line per skill. The levels of the same aura are added. The line gives the name and the level of the aura. Its effect is not in the lines of the items. It counts in the values with the skills ([`RG-PERS-03`](#rg-pers-03)).
  - **Chances to cast**: one line per skill and level of the skill. The chances of the same skill at the same level are added.
  - **Reanimation**: one line per monster. The chances to reanimate the same monster are added.
  - **Weapon set**: the lines of the character follow the weapon set displayed. The mercenary has a single set. The auras of the character depend on the weapon set of the character. So the lines of the mercenary with the skills follow this set. The group of the passive skills and the chances of critical strike and of pierce follow the weapon set displayed too.
  - **Rules**: [Advanced statistics](calculation-engine.md#advanced-statistics).

- <a id="rg-pers-07"></a>**RG-PERS-07** Defense, attack rating and damage of the character. They are under its main statistics. They follow the weapon set displayed. Each one has one line. With two weapons, each weapon has its own line of attack rating and its own line of damage.
  - **Skills**: the values with its items count no skill, no mastery and no aura. The defense, the attack rating and the damage have a second value when a passive skill, a mastery, an aura or an active skill changes them ([`RG-PERS-03`](#rg-pers-03), [`RG-PERS-10`](#rg-pers-10)).
  - **Defense and attack rating**: base and with its items. Their detail gives, in this order:
    1. the base;
    2. each item, followed by its own set bonuses;
    3. each whole set;
    4. the dexterity;
    5. for the attack rating only, the percent bonus of the items ("Attack rating bonus" / « Bonus au taux d'attaque »);
    6. in a value with the skills, these lines:
       - each passive skill, with its level;
       - then each bonus of an aura that is not active, with the points invested in the aura;
       - then each active aura, with its level;
       - then each active skill, with its level.
  - **Damage**: the total of every type, on one line. It has the same look and the same detail as the damage of the mercenary ([`EF-PERS-09`](#ef-pers-09)). In a value with the skills, the detail has more lines:
    - one line for the mastery of the weapon;
    - one line for each aura, then for each active skill, that raises the physical damage;
    - one line for Fire Mastery and one for Lightning Mastery, each under its element;
    - one line for each aura that adds elemental damage, such as the fire damage of Holy Fire. This line is under the type of this damage. It comes after these lines:
      1. the items and the set bonuses;
      2. the skill damage bonus of the items;
      3. Fire Mastery or Lightning Mastery;
    - one line for each active skill that adds elemental damage, such as Enchant or Venom. This line is under the type of this damage, after the auras.
  - **Skill damage of an element**: the items can give "+x% to Cold Skill Damage". The same bonus exists for the fire, the lightning and the poison. It raises the damage of its element. It has a line under this element, after the items. With two weapons, the bonus of each weapon counts for both ([rule](calculation-engine.md#percent-of-an-element)).
    - An aura can give elemental damage, such as the fire damage of Holy Fire. The bonus raises this damage too. So do Fire Mastery and Lightning Mastery. These percents count twice in this damage ([rule](calculation-engine.md#percent-of-the-element-of-an-aura)). The game confirms it for Holy Shock.
  - **Difference with the game**: the game shows one line per skill of the two mouse buttons. When both skills are Attack, it shows two identical lines of attack rating and two identical lines of damage. When the right skill is an aura, the second damage line gives the damage of the aura itself. This is deduced from captures of a character with bare hands ([rule](calculation-engine.md#computation)). With two weapons, the game shows two lines per button, one per weapon. With one weapon or bare hands, the application shows one line of each. With two weapons, it shows two of each. The skills of the two buttons, and the damage of the aura itself, are in the block of the skills ([`RG-PERS-08`](#rg-pers-08)).
  - **Weapon that the character cannot use**: it does not count.
    - If the character can use the weapon of the other hand, only this other weapon has values. The game does the same.
    - If the character holds no weapon that it can use, it has bare hands.
  - **Two-handed sword of a Barbarian**: a Barbarian can hold this sword in one hand. Its damage depends on his other hand ([rule](calculation-engine.md#two-handed-sword-of-a-barbarian)).
    - If the other hand is empty, the sword has its two-hand damage.
    - If the other hand holds an item, the sword has its one-hand damage. This item can be a shield or a second weapon.
    - The sword keeps its one-hand damage even if he cannot use the item of the other hand. This item counts for nothing else.
  - **Bare hands**: a character has the damage of its bare hands when it holds no weapon that it can use. No mastery of a weapon raises it. An aura can raise it, or add elemental damage to it.
  - **Mastery of the weapon**: it counts for the weapons of its type. It gives the attack rating and the damage a second value, "with the skills". The detail of this value names the mastery, with its level. The table gives what the game confirms.

    | Mastery | Value with the skills |
    |---|---|
    | Blade Mastery | confirmed by the game, with one weapon and with two |
    | Claw Mastery | confirmed by the game, with two claws |
    | Levitation Mastery | confirmed by the game, with a staff |
    | Axe Mastery, Mace Mastery, Pole Arm Mastery, Spear Mastery | to check |

  - **Two weapons**: this case applies when the character holds a weapon in each hand and can use both. Each weapon then has its own attack rating and its own damage, as in the game. The weapon of the right hand comes first, as in the game.
    - What a weapon adds to the hits counts for this weapon alone.
    - The mastery of each weapon counts for this weapon alone.
    - The detail of these values has the same lines as with one weapon.
    - **Interface**: the name of each weapon is above its attack rating and its damage. A click on the name opens the card of the weapon ([`EF-PERS-12`](#ef-pers-12)). The values with the skills are beside those with the items.
  - **Save that cannot be read**: the sheet does not show these lines ([`EF-PERS-08`](#ef-pers-08)).
  - **To check in the game**:

    | Value | What is to check |
    |---|---|
    | defense | the enhanced defense of an own set bonus |
    | defense with the skills | the sum of the percent of an aura, such as Defiance, with that of Iron Skin |
    | attack rating | the percent bonus per level of the items |
    | attack rating | that the bonuses per level against demons or undead do not count |
    | attack rating with the skills | the percent of the items together with that of Penetrate |
    | attack rating with the skills | the percent of an aura together with that of the items or of a mastery |
    | attack rating and damage with an unusable weapon | that no mastery of a weapon counts |
    | damage with bare hands | that the bonus "+400 Damage" is added after the percents |
    | damage | the two-handed sword of a Barbarian with a weapon or a grimoire that he cannot use in the other hand. The game confirms the case of the shield |
    | damage of every kind | the limits of the exception for an item that gives enhanced damage and adds damage |
    | damage of the fire | the bonus "+x% to Fire Skill Damage" of the items together with Fire Mastery |
    | damage of an element | the bonus "+x% to Fire Skill Damage" or "+x% to Cold Skill Damage" of the items together with Holy Fire or Holy Freeze |
    | damage of the fire | Fire Mastery together with Holy Fire |
    | magic damage of the items | that it does not count for a normal attack |
    | attack rating and damage | Axe Mastery, Mace Mastery, Pole Arm Mastery and Spear Mastery |
    | attack rating and damage | that Levitation Mastery counts for a bow or a crossbow |
    | attack rating and damage | that Blade Mastery, Axe Mastery and Spear Mastery count for a weapon that can be thrown |
    | weapon that the character cannot use | that Levitation Mastery lets him use the weapon. The game shows lower requirements. The application does not lower them |
    | damage with the skills | the fire or the cold damage of an aura together with that of the items |
    | poison damage | a poison with two different damages |
    | poison damage | an item with a poison of its own and one in a socket |
    | poison damage | an item with several poisons, worn with another poison |
    | damage and attack rating with two weapons | the other bonuses of a weapon, such as the strength. They count for both weapons |
    | damage and attack rating with two weapons | the bonuses of a whole set. They count for both weapons |
    | damage and attack rating with two weapons | what a weapon adds to its own hits, other than the enhanced damage, the fire damage, the bonus "+400 Damage" and the percent bonus of the attack rating |

  - **Rules**: [Defense of the character](calculation-engine.md#defense-of-the-character), [Attack rating of the character](calculation-engine.md#attack-rating-of-the-character), [Damage of the character](calculation-engine.md#damage-of-the-character).

- <a id="rg-pers-08"></a>**RG-PERS-08** Skills of the two buttons of the character. The application gives the values of the two skills that a character has selected, as the Character screen of the game does.
  - **Weapon set**: each weapon set has its own left skill and its own right skill.
  - **By default**: they are the skills of the save. The character may no longer be able to use one of them. Attack then replaces it.
  - **Choice**: the user can ask for another skill on each button, among those that the button accepts. The application ignores a skill that the character cannot use there.
  - **Aura**: the aura of the right button is the active aura of the character. It changes every value with the skills of this weapon set. The values of the mercenary change too ([`RG-PERS-03`](#rg-pers-03)).
  - **Values of a skill**:

    | Skill | What is given |
    |---|---|
    | it hits with a weapon, or with bare hands | its attack rating and its damage. With two weapons, those of each weapon that the skill uses. For Berserk, the game shows the attack rating of each weapon, but only the damage of the right hand. The application shows both damages, by choice. The game shows no attack rating for some skills, such as Guided Arrow. The application then gives none |
    | Smite | the damage of the shield. The game shows no attack rating |
    | a kick: Dragon Talon, Dragon Flight | its attack rating and its physical damage alone, with boots or without. This damage has the [colour of the normal attack](calculation-engine.md#colour-of-the-damage) |
    | a kick: Dragon Tail | its attack rating and its damage, with boots or without. The damage is physical, fire, and the elemental damages of the items, the auras and the active skills, one line per type. With ethereal boots, a kick has only its attack rating |
    | a skill whose damage is not known | its attack rating when the game shows one, as for a kick with ethereal boots. Otherwise nothing, as for Hunger |
    | a skill that adds its own damage to the weapon, such as an elemental arrow | its attack rating and the total damage |
    | Leap Attack, Charged Strike, Lightning Strike, Poison Javelin, Plague Javelin, Lightning Fury | the values of the hits, and the own damage of the skill apart |
    | a spell | its damage, one line per type |
    | Holy Fire, Holy Freeze, Holy Shock, Sanctuary | the damage of the aura around the character, one line per type |
    | a spell whose damage lasts | its average damage per second. Some of these spells also deal a damage at once, such as Flame Wave. It is then given too |
    | a skill without the weapon it needs, such as Charged Strike with bare hands | no value. The application says that another weapon is needed |
    | any other skill | no value |

    The rule lists the [skills without a value](calculation-engine.md#skills-without-a-value), with the reason of each.

  - **Auras of the items**: an item can give one of the four auras above when equipped. The application gives its damage around the character too, for each weapon set. An aura that the user leaves out has no value ([`RG-PERS-03`](#rg-pers-03)). Neither has one that the right button holds at the same level or at a higher one.
  - **Detail**: each value comes with its sources, as in [`RG-PERS-05`](#rg-pers-05). A synergy has its own line, with the points invested in the other skill.
  - **Shape of a Druid**: some skills need the shape of a werewolf or of a werebear. When the character can use the skill in both, the values are those of the active shape ([`RG-PERS-10`](#rg-pers-10)). Without an active shape, they are those of the werewolf.
  - **Holy Shield**: the save does not tell whether it is active. Its damage counts in Smite only when Holy Shield is one of the active skills ([`RG-PERS-10`](#rg-pers-10)).
  - **Interface**: the block "Skills" / « Compétences » of the Character tab, under the equipment doll. It has one card per button, for the weapon set shown.
    - **Card**: the icon, the name and the level of the skill, the points invested in it, then its values. The level is the one that the values count. An active Battle Command raises it ([`RG-PERS-10`](#rg-pers-10)). A sentence replaces the values when there is none. For an aura, a sentence says that it is active.
    - **Auras of the items**: an item can give an aura that deals a damage around the character, such as Holy Shock. Such an aura has its own card "Aura", after those of the two buttons. The card gives the name of the aura, its level and its damage, one line per type, with their sources.
      - A sentence says what the damage is: "Damage around the character. The maximum is for the closest enemies." / « Dégâts autour du personnage. Le maximum vaut pour les ennemis les plus proches. »
      - The card shows only an aura that counts with the weapon set shown. The user removes it by unticking the aura in "Other auras" ([`RG-PERS-03`](#rg-pers-03)).
      - Sanctuary is an exception. It changes no value of the sheet, so "Other auras" has no checkbox for it. So the user cannot remove its card ([rule](calculation-engine.md#aura-that-an-item-gives)).
      - The right button can hold the same aura, Sanctuary included. The aura with the highest level acts. At the same level, it is the one of the button. When the button wins, the card of the item does not show.
      - There is no other skill to choose on this card.
    - **Active skill that changes the values**: a sentence above the values tells what they count. For Smite, it tells whether they count Holy Shield. For a skill that a Druid can use in both shapes, it names the shape that counts. It also names the block where the user chooses.
    - **Menu**: a click on the skill opens the skills that the button accepts. They are in groups: Attack and the throws, each tree of the class, then the skills that come only from the items. Their levels count the items, but not Battle Command.
    - **Keyboard**: the arrows or Tab go from skill to skill, Enter chooses, Escape closes the menu.
    - **Way back**: the link "Back to the skills of the game" / « Reprendre celles du jeu » gives the buttons of both weapon sets back to the save. It also makes all the active skills of the character inactive ([`RG-PERS-10`](#rg-pers-10)). Its tooltip says so. Those of the mercenary stay. The link shows when a skill was changed or when an active skill is ticked. It changes neither the choice of the auras nor the cards of the auras of the items.
    - **Memory**: the browser remembers the choices for each character.
    - **Mule**: its sheet has no such block.
    - **Sheet of a backup**: the block is there too, with the same choices.
  - **Rules**: [Skills of the two buttons](calculation-engine.md#skills-of-the-two-buttons) and [Values of a selected skill](calculation-engine.md#values-of-a-selected-skill).
- <a id="rg-pers-09"></a>**RG-PERS-09** Skills of the mercenary. The application gives the values of the skills of a mercenary. The type and the experience of the mercenary must be known.
  - **List**: all the skills of its type, with their levels. The items that it wears raise these levels.
  - **Attack skill**: one skill at a time has its values. Without a choice, it is the first one that deals damage. The weapon and the items do not change this default skill. Example: a rogue without a bow shows its first arrow skill. The application then says that this skill needs another weapon. When no skill deals damage, the default skill is the first one of the list.
  - **Choice**: the user can ask for another skill of the mercenary. The application ignores a skill that the mercenary does not have. The save holds no choice for a mercenary.
  - **Aura**: it is always active, so there is nothing to choose. The application gives the damage that Holy Freeze deals around the mercenary. The other auras have no damage. The user can [count this aura or not](#rg-pers-03) in the statistics. This choice does not change the damage around the mercenary.
  - **Values**: they are those of a skill of a character ([`RG-PERS-08`](#rg-pers-08)). They start from the attack rating and from the damage of the mercenary. The auras that act on it count.
  - **Weapon sets**: the mercenary has one set of weapons. Its values can still differ with the weapon set of the character, because the auras of the character differ.
  - **Limit**: an item of the mercenary can raise the damage of an element, such as "+x% to Fire Skill Damage". A skill of this element then has no damage. An arrow keeps its attack rating.
  - **Interface**: the block "Skills" / « Compétences » of the Mercenary tab, under the equipment doll. It looks like the one of the character ([`RG-PERS-08`](#rg-pers-08)). Its values follow the weapon set of the character shown.
    - **Card "Attack" / « Attaque »**: the attack skill. A click on it opens the attack skills of the mercenary.
    - **Card "Aura"**: the aura, without a menu. A sentence says that it is always active. A mercenary without an aura has no such card.
    - **Level**: the level that the values count, then the level without the items in parentheses. The first one counts the items and an active Battle Command of the character.
    - **Way back**: the link "Back to the default skill" / « Revenir à la compétence par défaut ». It shows only when another skill is chosen. It changes neither the skills of the character nor the active skills of the character and of the mercenary.
    - **Memory**: the browser remembers the choice with those of the character. Another mercenary may not have the chosen skill. The card then shows the default skill.
    - **Mule**: its sheet has no such block.
  - **To check in the game**: every value. The game does not show the attack rating of a mercenary.
  - **Rules**: [Skills of the mercenary](calculation-engine.md#skills-of-the-mercenary).

- <a id="rg-pers-10"></a>**RG-PERS-10** Skills with a duration. A character can cast some skills on itself, such as Battle Orders or Fade. They change its values for some time. The save does not tell which ones are active.
  - **List**: the skills that the character can have active and that change a value of the sheet. They come from its points or from its items. An item can also cast a skill by itself or hold it in charges. Example: Fortitude casts Chilling Armor.

    | Skill | Condition to be in the list |
    |---|---|
    | every skill | it has a level of 1 or more with one of the two weapon sets |
    | Holy Shield | the character holds a shield with the weapon set shown |
    | a hex of the Warlock | the character holds a weapon other than a claw with the weapon set shown |
    | Frenzy | the character holds a melee weapon in each hand with the weapon set shown |
    | Feral Rage, Maul, Mark of the Wolf, Mark of the Bear | the skill of the shape that they ask for is in the list |
    | a skill that an item casts by itself, on an attack, on striking, on a kill or when struck | the item counts for the character: it wears the item and can use it, or it carries the charm |
    | a skill that an item holds in charges | the same. The item has a charge left |

  - **Skill of the character and of an item**: the list offers both. They cannot be active together. The user chooses one of them. The line of the item gives the name of the item, what casts the skill and the chance.

  - **Before any choice**: none is active.
  - **Choice**: several skills can be active together. The choice holds for the character, for its mercenary and for both weapon sets. The application ignores a skill that is not in the list.
  - **Level**: a skill stays active after a change of weapons. The application takes the highest level that the two weapon sets give. Example: Call to Arms in the weapon set II gives its Battle Orders to both sets.
  - **Difference with the game**: the game keeps the level of the weapon set in hand at the cast. The save does not tell this set. So the application can show a higher value than the game. This happens when the skill was cast with the weaker set ([rule](calculation-engine.md#weapon-set-that-gives-the-level)).
  - **Level of a skill that an item casts**: it is the level that the item gives. Nothing raises it. When several items cast the same skill, the highest level counts.
  - **Skills that exclude each other**: some skills cannot be active together, such as Fade and Burst of Speed. The application tells which ones. When the choice holds two of them, the first one of the list counts.
  - **Shape**: Feral Rage, Maul and the two marks have no effect without their shape.
  - **What they change**: every value with the skills ([`RG-PERS-03`](#rg-pers-03)). They also change:
    - the maximum life and the maximum mana;
    - the speeds of the advanced statistics ([`RG-PERS-06`](#rg-pers-06));
    - the values of the selected skills ([`RG-PERS-08`](#rg-pers-08)).
  - **Mercenary**: Shout, Battle Orders and Battle Command also change its values. The other skills of the character do not.
  - **Skills that the items of the mercenary cast**: the application offers them in a list of their own. Example: Treachery casts Fade and Venom.
    - The list holds the skills that an item worn by the mercenary casts on an attack, on striking, on a kill or when struck. The mercenary must be able to use the item.
    - The skills that an item holds in charges are not in the list. A mercenary does not use them.
    - None is active before any choice. The skills that exclude each other follow the same rule as for the character.
    - An active skill changes the values of the mercenary alone. Its level is the one that the item gives.
    - The points and the masteries of the character do not count.
    - The active skills of the character that reach the mercenary count too. The same skill can come from the character and from an item of the mercenary. It then counts once, at the highest level.
    - Without a mercenary or without such an item, the list is empty.
  - **Detail**: each active skill has its own line, with its name and its level ([`RG-PERS-05`](#rg-pers-05)).
  - **Length of a poison**: an active Venom makes a poison last 0.4 second. The application gives a length under one second in tenths of a second.
  - **Left out**:
    - the skills whose effect has no value on the sheet, such as Bone Armor ([list](calculation-engine.md#skills-with-a-duration-without-a-value));
    - the skills that an item casts at a new level or at the death.
  - **Interface**: the block "Active skills" / « Compétences actives » of the Character tab, under the choice of the auras. It has one line per skill of the list.
    - **Line**: the name of the skill, then its level. When the level comes from the weapon set that is not shown, the line names this set: "Battle Orders · lvl 6 (weapon set II)".
    - **Skill of an item**: when an item casts the skill or holds charges of it, the line names the item, then what triggers the skill. Example: "Chilling Armor · lvl 15 · Fortitude, 20% when struck" / « Armure de gel · niv. 15 · Fortitude, 20 % quand vous êtes touché ». When the character has the skill too, there are two lines. The one of the character comes first, then the one of the item. Only one of the two can be active.

      | What triggers the skill | English | French |
      |---|---|---|
      | an attack | "20% on attack" | « 20 % à l'attaque » |
      | a hit on an enemy | "35% on striking" | « 35 % en touchant » |
      | the death of an enemy | "30% on kill" | « 30 % en tuant » |
      | a hit on the character | "20% when struck" | « 20 % quand vous êtes touché » |
      | the player, with the charges of the item | "charges" | « charges » |

    - **Tooltip of the title**: "The save does not tell which skills are active. Choose the ones to count." / « La sauvegarde ne dit pas quelles compétences sont actives. Choisissez celles à compter. »
    - **Control of a line**:

      | Skill | Control |
      |---|---|
      | it excludes no skill of the block | a checkbox |
      | it excludes another skill of the block | a radio button, in the group of these skills |
      | it needs a shape (Feral Rage, Maul, Mark of the Wolf, Mark of the Bear) | a checkbox under the line of its shape |

    - **Group**: the skills that exclude each other are together in a frame, under the checkboxes. Its first choice is "None" / « Aucune », or « Aucun » for the hexes. This choice makes every skill of the group inactive.
    - **Heading of a group**: it names the group, then gives the rule.

      | Skills | English | French |
      |---|---|---|
      | Frozen Armor, Shiver Armor, Chilling Armor | "Cold armors: only one at a time" | « Armures de froid : une seule à la fois » |
      | Burst of Speed, Fade | "Shadow disciplines: only one at a time" | « Disciplines de l'ombre : une seule à la fois » |
      | Werewolf, Werebear, Delirium | "Shapes: only one at a time" | « Métamorphoses : une seule à la fois » |
      | the three hexes | "Hexes: only one at a time" | « Maléfices : un seul à la fois » |
      | the same skill from the character and from an item, outside these groups | "Venom: only one source at a time" | « Venin : une seule source à la fois » |
      | another group | "Only one at a time" | « Une seule à la fois » |

    - **Shape in the block**: ticking a skill that needs a shape also chooses this shape. Leaving the shape unticks the skill. When the character has only one of the two shapes, this shape has a checkbox. The rules are the same.
    - **Two skills of a group in the choice**: this happens after these steps:
      1. A skill leaves the list.
      2. The user picks another one of its group.
      3. The first skill comes back.

      The application then selects the one that comes first in the list.
    - **Skill without its shape in the choice**: the choice of the browser can hold a skill without the shape that it needs. The line of the skill is then ticked and greyed. It gives the reason: "Needs Werewolf active" / « Demande Hurleur nocturne actif ».
    - **Mercenary tab**: the block "Active skills of the character" / « Compétences actives du personnage » offers only the skills that change the values of the mercenary.
    - **Skills that the items of the mercenary cast**: the Mercenary tab has a second block, "Active skills of the mercenary" / « Compétences actives du mercenaire ». Example: the Fade and the Venom of Treachery.
      - It works like the block of the character. It has the same lines, the same groups and the same memory.
      - It has a choice of its own. This choice changes only the values of the mercenary.
      - When a hit on the mercenary triggers the skill, the text is "20% when struck" / « 20 % quand il est touché ».
      - The weapon set is never named, because the mercenary has only one.
      - Without such an item, there is no second block.
    - **Change**: the application computes the values again. The former values stay until the new ones are there.
    - **Memory**: the browser remembers the choice, per game mode, per folder and per character. The sheet of a backup shares it, as for the auras ([`RG-PERS-03`](#rg-pers-03)).
    - **Untick them all**: the link "Back to the skills of the game" of the Character tab unticks all the active skills of the character ([`RG-PERS-08`](#rg-pers-08)). The ones of the mercenary stay ticked. The user unticks them in their block.
    - **Skill that disappears**: a skill can leave the list, for example with its item. It is ticked again when it comes back.
    - **Nothing to choose**: without a skill in the list, there is no block.
  - **To check in the game**: these rules come from the game data. The game confirms these points for Enchant:
    - its attack rating;
    - its fire damage together with Fire Mastery;
    - the red of the damage.

    It confirms these values for other skills:
    - the life, the mana and the stamina with Battle Orders;
    - the defense with Shout, Holy Shield, Cloak of Shadows and the three cold armors;
    - Battle Command, when it is cast before the other skills;
    - the damage with Venom, together with the poison and the poison skill damage of the items;
    - the attack rating with Hex Bane;
    - the life with Consume.

    It also confirms these points for the skills of the items:
    - the defense of the Chilling Armor that Fortitude casts;
    - the poison of the Venom that Arachnid Mesh holds in charges;
    - the level that the item gives. The bonuses to the skills do not raise it. This holds for a cast and for the charges.

    The other rules are to check, among them:
    - Battle Command, when it is cast after another skill;
    - the synergies and the masteries that count for the skill of an item;
    - the two marks of Metamorphosis;
    - Delirium;
    - the skills that the items of the mercenary cast, except Venom and Fade. The game confirms these two.
  - **Rules**: [Skills with a duration](calculation-engine.md#skills-with-a-duration).

- <a id="rg-que-01"></a>**RG-QUE-01** State and reward of a quest (feature "Quests and waypoints", Backlog task TASK-13). The rules of the states and rewards are to be confirmed in the game.
  - **Tab**: **Quests and Waypoints** of the character sheet ("Quêtes et points de passage" in French), not for mules:
    - two views, the quests and the waypoints. A choice at the top of the tab switches them. The tab opens on the quests;
    - by the name of each view, the number done over the total: "Quests 54 / 81". It counts the three difficulties together;
    - one block per act. It has one row per quest, with its icon, or one row per waypoint;
    - one column per difficulty: Normal, Nightmare, Hell.
  - **State**, in each difficulty:

    | State | When |
    |---|---|
    | **done** | the save marks it completed, or its requirements met |
    | **started** | the save holds anything else for it |
    | **not started** | otherwise |

    A waypoint is activated or not. In both views, what is done is dimmed. What is left stands out.

  - **Reward not collected yet**, shown:
    - Charsi's imbue (Tools of the Trade);
    - Larzuk's socket (Siege on Harrogath);
    - Anya's personalization of an item (Betrayal of Harrogath; to be confirmed in the game);
    - Anya's scroll of resistance not read (Prison of Ice, done);
    - a reward to collect from the quest giver, for any other quest whose requirements are met.
  - **Bits of the save**: [business-rules.md](business-rules.md) ("Quests and waypoints").

- <a id="rg-que-02"></a>**RG-QUE-02** Summary and detail of the quests. They are in the side window of the **Quests and Waypoints** tab ([`EF-PERS-05`](#ef-pers-05)).
  - **Summary**, shown by default:
    - the rewards to collect: quest and reward, per difficulty;
    - then the unfinished quests: started or not started, per difficulty;
    - a difficulty never started is summed up in one line ("27 quests not started");
    - a part with nothing to show says so ("All rewards have been collected", "All quests are completed").
  - **Detail**: a click on a quest row, or Enter / Space on it, selects it and shows there:
    - its icon, name and act;
    - what the quest gives and who gives it (deduced from the game, to be checked by the user; list in [business-rules.md](business-rules.md), "What each quest gives");
    - its state and reward in each difficulty, in words.
  - **Waypoints**: the summary is the same in both views.
  - **Legend**: it explains the marks of the view shown. It is under the summary or the detail.
  - **Back to the summary**: the "Summary" button, or a click on the chosen row again.
  - **Forgotten**: the choice is forgotten when showing the other view, leaving the tab or changing character.

- <a id="rg-skl-01"></a>**RG-SKL-01** Skill trees (feature "Skill trees", Backlog task TASK-15).
  - **Tab**: **Skills** of the character sheet (« Compétences » in French), between **Mercenary** and **Quests and Waypoints**, not for mules. It shows the three skill trees of the class as in the game.
  - **A tree**: a grid of 6 rows × 3 columns, with the icon of each skill at its place.
    - An arrow comes from each prerequisite. It starts under the name of the prerequisite.
    - No name covers another name. No arrow is drawn over a name.
    - The arrow is grey when the skill it leads to has no point invested, even when items give it a level.
  - **Layout**: the trees side by side, over the whole free room of the tab. The third goes below the first two on a narrow window. The levels follow the weapon set chosen in the bar under the tabs ([`EF-PERS-05`](#ef-pers-05)).
  - **Name** of each skill, under its icon.
  - **Level square**, on the corner of each icon:

    | Level of the skill | Shown |
    |---|---|
    | equal to the points invested | square in the normal colour |
    | raised by items | square in **blue** |
    | from items only, no point invested | dashed square, icon half-dimmed |
    | 0 | no square, skill dimmed, like an unlearned skill in the game |

  - **Skills from items**: the skills that items give outside the class (Teleport of Enigma on a Barbarian) are shown in a frame below the trees, like a tree ("Skills from items").
    - Each shows its icon, level square and name.
    - Only those with a level for the weapon set displayed. The frame is hidden when none has one.
    - An aura given by an item ("Level 1 Fanaticism Aura When Equipped") is shown there too, at the level written on the item, with the mention "Aura" under its name.
  - **Composition of a level** ([`RG-SKL-02`](#rg-skl-02)): the tab gives it for the weapon set displayed. It gives it for the skills of the trees, the skills from items and the auras from items.

    | The user | What happens |
    |---|---|
    | puts the pointer on the level | a bubble shows the composition, without links |
    | moves the pointer off the level | the bubble closes |
    | puts the pointer on a level without a source | no bubble |
    | clicks the level or the icon of a skill not chosen yet | the side window shows the detail of the skill ([`RG-SKL-03`](#rg-skl-03)). It holds the same composition, with its links |
    | clicks the level or the icon of the chosen skill | the side window goes back to the summary |

    The bubble opens beside the level. The edges of the sheet do not cut it when the visible part of the sheet has room for it. A bubble too high passes the bottom edge. A bubble too wide passes the right edge.
  - **Languages of the tab**:

    | Language | Texts |
    |---|---|
    | item language | the texts that come from the game: tree and skill names, the element of a skill, the item names and set-bonus lines of the compositions |
    | interface language | the tab name, the choice of the weapon set, the "Summary" button, the summary titles and labels, the detail labels (Type, Required level, Prerequisites, Points invested, Level with each weapon set, the composition heading, "Given by items") |

- <a id="rg-skl-02"></a>**RG-SKL-02** Level of a skill: with the weapon set displayed, the points invested plus the skill bonuses of the items the character can use. These are the same items and set bonuses as its statistics ([`RG-PERS-01`](#rg-pers-01)).
  - **Bonuses counted**, the partial and full set bonuses included (the "+3 to Sorceress Skill Levels" of the full Tal Rasha's Wrappings):
    - + all skills;
    - + skills of its class;
    - + skills of a tree of its class;
    - + skills of an element, of any class (Magefist's "+1 to Fire Skills");
    - + a single skill;
    - + a skill of any class.
  - **A skill without points** is only raised when at least one bonus names it (a single skill, or a skill of any class). Its level is then the sum of every bonus that applies to it: all skills, skills of its class, of its tree and of its element included. With no bonus naming it, it stays at 0.
  - **Composition**: the points invested ("Base"), then each item or set bonus that adds levels, adding up to the level.
    - The line of a charm is coloured as in the detail of a statistic ([`RG-PERS-05`](#rg-pers-05)).
    - An own set bonus is in set green, a whole set in the game's gold.
  - **Aura from an item**: an aura that an active item gives when equipped ("Level 1 Fanaticism Aura When Equipped") is listed among the skills from items, even for a skill of the class.
    - Its level is the level of the item alone: no skill bonus raises it.
    - The levels of a same aura given by several items add up, its composition one line per item.
  - **Rules and sources**: [calculation-engine.md](calculation-engine.md), "Skills and auras", and [business-rules.md](business-rules.md), "Skills".

- <a id="rg-skl-03"></a>**RG-SKL-03** Summary and detail of the skills. They are in the side window of the **Skills** tab ([`EF-PERS-05`](#ef-pers-05)). This tab never shows the card of an item.
  - **Summary**, shown by default:
    - the points invested per tree and in total;
    - then the skill bonuses of the items for the weapon set displayed, one line per bonus with the item or set that gives it, or a line saying there is none;
    - an item aura is worded as in the game: "Level 1 Fanaticism Aura When Equipped";
    - a bonus is listed even when no point is invested in the skills it would raise;
    - the line of a bonus given by a charm is coloured as in the detail of a statistic ([`RG-PERS-05`](#rg-pers-05)). An own set bonus is in set green, a whole set in the game's gold.
  - **Detail**: a click on the icon or on the level of a skill chooses it. Enter / Space on the icon does the same. The side window then shows:
    - icon, name and tree, or "Given by items", or "Aura given by an item" for an item aura (without points invested);
    - its type: the element of its damage (fire, cold, lightning, poison or magic), in the game colour of that damage. No type for a skill without such damage;
    - required level and prerequisites;
    - points invested;
    - level with weapon sets I and II, the displayed one highlighted;
    - the composition of the displayed level. A skill at level 0 has none.
  - **Back to the summary**: "Summary" / « Résumé », or a click on the chosen skill again.
  - **Forgotten**: the choice is forgotten when leaving the tab or changing character.
  - **Item links**: in the summary and in the composition, the name of an item is a link. A click opens the **Items** tab with that item selected and its card shown, as the rows of the set and unique panels. A whole-set bonus is not a link.

### 4.3 Mules and free room

- <a id="ef-mule-01"></a>**EF-MULE-01** A character is a mule if its name matches the mule pattern. The pattern is the setting "Mule pattern" of ⚙ Settings ([settings](../technical/configuration.md#settings-editable-in-the-interface-settingsjson)). It is a case-insensitive regular expression, `^(Mule|Toto)` by default. An empty pattern means there are no mules.

- <a id="ef-mule-02"></a>**EF-MULE-02** A mule's sheet hides the equipment and the mercenary. Its Overview shows a free-room strip:
  - the number of free cells out of 140 (inventory out of 40, personal stash out of 100);
  - the number of items of each common size (1×1, 1×2, 1×3, 2×1, 2×2, 2×3, 2×4) that can still be stored, after "Room left for:" / "Place pour :";
  - a help line, always visible: "How many more items of each size still fit. Hover a size to see where." / "Nombre d'objets de chaque taille qui tiennent encore. Survolez une taille pour voir où."

- <a id="ef-mule-03"></a>**EF-MULE-03** Hovering a size, or focusing it with the keyboard, draws its counted spots in the layout. Each spot has a thick dashed green outline and a very light green fill. The grid stays visible underneath.

- <a id="ef-mule-04"></a>**EF-MULE-04** Room search: the "Free space" / "Place libre" list keeps only the mules of the current folder where the chosen size still fits.
  - The mules are sorted from the most free to the least free. The "Sort" list is disabled during the room search.
  - A card shows the shape of the size and "N free spots" / "N places libres".
  - A row shows the shape and the number alone, after the class and the level. Its tooltip gives the full sentence.
  - When no mule has room, the list says "No mule has room for a 2×2 item." / "Aucune mule n’a de place pour un objet 2×2.", with the chosen size.
  - When the filter by name hides every mule that has room, the list says "No character matches." / "Aucun personnage ne correspond." instead.

- <a id="rg-mule-01"></a>**RG-MULE-01** The computation takes into account the real size and position of each item.
  - Hidden items ([RG-OBJ-01](#rg-obj-01)), not listed, still occupy their cells.
  - Each size is counted on its own, by packing from the top-left corner.
  - The computation serves these places:

    | Place | What it gives |
    |---|---|
    | the sheet of a mule ([EF-MULE-02](#ef-mule-02)) | the free cells and the room left per size |
    | the room search ([EF-MULE-04](#ef-mule-04)) | the room left for one size |
    | the tab "Mules" of the overlay ([EF-OVL-10](#ef-ovl-10)) | the free cells, the room left for one size and its spots |
    | the Transfer tab, for a character that is a mule or not ([EF-DEP-04](#ef-dep-04)) | the free cells and the room left per size |
    | the Transfer tab, for each tab of a shared stash and for all of them together | the free cells only |
    | the Overview of the shared stash sheet, for the same tabs ([EF-COF-02](#ef-cof-02)) | the free cells only |

### 4.4 Shared stashes

- <a id="ef-cof-01"></a>**EF-COF-01** The *Shared stash* entry of the left menu opens the sheet of the shared stash at once. There is no list to choose from.
  - A game mode has one shared stash. The sheet shows the one of the mode shown ([`RG-MOD-01`](#rg-mod-01), [`RG-MOD-07`](#rg-mod-07)). It is a `.d2i` file of the saves folder.
  - The sheet takes the whole width beside the menu.
  - It has no ✕. Another entry of the menu leaves it.
  - Escape does not close the sheet. It still closes what is open over the sheet: a window, a menu or the item cards. All the item cards close at once. The item is then no longer selected.
  - Without a shared stash, the view says so.

- <a id="ef-cof-02"></a>**EF-COF-02** Sheet of a shared stash. It has a header, then tabs, like the character sheet ([EF-PERS-05](#ef-pers-05)).
  - **Header**:
    - the name of the stash;
    - its number of tabs and of items;
    - its total gold (sum of the tabs);
    - the date of its last change. The tooltip of this line gives the name of the file.
  - **Tabs**: each one gives its number of items. The sheet opens on the Overview.

    | Tab | What it shows |
    |---|---|
    | Overview / « Vue d'ensemble » | the grids of the normal tabs of the stash, all together |
    | Items / « Objets » | the list of the items of these tabs |
    | Runes / « Runes », Gems / « Gemmes », Materials / « Matériaux » | the stacks ([EF-COF-03](#ef-cof-03)). Only a stash of Reign of the Warlock has these tabs |

  - **Filter**: a text, shared by every tab. It follows the rules of the filter of the character sheet ([EF-PERS-05](#ef-pers-05)). "œ" and "oe" are the same text there too, and so are "æ" and "ae". The apostrophes `’` and `'` are the same too ([business-rules.md](business-rules.md#ligatures-in-the-searched-text)).

    | Tab | Items that do not match |
    |---|---|
    | Overview | they are dimmed, and can still be clicked |
    | the others | they leave the list |

  - **Result of the filter on the Overview**: a sentence beside the field gives the number of items found. It also names the tabs of the stash that hold them.
    - English: "2 items found: Tab 1, Tab 5. The others are dimmed."
    - French: « 2 objets trouvés : Onglet 1, Onglet 5. Les autres sont estompés. »
    - When nothing matches: "No items" / « Aucun objet ».
  - **Legend of the Overview**: the legend of the character sheet, without "Requirements not met". No requirement is red in a shared stash.
  - **Grids of the Overview**: one 10 × 10 grid per normal tab, even an empty one. The tabs are numbered as in the game. The title of each grid gives its number of items and its number of free cells. The items cannot be dragged there.
  - **List of the Items tab**: the items, in one group per tab of the stash. The groups are collapsible, and their state is remembered. No group is collapsed by default. A search expands every group. Each row gives the place of the item: "column 3, row 2" / « colonne 3, ligne 2 ». The row of a stack also gives its quantity.
  - **Item asked for by another screen**: the sheet empties the filter. It opens the Items tab and expands the group of the item. This expansion is not remembered. For an item of the Runes, Gems or Materials tab, the sheet opens that tab instead.
  - **Unknown place**: the application may not know the place of an item. No grid shows this item. In the Items tab, each unknown place has its own group. These groups come after those of the tabs of the stash. Their rows give no place.
  - **Card of the selected item**:

    | Tab | Card |
    |---|---|
    | Overview | a floating card, beside the grid of the item. It works as on the character sheet ([EF-PERS-12](#ef-pers-12)) |
    | Items | a card docked at the right of the list. Its ✕ or Escape closes it |
    | Runes, Gems, Materials | none |

  - **Scroll**: the sheet has the height of the browser window.

    | Tab | What scrolls |
    |---|---|
    | Overview | the whole sheet, when the grids do not fit |
    | Items | the list and the docked card, each apart |
    | Runes, Gems, Materials | the list only |

    In a very low window, the list keeps a minimum height. The whole sheet then scrolls in every tab.

- <a id="ef-cof-03"></a>**EF-COF-03** The materials tab of the stash is presented as three tabs:
  - **Runes**, from El to Zod;
  - **Gems**, by stone then by quality;
  - **Materials**, by subcategory: keys, organs, essences and token, shards, statues.

  An item type without a place in these orders comes last, under "Other" / "Autres". The item types of this group are sorted by name. The order is the alphabetical order of the browser.

  Each item type has its icon and its quantity, each subcategory and each tab has its total. Empty stacks are ignored.

- <a id="ef-cof-04"></a>**EF-COF-04** The Overview and Items tabs share the selected item, as on the character sheet. The item stays selected when another tab of the sheet is opened.
- <a id="ef-cof-05"></a>**EF-COF-05** Keyboard navigation in the Items tab of the stash sheet, as on the character sheet ([EF-PERS-06](#ef-pers-06)):
  - ↑ / ↓ move through the items of the expanded groups, in the displayed order, from one group to the next;
  - the selection stops at the first and at the last item;
  - the list scrolls, and the item card follows;
  - after a click on the title of a tab of the stash, with no item chosen, the arrows go on from this tab;
  - the stacks of the Runes, Gems and Materials tabs are not walked through: they cannot be selected;
  - the arrows also work from the filter field, where typing still works.

### 4.5 Item description

- <a id="ef-obj-01"></a>**EF-OBJ-01** Each item is described as in the game, in the item language:
  - name according to quality: inferior, normal, superior, magic, rare, set, unique, crafted, tempered (*Reign of the Warlock*), runeword;
  - name written in the colour of its quality, as in the game;
  - the name of a rune is orange on every screen (lists, layouts, item cards, tiles, Collection tab). Gems and other normal items stay white;
  - in a grid, the cell of a rune keeps the white border of a normal item;
  - base type and tier (normal, exceptional, elite);
  - defence, durability, quantity, required level ([`RG-OBJ-02`](#rg-obj-02));
  - properties, with those of the gems, runes and jewels in its sockets, identical properties summed as in the game;
  - set bonuses;
  - socketed items (with the runes of a runeword in socket order), ethereal, number of sockets.

- <a id="rg-obj-02"></a>**RG-OBJ-02** The required level is the game's own.
  - **Level of the item itself**, by quality:

    | Quality | Required level |
    |---|---|
    | magic | the highest of its prefix, suffix and automagic affix |
    | rare | the highest of its affixes and its automagic affix |
    | crafted | its highest affix + 10 + 3 per affix, at most 98 |
    | unique, set | the level of their row |

  - **Then the highest** of this level and of:
    - the base;
    - each socketed item (same rule);
    - each skill carried: its level, +6 for a skill of any class.
  - **Then**, plus the stat "required level +x", at least 0.
  - **Affixes**: an affix counts its general level, never the lower level of its own class. An unknown affix is ignored.
  - **No effect**: identification and ethereal change nothing.

- <a id="rg-obj-03"></a>**RG-OBJ-03** The required strength, dexterity and class are the game's.
  - **Strength and dexterity**:
    1. the requirement of the base, from the game's tables of the bases;
    2. changed by the "Requirements ±x%" / "Conditions requises : ±x%" of the item, of its runeword and of the jewels, runes and gems in its sockets (truncated toward 0);
    3. then 10 less for an ethereal item, at least 0;
    4. then the highest with its socketed items.

    No requirement when 0. The game confirms the order of steps 2 and 3, and the −15 % of a Hel rune in a body armour. Two cases are still to check:
    - a Hel rune in the socket of an item without a runeword;
    - the −15 % of a Hel rune in a helm or a shield.

    The detail is in [Required strength and dexterity](business-rules.md#required-strength-and-dexterity).
  - **Class**: the class the type of the base is restricted to (Amazon bows, spears and javelins, sorceress orbs, necromancer heads, paladin shields, barbarian helms, druid pelts, assassin claws, warlock items…), named in the item language.
  - **Shown**: the card of the item shows them ([`EF-OBJ-05`](#ef-obj-05)). Fields of the API: [data-model.md](../technical/data-model.md).
  - **Move warnings**: the strength and dexterity warnings of the move compare with these values ([`RG-DEP-08`](#rg-dep-08)).

- <a id="ef-obj-02"></a>**EF-OBJ-02** The sheet comes with the item's size in the inventory. The copies of the item, its [rolls](#ef-obj-07) and its set follow. Each one has its tab. One tab shows at a time.

  | Tab | When it exists | What it shows |
  |---|---|---|
  | "Copies" / "Exemplaires" | the item is a unique, a runeword, or a set piece owned several times | the box of the copies |
  | "Rolls" / "Tirages" | the item has at least one roll | the box of the rolls ([EF-OBJ-07](#ef-obj-07)) |
  | "Set" / "Ensemble" | the item belongs to a set | the box of the set |

  - The first tab of the item is open. The user can choose another one. The chosen tab stays open for the next item, when this item has it too. It also stays for the next card that opens. The other cards already open keep their own tab.
  - With a single tab, there is no tab bar. Its box shows at once.
  - In the Transfer tab of the application, the card only shows the rolls.
  - A mule has the badge "Mule" after its name, in the copies and in the set.

  The boxes:
  - Every box of the copies has the title "Copies" / "Exemplaires". The number of copies is on the right;
  - **Set**: all the pieces of the set and the number of pieces owned. Each piece shows its holders and its location, archives included.
  - **Copies of a set piece** owned several times: its copies and their holders. A single copy has no such box, because the band of the card already tells where it is.
  - **Copies of a unique**: all its copies and their holders. The current copy is highlighted.
  - **Copies of a runeword**: the box of [`EF-OBJ-06`](#ef-obj-06).

- <a id="ef-obj-07"></a>**EF-OBJ-07** Rolls of a unique, of a set item or of a runeword. A roll is a value that the game picked in a range when it made the item ([Ranges of the variable values of an item](business-rules.md#ranges-of-the-variable-values-of-an-item)).
  - **Where**: the tab "Rolls" / "Tirages" on the card of the item, under the favourite lists ([EF-OBJ-02](#ef-obj-02)). It is on every item card of the application, also in the Transfer tab and on the sheet of a backup. The card of the overlay has this tab too ([`EF-OVL-04`](#ef-ovl-04)).
  - **When**: only for an item that has at least one roll. A folded card does not show it.
  - **Each roll** shows:
    - the text of the property, as in the description;
    - a bar that places the value between the lowest one and the best one;
    - the value, then the range.
  - **Value**: it is the one of the roll alone. The text of the property can give another number:

    | Case | What the text gives |
    |---|---|
    | the sockets give the same property | the total, with the socketed items |
    | a runeword in a superior base | the total, with the bonus of the base |

    - No reference save shows a runeword in a superior base. This case is still to check ([Value of the item and line of its card](business-rules.md#value-of-the-item-and-line-of-its-card)).

  - **Value per level**: some values grow with the level of the character. The roll of such a value does not show. The game keeps this roll in a unit of its own. Only the runeword Fortitude has such a roll, on its life. The description still shows the line of this life. Example: "+90 to Life (Based on Character Level)".
  - **Sockets**: when their number is a roll, they have their own line, "Sockets" / "Châsses".
  - **Cases without a bar**:

    | Case | What shows | Tooltip |
    |---|---|---|
    | the value is out of the range | "out of range" / "hors plage", the value and the range | "Outside the current range of the game." / "Hors de la plage actuelle du jeu." |
    | the item does not have the property | "missing" / "absent" and the range. The text of the property gives its lowest value | "The item does not have this property." / "L’objet n’a pas cette propriété." |

  - **Unidentified item**: its rolls show, like its properties.
  - **Tall card**: many rolls can make a floating card taller than the window. The user scrolls to see its end:
    - on the sheet of a character or of a shared stash, the card keeps its height and the sheet scrolls;
    - in the Transfer tab, the card stays inside the window and scrolls inside itself. The rolls give their height first, then the description, then the favourite lists. The owner, the place, the size and the buttons of the card stay in view;
    - in the Transfer tab, a card can have very little height. Its band is short when less than 420 px are free and the card does not fit. The band then loses the portrait, the name of the item, the owner, the place, the size and the folder. The text of the item takes their room. The buttons stay, and the card can still be moved. The favourite lists then give their height before the description. The two cards of Sort out change together. The whole band comes back as soon as there is room.
  - **Language**: the lines are in the item language. The title and the number of rolls are in the interface language.
  - **Not covered**: there is no score of the item. The rolls of a unique jewel in a socket do not show on the card of its item.

- <a id="ef-obj-06"></a>**EF-OBJ-06** Tab "Copies" of a runeword: a box of its copies, exactly like the box of a unique. The kind of the bases comes before the number ("Shields · 2" / "Boucliers · 2").
  - It lists every copy made in a base of the same kind ([`RG-OBJ-06`](#rg-obj-06)), the copy of the card included, with their holders.
  - The current copy is highlighted.
  - The copies are sorted: active holders first, then by holder name. "œ" is sorted as "oe" and "æ" as "ae" ([business-rules.md](business-rules.md#ligatures-in-the-sorted-names)).

- <a id="rg-obj-06"></a>**RG-OBJ-06** Copies of a runeword. Two items are copies of the same runeword when they carry the same runeword and their bases are of the same kind: weapon, body armour, helm or shield.
  - An Insight made in a polearm and an Insight made in a staff are copies of each other (two weapons).
  - A Phoenix made in a shield and a Phoenix made in a weapon are not.
  - The kind is that of the base, given by the game data, never deduced from a name.
  - **Business rule**: [Copies of a runeword](business-rules.md#copies-of-a-runeword). **Technical**: [Copies of a runeword](../technical/rules-implementation.md#copies-of-a-runeword).

- <a id="rg-obj-08"></a>**RG-OBJ-08** Spare copies. The application compares the unique items, the set items and the runewords of the game mode shown. It finds two lists:
  - **Spare copies**: the copies that the user does not need. The screens name them "Not as good or the same" / "Moins bons ou pareils". Another copy of the same item is kept. The kept copy is at least as good on every value. Each spare copy comes with the kept one and with the cells it takes in a grid.
  - **Better than what is worn**: the stored copies that are better than the copy worn by a character or its mercenary. The screens name them "Upgrades" / "Améliorations". A stored copy of this list is never spare.
  - **Worn items**: an item worn by a character that is not a mule, or by its mercenary, is never spare.
  - **Mules**: an item worn by a mule ([EF-MULE-01](#ef-mule-01)) or by its mercenary counts as stored. It can be spare. It can be better than a worn one. No copy is shown as better than it. It takes no cell of a grid, so it counts for 0 cells.
  - **Folders**: every folder is searched, archives included. Each copy gives its owner, its folder and its place.
  - **Item seen twice**: an old copy of a character in an archive folder holds the same items as the active character. Such an item is one item. Only one of them is compared, the active one first.
  - **Order**: by name in the item language.
  - **Effect**: finding them changes nothing in the saves.
  - **Business rule**: [Spare copies](business-rules.md#spare-copies). **Technical**: [Spare copies](../technical/rules-implementation.md#spare-copies).

- <a id="rg-obj-07"></a>**RG-OBJ-07** The application describes each item with the game data of its kind of game. The Expansion and Reign of the Warlock have their own data.
  - **Kind of a save**: a character has the kind of its game version. A shared stash has the kind of its file name. A character of an unknown game version is described as one of Reign of the Warlock.
  - **Where it applies**: the card, the required level, the set bonuses, the statistics and the skills of a character, the move checks, the export and the messages.
  - **What differs today**, for an item of the Expansion:
    - The Battlebranch requires level 25 (17 in Reign of the Warlock).
    - The Atlantean requires level 42 (35 in Reign of the Warlock).
    - The whole set Angelical Raiment gives no skill bonus.
    - The whole set Isenhart's Armory gives 20% run and walk speed and no faster hit recovery.
    - "x% chance to cast…" can come before "Indestructible" on the card.
  - **Content of Reign of the Warlock only**, found in a save of the Expansion. The game never puts such content there.
    - A unique that exists only in Reign of the Warlock shows as an item of its quality, without its unique name.
    - A skill that exists only in Reign of the Warlock is unknown. The skills of the Warlock are such skills. An item that gives such a skill names it by its number ("+2 to #376"). The skills of the character show it as "?".
  - **Base of Reign of the Warlock only**, found in a save of the Expansion (the Crafted Sunder Charm): the item is ignored. The same holds for an item that holds such an item in a socket.
    - It is not listed, searched, counted, exported nor moved. It does not go into the buffer.
    - Its statistics and its skills do not count. It never shows as an item its wearer cannot use. It does not count in the limit of one per inventory (Annihilus, Gheed's Fortune, Hellfire Torch, sunder charms).
    - Its cells stay taken in its grid. They show as hatched cells, and no item is placed on them.
    - The save file keeps the item: the application does not remove it.
    - The log names the item each time its save is read.
  - **Collection**: the catalogue of the Expansion still leaves out the items the game does not drop ([`EF-COL-05`](#ef-col-05)).
  - **Business rule**: [Tables of each kind of game](business-rules.md#tables-of-each-kind-of-game). **Technical**: [Tables of each kind of game](../technical/rules-implementation.md#tables-of-each-kind-of-game).

- <a id="ef-obj-03"></a>**EF-OBJ-03** Items have their game image when it exists:
  - for charms, rings, amulets and jewels, the image variant assigned by the game;
  - for uniques and set pieces that do not have the image of their base, their own image.

  Otherwise the item has a pictogram of its type, tinted according to quality.

- <a id="ef-obj-04"></a>**EF-OBJ-04** Status icons in the lists, for charms, jewels, rings and amulets. An item has the same icons in every item language:
  - ethereal;
  - sockets (hovering shows the number of filled sockets);
  - skills of a grand charm;
  - resistances, damage, speeds;
  - life and mana leech, life, mana;
  - gold found, magic find…

  What an icon shows beside its drawing:

  | Icon | Always | When the row is wide enough |
  |---|---|---|
  | a statistic, the sockets | its number | its meaning in short words: "faster cast", "life", "sockets" |
  | ethereal | nothing | the word "ethereal" |
  | skills of a grand charm | the bonus and its skill tree: "+1 to Bow and Crossbow Skills" | nothing more |

  The words show in the results of the Items tab and in the Items tab of a sheet. The meaning is always in the tooltip of the icon. The words and the tooltip are in the item language ([EF-LANG-01](#ef-lang-01)).

- <a id="rg-obj-01"></a>**RG-OBJ-01** Miscellaneous items are hidden by default.
  - **Which items**: potions, tomes, scrolls, keys, arrows and bolts (magic quivers included), throwing potions, ears and the real quest items (Scroll of Inifuss, Key to the Cairn Stones, Potion of Life, Jade Figurine, Golden Bird, Lam Esen's Tome, Horadric Scroll, Mephisto's Soulstone, Book of Skill, Khalim's Eye, Heart and Brain, Malah's Potion, Scroll of Resistance).
  - **Not concerned**: the other quest items stay listed (Horadric Cube, keys of Terror, Hate and Destruction, organs, essences, Token of Absolution, Standard of Heroes, Worldstone shards, materials of the Ancients).
  - **By default** they are not listed, searched nor counted, anywhere: no row in the lists of a sheet or of a shared stash nor in the Items tab, not in the item counts, not in the export.
  - **Their cells** remain occupied, so that the free room stays right ([RG-MULE-01](#rg-mule-01)).
  - **In the layouts**: some of them are still drawn in the layouts, and nowhere else:

    | Hidden items | Drawn |
    | --- | --- |
    | of the inventory, the personal stash, the cube and the equipment of a character | yes |
    | of the normal tabs of a shared stash | yes |
    | of the belt, of the cursor, stored elsewhere, of a corpse, of the materials tab | no |

  - **Setting** "Show miscellaneous items in the item lists" (off by default). When it is on, every miscellaneous item is listed like any item, potions included, and nothing is hidden. Changing it scans the saves again.
  - **Business rule**: [Which items are miscellaneous](business-rules.md#which-items-are-miscellaneous). **Technical**: [Miscellaneous items](../technical/rules-implementation.md#miscellaneous-items).

- <a id="ef-obj-05"></a>**EF-OBJ-05** Requirements on the item card: the card of an item shows every requirement to equip it, in the game's order:
  1. the required class, for a class item;
  2. the required dexterity;
  3. the required strength ([`RG-OBJ-03`](#rg-obj-03));
  4. the required level ([`RG-OBJ-02`](#rg-obj-02)).

  A requirement the item does not have is not shown.

- <a id="rg-obj-05"></a>**RG-OBJ-05** Unmet requirements in red. On a character's sheet only, a requirement that the wearer does not meet is shown in red, as in the game:

  | Items of | Wearer | Checked |
  |---|---|---|
  | the character | the character | its level, its class, its strength and dexterity with its items for the weapon set displayed ([`EF-PERS-08`](#ef-pers-08), [`RG-PERS-01`](#rg-pers-01)) |
  | the mercenary | the mercenary | its level, its strength and dexterity with its items ([`EF-PERS-09`](#ef-pers-09)); the class is not checked |

  Elsewhere (search results, shared stashes, Transfer tab), no requirement is red.

- <a id="rg-obj-04"></a>**RG-OBJ-04** Required strength and dexterity (the game's rule). The rule is described once, in [`RG-OBJ-03`](#rg-obj-03).

### 4.6 Item search (Items tab)

- <a id="ef-rech-01"></a>**EF-RECH-01** The search covers all the items of all saves: active and archived characters, mercenaries, shared stashes.

- <a id="ef-rech-02"></a>**EF-RECH-02** Full-text search, in the item language.
  - **Searched**:
    - the name, the base, the code, the category and the quality;
    - the properties and set bonuses;
    - for an ethereal item, the words "ethereal" and "éthéré", whatever the item language;
    - the sockets;
    - the socketed items;
    - the owner, its location, its class and its archive folder.
  - **Matching**: accents and capitals are ignored, and a word finds the words that start with it.
  - **Ligatures and apostrophes**: "œ" and "oe" are the same text, and so are "æ" and "ae". The apostrophes `’` and `'` are the same too. The rule is in [business-rules.md](business-rules.md#ligatures-in-the-searched-text).
  - **Sockets**: one word finds every item with sockets. The words are "socket", "sockets", "socketed", "serti", "châsse", "châsses", "emplacement" and "emplacements". They work in both item languages. A number just before the word finds the items with exactly that number of sockets. Filled and empty sockets both count. The rule is in [business-rules.md](business-rules.md#sockets-in-the-searched-text).
  - **Field**: a ✕, "Clear the search" / "Vider la recherche", empties it. The cursor then goes back to the field. The ✕ shows only while the field holds text.
  - **Help**: the syntax is written under the field.
  - **Examples**: buttons under the help. A click on an example replaces the text of the field.
  - **Syntax**:

    | Example | Meaning |
    |---|---|
    | `fire resist` | both terms (AND) |
    | `ber\|jah` | one or the other (OR) |
    | `ring -magic` | excludes "magic" |
    | `"faster run/walk"` | exact phrase |
    | `2 sockets` | exactly 2 sockets |

- <a id="ef-rech-03"></a>**EF-RECH-03** Filters of the search, in this order:

  | Filter | Values | Number of items next to each value |
  |---|---|---|
  | "Saves" / "Sauvegardes" | all, active, archived | no |
  | quality | the qualities of the items | yes |
  | type | the types of the items. The charms have the Small / Large / Grand Charm sub-filters | yes |
  | "Ethereal only" | ticked or not | no |
  | "In the buffer only" ([EF-DEP-06](#ef-dep-06)) | ticked or not | no |
  | minimum number of sockets | 1 to 6 | no |
  | owner | the owners of the items found | yes |

  - **A value without item**: the search may find no item of a quality, of a type or of a size of charm. This value keeps its place, dimmed, with the number 0. It cannot be clicked, unless it is the chosen value. The list of the owners holds the owners of the items found. The chosen owner stays in the list, without a number, even when no item found is his.
  - **Chosen value**: outlined in gold. A second click on a quality, a type or a size removes it.
  - **Reset**: "Reset filters" is above the results ([EF-RECH-08](#ef-rech-08)).

- <a id="ef-rech-04"></a>**EF-RECH-04** Sort, count and pages of the results.
  - **Sort**: by name, quality, owner or required level. In the names of the items and of the owners, "œ" is sorted as "oe" and "æ" as "ae". So "Œil" is among the names in "O", not after "Z" ([business-rules.md](business-rules.md#ligatures-in-the-sorted-names)).
  - **Count**, above the results: the number of items and the number of rows, "12 items · 7 rows" / "12 objets · 7 lignes". A group of copies counts as one row, open or not.
  - **Foot**, always visible under the results: "7 of 7 rows shown" / "7 lignes affichées sur 7".
  - **Next page**: the list shows 150 rows at first. The next 150 rows load by themselves, a little before the user reaches the end of the list. This goes on until the list shows every row.
    - The end can come near without a scroll: a group closes, the window gets higher, or the rows do not fill the list.
    - One page loads at a time.
    - Nothing loads during a search, just after typing, nor while another tab is shown.
    - The rows shown, the scroll position, the open groups and the chosen item stay.
    - The foot follows each load. While rows remain, it holds "Show more (N remaining)" / "Afficher plus (N restants)". This button loads the next rows at once.
  - **Back from another tab**: the list keeps its position ([EF-NAV-03](#ef-nav-03)). The return loads no more rows. When a new search has answered meanwhile, the list is at its top.
  - **Added rows**: they stay when the results are read again after a scan. They also stay after a change of the buffer under "In the buffer only" ([EF-DEP-06](#ef-dep-06)).
  - **After a new search that failed**: an error message takes the place of the rows. The same message shows when the first search of the tab fails.
    - The rows and the counts of the former search disappear. The card of its item closes.
    - The foot stays, but it is empty.
    - The search window no longer shows the qualities and the types. Their numbers came from the former search.
    - The list of the owners only offers "All" and the chosen owner. This owner stays chosen.
    - The button "Retry" / "Réessayer", under the message, runs the search again.
    - The search also runs again in these cases:
      - the text, a filter or the sort changes;
      - a scan finds a change;
      - an item enters or leaves the buffer, under "In the buffer only".
  - **When the same results cannot be read again**: the rows stay, and an error message shows. This can happen after a scan, for example. The same applies when the next page fails to load.
  - **After a failure**: the error shows once. The next rows no longer load by themselves. They do again after a "Show more", a new search or a new reading that succeeds.
  - **"Show more" just after typing**: the interface searches a new text after a short wait. During this wait, "Show more" searches the new text at once. Its results replace the former rows.

- <a id="ef-rech-05"></a>**EF-RECH-05** The copies of the same unique, the same set piece or the same runeword form a banner ("×5 copies", first owners). The copies of a runeword are those of [`RG-OBJ-06`](#rg-obj-06). So a Phoenix made in a weapon and a Phoenix made in a shield are two banners.
  - **Open and close**: a click anywhere on the banner opens the group. Its copies are then listed under the banner. A second click closes it. The arrows of the keyboard open and close a group too ([EF-RECH-06](#ef-rech-06)).
  - **Opening by a click** chooses no copy. The card shown stays. Without a chosen item, the arrows go on from the group ([EF-RECH-06](#ef-rech-06)).
  - **Closing by a click** removes the choice when the group holds the chosen copy. The card then closes.
  - **Differences**: in an open group, some lines of the description are not the same on every copy. Each copy shows these lines under it. The defense and the properties are compared. The durability and the requirements are not.
  - **New search**: it closes the groups. The same search is read again after a scan, and after a change of the buffer under "In the buffer only" ([EF-DEP-06](#ef-dep-06)). The groups then stay open.

- <a id="ef-rech-06"></a>**EF-RECH-06** Choice of an item in the results.
  - **Mouse**: a click on a row chooses its item and shows its card ([EF-RECH-10](#ef-rech-10)).
  - **Keyboard**: ↑ / ↓ go through the rows and through the copies of the groups. The list scrolls to the chosen row. The next rows load when ↓ comes near the end ([EF-RECH-04](#ef-rech-04)).

    | Case | What the arrows do |
    |---|---|
    | ↓ arrives on a closed group | the group opens with its first copy chosen |
    | ↑ arrives on a closed group | the group opens with its last copy chosen |
    | the chosen copy is in an open group | they go through its copies, then leave the group |
    | they leave a group that an arrow opened | the group closes |
    | they leave a group that a click opened | the group stays open |
    | ↓ on the last item of the list, ↑ on the first one | the choice does not move. An open group stays open |
    | a new search has closed the group of the chosen copy | they go on from this copy |

    In the last case, the group opens again if the next item is one of its copies.

  - **Arrows after a click on a banner**: when no item is chosen, the arrows go on from the group of this banner.

    | State of the group | ↓ goes to | ↑ goes to |
    |---|---|---|
    | open | its first copy | the row before the group |
    | closed | the row after the group | the row before the group |

    - When no row comes before the group, ↑ goes to its first copy. A closed group then opens.
    - When no loaded row comes after a closed group, ↓ goes to its last copy. The group then opens.
    - The focus can be elsewhere in the tab. For example, it can be in the search field. But a drop-down list that has the focus, such as the sort, keeps its arrows.
    - A new search closes the group. The arrows still go on from it when the first page of the new results holds it. Otherwise they start at the first row.
    - When the ✕ closes a card after this click, the arrows no longer go on from the group. The same applies when a new search removes the chosen item.

  - **Click after the arrows**: a click on another row does not close a group that an arrow opened. This group closes the next time an arrow leaves it. A click on its banner closes it at once.
  - **Look**: the row of the chosen item has a gold highlight. The banner of a closed group that holds the chosen copy has it too.
  - **New search**: the list goes back to its top, with its first page of rows. The choice stays when this page holds the item. Otherwise the card closes, even if a next page would bring the item back.
  - **Help line** above the results: "Click a row to see the item. ↑ ↓ to navigate." / "Cliquez sur une ligne pour voir l'objet. ↑ ↓ pour naviguer.".

- <a id="ef-rech-07"></a>**EF-RECH-07** Windows of the Items tab. The tab holds two windows side by side: "Search" / "Recherche" and "Items" / "Objets".
  - They fill the height of the browser window. A higher screen shows more rows.
  - In "Search", only the filters scroll. The search field stays at the top, and the full export ([EF-EXP-01](#ef-exp-01)) at the bottom.
  - In "Items", only the rows scroll. The count and the active filters stay at the top, and the foot at the bottom.

- <a id="ef-rech-08"></a>**EF-RECH-08** Active filters, on a line above the results.
  - **One label per active filter**, after "Filters:" / "Filtres :", in the order of the search window. The label gives the value of the filter. It also gives the name of the filter when the value needs it. The searched text is one of them.
  - **✕ of a label**, "Remove this filter" / "Retirer ce filtre": it removes this filter alone. Removing a type also removes the size of the charms.
  - **"Reset filters"** / "Réinitialiser les filtres": it removes every filter, the searched text included. The sort stays.
  - **Without any filter**: "No filter." / "Aucun filtre.".

- <a id="ef-rech-09"></a>**EF-RECH-09** Row of a result.
  - **Columns**: they start at the same place on every row.
    1. the image of the item;
    2. its name, its marks, its base and its quality;
    3. its status icons;
    4. its owner, with the folder of an archived owner, then its location;
    5. its buttons: the buffer button ([EF-DEP-05](#ef-dep-05)) and the star of the favourite lists ([EF-FAV-03](#ef-fav-03)).
  - **Differences**: in an open group, the lines that differ between the copies are under the status icons.
  - **Buttons**: the place of a missing button stays empty. The banner of a group has no button.
  - **Status icon**: its number, its words and its tooltip are described in [EF-OBJ-04](#ef-obj-04). The words show when the column is wide enough.
  - **Narrow window**: an open card takes the place of the status icons. The icons come back when the card closes. The lines that differ stay.

- <a id="ef-rech-10"></a>**EF-RECH-10** Card of the chosen item. It is a column at the right of the rows, inside the window "Items". It cannot be moved.
  - **Without a chosen item**, there is no column. The rows take the whole width.
  - **Top band**: the portrait of the owner on the left. On the right, one line each:
    1. "Item:" / "Objet :", the name of the item in the colour of its quality;
    2. "Owner:" / "Propriétaire :", a link to its sheet, with its class;
    3. "Location:" / "Emplacement :";
    4. "Inventory size:" / "Taille dans l'inventaire :";
    5. for an archived owner, the name of the folder. Its tooltip is "Archived in “x”" / "Archivé dans « x »".

    A shared stash has a drawing of a chest in place of the portrait.
  - **Long folder name**: wherever the application shows the badge of an archive folder, a name that is too long ends with "…". Its tooltip gives it whole.
  - **Blocks**, under each other:
    1. the description;
    2. the favourite lists that hold the item ([EF-FAV-03](#ef-fav-03)). An item in no list has no such block;
    3. one tab at a time: its copies, its rolls or the pieces of its set ([EF-OBJ-02](#ef-obj-02)).
  - **A copy** takes one line: its owner, then its place. The copy shown is in gold and bold.
  - **Height**: the card never leaves the window. When the room is short, the open tab shrinks first and scrolls. The description scrolls after it.
  - **✕** of the band closes the card and removes the choice. The row of the item takes the keyboard focus. ↑ / ↓ then go on from this row.
  - **Escape** does the same as ✕, wherever the focus is. Something else can use the key first. The first case that applies counts:

    | Case when the user presses Escape | Result |
    |---|---|
    | a window is open and has the focus | the window closes. The card stays |
    | a window is open and has lost the focus | nothing closes |
    | a menu is open, with or without the focus | the menu closes. The card and the text of the search field stay |
    | the focus is in the search field, and this field holds a text | the field empties. The card stays |
    | an item is selected | the card closes. The item is no longer selected |
    | no item is selected | nothing |

### 4.7 Navigation between views

- <a id="ef-nav-01"></a>**EF-NAV-01** Every character or stash name is a link, always underlined with a thin line. It opens the Characters tab on the right folder, scrolls the card into view and opens the sheet.

- <a id="ef-nav-02"></a>**EF-NAV-02** From an item (result, card, set / unique box), the link also selects the item. It expands its location or opens the stash tab.

- <a id="ef-nav-03"></a>**EF-NAV-03** Each tab of the header comes back where the user left it. Every area that scrolls keeps its position: the lists, the windows, the open sheet, the card of an item.
  - **Same content only**: an area starts at its top when its content was replaced meanwhile. Examples:
    - another game mode;
    - another folder;
    - another favourite list;
    - a tab of the sheet that is gone.
  - **Request from another tab**: a link can ask for a character, a stash, an item or a favourite list. The tab it opens does not take its former position. It shows what the user asked for.

### 4.8 Archiving characters

- <a id="ef-arc-01"></a>**EF-ARC-01** Create, rename and delete archive folders from the interface. Deletion is only possible for an empty folder. A folder holding saves of other game modes is not empty ([`RG-MOD-06`](#rg-mod-06)).

- <a id="ef-arc-02"></a>**EF-ARC-02** Move one or more characters to an archive folder, by drag and drop or through the "Move to…" menu, optionally creating the target folder. Put them back in play the same way, to *Active characters*.
  - **From the sheet of an archived character**: a button in its header, on the right of the name and the badges, puts it back in play from every tab. It moves the character like a move to *Active characters*: same message, same offer to force while the game runs ([RG-ARC-04](#rg-arc-04)). It then closes the sheet. A refusal leaves the sheet open, with its message.

    The button is "Back to active characters" / « Remettre dans les personnages actifs ». A mule has the same button.

  - The button is not shown on the sheet of an active character, nor on the read-only sheet of a character of a dated backup ([EF-RST-02](#ef-rst-02)).

- <a id="rg-arc-01"></a>**RG-ARC-01** A character `Name` is all its files: `Name.d2s`, `.key`, `.keyo`, `.ctl`, `.ctlo`, `.map`, `.ma0`, `.ma1`… They are moved together. The `.fltr` loot filters stay in place.

- <a id="rg-arc-02"></a>**RG-ARC-02** No file is ever overwritten: a name conflict blocks the whole operation (Backlog task TASK-50).
  - **Names**: file names are compared regardless of case, as Windows does.
  - **Message**: it names the folder where the character already is:

    | Conflict | Message (en / fr) |
    |---|---|
    | a save of the name in the target folder | "{name} is already in the folder “{folder}”: move cancelled." / "{name} est déjà dans le dossier « {folder} » : déplacement annulé." |
    | the same, for the active folder | "…already in the active characters…" / "…déjà dans les personnages actifs…" |
    | another file of the character | "The folder “{folder}” already contains {file}: move of {name} cancelled." / "Le dossier « {folder} » contient déjà {file} : déplacement de {name} annulé." |
    | the same, for the active folder | "The active characters folder…" / "Le dossier des personnages actifs…" |

- <a id="rg-arc-03"></a>**RG-ARC-03** All checks take place before the first move. If an error occurs during the move, the files already moved go back to their place.

- <a id="rg-arc-04"></a>**RG-ARC-04** The move is refused if `D2R.exe` is running. The interface then offers to force it.

- <a id="rg-arc-05"></a>**RG-ARC-05** Folder names are validated to stay compatible with Windows. No other name is reserved: a folder `backup` is an archive folder like any other.

- <a id="rg-arc-06"></a>**RG-ARC-06** One copy of a character at a time (Backlog task TASK-50): no operation of the application puts a second save of a name in another folder.
  - **A move** moves the files, and is refused toward a folder that already holds the name ([RG-ARC-02](#rg-arc-02)).
  - **A restore** goes into the folder where the character is, and is refused when the name is in several folders ([RG-RST-02](#rg-rst-02), [RG-RST-03](#rg-rst-03)).
  - **Copies made outside the application** are signalled. Names are compared regardless of case. The card of each copy and the header of its sheet carry an orange badge "⧉ {n} copies" / "⧉ {n} exemplaires". Its tooltip names the other folders ("Also in: Active characters, Mules" / "Aussi dans : Personnages actifs, Mules").
  - **A character copied then renamed** is not detected by its name. Its items carry the duplicated identifier mark ([RG-DEP-19](#rg-dep-19)).

### 4.9 Backing up the saves (Backups tab)

- <a id="ef-cop-01"></a>**EF-COP-01** The system backs up the saves into one dated folder per game mode, `<backup folder>/YYYYMMDD-<mode>`.
  - The archives are included, the hidden folders excluded.
  - `YYYYMMDD` is the local date of the day. The folders and what goes into each are in [`RG-MOD-10`](#rg-mod-10).
  - It also copies there the collection of each game mode whose collection is started. It copies the dated collection and the trophies of each mode too ([EF-COL-10](#ef-col-10)).
  - An empty collection, dated or not, is not copied when its mode has no character.
  - A mode with nothing to back up gets no dated folder.
  - A character save that cannot be read is a failure of the backup. This is the case when its file cannot be opened, when the date of its file cannot be read, or when its content cannot be read. The content is what comes before the items. A save whose items alone cannot be read is copied.
  - The files of that character in the same folder are not copied. The other files are copied. When another folder holds a readable character of the same name, that character is copied into the dated folder of its own mode, whatever this mode is.
  - The backup then ends with an error. The history gives each file with its reason, up to 50 causes. The result of the last backup and the log give the first cause only ([EF-COP-03](#ef-cop-03)). The log adds the number of the other ones.
  - When the content cannot be read, the reason is the one the scan gives, in the interface language. Example: "Not a valid .d2s file" / "Ce n'est pas un fichier .d2s valide".
  - A Classic character, or a character of an unknown game version, is not copied. This is not a failure: the backup says nothing.

- <a id="ef-cop-02"></a>**EF-COP-02** Triggers, only if automatic backup is enabled and a folder is chosen:
  - at application startup;
  - during play: when D2R starts, every N minutes (30 by default, 0 = none) and when it closes;
  - every day at a fixed time (22:00 by default, empty = none).

  The manual backup ("Back up now") works even when disabled.

- <a id="ef-cop-03"></a>**EF-COP-03** The Backups tab is one screen, without sub-tabs. It shows four windows together:

  | Window | What it holds |
  |---|---|
  | "Backup of the saves" / "Backup des sauvegardes" | the state of the backups, "Back up now" and its result, "Open the backup folder" ([EF-RST-03](#ef-rst-03)) |
  | "Restore" / "Restauration" | the dated backups and their characters ([EF-RST-02](#ef-rst-02)) |
  | "History" / "Historique" | the history of the backups |
  | "Settings" / "Paramétrage" | the backup and git settings ([EF-COP-05](#ef-cop-05)) |

  - Each window scrolls alone. The history and the dated backups are visible on the same screen.
  - The windows fill the height of the browser window. Each list shows as many rows as the screen allows.

  **The state** gives:

  | Line | Shown |
  |---|---|
  | "Last backup:" / "Dernier backup :", with its date and what triggered it | always. Without a backup: "No backup yet." / "Aucun backup pour le moment." |
  | "Next daily backup:" / "Prochain backup quotidien :", with its date | when one is planned |
  | "Next backup during the game:" / "Prochain backup pendant le jeu :", with its date | when one is planned |
  | "Automatic backup disabled" / "Backup automatique désactivé" | when the automatic backup is disabled, or no folder is chosen |

  **"Back up now"** / "Faire un backup maintenant" backs up with the saved settings, not with what is typed in the Settings window. The button is disabled in three cases. The reason is written under it:

  | Case | Reason |
  |---|---|
  | the state is being read | "Loading…" / "Chargement…" |
  | a backup is running | "Backup in progress…" / "Backup en cours…" |
  | no backup folder is set | "No backup folder is set. Choose one in the Settings window." / "Aucun dossier des backups n’est réglé. Choisissez-en un dans la fenêtre Paramétrage." |

  **The result of the last backup** is written under the button. It stays there until the next backup. It is shown whatever triggered the last backup.

  | Last backup | Result |
  |---|---|
  | it copied files and did not fail | "{copied} files copied to {dir}" / "{copied} fichiers copiés dans {dir}", with the backup folder |
  | it copied nothing | "No change ({n} files up to date)" / "Aucun changement ({n} fichiers à jour)" |
  | it failed, as a whole or for some files | the first cause of the failure. The history gives every cause |
  | git failed | the git error, on one more line ([RG-GIT-01](#rg-git-01)) |

  - No notification tells the success, the failure nor the git error of a backup.
  - A backup that is refused before it starts is not in the history. Its reason is shown as a notification.

  **The history** is paginated. Each row gives: date, trigger, dated folders ("new folder"), files copied and size, up-to-date files, failures, duration, git result.

  - A backup that copied nothing says "No change", with the number of files up to date.
  - A failed backup writes every cause of its failure under its row, one per line. Beyond 50 causes, the list ends with "…".
  - A row expands to the list of files copied and the git message.

- <a id="ef-cop-04"></a>**EF-COP-04** Number of dated backups kept. The setting "Dated backups kept per game mode" / "Backups datés gardés par mode de jeu" gives how many dated backups each game mode keeps ([RG-COP-08](#rg-cop-08)). It is in the Settings window of the Backups tab.

  | Value | What it means |
  |---|---|
  | 10 | the default |
  | a whole number above 0 | each game mode keeps that many dated backups, the most recent ones |
  | 0, or the field left empty | every dated backup is kept |
  | a negative number | refused when the settings are saved |

  - A help text, always shown under the field, says how the dated backups are counted:
    - English: "Counted per game mode: each game mode keeps its most recent dated backups, up to this number. After each backup, the older ones are permanently deleted (not sent to the Recycle Bin). 0 = keep all backups."
    - French: "Décompte par mode de jeu : chaque mode de jeu garde ses backups datés les plus récents, jusqu’à ce nombre. Après chaque backup, les plus anciens sont supprimés définitivement (sans passer par la corbeille). 0 = garder tous les backups."
  - The introduction of the Settings window also says that the oldest dated backups of each game mode are deleted beyond this number.
  - The field stays editable while automatic backup is disabled: the manual backup removes the oldest dated backups too.
  - **Confirmation of a lower number.** "Save" asks for a confirmation when fewer dated backups will be kept:

    | Number saved before | Number typed | Confirmation |
    |---|---|---|
    | any | 0 | none: every dated backup is kept |
    | 0 | above 0 | asked |
    | above 0 | lower | asked |
    | above 0 | the same, or higher | none |

    - Title: "Keep fewer dated backups?" / "Garder moins de backups datés ?".
    - Text: "Each game mode will keep its {n} most recent dated backups. The older ones will be permanently deleted at the next backup. They will not go to the Recycle Bin." / "Chaque mode de jeu gardera ses {n} backups datés les plus récents. Les plus anciens seront supprimés définitivement au prochain backup. Ils ne passeront pas par la corbeille."
    - For one dated backup kept: "Each game mode will keep {n} dated backup, the most recent one. …" / "Chaque mode de jeu gardera {n} backup daté, le plus récent. …".
    - Its button is "Save" / "Enregistrer", shown as a dangerous action.
    - Without the confirmation, nothing is saved.

- <a id="ef-cop-05"></a>**EF-COP-05** Settings window of the Backups tab.
  - **Introduction.** The explanation of the backups is folded behind one line: "How the backups work" / "Comment fonctionnent les backups". A click unfolds it. Another click folds it. The choice is remembered.
  - **Disabled blocks.** The "When" and "Git" blocks are disabled while the automatic backup is not ticked. Each one then says why: "Automatic backups are off." / "Les backups automatiques sont désactivés." Its texts stay readable.
  - **Save.** "Save" / "Enregistrer" stays at the foot of the window, under the settings that scroll. It is the main button of the tab. It is disabled while no setting is changed.
  - **Unsaved changes.** While a setting is changed and not saved, a mark near "Save" says so: "Changes not saved" / "Modifications non enregistrées".
  - The window keeps the unsaved changes while the user works in the other windows. It also keeps them while another tab is shown.

- <a id="rg-cop-01"></a>**RG-COP-01** Only these files are copied: the files missing from the dated backup, and those whose size or date differs (tolerance of one second). The original date is kept.

- <a id="rg-cop-02"></a>**RG-COP-02** Nothing is ever deleted in the saves. In the dated backups, the application removes only:
  - the older copies of a character in the dated backup of the day ([RG-COP-07](#rg-cop-07));
  - the oldest dated backups, beyond the number of dated backups kept ([RG-COP-08](#rg-cop-08));
  - a dated backup that the user deletes ([EF-RST-04](#ef-rst-04)).

- <a id="rg-cop-03"></a>**RG-COP-03** Safe writing: copy to a temporary file then rename, and no truncated file. The failure of one file is noted without stopping the others.
  - **Temporary file that cannot be deleted**: when the copy or the rename of a file fails and its temporary file cannot be deleted, the failure reason of the file says so, in the interface language:
    - English: "<file>: <reason>; temporary file not deleted: <file>.d2rtmp (<reason>)"
    - French: "<fichier> : <raison> ; fichier temporaire non supprimé : <fichier>.d2rtmp (<raison>)"

- <a id="rg-cop-04"></a>**RG-COP-04** The backup folder is absolute and never inside the saves folder.
  - This is refused at save time, then checked at each backup.
  - Two backups never overlap.

- <a id="rg-cop-05"></a>**RG-COP-05** The item move leaves safety copies (`*.bak`) and temporary files (`*.tmp`) in the saves folder. They are neither copied nor committed to git, whatever the case of their extension. The `.gitignore` of the saves repository is not touched.

- <a id="rg-cop-06"></a>**RG-COP-06** The versions set aside by a restore are outside the saves folder ([`RG-RST-04`](#rg-rst-04)): they are neither copied nor committed to git.

- <a id="rg-cop-07"></a>**RG-COP-07** One copy of a character per dated backup of the day. In the dated folder of the day of a game mode, a character has a single copy: the most recent one. The character is recognised by its name, whatever the case.
  - When the same name is in several folders of the saves, only the character saved most recently is copied. At the same date, the active character comes first, then the archive folders in the order of their names.
  - After a backup, the files of that character lying in another folder of the dated backup of the day are removed from it. This is the case of a character archived, given back to the game or moved between two archive folders since the last backup of the day.
  - A character that is no longer in the saves stays in the dated backup.
  - Nothing is removed for a character whose copy failed.
  - Nothing is removed when one of these failures happened during the backup:
    - a save could not be opened;
    - the date of a save could not be read;
    - a folder of the saves could not be listed.
  - When the content of a save cannot be read, the copies of the characters of that name stay in every game mode, because the mode of that save is unknown. The older copies of the other characters are removed.
  - The dated backups of the other days, the shared stashes and the other files are never touched by this rule. Each removal is written to the log ([EF-JRN-01](#ef-jrn-01)).

- <a id="rg-cop-08"></a>**RG-COP-08** Dated backups kept. After each backup that ends without error, the oldest dated backups are deleted. Each group keeps at most the number of dated backups of the setting ([EF-COP-04](#ef-cop-04)). The rule also applies when the only failures of the backup are saves whose content cannot be read.

  | Group | Dated folders | Kept |
  |---|---|---|
  | each game mode, counted on its own | `YYYYMMDD-ROTW`, `YYYYMMDD-ROTW-HC`, `YYYYMMDD-EXPANSION`, `YYYYMMDD-EXPANSION-HC` ([`RG-MOD-10`](#rg-mod-10)) | its most recent ones, by the date of their name |
  | the dated folders without a mode, a group of their own | `YYYYMMDD`, written before the game modes and not listed by the application | its most recent ones, by the date of their name |

  - **Deleted for good**: a dated backup removed this way does not go to the Windows Recycle Bin.
  - **The dated backup just written** is never deleted.
  - **0** keeps every dated backup.
  - **Whatever triggered the backup**, the rule is the same.
  - **A backup with any other failure** deletes nothing.
  - **A save whose content cannot be read** does not protect the older backups. The last readable copy of its character is deleted with its dated backup, like any other.
  - **Anything else in the backup folder** is left alone: only a folder whose name is exactly a valid date, with or without the suffix of a mode, is counted and deleted.
  - **A dated backup that cannot be deleted** does not make the backup of the saves fail. It is written to the log, like each removal ([EF-JRN-01](#ef-jrn-01)).

- <a id="ef-git-01"></a>**EF-GIT-01** Git option, active only with automatic backup.
  - **Commit**: after each backup, even a failed one, the changes of the saves folder are committed, if it is in a git repository. Only its own changes are committed, without the files of [`RG-COP-05`](#rg-cop-05).
  - **Push**: they are then pushed if the branch tracks a remote branch. A failed push is retried at the next backup.
  - **Missing SSH key**: when the SSH key set in the settings does not exist, git is not launched and the git result is an error:
    - English: "SSH key not found: <path>"
    - French: "clé SSH introuvable : <chemin>"

- <a id="ef-git-02"></a>**EF-GIT-02** The tab shows the detected repository (root, branch, remote branch or "commit only"), "not in a git repository" or "git not found". The git checkbox can only be ticked if a repository is found. A hint under the git settings says that the user must install Git for Windows. It adds that the installer does not include it ([`ENF-05`](#enf-05)).

- <a id="ef-git-03"></a>**EF-GIT-03** Configurable commit message.
  - **Content**: a line of at most 200 characters, with the parameters `{date}`, `{time}` and `{trigger}`.
  - **Editing**: a live preview and a "Default message" button.
  - **Default message**: in the interface language, served by the backend ([api.md](../technical/api.md#backup)). Changing the language, or loading settings saved with the default of another language, replaces it with the default of the current language. A custom message is kept.
  - **Refresh**: the Backups tab shows the stored message again each time the settings are read again. It does so only as long as the user has not modified the field. The settings are read again after a save, a change of the interface language and an import of the data. A message being typed is never overwritten.
  - **SSH key**: a private SSH key can be given for the push.

- <a id="rg-git-01"></a>**RG-GIT-01** Result of git after a backup: nothing to commit, commit, pushed, push failed, or error (a missing SSH key is one). An error is written under "Back up now" and in the history of the backups ([EF-COP-03](#ef-cop-03)). It is never shown as a notification.

### 4.10 Settings and status

- <a id="ef-reg-01"></a>**EF-REG-01** ⚙ Settings. The window has three tabs:

  | Tab | Content |
  |---|---|
  | "General" / "Général", open first | the settings listed below |
  | "Log" / "Journal" | the last events of the log of the application and of the log of the overlay ([`EF-JRN-03`](#ef-jrn-03)) |
  | "Data" / "Données" | the export and the import of the data (§ 4.21) |

  The General tab holds its settings in titled groups, on two columns:

  | Group | Settings |
  |---|---|
  | "Saves" / "Sauvegardes" | the saves folder |
  | "Languages" / "Langues" | the interface language and the item language |
  | "Characters and items" / "Personnages et objets" | the mule pattern, then "Show miscellaneous items in the item lists" / "Afficher les objets divers dans les listes d'objets" ([RG-OBJ-01](#rg-obj-01)) |
  | "Game mode" / "Mode de jeu" | "Lock the game mode" / "Verrouiller le mode de jeu" ([`EF-MOD-03`](#ef-mod-03)) |
  | "Collection" / "Collection" | "Dated collections" / "Collections datées" ([`EF-COL-16`](#ef-col-16)) |
  | "Log" / "Journal" | "Log level" / "Niveau des journaux" ([EF-JRN-02](#ef-jrn-02)) |

  - An invalid mule pattern is refused.
  - "Show miscellaneous items in the item lists" is unticked by default. It has a hint.

  The other settings are in two tabs of the application. The Scans tab holds the scan interval and the live scan. The Backups tab holds the backup settings. A note at the bottom of the right column names these two tabs. Each name is a link. The link closes the window and opens the tab. With changes not saved, a question comes first ([EF-REG-04](#ef-reg-04)). The tab then opens only when the user confirms.

  The window keeps its place and its size:
  - it fills the height of the page on its three tabs, less 36 px above and 36 px below;
  - it does not move when the tab changes;
  - when a tab is taller than the window, its content scrolls;
  - the buttons at the bottom of the window stay visible.

  A ✕ stands at the right end of the title of the window. It closes the window, like "Close" or "Cancel" ([EF-REG-04](#ef-reg-04)).

  Every general setting is in view without scrolling in a page of 1440 × 900.

- <a id="ef-reg-05"></a>**EF-REG-05** Saves folder set when the application starts. The application can receive the saves folder at its start ([RG-REG-01](#rg-reg-01)). The field "Saves folder" then behaves this way:
  - it shows the folder in use;
  - it is greyed and cannot be edited;
  - a hint under it says "This folder is set when the application starts. It cannot be changed here." / "Ce dossier est fixé au lancement de l'application. Il ne peut pas être changé ici.". This hint takes the place of the example of a Windows path;
  - it never counts as a change not saved ([EF-REG-04](#ef-reg-04)).

  The other settings can still be changed and saved.

  The settings can be read again while the window is open ([EF-REG-03](#ef-reg-03)). The field then follows them:

  | In the new settings | What the field does |
  |---|---|
  | the folder is now set at the start | it shows this folder and is greyed. A folder typed and not saved is lost |
  | the folder is no longer set at the start | it shows the folder now in use and can be edited. This folder is the saved one, or the detected one when no folder is saved |

- <a id="ef-reg-04"></a>**EF-REG-04** Changes not saved. The window shows them on its three tabs:

  | Place | What it shows |
  |---|---|
  | the bottom of the window | the number of changes and the names of the settings: "2 changes not saved: Item language, Mule pattern" / "2 modifications non enregistrées : Langue des objets, Motif des mules" |
  | beside each changed setting | "changed" / "modifié" |
  | the General tab | a gold dot |

  - The bottom of the window has "Cancel" and "Save" while there is a change. "Save" works from the three tabs.
  - Without a change, it says "No change to save" / "Aucune modification à enregistrer" and has one "Close" button.
  - A value put back to its saved value is not a change.
  - Closing the window with changes asks first: "Close without saving?" / "Fermer sans enregistrer ?". The question names the changes that will be lost. These actions bring it:
    - "Cancel";
    - the ✕ of the title;
    - Escape;
    - a click outside the window;
    - the links to the Scans and Backups tabs.

- <a id="ef-reg-02"></a>**EF-REG-02** Settings apply without a restart and are saved in the settings file of the data folder ([storage.md](../technical/storage.md#data-folder)).

- <a id="ef-reg-03"></a>**EF-REG-03** The interface reads the settings once and follows their changes.

  | Moment | What the interface does |
  |---|---|
  | the page loads | it reads every setting once: those of the Settings window, of the Scans tab and of the Backups tab |
  | a screen is shown, the game mode is switched, the saves change | it reads no setting: the forms are filled from what it keeps |
  | a setting is saved in the page | it keeps the settings the application answers |
  | the settings were changed elsewhere (another browser tab, another client) | it notices the change at its next reading of the state of the application. It then reads the settings again by itself. It shows no message, except in an open Settings window (last row) |
  | a form is saved while the settings changed elsewhere since the page read them | the save is refused and nothing is changed. The page reads the settings again and shows the message of the refused save (below) |
  | the settings are read again while the Settings window is open | only the fields the user did not change take the new values. A saves folder set at the start always takes its new value ([EF-REG-05](#ef-reg-05)). The bottom of the window says so when at least one setting of the window has a new value |

  After a refused save, the forms do not all behave the same way:
  - the forms of the Scans tab and of the Backups tab take the settings read;
  - the Settings window keeps the fields the user changed, as in the last row of the table.

  The text at the bottom of the Settings window: "The settings were read again. Only the fields you had not changed were replaced." / "Les réglages ont été relus. Seuls les champs que vous n'aviez pas modifiés ont été remplacés."

  The message of the refused save: "The settings were changed elsewhere since this page read them: they have been read again, check them and save again." / "Les réglages ont été modifiés ailleurs depuis leur lecture par cette page : ils ont été relus, vérifiez-les puis enregistrez de nouveau."

  The state of the backups (last backup, state of git, next backups) and the histories are not settings: they keep being refreshed while their screen is shown.

- <a id="rg-reg-01"></a>**RG-REG-01** Priority of the sources of a setting:

  | Setting | Priority, highest first |
  |---|---|
  | any, except the saves folder | the saved settings > the command line > environment variables > defaults |
  | saves folder | the folder given at the start > the saved settings > automatic detection |

  The command line or an environment variable gives the saves folder at the start. The command line wins over the variable.

  Variables and properties: [configuration.md](../technical/configuration.md#priority).

- <a id="rg-reg-02"></a>**RG-REG-02** A typed path (saves folder, backup folder, SSH key) is used as typed, only trimmed of the Unicode whitespace. The trimming removes the no-break spaces too, and keeps the control characters. The setting keeps the text as typed.

- <a id="ef-etat-01"></a>**EF-ETAT-01** Header:
  - a "Game running" indicator;
  - the ⟳ button, with the date of the last and next scan on hover;
  - a word under each of the four buttons: "Scan" / "Scanner", "Guide", "Settings" / "Réglages", "About" / "À propos".

  A banner is shown if the backend is unreachable or the saves folder is not found.

  The header follows the width of the window. It takes less room in a narrow window:

  | Width of the window | Header |
  |---|---|
  | more than 1900 px | the logo, then the name "D2R Save Manager" |
  | 1900 px or less | the logo alone. A screen reader still reads the name |
  | 1439 px or less | the tabs are also closer together, and their text is smaller |
  | 1270 px or less | the tabs and the four buttons are closer still |

  The header stays on one line in a window of about 1180 px or more. In a narrower window, it can take two lines. This happens at 1100 px in French while the game runs.

- <a id="ef-etat-02"></a>**EF-ETAT-02** Header: a "?" button, next to ⚙, downloads the user guide as a PDF (`D2R-Save-Manager-user-guide.pdf`). The guide is always in English, whatever the languages of the interface. The French tooltip says so ("Guide utilisateur (PDF, en anglais)").

- <a id="ef-etat-03"></a>**EF-ETAT-03** About: the ⓘ button of the header, next to ⚙, opens a window "About" / "À propos" with:
  - the logo and the name of the application;
  - its version;
  - the state of this version, one of the three below;
  - two groups of links, one link per line with a short hint.

  | State of the version | What the window says |
  |---|---|
  | the running version is the latest | "This is the latest version." / "C'est la dernière version." |
  | a newer version is published | "Version {version} is available." / "La version {version} est disponible.", a link to what each version changes, and a button "Download" / "Télécharger" |
  | the latest version is not known | "The latest version could not be checked." / "La dernière version n'a pas pu être vérifiée.", with a link to the published versions |

  The latest version is not known in three cases:

  - the running version is a beta version;
  - there is no internet access;
  - GitHub answers with an error, or with an answer that the application cannot read.

  The window shows no state while the check is running.

  The links are in this order:

  | Group | Link |
  |---|---|
  | "Help" / "Aide" | the user guide (PDF) |
  | "Help" / "Aide" | the page to report a problem or ask a question |
  | "Sources and licenses" / "Sources et licences" | the text of the licence (Apache-2.0) |
  | "Sources and licenses" / "Sources et licences" | the third-party components and their licences |
  | "Sources and licenses" / "Sources et licences" | the GitHub repository |
  | "Sources and licenses" / "Sources et licences" | the releases of the repository |

  The user guide is downloaded. Every other link opens a page of the GitHub repository in a new tab.

  The window closes with its button "Close" / "Fermer", Escape or a click outside.

- <a id="ef-etat-04"></a>**EF-ETAT-04** New version.
  - **Check**: when the page loads, the browser asks GitHub for the latest published release of the application. A prerelease never counts. The request is in [frontend.md](../technical/frontend.md#new-version).
  - **Notice**: when that release is newer than the running version, a turquoise notice appears under the header. It says "Version {version} is available. You have version {version}." / "La version {version} est disponible. Vous avez la version {version}." Its button "Download" / "Télécharger" opens the page of the release.
  - **Ignoring**: the button "Ignore this version" / "Ignorer cette version" closes the notice for that version. The browser remembers it. The notice comes back for the next version.
  - **Dot**: a dot stays on the button "About" / "À propos" of the header while a newer version exists. It stays even when the user ignores the notice. So ignoring a version never hides that it exists.
  - **After an update**: the notice and the dot disappear as soon as the running version is the latest.
  - **Without internet access or on a GitHub error**: the page shows neither the notice nor the dot. The About window says that the latest version could not be checked ([EF-ETAT-03](#ef-etat-03)).
  - **Beta**: a beta version (`0.9.0-beta`) never checks.

- <a id="ef-etat-05"></a>**EF-ETAT-05** Size of the page. The page grows with the window. On a large window, the whole interface is enlarged. Texts, pictures, grids and windows keep their proportions.

  | Window, at least | Size of the interface |
  |---|---|
  | 1800 px wide and 900 px high | 115% |
  | 2200 px wide and 1100 px high | 130% |
  | 2500 px wide and 1250 px high | 145% |

  - A step needs both its width and its height.
  - The largest step the window reaches applies.
  - The interface never grows beyond 145%, even on a 4K screen.
  - Below the first step, the interface keeps its normal size.
  - A maximised browser reaches the first step on a 1920 × 1080 screen.

- <a id="ef-etat-06"></a>**EF-ETAT-06** Message of the last action. When an action ends, a short message appears at the bottom right of the page. A message also appears when the application refuses an action.
  - Every message has the same dark look, with a gold line around it.
  - The text of a failure is red.
  - A message leaves by itself after a few seconds. A failure stays a little longer.
  - Some messages stay until the user closes them. They have a ✕ button ("Close the message" / "Fermer le message").
  - Several messages are stacked.

### 4.11 Languages

- <a id="ef-lang-01"></a>**EF-LANG-01** Two independent settings, English or French:
  - the **interface language** (English by default): texts, locations, tabs, classes, errors;
  - the **item language** (English by default, like the game):
    - names, types, properties and set bonuses;
    - labels of an item's sheet;
    - words and tooltips of the status icons;
    - on the sheet of a character, names of the statistics, of the resistances and of the types of damage ([`EF-PERS-08`](#ef-pers-08));
    - searched text.

- <a id="rg-lang-01"></a>**RG-LANG-01** Changing the saves folder or a language triggers a scan at the next access. That scan describes the items again. It also counts every save again in the history ([EF-SCAN-08](#ef-scan-08)). The same happens after a new version of the application, or without a history file.

- <a id="rg-lang-02"></a>**RG-LANG-02** Only languages written in the Latin alphabet will be offered, Germanic ones included: French, Spanish, Italian, English, German, Dutch… No Cyrillic, Greek, Arabic, Hebrew, Chinese, Japanese or Korean. The search, by start of word and regardless of accents, is designed for them.

### 4.12 History of the scans

- <a id="ef-bd-01"></a>**EF-BD-01** *Removed*: each scan was copied into a database. The content of the scans is kept nowhere, only their history ([EF-SCAN-08](#ef-scan-08)).

- <a id="rg-bd-01"></a>**RG-BD-01** *Removed*: rewriting of the changed files in the database.

- <a id="rg-bd-02"></a>**RG-BD-02** Every scan with changes is kept in the history. Among the scans without changes, only those within the last 2,000 scans are kept. The history is kept in the data folder ([storage.md](../technical/storage.md#history-files)).

- <a id="ef-bd-02"></a>**EF-BD-02** *Removed*: the database console that could be disabled.

### 4.13 Inventory export

- <a id="ef-exp-01"></a>**EF-EXP-01** The **Full export** button of the Items tab (`Export complet` in French) downloads the whole inventory.
  - **Formats**: CSV (one file per sheet, in a zip), JSON or Excel (`.xlsx`).
  - **Place**: at the bottom of the window "Search", with its explanation under it: "Export the whole inventory, whatever the search" / "Exporter tout l'inventaire, quelle que soit la recherche". The menu of the formats opens above the button.
  - **File**: the backend builds it. Its name holds the word inventory in the interface language, and the local day of the export: `d2r-inventaire-2026-12-11.xlsx`, `d2r-inventory-2026-12-11.zip`.

- <a id="rg-exp-01"></a>**RG-EXP-01** The export holds every indexed item, whatever the search and the filters shown in the Items tab, the items of the archived characters included.
  - **Miscellaneous items** ([RG-OBJ-01](#rg-obj-01)): it follows their setting. While they are hidden, they are not exported. Once listed, they are exported, in "Runes, gems and materials".
  - **Never exported**: the potions and the throwing potions.
  - **Exported**: the Horadric Cube, the three keys of the Pandemonium and the other uber materials.

- <a id="rg-exp-02"></a>**RG-EXP-02** The items are split into sheets, one tab of the workbook or one CSV file each, in this order. A sheet with no items is left out. The first rule that matches wins:

  | Sheet (en / fr) | Items |
  |---|---|
  | Uniques / Uniques | unique quality |
  | Sets / Sets | set quality |
  | Runewords / Mots runiques | runewords, whatever their quality |
  | Rares / Rares | rare quality |
  | Tempered / Trempés | tempered quality |
  | Crafted / Artisanaux | crafted quality |
  | Magic / Magiques | magic quality |
  | Normal / Normaux | superior, normal, inferior and unknown qualities |
  | Charms / Charmes | every charm, whatever its quality: a unique charm is here, not in Uniques |
  | Runes, gems and materials / Runes, gemmes et matériaux | runes, gems and the miscellaneous items without a real quality (keys of the Pandemonium, essences, tokens, organs…) |

  A runeword is recognised first, then a charm, then the quality.

- <a id="rg-exp-03"></a>**RG-EXP-03** The CSV files and the workbook have the same 14 columns.
  - **Columns**, in this order:
    1. name, quality, base type, category;
    2. owner, folder, archived, location;
    3. item level, required level, defense, sockets, ethereal;
    4. properties.
  - **Empty cell**: for a value the item does not have (no required level, no defense, no socket).
  - **Archived and ethereal** read yes / no.
  - **Properties cell**: joins with ` | `:
    1. the properties of the item, those of its runeword and the bonuses of its socketed gems, runes and jewels included ([`EF-OBJ-01`](#ef-obj-01));
    2. then its set bonuses;
    3. then its socketed gems and jewels (not the runes of a runeword), as `<name>: <properties joined by ", ">`, or the name alone for a gem, which has no property line of its own.

- <a id="rg-exp-04"></a>**RG-EXP-04** Languages of the export ([RG-LANG-01](#rg-lang-01)):
  - in the interface language: the names of the sheets, the column headers, the yes / no and the location;
  - in the item language: the texts of the items (name, base, quality, category, properties).

- <a id="ef-exp-02"></a>**EF-EXP-02** File formats.
  - **CSV**: follows RFC 4180 (separator `,`, `\r\n` line endings), in UTF-8 with a BOM so that Excel reads the accents.
  - **Workbook**:
    - the headers are in bold;
    - a cell holding only digits is a number;
    - the creation date is the instant of the export.

- <a id="ef-exp-03"></a>**EF-EXP-03** The JSON file is an array of sheets `{ sheet, label, items }`, holding the complete items as the search returns them.

### 4.14 Item move

Moving items between saves, and inside one save.

- **Invariants**: [Item move](business-rules.md#item-move).
- **Rules taken from the game**: [Game rules about items](business-rules.md#game-rules-about-items-from-the-game-data).
- **Decisions and increments**: Backlog task TASK-8.
- **Codes of the API** of each refusal: [api.md](../technical/api.md#item-move).

- <a id="ef-dep-01"></a>**EF-DEP-01** One or more items are **moved**, never copied: the item leaves its source, it never exists twice.
  - **From**: a character, active or archived (equipment, mercenary, inventory, personal stash, Horadric Cube), or a normal tab of a shared stash.
  - **To**: one of these places of any character or shared stash. The same save is included: between the inventory, the personal stash and the cube of a character, or between two tabs of a stash.
  - **Three ways**:

    | Way | Requirement |
    |---|---|
    | the "Move to…" window | [EF-DEP-03](#ef-dep-03) |
    | drag and drop in the Transfer tab | [EF-DEP-04](#ef-dep-04) |
    | the move buffer, which keeps items aside to drop them later | [EF-DEP-05](#ef-dep-05) |

  - **The moved item is never modified**: only its place changes ([RG-DEP-14](#rg-dep-14)).

- <a id="ef-dep-02"></a>**EF-DEP-02** Picking the items to move.
  - **In the item lists** of the character and stash sheets: each movable row ([RG-DEP-03](#rg-dep-03)) starts with a checkbox ("Select for moving" / "Sélectionner pour le déplacement").
    - The box is hidden at rest, and shown when its row is hovered or holds the keyboard focus.
    - Every box of the list stays visible while one of its items is picked.
    - Ctrl+click on a movable row picks or unpicks it without showing its card.
  - **In the Transfer tab**: a click on an item tile picks or unpicks it.
  - **Marks**: gold marks the item shown and the picked items. The item shown is the one whose card is displayed. The mark goes away with the card.

    | Item | Its row in a list | Its tile in a grid or on a doll |
    |---|---|---|
    | the item shown | a gold highlight, with a gold line on its left | a gold frame and a gold background |
    | a picked item | its box is ticked | the same gold frame and background, and a gold tick in its bottom left corner |

    The read-only sheet of a backup marks no picked item.
  - **Kept**: the picks are kept from one sheet to another, in the order they were made.
  - **Emptied**: when a sheet is read again and a picked item of that owner is no longer there, the whole selection is emptied. A compact item, or a copy of a duplicated item, is named by its order number in its file, and a write may change that number ([RG-DEP-19](#rg-dep-19)).
  - **Pick bar**:
    - the count ("N items selected" / "N objets sélectionnés");
    - "Unselect all" ("Tout décocher");
    - "Move to…" ("Déplacer vers…");
    - "Move to {owner}" ("Déplacer vers {owner}"), in the Transfer tab only. It opens the "Move to…" window with this owner already chosen. The place is still to choose;
    - "Add to a list…" ("Ajouter à une liste…", [EF-FAV-06](#ef-fav-06)).

    "Move to {owner}" shows when at least one item is picked and exactly one of the owners shown holds no picked item. It names this owner. The Transfer tab can show only one owner: the button then shows when the picked items come from other owners.

    | Screen | Place of the bar | When nothing is picked |
    |---|---|---|
    | character sheet | above the tab shown, whatever the tab | no bar |
    | stash sheet | above the tab shown, whatever the tab | no bar |
    | Transfer tab, Move sub-tab | on the strip of the sub-tabs, after the help line | the bar stays, its buttons are disabled. "Move to {owner}" is not shown |

- <a id="ef-dep-03"></a>**EF-DEP-03** "Move to…" window, for the picked items.
  - **Owner**: a single list in three groups: active characters (not mules), mules, shared stashes. Archived owners are shown as "Bob (Mules)".
  - **Place**: then the place, among those the owner has ([RG-DEP-04](#rg-dep-04)). Changing the owner empties the place.
  - **Tiles of the series**: the items of the series are always shown as tiles (image, name in its quality colour, owner and container), all **included** at opening.
    - A click on a tile excludes it, or includes it again.
    - An excluded item is not moved and stays picked. It gives back to the others the cell or the slot it took.
  - **Preview of the series** ([RG-DEP-12](#rg-dep-12)), as soon as a place is chosen:
    - it draws only that place: its grid, or the equipment doll of the character or of the mercenary;
    - the doll of the character shows one weapon set. The first case that applies gives it:
      1. an item arrives in a hand of set II: set II;
      2. an item arrives in a hand of set I: set I;
      3. no item arrives in a hand: the set in hand at the last save;
    - it shows the items already there, and the arriving items at their cells or slots of arrival, outlined in cyan;
    - an arriving item can be dragged to another cell or slot of the preview: the preview is then asked again with that choice, and the next items are placed after it;
    - the real moves use the cell or slot of each item's preview, so that each item lands where shown.
  - **Rearranging the destination**: an item already at the place can also be dragged to another cell or slot of the preview, to make room.
    - It is not a tile of the series. It moves only when the series is moved with "Move", **before** the arriving items, in the order of the drops (an item dropped again goes last).
    - Dropped back on its own place, its rearrangement is cancelled.
    - While a rearrangement exists, a muted note says "Rearranged: the items already there move only when you confirm with “Move”." / "Réorganisation : les objets déjà présents ne seront déplacés qu'en validant avec « Déplacer ».".
    - When the server refuses or warns about a rearrangement, the rearrangement is cancelled at once. "{name}: {message}" shows in error text above the preview, warnings joined by ", ". This text is cleared at the next drop.
    - The application never moves an item already there by itself.
    - The rearrangements are cleared when the place or the owner changes. Including or excluding a tile keeps them.
    - An excluded item of the series that is at the place can be rearranged. Including it again drops its rearrangement.
    - The final toast counts only the arriving items.
  - **Refused or warned items** ([RG-DEP-08](#rg-dep-08)): the tile stays greyed, with its reason under it: the server message, or one line per warning.
  - **"Move" button** ("Déplacer"): available as soon as at least one included item is accepted without warning. Only those items move. While some included items will not move, a warning (warm colour) says:
    - "To be moved ({n} of {total}): {names}" / "À déplacer ({n} sur {total}) : {names}";
    - "Not moved (left in place, still selected): the greyed tiles, reason underneath." / "Non déplacés (laissés en place, toujours sélectionnés) : les tuiles grisées, raison dessous.".
  - **Moves**: the movable items are moved one by one, in the order of the picks. A moved item leaves the selection.
  - **Refusal during the moves**: it stops the series with "Move stopped. {refusal}" / "Déplacement arrêté. {refusal}". The refusal names the item: "{name}: {message}". The items moved before it stay moved.
  - **End**: a toast, then the window closes:

    | Moved | Toast (en / fr) |
    |---|---|
    | one item | "{name} moved to {owner}" / "Objet déplacé vers {owner} : {name}" |
    | all of several | "{n} items moved to {owner}" / "{n} objets déplacés vers {owner}" |
    | part of them | "{n} of {total} items moved to {owner}" / "Objets déplacés vers {owner} : {n} sur {total}" |

  - **Tooltips**: every button of the window, of the pick bar and of the buffer panel has a tooltip saying what it does. That of "Move" says why it is unavailable.

- <a id="ef-dep-04"></a>**EF-DEP-04** Transfer tab ("Transfer" / "Transfert", after Items), sub-tab **Move** ("Move" / "Déplacer", [EF-FAV-01](#ef-fav-01)).
  - **Strip**, at the top. It holds:
    1. the three sub-tabs;
    2. a help line: "Drag an item onto a cell or a slot to move it; click an item to pick it for “Move to…”." / "Glissez un objet sur une case ou un emplacement pour le déplacer ; cliquez sur un objet pour le choisir pour « Déplacer vers… ».";
    3. the pick bar ([EF-DEP-02](#ef-dep-02)).
  - **Windows**: they fill the height of the screen. Each one scrolls its own content. The sub-tab never scrolls as a whole. A tall item card scrolls inside itself ([EF-OBJ-07](#ef-obj-07)).

    | Place | Window |
    |---|---|
    | left | an owner |
    | middle | the buffer ([EF-DEP-05](#ef-dep-05)) |
    | right | an owner |
    | bottom, over the whole width | the Favourites panel ([EF-FAV-04](#ef-fav-04)) |

  - **Choice of an owner**: each owner window starts with two lists and one button per shared stash. The first list holds the characters that are not mules. The second one holds the mules. Both hold the archived characters too, with their folder. An empty list is not shown.
  - **Title of an owner**: it names the owner shown.
    - A character has its portrait, its name, its class and its level. A mule also has a "Mule" badge. The name of an archived character is followed by its folder.
    - A shared stash has its name.
  - **Owners remembered**: the owner of each side comes back at the next opening of the application. Each game mode has its own two owners. A side is empty when its owner no longer exists, or when none was ever chosen.
  - **Free room of a character**: above its grids, the free cells and the room left per item size ([RG-MULE-01](#rg-mule-01)). Hovering a size shows its spots ([EF-MULE-03](#ef-mule-03)). A help line explains the sizes. It is written once for both sides: on the right, or on the left when the right shows no character.
  - **Grids of a character** ([RG-DEP-04](#rg-dep-04)), in two columns:
    1. the equipment, with the mercenary below it;
    2. the inventory, the personal stash below it, then the cube.
  - **Weapon set of a character**: a choice I / II beside the title of the equipment. It is always there, even when set II is empty. So the user can drop a first weapon there. A character opens on the set in hand at the last save. A mule shows no equipment here, so it has no choice.
  - **Grids of a shared stash**: a bar of tabs. The first one is **Overview** ("Overview" / "Vue d'ensemble"). Then comes one tab per normal tab of the stash, empty ones included.
    - A stash opens on Overview.
    - Overview shows the 10 × 10 grids of all the normal tabs together. It does not show the tabs of the gems, of the runes and of the materials.
    - Each other tab shows its grid alone. Its cells have the size of the cells of a character.
    - A grid works the same way in Overview and alone: hover, click, drag and drop.
    - A click opens a tab. An item dragged over a tab opens it too.
    - The open tab stays open when the stash is read again. If the stash cannot be read, its tabs give way to the error. At the next successful reading, the stash opens on Overview.
    - Another stash opens on Overview.
    - The free cells are written in these places:

    | Place | Free cells given |
    |---|---|
    | the name of a normal tab, in the bar | those of this tab |
    | the title of a grid, in Overview | those of its tab ("33 free" / "33 libres") |
    | the line above the grids, in Overview | those of all the normal tabs together ("279 free cells out of 500" / "279 cases libres sur 500") |
    | the line above a grid alone | those of its tab |
    | the tooltip of Overview, in the bar | those of all the normal tabs together, as a full sentence |
    | the tooltip of a normal tab, in the bar | those of this tab, as a full sentence |
    | the tooltip of the free cells in the title of a grid, in Overview | those of its tab, as a full sentence |

  - **Size of the cells**: it follows the width of the owner window, between 24 and 34 pixels. The equipment and the inventory stand side by side when the width allows it.
    - In the Overview of a shared stash, the size goes from 16 to 34 pixels. A row holds three grids at most.
    - The window scrolls its content when some of it does not fit.
  - **Dragging**: the user drags an item from an owner or from the buffer. The item goes onto a cell or a slot of either owner. The hovered cell is the top left cell of the item.
    - While dragging, the cells the item would take are outlined in white.
    - They are outlined in red when it would not fit:
      - in a grid: outside the grid, over another item or over the cells of a hidden item;
      - on a doll: a slot taken, or a slot that does not take this kind of item.
    - This is a local check only: the server decides at the drop.
  - **Drop**: each drop is previewed by the server:

    | Answer of the server | Result |
    |---|---|
    | accepted without warning | the item moves ("{name} moved to {owner}"). The message offers to undo the move ([EF-DEP-07](#ef-dep-07)) |
    | with warnings | the item does not move. "{name} not moved:" / "Objet non déplacé : {name}" lists the warnings |
    | refusal | the item does not move. The server message names it |
    | refusal because the game is running | the item does not move. An alert opens, without a message in the windows ([RG-DEP-10](#rg-dep-10)) |

  - **Message of a refused drop**: it stays until a click on its ✕ or until the next drop. A drop of an item on its own place keeps it. The message of an owner also goes away when its side shows another owner.

    | What refused | Place of the message |
    |---|---|
    | an owner | at the top of its window. "refused here" / "refusé ici" stands next to the title of the grid, of the doll or of the tab |
    | the buffer | above the windows |
    | the removal from the buffer, once the item has moved | above the windows |

  - **Same place**: a drop exactly on the item's own place (same owner, place and cell, or slot of the same weapon set) does nothing.
  - **After a move**: the owners are read again without emptying the grids first. The item is not moved on screen before the answer (no optimistic move).
  - **Floating cards**: hovering an item opens its card over the windows. This works on a grid, on a doll, in the buffer and in the Favourites panel. A favourite opens the card of its first copy.
    - **Content**: the band, the description, the favourite lists that hold the item, then its rolls ([EF-OBJ-07](#ef-obj-07)). The card shows no copies.
    - **Band**: it shows the portrait of the owner, or a chest for a shared stash. It gives the name of the item, its owner, its place and its size in the inventory ("Inventory size: 2 × 3 cells" / "Taille dans l'inventaire : 2 × 3 cases"). For an archived owner, it also gives the archive folder. The name of the owner is a link.
    - **Place at the opening**: the card opens beside the grid or the doll of the item. For an item of the buffer, it opens beside its tile.
    - **Card of a favourite**: for an item of the Favourites panel, the card opens just above the panel, level with its tile. It does not cover the tiles nor the buttons of the panel, unless the user moves it. When the card is taller than the space above the panel, its parts scroll ([EF-OBJ-07](#ef-obj-07)).
    - **Grid that moves**: the grid or the tile moves when the window changes its size, when a message comes above the grids, or when the buffer changes. The card stays beside it, inside the window. The card of a favourite stays above the panel. A card moved by the user keeps its place. A scroll does not move the cards.
    - **Tab of a shared stash**: when the tab of the item closes, its card stays where it is. The card goes up only when the window becomes too low for it. The card still closes by itself, like any other card. If the tab opens again before the card closes, the card is beside its grid.
    - **Highlight**: the item of one card is marked in gold, wherever the sub-tab draws it. This card is the one in front, focused or opened last. Without an open card, no item has this mark. When a card closes, the mark depends on the case:

      | Case | Mark |
      |---|---|
      | the card in front closes, by itself or not | its item loses the mark at the same time |
      | the card in front closes while another card is open, a pinned one for example | the mark goes to the item of the card now in front |
      | a card behind another one closes | the mark does not change |

    - **Closing by itself**: a card closes once the mouse has been off its item and off the card for 0.5 second. This holds for the items of the grids, of the dolls, of the buffer and of the Favourites panel.
      - The mouse can come back on the item or on the card within this time. The card then stays. The count starts again the next time the mouse leaves.
      - A pinned card stays open. Once unpinned, it follows the rule again.
      - The card stays while the keyboard focus is on its item or inside the card. A click of the mouse can also leave the focus there. This focus does not count.
      - The gold mark of the item goes away with the card. The gold frame and the tick stay on an item picked for a move or ticked for the buffer.
      - The card opens again as soon as the mouse comes back on the item. A click there ticks or unticks the item, as usual.
      - When the card closes, a keyboard focus outside it does not move. A focus left inside it by a click is lost.
      - Escape can empty a search field. This does not change the count.
      - The count does not run while another tab or sub-tab is shown. It starts again when the user comes back.
    - **Like the cards of a character sheet** ([EF-PERS-12](#ef-pers-12)): the move by the band, the pin, the fold, the limit of the number of cards, ✕ and the click outside work the same way. Escape closes one card at a time. It closes the one focused last, even pinned. A search field that has the focus and holds a text empties first. A card that grows stays inside the window. A tall card scrolls inside itself ([EF-OBJ-07](#ef-obj-07)). Each tab counts its own cards.

    What a hover does. The first case that applies wins:

    | Case | Result |
    |---|---|
    | an item is being dragged | nothing |
    | the item is being moved, or has just been moved (see "Item just moved" below) | nothing. Its pinned card, if it has one, stays open but does not come to the front |
    | the card of the item is already open | this card comes to the front. It does not take the focus |
    | a card without a pin is open | the new card replaces it |
    | every open card is pinned | the new card opens in addition |

    **Item just moved**: no card opens on it while it is still shown at its former place. No card opens on it either when it arrives under the mouse. The item can also arrive beside the mouse. No card opens then the first time the mouse goes on it. After its arrival, its card opens again in two cases: the mouse leaves the item and comes back, or the mouse goes on another item first. This holds for:

    - a drop on a grid or on a doll, from one side to the other or inside one side;
    - a drop into the buffer or out of it;
    - the undo of a drop ([EF-DEP-07](#ef-dep-07));
    - "Move to…".

    A refused move changes nothing. The card then opens as usual.

    What happens to the open cards:

    | Event | Result |
    |---|---|
    | the mouse leaves the item and its card | the card closes 0.5 second later. A pinned card stays open. So does a card whose item or content holds the keyboard focus |
    | a drag starts | the card without a pin closes and does not come back. The pinned cards stay |
    | the item is no longer there after a move or a scan | its card closes |
    | the side of the item shows another owner | its card closes |
    | the item hovered in the buffer leaves the buffer | its card closes |
    | the favourite hovered has no copy left | its card closes |
    | another tab or sub-tab is shown | the cards come back with it, as they were |

- <a id="ef-dep-05"></a>**EF-DEP-05** Move buffer ("tampon" in French), to collect items from several saves and drop them later.
  - **Putting an item in it**: with the buffer button at the end of its row (sheets, results of the Items tab, spare copies), or by dropping it on the buffer panel of the Transfer tab. The button toggles: on an item already in the buffer, it takes it out.
  - **Putting several items in it**: with the button of a favourite list ([EF-FAV-05](#ef-fav-05)) or of the spare copies ([EF-DEP-08](#ef-dep-08)).
  - **The item stays in its save** until it is dropped ([RG-DEP-15](#rg-dep-15)).
  - **Marks**:
    - an item in the buffer carries a cyan buffer mark on its image and after its name ("In the buffer" / "Dans le tampon"). The banner of a group of copies shows `×N`;
    - an item of a favourite list carries a gold ★ next to it ([EF-FAV-03](#ef-fav-03)).
  - **Buffer panel** ("Buffer (N)" / "Tampon (N)"):
    - a note: "Items set aside. They stay in their save until you drag them onto a grid." / "Objets mis de côté. Ils restent dans leur sauvegarde tant que vous ne les glissez pas sur une grille.";
    - its entries as tiles (image, name, owner, container). They scroll when the window is too low;
    - an invitation, always in view under the entries: "Drag an item here to put it in the buffer." / "Glissez un objet ici pour le mettre dans le tampon.";
    - "Empty the buffer" at the bottom, when there is something to empty;
    - its frame is outlined in white while an item of an owner is dragged over it. A compact item (rune, gem, potion) does not outline it.
  - **Dropping an entry** onto a cell or a slot moves it like any item. It then leaves the buffer.
  - **Taking out**: ✕ takes an entry out. "Empty the buffer" ("Vider le tampon") takes them all out, after a confirmation: "The items stay in their saves." / "Les objets restent dans leurs sauvegardes.".
  - **Picks**: putting an item in the buffer, or taking it out, never changes the picks.
  - **Game running**: the buffer actions work while the game runs ([RG-DEP-10](#rg-dep-10)).

- <a id="ef-dep-06"></a>**EF-DEP-06** Search of the buffer: the option "In the buffer only" / "Dans le tampon uniquement" of the Items tab keeps only the items of the move buffer.
  - It combines with the text and the other filters. The sort, the pages and the counts apply as usual.
  - "Reset filters" clears it.
  - While it is on, the results are read again when an item enters or leaves the buffer.

- <a id="ef-dep-07"></a>**EF-DEP-07** Undo of a drop. After the drop of an item in the Move sub-tab ([EF-DEP-04](#ef-dep-04)), the message of the move has a button "Undo" / "Annuler". With this button, the message stays 10 seconds.
  - **What it does**:
    1. The item goes back to its place of origin: same owner, same grid or doll, same cell or slot.
    2. The owners shown are read again.
    3. A message says "Move undone: {name}" / "Déplacement annulé : {name}". This message has no button.
  - **It is a second move**: it follows the rules of any move. It does not restore the former file.
  - **Which items**: every movable item can go back, with one exception.
    - Compact and duplicated items can go back too ([RG-DEP-19](#rg-dep-19)).
    - The exception is a hidden item taken out of a shared stash. It could not return there ([RG-DEP-18](#rg-dep-18)).
  - **Warnings** ([RG-DEP-08](#rg-dep-08)): they do not stop the undo. The item was on this slot before the drop.
  - **Item that came from the buffer**: it goes back to its place in its save. It does not go back into the buffer.
  - **Last move only**: the button goes away when one of these comes first:
    - 10 seconds have passed;
    - another drop is sent to the server, even if it is then refused;
    - a "Move to…" starts;
    - another message appears;
    - the game mode shown changes.
  - **No button**:
    - after "Move to…";
    - after a refused drop;
    - for a hidden item taken out of a shared stash (see "Which items" above).
  - **Refused undo**: nothing is written, and the item stays where the drop put it.

    | Reason | What the user sees |
    |---|---|
    | another item is on the cell of origin | "{name}: its place of origin is taken" / "{name} : sa place d'origine est prise" |
    | another item is on the slot of origin, and a side shows it there | the same message |
    | another item is on the slot of origin, but no side shows it | the name of the item and the message of the server |
    | the game is running | the same alert as for a drop ([RG-DEP-10](#rg-dep-10)) |
    | a compact or duplicated item is no longer where the drop put it | "{name}: the item is no longer in {owner}" / "{name} : l'objet n'est plus dans {owner}" |
    | any other reason | the name of the item and the message of the server, as for a refused drop |

  - **Place of the message of a refused undo**: the running game is not concerned. Its alert opens in every case. The other messages have this place:

    | Case | Place |
    |---|---|
    | the Move sub-tab is shown, and a side shows the owner of origin | at the top of its window, as for a refused drop |
    | the Move sub-tab is shown, but no side shows this owner | above the windows |
    | the Move sub-tab is no longer shown | at the bottom right, as an error message |

- <a id="ef-dep-08"></a>**EF-DEP-08** Sort out sub-tab of the Transfer tab ("Sort out" / "Faire le tri"). It lists the spare copies, and the stored copies better than a worn one. [RG-OBJ-08](#rg-obj-08) says which copies are listed, and in which order.
  - **Help line**, in the strip beside the sub-tabs. It is the sentence of the overlay ([EF-OVL-11](#ef-ovl-11)). It says which copies the user does not need. It also says that the application moves and deletes nothing by itself.
  - **Two windows**, side by side. They fill the height of the screen. Each one scrolls its own content.

    | Place | Window |
    |---|---|
    | left | "Upgrades" / "Améliorations": the stored copies better than a worn one |
    | right | "Not as good or the same: 102 cells to free" / "Moins bons ou pareils : 102 cases à libérer": the spare copies. When there is no cell to free, the title is only "Not as good or the same" / "Moins bons ou pareils" |

  - **Search field**, above the two windows. It filters both of them.
    - The text is searched as in the Items tab ([EF-RECH-02](#ef-rech-02)).
    - The left window keeps the rows whose stored copy is found. The right window keeps the rows whose spare copy is found.
    - The filter follows the typing after a short delay. The rows already shown stay until the answer.
    - The title of the right window counts the cells of the rows shown.
    - An empty field shows every row.
    - The field keeps its text when the user goes to another sub-tab.
  - **Content of a row**: the image, the name, the owner and the place of the copy, then the [comparison of the two copies](#comparison-of-two-copies). A spare copy also gives the cells it takes in a grid. A copy worn by a mule or by its mercenary takes none, so its row gives no number. Each row has the buffer button ([EF-DEP-05](#ef-dep-05)).
  - **Colours of the comparison**: the label and the values of the worse copy are amber. Those of the better copy are green. The two cards of the row have the same colours. The band of each card starts with the same word as its line.
  - **Click on an owner**: it opens the owner on the copy. This works for both copies of the comparison.
  - **Hover of a row**: it opens the cards of its two copies, side by side. The row is marked in gold. A band above each card names its copy:

    | Window | First card, amber | Second card, green |
    |---|---|---|
    | "Not as good or the same" | "This one", "not as good" / "Celui-ci", "moins bon" | "Kept", "the best one" / "Gardé", "le meilleur" |
    | "Not as good or the same", two copies with the same values | "This one", "the same" / "Celui-ci", "pareil" | "Kept", "same values" / "Gardé", "mêmes valeurs" |
    | "Upgrades" | "Worn" / "Porté" | "This one", "better" / "Celui-ci", "meilleur" |

    - The lines that differ are highlighted in the colour of their card. Each one gives its gap, such as "▼ 5" on the first card and "▲ 5" on the second one.
    - A line can hold two values, such as the two ends of a damage. It then gives one gap per value: "▲ 0 / 2". A 0 means that the value is the same on both copies.
    - A line can also count what the socketed items add. The compared value is then under it: "26 without its socketed items" / "26 sans ses objets sertis".
    - Two copies with the same values have no highlighted line.
    - Both cards are aligned. Each part starts at the same height on both. A part that only one copy has leaves an empty space on the other card.
    - Each card gives the owner and the place of its copy. The rolls and the favourite lists of the copy are under it.
    - Both cards are one card for the user. The user opens, moves, folds, pins and closes them together. They have one set of buttons. Their other gestures are those of the floating cards of Move ([EF-DEP-04](#ef-dep-04)).
    - Cards higher than the sub-tab scroll together.
    - In a narrow window, the second card is under the first one. Its band stays at the bottom until the user reaches it.
  - **"Put all in the buffer"** / "Tout mettre dans le tampon", in the foot of the right window. It puts every spare copy in the buffer.
    - When the search field filters the rows, the button takes the rows shown only. Its text gives their number: "Put these 12 in the buffer" / "Mettre ces 12 dans le tampon". For one row, it is "Put 1 copy in the buffer" / "Mettre 1 exemplaire dans le tampon".
    - A sentence beside it says: "The buffer is in the Move sub-tab. Nothing moves before you drop an item there." / "Le tampon est dans le sous-onglet Déplacer. Rien ne bouge avant que vous y déposiez un objet.".
    - The button is disabled during the action, and while there is no spare copy. During the action, it says "Putting in the buffer…" / "Mise dans le tampon…".
    - A refused copy does not stop the next ones.
    - The action goes on when the user leaves the sub-tab.
    - It writes no save. So it works while the game runs ([RG-DEP-10](#rg-dep-10)).
  - **Result of the button**: a block above the foot has one line per outcome. An outcome without a copy has no line. The block stays until its ✕ or the next use of the button.

    | Outcome | Line |
    |---|---|
    | put in the buffer | "36 items put in the buffer." / "36 objets mis dans le tampon." |
    | already there | "2 items were already in the buffer." / "2 objets étaient déjà dans le tampon." |
    | no longer a spare copy, because the saves changed during the action | "Changed meanwhile, left where they are: {names}." / "Modifiés entre-temps, laissés à leur place : {names}." |
    | refused | "Not put in the buffer: {names}. {reason}" / "Pas mis dans le tampon : {names}. {reason}". Each reason has one line |

  - **Changes of the saves**: the rows follow each scan. The former rows stay until the new ones are read.
  - **Messages**: they are those of the overlay ([EF-OVL-11](#ef-ovl-11)). Each window gives its own message of an empty list, of a search without a result or of the first reading. The reason of a failed reading or of a failed search shows once, above the two windows.

- <a id="rg-dep-01"></a>**RG-DEP-01** The Horadric Cube stays with its character.

  | Move of the cube | Result | Message |
  | --- | --- | --- |
  | between the inventory and the personal stash of its character, or inside one of them | allowed: it moves only there | |
  | to another character (archived or not) or to a shared stash | refused | "The Horadric Cube cannot leave its character: only its inventory or its personal stash." ("Le Cube horadrique ne peut pas quitter son personnage : seulement son inventaire ou son coffre personnel.") |
  | into the cube | refused | "The Horadric Cube cannot be put into itself." ("Le Cube horadrique ne peut pas être placé dans lui-même.") |
  | to the equipment or the mercenary | refused too: the cube is not worn | |
  | into the move buffer | allowed: the cube may still be put there, and a move out of the buffer is checked as any move | |

  - **When**: these refusals come before the checks of the version and of the place.
  - **Where**: they apply to every way of moving: preview, execution and preview of a series, hence drag and drop, "Move to…" and a move from the move buffer.
  - **In a series**: they apply to each item, and the other items of the series still move.
  - **Business rule**: "Horadric Cube" in [Game rules about items](business-rules.md#game-rules-about-items-from-the-game-data). **Technical**: [Horadric Cube](../technical/rules-implementation.md#horadric-cube).

- <a id="rg-dep-02"></a>**RG-DEP-02** One per inventory.
  - **Rule of the game applied**: as in the game, the inventory of a character holds at most one unique of each group of limited uniques ([One unique per inventory](business-rules.md#one-unique-per-inventory)):
    - one Gheed's Fortune;
    - one Annihilus;
    - one Hellfire Torch;
    - one renewed sunder charm, whatever its kind. Renewed Cold Rupture, Renewed Flame Rift, Renewed Crack of the Heavens, Renewed Rotting Fissure, Renewed Bone Break and Renewed Black Cleft share one group.

    The latent sunder charms and the original ones (without "Renewed") are not limited.
  - **Refusal**: moving a limited charm to an inventory that already holds one of its group is refused. The refusal comes before the cells are looked at. Its message names the charm already in the inventory, in the interface language: "Only one charm of this kind per inventory: this character already has “<charm>”." ("Un seul charme de ce type par inventaire : ce personnage a déjà « <charme> ».").
  - **Inside its own inventory**: moving it stays allowed (the item leaves its own place first).
  - **Not limited**: the personal stash, the cube and the shared stashes take any number.
  - **In a series**: a charm put into the inventory by an earlier item counts, and one taken out of it by an earlier item no longer does.
  - **An inventory that already holds several uniques of one group** is reported, not corrected. Neither the game nor the application produces this state: an older tool left it. A warning on the character sheet and in the Transfer tab names the items concerned. Nothing is changed in the save. Only the character's own inventory counts, not its stash, its cube or its mercenary.
  - **Business rule**: "One unique per inventory" in [Game rules about items](business-rules.md#game-rules-about-items-from-the-game-data). **Technical**: [one unique per group per inventory](../technical/rules-implementation.md#one-unique-per-carry1-group-per-inventory).

- <a id="rg-dep-03"></a>**RG-DEP-03** Movable items.
  - **Allowed sources**: the equipment, the inventory, the personal stash or the Horadric Cube of a character, its mercenary, or a normal tab of a shared stash. Only these items have a pick checkbox and a buffer button.
  - **Refused sources**:

    | Item | Message (en / fr) |
    |---|---|
    | of the belt, held by the cursor, on the ground or stored elsewhere | "An item moves only from the inventory, the personal stash, the cube, the equipment or a tab of a shared stash." / "Un objet ne se déplace que depuis l'inventaire, le coffre personnel, le cube, l'équipement ou un onglet d'un coffre partagé." |
    | of a corpse | "An item of a corpse cannot be moved." / "Un objet d'un cadavre ne peut pas être déplacé." |
    | of the iron golem | "The item of the iron golem cannot be moved." / "L'objet du golem de fer ne peut pas être déplacé." |
    | a stack of the materials tab | "A stack of the materials tab cannot be moved." / "Une pile de l'onglet des matériaux ne peut pas être déplacée." |

  - **Chronicle tab**: it holds no item.
  - **Socketed item**: it moves only with the item it is socketed in.
  - **Hidden items** ([RG-OBJ-01](#rg-obj-01)): they have no row, hence no pick checkbox nor buffer button. They move from the layouts ([RG-DEP-18](#rg-dep-18)).

- <a id="rg-dep-04"></a>**RG-DEP-04** Destinations.
  - **Allowed**: the inventory, the personal stash, the cube, the equipment and the mercenary of a character, and a normal tab of a shared stash.
  - **Never**: the belt, the cursor, the ground, a corpse, the materials tab or the chronicle.
  - **Places offered**:

    | Place | "Move to…" | Transfer tab (grids and dolls of the owner) |
    |---|---|---|
    | Inventory | yes | yes |
    | Personal stash | yes | yes |
    | Horadric Cube | **only for a character that has a cube** in its inventory or its personal stash **and is not a mule** | the same |
    | Equipment | **except for a mule** | the same |
    | Mercenary | **only for a character that has a mercenary** | when it has one, shown for a mule too |
    | Tabs of a shared stash | its normal tabs ("Tab N") | its normal tabs |

  - **Cube of a character without one**: the server refuses it, because the item would be invisible in the game: "The character has no Horadric Cube." / "Le personnage n'a pas de Cube horadrique.".
  - **Unknown tab**: a tab number the stash does not have is refused: "The shared stash has no tab {number}." / "Le coffre partagé n'a pas d'onglet {number}.".

- <a id="rg-dep-05"></a>**RG-DEP-05** Place in a grid: inventory 10 × 4, personal stash 10 × 10, cube 3 × 4, shared stash tab 10 × 10.
  - **Cell**: the cell chosen by dragging, which is the top left cell of the item. Otherwise the **first free cell**, column by column from the left, top to bottom in each column. In a series, the items are packed ([RG-DEP-12](#rg-dep-12)).
  - **Size**: the item takes the size of its base in the game tables.
  - **Taken cells**: the cells of the hidden items count as taken. Inside its own save, the moved item first leaves its own cells.
  - **Refusals**:

    | Case | Message (en / fr) |
    |---|---|
    | the item goes beyond the grid | "From this cell, the item would go beyond the grid." / "Depuis cette case, l'objet dépasserait de la grille." |
    | the item covers a taken cell | "The item would cover a taken cell." / "L'objet recouvrirait une case occupée." |
    | no room | "Not enough room for this item at this place." / "Pas assez de place pour cet objet à cet endroit." |
    | size of the item unknown | "The size of this item is unknown: it cannot be placed in a grid." / "La taille de cet objet est inconnue : il ne peut pas être placé dans une grille." |

- <a id="rg-dep-06"></a>**RG-DEP-06** Equipping the character: rules of the game, blocking.

  | Rule | Message when broken (en / fr) |
  |---|---|
  | the slot must accept the type of the item | "This slot does not take this item, which goes on: {slots}." / "Cet emplacement n'accepte pas cet objet, qui va sur : {slots}." |
  | the item must go on some slot | "This item cannot be equipped." / "Cet objet ne peut pas être équipé." |
  | the slot must be free | "This slot already holds an item." / "Cet emplacement contient déjà un objet." |
  | a two-handed weapon needs the other hand of its weapon set free. The exceptions are below the table | "A two-handed weapon needs the other hand free." / "Une arme à deux mains demande l'autre main libre." |
  | a Warlock holds only a grimoire next to a two-handed weapon other than a bow or a crossbow | "With a two-handed weapon, a Warlock can only hold a grimoire in the other hand." / "Avec une arme à deux mains, un démoniste ne peut tenir qu'un grimoire dans l'autre main." |
  | two weapons only for a barbarian, two claws only for an assassin | "Only a barbarian holds two weapons, and only an assassin two claws." / "Seul un barbare tient deux armes, et seule une assassine deux griffes." |
  | arrows only with a bow, bolts only with a crossbow | "Arrows go with a bow, bolts with a crossbow." / "Les flèches vont avec un arc, les carreaux avec une arbalète." |

  - **Exceptions for a two-handed weapon**:
    - A bow or a crossbow takes its quiver in the other hand.
    - A barbarian holds a one-or-two-handed sword in one hand.
    - A Warlock can hold a grimoire next to a two-handed weapon other than a bow or a crossbow.
  - **Two-handed weapon of a Warlock**: the other hand can hold a grimoire, and nothing else.
    - A bow or a crossbow takes only its quiver.
    - The message depends on the two items. It is the same whichever item is already worn:

      | Item in one hand | Item in the other hand | Message |
      |---|---|---|
      | a two-handed weapon, except a bow or a crossbow | a shield | "With a two-handed weapon, a Warlock can only hold a grimoire in the other hand." |
      | a two-handed weapon, except a bow or a crossbow | any weapon, bows and crossbows included | the same |
      | a two-handed weapon, except a bow or a crossbow | arrows or bolts | "Arrows go with a bow, bolts with a crossbow." |
      | a bow | bolts | "Arrows go with a bow, bolts with a crossbow." |
      | a crossbow | arrows | the same |
      | a bow or a crossbow | a shield, a grimoire, a one-handed weapon, another bow or crossbow | "A two-handed weapon needs the other hand free." |

    - The rule of the two-handed weapon comes before the rule of the two weapons.
    - This table applies when the item goes to a free hand. An item dragged onto a taken slot gives "This slot already holds an item.", if the slot accepts the type of the item. If not, the first two rows of the table of the rules give the message.
    - The other classes cannot hold a grimoire next to a two-handed weapon. Only a barbarian with a one-or-two-handed sword can. Its other hand takes the grimoire, with the class warning.
  - **Slot chosen by "Move to…"**: the server goes through the slots in the order of their numbers (1 to 12). For a character, the two hands of one weapon set come last. It is the set that was not in hand at the last save. The server chooses the first slot that takes the item by all these rules. The slots taken by the earlier items of the series count as taken. When none does, the item is refused. The table gives the message, for every class and for the mercenary:

    | Slots that take the type of the item | Message |
    |---|---|
    | a rule refuses the item on at least one of them | the message of the first slot refused by a rule |
    | all are taken, and no rule refuses the item | "This slot already holds an item." |
    | there is none: the item goes on no slot | "This item cannot be equipped." |
    | there is none: the mercenary takes this type nowhere | "The mercenary cannot use this item." |

    Two more cases concern the mercenary only. They come before the others:

    | Case | Message |
    |---|---|
    | the character has no mercenary | "The character has no mercenary." |
    | the application does not know the type of the mercenary | "The mercenary of this character is unknown." |

    Example: a character holds a staff in its right hand. Its left hand is free. The two hands of its second weapon set are taken. The server refuses a shield:

    | Class | Message |
    |---|---|
    | Warlock | "With a two-handed weapon, a Warlock can only hold a grimoire in the other hand." |
    | another class | "A two-handed weapon needs the other hand free." |

  - **Slot chosen by dragging**: it is checked as it is.

- <a id="rg-dep-07"></a>**RG-DEP-07** Equipping the mercenary: blocking. Sources: Maxroll, Amazon Basin and DiabloBytes.
  - **Every mercenary** takes any helm (circlets included) and any body armour.
  - **Per mercenary**:

    | Mercenary | Takes | Does not take |
    |---|---|---|
    | Rogue (Act 1) | a bow in its right hand, Amazon bows included | crossbow, quiver |
    | Desert mercenary (Act 2) | a spear, polearm or javelin | Amazon spear, Amazon javelin |
    | Iron Wolf (Act 3) | a one-handed sword and a shield | a class shield (paladin, necromancer) |
    | Barbarian (Act 5) | a sword, one- or two-handed, in its right hand, or a one-handed sword in each hand; the barbarian helms | |

  - **Two-handed weapon**: it needs its other hand free.

  - **Refusals**:

    | Case | Message (en / fr) |
    |---|---|
    | druid pelts, and the items of another class than the mercenary's equivalent class | "Reserved for the {class} class." / "Réservé à la classe {class}." |
    | neck, ring, belt, boots, gloves or second weapon set: a mercenary has none | "The mercenary does not use this slot." / "Le mercenaire n'utilise pas cet emplacement." |
    | an item type it takes nowhere | "The mercenary cannot use this item." / "Le mercenaire ne peut pas utiliser cet objet." |
    | no mercenary | "The character has no mercenary." / "Le personnage n'a pas de mercenaire." |

- <a id="rg-dep-08"></a>**RG-DEP-08** Warnings when equipping. None comes after a refusal.
  - **For the character**, in this order:

    | Warning | Message (en / fr) |
    |---|---|
    | class | "Reserved for the {class} class." / "Réservé à la classe {class}." |
    | level, against the complete required level of the item ([`RG-OBJ-02`](#rg-obj-02)) | "Requires level {required}; the character is level {actual}." / "Demande le niveau {required} ; le personnage est au niveau {actual}." |
    | strength | "Requires {required} strength; the character has {actual} (base {base})." / "Demande {required} en force ; le personnage en a {actual} (base {base})." |
    | dexterity | "Requires {required} dexterity; the character has {actual} (base {base})." / "Demande {required} en dextérité ; le personnage en a {actual} (base {base})." |

  - **For the mercenary**, in this order. None of these warnings when its experience is unknown.

    | Warning | Message (en / fr) |
    |---|---|
    | level, against its level computed from its experience | "Requires level {required}; the mercenary is level {actual}." / "Demande le niveau {required} ; le mercenaire est au niveau {actual}." |
    | strength | "Requires {required} strength; the mercenary has {actual} (base {base})." / "Demande {required} en force ; le mercenaire en a {actual} (base {base})." |
    | dexterity | the same, for the dexterity |

  - **Required strength and dexterity**: the complete requirements of the item, those of its card ([`RG-OBJ-03`](#rg-obj-03): requirement percent, ethereal, socketed items).
  - **Compared with the effective values**: as in the game, with the **effective** strength and dexterity of the wearer. The warning gives the effective value and the base value.
    - Character: its points given, plus the bonuses of its **active items**.
    - Mercenary: the values of its type and level, plus the bonuses of the items it wears only (neither the charms nor the items of the character).
  - **Active items of the character**: the items it wears, with one weapon set, and the charms of its inventory. They do not include the other weapon set, the charms of its personal stash or cube, nor the items of its mercenary.
  - **Weapon set of the check** ([The two tabs of weapons](calculation-engine.md#the-two-tabs-of-weapons)):

    | The item goes to | Weapon set of the check |
    |---|---|
    | a hand | the weapon set of this hand |
    | another slot | the weapon set in hand at the last save |

  - **What an active item gives**:
    - its own strength and dexterity, and "+all attributes";
    - the bonuses per character level;
    - those of its runeword;
    - those of the jewels in its sockets;
    - those of the runes and gems in its sockets, by the kind of item: weapon, shield, or helm and body armour (Fal +10 strength, Ko +10 dexterity);
    - for a set item, its own set bonuses (shown in green on the item), unlocked by the active pieces of its set: by their number for most sets, by the other pieces worn for Civerb's Ward;
    - the bonuses of the whole set: its partial bonuses by the number of pieces worn, its full set bonuses with every piece.
  - **Pieces worn**: only the active items count as pieces worn, each piece once. The mercenary counts only its own pieces.
  - **The moved item** never counts for its own requirement.
  - **Leaving the active items**: an item that a move takes out of the active items (a charm leaving the inventory) no longer counts. In a series, each item is checked with the state left by the items before it.
  - **Usable items only**, as in the game: an active item counts only if the wearer can use it. The wearer must meet its level, its class, its strength and its dexterity. The strength and dexterity of the wearer count the other items, never the item's own bonus. An item that does not count (a red item in the game) raises nothing ([`RG-PERS-01`](#rg-pers-01)).
  - **Answer**: the server answers warnings without refusing the move. The interface does not move an item with warnings: its tile is greyed in "Move to…", and a drop in the Transfer tab moves nothing.

- <a id="rg-dep-09"></a>**RG-DEP-09** Versions: the source save and the destination save (for a shared stash, the destination tab) must be of the same version.
  - **Otherwise** the move is refused.
  - **Message**: "The two saves are of different versions ({source} and {destination}): the item cannot go from one to the other." / "Les deux sauvegardes sont de versions différentes ({source} et {destination}) : l'objet ne peut pas passer de l'une à l'autre.".

- <a id="rg-dep-10"></a>**RG-DEP-10** Game running.
  - **Refused**: while `D2R.exe` runs, every preview and every move is refused, with no way to force it, unlike archiving ([RG-ARC-04](#rg-arc-04)).
  - **Alert**: the interface opens an alert with a single button:
    - title: "Diablo II: Resurrected is running" / "Diablo II: Resurrected est lancé";
    - text: "Quit the game before moving items: the move cannot be forced while the game is running." / "Quittez le jeu avant de déplacer des objets : le déplacement ne peut pas être forcé pendant que le jeu tourne.".
  - **In "Move to…"**: "Move" can be pressed again once the game is closed.
  - **Buffer**: putting an item in the buffer, taking it out and emptying the buffer are allowed: they write no save. Dropping an item from the buffer is a move, so it is refused.

- <a id="rg-dep-11"></a>**RG-DEP-11** Item changed since it was shown.
  - **Fingerprint**: the move carries the fingerprint of the item as it was last read. The fingerprint does not depend on where the item lies ([Fingerprint](business-rules.md#fingerprint)).
  - **Refusal**: if the item no longer has it, the move is refused and nothing is written: "The item changed since it was shown: rescan the saves, then try again." / "L'objet a changé depuis son affichage : relancez un scan, puis réessayez.".
  - **Moved in the game**: an item only moved in the game keeps its fingerprint.
  - **During a series**: the identifiers are recomputed after each move. Before each item after the first, the source is read again and the item is found by its fingerprint (identical items are interchangeable). An item no longer there stops the series ("the item is no longer in {owner}" / "l'objet n'est plus dans {owner}").

- <a id="rg-dep-12"></a>**RG-DEP-12** Series: the items of "Move to…" are previewed in their order on a simulated destination.
  - **Room taken**: each **accepted** item (warnings included) takes its cells or its slot for the next ones, as the real moves will.
  - **Partial move**: a refused item takes no room and does not stop the others. The movable items move. The refused or warned ones stay in place and stay picked.
  - **Limited uniques**: the same rule counts the limited uniques of [RG-DEP-02](#rg-dep-02) placed or taken out by earlier items.
  - **Packing**: the items are placed in this order:
    1. those whose cell or slot was chosen by dragging;
    2. then the largest first: height, then area, then the order of the picks.

    The order of the tiles in the window does not change, and the moves are made in the placing order.
  - **No room left**: if an item still finds no room in a grid, the application looks for other cells for the items coming from another save, until every item fits (or as many as possible). An item already placed by dragging never moves.
  - **Example**: a 2 × 3 and a 2 × 4 picked in that order, with one 2 × 4 room and one 2 × 3 room left: both go in.

- <a id="rg-dep-13"></a>**RG-DEP-13** Writing, all or nothing.
  - **Saves rewritten**: one (a move inside one file) or two (source then destination).
  - **Steps**, for each save:
    1. before it is rewritten, it is copied next to itself as `<file name>.bak`. Only the last copy is kept: each move overwrites it;
    2. its new content is written to `<file name>.tmp`;
    3. the `.tmp` is renamed over the save.
  - **Check**: each rewritten save is read back first and must hold exactly the expected items, otherwise nothing is written.
  - **Failures**, which leave the saves as they were:

    | Failure | Message (en / fr) |
    |---|---|
    | the move fails | "The move failed; no save was changed." / "Le déplacement a échoué ; aucune sauvegarde n'a été modifiée." |
    | the saves cannot be rewritten | "The saves could not be rewritten; no save was changed." / "Les sauvegardes n'ont pas pu être réécrites ; aucune sauvegarde n'a été modifiée." |

  - **Interrupted rename**: if a rename fails and the saves already rewritten cannot be put back, the message names their safety copies. Its wording depends on the number of these saves:

    | Saves that keep their new content | Message (en / fr) |
    |---|---|
    | one | "The move was interrupted and one save keeps its new content; its original is in its safety copy: {files}" / "Le déplacement a été interrompu et une sauvegarde garde son nouveau contenu ; son original est dans sa copie de sécurité : {files}" |
    | several | "The move was interrupted and some saves keep their new content; their original is in their safety copy: {files}" / "Le déplacement a été interrompu et des sauvegardes gardent leur nouveau contenu ; leur original est dans leur copie de sécurité : {files}" |
  - **Guarantee**: an item is never lost nor doubled.
  - **One write at a time**: move, archiving, backup and git commit wait for each other.
  - **Backups**: the `.bak` and `.tmp` files are neither backed up nor committed ([RG-COP-05](#rg-cop-05)).
  - **After a move**, the next scan sees the item at its new place.

- <a id="rg-dep-14"></a>**RG-DEP-14** The moved item is never modified: it is moved as it is, its socketed items and its unique identifier included. Only its place changes ([Graft of bytes](business-rules.md#graft-of-bytes)).

- <a id="rg-dep-15"></a>**RG-DEP-15** Buffer: the buffer holds **references**, not items. An item put in the buffer stays in its save until it is dropped, and nothing is lost if the buffer is.
  - **Refused**:

    | Item | Message |
    |---|---|
    | what the move refuses as a source ([RG-DEP-03](#rg-dep-03)) | the message of the move |
    | a hidden item while the setting hides them ([RG-DEP-18](#rg-dep-18)) | see [RG-DEP-18](#rg-dep-18) |
    | the same item twice | "The item is already in the buffer." / "L'objet est déjà dans le tampon." |
    | an item whose save changed since the last scan, another item being at its place | the message of the move ([RG-DEP-11](#rg-dep-11)) |

    When favourites are put in the buffer, an item changed since the last scan is counted as not found.
  - **At each read**, each reference is looked for in its save, then in the save of the same name in the other archive folders. The character may have been archived since.

    | Reference | Result | Message (en / fr) |
    |---|---|---|
    | its item is no longer there | removed | "Removed from the buffer: {name}. The item is no longer in the saves." / "Retiré du tampon : {name}. L'objet n'est plus dans les sauvegardes." |
    | its item was modified | removed | "… The item was modified in its save." / "… L'objet a été modifié dans sa sauvegarde." |
    | its save cannot be read (locked by the game, read error) | kept, unverified. It cannot be dragged, but can be removed | "Not checked: {name} ({file} cannot be read), kept in the buffer." / "Non vérifié : {name} ({file} ne peut pas être lu), gardé dans le tampon." |

    These messages stay until closed.
  - **Change of saves folder**: it makes every reference missing.
  - **Identical items without identifier** are interchangeable.
  - **After a successful drop**, the reference leaves the buffer.
  - **Stored** in the data folder ([storage.md](../technical/storage.md#move-buffer)).

- <a id="rg-dep-16"></a>**RG-DEP-16** Unreadable saves and missing owners.

  | Case | Message (en / fr) |
  |---|---|
  | a source or destination save that cannot be read entirely | "The save {file} cannot be read entirely: {reason}" / "La sauvegarde {file} ne peut pas être lue entièrement : {reason}" |
  | a shared stash with a read error in any tab | refused whole, as above |
  | an item that does not exist | "Item not found in the save." / "Objet introuvable dans la sauvegarde." |
  | a shared stash that does not exist | "Shared stash not found: {name}" / "Coffre partagé introuvable : {name}" |
  | an owner or an archive folder that does not exist | not found |

- <a id="rg-dep-18"></a>**RG-DEP-18** Hidden items (features "potion images" and "hidden consumables").
  - **Movable**: the layouts show some hidden items ([RG-OBJ-01](#rg-obj-01)): those of the inventory, the personal stash, the cube or the equipment of a character, and those of a normal tab of a shared stash. Such an item can be selected, with its card. It moves like any item, by drag and drop or "Move to…", with the usual checks (free cells, game running, item changed…).
  - **While the setting hides them**:
    - it never goes to a shared stash, not even to another tab of its own. This holds for each hidden item of a series, and the other items of the series still move. Message:
      - English: "This item cannot go to a shared stash while the miscellaneous items are hidden from the lists (see the settings): only to the inventory, the personal stash, the cube or the equipment of a character."
      - French: "Cet objet ne peut pas aller dans un coffre partagé tant que les objets divers sont masqués des listes (voir les réglages) : seulement dans l'inventaire, le coffre personnel, le cube ou l'équipement d'un personnage."
    - it does not go into the buffer. Message: "This item does not go into the buffer while the miscellaneous items are hidden from the lists (see the settings): move it from the layout of its owner." / "Cet objet ne va pas dans le tampon tant que les objets divers sont masqués des listes (voir les réglages) : déplacez-le depuis la disposition de son propriétaire.";
    - a reference put in the buffer while they were listed stays there.
  - **With the setting on**, these items are listed and move like any item, to a shared stash and into the buffer.
  - **Potions**: a potion is never worn: the equipment and the mercenary refuse it ([RG-DEP-06](#rg-dep-06)).
  - **Belt**: the items of the belt stay out of reach ([RG-DEP-03](#rg-dep-03)).
  - **In the interface**:
    - a hidden item is drawn in the layouts with its image (the pictogram of its category for the few items without a game image);
    - it has no row, no pick checkbox and no buffer button;
    - it is picked for "Move to…" by a click on its tile in the Transfer tab;
    - a refusal is shown like any refused move;
    - the cells of a hidden item that is not served are hatched ("Miscellaneous item (not listed)" / "Objet divers (non listé)").

- <a id="rg-dep-19"></a>**RG-DEP-19** Compact items (Backlog task TASK-49): an item the game saves without identifier.
  - **Which items**:
    - runes, gems and skulls;
    - the healing, mana, stamina, antidote, thawing and rejuvenation potions, elixir;
    - scrolls of town portal and identify;
    - the quest items of the acts: Scroll of Inifuss, Key to the Cairn Stones, Jade Figurine, Golden Bird, Lam Esen's Tome, Horadric Scroll, Mephisto's Soulstone, Book of Skill, Khalim's Eye, Heart and Brain, Scroll of Resistance (not the Potion of Life nor Malah's Potion);
    - gold, torch, ear.
  - **Where it moves**: only inside its own save: between the inventory, the personal stash, the cube and the equipment of its character, or between the tabs of its shared stash.
  - **Refused**: any other destination, and the buffer: "The item cannot be moved out of its character." / "L'objet n'est pas déplaçable hors du personnage.". This also holds for each such item of a series, and the other items of the series still move.
  - **Socketed**: a socketed rune or gem moves with its item.
  - **No buffer button** on such an item.
  - **Other items** are named by their game identifier, which does not change when they move.
  - **Duplicated item**: when several items hold the same identifier, each of them carries an orange ⧉ mark ("Duplicated identifier: another item has the same game identifier (duplicated item)." / "Identifiant en double : un autre objet porte le même identifiant du jeu (objet dupliqué).") on its row, its tiles and its buffer tile. It stays movable.

- <a id="rg-dep-17"></a>**RG-DEP-17** Messages: the server gives the reason only. The interface names the item in front of it ("{name}: {message}" / "{name} : {message}"). Every message is in the interface language. The names of the items are in the item language.

### 4.15 Restore from a backup

- <a id="ef-rst-01"></a>**EF-RST-01** A character of a dated backup can be restored into the saves. The backup is one of the game mode shown (`<backup folder>/YYYYMMDD-<mode>`, [EF-COP-01](#ef-cop-01), [`RG-MOD-10`](#rg-mod-10)). The character may be active or archived in it. All its files ([RG-ARC-01](#rg-arc-01)) are copied back from the backup. Only characters are restored: the shared stash (`.d2i`) is not.

- <a id="ef-rst-02"></a>**EF-RST-02** The **Restore** window of the Backups tab ([EF-COP-03](#ef-cop-03)) lists the dated backups, newest first, with their number of characters.
  - **Above the list**: the game mode shown, then a help line: "Click a backup to see its characters and restore one." / "Cliquez sur un backup pour voir ses personnages et en restaurer un."
  - **The row of a backup** has:
    - a mark that says the row opens;
    - a folder button, to open the folder of the backup ([EF-RST-03](#ef-rst-03));
    - a bin button, to delete the backup ([EF-RST-04](#ef-rst-04)).
  - **Characters of a backup.** A click on a backup lists its characters inside the Restore window, in place of the backups.
    - The characters are simple rows, grouped by folder. They look like the rows of the narrow list ([`EF-PERS-07`](#ef-pers-07)). The active characters come first, then the archive folders.
    - The archive folders are sorted by name. The order is the alphabetical order of the browser.
    - Above them, the window shows:
      - the way back, "All backups" / "Tous les backups";
      - the day of the backup;
      - a help line: "Click a character to see its sheet as it was that day, and restore it." / "Cliquez sur un personnage pour voir sa fiche de ce jour-là et le restaurer."
    - A row opens with a click, Enter or Space.
  - **Sheet of a character.** A character opens its sheet **read-only**, in a window over the tab, at the size of the sheet.
    - Its header holds:
      - the day of the backup, "Backup of {date}" / "Backup du {date}";
      - the mark "Read only" / "Lecture seule";
      - the main button, "Restore" / "Restaurer".
    - The sheet shows every tab, the items and their detail.
    - It has no move and no buffer.
    - Its rows and tiles have no buffer mark and no favourite mark.
    - The card of an item has no box of the favourite lists under it.
    - Its owners have no links.
    - The cross of the sheet or a click outside the window closes it.
    - Each press of Escape does the first of these steps that applies:
      1. empty the filter of the sheet, when it has the focus and holds a text;
      2. close what is open in the sheet: the item cards and the detail of a value ([EF-PERS-05](#ef-pers-05));
      3. close the window.
    - After the window closes, the characters of the backup are still listed.
  - **Restore.** The button asks for a confirmation. The current character is set aside, not deleted. The result is then written in the sheet, under its header:
    - after a restore: where the character was restored, and the full path of the folder where the current one was set aside;
    - on a refusal: the reason.

- <a id="ef-rst-03"></a>**EF-RST-03** Opening the folders of the backups in the Explorer of Windows, from the Backups tab.

  | Button | Where | Folder opened |
  |---|---|---|
  | "Open the backup folder" / "Ouvrir le dossier des backups" | at the bottom of the state window ([EF-COP-03](#ef-cop-03)) | the backup folder of the settings |
  | the folder button, "Open the folder of the backup of {date}" / "Ouvrir le dossier du backup du {date}" | on the row of each dated backup | the dated folder of that backup |

  - The folder button does not open the list of the characters of the backup.
  - Only these folders can be opened: the backup folder of the settings, and a dated backup that the list shows. No other path is ever opened.
  - A folder is never created by its opening.
  - "Open the backup folder" is disabled when the backup folder cannot be opened. Its tooltip gives the reason:

    | Case | Tooltip |
    |---|---|
    | no backup folder is set | "No backup folder is set. Choose one in the Settings window." / "Aucun dossier des backups n’est réglé. Choisissez-en un dans la fenêtre Paramétrage." |
    | the backup folder is set but does not exist on the disk | "The backup folder {dir} was not found on the disk." / "Le dossier des backups {dir} est introuvable sur le disque." |

  - A refused opening shows its reason. For the backup folder, the reason is under the button. For a dated backup, it is above the list. The reasons are:

    | Case | Reason |
    |---|---|
    | no backup folder is set | "No backup folder configured" / "Aucun dossier de backup n'est configuré" |
    | the backup folder is not on the disk | "Backup folder not found: {dir}" / "Dossier de backup introuvable : {dir}" |
    | the dated backup is no longer there | "No backup of the day {day}" / "Aucun backup du jour {day}" |

  - Each opening, done or refused, is written to the log ([EF-JRN-01](#ef-jrn-01)).

- <a id="ef-rst-04"></a>**EF-RST-04** Deleting a dated backup. The row of each dated backup has a bin button, "Delete the backup of {date}" / "Supprimer le backup du {date}". The button deletes that backup. Backups are deleted one at a time.
  1. A confirmation is asked: "Delete the backup of {date}?" / "Supprimer le backup du {date} ?". Its button is "Delete" / "Supprimer", shown as a dangerous action. The confirmation says that:
     - the backup goes to the Windows Recycle Bin, from where it can be put back by hand;
     - its characters can no longer be restored from the list.
  2. Once confirmed, the whole dated folder of the backup is sent to the Windows Recycle Bin.
  3. The list of the dated backups is read again.

  - Without the confirmation, nothing happens.
  - A refused deletion shows its reason above the list of the dated backups. The list stays as it was ([RG-RST-08](#rg-rst-08)).
  - Each deletion, done or refused, is written to the log ([EF-JRN-01](#ef-jrn-01)).
  - The oldest backups removed after a backup of the saves follow another rule: they are deleted for good, without the Recycle Bin ([RG-COP-08](#rg-cop-08)).

- <a id="rg-rst-01"></a>**RG-RST-01** The restore is refused while `D2R.exe` is running, and cannot be forced.

- <a id="rg-rst-02"></a>**RG-RST-02** Where the restored character goes, "in its place":

  | Character of that name in the saves | Restored into |
  |---|---|
  | exists (active, or in an archive folder) | the folder where it is |
  | none | the folder it had in the backup: active, or its archive folder, created if missing |

- <a id="rg-rst-03"></a>**RG-RST-03** Several characters of that name in the saves (active and archived, or in two archive folders): the restore is refused. The message names their folders: "Several characters are named {name} ({folders}): keep only one before restoring." / "Plusieurs personnages s'appellent {name} ({folders}) : n'en gardez qu'un avant de restaurer.".

- <a id="rg-rst-04"></a>**RG-RST-04** The current character is never overwritten: its files are set aside, outside the saves folder.
  - **Where**: `<data folder>\set-aside\YYYYMMDD\<Name>-HHMMSS\`, with the local date and time of the restore. The data folder is the folder of the settings of the application. It is the one chosen during the installation ([`EF-INS-01`](#ef-ins-01)), in the Windows profile of the user by default ([storage.md](../technical/storage.md#data-folder)). The user can put the character back by hand from there.
  - **How**:
    1. the files are copied there;
    2. each copy is compared with its original;
    3. only then are the originals deleted.

    The two folders may be on different drives.
  - **Folder already there**: the restore is refused.
  - **Never deleted**: the application never deletes a version set aside.

- <a id="rg-rst-05"></a>**RG-RST-05** *Withdrawn*: an archive folder named `backup` blocked a restore ([`RG-ARC-05`](#rg-arc-05)).

- <a id="rg-rst-06"></a>**RG-RST-06** Nothing is overwritten.
  - A file of the character's name may stay in the target folder once the current character is set aside: a file without its save, for instance. Such a file refuses the restore.
  - The files are copied with their original date, through a temporary file then a rename ([RG-COP-03](#rg-cop-03)).
  - The backup itself is never modified by a restore ([RG-COP-02](#rg-cop-02)).

- <a id="rg-rst-07"></a>**RG-RST-07** All or nothing: every check takes place before the first write.
  - **A write fails**: the files already restored are removed, the current character is put back, and the folders created are removed. The message is "Restore interrupted ({reason}), files put back" / "Restauration interrompue ({reason}), fichiers remis en place".
  - **A file of the current character cannot be put back**: its set-aside copy is kept, and the message gives its folder.
  - **A set-aside copy differs from its original**: the restore is cancelled before anything is deleted.
  - **Not found**: an unknown day of backup, or a character absent from the place asked in the backup.

- <a id="rg-rst-08"></a>**RG-RST-08** Refusals of the deletion of a dated backup ([EF-RST-04](#ef-rst-04)):

  | Case | What happens |
  |---|---|
  | a backup of the saves is running | refused, and cannot be forced: "A backup is running: wait for its end before deleting a backup." / "Un backup est en cours : attendez sa fin avant de supprimer un backup." |
  | another dated backup is being deleted | refused: "A backup deletion is running: wait for its end before deleting a backup." / "Une suppression de backup est en cours : attendez sa fin avant de supprimer un backup." |
  | an import of the data is writing | refused: "An import of the data is running: wait for its end before deleting a backup." / "Un import des données est en cours : attendez sa fin avant de supprimer un backup." |
  | a backup of the collection is being restored ([EF-COL-11](#ef-col-11)) | refused: "A restore of the collection is running: wait for its end before deleting a backup." / "Une restauration de la collection est en cours : attendez sa fin avant de supprimer un backup." |
  | the folder is not a dated backup that the list shows: another game mode, a dated folder without a mode, any other name | refused as unknown: "No backup of the day {day}" / "Aucun backup du jour {day}" |
  | the Windows Recycle Bin refuses the folder | the deletion fails and the folder stays: "The backup {day} could not be sent to the Recycle Bin: {reason}" / "Le backup {day} n'a pas pu être envoyé à la corbeille : {reason}" |

  During a deletion:

  | Asked meanwhile | What happens |
  |---|---|
  | a backup of the saves, manual or scheduled | it waits for the end of the deletion |
  | a restore of a backup of the collection ([EF-COL-11](#ef-col-11)) | refused: "A backup deletion is running: wait for its end before restoring the collection." / "Une suppression de backup est en cours : attendez sa fin avant de restaurer la collection." |
  | an import of the data ([EF-DON-02](#ef-don-02)) | refused: "A backup deletion is running: wait for its end before importing the data." / "Une suppression de backup est en cours : attendez sa fin avant d'importer les données." |
  | a restore of a character | not refused |

  - **Invalid folder name**: refused.

### 4.16 Favourite lists

Named lists of favourite items (a set to gather, the gear of a build, the items of a runeword). A list can be put in the move buffer in one action, so that its items are ready to be moved (Backlog task TASK-26).

- **Rules and their sources**: [business-rules.md](business-rules.md) ("Favourite lists").
- **Routes**: [api.md](../technical/api.md#favourite-lists).
- **Files**: [storage.md](../technical/storage.md#favourite-lists).

- <a id="ef-fav-01"></a>**EF-FAV-01** The Transfer tab has three sub-tabs:
  - **Move** ("Move" / "Déplacer"), shown by default: the screen of [EF-DEP-04](#ef-dep-04), which takes the full width;
  - **Favourites** ("Favourites" / "Favoris"): the screen of [EF-FAV-02](#ef-fav-02);
  - **Sort out** ("Sort out" / "Faire le tri"): the screen of [EF-DEP-08](#ef-dep-08).

  The last one chosen is remembered. Moving from one to the other keeps the owners chosen in Move and its open cards. The sub-tab bar is at the left of the strip. Every sub-tab takes the full width of the application.

- <a id="ef-fav-02"></a>**EF-FAV-02** The Favourites sub-tab has three windows, side by side. They fill the height of the screen. Each one scrolls its own content. The sub-tab never scrolls as a whole. A tall item card scrolls inside itself ([EF-OBJ-07](#ef-obj-07)).

  | Place | Window |
  |---|---|
  | left | "Favourite lists" / "Listes de favoris": the lists |
  | middle | the open list: its items |
  | right | "Add items" / "Ajouter des objets": the search of items to add |

  - **Help line**, in the strip beside the sub-tabs: "A list follows its items wherever they move. Click an owner to open it on the item." / "Une liste suit ses objets où qu'ils aillent. Cliquez sur un propriétaire pour l'ouvrir sur l'objet.".
  - **Without any list**, the three windows stay:

    | Window | What it shows |
    |---|---|
    | the lists | "No favourite list yet." / "Aucune liste de favoris pour le moment.", and the field of a new list |
    | the open list | "No list is open." / "Aucune liste n'est ouverte." |
    | "Add items" | the search field, disabled, and "Open a list to add items to it." / "Ouvrez une liste pour y ajouter des objets." |

  - **Refusal of the server**: the window of the action shows its message until the next action.

    | Window | The message also goes |
    |---|---|
    | the lists | when the user gives up a rename: Escape, ✕, a click elsewhere, or an empty or unchanged name |
    | the open list | when the user clicks a list, or the name of a list under an item card |
    | the open list | when another list opens, for instance after a creation or a deletion |
    | the open list | when the open list takes a new name |

    A refused addition from "Add items" shows an error toast instead.
  - **Window of the lists**. The lists are sorted by name regardless of case. "œ" is sorted as "oe" and "æ" as "ae" ([business-rules.md](business-rules.md#ligatures-in-the-sorted-names)).
    - Each list gives its number of items. When some are not found, it also gives their number: "3 items · 1 not found" / "3 objets · 1 introuvable".
    - A click opens a list. Its items show from the top. The first list is open when none is chosen. The open list has a gold line on its left.
    - ✎ ("Rename" / "Renommer") turns the name into a field. The name is selected in the field. The keys are written under it: "Enter renames, Escape cancels." / "Entrée renomme, Échap annule.".

      | Action | Result |
      |---|---|
      | Enter, or the button "Rename", on a new name | the list takes the new name |
      | Escape, ✕, or a click elsewhere | the name stays as it was |
      | Enter, or the button "Rename", on an empty or unchanged name | the name stays as it was |
      | a name the server refuses ([RG-FAV-04](#rg-fav-04)) | the field stays open, with the message under the lists |

    - The bin ("Delete the list" / "Supprimer la liste") asks for a confirmation:
      - title: "Delete the list?" / "Supprimer la liste ?";
      - text: "The list {name} is deleted; its items stay in their saves." / "La liste {name} est supprimée ; ses objets restent dans leurs sauvegardes.".
    - The foot of the window has the field "New list" / "Nouvelle liste" and the button "Create" / "Créer". The button is disabled while the field is blank. The new list opens. The foot does not scroll.
  - **Window of the open list**. Its title is the name of the list. Without an open list, the title is "Favourite list" / "Liste de favoris".
    - The first line sums up the list: "3 items · 2 found · 1 not found · In the order they were added." / "3 objets · 2 trouvés · 1 introuvable · Dans l'ordre de leur ajout.". The part "not found" shows only when an item is not found.
    - An empty list shows "This list is empty." / "Cette liste est vide." instead.
    - The items are in the order of the list. A new item goes at the end. An item put back by "Undo" takes its place again ([EF-FAV-07](#ef-fav-07)).
    - Each item has one row. The rows are described below.
    - A click on the row of an item found ticks it ([EF-FAV-09](#ef-fav-09)). The links and the buttons of the row keep their role, and never tick it. "Select all" and "Unselect all" are at the right of the first line.
    - The foot has the button "Put in the buffer" / "Mettre dans le tampon" ([EF-FAV-05](#ef-fav-05)). A sentence beside it says what the button does, or why it is disabled ([EF-FAV-09](#ef-fav-09)). In a narrow window, the sentence is above the button.
  - **Row of an item found**:
    - its image, and its name in the colour of its quality;
    - one line per copy: the owner, then the place ("Bob (Mules) · Inventory"). The line is a link. It opens the owner on the item;
    - "In the buffer" / "Dans le tampon" beside the copy that is in the buffer;
    - the buffer button ([EF-DEP-05](#ef-dep-05)). It acts on the first copy;
    - ✕ ("Remove from the list" / "Retirer de la liste", [EF-FAV-07](#ef-fav-07)).
  - **Row of a duplicated identifier** ([RG-FAV-05](#rg-fav-05)): it also has:
    - `×N`;
    - the duplicate mark on its image;
    - "Duplicated identifier: the first copy goes to the buffer" / "Identifiant en double : le premier exemplaire va au tampon". In a narrow window, this sentence is only in the tooltip of the row.
  - **Row of an item not found** ([RG-FAV-03](#rg-fav-03)). Only its image is dimmed. Its texts stay readable. It has no buffer button. It shows:
    - "Not found — last seen: {place}" / "Introuvable — vu en dernier : {place}". `{place}` is the owner and the place where a scan last found it, as in "Bob (Mules) · Equipment — Head". The equipment slot has the same name as on the doll;
    - "Not found" / "Introuvable" alone, when no scan ever found it;
    - "No longer in the saves, or hidden by ⚙ Settings. ⟳ rereads the saves." / "Absent des sauvegardes, ou masqué par ⚙ Réglages. ⟳ relit les sauvegardes.";
    - the button "Remove from the list" / "Retirer de la liste".
  - **Window "Add items"**. Its title names the open list: "Add items · to {list}" / "Ajouter des objets · à {list}". Without an open list, the title is "Add items" / "Ajouter des objets" alone. Its search field uses the engine of the Items tab, with the syntax of [EF-RECH-02](#ef-rech-02).
    - A blank field searches nothing. The window then says "Type a name or a property." / "Saisissez un nom ou une propriété." under the field.
    - A search gives the number of items found: "41 results" / "41 résultats". This number counts every copy.
    - Under it, the window shows the first 20 groups of copies ([EF-RECH-05](#ef-rech-05)). An item without another copy is a group of one. Each copy has its row, so the window can hold more than 20 rows.
    - A row shows the image, the name, the owner and the place of the copy. An archived owner is followed by its archive folder, as in "Bob (Mules) · Inventory".
    - A click on the row adds the item to the open list. Its button "Add" / "Ajouter" does the same. Both work with the keyboard. Their tooltip is "Add to a favourite list" / "Ajouter à une liste de favoris".
    - A result already in the open list has no "Add". Its row ends with "✓ Already in the list" / "✓ Déjà dans la liste". The tooltip of the row says "Already in the list" / "Déjà dans la liste". The row is not greyed, and its click does nothing.
    - An item may be in any number of lists. A result that is only in other lists is an ordinary result.
    - A compact item cannot be added ([RG-FAV-02](#rg-fav-02)). Its row and its button are disabled. Their tooltip is "Cannot be a favourite" / "Ne peut pas être un favori".
  - **Card of an item**: hovering an item found or a result opens its floating card beside its row. The keyboard focus on a result opens its card too. An item with several copies opens the card of the first one.
    - The card has the same content and the same behaviour as the floating cards of Move ([EF-DEP-04](#ef-dep-04)). The user can move it, pin it, fold it and close it.
    - It closes by itself once the mouse has been off the row and off the card for 0.5 second, as in Move. The gold background of the row goes away with the card. A ticked row keeps its gold.
    - It stays while the keyboard focus is on the row or inside the card.
    - The next card replaces it, unless it is pinned.
    - Scrolling one of the windows closes the card that has no pin.
    - Hovering an item not found also closes the card that has no pin.
    - The row of the card in front has the gold background of the item shown. A row of the open list also has a gold border.

- <a id="ef-fav-03"></a>**EF-FAV-03** Favourites on the item rows, marks and card box.
  - **Star**: a button at the end of each item row, after the buffer button. It is on the rows of the character and stash sheets, and on the results of the Items tab. The read-only sheet of a backup has no star. A click on the star opens the menu of the lists under it.

    | Item | Star | Tooltip |
    |---|---|---|
    | in no list | hollow (☆) | "Add to a favourite list" / "Ajouter à une liste de favoris" |
    | in at least one list | full and gold (★) | "In: {lists}" / "Dans : {lists}" |

    An item is in a list when an entry of the list has this item among its copies.
  - **Menu of the lists**:
    - **Title**: "Favourite lists" / "Listes de favoris".
    - **Lists**: one checkbox per list, with the name of the list and its number of items. It is ticked when the item is in the list. Ticking it adds the item. Unticking it removes the entry of the item.
    - **New list**: a field "Name of the new list" / "Nom de la nouvelle liste", always shown, and the button "Create" / "Créer". This button creates the list, then adds the item to it.
    - **"Manage the lists"** / "Gérer les listes", at the bottom: it opens the Favourites sub-tab on the lists of this item ([EF-FAV-08](#ef-fav-08)).
    - **Closing**: the menu closes with Escape, a second click on the star, a click elsewhere, and after each action.
    - **Keys**: the keys typed in the menu do not move the choice in the results behind it.
    - **Refusal**: an error toast shows the message of the server.
  - **Compact item**: its star stays visible but disabled. Its tooltip says "Cannot be a favourite" / "Ne peut pas être un favori" ([RG-FAV-02](#rg-fav-02)).
  - **Picks**: a click on the star or on its menu neither picks nor chooses the row.
  - **Gold ★ mark**: an item in at least one list carries a small gold ★ mark (tooltip and label "In: {lists}" / "Dans : {lists}"), like the buffer mark:
    - on its image in the layouts (inventory, stashes, cube, equipment), in the bottom right corner (the buffer mark is top right, the duplicate mark top left);
    - after its name on the rows of the sheets and of the Items tab, after the buffer mark;
    - on the banner of a group of copies, it counts the copies in a list (`★×N`).

    The read-only sheet of a backup carries neither the buffer mark nor the ★ mark ([EF-RST-02](#ef-rst-02)).
  - **Box under the card** (TASK-26): under the **card** of an item in at least one list, a separate framed box names every list that holds it.
    - Its title is "Favourite lists" / "Listes de favoris". The number of lists stands alone on the right. A screen reader reads "1 list" / "1 liste", "3 lists" / "3 listes".
    - It shows one line per list, in the order of the lists. A line holds a gold ★, the name of the list and its number of items ("12 items" / "12 objets").
    - It shows four lines at most. Beyond four, the lines scroll.
    - It comes right after the description, before the set or the copies.
    - It is shown wherever a card of a read item is shown: Items tab, character and stash sheets, Transfer › Move, Transfer › Favourites and Transfer › Sort out.
    - A click on a name opens the Favourites sub-tab on this list, among the lists of the item ([EF-FAV-08](#ef-fav-08)).
    - It changes no list. It follows the card.
    - No box for an item in no list.

- <a id="ef-fav-04"></a>**EF-FAV-04** The **Favourites panel** ("Favourites" / "Favoris"), at the bottom of Transfer › Move, over the whole width.
  - **Collapsed** by default, opened or collapsed by ▸ / ▾ ("Show the favourite lists" / "Afficher les listes de favoris", "Hide the favourite lists" / "Masquer les listes de favoris"). Its state is remembered.
  - **Open, without any list**: "No favourite list yet.".
  - **Open, otherwise**:
    - a choice of list ("Favourite list" / "Liste de favoris"): the last one chosen is remembered. When it no longer exists, the first list is chosen;
    - its items on one row, which scrolls sideways when the list is long. Each item is a tile like those of the buffer:
      - image, name in the colour of its quality, `×N`;
      - under the name, the owner of its first copy. An archived owner is followed by its folder: "Bob (Mules)";
      - its place on the line below;
    - an item without copy has a greyed tile, with "Not found — last seen: {place}" / "Introuvable — vu en dernier : {place}". This text names the owner where it was last seen, and its place is on the line below. Without a last place, the tile shows "Not found" / "Introuvable" alone;
    - "Select all", "Unselect all" and "Put in the buffer", in the strip of the panel. A click on the tile of an item found ticks it ([EF-FAV-09](#ef-fav-09)).
  - **Hover**: hovering a found item opens the floating card of its first copy ([EF-DEP-04](#ef-dep-04)).
  - **Refusal** of "Put in the buffer": it stays shown in the panel until another list is chosen or the next put.

- <a id="ef-fav-05"></a>**EF-FAV-05** "Put in the buffer" of a list (sub-tab or panel) adds its ticked items to the buffer ([EF-FAV-09](#ef-fav-09), [RG-FAV-06](#rg-fav-06)). The buffer is in the Move sub-tab, above the panel. The Favourites sub-tab does not show it. A message sums up the outcome. It speaks of the ticked items only. Each part shows only when it names items:

  | Part | Message (en / fr) |
  |---|---|
  | added | "Put in the buffer: {names}." / "Mis dans le tampon : {names}." |
  | already there | "Already in the buffer: {names}." / "Déjà dans le tampon : {names}." |
  | not found | "Not found: {names}." / "Introuvables : {names}." |
  | duplicated | "First copy only (duplicated identifier): {names}." / "Premier exemplaire seulement (identifiant en double) : {names}." |

  Where the message shows:

  - **From the Favourites sub-tab**: in a block above the foot of the open list, with one line per part.
    - For one item not found, the French message is "Introuvable : {names}.".
    - The button "Open Move" / "Ouvrir Déplacer" shows the Move sub-tab.
    - The block stays until ✕ or the next "Put in the buffer". It also goes when another list opens, and when the open list is renamed.
  - **From the Favourites panel**: in a toast. Its French message is "Introuvables : {names}." even for one item.

- <a id="ef-fav-06"></a>**EF-FAV-06** "Add to a list…" / "Ajouter à une liste…" in the pick bar ("Add the selected items to a favourite list" / "Ajouter les objets sélectionnés à une liste de favoris").
  - **Menu**, under the button: it is the menu of the star ([EF-FAV-03](#ef-fav-03)). Each list has a button instead of a checkbox. The menu closes with Escape, a second click on the button, a click elsewhere and after each choice. The picks stay.
  - **Adding**: the list chosen, or created, receives the picked items one by one. A compact item ([RG-FAV-02](#rg-fav-02)) and an item already in the list are skipped.
  - **Toast**, each part only when it names items:

    | Part | Message (en / fr) |
    |---|---|
    | added | "Added to {list}: {names}." / "Ajouté à {list} : {names}." |
    | already there | "Already in the list: {names}." / "Déjà dans la liste : {names}." |
    | compact | "Cannot be a favourite: {names}." / "Ne peut pas être un favori : {names}." |
  - **Refusal of the server**: an error toast with its message. It stops the series. The items already added stay in the list.
  - **Under the item card**: the box of the lists that hold the item ([EF-FAV-03](#ef-fav-03)).
  - **Failure to read the lists**: an error toast with the message of the server.

- <a id="ef-fav-07"></a>**EF-FAV-07** Removing an item from a list, in the Favourites sub-tab.
  - **Item found**: the application asks no question. A toast says "{item} removed from {list}" / "{item} retiré de {list}". It has the button "Undo" / "Annuler" for 4.5 seconds.
  - **Item not found**: the application asks for a confirmation first:
    - title: "Remove this item from the list?" / "Retirer cet objet de la liste ?";
    - text: "It is not found in the saves: this cannot be undone." / "Il est introuvable dans les sauvegardes : ce retrait ne peut pas être annulé.".

    This removal has no "Undo".
  - **"Undo"** puts the item back in its list, at the place it had. When another list is open, that list stays open.
  - **Refusal of "Undo"**: the window of the open list shows the message of the server. When the list of the item is not on the screen, an error toast shows it instead.

- <a id="ef-fav-08"></a>**EF-FAV-08** Lists of one item. The menu of the star and the box under the card open the Favourites sub-tab on the lists of an item ([EF-FAV-03](#ef-fav-03)).
  - **Window of the lists**: it shows only the lists that hold the item. Above them, from top to bottom:
    1. the button "Show every list" / "Montrer toutes les listes". It ends the view;
    2. a box: "Lists of {item}" / "Listes de {item}", then "2 of 5 lists hold this item." / "2 listes sur 5 contiennent cet objet.". The picture of the item is on the left of these two lines. The picture stays when the item leaves its last list.

    The button and the box stay in place while the lists scroll. Once the button is pressed, the keyboard goes on from the first list.
  - **Item in no list**: the button and the box stay. The box says "This item is in no list." / "Cet objet n'est dans aucune liste.". No list is open. When no list exists at all, the window says "No favourite list yet." / "Aucune liste de favoris pour le moment." too, under the box.
  - **Open list**: the first of these that applies:
    1. the list clicked in the box under the card;
    2. the list already open, when it holds the item;
    3. the first list shown.
  - **Row of the item**: it has a gold outline in the open list. This outline is thicker than the frame of the other rows.
  - **New list**: a list created in this view does not hold the item. Every list comes back, and the new one opens.

- <a id="ef-fav-09"></a>**EF-FAV-09** Ticking the items to put in the buffer, in the Favourites sub-tab and in the Favourites panel.
  - **Tick**: a click on an item found ticks it. A second click unticks it. With the keyboard, Tab reaches the item, then Enter or Space does the same.
  - **Look**: a ticked item has the look of a picked item of the grids. It has a gold frame, a gold background and a small gold tick. An item without a tick shows no empty box.
  - **An item not found** cannot be ticked.
  - **Buttons**:

    | Button | What it does | Disabled when |
    |---|---|---|
    | "Select all" / "Tout cocher" | ticks every item found of the list | every item found is ticked, or none is found |
    | "Unselect all" / "Tout décocher" | unticks everything | nothing is ticked |
    | "Put in the buffer (2)" / "Mettre dans le tampon (2)" | puts the ticked items in the buffer ([EF-FAV-05](#ef-fav-05)). Its label gives their number. Without a tick, it has no number | nothing is ticked |

  - **Sentence about "Put in the buffer"**: it is beside the button in the Favourites sub-tab. It is the tooltip of the button in the panel.

    | Case | Sentence (en / fr) |
    |---|---|
    | two items are ticked | "Puts the 2 ticked items in the buffer of the Move sub-tab. The list does not change." / "Met les 2 objets cochés dans le tampon du sous-onglet Déplacer. La liste ne change pas." |
    | nothing is ticked | "Click the items to put in the buffer." / "Cliquez sur les objets à mettre dans le tampon." |
    | no item of the list is found | "No item of this list is found in the saves." / "Aucun objet de cette liste n'est trouvé dans les sauvegardes." |

  - **When the ticks go**:

    | Event | Ticks |
    |---|---|
    | the application starts | nothing is ticked |
    | another list opens, or the open list is renamed | all go |
    | an item leaves the list, or is no longer found | its tick goes, and does not come back with the item |
    | "Put in the buffer" succeeds | all go |
    | "Put in the buffer" is refused | all stay |
    | another tab or sub-tab is shown, then this one again | all stay |
    | the panel is collapsed, then opened again | all stay |

  - The sub-tab and the panel each have their own ticks. These ticks are not the picks of an item move ([EF-DEP-02](#ef-dep-02)). So the pick bar does not count them.

- <a id="rg-fav-01"></a>**RG-FAV-01** An entry of a list is a precise item, named by its game identifier (TASK-49): it stays the same entry wherever the item is moved.
  - **Kept with the identifier**: the name, base, quality, image and size of the item, and where it was last seen (owner, archive folder, place).
  - **Refreshed**: each scan of the saves takes them again from the first copy of the item, in the item language of the moment. So the list always knows where the item is.
  - **Only a reference**: the same item may be in any number of lists, found with its copies in each of them. Removing it from one list leaves it in the others (TASK-26).

- <a id="rg-fav-02"></a>**RG-FAV-02** What cannot be a favourite. Adding an item already in the list changes nothing.

  | Item | Message (en / fr) |
  |---|---|
  | compact item (no game identifier: runes, gems, potions…) | "This item cannot be a favourite: it has no identifier of its own in the game (runes, gems and other compact items)." / "Cet objet ne peut pas être un favori : il n'a pas d'identifiant propre dans le jeu (runes, gemmes et autres objets compacts)." |
  | hidden item while the setting hides them ([RG-OBJ-01](#rg-obj-01)) | "This item cannot be a favourite while the miscellaneous items are hidden from the lists (see the settings)." / "Cet objet ne peut pas être un favori tant que les objets divers sont masqués des listes (voir les réglages)." |

- <a id="rg-fav-03"></a>**RG-FAV-03** An item stays in its list when it is no longer in the saves. It also stays when the setting hides it.
  - It is marked "Not found", with its name, its dimmed image and the last place it was seen in. That place is unknown when no scan has found the entry since it was kept.
  - Only the user removes it, after a confirmation ([EF-FAV-07](#ef-fav-07)). It cannot be put back: an addition needs an item of the saves.
  - The copies are those of the last scan: an item moved since is found again at the next scan.

- <a id="rg-fav-04"></a>**RG-FAV-04** List names follow the Windows rules of a file name: each list is kept as a file named after it in the data folder ([storage.md](../technical/storage.md#favourite-lists)).
  - **Rules**:
    - trimmed;
    - 1 to 80 characters;
    - no `<>:"/\|?*`;
    - no leading or trailing dot;
    - not a name reserved by Windows (`CON`, `NUL`, `COM1`…); `backup` is allowed.
  - **Unique** regardless of case: "A list named “{name}” already exists." / "Une liste nommée « {name} » existe déjà.". A rename may change the case only.
  - **Refusals**:
    - "Empty list name" / "Nom de liste vide";
    - "Invalid list name: “{name}”" / "Nom de liste invalide : « {name} »";
    - "Name reserved by Windows: “{name}”" / "Nom réservé par Windows : « {name} »".

- <a id="rg-fav-05"></a>**RG-FAV-05** An identifier held by several items (duplicated item) shows every copy (`×N`). Putting the item in the buffer takes the first copy, in the order of the scan, and says so ([EF-FAV-05](#ef-fav-05)).

- <a id="rg-fav-06"></a>**RG-FAV-06** Putting the ticked items of a list in the buffer:
  - adds them to the current buffer, never replaces it;
  - skips those already in it;
  - reports the others: not found, or refused by the buffer as a source the move does not take ([RG-DEP-03](#rg-dep-03));
  - leaves the list unchanged;
  - writes no save, so it is allowed while D2R runs.

- <a id="rg-fav-07"></a>**RG-FAV-07** A list file that cannot be read is skipped, and the log says so. It is never deleted nor overwritten, and its name stays taken. The other lists are shown. The lists survive a restart of the application.

### 4.17 Logs

The application keeps a log of what it does, to understand a problem afterwards (Backlog task TASK-39). The overlay writes a log of its own, in the same format. The Log tab of the Settings window shows both logs ([EF-JRN-03](#ef-jrn-03)). Format of a line, categories and files: [configuration.md](../technical/configuration.md#logs).

- <a id="ef-jrn-01"></a>**EF-JRN-01** What the log records, in English, each line with its date, its level and its category:

  | Event | Level |
  |---|---|
  | each scan, each backup of the saves that ends without error, each change of settings | information |
  | a backup of the saves that ends with an error. The log gives its first cause and the number of the other ones. Example of a cause: a character save that cannot be read ([EF-COP-01](#ef-cop-01)) | warning |
  | a change of the game mode shown, its lock and its unlock | information |
  | the settings file that cannot be read just before a save. The number of floating cards in memory is kept ([`EF-PERS-12`](#ef-pers-12)) | warning |
  | a change of settings refused because they changed elsewhere since the page read them ([EF-REG-03](#ef-reg-03)) | information |
  | the older copy of a character removed from the backup of the day ([RG-COP-07](#rg-cop-07)) | information |
  | a file of an older copy that cannot be removed | warning |
  | the oldest dated backups removed after a backup, beyond the number of dated backups kept ([RG-COP-08](#rg-cop-08)) | information |
  | an older dated backup that cannot be removed | warning |
  | the backup folder that cannot be listed to remove the older dated backups | warning |
  | a dated backup deleted by the user, sent to the Recycle Bin ([EF-RST-04](#ef-rst-04)) | information |
  | a deletion of a dated backup refused while a backup, another deletion, an import or a restore of the collection runs ([RG-RST-08](#rg-rst-08)) | information |
  | a dated backup that the Recycle Bin refuses | warning |
  | the backup folder or a dated backup opened in the Explorer, and an opening refused with its reason ([EF-RST-03](#ef-rst-03)) | information |
  | the Explorer that cannot be started on a folder | warning |
  | a shared stash file ignored in an archive folder, a Classic character ignored | warning |
  | an item ignored because its base is unknown to the kind of game of its save ([RG-OBJ-07](#rg-obj-07)) | warning |
  | each git command of the backup, with its result | information |
  | a git command that fails, with the error text of git | warning |
  | git that cannot be started | warning |
  | each item moved or put into the move buffer: the item, where it was, where it goes. A hand of a character is named with its weapon set | information |
  | each sending of favourites to the move buffer ([EF-FAV-05](#ef-fav-05)). The log gives the list and four numbers: the items asked, added, already there and not found | information |
  | a move refused by a rule, with its reason | information |
  | a move that fails | warning |
  | the collection of a game mode that cannot be read, its file left untouched | warning |
  | a global collection started by a scan, with what the take-over found | information |
  | a Chronicle that cannot be read when a collection starts | warning |
  | the new finds a scan records in a collection, and those that take the date of the Chronicle ([EF-COL-03](#ef-col-03)) | information |
  | a rune a scan takes as made in the Horadric Cube and does not record ([EF-COL-09](#ef-col-09)) | information |
  | a collection that cannot be written, when its novelties are cleared | error |
  | a collection that a scan cannot write, the first time | error |
  | a collection that the following scans still cannot write, until a write succeeds again | debug |
  | the novelties of a collection cleared once seen ([EF-COL-04](#ef-col-04)) | debug |
  | a dated collection started, with the number of items kept at its start ([EF-COL-12](#ef-col-12)) | information |
  | a start of a dated collection refused ([EF-COL-12](#ef-col-12)) | information |
  | the new finds a scan records in a dated collection, and a rune taken as made in the Horadric Cube ([EF-COL-13](#ef-col-13)) | information |
  | a dated collection that a scan cannot write, the first time; then while it still cannot ([EF-COL-13](#ef-col-13)) | error; debug |
  | a dated collection kept as a trophy ([EF-COL-14](#ef-col-14)) | information |
  | a complete dated collection that cannot be kept as a trophy, the first time; then while it still cannot ([EF-COL-14](#ef-col-14)) | error; debug |
  | a dated collection deleted, with the finds lost and where it was set aside ([EF-COL-15](#ef-col-15)) | information |
  | a deletion of a dated collection refused ([EF-COL-15](#ef-col-15)) | information |
  | a deletion of a dated collection that fails ([EF-COL-15](#ef-col-15)) | error |
  | the dated collections turned off or on ([EF-COL-16](#ef-col-16)) | information |
  | the opacity of the overlay changed | information |
  | the start of the overlay with the game, turned off or on | information |
  | the place or the shortcut of the overlay changed | information |
  | an unknown place or shortcut of the overlay in the settings file | warning |
  | the start and the stop of the overlay, in a file of its own | information |
  | the overlay started or stopped by the application, with the reason: the menu of the icon, the game or Quit ([EF-OVL-05](#ef-ovl-05)) | information |
  | a start of the application without the program of the overlay | information |
  | a start of the overlay asked while one already runs | information |
  | a stop asked a second time, for an overlay started by the application | information |
  | the settings of the overlay opened from the menu of the icon, or not opened because the overlay does not run | information |
  | the overlay that the application cannot start | warning |
  | the start of an overlay that will not end at once if the application is killed ([EF-OVL-05](#ef-ovl-05)) | warning |
  | an order that the overlay does not take, without an end by force | warning |
  | an overlay ended by force, with the reason: it takes no order, or it does not end in time | warning |
  | an overlay started by the application, then stopped by the user from its panel. When another program closes the open panel, the log says the same | information |
  | an overlay started by the application that ends without being asked, with its exit code | warning |
  | a check of the game for the overlay that fails | warning |
  | the overlay that stops because the application no longer answers | information |
  | a second overlay that ends at once, because one already runs on the same data folder | information |
  | an order of the notification-area icon received by the overlay | information |
  | a stop of the overlay asked in its panel | information |
  | the shortcut that the overlay listens to, at its start and after a change | information |
  | the band of the overlay shown for the first time | information |
  | an opening of the overlay asked before its band shows, and ignored | information |
  | the place that the overlay takes on the top edge of the screen, at its start or after a change. Nothing is recorded at the start when this place is the centre | information |
  | an order of the notification-area icon refused by the overlay | warning |
  | the overlay that cannot receive the orders of the notification-area icon | warning |
  | a card of the overlay closed because too many cards are open | information |
  | the shortcut or the keyboard that Windows refuses to the overlay | warning |
  | the keyboard that Windows leaves to a card of the overlay | warning |
  | an address or a message of the page of the overlay, refused | warning |
  | the overlay that cannot start: WebView2 is missing, its data folder cannot be locked or its first window cannot be created | error |
  | the overlay that stops just after its start, because its band cannot be created | error |
  | a dated collection paused, then resumed with the number of items added to its start ([EF-COL-16](#ef-col-16)) | information |
  | a resume of a dated collection that waits for a save that cannot be read, the first time; then while it still waits ([EF-COL-16](#ef-col-16)) | information; debug |
  | an export of the data, with its number of files and its size ([EF-DON-01](#ef-don-01)) | information |
  | a log of the overlay left out of an export of the data, because it cannot be read ([EF-DON-01](#ef-don-01)) | warning |
  | an export of the data that fails, because another file cannot be read | error |
  | an import of the data inspected, with its number of files and the version that exported it ([EF-DON-02](#ef-don-02)) | information |
  | an import of the data done, with the number of files of each kind, and the finds of each collection before and after | information |
  | an import of the data refused: not an export, a file that cannot be read, a backup, a deletion of a backup, another import or a restore of the collection running | information |
  | an import of the data stopped by a file that cannot be written, with the files written before it | error |
  | the collections a backup copied, by game mode ([EF-COL-10](#ef-col-10)) | information |
  | the game modes a backup leaves out because they have no character and their collection is empty, at each backup ([EF-COL-10](#ef-col-10)) | information |
  | a collection a backup cannot read and does not copy ([EF-COL-10](#ef-col-10)) | warning |
  | a backup of a collection that fails ([EF-COL-10](#ef-col-10)) | warning |
  | a collection restored from a backup: the mode, the backup, the finds before and after, where the collection replaced was set aside ([EF-COL-11](#ef-col-11)) | information |
  | a restore of a collection refused ([EF-COL-11](#ef-col-11)): the backup holds no collection, its collection cannot be read, or a backup of the saves, a deletion of a backup, an import or another restore is running | information |
  | a restore of a collection that fails: the current collection cannot be set aside, or the collection cannot be written ([EF-COL-11](#ef-col-11)) | error |
  | the trophies a restore added, and what became of the dated collection of the backup: put back, replaced with where the one in progress was set aside, kept, or already a trophy ([EF-COL-11](#ef-col-11)) | information |
  | a dated collection in progress ended because a trophy brought by a restore or an import has its start date, with where it was set aside ([EF-COL-11](#ef-col-11), [EF-DON-02](#ef-don-02)) | information |
  | a dated collection or trophies of a backup that cannot be read, so not brought back ([EF-COL-11](#ef-col-11)) | warning |
  | a restore of a collection refused: the backup holds another dated collection and no choice was made, or the trophies of the mode cannot be read ([EF-COL-11](#ef-col-11)) | information |
  | a restore of a collection that fails: the dated collection in progress cannot be set aside or deleted, or the trophies or the dated collection cannot be written ([EF-COL-11](#ef-col-11)) | error |
  | what an import did with a dated collection of the zip: put back, replaced, kept, or already a trophy ([EF-DON-02](#ef-don-02)) | information |
  | a start or a deletion of a dated collection refused while a backup, a deletion of a backup, a restore or an import runs ([EF-COL-12](#ef-col-12), [EF-COL-15](#ef-col-15)) | information |
  | each request the interface sends to the application | debug |
  | a failure of the application | error |

- <a id="ef-jrn-02"></a>**EF-JRN-02** Log level. The setting "Log level" / "Niveau des journaux" of the General tab chooses the lowest level written: Error, Warning, Information (default) or Debug. It applies as soon as the settings are saved, without a restart. This setting concerns the log of the application only. The overlay always writes from the level Information.

- <a id="ef-jrn-03"></a>**EF-JRN-03** Log tab of the Settings window. It has two sub-tabs:

  | Sub-tab | Log shown |
  |---|---|
  | "Application" in both languages, open first | the log of the application |
  | "Overlay" in both languages | the log of the overlay |

  Each sub-tab shows the last events of its log in a table, the most recent on top. It keeps its own filters while the Log tab stays open.

  | Column | Content |
  |---|---|
  | Time | the local time of the event. The date is on a row of its own, above the events of the day |
  | Level | Error in red, Warning in yellow, Information and Debug without colour |
  | Category | the part of the application: scan, backup, git, move… |
  | Message | the text of the event. When it has more lines (the error text of git), a "Details (n)" button unfolds them under the event |

  - The row of an error has a red edge. The row of a warning has a yellow edge.
  - The tab says how many events it shows, then how many errors and warnings they hold: "The last 200 events, the most recent on top." / "Les 200 derniers événements, le plus récent en haut.", "1 error" / "1 erreur", "3 warnings" / "3 avertissements".
  - The tab first shows 200 events. The button "Show more events" / "Afficher plus d'événements" is under the oldest one. It adds 200 events. The tab shows 1,000 events at most.
  - A filter "Minimum level" / "Niveau minimal" and a filter "Category" / "Catégorie" apply at once.
  - The filter by level shows the level chosen and the more serious ones, and each of its entries says so: "Debug and more serious" / "Débogage et plus graves" (everything), "Information and more serious", "Warning and more serious", "Error only" / "Erreur seulement".
  - The filter by level opens on the level written at present. While this level is not known yet, it opens on Debug.
  - Under the filters, the tab gives that level: "Level written at present: Information (General tab)" / "Niveau écrit actuellement : Information (onglet Général)". "General" is a link to the setting of the log level.
  - An entry of the filter below the level written is marked "(not written at present)" / "(non écrit actuellement)". It can still be chosen: the log may hold older lines, written when the level was lower.
  - "Refresh" / "Actualiser" reads the log again. The log is also read each time its sub-tab opens.
  - Without any event, the tab says "No lines" / "Aucune ligne".

  The Overlay sub-tab works the same way, except for these points:

  | Point | On the Overlay sub-tab |
  |---|---|
  | filter by category, column of the category | not shown. Every event of the overlay has the same category |
  | level on which the filter by level opens | Information, the lowest level the overlay writes |
  | level written at present, and the mark "(not written at present)" | not shown. The setting of the log level does not concern the overlay |
  | no event, with the filter on Information or Debug | "The overlay has not written any event yet." / "L'overlay n'a encore écrit aucun événement." |

- <a id="ef-jrn-04"></a>**EF-JRN-04** "Open the logs folder" / "Ouvrir le dossier des journaux" opens the folder of the log files in the Explorer of Windows. It is a button of the Log tab, a button of the Data tab and an entry of the menu of the notification-area icon.

- <a id="rg-jrn-01"></a>**RG-JRN-01** Personal data. The application never sends the log anywhere. The zip of an export holds the log of the overlay ([EF-DON-01](#ef-don-01)). That log leaves the machine only with that zip. The folder of the Windows user is never written: it is replaced by `%USERPROFILE%`. A user name, a password or a token of the address of the git repository is never written. The names of the characters are written.

- <a id="rg-jrn-02"></a>**RG-JRN-02** Size. There are two logs: the log of the application and the log of the overlay. Each one is a single file, cut when it reaches its size limit. A limited number of older files is kept, and the oldest is deleted. The limits are the same for both logs. The size and the number are start-up properties ([configuration.md](../technical/configuration.md#rolling)).

### 4.18 Game modes

(Backlog task TASK-76)

- **Rules and their sources**: [business-rules.md](business-rules.md) ("Game modes").

A game mode is a kind of game (Expansion, Reign of the Warlock) and softcore or hardcore: four modes. Classic, the game without its expansions, is not supported ([`RG-MOD-09`](#rg-mod-09)).

- <a id="ef-mod-01"></a>**EF-MOD-01** One mode at a time. The application shows the saves of one game mode. The header holds, visible from every tab:

  | Element | Content |
  |---|---|
  | selector of the kind of game | "Expansion", "Reign of the Warlock" |
  | selector of the difficulty of death | "Softcore", "Hardcore", in both languages |
  | button "Switch" / "Basculer" | shows the saves of the mode chosen in the two selectors |

  - Choosing a value in a selector changes nothing until "Switch" is pressed.
  - "Switch" is disabled while the selectors hold the mode shown, and during a switch.
  - A mode without any save can be chosen: it is shown, its lists empty ([`RG-MOD-03`](#rg-mod-03)).
  - After a switch, every tab shows the new mode: characters, shared stashes, items, search, transfer, move buffer, favourite lists, the open dated backup. An open sheet of a character that does not exist in the new mode is closed.
  - The mode is not a field of the Settings window.

- <a id="ef-mod-02"></a>**EF-MOD-02** Mode shown. The header always writes the mode shown in full, for example "Reign of the Warlock · Softcore", whatever the selectors hold.

- <a id="ef-mod-03"></a>**EF-MOD-03** Lock. The setting "Lock the game mode" / "Verrouiller le mode de jeu" of the Settings window locks the mode shown. While it is locked, the two selectors and "Switch" are not in the header. The mode shown stays written, after a small padlock. Hovering the padlock shows "The game mode is locked. Unlock it in the settings." / "Le mode de jeu est verrouillé. Déverrouillez-le dans les paramètres.". The user unlocks the mode from the Settings window.

- <a id="ef-mod-04"></a>**EF-MOD-04** Hardcore banner. A hardcore character carries a small red banner with a white skull, as in the character list of the game. The banner hangs from the top right corner of its card and of the header of its sheet. The card has no "HC" pill. A row of the narrow list has no banner ([`EF-PERS-07`](#ef-pers-07)). A dead hardcore character keeps its "Dead" indication.

- <a id="rg-mod-01"></a>**RG-MOD-01** Mode of a save. The mode of a character is its kind of game and its hardcore flag, read in its save. The mode of a shared stash comes from its file name. A character whose file cannot be read has no known mode.

- <a id="rg-mod-02"></a>**RG-MOD-02** What follows the mode.
  - **The mode shown**: the characters, the shared stashes, the items, the search and its counts, the count of characters of a folder, the move buffer, the favourite lists, the dated backups offered for a restore and their characters.
  - **Every mode**: the backups, which fill one dated folder per mode ([`RG-MOD-10`](#rg-mod-10)), the moves of characters between folders, and the warning of a character of the same name in another folder.
  - **A character without a known mode** is listed in every mode, with its error.

- <a id="rg-mod-03"></a>**RG-MOD-03** Which mode is shown. Always the mode chosen, even when it has no save: its lists are then empty. Without a mode ever chosen, Reign of the Warlock softcore. The mode chosen is kept from one start to the next.

- <a id="rg-mod-04"></a>**RG-MOD-04** No exchange between modes. A move of an item between two saves of different modes is refused, in both directions: two characters, a character and a shared stash, two shared stashes. The refusal names both modes. It also applies to the preview, to a series and to an item dropped from the buffer. An item of a save of another mode than the one shown cannot be put into the buffer.

- <a id="rg-mod-05"></a>**RG-MOD-05** Dead hardcore character. No item leaves nor enters the save of a dead hardcore character, a move inside its own save included; none of its items can be put into the buffer. A dead softcore character is not concerned: its items move and go into the buffer like those of a living character.

- <a id="rg-mod-06"></a>**RG-MOD-06** Archive folders. The count of characters of a folder counts those listed in the mode shown. A folder that lists none but holds saves of other modes cannot be deleted: its delete button is disabled, and the refusal says that it holds saves of other game modes.

- <a id="rg-mod-07"></a>**RG-MOD-07** Shared stash of an archive folder. A shared stash file lying in an archive folder is ignored: not listed, not searched, never the origin nor the destination of a move. The log says so once ([`EF-JRN-01`](#ef-jrn-01)).

- <a id="rg-mod-08"></a>**RG-MOD-08** Buffer and favourite lists. Each mode has its own move buffer and its own favourite lists. A switch loses nothing. The buffer and the lists that existed before the modes belong to Reign of the Warlock softcore:
  - those lists are moved to the folder of the lists of Reign of the Warlock softcore the first time its lists are shown or changed, with their names and their items in the same order;
  - when a list of that mode already has the same name, regardless of case, the moved list is renamed with the first free number: "Runes (2)", then "Runes (3)". Both lists are then shown;
  - a list that cannot be read or moved stays where it is, out of the lists shown. It is tried again each time the lists are used. The log says so once while the application runs ([`EF-JRN-01`](#ef-jrn-01)).

- <a id="rg-mod-09"></a>**RG-MOD-09** Classic is not supported. The application exists to pass items between characters, and the game gives Classic no way to do it: it has no shared stash. Its other rules differ too: four acts, a smaller personal stash, other statistics. A Classic character save is ignored wherever it lies: not listed, not searched, not counted, never the origin nor the destination of a move. The log says so once per file ([`EF-JRN-01`](#ef-jrn-01)). The moves of files between folders still treat it as a file. The backup does not copy it.

- <a id="rg-mod-10"></a>**RG-MOD-10** Backups per mode. A backup never mixes two modes: each mode has its own dated folder in the backup folder.

  | Mode | Dated folder |
  |---|---|
  | Reign of the Warlock, softcore | `YYYYMMDD-ROTW` |
  | Reign of the Warlock, hardcore | `YYYYMMDD-ROTW-HC` |
  | Expansion, softcore | `YYYYMMDD-EXPANSION` |
  | Expansion, hardcore | `YYYYMMDD-EXPANSION-HC` |

  - Every backup, whatever triggers it, fills the folder of each mode that has something to copy: files, a collection, a dated collection or trophies. [EF-COL-10](#ef-col-10) says when a collection is copied.
  - Where each content goes:

    | Content | Goes to |
    |---|---|
    | the files of a readable character | the folder of its mode, at the same place as in the saves |
    | a shared stash of the saves folder | the folder of its mode |
    | the collection of a mode | the top of the folder of its mode, as `collection.json` ([EF-COL-10](#ef-col-10)) |
    | the dated collection and the trophies of a mode | the top of the folder of its mode, as `collection-dated.json` and `collection-trophies.json` ([EF-COL-10](#ef-col-10)) |

  - A file that belongs to no supported mode is not copied: a Classic character, a save that cannot be read, a shared stash of an archive folder, any other file. Only a save that cannot be read is a failure of the backup ([EF-COP-01](#ef-cop-01)).
  - The Restore window of the Backups tab only lists the dated folders of the mode shown. It only restores a character of that mode.
  - A dated folder without a mode in its name (`YYYYMMDD`) is neither listed, nor completed, nor renamed. Only the removal of the oldest dated backups can delete it ([RG-COP-08](#rg-cop-08)).

### 4.19 Installation and data folder

(Backlog task TASK-81)

The Windows installer installs, updates and uninstalls the application. The installation folder, a version already installed and git are in [`ENF-05`](#enf-05). How the installer does it: [windows-installer.md](../installation/windows-installer.md#data-folder).

The data folder is the folder where the application keeps its settings, its histories, its logs, its favourite lists, its move buffers and the characters set aside by a restore ([`RG-RST-04`](#rg-rst-04)).

- <a id="ef-ins-01"></a>**EF-INS-01** Choice of the data folder. The installer has a page "Data folder" / "Dossier de données", shown on every installation, updates included. The user types or browses to the folder.

  | Case | Folder proposed |
  |---|---|
  | a data folder is already in use | that folder |
  | no data folder in use | the folder `.d2r-save-manager` of the Windows profile of the user |

  - The folder chosen is recorded for the Windows account of the user.
  - The application uses it at each start, whatever starts it: the session logon, the Start menu shortcut, the end of the installation.

- <a id="rg-ins-01"></a>**RG-INS-01** Refused folders. The folder is checked on Next. A refusal shows its message, followed by the folder, and stays on the page.

  | Folder refused | Message, in English / in French |
  |---|---|
  | a path that is not a full path | "The data folder must be a full path, with its drive letter (for example C:\Folder):" / "Le dossier de données doit être un chemin complet, avec sa lettre de lecteur (par exemple C:\Dossier) :" |
  | the root of a drive or of a network share | "The data folder cannot be the root of a drive or of a network share. Choose a sub-folder:" / "Le dossier de données ne peut pas être la racine d'un lecteur ou d'un partage réseau. Choisissez un sous-dossier :" |
  | the saves folder typed in the installer, the saves folder the game uses by default, or a folder inside either | "The data folder cannot be in the game save folder:" / "Le dossier de données ne peut pas être dans le dossier des sauvegardes du jeu :" |
  | the installation folder, or a folder inside it | "The data folder cannot be in the installation folder:" / "Le dossier de données ne peut pas être dans le dossier d'installation :" |
  | a folder that cannot be created or written to | "This folder cannot be written to:" / "Impossible d'écrire dans ce dossier :" |
  | an existing folder that holds files or sub-folders, but no settings of the application | "This folder holds files but no settings.json: it is not a data folder of D2R Save Manager." / "Ce dossier contient des fichiers mais pas de settings.json : ce n'est pas un dossier de données de D2R Save Manager." |

  - Why these folders:
    - the application would read a data folder inside the saves folder as an archive folder;
    - an update or an uninstallation removes the installation folder;
    - the uninstallation may delete the data folder ([`EF-INS-04`](#ef-ins-04)), so it is never the root of a drive nor a folder that holds other files.
  - The folder already in use is never refused for what it holds. It is refused for the other reasons, like any folder.

- <a id="ef-ins-02"></a>**EF-INS-02** Data move. When the folder chosen is not the one in use, and the one in use holds files, the installer asks on Next whether to move the data. The question names both folders.

  | Answer | What happens |
  |---|---|
  | Yes | the data are moved to the new folder and the old folder is deleted ([`RG-INS-02`](#rg-ins-02)) |
  | No | the old folder is left as it is, and the application starts in the new folder |
  | Cancel | back to the page of the data folder |

- <a id="rg-ins-02"></a>**RG-INS-02** What the move does. It takes place once the version already installed is uninstalled and the application stopped.

  | Content of the old folder | What the move does |
  |---|---|
  | the settings, when the new folder has settings too | merged: each setting of the old folder keeps its value, and the settings only the new folder has are kept |
  | the settings, otherwise | copied |
  | the locks of the application and of the overlay | not copied. Each program creates its own again |
  | the files of WebView2 | not copied. The overlay creates them again. Its recent searches are lost |
  | any other file, sub-folders included, that the new folder does not hold | copied |
  | any other file that the new folder already holds | replaced or kept, by the answer to the question below |
  | a sub-folder that is, or holds, the new data folder or the installation folder | left where it is, and the old folder with it |

  - **Files of the same name**: when the new folder already holds files of the same names, the installer asks once for all of them, after the Yes of [`EF-INS-02`](#ef-ins-02). The question lists them: 15 at most, the others counted.

    | Answer | What happens |
    |---|---|
    | Yes | they are replaced with those of the old folder |
    | No | those of the new folder are kept |
    | Cancel | back to the page of the data folder |

  - **Order**:
    1. each file is copied and compared with its original, without replacing anything in the new folder;
    2. once every file is copied, the copies take their place in the new folder;
    3. the old folder is deleted.
  - **Old folder not deleted entirely**: a message says so, and the installation goes on with the new folder.

- <a id="rg-ins-03"></a>**RG-INS-03** Failed move. When a file cannot be copied or put in its place:
  - a message names the new folder, the file involved and the old folder;
  - the old folder is as it was;
  - the installation goes on with the old folder, which the application keeps using;
  - the files of the new folder already replaced stay replaced.

- <a id="ef-ins-03"></a>**EF-INS-03** Silent installation. No page is shown and no question is asked.

  | Case | Data folder |
  |---|---|
  | a data folder is given as a parameter | that folder, after the checks of [`RG-INS-01`](#rg-ins-01). A refused folder stops the installation |
  | no parameter | the folder in use, else the folder `.d2r-save-manager` of the Windows profile of the user |

  - A silent installation never moves the data. When the folder given is not the one in use, the application starts in the folder given and the old one is left as it is.

- <a id="ef-ins-04"></a>**EF-INS-04** Uninstallation and the data. Before it removes the application, the uninstaller asks whether to delete the data too: "Also delete the application data (settings, histories, logs, favourite lists and characters set aside by a restore)?" / "Supprimer aussi les données de l'application (réglages, historiques, journaux, listes de favoris et personnages mis de côté par une restauration) ?", followed by the data folder. The default answer is No.

  | Case | Data folder | Next installation |
  |---|---|---|
  | answer No | kept | proposes that folder ([`EF-INS-01`](#ef-ins-01)) |
  | answer Yes | deleted | proposes the default folder |
  | silent uninstallation, the one an update runs included | kept, no question | proposes that folder |
  | the data folder does not exist | nothing to keep, no question | proposes the default folder |

- <a id="ef-ins-05"></a>**EF-INS-05** Choice of the game mode. The installer has a page "Game mode" / "Mode de jeu", after the page of the languages. It asks which game mode the application shows at its first start ([`EF-MOD-01`](#ef-mod-01)), and says that the mode can be switched at any time in the header of the application.

  | List, in English / in French | Choices, the first being the default |
  |---|---|
  | "Kind of game:" / "Type de partie :" | Reign of the Warlock, Expansion |
  | "Softcore or hardcore:" / "Softcore ou hardcore :" | Softcore, Hardcore |

  | Settings of the data folder chosen | Page | Mode after the installation |
  |---|---|---|
  | none, or settings written before the game modes | shown | the mode chosen on the page |
  | they already hold a game mode | not shown | unchanged: an update never changes the mode chosen in the application |
  | the data are moved from a folder whose settings hold a game mode ([`EF-INS-02`](#ef-ins-02)) | not shown | the mode of the old folder |

  - The lock of the game mode ([`EF-MOD-03`](#ef-mod-03)) is never changed by the installer.
  - A silent installation shows no page ([`EF-INS-03`](#ef-ins-03)). It writes a game mode only when the settings hold none. It writes the mode given as parameters, or Reign of the Warlock softcore without them.

- <a id="ef-ins-06"></a>**EF-INS-06** Overlay and WebView2. The installer installs the overlay above the game with the application. The overlay needs WebView2, a component of Microsoft. Windows 11 already has it. When WebView2 is missing, the installer offers to install it with a box. The box is ticked. Its text is: "Download and install Microsoft Edge WebView2. It is missing from this computer. The overlay needs it. The rest of the application works without it." / "Télécharger et installer Microsoft Edge WebView2. Il manque sur cet ordinateur. L'overlay en a besoin. Le reste de l'application fonctionne sans lui."

  | Case | What happens |
  |---|---|
  | WebView2 is there | no box. The installer downloads nothing |
  | box ticked | the installer downloads WebView2 from Microsoft, then installs it for the user |
  | box unticked, or download stopped by the user | WebView2 is not installed. The installation goes on |
  | the download or the installation of WebView2 fails | a message says so and gives the address of WebView2. A silent installation shows no message. The installation goes on |
  | silent installation | WebView2 is not installed, unless a parameter asks for it |

  - Without WebView2, the application works and the overlay does not start.
  - The box is offered at each installation while WebView2 is missing.
  - An update or an uninstallation stops the overlay of the installation folder before it touches its files. It stops it even when the user started it by hand.
  - An overlay started from another folder goes on.
  - The uninstaller leaves WebView2 on the computer.

### 4.20 Collection

The collection tracks, for each game mode, the uniques, set items, runes and runewords found at least once (Backlog task TASK-25).

- **What it holds**: every unique, set item, rune and runeword the game can drop or make, except the uniques that are quest items (Amulet of the Viper, Staff of Kings, Horadric Staff, Hell Forge Hammer, Khalim's Flail, Khalim's Will).

  | Kind of game | Uniques | Set items | Runes | Runewords |
  |---|---|---|---|---|
  | Reign of the Warlock | 409 | 135 | 33 | 99 |
  | Expansion | 385 | 127 | 33 | 94 |

- **One collection per kind of game**: each kind of game counts only what exists in it.

  | Kind of game | Leaves out |
  |---|---|
  | Expansion | what only exists in Reign of the Warlock: the uniques of the Warlock, the uniques on a Colossal Jewel, the latent and renewed sunder charms, the sets Bane's Garments and Horazon's Splendor, the runewords Authority, Void, Coven, Vigilance and Ritual |
  | Reign of the Warlock | what only exists in the Expansion: the original sunder charms (Cold Rupture, Flame Rift, Crack of the Heavens, Rotting Fissure, Bone Break, Black Cleft) |

- **Rules and their sources**: [business-rules.md](business-rules.md) ("Collection").

- <a id="ef-col-01"></a>**EF-COL-01** Start of the global collection. Each game mode has one global collection. It is permanent. The user never starts it:

  | Case | What happens |
  |---|---|
  | a scan finds saves of a mode without a collection | the collection of the mode starts by the take-over of what exists ([EF-COL-02](#ef-col-02)) |
  | no save of the mode was found yet | the collection stays not started |
  | the collection of the mode is already started | it keeps its finds and their dates |
  | the collection of the mode cannot be read | it is never overwritten |

  - The scan starts the collection of each mode whose saves it finds, shown or not.
  - Starting the collection of a mode never touches the others.
  - When the new collection cannot be written, it is kept and written at the next scan.

- <a id="ef-col-02"></a>**EF-COL-02** Take-over of what exists.
  1. It reads the Chronicle of the shared stash of the mode (Reign of the Warlock only).
  2. It then reads every item of the mode: the active and archived characters, their mercenaries, the shared stash with its materials tab, and the items in sockets.

  - Mules and dead hardcore characters count like the others.
  - A Chronicle that cannot be read is skipped, and the take-over goes on with the saves alone.
  - Nothing it records is shown as new.

- <a id="ef-col-03"></a>**EF-COL-03** Finds after each scan. Once the collection of a game mode is started, each scan records what it sees of that mode for the first time, whether the mode is shown or not:
  1. in Reign of the Warlock, the game's Chronicle first, at every scan: each entry it holds is found at the date it gives, with what dropped it, even when a scan saw the item first;
  2. then every item of the mode, as for the take-over ([EF-COL-02](#ef-col-02)): each entry not found yet is found at the time of the scan, without who carries it. This covers the Expansion, the runes and what the Chronicle leaves out. A rune made in the Horadric Cube is not a find ([EF-COL-09](#ef-col-09)).

  | Case | What happens |
  |---|---|
  | the collection of the mode is not started | the scan starts it when it found saves of the mode ([EF-COL-01](#ef-col-01)) |
  | an item found disappears from the saves | it stays found |
  | the collection cannot be written | its new finds are kept and written at the next scan |
  | the collection cannot be read | nothing is recorded until the application restarts |

  - The collections of every mode are recorded at each scan, not only the one of the mode shown. A find made in another mode is dated by the scan that saw it. It is new for the user when they show that mode.
  - Each new find is new for the user ([EF-COL-04](#ef-col-04)).

- <a id="ef-col-04"></a>**EF-COL-04** Novelties. A find recorded after the start is new until the user consults the collection. The number of new finds is counted for each mode. Consulting the collection clears the novelties, and the finds stay. When the clearing cannot be written, the finds stay new.

- <a id="ef-col-05"></a>**EF-COL-05** Wall of the collection. The Collection tab shows the global collection of the game mode shown, or the collection chosen in its list ([EF-COL-17](#ef-col-17)):

  | The collection of the mode | The tab shows |
  |---|---|
  | not started: no save of the mode found yet ([EF-COL-01](#ef-col-01)) | how many uniques, set items, runes and runewords there are to find |
  | started | the wall of everything there is to find, found or not |
  | cannot be read | that it cannot be read |

  The wall is in the window in the middle of the tab ([EF-COL-18](#ef-col-18)).

  - The wall has four categories, in this order: uniques, set items, runes, runewords.
  - The uniques are split into three families: weapons, armour, and jewellery and charms.
  - Each family is split by type:

    | Family | Types, in this order |
    |---|---|
    | weapons | the kind of weapon the game shows: axes, wands, maces, scepters, swords, daggers, spears, polearms, staves, bows, crossbows, Amazon, Sorceress, Assassin, throwing, javelins |
    | armour | the kind of armour the game shows: helms, body armour, shields, gloves, boots, belts, then the class items apart: Barbarian (primal helms), Necromancer (voodoo heads), Paladin (auric shields), Druid (pelts), circlets, Warlock (grimoires, Reign of the Warlock only) |
    | jewellery and charms | the kind of item: amulets, rings, charms, jewels |

  - Each type of weapon and of armour is split by tier: normal, exceptional, elite, in this order; a tier without entry is not shown. The jewellery and charms have no tier: their entries lie in their type directly.
  - In French, the armour family is labelled "Armure" and its helms "Heaumes", as the game names them. Its body armour type is labelled "Armures de corps", as the body armour category everywhere else in the application.
  - The set items are split by set.
  - A unique, a set item or a rune is shown by its picture; a runeword by the pictures of its runes side by side, in the order they go into the item.
  - Names of items, sets and sources are in the item language; the other labels in the interface language.
  - Each category and each sub-group gives two numbers and a percentage: a number of its entries, its total number of entries, and the first as a percentage of the second. The first number follows the filter:

    | Filter | First number of a group | Example |
    |---|---|---|
    | all | its entries found | Wands: 7 / 10 (70%) |
    | found | its entries found | Wands: 7 / 10 (70%) |
    | missing | its entries missing | Wands: 3 / 10 (30%) |
    | no longer owned | its entries no longer owned, sub-groups included | Wands: 2 / 10 (20%) |

    - Under every filter but "All", the heading says what it counts: "3 / 10 missing (30%)".
    - Under "All", it gives the numbers alone. Hovering the heading names what is counted.
    - When every entry of the group is found, the numbers are green. This holds for the filters "All" and "Found".
    - The summary and the statistics of the tab do not change with the filter.
  - Each category and each sub-group can be folded; the groups folded are remembered on this computer.
  - Two buttons act on every group at once, whatever the filter shows. "Expand all" / "Tout déplier" expands them. "Collapse all" / "Tout replier" collapses them.
    - Collapsing all leaves only the categories, folded. A category unfolded afterwards shows its sub-groups folded.
    - The result is remembered like a fold made by hand.
    - A button that would change nothing is disabled.
  - A filter shows every entry, the missing ones, the found ones (owned or no longer owned), or those no longer owned. A group left without any entry is hidden.
    - The filter is a row of joined buttons under the label "Show" / "Afficher". The button of the filter applied is gold.
    - Each button gives the number of entries its filter shows in the whole collection:

      | Button (en / fr) | Its number |
      |---|---|
      | "All" / "Tout" | every entry of the collection |
      | "Missing" / "Manquants" | the entries not found |
      | "Found" / "Trouvés" | the entries found |
      | "No longer owned" / "Plus possédés" | the entries found but no longer owned |
  - A field finds the entries by their name: "Find by name" / "Chercher par nom".
    - The wall keeps the entries whose name holds the text typed. The text is read as in the filter of the characters ([EF-PERS-02](#ef-pers-02)). So `l'oeil` and `l oeil` both find "L’Œil d’Etlich".
    - The search and the filter apply together. A group left without any entry is hidden.
    - The numbers of the headings and of the filter buttons do not change with the search.
    - Every group is unfolded during the search. "Collapse all" is disabled. The folded groups come back when the field is empty.
  - When no entry is left, the wall says "No entry matches this filter." / "Aucune entrée ne correspond à ce filtre."
  - A legend above the wall explains the looks of a tile: found, no longer owned, missing, new find.
  - The filter, the search and the legend stay in view while the wall scrolls.
  - A new find ([EF-COL-04](#ef-col-04)) is marked on the wall while the tab shows the collection read with it.

- <a id="ef-col-06"></a>**EF-COL-06** State of each entry of the wall:

  | State | When |
  |---|---|
  | missing | never found: shown greyed, with its name. A rune made in the Horadric Cube is missing too, though the saves hold it ([EF-COL-09](#ef-col-09)). A missing unique or set item opens its card ([EF-COL-07](#ef-col-07)) |
  | owned | found, and at least one copy is in the saves of the last scan |
  | no longer owned | found, but no copy is in the saves any more: shown with a discreet mark |

  A found entry gives the date of the find, its origin (the game's Chronicle, a scan, or found before the collection started) and, for a find of the Chronicle, what dropped it.

- <a id="ef-col-07"></a>**EF-COL-07** Where a found item is. For an owned entry, the tab lists each copy of the last scan: its owner (character or shared stash, archived or not) and where it lies, as the Items tab shows it.
  - A copy in a socket is located by the item that holds it, and the name of that item is given.
  - The copies socketed in the same item (a runeword with the same rune twice) share one line, followed by their number ("×2"). The title keeps the number of copies.
  - Each line gives the owner, then the place. A place too long for its line is shortened. The tooltip of the line gives it whole.
  - Each line opens the sheet of its owner on the item.

  A click on a tile opens the card of its entry, when it has one. The card depends on the entry:

  | Entry clicked | What opens |
  |---|---|
  | owned | its card, which ends with its copies |
  | no longer owned | its card, which says that no copy is left in the saves |
  | missing, a unique or a set item | its card, which describes the item |
  | missing, a rune or a runeword | nothing |

  **The card of a found entry** has a top band with the picture of the entry and its name. Under the band comes its find ([EF-COL-06](#ef-col-06)), then its copies.

  **The card of a missing unique or set item** describes the item from the data of the game. The user has no copy of it. The text is in the language of the items. The band of the card says "Missing" / "Manquant". Under the band:

  - the picture, the name, the base, the quality, the type and the tier;
  - the defense, the damage in one hand, in two hands and when thrown, the durability, the requirements, the sockets and the ethereal state. The card leaves out a line that does not concern the item;
  - the properties. The card gives the range of a value that varies: "+(150-180)% Enhanced Defense". Its colour is not the one of the fixed values. A line with two ranges, "Adds (10-12)-(15-25) fire damage", keeps the colour of the fixed values;
  - for a set item, its own bonuses, then the bonuses of its whole set. Each block has its title and its colour. Above its bonuses, a line says what they ask for: a number of pieces, or "Full set" / "Ensemble complet". Bonuses that give neither have no such line;
  - the number of properties and set bonuses that could not be described, when there are some. The card calls them all "properties".

  | Reading of the item | What the card gives under the band |
  |---|---|
  | in progress, no text read yet | the name of the item and "Loading…" / "Chargement…" |
  | in progress again, after a change of the saves or of the settings | the text read before, until the new one |
  | failed | the name of the item and the reason |

  Every card floats over the wall. The wall does not move.

  - **Place**: the card opens on the right of the tile, level with its top. It opens on the left when there is no room on the right. It opens inside the visible part of the wall. A card taller than this part starts at its top. The user scrolls the wall to read the rest.
  - **Scroll**: the card scrolls with its tile. The edge of the wall can then hide it.
  - **Tiles that move**: the tiles move when the window of the wall changes its size, when a group is folded or unfolded, and when the filter or the search changes the rows. The card stays beside its tile. A card moved by the user keeps its place.
  - **Long list**: beyond about ten copies, the list of the copies scrolls inside the card.
  - **Pin, other tile clicked, limit, move by the band**: they work as on the floating cards of the character sheet ([EF-PERS-12](#ef-pers-12)). The limit is the same.
  - **Fold**: the card of an entry cannot be folded.
  - **Highlight**: the wall highlights the tile of the card focused last.
  - **Close**:

    | Action | Cards closed |
    |---|---|
    | ✕ of the band | this card, even pinned |
    | Escape | the card focused last, even pinned |
    | click outside the cards | the cards without a pin |

    When the focus is in a search field that holds a text, Escape empties the field. No card closes.

    The focus after the closing:

    | Case | Focus |
    |---|---|
    | the user clicked another control | it stays on this control |
    | the wall shows the tile | it goes back to the tile |
    | the filter, the search or a fold hides the tile | it goes to no control |

    A click on a tile that opens a card or on a last find does not count as a click outside. It opens a card.
  - **After a scan**: each card shows its entry as it is now. The card of a found entry closes when its entry is no longer found in the collection shown. The card of a missing item closes when the item has been found, or when it is no longer in the collection shown.
  - **Filter, search or fold**: a card stays open when one of them hides its tile.

- <a id="ef-col-08"></a>**EF-COL-08** Statistics of the collection. The tab gives them in the summary, under the list of the collections, and in the window "Statistics" ([EF-COL-18](#ef-col-18)).
  - **Percentage found**: the summary gives it for the whole collection and for each category. The wall gives it for each category and each sub-group. It is rounded down. So 100% always means that everything is found. A group with finds never shows 0%. Below 1%, it shows "< 1%". In French, a space comes before the sign: "< 1 %".
  - **Last finds**: the most recent finds of the Chronicle or of a scan, most recent first. Each one is shown with its date, its origin and its source.
    - The list holds 20 finds at most.
    - It shows as many whole rows as the window holds. It does not scroll, and no row is cut.
    - An item of the saves taken over at the start is not listed there. It counts everywhere else. A find of the Chronicle is listed, even when it is older than the start.
  - **Progress over time**: a chart compares the number of entries found with the number of entries to find. It gives the number found by the end of each day that holds a find, in local time. Without any find, one sentence replaces the chart and the pace.
  - **Pace of the finds**: one sentence under the chart gives the number of finds of a period. For example: "12 finds in the last 30 days" / "12 trouvailles ces 30 derniers jours". When the period has no find, it says "No find in the last 30 days" / "Aucune trouvaille ces 30 derniers jours".
    - The button "Period" / "Période" opens the choice of the period:

      | Choice (en / fr) | Days counted |
      |---|---|
      | "7 days" / "7 jours" | the last 7 days, today included |
      | "30 days" / "30 jours", the default | the last 30 days, today included |
      | "90 days" / "90 jours" | the last 90 days, today included |
      | "1 year" / "1 an" | the last 365 days, today included |
      | "Since the beginning" / "Depuis le début" | every day since the first find |

    - The period chosen is remembered on this computer.
    - What counts depends on the collection shown:

      | Collection | Finds counted |
      |---|---|
      | global | all but those dated the day it started, whatever the period |
      | dated | all |
      | trophy | none: the sentence is not shown |

      The global collection takes over the items already owned on the day it starts ([EF-COL-02](#ef-col-02)). These items are dated that day. So no find dated that day counts, not even a real one. A find read in the Chronicle at the start keeps its own date. It counts when this date is in the period. A dated collection takes nothing over. A trophy is over, so it has no pace.
  - **New finds**: their number is on the Collection tab of the header ([EF-COL-04](#ef-col-04)). Neither the summary nor the window "Statistics" gives it.

  The catalogue of a mode may no longer hold an item already found: a quest item found before it was left out, or an original sunder charm in Reign of the Warlock, for instance. Such a find is not counted, nor new, nor listed. It is never removed from the collection.

- <a id="ef-col-09"></a>**EF-COL-09** A rune made in the Horadric Cube is not a find. A rune counts only when it is picked up. A save does not say where a rune comes from. So the collection keeps how many of each rune the saves of the mode held at the last scan, and compares:

  | Between two scans | What is recorded |
  |---|---|
  | a rune appears, and the runes just below it that are gone are enough for the cube to make it (2 Ist into a Gul, 3 El into an Eld) | nothing: it was made in the cube |
  | more runes appear than the runes gone just below can make (3 Ist gone, 2 Gul appear) | the rune: at least one was picked up |
  | a rune appears and no rune just below is gone | the rune |
  | runes upgraded several times in a row (9 El into 3 Eld into a Tir) | nothing: each step counts |

  - A rune in a socket counts, and so does each rune of a stack of the shared stash.
  - The take-over keeps the number of each rune when it read every save. Otherwise, the first scan after it has nothing to compare with: it records every rune held, as before.
  - When a save cannot be read at a scan (or the saves folder is missing), no rune is recorded at that scan in the collection of its mode. The next scan that reads every save decides, compared with the last scan that read them all. A rune is found late rather than wrongly. A character whose save cannot be read at all has no known mode: it holds back the runes of every mode.
  - The runes present at the take-over are found before ([EF-COL-02](#ef-col-02)), whatever their origin.
  - A rune made in the cube stays missing on the wall even though the saves hold it ([EF-COL-06](#ef-col-06)), until one is picked up. A rune found stays found.

- <a id="ef-col-10"></a>**EF-COL-10** Collection kept in each backup of the saves. Each backup of the saves ([EF-COP-01](#ef-cop-01), whatever triggers it) copies the collection of each game mode whose collection is started into the dated folder of the day of that mode, as `collection.json`:

  | Case | What happens |
  |---|---|
  | the collection is not started | nothing |
  | the collection is started, and it holds at least one find or the mode has a character | it is copied. When the collection changed since, it replaces the backup of the collection of the day |
  | the collection cannot be read | it is not copied, so the good backup of the collection of the day stays. The log says so |
  | the collection is empty and the mode has no character | it is not copied |
  | the mode has no character nor shared stash, but it has trophies or a collection, dated or not, with at least one find | its dated folder is still created. It holds only the collections and the trophies copied |
  | the mode has a dated collection | it is copied too, next to the collection, with the same rules |
  | the mode has at least one trophy | the trophies are copied too, next to the collection, even without a character. When they changed since or cannot be read, the rules of the collection apply |
  | the mode has a shared stash but no character, and its collection is empty | its dated folder is created with the shared stash. The empty collection is not copied |
  | the mode has nothing to copy | it gets no dated folder |

  - A collection is empty when it is started but nothing was found. A find that is no longer in the catalogue still counts.
  - An empty dated collection follows the same rule: it is not copied when the mode has no character.
  - A character counts when the backup can read it. It can be in the saves folder or in an archive folder.
  - A character the backup cannot read, or of no supported game mode, does not count. When a mode has no other character, it is treated as a mode without a character. What the backup says depends on the case:

    | Character | What the backup says |
    |---|---|
    | its save cannot be opened, or the date of its save cannot be read | the backup ends with an error |
    | its save opens, but its content cannot be read | the same |
    | a Classic character, or a character of an unknown game version | nothing: no error, no line in the log |

  - When the dated folder of a mode is not filled because its collection is empty, the log names the mode. It names it again at each backup. It does not name a mode whose dated folder is filled.
  - The rule is the same for every game mode.
  - A dated collection or trophies that cannot be read are written to the log once per backup.
  - Each mode has one backup of the collection per day. It is deleted with its dated folder when the oldest dated backups are removed ([RG-COP-08](#rg-cop-08)).
  - The history of the backups counts it like a file: copied, up to date or failed ([EF-COP-03](#ef-cop-03)). When the backup of the collection fails, the backup of the saves ends with an error.
  - Nothing is written in the saves folder.

  **What is already in the backup folder.** A mode can lose its last character after a backup of the day. Its empty collection is then no longer copied:

  | Already written | What the next backups do |
  |---|---|
  | the backup of the empty collection, made earlier in the day | it stays as it is |
  | the dated folders of a mode that has nothing left to copy | they add nothing to them. They do not delete them for that reason either. The history of these backups does not name the folder of the mode |
  | the dated folder of the day of a mode that still has something to copy | it is completed as usual |

- <a id="ef-col-11"></a>**EF-COL-11** Restore of a backup of the collection. The system lists the backups of the collection of the game mode shown ([EF-COL-10](#ef-col-10)), newest first. Each one shows its day, when the collection was started and the number of entries found. When it cannot be read, it says so. It also shows when its dated collection was started, whether it cannot be read, and the number of its trophies. It says when one of its trophies ends the dated collection in progress. The user can put one of them back as the collection of the mode shown. The interface asks a confirmation first.

  | Case | What happens |
  |---|---|
  | the backup does not hold the collection of the mode shown | refused |
  | the backup of the collection cannot be read | refused: an unreadable backup of the collection is never restored |
  | a backup of the saves is running | refused: the user waits for its end |
  | a dated backup is being deleted ([RG-RST-08](#rg-rst-08)) | refused: the user waits for its end |
  | an import of the data is writing | refused: the user waits for its end |
  | another backup of the collection is being restored | refused |
  | the current collection cannot be set aside | refused, nothing is changed |
  | the backup holds another dated collection than the one in progress, and the user made no choice | refused, nothing is changed: the user chooses which one to keep |
  | the backup brings trophies or a dated collection, and the trophies of the mode cannot be read | refused, nothing is changed |
  | the backup of the collection can be read | the current collection, readable or not, is set aside in the data folder. The backup of the collection then replaces it |

  The restore also brings back the dated collection and the trophies of the backup (rules: [business-rules.md](business-rules.md#dated-collection-and-trophies-of-a-backup)):

  | Case | What happens |
  |---|---|
  | the trophies of the backup | each one is added, unless the mode has a trophy of the same start date |
  | a trophy of the backup has the start date of the dated collection in progress | that one was already won elsewhere. It is set aside, then removed, without a question. A new one can start |
  | the dated collection of the backup cannot be read | it is not put back. The rest is restored, and the answer says so |
  | a trophy has the start date of the dated collection of the backup | it is not put back |
  | no dated collection in progress, or the one in progress was already won | the one of the backup is put back |
  | the dated collection in progress has the same start date | the one of the backup replaces it |
  | another dated collection in progress | the user keeps it, or takes the one of the backup |

  - A dated collection in progress that is replaced or removed is first set aside in the data folder. When that fails, nothing is changed.
  - The dated collection put back can be chosen in the tab at once ([EF-COL-17](#ef-col-17)). A dated collection removed is no longer listed.
  - **The choice.** The backup can hold another dated collection than the one in progress. Then, after the confirmation, the window asks which one to keep. It shows the start date of the one of the backup. The user picks one of two answers:
    - keep the one in progress;
    - take the one of the backup. The one in progress is set aside first.

    "Restore" stays disabled until an answer is picked. "Cancel" sends nothing. When the application still asks for the choice, the same question comes, then the restore is sent again.
  - **The message of the result** gives the day of the backup, the finds restored and where the collection replaced was set aside. It then says what became of the dated collections:

    | Case | The message says |
    |---|---|
    | the dated collection of the backup is put back | it is put back |
    | the user kept the one in progress | the one in progress is kept |
    | the one of the backup replaced the one in progress | the one in progress is replaced, and where it was set aside |
    | a trophy has the start date of the one of the backup | it is not put back, and why |
    | the one of the backup cannot be read | it is not put back, and why |
    | a trophy of the backup ended the one in progress | it was already won and is ended, and where it was set aside |
    | trophies were added | their number |

    The message stays on screen until the user closes it.
  - **The setting "Dated collections" off.** The list and the message say nothing of the dated collections and of the trophies. The restore still writes them. The choice is still asked when the application needs it, so nothing is lost without the user knowing. The message then says what became of the dated collections.
  - The button "Restore a backup…" / "Restaurer un backup…" is always in the tab. When it cannot be used, it is disabled. A line says why, under this button and the button of the deletion ([EF-COL-15](#ef-col-15)):

    | Case | The line says (en / fr) |
    |---|---|
    | the dated collection or a trophy is shown | "A backup is restored from the global collection." / "Un backup se restaure depuis la collection globale." |
    | the collection is not read | "A backup can be restored once the collection is read." / "Un backup peut être restauré une fois la collection lue." |
  - The collection restored is shown at once, with its novelties; the next scans record their finds into it.
  - The collection replaced is kept in the folder of the versions set aside of the data folder, with the date and time of the restore. The application never reads it back.
  - A file set aside is never overwritten. When its name is already taken in the same second, the new file gets a number: `-2`, then `-3`, and so on. The restore goes on. The message gives the name really written.
  - The numbers stop at `-100`. Past it, the restore is refused. Nothing changes.
  - A mode without a collection gets the backup of the collection. Nothing is set aside.
  - No save is written: the restore is allowed while the game runs.
  - Each restore, done or refused, is written to the log ([EF-JRN-01](#ef-jrn-01)).

- <a id="ef-col-12"></a>**EF-COL-12** Start of a dated collection. Besides its global collection, each game mode can have one dated collection in progress. It counts only what is found after its start (rules: [business-rules.md](business-rules.md#dated-collections)). The user starts the dated collection of the mode shown. The application keeps what the saves of the mode hold at that moment: every item and the number of each rune. Nothing of it ever counts.

  | Case | What happens |
  |---|---|
  | the dated collections are turned off ([EF-COL-16](#ef-col-16)) | refused |
  | a backup of the saves, a deletion of a backup, a restore of a backup of the collection or an import of the data runs | refused: the message names what runs |
  | a dated collection of the mode is in progress, readable or not | refused: it must be complete or deleted first |
  | the dated collection of the mode is complete, but not a trophy yet | refused: the next scan makes it a trophy |
  | a save of the mode cannot be read | refused: the refusal names the save |
  | no save of the mode is found | refused |
  | otherwise | started now, with nothing found |

  - The Collection tab offers the start while the mode has no dated collection. It asks a confirmation first. The confirmation says what a dated collection is:
    - it counts only what is found from now on, nothing the saves hold today;
    - it becomes a trophy when complete.
  - Once started, the tab shows the dated collection at once.
  - A refusal is shown in the tab, with its reason.

- <a id="ef-col-13"></a>**EF-COL-13** Finds of a dated collection. After each scan, the dated collection in progress of each game mode, shown or not, records what is new since its start:
  1. the finds of the Chronicle dated from its start, even when the item is no longer in the saves;
  2. the items that the saves did not hold at its start;
  3. the runes picked up since the last scan, as for the global collection ([EF-COL-09](#ef-col-09)).

  | Case | Counts |
  |---|---|
  | an item held at the start, moved to another character | no |
  | an item held at the start that became a runeword | no, unless the Chronicle dates its first find after the start |
  | a new item found after the start | yes |
  | a rune held at the start | no |

  - Each new find is new for the user. While a dated collection is in progress, the number of new finds of the mode is the one of the dated collection. Consulting the collection clears the novelties of both collections, whichever of the two is shown. Showing a trophy clears nothing.
  - A dated collection that cannot be read records nothing. It is never overwritten.
  - When the dated collection cannot be written, the next scan writes it again. Nothing is lost.

- <a id="ef-col-14"></a>**EF-COL-14** Trophies. A dated collection complete at 100 % becomes a trophy. A trophy keeps its start date, its end date and its finds. It is read-only and never deleted. The end date is the date of the scan that finds the last entry. A new dated collection can then start.
  - When the trophies cannot be read, the complete dated collection stays as it is. Nothing is lost. It becomes a trophy at the first scan after the trophies can be read again.
  - The Collection tab lists each trophy with its start date, its end date and its duration in days and hours ([EF-COL-17](#ef-col-17)). A trophy shown offers no action: no deletion, and its novelties are never cleared.
  - While the trophies cannot be read, the tab says so.

- <a id="ef-col-15"></a>**EF-COL-15** Deletion of a dated collection. The user can delete the dated collection of the mode shown, readable or not.

  | Case | What happens |
  |---|---|
  | the dated collections are turned off ([EF-COL-16](#ef-col-16)), and the dated collection can be read or there is none | refused |
  | the dated collections are turned off, and the dated collection cannot be read | deleted as below. The interface does not offer it: only a direct request to the application does |
  | a backup of the saves, a deletion of a backup, a restore of a backup of the collection or an import of the data runs | refused: the message names what runs |
  | the mode has no dated collection | refused |
  | the dated collection cannot be set aside | refused, nothing is changed |
  | otherwise | its file is set aside in the data folder, then deleted. Its finds and their dates are lost |

  - The global collection, the trophies and the collections of the other modes do not change.
  - Each deletion, done, refused or failed, is written to the log ([EF-JRN-01](#ef-jrn-01)).
  - The button "Delete the dated collection" / "Supprimer la collection datée" is always in the tab. When it cannot be used, it is disabled. A line says why, under this button and the button of the restore ([EF-COL-11](#ef-col-11)):

    | Case | The line says (en / fr) |
    |---|---|
    | the dated collection is in progress or paused, and another collection is shown | "To delete the dated collection, show it first." / "Pour supprimer la collection datée, affichez-la d'abord." |
    | the mode has no dated collection | "There is no dated collection to delete." / "Il n'y a pas de collection datée à supprimer." |
    | the dated collection is complete | "A complete dated collection cannot be deleted." / "Une collection datée complète ne peut pas être supprimée." |
    | the dated collections are turned off ([EF-COL-16](#ef-col-16)) | "The dated collections are turned off in the settings." / "Les collections datées sont désactivées dans les réglages." |
    | the dated collection is not read | "The dated collection has not been read." / "La collection datée n'a pas été lue." |

    While the setting is on, a dated collection that cannot be read can be deleted whatever collection is shown.
  - The tab asks a danger confirmation first. The confirmation names the game mode shown. It says that the finds and their dates are lost, and that the global collection and the trophies do not change. For an unreadable dated collection, it also says that it cannot be read and that its file is set aside.
  - After the deletion, the tab says how many finds were lost and where the file was set aside. This message stays until the user closes it. The tab then shows the global collection.
  - The file set aside is named after the date and time of the deletion. When this name is already taken in the same second, the file gets a number, as at a restore ([EF-COL-11](#ef-col-11)). The deletion goes on.

- <a id="ef-col-16"></a>**EF-COL-16** Turning the dated collections off. A setting turns the dated collections off. It is on by default.
  - When the user turns the setting off, the interface warns before saving. The warning says that:
    - the dated collection in progress and the trophies are kept;
    - nothing counts until the setting is on again;
    - what is found meanwhile never counts.

    When the user cancels, nothing is saved.
  - While the setting is off, the Collection tab shows the global collection. Its list holds the global collection alone. The tab does not offer the start of a dated collection. It gives no message about the state of the dated collection. The button of the deletion stays. It is disabled, and a line gives the reason ([EF-COL-15](#ef-col-15)).
  - Turning the setting off scans at once. That scan pauses the dated collection in progress of each mode. The pause survives a restart.
  - While the setting is off, the dated collection in progress and the trophies are kept as they are. The scans record nothing in them, and nothing is deleted. The number of new finds is the one of the global collection.
  - While the setting is off, starting a dated collection is refused. Deleting one is refused too, unless it cannot be read ([EF-COL-15](#ef-col-15)).
  - Turning the setting on again scans at once. The first scan that reads every save of the mode resumes its dated collection:

    | Found during the pause | Counts |
    |---|---|
    | an item still in the saves | never: it joins the items held at the start |
    | an item no longer in the saves at the resume | never |
    | a rune picked up during the pause | never |
    | a find of the Chronicle dated in the pause | never, even later |

  - While a save of the mode cannot be read, the dated collection stays paused. The resume waits for a scan that reads every save.
  - The log records each change of the setting, each pause and each resume ([EF-JRN-01](#ef-jrn-01)).

- <a id="ef-col-17"></a>**EF-COL-17** Choice of the collection shown. The Collection tab shows the global collection by default. A list at the top of the left window switches to the dated collection or to a trophy. Its label is "Collection shown" / "Collection affichée". The title of the window of the wall names the collection shown. The wall, the statistics and the cards are the same for all three.

  | Collection | In the list | The tab shows |
  |---|---|---|
  | global | always, first | its wall; the restore of a backup ([EF-COL-11](#ef-col-11)) |
  | dated, in progress | its start date | its wall; the deletion ([EF-COL-15](#ef-col-15)) |
  | dated, paused | its start date, marked paused | its wall; the deletion; a line saying it resumes at the next scan that reads every save, and that what was found during the pause does not count |
  | dated, complete | its start date, marked complete | its wall; a line saying it becomes a trophy at the next scan |
  | dated, unreadable | not listed: it cannot be shown | a message saying it cannot be read; the deletion |
  | trophy | its start date, end date and duration | its wall, read-only |

  - The list is always shown. It has one line per collection. The line of the collection shown is gold. An icon tells the kind of each collection.
  - Under the list, the tab offers the start of a dated collection when the mode has none ([EF-COL-12](#ef-col-12)).
  - The tab shows the global collection again when:
    - the game mode shown changes;
    - the collection chosen is gone: deleted, made a trophy, or turned off.
  - After each scan, the list and the collection shown are read again.

- <a id="ef-col-18"></a>**EF-COL-18** Windows of the Collection tab. The tab has three windows side by side. They are as high as the tab. The page never scrolls. The content of the left window and the groups of the wall scroll inside their frame. The list of the last finds never scrolls ([EF-COL-08](#ef-col-08)).

  | Window | Title (en / fr) | Content |
  |---|---|---|
  | left | "Collections" | the collections, their buttons and the summary |
  | middle | the name of the collection shown | its wall, or the message that takes its place ([EF-COL-05](#ef-col-05)) |
  | right | "Statistics" / "Statistiques" | the progress and the last finds ([EF-COL-08](#ef-col-08)) |

  The left window holds, from top to bottom:

  1. the list of the collections ([EF-COL-17](#ef-col-17));
  2. the buttons of the start, of the restore and of the deletion;
  3. the summary of the collection shown ([EF-COL-08](#ef-col-08)).

  While there is no started collection to show, the summary is absent and the window "Statistics" is empty.

- <a id="ef-col-19"></a>**EF-COL-19** Ways to the wall. The two side windows lead to the wall:

  | Click on | What happens |
  |---|---|
  | a last find | its groups unfold, the wall scrolls to its tile, and its card opens ([EF-COL-07](#ef-col-07)) |
  | the name of a category, in the summary | the wall scrolls to the heading of the category |

  - A folded category stays folded.
  - The filter or the search can hide the entry or the category. The filter then goes back to "All" and the search is emptied. Otherwise both stay.
  - The groups unfolded by a last find are not remembered on this computer.

### 4.21 Export and import of the data

The data of the application live in its data folder ([storage.md](../technical/storage.md#data-folder)), outside the saves. When the data folder is lost, the collections, the favourite lists, the settings and the histories are lost with it. The user can export them as a zip, keep it anywhere, and import it back (Backlog task TASK-88; rules: [business-rules.md](business-rules.md#export-and-import-of-the-data)).

- <a id="ef-don-01"></a>**EF-DON-01** Export of the data, from the Settings. The application gives a zip to download, named `d2r-save-manager-data-YYYYMMDD-HHMMSS.zip` after the local date and time of the export. It holds:

  | Held | Left out |
  |---|---|
  | the settings | the buffers of the items to move |
  | the collection of each game mode | the versions set aside: characters, collections and dated collections |
  | the dated collection of each game mode | the log of the application |
  | the trophies of each game mode | the technical files of the data folder |
  | the favourite lists of each game mode | the files of the browser engine of the overlay |
  | the history of the scans and the history of the backups | the saves of the game |
  | the log of the overlay, with its older files | |

  - The Data tab lists what the export holds and what it does not hold. The log of the overlay is in the first list. The log of the application and the saves are in the second list. The technical files of the data folder are in neither list.
  - The Data tab also says where the files are. Its button "Open the logs folder" opens the logs folder ([EF-JRN-04](#ef-jrn-04)).
  - Each file is exported as it is, only when it exists. The export changes nothing.
  - The export leaves out a log of the overlay that cannot be read. The rest is exported. The window does not say that a log is left out. The log of the application records it as a warning.
  - When any other file cannot be read, nothing is exported. The error names the file.
  - Each export, done or failed, is written to the log ([EF-JRN-01](#ef-jrn-01)).

- <a id="ef-don-02"></a>**EF-DON-02** Import of the data, from the Settings. The user chooses the zip of an export. The Data tab already says the rule before that choice. The files listed replace those of the application, without a copy. The log of the overlay is the exception. The import never writes it. The window does not list it. What the zip does not hold is kept.
  1. **Inspection**: the application checks the whole zip and shows what it holds, without writing anything:

     | Shown | Detail |
     |---|---|
     | the export | the name of the zip, its date and the version of the application that made it |
     | the settings | whether the zip holds them |
     | each collection | its game mode, its start date and its finds, next to the collection of that mode on this machine (not started, started with its date and finds, or unreadable). It also says whether it replaces the current one (below) |
     | each favourite list | its game mode, its name, and whether a list of that name already exists |
     | each history | the scans or the backups, and whether it already exists |
     | each dated collection | its game mode and its start date, next to the dated collection in progress of that mode (none, started with its date, or unreadable) |
     | the trophies of a mode, without its dated collection | the game mode, when one of these trophies ends the dated collection in progress of that mode |
     | the trophies of each mode | the game mode, the number of trophies of the zip, and how many of them are new for that mode |

     A collection says "replaces the current one" / "remplace l'actuelle" in two cases:
     - the current collection has another start date or another number of finds;
     - the current collection cannot be read.

     It says nothing when the current collection is not started.

     The window first gives the name of the zip, then the date of the export and the version. The rule of the import comes under them, in a red frame. The question on the dated collections comes right under the rule, when there is one.

     A trophy is new when the mode has no trophy of the same start date. When the trophies of the mode cannot be read, every trophy of the zip counts as new. The import is then refused.

     For each dated collection, the inspection also says:
     - whether a trophy has its start date;
     - whether a trophy of the zip ends the one in progress;
     - whether the user must choose which one to keep.

     When the setting "Dated collections" is off, the dated collections and the trophies are not shown.
  2. **Confirmation**: the user confirms the replacement. A dated collection of the zip can be in conflict with the one in progress. Then the user first picks one answer for the whole zip:
     - keep those in progress;
     - take those of the zip. Those in progress are set aside first.

     "Import" stays disabled until an answer is picked. The bottom of the window says why: "Choose which dated collections you keep." / "Choisissez les collections datées à garder.". This choice is asked whatever the setting. When the application still asks for the choice at the import, the same question comes, and "Import" waits for an answer.
  3. **Import**: the files of the zip replace those on this machine, without a copy. The files the zip does not hold are kept.
     - The log of the overlay is not imported. This machine keeps its own.
     - The trophies of the zip are added to those of the mode.
     - Each dated collection of the zip follows the rules of a restore ([EF-COL-11](#ef-col-11)). One choice of the user covers the whole zip.
     - A trophy of the zip can have the start date of the dated collection in progress. It then ends that dated collection, as at a restore, even when the zip holds no dated collection of that mode. That dated collection is the only file an import can delete.
     - When the name of a dated collection set aside is already taken, the file gets a number, as at a restore ([EF-COL-11](#ef-col-11)). The import goes on.

     The settings, the histories and the collections are taken into account at once, without a restart. The folder of the saves configured at the start of the application stays.
  4. **Scan**: the saves are scanned at once, whatever the zip holds, even after a failed write: the collections imported take what the saves hold.
  - **Refused, nothing written**:
    - a file that is not an export of the application;
    - a zip too large once inflated: more than 10,000 files or 256 MiB;
    - a file of the zip that cannot be read: the message names it;
    - a save backup running;
    - a deletion of a dated backup running ([RG-RST-08](#rg-rst-08));
    - another import running;
    - a restore of a backup of the collection running;
    - another dated collection in progress, without a choice of the user;
    - a dated collection in progress that cannot be set aside.

    The message names what runs.
  - **A file that cannot be written** stops the import: the message names it and the files written before it. The application reads its data again from the disk.
  - **The message of the result** gives:
    - what was written;
    - for each game mode, what became of its dated collections, in the words of a restore ([EF-COL-11](#ef-col-11));
    - for each game mode that got at least one trophy, the number of trophies added.

    When the setting "Dated collections" is off, the message gives neither the dated collections nor the number of trophies, unless the user made a choice. The message stays on screen until the user closes it.
  - Each inspection, import and refusal is written to the log ([EF-JRN-01](#ef-jrn-01)).

### 4.22 Overlay above the game

The overlay is a small window above Diablo II: Resurrected. The application starts it with the game, or from the menu of its notification-area icon. The installer installs it with the application ([`EF-INS-06`](#ef-ins-06)). Its page also runs in a browser.

- <a id="ef-ovl-01"></a>**EF-OVL-01** Settings of the overlay. They are in the overlay itself. The ⚙ Settings of the application do not show them.

  | Setting | Field | Default |
  |---|---|---|
  | "Opacity" / "Opacité" | a slider from 10 to 100 %, in steps of 5, with its value | 50 % |
  | "Place on the top edge" / "Place sur le bord haut" | a choice: "Left" / "Gauche", "Centre" / "Centre" or "Right" / "Droite" | centre |
  | "Open and fold" / "Ouvrir et replier" | the keyboard shortcut, captured from the keys pressed | Ctrl + Space |
  | "Start the overlay with the game" / "Lancer l'overlay avec le jeu" | a checkbox | ticked |

  - The opacity applies to the background of every surface of the overlay. It also applies to the gold strip under the band and under the head of the panel.
  - The texts, the images and the outlines stay opaque.
  - Some light gold backgrounds do not follow the opacity:
    - the chosen filter;
    - the chosen part of the tab "Mules", the chosen size and the chosen favourite list;
    - the chosen place;
    - the chosen row;
    - the ticked list of a card;
    - the row under the pointer.
  - Every window of the overlay follows the slider while it moves. These windows are the settings, the band, the open cards and the list of the copies.
  - The opacity is saved when the user releases the slider. If the settings close before that, the windows take the saved opacity again.
  - The place is saved as soon as it is chosen.
  - To change the shortcut, the user activates its field, then presses the keys. The shortcut is saved at once.
    - A shortcut needs Ctrl or Alt. Shift can be added. The last key is a letter, a digit, F1 to F12, Space or Tab.
    - Shift without Ctrl or Alt is refused. Such a shortcut would take the capital letters from every program.
    - Alt + Tab and Alt + F4 are refused, because Windows uses them. They are also refused with Ctrl or Shift added.
    - The settings file follows the same rule. The application ignores a refused shortcut in the file. It then uses the default one.
    - When the keys are refused, a red line under the field says what is expected. Nothing is saved. The field still waits for the keys.
    - Escape stops the capture without any change. This Escape does not fold the overlay.
    - The capture also stops when the field loses the keyboard.
    - A button "Back to Ctrl + Space" / "Revenir à Ctrl + Espace" gives the default shortcut back. It shows only when the saved shortcut is not Ctrl + Space.
    - When the save of the shortcut fails or is refused, the view shows the reason in red under the field.
  - The overlay follows the chosen place and the chosen shortcut as soon as they are saved, without a restart. [EF-OVL-02](#ef-ovl-02) gives their effect.
  - A second line shows under the shortcut when Windows refused the saved shortcut:

    | Shortcut that still opens the overlay | Line |
    |---|---|
    | the former one | "Windows refused Ctrl + Shift + D. Ctrl + Space still opens the overlay." / "Windows a refusé Ctrl + Maj + D. Ctrl + Espace ouvre toujours l'overlay." |
    | none | "Windows refused Ctrl + Shift + D. The overlay has no shortcut: click its band to open it." / "Windows a refusé Ctrl + Maj + D. L'overlay n'a pas de raccourci : cliquez sur son bandeau pour l'ouvrir." |

    - The line is red. It gives no reason.
    - The line goes away by itself when the saved shortcut works.
  - There is no setting for the screen.
  - A click on the checkbox saves it at once.
  - A line under the checkbox says "The overlay stops when the game closes." / "L'overlay s'arrête à la fermeture du jeu.". This stop does not depend on the checkbox. [EF-OVL-05](#ef-ovl-05) gives every stop of the overlay.
  - When a save fails or is refused, the view shows the reason in red. The saved values show again.

- <a id="ef-ovl-02"></a>**EF-OVL-02** Opening of the overlay.

  - A keyboard shortcut opens the overlay above the game. The same shortcut folds it. It is Ctrl + Space by default.
  - The shortcut is a setting of the overlay ([EF-OVL-01](#ef-ovl-01)). The overlay follows a change as soon as it is saved, without a restart.
  - Another program may already use the shortcut:

    | Case | What happens |
    |---|---|
    | the overlay already has a shortcut | the overlay keeps it. It still works |
    | every shortcut was refused since the start of the overlay | the overlay goes on without a shortcut. The user opens it with a click on the band |

    In both cases, the log gives the refusal. The settings of the overlay show it too ([EF-OVL-01](#ef-ovl-01)). The overlay tries again every few seconds. It takes the shortcut once the other program no longer uses it.
  - **Band**: it shows a dot, an arrow and the place of a count. The count is not there yet.
    - The dot is green while the game runs. It is red while the game does not run. It is grey until the overlay knows the state of the game.
    - The dot turns red about 2 s after the end of the game. It turns green about 10 s after the start of the game, often sooner. A scan in progress can delay these changes.
    - The arrow points down while the overlay is folded. A click then opens the overlay.
    - The arrow points up while the overlay is open. A click then folds it.
  - The band comes back above the game each time the overlay opens or folds.
  - The overlay opens on the last view shown. This view is the settings, or one of the [tabs](#ef-ovl-09).
  - The first time, the overlay opens on the search.
  - The overlay shows on the screen of the game. It shows on the main screen when the window of the game is minimised or not found. No setting chooses the screen.
  - When the overlay starts, nothing shows until it knows its place. The band then shows at once at this place. It never jumps from one place to another at the start.
    - This wait is short when the application answers. If the application does not answer, nothing shows. The overlay then stops by itself ([EF-OVL-05](#ef-ovl-05)).
    - During this wait, the overlay has no shortcut yet. The keys go to the game as usual.
    - The user can ask for the settings of the overlay from the menu of the icon during this wait. Nothing opens. The request is lost: the settings do not open later by themselves. The user asks again once the band shows.
  - The overlay looks for the screen of the game when it starts, just before the band shows for the first time and each time it opens. If the game changed screen, the band goes there at the next opening.
  - The open cards go to the new screen with the overlay ([EF-OVL-04](#ef-ovl-04)).
  - **Place on the top edge**: the band stands at the left, at the centre or at the right of the top edge of the screen. The place is a setting ([EF-OVL-01](#ef-ovl-01)).
    - At the left and at the right, the band keeps a small margin from the side of the screen. So do the search and the settings.
    - The overlay follows a change as soon as it is saved, without a restart. The search and the settings move too when they are open.
    - A card that is not pinned follows the search or the settings to the new place. A card that the user has moved stays where it is, pinned or not. Any other pinned card stays too, unless the [open list of the copies](#ef-ovl-04) needs its place.
    - The cards opened afterwards take their places around the search or the settings.
  - The search and the settings open right under the band. The first card opens beside them. These windows do not cover one another when they open. The next cards have [their own places](#ef-ovl-04).
  - On a narrow screen, the search and the settings move to leave room for the card. If the room is still too small, the search, the settings and the card become narrower.
  - On a low screen, the first card opens higher. It never goes higher than the bottom of the band. If the room is still too small, the card becomes shorter. On an even lower screen, the search and the settings become shorter too.
  - Folding the overlay closes the cards that are not pinned. A pinned card stays on the screen.
  - The overlay folds by itself when the user goes back to the game, for example with a click in the game. It stays open when the user goes to another application, such as a browser.
  - The user folds the overlay with the arrow of the band, with Escape, with the shortcut or with the command `/fold` ([EF-OVL-07](#ef-ovl-07)). The search and the settings have no button that folds.
  - **Escape** acts in the search, in the settings, in the list of the copies and in a card. While the [list of the copies](#ef-ovl-04) is open, Escape closes this list only. The next Escape folds the overlay. Held down, the key acts once. Three cases differ:

    | Where Escape is pressed | What happens |
    |---|---|
    | in the settings, while the user types a new shortcut | only the typing of the shortcut stops |
    | in a card, while its favourite lists are open | only these favourite lists close |
    | in the band | nothing |

  - Only two clicks in the overlay fold it: a click on the arrow of the band, and a click on `/fold` in the list of the commands. Any other click in a window of the overlay does not fold it.
  - Windows can leave the keyboard to the game when the overlay opens. The overlay then does not fold by itself. The user folds it. A click in the search or in the settings gives the keyboard to the overlay. From then on, the overlay folds by itself again.
  - Only one overlay runs per data folder. A second one opens no window and ends at once.

- <a id="ef-ovl-03"></a>**EF-OVL-03** Search of an item in the overlay.
  - **Place**: the search is the first [tab](#ef-ovl-09) of the overlay. Its field stays above the tabs, whatever tab is open.
  - **Field**: it searches while the tab "Search" is open. It filters the list shown while another tab is open ([EF-OVL-09](#ef-ovl-09)). It takes the keyboard as soon as the overlay opens. A ✕, "Clear the search" / "Vider la recherche", empties it.
  - **Search**: it is the search of the Items tab. The syntax is the same ([EF-RECH-02](#ef-rech-02)). The hidden items are the same ([RG-OBJ-01](#rg-obj-01)). A blank field searches nothing. A text that starts with "/" is a command, not a search ([EF-OVL-07](#ef-ovl-07)).
  - **Quick filters**, one at a time:

    | Filter | Items shown |
    |---|---|
    | "All" / "Tous" | every item |
    | "Unique" / "Unique" | the uniques |
    | "Set" / "Ensemble" | the set pieces |
    | "Runeword" / "Mot runique" | the runewords |
    | "Magic and rare" / "Magique et rare" | the rare items, then the magic items |
    | "Bases" / "Bases" | the weapons and the pieces of armour of superior quality, then normal, then inferior |

    "All" is in the interface language. The five other filters are in the item language. The quality of each row is in the item language too.
  - **Row**: the image, the name in the colour of its quality, the base and the quality. A runeword is gold, like a unique. A rune is orange.
    - A quantity of two or more follows the name: "Ber Rune ×4".
    - The base is absent when it has the same name as the item. It is also absent when the copies have different bases.
    - One item: its owner, with its archive folder, then its location.
    - Several copies ([EF-RECH-05](#ef-rech-05)): the number of copies, the first three owners, then the number of the other owners. Example: "Eikar, Ilda, Lydia +2".
    - An item that the Collection tracks: when it has a single row, this row also answers "Do I own it?" ([EF-OVL-08](#ef-ovl-08)).
  - **Order of the rows**: by name. "Magic and rare" and "Bases" sort by quality first, in the order of the table above. The lines "Do I own it?" have [their own places](#ef-ovl-08).
  - **Number of rows**: the first 100 rows are shown. When the search finds more, the foot says "100 of 247 rows shown" / "100 lignes affichées sur 247". The number shown can be a little higher than 100. When the text names items whose results are missing, the search adds the results of 5 of these items at most ([EF-OVL-08](#ef-ovl-08)).
  - **Scrolling**: only the list of the rows scrolls. The panel has no scroll bar around it.
  - **Choice**:

    | Action | What happens |
    |---|---|
    | ↑ / ↓ | the choice goes through the rows and the [lines that open a card](#ef-ovl-08), from top to bottom. The first press chooses the first row or line |
    | Enter | the chosen row or line opens. Without a choice, nothing opens |
    | a click on a row, or on its number of copies | the row is chosen and opens |

    Some of the lines that open a card are above the rows.

    The text joins the recent searches after Enter or after a click on a row ([EF-OVL-06](#ef-ovl-06)). After Enter, it joins them even without a choice.

    What a row opens depends on the copies that the search finds:

    | Copies found | What opens |
    |---|---|
    | one | the [card](#ef-ovl-04) of this copy |
    | several | the [list of these copies](#ef-ovl-04), and the card of the first one |

    The user chooses a copy in this list. A click on the row closes its list when it is already open. The cards that are not pinned close too.

    While the list is open, ↑, ↓ and Enter act in the list. These keys do not move the chosen row.

  - **Time of the data**, at the foot: "Saves read at 09:14 PM" / "Sauvegardes lues à 21:14". When it was another day: "Saves read on 12/23/2026, 09:14 PM" / "Sauvegardes lues le 23/12/2026 21:14".
  - **New data**: when the saves change, the results are read again. The text and the filter stay. The chosen row stays chosen when the new results still hold it.
  - **Choice lost**: a row that leaves the results is no longer chosen. When it comes back later, it is not chosen again. An emptied field loses the choice too. A failed search keeps it.
  - **Reopening**: the text, the filter and the open tab are still there.
  - **Messages**:

    | Case | Message |
    |---|---|
    | the field is blank, and there is no recent search | "Type a name or a property." / "Saisissez un nom ou une propriété." |
    | the field is blank | "Type / for the commands." / "Tapez / pour les commandes.", under the recent searches or under the message above |
    | the field holds a text, and neither an item nor an entry of the Collection matches | "No item matches the search." / "Aucun objet ne correspond à la recherche." |
    | the field holds a text, and the game mode has no save | the message of the Items tab, which names the mode |
    | the backend does not answer | "Backend unreachable: is it running?" / "Backend injoignable : est-il démarré ?", in red |
    | the backend refuses the search | its message, in red |

    - A message in red takes the place of the other messages of this table. The search shows only one message in red at a time. The result of a command has its own lines, above this message. A failed command writes its reason in these lines, in red too ([EF-OVL-07](#ef-ovl-07)).
    - The search asks for two things: the items, and the entries of the Collection that the text names ([EF-OVL-08](#ef-ovl-08)). Each one can fail alone:

      | What fails | Message in red | What stays under it |
      |---|---|---|
      | the search of the items | its reason | the entries, on 5 lines at most. The results leave |
      | the reading of the entries | its reason | the results, without any answer "Do I own it?". The lines of the entries leave |
      | both | the reason of the search of the items | nothing |
      | the backend stops answering after a search | "Backend unreachable: is it running?" / "Backend injoignable : est-il démarré ?" | everything, until the next search |

    - When the field becomes blank, the rows and the reason of a failed search leave at once. While the backend does not answer, the message "Backend unreachable: is it running?" / "Backend injoignable : est-il démarré ?" stays.
  - **Failed search**: it starts again by itself.
    - When the backend refuses the search, a new search starts every few seconds.
    - When the backend does not answer, a new search starts once it answers again.

- <a id="ef-ovl-04"></a>**EF-OVL-04** Card of an item in the overlay. The first card opens beside the search or the settings. Several cards can be open at once. A row of the spare copies or of the upgrades opens [two cards](#two-cards-in-the-overlay) in one window. They count as one card.
  - **Choice of a copy**: a row of the search can have several copies. A click on this row, or Enter on it, opens the list of these copies. It also opens the card of the first copy. The list is a small window beside the search. It shows the copies that the search finds. The number counts the same copies. It can also count the copies set in a socket. These copies have no line in the list ([EF-OVL-08](#ef-ovl-08)).

    | Action | What happens |
    |---|---|
    | a click on a row with several copies, without an open list | the list opens, with the card of its first copy |
    | the same click, when the list shows this row | the list closes. The cards that are not pinned close too |
    | the same click, when the list shows another row | the list takes the copies of the clicked row. The card of its first copy opens |
    | a click on a row with a single copy, while the list of another row is open | the list closes and the card opens. ↑ and ↓ go through the rows again |
    | a click on a line that opens a [reference card](#card-of-an-item-without-a-copy), while the list of a row is open | the same |
    | Enter on a row with several copies, without an open list | the list opens, with the card of its first copy |
    | ↑ / ↓ in the search while the list is open | the highlight goes to the previous or to the next copy. It stops at the first one and at the last one |
    | Enter in the search while the list is open | the card of the highlighted copy opens. The list stays open |
    | a click on a copy of the list | the card of this copy opens. The list highlights this copy and stays open |
    | the ✕ of the list | the list closes |
    | Escape | the list closes. The next Escape folds the overlay. [EF-OVL-02](#ef-ovl-02) gives the cases where Escape does something else |
    | the text of the search or the quick filter changes | the list closes. A typed command changes the text too |
    | the settings open | the list closes |
    | another [tab](#ef-ovl-09) opens | the list closes |
    | the overlay folds | the list closes too |

    - **Row chosen just after typing**: the user can choose a row before the new results come.
      - The list already holds the copies of the new text. The card describes the first copy of this list.
      - The new results then come. A copy chosen in the list keeps its card.
      - When the new results no longer hold the row, the list closes. It also closes when the new search fails.
    - **Number of copies**: it is marked while its list is open. A click on this number does the same as a click on its row.
    - **Single copy**: when the search finds a single copy, the row has no list. A click on the row, or Enter, opens the card of this copy at once.
      - A second click on the same row closes this card, unless it is pinned. Enter never closes it.
      - The next click opens the card again.
      - A line that opens a [reference card](#card-of-an-item-without-a-copy) follows the same rule.
    - **Another row**: its card takes the place of the open card that is not pinned ([Another item](#another-item)). The pinned cards stay.
    - **Highlight**: the first copy is highlighted when the list opens. An arrow or a click moves the highlight.
      - When the saves change, the highlight stays on its copy. When this copy is gone, the first one is highlighted again.
      - After an arrow, the list scrolls to the highlighted copy.
      - The pointer does not move the highlight. It only puts a lighter mark on the copy under it.
    - **Keyboard**: it stays in the search when the list opens. The user can type another text at any time.
      - When the user holds Enter down, only the list and the card of its first copy open.
      - Once the list is closed, ↑ and ↓ go through the rows again. They start from the chosen row.
      - A second click on a row closes its card. This row is then no longer chosen. ↓ takes the first row or line that opens something. It can be a line above the rows.
      - A pinned card stays open after this second click. Its row stays chosen.
    - Each line gives the owner and the place of a copy, as in the card. The title gives the name of the item.
    - Example: the text `shako -mule` finds three of the five copies of an item. The number says 3, and the list has three lines.
    - Spaces before or after the text do not change the search. The list stays open.
    - The list follows the saves. A copy that is gone leaves the list. The number of the row changes too.
    - When the search finds no copy any more, the list says "No item matches the search." / "Aucun objet ne correspond à la recherche.".
    - When the reading fails, the list gives the reason in red, like the card.
    - The list does not count in the number of cards.
    - The user cannot move nor pin the list.
    - The card of a copy is a card like the others. The rules below apply to it.
  - **Head**: its title is the name of the item, in the colour of its quality. A runeword is gold, like a unique. A rune is orange. The pin and the ✕ are on the right.
    - The owner of the copy described is under the title. The place of the copy is under its owner. A mule has its badge. An archived character shows the name of its folder.
    - A long name goes on the next line. It is never cut, and never goes under the pin and the ✕.
    - A gold line closes the head. The description is under this line.
    - The card has no item to show during the first reading, after a failed reading, or when the item is gone. The title is then "Item card" / "Carte de l'objet". Nothing is under this title.
  - **Description**: the item as in the game, in the item language ([EF-OBJ-01](#ef-obj-01)). Its name is there too, under its image. When an item has several copies, the card describes the copy that the user has opened.
  - **Buttons**: they are under the description. They act on the copy described.

    | Button | What it does |
    |---|---|
    | "Put in the buffer" / "Mettre dans le tampon" | puts the copy in the move buffer. The button then says "In the buffer" / "Dans le tampon". A new click removes the copy |
    | "☆ Favourite" / "☆ Favori" | opens the favourite lists in the card. The user ticks a list or unticks it ([EF-FAV-03](#ef-fav-03)). The star is filled when the copy is in a list |

    - The overlay never moves an item. The buffer only marks it for a later move, in the application. Both buttons work while the game runs ([RG-DEP-10](#rg-dep-10)).
    - Some items can never go in the buffer ([RG-DEP-15](#rg-dep-15)). They have no buffer button, like in the lists of the application.
    - Some items cannot be favourites ([RG-FAV-02](#rg-fav-02)). The second button is then disabled. Its tooltip says why.
    - The user creates a list in the application, not from the card. The card has no text field, because it never takes the keyboard from the game.
    - Without any list, a click on "☆ Favourite" shows a line under the buttons: "No favourite list yet. Create one in the application." / "Aucune liste de favoris. Créez-en une dans l'application.".
    - The card has no link to manage the lists. The application does it.
    - A refusal shows in red under the buttons. It leaves at the next action, or when the saves change.
    - An item gone from the saves leaves the buffer ([RG-DEP-15](#rg-dep-15)). The card can be the first to learn it. The message then shows under its buttons until the user closes it. The application does not show it again.
  - **Tabs**: they are under the buttons. A tab shows only when it has something to say about the item.

    | Tab | When it shows | Content |
    |---|---|---|
    | "Rolls" / "Tirages" | the item has at least one roll | its number of rolls, then each roll ([EF-OBJ-07](#ef-obj-07)) |
    | "Set" / "Ensemble" | the item belongs to a set | the pieces of the set |

    - A click opens a tab. The card opens on the first one.
    - With a single tab, the card has no tab bar. It shows the content of this tab under the buttons.
    - The card can take another item. The chosen tab stays open when the new item has it too.
  - **Other copies**: the card does not list them. The list beside the search shows the copies that the text finds. The card of the application keeps its tab "Copies" / "Exemplaires" ([EF-OBJ-02](#ef-obj-02)).
  - **Set**: the name of the set and the number of pieces owned, then every piece of the set. The names of the set and of its pieces are in the item language.
    - Each piece shows one line per copy: its owner, then its place. A mule has the badge "Mule" after its name. An owner of two copies has two lines. The active owners come first. The archived ones follow, with the name of their folder.
    - A piece that nobody has shows "Not owned" / "Non possédé".
    - The list marks the piece and the copy described.
    - The user cannot open an owner from the card. A click on a piece or on an owner does nothing.
    - When the pieces cannot be read, the tab gives the reason in red. The pieces already read stay under it. The card tries again every few seconds while the application runs.
  - **Fixed parts**: the head, the two buttons and the tab bar never move.
  - **Height**: the card shows whole, without a scroll bar, as long as the screen has room.
    - When the card would pass the bottom of the screen, it goes up, just enough. It does not go up over the band. A pinned card and a card moved by the user go up too.
    - A card that went up can cover the head of a card behind it, when both share a column.
    - The overlay can place this card again, for another item or beside the list of the copies. The card then comes down as far as its height allows. A card that the user has pinned or moved does not come down.
    - The content can be higher than the screen under the band. Parts of the card then get shorter and scroll. A part does so only when the previous ones are not enough:
      1. the list of the open tab;
      2. the description, in its own area;
      3. an open menu of the favourite lists.
  - **Changes**: the card follows the saves. It keeps the copy that the user has opened, whatever its rank.
  - **Item gone**: the card says "This item is no longer in the saves." / "Cet objet n'est plus dans les sauvegardes." as soon as its copy is gone. It does so even when other copies are left. It never shows another copy in its place.
  - **Item lost by the card**: the card shows the same message when it no longer recognises its item. The item can still be in the saves. A new search then finds it.

    | Item of the card | The card loses it when |
    |---|---|
    | an item without an identifier in the game, like a rune or a gem | its number in its save no longer names it, or its character changes folder |
    | a duplicate, with another one in the same save | the same cases as in the row above, or its content changes |
    | a duplicate, with the other ones in other saves | it changes owner, or its character changes folder |
    | an item that has an identifier in the game | it becomes a duplicate |
    | a duplicate | it is no longer a duplicate |
    | a runeword | the item language changes, and the runeword has another name in the new language |

    The card keeps a stack of runes, of gems or of materials when only its quantity changes.
  - **Failed reading**: the application does not answer, or refuses. The card gives the reason in red. It tries again every few seconds while the application runs.
  - <a id="card-of-an-item-without-a-copy"></a>**Card of an item without a copy to show** (reference card): a [line of the search](#ef-ovl-08) opens it. It exists for a unique and for a set item only. It describes the item, not a copy.

    | Item of the line | Example |
    |---|---|
    | the user has no copy | an item never found |
    | every copy is in a socket | a jewel set in a helm |
    | the text leaves out every copy | `gnasher -mule`, when only mules have this item |

    | Part | Content |
    |---|---|
    | head | the name of the item, in the colour of its quality. A gold line closes the head |
    | description | the same text as on [the card of a missing item](#ef-col-07) of the Collection tab, in the item language |
    | last line | what the saves hold of this item (table below) |

    | Copies in the saves | Last line |
    |---|---|
    | none | "No copy in the saves." / "Aucun exemplaire dans les sauvegardes." |
    | only in a socket of another item | "Only socketed in another item." / "Seulement serti dans un autre objet." |
    | at least one outside a socket | none |

    - In the description, a value that varies shows its minimum and its maximum.
    - This card has no button for a copy and no tab.
    - The last line follows the saves, as in the table above. The card stays open when the player finds the item. When the new copy is outside a socket, the last line disappears. When it is in a socket, the last line says "Only socketed in another item." / "Seulement serti dans un autre objet."
    - The last line waits until the copies have been read, those in a socket included.
    - The head shows the title "Item card" / "Carte de l'objet" until the item has been read. It keeps this title when the first reading of the item fails.
    - The card can fail to read its item again. The name then stays in the head. The reason takes the place of the description and of the last line.
    - It is a card like the others. The rules on failed readings, on the number of cards, on their place, on the pin and on the fold apply to it.
  - <a id="another-item"></a>**Another item**:

    | Case | Result |
    |---|---|
    | its card is already open, pinned or not | this card goes above the others. The other cards that are not pinned close |
    | one or more cards are not pinned | the item takes the place of the card opened last among them. The other cards that are not pinned close |
    | every open card is pinned | a new card opens |

    The pinned cards stay, within the limit below.

  - **Number of cards**: the limit is that of the floating cards of the application ([EF-PERS-12](#ef-pers-12)). It is 10 by default. Beyond it, the oldest card closes, even pinned. The overlay counts its own cards only.
  - **Place of the next cards**: a card takes the first free place, in this order:

    1. at the right of the search or the settings;
    2. at the left of the search or the settings. The first card opens there when the overlay is at the right of the screen;
    3. a little lower than the first card, step by step. The head of the card below stays in view;
    4. the same steps a little further towards the search or the settings, when the bottom of the screen stops the previous ones;
    5. exactly on the place of the first card, when no place is free.

    When the list of the copies is open at the left of the search, the first two lines change places. The card first looks for a place at the left, then at the right.

    A new card does not take the place of the open list of the copies, as long as another place beside the search or the settings is free. Otherwise, it can cover a part of the list.

    A card that is already open can go to a new place by the same rule:

    | Card | When the user chooses an item |
    |---|---|
    | not pinned, and it takes the item | it goes to the first free place |
    | not pinned, and it already shows this item | it goes to the first free place |
    | pinned | it does not move, unless the list of the copies needs its place |
    | moved by the user | it does not move |

  - **Place of the list of the copies**: the list opens against the search, at its right if there is room. The card stands on the other side of the list.

    | Room beside the search | Places, from left to right |
    |---|---|
    | the list and the card both fit at the right | search, list, card |
    | they do not both fit at the right, but both fit at the left | card, list, search |
    | they fit on neither side, and the search goes to the left | search, list, card |
    | they fit on neither side, and the search goes to the right | card, list, search |
    | the screen is too narrow for the three | search, list |
    | the screen is too narrow, and the overlay is at the right | list, search |

    The list and the card can fit on neither side. If the screen is wide enough for the three, the search first makes room for them:

    - The search goes the shorter way. It goes no further than needed.
    - When both ways have the same length, it goes to the left. This is the case with the overlay at the centre.
    - With the overlay at the right, it goes to the right.
    - A card that the user has moved can take the room on one side. The search can then go the other way. With the overlay at the centre, it goes to the right when this card takes the room at the right.
    - The band does not move.
    - The search comes back to its place when the list closes.
    - A card alone never moves the search.

    On a screen too narrow for the three, the search does not move. The card covers a part of the list.

    A pinned card can take the place that another card needs beside the list. The search then goes further away, in the direction opposite to the list. The list and the two cards then fit on the same side. When the screen is too narrow, the card that is not pinned takes another place.

    Cards that the user has moved can take the places of the list and of its card. The list and the card can then stand on both sides of the search.

    An open card can stand where the list opens. The table says what each kind of card does:

    | Card | When the list opens | When only the list closes |
    |---|---|---|
    | not pinned | it goes beside the list | it comes back against the search, if this place is free |
    | pinned, on the place of the list | it goes beside the list | it does not move |
    | pinned, elsewhere | it does not move | it does not move |
    | moved by the user, pinned or not | it does not move. The list takes another place | it does not move |

  - **Pin**: a button of the head. Its tooltip is "Pin this card" / "Épingler cette fiche". On a pinned card, its tooltip is "Unpin this card" / "Détacher cette fiche". A new card is not pinned. A pinned card stays on the screen when the overlay folds. While the overlay is folded:
    - the card keeps its description and the content of its open tab;
    - the card shows no button: no pin, no ✕, no "Put in the buffer", no "☆ Favourite", no tab;
    - the two buttons under the description leave no empty place. The card gets shorter. A message under these buttons stays;
    - the tab bar leaves no empty place either. The tab that was open keeps its content. It is still open when the bar comes back;
    - the places of the pin and of the ✕ stay empty;
    - the head no longer shows the dots of the move;
    - an open menu of the lists closes;
    - the card never takes the keyboard from the game;
    - a click on the card goes through it and reaches the game;
    - the user cannot move, unpin nor close the card. The user opens the overlay first. The card then gets its buttons and its height back. It receives the clicks again.
  - **Change of screen**: the game can go to another screen. The overlay goes there at its next opening ([EF-OVL-02](#ef-ovl-02)).
    - Every open card goes with it. Only pinned cards are still open at that moment.
    - A card keeps the same place on the new screen, even when the user has moved it. If it would leave this screen, it moves just enough to be whole inside.
    - A card takes the width of the cards of the new screen. This width is smaller on a narrow screen.
    - A card that is too high for the new screen becomes shorter. It gets its height back on a higher screen.
  - **Move**: the user drags a card by its head, outside the buttons. The dragged card goes above the others. It stays inside its screen. It can cover the panel, the band and the button of the band. At the next opening or fold, the band goes back above the card. The card keeps its place until it closes, even on another screen. It only goes up when its content no longer fits below (see **Height**). The overlay does not remember this place afterwards.
  - **Closing**: the ✕ closes its card. Escape folds the whole overlay. The cards that are not pinned close with it. While the list of the copies is open, Escape closes this list only, even in a card. The next Escape folds the overlay. When a card closes, its row in the search is no longer chosen. However, the row stays chosen while another card shows a copy of the same item.

- <a id="ef-ovl-05"></a>**EF-OVL-05** Start and stop of the overlay.

  | Event | What happens |
  |---|---|
  | the game starts | the overlay starts, if the setting "Start the overlay with the game" asks for it ([EF-OVL-01](#ef-ovl-01)) |
  | the game closes | the application asks the overlay to stop, whatever the setting and however the overlay was started |
  | the user quits the application from its icon | the application asks the overlay to stop, then stops itself |
  | the user stops the overlay with the command `/quit` ([EF-OVL-07](#ef-ovl-07)), or closes the open panel with Alt + F4 | the overlay stops. It starts again with the next start of the game, if the setting asks for it |
  | another program or Windows closes a window of the overlay | the overlay stops |
  | the installer updates the application, or the uninstaller removes it | the application stops, then the overlay ([`EF-INS-06`](#ef-ins-06)) |
  | the application is killed, for example from the Task Manager, or crashes | the overlay that the application started ends at once |
  | the application stops in another way than from its icon, for example with Ctrl+C | the overlay that the application started ends at once |
  | the application ends, and the overlay was started without it | the overlay stops by itself, about 20 s later |
  | the application is frozen | the overlay stops by itself, about 30 s after the last answer |
  | the application has never answered the overlay | the overlay stops by itself, about 20 s after its start. It has shown nothing ([EF-OVL-02](#ef-ovl-02)) |
  | the band cannot be created | the overlay stops at once. The log gives the reason |

  - If the application is frozen and has never answered, the overlay stops about 35 s after its start.
  - After a stop because of the band, the overlay starts again with the next start of the game, if the setting asks for it. The user can also start it from the menu of the icon.
  - A short silence of the application does not stop the overlay.
  - Another program can close the open panel. The overlay takes this for Alt + F4. The log then says that the user stopped the overlay.
  - **Overlay that does not stop.** What happens depends on how the overlay was started:

    | Case | Started by the application | Started without it |
    |---|---|---|
    | it does not take the order to stop within 2 s | the application ends it by force | it goes on |
    | it still runs 5 s after its stop was asked | the application ends it by force | it goes on |

    An overlay that the application has just started may not be able to take an order yet. The application then ends it by force at once.
  - When the user quits from the icon, the application waits for the overlay before it stops:

    | Overlay | The application waits until | At most |
    |---|---|---|
    | started by the application | the overlay ends | 5 s |
    | started without it | the overlay takes the order | 2 s |

    An overlay started without the application may not take the order in time. The application stops all the same. The overlay then stops by itself, about 20 s later.
  - Two overlays can outlive the application for a moment: an overlay started without the application, and an overlay that Windows does not tie to the application. If the application starts again within about 15 s, the overlay goes on. This does not happen with the installer. The installer stops the overlay itself ([`EF-INS-06`](#ef-ins-06)).
  - **Program of the overlay that is missing.** The application looks for this program at its own start. Without this program, the menu shows nothing about the overlay. The overlay does not start with the game. An overlay started without the application does not stop with the game either.
  - **Program that cannot start.** The application goes on without the overlay. The log gives the reason. The user can try again from the menu.
  - **Overlay that Windows does not tie to the application.** The overlay starts all the same. The log gives a warning. If the application is killed, this overlay stops by itself, about 20 s later.
  - The menu of the notification-area icon has three commands for the overlay:

    | Command | Can be chosen |
    |---|---|
    | "Start the overlay" / "Lancer l'overlay" | while the overlay does not run |
    | "Stop the overlay" / "Arrêter l'overlay" | while the overlay runs |
    | "Overlay settings" / "Réglages de l'overlay" | while the overlay runs |

  - A command that cannot be chosen is greyed.
  - A line of the menu says "Overlay running" / "Overlay lancé" or "Overlay not running" / "Overlay non lancé".
  - A game that already runs when the application starts counts as a start of the game.
  - When the overlay stops during the game, the application does not start it again. The user can start it from the menu.
  - The notification-area icon can be turned off at the start of the application. The application then neither starts nor stops the overlay.
  - These events are written to the log ([EF-JRN-01](#ef-jrn-01)).

- <a id="ef-ovl-08"></a>**EF-OVL-08** "Do I own it?" in the search of the overlay. The typed text also searches the names of everything the Collection tracks: the uniques, the set items, the runes and the runewords. An item that the user does not have gets an answer too.
  - **Place of the answer**: it depends on the number of results that show the entry. Without a result, it also depends on the copies.

    | Results that show the entry | Example | Place of the answer |
    |---|---|---|
    | one | a unique, with all its copies | on this result |
    | several | a runeword made on two kinds of base, or a rune kept in two places | on a line just above these results |
    | none, but the user has a copy | an item that is only in a socket, or an item with every copy left out by the text | on a line above all the results |
    | none, and the user has no copy | an item that the user does not have | on a line below all the results |

    An entry with its answer on a result has no line. When an entry has several results, these results stay as they are.

  - **Order**: what the user owns comes first. The entries without a copy in the saves come last.
  - **Answer on a result**: the result keeps its name, its base, its quality and its owners. The answer is at its end, in place of the number of copies. So this number shows only once. For the same reason, a rune has no quantity after its name.
    - The result names only the owners of the copies that the search finds. An exclusion in the text can leave out some copies.
    - The number of copies depends on what the search finds:

      | What the search finds | Number of copies |
      |---|---|
      | every copy that is not in a socket | every copy in the saves, those in a socket included |
      | at least two copies, but not all | only the copies found, like the [list of the copies](#ef-ovl-04) |
      | one copy, but not all | every copy in the saves, those in a socket included |
  - **Line of an entry**: it shows the picture of the entry, its name, its base, then the answer. A runeword shows its runes.
  - **The answer** gives two facts: the copies in the saves, then the state of the entry in the Collection.

    | Case | Text |
    |---|---|
    | the number of copies in the saves | "3 copies" / "3 exemplaires", "0 copies" / "0 exemplaire" |
    | some of these copies are in a socket | "3 copies, 1 of them socketed" / "3 exemplaires, dont 1 serti" |
    | the Collection found the entry at least once | "Collection: already found" / "Collection : déjà trouvé" |
    | the Collection never found it | "Collection: never found" / "Collection : jamais trouvé" |

    A copy set in a socket counts as a copy. The answer says how many are socketed.

    The state comes from the global Collection of the game mode. The answer gives no state when this Collection is not started or cannot be read.
  - **Number of lines**: 5 at most in the whole list. The entries that the user owns take these lines first. When more entries need a line, the list ends with "and 7 more" / "et 7 autres".
  - **More than 100 results**: the place of the answer depends on the results shown only ([EF-OVL-03](#ef-ovl-03)). An entry can then seem to have fewer results.
    - The text can name an item that the user owns, but the first 100 results do not hold this item. This happens with a text of one letter. The search then adds the result of this item above the others. It is a result like the others.
    - The search does this for 5 entries at most. The other entries are not shown. The text can also leave out every copy of an item outside a socket. With 100 results or fewer, this item has its line above the results. Beyond 100 results, it is not shown. The number of rows at the foot says that more results exist.
  - **Entry without any result**: its line is its only answer. The results hold the items of the saves only.
  - **Click on a result with the answer**: this click does the same as a click on any other result. When the search finds at least two copies of the item, the [list of the copies](#ef-ovl-04) opens, with the card of the first one. This list has no line for a copy set in a socket.
  - **One copy found**: the answer still counts every copy in the saves. Its number can be higher than one, such as "2 copies, 1 of them socketed" / "2 exemplaires, dont 1 serti". The number is plain text. A click on the result opens the card of the copy found. It never opens the card of another copy.
  - **Number of copies of a line**: it is plain text. A click on it does the same as a click on the rest of the line.
  - **Click on a line**: it depends on the entry.

    | Line | What a click opens |
    |---|---|
    | an entry with several results | what a click on the first result opens: the card of its copy, or the [list of its copies](#ef-ovl-04) with the card of the first one |
    | a unique or a set item without any result | its [reference card](#card-of-an-item-without-a-copy) |
    | a rune or a runeword without any result | nothing |

    A second click on a line that opened a card closes this card, unless it is pinned ([Single copy](#ef-ovl-04)).

    A click that opens a card or a list also chooses a result or a line. The text joins the recent searches ([EF-OVL-06](#ef-ovl-06)).

    | What opens | What the click chooses |
    |---|---|
    | the card or the list of the first result | this result, not the line of the entry |
    | a reference card | the line of the entry |

  - **Keyboard**: the arrows go through the results and the lines that open a reference card, from top to bottom. They skip the other lines. Enter opens the card of the chosen line. When the chosen result has several copies, Enter opens their list too.
  - **Quick filter**: "Unique", "Set" and "Runeword" keep the entries of their kind. "Magic and rare" and "Bases" show no line.
  - **Exclusion**: a text that only excludes words shows no line. Such a text would match nearly every entry.

    | Text | What it holds | Lines |
    |---|---|---|
    | `-magic` | an exclusion alone | none |
    | `jah\|-zod` | alternatives, one of them an exclusion | none |
    | `ring -magic` | a word beside the exclusion | the entries that match |

  - **Failure**: when these entries cannot be read, the reason shows in red. The results stay. When the search of the items fails too, only the reason of the search of the items shows. The search starts again by itself, like a failed search ([EF-OVL-03](#ef-ovl-03)).

- <a id="ef-ovl-06"></a>**EF-OVL-06** Recent searches of the overlay. While the field is blank, the search shows the last searches under the title "Recent searches" / "Recherches récentes".
  - **What enters the list**: a search joins the list when the user opens a card, opens the [list of the copies](#ef-ovl-04) or presses Enter in the field. Typing alone keeps nothing.
  - **Order**: the newest search is the first one. A search made again goes back to the top. Upper and lower case count as the same search.
  - **Number**: 8 at most. Beyond that, the oldest one leaves.
  - **What is kept**: the text only, without the quick filter.
  - **Choice**: a click, or ↑ / ↓ then Enter. The text goes into the field and the search starts, with the filter "All" / "Tous".
  - The list is still there when the overlay starts again. It is not part of the export of the data ([EF-DON-01](#ef-don-01)).
  - The list is lost when the setup moves the data to another folder ([RG-INS-02](#rg-ins-02)).
  - A list that cannot be read is empty. The overlay shows no error.

- <a id="ef-ovl-07"></a>**EF-OVL-07** Commands of the overlay. A text that starts with "/" is a command. It opens the tab "Search", whatever tab is open. The panel then lists the commands under the title "Commands" / "Commandes". The quick filters are hidden.

  | Command | Text | Available |
  |---|---|---|
  | `/fold` | "Fold the overlay" / "Replier l'overlay" | yes |
  | `/backup` | "Back up the saves now" / "Faire un backup maintenant" | yes |
  | `/room` | "Find a mule with room for an item: /room 2x3" / "Trouver une mule qui a de la place pour un objet : /room 2x3" | yes |
  | `/spare` | "List the copies that are not as good or the same" / "Lister les exemplaires moins bons ou pareils" | yes |
  | `/scan` | "Read the saves again now" / "Relire les sauvegardes maintenant" | yes |
  | `/settings` | "Open the settings of the overlay" / "Ouvrir les réglages de l'overlay" | yes |
  | `/close` | "Close the cards that are not pinned" / "Fermer les cartes qui ne sont pas épinglées" | yes |
  | `/quit` | "Stop the overlay" / "Arrêter l'overlay" | yes |
  | `/buffer` | "List the items put in the buffer" / "Lister les objets mis dans le tampon" | yes |
  | `/fav` | "Open your favourite lists" / "Ouvrir vos listes de favoris" | yes |
  | `/run` | "Count one more run" / "Compter une partie de plus" | no |
  | `/cube` | "List the runes you can upgrade" / "Lister les runes à améliorer" | no |
  | `/goals` | "Open your goals" / "Ouvrir vos objectifs" | no |
  | `/char` | "Show the resistances, speeds and quests of a character" / "Voir les résistances, les vitesses et les quêtes d'un personnage" | no |
  | `/rw` | "List the runewords you can make with your runes" / "Lister les mots runiques faisables avec vos runes" | no |
  | `/grail` | "Show what the Collection still misses" / "Voir ce qui manque encore à la Collection" | no |
  | `/sets` | "Show the owned and missing pieces of a set" / "Voir les pièces possédées et manquantes d'un ensemble" | no |
  | `/last` | "Show the last finds seen by the scans" / "Voir les dernières trouvailles vues par les scans" | no |

  - **Order**: the available commands come first, and `/fold` is the first of them. So "/" then Enter only folds the overlay. A backup never starts by accident.
  - **`/close`**: the panel stays open. The pinned cards stay too. When a card closes, its row in the search is no longer chosen.
  - **`/quit`**: the overlay stops at once. The pinned cards close too. [EF-OVL-05](#ef-ovl-05) says when it starts again.
    - The user types it in full, then presses Enter.
    - The user can also choose its row with ↑ / ↓ then Enter, or click it.
    - The start of its name, such as `/q`, is not enough. Enter then does nothing.
  - **Names listed**: the ones that start with the first word typed. Upper and lower case count as the same.
  - **Long list**: the list scrolls inside the panel. It always starts from its top.
  - **Choice**: the panel chooses the command typed in full at once. Otherwise, it chooses the first available one. It never chooses `/quit` by itself before the user types it in full. ↑ / ↓ move the choice. Enter or a click runs a command. The field then becomes empty. No row stays chosen, neither a command nor a result of the last search.
  - **Command not available**: it is greyed, with the mention "soon" / "bientôt". The arrows skip it. A click does nothing. When such a command is typed in full, Enter runs nothing. Enter also runs nothing when no command of the list is available. In both cases, the panel says "This command is not available yet." / "Cette commande n'est pas encore disponible.".
  - **Unknown command**: the panel says "No command with this name. Type / alone to see them all." / "Aucune commande de ce nom. Tapez / seul pour les voir toutes.".
  - A command never joins the recent searches ([EF-OVL-06](#ef-ovl-06)).
  - **`/settings`** opens the settings of the overlay ([EF-OVL-01](#ef-ovl-01)), like the button of the search. `/set` then Enter opens them too.
  - **`/buffer`** opens the tab "Lists" on the move buffer ([EF-OVL-09](#ef-ovl-09)).
  - **`/fav`** opens the tab "Lists" on the favourite lists ([EF-OVL-09](#ef-ovl-09)).
  - **`/room`** opens the tab "Mules" on the free room ([EF-OVL-10](#ef-ovl-10)):

    | Text | What happens |
    |---|---|
    | `/room 2x3` | the tab opens with this size |
    | `/room` | the tab opens with the last size used. It is 2×3 the first time |
    | `/room 5x5`, or any other text that is not one of the seven sizes | nothing opens. The text stays in the field. The panel says "Unknown size: 5x5. Choose among 1×1, 1×2, 1×3, 2×1, 2×2, 2×3, 2×4." / "Taille inconnue : 5x5. Choisissez parmi 1×1, 1×2, 1×3, 2×1, 2×2, 2×3, 2×4." |

    The size can hold an upper-case X, the sign × or spaces. The message leaves when the text changes.
  - **`/spare`** opens the tab "Mules" on the spare copies ([EF-OVL-11](#ef-ovl-11)).
  - **`/scan`** makes the same scan as "Scan now" ([EF-SCAN-04](#ef-scan-04)). The panel tells what happens, above the list:

    | Case | What the panel says |
    |---|---|
    | the scan runs | "Scan in progress…" / "Scan en cours…". The command does not start a second one |
    | it is done | "Scan done at 09:14 PM." / "Scan terminé à 21:14.". If the user has typed a search during the scan, this search starts again |
    | it is refused, it fails, or the backend does not answer | the reason, in red |

  - **`/backup`** makes the same backup as "Back up now" ([EF-COP-03](#ef-cop-03)). The panel tells what happens, above the list:

    | Case | What the panel says |
    |---|---|
    | the backup runs | "Backup in progress…" / "Backup en cours…". The command does not start a second one |
    | it copied files | "Backed up at 09:14 PM: 3 files copied." / "Backup fait à 21:14 : 3 fichiers copiés." |
    | no file had changed | "Backed up at 09:14 PM: no change." / "Backup fait à 21:14 : aucun changement." |
    | it is refused, it fails, or the backend does not answer | the reason, in red |
    | the files are copied, but git fails ([RG-GIT-01](#rg-git-01)) | the result of the copy, then the reason of git, in red |

  - The result of `/scan` or of `/backup` leaves when the user types a text or runs one of the two again. Until then, it stays, even when the overlay closes and opens again.

- <a id="ef-ovl-09"></a>**EF-OVL-09** Tabs of the overlay, and view Lists.
  - **Tabs**: they are under the field of the search.

    | Tab | View |
    |---|---|
    | "Search" / "Recherche" | the search ([EF-OVL-03](#ef-ovl-03)). It is open first |
    | "Mules" / "Mules" | the free room of the mules ([EF-OVL-10](#ef-ovl-10)), the spare copies or the copies better than a worn one ([EF-OVL-11](#ef-ovl-11)) |
    | "Lists" / "Listes" | the favourite lists or the move buffer |

    - A click opens a tab. The field keeps the keyboard and its text.
    - The Tab key also reaches the open tab. ← / →, Home and End then open another tab.
    - ↑, ↓ and Enter in the field act in the search only. They do nothing while another tab is open.
    - A change of the text stays on the open tab. So does the ✕ of the field, which empties it.
    - A text that starts with "/" opens the tab "Search", which lists the commands ([EF-OVL-07](#ef-ovl-07)).
    - When the user leaves the tab "Search", the [list of the copies](#ef-ovl-04) closes. The cards stay.
    - The open tab is still there when the overlay opens again.
    - The search button of the settings always opens the tab "Search".
  - <a id="filter-of-the-list-shown"></a>**Filter of the list shown**: in the tabs "Mules" and "Lists", the text of the field filters the part shown.

    | Part | What the text searches | Text of the empty field |
    |---|---|---|
    | "Free room" | the name of the mule | "Filter the mules by name…" / "Filtrer les mules par nom…" |
    | "Not as good or the same" | the spare copy, as in the Items tab | "Filter these copies…" / "Filtrer les moins bons ou pareils…" |
    | "Upgrades" | the stored copy, as in the Items tab | "Filter the upgrades…" / "Filtrer les améliorations…" |
    | "Favourites" | every copy of the item, as in the Items tab. For an item that is no longer in the saves, its name and its base | "Filter the favourites…" / "Filtrer les favoris…" |
    | "Move buffer" | the item, as in the Items tab | "Filter the move buffer…" / "Filtrer le tampon…" |

    - The text stays when the tab or the part changes. It then filters the new list.
    - The mules are filtered at each key. The other lists wait for a short pause in the typing. The rows already shown stay until the answer.
    - The rows of a new text start from the top.
    - A command filters nothing.
    - The messages about the items of the buffer always stay.
  - **Two parts of the view Lists**: "Favourites" / "Favoris" and "Move buffer" / "Tampon de déplacement". One part shows at a time. The commands `/fav` and `/buffer` open them too ([EF-OVL-07](#ef-ovl-07)).
  - **Items**: a row shows the image of the item, its name, its base, its owner and its place. A mule has its badge. An archived character shows the name of its folder.

    | Action | What happens |
    |---|---|
    | a click on a row | the [card](#ef-ovl-04) of the item opens |
    | a second click on this row | the card closes, unless it is pinned |
    | a click on the ✕ | the item leaves the list or the buffer. It stays in its save |

    The row is marked while its card is open. The text of the field does not join the recent searches.
  - **Favourites**: one button per list, then the items of the open list ([EF-FAV-02](#ef-fav-02)). The first list is open at the start. The chosen list stays open when the overlay opens again.
    - A duplicated item has one line per copy. A click on a line opens the card of this copy.
    - An item that is no longer in the saves has a dimmed image. It opens no card. Its row says "Not found — last seen: …" / "Introuvable — vu en dernier : …", with its last place.
    - The ✕ of such an item asks first, because the item could not be put back: "It is not found in the saves: this cannot be undone." / "Il est introuvable dans les sauvegardes : ce retrait ne peut pas être annulé.". The ✕ of any other item asks nothing. The user can put this item back from its card.
  - **Move buffer**: a sentence comes first: "Nothing moves while the game runs. Quit the game, then drop these items from the Transfer tab of the application." / "Rien ne bouge pendant que le jeu tourne. Quittez le jeu, puis déposez ces objets depuis l'onglet Transfert de l'application.".
    - An item gone from the saves leaves the buffer ([RG-DEP-15](#rg-dep-15)). A message names it until the user closes it. The application does not show this message again.
    - An item whose save cannot be read stays in the buffer. A message names it and its file. The ✕ of this message removes the item.
  - **What stays in the application**:
    - create, rename or delete a list;
    - put the ticked items of a list in the buffer;
    - empty the buffer;
    - move an item.

    The spare copies can be put in the buffer from the overlay ([EF-OVL-11](#ef-ovl-11)).
  - **Changes made elsewhere**: a card or the application can change the lists and the buffer. The view follows within a few seconds, and as soon as the overlay opens again.
  - **Messages**:

    | Case | Message |
    |---|---|
    | there is no list | "No favourite list yet. Create one in the application." / "Aucune liste de favoris. Créez-en une dans l'application." |
    | the open list has no item | "This list is empty." / "Cette liste est vide." |
    | the text finds no item of the list or of the buffer | "No item matches the search." / "Aucun objet ne correspond à la recherche." |
    | the buffer has no item | "The buffer is empty. Open the card of an item to put it here." / "Le tampon est vide. Ouvrez la carte d'un objet pour l'y mettre." |
    | the reading or the filter fails, or the backend does not answer | the reason, in red. The items already read stay |
    | an item cannot be removed | the reason, in red. It leaves at the next action, or when the saves change |

- <a id="ef-ovl-10"></a>**EF-OVL-10** Free room of the mules in the overlay. It answers "Which mule can take an item of this size?" / "Quelle mule peut prendre un objet de cette taille ?".
  - **Three parts of the tab "Mules"**: "Free room" / "Place libre", "Not as good or the same" / "Moins bons ou pareils" and "Upgrades" / "Améliorations" ([EF-OVL-11](#ef-ovl-11)). One part shows at a time. "Free room" is open first. The chosen part is still there when the overlay opens again.
  - **Size**: seven buttons give the sizes 1×1, 1×2, 1×3, 2×1, 2×2, 2×3 and 2×4, each with its shape. The size is 2×3 at first. The chosen size stays when the overlay closes and opens again. The command `/room` chooses it too ([EF-OVL-07](#ef-ovl-07)).
  - **Mules shown**: the mules ([EF-MULE-01](#ef-mule-01)) of every folder of the game mode shown, archives included. The text of the field keeps those whose name holds it ([filter](#filter-of-the-list-shown)).
  - **Computation**: it is the one of [RG-MULE-01](#rg-mule-01).
  - **Content of a row**:

    | Part | Content |
    |---|---|
    | name | the name of the mule. An archived mule also shows the name of its folder |
    | room for the size | "Takes 4 more of 2×3" / "Peut prendre encore 4 objets 2×3", or "No room for this size" / "Pas de place pour cette taille" |
    | free cells | "42 free cells out of 140" / "42 cases libres sur 140" |
    | two small grids | the inventory and the personal stash, with their taken cells. The spots of the size are in green |

  - **Order**:
    1. the mules with room for the size, the most room first;
    2. the mules without room;
    3. the mules that cannot be read.

    Mules with the same room are sorted by name, then by folder.
  - A click on a mule does nothing.
  - **Changes of the saves**: the rows follow each scan. The former rows stay until the new ones are read.
  - **Messages**:

    | Case | Message |
    |---|---|
    | the mules are being read for the first time | "Loading…" / "Chargement…". Each mule shows as soon as it is read |
    | at least one mule has room, or a mule cannot be read | "Most room first. Green: where it fits" / "Le plus de place d'abord. En vert : où il tient", above the rows |
    | no mule has room for the size, and all of them are read | "No mule has room for a 2×3 item." / "Aucune mule n’a de place pour un objet 2×3.", above the rows |
    | the text is in the name of no mule | "No character matches." / "Aucun personnage ne correspond." |
    | no character is a mule | "No character is a mule. The setting “Mule pattern” of the application chooses them by their name." / "Aucun personnage n'est une mule. Le réglage « Motif des mules » de l'application les choisit par leur nom." |
    | the game mode has no save | "No save in {mode}." / "Aucune sauvegarde en {mode}." ([RG-MOD-03](#rg-mod-03)) |
    | a mule cannot be read | the reason, in red, in its row. The other mules stay |
    | the characters cannot be read, or the backend does not answer | the reason, in red. The rows already read stay |

    The overlay reads again by itself what has failed.

- <a id="ef-ovl-11"></a>**EF-OVL-11** Spare copies in the overlay, and copies better than a worn one. Each of the two lists is a part of the tab "Mules". The command `/spare` opens the spare copies too ([EF-OVL-07](#ef-ovl-07)).
  - **Rule**: [RG-OBJ-08](#rg-obj-08) says which copies are listed, and in which order.
  - **Two parts**:

    | Part | Rows |
    |---|---|
    | "Not as good or the same" / "Moins bons ou pareils" | the spare copies. Their title gives the room to gain: "Not as good or the same: 102 cells to free" / "Moins bons ou pareils : 102 cases à libérer". When there is no cell to free, the title is only "Not as good or the same" / "Moins bons ou pareils" |
    | "Upgrades" / "Améliorations" | the stored copies better than a worn one |

  - **Filter**: the text of the field filters the rows of both parts ([filter](#filter-of-the-list-shown)). The title counts the cells of the rows shown.
  - **Sentence**: each part has its own. It always shows, above the rows.

    | Part | Sentence |
    |---|---|
    | "Not as good or the same" | "These copies take up room: you keep one that is as good or better. The application moves and deletes nothing by itself." / "Ces exemplaires prennent de la place : vous en gardez un aussi bon ou meilleur. L'application ne déplace et ne supprime rien d'elle-même." |
    | "Upgrades" | "Stored copies that are better than the one worn by a character or a mercenary." / "Des exemplaires rangés qui sont meilleurs que celui porté par un personnage ou un mercenaire." |

  - **Content of a row**: the image, the name and the base of the copy, its owner and its place. A mule has its badge. An archived character shows the name of its folder.
  - <a id="comparison-of-two-copies"></a>**Comparison**: under the name, one line per copy gives the values that differ. The label and the values of the worse copy are amber. Those of the better copy are green. The better copy comes last. The cards have the same colours. The line "Kept" or "Worn" also gives the owner and the place of its copy.

    | Copy | First line | Second line |
    |---|---|---|
    | a spare copy | "This one" / "Celui-ci" | "Kept" / "Gardé" |
    | a copy better than a worn one | "Worn" / "Porté" | "This one" / "Celui-ci" |

    - Two copies with the same values have one line: "Kept: same values" / "Gardé : mêmes valeurs".
    - A line of the item can also count what its socketed items add. The comparison leaves this addition out. The value alone then follows: "(141 without its socketed items)" / "(141 sans ses objets sertis)".
  - **Cells**: a spare copy also gives the cells it takes in a grid, such as "4 cells" / "4 cases". A copy worn by a mule or by its mercenary takes none, so its row gives no number.
  - **Buffer button**: a spare copy has the [buffer button](#ef-dep-05). A copy better than a worn one has none: its card has one.
  - **"Put all in the buffer"** / "Tout mettre dans le tampon": it is beside the title of the spare copies. Both stay in view while the rows scroll. It acts as in the application ([EF-DEP-08](#ef-dep-08)). With a filter, it takes the rows shown only, and its text gives their number. Its result shows above the rows until its ✕ or the next use of the button.
  - **Click on a row**: it opens the cards of its two copies, side by side. A second click closes them, unless they are pinned.
  - <a id="two-cards-in-the-overlay"></a>**Two cards**: they have the bands, the highlighted lines and the alignment of the [Sort out sub-tab](#ef-dep-08). Each card gives the owner and the place of its copy, then its rolls.
    - Both cards are one [card of the overlay](#ef-ovl-04) for the user. The user moves, pins and closes them together. They have one pin and one ✕. Either band moves them.
    - "Put in the buffer" and "☆ Favourite" are on the card of the copy of the row only.
    - The two cards do not show the pieces of a set. The card opened from the search shows them.
    - Two cards higher than the screen under the band scroll together. Their bands stay in view.
    - On a narrow screen, the second card is under the first one. Its band stays at the bottom of the window until the user reaches it.
    - The cards follow the saves. The values, the highlighted lines and the bands change with them.
    - Only the card of the copy of the row stays in these cases:
      - the other copy is gone from the saves;
      - in "Not as good or the same", the other copy is no longer as good as this one;
      - in "Upgrades", the other copy is no longer worn;
      - in "Upgrades", this copy is no longer better;
      - a value of one of the two copies is unknown, or outside its range.

      The two cards come back when the comparison is true again.
    - When the copy of the row is gone, the card says it, like any card.
  - **Changes of the saves**: the rows follow each scan. The former rows stay until the new ones are read.
  - **Messages**:

    | Case | Message |
    |---|---|
    | the lists are being read for the first time | "Loading…" / "Chargement…" |
    | no stored copy is better than a worn one | "No upgrade: no stored copy is better than the one worn." / "Aucune amélioration : aucun exemplaire rangé n'est meilleur que celui qui est porté." |
    | there is no spare copy | "Nothing to sort out: every copy is worth keeping." / "Rien à trier : tous vos exemplaires sont à garder.". The button "Put all in the buffer" does not show |
    | the text finds no row | "No item matches the search." / "Aucun objet ne correspond à la recherche." The button does not show |
    | the game mode has no save | "No save in {mode}." / "Aucune sauvegarde en {mode}." ([RG-MOD-03](#rg-mod-03)) |
    | the reading or the filter fails, or the backend does not answer | the reason, in red. The rows already read stay. The overlay reads again by itself |

## 5. Interface: screens

| Tab / screen | Main content | Requirements |
|---|---|---|
| Characters | folder menu, cards or rows of the characters, character sheet or stash sheet, floating item cards | 4.2, 4.3, 4.4, 4.8 |
| Items | two windows. The first holds the search, its filters and the full export. The second holds the active filters, the grouped results and the card of the chosen item | 4.5, 4.6, 4.13 |
| Collection | three windows. The first holds the list of the collections, their actions and the summary. The second holds the wall, its filter, its search and its legend. The third holds the statistics. The cards of the entries float over the wall | 4.20 |
| Transfer *(item move)* | three sub-tabs. Move holds two owners with their free room and their grids, the move buffer between them, the Favourites panel under them, drag and drop, the pick bar and "Move to…", and the floating item cards. Favourites holds the favourite lists, the items of the open list, the search to add items, and the floating item cards. Sort out holds the copies better than what is worn, the spare copies, and the floating item cards | 4.5, 4.14, 4.16 |
| Backups | four windows on one screen: the state of the backups with "Back up now", the dated backups to restore (their characters, read-only sheet, restore), the backup history, the backup and git settings | 4.9, 4.15 |
| Scans | two windows on one screen. The first holds the state of the scans, "Scan now" and the scan history. The second holds the scan settings | 4.1 |
| ⚙ Settings (dialogue) | General tab: the settings in titled groups. Log tab: the last events of the log of the application or of the overlay. Data tab: export, import, place of the files | 4.10, 4.11, 4.17, 4.21 |
| ⓘ About (dialogue) | name, version, state of the version, links to the user guide, the issues, the licences, the repository and its releases | 4.10 |

The histories of the Backups and Scans tabs:

- are paginated: 20, 50 or 100 per page, size remembered;
- refresh every 5 s as long as the tab is displayed.

The history of the Scans tab can also hide the unchanged scans ([EF-SCAN-09](#ef-scan-09)).

API errors are rendered in the interface language.

## 6. Non-functional requirements

- <a id="enf-01"></a>**ENF-01 Integrity of the saves**: the application never modifies the content of a save. It reads, moves (archiving) and backs up.
  - **Only exception**: the item move (section 4.14). It rewrites only the item lists of the saves concerned:
    - the bytes of the moved item are moved unchanged, only its position changes ([RG-DEP-14](#rg-dep-14));
    - the counts, the size and the integrity check of the save that depend on them are corrected ([Graft of bytes](business-rules.md#graft-of-bytes));
    - all or nothing, after a safety copy and a read-back check of the result ([RG-DEP-13](#rg-dep-13)).

- <a id="enf-02"></a>**ENF-02 Security**: the server only listens on `127.0.0.1`. The application has no authentication and no remote access.

- <a id="enf-03"></a>**ENF-03 Responsiveness**: the interface reflects a save written by the game within 2 to 4 seconds during a game. A scan without changes rereads no save.

- <a id="enf-04"></a>**ENF-04 Robustness**: an unreadable save, or a failing backup or git, stops neither the application nor the processing of the other files. The error is recorded in the history.

- <a id="enf-05"></a>**ENF-05 Operation**:
  - **Backend**: it starts with the user's session and runs as a single instance per data folder. It stops cleanly on Quit, Ctrl+C or the console closing.
  - **Reinstallation**: it keeps the settings made in the interface.
  - **Data folder**: the installer lets the user choose it, updates included, and offers to move the data when it changes ([`EF-INS-01`](#ef-ins-01), [`EF-INS-02`](#ef-ins-02)).
  - **Game mode**: the installer asks the mode shown at the first start, and never changes a mode the settings already hold ([`EF-INS-05`](#ef-ins-05)).
  - **Overlay**: the installer installs it, and offers to install WebView2 when it is missing ([`EF-INS-06`](#ef-ins-06)).
  - **Uninstaller**: it asks whether to delete the data, and keeps them by default ([`EF-INS-04`](#ef-ins-04)).
  - **Installation folder**: the installer lets the user choose it, updates included.
  - **A version already installed**, in that folder or another one:
    1. the installer names it, its folder and the new version, and says that the data and preferences are kept;
    2. it asks for a confirmation before any action: OK goes on, Cancel cancels the installation;
    3. then that version is uninstalled first, its data kept;
    4. in another folder, its old folder is deleted.
  - **Git**: the installer does not include git. An information page says that the commit / push of the saves needs Git for Windows installed.

- <a id="enf-06"></a>**ENF-06 Accessibility**:
  - keyboard navigation in the lists;
  - dropdown lists operable with the keyboard;
  - error text contrast of at least 5.6:1;
  - the windows that open over the page work with the keyboard and with a screen reader.

  These windows open over the page:

  - Settings;
  - About;
  - "Move to…";
  - the import of the data;
  - the restore of the collection;
  - the questions of the application: a confirmation, a message or a text to type.

  They all behave the same way:

  | Moment | What the window does |
  |---|---|
  | it opens | it is announced as a window, with its name. It takes the keyboard focus |
  | Tab or Shift+Tab is pressed | the focus stays inside the window. It goes from the last control to the first one, and from the first to the last with Shift+Tab |
  | a window opens over another | the focus stays in the window on top |
  | Escape is pressed | only the window on top closes. The sheet of a backup first closes what is open in it ([EF-RST-02](#ef-rst-02)) |
  | the page is pressed outside the window | the window closes |
  | it closes | the focus returns to the control that opened it. Without that control, it goes to the window underneath |

- <a id="enf-07"></a>**ENF-07 Quality** (see [testing.md](../development/testing.md)):
  - 100% line and branch coverage. The only exception is the code of the overlay that acts on the desktop of the user.
  - Mutation tests on every crate of the backend. They leave out three things:
    - that same code of the overlay;
    - the fakes that replace the outside world in the tests;
    - the entry point of the development tool.

- <a id="enf-08"></a>**ENF-08 Reference volume**: validated on 89 characters and 3,412 items, with no read error.

- <a id="enf-09"></a>**ENF-09 Loading of the screens**: each tab and the character sheet are loaded the first time they are shown.
  - **Long load**: "Loading…" / « Chargement… » shows in their place. A short load shows nothing.
  - **Failure**: "This view could not be loaded." / « Cette vue n'a pas pu être chargée. » shows in their place. The button "Reload the page" / « Recharger la page » starts the page again on the same tab. This failure mostly happens when the application was updated while the page was open. It also happens when the application is stopped.
  - **Link to a sheet or to the favourites**: it opens its target, even when the tab is not loaded yet.

## 7. Known limitations

- The statistics of a character leave out some skills and some effects of the auras. The list is in [`RG-PERS-03`](#rg-pers-03).
- The statistics of a mercenary leave out the skills that it casts. They also leave out the effects of the auras that the statistics of a character leave out. The sheet of a mercenary has neither stamina nor mana. So the stamina of Vigor and the mana regeneration of Meditation do not count for it ([`RG-PERS-03`](#rg-pers-03)).
- The game may let a Warlock use a weapon that the application shows as unusable. Levitation Mastery lowers the requirements of his items. The application does not count this ([`RG-PERS-03`](#rg-pers-03)).
- The monster names of properties ("Reanimate as: …") are only known for the monsters carried by game items. Another one would display as `#<index>`.
- The backend runs while the user's session is open. When the session closes, Windows stops it without notice: a backup in progress may stay partial (each file stays whole).

## 8. API mapping

Each function of the interface goes through REST routes: [Routes by function of the interface](../technical/api.md#routes-by-function-of-the-interface) in api.md.
