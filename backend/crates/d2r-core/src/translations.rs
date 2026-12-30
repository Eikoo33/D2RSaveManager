//! Texts the application writes for the user (messages, labels), one JSON file per language in
//! `translations/` (`<language key>.json`), embedded in the binary: a flat object from a key
//! (`location.inventory`) to its text, whose named parameters are written `{name}`. The text of
//! a language is looked up by its key; a missing key is a bug, caught by the tests (every
//! language has the keys and the parameters of English), so it panics.

use std::collections::HashMap;
use std::fmt::Display;
use std::sync::LazyLock;

use d2r_game_data::language::Language;

/// The texts of each language, read on first use.
static TEXTS: LazyLock<HashMap<Language, HashMap<String, String>>> = LazyLock::new(|| {
    Language::ALL
        .into_iter()
        .map(|language| {
            let texts = serde_json::from_str(file(language)).expect("translation file");
            (language, texts)
        })
        .collect()
});

/// The translation file of `language`: adding a language means adding its file here.
fn file(language: Language) -> &'static str {
    match language {
        Language::En => include_str!("../translations/en.json"),
        Language::Fr => include_str!("../translations/fr.json"),
    }
}

/// Text of `key` in `language`.
///
/// # Panics
///
/// If `language` has no text for `key`.
pub fn text(language: Language, key: &str) -> &'static str {
    TEXTS[&language]
        .get(key)
        .unwrap_or_else(|| panic!("no text {key} in {}", language.key()))
}

/// Text of `key` in `language`, each parameter `{name}` replaced by the value of `name` in
/// `values`; a value is inserted as is, never read again for parameters.
///
/// # Panics
///
/// If `language` has no text for `key`, or if a parameter of the text has no value.
pub fn text_with(language: Language, key: &str, values: &[(&str, &dyn Display)]) -> String {
    let mut result = String::new();
    let mut rest = text(language, key);
    while let Some((before, after)) = rest.split_once('{') {
        // the files are checked by the tests: every parameter is closed
        let (name, after) = after.split_once('}').expect("closed parameter");
        let (_, value) = values
            .iter()
            .find(|(value_name, _)| *value_name == name)
            .unwrap_or_else(|| panic!("no value for {{{name}}} of {key}"));
        result.push_str(before);
        result.push_str(&value.to_string());
        rest = after;
    }
    result.push_str(rest);
    result
}

/// Text of `key` for `count` things, as [`text_with`]: the singular text `<key>One` when
/// `language` puts `count` in the singular, otherwise the plural text `key`.
///
/// # Panics
///
/// As [`text_with`], for the key it looks up.
pub fn text_counted(
    language: Language,
    key: &str,
    count: usize,
    values: &[(&str, &dyn Display)],
) -> String {
    if language.is_singular(count) {
        text_with(language, &format!("{key}One"), values)
    } else {
        text_with(language, key, values)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeSet, HashMap};
    use std::fmt;
    use std::path::Path;

    use d2r_game_data::language::Language::{self, En, Fr};
    use d2r_test_tag::tag;
    use serde::Deserialize;
    use serde::de::{Deserializer, MapAccess, Visitor};

    use super::{file, text, text_counted, text_with};

    /// The entries of a translation file, in the order of the file, duplicates included.
    struct Entries(Vec<(String, String)>);

    impl<'de> Deserialize<'de> for Entries {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            deserializer.deserialize_map(EntriesVisitor)
        }
    }

    struct EntriesVisitor;

    impl<'de> Visitor<'de> for EntriesVisitor {
        type Value = Entries;

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("an object of texts")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Entries, A::Error> {
            let mut entries = Vec::new();
            while let Some(entry) = map.next_entry()? {
                entries.push(entry);
            }
            Ok(Entries(entries))
        }
    }

    /// The entries of the file of `language`.
    fn entries(language: Language) -> Vec<(String, String)> {
        serde_json::from_str::<Entries>(file(language))
            .expect("translation file")
            .0
    }

    /// The names of the parameters of `text`, each one closed.
    fn parameters(text: &str) -> BTreeSet<&str> {
        let mut names = BTreeSet::new();
        let mut rest = text;
        while let Some((_, after)) = rest.split_once('{') {
            let (name, after) = after.split_once('}').expect("closed parameter");
            assert!(!name.contains('{'), "parameter closed in {text}");
            names.insert(name);
            rest = after;
        }
        assert!(!rest.contains('}'), "parameter opened in {text}");
        names
    }

    /// The first plural written with brackets in `text`: a letter followed by one to three
    /// lowercase letters between brackets (`file(s)`, `entr(ies)`, `créé(e)s`). A bracket after
    /// a space, a parameter or a punctuation mark (`({reason})`, `(os error 32)`) is not one,
    /// nor are capitals (`(JM)`) or longer words.
    fn bracket_plural(text: &str) -> Option<&str> {
        for (start, _) in text.match_indices('(') {
            if !text[..start]
                .chars()
                .next_back()
                .is_some_and(char::is_alphabetic)
            {
                continue;
            }
            let Some(length) = text[start..].find(')') else {
                continue;
            };
            let inside = &text[start + 1..start + length];
            if (1..=3).contains(&inside.chars().count()) && inside.chars().all(char::is_lowercase) {
                return Some(&text[start..=start + length]);
            }
        }
        None
    }

    /// The keys that `sources` pass to `text_counted`: the first literal after each call.
    fn counted_keys(sources: &str) -> BTreeSet<&str> {
        sources
            .split("text_counted(")
            .skip(1)
            .map(|call| call.split('"').nth(1).expect("key of a counted text"))
            .collect()
    }

    /// The sources of the crates (`crates/*/src`), except this file (its tests name keys).
    fn sources() -> String {
        fn read(dir: &Path, text: &mut String) {
            for entry in std::fs::read_dir(dir).expect("folder") {
                let path = entry.expect("entry").path();
                if path.is_dir() {
                    read(&path, text);
                } else if !path.ends_with("d2r-core/src/translations.rs") {
                    text.push_str(&std::fs::read_to_string(&path).expect("source"));
                }
            }
        }
        let mut text = String::new();
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        for entry in std::fs::read_dir(crates).expect("crates") {
            read(&entry.expect("crate").path().join("src"), &mut text);
        }
        text
    }

    #[tag(unit)]
    #[test]
    fn every_language_has_the_keys_and_the_parameters_of_english_in_order() {
        let english = entries(En);
        for language in Language::ALL {
            let texts = entries(language);
            let keys = |entries: &[(String, String)]| -> Vec<String> {
                entries.iter().map(|(key, _)| key.clone()).collect()
            };
            assert_eq!(keys(&texts), keys(&english), "{language:?}");
            for ((key, text), (_, english)) in texts.iter().zip(&english) {
                assert_eq!(parameters(text), parameters(english), "{key} {language:?}");
            }
        }
    }

    #[tag(integration)]
    #[test]
    fn every_translation_file_is_the_file_of_a_language_of_all() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("translations");
        for entry in std::fs::read_dir(folder).expect("translations folder") {
            let name = entry
                .expect("entry")
                .file_name()
                .into_string()
                .expect("name");
            let language = name.strip_suffix(".json").and_then(Language::from_key);
            assert!(
                language.is_some(),
                "translations/{name} has no language in Language::ALL: add the language to \
                 Language::ALL (d2r-game-data/src/language.rs)"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn the_keys_of_a_file_are_sorted_without_duplicate() {
        for language in Language::ALL {
            let entries = entries(language);
            for pair in entries.windows(2) {
                assert!(pair[0].0 < pair[1].0, "{} {language:?}", pair[1].0);
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_file_is_an_object_of_texts() {
        let error = serde_json::from_str::<Entries>("[]")
            .err()
            .expect("refused");
        assert!(error.to_string().contains("an object of texts"), "{error}");
    }

    #[tag(integration)]
    #[test]
    fn every_key_is_used_by_the_sources() {
        let sources = sources();
        let counted = counted_keys(&sources);
        for (key, _) in entries(En) {
            // the singular `<key>One` of a counted text is used through its plural `<key>`
            let used = key
                .strip_suffix("One")
                .filter(|plural| counted.contains(plural))
                .unwrap_or(&key);
            assert!(sources.contains(&format!("\"{used}\"")), "{key} unused");
        }
    }

    #[tag(integration)]
    #[test]
    fn a_counted_key_has_its_singular_with_the_same_parameters_in_every_language() {
        let sources = sources();
        let counted = counted_keys(&sources);
        assert!(!counted.is_empty(), "no counted text found in the sources");
        for language in Language::ALL {
            let texts: HashMap<String, String> = entries(language).into_iter().collect();
            for key in &counted {
                // indexing panics when the plural or its singular `<key>One` is missing
                let singular = format!("{key}One");
                assert_eq!(
                    parameters(&texts[&singular]),
                    parameters(&texts[*key]),
                    "{singular} {language:?}"
                );
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_counted_key_is_the_first_literal_after_each_counted_call() {
        let sources = "text(language, \"a.plain\");\n\
                       text_counted(\n    language,\n    \"b.counted\",\n    files.len(),\n    \
                       &[(\"files\", &files)],\n);\n\
                       text_counted(language, \"c.counted\", 2, &[])";
        assert_eq!(
            counted_keys(sources),
            BTreeSet::from(["b.counted", "c.counted"])
        );
    }

    #[tag(unit)]
    #[test]
    fn no_text_writes_a_plural_with_brackets() {
        for language in Language::ALL {
            for (key, text) in entries(language) {
                assert_eq!(
                    bracket_plural(&text),
                    None,
                    "{language:?} {key}: plural with brackets in “{text}”"
                );
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_plural_with_brackets_follows_a_letter_and_holds_one_to_three_lowercase_letters() {
        assert_eq!(bracket_plural("2 fichier(s) écrits"), Some("(s)"));
        assert_eq!(bracket_plural("({n}) entr(ies)"), Some("(ies)"));
        assert_eq!(bracket_plural("créé(e)s"), Some("(e)"));
        for legitimate in [
            "Move interrupted ({reason})",
            "access denied (os error 5)",
            "(s) at the start",
            "section(JM)",
            "word(four)",
            "word(s without end",
        ] {
            assert_eq!(bracket_plural(legitimate), None, "{legitimate}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_text_is_looked_up_by_its_key_in_the_language_asked_for() {
        assert_eq!(text(En, "location.inventory"), "Inventory");
        assert_eq!(text(Fr, "location.inventory"), "Inventaire");
    }

    #[tag(unit)]
    #[test]
    #[should_panic(expected = "no text location.nowhere in fr")]
    fn a_missing_key_is_a_bug() {
        text(Fr, "location.nowhere");
    }

    #[tag(unit)]
    #[test]
    fn the_parameters_of_a_text_are_replaced_by_their_values() {
        assert_eq!(
            text_with(En, "location.stashTab", &[("number", &3)]),
            "Tab 3"
        );
        assert_eq!(
            text_with(Fr, "location.stashTab", &[("other", &"x"), ("number", &12)]),
            "Onglet 12"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_value_is_inserted_as_is_without_reading_its_parameters() {
        assert_eq!(
            text_with(En, "location.stashTab", &[("number", &"{number}")]),
            "Tab {number}"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_counted_text_is_singular_or_plural_by_the_rule_of_its_language() {
        let end = |language, count| {
            let text = text_counted(
                language,
                "error.data.importWriteFailed",
                count,
                &[("path", &"p"), ("reason", &"r"), ("written", &"w")],
            );
            text.split_once(". ").expect("two sentences").1.to_owned()
        };
        assert_eq!(
            [(En, 0), (En, 1), (En, 2), (Fr, 0), (Fr, 1), (Fr, 2)]
                .map(|(language, count)| end(language, count)),
            [
                "Files written before it: w.",
                "File written before it: w.",
                "Files written before it: w.",
                "Fichier écrit avant lui : w.",
                "Fichier écrit avant lui : w.",
                "Fichiers écrits avant lui : w.",
            ]
        );
    }

    #[tag(unit)]
    #[test]
    #[should_panic(expected = "no value for {number} of location.stashTab")]
    fn a_parameter_without_value_is_a_bug() {
        text_with(En, "location.stashTab", &[("count", &3)]);
    }
}
