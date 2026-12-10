//! Languages of the game texts. The language is a parameter: there is no current language.

use serde::{Deserialize, Serialize};

/// Language of a text, written in JSON as its key (`en`, `fr`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// English (`enUS`).
    En,
    /// French (`frFR`).
    Fr,
}

impl Language {
    /// Every language, each with its translation file.
    pub const ALL: [Language; 2] = [Language::En, Language::Fr];

    /// Language of a setting: French if the value starts with
    /// `fr` regardless of case, English otherwise (blank or unknown value included).
    pub fn parse(value: &str) -> Language {
        if value.to_lowercase().starts_with("fr") {
            Language::Fr
        } else {
            Language::En
        }
    }

    /// Key of the language in `settings.json` and in the API: `en` or `fr`.
    pub fn key(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Fr => "fr",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Language::{self, En, Fr};

    #[test]
    fn a_language_is_written_in_json_as_its_key_and_read_back() {
        for language in [En, Fr] {
            let json = serde_json::to_string(&language).expect("written");
            assert_eq!(json, format!("\"{}\"", language.key()));
            assert_eq!(
                serde_json::from_str::<Language>(&json).expect("read"),
                language
            );
        }
    }

    #[test]
    fn a_value_starting_with_fr_regardless_of_case_is_french_and_any_other_english() {
        assert_eq!(Language::parse("fr"), Fr);
        assert_eq!(Language::parse("FR-ca"), Fr);
        assert_eq!(Language::parse("français"), Fr);
        assert_eq!(Language::parse("en"), En);
        assert_eq!(Language::parse("de"), En);
        assert_eq!(Language::parse(" fr"), En);
        assert_eq!(Language::parse(""), En);
    }

    #[test]
    fn the_key_of_a_language_is_its_lower_case_name() {
        assert_eq!(En.key(), "en");
        assert_eq!(Fr.key(), "fr");
    }
}
