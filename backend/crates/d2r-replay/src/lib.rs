//! Test bench of the API golden files (`backend/testdata/golden/api/<language>/`): each exchange
//! is replayed against an axum router, without network, in the order they were recorded in,
//! and its response compared with the file after the normalisations of
//! [`normalise`]; it is also checked against the OpenAPI contract. In update mode
//! ([`Replay::update`]), the file is rewritten with the exchange produced instead.
//!
//! The reading of the golden requests, their bodies and the normalisation are public too:
//! `cargo xtask compare` uses them on two running servers.

use std::collections::BTreeSet;
use std::fmt;
use std::path::Path;

use axum::Router;
use axum::body::{Body, Bytes, to_bytes};
use axum::http::Request;
use axum::http::header::CONTENT_TYPE;
use d2r_http::contract::Contract;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use tower::ServiceExt;

mod index;

pub use index::API_REQUESTS;

/// Stands for the missing line of the shorter text.
const END_OF_FILE: &str = "<end of file>";

/// Media type of the request bodies.
const JSON: &str = "application/json";

/// Marker of the saves folder in the golden files.
const SAVES_DIR: &str = "<SAVES_DIR>";

/// Marker of the backup folder (the copies folder) in the golden files.
const BACKUP_DIR: &str = "<BACKUP_DIR>";

/// Fields whose value depends on the time or the machine, and their marker in the golden files.
const MARKERS: [(&str, &str); 6] = [
    ("scannedAt", "<TIMESTAMP>"),
    ("startedAt", "<TIMESTAMP>"),
    ("timestamp", "<TIMESTAMP>"),
    ("durationMs", "<DURATION>"),
    ("revision", "<REVISION>"),
    ("fingerprint", "<REVISION>"),
];

/// Fields of [`MARKERS`] that hold a date of the API, only normalised in its format.
const DATES: [&str; 2] = ["startedAt", "timestamp"];

/// Format of a date of the API, RFC 3339 in UTC with milliseconds: `0` stands for a digit.
const DATE_FORMAT: &[u8] = b"0000-00-00T00:00:00.000Z";

/// Whether `text` is a date of the API (`2026-01-01T10:15:30.120Z`).
fn is_api_date(text: &str) -> bool {
    text.len() == DATE_FORMAT.len()
        && text.bytes().zip(DATE_FORMAT).all(|(byte, &expected)| {
            if expected == b'0' {
                byte.is_ascii_digit()
            } else {
                byte == expected
            }
        })
}

/// Field of the folder or file a restore or a deletion set aside, its full path in the data
/// folder: `<data folder>\set-aside\<YYYYMMDD>\<name>-<HHMMSS>`, day and time of the write.
const SET_ASIDE: &str = "setAside";

/// Field of the file of the dated collection a restore of the collection set aside, of the
/// same format as [`SET_ASIDE`].
const DATED_SET_ASIDE: &str = "datedSetAside";

/// Highest number a file set aside takes when its name is already taken in the same second
/// (`-2` to `-100`, before the extension).
const LAST_SET_ASIDE_NUMBER: u8 = 100;

/// Folder of the data folder holding the set-aside versions, between its separators.
const SET_ASIDE_DIR: &str = "\\set-aside\\";

/// `text`, a set-aside folder (`C:\data\set-aside\20261216\Eikar-143012`) or file
/// (`C:\data\set-aside\20261216\dated-collection-ROTW-143012.json`), its data folder, day and
/// time replaced by `<DATA_DIR>`, `<DAY>` and `<TIME>`, the extension of a file kept; none if it
/// does not have this format.
///
/// The number of a file whose name was taken in the same second
/// (`dated-collection-ROTW-143012-2.json`) goes into `<TIME>`: it only exists because of the
/// time of the write, so two servers can differ on it.
fn set_aside_marked(text: &str) -> Option<String> {
    let (_, rest) = text.rsplit_once(SET_ASIDE_DIR)?;
    let (day, folder) = rest.split_once('\\')?;
    let (name, time) = folder.rsplit_once('-')?;
    let (time, extension) = match time.split_once('.') {
        Some((time, extension)) => (time, format!(".{extension}")),
        None => (time, String::new()),
    };
    let (name, time) = match name.rsplit_once('-') {
        Some((stem, seconds)) if !extension.is_empty() && is_set_aside_number(time) => {
            (stem, seconds)
        }
        _ => (name, time),
    };
    let digits =
        |text: &str, count| text.len() == count && text.bytes().all(|b| b.is_ascii_digit());
    let alphanumeric = extension.bytes().skip(1).all(|b| b.is_ascii_alphanumeric());
    (digits(day, 8) && digits(time, 6) && !name.contains('\\') && extension != "." && alphanumeric)
        .then(|| format!("<DATA_DIR>{SET_ASIDE_DIR}<DAY>\\{name}-<TIME>{extension}"))
}

/// Whether `text` is the number of a file set aside in the same second as another: `2` to
/// [`LAST_SET_ASIDE_NUMBER`], written without a sign nor a leading zero.
fn is_set_aside_number(text: &str) -> bool {
    text.parse::<u8>().is_ok_and(|number| {
        (2..=LAST_SET_ASIDE_NUMBER).contains(&number) && number.to_string() == text
    })
}

/// `version` of the application in the golden files, as recorded by a development build.
const RECORDED_VERSION: &str = "dev";

/// `build` of the scans in the golden files, as recorded by a development build.
const RECORDED_BUILD: &str = "1-dev";

/// What the replay needs besides the router.
pub struct Replay<'a> {
    /// Folder of the golden files of a language (`backend/testdata/golden/api/en`).
    pub golden_dir: &'a Path,
    /// Names of the exchanges (file names without `.json`), in the order they are sent.
    pub requests: &'a [&'a str],
    /// Saves folder of the application, as it serves it.
    pub saves_dir: &'a str,
    /// Backup folder (copies folder) of the application, as it serves it, if any.
    pub backup_dir: Option<&'a str>,
    /// Version of the application (`1.2.0`), recorded `dev`; the `build` of its scans
    /// (`1-<version>`) is recorded `1-dev`.
    pub version: &'a str,
    /// The API contract.
    pub contract: &'a Contract,
    /// Rewrites each golden file that differs with the exchange produced, instead of reporting
    /// the difference.
    pub update: bool,
}

/// An exchange that differs from its golden file.
#[derive(Debug, PartialEq)]
pub enum Failure {
    /// No golden file for this request of the index: nothing was sent.
    Missing { name: String },
    /// A golden file whose name is not in the index.
    Stale { name: String },
    /// The golden file is not an exchange.
    Unreadable { name: String, reason: String },
    /// The body of the response is not JSON.
    NotJson {
        name: String,
        status: u16,
        body: String,
    },
    /// The exchange, as served, deviates from the API contract.
    Contract { name: String, errors: Vec<String> },
    /// The response differs from the file from `line` (numbered from 1).
    Different {
        name: String,
        line: usize,
        expected: String,
        actual: String,
    },
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failure::Missing { name } => write!(f, "{name}: no golden file for this request"),
            Failure::Stale { name } => {
                write!(f, "{name}.json: golden file without request in the index")
            }
            Failure::Unreadable { name, reason } => {
                write!(f, "{name}.json: not a golden exchange: {reason}")
            }
            Failure::NotJson { name, status, body } => {
                write!(f, "{name}: HTTP status {status}, body not JSON: {body}")
            }
            Failure::Contract { name, errors } => {
                write!(
                    f,
                    "{name}: outside the contract:\n  {}",
                    errors.join("\n  ")
                )
            }
            Failure::Different {
                name,
                line,
                expected,
                actual,
            } => write!(
                f,
                "{name}.json, line {line}:\n  expected: {expected}\n  actual:   {actual}"
            ),
        }
    }
}

/// Replays the exchanges of `replay.requests` against `router`, in order and on the same
/// application (a write changes what the next requests see), and returns how they differ from
/// their golden files: empty if they all match. A golden file absent from the index is reported
/// too.
pub async fn replay(router: Router, replay: &Replay<'_>) -> Vec<Failure> {
    let recorded = golden_files(replay.golden_dir);
    let mut failures: Vec<Failure> = recorded
        .iter()
        .filter(|name| !replay.requests.contains(&name.as_str()))
        .map(|name| Failure::Stale { name: name.clone() })
        .collect();
    for name in replay.requests {
        let name = (*name).to_owned();
        if recorded.contains(&name) {
            failures.extend(exchange(router.clone(), name, replay).await);
        } else {
            failures.push(Failure::Missing { name });
        }
    }
    failures
}

/// Replays the exchange of the golden file `name` and returns how it differs from it.
async fn exchange(router: Router, name: String, replay: &Replay<'_>) -> Vec<Failure> {
    let path = replay.golden_dir.join(format!("{name}.json"));
    let expected = std::fs::read_to_string(&path).expect("a readable golden file");
    let (request, sent) = match read_request(&expected) {
        Ok(read) => read,
        Err(reason) => return vec![Failure::Unreadable { name, reason }],
    };
    let served = send(router, &sent, replay).await;
    // an answer without body (`204 No Content`) is recorded `null`
    let body = if served.body.is_empty() {
        Ok(Value::Null)
    } else {
        serde_json::from_slice::<Value>(&served.body)
    };
    let Ok(body) = body else {
        let body = String::from_utf8_lossy(&served.body).into_owned();
        let status = served.status;
        return vec![Failure::NotJson { name, status, body }];
    };
    // checked as served: a marker would hide the type of its value
    let errors = replay
        .contract
        .check(&envelope(&request, &served, body.clone()))
        .unwrap_or_else(|error| vec![error.to_string()]);
    let actual = envelope(
        &request,
        &served,
        normalise(
            body,
            replay.saves_dir,
            replay.backup_dir,
            Some(replay.version),
        ),
    );
    let actual = serde_json::to_string_pretty(&actual).expect("a JSON value") + "\n";
    let mut failures: Vec<Failure> = if replay.update {
        std::fs::write(&path, &actual).expect("a writable golden file");
        Vec::new()
    } else {
        first_difference(&name, &expected, &actual)
            .into_iter()
            .collect()
    };
    if !errors.is_empty() {
        failures.push(Failure::Contract { name, errors });
    }
    failures
}

/// A response of the router.
struct Served {
    status: u16,
    /// `Content-Type` header, if any.
    content_type: Option<String>,
    body: Bytes,
}

/// Names (without `.json`) of the golden files of `folder`, sorted.
fn golden_files(folder: &Path) -> BTreeSet<String> {
    std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .filter_map(|path| {
            let name = path.file_name()?.to_string_lossy().into_owned();
            name.strip_suffix(".json").map(str::to_owned)
        })
        .collect()
}

/// The request of a golden file.
#[derive(Debug, Deserialize, PartialEq)]
pub struct GoldenRequest {
    pub method: String,
    pub path: String,
    /// Query parameters, in their order: text only.
    pub params: Map<String, Value>,
    /// JSON text sent, or `None`.
    pub body: Option<String>,
}

/// The request of the golden file `text`, or why it is not an exchange.
pub fn golden_request(text: &str) -> Result<GoldenRequest, String> {
    read_request(text).map(|(_, request)| request)
}

/// The envelope of a golden file, for its request.
#[derive(Deserialize)]
struct GoldenExchange {
    request: GoldenRequest,
}

/// The request of the golden file `text`, as written and as read, or why it is not an exchange.
fn read_request(text: &str) -> Result<(Value, GoldenRequest), String> {
    let mut golden: Value = serde_json::from_str(text).map_err(|error| error.to_string())?;
    let exchange = GoldenExchange::deserialize(&golden).map_err(|error| error.to_string())?;
    let request = exchange.request;
    if let Some((name, _)) = request.params.iter().find(|(_, value)| !value.is_string()) {
        return Err(format!("parameter {name} is not text"));
    }
    Ok((golden["request"].take(), request))
}

/// Sends `request` to `router`.
async fn send(router: Router, request: &GoldenRequest, replay: &Replay<'_>) -> Served {
    let sent = Request::builder()
        .method(request.method.as_str())
        .uri(uri(request));
    let sent = match request_body(
        request,
        replay.saves_dir,
        replay.backup_dir.unwrap_or_default(),
    ) {
        Some(body) => sent.header(CONTENT_TYPE, JSON).body(Body::from(body)),
        None => sent.body(Body::empty()),
    }
    .expect("a request of a golden file");
    let Ok(response) = router.oneshot(sent).await;
    let status = response.status().as_u16();
    let content_type = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("the body of a response");
    Served {
        status,
        content_type,
        body,
    }
}

/// The exchange of `request` answered by `served` with `body`, in the shape of the golden
/// files.
fn envelope(request: &Value, served: &Served, body: Value) -> Value {
    json!({
        "request": request,
        "response": { "status": served.status, "contentType": served.content_type, "body": body }
    })
}

/// `value` made independent of the time and the machine: the value of a
/// field of [`MARKERS`] replaced by its marker (a date of [`DATES`] only in the format of the
/// API, `2026-01-01T10:15:30.120Z`: another value is kept, so that it differs from the golden
/// file), the backup folder `backup_dir`, if given, then `saves_dir` by their markers in the
/// strings (the backup folder first, so that one named after the saves folder,
/// `<saves>-copies`, is still recognised) and, if the `version` of the application is given, a
/// `version` field equal to it and a `build` field of this version (`1-<version>`) by the
/// recorded ones; the data folder, day and time of a `setAside` folder
/// (`C:\data\set-aside\20261216\Eikar-143012`) by `<DATA_DIR>`, `<DAY>` and `<TIME>`.
pub fn normalise(
    value: Value,
    saves_dir: &str,
    backup_dir: Option<&str>,
    version: Option<&str>,
) -> Value {
    let build = version.map(|version| format!("1-{version}"));
    let environment = Environment {
        saves_dir,
        backup_dir,
        version,
        build: build.as_deref(),
    };
    environment.normalise(None, value)
}

/// What [`normalise`] replaces besides the fields of [`MARKERS`].
struct Environment<'a> {
    saves_dir: &'a str,
    backup_dir: Option<&'a str>,
    version: Option<&'a str>,
    build: Option<&'a str>,
}

impl Environment<'_> {
    /// [`normalise`] of `value`, held by the field `key` (`None` at the top or in an array).
    fn normalise(&self, key: Option<&str>, value: Value) -> Value {
        if let Some((field, marker)) = MARKERS.iter().find(|(field, _)| Some(*field) == key) {
            // a date out of the format of the API is left as served, so that it differs
            let unformatted = DATES.contains(field) && !value.as_str().is_some_and(is_api_date);
            if !unformatted {
                return Value::from(*marker);
            }
        }
        match value {
            Value::String(text)
                if key == Some("version") && Some(text.as_str()) == self.version =>
            {
                Value::from(RECORDED_VERSION)
            }
            Value::String(text) if key == Some("build") && Some(text.as_str()) == self.build => {
                Value::from(RECORDED_BUILD)
            }
            Value::String(text) if matches!(key, Some(SET_ASIDE | DATED_SET_ASIDE)) => {
                Value::from(set_aside_marked(&text).unwrap_or(text))
            }
            Value::String(text) => Value::from(self.folders(text)),
            Value::Array(elements) => elements
                .into_iter()
                .map(|element| self.normalise(None, element))
                .collect(),
            Value::Object(members) => members
                .into_iter()
                .map(|(name, member)| {
                    let member = self.normalise(Some(&name), member);
                    (name, member)
                })
                .collect(),
            other => other,
        }
    }

    /// `text`, the backup folder then the saves folder replaced by their markers.
    fn folders(&self, text: String) -> String {
        let text = match self.backup_dir {
            Some(backup_dir) => text.replace(backup_dir, BACKUP_DIR),
            None => text,
        };
        text.replace(self.saves_dir, SAVES_DIR)
    }
}

/// The JSON body to send for `request`, if any, its saves folder marker replaced by `saves_dir`
/// and its backup folder marker by `backup_dir` (empty if the application has none).
pub fn request_body(request: &GoldenRequest, saves_dir: &str, backup_dir: &str) -> Option<String> {
    request.body.as_ref().map(|body| {
        body.replace(SAVES_DIR, &json_text(saves_dir))
            .replace(BACKUP_DIR, &json_text(backup_dir))
    })
}

/// `text` as written inside a JSON string, without the quotes.
fn json_text(text: &str) -> String {
    let quoted = Value::from(text).to_string();
    quoted[1..quoted.len() - 1].to_owned()
}

/// Path and query string of `request`: its parameters percent-encoded in UTF-8, a space as
/// `%20`, in their order.
pub fn uri(request: &GoldenRequest) -> String {
    if request.params.is_empty() {
        return request.path.clone();
    }
    let query: Vec<String> = request
        .params
        .iter()
        .map(|(name, value)| {
            // text only (`read_request`)
            let value = value.as_str().unwrap_or_default();
            format!("{}={}", encode(name), encode(value))
        })
        .collect();
    format!("{}?{}", request.path, query.join("&"))
}

/// `text` percent-encoded in UTF-8 as a form value, a space as `%20`.
fn encode(text: &str) -> String {
    form_urlencoded::byte_serialize(text.as_bytes())
        .collect::<String>()
        .replace('+', "%20")
}

/// The first line where `actual` differs from `expected`, or `None` if they are equal.
fn first_difference(name: &str, expected: &str, actual: &str) -> Option<Failure> {
    let mut expected_lines = expected.split('\n');
    let mut actual_lines = actual.split('\n');
    let mut line = 1;
    loop {
        match (expected_lines.next(), actual_lines.next()) {
            (Some(e), Some(a)) if e == a => line += 1,
            (None, None) => return None,
            (e, a) => {
                return Some(Failure::Different {
                    name: name.to_owned(),
                    line,
                    expected: e.unwrap_or(END_OF_FILE).to_owned(),
                    actual: a.unwrap_or(END_OF_FILE).to_owned(),
                });
            }
        }
    }
}

#[cfg(test)]
mod tests;
