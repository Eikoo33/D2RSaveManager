//! One `DEBUG` line per request that the router answers: its method, its path with the query
//! string, the status of the answer and the time taken to answer, read on the clock of the
//! application.

use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;

use crate::ports::ApiState;

/// Answers `request` with the rest of the router, then logs it.
pub(super) async fn log_request(
    State(state): State<ApiState>,
    request: Request,
    next: Next,
) -> Response {
    let (method, uri) = (request.method().clone(), request.uri().clone());
    let start = state.app.now();
    let response = next.run(request).await;
    let took = state.app.now().saturating_duration_since(start);
    tracing::debug!(
        "{method} {uri} {} {} ms",
        response.status().as_u16(),
        took.as_millis()
    );
    response
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use axum::body::Body;
    use axum::http::Request;
    use d2r_app::testing::clock::FakeClock;
    use d2r_app::testing::log_capture::captured;
    use d2r_test_tag::tag;
    use tower::ServiceExt;
    use tracing::Level;

    use crate::fakes::{FakeApp, NEW_YEAR};
    use crate::router::router;

    /// The events logged while the router of `app` answers `method uri`, its status kept.
    fn logged(app: FakeApp, method: &str, uri: &str) -> (u16, Vec<(Level, String)>) {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .body(Body::empty())
            .unwrap();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let state = FakeApp::state(&Arc::new(app));
        captured(|| {
            let answer = runtime.block_on(router(state).oneshot(request)).unwrap();
            answer.status().as_u16()
        })
    }

    /// A fake application whose clock advances by `step` milliseconds at each reading.
    fn ticking(step: i64) -> FakeApp {
        FakeApp {
            clock: FakeClock::new(NEW_YEAR, step),
            ..FakeApp::new()
        }
    }

    #[tag(unit)]
    #[test]
    fn a_request_is_logged_at_debug_with_its_query_status_and_duration() {
        let (status, logged) = logged(ticking(12), "GET", "/api/items?q=shako");
        assert_eq!(status, 200);
        assert_eq!(
            logged,
            [(Level::DEBUG, "GET /api/items?q=shako 200 12 ms".to_owned())]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_refused_request_is_logged_with_the_status_of_its_refusal() {
        let requests = [
            ("GET", "/api/nope?x=1", "GET /api/nope?x=1 404 0 ms"),
            ("DELETE", "/api/status", "DELETE /api/status 405 0 ms"),
            ("GET", "/api/unique", "GET /api/unique 400 0 ms"),
            ("PUT", "/api/settings", "PUT /api/settings 400 0 ms"),
        ];
        for (method, uri, line) in requests {
            let (_, logged) = logged(FakeApp::new(), method, uri);
            assert_eq!(logged, [(Level::DEBUG, line.to_owned())], "{method} {uri}");
        }
    }
}
