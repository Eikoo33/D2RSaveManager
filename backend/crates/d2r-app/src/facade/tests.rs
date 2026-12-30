use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use d2r_core::game_mode::GameMode;
use d2r_game_data::game_kind::GameKind;
use d2r_save::character::read_d2s;
use d2r_save::graft::{ListKind, remove_item};
use d2r_save::stash::read_d2i;

use super::{Adapters, AppFacade, Ports, Setup};
use crate::backup::BackupTrigger;
use crate::backup::git_sync::{GitCall, GitCallError, GitClient, GitOutput};
use crate::collection::mode_collection::{Collection, Recording, Sighting};
use crate::game_process::GameProbe;
use crate::inbound::{Application, SettingsCommands};
use crate::save_store::SaveStore;
use crate::scan::item_key::ItemKey;
use crate::scan::library::{ScanSettings, ScanTrigger};
use crate::settings::{ConfiguredSettings, SettingsUpdate};
use crate::testing::backup_target::FakeBackupTarget;
use crate::testing::clock::FakeClock;
use crate::testing::collection_store::FakeCollectionStore;
use crate::testing::data_folder::FakeDataFolder;
use crate::testing::dated_collection_store::FakeDatedCollectionStore;
use crate::testing::disk::FakeDisk;
use crate::testing::favourites_store::FakeFavouritesStore;
use crate::testing::folder_opener::FakeFolderOpener;
use crate::testing::history_store::FakeHistoryStore;
use crate::testing::log_files::FakeLogFiles;
use crate::testing::log_levels::FakeLogLevels;
use crate::testing::move_buffer_store::FakeMoveBufferStore;
use crate::testing::settings_store::FakeSettingsStore;
use crate::testing::table_writer::FakeTableWriter;
use crate::testing::trash::FakeTrash;
use crate::time::timestamp::Timestamp;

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

/// 2026-06-15 10:00 UTC.
const T0: i64 = 1_781_517_600_000;
const SECOND: i64 = 1000;
const MINUTE: i64 = 60 * SECOND;
const SAVES: &str = "C:\\D2R\\saves";
const COPIES: &str = "C:\\D2R\\copies";
const LYDIA: &[u8] = include_bytes!("../../../../testdata/saves/Lydia.d2s");
const EIKAR: &[u8] = include_bytes!("../../../../testdata/saves/Eikar.d2s");
const STASH: &[u8] = include_bytes!("../../../../testdata/saves/ModernSharedStashSoftCoreV2.d2i");
const EXPANSION_HC: &[u8] = include_bytes!("../../../../testdata/saves/TestExpensionHC.d2s");
const SHARED_EXPANSION_HC: &[u8] =
    include_bytes!("../../../../testdata/saves/SharedStashHardCoreV2.d2i");

/// The game, running or not as the test says; its clones share it.
#[derive(Clone, Default)]
struct FakeGame(Arc<AtomicBool>);

impl FakeGame {
    fn set_running(&self, running: bool) {
        self.0.store(running, Ordering::SeqCst);
    }
}

impl GameProbe for FakeGame {
    fn is_running(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// What a fake git repository does during its next `git add`.
type DuringAdd = Arc<Mutex<Option<Box<dyn FnOnce() + Send>>>>;

/// git, missing, unless [`FakeGit::repository`] makes it a repository; its clones share it.
#[derive(Clone, Default)]
struct FakeGit(Option<DuringAdd>);

impl FakeGit {
    /// A repository where every command succeeds without output (nothing to commit, a
    /// push), that runs `action` during its next `git add`.
    fn repository(action: impl FnOnce() + Send + 'static) -> Self {
        let action: Box<dyn FnOnce() + Send> = Box::new(action);
        FakeGit(Some(Arc::new(Mutex::new(Some(action)))))
    }
}

impl GitClient for FakeGit {
    fn run(&self, call: &GitCall) -> Result<GitOutput, GitCallError> {
        let Some(during_add) = &self.0 else {
            return Err(GitCallError::NotStarted {
                reason: "not found".to_owned(),
            });
        };
        if call.args.first().is_some_and(|command| command == "add") {
            let action = during_add.lock().expect("git").take();
            if let Some(action) = action {
                action();
            }
        }
        Ok(GitOutput {
            code: 0,
            output: String::new(),
        })
    }
}

/// The fakes of the ports.
struct FakePorts;

impl Ports for FakePorts {
    type Saves = FakeDisk;
    type Clock = FakeClock;
    type Histories = FakeHistoryStore;
    type Settings = FakeSettingsStore;
    type Game = FakeGame;
    type Target = FakeBackupTarget;
    type Git = FakeGit;
    type Csv = FakeTableWriter;
    type Xlsx = FakeTableWriter;
    type MoveBuffer = FakeMoveBufferStore;
    type Favourites = FakeFavouritesStore;
    type Collections = FakeCollectionStore;
    type DatedCollections = FakeDatedCollectionStore;
    type Data = FakeDataFolder;
    type LogLevels = FakeLogLevels;
    type LogFiles = FakeLogFiles;
    type Folders = Arc<FakeFolderOpener>;
    type Trash = Arc<FakeTrash>;
}

type Facade = AppFacade<FakePorts>;

/// The saves in an empty folder [`SAVES`], a scan every 10
/// minutes, no live check, no copy; the clock stays at [`T0`] until the test sets it.
struct Fixture {
    configured: ConfiguredSettings,
    user_profile: Option<PathBuf>,
    disk: FakeDisk,
    clock: FakeClock,
    histories: FakeHistoryStore,
    game: FakeGame,
    target: FakeBackupTarget,
    buffer: FakeMoveBufferStore,
    favourites: FakeFavouritesStore,
    collections: FakeCollectionStore,
    dated_collections: FakeDatedCollectionStore,
    data: FakeDataFolder,
    settings: FakeSettingsStore,
    git: FakeGit,
    log_levels: FakeLogLevels,
    log_files: FakeLogFiles,
    overlay_log_files: FakeLogFiles,
    folders: Arc<FakeFolderOpener>,
    trash: Arc<FakeTrash>,
}

impl Fixture {
    fn new() -> Self {
        Fixture {
            configured: ConfiguredSettings {
                saves_dir: SAVES.to_owned(),
                scan_interval_minutes: 10,
                live_scan_seconds: 0,
                ..ConfiguredSettings::default()
            },
            user_profile: None,
            disk: FakeDisk::default().with_folder(SAVES),
            clock: FakeClock::new(T0, 0),
            histories: FakeHistoryStore::default(),
            game: FakeGame::default(),
            target: FakeBackupTarget::default(),
            buffer: FakeMoveBufferStore::default(),
            favourites: FakeFavouritesStore::default(),
            collections: FakeCollectionStore::default(),
            dated_collections: FakeDatedCollectionStore::default(),
            data: FakeDataFolder::default(),
            settings: FakeSettingsStore::empty(),
            git: FakeGit::default(),
            log_levels: FakeLogLevels::default(),
            log_files: FakeLogFiles::default(),
            overlay_log_files: FakeLogFiles::default(),
            folders: Arc::default(),
            trash: Arc::default(),
        }
    }

    /// Copies enabled into [`COPIES`], at startup if `on_startup`.
    fn with_copies(mut self, on_startup: bool) -> Self {
        self.configured.backup_enabled = true;
        self.configured.backup_dir = COPIES.to_owned();
        self.configured.backup_on_startup = on_startup;
        self
    }

    fn facade(&self) -> Facade {
        AppFacade::new(
            Adapters {
                saves: self.disk.clone(),
                clock: self.clock.clone(),
                histories: self.histories.clone(),
                settings: self.settings.clone(),
                game: self.game.clone(),
                backup_target: self.target.clone(),
                git: self.git.clone(),
                csv: FakeTableWriter::returning(b"csv"),
                xlsx: FakeTableWriter::returning(b"xlsx"),
                move_buffer: self.buffer.clone(),
                favourites: self.favourites.clone(),
                collections: self.collections.clone(),
                dated_collections: self.dated_collections.clone(),
                data: self.data.clone(),
                log_levels: self.log_levels.clone(),
                log_files: self.log_files.clone(),
                overlay_log_files: self.overlay_log_files.clone(),
                folders: self.folders.clone(),
                trash: self.trash.clone(),
            },
            &Setup {
                configured: &self.configured,
                user_profile: self.user_profile.as_deref(),
                user_home: Path::new("C:\\Users\\Home"),
                data_dir: PathBuf::from("C:\\data"),
                git_ssh_command: false,
            },
        )
    }

    /// Triggers of the scans written to the store of the histories, the oldest first.
    fn written_scans(&self) -> Vec<ScanTrigger> {
        self.histories
            .scans()
            .map_or_else(Vec::new, |h| h.runs.iter().map(|r| r.trigger).collect())
    }

    /// Triggers of the copies written to the store of the histories, the oldest first.
    fn written_copies(&self) -> Vec<BackupTrigger> {
        self.histories
            .backups()
            .map_or_else(Vec::new, |h| h.runs.iter().map(|r| r.run.trigger).collect())
    }
}

/// The scan settings of `facade`.
fn scan_settings(facade: &Facade) -> ScanSettings {
    ScanSettings::of(&facade.settings())
}

fn at(millis: i64) -> Option<Timestamp> {
    Some(Timestamp::from_millis(millis))
}

/// The key of the item `number` of the save `bytes`, whose game identifier no other item
/// holds.
fn game_key(bytes: &[u8], number: usize) -> ItemKey {
    ItemKey::Game(read_d2s(bytes).unwrap().items[number].identifier.unwrap())
}

/// The short staff of the shared stash of the Expansion, hardcore.
fn expansion_staff() -> ItemKey {
    ItemKey::Game(
        read_d2i(SHARED_EXPANSION_HC)[0].items[0]
            .identifier
            .unwrap(),
    )
}

/// The first item of Lydia (Venom Grip), at the root of the saves folder.
fn venom_grip() -> ItemKey {
    game_key(LYDIA, 0)
}

/// A key that names no item of the saves.
fn unknown_item() -> ItemKey {
    ItemKey::Game(0x0bad_cafe)
}

/// A fixture whose saves folder holds Lydia, the items named in `item_language`.
fn with_lydia(item_language: &str) -> Fixture {
    let mut fixture = Fixture::new();
    fixture.disk = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\Lydia.d2s", LYDIA);
    fixture.configured.language = "en".to_owned();
    fixture.configured.item_language = item_language.to_owned();
    fixture
}

/// Lydia's save without her item `number`: the items after it take the number before.
fn lydia_without(number: usize) -> Vec<u8> {
    let item = read_d2s(LYDIA).unwrap().items[number].byte_range.clone();
    remove_item(LYDIA, ListKind::Character, item).unwrap()
}

/// Chooses the mode of kind `game_kind`, hardcore or not, in the settings of `facade`.
fn choose_mode(facade: &Facade, game_kind: GameKind, hardcore: bool) {
    facade
        .update_settings(&SettingsUpdate {
            game_kind: Some(game_kind),
            hardcore: Some(hardcore),
            ..SettingsUpdate::default()
        })
        .unwrap();
}

/// Content of the save `name` of the saves folder.
fn save(disk: &FakeDisk, name: &str) -> Vec<u8> {
    SaveStore::read(disk, &Path::new(SAVES).join(name)).unwrap()
}

/// Lydia's Tome of Town Portal, item 33 of her inventory: a miscellaneous item.
fn lydia_tome() -> ItemKey {
    game_key(LYDIA, 33)
}

/// Saves holding Lydia; backups of Reign of the Warlock, softcore, in [`COPIES`]: the 15th
/// holding Lydia, the 16th Lydia and the archived Eikar; a folder that is not dated, a backup of
/// the 16th without a mode and one of the 17th of the Expansion, hardcore.
fn with_backups() -> Fixture {
    let mut fixture = with_lydia("en").with_copies(false);
    fixture.disk = fixture
        .disk
        .clone()
        .with_folder(COPIES)
        .with_folder("C:\\D2R\\copies\\20261215-ROTW")
        .with_file("C:\\D2R\\copies\\20261215-ROTW\\Lydia.d2s", LYDIA)
        .with_folder("C:\\D2R\\copies\\20261216-ROTW")
        .with_file("C:\\D2R\\copies\\20261216-ROTW\\Lydia.d2s", LYDIA)
        .with_folder("C:\\D2R\\copies\\20261216-ROTW\\Mules")
        .with_file("C:\\D2R\\copies\\20261216-ROTW\\Mules\\Eikar.d2s", EIKAR)
        .with_folder("C:\\D2R\\copies\\notes")
        // a backup of before the modes, and one of another mode
        .with_folder("C:\\D2R\\copies\\20261216")
        .with_file("C:\\D2R\\copies\\20261216\\Lydia.d2s", LYDIA)
        .with_folder("C:\\D2R\\copies\\20261217-EXPANSION-HC")
        .with_file(
            "C:\\D2R\\copies\\20261217-EXPANSION-HC\\Old.d2s",
            EXPANSION_HC,
        );
    fixture
}

/// A collection started at `millis` with the first `found` runes found, as novelties.
fn runes_found(millis: i64, found: usize) -> Collection {
    let mut collection = Collection::start(Timestamp::from_millis(millis));
    for rune in 1..=found {
        collection.record(
            Sighting::scan(format!("rune:r{rune:02}"), Timestamp::from_millis(millis)),
            Recording::AfterStart,
        );
    }
    collection
}

/// [`with_backups`], the collection of Reign of the Warlock, softcore, started with 5 runes
/// found; the backup of the 16th holds a copy of it with 3 runes found, that of the 15th an
/// unreadable copy, that of the Expansion, hardcore, a copy of its own.
fn with_collection_copies() -> Fixture {
    let mut fixture = with_backups();
    fixture.collections = FakeCollectionStore::default()
        .with_collection(GameMode::default(), runes_found(1, 5))
        .with_copy(
            "C:\\D2R\\copies\\20261216-ROTW\\collection.json",
            runes_found(2, 3),
        )
        .unreadable_copy(
            "C:\\D2R\\copies\\20261215-ROTW\\collection.json",
            "bad json",
        )
        .with_copy(
            "C:\\D2R\\copies\\20261217-EXPANSION-HC\\collection.json",
            runes_found(3, 1),
        );
    fixture
}

/// A zip of an export holding `entries` after its manifest.
fn zip(entries: &[(&str, &str)]) -> Vec<u8> {
    let manifest = FakeDataFolder::manifest_of("1.6.0", Timestamp::from_millis(T0));
    let mut all = vec![("manifest.json", manifest.as_str())];
    all.extend_from_slice(entries);
    FakeDataFolder::zip_of(&all)
}
