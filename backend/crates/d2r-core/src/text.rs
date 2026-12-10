//! Lengths of texts as Windows and the browsers count them.

/// Length of `text` in UTF-16 units, as Windows counts a file name and the browsers a
/// `maxlength`: a character beyond U+FFFF counts twice.
pub fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

#[cfg(test)]
mod tests {
    use super::utf16_len;

    #[test]
    fn a_character_beyond_the_bmp_counts_twice_an_accented_one_once() {
        assert_eq!(utf16_len(""), 0);
        assert_eq!(utf16_len("abc"), 3);
        assert_eq!(utf16_len("é"), 1);
        assert_eq!(utf16_len("\u{1F600}x"), 3);
    }
}
