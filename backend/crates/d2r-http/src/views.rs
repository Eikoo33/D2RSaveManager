//! DTOs of the state routes (`/api/status`, `/api/settings`, `/api/backup`) and of the
//! histories (`/api/scans`, `/api/backup/runs`), in the shape the Java server served them: the
//! records of the histories are flattened, their dates written as ISO instants and the detail
//! of a scan as a text.

use d2r_core::language::Language;
use serde::Serialize;

use d2r_app::backup::BackupTrigger;
use d2r_app::backup::git_sync::{GitRepo, GitStatus};
use d2r_app::error_messages::save_error_message;
use d2r_app::history::backup_history::BackupRecord;
use d2r_app::history::scan_history::{FileChange, ScanDetail, ScanRecord};
use d2r_app::scan::library::ScanTrigger;

use crate::json_time::iso_instant;

/// State of the manager (`GET /api/status`, port of `Status`).
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    /// The save folder.
    pub saves_dir: String,
    /// The save folder exists.
    pub saves_dir_exists: bool,
    /// Language of the interface.
    pub language: Language,
    /// Language of the items.
    pub item_language: Language,
    /// The game is running.
    pub game_running: bool,
    /// Active characters.
    pub character_count: usize,
    /// Archived characters.
    pub archived_count: usize,
    /// Listed items.
    pub item_count: usize,
    /// End of the last scan, in milliseconds since 1970.
    pub scanned_at: i64,
    /// Fingerprint of the saves, in hexadecimal like `Long.toHexString`.
    pub revision: String,
    /// What started the last scan.
    pub last_scan_trigger: Option<ScanTrigger>,
    /// Interval of the automatic scan, in minutes.
    pub scan_interval_minutes: i32,
    /// Next automatic scan, in milliseconds since 1970; 0 if none.
    pub next_scan_at: i64,
    /// Expression recognizing a mule.
    pub mule_regex: String,
    /// The continuous scan is active (the game runs).
    pub live_scan: bool,
}

/// The settings (`GET /api/settings`, port of `SettingsBody`).
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    /// The save folder.
    pub saves_dir: String,
    /// Language of the interface.
    pub language: Language,
    /// Language of the items.
    pub item_language: Language,
    /// Interval of the automatic scan, in minutes.
    pub scan_interval_minutes: i32,
    /// Expression recognizing a mule.
    pub mule_regex: String,
    /// Continuous scan while the game runs, in seconds.
    pub live_scan_seconds: i32,
}

/// Settings and state of the copy of the saves (`GET /api/backup`, port of `BackupOverview`).
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupOverview {
    /// Copy enabled.
    pub enabled: bool,
    /// Target folder, empty = none.
    pub dir: String,
    /// A copy when the backend starts.
    pub on_startup: bool,
    /// Interval of the copies while the game runs, in minutes.
    pub game_interval_minutes: i32,
    /// Time of the daily copy (`HH:mm`), empty = none.
    pub daily_time: String,
    /// Commit and push after each copy.
    pub git: bool,
    /// Template of the commit message.
    pub git_message: String,
    /// Private SSH key of the push, empty = the ssh of the machine.
    pub git_ssh_key: String,
    /// A copy is running.
    pub running: bool,
    /// The game is running.
    pub game_running: bool,
    /// Next daily copy, in milliseconds since 1970; 0 if none.
    pub next_daily_at: i64,
    /// Next copy while the game runs, in milliseconds since 1970; 0 if none.
    pub next_game_at: i64,
    /// The last copy, none before the first one.
    pub last_run: Option<BackupRunRow>,
    /// The git repository that holds the save folder.
    pub git_repo: GitRepo,
}

/// A scan of the history, as the API serves it (port of the entity `ScanRun`): the
/// parameters of its Java constructor first, then its other properties in alphabetical order,
/// like Jackson.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanRun {
    /// Start, as an ISO instant.
    pub started_at: String,
    /// Duration, in milliseconds.
    pub duration_ms: i64,
    /// What started it.
    pub trigger_type: ScanTrigger,
    /// The save folder.
    pub saves_dir: String,
    /// Language of the interface.
    pub language: Language,
    /// Language of the items.
    pub item_language: Language,
    /// Version of the application.
    pub build: String,
    /// Fingerprint of the saves, in hexadecimal.
    pub fingerprint: String,
    /// Characters.
    pub character_count: usize,
    /// Shared stashes.
    pub stash_count: usize,
    /// Listed items.
    pub item_count: usize,
    /// Characters and stashes that could not be read.
    pub error_count: usize,
    /// Saves taken from the cache.
    pub cached_files: usize,
    /// At least one save new, modified, rewritten or removed.
    pub changed: bool,
    /// One line per save, `STATUS<tab>identifier[<tab>message]`, cut; none without line.
    pub details: Option<String>,
    /// Every save counted as rewritten.
    pub full_rewrite: bool,
    /// Number of the scan.
    pub id: u64,
    /// Saves removed.
    pub removed_files: usize,
    /// Saves read again from the disk.
    pub reparsed_files: usize,
    /// Saves new, modified or rewritten.
    pub written_files: usize,
}

/// A copy of the history, as the API serves it (port of the entity `BackupRun`): its
/// properties in alphabetical order, like Jackson (its Java constructor is not public).
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupRunRow {
    /// Size of the copied files, in bytes.
    pub copied_bytes: u64,
    /// Files copied.
    pub copied_files: u32,
    /// Paths of the copied files, one per line, none if nothing was copied.
    pub copied_names: Option<String>,
    /// The dated folder was created by this copy.
    pub created_folder: bool,
    /// Duration, in milliseconds.
    pub duration_ms: i64,
    /// Error that prevented the copy, or first failure of a file.
    pub error: Option<String>,
    /// Files that could not be copied.
    pub failed_files: u32,
    /// Short hash of the commit made.
    pub git_commit: Option<String>,
    /// git error, or remark (no upstream branch).
    pub git_message: Option<String>,
    /// Outcome of the commit and push, none if git was not active.
    pub git_status: Option<GitStatus>,
    /// Number of the copy.
    pub id: u64,
    /// Folder of the saves copied.
    pub source_dir: String,
    /// Start, as an ISO instant.
    pub started_at: String,
    /// Dated folder that received the copy.
    pub target_dir: String,
    /// What started it.
    pub trigger_type: BackupTrigger,
    /// Files already up to date.
    pub unchanged_files: u32,
}

impl ScanRun {
    /// The scan `record`, the messages of its read errors in `language`.
    pub fn of(record: &ScanRecord, language: Language) -> Self {
        ScanRun {
            started_at: iso_instant(record.started_at),
            duration_ms: record.duration_millis,
            trigger_type: record.trigger,
            saves_dir: record.saves_dir.clone(),
            language: record.language,
            item_language: record.item_language,
            build: record.build.clone(),
            fingerprint: record.fingerprint.clone(),
            character_count: record.character_count,
            stash_count: record.stash_count,
            item_count: record.item_count,
            error_count: record.error_count,
            cached_files: record.cached_files,
            changed: record.changed,
            details: details_text(&record.details, language),
            full_rewrite: record.full_rewrite,
            id: record.id,
            removed_files: record.removed_files,
            reparsed_files: record.reparsed_files,
            written_files: record.written_files,
        }
    }
}

impl BackupRunRow {
    /// The copy `record`.
    pub fn of(record: &BackupRecord) -> Self {
        let run = &record.run;
        let git = run.git.as_ref();
        BackupRunRow {
            copied_bytes: run.copied_bytes,
            copied_files: run.copied_files,
            copied_names: run.copied_names.clone(),
            created_folder: run.created_folder,
            duration_ms: run.duration_millis,
            error: run.error.clone(),
            failed_files: run.failed_files,
            git_commit: git.and_then(|git| git.commit.clone()),
            git_message: git.and_then(|git| git.message.clone()),
            git_status: git.map(|git| git.status),
            id: record.id,
            source_dir: run.source_dir.clone(),
            started_at: iso_instant(run.started_at),
            target_dir: run.target_dir.clone(),
            trigger_type: run.trigger,
            unchanged_files: run.unchanged_files,
        }
    }
}

/// Size of the detail of a scan, in UTF-16 units, like the column of the Java database.
const MAX_DETAILS: usize = 3900;

/// The detail of a scan, one line per save (`STATUS<tab>identifier[<tab>message]`), the
/// messages in `language` on one line; once [`MAX_DETAILS`] would be passed, a last line
/// `…`. None without line.
fn details_text(details: &[ScanDetail], language: Language) -> Option<String> {
    let mut text = String::new();
    let mut length = 0;
    for detail in details {
        let line = match &detail.change {
            FileChange::Error(error) => {
                let message = save_error_message(error, language).replace(['\n', '\t'], " ");
                format!("ERROR\t{}\t{message}", detail.owner_id)
            }
            change => format!("{}\t{}", change_name(change), detail.owner_id),
        };
        let line_length = line.encode_utf16().count();
        let separator = if text.is_empty() { "" } else { "\n" };
        if length + line_length + 1 > MAX_DETAILS {
            text.push_str(separator);
            text.push('…');
            break;
        }
        text.push_str(separator);
        text.push_str(&line);
        length += separator.len() + line_length;
    }
    (!text.is_empty()).then_some(text)
}

/// Name of a change other than an error, in the detail of a scan.
fn change_name(change: &FileChange) -> &'static str {
    match change {
        FileChange::New => "NEW",
        FileChange::Modified => "MODIFIED",
        FileChange::Rewritten => "REWRITTEN",
        _ => "REMOVED",
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::language::Language;

    use std::path::PathBuf;

    use d2r_save::error::ReadError;

    use d2r_app::backup::git_sync::{GitRepo, GitResult, GitStatus};
    use d2r_app::backup::{BackupRun, BackupTrigger};
    use d2r_app::history::backup_history::BackupRecord;
    use d2r_app::history::scan_history::{FileChange, ScanDetail, ScanRecord};
    use d2r_app::save_store::SaveStoreError;
    use d2r_app::scan::SaveError;
    use d2r_app::scan::library::ScanTrigger;

    use super::{BackupOverview, BackupRunRow, ScanRun, SettingsView, Status};

    /// 2026-01-01T00:00:00Z.
    const NEW_YEAR: i64 = 1_767_225_600_000;

    #[test]
    fn the_status_is_written_with_the_names_of_the_api() {
        // golden `api/en/status.json`, markers replaced
        let status = Status {
            saves_dir: "C:/saves".to_owned(),
            saves_dir_exists: true,
            language: Language::En,
            item_language: Language::Fr,
            game_running: false,
            character_count: 7,
            archived_count: 1,
            item_count: 439,
            scanned_at: 1_767_225_600_000,
            revision: "-1f".to_owned(),
            last_scan_trigger: Some(ScanTrigger::Startup),
            scan_interval_minutes: 0,
            next_scan_at: 0,
            mule_regex: "^(Mule|Toto)".to_owned(),
            live_scan: false,
        };
        assert_eq!(
            serde_json::to_string(&status).expect("serializable"),
            r#"{"savesDir":"C:/saves","savesDirExists":true,"language":"en","itemLanguage":"fr","gameRunning":false,"characterCount":7,"archivedCount":1,"itemCount":439,"scannedAt":1767225600000,"revision":"-1f","lastScanTrigger":"STARTUP","scanIntervalMinutes":0,"nextScanAt":0,"muleRegex":"^(Mule|Toto)","liveScan":false}"#
        );
    }

    #[test]
    fn the_settings_are_written_with_the_names_of_the_api() {
        // golden `api/en/settings.json`
        let settings = SettingsView {
            saves_dir: "C:/saves".to_owned(),
            language: Language::Fr,
            item_language: Language::En,
            scan_interval_minutes: 5,
            mule_regex: "^Mule".to_owned(),
            live_scan_seconds: 2,
        };
        assert_eq!(
            serde_json::to_string(&settings).expect("serializable"),
            r#"{"savesDir":"C:/saves","language":"fr","itemLanguage":"en","scanIntervalMinutes":5,"muleRegex":"^Mule","liveScanSeconds":2}"#
        );
    }

    fn scan(details: Vec<ScanDetail>) -> ScanRecord {
        ScanRecord {
            id: 3,
            started_at: NEW_YEAR + 250,
            duration_millis: 42,
            trigger: ScanTrigger::Manual,
            saves_dir: "C:/saves".to_owned(),
            language: Language::En,
            item_language: Language::Fr,
            build: "1-0.17.0".to_owned(),
            fingerprint: "-1f".to_owned(),
            changed: true,
            written_files: 2,
            removed_files: 1,
            reparsed_files: 4,
            cached_files: 5,
            full_rewrite: false,
            details,
            character_count: 6,
            stash_count: 7,
            item_count: 8,
            error_count: 1,
        }
    }

    fn line(owner_id: &str, change: FileChange) -> ScanDetail {
        ScanDetail {
            owner_id: owner_id.to_owned(),
            change,
        }
    }

    #[test]
    fn a_scan_is_flattened_in_the_order_of_jackson() {
        // golden `api/en/scans.json`, markers replaced
        let run = ScanRun::of(&scan(vec![line("/Eikar", FileChange::New)]), Language::En);
        assert_eq!(
            serde_json::to_string(&run).expect("serializable"),
            r#"{"startedAt":"2026-01-01T00:00:00.250Z","durationMs":42,"triggerType":"MANUAL","savesDir":"C:/saves","language":"en","itemLanguage":"fr","build":"1-0.17.0","fingerprint":"-1f","characterCount":6,"stashCount":7,"itemCount":8,"errorCount":1,"cachedFiles":5,"changed":true,"details":"NEW\t/Eikar","fullRewrite":false,"id":3,"removedFiles":1,"reparsedFiles":4,"writtenFiles":2}"#
        );
    }

    #[test]
    fn the_detail_of_a_scan_is_a_line_per_save_its_errors_in_the_language_asked() {
        let unreadable = SaveError::Store(SaveStoreError::Unreadable {
            file: PathBuf::from("C:/saves/Bad.d2s"),
            reason: "locked\tby\nanother".to_owned(),
        });
        let lines = vec![
            line("/Bad", FileChange::Error(unreadable)),
            line(
                "/Odd",
                FileChange::Error(SaveError::Format(ReadError::UnknownStat { id: 9 })),
            ),
            line("/Eikar", FileChange::New),
            line("/Lydia", FileChange::Modified),
            line("/Toto", FileChange::Rewritten),
            line("/Gone", FileChange::Removed),
        ];
        assert_eq!(
            ScanRun::of(&scan(lines), Language::Fr).details.as_deref(),
            Some(
                "ERROR\t/Bad\tC:/saves/Bad.d2s: locked by another\nERROR\t/Odd\tStatistique inconnue : 9\n\
                 NEW\t/Eikar\nMODIFIED\t/Lydia\nREWRITTEN\t/Toto\nREMOVED\t/Gone"
            )
        );
        assert_eq!(ScanRun::of(&scan(Vec::new()), Language::En).details, None);
    }

    #[test]
    fn the_detail_of_a_scan_is_cut_at_3900_utf16_units() {
        // `NEW<tab>` and 95 units: 99 units per line, 100 with its line feed; 39 lines take
        // 3899 units, the 40th would reach 3999
        let owner = |n: usize| format!("/{n:02}{}", "é".repeat(92));
        let lines: Vec<ScanDetail> = (0..45).map(|n| line(&owner(n), FileChange::New)).collect();
        let details = ScanRun::of(&scan(lines), Language::En)
            .details
            .expect("lines");
        let kept: Vec<&str> = details.split('\n').collect();
        assert_eq!(kept.len(), 40);
        assert_eq!(kept[38], format!("NEW\t{}", owner(38)));
        assert_eq!(kept[39], "…");
        assert_eq!(details.encode_utf16().count(), 3899 + 2);
        // exactly 3900 units fit: 38 lines (3799 units), a line feed and a line of 100; a
        // line of 101 does not
        let ending = |last: &str| {
            let mut lines: Vec<ScanDetail> =
                (0..38).map(|n| line(&owner(n), FileChange::New)).collect();
            lines.push(line(last, FileChange::New));
            ScanRun::of(&scan(lines), Language::En)
                .details
                .expect("lines")
        };
        let last = format!("/{}", "é".repeat(95));
        let details = ending(&last);
        assert_eq!(details.encode_utf16().count(), 3900);
        assert!(details.ends_with(&last));
        assert!(ending(&format!("{last}é")).ends_with("\n…"));
        // the first line alone is never preceded by a line feed
        let huge = line(&"x".repeat(3900), FileChange::New);
        let details = ScanRun::of(&scan(vec![huge]), Language::En).details;
        assert_eq!(details.as_deref(), Some("…"));
    }

    fn copy(git: Option<GitResult>) -> BackupRecord {
        BackupRecord {
            id: 4,
            run: BackupRun {
                started_at: NEW_YEAR,
                duration_millis: 12,
                trigger: BackupTrigger::GameStop,
                source_dir: "C:/saves".to_owned(),
                target_dir: "D:/copies/20260101".to_owned(),
                created_folder: true,
                copied_files: 2,
                unchanged_files: 3,
                copied_bytes: 4096,
                failed_files: 1,
                copied_names: Some("A.d2s\nB.d2s".to_owned()),
                error: Some("C.d2s : locked".to_owned()),
                git,
            },
        }
    }

    #[test]
    fn a_copy_is_flattened_in_alphabetical_order() {
        let git = GitResult {
            status: GitStatus::Committed,
            commit: Some("abc1234".to_owned()),
            message: Some("no upstream branch".to_owned()),
        };
        assert_eq!(
            serde_json::to_string(&BackupRunRow::of(&copy(Some(git)))).expect("serializable"),
            r#"{"copiedBytes":4096,"copiedFiles":2,"copiedNames":"A.d2s\nB.d2s","createdFolder":true,"durationMs":12,"error":"C.d2s : locked","failedFiles":1,"gitCommit":"abc1234","gitMessage":"no upstream branch","gitStatus":"COMMITTED","id":4,"sourceDir":"C:/saves","startedAt":"2026-01-01T00:00:00Z","targetDir":"D:/copies/20260101","triggerType":"GAME_STOP","unchangedFiles":3}"#
        );
    }

    #[test]
    fn a_copy_without_git_has_null_git_fields() {
        let row = BackupRunRow::of(&copy(None));
        assert_eq!(
            (row.git_status, row.git_commit, row.git_message),
            (None, None, None)
        );
    }

    #[test]
    fn the_backup_overview_is_written_with_the_names_of_the_api() {
        // golden `api/en/backup.json`
        let overview = BackupOverview {
            enabled: false,
            dir: String::new(),
            on_startup: true,
            game_interval_minutes: 30,
            daily_time: "22:00".to_owned(),
            git: false,
            git_message: "{date}".to_owned(),
            git_ssh_key: String::new(),
            running: false,
            game_running: true,
            next_daily_at: 1,
            next_game_at: 2,
            last_run: None,
            git_repo: GitRepo {
                git_found: true,
                repo: Some("C:/saves".to_owned()),
                branch: Some("main".to_owned()),
                upstream: None,
                error: None,
            },
        };
        assert_eq!(
            serde_json::to_string(&overview).expect("serializable"),
            r#"{"enabled":false,"dir":"","onStartup":true,"gameIntervalMinutes":30,"dailyTime":"22:00","git":false,"gitMessage":"{date}","gitSshKey":"","running":false,"gameRunning":true,"nextDailyAt":1,"nextGameAt":2,"lastRun":null,"gitRepo":{"gitFound":true,"repo":"C:/saves","branch":"main","upstream":null,"error":null}}"#
        );
    }
}
