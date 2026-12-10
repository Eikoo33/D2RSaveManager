//! The body of a request read like Spring's `@RequestBody`, its JSON read strictly by serde.
//!
//! A route that takes a body is declared with [`Handler::Body`](super::Handler::Body): its
//! handler receives the [`RequestBody`] and reads it with [`json_body`], whose refusal becomes
//! Spring's own error through `?` (`Failure` implements `From<BodyError>`):
//!
//! ```text
//! #[derive(Deserialize)]
//! #[serde(rename_all = "camelCase")]
//! struct FolderBody {
//!     name: Option<String>,
//!     new_name: Option<String>,
//! }
//!
//! fn create_folder(state: &ApiState, _params: &Params, body: &RequestBody) -> Result<Value, Failure> {
//!     let body: FolderBody = json_body(body)?;
//!     // ...
//! }
//! ```
//!
//! The body is a JSON object (a Java `record`): each field is an `Option`, absent or `null`
//! being none, and the unknown fields are ignored, like the Java server. Unlike Jackson, the
//! values are not coerced (user decision, 2026-12-09): a text for a number or a boolean, a
//! number or a boolean for a text, a decimal for an integer, a repeated field are refused
//! with Spring's `400`.

use axum::body::Bytes;
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, HeaderValue};
use serde::de::DeserializeOwned;

/// The body of a request, as received.
pub(crate) struct RequestBody {
    /// Headers of the request (`Content-Type`).
    pub headers: HeaderMap,
    /// Bytes of the body, empty if there is none.
    pub bytes: Bytes,
}

/// Why a body was refused.
#[derive(Debug, PartialEq)]
pub(crate) enum BodyError {
    /// Missing, malformed or of the wrong type: Spring's own `400`.
    Unreadable,
    /// Not of a JSON type: Spring's own `415`.
    UnsupportedMediaType,
}

/// The UTF-8 byte order mark, skipped by Jackson.
const BYTE_ORDER_MARK: &[u8] = "\u{FEFF}".as_bytes();

/// The body of `request` read as `T`, like Spring: a body that is not declared JSON is
/// unsupported (`415`), except a missing body without Content-Type, which is unreadable
/// (`400`) like a missing, malformed or wrongly typed JSON body.
pub(crate) fn json_body<T: DeserializeOwned>(request: &RequestBody) -> Result<T, BodyError> {
    match request.headers.get(CONTENT_TYPE) {
        None if request.bytes.is_empty() => return Err(BodyError::Unreadable),
        Some(content_type) if is_json(content_type) => {}
        _ => return Err(BodyError::UnsupportedMediaType),
    }
    let bytes = request.bytes.strip_prefix(BYTE_ORDER_MARK);
    let bytes = bytes.unwrap_or(&request.bytes);
    serde_json::from_slice(bytes).map_err(|_| BodyError::Unreadable)
}

/// Whether `content_type` is a JSON type, like the Jackson converter of Spring:
/// `application/json` or `application/*+json`, case ignored, parameters too.
fn is_json(content_type: &HeaderValue) -> bool {
    let Ok(content_type) = content_type.to_str() else {
        return false;
    };
    let essence = content_type.split(';').next().unwrap_or_default();
    let essence = essence.trim().to_ascii_lowercase();
    essence == "application/json"
        || essence
            .strip_prefix("application/")
            .is_some_and(|subtype| subtype.ends_with("+json"))
}

#[cfg(test)]
mod tests {
    use axum::body::Bytes;
    use axum::http::header::CONTENT_TYPE;
    use axum::http::{HeaderMap, HeaderValue};
    use serde::Deserialize;

    use super::{BodyError, RequestBody, json_body};

    /// A body of the tests.
    #[derive(Debug, Default, Deserialize, PartialEq)]
    #[serde(rename_all = "camelCase")]
    struct Folder {
        name: Option<String>,
        new_name: Option<String>,
        count: Option<i32>,
        force: Option<bool>,
    }

    /// A request whose body is `body`, of Content-Type `content_type` (none if absent).
    fn request(content_type: Option<&str>, body: &[u8]) -> RequestBody {
        let mut headers = HeaderMap::new();
        if let Some(content_type) = content_type {
            headers.insert(CONTENT_TYPE, content_type.parse().unwrap());
        }
        RequestBody {
            headers,
            bytes: Bytes::copy_from_slice(body),
        }
    }

    fn read(content_type: Option<&str>, body: &str) -> Result<Folder, BodyError> {
        json_body(&request(content_type, body.as_bytes()))
    }

    fn read_json(body: &str) -> Result<Folder, BodyError> {
        read(Some("application/json"), body)
    }

    #[test]
    fn a_json_object_is_read_its_unknown_fields_ignored() {
        assert_eq!(
            read_json(r#"{"name":"Archive","newName":null,"count":-3,"force":true,"x":[1]}"#),
            Ok(Folder {
                name: Some("Archive".to_owned()),
                new_name: None,
                count: Some(-3),
                force: Some(true),
            })
        );
    }

    #[test]
    fn a_body_that_is_not_declared_json_is_refused_as_unsupported() {
        // `curl -X PUT /api/settings` on the Java server: 415 without Content-Type or with
        // another one, even if the body is valid JSON or empty
        for (content_type, body) in [
            (None, "{}"),
            (Some("text/plain"), "{}"),
            (Some("text/plain"), ""),
            (Some("application/xml"), "{}"),
            (Some("application/jsonx"), "{}"),
            (Some("not a type"), "{}"),
        ] {
            assert_eq!(
                read(content_type, body),
                Err(BodyError::UnsupportedMediaType),
                "{content_type:?} {body:?}"
            );
        }
        let mut latin = request(None, b"{}");
        let value = HeaderValue::from_bytes(b"application/json\xE9").unwrap();
        latin.headers.insert(CONTENT_TYPE, value);
        assert_eq!(
            json_body::<Folder>(&latin),
            Err(BodyError::UnsupportedMediaType)
        );
    }

    #[test]
    fn a_json_type_is_recognized_whatever_its_case_parameters_and_suffix() {
        for content_type in [
            "application/json",
            "APPLICATION/Json",
            "application/json;charset=UTF-8",
            "application/json ; charset=utf-8",
            "application/problem+json",
        ] {
            assert_eq!(
                read(Some(content_type), "{}"),
                Ok(Folder::default()),
                "{content_type}"
            );
        }
    }

    #[test]
    fn a_missing_body_is_unreadable_with_or_without_content_type() {
        // `PUT /api/settings` without body on the Java server: 400, not 415, even without
        // Content-Type
        assert_eq!(
            read(Some("application/json"), ""),
            Err(BodyError::Unreadable)
        );
        assert_eq!(read(None, ""), Err(BodyError::Unreadable));
    }

    #[test]
    fn a_malformed_body_or_one_that_is_not_an_object_is_unreadable() {
        // golden `api/en/error-settings-malformed-json.json` (`{`), and the Java server on the
        // others
        for body in [
            "{",
            "  ",
            "null",
            "[]",
            "5",
            "\"x\"",
            "{} x",
            "{}{}",
            "{/*c*/}",
            "{'name':'a'}",
            r#"{"count":07}"#,
            r#"{"count":NaN}"#,
            r#"{"count":2147483648}"#,
            r#"{"name":["a"]}"#,
            r#"{"name":{}}"#,
        ] {
            assert_eq!(read_json(body), Err(BodyError::Unreadable), "{body}");
        }
        let invalid_utf8 = request(Some("application/json"), b"{\"name\":\"\xff\"}");
        assert_eq!(
            json_body::<Folder>(&invalid_utf8),
            Err(BodyError::Unreadable)
        );
    }

    #[test]
    fn a_value_is_not_coerced_to_the_type_of_its_field_unlike_jackson() {
        // deviations decided on 2026-12-09: Jackson accepted all of these
        for body in [
            r#"{"count":"30"}"#,
            r#"{"count":""}"#,
            r#"{"count":1.5}"#,
            r#"{"count":1e1}"#,
            r#"{"count":true}"#,
            r#"{"name":12}"#,
            r#"{"name":true}"#,
            r#"{"force":"true"}"#,
            r#"{"force":1}"#,
            r#"{"name":"a","name":"b"}"#,
        ] {
            assert_eq!(read_json(body), Err(BodyError::Unreadable), "{body}");
        }
    }

    #[test]
    fn a_leading_byte_order_mark_is_skipped() {
        assert_eq!(
            read_json("\u{FEFF}{\"name\":\"a\"}"),
            Ok(Folder {
                name: Some("a".to_owned()),
                ..Folder::default()
            })
        );
    }
}
