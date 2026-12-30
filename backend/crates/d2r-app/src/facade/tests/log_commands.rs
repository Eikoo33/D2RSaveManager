//! The logs through the facade: their last entries and their folder opened.

use std::path::PathBuf;

use d2r_test_tag::tag;

use crate::inbound::{LogCommands, TrayFacade};
use crate::logs::recent_logs::{LogQuery, LogSource};
use crate::settings::log_level::LogLevel;
use crate::testing::log_files::FakeLogFiles;

use super::Fixture;

#[tag(unit)]
#[test]
fn the_last_entries_of_the_logs_are_read_from_the_log_files() {
    let mut fixture = Fixture::new();
    fixture.log_files = FakeLogFiles::of(&[
        &["2026-12-18 13:20:56.508 INFO  [scan]       Current"],
        &["2026-12-18 13:20:55.000 WARN  [git]        Rolled"],
    ]);
    let logs = fixture.facade().recent_logs(&LogQuery::default());
    let messages: Vec<&str> = logs
        .entries
        .iter()
        .map(|entry| entry.message.as_str())
        .collect();
    assert_eq!(messages, ["Rolled", "Current"]);
    assert!(logs.categories.contains(&"scan"), "{:?}", logs.categories);
}

#[tag(unit)]
#[test]
fn the_last_entries_of_the_overlay_are_read_from_its_own_log_files_with_the_same_filters() {
    let mut fixture = Fixture::new();
    fixture.log_files =
        FakeLogFiles::of(&[&["2026-12-18 13:20:56.508 WARN  [scan]       Backend"]]);
    fixture.overlay_log_files = FakeLogFiles::of(&[
        &["2026-12-18 13:20:57.000 INFO  [overlay]    Overlay stopped"],
        &["2026-12-18 13:20:55.000 WARN  [overlay]    Shortcut refused"],
    ]);
    let facade = fixture.facade();
    let messages = |level| -> Vec<String> {
        let query = LogQuery {
            level,
            source: LogSource::Overlay,
            ..LogQuery::default()
        };
        let entries = facade.recent_logs(&query).entries;
        entries.into_iter().map(|entry| entry.message).collect()
    };
    assert_eq!(messages(None), ["Shortcut refused", "Overlay stopped"]);
    assert_eq!(messages(Some(LogLevel::Warn)), ["Shortcut refused"]);
}

#[tag(unit)]
#[test]
fn an_overlay_that_never_ran_has_no_entry() {
    let mut fixture = Fixture::new();
    fixture.log_files =
        FakeLogFiles::of(&[&["2026-12-18 13:20:56.508 INFO  [scan]       Backend"]]);
    let query = LogQuery {
        source: LogSource::Overlay,
        ..LogQuery::default()
    };
    assert_eq!(fixture.facade().recent_logs(&query).entries, []);
}

#[tag(unit)]
#[test]
fn the_folder_of_the_logs_of_the_data_folder_is_opened_from_the_routes_and_from_the_icon() {
    let fixture = Fixture::new();
    let facade = fixture.facade();
    LogCommands::open_logs_folder(&facade);
    TrayFacade::open_logs_folder(&facade);
    let logs = PathBuf::from("C:\\data\\logs");
    assert_eq!(fixture.folders.opened(), [logs.clone(), logs]);
}
