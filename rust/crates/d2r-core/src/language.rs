//! Languages of the game texts. The language is a parameter: there is no current language.

/// Language of a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    /// English (`enUS`).
    En,
    /// French (`frFR`).
    Fr,
}
