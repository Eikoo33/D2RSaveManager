//! The application facade: the use cases wired together over the outbound ports, behind the
//! inbound ports of [`crate::inbound`]. It sequences what spans several use cases (a scan, then
//! its record in the history; a copy, then its record; a change of the settings, then the
//! schedule of the scans), so that an assembly only builds the adapters and hands the facade to
//! its inbound adapters (routes, timers, icon).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use d2r_core::game_mode::GameMode;
use d2r_core::language::Language;
use d2r_core::move_buffer::ItemReference;

use crate::archive::{ArchiveError, ArchiveService, CharacterRef};
use crate::backup::backup_scheduler::{BackupScheduler, Backups};
use crate::backup::copies::{
    BackupSnapshots, dated_folders, day_dir, delete_copy, deletion_refused_while_running,
    list_copies,
};
use crate::backup::explorer::open_in_explorer;
use crate::backup::game_process::{GameProbe, GameProcess};
use crate::backup::git_sync::{GitClient, GitRepo, GitSync};
use crate::backup::recorded_backups::{ExclusiveWork, RecordedBackups};
use crate::backup::restore::{RestoreRequest, RestoreService};
use crate::backup::restore_error::RestoreError;
use crate::backup::trash::Trash;
use crate::backup::{BackupError, BackupService, BackupTarget, BackupTrigger};
use crate::collection::backup_copies::{
    CollectionCopyError, CopyRestore, list_copies as list_collection_copies,
    restore_refused_while_running,
};
use crate::collection::collection_service::{
    CollectionError, CollectionService, SharedCollections,
};
use crate::collection::collection_store::CollectionStore;
use crate::collection::copy_store::CollectionCopyStore;
use crate::collection::dated_restore::DatedChoice;
use crate::collection::dated_service::{
    DatedAction, DatedCollectionError, DatedDeleted, DatedOverview,
    refused_while_running as dated_refused_while_running,
};
use crate::collection::dated_store::DatedCollectionStore;
use crate::data::data_export::{DataExportFile, export_data};
use crate::data::data_folder::DataFile;
use crate::data::data_folder::{DataFolder, UnreadableDataFile};
use crate::data::data_import::{
    CheckedImport, DataImport, DataImportError, refused, refused_while_running,
};
use crate::export::format::ExportFormat;
use crate::export::inventory::{ExportFile, InventoryExport};
use crate::export::table::{ExportWriteError, TableWriter};
use crate::favourites::favourite_items::{entry, put_in_buffer, refreshed, view};
use crate::favourites::favourites_service::{FavouritesError, FavouritesService};
use crate::favourites::favourites_store::FavouritesStore;
use crate::folder_opener::FolderOpener;
use crate::history::backup_history::BackupRecord;
use crate::history::history_store::{HistoryPageSize, HistoryStore, RunPage};
use crate::history::scan_history::ScanRecord;
use crate::inbound::{
    Application, ArchiveCommands, BackupCommands, BufferCommands, CollectionCommands, DataCommands,
    FavouritesCommands, Job, Jobs, LastCopy, LogCommands, MoveCommands, RestoreCommands,
    SettingsCommands, TrayFacade,
};
use crate::item_move::buffer::{BufferError, BufferListing, BufferService, ScannedItem};
use crate::item_move::buffer_store::MoveBufferStore;
use crate::item_move::item_id::{ItemId, OwnerId};
use crate::item_move::item_key::ItemKey;
use crate::item_move::move_service::{
    Destination, ItemMoveError, MovePreview, MoveService, SeriesMove, SeriesPreview,
};
use crate::logs::log_files::LogFiles;
use crate::logs::logs_folder;
use crate::logs::recent_logs::{LogQuery, recent_logs};
use crate::models::archive::MoveResult;
use crate::models::buffer::BufferView;
use crate::models::collection::{
    CollectionBackup, CollectionRestored, CollectionView, DatedOutcome,
};
use crate::models::data::{DataImportInspection, DataImportResult};
use crate::models::dated_collections::{
    DatedCollectionDeleted, DatedCollectionStarted, DatedCollections,
};
use crate::models::favourites::{FavouritesBufferResult, FavouritesView};
use crate::models::logs::RecentLogs;
use crate::models::restore::{BackupCopy, RestoreResult};
use crate::models::saves::{CharacterDetail, CharacterInfo};
use crate::save_store::{SaveRewriter, SaveStore, SaveWriter};
use crate::saves_write_lock::SavesWriteLock;
use crate::scan::MiscItems;
use crate::scan::library::{SaveLibrary, ScanSettings, ScanTrigger};
use crate::scan::read_queries;
use crate::scan::recorded_scans::RecordedScans;
use crate::scan::scan_scheduler::{LibraryScans, ScanScheduler, follow_settings, update_settings};
use crate::scan::snapshot::Snapshot;
use crate::settings::log_level::LogLevelSwitch;
use crate::settings::settings_store::SettingsStore;
use crate::settings::{
    AppSettings, BackupUpdate, ConfiguredSettings, Settings, SettingsError, SettingsUpdate,
    VersionedSettings, absolute, detect_saves_dir, local_path,
};
use crate::time::clock::Clock;
use crate::time::timestamp::Timestamp;

#[cfg(test)]
mod tests;

/// The outbound ports of the application, as one set of adapter types.
pub trait Ports: 'static {
    /// The save files, read and written (shared by the scan, the archiving, the item move and
    /// git).
    type Saves: SaveWriter + SaveRewriter + Clone + Send + Sync + 'static;
    /// The clock (shared by every use case).
    type Clock: Clock + Clone + Send + Sync + 'static;
    /// The files of the histories (shared by the scans and the copies).
    type Histories: HistoryStore + Clone + Send + Sync + 'static;
    /// The file of the settings.
    type Settings: SettingsStore + Send + Sync + 'static;
    /// The processes of the system, where the game is looked for.
    type Game: GameProbe + Send + Sync + 'static;
    /// The files of the copies of the saves.
    type Target: BackupTarget + Send + Sync + 'static;
    /// The git processes.
    type Git: GitClient + Send + Sync + 'static;
    /// The writer of the CSV export.
    type Csv: TableWriter + Send + Sync + 'static;
    /// The writer of the `.xlsx` export.
    type Xlsx: TableWriter + Send + Sync + 'static;
    /// The file of the move buffer.
    type MoveBuffer: MoveBufferStore + Send + Sync + 'static;
    /// The files of the favourite lists.
    type Favourites: FavouritesStore + Send + Sync + 'static;
    /// The files of the collections.
    type Collections: CollectionStore + CollectionCopyStore + Send + Sync + 'static;
    /// The files of the dated collections and of the trophies.
    type DatedCollections: DatedCollectionStore + Send + Sync + 'static;
    /// The data folder as a whole, for the export and the import of the data.
    type Data: DataFolder + Send + Sync + 'static;
    /// The switch of the level of the logs.
    type LogLevels: LogLevelSwitch + Send + Sync + 'static;
    /// The log files, read back.
    type LogFiles: LogFiles + Send + Sync + 'static;
    /// The opener of folders in the file explorer.
    type Folders: FolderOpener + Send + Sync + 'static;
    /// The Recycle Bin, where a backup deleted by the user goes.
    type Trash: Trash + Send + Sync + 'static;
}

/// The adapters of the outbound ports `P`.
pub struct Adapters<P: Ports> {
    /// The save files.
    pub saves: P::Saves,
    /// The clock.
    pub clock: P::Clock,
    /// The files of the histories.
    pub histories: P::Histories,
    /// The file of the settings.
    pub settings: P::Settings,
    /// The probe of the game.
    pub game: P::Game,
    /// The files of the copies.
    pub backup_target: P::Target,
    /// The git processes.
    pub git: P::Git,
    /// The writer of the CSV export.
    pub csv: P::Csv,
    /// The writer of the `.xlsx` export.
    pub xlsx: P::Xlsx,
    /// The file of the move buffer.
    pub move_buffer: P::MoveBuffer,
    /// The files of the favourite lists.
    pub favourites: P::Favourites,
    /// The files of the collections.
    pub collections: P::Collections,
    /// The files of the dated collections and of the trophies.
    pub dated_collections: P::DatedCollections,
    /// The data folder as a whole.
    pub data: P::Data,
    /// The switch of the level of the logs.
    pub log_levels: P::LogLevels,
    /// The log files.
    pub log_files: P::LogFiles,
    /// The opener of folders.
    pub folders: P::Folders,
    /// The Recycle Bin.
    pub trash: P::Trash,
}

/// What the facade is configured with, besides its adapters.
pub struct Setup<'a> {
    /// The settings configured by the environment, overridden by the file of the settings.
    pub configured: &'a ConfiguredSettings,
    /// The Windows profile (`USERPROFILE`), where the saves are looked for first.
    pub user_profile: Option<&'a Path>,
    /// The home folder of the user, where the saves are looked for next.
    pub user_home: &'a Path,
    /// The data folder, where git keeps the fingerprints of its servers and the logs are
    /// written.
    pub data_dir: PathBuf,
    /// `GIT_SSH_COMMAND` is in the environment of the backend.
    pub git_ssh_command: bool,
}

type Library<P> = SaveLibrary<<P as Ports>::Saves, <P as Ports>::Clock>;
type Game<P> = Arc<GameProcess<<P as Ports>::Game, <P as Ports>::Clock>>;
type Git<P> = Arc<
    GitSync<<P as Ports>::Git, <P as Ports>::Saves, <P as Ports>::Clock, <P as Ports>::Settings>,
>;
type Scans<P> = RecordedScans<<P as Ports>::Saves, <P as Ports>::Clock, <P as Ports>::Histories>;
type ScanSchedule<P> = ScanScheduler<
    LibraryScans<
        <P as Ports>::Saves,
        <P as Ports>::Clock,
        <P as Ports>::Histories,
        <P as Ports>::Settings,
    >,
    Game<P>,
    <P as Ports>::Clock,
>;
type Copies<P> = Arc<
    RecordedBackups<
        BackupService<
            <P as Ports>::Target,
            Git<P>,
            <P as Ports>::Clock,
            <P as Ports>::Settings,
            <P as Ports>::Saves,
        >,
        <P as Ports>::Histories,
    >,
>;
type CopySchedule<P> =
    BackupScheduler<Copies<P>, Game<P>, <P as Ports>::Clock, <P as Ports>::Settings>;

/// An import of the data running: its flag, cleared when it ends, even by a panic.
struct Importing<'a>(&'a AtomicBool);

impl Drop for Importing<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

/// The use cases of the application over the adapters of `P`, behind its inbound ports.
pub struct AppFacade<P: Ports> {
    settings: Arc<AppSettings<P::Settings>>,
    library: Arc<Library<P>>,
    /// The snapshot of the last backup read, apart from the library of the saves.
    backups: BackupSnapshots<P::Saves, P::Clock>,
    scans: Arc<Scans<P>>,
    scan_schedule: ScanSchedule<P>,
    copies: Copies<P>,
    copy_schedule: CopySchedule<P>,
    git: Git<P>,
    game: Game<P>,
    archive: ArchiveService<P::Saves, Game<P>, Arc<Library<P>>>,
    restore: RestoreService<P::Saves, Game<P>, P::Clock, Arc<Library<P>>>,
    moves: MoveService<P::Saves, Game<P>, P::Saves, Arc<Library<P>>>,
    export: InventoryExport<P::Csv, P::Xlsx, P::Clock>,
    clock: P::Clock,
    saves: P::Saves,
    move_buffer: P::MoveBuffer,
    favourite_lists: Arc<P::Favourites>,
    /// The lock of the changes of the favourite lists, shared with the refresh after a scan.
    favourites_writing: Arc<Mutex<()>>,
    /// The files of the collections and the collections known in memory, shared with the
    /// record after a scan and with the copies: the routes, the scans and the copies see the
    /// same collections, read once from their files.
    collections: SharedCollections,
    /// The data folder as a whole, for the export and the import of the data.
    data: P::Data,
    /// Set while an import of the data runs: one import at a time.
    importing: AtomicBool,
    /// The lock of the writes of the saves, shared by every service that writes them.
    writes: SavesWriteLock,
    log_files: P::LogFiles,
    folders: P::Folders,
    trash: P::Trash,
    /// The folder of the logs of the data folder.
    logs_folder: PathBuf,
    /// The data folder, where a restore of a collection sets the one it replaces aside.
    data_dir: PathBuf,
}

impl<P: Ports> AppFacade<P> {
    /// The use cases over `adapters`, configured by `setup`: the settings and the histories
    /// are read, nothing is scanned nor scheduled yet. Without a configured or saved folder of
    /// the saves, it is looked for in the Windows profile, then in the home folder.
    pub fn new(adapters: Adapters<P>, setup: &Setup) -> Self {
        let Adapters {
            saves,
            clock,
            histories,
            settings,
            game,
            backup_target,
            git,
            csv,
            xlsx,
            move_buffer,
            favourites,
            collections,
            dated_collections,
            data,
            log_levels,
            log_files,
            folders,
            trash,
        } = adapters;
        let settings = Arc::new(
            AppSettings::new(setup.configured, settings, || {
                detect_saves_dir(&saves, setup.user_profile, setup.user_home)
            })
            .applying_log_level(log_levels),
        );
        let library = Arc::new(SaveLibrary::new(saves.clone(), clock.clone()));
        let favourite_lists = Arc::new(favourites);
        let favourites_writing = Arc::new(Mutex::new(()));
        let backups = BackupSnapshots::new(saves.clone(), clock.clone());
        // after each scan, the favourite lists take their items as found ("where is it now"),
        // then the collection of every mode records what the scan saw of it for the first
        // time, or is started by the take-over of what exists; neither step stops the other
        let refreshed_lists = (favourite_lists.clone(), favourites_writing.clone());
        let collections = Arc::new(collections);
        let collections = SharedCollections::new(
            collections.clone(),
            collections,
            Arc::new(dated_collections),
        );
        let recorded_collections = (collections.clone(), clock.clone(), settings.clone());
        let scans = Arc::new(
            RecordedScans::new(library.clone(), histories.clone()).after_each_scan(
                move |snapshot| {
                    let (store, writing) = &refreshed_lists;
                    FavouritesService {
                        store: &**store,
                        mode: snapshot.game_mode,
                        writing,
                    }
                    .refresh(&|lists| refreshed(lists, snapshot));
                    let (collections, clock, settings) = &recorded_collections;
                    collections
                        .service(clock, settings.current().dated_collections)
                        .record_scan(snapshot);
                },
            ),
        );
        let game = Arc::new(GameProcess::new(game, clock.clone()));
        let scan_schedule = ScanScheduler::new(
            LibraryScans {
                scans: scans.clone(),
                settings: settings.clone(),
            },
            game.clone(),
            clock.clone(),
        );
        // one lock for every service that writes the saves: two writes never cross; the
        // copies and the git commit read the saves under it
        let writes = SavesWriteLock::default();
        let git = Arc::new(GitSync::new(
            settings.clone(),
            git,
            saves.clone(),
            clock.clone(),
            setup.data_dir.clone(),
            setup.git_ssh_command,
            writes.clone(),
        ));
        let copies = Arc::new(RecordedBackups::new(
            BackupService::new(
                settings.clone(),
                saves.clone(),
                backup_target,
                git.clone(),
                clock.clone(),
                writes.clone(),
                collections.clone(),
            ),
            histories,
        ));
        let copy_schedule = BackupScheduler::new(
            settings.clone(),
            copies.clone(),
            game.clone(),
            clock.clone(),
        );
        let archive =
            ArchiveService::new(saves.clone(), game.clone(), library.clone(), writes.clone());
        let restore = RestoreService::new(
            saves.clone(),
            game.clone(),
            clock.clone(),
            library.clone(),
            writes.clone(),
            setup.data_dir.clone(),
        );
        let moves = MoveService::new(saves.clone(), game.clone(), saves.clone(), library.clone());
        let export = InventoryExport::new(csv, xlsx, clock.clone());
        AppFacade {
            settings,
            library,
            backups,
            scans,
            scan_schedule,
            copies,
            copy_schedule,
            git,
            game,
            archive,
            restore,
            moves,
            export,
            clock,
            saves,
            move_buffer,
            favourite_lists,
            favourites_writing,
            collections,
            data,
            importing: AtomicBool::new(false),
            writes,
            log_files,
            folders,
            trash,
            logs_folder: logs_folder(&setup.data_dir),
            data_dir: setup.data_dir.clone(),
        }
    }

    /// Schedules the scans following the settings, then scans at once (`Startup`).
    pub fn start_scans(&self) {
        let settings = self.settings.current();
        self.scan_schedule
            .start(settings.scan_interval_minutes, settings.live_scan_seconds);
    }

    /// Schedules the copies following the settings, then copies at once if asked at startup.
    pub fn start_backups(&self) {
        self.copy_schedule.start();
    }

    /// The snapshot of the backup `day` of the folder of the copies of the settings, in their
    /// languages and with their miscellaneous items, read in the mode shown: a
    /// backup of another mode is not found.
    fn backup_snapshot(&self, day: &str) -> Result<Arc<Snapshot>, RestoreError> {
        let settings = self.settings.current();
        let (dir, mode) = self.backup_dir(&settings, day)?;
        Ok(self.backups.snapshot(&ScanSettings {
            saves_dir: dir,
            game_mode: mode,
            ..ScanSettings::of(&settings)
        }))
    }

    /// The folder of the backup `day` of the folder of the copies of `settings`, and the mode
    /// shown, whose backups alone are found.
    fn backup_dir(
        &self,
        settings: &Settings,
        day: &str,
    ) -> Result<(PathBuf, GameMode), RestoreError> {
        let mode = self.snapshot_of(settings).game_mode;
        Ok((
            day_dir(&self.saves, &copies_dir(settings)?, day, mode)?,
            mode,
        ))
    }

    /// The snapshot of the saves of `settings`, in whose keys the API names the items.
    fn snapshot_of(&self, settings: &Settings) -> Arc<Snapshot> {
        self.scans.snapshot(&ScanSettings::of(settings))
    }

    /// The use cases of the favourite lists of the mode shown by `snapshot`, over their files.
    fn favourite_lists(&self, snapshot: &Snapshot) -> FavouritesService<'_> {
        FavouritesService {
            store: &*self.favourite_lists,
            mode: snapshot.game_mode,
            writing: &self.favourites_writing,
        }
    }

    /// The use cases of the collections, over their files and the collections known in
    /// memory.
    fn collection_service(&self) -> CollectionService<'_> {
        self.collections
            .service(&self.clock, self.settings.current().dated_collections)
    }

    /// The import of the data, over the data folder and the files of the collections.
    fn data_import(&self) -> DataImport<'_> {
        DataImport {
            folder: &self.data,
            collections: &*self.collections.store,
            clock: &self.clock,
            data_dir: &self.data_dir,
        }
    }

    /// What `work` returns, run while no scan runs nor records when `import` holds the history
    /// of the scans, which is then read again; run at once otherwise.
    fn replacing_scan_history<T>(&self, import: &CheckedImport, work: impl FnOnce() -> T) -> T {
        if import.holds(&DataFile::ScanHistory) {
            self.scans.replacing_history(work)
        } else {
            work()
        }
    }

    /// The favourite lists of the mode shown by the snapshot of the settings, once `change`
    /// made on them (given that snapshot too), seen through that snapshot.
    fn changed_favourites(
        &self,
        change: impl FnOnce(&FavouritesService<'_>, &Snapshot) -> Result<(), FavouritesError>,
    ) -> Result<FavouritesView, FavouritesError> {
        let snapshot = self.snapshot_of(&self.settings.current());
        let lists = self.favourite_lists(&snapshot);
        change(&lists, &snapshot)?;
        Ok(view(lists.lists()?, &snapshot))
    }

    /// What `work` does with the buffer of the mode shown by the snapshot of the current
    /// settings, over their saves folder, its miscellaneous items hidden or listed as they say;
    /// `work` is also given these settings and that snapshot.
    fn with_buffer<T>(
        &self,
        work: impl FnOnce(&BufferService<'_>, &Settings, &Snapshot) -> T,
    ) -> T {
        let settings = self.settings.current();
        let snapshot = self.snapshot_of(&settings);
        let buffer = BufferService {
            saves: &self.saves,
            buffer: &self.move_buffer,
            saves_dir: &settings.saves_dir,
            misc_items: MiscItems::of(&settings),
            mode: snapshot.game_mode,
        };
        work(&buffer, &settings, &snapshot)
    }
}

impl<P: Ports> Jobs for AppFacade<P> {
    fn now(&self) -> Timestamp {
        self.clock.now()
    }

    fn next_at(&self, job: Job) -> Option<Timestamp> {
        match job {
            Job::Scan => self.scan_schedule.next_run(),
            Job::LiveScan => self.scan_schedule.next_live_check(),
            Job::DailyBackup => self.copy_schedule.next_daily_at(),
            Job::GameBackup => self.copy_schedule.next_game_check(),
        }
    }

    fn run_if_due(&self, job: Job) {
        match job {
            Job::Scan => self.scan_schedule.scan_if_due(),
            Job::LiveScan => self.scan_schedule.live_check_if_due(),
            Job::DailyBackup => self.copy_schedule.daily_if_due(),
            Job::GameBackup => self.copy_schedule.game_check_if_due(),
        }
    }
}

impl<P: Ports> SettingsCommands for AppFacade<P> {
    /// A change of the setting of the dated collections scans at once: the pause of the dated
    /// collections starts, or their resume comes, at the change.
    fn update_settings(&self, update: &SettingsUpdate) -> Result<VersionedSettings, SettingsError> {
        let was_on = self.settings.current().dated_collections;
        let versioned = update_settings(&self.settings, &self.scan_schedule, update)?;
        if versioned.settings.dated_collections != was_on {
            self.scans
                .refresh(&ScanSettings::of(&versioned.settings), ScanTrigger::Change);
        }
        Ok(versioned)
    }

    fn rescan(&self, settings: &ScanSettings) {
        self.scans.refresh(settings, ScanTrigger::Manual);
    }
}

impl<P: Ports> BackupCommands for AppFacade<P> {
    fn update_backup(&self, update: &BackupUpdate) -> Result<(), SettingsError> {
        self.settings.update_backup(update)
    }

    fn reschedule_daily_backup(&self) {
        self.copy_schedule.reschedule_daily();
    }

    fn run_backup(&self, trigger: BackupTrigger) -> Result<(), BackupError> {
        self.copies.run(trigger).map(|_| ())
    }
}

/// The item named by `key` in `snapshot`, refused if it names none.
fn resolve<'a>(snapshot: &'a Snapshot, key: &ItemKey) -> Result<&'a ItemId, ItemMoveError> {
    snapshot
        .item_keys
        .item(key)
        .ok_or_else(|| ItemMoveError::UnknownItem(key.clone()))
}

/// Whether the import that ended with `written` wrote or deleted the dated collection of `mode`.
fn dated_written(written: &Result<DataImportResult, DataImportError>, mode: GameMode) -> bool {
    match written {
        Ok(result) => result
            .dated_collections
            .iter()
            .filter(|dated| dated.mode == mode)
            .any(|dated| {
                dated.won_as_trophy
                    || matches!(dated.dated, DatedOutcome::Restored | DatedOutcome::Replaced)
            }),
        Err(DataImportError::WriteFailed {
            written,
            deleted_dated,
            ..
        }) => {
            written.contains(&DataFile::DatedCollection(mode).path())
                || deleted_dated.contains(&mode)
        }
        Err(_) => false,
    }
}

/// The folder of the copies of `settings`, refused when none is set.
fn copies_dir(settings: &Settings) -> Result<PathBuf, RestoreError> {
    let dir = settings.backup.dir.trim();
    if dir.is_empty() {
        return Err(RestoreError::NoBackupFolder);
    }
    Ok(absolute(&local_path(dir)))
}

/// The folder of the copies of `settings`, refused when none is set or when `store` does not
/// find it.
fn existing_copies_dir(
    store: &dyn SaveStore,
    settings: &Settings,
) -> Result<PathBuf, RestoreError> {
    let dir = copies_dir(settings)?;
    if store.is_directory(&dir) {
        Ok(dir)
    } else {
        Err(RestoreError::BackupDirNotFound { dir })
    }
}

impl<P: Ports> RestoreCommands for AppFacade<P> {
    /// The backups of the mode shown.
    fn backup_copies(&self) -> Result<Vec<BackupCopy>, RestoreError> {
        let settings = self.settings.current();
        let copies_dir = copies_dir(&settings)?;
        list_copies(
            &self.saves,
            &copies_dir,
            self.snapshot_of(&settings).game_mode,
        )
    }

    fn backup_characters(&self, day: &str) -> Result<Vec<CharacterInfo>, RestoreError> {
        Ok(self.backup_snapshot(day)?.characters.clone())
    }

    fn backup_character(
        &self,
        day: &str,
        folder: &str,
        name: &str,
    ) -> Result<CharacterDetail, RestoreError> {
        let snapshot = self.backup_snapshot(day)?;
        read_queries::character(&snapshot, folder, name).map_err(|_| {
            RestoreError::CharacterNotFound {
                name: name.to_owned(),
                day: day.to_owned(),
            }
        })
    }

    fn restore_character(
        &self,
        request: RestoreRequest<'_>,
    ) -> Result<RestoreResult, RestoreError> {
        let settings = self.settings.current();
        let copies_dir = copies_dir(&settings)?;
        let mode = self.snapshot_of(&settings).game_mode;
        self.restore
            .restore(&settings.saves_dir, &copies_dir, mode, request)
    }

    /// Refused while a copy, another deletion, an import or a restore of the collection runs,
    /// the refusal naming it. A copy asked during the deletion waits for its end.
    fn delete_backup(&self, day: &str) -> Result<(), RestoreError> {
        self.copies
            .unless_running(ExclusiveWork::BackupDeletion, || {
                let settings = self.settings.current();
                let copies_dir = copies_dir(&settings)?;
                let mode = self.snapshot_of(&settings).game_mode;
                delete_copy(&self.saves, &self.trash, &copies_dir, day, mode)
            })
            .unwrap_or_else(|running| deletion_refused_while_running(day, running))
    }

    fn open_backup_folder(&self) -> Result<(), RestoreError> {
        let settings = self.settings.current();
        open_in_explorer(&self.folders, existing_copies_dir(&self.saves, &settings))
    }

    /// A backup of the mode shown.
    fn open_backup_copy_folder(&self, day: &str) -> Result<(), RestoreError> {
        let settings = self.settings.current();
        let dir = self.backup_dir(&settings, day).map(|(dir, _)| dir);
        open_in_explorer(&self.folders, dir)
    }
}

impl<P: Ports> ArchiveCommands for AppFacade<P> {
    fn move_characters(
        &self,
        saves_dir: &Path,
        characters: &[CharacterRef],
        target: &str,
        create_target: bool,
        force: bool,
    ) -> Result<Vec<MoveResult>, ArchiveError> {
        self.archive
            .move_characters(saves_dir, characters, target, create_target, force)
    }

    fn create_folder(&self, saves_dir: &Path, name: Option<&str>) -> Result<(), ArchiveError> {
        self.archive.create_folder(saves_dir, name)
    }

    fn rename_folder(
        &self,
        saves_dir: &Path,
        name: &str,
        new_name: Option<&str>,
        force: bool,
    ) -> Result<(), ArchiveError> {
        self.archive.rename_folder(saves_dir, name, new_name, force)
    }

    fn delete_folder(&self, saves_dir: &Path, name: &str) -> Result<(), ArchiveError> {
        let other_modes_only = self
            .snapshot_of(&self.settings.current())
            .holds_only_other_modes(name);
        self.archive
            .delete_folder(saves_dir, name, other_modes_only)
    }
}

impl<P: Ports> BufferCommands for AppFacade<P> {
    fn add_to_buffer(&self, item: &ItemKey) -> Result<ItemReference, BufferError> {
        self.with_buffer(|buffer, settings, snapshot| {
            let scanned =
                ScannedItem::of(&snapshot.item_keys, item).ok_or(BufferError::NoSuchItem)?;
            buffer.add_item(&scanned, settings.item_language)
        })
    }

    fn list_buffer(&self) -> BufferListing {
        self.with_buffer(|buffer, settings, snapshot| {
            buffer.list(settings.item_language, &snapshot.item_keys)
        })
    }

    fn remove_from_buffer(&self, reference: &ItemReference) -> Result<(), BufferError> {
        self.with_buffer(|buffer, _, _| buffer.remove(reference))
    }

    fn clear_buffer(&self) -> Result<(), BufferError> {
        self.with_buffer(|buffer, _, _| buffer.clear())
    }
}

impl<P: Ports> FavouritesCommands for AppFacade<P> {
    fn favourites(&self) -> Result<FavouritesView, FavouritesError> {
        self.changed_favourites(|_, _| Ok(()))
    }

    fn create_favourite_list(&self, name: &str) -> Result<FavouritesView, FavouritesError> {
        self.changed_favourites(|lists, _| lists.create(name))
    }

    fn rename_favourite_list(
        &self,
        name: &str,
        new_name: &str,
    ) -> Result<FavouritesView, FavouritesError> {
        self.changed_favourites(|lists, _| lists.rename(name, new_name))
    }

    fn delete_favourite_list(&self, name: &str) -> Result<FavouritesView, FavouritesError> {
        self.changed_favourites(|lists, _| lists.delete(name))
    }

    /// The list is looked up before the item. The item is kept as the snapshot of the settings
    /// describes it, and the lists answered are seen through that same snapshot.
    fn add_favourite(&self, list: &str, item: &ItemKey) -> Result<FavouritesView, FavouritesError> {
        self.changed_favourites(|lists, snapshot| lists.add(list, &|| entry(snapshot, item)))
    }

    fn remove_favourite(&self, list: &str, id: &str) -> Result<FavouritesView, FavouritesError> {
        self.changed_favourites(|lists, _| lists.remove(list, id))
    }

    fn put_favourites_in_buffer(
        &self,
        list: &str,
    ) -> Result<FavouritesBufferResult, FavouritesError> {
        self.with_buffer(|buffer, settings, snapshot| {
            let favourites = view(self.favourite_lists(snapshot).lists()?, snapshot);
            let names = put_in_buffer(&favourites, list, &snapshot.item_keys, &|items| {
                buffer.add_items(items, settings.item_language)
            })?;
            let listing = buffer.list(settings.item_language, &snapshot.item_keys);
            Ok(FavouritesBufferResult {
                favourites,
                buffer: BufferView::of(&listing, settings.language),
                names,
            })
        })
    }
}

/// The dated collections of the mode shown (Backlog task TASK-86). The inbound port of the
/// collections gives them to the routes.
impl<P: Ports> AppFacade<P> {
    /// Starts the dated collection of the mode shown, over the saves as the scan reads them
    /// now; its start date. Refused while a backup, a backup deletion, a restore of the
    /// collection or an import of the data runs, the refusal naming it.
    pub fn start_dated_collection(&self) -> Result<Timestamp, DatedCollectionError> {
        self.unless_dated_blocked(DatedAction::Start)?;
        let snapshot = self.snapshot_of(&self.settings.current());
        self.collection_service().start_dated(&snapshot)
    }

    /// Deletes the dated collection of the mode shown, set aside first in the data folder.
    /// Refused while a backup or a work runs, as the start.
    pub fn delete_dated_collection(&self) -> Result<DatedDeleted, DatedCollectionError> {
        self.unless_dated_blocked(DatedAction::Deletion)?;
        let mode = self.settings.current().game_mode;
        self.collection_service().delete_dated(mode, &self.data_dir)
    }

    /// Refuses `action` on the dated collection of the mode shown while a backup or a work
    /// runs. A backup or a work that starts right after waits for the collections it changes.
    fn unless_dated_blocked(&self, action: DatedAction) -> Result<(), DatedCollectionError> {
        self.copies.idle().map_err(|running| {
            dated_refused_while_running(self.settings.current().game_mode, action, running)
        })
    }

    /// The dated collection in progress of the mode shown and its trophies.
    pub fn dated_collections(&self) -> DatedOverview {
        let mode = self.settings.current().game_mode;
        self.collection_service().dated_overview(mode)
    }

    /// The view of the dated collection of the mode shown.
    pub fn dated_collection(&self) -> Result<CollectionView, DatedCollectionError> {
        let snapshot = self.snapshot_of(&self.settings.current());
        self.collection_service().dated_view(&snapshot)
    }

    /// The view of the trophy of the mode shown started at `started_at`.
    pub fn trophy(&self, started_at: Timestamp) -> Result<CollectionView, DatedCollectionError> {
        let snapshot = self.snapshot_of(&self.settings.current());
        self.collection_service().trophy_view(&snapshot, started_at)
    }
}

impl<P: Ports> CollectionCommands for AppFacade<P> {
    fn collection(&self) -> CollectionView {
        let snapshot = self.snapshot_of(&self.settings.current());
        self.collection_service().view(&snapshot)
    }

    fn mark_collection_seen(&self) -> Result<usize, CollectionError> {
        let mode = self.snapshot_of(&self.settings.current()).game_mode;
        self.collection_service().mark_seen(mode)
    }

    fn collection_novelties(&self, mode: GameMode) -> usize {
        self.collection_service().novelties(mode)
    }

    fn collection_copies(&self) -> Result<Vec<CollectionBackup>, CollectionCopyError> {
        let settings = self.settings.current();
        let Ok(copies_dir) = copies_dir(&settings) else {
            return Ok(Vec::new());
        };
        let mode = self.snapshot_of(&settings).game_mode;
        let folders = dated_folders(&self.saves, &copies_dir, mode)?;
        Ok(list_collection_copies(
            &*self.collections.copies,
            folders,
            mode,
        ))
    }

    /// Refused while a copy, a deletion of a backup, an import or another restore runs, the
    /// refusal naming it. A copy asked during the restore waits for its end.
    fn restore_collection(
        &self,
        day: &str,
        dated: Option<DatedChoice>,
    ) -> Result<CollectionRestored, CollectionCopyError> {
        let settings = self.settings.current();
        let mode = self.snapshot_of(&settings).game_mode;
        self.copies
            .unless_running(ExclusiveWork::CollectionRestore, || {
                let folder = copies_dir(&settings)
                    .ok()
                    .and_then(|dir| day_dir(&self.saves, &dir, day, mode).ok());
                self.collections.restore_copy(
                    &self.clock,
                    CopyRestore {
                        mode,
                        day,
                        folder: folder.as_deref(),
                        data_dir: &self.data_dir,
                        dated,
                    },
                )
            })
            .unwrap_or_else(|running| restore_refused_while_running(mode, day, running))
    }

    fn dated_overview(&self) -> DatedCollections {
        self.dated_collections().listing()
    }

    fn dated_view(&self) -> Result<CollectionView, DatedCollectionError> {
        self.dated_collection()
    }

    fn trophy_view(&self, started_at: Timestamp) -> Result<CollectionView, DatedCollectionError> {
        self.trophy(started_at)
    }

    fn start_dated(&self) -> Result<DatedCollectionStarted, DatedCollectionError> {
        let started_at = self.start_dated_collection()?;
        Ok(DatedCollectionStarted { started_at })
    }

    fn delete_dated(&self) -> Result<DatedCollectionDeleted, DatedCollectionError> {
        self.delete_dated_collection()
            .map(DatedCollectionDeleted::from)
    }
}

impl<P: Ports> DataCommands for AppFacade<P> {
    fn export_data(&self) -> Result<DataExportFile, UnreadableDataFile> {
        export_data(&self.data, &self.clock)
    }

    fn inspect_data_import(&self, zip: &[u8]) -> Result<DataImportInspection, DataImportError> {
        self.data_import().inspect(zip)
    }

    /// One import at a time, checked before any other lock; then, while no copy, deletion of a
    /// backup nor restore of the collection runs (refused, naming what runs; a copy asked
    /// meanwhile waits), under the locks of the writers of what the zip holds: the
    /// recording of the scans for their history, the lock of the favourite lists, the
    /// collections known in memory, the lock of the settings. What the zip held is read again
    /// under those locks, even after a write that failed: the memory follows the disk. The
    /// saves are then scanned (`Change`), so that the collections imported are completed at
    /// once by what the saves hold.
    fn import_data(
        &self,
        zip: &[u8],
        dated: Option<DatedChoice>,
    ) -> Result<DataImportResult, DataImportError> {
        if self.importing.swap(true, Ordering::SeqCst) {
            return Err(refused(DataImportError::ImportRunning));
        }
        let _importing = Importing(&self.importing);
        let use_case = self.data_import();
        let import = use_case.check(zip)?;
        let previous = self.settings.current();
        let written = self
            .copies
            .unless_running(ExclusiveWork::DataImport, || {
                let written = self.replacing_scan_history(&import, || {
                    let _favourites = self
                        .favourites_writing
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner);
                    let mut known = self
                        .collections
                        .known
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner);
                    let written = if import.holds(&DataFile::Settings) {
                        self.settings
                            .reloaded_after(|| use_case.write(&import, dated))
                    } else {
                        use_case.write(&import, dated)
                    };
                    for mode in import.collection_modes() {
                        known.forget(mode);
                    }
                    for mode in GameMode::ALL {
                        if dated_written(&written, mode) {
                            known.forget_dated(mode);
                        }
                    }
                    written
                });
                if import.holds(&DataFile::BackupHistory) {
                    self.copies.reload_history();
                }
                written
            })
            .map_err(refused_while_running)?;
        if let Err(DataImportError::DatedChoiceRequired { .. }) = written {
            // refused before any write: nothing to read again nor to scan
            return written;
        }
        let current = self.settings.current();
        if import.holds(&DataFile::Settings) {
            follow_settings(&self.scan_schedule, &previous, &current);
            self.copy_schedule.reschedule_daily();
        }
        // even after a write that failed: what was written is completed by the saves
        self.scans
            .refresh(&ScanSettings::of(&current), ScanTrigger::Change);
        written
    }
}

impl<P: Ports> MoveCommands for AppFacade<P> {
    fn preview_move(
        &self,
        item: &ItemKey,
        destination: &Destination,
    ) -> Result<MovePreview, ItemMoveError> {
        let settings = self.settings.current();
        let snapshot = self.snapshot_of(&settings);
        self.moves.preview(
            &settings.saves_dir,
            MiscItems::of(&settings),
            resolve(&snapshot, item)?,
            destination,
        )
    }

    /// The items the keys name in no save scanned are refused alone; the others are
    /// previewed as a series of their own.
    fn preview_move_series(
        &self,
        owner: &OwnerId,
        moves: &[SeriesMove<ItemKey>],
    ) -> Result<SeriesPreview, ItemMoveError> {
        let settings = self.settings.current();
        let snapshot = self.snapshot_of(&settings);
        let resolved: Vec<_> = moves
            .iter()
            .map(|series_move| {
                resolve(&snapshot, &series_move.item).map(|item| SeriesMove {
                    item: item.clone(),
                    target: series_move.target,
                })
            })
            .collect();
        let found: Vec<SeriesMove> = resolved.iter().flatten().cloned().collect();
        let mut outcomes = self
            .moves
            .preview_series(&settings.saves_dir, MiscItems::of(&settings), owner, &found)?
            .into_iter();
        Ok(resolved
            .into_iter()
            .map(|series_move| {
                series_move.and_then(|_| outcomes.next().expect("an outcome per item found"))
            })
            .collect())
    }

    /// Holds the lock of the writes during the whole move, from its checks to its rewrite, so
    /// that no archiving, copy or git commit runs in the meantime.
    fn execute_move(
        &self,
        item: &ItemKey,
        item_hash: u64,
        destination: &Destination,
    ) -> Result<MovePreview, ItemMoveError> {
        let settings = self.settings.current();
        let snapshot = self.snapshot_of(&settings);
        let item = resolve(&snapshot, item)?;
        let _writes = self.writes.hold();
        self.moves.execute(
            &settings.saves_dir,
            MiscItems::of(&settings),
            item,
            item_hash,
            destination,
        )
    }
}

impl<P: Ports> LogCommands for AppFacade<P> {
    fn recent_logs(&self, query: &LogQuery) -> RecentLogs {
        recent_logs(&self.log_files, query)
    }

    fn open_logs_folder(&self) {
        self.folders.open(&self.logs_folder);
    }
}

impl<P: Ports> Application for AppFacade<P> {
    fn versioned_settings(&self) -> VersionedSettings {
        self.settings.versioned()
    }

    fn snapshot(&self, settings: &ScanSettings) -> Arc<Snapshot> {
        self.scans.snapshot(settings)
    }

    fn last_scan_trigger(&self) -> Option<ScanTrigger> {
        self.library.last_trigger()
    }

    fn next_scan_at(&self) -> Option<Timestamp> {
        self.scan_schedule.next_run()
    }

    fn is_live_scan(&self) -> bool {
        self.scan_schedule.is_live()
    }

    fn scan_page(&self, page: u32, size: HistoryPageSize) -> RunPage<ScanRecord> {
        self.scans.page(page, size)
    }

    /// Running until the copy is in the history: a copy no longer seen running is the
    /// [`Application::last_backup`] read afterwards.
    fn is_backup_running(&self) -> bool {
        self.copies.is_running()
    }

    fn backup_page(&self, page: u32, size: HistoryPageSize) -> RunPage<BackupRecord> {
        self.copies.page(page, size)
    }

    fn last_backup(&self) -> Option<BackupRecord> {
        self.copies.last()
    }

    fn next_daily_backup_at(&self) -> Option<Timestamp> {
        self.copy_schedule.next_daily_at()
    }

    fn next_game_backup_at(&self) -> Option<Timestamp> {
        self.copy_schedule.next_game_at()
    }

    fn backup_dir_exists(&self, settings: &Settings) -> bool {
        existing_copies_dir(&self.saves, settings).is_ok()
    }

    fn git_repo(&self, dir: &Path) -> GitRepo {
        self.git.detect_cached(dir)
    }

    fn is_game_running(&self) -> bool {
        self.game.is_running()
    }

    fn now(&self) -> Timestamp {
        self.clock.now()
    }

    fn export_inventory<'a>(
        &self,
        snapshot: &'a Snapshot,
        format: ExportFormat,
    ) -> Result<ExportFile<'a>, ExportWriteError> {
        self.export.export(snapshot, format)
    }
}

impl<P: Ports> TrayFacade for AppFacade<P> {
    fn game_running(&self) -> bool {
        self.game.is_running()
    }

    fn last_copy(&self) -> Option<LastCopy> {
        self.copies.last().map(|last| LastCopy {
            at: self.clock.local_date_time(last.run.started_at),
            failed: last.run.error.is_some(),
        })
    }

    fn interface_language(&self) -> Language {
        self.settings.current().language
    }

    fn backup_now(&self) -> Result<(), BackupError> {
        self.run_backup(BackupTrigger::Manual)
    }

    fn open_logs_folder(&self) {
        LogCommands::open_logs_folder(self);
    }

    fn rescan_now(&self) {
        self.rescan(&ScanSettings::of(&self.settings.current()));
    }
}
