//! Query-string parameters read into a typed struct by the [`Query`] extractor, like the Java
//! server read them (`@RequestParam` of Spring). Each field of the struct is a parameter, read
//! in the order of the fields (the first refused one answers):
//! - a text field (`String`, required, or `Option<String>`) takes the values of a repeated
//!   parameter joined by commas, an empty value included;
//! - a number or a boolean field ([`number`], [`required_number`], [`boolean`]) takes its
//!   first value, none if empty: a decimal integer (surrounding whitespace ignored) or exactly
//!   `true` / `false`; a wrongly typed value is refused with an [`InvalidParameter`] naming the
//!   parameter and its value, in the interface language;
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
use d2r_app::error_messages::{InvalidParameter, ParameterType, ToErrorReport};
use d2r_core::language::Language;
use serde::de::value::MapDeserializer;
use serde::de::{self, DeserializeOwned, Deserializer, IntoDeserializer, Visitor};

use crate::api_error::ApiError;
use crate::ports::ApiState;
use crate::router::{json, spring_error};

/// Why a parameter was refused.
#[derive(Debug, PartialEq)]
pub(crate) enum ParamError {
    /// A required parameter is absent (Spring's own `400`, `{ timestamp, status, error, path }`).
    Missing,
    /// A value is not of the type of its parameter (`{ code: BAD_REQUEST, message }`).
    Invalid(InvalidParameter),
    /// The parameters cannot be read into the struct asked for, a mistake of its declaration
    /// (answered like a missing parameter).
    Unreadable(String),
}

impl fmt::Display for ParamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParamError::Missing => f.write_str("a required parameter is missing"),
            ParamError::Invalid(parameter) => {
                f.write_str(&parameter.to_error_report(Language::En).message)
            }
            ParamError::Unreadable(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for ParamError {}

impl de::Error for ParamError {
    fn custom<T: fmt::Display>(message: T) -> Self {
        ParamError::Unreadable(message.to_string())
    }

    fn missing_field(_field: &'static str) -> Self {
        ParamError::Missing
    }
}

/// Extractor of the query-string parameters read into the struct `T` (see [`read_query`]); a
/// refused parameter is answered like the former server: a missing one with Spring's own
/// `400`, a wrongly typed one with `{ code: BAD_REQUEST, message }` in the interface language.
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
        ParamError::Missing | ParamError::Unreadable(_) => {
            spring_error(state, StatusCode::BAD_REQUEST, uri)
        }
        ParamError::Invalid(parameter) => {
            let error = ApiError::of(&parameter, state.app.settings().language);
            json(error.status, &error.body)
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
        Err(ParamError::Unreadable(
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
            (!values.is_empty()).then_some((
                *field,
                Values {
                    name: field,
                    values,
                },
            ))
        });
        visitor.visit_map(MapDeserializer::new(present))
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf
        option unit unit_struct newtype_struct seq tuple tuple_struct map enum identifier
        ignored_any
    }
}

/// The values of the parameter `name` present in the query string, in their order.
struct Values {
    name: &'static str,
    values: Vec<String>,
}

impl Values {
    /// The first value, none if empty.
    fn first(&self) -> Option<&str> {
        self.values
            .first()
            .map(String::as_str)
            .filter(|value| !value.is_empty())
    }

    /// The refusal of `value`, not of the type `expected`.
    fn invalid(&self, value: &str, expected: ParameterType) -> ParamError {
        ParamError::Invalid(InvalidParameter {
            name: self.name,
            value: value.to_owned(),
            expected,
        })
    }
}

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
        visitor.visit_string(self.values.join(","))
    }

    /// Present, so some.
    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, ParamError> {
        visitor.visit_some(self)
    }

    /// The first value as an integer, none if empty.
    fn deserialize_i32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, ParamError> {
        match self.first() {
            None => visitor.visit_none(),
            Some(value) => match value.trim().parse() {
                Ok(number) => visitor.visit_i32(number),
                Err(_) => Err(self.invalid(value, ParameterType::Integer)),
            },
        }
    }

    /// The first value as a boolean, none if empty.
    fn deserialize_bool<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, ParamError> {
        match self.first() {
            None => visitor.visit_none(),
            Some(value) => match value.parse() {
                Ok(boolean) => visitor.visit_bool(boolean),
                Err(_) => Err(self.invalid(value, ParameterType::Boolean)),
            },
        }
    }

    serde::forward_to_deserialize_any! {
        i8 i16 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf
        unit unit_struct newtype_struct seq tuple tuple_struct map struct enum identifier
        ignored_any
    }
}

/// A number parameter (`#[serde(default, deserialize_with = "number")]`): its first value, a
/// decimal integer, none if empty.
pub(crate) fn number<'de, D: Deserializer<'de>>(values: D) -> Result<Option<i32>, D::Error> {
    values.deserialize_i32(OptionalInteger)
}

/// A required number parameter (`#[serde(deserialize_with = "required_number")]`): missing if
/// its first value is empty.
pub(crate) fn required_number<'de, D: Deserializer<'de>>(values: D) -> Result<i32, D::Error> {
    number(values)?.ok_or_else(|| de::Error::missing_field("number"))
}

/// A boolean parameter (`#[serde(default, deserialize_with = "boolean")]`): its first value,
/// `true` or `false`, none if empty.
pub(crate) fn boolean<'de, D: Deserializer<'de>>(values: D) -> Result<Option<bool>, D::Error> {
    values.deserialize_bool(OptionalBoolean)
}

/// Visitor of an integer, none if absent.
struct OptionalInteger;

impl Visitor<'_> for OptionalInteger {
    type Value = Option<i32>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an integer")
    }

    fn visit_none<E>(self) -> Result<Option<i32>, E> {
        Ok(None)
    }

    fn visit_i32<E>(self, number: i32) -> Result<Option<i32>, E> {
        Ok(Some(number))
    }
}

/// Visitor of a boolean, none if absent.
struct OptionalBoolean;

impl Visitor<'_> for OptionalBoolean {
    type Value = Option<bool>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a boolean")
    }

    fn visit_none<E>(self) -> Result<Option<bool>, E> {
        Ok(None)
    }

    fn visit_bool<E>(self, boolean: bool) -> Result<Option<bool>, E> {
        Ok(Some(boolean))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use axum::http::{StatusCode, Uri};
    use d2r_app::error_messages::{InvalidParameter, ParameterType};
    use serde::Deserialize;
    use serde::de::Visitor;

    use super::{
        OptionalBoolean, OptionalInteger, ParamError, boolean, number, read_query, refusal,
        required_number,
    };
    use crate::fakes::FakeApp;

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

    /// The refusal of the parameter `name`, whose `value` is not of the type `expected`.
    fn invalid(name: &'static str, value: &str, expected: ParameterType) -> ParamError {
        ParamError::Invalid(InvalidParameter {
            name,
            value: value.to_owned(),
            expected,
        })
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

    /// The typed parameters of `query`.
    fn typed(query: &str) -> Result<Typed, ParamError> {
        read_query(Some(query))
    }

    #[test]
    fn a_typed_parameter_takes_its_first_value_none_if_absent_or_empty() {
        let cases = [
            ("", None, None),
            ("ethereal=&minSockets=", None, None),
            (
                "ethereal=&ethereal=true&minSockets=&minSockets=4",
                None,
                None,
            ),
            (
                "minSockets=4&minSockets=x&ethereal=true&ethereal=x",
                Some(true),
                Some(4),
            ),
            ("ethereal=false&minSockets=0", Some(false), Some(0)),
        ];
        for (query, ethereal, min_sockets) in cases {
            let expected = Typed {
                ethereal,
                min_sockets,
            };
            assert_eq!(typed(query), Ok(expected), "{query}");
        }
    }

    #[test]
    fn a_number_is_a_decimal_integer_its_surrounding_whitespace_ignored() {
        let cases = [
            ("275", 275),
            ("%2B7", 7),
            ("-3", -3),
            ("010", 10),
            ("%204%09", 4),
            ("5%C2%A0", 5),
            ("2147483647", i32::MAX),
            ("-2147483648", i32::MIN),
        ];
        for (value, expected) in cases {
            let query = format!("minSockets={value}");
            assert_eq!(
                typed(&query).map(|t| t.min_sockets),
                Ok(Some(expected)),
                "{value}"
            );
        }
    }

    #[test]
    fn a_number_that_is_not_a_decimal_integer_is_refused_with_its_value() {
        let refused = [
            ("abc", "abc"),
            ("0x1F", "0x1F"),
            ("%231F", "#1F"),
            ("1%202", "1 2"),
            ("1.5", "1.5"),
            ("1e3", "1e3"),
            ("-", "-"),
            ("%20", " "),
            ("2147483648", "2147483648"),
            ("-2147483649", "-2147483649"),
        ];
        for (encoded, value) in refused {
            let query = format!("minSockets={encoded}");
            assert_eq!(
                typed(&query),
                Err(invalid("minSockets", value, ParameterType::Integer)),
                "{value}"
            );
        }
    }

    #[test]
    fn a_boolean_is_exactly_true_or_false() {
        assert_eq!(typed("ethereal=true").map(|t| t.ethereal), Ok(Some(true)));
        assert_eq!(typed("ethereal=false").map(|t| t.ethereal), Ok(Some(false)));
        for (encoded, value) in [
            ("maybe", "maybe"),
            ("TRUE", "TRUE"),
            ("False", "False"),
            ("on", "on"),
            ("yes", "yes"),
            ("1", "1"),
            ("0", "0"),
            ("%20true", " true"),
            ("%20", " "),
        ] {
            let query = format!("ethereal={encoded}");
            assert_eq!(
                typed(&query),
                Err(invalid("ethereal", value, ParameterType::Boolean)),
                "{value}"
            );
        }
    }

    #[test]
    fn a_wrongly_typed_parameter_is_refused_in_the_order_of_the_fields() {
        assert_eq!(
            typed("minSockets=abc&ethereal=maybe"),
            Err(invalid("ethereal", "maybe", ParameterType::Boolean))
        );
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
        assert_eq!(
            id("id=%20"),
            Err(invalid("id", " ", ParameterType::Integer))
        );
    }

    #[test]
    fn parameters_are_only_read_into_a_struct() {
        assert_eq!(
            read_query::<String>(Some("q=ring")),
            Err(ParamError::Unreadable(
                "parameters are read into a struct".to_owned()
            ))
        );
    }

    #[test]
    fn the_visitors_only_take_their_type() {
        let unreadable = |expected: &str| {
            ParamError::Unreadable(format!("invalid type: string \"x\", expected {expected}"))
        };
        let integer = OptionalInteger.visit_str::<ParamError>("x");
        assert_eq!(integer, Err(unreadable("an integer")));
        let boolean = OptionalBoolean.visit_str::<ParamError>("x");
        assert_eq!(boolean, Err(unreadable("a boolean")));
    }

    #[test]
    fn a_refused_parameter_tells_why_in_english() {
        let missing = ParamError::Missing.to_string();
        assert_eq!(missing, "a required parameter is missing");
        assert_eq!(
            invalid("ethereal", "x", ParameterType::Boolean).to_string(),
            "Invalid value of ethereal: 'x' (true or false expected)"
        );
        assert_eq!(ParamError::Unreadable("why".to_owned()).to_string(), "why");
    }

    #[tokio::test]
    async fn an_unreadable_struct_is_answered_like_a_missing_parameter() {
        let app = Arc::new(FakeApp::new());
        let uri: Uri = "/api/items?q=ring".parse().expect("a URI");
        let missing = refusal(&FakeApp::state(&app), &uri, ParamError::Missing);
        let unreadable = refusal(
            &FakeApp::state(&app),
            &uri,
            ParamError::Unreadable("why".to_owned()),
        );
        assert_eq!(unreadable.status(), StatusCode::BAD_REQUEST);
        let body = |answer: axum::response::Response| async move {
            axum::body::to_bytes(answer.into_body(), usize::MAX)
                .await
                .expect("a body")
        };
        assert_eq!(body(unreadable).await, body(missing).await);
    }
}
