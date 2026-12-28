//! The logs through the facade: their last entries and their folder opened.

use std::path::PathBuf;

use d2r_test_tag::tag;

use crate::inbound::{LogCommands, TrayFacade};
use crate::logs::recent_logs::LogQuery;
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
fn the_folder_of_the_logs_of_the_data_folder_is_opened_from_the_routes_and_from_the_icon() {
    let fixture = Fixture::new();
    let facade = fixture.facade();
    LogCommands::open_logs_folder(&facade);
    TrayFacade::open_logs_folder(&facade);
    let logs = PathBuf::from("C:\\data\\logs");
    assert_eq!(fixture.folders.opened(), [logs.clone(), logs]);
}
