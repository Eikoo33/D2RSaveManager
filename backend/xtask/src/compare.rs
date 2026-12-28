//! `cargo xtask compare`: the responses of the reference and candidate servers, both already
//! running on copies of the saves, compared on the read routes
//! and, with `--writes`, on the writes too. The requests are those of the API golden
//! files, in the order of their index, except those [`NOT_REPLAYED`]: their `GET` requests or, with
//! the writes, all of them, then
//! real writes made for the comparison (`compare/writes.rs`), then the `GET` requests again. With
//! `--exhaustive`, an exhaustive pass follows (`compare/exhaustive.rs`): every datum the reference
//! serves, in the four combinations of languages. The responses are normalised like the replay of
//! the golden files before being compared, and so are the time of the next scan, the backup
//! folder and the start of a collection (with its finds taken over then) or of a dated
//! collection, which depend on each server.

use std::path::Path;

use d2r_replay::{GoldenRequest, golden_request, normalise, request_body, uri};
use serde_json::Value;

use crate::compare::difference::first_difference;
pub use crate::compare::exhaustive::Exhaustive;
use crate::compare::http::{Response, get, send};

mod difference;
mod exhaustive;
mod http;
mod writes;

#[cfg(test)]
mod fake_server;

/// A server to compare, given by its base URL `http://host:port`.
#[derive(Clone, Debug, PartialEq)]
pub struct Server {
    /// `host:port`.
    authority: String,
}

impl Server {
    /// The server of the base URL `url`, or why it is refused.
    pub fn parse(url: &str) -> Result<Server, String> {
        let (host, port) = url
            .strip_prefix("http://")
            .map(|authority| authority.strip_suffix('/').unwrap_or(authority))
            .and_then(|authority| authority.rsplit_once(':'))
            .filter(|(host, _)| !host.is_empty())
            .ok_or(EXPECTED_URL)?;
        match port.parse::<u16>() {
            Ok(INSTALLED_PORT) => Err(format!(
                "port {INSTALLED_PORT} is the installed application's: start the servers to \
                 compare on other ports"
            )),
            Ok(port) if port > 0 => Ok(Server {
                authority: format!("{host}:{port}"),
            }),
            _ => Err(EXPECTED_URL.to_owned()),
        }
    }
}

/// Form of a base URL.
const EXPECTED_URL: &str = "expected http://host:port";

/// Why the writes are refused on a server whose saves folder follows.
const GAME_SAVES: &str = "saves folder of the game, the writes are refused";

/// Why the writes are refused on servers sharing the saves folder that follows.
const SAME_SAVES: &str = "same saves folder, the writes are refused";

/// Port of the installed application, which runs on the real saves: never compared.
const INSTALLED_PORT: u16 = 8080;

/// What `compare` sends.
pub enum Mode {
    /// The `GET` requests only.
    Reads,
    /// Every request, writes included, in order, then the real writes (`writes.rs`), then the
    /// `GET` requests again.
    Writes,
}

/// What `compare` found.
pub struct Comparison {
    /// Number of requests compared.
    pub count: usize,
    /// One per request whose responses differ, or that a server does not answer, and one per
    /// unreadable golden file.
    pub gaps: Vec<String>,
    /// The writes skipped, and why.
    pub skipped: Vec<String>,
    /// The requests of the exhaustive pass, counted per language and route, in the order met.
    pub summary: Vec<Tally>,
}

/// Requests of a route compared in a combination of languages.
#[derive(Debug, PartialEq)]
pub struct Tally {
    /// `language/itemLanguage`.
    pub label: String,
    /// Path of the route.
    pub family: String,
    pub compared: usize,
    /// Those whose responses differ or that a server does not answer.
    pub different: usize,
}

/// Sends the requests of the golden files `requests` of `golden_dir` to `reference` and to
/// `candidate`, as `mode` says, then the `exhaustive` pass if asked, and returns what it found. The
/// writes and the exhaustive pass, which changes the languages, are refused, and nothing is sent,
/// if a server works on the saves of the game or if both work on the same saves folder.
pub fn compare(
    golden_dir: &Path,
    requests: &[&str],
    reference: &Server,
    candidate: &Server,
    mode: Mode,
    exhaustive: Option<&Exhaustive>,
) -> Comparison {
    let mut found = Comparison {
        count: 0,
        gaps: Vec::new(),
        skipped: Vec::new(),
        summary: Vec::new(),
    };
    let requests = read_requests(golden_dir, requests, &mut found.gaps);
    let sides = (
        Side::read("reference", reference),
        Side::read("candidate", candidate),
    );
    let (reference, candidate) = match sides {
        (Ok(reference), Ok(candidate)) => (reference, candidate),
        (reference, candidate) => {
            found.gaps.extend(reference.err());
            found.gaps.extend(candidate.err());
            return found;
        }
    };
    let steps = |requests: &mut dyn Iterator<Item = &GoldenRequest>| -> Vec<Step> {
        requests
            .map(|request| Step::golden(request, &reference, &candidate))
            .collect()
    };
    let reads = steps(&mut requests.iter().filter(|request| request.method == "GET"));
    if matches!(mode, Mode::Writes) || exhaustive.is_some() {
        let refused = refused_writes(&reference.saves_dir, &candidate.saves_dir);
        if !refused.is_empty() {
            found.gaps.extend(refused);
            return found;
        }
    }
    match mode {
        Mode::Reads => found.run(&reads, "", &reference, &candidate),
        Mode::Writes => {
            found.run(&steps(&mut requests.iter()), "", &reference, &candidate);
            let (real, skipped) = writes::real_writes(&reference, &candidate);
            found.skipped = skipped;
            found.run(&real, "", &reference, &candidate);
            found.run(&reads, AFTER_THE_WRITES, &reference, &candidate);
        }
    }
    if let Some(options) = exhaustive {
        exhaustive::run(&mut found, &reference, &candidate, options);
    }
    found
}

impl Comparison {
    /// Sends `steps` to `reference` and to `candidate`, in order, and records their gaps, labelled
    /// `label`.
    fn run(&mut self, steps: &[Step], label: &str, reference: &Side, candidate: &Side) {
        for step in steps {
            self.record(step, label, reference, candidate);
        }
    }

    /// Sends `step` to `reference` and to `candidate`, records its gap, labelled `label`, and
    /// returns the JSON body of the reference's response (`null` if it does not answer one) and
    /// whether there is a gap.
    fn record(
        &mut self,
        step: &Step,
        label: &str,
        reference: &Side,
        candidate: &Side,
    ) -> (Value, bool) {
        let (gap, reference_body) = step.exchange(reference, candidate);
        let request = format!("{label}{} {}", step.method, step.target);
        let different = gap.is_some();
        self.gaps.extend(gap.map(|gap| format!("{request}: {gap}")));
        self.count += 1;
        (reference_body, different)
    }

    /// Counts a request of the route `family` compared in the languages `label`, `different`
    /// or not.
    fn tally(&mut self, label: &str, family: &str, different: bool) {
        let index = match self
            .summary
            .iter()
            .position(|tally| tally.label == label && tally.family == family)
        {
            Some(index) => index,
            None => {
                self.summary.push(Tally {
                    label: label.to_owned(),
                    family: family.to_owned(),
                    compared: 0,
                    different: 0,
                });
                self.summary.len() - 1
            }
        };
        let tally = &mut self.summary[index];
        tally.compared += 1;
        tally.different += usize::from(different);
    }
}

/// A compared server, with its settings.
struct Side<'a> {
    /// `reference` or `candidate`.
    name: &'static str,
    server: &'a Server,
    /// Settings, as `GET /api/settings` gives them.
    settings: Value,
    /// Saves folder, as the settings give it.
    saves_dir: String,
    /// Backup folder, as `GET /api/backup` gives it, if set.
    backup_dir: Option<String>,
}

impl<'a> Side<'a> {
    /// The JSON body of `request` for this server: its saves and backup folders (empty if it has
    /// none) in place of their markers.
    fn body_of(&self, request: &GoldenRequest) -> Option<String> {
        let backup_dir = self.backup_dir.as_deref().unwrap_or_default();
        request_body(request, &self.saves_dir, backup_dir)
    }

    /// The server `server`, called `name`, with its settings, or why they cannot be read.
    fn read(name: &'static str, server: &'a Server) -> Result<Side<'a>, String> {
        let (settings, saves_dir) =
            settings(server).map_err(|reason| format!("{name}: GET {SETTINGS}: {reason}"))?;
        let mut side = Side {
            name,
            server,
            settings,
            saves_dir,
            backup_dir: None,
        };
        side.backup_dir = side.get_json(BACKUP)["dir"]
            .as_str()
            .filter(|dir| !dir.is_empty())
            .map(str::to_owned);
        Ok(side)
    }

    /// The JSON body of `GET target` on this server, `null` if it does not answer one.
    fn get_json(&self, target: &str) -> Value {
        get(&self.server.authority, target).map_or(Value::Null, |response| json(&response))
    }
}

/// A request sent to both servers, each with its own body.
struct Step {
    method: String,
    /// Path and query.
    target: String,
    /// JSON bodies sent to the reference and to the candidate, if any.
    bodies: (Option<String>, Option<String>),
}

impl Step {
    /// The request of a golden file, its body made for the folders of each server.
    fn golden(request: &GoldenRequest, reference: &Side, candidate: &Side) -> Step {
        Step {
            method: request.method.clone(),
            target: uri(request),
            bodies: (reference.body_of(request), candidate.body_of(request)),
        }
    }

    /// Sends the step to the reference and to the candidate and returns the first gap between their
    /// responses, or why a server does not answer, or `None`; and the JSON body of the reference's
    /// response (`null` if it does not answer one).
    fn exchange(&self, reference: &Side, candidate: &Side) -> (Option<String>, Value) {
        let send_to = |side: &Side, body: &Option<String>| {
            send(
                &side.server.authority,
                &self.method,
                &self.target,
                body.as_deref(),
            )
            .map_err(|reason| format!("{}: {reason}", side.name))
        };
        let responses = (
            send_to(reference, &self.bodies.0),
            send_to(candidate, &self.bodies.1),
        );
        match responses {
            (Ok(reference_response), Ok(candidate_response)) => (
                gap(
                    (&reference_response, reference),
                    (&candidate_response, candidate),
                ),
                json(&reference_response),
            ),
            (reference_response, candidate_response) => {
                let reference_body = reference_response.as_ref().map_or(Value::Null, json);
                (
                    reference_response.err().or(candidate_response.err()),
                    reference_body,
                )
            }
        }
    }
}

/// The JSON body of `response`, `null` if it is not JSON.
fn json(response: &Response) -> Value {
    serde_json::from_slice(&response.body).unwrap_or(Value::Null)
}

/// Golden exchanges that `compare` never sends, though the golden replay plays them with fakes:
/// each asks to open a folder in the Windows Explorer (`POST /api/backup/open-folder`,
/// `POST /api/backup/copies/{day}/open-folder`, `POST /api/logs/open-folder`), which would open a
/// window on the machine of the compared servers, or to delete a backup
/// (`DELETE /api/backup/copies/{day}`), which would send a folder of their copies to the real
/// Recycle Bin; a refusal of the golden files too, since a server whose backup folder or game
/// mode differs could accept it. The import of the data (`POST /api/data/import`) is not sent
/// either: it would replace the files of the data folders of the compared servers.
const NOT_REPLAYED: [&str; 11] = [
    "backup-open-folder",
    "backup-copies-open-folder",
    "error-backup-copies-open-folder-other-mode",
    "error-backup-copies-open-folder-without-mode",
    "error-backup-open-folder-without-dir",
    "logs-open-folder",
    "error-backup-delete-unknown-day",
    "error-backup-delete-other-mode",
    "error-backup-delete-without-mode",
    "backup-delete",
    "error-data-import-missing-zip",
];

/// Route of the settings, which give the saves folder of a server.
const SETTINGS: &str = "/api/settings";

/// Route of the backup settings, which give the backup folder of a server.
const BACKUP: &str = "/api/backup";

/// Label of the reads sent again after the writes.
const AFTER_THE_WRITES: &str = "after the writes: ";

/// The saves folder of the game, as a [`folder_key`]: the writes are refused under it.
const GAME_SAVES_DIR: &str = r"saved games\diablo ii resurrected";

/// Why the writes are refused on servers whose saves folders are `reference_saves` and
/// `candidate_saves`: none if they may be sent.
fn refused_writes(reference_saves: &str, candidate_saves: &str) -> Vec<String> {
    let mut refused: Vec<String> = [
        ("reference", reference_saves),
        ("candidate", candidate_saves),
    ]
    .into_iter()
    .filter(|(_, saves_dir)| folder_key(saves_dir).contains(GAME_SAVES_DIR))
    .map(|(side, saves_dir)| format!("{side}: {GAME_SAVES}: {saves_dir}"))
    .collect();
    if folder_key(reference_saves) == folder_key(candidate_saves) {
        refused.push(format!(
            "reference and candidate: {SAME_SAVES}: {reference_saves}"
        ));
    }
    refused
}

/// `path` compared as Windows compares folders: lowercase, with `\` separators and without a
/// final one.
fn folder_key(path: &str) -> String {
    path.to_lowercase()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_owned()
}

/// The requests of the golden files `requests` of `golden_dir`, in order, without those
/// [`NOT_REPLAYED`]; a golden file without request adds a gap to `gaps`.
fn read_requests(
    golden_dir: &Path,
    requests: &[&str],
    gaps: &mut Vec<String>,
) -> Vec<GoldenRequest> {
    let mut read = Vec::new();
    for name in requests.iter().filter(|name| !NOT_REPLAYED.contains(name)) {
        let request = std::fs::read_to_string(golden_dir.join(format!("{name}.json")))
            .map_err(|error| format!("unreadable ({error})"))
            .and_then(|text| {
                golden_request(&text).map_err(|reason| format!("not a golden exchange: {reason}"))
            });
        match request {
            Ok(request) => read.push(request),
            Err(reason) => gaps.push(format!("{name}.json: {reason}")),
        }
    }
    read
}

/// The settings of `server` and the path of its saves folder, as they give it.
fn settings(server: &Server) -> Result<(Value, String), String> {
    let response = get(&server.authority, SETTINGS)?;
    let settings = json(&response);
    let saves_dir = settings["savesDir"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| "no savesDir".to_owned())?;
    Ok((settings, saves_dir))
}

/// The first gap between the responses of the reference and of the candidate, each with its server,
/// or `None` if they are alike once normalised.
fn gap(reference: (&Response, &Side), candidate: (&Response, &Side)) -> Option<String> {
    let ((reference, reference_saves), (candidate, candidate_saves)) = (reference, candidate);
    if reference.status != candidate.status {
        return Some(format!(
            "status: reference {}, candidate {}",
            reference.status, candidate.status
        ));
    }
    if reference.content_type != candidate.content_type {
        let shown = |content_type: &Option<String>| content_type.clone().unwrap_or("none".into());
        return Some(format!(
            "Content-Type: reference {}, candidate {}",
            shown(&reference.content_type),
            shown(&candidate.content_type)
        ));
    }
    first_difference(
        &body(reference, reference_saves),
        &body(candidate, candidate_saves),
    )
    .map(|found| {
        let at = if found.pointer.is_empty() {
            "the root"
        } else {
            &found.pointer
        };
        format!(
            "body at {at}: reference {}, candidate {}",
            found.reference, found.candidate
        )
    })
}

/// The body of `response` of the server `side`, normalised (its backup folder, if any, as
/// `<BACKUP_DIR>`); a body that is not JSON is taken as a string.
fn body(response: &Response, side: &Side) -> Value {
    let value = serde_json::from_slice(&response.body)
        .unwrap_or_else(|_| Value::from(String::from_utf8_lossy(&response.body)));
    let value = collection_start(environment(None, value));
    normalise(value, &side.saves_dir, side.backup_dir.as_deref(), None)
}

/// Field of the start of a collection, which each server records at its own time.
const STARTED_AT: &str = "startedAt";

/// Field of the date of a find of a collection.
const FOUND_AT: &str = "foundAt";

/// Pointer of the start of the dated collection in progress (`GET /api/collection/dated`).
const DATED_STARTED_AT: &str = "/dated/startedAt";

/// `value` made independent of the time each server started its collection: when it holds a
/// numeric [`STARTED_AT`] at its root (`GET /api/collection`, the start of a dated
/// collection), that start and every date of a find equal to it (the finds taken over at the
/// start) replaced by `<TIMESTAMP>`; otherwise a numeric [`DATED_STARTED_AT`], the start of the
/// dated collection in progress, replaced alike.
fn collection_start(mut value: Value) -> Value {
    if let Some(start) = value.get(STARTED_AT).and_then(Value::as_i64) {
        return dated_at_start(None, value, start);
    }
    if let Some(start) = value
        .pointer_mut(DATED_STARTED_AT)
        .filter(|start| start.is_i64())
    {
        *start = Value::from("<TIMESTAMP>");
    }
    value
}

/// `value`, held by the field `key` (`None` at the top or in an array), its [`STARTED_AT`] and
/// [`FOUND_AT`] equal to `start` replaced by `<TIMESTAMP>`.
fn dated_at_start(key: Option<&str>, value: Value, start: i64) -> Value {
    match value {
        Value::Array(elements) => elements
            .into_iter()
            .map(|element| dated_at_start(None, element, start))
            .collect(),
        Value::Object(members) => members
            .into_iter()
            .map(|(name, member)| {
                let member = dated_at_start(Some(&name), member, start);
                (name, member)
            })
            .collect(),
        value if matches!(key, Some(STARTED_AT | FOUND_AT)) && value.as_i64() == Some(start) => {
            Value::from("<TIMESTAMP>")
        }
        other => other,
    }
}

/// Field of the time of the next scan, which each server plans from its own start.
const NEXT_SCAN_AT: &str = "nextScanAt";

/// `value`, held by the field `key` (`None` at the top or in an array), made independent of
/// the environment of its server beyond [`normalise`]: a [`NEXT_SCAN_AT`] other than 0 (no scan
/// planned) replaced by `<TIMESTAMP>`.
fn environment(key: Option<&str>, value: Value) -> Value {
    match value {
        Value::Array(elements) => elements
            .into_iter()
            .map(|element| environment(None, element))
            .collect(),
        Value::Object(members) => members
            .into_iter()
            .map(|(name, member)| {
                let member = environment(Some(&name), member);
                (name, member)
            })
            .collect(),
        value if key == Some(NEXT_SCAN_AT) && value != 0 => Value::from("<TIMESTAMP>"),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use d2r_test_tag::tag;
    use serde_json::{Value, json};
    use tempfile::TempDir;

    use super::*;
    use crate::compare::fake_server::{
        FakeServer, echo, json_response, multilingual, of, sent, server,
    };
    use crate::fakes::ClosedPort;

    /// [`compare`]: number of requests compared and gaps.
    fn compared(
        golden_dir: &Path,
        requests: &[&str],
        reference: &Server,
        candidate: &Server,
        mode: Mode,
    ) -> (usize, Vec<String>) {
        let found = compare(golden_dir, requests, reference, candidate, mode, None);
        (found.count, found.gaps)
    }

    /// A folder of golden files whose requests are `(name, method, path, params)`.
    fn goldens(requests: &[(&str, &str, &str, Value)]) -> TempDir {
        let dir = TempDir::new().unwrap();
        for (name, method, path, params) in requests {
            let exchange = json!({
                "request": { "method": method, "path": path, "params": params, "body": null },
                "response": { "status": 200, "contentType": "application/json", "body": {} }
            });
            std::fs::write(
                dir.path().join(format!("{name}.json")),
                exchange.to_string(),
            )
            .unwrap();
        }
        dir
    }

    #[tag(unit)]
    #[test]
    fn a_server_is_given_by_its_base_url_with_a_port() {
        for (url, authority) in [
            ("http://127.0.0.1:18191", "127.0.0.1:18191"),
            ("http://localhost:18192/", "localhost:18192"),
            ("http://[::1]:18193", "[::1]:18193"),
        ] {
            assert_eq!(
                Server::parse(url),
                Ok(Server {
                    authority: authority.to_owned()
                }),
                "{url}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_base_url_without_host_or_port_is_refused() {
        for url in [
            "127.0.0.1:18191",
            "https://127.0.0.1:18191",
            "http://localhost",
            "http://:18191",
            "http://localhost:0",
            "http://localhost:65536",
            "http://localhost:18191/api",
        ] {
            assert_eq!(
                Server::parse(url),
                Err("expected http://host:port".to_owned()),
                "{url}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn the_port_of_the_installed_application_is_refused() {
        assert_eq!(
            Server::parse("http://127.0.0.1:8080"),
            Err(
                "port 8080 is the installed application's: start the servers to compare on \
                 other ports"
                    .to_owned()
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn servers_answering_alike_have_no_gap_and_only_the_reads_are_sent() {
        let dir = goldens(&[
            ("a", "GET", "/api/a", json!({ "q": "x y" })),
            ("write", "POST", "/api/rescan", json!({})),
            ("b", "GET", "/api/b", json!({})),
        ]);
        let reference = server(r"C:\reference", echo);
        let candidate = server(r"C:\candidate", echo);
        assert_eq!(
            compared(
                dir.path(),
                &["a", "write", "b"],
                &of(&reference),
                &of(&candidate),
                Mode::Reads
            ),
            (2, Vec::<String>::new())
        );
        for fake in [reference, candidate] {
            let targets: Vec<String> = fake
                .requests()
                .iter()
                .map(|head| head.split(' ').nth(1).unwrap().to_owned())
                .collect();
            assert_eq!(
                targets,
                ["/api/settings", "/api/backup", "/api/a?q=x%20y", "/api/b"]
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn the_values_of_the_time_and_the_saves_folders_are_normalised() {
        fn reference(_: &str) -> Vec<u8> {
            json_response(
                200,
                &json!({ "durationMs": 12, "dir": r"C:\reference\Archive" }),
            )
        }
        fn candidate(_: &str) -> Vec<u8> {
            json_response(
                200,
                &json!({ "durationMs": 7, "dir": r"C:\candidate\Archive" }),
            )
        }
        let dir = goldens(&[("a", "GET", "/api/a", json!({}))]);
        let (reference, candidate) = (
            server(r"C:\reference", reference),
            server(r"C:\candidate", candidate),
        );
        assert_eq!(
            compared(
                dir.path(),
                &["a"],
                &of(&reference),
                &of(&candidate),
                Mode::Reads
            ),
            (1, Vec::<String>::new())
        );
    }

    #[tag(unit)]
    #[test]
    fn the_time_of_the_next_scan_is_normalised_unless_no_scan_is_planned() {
        fn reference(target: &str) -> Vec<u8> {
            let next = if target == "/api/none" {
                0
            } else {
                1796857100280_u64
            };
            json_response(200, &json!({ "nextScanAt": next }))
        }
        fn candidate(_: &str) -> Vec<u8> {
            json_response(200, &json!({ "nextScanAt": 1796857218748_u64 }))
        }
        let dir = goldens(&[
            ("planned", "GET", "/api/planned", json!({})),
            ("none", "GET", "/api/none", json!({})),
        ]);
        let (reference, candidate) = (
            server(r"C:\reference", reference),
            server(r"C:\candidate", candidate),
        );
        assert_eq!(
            compared(
                dir.path(),
                &["planned", "none"],
                &of(&reference),
                &of(&candidate),
                Mode::Reads
            ),
            (
                2,
                vec![
                    "GET /api/none: body at /nextScanAt: reference 0, candidate \"<TIMESTAMP>\""
                        .to_owned()
                ]
            )
        );
    }

    /// A collection started at `started_at`, holding an entry found before its start, dated
    /// then, an entry of the Chronicle dated `chronicle_at`, and a missing one.
    fn collection(started_at: i64, chronicle_at: i64) -> Vec<u8> {
        let found = |key: &str, at: i64, origin: &str| json!({ "key": key, "find": { "foundAt": at, "origin": origin } });
        json_response(
            200,
            &json!({
                "startedAt": started_at,
                "entries": [
                    found("rune:r01", started_at, "foundBefore"),
                    found("unique:3", chronicle_at, "chronicle"),
                    { "key": "rune:r02", "find": null }
                ],
                "lastFinds": [{ "key": "rune:r01", "foundAt": started_at }],
                "progress": [{ "date": "2026-12-19", "found": 2 }]
            }),
        )
    }

    #[tag(unit)]
    #[test]
    fn the_start_of_a_collection_and_its_finds_dated_then_are_normalised() {
        let dir = goldens(&[
            ("same", "GET", "/api/same", json!({})),
            ("chronicle", "GET", "/api/chronicle", json!({})),
        ]);
        let (reference, candidate) = (
            server(r"C:\reference", |_| collection(1_796_083_200_000, 50)),
            server(r"C:\candidate", |target| {
                let chronicle_at = if target == "/api/same" { 50 } else { 60 };
                collection(1_796_083_201_234, chronicle_at)
            }),
        );
        assert_eq!(
            compared(
                dir.path(),
                &["same", "chronicle"],
                &of(&reference),
                &of(&candidate),
                Mode::Reads
            ),
            (
                2,
                vec![
                    "GET /api/chronicle: body at /entries/1/find/foundAt: reference 50, \
                     candidate 60"
                        .to_owned()
                ]
            )
        );
    }

    /// The dated collections of a server, the one in progress started at `started_at`.
    fn dated(started_at: Value) -> Vec<u8> {
        let dated = json!({ "state": "inProgress", "startedAt": started_at });
        json_response(200, &json!({ "enabled": true, "dated": dated }))
    }

    #[tag(unit)]
    #[test]
    fn the_start_of_a_dated_collection_in_progress_is_normalised() {
        let dir = goldens(&[("dated", "GET", "/api/collection/dated", json!({}))]);
        let reference = server(r"C:\reference", |_| dated(json!(1_796_083_200_000_i64)));
        let compare = |candidate: &FakeServer| {
            compared(
                dir.path(),
                &["dated"],
                &of(&reference),
                &of(candidate),
                Mode::Reads,
            )
        };
        let candidate = server(r"C:\candidate", |_| dated(json!(1_796_083_201_234_i64)));
        assert_eq!(compare(&candidate), (1, Vec::<String>::new()));
        // none in progress on one server: its start is no date
        let none = server(r"C:\candidate", |_| dated(Value::Null));
        assert_eq!(
            compare(&none),
            (
                1,
                vec![
                    "GET /api/collection/dated: body at /dated/startedAt: reference \
                     \"<TIMESTAMP>\", candidate null"
                        .to_owned()
                ]
            )
        );
    }

    /// A server whose saves folder is `saves_dir` and backup folder `backup_dir`; it answers
    /// the other requests with their target and a run of a copy into `backup_dir`.
    fn with_backup(saves_dir: &'static str, backup_dir: &'static str) -> FakeServer {
        FakeServer::start(move |target| match target {
            "/api/settings" => json_response(200, &json!({ "savesDir": saves_dir })),
            "/api/backup" => json_response(200, &json!({ "enabled": true, "dir": backup_dir })),
            _ => json_response(
                200,
                &json!({
                    "target": target,
                    "items": [{ "targetDir": format!(r"{backup_dir}\20261209") }]
                }),
            ),
        })
    }

    #[tag(unit)]
    #[test]
    fn the_backup_folder_of_each_server_is_normalised() {
        let dir = goldens(&[
            ("backup", "GET", "/api/backup", json!({})),
            ("runs", "GET", "/api/backup/runs", json!({})),
        ]);
        let reference = with_backup(r"C:\reference", r"C:\reference-backups");
        let candidate = with_backup(r"C:\candidate", r"D:\candidate\backups");
        assert_eq!(
            compared(
                dir.path(),
                &["backup", "runs"],
                &of(&reference),
                &of(&candidate),
                Mode::Reads
            ),
            (2, Vec::<String>::new())
        );
    }

    #[tag(unit)]
    #[test]
    fn the_backup_folder_marker_of_a_written_body_is_the_backup_folder_of_each_server() {
        let dir = golden_writes(&[(
            "put",
            "PUT",
            "/api/backup",
            Some(r#"{"dir":"<BACKUP_DIR>"}"#),
        )]);
        let reference = with_backup(r"C:\reference", r"C:\reference-backups");
        let candidate = with_backup(r"C:\candidate", "");
        compared(
            dir.path(),
            &["put"],
            &of(&reference),
            &of(&candidate),
            Mode::Writes,
        );
        for (fake, body) in [
            (reference, r#"{"dir":"C:\\reference-backups"}"#),
            (candidate, r#"{"dir":""}"#),
        ] {
            let sent = sent(&fake);
            assert_eq!(sent[1], format!("PUT /api/backup {body}"));
        }
    }

    #[tag(unit)]
    #[test]
    fn a_backup_folder_not_set_replaces_nothing() {
        let dir = goldens(&[("runs", "GET", "/api/backup/runs", json!({}))]);
        let reference = with_backup(r"C:\reference", "");
        let candidate = with_backup(r"C:\candidate", r"D:\candidate\backups");
        assert_eq!(
            compared(dir.path(), &["runs"], &of(&reference), &of(&candidate), Mode::Reads),
            (
                1,
                vec![
                    r#"GET /api/backup/runs: body at /items/0/targetDir: reference "\\20261209", candidate "<BACKUP_DIR>\\20261209""#
                        .to_owned()
                ]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn each_request_answered_differently_is_reported_with_its_first_gap() {
        fn candidate(target: &str) -> Vec<u8> {
            match target {
                "/api/status" => json_response(500, &json!({ "target": target })),
                "/api/type" => b"HTTP/1.1 200 OK\r\n\r\n{\"target\":\"/api/type\"}".to_vec(),
                "/api/body" => json_response(200, &json!({ "target": "other" })),
                "/api/text" => {
                    b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\noops".to_vec()
                }
                _ => echo(target),
            }
        }
        let dir = goldens(&[
            ("status", "GET", "/api/status", json!({})),
            ("type", "GET", "/api/type", json!({})),
            ("same", "GET", "/api/same", json!({})),
            ("body", "GET", "/api/body", json!({})),
            ("text", "GET", "/api/text", json!({})),
        ]);
        let (reference, candidate) = (
            server(r"C:\reference", echo),
            server(r"C:\candidate", candidate),
        );
        assert_eq!(
            compared(
                dir.path(),
                &["status", "type", "same", "body", "text"],
                &of(&reference),
                &of(&candidate),
                Mode::Reads
            ),
            (
                5,
                vec![
                    "GET /api/status: status: reference 200, candidate 500".to_owned(),
                    "GET /api/type: Content-Type: reference application/json, candidate none".to_owned(),
                    "GET /api/body: body at /target: reference \"/api/body\", candidate \"other\"".to_owned(),
                    "GET /api/text: body at the root: reference {\"target\":\"/api/text\"}, candidate \"oops\""
                        .to_owned(),
                ]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_request_that_a_server_does_not_answer_is_reported() {
        fn reference(target: &str) -> Vec<u8> {
            match target {
                "/api/b" => b"garbage".to_vec(),
                _ => echo(target),
            }
        }
        fn candidate(target: &str) -> Vec<u8> {
            match target {
                "/api/a" | "/api/b" => b"garbage".to_vec(),
                _ => echo(target),
            }
        }
        let dir = goldens(&[
            ("a", "GET", "/api/a", json!({})),
            ("b", "GET", "/api/b", json!({})),
            ("c", "GET", "/api/c", json!({})),
        ]);
        let (reference, candidate) = (
            server(r"C:\reference", reference),
            server(r"C:\candidate", candidate),
        );
        assert_eq!(
            compared(
                dir.path(),
                &["a", "b", "c"],
                &of(&reference),
                &of(&candidate),
                Mode::Reads
            ),
            (
                3,
                vec![
                    format!(
                        "GET /api/a: candidate: {}: malformed HTTP response",
                        candidate.authority
                    ),
                    format!(
                        "GET /api/b: reference: {}: malformed HTTP response",
                        reference.authority
                    )
                ]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn without_the_saves_folder_of_a_server_nothing_is_compared() {
        let closed = ClosedPort::new();
        let stopped = Server {
            authority: closed.authority(),
        };
        let without_folder = FakeServer::start(|_| json_response(200, &json!({ "savesDir": 1 })));
        let dir = goldens(&[("a", "GET", "/api/a", json!({}))]);
        let (count, gaps) = compared(
            dir.path(),
            &["a"],
            &of(&without_folder),
            &stopped,
            Mode::Reads,
        );
        assert_eq!(count, 0);
        assert_eq!(gaps.len(), 2, "{gaps:?}");
        assert_eq!(gaps[0], "reference: GET /api/settings: no savesDir");
        let refused = format!("candidate: GET /api/settings: {}: ", stopped.authority);
        assert!(gaps[1].starts_with(&refused), "{gaps:?}");
        assert_eq!(without_folder.requests().len(), 1);
    }

    #[tag(unit)]
    #[test]
    fn a_golden_file_without_request_is_reported_and_the_others_compared() {
        let dir = goldens(&[("a", "GET", "/api/a", json!({}))]);
        std::fs::write(dir.path().join("broken.json"), "{}").unwrap();
        let (reference, candidate) = (server(r"C:\reference", echo), server(r"C:\candidate", echo));
        let (count, gaps) = compared(
            dir.path(),
            &["missing", "broken", "a"],
            &of(&reference),
            &of(&candidate),
            Mode::Reads,
        );
        assert_eq!(count, 1);
        assert_eq!(gaps.len(), 2, "{gaps:?}");
        assert!(
            gaps[0].starts_with("missing.json: unreadable ("),
            "{gaps:?}"
        );
        assert_eq!(
            gaps[1],
            "broken.json: not a golden exchange: missing field `request`"
        );
    }

    #[tag(integration)]
    #[test]
    fn the_reads_of_the_golden_files_of_the_api_are_all_compared() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../testdata/golden/api/en");
        let (reference, candidate) = (server(r"C:\reference", echo), server(r"C:\candidate", echo));
        let (count, gaps) = compared(
            &dir,
            &d2r_replay::API_REQUESTS,
            &of(&reference),
            &of(&candidate),
            Mode::Reads,
        );
        assert_eq!((count, gaps), (150, Vec::<String>::new()));
        let first = format!(
            "GET /api/status HTTP/1.0\r\nHost: {}\r\n",
            candidate.authority
        );
        assert!(candidate.requests()[2].starts_with(&first));
        assert_eq!(candidate.requests().len(), 152);
    }

    /// A folder of golden files whose requests are `(name, method, path, body)`.
    fn golden_writes(requests: &[(&str, &str, &str, Option<&str>)]) -> TempDir {
        let dir = TempDir::new().unwrap();
        for (name, method, path, body) in requests {
            let request = json!({ "method": method, "path": path, "params": {}, "body": body });
            std::fs::write(
                dir.path().join(format!("{name}.json")),
                json!({ "request": request }).to_string(),
            )
            .unwrap();
        }
        dir
    }

    #[tag(unit)]
    #[test]
    fn with_the_writes_every_request_is_sent_in_order_then_the_reads_again() {
        let dir = golden_writes(&[
            ("a", "GET", "/api/a", None),
            (
                "put",
                "PUT",
                "/api/backup",
                Some(r#"{"dir":"<SAVES_DIR>/copies"}"#),
            ),
            ("delete", "DELETE", "/api/folders/Nope", None),
            ("b", "GET", "/api/b", None),
        ]);
        let (reference, candidate) = (server(r"C:\reference", echo), server(r"D:\candidate", echo));
        assert_eq!(
            compared(
                dir.path(),
                &["a", "put", "delete", "b"],
                &of(&reference),
                &of(&candidate),
                Mode::Writes
            ),
            (9, Vec::<String>::new())
        );
        for (fake, saves_dir) in [(reference, r"C:\\reference"), (candidate, r"D:\\candidate")] {
            assert_eq!(
                sent(&fake),
                [
                    "GET /api/backup".to_owned(),
                    "GET /api/a".to_owned(),
                    format!(r#"PUT /api/backup {{"dir":"{saves_dir}/copies"}}"#),
                    "DELETE /api/folders/Nope".to_owned(),
                    "GET /api/b".to_owned(),
                    "GET /api/characters".to_owned(),
                    r#"POST /api/folders {"name":"xtask-compare"}"#.to_owned(),
                    r#"PATCH /api/folders/xtask-compare {"newName":"xtask-compare-renamed"}"#
                        .to_owned(),
                    "DELETE /api/folders/xtask-compare-renamed".to_owned(),
                    "GET /api/a".to_owned(),
                    "GET /api/b".to_owned(),
                ]
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn the_gaps_of_the_writes_and_of_the_reads_after_them_are_reported() {
        let written = Arc::new(AtomicBool::new(false));
        let candidate = FakeServer::start(move |target| match target {
            "/api/settings" => json_response(200, &json!({ "savesDir": r"C:\candidate" })),
            "/api/rescan" => {
                written.store(true, Ordering::SeqCst);
                json_response(500, &json!({}))
            }
            "/api/a" if written.load(Ordering::SeqCst) => {
                json_response(200, &json!({ "target": "?" }))
            }
            _ => echo(target),
        });
        let reference = server(r"C:\reference", |target| match target {
            "/api/rescan" => json_response(200, &json!({})),
            _ => echo(target),
        });
        let dir = golden_writes(&[
            ("a", "GET", "/api/a", None),
            ("rescan", "POST", "/api/rescan", None),
        ]);
        assert_eq!(
            compared(
                dir.path(),
                &["a", "rescan"],
                &of(&reference),
                &of(&candidate),
                Mode::Writes
            ),
            (
                6,
                vec![
                    "POST /api/rescan: status: reference 200, candidate 500".to_owned(),
                    "after the writes: GET /api/a: body at /target: reference \"/api/a\", candidate \"?\""
                        .to_owned(),
                ]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn the_writes_are_refused_on_the_saves_of_the_game() {
        let reference = server(r"C:\Users\me\Saved Games\Diablo II Resurrected", echo);
        let candidate = server("c:/users/me/saved games/diablo ii resurrected/sub", echo);
        let dir = golden_writes(&[("rescan", "POST", "/api/rescan", None)]);
        assert_eq!(
            compared(
                dir.path(),
                &["rescan"],
                &of(&reference),
                &of(&candidate),
                Mode::Writes
            ),
            (
                0,
                vec![
                    format!(
                        "reference: {GAME_SAVES}: {}",
                        r"C:\Users\me\Saved Games\Diablo II Resurrected"
                    ),
                    format!(
                        "candidate: {GAME_SAVES}: c:/users/me/saved games/diablo ii resurrected/sub"
                    ),
                ]
            )
        );
        assert_eq!(reference.requests().len(), 2);
        assert_eq!(candidate.requests().len(), 2);
    }

    #[tag(unit)]
    #[test]
    fn the_writes_are_refused_when_both_servers_share_their_saves_folder() {
        let reference = server(r"C:\Copies\Saves\", echo);
        let candidate = server("c:/copies/saves", echo);
        let dir = golden_writes(&[("rescan", "POST", "/api/rescan", None)]);
        assert_eq!(
            compared(
                dir.path(),
                &["rescan"],
                &of(&reference),
                &of(&candidate),
                Mode::Writes
            ),
            (
                0,
                vec![format!(
                    r"reference and candidate: {SAME_SAVES}: C:\Copies\Saves\"
                )]
            )
        );
        assert_eq!(reference.requests().len(), 2);
        assert_eq!(candidate.requests().len(), 2);
    }

    #[tag(unit)]
    #[test]
    fn the_reads_alone_are_allowed_on_the_saves_of_the_game() {
        let saves = r"C:\Users\me\Saved Games\Diablo II Resurrected";
        let (reference, candidate) = (server(saves, echo), server(saves, echo));
        let dir = golden_writes(&[("a", "GET", "/api/a", None)]);
        assert_eq!(
            compared(
                dir.path(),
                &["a"],
                &of(&reference),
                &of(&candidate),
                Mode::Reads
            ),
            (1, Vec::<String>::new())
        );
    }

    #[tag(integration)]
    #[test]
    fn the_golden_files_of_the_api_are_all_compared_with_the_writes() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../testdata/golden/api/en");
        let (reference, candidate) = (server(r"C:\reference", echo), server(r"C:\candidate", echo));
        let (count, gaps) = compared(
            &dir,
            &d2r_replay::API_REQUESTS,
            &of(&reference),
            &of(&candidate),
            Mode::Writes,
        );
        assert_eq!((count, gaps), (397, Vec::<String>::new()));
        let requests = candidate.requests();
        assert!(requests[114].starts_with("DELETE /api/characters HTTP/1.0\r\n"));
        assert!(requests[245].starts_with("POST /api/rescan HTTP/1.0\r\n"));
        assert!(requests[246].starts_with("GET /api/characters HTTP/1.0\r\n"));
        assert!(requests[250].starts_with("GET /api/status HTTP/1.0\r\n"));
        assert_eq!(requests.len(), 400);
        assert!(
            !requests
                .iter()
                .any(|request| request.contains("/open-folder ")),
            "{requests:?}"
        );
        assert!(
            !requests
                .iter()
                .any(|request| request.starts_with("DELETE /api/backup/copies/")),
            "{requests:?}"
        );
        assert!(
            !requests
                .iter()
                .any(|request| request.starts_with("POST /api/data/import ")),
            "{requests:?}"
        );
        assert!(
            requests
                .iter()
                .any(|request| request.starts_with("POST /api/data/import/inspect ")),
            "{requests:?}"
        );
    }

    /// `cargo xtask <args>` in `workspace`, whose golden files are `GET /api/<name>`: exit code
    /// and output.
    fn xtask(args: &[&str]) -> (u8, String) {
        let mut workspace = crate::fakes::Workspace::new();
        for name in d2r_replay::API_REQUESTS {
            let request = json!({ "method": "GET", "path": format!("/api/{name}"), "params": {}, "body": null });
            let exchange = json!({ "request": request });
            workspace.write(
                &format!("testdata/golden/api/en/{name}.json"),
                &exchange.to_string(),
            );
        }
        let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        let root = workspace.root().to_path_buf();
        let mut output = Vec::new();
        let code = crate::cli::run(&args, &root, &mut workspace.runner, &mut output);
        assert!(workspace.runner.calls.is_empty());
        (code, String::from_utf8(output).unwrap())
    }

    fn url(fake: &FakeServer) -> String {
        format!("http://{}", fake.authority)
    }

    #[tag(unit)]
    #[test]
    fn the_command_says_when_the_responses_are_alike() {
        let (reference, candidate) = (server(r"C:\reference", echo), server(r"C:\candidate", echo));
        assert_eq!(
            xtask(&[
                "compare",
                "--reference",
                &url(&reference),
                "--candidate",
                &url(&candidate)
            ]),
            (0, "SAME RESPONSES (244 requests)\n".to_owned())
        );
    }

    #[tag(unit)]
    #[test]
    fn the_command_sends_the_writes_then_the_reads_again_when_asked() {
        let (reference, candidate) = (server(r"C:\reference", echo), server(r"C:\candidate", echo));
        assert_eq!(
            xtask(&[
                "compare",
                "--reference",
                &url(&reference),
                "--candidate",
                &url(&candidate),
                "--writes"
            ]),
            (
                0,
                "POST /api/characters/move skipped: no active character in both copies\n\
                 PUT /api/settings skipped: muleRegex missing from the settings\n\
                 POST /api/backup/run skipped: the backup folder is not set on both servers\n\
                 SAME RESPONSES (491 requests)\n"
                    .to_owned()
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn the_help_of_the_command_warns_that_the_writes_need_copies() {
        let (code, text) = xtask(&["compare", "--help"]);
        assert_eq!(code, 0);
        assert!(
            text.contains(
                "      --writes            Also send the writes of the golden files, then the reads \
                 again. They change the saves, the settings and the backups of the servers: \
                 start both on disposable COPIES of the saves only\n"
            ),
            "{text}"
        );
    }

    #[tag(unit)]
    #[test]
    fn the_command_prints_each_gap_then_their_count() {
        fn candidate(target: &str) -> Vec<u8> {
            match target {
                "/api/status" => json_response(500, &json!({ "target": target })),
                _ => echo(target),
            }
        }
        let (reference, candidate) = (
            server(r"C:\reference", echo),
            server(r"C:\candidate", candidate),
        );
        assert_eq!(
            xtask(&[
                "compare",
                "--reference",
                &url(&reference),
                "--candidate",
                &url(&candidate)
            ]),
            (
                1,
                "GET /api/status: status: reference 200, candidate 500\n1 gap(s)\n".to_owned()
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn the_command_refuses_the_port_of_the_installed_application() {
        let (code, text) = xtask(&[
            "compare",
            "--reference",
            "http://127.0.0.1:8080",
            "--candidate",
            "http://127.0.0.1:18192",
        ]);
        assert_eq!(code, 2);
        assert!(
            text.starts_with(
                "error: invalid value 'http://127.0.0.1:8080' for '--reference <URL>': port 8080 is \
                 the installed application's"
            ),
            "{text}"
        );
    }

    #[tag(unit)]
    #[test]
    fn the_command_needs_both_servers() {
        let (code, text) = xtask(&["compare", "--reference", "http://127.0.0.1:18191"]);
        assert_eq!(code, 2);
        assert!(
            text.ends_with(
                "\n\nUsage: cargo xtask compare --reference <URL> --candidate <URL>\n\n\
                 For more information, try '--help'.\n"
            ),
            "{text}"
        );
    }

    #[tag(unit)]
    #[test]
    fn the_command_refuses_the_removed_server_options() {
        for (refused, args) in [
            (
                "--java",
                [
                    "--java",
                    "http://127.0.0.1:18191",
                    "--rust",
                    "http://127.0.0.1:18192",
                ],
            ),
            (
                "--rust",
                [
                    "--reference",
                    "http://127.0.0.1:18191",
                    "--rust",
                    "http://127.0.0.1:18192",
                ],
            ),
            (
                "--java",
                [
                    "--java",
                    "http://127.0.0.1:18191",
                    "--candidate",
                    "http://127.0.0.1:18192",
                ],
            ),
        ] {
            let (code, text) = xtask(&[&["compare"][..], &args[..]].concat());
            assert_eq!(code, 2);
            assert!(
                text.starts_with(&format!("error: unexpected argument '{refused}' found")),
                "{text}"
            );
        }
    }

    /// Answers its target, whatever the languages.
    fn targets_echo(_: &str, target: &str) -> Vec<u8> {
        echo(target)
    }

    #[tag(unit)]
    #[test]
    fn the_command_compares_every_datum_in_the_four_combinations_of_languages_when_asked() {
        let reference = multilingual(r"C:\reference", ("en", "en"), targets_echo);
        let candidate = multilingual(r"C:\candidate", ("en", "en"), targets_echo);
        let mut expected = String::new();
        for languages in ["en/en", "fr/fr", "en/fr", "fr/en"] {
            for (family, compared) in [
                ("/api/folders", 1),
                ("/api/characters", 1),
                ("/api/stashes", 1),
                ("/api/items", 3),
            ] {
                expected += &format!(
                    "{languages} {family}: {compared} compared, {compared} identical, 0 different\n"
                );
            }
        }
        expected += "SAME RESPONSES (268 requests)\n";
        assert_eq!(
            xtask(&[
                "compare",
                "--reference",
                &url(&reference),
                "--candidate",
                &url(&candidate),
                "--exhaustive"
            ]),
            (0, expected)
        );
    }

    #[tag(unit)]
    #[test]
    fn the_command_sends_the_writes_before_the_exhaustive_pass_and_shows_200_gaps_at_most() {
        // the reads of the characters, of a set, of the runewords, of the dated collections, of the
        // catalogue, of the spare copies, of the identifiers of the items, of the items described
        // from the tables and of the logs of the overlay are answered alike, so that the gaps of
        // the writes stay among the 200 shown
        fn candidate(_: &str, target: &str) -> Vec<u8> {
            let alike = [
                "/api/character-",
                "/api/set-Arctic-Gear",
                "/api/runeword-",
                "/api/error-runeword-",
                "/api/collection-dated",
                "/api/error-collection-dated",
                "/api/error-collection-trophy",
                "/api/error-collection-which",
                "/api/catalogue-",
                "/api/error-catalogue-",
                "/api/reference-",
                "/api/error-reference-",
                "/api/logs-overlay",
                "/api/spare",
                "/api/items-ids",
                "/api/error-logs-source",
            ];
            if alike.iter().any(|prefix| target.starts_with(prefix)) {
                return echo(target);
            }
            json_response(200, &json!({ "target": format!("candidate {target}") }))
        }
        let reference = multilingual(r"C:\reference", ("en", "en"), targets_echo);
        let candidate = multilingual(r"C:\candidate", ("en", "en"), candidate);
        let (code, text) = xtask(&[
            "compare",
            "--reference",
            &url(&reference),
            "--candidate",
            &url(&candidate),
            "--writes",
            "--exhaustive",
            "--max-searches",
            "7",
        ]);
        assert_eq!(code, 1);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 3 + 16 + 200 + 2, "{text}");
        assert_eq!(
            lines[3],
            "en/en /api/folders: 1 compared, 0 identical, 1 different"
        );
        assert!(
            lines[19].starts_with("GET /api/backup: body at /target: "),
            "{text}"
        );
        // the last golden request is sent before the real sequence, among the 200 gaps shown
        assert!(lines[206].starts_with("GET /api/rescan: "), "{text}");
        assert!(lines[207].starts_with("POST /api/folders: "), "{text}");
        assert_eq!(lines[219..], ["203 more gaps not shown", "403 gap(s)"]);
    }

    #[tag(unit)]
    #[test]
    fn the_cap_of_the_searches_needs_the_exhaustive_pass() {
        let (code, text) = xtask(&[
            "compare",
            "--reference",
            "http://127.0.0.1:18191",
            "--candidate",
            "http://127.0.0.1:18192",
            "--max-searches",
            "7",
        ]);
        assert_eq!(code, 2);
        assert!(
            text.starts_with(
                "error: the following required arguments were not provided:\n  --exhaustive"
            ),
            "{text}"
        );
    }

    #[tag(unit)]
    #[test]
    fn the_help_of_the_command_describes_the_exhaustive_pass() {
        let (code, text) = xtask(&["compare", "--help"]);
        assert_eq!(code, 0);
        for option in [
            "      --exhaustive        Also compare every character, stash, page of items, \
             unique and set, and a search per item name, found in the responses of the \
             reference, in the four combinations of languages (en/en, fr/fr, en/fr, fr/en). It changes \
             the languages of the servers, given back at the end: start both on disposable \
             COPIES of the saves only\n",
            "      --max-searches <N>  Searches per item name in each combination of \
             languages, at most, spread over the sorted names [default: 500]\n",
        ] {
            assert!(text.contains(option), "{text}");
        }
    }
}
