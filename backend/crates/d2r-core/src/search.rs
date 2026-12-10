//! Text search: normalization of the searched text and of the query, query syntax and matching.
//! Port of the pure part of the Java `SaveLibrary` search (`normalize`, `words`, `parseQuery`,
//! `matches`).
//!
//! Query syntax: words separated by spaces (all required), "exact phrases" in double quotes,
//! alternatives with `|`, exclusion with `-word`. Each word is searched at the start of a word.

use d2r_save::txt_table::trim;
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

/// Normalized text for the search: canonical decomposition, marks removed (`\p{M}`), lowercase
/// (`toLowerCase(Locale.ROOT)`, final sigma included), typographic apostrophe and no-break space
/// replaced by their ASCII forms.
pub fn normalize(s: &str) -> String {
    let without_marks: String = s.nfd().filter(|&c| !is_combining_mark(c)).collect();
    without_marks
        .to_lowercase()
        .replace('’', "'")
        .replace('\u{A0}', " ")
}

/// Letter or number of the normalized text (`[\p{L}\p{N}]` in Java). `is_alphanumeric` is
/// `Alphabetic` or `N`; besides the marks, which [`normalize`] has removed, `Alphabetic` only adds
/// to `L` the circled and squared Latin letters, of category `So` (checked on the whole of Unicode
/// against Java 27).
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

/// Words of the normalized `s`, separated by one space, without surrounding spaces.
fn word_list(s: &str) -> String {
    normalize(s)
        .split(|c| !is_word_char(c))
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Text reduced to words (letters and numbers) separated by one space, surrounded by spaces.
pub fn words(s: &str) -> String {
    format!(" {} ", word_list(s))
}

/// `Character.isWhitespace` of Java on a normalized text: U+001C to U+001F count, U+0085 and the
/// no-break spaces U+2007 and U+202F do not (U+00A0 is already replaced by [`normalize`]).
fn is_java_whitespace(c: char) -> bool {
    matches!(c, '\u{1C}'..='\u{1F}')
        || (c.is_whitespace() && !matches!(c, '\u{85}' | '\u{2007}' | '\u{202F}'))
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
        } else if !quoted && is_java_whitespace(c) {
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

/// Term of one alternative (`String.trim` first, then the leading `-`), `None` without words. A
/// lone `-` has no words either way.
fn alternative(alt: &str) -> Option<Term> {
    let alt = trim(alt);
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
    split_terms(&normalize(q))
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
    use super::{Term, matches, normalize, parse_query, words};

    fn include(word: &str) -> Term {
        Term::Include(String::from(word))
    }

    fn exclude(word: &str) -> Term {
        Term::Exclude(String::from(word))
    }

    /// `SearchTestAccess.matches` of the Java tests: the query parsed, then matched.
    fn matches_query(text: &str, query: &str) -> bool {
        matches(text, &parse_query(Some(query)))
    }

    // --- normalize ---

    #[test]
    fn normalize_removes_the_accents_and_lowers_the_case() {
        assert_eq!(
            normalize("Rune Ber · Charme mineur béryl — +20% À la vitesse"),
            "rune ber · charme mineur beryl — +20% a la vitesse"
        );
    }

    #[test]
    fn normalize_removes_every_kind_of_mark() {
        // Mn (alphabetic: U+0345), Mc (U+0903) and Me (U+20DD), like `\p{M}` in Java
        assert_eq!(normalize("x\u{345}y"), "xy");
        assert_eq!(normalize("क\u{903}"), "क");
        assert_eq!(normalize("a\u{20DD}b"), "ab");
        // a precomposed letter whose decomposition has two marks
        assert_eq!(normalize("ᾼ"), "α");
    }

    #[test]
    fn normalize_decomposes_before_lowering_the_case() {
        // Java and Rust lower « İ » to « i » + U+0307; decomposed first, the dot is a mark
        assert_eq!(normalize("İstanbul"), "istanbul");
    }

    #[test]
    fn normalize_lowers_the_final_sigma_like_java() {
        assert_eq!(normalize("ΟΔΟΣ ΣΑΣ"), "οδος σας");
        assert_eq!(normalize("aΣ."), "aς.");
        assert_eq!(normalize("Σ"), "σ");
    }

    #[test]
    fn normalize_lowers_the_titlecase_and_the_capital_sharp_s() {
        assert_eq!(normalize("ǅ ẞ"), "ǆ ß");
    }

    #[test]
    fn normalize_replaces_the_typographic_apostrophe_and_the_no_break_space() {
        assert_eq!(normalize("L’arc\u{A0}X"), "l'arc x");
    }

    // --- words ---

    #[test]
    fn words_keeps_the_letters_and_numbers_separated_by_one_space() {
        assert_eq!(
            words("Rune Ber · Charme mineur béryl — +20% à la vitesse"),
            " rune ber charme mineur beryl 20 a la vitesse "
        );
        assert_eq!(words("l’arc"), " l arc ");
        assert_eq!(words("  -Ber-  "), " ber ");
    }

    #[test]
    fn words_of_a_text_without_letters_is_two_spaces() {
        assert_eq!(words(""), "  ");
        assert_eq!(words(" !! — "), "  ");
    }

    #[test]
    fn words_keeps_every_kind_of_number() {
        // Nl (Roman numeral), No (fraction), Nd (Arabic-Indic digit)
        assert_eq!(words("Ⅻ ½ ٣"), " ⅻ ½ ٣ ");
    }

    #[test]
    fn words_drops_the_circled_and_squared_letters_which_are_symbols() {
        // alphabetic for Rust, but of category So: not `\p{L}` in Java
        assert_eq!(words("Ⓐbc ⓩ 🄰x 🅐y 🅰z"), " bc x y z ");
    }

    #[test]
    fn words_keeps_the_letters_outside_the_basic_plane() {
        assert_eq!(words("𐐀-𝔘"), " 𐐨 𝔘 ");
    }

    // --- parse_query ---

    #[test]
    fn a_missing_or_blank_query_has_no_group() {
        assert_eq!(parse_query(None), Vec::<Vec<Term>>::new());
        assert_eq!(parse_query(Some("")), Vec::<Vec<Term>>::new());
        assert_eq!(parse_query(Some(" \t\n\u{A0}")), Vec::<Vec<Term>>::new());
    }

    #[test]
    fn each_word_of_the_query_is_a_group_searched_at_a_word_start() {
        assert_eq!(
            parse_query(Some("VITESSE  20%")),
            vec![vec![include(" vitesse")], vec![include(" 20")]]
        );
        assert_eq!(parse_query(Some("Béryl")), vec![vec![include(" beryl")]]);
    }

    #[test]
    fn a_word_with_punctuation_is_a_phrase() {
        assert_eq!(parse_query(Some("l’arc")), vec![vec![include(" l arc")]]);
    }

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

    #[test]
    fn empty_terms_are_dropped() {
        // a lone dash, punctuation only, empty alternatives and an empty phrase
        assert_eq!(
            parse_query(Some("- !!! | \"\" jah||-")),
            vec![vec![include(" jah")]]
        );
        assert_eq!(parse_query(Some("-!!")), Vec::<Vec<Term>>::new());
    }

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

    #[test]
    fn an_opening_quote_does_not_end_the_current_word() {
        assert_eq!(
            parse_query(Some("ab\"cd ef\"gh")),
            vec![vec![include(" abcd ef")], vec![include(" gh")]]
        );
    }

    #[test]
    fn the_alternatives_are_trimmed_before_the_dash_is_read() {
        assert_eq!(
            parse_query(Some("\"jah | -ber\"")),
            vec![vec![include(" jah"), exclude(" ber")]]
        );
    }

    #[test]
    fn the_alternatives_are_trimmed_like_java() {
        // `String.trim`: every character up to U+0020, and nothing else
        assert_eq!(
            parse_query(Some("\"\u{1F}-ber\"")),
            vec![vec![exclude(" ber")]]
        );
        assert_eq!(
            parse_query(Some("\"\u{3000}-ber\"")),
            vec![vec![include(" ber")]]
        );
    }

    #[test]
    fn the_words_are_separated_by_the_java_whitespace() {
        // `Character.isWhitespace`: U+001C to U+001F and the breaking spaces separate…
        assert_eq!(
            parse_query(Some("rune\u{1F}ber\u{2001}jah\u{3000}zod")),
            vec![
                vec![include(" rune")],
                vec![include(" ber")],
                vec![include(" jah")],
                vec![include(" zod")]
            ]
        );
        // …but not U+0085 nor the no-break spaces U+2007 and U+202F: a phrase
        assert_eq!(
            parse_query(Some("rune\u{85}ber\u{2007}jah\u{202F}zod")),
            vec![vec![include(" rune ber jah zod")]]
        );
    }

    // --- matches ---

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

    #[test]
    fn special_queries_match_like_java() {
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

    #[test]
    fn an_exclusion_matches_when_its_word_is_absent() {
        let text = words("Rune Ber");
        assert!(matches(&text, &[vec![exclude(" jah")]]));
        assert!(!matches(&text, &[vec![exclude(" ber")]]));
        assert!(matches(&text, &[vec![exclude(" ber"), include(" rune")]]));
    }

    #[test]
    fn a_phrase_must_be_found_in_order() {
        let text = words("Ber Rune");
        assert!(!matches_query(&text, "\"rune ber\""));
        assert!(matches_query(&text, "\"ber rune\""));
        assert!(matches_query(&text, "rune\u{1F}ber"));
        assert!(!matches_query(&text, "rune\u{2007}ber"));
    }
}
