//! Answer of the archiving that is not a list of folders (`POST /api/characters/move`), as
//! served.

use d2r_app::archive::archive_dto::MoveResult;
use serde::Serialize;

/// The characters moved (`{ moved }`).
#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct Moved {
    /// The characters moved, in the order asked.
    pub moved: Vec<MoveResult>,
}

#[cfg(test)]
mod tests {
    use d2r_app::archive::archive_dto::MoveResult;
    use d2r_test_tag::tag;

    use super::Moved;

    #[tag(unit)]
    #[test]
    fn the_characters_moved_are_written_under_moved() {
        let moved = Moved {
            moved: vec![MoveResult {
                name: "Eikar".to_owned(),
                from: String::new(),
                to: "Old".to_owned(),
                files: vec!["Eikar.d2s".to_owned()],
            }],
        };
        assert_eq!(
            serde_json::to_string(&moved).expect("serializable"),
            r#"{"moved":[{"name":"Eikar","from":"","to":"Old","files":["Eikar.d2s"]}]}"#
        );
    }
}
