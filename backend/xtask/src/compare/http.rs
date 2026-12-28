//! Minimal HTTP client of `compare`, on `std::net`: one request per connection, sent in
//! HTTP/1.0 so that the response is neither chunked nor kept alive (its body ends with the
//! connection).

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

/// Longest wait for a response.
const TIMEOUT: Duration = Duration::from_secs(60);

/// End of the head of a response.
const HEAD_END: &[u8] = b"\r\n\r\n";

/// A response as received.
#[derive(Debug, PartialEq)]
pub(super) struct Response {
    pub status: u16,
    /// `Content-Type` header, if any.
    pub content_type: Option<String>,
    pub body: Vec<u8>,
}

/// `method target` on the server at `authority` (`host:port`), with the JSON `body` if any, or
/// why there is no response.
pub(super) fn send(
    authority: &str,
    method: &str,
    target: &str,
    body: Option<&str>,
) -> Result<Response, String> {
    let failure = |error: std::io::Error| format!("{authority}: {error}");
    let mut stream = TcpStream::connect(authority).map_err(failure)?;
    stream.set_read_timeout(Some(TIMEOUT)).map_err(failure)?;
    let end_of_head = match body {
        Some(body) => format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        ),
        None => "\r\n".to_owned(),
    };
    write!(
        stream,
        "{method} {target} HTTP/1.0\r\nHost: {authority}\r\nConnection: close\r\n{end_of_head}"
    )
    .map_err(failure)?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).map_err(failure)?;
    parse(&raw).ok_or_else(|| format!("{authority}: malformed HTTP response"))
}

/// `GET target` on the server at `authority` (`host:port`), or why there is no response.
pub(super) fn get(authority: &str, target: &str) -> Result<Response, String> {
    send(authority, "GET", target, None)
}

/// The response whose bytes are `raw`, if they are one.
fn parse(raw: &[u8]) -> Option<Response> {
    let end = raw
        .windows(HEAD_END.len())
        .position(|window| window == HEAD_END)?;
    let head = std::str::from_utf8(&raw[..end]).ok()?;
    let (status_line, headers) = head.split_once("\r\n").unwrap_or((head, ""));
    let status = status_line.split(' ').nth(1)?.parse().ok()?;
    let content_type = headers
        .split("\r\n")
        .filter_map(|header| header.split_once(':'))
        .find(|(name, _)| name.eq_ignore_ascii_case("content-type"))
        .map(|(_, value)| value.trim().to_owned());
    Some(Response {
        status,
        content_type,
        body: raw[end + HEAD_END.len()..].to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::*;
    use crate::compare::fake_server::FakeServer;
    use crate::fakes::ClosedPort;

    fn serving(raw: &'static [u8]) -> FakeServer {
        FakeServer::start(move |_| raw.to_vec())
    }

    #[tag(unit)]
    #[test]
    fn a_response_is_read_with_its_status_content_type_and_body() {
        let server = serving(
            b"HTTP/1.1 404 Not Found\r\nContent-Length: 7\r\ncontent-type:  application/json \r\n\r\n{\"a\":1}",
        );
        assert_eq!(
            get(&server.authority, "/api/x?q=a%20b"),
            Ok(Response {
                status: 404,
                content_type: Some("application/json".to_owned()),
                body: b"{\"a\":1}".to_vec(),
            })
        );
        assert_eq!(
            server.requests(),
            [format!(
                "GET /api/x?q=a%20b HTTP/1.0\r\nHost: {}\r\nConnection: close\r\n\r\n",
                server.authority
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_request_is_sent_with_its_method_and_its_json_body() {
        let server = serving(b"HTTP/1.1 200 OK\r\n\r\n");
        assert!(send(&server.authority, "PUT", "/api/settings", Some("{\"é\":1}")).is_ok());
        assert!(send(&server.authority, "DELETE", "/api/folders/a", None).is_ok());
        assert_eq!(
            server.requests(),
            [
                format!(
                    "PUT /api/settings HTTP/1.0\r\nHost: {}\r\nConnection: close\r\n\
                     Content-Type: application/json\r\nContent-Length: 8\r\n\r\n{{\"é\":1}}",
                    server.authority
                ),
                format!(
                    "DELETE /api/folders/a HTTP/1.0\r\nHost: {}\r\nConnection: close\r\n\r\n",
                    server.authority
                )
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_response_without_content_type_or_body_has_none() {
        let server = serving(b"HTTP/1.0 204 No Content\r\nServer: fake\r\n\r\n");
        assert_eq!(
            get(&server.authority, "/"),
            Ok(Response {
                status: 204,
                content_type: None,
                body: Vec::new(),
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn a_server_that_does_not_listen_is_reported() {
        let closed = ClosedPort::new();
        let authority = closed.authority();
        let error = get(&authority, "/").unwrap_err();
        assert!(error.starts_with(&format!("{authority}: ")), "{error}");
    }

    #[tag(unit)]
    #[test]
    fn a_response_that_is_not_http_is_reported() {
        for raw in [
            &b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\n"[..],
            b"HTTP/1.1\r\n\r\n",
            b"HTTP/1.1 OK 200\r\n\r\n",
            b"HTTP/1.1 200 \xff\r\n\r\n",
        ] {
            let server = serving(raw);
            assert_eq!(
                get(&server.authority, "/"),
                Err(format!("{}: malformed HTTP response", server.authority)),
                "{raw:?}"
            );
        }
    }
}
