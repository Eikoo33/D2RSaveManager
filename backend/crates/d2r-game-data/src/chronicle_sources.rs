//! Names of the sources of the finds of the game's Chronicle: the monster that dropped a unique
//! or set item, or the object opened. The Chronicle of a shared stash saves, for each find, the
//! numeric identifier of that name in the game's string tables `monsters.json`, `npcs.json` and
//! `objects.json`.
//!
//! The name of a magic or rare item reads the same tables by key, for the words that the texts
//! of the items do not have.

use std::sync::LazyLock;

use crate::language::Language;
use crate::string_table::{Entry, StringTable};

/// Names of the monsters, characters and objects of the game, parsed on first use. Kept apart
/// from the texts of the item describer, some of whose keys they share (`Urn`, `Wolf`).
static SOURCE_STRINGS: LazyLock<StringTable> = LazyLock::new(|| {
    StringTable::parse(&[
        include_str!("../donnees/strings/monsters.json"),
        include_str!("../donnees/strings/npcs.json"),
        include_str!("../donnees/strings/objects.json"),
    ])
});

/// Name of the source of a find in the language, from its identifier saved in the Chronicle.
/// None for 0 (no source, as for a runeword) or an unknown identifier.
pub fn source_name(source: u16, language: Language) -> Option<&'static str> {
    SOURCE_STRINGS
        .entry_by_id(i64::from(source))
        .map(|entry| entry.text(language))
}

/// Entry of the key among the names of the monsters, characters and objects of the game, or
/// None if it is unknown.
pub fn source_entry(key: &str) -> Option<&'static Entry> {
    SOURCE_STRINGS.entry(key)
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{source_entry, source_name};
    use crate::language::Language;
    use crate::string_table::StringTable;

    #[tag(unit)]
    #[test]
    fn names_of_the_sources_seen_in_a_chronicle() {
        // monsters.json, then npcs.json (Nihlathak), then objects.json (chest).
        let names: Vec<_> = [3021, 3062, 3060, 3054, 22447, 22483, 3261]
            .map(|source| {
                (
                    source_name(source, Language::En),
                    source_name(source, Language::Fr),
                )
            })
            .into();
        assert_eq!(
            names,
            [
                (Some("Andariel"), Some("Andarielle")),
                (Some("Mephisto"), Some("Méphisto")),
                (Some("Diablo"), Some("Diablo")),
                (Some("Duriel"), Some("Duriel")),
                (Some("Baal"), Some("Baal")),
                (Some("Nihlathak"), Some("Nihlathak")),
                (Some("Chest"), Some("Coffre")),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn no_name_for_no_source_nor_an_unknown_one() {
        assert_eq!(source_name(0, Language::En), None);
        // 21627 is Harlequin Crest in item-names.json, not a source.
        assert_eq!(source_name(21627, Language::En), None);
        assert_eq!(source_name(u16::MAX, Language::Fr), None);
    }

    #[tag(unit)]
    #[test]
    fn sources_stay_out_of_the_texts_of_the_item_describer() {
        // "Andariel" is the key of the source 3021 (monsters.json); "Urn" (objects.json) is
        // also the key of the base Corona in item-names.json.
        let strings = StringTable::game();
        assert_eq!(strings.find("Andariel", Language::En), None);
        assert_eq!(strings.get("Urn", Language::En), "Corona");
        assert_eq!(strings.entry_by_id(3261), None);
        assert_eq!(strings.entry_by_id(3021), None);
    }

    #[tag(unit)]
    #[test]
    fn an_entry_is_found_by_its_key_among_the_monsters_and_the_objects() {
        // monsters.json, then objects.json; "Urn" is also the key of the base Corona in
        // item-names.json
        let names =
            |key| source_entry(key).map(|entry| (entry.id, entry.en.as_str(), entry.fr.as_str()));
        assert_eq!(names("Andariel"), Some((3021, "Andariel", "Andarielle")));
        assert_eq!(names("Urn"), Some((3256, "Urn", "Urne")));
        // Harlequin Crest is a key of item-names.json alone
        assert_eq!(names("Harlequin Crest"), None);
    }
}
