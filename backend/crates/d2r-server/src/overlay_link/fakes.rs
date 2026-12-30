//! An overlay played by a test: the end of the named pipe that receives the orders.

use std::future::Future;
use std::path::Path;
use std::time::Duration;

use tokio::io::AsyncReadExt;
use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};

use super::{lock, pipe_name};

/// Runs `future` on a runtime of the current thread.
pub(crate) fn on_runtime<T>(future: impl Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(future)
}

/// The pipe that the overlay of `data_dir` listens on.
pub(crate) fn listening(data_dir: &Path) -> NamedPipeServer {
    ServerOptions::new()
        .create(pipe_name(data_dir).unwrap())
        .unwrap()
}

/// What the next client of `pipe` writes, until it closes.
pub(crate) async fn written(mut pipe: NamedPipeServer) -> Vec<u8> {
    pipe.connect().await.unwrap();
    let mut message = vec![];
    pipe.read_to_end(&mut message).await.unwrap();
    message
}

/// The order that `action` sends to an overlay that runs on `data_dir` and listens.
pub(crate) fn order_sent_by(data_dir: &Path, action: impl FnOnce()) -> String {
    let _overlay = lock(data_dir).unwrap().unwrap();
    on_runtime(async {
        let pipe = listening(data_dir);
        action();
        let message = tokio::time::timeout(Duration::from_secs(5), written(pipe))
            .await
            .expect("an order");
        String::from_utf8(message).unwrap()
    })
}

/// Runs `action` while an overlay runs on `data_dir` whose pipe refuses every order.
pub(crate) fn refusing_orders(data_dir: &Path, action: impl FnOnce()) {
    let _overlay = lock(data_dir).unwrap().unwrap();
    on_runtime(async {
        let _read_only = ServerOptions::new()
            .access_inbound(false)
            .create(pipe_name(data_dir).unwrap())
            .unwrap();
        action();
    });
}
