# Adding a language (interface and / or items)

[← Index](../../llm.md)

Manual procedure (user request, 2026-12-17): what a developer does by hand to offer a third language, for the interface (`language`), for the items (`itemLanguage`), or for both. Diablo II: Resurrected ships its texts in a dozen languages; the application offers only English (`en`) and French (`fr`). No patch forces this change: there is no error to spot. **What the user sees today** when a setting holds another code (`de`, `es`…): nothing breaks, the backend silently reads it as English and the settings lists still offer only English and Français (details in [What happens today with an unknown language code](#what-happens-today-with-an-unknown-language-code)). For the general steps of working with game tables (where the tables come from, work on a copy, compare before replacing), see [game-data-update.md](game-data-update.md).

The work is a feature: it goes on its own branch `feature/<short-name>` (for example `feature/language-de`), in strict TDD, delegated increment by increment (see `CLAUDE.md` and [testing.md](../development/testing.md)). Several choices below are the **user's decisions** (marked *Decision*): ask them before starting.

## The two languages and what each one covers

The application has two independent language settings (`EF-LANG-01`, [functional-specification.md](../functional/functional-specification.md)); a new language can be added to one, or to both:

| | Interface language (`language`, `Languages::ui`, `lang` on the front end) | Item language (`itemLanguage`, `Languages::items`, `itemLang` on the front end) |
|---|---|---|
| Default | `fr` (`d2r.language`, `backend/crates/d2r-server/src/config.rs`, `LANGUAGE`) | `en` (`d2r.item-language`, `ITEM_LANGUAGE`) |
| Texts written by the application (backend) | `d2r-core/translations/<code>.json`: locations, tabs, labels, errors, history, tray menu, export sheet names and headers, default git message | — |
| Texts of the game (game string tables, `enUS` / `frFR` columns) | class names (`skills_and_classes::class_name`), mercenary identity (`Mercenaries::identity`), quest titles and waypoint areas (`quest_names`) | everything the describer produces (names, bases, properties, set bonuses, runewords, required class), the Skills tab (skill and tree names), the searched text, set names |
| Texts of the front end | `t()` with `frontend/src/locales/<code>.ts` | `tItem()` (labels of an item's card, `ItemTooltip`, Skills tab), the search examples of the Items tab |
| Text recognised by the front end | class abbreviations (`CLASS_ABBR` of `classIcons.ts`) | the property texts read by the status icons (`itemBadges.ts`) and the class names inside them (`classIndexFromName`) |

Consequence: a new **interface** language needs both the application's own texts (backend and front end) **and** a game column (for classes, mercenaries, quests and waypoints, otherwise these stay in English). A new **item** language needs the game column and the front-end recognition of property texts; it also needs a `locales/<code>.ts` file, because the front end has a single list of languages for both settings (see below).

## Impact by layer

| Layer | What changes | Where |
|---|---|---|
| `d2r-save` | nothing (a save holds no text in a language; a character's name is kept as is) | — |
| `d2r-core` | the `Language` enum (variant, `ALL`, `key`, `parse`); the translation file and its registration; the game string tables (one more column) and `string_table::Entry`; the golden describe tests | `src/language.rs`, `translations/<code>.json`, `src/translations.rs`, `donnees/strings/*.json`, `src/string_table.rs`, `tests/golden_describe.rs`, `tests/golden_describe_stats.rs` |
| `d2r-app` | no production code (the language is an argument everywhere, parsed in one place); tests of the settings; the golden API test and the golden error macro | `src/settings.rs` (tests), `tests/golden_api.rs`, `src/error_messages.rs` (tests) |
| `d2r-infra` | no production code (`settings.json` and `history/scans.json` write `Language::key()` / serde); tests that loop over the languages | `src/json_settings_store.rs`, `src/xlsx_writer.rs` (tests) |
| `d2r-http` | no production code (`language_update` and serde); a test of `PUT /api/settings` with the new code; the contract test over the golden folders | `src/router/settings_update.rs` (tests), `tests/contract_golden.rs` |
| `d2r-server` | no production code (properties accept any string; the tray menu reads the translations); the golden replay | `tests/golden_replay.rs`, `d2r-replay/src/index.rs` (test) |
| Front/back interface | the closed value `Language` (`[en, fr]`) and the two `SettingsUpdate` enums; golden files of the new language if the user wants them | `doc/technical/openapi.yaml` and `backend/testdata/openapi.yaml` (identical), `backend/testdata/golden/` |
| Front end | `locales/<code>.ts`, `LANGUAGES`; class abbreviations and class names; status-icon patterns; tests | `src/locales/`, `src/i18n.ts`, `src/classIcons.ts`, `src/itemBadges.ts`, `src/i18n.test.ts`, `src/components/SettingsDialog.test.ts`, `src/classIcons.test.ts`, `src/itemBadges.test.ts` |
| Installer | language combo boxes and command-line values (`/LANGUAGE=`, `/ITEMLANGUAGE=`); optionally the wizard's own language | `installer/windows/D2RSaveManager.iss` |
| User guide | settings and variables, search examples; the PDF stays in English | `doc/functional/user-guide.md`, `frontend/public/user-guide.pdf` |

## What happens today with an unknown language code

Read from the code (2026-12-17):

| Where the code comes from | What the code does | Result |
|---|---|---|
| `settings.json` (`language`, `itemLanguage`), read at start-up | `settings::apply` (`backend/crates/d2r-app/src/settings.rs:527-534`) calls `Language::parse` (`backend/crates/d2r-core/src/language.rs:21-27`): French if the value starts with `fr` regardless of case, **English otherwise**. A blank `itemLanguage` keeps the default (`en`), but a blank `language` is parsed too, so it gives English, not the default `fr` | `"de"` is used as English, without a log line; the file keeps `"de"` until the next write of the settings, which writes `"en"` (`Language::key()`, `backend/crates/d2r-infra/src/json_settings_store.rs:128-129`) |
| Properties / variables `d2r.language`, `D2R_LANGUAGE`, `d2r.item-language`, `D2R_ITEM_LANGUAGE` | `AppSettings::new` (`settings.rs:192-198`): same `Language::parse`; a blank item language gives `en` | English; covered by the test `invalid_configured_values_fall_back_to_the_defaults` (`settings.rs:766`, `language: "de"` → `En`) |
| `PUT /api/settings` (`language`, `itemLanguage`) | `settings_update.rs:37-38` → `language_update` (`settings.rs:519-523`): blank = unchanged, anything else `Language::parse` | **Not refused**: `"de"` is saved as `en` (200). The contract (`SettingsUpdate`, `enum: [en, fr, null]`) is stricter than the server: it is only checked against the golden exchanges, never at run time |
| Responses (`Status`, `Settings`, `ScanRun`) | serde of the `Language` enum (`rename_all = "lowercase"`) | only `en` or `fr` can be sent |
| `history/scans.json` written by a newer version that knows the code, read by an older one (downgrade) | `ScanRecord.language` / `item_language` are deserialised as `Language` (`backend/crates/d2r-app/src/history/scan_history.rs:78-80`); an unknown value makes the file unreadable; `Guarded::loaded` (`history/guarded.rs:12-17`) logs a warning and **starts the history empty** | scan history lost on a downgrade (the file is rewritten at the next scan) |
| Game string tables | `Entry::text` (`backend/crates/d2r-core/src/string_table.rs:26-31`) has a wildcard arm `_ => &self.en`: any language other than French reads the English column; French with an empty `frFR` also falls back to English | a language added to `Language` without its table column shows English game texts, **with no compile error** |
| Front end, interface language | `lang` (`frontend/src/i18n.ts:34-37`): `store.status.language`, else the `lang` key of `localStorage` (written by `refreshStatus`, `store.ts:77`); a code not in `LANGUAGES` gives **`fr`** (`isLang`, `i18n.ts:29-31`) | French interface; in practice only the `localStorage` value can be unknown (a downgrade), the backend sends only `en` / `fr` |
| Front end, item language | `itemLang` (`i18n.ts:40-43`): a code not in `LANGUAGES` gives **`en`** | English search examples and item-card labels |
| Front end, a key missing from a dictionary | `translate` (`i18n.ts:47-51`): `messages[key] ?? key` | the key itself is shown (cannot happen with the typed dictionaries, see step F1) |
| Installer, `/LANGUAGE=de`, `/ITEMLANGUAGE=de` or a previous value | `CreateLangPage` (`installer/windows/D2RSaveManager.iss:309`, `:313`) selects French only for `'fr'`, else English; `LangKey` (`:202-205`) writes `'fr'` for index 1, else `'en'` | English selected and written to `settings.json` |
| Status icons of an item in another item language | the patterns of `frontend/src/itemBadges.ts` (`SKILL_TAB` `:60`, `RESIST_PATTERNS` `:111-117`, `CHARM_STATS` `:172` and following) match only the English and French texts | no resistance, charm-stat or skill-tab icon: the property is shown as plain text |
| Class name inside a property (`classIndexFromName`, `frontend/src/classIcons.ts:37-52`) | prefixes of the English and French class names (`sorcer` / `sorcier`, `warlock` / `demonist`…) | `-1`: no class icon on a grand charm's skill-tab badge, the class kept in the text |

## Before starting: decisions to ask the user

- *Decision* **Code of the language**: the key written in `settings.json`, in the API and in the `LANGUAGES` list. Today `en` / `fr`, two lower-case letters. The game distinguishes variants (`esES` / `esMX`, `zhTW` / `zhCN`, `ptBR`): choose one key per variant (`es`, `mx`…), and remember `Language::parse` matches a **prefix** (step B1).
- *Decision* **Interface, items or both**: the front end offers every language of `LANGUAGES` in **both** lists of the settings (`SettingsDialog.vue:79` and `:85` loop over the same `LANGUAGES`). Offering a language for one list only means splitting this list (a new field of `LanguageDef`, for example `interface: boolean`), which is a front-end change of its own.
- *Decision* **Golden files of the new language** (`api/<code>/`, `describe/<code>/`, `describe/stats/<code>.json`): about 172 API files and 410 KB of stats per language. Recommended, because they are the only check of every text of the language; they need the user's approval like any new test data.
- *Decision* **Installer wizard**: whether the setup itself is also offered in that language (an Inno Setup `.isl` file and the `CustomMessages` of the language), or only the combo boxes get the new entry.
- *Decision* **Who translates** the ~650 interface keys and the ~200 backend keys, and who reviews them: the procedure assumes the translation is supplied or approved by the user.

## Step-by-step procedure

Order: backend core (enum, texts, game column), then the contract and golden files, then the front end, then the installer and the documents. Each step: test first (red, through the runner), then the code (green), then refactor.

### B1. The `Language` enum (`backend/crates/d2r-core/src/language.rs`)

1. **Tests first**, in the `tests` module of `language.rs`:
   - extend `a_language_is_written_in_json_as_its_key_and_read_back` to loop over `Language::ALL` instead of `[En, Fr]`, so it covers the new variant;
   - extend `a_value_starting_with_fr_regardless_of_case_is_french_and_any_other_english` (rename it, for example `a_value_starting_with_a_language_key_is_that_language_and_any_other_english`): `parse("de") == De`, `parse("DE-at") == De`, `parse(" de") == En` (no trim, like `" fr"` today), `parse("xx") == En`;
   - extend `the_key_of_a_language_is_its_lower_case_name`: `De.key() == "de"`.
2. **Code**:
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

   pub fn parse(value: &str) -> Language {
       let value = value.to_lowercase();
       Language::ALL
           .into_iter()
           .find(|language| *language != Language::En && value.starts_with(language.key()))
           .unwrap_or(Language::En)
   }

   pub fn key(self) -> &'static str {
       match self {
           Language::En => "en",
           Language::Fr => "fr",
           Language::De => "de",
       }
   }
   ```
   - **Add the variant at the end.** The scan fingerprint uses the discriminant (`languages.ui as i64`, `backend/crates/d2r-app/src/scan/snapshot.rs:530-533`, expected values in the test `the_fingerprint_of_an_empty_folder_comes_from_its_path_its_languages_and_its_misc_items`, `snapshot.rs:984`): inserting a variant before `Fr` changes the fingerprint (and the revision) of the existing languages and breaks that test.
   - The serde name comes from `rename_all = "lowercase"` (`De` → `"de"`). A key that is not the lower-case variant name (`zh-tw`) needs `#[serde(rename = "zh-tw")]` on the variant, and `key()` must return the same string (the JSON round-trip test checks it).
   - The prefix rule: two keys where one is a prefix of the other (`pt` and `pt-br`) cannot both be recognised by `starts_with`; choose distinct keys or test the longest key first.
   - The `match` in `key()` is exhaustive: the compiler points at it. Other exhaustive matches it will point at: `translations::file` (step B2), the test helpers `golden_describe.rs:154-157` and `golden_describe_stats.rs:26-29` (step C2). It will **not** point at `string_table::Entry::text` (wildcard arm, step B3).
3. `Language::ALL` drives, with no other change: the loading of the translation files (`translations::TEXTS`), the four translation tests (step B2) and the recognition of a saved default git message (`AppSettings::new`, `settings.rs:232-241`).

### B2. The application's own texts (`backend/crates/d2r-core/translations/<code>.json`)

1. **Create the file**: copy `translations/en.json` to `translations/<code>.json` and translate every value. Rules checked by the tests of `d2r_core::translations` (`backend/crates/d2r-core/src/translations.rs`, module `tests`), which already loop over `Language::ALL`:
   - same keys as `en.json`, **in the same order** (`every_language_has_the_keys_and_the_parameters_of_english_in_order`);
   - same `{parameters}` in each text, every `{` closed (same test, through `parameters`);
   - keys sorted, no duplicate (`the_keys_of_a_file_are_sorted_without_duplicate`);
   - every key of `en.json` written as a literal in `crates/*/src` (`every_key_is_used_by_the_sources`; unaffected, as a new language adds no key).
   These four properties are those `CLAUDE.md` names ("same keys, same `{parameters}`, keys sorted, each key used as a literal").
   - Typography: composed messages carry the spacing of the language (`en.json` writes `{file}: {reason}`, `fr.json` `{file} : {reason}`).
   - `git.defaultMessage` is the default commit message of the language; its `{date}`, `{time}`, `{trigger}` placeholders must stay (the settings recognise any language's default message and replace it when the language changes, `settings.rs:232-241` and `:291-296`).
   - Texts without words stay in the code (`HC` / `SC`, `?`, `{path}: {reason}`), see [architecture.md](../technical/architecture.md).
2. **Register it** in `translations::file` (`translations.rs:25-30`):
   ```rust
   Language::De => include_str!("../translations/de.json"),
   ```
3. **Test**: add the new language to `a_text_is_looked_up_by_its_key_in_the_language_asked_for` (`text(De, "location.inventory") == "Inventar"`).
4. The tray menu, the export (sheet names, headers, file name), the history details, the error messages and the location labels take their texts from this file: nothing else to change in `d2r-app`, `d2r-infra`, `d2r-http` or `d2r-server`.

### B3. The game's texts: one more column in the string tables

Needed for the item language, and for the interface language's class, mercenary, quest and waypoint names.

1. **Get the strings** from the source used for the existing tables (D2ItemToolkit `data/d2r/strings/`, see [game-data-update.md](game-data-update.md#sources-of-the-game-tables)), for the **same game version** as the embedded tables (otherwise the English and French columns change too: that is a game-data update, done separately). The game's string files have one column per game locale (`enUS`, `deDE`, `esES`, `esMX`, `itIT`, `jaJP`, `koKR`, `plPL`, `ptBR`, `ruRU`, `zhCN`, `zhTW`, `frFR`; check the header of the source file).
2. **Rebuild the nine files** of `backend/crates/d2r-core/donnees/strings/` (`item-names.json`, `item-modifiers.json`, `item-nameaffixes.json`, `item-runes.json`, `skills.json`, `ui.json`, `mercenaries.json`, `quests.json`, `levels.json`): keep exactly the same objects, in the same order, with `id`, `Key`, `enUS`, `frFR` **plus the new column** (`deDE`), compact UTF-8 JSON without BOM. `quests.json` and `levels.json` keep only the 27 quest titles (`qstsa<act>q<n>`) and the 39 waypoint areas, matched on their `enUS` value as before. There is no script for this reduction in the repository: write a throw-away one in the scratchpad, and check with `git diff --stat` that only the new column was added (`enUS` / `frFR` values unchanged: compare the files with the new column removed against the committed ones).
3. **Tests first** (`backend/crates/d2r-core/src/string_table.rs`, module `tests`):
   - `text_in_the_asked_language`: an entry with a German text returns it for `Language::De`;
   - the fallback test (`StringTable::parse` with an absent or `null` `frFR`): an absent or `null` `deDE` gives an empty text and `text(De)` falls back to English;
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
       match language {
           Language::Fr if !self.fr.is_empty() => &self.fr,
           Language::De if !self.de.is_empty() => &self.de,
           _ => &self.en,
       }
   }
   // in StringTable::parse:
   de: text_of(&object["deDE"]),
   ```
   Every `Entry { … }` literal of the tests (`string_table.rs`, `fn entry`) gets the new field. With three languages or more, a map from `Language` to text (or an array indexed by position in `Language::ALL`) avoids one field per language; that is a refactoring to agree on with the user.
5. **Markup of the game strings**: the describer handles the gender tags of the game generically (`[ms]`, `[fs]`…: a `[` followed by two lower-case ASCII letters and `]`, `backend/crates/d2r-core/src/describe/text_format.rs`) and removes the colour codes. Look through the new column for markup the French one does not use (other tag shapes, `%` placeholders in another order): anything unknown would show raw in a name or property. The golden describe files of step C2 make it visible.
6. **Binary size**: each column adds the size of its texts to the embedded tables (today about 780 KB for the nine files with two columns). Mention the growth to the user.
7. Nothing else reads a language column directly (no access to `entry.en` / `entry.fr` outside `Entry::text`, checked 2026-12-17). The item-move code describes items in `Language::En` on purpose (`item_move/move_service.rs:902`, `item_move/save_items.rs:155`): leave it.

### B4. Settings, storage, HTTP, server: tests only

No production code changes (the language is parsed in one place, `Language::parse`, and written with `Language::key()` / serde), but add tests that pin the new language down:

| Crate / file | Test to add |
|---|---|
| `d2r-app/src/settings.rs` (tests) | a configured `language: "de"` and `item_language: "de"` give `De` / `De`; a stored `settings.json` holding `"de"` is applied; `settings.update(&SettingsUpdate { language: Some(De), .. })` replaces the default git message with the German one (pattern of `a_change_of_language_replaces_the_default_message_but_never_a_custom_one`) |
| `d2r-infra/src/json_settings_store.rs` (tests) | settings in `De` are written as `"language" : "de",` (one key per line, `\r\n`, the format the installer reads back) |
| `d2r-infra/src/xlsx_writer.rs` (tests, `:288`) | replace the loop `[Language::En, Language::Fr]` by `Language::ALL` |
| `d2r-http/src/router/settings_update.rs` (tests) | `PUT /api/settings` with `{"language":"de","itemLanguage":"de"}` passes `Some(Language::De)` for both |
| `d2r-http/src/views/state.rs` (tests) | a `Status` in `De` is written `"language":"de"` |
| `d2r-server/src/config.rs` (tests) | optional: `D2R_LANGUAGE=de` reaches `ConfiguredSettings.language` as `"de"` (the property takes any string) |

### C1. Contract (`openapi.yaml`)

In `doc/technical/openapi.yaml`, then copied to `backend/testdata/openapi.yaml`:

- `components/schemas/Language`: `enum: [en, fr, de]`;
- `SettingsUpdate.language` and `SettingsUpdate.itemLanguage`: `enum: [en, fr, de, null]`;
- `info.version` is not changed (the release does it).

Check that both copies are identical: `cmp doc/technical/openapi.yaml backend/testdata/openapi.yaml`. The contract test (`backend/crates/d2r-http/tests/contract_golden.rs`) validates every golden exchange against it.

### C2. Golden files of the new language (if the user approved them)

The golden tests list the languages explicitly; extend each one, then let the update mode write the files:

| Test | Change |
|---|---|
| `backend/crates/d2r-core/tests/golden_describe.rs` | arm `Language::De => "de"` of `check` (`:154-157`); one test per reference save and per language (`eikar_matches_its_german_golden_file`…, the existing ones go two by two, `:161-249`) |
| `backend/crates/d2r-core/tests/golden_describe_stats.rs` | arm of `golden_path` (`:26-29`) and a test `check(Language::De)` (next to the two at `:173-181`) |
| `backend/crates/d2r-app/tests/golden_api.rs` | a test `check(Language::De, "de")` (`:460-468`) |
| `backend/crates/d2r-server/tests/golden_replay.rs` | a test `replay_language("de")` (`:179-187`) |
| `backend/crates/d2r-http/tests/contract_golden.rs` | `["en", "fr", "de"]` in `golden_exchanges` (`:26`) |
| `backend/crates/d2r-replay/src/index.rs` | `["en", "fr", "de"]` in `the_index_names_each_golden_file_of_each_language_once` (`:191`) |
| `backend/crates/d2r-app/src/error_messages.rs` | the `golden!` macro and `assert_golden` take `[(Language, &str); 2]` (`:395-430`): make it 3, with the `api/de/` file |

Then:

1. Create `backend/testdata/golden/describe/de/` (empty) and `backend/testdata/golden/api/de/` holding, for each of the 172 names of `API_REQUESTS` (`d2r-replay`), a file with only its `request` (copy the `request` part of the `en/` file): the update mode writes the `response` (see `backend/testdata/golden/README.md`).
2. Regenerate: `cd backend && D2R_GOLDEN_UPDATE=1 WSLENV="D2R_GOLDEN_UPDATE/w:$WSLENV" cargo.exe test --workspace --no-fail-fast`, a second time if a read-only test failed before its writer (through the runner).
3. Review: `git diff --stat backend/testdata/golden` must show **only new files** under `de/` (and `describe/stats/de.json`); any change under `en/` or `fr/` is a bug (most likely a `Language` variant inserted before `Fr`, or a table rebuilt from another game version). Read the new files: names, properties, set bonuses, quest titles, error messages; look for English left over (missing `deDE` values fall back to English) and for raw markup (`[xx]`, `%d`).
4. Update `backend/testdata/golden/README.md` (the folders and the "started once in `en` and once in `fr`" sentence).

### F1. The front-end dictionary (`frontend/src/locales/<code>.ts`)

1. Copy `frontend/src/locales/fr.ts` to `frontend/src/locales/de.ts` (the French file already has the shape of a non-reference language: `messages: Record<Key, string>`, so `vue-tsc` refuses a missing or extra key) and fill in:
   - `name`: the name of the language **in that language** (`'Deutsch'`), shown in both lists of the settings;
   - `locale`: the BCP 47 locale of numbers and dates (`'de-DE'`), used by `formatNumber`, `formatDate`, `formatBytes`, `formatDuration`, `BackupRestore.vue:34` and the name sort of `CharactersView.vue:175-176`;
   - `messages`: every key of `en.ts`, translated, same `{param}` placeholders, no empty text. Keys with a singular variant (`…One`, chosen by the caller when the number is 1) exist because `t()` has no plural rule: a language with more plural forms (Polish, Russian) cannot be expressed with these keys alone; that would be a change of `t()` to agree on with the user. The `userGuide` key says the PDF is in English (keep saying so);
   - `searchExamples`: the clickable examples of the Items tab, in the **item** language. The test expects the first one to find the unique Harlequin Crest by its game name in that language (take it from `item-names.json`, key `Harlequin Crest`, column `deDE`), and the list mirrors the English one: a word, an alternative (`ber|jah`), a quoted phrase taken from a real property text, several words, two attributes, an exclusion (`-normal rune`); check each one finds items on the reference saves;
   - `byteUnits`: four size units (byte, kilo, mega, giga) of the language.
2. **Tests first** (`frontend/src/i18n.test.ts`):
   - `liste des langues` / `donne pour chaque langue son nom dans sa propre langue et sa locale` (`:104-109`): add `['de', 'Deutsch', 'de-DE']`;
   - `propose des exemples de recherche dans chaque langue des objets` and `le premier exemple cherche l'unique Harlequin Crest` (`:89-97`): the German examples;
   - `formats` (`:130-170`): the thousands separator and the date of the new locale (`settings('de')`);
   - the parity test (`traduit dans chaque langue toutes les clés de l'anglais…`, `:111-120`) and the examples / units test (`:122-127`) loop over `LANGUAGES`: nothing to change, they cover the new file at once.
   - `frontend/src/components/SettingsDialog.test.ts` (`:39-51`): the two lists offer `['de', 'Deutsch']`.
3. **Code**: `frontend/src/i18n.ts`, `import de from './locales/de'` and `export const LANGUAGES = { en, fr, de }` (the order of the object is the order of the lists). `Lang`, the types of `api.ts` (`Status.language`, `Settings.itemLanguage`…), the `<option>`s of `SettingsDialog.vue` and the examples of `ItemsView.vue:178` derive from it: never write the list of codes anywhere else (`'fr' | 'en'` is forbidden, `CLAUDE.md`). The defaults (`'fr'` for the interface, `'en'` for the items, `i18n.ts:36` and `:42`) do not change.

### F2. Class abbreviations and class names (`frontend/src/classIcons.ts`)

1. `CLASS_ABBR` (`:8-11`) is keyed by language and indexed with the interface language (`CharacterCard.vue:53`, `CharacterDetail.vue:355`): with `de` in `LANGUAGES`, `vue-tsc` fails until it has a `de` entry, eight abbreviations in class order (Amazon, Sorceress, Necromancer, Paladin, Barbarian, Druid, Assassin, Warlock). **Test first** in `classIcons.test.ts`.
2. `CLASS_NAMES` (`:37-46`, read by `classIndexFromName`, `:49-52`): the start of each class name in every language, normalised (no accents, lower case, `normalizeSearchText`). It recognises the class inside an item property (`classIndexFromName`, used by the grand-charm badge of `itemBadges.ts:71`). Add the prefixes of the new language's class names as the game writes them in properties (`(Nur Zauberin)`), taken from `ui.json` / `item-modifiers.json`. **Test first**: `classIndexFromName('Zauberin') === 1`. The type `string[][]` does not force this: a missing prefix silently gives `-1`.

### F3. Status icons that read property texts (`frontend/src/itemBadges.ts`)

The status icons recognise property texts by regular expressions holding the English and the French text; a new **item** language needs its own alternative in each, or its items get no icon:

| Constant | What it matches | Example of the English / French alternatives |
|---|---|---|
| `SKILL_TAB` (`:60`) | `+N to … Skills (Class Only)`, group 1 the class | `(?:Only\|uniquement)` |
| `RESIST_PATTERNS` (`:111-117`) | fire, cold, lightning, poison and all resistances, the value in the named group `n` or `n2` | `Fire Resist \+(?<n>\d+)%` / `Résistance au Feu\s*:\s*\+(?<n2>\d+)%` |
| `CHARM_STATS` (`:172` and following) | minimum and maximum damage, enhanced damage, attack speed, cast rate, life, mana | `\+(?<n>\d+) to Life` / `\+(?<n2>\d+) aux points de vie` |

Take each text from the German describe golden files (step C2) or from `item-modifiers.json` (`deDE`), never by guess: word order, spacing before `:` and `%`, and the apostrophe (`'` or `’`) differ between languages. A named group may appear only once per alternative: use a third name (`n3`) and read it where `n` / `n2` are read. **Tests first** in `itemBadges.test.ts`: one property of each kind, in the new language, gets its icon and its value.

### F4. Search text

Nothing is language-specific in the search: the backend normalises (`d2r_core::search::normalize`, `backend/crates/d2r-core/src/search.rs:22-28`: NFD, every combining mark removed, Unicode lower case, `’` → `'`, no-break space → space) and matches each term against the **start of a word** (`matches`, `:119-126`); the front-end filters do the same (`frontend/src/searchText.ts`). This suits Latin, Greek and Cyrillic scripts. Pitfalls to report to the user before adding such a language:

- Japanese: removing marks also removes the voicing marks (`が` → `か`), so a search finds more than asked;
- Chinese and Japanese write no spaces between words: a term only matches at the start of a run of letters, so searching a word in the middle of a name finds nothing;
- Korean: NFD splits the syllables into jamo, harmless as both sides are normalised alike.

### I1. Installer (`installer/windows/D2RSaveManager.iss`)

1. Header comment (`:6`): `/LANGUAGE=en|fr|de  /ITEMLANGUAGE=en|fr|de`.
2. `CreateLangPage` (`:298-315`): `SetArrayLength(Langs, 3)`, `Langs[2] := 'Deutsch';`; replace the two `if Initial(…) = 'fr' then I := 1 else I := 0` by a function that turns a key into an index (`en` 0, `fr` 1, `de` 2, unknown 0), so `/LANGUAGE=de` and a previous `de` are kept.
3. `LangKey` (`:202-205`): index 2 → `'de'` (a `case` on `Combo.ItemIndex`).
4. `IsSetupKey` and the lines written to `settings.json` (`:475-494`) do not change: the keys are the same, only the value is new.
5. *Decision* wizard language: a `[Languages]` entry (`Name: "german"; MessagesFile: "compiler:Languages\German.isl"`) and a `german.<name>=` line for every `CustomMessages` entry (section `[CustomMessages]`, `:57` to the `[Code]` section).
6. Pitfalls of the `.iss` (`CLAUDE.md`): `//` comments in `[Code]`, no continuation line starting with `[`. Build with `installer/windows/build.sh`; **never run the setup on the user's machine without their consent**.

## Checks

1. Rust, through `rust-test-runner`: `cd backend && cargo.exe xtask verify --without-mutants` (fmt, clippy with `unreachable_pub`, tests, 100% line and branch coverage, `cargo deny`).
2. Front end, through `frontend-test-runner`: `cd frontend && npm run test:coverage` and `npm run build` (`vue-tsc` is the check that every dictionary and `CLASS_ABBR` have the new language).
3. `cmp doc/technical/openapi.yaml backend/testdata/openapi.yaml`.
4. A run on a **copy** of the saves, never the real ones: temporary `settings.json` (its folder is the data folder), a port other than 8080, no tray icon, a copy of `frontend/dist/`:
   ```bash
   cargo.exe run --release -p d2r-server -- --d2r.saves-dir='C:\path\to\copy' \
     --d2r.settings-file='C:\path\to\tmp\settings.json' --d2r.port=18192 --d2r.tray=false \
     --d2r.web-dir='C:/path/to/copy-of-dist/' --d2r.language=de --d2r.item-language=de
   ```
   Stop it with `--quit` and **the same `--d2r.settings-file`** (the instance is found by its data folder). From WSL, use `/mnt/c/Windows/System32/curl.exe` to reach it.
5. In the browser: both lists offer the new language; switching the item language rescans (`RG-LANG-01`); class names, mercenary, quests and waypoints in the interface language; item names, properties, set bonuses and the Skills tab in the item language; each search example finds items; status icons on charms, rings and resistances; dates, numbers and sizes formatted by the locale; the export (sheet names, headers, file name); an error message (for example `GET /api/character?name=Nobody`, 404 `NOT_FOUND`) in the interface language.
6. Compare a few items with the game set to that language (names, property wording, gender agreement of magic and rare names).

## Documents to update

| Document | What to write |
|---|---|
| [functional-specification.md](../functional/functional-specification.md) | `EF-LANG-01` ("English or French" → the list of languages, for which setting); `EF-RECH-02` if a search pitfall applies |
| [user-guide.md](../functional/user-guide.md) | "Languages" (features), the Languages step of getting started, the search examples, the table of variables (`D2R_LANGUAGE` / `D2R_ITEM_LANGUAGE` values), troubleshooting; retake the settings screenshot only if it shows the lists open; regenerate the PDF (`npm run user-guide:pdf`), which stays in English |
| [configuration.md](../technical/configuration.md) | allowed values of `d2r.language` / `d2r.item-language` and of the settings; the default git message of the new language |
| [api.md](../technical/api.md), [data-model.md](../technical/data-model.md) | the values of `Language` (with `openapi.yaml`, step C1) |
| [storage.md](../technical/storage.md) | the values of `language` / `itemLanguage` in `settings.json` and `history/scans.json`; the downgrade effect on the scan history |
| [frontend.md](../technical/frontend.md) | the i18n paragraph (`LANGUAGES`, the list of languages, `CLASS_ABBR` / `CLASS_NAMES`, the `itemBadges.ts` patterns); "Adding a language" should link to this procedure |
| [architecture.md](../technical/architecture.md) | the translations paragraph ("Adding a language") links to this procedure; the string table columns |
| [business-rules.md](../functional/business-rules.md) | the language column read from the game tables, and the fallback to English of an empty text (source: the string tables) |
| [windows-installer.md](../installation/windows-installer.md) | the values of `/LANGUAGE=` and `/ITEMLANGUAGE=`, the wizard languages |
| [game-data-update.md](game-data-update.md) | the string tables keep one more column (the reduction of step B3) |
| `backend/testdata/golden/README.md` | the golden folders of the new language |
| `README.md` | the summary ("in English or French") and the sources and licences if a new source is used |
| `CLAUDE.md` | the i18n and "Two languages" conventions ("the game tables only hold `enUS` / `frFR`") |

## Pitfalls

- **Two languages, two arguments**: `Languages { ui, items }` in the backend, `t()` / `tItem()` on the front end. A label of an item's card goes through `tItem()`; class, mercenary, quest and waypoint names are game texts in the **interface** language. Do not mix them.
- **Silent fallbacks**: `Language::parse` (unknown → English), `Entry::text` (wildcard → English), `classIndexFromName` (→ `-1`), the `itemBadges.ts` patterns (no match → no icon). The compiler only points at the exhaustive matches (`Language::key`, `translations::file`, the golden test helpers) and `vue-tsc` at `Record<Key, string>` and `CLASS_ABBR`: the rest is caught only by the tests you write first and by the golden files.
- **Variant order**: append the new variant at the end of `Language` (fingerprint and revision of the existing languages).
- **Translation files**: same order as `en.json`, keys sorted, same `{parameters}`: a key added later goes into every file in its sorted place.
- **Golden files**: an unexpected difference under `en/` or `fr/` is a bug; a key added to a golden JSON written by a test goes in its alphabetical place (`CLAUDE.md`).
- **Contract stricter than the server**: `PUT /api/settings` accepts any string and reads an unknown one as English; the enum of `openapi.yaml` must still list the new code or the golden exchanges in that language fail the contract test.
- **Same game version**: rebuilding the string tables from a newer source than the embedded tables changes English and French texts too; keep the two operations apart.
- **Plurals**: `t()` has a singular key (`…One`) and a plural one; languages with more forms need a change of `t()` (and of the backend texts, which have no plural rule either).
- **Scripts without spaces or with meaningful marks** (CJK): the accent-insensitive, word-start search does not fit them as is.
- **`settings.json` format**: one key per line, non-ASCII escaped, `\r\n`; the installer rewrites the `language` and `itemLanguage` lines itself.
- **Windows only, no `unsafe`**: no change of platform code is needed for a language; keep the log messages in English.

## Checklist

- [ ] Decisions asked: code, interface and / or items, golden files, installer wizard, translator.
- [ ] B1 `Language`: variant at the end, `ALL`, `key`, `parse`, serde name; tests.
- [ ] B2 `translations/<code>.json` complete (order, sorted, parameters) and registered in `translations::file`.
- [ ] B3 string tables rebuilt with the new column from the same game version; `Entry` and `Entry::text`; tests.
- [ ] B4 tests of settings, storage, HTTP, export in the new language.
- [ ] C1 `openapi.yaml` (×2, `cmp`): `Language` and `SettingsUpdate` enums.
- [ ] C2 golden tests extended, files generated, `git diff` only adds the new folder, files read.
- [ ] F1 `locales/<code>.ts`, `LANGUAGES`, tests of `i18n.test.ts` and `SettingsDialog.test.ts`.
- [ ] F2 `CLASS_ABBR` and `CLASS_NAMES`; F3 `itemBadges.ts` patterns; tests.
- [ ] I1 installer combo boxes, keys, header comment (and wizard language if decided).
- [ ] Runners green: `cargo xtask verify --without-mutants`, `npm run test:coverage`, `npm run build`.
- [ ] Run on a copy in the new language, compared with the game; stopped with `--quit` and the same settings file.
- [ ] Documents updated (table above), user guide PDF regenerated.
