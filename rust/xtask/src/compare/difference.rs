//! First difference between two JSON values, in the order they were served.

use serde_json::Value;

/// What a side has where the other has a member or an element.
const ABSENT: &str = "absent";

/// Characters of a value shown, the rest cut.
const SHOWN: usize = 120;

/// Where two values first differ: a JSON pointer (RFC 6901, empty for the whole value) and what
/// each side has there.
#[derive(Debug, PartialEq)]
pub struct Difference {
    pub pointer: String,
    pub java: String,
    pub rust: String,
}

/// The first difference between `java` and `rust`, members compared in their order, or `None`
/// if they are equal.
pub fn first_difference(java: &Value, rust: &Value) -> Option<Difference> {
    difference_at(String::new(), java, rust)
}

/// The first difference between `java` and `rust`, found at `pointer`.
fn difference_at(pointer: String, java: &Value, rust: &Value) -> Option<Difference> {
    match (members(java), members(rust)) {
        (Some(java_members), Some(rust_members)) if java.is_array() == rust.is_array() => {
            for ((java_name, java_value), (rust_name, rust_value)) in
                java_members.iter().zip(&rust_members)
            {
                if java_name != rust_name {
                    return Some(Difference {
                        pointer,
                        java: format!("field {java_name:?}"),
                        rust: format!("field {rust_name:?}"),
                    });
                }
                if let Some(found) =
                    difference_at(child(&pointer, java_name), java_value, rust_value)
                {
                    return Some(found);
                }
            }
            if let Some((name, value)) = java_members.get(rust_members.len()) {
                return Some(Difference {
                    pointer: child(&pointer, name),
                    java: shown(value),
                    rust: ABSENT.to_owned(),
                });
            }
            rust_members
                .get(java_members.len())
                .map(|(name, value)| Difference {
                    pointer: child(&pointer, name),
                    java: ABSENT.to_owned(),
                    rust: shown(value),
                })
        }
        _ => (java != rust).then(|| Difference {
            pointer,
            java: shown(java),
            rust: shown(rust),
        }),
    }
}

/// The members of an object or the elements of an array (named by their index), in order, or
/// `None` for another value.
fn members(value: &Value) -> Option<Vec<(String, &Value)>> {
    match value {
        Value::Object(members) => Some(
            members
                .iter()
                .map(|(name, member)| (name.clone(), member))
                .collect(),
        ),
        Value::Array(elements) => Some(
            elements
                .iter()
                .enumerate()
                .map(|(index, element)| (index.to_string(), element))
                .collect(),
        ),
        _ => None,
    }
}

/// The pointer of the member `name` of the value at `pointer`.
fn child(pointer: &str, name: &str) -> String {
    format!("{pointer}/{}", name.replace('~', "~0").replace('/', "~1"))
}

/// `value` as compact JSON, cut after [`SHOWN`] characters.
fn shown(value: &Value) -> String {
    let text = value.to_string();
    if text.chars().count() > SHOWN {
        text.chars().take(SHOWN).collect::<String>() + "…"
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn difference(pointer: &str, java: &str, rust: &str) -> Option<Difference> {
        Some(Difference {
            pointer: pointer.to_owned(),
            java: java.to_owned(),
            rust: rust.to_owned(),
        })
    }

    #[test]
    fn equal_values_have_no_difference() {
        let value = json!({ "a": [1, { "b": null }], "c": "text", "d": {} });
        assert_eq!(first_difference(&value, &value.clone()), None);
    }

    #[test]
    fn the_first_different_value_is_pointed_at_in_depth() {
        assert_eq!(
            first_difference(
                &json!({ "a": [1, { "b": "x", "c": 1 }], "d": 1 }),
                &json!({ "a": [1, { "b": "y", "c": 2 }], "d": 2 })
            ),
            difference("/a/1/b", "\"x\"", "\"y\"")
        );
    }

    #[test]
    fn values_of_different_types_differ_where_they_are() {
        assert_eq!(
            first_difference(&json!({ "a": {} }), &json!({ "a": [] })),
            difference("/a", "{}", "[]")
        );
        assert_eq!(
            first_difference(&json!([1]), &json!("1")),
            difference("", "[1]", "\"1\"")
        );
    }

    #[test]
    fn members_in_another_order_or_named_otherwise_differ_at_their_object() {
        assert_eq!(
            first_difference(
                &json!({ "o": { "a": 1, "b": 2 } }),
                &json!({ "o": { "b": 2, "a": 1 } })
            ),
            difference("/o", "field \"a\"", "field \"b\"")
        );
    }

    #[test]
    fn a_member_or_element_on_one_side_only_is_absent_on_the_other() {
        assert_eq!(
            first_difference(&json!({ "a": 1, "b": [2] }), &json!({ "a": 1 })),
            difference("/b", "[2]", "absent")
        );
        assert_eq!(
            first_difference(&json!([1]), &json!([1, { "c": 3 }])),
            difference("/1", "absent", "{\"c\":3}")
        );
    }

    #[test]
    fn the_names_of_the_pointer_are_escaped() {
        assert_eq!(
            first_difference(&json!({ "a/b~c": 1 }), &json!({ "a/b~c": 2 })),
            difference("/a~1b~0c", "1", "2")
        );
    }

    #[test]
    fn a_long_value_is_cut() {
        let long = "é".repeat(200);
        let shown = format!("\"{}…", "é".repeat(119));
        assert_eq!(
            first_difference(&json!(long), &json!("short")),
            difference("", &shown, "\"short\"")
        );
    }

    #[test]
    fn a_value_of_the_shown_length_is_not_cut() {
        let text = "é".repeat(118);
        assert_eq!(
            first_difference(&json!(text), &json!("short")),
            difference("", &format!("\"{text}\""), "\"short\"")
        );
    }
}
