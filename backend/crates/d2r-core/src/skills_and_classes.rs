//! Skills and character classes of the game (`skills.txt`, `skilldesc.txt`, `charstats.txt`).

use std::collections::HashMap;
use std::sync::LazyLock;

use d2r_save::txt_table::TxtTable;

use crate::language::Language;
use crate::string_table::StringTable;

/// Tables of the game, parsed on first use.
static GAME_TABLES: LazyLock<SkillsAndClasses> = LazyLock::new(|| {
    SkillsAndClasses::parse(
        include_str!("../donnees/excel/skills.txt"),
        include_str!("../donnees/excel/skilldesc.txt"),
        include_str!("../donnees/excel/charstats.txt"),
    )
});

/// Codes of the classes (`charclass`), in the order of their identifiers.
pub(crate) const CLASS_CODES: [&str; 8] = ["ama", "sor", "nec", "pal", "bar", "dru", "ass", "war"];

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
pub fn class_name(strings: &StringTable, class_id: u8, language: Language) -> String {
    CLASS_KEYS
        .get(usize::from(class_id))
        .map_or("?", |key| strings.get(key, language))
        .to_owned()
}

/// A skill of `skills.txt`.
#[derive(Debug, PartialEq)]
pub struct SkillDef {
    /// Identifier (`*Id`).
    pub id: i32,
    /// Key of the name: `str name` of its description in `skilldesc.txt`, else its name
    /// (`skill`).
    pub name_key: String,
    /// Class of the skill, -1 for a skill of no class.
    pub class_id: i32,
    /// Level required to learn the skill (`reqlevel`, 0 if empty).
    pub level_req: i32,
}

/// A character class of `charstats.txt`.
#[derive(Debug, PartialEq)]
pub struct ClassDef {
    /// Key of the « +n to <class> Skill Levels » modifier (`StrAllSkills`).
    pub all_skills: String,
    /// Keys of the « +n to <tab> Skills » modifiers (`StrSkillTab1` to `StrSkillTab3`).
    pub skill_tabs: [String; 3],
    /// Key of the « (<class> Only) » suffix (`StrClassOnly`).
    pub class_only: String,
    /// Maximum life given by a point of vitality, in quarters (`LifePerVitality`).
    pub life_per_vitality: u32,
    /// Maximum stamina given by a point of vitality, in quarters (`StaminaPerVitality`).
    pub stamina_per_vitality: u32,
    /// Maximum mana given by a point of energy, in quarters (`ManaPerMagic`).
    pub mana_per_energy: u32,
}

/// Skills and character classes.
pub struct SkillsAndClasses {
    /// Skills by identifier.
    skills: HashMap<i32, SkillDef>,
    /// Identifiers of the skills by name (`skill`).
    ids_by_name: HashMap<String, i32>,
    /// Classes by identifier.
    classes: Vec<ClassDef>,
}

impl SkillsAndClasses {
    /// Tables of the game, parsed on first use.
    pub fn game() -> &'static SkillsAndClasses {
        &GAME_TABLES
    }

    /// Parses the texts of `skills.txt`, `skilldesc.txt` and `charstats.txt`.
    pub fn parse(skills: &str, skilldesc: &str, charstats: &str) -> SkillsAndClasses {
        let (skills, ids_by_name) = parse_skills(skills, skilldesc);
        SkillsAndClasses {
            skills,
            ids_by_name,
            classes: parse_classes(charstats),
        }
    }

    /// Skill `id`, `None` if unknown.
    pub fn skill(&self, id: i32) -> Option<&SkillDef> {
        self.skills.get(&id)
    }

    /// Skill named `name` (`skill`), `None` if unknown.
    pub fn skill_named(&self, name: &str) -> Option<&SkillDef> {
        self.skill(*self.ids_by_name.get(name)?)
    }

    /// Class `class_id`, `None` out of bounds.
    pub fn class_def(&self, class_id: i32) -> Option<&ClassDef> {
        self.classes.get(usize::try_from(class_id).ok()?)
    }
}

/// Skills by identifier and their identifiers by name, the last row of a duplicate winning.
fn parse_skills(skills: &str, skilldesc: &str) -> (HashMap<i32, SkillDef>, HashMap<String, i32>) {
    let descriptions = TxtTable::parse(skilldesc);
    let names: HashMap<&str, &str> = (0..descriptions.size())
        .map(|row| {
            (
                descriptions.get(row, "skilldesc"),
                descriptions.get(row, "str name"),
            )
        })
        .collect();
    let table = TxtTable::parse(skills);
    let ids_by_name = (0..table.size())
        .map(|row| {
            (
                table.get(row, "skill").to_owned(),
                table.get_int(row, "*Id"),
            )
        })
        .collect();
    let skills = (0..table.size())
        .map(|row| {
            let id = table.get_int(row, "*Id");
            let name_key = names
                .get(table.get(row, "skilldesc"))
                .copied()
                .unwrap_or(table.get(row, "skill"));
            let class_id = (0..)
                .zip(CLASS_CODES)
                .find(|&(_, code)| code == table.get(row, "charclass"))
                .map_or(-1, |(index, _)| index);
            let skill = SkillDef {
                id,
                name_key: name_key.to_owned(),
                class_id,
                level_req: table.get_int(row, "reqlevel"),
            };
            (id, skill)
        })
        .collect();
    (skills, ids_by_name)
}

/// Classes in the order of `charstats.txt`, without the `Expansion` separator.
fn parse_classes(charstats: &str) -> Vec<ClassDef> {
    let table = TxtTable::parse(charstats);
    (0..table.size())
        .filter(|&row| table.get(row, "class") != "Expansion")
        .map(|row| ClassDef {
            all_skills: table.get(row, "StrAllSkills").to_owned(),
            skill_tabs: ["StrSkillTab1", "StrSkillTab2", "StrSkillTab3"]
                .map(|column| table.get(row, column).to_owned()),
            class_only: table.get(row, "StrClassOnly").to_owned(),
            life_per_vitality: table.get_number(row, "LifePerVitality"),
            stamina_per_vitality: table.get_number(row, "StaminaPerVitality"),
            mana_per_energy: table.get_number(row, "ManaPerMagic"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{ClassDef, SkillDef, SkillsAndClasses, class_name};
    use crate::language::Language::{En, Fr};
    use crate::string_table::StringTable;

    fn skills(skills: &str, skilldesc: &str) -> SkillsAndClasses {
        SkillsAndClasses::parse(skills, skilldesc, "")
    }

    #[test]
    fn a_class_is_named_by_the_strings_of_the_game_and_an_unknown_class_by_a_question_mark() {
        let strings = StringTable::game();
        assert_eq!(class_name(strings, 0, En), "Amazon");
        assert_eq!(class_name(strings, 7, Fr), "Démoniste");
        assert_eq!(class_name(strings, 8, En), "?");
    }

    #[test]
    fn the_name_of_a_skill_comes_from_its_description_and_its_level_from_reqlevel() {
        let tables = skills(
            "skill\t*Id\tcharclass\tskilldesc\treqlevel\n\
             Teleport\t54\tsor\tteleport\t18\n",
            "skilldesc\tstr name\n\
             teleport\tskillname54\n",
        );
        assert_eq!(
            tables.skill(54),
            Some(&SkillDef {
                id: 54,
                name_key: "skillname54".to_owned(),
                class_id: 1,
                level_req: 18,
            })
        );
    }

    #[test]
    fn a_skill_is_found_by_its_name_in_the_table() {
        let tables = skills(
            "skill\t*Id\tcharclass\tskilldesc\n\
             Fire Arrow\t7\tama\tfire arrow\n\
             Holy Freeze\t114\tpal\t\n",
            "skilldesc\tstr name\n\
             fire arrow\tskillname7\n",
        );
        let id = |name| tables.skill_named(name).map(|skill| skill.id);
        assert_eq!(id("Fire Arrow"), Some(7));
        assert_eq!(id("Holy Freeze"), Some(114));
        assert_eq!(id("fire arrow"), None);
        assert_eq!(id(""), None);
    }

    #[test]
    fn without_a_known_description_the_name_of_a_skill_is_its_name_in_the_table() {
        let tables = skills(
            "skill\t*Id\tcharclass\tskilldesc\n\
             Fire Hit\t156\t\t\n\
             Self Heal\t415\t\tself heal\n",
            "skilldesc\tstr name\n\
             teleport\tskillname54\n",
        );
        let name_key = |id| tables.skill(id).map(|skill| skill.name_key.as_str());
        assert_eq!(name_key(156), Some("Fire Hit"));
        assert_eq!(name_key(415), Some("Self Heal"));
    }

    #[test]
    fn the_class_of_a_skill_is_the_index_of_its_code_and_minus_one_without_a_class() {
        let tables = skills(
            "skill\t*Id\tcharclass\tskilldesc\n\
             Attack\t0\t\t\n\
             Magic Arrow\t6\tama\t\n\
             Fire Bolt\t36\tsor\t\n\
             Amplify Damage\t66\tnec\t\n\
             Sacrifice\t96\tpal\t\n\
             Bash\t126\tbar\t\n\
             Raven\t221\tdru\t\n\
             Fire Blast\t251\tass\t\n\
             Bind Demon\t382\twar\t\n\
             Unknown\t999\txyz\t\n",
            "",
        );
        let class_id = |id| tables.skill(id).map(|skill| skill.class_id);
        assert_eq!(class_id(0), Some(-1));
        assert_eq!(class_id(6), Some(0));
        assert_eq!(class_id(36), Some(1));
        assert_eq!(class_id(66), Some(2));
        assert_eq!(class_id(96), Some(3));
        assert_eq!(class_id(126), Some(4));
        assert_eq!(class_id(221), Some(5));
        assert_eq!(class_id(251), Some(6));
        assert_eq!(class_id(382), Some(7));
        assert_eq!(class_id(999), Some(-1));
    }

    #[test]
    fn the_last_row_of_a_duplicate_wins_and_a_known_empty_description_name_is_kept() {
        let tables = skills(
            "skill\t*Id\tcharclass\tskilldesc\n\
             First\t7\tama\tfirst\n\
             Second\t7\tsor\tsecond\n\
             Empty\t8\t\tempty\n",
            "skilldesc\tstr name\n\
             second\tskillnameA\n\
             second\tskillnameB\n\
             empty\t\n",
        );
        assert_eq!(
            tables.skill(7),
            Some(&SkillDef {
                id: 7,
                name_key: "skillnameB".to_owned(),
                class_id: 1,
                level_req: 0,
            })
        );
        assert_eq!(
            tables.skill(8).map(|skill| skill.name_key.as_str()),
            Some("")
        );
        assert_eq!(tables.skill(9), None);
    }

    #[test]
    fn the_classes_in_order_without_the_expansion_separator_within_bounds() {
        let tables = SkillsAndClasses::parse(
            "",
            "",
            "class\tStrAllSkills\tStrSkillTab1\tStrSkillTab2\tStrSkillTab3\tStrClassOnly\t\
             LifePerVitality\tStaminaPerVitality\tManaPerMagic\n\
             Amazon\tModStr3a\tStrSklTabItem3\tStrSklTabItem2\tStrSklTabItem1\tAmaOnly\t12\t4\t6\n\
             Expansion\t\t\t\t\t\n\
             Druid\tModStre8a\tStrSklTabItem16\tStrSklTabItem17\tStrSklTabItem18\tDruOnly\n",
        );
        assert_eq!(tables.class_def(-1), None);
        assert_eq!(
            tables.class_def(0),
            Some(&ClassDef {
                all_skills: "ModStr3a".to_owned(),
                skill_tabs: [
                    "StrSklTabItem3".to_owned(),
                    "StrSklTabItem2".to_owned(),
                    "StrSklTabItem1".to_owned(),
                ],
                class_only: "AmaOnly".to_owned(),
                life_per_vitality: 12,
                stamina_per_vitality: 4,
                mana_per_energy: 6,
            })
        );
        assert_eq!(
            tables.class_def(1).map(|class| class.class_only.as_str()),
            Some("DruOnly")
        );
        assert_eq!(tables.class_def(2), None);
    }

    /// Values of the `testdata/golden/describe/` files (« Level 1 Teleport »,
    /// « +1 to Bind Demon (Warlock Only) »).
    #[test]
    fn skills_of_the_game() {
        let skill = |id| {
            SkillsAndClasses::game()
                .skill(id)
                .map(|skill| (skill.name_key.as_str(), skill.class_id))
        };
        assert_eq!(skill(54), Some(("skillname54", 1)));
        assert_eq!(skill(382), Some(("BindDemonName", 7)));
        assert_eq!(skill(0), Some(("skillname0", -1)));
        // Without a description in `skilldesc.txt`, or with an unknown one.
        assert_eq!(skill(156), Some(("Fire Hit", -1)));
        assert_eq!(skill(415), Some(("UberAncientsHeal", -1)));
        assert_eq!(skill(-1), None);
    }

    #[test]
    fn classes_of_the_game() {
        let class_only = |class_id| {
            SkillsAndClasses::game()
                .class_def(class_id)
                .map(|class| class.class_only.as_str())
        };
        let all: Vec<_> = (-1..=8).map(class_only).collect();
        assert_eq!(
            all,
            [
                None,
                Some("AmaOnly"),
                Some("SorOnly"),
                Some("NecOnly"),
                Some("PalOnly"),
                Some("BarOnly"),
                Some("DruOnly"),
                Some("AssOnly"),
                Some("WarOnly"),
                None,
            ]
        );
        assert_eq!(
            SkillsAndClasses::game().class_def(7),
            Some(&ClassDef {
                all_skills: "ModStrge9".to_owned(),
                skill_tabs: [
                    "StrSklTabItem24".to_owned(),
                    "StrSklTabItem22".to_owned(),
                    "StrSklTabItem23".to_owned(),
                ],
                class_only: "WarOnly".to_owned(),
                life_per_vitality: 12,
                stamina_per_vitality: 4,
                mana_per_energy: 8,
            })
        );
    }
}
