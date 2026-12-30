//! The routes of the logs, answered by the router on a fake application ([`FakeApp`]): the
//! query read from the parameters, the refusals, and the folder opened.

use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::header::CONTENT_TYPE;
use d2r_app::logs::logs_dto::{LogEntry, RecentLogs};
use d2r_app::logs::recent_logs::{LogLineCount, LogQuery, LogSource};
use d2r_app::settings::log_level::LogLevel;
use d2r_game_data::language::Language;
use d2r_test_tag::tag;
use serde_json::{Value, json};
use tower::ServiceExt;

use super::super::router;
use super::super::tests::contract;
use crate::fakes::{FakeApp, error_now};

/// The answer of the router on `app` to `method uri`: its status, its Content-Type and its
/// body as text.
async fn send(app: &Arc<FakeApp>, method: &str, uri: &str) -> (u16, Option<String>, String) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .body(Body::empty())
        .unwrap();
    let response = router(FakeApp::state(app)).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let content_type = response
        .headers()
        .get(CONTENT_TYPE)
        .map(|value| value.to_str().unwrap().to_owned());
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (
        status,
        content_type,
        String::from_utf8(bytes.to_vec()).unwrap(),
    )
}

/// The query of `count` entries of the backend, from `level` up, of `category`.
fn query(count: u32, level: Option<LogLevel>, category: Option<&str>) -> LogQuery {
    LogQuery {
        lines: LogLineCount::new(count).unwrap(),
        level,
        category: category.map(str::to_owned),
        source: LogSource::Application,
    }
}

#[tag(integration)]
#[tokio::test]
async fn the_last_entries_are_served_with_every_category() {
    let mut app = FakeApp::new();
    app.logs.recent = RecentLogs {
        entries: vec![LogEntry {
            time: "2026-12-18 13:21:02.113".to_owned(),
            level: LogLevel::Warn,
            category: "git".to_owned(),
            message: "git push failed (128):".to_owned(),
            details: vec!["fatal: unable to access".to_owned()],
        }],
        categories: vec!["app", "git"],
    };
    let app = Arc::new(app);
    let (status, content_type, body) = send(&app, "GET", "/api/logs").await;
    assert_eq!(status, 200);
    assert_eq!(content_type.as_deref(), Some("application/json"));
    assert_eq!(
        body,
        r#"{"entries":[{"time":"2026-12-18 13:21:02.113","level":"WARN","category":"git","message":"git push failed (128):","details":["fatal: unable to access"]}],"categories":["app","git"]}"#
    );
    assert_eq!(*app.logs.asked.lock().unwrap(), [LogQuery::default()]);
    let exchange = json!({
        "request": { "method": "GET", "path": "/api/logs", "params": {}, "body": null },
        "response": { "status": 200, "contentType": content_type, "body": serde_json::from_str::<Value>(&body).unwrap() },
    });
    assert_eq!(contract().check(&exchange).unwrap(), [""; 0]);
}

#[tag(unit)]
#[tokio::test]
async fn the_number_the_level_the_category_and_the_source_are_read_an_empty_one_being_absent() {
    let app = Arc::new(FakeApp::new());
    for (params, expected) in [
        ("lines=1", query(1, None, None)),
        ("lines=1000", query(1000, None, None)),
        (
            "lines=+50&level=error",
            query(50, Some(LogLevel::Error), None),
        ),
        ("level=warn", query(200, Some(LogLevel::Warn), None)),
        (
            "level=info&category=scan",
            query(200, Some(LogLevel::Info), Some("scan")),
        ),
        (
            "level=debug&category=Not%20known",
            query(200, Some(LogLevel::Debug), Some("Not known")),
        ),
        ("lines=&level=&category=&source=", query(200, None, None)),
        ("source=application", query(200, None, None)),
        (
            "source=overlay&level=warn&lines=50",
            LogQuery {
                source: LogSource::Overlay,
                ..query(50, Some(LogLevel::Warn), None)
            },
        ),
    ] {
        let (status, _, _) = send(&app, "GET", &format!("/api/logs?{params}")).await;
        assert_eq!(status, 200, "{params}");
        assert_eq!(
            app.logs.asked.lock().unwrap().pop(),
            Some(expected),
            "{params}"
        );
    }
}

#[tag(unit)]
#[tokio::test]
async fn a_number_a_level_or_a_source_out_of_range_is_refused_in_the_order_of_the_parameters() {
    let app = Arc::new(FakeApp::new());
    for (params, refusal) in [
        // goldens `api/en/error-logs-lines-zero.json`, `error-logs-lines-over-maximum.json`,
        // `error-logs-lines-not-integer.json` and `error-logs-level-unknown.json`
        ("lines=0", "lines: '0' (integer from 1 to 1000 expected)"),
        (
            "lines=1001&level=trace",
            "lines: '1001' (integer from 1 to 1000 expected)",
        ),
        ("lines=-1", "lines: '-1' (integer from 1 to 1000 expected)"),
        ("lines=ten", "lines: 'ten' (integer expected)"),
        (
            "level=trace",
            "level: 'trace' (error, warn, info or debug expected)",
        ),
        (
            "level=WARN",
            "level: 'WARN' (error, warn, info or debug expected)",
        ),
        (
            "source=game&level=trace",
            "level: 'trace' (error, warn, info or debug expected)",
        ),
        // golden `api/en/error-logs-source-unknown.json`
        (
            "source=game",
            "source: 'game' (application or overlay expected)",
        ),
        (
            "source=Overlay",
            "source: 'Overlay' (application or overlay expected)",
        ),
    ] {
        let (status, _, body) = send(&app, "GET", &format!("/api/logs?{params}")).await;
        let body: Value = serde_json::from_str(&body).unwrap();
        let message = format!("Invalid value of {refusal}");
        assert_eq!(
            (status, body),
            (400, error_now("BAD_REQUEST", &message)),
            "{params}"
        );
    }
    assert_eq!(*app.logs.asked.lock().unwrap(), []);
}

#[tag(unit)]
#[tokio::test]
async fn the_refusals_are_written_in_the_interface_language() {
    let mut app = FakeApp::new();
    app.settings.language = Language::Fr;
    let app = Arc::new(app);
    for (params, refusal) in [
        (
            "lines=0",
            "lines : « 0 » (nombre entier de 1 à 1000 attendu)",
        ),
        (
            "level=trace",
            "level : « trace » (error, warn, info ou debug attendu)",
        ),
        (
            "source=game",
            "source : « game » (application ou overlay attendu)",
        ),
    ] {
        let (status, _, body) = send(&app, "GET", &format!("/api/logs?{params}")).await;
        let body: Value = serde_json::from_str(&body).unwrap();
        let message = format!("Valeur invalide pour {refusal}");
        assert_eq!(
            (status, body),
            (400, error_now("BAD_REQUEST", &message)),
            "{params}"
        );
    }
}

#[tag(integration)]
#[tokio::test]
async fn the_folder_of_the_logs_is_opened_without_an_answer_body() {
    let app = Arc::new(FakeApp::new());
    let (status, content_type, body) = send(&app, "POST", "/api/logs/open-folder").await;
    assert_eq!((status, content_type, body.as_str()), (204, None, ""));
    assert_eq!(*app.logs.opened.lock().unwrap(), 1);
    let exchange = json!({
        "request": { "method": "POST", "path": "/api/logs/open-folder", "params": {}, "body": null },
        "response": { "status": 204, "contentType": null, "body": null },
    });
    assert_eq!(contract().check(&exchange).unwrap(), [""; 0]);
}
