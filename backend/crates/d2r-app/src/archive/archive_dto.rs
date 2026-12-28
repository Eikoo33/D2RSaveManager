//! Result of the archiving of a character.

use serde::Serialize;

/// A character moved by the archiving.
#[derive(Debug, PartialEq, Serialize)]
pub struct MoveResult {
    /// Name of the character.
    pub name: String,
    /// Folder it left, empty for the active characters.
    pub from: String,
    /// Folder it went to, as asked (empty for the active characters).
    pub to: String,
    /// Names of its files that moved.
    pub files: Vec<String>,
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::MoveResult;

    #[tag(unit)]
    #[test]
    fn a_moved_character_is_written_with_the_names_of_the_api() {
        let moved = MoveResult {
            name: "Lydia".to_owned(),
            from: "Archive".to_owned(),
            to: String::new(),
            files: vec!["Lydia.d2s".to_owned(), "Lydia.key".to_owned()],
        };
        assert_eq!(
            serde_json::to_string(&moved).expect("serializable"),
            r#"{"name":"Lydia","from":"Archive","to":"","files":["Lydia.d2s","Lydia.key"]}"#
        );
    }
}
