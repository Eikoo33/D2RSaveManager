//! Bodies read from a snapshot of the saves: each owns the snapshot (or the detail) it reads,
//! and builds its borrowed view only as it is serialized, so that a handler can return it
//! without copying what it serves.

use std::sync::Arc;

use d2r_app::scan::read_queries;
use d2r_app::scan::saves_dto::{CharacterDetail, CharacterInfo};
use d2r_app::scan::snapshot::Snapshot;
use d2r_game_data::language::Language;
use serde::{Serialize, Serializer};

use super::saves::{CharacterDetailView, CharacterView, StashView};

/// The folders of a snapshot (`GET /api/folders`, and the archiving routes).
pub(crate) struct Folders(pub Arc<Snapshot>);

impl Serialize for Folders {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.folders.serialize(serializer)
    }
}

/// The characters of a snapshot, all of them or those of a folder (`GET /api/characters`),
/// their errors in its interface language.
pub(crate) struct Characters {
    /// The snapshot read.
    pub snapshot: Arc<Snapshot>,
    /// Folder of the characters, empty for the root; none for all of them.
    pub folder: Option<String>,
}

impl Serialize for Characters {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let language = self.snapshot.languages.ui;
        let characters = read_queries::characters(&self.snapshot, self.folder.as_deref());
        serializer.collect_seq(
            characters
                .into_iter()
                .map(|character| CharacterView::of(character, language)),
        )
    }
}

/// The characters of a dated backup (`GET /api/backup/copies/{day}/characters`), their
/// errors in `language`.
pub(crate) struct BackupCharacters {
    /// The characters served.
    pub characters: Vec<CharacterInfo>,
    /// Language of the errors.
    pub language: Language,
}

impl Serialize for BackupCharacters {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(
            self.characters
                .iter()
                .map(|character| CharacterView::of(character, self.language)),
        )
    }
}

/// The detail of a character (`GET /api/character`), the error of its character in
/// `language`.
pub(crate) struct CharacterDetailBody {
    /// The detail served.
    pub detail: CharacterDetail,
    /// Language of the error.
    pub language: Language,
}

impl Serialize for CharacterDetailBody {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        CharacterDetailView::of(&self.detail, self.language).serialize(serializer)
    }
}

/// The shared stashes of a snapshot (`GET /api/stashes`), their errors in its interface
/// language.
pub(crate) struct Stashes(pub Arc<Snapshot>);

impl Serialize for Stashes {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let language = self.0.languages.ui;
        serializer.collect_seq(
            self.0
                .stashes
                .iter()
                .map(|stash| StashView::of(stash, language)),
        )
    }
}

/// The detail of a shared stash in a snapshot (`GET /api/stash`): its listed items and its
/// hidden ones, all empty if it is unknown.
pub(crate) struct StashDetailBody {
    /// The snapshot read.
    pub snapshot: Arc<Snapshot>,
    /// Identifier of the stash.
    pub stash: String,
}

impl Serialize for StashDetailBody {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        read_queries::stash(&self.snapshot, &self.stash).serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use d2r_app::save_store::SaveError;
    use d2r_app::scan::Languages;
    use d2r_app::scan::items_dto::{ContentHash, ItemRecord, OwnerKind};
    use d2r_app::scan::saves_dto::{
        CharacterDetail, CharacterInfo, FolderInfo, OccupiedCells, StashInfo,
    };
    use d2r_app::scan::search_index::IndexedItem;
    use d2r_app::scan::skills_dto::SkillTrees;
    use d2r_app::scan::snapshot::Snapshot;
    use d2r_app::scan::statistics_dto::CharacterStats;
    use d2r_app::time::timestamp::Timestamp;
    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::placement::attributes::WeaponSet;
    use d2r_core::scan_labels::Location;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language;
    use d2r_save::error::ReadError;
    use d2r_save::item::Item;
    use d2r_test_tag::tag;
    use serde::Serialize;

    use super::{CharacterDetailBody, Characters, Folders, StashDetailBody, Stashes};
    use crate::fakes::empty_snapshot;
    use crate::views::saves::{CharacterDetailView, CharacterView, StashView};

    /// `body` as served.
    fn text(body: &impl Serialize) -> String {
        serde_json::to_string(body).unwrap()
    }

    /// A snapshot whose interface language is French.
    fn snapshot() -> Snapshot {
        let mut snapshot = empty_snapshot(PathBuf::from("C:/saves"));
        snapshot.languages = Languages {
            ui: Language::Fr,
            items: Language::En,
        };
        snapshot
    }

    /// The character `name` of `folder`, its save unreadable.
    fn character(folder: &str, name: &str) -> CharacterInfo {
        CharacterInfo {
            id: format!("{folder}/{name}"),
            name: name.to_owned(),
            folder: folder.to_owned(),
            archived: !folder.is_empty(),
            class_id: 7,
            class_name: "Warlock".to_owned(),
            level: 95,
            hardcore: false,
            dead: false,
            ladder: false,
            game_version: 3,
            game_version_label: "Reign of the Warlock".to_owned(),
            game_kind: Some(GameKind::Warlock),
            save_version: 105,
            last_modified: Timestamp::from_millis(0),
            gold: 0,
            stash_gold: 0,
            item_count: 0,
            files: Vec::new(),
            error: Some(SaveError::Format(ReadError::UnknownStat { id: 9 })),
            has_cube: false,
            has_mercenary: false,
            homonym_folders: Vec::new(),
        }
    }

    /// An item of `owner_id`, at column `x` of the inventory.
    fn item(owner_id: &str, x: u16) -> ItemRecord {
        ItemRecord {
            id: format!("{owner_id}#{x}"),
            item: ItemDescriber::game(GameKind::Warlock).describe_item(
                &Item {
                    code: "r08".to_owned(),
                    ..Item::new(0)
                },
                1,
                Language::En,
            ),
            owner_type: OwnerKind::Stash,
            owner_id: owner_id.to_owned(),
            owner_name: "Shared".to_owned(),
            owner_class: None,
            owner_class_id: None,
            folder: String::new(),
            archived: false,
            location: Location::Inventory,
            location_label: "Inventory".to_owned(),
            x,
            y: 0,
            content_hash: ContentHash(0),
            compact: false,
            duplicate_id: false,
        }
    }

    #[tag(unit)]
    #[test]
    fn the_folders_are_written_as_the_snapshot_holds_them() {
        let mut snapshot = snapshot();
        snapshot.folders = vec![FolderInfo {
            name: "Old".to_owned(),
            label: "Old".to_owned(),
            active: false,
            character_count: 2,
            holds_other_modes: false,
        }];
        let expected = text(&snapshot.folders);
        assert_eq!(text(&Folders(Arc::new(snapshot))), expected);
    }

    #[tag(unit)]
    #[test]
    fn the_characters_of_a_folder_are_written_as_their_views_in_the_interface_language() {
        let mut snapshot = snapshot();
        snapshot.characters = vec![character("", "Lydia"), character("Old", "Eikar")];
        let expected = text(&[CharacterView::of(&snapshot.characters[1], Language::Fr)]);
        let snapshot = Arc::new(snapshot);
        let all = text(&Characters {
            snapshot: snapshot.clone(),
            folder: None,
        });
        assert!(all.starts_with(r#"[{"id":"/Lydia""#), "{all}");
        let old = Characters {
            snapshot,
            folder: Some("Old".to_owned()),
        };
        assert_eq!(text(&old), expected);
        assert!(expected.contains("Statistique inconnue"), "{expected}");
    }

    #[tag(unit)]
    #[test]
    fn the_detail_of_a_character_is_written_as_its_view() {
        let detail = CharacterDetail {
            character: character("", "Lydia"),
            items: vec![item("/Lydia", 1)],
            hidden_cells: vec![OccupiedCells {
                code: "hp5".to_owned(),
                location: Location::Inventory,
                x: 1,
                y: 2,
                width: 1,
                height: 3,
            }],
            hidden_items: Vec::new(),
            inventory_carry_conflicts: Vec::new(),
            experience: None,
            weapon_set_in_hand: WeaponSet::Second,
            stats: CharacterStats::default(),
            mercenary_stats: None,
            mercenary: None,
            quests: Vec::new(),
            skills: SkillTrees::default(),
            auras: Vec::new(),
        };
        let expected = text(&CharacterDetailView::of(&detail, Language::Fr));
        let body = CharacterDetailBody {
            detail,
            language: Language::Fr,
        };
        assert_eq!(text(&body), expected);
    }

    /// A shared stash of the root, unreadable.
    fn stash(file: &str) -> StashInfo {
        StashInfo {
            id: format!("/{file}"),
            name: "Softcore".to_owned(),
            file: file.to_owned(),
            game_kind: GameKind::Warlock,
            hardcore: false,
            last_modified: Timestamp::from_millis(0),
            tab_count: 7,
            item_count: 0,
            error: Some(SaveError::Format(ReadError::UnknownStat { id: 9 })),
            normal_tabs: 4,
            materials_tab: true,
            gold: 0,
            runes: 0,
            gems: 0,
            materials: 0,
            uniques: 0,
            sets: 0,
            runewords: 0,
        }
    }

    #[tag(unit)]
    #[test]
    fn the_stashes_are_written_as_their_views_in_the_interface_language() {
        let mut snapshot = snapshot();
        snapshot.stashes = vec![stash("A.d2i"), stash("B.d2i")];
        let expected = text(
            &snapshot
                .stashes
                .iter()
                .map(|stash| StashView::of(stash, Language::Fr))
                .collect::<Vec<_>>(),
        );
        assert_eq!(text(&Stashes(Arc::new(snapshot))), expected);
    }

    #[tag(unit)]
    #[test]
    fn the_detail_of_a_stash_is_its_items_and_its_hidden_ones_in_the_snapshot_it_owns() {
        let mut snapshot = snapshot();
        let (mine, other, hidden) = (item("/A.d2i", 1), item("/A.d2i", 2), item("/A.d2i", 3));
        let cells = OccupiedCells {
            code: "hp5".to_owned(),
            location: Location::StashTab(2),
            x: 1,
            y: 2,
            width: 1,
            height: 1,
        };
        let expected = format!(
            r#"{{"items":{},"hiddenCells":[{{"code":"hp5","location":"stash-tab-2","x":1,"y":2,"width":1,"height":1}}],"hiddenItems":{}}}"#,
            text(&[&mine]),
            text(&[&hidden])
        );
        snapshot.items = vec![IndexedItem::new(mine), IndexedItem::new(other)];
        snapshot.items[1].record.owner_id = "/B.d2i".to_owned();
        snapshot
            .hidden_cells
            .insert("/A.d2i".to_owned(), vec![cells]);
        snapshot
            .hidden_items
            .insert("/A.d2i".to_owned(), vec![hidden]);
        let body = StashDetailBody {
            snapshot: Arc::new(snapshot),
            stash: "/A.d2i".to_owned(),
        };
        assert_eq!(text(&body), expected);
    }
}
