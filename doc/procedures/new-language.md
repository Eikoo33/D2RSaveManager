# Adding a language (interface and / or items)

[← Index](../../llm.md)

Manual procedure: what a developer does by hand to offer a third language, for the interface (`language`), for the items (`itemLanguage`), or for both.

- Diablo II: Resurrected ships its texts in a dozen languages. The application offers only English (`en`) and French (`fr`).
- No patch forces this change: there is no error to spot.
- For the general steps of working with game tables (where the tables come from, work on a copy, compare before replacing), see [game-data-update.md](game-data-update.md).

**What the user sees today** when a setting holds another code (`de`, `es`…). Nothing breaks:

- the backend uses English and logs a warning;
- the API refuses the code;
- the settings lists offer only English and Français.

Details in [What happens today with an unknown language code](#what-happens-today-with-an-unknown-language-code).

**How the work is done.**

- It is a feature: it goes on its own branch `feature/<short-name>` (for example `feature/language-de`).
- Strict TDD, delegated increment by increment (see `CLAUDE.md` and [testing.md](../development/testing.md)).
- Several choices below are **decisions of the user** (marked *Decision*): ask them before starting.

The examples use German (`de`, game column `deDE`).

## The two languages and what each one covers

The application has two independent language settings ([`EF-LANG-01`](../functional/functional-specification.md#ef-lang-01), [functional-specification.md](../functional/functional-specification.md)). A new language can be added to one, or to both.

| | Interface language | Item language |
|---|---|---|
| Setting | `language` | `itemLanguage` |
| Backend | `Languages::ui` | `Languages::items` |
| Front end | `lang` | `itemLang` |
| Default | `en` (`d2r.language`; `DEFAULT_LANGUAGE` of `d2r-app` `settings.rs`) | `en` (`d2r.item-language`; the same constant) |
| Texts written by the application (backend) | `d2r-core/translations/<code>.json` (list below) | — |
| Texts of the game (game string tables, `enUS` / `frFR` columns) | class names, mercenary identity, quest titles and waypoint areas (functions below) | everything the describer produces, the Skills tab, the searched text, set names (list below) |
| Texts of the front end | `t()` with `frontend/src/locales/<code>.ts` | `tItem()` and `tItemCount()` (labels of an item's card in `ItemTooltip`, words and tooltips of the status icons, Skills tab), the search examples of the Items tab |

The backend texts of the interface language, in `translations/<code>.json`:

- locations, tabs, labels;
- errors, history;
- tray menu;
- export sheet names and headers;
- default git message.

The game texts of the interface language, and the function that reads each one:

| Text | Function |
|---|---|
| class names | `skills_and_classes::class_name` |
| mercenary identity | `mercenary_identity::identity` |
| quest titles and waypoint areas | `quest_names::quest_name`, `quest_names::waypoint_name` |

The game texts of the item language:

- everything the describer produces: names, bases, properties, set bonuses, runewords, required class;
- the Skills tab: skill and tree names;
- the searched text;
- set names.

**Consequences.**

- A new **interface** language needs both the application's own texts (backend and front end) **and** a game column. Without the game column, classes, mercenaries, quests and waypoints stay in English.
- A new **item** language needs the game column. It also needs a `locales/<code>.ts` file, because the front end has a single list of languages for both settings (see below).

### Game language columns

The game's string files have one column per game locale. The application reads `enUS` and `frFR` today.

| Column | Language |
|---|---|
| `enUS` | English |
| `frFR` | French |
| `deDE` | German |
| `esES` / `esMX` | Spanish of Spain / of Mexico |
| `itIT` | Italian |
| `jaJP` | Japanese |
| `koKR` | Korean |
| `plPL` | Polish |
| `ptBR` | Portuguese of Brazil |
| `ruRU` | Russian |
| `zhCN` / `zhTW` | Chinese, simplified / traditional |

## Impact by layer

| Layer | What changes | Where |
|---|---|---|
| `d2r-save` | nothing: a save holds no text in a language; a character's name is kept as is | — |
| `d2r-game-data` | the `Language` enum (variant, `ALL`, `key`); the game string tables (one more column) and `string_table::Entry` | `src/language.rs`, `donnees/strings/*.json`, `src/string_table.rs` |
| `d2r-core` | the translation file and its registration; the golden describe tests | `translations/<code>.json`, `src/translations.rs`, `tests/golden_describe.rs`, `tests/golden_describe_stats.rs`, `tests/golden_reference.rs` |
| `d2r-app` | no production code: the language is an argument everywhere, parsed in one place. Only the golden error macro of the tests | `src/error_messages.rs`, `src/scan/scan_error_reports.rs`, `src/settings/settings_error_reports.rs`, `src/backup/backup_error_reports.rs`, `src/archive/archive_error_reports.rs` (tests) |
| `d2r-infra` | nothing: `settings.json` and `history/scans.json` write `Language::key()` / serde | — |
| `d2r-http` | nothing: `language_update` accepts every key of `Language::ALL` | — |
| `d2r-server` | nothing: properties accept any string; the tray menu reads the translations | — |
| Front/back interface | the closed value `Language` (`[en, fr]`) and the two `SettingsUpdate` enums; golden files of the new language if the user wants them | `doc/technical/openapi.yaml` and `backend/testdata/openapi.yaml` (identical), `backend/testdata/golden/` |
| Front end | `locales/<code>.ts`, `LANGUAGES`; tests | `src/locales/`, `src/i18n.ts`, `src/i18n.test.ts`, `src/components/settings/SettingsDialog.test.ts` |
| Installer | one line of `FillLangs` (the lists and the `/LANGUAGE=`, `/ITEMLANGUAGE=` values); optionally the wizard's own language | `installer/windows/D2RSaveManager.iss` |
| User guide | settings and variables, search examples. The guide and its PDF are always in English ([`EF-ETAT-02`](../functional/functional-specification.md#ef-etat-02)) | `doc/functional/user-guide.md`, `frontend/public/user-guide.pdf` |

What the files of `d2r-game-data` do:

| File | What it does |
|---|---|
| `src/language.rs` | the `Language` enum: its variants, `ALL` (every language, in order), `key` (the code), `parse`, `from_key` and `is_singular` (whether a count takes the singular in the language) |
| `donnees/strings/*.json` | the game string tables |
| `src/string_table.rs` | reads the string tables. `Entry` is one string with its text in each language |

What the files of `d2r-core` do:

| File | What it does |
|---|---|
| `translations/<code>.json` | the backend texts of one language |
| `src/translations.rs` | loads the translation files (`translations::file`) and looks a text up: `text`, `text_with` for a text with parameters, `text_counted` for a text that agrees with a count |
| `tests/golden_describe.rs`, `tests/golden_describe_stats.rs`, `tests/golden_reference.rs` | compare the descriptions of the reference items and statistics with the golden files |

## What happens today with an unknown language code

Read from the code (2026-12-17).

### Backend

**Settings file.** Source: `settings.json` ([`language`](../technical/configuration.md#language), [`itemLanguage`](../technical/configuration.md#itemlanguage)), read at start-up.

- `settings::start_up_language` (`d2r-app`) calls `Language::parse` (`d2r-game-data`).
- `Language::parse` accepts a key regardless of case, surrounding spaces and region (`FR`, `fr-CA`, `fr_FR`), and nothing else.
- A blank value keeps the configured language.
- Result for `"de"`: **English, with a warning in the log** (`Unknown language 'de' for the setting language of the settings file, English used`).
- The file keeps `"de"` until the next write of the settings, which writes `"en"`.

**Properties and variables.** Source: `d2r.language`, `D2R_LANGUAGE`, `d2r.item-language`, `D2R_ITEM_LANGUAGE`.

- The same function.
- A blank value is the default, `en`.
- Result: English, with the same warning (`… of the configuration`).

**API.** Source: `PUT /api/settings` (`language`, `itemLanguage`).

- `settings::language_update`: blank = unchanged, otherwise exactly a key (`Language::from_key`).
- Result: **refused before any change**: 400 [`BAD_REQUEST`](../technical/api.md#bad-request), `Unknown language: de (accepted codes: en, fr)`.
- `"FR"` and `"fr-CA"` are refused too.

**Responses** (`Status`, `Settings`, `ScanRun`): serde of the `Language` enum (`rename_all = "lowercase"`). Only `en` or `fr` can be sent.

**Scan history after a downgrade.** Case: `history/scans.json` written by a newer version that knows the code, read by an older one.

- `ScanRecord.language` / `item_language` are deserialised as `Language` (`backend/crates/d2r-app/src/scan/scan_history.rs`).
- An unknown value makes the file unreadable.
- `Guarded::loaded` (`history/guarded.rs`) logs a warning and **starts the history empty**.
- Result: the scan history is lost on a downgrade. The file is rewritten at the next scan.

**Game string tables.**

- `Entry::text` (`d2r-game-data` `string_table.rs`) names every language: a new variant **does not compile** until it has its column.
- An empty text falls back to English.
- Result: English only for a text the game does not translate.

### Front end and installer

| Where the code comes from | What the code does | Result |
|---|---|---|
| Front end, interface language | `lang` (`frontend/src/i18n.ts`): `store.status.language`, else the `lang` key of `localStorage` (written by `refreshStatus`). A code not in `LANGUAGES` gives **`en`** | English interface (see below the table) |
| Front end, item language | `itemLang` (`i18n.ts`): a code not in `LANGUAGES` gives **`en`** | English search examples and item-card labels |
| Front end, a key missing from a dictionary | `translate` (`i18n.ts`): `messages[key] ?? key` | the key itself is shown. Cannot happen with the typed dictionaries, see step F1 |
| Installer: `/LANGUAGE=de`, `/ITEMLANGUAGE=de` or a previous value | `LangIndex` (`installer/windows/D2RSaveManager.iss`) gives the first language of `FillLangs` for an unknown code | English selected and written to `settings.json` |

For the interface language, in practice only the `localStorage` value can be unknown, after a downgrade. The backend sends only its own codes.

## Before starting: decisions to ask the user

- *Decision* **Code of the language**: the key written in `settings.json`, in the API and in the `LANGUAGES` list.
  - Today `en` / `fr`: two lower-case letters.
  - The game distinguishes variants (`esES` / `esMX`, `zhTW` / `zhCN`, `ptBR`): choose one key per variant (`es`, `mx`…).
  - The key has **no `-` nor `_`**: `Language::parse` takes what precedes them as the key (step B1).
- *Decision* **Interface, items or both.**
  - The front end offers every language of `LANGUAGES` in **both** lists of the settings: `SettingsDialog.vue` loops over `LANGUAGES` for each.
  - Offering a language for one list only means splitting this list (a new field of `LanguageDef`, for example `interface: boolean`). That is a front-end change of its own.
- *Decision* **Golden files of the new language** (`api/<code>/`, `describe/<code>/`, `describe/stats/<code>.json`).
  - About 200 API files and 410 KB of stats per language.
  - Recommended, because they are the only check of every text of the language.
  - They need the user's approval like any new test data.
- *Decision* **Installer wizard**, one of:
  - the setup itself is also offered in that language: an Inno Setup `.isl` file and the `CustomMessages` of the language;
  - only the combo boxes get the new entry.
- *Decision* **Who translates** the ~650 interface keys and the ~200 backend keys, and who reviews them. The procedure assumes the translation is supplied or approved by the user.

## Step-by-step procedure

Order of the steps:

1. backend core: enum, texts, game column (B1 to B4);
2. the contract and golden files (C1, C2);
3. the front end (F1 to F4);
4. the installer (I1) and the documents.

Each step: test first (red), then the code (green), then refactor ([Running the tests](game-data-update.md#running-the-tests)).

```mermaid
flowchart LR
    B1[B1 Language enum] --> B2[B2 translations] --> B3[B3 game column] --> B4[B4 settings test]
    B4 --> C1[C1 contract] --> C2[C2 golden files]
    C2 --> F1[F1 front dictionary] --> I1[I1 installer] --> D[Checks and documents]
```

### B1. The `Language` enum (`backend/crates/d2r-game-data/src/language.rs`)

1. **Tests first**, in the `tests` module of `language.rs`:
   - extend `the_key_of_a_language_is_its_lower_case_name` (`De.key() == "de"`);
   - extend `the_accepted_keys_are_those_of_every_language_in_order` (`"en, fr, de"`);
   - replace the example `de` of the unknown codes by one that stays unknown. Do it in the tests of these files:
     - `language.rs`;
     - `settings.rs` and `settings/settings_error_reports.rs` of `d2r-app`;
     - `settings_update.rs` of `d2r-http`;
   - the other tests loop over `Language::ALL`.
2. **Code**: the variant, `ALL` and `key`:
   ```rust
   pub enum Language {
       /// English (`enUS`).
       En,
       /// French (`frFR`).
       Fr,
       /// German (`deDE`).
       De,
   }

   pub const ALL: [Language; 3] = [Language::En, Language::Fr, Language::De];

   // in key():
   Language::De => "de",
   ```
   - **Add the variant at the end.** The scan fingerprint uses the discriminant: `languages.ui as i64` in `d2r-app` `scan/snapshot.rs`, test `the_fingerprint_of_an_empty_folder_comes_from_its_path_languages_misc_items_and_mode`. Inserting a variant before `Fr` changes the fingerprint and the revision of the existing languages. It also breaks that test.
   - The serde name comes from `rename_all = "lowercase"` (`De` → `"de"`). `key()` must return the same string: the JSON round-trip test checks it.
   - The compiler then points at every place to complete: `key`, `is_singular` and `translations::file` (step B2), `string_table::Entry::text` and `text_format::decimal_separator` (step B3).
3. **What `Language::ALL` drives**, with no other change:
   - the codes accepted by the settings and by the API, and named by their error;
   - the loading of the translation files and their tests;
   - the recognition of a saved default git message;
   - the golden tests (step C2).

   The other way round, a file `translations/<code>.json` without its language in `ALL` fails the test `every_translation_file_is_the_file_of_a_language_of_all`.

### B2. The application's own texts (`backend/crates/d2r-core/translations/<code>.json`)

1. **Create the file**: copy `translations/en.json` to `translations/<code>.json` and translate every value.

   The tests of `d2r_core::translations` check the rules below. They are in the module `tests` of `backend/crates/d2r-core/src/translations.rs`, and already loop over `Language::ALL`.

   | Rule | Test |
   |---|---|
   | same keys as `en.json`, **in the same order** | `every_language_has_the_keys_and_the_parameters_of_english_in_order` |
   | same `{parameters}` in each text, every `{` closed | the same test, through `parameters` |
   | keys sorted, no duplicate | `the_keys_of_a_file_are_sorted_without_duplicate` |
   | every key of `en.json` written as a literal in `crates/*/src` | `every_key_is_used_by_the_sources` (unaffected: a new language adds no key) |
   | no plural written with brackets, such as "file(s)" | `no_text_writes_a_plural_with_brackets` |
   | each key passed to `text_counted` has its singular key `<key>One`, with the same `{parameters}` | `a_counted_key_has_its_singular_with_the_same_parameters_in_every_language` |

   The first four properties are those `CLAUDE.md` names ("same keys, same `{parameters}`, keys sorted, each key used as a literal").

   The fourth rule has one exception. The sources hold only the plural key of a counted text. They pass it to `text_counted` as a literal. `every_key_is_used_by_the_sources` accepts the singular key `<key>One` when the sources pass `<key>` to `text_counted`.

   Other rules:

   - **Typography**: composed messages carry the spacing of the language (`en.json` writes `{file}: {reason}`, `fr.json` `{file} : {reason}`).
   - **`git.defaultMessage`** is the default commit message of the language. Its `{date}`, `{time}`, `{trigger}` placeholders must stay. The settings recognise the default message of any language, and replace it when the language changes (`AppSettings::new` and `update` of `settings.rs`).
   - **Texts without words** stay in the code (`HC` / `SC` for hardcore / softcore, `?`, `{path}: {reason}`), see [architecture.md](../technical/architecture.md).
2. **Register it** in `translations::file` (`translations.rs`):
   ```rust
   Language::De => include_str!("../translations/de.json"),
   ```
3. **Test**: add the new language to `a_text_is_looked_up_by_its_key_in_the_language_asked_for` (`text(De, "location.inventory") == "Inventar"`).
4. **Counted texts**. A counted text agrees with a number. It has two keys: the plural under `<key>`, the singular under `<key>One`. `text_counted` (`translations.rs`) takes the plural key and a count. It reads `<key>One` when `Language::is_singular` says the count is singular, and `<key>` otherwise.
   1. Add the arm of the new language to `Language::is_singular` (`language.rs`). It returns true for the counts that take the singular in the language.
      - Check the counts 0, 1 and 2: English takes the singular for 1 only, French for 0 and 1.
      - The rule gives the same answer as the front end. There, the count is singular when `Intl.PluralRules` of the `locale` gives the category `one` (step F1).
   2. Add the counts 0, 1 and 2 of the new language to the two tests that name the languages by hand:
      - `english_takes_the_singular_for_one_only_and_french_for_zero_and_one` (`language.rs`);
      - `a_counted_text_is_singular_or_plural_by_the_rule_of_its_language` (`translations.rs`).
   3. Translate both keys of each counted text:

      | Plural key | Singular key | What the text says |
      |---|---|---|
      | `error.data.importWriteFailed` | `error.data.importWriteFailedOne` | names the files written before an import of the data stopped |
      | `error.itemMove.rollbackFailed` | `error.itemMove.rollbackFailedOne` | names the safety copies of the saves an interrupted move left with their new content |
5. **Nothing else** to change in `d2r-app`, `d2r-infra`, `d2r-http` or `d2r-server`. These take their texts from this file:
   - the tray menu;
   - the export: sheet names, headers, file name;
   - the history details;
   - the error messages;
   - the location labels.

### B3. The game's texts: one more column in the string tables

Needed for the item language, and for the class, mercenary, quest and waypoint names of the interface language.

1. **Get the strings** from the source used for the existing tables: D2ItemToolkit `data/d2r/strings/`, see [game-data-update.md](game-data-update.md#sources-of-the-game-tables).
   - Take the **same game version** as the embedded tables. Otherwise the English and French columns change too: that is a game-data update, done separately.
   - The game's string files have one column per game locale (see [Game language columns](#game-language-columns)). Check the header of the source file.
2. **Rebuild the twelve files** of `backend/crates/d2r-game-data/donnees/strings/`:

   | File | What it holds |
   |---|---|
   | `item-names.json` | item and base names |
   | `item-modifiers.json` | property texts |
   | `item-nameaffixes.json` | affix and quality names (`Low Quality`, `Cracked`…) |
   | `item-runes.json` | runes and runewords |
   | `skills.json` | skill and tree names |
   | `ui.json` | interface strings of the game (class names…) |
   | `mercenaries.json` | mercenary names |
   | `quests.json` | the 27 quest titles (`qstsa<act>q<n>`) |
   | `levels.json` | the 39 waypoint areas |
   | `monsters.json` | monster names (sources of the Chronicle finds, and some words of the magic and rare names) |
   | `npcs.json` | character names (sources of the Chronicle finds) |
   | `objects.json` | object names (sources of the Chronicle finds) |

   - Keep exactly the same objects, in the same order, with `id`, `Key`, `enUS`, `frFR` **plus the new column** (`deDE`).
   - Compact UTF-8 JSON without BOM.
   - `quests.json` and `levels.json` keep only the 27 quest titles and the 39 waypoint areas, matched on their `enUS` value as before.
   - There is no script for this reduction in the repository: write a throw-away one in the scratchpad.
   - Check with `git diff --stat` that only the new column was added. The `enUS` / `frFR` values must be unchanged: compare the files with the new column removed against the committed ones.
3. **Tests first** (`backend/crates/d2r-game-data/src/string_table.rs`, module `tests`):
   - `text_in_the_asked_language`: an entry with a German text returns it for `Language::De`;
   - the fallback test (`StringTable::parse` with an absent or `null` `frFR`): an absent or `null` `deDE` gives an empty text, and `text(De)` falls back to English;
   - a test on the real table: `StringTable::game().find("<key of a known item>", Language::De)` gives the German game name.
4. **Code** (`string_table.rs`):
   ```rust
   pub struct Entry {
       pub id: i64,
       pub key: String,
       pub en: String,
       pub fr: String,
       /// German text (`deDE`), empty if absent.
       pub de: String,
   }

   pub fn text(&self, language: Language) -> &str {
       let text = match language {
           Language::En => &self.en,
           Language::Fr => &self.fr,
           Language::De => &self.de,
       };
       if text.is_empty() { &self.en } else { text }
   }
   // in StringTable::parse:
   de: text_of(&object["deDE"]),
   ```
   - Every `Entry { … }` literal of the tests (`string_table.rs`, `fn entry`) gets the new field.
   - With three languages or more, a map from `Language` to text (or an array indexed by position in `Language::ALL`) avoids one field per language. That is a refactoring to agree on with the user.
5. **Markup of the game strings.**
   - The describer (`backend/crates/d2r-core/src/describe/text_format.rs`) handles the gender tags of the game generically. A gender tag is a `[` followed by two lower-case ASCII letters and `]`: `[ms]`, `[fs]`… The describer also removes the colour codes.
   - Look through the new column for markup the French one does not use: other tag shapes, `%` placeholders in another order. Anything unknown would show raw in a name or property.
   - The golden describe files of step C2 make it visible.
   - Add the arm of the new language to `decimal_separator` (same file). This function gives the decimal separator, the sign between the units and the decimals of a number. Add the new language to the test `format_writes_a_fraction_with_the_decimal_separator_of_the_language`.
   - Look at the string `ModStre10c` ("Per Level"). It ends the rule of a value per level (`per_level_rule` of `describe/stat.rs`). Add the lines of the new language to `tests/table_rows_of_the_game.rs`.
   - Add the endings of a value per level to `without_level` of `tests/table_rows_reference_saves.rs`. A language has two: the one of a card ("(Based on Character Level)") and the one of a rule ("Per Level"). The test of this file runs in every language of `Language::ALL`. It fails without them.
6. **Binary size**: each column adds the size of its texts to the embedded tables. Today the twelve files weigh about 840 KB with two columns. Mention the growth to the user.
7. **Nothing else** reads a language column directly: no access to `entry.en` / `entry.fr` outside `Entry::text` (checked 2026-12-17). The item-move code describes items in `Language::En` on purpose (`item_move/move_log.rs`, `scan/numbered_items.rs`): leave it.

### B4. Settings, storage, HTTP, server: nothing to write

- The language is parsed in one place: `Language::parse` at start-up, `Language::from_key` for the API.
- It is written with `Language::key()` / serde.
- The tests of these crates loop over `Language::ALL`.

One test to add, in `d2r-app/src/settings.rs`: a change of language replaces the default git message by the one of the new language (pattern of `a_change_of_language_replaces_the_default_message_but_never_a_custom_one`).

### C1. Contract (`openapi.yaml`)

In `doc/technical/openapi.yaml`, then copied to `backend/testdata/openapi.yaml`:

- `components/schemas/Language`: `enum: [en, fr, de]`;
- `SettingsUpdate.language` and `SettingsUpdate.itemLanguage`: `enum: [en, fr, de, null]`;
- `info.version` is not changed: the release does it.

Check that both copies are identical:

```bash
cmp doc/technical/openapi.yaml backend/testdata/openapi.yaml
```

The contract test (`backend/crates/d2r-http/tests/contract_golden.rs`) validates every golden exchange against it.

### C2. Golden files of the new language (if the user approved them)

The golden tests loop over `Language::ALL`: `golden_describe`, `golden_describe_stats`, `golden_reference`, `golden_api`, `golden_replay`, `contract_golden`, and the index of `d2r-replay`. As soon as the variant exists, they ask for the files of the new language.

Extend the `golden!` macro and the `assert_golden` function by hand. They belong to the tests of `d2r-app`. Each of these files has its own copy of both:

- `backend/crates/d2r-app/src/error_messages.rs`;
- `backend/crates/d2r-app/src/scan/scan_error_reports.rs`;
- `backend/crates/d2r-app/src/settings/settings_error_reports.rs`;
- `backend/crates/d2r-app/src/backup/backup_error_reports.rs`;
- `backend/crates/d2r-app/src/archive/archive_error_reports.rs`.

In each copy, `assert_golden` takes `[(Language, &str); 2]`: change the 2 to 3. Then add the `api/de/` file to `golden!`.

Then:

1. **Create the folders.**
   - `backend/testdata/golden/describe/de/`, empty.
   - `backend/testdata/golden/api/de/`, holding one file for each of the 261 names of `API_REQUESTS` (`d2r-replay`).
   - Each of these files holds only its `request`: copy the `request` part of the `en/` file. The update mode writes the `response` (see `backend/testdata/golden/README.md`).
   - The `catalogue-*` requests search a name in the item language. Their text matches in English and in French. Check that each text finds the same entries in the new language. If it does not, change the text.
2. **Regenerate**: [Golden files](game-data-update.md#golden-files).
3. **Review.**
   - `git diff --stat backend/testdata/golden` must show **only new files** under `de/` (and `describe/stats/de.json`).
   - Any change under `en/` or `fr/` is a bug: most likely a `Language` variant inserted before `Fr`, or a table rebuilt from another game version.
   - Read the new files: names, properties, set bonuses, quest titles, error messages.
   - Look for English left over (missing `deDE` values fall back to English) and for raw markup (`[xx]`, `%d`).
4. **Update `backend/testdata/golden/README.md`**: the folders, and the "started once in `en` and once in `fr`" sentence.

### F1. The front-end dictionary (`frontend/src/locales/<code>.ts`)

1. **Copy** `frontend/src/locales/fr.ts` to `frontend/src/locales/de.ts`. The French file already has the shape of a non-reference language: `messages: Record<Key, string>`, so `vue-tsc` refuses a missing or extra key. Fill in:

   | Field | What it holds |
   |---|---|
   | `name` | the name of the language **in that language** (`'Deutsch'`), shown in both lists of the settings |
   | `locale` | the BCP 47 locale of numbers and dates (`'de-DE'`) |
   | `messages` | every key of `en.ts`, translated (rules below) |
   | `searchExamples` | the clickable examples of the Items tab, in the **item** language (rules below) |
   | `byteUnits` | four size units of the language: byte, kilo, mega, giga |

   The `locale` is used by `formatNumber`, `formatDate`, `formatBytes`, `formatDuration`, `copyDay` of `backups.ts` (the day of a dated backup, in full) and the name sort of `CharactersView.vue`.

   Rules of `messages`:

   - same `{param}` placeholders, no empty text;
   - no plural written with brackets, such as "file(s)": a test of `i18n.test.ts` refuses it;
   - a text with a count has two keys: the plural under its key, the singular under the same key suffixed `One`. Translate both;
   - two functions of `i18n.ts` choose between them: `tCount` for a text of the interface, `tItemCount` for a text that describes an item;
   - each function takes the `One` key when `Intl.PluralRules` of the `locale` gives the category `one` for the number. It takes the plural key for every other category;
   - check which numbers the new language puts in `one`: English puts 1 there, French 0 and 1;
   - `t()` and `tItem()` have no plural rule. Every text that agrees with a number goes through `tCount` or `tItemCount`. A text whose number is always 2 or more has one key, read with `t()` (see [Writing texts](../technical/frontend.md#writing-texts));
   - a `One` text never writes its number as a digit: it keeps the placeholder of the number. A test of `i18n.test.ts` refuses a digit in a `One` text;
   - four `One` keys name one thing and agree with no number: `itemMove.titleOne`, `itemMove.doneOne`, `buffer.putOne`, `collection.stats.chartOne`. Their caller chooses them with `t()` (see [`One` keys chosen by the caller](../technical/frontend.md#one-keys-chosen-by-the-caller));
   - `tCount` and `tItemCount` know two forms only: `one` and `other`. A language with more plural forms (Polish, Czech: `few`, `many`) needs one key per form. It also needs a change of `translateCount` of `i18n.ts`, which both functions call. Agree on this change with the user;
   - the `userGuide` key says the PDF is in English: keep saying so.

   Rules of `searchExamples`:

   - the test expects the first one to find the unique Harlequin Crest by its game name in that language (take it from `item-names.json`, key `Harlequin Crest`, column `deDE`);
   - the list mirrors the English one: a word, an alternative (`ber|jah`), a quoted phrase taken from a real property text, several words, two attributes, an exclusion (`-normal rune`);
   - check that each one finds items on the reference saves.
2. **Tests first** (`frontend/src/i18n.test.ts`):
   - `list of the languages` / `gives each language its name in its own language and its locale`: add `['de', 'Deutsch', 'de-DE']`;
   - `offers search examples in each language of the items` and `searches the unique Harlequin Crest in the first example…`: the German examples;
   - `formats`: the thousands separator and the date of the new locale (`settings('de')`);
   - these tests loop over `LANGUAGES`. They cover the new file at once, with nothing to change:
     - the parity test (`translates every English key into each language…`);
     - the test of the plurals written in full (`writes each plural in full…`);
     - the test of the `One` texts without digit (`writes the real number in the singular…`);
     - the examples / units test;
   - `frontend/src/components/settings/SettingsDialog.test.ts`: the two lists offer `['de', 'Deutsch']`.
3. **Code**, in `frontend/src/i18n.ts`: `import de from './locales/de'` and `export const LANGUAGES = { en, fr, de }`.
   - The order of the object is the order of the lists.
   - These derive from it: `Lang`, the types of `api.ts` (`Status.language`, `Settings.itemLanguage`…), the `<option>`s of `SettingsDialog.vue` and the examples of `ItemFilters.vue`.
   - Never write the list of codes anywhere else: `'fr' | 'en'` is forbidden (`CLAUDE.md`).
   - The default (`'en'`) does not change.

### F2. Class names and status icons: nothing to do

The front end reads no game text:

- the class comes with its identifier and its name in the interface language (`classId`, `className`);
- the status icons come with their statistic and their value (`DescribedItem.badges`, chosen by `d2r-core` `describe/badges.rs`).

### F3. Search text

Two sets of words are language-specific in the search. The searched text holds them in every language at once. Add the words of the new language to both:

| Words | Where |
|---|---|
| the words of the sockets | `SOCKET_WORDS` of `backend/crates/d2r-core/src/search.rs`, in lower case and without accents |
| the words of an ethereal item, "ethere ethereal" | `append_item` of `backend/crates/d2r-app/src/scan/search_index.rs` |

For the words of the sockets:

1. Add the words to `SOCKET_WORDS`: the singular, the plural and the word for "socketed".
2. Raise the size in its type, `[&str; 8]`, to the new number of words.
3. Update the tests that write the words in full:

   | Test | File | What to change |
   |---|---|---|
   | `the_text_of_the_sockets_holds_the_count_before_each_word` | `search.rs` | the expected text |
   | `the_searched_text_holds_the_item_its_socketed_items_then_where_it_lies` | `search_index.rs` | the expected text |
   | `each_word_of_the_sockets_finds_every_item_with_sockets` | `search_index.rs` | the list of the words searched |
   | `a_count_before_a_word_of_the_sockets_finds_that_number_of_sockets_only` | `search_index.rs` | the list of the words searched |

4. Update the documents that list the words:

   | Document | Passage |
   |---|---|
   | [business-rules.md](../functional/business-rules.md#sockets-in-the-searched-text) | "Sockets in the searched text", the table of the words |
   | [functional-specification.md](../functional/functional-specification.md#ef-rech-02) | [`EF-RECH-02`](../functional/functional-specification.md#ef-rech-02), "Sockets" |
   | [user-guide.md](../functional/user-guide.md#searching-for-an-item) | "Searching for an item" |
   | [rules-implementation.md](../technical/rules-implementation.md#sockets-in-the-searched-text) | "Sockets in the searched text", the example of the text |

For the words of an ethereal item, the test `the_searched_text_holds_the_item_its_socketed_items_then_where_it_lies` also writes them in full.

The rest of the search is the same for every language.

- The backend normalises the text (`d2r_core::search::normalize`, `backend/crates/d2r-core/src/search.rs`):
  - NFD decomposition, every combining mark removed;
  - Unicode lower case;
  - `’` → `'`;
  - no-break space → space.
- The backend then writes each ligature as two letters (`spell_ligatures`, same file): `œ` → `oe`, `æ` → `ae`. The other special letters, such as the German `ß`, stay as they are. The decision below is about them.
- It matches each term against the **start of a word** (`matches`).
- The front-end filters make the same replacements (`normalizeSearchText`, `frontend/src/searchText.ts`), ligatures included. Two of them filter by name: the filter of the characters and "Find by name" of the collection. These two also cut the text into words (`nameFilter`, same file). They find a part of the text anywhere in a name, not only at the start of a word.

*Decision* **A letter that players type in another way**, such as `ß` typed `ss`: ask whether the searches read both as the same text. If the answer is yes, the sorted lists read the letter in the same way too. Then follow these steps:

1. **Backend, tests first**, in `backend/crates/d2r-core/src/search.rs`:
   - a new test beside `words_writes_the_ligature_of_oe_as_two_letters` and `words_writes_the_ligature_of_ae_as_two_letters`;
   - a text with the letter in `a_ligature_and_its_two_letters_find_each_other`;
   - the letter, small and capital, in `a_ligature_is_spelled_as_its_two_letters_the_rest_unchanged`;
   - a name with the letter in `a_name_is_sorted_normalized_its_ligatures_as_two_letters`.
2. **Backend, code**: a `.replace(…)` for the small letter and one for the capital letter, in `spell_ligatures`, beside those of `œ` and `æ`. The search and the sorted lists both use this function. Do not change `normalize`: it also gives the keys of the runewords.
3. **Front end, tests first**:

   | Test | File |
   |---|---|
   | `writes a ligature as its two letters, whatever its case` | `frontend/src/searchText.test.ts` |
   | `finds a ligature by its two letters, and the two letters by the ligature` | `frontend/src/itemMatch.test.ts` and `frontend/src/collectionWall.test.ts` |
   | `filters by name, a ligature being the same as its two letters` | `frontend/src/components/characters/CharactersView.test.ts` |
   | `wants the words of one part one after the other` (`nameFilter`) | `frontend/src/searchText.test.ts` |
   | `finds a part in the middle of a word, unlike the item search` (`nameFilter`) | `frontend/src/searchText.test.ts` |

4. **Front end, code**: the same replacement in `normalizeSearchText`, one more `.replaceAll(…)`. Do not change `plainText`, in the same file: it also gives the keys of the runewords.
5. **Documents**, four sections:
   - [Ligatures in the searched text](../functional/business-rules.md#ligatures-in-the-searched-text) of the business rules;
   - [its implementation](../technical/rules-implementation.md#ligatures-in-the-searched-text);
   - [Ligatures in the sorted names](../functional/business-rules.md#ligatures-in-the-sorted-names) of the business rules. Its last table tells how `ß` is read;
   - [its implementation](../technical/rules-implementation.md#ligatures-in-the-sorted-names).

The search suits the languages written in the Latin alphabet, the only ones the application will offer ([`RG-LANG-02`](../functional/functional-specification.md#rg-lang-02)).

### F4. Names of the collection tiles

A long name on the wall of the Collection tab is written smaller when a word would leave its tile.

1. **Where**: `nameFit` of `frontend/src/collectionWall.ts` estimates the widest word. It uses the table `GLYPHS`: the width of each letter in Source Sans 3 semi-bold, in em.
2. **Accents**: an accented letter takes the width of its base letter. A character outside the table counts 0.54 em.
3. **Check the names of the new language**:
   - list the names of the collection in that language, from its golden file `collection-taken-over.json`;
   - show each name in a tile of the wall, in the browser, at the size `nameFit` gives;
   - compare the width of the name with the room of the tile (76 px).
4. **If a name leaves its tile**: add the missing letters to `GLYPHS`, measured in the browser, then a test in `collectionWall.test.ts`.

### I1. Installer (`installer/windows/D2RSaveManager.iss`)

1. **`FillLangs`**: one line, `AddLang('de', 'Deutsch');`, after the others. The first language is the default. These follow from that line: both lists, `/LANGUAGE=de`, `/ITEMLANGUAGE=de`, the value of a previous installation and the line written to `settings.json`.
2. **Header comment**: the codes named for `/LANGUAGE=` and `/ITEMLANGUAGE=`.
3. *Decision* **Wizard language**:
   - a `[Languages]` entry: `Name: "german"; MessagesFile: "compiler:Languages\German.isl"`;
   - a `german.<name>=` line for every `CustomMessages` entry (section `[CustomMessages]`).
4. **Pitfalls of the `.iss`** (`CLAUDE.md`):
   - `//` comments in `[Code]`;
   - no continuation line starting with `[`.
5. **Build** with `installer/windows/build.sh`. **Never run the setup on the user's machine without their consent.**

## Checks

1. The tests: [Running the tests](game-data-update.md#running-the-tests). `vue-tsc`, run by the build, is the check that the dictionary is complete.
2. The application on a **copy** of the saves: [Running on a copy of the saves](game-data-update.md#running-on-a-copy-of-the-saves), with two more arguments:
   ```bash
   --d2r.language=de --d2r.item-language=de
   ```
3. In the browser:
   - both lists offer the new language;
   - switching the item language rescans ([`RG-LANG-01`](../functional/functional-specification.md#rg-lang-01));
   - class names, mercenary, quests and waypoints are in the interface language;
   - item names, properties, set bonuses and the Skills tab are in the item language;
   - each search example finds items;
   - status icons on charms, rings and resistances;
   - dates, numbers and sizes formatted by the locale;
   - the export: sheet names, headers, file name;
   - an error message in the interface language, for example `GET /api/character?name=Nobody` (404 [`NOT_FOUND`](../technical/api.md#not-found)).
4. Compare a few items with the game set to that language: names, property wording, gender agreement of magic and rare names.

## Documents to update

| Document | What to write |
|---|---|
| [functional-specification.md](../functional/functional-specification.md) | [`EF-LANG-01`](../functional/functional-specification.md#ef-lang-01) ("English or French" → the list of languages, for which setting); [`EF-RECH-02`](../functional/functional-specification.md#ef-rech-02) if a search pitfall applies |
| [user-guide.md](../functional/user-guide.md), text | "Languages" (features), the Languages step of getting started, the search examples, the table of variables (`D2R_LANGUAGE` / `D2R_ITEM_LANGUAGE` values), troubleshooting |
| [user-guide.md](../functional/user-guide.md), screenshots and PDF | retake the settings screenshot only if it shows the lists open. Regenerate the PDF (`npm run user-guide:pdf`), which stays in English |
| [configuration.md](../technical/configuration.md) | allowed values of `d2r.language` / `d2r.item-language` and of the settings; the default git message of the new language |
| [api.md](../technical/api.md), [data-model.md](../technical/data-model.md) | the values of `Language` (with `openapi.yaml`, step C1) |
| [storage.md](../technical/storage.md) | the values of [`language`](../technical/configuration.md#language) / [`itemLanguage`](../technical/configuration.md#itemlanguage) in `settings.json` and `history/scans.json`; the downgrade effect on the scan history |
| [frontend.md](../technical/frontend.md) | the i18n paragraph (`LANGUAGES`, the list of languages) |
| [architecture.md](../technical/architecture.md) | the translations paragraph ("Adding a language") links to this procedure; the string table columns |
| [business-rules.md](../functional/business-rules.md) | the language column read from the game tables, and the fallback to English of an empty text (source: the string tables) |
| [windows-installer.md](../installation/windows-installer.md) | the values of `/LANGUAGE=` and `/ITEMLANGUAGE=`, the wizard languages |
| [game-data-update.md](game-data-update.md) | the string tables keep one more column (the reduction of step B3) |
| `backend/testdata/golden/README.md` | the golden folders of the new language |
| `README.md` | the summary ("in English or French"), and the sources and licences if a new source is used |
| `CLAUDE.md` | the i18n and "Two languages" conventions ("the game tables only hold `enUS` / `frFR`") |

## Pitfalls

- **Two languages, two arguments**: `Languages { ui, items }` in the backend, `t()` / `tItem()` on the front end.
  - A label of an item's card and a text of a status icon go through `tItem()`, or `tItemCount()` with a count.
  - Class, mercenary, quest and waypoint names are game texts in the **interface** language.
  - Do not mix them.
- **What fails by itself.**
  - The compiler points at the exhaustive matches (`Language::key`, `Language::is_singular`, `translations::file`, `Entry::text`, `text_format::decimal_separator`).
  - `vue-tsc` points at an incomplete dictionary.
  - The tests point at a missing translation or golden file.
- **What stays silent**: an empty cell of the game column, shown in English. The golden files make it visible.
- **Variant order**: append the new variant at the end of `Language` (fingerprint and revision of the existing languages).
- **Translation files**: same order as `en.json`, keys sorted, same `{parameters}`. A key added later goes into every file in its sorted place.
- **Golden files**: an unexpected difference under `en/` or `fr/` is a bug. A key added to a golden JSON written by a test goes in its alphabetical place (`CLAUDE.md`).
- **Contract**: the server accepts the new code as soon as it is in `Language::ALL`. The enums of `openapi.yaml` are written by hand and must list it too, or the golden exchanges in that language fail the contract test.
- **Same game version**: rebuilding the string tables from a newer source than the embedded tables changes English and French texts too. Keep the two operations apart.
- **Plurals**: a text with a count has a singular key (`…One`) and a plural one. `tCount` and `tItemCount` choose between them on the front end, `text_counted` in the backend. These functions know two forms only. A language with more forms needs more keys. It also needs a change of `translateCount` of `i18n.ts`, of `text_counted` and of `Language::is_singular`.
- **`settings.json` format**: one key per line, non-ASCII escaped, `\r\n`. The installer rewrites the `language` and `itemLanguage` lines itself.
- **Windows only, no `unsafe`**: no change of platform code is needed for a language. Keep the log messages in English.

## Checklist

- [ ] Decisions asked: code, interface and / or items, golden files, installer wizard, translator.
- [ ] B1 `Language`: variant at the end, `ALL`, `key`; tests.
- [ ] B2 `translations/<code>.json` complete (order, sorted, parameters) and registered in `translations::file`. `Language::is_singular` and its two tests. Both keys of each counted text translated.
- [ ] B3 string tables rebuilt with the new column from the same game version; `Entry` and `Entry::text`; `decimal_separator`; tests.
- [ ] B4 test of the default git message.
- [ ] C1 `openapi.yaml` (×2, `cmp`): `Language` and `SettingsUpdate` enums.
- [ ] C2 golden error macro extended, files generated, `git diff` only adds the new folder, files read.
- [ ] F1 `locales/<code>.ts`, `LANGUAGES`, tests of `i18n.test.ts` and `SettingsDialog.test.ts`.
- [ ] I1 installer `FillLangs`, header comment (and wizard language if decided).
- [ ] Checks green: `cargo xtask verify --without-mutants`, `npm run test:coverage`, `npm run build`.
- [ ] Run on a copy in the new language, compared with the game; stopped with `--quit` and the same settings file.
- [ ] Documents updated (table above), user guide PDF regenerated.
