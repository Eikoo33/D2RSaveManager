//! The HTTP server: the router of the API, run on the
//! blocking threads, and the files of the compiled front end on the other paths.

use std::convert::Infallible;
use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::path::Path;

use axum::Router;
use axum::extract::Request;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use tokio::net::TcpListener;
use tokio::runtime::Handle;
use tower::ServiceExt;
use tower::service_fn;
use tower_http::services::ServeDir;

/// The router of the server: the requests of `/api` answered by `api` on a blocking thread
/// (its handlers read the saves synchronously), the others by the files of `web_dir` if there
/// is one, and by `api` failing a file (its answer to an unknown route).
pub fn app(api: Router, web_dir: Option<&Path>) -> Router {
    let api = service_fn(move |request: Request| call_api(api.clone(), request));
    let files = web_dir.map(|dir| ServeDir::new(dir).fallback(api.clone()));
    Router::new().fallback(move |request: Request| {
        let (api, files) = (api.clone(), files.clone());
        async move {
            match files {
                Some(files) if !is_api(request.uri().path()) => {
                    let rule = cache_rule(request.uri().path());
                    let mut response = files.oneshot(request).await.into_response();
                    if is_file(response.status()) {
                        response
                            .headers_mut()
                            .insert(header::CACHE_CONTROL, HeaderValue::from_static(rule));
                    }
                    response
                }
                _ => api.oneshot(request).await.into_response(),
            }
        }
    })
}

/// Whether `path` is one of the API, whose routes come before the files of the front end.
fn is_api(path: &str) -> bool {
    path == "/api" || path.starts_with("/api/")
}

/// The `Cache-Control` of the file of the front end at `path`: the files of `/assets/`, named
/// by Vite after a hash of their content, never change and are kept for a year; the others
/// (`index.html`, which names the assets of the current version, `favicon.svg`…) are
/// revalidated each time, so that a new version is never shown with the assets of an old one.
fn cache_rule(path: &str) -> &'static str {
    if path.starts_with("/assets/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    }
}

/// Whether a response of the files of the front end is a file (sent, or not modified since
/// the copy of the browser), and not the answer of `api` to a missing file.
fn is_file(status: StatusCode) -> bool {
    status.is_success() || status == StatusCode::NOT_MODIFIED
}

/// The answer of `api` to `request`, computed on a blocking thread: the handlers of the API
/// read the saves (a scan, the first time) without ever yielding, and would otherwise hold
/// up a thread of the runtime, its other connections and the timers. A handler that panics
/// answers 500.
async fn call_api(api: Router, request: Request) -> Result<Response, Infallible> {
    let runtime = Handle::current();
    let answer = tokio::task::spawn_blocking(move || runtime.block_on(api.oneshot(request)));
    Ok(answer.await.map_or_else(
        |_panic| StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        IntoResponse::into_response,
    ))
}

/// A server listening, not serving yet.
pub struct Server {
    listener: TcpListener,
}

impl Server {
    /// Listens on `address` (an IP address or a host name) and `port` (0: any free port).
    pub async fn bind(address: &str, port: u16) -> io::Result<Server> {
        TcpListener::bind((address, port))
            .await
            .map(|listener| Server { listener })
    }

    /// The address listened on.
    pub fn local_addr(&self) -> SocketAddr {
        self.listener
            .local_addr()
            .expect("the address of a bound listener")
    }

    /// Serves `app` until `shutdown` completes, then lets the requests in progress end.
    pub async fn serve(
        self,
        app: Router,
        shutdown: impl Future<Output = ()> + Send + 'static,
    ) -> io::Result<()> {
        axum::serve(self.listener, app)
            .with_graceful_shutdown(shutdown)
            .await
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::net::{SocketAddr, TcpStream};
    use std::sync::mpsc;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, SystemTime};

    use axum::Router;
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode, header};
    use axum::response::Response as HttpResponse;
    use axum::routing::get;
    use d2r_test_tag::tag;
    use tokio::sync::oneshot;
    use tower::ServiceExt;

    use super::{Server, app};
    use crate::http_client::{Response, request};
    use tempfile::TempDir;

    /// An API of `/api/status`, answering « unknown » to the other paths.
    fn api() -> Router {
        Router::new()
            .route("/api/status", get(|| async { (StatusCode::OK, "status") }))
            .fallback(|| async { (StatusCode::NOT_FOUND, "unknown") })
    }

    /// `app` served on a free port of the local machine, until the sender is used.
    async fn serve(app: Router) -> (SocketAddr, oneshot::Sender<()>, tokio::task::JoinHandle<()>) {
        let server = Server::bind("127.0.0.1", 0).await.unwrap();
        let addr = server.local_addr();
        let (stop, stopped) = oneshot::channel::<()>();
        let task = tokio::spawn(async move {
            server
                .serve(app, async {
                    let _ = stopped.await;
                })
                .await
                .unwrap();
        });
        (addr, stop, task)
    }

    #[tag(integration)]
    #[tokio::test]
    async fn the_api_answers_on_the_port_listened_until_the_shutdown() {
        let (addr, stop, task) = serve(app(api(), None)).await;
        assert!(addr.ip().is_loopback());
        assert_ne!(addr.port(), 0);

        assert_eq!(
            request(addr, "GET", "/api/status").await,
            Response {
                status: 200,
                body: "status".to_owned()
            }
        );

        stop.send(()).unwrap();
        task.await.unwrap();
        assert!(TcpStream::connect(addr).is_err());
    }

    #[tag(integration)]
    #[tokio::test]
    async fn a_host_name_is_resolved() {
        let server = Server::bind("localhost", 0).await.unwrap();
        assert!(server.local_addr().ip().is_loopback());
    }

    #[tag(integration)]
    #[tokio::test]
    async fn a_port_already_used_cannot_be_listened_on() {
        let used = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = used.local_addr().unwrap().port();
        assert!(Server::bind("127.0.0.1", port).await.is_err());
    }

    #[tag(integration)]
    #[tokio::test]
    async fn the_requests_of_the_api_do_not_hold_up_the_runtime() {
        // on the single thread of this runtime, a handler run in place would hold up the
        // other request until its wait ends
        let (sender, receiver) = mpsc::channel::<()>();
        let sender = Arc::new(Mutex::new(sender));
        let receiver = Arc::new(Mutex::new(receiver));
        let api = Router::new()
            .route(
                "/api/wait",
                get(move || async move {
                    let wait = receiver
                        .lock()
                        .unwrap()
                        .recv_timeout(Duration::from_secs(5));
                    wait.map_or("timed out", |()| "released")
                }),
            )
            .route(
                "/api/release",
                get(move || async move {
                    sender.lock().unwrap().send(()).unwrap();
                    "done"
                }),
            );
        let (addr, stop, task) = serve(app(api, None)).await;

        let waiting = tokio::spawn(request(addr, "GET", "/api/wait"));
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(request(addr, "GET", "/api/release").await.body, "done");

        assert_eq!(waiting.await.unwrap().body, "released");
        stop.send(()).unwrap();
        task.await.unwrap();
    }

    #[tag(integration)]
    #[tokio::test]
    async fn a_panic_of_the_api_is_an_internal_error() {
        let api = Router::new().route(
            "/api/status",
            get(|| async {
                panic!("handler");
                #[allow(unreachable_code)]
                ""
            }),
        );
        let (addr, stop, task) = serve(app(api, None)).await;

        let response = request(addr, "GET", "/api/status").await;

        assert_eq!(response.status, 500);
        stop.send(()).unwrap();
        task.await.unwrap();
    }

    #[tag(integration)]
    #[tokio::test]
    async fn without_a_front_end_every_path_goes_to_the_api() {
        let (addr, stop, task) = serve(app(api(), None)).await;

        assert_eq!(request(addr, "GET", "/").await.body, "unknown");
        assert_eq!(request(addr, "GET", "/index.html").await.body, "unknown");

        stop.send(()).unwrap();
        task.await.unwrap();
    }

    #[tag(integration)]
    #[tokio::test]
    async fn the_files_of_the_front_end_are_served_outside_the_api() {
        let web = TempDir::new().expect("temporary folder");
        fs::write(web.path().join("index.html"), "<html>").unwrap();
        fs::create_dir(web.path().join("assets")).unwrap();
        fs::write(web.path().join("assets").join("app.js"), "js").unwrap();
        // a file under `api` is never served: the routes of the API come first
        fs::create_dir(web.path().join("api")).unwrap();
        fs::write(web.path().join("api").join("status"), "file").unwrap();
        let (addr, stop, task) = serve(app(api(), Some(web.path()))).await;

        assert_eq!(
            request(addr, "GET", "/").await,
            Response {
                status: 200,
                body: "<html>".to_owned()
            }
        );
        assert_eq!(request(addr, "GET", "/assets/app.js").await.body, "js");
        assert_eq!(request(addr, "GET", "/api/status").await.body, "status");
        assert_eq!(request(addr, "GET", "/api").await.body, "unknown");
        assert_eq!(
            request(addr, "GET", "/missing.js").await,
            Response {
                status: 404,
                body: "unknown".to_owned()
            }
        );

        stop.send(()).unwrap();
        task.await.unwrap();
    }

    /// The answer of `app` to `GET path`, with the headers `headers`.
    async fn get_from(app: Router, path: &str, headers: &[(&str, &str)]) -> HttpResponse {
        let mut request = Request::get(path);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        app.oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    /// The value of the header `name` of `response`, empty if it has none.
    fn header_of(response: &HttpResponse, name: header::HeaderName) -> String {
        response
            .headers()
            .get(name)
            .map_or_else(String::new, |value| value.to_str().unwrap().to_owned())
    }

    /// The `Cache-Control` header of `response`, if it has one.
    fn cache_control(response: &HttpResponse) -> Option<&str> {
        response
            .headers()
            .get(header::CACHE_CONTROL)
            .map(|value| value.to_str().unwrap())
    }

    /// A front end of an `index.html`, a `favicon.svg` and an `assets/app.js`.
    fn front_end() -> TempDir {
        let web = TempDir::new().expect("temporary folder");
        fs::write(web.path().join("index.html"), "<html>").unwrap();
        fs::write(web.path().join("favicon.svg"), "<svg>").unwrap();
        fs::create_dir(web.path().join("assets")).unwrap();
        fs::write(web.path().join("assets").join("app.js"), "js").unwrap();
        web
    }

    #[tag(unit)]
    #[tokio::test]
    async fn the_entry_page_and_the_files_without_a_hash_are_revalidated_each_time() {
        let web = front_end();
        let app = app(api(), Some(web.path()));

        for path in ["/", "/index.html", "/favicon.svg"] {
            let response = get_from(app.clone(), path, &[]).await;
            assert_eq!(response.status(), StatusCode::OK, "{path}");
            assert_eq!(cache_control(&response), Some("no-cache"), "{path}");
        }
    }

    #[tag(unit)]
    #[tokio::test]
    async fn a_file_of_the_assets_named_by_its_content_is_kept_for_a_year() {
        let web = front_end();

        let response = get_from(app(api(), Some(web.path())), "/assets/app.js", &[]).await;

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            cache_control(&response),
            Some("public, max-age=31536000, immutable")
        );
    }

    #[tag(unit)]
    #[tokio::test]
    async fn an_unchanged_entry_page_is_answered_not_modified_and_still_revalidated() {
        let web = front_end();
        let app = app(api(), Some(web.path()));
        let first = get_from(app.clone(), "/index.html", &[]).await;
        let modified = first.headers()[header::LAST_MODIFIED]
            .to_str()
            .unwrap()
            .to_owned();

        let response = get_from(app, "/index.html", &[("if-modified-since", &modified)]).await;

        assert_eq!(response.status(), StatusCode::NOT_MODIFIED);
        assert_eq!(cache_control(&response), Some("no-cache"));
    }

    #[tag(unit)]
    #[tokio::test]
    async fn a_file_unchanged_since_its_entity_tag_is_not_modified_and_keeps_its_cache_rule() {
        let web = front_end();
        let app = app(api(), Some(web.path()));

        for (path, rule) in [
            ("/", "no-cache"),
            ("/index.html", "no-cache"),
            ("/assets/app.js", "public, max-age=31536000, immutable"),
        ] {
            let first = get_from(app.clone(), path, &[]).await;
            let tag = header_of(&first, header::ETAG);

            let response = get_from(app.clone(), path, &[("if-none-match", &tag)]).await;

            assert_eq!(response.status(), StatusCode::NOT_MODIFIED, "{path}");
            assert_eq!(cache_control(&response), Some(rule), "{path}");
        }
    }

    #[tag(unit)]
    #[tokio::test]
    async fn the_entry_page_of_a_new_build_is_sent_again_even_with_an_older_date() {
        let web = front_end();
        let page = web.path().join("index.html");
        let app = app(api(), Some(web.path()));
        let first = get_from(app.clone(), "/", &[]).await;
        let tag = header_of(&first, header::ETAG);
        let modified = header_of(&first, header::LAST_MODIFIED);
        // a page of the same size, whose file is an hour older
        fs::write(&page, "<HTML>").unwrap();
        let older = SystemTime::now() - Duration::from_secs(3600);
        let file = fs::File::options().write(true).open(&page).unwrap();
        file.set_modified(older).unwrap();

        let known = [
            ("if-none-match", tag.as_str()),
            ("if-modified-since", modified.as_str()),
        ];
        let response = get_from(app, "/", &known).await;

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(cache_control(&response), Some("no-cache"));
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(&body[..], b"<HTML>");
    }

    #[tag(unit)]
    #[tokio::test]
    async fn the_path_of_a_file_followed_by_a_slash_is_unknown() {
        let web = front_end();
        let app = app(api(), Some(web.path()));

        for path in ["/index.html/", "/assets/app.js/"] {
            let response = get_from(app.clone(), path, &[]).await;
            assert_eq!(response.status(), StatusCode::NOT_FOUND, "{path}");
            assert_eq!(cache_control(&response), None, "{path}");
        }
    }

    #[tag(unit)]
    #[tokio::test]
    async fn the_answers_of_the_api_and_the_missing_files_have_no_cache_rule() {
        let web = front_end();
        let app = app(api(), Some(web.path()));

        for path in ["/api/status", "/api", "/missing.js", "/assets/missing.js"] {
            let response = get_from(app.clone(), path, &[]).await;
            assert_eq!(cache_control(&response), None, "{path}");
        }
    }
}
