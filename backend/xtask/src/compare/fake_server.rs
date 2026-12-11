//! Hand-written fake HTTP server for the tests of `compare`: listens on an ephemeral port of
//! 127.0.0.1, records each request (head and body) and answers it with bytes chosen by the test;
//! and the helpers of the tests built on it.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

use crate::compare::Server;

/// A server answering each connection with `answer(<request target>)`, then closing it.
pub(super) struct FakeServer {
    /// `127.0.0.1:<port>`.
    pub authority: String,
    requests: Arc<Mutex<Vec<String>>>,
}

impl FakeServer {
    pub(super) fn start(answer: impl Fn(&str) -> Vec<u8> + Send + 'static) -> Self {
        FakeServer::serve(move |_, target, _| answer(target))
    }

    /// A server answering each connection with `answer(<method>, <request target>, <body>)`,
    /// then closing it.
    pub(super) fn serve(answer: impl Fn(&str, &str, &str) -> Vec<u8> + Send + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let authority = listener.local_addr().unwrap().to_string();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&requests);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut reader = BufReader::new(&stream);
                let mut head = String::new();
                while !head.ends_with("\r\n\r\n") {
                    reader.read_line(&mut head).unwrap();
                }
                let length = head
                    .lines()
                    .find_map(|line| line.strip_prefix("Content-Length: "))
                    .map_or(0, |length| length.parse().unwrap());
                let mut body = vec![0; length];
                reader.read_exact(&mut body).unwrap();
                let line: Vec<String> = head.split(' ').take(2).map(str::to_owned).collect();
                let body = String::from_utf8(body).unwrap();
                recorded.lock().unwrap().push(head + &body);
                stream
                    .write_all(&answer(&line[0], &line[1], &body))
                    .unwrap();
            }
        });
        FakeServer {
            authority,
            requests,
        }
    }

    /// The requests received so far (head and body), in order.
    pub(super) fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
    }
}

/// A response with a JSON body.
pub(super) fn json_response(status: u16, body: &Value) -> Vec<u8> {
    format!("HTTP/1.1 {status} Status\r\nContent-Type: application/json\r\n\r\n{body}").into_bytes()
}

/// A server whose saves folder is `saves_dir` and that answers the other requests with
/// `answer(<request target>)`.
pub(super) fn server(saves_dir: &'static str, answer: fn(&str) -> Vec<u8>) -> FakeServer {
    FakeServer::start(move |target| {
        if target == "/api/settings" {
            json_response(200, &json!({ "language": "en", "savesDir": saves_dir }))
        } else {
            answer(target)
        }
    })
}

/// Answers `{ "target": <request target> }`.
pub(super) fn echo(target: &str) -> Vec<u8> {
    json_response(200, &json!({ "target": target }))
}

/// The server `fake`, to compare.
pub(super) fn of(fake: &FakeServer) -> Server {
    Server {
        authority: fake.authority.clone(),
    }
}

/// The requests received by `fake` after its settings: method, target and body.
pub(super) fn sent(fake: &FakeServer) -> Vec<String> {
    fake.requests()[1..]
        .iter()
        .map(|request| {
            let (head, body) = request.split_once("\r\n\r\n").unwrap();
            let line: Vec<&str> = head.split(' ').take(2).collect();
            format!("{} {body}", line.join(" ")).trim_end().to_owned()
        })
        .collect()
}

/// A server on the saves `saves_dir` whose languages start at `languages` (interface, items) and
/// follow `PUT /api/settings`; it gives them in `GET /api/settings` and `GET /api/status`, and
/// answers the other requests with `data(<"language/itemLanguage">, <request target>)`.
pub(super) fn multilingual(
    saves_dir: &'static str,
    languages: (&str, &str),
    data: fn(&str, &str) -> Vec<u8>,
) -> FakeServer {
    let languages = Mutex::new((languages.0.to_owned(), languages.1.to_owned()));
    FakeServer::serve(move |method, target, body| {
        let mut languages = languages.lock().unwrap();
        if method == "PUT" {
            let update: Value = serde_json::from_str(body).unwrap();
            *languages = (
                update["language"].as_str().unwrap().to_owned(),
                update["itemLanguage"].as_str().unwrap().to_owned(),
            );
        }
        let (language, item_language) = &*languages;
        match target {
            "/api/settings" => json_response(
                200,
                &json!({ "savesDir": saves_dir, "language": language, "itemLanguage": item_language }),
            ),
            "/api/status" => json_response(
                200,
                &json!({ "language": language, "itemLanguage": item_language }),
            ),
            _ => data(&format!("{language}/{item_language}"), target),
        }
    })
}
