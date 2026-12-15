//! Skill trees of a character: the three trees of its class laid out as in the game, the
//! level of each skill with the items of each weapon set and its parts, then the skills its
//! items give outside its class.

use std::collections::BTreeSet;

use d2r_core::language::Language;
use d2r_core::skills_and_classes::{SkillsAndClasses, tree_name};
use d2r_core::statistics::skills::{CharacterSkill, CharacterSkills};
use d2r_core::string_table::StringTable;
use serde::Serialize;

use crate::models::statistics::{SourceLine, SourceNames};

/// The skills of a character: the three trees of its class, then the skills its items give
/// outside its class. Both empty when its save could not be read.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillTrees {
    /// The trees of its class, in the order of the game (`SkillPage` 1 to 3).
    pub trees: Vec<SkillTree>,
    /// The skills its items give that are not skills of its class, of a level above 0 with
    /// one of the weapon sets, sorted by identifier.
    pub item_skills: Vec<ItemSkillLine>,
}

/// A skill tree of a class: its name and its skills, placed in its grid of 6 × 3.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SkillTree {
    /// Its name, in the interface language.
    pub name: String,
    /// Its skills, in the order of the save.
    pub skills: Vec<SkillCell>,
}

/// A skill of a tree, with its level with the items of each weapon set.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillCell {
    /// Identifier of the skill (`*Id` of `skills.txt`).
    pub id: i32,
    /// Its name, in the interface language.
    pub name: String,
    /// Key of its icon (`frontend/src/assets/skills/`).
    pub icon: String,
    /// Its row in the tree, 1 to 6.
    pub row: u8,
    /// Its column in the tree, 1 to 3.
    pub column: u8,
    /// Level required to learn it.
    pub required_level: i32,
    /// Identifiers of its prerequisites, skills of the same tree.
    pub requires: Vec<i32>,
    /// Points invested in it.
    pub base: i64,
    /// Its level with the items of weapon set I, then II.
    pub levels: [i64; 2],
    /// The parts of these levels, adding up to them; a `base` line first when `base` is
    /// above 0.
    pub sources: [Vec<SourceLine>; 2],
}

/// A skill the items of a character give outside its class.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ItemSkillLine {
    /// Identifier of the skill (`*Id` of `skills.txt`).
    pub id: i32,
    /// Its name, in the interface language.
    pub name: String,
    /// Key of its icon (`frontend/src/assets/skills/`), empty for an unknown skill.
    pub icon: String,
    /// Its level with the items of weapon set I, then II.
    pub levels: [i64; 2],
    /// The parts of these levels, adding up to them.
    pub sources: [Vec<SourceLine>; 2],
}

/// What names the skills, their trees and their sources.
pub struct SkillNames<'a> {
    /// The skills and classes of the game.
    pub skills: &'a SkillsAndClasses,
    /// The strings of the game.
    pub strings: &'a StringTable,
    /// The interface language, of the names of the skills and of the trees.
    pub language: Language,
    /// The names of the sources, in the item language.
    pub sources: &'a SourceNames<'a>,
}

impl SkillTrees {
    /// The skills of a character of class `class_id`, `levels` its skill levels with the
    /// items of weapon set I, then II, named by `names`.
    pub fn new(class_id: u8, levels: [CharacterSkills; 2], names: &SkillNames<'_>) -> Self {
        let [first, second] = levels;
        let cells: Vec<(u8, SkillCell)> = names
            .skills
            .class_skill_tree(class_id)
            .into_iter()
            .zip(first.class.iter().zip(&second.class))
            .map(|(cell, (first, second))| {
                let (levels, sources) = names.levels([Some(first), Some(second)]);
                let skill = SkillCell {
                    id: cell.skill_id,
                    name: names.skill(cell.skill_id),
                    icon: cell.icon,
                    row: cell.row,
                    column: cell.column,
                    required_level: cell.required_level,
                    requires: cell.requires,
                    base: first.level.base,
                    levels,
                    sources,
                };
                (cell.page, skill)
            })
            .collect();
        let trees = (1..=3)
            .map(|page| SkillTree {
                name: tree_name(names.strings, class_id, page, names.language),
                skills: cells
                    .iter()
                    .filter(|(cell_page, _)| *cell_page == page)
                    .map(|(_, skill)| skill.clone())
                    .collect(),
            })
            .collect();
        let ids: BTreeSet<i32> = first
            .items
            .iter()
            .chain(&second.items)
            .map(|skill| skill.skill_id)
            .collect();
        let item_skills = ids
            .into_iter()
            .map(|id| {
                let (levels, sources) = names.levels(
                    [&first, &second]
                        .map(|skills| skills.items.iter().find(|skill| skill.skill_id == id)),
                );
                ItemSkillLine {
                    id,
                    name: names.skill(id),
                    icon: names.skills.skill_icon(id),
                    levels,
                    sources,
                }
            })
            .collect();
        SkillTrees { trees, item_skills }
    }
}

impl SkillNames<'_> {
    /// The name of skill `id`.
    fn skill(&self, id: i32) -> String {
        self.skills.skill_name(self.strings, id, self.language)
    }

    /// The levels of a skill with weapon set I, then II, and their parts; 0 without parts
    /// for a set where the skill is missing.
    fn levels(&self, skills: [Option<&CharacterSkill>; 2]) -> ([i64; 2], [Vec<SourceLine>; 2]) {
        let [first, second] = skills.map(|skill| {
            skill.map_or((0, Vec::new()), |skill| {
                (
                    skill.level.with_items,
                    self.sources.lines(skill.level.detail.clone()),
                )
            })
        });
        ([first.0, second.0], [first.1, second.1])
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::language::Language;
    use d2r_core::skills_and_classes::{SkillsAndClasses, tree_name};
    use d2r_core::statistics::skills::{CharacterSkill, CharacterSkills};
    use d2r_core::statistics::{Contribution, SkillLevel, Source};
    use d2r_core::string_table::StringTable;

    use super::{ItemSkillLine, SkillCell, SkillNames, SkillTree, SkillTrees};
    use crate::models::statistics::{SourceKind, SourceLine, SourceNames};

    fn line(kind: SourceKind, name: Option<&str>, value: i64) -> SourceLine {
        SourceLine {
            kind,
            name: name.map(str::to_owned),
            pieces: None,
            value,
        }
    }

    #[test]
    fn skill_trees_are_written_with_the_names_of_the_api() {
        let trees = SkillTrees {
            trees: vec![SkillTree {
                name: "Combat Skills".to_owned(),
                skills: vec![SkillCell {
                    id: 139,
                    name: "Stun".to_owned(),
                    icon: "stun".to_owned(),
                    row: 2,
                    column: 2,
                    required_level: 6,
                    requires: vec![126],
                    base: 1,
                    levels: [1, 2],
                    sources: [
                        vec![line(SourceKind::Base, None, 1)],
                        vec![
                            line(SourceKind::Base, None, 1),
                            line(SourceKind::Item, Some("Arreat's Face"), 1),
                        ],
                    ],
                }],
            }],
            item_skills: vec![ItemSkillLine {
                id: 54,
                name: "Teleport".to_owned(),
                icon: "teleport".to_owned(),
                levels: [0, 1],
                sources: [Vec::new(), vec![line(SourceKind::Item, Some("Enigma"), 1)]],
            }],
        };
        assert_eq!(
            serde_json::to_string(&trees).expect("serializable"),
            concat!(
                r#"{"trees":[{"name":"Combat Skills","skills":[{"id":139,"name":"Stun","icon":"stun","row":2,"column":2,"requiredLevel":6,"requires":[126],"base":1,"levels":[1,2],"#,
                r#""sources":[[{"kind":"base","name":null,"pieces":null,"value":1}],[{"kind":"base","name":null,"pieces":null,"value":1},{"kind":"item","name":"Arreat's Face","pieces":null,"value":1}]]}]}],"#,
                r#""itemSkills":[{"id":54,"name":"Teleport","icon":"teleport","levels":[0,1],"sources":[[],[{"kind":"item","name":"Enigma","pieces":null,"value":1}]]}]}"#
            )
        );
    }

    /// The level of skill `skill_id` of `base` points, raised by the item at `index` by
    /// `bonus`.
    fn skill(skill_id: i32, base: i64, item: Option<(usize, i64)>) -> CharacterSkill {
        let mut detail = Vec::new();
        if base > 0 {
            detail.push(Contribution {
                source: Source::Base,
                value: base,
            });
        }
        if let Some((index, value)) = item {
            detail.push(Contribution {
                source: Source::Item { index },
                value,
            });
        }
        CharacterSkill {
            skill_id,
            level: SkillLevel {
                base,
                with_items: base + item.map_or(0, |(_, value)| value),
                detail,
            },
        }
    }

    /// The skills of a Barbarian (class 4) of 1 point in each skill, Bash (126) raised by
    /// `bash` with the item 0, and given `items` by its items.
    fn barbarian(bash: Option<(usize, i64)>, items: Vec<CharacterSkill>) -> CharacterSkills {
        let tables = SkillsAndClasses::game();
        CharacterSkills {
            class: tables
                .class_skill_ids(4)
                .into_iter()
                .map(|id| skill(id, 1, if id == 126 { bash } else { None }))
                .collect(),
            items,
        }
    }

    /// The skill trees of a character of class `class_id`, its items and sets named by their
    /// index and key.
    fn trees_of(class_id: u8, levels: [CharacterSkills; 2], language: Language) -> SkillTrees {
        let item = |index: usize| format!("item {index}");
        let set = |key: &str| format!("set {key}");
        SkillTrees::new(
            class_id,
            levels,
            &SkillNames {
                skills: SkillsAndClasses::game(),
                strings: StringTable::game(),
                language,
                sources: &SourceNames {
                    item: &item,
                    set: &set,
                },
            },
        )
    }

    #[test]
    fn the_three_trees_of_the_class_hold_its_skills_by_page_named_in_the_interface_language() {
        let tables = SkillsAndClasses::game();
        let strings = StringTable::game();
        let trees = trees_of(
            4,
            [barbarian(None, Vec::new()), barbarian(None, Vec::new())],
            Language::Fr,
        );
        let names: Vec<String> = trees.trees.iter().map(|tree| tree.name.clone()).collect();
        assert_eq!(
            names,
            (1..=3)
                .map(|page| tree_name(strings, 4, page, Language::Fr))
                .collect::<Vec<_>>()
        );
        let cells = tables.class_skill_tree(4);
        for (page, tree) in (1..=3).zip(&trees.trees) {
            let ids: Vec<i32> = tree.skills.iter().map(|cell| cell.id).collect();
            assert_eq!(
                ids,
                cells
                    .iter()
                    .filter(|cell| cell.page == page)
                    .map(|cell| cell.skill_id)
                    .collect::<Vec<_>>()
            );
        }
        let stun = trees
            .trees
            .iter()
            .flat_map(|tree| &tree.skills)
            .find(|cell| cell.id == 139)
            .expect("Stun");
        let place = cells
            .iter()
            .find(|cell| cell.skill_id == 139)
            .expect("Stun");
        assert_eq!(
            stun,
            &SkillCell {
                id: 139,
                name: tables.skill_name(strings, 139, Language::Fr),
                icon: "stun".to_owned(),
                row: place.row,
                column: place.column,
                required_level: 12,
                requires: place.requires.clone(),
                base: 1,
                levels: [1, 1],
                sources: [
                    vec![line(SourceKind::Base, None, 1)],
                    vec![line(SourceKind::Base, None, 1)],
                ],
            }
        );
        assert_eq!(trees.item_skills, []);
    }

    #[test]
    fn a_class_unknown_to_the_game_has_three_trees_named_by_a_question_mark_without_skills() {
        let trees = trees_of(
            8,
            [CharacterSkills::default(), CharacterSkills::default()],
            Language::En,
        );
        let unknown = || SkillTree {
            name: "?".to_owned(),
            skills: Vec::new(),
        };
        assert_eq!(
            trees,
            SkillTrees {
                trees: vec![unknown(), unknown(), unknown()],
                item_skills: Vec::new(),
            }
        );
    }

    #[test]
    fn the_levels_and_sources_of_a_skill_are_those_of_each_weapon_set() {
        let trees = trees_of(
            4,
            [
                barbarian(Some((3, 2)), Vec::new()),
                barbarian(None, Vec::new()),
            ],
            Language::En,
        );
        let bash = trees
            .trees
            .iter()
            .flat_map(|tree| &tree.skills)
            .find(|cell| cell.id == 126)
            .expect("Bash");
        assert_eq!(
            (bash.name.as_str(), bash.base, bash.levels, &bash.sources),
            (
                "Bash",
                1,
                [3, 1],
                &[
                    vec![
                        line(SourceKind::Base, None, 1),
                        line(SourceKind::Item, Some("item 3"), 2)
                    ],
                    vec![line(SourceKind::Base, None, 1)],
                ]
            )
        );
    }

    #[test]
    fn a_whole_set_raising_a_skill_is_named_with_its_pieces() {
        let mut raised = barbarian(None, Vec::new());
        raised.class[0].level.detail.push(Contribution {
            source: Source::SetBonus {
                set_key: "Bul-Kathos' Children".to_owned(),
                pieces: 2,
            },
            value: 2,
        });
        let trees = trees_of(4, [raised, barbarian(None, Vec::new())], Language::En);
        assert_eq!(
            trees.trees[0].skills[0].sources[0].last(),
            Some(&SourceLine {
                kind: SourceKind::SetBonus,
                name: Some("set Bul-Kathos' Children".to_owned()),
                pieces: Some(2),
                value: 2,
            })
        );
    }

    #[test]
    fn the_skills_from_items_are_those_of_either_weapon_set_sorted_by_identifier() {
        let trees = trees_of(
            4,
            [
                barbarian(
                    None,
                    vec![skill(36, 0, Some((5, 1))), skill(54, 0, Some((7, 1)))],
                ),
                barbarian(None, vec![skill(54, 0, Some((8, 2)))]),
            ],
            Language::En,
        );
        assert_eq!(
            trees.item_skills,
            [
                ItemSkillLine {
                    id: 36,
                    name: "Fire Bolt".to_owned(),
                    icon: "firebolt".to_owned(),
                    levels: [1, 0],
                    sources: [vec![line(SourceKind::Item, Some("item 5"), 1)], Vec::new()],
                },
                ItemSkillLine {
                    id: 54,
                    name: "Teleport".to_owned(),
                    icon: "teleport".to_owned(),
                    levels: [1, 2],
                    sources: [
                        vec![line(SourceKind::Item, Some("item 7"), 1)],
                        vec![line(SourceKind::Item, Some("item 8"), 2)],
                    ],
                },
            ]
        );
    }

    #[test]
    fn the_skills_from_items_list_a_skill_given_by_the_second_weapon_set_only() {
        let trees = trees_of(
            4,
            [
                barbarian(None, Vec::new()),
                barbarian(None, vec![skill(54, 0, Some((8, 2)))]),
            ],
            Language::En,
        );
        assert_eq!(
            trees
                .item_skills
                .iter()
                .map(|line| (line.id, line.levels))
                .collect::<Vec<_>>(),
            [(54, [0, 2])]
        );
    }
}
