//! Validation of a JSON value against a schema of the contract: the subset of JSON Schema
//! 2020-12 that the contract uses, written by hand.
//!
//! A violation names the JSON pointer of the faulty value (`/items/0/id`, `/` for the whole
//! value) and the rule it breaks. A defect of the schema (unknown keyword, keyword value of the
//! wrong type, `$ref` to nothing) is reported apart: it would otherwise weaken the contract
//! silently. Defects are found where the validation goes, not in the whole contract.

use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Map, Value};

/// Violations of `instance` against the schema found at the JSON pointer `pointer` of `root`
/// (`Ok`, empty if it complies), or the defects of the schema (`Err`).
pub(super) fn validate(
    root: &Value,
    pointer: &str,
    instance: &Value,
) -> Result<Vec<String>, String> {
    let mut validation = Validation {
        root,
        violations: Vec::new(),
        defects: Vec::new(),
    };
    validation.schema_at(pointer, instance, "", "");
    if validation.defects.is_empty() {
        Ok(validation.violations)
    } else {
        Err(validation.defects.join("; "))
    }
}

/// Segment of a JSON pointer (RFC 6901): `~` becomes `~0`, `/` becomes `~1`.
pub(super) fn escape(segment: &str) -> String {
    segment.replace('~', "~0").replace('/', "~1")
}

/// JSON pointer of a value, `/` for the whole value.
pub(super) fn location(path: &str) -> &str {
    if path.is_empty() { "/" } else { path }
}

struct Validation<'a> {
    root: &'a Value,
    violations: Vec<String>,
    defects: Vec<String>,
}

impl<'a> Validation<'a> {
    /// Validates against the schema at the JSON pointer `target` of the contract;
    /// `referrer` completes the defect if there is none.
    fn schema_at(&mut self, target: &str, instance: &Value, path: &str, referrer: &str) {
        match self.root.pointer(target) {
            Some(schema) => self.schema(schema, target, instance, path),
            None => self
                .defects
                .push(format!("no schema at #{target}{referrer}")),
        }
    }

    /// Validates `instance`, at `path`, against `schema`, found at `at` in the contract.
    fn schema(&mut self, schema: &'a Value, at: &str, instance: &Value, path: &str) {
        match schema {
            Value::Bool(true) => {}
            Value::Bool(false) => self.violation(path, "no value is allowed here"),
            Value::Object(keywords) => {
                for (keyword, value) in keywords {
                    self.keyword(keyword, value, keywords, at, instance, path);
                }
            }
            _ => self.defect(at, "a schema is an object or a boolean"),
        }
    }

    /// Validates against one keyword of a schema; `at` is the location of the schema.
    fn keyword(
        &mut self,
        keyword: &str,
        value: &'a Value,
        schema: &'a Map<String, Value>,
        at: &str,
        instance: &Value,
        path: &str,
    ) {
        let here = format!("{at}/{}", escape(keyword));
        match keyword {
            "$ref" => self.reference(value, at, &here, instance, path),
            "type" => self.types(value, &here, instance, path),
            "enum" => self.one_of_values(value, &here, instance, path),
            "const" => {
                if value != instance {
                    self.violation(path, &format!("{instance} instead of {value}"));
                }
            }
            "properties" => self.properties(value, &here, instance, path),
            "required" => self.required(value, &here, instance, path),
            "additionalProperties" => {
                let declared = schema.get("properties").and_then(Value::as_object);
                self.additional_properties(value, declared, &here, instance, path);
            }
            "items" => self.items(value, &here, instance, path),
            "minItems" => self.min_items(value, &here, instance, path),
            "minimum" => self.bound(
                value,
                &here,
                instance,
                path,
                |n, bound| n >= bound,
                "less than",
            ),
            "maximum" => self.bound(
                value,
                &here,
                instance,
                path,
                |n, bound| n <= bound,
                "greater than",
            ),
            "minLength" => self.length(
                value,
                &here,
                instance,
                path,
                |n, bound| n >= bound,
                "at least",
            ),
            "maxLength" => self.length(
                value,
                &here,
                instance,
                path,
                |n, bound| n <= bound,
                "at most",
            ),
            "pattern" => self.pattern(value, &here, instance, path),
            "format" => self.format(value, &here, instance, path),
            "allOf" => self.all_of(value, &here, instance, path),
            "anyOf" => self.alternatives(
                value,
                &here,
                instance,
                path,
                |matched| matched > 0,
                |_| "matches none of the anyOf schemas".to_owned(),
            ),
            "oneOf" => self.alternatives(
                value,
                &here,
                instance,
                path,
                |matched| matched == 1,
                |matched| format!("matches {matched} of the oneOf schemas, exactly one expected"),
            ),
            "description" | "default" => {}
            _ => self.defect(&here, "unknown keyword"),
        }
    }

    /// `$ref`: the schema at an internal JSON pointer (`#/components/schemas/Status`).
    fn reference(&mut self, value: &Value, at: &str, here: &str, instance: &Value, path: &str) {
        let Some(target) = value.as_str() else {
            return self.defect(here, "a string expected");
        };
        let referrer = format!(" ($ref of #{at})");
        self.schema_at(target.trim_start_matches('#'), instance, path, &referrer);
    }

    /// `enum`: one of the values of an array.
    fn one_of_values(&mut self, value: &Value, here: &str, instance: &Value, path: &str) {
        let Some(options) = value.as_array() else {
            return self.defect(here, "an array expected");
        };
        if !options.contains(instance) {
            self.violation(path, &format!("{instance} is not one of {value}"));
        }
    }

    /// `properties`: the schema of each present member, by name.
    fn properties(&mut self, value: &'a Value, here: &str, instance: &Value, path: &str) {
        let Some(properties) = value.as_object() else {
            return self.defect(here, "an object expected");
        };
        let Some(members) = instance.as_object() else {
            return;
        };
        for (name, property) in properties {
            if let Some(member) = members.get(name) {
                let at = format!("{here}/{}", escape(name));
                self.schema(property, &at, member, &format!("{path}/{}", escape(name)));
            }
        }
    }

    /// `required`: names of the members that must be present.
    fn required(&mut self, value: &Value, here: &str, instance: &Value, path: &str) {
        let Some(names) = strings(value) else {
            return self.defect(here, "an array of strings expected");
        };
        let Some(members) = instance.as_object() else {
            return;
        };
        for name in names {
            if !members.contains_key(name) {
                self.violation(path, &format!("required member `{name}` missing"));
            }
        }
    }

    /// `additionalProperties`: the schema of the members absent from `properties`.
    fn additional_properties(
        &mut self,
        value: &'a Value,
        declared: Option<&Map<String, Value>>,
        here: &str,
        instance: &Value,
        path: &str,
    ) {
        let Some(members) = instance.as_object() else {
            return;
        };
        for (name, member) in members {
            if !declared.is_some_and(|declared| declared.contains_key(name)) {
                self.schema(value, here, member, &format!("{path}/{}", escape(name)));
            }
        }
    }

    /// `items`: the schema of each element of an array.
    fn items(&mut self, value: &'a Value, here: &str, instance: &Value, path: &str) {
        let Some(elements) = instance.as_array() else {
            return;
        };
        for (index, element) in elements.iter().enumerate() {
            self.schema(value, here, element, &format!("{path}/{index}"));
        }
    }

    /// `minItems`: least length of an array.
    fn min_items(&mut self, value: &Value, here: &str, instance: &Value, path: &str) {
        let Some(minimum) = value.as_u64() else {
            return self.defect(here, "a non-negative integer expected");
        };
        if let Some(elements) = instance.as_array()
            && (elements.len() as u64) < minimum
        {
            let message = format!("{} elements, at least {minimum} expected", elements.len());
            self.violation(path, &message);
        }
    }

    /// `minimum` or `maximum` (inclusive) of a number: `within` tells whether it is respected.
    fn bound(
        &mut self,
        value: &Value,
        here: &str,
        instance: &Value,
        path: &str,
        within: fn(f64, f64) -> bool,
        beyond: &str,
    ) {
        let Some(bound) = value.as_f64() else {
            return self.defect(here, "a number expected");
        };
        if let Some(number) = instance.as_f64()
            && !within(number, bound)
        {
            self.violation(path, &format!("{instance} is {beyond} {value}"));
        }
    }

    /// `minLength` or `maxLength` of a string, in characters: `within` tells whether it is
    /// respected.
    fn length(
        &mut self,
        value: &Value,
        here: &str,
        instance: &Value,
        path: &str,
        within: fn(u64, u64) -> bool,
        expected: &str,
    ) {
        let Some(bound) = value.as_u64() else {
            return self.defect(here, "a non-negative integer expected");
        };
        let Some(text) = instance.as_str() else {
            return;
        };
        let length = text.chars().count() as u64;
        if !within(length, bound) {
            let message = format!("{length} characters, {expected} {bound} expected");
            self.violation(path, &message);
        }
    }

    /// `pattern`: regular expression searched in a string.
    fn pattern(&mut self, value: &Value, here: &str, instance: &Value, path: &str) {
        let Some(pattern) = value.as_str() else {
            return self.defect(here, "a string expected");
        };
        let Ok(regex) = Regex::new(pattern) else {
            return self.defect(here, "invalid regular expression");
        };
        if let Some(text) = instance.as_str()
            && !regex.is_match(text)
        {
            self.violation(path, &format!("{instance} does not match {pattern}"));
        }
    }

    /// `format`: `int32` and `int64` for a number, `date-time` for a string.
    fn format(&mut self, value: &Value, here: &str, instance: &Value, path: &str) {
        let Some(format) = value.as_str() else {
            return self.defect(here, "a string expected");
        };
        let conforms = match format {
            "int32" => instance
                .as_number()
                .map(|number| number.as_i64().is_some_and(|n| i32::try_from(n).is_ok())),
            "int64" => instance.as_number().map(|number| number.is_i64()),
            "date-time" => instance.as_str().map(is_date_time),
            _ => return self.defect(here, &format!("unknown format `{format}`")),
        };
        if conforms == Some(false) {
            let message = format!("{instance} does not have the {format} format");
            self.violation(path, &message);
        }
    }

    /// `allOf`: every schema of an array.
    fn all_of(&mut self, value: &'a Value, here: &str, instance: &Value, path: &str) {
        let Some(schemas) = value.as_array() else {
            return self.defect(here, "an array expected");
        };
        for (index, schema) in schemas.iter().enumerate() {
            self.schema(schema, &format!("{here}/{index}"), instance, path);
        }
    }

    /// `anyOf` or `oneOf`: `enough` tells whether the number of matching schemas of an array is
    /// right, `message` describes it otherwise.
    fn alternatives(
        &mut self,
        value: &'a Value,
        here: &str,
        instance: &Value,
        path: &str,
        enough: fn(usize) -> bool,
        message: fn(usize) -> String,
    ) {
        let Some(schemas) = value.as_array() else {
            return self.defect(here, "an array expected");
        };
        let matched = schemas
            .iter()
            .enumerate()
            .filter(|(index, schema)| self.matches(schema, &format!("{here}/{index}"), instance))
            .count();
        if !enough(matched) {
            self.violation(path, &message(matched));
        }
    }

    /// `type`: a type name or an array of type names.
    fn types(&mut self, value: &Value, here: &str, instance: &Value, path: &str) {
        let names = match value {
            Value::Array(names) => names.iter().map(Value::as_str).collect(),
            name => name.as_str().map(|name| vec![name]),
        };
        let Some(names) = names else {
            return self.defect(here, "a type name or an array of type names expected");
        };
        let mut matched = false;
        for name in names {
            match type_matches(name, instance) {
                Some(matches) => matched |= matches,
                None => self.defect(here, &format!("unknown type `{name}`")),
            }
        }
        if !matched {
            let expected = value
                .as_str()
                .map_or_else(|| value.to_string(), str::to_owned);
            self.violation(
                path,
                &format!("{} instead of {expected}", type_name(instance)),
            );
        }
    }

    /// Whether `instance` complies with `schema`, whose defects are kept.
    fn matches(&mut self, schema: &'a Value, at: &str, instance: &Value) -> bool {
        let mut alternative = Validation {
            root: self.root,
            violations: Vec::new(),
            defects: Vec::new(),
        };
        alternative.schema(schema, at, instance, "");
        self.defects.append(&mut alternative.defects);
        alternative.violations.is_empty()
    }

    fn violation(&mut self, path: &str, message: &str) {
        self.violations
            .push(format!("{}: {message}", location(path)));
    }

    fn defect(&mut self, at: &str, message: &str) {
        self.defects.push(format!("#{at}: {message}"));
    }
}

/// RFC 3339 date and time (`date-time` format of JSON Schema): `T` and `Z` in either case,
/// optional fraction of a second, leap second allowed.
static DATE_TIME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"^([0-9]{4})-([0-9]{2})-([0-9]{2})[Tt]([0-9]{2}):([0-9]{2}):([0-9]{2})(?:\.[0-9]+)?",
        r"(?:[Zz]|[+-]([0-9]{2}):([0-9]{2}))$"
    ))
    .unwrap()
});

/// Whether `text` is an RFC 3339 date and time that exists in the calendar.
fn is_date_time(text: &str) -> bool {
    let Some(fields) = DATE_TIME.captures(text) else {
        return false;
    };
    let field = |index| {
        fields
            .get(index)
            .map_or(0, |digits| digits.as_str().parse().unwrap_or_default())
    };
    let (year, month, day) = (field(1), field(2), field(3));
    (1..=12).contains(&month)
        && (1..=days_in_month(year, month)).contains(&day)
        && field(4) <= 23
        && field(5) <= 59
        && field(6) <= 60
        && field(7) <= 23
        && field(8) <= 59
}

/// Number of days of a month (1 to 12) of a year of the Gregorian calendar.
fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// The strings of an array, or `None` if it is not an array of strings.
fn strings(value: &Value) -> Option<Vec<&str>> {
    value.as_array()?.iter().map(Value::as_str).collect()
}

/// Whether `instance` is of the JSON Schema type `name` (`None`: unknown type). An integer is
/// written without a fractional part (`1.0` is a number).
fn type_matches(name: &str, instance: &Value) -> Option<bool> {
    Some(match name {
        "null" => instance.is_null(),
        "boolean" => instance.is_boolean(),
        "integer" => instance.is_i64() || instance.is_u64(),
        "string" => instance.is_string(),
        "array" => instance.is_array(),
        "object" => instance.is_object(),
        _ => return None,
    })
}

/// JSON Schema type of a value, for the messages.
fn type_name(instance: &Value) -> &'static str {
    match instance {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(number) if number.is_f64() => "number",
        Value::Number(_) => "integer",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use d2r_test_tag::tag;
    use serde_json::json;

    /// Violations of `instance` against `schema`, placed at `/components/schemas/S`.
    fn violations(schema: Value, instance: Value) -> Vec<String> {
        let root = json!({ "components": { "schemas": { "S": schema } } });
        validate(&root, "/components/schemas/S", &instance).unwrap()
    }

    /// Defects of `schema` found while validating `instance`.
    fn defects(schema: Value, instance: Value) -> String {
        let root = json!({ "components": { "schemas": { "S": schema } } });
        validate(&root, "/components/schemas/S", &instance).unwrap_err()
    }

    #[tag(unit)]
    #[test]
    fn type_accepts_a_value_of_one_of_its_types() {
        assert_eq!(violations(json!({ "type": "string" }), json!("a")), [""; 0]);
        assert_eq!(violations(json!({ "type": "integer" }), json!(-3)), [""; 0]);
        assert_eq!(
            violations(json!({ "type": "integer" }), json!(u64::MAX)),
            [""; 0]
        );
        assert_eq!(
            violations(json!({ "type": "boolean" }), json!(true)),
            [""; 0]
        );
        assert_eq!(violations(json!({ "type": "array" }), json!([])), [""; 0]);
        assert_eq!(violations(json!({ "type": "object" }), json!({})), [""; 0]);
        assert_eq!(violations(json!({ "type": "null" }), json!(null)), [""; 0]);
        assert_eq!(
            violations(json!({ "type": ["string", "null"] }), json!(null)),
            [""; 0]
        );
    }

    #[tag(unit)]
    #[test]
    fn type_rejects_a_value_of_another_type_and_names_both() {
        let schema = json!({ "type": "string" });
        assert_eq!(
            violations(schema.clone(), json!(null)),
            ["/: null instead of string"]
        );
        assert_eq!(
            violations(schema.clone(), json!(false)),
            ["/: boolean instead of string"]
        );
        assert_eq!(
            violations(schema.clone(), json!(7)),
            ["/: integer instead of string"]
        );
        assert_eq!(
            violations(schema.clone(), json!(1.5)),
            ["/: number instead of string"]
        );
        assert_eq!(
            violations(schema.clone(), json!([])),
            ["/: array instead of string"]
        );
        assert_eq!(
            violations(schema, json!({})),
            ["/: object instead of string"]
        );
        assert_eq!(
            violations(json!({ "type": ["integer", "null"] }), json!("7")),
            [r#"/: string instead of ["integer","null"]"#]
        );
    }

    /// Like JSON Schema, but stricter than it: `1.0` is a number, not an integer.
    #[tag(unit)]
    #[test]
    fn an_integer_has_no_fractional_part_in_its_text() {
        assert_eq!(
            violations(json!({ "type": "integer" }), json!(1.0)),
            ["/: number instead of integer"]
        );
    }

    #[tag(unit)]
    #[test]
    fn enum_and_const_compare_the_whole_value() {
        let schema = json!({ "enum": ["en", "fr", null] });
        assert_eq!(violations(schema.clone(), json!(null)), [""; 0]);
        assert_eq!(violations(schema.clone(), json!("fr")), [""; 0]);
        assert_eq!(
            violations(schema, json!("de")),
            [r#"/: "de" is not one of ["en","fr",null]"#]
        );
        assert_eq!(violations(json!({ "const": 404 }), json!(404)), [""; 0]);
        assert_eq!(
            violations(json!({ "const": 404 }), json!(405)),
            ["/: 405 instead of 404"]
        );
    }

    #[tag(unit)]
    #[test]
    fn properties_validate_the_present_members_at_their_path() {
        let schema =
            json!({ "properties": { "a/b~c": { "type": "string" }, "n": { "type": "integer" } } });
        assert_eq!(violations(schema.clone(), json!({ "n": 1 })), [""; 0]);
        assert_eq!(
            violations(schema.clone(), json!({ "a/b~c": 1, "n": "x" })),
            [
                "/a~1b~0c: integer instead of string",
                "/n: string instead of integer"
            ]
        );
        assert_eq!(violations(schema, json!("not an object")), [""; 0]);
    }

    #[tag(unit)]
    #[test]
    fn required_members_must_be_present() {
        let schema = json!({ "required": ["code", "message"] });
        assert_eq!(
            violations(schema.clone(), json!({ "code": 1, "message": null })),
            [""; 0]
        );
        assert_eq!(
            violations(schema.clone(), json!({ "code": 1 })),
            ["/: required member `message` missing"]
        );
        assert_eq!(violations(schema, json!([])), [""; 0]);
    }

    #[tag(unit)]
    #[test]
    fn additional_properties_validate_the_members_not_in_properties() {
        let schema = json!({ "properties": { "a": {} }, "additionalProperties": false });
        assert_eq!(violations(schema.clone(), json!({ "a": 1 })), [""; 0]);
        assert_eq!(
            violations(schema.clone(), json!({ "a": 1, "b": 2 })),
            ["/b: no value is allowed here"]
        );
        assert_eq!(violations(schema, json!(3)), [""; 0]);
        assert_eq!(
            violations(
                json!({ "additionalProperties": { "type": "string" } }),
                json!({ "x": 1 })
            ),
            ["/x: integer instead of string"]
        );
    }

    #[tag(unit)]
    #[test]
    fn true_schema_accepts_everything_and_false_schema_nothing() {
        assert_eq!(violations(json!(true), json!({ "any": 1 })), [""; 0]);
        assert_eq!(
            violations(json!(false), json!(null)),
            ["/: no value is allowed here"]
        );
    }

    #[tag(unit)]
    #[test]
    fn ref_validates_against_the_target_schema() {
        let root = json!({ "components": { "schemas": {
            "S": { "$ref": "#/components/schemas/T" },
            "T": { "type": "string" },
            "U": { "$ref": "#/components/schemas/Missing" }
        } } });
        assert_eq!(
            validate(&root, "/components/schemas/S", &json!("x")),
            Ok(vec![])
        );
        assert_eq!(
            validate(&root, "/components/schemas/S", &json!(1)),
            Ok(vec!["/: integer instead of string".to_owned()])
        );
        assert_eq!(
            validate(&root, "/components/schemas/U", &json!(1)),
            Err(
                "no schema at #/components/schemas/Missing ($ref of #/components/schemas/U)"
                    .to_owned()
            )
        );
        assert_eq!(
            validate(&root, "/components/schemas/V", &json!(1)),
            Err("no schema at #/components/schemas/V".to_owned())
        );
    }

    #[tag(unit)]
    #[test]
    fn a_schema_that_is_neither_an_object_nor_a_boolean_is_a_defect() {
        assert_eq!(
            defects(json!("string"), json!(1)),
            "#/components/schemas/S: a schema is an object or a boolean"
        );
    }

    /// A misspelt keyword would silently weaken the contract: it is a defect of the schema.
    #[tag(unit)]
    #[test]
    fn an_unknown_keyword_is_a_defect() {
        assert_eq!(
            defects(json!({ "type": "object", "requried": ["a"] }), json!({})),
            "#/components/schemas/S/requried: unknown keyword"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_defect_in_a_nested_schema_names_its_location_and_all_defects_are_kept() {
        assert_eq!(
            defects(
                json!({ "properties": { "a": { "typo": 1 } }, "items": 2 }),
                json!({ "a": 1 })
            ),
            "#/components/schemas/S/properties/a/typo: unknown keyword"
        );
        assert_eq!(
            defects(json!({ "enum": 1, "required": 2 }), json!({})),
            "#/components/schemas/S/enum: an array expected; #/components/schemas/S/required: an array of strings expected"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_keyword_with_a_value_of_the_wrong_type_is_a_defect() {
        let cases = [
            (json!({ "$ref": 1 }), "$ref: a string expected"),
            (
                json!({ "type": 1 }),
                "type: a type name or an array of type names expected",
            ),
            (
                json!({ "type": ["string", 1] }),
                "type: a type name or an array of type names expected",
            ),
            (json!({ "type": "number" }), "type: unknown type `number`"),
            (json!({ "enum": "en" }), "enum: an array expected"),
            (
                json!({ "properties": [] }),
                "properties: an object expected",
            ),
            (
                json!({ "required": ["a", 1] }),
                "required: an array of strings expected",
            ),
        ];
        for (schema, defect) in cases {
            assert_eq!(
                defects(schema, json!({})),
                format!("#/components/schemas/S/{defect}")
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn violations_name_the_path_of_nested_values() {
        let schema = json!({ "properties": { "items": { "items": { "properties": { "id": { "type": "integer" } } } } } });
        assert_eq!(
            violations(schema, json!({ "items": [{ "id": 1 }, { "id": "2" }] })),
            ["/items/1/id: string instead of integer"]
        );
    }

    #[tag(unit)]
    #[test]
    fn min_items_bounds_the_length_of_an_array() {
        let schema = json!({ "minItems": 1 });
        assert_eq!(violations(schema.clone(), json!([0])), [""; 0]);
        assert_eq!(
            violations(schema.clone(), json!([])),
            ["/: 0 elements, at least 1 expected"]
        );
        assert_eq!(violations(schema, json!("")), [""; 0]);
    }

    #[tag(unit)]
    #[test]
    fn minimum_and_maximum_bound_a_number_inclusively() {
        let schema = json!({ "minimum": 400, "maximum": 599 });
        assert_eq!(violations(schema.clone(), json!(400)), [""; 0]);
        assert_eq!(violations(schema.clone(), json!(599)), [""; 0]);
        assert_eq!(
            violations(schema.clone(), json!(399)),
            ["/: 399 is less than 400"]
        );
        assert_eq!(
            violations(schema.clone(), json!(600)),
            ["/: 600 is greater than 599"]
        );
        assert_eq!(
            violations(schema.clone(), json!(-0.5)),
            ["/: -0.5 is less than 400"]
        );
        assert_eq!(violations(schema, json!("1000")), [""; 0]);
    }

    #[tag(unit)]
    #[test]
    fn min_length_and_max_length_count_characters() {
        let schema = json!({ "minLength": 1, "maxLength": 2 });
        assert_eq!(violations(schema.clone(), json!("é")), [""; 0]);
        assert_eq!(violations(schema.clone(), json!("éé")), [""; 0]);
        assert_eq!(
            violations(schema.clone(), json!("")),
            ["/: 0 characters, at least 1 expected"]
        );
        assert_eq!(
            violations(schema.clone(), json!("abc")),
            ["/: 3 characters, at most 2 expected"]
        );
        assert_eq!(violations(schema, json!(12345)), [""; 0]);
    }

    /// Like ECMA-262 in JSON Schema, the pattern is searched anywhere in the string.
    #[tag(unit)]
    #[test]
    fn pattern_is_searched_in_a_string() {
        let schema = json!({ "pattern": "[0-9]+" });
        assert_eq!(violations(schema.clone(), json!("stash-tab-12")), [""; 0]);
        assert_eq!(
            violations(schema.clone(), json!("stash")),
            [r#"/: "stash" does not match [0-9]+"#]
        );
        assert_eq!(violations(schema, json!(7)), [""; 0]);
        let windows = json!({ "pattern": r#"^[^<>:"/\\|?*\x00-\x1F]+$"# });
        assert_eq!(violations(windows.clone(), json!("Archive 2")), [""; 0]);
        assert_eq!(violations(windows, json!("a\u{1}b")).len(), 1);
    }

    #[tag(unit)]
    #[test]
    fn annotations_do_not_constrain() {
        let schema = json!({ "description": "anything", "default": 0 });
        assert_eq!(violations(schema, json!("x")), [""; 0]);
    }

    #[tag(unit)]
    #[test]
    fn a_bound_with_a_value_of_the_wrong_type_is_a_defect() {
        let cases = [
            (
                json!({ "minItems": -1 }),
                json!([]),
                "minItems: a non-negative integer expected",
            ),
            (
                json!({ "minimum": "0" }),
                json!(1),
                "minimum: a number expected",
            ),
            (
                json!({ "maximum": null }),
                json!(1),
                "maximum: a number expected",
            ),
            (
                json!({ "minLength": 1.5 }),
                json!(""),
                "minLength: a non-negative integer expected",
            ),
            (
                json!({ "maxLength": "2" }),
                json!(""),
                "maxLength: a non-negative integer expected",
            ),
            (
                json!({ "pattern": 1 }),
                json!(""),
                "pattern: a string expected",
            ),
            (
                json!({ "pattern": "(" }),
                json!(""),
                "pattern: invalid regular expression",
            ),
        ];
        for (schema, instance, defect) in cases {
            assert_eq!(
                defects(schema, instance),
                format!("#/components/schemas/S/{defect}")
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn int32_and_int64_formats_bound_an_integer() {
        let int32 = json!({ "format": "int32" });
        assert_eq!(violations(int32.clone(), json!(i32::MIN)), [""; 0]);
        assert_eq!(violations(int32.clone(), json!(i32::MAX)), [""; 0]);
        assert_eq!(
            violations(int32.clone(), json!(i64::from(i32::MAX) + 1)),
            ["/: 2147483648 does not have the int32 format"]
        );
        assert_eq!(
            violations(int32.clone(), json!(i64::from(i32::MIN) - 1)),
            ["/: -2147483649 does not have the int32 format"]
        );
        assert_eq!(
            violations(int32.clone(), json!(1.5)),
            ["/: 1.5 does not have the int32 format"]
        );
        assert_eq!(violations(int32, json!("x")), [""; 0]);
        let int64 = json!({ "format": "int64" });
        assert_eq!(violations(int64.clone(), json!(i64::MIN)), [""; 0]);
        assert_eq!(violations(int64.clone(), json!(i64::MAX)), [""; 0]);
        assert_eq!(
            violations(int64.clone(), json!(i64::MAX as u64 + 1)),
            ["/: 9223372036854775808 does not have the int64 format"]
        );
        assert_eq!(violations(int64, json!(true)), [""; 0]);
    }

    #[tag(unit)]
    #[test]
    fn date_time_format_is_an_rfc_3339_date_and_time() {
        let schema = json!({ "format": "date-time" });
        let valid = [
            "2026-01-01T00:00:00.000Z",
            "2026-12-31t23:59:59z",
            "2026-06-30T12:30:60+02:00",
            "2024-02-29T00:00:00-23:59",
            "2000-02-29T00:00:00.5Z",
        ];
        for text in valid {
            assert_eq!(violations(schema.clone(), json!(text)), [""; 0], "{text}");
        }
        let invalid = [
            "2026-01-01 00:00:00Z",
            "2026-01-01T00:00:00",
            "2026-1-01T00:00:00Z",
            "x2026-01-01T00:00:00Z",
            "2026-01-01T00:00:00Zx",
            "2026-01-01T00:00:00.Z",
            "2026-00-01T00:00:00Z",
            "2026-13-01T00:00:00Z",
            "2026-01-00T00:00:00Z",
            "2026-01-32T00:00:00Z",
            "2026-04-31T00:00:00Z",
            "2026-02-29T00:00:00Z",
            "1900-02-29T00:00:00Z",
            "2026-01-01T24:00:00Z",
            "2026-01-01T00:60:00Z",
            "2026-01-01T00:00:61Z",
            "2026-01-01T00:00:00+24:00",
            "2026-01-01T00:00:00+00:60",
        ];
        for text in invalid {
            assert_eq!(
                violations(schema.clone(), json!(text)),
                [format!("/: \"{text}\" does not have the date-time format")],
                "{text}"
            );
        }
        assert_eq!(violations(schema, json!(0)), [""; 0]);
    }

    #[tag(unit)]
    #[test]
    fn days_in_a_month_follow_the_gregorian_calendar() {
        let days = |year, month| days_in_month(year, month);
        assert_eq!(
            [1, 3, 5, 7, 8, 10, 12].map(|month| days(2026, month)),
            [31; 7]
        );
        assert_eq!([4, 6, 9, 11].map(|month| days(2026, month)), [30; 4]);
        assert_eq!(
            [2026, 2024, 1900, 2000].map(|year| days(year, 2)),
            [28, 29, 28, 29]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_format_is_a_defect() {
        let cases = [
            (
                json!({ "format": "email" }),
                "format: unknown format `email`",
            ),
            (json!({ "format": 32 }), "format: a string expected"),
        ];
        for (schema, defect) in cases {
            assert_eq!(
                defects(schema, json!("a@b")),
                format!("#/components/schemas/S/{defect}")
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn all_of_requires_every_schema() {
        let schema = json!({ "allOf": [{ "type": "object" }, { "properties": { "code": { "const": "NOT_FOUND" } } }] });
        assert_eq!(
            violations(schema.clone(), json!({ "code": "NOT_FOUND" })),
            [""; 0]
        );
        assert_eq!(
            violations(schema, json!({ "code": "IO_ERROR" })),
            [r#"/code: "IO_ERROR" instead of "NOT_FOUND""#]
        );
    }

    #[tag(unit)]
    #[test]
    fn any_of_requires_at_least_one_schema() {
        let schema = json!({ "anyOf": [{ "enum": ["equipped"] }, { "pattern": "^stash-tab-[1-9][0-9]*$" }] });
        assert_eq!(violations(schema.clone(), json!("equipped")), [""; 0]);
        assert_eq!(violations(schema.clone(), json!("stash-tab-3")), [""; 0]);
        assert_eq!(
            violations(schema, json!("stash-tab-0")),
            ["/: matches none of the anyOf schemas"]
        );
    }

    #[tag(unit)]
    #[test]
    fn one_of_requires_exactly_one_schema() {
        let schema = json!({ "oneOf": [{ "type": "object" }, { "type": "null" }, { "type": "object", "required": ["a"] }] });
        assert_eq!(violations(schema.clone(), json!(null)), [""; 0]);
        assert_eq!(violations(schema.clone(), json!({})), [""; 0]);
        assert_eq!(
            violations(schema.clone(), json!({ "a": 1 })),
            ["/: matches 2 of the oneOf schemas, exactly one expected"]
        );
        assert_eq!(
            violations(schema, json!(1)),
            ["/: matches 0 of the oneOf schemas, exactly one expected"]
        );
    }

    /// A defect in a schema that does not match would otherwise go unnoticed.
    #[tag(unit)]
    #[test]
    fn defects_of_the_alternatives_are_kept() {
        assert_eq!(
            defects(json!({ "anyOf": [true, { "typo": 1 }] }), json!(1)),
            "#/components/schemas/S/anyOf/1/typo: unknown keyword"
        );
        assert_eq!(
            defects(json!({ "oneOf": [{ "typo": 1 }] }), json!(1)),
            "#/components/schemas/S/oneOf/0/typo: unknown keyword"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_combination_that_is_not_an_array_is_a_defect() {
        for keyword in ["allOf", "anyOf", "oneOf"] {
            assert_eq!(
                defects(json!({ keyword: {} }), json!(1)),
                format!("#/components/schemas/S/{keyword}: an array expected")
            );
        }
    }
}
