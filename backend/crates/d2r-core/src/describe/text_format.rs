//! Formatting of the game texts: printf formats (`%+d to Strength`), positional arguments
//! (`%0%% chance to cast level %1 %2`) and French agreement rules (`a0n1:%1 %0` with variants
//! `[ms]solide[fs]solide…`).
//!
//! The cases that the game tables never contain panic: an agreement rule without
//! noun, an argument index out of range, a `%` at the end of a format.

use d2r_save::txt_table::trim;

/// Argument of [`format`]: a number or a text (a text goes through [`plain`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arg<'a> {
    /// Number.
    Int(i64),
    /// Text, possibly tagged or colored.
    Text(&'a str),
}

/// Start of a color code; the character after it is part of the code.
const COLOR: &str = "ÿc";

/// Gender tag at the start of `text` (`[` two lowercase ASCII letters `]`), without brackets.
fn tag_at(text: &str) -> Option<&str> {
    match text.as_bytes() {
        [b'[', a, b, b']', ..] if a.is_ascii_lowercase() && b.is_ascii_lowercase() => {
            Some(&text[1..3])
        }
        _ => None,
    }
}

/// Gender tags of `text`, in order: byte position of the `[` and tag.
fn tags(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.match_indices('[')
        .filter_map(|(start, _)| tag_at(&text[start..]).map(|tag| (start, tag)))
}

/// Variants of a tagged text, in order of appearance: gender → text. Tag `""` if untagged. A
/// repeated tag keeps its first variant; the text before the first tag is dropped (in the game
/// tables, a tagged text always starts with its first tag).
fn variants(text: &str) -> Vec<(&str, &str)> {
    let tags: Vec<_> = tags(text).collect();
    if tags.is_empty() {
        return vec![("", text)];
    }
    let mut result: Vec<(&str, &str)> = Vec::new();
    for (i, &(start, tag)) in tags.iter().enumerate() {
        let end = tags.get(i + 1).map_or(text.len(), |&(next, _)| next);
        if result.iter().all(|&(known, _)| known != tag) {
            result.push((tag, &text[start + "[..]".len()..end]));
        }
    }
    result
}

/// Removes the color codes: `ÿc` and the character after it, whatever it is (a line
/// terminator included; no game text has one).
fn remove_colors(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(COLOR) {
        let mut after = rest[at + COLOR.len()..].chars();
        if after.next().is_none() {
            break;
        }
        out.push_str(&rest[..at]);
        rest = after.as_str();
    }
    out.push_str(rest);
    out
}

/// Text without gender tags (first variant) nor color codes, trimmed of the characters up to
/// U+0020 (the non-breaking space stays).
pub fn plain(text: &str) -> String {
    trim(&remove_colors(variants(text)[0].1)).to_owned()
}

/// Gender of a tagged noun (`[fs]Coiffe` → `fs`), if any.
fn gender(text: &str) -> Option<&str> {
    tags(text).next().map(|(_, tag)| tag)
}

/// Variant of `text` for `gender`, else its first variant.
fn agree<'a>(text: &'a str, gender: Option<&str>) -> &'a str {
    let variants = variants(text);
    gender
        .and_then(|gender| variants.iter().find(|&&(tag, _)| tag == gender))
        .unwrap_or(&variants[0])
        .1
}

/// Agreement rule at the start of a format (`a0n1:`): the rule (`a0n1`) and the rest.
fn rule(format: &str) -> Option<(&str, &str)> {
    let (rule, rest) = format.split_once(':')?;
    let is_rule = !rule.is_empty()
        && rule
            .as_bytes()
            .chunks(2)
            .all(|pair| matches!(pair, [b'a' | b'n', b'0'..=b'9']));
    is_rule.then_some((rule, rest))
}

/// Argument index written by an ASCII digit.
fn index(digit: u8) -> usize {
    usize::from(digit - b'0')
}

/// Formats the name of an item: the arguments are texts, possibly tagged. An agreement rule
/// (`a0n1:`) names the noun (`n`) whose gender agrees the adjectives (`a`).
pub fn format_name(format: &str, args: &[&str]) -> String {
    let mut texts = args.to_vec();
    let mut format = format;
    if let Some((rule, rest)) = rule(format) {
        format = rest;
        let rule = rule.as_bytes();
        let noun = rule
            .iter()
            .position(|&c| c == b'n')
            .expect("rule with a noun");
        let gender = gender(args[index(rule[noun + 1])]);
        for pair in rule.chunks(2) {
            if pair[0] == b'a' {
                let adjective = index(pair[1]);
                texts[adjective] = agree(args[adjective], gender);
            }
        }
    }
    let values: Vec<_> = texts.into_iter().map(Arg::Text).collect();
    clean_spaces(&self::format(format, &values))
}

/// An ASCII space: space, `\t`, `\n`, `\x0B`, `\f`, `\r` (not the non-breaking space).
fn is_ascii_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\u{b}' | '\u{c}' | '\r')
}

/// Replaces each run of at least two ASCII spaces with a space, then trims the characters up
/// to U+0020.
fn clean_spaces(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(is_ascii_space) {
        let after = rest[start..].trim_start_matches(is_ascii_space);
        let run = &rest[start..rest.len() - after.len()];
        out.push_str(&rest[..start]);
        out.push_str(if run.len() > 1 { " " } else { run });
        rest = after;
    }
    out.push_str(rest);
    trim(&out).to_owned()
}

/// Simplified printf, limited to what the game texts use: `%d` `%i` `%u` `%s`, the `+` flag,
/// `%%` and the positional arguments `%0..%9`. Each format gets all the arguments it names.
pub fn format(format: &str, args: &[Arg]) -> String {
    // French typography: "%d%<non-breaking space>%" means "%d %%"
    let format = remove_colors(format).replace("%\u{a0}%", "\u{a0}%%");
    let mut out = String::with_capacity(format.len());
    let mut next = args.iter();
    let mut chars = format.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        match chars.next().expect("conversion after %") {
            '%' => out.push('%'),
            digit @ '0'..='9' => out.push_str(&text(args[index(digit as u8)], false)),
            flag => {
                // conversion (d, i, u or s), with or without the + flag
                let plus = flag == '+';
                if plus {
                    chars.next();
                }
                out.push_str(&text(*next.next().expect("argument"), plus));
            }
        }
    }
    trim(&out).to_owned()
}

/// Text of an argument, signed if `plus` and positive.
fn text(arg: Arg, plus: bool) -> String {
    match arg {
        Arg::Int(value) if plus && value >= 0 => format!("+{value}"),
        Arg::Int(value) => value.to_string(),
        Arg::Text(text) => plain(text),
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{Arg, format, format_name, gender, plain, variants};

    #[tag(unit)]
    #[test]
    fn an_untagged_text_has_a_single_variant_without_tag() {
        assert_eq!(variants("Cap"), vec![("", "Cap")]);
    }

    #[tag(unit)]
    #[test]
    fn the_variants_of_a_tagged_text_come_in_order_of_appearance() {
        assert_eq!(
            variants(
                "[fs]sertie de gemmes[ms]serti de gemmes[fp]serties de gemmes[mp]sertis de gemmes"
            ),
            vec![
                ("fs", "sertie de gemmes"),
                ("ms", "serti de gemmes"),
                ("fp", "serties de gemmes"),
                ("mp", "sertis de gemmes"),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_repeated_tag_keeps_its_first_variant() {
        assert_eq!(
            variants("[ms]maudit[fs]maudite[ms]maudits"),
            vec![("ms", "maudit"), ("fs", "maudite")]
        );
    }

    #[tag(unit)]
    #[test]
    fn only_two_lowercase_letters_in_brackets_make_a_tag() {
        let text = "• Maintenez ÿc4[%s]ÿc0 [MS] [abc] [m] [é] [f1] enfoncé pour courir";
        assert_eq!(variants(text), vec![("", text)]);
    }

    #[tag(unit)]
    #[test]
    fn the_gender_is_the_first_tag() {
        assert_eq!(
            gender("[fs]sertie de gemmes[ms]serti de gemmes"),
            Some("fs")
        );
        assert_eq!(gender("[ms]Casque"), Some("ms"));
    }

    #[tag(unit)]
    #[test]
    fn an_untagged_text_has_no_gender() {
        assert_eq!(gender("Cap [%s]"), None);
    }

    #[tag(unit)]
    #[test]
    fn plain_keeps_the_first_variant() {
        assert_eq!(
            plain("[ms]résilient[fs]résiliente[mp]résilients"),
            "résilient"
        );
        assert_eq!(plain("[fs]Coiffe du griffon"), "Coiffe du griffon");
        assert_eq!(plain("Griffon's Eye"), "Griffon's Eye");
    }

    #[tag(unit)]
    #[test]
    fn plain_removes_the_color_codes() {
        assert_eq!(
            plain("ÿc0Vous chuchotez à ÿc1%sÿc0 : %sÿc;"),
            "Vous chuchotez à %s : %s"
        );
        // the character after `ÿc` goes, even outside ASCII
        assert_eq!(plain("ÿcéRune"), "Rune");
    }

    #[tag(unit)]
    #[test]
    fn a_color_code_without_its_character_stays() {
        assert_eq!(plain("ÿc"), "ÿc");
    }

    #[tag(unit)]
    #[test]
    fn plain_trims_the_characters_up_to_space() {
        // the characters <= U+0020 are stripped, not the non-breaking space
        assert_eq!(plain("\u{1} \tCoiffe\u{a0}\r\n"), "Coiffe\u{a0}");
    }

    #[tag(unit)]
    #[test]
    fn format_writes_the_numbers_with_or_without_sign() {
        assert_eq!(
            format("%+d to Strength", &[Arg::Int(15)]),
            "+15 to Strength"
        );
        assert_eq!(format("%+d à la Force", &[Arg::Int(-5)]), "-5 à la Force");
        assert_eq!(format("%+d to Strength", &[Arg::Int(0)]), "+0 to Strength");
        assert_eq!(
            format("Force nécessaire : %d", &[Arg::Int(-3)]),
            "Force nécessaire : -3"
        );
    }

    #[tag(unit)]
    #[test]
    fn format_takes_the_conversions_in_order() {
        assert_eq!(
            format("Expérience : %u / %u", &[Arg::Int(10), Arg::Int(2000)]),
            "Expérience : 10 / 2000"
        );
        assert_eq!(format("Serti (%i)", &[Arg::Int(4)]), "Serti (4)");
        assert_eq!(
            format("%s : %d", &[Arg::Text("Nova"), Arg::Int(7)]),
            "Nova : 7"
        );
    }

    #[tag(unit)]
    #[test]
    fn format_writes_a_number_for_s_and_a_text_for_d() {
        assert_eq!(
            format("%s-%d", &[Arg::Int(3), Arg::Text("[ms]sept")]),
            "3-sept"
        );
    }

    #[tag(unit)]
    #[test]
    fn format_doubles_the_percent_sign() {
        assert_eq!(
            format("Augmente les points de vie max. de %d%%", &[Arg::Int(20)]),
            "Augmente les points de vie max. de 20%"
        );
    }

    #[tag(unit)]
    #[test]
    fn format_reads_the_positional_arguments() {
        assert_eq!(
            format(
                "%0%% de chances de lancer %2 - niv. %1 quand vous mourez",
                &[Arg::Int(100), Arg::Int(44), Arg::Text("[fs]Nova")]
            ),
            "100% de chances de lancer Nova - niv. 44 quand vous mourez"
        );
    }

    #[tag(unit)]
    #[test]
    fn format_reads_the_french_typography_of_the_percent_sign() {
        assert_eq!(
            format(
                "Dégâts physiques subis réduits de %d%\u{a0}%",
                &[Arg::Int(15)]
            ),
            "Dégâts physiques subis réduits de 15\u{a0}%"
        );
        assert_eq!(
            format(
                "%s : %+d%\u{a0}% de dégâts subis par niveau",
                &[Arg::Text("Frappe"), Arg::Int(3)]
            ),
            "Frappe : +3\u{a0}% de dégâts subis par niveau"
        );
    }

    #[tag(unit)]
    #[test]
    fn format_removes_the_color_codes_of_the_format() {
        assert_eq!(
            format("Defense: ÿcU(%d-%d)ÿc3", &[Arg::Int(10), Arg::Int(20)]),
            "Defense: (10-20)"
        );
    }

    #[tag(unit)]
    #[test]
    fn format_passes_the_texts_through_plain_and_trims() {
        assert_eq!(
            format(
                "\u{a0}ÿc0Vous chuchotez à ÿc1%sÿc0 : %s",
                &[Arg::Text(" ÿc4Toto "), Arg::Text("\t")]
            ),
            "\u{a0}Vous chuchotez à Toto :"
        );
    }

    #[tag(unit)]
    #[test]
    fn format_name_without_rule_takes_the_plain_texts() {
        assert_eq!(
            format_name("%0 %1 %2", &["Sturdy", "Cap", "of the Fox"]),
            "Sturdy Cap of the Fox"
        );
    }

    #[tag(unit)]
    #[test]
    fn format_name_agrees_the_adjective_with_a_feminine_noun() {
        assert_eq!(
            format_name(
                "a0n1:%1 %0 %2",
                &[
                    "[ms]résilient[fs]résiliente[mp]résilients[fp]résilientes",
                    "[fs]Coiffe",
                    "du renard"
                ]
            ),
            "Coiffe résiliente du renard"
        );
    }

    #[tag(unit)]
    #[test]
    fn format_name_agrees_the_adjective_with_a_masculine_noun() {
        assert_eq!(
            format_name(
                "a0n1:%1 %0",
                &["[fs]sertie de gemmes[ms]serti de gemmes", "[ms]Casque"]
            ),
            "Casque serti de gemmes"
        );
    }

    #[tag(unit)]
    #[test]
    fn format_name_keeps_the_first_variant_without_gender_or_variant() {
        // untagged noun: no gender
        assert_eq!(
            format_name("a0n1:%1 %0", &["[fs]solide[ms]solide[fp]solides", "Anneau"]),
            "Anneau solide"
        );
        // untagged adjective: no variant for the gender of the noun
        assert_eq!(
            format_name("a0n1:%1 %0", &["ÿc3 de Sang ", "[fs]Coiffe"]),
            "Coiffe de Sang"
        );
        // the variant of the gender is missing
        assert_eq!(
            format_name("a0n1:%1 %0", &["[ms]maudit[fs]maudite", "[fp]Bottes"]),
            "Bottes maudit"
        );
    }

    #[tag(unit)]
    #[test]
    fn format_name_reads_a_rule_naming_any_argument() {
        assert_eq!(
            format_name("a1n0:%0 %1", &["[fs]Coiffe", "[ms]robuste[fs]robuste ÿc1"]),
            "Coiffe robuste"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_format_name_without_letter_and_digit_before_its_colon_has_no_rule() {
        assert_eq!(format_name(": %0", &["Cap"]), ": Cap");
        assert_eq!(format_name("a0n1 : %0", &["Cap"]), "a0n1 : Cap");
    }

    #[tag(unit)]
    #[test]
    fn format_name_merges_the_spaces_left_by_an_empty_argument() {
        assert_eq!(
            format_name("a0n1:%1 %0 %2", &["", "[fs]Coiffe", "du renard"]),
            "Coiffe du renard"
        );
    }

    #[tag(unit)]
    #[test]
    fn format_name_merges_ascii_spaces_but_not_the_non_breaking_space() {
        // space, \t, \n, \x0B, \f, \r; a single one stays as is
        assert_eq!(
            format_name("%0 \u{b}\u{c}%1\t%2\u{a0} %0", &["a", "b", "c"]),
            "a b\tc\u{a0} a"
        );
        assert_eq!(format_name("%0\r\n%1", &["a", "b"]), "a b");
    }
}
