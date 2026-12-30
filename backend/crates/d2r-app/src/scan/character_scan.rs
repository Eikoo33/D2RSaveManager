//! Scan of a character: its `.d2s` read through the
//! `SaveStore` port, its information, and its items described and located.

use std::path::{Path, PathBuf};

use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::mercenary_identity;
use d2r_core::placement::attributes::{WeaponSet, character_unusable, mercenary_unusable};
use d2r_core::placement::limited_charms::inventory_conflicts;
use d2r_core::placement::occupancy::has_cube;
use d2r_core::save_files::base_name;
use d2r_core::scan_labels::{Location, character_location, game_version_label};
use d2r_core::statistics::advanced::{
    AdvancedLine, character_advanced_lines, mercenary_advanced_lines,
};
use d2r_core::statistics::attack::{character_attack_rating, mercenary_attack_rating};
use d2r_core::statistics::auras::{AuraChoice, available_auras, available_mercenary_auras};
use d2r_core::statistics::damage::{character_damage, mercenary_damage};
use d2r_core::statistics::defense::{character_defense, mercenary_defense};
use d2r_core::statistics::mercenary_skills::ShownMercenarySkills;
use d2r_core::statistics::passive_chances::character_passive_chances;
use d2r_core::statistics::passive_lines::character_passive_lines;
use d2r_core::statistics::skills::{character_skills, mercenary_item_auras};
use d2r_core::statistics::timed_skills::{
    available_mercenary_timed_skills, available_timed_skills,
};
use d2r_core::statistics::two_weapons::{
    character_two_weapons, mercenary_two_weapons, with_hands_exchanged,
};
use d2r_core::statistics::with_skills::{character_with_skills, mercenary_with_skills};
use d2r_core::statistics::{
    character_breakdown, character_statistics, mercenary_breakdown, mercenary_statistics,
    mercenary_variant_skill_level,
};
use d2r_game_data::experience::Experience;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_game_data::mercenaries::Mercenaries;
use d2r_game_data::skills_and_classes::class_name;
use d2r_save::character::Character;
use d2r_save::item::Item;

use crate::save_files::{eq_ignore_case, file_name};
use crate::save_store::{FileMetadata, SaveError};
use crate::scan::auras_dto::{AuraOption, AvailableAuras, aura_choice};
use crate::scan::item_keys::ItemKeys;
use crate::scan::items_dto::{ItemRecord, OwnerKind};
use crate::scan::mercenary_skills_dto::MercenarySkills;
use crate::scan::passive_chances_dto::PassiveChance;
use crate::scan::passive_skills_dto::PassiveSkill;
use crate::scan::quests_dto::QuestAct;
use crate::scan::saves_dto::{
    CarryConflict, CharacterDetail, CharacterExperience, CharacterInfo, MercenaryInfo,
};
use crate::scan::sheet_choice::SheetChoice;
use crate::scan::skill_buttons_dto::HeldSkills;
use crate::scan::skills_dto::{SkillNames, SkillTrees};
use crate::scan::statistics_dto::{
    AdvancedStatLine, CharacterStats, DetailedValue, MercenaryStats, MercenaryWeaponStats,
    SourceNames, StatBreakdown, StatsWithSkills, WeaponStats,
};
use crate::scan::timed_skills_dto::TimedSkillOption;
use crate::scan::{
    Languages, Owner, ScanView, describer_of, is_hidden, is_ignored, item_hash, occupied_cells,
    position,
};
use crate::time::timestamp::Timestamp;

/// Scans the character saved in `file`, of the archive `folder` (empty for the active
/// characters), as read from its file (`read`: the character and the bytes of the file);
/// `metadata` are those of the file, `folder_files` all the files of its folder; its items
/// shown as `view` tells, described with the tables of its kind of game.
pub fn scan_character(
    read: Result<(&Character, &[u8]), SaveError>,
    file: &Path,
    metadata: FileMetadata,
    folder: &str,
    folder_files: &[PathBuf],
    view: ScanView<'_>,
) -> CharacterDetail {
    let name = base_name(&file_name(file)).to_owned();
    let files = listed_files(file, folder_files);
    let source = Source {
        id: format!("{folder}/{name}"),
        name,
        folder: folder.to_owned(),
        files,
        last_modified: metadata.modified,
    };
    match read {
        Ok((character, bytes)) => readable(source, character, bytes, view),
        Err(error) => unreadable(source, error),
    }
}

/// Names of the files of the character saved in `file`, among `folder_files`, all the files of
/// its folder: those of its name with an extension, regardless of case, filters excluded.
pub(crate) fn listed_files(file: &Path, folder_files: &[PathBuf]) -> Vec<String> {
    let name = base_name(&file_name(file)).to_owned();
    folder_files
        .iter()
        .map(|path| file_name(path))
        .filter(|file| {
            eq_ignore_case(base_name(file), &name)
                && file.contains('.')
                && !file.to_lowercase().ends_with(".fltr")
        })
        .collect()
}

/// What the scan knows of a character before reading its save.
struct Source {
    /// `<folder>/<name>`.
    id: String,
    name: String,
    folder: String,
    /// Names of the files of the character.
    files: Vec<String>,
    /// Date of the save.
    last_modified: Timestamp,
}

/// Level at which the items of `character` are described: its level, at least 1.
pub(crate) fn description_level(character: &Character) -> i32 {
    i32::from(character.level).max(1)
}

/// Detail of a character whose save could not be read: no class, no item.
fn unreadable(source: Source, error: SaveError) -> CharacterDetail {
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
            game_version: 0,
            game_version_label: String::new(),
            game_kind: None,
            save_version: 0,
            last_modified: source.last_modified,
            gold: 0,
            stash_gold: 0,
            item_count: 0,
            files: source.files,
            error: Some(error),
            has_cube: false,
            has_mercenary: false,
            homonym_folders: Vec::new(),
        },
        items: Vec::new(),
        hidden_cells: Vec::new(),
        hidden_items: Vec::new(),
        inventory_carry_conflicts: Vec::new(),
        experience: None,
        weapon_set_in_hand: WeaponSet::default(),
        stats: CharacterStats::default(),
        mercenary_stats: None,
        mercenary: None,
        quests: Vec::new(),
        skills: SkillTrees::default(),
        auras: Vec::new(),
    }
}

/// Detail of a character read from its save `bytes`: its information and its listed items,
/// described with the tables of its kind of game. An item the scan ignores ([`is_ignored`])
/// only keeps its cells in a grid.
fn readable(
    source: Source,
    character: &Character,
    bytes: &[u8],
    view: ScanView<'_>,
) -> CharacterDetail {
    let ScanView {
        languages,
        misc_items,
        keys,
    } = view;
    let kind = GameKind::describing(character.game_version);
    let describer = &ItemDescriber::game(kind);
    let class_name = class_name(describer.strings, character.class_id, languages.ui);
    let owner = Owner {
        kind: OwnerKind::Character,
        id: &source.id,
        name: &source.name,
        class_name: Some(&class_name),
        class_id: Some(i32::from(character.class_id)),
        folder: &source.folder,
        key_name: &source.name,
        keys,
        ui: languages.ui,
    };
    let (items, ignored) = described_items(kind, character, bytes, &owner, languages.items);
    let (values, skills) = with_names(kind, &items, languages.items, |names| {
        (
            wearers(
                kind,
                character,
                &items,
                names,
                languages,
                &SheetChoice::default(),
            ),
            skill_trees(kind, character, names, languages),
        )
    });
    let Wearers {
        stats,
        mercenary_stats,
        mercenary,
        auras,
    } = values;
    // the items of the character are numbered first: their indexes are their numbers
    let inventory_carry_conflicts = inventory_conflicts(kind, character)
        .into_iter()
        .map(|indexes| CarryConflict {
            item_ids: indexes
                .into_iter()
                .map(|index| items[index].id.clone())
                .collect(),
        })
        .collect();
    let (ignored_items, items): (Vec<_>, Vec<_>) = items
        .into_iter()
        .zip(ignored)
        .partition(|(_, ignored)| *ignored);
    let mut items: Vec<ItemRecord> = items.into_iter().map(|(record, _)| record).collect();
    // the hidden items of the grids and of the equipment are served for the layouts, never
    // listed nor counted
    let hidden_items: Vec<ItemRecord> = items
        .iter()
        .filter(|record| {
            is_hidden(kind, record, misc_items)
                && (is_grid(record.location) || matches!(record.location, Location::Equipped(_)))
        })
        .cloned()
        .collect();
    // an ignored item only keeps its cells
    let hidden_cells = hidden_items
        .iter()
        .chain(ignored_items.iter().map(|(record, _)| record))
        .filter(|record| is_grid(record.location))
        .map(occupied_cells)
        .collect();
    items.retain(|record| !is_hidden(kind, record, misc_items));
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
        game_version: character.game_version,
        game_version_label: game_version_label(character.game_version, languages.ui).to_owned(),
        game_kind: GameKind::of_game_version(character.game_version),
        save_version: character.version,
        last_modified: source.last_modified,
        gold: character.gold,
        stash_gold: character.stash_gold,
        item_count: items.len(),
        files: source.files,
        error: character.item_error.clone().map(SaveError::Format),
        has_cube: has_cube(character),
        has_mercenary: character.has_mercenary,
        homonym_folders: Vec::new(),
    };
    CharacterDetail {
        character: info,
        items,
        hidden_cells,
        hidden_items,
        inventory_carry_conflicts,
        experience: experience(kind, character),
        weapon_set_in_hand: character.weapon_set_in_hand,
        stats,
        mercenary_stats,
        mercenary,
        quests: QuestAct::all(&character.quests, &character.waypoints, languages.ui),
        skills,
        auras,
    }
}

/// The records of all the items of `character`, read from its save `bytes`, described in `language`
/// with the tables of the kind of game `kind`, and whether the scan ignores each of them
/// ([`is_ignored`]). The ignored items have their record too: the statistics name their sources by
/// their index among all the items.
fn described_items(
    kind: GameKind,
    character: &Character,
    bytes: &[u8],
    owner: &Owner<'_>,
    language: Language,
) -> (Vec<ItemRecord>, Vec<bool>) {
    let level = description_level(character);
    let located = character
        .items
        .iter()
        .map(|item| (item, character_location(item)))
        .chain(fixed(&character.merc_items, Location::Mercenary))
        .chain(fixed(&character.corpse_items, Location::Corpse))
        .chain(fixed(&character.golem_items, Location::Golem));
    located
        .enumerate()
        .map(|(number, (item, location))| {
            let described = describer_of(kind, item).describe_item(item, level, language);
            let record = owner.record(
                (number, item.identifier),
                described,
                location,
                position(item),
                item_hash(bytes, item),
            );
            (record, is_ignored(kind, item))
        })
        .unzip()
}

/// Slot number of the item of `record`, `None` when neither the character nor its mercenary wears
/// it.
fn slot_of(record: &ItemRecord) -> Option<u16> {
    matches!(record.location, Location::Equipped(_) | Location::Mercenary).then_some(record.x)
}

/// What `read` answers, given the names of the sources of the values of a character whose items
/// have the records `items`, in `language`.
fn with_names<T>(
    kind: GameKind,
    items: &[ItemRecord],
    language: Language,
    read: impl FnOnce(&SourceNames<'_>) -> T,
) -> T {
    let describer = ItemDescriber::game(kind);
    read(&SourceNames {
        item: &|index| items[index].item.name.clone(),
        item_id: &|index| items[index].id.clone(),
        item_slot: &|index| slot_of(&items[index]),
        set: &|set_key| describer.set_name(set_key, language),
        skill: &|id| skill_name(describer, id, language),
    })
}

/// The statistics of `character` and of its mercenary, if known, with the auras and the skills of
/// `choice` and the hands that it exchanges, and the auras that act on them, at the levels that this choice gives. `info` is the information of that character, read from its save
/// `bytes` by a scan whose item keys were `keys`.
pub(crate) fn statistics_with(
    info: &CharacterInfo,
    character: &Character,
    bytes: &[u8],
    keys: &ItemKeys,
    languages: Languages,
    choice: &SheetChoice,
) -> (CharacterStats, Option<MercenaryStats>, Vec<AuraOption>) {
    let kind = GameKind::describing(character.game_version);
    let owner = Owner {
        kind: OwnerKind::Character,
        id: &info.id,
        name: &info.name,
        class_name: Some(&info.class_name),
        class_id: Some(info.class_id),
        folder: &info.folder,
        key_name: &info.name,
        keys,
        ui: languages.ui,
    };
    let (items, _) = described_items(kind, character, bytes, &owner, languages.items);
    // the items keep their real slots: only the values are those of the hands exchanged
    let simulated = with_hands_exchanged(kind, character, choice.exchanged_hands);
    let values = with_names(kind, &items, languages.items, |names| {
        wearers(kind, &simulated, &items, names, languages, choice)
    });
    (values.stats, values.mercenary_stats, values.auras)
}

/// The experience of `character` and the experience that reaches its level and the next one,
/// in the tables of the kind of game `kind`; none if `experience.txt` does not hold its level.
fn experience(kind: GameKind, character: &Character) -> Option<CharacterExperience> {
    let level = Experience::game(kind).level(character.level)?;
    Some(CharacterExperience {
        experience: character.experience,
        level_experience: level.level_experience,
        next_level_experience: level.next_level_experience,
    })
}

/// A character and its mercenary, as their items and the auras change them.
struct Wearers {
    /// The statistics of the character.
    stats: CharacterStats,
    /// The statistics of its mercenary, if known.
    mercenary_stats: Option<MercenaryStats>,
    /// Its mercenary, if known.
    mercenary: Option<MercenaryInfo>,
    /// The auras that act on one or the other.
    auras: Vec<AuraOption>,
}

/// The statistics of `character` and of its mercenary, its mercenary and the auras that act on
/// them, with the tables of the kind of game `kind`, with the auras and the skills of `choice`. The
/// aura of the character itself is the one that a button holds. `records` are the records of all
/// its items: those of the character, then those of the mercenary. `character_names` names the sources of the character.
fn wearers(
    kind: GameKind,
    character: &Character,
    records: &[ItemRecord],
    character_names: &SourceNames<'_>,
    languages: Languages,
    choice: &SheetChoice,
) -> Wearers {
    let describer = ItemDescriber::game(kind);
    let character_records = &records[..character.items.len()];
    let statistics = character_statistics(kind, character);
    let dexterity = statistics
        .equipped
        .each_ref()
        .map(|values| values.dexterity);
    let defense = [
        (WeaponSet::First, dexterity[0]),
        (WeaponSet::Second, dexterity[1]),
    ]
    .map(|(weapon_set, dexterity)| {
        let defense = character_defense(kind, character, weapon_set, dexterity);
        DetailedValue::of_defense(defense, character_names)
    });
    // Battle Command alone changes the levels of the auras: the auras chosen are not known yet
    let chosen = AuraChoice {
        timed: choice.timed_skills.clone(),
        ..AuraChoice::default()
    };
    let sets = [WeaponSet::First, WeaponSet::Second];
    let available = AvailableAuras {
        character: sets.map(|set| available_auras(kind, character, set, &chosen)),
        mercenary: sets.map(|set| available_mercenary_auras(kind, character, set, &chosen)),
    };
    let held = HeldSkills::of_each_set(kind, character, choice.buttons);
    let own = held.each_ref().map(HeldSkills::own_aura);
    let auras = AuraChoice {
        mercenary_timed: choice.mercenary_timed_skills.clone(),
        ..aura_choice(
            &available,
            choice.auras.as_deref(),
            own,
            &choice.timed_skills,
        )
    };
    let timed_skills = available_timed_skills(kind, character, &auras);
    let skill_names = SkillNames {
        skills: describer.skills_and_classes,
        strings: describer.strings,
        language: languages.items,
        sources: character_names,
    };
    let [first, second] = held;
    let skill_buttons = [(first, &timed_skills[0]), (second, &timed_skills[1])]
        .map(|(held, timed)| Some(held.with_values(&auras, timed, &skill_names)));
    let timed_skills = timed_skills.map(|skills| {
        let options = skills.into_iter();
        options
            .map(|skill| TimedSkillOption::new(skill, &choice.timed_skills, &skill_names))
            .collect()
    });
    let with_skills = [WeaponSet::First, WeaponSet::Second].map(|weapon_set| {
        character_with_skills(kind, character, weapon_set, &auras, languages.items)
            .map(|values| StatsWithSkills::new(values, character_names))
    });
    let two_weapons = [WeaponSet::First, WeaponSet::Second].map(|weapon_set| {
        character_two_weapons(kind, character, weapon_set, &auras)
            .map(|weapons| weapons.map(|weapon| WeaponStats::new(weapon, character_names)))
    });
    let passive_skills = [WeaponSet::First, WeaponSet::Second].map(|weapon_set| {
        character_passive_lines(kind, character, weapon_set, &auras, languages.items)
            .into_iter()
            .map(|skill| PassiveSkill::new(skill, character_names))
            .collect()
    });
    let [first, second] = [WeaponSet::First, WeaponSet::Second].map(|weapon_set| {
        let advanced = character_advanced_lines(kind, character, weapon_set, languages.items);
        let (chances, advanced) = character_passive_chances(
            kind,
            character,
            weapon_set,
            &auras,
            languages.items,
            advanced,
        );
        let chances: Vec<PassiveChance> = chances
            .into_iter()
            .map(|chance| PassiveChance::new(chance, character_names))
            .collect();
        (chances, advanced_stat_lines(advanced, character_names))
    });
    let stats = CharacterStats {
        passive_chances: [first.0, second.0],
        passive_skills,
        timed_skills,
        with_skills,
        two_weapons: (two_weapons != [None, None]).then_some(two_weapons),
        skill_buttons,
        ..CharacterStats::new(
            statistics,
            character_breakdown(kind, character)
                .map(|breakdown| StatBreakdown::new(breakdown, character_names)),
            [first.1, second.1],
            defense,
            [WeaponSet::First, WeaponSet::Second].map(|weapon_set| {
                let rating = character_attack_rating(kind, character, weapon_set);
                DetailedValue::of_attack_rating(rating, character_names)
            }),
            [WeaponSet::First, WeaponSet::Second].map(|weapon_set| {
                character_damage(kind, character, weapon_set)
                    .map(|damages| character_names.damages(damages))
            }),
            [WeaponSet::First, WeaponSet::Second].map(|weapon_set| {
                ids(
                    character_unusable(kind, character, weapon_set),
                    character_records,
                )
            }),
        )
    };
    let mercenary_records = &records[character.items.len()..];
    let mercenary_item = |index: usize| mercenary_records[index].item.name.clone();
    let mercenary_item_id = |index: usize| mercenary_records[index].id.clone();
    let mercenary_item_slot = |index: usize| slot_of(&mercenary_records[index]);
    let mercenary_names = SourceNames {
        item: &mercenary_item,
        item_id: &mercenary_item_id,
        item_slot: &mercenary_item_slot,
        ..*character_names
    };
    let mercenary_skill_names = SkillNames {
        sources: &mercenary_names,
        ..skill_names
    };
    let mercenary_timed_skills = available_mercenary_timed_skills(kind, character, &auras)
        .into_iter()
        .map(|skill| {
            let chosen = &choice.mercenary_timed_skills;
            TimedSkillOption::new(skill, chosen, &mercenary_skill_names)
        })
        .collect();
    let mercenary_stats = mercenary_statistics(kind, character)
        .zip(mercenary_breakdown(kind, character))
        .zip(mercenary_advanced_lines(kind, character, languages.items))
        .zip(mercenary_attack_rating(kind, character))
        .zip(ShownMercenarySkills::of(
            kind,
            character,
            choice.mercenary_skill,
        ))
        .map(
            |((((statistics, breakdown), advanced), attack_rating), shown)| {
                let defense = mercenary_defense(
                    kind,
                    character,
                    statistics.base.dexterity,
                    statistics.equipped.dexterity,
                )
                .expect("a mercenary with statistics has a defense");
                let with_skills = [WeaponSet::First, WeaponSet::Second].map(|weapon_set| {
                    mercenary_with_skills(kind, character, weapon_set, &auras, languages.items)
                        .map(|values| StatsWithSkills::new(values, &mercenary_names))
                });
                // the same two weapons, with the auras of each weapon set of the character
                let [first, second] = [WeaponSet::First, WeaponSet::Second]
                    .map(|weapon_set| mercenary_two_weapons(kind, character, weapon_set, &auras));
                let two_weapons =
                    first
                        .zip(second)
                        .map(|([right, left], [other_right, other_left])| {
                            [[right, other_right], [left, other_left]]
                                .map(|weapon| MercenaryWeaponStats::new(weapon, &mercenary_names))
                        });
                MercenaryStats {
                    with_skills,
                    two_weapons,
                    skills: MercenarySkills::new(
                        kind,
                        character,
                        shown,
                        &auras,
                        &mercenary_skill_names,
                    ),
                    ..MercenaryStats::new(
                        statistics,
                        StatBreakdown::new(breakdown, &mercenary_names),
                        advanced_stat_lines(advanced, &mercenary_names),
                        DetailedValue::of_defense(defense, &mercenary_names),
                        DetailedValue::of_attack_rating(attack_rating, &mercenary_names),
                        mercenary_damage(kind, character)
                            .map(|damages| mercenary_names.damages(damages)),
                        ids(mercenary_unusable(kind, character), mercenary_records),
                    )
                }
            },
        );
    let mercenary = mercenary_identity::identity(
        Mercenaries::game(kind),
        character,
        describer.strings,
        describer.skills_and_classes,
        languages.ui,
    )
    .map(|identity| {
        let skill_level =
            mercenary_variant_skill_level(kind, describer.skills_and_classes, character);
        MercenaryInfo::new(
            identity,
            skill_level.unwrap_or_default(),
            mercenary_item_auras(kind, character),
            &mercenary_skill_names,
        )
    });
    Wearers {
        stats: CharacterStats {
            mercenary_timed_skills,
            ..stats
        },
        mercenary_stats,
        mercenary,
        auras: AuraOption::all(&available, character_names, &mercenary_names),
    }
}

/// The advanced statistics `lines` of a wearer, their sources named by `names`.
fn advanced_stat_lines(lines: Vec<AdvancedLine>, names: &SourceNames<'_>) -> Vec<AdvancedStatLine> {
    lines
        .into_iter()
        .map(|line| AdvancedStatLine::new(line, names))
        .collect()
}

/// The skill trees of `character`, its sources named by `names`, with the tables of the kind of
/// game `kind`.
fn skill_trees(
    kind: GameKind,
    character: &Character,
    names: &SourceNames<'_>,
    languages: Languages,
) -> SkillTrees {
    let describer = ItemDescriber::game(kind);
    let levels = [WeaponSet::First, WeaponSet::Second].map(|weapon_set| {
        character_skills(kind, describer.skills_and_classes, character, weapon_set)
    });
    SkillTrees::new(
        character.class_id,
        levels,
        &SkillNames {
            skills: describer.skills_and_classes,
            strings: describer.strings,
            language: languages.items,
            sources: names,
        },
    )
}

/// The name of the skill `id` in `language`, in the tables of `describer`.
fn skill_name(describer: ItemDescriber<'_>, id: i32, language: Language) -> String {
    describer
        .skills_and_classes
        .skill_name(describer.strings, id, language)
}

/// Whether `location` is one of the grids of a character: inventory, personal stash, cube.
fn is_grid(location: Location) -> bool {
    matches!(
        location,
        Location::Inventory | Location::Stash | Location::Cube
    )
}

/// The ids of the items at `indexes` in the records `records` of their owner.
fn ids(indexes: Vec<usize>, records: &[ItemRecord]) -> Vec<String> {
    indexes
        .into_iter()
        .map(|index| records[index].id.clone())
        .collect()
}

/// The items of a list that all lie at `location`.
fn fixed(items: &[Item], location: Location) -> impl Iterator<Item = (&Item, Location)> {
    items.iter().map(move |item| (item, location))
}

#[cfg(test)]
mod tests {
    use d2r_core::move_buffer::content_hash;
    use d2r_core::placement::attributes::WeaponSet;
    use d2r_core::quest_status::QuestState;
    use d2r_core::scan_labels::Location;
    use d2r_core::statistics::{character_statistics, mercenary_statistics};
    use d2r_game_data::codec_tables::Category;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::language::Language;
    use d2r_game_data::skills_and_classes::{SkillsAndClasses, tree_name};
    use d2r_game_data::string_table::StringTable;
    use d2r_save::character::{Character, read_d2s};
    use d2r_save::error::ReadError;
    use d2r_save::item::{Item, Mode, QualityData};
    use d2r_test_tag::tag;

    use super::{Source, readable, scan_character, statistics_with};
    use crate::save_store::{SaveError, SaveStore, SaveStoreError};
    use crate::scan::item_keys::{ItemKeys, number_of};
    use crate::scan::items_dto::{ContentHash, ItemRecord, OwnerKind};
    use crate::scan::passive_chances_dto::PassiveChanceKind;
    use crate::scan::passive_skills_dto::PassiveSkill;
    use crate::scan::quests_dto::QuestAct;
    use crate::scan::saves_dto::{
        CarryConflict, CharacterDetail, CharacterExperience, CharacterInfo, MercenaryAura,
        MercenaryInfo, OccupiedCells,
    };
    use crate::scan::sheet_choice::SheetChoice;
    use crate::scan::skill_buttons_dto::SkillValuesKind;
    use crate::scan::skills_dto::{SkillBonus, SkillBonusKind, SkillTrees};
    use crate::scan::statistics_dto::{
        AdvancedStatLine, CharacterStats, DamageKind, DamageLine, DamageSourceLine, DetailedValue,
        MercenaryStats, SourceKind, SourceLine, StatsWithSkills,
    };
    use crate::scan::{Languages, MiscItems, ScanView};
    use crate::testing::save_store::{FakeStore, saves};
    use crate::time::timestamp::Timestamp;

    /// Defense per character level, in eighths.
    const ITEM_ARMOR_PERLEVEL: i32 = 214;
    /// `item_aura` (`itemstatcost.txt`), the skill in its layer.
    const ITEM_AURA: i32 = 151;
    /// `*Id` of Fanaticism (`skills.txt`).
    const FANATICISM: i32 = 122;
    /// `*ID` of the Hellfire Torch in `uniqueitems.txt`.
    const TORCH: u16 = 400;

    const ENGLISH: Languages = Languages {
        ui: Language::En,
        items: Language::En,
    };

    /// The id of the listed item of `detail` named `name`.
    fn id_of(detail: &CharacterDetail, name: &str) -> String {
        detail
            .items
            .iter()
            .find(|record| record.item.name == name)
            .expect("a listed item")
            .id
            .clone()
    }

    /// Scans the character `file` of the fake store, its folder being `folder`.
    fn scan(store: &FakeStore, file: &str, folder: &str, languages: Languages) -> CharacterDetail {
        let path = saves(file);
        let folder_files = store
            .list(path.parent().expect("folder of the file"))
            .expect("listable folder");
        let read = store
            .read(&path)
            .map_err(SaveError::Store)
            .and_then(|bytes| Ok((read_d2s(&bytes).map_err(SaveError::Format)?, bytes)));
        scan_character(
            read.as_ref()
                .map(|(character, bytes)| (character, bytes.as_slice()))
                .map_err(Clone::clone),
            &path,
            store.metadata(&path).expect("metadata"),
            folder,
            &folder_files,
            ScanView {
                languages,
                misc_items: MiscItems::Hidden,
                keys: &ItemKeys::default(),
            },
        )
    }

    #[tag(unit)]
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
                    game_version: 0,
                    game_version_label: String::new(),
                    game_kind: None,
                    save_version: 0,
                    last_modified: Timestamp::from_millis(1_767_225_600_000),
                    gold: 0,
                    stash_gold: 0,
                    item_count: 0,
                    files: vec!["Azula.d2s".to_owned()],
                    error: Some(SaveError::Store(SaveStoreError::Unreadable {
                        file: saves("Mules/Azula.d2s"),
                        reason: "access denied".to_owned(),
                    })),
                    has_cube: false,
                    has_mercenary: false,
                    homonym_folders: Vec::new(),
                },
                items: Vec::new(),
                hidden_cells: Vec::new(),
                hidden_items: Vec::new(),
                inventory_carry_conflicts: Vec::new(),
                experience: None,
                weapon_set_in_hand: WeaponSet::First,
                stats: CharacterStats::default(),
                mercenary_stats: None,
                mercenary: None,
                quests: Vec::new(),
                skills: SkillTrees::default(),
                auras: Vec::new(),
            }
        );
    }

    #[tag(unit)]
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
                Some(SaveError::Format(ReadError::InvalidSignature { found: 0 }))
            )
        );
    }

    #[tag(unit)]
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
    const EIKAR: &[u8] = include_bytes!("../../../../testdata/saves/Eikar.d2s");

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

    #[tag(integration)]
    #[test]
    fn each_listed_item_carries_the_content_hash_of_its_bytes_in_the_save() {
        let character = read_d2s(EIKAR).expect("reference save");
        let records = eikar("", ENGLISH).items;
        assert_eq!(records.len(), 29);
        let (hashes, expected): (Vec<_>, Vec<_>) = records
            .iter()
            .map(|record| {
                let identifiers: Vec<_> = character.items.iter().map(|i| i.identifier).collect();
                let item = &character.items[number_of(&record.id, &identifiers)];
                (
                    record.content_hash,
                    ContentHash(content_hash(&EIKAR[item.byte_range.clone()])),
                )
            })
            .unzip();
        assert_eq!(hashes, expected);
    }

    #[tag(integration)]
    #[test]
    fn the_quests_and_waypoints_of_the_save_are_named_in_the_interface_language() {
        let character = read_d2s(EIKAR).expect("reference save");
        let french_interface = Languages {
            ui: Language::Fr,
            items: Language::En,
        };
        let quests = eikar("", french_interface).quests;
        assert_eq!(
            quests,
            QuestAct::all(&character.quests, &character.waypoints, Language::Fr)
        );
        // Normal: Sisters' Burial Grounds done
        assert_eq!(
            (
                quests[0].quests[1].name.as_str(),
                quests[0].quests[1].difficulties[0].state
            ),
            ("Le cimetière des Sœurs", QuestState::Done)
        );
    }

    #[tag(integration)]
    #[test]
    fn the_skill_trees_their_skills_and_their_sources_are_named_in_the_item_language() {
        let french_interface = Languages {
            ui: Language::Fr,
            items: Language::En,
        };
        let detail = eikar("", french_interface);
        let skills = &detail.skills;
        let strings = StringTable::game();
        assert_eq!(
            skills
                .trees
                .iter()
                .map(|tree| tree.name.clone())
                .collect::<Vec<_>>(),
            (1..=3)
                .map(|page| tree_name(strings, 7, page, Language::En))
                .collect::<Vec<_>>()
        );
        // Ring of Fire, 20 points, a fire skill raised by Magefist
        let ring_of_fire = skills
            .trees
            .iter()
            .flat_map(|tree| &tree.skills)
            .find(|cell| cell.id == 394)
            .expect("a skill of the Warlock");
        let item = |name: &str, value| SourceLine {
            kind: SourceKind::Item,
            name: Some(name.to_owned()),
            item_id: Some(id_of(&detail, name)),
            pieces: None,
            level: None,
            origin: None,
            passive_aura_points: None,
            value,
        };
        assert_eq!(
            (
                ring_of_fire.name.clone(),
                ring_of_fire.base,
                ring_of_fire.levels,
                &ring_of_fire.sources[1]
            ),
            (
                SkillsAndClasses::game(GameKind::Warlock).skill_name(strings, 394, Language::En),
                20,
                [29, 26],
                &vec![
                    SourceLine {
                        kind: SourceKind::Base,
                        name: None,
                        item_id: None,
                        pieces: None,
                        level: None,
                        origin: None,
                        passive_aura_points: None,
                        value: 20,
                    },
                    item("Harlequin Crest", 2),
                    item("Mara's Kaleidoscope", 2),
                    item("Arachnid Mesh", 1),
                    item("Magefist", 1),
                ]
            )
        );
        assert_eq!(skills.item_skills, []);
        let bonus = |kind, value, target: Option<&str>, name: &str| SkillBonus {
            kind,
            value,
            target: target.map(str::to_owned),
            source: SourceKind::Item,
            name: Some(name.to_owned()),
            item_id: Some(id_of(&detail, name)),
            pieces: None,
        };
        let all_skills = [
            bonus(SkillBonusKind::AllSkills, 2, None, "Harlequin Crest"),
            bonus(SkillBonusKind::AllSkills, 2, None, "Mara's Kaleidoscope"),
            bonus(SkillBonusKind::AllSkills, 1, None, "Arachnid Mesh"),
        ];
        let fire_skills = bonus(
            SkillBonusKind::ElementSkills,
            1,
            Some("to Fire Skills"),
            "Magefist",
        );
        // the weapon of the set I, Measured Wrath, names its skills in the item language
        let wrath = "Measured Wrath";
        assert_eq!(
            skills.bonuses,
            [
                [
                    all_skills.to_vec(),
                    vec![
                        bonus(SkillBonusKind::ClassSkills, 1, None, wrath),
                        fire_skills.clone(),
                        bonus(SkillBonusKind::Skill, 2, Some("Flame Wave"), wrath),
                        bonus(SkillBonusKind::Skill, 2, Some("Ring of Fire"), wrath),
                        bonus(SkillBonusKind::Skill, 1, Some("Summon Tainted"), wrath),
                    ],
                ]
                .concat(),
                [all_skills.to_vec(), vec![fire_skills]].concat(),
            ]
        );
    }

    #[tag(integration)]
    #[test]
    fn the_mercenary_is_named_in_the_interface_language() {
        let french_interface = Languages {
            ui: Language::Fr,
            items: Language::En,
        };
        assert_eq!(
            eikar("", french_interface).mercenary,
            Some(MercenaryInfo {
                name: "Alhizir".to_owned(),
                kind: "Mercenaire du désert".to_owned(),
                act: 2,
                difficulty: 3,
                variant: "Immobilisation sacrée".to_owned(),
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
                dead: false,
                level: 94,
                experience: 110_609_912,
                level_experience: 109_124_600,
                next_level_experience: Some(112_632_000),
            })
        );
    }

    #[tag(integration)]
    #[test]
    fn a_passive_skill_changes_the_statistics_and_is_named_in_the_item_language() {
        let file = "Lydia.d2s";
        let bytes = include_bytes!("../../../../testdata/saves/Lydia.d2s").to_vec();
        let store = FakeStore::new(&[], &[""]).with_file(file, Ok(bytes), 1_767_225_600_000);
        let french_items = scan(&store, file, "", FRENCH_ITEMS).stats.with_skills;
        // Penetrate at level 2: 45 % of 1048
        let penetrate = SourceLine {
            kind: SourceKind::Skill,
            name: Some("Pénétrer".to_owned()),
            item_id: None,
            pieces: None,
            level: Some(2),
            origin: None,
            passive_aura_points: None,
            value: 471,
        };
        for values in french_items {
            let rating = values.and_then(|values| values.attack_rating);
            let rating = rating.expect("an attack rating with the skills");
            assert_eq!(rating.value, 1519);
            assert_eq!(rating.sources.last(), Some(&penetrate));
        }
        assert_eq!(eikar("", FRENCH_ITEMS).stats.with_skills, [None, None]);
    }

    #[tag(integration)]
    #[test]
    fn the_passive_skills_are_listed_for_each_weapon_set_in_the_item_language() {
        let file = "Anjali.d2s";
        let bytes = include_bytes!("../../../../testdata/saves/Anjali.d2s").to_vec();
        let store = FakeStore::new(&[], &[""]).with_file(file, Ok(bytes), 1_767_225_600_000);
        let detail = scan(&store, file, "", FRENCH_ITEMS);
        assert_eq!(detail.weapon_set_in_hand, WeaponSet::Second);
        let [first, second] = detail.stats.passive_skills;
        // Weapon Block, at level 7 with a claw in each hand on the tab II
        let skill = |skill_id, name: &str, line: &str| PassiveSkill {
            skill_id,
            name: name.to_owned(),
            level: 7,
            lines: vec![line.to_owned()],
        };
        assert_eq!(first, []);
        assert_eq!(second, [skill(263, "Blocage des armes", "46% de chances")]);
    }

    /// The sword of the weapon set I of Picsou gives a Deadly Strike, and his Blade Mastery counts
    /// with this set alone.
    #[tag(integration)]
    #[test]
    fn a_chance_that_a_skill_and_an_item_give_replaces_the_line_of_the_item() {
        let file = "Picsou.d2s";
        let bytes = include_bytes!("../../../../testdata/saves/Picsou.d2s").to_vec();
        let store = FakeStore::new(&[], &[""]).with_file(file, Ok(bytes), 1_767_225_600_000);
        let stats = scan(&store, file, "", FRENCH_ITEMS).stats;
        let [first, second] = &stats.passive_chances;
        // one for each sword
        let values: Vec<_> = first
            .iter()
            .map(|chance| {
                let weapon = chance.weapon.as_ref().expect("one of two weapons");
                (chance.kind, chance.value, weapon.name.as_str())
            })
            .collect();
        let kind = PassiveChanceKind::CriticalStrike;
        assert_eq!(
            values,
            [(kind, 35, "Grand chagrin"), (kind, 19, "Épée de phase")]
        );
        let critical_strike = &first[0];
        assert_eq!(
            critical_strike.text,
            "35% de chances d’infliger un coup critique"
        );
        let sources: Vec<(&str, i64)> = critical_strike
            .rolls
            .iter()
            .flat_map(|roll| &roll.sources)
            .map(|source| (source.name.as_deref().expect("a name"), source.value))
            .collect();
        assert_eq!(sources[0], ("Maîtrise de l'épée", 19));
        assert_eq!(sources[1].1, 20);
        assert_eq!(second, &[]);
        let has_deadly_strike = |lines: &Vec<AdvancedStatLine>| {
            lines.iter().any(|line| line.stat == "item_deadlystrike")
        };
        assert!(!stats.advanced.iter().any(has_deadly_strike));
    }

    /// Picsou holds two swords with the weapon set I and two wands with the set II.
    #[tag(integration)]
    #[test]
    fn each_of_two_weapons_has_its_own_values_named_in_the_item_language() {
        let file = "Picsou.d2s";
        let bytes = include_bytes!("../../../../testdata/saves/Picsou.d2s").to_vec();
        let store = FakeStore::new(&[], &[""]).with_file(file, Ok(bytes), 1_767_225_600_000);
        let detail = scan(&store, file, "", FRENCH_ITEMS);
        let sets = detail.stats.two_weapons.clone().expect("two weapons");
        let swords = sets[0].as_ref().expect("two swords").each_ref();
        let shown = swords.map(|weapon| {
            let with_skills = weapon.with_skills.clone().expect("a mastery");
            let rating = with_skills.attack_rating.expect("a mastery");
            let mastery = rating.sources.last().expect("a mastery").name.clone();
            (weapon.name.as_str(), rating.value, mastery)
        });
        let mastery = Some("Maîtrise de l'épée".to_owned());
        assert_eq!(
            shown,
            [
                ("Grand chagrin", 1742, mastery.clone()),
                ("Épée de phase", 1742, mastery)
            ]
        );
        assert_eq!(swords[0].item_id, id_of(&detail, "Grand chagrin"));
        assert!(sets[1].is_some());
        assert_eq!(eikar("", FRENCH_ITEMS).stats.two_weapons, None);
    }

    /// No reference mercenary holds two swords: this one is a barbarian of act 5 in Hell (type 38,
    /// `1hs-Hell` of `hireling.txt`) of level 92, with the two swords of Picsou, of 31–35 damage
    /// each. To check in the game.
    #[tag(integration)]
    #[test]
    fn each_of_the_two_swords_of_a_mercenary_has_its_own_values_and_no_single_damage() {
        let bytes = include_bytes!("../../../../testdata/saves/Picsou.d2s");
        let mut character = read_d2s(bytes).expect("reference save");
        let swords = character.items.drain(69..=70).collect();
        let character = Character {
            mercenary_type: Some(38),
            mercenary_experience: Some(110_609_912),
            merc_items: swords,
            ..character
        };
        let detail = azula_of(character, bytes, FRENCH_ITEMS, MiscItems::Hidden);
        let mercenary = detail.mercenary_stats.as_ref().expect("a known mercenary");
        assert_eq!(mercenary.unusable_items, [""; 0]);
        assert_eq!(mercenary.damage, None);
        let shown = mercenary.two_weapons.as_ref().expect("two swords");
        let shown = shown.each_ref().map(|weapon| {
            assert_eq!(weapon.with_skills, [None, None]);
            assert_eq!(weapon.item_id, id_of(&detail, &weapon.name));
            let damage = weapon.damage.iter().map(|line| (line.min, line.max));
            let rating = weapon.attack_rating.with_items;
            (weapon.name.as_str(), rating, damage.collect::<Vec<_>>())
        });
        // 1520 + 45 × 12 and 5 × (144 − 7); (73 + 31) and (77 + 35) × 322 % for the strength of
        // 222; the 400 damage and the fire damage of Grief count for it alone
        assert_eq!(
            shown,
            [
                ("Grand chagrin", 2745, vec![(734, 760), (5, 30)]),
                ("Épée de phase", 2745, vec![(334, 360)])
            ]
        );
        assert_eq!(mercenary.attack_rating.with_items, 2745);
        // its passive skill, with both weapon sets of its character
        for values in &mercenary.with_skills {
            let values = values.as_ref().expect("Iron Skin");
            let defense = values.defense.as_ref().expect("Iron Skin");
            let line = defense.sources.last().expect("a line");
            assert_eq!((line.kind, line.origin), (SourceKind::Skill, None));
            assert_eq!(line.name.as_deref(), Some("Galvanisation"));
        }
    }

    /// The mercenary of the test above, its character wielding a wand of Fanaticism 1 with the
    /// weapon set II: an ally gets 40 % of attack rating.
    #[tag(integration)]
    #[test]
    fn an_aura_of_a_weapon_set_of_the_character_changes_the_swords_of_its_mercenary() {
        let bytes = include_bytes!("../../../../testdata/saves/Picsou.d2s");
        let mut character = read_d2s(bytes).expect("reference save");
        let swords = character.items.drain(69..=70).collect();
        let wand = character
            .items
            .iter_mut()
            .find(|item| item.body_location == 11);
        wand.expect("a wand of the weapon set II")
            .stats
            .push(ItemStat {
                id: ITEM_AURA,
                layer: FANATICISM,
                value: 1,
            });
        let character = Character {
            mercenary_type: Some(38),
            mercenary_experience: Some(110_609_912),
            merc_items: swords,
            ..character
        };
        let detail = azula_of(character, bytes, FRENCH_ITEMS, MiscItems::Hidden);
        let mercenary = detail.mercenary_stats.expect("a known mercenary");
        for sword in mercenary.two_weapons.expect("two swords") {
            let ratings = sword.with_skills.map(|values| {
                let rating = values.and_then(|values| values.attack_rating);
                rating.map(|rating| rating.value)
            });
            assert_eq!(ratings, [None, Some(2745 + 1098)]);
        }
    }

    /// The line of `detail` of kind `kind`, of the item `name` when it has one, of value `value`.
    fn source_line(
        detail: &CharacterDetail,
        kind: SourceKind,
        name: Option<&str>,
        value: i64,
    ) -> SourceLine {
        SourceLine {
            kind,
            name: name.map(str::to_owned),
            item_id: name.map(|name| id_of(detail, name)),
            pieces: None,
            level: None,
            origin: None,
            passive_aura_points: None,
            value,
        }
    }

    #[tag(integration)]
    #[test]
    fn the_defense_of_the_character_names_its_sources_in_the_item_language() {
        let detail = eikar("", FRENCH_ITEMS);
        let line = |kind, name, value| source_line(&detail, kind, name, value);
        let [first, second] = &detail.stats.defense;
        // 259 in the game with the weapon set II; the grimoire is in the weapon set I
        assert_eq!(first.with_items, 383);
        assert_eq!(
            second,
            &DetailedValue {
                base: 5,
                with_items: 259,
                sources: vec![
                    line(SourceKind::Base, None, 5),
                    line(SourceKind::Item, Some("Cimier arlequin"), 102),
                    line(SourceKind::Item, Some("Maillon de l’araignée"), 126),
                    line(SourceKind::Item, Some("Poings du mage"), 25),
                    line(SourceKind::Dexterity, None, 1),
                ],
            }
        );
    }

    #[tag(integration)]
    #[test]
    fn the_attack_rating_of_the_character_names_its_sources_in_the_item_language() {
        let detail = eikar("", FRENCH_ITEMS);
        let line = |kind, name, value| source_line(&detail, kind, name, value);
        // 209 in the game with the weapon set II
        let expected = DetailedValue {
            base: 70,
            with_items: 209,
            sources: vec![
                line(SourceKind::Base, None, 70),
                line(SourceKind::Item, Some("Poigne de pierre"), 28),
                line(SourceKind::Item, Some("Tour inéluctable"), 76),
                line(SourceKind::Dexterity, None, 35),
            ],
        };
        assert_eq!(detail.stats.attack_rating, [expected.clone(), expected]);
    }

    #[tag(unit)]
    #[test]
    fn the_defense_of_the_character_counts_the_dexterity_of_each_weapon_set() {
        // `dexterity`: 40 on the dagger of the weapon set II, a quarter of it in the defense
        const DEXTERITY: i32 = 2;
        let character = Character {
            level: 50,
            strength: 100,
            dexterity: 100,
            items: vec![giving("dgr", 11, &[(DEXTERITY, 40)])],
            ..Character::default()
        };
        let defense = azula(character, ENGLISH).stats.defense;
        assert_eq!(defense.map(|defense| defense.with_items), [25, 35]);
    }

    #[tag(unit)]
    #[test]
    fn the_attack_rating_of_the_character_is_that_of_each_weapon_set() {
        // `tohit`: 10 on the dagger of the weapon set I, 20 on that of the weapon set II
        const ATTACK_RATING: i32 = 19;
        let character = Character {
            level: 50,
            strength: 100,
            dexterity: 100,
            items: vec![
                giving("dgr", 4, &[(ATTACK_RATING, 10)]),
                giving("dgr", 11, &[(ATTACK_RATING, 20)]),
            ],
            ..Character::default()
        };
        let [first, second] = azula(character, ENGLISH).stats.attack_rating;
        assert_eq!(first.with_items - first.base, 10);
        assert_eq!(second.with_items - second.base, 20);
    }

    #[tag(unit)]
    #[test]
    fn the_damage_of_the_character_is_that_of_the_weapon_of_each_weapon_set() {
        // a dagger in the weapon set I, a club in the weapon set II
        let damage = |items| {
            let character = Character {
                class_id: 4,
                level: 50,
                strength: 100,
                dexterity: 100,
                items,
                ..Character::default()
            };
            azula(character, FRENCH_ITEMS).stats.damage
        };
        let [first, second] = damage(vec![giving("dgr", 4, &[]), giving("clb", 11, &[])]);
        let weapon = |damage: Option<Vec<DamageLine>>| {
            let lines = damage.expect("the damages of one weapon");
            assert_eq!(lines.len(), 1);
            assert_eq!(lines[0].kind, DamageKind::Physical);
            lines[0].sources[0].name.clone()
        };
        assert_eq!(weapon(first).as_deref(), Some("Dague"));
        assert_eq!(weapon(second).as_deref(), Some("Massue"));
        // a barbarian with a weapon in each hand in the weapon set I, bare hands in the other
        let [first, second] = damage(vec![giving("dgr", 4, &[]), giving("clb", 5, &[])]);
        assert_eq!(first, None);
        assert!(second.is_some());
    }

    /// The detail of Ilda, its items named in French.
    fn ilda_in_french() -> CharacterDetail {
        let file = "Ilda.d2s";
        let bytes = include_bytes!("../../../../testdata/saves/Ilda.d2s").to_vec();
        let store = FakeStore::new(&[], &[""]).with_file(file, Ok(bytes), 1_767_225_600_000);
        let french_items = Languages {
            ui: Language::En,
            items: Language::Fr,
        };
        scan(&store, file, "", french_items)
    }

    #[tag(integration)]
    #[test]
    fn the_defense_of_the_mercenary_names_its_sources_in_the_item_language() {
        let detail = ilda_in_french();
        let line = |kind, name: Option<&str>, value| SourceLine {
            kind,
            name: name.map(str::to_owned),
            item_id: name.map(|name| id_of(&detail, name)),
            pieces: None,
            level: None,
            origin: None,
            passive_aura_points: None,
            value,
        };
        // its type in Hell at level 90 and a quarter of its dexterity, its Andariel's Visage,
        // its armour of Treachery and the quarter of the dexterity they add: 2,568 in the game
        assert_eq!(
            detail
                .mercenary_stats
                .as_ref()
                .expect("a known mercenary")
                .defense,
            DetailedValue {
                base: 1487,
                with_items: 2568,
                sources: vec![
                    line(SourceKind::Base, None, 1487),
                    line(SourceKind::Item, Some("Visage d’Andarielle"), 359),
                    line(SourceKind::Item, Some("Traîtrise"), 721),
                    line(SourceKind::Dexterity, None, 1),
                ],
            }
        );
    }

    #[tag(integration)]
    #[test]
    fn the_attack_rating_of_the_mercenary_names_its_sources_in_the_item_language() {
        let detail = ilda_in_french();
        let mercenary = detail.mercenary_stats.as_ref().expect("a known mercenary");
        let line = |kind, value| source_line(&detail, kind, None, value);
        // the 182 % of its Insight are a single part, that of the percent
        assert_eq!(
            mercenary.attack_rating,
            DetailedValue {
                base: 2506,
                with_items: 7137,
                sources: vec![
                    line(SourceKind::Base, 2506),
                    line(SourceKind::Dexterity, 25),
                    line(SourceKind::Percent, 4606),
                ],
            }
        );
    }

    #[tag(integration)]
    #[test]
    fn the_damage_of_the_mercenary_names_its_sources_in_the_item_language() {
        let detail = ilda_in_french();
        let damage = &detail
            .mercenary_stats
            .as_ref()
            .and_then(|mercenary| mercenary.damage.as_ref())
            .expect("a known mercenary with one weapon");
        // the physical, fire and poison damages of its Insight voulge
        assert_eq!(
            damage
                .iter()
                .map(|line| (line.kind, line.min, line.max))
                .collect::<Vec<_>>(),
            [
                (DamageKind::Physical, 511, 2943),
                (DamageKind::Fire, 5, 30),
                (DamageKind::Poison, 75, 75),
            ]
        );
        assert_eq!(
            damage[1].sources,
            [DamageSourceLine {
                kind: SourceKind::Item,
                name: Some("Spiritualité".to_owned()),
                item_id: Some(id_of(&detail, "Spiritualité")),
                pieces: None,
                level: None,
                origin: None,
                points: None,
                min: 5,
                max: 30,
            }]
        );
    }

    #[tag(integration)]
    #[test]
    fn the_variant_skill_level_of_the_mercenary_names_its_sources_in_the_item_language() {
        let file = "Ilda.d2s";
        let bytes = include_bytes!("../../../../testdata/saves/Ilda.d2s").to_vec();
        let store = FakeStore::new(&[], &[""]).with_file(file, Ok(bytes), 1_767_225_600_000);
        let french_items = Languages {
            ui: Language::En,
            items: Language::Fr,
        };
        let detail = scan(&store, file, "", french_items);
        let mercenary = detail.mercenary.clone().expect("a known mercenary");
        // Prayer in Hell at level 90, and +2 to all skills on Andariel's Visage
        assert_eq!(
            (
                mercenary.variant_skill_level,
                mercenary.variant_skill_level_with_items,
                mercenary.variant_skill_level_sources
            ),
            (
                18,
                20,
                vec![
                    SourceLine {
                        kind: SourceKind::Base,
                        name: None,
                        item_id: None,
                        pieces: None,
                        level: None,
                        origin: None,
                        passive_aura_points: None,
                        value: 18,
                    },
                    SourceLine {
                        kind: SourceKind::Item,
                        name: Some("Visage d’Andarielle".to_owned()),
                        item_id: Some(id_of(&detail, "Visage d’Andarielle")),
                        pieces: None,
                        level: None,
                        origin: None,
                        passive_aura_points: None,
                        value: 2,
                    },
                ]
            )
        );
    }

    #[tag(integration)]
    #[test]
    fn the_auras_of_the_items_of_the_mercenary_are_named_in_the_item_language() {
        let file = "Valhara.d2s";
        let bytes = include_bytes!("../../../../testdata/saves/Valhara.d2s").to_vec();
        let store = FakeStore::new(&[], &[""]).with_file(file, Ok(bytes), 1_767_225_600_000);
        let french_items = Languages {
            ui: Language::En,
            items: Language::Fr,
        };
        let detail = scan(&store, file, "", french_items);
        let mercenary = detail.mercenary.clone().expect("a known mercenary");
        // Level 20 Concentration Aura When Equipped on the Pride its mercenary wears
        assert_eq!(
            mercenary.auras,
            vec![MercenaryAura {
                skill: "Concentration".to_owned(),
                name: "Concentration".to_owned(),
                element: None,
                level: 20,
                sources: vec![SourceLine {
                    kind: SourceKind::Item,
                    name: Some("Fierté".to_owned()),
                    item_id: Some(id_of(&detail, "Fierté")),
                    pieces: None,
                    level: None,
                    origin: None,
                    passive_aura_points: None,
                    value: 20,
                }],
            }]
        );
    }

    /// Qarom has points in four auras: they are on his buttons, not among those that a user
    /// switches on.
    #[tag(integration)]
    #[test]
    fn the_auras_to_switch_on_are_not_those_of_the_character_itself() {
        let file = "Qarom.d2s";
        let bytes = include_bytes!("../../../../testdata/saves/Qarom.d2s").to_vec();
        let store = FakeStore::new(&[], &[""]).with_file(file, Ok(bytes), 1_767_225_600_000);
        let detail = scan(&store, file, "", FRENCH_ITEMS);
        let keys: Vec<&str> = detail.auras.iter().map(|aura| aura.key.as_str()).collect();
        assert_eq!(keys, ["mercenary:98"]);
    }

    /// Valhara: her mercenary has Might and wears Pride, she wields Mania, a weapon with
    /// Fanaticism, with the weapon set II.
    #[tag(integration)]
    #[test]
    fn by_default_every_aura_counts_in_the_values_with_the_skills() {
        let file = "Valhara.d2s";
        let bytes = include_bytes!("../../../../testdata/saves/Valhara.d2s").to_vec();
        let store = FakeStore::new(&[], &[""]).with_file(file, Ok(bytes), 1_767_225_600_000);
        let detail = scan(&store, file, "", FRENCH_ITEMS);
        let options = detail.auras.iter().map(|aura| {
            assert_eq!(aura.level_sources, []);
            let sources = aura.sources.iter();
            let sources: Vec<_> = sources
                .map(|item| (item.name.as_str(), item.slot))
                .collect();
            (aura.key.as_str(), aura.name.as_str(), aura.levels, sources)
        });
        assert_eq!(
            options.collect::<Vec<_>>(),
            [
                (
                    "item:122",
                    "Fanatisme",
                    [None, Some(1)],
                    vec![("Mania", Some(11))]
                ),
                ("mercenary:98", "Puissance", [Some(18), Some(18)], vec![]),
                (
                    "mercenaryItem:113",
                    "Concentration",
                    [Some(20), Some(20)],
                    vec![("Fierté", Some(4))]
                ),
            ]
        );
        let shown = |values: &Option<StatsWithSkills>| {
            let values = values.as_ref().expect("values with the auras");
            let damage = &values.damage.as_ref().expect("damage")[0];
            let rating = values.attack_rating.as_ref().map(|rating| rating.value);
            let auras = damage.sources.iter().filter_map(|line| {
                let name = line.name.as_deref()?;
                Some((name.to_owned(), line.level?, line.origin?))
            });
            (damage.min, damage.max, rating, auras.collect::<Vec<_>>())
        };
        let aura = |name: &str, level, origin| (name.to_owned(), level, origin);
        let might = aura("Puissance", 18, "mercenary");
        let concentration = aura("Concentration", 20, "mercenaryItem");
        let fanaticism = aura("Fanatisme", 1, "item");
        let [first, second] = detail.stats.with_skills.each_ref().map(shown);
        assert_eq!((first.0, first.1), (1502, 10_349));
        assert_eq!(first.3, [might.clone(), concentration.clone()]);
        assert_eq!((second.0, second.1, second.2), (478, 1973, Some(6632)));
        assert_eq!(
            second.3,
            [fanaticism.clone(), might.clone(), concentration.clone()]
        );
        let mercenary = detail.mercenary_stats.as_ref().expect("a known mercenary");
        let [first, second] = mercenary.with_skills.each_ref().map(shown);
        assert_eq!((first.0, first.1), (1050, 2058));
        assert_eq!(first.3, [might.clone(), concentration.clone()]);
        assert_eq!((second.0, second.1, second.2), (1081, 2118, Some(11_001)));
        assert_eq!(second.3, [might, concentration, fanaticism]);
    }

    #[tag(integration)]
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
                game_version: 3,
                game_version_label: "Reign of the Warlock".to_owned(),
                game_kind: Some(GameKind::Warlock),
                save_version: 105,
                last_modified: Timestamp::from_millis(1_767_225_600_000),
                gold: 123_191,
                stash_gold: 2_500_000,
                item_count: 29,
                files: vec!["Eikar.d2s".to_owned()],
                error: None,
                has_cube: true,
                has_mercenary: true,
                homonym_folders: Vec::new(),
            }
        );
    }

    #[tag(integration)]
    #[test]
    fn a_readable_save_gives_the_statistics_of_the_character_and_of_its_mercenary() {
        let character = read_d2s(EIKAR).expect("reference save");
        let detail = eikar("", ENGLISH);
        assert_eq!(
            detail.stats,
            CharacterStats {
                skill_buttons: detail.stats.skill_buttons.clone(),
                timed_skills: detail.stats.timed_skills.clone(),
                mercenary_timed_skills: detail.stats.mercenary_timed_skills.clone(),
                ..CharacterStats::new(
                    character_statistics(GameKind::Warlock, &character),
                    detail.stats.equipped_sources.clone(),
                    detail.stats.advanced.clone(),
                    detail.stats.defense.clone(),
                    detail.stats.attack_rating.clone(),
                    detail.stats.damage.clone(),
                    detail.stats.unusable_items.clone()
                )
            }
        );
        let mercenary = detail.mercenary_stats.expect("a known mercenary");
        assert_eq!(mercenary.level, 94);
        assert_eq!(
            Some(&mercenary),
            mercenary_statistics(GameKind::Warlock, &character)
                .map(|statistics| MercenaryStats {
                    with_skills: mercenary.with_skills.clone(),
                    skills: mercenary.skills.clone(),
                    ..MercenaryStats::new(
                        statistics,
                        mercenary.equipped_sources.clone(),
                        mercenary.advanced.clone(),
                        mercenary.defense.clone(),
                        mercenary.attack_rating.clone(),
                        mercenary.damage.clone(),
                        mercenary.unusable_items.clone()
                    )
                })
                .as_ref()
        );
    }

    /// The mercenary of Eikar has Jab and Holy Freeze. As a fire rogue without a bow, it shows
    /// Fire Arrow, its first skill that deals damage, or the one chosen.
    #[tag(integration)]
    #[test]
    fn the_mercenary_shows_the_skill_chosen_among_its_own() {
        const JAB: i32 = 10;
        const FIRE_ARROW: i32 = 7;
        const EXPLODING_ARROW: i32 = 16;
        let detail = eikar("", ENGLISH);
        let of_the_save = &detail.mercenary_stats.as_ref().expect("known").skills;
        assert_eq!(of_the_save.attack.skill_id, JAB);
        let mut character = read_d2s(EIKAR).expect("reference save");
        let mut attack = |mercenary_type, mercenary_skill| {
            character.mercenary_type = Some(mercenary_type);
            let choice = SheetChoice {
                mercenary_skill,
                ..SheetChoice::default()
            };
            let keys = ItemKeys::default();
            let info = &detail.character;
            let (_, mercenary, _) =
                statistics_with(info, &character, EIKAR, &keys, ENGLISH, &choice);
            mercenary.expect("known").skills.attack
        };
        assert_eq!(attack(34, Some(EXPLODING_ARROW)), of_the_save.attack);
        let default = attack(4, None);
        assert_eq!(default.skill_id, FIRE_ARROW);
        let kinds = default.values.map(|values| values.kind);
        assert_eq!(kinds, [SkillValuesKind::OtherWeapon; 2]);
        let chosen = attack(4, Some(EXPLODING_ARROW));
        assert_eq!(chosen.skill_id, EXPLODING_ARROW);
        assert_eq!(chosen.default_skill_id, FIRE_ARROW);
        let kinds = chosen.values.map(|values| values.kind);
        assert_eq!(kinds, [SkillValuesKind::OtherWeapon; 2]);
    }

    #[tag(integration)]
    #[test]
    fn a_readable_save_gives_the_experience_of_the_character_and_of_its_level() {
        let character = read_d2s(EIKAR).expect("reference save");
        assert_eq!(character.level, 95);
        // `experience.txt`: the rows of levels 94 and 95 reach levels 95 and 96
        assert_eq!(
            eikar("", ENGLISH).experience,
            Some(CharacterExperience {
                experience: character.experience,
                level_experience: 2_492_671_933,
                next_level_experience: Some(2_717_422_497),
            })
        );
    }

    #[tag(integration)]
    #[test]
    fn the_sources_of_the_statistics_name_the_items_in_the_item_language() {
        let detail = eikar(
            "",
            Languages {
                ui: Language::En,
                items: Language::Fr,
            },
        );
        let line = |kind, name: Option<&str>, value| SourceLine {
            kind,
            name: name.map(str::to_owned),
            item_id: name.map(|name| id_of(&detail, name)),
            pieces: None,
            level: None,
            origin: None,
            passive_aura_points: None,
            value,
        };
        let [first, second] = &detail.stats.equipped_sources;
        assert_eq!(
            first.strength,
            [
                line(SourceKind::Base, None, 47),
                line(SourceKind::Item, Some("Cimier arlequin"), 2),
                line(SourceKind::Item, Some("Kaléidoscope de Mara"), 5),
                // not Sandstorm Trek (+14), whose 81 strength he does not have
            ]
        );
        assert_eq!(
            first.strength.iter().map(|line| line.value).sum::<i64>(),
            detail.stats.equipped[0].strength
        );
        assert_eq!(
            second.strength.iter().map(|line| line.value).sum::<i64>(),
            detail.stats.equipped[1].strength
        );
    }

    /// Reference save of a mule without a Horadric Cube.
    const TOTO_I: &[u8] = include_bytes!("../../../../testdata/saves/TotoI.d2s");

    #[tag(integration)]
    #[test]
    fn a_character_has_a_cube_only_with_a_horadric_cube_in_its_inventory_or_its_stash() {
        let store = FakeStore::new(&[], &[]).with_file("TotoI.d2s", Ok(TOTO_I.to_vec()), 0);
        assert!(eikar("", ENGLISH).character.has_cube);
        assert!(!scan(&store, "TotoI.d2s", "", ENGLISH).character.has_cube);
    }

    /// Number, location, label, column, row and name of each record.
    fn places(items: &[ItemRecord]) -> Vec<(&str, Location, &str, u16, u16, &str)> {
        items
            .iter()
            .map(|r| {
                (
                    r.id.as_str(),
                    r.location,
                    r.location_label.as_str(),
                    r.x,
                    r.y,
                    r.item.name.as_str(),
                )
            })
            .collect()
    }

    #[tag(integration)]
    #[test]
    fn each_item_is_numbered_in_its_file_located_and_described_but_the_hidden_ones() {
        // like the golden `character-Eikar.json`: the belt potions keep their number
        assert_eq!(
            places(&eikar("", ENGLISH).items),
            [
                (
                    "f976938d",
                    Location::Inventory,
                    "Inventory",
                    3,
                    1,
                    "Flame Rift"
                ),
                (
                    "57c0238b",
                    Location::Inventory,
                    "Inventory",
                    6,
                    3,
                    "Small Charm of Good Luck"
                ),
                (
                    "9f2e5d7f",
                    Location::Inventory,
                    "Inventory",
                    3,
                    0,
                    "Amber Small Charm"
                ),
                (
                    "463f46f2",
                    Location::Inventory,
                    "Inventory",
                    4,
                    0,
                    "Ruby Small Charm of Vita"
                ),
                (
                    "f4a3bc82",
                    Location::Inventory,
                    "Inventory",
                    2,
                    0,
                    "Ruby Small Charm"
                ),
                (
                    "ac284690",
                    Location::Inventory,
                    "Inventory",
                    5,
                    0,
                    "Sapphire Small Charm"
                ),
                (
                    "16799bd4",
                    Location::Inventory,
                    "Inventory",
                    6,
                    1,
                    "Amber Small Charm"
                ),
                (
                    "b855555e",
                    Location::Inventory,
                    "Inventory",
                    4,
                    1,
                    "Gheed's Fortune"
                ),
                (
                    "094108d4",
                    Location::Inventory,
                    "Inventory",
                    5,
                    1,
                    "Shimmering Grand Charm"
                ),
                (
                    "117b8379",
                    Location::Equipped(10),
                    "Equipped — Gloves",
                    10,
                    0,
                    "Magefist"
                ),
                (
                    "4bc1fcaf",
                    Location::Stash,
                    "Personal stash",
                    8,
                    0,
                    "Superior Dark Tome"
                ),
                (
                    "2f252ade",
                    Location::Equipped(1),
                    "Equipped — Head",
                    1,
                    0,
                    "Harlequin Crest"
                ),
                (
                    "9fe4ac85",
                    Location::Stash,
                    "Personal stash",
                    8,
                    8,
                    "War Traveler"
                ),
                (
                    "88fbcd62",
                    Location::Stash,
                    "Personal stash",
                    4,
                    0,
                    "Torrid Amulet of Fortune"
                ),
                (
                    "8ea2703c",
                    Location::Inventory,
                    "Inventory",
                    0,
                    2,
                    "Horadric Cube"
                ),
                (
                    "2a7ce81c",
                    Location::Stash,
                    "Personal stash",
                    5,
                    3,
                    "Raven Noose"
                ),
                (
                    "4be3f206",
                    Location::Equipped(2),
                    "Equipped — Neck",
                    2,
                    0,
                    "Mara's Kaleidoscope"
                ),
                (
                    "75cc2269",
                    Location::Equipped(6),
                    "Equipped — Right ring",
                    6,
                    0,
                    "Stone Grip"
                ),
                (
                    "32013c61",
                    Location::Equipped(7),
                    "Equipped — Left ring",
                    7,
                    0,
                    "Doom Turn"
                ),
                (
                    "1d4ed247",
                    Location::Inventory,
                    "Inventory",
                    6,
                    0,
                    "Ruby Small Charm of Fortune"
                ),
                (
                    "0ab1e1cd",
                    Location::Inventory,
                    "Inventory",
                    6,
                    2,
                    "Shimmering Small Charm"
                ),
                (
                    "817adb91",
                    Location::Equipped(9),
                    "Equipped — Feet",
                    9,
                    0,
                    "Sandstorm Trek"
                ),
                (
                    "2d51edbf",
                    Location::Equipped(8),
                    "Equipped — Belt",
                    8,
                    0,
                    "Arachnid Mesh"
                ),
                (
                    "f153a8e6",
                    Location::Stash,
                    "Personal stash",
                    7,
                    3,
                    "Sapphire Small Charm"
                ),
                (
                    "c06df89e",
                    Location::Stash,
                    "Personal stash",
                    7,
                    4,
                    "Sapphire Small Charm"
                ),
                (
                    "7a55cc6b",
                    Location::Stash,
                    "Personal stash",
                    7,
                    5,
                    "Amber Small Charm"
                ),
                (
                    "2630df81",
                    Location::Stash,
                    "Personal stash",
                    7,
                    6,
                    "Jade Small Charm"
                ),
                (
                    "028e9e25",
                    Location::Equipped(4),
                    "Equipped — Right hand",
                    4,
                    0,
                    "Ondal's Wisdom"
                ),
                (
                    "54dbb14d",
                    Location::Equipped(5),
                    "Equipped — Left hand",
                    5,
                    0,
                    "Measured Wrath"
                ),
            ]
        );
    }

    #[tag(integration)]
    #[test]
    fn an_item_belongs_to_its_character() {
        let item = &eikar("", ENGLISH).items[0];
        assert_eq!(
            (
                item.owner_type,
                item.owner_id.as_str(),
                item.owner_name.as_str(),
                item.owner_class.as_deref(),
                item.owner_class_id,
                item.folder.as_str(),
                item.archived,
            ),
            (
                OwnerKind::Character,
                "/Eikar",
                "Eikar",
                Some("Warlock"),
                Some(7),
                "",
                false
            )
        );
    }

    #[tag(integration)]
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
                "117b8379",
                Location::Equipped(10),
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

    /// Bytes of the items built by the tests, as if read from their save.
    const ITEM_BYTES: [u8; 8] = [0; 8];

    /// Scans an already read character, `/Azula`, active, its miscellaneous items hidden.
    fn azula(character: Character, languages: Languages) -> CharacterDetail {
        azula_with(character, languages, MiscItems::Hidden)
    }

    /// Scans an already read character, `/Azula`, active, its miscellaneous items `misc_items`.
    fn azula_with(
        character: Character,
        languages: Languages,
        misc_items: MiscItems,
    ) -> CharacterDetail {
        azula_of(character, &ITEM_BYTES, languages, misc_items)
    }

    /// The same as [`azula_with`], the items lying in the bytes `bytes`.
    fn azula_of(
        character: Character,
        bytes: &[u8],
        languages: Languages,
        misc_items: MiscItems,
    ) -> CharacterDetail {
        let source = Source {
            id: "/Azula".to_owned(),
            name: "Azula".to_owned(),
            folder: String::new(),
            files: vec!["Azula.d2s".to_owned()],
            last_modified: Timestamp::from_millis(0),
        };
        readable(
            source,
            &character,
            bytes,
            ScanView {
                languages,
                misc_items,
                keys: &ItemKeys::default(),
            },
        )
    }

    #[tag(unit)]
    #[test]
    fn a_level_outside_the_experience_table_gives_no_experience() {
        // a save of level 0 or above 99 is not one the game writes
        for level in [0, 100] {
            let character = Character {
                level,
                experience: 1000,
                ..Character::default()
            };
            assert_eq!(azula(character, ENGLISH).experience, None, "level {level}");
        }
    }

    /// Item `code` in `mode`, body slot, column, row and store page.
    fn item(code: &str, mode: Mode, body_location: u8, x: u16, y: u16, page: Option<u8>) -> Item {
        Item {
            code: code.to_owned(),
            mode,
            body_location,
            x,
            y,
            page,
            byte_range: 0..ITEM_BYTES.len(),
            ..Item::new(0)
        }
    }

    #[tag(unit)]
    #[test]
    fn the_unusable_items_are_listed_by_their_id_for_each_weapon_set_and_for_the_mercenary() {
        // `item_levelreq` (stat 92): a cap above the level of the character, another one
        // above the level of the mercenary; a Kriss requires 45 dexterity
        let above = |level, body_location| Item {
            stats: vec![ItemStat {
                id: 92,
                layer: 0,
                value: level,
            }],
            ..item("cap", Mode::Equipped, body_location, 0, 0, None)
        };
        let character = Character {
            level: 50,
            strength: 82,
            dexterity: 40,
            items: vec![
                above(51, 1),
                item("kri", Mode::Equipped, 11, 0, 0, None),
                item("amu", Mode::Equipped, 2, 0, 0, None),
            ],
            has_mercenary: true,
            mercenary_type: Some(34),
            mercenary_experience: Some(110_609_912),
            merc_items: vec![item("amu", Mode::Equipped, 2, 0, 0, None), above(95, 1)],
            ..Character::default()
        };
        let detail = azula(character, ENGLISH);
        assert_eq!(
            detail.stats.unusable_items,
            [vec!["/Azula#0"], vec!["/Azula#0", "/Azula#1"]]
        );
        assert_eq!(
            detail
                .mercenary_stats
                .expect("a known mercenary")
                .unusable_items,
            ["/Azula#4"]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_whole_set_is_named_in_the_item_language_with_its_pieces() {
        // Isenhart's Armory: +10 strength with 2 pieces, worn by a character who can use them
        let piece = |code, row, body_location| Item {
            quality: QualityData::Set { row },
            ..item(code, Mode::Equipped, body_location, 0, 0, None)
        };
        let character = Character {
            level: 99,
            strength: 50,
            items: vec![piece("fhl", 16, 1), piece("brs", 15, 3)],
            ..Character::default()
        };
        let languages = Languages {
            ui: Language::En,
            items: Language::Fr,
        };
        assert_eq!(
            azula(character, languages).stats.equipped_sources[0].strength,
            [
                SourceLine {
                    kind: SourceKind::Base,
                    name: None,
                    item_id: None,
                    pieces: None,
                    level: None,
                    origin: None,
                    passive_aura_points: None,
                    value: 50,
                },
                SourceLine {
                    kind: SourceKind::SetBonus,
                    name: Some("Arsenal d’Isenhart".to_owned()),
                    item_id: None,
                    pieces: Some(2),
                    level: None,
                    origin: None,
                    passive_aura_points: None,
                    value: 10,
                },
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_whole_set_raising_a_skill_is_named_in_the_item_language_with_its_pieces() {
        // Bul-Kathos' Children: +2 to all skills with its 2 pieces, in the hands of a Barbarian
        // with a point in Bash (126, the first skill of the class)
        let piece = |code, row, body_location| Item {
            quality: QualityData::Set { row },
            ..item(code, Mode::Equipped, body_location, 0, 0, None)
        };
        let mut skills = [0; 30];
        skills[0] = 1;
        let character = Character {
            class_id: 4,
            level: 99,
            strength: 250,
            dexterity: 200,
            skills,
            items: vec![piece("7gd", 115, 4), piece("7wd", 116, 5)],
            ..Character::default()
        };
        let languages = Languages {
            ui: Language::En,
            items: Language::Fr,
        };
        let skills = azula(character, languages).skills;
        let bash = skills
            .trees
            .iter()
            .flat_map(|tree| &tree.skills)
            .find(|cell| cell.id == 126)
            .expect("a skill of the Barbarian");
        assert_eq!(
            bash.sources[0].last(),
            Some(&SourceLine {
                kind: SourceKind::SetBonus,
                name: Some("Enfants de Bul-Kathos".to_owned()),
                item_id: None,
                pieces: Some(2),
                level: None,
                origin: None,
                passive_aura_points: None,
                value: 2,
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn the_sources_of_the_mercenary_are_its_own_items() {
        // `*ID` of the strength in `itemstatcost.txt`.
        const STRENGTH: i32 = 0;
        let strong = |code, body_location, value| Item {
            stats: vec![ItemStat {
                id: STRENGTH,
                layer: 0,
                value,
            }],
            ..item(code, Mode::Equipped, body_location, 0, 0, None)
        };
        // A desert mercenary of act 2 in Hell, of level 94.
        let character = Character {
            items: vec![strong("amu", 2, 50)],
            merc_items: vec![strong("cap", 1, 5), strong("brs", 3, 7)],
            has_mercenary: true,
            mercenary_type: Some(34),
            mercenary_experience: Some(110_609_912),
            ..Character::default()
        };
        let mercenary = azula(character, ENGLISH)
            .mercenary_stats
            .expect("a known mercenary");
        let item = |name: &str, id: &str, value| SourceLine {
            kind: SourceKind::Item,
            name: Some(name.to_owned()),
            item_id: Some(id.to_owned()),
            pieces: None,
            level: None,
            origin: None,
            passive_aura_points: None,
            value,
        };
        assert_eq!(
            mercenary.equipped_sources.strength[1..],
            [
                item("Cap", "/Azula#1", 5),
                item("Breast Plate", "/Azula#2", 7)
            ]
        );
    }

    /// `*ID` of the magic find and of the knockback in `itemstatcost.txt`.
    const MAGIC_FIND: i32 = 80;
    const KNOCKBACK: i32 = 81;

    /// The worn item `code` in the slot `body_location`, giving `stats` (identifier, value).
    fn giving(code: &str, body_location: u8, stats: &[(i32, i32)]) -> Item {
        Item {
            stats: stats
                .iter()
                .map(|&(id, value)| ItemStat {
                    id,
                    layer: 0,
                    value,
                })
                .collect(),
            ..item(code, Mode::Equipped, body_location, 0, 0, None)
        }
    }

    /// The line of the magic find, its text `text` and its items `sources`: their name, their
    /// identifier and their part.
    fn magic_find(text: &str, sources: &[(&str, &str, i64)]) -> AdvancedStatLine {
        AdvancedStatLine {
            stat: "item_magicbonus",
            layer: 0,
            text: text.to_owned(),
            value: sources.iter().map(|&(_, _, value)| value).sum(),
            numbered: true,
            sources: item_lines(sources),
        }
    }

    /// The lines of the items `sources`: their name, their identifier and their part.
    fn item_lines(sources: &[(&str, &str, i64)]) -> Vec<SourceLine> {
        sources
            .iter()
            .map(|&(name, id, value)| SourceLine {
                kind: SourceKind::Item,
                name: Some(name.to_owned()),
                item_id: Some(id.to_owned()),
                pieces: None,
                level: None,
                origin: None,
                passive_aura_points: None,
                value,
            })
            .collect()
    }

    /// The interface in English, the items in French.
    const FRENCH_ITEMS: Languages = Languages {
        ui: Language::En,
        items: Language::Fr,
    };

    #[tag(unit)]
    #[test]
    fn the_advanced_statistics_of_each_weapon_set_are_in_the_item_language() {
        // the parts go by slot: a ring, a dagger in the weapon set I, a club in the weapon set II
        let character = Character {
            level: 50,
            strength: 100,
            dexterity: 100,
            items: vec![
                giving("rin", 6, &[(MAGIC_FIND, 10)]),
                giving("dgr", 4, &[(MAGIC_FIND, 5)]),
                giving("clb", 11, &[(KNOCKBACK, 1)]),
            ],
            ..Character::default()
        };
        let ring = ("Anneau", "/Azula#0", 10);
        assert_eq!(
            azula(character, FRENCH_ITEMS).stats.advanced,
            [
                vec![magic_find(
                    "15% de chances suppl. d’obtenir des objets magiques",
                    &[("Dague", "/Azula#1", 5), ring]
                )],
                vec![
                    magic_find(
                        "10% de chances suppl. d’obtenir des objets magiques",
                        &[ring]
                    ),
                    // a text without number keeps its value and its parts
                    AdvancedStatLine {
                        stat: "item_knockback",
                        layer: 0,
                        text: "Renversement".to_owned(),
                        value: 1,
                        numbered: false,
                        sources: item_lines(&[("Massue", "/Azula#2", 1)]),
                    },
                ],
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_advanced_statistics_of_the_mercenary_are_those_of_its_own_items() {
        // a desert mercenary of act 2 in Hell, of level 94, with a cap or without item
        let mercenary = |merc_items| {
            let character = Character {
                items: vec![giving("amu", 2, &[(MAGIC_FIND, 50)])],
                merc_items,
                has_mercenary: true,
                mercenary_type: Some(34),
                mercenary_experience: Some(110_609_912),
                ..Character::default()
            };
            azula(character, FRENCH_ITEMS)
                .mercenary_stats
                .expect("a known mercenary")
                .advanced
        };
        assert_eq!(
            mercenary(vec![giving("cap", 1, &[(MAGIC_FIND, 7)])]),
            [magic_find(
                "7% de chances suppl. d’obtenir des objets magiques",
                &[("Coiffe", "/Azula#1", 7)]
            )]
        );
        assert_eq!(mercenary(Vec::new()), []);
    }

    #[tag(unit)]
    #[test]
    fn the_items_of_the_mercenary_the_corpses_and_the_golem_follow_those_of_the_character() {
        let character = Character {
            items: vec![
                item("r08", Mode::Stored, 0, 2, 3, Some(0)),
                item("r09", Mode::Equipped, 3, 5, 2, Some(0)),
            ],
            merc_items: vec![item("r10", Mode::Equipped, 4, 7, 2, Some(0))],
            corpse_items: vec![
                item("r11", Mode::Stored, 0, 1, 1, Some(0)),
                item("r12", Mode::Equipped, 1, 6, 1, Some(0)),
            ],
            golem_items: vec![item("r13", Mode::Stored, 0, 0, 0, None)],
            ..Character::default()
        };
        assert_eq!(
            places(&azula(character, ENGLISH).items),
            [
                (
                    "/Azula#0",
                    Location::Inventory,
                    "Inventory",
                    2,
                    3,
                    "Ral Rune"
                ),
                (
                    "/Azula#1",
                    Location::Equipped(3),
                    "Equipped — Torso",
                    3,
                    0,
                    "Ort Rune"
                ),
                (
                    "/Azula#2",
                    Location::Mercenary,
                    "Mercenary",
                    4,
                    0,
                    "Thul Rune"
                ),
                ("/Azula#3", Location::Corpse, "Corpse", 1, 1, "Amn Rune"),
                ("/Azula#4", Location::Corpse, "Corpse", 1, 0, "Sol Rune"),
                (
                    "/Azula#5",
                    Location::Golem,
                    "Iron golem",
                    0,
                    0,
                    "Shael Rune"
                ),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_potions_are_not_listed_but_their_cells_in_the_grids_are_kept() {
        let character = Character {
            items: vec![
                item("hp1", Mode::Stored, 0, 1, 2, Some(0)),
                item("mp2", Mode::Belt, 0, 3, 0, Some(0)),
                item("r08", Mode::Stored, 0, 4, 0, Some(3)),
                item("hp3", Mode::Stored, 0, 2, 1, Some(3)),
                item("rvl", Mode::Stored, 0, 9, 8, Some(4)),
                item("yps", Mode::Stored, 0, 0, 0, Some(5)),
                item("vps", Mode::Cursor, 0, 0, 0, Some(0)),
            ],
            merc_items: vec![item("wms", Mode::Stored, 0, 5, 1, Some(0))],
            ..Character::default()
        };
        let detail = azula(character, ENGLISH);
        assert_eq!(
            places(&detail.items),
            [(
                "/Azula#2",
                Location::Cube,
                "Horadric Cube",
                4,
                0,
                "Ral Rune"
            )]
        );
        assert_eq!(detail.character.item_count, 1);
        assert_eq!(
            detail.hidden_cells,
            [
                OccupiedCells {
                    code: "hp1".to_owned(),
                    location: Location::Inventory,
                    x: 1,
                    y: 2,
                    width: 1,
                    height: 1,
                },
                OccupiedCells {
                    code: "hp3".to_owned(),
                    location: Location::Cube,
                    x: 2,
                    y: 1,
                    width: 1,
                    height: 1,
                },
                OccupiedCells {
                    code: "rvl".to_owned(),
                    location: Location::Stash,
                    x: 9,
                    y: 8,
                    width: 1,
                    height: 1,
                },
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_potions_of_the_grids_are_served_for_the_layouts_with_their_identifier_and_hash() {
        let character = Character {
            items: vec![
                item("hp1", Mode::Stored, 0, 1, 2, Some(0)),
                item("mp2", Mode::Belt, 0, 3, 0, Some(0)),
                item("r08", Mode::Stored, 0, 4, 0, Some(3)),
                item("hp3", Mode::Stored, 0, 2, 1, Some(3)),
                item("rvl", Mode::Stored, 0, 9, 8, Some(4)),
                item("yps", Mode::Stored, 0, 0, 0, Some(5)),
                item("vps", Mode::Cursor, 0, 0, 0, Some(0)),
            ],
            ..Character::default()
        };
        let french = Languages {
            ui: Language::En,
            items: Language::Fr,
        };
        let detail = azula(character, french);
        // the potions of the belt, of the cursor and stored elsewhere are not served
        assert_eq!(
            places(&detail.hidden_items),
            [
                (
                    "/Azula#0",
                    Location::Inventory,
                    "Inventory",
                    1,
                    2,
                    "Potion de vie mineure"
                ),
                (
                    "/Azula#3",
                    Location::Cube,
                    "Horadric Cube",
                    2,
                    1,
                    "Potion de vie"
                ),
                (
                    "/Azula#4",
                    Location::Stash,
                    "Personal stash",
                    9,
                    8,
                    "Potion purement rajeunissante"
                ),
            ]
        );
        let hash = ContentHash(content_hash(&ITEM_BYTES));
        let kinds: Vec<_> = detail
            .hidden_items
            .iter()
            .map(|potion| (potion.content_hash, potion.item.category))
            .collect();
        assert_eq!(kinds, [(hash, Category::Potion); 3]);
        assert_eq!(detail.character.item_count, 1);
    }

    #[tag(unit)]
    #[test]
    fn a_hidden_quiver_of_the_equipment_is_served_for_the_layouts_without_cells() {
        let character = Character {
            items: vec![
                item("aqv", Mode::Equipped, 5, 0, 0, None),
                item("key", Mode::Stored, 0, 3, 1, Some(0)),
                item("r08", Mode::Stored, 0, 4, 0, Some(0)),
            ],
            ..Character::default()
        };
        let detail = azula(character, ENGLISH);
        assert_eq!(
            places(&detail.hidden_items),
            [
                (
                    "/Azula#0",
                    Location::Equipped(5),
                    "Equipped — Left hand",
                    5,
                    0,
                    "Arrows"
                ),
                ("/Azula#1", Location::Inventory, "Inventory", 3, 1, "Key"),
            ]
        );
        let cells: Vec<_> = detail
            .hidden_cells
            .iter()
            .map(|cells| (cells.code.as_str(), cells.location))
            .collect();
        assert_eq!(cells, [("key", Location::Inventory)]);
        assert_eq!(detail.character.item_count, 1);
    }

    #[tag(unit)]
    #[test]
    fn with_the_misc_items_listed_nothing_is_hidden() {
        let character = Character {
            items: vec![
                item("hp1", Mode::Stored, 0, 1, 2, Some(0)),
                item("tbk", Mode::Stored, 0, 0, 0, Some(4)),
                item("aqv", Mode::Equipped, 5, 0, 0, None),
                item("r08", Mode::Stored, 0, 4, 0, Some(3)),
            ],
            ..Character::default()
        };
        let detail = azula_with(character, ENGLISH, MiscItems::Listed);
        let listed: Vec<_> = detail
            .items
            .iter()
            .map(|record| record.id.as_str())
            .collect();
        assert_eq!(listed, ["/Azula#0", "/Azula#1", "/Azula#2", "/Azula#3"]);
        assert_eq!(detail.character.item_count, 4);
        assert!(detail.hidden_cells.is_empty());
        assert!(detail.hidden_items.is_empty());
    }

    #[tag(unit)]
    #[test]
    fn the_limited_uniques_held_more_than_once_in_the_inventory_are_reported() {
        let unique = |row, page| Item {
            quality: QualityData::Unique { row },
            ..item("cm3", Mode::Stored, 0, 0, 0, Some(page))
        };
        // a potion first: the identifiers count it; two Hellfire Torches in the inventory,
        // a third one in the cube and one in the stash
        let character = Character {
            items: vec![
                item("hp1", Mode::Stored, 0, 1, 2, Some(0)),
                unique(TORCH, 0),
                unique(TORCH, 3),
                unique(TORCH, 0),
                unique(TORCH, 4),
            ],
            ..Character::default()
        };
        assert_eq!(
            azula(character, ENGLISH).inventory_carry_conflicts,
            [CarryConflict {
                item_ids: vec!["/Azula#1".to_owned(), "/Azula#3".to_owned()],
            }]
        );
        let alone = Character {
            items: vec![unique(TORCH, 0), unique(TORCH, 3)],
            ..Character::default()
        };
        assert!(azula(alone, ENGLISH).inventory_carry_conflicts.is_empty());
    }

    #[tag(unit)]
    #[test]
    fn a_character_of_level_0_has_its_items_described_at_level_1() {
        let mut cap = item("cap", Mode::Stored, 0, 0, 0, Some(0));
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

    #[tag(unit)]
    #[test]
    fn the_items_of_a_character_are_described_with_the_tables_of_its_kind_of_game() {
        // The Battlebranch requires level 25 in the Expansion, 17 in Reign of the Warlock; a
        // character of an unknown game version is described as one of Reign of the Warlock
        let level_req = |game_version| {
            let character = Character {
                game_version,
                items: vec![Item {
                    quality: QualityData::Unique { row: 51 },
                    ..item("pax", Mode::Stored, 0, 0, 0, Some(1))
                }],
                ..Character::default()
            };
            azula(character, ENGLISH).items[0].item.level_req
        };
        assert_eq!(level_req(2), Some(25));
        assert_eq!(level_req(3), Some(17));
        assert_eq!(level_req(4), Some(17));
    }

    #[tag(unit)]
    #[test]
    fn an_item_of_a_base_unknown_to_the_kind_of_game_is_ignored_but_its_cells_stay_taken() {
        // the Crafted Sunder Charm (`cs2`, 1 × 3 in Reign of the Warlock) is unknown to the
        // tables of the Expansion; this one gives 10 strength (stat 0)
        let charm = Item {
            stats: vec![ItemStat {
                id: 0,
                layer: 0,
                value: 10,
            }],
            ..item("cs2", Mode::Stored, 0, 1, 0, Some(0))
        };
        let rune = item("r08", Mode::Stored, 0, 4, 0, Some(3));
        let expansion = |items| Character {
            game_version: 2,
            items,
            ..Character::default()
        };
        let detail = azula(expansion(vec![charm, rune.clone()]), ENGLISH);
        assert_eq!(
            places(&detail.items),
            [(
                "/Azula#1",
                Location::Cube,
                "Horadric Cube",
                4,
                0,
                "Ral Rune"
            )]
        );
        assert_eq!(detail.character.item_count, 1);
        assert!(detail.hidden_items.is_empty());
        assert_eq!(
            detail.hidden_cells,
            [OccupiedCells {
                code: "cs2".to_owned(),
                location: Location::Inventory,
                x: 1,
                y: 0,
                width: 1,
                height: 3,
            }]
        );
        // its strength does not count
        assert_eq!(
            detail.stats.equipped,
            azula(expansion(vec![rune]), ENGLISH).stats.equipped
        );
    }

    #[tag(unit)]
    #[test]
    fn an_ignored_item_worn_by_the_character_or_its_mercenary_is_not_listed_as_unusable() {
        // the Crafted Sunder Charm (`cs2`) is unknown to the tables of the Expansion: worn on
        // the head of the character and of its mercenary, it is ignored
        let worn_charm = || item("cs2", Mode::Equipped, 1, 0, 0, None);
        let character = Character {
            game_version: 2,
            level: 50,
            items: vec![worn_charm()],
            has_mercenary: true,
            mercenary_type: Some(34),
            mercenary_experience: Some(110_609_912),
            merc_items: vec![worn_charm()],
            ..Character::default()
        };
        let detail = azula(character, ENGLISH);
        assert_eq!(
            detail.stats.unusable_items,
            [Vec::<String>::new(), Vec::new()]
        );
        assert_eq!(
            detail
                .mercenary_stats
                .expect("a known mercenary")
                .unusable_items,
            Vec::<String>::new()
        );
    }

    #[tag(unit)]
    #[test]
    fn no_part_of_the_detail_cites_an_item_that_holds_an_ignored_item_in_a_socket() {
        // a Hand Axe in the right hand of the character and of its mercenary, with +10
        // strength (stat 0) and +1 to all skills (stat 127), holds in a socket a Crafted Sunder
        // Charm (`cs2`), unknown to the tables of the Expansion: both axes are ignored
        let axe = || Item {
            stats: vec![
                ItemStat {
                    id: 0,
                    layer: 0,
                    value: 10,
                },
                ItemStat {
                    id: 127,
                    layer: 0,
                    value: 1,
                },
            ],
            socketed: vec![item("cs2", Mode::Other(6), 0, 0, 0, None)],
            ..item("hax", Mode::Equipped, 4, 0, 0, None)
        };
        let character = |items: Vec<Item>, merc_items: Vec<Item>| Character {
            game_version: 2,
            level: 50,
            items,
            has_mercenary: true,
            mercenary_type: Some(34),
            mercenary_experience: Some(110_609_912),
            merc_items,
            ..Character::default()
        };
        let detail = azula(character(vec![axe()], vec![axe()]), ENGLISH);
        let response = serde_json::to_string(&detail).expect("a detail serializes");
        assert!(!response.contains("/Azula#"), "{response}");
        // their strength and their skills do not count
        let without = azula(character(Vec::new(), Vec::new()), ENGLISH);
        assert_eq!(detail.stats, without.stats);
        assert_eq!(detail.mercenary_stats, without.mercenary_stats);
        assert_eq!(detail.skills, without.skills);
    }

    #[tag(unit)]
    #[test]
    fn an_ignored_limited_unique_of_the_inventory_makes_no_carry_conflict() {
        // two Annihilus (unique row 381) in the inventory, one of them on a Crafted Sunder
        // Charm (`cs2`), unknown to the tables of the Expansion
        let annihilus = |code, x| Item {
            quality: QualityData::Unique { row: 381 },
            ..item(code, Mode::Stored, 0, x, 0, Some(0))
        };
        let character = Character {
            game_version: 2,
            items: vec![annihilus("cs2", 0), annihilus("cm1", 2)],
            ..Character::default()
        };
        let detail = azula(character, ENGLISH);
        assert!(detail.inventory_carry_conflicts.is_empty());
    }

    #[tag(unit)]
    #[test]
    fn a_skill_of_reign_of_the_warlock_only_is_unknown_to_a_character_of_the_expansion() {
        // +2 to Summon Tainted (376), a skill of the Warlock (`item_nonclassskill`, stat 97),
        // and +1 to it (Warlock Only) (`item_singleskill`, stat 107)
        let ring = Item {
            stats: vec![
                ItemStat {
                    id: 97,
                    layer: 376,
                    value: 2,
                },
                ItemStat {
                    id: 107,
                    layer: 376,
                    value: 1,
                },
            ],
            ..item("rin", Mode::Equipped, 6, 0, 0, None)
        };
        let skills = |game_version| {
            let character = Character {
                game_version,
                level: 50,
                items: vec![ring.clone()],
                ..Character::default()
            };
            let detail = azula(character, ENGLISH);
            let skills = &detail.skills.item_skills;
            (
                detail.items[0].item.properties.clone(),
                skills
                    .iter()
                    .map(|skill| (skill.id, skill.name.clone(), skill.icon.clone()))
                    .collect::<Vec<_>>(),
            )
        };
        assert_eq!(
            skills(3),
            (
                vec![
                    "+2 to Summon Tainted".to_owned(),
                    "+1 to Summon Tainted (Warlock Only)".to_owned()
                ],
                vec![(376, "Summon Tainted".to_owned(), "summontainted".to_owned())]
            )
        );
        // the Expansion names it by its identifier on the card, and by `?` in the skills
        assert_eq!(
            skills(2),
            (
                vec!["+2 to #376".to_owned(), "+1 to #376".to_owned()],
                vec![(376, "?".to_owned(), String::new())]
            )
        );
    }

    #[tag(unit)]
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
            info(2, 3),
            (
                2,
                "Nécromancien".to_owned(),
                "Reign of the Warlock".to_owned()
            )
        );
        assert_eq!(info(8, 4), (8, "?".to_owned(), String::new()));
    }

    #[tag(unit)]
    #[test]
    fn an_item_error_is_kept_with_the_items_read_before_it() {
        let character = Character {
            items: vec![item("r08", Mode::Stored, 0, 0, 0, Some(0))],
            item_error: Some(ReadError::EndOfFile { bit: 1234 }),
            ..Character::default()
        };
        let detail = azula(character, ENGLISH);
        assert_eq!(
            (detail.items.len(), detail.character.error),
            (
                1,
                Some(SaveError::Format(ReadError::EndOfFile { bit: 1234 }))
            )
        );
    }
}
