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

    /// Language of a setting read at start-up: its key regardless of case and surrounding
    /// spaces, with or without a region suffix (`FR`, ` fr-CA `, `fr_FR` are French); none if
    /// it is no language (blank or unknown value).
    pub fn parse(value: &str) -> Option<Language> {
        let value = value.trim().to_lowercase();
        let key = match value.split_once(['-', '_']) {
            Some((key, region)) if !region.is_empty() => key,
            Some(_) => return None,
            None => &value,
        };
        Language::from_key(key)
    }

    /// The language whose key is exactly `key` (`en`, `fr`); none for any other value.
    pub fn from_key(key: &str) -> Option<Language> {
        Language::ALL
            .into_iter()
            .find(|language| language.key() == key)
    }

    /// The keys of every language, in the order of [`Language::ALL`], separated by commas
    /// (`en, fr`): the codes a setting accepts.
    pub fn accepted_keys() -> String {
        Language::ALL.map(Language::key).join(", ")
    }

    /// Whether `count` takes the singular in this language, as `Intl.PluralRules` says "one":
    /// 1 only in English, 0 and 1 in French.
    pub const fn is_singular(self, count: usize) -> bool {
        match self {
            Language::En => count == 1,
            Language::Fr => count <= 1,
        }
    }

    /// Key of the language in `settings.json` and in the API: `en` or `fr`.
    pub const fn key(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Fr => "fr",
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::Language::{self, En, Fr};

    #[tag(unit)]
    #[test]
    fn a_language_is_written_in_json_as_its_key_and_read_back() {
        for language in Language::ALL {
            let json = serde_json::to_string(&language).expect("written");
            assert_eq!(json, format!("\"{}\"", language.key()));
            assert_eq!(
                serde_json::from_str::<Language>(&json).expect("read"),
                language
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_setting_is_read_regardless_of_case_surrounding_spaces_and_region() {
        for language in Language::ALL {
            let key = language.key();
            for value in [
                key.to_owned(),
                key.to_uppercase(),
                format!(" {key}\t"),
                format!("{key}-CA"),
                format!("{key}_FR"),
                format!(" {}-ca ", key.to_uppercase()),
            ] {
                assert_eq!(Language::parse(&value), Some(language), "{value:?}");
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_blank_or_unknown_setting_is_no_language() {
        for value in [
            "",
            " ",
            "de",
            "français",
            "fraise",
            "english",
            "fr-",
            "-fr",
            "f",
            "fr fr",
            "frCA",
        ] {
            assert_eq!(Language::parse(value), None, "{value:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_key_is_exactly_the_key_of_a_language() {
        for language in Language::ALL {
            assert_eq!(Language::from_key(language.key()), Some(language));
        }
        for value in [
            "",
            " ",
            "FR",
            " fr",
            "fr ",
            "fr-CA",
            "fr_FR",
            "En",
            "de",
            "français",
        ] {
            assert_eq!(Language::from_key(value), None, "{value:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_accepted_keys_are_those_of_every_language_in_order() {
        assert_eq!(Language::accepted_keys(), "en, fr");
    }

    #[tag(unit)]
    #[test]
    fn english_takes_the_singular_for_one_only_and_french_for_zero_and_one() {
        assert_eq!(
            [0, 1, 2].map(|count| En.is_singular(count)),
            [false, true, false]
        );
        assert_eq!(
            [0, 1, 2].map(|count| Fr.is_singular(count)),
            [true, true, false]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_key_of_a_language_is_its_lower_case_name() {
        assert_eq!(En.key(), "en");
        assert_eq!(Fr.key(), "fr");
    }
}
