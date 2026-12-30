//! Saves as listed and detailed: characters, shared stashes, their occupied cells, folders.

use d2r_core::mercenary_identity::MercenaryIdentity;
use d2r_core::placement::attributes::WeaponSet;
use d2r_core::scan_labels::Location;
use d2r_core::statistics::SkillLevel;
use d2r_core::statistics::skills::CharacterSkill;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::skills_and_classes::SkillElement;
use serde::Serialize;

use crate::save_store::SaveError;
use crate::scan::auras_dto::AuraOption;
use crate::scan::items_dto::ItemRecord;
use crate::scan::quests_dto::QuestAct;
use crate::scan::skills_dto::{SkillNames, SkillTrees};
use crate::scan::statistics_dto::{CharacterStats, MercenaryStats, SourceLine};
use crate::scan::timed_skills_dto::serialize_weapon_set;
use crate::time::timestamp::Timestamp;

/// A character, as listed.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterInfo {
    /// `<folder>/<name>`, the folder empty for the active characters.
    pub id: String,
    /// Name of the save file, without its extension.
    pub name: String,
    /// Archive folder, empty for the active characters.
    pub folder: String,
    /// The character lies in an archive folder.
    pub archived: bool,
    /// Class identifier, -1 if the file could not be read.
    pub class_id: i32,
    /// Name of the class in the interface language, `?` if unknown.
    pub class_name: String,
    /// Character level.
    pub level: u8,
    /// Hardcore character.
    pub hardcore: bool,
    /// The character has died.
    pub dead: bool,
    /// Ladder character.
    pub ladder: bool,
    /// 1 classic, 2 Lord of Destruction, 3 Reign of the Warlock.
    pub game_version: u8,
    /// Name of the game version, empty when unknown.
    pub game_version_label: String,
    /// Kind of game of the game version, none when the save could not be read: with
    /// `hardcore`, the mode of the character.
    pub game_kind: Option<GameKind>,
    /// Save format version.
    pub save_version: u32,
    /// Date of the last modification of the save.
    pub last_modified: Timestamp,
    /// Gold carried.
    pub gold: u32,
    /// Gold in the personal stash.
    pub stash_gold: u32,
    /// Number of listed items.
    pub item_count: usize,
    /// Names of the files of the character, filters excluded.
    pub files: Vec<String>,
    /// Why the save, or its items, could not be read.
    pub error: Option<SaveError>,
    /// The character has a Horadric Cube in its inventory or its personal stash.
    pub has_cube: bool,
    /// The character has a mercenary (hired, alive or dead).
    pub has_mercenary: bool,
    /// The other folders of the saves that hold a save (`.d2s`) of a character of the same
    /// name, compared regardless of case: the active characters are the folder `""`, then the
    /// archive folders in the order of the scan (by lower case name). Empty when the name is
    /// unique, and for the characters of a dated backup.
    pub homonym_folders: Vec<String>,
}

/// A shared stash, as listed.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StashInfo {
    /// `<folder>/<file name>`, the folder empty for the active stashes.
    pub id: String,
    /// Name of the stash in the interface language (mode and format).
    pub name: String,
    /// Name of the file.
    pub file: String,
    /// Kind of game of the stash, read from its file name: with `hardcore`, its mode.
    pub game_kind: GameKind,
    /// Hardcore stash, read from its file name.
    pub hardcore: bool,
    /// Date of the last modification of the file.
    pub last_modified: Timestamp,
    /// Tabs shown: the normal ones, plus Runes / Gems / Materials with a materials tab.
    pub tab_count: u32,
    /// Number of listed items.
    pub item_count: usize,
    /// Why the file, or the items of one of its tabs, could not be read.
    pub error: Option<SaveError>,
    /// Normal tabs, empty ones included.
    pub normal_tabs: u32,
    /// Modern stash with a materials tab (Runes / Gems / Materials shown even empty).
    pub materials_tab: bool,
    /// Gold of all the tabs.
    pub gold: u64,
    /// Runes: a stack of the materials tab counts its quantity, an item of a normal tab one.
    pub runes: u64,
    /// Gems, counted like the runes.
    pub gems: u64,
    /// Materials of the materials tab, by quantity.
    pub materials: u64,
    /// Unique items, all tabs.
    pub uniques: u64,
    /// Set items, all tabs.
    pub sets: u64,
    /// Runewords, all tabs.
    pub runewords: u64,
}

/// Detail of a character. `hidden_items`: its hidden items (miscellaneous items, while the
/// setting hides them) of its inventory, personal stash, cube and equipment, served for the
/// layouts only (never listed nor counted). `hidden_cells`: the cells of the grids they take,
/// and those of the items the scan ignores, so that the free space stays right. `inventory_carry_conflicts`: the
/// limited uniques its inventory holds more than once (RG-DEP-02), to warn of them.
/// `experience`: its experience and the experience of its level and of the next one.
/// `stats` and `mercenary_stats`: its statistics and those of its mercenary (EF-PERS-08,
/// EF-PERS-09). `quests`: its quests and waypoints by act (RG-QUE-01). `skills`: its skill
/// trees and the skills its items give outside its class. `auras`: the auras that a user can
/// switch on; the values with the skills count those of the choice asked for, or
/// those of the default choice (`AuraChoice::by_default`).
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterDetail {
    /// The character.
    pub character: CharacterInfo,
    /// Its listed items.
    pub items: Vec<ItemRecord>,
    /// Cells of its grids taken by its hidden items and by the items the scan ignores.
    pub hidden_cells: Vec<OccupiedCells>,
    /// The hidden items of its inventory, personal stash, cube and equipment, for the layouts.
    pub hidden_items: Vec<ItemRecord>,
    /// Groups of limited uniques held more than than once in its inventory, empty if none.
    pub inventory_carry_conflicts: Vec<CarryConflict>,
    /// Its experience, none when its save could not be read.
    pub experience: Option<CharacterExperience>,
    /// The weapon set in hand at its last save, 1 or 2 as the tabs of the game; 1 when its save
    /// could not be read.
    #[serde(serialize_with = "serialize_weapon_set")]
    pub weapon_set_in_hand: WeaponSet,
    /// Its statistics, all 0 when its save could not be read.
    pub stats: CharacterStats,
    /// The statistics of its mercenary, none without a mercenary of known type and
    /// experience.
    pub mercenary_stats: Option<MercenaryStats>,
    /// Its mercenary as the game names it, in the interface language; none without a
    /// mercenary or with a type unknown to the game.
    pub mercenary: Option<MercenaryInfo>,
    /// Its quests and waypoints, the five acts in order; empty when its save could not be
    /// read.
    pub quests: Vec<QuestAct>,
    /// Its skill trees and the skills its items give outside its class; both empty when its
    /// save could not be read.
    pub skills: SkillTrees,
    /// The auras that act on it or on its mercenary; empty when its save could not be read.
    pub auras: Vec<AuraOption>,
}

/// The experience of a character, with the experience that reaches its level and the next one
/// (`experience.txt`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterExperience {
    /// Its experience.
    pub experience: u32,
    /// Experience that reaches its level.
    pub level_experience: u64,
    /// Experience that reaches its next level, none at the highest level.
    pub next_level_experience: Option<u64>,
}

/// The mercenary of a character: name, type and experience.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MercenaryInfo {
    /// Its name, `?` if its name number is past the names of its type.
    pub name: String,
    /// Its kind: Rogue Scout, Desert Mercenary, Iron Wolf or Barbarian.
    pub kind: String,
    /// Act where it is hired, 1 to 5.
    pub act: u8,
    /// Difficulty where it is hired: 1 Normal, 2 Nightmare, 3 Hell.
    pub difficulty: u8,
    /// Name of the skill that sets its variant apart, empty if its type has none.
    pub variant: String,
    /// Language-independent identifier of that skill (its `skill` in `skills.txt`: Holy
    /// Freeze, Fire Arrow, Stun…), empty if its type has none.
    pub variant_skill: String,
    /// Base level of that skill, from its type at its level; 0 if its type has none.
    pub variant_skill_level: i64,
    /// Level of that skill with the items it wears (+ all skills, + that skill); 0 if its
    /// type has none.
    pub variant_skill_level_with_items: i64,
    /// Parts of the level with the items: the base level, then each item or set bonus that
    /// raises it, adding up to it; empty if its type has none.
    pub variant_skill_level_sources: Vec<SourceLine>,
    /// The auras the items it wears give when equipped, sorted by skill identifier; empty
    /// without one.
    pub auras: Vec<MercenaryAura>,
    /// It is dead.
    pub dead: bool,
    /// Its level.
    pub level: u8,
    /// Its experience.
    pub experience: u32,
    /// Experience that reaches its level.
    pub level_experience: u64,
    /// Experience that reaches its next level, none at the highest level.
    pub next_level_experience: Option<u64>,
}

/// An aura the items the mercenary wears give when equipped (`item_aura`).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MercenaryAura {
    /// Language-independent identifier of the aura (its `skill` in `skills.txt`), for its
    /// icon; empty if the skill is unknown.
    pub skill: String,
    /// Name of the aura in the item language, `?` if the skill is unknown.
    pub name: String,
    /// Its damage element (`EType` of `skills.txt`), null without one or for an unknown
    /// skill.
    pub element: Option<SkillElement>,
    /// Its level: the levels the items give, added up.
    pub level: i64,
    /// One line per item that gives it, adding up to its level.
    pub sources: Vec<SourceLine>,
}

impl MercenaryAura {
    /// The aura `aura` of the API, named by `names`.
    pub fn new(aura: CharacterSkill, names: &SkillNames<'_>) -> Self {
        MercenaryAura {
            skill: names
                .skills
                .skill(aura.skill_id)
                .map_or_else(String::new, |skill| skill.skill.clone()),
            name: names.skill(aura.skill_id),
            element: names.skills.skill_element(aura.skill_id),
            level: aura.level.with_items,
            sources: names.sources.lines(aura.level.detail),
        }
    }
}

impl MercenaryInfo {
    /// The mercenary of the API: its identity `identity`, the level `skill_level` of its
    /// variant skill (the default level, 0 without parts, if its type has none) and the auras
    /// `auras` of its items, named by `names`.
    pub fn new(
        identity: MercenaryIdentity,
        skill_level: SkillLevel,
        auras: Vec<CharacterSkill>,
        names: &SkillNames<'_>,
    ) -> Self {
        MercenaryInfo {
            name: identity.name,
            kind: identity.kind,
            act: identity.act,
            difficulty: identity.difficulty,
            variant: identity.variant,
            variant_skill: identity.variant_skill,
            variant_skill_level: skill_level.base,
            variant_skill_level_with_items: skill_level.with_items,
            variant_skill_level_sources: names.sources.lines(skill_level.detail),
            auras: auras
                .into_iter()
                .map(|aura| MercenaryAura::new(aura, names))
                .collect(),
            dead: identity.dead,
            level: identity.level,
            experience: identity.experience,
            level_experience: identity.level_experience,
            next_level_experience: identity.next_level_experience,
        }
    }
}

/// Items of the inventory of a character that share a `carry1` group of the game (Gheed's
/// Fortune, Annihilus, Hellfire Torch, sunder charms): the game allows one of each group.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CarryConflict {
    /// Identifiers of the items ([`ItemRecord::id`]), in their order in the save.
    pub item_ids: Vec<String>,
}

/// Rectangle of cells taken in a grid (`location`: inventory, stash, cube of a character; a
/// normal tab of a shared stash) by a hidden item.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OccupiedCells {
    /// Code of the base of the item that takes the cells (`hp5`, `rvl`…).
    pub code: String,
    /// The grid, written as its key.
    pub location: Location,
    /// Column of the top left cell.
    pub x: u16,
    /// Row of the top left cell.
    pub y: u16,
    /// Width, in cells.
    pub width: u32,
    /// Height, in cells.
    pub height: u32,
}

/// Detail of a shared stash (`GET /api/stash`): its listed items, and the hidden items of its
/// normal tabs with the cells they take, for the layouts (never listed nor counted). An
/// unknown stash has three empty lists.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StashDetail<'a> {
    /// Its listed items.
    pub items: Vec<&'a ItemRecord>,
    /// Cells of its normal tabs taken by its hidden items and by the items the scan ignores.
    pub hidden_cells: &'a [OccupiedCells],
    /// The hidden items of its normal tabs, for the layouts.
    pub hidden_items: &'a [ItemRecord],
}

/// A save folder: the root (active characters) or an archive folder.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderInfo {
    /// Name of the archive folder, empty for the root.
    pub name: String,
    /// Label: the name of the folder, or « active characters » in the interface language.
    pub label: String,
    /// The folder is the root.
    pub active: bool,
    /// Number of characters of the folder listed in the mode shown: those of the mode shown,
    /// and those whose file could not be read.
    pub character_count: usize,
    /// The folder holds saves of other game modes (characters, or shared stashes of the saves
    /// folder; a shared stash of an archive folder is ignored): it cannot be deleted, even with
    /// no character listed.
    pub holds_other_modes: bool,
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use d2r_core::placement::attributes::WeaponSet;
    use d2r_core::scan_labels::Location;
    use d2r_core::statistics::skills::CharacterSkill;
    use d2r_core::statistics::{Contribution, SkillLevel, Source};
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language;
    use d2r_game_data::skills_and_classes::{SkillElement, SkillsAndClasses};
    use d2r_game_data::string_table::StringTable;
    use d2r_save::error::ReadError;
    use d2r_test_tag::tag;

    use super::{
        CarryConflict, CharacterDetail, CharacterExperience, CharacterInfo, FolderInfo,
        MercenaryAura, MercenaryInfo, OccupiedCells, StashInfo,
    };
    use crate::save_store::{SaveError, SaveStoreError};
    use crate::scan::items_dto::tests::rune;
    use crate::scan::skills_dto::{SkillNames, SkillTrees};
    use crate::scan::statistics_dto::tests::NAMES;
    use crate::scan::statistics_dto::{CharacterStats, SourceKind, SourceLine, SourceNames};
    use crate::time::timestamp::Timestamp;

    fn info(error: Option<SaveError>) -> CharacterInfo {
        CharacterInfo {
            id: "Mules/Azula".to_owned(),
            name: "Azula".to_owned(),
            folder: "Mules".to_owned(),
            archived: true,
            class_id: 7,
            class_name: "Warlock".to_owned(),
            level: 95,
            hardcore: true,
            dead: false,
            ladder: true,
            game_version: 3,
            game_version_label: "Reign of the Warlock".to_owned(),
            game_kind: Some(GameKind::Warlock),
            save_version: 105,
            last_modified: Timestamp::from_millis(1_767_225_600_000),
            gold: 12,
            stash_gold: 34,
            item_count: 1,
            files: vec!["Azula.d2s".to_owned()],
            error,
            has_cube: true,
            has_mercenary: true,
            homonym_folders: vec![String::new()],
        }
    }

    const INFO: &str = r#"{"id":"Mules/Azula","name":"Azula","folder":"Mules","archived":true,"classId":7,"className":"Warlock","level":95,"hardcore":true,"dead":false,"ladder":true,"gameVersion":3,"gameVersionLabel":"Reign of the Warlock","gameKind":"rotw","saveVersion":105,"lastModified":1767225600000,"gold":12,"stashGold":34,"itemCount":1,"files":["Azula.d2s"],"error":null,"hasCube":true,"hasMercenary":true,"homonymFolders":[""]}"#;

    #[tag(unit)]
    #[test]
    fn character_information_is_written_with_the_names_of_the_api() {
        assert_eq!(
            serde_json::to_string(&info(None)).expect("serializable"),
            INFO
        );
    }

    #[tag(unit)]
    #[test]
    fn the_error_of_a_character_is_written_as_its_variant_without_text() {
        let json =
            |error| serde_json::to_value(info(Some(error))).expect("serializable")["error"].clone();
        assert_eq!(
            json(SaveError::Store(SaveStoreError::Unreadable {
                file: PathBuf::from("Azula.d2s"),
                reason: "denied".to_owned(),
            })),
            "store"
        );
        assert_eq!(
            json(SaveError::Format(ReadError::InvalidHuffmanCode)),
            "format"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_character_detail_is_written_with_the_names_of_the_api() {
        let record = rune();
        let item = serde_json::to_string(&record).expect("serializable");
        let stats = serde_json::to_string(&CharacterStats::default()).expect("serializable");
        let detail = CharacterDetail {
            character: info(None),
            items: vec![record],
            hidden_cells: Vec::new(),
            hidden_items: vec![rune()],
            inventory_carry_conflicts: vec![CarryConflict {
                item_ids: vec!["Mules/Azula#2".to_owned(), "Mules/Azula#5".to_owned()],
            }],
            experience: Some(CharacterExperience {
                experience: 2_494_362_172,
                level_experience: 2_492_671_933,
                next_level_experience: None,
            }),
            weapon_set_in_hand: WeaponSet::Second,
            stats: CharacterStats::default(),
            mercenary_stats: None,
            mercenary: None,
            quests: Vec::new(),
            skills: SkillTrees::default(),
            auras: Vec::new(),
        };
        assert_eq!(
            serde_json::to_string(&detail).expect("serializable"),
            format!(
                r#"{{"character":{INFO},"items":[{item}],"hiddenCells":[],"hiddenItems":[{item}],"inventoryCarryConflicts":[{{"itemIds":["Mules/Azula#2","Mules/Azula#5"]}}],"experience":{{"experience":2494362172,"levelExperience":2492671933,"nextLevelExperience":null}},"weaponSetInHand":2,"stats":{stats},"mercenaryStats":null,"mercenary":null,"quests":[],"skills":{{"trees":[],"itemSkills":[],"bonuses":[[],[]]}},"auras":[]}}"#
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_mercenary_is_written_with_the_names_of_the_api() {
        let mercenary = MercenaryInfo {
            name: "Alhizeer".to_owned(),
            kind: "Desert Mercenary".to_owned(),
            act: 2,
            difficulty: 3,
            variant: "Holy Freeze".to_owned(),
            variant_skill: "Holy Freeze".to_owned(),
            variant_skill_level: 16,
            variant_skill_level_with_items: 16,
            variant_skill_level_sources: vec![SourceLine {
                kind: SourceKind::Base,
                name: None,
                item_id: None,
                pieces: None,
                level: None,
                origin: None,
                passive_aura_points: None,
                value: 16,
            }],
            auras: vec![MercenaryAura {
                skill: "Concentration".to_owned(),
                name: "Concentration".to_owned(),
                element: None,
                level: 20,
                sources: vec![SourceLine {
                    kind: SourceKind::Item,
                    name: Some("Pride".to_owned()),
                    item_id: Some("/Valhara#45".to_owned()),
                    pieces: None,
                    level: None,
                    origin: None,
                    passive_aura_points: None,
                    value: 20,
                }],
            }],
            dead: false,
            level: 94,
            experience: 110_609_912,
            level_experience: 109_124_600,
            next_level_experience: None,
        };
        assert_eq!(
            serde_json::to_string(&mercenary).expect("serializable"),
            r#"{"name":"Alhizeer","kind":"Desert Mercenary","act":2,"difficulty":3,"variant":"Holy Freeze","variantSkill":"Holy Freeze","variantSkillLevel":16,"variantSkillLevelWithItems":16,"variantSkillLevelSources":[{"kind":"base","name":null,"itemId":null,"pieces":null,"value":16}],"auras":[{"skill":"Concentration","name":"Concentration","element":null,"level":20,"sources":[{"kind":"item","name":"Pride","itemId":"/Valhara#45","pieces":null,"value":20}]}],"dead":false,"level":94,"experience":110609912,"levelExperience":109124600,"nextLevelExperience":null}"#
        );
    }

    /// The aura `skill_id` given by the item at index 3, at level 5, named in French.
    fn aura_in_french(skill_id: i32) -> MercenaryAura {
        let item = |index: usize| format!("item {index}");
        let item_id = |index: usize| format!("#{index}");
        MercenaryAura::new(
            CharacterSkill {
                skill_id,
                level: SkillLevel {
                    base: 0,
                    with_items: 5,
                    detail: vec![Contribution {
                        source: Source::Item { index: 3 },
                        value: 5,
                    }],
                },
            },
            &SkillNames {
                skills: SkillsAndClasses::game(GameKind::Warlock),
                strings: StringTable::game(),
                language: Language::Fr,
                sources: &SourceNames {
                    item: &item,
                    item_id: &item_id,
                    // an aura has no set source: a function, no closure line left unrun
                    set: &str::to_owned,
                    ..NAMES
                },
            },
        )
    }

    #[tag(unit)]
    #[test]
    fn an_aura_of_the_mercenary_is_named_in_the_item_language_with_its_items() {
        assert_eq!(
            aura_in_french(114),
            MercenaryAura {
                skill: "Holy Freeze".to_owned(),
                name: "Immobilisation sacrée".to_owned(),
                element: Some(SkillElement::Cold),
                level: 5,
                sources: vec![SourceLine {
                    kind: SourceKind::Item,
                    name: Some("item 3".to_owned()),
                    item_id: Some("#3".to_owned()),
                    pieces: None,
                    level: None,
                    origin: None,
                    passive_aura_points: None,
                    value: 5,
                }],
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn an_aura_of_the_mercenary_without_an_element_has_none() {
        // Conviction
        assert_eq!(aura_in_french(123).element, None);
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_aura_of_the_mercenary_has_no_identifier() {
        let aura = aura_in_french(-1);
        assert_eq!(
            (aura.skill.as_str(), aura.name.as_str(), aura.element),
            ("", "?", None)
        );
    }

    #[tag(unit)]
    #[test]
    fn occupied_cells_are_written_with_the_names_of_the_api() {
        let cells = OccupiedCells {
            code: "rvl".to_owned(),
            location: Location::Stash,
            x: 9,
            y: 8,
            width: 1,
            height: 2,
        };
        assert_eq!(
            serde_json::to_string(&cells).expect("serializable"),
            r#"{"code":"rvl","location":"stash","x":9,"y":8,"width":1,"height":2}"#
        );
    }

    fn stash(error: Option<SaveError>) -> StashInfo {
        StashInfo {
            id: "/ModernSharedStashSoftCoreV2.d2i".to_owned(),
            name: "Shared stash SC".to_owned(),
            file: "ModernSharedStashSoftCoreV2.d2i".to_owned(),
            game_kind: GameKind::Warlock,
            hardcore: false,
            last_modified: Timestamp::from_millis(1_767_225_600_000),
            tab_count: 8,
            item_count: 187,
            error,
            normal_tabs: 5,
            materials_tab: true,
            gold: 9_671_529,
            runes: 1505,
            gems: 2411,
            materials: 587,
            uniques: 40,
            sets: 3,
            runewords: 7,
        }
    }

    #[tag(unit)]
    #[test]
    fn stash_information_is_written_with_the_names_of_the_api() {
        // golden `api/en/stashes.json`
        assert_eq!(
            serde_json::to_string(&stash(None)).expect("serializable"),
            r#"{"id":"/ModernSharedStashSoftCoreV2.d2i","name":"Shared stash SC","file":"ModernSharedStashSoftCoreV2.d2i","gameKind":"rotw","hardcore":false,"lastModified":1767225600000,"tabCount":8,"itemCount":187,"error":null,"normalTabs":5,"materialsTab":true,"gold":9671529,"runes":1505,"gems":2411,"materials":587,"uniques":40,"sets":3,"runewords":7}"#
        );
    }

    #[tag(unit)]
    #[test]
    fn the_error_of_a_stash_is_written_as_its_variant_without_text() {
        let error = SaveError::Format(ReadError::InvalidHuffmanCode);
        assert_eq!(
            serde_json::to_value(stash(Some(error))).expect("serializable")["error"],
            "format"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_folder_is_written_with_the_names_of_the_api() {
        // golden `api/en/folders.json`
        let folder = FolderInfo {
            name: "Archive".to_owned(),
            label: "Archive".to_owned(),
            active: false,
            character_count: 1,
            holds_other_modes: false,
        };
        assert_eq!(
            serde_json::to_string(&folder).expect("serializable"),
            r#"{"name":"Archive","label":"Archive","active":false,"characterCount":1,"holdsOtherModes":false}"#
        );
    }
}
