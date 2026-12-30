//! The export of the data: the files of the data folder that an export holds, with a manifest,
//! in a zip named and dated by the export.

use crate::data::data_folder::{DataFolder, ExportedFiles, Manifest, UnreadableDataFile};
use crate::time::clock::Clock;
use crate::time::local_time::DateTime;

/// The zip of an export, ready to send.
#[derive(Clone, Debug, PartialEq)]
pub struct DataExportFile {
    /// Name of the file, dated by the local time of the export:
    /// `d2r-save-manager-data-YYYYMMDD-HHMMSS.zip`.
    pub name: String,
    /// Bytes of the zip.
    pub bytes: Vec<u8>,
}

/// The zip of the files of `folder` that an export holds, dated by `clock`. A log of the
/// overlay that cannot be read is left out, with a warning; the first other file that cannot be
/// read fails the export.
pub fn export_data(
    folder: &dyn DataFolder,
    clock: &dyn Clock,
) -> Result<DataExportFile, UnreadableDataFile> {
    let ExportedFiles {
        files,
        unreadable_logs,
    } = folder
        .exported_files()
        .inspect_err(|error| tracing::error!("The data cannot be exported: {error}"))?;
    for log in unreadable_logs {
        tracing::warn!("Log of the overlay left out of the data export: {log}");
    }
    let exported_at = clock.now();
    let manifest = Manifest {
        application_version: env!("CARGO_PKG_VERSION").to_owned(),
        exported_at,
    };
    let bytes = folder.zip(&manifest, &files);
    tracing::info!(
        "Data exported: {} files, {} bytes",
        files.len(),
        bytes.len()
    );
    Ok(DataExportFile {
        name: file_name(clock.local_date_time(exported_at)),
        bytes,
    })
}

/// Name of the zip of an export at the local time `at`.
fn file_name(at: DateTime) -> String {
    format!(
        "d2r-save-manager-data-{:04}{:02}{:02}-{:02}{:02}{:02}.zip",
        at.year, at.month, at.day, at.hour, at.minute, at.second
    )
}

#[cfg(test)]
mod tests {
    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind::Expansion;
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{DataExportFile, export_data};
    use crate::data::data_folder::{DataFile, UnreadableDataFile};
    use crate::testing::clock::FakeClock;
    use crate::testing::data_folder::FakeDataFolder;
    use crate::testing::log_capture::captured;

    /// 2026-12-20T09:05:07Z.
    const EXPORTED_AT: i64 = 1_797_757_507_000;

    #[tag(unit)]
    #[test]
    fn the_files_of_the_data_folder_are_zipped_with_a_manifest_and_the_export_is_logged() {
        let folder = FakeDataFolder::default()
            .with_file(DataFile::Settings, b"{}")
            .with_file(DataFile::Collection(GameMode::new(Expansion, true)), b"{}")
            .with_file(DataFile::ScanHistory, b"{}");
        let clock = FakeClock::new(EXPORTED_AT, 0);

        let (exported, logs) = captured(|| export_data(&folder, &clock));

        let zip = format!(
            "manifest {} {EXPORTED_AT}\nsettings.json\ncollection/expansion-hardcore.json\n\
             history/scans.json",
            env!("CARGO_PKG_VERSION")
        );
        assert_eq!(
            exported,
            Ok(DataExportFile {
                name: "d2r-save-manager-data-20261220-090507.zip".to_owned(),
                bytes: zip.clone().into_bytes(),
            })
        );
        assert_eq!(
            logs,
            [(
                Level::INFO,
                format!("Data exported: 3 files, {} bytes", zip.len())
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_export_is_named_after_the_local_time_of_its_date() {
        // two hours ahead of UTC: the next day
        let clock = FakeClock::new(EXPORTED_AT + 15 * 3_600_000, 0).in_zone(|_| 7200);
        let exported = export_data(&FakeDataFolder::default(), &clock).expect("exported");
        assert_eq!(exported.name, "d2r-save-manager-data-20261221-020507.zip");
    }

    #[tag(unit)]
    #[test]
    fn the_logs_of_the_overlay_that_cannot_be_read_are_left_out_with_a_warning_each() {
        let folder = FakeDataFolder::default()
            .with_file(DataFile::Settings, b"{}")
            .with_file(DataFile::OverlayLog(1), b"older")
            .unreadable_log(DataFile::OverlayLog(0), "access denied")
            .unreadable_log(DataFile::OverlayLog(2), "used by another process");
        let clock = FakeClock::new(EXPORTED_AT, 0);

        let (exported, logs) = captured(|| export_data(&folder, &clock));

        let zip = format!(
            "manifest {} {EXPORTED_AT}\nsettings.json\nlogs/d2r-overlay.1.log",
            env!("CARGO_PKG_VERSION")
        );
        assert_eq!(
            exported.map(|exported| exported.bytes),
            Ok(zip.clone().into_bytes())
        );
        let left_out = "Log of the overlay left out of the data export";
        assert_eq!(
            logs,
            [
                (
                    Level::WARN,
                    format!("{left_out}: logs/d2r-overlay.log: access denied")
                ),
                (
                    Level::WARN,
                    format!("{left_out}: logs/d2r-overlay.2.log: used by another process")
                ),
                (
                    Level::INFO,
                    format!("Data exported: 2 files, {} bytes", zip.len())
                ),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_file_that_cannot_be_read_fails_the_export_with_an_error_in_the_logs() {
        let folder = FakeDataFolder::default()
            .with_file(DataFile::Settings, b"{}")
            .unreadable("history/scans.json", "access denied");
        let clock = FakeClock::new(EXPORTED_AT, 0);

        let (exported, logs) = captured(|| export_data(&folder, &clock));

        assert_eq!(
            exported,
            Err(UnreadableDataFile {
                path: "history/scans.json".to_owned(),
                reason: "access denied".to_owned(),
            })
        );
        assert_eq!(
            logs,
            [(
                Level::ERROR,
                "The data cannot be exported: history/scans.json: access denied".to_owned()
            )]
        );
    }
}
