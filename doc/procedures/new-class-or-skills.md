# Adding a character class, skills or skill trees

[← Index](../../llm.md)

Manual procedure for a patch or an expansion of Diablo II: Resurrected that adds a **character class** (a ninth one after the Warlock of *Reign of the Warlock*), **skills** to an existing class, a **skill tree** (a fourth tree, or a tree that changes place), class-specific item types ("(X Only)" items, class skill properties) or a **mercenary type**. Symptoms today: the save of a character of the new class is read, but its card shows a "?" abbreviation instead of a portrait, its name is gold, its class is named "?", its Skills tab shows three empty trees titled "?" and its statistics ignore its vitality and energy rates; a new skill of an existing class is missing from its tree; an item giving "+N to <new class> Skill Levels" may stop the scan (see [What happens today](#what-happens-today-with-an-unknown-class-skill-or-mercenary)). For the general steps of a patch (spot the problem, work on a copy, get the tables from their sources), follow [game-data-update.md](game-data-update.md) first; this file only covers what is specific to classes and skills.

When the patch also changes the save layout (a new header field, a longer skills section with a new marker), see [new-save-format.md](new-save-format.md); a new class-specific base or item family is [new-item-type.md](new-item-type.md); a new interface or game language is [new-language.md](new-language.md).

## Where a class and its skills live

| Data | Source | Read by |
|---|---|---|
| Class identifier (0 Amazon … 7 Warlock) | byte of the character section of the `.d2s` header | `backend/crates/d2r-save/src/character.rs`, `read_character_section` (`character.class_id = reader.read_u8()?`) |
| Points invested in each skill | skills section (`if` marker, `0x6669`) of the `.d2s`: one byte per skill of the class, their number given by a header byte (`skill_count`, 30 in the game) | `character.rs`, `read_skills`; `Character.skills: [u8; CLASS_SKILL_COUNT]` (30) |
| Base attributes, unused points, life / mana / stamina | `gf` stats section of the `.d2s`, widths from `itemstatcost.txt` of the codec | `character.rs`, `read_stats` |
| Class codes (`ama` … `war`) | hard-coded, order of the identifiers | `backend/crates/d2r-core/src/skills_and_classes.rs`, `CLASS_CODES` |
| Class name | `ui.json` of the strings (`Amazon` … `Warlock`) | `skills_and_classes.rs`, `CLASS_KEYS`, `class_name` |
| Tree names | `skills.json` of the strings (`SkillCategoryAm1` …) | `skills_and_classes.rs`, `TREE_KEYS`, `tree_name` |
| Skills: id, class, required level, prerequisites, element | `backend/crates/d2r-core/donnees/excel/skills.txt` (`skill`, `*Id`, `charclass`, `skilldesc`, `reqlevel`, `reqskill1`–`3`, `EType`) | `skills_and_classes.rs`, `parse_skills` |
| Place of a skill in its tree, its name key | `donnees/excel/skilldesc.txt` (`SkillPage`, `SkillRow`, `SkillColumn`, `str name`) | `parse_skills` → `SkillTreeCell` |
| Class rates and modifier keys | `donnees/excel/charstats.txt` (`StrAllSkills`, `StrSkillTab1`–`3`, `StrClassOnly`, `LifePerVitality`, `StaminaPerVitality`, `ManaPerMagic`) | `parse_classes` → `ClassDef`; the `Expansion` separator row is skipped |
| Class skill properties of items (`ama` … `war` codes) | `donnees/excel/properties.txt` (function 21, `val1` = class id, stat `item_addclassskills`) | `backend/crates/d2r-core/src/properties.rs` |
| Class-only item types | `backend/crates/d2r-save/donnees/codec/105/itemtypes.txt`, column `Class` (`amaz` → `ama`, `grim` → `war`…) | `backend/crates/d2r-core/src/placement/equipment.rs`, `EquipmentTypes::class_id`, `required_class_id` |
| Width of the class parameter of item stats | `codec/105/itemstatcost.txt`, `Save Param Bits` (3 for `item_addclassskills`, stat 83: at most 8 classes; 16 for `item_addskill_tab`, 188; 9 for `item_singleskill` / `item_nonclassskill`, 107 / 97: skill ids up to 511) | `backend/crates/d2r-save/src/item.rs` through `CodecTables` |
| Mercenary types | `donnees/excel/hireling.txt` (`Id`, `Class` = monster class, `equivalentcharclass`, `Version` 100) and names in `mercenaries.json` | `backend/crates/d2r-core/src/mercenaries.rs` |
| Class portrait, colour, abbreviation | `frontend/src/classIcons.ts`, `frontend/src/assets/classes/<class>.webp` | `CharacterCard.vue`, `CharacterDetail.vue`, `itemBadges.ts` |
| Skill icons | `frontend/src/assets/skills/<key>.png` | `frontend/src/skillIcons.ts` |
| Class name in the Skills summary | `frontend/src/components/SkillsSummary.vue` (`CLASSES`) and i18n keys `skills.class.<name>` | `SkillsSummary.vue`, `bonusText` |

The order of the classes is the same everywhere: identifier in the save = index in `CLASS_CODES` = index in `CLASS_KEYS` / `TREE_KEYS` = row of `charstats.txt` without `Expansion` = `val1` of the class property of `properties.txt` = index in `CLASS_ABBR`, `CLASS_COLOR`, `CLASS_FILES`, `CLASS_NAMES` (front) and `CLASSES` (`SkillsSummary.vue`). A new class is always appended at the end.

## Impact by layer

### Backend internal

| Crate | What changes | Files |
|---|---|---|
| `d2r-save` | Nothing for a class (the identifier is a byte, any value is kept). For a class with **more than 30 skills**: `CLASS_SKILL_COUNT`. Codec tables when the patch widens the class parameter of stat 83 or adds stats | `src/character.rs`, `donnees/codec/105/itemstatcost.txt`, `itemtypes.txt` |
| `d2r-core` | Class arrays, game tables, tree mapping, description of class modifiers, class-specific hand rules, mercenary kinds | `src/skills_and_classes.rs`, `donnees/excel/*.txt`, `donnees/strings/*.json`, `src/describe/stat.rs`, `src/placement/equipment.rs`, `src/mercenaries.rs`, `src/statistics/skills.rs` |
| `d2r-app` | Nothing for a new class or new skills of a 3-tree class (the DTOs carry the identifier, names and lists built by `d2r-core`). A **fourth tree** needs `SkillTrees::new` (`(1..=3)`). A new mercenary kind may need a text | `src/models/skills.rs`, `d2r-core/translations/en.json` / `fr.json` |
| `d2r-infra`, `d2r-http`, `d2r-server` | Nothing | — |

### Front / back interface

- `CharacterInfo.classId` is an `int32` from -1 to 255 in the contract (`doc/technical/openapi.yaml`, schema `CharacterInfo`), `className` a string: a new class value needs **no contract change**.
- `SkillTrees.trees` is an array: a fourth tree needs no schema change either, only new golden responses.
- New golden files only if a reference save of the new class is added (with the user's approval) or if the tables change the output of existing saves (`describe/stats/*.json` gets the new class texts when you add cases; see [Contract and golden files](#contract-and-golden-files)).

### Front internal

| Element | File | What to add |
|---|---|---|
| Abbreviation (en / fr) | `frontend/src/classIcons.ts`, `CLASS_ABBR` | one entry per language |
| Colour | `classIcons.ts`, `CLASS_COLOR` (also the doc comment listing the tints) | one hex colour, distinct from the eight others |
| Portrait | `classIcons.ts`, `CLASS_FILES`; image `frontend/src/assets/classes/<name>.webp`; `assets/classes/README.md` | file name and image |
| Name recognition (grand charm badge) | `classIcons.ts`, `CLASS_NAMES` | the start of the English and French names, without accents |
| Summary of the Skills tab | `frontend/src/components/SkillsSummary.vue`, `CLASSES` | the key suffix |
| i18n | `frontend/src/locales/en.ts`, `fr.ts`: `skills.class.<name>` | the class name in both languages |
| Skill icons | `frontend/src/assets/skills/<key>.png` and its `README.md` | one image per new skill |
| Skill tree layout (only for a 4th tree or a 7th row / 4th column) | `frontend/src/components/SkillTreesPanel.vue` (`WIDTH = 3 * COLUMN`, `HEIGHT = 6 * ROW`) | the grid size |

## What happens today with an unknown class, skill or mercenary

Found by reading the code (not by a run).

**Backend**

| Case | Code | Result |
|---|---|---|
| Class identifier 8 or more in a save | `character.rs:330` keeps any byte | The save is read normally; nothing refuses it |
| Class name | `skills_and_classes.rs:50` `class_name`: `CLASS_KEYS.get(..)` → `"?"` | `CharacterInfo.className` is `"?"`, also in the "Reserved for the ? class." texts of the move (`d2r-app/src/models/item_move.rs:234`) and in the searched text of its items (`owner_class`, `d2r-app/src/scan/search_index.rs:136`) |
| Tree names | `skills_and_classes.rs:59` `tree_name` → `"?"` | |
| Skills of the class | `class_skill_ids` (`skills_and_classes.rs:206`) filters `skills.txt` on `charclass`; a code missing from `CLASS_CODES` gives the skill class `-1` (`parse_skills`, line 279) | Empty list: `SkillTrees::new` (`d2r-app/src/models/skills.rs:180`) still builds **three trees named "?" with no skill**; the points invested are ignored; `bonuses` keeps only `allSkills` (other kinds need the class or its skills) |
| Vitality / energy rates | `statistics.rs:281`, `class.map_or(Rates::default(), …)` | Life, mana and stamina with items get nothing from the vitality and energy of the items (test `a_class_unknown_to_the_game_gets_nothing_from_vitality_and_energy`) |
| Hands rules | `equipment.rs:523` `class_code` → `None` | Two weapons refused (`TwoWeaponsNotAllowed`), a `1or2handed` sword takes both hands |
| Class-only item type of the new class (code unknown to `CLASS_CODES`) | `equipment.rs:618` `EquipmentTypes::class_id` → `None` | The item is treated as usable by every class: no "(X Only)" line on its card (`DescribedItem.requiredClass` null), no class warning in the move, and its stats count for every character |
| `item_addclassskills` (stat 83, "+N to <class> Skill Levels") whose parameter is a class missing from `charstats.txt` | `describe/stat.rs:63-67`: `.class_def(layer).expect("class of the parameter")` | **Panic**. Today the parameter is 3 bits wide (`Save Param Bits` of stat 83), so it is always 0–7 and the 8 classes exist; with a ninth class the game must widen it, and an updated codec without the new `charstats.txt` row would panic while describing that item. Nothing around the describer catches a panic (no `catch_unwind` in the scan): the scan of that save fails. Not checked by a run |
| `item_addskill_tab` (188) of an unknown class or tab | `stat.rs:103` `skill_tab_text` → `None` | The property has no line on the card (golden `describe/stats`: layers 3, 11, 19… give `lines: []`) |
| `item_singleskill` (107) of an unknown skill | `stat.rs:112` `class_skill_text`, `stat.rs:130` `skill_name` | "+N to #512" without "(X Only)" |
| Unknown skill elsewhere (`skill_name` of `skills_and_classes.rs:227`, `skill_icon` line 235) | | Named `"?"`, empty icon key: the front shows the name instead of an icon |
| Class with **more than 30 skills** | `character.rs:394-403` reads `min(skill_count, 30)` bytes and skips the rest; `statistics/skills.rs:129` zips the tree with the 30 points | The skills after the 30th (by identifier) are **silently missing** from the tree and from the levels |
| A skill whose `SkillPage` is 4 | `models/skills.rs:180` builds pages 1 to 3 only | The skill is missing from the Skills tab (its level is still computed) |
| A tab parameter of a class `c` and tab `t` | `statistics/skills.rs:132` and `247`: tab = `8 × class + page − 1` | Correct for any class while a class has at most 8 tabs |
| Skill identifier above 511 | `itemstatcost.txt` `Save Param Bits` 9 for stats 97 and 107 | Cannot be saved in an item by the game with these widths: a codec change, see [new-save-format.md](new-save-format.md) |
| New mercenary type: unknown `Class` in `hireling.txt` | `mercenaries.rs:370` `kind` → `None`, the row is skipped (`Mercenaries::parse`, `mercenaries.rs:154`) | `Mercenaries::mercenary` → `None`: no identity (`CharacterDetail.mercenary` null), no mercenary statistics, and the move refuses to equip it (`EquipRefusal::UnknownMercenary`, `equipment.rs:339`). An `equivalentcharclass` missing from `CLASS_CODES` gives `class_id: None` (`mercenaries.rs:393`): every class-only item refused (`ClassRestricted`) |
| New game version byte (4 or more) | `d2r-core/src/scan_labels.rs:153` `game_version_label` → `""` | No label; on saves before 104 a value outside 1–3 is replaced by 1 or 2 (`character.rs`, end of `read_character_section`) |

**Front end**

| Case | Code | Result |
|---|---|---|
| Portrait | `CharacterCard.vue:44`, `CharacterDetail.vue:346`: `CLASS_IMAGE[classId]` undefined | Falls back to the abbreviation block: `CLASS_ABBR[lang][classId] ?? '?'` → **"?"** |
| Colour | `classIcons.ts:20` `classColor` → `var(--gold)`; `CLASS_COLOR[classId]` (portrait border / abbreviation colour) → `undefined`, no inline colour | Name in gold, "?" in the default text colour |
| Class filter of the Characters list | `CharactersView.vue:154`, built from `classId` / `className` of the characters | An entry "?" with its count; works |
| Skills summary | `SkillsSummary.vue:33`, `CLASSES[classId]` undefined | "+N to class skills" (`skills.bonus.anyClassSkills`) instead of the class name |
| Grand charm badge "+1 to … Skills (X Only)" | `itemBadges.ts:71` `classIndexFromName` → -1 | No class icon, the class stays in the text |
| Skill icon | `skillIcons.ts:12` → `undefined` | The skill name is written instead (`SkillTreesPanel.vue:150`, `SkillDetails.vue:84`) |
| Prerequisite in another tree | `SkillTreesPanel.vue`, `arrows`: `tree.skills.find(...)!` | `from` undefined → **TypeError** when the tree renders. The game has none today; the backend (`parse_skills`) does not filter `requires` to the same tree |
| Skill at row 7 or column 4 | `SkillTreesPanel.vue`, `WIDTH = 3 * COLUMN`, `HEIGHT = 6 * ROW` | Drawn outside the grid of its tree |

## Step by step

The project is in strict TDD: each step starts with a failing test, then the minimal code, then a refactor; tests run through the runners (`rust-test-runner`, `frontend-test-runner`), never by hand in the main session. Work on a `feature/<short-name>` branch. Coverage stays at 100% lines and branches.

### 1. Get the data and a save

1. From the sources of [game-data-update.md](game-data-update.md#sources-of-the-game-tables), get for the game version of the patch: `skills.txt`, `skilldesc.txt`, `charstats.txt`, `properties.txt`, `hireling.txt` (if mercenaries changed), `itemtypes.txt` and `itemstatcost.txt` of the codec, and the strings `skills.json`, `ui.json`, `item-modifiers.json`, `mercenaries.json`.
2. Note for the new class: its row in `charstats.txt` (after `Warlock`), its code (`charclass` of `skills.txt`, three letters), its `StrAllSkills`, `StrSkillTab1`–`3`, `StrClassOnly` keys, the keys of its name (`ui.json`) and of its trees (`SkillCategory<Xx><n>` of `skills.json`), its skill identifiers, and whether `Save Param Bits` of `item_addclassskills` (stat 83) went from 3 to more.
3. Make a save of the new class with the game (ideally with points in each tree and an item with "+N to <class> Skill Levels" and "+N to <tree> Skills"). It goes into `backend/testdata/saves/` only with the user's approval; otherwise tests build their input in memory.

### 2. Game tables (`d2r-core`, `d2r-save`)

Replace, keeping the format (these `.txt` files are whole game files: copy them as they are, tab-separated, CRLF; the strings keep only `id`, `Key`, `enUS`, `frFR`; compare first and report the differences to the user, see [game-data-update.md](game-data-update.md#comparing-a-new-table-with-the-embedded-one) and [Converting the source data](game-data-update.md#converting-the-source-data)):

- `backend/crates/d2r-core/donnees/excel/skills.txt`, `skilldesc.txt`, `charstats.txt`, `properties.txt` (the new class property, e.g. `xyz  8  21  item_addclassskills`), `hireling.txt` if needed;
- `backend/crates/d2r-core/donnees/strings/skills.json`, `ui.json`, `item-modifiers.json` (the `StrAllSkills` / `StrSkillTab*` / `StrClassOnly` keys must be there: `StringTable::get` returns the **key itself** when it is missing, `string_table.rs:109`, so a missing string shows as `StrSklTabItem25` on the card);
- `backend/crates/d2r-save/donnees/codec/105/itemtypes.txt` and `itemstatcost.txt` (class-only types, wider parameters).

Tests first: `classes_of_the_game` in `skills_and_classes.rs` (extend `(-1..=8)` to the new bound and assert the `ClassDef` of the new class: its keys and rates), and a test of `properties.rs` for the new class property (layer = its id).

### 3. Class arrays (`d2r-core/src/skills_and_classes.rs`)

Append the class to the three arrays, sizes included:

```rust
pub(crate) const CLASS_CODES: [&str; 9] = ["ama", "sor", "nec", "pal", "bar", "dru", "ass", "war", "xyz"];
const CLASS_KEYS: [&str; 9] = [/* … */ "Warlock", "<key of the name in ui.json>"];
const TREE_KEYS: [[&str; 3]; 9] = [
    // …
    ["SkillCategoryWa1", "SkillCategoryWa2", "SkillCategoryWa3"],
    ["SkillCategoryXy?", "SkillCategoryXy?", "SkillCategoryXy?"],
];
```

`TREE_KEYS` maps the pages (`SkillPage` 1 to 3) to the string keys, and the order is **not** the same for every class: the seven classes of D2 use `SkillCategory<Cl>(4 − p)`, the Warlock `SkillCategoryWa<p>` (`business-rules.md`, "Skills"). Find the right order for the new class from its skills: page `p` must be the tree whose tab title names the skills that `skilldesc.txt` puts on that page, and the same tree that `StrSkillTab<p>` of `charstats.txt` names (both are checked by `the_tab_of_a_tab_bonus_is_the_tree_of_its_page_for_every_class` in `statistics/skills.rs`, see step 5).

Tests first, in the `tests` module of `skills_and_classes.rs`:

- `a_class_is_named_by_the_strings_of_the_game_and_an_unknown_class_by_a_question_mark`: the new id gives its name in `En` and `Fr`, the next id `"?"`;
- `the_trees_of_a_class_are_named_in_the_order_of_their_pages_by_the_strings_of_the_game`: the three tree names of the new class; move the "unknown class" assertion to the next id;
- `the_skills_of_a_class_in_the_order_of_the_save_are_sorted_by_identifier` and a game-table test: `class_skill_ids(<new id>)` has the expected count and range.

Every other place that reads `CLASS_CODES` follows automatically: `parse_skills` (class of a skill), `equipment.rs` `class_code` / `EquipmentTypes::class_id` (class-only types), `mercenaries.rs` `class_id` (equivalent class).

### 4. Description of class modifiers (`d2r-core/src/describe/stat.rs`)

- Function 13 (`item_addclassskills`): the comment "the parameter (3 bits) always names one of the 8 classes" and the `expect` hold only while every class reachable by the parameter has a `charstats.txt` row. With the new row they still hold; update the comment to the new count. If you prefer the item not to be able to stop a scan, return `None` instead of `expect` (a behaviour change: ask the user, then test it).
- Functions 14 (`skill_tab_text`) and 27 (`class_skill_text`) need nothing: they read `class_def`.
- Tests first: the golden `backend/testdata/golden/describe/stats/en.json` and `fr.json` hold the cases of stat 83 (layers 0 to 7) and stat 188 (layers `8 × class + tab`). Add by hand the cases of the new class (stat 83 layer 8 value 7; stat 188 layers 64, 65, 66 and 67 for a ninth class), then regenerate (see [Contract and golden files](#contract-and-golden-files)): the update mode writes their `lines`; check them against the game ("+7 to <Class> Skill Levels", "+7 to <Tree> Skills (<Class> Only)").

### 5. Skills of the character (`d2r-save`, `d2r-core/src/statistics/skills.rs`)

- New skills of an existing class: if the class still has 30 skills, nothing but the tables. If it has more, raise `CLASS_SKILL_COUNT` in `backend/crates/d2r-save/src/character.rs` (it sizes `Character.skills`, and `read_skills` keeps that many bytes); the rustdoc of `Character.skills`, of `CLASS_SKILL_COUNT` and of `read_skills` says "30": update them. Tests first, in `character.rs` `tests`: `reads_the_points_invested_in_each_skill_of_the_class` and `keeps_the_skills_of_the_class_and_skips_the_bytes_beyond_them` with the new count (the test builder writes `skills.len()` as the header count). If classes get **different** counts, `Character.skills` must become a `Vec<u8>` of `skill_count` bytes: a model change that also touches `golden/parse/` and every test that builds a `Character`.
- `character_skills` (`statistics/skills.rs:117`) zips the class tree with `character.skills` in identifier order: the bytes of the save follow the skills sorted by `*Id` (`business-rules.md`, "Order of the skills in a save"). Check this order with the new save (the points of a known skill at the right place).
- Tab of a tree: `8 × class + page − 1` (lines 132 and 247): valid for the new class. Tests first: in `backend/crates/d2r-core/tests/skill_levels_reference_saves.rs` (or the `tests` module of `statistics/skills.rs` with an in-memory character), a character of the new class with points in one skill of each tree and items with stat 83 (layer = new id), 188 (each tab) and 107 (one of its skills): each raises the expected skills. The test `the_tab_of_a_tab_bonus_is_the_tree_of_its_page_for_every_class` (`statistics/skills.rs`) checks, for every class and tab listed in its `TABS` table, that the game's text of the bonus names the tree `tree_name` gives page `tab + 1` and that the skills of that page are the ones raised: add the three rows of the new class (class id, tab, text, tree name, first skill id of the tree). This is the test that validates the `TREE_KEYS` order.

### 6. Class-specific items and rules (`d2r-core/src/placement/equipment.rs`)

- Class-only item types come from the `Class` column of `itemtypes.txt` (codec): nothing to code once the code is in `CLASS_CODES`. Tests first: in `equipment.rs` `tests`, an item of the new class type gives `EquipWarning::Class { required_class_id: <new id> }` for another class and no warning for the new class; `required_class_id("<type>")` gives the new id. The description gets `requiredClass` automatically (`describe/described_item.rs:154`).
- Hand rules: `check_hands` and `in_both_hands` (`equipment.rs:482-515`) name the barbarian (two weapons, `1or2handed` swords in one hand) and the assassin (two claws). If the new class has such a rule (from the game: try it), add a constant next to `BARBARIAN` / `ASSASSIN` and a case in `check_hands`, with its test and a line in `business-rules.md`.
- Magic class items roll their skills as ordinary stats (`StaffMods` of `itemtypes.txt`): nothing to do.

### 7. Character statistics (`d2r-core/src/statistics.rs`)

Nothing to code: `character_base` reads `LifePerVitality`, `StaminaPerVitality`, `ManaPerMagic` of the class through `class_def`. Test first: in `statistics.rs` `tests`, a character of the new class with vitality and energy from an item gets the rates of its `charstats.txt` row (model: the assassin test near `a_class_unknown_to_the_game_gets_nothing_from_vitality_and_energy`, whose "unknown" id must move past the new class; it uses `class_id: 9`, still unknown with nine classes, `class_id: 8` would not be).

### 8. A fourth tree, or a bigger grid (only if the game does it)

- `d2r-core`: `TREE_KEYS` becomes `[[&str; 4]; N]` (or a per-class slice); `ClassDef.skill_tabs` and `parse_classes` read `StrSkillTab4`; `SkillTreeCell.page` doc ("1 to 3").
- `d2r-app/src/models/skills.rs`: `SkillTrees::new` builds `(1..=3)` pages (line 180): take the number of pages of the class instead. Doc comments of `SkillTrees.trees`, `SkillTree`, `SkillCell.row` / `column` ("1 to 6", "1 to 3").
- `statistics/skills.rs`: `SkillBonusKind::Tree { page }`, `u8::try_from(stat.layer - 8 * class_id)` filtered to 0..=2: widen.
- Front: `SkillTreesPanel.vue` (`WIDTH`, `HEIGHT`, `.trees` layout and its CSS), `SkillsSummary.vue` (one line per tree already comes from the data), `ui-design.md`.
- Tests: `models/skills.rs` `tests` (`trees_of`), `SkillTreesPanel.test.ts`, `SkillsSummary.test.ts`; golden API responses of a character of that class.

### 9. Mercenary types (`d2r-core/src/mercenaries.rs`, `placement/equipment.rs`)

Only if the patch adds a mercenary whose monster class (`Class` of `hireling.txt`) is new:

1. `MercenaryKind`: a new variant; `kind()` (`mercenaries.rs:370`): its monster class code(s); `kind_name()`: its name, a string of the game if `ui.json` has it, otherwise a backend text `mercenary.kind.<name>` in `backend/crates/d2r-core/translations/en.json` **and** `fr.json` (sorted keys, same parameters; the four tests of `d2r_core::translations` check it);
2. `equipment.rs`: `mercenary_slots()`, its slots and families, and `MERCENARY_FAMILIES` if it takes a new family;
3. names: `NameFirst` / `NameLast` keys in `donnees/strings/mercenaries.json`;
4. tests first: `mercenaries.rs` `tests` (parse of the new rows, `identity`, `level`, `attributes`), `equipment.rs` `tests` (what it takes on each slot, `MercenaryCannotUse` otherwise), `backend/crates/d2r-core/tests/mercenary_level_reference_saves.rs` if a reference save has one;
5. front: `MercenaryCard.vue` shows `kind` as served; its variant skill icon comes from `assets/skills/` (`skillIcon(variantSkill)`).

### 10. Front end

In order, each with its test first (`frontend/src/**/<module>.test.ts`, Vitest):

1. `frontend/src/classIcons.ts`: append to `CLASS_ABBR.en`, `CLASS_ABBR.fr`, `CLASS_COLOR` (and its comment listing the tints), `CLASS_FILES`, `CLASS_NAMES` (accent-free English and French prefixes; check that no prefix is the start of another class name). Update the header comment ("Index des classes du jeu…"). Tests in `classIcons.test.ts`: the colour of the new id, `classColor(<next id>)` still `var(--gold)` (the test uses `8` as unknown: move it), the list of image files, the abbreviations, `classIndexFromName` in both languages.
2. Portrait: `frontend/src/assets/classes/<name>.webp` (100 × 100, the name of `CLASS_FILES`), and its source in `assets/classes/README.md` (the list of names too).
3. `frontend/src/components/SkillsSummary.vue`, `CLASSES`: append the key; `locales/en.ts` and `locales/fr.ts`: `skills.class.<name>` (en defines the key, fr is typed `Record<Key, string>`: vue-tsc fails without it; the parity test of `i18n.test.ts` checks it again). Test in `SkillsSummary.test.ts`: a `classSkills` bonus of the new class is "+N to <Class> Skills".
4. Skill icons: one image per skill in `frontend/src/assets/skills/`, named by the `icon` key the backend gives (`SkillTreeCell.icon`: the `skill` column of `skills.txt` in lower case, keeping only ASCII letters and digits, `skills_and_classes.rs:329` `icon_key`), square; update the count and the source in `assets/skills/README.md`. Test in `skillIcons.test.ts`: the icon of one new skill exists.
5. Check the Characters list (card portrait and colour, filter by class), the sheet header, the Skills tab and the tooltip of a class-only item ("(<Class> Only)" in the item language, red when the wearer is of another class: `ItemTooltip.vue:76`).

The class name shown in the list and in the sheet comes from the backend (`className`, interface language); the names in the Skills tab follow the item language (`tItem`), as do the tree and skill names served by the backend (`SkillNames` in `languages.items`).

## Contract and golden files

- No contract change for a new class or new skills. If you add a field (a fourth tree count, a new mercenary field), change `doc/technical/openapi.yaml` **and** `backend/testdata/openapi.yaml` the same way, then `cmp doc/technical/openapi.yaml backend/testdata/openapi.yaml`.
- Regenerate the golden files after an intended change of the output (new tables, new cases of `describe/stats`, a new reference save):

  ```bash
  export PATH="/mnt/c/Users/Alexandre/.cargo/bin:$PATH"
  cd backend
  D2R_GOLDEN_UPDATE=1 WSLENV="D2R_GOLDEN_UPDATE/w:$WSLENV" cargo.exe test --workspace --no-fail-fast
  ```

  Run it twice if a read-only test failed before its writer, then review `git diff backend/testdata/golden` line by line: only the new class texts, the new skills and the new save may appear. A new reference save needs its name in the request index (`API_REQUESTS` of `d2r-replay`, a request file holding only its `request`) for `/api/character`, and its `parse/` and `describe/` files are written by the update mode. Details: [backend/testdata/golden/README.md](../../backend/testdata/golden/README.md).
- Updating `skills.txt`, `charstats.txt` or the strings may change existing golden files (a renamed skill, a reworded modifier): each such difference is reported to the user before the commit.

## Checks

1. Through the runners: `cd backend && cargo.exe xtask verify --without-mutants`, then `cd frontend && npm run test:coverage && npm run build`.
2. A server on a **copy** of the saves, never the real ones (see [Running without touching the real saves](../development/development.md#running-without-touching-the-real-saves)):

   ```bash
   cd backend && cargo.exe run --release -p d2r-server -- --d2r.saves-dir='C:\path\to\copy' \
     --d2r.settings-file='C:\path\to\tmp\settings.json' --d2r.port=18192 --d2r.tray=false \
     --d2r.web-dir='C:/path/to/copy-of-dist/'
   ```

   Stop it with `--quit` and the **same** `--d2r.settings-file` (otherwise `--quit` stops the user's own instance).
3. Compare with the game, for the character of the new class: class name and portrait, level, the three trees (names, every skill at its row and column, the prerequisite arrows), the points invested and the levels with items for weapon sets I and II, the life / mana / stamina with items (rates), the card of an item with "+N to <Class> Skill Levels", "+N to <Tree> Skills (<Class> Only)" and "+N to <Skill> (<Class> Only)", a class-only item on another class (warning in the move preview, red line on the card), and in the item search the owner class name. For a character of another class, check that nothing changed.

## Documents to update

- `doc/functional/business-rules.md`, "Skills": the list of classes of `CLASS_CODES`, the skill identifiers of the new class in "Order of the skills in a save", its `SkillCategory` order in "Names", any new hand rule in "Game rules about items"; with the source of each rule.
- `doc/functional/functional-specification.md`: `EF-PERS-01` (portraits and colours), `RG-SKL-01` if the trees change shape; the user guide's limits if a class is partly supported.
- `doc/technical/architecture.md`: the `d2r-save` row (`CLASS_SKILL_COUNT` if changed) and the `skills_and_classes` / `mercenaries` descriptions.
- `doc/technical/frontend.md` (`classIcons.ts`, skill icons) and `doc/technical/ui-design.md` ("Character classes": the new colour).
- `doc/technical/data-model.md`, `api.md` and both `openapi.yaml` only if a DTO changed.
- `doc/functional/user-guide.md` and its screenshots / PDF if the cards or the Skills tab look different (`npm run user-guide:pdf`); the README if the supported game version changes.
- `doc/procedures/game-data-update.md`: the sources' commits and the game version, as for any table refresh; this file if a step turned out different.
- `CLAUDE.md` only if a convention changes (the class list in "Icons" or a new pitfall).

## Pitfalls

- **One order everywhere**: the class identifier indexes `CLASS_CODES`, `CLASS_KEYS`, `TREE_KEYS`, `charstats.txt` (without `Expansion`), `properties.txt` `val1`, and five front-end arrays. Appending everywhere at the end keeps them aligned; inserting does not.
- **Tree order differs by class** (`TREE_KEYS`): never assume `SkillCategory<Xx><p>`.
- **The "unknown class" value of the tests** (`8` in `classIcons.test.ts`, `skills_and_classes.rs` tests, `classes_of_the_game`) becomes a real class: move these assertions to the next free id.
- **A missing string is shown as its key** (`StringTable::get`): check every new key exists in `enUS` and `frFR`.
- **Two languages**: `className` and the move warnings are in the interface language (`languages.ui`); tree, skill names and item cards in the item language (`languages.items`, `tItem` on the front). Do not mix them up.
- **Skills in save order** = sorted by `*Id`, not by tree or by `skilldesc.txt` order.
- **Prerequisite outside the tree** crashes `SkillTreesPanel.vue` (`find(...)!`): if the game ever does it, filter `requires` to the same tree in `parse_skills` or guard the arrow.
- **Mercenary kinds** decide what a mercenary wears (`mercenary_slots`): a new kind without slots is refused everything.
- **Backend texts** (`mercenary.kind.*`) go into `en.json` and `fr.json`, sorted, each key used as a literal in `crates/*/src`.
- Rust lints: `CLASS_CODES` stays `pub(crate)` (`unreachable_pub`); no truncating `as` when turning an index into a class id (`clippy::cast_possible_truncation`: the code uses `(0..).zip(CLASS_CODES)`, keep that pattern).
- Golden JSON written by a test: keys in their alphabetical place.
- Reference saves: a new save is added only with the user's approval and never modified afterwards.

## Checklist

- [ ] Tables replaced and differences reported: `skills.txt`, `skilldesc.txt`, `charstats.txt`, `properties.txt`, `hireling.txt`, codec `itemtypes.txt` / `itemstatcost.txt`, strings `skills.json`, `ui.json`, `item-modifiers.json`, `mercenaries.json`
- [ ] `CLASS_CODES`, `CLASS_KEYS`, `TREE_KEYS` appended (sizes changed), tree order checked against `StrSkillTab*`
- [ ] `CLASS_SKILL_COUNT` checked (skills per class)
- [ ] `describe/stat.rs` function 13 comment / `expect` reviewed; `describe/stats` golden cases for stats 83 and 188 of the new class
- [ ] Class-only types, hand rules, rates and skill levels tested for the new class
- [ ] Mercenary kind, slots and texts if a new mercenary type
- [ ] Front: `CLASS_ABBR`, `CLASS_COLOR`, `CLASS_FILES`, `CLASS_NAMES`, `SkillsSummary` `CLASSES`, `skills.class.<name>` (en, fr), portrait, skill icons and both READMEs
- [ ] Golden files regenerated and reviewed; `openapi.yaml` copies identical if touched
- [ ] Runners green: `cargo xtask verify --without-mutants`, `npm run test:coverage`, `npm run build`
- [ ] Checked on a copy of the saves against the game
- [ ] Documents updated: `business-rules.md`, `functional-specification.md`, `architecture.md`, `frontend.md`, `ui-design.md`, user guide if the screens changed
