//! A minimal HTTP client on `127.0.0.1`: one HTTP/1.0 request per connection (so that the
//! server neither keeps it open nor sends its body in chunks), the body read until the server
//! closes it.

use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

use super::{Http, Response};

/// Longest wait for a connection: on Windows, a refused connection to a local port only fails
/// after about two seconds, which would blur the measured start-up.
const CONNECT_TIMEOUT: Duration = Duration::from_millis(25);

/// Longest wait for a response: a full scan of many saves.
const READ_TIMEOUT: Duration = Duration::from_secs(600);

/// Sends the requests over TCP to `127.0.0.1`.
pub(super) struct TcpHttp;

impl Http for TcpHttp {
    fn request(&self, method: &str, port: u16, path: &str) -> Result<Response, String> {
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        let exchange = || -> std::io::Result<Vec<u8>> {
            let mut stream = TcpStream::connect_timeout(&address, CONNECT_TIMEOUT)?;
            stream.set_read_timeout(Some(READ_TIMEOUT))?;
            let request = format!(
                "{method} {path} HTTP/1.0\r\nHost: {address}\r\nContent-Length: 0\r\n\
                 Connection: close\r\n\r\n"
            );
            stream.write_all(request.as_bytes())?;
            let mut response = Vec::new();
            stream.read_to_end(&mut response)?;
            Ok(response)
        };
        let response = exchange().map_err(|error| error.to_string())?;
        let response = String::from_utf8_lossy(&response);
        let (head, body) = response.split_once("\r\n\r\n").unwrap_or_default();
        head.split(' ')
            .nth(1)
            .and_then(|status| status.parse().ok())
            .map(|status| Response {
                status,
                body: body.to_string(),
            })
            .ok_or_else(|| "malformed HTTP response".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::thread;

    use d2r_test_tag::tag;

    use crate::fakes::ClosedPort;

    /// A local server answering `response` to one request, on an ephemeral port; the thread
    /// returns the request received.
    fn serve(response: &'static str) -> (u16, thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = Vec::new();
            let mut buffer = [0; 1024];
            while !request.ends_with(b"\r\n\r\n") {
                let read = stream.read(&mut buffer).unwrap();
                request.extend_from_slice(&buffer[..read]);
            }
            stream.write_all(response.as_bytes()).unwrap();
            String::from_utf8(request).unwrap()
        });
        (port, handle)
    }

    #[tag(unit)]
    #[test]
    fn the_status_and_the_body_of_the_response_are_returned() {
        let (port, server) =
            serve("HTTP/1.1 503 Service Unavailable\r\nContent-Length: 6\r\n\r\nno\r\n\r\nno");
        assert_eq!(
            TcpHttp.request("POST", port, "/api/rescan"),
            Ok(Response {
                status: 503,
                body: "no\r\n\r\nno".to_string()
            })
        );
        assert_eq!(
            server.join().unwrap(),
            format!(
                "POST /api/rescan HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\nContent-Length: 0\r\n\
                 Connection: close\r\n\r\n"
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_closed_port_fails_within_the_connection_timeout() {
        let closed = ClosedPort::new();
        let start = std::time::Instant::now();
        assert!(TcpHttp.request("GET", closed.port, "/api/status").is_err());
        assert!(
            start.elapsed() < Duration::from_secs(1),
            "{:?}",
            start.elapsed()
        );
    }

    #[tag(unit)]
    #[test]
    fn a_response_without_a_status_is_an_error() {
        for response in [
            "",
            "HTTP/1.1 200 OK\r\n",
            "HTTP/1.1\r\n\r\n",
            "HTTP/1.1 OK\r\n\r\n",
        ] {
            let (port, server) = serve(response);
            assert_eq!(
                TcpHttp.request("GET", port, "/api/status"),
                Err("malformed HTTP response".to_string()),
                "{response:?}"
            );
            server.join().unwrap();
        }
    }
}
