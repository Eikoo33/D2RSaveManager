//! Query-string parameters read into a typed struct by the [`Query`] extractor. Each field of
//! the struct is a parameter, read in the order of the fields (the first refused one answers):
//! - a text field (`String`, required, or `Option<String>`) takes the values of a repeated
//!   parameter joined by commas, an empty value included;
//! - a number or a boolean field ([`number`], [`required_number`], [`boolean`]) takes its
//!   first value, none if empty: a decimal integer (surrounding whitespace ignored) or exactly
//!   `true` / `false`; a wrongly typed value is refused with an [`InvalidParameter`] naming the
//!   parameter and its value, in the interface language;
//! - a default value is applied by the handler (`unwrap_or`), so that an empty number takes it;
//! - a number allowed only within a range is checked by the handler with [`in_range`], which
//!   refuses it with an [`InvalidParameter`] naming the range ([`IntegerRange`]);
//! - a text that must be one of a few words is read by the handler with [`one_of`], none if empty.
//!
//! ```text
//! #[derive(Deserialize)]
//! struct Paging {
//!     #[serde(default, deserialize_with = "number")]
//!     page: Option<i32>,
//! }
//!
//! fn backup_runs(
//!     state: &ApiState,
//!     Query(paging): Query<Paging>,
//! ) -> Result<RunPage<BackupRunRow>, Failure> {
//!     let page = paging.page.unwrap_or(0);
//!     // ...
//! }
//! ```
//!
//! The variables of the path are read by axum's `Path`.

use std::fmt;

use axum::extract::FromRequestParts;
use axum::http::StatusCode;
use axum::http::request::Parts;
use axum::response::Response;
use d2r_app::error_messages::{ErrorCode, ErrorReport, ToErrorReport};
use d2r_core::language::Language;
use d2r_core::translations::{text, text_with};
use serde::de::value::MapDeserializer;
use serde::de::{self, DeserializeOwned, Deserializer, IntoDeserializer, Visitor};

use crate::api_error::{ApiError, HttpErrorCode};
use crate::ports::ApiState;
use crate::router::{http_error, json};

/// Why a parameter was refused.
#[derive(Debug, PartialEq)]
pub(crate) enum ParamError {
    /// A required parameter, named, is absent or empty (`MISSING_PARAMETER`).
    Missing(&'static str),
    /// A value is not of the type of its parameter (`{ code: BAD_REQUEST, message }`).
    Invalid(InvalidParameter),
    /// The parameters cannot be read into the struct asked for, a mistake of its declaration
    /// (`BAD_REQUEST`, telling why).
    Unreadable(String),
}

impl fmt::Display for ParamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParamError::Missing(name) => f.write_str(&missing_text(Language::En, name)),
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

    fn missing_field(field: &'static str) -> Self {
        ParamError::Missing(field)
    }
}

/// A query parameter whose value is not of its type.
#[derive(Debug, PartialEq)]
pub(crate) struct InvalidParameter {
    /// Name of the parameter.
    pub name: &'static str,
    /// Value received, as decoded.
    pub value: String,
    /// Type of the parameter.
    pub expected: ParameterType,
}

/// Type of a typed query parameter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ParameterType {
    /// A decimal integer.
    Integer,
    /// A decimal integer within a range.
    IntegerIn(IntegerRange),
    /// `true` or `false`.
    Boolean,
    /// A format of the export: `csv`, `json` or `xlsx`.
    ExportFormat,
    /// A level of the logs: `error`, `warn`, `info` or `debug`.
    LogLevel,
    /// A collection shown: `global`, `dated` or `trophy`.
    CollectionShown,
    /// A choice of the dated collection: `keep` or `replace`.
    DatedChoice,
    /// A shape of a Druid: `werewolf` or `werebear`.
    Shape,
}

/// The integers allowed for a number parameter: from `min`, up to `max` if bounded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct IntegerRange {
    /// The smallest integer allowed.
    pub min: u32,
    /// The largest integer allowed, none if unbounded.
    pub max: Option<u32>,
}

impl ToErrorReport for InvalidParameter {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        let InvalidParameter {
            name,
            value,
            expected,
        } = self;
        let expected = match expected {
            ParameterType::Integer => text(language, "error.parameter.integerExpected").to_owned(),
            ParameterType::IntegerIn(IntegerRange { min, max: None }) => text_with(
                language,
                "error.parameter.integerFromExpected",
                &[("min", min)],
            ),
            ParameterType::IntegerIn(IntegerRange {
                min,
                max: Some(max),
            }) => text_with(
                language,
                "error.parameter.integerRangeExpected",
                &[("min", min), ("max", max)],
            ),
            ParameterType::Boolean => text(language, "error.parameter.booleanExpected").to_owned(),
            ParameterType::ExportFormat => {
                text(language, "error.parameter.exportFormatExpected").to_owned()
            }
            ParameterType::LogLevel => {
                text(language, "error.parameter.logLevelExpected").to_owned()
            }
            ParameterType::CollectionShown => {
                text(language, "error.parameter.collectionExpected").to_owned()
            }
            ParameterType::DatedChoice => {
                text(language, "error.parameter.datedChoiceExpected").to_owned()
            }
            ParameterType::Shape => text(language, "error.parameter.shapeExpected").to_owned(),
        };
        ErrorReport {
            code: ErrorCode::BadRequest,
            message: text_with(
                language,
                "error.parameter.invalid",
                &[("name", name), ("value", value), ("expected", &expected)],
            ),
        }
    }
}

/// Extractor of the query-string parameters read into the struct `T` (see [`read_query`]); a
/// refused parameter is answered `{ code, message, timestamp }` in the interface language: a
/// missing one with `MISSING_PARAMETER`, a wrongly typed one with `BAD_REQUEST`.
pub(crate) struct Query<T>(pub T);

impl<T: DeserializeOwned + Send> FromRequestParts<ApiState> for Query<T> {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &ApiState) -> Result<Self, Response> {
        let params = read_query(parts.uri.query());
        params.map(Query).map_err(|error| refusal(state, error))
    }
}

/// The answer to a refused parameter.
fn refusal(state: &ApiState, error: ParamError) -> Response {
    let language = state.app.settings().language;
    let error = match error {
        ParamError::Missing(name) => {
            let message = missing_text(language, name);
            return http_error(state, HttpErrorCode::MissingParameter, message);
        }
        ParamError::Invalid(parameter) => ApiError::of(&parameter, language),
        ParamError::Unreadable(detail) => {
            let values: [(&str, &dyn fmt::Display); 1] = [("detail", &detail)];
            ApiError {
                status: StatusCode::BAD_REQUEST,
                code: ErrorCode::BadRequest,
                message: text_with(language, "error.parameter.unreadable", &values),
            }
        }
    };
    json(error.status, &error.body(state.app.now()))
}

/// The message of the missing parameter `name`, in `language`.
pub(crate) fn missing_text(language: Language, name: &str) -> String {
    text_with(language, "error.http.missingParameter", &[("name", &name)])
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

    /// The first value as an integer, none if empty (missing if the visitor requires it).
    fn deserialize_i32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, ParamError> {
        match self.first() {
            None => visitor
                .visit_none()
                .map_err(|_: ParamError| ParamError::Missing(self.name)),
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

/// The number parameter `name`, of value `value`, made a `T` by `within`, which gives none for a
/// number outside `range`: a negative `value` or one refused by `within` is an
/// [`InvalidParameter`] naming `range`. The default value of an absent parameter is not read
/// here.
pub(crate) fn in_range<T>(
    name: &'static str,
    value: i32,
    range: IntegerRange,
    within: impl FnOnce(u32) -> Option<T>,
) -> Result<T, InvalidParameter> {
    let refused = || InvalidParameter {
        name,
        value: value.to_string(),
        expected: ParameterType::IntegerIn(range),
    };
    u32::try_from(value)
        .ok()
        .and_then(within)
        .ok_or_else(refused)
}

/// The value that the word `value` of the parameter `name` gives in `words`, none when absent or
/// empty: another word is an [`InvalidParameter`] naming the type `expected`.
pub(crate) fn one_of<T: Copy>(
    name: &'static str,
    value: Option<String>,
    words: &[(&str, T)],
    expected: ParameterType,
) -> Result<Option<T>, InvalidParameter> {
    let Some(value) = value.filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    match words.iter().find(|(word, _)| *word == value) {
        Some(&(_, given)) => Ok(Some(given)),
        None => Err(InvalidParameter {
            name,
            value,
            expected,
        }),
    }
}

/// A required number parameter (`#[serde(deserialize_with = "required_number")]`): missing if
/// its first value is empty.
pub(crate) fn required_number<'de, D: Deserializer<'de>>(values: D) -> Result<i32, D::Error> {
    values.deserialize_i32(RequiredInteger)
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

/// Visitor of a required integer: none is refused (named by [`Values`]).
struct RequiredInteger;

impl Visitor<'_> for RequiredInteger {
    type Value = i32;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an integer")
    }

    fn visit_none<E: de::Error>(self) -> Result<i32, E> {
        Err(E::missing_field("an integer"))
    }

    fn visit_i32<E>(self, number: i32) -> Result<i32, E> {
        Ok(number)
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
    use std::path::Path;
    use std::sync::Arc;

    use axum::http::StatusCode;
    use d2r_app::error_messages::{ErrorCode, ErrorReport, ToErrorReport};
    use d2r_core::language::Language::{self, En, Fr};
    use d2r_test_tag::tag;
    use serde::Deserialize;
    use serde::de::Visitor;
    use serde_json::Value;

    use super::{
        IntegerRange, InvalidParameter, OptionalBoolean, OptionalInteger, ParamError,
        ParameterType, RequiredInteger, boolean, in_range, number, one_of, read_query, refusal,
        required_number,
    };
    use crate::fakes::{FakeApp, error_now};

    /// Text parameters: optional, and required.
    #[derive(Debug, Deserialize, PartialEq)]
    struct Texts {
        folder: Option<String>,
        name: String,
    }

    #[tag(unit)]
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
            Err(ParamError::Missing("name"))
        );
        assert_eq!(read_query::<Texts>(None), Err(ParamError::Missing("name")));
    }

    /// The refusal of the parameter `name`, whose `value` is not of the type `expected`.
    fn invalid(name: &'static str, value: &str, expected: ParameterType) -> ParamError {
        ParamError::Invalid(invalid_parameter(name, value, expected))
    }

    /// The parameter `name`, whose `value` is not of the type `expected`.
    fn invalid_parameter(
        name: &'static str,
        value: &str,
        expected: ParameterType,
    ) -> InvalidParameter {
        InvalidParameter {
            name,
            value: value.to_owned(),
            expected,
        }
    }

    /// The integers from `min`.
    fn from(min: u32) -> ParameterType {
        ParameterType::IntegerIn(IntegerRange { min, max: None })
    }

    /// The integers from `min` to `max`.
    fn between(min: u32, max: u32) -> ParameterType {
        ParameterType::IntegerIn(IntegerRange {
            min,
            max: Some(max),
        })
    }

    #[tag(unit)]
    #[test]
    fn a_number_out_of_its_range_is_refused_with_its_value_and_the_range() {
        let range = IntegerRange {
            min: 2,
            max: Some(5),
        };
        let tenfold = |number: u32| (2..=5).contains(&number).then_some(number * 10);
        assert_eq!(in_range("n", 2, range, tenfold), Ok(20));
        assert_eq!(in_range("n", 5, range, tenfold), Ok(50));
        for value in [i32::MIN, -1, 0, 1, 6] {
            assert_eq!(
                in_range("n", value, range, tenfold),
                Err(invalid_parameter("n", &value.to_string(), between(2, 5))),
                "{value}"
            );
        }
        let unbounded = IntegerRange { min: 0, max: None };
        assert_eq!(
            in_range("page", i32::MAX, unbounded, Some),
            Ok(2_147_483_647)
        );
        assert_eq!(
            in_range("page", -1, unbounded, Some),
            Err(invalid_parameter("page", "-1", from(0)))
        );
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn a_required_number_is_missing_when_absent_or_empty_and_refused_when_blank() {
        let id = |query| read_query::<Required>(Some(query)).map(|required| required.id);
        assert_eq!(id(""), Err(ParamError::Missing("id")));
        assert_eq!(id("id="), Err(ParamError::Missing("id")));
        assert_eq!(id("id=275&id=x"), Ok(275));
        assert_eq!(
            id("id=%20"),
            Err(invalid("id", " ", ParameterType::Integer))
        );
    }

    #[tag(unit)]
    #[test]
    fn parameters_are_only_read_into_a_struct() {
        assert_eq!(
            read_query::<String>(Some("q=ring")),
            Err(ParamError::Unreadable(
                "parameters are read into a struct".to_owned()
            ))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_word_gives_its_value_and_an_unknown_one_is_refused() {
        let words = [("one", 1), ("two", 2)];
        let read = |value: Option<&str>| {
            let value = value.map(str::to_owned);
            one_of("shape", value, &words, ParameterType::Shape)
        };
        for (value, expected) in [
            (None, None),
            (Some(""), None),
            (Some("one"), Some(1)),
            (Some("two"), Some(2)),
        ] {
            assert_eq!(read(value), Ok(expected), "{value:?}");
        }
        for value in ["three", "One", " one"] {
            let refused = invalid_parameter("shape", value, ParameterType::Shape);
            assert_eq!(read(Some(value)), Err(refused));
        }
    }

    #[tag(unit)]
    #[test]
    fn the_visitors_only_take_their_type() {
        let unreadable = |expected: &str| {
            ParamError::Unreadable(format!("invalid type: string \"x\", expected {expected}"))
        };
        let integer = OptionalInteger.visit_str::<ParamError>("x");
        assert_eq!(integer, Err(unreadable("an integer")));
        let boolean = OptionalBoolean.visit_str::<ParamError>("x");
        assert_eq!(boolean, Err(unreadable("a boolean")));
        let required = RequiredInteger.visit_str::<ParamError>("x");
        assert_eq!(required, Err(unreadable("an integer")));
    }

    #[tag(unit)]
    #[test]
    fn a_wrongly_typed_parameter_is_a_bad_request_naming_it_with_its_value() {
        let cases = [
            (
                invalid_parameter("minSockets", "abc", ParameterType::Integer),
                "Invalid value of minSockets: 'abc' (integer expected)",
                "Valeur invalide pour minSockets : « abc » (nombre entier attendu)",
            ),
            (
                invalid_parameter("page", "-1", from(0)),
                "Invalid value of page: '-1' (integer from 0 expected)",
                "Valeur invalide pour page : « -1 » (nombre entier à partir de 0 attendu)",
            ),
            (
                invalid_parameter("size", "0", between(1, 100)),
                "Invalid value of size: '0' (integer from 1 to 100 expected)",
                "Valeur invalide pour size : « 0 » (nombre entier de 1 à 100 attendu)",
            ),
            (
                invalid_parameter("ethereal", "maybe", ParameterType::Boolean),
                "Invalid value of ethereal: 'maybe' (true or false expected)",
                "Valeur invalide pour ethereal : « maybe » (true ou false attendu)",
            ),
            (
                invalid_parameter("format", "pdf", ParameterType::ExportFormat),
                "Invalid value of format: 'pdf' (csv, json or xlsx expected)",
                "Valeur invalide pour format : « pdf » (csv, json ou xlsx attendu)",
            ),
            (
                invalid_parameter("dated", "both", ParameterType::DatedChoice),
                "Invalid value of dated: 'both' (keep or replace expected)",
                "Valeur invalide pour dated : « both » (keep ou replace attendu)",
            ),
            (
                invalid_parameter("shape", "cat", ParameterType::Shape),
                "Invalid value of shape: 'cat' (werewolf or werebear expected)",
                "Valeur invalide pour shape : « cat » (werewolf ou werebear attendu)",
            ),
        ];
        for (error, english, french) in cases {
            for (language, message) in [(En, english), (Fr, french)] {
                assert_eq!(
                    error.to_error_report(language),
                    ErrorReport {
                        code: ErrorCode::BadRequest,
                        message: message.to_owned(),
                    }
                );
            }
        }
    }

    #[tag(golden)]
    #[test]
    fn a_wrongly_typed_parameter_answers_the_message_of_its_golden_file() {
        let cases = [
            (
                invalid_parameter("id", "abc", ParameterType::Integer),
                "error-unique-not-a-number",
            ),
            (
                invalid_parameter("ethereal", "maybe", ParameterType::Boolean),
                "error-items-ethereal-invalid",
            ),
            (
                invalid_parameter("page", "-1", from(0)),
                "error-scans-page-negative",
            ),
            (
                invalid_parameter("size", "101", between(1, 100)),
                "error-scans-size-over-maximum",
            ),
            (
                invalid_parameter("size", "1001", between(1, 1000)),
                "error-items-size-over-maximum",
            ),
            (
                invalid_parameter("format", "pdf", ParameterType::ExportFormat),
                "error-items-export-unknown-format",
            ),
        ];
        let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/golden/api");
        for (error, name) in cases {
            for language in Language::ALL {
                let folder = language.key();
                let path = golden.join(folder).join(format!("{name}.json"));
                let text = std::fs::read_to_string(&path).expect("golden file");
                let golden: Value = serde_json::from_str(&text).expect("golden JSON");
                let body = &golden["response"]["body"];
                let report = error.to_error_report(language);
                assert_eq!(
                    (
                        serde_json::to_value(report.code).expect("serializable"),
                        Value::from(report.message),
                    ),
                    (body["code"].clone(), body["message"].clone()),
                    "{name} {folder}"
                );
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_refused_parameter_tells_why_in_english() {
        let missing = ParamError::Missing("id").to_string();
        assert_eq!(missing, "Missing parameter: id");
        assert_eq!(
            invalid("ethereal", "x", ParameterType::Boolean).to_string(),
            "Invalid value of ethereal: 'x' (true or false expected)"
        );
        assert_eq!(ParamError::Unreadable("why".to_owned()).to_string(), "why");
    }

    /// The status and the body of the answer to `error`, at the time of the fake clock.
    async fn answer(error: ParamError) -> (StatusCode, serde_json::Value) {
        let app = Arc::new(FakeApp::new());
        let answer = refusal(&FakeApp::state(&app), error);
        let status = answer.status();
        let body = axum::body::to_bytes(answer.into_body(), usize::MAX).await;
        (
            status,
            serde_json::from_slice(&body.expect("a body")).expect("JSON"),
        )
    }

    #[tag(unit)]
    #[tokio::test]
    async fn a_missing_parameter_is_named_in_the_language_of_the_interface() {
        let missing = error_now("MISSING_PARAMETER", "Missing parameter: id");
        assert_eq!(
            answer(ParamError::Missing("id")).await,
            (StatusCode::BAD_REQUEST, missing)
        );
    }

    #[tag(unit)]
    #[tokio::test]
    async fn an_unreadable_struct_is_a_bad_request_telling_why() {
        // a mistake of the declaration of the struct, never of the request
        let unreadable = error_now("BAD_REQUEST", "Unreadable parameters: why");
        assert_eq!(
            answer(ParamError::Unreadable("why".to_owned())).await,
            (StatusCode::BAD_REQUEST, unreadable)
        );
    }
}
