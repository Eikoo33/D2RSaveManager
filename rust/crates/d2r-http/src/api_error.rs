//! The refusals of the application answered like the Java `ApiExceptionHandler`: a
//! `{ code, message }` body and the HTTP status of its code.

use axum::http::StatusCode;
use d2r_app::error_messages::{ErrorCode, ErrorReport, ToErrorReport};
use d2r_core::language::Language;
use serde::Serialize;

/// Body of an application error, written `code` then `message`.
#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct ErrorBody {
    /// Code of the error (`NOT_FOUND`, `BAD_REQUEST`, `FILE_EXISTS`…).
    pub code: ErrorCode,
    /// Message in the interface language.
    pub message: String,
}

/// An application error as answered: its HTTP status and its body.
#[derive(Debug, PartialEq)]
pub(crate) struct ApiError {
    /// HTTP status answered by the Java.
    pub status: StatusCode,
    /// Body of the answer.
    pub body: ErrorBody,
}

impl ApiError {
    /// The answer to `error`, its message in `language`.
    pub(crate) fn of(error: &impl ToErrorReport, language: Language) -> Self {
        let ErrorReport { code, message } = error.to_error_report(language);
        ApiError {
            status: status(code),
            body: ErrorBody { code, message },
        }
    }
}

/// HTTP status that the Java answered with for `code`.
fn status(code: ErrorCode) -> StatusCode {
    match code {
        ErrorCode::BadRequest => StatusCode::BAD_REQUEST,
        ErrorCode::NotFound => StatusCode::NOT_FOUND,
        ErrorCode::IoError => StatusCode::INTERNAL_SERVER_ERROR,
        ErrorCode::GameRunning
        | ErrorCode::SameFolder
        | ErrorCode::FileExists
        | ErrorCode::FolderExists
        | ErrorCode::FolderNotEmpty => StatusCode::CONFLICT,
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use d2r_app::archive::ArchiveError;
    use d2r_app::error_messages::ErrorCode;
    use d2r_core::language::Language;
    use serde_json::Value;

    use super::{ApiError, ErrorBody, status};

    /// Every code, with the HTTP status of the Java.
    const STATUSES: [(ErrorCode, u16); 8] = [
        (ErrorCode::BadRequest, 400),
        (ErrorCode::NotFound, 404),
        (ErrorCode::IoError, 500),
        (ErrorCode::GameRunning, 409),
        (ErrorCode::SameFolder, 409),
        (ErrorCode::FileExists, 409),
        (ErrorCode::FolderExists, 409),
        (ErrorCode::FolderNotEmpty, 409),
    ];

    #[test]
    fn each_code_is_answered_with_the_status_of_the_java() {
        for (code, expected) in STATUSES {
            assert_eq!(status(code).as_u16(), expected, "{code:?}");
        }
    }

    #[test]
    fn the_golden_application_errors_have_the_status_and_the_body_of_their_code() {
        // every golden error of both languages written `{ code, message }`: its status is the
        // one of its code, its body written as in the golden file (two spaces, `code` then
        // `message`)
        let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/golden/api");
        let mut checked = 0;
        for language in ["en", "fr"] {
            for entry in std::fs::read_dir(golden.join(language)).expect("golden folder") {
                let path = entry.expect("golden file").path();
                let text = std::fs::read_to_string(&path).expect("golden file");
                let golden: Value = serde_json::from_str(&text).expect("golden JSON");
                let response = &golden["response"];
                let body = &response["body"];
                let Some((code, expected)) = STATUSES
                    .into_iter()
                    .find(|(code, _)| body["code"] == serde_json::to_value(code).unwrap())
                else {
                    continue;
                };
                let answered = ErrorBody {
                    code,
                    message: body["message"].as_str().expect("a message").to_owned(),
                };
                assert_eq!(
                    (
                        Value::from(expected),
                        serde_json::to_string_pretty(&answered).expect("serializable"),
                    ),
                    (
                        response["status"].clone(),
                        serde_json::to_string_pretty(body).expect("serializable"),
                    ),
                    "{}",
                    path.display()
                );
                checked += 1;
            }
        }
        assert!(checked >= 2 * 25, "{checked} golden errors");
    }

    #[test]
    fn an_application_error_is_answered_with_its_report_and_the_status_of_its_code() {
        assert_eq!(
            ApiError::of(&ArchiveError::GameRunning, Language::En),
            ApiError {
                status: status(ErrorCode::GameRunning),
                body: ErrorBody {
                    code: ErrorCode::GameRunning,
                    message: "Diablo II: Resurrected is running. Quit the game before moving \
                              characters (otherwise it may overwrite the files)."
                        .to_owned(),
                },
            }
        );
    }
}
