//! The refusals of the application and of the HTTP layer: a `{ code, message, timestamp }` body
//! and the HTTP status of its code.

use std::error::Error;

use axum::http::StatusCode;
use d2r_app::error_chain::ErrorChain;
use d2r_app::error_messages::{ErrorCode, ErrorReport, ToErrorReport};
use d2r_app::time::timestamp::Timestamp;
use d2r_game_data::language::Language;
use serde::Serialize;

use crate::json_time::rfc3339_millis;

/// Body of an error, written `code`, `message`, then `timestamp`; its code is an application
/// [`ErrorCode`] or an [`HttpErrorCode`].
#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct ErrorBody<C = ErrorCode> {
    /// Code of the error (`NOT_FOUND`, `BAD_REQUEST`, `ROUTE_NOT_FOUND`…).
    pub code: C,
    /// Message in the interface language.
    pub message: String,
    /// When it was answered (RFC 3339, UTC, milliseconds).
    pub timestamp: String,
}

/// Declares the enum of the codes with `ALL`, the list of its variants, so that the list
/// cannot forget a code (for the test that compares the codes with the API contract).
macro_rules! listed_codes {
    (
        $(#[$attribute:meta])*
        pub(crate) enum $name:ident { $($(#[$variant_attribute:meta])* $variant:ident,)* }
    ) => {
        $(#[$attribute])*
        pub(crate) enum $name { $($(#[$variant_attribute])* $variant,)* }

        impl $name {
            /// Every code, in the order of their declaration.
            #[cfg(test)]
            pub(crate) const ALL: &[$name] = &[$($name::$variant),*];
        }
    };
}

listed_codes! {
/// Refusals of the HTTP layer itself, before any use case: their codes complete the
/// application's [`ErrorCode`] in the same `code` field.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum HttpErrorCode {
    /// No route serves the path.
    RouteNotFound,
    /// The route of the path does not serve the method.
    MethodNotAllowed,
    /// The JSON body is absent, malformed or of the wrong type.
    MalformedBody,
    /// The body is not declared JSON.
    UnsupportedMediaType,
    /// A required parameter of the query is absent or empty.
    MissingParameter,
    /// The body is larger than the limit.
    PayloadTooLarge,
}
}

impl HttpErrorCode {
    /// HTTP status of the refusal.
    pub(crate) fn status(self) -> StatusCode {
        match self {
            HttpErrorCode::RouteNotFound => StatusCode::NOT_FOUND,
            HttpErrorCode::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            HttpErrorCode::MalformedBody => StatusCode::BAD_REQUEST,
            HttpErrorCode::UnsupportedMediaType => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            HttpErrorCode::MissingParameter => StatusCode::BAD_REQUEST,
            HttpErrorCode::PayloadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
        }
    }
}

/// An application error to answer: its HTTP status, its code and its message.
#[derive(Debug, PartialEq)]
pub(crate) struct ApiError {
    /// HTTP status of its code.
    pub status: StatusCode,
    /// Code of the error.
    pub code: ErrorCode,
    /// Message in the interface language.
    pub message: String,
}

impl ApiError {
    /// The answer to `error`, its message in `language`; an input/output error is logged.
    pub(crate) fn of(error: &impl ToErrorReport, language: Language) -> Self {
        let error = Self::unlogged(error, language);
        if error.code == ErrorCode::IoError {
            tracing::error!("Input/output error: {}", error.message);
        }
        error
    }

    /// The answer to `error`, its message in `language`, logged by the caller.
    pub(crate) fn unlogged(error: &impl ToErrorReport, language: Language) -> Self {
        let ErrorReport { code, message } = error.to_error_report(language);
        ApiError {
            status: status(code),
            code,
            message,
        }
    }

    /// The answer to `error`, its message in `language`; a failure of the server is logged
    /// once, `context` followed by the technical detail of `error`, which its message does not
    /// give.
    pub(crate) fn logging_failure(
        error: &(impl ToErrorReport + Error),
        language: Language,
        context: &str,
    ) -> Self {
        Self::unlogged(error, language).log_failure(context, error)
    }

    /// The answer, `context` and the technical detail of `error` logged if it is a failure of
    /// the server; not generic, so that a single function holds both paths.
    fn log_failure(self, context: &str, error: &dyn Error) -> Self {
        if self.status.is_server_error() {
            tracing::error!("{context}: {}", ErrorChain(error));
        }
        self
    }

    /// The body of the error answered at `now`.
    pub(crate) fn body(self, now: Timestamp) -> ErrorBody {
        ErrorBody {
            code: self.code,
            message: self.message,
            timestamp: rfc3339_millis(now),
        }
    }
}

/// HTTP status of the answer for `code`.
fn status(code: ErrorCode) -> StatusCode {
    match code {
        ErrorCode::BadRequest
        | ErrorCode::DataImportNotAnExport
        | ErrorCode::DataImportUnreadableFile => StatusCode::BAD_REQUEST,
        ErrorCode::NotFound
        | ErrorCode::CollectionCopyNotFound
        | ErrorCode::DatedCollectionNotFound
        | ErrorCode::TrophyNotFound => StatusCode::NOT_FOUND,
        ErrorCode::IoError
        | ErrorCode::MoveFailed
        | ErrorCode::DataExportFailed
        | ErrorCode::DataImportWriteFailed => StatusCode::INTERNAL_SERVER_ERROR,
        ErrorCode::GameRunning
        | ErrorCode::SameFolder
        | ErrorCode::FileExists
        | ErrorCode::FolderExists
        | ErrorCode::FolderNotEmpty
        | ErrorCode::FolderHoldsOtherModes
        | ErrorCode::SaveUnreadable
        | ErrorCode::SourceNotAllowed
        | ErrorCode::DifferentGameMode
        | ErrorCode::DeadHardcoreCharacter
        | ErrorCode::VersionMismatch
        | ErrorCode::UnknownSize
        | ErrorCode::CubeLeavesCharacter
        | ErrorCode::CubeIntoItself
        | ErrorCode::HiddenItemToSharedStash
        | ErrorCode::CompactItemStaysInFile
        | ErrorCode::NoCube
        | ErrorCode::UniqueCharmAlreadyInInventory
        | ErrorCode::NoRoom
        | ErrorCode::CellRefused
        | ErrorCode::EquipRefused
        | ErrorCode::ItemChanged
        | ErrorCode::AlreadyInBuffer
        | ErrorCode::HiddenItemNotBufferable
        | ErrorCode::CompactItemNotBufferable
        | ErrorCode::FavouriteListExists
        | ErrorCode::CompactItemNotFavourite
        | ErrorCode::HiddenItemNotFavourite
        | ErrorCode::SettingsChanged
        | ErrorCode::BackupRunning
        | ErrorCode::BackupDeletionRunning
        | ErrorCode::DataImportRunning
        | ErrorCode::CollectionRestoreRunning
        | ErrorCode::CollectionCopyUnreadable
        | ErrorCode::DatedCollectionChoiceRequired
        | ErrorCode::DatedCollectionsTurnedOff
        | ErrorCode::DatedCollectionInProgress
        | ErrorCode::DatedCollectionNotTrophyYet
        | ErrorCode::DatedCollectionUnreadableSave
        | ErrorCode::DatedCollectionNoSaves
        | ErrorCode::TrophiesUnreadable => StatusCode::CONFLICT,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};

    use d2r_app::archive::ArchiveError;
    use d2r_app::error_chain::ErrorChain;
    use d2r_app::error_messages::ErrorCode;
    use d2r_app::save_store::SaveStoreError;
    use d2r_app::testing::log_capture::captured;
    use d2r_app::time::timestamp::Timestamp;
    use d2r_game_data::language::Language;
    use d2r_test_tag::tag;
    use serde::Serialize;
    use serde_json::Value;
    use tracing::Level;

    use super::{ApiError, ErrorBody, HttpErrorCode, status};
    use crate::contract::Contract;

    /// Every code, with its HTTP status.
    const STATUSES: [(ErrorCode, u16); 52] = [
        (ErrorCode::BadRequest, 400),
        (ErrorCode::NotFound, 404),
        (ErrorCode::IoError, 500),
        (ErrorCode::GameRunning, 409),
        (ErrorCode::SameFolder, 409),
        (ErrorCode::FileExists, 409),
        (ErrorCode::FolderExists, 409),
        (ErrorCode::FolderNotEmpty, 409),
        (ErrorCode::FolderHoldsOtherModes, 409),
        (ErrorCode::SaveUnreadable, 409),
        (ErrorCode::SourceNotAllowed, 409),
        (ErrorCode::DifferentGameMode, 409),
        (ErrorCode::DeadHardcoreCharacter, 409),
        (ErrorCode::VersionMismatch, 409),
        (ErrorCode::UnknownSize, 409),
        (ErrorCode::CubeLeavesCharacter, 409),
        (ErrorCode::CubeIntoItself, 409),
        (ErrorCode::HiddenItemToSharedStash, 409),
        (ErrorCode::CompactItemStaysInFile, 409),
        (ErrorCode::NoCube, 409),
        (ErrorCode::UniqueCharmAlreadyInInventory, 409),
        (ErrorCode::NoRoom, 409),
        (ErrorCode::CellRefused, 409),
        (ErrorCode::EquipRefused, 409),
        (ErrorCode::ItemChanged, 409),
        (ErrorCode::AlreadyInBuffer, 409),
        (ErrorCode::HiddenItemNotBufferable, 409),
        (ErrorCode::CompactItemNotBufferable, 409),
        (ErrorCode::MoveFailed, 500),
        (ErrorCode::FavouriteListExists, 409),
        (ErrorCode::CompactItemNotFavourite, 409),
        (ErrorCode::HiddenItemNotFavourite, 409),
        (ErrorCode::SettingsChanged, 409),
        (ErrorCode::BackupRunning, 409),
        (ErrorCode::BackupDeletionRunning, 409),
        (ErrorCode::DataExportFailed, 500),
        (ErrorCode::DataImportNotAnExport, 400),
        (ErrorCode::DataImportUnreadableFile, 400),
        (ErrorCode::DataImportWriteFailed, 500),
        (ErrorCode::DataImportRunning, 409),
        (ErrorCode::CollectionRestoreRunning, 409),
        (ErrorCode::CollectionCopyNotFound, 404),
        (ErrorCode::CollectionCopyUnreadable, 409),
        (ErrorCode::DatedCollectionChoiceRequired, 409),
        (ErrorCode::DatedCollectionsTurnedOff, 409),
        (ErrorCode::DatedCollectionInProgress, 409),
        (ErrorCode::DatedCollectionNotTrophyYet, 409),
        (ErrorCode::DatedCollectionUnreadableSave, 409),
        (ErrorCode::DatedCollectionNoSaves, 409),
        (ErrorCode::DatedCollectionNotFound, 404),
        (ErrorCode::TrophyNotFound, 404),
        (ErrorCode::TrophiesUnreadable, 409),
    ];

    #[tag(unit)]
    #[test]
    fn each_code_is_answered_with_its_http_status() {
        for (code, expected) in STATUSES {
            assert_eq!(status(code).as_u16(), expected, "{code:?}");
        }
    }

    #[tag(golden)]
    #[test]
    fn the_golden_application_errors_have_the_status_and_the_body_of_their_code() {
        // every golden error of both languages written `{ code, message, timestamp }`: its
        // status is the one of its code, its body written as in the golden file (two spaces,
        // `code`, `message`, then `timestamp`, normalised by the golden files)
        let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/golden/api");
        let mut checked = 0;
        for language in Language::ALL.map(Language::key) {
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
                    timestamp: "<TIMESTAMP>".to_owned(),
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

    /// Text of the copy of the contract, `backend/testdata/openapi.yaml`.
    fn contract_text() -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/openapi.yaml");
        std::fs::read_to_string(path).expect("contract")
    }

    /// The contract text with its single `from` replaced by `to`.
    fn edited(text: &str, from: &str, to: &str) -> String {
        assert_eq!(text.matches(from).count(), 1, "{from}");
        text.replace(from, to)
    }

    /// The code as written in a body (`NOT_FOUND`).
    fn written(code: &impl Serialize) -> String {
        serde_json::to_value(code)
            .expect("serializable")
            .as_str()
            .expect("a string")
            .to_owned()
    }

    /// Differences between the codes that the backend can answer and the error codes of the
    /// contract `text`: codes answered but absent from the contract, codes of the contract never
    /// answered, codes cited by the contract outside its `ErrorCode` schema.
    fn code_differences(text: &str) -> Vec<String> {
        let contract = Contract::parse(text).expect("contract");
        let answered: BTreeSet<String> = ErrorCode::ALL
            .iter()
            .map(written)
            .chain(HttpErrorCode::ALL.iter().map(written))
            .collect();
        let listed = contract.error_codes();
        let cited = contract.cited_error_codes();
        let lines = |why: &str, codes: BTreeSet<&String>| {
            codes
                .into_iter()
                .map(|code| format!("{why}: {code}"))
                .collect::<Vec<_>>()
        };
        [
            lines(
                "answered, not in the contract",
                answered.difference(&listed).collect(),
            ),
            lines(
                "in the contract, never answered",
                listed.difference(&answered).collect(),
            ),
            lines(
                "cited, not in ErrorCode",
                cited.difference(&listed).collect(),
            ),
        ]
        .concat()
    }

    #[tag(integration)]
    #[test]
    fn the_backend_answers_exactly_the_error_codes_of_the_contract() {
        assert_eq!(code_differences(&contract_text()), [""; 0]);
    }

    #[tag(integration)]
    #[test]
    fn a_code_answered_but_missing_from_the_contract_is_a_difference() {
        let text = contract_text();
        let text = edited(&text, "        - NOT_FOUND ", "        # NOT_FOUND ");
        let text = edited(
            &text,
            "        - PAYLOAD_TOO_LARGE ",
            "        # PAYLOAD_TOO_LARGE ",
        );
        // both codes stay cited by responses of the contract
        assert_eq!(
            code_differences(&text),
            [
                "answered, not in the contract: NOT_FOUND",
                "answered, not in the contract: PAYLOAD_TOO_LARGE",
                "cited, not in ErrorCode: NOT_FOUND",
                "cited, not in ErrorCode: PAYLOAD_TOO_LARGE"
            ]
        );
    }

    #[tag(integration)]
    #[test]
    fn a_code_of_the_contract_never_answered_is_a_difference() {
        let text = edited(
            &contract_text(),
            "      enum:\n        - BAD_REQUEST",
            "      enum:\n        - NEVER_ANSWERED\n        - BAD_REQUEST",
        );
        assert_eq!(
            code_differences(&text),
            ["in the contract, never answered: NEVER_ANSWERED"]
        );
    }

    #[tag(integration)]
    #[test]
    fn a_code_cited_outside_the_error_code_schema_is_a_difference() {
        let text = edited(
            &contract_text(),
            "{ code: { const: SETTINGS_CHANGED } }",
            "{ code: { enum: [SETTINGS_CHANGED, NOT_LISTED] } }",
        );
        assert_eq!(
            code_differences(&text),
            ["cited, not in ErrorCode: NOT_LISTED"]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_application_error_is_answered_with_its_report_and_the_status_of_its_code() {
        assert_eq!(
            ApiError::of(&ArchiveError::GameRunning, Language::En),
            ApiError {
                status: status(ErrorCode::GameRunning),
                code: ErrorCode::GameRunning,
                message: "Diablo II: Resurrected is running. Quit the game before moving \
                          characters (otherwise it may overwrite the files)."
                    .to_owned(),
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn the_body_of_an_error_is_its_code_its_message_then_the_time_of_the_answer() {
        let error = ApiError::of(&ArchiveError::GameRunning, Language::En);
        let body = error.body(Timestamp::from_millis(1_767_225_600_250));
        assert_eq!(
            serde_json::to_string(&body).expect("serializable"),
            r#"{"code":"GAME_RUNNING","message":"Diablo II: Resurrected is running. Quit the game before moving characters (otherwise it may overwrite the files).","timestamp":"2026-01-01T00:00:00.250Z"}"#
        );
    }

    #[tag(unit)]
    #[test]
    fn an_input_output_error_is_logged_with_its_cause() {
        let error = ArchiveError::CannotCreateFolder(SaveStoreError::Unlistable {
            folder: PathBuf::from(r"C:\saves\New"),
            reason: "denied".to_owned(),
        });
        let (answer, logged) = captured(|| ApiError::of(&error, Language::En));

        assert_eq!(answer.status.as_u16(), 500);
        assert_eq!(
            logged,
            [(
                Level::ERROR,
                format!("Input/output error: {}", answer.message)
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_failure_of_the_server_is_logged_once_after_its_context_with_its_cause() {
        let error = ArchiveError::CannotCreateFolder(SaveStoreError::Unlistable {
            folder: PathBuf::from(r"C:\saves\New"),
            reason: "denied".to_owned(),
        });
        let (answer, logged) =
            captured(|| ApiError::logging_failure(&error, Language::En, "Archive failed"));

        assert_eq!(answer, ApiError::unlogged(&error, Language::En));
        assert_eq!(answer.status.as_u16(), 500);
        assert_eq!(
            logged,
            [(
                Level::ERROR,
                format!("Archive failed: {}", ErrorChain(&error))
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_refusal_of_the_client_is_answered_without_being_logged() {
        let (answer, logged) = captured(|| {
            ApiError::logging_failure(&ArchiveError::GameRunning, Language::En, "Archive failed")
        });

        assert_eq!(
            answer,
            ApiError::unlogged(&ArchiveError::GameRunning, Language::En)
        );
        assert!(logged.is_empty(), "{logged:?}");
    }

    #[tag(unit)]
    #[test]
    fn a_refusal_is_not_logged() {
        let (_, logged) = captured(|| ApiError::of(&ArchiveError::GameRunning, Language::En));
        assert!(logged.is_empty(), "{logged:?}");
    }
}
