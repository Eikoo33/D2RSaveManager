//! Exhaustive pass of `cargo xtask compare --exhaustive`: every datum the reference serves,
//! compared with the candidate in the four combinations of languages.

use std::collections::BTreeSet;

use d2r_replay::{GoldenRequest, uri};
use serde_json::{Map, Value, json};

use crate::compare::http::send;
use crate::compare::{Comparison, SETTINGS, Side, Step};

/// Options of the exhaustive pass.
pub struct Exhaustive {
    /// Most searches by item name in a combination of languages.
    pub max_searches: usize,
}

/// Reads of `GET /api/status`, at most, for the languages asked to show. Each read waits for
/// the scan it starts (both servers scan the saves again within the request when the
/// languages changed), up to the timeout of the HTTP client: the next reads only cover a scan
/// longer than that timeout, or a read that failed.
const STATUS_READS: u32 = 10;

/// Runs the exhaustive pass in each combination of languages, then gives each server its own
/// languages back.
pub(super) fn run(
    found: &mut Comparison,
    reference: &Side,
    candidate: &Side,
    options: &Exhaustive,
) {
    for (language, item_language) in LANGUAGES {
        let label = format!("{language}/{item_language}");
        let languages = json!({ "language": language, "itemLanguage": item_language });
        let refused: Vec<String> = [reference, candidate]
            .into_iter()
            .filter_map(|side| switch(side, &languages).err())
            .map(|reason| format!("{label}: {reason}"))
            .collect();
        if refused.is_empty() {
            pass(found, reference, candidate, &label, options.max_searches);
        }
        found.gaps.extend(refused);
    }
    for side in [reference, candidate] {
        let own = json!({
            "language": side.settings["language"],
            "itemLanguage": side.settings["itemLanguage"]
        });
        if let Err(reason) = switch(side, &own) {
            found.gaps.push(format!("{RESTORING}{reason}"));
        }
    }
}

/// The combinations of languages of the passes: (interface, items).
const LANGUAGES: [(&str, &str); 4] = [("en", "en"), ("fr", "fr"), ("en", "fr"), ("fr", "en")];

/// Label of the gaps of the languages given back.
const RESTORING: &str = "restoring the languages: ";

/// Puts `side` in the `languages` (`{ language, itemLanguage }`), then reads its status, at most
/// [`STATUS_READS`] times, until it shows them: reading the status makes the server scan the
/// saves again in these languages first. Or why it does not.
fn switch(side: &Side, languages: &Value) -> Result<(), String> {
    send(
        &side.server.authority,
        "PUT",
        SETTINGS,
        Some(&languages.to_string()),
    )
    .map_err(|reason| format!("{}: PUT {SETTINGS}: {reason}", side.name))?;
    for _ in 0..STATUS_READS {
        let status = side.get_json(STATUS);
        if status["language"] == languages["language"]
            && status["itemLanguage"] == languages["itemLanguage"]
        {
            return Ok(());
        }
    }
    Err(format!(
        "{}: languages {languages} not shown by GET {STATUS} after {STATUS_READS} reads",
        side.name
    ))
}

/// Route of the status.
const STATUS: &str = "/api/status";

/// Route of the search of items.
const ITEMS: &str = "/api/items";

/// Rows per page of items read: the most the servers serve.
const PAGE_SIZE: u64 = 1000;

/// One pass over the data, in the languages the servers are in: the requests are found in the
/// responses of `reference` and sent to both, their gaps labelled `label`. The folders, the
/// characters of each folder and every character, once more with its first aura alone if it has
/// one; the stashes and every stash; every page of
/// items of each scope and of each owner; every unique, every set and every runeword (for each
/// category of its base) met in the items; and a search per item name, `max_searches` at most.
fn pass(
    found: &mut Comparison,
    reference: &Side,
    candidate: &Side,
    label: &str,
    max_searches: usize,
) {
    let mut pass = Pass {
        found,
        reference,
        candidate,
        label,
    };
    let folders = pass.get("/api/folders", &[]);
    let characters = pass.get("/api/characters", &[]);
    for folder in texts(&folders, "name") {
        pass.get("/api/characters", &[("folder", &folder)]);
    }
    for character in elements(&characters) {
        if let (Some(folder), Some(name)) =
            (character["folder"].as_str(), character["name"].as_str())
        {
            let of = [("folder", folder), ("name", name)];
            let detail = pass.get("/api/character", &of);
            if let Some(aura) = texts(&detail["auras"], "key").first() {
                pass.get("/api/character", &[of[0], of[1], ("auras", aura)]);
            }
        }
    }
    let stashes = pass.get("/api/stashes", &[]);
    for id in texts(&stashes, "id") {
        pass.get("/api/stash", &[("id", &id)]);
    }
    let all = pass.pages(("scope", "all"));
    pass.pages(("scope", "active"));
    pass.pages(("scope", "archived"));
    for owner in texts(&all[0]["owners"], "key") {
        pass.pages(("owner", &owner));
    }
    let items: Vec<&Value> = all
        .iter()
        .flat_map(|page| elements(&page["entries"]))
        .flat_map(|entry| elements(&entry["items"]))
        .map(|record| &record["item"])
        .collect();
    let uniques: BTreeSet<i64> = items
        .iter()
        .filter_map(|item| item["uniqueId"].as_i64())
        .collect();
    for id in uniques {
        pass.get("/api/unique", &[("id", &id.to_string())]);
    }
    for key in distinct(&items, "setKey") {
        pass.get("/api/set", &[("key", &key)]);
    }
    let runewords: BTreeSet<(&str, &str)> = items
        .iter()
        .filter_map(|item| {
            match (
                item["runeword"].as_bool(),
                item["name"].as_str(),
                item["category"].as_str(),
            ) {
                (Some(true), Some(name), Some(category)) => Some((name, category)),
                _ => None,
            }
        })
        .collect();
    for (name, category) in runewords {
        pass.get("/api/runeword", &[("name", name), ("category", category)]);
    }
    for name in searched(&distinct(&items, "name"), max_searches) {
        pass.get(ITEMS, &[("q", name)]);
    }
}

/// A pass under way.
struct Pass<'a, 'b> {
    found: &'a mut Comparison,
    reference: &'a Side<'b>,
    candidate: &'a Side<'b>,
    label: &'a str,
}

impl Pass<'_, '_> {
    /// Compares `GET path?params` and returns the JSON body of the reference's response.
    fn get(&mut self, path: &str, params: &[(&str, &str)]) -> Value {
        let request = GoldenRequest {
            method: "GET".to_owned(),
            path: path.to_owned(),
            params: params
                .iter()
                .map(|(name, value)| ((*name).to_owned(), Value::from(*value)))
                .collect::<Map<String, Value>>(),
            body: None,
        };
        let step = Step {
            method: request.method.clone(),
            target: uri(&request),
            bodies: (None, None),
        };
        let prefix = format!("{}: ", self.label);
        let (body, different) = self
            .found
            .record(&step, &prefix, self.reference, self.candidate);
        self.found.tally(self.label, path, different);
        body
    }

    /// Compares every page of the items of `filter`, as many as the first page of the reference
    /// says, and returns the JSON bodies of the reference's responses.
    fn pages(&mut self, filter: (&str, &str)) -> Vec<Value> {
        let page = |pass: &mut Self, page: u64| {
            pass.get(
                ITEMS,
                &[
                    filter,
                    ("page", &page.to_string()),
                    ("size", &PAGE_SIZE.to_string()),
                ],
            )
        };
        let first = page(self, 0);
        let rows = first["entryTotal"].as_u64().unwrap_or(0);
        let mut bodies = vec![first];
        for number in 1..rows.div_ceil(PAGE_SIZE) {
            bodies.push(page(self, number));
        }
        bodies
    }
}

/// The elements of the array `value`, none if it is not one.
fn elements(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

/// The text members `field` of the elements of the array `value`, in order.
fn texts(value: &Value, field: &str) -> Vec<String> {
    elements(value)
        .filter_map(|element| element[field].as_str().map(str::to_owned))
        .collect()
}

/// The distinct text members `field` of `items`, sorted.
fn distinct(items: &[&Value], field: &str) -> BTreeSet<String> {
    items
        .iter()
        .filter_map(|item| item[field].as_str().map(str::to_owned))
        .collect()
}

/// The names searched among `names`: all of them, or `max` spread evenly over their sorted
/// list if there are more.
fn searched(names: &BTreeSet<String>, max: usize) -> Vec<&str> {
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let chosen = max.min(names.len());
    (0..chosen)
        .map(|index| names[index * names.len() / chosen])
        .collect()
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;
    use serde_json::json;
    use tempfile::TempDir;

    use super::*;
    use crate::compare::fake_server::{
        FakeServer, echo, json_response, multilingual, of, sent, server,
    };
    use crate::compare::{Mode, Tally, compare};

    /// A library of two characters, one archived, a stash and three items on two pages; the
    /// other requests are answered with their target.
    fn library(target: &str) -> Vec<u8> {
        let described = |name: &str, unique: Option<u32>, set: Option<&str>| json!({ "item": { "name": name, "uniqueId": unique, "setKey": set } });
        let body = match target {
            "/api/folders" => json!([{ "name": "" }, { "name": "Archive" }]),
            "/api/characters" => json!([
                { "folder": "", "name": "Eikar" },
                { "folder": "Archive", "name": "Lydia" },
                { "folder": "", "id": "/without-name" }
            ]),
            "/api/stashes" => json!([{ "id": "/Shared.d2i" }]),
            "/api/items?scope=all&page=0&size=1000" => json!({
                "entryTotal": 2000,
                "owners": [{ "key": "/Eikar" }, { "key": "Archive/Lydia" }],
                "entries": [
                    { "items": [described("Shako", Some(275), None), described("Shako", Some(275), None)] },
                    { "items": [described("Ring", None, None)] }
                ]
            }),
            "/api/items?scope=all&page=1&size=1000" => json!({
                "entryTotal": 2000,
                "entries": [
                    { "items": [described("Immortal King's Will", None, Some("Immortal King"))] },
                    { "items": [
                        { "item": { "name": "Spirit", "runeword": true, "category": "shld" } },
                        { "item": { "name": "Spirit", "runeword": true, "category": "shld" } }
                    ] }
                ]
            }),
            "/api/items?scope=active&page=0&size=1000" => json!({ "entryTotal": 1000 }),
            "/api/character?folder=Archive&name=Lydia" => {
                json!({ "auras": [{ "key": "item:122" }, { "key": "mercenary:98" }] })
            }
            _ => json!({ "target": target }),
        };
        json_response(200, &body)
    }

    /// The targets of the requests received by `fake` after its settings and backup folder.
    fn targets(fake: &FakeServer) -> Vec<String> {
        fake.requests()[2..]
            .iter()
            .map(|request| request.split(' ').nth(1).unwrap().to_owned())
            .collect()
    }

    /// One [`pass`] between `reference` and `candidate`, with at most `max_searches` searches:
    /// number of requests compared and gaps.
    fn one_pass(reference: &FakeServer, candidate: &FakeServer, max_searches: usize) -> Comparison {
        let (reference, candidate) = (of(reference), of(candidate));
        let (reference, candidate) = (
            Side::read("reference", &reference).unwrap(),
            Side::read("candidate", &candidate).unwrap(),
        );
        let mut found = Comparison {
            count: 0,
            gaps: Vec::new(),
            skipped: Vec::new(),
            summary: Vec::new(),
        };
        pass(&mut found, &reference, &candidate, "en/fr", max_searches);
        found
    }

    #[tag(unit)]
    #[test]
    fn every_character_stash_page_owner_unique_set_runeword_and_item_name_of_the_reference_is_compared()
     {
        let (reference, candidate) = (
            server(r"C:\reference", library),
            server(r"C:\candidate", library),
        );
        let found = one_pass(&reference, &candidate, 500);
        assert_eq!((found.count, found.gaps), (22, Vec::<String>::new()));
        assert_eq!(
            targets(&candidate),
            [
                "/api/folders",
                "/api/characters",
                "/api/characters?folder=",
                "/api/characters?folder=Archive",
                "/api/character?folder=&name=Eikar",
                "/api/character?folder=Archive&name=Lydia",
                "/api/character?folder=Archive&name=Lydia&auras=item%3A122",
                "/api/stashes",
                "/api/stash?id=%2FShared.d2i",
                "/api/items?scope=all&page=0&size=1000",
                "/api/items?scope=all&page=1&size=1000",
                "/api/items?scope=active&page=0&size=1000",
                "/api/items?scope=archived&page=0&size=1000",
                "/api/items?owner=%2FEikar&page=0&size=1000",
                "/api/items?owner=Archive%2FLydia&page=0&size=1000",
                "/api/unique?id=275",
                "/api/set?key=Immortal%20King",
                "/api/runeword?name=Spirit&category=shld",
                "/api/items?q=Immortal%20King%27s%20Will",
                "/api/items?q=Ring",
                "/api/items?q=Shako",
                "/api/items?q=Spirit",
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_searches_beyond_the_cap_are_spread_over_the_sorted_names() {
        let names: BTreeSet<String> = ["e", "a", "d", "b", "c"].map(str::to_owned).into();
        assert_eq!(searched(&names, 2), ["a", "c"]);
        assert_eq!(searched(&names, 4), ["a", "b", "c", "d"]);
        assert_eq!(searched(&names, 5), ["a", "b", "c", "d", "e"]);
        assert_eq!(searched(&names, 0), Vec::<&str>::new());
        let (reference, candidate) = (
            server(r"C:\reference", library),
            server(r"C:\candidate", library),
        );
        assert_eq!(one_pass(&reference, &candidate, 1).count, 19);
        assert_eq!(
            targets(&candidate)[18],
            "/api/items?q=Immortal%20King%27s%20Will"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_character_the_candidate_lacks_is_a_gap_counted_in_the_summary_of_its_route() {
        fn candidate(target: &str) -> Vec<u8> {
            match target {
                "/api/character?folder=Archive&name=Lydia" => json_response(404, &json!({})),
                _ => library(target),
            }
        }
        let (reference, candidate) = (
            server(r"C:\reference", library),
            server(r"C:\candidate", candidate),
        );
        let found = one_pass(&reference, &candidate, 500);
        assert_eq!(
            found.gaps,
            [
                "en/fr: GET /api/character?folder=Archive&name=Lydia: status: reference 200, candidate 404"
            ]
        );
        let tally = |family: &str, compared, different| Tally {
            label: "en/fr".to_owned(),
            family: family.to_owned(),
            compared,
            different,
        };
        assert_eq!(
            found.summary,
            [
                tally("/api/folders", 1, 0),
                tally("/api/characters", 3, 0),
                tally("/api/character", 3, 1),
                tally("/api/stashes", 1, 0),
                tally("/api/stash", 1, 0),
                tally("/api/items", 10, 0),
                tally("/api/unique", 1, 0),
                tally("/api/set", 1, 0),
                tally("/api/runeword", 1, 0),
            ]
        );
    }

    /// [`compare`] of `reference` and `candidate` with the exhaustive pass only.
    fn exhaustive(reference: &FakeServer, candidate: &FakeServer) -> Comparison {
        let empty = TempDir::new().unwrap();
        let options = Exhaustive { max_searches: 500 };
        compare(
            empty.path(),
            &[],
            &of(reference),
            &of(candidate),
            Mode::Reads,
            Some(&options),
        )
    }

    /// Answers the target and the languages of the request.
    fn languages_echo(languages: &str, target: &str) -> Vec<u8> {
        json_response(200, &json!({ "target": target, "languages": languages }))
    }

    /// The requests of a pass over a library without data, in the languages `languages`.
    fn empty_pass(languages: &str) -> Vec<String> {
        let mut requests = vec![
            format!("PUT /api/settings {languages}"),
            "GET /api/status".to_owned(),
        ];
        requests.extend(
            [
                "/api/folders",
                "/api/characters",
                "/api/stashes",
                "/api/items?scope=all&page=0&size=1000",
                "/api/items?scope=active&page=0&size=1000",
                "/api/items?scope=archived&page=0&size=1000",
            ]
            .map(|target| format!("GET {target}")),
        );
        requests
    }

    #[tag(unit)]
    #[test]
    fn the_pass_runs_in_the_four_combinations_of_languages_then_each_server_gets_its_own_back() {
        fn candidate(languages: &str, target: &str) -> Vec<u8> {
            match (languages, target) {
                ("fr/fr", "/api/folders") => json_response(200, &json!({ "target": "?" })),
                _ => languages_echo(languages, target),
            }
        }
        let reference = multilingual(r"C:\reference", ("fr", "en"), languages_echo);
        let candidate = multilingual(r"C:\candidate", ("en", "fr"), candidate);
        let found = exhaustive(&reference, &candidate);
        assert_eq!(
            (found.count, found.gaps),
            (
                24,
                vec![
                    r#"fr/fr: GET /api/folders: body at /target: reference "/api/folders", candidate "?""#
                        .to_owned()
                ]
            )
        );
        let labels: Vec<(&str, &str, usize, usize)> = found
            .summary
            .iter()
            .map(|tally| {
                (
                    tally.label.as_str(),
                    tally.family.as_str(),
                    tally.compared,
                    tally.different,
                )
            })
            .collect();
        assert_eq!(labels.len(), 16);
        assert_eq!(labels[4], ("fr/fr", "/api/folders", 1, 1));
        assert_eq!(labels[15], ("fr/en", "/api/items", 3, 0));
        let mut expected = vec!["GET /api/backup".to_owned()];
        for (language, item_language) in [("en", "en"), ("fr", "fr"), ("en", "fr"), ("fr", "en")] {
            expected.extend(empty_pass(&format!(
                r#"{{"language":"{language}","itemLanguage":"{item_language}"}}"#
            )));
        }
        let restored = |languages: &str| {
            [
                format!("PUT /api/settings {languages}"),
                "GET /api/status".to_owned(),
            ]
        };
        let mut reference_expected = expected.clone();
        reference_expected.extend(restored(r#"{"language":"fr","itemLanguage":"en"}"#));
        assert_eq!(sent(&reference), reference_expected);
        expected.extend(restored(r#"{"language":"en","itemLanguage":"fr"}"#));
        assert_eq!(sent(&candidate), expected);
    }

    #[tag(unit)]
    #[test]
    fn a_server_that_does_not_take_the_languages_skips_the_passes_and_is_reported() {
        fn refusing(method: &str, target: &str) -> Vec<u8> {
            match (method, target) {
                ("PUT", _) => b"garbage".to_vec(),
                (_, "/api/settings") => json_response(200, &json!({ "savesDir": r"C:\reference" })),
                _ => echo(target),
            }
        }
        let reference = FakeServer::serve(|method, target, _| refusing(method, target));
        // the status of the candidate always shows the interface in English and no item language:
        // the languages asked are never shown, but its own languages come back
        let candidate = server(r"C:\candidate", |target| match target {
            "/api/status" => json_response(200, &json!({ "language": "en" })),
            _ => echo(target),
        });
        let found = exhaustive(&reference, &candidate);
        assert_eq!(found.count, 0);
        let refused = format!(
            "reference: PUT /api/settings: {}: malformed HTTP response",
            reference.authority
        );
        let not_shown = |languages: &str| {
            format!("candidate: languages {languages} not shown by GET /api/status after 10 reads")
        };
        let mut expected = Vec::new();
        for (language, item_language) in [("en", "en"), ("fr", "fr"), ("en", "fr"), ("fr", "en")] {
            expected.push(format!("{language}/{item_language}: {refused}"));
            expected.push(format!(
                "{language}/{item_language}: {}",
                not_shown(&format!(
                    r#"{{"language":"{language}","itemLanguage":"{item_language}"}}"#
                ))
            ));
        }
        expected.push(format!("restoring the languages: {refused}"));
        assert_eq!(found.gaps, expected);
        let statuses = sent(&candidate)
            .iter()
            .filter(|request| *request == "GET /api/status")
            .count();
        assert_eq!(statuses, 41);
        assert!(!sent(&reference).contains(&"GET /api/status".to_owned()));
    }

    #[tag(unit)]
    #[test]
    fn the_pass_is_refused_on_the_saves_of_the_game_or_on_a_shared_saves_folder() {
        for (reference_saves, candidate_saves) in [
            (
                r"C:\Users\me\Saved Games\Diablo II Resurrected",
                r"C:\candidate",
            ),
            (r"C:\Copies\Saves", "c:/copies/saves/"),
        ] {
            let reference = multilingual(reference_saves, ("en", "en"), languages_echo);
            let candidate = multilingual(candidate_saves, ("en", "en"), languages_echo);
            let found = exhaustive(&reference, &candidate);
            assert_eq!((found.count, found.gaps.len()), (0, 1), "{:?}", found.gaps);
            assert_eq!(reference.requests().len(), 2);
            assert_eq!(candidate.requests().len(), 2);
        }
    }
}
