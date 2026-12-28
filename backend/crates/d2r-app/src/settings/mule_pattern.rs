//! The pattern of the mules, the setting `mule_regex`: which characters are mules by their name.

use d2r_core::text::not_blank;
use regex::Regex;

use super::mule_regex;

/// The pattern of the mules, ready to be matched: the same rule as `isMule` of the front end.
#[derive(Debug)]
pub struct MulePattern(Option<Regex>);

impl MulePattern {
    /// The pattern `regex` of the settings, trimmed; no name matches an empty or invalid one.
    pub fn of(regex: &str) -> Self {
        let regex = not_blank(Some(regex)).and_then(|regex| mule_regex(regex).ok());
        MulePattern(regex)
    }

    /// Whether the character `name` is a mule: the pattern is found in it, whatever the case.
    pub fn is_mule(&self, name: &str) -> bool {
        self.0.as_ref().is_some_and(|regex| regex.is_match(name))
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::MulePattern;

    /// Those of a few names that the pattern `regex` takes for mules.
    fn mules(regex: &str) -> Vec<&'static str> {
        let pattern = MulePattern::of(regex);
        let mut names = vec!["MuleItemV", "mule-OneHand", "TotoI", "Eikar", "OldMule"];
        names.retain(|name| pattern.is_mule(name));
        names
    }

    #[tag(unit)]
    #[test]
    fn a_mule_is_a_name_that_holds_the_pattern_whatever_the_case() {
        assert_eq!(
            mules("^(Mule|Toto)"),
            ["MuleItemV", "mule-OneHand", "TotoI"]
        );
        assert_eq!(mules(" MULE "), ["MuleItemV", "mule-OneHand", "OldMule"]);
    }

    #[tag(unit)]
    #[test]
    fn an_empty_or_invalid_pattern_makes_no_mule() {
        for regex in ["", "  ", "("] {
            assert!(mules(regex).is_empty(), "{regex:?}");
        }
    }
}
