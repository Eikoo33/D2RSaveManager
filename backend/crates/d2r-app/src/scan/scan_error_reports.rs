//! Messages of the queries that name what does not exist, with the code `NOT_FOUND`.

use d2r_core::translations::text_with;
use d2r_game_data::language::Language;

use crate::error_messages::{ErrorReport, ToErrorReport, not_found};
use crate::scan::read_queries::NotFound;

impl ToErrorReport for NotFound {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        let message = match self {
            NotFound::Character { name } => {
                text_with(language, "error.notFound.character", &[("name", name)])
            }
            NotFound::Unique { id } => text_with(language, "error.notFound.unique", &[("id", id)]),
            NotFound::Set { key } => text_with(language, "error.notFound.set", &[("key", key)]),
            NotFound::Runeword { name, category } => text_with(
                language,
                "error.notFound.runeword",
                &[("name", name), ("category", category)],
            ),
        };
        not_found(message)
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::language::Language::{self, En, Fr};
    use d2r_test_tag::tag;
    use serde_json::Value;

    use crate::error_messages::ToErrorReport;
    use crate::scan::read_queries::NotFound;

    /// The golden error file `name` of both languages, as `(language, file text)`.
    macro_rules! golden {
        ($name:literal) => {
            [
                (
                    En,
                    include_str!(concat!(
                        "../../../../testdata/golden/api/en/",
                        $name,
                        ".json"
                    )),
                ),
                (
                    Fr,
                    include_str!(concat!(
                        "../../../../testdata/golden/api/fr/",
                        $name,
                        ".json"
                    )),
                ),
            ]
        };
    }

    /// Checks that `error` reports, in each language, the code and the message of the body
    /// of the golden file (its HTTP status is checked by `d2r-http`).
    fn assert_golden(error: &impl ToErrorReport, files: [(Language, &str); 2]) {
        for (language, text) in files {
            let golden: Value = serde_json::from_str(text).expect("golden file");
            let body = &golden["response"]["body"];
            let report = error.to_error_report(language);
            assert_eq!(
                (
                    serde_json::to_value(report.code).expect("serializable"),
                    Value::from(report.message),
                ),
                (body["code"].clone(), body["message"].clone()),
                "{language:?}"
            );
        }
    }

    #[tag(golden)]
    #[test]
    fn an_unknown_character_is_not_found() {
        let character = |name: &str| NotFound::Character {
            name: name.to_owned(),
        };
        assert_golden(&character("Nobody"), golden!("error-character-unknown"));
        assert_golden(
            &character("Lydia"),
            golden!("error-character-unknown-folder"),
        );
    }

    #[tag(golden)]
    #[test]
    fn an_unknown_unique_item_is_not_found() {
        assert_golden(&NotFound::Unique { id: 1 }, golden!("error-unique-unknown"));
    }

    #[tag(golden)]
    #[test]
    fn an_unknown_runeword_is_not_found() {
        let error = NotFound::Runeword {
            name: "Spirit".to_owned(),
            category: "weap".to_owned(),
        };
        assert_golden(&error, golden!("error-runeword-unknown"));
    }

    #[tag(golden)]
    #[test]
    fn an_unknown_set_is_not_found() {
        let error = NotFound::Set {
            key: "Nope".to_owned(),
        };
        assert_golden(&error, golden!("error-set-unknown"));
    }
}
