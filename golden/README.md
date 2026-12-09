# Golden files

Frozen output of the Java backend on the reference saves (`backend/src/test/resources/saves/`: 7 `.d2s` and 1 `.d2i`). The Rust backend must produce the same files, character for character, after the normalisations described below for `api/` (see `doc/migration/migration-plan.md`, steps 0, 2 and 3).

## Content

One `<save>.json` file per reference save (`Lydia.d2s.json`, `ModernSharedStashSoftCoreV2.d2i.json`…) in each folder:

- `parse/`: raw reading, without description.
  - `.d2s`: all the public fields of `ParsedCharacter` (version, class, level, flags, gold, `lastSaveTime` read from the file…), with its item lists `items`, `mercItems`, `corpseItems` and `golemItems`;
  - `.d2i`: `{ "tabs": [...] }`, one `D2iParser.StashTab` per tab (index, type 0 normal / 1 materials / 2 chronicle, gold, error, items);
  - each item: all the public fields of `ParsedItem` (flags, code, position, quality, affixes, defence, durability, quantity, number of sockets, image variant…), its raw properties (`stats`, `setBonusStats`, `runewordStats`: `id`, `layer`, `value`) and its socketed items (`socketed`), described the same way.
- `describe/en/` and `describe/fr/`: the complete `DescribedItem` of each item (all its fields, socketed items included), in the item language `en` or `fr`. The calls are those of `SaveLibrary`: `ItemDescriber.describe(item, language, level)`, where the level is the character's (at least 1) and 99 for a shared stash (`characterLevel` at the top of the file).
  - `.d2s`: `items`, `mercItems`, `corpseItems`, `golemItems`, in the order of the save;
  - `.d2i`: `tabs`, each with `index`, `type` and `items`.
  - This is the output of `ItemDescriber` alone: the `SaveLibrary` processing that follows (quantity of a materials-tab stack taken from the stack size, locations, hidden potions) belongs to the API golden files.
- `describe/stats/en.json` and `fr.json`: the text of each stat of `itemstatcost.txt`, from 0 to 519, through `ItemDescriber.describeStats` (test class `StatsGolden`), in the item language. `stats`: for each id, its `cases` (`characterLevel`, `layer`, `value`, `lines`): values 1, 7, 100 and -5 at layer 0, at level 50 (1, 50 and 99 for the "per level" stats), plus the representative parameter layers at value 7 (classes 0 to 7 and unknown class, skill tabs, known or unknown skills, monsters). `combinations`: 24 lists of stats described together (min / max damage, elemental, poison and its rounding, complete or incomplete groups, merging of two identical stats). The ids 368 to 519, unknown to the game, give `lines: []`. About 410 KB per language, a size accepted by the user on 2026-12-08.

- `api/en/` and `api/fr/`: responses of the real server (see [API responses](#api-responses-api)), interface and items in `en` then in `fr`.

Format of `parse/` and `describe/`: JSON in UTF-8, keys sorted alphabetically, two-space indentation, one value per line, `[]` and `{}` for an empty array or object, non-ASCII characters as they are (only `"`, `\` and control characters are escaped), explicit `null`, `\n` at the end of lines and of the file. This is the output of `serde_json::to_string_pretty` on a `serde_json::Value` (whose keys are sorted), followed by a line feed. No value depends on the machine or on the time (no path, no disk date). `golden/.gitattributes` forces `\n` on checkout, even under Windows with `core.autocrlf`.

## API responses (`api/`)

The `ApiGoldenFilesTest` test launches the complete application (`D2rSaveManagerApplication.main`, like `D2rSaveManagerApplicationTest`), once in `en` and once in `fr` (`--d2r.language` and `--d2r.item-language`), on a copy of the reference saves in a temporary folder, then sends each request of its index (`ApiGoldenFilesTest.requests()`, in that order) and writes one file `api/<language>/<name>.json` per request.

### Server conditions

- **Saves**: the 8 reference saves at the root, plus a copy of `Lydia.d2s` in the archive folder `Archive/` (archived character, namesake of an active one). All have the modification date `2026-01-01T00:00:00Z` (`lastModified`: `1767225600000`).
- **Settings**: saves folder as above, empty database, no `settings.json`, values of `application.properties` except: automatic and live scans disabled (`scanIntervalMinutes` and `liveScanSeconds` at 0), backup of the saves and git disabled. The other values (`muleRegex` `^(Mule|Toto)`, `dailyTime` `22:00`, etc.) are set explicitly, so as not to depend on the `D2R_*` environment variables.
- **Game stopped**: `GameProcess` is replaced by a fake that always answers "stopped" (`gameRunning` and `liveScan` at `false`).
- **A single scan before the last request**: the startup scan (`STARTUP`), awaited before the first request by polling `/api/scans` (which does not trigger a scan). The history therefore contains a single scan, database fully rewritten, until the last request (`POST /api/rescan`), which adds a second one (`MANUAL`).
- **git**: `git` is in the PATH and the temporary folder is not in a repository: `gitRepo` is `{ gitFound: true, repo: null, … }`.
- **Version**: `build` is `1-dev` (`ScanStore.FORMAT` 1, no `pom.properties` outside the jar).

### Requests

- `GET`: `/api/status`, `/api/settings`, `/api/backup`, `/api/backup/runs`, `/api/scans` (with and without bounded pagination), `/api/folders`, `/api/characters` (all, active, `Archive`, unknown folder), `/api/character` for each reference character and the archived one (and a lower-case name), `/api/stashes`, `/api/stash` for each stash (and an unknown stash: `200 []`), `/api/unique` (275, 367, 400), `/api/set` (two owned sets, a set with no copy), `/api/items` (free text, AND, OR, exclusion, expression, unclosed quote, accents and case, owner, lone dash, no result, category, code, quality, scope, owner, ethereal, sockets, three sorts, pagination, negative or beyond-the-end page, combination);
- `GET` errors: unknown character, set, unique; missing required parameter; non-numeric parameter or invalid boolean; unknown route; method not allowed;
- errors of the other verbs, all refused before anything is modified: `PUT /api/settings` (out-of-range values, malformed JSON), `PUT /api/backup` (backup without folder, invalid time, interval, two-line message, relative folder or one inside the saves), `POST /api/characters/move` (no character, unknown or invalid target folder, same folder, unknown character, file already present), `POST /api/folders`, `PATCH /api/folders/{name}`, `DELETE /api/folders/{name}` (existing folder, missing or reserved name, unknown folder, non-empty folder), `POST /api/backup/run` (no backup folder);
- last, `POST /api/rescan`: manual scan, `Status` response with the `MANUAL` trigger. It is the only request that has an effect (one more scan in the history), hence its place.

No `GET` route has a visible side effect here (the first request after a change of folder or language triggers a scan, which does not happen in this test).

### File format

```json
{
  "request": {
    "method": "GET",
    "path": "/api/items",
    "params": { "q": "shako" },
    "body": null
  },
  "response": {
    "status": 200,
    "contentType": "application/json",
    "body": { "...": "..." }
  }
}
```

- `request.params`: request parameters, not encoded, in the order of the query string (the test encodes them in UTF-8, space as `%20`); `{}` without parameters. A parameter with an empty value (`folder=`) is sent as is.
- `request.body`: exact text sent (`Content-Type: application/json`), or `null` (no body). It may be deliberately malformed (`"{"`). `<SAVES_DIR>` in it is replaced by the path of the saves folder before sending.
- `response.status`: HTTP code; `response.contentType`: `Content-Type` header as served (`application/json`).
- `response.body`: the JSON body, re-read then rewritten **in the field order served by Jackson** (no key sorting, unlike `parse/` and `describe/`); `null` values are explicit. Formatting identical to `parse/` and `describe/` (two spaces, one value per line, `[]` / `{}`, non-ASCII as is, final `\n`): it is `serde_json::to_string_pretty` on a `serde_json::Value` built with serde_json's `preserve_order` feature (without it, the keys would be sorted).
- The envelope (`request`, `response` and their fields) has the order above.

The Rust code therefore compares as follows: it sends the described request, re-reads the body of its response as a `serde_json::Value` (`preserve_order`), applies the normalisations below, builds the envelope and compares the text with the file, character for character.

### Normalisations

Only these values are replaced; everything else is served as is.

| Where | Value | Replaced by | Reason |
|---|---|---|---|
| any string of the body | path of the saves folder (`savesDir` of `/api/status`, `/api/settings`, the scans) | `<SAVES_DIR>` (the rest of the string is kept) | temporary folder of the test |
| any `scannedAt` field (`/api/status`), `startedAt` (scans), `timestamp` (Spring errors) | date | `"<TIMESTAMP>"` (string, even in place of a number) | time of the test |
| any `durationMs` field (scans) | duration | `"<DURATION>"` | duration of the scan |
| any `revision` field (`/api/status`) or `fingerprint` (scans) | fingerprint | `"<REVISION>"` | computed from the absolute paths of the files |

The replacement is done by field name, at any depth of the body.

### Notes for the Rust code

- Two error formats coexist: `{ code, message }` (application exceptions, `ApiExceptionHandler`, always `code` then `message`) and `{ timestamp, status, error, path }` (errors that Spring handles itself: missing required parameter, malformed JSON, unknown route, method not allowed; without `message`).
- An invalid numeric or boolean parameter goes through the first format: the message is that of the Java conversion (`For input string: "abc"`, `Invalid boolean value [maybe]`), not translated.
- `GET /api/stash` on an unknown stash returns `200 []`, not an error.
- The field order of a scan (`ScanRun`, JPA entity) is not that of its declarations: Jackson first serves the parameters of its public constructor, in their order (`startedAt` … `errorCount`), then the other properties in alphabetical order (`cachedFiles`, `changed`, `details`, `fullRewrite`, `id`…). The `record`s (all the other DTOs) keep the order of their components.

## Copies for the Rust backend

cargo-mutants tests in a copy of `rust/` alone: the golden files compared by the Rust code are therefore **copied** into `rust/testdata/golden/` (`parse/`, `describe/en|fr/`, `describe/stats/`), byte for byte, as `-text` (`rust/.gitattributes`). They are read by `rust/crates/d2r-save/tests/golden_parse.rs`, `rust/crates/d2r-core/tests/golden_describe.rs` and `golden_describe_stats.rs`. Until the switch-over, any regeneration of one of these golden files is carried over to its copy (check with `cmp`). The API golden files (`api/`) are also copied, into `rust/testdata/golden/api/en|fr/` (the 96 files per language, errors and status included): `rust/crates/d2r-app/tests/golden_api.rs` already compares the 51 successful responses of the read routes there, without HTTP (none contains a marker); the errors, the status and the writes will be compared at step 6, by the HTTP replay. Any regeneration of `golden/api/` is also carried over to this copy. The contract `doc/technical/openapi.yaml` is copied too, into `rust/testdata/openapi.yaml`: `rust/crates/d2r-http/tests/contract_golden.rs` checks every API golden exchange against it and that each operation is exercised; any change to the contract is carried over to this copy (check with `cmp`). The HTTP replay of the API golden files (step 6) goes through the crate `rust/crates/d2r-replay`, which applies the same normalisations as `ApiGoldenFilesTest` and the same request order.

## Generation and verification

The tests `backend/src/test/java/d2r/savemanager/golden/GoldenFilesTest.java` (`parse/`, `describe/`, `describe/stats/`) and `ApiGoldenFilesTest.java` (`api/`, about 7.5 s: two Spring startups) produce these files:

```bash
cd backend && mvn -B -q test -Dtest='GoldenFilesTest,ApiGoldenFilesTest' -Dsurefire.failIfNoSpecifiedTests=false                      # verifies
cd backend && mvn -B -q test -Dtest='GoldenFilesTest,ApiGoldenFilesTest' -Dsurefire.failIfNoSpecifiedTests=false -Dgolden.update=true  # regenerates
```

Without the property, they compare and fail by naming the missing or different file and its first differing line; a file with no reference save or no request in the index also makes them fail (in update mode, it is deleted). They are part of `mvn test` and `mvn verify`; `ApiGoldenFilesTest` is excluded from PIT, like `D2rSaveManagerApplicationTest`.

The API golden files are also validated against the OpenAPI contract [`doc/technical/openapi.yaml`](../doc/technical/openapi.yaml) by `OpenApiContractTest` (same package, without Spring, excluded from PIT): each exchange must respect the operation of its method and path (request, HTTP code, Content-Type, body, the normalisation markers being replaced by a value of the right type), and each operation of the contract must be exercised by at least one golden file, with no exception.

## Rule

Regenerate only after an **intended** change to the Java code (a fix to reading or description, a change to the API), and the diff of the golden files is reviewed before the commit: each changed line must be explained by that change. An unexpected difference is a bug, not a reason to regenerate.
