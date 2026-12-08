//! Ledgers of the quality gates: exact sets of exceptions, one `key | justification` line
//! per exception (format of `doc/developpement/testing.md`).

use std::cmp::Ordering;
use std::collections::BTreeMap;

/// Separator between the key and the justification (its last occurrence on the line).
pub const SEPARATOR: &str = " | ";

/// Start of the [`compare`] message for a gap found but missing from the ledger.
pub const UNLISTED_GAP: &str = "écart absent du registre : ";

/// Multiset of the keys of a ledger, in file order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ledger {
    keys: Vec<String>,
}

impl Ledger {
    /// Parses a ledger: the key is what precedes the last separator of the line (it may
    /// contain some), the justification what follows it, mandatory and never `DETTE`.
    pub fn parse(text: &str) -> Result<Ledger, String> {
        let mut keys = Vec::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let content = line.trim();
            if content.is_empty() || content.starts_with('#') {
                continue;
            }
            let Some((key, justification)) = line
                .rsplit_once(SEPARATOR)
                .map(|(key, justification)| (key.trim(), justification.trim()))
                .filter(|(_, justification)| !justification.is_empty())
            else {
                return Err(format!(
                    "ligne {number} : justification absente (format « clé | justification »)"
                ));
            };
            if justification.starts_with("DETTE") {
                return Err(format!(
                    "ligne {number} : une justification DETTE n'est plus admise"
                ));
            }
            keys.push(key.to_string());
        }
        Ok(Ledger { keys })
    }

    /// Listed keys, one per line, in file order.
    pub fn keys(&self) -> &[String] {
        &self.keys
    }
}

/// Compares the gaps found to the ledger: sorted messages, empty if compliant.
pub fn compare(found_gaps: &[String], ledger: &Ledger) -> Vec<String> {
    let mut balance: BTreeMap<&str, isize> = BTreeMap::new();
    for key in found_gaps {
        *balance.entry(key).or_default() += 1;
    }
    for key in &ledger.keys {
        *balance.entry(key).or_default() -= 1;
    }
    let mut messages = Vec::new();
    for (key, count) in balance {
        let message = match count.cmp(&0) {
            Ordering::Greater => format!("{UNLISTED_GAP}{key}"),
            Ordering::Less => format!("ligne périmée du registre (à retirer) : {key}"),
            Ordering::Equal => continue,
        };
        messages.extend(std::iter::repeat_n(message, count.unsigned_abs()));
    }
    messages.sort();
    messages
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|v| v.to_string()).collect()
    }

    #[test]
    fn empty_lines_and_comments_are_ignored() {
        let text = "# header\n\n   \n  # indented comment\na.rs | justified\n";
        let ledger = Ledger::parse(text).unwrap();
        assert_eq!(ledger.keys(), strings(&["a.rs"]));
    }

    #[test]
    fn the_key_and_the_justification_are_trimmed() {
        let text = "  src/a.rs   |   reason A  \nsrc/b.rs | reason B\n";
        let ledger = Ledger::parse(text).unwrap();
        assert_eq!(ledger.keys(), strings(&["src/a.rs", "src/b.rs"]));
    }

    #[test]
    fn a_key_containing_the_separator_is_kept_whole() {
        let text = "src/a.rs: replace | with ^ in f | equivalent because the bits are disjoint\n";
        let ledger = Ledger::parse(text).unwrap();
        assert_eq!(ledger.keys(), strings(&["src/a.rs: replace | with ^ in f"]));
    }

    #[test]
    fn a_line_without_justification_is_refused_with_its_number() {
        let error = Ledger::parse("# header\nsrc/a.rs\n").unwrap_err();
        assert!(error.contains("ligne 2"), "message: {error}");
    }

    #[test]
    fn an_empty_justification_is_refused_with_its_number() {
        let error = Ledger::parse("src/a.rs | ok\nsrc/b.rs |   \n").unwrap_err();
        assert!(error.contains("ligne 2"), "message: {error}");
    }

    #[test]
    fn a_line_without_a_spaced_separator_is_refused() {
        let error = Ledger::parse("src/a.rs|justification\n").unwrap_err();
        assert!(error.contains("ligne 1"), "message: {error}");
    }

    #[test]
    fn a_dette_justification_is_refused_with_its_number() {
        let error = Ledger::parse("a.rs | ok\n\nb.rs | DETTE : later\n").unwrap_err();
        assert!(error.contains("ligne 3"), "message: {error}");
        assert!(error.contains("DETTE"), "message: {error}");
    }

    #[test]
    fn an_empty_ledger_without_gaps_is_compliant() {
        let ledger = Ledger::parse("# nothing\n").unwrap();
        assert!(ledger.keys().is_empty());
        assert!(compare(&[], &ledger).is_empty());
    }

    #[test]
    fn a_ledger_equal_to_the_gaps_is_compliant() {
        let ledger = Ledger::parse("a | r\nb | r\na | r\n").unwrap();
        assert!(compare(&strings(&["b", "a", "a"]), &ledger).is_empty());
    }

    #[test]
    fn a_gap_found_twice_but_listed_once_is_reported() {
        let ledger = Ledger::parse("a | r\n").unwrap();
        assert_eq!(
            compare(&strings(&["a", "a"]), &ledger),
            strings(&["écart absent du registre : a"])
        );
    }

    #[test]
    fn a_key_listed_twice_but_found_once_is_stale() {
        let ledger = Ledger::parse("a | r\na | r\n").unwrap();
        assert_eq!(
            compare(&strings(&["a"]), &ledger),
            strings(&["ligne périmée du registre (à retirer) : a"])
        );
    }

    #[test]
    fn messages_are_sorted() {
        let ledger = Ledger::parse("z | r\nb | r\n").unwrap();
        assert_eq!(
            compare(&strings(&["y", "c"]), &ledger),
            strings(&[
                "ligne périmée du registre (à retirer) : b",
                "ligne périmée du registre (à retirer) : z",
                "écart absent du registre : c",
                "écart absent du registre : y",
            ])
        );
    }
}
