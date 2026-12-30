//! Characters and shared stashes (`/api/characters`, `/api/character`, `/api/stashes`), as
//! served: the fields of the application models, their read error written as its message in
//! the interface language.

use d2r_app::error_messages::save_error_message;
use d2r_app::save_store::SaveError;
use d2r_app::scan::auras_dto::AuraOption;
use d2r_app::scan::items_dto::ItemRecord;
use d2r_app::scan::quests_dto::QuestAct;
use d2r_app::scan::saves_dto::{
    CarryConflict, CharacterDetail, CharacterExperience, CharacterInfo, MercenaryInfo,
    OccupiedCells, StashInfo,
};
use d2r_app::scan::skills_dto::SkillTrees;
use d2r_app::scan::statistics_dto::{CharacterStats, MercenaryStats};
use d2r_app::scan::timed_skills_dto::serialize_weapon_set;
use d2r_core::placement::attributes::WeaponSet;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use serde::Serialize;

/// A character, as served (`CharacterInfo`, its error as a text).
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CharacterView<'a> {
    /// `<folder>/<name>`, the folder empty for the active characters.
    pub id: &'a str,
    /// Name of the save file, without its extension.
    pub name: &'a str,
    /// Archive folder, empty for the active characters.
    pub folder: &'a str,
    /// The character lies in an archive folder.
    pub archived: bool,
    /// Class identifier, -1 if the file could not be read.
    pub class_id: i32,
    /// Name of the class in the interface language, `?` if unknown.
    pub class_name: &'a str,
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
    pub game_version_label: &'a str,
    /// Kind of game of the game version, none when the save could not be read.
    pub game_kind: Option<GameKind>,
    /// Save format version.
    pub save_version: u32,
    /// Date of the last modification of the save, in milliseconds since 1970.
    pub last_modified: i64,
    /// Gold carried.
    pub gold: u32,
    /// Gold in the personal stash.
    pub stash_gold: u32,
    /// Number of listed items.
    pub item_count: usize,
    /// Names of the files of the character, filters excluded.
    pub files: &'a [String],
    /// Message of the error that prevented reading the save or its items, if any.
    pub error: Option<String>,
    /// The character has a Horadric Cube in its inventory or its personal stash.
    pub has_cube: bool,
    /// The character has a mercenary (hired, alive or dead).
    pub has_mercenary: bool,
    /// The other folders of the saves holding a character of the same name, regardless of
    /// case (`""` for the active characters).
    pub homonym_folders: &'a [String],
}

impl<'a> CharacterView<'a> {
    /// The character `character`, the message of its error in `language`.
    pub(super) fn of(character: &'a CharacterInfo, language: Language) -> Self {
        CharacterView {
            id: &character.id,
            name: &character.name,
            folder: &character.folder,
            archived: character.archived,
            class_id: character.class_id,
            class_name: &character.class_name,
            level: character.level,
            hardcore: character.hardcore,
            dead: character.dead,
            ladder: character.ladder,
            game_version: character.game_version,
            game_version_label: &character.game_version_label,
            game_kind: character.game_kind,
            save_version: character.save_version,
            last_modified: character.last_modified.as_millis(),
            gold: character.gold,
            stash_gold: character.stash_gold,
            item_count: character.item_count,
            files: &character.files,
            error: error_text(character.error.as_ref(), language),
            has_cube: character.has_cube,
            has_mercenary: character.has_mercenary,
            homonym_folders: &character.homonym_folders,
        }
    }
}

/// Detail of a character, as served (`CharacterDetail`, the error of the character as a
/// text).
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CharacterDetailView<'a> {
    /// The character.
    pub character: CharacterView<'a>,
    /// Its listed items.
    pub items: &'a [ItemRecord],
    /// Cells of its grids taken by its hidden items.
    pub hidden_cells: &'a [OccupiedCells],
    /// Its hidden items, for the layouts.
    pub hidden_items: &'a [ItemRecord],
    /// Limited uniques held more than once in its inventory.
    pub inventory_carry_conflicts: &'a [CarryConflict],
    /// Its experience, if its save could be read.
    pub experience: Option<&'a CharacterExperience>,
    /// The weapon set in hand at its last save, 1 or 2 as the tabs of the game.
    #[serde(serialize_with = "serialize_weapon_set")]
    pub weapon_set_in_hand: WeaponSet,
    /// Its statistics.
    pub stats: &'a CharacterStats,
    /// The statistics of its mercenary, if known.
    pub mercenary_stats: Option<&'a MercenaryStats>,
    /// Its mercenary, if known.
    pub mercenary: Option<&'a MercenaryInfo>,
    /// Its quests and waypoints by act, empty if its save could not be read.
    pub quests: &'a [QuestAct],
    /// Its skill trees and the skills its items give outside its class, empty if its save
    /// could not be read.
    pub skills: &'a SkillTrees,
    /// The auras that act on it or on its mercenary, empty if its save could not be read.
    pub auras: &'a [AuraOption],
}

impl<'a> CharacterDetailView<'a> {
    /// The detail `detail`, the message of the error of its character in `language`.
    pub(super) fn of(detail: &'a CharacterDetail, language: Language) -> Self {
        CharacterDetailView {
            character: CharacterView::of(&detail.character, language),
            items: &detail.items,
            hidden_cells: &detail.hidden_cells,
            hidden_items: &detail.hidden_items,
            inventory_carry_conflicts: &detail.inventory_carry_conflicts,
            experience: detail.experience.as_ref(),
            weapon_set_in_hand: detail.weapon_set_in_hand,
            stats: &detail.stats,
            mercenary_stats: detail.mercenary_stats.as_ref(),
            mercenary: detail.mercenary.as_ref(),
            quests: &detail.quests,
            skills: &detail.skills,
            auras: &detail.auras,
        }
    }
}

/// A shared stash, as served (`StashInfo`, its error as a text).
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct StashView<'a> {
    /// `<folder>/<file name>`, the folder empty for the active stashes.
    pub id: &'a str,
    /// Name of the stash in the interface language (mode and format).
    pub name: &'a str,
    /// Name of the file.
    pub file: &'a str,
    /// Kind of game of the stash, read from its file name.
    pub game_kind: GameKind,
    /// Hardcore stash, read from its file name.
    pub hardcore: bool,
    /// Date of the last modification of the file, in milliseconds since 1970.
    pub last_modified: i64,
    /// Tabs shown: the normal ones, plus Runes / Gems / Materials with a materials tab.
    pub tab_count: u32,
    /// Number of listed items.
    pub item_count: usize,
    /// Message of the error that prevented reading the file or the items of one of its tabs,
    /// if any.
    pub error: Option<String>,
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

impl<'a> StashView<'a> {
    /// The stash `stash`, the message of its error in `language`.
    pub(super) fn of(stash: &'a StashInfo, language: Language) -> Self {
        StashView {
            id: &stash.id,
            name: &stash.name,
            file: &stash.file,
            game_kind: stash.game_kind,
            hardcore: stash.hardcore,
            last_modified: stash.last_modified.as_millis(),
            tab_count: stash.tab_count,
            item_count: stash.item_count,
            error: error_text(stash.error.as_ref(), language),
            normal_tabs: stash.normal_tabs,
            materials_tab: stash.materials_tab,
            gold: stash.gold,
            runes: stash.runes,
            gems: stash.gems,
            materials: stash.materials,
            uniques: stash.uniques,
            sets: stash.sets,
            runewords: stash.runewords,
        }
    }
}

/// The message of `error` in `language`, none without error.
fn error_text(error: Option<&SaveError>, language: Language) -> Option<String> {
    error.map(|error| save_error_message(error, language))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use d2r_app::save_store::{SaveError, SaveStoreError};
    use d2r_app::scan::auras_dto::AuraOption;
    use d2r_app::scan::items_dto::{ContentHash, ItemRecord, OwnerKind};
    use d2r_app::scan::mercenary_skills_dto::MercenarySkills;
    use d2r_app::scan::quests_dto::QuestAct;
    use d2r_app::scan::saves_dto::{
        CarryConflict, CharacterDetail, CharacterExperience, CharacterInfo, MercenaryInfo,
        OccupiedCells, StashInfo,
    };
    use d2r_app::scan::skills_dto::{SkillTree, SkillTrees};
    use d2r_app::scan::statistics_dto::{
        CharacterStats, DetailedValue, MercenaryStats, StatBreakdown, StatValues,
    };
    use d2r_app::time::timestamp::Timestamp;
    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::placement::attributes::WeaponSet;
    use d2r_core::scan_labels::Location;
    use d2r_core::statistics::auras::AuraOrigin;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language;
    use d2r_save::error::ReadError;
    use d2r_save::item::Item;
    use d2r_test_tag::tag;

    use super::{CharacterDetailView, CharacterView, StashView};

    /// An archived character, every field distinct.
    fn character(error: Option<SaveError>) -> CharacterInfo {
        CharacterInfo {
            id: "Old/Eikar".to_owned(),
            name: "Eikar".to_owned(),
            folder: "Old".to_owned(),
            archived: true,
            class_id: 4,
            class_name: "Barbarian".to_owned(),
            level: 87,
            hardcore: true,
            dead: false,
            ladder: true,
            game_version: 3,
            game_version_label: "Reign of the Warlock".to_owned(),
            game_kind: Some(GameKind::Warlock),
            save_version: 105,
            last_modified: Timestamp::from_millis(1_767_225_600_000),
            gold: 12,
            stash_gold: 345,
            item_count: 6,
            files: vec!["Eikar.d2s".to_owned(), "Eikar.key".to_owned()],
            error,
            has_cube: true,
            has_mercenary: true,
            homonym_folders: vec![String::new(), "Mules".to_owned()],
        }
    }

    #[tag(unit)]
    #[test]
    fn a_character_is_written_with_its_error_as_a_message_in_the_language_asked() {
        let info = character(Some(SaveError::Format(ReadError::UnknownStat { id: 9 })));
        assert_eq!(
            serde_json::to_string(&CharacterView::of(&info, Language::Fr)).expect("serializable"),
            r#"{"id":"Old/Eikar","name":"Eikar","folder":"Old","archived":true,"classId":4,"className":"Barbarian","level":87,"hardcore":true,"dead":false,"ladder":true,"gameVersion":3,"gameVersionLabel":"Reign of the Warlock","gameKind":"rotw","saveVersion":105,"lastModified":1767225600000,"gold":12,"stashGold":345,"itemCount":6,"files":["Eikar.d2s","Eikar.key"],"error":"Statistique inconnue : 9","hasCube":true,"hasMercenary":true,"homonymFolders":["","Mules"]}"#
        );
    }

    #[tag(unit)]
    #[test]
    fn a_character_without_error_is_written_like_the_application_models_it() {
        let info = character(None);
        assert_eq!(
            serde_json::to_string(&CharacterView::of(&info, Language::En)).expect("serializable"),
            serde_json::to_string(&info).expect("serializable")
        );
    }

    /// A Super Healing Potion of the inventory of Eikar.
    fn potion() -> ItemRecord {
        ItemRecord {
            id: "Old/Eikar#3".to_owned(),
            item: ItemDescriber::game(GameKind::Warlock).describe_item(
                &Item {
                    code: "hp5".to_owned(),
                    ..Item::new(0)
                },
                1,
                Language::En,
            ),
            owner_type: OwnerKind::Character,
            owner_id: "Old/Eikar".to_owned(),
            owner_name: "Eikar".to_owned(),
            owner_class: Some("Barbarian".to_owned()),
            owner_class_id: Some(4),
            folder: "Old".to_owned(),
            archived: true,
            location: Location::Inventory,
            location_label: "Inventory".to_owned(),
            x: 1,
            y: 2,
            content_hash: ContentHash(7),
            compact: false,
            duplicate_id: false,
        }
    }

    #[tag(unit)]
    #[test]
    fn the_detail_of_a_character_is_written_with_the_error_of_its_character_as_a_message() {
        let detail = CharacterDetail {
            character: character(Some(SaveError::Format(ReadError::UnknownStat { id: 9 }))),
            items: Vec::new(),
            hidden_cells: vec![OccupiedCells {
                code: "hp5".to_owned(),
                location: Location::Inventory,
                x: 1,
                y: 2,
                width: 1,
                height: 3,
            }],
            hidden_items: vec![potion()],
            inventory_carry_conflicts: vec![CarryConflict {
                item_ids: vec!["Old/Eikar#0".to_owned(), "Old/Eikar#4".to_owned()],
            }],
            experience: Some(CharacterExperience {
                experience: 2_494_362_172,
                level_experience: 2_492_671_933,
                next_level_experience: Some(2_717_422_497),
            }),
            weapon_set_in_hand: WeaponSet::Second,
            stats: CharacterStats {
                unused_stat_points: 5,
                ..CharacterStats::default()
            },
            mercenary_stats: Some(MercenaryStats {
                level: 94,
                base: StatValues::default(),
                equipped: StatValues::default(),
                equipped_sources: StatBreakdown::default(),
                advanced: Vec::new(),
                defense: DetailedValue::default(),
                attack_rating: DetailedValue::default(),
                damage: Some(Vec::new()),
                unusable_items: Vec::new(),
                with_skills: [None, None],
                two_weapons: None,
                skills: MercenarySkills::default(),
            }),
            mercenary: Some(MercenaryInfo {
                name: "Alhizeer".to_owned(),
                kind: "Desert Mercenary".to_owned(),
                act: 2,
                difficulty: 3,
                variant: "Holy Freeze".to_owned(),
                variant_skill: "Holy Freeze".to_owned(),
                variant_skill_level: 16,
                variant_skill_level_with_items: 16,
                variant_skill_level_sources: Vec::new(),
                auras: Vec::new(),
                dead: true,
                level: 94,
                experience: 110_609_912,
                level_experience: 109_124_600,
                next_level_experience: None,
            }),
            quests: QuestAct::all(&[[0; 27]; 3], &[[false; 39]; 3], Language::En),
            skills: SkillTrees {
                trees: vec![SkillTree {
                    name: "Demonic".to_owned(),
                    skills: Vec::new(),
                }],
                item_skills: Vec::new(),
                bonuses: Default::default(),
            },
            auras: vec![AuraOption {
                key: "mercenary:98".to_owned(),
                skill_id: 98,
                name: "Might".to_owned(),
                origin: AuraOrigin::Mercenary,
                levels: [Some(18), None],
                reaches_character: true,
                reaches_mercenary: false,
                sources: Vec::new(),
                level_sources: Vec::new(),
            }],
        };
        let character = CharacterView::of(&detail.character, Language::En);
        assert_eq!(
            serde_json::to_string(&CharacterDetailView::of(&detail, Language::En))
                .expect("serializable"),
            format!(
                r#"{{"character":{},"items":[],"hiddenCells":[{{"code":"hp5","location":"inventory","x":1,"y":2,"width":1,"height":3}}],"hiddenItems":{},"inventoryCarryConflicts":[{{"itemIds":["Old/Eikar#0","Old/Eikar#4"]}}],"experience":{{"experience":2494362172,"levelExperience":2492671933,"nextLevelExperience":2717422497}},"weaponSetInHand":2,"stats":{},"mercenaryStats":{},"mercenary":{},"quests":{},"skills":{{"trees":[{{"name":"Demonic","skills":[]}}],"itemSkills":[],"bonuses":[[],[]]}},"auras":[{{"key":"mercenary:98","skillId":98,"name":"Might","origin":"mercenary","levels":[18,null],"reachesCharacter":true,"reachesMercenary":false,"sources":[],"levelSources":[]}}]}}"#,
                serde_json::to_string(&character).expect("serializable"),
                serde_json::to_string(&detail.hidden_items).expect("serializable"),
                serde_json::to_string(&detail.stats).expect("serializable"),
                serde_json::to_string(&detail.mercenary_stats).expect("serializable"),
                serde_json::to_string(&detail.mercenary).expect("serializable"),
                serde_json::to_string(&detail.quests).expect("serializable")
            )
        );
        assert!(
            serde_json::to_string(&character)
                .expect("serializable")
                .contains(r#""error":"Unknown stat: 9""#)
        );
    }

    /// A stash, every field distinct.
    fn stash(error: Option<SaveError>) -> StashInfo {
        StashInfo {
            id: "Old/SharedStashSoftCoreV2.d2i".to_owned(),
            name: "Softcore".to_owned(),
            file: "SharedStashSoftCoreV2.d2i".to_owned(),
            game_kind: GameKind::Warlock,
            hardcore: false,
            last_modified: Timestamp::from_millis(1_767_225_600_000),
            tab_count: 7,
            item_count: 41,
            error,
            normal_tabs: 4,
            materials_tab: true,
            gold: 2_500_000,
            runes: 11,
            gems: 12,
            materials: 13,
            uniques: 14,
            sets: 15,
            runewords: 16,
        }
    }

    #[tag(unit)]
    #[test]
    fn a_stash_is_written_with_its_error_as_a_message_in_the_language_asked() {
        let info = stash(Some(SaveError::Store(SaveStoreError::Unreadable {
            file: PathBuf::from("C:/saves/Old/SharedStashSoftCoreV2.d2i"),
            reason: "locked".to_owned(),
        })));
        assert_eq!(
            serde_json::to_string(&StashView::of(&info, Language::En)).expect("serializable"),
            r#"{"id":"Old/SharedStashSoftCoreV2.d2i","name":"Softcore","file":"SharedStashSoftCoreV2.d2i","gameKind":"rotw","hardcore":false,"lastModified":1767225600000,"tabCount":7,"itemCount":41,"error":"C:/saves/Old/SharedStashSoftCoreV2.d2i: locked","normalTabs":4,"materialsTab":true,"gold":2500000,"runes":11,"gems":12,"materials":13,"uniques":14,"sets":15,"runewords":16}"#
        );
    }

    #[tag(unit)]
    #[test]
    fn a_stash_without_error_is_written_like_the_application_models_it() {
        let info = stash(None);
        assert_eq!(
            serde_json::to_string(&StashView::of(&info, Language::Fr)).expect("serializable"),
            serde_json::to_string(&info).expect("serializable")
        );
    }
}
