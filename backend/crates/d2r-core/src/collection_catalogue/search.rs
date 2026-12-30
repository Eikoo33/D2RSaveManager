//! Search of the catalogue by name: what there is to find under a typed name, whether the saves
//! hold it or not.

use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_game_data::string_table::StringTable;

use super::{Catalogue, CatalogueEntry};
use crate::describe::text_format::plain;
use crate::search::{matches, parse_query, words};

/// An entry of the catalogue whose name matches a search.
#[derive(Debug, PartialEq)]
pub struct NameMatch {
    /// The entry: its key, its identifiers and the code of its base, for its picture.
    pub entry: &'static CatalogueEntry,
    /// Its name, in the language of the search.
    pub name: &'static str,
    /// Name of its base item, in the language of the search; none for a runeword, which has no
    /// single base.
    pub base_name: Option<String>,
}

/// The entries of the catalogue of `kind` whose name in `language` matches `text`, by the rule
/// of the item search ([`parse_query`]): every term at the start of a word of the name, accents
/// and case ignored. The entries named exactly `text` first, then the order of the catalogue. A
/// text without a word finds nothing.
pub fn search_names(kind: GameKind, text: &str, language: Language) -> Vec<NameMatch> {
    let terms = parse_query(Some(text));
    if terms.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<NameMatch> = Catalogue::game(kind)
        .entries()
        .iter()
        .filter(|entry| matches(&words(entry.name.text(language)), &terms))
        .map(|entry| NameMatch {
            entry,
            name: entry.name.text(language),
            base_name: base_name(entry, CodecTables::game(kind), language),
        })
        .collect();
    let typed = words(text);
    found.sort_by_key(|entry| words(entry.name) != typed);
    found
}

/// Name in `language` of the base of `entry`, looked up in `codec`; none without a base.
fn base_name(entry: &CatalogueEntry, codec: &CodecTables, language: Language) -> Option<String> {
    entry
        .code
        .as_deref()
        .and_then(|code| codec.item(code))
        .map(|base| plain(StringTable::game().get(&base.name_key, language)))
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind::{self, Expansion, Warlock};
    use d2r_game_data::language::Language::{self, En, Fr};
    use d2r_test_tag::tag;

    use super::{Catalogue, NameMatch, search_names};

    /// Keys of the entries found.
    fn keys(kind: GameKind, text: &str, language: Language) -> Vec<&'static str> {
        search_names(kind, text, language)
            .into_iter()
            .map(|found| found.entry.key.as_str())
            .collect()
    }

    #[tag(unit)]
    #[test]
    fn a_unique_is_found_by_a_word_of_its_name() {
        // Tyrael's Might
        assert_eq!(keys(Warlock, "tyrael", En), ["unique:311"]);
    }

    #[tag(unit)]
    #[test]
    fn the_case_and_the_accents_are_ignored_in_the_language_of_the_items() {
        // Puissance de Tyraël
        assert_eq!(keys(Warlock, "PUISSANCE DE TYRAEL", Fr), ["unique:311"]);
        assert_eq!(keys(Warlock, "tyraël", Fr), ["unique:311"]);
    }

    #[tag(unit)]
    #[test]
    fn a_ligature_and_its_two_letters_find_the_same_names() {
        for text in ["l'oeil", "L’ŒIL"] {
            let names: Vec<&str> = search_names(Warlock, text, Fr)
                .into_iter()
                .map(|found| found.name)
                .collect();
            assert_eq!(names, ["L’Œil d’Etlich"], "{text}");
        }
        // the unique and set items named "Œil…", after L’Œil d’Etlich
        assert_eq!(keys(Warlock, "oeil", Fr).len(), 6);
        assert_eq!(keys(Warlock, "oeil", Fr), keys(Warlock, "œil", Fr));
    }

    #[tag(unit)]
    #[test]
    fn a_set_item_comes_with_its_name_and_its_base_in_the_language_of_the_items() {
        let found = search_names(Warlock, "garde de civerb", Fr);
        assert_eq!(
            found,
            [NameMatch {
                entry: Catalogue::game(Warlock)
                    .entry("set:0")
                    .expect("Civerb's Ward"),
                name: "Garde de Civerb",
                base_name: Some("Grand bouclier".to_owned()),
            }]
        );
    }

    #[tag(unit)]
    #[test]
    fn every_term_must_be_in_the_name_in_any_order() {
        assert_eq!(keys(Warlock, "might tyrael", En), ["unique:311"]);
        assert_eq!(keys(Warlock, "tyrael rasha", En), Vec::<&str>::new());
    }

    #[tag(unit)]
    #[test]
    fn a_term_is_searched_at_the_start_of_a_word() {
        assert_eq!(keys(Warlock, "yrael", En), Vec::<&str>::new());
        assert_eq!(keys(Warlock, "tyr mig", En), ["unique:311"]);
    }

    #[tag(unit)]
    #[test]
    fn a_text_without_a_word_finds_nothing() {
        for text in ["", " \t\u{A0}", "!!"] {
            assert_eq!(keys(Warlock, text, En), Vec::<&str>::new(), "{text:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn an_exact_name_comes_first_then_the_order_of_the_catalogue() {
        // the runeword Spirit is the last of the catalogue, after The Spirit Shroud,
        // Spirit Forge, Spirit Keeper and Spirit Ward
        assert_eq!(
            keys(Warlock, "spirit", En),
            [
                "runeword:spirit",
                "unique:209",
                "unique:213",
                "unique:327",
                "unique:356",
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn only_the_catalogue_of_the_kind_of_game_is_searched() {
        // Dreadfang only exists in Reign of the Warlock, plain Cold Rupture only in the Expansion
        assert_eq!(keys(Warlock, "dreadfang", En), ["unique:412"]);
        assert_eq!(keys(Expansion, "dreadfang", En), Vec::<&str>::new());
        assert_eq!(keys(Expansion, "cold rupture", En), ["unique:401"]);
        // Latent Cold Rupture and Renewed Cold Rupture
        assert_eq!(
            keys(Warlock, "cold rupture", En),
            ["unique:426", "unique:427"]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_name_the_game_does_not_hold_finds_nothing() {
        assert_eq!(keys(Warlock, "nosuchname", En), Vec::<&str>::new());
    }

    #[tag(unit)]
    #[test]
    fn the_name_of_the_base_is_not_searched() {
        // the base of Harlequin Crest
        let found = search_names(Warlock, "harlequin", En);
        assert_eq!(found[0].base_name.as_deref(), Some("Shako"));
        assert_eq!(keys(Warlock, "shako", En), Vec::<&str>::new());
    }

    #[tag(unit)]
    #[test]
    fn a_runeword_keeps_the_key_of_its_english_name_and_has_no_base() {
        let found = search_names(Warlock, "esprit", Fr);
        assert_eq!(found[0].entry.key, "runeword:spirit");
        assert_eq!(found[0].name, "Esprit");
        assert_eq!(found[0].base_name, None);
    }

    #[tag(unit)]
    #[test]
    fn every_entry_with_a_base_has_the_name_of_its_base() {
        for kind in [Expansion, Warlock] {
            // an exclusion alone keeps every other name, as in the item search
            let found = search_names(kind, "-nosuchname", En);
            assert_eq!(found.len(), Catalogue::game(kind).entries().len());
            for found in found {
                let has_base = found.entry.code.is_some();
                assert_eq!(found.base_name.is_some(), has_base, "{found:?}");
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_rune_is_found_like_any_entry() {
        assert_eq!(keys(Warlock, "ber rune", En), ["rune:r30"]);
    }
}
