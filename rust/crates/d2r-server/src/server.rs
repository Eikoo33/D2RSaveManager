//! The HTTP server (port of the embedded Tomcat of Spring): the router of the API, run on the
//! blocking threads, and the files of the compiled front end on the other paths.

use std::convert::Infallible;
use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::path::Path;

use axum::Router;
use axum::extract::Request;
use axum::http::StatusCode;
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
                    files.oneshot(request).await.into_response()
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
    use std::time::Duration;

    use axum::Router;
    use axum::http::StatusCode;
    use axum::routing::get;
    use tokio::sync::oneshot;

    use super::{Server, app};
    use crate::http_client::{Response, request};
    use crate::temp_dir::TempDir;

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

    #[tokio::test]
    async fn a_host_name_is_resolved() {
        let server = Server::bind("localhost", 0).await.unwrap();
        assert!(server.local_addr().ip().is_loopback());
    }

    #[tokio::test]
    async fn a_port_already_used_cannot_be_listened_on() {
        let used = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = used.local_addr().unwrap().port();
        assert!(Server::bind("127.0.0.1", port).await.is_err());
    }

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

    #[tokio::test]
    async fn without_a_front_end_every_path_goes_to_the_api() {
        let (addr, stop, task) = serve(app(api(), None)).await;

        assert_eq!(request(addr, "GET", "/").await.body, "unknown");
        assert_eq!(request(addr, "GET", "/index.html").await.body, "unknown");

        stop.send(()).unwrap();
        task.await.unwrap();
    }

    #[tokio::test]
    async fn the_files_of_the_front_end_are_served_outside_the_api() {
        let web = TempDir::new();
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
}
