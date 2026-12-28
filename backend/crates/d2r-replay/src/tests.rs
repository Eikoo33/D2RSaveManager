//! The bench replays golden files written by each test in a temporary folder against small
//! hand-written routers, and checks them against a small contract.

use std::path::Path;

use axum::Router;
use axum::body::Body;
use axum::http::header::CONTENT_TYPE;
use axum::response::Response;
use d2r_http::contract::Contract;
use d2r_test_tag::tag;
use serde_json::{Value, json};
use tempfile::TempDir;

use super::{Failure, Replay, golden_request, normalise, replay, request_body, uri};

/// A small contract: `/api/value` answers a JSON object, whose `scannedAt` is an integer.
const YAML: &str = r#"
openapi: 3.1.0
servers:
  - url: /api
paths:
  /value:
    get:
      parameters:
        - { name: q, in: query, schema: { type: string } }
        - { name: folder, in: query, schema: { type: string } }
      responses:
        '200': { $ref: '#/components/responses/Ok' }
        '404': { $ref: '#/components/responses/Ok' }
    put:
      requestBody: { content: { application/json: { schema: true } } }
      responses: { '200': { $ref: '#/components/responses/Ok' } }
    post:
      responses: { '200': { $ref: '#/components/responses/Ok' } }
    delete:
      responses: { '200': { $ref: '#/components/responses/Ok' } }
  /empty:
    post:
      responses: { '204': { description: no body } }
components:
  responses:
    Ok:
      description: an object
      content:
        application/json:
          schema: { type: object, properties: { scannedAt: { type: integer } } }
    UnknownRoute:
      description: unknown route
      content:
        application/json:
          schema: true
    MethodNotAllowed:
      description: method not allowed
      content:
        application/json:
          schema: true
"#;

const SAVES_DIR: &str = r"C:\Users\player\saves";
const BACKUP_DIR: &str = r"C:\Users\player\copies";
const VERSION: &str = "0.17.0";

/// A router that answers every request with `status`, `content_type` and `body`.
fn serving(status: u16, content_type: Option<&'static str>, body: &'static str) -> Router {
    Router::new().fallback(move || async move {
        let mut response = Response::builder().status(status);
        if let Some(content_type) = content_type {
            response = response.header(CONTENT_TYPE, content_type);
        }
        response.body(Body::from(body)).unwrap()
    })
}

/// Text of a golden file, as it is written.
fn golden(request: Value, status: u16, body: Value) -> String {
    let exchange = json!({
        "request": request,
        "response": { "status": status, "contentType": "application/json", "body": body }
    });
    serde_json::to_string_pretty(&exchange).unwrap() + "\n"
}

/// `GET path`, without parameters nor body.
fn get(path: &str) -> Value {
    json!({ "method": "GET", "path": path, "params": {}, "body": null })
}

/// A folder of golden files.
struct Goldens(TempDir);

impl Goldens {
    fn new(files: &[(&str, &str)]) -> Self {
        let dir = TempDir::new().unwrap();
        for (name, text) in files {
            std::fs::write(dir.path().join(format!("{name}.json")), text).unwrap();
        }
        Goldens(dir)
    }

    fn path(&self) -> &Path {
        self.0.path()
    }
}

/// The failures of the replay of `requests` from `goldens` against `router`, on the contract
/// `yaml`.
async fn run_on(yaml: &str, router: Router, goldens: &Goldens, requests: &[&str]) -> Vec<Failure> {
    run_with(yaml, router, goldens, requests, false).await
}

/// [`run_on`], the golden files rewritten if `update`.
async fn run_with(
    yaml: &str,
    router: Router,
    goldens: &Goldens,
    requests: &[&str],
    update: bool,
) -> Vec<Failure> {
    let contract = Contract::parse(yaml).unwrap();
    let setup = Replay {
        golden_dir: goldens.path(),
        requests,
        saves_dir: SAVES_DIR,
        backup_dir: Some(BACKUP_DIR),
        version: VERSION,
        contract: &contract,
        update,
    };
    replay(router, &setup).await
}

async fn run(router: Router, goldens: &Goldens, requests: &[&str]) -> Vec<Failure> {
    run_on(YAML, router, goldens, requests).await
}

/// [`run`], the golden files rewritten with the exchanges produced.
async fn run_updating(router: Router, goldens: &Goldens, requests: &[&str]) -> Vec<Failure> {
    run_with(YAML, router, goldens, requests, true).await
}

#[tag(unit)]
#[tokio::test]
async fn in_update_mode_a_different_golden_file_is_rewritten_as_produced() {
    let goldens = Goldens::new(&[(
        "value",
        &golden(get("/api/value"), 200, json!({ "a": 1, "b": 2 })),
    )]);
    let router = serving(
        200,
        Some("application/json"),
        r#"{"b":3,"scannedAt":42,"path":"C:\\Users\\player\\saves\\x"}"#,
    );
    assert_eq!(run_updating(router, &goldens, &["value"]).await, []);
    let written = std::fs::read_to_string(goldens.path().join("value.json")).unwrap();
    let expected = golden(
        get("/api/value"),
        200,
        json!({ "b": 3, "scannedAt": "<TIMESTAMP>", "path": "<SAVES_DIR>\\x" }),
    );
    assert_eq!(written, expected);
}

#[tag(unit)]
#[tokio::test]
async fn in_update_mode_a_golden_file_holding_only_its_request_gets_its_response() {
    let request = serde_json::to_string_pretty(&json!({ "request": get("/api/value") })).unwrap();
    let goldens = Goldens::new(&[("value", &request)]);
    let router = serving(200, Some("application/json"), r#"{"a":1}"#);
    assert_eq!(run_updating(router, &goldens, &["value"]).await, []);
    let written = std::fs::read_to_string(goldens.path().join("value.json")).unwrap();
    assert_eq!(written, golden(get("/api/value"), 200, json!({ "a": 1 })));
}

#[tag(unit)]
#[tokio::test]
async fn in_update_mode_a_response_outside_the_contract_is_still_reported() {
    let goldens = Goldens::new(&[("value", &golden(get("/api/value"), 200, json!({})))]);
    let router = serving(
        200,
        Some("application/json"),
        r#"{"scannedAt":"yesterday"}"#,
    );
    assert_eq!(
        run_updating(router, &goldens, &["value"]).await,
        [Failure::Contract {
            name: "value".to_owned(),
            errors: vec!["/scannedAt: string instead of integer".to_owned()],
        }]
    );
}

#[tag(unit)]
#[tokio::test]
async fn a_different_body_is_reported_at_its_first_different_line() {
    let goldens = Goldens::new(&[(
        "value",
        &golden(get("/api/value"), 200, json!({ "a": 1, "b": 2 })),
    )]);
    let router = serving(200, Some("application/json"), r#"{"a":1,"b":3}"#);
    assert_eq!(
        run(router, &goldens, &["value"]).await,
        [Failure::Different {
            name: "value".to_owned(),
            line: 13,
            expected: r#"      "b": 2"#.to_owned(),
            actual: r#"      "b": 3"#.to_owned(),
        }]
    );
}

#[tag(unit)]
#[tokio::test]
async fn an_exchange_served_as_recorded_passes() {
    let goldens = Goldens::new(&[("value", &golden(get("/api/value"), 200, json!({ "a": 1 })))]);
    let router = serving(200, Some("application/json"), r#"{"a":1}"#);
    assert_eq!(run(router, &goldens, &["value"]).await, []);
}

#[tag(unit)]
#[tokio::test]
async fn a_golden_file_longer_than_the_exchange_is_reported_at_its_end() {
    let text = golden(get("/api/value"), 200, json!({ "a": 1 })) + "\n";
    let goldens = Goldens::new(&[("value", &text)]);
    let router = serving(200, Some("application/json"), r#"{"a":1}"#);
    assert_eq!(
        run(router, &goldens, &["value"]).await,
        [Failure::Different {
            name: "value".to_owned(),
            line: 17,
            expected: String::new(),
            actual: "<end of file>".to_owned(),
        }]
    );
}

#[tag(unit)]
#[tokio::test]
async fn a_golden_file_without_final_line_feed_is_reported_at_its_end() {
    let text = golden(get("/api/value"), 200, json!({ "a": 1 }));
    let goldens = Goldens::new(&[("value", text.trim_end())]);
    let router = serving(200, Some("application/json"), r#"{"a":1}"#);
    assert_eq!(
        run(router, &goldens, &["value"]).await,
        [Failure::Different {
            name: "value".to_owned(),
            line: 16,
            expected: "<end of file>".to_owned(),
            actual: String::new(),
        }]
    );
}

/// A router that answers every request with its query string: `{ "query": <query> }`.
fn echoing_query() -> Router {
    Router::new().fallback(|uri: axum::http::Uri| async move {
        let body = json!({ "query": uri.query() }).to_string();
        Response::builder()
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body))
            .unwrap()
    })
}

#[tag(unit)]
#[tokio::test]
async fn the_parameters_are_sent_percent_encoded_in_their_order() {
    let request = json!({
        "method": "GET",
        "path": "/api/value",
        "params": { "q": "\"a b\"/É|+*-._~", "folder": "" },
        "body": null
    });
    let query = "q=%22a%20b%22%2F%C3%89%7C%2B*-._%7E&folder=";
    let goldens = Goldens::new(&[("value", &golden(request, 200, json!({ "query": query })))]);
    assert_eq!(run(echoing_query(), &goldens, &["value"]).await, []);
}

#[tag(unit)]
#[tokio::test]
async fn without_parameters_no_query_is_sent() {
    let goldens = Goldens::new(&[(
        "value",
        &golden(get("/api/value"), 200, json!({ "query": null })),
    )]);
    assert_eq!(run(echoing_query(), &goldens, &["value"]).await, []);
}

/// A router that answers every request with its method, Content-Type and body:
/// `{ "method": …, "contentType": …, "body": … }`.
fn echoing_body() -> Router {
    Router::new().fallback(|request: axum::extract::Request| async move {
        let method = request.method().to_string();
        let content_type = request
            .headers()
            .get(CONTENT_TYPE)
            .map(|value| value.to_str().unwrap().to_owned());
        let bytes = axum::body::to_bytes(request.into_body(), usize::MAX)
            .await
            .unwrap();
        let body = String::from_utf8(bytes.to_vec()).unwrap();
        let text = json!({ "method": method, "contentType": content_type, "body": body });
        Response::builder()
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(text.to_string()))
            .unwrap()
    })
}

/// `method path` with the JSON text `body`.
fn send(method: &str, path: &str, body: &str) -> Value {
    json!({ "method": method, "path": path, "params": {}, "body": body })
}

#[tag(unit)]
#[tokio::test]
async fn a_body_is_sent_as_json_the_saves_folder_in_place_of_its_marker() {
    let request = send("PUT", "/api/value", r#"{"dir":"<SAVES_DIR>/copies"}"#);
    let expected = json!({
        "method": "PUT",
        "contentType": "application/json",
        "body": r#"{"dir":"C:\\Users\\player\\saves/copies"}"#
    });
    let goldens = Goldens::new(&[("value", &golden(request, 200, expected))]);
    assert_eq!(run(echoing_body(), &goldens, &["value"]).await, []);
}

#[tag(unit)]
#[tokio::test]
async fn a_body_is_sent_with_the_backup_folder_in_place_of_its_marker() {
    let request = send("PUT", "/api/value", r#"{"dir":"<BACKUP_DIR>"}"#);
    let expected = json!({
        "method": "PUT",
        "contentType": "application/json",
        "body": r#"{"dir":"C:\\Users\\player\\copies"}"#
    });
    let goldens = Goldens::new(&[("value", &golden(request, 200, expected))]);
    assert_eq!(run(echoing_body(), &goldens, &["value"]).await, []);
}

#[tag(unit)]
#[test]
fn the_folder_markers_of_a_body_are_replaced_by_the_folders_as_json_text() {
    let request = golden_request(
        &json!({ "request": send("PUT", "/api/value", r#"{"a":"<BACKUP_DIR>\\x","b":"<SAVES_DIR>"}"#) })
            .to_string(),
    )
    .unwrap();
    assert_eq!(
        request_body(&request, r"C:\saves", r"C:\saves-copies"),
        Some(r#"{"a":"C:\\saves-copies\\x","b":"C:\\saves"}"#.to_owned())
    );
    assert_eq!(
        request_body(&request, r"C:\saves", ""),
        Some(r#"{"a":"\\x","b":"C:\\saves"}"#.to_owned())
    );
}

#[tag(unit)]
#[tokio::test]
async fn without_body_nothing_is_sent() {
    let request = json!({ "method": "DELETE", "path": "/api/value", "params": {}, "body": null });
    let expected = json!({ "method": "DELETE", "contentType": null, "body": "" });
    let goldens = Goldens::new(&[("value", &golden(request, 200, expected))]);
    assert_eq!(run(echoing_body(), &goldens, &["value"]).await, []);
}

#[tag(unit)]
#[tokio::test]
async fn the_values_of_the_time_and_the_machine_are_normalised_at_any_depth() {
    let served = r#"{
        "scannedAt": 1767225600123,
        "revision": "13a495f17d0471ce",
        "timestamp": "2026-12-09T10:00:00.250Z",
        "runs": [{
            "startedAt": "2026-12-09T10:00:00.000Z",
            "durationMs": 136,
            "fingerprint": "ff",
            "build": "1-0.17.0",
            "savesDir": "C:\\Users\\player\\saves",
            "message": "C:\\Users\\player\\saves\\Archive: C:\\Users\\player\\saves"
        }],
        "build": "2-0.17.0",
        "other": "C:\\Users\\player"
    }"#;
    let expected = json!({
        "scannedAt": "<TIMESTAMP>",
        "revision": "<REVISION>",
        "timestamp": "<TIMESTAMP>",
        "runs": [{
            "startedAt": "<TIMESTAMP>",
            "durationMs": "<DURATION>",
            "fingerprint": "<REVISION>",
            "build": "1-dev",
            "savesDir": "<SAVES_DIR>",
            "message": r"<SAVES_DIR>\Archive: <SAVES_DIR>"
        }],
        "build": "2-0.17.0",
        "other": r"C:\Users\player"
    });
    let goldens = Goldens::new(&[("value", &golden(get("/api/value"), 200, expected))]);
    let router = serving(200, Some("application/json"), served);
    assert_eq!(run(router, &goldens, &["value"]).await, []);
}

#[tag(unit)]
#[tokio::test]
async fn the_backup_folder_of_the_application_is_normalised() {
    let served =
        r#"{"dir":"C:\\Users\\player\\copies","day":"C:\\Users\\player\\copies\\20260101"}"#;
    let expected = json!({ "dir": "<BACKUP_DIR>", "day": r"<BACKUP_DIR>\20260101" });
    let goldens = Goldens::new(&[("value", &golden(get("/api/value"), 200, expected))]);
    let router = serving(200, Some("application/json"), served);
    assert_eq!(run(router, &goldens, &["value"]).await, []);
}

#[tag(unit)]
#[tokio::test]
async fn a_wrong_status_is_reported_at_its_line() {
    let goldens = Goldens::new(&[("value", &golden(get("/api/value"), 200, json!({ "a": 1 })))]);
    let router = serving(404, Some("application/json"), r#"{"a":1}"#);
    assert_eq!(
        run(router, &goldens, &["value"]).await,
        [Failure::Different {
            name: "value".to_owned(),
            line: 9,
            expected: r#"    "status": 200,"#.to_owned(),
            actual: r#"    "status": 404,"#.to_owned(),
        }]
    );
}

/// A router that counts the `POST` requests and answers each request with the count:
/// `{ "count": … }`.
fn counting() -> Router {
    let count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    Router::new().fallback(move |method: axum::http::Method| async move {
        if method == axum::http::Method::POST {
            count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
        let body = json!({ "count": count.load(std::sync::atomic::Ordering::SeqCst) });
        Response::builder()
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    })
}

#[tag(unit)]
#[tokio::test]
async fn the_exchanges_are_sent_in_order_to_the_same_application() {
    let post = json!({ "method": "POST", "path": "/api/value", "params": {}, "body": null });
    let goldens = Goldens::new(&[
        (
            "before",
            &golden(get("/api/value"), 200, json!({ "count": 0 })),
        ),
        ("write", &golden(post, 200, json!({ "count": 1 }))),
        (
            "after",
            &golden(get("/api/value"), 200, json!({ "count": 1 })),
        ),
    ]);
    let failures = run(counting(), &goldens, &["before", "write", "after"]).await;
    assert_eq!(failures, []);
}

#[tag(unit)]
#[tokio::test]
async fn a_request_without_golden_file_is_reported_and_not_sent() {
    let post = json!({ "method": "POST", "path": "/api/value", "params": {}, "body": null });
    let goldens = Goldens::new(&[
        ("write", &golden(post, 200, json!({ "count": 1 }))),
        (
            "after",
            &golden(get("/api/value"), 200, json!({ "count": 1 })),
        ),
    ]);
    let failures = run(counting(), &goldens, &["missing", "write", "after"]).await;
    assert_eq!(
        failures,
        [Failure::Missing {
            name: "missing".to_owned()
        }]
    );
}

#[tag(unit)]
#[tokio::test]
async fn a_golden_file_without_request_is_reported() {
    let goldens = Goldens::new(&[
        (
            "value",
            &golden(get("/api/value"), 200, json!({ "count": 0 })),
        ),
        ("stale", "{}"),
    ]);
    std::fs::write(goldens.path().join("notes.txt"), "not a golden file").unwrap();
    std::fs::create_dir(goldens.path().join("folder.json")).unwrap();
    let failures = run(counting(), &goldens, &["value"]).await;
    assert_eq!(
        failures,
        [Failure::Stale {
            name: "stale".to_owned()
        }]
    );
}

#[tag(unit)]
#[tokio::test]
async fn an_empty_body_is_recorded_as_null() {
    let request = json!({ "method": "POST", "path": "/api/empty", "params": {}, "body": null });
    let exchange = json!({
        "request": request,
        "response": { "status": 204, "contentType": null, "body": null }
    });
    let text = serde_json::to_string_pretty(&exchange).unwrap() + "\n";
    let goldens = Goldens::new(&[("empty", &text)]);
    let router = serving(204, None, "");
    assert_eq!(run(router, &goldens, &["empty"]).await, []);
}

#[tag(unit)]
#[tokio::test]
async fn a_body_that_is_not_json_is_reported_with_its_status() {
    let goldens = Goldens::new(&[("value", &golden(get("/api/value"), 200, json!({ "a": 1 })))]);
    let router = serving(500, None, "Internal error");
    assert_eq!(
        run(router, &goldens, &["value"]).await,
        [Failure::NotJson {
            name: "value".to_owned(),
            status: 500,
            body: "Internal error".to_owned(),
        }]
    );
}

#[tag(unit)]
#[tokio::test]
async fn a_response_outside_the_contract_is_reported_as_served() {
    let goldens = Goldens::new(&[(
        "value",
        &golden(
            get("/api/value"),
            200,
            json!({ "scannedAt": "<TIMESTAMP>" }),
        ),
    )]);
    let router = serving(
        200,
        Some("application/json"),
        r#"{"scannedAt":"yesterday"}"#,
    );
    assert_eq!(
        run(router, &goldens, &["value"]).await,
        [Failure::Contract {
            name: "value".to_owned(),
            errors: vec!["/scannedAt: string instead of integer".to_owned()],
        }]
    );
}

#[tag(unit)]
#[tokio::test]
async fn a_golden_file_that_is_not_an_exchange_is_reported() {
    let goldens = Goldens::new(&[("broken", "{"), ("empty", "{}")]);
    assert_eq!(
        run(counting(), &goldens, &["broken", "empty"]).await,
        [
            Failure::Unreadable {
                name: "broken".to_owned(),
                reason: "EOF while parsing an object at line 1 column 1".to_owned(),
            },
            Failure::Unreadable {
                name: "empty".to_owned(),
                reason: "missing field `request`".to_owned(),
            }
        ]
    );
}

#[tag(unit)]
#[tokio::test]
async fn a_golden_parameter_that_is_not_text_is_reported() {
    let request =
        json!({ "method": "GET", "path": "/api/value", "params": { "page": 1 }, "body": null });
    let goldens = Goldens::new(&[("value", &golden(request, 200, json!({ "count": 0 })))]);
    assert_eq!(
        run(counting(), &goldens, &["value"]).await,
        [Failure::Unreadable {
            name: "value".to_owned(),
            reason: "parameter page is not text".to_owned(),
        }]
    );
}

#[tag(unit)]
#[tokio::test]
async fn a_defective_contract_is_reported() {
    let yaml = YAML.replace(
        "schema: { type: object, properties: { scannedAt: { type: integer } } }",
        "schema: { $ref: '#/components/schemas/Nope' }",
    );
    let goldens = Goldens::new(&[("value", &golden(get("/api/value"), 200, json!({ "a": 1 })))]);
    let router = serving(200, Some("application/json"), r#"{"a":1}"#);
    assert_eq!(
        run_on(&yaml, router, &goldens, &["value"]).await,
        [Failure::Contract {
            name: "value".to_owned(),
            errors: vec![
                "no schema at #/components/schemas/Nope ($ref of \
                 #/components/responses/Ok/content/application~1json/schema)"
                    .to_owned()
            ],
        }]
    );
}

#[tag(unit)]
#[test]
fn each_failure_tells_the_exchange_and_what_differs() {
    let name = || "status".to_owned();
    let texts: Vec<String> = [
        Failure::Missing { name: name() },
        Failure::Stale { name: name() },
        Failure::Unreadable {
            name: name(),
            reason: "missing field `request`".to_owned(),
        },
        Failure::NotJson {
            name: name(),
            status: 500,
            body: "Internal error".to_owned(),
        },
        Failure::Contract {
            name: name(),
            errors: vec![
                "/a: string instead of integer".to_owned(),
                "/b: missing".to_owned(),
            ],
        },
        Failure::Different {
            name: name(),
            line: 9,
            expected: r#"    "status": 200,"#.to_owned(),
            actual: r#"    "status": 404,"#.to_owned(),
        },
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    assert_eq!(
        texts,
        [
            "status: no golden file for this request",
            "status.json: golden file without request in the index",
            "status.json: not a golden exchange: missing field `request`",
            "status: HTTP status 500, body not JSON: Internal error",
            "status: outside the contract:\n  /a: string instead of integer\n  /b: missing",
            "status.json, line 9:\n  expected:     \"status\": 200,\n  actual:       \"status\": 404,",
        ]
    );
}

#[tag(unit)]
#[test]
fn the_request_of_a_golden_file_is_read_with_its_parameters_in_order() {
    let request = json!({
        "method": "GET",
        "path": "/api/items",
        "params": { "q": "shako", "page": "1" },
        "body": null
    });
    let read = golden_request(&golden(request, 200, json!({}))).unwrap();
    assert_eq!(
        (read.method.as_str(), read.path.as_str(), read.body),
        ("GET", "/api/items", None)
    );
    assert_eq!(
        uri(&golden_request(&golden(get("/api"), 200, json!(1))).unwrap()),
        "/api"
    );
    assert_eq!(
        golden_request(&golden(
            json!({ "method": "GET", "path": "/api/items", "params": { "q": "a b", "page": "1" }, "body": null }),
            200,
            json!({})
        ))
        .map(|request| uri(&request)),
        Ok("/api/items?q=a%20b&page=1".to_owned())
    );
}

#[tag(unit)]
#[test]
fn a_golden_file_that_is_not_an_exchange_has_no_request() {
    assert_eq!(
        golden_request("{}"),
        Err("missing field `request`".to_owned())
    );
}

#[tag(unit)]
#[test]
fn a_normalised_value_keeps_its_version_and_build_unless_they_are_those_given() {
    let served = json!({
        "durationMs": 12,
        "dir": r"C:\saves\Archive",
        "build": "1-0.17.0",
        "version": "0.17.0",
        "other": { "build": "1-0.16.0", "version": "0.16.0" }
    });
    assert_eq!(
        normalise(served.clone(), r"C:\saves", None, None),
        json!({
            "durationMs": "<DURATION>",
            "dir": r"<SAVES_DIR>\Archive",
            "build": "1-0.17.0",
            "version": "0.17.0",
            "other": { "build": "1-0.16.0", "version": "0.16.0" }
        })
    );
    assert_eq!(
        normalise(served, r"C:\saves", None, Some("0.16.0"))["other"],
        json!({ "build": "1-dev", "version": "dev" })
    );
}

#[tag(unit)]
#[test]
fn the_backup_folder_is_replaced_by_its_marker_before_the_saves_folder() {
    let served = json!({
        "dir": r"C:\saves-copies",
        "runs": [{ "targetDir": r"C:\saves-copies\20260101", "source": r"C:\saves" }]
    });
    assert_eq!(
        normalise(served.clone(), r"C:\saves", Some(r"C:\saves-copies"), None),
        json!({
            "dir": "<BACKUP_DIR>",
            "runs": [{ "targetDir": r"<BACKUP_DIR>\20260101", "source": "<SAVES_DIR>" }]
        })
    );
    assert_eq!(
        normalise(served, r"C:\saves", None, None)["dir"],
        json!(r"<SAVES_DIR>-copies")
    );
}

#[tag(unit)]
#[test]
fn a_date_is_normalised_only_in_its_format_with_milliseconds_in_utc() {
    let dates = [
        "2026-01-01T00:00:00.000+00:00",
        "2026-01-01T00:00:00Z",
        "2026-01-01T00:00:00.12Z",
        "2026-01-01 00:00:00.000Z",
        "2026-01-0xT00:00:00.000Z",
        "2026-01-01T00:00:00.0000",
        "x2026-01-01T00:00:00.000Z",
    ];
    for date in dates {
        let served = json!({ "timestamp": date, "startedAt": date });
        assert_eq!(
            normalise(served.clone(), "C:\\saves", None, None),
            served,
            "{date}"
        );
    }
    assert_eq!(
        normalise(
            json!({ "timestamp": null, "startedAt": 0 }),
            "C:\\saves",
            None,
            None
        ),
        json!({ "timestamp": null, "startedAt": 0 })
    );
    let served = json!({ "timestamp": "2026-12-31T23:59:59.999Z" });
    assert_eq!(
        normalise(served, "C:\\saves", None, None),
        json!({ "timestamp": "<TIMESTAMP>" })
    );
}

#[tag(unit)]
#[test]
fn the_folder_day_and_time_of_a_set_aside_path_are_normalised_only_in_its_format() {
    let set_aside = |path: &str| {
        normalise(
            json!({ "setAside": path, "folder": path }),
            SAVES_DIR,
            None,
            None,
        )
    };
    assert_eq!(
        set_aside(r"C:\Users\player\data\set-aside\20261216\Eikar-143012"),
        json!({
            "setAside": r"<DATA_DIR>\set-aside\<DAY>\Eikar-<TIME>",
            "folder": r"C:\Users\player\data\set-aside\20261216\Eikar-143012"
        })
    );
    assert_eq!(
        set_aside(r"D:\other\set-aside\20261216\Mule-One-090000")["setAside"],
        r"<DATA_DIR>\set-aside\<DAY>\Mule-One-<TIME>"
    );
    // a file set aside keeps its extension
    assert_eq!(
        set_aside(r"C:\data\set-aside\20261216\dated-collection-ROTW-143012.json")["setAside"],
        r"<DATA_DIR>\set-aside\<DAY>\dated-collection-ROTW-<TIME>.json"
    );
    let kept = [
        r"C:\data\set-aside\2026121\Eikar-143012",
        r"C:\data\set-aside\2026121x\Eikar-143012",
        r"C:\data\set-aside\20261216\Eikar-14301",
        r"C:\data\set-aside\20261216\Eikar-14301x",
        r"C:\data\set-aside\20261216\Eikar-14301.json",
        r"C:\data\set-aside\20261216\Eikar-143012.",
        r"C:\data\set-aside\20261216\Eikar-143012.js\on",
        r"C:\data\set-aside\20261216\Eikar143012",
        r"C:\data\set-aside\20261216\x\Eikar-143012",
        r"C:\data\copies\20261216\Eikar-143012",
        r"C:\data\set-aside\20261216",
        r"set-aside\20261216\Eikar-143012",
        "backup/20261216/Eikar-143012",
    ];
    for path in kept {
        assert_eq!(set_aside(path)["setAside"], path, "{path}");
    }
    assert_eq!(
        normalise(json!({ "setAside": null }), SAVES_DIR, None, None),
        json!({ "setAside": null })
    );
}

#[tag(unit)]
#[test]
fn the_number_of_a_file_set_aside_in_the_same_second_is_part_of_its_time() {
    let set_aside = |path: &str| {
        normalise(json!({ "setAside": path }), SAVES_DIR, None, None)["setAside"].clone()
    };
    assert_eq!(
        set_aside(r"C:\data\set-aside\20261216\collection-ROTW-143012-2.json"),
        r"<DATA_DIR>\set-aside\<DAY>\collection-ROTW-<TIME>.json"
    );
    assert_eq!(
        set_aside(r"C:\data\set-aside\20261216\dated-collection-ROTW-HC-143012-100.json"),
        r"<DATA_DIR>\set-aside\<DAY>\dated-collection-ROTW-HC-<TIME>.json"
    );
    let kept = [
        r"C:\data\set-aside\20261216\collection-ROTW-143012-1.json",
        r"C:\data\set-aside\20261216\collection-ROTW-143012-0.json",
        r"C:\data\set-aside\20261216\collection-ROTW-143012-02.json",
        r"C:\data\set-aside\20261216\collection-ROTW-143012-101.json",
        r"C:\data\set-aside\20261216\collection-ROTW-143012-2x.json",
        r"C:\data\set-aside\20261216\collection-ROTW-143012-.json",
        r"C:\data\set-aside\20261216\collection-ROTW-143012-2-3.json",
        r"C:\data\set-aside\20261216\collection-ROTW-14301-2.json",
        r"C:\data\set-aside\20261216\collection-2.json",
        r"C:\data\set-aside\20261216\143012-2.json",
        // the folder of a character is never numbered
        r"C:\data\set-aside\20261216\Eikar-143012-2",
    ];
    for path in kept {
        assert_eq!(set_aside(path), path, "{path}");
    }
}

#[tag(unit)]
#[test]
fn the_path_of_a_dated_collection_set_aside_by_a_restore_is_normalised() {
    assert_eq!(
        normalise(
            json!({
                "datedSetAside": r"C:\data\set-aside\20261216\dated-collection-ROTW-143012-2.json"
            }),
            SAVES_DIR,
            None,
            None
        ),
        json!({ "datedSetAside": r"<DATA_DIR>\set-aside\<DAY>\dated-collection-ROTW-<TIME>.json" })
    );
}
