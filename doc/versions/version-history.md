# Version history

[← Index](../../llm.md)

All versions of D2R Save Manager, from the most recent to the oldest. Each entry summarises the commits since the previous tag. Versions are tagged `0.1`, `0.2`… then `1.0`, and pushing a tag publishes the GitHub release (see [development.md](../development/development.md#ci-and-release-github-actions)). The [README](../../README.md) keeps only the last three.

## 1.10

- **Skills of the two buttons** (EF-PERS-08, RG-PERS-08): the Character tab has a block "Skills". It shows the skill of each mouse button, for each weapon set, with its attack rating and its damage. The skills come from the save. The user can choose others among the skills that the button accepts. The browser keeps the choice. "Back to the skills of the game" forgets it. The aura of the right button is the active aura of the character. An item can give an aura that hurts around the character. This aura has a card with its damage. The values come from the tables of the game. About forty captures of the game were compared with them. The rules not compared yet keep the mark "to check".
- **Skills of the mercenary** (EF-PERS-09, RG-PERS-09): the Mercenary tab has the same block, with the attack skill and the aura of the mercenary.
- **Active skills** (EF-PERS-08, EF-PERS-09, RG-PERS-10): the user ticks the skills with a duration that are active, such as Battle Orders, Shout, Fade or Holy Shield. The values "With skills" and the values of the block "Skills" count them. Shout, Battle Orders and Battle Command also act on the mercenary. The list holds the skills that the items cast or hold in charges. Each one gives its item, its trigger and its chance. The skills that the items of the mercenary cast have a list of their own. The skills that exclude each other are in a named frame, with radio buttons and the choice "None". Feral Rage and Maul are under their shape.
- **Choice of the auras** (RG-PERS-03): each tab lists only the auras that have an effect there. A line gives the level and the items of the weapon set shown. A percent of an element now counts twice for Holy Shock, Holy Fire and Holy Freeze. A capture of the game shows it for Holy Shock.
- **Advanced statistics** (RG-PERS-06): a group "Passive skills" lists what the passive skills give and no other value shows. Its first lines give the critical strike, the critical strike of the thrown weapons and the pierce. They count the skills and the items by successive rolls.
- **Two weapons in hand** (RG-PERS-06, RG-PERS-07, EF-PERS-15): the statistics that act on the hits and the attack speed count for the right hand only. Each weapon counts its own Deadly Strike and its own pierce. The button ⇄ of the Character tab simulates the exchange of the two weapons. No save is written.
- **Weapon sets** (EF-PERS-05, EF-DEP-04): sets I and II are the two weapon tabs of the game, whichever set was in hand at the last save. The sheet and the Transfer tab open on the set in hand. An item moved to a weapon slot lands on the tab chosen.
- **Detail of a value** (RG-PERS-05): the lines add up exactly to the total, without a rounding line. The missing points go to the lines with the largest decimals. No total changed.
- **Warmth** (RG-PERS-03): only the invested points raise the mana regeneration.
- **Overview tab** (EF-PERS-14): a summary of the key values stands under the grids.
- **Look of the sheet** (EF-PERS-05, EF-PERS-08, EF-PERS-09): the blocks of the Character, Mercenary, Skills and Quests tabs have a gold strip and a fading background. The three skill trees are told apart by a gold line and a band behind each title. The resistances and the advanced statistics of the mercenary stand at the right of its statistics in a wide window. The sheet closes in one step.
- **Cards of the characters** (EF-PERS-01, EF-PERS-07): the portrait takes the whole height, with the level on it. A bar has the colour of the class. The badge of Reign of the Warlock is gone. A window of 1440 x 900 shows 13 cards instead of 9.
- **Item card**: every header is a plate of worn metal closed by a gold strip. The first one shows the portrait of the owner, or a chest for a shared stash, then the item, the owner, the location and the size. A long name of archive folder stays inside its row.
- **Items tab** (EF-RECH-04): the next 150 rows load a little before the end of the list. "Show more" stays under the rows, and serves again after an error. A checkbox no longer stays visible after Escape.
- **Return to a tab** (EF-NAV-03): each tab of the header comes back where the user left it, with its lists, its open sheet, its chosen item and its filters.
- **Favourites and buffer** (EF-FAV-02, EF-FAV-05, EF-FAV-08, EF-FAV-09): the user ticks the items of a list to put in the buffer, in the Favourites sub-tab and in the panel of Move. The whole list no longer goes there at once. The window of the lists names the item whose lists are shown. The items of the buffer, of the favourites and of the window "Move to…" are in rounded gold tiles. The texts no longer speak of trading.
- **Item cards of the Transfer tab** (EF-DEP-04, EF-FAV-02): a card closes by itself 0.5 second after the mouse has left, instead of 1 second. The gold mark of its item goes away with it. In Move, the card of a favourite opens above the Favourites panel. When the card is taller than this space, its description scrolls. The cross of a refused drop stays inside its frame, in red.
- **Buttons**: the text buttons have an icon, the same one for the same action. One back button serves the favourites, the backups, the quests and the skills. "Unselect all" looks the same for the items and for the characters.
- **API and data model**: `GET /api/character` and `GET /api/backup/copies/{day}/character` have the new optional parameters `leftSkill1`, `rightSkill1`, `leftSkill2`, `rightSkill2`, `mercenarySkill`, `timedSkills`, `mercenaryTimedSkills`, `exchangedHands1` and `exchangedHands2`. `CharacterDetail` has the new field `weaponSetInHand`. `stats` has the new fields `skillButtons`, `timedSkills`, `mercenaryTimedSkills`, `passiveSkills` and `passiveChances`. `mercenaryStats` has the new field `skills`. `ItemRecord` has the new field `ownerClassId`. `POST /api/favourites/{name}/buffer` now requires the body `{ "entryIds": [...] }`. The static files carry an `ETag`. So the browser reads the new page after a new build, even when its file has an older date.
- **Log** (EF-JRN-01): each sending of favourites to the buffer writes one line with the numbers of items asked, added, already there and not found.
- **Speed**: a scan is faster than before the active skills. On the copy of the saves used for the measure, it takes 95 ms instead of 144 at the start, then 42 ms instead of 91.
- **Libraries**: Rust 1.101.0, TypeScript 6.0.3, Vue 3.5.48, Vite 8.4.6, vue-tsc 3.4.4, tower-http 0.7.1, tray-icon 0.29.0, rust_xlsxwriter 0.107.0 and the fixes of the others. flate2 stays at 1.1.11.
- **Tooling and documentation**: `tools/game-data/extract.sh` takes the tables and the texts out of the installed game, and `compare.sh` lists what changed. The rules of calculation have a document of their own, `calculation-engine.md`. The checks of the game that remain are in `game-checks.md`. Every picture of the user guide that shows a changed screen is retaken, and its PDF is regenerated.
- **Tests**: every test carries a tag that gives its type, checked by `cargo xtask verify` and by Vitest. The backend has 4,155 Rust tests and the front end has 4,888 tests. There are 240 golden requests per language.

## 1.9

- **Skills and auras in the statistics** (EF-PERS-08, EF-PERS-09, RG-PERS-03, RG-PERS-05): the Character and Mercenary tabs give a value "With skills" beside the value with the items, for each weapon set. This value counts the passive skills and the auras chosen. The passive skills are Increased Stamina, Natural Resistance, Iron Skin, Penetrate, the mastery of the weapon held, Fire Mastery, Lightning Mastery, Cold Mastery and Warmth. A passive skill without an invested point counts when the items raise it. The skills that are cast do not count. The values with the skills stand in three places: a third column of the Statistics block, a row under a resistance and the last lines of the advanced statistics. They show only when a skill or an aura changes a value. The detail of a value names each skill with its level. It also names the origin of an active aura.
- **Choice of the auras** (RG-PERS-03): the choice stands under the statistics of the Character and Mercenary tabs. It shows only when an aura can change a value. The user chooses one active aura of the character, "None" at first. The auras of the items, of the mercenary and of its items each have a tick. They are all ticked at first. A line gives the name, the level, the source, its carrier and its place. Both tabs and both weapon sets share the choice. The browser keeps it per character. An aura given by a weapon of the other weapon set is greyed. Blessed Aim, Resist Fire, Resist Cold and Resist Lightning give a Paladin a smaller bonus when they are not active. The auras that only act on the enemies are not offered.
- **Advanced statistics** (RG-PERS-06): the group "Advanced statistics" replaces the panel "Other" on the Character and Mercenary tabs. Its lines are those of the Advanced Stats screen of the game (column `advdisplay` of `itemstatcost.txt`), in the order and with the text of the game. A statistic whose sum is 0 has no line. The application leaves out the statistics that vary with the time of day. It adds the auras, the chances to cast and "Reanimate as". The game does not list these on that screen.
- **Defense, attack rating and damage** (RG-PERS-07, EF-PERS-09): the Statistics block of a character ends with its defense, its attack rating and its damage, for the weapon set displayed. The mercenary gets its attack rating. With a usable weapon in each hand, each weapon has its own attack rating and its own damage under its name. This holds for a character and for a mercenary with two swords. The damage has the colour the game gives it: poison, then cold, lightning, fire. The magic damage of the items no longer counts. Two things raise the elemental damage of an attack, for a character only: "+N% to Fire / Cold / Lightning / Poison Skill Damage" of the items, and the skills Fire Mastery and Lightning Mastery. A Barbarian's two-handed sword takes its two-hand damage only when his other hand holds nothing. Any item there keeps the one-hand damage, even an item he cannot use or an item of an unknown base.
- **Weapon set and unreadable save** (EF-PERS-05, EF-PERS-08): the choice I / II always shows. The Mercenary tab has it when there is an aura to choose. An empty set II gives the values with bare hands. Each character opens on set I. The sheet of a save that cannot be read shows no statistics, no colour legend and no choice of weapon set.
- **Language of the sheet** (EF-LANG-01, EF-PERS-08): some texts of the Character and Mercenary tabs follow the item language. They are the names of the statistics, of the resistances, of the types of damage and of the auras, and the lines of the advanced statistics. The titles of the blocks, the column headings and the words of the choice of the auras stay in the interface language.
- **Search** (EF-RECH-02, EF-RECH-04, EF-PERS-02, EF-PERS-05): a number typed before a socket word finds the items with exactly that number of sockets, filled or empty. The socket words are `socket`, `sockets` and `socketed` in English. They are `serti`, `châsse`, `châsses`, `emplacement` and `emplacements` in French. "œ" and "oe" are the same text, and so are "æ" and "ae". This holds in the item search, in the filters by name and in the sorts of names. A straight apostrophe finds a curly one. The filters by name also read a space in its place.
- **Escape** (EF-PERS-05, EF-PERS-12, EF-RST-02): each press closes the next thing. It first empties a search field that has the focus and holds a text. Then, in a sheet, it closes all the item cards at once with the pinned detail of a value. Then it closes the sheet. In the Items tab, Escape closes the card of the selected item. In the Transfer and Collection tabs, it closes one card at a time.
- **Item cards of the Transfer tab** (EF-DEP-04, EF-FAV-02): in the sub-tabs Move and Favourites, a card closes by itself 1 second after the mouse leaves its item and the card. Coming back cancels the closing. A pinned card stays open, and so does a card whose item or content holds the keyboard focus.
- **Views loaded on demand** (ENF-09): each tab of the header and the sheet of a character load the first time they show. The list of these views is `views` of `frontend/src/views.ts`. `onDemand` draws them. "Loading…" shows during a long load. A failed load shows "This view could not be loaded." with a button "Reload the page". All the styles stay loaded with the page. The build no longer warns about a chunk over 500 kB.
- **Fixes of the values** (RG-OBJ-03, EF-PERS-08): the "Requirements -x%" of the runes and gems in the sockets of an item now lowers its requirements, as the Hel rune of a runeword does in the game. Every Scroll of Resistance read counts +10 in every difficulty. The percent of maximum mana and the percent of maximum life apply to the base value plus the flat value of the items. The fraction of mana kept by the save counts. An item can have several sources of poison in its sockets. Its poison then adds the damages and takes the mean of the lengths. This holds on its card and in the damage of its wearer.
- **Fixes of the names**: a word of a rare name, a magic prefix or a magic suffix can have no text in the item files. The application then reads its text in `monsters.json`, `npcs.json` and `objects.json`. It shows "Ghoul", "Wraith" and "Tainted" instead of their raw keys. Tests over `rareprefix.txt`, `raresuffix.txt`, `magicprefix.txt` and `magicsuffix.txt` keep every key with a text in English and in French.
- **Game checks**: the rules of the sheet were compared with captures of the game. They confirm the swap of the weapons in hand with the weapon set, the order of the requirement percent and of the 10 less of an ethereal item, the bonuses of Civerb's Vestments, and the poison of several sources. The 36 rules of the advanced statistics, the defense, the attack rating and the damage lose the mark "to check" in business-rules.md where a capture proves them. The attack rating of a mercenary cannot be checked, since the game does not show it.
- **API and data model**: `GET /api/character` and `GET /api/backup/copies/{day}/character` have a new optional parameter, `auras`. `CharacterDetail` has a new field `auras`. Its type `AuraOption` holds `key`, `skillId`, `name`, `origin`, `levels`, `sources` and `levelSources`. `stats` has the new fields `defense`, `attackRating`, `damage`, `advanced`, `twoWeapons` and `withSkills`. `mercenaryStats` has the new fields `attackRating`, `advanced`, `twoWeapons` and `withSkills`. `DetailedValue` replaces `MercenaryDefense`. The API no longer serves the damage kind `magic`. A source line of kind `skill` carries `level`, `origin` or `passiveAuraPoints`. The syntax of `q` documents the sockets and the ligatures.
- **Code**: `skill_formulas.rs` and `skill_effects.rs` of `d2r-core` read the formulas of the skills from `skills.txt` and evaluate them. The requirements read one list of the statistics an item gives. The 236 files of `frontend/src/components` are sorted into 20 folders, one per screen, with `common/` for what several screens share. Guard tests refuse two components of the same name. The alias `MercenaryDefense` and the unused interface text `stats.title` are removed. Four reference saves are added: Picsou, Qarom, Baltazar and Clood.
- **Tooling and documentation**: the working rules of Claude live in `.claude/rules/`, one file per rule. `tools/groma_lint.py` reads an accepted line that names two functions of one name. Groma scans ran after the tasks. Accepted findings were added and stale ones removed. The user guide is completed: values with the skills, choice of the auras, advanced statistics, damage, searches, Escape, limitations. Its screenshots `character-sheet.png` and `stat-sources.png` are retaken. `aura-choice.png` is added to the guide and to the README gallery. The PDF of the guide is regenerated. The procedures for game changes follow the new code.
- **Tests**: the backend has 3,699 Rust tests and the front end has 4,298 tests. There are 234 golden requests per language.

## 1.8.1

A patch release of 1.8: bug fixes only.

- **Views read again in place** (EF-SCAN-07): at each new revision, the results of the Items tab, the sheet of a character, the copies of an item and the mules with room stay on screen until the new data arrive; the scroll position, the open groups, the chosen item and its card are kept; a card closes when its item is gone.
- **Crossed and failed readings** (EF-SCAN-07, EF-RECH-03, EF-RECH-04, EF-MULE-04): a late answer never replaces a newer one for the list of characters, the sheet of a character, the free spots of the mules, the results of the Items tab and the pieces of a set; nothing of the former character or set stays while another one is read; the tabs of a sheet are empty when another character cannot be read, and no side window is drawn beside them; "Show more" just after a keystroke searches the new text; after a search that failed, the Items tab empties its rows and its counts and shows the error with a button "Retry"; the chosen owner stays in the list of the owners; "Loading…" shows again when the lists of the Characters tab are read after a failure; "No character matches." replaces "No mule has room…" when the filter by name hides the mules with room.
- **Backup of an empty game mode** (EF-COP-01, RG-COP-07): a backup writes no dated folder for a game mode without character and with an empty collection, and does not copy the empty collection of such a mode; a shared stash file alone keeps its folder; the log names the modes left out at `INFO`.
- **Backup of a save that cannot be read** (EF-COP-01, RG-COP-07, RG-COP-08): a character save whose content cannot be read, damaged or of an unknown format, is a failure of the backup instead of being skipped in silence; the result, the history and the log name the file and the reason, in the interface language; its files are not copied; when this is the only kind of failure, the older copies of the day of the other characters and the oldest backups are still removed; a Classic character and a character of an unknown game version are still left out without an error.
- **Tooling and documentation**: patch releases `X.Y.Z` on a branch `X.Y.x` created from the tag `X.Y` (`release.sh branch`, versions `X.Y.Z` in `prepare`, `publish` and `beta`; `release.yml` checks that the tagged commit is on the branch of the release); documents of the views read again, of the backups and of the save format procedure completed.
- **Tests**: backend 3,403 Rust tests, front end 4,103 tests; 226 golden requests per language.

## 1.8

- **Graphic base** (EF-ETAT-05, EF-ETAT-06, ui-design.md): the whole interface redrawn in the spirit of D2R. Palette, fonts Cinzel and Source Sans 3, gold frames of the windows of a page, buttons, sub-tabs and messages; page zoom by window size, 1.45 at most; seven CC0 texture tiles, applied by a separate style layer, `frontend/src/textures.css`, over `style.css`; one vertical gold bar of 2 px for every selection (`--selection-bar`); shared components `PopWindow`, `ViewSelector`, `GoldLine`, `PickMark`, `ItemCardColumn`, `CopyList`, `focusTrap`, `draggableCard`. Every tab is made of windows that fill the height and scroll alone.
- **Floating item cards** (EF-PERS-12): the card of an item floats over the sheet of a character, the Transfer tab and the Favourites sub-tab; rounded, movable by its band, with a fold button, a pin and a cross; a folded card keeps its picture, its name, the runes of a runeword, the name of the base and its quality line; up to `maxFloatingCards` cards stay open (10, set in `settings.json` only); they survive a scan and stay inside the window; no card opens on an item that has just been moved.
- **Characters tab and sheets** (EF-PERS-13, EF-COF-01 to EF-COF-05): three windows (locations, list, sheet); one line per character beside an open sheet; a label on the free space filter and on the sort; Escape closes what is open over the sheet, then the sheet, except the sheet of a shared stash (EF-PERS-05); character sheet with tabs split by component, quests or waypoints one view at a time, Character in blocks, auras of the mercenary at the side, a docked card in Items, a help sentence on each tab, a line between the rows of Items and the words of the status badges on a wide row; sheet of a shared stash with the sub-tabs Overview (grids of its normal tabs, filter that dims) and Items, then Runes, Gems and Materials for a stash of Reign of the Warlock, opened directly by its location; the composition of a skill level stays under the pointer.
- **Items tab** (EF-RECH-07 to EF-RECH-10): two windows, Search and Items; filters that keep their values at 0; active filters as removable chips; count of items and rows, Show more; fixed column for the two buttons of a row, rounded menu of the favourite lists under the star; an open group shows the lines that differ between its copies; the arrows open a group of copies and close the groups they opened on leaving; card of the chosen item docked at the right, in three blocks.
- **Collection tab** (EF-COL-18, EF-COL-19): three windows (collections, wall, statistics); search by name; legend; floating card of an entry that follows its tile; links from the last finds and from the categories of the summary to the wall; number of finds of a period, 30 days at first, up to "Since the beginning".
- **Transfer tab** (EF-DEP-07): an owner, the buffer and the other owner side by side at the height of the window, the favourites strip under them; owners remembered per game mode; shared stash as a row of tabs with a first sub-tab Overview that shows its grids together (`StashGrids`); refused drop written at the top of the owner; larger tiles with a background in the buffer and the favourites panel; Undo button in the message of a drop, for 10 seconds or until another message appears; the undo is a second move through the same route, refused with its reason when the place of origin is taken.
- **Favourites** (EF-FAV-07, EF-FAV-08): Favourites sub-tab in three windows (the lists, the open list, Add items); buffer button per row, owners as links; the sub-tab can open on the lists of one item; rename with its own buttons; Put in the buffer gives its outcome, with a button Open Move; Undo puts a removed item back at its position (optional field `position` of the addition to a list); rows with an opaque background sized for the picture of a tall item.
- **Backups tab** (EF-COP-03, EF-COP-05): one screen of four windows (state with Back up now, Restore, History, Settings); a dated backup lists its characters inside the Restore window, and the read-only sheet of a character opens in a window over the tab; the history writes every cause of a failure (field `failures` of `BackupRun`), and "Failed" for a backup that failed as a whole; a confirmation when the number of kept backups goes down; the git hint says that the user installs Git for Windows.
- **Scans tab** (EF-SCAN-09): two windows, the scans and their settings; state block with Scan now, history with headers, one line per day, time with seconds, detail with links; filter that hides the unchanged scans, done by the server (parameter `hideUnchanged` of `GET /api/scans`), off at first and remembered in the browser.
- **Settings and About windows** (EF-REG-04, EF-REG-05): general settings in titled groups on two columns; a foot that names the changes not saved, and a question before they are lost; Log tab with days, counts and more events; Data tab in three blocks and an import window that puts the warning first; a saves folder given at the start of the application is greyed, with a hint (field `savesDirImposed` of the settings); the backend no longer overwrites the folder saved in the file; About window with the state of the version and its links in two groups; the notice of a new version names the running one; a dot stays on the About button; a word under each of the four header buttons.
- **Texts**: every counted text agrees with its number in English and in French (`tCount` and `Intl.PluralRules` on the front end, `translations::text_counted` and `Language::is_singular` in the backend; keys suffixed `One`); the words, tooltips and counts of the status badges follow the item language (`tItemCount`).
- **Item move**: a Warlock holds a grimoire next to a two-handed weapon other than a bow or a crossbow, and the reverse (business-rules.md, deduced from the game); an explicit refusal text for anything else in that hand; with Move to, a free hand refused by a rule gives the message of that rule.
- **Fixes**: a late answer no longer replaces a newer one in the paged histories of the Scans and Backups tabs, in the state of the backups and in the owners of the scans; the list of the collection restore window is reached by the keyboard in a low window; in the Items tab and in the Items tab of a sheet, the arrows go on from the group or the place whose title was clicked.
- **Code**: the facade of `d2r-app` split into one file per inbound trait, and `AppFacade::new` cut into named steps; the cycle between the modules of `d2r-app` removed: new root modules `save_files`, `game_process`, `exclusive_work` and `storage_layout`, each history in its domain behind the generic port `HistoryStore<T>`, each domain reporting its own errors, the DTOs of the API in files `<topic>_dto.rs` of their domain, the module `models` gone; redundant game mode removed from the backup snapshot; one function `not_blank` for a text that is not blank; one hover for the cards of Favourites and Move; the French left in the code of the front end translated to English, its two scripts included.
- **Tooling and documentation**: layers gate of `cargo xtask verify` (`backend/quality/app-layers.txt` and its ledger): a top-level module of `d2r-app` only cites modules of a strictly lower layer; the waits of the facade tests have a limit of 10 seconds (`bounded_wait`); the front tests run on a clock that never goes back; the licences of the two fonts ship with the installer; mockups of the screens kept in `doc/design/`; groma scans and curation after the tasks; the accepted findings that groma no longer reports are removed from `tools/groma-accepted.txt`; user guide rewritten for the new interface, its 37 screenshots retaken and its PDF regenerated; README gallery on the new interface.
- **Tests**: backend 3,390 Rust tests, front end 4,035 tests; 226 golden requests per language.

## 1.7

- **Collection** (EF-COL-01 to EF-COL-16, functional-specification.md): Collection tab per game mode, the "Holy Grail" of the uniques, set items, runes and runewords; a global collection started by itself by the take-over of the game's Chronicle and of the saves; the finds of every game mode recorded at each scan, never removed; wall by category, type and tier with the place of each found item; statistics and badge of new finds; the catalogue of each kind of game counts only what exists in it (sunder charms). Files `collection/<mode>.json` of the data folder, routes of `/api/collection`.
- **Dated collections**: a dated collection counts only what is found after its start (start snapshot of the item identities); complete at 100 %, it becomes a trophy; deletion with the file set aside; setting `datedCollections`; files `<mode>-dated.json` and `<mode>-trophies.json`; a file set aside whose name is taken in the same second gets a number, `-2` to `-100`.
- **Collection in the backups**: each backup of the saves copies the collection, the dated collection and the trophies of each game mode; restore from the Collection tab, with the choice of the user when the backup holds another dated collection than the one in progress (`DATED_COLLECTION_CHOICE_REQUIRED`); the files replaced go to `set-aside/`.
- **Export and import of the data** (EF-DON-01, EF-DON-02): Data tab of the Settings window; zip of the settings, collections, favourite lists and histories (`GET /api/data/export`, `POST /api/data/import/inspect`, `POST /api/data/import`); the import lists what it replaces, merges the trophies and counts them.
- **Runewords**: box of the other copies of a runeword made in the same family of base (`GET /api/runeword`); grouping key `runeword:<name>:<category key>`.
- **Game tables**: each save described with the tables of its kind of game; the Expansion tables embedded beside those of Reign of the Warlock, the latter at patch 3.4.
- **Game modes**: the mode of the settings is always the mode shown, even without saves; page Game mode of the installer (`/GAMEKIND`, `/HARDCORE`), written only when `settings.json` holds no mode; favourite lists of Reign of the Warlock softcore in `favourites/rotw/`.
- **Interface**: button that returns an archived character to the game in the header of its sheet; Settings window at the same top position on every tab; thicker dotted outline of the free spots; a name wider than its tile written smaller on the collection wall; result messages with full paths kept until closed; simplified icon at 16, 24 and 32 px; the French texts say "backup" instead of "copie".
- **API and errors**: `BACKUP_DELETION_RUNNING` (409) while a backup deletion runs; a test keeps the error codes of the front end in step with the backend.
- **Backups and git**: git runs in a Windows Job Object (`process-wrap`), so a git without answer is stopped with everything it started.
- **Code**: one loading shared by the copies boxes of a unique and of a runeword; `json_file` shared by the JSON stores; one rule for the log of a failed write of a collection; one reader of the files of an import zip; `with_body` and `with_zip` share the reading of the body.
- **Tooling and documentation**: every requirement identifier, API error code and setting key of the documentation is a link to its definition, kept by `tools/doc_links.py` and checked by `release.sh`; errors of substance found by the wording review fixed.
- **Tests**: backend 3,289 Rust tests, front end 1,953 tests; 223 golden requests per language.

## 1.6

- **Game modes** ([RG-MOD-01 to RG-MOD-10](../functional/functional-specification.md)): one mode shown at a time, the kind of game (`rotw`, `expansion`) and softcore or hardcore, chosen in the header (settings `gameKind` and `hardcore`). The scan keeps the saves of the mode shown; moves between two modes and with a dead hardcore character are refused; one move buffer and one folder of favourite lists per mode; backups in one dated folder per mode (`YYYYMMDD-ROTW`, `-EXPANSION`, with `-HC`). Classic is not supported. The key `warlock` of an older `settings.json` is read as `rotw`.
- **Backups** ([EF-COP-04, RG-COP-08, EF-RST-03, EF-RST-04, RG-RST-08](../functional/functional-specification.md)): number of dated backups kept per game mode (`keptCopies`, key `backupKeptCopies`, 10 by default, 0 keeps everything), the older ones removed after each backup; a backup deleted from the Restore sub-tab goes to the Windows Recycle Bin (`DELETE /api/backup/copies/{day}`, code `BACKUP_RUNNING`, new dependency `trash`); buttons that open Windows Explorer in the backup folder and in each backup (`POST /api/backup/open-folder`, `POST /api/backup/copies/{day}/open-folder`, `BackupOverview.dirExists`). A character keeps a single copy in the backup of the day.
- **Logs** ([EF-JRN-01](../functional/functional-specification.md)): compact lines with a category, level chosen by the setting `logLevel` and applied at once, folder of the Windows user masked, property `d2r.log.max-files`; Log tab of the Settings window (`GET /api/logs`, filter by minimum level and by category) and opening of the logs folder (`POST /api/logs/open-folder`, notification-area menu); item moves, backups, git commands, refusals and API requests logged; the data folder logged at start-up.
- **Windows installer** ([EF-INS-01 to EF-INS-04, RG-INS-01 to RG-INS-03](../functional/functional-specification.md)): page of the data folder (`/DATADIR` for a silent installation), forbidden folders refused, data moved to a new folder on request (settings merged), user environment variable `D2R_SETTINGS_FILE` set by the setup and kept by the uninstaller with the data; manual test procedure `doc/procedures/installer-manual-test.md`.
- **Settings**: the interface loads the configuration once and after each save; the settings carry a version number, and a save made from outdated settings is refused (`SETTINGS_CHANGED`, 409).
- **API**: the paginated routes refuse an out-of-range page or size (400) instead of bounding it; the field `expansion` of `CharacterInfo` is removed.
- **Sheets**: the item list of a sheet keeps 300 px at least; the card column of the stash view is 300 px wide when a stash sheet is open.
- **Fixes**: one listing per folder for the list of the backups; arrow keys in the item list of a stash sheet; a history page size kept by the browser used only if the interface offers it.
- **Code**: the required level of an item read without describing it; dead code left by the game modes removed (label Classic, refusal of the second weapon set, parameter `folder` of `scan_stash`).
- **Tooling and documentation**: documentation rewritten to be read more easily, with an index for humans (`doc/index.md`) and its writing rules (`doc/development/documentation.md`); ignored test `measure_store_queries` that counts the disk queries of a scan; procedure for a new game mode.
- **Tests**: backend 2,702 Rust tests, front end 1,575 tests; 200 golden requests per language.

## 1.5

- **Restore from a backup** ([EF-RST-01, EF-RST-02, RG-RST-*](../functional/functional-specification.md)): Restore sub-tab of the Backups tab (dated copies, characters of a copy, read-only sheet, confirmed restore). The replaced character is copied into `<data folder>/set-aside/YYYYMMDD/<Name>-HHMMSS`, compared, then removed from the saves; everything is put back when a step fails. API: routes of `/api/backup/copies`.
- **Favourite item lists** ([EF-FAV-01 to EF-FAV-06](../functional/functional-specification.md)): named lists, one JSON file each in `favourites/` of the data folder; ★ and + on the item rows, Favourites sub-tab and panel of the Transfer tab, list put into the buffer, entries refreshed after every scan with their last known place. API: routes of `/api/favourites`.
- **Mercenary**: auras given by its items, with their level and sources; tab laid out like the Character tab.
- **Item identity** (RG-DEP-19): the id exchanged with the API is the game identifier of the item; a duplicated identifier is marked ⧉; compact items (runes, gems…) move only inside their own save and never enter the buffer (`COMPACT_ITEM_STAYS_IN_FILE`, `COMPACT_ITEM_NOT_BUFFERABLE`). An item that changed since the last scan is refused by the buffer (`ITEM_CHANGED`).
- **One copy of a character at a time** (RG-ARC-02, RG-ARC-06): a move to a folder that already holds the name is refused, regardless of case; copies made outside the application are signalled (`CharacterInfo.homonymFolders`).
- **Languages**: English by default for the interface and the items; an unknown code gives English with a warning at start-up and is refused by `PUT /api/settings`; one list of languages per side, status icons sent by the backend (`DescribedItem.badges`). Only languages written in the Latin alphabet will be offered (RG-LANG-02).
- **Shared stash sheet**: card column from the top, beside the layout, on a wide sheet; an item of an unexpected location has a tab of its own.
- **Fixes**: arrows left to the drop-down lists of the Items tab; a git without answer stopped with all its descendants.
- **Tooling and documentation**: work tracked on the Backlog board; seven procedures for the changes of the game (`doc/procedures/`), documentation audited against the code; `tools/groma_lint.py` shows only the findings of `groma lint` not yet accepted.
- **Tests**: backend 2,451 Rust tests, front end 1,456 tests; 172 golden requests per language.

## 1.4

- **Skills tab** of the character sheet ([RG-SKL-01 to RG-SKL-03](../functional/functional-specification.md), [business-rules.md](../functional/business-rules.md)): the three trees of the class from `skills.txt` / `skilldesc.txt` with the prerequisite arrows (grey towards a skill without base points), the level of each skill per weapon set and its composition by source (points, all skills, class, tab, element `item_elemskill`, named skill, set bonuses by worn pieces; a skill without points needs an item that names it, its level in a dashed square), out-of-class skills and item auras (`item_aura`, highest level kept, mercenary items excluded) in a frame below the trees, the damage element of each skill (`EType`), the summary of item skill bonuses, coloured sources (charms, Hellfire Torch, Annihilus, whole set bonus in the game's gold); labels in the interface language, game texts in the item language. API: `CharacterDetail.skills`, `SkillCell.element`, `ItemSkillLine.aura`.
- **Quests and Waypoints tab** (not for mules): state of the 27 quests in the three difficulties, rewards not collected (Charsi, Larzuk, Anya's personalisation, resistance scroll), waypoints by act, with the quest icons. API: `CharacterDetail.quests`.
- **Miscellaneous items hidden** (potions, tomes, scrolls, keys, quivers, throwing potions, ears, real quest items; RG-OBJ-01): not listed, searched, counted nor exported by default, still drawn in the layouts (`hiddenItems`, `hiddenCells`) and movable; setting `showMiscItems`; potions never exported; error codes `HIDDEN_ITEM_TO_SHARED_STASH` and `HIDDEN_ITEM_NOT_BUFFERABLE`.
- **New version banner** ([EF-ETAT-04](../functional/functional-specification.md)): the browser reads the latest GitHub release (`releases/latest`) once per page load; a turquoise banner when it is newer than the running version, ✕ ignores that version; never in a beta version, nothing without internet access.
- **Fix**: an equipped item whose requirements are not met (level, strength, dexterity, class) gives no stats, its runeword, sockets and set bonuses included, and is drawn on a red background (`CharacterStats.unusableItems`, `MercenaryStats.unusableItems`).
- **Reference save** Valhara (Amazon, Eternity and Mania) added to the tests.
- **Code**: duplicates reported by `groma lint` shared (history mechanics of the backend, search normalisation, owner label, item drag, polling, paged history and drop-down composables of the front end).
- **Tooling and documentation**: `release.sh` runs the mechanical steps of a release; manual procedures in `doc/procedures/` (D2R patch); Groma architecture map; README gallery of the user guide screenshots.
- **Tests**: backend 2,204 Rust tests, front end 1,193 tests.

## 1.3

- **Mercenary information on the character sheet** ([EF-PERS-09](../functional/functional-specification.md)): identity card (name, kind with its act and hire difficulty, icon and level of its variant skill with the detail of the levels its items add, Dead badge, level and experience bar), equipment and statistics, with its **defense** (base, dexterity, items, set bonuses) and its **damage** (one total in the colour of its largest elemental part; on hover, each type in its colour in Min / Max columns, the physical damage detailed by source). Experience table `experience.txt` taken from d2data.
- **Character sheet in tabs**: Overview (default: dolls of the character and its mercenary, inventory, cube, personal stash), Character (level and experience, equipment, framed statistics in fixed columns), Mercenary (hidden without one), Items (the "Archive to…" bar, the filter and the grouped list); the item card stays in its column on the right. API: `CharacterDetail.experience`.
- **Bonuses of socketed gems, runes and jewels** added to the properties of their item, identical stats summed as in the game (runewords show the bonuses of their runes); search and export follow ([EF-OBJ-01](../functional/functional-specification.md), [business-rules.md](../functional/business-rules.md)).
- **Checkboxes shown on hover** on the character cards and the item rows of the sheets, all visible once one is ticked; Ctrl+click ticks without opening, Shift+click on a card extends the range (EF-PERS-04, EF-DEP-02).
- **Folder icon** before the archive folder name in every badge that names one.
- **User guide** in `doc/functional/user-guide.md` with screenshots, and its PDF served by the "?" button of the header (`npm run user-guide:pdf`); README reduced to a summary.
- **About** window (ⓘ of the header, [EF-ETAT-03](../functional/functional-specification.md)): name, version (new `version` of `GET /api/status`), licence, links to the repository, the releases and the issues.
- **Installer**: the folder page on every installation; a previous installation, in the chosen folder or another one, is named with its version and replaced only after OK (Cancel ends the setup), then uninstalled, its old folder deleted when it was elsewhere (behind a guard); data and preferences kept; MinGit no longer embedded (Git for Windows needed for the git backups) ([windows-installer.md](../installation/windows-installer.md)).
- **Fix**: the layout grids wrap before their cells go under 34 px.
- **Code**: unused `part="grids"` of `CharacterLayout` removed; experience i18n keys renamed `experience.*`.
- **Working rules**: up to 7 agents in parallel; merged branches deleted everywhere after `main` is pushed; the next beta version set after each release.
- **Tests**: backend 2,082 Rust tests, front end 1,028 tests.

## 1.2

- **Moving items between save files.** An item moves from a character or a shared stash to another one, never copied ([§ 4.14 of the functional specification](../functional/functional-specification.md#414-item-move), [business-rules.md](../functional/business-rules.md) "Item move"):
  - **"Move to…"** on the selected items: a flat list of places (active characters, mules, shared stashes; equipment, inventory, personal stash, cube, each tab of a shared stash), a preview of the destination layout where the items can be dragged to another cell, the items already there rearranged, and a partial move of the items that fit;
  - **Transfer tab**: two owner panels side by side, drag and drop between their layouts, items picked with a checkbox;
  - **move buffer**: items put aside then moved together (kept in `move-buffer.json`), a "buffered" filter in the item search, the size of each buffered item;
  - a series is placed largest items first, with a search when an item finds no room;
  - checks of the game: slot, type and hands of the equipment (mercenary included), one item per `carry1` group (Annihilus, torches…) in an inventory, a cube only for a character that has one; warnings for an unmet level, strength or dexterity, against the complete requirements of the item (affixes, sockets and set bonuses included), the mercenary's included;
  - the bytes of the item are grafted unchanged, all or nothing, after a safety copy, one write at a time, refused while D2R runs; safety copies and temporary files are left out of the backups and of git.
- **Character statistics.** The sheet of a character and of its mercenary shows their statistics, base and with their items (attributes, life, mana, stamina, resistances in the three difficulties with Anya's scrolls, speeds, magic find, reductions…), with the detail by source on hover (each item, set bonuses, quest, rounding, penalty, cap) ([EF-PERS-08](../functional/functional-specification.md)).
- **Item requirements.** The card of an item shows its required strength, dexterity and class, and its required level counts the magic and rare affixes; an unmet requirement is red on the character sheet ([EF-OBJ-05](../functional/functional-specification.md)).
- **Horadric Cube** in the layout of a character who owns it.
- **Potions in the layouts.** The potions of the inventory, personal stash and cube are drawn with their image, show their card when selected and can be moved (never to a shared stash nor into the buffer); they stay out of the lists, counts and exports.
- **Interface**: every screen reachable in a small window (the sheets scroll as a whole), the shared stash sheet laid out like the character sheet, the item list of a sheet keeps 200 px, no blink of the layouts after a move, interface design guide ([ui-design.md](../technical/ui-design.md)).
- **API**: routes of the move preview and execution and of the buffer, `CharacterDetail.stats`, `mercenaryStats`, `potions`, content hash of each item, new error codes (see [api.md](../technical/api.md)).
- **Code**: dead code removed after review (backend and front end).
- **Tests**: backend 2,014 Rust tests, front end 947 tests.

## 1.1

- **Inventory export.** In the Items tab, **Full export** downloads the whole inventory, whatever the search and the filters, as CSV (a zip with one file per sheet), JSON or Excel (`.xlsx`) ([EF-EXP-01](../functional/functional-specification.md#413-inventory-export)):
  - the items are sorted into sheets: uniques, sets, runewords, rares, tempered, crafted, magic, normal, charms, then runes, gems and materials;
  - each row gives the name, quality, base type, category, owner, folder, location, levels, defense, sockets and properties of an item, socketed gems and jewels included;
  - potions, scrolls, tomes, arrows, bolts, the Horadric Cube and the Key are left out;
  - the headers and the sheet names follow the interface language, the items their own language.
- **API**: new route `GET /api/items/export?format=csv|json|xlsx` (see [api.md](../technical/api.md)).
- **Refactoring of the Rust backend** (backlog, batches A, B, D to I; no visible change): inbound ports and an application facade in `d2r-app`, scans and backups recorded in their history by a use case instead of a channel, raw item model typed (`Quality`, `QualityData`, `Mode`, `ItemFlags`, `TabKind`, optional fields instead of `-1`), `OwnerKind` and `Location` typed in the DTOs, one tree of item types, errors as standard errors (`thiserror`) and logged with the chain of their sources, `tempfile` in the tests, lints `unreachable_pub` and `clippy::cast_possible_truncation` on the whole workspace. See the Backlog task TASK-47 and its subtasks.
- **Release**: the note of the GitHub release is now a file written per version (`doc/versions/release-notes/<tag>.md`); `release.yml` refuses a tag without it.
- **Working rules**: one branch per feature, merged into `main` when finished; one working file per feature in progress in `doc/functional/roadmap/`, archived once delivered; the CI is no longer awaited after a push.
- **Tests**: backend 1,390 Rust tests, front end 543 tests.

## 1.0.1

- **Fix: blank page after an update.** A browser that had kept the page of the previous version asked for its scripts, which no longer exist, and showed a blank page until a forced refresh (Ctrl+F5). The front end is now served with `Cache-Control`:
  - `index.html` and the files without a hash in their name are revalidated at each opening (`no-cache`);
  - the files of `/assets/`, named after their content, are kept for a year (`immutable`);
  - the API answers and the missing files get no cache rule.
- **Documentation**: release procedure ([release.md](../development/release.md)).
- **Tests**: backend 1,266 Rust tests (four new tests of the front-end server), front end 534 tests.

## 1.0

First release of the **Rust backend**, which replaces the Java / Spring Boot backend (164 commits since 0.17). The Vue interface is the same.

The migration (merged into `main` on 2026-12-10) went through these steps: reference frozen, gates, reading, description, search, writes, HTTP API, parallel running, then the switch-over and the Windows delivery, and step 9 (refactoring, giving the Rust code its own shape). The API kept its contract during the rewrite. The Java backend was removed on 2026-12-10, after the exhaustive comparison gave identical answers; it remains on the `legacy` branch. A Tauri desktop client is a long-term idea (Backlog task TASK-41).

- **New backend in Rust.**
  - A single native Windows executable without a runtime.
  - Hexagonal architecture: `d2r-save`, `d2r-core`, `d2r-app`, `d2r-infra`, `d2r-http` and `d2r-server`.
  - Proved equivalent to the Java before the switch:
    - reference outputs (golden files) identical character for character, in English and French;
    - 4,528 identical requests on a copy of the real saves.
  - Faster and lighter: start-up in about 0.2 s, scans about 3 times faster, about 30 MiB of memory.
- **No more database.** The application works on an in-memory snapshot. Only the scan and backup histories are kept, in `history/scans.json` and `history/backups.json` of the data folder.
- **Windows delivery.**
  - Two executables:
    - `d2r-server.exe` in a console;
    - `d2r-save-manager.exe` without a console, launched at logon instead of the former Windows service.
  - Notification-area icon: open, back up now, rescan, quit.
  - Single instance per data folder, and a clean stop through `--quit`. `--open` opens the interface at launch.
  - Logs in a file rolled by size.
  - New setup of the Rust binary, with the project icon embedded in the executables. It bundles portable git.
  - The Linux delivery is removed.
- **Visible changes.**
  - Every backend message is in the interface language, the save reading errors included.
  - Invalid search parameters are refused with a clear message instead of being guessed.
  - No-break spaces are trimmed from what you type.
  - The default commit message is given in each language. The field follows it until you edit it.
  - Character badges are translated, and the search example is now *harlequin*.
  - New application icon (chest, gem and flames).
- **API.**
  - Every error now has one format, `{ code, message, timestamp }`, with a translated message. This covers the unknown route, the method not allowed, an unreadable body, an unsupported content type, a missing parameter and a body over 2 MB.
  - Dates are in RFC 3339 UTC with milliseconds.
  - `defaultGitMessage` is added to the backup view.
- **Configuration.** The launch properties are renamed, with no compatibility kept for the former names:

  | Before | Now | Variable |
  |---|---|---|
  | `server.port` | `d2r.port` | `D2R_PORT` |
  | `server.address` | `d2r.address` | `D2R_ADDRESS` |
  | `spring.web.resources.static-locations` | `d2r.web-dir` | `D2R_WEB_DIR` |

  `PORT`, `SERVER_PORT`… are no longer read. Reinstalling with the new setup rewrites the launch at logon and the shortcuts.
- **Fixes**:
  - the monster name of "Reanimate as";
  - interface texts that described the former backend;
  - temporary folders no longer left behind by the tests.
- **Licence**: Apache-2.0. The notices of the shipped crates are generated by `cargo about`.
- **CI**:
  - runs only on `main`, and a release is always made from `main`;
  - Rust gates on Windows (`cargo xtask verify --without-mutants`);
  - the full mutation run is disabled for releases for now.
- **Tests**:
  - backend: 1,262 Rust tests, 100% of lines and branches, and the mutations of each increment;
  - front end: 534 tests, 100% of lines and branches.

## 0.17

- **Gold.**
  - Character sheet: two explicit badges, "Gold on character" and "Gold in personal stash", on a separate row below the status badges (Mule, Archived…).
  - Shared stash: "Gold in stash" badge (sum of the gold of the `.d2i` tabs).
- **Shared stash cards**: Runes, Gems, Materials (stacks counted by quantity), Uniques, Sets, Runewords and Gold badges, hidden at 0.
- **Character sheet**: keyboard navigation (↑ / ↓) in the item list, as in the Items tab, with scrolling to keep the item visible.
- **Tests.** Backend: 234 tests (`GitSync` checked whatever the machine, shared stash counters on a reference save). Front end: 323 tests.

## 0.16

- **Git built into the Windows setup.** The setup bundles MinGit (portable Git for Windows) in `{app}\git`; the service uses it (`D2R_GIT`), with no git to install. The application passes `safe.directory` (saves folder owned by the user, not the system account) and `core.autocrlf=false` (files never transformed), and signs the commit "D2R Save Manager" if the repository has no identity.
- **SSH key for pushing**: new "SSH key (push)" field in the Backups tab (path to a private key without a passphrase, `gitSshKey`), needed by the Windows service, which does not have the user's keys.
- **Interface.**
  - Character list: framed **Select all** / **Unselect all** buttons, with an icon, grouped on their own row when a sheet is open.
  - Every text button is framed ("Default message", "Cancel", "Reset filters", search examples); the discreet style is reserved for icon buttons.
  - Items tab: with ↑ / ↓, the list scrolls to keep the selected item visible.
- **CI**: artifact actions on Node 24 (`upload-artifact@v7`, `download-artifact@v8`).
- **Tests.** Backend: 222 tests; `GitSync` 100% covered and all its mutants killed, `ApiController` tested for `/api/backup`. Front end: 307 tests.

## 0.15.1

- **GitHub release.** The git repository uses SHA-256, which `actions/checkout` cannot read: each job fetches the code itself. `installer/windows/build.sh` under Git Bash: `MSYS_NO_PATHCONV` now only applies to the Inno Setup call (exported for the whole script, it prevented Maven from starting). 0.15 had no GitHub release; 0.15.1 is the first one published by the workflow.

## 0.15

- **Interface.**
  - Character sheet: two columns from the top, the layout on the left (as wide as its content) and the item preview on the right (360 px), clearly separated.
  - Items tab: the preview frame takes the height of the item description.
  - Character list: **Select all** and **Unselect all** buttons always visible in the toolbar (filters are respected).
  - Shared stashes: stacked cards of the same width, with the full name.
  - Error messages are red, in a single colour (`--error`, `.error-text` class), including "Commande git introuvable…" in the Backups tab.
  - The item selected in the grids and the equipment doll is outlined in red instead of yellow.
- **CI and GitHub release** (`.github/workflows/`): `mvn verify`, `npm run test:coverage` and `npm run build` on every push to `main` and every pull request. Pushing a version tag reruns the CI, builds the Windows setup and the Linux archive and publishes them in a GitHub release. `installer/windows/build.sh` also works under Git Bash (native Windows).
- **Tests.** Backend: 188 tests; `ArchiveService`, `SaveFiles` and `AppSettings` 100% covered and all their mutants killed (34 fewer lines of debt). Front end: 298 tests; `CharacterLayout`, `FolderSidebar` and `ScansView` 100% covered, 7 files remain in the ledger.

## 0.14

- **Test strategy** ([doc/development/testing.md](../development/testing.md)).
  - Development in TDD (red, green, refactor). The floor is 100% line and branch coverage, class by class for the backend (JaCoCo), file by file for the front end (Vitest).
  - PIT mutation tests on the code that writes to disk (saves backup, archiving, settings) and on the parsers.
  - No threshold: each gate compares its report to a versioned ledger, as an exact set. Existing debt is recorded in it, and the ledger can only shrink. Everything goes through `mvn verify` and `npm run test:coverage`.
  - Work delegated to Claude Code agents (`.claude/agents/`): backend and front-end developers (Opus), and read-only test runners (Haiku), whose report is authoritative.
- **Tests.**
  - Backend: 161 unit tests without Spring. They cover the parsers (with copies of real saves in versions 97 to 105, plus items built bit by bit), the game data, archiving, the parse cache, the settings and the API errors. The `parser` package is 100% covered, and all its mutants are killed.
  - Front end: Vitest and `@vue/test-utils`, 235 tests; all the TypeScript modules and 15 components are 100% covered.
- **Fixes.**
  - The socket tooltip agrees in the singular: "1 châsse", "1 remplie", "1 socket".
  - Dead code removed and parser code simplified, with no change of behaviour.

## 0.13

- **Java 27.**
  - The backend compiles and runs on Java 27 (Temurin 27.0.1.1), with Spring Boot 4.1.3 and Hibernate 7.4 unchanged. `start.sh` and `installer/windows/build.sh` take the JDK matching the pom version (`java.version`) in `~/.local/opt`.
  - Windows setup: Temurin JDKs no longer have `jmods` since Java 24; the reduced Java is produced by the Windows JDK's `jlink.exe`, launched from WSL.
  - Podman image: `maven:3-eclipse-temurin-27` and `eclipse-temurin:27-jre`. As this image no longer has `wget` or `curl`, the `HEALTHCHECK` queries the application through bash's `/dev/tcp`.
- **Git for the saves.**
  - New option in the **Backups** tab: after each backup, if the game's saves folder is in a git repository, its changes are committed (only that folder, even if it is only part of the repository), then pushed if the branch tracks a remote branch; a push that failed is retried at the next backup.
  - The option follows the "Back up saves automatically" checkbox: unchecked, no git, even for **Back up now**.
  - The tab shows the detected repository (root, branch, remote branch). Editable commit message, with `{date}`, `{time}`, `{trigger}` and a preview; by default "Sauvegarde D2R du {date} à {time} ({trigger})".
  - History: result badge (nothing to commit, committed, pushed, push failed, error) and git's message. New columns `git_status`, `git_commit`, `git_message` in `backup_run`, settings `backupGit` / `backupGitMessage` (`D2R_BACKUP_GIT`, `D2R_BACKUP_GIT_MESSAGE`).
  - Uses the machine's `git` command (configuration, SSH keys), without a terminal; no git in the Linux container, and the Windows service runs under the system account (without your credentials).

## 0.12

- **Linux installation under Podman.**
  - Docker and `docker compose` are replaced by **rootless Podman**: `install.sh` writes a Quadlet unit (`~/.config/containers/systemd/d2r-save-manager.container`) and the application runs as the user's systemd service (`systemctl --user status d2r-save-manager`), restarted after a crash and started with the machine (`loginctl enable-linger`).
  - The container keeps the user's UID (`UserNS=keep-id`); no SELinux relabelling of the mounted folders; paths with spaces are accepted.
  - `app.env` is read as is: the database password can contain any character (apostrophe included). Database on the host machine: `host.containers.internal`.
  - `Dockerfile` becomes `Containerfile` (`podman build --format docker`), `.dockerignore` becomes `.containerignore`, `docker-compose.yml` disappears. `doc/linux-docker.md` becomes `doc/installation/linux-podman.md`.
  - A previous Docker installation is stopped and replaced, its data and settings are carried over.
- **Equipment doll.** An item smaller than its slot keeps its inventory size, centred: a 1 × 3 or 1 × 4 weapon, or a 2 × 2 shield, is no longer stretched into the 2 × 4 hand slot.

## 0.11

- **Saves backup.**
  - New **Backups** tab: the whole saves folder (archive folders included, hidden folders such as `.git` excluded) is copied to `<backup folder>/YYYYMMDD`. If the day's folder already exists, only new or modified files are copied; nothing is ever deleted.
  - Configurable triggers: at application startup, during the game (at launch, every N minutes, at close), every day at a fixed time (22:00 by default, 24-hour selection), and a **Back up now** button.
  - History in the database (`backup_run` table): trigger, dated folder, files copied (expandable list) and their size, up-to-date files, failures, duration.
  - Under WSL, a Windows path (`F:\Sauvegardes`) is accepted and read as `/mnt/f/Sauvegardes`.
- **Scans tab.** Setting for the automatic scan interval and, now, for continuous scanning during the game (moved out of ⚙ Settings). Expandable scan history: saves re-read or taken from the cache, full rewrite, each character or stash added, modified, removed or unreadable (with the error).
- **Paginated histories** (backups and scans): 20 rows per page, 50 or 100 as an option.
- **Database.** The full rewrite no longer happens on every recompilation or restart, only when the folder, the language or the application version changes: a scan only rewrites the modified files.
- **Characters.** Class portraits taken from the game, on the cards and at the top left of the sheet; the character name takes the colour of its class.
- **Installers.**
  - The Windows setup and `install.sh` keep the settings made in the interface (backups…) on a reinstall; `settings.json` is written in ASCII, one key per line.
  - Docker: backup folder mounted on `/backups`, machine time zone (`TZ`) for the time of the daily backup; `uninstall.sh` never deletes the backups.

## 0.10

- **Windows setup (service).**
  - `D2RSaveManager-setup-<version>.exe` installs the application as a Windows service, under the system account, with automatic start and restart after a crash. Java is embedded (reduced by jlink), and the front end is served by the backend on a single port.
  - The setup asks for the installation folder, the saves folder and the port, the languages, the scans and the mule pattern, and the database (H2 with its path and the console, or PostgreSQL, MySQL / MariaDB, SQL Server).
  - It accepts a silent installation with parameters and reuses the values of a previous installation. It adds a shortcut to the application and an uninstall shortcut in the Start menu.
  - Uninstalling removes the service and asks whether to keep the data.
  - It is built under WSL by `installer/windows/build.sh` (Inno Setup 6, WinSW).
- **Linux installation (Docker).**
  - A Docker image and a `docker-compose.yml` run the application as a service (`restart: unless-stopped`), with the installing user; the port is published only on `127.0.0.1`.
  - `install.sh` asks the same questions as the Windows setup (Steam / Proton saves detected) or can be used without questions. `uninstall.sh` uninstalls.
  - The installation archive is built by `installer/linux/build.sh`.
- **Databases.** The PostgreSQL, MariaDB (also for MySQL) and SQL Server drivers are included in the jar.

## 0.9

- **Finding room on the mules.**
  - In the character list, the **Room for** selector offers sizes 1×1 to 2×4, each with its shape drawn cell by cell.
  - It keeps only the mules where an item of that size still fits, from the roomiest to the least roomy.
  - Each card shows a green badge, with the shape and the number of slots ("11 free slots"), computed as in the mule's free-space banner.
  - The selector is a home-made component (`SizeSelect`), keyboard-operable.

## 0.8

- **Images of rings, amulets and jewels.**
  - Each copy takes the image the game gave it (variant read from the save): 5 images for rings, 3 for amulets, 6 for jewels. The images are in `frontend/src/assets/jewelry/`.
  - The order of the images is checked against game screenshots.
- **Own images of uniques and set items.**
  - 147 uniques and 3 set items have in the game an image different from that of their base: they now have it too (105 images in `frontend/src/assets/uniques/`). This is the case, for example, of Buriza-Do Kyanon, Lidless Wall, Azurewrath and the Colossal Jewels.
  - The Amulet of the Viper, the Hellforge Hammer and the Staff of Kings also have their image.
- **State icons.**
  - They now apply to jewels (colossal ones included), rings and amulets, not only charms.
  - New icons, each with its value: min damage, enhanced damage, attack speed, spell speed, mana per kill, life steal, mana steal.
  - The max damage icon has an up arrow, the min damage icon a down arrow.
  - When they do not fit on one line, the icons wrap instead of being cut off.

## 0.7

- **Real item images.**
  - Weapons, armour, shields, helms, gloves, boots, belts, class items, potions, tomes, scrolls, keys and quest items have their game image, in the lists as in the layouts: 558 item codes, 215 images, in `frontend/src/assets/bases/`. Source: diablo2.io.
  - The images are separate, cached files, not embedded in the JS.
- **Charm images.**
  - Each charm takes one of the three images of its size, the one the game gave it. This image variant is read from the save. The order is checked against a game screenshot for the small and grand charms.
  - Unique charms have their own image, including the Latent and Renewed versions of the Sunder Charms.
  - New `graphic` field in an item's description, and new `raw_graphic` column in the `item` table.
- **Item lists.** The icon of a tall item follows its height in the inventory (16 px per cell), and the row grows with it.
- **Item sheet.**
  - The item image is shown above its name, scaled to its inventory size.
  - The sheet labels ("Socketed", "Required Level"…) follow the item language, not the interface language.
- **Charms.** New icon for magic find: a blue star followed by the percentage.
- **Mule free space.** When a size is hovered or focused in the free-space banner, the slots where it fits are highlighted in the layout's inventory and personal stash, in dark green with a dotted outline.
- **Versions.** Tags go from `1.1`–`1.6` to `0.1`–`0.6`. The `1.0` tag is deleted.
- **Documentation.** CLAUDE.md requires updating the documentation at the end of every task.

## 0.6

- **Mercenary.** In the layout of a played character, a **Mercenary** doll shows the mercenary's equipment (weapon, head, body, left hand), clickable like the rest. It appears as soon as the character has a mercenary, even without equipment, never for a mule. New `hasMercenary` field in the character sheet. The equipment doll became a reusable component (`EquipmentDoll`).
- **Mules.**
  - The "Equipment" group of the list is collapsed by default.
  - The state of the groups is remembered separately for mules.
  - In the free-space banner, each item size (1×1 to 2×4) is drawn cell by cell.
- **H2 console.** It is also reachable through the front end (http://localhost:5173/h2-console/), which makes it reachable from a Windows browser when the application runs under WSL.

## 0.5

- **Complete database.** Everything read from the saves is stored in the database and updated at each scan, file by file: only new or modified files are rewritten, and files that have disappeared are removed.
  - New tables: `save_file` (files read and their signature), `stash_tab` (shared stash tabs, empty ones and the chronicle included) and `item_stat` (raw stats of each item).
  - `item` contains all the items (potions, empty stacks and socketed items included, `listed` column) and their raw reading: affixes, durability, flags, etc.
  - `scan_run` gives the files rewritten and removed, the item language and the application version.
- **Fast startup.** A disk cache of the parsed saves (`parse-cache.bin`) avoids re-reading everything at launch: only the saves modified since last time are re-read.
- **Continuous scanning during a game.** When `D2R.exe` is running, the saves are watched every 2 s (`D2R_LIVE_SCAN_SECONDS`) and a save written by the game is picked up immediately. Each character or stash re-read is logged.
- **Character sheet.**
  - For a mule, the free-space banner takes the full width. Below it, two columns: on the left the layout then the list, on the right the sheet of the selected item, which starts level with the layout.
  - A mule's layout does not show the equipment. The panels wrap if there is not enough room.
- **Shared stashes.**
  - **Layout** block with the tabs as 10 × 10 grids: all the tabs or the chosen tab.
  - With a specific tab, two columns, and the item sheet starts level with the grid.
  - Changing tab deselects the item.
- **Charm icons.**
  - Grand charm skill: the class icon instead of the class in brackets.
  - New icons with their value: resistances (fire, cold, lightning, poison, all), max damage, life, mana, run speed, poison damage, hit recovery, gold found.
- **Search.** With the Charms type, Small / Large / Grand Charm sub-filters (`code` parameter, `codes` facets).

## 0.4

- **Character sheet.**
  - It takes the full available width; the character list then goes to a single column.
  - At the top of the sheet, a collapsible **Layout** block shows the exact layout of the game: equipment doll with I / II toggle for the weapon sets, inventory (10 × 4) and personal stash (10 × 10). Each item is drawn at its real size and position, and a click selects it.
  - Equipped items now return their slot number in `x`.
- **Mules.**
  - **Mule** badge on the card and in the sheet.
  - Free-space banner: free cells out of 140, split between the inventory and the personal stash, and number of items that can be stored by size (1×1 to 2×4).
  - Potions, never listed, still count as occupied cells and appear hatched. New `hiddenCells` field in `GET /api/character`.
- **Unique items.** Under a unique's description, a box lists all its copies and their owners. New `GET /api/unique?id=` route.
- **Grouping.** Runewords are grouped like uniques and set items. The banners no longer show statistics.
- **Icons.**
  - Item type icon wherever items are listed, with distinct icons for small, large and grand charms.
  - State icons extensible by rules: ethereal, number of sockets, "+1 to …" skill of grand charms.
- **Size in the inventory.** It is shown below each item's sheet.
- **Links to stashes.** "Shared stash · Tab N" is clickable and opens the right tab, with the item selected.
- **Separate languages.** The interface language (`language`) and the item language (`itemLanguage`, which is also used for search) are set separately. By default, the interface is in French and the items in English. New `D2R_ITEM_LANGUAGE` variable.
- **Documentation.**
  - `CLAUDE.md`: instructions for Claude Code.
  - `llm.md`: index of the technical documentation.
  - `doc/`: one file per subject (architecture, data model, API, business rules, front end, database, configuration, development).

## 0.3

- **Mules.** In "Active characters", characters are split into two sections, **Played characters** and **Mules**.
  - A mule is recognised by its name with a case-insensitive regular expression: `^(Mule|Toto)` by default.
  - The pattern is set in ⚙ Settings → *Mule pattern* or with `D2R_MULE_REGEX`. It is validated before being saved, and an empty pattern disables the separation.
- **Left menu.** Under "Active characters": **Played characters**, **Mules** (with their number) and **Shared stash** (formerly "Stash").
  - Dropping an archived character on Played characters or Mules puts it back in the game.
  - A click anywhere on "Active characters" collapses or expands these sub-entries, and this choice is remembered.
- **Set items.** Under a set item's description, a box lists all the items of the set, the number owned and, for each, the characters or stashes that have it, with the location. New `GET /api/set?key=` route.
- **Grouped results.** In the Items tab, the copies of the same unique or the same set item form a single banner ("×N copies"), which expands on a click. The grouping is done server-side: `/api/items` returns `entries`, `total` and `entryTotal`.
- **Clickable names.** A character name, in the Items tab or the set box, opens its sheet in Characters, archived ones included. A shared stash name opens the stash.
- **Runewords.** The rune icons are shown below the name, in socket order. Socketed items are now sorted by socket.
- **Character detail.** The slots collapse on a click on their title. The belt is collapsed by default, and everything expands during a search.
- **Potions.** They are no longer listed anywhere: detail, stashes, search and item counts.
- **Rune icons.** They are converted to PNG with a transparent background.

## 0.2

- **Shared stashes in "Characters".** A "Stash" entry, under "Active characters", lists all the shared stashes (`.d2i`), active and archived.
  - A click opens the stash contents in the detail panel: one chip per tab with its item count, a search and the tooltip of each item.
  - All the tabs are shown, even empty ones, and the normal tabs are numbered as in the game (the chronicle and the materials tab no longer shift the numbering).
- **Runes, Gems and Materials tabs.** The materials tab of the modern stash (Reign of the Warlock) is read (one stack per item type) and presented in three tabs, with the icon, the quantity of each type and the totals.
  - Runes sorted from El to Zod.
  - Gems grouped by subcategory (amethyst, topaz, sapphire, emerald, ruby, diamond, skull), then sorted by quality.
  - Materials grouped by subcategory: keys, organs, essences and token, Worldstone shards, Colossal statues, potions.
  - These rows are not clickable. Empty stacks are ignored.
- **Item icons.** 91 rune, gem and material icons are built into the project (`frontend/src/assets/items/`, sources in its `README.md`).
- **API.** `/api/stashes` gives for each stash the number of normal tabs (`normalTabs`) and the presence of the materials tab (`materialsTab`). `tabCount` now counts the tabs shown.
- **Startup.** `start.sh` launches a copy of the jar (`.run/`): recompiling while the application is running no longer causes an error on shutdown.

## 0.1

- **Database.** Each scan is saved through Spring Data JPA, in an embedded H2 database by default (`~/.d2r-save-manager/db/d2r.mv.db`).
  - Tables: `scan_run`, `save_character`, `shared_stash` and `item`.
  - The data is only rewritten if the saves, the folder or the language have changed, and this replacement is done in a single transaction.
  - Any JDBC database can replace H2 (`D2R_DB_URL`, `D2R_DB_USER`, `D2R_DB_PASSWORD`).
  - An H2 console is available as an option (`D2R_H2_CONSOLE=true`).
- **Scheduled scan.** The saves are scanned at startup, then every 10 minutes.
  - The interval is set in ⚙ Settings, from 0 to 1,440 minutes (0 = disabled), and applies without a restart. It can also be set by `D2R_SCAN_INTERVAL`.
  - The scan no longer restarts on every request. It happens at startup, at the chosen interval, on ⟳, and after a move or a settings change.
  - New `GET /api/scans` route (scan history). `/api/status` now gives the last and next scan, shown on hovering ⟳.
- **Class filter.** An "all classes" or "a single class" selector shows the number of characters of each class. Sorting by class is removed and the text filter now applies to the name only.
- **Class icons.** Eight stylised heads in SVG, drawn for the project, are built into the build (`frontend/src/assets/classes/`). Each can be replaced by a file of the same name.

## First version (untagged)

First version:
- list and detail of the characters;
- archiving by drag and drop, with its safeguards;
- full-text index and search of all the items;
- reading of `.d2s` v97 to v105 and `.d2i`;
- interface in English (default) or French;
- launch in a single command.
