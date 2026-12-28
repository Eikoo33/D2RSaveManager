//! Dated backup folders and result of the restore of a character from one of them.

use serde::Serialize;

/// A dated folder of the folder of the copies (`<copies>/YYYYMMDD`).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupCopy {
    /// Name of the folder, `YYYYMMDD`.
    pub day: String,
    /// Its date, `YYYY-MM-DD`.
    pub date: String,
    /// Number of characters (`.d2s` files) at its root and in its archive folders.
    pub character_count: usize,
}

/// A character restored from a backup.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreResult {
    /// Name of the character.
    pub name: String,
    /// Folder it was restored into, empty for the active characters.
    pub folder: String,
    /// Whether a current character of that name was set aside.
    pub replaced: bool,
    /// Folder the current character was set aside in, its full path as Windows writes it
    /// (`<data folder>\set-aside\YYYYMMDD\<Name>-HHMMSS`), none when there was none.
    pub set_aside: Option<String>,
    /// Names of the restored files.
    pub files: Vec<String>,
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{BackupCopy, RestoreResult};

    #[tag(unit)]
    #[test]
    fn a_backup_copy_is_written_with_the_names_of_the_api() {
        let copy = BackupCopy {
            day: "20261216".to_owned(),
            date: "2026-12-16".to_owned(),
            character_count: 3,
        };
        assert_eq!(
            serde_json::to_string(&copy).expect("serializable"),
            r#"{"day":"20261216","date":"2026-12-16","characterCount":3}"#
        );
    }

    #[tag(unit)]
    #[test]
    fn a_restore_result_is_written_with_the_names_of_the_api() {
        let restored = RestoreResult {
            name: "Lydia".to_owned(),
            folder: String::new(),
            replaced: true,
            set_aside: Some(r"C:\data\set-aside\20261216\Lydia-143012".to_owned()),
            files: vec!["Lydia.d2s".to_owned(), "Lydia.key".to_owned()],
        };
        assert_eq!(
            serde_json::to_string(&restored).expect("serializable"),
            r#"{"name":"Lydia","folder":"","replaced":true,"setAside":"C:\\data\\set-aside\\20261216\\Lydia-143012","files":["Lydia.d2s","Lydia.key"]}"#
        );
        let new = RestoreResult {
            replaced: false,
            set_aside: None,
            ..restored
        };
        assert_eq!(
            serde_json::to_value(&new).expect("serializable")["setAside"],
            serde_json::Value::Null
        );
    }
}
