//! Request parameters (query string) read like the Java server (`@RequestParam` of Spring): a
//! default value replaces an absent or empty one, a repeated text parameter is joined by
//! commas while a number or a boolean takes the first value, and a wrongly typed value is
//! refused with the message of the Java conversion, untranslated. The variables of the path
//! (`@PathVariable`) are kept apart.

use d2r_app::java_text::{is_java_whitespace, trim as java_trim};

/// Why a parameter was refused.
#[derive(Debug, PartialEq)]
pub(crate) enum ParamError {
    /// A required parameter is absent (Spring's own `400`, `{ timestamp, status, error, path }`).
    Missing,
    /// A value cannot be converted: the message of the Java conversion (`{ code: BAD_REQUEST,
    /// message }`).
    Invalid(String),
}

/// The parameters of a query string, decoded, in their order, and the variables of the path.
pub(crate) struct Params {
    query: Vec<(String, String)>,
    path: Vec<(String, String)>,
}

impl Params {
    /// The parameters of `query` (the part after `?`), none if there is none.
    pub(crate) fn parse(query: Option<&str>) -> Self {
        let pairs = form_urlencoded::parse(query.unwrap_or_default().as_bytes());
        Params {
            query: pairs.into_owned().collect(),
            path: Vec::new(),
        }
    }

    /// The same parameters, with the variables `path` of the path (percent-decoded).
    pub(crate) fn with_path<'a>(self, path: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        let path = path.into_iter();
        Params {
            path: path.map(|(n, v)| (n.to_owned(), v.to_owned())).collect(),
            ..self
        }
    }

    /// The variable `name` of the path, which the route declares.
    pub(crate) fn path(&self, name: &str) -> &str {
        let variable = self.path.iter().find(|(variable, _)| variable == name);
        variable
            .map(|(_, value)| value.as_str())
            .expect("a variable of the route")
    }

    /// The values of `name`, in their order.
    fn values(&self, name: &str) -> Vec<&str> {
        self.query
            .iter()
            .filter(|(param, _)| param == name)
            .map(|(_, value)| value.as_str())
            .collect()
    }

    /// The first value of `name`, none if absent or empty (a typed parameter).
    fn first(&self, name: &str) -> Option<&str> {
        self.values(name)
            .into_iter()
            .next()
            .filter(|value| !value.is_empty())
    }

    /// The text `name`, its values joined by commas; none if absent.
    pub(crate) fn text(&self, name: &str) -> Option<String> {
        let values = self.values(name);
        (!values.is_empty()).then(|| values.join(","))
    }

    /// The text `name`, `default` if absent or empty.
    pub(crate) fn text_or(&self, name: &str, default: &str) -> String {
        self.text(name)
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| default.to_owned())
    }

    /// The text `name`, refused if absent.
    pub(crate) fn required_text(&self, name: &str) -> Result<String, ParamError> {
        self.text(name).ok_or(ParamError::Missing)
    }

    /// The number `name`, `default` if absent or empty.
    pub(crate) fn int_or(&self, name: &str, default: i32) -> Result<i32, ParamError> {
        Ok(self.optional_int(name)?.unwrap_or(default))
    }

    /// The number `name`, none if absent or empty.
    pub(crate) fn optional_int(&self, name: &str) -> Result<Option<i32>, ParamError> {
        self.first(name)
            .map(|value| parse_int(value).map_err(ParamError::Invalid))
            .transpose()
    }

    /// The number `name`, refused if absent or empty.
    pub(crate) fn required_int(&self, name: &str) -> Result<i32, ParamError> {
        self.optional_int(name)?.ok_or(ParamError::Missing)
    }

    /// The boolean `name`, none if absent or blank.
    pub(crate) fn optional_bool(&self, name: &str) -> Result<Option<bool>, ParamError> {
        match self.first(name) {
            Some(value) => parse_bool(value).map_err(ParamError::Invalid),
            None => Ok(None),
        }
    }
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
    use super::{ParamError, Params, parse_bool, parse_int};

    fn params(query: &str) -> Params {
        Params::parse(Some(query))
    }

    fn invalid(message: &str) -> ParamError {
        ParamError::Invalid(message.to_owned())
    }

    #[test]
    fn a_query_is_decoded_plus_signs_included() {
        let p = params("q=fire%20resist&owner=a+b&code=%C3%A9p%C3%A9e");
        assert_eq!(p.text("q").as_deref(), Some("fire resist"));
        assert_eq!(p.text("owner").as_deref(), Some("a b"));
        assert_eq!(p.text("code").as_deref(), Some("épée"));
        assert_eq!(p.text("sort"), None);
        assert_eq!(Params::parse(None).text("q"), None);
    }

    #[test]
    fn a_repeated_text_is_joined_by_commas_and_an_empty_one_kept() {
        assert_eq!(
            params("folder=a&folder=b").text("folder").as_deref(),
            Some("a,b")
        );
        assert_eq!(params("folder=").text("folder").as_deref(), Some(""));
        assert_eq!(params("folder").text("folder").as_deref(), Some(""));
    }

    #[test]
    fn a_default_replaces_an_absent_or_empty_text() {
        assert_eq!(params("").text_or("scope", "all"), "all");
        assert_eq!(params("scope=").text_or("scope", "all"), "all");
        assert_eq!(params("scope=active").text_or("scope", "all"), "active");
        assert_eq!(params("scope=%20").text_or("scope", "all"), " ");
    }

    #[test]
    fn a_required_text_may_be_empty_but_not_absent() {
        assert_eq!(params("name=").required_text("name"), Ok(String::new()));
        assert_eq!(
            params("name=Lydia").required_text("name"),
            Ok("Lydia".to_owned())
        );
        assert_eq!(
            params("id=1").required_text("name"),
            Err(ParamError::Missing)
        );
    }

    #[test]
    fn a_number_takes_its_default_when_absent_or_empty() {
        assert_eq!(params("").int_or("size", 100), Ok(100));
        assert_eq!(params("size=").int_or("size", 100), Ok(100));
        assert_eq!(params("size=5").int_or("size", 100), Ok(5));
        assert_eq!(
            params("size=x").int_or("size", 100),
            Err(invalid(r#"For input string: "x""#))
        );
    }

    #[test]
    fn a_repeated_number_takes_its_first_value() {
        assert_eq!(params("size=5&size=x").int_or("size", 100), Ok(5));
        assert_eq!(params("id=7&id=8").required_int("id"), Ok(7));
    }

    #[test]
    fn an_optional_number_is_none_when_absent_or_empty() {
        assert_eq!(params("").optional_int("minSockets"), Ok(None));
        assert_eq!(params("minSockets=").optional_int("minSockets"), Ok(None));
        assert_eq!(
            params("minSockets=4").optional_int("minSockets"),
            Ok(Some(4))
        );
        assert_eq!(
            params("minSockets=abc").optional_int("minSockets"),
            Err(invalid(r#"For input string: "abc""#))
        );
    }

    #[test]
    fn a_required_number_is_missing_when_absent_or_empty() {
        assert_eq!(params("").required_int("id"), Err(ParamError::Missing));
        assert_eq!(params("id=").required_int("id"), Err(ParamError::Missing));
        assert_eq!(params("id=275").required_int("id"), Ok(275));
        assert_eq!(
            params("id=abc").required_int("id"),
            Err(invalid(r#"For input string: "abc""#))
        );
        // a blank value is not empty: it is converted, and refused
        assert_eq!(
            params("id=%20").required_int("id"),
            Err(invalid(r#"For input string: """#))
        );
    }

    #[test]
    fn an_optional_boolean_is_none_when_absent_or_blank() {
        assert_eq!(params("").optional_bool("ethereal"), Ok(None));
        assert_eq!(params("ethereal=%20").optional_bool("ethereal"), Ok(None));
        assert_eq!(
            params("ethereal=true&ethereal=x").optional_bool("ethereal"),
            Ok(Some(true))
        );
        assert_eq!(
            params("ethereal=maybe").optional_bool("ethereal"),
            Err(invalid("Invalid boolean value [maybe]"))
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
