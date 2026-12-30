//! The application facade: the use cases wired together over the outbound ports, behind the
//! inbound ports of [`crate::inbound`]. It sequences what spans several use cases (a scan, then
//! its record in the history; a copy, then its record; a change of the settings, then the
//! schedule of the scans), so that an assembly only builds the adapters and hands the facade to
//! its inbound adapters (routes, timers, icon).

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use crate::archive::ArchiveService;
use crate::backup::backup_history::BackupHistoryData;
use crate::backup::backup_scheduler::BackupScheduler;
use crate::backup::copies::BackupSnapshots;
use crate::backup::git_sync::{GitClient, GitSync};
use crate::backup::recorded_backups::RecordedBackups;
use crate::backup::restore::RestoreService;
use crate::backup::restore_error::RestoreError;
use crate::backup::trash::Trash;
use crate::backup::{BackupService, BackupTarget};
use crate::collection::collection_service::SharedCollections;
use crate::collection::collection_store::CollectionStore;
use crate::collection::copy_store::CollectionCopyStore;
use crate::collection::dated_store::DatedCollectionStore;
use crate::data::data_folder::DataFolder;
use crate::export::inventory::InventoryExport;
use crate::export::table::TableWriter;
use crate::favourites::favourite_items::refreshed;
use crate::favourites::favourites_service::FavouritesService;
use crate::favourites::favourites_store::FavouritesStore;
use crate::folder_opener::FolderOpener;
use crate::game_process::{GameProbe, GameProcess};
use crate::history::history_store::HistoryStore;
use crate::item_move::buffer::BufferService;
use crate::item_move::buffer_store::MoveBufferStore;
use crate::item_move::move_service::MoveService;
use crate::logs::log_files::LogFiles;
use crate::logs::logs_folder;
use crate::save_store::{SaveRewriter, SaveStore, SaveWriter};
use crate::saves_write_lock::SavesWriteLock;
use crate::scan::MiscItems;
use crate::scan::library::{SaveLibrary, ScanSettings};
use crate::scan::recorded_scans::RecordedScans;
use crate::scan::scan_history::ScanHistoryData;
use crate::scan::scan_scheduler::{LibraryScans, ScanScheduler};
use crate::scan::snapshot::Snapshot;
use crate::settings::log_level::LogLevelSwitch;
use crate::settings::settings_store::SettingsStore;
use crate::settings::{
    AppSettings, ConfiguredSettings, Settings, absolute, detect_saves_dir, local_path,
};
use crate::time::clock::Clock;

mod application;
mod archive_commands;
mod backup_commands;
mod buffer_commands;
mod collection_commands;
mod data_commands;
mod dated_collections;
mod favourites_commands;
mod jobs;
mod log_commands;
mod move_commands;
mod restore_commands;
mod settings_commands;
mod tray;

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
    type Histories: HistoryStore<ScanHistoryData>
        + HistoryStore<BackupHistoryData>
        + Clone
        + Send
        + Sync
        + 'static;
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
    /// The log files of the backend.
    pub log_files: P::LogFiles,
    /// The log files of the overlay.
    pub overlay_log_files: P::LogFiles,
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

/// What every use case of the facade is built over: each use case takes a clone of the parts
/// it needs, so that they all share the same settings, library, game and lock of the writes.
struct Shared<P: Ports> {
    settings: Arc<AppSettings<P::Settings>>,
    saves: P::Saves,
    clock: P::Clock,
    library: Arc<Library<P>>,
    game: Game<P>,
    /// The lock of the writes of the saves: two writes never cross, and the copies and the
    /// git commit read the saves under it.
    writes: SavesWriteLock,
}

/// The settings read from their file over the configured ones, the folder of the saves looked
/// for when none is set, and the level of the logs applied.
fn read_settings<P: Ports>(
    saves: &P::Saves,
    store: P::Settings,
    log_levels: P::LogLevels,
    setup: &Setup,
) -> Arc<AppSettings<P::Settings>> {
    Arc::new(
        AppSettings::new(setup.configured, store, || {
            detect_saves_dir(saves, setup.user_profile, setup.user_home)
        })
        .applying_log_level(log_levels),
    )
}

/// The parts shared by the use cases: the library of the saves, the game and the lock of the
/// writes, built over the settings, the save files and the clock.
fn shared_parts<P: Ports>(
    settings: Arc<AppSettings<P::Settings>>,
    saves: P::Saves,
    clock: P::Clock,
    game: P::Game,
) -> Shared<P> {
    Shared {
        library: Arc::new(SaveLibrary::new(saves.clone(), clock.clone())),
        game: Arc::new(GameProcess::new(game, clock.clone())),
        writes: SavesWriteLock::default(),
        settings,
        saves,
        clock,
    }
}

/// The collections known in memory over their files: the routes, the scans and the copies
/// see the same collections, read once from their files.
fn shared_collections(
    collections: impl CollectionStore + CollectionCopyStore + Send + Sync + 'static,
    dated_collections: impl DatedCollectionStore + Send + Sync + 'static,
) -> SharedCollections {
    let collections = Arc::new(collections);
    SharedCollections::new(
        collections.clone(),
        collections,
        Arc::new(dated_collections),
    )
}

/// The scans recorded in their history, which is read now. After each scan, the favourite
/// lists take their items as found ("where is it now"), then the collection of every mode
/// records what the scan saw; neither step stops the other.
fn recorded_scans<P: Ports>(
    shared: &Shared<P>,
    histories: P::Histories,
    (favourite_lists, favourites_writing): (Arc<P::Favourites>, Arc<Mutex<()>>),
    collections: SharedCollections,
) -> Arc<Scans<P>> {
    let clock = shared.clock.clone();
    let settings = shared.settings.clone();
    Arc::new(
        RecordedScans::new(shared.library.clone(), histories).after_each_scan(move |snapshot| {
            refresh_favourite_lists(&*favourite_lists, &favourites_writing, snapshot);
            record_collections(&collections, &clock, &settings, snapshot);
        }),
    )
}

/// The favourite lists of the mode of `snapshot`, each entry taken from the first copy of its
/// item in `snapshot`.
fn refresh_favourite_lists(store: &dyn FavouritesStore, writing: &Mutex<()>, snapshot: &Snapshot) {
    FavouritesService {
        store,
        mode: snapshot.game_mode,
        writing,
    }
    .refresh(&|lists| refreshed(lists, snapshot));
}

/// The finds of `snapshot` recorded in the collection of every mode, with the dated
/// collections when the settings ask for them.
fn record_collections<S: SettingsStore>(
    collections: &SharedCollections,
    clock: &dyn Clock,
    settings: &AppSettings<S>,
    snapshot: &Snapshot,
) {
    collections
        .service(clock, settings.current().dated_collections)
        .record_scan(snapshot);
}

/// The schedule of the scans of `scans`, following the settings and the game.
fn scan_schedule<P: Ports>(shared: &Shared<P>, scans: &Arc<Scans<P>>) -> ScanSchedule<P> {
    ScanScheduler::new(
        LibraryScans {
            scans: scans.clone(),
            settings: shared.settings.clone(),
        },
        shared.game.clone(),
        shared.clock.clone(),
    )
}

/// The git repository of the saves, whose server fingerprints are kept in the data folder.
fn git_sync<P: Ports>(shared: &Shared<P>, git: P::Git, setup: &Setup) -> Git<P> {
    Arc::new(GitSync::new(
        shared.settings.clone(),
        git,
        shared.saves.clone(),
        shared.clock.clone(),
        setup.data_dir.clone(),
        setup.git_ssh_command,
        shared.writes.clone(),
    ))
}

/// The copies of the saves recorded in their history, which is read now. Each copy is
/// committed by `git` and copies the collections too.
fn recorded_backups<P: Ports>(
    shared: &Shared<P>,
    target: P::Target,
    git: &Git<P>,
    collections: &SharedCollections,
    histories: P::Histories,
) -> Copies<P> {
    Arc::new(RecordedBackups::new(
        BackupService::new(
            shared.settings.clone(),
            shared.saves.clone(),
            target,
            git.clone(),
            shared.clock.clone(),
            shared.writes.clone(),
            collections.clone(),
        ),
        histories,
    ))
}

/// The schedule of the copies of `copies`, following the settings and the game.
fn copy_schedule<P: Ports>(shared: &Shared<P>, copies: &Copies<P>) -> CopySchedule<P> {
    BackupScheduler::new(
        shared.settings.clone(),
        copies.clone(),
        shared.game.clone(),
        shared.clock.clone(),
    )
}

/// The archiving of the characters, which writes the saves under the lock of the writes.
fn archive_service<P: Ports>(
    shared: &Shared<P>,
) -> ArchiveService<P::Saves, Game<P>, Arc<Library<P>>> {
    ArchiveService::new(
        shared.saves.clone(),
        shared.game.clone(),
        shared.library.clone(),
        shared.writes.clone(),
    )
}

/// The restore of the backups, which sets aside in the data folder the characters it replaces.
fn restore_service<P: Ports>(
    shared: &Shared<P>,
    setup: &Setup,
) -> RestoreService<P::Saves, Game<P>, P::Clock, Arc<Library<P>>> {
    RestoreService::new(
        shared.saves.clone(),
        shared.game.clone(),
        shared.clock.clone(),
        shared.library.clone(),
        shared.writes.clone(),
        setup.data_dir.clone(),
    )
}

/// The move of the items between the saves.
fn move_service<P: Ports>(
    shared: &Shared<P>,
) -> MoveService<P::Saves, Game<P>, P::Saves, Arc<Library<P>>> {
    MoveService::new(
        shared.saves.clone(),
        shared.game.clone(),
        shared.saves.clone(),
        shared.library.clone(),
    )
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
    overlay_log_files: P::LogFiles,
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
        let settings = read_settings::<P>(
            &adapters.saves,
            adapters.settings,
            adapters.log_levels,
            setup,
        );
        let shared = shared_parts::<P>(settings, adapters.saves, adapters.clock, adapters.game);
        let favourite_lists = Arc::new(adapters.favourites);
        let favourites_writing = Arc::new(Mutex::new(()));
        let collections = shared_collections(adapters.collections, adapters.dated_collections);
        let scans = recorded_scans(
            &shared,
            adapters.histories.clone(),
            (favourite_lists.clone(), favourites_writing.clone()),
            collections.clone(),
        );
        let scan_schedule = scan_schedule(&shared, &scans);
        let git = git_sync(&shared, adapters.git, setup);
        let copies = recorded_backups(
            &shared,
            adapters.backup_target,
            &git,
            &collections,
            adapters.histories,
        );
        let copy_schedule = copy_schedule(&shared, &copies);
        let archive = archive_service(&shared);
        let restore = restore_service(&shared, setup);
        let moves = move_service(&shared);
        let Shared {
            settings,
            saves,
            clock,
            library,
            game,
            writes,
        } = shared;
        AppFacade {
            backups: BackupSnapshots::new(saves.clone(), clock.clone()),
            archive,
            restore,
            moves,
            export: InventoryExport::new(adapters.csv, adapters.xlsx, clock.clone()),
            scans,
            scan_schedule,
            copies,
            copy_schedule,
            git,
            move_buffer: adapters.move_buffer,
            favourite_lists,
            favourites_writing,
            collections,
            data: adapters.data,
            importing: AtomicBool::new(false),
            log_files: adapters.log_files,
            overlay_log_files: adapters.overlay_log_files,
            folders: adapters.folders,
            trash: adapters.trash,
            logs_folder: logs_folder(&setup.data_dir),
            data_dir: setup.data_dir.clone(),
            settings,
            library,
            game,
            clock,
            saves,
            writes,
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

    /// The snapshot of the saves of `settings`, in whose keys the API names the items.
    fn snapshot_of(&self, settings: &Settings) -> Arc<Snapshot> {
        self.scans.snapshot(&ScanSettings::of(settings))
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
