//! Query-string parameters read into a typed struct by the [`Query`] extractor, like the Java
//! server read them (`@RequestParam` of Spring). Each field of the struct is a parameter, read
//! in the order of the fields (the first refused one answers):
//! - a text field (`String`, required, or `Option<String>`) takes the values of a repeated
//!   parameter joined by commas, an empty value included;
//! - a number or a boolean field ([`number`], [`required_number`], [`boolean`]) takes its
//!   first value, none if empty, and a wrongly typed value is refused with the message of the
//!   Java conversion, untranslated;
//! - a default value is applied by the handler (`unwrap_or`), so that an empty number takes it.
//!
//! ```text
//! #[derive(Deserialize)]
//! struct Paging {
//!     #[serde(default, deserialize_with = "number")]
//!     page: Option<i32>,
//! }
//!
//! fn scans(state: &ApiState, Query(paging): Query<Paging>) -> Result<RunPage<ScanRun>, Failure> {
//!     let page = paging.page.unwrap_or(0);
//!     // ...
//! }
//! ```
//!
//! The variables of the path are read by axum's `Path`.

use std::fmt;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{StatusCode, Uri};
use axum::response::Response;
use d2r_app::error_messages::ErrorCode;
use d2r_app::java_text::{is_java_whitespace, trim as java_trim};
use serde::Deserialize;
use serde::de::value::{MapDeserializer, SeqDeserializer};
use serde::de::{self, DeserializeOwned, Deserializer, IntoDeserializer, Visitor};

use crate::api_error::ErrorBody;
use crate::ports::ApiState;
use crate::router::{json, spring_error};

/// Why a parameter was refused.
#[derive(Debug, PartialEq)]
pub(crate) enum ParamError {
    /// A required parameter is absent (Spring's own `400`, `{ timestamp, status, error, path }`).
    Missing,
    /// A value cannot be converted: the message of the Java conversion (`{ code: BAD_REQUEST,
    /// message }`).
    Invalid(String),
}

impl fmt::Display for ParamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParamError::Missing => f.write_str("a required parameter is missing"),
            ParamError::Invalid(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for ParamError {}

impl de::Error for ParamError {
    fn custom<T: fmt::Display>(message: T) -> Self {
        ParamError::Invalid(message.to_string())
    }

    fn missing_field(_field: &'static str) -> Self {
        ParamError::Missing
    }
}

/// Extractor of the query-string parameters read into the struct `T` (see [`read_query`]); a
/// refused parameter is answered like the former server: a missing one with Spring's own
/// `400`, a wrongly typed one with `{ code: BAD_REQUEST, message }`.
pub(crate) struct Query<T>(pub T);

impl<T: DeserializeOwned + Send> FromRequestParts<ApiState> for Query<T> {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &ApiState) -> Result<Self, Response> {
        let params = read_query(parts.uri.query());
        params
            .map(Query)
            .map_err(|error| refusal(state, &parts.uri, error))
    }
}

/// The answer to the refused parameter of a request to `uri`.
fn refusal(state: &ApiState, uri: &Uri, error: ParamError) -> Response {
    match error {
        ParamError::Missing => spring_error(state, StatusCode::BAD_REQUEST, uri),
        ParamError::Invalid(message) => {
            let body = ErrorBody {
                code: ErrorCode::BadRequest,
                message,
            };
            json(StatusCode::BAD_REQUEST, &body)
        }
    }
}

/// The parameters of `query` (the part after `?`) read into the struct `T`, field by field in
/// their declaration order: a field absent from the query is missing (none for an `Option`),
/// a text field takes its values joined by commas.
pub(crate) fn read_query<T: DeserializeOwned>(query: Option<&str>) -> Result<T, ParamError> {
    let pairs = form_urlencoded::parse(query.unwrap_or_default().as_bytes());
    T::deserialize(QueryString(pairs.into_owned().collect()))
}

/// The decoded parameters of a query string, in their order.
struct QueryString(Vec<(String, String)>);

impl<'de> Deserializer<'de> for QueryString {
    type Error = ParamError;

    /// Parameters are only read into a struct.
    fn deserialize_any<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, ParamError> {
        Err(ParamError::Invalid(
            "parameters are read into a struct".to_owned(),
        ))
    }

    /// The parameters named like the `fields` of the struct, in the order of its fields.
    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, ParamError> {
        let present = fields.iter().filter_map(|field| {
            let values: Vec<String> = self
                .0
                .iter()
                .filter(|(name, _)| name == field)
                .map(|(_, value)| value.clone())
                .collect();
            (!values.is_empty()).then_some((*field, Values(values)))
        });
        visitor.visit_map(MapDeserializer::new(present))
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf
        option unit unit_struct newtype_struct seq tuple tuple_struct map enum identifier
        ignored_any
    }
}

/// The values of a parameter present in the query string, in their order.
struct Values(Vec<String>);

impl IntoDeserializer<'_, ParamError> for Values {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

impl<'de> Deserializer<'de> for Values {
    type Error = ParamError;

    /// A text: the values joined by commas.
    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, ParamError> {
        visitor.visit_string(self.0.join(","))
    }

    /// The values, in their order.
    fn deserialize_seq<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, ParamError> {
        visitor.visit_seq(SeqDeserializer::new(self.0.into_iter()))
    }

    /// Present, so some.
    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, ParamError> {
        visitor.visit_some(self)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf
        unit unit_struct newtype_struct tuple tuple_struct map struct enum identifier
        ignored_any
    }
}

/// A number parameter (`#[serde(default, deserialize_with = "number")]`): its first value read
/// like Spring, none if empty.
pub(crate) fn number<'de, D: Deserializer<'de>>(values: D) -> Result<Option<i32>, D::Error> {
    let first = first_value(values)?;
    first
        .map(|value| parse_int(&value).map_err(de::Error::custom))
        .transpose()
}

/// A required number parameter (`#[serde(deserialize_with = "required_number")]`): missing if
/// its first value is empty.
pub(crate) fn required_number<'de, D: Deserializer<'de>>(values: D) -> Result<i32, D::Error> {
    number(values)?.ok_or_else(|| de::Error::missing_field("number"))
}

/// A boolean parameter (`#[serde(default, deserialize_with = "boolean")]`): its first value
/// read like Spring, none if empty or blank.
pub(crate) fn boolean<'de, D: Deserializer<'de>>(values: D) -> Result<Option<bool>, D::Error> {
    match first_value(values)? {
        Some(value) => parse_bool(&value).map_err(de::Error::custom),
        None => Ok(None),
    }
}

/// The first value of a parameter, none if empty.
fn first_value<'de, D: Deserializer<'de>>(values: D) -> Result<Option<String>, D::Error> {
    let values = Vec::<String>::deserialize(values)?;
    Ok(values.into_iter().next().filter(|value| !value.is_empty()))
}

/// A number like Spring's `NumberUtils.parseNumber`: all the whitespace removed, then
/// `Integer.decode` for a hexadecimal value (`0x1F`, `0X1F`, `#1F`, after an optional `-`),
/// `Integer.valueOf` otherwise; the error is the message of the Java exception.
fn parse_int(source: &str) -> Result<i32, String> {
    let trimmed: String = source.chars().filter(|c| !is_java_whitespace(*c)).collect();
    let unsigned = trimmed.strip_prefix('-').unwrap_or(&trimmed);
    let hex = ["0x", "0X", "#"]
        .iter()
        .find_map(|prefix| unsigned.strip_prefix(prefix));
    match hex {
        None => java_parse_int(&trimmed, 10),
        Some(digits) if digits.starts_with(['-', '+']) => {
            Err("Sign character in wrong position".to_owned())
        }
        Some(digits) => {
            let sign = if unsigned.len() < trimmed.len() {
                "-"
            } else {
                ""
            };
            java_parse_int(&format!("{sign}{digits}"), 16)
        }
    }
}

/// `Integer.parseInt(text, radix)` of Java, the digits in ASCII.
fn java_parse_int(text: &str, radix: u32) -> Result<i32, String> {
    let error = || {
        let radix = if radix == 10 {
            String::new()
        } else {
            format!(" under radix {radix}")
        };
        format!("For input string: \"{text}\"{radix}")
    };
    let (negative, digits) = match text.strip_prefix('-') {
        Some(digits) => (true, digits),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    if digits.is_empty() {
        return Err(error());
    }
    let mut value: i64 = 0;
    for c in digits.chars() {
        let digit = c.to_digit(radix).ok_or_else(error)?;
        value = value * i64::from(radix) + i64::from(digit);
        if value > 1 << 31 {
            return Err(error());
        }
    }
    i32::try_from(if negative { -value } else { value }).map_err(|_| error())
}

/// A boolean like Spring's `StringToBooleanConverter`: trimmed, case ignored, `true`, `on`,
/// `yes`, `1` or `false`, `off`, `no`, `0`; none if blank.
fn parse_bool(source: &str) -> Result<Option<bool>, String> {
    match java_trim(source).to_lowercase().as_str() {
        "" => Ok(None),
        "true" | "on" | "yes" | "1" => Ok(Some(true)),
        "false" | "off" | "no" | "0" => Ok(Some(false)),
        _ => Err(format!("Invalid boolean value [{source}]")),
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::{ParamError, boolean, number, parse_bool, parse_int, read_query, required_number};

    /// Text parameters: optional, and required.
    #[derive(Debug, Deserialize, PartialEq)]
    struct Texts {
        folder: Option<String>,
        name: String,
    }

    #[test]
    fn texts_are_decoded_their_repeated_values_joined_and_a_required_one_may_be_empty() {
        let texts = |folder: Option<&str>, name: &str| Texts {
            folder: folder.map(str::to_owned),
            name: name.to_owned(),
        };
        let cases = [
            ("name=a+b%20c&x=1", texts(None, "a b c")),
            ("folder=a&name=%C3%A9&folder=b", texts(Some("a,b"), "é")),
            ("folder=&name=", texts(Some(""), "")),
            ("folder&name", texts(Some(""), "")),
        ];
        for (query, expected) in cases {
            assert_eq!(read_query(Some(query)), Ok(expected), "{query}");
        }
        assert_eq!(
            read_query::<Texts>(Some("folder=a")),
            Err(ParamError::Missing)
        );
        assert_eq!(read_query::<Texts>(None), Err(ParamError::Missing));
    }

    fn invalid(message: &str) -> ParamError {
        ParamError::Invalid(message.to_owned())
    }

    /// Typed parameters, optional.
    #[derive(Debug, Default, Deserialize, PartialEq)]
    #[serde(rename_all = "camelCase")]
    struct Typed {
        #[serde(default, deserialize_with = "boolean")]
        ethereal: Option<bool>,
        #[serde(default, deserialize_with = "number")]
        min_sockets: Option<i32>,
    }

    #[test]
    fn a_typed_parameter_takes_its_first_value_none_if_absent_or_empty() {
        let typed = |ethereal, min_sockets| Typed {
            ethereal,
            min_sockets,
        };
        let cases = [
            ("", typed(None, None)),
            ("ethereal=&minSockets=", typed(None, None)),
            ("ethereal=%20&minSockets=&minSockets=4", typed(None, None)),
            (
                "minSockets=4&minSockets=x&ethereal=Yes&ethereal=x",
                typed(Some(true), Some(4)),
            ),
            ("ethereal=off&minSockets=0x1F", typed(Some(false), Some(31))),
        ];
        for (query, expected) in cases {
            assert_eq!(read_query(Some(query)), Ok(expected), "{query}");
        }
    }

    #[test]
    fn a_wrongly_typed_parameter_is_refused_in_the_order_of_the_fields() {
        let refused = [
            ("minSockets=abc", r#"For input string: "abc""#),
            ("ethereal=maybe", "Invalid boolean value [maybe]"),
            (
                "minSockets=abc&ethereal=maybe",
                "Invalid boolean value [maybe]",
            ),
        ];
        for (query, message) in refused {
            assert_eq!(
                read_query::<Typed>(Some(query)),
                Err(invalid(message)),
                "{query}"
            );
        }
    }

    /// A required number.
    #[derive(Debug, Deserialize, PartialEq)]
    struct Required {
        #[serde(deserialize_with = "required_number")]
        id: i32,
    }

    #[test]
    fn a_required_number_is_missing_when_absent_or_empty_and_refused_when_blank() {
        let id = |query| read_query::<Required>(Some(query)).map(|required| required.id);
        assert_eq!(id(""), Err(ParamError::Missing));
        assert_eq!(id("id="), Err(ParamError::Missing));
        assert_eq!(id("id=275&id=x"), Ok(275));
        assert_eq!(id("id=%20"), Err(invalid(r#"For input string: """#)));
    }

    #[test]
    fn parameters_are_only_read_into_a_struct() {
        assert_eq!(
            read_query::<String>(Some("q=ring")),
            Err(invalid("parameters are read into a struct"))
        );
    }

    #[test]
    fn a_refused_parameter_tells_why() {
        let missing = ParamError::Missing.to_string();
        assert_eq!(missing, "a required parameter is missing");
        assert_eq!(
            invalid("Invalid boolean value [x]").to_string(),
            "Invalid boolean value [x]"
        );
    }

    #[test]
    fn a_decimal_number_is_read_like_integer_value_of() {
        assert_eq!(parse_int("275"), Ok(275));
        assert_eq!(parse_int("+7"), Ok(7));
        assert_eq!(parse_int("-3"), Ok(-3));
        assert_eq!(parse_int("010"), Ok(10));
        assert_eq!(parse_int("2147483647"), Ok(i32::MAX));
        assert_eq!(parse_int("-2147483648"), Ok(i32::MIN));
        let refused = [
            "",
            "-",
            "+",
            "2147483648",
            "-2147483649",
            "1.5",
            "1e3",
            "99999999999",
        ];
        // far beyond an i64 too
        let beyond = "123456789012345678901234567890";
        for refused in refused.into_iter().chain([beyond]) {
            assert_eq!(
                parse_int(refused),
                Err(format!("For input string: \"{refused}\"")),
                "{refused}"
            );
        }
    }

    #[test]
    fn all_the_whitespace_is_removed_first() {
        assert_eq!(parse_int(" 1 2\t"), Ok(12));
        assert_eq!(parse_int("\u{2003}5\u{1F}"), Ok(5));
        // not whitespace for Java: the non-breaking space
        assert_eq!(
            parse_int("5\u{A0}"),
            Err("For input string: \"5\u{A0}\"".to_owned())
        );
        assert_eq!(parse_int(" x "), Err(r#"For input string: "x""#.to_owned()));
    }

    #[test]
    fn a_hexadecimal_number_is_read_like_integer_decode() {
        assert_eq!(parse_int("0x1F"), Ok(31));
        assert_eq!(parse_int("0Xff"), Ok(255));
        assert_eq!(parse_int("#10"), Ok(16));
        assert_eq!(parse_int("-0x10"), Ok(-16));
        assert_eq!(parse_int("0x7fffffff"), Ok(i32::MAX));
        assert_eq!(parse_int("-0x80000000"), Ok(i32::MIN));
        // `+` is not a prefix of a hexadecimal value for Spring: read as a decimal one
        assert_eq!(
            parse_int("+0x10"),
            Err(r#"For input string: "+0x10""#.to_owned())
        );
        let refused = [
            ("0x", r#"For input string: "" under radix 16"#),
            ("-#", r#"For input string: "-" under radix 16"#),
            ("0xZZ", r#"For input string: "ZZ" under radix 16"#),
            ("-0xZZ", r#"For input string: "-ZZ" under radix 16"#),
            (
                "0x80000000",
                r#"For input string: "80000000" under radix 16"#,
            ),
            ("0x-1", "Sign character in wrong position"),
            ("#+1", "Sign character in wrong position"),
        ];
        for (source, message) in refused {
            assert_eq!(parse_int(source), Err(message.to_owned()), "{source}");
        }
    }

    #[test]
    fn a_boolean_is_read_like_spring() {
        for yes in ["true", "TRUE", " on ", "Yes", "1"] {
            assert_eq!(parse_bool(yes), Ok(Some(true)), "{yes}");
        }
        for no in ["false", "Off", "no", "0"] {
            assert_eq!(parse_bool(no), Ok(Some(false)), "{no}");
        }
        assert_eq!(parse_bool(""), Ok(None));
        assert_eq!(parse_bool(" \t"), Ok(None));
        assert_eq!(
            parse_bool(" maybe"),
            Err("Invalid boolean value [ maybe]".to_owned())
        );
        assert_eq!(parse_bool("2"), Err("Invalid boolean value [2]".to_owned()));
    }
}
