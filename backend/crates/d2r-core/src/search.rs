//! Text search: normalization of the searched text and of the query, query syntax and matching.
//! Query syntax: words separated by spaces (all required), "exact phrases" in double quotes,
//! alternatives with `|`, exclusion with `-word`. Each word is searched at the start of a word.
//! A number followed by a word of the sockets is one phrase: `2 sockets` finds that count only.

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// Term of a query group: a word (or phrase) that must be present, or absent. The text is in
/// the form produced by [`words`], with its leading space and without the trailing one
/// (`" ber"`), so that it is found at the start of a word only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Term {
    /// The text must contain the term.
    Include(String),
    /// The text must not contain the term.
    Exclude(String),
}

/// Words that name the sockets of an item, in English and in French, normalized. The searched text
/// of an item holds them all, so that each one finds it whatever the language.
const SOCKET_WORDS: [&str; 8] = [
    "socket",
    "sockets",
    "socketed",
    "serti",
    "chasse",
    "chasses",
    "emplacement",
    "emplacements",
];

/// Searched text of an item with `count` sockets: every word of the sockets, each one after the
/// count, so that the phrase `2 sockets` finds the items with 2 sockets only.
pub fn socket_text(count: u32) -> String {
    SOCKET_WORDS.map(|word| format!("{count} {word}")).join(" ")
}

/// Normalized text for the search: canonical decomposition, marks removed (`\p{M}`), lowercase
/// (Unicode, final sigma included), typographic apostrophe and no-break space
/// replaced by their ASCII forms.
pub fn normalize(s: &str) -> String {
    let without_marks: String = s.nfd().filter(|&c| !is_combining_mark(c)).collect();
    without_marks
        .to_lowercase()
        .replace('’', "'")
        .replace('\u{A0}', " ")
}

/// `s` with each ligature written as its two letters, the rest unchanged: a capital one gives a
/// capital then a small letter.
pub fn spell_ligatures(s: &str) -> String {
    s.replace('Œ', "Oe")
        .replace('œ', "oe")
        .replace('Æ', "Ae")
        .replace('æ', "ae")
}

/// Text that gives the place of `name` in a list sorted by name: normalized, its ligatures as two
/// letters.
pub fn sort_text(name: &str) -> String {
    spell_ligatures(&normalize(name))
}

/// Letter or number of the normalized text (categories `L` and `N`). `is_alphanumeric` is
/// `Alphabetic` or `N`; besides the marks, which [`normalize`] has removed, `Alphabetic` only adds
/// to `L` the circled and squared Latin letters, of category `So` (checked on the whole of
/// Unicode).
fn is_word_char(c: char) -> bool {
    c.is_alphanumeric()
        && !matches!(
            c,
            '\u{24B6}'..='\u{24E9}'
                | '\u{1F130}'..='\u{1F149}'
                | '\u{1F150}'..='\u{1F169}'
                | '\u{1F170}'..='\u{1F189}'
        )
}

/// Words of the normalized `s`, separated by one space, without surrounding spaces. The ligatures
/// become their two letters. [`normalize`] keeps them, because it also gives the keys of the
/// runewords.
fn word_list(s: &str) -> String {
    spell_ligatures(&normalize(s))
        .split(|c| !is_word_char(c))
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Text reduced to words (letters and numbers) separated by one space, surrounded by spaces.
pub fn words(s: &str) -> String {
    format!(" {} ", word_list(s))
}

/// Terms of a normalized query, separated by whitespace outside double quotes. An opening quote
/// does not end the current term; a closing one does.
fn split_terms(norm: &str) -> Vec<String> {
    let mut terms = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    for c in norm.chars() {
        let ends_term = if c == '"' {
            quoted = !quoted;
            !quoted
        } else if !quoted && c.is_whitespace() {
            true
        } else {
            current.push(c);
            false
        };
        if ends_term && !current.is_empty() {
            terms.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        terms.push(current);
    }
    terms
}

/// `terms`, each number followed by a word of the sockets joined to it as one phrase.
fn join_socket_counts(terms: Vec<String>) -> Vec<String> {
    let mut joined: Vec<String> = Vec::new();
    for term in terms {
        match joined.last_mut() {
            Some(count) if is_number(count) && SOCKET_WORDS.contains(&term.as_str()) => {
                count.push(' ');
                count.push_str(&term);
            }
            _ => joined.push(term),
        }
    }
    joined
}

/// Whether `term` only holds digits.
fn is_number(term: &str) -> bool {
    term.chars().all(|c| c.is_ascii_digit())
}

/// Term of one alternative (trimmed first, then the leading `-`), `None` without words. A lone
/// `-` has no words either way.
fn alternative(alt: &str) -> Option<Term> {
    let alt = alt.trim();
    let (word, exclude) = match alt.strip_prefix('-') {
        Some(rest) => (rest, true),
        None => (alt, false),
    };
    let list = word_list(word);
    if list.is_empty() {
        return None;
    }
    let word = format!(" {list}");
    Some(if exclude {
        Term::Exclude(word)
    } else {
        Term::Include(word)
    })
}

/// Query parsed into groups of alternatives: every group must match, by at least one of its
/// alternatives. A missing or blank query gives no group.
pub fn parse_query(q: Option<&str>) -> Vec<Vec<Term>> {
    let Some(q) = q else {
        return Vec::new();
    };
    join_socket_counts(split_terms(&normalize(q)))
        .iter()
        .map(|term| term.split('|').filter_map(alternative).collect::<Vec<_>>())
        .filter(|group| !group.is_empty())
        .collect()
}

/// Whether `text` (produced by [`words`]) matches every group of `query`.
pub fn matches(text: &str, query: &[Vec<Term>]) -> bool {
    query.iter().all(|group| {
        group.iter().any(|term| match term {
            Term::Include(word) => text.contains(word.as_str()),
            Term::Exclude(word) => !text.contains(word.as_str()),
        })
    })
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{
        Term, matches, normalize, parse_query, socket_text, sort_text, spell_ligatures, words,
    };

    fn include(word: &str) -> Term {
        Term::Include(String::from(word))
    }

    fn exclude(word: &str) -> Term {
        Term::Exclude(String::from(word))
    }

    /// The query parsed, then matched.
    fn matches_query(text: &str, query: &str) -> bool {
        matches(text, &parse_query(Some(query)))
    }

    // --- normalize ---

    #[tag(unit)]
    #[test]
    fn normalize_removes_the_accents_and_lowers_the_case() {
        assert_eq!(
            normalize("Rune Ber · Charme mineur béryl — +20% À la vitesse"),
            "rune ber · charme mineur beryl — +20% a la vitesse"
        );
    }

    #[tag(unit)]
    #[test]
    fn normalize_removes_every_kind_of_mark() {
        // Mn (alphabetic: U+0345), Mc (U+0903) and Me (U+20DD): every mark (`M`)
        assert_eq!(normalize("x\u{345}y"), "xy");
        assert_eq!(normalize("क\u{903}"), "क");
        assert_eq!(normalize("a\u{20DD}b"), "ab");
        // a precomposed letter whose decomposition has two marks
        assert_eq!(normalize("ᾼ"), "α");
    }

    #[tag(unit)]
    #[test]
    fn normalize_decomposes_before_lowering_the_case() {
        // « İ » lowers to « i » + U+0307; decomposed first, the dot is a mark
        assert_eq!(normalize("İstanbul"), "istanbul");
    }

    #[tag(unit)]
    #[test]
    fn normalize_lowers_the_final_sigma() {
        assert_eq!(normalize("ΟΔΟΣ ΣΑΣ"), "οδος σας");
        assert_eq!(normalize("aΣ."), "aς.");
        assert_eq!(normalize("Σ"), "σ");
    }

    #[tag(unit)]
    #[test]
    fn normalize_lowers_the_titlecase_and_the_capital_sharp_s() {
        assert_eq!(normalize("ǅ ẞ"), "ǆ ß");
    }

    #[tag(unit)]
    #[test]
    fn normalize_replaces_the_typographic_apostrophe_and_the_no_break_space() {
        assert_eq!(normalize("L’arc\u{A0}X"), "l'arc x");
    }

    // --- ligatures ---

    #[tag(unit)]
    #[test]
    fn a_ligature_is_spelled_as_its_two_letters_the_rest_unchanged() {
        assert_eq!(
            spell_ligatures("Œil, cœur, Æther, præfix, L’Été ß"),
            "Oeil, coeur, Aether, praefix, L’Été ß"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_name_is_sorted_normalized_its_ligatures_as_two_letters() {
        let mut names = [
            "Zod", "Ofir", "Œil", "Odin", "œdème", "Afro", "Æther", "Adria", "Éclat",
        ];
        names.sort_by_key(|name| sort_text(name));
        assert_eq!(
            names,
            [
                "Adria", "Æther", "Afro", "Éclat", "Odin", "œdème", "Œil", "Ofir", "Zod"
            ]
        );
    }

    // --- words ---

    #[tag(unit)]
    #[test]
    fn words_keeps_the_letters_and_numbers_separated_by_one_space() {
        assert_eq!(
            words("Rune Ber · Charme mineur béryl — +20% à la vitesse"),
            " rune ber charme mineur beryl 20 a la vitesse "
        );
        assert_eq!(words("l’arc"), " l arc ");
        assert_eq!(words("  -Ber-  "), " ber ");
    }

    #[tag(unit)]
    #[test]
    fn words_writes_the_ligature_of_oe_as_two_letters() {
        assert_eq!(words("L’Œil, cœur"), " l oeil coeur ");
    }

    #[tag(unit)]
    #[test]
    fn words_writes_the_ligature_of_ae_as_two_letters() {
        assert_eq!(words("Æther, præfix"), " aether praefix ");
    }

    #[tag(unit)]
    #[test]
    fn words_of_a_text_without_letters_is_two_spaces() {
        assert_eq!(words(""), "  ");
        assert_eq!(words(" !! — "), "  ");
    }

    #[tag(unit)]
    #[test]
    fn words_keeps_every_kind_of_number() {
        // Nl (Roman numeral), No (fraction), Nd (Arabic-Indic digit)
        assert_eq!(words("Ⅻ ½ ٣"), " ⅻ ½ ٣ ");
    }

    #[tag(unit)]
    #[test]
    fn words_drops_the_circled_and_squared_letters_which_are_symbols() {
        // alphabetic for Rust, but of category So: not letters
        assert_eq!(words("Ⓐbc ⓩ 🄰x 🅐y 🅰z"), " bc x y z ");
    }

    #[tag(unit)]
    #[test]
    fn words_keeps_the_letters_outside_the_basic_plane() {
        assert_eq!(words("𐐀-𝔘"), " 𐐨 𝔘 ");
    }

    // --- parse_query ---

    #[tag(unit)]
    #[test]
    fn a_missing_or_blank_query_has_no_group() {
        assert_eq!(parse_query(None), Vec::<Vec<Term>>::new());
        assert_eq!(parse_query(Some("")), Vec::<Vec<Term>>::new());
        assert_eq!(parse_query(Some(" \t\n\u{A0}")), Vec::<Vec<Term>>::new());
    }

    #[tag(unit)]
    #[test]
    fn each_word_of_the_query_is_a_group_searched_at_a_word_start() {
        assert_eq!(
            parse_query(Some("VITESSE  20%")),
            vec![vec![include(" vitesse")], vec![include(" 20")]]
        );
        assert_eq!(parse_query(Some("Béryl")), vec![vec![include(" beryl")]]);
    }

    #[tag(unit)]
    #[test]
    fn a_word_with_punctuation_is_a_phrase() {
        assert_eq!(parse_query(Some("l’arc")), vec![vec![include(" l arc")]]);
    }

    #[tag(unit)]
    #[test]
    fn the_alternatives_and_the_exclusions_share_a_group() {
        assert_eq!(
            parse_query(Some("rune -jah")),
            vec![vec![include(" rune")], vec![exclude(" jah")]]
        );
        assert_eq!(
            parse_query(Some("jah|-zod|ber")),
            vec![vec![include(" jah"), exclude(" zod"), include(" ber")]]
        );
        assert_eq!(parse_query(Some("--ber")), vec![vec![exclude(" ber")]]);
    }

    #[tag(unit)]
    #[test]
    fn empty_terms_are_dropped() {
        // a lone dash, punctuation only, empty alternatives and an empty phrase
        assert_eq!(
            parse_query(Some("- !!! | \"\" jah||-")),
            vec![vec![include(" jah")]]
        );
        assert_eq!(parse_query(Some("-!!")), Vec::<Vec<Term>>::new());
    }

    #[tag(unit)]
    #[test]
    fn a_quoted_phrase_is_a_single_term() {
        assert_eq!(
            parse_query(Some("\"Charme  mineur\" rune")),
            vec![vec![include(" charme mineur")], vec![include(" rune")]]
        );
        // unclosed: the phrase runs to the end
        assert_eq!(
            parse_query(Some("rune \"charme mineur")),
            vec![vec![include(" rune")], vec![include(" charme mineur")]]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_opening_quote_does_not_end_the_current_word() {
        assert_eq!(
            parse_query(Some("ab\"cd ef\"gh")),
            vec![vec![include(" abcd ef")], vec![include(" gh")]]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_alternatives_are_trimmed_before_the_dash_is_read() {
        assert_eq!(
            parse_query(Some("\"jah | -ber\"")),
            vec![vec![include(" jah"), exclude(" ber")]]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_alternatives_are_trimmed_of_the_unicode_whitespace() {
        // the ideographic space is trimmed, a control character is not
        assert_eq!(
            parse_query(Some("\"\u{3000}-ber\"")),
            vec![vec![exclude(" ber")]]
        );
        assert_eq!(
            parse_query(Some("\"\u{1F}-ber\"")),
            vec![vec![include(" ber")]]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_words_are_separated_by_the_unicode_whitespace() {
        // the breaking spaces, U+0085 and the no-break spaces U+2007 and U+202F separate…
        assert_eq!(
            parse_query(Some("rune\u{2001}ber\u{85}jah\u{2007}zod\u{202F}ist")),
            vec![
                vec![include(" rune")],
                vec![include(" ber")],
                vec![include(" jah")],
                vec![include(" zod")],
                vec![include(" ist")]
            ]
        );
        // …but not the controls U+001C to U+001F: a phrase
        assert_eq!(
            parse_query(Some("rune\u{1C}ber\u{1F}jah")),
            vec![vec![include(" rune ber jah")]]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_number_and_a_word_of_the_sockets_are_one_phrase() {
        assert_eq!(
            parse_query(Some("sword 2 Châsses 3 skills")),
            vec![
                vec![include(" sword")],
                vec![include(" 2 chasses")],
                vec![include(" 3")],
                vec![include(" skills")]
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_number_is_apart_from_a_word_of_the_sockets_that_does_not_follow_it() {
        for (query, first, second) in [
            ("sockets 2", " sockets", " 2"),
            ("20% sockets", " 20", " sockets"),
            ("+2 sockets", " 2", " sockets"),
            ("2 sock", " 2", " sock"),
        ] {
            assert_eq!(
                parse_query(Some(query)),
                vec![vec![include(first)], vec![include(second)]],
                "{query}"
            );
        }
        assert_eq!(
            parse_query(Some("2 -sockets")),
            vec![vec![include(" 2")], vec![exclude(" sockets")]]
        );
    }

    // --- socket_text ---

    #[tag(unit)]
    #[test]
    fn the_text_of_the_sockets_holds_the_count_before_each_word() {
        assert_eq!(
            socket_text(1),
            "1 socket 1 sockets 1 socketed 1 serti 1 chasse 1 chasses 1 emplacement 1 emplacements"
        );
    }

    // --- matches ---

    #[tag(unit)]
    #[test]
    fn the_words_are_found_at_a_word_start() {
        let text = words("Rune Ber · Charme mineur béryl — +20% à la vitesse");
        assert!(matches_query(&text, "ber"));
        assert!(matches_query(&text, "beryl"));
        assert!(matches_query(&text, "rune ber"));
        assert!(matches_query(&text, "jah|ber"));
        assert!(!matches_query(&text, "eryl"));
        assert!(!matches_query(&text, "rune -charme"));
        assert!(matches_query(&text, "\"charme mineur\""));
        assert!(matches_query(&text, "VITESSE 20%"));
    }

    #[tag(unit)]
    #[test]
    fn a_ligature_and_its_two_letters_find_each_other() {
        for text in ["Œil d’Æther", "Oeil d’Aether"].map(words) {
            for query in [
                "oeil",
                "œil",
                "OEIL",
                "ŒIL",
                "oe",
                "aether",
                "ÆTHER",
                "\"œil d\"",
            ] {
                assert!(matches_query(&text, query), "{query} in {text}");
            }
            for query in ["eil", "ether", "-œil", "-oeil"] {
                assert!(!matches_query(&text, query), "{query} in {text}");
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn special_queries_match() {
        let text = words("Rune Ber · Charme mineur");
        // empty phrase, doubled spaces: ignored
        assert!(matches_query(&text, "\"\" ber   rune"));
        // a lone dash, punctuation only or an empty alternative search nothing
        assert!(matches_query(&text, "- !!! |"));
        // exclusion of a missing word: kept; of a present word: dropped
        assert!(matches_query(&text, "rune -jah"));
        assert!(matches_query(&text, "jah|-zod"));
        assert!(!matches_query(&text, "jah|-ber"));
    }

    #[tag(unit)]
    #[test]
    fn every_group_must_match() {
        let text = words("Rune Ber");
        assert!(matches(&text, &[]));
        assert!(matches(
            &text,
            &[vec![include(" ber")], vec![include(" rune")]]
        ));
        assert!(!matches(
            &text,
            &[vec![include(" ber")], vec![include(" jah")]]
        ));
        assert!(!matches(
            &text,
            &[vec![include(" jah")], vec![include(" ber")]]
        ));
        assert!(!matches(&text, &[vec![]]));
    }

    #[tag(unit)]
    #[test]
    fn an_exclusion_matches_when_its_word_is_absent() {
        let text = words("Rune Ber");
        assert!(matches(&text, &[vec![exclude(" jah")]]));
        assert!(!matches(&text, &[vec![exclude(" ber")]]));
        assert!(matches(&text, &[vec![exclude(" ber"), include(" rune")]]));
    }

    #[tag(unit)]
    #[test]
    fn a_phrase_must_be_found_in_order() {
        let text = words("Ber Rune");
        assert!(!matches_query(&text, "\"rune ber\""));
        assert!(matches_query(&text, "\"ber rune\""));
        // a control character joins a phrase, a no-break space separates two words
        assert!(!matches_query(&text, "rune\u{1F}ber"));
        assert!(matches_query(&text, "rune\u{2007}ber"));
    }
}
