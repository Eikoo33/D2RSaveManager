//! Walk of the save folder: the root, then its archive folders,
//! each character and shared stash scanned, gathered in an immutable snapshot.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use d2r_core::game_mode::{GameMode, is_classic};
use d2r_core::save_files::{base_name, extension};
use d2r_core::search::spell_ligatures;
use d2r_core::translations::text;
use d2r_save::character::Character;
use d2r_save::error::ReadError;
use d2r_save::stash::StashTab;

use crate::save_files::{eq_ignore_case, file_name, is_archive_folder};
use crate::save_store::{FileMetadata, SaveError, SaveStore, SaveStoreError};
use crate::scan::auras_dto::AuraOption;
use crate::scan::cached_read::Reader;
use crate::scan::character_scan::{listed_files, scan_character};
use crate::scan::item_id::OwnerId;
use crate::scan::item_identities::ItemIdentities;
use crate::scan::item_keys::ItemKeys;
use crate::scan::items_dto::ItemRecord;
use crate::scan::library::ScanSettings;
use crate::scan::mode_entries::ModeEntries;
use crate::scan::numbered_items::{NumberedItem, character_items, stash_items};
use crate::scan::parse_cache::{ReadFile, SaveCache};
use crate::scan::quests_dto::QuestAct;
use crate::scan::saves_dto::{
    CarryConflict, CharacterExperience, CharacterInfo, FolderInfo, MercenaryInfo, OccupiedCells,
    StashInfo,
};
use crate::scan::search_index::IndexedItem;
use crate::scan::skills_dto::SkillTrees;
use crate::scan::stash_scan::{StashChronicle, scan_stash};
use crate::scan::statistics_dto::{CharacterStats, MercenaryStats};
use crate::scan::{Languages, MiscItems, ScanView};
use crate::time::clock::Clock;
use crate::time::millis;
use crate::time::timestamp::Timestamp;

/// What a scan of the save folder found; never changed once built.
#[derive(Debug, PartialEq)]
pub struct Snapshot {
    /// End of the scan (its start if the root is absent).
    pub scanned_at: Timestamp,
    /// Fingerprint of the save files: changes when one is added, modified, moved or deleted.
    pub fingerprint: i64,
    /// The save folder.
    pub root: PathBuf,
    /// Languages of the scan.
    pub languages: Languages,
    /// Whether the miscellaneous items are hidden or listed.
    pub misc_items: MiscItems,
    /// The mode shown: the one of the settings of the scan, even when no save of it exists.
    /// The characters, the shared stashes and everything drawn from them are those of this
    /// mode, plus the characters whose mode is unknown (their file could not be read).
    pub game_mode: GameMode,
    /// The modes of all the saves found, every folder included, in the order of
    /// [`GameMode::ALL`].
    pub game_modes: Vec<GameMode>,
    /// The save folder exists.
    pub root_exists: bool,
    /// The root, then the archive folders.
    pub folders: Vec<FolderInfo>,
    /// The characters, folder by folder.
    pub characters: Vec<CharacterInfo>,
    /// The shared stashes, folder by folder.
    pub stashes: Vec<StashInfo>,
    /// The Chronicle of each shared stash that has one (Reign of the Warlock), in the order of
    /// [`Snapshot::stashes`].
    pub chronicles: Vec<StashChronicle>,
    /// The listed items of all the owners, owner by owner, with their searched text.
    pub items: Vec<IndexedItem>,
    /// Cells of the grids taken by the hidden items of each character and shared stash, by its
    /// identifier.
    pub hidden_cells: HashMap<String, Vec<OccupiedCells>>,
    /// The hidden items of each character (grids and equipment) and shared stash (normal tabs),
    /// served for its layouts only, by its identifier.
    pub hidden_items: HashMap<String, Vec<ItemRecord>>,
    /// Limited uniques held more than once in the inventory of each character, by its
    /// identifier.
    pub inventory_carry_conflicts: HashMap<String, Vec<CarryConflict>>,
    /// Experience of each character whose save could be read, by its identifier.
    pub experiences: HashMap<String, CharacterExperience>,
    /// Statistics of each character, by its identifier.
    pub stats: HashMap<String, CharacterStats>,
    /// Statistics of the mercenary of each character that has a known one, by the identifier
    /// of the character.
    pub mercenary_stats: HashMap<String, MercenaryStats>,
    /// The mercenary of each character that has a known one, by the identifier of the
    /// character.
    pub mercenaries: HashMap<String, MercenaryInfo>,
    /// Quests and waypoints of each character, by its identifier.
    pub quests: HashMap<String, Vec<QuestAct>>,
    /// Skill trees of each character, by its identifier.
    pub skills: HashMap<String, SkillTrees>,
    /// The auras that act on each character or on its mercenary, by its identifier.
    pub auras: HashMap<String, Vec<AuraOption>>,
    /// Each character as read from its file, by its identifier: what computes its values again
    /// for another choice of auras. The memory is shared with the cache of the scan.
    pub read_characters: HashMap<String, Arc<ReadFile<Result<Character, ReadError>>>>,
    /// Signature of each character and shared stash, in the order of the walk, whatever its
    /// mode.
    pub signatures: Vec<Signature>,
    /// The keys of the items of the scan, and the item each one names.
    pub item_keys: ItemKeys,
    /// What the scan saw of each mode not shown, for its collection, in the order of
    /// [`GameMode::ALL`]: the entries of the catalogue its saves hold and the Chronicles of its
    /// shared stashes, taken from the saves without describing their items.
    pub other_modes: Vec<ModeEntries>,
    /// The identities of the complete items of the mode shown, for its dated collection.
    pub identities: ItemIdentities,
}

impl Snapshot {
    /// The identities of the complete items the scan saw in `mode`, shown or not; none for a
    /// mode the snapshot does not hold.
    pub fn identities_of(&self, mode: GameMode) -> Option<&ItemIdentities> {
        if mode == self.game_mode {
            return Some(&self.identities);
        }
        self.other_modes
            .iter()
            .find(|other| other.game_mode == mode)
            .map(|other| &other.identities)
    }

    /// The folder `name` (regardless of case, as on Windows) holds no character listed in the
    /// mode shown, but saves of other modes.
    pub fn holds_only_other_modes(&self, name: &str) -> bool {
        self.folders.iter().any(|folder| {
            eq_ignore_case(&folder.name, name)
                && folder.character_count == 0
                && folder.holds_other_modes
        })
    }
}

/// What changes when the save of an owner (character or shared stash) changes: compared from
/// one scan to the next by the history of the scans.
#[derive(Clone, Debug, PartialEq)]
pub struct Signature {
    /// Identifier of the character or of the stash.
    pub owner_id: String,
    /// Date and size of the save and, for a character, the names of its files.
    pub value: String,
}

/// Scans the save folder of `settings` through `store`: the root, then its archive folders
/// sorted by lower case name; in each folder, its `.d2s` (characters) and `.d2i` (shared
/// stashes) regular files, sorted by path, in the languages and with the miscellaneous items of
/// `settings`. Every save is read; the Classic characters and the shared stashes of the
/// archive folders are ignored (logged once while they lie there), and only the saves of the
/// mode shown (and the characters of unknown mode) are scanned; the saves of the other modes
/// only give the entries of the collection catalogue they hold and their Chronicles
/// ([`Snapshot::other_modes`]), their items not described. Only the saves missing from
/// `cache`, or changed since, are read; the files not seen are forgotten from it.
pub fn scan_saves(
    store: &dyn SaveStore,
    clock: &dyn Clock,
    settings: &ScanSettings,
    cache: &mut SaveCache,
) -> Snapshot {
    scan_saves_and_characters(store, clock, settings, cache).0
}

/// [`scan_saves`], with the folder and the name of every character found, whatever its mode,
/// in the order of the walk.
pub(crate) fn scan_saves_and_characters(
    store: &dyn SaveStore,
    clock: &dyn Clock,
    settings: &ScanSettings,
    cache: &mut SaveCache,
) -> (Snapshot, Vec<OwnerId>) {
    let root = settings.saves_dir.as_path();
    let ScanSettings {
        languages,
        misc_items,
        game_mode,
        ..
    } = *settings;
    let start = clock.now();
    let mut walk = Walk {
        store,
        reader: Reader {
            store,
            clock,
            cold: false,
        },
        cache,
        languages,
        misc_items,
        snapshot: Snapshot {
            scanned_at: start,
            fingerprint: 0,
            root: root.to_path_buf(),
            languages,
            misc_items,
            game_mode,
            game_modes: Vec::new(),
            root_exists: false,
            folders: Vec::new(),
            characters: Vec::new(),
            stashes: Vec::new(),
            chronicles: Vec::new(),
            items: Vec::new(),
            hidden_cells: HashMap::new(),
            hidden_items: HashMap::new(),
            inventory_carry_conflicts: HashMap::new(),
            experiences: HashMap::new(),
            stats: HashMap::new(),
            mercenary_stats: HashMap::new(),
            mercenaries: HashMap::new(),
            quests: HashMap::new(),
            skills: HashMap::new(),
            auras: HashMap::new(),
            read_characters: HashMap::new(),
            signatures: Vec::new(),
            item_keys: ItemKeys::default(),
            other_modes: Vec::new(),
            identities: ItemIdentities::default(),
        },
    };
    let mut other_modes: Vec<ModeEntries> = GameMode::ALL
        .into_iter()
        .filter(|mode| *mode != game_mode)
        .map(ModeEntries::new)
        .collect();
    if !store.is_directory(root) {
        for other in &mut other_modes {
            other.every_save_read = false;
        }
        walk.snapshot.other_modes = other_modes;
        return (walk.snapshot, Vec::new());
    }
    walk.snapshot.root_exists = true;
    walk.snapshot.fingerprint = root_fingerprint(settings);
    let dirs = folders(store, root);
    walk.reader.cold = walk.cache.begin_scan();
    // every save is read before any is scanned: the key of an item depends on the items of
    // all the saves
    let read: Vec<ReadFolder> = dirs
        .iter()
        .filter_map(|dir| {
            let folder = if dir == root {
                String::new()
            } else {
                file_name(dir)
            };
            walk.read_folder(dir, folder)
        })
        .collect();
    walk.cache.end_scan();
    let keys = ItemKeys::of(&identifiers(&read));
    walk.snapshot.game_modes = GameMode::in_order(
        read.iter()
            .flat_map(|folder| &folder.saves)
            .filter_map(ReadSave::mode),
    );
    walk.snapshot.folders = read
        .iter()
        .map(|folder| folder.info(game_mode, languages))
        .collect();
    for folder in &read {
        for save in &folder.saves {
            walk.snapshot.signatures.push(save.signature(folder));
            match save.mode() {
                Some(mode) if mode != game_mode => {
                    let entries = other_modes
                        .iter_mut()
                        .find(|other| other.game_mode == mode)
                        .expect("every mode not shown has its entries");
                    walk.see(save, entries);
                }
                mode => {
                    // a character of unknown mode may be of any mode: none is read whole
                    if mode.is_none() {
                        for other in &mut other_modes {
                            other.every_save_read = false;
                        }
                    }
                    walk.scan(save, folder, &keys);
                }
            }
        }
    }
    let mut snapshot = walk.snapshot;
    snapshot.item_keys = keys;
    snapshot.other_modes = other_modes;
    snapshot.scanned_at = clock.now();
    tracing::debug!(
        "Analysis of {} in {} ms: {} characters, {} items",
        root.display(),
        millis::of(snapshot.scanned_at.saturating_duration_since(start)),
        snapshot.characters.len(),
        snapshot.items.len()
    );
    let characters = read
        .iter()
        .flat_map(|folder| folder.saves.iter().map(move |save| (folder, save)))
        .filter(|(_, save)| matches!(save.content, SaveContent::Character(_)))
        .map(|(folder, save)| OwnerId {
            folder: folder.name.clone(),
            name: base_name(&file_name(&save.file)).to_owned(),
        })
        .collect();
    (snapshot, characters)
}

/// A scan in progress: what it reads with, and the snapshot it fills.
struct Walk<'a> {
    store: &'a dyn SaveStore,
    reader: Reader<'a>,
    cache: &'a mut SaveCache,
    languages: Languages,
    misc_items: MiscItems,
    snapshot: Snapshot,
}

/// The saves of a folder, read.
struct ReadFolder {
    /// Name of the folder, empty for the root.
    name: String,
    /// All the files of the folder, sorted.
    files: Vec<PathBuf>,
    /// Its saves, in the order of their files.
    saves: Vec<ReadSave>,
}

impl ReadFolder {
    /// What the folder is in the mode `shown`, labelled in the interface language of
    /// `languages`: the characters listed are those of the mode shown and those of unknown
    /// mode.
    fn info(&self, shown: GameMode, languages: Languages) -> FolderInfo {
        let label = if self.name.is_empty() {
            text(languages.ui, "folder.activeCharacters").to_owned()
        } else {
            self.name.clone()
        };
        FolderInfo {
            active: self.name.is_empty(),
            name: self.name.clone(),
            label,
            character_count: self
                .saves
                .iter()
                .filter(|save| matches!(save.content, SaveContent::Character(_)))
                .filter(|save| save.mode().is_none_or(|mode| mode == shown))
                .count(),
            holds_other_modes: self
                .saves
                .iter()
                .any(|save| save.mode().is_some_and(|mode| mode != shown)),
        }
    }
}

/// A save file and what was read from it.
struct ReadSave {
    file: PathBuf,
    metadata: FileMetadata,
    content: SaveContent,
}

impl ReadSave {
    /// Mode of the save: of a character, from its game version and its hardcore flag, none if
    /// its file could not be read; of a shared stash, from its file name.
    fn mode(&self) -> Option<GameMode> {
        match &self.content {
            SaveContent::Character(read) => {
                let character = read.as_ref().ok()?.analysis.as_ref().ok()?;
                GameMode::of_character(character.game_version, character.hardcore)
            }
            SaveContent::Stash(_) => Some(GameMode::of_shared_stash(&file_name(&self.file))),
        }
    }

    /// Signature of the save, of the folder `folder`: date and size of its file and, for a
    /// character, the names of its files.
    fn signature(&self, folder: &ReadFolder) -> Signature {
        let name = file_name(&self.file);
        let modified = self.metadata.modified.as_millis();
        let size = self.metadata.size;
        let (owner, value) = match self.content {
            SaveContent::Character(_) => (
                base_name(&name).to_owned(),
                format!(
                    "{modified}:{size}:{}",
                    listed_files(&self.file, &folder.files).join("|")
                ),
            ),
            SaveContent::Stash(_) => (name, format!("{modified}:{size}")),
        };
        Signature {
            owner_id: format!("{}/{owner}", folder.name),
            value,
        }
    }
}

/// What was read from a save file, or why it could not be.
enum SaveContent {
    /// A character (`.d2s`).
    Character(Result<Arc<ReadFile<Result<Character, ReadError>>>, SaveStoreError>),
    /// A shared stash (`.d2i`).
    Stash(Result<Arc<ReadFile<Vec<StashTab>>>, SaveStoreError>),
}

/// The owners of the saves of `folders` whose items could be read, each with the game
/// identifiers of its items in the order of their numbers.
fn identifiers(folders: &[ReadFolder]) -> Vec<(OwnerId, Vec<Option<u32>>)> {
    let owner = |folder: &ReadFolder, name: &str| OwnerId {
        folder: folder.name.clone(),
        name: name.to_owned(),
    };
    let identifiers =
        |items: Vec<NumberedItem<'_>>| items.iter().map(|item| item.item.identifier).collect();
    folders
        .iter()
        .flat_map(|folder| folder.saves.iter().map(move |save| (folder, save)))
        .filter_map(|(folder, save)| {
            let name = file_name(&save.file);
            match &save.content {
                SaveContent::Character(Ok(read)) => {
                    let character = read.analysis.as_ref().ok()?;
                    Some((
                        owner(folder, base_name(&name)),
                        identifiers(character_items(character)),
                    ))
                }
                SaveContent::Stash(Ok(read)) => Some((
                    owner(folder, &name),
                    identifiers(stash_items(&read.analysis)),
                )),
                SaveContent::Character(Err(_)) | SaveContent::Stash(Err(_)) => None,
            }
        })
        .collect()
}

impl Walk<'_> {
    /// Reads the saves of the folder `dir`, named `folder` (empty for the root); an unlistable
    /// folder is logged and left out.
    fn read_folder(&mut self, dir: &Path, folder: String) -> Option<ReadFolder> {
        let mut files = match self.store.list(dir) {
            Ok(files) => files,
            Err(error) => {
                warn_unlistable(&error);
                return None;
            }
        };
        files.sort();
        let mut saves = Vec::new();
        for file in &files {
            let Some(kind) = save_kind(file) else {
                continue;
            };
            // an entry without metadata or which is not a regular file (a folder named like a
            // save) is not a save
            let Ok(metadata) = self.store.metadata(file) else {
                continue;
            };
            if !self.store.is_regular_file(file) {
                continue;
            }
            self.snapshot.fingerprint =
                add_to_fingerprint(self.snapshot.fingerprint, file, metadata);
            // the game only keeps shared stashes in the saves folder
            if kind == SaveKind::Stash && !folder.is_empty() {
                if self.cache.newly_ignored(file) {
                    tracing::warn!(
                        "Shared stash ignored in the archive folder {folder}: {} (the game only \
                         keeps shared stashes in the saves folder)",
                        file_name(file)
                    );
                }
                continue;
            }
            let content = if kind == SaveKind::Character {
                let what = format!(
                    "Character {}{}",
                    folder_prefix(&folder),
                    base_name(&file_name(file))
                );
                let read = self
                    .reader
                    .read(&mut self.cache.characters, file, metadata, &what);
                // the application does not support Classic
                if is_classic_read(&read) {
                    if self.cache.newly_ignored(file) {
                        tracing::warn!(
                            "Classic character ignored in {}: {} (Classic is not supported)",
                            folder_name(&folder),
                            file_name(file)
                        );
                    }
                    continue;
                }
                SaveContent::Character(read)
            } else {
                let what = format!("Shared stash {}{}", folder_prefix(&folder), file_name(file));
                SaveContent::Stash(
                    self.reader
                        .read(&mut self.cache.stashes, file, metadata, &what),
                )
            };
            saves.push(ReadSave {
                file: file.clone(),
                metadata,
                content,
            });
        }
        Some(ReadFolder {
            name: folder,
            files,
            saves,
        })
    }

    /// Scans `save` of `folder`, its items named by `keys`, and keeps the identities of its
    /// items.
    fn scan(&mut self, save: &ReadSave, folder: &ReadFolder, keys: &ItemKeys) {
        let view = ScanView {
            languages: self.languages,
            misc_items: self.misc_items,
            keys,
        };
        let kind = self.snapshot.game_mode.game_kind;
        let identities = &mut self.snapshot.identities;
        match &save.content {
            SaveContent::Character(analysis) => {
                if let Ok(read) = analysis
                    && let Ok(character) = &read.analysis
                {
                    identities.add_character(character, &read.bytes, kind, self.misc_items);
                }
                self.character(save, analysis, folder, view);
            }
            SaveContent::Stash(analysis) => {
                if let Ok(read) = analysis {
                    identities.add_stash(&read.analysis, &read.bytes, kind, self.misc_items);
                }
                self.stash(save, analysis, view);
            }
        }
    }

    /// Adds to `entries` what the collection of their mode, not shown, takes from `save`: the
    /// entries of the catalogue its items hold and, for a shared stash, its Chronicle, without
    /// describing the items.
    fn see(&self, save: &ReadSave, entries: &mut ModeEntries) {
        match &save.content {
            SaveContent::Character(read) => {
                let (character, bytes) = read
                    .as_ref()
                    .ok()
                    .and_then(|read| {
                        let character = read.analysis.as_ref().ok();
                        character.map(|character| (character, read.bytes.as_slice()))
                    })
                    .expect("a character of a known mode was read");
                entries.add_character(character, bytes, self.misc_items);
            }
            SaveContent::Stash(read) => entries.add_stash(
                &format!("/{}", file_name(&save.file)),
                read.as_deref()
                    .ok()
                    .map(|read| (read.analysis.as_slice(), read.bytes.as_slice())),
                self.misc_items,
            ),
        }
    }

    /// Scans the character saved in `save`, read as `analysis`, among the files of `folder`.
    fn character(
        &mut self,
        save: &ReadSave,
        analysis: &Result<Arc<ReadFile<Result<Character, ReadError>>>, SaveStoreError>,
        folder: &ReadFolder,
        view: ScanView<'_>,
    ) {
        let metadata = save.metadata;
        let read = match analysis {
            Ok(read) => read
                .analysis
                .as_ref()
                .map(|character| (character, read.bytes.as_slice()))
                .map_err(|error| SaveError::Format(error.clone())),
            Err(error) => Err(SaveError::Store(error.clone())),
        };
        let detail = scan_character(
            read,
            &save.file,
            metadata,
            &folder.name,
            &folder.files,
            view,
        );
        let snapshot = &mut self.snapshot;
        snapshot
            .items
            .extend(detail.items.into_iter().map(IndexedItem::new));
        snapshot
            .hidden_cells
            .insert(detail.character.id.clone(), detail.hidden_cells);
        snapshot
            .hidden_items
            .insert(detail.character.id.clone(), detail.hidden_items);
        snapshot.inventory_carry_conflicts.insert(
            detail.character.id.clone(),
            detail.inventory_carry_conflicts,
        );
        if let Some(experience) = detail.experience {
            snapshot
                .experiences
                .insert(detail.character.id.clone(), experience);
        }
        snapshot
            .stats
            .insert(detail.character.id.clone(), detail.stats);
        if let Some(mercenary_stats) = detail.mercenary_stats {
            snapshot
                .mercenary_stats
                .insert(detail.character.id.clone(), mercenary_stats);
        }
        if let Some(mercenary) = detail.mercenary {
            snapshot
                .mercenaries
                .insert(detail.character.id.clone(), mercenary);
        }
        snapshot
            .quests
            .insert(detail.character.id.clone(), detail.quests);
        snapshot
            .skills
            .insert(detail.character.id.clone(), detail.skills);
        snapshot
            .auras
            .insert(detail.character.id.clone(), detail.auras);
        if let Ok(read) = analysis
            && read.analysis.is_ok()
        {
            snapshot
                .read_characters
                .insert(detail.character.id.clone(), Arc::clone(read));
        }
        snapshot.characters.push(detail.character);
    }

    /// Scans the shared stash saved in `save`, read as `analysis`.
    fn stash(
        &mut self,
        save: &ReadSave,
        analysis: &Result<Arc<ReadFile<Vec<StashTab>>>, SaveStoreError>,
        view: ScanView<'_>,
    ) {
        let metadata = save.metadata;
        let scanned = scan_stash(
            analysis
                .as_deref()
                .map(|read| (read.analysis.as_slice(), read.bytes.as_slice()))
                .map_err(Clone::clone),
            &save.file,
            metadata,
            view,
        );
        let snapshot = &mut self.snapshot;
        snapshot
            .items
            .extend(scanned.items.into_iter().map(IndexedItem::new));
        snapshot
            .hidden_cells
            .insert(scanned.stash.id.clone(), scanned.hidden_cells);
        snapshot
            .hidden_items
            .insert(scanned.stash.id.clone(), scanned.hidden_items);
        if let Some(chronicle) = scanned.chronicle {
            snapshot.chronicles.push(StashChronicle {
                stash_id: scanned.stash.id.clone(),
                chronicle,
            });
        }
        snapshot.stashes.push(scanned.stash);
    }
}

/// The fingerprint that `scan_saves` would give `root` of `store`, computed from the listing
/// and the metadata of the saves only, without reading them nor logging: -1 if `root` cannot
/// be listed.
pub(crate) fn quick_fingerprint(store: &dyn SaveStore, settings: &ScanSettings) -> i64 {
    let root = settings.saves_dir.as_path();
    if !store.is_directory(root) {
        return 0;
    }
    let Ok(entries) = store.list(root) else {
        return -1;
    };
    let mut fingerprint = root_fingerprint(settings);
    for dir in with_archive_folders(store, root, entries) {
        let Ok(mut files) = store.list(&dir) else {
            continue;
        };
        files.sort();
        for file in &files {
            if save_kind(file).is_none() {
                continue;
            }
            if let Ok(metadata) = store.metadata(file)
                && store.is_regular_file(file)
            {
                fingerprint = add_to_fingerprint(fingerprint, file, metadata);
            }
        }
    }
    fingerprint
}

/// The folder of a save in the logs: `<folder>/`, nothing for the root.
fn folder_prefix(folder: &str) -> String {
    if folder.is_empty() {
        String::new()
    } else {
        format!("{folder}/")
    }
}

/// The folder `folder` in the logs: `the saves folder` for the root, `the archive folder
/// <folder>` otherwise.
fn folder_name(folder: &str) -> String {
    if folder.is_empty() {
        "the saves folder".to_owned()
    } else {
        format!("the archive folder {folder}")
    }
}

/// Whether `read` is a character read without error whose game version is Classic.
fn is_classic_read(
    read: &Result<Arc<ReadFile<Result<Character, ReadError>>>, SaveStoreError>,
) -> bool {
    read.as_ref().is_ok_and(|read| {
        read.analysis
            .as_ref()
            .is_ok_and(|character| is_classic(character.game_version))
    })
}

/// Hash of a path: its UTF-8 bytes, unsigned, multiplied by 31 with the overflows of an
/// `i32` (the fingerprint only needs to change when a path does).
pub(crate) fn path_hash(path: &Path) -> i32 {
    path.to_string_lossy().bytes().fold(0_i32, |hash, byte| {
        hash.wrapping_mul(31).wrapping_add(i32::from(byte))
    })
}

/// Kind of a save file.
#[derive(Clone, Copy, PartialEq)]
enum SaveKind {
    /// A `.d2s`.
    Character,
    /// A `.d2i`.
    Stash,
}

/// Kind of the save `file` by its extension, whatever its case; none if it is not a save.
fn save_kind(file: &Path) -> Option<SaveKind> {
    match extension(&file_name(file)).to_lowercase().as_str() {
        "d2s" => Some(SaveKind::Character),
        "d2i" => Some(SaveKind::Stash),
        _ => None,
    }
}

/// Fingerprint of the save folder of `settings` scanned in its languages, with its
/// miscellaneous items and its chosen mode, before its files.
fn root_fingerprint(settings: &ScanSettings) -> i64 {
    let ScanSettings {
        languages,
        misc_items,
        game_mode,
        ..
    } = *settings;
    let mode = game_mode.game_kind as i64 * 2 + i64::from(game_mode.hardcore);
    (((i64::from(path_hash(&settings.saves_dir)) * 31 + languages.ui as i64) * 31
        + languages.items as i64)
        * 31
        + misc_items as i64)
        * 31
        + mode
}

/// `fingerprint` with the path, date and size of the save `file` added, with the overflows
/// of an `i64`.
fn add_to_fingerprint(fingerprint: i64, file: &Path, metadata: FileMetadata) -> i64 {
    fingerprint
        .wrapping_mul(31)
        .wrapping_add(i64::from(path_hash(file)) * 31)
        .wrapping_add(metadata.modified.as_millis().wrapping_mul(17))
        .wrapping_add(metadata.size as i64)
}

/// The folders to walk: the root, then its archive folders sorted by lower case name, the ligatures as two letters.
fn folders(store: &dyn SaveStore, root: &Path) -> Vec<PathBuf> {
    let entries = store.list(root).unwrap_or_else(|error| {
        warn_unlistable(&error);
        Vec::new()
    });
    with_archive_folders(store, root, entries)
}

/// The root, then the archive folders among its `entries`, sorted by lower case name, the
/// ligatures as two letters.
fn with_archive_folders(store: &dyn SaveStore, root: &Path, entries: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut archives: Vec<PathBuf> = entries
        .into_iter()
        .filter(|dir| is_archive_folder(store, dir))
        .collect();
    archives.sort_by_cached_key(|dir| spell_ligatures(&file_name(dir).to_lowercase()));
    let mut dirs = vec![root.to_path_buf()];
    dirs.extend(archives);
    dirs
}

/// Logs a folder that could not be listed (the error names it).
fn warn_unlistable(error: &SaveStoreError) {
    tracing::warn!(
        "Cannot scan a folder: {}",
        crate::error_chain::ErrorChain(error)
    );
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::num::NonZeroU32;
    use std::path::Path;
    use std::sync::Arc;

    use d2r_core::collection_catalogue::Catalogue;
    use d2r_core::describe::described_item::DescribedItem;
    use d2r_test_tag::tag;

    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language;
    use d2r_save::character::read_d2s;
    use d2r_save::stash::read_d2i;
    use tracing::Level;

    use super::{
        ItemKeys, Snapshot, path_hash, quick_fingerprint, scan_saves, scan_saves_and_characters,
    };
    use crate::save_store::{SaveError, SaveStore};
    use crate::scan::character_scan::scan_character;
    use crate::scan::item_id::{ItemId, OwnerId};
    use crate::scan::item_identities::ItemIdentities;
    use crate::scan::item_identity::ItemIdentity;
    use crate::scan::item_key::ItemKey;
    use crate::scan::item_search::search_items;
    use crate::scan::items_dto::{ItemRecord, OwnerKind};
    use crate::scan::library::ScanSettings;
    use crate::scan::mode_entries::ModeEntries;
    use crate::scan::numbered_items::{character_items, stash_items};
    use crate::scan::parse_cache::{CacheStats, ReadFile, SaveCache};
    use crate::scan::saves_dto::FolderInfo;
    use crate::scan::search_index::{ItemQuery, search_text};
    use crate::scan::skills_dto::SkillTrees;
    use crate::scan::stash_scan::{scan_stash, units};
    use crate::scan::{Languages, MiscItems, ScanView};
    use crate::testing::clock::FakeClock;
    use crate::testing::log_capture::captured;
    use crate::testing::save_store::{FakeStore, SAVES, saves};
    use crate::time::timestamp::Timestamp;

    const ENGLISH: Languages = Languages {
        ui: Language::En,
        items: Language::En,
    };

    /// The default mode in a fingerprint: Reign of the Warlock (1) twice, softcore (0).
    const WARLOCK_SOFTCORE: i64 = 2;

    /// English, the miscellaneous items hidden, the items named by `keys`.
    fn hidden(keys: &ItemKeys) -> ScanView<'_> {
        ScanView {
            languages: ENGLISH,
            misc_items: MiscItems::Hidden,
            keys,
        }
    }

    /// Scans `root` of `store` with an empty cache, the clock starting at 1000 and advancing
    /// by 25 ms.
    fn scan(store: &FakeStore, root: &Path, languages: Languages) -> Snapshot {
        cached_scan(store, root, languages, &mut SaveCache::default())
    }

    /// Scans `root` of `store` with `cache`, the clock starting at 1000 and advancing by 25 ms.
    fn cached_scan(
        store: &FakeStore,
        root: &Path,
        languages: Languages,
        cache: &mut SaveCache,
    ) -> Snapshot {
        scan_with(store, root, languages, MiscItems::Hidden, cache)
    }

    /// Scans `root` of `store` with `cache`, its miscellaneous items `misc_items`, the clock
    /// starting at 1000 and advancing by 25 ms.
    fn scan_with(
        store: &FakeStore,
        root: &Path,
        languages: Languages,
        misc_items: MiscItems,
        cache: &mut SaveCache,
    ) -> Snapshot {
        scan_saves(
            store,
            &FakeClock::new(1000, 25),
            &settings_of(root, languages, misc_items),
            cache,
        )
    }

    /// The settings of a scan of `root` in `languages`, its miscellaneous items `misc_items`,
    /// the default mode chosen.
    fn settings_of(root: &Path, languages: Languages, misc_items: MiscItems) -> ScanSettings {
        ScanSettings {
            saves_dir: root.to_path_buf(),
            languages,
            misc_items,
            game_mode: GameMode::default(),
        }
    }

    #[tag(unit)]
    #[test]
    fn an_absent_save_folder_is_an_empty_snapshot_dated_at_the_start_of_the_scan() {
        let store = FakeStore::new(&["Absent/Azula.d2s"], &[]);
        assert_eq!(
            scan(&store, &saves("Absent"), ENGLISH),
            Snapshot {
                scanned_at: Timestamp::from_millis(1000),
                fingerprint: 0,
                root: saves("Absent"),
                languages: ENGLISH,
                misc_items: MiscItems::Hidden,
                game_mode: GameMode::default(),
                game_modes: Vec::new(),
                root_exists: false,
                folders: Vec::new(),
                characters: Vec::new(),
                stashes: Vec::new(),
                chronicles: Vec::new(),
                items: Vec::new(),
                hidden_cells: HashMap::new(),
                hidden_items: HashMap::new(),
                inventory_carry_conflicts: HashMap::new(),
                experiences: HashMap::new(),
                stats: HashMap::new(),
                mercenary_stats: HashMap::new(),
                mercenaries: HashMap::new(),
                quests: HashMap::new(),
                skills: HashMap::new(),
                auras: HashMap::new(),
                read_characters: HashMap::new(),
                signatures: Vec::new(),
                item_keys: ItemKeys::default(),
                // no mode not shown is read whole
                other_modes: [
                    GameMode::new(GameKind::Warlock, true),
                    GameMode::new(GameKind::Expansion, false),
                    GameMode::new(GameKind::Expansion, true),
                ]
                .map(|game_mode| ModeEntries {
                    every_save_read: false,
                    ..ModeEntries::new(game_mode)
                })
                .to_vec(),
                identities: ItemIdentities::default(),
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn each_owner_is_signed_by_the_date_and_size_of_its_save_and_a_character_by_its_files() {
        let store = FakeStore::new(&["Azula.key", "Mules/Toto.d2s"], &["Mules"])
            .with_file("Azula.d2s", Ok(vec![1, 2, 3]), 5)
            .with_file("Shared.d2i", Ok(vec![1, 2]), 7);
        let signatures: Vec<(String, String)> = scan(&store, &saves(""), ENGLISH)
            .signatures
            .into_iter()
            .map(|s| (s.owner_id, s.value))
            .collect();
        let pair = |owner: &str, value: &str| (owner.to_owned(), value.to_owned());
        assert_eq!(
            signatures,
            [
                pair("/Azula", "5:3:Azula.d2s|Azula.key"),
                pair("/Shared.d2i", "7:2"),
                pair("Mules/Toto", "0:0:Toto.d2s")
            ]
        );
    }

    /// Identifiers of the characters and of the stashes of a snapshot.
    fn owners(snapshot: &Snapshot) -> (Vec<&str>, Vec<&str>) {
        (
            snapshot.characters.iter().map(|c| c.id.as_str()).collect(),
            snapshot.stashes.iter().map(|s| s.id.as_str()).collect(),
        )
    }

    fn folder(name: &str, label: &str, character_count: usize) -> FolderInfo {
        FolderInfo {
            name: name.to_owned(),
            label: label.to_owned(),
            active: name.is_empty(),
            character_count,
            holds_other_modes: false,
        }
    }

    #[tag(unit)]
    #[test]
    fn the_root_then_its_archive_folders_sorted_by_lower_case_name_are_walked() {
        let store = FakeStore::new(
            &[
                "Zed.d2s",
                "azula.d2s",
                "ModernCoffre.D2I",
                "Notes.txt",
                "Mules/Toto.D2S",
                "Mules/Shared.d2i",
                "archive/Lydia.d2s",
                "archive/Lydia.key",
                ".git/Old.d2s",
            ],
            &["Mules", "archive", ".git", "Old.d2s"],
        )
        .with_broken("Gone.d2s");
        let snapshot = scan(&store, &saves(""), ENGLISH);
        assert_eq!(
            owners(&snapshot),
            (
                vec!["/Zed", "/azula", "archive/Lydia", "Mules/Toto"],
                // the shared stash of an archive folder is ignored
                vec!["/ModernCoffre.D2I"]
            )
        );
        assert_eq!(
            snapshot.folders,
            [
                folder("", "Active characters", 2),
                folder("archive", "archive", 1),
                folder("Mules", "Mules", 1)
            ]
        );
        assert!(snapshot.root_exists);
        assert_eq!(snapshot.characters[2].files, ["Lydia.d2s", "Lydia.key"]);
    }

    #[tag(unit)]
    #[test]
    fn a_folder_named_backup_without_a_save_at_its_top_is_an_archive_folder_like_any_other() {
        let with_backup = |name: &str| {
            let day = format!("{name}/20261216");
            let character = format!("{day}/Lydia-143012");
            FakeStore::new(
                &["Azula.d2s", &format!("{character}/Lydia.d2s")],
                &["Mules", name, &day, &character],
            )
        };
        let root = Path::new(SAVES);
        for name in ["backup", "Backup", "BACKUP"] {
            let store = with_backup(name);
            let snapshot = scan(&store, root, ENGLISH);
            // its save two levels down is not one of its characters
            assert_eq!(owners(&snapshot), (vec!["/Azula"], vec![]), "{name}");
            assert_eq!(
                snapshot.folders,
                [
                    folder("", "Active characters", 1),
                    folder(name, name, 0),
                    folder("Mules", "Mules", 0)
                ],
                "{name}"
            );
            assert_eq!(
                quick_fingerprint(&store, &settings_of(root, ENGLISH, MiscItems::Hidden)),
                snapshot.fingerprint,
                "{name}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_archive_folder_named_backup_holding_a_character_save_is_scanned() {
        let store = FakeStore::new(&["Azula.d2s", "Backup/Lydia.d2s"], &["Backup"]);
        let snapshot = scan(&store, Path::new(SAVES), ENGLISH);
        assert_eq!(owners(&snapshot), (vec!["/Azula", "Backup/Lydia"], vec![]));
        assert_eq!(
            snapshot.folders,
            [
                folder("", "Active characters", 1),
                folder("Backup", "Backup", 1)
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_archive_folders_are_sorted_by_code_point() {
        // the order of `str`: a character beyond U+FFFF comes after U+FF5E
        let store = FakeStore::new(&[], &["\u{FF5E}", "\u{1F600}", "\u{E000}"]);
        let names: Vec<String> = scan(&store, &saves(""), ENGLISH)
            .folders
            .into_iter()
            .map(|f| f.name)
            .collect();
        assert_eq!(names, ["", "\u{E000}", "\u{FF5E}", "\u{1F600}"]);
    }

    #[tag(unit)]
    #[test]
    fn an_archive_folder_with_a_ligature_is_sorted_as_its_two_letters() {
        let store = FakeStore::new(&[], &["Zed", "Ofir", "Œuf", "Odin"]);
        let folders = scan(&store, &saves(""), ENGLISH).folders;
        let names: Vec<&str> = folders.iter().map(|folder| folder.name.as_str()).collect();
        assert_eq!(names, ["", "Odin", "Œuf", "Ofir", "Zed"]);
    }

    #[tag(unit)]
    #[test]
    fn a_scan_of_an_existing_folder_is_dated_at_its_end() {
        let store = FakeStore::new(&["Azula.d2s"], &[]);
        // started at 1000, the save read from 1025 to 1050
        assert_eq!(
            scan(&store, &saves(""), ENGLISH).scanned_at.as_millis(),
            1075
        );
    }

    #[tag(unit)]
    #[test]
    fn the_root_is_labelled_in_the_interface_language() {
        let store = FakeStore::new(&[], &["Mules"]);
        let french = Languages {
            ui: Language::Fr,
            items: Language::En,
        };
        assert_eq!(
            scan(&store, &saves(""), french).folders,
            [
                folder("", "Personnages actifs", 0),
                folder("Mules", "Mules", 0)
            ]
        );
    }

    const EIKAR: &[u8] = include_bytes!("../../../../testdata/saves/Eikar.d2s");
    const MODERN: &[u8] =
        include_bytes!("../../../../testdata/saves/ModernSharedStashSoftCoreV2.d2i");

    /// Saves of three modes and a character of unknown mode: Eikar and `ModernShared.d2i`
    /// (Reign of the Warlock, softcore), `Archive/TestHardcore` (Reign of the Warlock,
    /// hardcore), `TestExpensionHC` and `SharedStashHardCoreV2.d2i` (Expansion, hardcore),
    /// `Broken` (unreadable).
    fn modes() -> FakeStore {
        readable_modes().with_file("Broken.d2s", Ok(vec![1, 2, 3]), 6)
    }

    /// The saves of [`modes`] without `Broken`: every one can be read.
    fn readable_modes() -> FakeStore {
        FakeStore::new(&[], &["Archive"])
            .with_file("Eikar.d2s", Ok(EIKAR.to_vec()), 1)
            .with_file("ModernShared.d2i", Ok(MODERN.to_vec()), 2)
            .with_file(
                "Archive/TestHardcore.d2s",
                Ok(include_bytes!("../../../../testdata/saves/TestHardcore.d2s").to_vec()),
                3,
            )
            .with_file(
                "TestExpensionHC.d2s",
                Ok(include_bytes!("../../../../testdata/saves/TestExpensionHC.d2s").to_vec()),
                4,
            )
            .with_file(
                "SharedStashHardCoreV2.d2i",
                Ok(include_bytes!("../../../../testdata/saves/SharedStashHardCoreV2.d2i").to_vec()),
                5,
            )
    }

    /// Scans `store` in English, the mode `game_mode` chosen.
    fn scan_in(store: &FakeStore, game_mode: GameMode) -> Snapshot {
        scan_saves(
            store,
            &FakeClock::new(1000, 25),
            &ScanSettings {
                game_mode,
                ..settings_of(Path::new(SAVES), ENGLISH, MiscItems::Hidden)
            },
            &mut SaveCache::default(),
        )
    }

    #[tag(integration)]
    #[test]
    fn the_scan_keeps_the_saves_of_the_mode_chosen_and_the_characters_of_unknown_mode() {
        let store = modes();
        let found = vec![
            GameMode::new(GameKind::Warlock, false),
            GameMode::new(GameKind::Warlock, true),
            GameMode::new(GameKind::Expansion, true),
        ];
        for (game_mode, characters, stashes) in [
            (
                GameMode::default(),
                vec!["/Broken", "/Eikar"],
                vec!["/ModernShared.d2i"],
            ),
            (
                GameMode::new(GameKind::Warlock, true),
                vec!["/Broken", "Archive/TestHardcore"],
                vec![],
            ),
            (
                GameMode::new(GameKind::Expansion, true),
                vec!["/Broken", "/TestExpensionHC"],
                vec!["/SharedStashHardCoreV2.d2i"],
            ),
        ] {
            let snapshot = scan_in(&store, game_mode);
            assert_eq!(owners(&snapshot), (characters, stashes), "{game_mode}");
            assert_eq!(snapshot.game_mode, game_mode);
            assert_eq!(snapshot.game_modes, found);
            // everything drawn from the saves follows them
            let mut item_owners: Vec<&str> = snapshot
                .items
                .iter()
                .map(|item| item.record.owner_id.as_str())
                .collect();
            item_owners.dedup();
            let shown: Vec<&str> = snapshot
                .characters
                .iter()
                .map(|c| c.id.as_str())
                .chain(snapshot.stashes.iter().map(|s| s.id.as_str()))
                .filter(|id| *id != "/Broken")
                .collect();
            assert!(
                item_owners.iter().all(|owner| shown.contains(owner)),
                "{game_mode}: {item_owners:?}"
            );
            if game_mode == GameMode::default() {
                assert_eq!(item_owners, ["/Eikar", "/ModernShared.d2i"]);
            }
            let mut cells: Vec<&str> = snapshot.hidden_cells.keys().map(String::as_str).collect();
            cells.sort_unstable();
            let mut owners = shown.clone();
            owners.push("/Broken");
            owners.sort_unstable();
            assert_eq!(cells, owners, "{game_mode}");
            // the signatures of every save, whatever its mode, for the history of the scans
            let signed: Vec<&str> = snapshot
                .signatures
                .iter()
                .map(|signature| signature.owner_id.as_str())
                .collect();
            assert_eq!(
                signed,
                [
                    "/Broken",
                    "/Eikar",
                    "/ModernShared.d2i",
                    "/SharedStashHardCoreV2.d2i",
                    "/TestExpensionHC",
                    "Archive/TestHardcore"
                ]
            );
        }
    }

    #[tag(integration)]
    #[test]
    fn a_folder_counts_the_characters_of_the_mode_shown_and_tells_whether_it_holds_other_modes() {
        // the characters of `modes`, and a folder holding a character of unknown mode only
        let store = FakeStore::new(&[], &["Archive", "Unknown"])
            .with_file("Eikar.d2s", Ok(EIKAR.to_vec()), 1)
            .with_file(
                "Archive/TestHardcore.d2s",
                Ok(include_bytes!("../../../../testdata/saves/TestHardcore.d2s").to_vec()),
                3,
            )
            .with_file(
                "TestExpensionHC.d2s",
                Ok(include_bytes!("../../../../testdata/saves/TestExpensionHC.d2s").to_vec()),
                4,
            )
            .with_file("Broken.d2s", Ok(vec![1, 2, 3]), 6)
            .with_file("Unknown/Broken.d2s", Ok(vec![1, 2, 3]), 7);
        let folders = |game_mode| {
            scan_in(&store, game_mode)
                .folders
                .into_iter()
                .map(|folder| {
                    (
                        folder.name,
                        folder.character_count,
                        folder.holds_other_modes,
                    )
                })
                .collect::<Vec<_>>()
        };
        let row = |name: &str, count: usize, others: bool| (name.to_owned(), count, others);
        // a character of unknown mode is counted in every mode, and is of no other mode
        assert_eq!(
            folders(GameMode::default()),
            [
                row("", 2, true),
                row("Archive", 0, true),
                row("Unknown", 1, false)
            ]
        );
        assert_eq!(
            folders(GameMode::new(GameKind::Warlock, true)),
            [
                row("", 1, true),
                row("Archive", 1, false),
                row("Unknown", 1, false)
            ]
        );
        // a shared stash of another mode is a save of another mode, unless it lies in an
        // archive folder, where it is ignored
        let hardcore_stash =
            include_bytes!("../../../../testdata/saves/SharedStashHardCoreV2.d2i").to_vec();
        let stashes = FakeStore::new(&[], &["Stash"])
            .with_file("Eikar.d2s", Ok(EIKAR.to_vec()), 1)
            .with_file("SharedStashHardCoreV2.d2i", Ok(hardcore_stash.clone()), 1)
            .with_file("Stash/SharedStashHardCoreV2.d2i", Ok(hardcore_stash), 2);
        assert_eq!(
            scan_in(&stashes, GameMode::default()).folders,
            [
                FolderInfo {
                    holds_other_modes: true,
                    ..folder("", "Active characters", 1)
                },
                folder("Stash", "Stash", 0)
            ]
        );
    }

    #[tag(integration)]
    #[test]
    fn a_folder_without_a_character_shown_but_with_saves_of_other_modes_holds_only_those() {
        let hardcore = GameMode::new(GameKind::Warlock, true);
        let snapshot = scan_in(&modes(), GameMode::default());
        // `Archive` holds a hardcore character only; the name of a folder ignores case
        assert!(snapshot.holds_only_other_modes("Archive"));
        assert!(snapshot.holds_only_other_modes("archive"));
        assert!(!snapshot.holds_only_other_modes("Absent"));
        assert!(!scan_in(&modes(), hardcore).holds_only_other_modes("Archive"));
        // a character shown, of the mode shown or of unknown mode, or no save at all
        for (file, content) in [
            ("Archive/Eikar.d2s", EIKAR.to_vec()),
            ("Archive/Broken.d2s", vec![1, 2, 3]),
        ] {
            let store = modes().with_file(file, Ok(content), 7);
            assert!(
                !scan_in(&store, GameMode::default()).holds_only_other_modes("Archive"),
                "{file}"
            );
        }
        let empty = FakeStore::new(&[], &["Empty"]);
        assert!(!scan_in(&empty, GameMode::default()).holds_only_other_modes("Empty"));
    }

    #[tag(integration)]
    #[test]
    fn the_signature_of_a_save_of_another_mode_is_that_of_a_save_shown() {
        let store = modes();
        let signatures = |game_mode| scan_in(&store, game_mode).signatures;
        assert_eq!(
            signatures(GameMode::default()),
            signatures(GameMode::new(GameKind::Expansion, true))
        );
        assert_eq!(
            signatures(GameMode::default())[4].value,
            format!(
                "4:{}:TestExpensionHC.d2s",
                store
                    .metadata(&saves("TestExpensionHC.d2s"))
                    .expect("metadata")
                    .size
            )
        );
    }

    /// The key of each entry of the catalogue of the mode of `snapshot` its listed items hold,
    /// socketed items included, with how many of it, as the collection counts them from the
    /// descriptions; sorted.
    fn described_entries(snapshot: &Snapshot) -> Vec<(&'static str, u64)> {
        fn with_socketed(item: &DescribedItem) -> Vec<&DescribedItem> {
            let mut items = vec![item];
            for socketed in &item.socketed {
                items.extend(with_socketed(socketed));
            }
            items
        }
        let catalogue = Catalogue::game(snapshot.game_mode.game_kind);
        let mut entries: Vec<(&'static str, u64)> = snapshot
            .items
            .iter()
            .flat_map(|indexed| {
                let record = &indexed.record;
                with_socketed(&record.item)
                    .into_iter()
                    .enumerate()
                    .filter_map(move |(depth, item)| {
                        let units = if depth == 0 { units(record) } else { 1 };
                        catalogue
                            .key_of(item, snapshot.languages.items)
                            .map(|key| (key, units))
                    })
            })
            .collect();
        entries.sort_unstable();
        entries
    }

    #[tag(integration)]
    #[test]
    fn each_mode_not_shown_holds_the_entries_and_chronicles_its_own_scan_sees() {
        let store = readable_modes();
        for shown in GameMode::ALL {
            let snapshot = scan_in(&store, shown);
            let others: Vec<GameMode> = snapshot.other_modes.iter().map(|o| o.game_mode).collect();
            let expected: Vec<GameMode> = GameMode::ALL
                .into_iter()
                .filter(|mode| *mode != shown)
                .collect();
            assert_eq!(others, expected, "{shown}");
            for other in &snapshot.other_modes {
                let own = scan_in(&store, other.game_mode);
                let mut held = other.held.clone();
                held.sort_unstable();
                assert_eq!(held, described_entries(&own), "{shown} {}", other.game_mode);
                assert_eq!(
                    other.chronicles, own.chronicles,
                    "{shown} {}",
                    other.game_mode
                );
                assert!(other.every_save_read, "{shown} {}", other.game_mode);
            }
        }
        // Reign of the Warlock, softcore, holds entries and a Chronicle, seen from the Expansion
        let expansion = scan_in(&store, GameMode::new(GameKind::Expansion, true));
        let warlock = &expansion.other_modes[0];
        assert_eq!(warlock.game_mode, GameMode::default());
        assert!(!warlock.held.is_empty());
        assert_eq!(warlock.chronicles.len(), 1);
    }

    /// The identity of each complete item listed or hidden by `snapshot`, top-level items only,
    /// sorted; the reference saves hold no item of identifier 0.
    fn record_identities(snapshot: &Snapshot) -> Vec<ItemIdentity> {
        let mut identities: Vec<ItemIdentity> = snapshot
            .items
            .iter()
            .map(|indexed| &indexed.record)
            .chain(snapshot.hidden_items.values().flatten())
            .filter_map(|record| {
                let key = ItemKey::parse(&record.id).expect("an item key");
                snapshot.item_keys.identifier(&key)
            })
            .map(|identifier| ItemIdentity::Id(NonZeroU32::new(identifier).expect("not zero")))
            .collect();
        identities.sort_unstable();
        identities
    }

    #[tag(integration)]
    #[test]
    fn each_mode_holds_the_identities_of_its_items_whether_it_is_shown_or_not() {
        let store = readable_modes();
        for mode in GameMode::ALL {
            let own = scan_in(&store, mode);
            let identities = own.identities_of(mode).expect("the mode shown");
            // every complete item listed or hidden is identified, socketed items besides
            let mut all = identities.all.clone();
            all.sort_unstable();
            let records = record_identities(&own);
            assert!(
                records
                    .iter()
                    .all(|identity| all.binary_search(identity).is_ok()),
                "{mode}"
            );
            // the entries held by complete items are those the collection counts, the runes
            // (compact items) aside
            let mut held: Vec<&str> = identities.held.iter().map(|seen| seen.key).collect();
            held.sort_unstable();
            let described: Vec<&str> = described_entries(&own)
                .into_iter()
                .map(|(key, _)| key)
                .filter(|key| !key.starts_with("rune:"))
                .collect();
            assert_eq!(held, described, "{mode}");
            // a mode not shown holds the same identities as when it is shown
            for shown in GameMode::ALL.into_iter().filter(|shown| *shown != mode) {
                let other = scan_in(&store, shown);
                assert_eq!(
                    other.identities_of(mode),
                    Some(identities),
                    "{shown} {mode}"
                );
            }
        }
        // Reign of the Warlock, softcore, holds socketed items with an identity
        let warlock = scan_in(&store, GameMode::default());
        let all = &warlock
            .identities_of(GameMode::default())
            .expect("shown")
            .all;
        assert!(all.len() > record_identities(&warlock).len());
    }

    #[tag(integration)]
    #[test]
    fn a_snapshot_holds_no_identities_of_a_mode_it_does_not_hold() {
        let snapshot = Snapshot {
            other_modes: Vec::new(),
            ..scan_in(&readable_modes(), GameMode::default())
        };
        assert_eq!(
            snapshot.identities_of(GameMode::new(GameKind::Expansion, false)),
            None
        );
    }

    #[tag(integration)]
    #[test]
    fn a_character_of_unknown_mode_leaves_no_mode_every_save_read() {
        let snapshot = scan_in(&modes(), GameMode::default());
        assert_eq!(snapshot.other_modes.len(), 3);
        assert!(
            snapshot
                .other_modes
                .iter()
                .all(|other| !other.every_save_read)
        );
    }

    #[tag(integration)]
    #[test]
    fn a_shared_stash_of_a_mode_not_shown_that_cannot_be_read_leaves_only_its_mode_not_every_save_read()
     {
        let store = readable_modes().with_file("SharedStashSoftCoreV2.d2i", Err("locked"), 7);
        let snapshot = scan_in(&store, GameMode::default());
        let read: Vec<(GameMode, bool)> = snapshot
            .other_modes
            .iter()
            .map(|other| (other.game_mode, other.every_save_read))
            .collect();
        assert_eq!(
            read,
            [
                (GameMode::new(GameKind::Warlock, true), true),
                (GameMode::new(GameKind::Expansion, false), false),
                (GameMode::new(GameKind::Expansion, true), true),
            ]
        );
    }

    #[tag(integration)]
    #[test]
    fn a_chosen_mode_without_saves_is_shown_with_only_the_characters_of_unknown_mode() {
        let expansion = GameMode::new(GameKind::Expansion, false);
        let snapshot = scan_in(&modes(), expansion);
        assert_eq!(snapshot.game_mode, expansion);
        assert_eq!(owners(&snapshot), (vec!["/Broken"], vec![]));
        assert!(snapshot.items.is_empty());
        assert_eq!(snapshot.game_modes.len(), 3);
        let empty = scan_in(&FakeStore::new(&[], &[]), expansion);
        assert_eq!((empty.game_mode, empty.game_modes), (expansion, Vec::new()));
    }

    #[tag(integration)]
    #[test]
    fn the_items_hidden_cells_and_statistics_are_those_of_the_scanned_owners_in_order() {
        let store = FakeStore::new(&[], &["Archive"])
            .with_file("Archive/Eikar.d2s", Ok(EIKAR.to_vec()), 1)
            .with_file("ModernShared.d2i", Ok(MODERN.to_vec()), 2);
        let files = store.list(&saves("Archive")).expect("listable");
        let file = saves("Archive/Eikar.d2s");
        let eikar = scan_character(
            Ok((&read_d2s(EIKAR).expect("readable"), EIKAR)),
            &file,
            store.metadata(&file).expect("metadata"),
            "Archive",
            &files,
            hidden(&ItemKeys::default()),
        );
        let file = saves("ModernShared.d2i");
        let stash = scan_stash(
            Ok((&read_d2i(MODERN), MODERN)),
            &file,
            store.metadata(&file).expect("metadata"),
            hidden(&ItemKeys::default()),
        );
        assert_ne!(eikar.items, []);
        assert_ne!(stash.items, []);

        let snapshot = scan(&store, &saves(""), ENGLISH);
        let mut records = stash.items;
        records.extend(eikar.items);
        let indexed: Vec<_> = records
            .into_iter()
            .map(|record| (search_text(&record), record))
            .collect();
        let items: Vec<_> = snapshot
            .items
            .into_iter()
            .map(|item| (item.search_text, item.record))
            .collect();
        assert_eq!(items, indexed);
        // the tomes of Eikar are hidden; kept by owner, even when there is none
        assert_ne!(eikar.hidden_items, []);
        assert_eq!(
            snapshot.hidden_cells,
            HashMap::from([
                ("Archive/Eikar".to_owned(), eikar.hidden_cells),
                ("/ModernShared.d2i".to_owned(), stash.hidden_cells)
            ])
        );
        assert_eq!(
            snapshot.hidden_items,
            HashMap::from([
                ("Archive/Eikar".to_owned(), eikar.hidden_items),
                ("/ModernShared.d2i".to_owned(), stash.hidden_items)
            ])
        );
        assert_eq!(
            snapshot.inventory_carry_conflicts,
            HashMap::from([("Archive/Eikar".to_owned(), eikar.inventory_carry_conflicts)])
        );
        assert_eq!(
            snapshot.experiences,
            HashMap::from([(
                "Archive/Eikar".to_owned(),
                eikar.experience.expect("a readable save")
            )])
        );
        assert_eq!(
            snapshot.stats,
            HashMap::from([("Archive/Eikar".to_owned(), eikar.stats)])
        );
        assert_eq!(
            snapshot.mercenary_stats,
            HashMap::from([(
                "Archive/Eikar".to_owned(),
                eikar.mercenary_stats.expect("a known mercenary")
            )])
        );
        assert_eq!(
            snapshot.mercenaries,
            HashMap::from([(
                "Archive/Eikar".to_owned(),
                eikar.mercenary.expect("a known mercenary")
            )])
        );
        assert_ne!(eikar.quests, []);
        assert_eq!(
            snapshot.quests,
            HashMap::from([("Archive/Eikar".to_owned(), eikar.quests)])
        );
        assert_ne!(eikar.skills, SkillTrees::default());
        assert_eq!(
            snapshot.skills,
            HashMap::from([("Archive/Eikar".to_owned(), eikar.skills)])
        );
        assert_ne!(eikar.auras, []);
        assert_eq!(
            snapshot.auras,
            HashMap::from([("Archive/Eikar".to_owned(), eikar.auras)])
        );
        let read = ReadFile {
            bytes: EIKAR.to_vec(),
            analysis: read_d2s(EIKAR),
        };
        assert_eq!(
            snapshot.read_characters,
            HashMap::from([("Archive/Eikar".to_owned(), Arc::new(read))])
        );
        assert_eq!(
            (snapshot.characters, snapshot.stashes),
            (vec![eikar.character], vec![stash.stash])
        );
    }

    #[tag(integration)]
    #[test]
    fn with_the_misc_items_listed_the_scan_lists_them_and_hides_nothing() {
        let store = eikar_and_stash();
        let root = Path::new(SAVES);
        let hidden = scan(&store, root, ENGLISH);
        let listed = scan_with(
            &store,
            root,
            ENGLISH,
            MiscItems::Listed,
            &mut SaveCache::default(),
        );
        assert_eq!(listed.misc_items, MiscItems::Listed);
        // the two tomes and the seven belt potions of Eikar, the two stacks of rejuvenation
        // potions of the materials tab of the stash
        assert_eq!(listed.items.len(), hidden.items.len() + 11);
        assert!(listed.hidden_items.values().all(Vec::is_empty));
        assert!(listed.hidden_cells.values().all(Vec::is_empty));
    }

    #[tag(integration)]
    #[test]
    fn the_key_of_a_hidden_item_finds_it_only_while_the_misc_items_are_listed() {
        let store = eikar_and_stash();
        let found = |misc_items, key: &str| {
            let root = Path::new(SAVES);
            let snapshot = scan_with(&store, root, ENGLISH, misc_items, &mut SaveCache::default());
            let query = ItemQuery {
                key: Some(key.to_owned()),
                ..ItemQuery::default()
            };
            search_items(&snapshot, &query).total
        };
        let hidden = scan(&store, Path::new(SAVES), ENGLISH);
        let tome = &hidden.hidden_items["Archive/Eikar"][0];
        let key = format!("item:{}", tome.id);
        assert_eq!(found(MiscItems::Listed, &key), 1);
        assert_eq!(found(MiscItems::Hidden, &key), 0);
    }

    #[tag(unit)]
    #[test]
    fn the_hash_of_a_path_folds_its_bytes() {
        // the bytes of the path, unsigned, with the overflows of an `i32`
        assert_eq!(path_hash(Path::new("saves")), 109_211_286);
        assert_eq!(path_hash(Path::new("\u{E9}")), 0xC3 * 31 + 0xA9);
        assert_eq!(
            path_hash(Path::new("D2R Save Manager sauvegardes")),
            -1_687_531_914
        );
    }

    #[tag(unit)]
    #[test]
    fn the_fingerprint_of_an_empty_folder_comes_from_its_path_languages_misc_items_and_mode() {
        let store = FakeStore::new(&[], &[]);
        let french_items = Languages {
            ui: Language::En,
            items: Language::Fr,
        };
        let french_ui = Languages {
            ui: Language::Fr,
            items: Language::En,
        };
        let root = Path::new(SAVES);
        assert_eq!(
            scan(&store, root, french_items).fingerprint,
            (((109_211_286 * 31) * 31 + 1) * 31) * 31 + WARLOCK_SOFTCORE
        );
        assert_eq!(
            scan(&store, root, french_ui).fingerprint,
            (((109_211_286 * 31 + 1) * 31) * 31) * 31 + WARLOCK_SOFTCORE
        );
        let listed = scan_with(
            &store,
            root,
            ENGLISH,
            MiscItems::Listed,
            &mut SaveCache::default(),
        );
        assert_eq!(
            listed.fingerprint,
            (((109_211_286 * 31) * 31) * 31 + 1) * 31 + WARLOCK_SOFTCORE
        );
        // the mode: its kind (0 expansion, 1 Reign of the Warlock) twice, plus 1 for hardcore
        let expansion_hardcore = scan_saves(
            &store,
            &FakeClock::new(1000, 25),
            &ScanSettings {
                game_mode: GameMode::new(GameKind::Expansion, true),
                ..settings_of(root, ENGLISH, MiscItems::Hidden)
            },
            &mut SaveCache::default(),
        );
        assert_eq!(
            expansion_hardcore.fingerprint,
            (((109_211_286 * 31) * 31) * 31) * 31 + 1
        );
        let expansion = ScanSettings {
            game_mode: GameMode::new(GameKind::Expansion, false),
            ..settings_of(root, ENGLISH, MiscItems::Hidden)
        };
        assert_eq!(
            quick_fingerprint(&store, &expansion),
            (((109_211_286 * 31) * 31) * 31) * 31
        );
    }

    #[tag(unit)]
    #[test]
    fn each_save_file_adds_its_path_date_and_size_to_the_fingerprint_in_the_order_of_the_walk() {
        let store = FakeStore::new(&["Notes.txt", "Mules/Notes.d2"], &["Mules", "Old.d2s"])
            .with_file("ModernShared.d2i", Ok(vec![0; 5]), -7)
            .with_file("Azula.d2s", Ok(vec![0; 3]), 1_767_225_600_000)
            .with_file("Mules/Toto.d2s", Ok(Vec::new()), i64::MAX)
            .with_broken("Gone.d2s");
        let root = Path::new(SAVES);
        let mut expected = scan(&FakeStore::new(&[], &[]), root, ENGLISH).fingerprint;
        for (file, modified, size) in [
            ("Azula.d2s", 1_767_225_600_000_i64, 3),
            ("ModernShared.d2i", -7, 5),
            ("Mules/Toto.d2s", i64::MAX, 0),
        ] {
            expected = expected
                .wrapping_mul(31)
                .wrapping_add(i64::from(path_hash(&saves(file))) * 31)
                .wrapping_add(modified.wrapping_mul(17))
                .wrapping_add(size);
        }
        assert_eq!(scan(&store, root, ENGLISH).fingerprint, expected);
    }

    #[tag(unit)]
    #[test]
    fn the_quick_fingerprint_is_that_of_the_scan_and_logs_nothing() {
        let store = FakeStore::new(
            &["Notes.txt", "Mules/Notes.d2", "Old/Azula.d2s"],
            &["Mules", "Old.d2s", "Old", ".git"],
        )
        .with_file("ModernShared.d2i", Ok(vec![0; 5]), -7)
        .with_file("Azula.d2s", Ok(vec![0; 3]), 1_767_225_600_000)
        .with_file("Mules/Toto.D2S", Ok(Vec::new()), i64::MAX)
        .with_broken("Gone.d2s")
        .with_unlistable("Old");
        let root = Path::new(SAVES);
        let (quick, logged) =
            captured(|| quick_fingerprint(&store, &settings_of(root, ENGLISH, MiscItems::Hidden)));
        assert_eq!(logged, []);
        assert_eq!(quick, scan(&store, root, ENGLISH).fingerprint);
        let listed = scan_with(
            &store,
            root,
            ENGLISH,
            MiscItems::Listed,
            &mut SaveCache::default(),
        );
        assert_eq!(
            quick_fingerprint(&store, &settings_of(root, ENGLISH, MiscItems::Listed)),
            listed.fingerprint
        );
    }

    #[tag(unit)]
    #[test]
    fn the_quick_fingerprint_of_an_absent_folder_is_zero_and_of_an_unlistable_one_minus_one() {
        let absent = FakeStore::new(&["Absent/Azula.d2s"], &[]);
        let unlistable = FakeStore::new(&["Azula.d2s"], &[]).with_unlistable("");
        assert_eq!(
            quick_fingerprint(
                &absent,
                &settings_of(&saves("Absent"), ENGLISH, MiscItems::Hidden)
            ),
            0
        );
        assert_eq!(
            quick_fingerprint(
                &unlistable,
                &settings_of(Path::new(SAVES), ENGLISH, MiscItems::Hidden)
            ),
            -1
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unlistable_save_folder_is_logged_twice_and_has_no_folder() {
        let store = FakeStore::new(&["Azula.d2s"], &["Mules"]).with_unlistable("");
        let root = Path::new(SAVES);
        let (snapshot, logged) = captured(|| scan(&store, root, ENGLISH));
        let warning = (
            Level::WARN,
            "Cannot scan a folder: cannot list the folder saves: absent".to_owned(),
        );
        assert_eq!(logged[..2], [warning.clone(), warning]);
        assert_eq!(
            (snapshot.root_exists, snapshot.folders, snapshot.fingerprint),
            (
                true,
                Vec::new(),
                (((109_211_286 * 31) * 31) * 31) * 31 + WARLOCK_SOFTCORE
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unlistable_archive_folder_is_logged_and_skipped() {
        let store = FakeStore::new(&["Mules/Azula.d2s", "Old/Toto.d2s"], &["Mules", "Old"])
            .with_unlistable("Mules");
        let (snapshot, logged) = captured(|| scan(&store, Path::new(SAVES), ENGLISH));
        assert_eq!(
            logged[0],
            (
                Level::WARN,
                format!(
                    "Cannot scan a folder: cannot list the folder {}: absent",
                    saves("Mules").display()
                )
            )
        );
        assert_eq!(
            snapshot.folders,
            [folder("", "Active characters", 0), folder("Old", "Old", 1)]
        );
    }

    #[tag(integration)]
    #[test]
    fn the_end_of_the_analysis_is_logged_in_debug() {
        let store = FakeStore::new(&["Azula.d2s", "Toto.d2s"], &[]).with_file(
            "ModernShared.d2i",
            Ok(MODERN.to_vec()),
            0,
        );
        let (snapshot, logged) = captured(|| scan(&store, Path::new(SAVES), ENGLISH));
        // three saves read, each in two readings of the clock
        assert_eq!(
            logged.last(),
            Some(&(
                Level::DEBUG,
                format!(
                    "Analysis of saves in 175 ms: 2 characters, {} items",
                    snapshot.items.len()
                )
            ))
        );
    }

    /// The served records of `snapshot`: its listed items, then its hidden ones.
    fn records(snapshot: &Snapshot) -> Vec<&ItemRecord> {
        let hidden = snapshot.hidden_items.values().flatten();
        let listed = snapshot.items.iter().map(|indexed| &indexed.record);
        listed.chain(hidden).collect()
    }

    /// The game identifier of the item `item`, read again from `bytes`, its save.
    fn identifier(item: &ItemId, bytes: &[u8]) -> Option<u32> {
        let numbered = if item.owner.name.ends_with(".d2i") {
            stash_items(&read_d2i(bytes))
                .iter()
                .map(|numbered| numbered.item.identifier)
                .collect::<Vec<_>>()
        } else {
            character_items(&read_d2s(bytes).expect("readable"))
                .iter()
                .map(|numbered| numbered.item.identifier)
                .collect()
        };
        numbered[item.number]
    }

    #[tag(integration)]
    #[test]
    fn an_item_is_named_by_its_game_identifier_unless_duplicated_or_compact_and_found_again_by_it()
    {
        // Eikar active and archived: all his complete items are duplicated
        let store = eikar_and_stash().with_file("Eikar.d2s", Ok(EIKAR.to_vec()), 1);
        let snapshot = scan(&store, Path::new(SAVES), ENGLISH);
        let records = records(&snapshot);
        for record in &records {
            let key = ItemKey::parse(&record.id).expect("an item key");
            let item = snapshot.item_keys.item(&key).expect("an item named");
            assert_eq!(
                format!("{}/{}", item.owner.folder, item.owner.name),
                record.owner_id
            );
            let bytes = if item.owner.name.ends_with(".d2i") {
                MODERN
            } else {
                EIKAR
            };
            let identifier = identifier(item, bytes);
            let expected = match identifier {
                None => ItemKey::Compact(item.clone()),
                Some(identifier) if record.owner_type == OwnerKind::Character => {
                    ItemKey::Duplicate {
                        owner: item.owner.clone(),
                        identifier,
                    }
                }
                Some(identifier) => ItemKey::Game(identifier),
            };
            assert_eq!(
                (key.clone(), record.compact, record.duplicate_id),
                (
                    expected,
                    identifier.is_none(),
                    matches!(key, ItemKey::Duplicate { .. })
                ),
                "{}",
                record.id
            );
        }
        // complete items of both characters and of the stash, compact ones of the stash
        let served = |owner: &str, compact: bool| {
            records
                .iter()
                .any(|record| record.owner_id == owner && record.compact == compact)
        };
        let kinds = [
            ("/Eikar", false),
            ("Archive/Eikar", false),
            ("/ModernShared.d2i", false),
            ("/ModernShared.d2i", true),
        ];
        assert_eq!(
            kinds.map(|(owner, compact)| served(owner, compact)),
            [true; 4]
        );
    }

    #[tag(integration)]
    #[test]
    fn the_chronicle_of_each_shared_stash_of_the_mode_shown_is_carried_by_the_snapshot() {
        let store = modes();
        let warlock = scan_in(&store, GameMode::default());
        let counts: Vec<(&str, usize, usize, usize)> = warlock
            .chronicles
            .iter()
            .map(|stash| {
                let chronicle = stash.chronicle.as_ref().expect("readable chronicle");
                (
                    stash.stash_id.as_str(),
                    chronicle.set_items.len(),
                    chronicle.uniques.len(),
                    chronicle.runewords.len(),
                )
            })
            .collect();
        assert_eq!(counts, [("/ModernShared.d2i", 126, 363, 20)]);
        // the shared stash of the Expansion has no Chronicle
        let expansion = scan_in(&store, GameMode::new(GameKind::Expansion, true));
        assert_eq!(expansion.stashes.len(), 1);
        assert_eq!(expansion.chronicles, []);
    }

    /// Store of the reference character Eikar, archived in `Archive`, and of a shared stash.
    fn eikar_and_stash() -> FakeStore {
        FakeStore::new(&[], &["Archive"])
            .with_file("Archive/Eikar.d2s", Ok(EIKAR.to_vec()), 1)
            .with_file("ModernShared.d2i", Ok(MODERN.to_vec()), 2)
    }

    #[tag(integration)]
    #[test]
    fn a_cold_scan_reads_every_save_and_logs_each_in_debug() {
        let mut cache = SaveCache::default();
        let (_, logged) =
            captured(|| cached_scan(&eikar_and_stash(), Path::new(SAVES), ENGLISH, &mut cache));
        assert_eq!(
            logged[..2],
            [
                (
                    Level::DEBUG,
                    "Shared stash ModernShared.d2i read in 25 ms (empty cache)".to_owned()
                ),
                (
                    Level::DEBUG,
                    "Character Archive/Eikar read in 25 ms (empty cache)".to_owned()
                )
            ]
        );
        assert_eq!(
            cache.take_stats(),
            CacheStats {
                reread: 2,
                from_cache: 0
            }
        );
    }

    #[tag(integration)]
    #[test]
    fn a_shared_stash_of_an_archive_folder_is_ignored_and_logged_once_while_it_lies_there() {
        let eikar =
            || FakeStore::new(&[], &["Mules"]).with_file("Eikar.d2s", Ok(EIKAR.to_vec()), 1);
        let without = eikar();
        let with = eikar().with_file(
            "Mules/SharedStashHardCoreV2.d2i",
            Ok(include_bytes!("../../../../testdata/saves/SharedStashHardCoreV2.d2i").to_vec()),
            2,
        );
        let mut cache = SaveCache::default();
        let mut scan = |store: &FakeStore| {
            let (snapshot, logged) =
                captured(|| cached_scan(store, Path::new(SAVES), ENGLISH, &mut cache));
            let warnings: Vec<String> = logged
                .into_iter()
                .filter(|(level, _)| *level == Level::WARN)
                .map(|(_, message)| message)
                .collect();
            (snapshot, warnings)
        };
        let warning = "Shared stash ignored in the archive folder Mules: \
                       SharedStashHardCoreV2.d2i (the game only keeps shared stashes in the saves \
                       folder)";
        let (snapshot, warnings) = scan(&with);
        assert_eq!(warnings, [warning]);
        // neither listed, nor its items, nor a save of another mode
        assert_eq!(owners(&snapshot), (vec!["/Eikar"], vec![]));
        assert!(
            snapshot
                .items
                .iter()
                .all(|item| item.record.owner_id == "/Eikar")
        );
        assert_eq!(snapshot.game_modes, [GameMode::default()]);
        assert_eq!(snapshot.folders[1], folder("Mules", "Mules", 0));
        assert!(
            snapshot
                .signatures
                .iter()
                .all(|signature| signature.owner_id == "/Eikar")
        );
        // logged once while it lies there, again once it came back
        assert_eq!(scan(&with).1, Vec::<String>::new());
        assert_eq!(scan(&without).1, Vec::<String>::new());
        assert_eq!(scan(&with).1, [warning]);
    }

    #[tag(integration)]
    #[test]
    fn a_classic_character_is_ignored_wherever_it_lies_and_logged_once_while_it_lies_there() {
        let eikar =
            || FakeStore::new(&[], &["Mules"]).with_file("Eikar.d2s", Ok(EIKAR.to_vec()), 1);
        let without = eikar();
        let with = eikar()
            .with_file(
                "TestClassic.d2s",
                Ok(include_bytes!("../../../../testdata/saves/TestClassic.d2s").to_vec()),
                2,
            )
            .with_file(
                "Mules/TestClassicHC.d2s",
                Ok(include_bytes!("../../../../testdata/saves/TestClassicHC.d2s").to_vec()),
                3,
            );
        let mut cache = SaveCache::default();
        let mut scan = |store: &FakeStore| {
            let ((snapshot, characters), logged) = captured(|| {
                scan_saves_and_characters(
                    store,
                    &FakeClock::new(1000, 25),
                    &settings_of(Path::new(SAVES), ENGLISH, MiscItems::Hidden),
                    &mut cache,
                )
            });
            let warnings: Vec<String> = logged
                .into_iter()
                .filter(|(level, _)| *level == Level::WARN)
                .map(|(_, message)| message)
                .collect();
            (snapshot, characters, warnings)
        };
        let warnings = [
            "Classic character ignored in the saves folder: TestClassic.d2s (Classic is not \
             supported)",
            "Classic character ignored in the archive folder Mules: TestClassicHC.d2s (Classic \
             is not supported)",
        ];
        let (snapshot, characters, logged) = scan(&with);
        assert_eq!(logged, warnings);
        // neither listed, nor its items, nor a save of another mode, nor a namesake
        assert_eq!(owners(&snapshot), (vec!["/Eikar"], vec![]));
        assert!(
            snapshot
                .items
                .iter()
                .all(|item| item.record.owner_id == "/Eikar")
        );
        assert_eq!(snapshot.game_modes, [GameMode::default()]);
        assert_eq!(
            snapshot.folders,
            [
                folder("", "Active characters", 1),
                folder("Mules", "Mules", 0)
            ]
        );
        assert!(
            snapshot
                .signatures
                .iter()
                .all(|signature| signature.owner_id == "/Eikar")
        );
        assert_eq!(
            characters,
            [OwnerId {
                folder: String::new(),
                name: "Eikar".to_owned()
            }]
        );
        // logged once while it lies there, again once it came back
        assert_eq!(scan(&with).2, Vec::<String>::new());
        assert_eq!(scan(&without).2, Vec::<String>::new());
        assert_eq!(scan(&with).2, warnings);
    }

    #[tag(integration)]
    #[test]
    fn a_second_scan_takes_the_unchanged_saves_from_the_cache() {
        let store = eikar_and_stash();
        let mut cache = SaveCache::default();
        let first = cached_scan(&store, Path::new(SAVES), ENGLISH, &mut cache);
        cache.take_stats();
        let (second, logged) =
            captured(|| cached_scan(&store, Path::new(SAVES), ENGLISH, &mut cache));
        assert_eq!(logged.len(), 1);
        assert_eq!(
            cache.take_stats(),
            CacheStats {
                reread: 0,
                from_cache: 2
            }
        );
        assert_eq!(
            (second.characters, second.stashes, second.items),
            (first.characters, first.stashes, first.items)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_save_moved_between_two_scans_is_taken_from_the_cache_and_a_deleted_one_forgotten() {
        let mut cache = SaveCache::default();
        let before = FakeStore::new(&[], &["Mules"])
            .with_file("Toto.d2s", Ok(vec![0; 8]), 1)
            .with_file("Lea.d2s", Ok(vec![0; 8]), 1);
        cached_scan(&before, Path::new(SAVES), ENGLISH, &mut cache);
        let moved = FakeStore::new(&[], &["Mules"]).with_file("Mules/Toto.d2s", Ok(vec![0; 8]), 1);
        let (_, logged) = captured(|| cached_scan(&moved, Path::new(SAVES), ENGLISH, &mut cache));
        assert_eq!(logged.len(), 1);
        cache.take_stats();
        // Lea, deleted, was forgotten: back, it is a new save; Toto, moved back, is found again
        let (_, logged) = captured(|| cached_scan(&before, Path::new(SAVES), ENGLISH, &mut cache));
        assert_eq!(
            logged[..2],
            [
                (
                    Level::WARN,
                    "Character Lea read again (new) in 25 ms: unreadable (save signature 0xaa55aa55 expected, found 0x00000000)"
                        .to_owned()
                ),
                (
                    Level::DEBUG,
                    "Analysis of saves in 75 ms: 2 characters, 0 items".to_owned()
                )
            ]
        );
        assert_eq!(
            cache.take_stats(),
            CacheStats {
                reread: 1,
                from_cache: 1
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn a_save_that_cannot_be_read_is_a_store_error_read_again_at_each_scan() {
        let mut cache = SaveCache::default();
        let store = FakeStore::new(&[], &[])
            .with_file("Azula.d2s", Err("locked"), 1)
            .with_file("ModernShared.d2i", Err("locked"), 1);
        for _ in 0..2 {
            let snapshot = cached_scan(&store, Path::new(SAVES), ENGLISH, &mut cache);
            assert!(matches!(
                (&snapshot.characters[0].error, &snapshot.stashes[0].error),
                (Some(SaveError::Store(_)), Some(SaveError::Store(_)))
            ));
        }
        assert!(cache.begin_scan());
    }
}
