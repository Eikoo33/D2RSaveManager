//! Text helpers that behave like their Java counterparts.

/// Whether a text is empty or only whitespace, like `String.isBlank` in Java.
pub(crate) fn is_blank(text: &str) -> bool {
    text.chars().all(is_java_whitespace)
}

/// Whitespace like `Character.isWhitespace` in Java: the Unicode separators except the
/// non-breaking ones, the controls `\t` to `\r` and `\u{1C}` to `\u{1F}`, but not `\u{85}`.
fn is_java_whitespace(c: char) -> bool {
    matches!(c, '\u{1C}'..='\u{1F}')
        || (c.is_whitespace() && !matches!(c, '\u{85}' | '\u{A0}' | '\u{2007}' | '\u{202F}'))
}

/// A text without its leading and trailing characters up to U+0020, like `String.trim` in
/// Java (and unlike `str::trim`, which removes the Unicode whitespace).
pub(crate) fn trim(text: &str) -> &str {
    text.trim_matches(|c| c <= ' ')
}
