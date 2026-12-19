//! The routes of the collection, answered by the router on a fake application ([`FakeApp`]):
//! what they command, and what they answer.

use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::header::CONTENT_TYPE;
use d2r_app::collection::collection_service::{CollectionError, CollectionStart, StartChoice};
use d2r_core::game_mode::{GameKind, GameMode};
use d2r_core::language::Language;
use serde_json::{Value, json};
use tower::ServiceExt;

use super::super::router;
use crate::fakes::{CollectionCommand, FakeApp, captured_above_debug, error_now};

/// The answer of the router on `app` to `method path`, with the JSON body `body` if any: its
/// status and body.
async fn send(app: &Arc<FakeApp>, method: &str, path: &str, body: Option<&str>) -> (u16, Value) {
    let request = Request::builder().method(method).uri(path);
    let request = match body {
        Some(body) => request
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_owned())),
        None => request.body(Body::empty()),
    }
    .unwrap();
    let response = router(FakeApp::state(app)).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// A fake application in `language` whose start takes 3 finds from the Chronicle and 5 found
/// before, whose clearing clears 4 novelties, refusing the next command with `refusal`, if
/// any.
fn app_with(refusal: Option<CollectionError>, language: Language) -> Arc<FakeApp> {
    let mut app = FakeApp::new();
    app.settings.language = language;
    app.collections.start = CollectionStart {
        from_chronicle: 3,
        found_before: 5,
    };
    app.collections.seen = 4;
    *app.collections.refusal.lock().unwrap() = refusal;
    Arc::new(app)
}

/// The commands received by the collections of `app`.
fn received(app: &FakeApp) -> Vec<CollectionCommand> {
    std::mem::take(&mut *app.collections.received.lock().unwrap())
}

#[tokio::test]
async fn the_collection_of_the_mode_shown_is_read() {
    let app = app_with(None, Language::En);
    assert_eq!(
        send(&app, "GET", "/api/collection", None).await,
        (
            200,
            json!({"gameMode": {"gameKind": "rotw", "hardcore": false}, "state": "notStarted",
                "startedAt": null, "found": 0, "total": 0, "novelties": 0,
                "originLabels": {"chronicle": "Chronicle", "scan": "Scan",
                    "foundBefore": "Found before"},
                "categories": [], "lastFinds": [], "progress": []})
        )
    );
    assert_eq!(received(&app), [CollectionCommand::View]);
}

#[tokio::test]
async fn a_start_answers_the_number_of_finds_of_each_origin() {
    for (choice, asked) in [
        ("takeOver", StartChoice::TakeOver),
        ("new", StartChoice::New),
    ] {
        let app = app_with(None, Language::En);
        let body = format!(r#"{{"choice":"{choice}"}}"#);
        assert_eq!(
            send(&app, "POST", "/api/collection/start", Some(&body)).await,
            (200, json!({"fromChronicle": 3, "foundBefore": 5})),
            "{choice}"
        );
        assert_eq!(received(&app), [CollectionCommand::Start(asked)]);
    }
}

#[tokio::test]
async fn a_start_without_a_known_choice_is_refused_before_any_command() {
    let app = app_with(None, Language::En);
    for body in ["{}", r#"{"choice":null}"#] {
        assert_eq!(
            send(&app, "POST", "/api/collection/start", Some(body)).await,
            (
                400,
                error_now("MISSING_PARAMETER", "Missing parameter: choice")
            ),
            "{body}"
        );
    }
    for body in [Some(r#"{"choice":"old"}"#), Some(r#"{"choice":1}"#), None] {
        let (status, answer) = send(&app, "POST", "/api/collection/start", body).await;
        assert_eq!((status, &answer["code"]), (400, &json!("MALFORMED_BODY")));
    }
    assert_eq!(received(&app), []);
}

#[tokio::test]
async fn the_novelties_seen_are_cleared_and_counted() {
    let app = app_with(None, Language::En);
    assert_eq!(
        send(&app, "POST", "/api/collection/seen", None).await,
        (200, json!({"seen": 4}))
    );
    assert_eq!(received(&app), [CollectionCommand::MarkSeen]);
}

/// A refusal of the collections, made anew for each request.
type MakeRefusal = fn() -> CollectionError;

/// A request refused: its path and body, the refusal, then the status, code and message
/// answered.
type RefusedCase<'a> = (&'a str, Option<&'a str>, MakeRefusal, u16, &'a str, &'a str);

#[test]
fn a_refused_command_is_answered_with_the_status_and_the_code_of_its_refusal() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let start = Some(r#"{"choice":"new"}"#);
    let cases: [RefusedCase<'_>; 4] = [
        (
            "/api/collection/start",
            start,
            || CollectionError::AlreadyStarted,
            409,
            "COLLECTION_ALREADY_STARTED",
            "La collection de ce mode de jeu est déjà commencée.",
        ),
        (
            "/api/collection/start",
            start,
            || CollectionError::Unreadable("bad json".to_owned()),
            500,
            "IO_ERROR",
            "La collection de ce mode de jeu n'a pas pu être lue : elle est gardée telle quelle.",
        ),
        (
            "/api/collection/start",
            start,
            || CollectionError::Unwritable("disk full".to_owned()),
            500,
            "IO_ERROR",
            "La collection n'a pas pu être écrite.",
        ),
        (
            "/api/collection/seen",
            None,
            || CollectionError::Unwritable("disk full".to_owned()),
            500,
            "IO_ERROR",
            "La collection n'a pas pu être écrite.",
        ),
    ];
    for (path, body, refusal, status, code, message) in cases {
        let app = app_with(Some(refusal()), Language::Fr);
        let (answer, logged) =
            captured_above_debug(|| runtime.block_on(send(&app, "POST", path, body)));
        assert_eq!(answer, (status, error_now(code, message)), "{path} {code}");
        // the use case logged the failure: the route logs nothing more
        assert_eq!(logged, [], "{path} {code}");
        assert_eq!(received(&app).len(), 1, "{path} {code}");
    }
}

#[tokio::test]
async fn the_status_counts_the_novelties_of_the_collection_of_the_mode_shown() {
    let mut app = FakeApp::new();
    let expansion = GameMode::new(GameKind::Expansion, true);
    app.collections.novelties = vec![(GameMode::default(), 2), (expansion, 7)];
    let mut snapshot = crate::fakes::empty_snapshot("C:/saves".into());
    snapshot.game_mode = expansion;
    app.snapshot = Arc::new(snapshot);
    let app = Arc::new(app);
    let (status, answer) = send(&app, "GET", "/api/status", None).await;
    assert_eq!((status, &answer["collectionNovelties"]), (200, &json!(7)));
    assert_eq!(received(&app), [CollectionCommand::Novelties(expansion)]);
}
