//! Texts: their length as Windows and the browsers count it, and whether they are blank.

/// Length of `text` in UTF-16 units, as Windows counts a file name and the browsers a
/// `maxlength`: a character beyond U+FFFF counts twice.
pub fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// `text` as it is, spaces around it included; none when it is missing or blank.
pub fn not_blank<T: AsRef<str>>(text: Option<T>) -> Option<T> {
    text.filter(|text| !text.as_ref().trim().is_empty())
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{not_blank, utf16_len};

    #[tag(unit)]
    #[test]
    fn a_character_beyond_the_bmp_counts_twice_an_accented_one_once() {
        assert_eq!(utf16_len(""), 0);
        assert_eq!(utf16_len("abc"), 3);
        assert_eq!(utf16_len("é"), 1);
        assert_eq!(utf16_len("\u{1F600}x"), 3);
    }

    #[tag(unit)]
    #[test]
    fn a_missing_or_blank_text_is_none() {
        assert_eq!(not_blank(None::<&str>), None);
        assert_eq!(not_blank(Some("")), None);
        assert_eq!(not_blank(Some(" \t\u{A0}")), None);
    }

    #[tag(unit)]
    #[test]
    fn a_text_is_kept_as_it_is_with_the_spaces_around_it() {
        assert_eq!(not_blank(Some("Mules")), Some("Mules"));
        assert_eq!(not_blank(Some(" Mules ")), Some(" Mules "));
        assert_eq!(
            not_blank(Some(" Mules ".to_owned())),
            Some(" Mules ".to_owned())
        );
    }
}
