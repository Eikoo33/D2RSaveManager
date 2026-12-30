//! Read queries on a snapshot: the
//! characters, the detail of one, the items of an owner, the copies of a unique or of a set,
//! the counts and the revision of the status.

use std::collections::HashMap;

use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::game_mode::GameMode;
use d2r_core::search::{normalize, sort_text, spell_ligatures};

use crate::save_files::eq_ignore_case;
use crate::scan::character_scan::statistics_with;
use crate::scan::items_dto::ItemRecord;
use crate::scan::saves_dto::{CharacterDetail, CharacterInfo, StashDetail};
use crate::scan::sets_and_uniques_dto::{RunewordInfo, SetInfo, SetMember, SetOwner, UniqueInfo};
use crate::scan::sheet_choice::SheetChoice;
use crate::scan::snapshot::Snapshot;

/// What a read query did not find.
#[derive(Debug, PartialEq, Eq)]
pub enum NotFound {
    /// No character of this name in the folder asked.
    Character {
        /// The name asked.
        name: String,
    },
    /// No copy of this unique item.
    Unique {
        /// The identifier asked.
        id: i32,
    },
    /// No set of this key.
    Set {
        /// The key asked.
        key: String,
    },
    /// No copy of this runeword made in a base of this category.
    Runeword {
        /// The name asked.
        name: String,
        /// The category key asked.
        category: String,
    },
}

/// The characters of `snapshot`, only those of `folder` if one is given (the root being the
/// empty folder).
pub fn characters<'a>(snapshot: &'a Snapshot, folder: Option<&str>) -> Vec<&'a CharacterInfo> {
    snapshot
        .characters
        .iter()
        .filter(|character| folder.is_none_or(|folder| character.folder == folder))
        .collect()
}

/// The character `name` of `folder` (the root if empty), the identifier compared regardless
/// of case, with its items, its hidden items and the cells they take, and its carry conflicts.
///
/// Its values are those of the auras and of the skills of `choice`. Another choice than the default
/// one computes them again from the character the snapshot keeps: no file is read. What the
/// character does not have is ignored, and `choice` changes nothing for a save that could not be
/// read.
pub fn character(
    snapshot: &Snapshot,
    folder: &str,
    name: &str,
    choice: &SheetChoice,
) -> Result<CharacterDetail, NotFound> {
    let id = format!("{folder}/{name}");
    let info = snapshot
        .characters
        .iter()
        .find(|character| eq_ignore_case(&character.id, &id))
        .ok_or_else(|| NotFound::Character {
            name: name.to_owned(),
        })?;
    let read = snapshot.read_characters.get(&info.id).map(|read| {
        let character = read.analysis.as_ref();
        let kept = "only the characters that could be read are kept";
        (character.expect(kept), &read.bytes)
    });
    let weapon_set_in_hand = read
        .map(|(character, _)| character.weapon_set_in_hand)
        .unwrap_or_default();
    let read = read.filter(|_| *choice != SheetChoice::default());
    let (stats, mercenary_stats, auras) = match read {
        Some((character, bytes)) => statistics_with(
            info,
            character,
            bytes,
            &snapshot.item_keys,
            snapshot.languages,
            choice,
        ),
        None => (
            snapshot.stats.get(&info.id).cloned().unwrap_or_default(),
            snapshot.mercenary_stats.get(&info.id).cloned(),
            snapshot.auras.get(&info.id).cloned().unwrap_or_default(),
        ),
    };
    Ok(CharacterDetail {
        character: info.clone(),
        items: owner_items(snapshot, &info.id)
            .into_iter()
            .cloned()
            .collect(),
        hidden_cells: snapshot
            .hidden_cells
            .get(&info.id)
            .cloned()
            .unwrap_or_default(),
        hidden_items: snapshot
            .hidden_items
            .get(&info.id)
            .cloned()
            .unwrap_or_default(),
        inventory_carry_conflicts: snapshot
            .inventory_carry_conflicts
            .get(&info.id)
            .cloned()
            .unwrap_or_default(),
        experience: snapshot.experiences.get(&info.id).copied(),
        weapon_set_in_hand,
        stats,
        mercenary_stats,
        mercenary: snapshot.mercenaries.get(&info.id).cloned(),
        quests: snapshot.quests.get(&info.id).cloned().unwrap_or_default(),
        skills: snapshot.skills.get(&info.id).cloned().unwrap_or_default(),
        auras,
    })
}

/// The shared stash `id`: its listed items and its hidden ones, all empty if it is unknown.
pub fn stash<'a>(snapshot: &'a Snapshot, id: &str) -> StashDetail<'a> {
    StashDetail {
        items: owner_items(snapshot, id),
        hidden_cells: snapshot.hidden_cells.get(id).map_or(&[], Vec::as_slice),
        hidden_items: snapshot.hidden_items.get(id).map_or(&[], Vec::as_slice),
    }
}

/// The items of the owner (character or stash) `owner_id`, none if it is unknown.
pub fn owner_items<'a>(snapshot: &'a Snapshot, owner_id: &str) -> Vec<&'a ItemRecord> {
    snapshot
        .items
        .iter()
        .map(|item| &item.record)
        .filter(|record| record.owner_id == owner_id)
        .collect()
}

/// The unique item `id` and its copies, the first one giving its name and base: active owners
/// first, then by owner name ([`sort_text`]).
pub fn unique_info(snapshot: &Snapshot, id: i32) -> Result<UniqueInfo, NotFound> {
    let copies: Vec<&ItemRecord> = snapshot
        .items
        .iter()
        .map(|item| &item.record)
        .filter(|record| record.item.unique_id == Some(id))
        .collect();
    let first = copies.first().ok_or(NotFound::Unique { id })?;
    Ok(UniqueInfo {
        id,
        name: first.item.name.clone(),
        base_name: first.item.base_name.clone(),
        owners: sorted_owners(&copies),
    })
}

/// The runeword `name` made in a base of the category `category` (its key, such as `weap`)
/// and its copies, the name compared normalized, the first copy giving its name and its
/// category: active owners first, then by owner name ([`sort_text`]).
pub fn runeword_info(
    snapshot: &Snapshot,
    name: &str,
    category: &str,
) -> Result<RunewordInfo, NotFound> {
    let normalized = normalize(name);
    let copies: Vec<&ItemRecord> = snapshot
        .items
        .iter()
        .map(|item| &item.record)
        .filter(|record| {
            record.item.runeword
                && record.item.category.code() == category
                && normalize(&record.item.name) == normalized
        })
        .collect();
    let first = copies.first().ok_or_else(|| NotFound::Runeword {
        name: name.to_owned(),
        category: category.to_owned(),
    })?;
    Ok(RunewordInfo {
        name: first.item.name.clone(),
        category: first.item.category,
        category_label: first.item.category_label,
        owners: sorted_owners(&copies),
    })
}

/// The owners of `copies`: active owners first, then by owner name ([`sort_text`]).
fn sorted_owners(copies: &[&ItemRecord]) -> Vec<SetOwner> {
    let mut owners: Vec<SetOwner> = copies.iter().map(|record| set_owner(record)).collect();
    owners.sort_by_cached_key(|owner| (owner.archived, sort_text(&owner.owner_name)));
    owners
}

/// The set `key` and its items, each with its copies (active owners first, then by owner
/// name), named in the language of the items of `snapshot`, read in the tables of the kind of
/// game of its mode.
pub fn set_info(snapshot: &Snapshot, key: &str) -> Result<SetInfo, NotFound> {
    let describer = ItemDescriber::game(snapshot.game_mode.game_kind);
    let mut owners: HashMap<i32, Vec<SetOwner>> = HashMap::new();
    for record in snapshot.items.iter().map(|item| &item.record) {
        // the set key and the set item come from the same row of the table
        if let (Some(set_key), Some(set_item_id)) = (&record.item.set_key, record.item.set_item_id)
            && set_key == key
        {
            owners
                .entry(set_item_id)
                .or_default()
                .push(set_owner(record));
        }
    }
    let language = snapshot.languages.items;
    let members: Vec<SetMember> = describer
        .set_members(key, language)
        .into_iter()
        .map(|member| {
            let mut owners = owners.remove(&member.id).unwrap_or_default();
            owners.sort_by_cached_key(|owner| (owner.archived, spell_ligatures(&owner.owner_name)));
            SetMember {
                id: member.id,
                name: member.name,
                base_name: member.base_name,
                code: member.code,
                category: member.category,
                category_label: member.category_label,
                owners,
            }
        })
        .collect();
    if members.is_empty() {
        return Err(NotFound::Set {
            key: key.to_owned(),
        });
    }
    Ok(SetInfo {
        key: key.to_owned(),
        name: describer.set_name(key, language),
        members,
    })
}

/// The copy `record`: its owner and where it lies.
fn set_owner(record: &ItemRecord) -> SetOwner {
    SetOwner {
        item_id: record.id.clone(),
        owner_type: record.owner_type,
        owner_id: record.owner_id.clone(),
        owner_name: record.owner_name.clone(),
        owner_class: record.owner_class.clone(),
        folder: record.folder.clone(),
        archived: record.archived,
        location: record.location,
        location_label: record.location_label.clone(),
    }
}

/// What the status tells of a snapshot: its counts, its revision, the mode it shows and the
/// modes of the saves.
#[derive(Debug, PartialEq, Eq)]
pub struct SnapshotStatus {
    /// Active characters.
    pub character_count: usize,
    /// Archived characters.
    pub archived_count: usize,
    /// Listed items.
    pub item_count: usize,
    /// Fingerprint of the saves: its 64 bits in lower case hexadecimal, without leading zeros.
    pub revision: String,
    /// The mode shown.
    pub game_mode: GameMode,
    /// The modes of all the saves found, in the order of [`GameMode::ALL`].
    pub game_modes: Vec<GameMode>,
}

/// The counts, the revision and the modes of `snapshot`.
pub fn snapshot_status(snapshot: &Snapshot) -> SnapshotStatus {
    let archived_count = snapshot
        .characters
        .iter()
        .filter(|character| character.archived)
        .count();
    SnapshotStatus {
        character_count: snapshot.characters.len() - archived_count,
        archived_count,
        item_count: snapshot.items.len(),
        revision: format!("{:x}", snapshot.fingerprint),
        game_mode: snapshot.game_mode,
        game_modes: snapshot.game_modes.clone(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::path::PathBuf;

    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::game_mode::GameMode;
    use d2r_core::placement::attributes::WeaponSet;
    use d2r_core::scan_labels::Location;
    use d2r_core::statistics::auras::AuraOrigin;
    use d2r_game_data::codec_tables::Category;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language;
    use d2r_save::item::Item;
    use d2r_test_tag::tag;

    use super::{
        NotFound, SnapshotStatus, character, characters, owner_items, runeword_info, set_info,
        snapshot_status, stash, unique_info,
    };
    use crate::scan::auras_dto::AuraOption;
    use crate::scan::item_identities::ItemIdentities;
    use crate::scan::item_keys::ItemKeys;
    use crate::scan::items_dto::{ContentHash, ItemRecord, OwnerKind};
    use crate::scan::library::ScanSettings;
    use crate::scan::mercenary_skills_dto::MercenarySkills;
    use crate::scan::parse_cache::SaveCache;
    use crate::scan::quests_dto::QuestAct;
    use crate::scan::saves_dto::{
        CarryConflict, CharacterDetail, CharacterExperience, CharacterInfo, MercenaryInfo,
        OccupiedCells, StashDetail,
    };
    use crate::scan::search_index::IndexedItem;
    use crate::scan::sets_and_uniques_dto::SetOwner;
    use crate::scan::sheet_choice::SheetChoice;
    use crate::scan::skill_buttons_dto::{SkillButton, SkillValuesKind};
    use crate::scan::skills_dto::{SkillTree, SkillTrees};
    use crate::scan::snapshot::{Snapshot, scan_saves};
    use crate::scan::statistics_dto::{
        CharacterStats, DamageKind, DetailedValue, MercenaryStats, SourceKind, SourceLine,
        StatBreakdown, StatValues, ValueWithSkills,
    };
    use crate::scan::{Languages, MiscItems};
    use crate::testing::clock::FakeClock;
    use crate::testing::save_store::{FakeStore, saves};
    use crate::time::timestamp::Timestamp;

    /// The character `name` of `folder`.
    fn info(folder: &str, name: &str) -> CharacterInfo {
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
            error: None,
            has_cube: false,
            has_mercenary: false,
            homonym_folders: Vec::new(),
        }
    }

    /// The item number `n` of the owner `owner_id`, changed by `change`.
    fn record(owner_id: &str, n: usize, change: impl FnOnce(&mut ItemRecord)) -> IndexedItem {
        let (folder, owner_name) = owner_id.split_once('/').expect("an owner identifier");
        let mut record = ItemRecord {
            id: format!("{owner_id}#{n}"),
            item: ItemDescriber::game(GameKind::Warlock).describe_item(
                &Item {
                    code: "r08".to_owned(),
                    ..Item::new(0)
                },
                1,
                Language::En,
            ),
            owner_type: OwnerKind::Character,
            owner_id: owner_id.to_owned(),
            owner_name: owner_name.to_owned(),
            owner_class: Some("Warlock".to_owned()),
            owner_class_id: Some(7),
            folder: folder.to_owned(),
            archived: !folder.is_empty(),
            location: Location::Inventory,
            location_label: "Inventory".to_owned(),
            x: 0,
            y: 0,
            content_hash: ContentHash(0),
            compact: false,
            duplicate_id: false,
        };
        change(&mut record);
        IndexedItem::new(record)
    }

    /// The item number `n` of `owner_id`, as it is.
    fn plain(owner_id: &str, n: usize) -> IndexedItem {
        record(owner_id, n, |_| {})
    }

    fn conflict() -> CarryConflict {
        CarryConflict {
            item_ids: vec!["/Azula#0".to_owned(), "/Azula#1".to_owned()],
        }
    }

    /// Statistics of Azula.
    fn stats() -> CharacterStats {
        CharacterStats {
            unused_stat_points: 5,
            ..CharacterStats::default()
        }
    }

    /// Statistics of the mercenary of Azula.
    fn experience() -> CharacterExperience {
        CharacterExperience {
            experience: 600,
            level_experience: 500,
            next_level_experience: Some(1500),
        }
    }

    fn aura() -> AuraOption {
        AuraOption {
            key: "mercenary:98".to_owned(),
            skill_id: 98,
            name: "Might".to_owned(),
            origin: AuraOrigin::Mercenary,
            levels: [Some(18), Some(18)],
            reaches_character: true,
            reaches_mercenary: true,
            sources: Vec::new(),
            level_sources: Vec::new(),
        }
    }

    fn mercenary_stats() -> MercenaryStats {
        MercenaryStats {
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
        }
    }

    /// The mercenary of Azula.
    fn mercenary() -> MercenaryInfo {
        MercenaryInfo {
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
            auras: Vec::new(),
            dead: true,
            level: 94,
            experience: 110_609_912,
            level_experience: 109_124_600,
            next_level_experience: Some(112_632_000),
        }
    }

    /// The quests and waypoints of a character that started none of them.
    fn quests() -> Vec<QuestAct> {
        QuestAct::all(&[[0; 27]; 3], &[[false; 39]; 3], Language::En)
    }

    /// The skill trees of a character, one tree without skills.
    fn skills() -> SkillTrees {
        SkillTrees {
            trees: vec![SkillTree {
                name: "Demonic".to_owned(),
                skills: Vec::new(),
            }],
            item_skills: Vec::new(),
            bonuses: Default::default(),
        }
    }

    fn cells(x: u16) -> OccupiedCells {
        OccupiedCells {
            code: "hp1".to_owned(),
            location: Location::Inventory,
            x,
            y: 0,
            width: 1,
            height: 1,
        }
    }

    /// A snapshot of `characters` and of `items`.
    fn snapshot(characters: Vec<CharacterInfo>, items: Vec<IndexedItem>) -> Snapshot {
        Snapshot {
            scanned_at: Timestamp::from_millis(0),
            fingerprint: 0,
            root: PathBuf::from("saves"),
            languages: Languages {
                ui: Language::En,
                items: Language::En,
            },
            misc_items: MiscItems::Hidden,
            game_mode: GameMode::default(),
            game_modes: Vec::new(),
            root_exists: true,
            folders: Vec::new(),
            characters,
            stashes: Vec::new(),
            chronicles: Vec::new(),
            items,
            hidden_cells: HashMap::from([("/Azula".to_owned(), vec![cells(3)])]),
            hidden_items: HashMap::from([("/Azula".to_owned(), vec![plain("/Azula", 2).record])]),
            inventory_carry_conflicts: HashMap::from([("/Azula".to_owned(), vec![conflict()])]),
            experiences: HashMap::from([("/Azula".to_owned(), experience())]),
            stats: HashMap::from([("/Azula".to_owned(), stats())]),
            mercenary_stats: HashMap::from([("/Azula".to_owned(), mercenary_stats())]),
            mercenaries: HashMap::from([("/Azula".to_owned(), mercenary())]),
            quests: HashMap::from([("/Azula".to_owned(), quests())]),
            skills: HashMap::from([("/Azula".to_owned(), skills())]),
            auras: HashMap::from([("/Azula".to_owned(), vec![aura()])]),
            read_characters: HashMap::new(),
            signatures: Vec::new(),
            item_keys: ItemKeys::default(),
            other_modes: Vec::new(),
            identities: ItemIdentities::default(),
        }
    }

    /// Characters of two folders, items of some of them and of a stash.
    fn library() -> Snapshot {
        snapshot(
            vec![
                info("", "Azula"),
                info("Mules", "Lydia"),
                info("", "Eikar"),
                info("Mules", "Toto"),
                info("Old", "Zed"),
            ],
            vec![
                plain("/Azula", 0),
                plain("/Azula", 1),
                plain("/Shared.d2i", 0),
                plain("Mules/Lydia", 0),
            ],
        )
    }

    /// Identifiers of `characters`.
    fn ids(characters: Vec<&CharacterInfo>) -> Vec<&str> {
        characters.into_iter().map(|c| c.id.as_str()).collect()
    }

    #[tag(unit)]
    #[test]
    fn the_characters_are_all_or_those_of_a_folder() {
        let library = library();
        assert_eq!(
            ids(characters(&library, None)),
            ["/Azula", "Mules/Lydia", "/Eikar", "Mules/Toto", "Old/Zed"]
        );
        assert_eq!(ids(characters(&library, Some(""))), ["/Azula", "/Eikar"]);
        assert_eq!(
            ids(characters(&library, Some("Mules"))),
            ["Mules/Lydia", "Mules/Toto"]
        );
        assert!(characters(&library, Some("mules")).is_empty());
    }

    #[tag(unit)]
    #[test]
    fn the_status_counts_the_active_and_archived_characters_and_the_items() {
        let mut library = library();
        library.fingerprint = 0xabc;
        library.game_mode = GameMode::new(GameKind::Expansion, true);
        library.game_modes = vec![
            GameMode::new(GameKind::Warlock, false),
            GameMode::new(GameKind::Expansion, true),
        ];
        assert_eq!(
            snapshot_status(&library),
            SnapshotStatus {
                character_count: 2,
                archived_count: 3,
                item_count: 4,
                revision: "abc".to_owned(),
                game_mode: GameMode::new(GameKind::Expansion, true),
                game_modes: vec![
                    GameMode::new(GameKind::Warlock, false),
                    GameMode::new(GameKind::Expansion, true),
                ],
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn the_status_of_an_empty_snapshot_counts_nothing() {
        assert_eq!(
            snapshot_status(&snapshot(Vec::new(), Vec::new())),
            SnapshotStatus {
                character_count: 0,
                archived_count: 0,
                item_count: 0,
                revision: "0".to_owned(),
                game_mode: GameMode::default(),
                game_modes: Vec::new(),
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn the_revision_is_the_fingerprint_on_64_bits_in_lower_case_hexadecimal() {
        let mut library = snapshot(Vec::new(), Vec::new());
        library.fingerprint = -2;
        assert_eq!(snapshot_status(&library).revision, "fffffffffffffffe");
        library.fingerprint = 0x0F00_BA5E;
        assert_eq!(snapshot_status(&library).revision, "f00ba5e");
    }

    #[tag(unit)]
    #[test]
    fn the_items_of_an_owner_are_those_it_holds_in_their_order() {
        let library = library();
        let ids = |owner_id| -> Vec<String> {
            owner_items(&library, owner_id)
                .into_iter()
                .map(|record| record.id.clone())
                .collect()
        };
        assert_eq!(ids("/Azula"), ["/Azula#0", "/Azula#1"]);
        assert_eq!(ids("/Shared.d2i"), ["/Shared.d2i#0"]);
        assert!(ids("/azula").is_empty());
    }

    #[tag(unit)]
    #[test]
    fn a_stash_holds_its_items_and_its_hidden_ones_and_an_unknown_one_nothing() {
        let mut library = library();
        let shared = "/Shared.d2i".to_owned();
        library.hidden_cells.insert(shared.clone(), vec![cells(4)]);
        let hidden = plain("/Shared.d2i", 1).record;
        library
            .hidden_items
            .insert(shared.clone(), vec![hidden.clone()]);
        let item = plain("/Shared.d2i", 0).record;
        assert_eq!(
            stash(&library, &shared),
            StashDetail {
                items: vec![&item],
                hidden_cells: &[cells(4)],
                hidden_items: &[hidden],
            }
        );
        assert_eq!(
            stash(&library, "/shared.d2i"),
            StashDetail {
                items: Vec::new(),
                hidden_cells: &[],
                hidden_items: &[],
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn a_character_is_found_regardless_of_case_with_its_items_cells_conflicts_and_statistics() {
        let library = library();
        let azula = character(&library, "", "AZULA", &SheetChoice::default()).expect("found");
        assert_eq!(
            azula,
            CharacterDetail {
                character: info("", "Azula"),
                items: vec![plain("/Azula", 0).record, plain("/Azula", 1).record],
                hidden_cells: vec![cells(3)],
                hidden_items: vec![plain("/Azula", 2).record],
                inventory_carry_conflicts: vec![conflict()],
                experience: Some(experience()),
                weapon_set_in_hand: WeaponSet::First,
                stats: stats(),
                mercenary_stats: Some(mercenary_stats()),
                mercenary: Some(mercenary()),
                quests: quests(),
                skills: skills(),
                auras: vec![aura()],
            }
        );
        let lydia = character(&library, "mULES", "lydia", &SheetChoice::default()).expect("found");
        assert_eq!(lydia.character.id, "Mules/Lydia");
        assert_eq!(lydia.items.len(), 1);
        assert!(lydia.hidden_cells.is_empty());
        assert!(lydia.hidden_items.is_empty());
        assert!(lydia.inventory_carry_conflicts.is_empty());
        assert_eq!(
            (
                lydia.experience,
                lydia.stats,
                lydia.mercenary_stats,
                lydia.mercenary
            ),
            (None, CharacterStats::default(), None, None)
        );
        assert_eq!(lydia.quests, []);
        assert_eq!(lydia.skills, SkillTrees::default());
        assert_eq!(lydia.auras, []);
        assert_eq!(
            character(&library, "Old", "Zed", &auras(""))
                .expect("found")
                .items,
            []
        );
    }

    /// The choice of the auras `keys`.
    fn auras(keys: &str) -> SheetChoice {
        SheetChoice {
            auras: Some(keys.to_owned()),
            ..SheetChoice::default()
        }
    }

    /// The snapshot of the reference saves `files`, read from the content of each one.
    fn reference_snapshot(files: &[(&str, &[u8])]) -> Snapshot {
        let store = files
            .iter()
            .fold(FakeStore::new(&[], &[""]), |store, (file, content)| {
                store.with_file(file, Ok(content.to_vec()), 0)
            });
        let settings = ScanSettings {
            saves_dir: saves(""),
            languages: Languages {
                ui: Language::En,
                items: Language::Fr,
            },
            misc_items: MiscItems::Hidden,
            game_mode: GameMode::default(),
        };
        let clock = FakeClock::new(0, 0);
        scan_saves(&store, &clock, &settings, &mut SaveCache::default())
    }

    /// Valhara (Fanaticism of her weapon set II) and her mercenary (Might, Concentration of its
    /// Pride), then Baltazar, a Paladin whose mercenary has Holy Freeze. His right button holds
    /// Concentration with his weapon set I, and Attack with the other one.
    #[tag(integration)]
    #[test]
    fn the_values_with_the_skills_count_the_auras_chosen() {
        let snapshot = reference_snapshot(&[
            (
                "Valhara.d2s",
                include_bytes!("../../../../testdata/saves/Valhara.d2s"),
            ),
            (
                "Baltazar.d2s",
                include_bytes!("../../../../testdata/saves/Baltazar.d2s"),
            ),
        ]);
        let detail = |name, keys: Option<&str>| {
            let choice = keys.map(auras).unwrap_or_default();
            character(&snapshot, "", name, &choice).expect("found")
        };
        // the physical damage with the weapon set `set`, of the character then of its mercenary
        let physical = |detail: &CharacterDetail, set: usize| {
            let mercenary = detail.mercenary_stats.as_ref().expect("a known mercenary");
            [&detail.stats.with_skills, &mercenary.with_skills].map(|values| {
                let damage = &values[set].as_ref()?.damage.as_ref()?[0];
                Some((damage.min, damage.max))
            })
        };
        let default = detail("Valhara", None);
        assert_eq!(
            physical(&default, 1),
            [Some((478, 1973)), Some((1081, 2118))]
        );
        assert_eq!(
            detail("Valhara", Some("item:122,mercenary:98,mercenaryItem:113")),
            default
        );
        let chosen = detail("Valhara", Some("item:122"));
        // 33–136 × (846 + 50) %
        assert_eq!(physical(&chosen, 1)[0], Some((295, 1218)));
        let rating = chosen.stats.with_skills[1].as_ref().expect("Fanaticism");
        let rating = rating.attack_rating.as_ref().expect("Fanaticism");
        assert!(
            rating.sources.iter().any(
                |line| line.name.as_deref() == Some("Fanatisme") && line.origin == Some("item")
            )
        );
        // everything else is that of the default choice, the names of the items included
        assert_eq!(
            CharacterDetail {
                stats: CharacterStats {
                    with_skills: default.stats.with_skills.clone(),
                    skill_buttons: default.stats.skill_buttons.clone(),
                    ..chosen.stats
                },
                mercenary_stats: default.mercenary_stats.clone(),
                ..chosen
            },
            default
        );
        let none = detail("Valhara", Some(""));
        assert_eq!(physical(&none, 1), [None, None]);
        let mercenary = none.mercenary_stats.expect("a known mercenary");
        assert_eq!(mercenary.with_skills, [None, None]);
        assert_eq!(none.auras, default.auras);
        // Concentration 20 of Baltazar: 1–2 × 470 %. The keys do not hold his own aura: the one that
        // an older page still sends is ignored
        for keys in [None, Some(""), Some("own:98")] {
            let baltazar = detail("Baltazar", keys);
            let own = [0, 1].map(|set| physical(&baltazar, set)[0]);
            assert_eq!(own, [Some((4, 9)), None], "{keys:?}");
        }
    }

    /// Qarom: his buttons hold other skills than Smite, that he has with his weapon set II only.
    #[tag(integration)]
    #[test]
    fn the_buttons_hold_the_skills_chosen_with_their_values() {
        const MIGHT: i32 = 98;
        const SMITE: i32 = 97;
        const HOLY_SHIELD: i32 = 117;
        let snapshot = reference_snapshot(&[
            (
                "Qarom.d2s",
                include_bytes!("../../../../testdata/saves/Qarom.d2s"),
            ),
            (
                "Baltazar.d2s",
                include_bytes!("../../../../testdata/saves/Baltazar.d2s"),
            ),
        ]);
        let buttons = |name, choice: &SheetChoice| {
            let detail = character(&snapshot, "", name, choice).expect("found");
            detail.stats.skill_buttons.map(|set| set.expect("readable"))
        };
        let of_the_save = buttons("Qarom", &SheetChoice::default());
        // without the Might of his mercenary
        let mut choice = auras("");
        choice.buttons[0].left = Some(SMITE);
        choice.buttons[1].left = Some(SMITE);
        choice.buttons[1].right = Some(MIGHT);
        let smite = |active: &[i32]| {
            let mut choice = choice.clone();
            choice.timed_skills = active.iter().copied().map(Into::into).collect();
            buttons("Qarom", &choice)
        };
        let damage = |button: &SkillButton| {
            let damages = button.values.hits[0].damage.as_ref().expect("known");
            (damages[0].min, damages[0].max)
        };
        let [first, second] = smite(&[]);
        assert_eq!(first.left.values.kind, SkillValuesKind::OtherWeapon);
        assert_eq!(
            (second.left.skill_id, second.right.skill_id),
            (SMITE, MIGHT)
        );
        assert_eq!(second.left.saved_skill_id, of_the_save[1].left.skill_id);
        assert_eq!(second.left.holy_shield, Some(false));
        // the damage of the other tests, raised by Might at level 12: 82 × (349 + 150) %
        assert_eq!(damage(&second.left), (49, 409));
        let [_, active] = smite(&[HOLY_SHIELD]);
        assert_eq!(active.left.holy_shield, Some(true));
        assert_eq!(damage(&active.left), (179, 553));

        // what he does not have is ignored
        choice = SheetChoice::default();
        choice.buttons[0].left = Some(MIGHT);
        choice.buttons[1].right = Some(-1);
        assert_eq!(buttons("Qarom", &choice), of_the_save);

        // the hammer of Baltazar without the Concentration of his other button
        let hammer = |choice| buttons("Baltazar", &choice)[0].left.values.damage[0].max;
        let mut attack = SheetChoice::default();
        attack.buttons[0].right = Some(0);
        assert_eq!(hammer(SheetChoice::default()), 4719);
        assert_eq!(hammer(attack.clone()), 1735);

        // without any aura, the values of the sheet have no change of the damage
        attack.auras = Some(String::new());
        let detail = character(&snapshot, "", "Baltazar", &attack).expect("found");
        let [first, _] = detail.stats.with_skills;
        assert_eq!(first.and_then(|values| values.damage), None);
        let mercenary = detail.mercenary_stats.expect("a mercenary");
        assert_eq!(mercenary.with_skills[0], None);
    }

    /// Picsou has Battle Orders 32 and Shout 13 with his weapon set II: 128 % of life and 220 % of
    /// defense, for him and for his mercenary, of life 1480 and of defense 1521.
    #[tag(integration)]
    #[test]
    fn the_values_with_the_skills_count_the_skills_with_a_duration_chosen() {
        const BATTLE_ORDERS: i32 = 149;
        const SHOUT: i32 = 138;
        let picsou = include_bytes!("../../../../testdata/saves/Picsou.d2s");
        let snapshot = reference_snapshot(&[("Picsou.d2s", picsou)]);
        let detail = |timed_skills: &[i32]| {
            let choice = SheetChoice {
                timed_skills: timed_skills.iter().copied().map(Into::into).collect(),
                ..SheetChoice::default()
            };
            character(&snapshot, "", "Picsou", &choice).expect("found")
        };
        let chosen = detail(&[SHOUT, BATTLE_ORDERS, -1]);
        for timed in &chosen.stats.timed_skills {
            let active: Vec<_> = timed
                .iter()
                .filter(|skill| skill.active)
                .map(|skill| (skill.skill_id, skill.level, skill.weapon_set))
                .collect();
            assert_eq!(
                active,
                [
                    (SHOUT, 13, WeaponSet::Second),
                    (BATTLE_ORDERS, 32, WeaponSet::Second)
                ]
            );
        }
        let of_the_skills = |value: &Option<ValueWithSkills>| {
            let value = value.as_ref().expect("a value that a skill changes");
            let names = value.sources.iter().filter(|line| line.level.is_some());
            let names: Vec<_> = names.map(|line| (line.name.clone(), line.level)).collect();
            (value.value, names)
        };
        let line = |name: &str, level| (Some(name.to_owned()), Some(level));
        let mercenary = chosen.mercenary_stats.expect("a known mercenary");
        let values = mercenary.with_skills[0].as_ref().expect("changed");
        let orders = [line("Ordres de combat", 32)];
        assert_eq!(of_the_skills(&values.life), (3374, orders.to_vec()));
        assert_eq!(of_the_skills(&values.defense).0, 4867);
        assert_eq!(values.mana, None);
        let values = chosen.stats.with_skills[0].as_ref().expect("changed");
        assert_eq!(of_the_skills(&values.life).1, orders);
        assert_eq!(of_the_skills(&values.mana).1, orders);

        // none by default, and the list does not change
        let default = detail(&[]);
        let counted = |detail: &CharacterDetail| {
            let skills = detail.stats.timed_skills[0].iter();
            skills.filter(|skill| skill.chosen || skill.active).count()
        };
        assert_eq!(
            (counted(&default), counted(&detail(&[SHOUT, BATTLE_ORDERS]))),
            (0, 2)
        );
        let values = default.stats.with_skills[0].as_ref().expect("Iron Skin");
        assert_eq!((&values.life, &values.mana), (&None, &None));
    }

    /// The items of Valhara cast Fade, Chilling Armor, Enchant and Quickness. The armour gives 186 %.
    #[tag(integration)]
    #[test]
    fn the_skills_that_the_items_cast_are_offered_and_count() {
        let valhara = include_bytes!("../../../../testdata/saves/Valhara.d2s");
        let snapshot = reference_snapshot(&[("Valhara.d2s", valhara)]);
        let detail = |text: &str| {
            let choice = SheetChoice {
                timed_skills: SheetChoice::timed_skills_of(text),
                ..SheetChoice::default()
            };
            character(&snapshot, "", "Valhara", &choice)
                .expect("found")
                .stats
        };
        let stats = detail("60i,60");
        let skills = stats.timed_skills[0].iter();
        let given = skills.filter_map(|skill| {
            let item = skill.item.as_ref()?;
            Some((&*skill.id, skill.level, item.chance, skill.active))
        });
        assert_eq!(
            given.collect::<Vec<_>>(),
            [
                ("52i", 10, Some(2), false),
                ("60i", 15, Some(20), true),
                ("258i", 1, Some(5), false),
                ("267i", 15, Some(1), false),
            ]
        );
        let values = stats.with_skills[0].as_ref().expect("changed");
        let defense = values.defense.as_ref().expect("a defense");
        let armour = defense.sources.last().expect("a source");
        assert_eq!((armour.level, armour.value), (Some(15), 3965));
    }

    /// The mercenary of Ilda wears Treachery: Fade 15 gives 60 % to its resistances, 75 % at most.
    /// Venom changes its poison. The charges of Venom of its helm are left out.
    #[tag(integration)]
    #[test]
    fn the_skills_that_the_items_of_the_mercenary_cast_are_offered_and_count_for_it_alone() {
        let ilda = include_bytes!("../../../../testdata/saves/Ilda.d2s");
        let snapshot = reference_snapshot(&[("Ilda.d2s", ilda)]);
        let detail = |text: &str| {
            let choice = SheetChoice {
                mercenary_timed_skills: SheetChoice::timed_skills_of(text),
                ..SheetChoice::default()
            };
            character(&snapshot, "", "Ilda", &choice).expect("found")
        };
        let without = detail("");
        let with = detail("267i,60i,267");
        let skills = with.stats.mercenary_timed_skills.iter();
        let given = skills.map(|skill| {
            let item = skill.item.as_ref().expect("an item");
            let state = (skill.chosen, skill.active, skill.reaches_mercenary);
            (&*skill.id, &*item.name, skill.level, item.chance, state)
        });
        assert_eq!(
            given.collect::<Vec<_>>(),
            [
                ("267i", "Traîtrise", 15, Some(5), (true, true, true)),
                ("278i", "Traîtrise", 15, Some(25), (false, false, true)),
            ]
        );
        assert_eq!(with.stats.with_skills, without.stats.with_skills);
        let of_the_mercenary = |detail: CharacterDetail| {
            let mercenary = detail.mercenary_stats.expect("a known mercenary");
            mercenary
                .with_skills
                .map(|values| Some(values?.resistances))
        };
        assert_eq!(of_the_mercenary(without), [None, None]);
        let [first, second] = of_the_mercenary(with);
        assert_eq!(first, second);
        assert!(first.is_some());
    }

    /// The mercenary of Picsou has Holy Freeze: his Battle Command raises the level of this aura
    /// in the list too, like in the detail of a value. It is no item that raises it.
    #[tag(integration)]
    #[test]
    fn the_level_of_an_aura_in_the_list_is_the_one_of_the_detail_of_the_values() {
        const SHOUT: i32 = 138;
        const BATTLE_COMMAND: i32 = 155;
        let picsou = include_bytes!("../../../../testdata/saves/Picsou.d2s");
        let snapshot = reference_snapshot(&[("Picsou.d2s", picsou)]);
        let levels = |timed: i32| {
            let choice = SheetChoice {
                timed_skills: [timed.into()].into(),
                ..SheetChoice::default()
            };
            let detail = character(&snapshot, "", "Picsou", &choice).expect("found");
            assert_eq!(detail.auras.len(), 1);
            let aura = &detail.auras[0];
            assert_eq!(aura.key, "mercenary:114");
            // its cold is for its bearer alone
            let reaches = (aura.reaches_character, aura.reaches_mercenary);
            assert_eq!(reaches, (false, true));
            assert_eq!(aura.level_sources, []);
            let mercenary = detail.mercenary_stats.expect("a known mercenary");
            let values = mercenary.with_skills[0].as_ref().expect("changed");
            let damage = values.damage.as_ref().expect("the cold of Holy Freeze");
            let mut lines = damage.iter().flat_map(|damage| &damage.sources);
            let line = lines.find(|line| line.origin.is_some()).expect("the aura");
            let skills = mercenary.skills;
            let of_the_card = skills.aura.expect("Holy Freeze").level;
            assert_eq!(skills.usable[1].level, 16);
            (aura.levels, line.level, of_the_card, skills.attack.level)
        };
        assert_eq!(levels(SHOUT), ([Some(16); 2], Some(16), 16, 23));
        assert_eq!(levels(BATTLE_COMMAND), ([Some(17); 2], Some(17), 17, 24));
    }

    /// Berserk of Picsou with his weapon set I: 25, and 26 with Battle Command, for its card and for
    /// its values. His attack rating is 968 × (180 + 460) % and 968 × (180 + 475 + 8) %: the skill
    /// and the mastery of his weapon have a level more.
    #[tag(integration)]
    #[test]
    fn a_button_and_its_values_have_the_same_level() {
        const BERSERK: i32 = 152;
        const BATTLE_COMMAND: i32 = 155;
        let picsou = include_bytes!("../../../../testdata/saves/Picsou.d2s");
        let snapshot = reference_snapshot(&[("Picsou.d2s", picsou)]);
        let berserk = |timed: &[i32]| {
            let mut choice = SheetChoice {
                timed_skills: timed.iter().copied().map(Into::into).collect(),
                ..SheetChoice::default()
            };
            choice.buttons[0].left = Some(BERSERK);
            let detail = character(&snapshot, "", "Picsou", &choice).expect("found");
            let [first, _] = detail.stats.skill_buttons;
            let button = first.expect("readable").left;
            let rating = button.values.hits[0].attack_rating.as_ref();
            let rating = rating.expect("an attack rating");
            let mut lines = rating.sources.iter();
            let own = lines.find(|line| line.name.as_deref() == Some("Berserk"));
            (button.level, own.and_then(|line| line.level), rating.value)
        };
        assert_eq!(berserk(&[]), (Some(25), Some(25), 6195));
        assert_eq!(berserk(&[BATTLE_COMMAND]), (Some(26), Some(26), 6417));
    }

    #[tag(integration)]
    #[test]
    fn a_character_tells_the_weapon_set_in_hand_at_its_last_save_whatever_the_choice() {
        let snapshot = reference_snapshot(&[
            (
                "Anjali.d2s",
                include_bytes!("../../../../testdata/saves/Anjali.d2s"),
            ),
            (
                "Eikar.d2s",
                include_bytes!("../../../../testdata/saves/Eikar.d2s"),
            ),
        ]);
        let another = SheetChoice {
            timed_skills: [138.into()].into(),
            ..SheetChoice::default()
        };
        for choice in [SheetChoice::default(), another] {
            let in_hand = |name| {
                let detail = character(&snapshot, "", name, &choice).expect("found");
                detail.weapon_set_in_hand
            };
            assert_eq!(in_hand("Anjali"), WeaponSet::Second);
            assert_eq!(in_hand("Eikar"), WeaponSet::First);
        }
    }

    /// The choice of a user who exchanges the hands of the weapon sets `sets`.
    fn exchanging(sets: [bool; 2]) -> SheetChoice {
        SheetChoice {
            exchanged_hands: sets,
            ..SheetChoice::default()
        }
    }

    /// Picsou: Grief then a Phase Blade with his weapon set I, two wands with the other one.
    #[tag(integration)]
    #[test]
    fn exchanged_hands_change_the_values_of_their_weapon_set_alone() {
        let picsou = include_bytes!("../../../../testdata/saves/Picsou.d2s");
        let snapshot = reference_snapshot(&[("Picsou.d2s", picsou)]);
        let with = |sets| character(&snapshot, "", "Picsou", &exchanging(sets)).expect("found");
        let (real, exchanged) = (with([false, false]), with([true, false]));
        let shown = |detail: &CharacterDetail| {
            let weapons = detail.stats.two_weapons.as_ref().expect("two weapons");
            let weapons = weapons[0].as_ref().expect("two swords").each_ref();
            let chances = detail.stats.passive_chances[0].iter();
            let hits = detail.stats.skill_buttons[0].as_ref().expect("readable");
            let hits = hits.left.values.hits.iter();
            (
                weapons.map(|weapon| weapon.name.clone()),
                chances.map(|chance| chance.value).collect::<Vec<_>>(),
                hits.map(|hit| hit.name.clone()).collect::<Vec<_>>(),
            )
        };
        let [grief, blade] = ["Grand chagrin", "Épée de phase"].map(str::to_owned);
        let of = |first: &String, second: &String, chances: [i64; 2]| {
            let names = [first, second].map(Clone::clone);
            let hits = names.clone().map(Some).to_vec();
            (names, chances.to_vec(), hits)
        };
        assert_eq!(shown(&real), of(&grief, &blade, [35, 19]));
        assert_eq!(shown(&exchanged), of(&blade, &grief, [19, 35]));
        // Grief alone gives attack speed
        let speeds = [&real, &exchanged].map(|detail| detail.stats.equipped[0].attack_speed);
        assert!(speeds[0] > speeds[1], "{speeds:?}");

        // the other weapon set is that of the real answer, and so is all that is not of a set
        let stats = [&real, &exchanged].map(|detail| {
            let stats = serde_json::to_value(&detail.stats).expect("serializable");
            stats.as_object().expect("an object").clone()
        });
        for (field, value) in &stats[0] {
            let same = match field.as_str() {
                "unusedStatPoints" | "unusedSkillPoints" | "base" | "mercenaryTimedSkills" => {
                    stats[1][field] == *value
                }
                _ => stats[1][field][1] == value[1],
            };
            assert!(same, "{field}");
        }
        let real_stats = real.stats.clone();
        let with_the_real_stats = CharacterDetail {
            stats: real_stats,
            ..exchanged
        };
        assert_eq!(with_the_real_stats, real);
        // nothing stays of it in the snapshot
        assert_eq!(with([false, false]), real);
    }

    /// Anjali has bare hands and Valhara a bow, Qarom and Baltazar a weapon and a shield.
    #[tag(integration)]
    #[test]
    fn exchanged_hands_change_nothing_without_two_weapons() {
        let snapshot = reference_snapshot(&[
            (
                "Anjali.d2s",
                include_bytes!("../../../../testdata/saves/Anjali.d2s"),
            ),
            (
                "Valhara.d2s",
                include_bytes!("../../../../testdata/saves/Valhara.d2s"),
            ),
            (
                "Qarom.d2s",
                include_bytes!("../../../../testdata/saves/Qarom.d2s"),
            ),
            (
                "Baltazar.d2s",
                include_bytes!("../../../../testdata/saves/Baltazar.d2s"),
            ),
        ]);
        for (name, sets) in [
            ("Anjali", [true, false]),
            ("Valhara", [true, true]),
            ("Qarom", [true, true]),
            ("Baltazar", [true, true]),
        ] {
            let with = |choice| character(&snapshot, "", name, &choice).expect("found");
            assert_eq!(
                with(exchanging(sets)),
                with(SheetChoice::default()),
                "{name}"
            );
        }
    }

    /// Dragon Tail of Anjali, with the claws of her weapon set II. The game shows the sum of its
    /// damages, 222–386: the kick, the fire that the kick adds, and the cold and the lightning of her
    /// items.
    #[tag(integration)]
    #[test]
    fn dragon_tail_holds_its_kick_and_its_fire_apart() {
        const DRAGON_TAIL: i32 = 270;
        let anjali = include_bytes!("../../../../testdata/saves/Anjali.d2s");
        let snapshot = reference_snapshot(&[("Anjali.d2s", anjali)]);
        let mut choice = SheetChoice::default();
        choice.buttons[1].left = Some(DRAGON_TAIL);
        let detail = character(&snapshot, "", "Anjali", &choice).expect("found");
        let [_, second] = detail.stats.skill_buttons;
        let values = second.expect("readable").left.values;
        assert_eq!(values.kind, SkillValuesKind::Hits);
        assert_eq!(values.hits.len(), 1);
        let kick = &values.hits[0];
        assert_eq!(kick.name.as_deref(), Some("Matrice de Sander"));
        assert_eq!(kick.attack_rating.as_ref().map(|it| it.value), Some(2681));
        let damages = kick.damage.as_deref().expect("known");
        let shown: Vec<_> = damages.iter().map(|it| (it.kind, it.min, it.max)).collect();
        assert_eq!(
            shown,
            [
                (DamageKind::Physical, 47, 72),
                (DamageKind::Fire, 155, 237),
                (DamageKind::Cold, 18, 54),
                (DamageKind::Lightning, 2, 23)
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_character_is_not_found_by_its_name() {
        let library = library();
        assert_eq!(
            character(&library, "Mules", "Azula", &SheetChoice::default()),
            Err(NotFound::Character {
                name: "Azula".to_owned()
            })
        );
        assert_eq!(
            character(&library, "", "Azul", &SheetChoice::default()),
            Err(NotFound::Character {
                name: "Azul".to_owned()
            })
        );
    }

    /// The copy owned by `record`.
    fn copy(indexed: &IndexedItem) -> SetOwner {
        let record = &indexed.record;
        SetOwner {
            item_id: record.id.clone(),
            owner_type: record.owner_type,
            owner_id: record.owner_id.clone(),
            owner_name: record.owner_name.clone(),
            owner_class: record.owner_class.clone(),
            folder: record.folder.clone(),
            archived: record.archived,
            location: record.location,
            location_label: record.location_label.clone(),
        }
    }

    #[tag(unit)]
    #[test]
    fn a_unique_item_gathers_its_copies_active_first_then_by_normalized_owner_name() {
        let unique = |owner_id: &str, n, name: &str| {
            record(owner_id, n, |record| {
                record.item.unique_id = Some(10);
                record.item.name = name.to_owned();
                record.item.base_name = format!("{name} base");
            })
        };
        let lydia = unique("Mules/Lydia", 0, "Shako");
        let fred = unique("/Fred", 1, "Shako (2)");
        let eva = unique("/éva", 2, "Shako (3)");
        let stash = record("/Shared.d2i", 3, |record| {
            record.item.unique_id = Some(10);
            record.owner_type = OwnerKind::Stash;
            record.owner_class = None;
            record.owner_class_id = None;
            record.location = Location::StashTab(1);
            record.location_label = "Tab 1".to_owned();
        });
        let other = record("/Fred", 4, |record| record.item.unique_id = Some(11));
        let owners = [&eva, &fred, &stash, &lydia].map(copy).into();
        let library = snapshot(
            Vec::new(),
            vec![plain("/Fred", 5), lydia, fred, other, eva, stash],
        );
        let shako = unique_info(&library, 10).expect("found");
        assert_eq!(
            shako,
            super::UniqueInfo {
                id: 10,
                name: "Shako".to_owned(),
                base_name: "Shako base".to_owned(),
                owners,
            }
        );
        assert_eq!(unique_info(&library, 12), Err(NotFound::Unique { id: 12 }));
    }

    #[tag(unit)]
    #[test]
    fn a_runeword_gathers_its_copies_of_the_same_category_active_first_then_by_owner_name() {
        let runeword = |owner_id: &str, n, name: &str, category: Category| {
            record(owner_id, n, |record| {
                record.item.runeword = true;
                record.item.name = name.to_owned();
                record.item.category = category;
                record.item.category_label = if category == Category::Weapon {
                    "Weapons"
                } else {
                    "Shields"
                };
            })
        };
        let lydia = runeword("Mules/Lydia", 0, "Spirit", Category::Weapon);
        let fred = runeword("/Fred", 1, "SPIRIT", Category::Weapon);
        let eva = runeword("/éva", 2, "Spirit", Category::Weapon);
        let shield = runeword("/Fred", 3, "Spirit", Category::Shield);
        let insight = runeword("/Fred", 4, "Insight", Category::Weapon);
        let named = record("/Fred", 5, |record| {
            record.item.name = "Spirit".to_owned();
            record.item.category = Category::Weapon;
        });
        let owners = [&eva, &fred, &lydia].map(copy).into();
        let shield_owners = vec![copy(&shield)];
        let library = snapshot(Vec::new(), vec![lydia, shield, named, fred, insight, eva]);
        assert_eq!(
            runeword_info(&library, "spirit", "weap"),
            Ok(super::RunewordInfo {
                name: "Spirit".to_owned(),
                category: Category::Weapon,
                category_label: "Weapons",
                owners,
            })
        );
        assert_eq!(
            runeword_info(&library, "Spirit", "shld"),
            Ok(super::RunewordInfo {
                name: "Spirit".to_owned(),
                category: Category::Shield,
                category_label: "Shields",
                owners: shield_owners,
            })
        );
        assert_eq!(
            runeword_info(&library, "Spirit", "helm"),
            Err(NotFound::Runeword {
                name: "Spirit".to_owned(),
                category: "helm".to_owned(),
            })
        );
        assert_eq!(
            runeword_info(&library, "Enigma", "weap"),
            Err(NotFound::Runeword {
                name: "Enigma".to_owned(),
                category: "weap".to_owned(),
            })
        );
    }

    /// Names of owners, out of order, one of them with a ligature.
    const OWNERS: [&str; 4] = ["/Zed", "/Ofir", "/Œuf", "/Odin"];

    /// The names of `owners`, in their order.
    fn owner_names(owners: &[SetOwner]) -> Vec<&str> {
        owners
            .iter()
            .map(|owner| owner.owner_name.as_str())
            .collect()
    }

    #[tag(unit)]
    #[test]
    fn the_copies_of_a_unique_are_sorted_by_owner_a_ligature_as_its_two_letters() {
        let copies =
            OWNERS.map(|owner| record(owner, 0, |record| record.item.unique_id = Some(10)));
        let library = snapshot(Vec::new(), copies.into());
        let shako = unique_info(&library, 10).expect("found");
        assert_eq!(owner_names(&shako.owners), ["Odin", "Œuf", "Ofir", "Zed"]);
    }

    const MAVINAS_BATTLE_HYMN: &str = "M'avina's Battle Hymn";

    #[tag(unit)]
    #[test]
    fn the_copies_of_a_set_item_are_sorted_by_owner_a_ligature_as_its_two_letters() {
        let copies = OWNERS.map(|owner| {
            record(owner, 0, |record| {
                record.item.set_key = Some(MAVINAS_BATTLE_HYMN.to_owned());
                record.item.set_item_id = Some(90);
            })
        });
        let library = snapshot(Vec::new(), copies.into());
        let set = set_info(&library, MAVINAS_BATTLE_HYMN).expect("found");
        assert_eq!(
            owner_names(&set.members[0].owners),
            ["Odin", "Œuf", "Ofir", "Zed"]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_set_lists_its_items_with_their_copies_active_first_then_by_owner_name() {
        let set_item = |owner_id: &str, n, set_key: &str, set_item_id| {
            record(owner_id, n, |record| {
                record.item.set_key = Some(set_key.to_owned());
                record.item.set_item_id = Some(set_item_id);
            })
        };
        let lydia = set_item("Mules/Lydia", 0, MAVINAS_BATTLE_HYMN, 91);
        let eva = set_item("/éva", 1, MAVINAS_BATTLE_HYMN, 91);
        let fred = set_item("/Fred", 2, MAVINAS_BATTLE_HYMN, 91);
        let helm = set_item("/Fred", 3, MAVINAS_BATTLE_HYMN, 90);
        let elsewhere = set_item("/Fred", 4, "Tal Rasha's Wrappings", 91);
        let embrace = [&fred, &eva, &lydia].map(copy);
        let vision = [copy(&helm)];
        let mut library = snapshot(
            Vec::new(),
            vec![lydia, eva, plain("/Fred", 5), elsewhere, fred, helm],
        );
        library.languages.items = Language::Fr;
        let describer = ItemDescriber::game(GameKind::Warlock);
        let set = set_info(&library, MAVINAS_BATTLE_HYMN).expect("found");
        assert_eq!(set.key, MAVINAS_BATTLE_HYMN);
        assert_eq!(
            set.name,
            describer.set_name(MAVINAS_BATTLE_HYMN, Language::Fr)
        );
        assert_ne!(
            set.name,
            describer.set_name(MAVINAS_BATTLE_HYMN, Language::En)
        );
        let members: Vec<(i32, &str, &str, &str, &str)> = set
            .members
            .iter()
            .map(|member| {
                (
                    member.id,
                    member.name.as_str(),
                    member.base_name.as_str(),
                    member.code.as_str(),
                    member.category_label,
                )
            })
            .collect();
        assert_eq!(
            members[..2],
            [
                (90, "Vision de M’avina", "Diadème", "ci3", "Casques"),
                (
                    91,
                    "Étreinte de M’avina",
                    "Carapace de kraken",
                    "uld",
                    "Armures de corps"
                ),
            ]
        );
        assert_eq!(members.len(), 5);
        assert_eq!(set.members[0].owners, vision);
        assert_eq!(set.members[1].owners, embrace);
        assert!(set.members[2].owners.is_empty());
        assert_eq!(
            set_info(&library, "Unknown set"),
            Err(NotFound::Set {
                key: "Unknown set".to_owned()
            })
        );
    }
}
