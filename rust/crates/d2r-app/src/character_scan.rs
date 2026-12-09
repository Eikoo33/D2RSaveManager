//! Scan of a character (port of `SaveLibrary.scanCharacter`): its `.d2s` read through the
//! `SaveStore` port, its information, and its items described and located.

use std::path::{Path, PathBuf};

use d2r_core::codec_tables::Category;
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::language::Language;
use d2r_core::save_files::base_name;
use d2r_core::scan_labels::{Location, character_location, game_version_label};
use d2r_core::string_table::StringTable;
use d2r_save::character::{Character, read_d2s};
use d2r_save::error::ReadError;
use d2r_save::item::Item;
use serde::{Serialize, Serializer};

use crate::models::{CharacterDetail, CharacterInfo, ItemRecord, OccupiedCells};
use crate::save_files::{equals_ignore_case, file_name};
use crate::save_store::{FileMetadata, SaveStore, SaveStoreError};

/// Languages of a scan: of the interface (locations, classes) and of the items.
#[derive(Clone, Copy, Debug)]
pub struct Languages {
    /// Language of the interface.
    pub ui: Language,
    /// Language of the item descriptions.
    pub items: Language,
}

/// Why a character, or its items, could not be read.
#[derive(Debug, PartialEq)]
pub enum CharacterError {
    /// The file could not be read.
    Store(SaveStoreError),
    /// The content is not a readable save, or one of its items is not readable.
    Format(ReadError),
}

/// An error is written as its variant (`store`, `format`), without text: the message is
/// written by the inbound adapters, in their language.
impl Serialize for CharacterError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let (index, variant) = match self {
            CharacterError::Store(_) => (0, "store"),
            CharacterError::Format(_) => (1, "format"),
        };
        serializer.serialize_unit_variant("CharacterError", index, variant)
    }
}

/// Scans the character saved in `file`, of the archive `folder` (empty for the active
/// characters); `metadata` are those of the file, `folder_files` all the files of its folder.
pub fn scan_character(
    store: &dyn SaveStore,
    describer: &ItemDescriber<'_>,
    file: &Path,
    metadata: FileMetadata,
    folder: &str,
    folder_files: &[PathBuf],
    languages: Languages,
) -> CharacterDetail {
    let name = base_name(&file_name(file)).to_owned();
    let files = folder_files
        .iter()
        .map(|path| file_name(path))
        .filter(|file| {
            equals_ignore_case(base_name(file), &name)
                && file.contains('.')
                && !file.to_lowercase().ends_with(".fltr")
        })
        .collect();
    let source = Source {
        id: format!("{folder}/{name}"),
        name,
        folder: folder.to_owned(),
        files,
        last_modified: metadata.modified,
    };
    let read = store
        .read(file)
        .map_err(CharacterError::Store)
        .and_then(|bytes| read_d2s(&bytes).map_err(CharacterError::Format));
    match read {
        Ok(character) => readable(describer, source, character, languages),
        Err(error) => unreadable(source, error),
    }
}

/// What the scan knows of a character before reading its save.
struct Source {
    /// `<folder>/<name>`.
    id: String,
    name: String,
    folder: String,
    /// Names of the files of the character.
    files: Vec<String>,
    /// Date of the save, in milliseconds since 1970.
    last_modified: i64,
}

/// Detail of a character whose save could not be read: no class, no item.
fn unreadable(source: Source, error: CharacterError) -> CharacterDetail {
    CharacterDetail {
        character: CharacterInfo {
            archived: !source.folder.is_empty(),
            id: source.id,
            name: source.name,
            folder: source.folder,
            class_id: -1,
            class_name: "?".to_owned(),
            level: 0,
            hardcore: false,
            dead: false,
            ladder: false,
            expansion: false,
            game_version: 0,
            game_version_label: String::new(),
            save_version: 0,
            last_modified: source.last_modified,
            gold: 0,
            stash_gold: 0,
            item_count: 0,
            files: source.files,
            error: Some(error),
            has_mercenary: false,
        },
        items: Vec::new(),
        hidden_cells: Vec::new(),
    }
}

/// Detail of a character read from its save: its information and its listed items.
fn readable(
    describer: &ItemDescriber<'_>,
    source: Source,
    character: Character,
    languages: Languages,
) -> CharacterDetail {
    let class_name = class_name(describer.strings, character.class_id, languages.ui);
    let owner = Owner {
        source: &source,
        class_name: &class_name,
        level: i32::from(character.level).max(1),
    };
    let located = character
        .items
        .iter()
        .map(|item| (item, character_location(item)))
        .chain(fixed(&character.merc_items, Location::Mercenary))
        .chain(fixed(&character.corpse_items, Location::Corpse))
        .chain(fixed(&character.golem_items, Location::Golem));
    let mut items: Vec<ItemRecord> = located
        .enumerate()
        .map(|(number, (item, location))| {
            record(describer, &owner, number, item, location, languages)
        })
        .collect();
    let hidden_cells = items
        .iter()
        .filter(|record| {
            is_hidden(record) && matches!(record.location.as_str(), "inventory" | "stash" | "cube")
        })
        .map(|record| OccupiedCells {
            location: record.location.clone(),
            x: record.x,
            y: record.y,
            width: record.item.inv_width,
            height: record.item.inv_height,
        })
        .collect();
    items.retain(|record| !is_hidden(record));
    let info = CharacterInfo {
        archived: !source.folder.is_empty(),
        id: source.id,
        name: source.name,
        folder: source.folder,
        class_id: i32::from(character.class_id),
        class_name,
        level: character.level,
        hardcore: character.hardcore,
        dead: character.dead,
        ladder: character.ladder,
        expansion: character.expansion,
        game_version: character.game_version,
        game_version_label: game_version_label(character.game_version, languages.ui).to_owned(),
        save_version: character.version,
        last_modified: source.last_modified,
        gold: character.gold,
        stash_gold: character.stash_gold,
        item_count: items.len(),
        files: source.files,
        error: character.item_error.map(CharacterError::Format),
        has_mercenary: character.has_mercenary,
    };
    CharacterDetail {
        character: info,
        items,
        hidden_cells,
    }
}

/// Whether an item is never listed (a potion): it is neither in the detail, nor in the stashes,
/// nor in the search, nor in the counters.
fn is_hidden(record: &ItemRecord) -> bool {
    record.item.category == Category::Potion
}

/// The items of a list that all lie at `location`.
fn fixed(items: &[Item], location: Location) -> impl Iterator<Item = (&Item, Location)> {
    items.iter().map(move |item| (item, location))
}

/// Owner of the items: a character, its class name and the level at which its items are
/// described (at least 1).
struct Owner<'a> {
    source: &'a Source,
    class_name: &'a str,
    level: i32,
}

/// Record of the item numbered `number` in the file of its owner, described at the level of
/// the character; an equipped item has its slot number as its column.
fn record(
    describer: &ItemDescriber<'_>,
    owner: &Owner<'_>,
    number: usize,
    item: &Item,
    location: Location,
    languages: Languages,
) -> ItemRecord {
    let equipped = item.mode == 1;
    let source = owner.source;
    ItemRecord {
        id: format!("{}#{number}", source.id),
        item: describer.describe_item(item, owner.level, languages.items),
        owner_type: "character".to_owned(),
        owner_id: source.id.clone(),
        owner_name: source.name.clone(),
        owner_class: Some(owner.class_name.to_owned()),
        folder: source.folder.clone(),
        archived: !source.folder.is_empty(),
        location: location.key(),
        location_label: location.label(languages.ui),
        x: if equipped { item.body_location } else { item.x },
        y: if equipped { 0 } else { item.y },
    }
}

/// Keys of the class names in the strings of the game, by class identifier.
const CLASS_KEYS: [&str; 8] = [
    "Amazon",
    "Sorceress",
    "Necromancer",
    "Paladin",
    "Barbarian",
    "Druid",
    "Assassin",
    "Warlock",
];

/// Name of the class in `language`, `?` if unknown.
fn class_name(strings: &StringTable, class_id: u8, language: Language) -> String {
    CLASS_KEYS
        .get(usize::from(class_id))
        .map_or("?", |key| strings.get(key, language))
        .to_owned()
}

#[cfg(test)]
mod tests {
    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::language::Language;
    use d2r_save::error::ReadError;

    use d2r_save::character::Character;
    use d2r_save::item::{Item, ItemStat};

    use super::{CharacterError, Languages, Source, readable, scan_character};
    use crate::fake_store::{FakeStore, saves};
    use crate::models::{CharacterDetail, CharacterInfo, ItemRecord, OccupiedCells};
    use crate::save_store::{SaveStore, SaveStoreError};

    /// Defense per character level, in eighths.
    const ITEM_ARMOR_PERLEVEL: i32 = 214;

    const ENGLISH: Languages = Languages {
        ui: Language::En,
        items: Language::En,
    };

    /// Scans the character `file` of the fake store, its folder being `folder`.
    fn scan(store: &FakeStore, file: &str, folder: &str, languages: Languages) -> CharacterDetail {
        let path = saves(file);
        let folder_files = store
            .list(path.parent().expect("folder of the file"))
            .expect("listable folder");
        scan_character(
            store,
            &ItemDescriber::game(),
            &path,
            store.metadata(&path).expect("metadata"),
            folder,
            &folder_files,
            languages,
        )
    }

    #[test]
    fn an_unreadable_save_is_a_character_with_the_store_error() {
        let store = FakeStore::new(&[], &["Mules"]).with_file(
            "Mules/Azula.d2s",
            Err("access denied"),
            1_767_225_600_000,
        );
        assert_eq!(
            scan(&store, "Mules/Azula.d2s", "Mules", ENGLISH),
            CharacterDetail {
                character: CharacterInfo {
                    id: "Mules/Azula".to_owned(),
                    name: "Azula".to_owned(),
                    folder: "Mules".to_owned(),
                    archived: true,
                    class_id: -1,
                    class_name: "?".to_owned(),
                    level: 0,
                    hardcore: false,
                    dead: false,
                    ladder: false,
                    expansion: false,
                    game_version: 0,
                    game_version_label: String::new(),
                    save_version: 0,
                    last_modified: 1_767_225_600_000,
                    gold: 0,
                    stash_gold: 0,
                    item_count: 0,
                    files: vec!["Azula.d2s".to_owned()],
                    error: Some(CharacterError::Store(SaveStoreError::Unreadable {
                        file: saves("Mules/Azula.d2s"),
                        reason: "access denied".to_owned(),
                    })),
                    has_mercenary: false,
                },
                items: Vec::new(),
                hidden_cells: Vec::new(),
            }
        );
    }

    #[test]
    fn a_file_that_is_not_a_save_is_a_character_with_the_format_error() {
        let store = FakeStore::new(&[], &[]).with_file("Azula.d2s", Ok(vec![0; 8]), 0);
        let detail = scan(&store, "Azula.d2s", "", ENGLISH);
        assert_eq!(
            (
                detail.character.id,
                detail.character.archived,
                detail.character.error
            ),
            (
                "/Azula".to_owned(),
                false,
                Some(CharacterError::Format(ReadError::InvalidSignature {
                    found: 0
                }))
            )
        );
    }

    #[test]
    fn the_files_of_the_character_are_the_entries_of_its_name_with_an_extension_but_filters() {
        let store = FakeStore::new(
            &[
                "AZULA.key",
                "Azula",
                "Azula.FLTR",
                "Azula.x.d2s",
                "Azulaa.d2s",
                "Lea.d2s",
                "azula.txt",
                "Azula.fltr",
            ],
            &["Azula.old"],
        )
        .with_file("Azula.d2s", Err("locked"), 0);
        assert_eq!(
            scan(&store, "Azula.d2s", "", ENGLISH).character.files,
            ["AZULA.key", "azula.txt", "Azula.d2s", "Azula.old"]
        );
    }

    /// Reference save of a level 95 warlock, dead, with a mercenary.
    const EIKAR: &[u8] = include_bytes!("../../../testdata/saves/Eikar.d2s");

    fn eikar(folder: &str, languages: Languages) -> CharacterDetail {
        let file = if folder.is_empty() {
            "Eikar.d2s".to_owned()
        } else {
            format!("{folder}/Eikar.d2s")
        };
        let store =
            FakeStore::new(&[], &[folder]).with_file(&file, Ok(EIKAR.to_vec()), 1_767_225_600_000);
        scan(&store, &file, folder, languages)
    }

    #[test]
    fn a_readable_save_gives_the_information_of_the_character() {
        assert_eq!(
            eikar("", ENGLISH).character,
            CharacterInfo {
                id: "/Eikar".to_owned(),
                name: "Eikar".to_owned(),
                folder: String::new(),
                archived: false,
                class_id: 7,
                class_name: "Warlock".to_owned(),
                level: 95,
                hardcore: false,
                dead: true,
                ladder: false,
                expansion: true,
                game_version: 3,
                game_version_label: "Reign of the Warlock".to_owned(),
                save_version: 105,
                last_modified: 1_767_225_600_000,
                gold: 123_191,
                stash_gold: 2_500_000,
                item_count: 31,
                files: vec!["Eikar.d2s".to_owned()],
                error: None,
                has_mercenary: true,
            }
        );
    }

    /// Number, location, label, column, row and name of each record.
    fn places(items: &[ItemRecord]) -> Vec<(&str, &str, &str, i32, i32, &str)> {
        items
            .iter()
            .map(|r| {
                (
                    r.id.as_str(),
                    r.location.as_str(),
                    r.location_label.as_str(),
                    r.x,
                    r.y,
                    r.item.name.as_str(),
                )
            })
            .collect()
    }

    #[test]
    fn each_item_is_numbered_in_its_file_located_and_described_but_the_potions() {
        // like the Java golden `character-Eikar.json`: the belt potions keep their number
        assert_eq!(
            places(&eikar("", ENGLISH).items),
            [
                ("/Eikar#0", "inventory", "Inventory", 3, 1, "Flame Rift"),
                (
                    "/Eikar#1",
                    "inventory",
                    "Inventory",
                    6,
                    3,
                    "Small Charm of Good Luck"
                ),
                (
                    "/Eikar#2",
                    "inventory",
                    "Inventory",
                    3,
                    0,
                    "Amber Small Charm"
                ),
                (
                    "/Eikar#3",
                    "inventory",
                    "Inventory",
                    4,
                    0,
                    "Ruby Small Charm of Vita"
                ),
                (
                    "/Eikar#4",
                    "inventory",
                    "Inventory",
                    2,
                    0,
                    "Ruby Small Charm"
                ),
                (
                    "/Eikar#5",
                    "inventory",
                    "Inventory",
                    5,
                    0,
                    "Sapphire Small Charm"
                ),
                (
                    "/Eikar#6",
                    "inventory",
                    "Inventory",
                    6,
                    1,
                    "Amber Small Charm"
                ),
                (
                    "/Eikar#7",
                    "inventory",
                    "Inventory",
                    4,
                    1,
                    "Gheed's Fortune"
                ),
                (
                    "/Eikar#8",
                    "inventory",
                    "Inventory",
                    5,
                    1,
                    "Shimmering Grand Charm"
                ),
                (
                    "/Eikar#9",
                    "equipped",
                    "Equipped — Gloves",
                    10,
                    0,
                    "Magefist"
                ),
                (
                    "/Eikar#10",
                    "stash",
                    "Personal stash",
                    8,
                    0,
                    "Superior Dark Tome"
                ),
                (
                    "/Eikar#12",
                    "inventory",
                    "Inventory",
                    0,
                    0,
                    "Tome of Town Portal"
                ),
                (
                    "/Eikar#13",
                    "equipped",
                    "Equipped — Head",
                    1,
                    0,
                    "Harlequin Crest"
                ),
                (
                    "/Eikar#14",
                    "inventory",
                    "Inventory",
                    1,
                    0,
                    "Tome of Identify"
                ),
                ("/Eikar#15", "stash", "Personal stash", 8, 8, "War Traveler"),
                (
                    "/Eikar#16",
                    "stash",
                    "Personal stash",
                    4,
                    0,
                    "Torrid Amulet of Fortune"
                ),
                ("/Eikar#17", "inventory", "Inventory", 0, 2, "Horadric Cube"),
                ("/Eikar#18", "stash", "Personal stash", 5, 3, "Raven Noose"),
                (
                    "/Eikar#19",
                    "equipped",
                    "Equipped — Neck",
                    2,
                    0,
                    "Mara's Kaleidoscope"
                ),
                (
                    "/Eikar#20",
                    "equipped",
                    "Equipped — Right ring",
                    6,
                    0,
                    "Stone Grip"
                ),
                (
                    "/Eikar#21",
                    "equipped",
                    "Equipped — Left ring",
                    7,
                    0,
                    "Doom Turn"
                ),
                (
                    "/Eikar#22",
                    "inventory",
                    "Inventory",
                    6,
                    0,
                    "Ruby Small Charm of Fortune"
                ),
                (
                    "/Eikar#23",
                    "inventory",
                    "Inventory",
                    6,
                    2,
                    "Shimmering Small Charm"
                ),
                (
                    "/Eikar#24",
                    "equipped",
                    "Equipped — Feet",
                    9,
                    0,
                    "Sandstorm Trek"
                ),
                (
                    "/Eikar#27",
                    "equipped",
                    "Equipped — Belt",
                    8,
                    0,
                    "Arachnid Mesh"
                ),
                (
                    "/Eikar#32",
                    "stash",
                    "Personal stash",
                    7,
                    3,
                    "Sapphire Small Charm"
                ),
                (
                    "/Eikar#33",
                    "stash",
                    "Personal stash",
                    7,
                    4,
                    "Sapphire Small Charm"
                ),
                (
                    "/Eikar#34",
                    "stash",
                    "Personal stash",
                    7,
                    5,
                    "Amber Small Charm"
                ),
                (
                    "/Eikar#35",
                    "stash",
                    "Personal stash",
                    7,
                    6,
                    "Jade Small Charm"
                ),
                (
                    "/Eikar#36",
                    "equipped",
                    "Equipped — Right hand",
                    4,
                    0,
                    "Ondal's Wisdom"
                ),
                (
                    "/Eikar#37",
                    "equipped",
                    "Equipped — Left hand",
                    5,
                    0,
                    "Measured Wrath"
                ),
            ]
        );
    }

    #[test]
    fn an_item_belongs_to_its_character() {
        let item = &eikar("", ENGLISH).items[0];
        assert_eq!(
            (
                item.owner_type.as_str(),
                item.owner_id.as_str(),
                item.owner_name.as_str(),
                item.owner_class.as_deref(),
                item.folder.as_str(),
                item.archived,
            ),
            ("character", "/Eikar", "Eikar", Some("Warlock"), "", false)
        );
    }

    #[test]
    fn labels_and_class_are_in_the_interface_language_and_items_in_their_own() {
        let detail = eikar(
            "Archive",
            Languages {
                ui: Language::Fr,
                items: Language::En,
            },
        );
        let character = &detail.character;
        assert_eq!(
            (
                character.id.as_str(),
                character.folder.as_str(),
                character.archived,
                character.class_name.as_str()
            ),
            ("Archive/Eikar", "Archive", true, "Démoniste")
        );
        assert_eq!(
            places(&detail.items[9..10]),
            [(
                "Archive/Eikar#9",
                "equipped",
                "Équipé — Mains",
                10,
                0,
                "Magefist"
            )]
        );
        let item = &detail.items[0];
        assert_eq!(
            (
                item.owner_id.as_str(),
                item.owner_class.as_deref(),
                item.folder.as_str(),
                item.archived,
                item.location_label.as_str(),
            ),
            (
                "Archive/Eikar",
                Some("Démoniste"),
                "Archive",
                true,
                "Inventaire"
            )
        );
    }

    /// Scans an already read character, `/Azula`, active.
    fn azula(character: Character, languages: Languages) -> CharacterDetail {
        let source = Source {
            id: "/Azula".to_owned(),
            name: "Azula".to_owned(),
            folder: String::new(),
            files: vec!["Azula.d2s".to_owned()],
            last_modified: 0,
        };
        readable(&ItemDescriber::game(), source, character, languages)
    }

    /// Item `code` in `mode` (0 stored, 1 equipped…), body slot, column, row and store page.
    fn item(code: &str, mode: i32, body_location: i32, x: i32, y: i32, page: i32) -> Item {
        Item {
            code: code.to_owned(),
            mode,
            body_location,
            x,
            y,
            page,
            ..Item::new(0)
        }
    }

    #[test]
    fn the_items_of_the_mercenary_the_corpses_and_the_golem_follow_those_of_the_character() {
        let character = Character {
            items: vec![item("r08", 0, 0, 2, 3, 0), item("r09", 1, 3, 5, 2, 0)],
            merc_items: vec![item("r10", 1, 4, 7, 2, 0)],
            corpse_items: vec![item("r11", 0, 0, 1, 1, 0), item("r12", 1, 1, 6, 1, 0)],
            golem_items: vec![item("r13", 0, 0, 0, 0, -1)],
            ..Character::default()
        };
        assert_eq!(
            places(&azula(character, ENGLISH).items),
            [
                ("/Azula#0", "inventory", "Inventory", 2, 3, "Ral Rune"),
                ("/Azula#1", "equipped", "Equipped — Torso", 3, 0, "Ort Rune"),
                ("/Azula#2", "mercenary", "Mercenary", 4, 0, "Thul Rune"),
                ("/Azula#3", "corpse", "Corpse", 1, 1, "Amn Rune"),
                ("/Azula#4", "corpse", "Corpse", 1, 0, "Sol Rune"),
                ("/Azula#5", "golem", "Iron golem", 0, 0, "Shael Rune"),
            ]
        );
    }

    #[test]
    fn the_potions_are_not_listed_but_their_cells_in_the_grids_are_kept() {
        let character = Character {
            items: vec![
                item("hp1", 0, 0, 1, 2, 0),
                item("mp2", 2, 0, 3, 0, 0),
                item("r08", 0, 0, 4, 0, 3),
                item("hp3", 0, 0, 2, 1, 3),
                item("rvl", 0, 0, 9, 8, 4),
                item("yps", 0, 0, 0, 0, 5),
                item("vps", 4, 0, 0, 0, 0),
            ],
            merc_items: vec![item("wms", 0, 0, 5, 1, 0)],
            ..Character::default()
        };
        let detail = azula(character, ENGLISH);
        assert_eq!(
            places(&detail.items),
            [("/Azula#2", "cube", "Horadric Cube", 4, 0, "Ral Rune")]
        );
        assert_eq!(detail.character.item_count, 1);
        assert_eq!(
            detail.hidden_cells,
            [
                OccupiedCells {
                    location: "inventory".to_owned(),
                    x: 1,
                    y: 2,
                    width: 1,
                    height: 1,
                },
                OccupiedCells {
                    location: "cube".to_owned(),
                    x: 2,
                    y: 1,
                    width: 1,
                    height: 1,
                },
                OccupiedCells {
                    location: "stash".to_owned(),
                    x: 9,
                    y: 8,
                    width: 1,
                    height: 1,
                },
            ]
        );
    }

    #[test]
    fn a_character_of_level_0_has_its_items_described_at_level_1() {
        let mut cap = item("cap", 0, 0, 0, 0, 0);
        cap.stats = vec![ItemStat {
            id: ITEM_ARMOR_PERLEVEL,
            layer: 0,
            value: 16,
        }];
        let detail = azula(
            Character {
                level: 0,
                items: vec![cap],
                ..Character::default()
            },
            ENGLISH,
        );
        // 16 * 1 / 2^3 = 2
        assert_eq!(
            detail.items[0].item.properties,
            ["+2 Defense (Based on Character Level)"]
        );
        assert_eq!(detail.character.level, 0);
    }

    #[test]
    fn an_unknown_class_is_a_question_mark_and_the_game_version_is_named_in_the_interface_language()
    {
        let french = Languages {
            ui: Language::Fr,
            items: Language::Fr,
        };
        let info = |class_id, game_version| {
            let character = Character {
                class_id,
                game_version,
                ..Character::default()
            };
            let info = azula(character, french).character;
            (info.class_id, info.class_name, info.game_version_label)
        };
        assert_eq!(
            info(2, 1),
            (2, "Nécromancien".to_owned(), "Classique".to_owned())
        );
        assert_eq!(info(8, 4), (8, "?".to_owned(), String::new()));
    }

    #[test]
    fn an_item_error_is_kept_with_the_items_read_before_it() {
        let character = Character {
            items: vec![item("r08", 0, 0, 0, 0, 0)],
            item_error: Some(ReadError::EndOfFile { bit: 1234 }),
            ..Character::default()
        };
        let detail = azula(character, ENGLISH);
        assert_eq!(
            (detail.items.len(), detail.character.error),
            (
                1,
                Some(CharacterError::Format(ReadError::EndOfFile { bit: 1234 }))
            )
        );
    }
}
