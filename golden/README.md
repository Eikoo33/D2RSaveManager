# Golden files

Frozen reference outputs on the reference saves (7 `.d2s` and 1 `.d2i`, copied into `backend/testdata/saves/`): raw reading, item description and API responses. The Rust backend must produce them character for character, after the normalisations described below for `api/`. They were produced on 2026-12-08 by the former backend, which was the reference of the migration (see `doc/migration/migration-plan.md`, steps 0, 2 and 3).

## Status: frozen reference data owned by the Rust

The program that produced these files is gone from the documentation and awaiting deletion: they **can no longer be regenerated**. They are now frozen reference data, owned by the Rust backend:
- the Rust tests read the **copies** in `backend/testdata/golden/` (`parse/`, `describe/en|fr/`, `describe/stats/`, `api/en|fr/`), because cargo-mutants tests a copy of `backend/` alone; the files of `golden/` at the root and their copies stay identical, byte for byte (check with `cmp`);
- a difference between the Rust output and a golden file is a bug of the Rust, not a reason to edit the file;
- a golden file is only changed after an **intended** change of the output, decided with the user, by editing the copy in `backend/testdata/golden/` and the root file together, and the diff is reviewed line by line before the commit. A Rust `--update` mode that regenerates them is planned by step 9 of the migration plan (increment 7, "golden files owned by the Rust"), after which the root `golden/` folder goes.

The same rule holds for the API contract: `doc/technical/openapi.yaml` and its copy `backend/testdata/openapi.yaml` stay identical (check with `cmp`); any change to the contract is made to both.

## Content

One `<save>.json` file per reference save (`Lydia.d2s.json`, `ModernSharedStashSoftCoreV2.d2i.json`…) in each folder:

- `parse/`: raw reading, without description.
  - `.d2s`: all the fields of the character read (version, class, level, flags, gold, `lastSaveTime` read from the file…), with its item lists `items`, `mercItems`, `corpseItems` and `golemItems`;
  - `.d2i`: `{ "tabs": [...] }`, one entry per tab (index, type 0 normal / 1 materials / 2 chronicle, gold, error, items);
  - each item: all its fields read (flags, code, position, quality, affixes, defence, durability, quantity, number of sockets, image variant…), its raw properties (`stats`, `setBonusStats`, `runewordStats`: `id`, `layer`, `value`) and its socketed items (`socketed`), described the same way.
- `describe/en/` and `describe/fr/`: the complete `DescribedItem` of each item (all its fields, socketed items included), in the item language `en` or `fr`, described at the character's level (at least 1) and at level 99 for a shared stash (`characterLevel` at the top of the file).
  - `.d2s`: `items`, `mercItems`, `corpseItems`, `golemItems`, in the order of the save;
  - `.d2i`: `tabs`, each with `index`, `type` and `items`.
  - This is the output of the description alone: the processing of the scan that follows (quantity of a materials-tab stack taken from the stack size, locations, hidden potions) belongs to the API golden files.
- `describe/stats/en.json` and `fr.json`: the text of each stat of `itemstatcost.txt`, from 0 to 519, in the item language. `stats`: for each id, its `cases` (`characterLevel`, `layer`, `value`, `lines`): values 1, 7, 100 and -5 at layer 0, at level 50 (1, 50 and 99 for the "per level" stats), plus the representative parameter layers at value 7 (classes 0 to 7 and unknown class, skill tabs, known or unknown skills, monsters). `combinations`: 24 lists of stats described together (min / max damage, elemental, poison and its rounding, complete or incomplete groups, merging of two identical stats). The ids 368 to 519, unknown to the game, give `lines: []`. About 410 KB per language.
- `api/en/` and `api/fr/`: responses of the real server (see [API responses](#api-responses-api)), interface and items in `en` then in `fr`.

Format of `parse/` and `describe/`: JSON in UTF-8, keys sorted alphabetically, two-space indentation, one value per line, `[]` and `{}` for an empty array or object, non-ASCII characters as they are (only `"`, `\` and control characters are escaped), explicit `null`, `\n` at the end of lines and of the file. This is the output of `serde_json::to_string_pretty` on a `serde_json::Value` (whose keys are sorted), followed by a line feed. No value depends on the machine or on the time (no path, no disk date). `golden/.gitattributes` forces `\n` on checkout, and the copies are `-text` (`backend/.gitattributes`).

Read by: `backend/crates/d2r-save/tests/golden_parse.rs` (`parse/`), `backend/crates/d2r-core/tests/golden_describe.rs` and `golden_describe_stats.rs` (`describe/`), `backend/crates/d2r-app/tests/golden_api.rs` (successful responses of the read routes, without HTTP), `backend/crates/d2r-http/tests/contract_golden.rs` (every API exchange against the contract, every operation exercised) and `backend/crates/d2r-server/tests/golden_replay.rs` (every API exchange replayed against the assembled application, through the crate `d2r-replay`).

## API responses (`api/`)

Each file is one exchange with the complete application, started once in `en` and once in `fr` (`--d2r.language` and `--d2r.item-language`) on a copy of the reference saves in a temporary folder; the requests are sent in the order of the index (`API_REQUESTS` of `d2r-replay`, 96 names per language).

### Server conditions

- **Saves**: the 8 reference saves at the root, plus a copy of `Lydia.d2s` in the archive folder `Archive/` (archived character, namesake of an active one). All have the modification date `2026-01-01T00:00:00Z` (`lastModified`: `1767225600000`).
- **Settings**: saves folder as above, empty history, no `settings.json`, default values except: automatic and live scans disabled (`scanIntervalMinutes` and `liveScanSeconds` at 0), backup of the saves and git disabled. The other values (`muleRegex` `^(Mule|Toto)`, `dailyTime` `22:00`, etc.) are set explicitly, so as not to depend on the `D2R_*` environment variables.
- **Game stopped**: the game probe is a fake that always answers "stopped" (`gameRunning` and `liveScan` at `false`).
- **A single scan before the last request**: the startup scan (`STARTUP`), done before the first request. The history therefore contains a single scan, every save counted as rewritten, until the last request (`POST /api/rescan`), which adds a second one (`MANUAL`).
- **git**: `git` is in the PATH and the temporary folder is not in a repository: `gitRepo` is `{ gitFound: true, repo: null, … }`. The replay therefore needs `git` in the `PATH`.
- **Version**: `build` is `1-dev` (the replay replaces the build of the Rust, `1-<version>`, by `1-dev`).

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

- `request.params`: request parameters, not encoded, in the order of the query string (encoded in UTF-8, space as `%20`); `{}` without parameters. A parameter with an empty value (`folder=`) is sent as is.
- `request.body`: exact text sent (`Content-Type: application/json`), or `null` (no body). It may be deliberately malformed (`"{"`). `<SAVES_DIR>` in it is replaced by the path of the saves folder, JSON-escaped, before sending.
- `response.status`: HTTP code; `response.contentType`: `Content-Type` header as served (`application/json`).
- `response.body`: the JSON body, re-read then rewritten **in the field order served** (no key sorting, unlike `parse/` and `describe/`); `null` values are explicit. Formatting identical to `parse/` and `describe/` (two spaces, one value per line, `[]` / `{}`, non-ASCII as is, final `\n`): it is `serde_json::to_string_pretty` on a `serde_json::Value` built with serde_json's `preserve_order` feature (without it, the keys would be sorted).
- The envelope (`request`, `response` and their fields) has the order above.

The replay (`d2r-replay`) compares as follows: it sends the described request, re-reads the body of the response as a `serde_json::Value` (`preserve_order`), applies the normalisations below, builds the envelope and compares the text with the file, character for character, reporting the first differing line. Each exchange is also checked against the OpenAPI contract.

### Normalisations

Only these values are replaced; everything else is served as is.

| Where | Value | Replaced by | Reason |
|---|---|---|---|
| any string of the body | path of the saves folder (`savesDir` of `/api/status`, `/api/settings`, the scans) | `<SAVES_DIR>` (the rest of the string is kept) | temporary folder of the test |
| any `scannedAt` field (`/api/status`), `startedAt` (scans), `timestamp` (errors of the HTTP layer) | date | `"<TIMESTAMP>"` (string, even in place of a number) | time of the test |
| any `durationMs` field (scans) | duration | `"<DURATION>"` | duration of the scan |
| any `revision` field (`/api/status`) or `fingerprint` (scans) | fingerprint | `"<REVISION>"` | computed from the absolute paths of the files |
| any `build` field (scans) | build of the application | `1-dev` | version of the application |

The replacement is done by field name, at any depth of the body. `cargo xtask compare` reuses these normalisations between two running servers (see `doc/development/development.md`).

### Notes

- Two error formats coexist: `{ code, message }` (application errors, always `code` then `message`) and `{ timestamp, status, error, path }` (errors of the HTTP layer: missing required parameter, malformed JSON, unknown route, method not allowed; without `message`).
- An invalid numeric or boolean parameter goes through the first format: the message is untranslated (`For input string: "abc"`, `Invalid boolean value [maybe]`).
- `GET /api/stash` on an unknown stash returns `200 []`, not an error.
- The field order of a scan (`ScanRun`) is not alphabetical nor that of a declaration: `startedAt` … `errorCount` first, then the other fields in alphabetical order (`cachedFiles`, `changed`, `details`, `fullRewrite`, `id`…). The other DTOs keep the order of their fields.
