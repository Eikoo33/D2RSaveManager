//! Localized game texts (English and French), indexed by key and by numeric identifier.

use std::collections::HashMap;
use std::sync::LazyLock;

use serde_json::Value;

use crate::language::Language;

/// A localized text.
#[derive(Debug, PartialEq)]
pub struct Entry {
    /// Identifier of the text in the game.
    pub id: i64,
    /// Key of the text.
    pub key: String,
    /// English text (`enUS`), empty if absent.
    pub en: String,
    /// French text (`frFR`), empty if absent.
    pub fr: String,
}

impl Entry {
    /// Text in the language: the one of the language if it is not empty, else the English
    /// one. The match names every language, so that a new one is not served in English by
    /// mistake.
    pub fn text(&self, language: Language) -> &str {
        let text = match language {
            Language::En => &self.en,
            Language::Fr => &self.fr,
        };
        if text.is_empty() { &self.en } else { text }
    }
}

/// Texts of the game, in the order where the first occurrence of a key wins.
static GAME_STRINGS: LazyLock<StringTable> = LazyLock::new(|| {
    StringTable::parse(&[
        include_str!("../donnees/strings/item-names.json"),
        include_str!("../donnees/strings/item-modifiers.json"),
        include_str!("../donnees/strings/item-nameaffixes.json"),
        include_str!("../donnees/strings/item-runes.json"),
        include_str!("../donnees/strings/skills.json"),
        include_str!("../donnees/strings/ui.json"),
        include_str!("../donnees/strings/mercenaries.json"),
    ])
});

/// Localized texts, indexed by key and by numeric identifier.
#[derive(Debug, Default)]
pub struct StringTable {
    /// Entries, in the order of the texts; the maps hold their index.
    entries: Vec<Entry>,
    by_id: HashMap<i64, usize>,
    by_key: HashMap<String, usize>,
    /// Same as `by_key`, keys in lower case.
    by_key_lower: HashMap<String, usize>,
}

impl StringTable {
    /// Table of JSON texts, each one an array of `{ "id", "Key", "enUS", "frFR" }` objects.
    ///
    /// # Panics
    ///
    /// If a text is not such an array, or if an object has no integer `id` or no text `Key`.
    pub fn parse(texts: &[&str]) -> StringTable {
        let mut table = StringTable::default();
        for text in texts {
            let list: Value = serde_json::from_str(text).expect("JSON string table");
            for object in list.as_array().expect("array of strings") {
                let key = object["Key"].as_str().expect("text Key");
                let id = object["id"].as_i64().expect("integer id");
                let index = table.entries.len();
                table.by_id.entry(id).or_insert(index);
                table.by_key.entry(key.to_owned()).or_insert(index);
                table
                    .by_key_lower
                    .entry(key.to_lowercase())
                    .or_insert(index);
                table.entries.push(Entry {
                    id,
                    key: key.to_owned(),
                    en: text_of(&object["enUS"]),
                    fr: text_of(&object["frFR"]),
                });
            }
        }
        table
    }

    /// Texts of the game, parsed on first use.
    pub fn game() -> &'static StringTable {
        &GAME_STRINGS
    }

    /// Entry of the key: the exact key, else the key without case. None for an empty key.
    pub fn entry(&self, key: &str) -> Option<&Entry> {
        if key.is_empty() {
            return None;
        }
        let index = self
            .by_key
            .get(key)
            .or_else(|| self.by_key_lower.get(&key.to_lowercase()))?;
        Some(&self.entries[*index])
    }

    /// Entry of the numeric identifier of the game: the first one that has it. None if it is
    /// unknown.
    pub fn entry_by_id(&self, id: i64) -> Option<&Entry> {
        self.by_id.get(&id).map(|index| &self.entries[*index])
    }

    /// Text of the key in the language, or None if it is unknown.
    pub fn find(&self, key: &str, language: Language) -> Option<&str> {
        self.entry(key).map(|entry| entry.text(language))
    }

    /// Text of the key in the language, or the key itself if it is unknown.
    pub fn get<'a>(&'a self, key: &'a str, language: Language) -> &'a str {
        self.find(key, language).unwrap_or(key)
    }
}

/// Text of a JSON value, empty if it is absent or `null`.
fn text_of(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_owned()
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{Entry, StringTable};
    use crate::language::Language;

    fn entry(en: &str, fr: &str) -> Entry {
        Entry {
            id: 1,
            key: "Key".to_owned(),
            en: en.to_owned(),
            fr: fr.to_owned(),
        }
    }

    #[tag(unit)]
    #[test]
    fn text_in_the_asked_language() {
        let translated = entry("Translated", "Traduit FR");
        assert_eq!(translated.text(Language::Fr), "Traduit FR");
        assert_eq!(translated.text(Language::En), "Translated");
    }

    #[tag(unit)]
    #[test]
    fn english_text_when_the_translation_is_empty() {
        assert_eq!(entry("English only", "").text(Language::Fr), "English only");
    }

    #[tag(unit)]
    #[test]
    fn texts_of_a_json_table() {
        let table = StringTable::parse(&[
            r#"[{"id":1,"Key":"Translated","enUS":"Translated","frFR":"Traduit FR"}]"#,
        ]);
        assert_eq!(table.get("Translated", Language::Fr), "Traduit FR");
        assert_eq!(table.get("Translated", Language::En), "Translated");
    }

    #[tag(unit)]
    #[test]
    fn absent_or_null_text_is_empty() {
        let table = StringTable::parse(&[r#"[{"id":1,"Key":"Absent","enUS":"English only"},
                {"id":2,"Key":"Null","enUS":null,"frFR":"Français seul"}]"#]);
        assert_eq!(table.get("Absent", Language::Fr), "English only");
        assert_eq!(table.get("Null", Language::En), "");
        assert_eq!(table.get("Null", Language::Fr), "Français seul");
    }

    #[tag(unit)]
    #[test]
    fn first_occurrence_of_a_key_wins_in_the_order_of_the_texts() {
        let table = StringTable::parse(&[
            r#"[{"id":1,"Key":"Twice","enUS":"First","frFR":""},
                {"id":2,"Key":"Twice","enUS":"Second","frFR":""}]"#,
            r#"[{"id":3,"Key":"Twice","enUS":"Third","frFR":""}]"#,
        ]);
        assert_eq!(table.get("Twice", Language::En), "First");
    }

    #[tag(unit)]
    #[test]
    fn exact_key_first_then_key_without_case_where_the_first_occurrence_wins() {
        let table = StringTable::parse(&[
            r#"[{"id":1,"Key":"Raven","enUS":"Raven","frFR":"du Corbeau"},
                {"id":2,"Key":"raven","enUS":"Raven","frFR":"Le Corbeau"}]"#,
        ]);
        assert_eq!(table.get("Raven", Language::Fr), "du Corbeau");
        assert_eq!(table.get("raven", Language::Fr), "Le Corbeau");
        assert_eq!(table.get("RAVEN", Language::Fr), "du Corbeau");
    }

    #[tag(unit)]
    #[test]
    fn entry_of_a_key() {
        let table =
            StringTable::parse(&[r#"[{"id":7,"Key":"Shako","enUS":"Shako","frFR":"Shako FR"}]"#]);
        assert_eq!(
            table.entry("shako"),
            Some(&Entry {
                id: 7,
                key: "Shako".to_owned(),
                en: "Shako".to_owned(),
                fr: "Shako FR".to_owned(),
            })
        );
        assert_eq!(table.find("Shako", Language::Fr), Some("Shako FR"));
    }

    #[tag(unit)]
    #[test]
    fn entry_of_an_identifier_where_the_first_occurrence_wins() {
        let table = StringTable::parse(&[
            r#"[{"id":7,"Key":"Shako","enUS":"Shako","frFR":"Shako FR"}]"#,
            r#"[{"id":7,"Key":"Other","enUS":"Other","frFR":""}]"#,
        ]);
        assert_eq!(
            table.entry_by_id(7).map(|entry| entry.key.as_str()),
            Some("Shako")
        );
        assert_eq!(table.entry_by_id(8), None);
    }

    #[tag(unit)]
    #[test]
    fn unknown_key() {
        let table = StringTable::parse(&[r#"[{"id":7,"Key":"Shako","enUS":"Shako","frFR":""}]"#]);
        assert_eq!(table.entry("Unknown"), None);
        assert_eq!(table.find("Unknown", Language::Fr), None);
        assert_eq!(table.get("Unknown", Language::Fr), "Unknown");
    }

    #[tag(unit)]
    #[test]
    fn empty_key_is_never_found() {
        let table = StringTable::parse(&[r#"[{"id":7,"Key":"","enUS":"Empty","frFR":"Vide"}]"#]);
        assert_eq!(table.entry(""), None);
        assert_eq!(table.find("", Language::Fr), None);
        assert_eq!(table.get("", Language::Fr), "");
    }

    #[tag(unit)]
    #[test]
    fn texts_of_the_game() {
        let strings = StringTable::game();
        assert_eq!(
            strings.get("Harlequin Crest", Language::En),
            "Harlequin Crest"
        );
        assert_eq!(
            strings.get("Harlequin Crest", Language::Fr),
            "Cimier arlequin"
        );
        assert_eq!(
            strings.entry("Harlequin Crest").map(|entry| entry.id),
            Some(21627)
        );
        // item-modifiers.json, item-runes.json, skills.json and ui.json (item-nameaffixes.json:
        // texts_of_the_game_without_case).
        assert_eq!(strings.get("Socketable", Language::Fr), "Serti (%i)");
        assert_eq!(strings.get("r30", Language::Fr), "[fs]Rune Ber");
        assert_eq!(strings.get("IronGolem", Language::Fr), "Golem de fer");
        assert_eq!(strings.get("HiqualityFormat", Language::Fr), "a0n1:%1 %0");
        // French text empty in skills.json.
        assert_eq!(
            strings.get("StrSkillRequiredHealth", Language::Fr),
            "[PH]Health required to attempt: %d%%"
        );
    }

    #[tag(unit)]
    #[test]
    fn names_of_the_mercenaries_of_the_game() {
        // mercenaries.json: the first and last names of the rogues, of the act 2 and act 3
        // mercenaries and of the barbarians
        let strings = StringTable::game();
        let names: Vec<_> = ["merc01", "merc41", "merca202", "merca241", "MercX167"]
            .map(|key| {
                (
                    strings.get(key, Language::En),
                    strings.get(key, Language::Fr),
                )
            })
            .into();
        assert_eq!(
            names,
            [
                ("Aliza", "Aliza"),
                ("Wendy", "Wendy"),
                ("Alhizeer", "Alhizir"),
                ("Scorch", "Cram"),
                ("Theodoric", "Théodoric"),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn texts_of_the_game_without_case() {
        let strings = StringTable::game();
        assert_eq!(
            strings.get("harlequin crest", Language::Fr),
            "Cimier arlequin"
        );
        // "Raven" (item-names.json) and "raven" (item-nameaffixes.json) are two keys.
        assert_eq!(strings.get("Raven", Language::Fr), "du Corbeau");
        assert_eq!(strings.get("raven", Language::Fr), "[ms]Le Corbeau");
        // item-names.json comes before item-nameaffixes.json.
        assert_eq!(strings.get("RAVEN", Language::Fr), "du Corbeau");
    }

    #[tag(unit)]
    #[test]
    fn first_occurrence_wins_in_the_texts_of_the_game() {
        assert_eq!(
            StringTable::game().entry("Chaotic").map(|entry| entry.id),
            Some(20864)
        );
    }
}
