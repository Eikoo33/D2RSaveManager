//! The routes that change the settings or scan again: `PUT /api/settings` and
//! `POST /api/rescan`.

use d2r_app::settings::SettingsUpdate;
use serde::Deserialize;

use super::body::{RequestBody, json_body};
use super::{Failure, app_error, scan_settings, settings_view, status};
use crate::ports::ApiState;
use crate::views::{SettingsView, Status};

/// Body of `PUT /api/settings` (`SettingsBody` of the Java): each field absent or `null` is
/// unchanged.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SettingsBody {
    saves_dir: Option<String>,
    language: Option<String>,
    item_language: Option<String>,
    scan_interval_minutes: Option<i32>,
    mule_regex: Option<String>,
    live_scan_seconds: Option<i32>,
}

/// `PUT /api/settings`: the settings changed by the fields of the body, then served; a refused
/// value answered in the interface language.
pub(super) fn update_settings(
    state: &ApiState,
    (): (),
    body: &RequestBody,
) -> Result<SettingsView, Failure> {
    let body: SettingsBody = json_body(body)?;
    let update = SettingsUpdate {
        saves_dir: body.saves_dir,
        language: body.language,
        item_language: body.item_language,
        scan_interval_minutes: body.scan_interval_minutes,
        mule_regex: body.mule_regex,
        live_scan_seconds: body.live_scan_seconds,
    };
    let settings = state
        .app
        .update_settings(&update)
        .map_err(|error| app_error(&error, &state.app.settings()))?;
    Ok(settings_view(settings))
}

/// `POST /api/rescan`: a manual scan, then the status.
pub(super) fn rescan(state: &ApiState, (): ()) -> Result<Status, Failure> {
    state.app.rescan(&scan_settings(&state.app.settings()));
    status(state, ())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use axum::body::{Body, to_bytes};
    use axum::http::header::{ACCEPT, CONTENT_TYPE};
    use axum::http::{HeaderName, Request};
    use d2r_app::scan::Languages;
    use d2r_app::scan::library::{ScanSettings, ScanTrigger};
    use d2r_app::settings::{SettingsError, SettingsUpdate};
    use d2r_core::language::Language;
    use tower::ServiceExt;

    use serde_json::{Value, json};

    use super::super::router;
    use super::super::tests::contract;
    use crate::fakes::{FakeApp, SettingsCommand};

    /// An answer: HTTP status, its headers and its body as served.
    struct Answer {
        status: u16,
        content_type: Option<String>,
        accept: Option<String>,
        body: String,
    }

    /// The answer of the router on `app` to `method uri`, with the body `body` of Content-Type
    /// `content_type` (none if absent).
    async fn send(
        app: &Arc<FakeApp>,
        method: &str,
        uri: &str,
        content_type: Option<&str>,
        body: &str,
    ) -> Answer {
        let mut request = Request::builder().method(method).uri(uri);
        if let Some(content_type) = content_type {
            request = request.header(CONTENT_TYPE, content_type);
        }
        let request = request.body(Body::from(body.to_owned())).unwrap();
        let response = router(FakeApp::state(app)).oneshot(request).await.unwrap();
        let header = |name: HeaderName| {
            let value = response.headers().get(name);
            value.map(|value| value.to_str().unwrap().to_owned())
        };
        let (content_type, accept) = (header(CONTENT_TYPE), header(ACCEPT));
        Answer {
            status: response.status().as_u16(),
            content_type,
            accept,
            body: String::from_utf8(
                to_bytes(response.into_body(), usize::MAX)
                    .await
                    .unwrap()
                    .to_vec(),
            )
            .unwrap(),
        }
    }

    /// `PUT /api/settings` of the JSON body `body`.
    async fn put_settings(app: &Arc<FakeApp>, body: &str) -> Answer {
        send(app, "PUT", "/api/settings", Some("application/json"), body).await
    }

    #[tokio::test]
    async fn the_settings_are_changed_by_the_fields_of_the_body_and_served_after_the_change() {
        let mut app = FakeApp::new();
        // the settings after the change, as answered by the application
        app.settings.language = Language::Fr;
        app.settings.scan_interval_minutes = 15;
        app.settings.mule_regex = "12".to_owned();
        let app = Arc::new(app);
        let answer = put_settings(
            &app,
            r#"{"savesDir":"D:/saves","language":"fr","scanIntervalMinutes":15,"muleRegex":"12","liveScanSeconds":null,"unknown":1}"#,
        )
        .await;
        assert_eq!(answer.status, 200);
        assert_eq!(answer.content_type.as_deref(), Some("application/json"));
        assert_eq!(
            answer.body,
            r#"{"savesDir":"C:/saves","language":"fr","itemLanguage":"en","scanIntervalMinutes":15,"muleRegex":"12","liveScanSeconds":0}"#
        );
        assert_eq!(
            *app.settings_commands.received.lock().unwrap(),
            [SettingsCommand::Update(SettingsUpdate {
                saves_dir: Some("D:/saves".to_owned()),
                language: Some("fr".to_owned()),
                item_language: None,
                scan_interval_minutes: Some(15),
                mule_regex: Some("12".to_owned()),
                live_scan_seconds: None,
            })]
        );
    }

    #[tokio::test]
    async fn a_rescan_scans_the_saves_of_the_settings_then_serves_the_status() {
        let mut app = FakeApp::new();
        app.settings.language = Language::Fr;
        app.last_trigger = Some(ScanTrigger::Manual);
        let app = Arc::new(app);
        let answer = send(&app, "POST", "/api/rescan", None, "").await;
        assert_eq!(answer.status, 200);
        assert_eq!(answer.content_type.as_deref(), Some("application/json"));
        assert_eq!(
            answer.body,
            r#"{"savesDir":"C:/saves","savesDirExists":true,"language":"fr","itemLanguage":"en","gameRunning":false,"characterCount":0,"archivedCount":0,"itemCount":0,"scannedAt":1767225600000,"revision":"0","lastScanTrigger":"MANUAL","scanIntervalMinutes":0,"nextScanAt":0,"muleRegex":"^(Mule|Toto)","liveScan":false}"#
        );
        let settings = ScanSettings {
            saves_dir: PathBuf::from("C:/saves"),
            languages: Languages {
                ui: Language::Fr,
                items: Language::En,
            },
        };
        assert_eq!(
            *app.settings_commands.received.lock().unwrap(),
            [SettingsCommand::Rescan(settings)]
        );
    }

    #[tokio::test]
    async fn a_refused_setting_is_answered_in_the_interface_language() {
        // golden `api/fr/error-settings-live-out-of-range.json`
        let mut app = FakeApp::new();
        app.settings.language = Language::Fr;
        app.settings_commands.refusal = Some(SettingsError::LiveScanOutOfRange { max: 3600 });
        let app = Arc::new(app);
        let answer = put_settings(&app, r#"{"liveScanSeconds":5000}"#).await;
        assert_eq!(answer.status, 400);
        assert_eq!(answer.content_type.as_deref(), Some("application/json"));
        assert_eq!(
            answer.body,
            r#"{"code":"BAD_REQUEST","message":"Le scan en continu doit être compris entre 0 et 3600 secondes","timestamp":"2026-01-01T00:00:00.000Z"}"#
        );
        assert_eq!(
            *app.settings_commands.received.lock().unwrap(),
            [SettingsCommand::Update(SettingsUpdate {
                live_scan_seconds: Some(5000),
                ..SettingsUpdate::default()
            })]
        );
    }

    /// An error that Spring handled itself on `PUT /api/settings`, at the time of the fake
    /// clock.
    fn spring_error(status: u16, error: &str) -> String {
        format!(
            r#"{{"timestamp":"2026-01-01T00:00:00.000Z","status":{status},"error":"{error}","path":"/api/settings"}}"#
        )
    }

    #[tokio::test]
    async fn a_malformed_or_missing_body_answers_like_spring_without_any_change() {
        // golden `api/en/error-settings-malformed-json.json`, and the Java server without body
        let app = Arc::new(FakeApp::new());
        for answer in [
            put_settings(&app, "{").await,
            put_settings(&app, r#"{"scanIntervalMinutes":"15"}"#).await,
            send(&app, "PUT", "/api/settings", None, "").await,
        ] {
            assert_eq!(answer.status, 400);
            assert_eq!(answer.content_type.as_deref(), Some("application/json"));
            assert_eq!(answer.accept, None);
            assert_eq!(answer.body, spring_error(400, "Bad Request"));
        }
        assert!(app.settings_commands.received.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_body_that_is_not_json_answers_like_spring_with_the_types_accepted() {
        // the Java server on `PUT /api/settings` without Content-Type or in `text/plain`
        let app = Arc::new(FakeApp::new());
        for content_type in [None, Some("text/plain")] {
            let answer = send(&app, "PUT", "/api/settings", content_type, "{}").await;
            assert_eq!(answer.status, 415);
            assert_eq!(answer.content_type.as_deref(), Some("application/json"));
            assert_eq!(
                answer.accept.as_deref(),
                Some("application/json, application/*+json")
            );
            assert_eq!(answer.body, spring_error(415, "Unsupported Media Type"));
        }
        assert!(app.settings_commands.received.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn the_answers_respect_the_contract() {
        let mut refusing = FakeApp::new();
        refusing.settings_commands.refusal =
            Some(SettingsError::ScanIntervalOutOfRange { max: 1440 });
        let apps = [Arc::new(FakeApp::new()), Arc::new(refusing)];
        let contract = contract();
        for app in &apps {
            // the content type of a body: JSON, or none (Spring's 415)
            let json = Some("application/json");
            for (method, path, content_type, body) in [
                (
                    "PUT",
                    "/api/settings",
                    json,
                    Some(r#"{"language":"fr","scanIntervalMinutes":5}"#),
                ),
                ("PUT", "/api/settings", json, Some("{")),
                ("PUT", "/api/settings", None, Some("{}")),
                ("POST", "/api/rescan", None, None),
            ] {
                let answer = send(app, method, path, content_type, body.unwrap_or_default()).await;
                let exchange = json!({
                    "request": { "method": method, "path": path, "params": {}, "body": body },
                    "response": {
                        "status": answer.status,
                        "contentType": answer.content_type,
                        "body": serde_json::from_str::<Value>(&answer.body).unwrap(),
                    },
                });
                let errors = contract.check(&exchange).unwrap();
                assert!(errors.is_empty(), "{method} {path} {body:?}: {errors:?}");
            }
        }
    }
}
