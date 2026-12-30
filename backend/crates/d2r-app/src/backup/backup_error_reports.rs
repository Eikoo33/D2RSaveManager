//! Message of a backup refused before it starts.

use d2r_game_data::language::Language;

use crate::backup::BackupError;
use crate::error_messages::{ErrorReport, ToErrorReport, bad_request, owned};

impl ToErrorReport for BackupError {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        match self {
            BackupError::NoBackupFolder => {
                bad_request(owned(language, "error.backup.noBackupFolder"))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::language::Language::{self, En, Fr};
    use d2r_test_tag::tag;
    use serde_json::Value;

    use crate::backup::BackupError;
    use crate::error_messages::ToErrorReport;

    /// The golden error file `name` of both languages, as `(language, file text)`.
    macro_rules! golden {
        ($name:literal) => {
            [
                (
                    En,
                    include_str!(concat!(
                        "../../../../testdata/golden/api/en/",
                        $name,
                        ".json"
                    )),
                ),
                (
                    Fr,
                    include_str!(concat!(
                        "../../../../testdata/golden/api/fr/",
                        $name,
                        ".json"
                    )),
                ),
            ]
        };
    }

    /// Checks that `error` reports, in each language, the code and the message of the body
    /// of the golden file (its HTTP status is checked by `d2r-http`).
    fn assert_golden(error: &impl ToErrorReport, files: [(Language, &str); 2]) {
        for (language, text) in files {
            let golden: Value = serde_json::from_str(text).expect("golden file");
            let body = &golden["response"]["body"];
            let report = error.to_error_report(language);
            assert_eq!(
                (
                    serde_json::to_value(report.code).expect("serializable"),
                    Value::from(report.message),
                ),
                (body["code"].clone(), body["message"].clone()),
                "{language:?}"
            );
        }
    }

    #[tag(golden)]
    #[test]
    fn a_backup_without_folder_is_a_bad_request() {
        assert_golden(
            &BackupError::NoBackupFolder,
            golden!("error-backup-run-without-dir"),
        );
    }
}
