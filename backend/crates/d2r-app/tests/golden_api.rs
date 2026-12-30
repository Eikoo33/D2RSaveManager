//! Successful answers of the read routes compared with
//! `backend/testdata/golden/api/<language>/<name>.json`, to the character, without HTTP: each
//! successful read request of the golden index is answered by the use cases, on the saves of the
//! golden replay (the reference saves plus a copy of `Lydia.d2s` in the archive folder
//! `Archive`, all dated 2026-01-01T00:00:00Z), and written in the envelope of the golden files.
//! None of these answers holds a value that the replay replaces by a marker (`<TIMESTAMP>`,
//! `<REVISION>`…): they are compared as served.
//!
//! With `D2R_GOLDEN_UPDATE=1`, each golden file is rewritten with the text produced instead of
//! being compared, as the replay of `d2r-server` does for every exchange.
//!
//! The search of the names that hold a ligature, and the identifiers found by a text compared with
//! the pages of the item search, are checked on the same saves, without golden file.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use d2r_app::save_store::{EntryKind, FileMetadata, ListedEntry, SaveStore, SaveStoreError};
use d2r_app::scan::item_search::{found_ids, search_items};
use d2r_app::scan::library::{SaveLibrary, ScanSettings};
use d2r_app::scan::read_queries::{
    character, characters, runeword_info, set_info, stash, unique_info,
};
use d2r_app::scan::search_index::{ItemPageSize, ItemQuery, Scope, Sort, matching};
use d2r_app::scan::sheet_choice::SheetChoice;
use d2r_app::scan::snapshot::Snapshot;
use d2r_app::scan::{Languages, MiscItems};
use d2r_app::settings::DEFAULT_MULE_REGEX;
use d2r_app::settings::mule_pattern::MulePattern;
use d2r_app::spare::spare_items::spare_items;
use d2r_app::time::clock::Clock;
use d2r_app::time::timestamp::Timestamp;
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::game_mode::GameMode;
use d2r_core::statistics::button_choice::AskedButtons;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_test_tag::tag;
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};

/// Date of every save of the golden files, in milliseconds since 1970.
const SAVED_AT: i64 = 1_767_225_600_000;

/// Folder `backend/testdata/`.
fn testdata() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata")
}

/// The saves of the golden files, in memory under `saves`.
struct MemoryStore {
    files: BTreeMap<PathBuf, Vec<u8>>,
    folders: Vec<PathBuf>,
}

impl MemoryStore {
    fn reference_saves() -> Self {
        let root = PathBuf::from("saves");
        let mut files = BTreeMap::new();
        for entry in std::fs::read_dir(testdata().join("saves")).unwrap() {
            let path = entry.unwrap().path();
            files.insert(
                root.join(path.file_name().unwrap()),
                std::fs::read(&path).unwrap(),
            );
        }
        let lydia = files[&root.join("Lydia.d2s")].clone();
        files.insert(root.join("Archive").join("Lydia.d2s"), lydia);
        MemoryStore {
            files,
            folders: vec![root.clone(), root.join("Archive")],
        }
    }
}

impl SaveStore for MemoryStore {
    fn list(&self, folder: &Path) -> Result<Vec<PathBuf>, SaveStoreError> {
        Ok(self
            .list_with_kinds(folder)?
            .into_iter()
            .map(|entry| entry.path)
            .collect())
    }

    fn list_with_kinds(&self, folder: &Path) -> Result<Vec<ListedEntry>, SaveStoreError> {
        let files = self.files.keys().map(|file| (file, EntryKind::File));
        let folders = self
            .folders
            .iter()
            .map(|folder| (folder, EntryKind::Folder));
        Ok(files
            .chain(folders)
            .filter(|(path, _)| path.parent() == Some(folder))
            .map(|(path, kind)| ListedEntry {
                path: path.clone(),
                kind,
            })
            .collect())
    }

    fn is_regular_file(&self, path: &Path) -> bool {
        self.files.contains_key(path)
    }

    fn is_directory(&self, path: &Path) -> bool {
        self.folders.iter().any(|folder| folder == path)
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, SaveStoreError> {
        Ok(FileMetadata {
            modified: Timestamp::from_millis(SAVED_AT),
            size: self.files[path].len() as u64,
        })
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>, SaveStoreError> {
        Ok(self.files[path].clone())
    }
}

/// Clock stopped at 1970, in UTC.
struct StoppedClock;

impl Clock for StoppedClock {
    fn now(&self) -> Timestamp {
        Timestamp::from_millis(0)
    }

    fn utc_offset_seconds(&self, _at: Timestamp) -> i32 {
        0
    }
}

/// A request of the index: name of its golden file, path and parameters, in their order.
struct Request {
    file: String,
    path: &'static str,
    params: Vec<(&'static str, String)>,
}

fn get(file: &str, path: &'static str, params: &[(&'static str, &str)]) -> Request {
    Request {
        file: file.to_owned(),
        path,
        params: params
            .iter()
            .map(|&(name, value)| (name, value.to_owned()))
            .collect(),
    }
}

/// The successful read requests of the index of the golden files, in its order.
fn requests() -> Vec<Request> {
    let mut r = vec![
        get("folders", "/api/folders", &[]),
        get("characters", "/api/characters", &[]),
        get(
            "characters-folder-active",
            "/api/characters",
            &[("folder", "")],
        ),
        get(
            "characters-folder-Archive",
            "/api/characters",
            &[("folder", "Archive")],
        ),
        get(
            "characters-folder-unknown",
            "/api/characters",
            &[("folder", "Nope")],
        ),
    ];
    for name in [
        "Anjali",
        "Baltazar",
        "Clood",
        "Eikar",
        "Ilda",
        "Lydia",
        "Mule-OneHand",
        "MuleItemIII",
        "MuleItemV",
        "MuleItemVI",
        "Picsou",
        "Qarom",
        "TotoI",
        "Valhara",
    ] {
        r.push(get(
            &format!("character-{name}"),
            "/api/character",
            &[("name", name)],
        ));
    }
    let items = "/api/items";
    r.extend([
        get(
            "character-Baltazar-auras-none",
            "/api/character",
            &[("name", "Baltazar"), ("auras", "")],
        ),
        get(
            "character-Baltazar-auras-own",
            "/api/character",
            &[("name", "Baltazar"), ("auras", "own:113")],
        ),
        get(
            "character-Valhara-auras-some",
            "/api/character",
            &[("name", "Valhara"), ("auras", "item:122,mercenaryItem:113")],
        ),
        get(
            "character-Qarom-skills",
            "/api/character",
            &[
                ("name", "Qarom"),
                ("auras", ""),
                ("leftSkill2", "97"),
                ("rightSkill2", "98"),
                ("timedSkills", "117"),
            ],
        ),
        get(
            "character-Picsou-timed-skills",
            "/api/character",
            &[("name", "Picsou"), ("timedSkills", "149,138")],
        ),
        get(
            "character-Picsou-exchanged-hands",
            "/api/character",
            &[("name", "Picsou"), ("exchangedHands1", "true")],
        ),
        get(
            "character-Anjali-timed-skills",
            "/api/character",
            &[("name", "Anjali"), ("timedSkills", "267")],
        ),
        get(
            "character-Ilda-mercenary-timed-skills",
            "/api/character",
            &[("name", "Ilda"), ("mercenaryTimedSkills", "267i,278i")],
        ),
        get(
            "character-Archive-Lydia",
            "/api/character",
            &[("folder", "Archive"), ("name", "Lydia")],
        ),
        get(
            "character-name-lowercase",
            "/api/character",
            &[("name", "totoi")],
        ),
        get("stashes", "/api/stashes", &[]),
        get(
            "stash-ModernSharedStashSoftCoreV2",
            "/api/stash",
            &[("id", "/ModernSharedStashSoftCoreV2.d2i")],
        ),
        get("stash-unknown", "/api/stash", &[("id", "/Nope.d2i")]),
        get("unique-275", "/api/unique", &[("id", "275")]),
        get("unique-367", "/api/unique", &[("id", "367")]),
        get("unique-400", "/api/unique", &[("id", "400")]),
        get(
            "set-Mavina",
            "/api/set",
            &[("key", "M'avina's Battle Hymn")],
        ),
        get("set-Aldur", "/api/set", &[("key", "Aldur's Watchtower")]),
        get("set-Immortal-King", "/api/set", &[("key", "Immortal King")]),
        // a set of which no reference save holds a piece
        get("set-Arctic-Gear", "/api/set", &[("key", "Arctic Gear")]),
        get(
            "runeword-Fortitude-tors",
            "/api/runeword",
            &[("name", "Fortitude"), ("category", "tors")],
        ),
        get(
            "runeword-Mania-weap",
            "/api/runeword",
            &[("name", "mania"), ("category", "weap")],
        ),
        get("spare", "/api/spare", &[]),
        get("items", items, &[]),
        get(
            "items-page1-size10",
            items,
            &[("page", "1"), ("size", "10")],
        ),
        get("items-page0-size5", items, &[("page", "0"), ("size", "5")]),
        get(
            "items-page-beyond",
            items,
            &[("page", "1000"), ("size", "10")],
        ),
        get("items-q-shako", items, &[("q", "shako")]),
        get("items-q-fire-resist", items, &[("q", "fire resist")]),
        get("items-q-ber-or-jah", items, &[("q", "ber|jah")]),
        get("items-q-ring-not-magic", items, &[("q", "ring -magic")]),
        get("items-q-phrase", items, &[("q", "\"faster run/walk\"")]),
        get("items-q-unclosed-quote", items, &[("q", "\"faster run")]),
        get("items-q-accents-case", items, &[("q", "ÉPÉE")]),
        get("items-q-owner", items, &[("q", "eikar")]),
        get("items-q-lone-dash", items, &[("q", "-"), ("size", "5")]),
        get("items-q-no-result", items, &[("q", "zzzzzz")]),
        get("items-category-ring", items, &[("category", "ring")]),
        get(
            "items-category-char",
            items,
            &[("category", "char"), ("size", "5")],
        ),
        get(
            "items-category-char-code",
            items,
            &[("category", "char"), ("code", "cm3,cs2")],
        ),
        get(
            "items-quality-unique",
            items,
            &[("quality", "unique"), ("size", "20")],
        ),
        get("items-quality-runeword", items, &[("quality", "runeword")]),
        get(
            "items-scope-active",
            items,
            &[("scope", "active"), ("size", "5")],
        ),
        get("items-scope-archived", items, &[("scope", "archived")]),
        get("items-owner", items, &[("owner", "/Eikar")]),
        get("items-ethereal", items, &[("ethereal", "true")]),
        get("items-min-sockets-4", items, &[("minSockets", "4")]),
        get(
            "items-sort-owner",
            items,
            &[("sort", "owner"), ("size", "10")],
        ),
        get(
            "items-sort-quality",
            items,
            &[("sort", "quality"), ("size", "10")],
        ),
        get(
            "items-sort-level",
            items,
            &[("sort", "level"), ("size", "10")],
        ),
        get(
            "items-combined",
            items,
            &[
                ("q", "resist"),
                ("category", "ring"),
                ("quality", "rare"),
                ("sort", "level"),
            ],
        ),
        get("items-key", items, &[("key", "unique:248")]),
        get(
            "items-qualities-categories",
            items,
            &[
                ("quality", "superior,normal,inferior"),
                ("category", "weap,tors,helm,shld,glov,boot,belt"),
                ("sort", "quality"),
                ("size", "100"),
            ],
        ),
        get("items-ids-shako", "/api/items/ids", &[("q", "shako")]),
    ]);
    r
}

impl Request {
    /// The parameter `name`, if given.
    fn param(&self, name: &str) -> Option<String> {
        self.params
            .iter()
            .find(|(param, _)| *param == name)
            .map(|(_, value)| value.clone())
    }

    /// The item search of the parameters, with the defaults of `GET /api/items`.
    fn item_query(&self) -> ItemQuery {
        let number = |name, default| self.param(name).map_or(default, |v| v.parse().unwrap());
        ItemQuery {
            q: self.param("q"),
            category: self.param("category"),
            code: self.param("code"),
            quality: self.param("quality"),
            scope: match self.param("scope").as_deref() {
                None => Scope::All,
                Some("active") => Scope::Active,
                Some("archived") => Scope::Archived,
                Some(other) => panic!("scope {other} not in the golden files"),
            },
            owner: self.param("owner"),
            ethereal: self.param("ethereal").map(|v| v.parse().unwrap()),
            min_sockets: self.param("minSockets").map(|v| v.parse().unwrap()),
            // the `items-buffered*` exchanges depend on the buffer filled by the writes before
            // them: only the replay of the assembled application (`golden_replay.rs`) checks them
            ids: None,
            key: self.param("key"),
            sort: match self.param("sort").as_deref() {
                None => Sort::Name,
                Some("owner") => Sort::Owner,
                Some("quality") => Sort::Quality,
                Some("level") => Sort::Level,
                Some(other) => panic!("sort {other} not in the golden files"),
            },
            page: number("page", 0),
            size: ItemPageSize::new(number("size", 100)).expect("a size from 1 to 1000"),
        }
    }
}

/// Parameters of a request, written as a JSON object in their order.
struct Params<'a>(&'a [(&'static str, String)]);

impl Serialize for Params<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (name, value) in self.0 {
            map.serialize_entry(name, value)?;
        }
        map.end()
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GoldenRequest<'a> {
    method: &'static str,
    path: &'static str,
    params: Params<'a>,
    body: Option<()>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GoldenResponse<B> {
    status: u16,
    content_type: &'static str,
    body: B,
}

#[derive(Serialize)]
struct GoldenFile<'a, B> {
    request: GoldenRequest<'a>,
    response: GoldenResponse<B>,
}

/// Text of the golden file of `request` answered by `body`: `to_string_pretty` followed by a
/// line feed.
fn golden_text<B: Serialize>(request: &Request, body: B) -> String {
    let file = GoldenFile {
        request: GoldenRequest {
            method: "GET",
            path: request.path,
            params: Params(&request.params),
            body: None,
        },
        response: GoldenResponse {
            status: 200,
            content_type: "application/json",
            body,
        },
    };
    serde_json::to_string_pretty(&file).unwrap() + "\n"
}

/// The choice of the sheet that the parameters of `request` make.
fn sheet_choice(request: &Request) -> SheetChoice {
    let skill = |name| Some(request.param(name)?.parse().unwrap());
    let asked = |left, right| AskedButtons {
        left: skill(left),
        right: skill(right),
    };
    SheetChoice {
        auras: request.param("auras"),
        buttons: [
            asked("leftSkill1", "rightSkill1"),
            asked("leftSkill2", "rightSkill2"),
        ],
        mercenary_skill: skill("mercenarySkill"),
        timed_skills: SheetChoice::timed_skills_of(
            &request.param("timedSkills").unwrap_or_default(),
        ),
        mercenary_timed_skills: SheetChoice::timed_skills_of(
            &request.param("mercenaryTimedSkills").unwrap_or_default(),
        ),
        exchanged_hands: ["exchangedHands1", "exchangedHands2"]
            .map(|name| request.param(name).as_deref() == Some("true")),
    }
}

/// The golden text of the answer to `request`, by the use cases on `snapshot`.
fn answer(snapshot: &Snapshot, _describer: &ItemDescriber<'_>, request: &Request) -> String {
    let param = |name| request.param(name).unwrap();
    match request.path {
        "/api/folders" => golden_text(request, &snapshot.folders),
        "/api/characters" => golden_text(
            request,
            characters(snapshot, request.param("folder").as_deref()),
        ),
        "/api/character" => golden_text(
            request,
            character(
                snapshot,
                &request.param("folder").unwrap_or_default(),
                &param("name"),
                &sheet_choice(request),
            )
            .unwrap(),
        ),
        "/api/stashes" => golden_text(request, &snapshot.stashes),
        "/api/stash" => golden_text(request, stash(snapshot, &param("id"))),
        "/api/unique" => golden_text(
            request,
            unique_info(snapshot, param("id").parse().unwrap()).unwrap(),
        ),
        "/api/runeword" => golden_text(
            request,
            runeword_info(snapshot, &param("name"), &param("category")).unwrap(),
        ),
        "/api/set" => golden_text(request, set_info(snapshot, &param("key")).unwrap()),
        "/api/spare" => golden_text(
            request,
            spare_items(snapshot, &MulePattern::of(DEFAULT_MULE_REGEX)),
        ),
        "/api/items" => golden_text(request, search_items(snapshot, &request.item_query())),
        "/api/items/ids" => golden_text(request, found_ids(&snapshot.items, request.param("q"))),
        other => panic!("route {other} not compared"),
    }
}

/// First line where `produced` differs from `expected`, with its number.
fn first_difference(produced: &str, expected: &str) -> Option<String> {
    let mut produced_lines = produced.lines();
    let mut expected_lines = expected.lines();
    for number in 1.. {
        match (produced_lines.next(), expected_lines.next()) {
            (None, None) => break,
            (got, want) if got == want => {}
            (got, want) => {
                return Some(format!(
                    "line {number}: produced {got:?}, expected {want:?}"
                ));
            }
        }
    }
    (produced != expected).then(|| "same lines, different line endings".to_owned())
}

/// Rewrites the golden files instead of comparing them when it is `1`.
const UPDATE_VARIABLE: &str = "D2R_GOLDEN_UPDATE";

/// The scan of the reference saves, the interface and the items in `language`.
fn reference_snapshot(language: Language) -> Arc<Snapshot> {
    let library = SaveLibrary::new(MemoryStore::reference_saves(), StoppedClock);
    library.current(&ScanSettings {
        saves_dir: PathBuf::from("saves"),
        languages: Languages {
            ui: language,
            items: language,
        },
        misc_items: MiscItems::Hidden,
        game_mode: GameMode::default(),
    })
}

/// Compares the answers of the read routes in `language` with its golden files
/// (`golden/api/<key>/`).
fn check(language: Language) {
    let folder = language.key();
    let snapshot = reference_snapshot(language);
    let describer = ItemDescriber::game(GameKind::Warlock);
    let golden = testdata().join("golden/api").join(folder);
    let update = std::env::var_os(UPDATE_VARIABLE).is_some_and(|value| value == "1");
    let differences: Vec<String> = requests()
        .iter()
        .filter_map(|request| {
            let path = golden.join(format!("{}.json", request.file));
            let produced = answer(&snapshot, &describer, request);
            if update {
                std::fs::write(&path, produced).unwrap();
                return None;
            }
            let expected = std::fs::read_to_string(&path).unwrap();
            first_difference(&produced, &expected)
                .map(|difference| format!("{folder}/{}: {difference}", request.file))
        })
        .collect();
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[tag(golden)]
#[test]
fn the_read_routes_answer_as_the_golden_files_of_every_language() {
    for language in Language::ALL {
        check(language);
    }
}

#[tag(integration)]
#[test]
fn the_french_names_with_a_ligature_are_found_by_its_two_letters_or_by_itself() {
    let snapshot = reference_snapshot(Language::Fr);
    for q in ["oeil", "OEIL", "œil", "Œil"] {
        let query = ItemQuery {
            q: Some(q.to_owned()),
            ..ItemQuery::default()
        };
        let names: BTreeSet<&str> = matching(&snapshot.items, &query)
            .into_iter()
            .map(|item| item.record.item.name.as_str())
            .collect();
        assert_eq!(
            names,
            BTreeSet::from([
                "L’Œil d’Etlich",
                "Œil Goule",
                "Œil de l’aigle",
                "Œil de pierre",
                "Œil des ténèbres",
                "Œil du chat",
                "Œil pestiféré",
                "Œil sans paupière de Tal Rasha",
                "Œil vampirique",
            ]),
            "{q}"
        );
    }
}

#[tag(integration)]
#[test]
fn a_rare_item_is_found_by_the_text_of_its_name_and_not_by_its_key() {
    for (language, q, found) in [
        (Language::En, "ghoul", vec!["Ghoul Eye"]),
        (Language::Fr, "goule", vec!["Œil Goule"]),
        (Language::En, "ghoulri", vec![]),
        (Language::Fr, "ghoulri", vec![]),
    ] {
        let snapshot = reference_snapshot(language);
        let query = ItemQuery {
            q: Some(q.to_owned()),
            ..ItemQuery::default()
        };
        let names: Vec<&str> = matching(&snapshot.items, &query)
            .into_iter()
            .map(|item| item.record.item.name.as_str())
            .collect();
        assert_eq!(names, found, "{language:?} {q}");
    }
}

/// The identifiers of every item of every page of the item search for the text `q`, sorted.
fn ids_of_the_pages(snapshot: &Snapshot, q: Option<&str>) -> Vec<String> {
    let mut ids = Vec::new();
    for page in 0.. {
        let answer = search_items(
            snapshot,
            &ItemQuery {
                q: q.map(str::to_owned),
                page,
                size: ItemPageSize::new(50).expect("a size from 1 to 1000"),
                ..ItemQuery::default()
            },
        );
        if answer.entries.is_empty() {
            break;
        }
        ids.extend(
            answer
                .entries
                .into_iter()
                .flat_map(|entry| entry.items)
                .map(|item| item.id),
        );
    }
    ids.sort();
    ids
}

#[tag(integration)]
#[test]
fn the_ids_found_by_a_text_are_those_of_all_the_entries_of_the_item_search() {
    // a name, a base, a property, a unique that has copies, then a word that no item holds
    for (language, texts, unknown) in [
        (
            Language::En,
            ["fortitude", "monarch", "\"faster run/walk\"", "shako"],
            "zzzzzz",
        ),
        (
            Language::Fr,
            ["force", "monarque", "résistance", "shako"],
            "zzzzzz",
        ),
    ] {
        let snapshot = reference_snapshot(language);
        let sorted_ids = |q: Option<&str>| {
            let mut ids = found_ids(&snapshot.items, q.map(str::to_owned));
            ids.sort();
            ids
        };
        for q in texts {
            let ids = sorted_ids(Some(q));
            assert_eq!(
                ids,
                ids_of_the_pages(&snapshot, Some(q)),
                "{language:?} {q}"
            );
            assert!(
                !ids.is_empty() && ids.len() < snapshot.items.len(),
                "{language:?} {q}: {} items",
                ids.len()
            );
        }
        assert_eq!(sorted_ids(Some(unknown)), [""; 0]);
        assert_eq!(ids_of_the_pages(&snapshot, Some(unknown)), [""; 0]);
        assert_eq!(sorted_ids(None), ids_of_the_pages(&snapshot, None));
    }
}
