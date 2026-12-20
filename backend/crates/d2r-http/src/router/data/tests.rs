//! The export of the data, answered by the router on a fake application ([`FakeApp`]): the
//! zip with its headers, and the refusal.

use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use d2r_app::data::data_folder::UnreadableDataFile;
use serde_json::{Value, json};
use tower::ServiceExt;

use super::super::router;
use super::super::tests::contract;
use crate::fakes::{FakeApp, error_now};

/// An answer of the router: status, Content-Type, Content-Disposition and the bytes of its
/// body.
struct Answer {
    status: u16,
    content_type: Option<String>,
    disposition: Option<String>,
    body: Vec<u8>,
}

/// The answer of the router on `app` to `GET /api/data/export`.
async fn export(app: FakeApp) -> Answer {
    let request = Request::builder()
        .uri("/api/data/export")
        .body(Body::empty())
        .unwrap();
    let app = Arc::new(app);
    let response = router(FakeApp::state(&app)).oneshot(request).await.unwrap();
    let header = |name| {
        response
            .headers()
            .get(name)
            .map(|value: &axum::http::HeaderValue| value.to_str().unwrap().to_owned())
    };
    let (content_type, disposition) = (header(CONTENT_TYPE), header(CONTENT_DISPOSITION));
    let status = response.status().as_u16();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    Answer {
        status,
        content_type,
        disposition,
        body: body.to_vec(),
    }
}

/// An application whose export fails on a file that cannot be read.
fn failing() -> FakeApp {
    let mut app = FakeApp::new();
    app.data.export = Err(UnreadableDataFile {
        path: "history/scans.json".to_owned(),
        reason: "access denied".to_owned(),
    });
    app
}

#[tokio::test]
async fn the_zip_of_the_data_is_sent_as_an_attachment_named_by_the_export() {
    let answer = export(FakeApp::new()).await;
    assert_eq!(answer.status, 200);
    assert_eq!(answer.content_type.as_deref(), Some("application/zip"));
    assert_eq!(
        answer.disposition.as_deref(),
        Some("attachment; filename=\"d2r-save-manager-data-20260101-000000.zip\"")
    );
    assert_eq!(answer.body, b"zip");
}

#[tokio::test]
async fn a_file_that_cannot_be_read_fails_the_export_with_its_path() {
    let answer = export(failing()).await;
    assert_eq!(answer.status, 500);
    assert_eq!(
        serde_json::from_slice::<Value>(&answer.body).unwrap(),
        error_now(
            "DATA_EXPORT_FAILED",
            "The data could not be exported: the file history/scans.json could not be read."
        )
    );
}

#[tokio::test]
async fn the_answers_respect_the_contract() {
    let contract = contract();
    for app in [FakeApp::new(), failing()] {
        let answer = export(app).await;
        // a file is checked as text: the contract describes it as a string of bytes
        let body = match answer.content_type.as_deref() {
            Some("application/json") => serde_json::from_slice(&answer.body).unwrap(),
            _ => Value::from(String::from_utf8(answer.body).unwrap()),
        };
        let exchange = json!({
            "request": { "method": "GET", "path": "/api/data/export", "params": {}, "body": null },
            "response": {
                "status": answer.status,
                "contentType": answer.content_type,
                "body": body,
            },
        });
        let errors = contract.check(&exchange).unwrap();
        assert!(errors.is_empty(), "{}: {errors:?}", answer.status);
    }
}
