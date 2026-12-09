//! `cargo xtask compare`: the responses of the Java and Rust servers, both already running on
//! copies of the saves, compared on the read routes (step 7.1 of the migration plan) and, with
//! `--writes`, on the writes too (step 7.2). The requests are those of the API golden files, in
//! the order of their index: their `GET` requests or, with the writes, all of them, then real
//! writes made for the comparison (`compare/writes.rs`), then the `GET` requests again. The
//! responses are normalised like the replay of the golden files before being compared, and so
//! are the time of the next scan and the backup folder, which depend on each server.

use std::path::Path;

use d2r_replay::{GoldenRequest, golden_request, normalise, request_body, uri};
use serde_json::Value;

use crate::compare::difference::first_difference;
use crate::compare::http::{Response, get, send};

mod difference;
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
}

/// Sends the requests of the golden files `requests` of `golden_dir` to `java` and to `rust`,
/// as `mode` says, and returns what it found. The writes are refused, and nothing is sent, if a
/// server works on the saves of the game or if both work on the same saves folder.
pub fn compare(
    golden_dir: &Path,
    requests: &[&str],
    java: &Server,
    rust: &Server,
    mode: Mode,
) -> Comparison {
    let mut found = Comparison {
        count: 0,
        gaps: Vec::new(),
        skipped: Vec::new(),
    };
    let requests = read_requests(golden_dir, requests, &mut found.gaps);
    let sides = (Side::read("java", java), Side::read("rust", rust));
    let (java, rust) = match sides {
        (Ok(java), Ok(rust)) => (java, rust),
        (java, rust) => {
            found.gaps.extend(java.err());
            found.gaps.extend(rust.err());
            return found;
        }
    };
    let steps = |requests: &mut dyn Iterator<Item = &GoldenRequest>| -> Vec<Step> {
        requests
            .map(|request| Step::golden(request, &java, &rust))
            .collect()
    };
    let reads = steps(&mut requests.iter().filter(|request| request.method == "GET"));
    match mode {
        Mode::Reads => found.run(&reads, "", &java, &rust),
        Mode::Writes => {
            let refused = refused_writes(&java.saves_dir, &rust.saves_dir);
            if !refused.is_empty() {
                found.gaps.extend(refused);
                return found;
            }
            found.run(&steps(&mut requests.iter()), "", &java, &rust);
            let (real, skipped) = writes::real_writes(&java, &rust);
            found.skipped = skipped;
            found.run(&real, "", &java, &rust);
            found.run(&reads, AFTER_THE_WRITES, &java, &rust);
        }
    }
    found
}

impl Comparison {
    /// Sends `steps` to `java` and to `rust`, in order, and records their gaps, labelled
    /// `label`.
    fn run(&mut self, steps: &[Step], label: &str, java: &Side, rust: &Side) {
        for step in steps {
            let gap = step.exchange(java, rust);
            let request = format!("{label}{} {}", step.method, step.target);
            self.gaps.extend(gap.map(|gap| format!("{request}: {gap}")));
        }
        self.count += steps.len();
    }
}

/// A compared server, with its settings.
struct Side<'a> {
    /// `java` or `rust`.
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
        get(&self.server.authority, target)
            .ok()
            .and_then(|response| serde_json::from_slice(&response.body).ok())
            .unwrap_or(Value::Null)
    }
}

/// A request sent to both servers, each with its own body.
struct Step {
    method: String,
    /// Path and query.
    target: String,
    /// JSON bodies sent to the Java and to the Rust, if any.
    bodies: (Option<String>, Option<String>),
}

impl Step {
    /// The request of a golden file, its body made for the saves folder of each server.
    fn golden(request: &GoldenRequest, java: &Side, rust: &Side) -> Step {
        Step {
            method: request.method.clone(),
            target: uri(request),
            bodies: (
                request_body(request, &java.saves_dir),
                request_body(request, &rust.saves_dir),
            ),
        }
    }

    /// Sends the step to the Java and to the Rust and returns the first gap between their
    /// responses, or why a server does not answer, or `None`.
    fn exchange(&self, java: &Side, rust: &Side) -> Option<String> {
        let send_to = |side: &Side, body: &Option<String>| {
            send(
                &side.server.authority,
                &self.method,
                &self.target,
                body.as_deref(),
            )
            .map_err(|reason| format!("{}: {reason}", side.name))
        };
        let responses = (send_to(java, &self.bodies.0), send_to(rust, &self.bodies.1));
        match responses {
            (Ok(java_response), Ok(rust_response)) => {
                gap((&java_response, java), (&rust_response, rust))
            }
            (java_response, rust_response) => java_response.err().or(rust_response.err()),
        }
    }
}

/// Route of the settings, which give the saves folder of a server.
const SETTINGS: &str = "/api/settings";

/// Route of the backup settings, which give the backup folder of a server.
const BACKUP: &str = "/api/backup";

/// Label of the reads sent again after the writes.
const AFTER_THE_WRITES: &str = "after the writes: ";

/// The saves folder of the game, as a [`folder_key`]: the writes are refused under it.
const GAME_SAVES_DIR: &str = r"saved games\diablo ii resurrected";

/// Why the writes are refused on servers whose saves folders are `java_saves` and `rust_saves`:
/// none if they may be sent.
fn refused_writes(java_saves: &str, rust_saves: &str) -> Vec<String> {
    let mut refused: Vec<String> = [("java", java_saves), ("rust", rust_saves)]
        .into_iter()
        .filter(|(_, saves_dir)| folder_key(saves_dir).contains(GAME_SAVES_DIR))
        .map(|(side, saves_dir)| format!("{side}: {GAME_SAVES}: {saves_dir}"))
        .collect();
    if folder_key(java_saves) == folder_key(rust_saves) {
        refused.push(format!("java and rust: {SAME_SAVES}: {java_saves}"));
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

/// The requests of the golden files `requests` of `golden_dir`, in order; a golden file without
/// request adds a gap to `gaps`.
fn read_requests(
    golden_dir: &Path,
    requests: &[&str],
    gaps: &mut Vec<String>,
) -> Vec<GoldenRequest> {
    let mut read = Vec::new();
    for name in requests {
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
    let settings: Value = serde_json::from_slice(&response.body).unwrap_or(Value::Null);
    let saves_dir = settings["savesDir"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| "no savesDir".to_owned())?;
    Ok((settings, saves_dir))
}

/// The first gap between the responses of the Java and of the Rust, each with its server, or
/// `None` if they are alike once normalised.
fn gap(java: (&Response, &Side), rust: (&Response, &Side)) -> Option<String> {
    let ((java, java_saves), (rust, rust_saves)) = (java, rust);
    if java.status != rust.status {
        return Some(format!(
            "status: java {}, rust {}",
            java.status, rust.status
        ));
    }
    if java.content_type != rust.content_type {
        let shown = |content_type: &Option<String>| content_type.clone().unwrap_or("none".into());
        return Some(format!(
            "Content-Type: java {}, rust {}",
            shown(&java.content_type),
            shown(&rust.content_type)
        ));
    }
    first_difference(&body(java, java_saves), &body(rust, rust_saves)).map(|found| {
        let at = if found.pointer.is_empty() {
            "the root"
        } else {
            &found.pointer
        };
        format!("body at {at}: java {}, rust {}", found.java, found.rust)
    })
}

/// The body of `response` of the server `side`, normalised; a body that is not JSON is taken as
/// a string.
fn body(response: &Response, side: &Side) -> Value {
    let value = serde_json::from_slice(&response.body)
        .unwrap_or_else(|_| Value::from(String::from_utf8_lossy(&response.body)));
    let value = environment(None, value, side.backup_dir.as_deref());
    normalise(value, &side.saves_dir, None)
}

/// Marker of the backup folder of a server.
const BACKUP_DIR: &str = "<BACKUP_DIR>";

/// Field of the time of the next scan, which each server plans from its own start.
const NEXT_SCAN_AT: &str = "nextScanAt";

/// `value`, held by the field `key` (`None` at the top or in an array), made independent of
/// the environment of its server beyond [`normalise`]: a [`NEXT_SCAN_AT`] other than 0 (no scan
/// planned) replaced by `<TIMESTAMP>` and the backup folder `backup_dir`, if any, by
/// [`BACKUP_DIR`] in the strings. Done before [`normalise`], so that a backup folder named
/// after the saves folder (`<saves>-backups`) is still recognised.
fn environment(key: Option<&str>, value: Value, backup_dir: Option<&str>) -> Value {
    match value {
        Value::Array(elements) => elements
            .into_iter()
            .map(|element| environment(None, element, backup_dir))
            .collect(),
        Value::Object(members) => members
            .into_iter()
            .map(|(name, member)| {
                let member = environment(Some(&name), member, backup_dir);
                (name, member)
            })
            .collect(),
        Value::String(text) => match backup_dir {
            Some(dir) => Value::from(text.replace(dir, BACKUP_DIR)),
            None => Value::from(text),
        },
        value if key == Some(NEXT_SCAN_AT) && value != 0 => Value::from("<TIMESTAMP>"),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use serde_json::{Value, json};
    use tempfile::TempDir;

    use super::*;
    use crate::compare::fake_server::{FakeServer, echo, json_response, of, sent, server};

    /// [`compare`]: number of requests compared and gaps.
    fn compared(
        golden_dir: &Path,
        requests: &[&str],
        java: &Server,
        rust: &Server,
        mode: Mode,
    ) -> (usize, Vec<String>) {
        let found = compare(golden_dir, requests, java, rust, mode);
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

    #[test]
    fn servers_answering_alike_have_no_gap_and_only_the_reads_are_sent() {
        let dir = goldens(&[
            ("a", "GET", "/api/a", json!({ "q": "x y" })),
            ("write", "POST", "/api/rescan", json!({})),
            ("b", "GET", "/api/b", json!({})),
        ]);
        let java = server(r"C:\java", echo);
        let rust = server(r"C:\rust", echo);
        assert_eq!(
            compared(
                dir.path(),
                &["a", "write", "b"],
                &of(&java),
                &of(&rust),
                Mode::Reads
            ),
            (2, Vec::<String>::new())
        );
        for fake in [java, rust] {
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

    #[test]
    fn the_values_of_the_time_and_the_saves_folders_are_normalised() {
        fn java(_: &str) -> Vec<u8> {
            json_response(200, &json!({ "durationMs": 12, "dir": r"C:\java\Archive" }))
        }
        fn rust(_: &str) -> Vec<u8> {
            json_response(200, &json!({ "durationMs": 7, "dir": r"C:\rust\Archive" }))
        }
        let dir = goldens(&[("a", "GET", "/api/a", json!({}))]);
        let (java, rust) = (server(r"C:\java", java), server(r"C:\rust", rust));
        assert_eq!(
            compared(dir.path(), &["a"], &of(&java), &of(&rust), Mode::Reads),
            (1, Vec::<String>::new())
        );
    }

    #[test]
    fn the_time_of_the_next_scan_is_normalised_unless_no_scan_is_planned() {
        fn java(target: &str) -> Vec<u8> {
            let next = if target == "/api/none" {
                0
            } else {
                1796857100280_u64
            };
            json_response(200, &json!({ "nextScanAt": next }))
        }
        fn rust(_: &str) -> Vec<u8> {
            json_response(200, &json!({ "nextScanAt": 1796857218748_u64 }))
        }
        let dir = goldens(&[
            ("planned", "GET", "/api/planned", json!({})),
            ("none", "GET", "/api/none", json!({})),
        ]);
        let (java, rust) = (server(r"C:\java", java), server(r"C:\rust", rust));
        assert_eq!(
            compared(
                dir.path(),
                &["planned", "none"],
                &of(&java),
                &of(&rust),
                Mode::Reads
            ),
            (
                2,
                vec!["GET /api/none: body at /nextScanAt: java 0, rust \"<TIMESTAMP>\"".to_owned()]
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

    #[test]
    fn the_backup_folder_of_each_server_is_normalised() {
        let dir = goldens(&[
            ("backup", "GET", "/api/backup", json!({})),
            ("runs", "GET", "/api/backup/runs", json!({})),
        ]);
        let java = with_backup(r"C:\java", r"C:\java-backups");
        let rust = with_backup(r"C:\rust", r"D:\rust\backups");
        assert_eq!(
            compared(
                dir.path(),
                &["backup", "runs"],
                &of(&java),
                &of(&rust),
                Mode::Reads
            ),
            (2, Vec::<String>::new())
        );
    }

    #[test]
    fn a_backup_folder_not_set_replaces_nothing() {
        let dir = goldens(&[("runs", "GET", "/api/backup/runs", json!({}))]);
        let java = with_backup(r"C:\java", "");
        let rust = with_backup(r"C:\rust", r"D:\rust\backups");
        assert_eq!(
            compared(dir.path(), &["runs"], &of(&java), &of(&rust), Mode::Reads),
            (
                1,
                vec![
                    r#"GET /api/backup/runs: body at /items/0/targetDir: java "\\20261209", rust "<BACKUP_DIR>\\20261209""#
                        .to_owned()
                ]
            )
        );
    }

    #[test]
    fn each_request_answered_differently_is_reported_with_its_first_gap() {
        fn rust(target: &str) -> Vec<u8> {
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
        let (java, rust) = (server(r"C:\java", echo), server(r"C:\rust", rust));
        assert_eq!(
            compared(
                dir.path(),
                &["status", "type", "same", "body", "text"],
                &of(&java),
                &of(&rust),
                Mode::Reads
            ),
            (
                5,
                vec![
                    "GET /api/status: status: java 200, rust 500".to_owned(),
                    "GET /api/type: Content-Type: java application/json, rust none".to_owned(),
                    "GET /api/body: body at /target: java \"/api/body\", rust \"other\"".to_owned(),
                    "GET /api/text: body at the root: java {\"target\":\"/api/text\"}, rust \"oops\""
                        .to_owned(),
                ]
            )
        );
    }

    #[test]
    fn a_request_that_a_server_does_not_answer_is_reported() {
        fn java(target: &str) -> Vec<u8> {
            match target {
                "/api/b" => b"garbage".to_vec(),
                _ => echo(target),
            }
        }
        fn rust(target: &str) -> Vec<u8> {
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
        let (java, rust) = (server(r"C:\java", java), server(r"C:\rust", rust));
        assert_eq!(
            compared(
                dir.path(),
                &["a", "b", "c"],
                &of(&java),
                &of(&rust),
                Mode::Reads
            ),
            (
                3,
                vec![
                    format!(
                        "GET /api/a: rust: {}: malformed HTTP response",
                        rust.authority
                    ),
                    format!(
                        "GET /api/b: java: {}: malformed HTTP response",
                        java.authority
                    )
                ]
            )
        );
    }

    #[test]
    fn without_the_saves_folder_of_a_server_nothing_is_compared() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let stopped = Server {
            authority: listener.local_addr().unwrap().to_string(),
        };
        drop(listener);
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
        assert_eq!(gaps[0], "java: GET /api/settings: no savesDir");
        let refused = format!("rust: GET /api/settings: {}: ", stopped.authority);
        assert!(gaps[1].starts_with(&refused), "{gaps:?}");
        assert_eq!(without_folder.requests().len(), 1);
    }

    #[test]
    fn a_golden_file_without_request_is_reported_and_the_others_compared() {
        let dir = goldens(&[("a", "GET", "/api/a", json!({}))]);
        std::fs::write(dir.path().join("broken.json"), "{}").unwrap();
        let (java, rust) = (server(r"C:\java", echo), server(r"C:\rust", echo));
        let (count, gaps) = compared(
            dir.path(),
            &["missing", "broken", "a"],
            &of(&java),
            &of(&rust),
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

    #[test]
    fn the_reads_of_the_golden_files_of_the_api_are_all_compared() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../testdata/golden/api/en");
        let (java, rust) = (server(r"C:\java", echo), server(r"C:\rust", echo));
        let (count, gaps) = compared(
            &dir,
            &d2r_replay::API_REQUESTS,
            &of(&java),
            &of(&rust),
            Mode::Reads,
        );
        assert_eq!((count, gaps), (72, Vec::<String>::new()));
        let first = format!("GET /api/status HTTP/1.0\r\nHost: {}\r\n", rust.authority);
        assert!(rust.requests()[2].starts_with(&first));
        assert_eq!(rust.requests().len(), 74);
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
        let (java, rust) = (server(r"C:\java", echo), server(r"D:\rust", echo));
        assert_eq!(
            compared(
                dir.path(),
                &["a", "put", "delete", "b"],
                &of(&java),
                &of(&rust),
                Mode::Writes
            ),
            (9, Vec::<String>::new())
        );
        for (fake, saves_dir) in [(java, r"C:\\java"), (rust, r"D:\\rust")] {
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

    #[test]
    fn the_gaps_of_the_writes_and_of_the_reads_after_them_are_reported() {
        let written = Arc::new(AtomicBool::new(false));
        let rust = FakeServer::start(move |target| match target {
            "/api/settings" => json_response(200, &json!({ "savesDir": r"C:\rust" })),
            "/api/rescan" => {
                written.store(true, Ordering::SeqCst);
                json_response(500, &json!({}))
            }
            "/api/a" if written.load(Ordering::SeqCst) => {
                json_response(200, &json!({ "target": "?" }))
            }
            _ => echo(target),
        });
        let java = server(r"C:\java", |target| match target {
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
                &of(&java),
                &of(&rust),
                Mode::Writes
            ),
            (
                6,
                vec![
                    "POST /api/rescan: status: java 200, rust 500".to_owned(),
                    "after the writes: GET /api/a: body at /target: java \"/api/a\", rust \"?\""
                        .to_owned(),
                ]
            )
        );
    }

    #[test]
    fn the_writes_are_refused_on_the_saves_of_the_game() {
        let java = server(r"C:\Users\me\Saved Games\Diablo II Resurrected", echo);
        let rust = server("c:/users/me/saved games/diablo ii resurrected/sub", echo);
        let dir = golden_writes(&[("rescan", "POST", "/api/rescan", None)]);
        assert_eq!(
            compared(
                dir.path(),
                &["rescan"],
                &of(&java),
                &of(&rust),
                Mode::Writes
            ),
            (
                0,
                vec![
                    format!(
                        "java: {GAME_SAVES}: {}",
                        r"C:\Users\me\Saved Games\Diablo II Resurrected"
                    ),
                    format!(
                        "rust: {GAME_SAVES}: c:/users/me/saved games/diablo ii resurrected/sub"
                    ),
                ]
            )
        );
        assert_eq!(java.requests().len(), 2);
        assert_eq!(rust.requests().len(), 2);
    }

    #[test]
    fn the_writes_are_refused_when_both_servers_share_their_saves_folder() {
        let java = server(r"C:\Copies\Saves\", echo);
        let rust = server("c:/copies/saves", echo);
        let dir = golden_writes(&[("rescan", "POST", "/api/rescan", None)]);
        assert_eq!(
            compared(
                dir.path(),
                &["rescan"],
                &of(&java),
                &of(&rust),
                Mode::Writes
            ),
            (
                0,
                vec![format!(r"java and rust: {SAME_SAVES}: C:\Copies\Saves\")]
            )
        );
        assert_eq!(java.requests().len(), 2);
        assert_eq!(rust.requests().len(), 2);
    }

    #[test]
    fn the_reads_alone_are_allowed_on_the_saves_of_the_game() {
        let saves = r"C:\Users\me\Saved Games\Diablo II Resurrected";
        let (java, rust) = (server(saves, echo), server(saves, echo));
        let dir = golden_writes(&[("a", "GET", "/api/a", None)]);
        assert_eq!(
            compared(dir.path(), &["a"], &of(&java), &of(&rust), Mode::Reads),
            (1, Vec::<String>::new())
        );
    }

    #[test]
    fn the_golden_files_of_the_api_are_all_compared_with_the_writes() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../testdata/golden/api/en");
        let (java, rust) = (server(r"C:\java", echo), server(r"C:\rust", echo));
        let (count, gaps) = compared(
            &dir,
            &d2r_replay::API_REQUESTS,
            &of(&java),
            &of(&rust),
            Mode::Writes,
        );
        assert_eq!((count, gaps), (171, Vec::<String>::new()));
        let requests = rust.requests();
        assert!(requests[74].starts_with("DELETE /api/characters HTTP/1.0\r\n"));
        assert!(requests[97].starts_with("POST /api/rescan HTTP/1.0\r\n"));
        assert!(requests[98].starts_with("GET /api/characters HTTP/1.0\r\n"));
        assert!(requests[102].starts_with("GET /api/status HTTP/1.0\r\n"));
        assert_eq!(requests.len(), 174);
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

    #[test]
    fn the_command_says_when_the_responses_are_alike() {
        let (java, rust) = (server(r"C:\java", echo), server(r"C:\rust", echo));
        assert_eq!(
            xtask(&["compare", "--java", &url(&java), "--rust", &url(&rust)]),
            (0, "SAME RESPONSES (96 requests)\n".to_owned())
        );
    }

    #[test]
    fn the_command_sends_the_writes_then_the_reads_again_when_asked() {
        let (java, rust) = (server(r"C:\java", echo), server(r"C:\rust", echo));
        assert_eq!(
            xtask(&[
                "compare",
                "--java",
                &url(&java),
                "--rust",
                &url(&rust),
                "--writes"
            ]),
            (
                0,
                "POST /api/characters/move skipped: no active character in both copies\n\
                 PUT /api/settings skipped: muleRegex missing from the settings\n\
                 POST /api/backup/run skipped: the backup folder is not set on both servers\n\
                 SAME RESPONSES (195 requests)\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn the_help_of_the_command_warns_that_the_writes_need_copies() {
        let (code, text) = xtask(&["compare", "--help"]);
        assert_eq!(code, 0);
        assert!(
            text.contains(
                "      --writes      Also send the writes of the golden files, then the reads \
                 again. They change the saves, the settings and the backups of the servers: \
                 start both on disposable COPIES of the saves only\n"
            ),
            "{text}"
        );
    }

    #[test]
    fn the_command_prints_each_gap_then_their_count() {
        fn rust(target: &str) -> Vec<u8> {
            match target {
                "/api/status" => json_response(500, &json!({ "target": target })),
                _ => echo(target),
            }
        }
        let (java, rust) = (server(r"C:\java", echo), server(r"C:\rust", rust));
        assert_eq!(
            xtask(&["compare", "--java", &url(&java), "--rust", &url(&rust)]),
            (
                1,
                "GET /api/status: status: java 200, rust 500\n1 gap(s)\n".to_owned()
            )
        );
    }

    #[test]
    fn the_command_refuses_the_port_of_the_installed_application() {
        let (code, text) = xtask(&[
            "compare",
            "--java",
            "http://127.0.0.1:8080",
            "--rust",
            "http://127.0.0.1:18192",
        ]);
        assert_eq!(code, 2);
        assert!(
            text.starts_with(
                "error: invalid value 'http://127.0.0.1:8080' for '--java <URL>': port 8080 is \
                 the installed application's"
            ),
            "{text}"
        );
    }

    #[test]
    fn the_command_needs_both_servers() {
        let (code, text) = xtask(&["compare", "--java", "http://127.0.0.1:18191"]);
        assert_eq!(code, 2);
        assert!(
            text.ends_with(
                "\n\nUsage: cargo xtask compare --java <URL> --rust <URL>\n\n\
                 For more information, try '--help'.\n"
            ),
            "{text}"
        );
    }
}
