//! A minimal HTTP/1.1 client for the tests: one request per connection, closed after the
//! response.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

/// A response: its status and its body.
#[derive(Debug, PartialEq)]
pub(crate) struct Response {
    pub status: u16,
    pub body: String,
}

/// Sends `method path` to `addr`, on a blocking thread.
pub(crate) async fn request(
    addr: SocketAddr,
    method: &'static str,
    path: &'static str,
) -> Response {
    tokio::task::spawn_blocking(move || {
        let mut stream = TcpStream::connect(addr).unwrap();
        write!(
            stream,
            "{method} {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut text = String::new();
        stream.read_to_string(&mut text).unwrap();
        let (head, body) = text.split_once("\r\n\r\n").unwrap();
        Response {
            status: head[9..12].parse().unwrap(),
            body: body.to_owned(),
        }
    })
    .await
    .unwrap()
}
