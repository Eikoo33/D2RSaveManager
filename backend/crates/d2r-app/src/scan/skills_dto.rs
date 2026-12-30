//! Skill trees of a character: the three trees of its class laid out as in the game, the
//! level of each skill with the items of each weapon set and its parts, then the skills its
//! items give outside its class.

use std::cmp::Reverse;
use std::collections::BTreeSet;

use d2r_core::search::spell_ligatures;
use d2r_core::statistics::skills::{
    CharacterSkill, CharacterSkills, SkillBonus as CoreBonus, SkillBonusKind as CoreKind,
};
use d2r_game_data::language::Language;
use d2r_game_data::skills_and_classes::{
    SkillElement, SkillsAndClasses, element_skills_name, tree_name,
};
use d2r_game_data::string_table::StringTable;
use serde::Serialize;

use crate::scan::statistics_dto::{NamedSource, SourceKind, SourceLine, SourceNames};

/// The skills of a character: the three trees of its class, then the skills its items give
/// outside its class. Both empty when its save could not be read.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillTrees {
    /// The trees of its class, in the order of the game (`SkillPage` 1 to 3).
    pub trees: Vec<SkillTree>,
    /// The skills its items give that are not skills of its class, of a level above 0 with
    /// one of the weapon sets, then the auras its items give when equipped (`aura`), even of a
    /// skill of its class: sorted by identifier, a skill before the aura of the same skill.
    pub item_skills: Vec<ItemSkillLine>,
    /// The skill bonuses of its active items with weapon set I, then II, each with its
    /// source: by kind, then by value from the highest, then by the name of the source, then
    /// by the name of the target.
    pub bonuses: [Vec<SkillBonus>; 2],
}

/// What a skill bonus raises.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SkillBonusKind {
    /// Every skill (`item_allskills`).
    AllSkills,
    /// The skills of the class of the character (`item_addclassskills`).
    ClassSkills,
    /// The skills of a tree of its class (`item_addskill_tab`).
    Tree,
    /// The skills of an element, of any class (`item_elemskill`).
    ElementSkills,
    /// A skill of its class (`item_singleskill`).
    Skill,
    /// A skill of any class (`item_nonclassskill`).
    OtherSkill,
    /// An aura when equipped (`item_aura`), its value the level of the aura.
    Aura,
}

/// A skill bonus an active item (or a set bonus) gives to a character, its source named as
/// a [`SourceLine`].
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillBonus {
    /// What it raises.
    pub kind: SkillBonusKind,
    /// The levels it adds.
    pub value: i64,
    /// The name of the tree (`tree`) or of the skill (`skill`, `otherSkill`, `aura`), or the
    /// text of the game for the skills of an element without its value (`elementSkills`: "to
    /// Fire Skills"), in the item language; null otherwise.
    pub target: Option<String>,
    /// The kind of its source: `item`, `ownSetBonus` or `setBonus`.
    pub source: SourceKind,
    /// The name of the item (`item`, `ownSetBonus`) or of the set (`setBonus`), in the item
    /// language.
    pub name: Option<String>,
    /// The id (`ItemRecord.id`) of the item (`item`, `ownSetBonus`); null for a whole set.
    pub item_id: Option<String>,
    /// The number of active pieces of the set (`setBonus` only); null otherwise.
    pub pieces: Option<usize>,
}

/// A skill tree of a class: its name and its skills, placed in its grid of 6 × 3.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SkillTree {
    /// Its name, in the item language.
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
    /// Its name, in the item language.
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
    /// Its damage element (`EType` of `skills.txt`), null without one.
    pub element: Option<SkillElement>,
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
    /// Its name, in the item language.
    pub name: String,
    /// Key of its icon (`frontend/src/assets/skills/`), empty for an unknown skill.
    pub icon: String,
    /// Its damage element (`EType` of `skills.txt`), null without one or for an unknown
    /// skill.
    pub element: Option<SkillElement>,
    /// Whether it is an aura its items give when equipped (`item_aura`), of the level of the
    /// stat alone, apart from the same skill given as a skill.
    pub aura: bool,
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
    /// The item language, of the names of the skills and of the trees.
    pub language: Language,
    /// The names of the sources, in the same language.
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
                    element: names.skills.skill_element(cell.skill_id),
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
        let lines: BTreeSet<(i32, bool)> = [false, true]
            .into_iter()
            .flat_map(|aura| {
                [&first, &second]
                    .into_iter()
                    .flat_map(move |skills| item_skills_of(skills, aura))
                    .map(move |skill| (skill.skill_id, aura))
            })
            .collect();
        let item_skills = lines
            .into_iter()
            .map(|(id, aura)| {
                let (levels, sources) = names.levels([&first, &second].map(|skills| {
                    item_skills_of(skills, aura)
                        .iter()
                        .find(|skill| skill.skill_id == id)
                }));
                ItemSkillLine {
                    id,
                    name: names.skill(id),
                    icon: names.skills.skill_icon(id),
                    element: names.skills.skill_element(id),
                    aura,
                    levels,
                    sources,
                }
            })
            .collect();
        SkillTrees {
            trees,
            item_skills,
            bonuses: [&first, &second].map(|skills| names.bonuses(class_id, &skills.bonuses)),
        }
    }
}

/// The skills the items give in `skills` outside the class: its item auras when `aura`,
/// otherwise the skills they name.
fn item_skills_of(skills: &CharacterSkills, aura: bool) -> &[CharacterSkill] {
    if aura { &skills.auras } else { &skills.items }
}

impl SkillNames<'_> {
    /// The skill bonuses `bonuses` of a character of class `class_id`, named and sorted by
    /// kind, by value from the highest, by the name of their source, then by the name of
    /// their target.
    fn bonuses(&self, class_id: u8, bonuses: &[CoreBonus]) -> Vec<SkillBonus> {
        let mut named: Vec<SkillBonus> = bonuses
            .iter()
            .map(|bonus| {
                let (kind, target) = match bonus.kind {
                    CoreKind::AllSkills => (SkillBonusKind::AllSkills, None),
                    CoreKind::ClassSkills => (SkillBonusKind::ClassSkills, None),
                    CoreKind::Tree { page } => (
                        SkillBonusKind::Tree,
                        Some(tree_name(self.strings, class_id, page, self.language)),
                    ),
                    CoreKind::ElementSkills { .. } => (
                        SkillBonusKind::ElementSkills,
                        Some(element_skills_name(self.strings, self.language)),
                    ),
                    CoreKind::Skill { skill_id } => {
                        (SkillBonusKind::Skill, Some(self.skill(skill_id)))
                    }
                    CoreKind::OtherSkill { skill_id } => {
                        (SkillBonusKind::OtherSkill, Some(self.skill(skill_id)))
                    }
                    CoreKind::Aura { skill_id } => {
                        (SkillBonusKind::Aura, Some(self.skill(skill_id)))
                    }
                };
                let NamedSource {
                    kind: source,
                    name,
                    item_id,
                    pieces,
                    level: _,
                    origin: _,
                    passive_aura_points: _,
                    points: _,
                } = self.sources.name(bonus.source.clone());
                SkillBonus {
                    kind,
                    value: bonus.value,
                    target,
                    source,
                    name,
                    item_id,
                    pieces,
                }
            })
            .collect();
        let spelled = |text: &Option<String>| text.as_deref().map(spell_ligatures);
        named.sort_by_cached_key(|bonus| {
            (
                bonus.kind,
                Reverse(bonus.value),
                spelled(&bonus.name),
                spelled(&bonus.target),
            )
        });
        named
    }

    /// The name of skill `id`.
    pub(crate) fn skill(&self, id: i32) -> String {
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
    use d2r_core::statistics::skills::{
        CharacterSkill, CharacterSkills, SkillBonus as CoreBonus, SkillBonusKind as CoreKind,
    };
    use d2r_core::statistics::{Contribution, SkillLevel, Source};
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language;
    use d2r_game_data::skills_and_classes::{SkillElement, SkillsAndClasses, tree_name};
    use d2r_game_data::string_table::StringTable;
    use d2r_test_tag::tag;

    use super::{
        ItemSkillLine, SkillBonus, SkillBonusKind, SkillCell, SkillNames, SkillTree, SkillTrees,
    };
    use crate::scan::statistics_dto::tests::NAMES;
    use crate::scan::statistics_dto::{SourceKind, SourceLine, SourceNames};

    /// A line of `kind` of `value`, of the item of name and id `item`, if any.
    fn line(kind: SourceKind, item: Option<(&str, &str)>, value: i64) -> SourceLine {
        SourceLine {
            kind,
            name: item.map(|(name, _)| name.to_owned()),
            item_id: item.map(|(_, id)| id.to_owned()),
            pieces: None,
            level: None,
            origin: None,
            passive_aura_points: None,
            value,
        }
    }

    #[tag(unit)]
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
                    element: None,
                    base: 1,
                    levels: [1, 2],
                    sources: [
                        vec![line(SourceKind::Base, None, 1)],
                        vec![
                            line(SourceKind::Base, None, 1),
                            line(SourceKind::Item, Some(("Arreat's Face", "/Azula#1")), 1),
                        ],
                    ],
                }],
            }],
            item_skills: vec![ItemSkillLine {
                id: 36,
                name: "Fire Bolt".to_owned(),
                icon: "firebolt".to_owned(),
                element: Some(SkillElement::Fire),
                aura: false,
                levels: [0, 1],
                sources: [
                    Vec::new(),
                    vec![line(SourceKind::Item, Some(("Enigma", "/Azula#2")), 1)],
                ],
            }],
            bonuses: [
                Vec::new(),
                vec![SkillBonus {
                    kind: SkillBonusKind::OtherSkill,
                    value: 1,
                    target: Some("Teleport".to_owned()),
                    source: SourceKind::Item,
                    name: Some("Enigma".to_owned()),
                    item_id: Some("/Azula#2".to_owned()),
                    pieces: None,
                }],
            ],
        };
        assert_eq!(
            serde_json::to_string(&trees).expect("serializable"),
            concat!(
                r#"{"trees":[{"name":"Combat Skills","skills":[{"id":139,"name":"Stun","icon":"stun","row":2,"column":2,"requiredLevel":6,"requires":[126],"element":null,"base":1,"levels":[1,2],"#,
                r#""sources":[[{"kind":"base","name":null,"itemId":null,"pieces":null,"value":1}],[{"kind":"base","name":null,"itemId":null,"pieces":null,"value":1},{"kind":"item","name":"Arreat's Face","itemId":"/Azula#1","pieces":null,"value":1}]]}]}],"#,
                r#""itemSkills":[{"id":36,"name":"Fire Bolt","icon":"firebolt","element":"fire","aura":false,"levels":[0,1],"sources":[[],[{"kind":"item","name":"Enigma","itemId":"/Azula#2","pieces":null,"value":1}]]}],"#,
                r#""bonuses":[[],[{"kind":"otherSkill","value":1,"target":"Teleport","source":"item","name":"Enigma","itemId":"/Azula#2","pieces":null}]]}"#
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
        let tables = SkillsAndClasses::game(GameKind::Warlock);
        CharacterSkills {
            class: tables
                .class_skill_ids(4)
                .into_iter()
                .map(|id| skill(id, 1, if id == 126 { bash } else { None }))
                .collect(),
            items,
            bonuses: Vec::new(),
            auras: Vec::new(),
            casts: Vec::new(),
        }
    }

    /// The skill trees of a character of class `class_id`, its items and sets named by their
    /// index and key.
    fn trees_of(class_id: u8, levels: [CharacterSkills; 2], language: Language) -> SkillTrees {
        let item = |index: usize| format!("item {index}");
        let item_id = |index: usize| format!("#{index}");
        let set = |key: &str| format!("set {key}");
        SkillTrees::new(
            class_id,
            levels,
            &SkillNames {
                skills: SkillsAndClasses::game(GameKind::Warlock),
                strings: StringTable::game(),
                language,
                sources: &SourceNames {
                    item: &item,
                    item_id: &item_id,
                    set: &set,
                    ..NAMES
                },
            },
        )
    }

    #[tag(unit)]
    #[test]
    fn the_three_trees_of_the_class_hold_its_skills_by_page_named_in_the_given_language() {
        let tables = SkillsAndClasses::game(GameKind::Warlock);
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
                element: None,
                base: 1,
                levels: [1, 1],
                sources: [
                    vec![line(SourceKind::Base, None, 1)],
                    vec![line(SourceKind::Base, None, 1)],
                ],
            }
        );
        let frenzy = trees
            .trees
            .iter()
            .flat_map(|tree| &tree.skills)
            .find(|cell| cell.id == 147)
            .expect("Frenzy");
        assert_eq!(frenzy.element, Some(SkillElement::Magic));
        assert_eq!(trees.item_skills, []);
    }

    #[tag(unit)]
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
                bonuses: Default::default(),
            }
        );
    }

    #[tag(unit)]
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
                        line(SourceKind::Item, Some(("item 3", "#3")), 2)
                    ],
                    vec![line(SourceKind::Base, None, 1)],
                ]
            )
        );
    }

    #[tag(unit)]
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
                    element: Some(SkillElement::Fire),
                    aura: false,
                    levels: [1, 0],
                    sources: [
                        vec![line(SourceKind::Item, Some(("item 5", "#5")), 1)],
                        Vec::new()
                    ],
                },
                ItemSkillLine {
                    id: 54,
                    name: "Teleport".to_owned(),
                    icon: "teleport".to_owned(),
                    element: None,
                    aura: false,
                    levels: [1, 2],
                    sources: [
                        vec![line(SourceKind::Item, Some(("item 7", "#7")), 1)],
                        vec![line(SourceKind::Item, Some(("item 8", "#8")), 2)],
                    ],
                },
            ]
        );
    }

    #[tag(unit)]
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

    /// Core bonus `kind` of `value` levels given by `source`.
    fn core_bonus(kind: CoreKind, value: i64, source: Source) -> CoreBonus {
        CoreBonus {
            kind,
            value,
            source,
        }
    }

    /// Bonus `kind` of `value` to `target`, given by the source `source` named `name`, of
    /// item id `item_id` and of `pieces` active pieces.
    fn named(
        kind: SkillBonusKind,
        value: i64,
        target: Option<&str>,
        (source, name, item_id, pieces): (SourceKind, String, Option<String>, Option<usize>),
    ) -> SkillBonus {
        SkillBonus {
            kind,
            value,
            target: target.map(str::to_owned),
            source,
            name: Some(name),
            item_id,
            pieces,
        }
    }

    #[tag(unit)]
    #[test]
    fn the_bonuses_of_each_weapon_set_are_named_and_sorted_by_kind_value_source_and_target() {
        let item = |index| Source::Item { index };
        let mut first = barbarian(None, Vec::new());
        first.bonuses = vec![
            core_bonus(CoreKind::OtherSkill { skill_id: 54 }, 1, item(2)),
            core_bonus(CoreKind::AllSkills, 1, item(5)),
            core_bonus(CoreKind::Tree { page: 2 }, 1, item(1)),
            core_bonus(
                CoreKind::AllSkills,
                2,
                Source::SetBonus {
                    set_key: "Bul-Kathos' Children".to_owned(),
                    pieces: 2,
                },
            ),
            core_bonus(CoreKind::AllSkills, 1, item(3)),
            core_bonus(CoreKind::Skill { skill_id: 126 }, 2, item(0)),
            core_bonus(CoreKind::ClassSkills, 1, Source::OwnSetBonus { index: 4 }),
            core_bonus(CoreKind::OtherSkill { skill_id: 36 }, 1, item(2)),
        ];
        let mut second = barbarian(None, Vec::new());
        second.bonuses = vec![core_bonus(CoreKind::AllSkills, 3, item(6))];
        let trees = trees_of(4, [first, second], Language::En);
        let item = |index: usize| {
            (
                SourceKind::Item,
                format!("item {index}"),
                Some(format!("#{index}")),
                None,
            )
        };
        assert_eq!(
            trees.bonuses,
            [
                vec![
                    named(
                        SkillBonusKind::AllSkills,
                        2,
                        None,
                        (
                            SourceKind::SetBonus,
                            "set Bul-Kathos' Children".to_owned(),
                            None,
                            Some(2)
                        )
                    ),
                    named(SkillBonusKind::AllSkills, 1, None, item(3)),
                    named(SkillBonusKind::AllSkills, 1, None, item(5)),
                    named(
                        SkillBonusKind::ClassSkills,
                        1,
                        None,
                        (
                            SourceKind::OwnSetBonus,
                            "item 4".to_owned(),
                            Some("#4".to_owned()),
                            None
                        )
                    ),
                    named(SkillBonusKind::Tree, 1, Some("Combat Masteries"), item(1)),
                    named(SkillBonusKind::Skill, 2, Some("Bash"), item(0)),
                    named(SkillBonusKind::OtherSkill, 1, Some("Fire Bolt"), item(2)),
                    named(SkillBonusKind::OtherSkill, 1, Some("Teleport"), item(2)),
                ],
                vec![named(SkillBonusKind::AllSkills, 3, None, item(6))],
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_source_and_the_target_of_a_bonus_are_sorted_a_ligature_as_its_two_letters() {
        let set = |key: &str| Source::SetBonus {
            set_key: key.to_owned(),
            pieces: 2,
        };
        let mut first = barbarian(None, Vec::new());
        first.bonuses = ["Zod", "Ofir", "Œil", "Odin"]
            .map(|key| core_bonus(CoreKind::AllSkills, 1, set(key)))
            .into();
        // Corbeau, Cœur de serval, Tornade
        first.bonuses.extend(
            [221, 236, 245]
                .map(|skill_id| core_bonus(CoreKind::OtherSkill { skill_id }, 1, set("Zod"))),
        );
        let trees = trees_of(4, [first, barbarian(None, Vec::new())], Language::Fr);
        let shown: Vec<&str> = trees.bonuses[0]
            .iter()
            .filter_map(|bonus| bonus.target.as_deref().or(bonus.name.as_deref()))
            .collect();
        assert_eq!(
            shown,
            [
                "set Odin",
                "set Œil",
                "set Ofir",
                "set Zod",
                "Cœur de serval",
                "Corbeau",
                "Tornade"
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_element_bonus_is_named_by_the_text_the_game_gives_it_without_its_value() {
        let bonuses = |language| {
            let mut first = barbarian(None, Vec::new());
            first.bonuses = vec![core_bonus(
                CoreKind::ElementSkills { element: 1 },
                1,
                Source::Item { index: 6 },
            )];
            trees_of(4, [first, barbarian(None, Vec::new())], language).bonuses[0]
                .iter()
                .map(|bonus| (bonus.kind, bonus.target.clone()))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            bonuses(Language::En),
            [(
                SkillBonusKind::ElementSkills,
                Some("to Fire Skills".to_owned())
            )]
        );
        assert_eq!(
            bonuses(Language::Fr),
            [(
                SkillBonusKind::ElementSkills,
                Some("aux compétences de Feu".to_owned())
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_aura_bonus_is_named_by_its_skill_after_the_other_kinds() {
        let mut first = barbarian(None, Vec::new());
        first.bonuses = vec![
            core_bonus(
                CoreKind::Aura { skill_id: 122 },
                1,
                Source::Item { index: 4 },
            ),
            core_bonus(
                CoreKind::OtherSkill { skill_id: 54 },
                1,
                Source::Item { index: 2 },
            ),
        ];
        let trees = trees_of(4, [first, barbarian(None, Vec::new())], Language::En);
        assert_eq!(
            trees.bonuses[0]
                .iter()
                .map(|bonus| (bonus.kind, bonus.value, bonus.target.as_deref()))
                .collect::<Vec<_>>(),
            [
                (SkillBonusKind::OtherSkill, 1, Some("Teleport")),
                (SkillBonusKind::Aura, 1, Some("Fanaticism")),
            ]
        );
        assert_eq!(
            serde_json::to_string(&SkillBonusKind::Aura).expect("serializable"),
            r#""aura""#
        );
    }

    #[tag(unit)]
    #[test]
    fn the_item_auras_are_item_skills_of_their_own_after_the_same_skill_given_as_a_skill() {
        let mut first = barbarian(None, vec![skill(122, 0, Some((5, 2)))]);
        first.auras = vec![skill(98, 0, Some((4, 3)))];
        let mut second = barbarian(None, Vec::new());
        second.auras = vec![skill(122, 0, Some((6, 1)))];
        let trees = trees_of(4, [first, second], Language::En);
        assert_eq!(
            trees
                .item_skills
                .iter()
                .map(|line| (line.id, line.name.as_str(), line.aura, line.levels))
                .collect::<Vec<_>>(),
            [
                (98, "Might", true, [3, 0]),
                (122, "Fanaticism", false, [2, 0]),
                (122, "Fanaticism", true, [0, 1]),
            ]
        );
        assert_eq!(
            trees.item_skills[2].sources,
            [
                Vec::new(),
                vec![line(SourceKind::Item, Some(("item 6", "#6")), 1)]
            ]
        );
    }
}
