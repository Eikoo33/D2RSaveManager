//! Skills and character classes of the game (`skills.txt`, `skilldesc.txt`, `charstats.txt`).

use std::collections::HashMap;

use d2r_game_data::game_kind::GameKind;
use d2r_game_data::per_kind::PerKind;
use d2r_game_data::string_table::StringTable;
use d2r_save::txt_table::TxtTable;
use serde::Serialize;

use crate::language::Language;
use crate::per_kind::excel;
use crate::skill_buttons::AcceptedButtons;
use crate::skill_description::{DescriptionLine, description_lines};
use crate::skill_effects::SkillEffects;
use crate::skill_screen::SkillScreen;
use crate::skill_use::SkillUse;

/// Tables of each kind of game, parsed on first use.
static GAME_TABLES: PerKind<SkillsAndClasses> = PerKind::new(
    || {
        SkillsAndClasses::parse(
            excel!("expansion", "skills"),
            excel!("expansion", "skilldesc"),
            excel!("expansion", "charstats"),
        )
    },
    || {
        SkillsAndClasses::parse(
            excel!("reign-of-the-warlock", "skills"),
            excel!("reign-of-the-warlock", "skilldesc"),
            excel!("reign-of-the-warlock", "charstats"),
        )
    },
);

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

/// Keys of the tree names in the strings of the game (titles of the skill tree tabs), by
/// class identifier, then in the order of the pages (`SkillPage` 1 to 3).
const TREE_KEYS: [[&str; 3]; 8] = [
    ["SkillCategoryAm3", "SkillCategoryAm2", "SkillCategoryAm1"],
    ["SkillCategorySo3", "SkillCategorySo2", "SkillCategorySo1"],
    ["SkillCategoryNe3", "SkillCategoryNe2", "SkillCategoryNe1"],
    ["SkillCategoryPa3", "SkillCategoryPa2", "SkillCategoryPa1"],
    ["SkillCategoryBa3", "SkillCategoryBa2", "SkillCategoryBa1"],
    ["SkillCategoryDr3", "SkillCategoryDr2", "SkillCategoryDr1"],
    ["SkillCategoryAs3", "SkillCategoryAs2", "SkillCategoryAs1"],
    ["SkillCategoryWa1", "SkillCategoryWa2", "SkillCategoryWa3"],
];

/// Name of the class in `language`, `?` if unknown.
pub fn class_name(strings: &StringTable, class_id: u8, language: Language) -> String {
    CLASS_KEYS
        .get(usize::from(class_id))
        .map_or("?", |key| strings.get(key, language))
        .to_owned()
}

/// Name of tree `page` (1 to 3, `SkillPage` of `skilldesc.txt`) of class `class_id` in
/// `language`, `?` if unknown.
pub fn tree_name(strings: &StringTable, class_id: u8, page: u8, language: Language) -> String {
    TREE_KEYS
        .get(usize::from(class_id))
        .and_then(|keys| keys.get(usize::from(page).checked_sub(1)?))
        .map_or("?", |key| strings.get(key, language))
        .to_owned()
}

/// Key of the text of `item_elemskill` (`descstrpos` of `itemstatcost.txt`), "%+d to Fire
/// Skills": the game gives it whatever the element.
const ELEMENT_SKILLS_KEY: &str = "ModStr3i";

/// What a bonus to the skills of an element raises, as the game words it without its value
/// ("to Fire Skills", "aux compétences de Feu"), in `language`.
pub fn element_skills_name(strings: &StringTable, language: Language) -> String {
    strings
        .get(ELEMENT_SKILLS_KEY, language)
        .replace("%+d", "")
        .trim()
        .to_owned()
}

/// A skill of `skills.txt`.
#[derive(Debug, PartialEq)]
pub struct SkillDef {
    /// Identifier (`*Id`).
    pub id: i32,
    /// Language-independent name (`skill`).
    pub skill: String,
    /// Key of the name: `str name` of its description in `skilldesc.txt`, else its name
    /// (`skill`).
    pub name_key: String,
    /// Class of the skill, -1 for a skill of no class.
    pub class_id: i32,
    /// Level required to learn the skill (`reqlevel`, 0 if empty).
    pub level_req: i32,
    /// Damage element of the skill (`EType`), `None` without one.
    pub element: Option<SkillElement>,
}

/// The damage element of a skill (`EType` of `skills.txt`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SkillElement {
    /// Fire damage (`fire`).
    Fire,
    /// Cold damage (`cold`).
    Cold,
    /// Lightning damage (`ltng`).
    Lightning,
    /// Poison damage (`pois`).
    Poison,
    /// Magic damage (`mag`).
    Magic,
}

impl SkillElement {
    /// Its row in `elemtypes.txt`, the parameter of `item_elemskill` ("+N to Fire Skills",
    /// `fireskill` of `properties.txt`: 1).
    pub fn elemtypes_row(self) -> i32 {
        match self {
            SkillElement::Fire => 1,
            SkillElement::Lightning => 2,
            SkillElement::Magic => 3,
            SkillElement::Cold => 4,
            SkillElement::Poison => 5,
        }
    }
}

/// A skill in the skill tree of its class.
#[derive(Clone, Debug, PartialEq)]
pub struct SkillTreeCell {
    /// Identifier of the skill (`*Id` of `skills.txt`).
    pub skill_id: i32,
    /// Tree of the class holding the skill, 1 to 3 (`SkillPage` of `skilldesc.txt`).
    pub page: u8,
    /// Row of the skill in its tree, 1 to 6 (`SkillRow` of `skilldesc.txt`).
    pub row: u8,
    /// Column of the skill in its tree, 1 to 3 (`SkillColumn` of `skilldesc.txt`).
    pub column: u8,
    /// Level required to learn the skill (`reqlevel` of `skills.txt`, 0 if empty).
    pub required_level: i32,
    /// Identifiers of its prerequisites (`reqskill1` to `reqskill3` of `skills.txt`), in the
    /// order of the columns.
    pub requires: Vec<i32>,
    /// Key of its icon: its name (`skill`) in lower case, without what is not a letter or a
    /// digit (`frontend/src/assets/skills/`).
    pub icon: String,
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
    /// Bonus of the class to its attack rating (`ToHitFactor`), negative for some classes.
    pub to_hit_factor: i32,
}

/// Skills and character classes.
pub struct SkillsAndClasses {
    /// Skills by identifier.
    skills: HashMap<i32, SkillDef>,
    /// Identifiers of the skills by name (`skill`), in lower case.
    ids_by_name: HashMap<String, i32>,
    /// Places of the skills in the trees, by identifier.
    cells: HashMap<i32, SkillTreeCell>,
    /// Effects of the skills on the statistics, by identifier.
    effects: HashMap<i32, SkillEffects>,
    /// What the character screen shows for the skills, by identifier.
    screens: HashMap<i32, SkillScreen>,
    /// The lines of the descriptions of the skills, by identifier.
    descriptions: HashMap<i32, Vec<DescriptionLine>>,
    /// How the skills use the weapons, by identifier.
    uses: HashMap<i32, SkillUse>,
    /// The buttons that accept the skills, by identifier.
    buttons: HashMap<i32, AcceptedButtons>,
    /// Classes by identifier.
    classes: Vec<ClassDef>,
}

impl SkillsAndClasses {
    /// Tables of the kind of game `kind`, parsed on first use.
    pub fn game(kind: GameKind) -> &'static SkillsAndClasses {
        GAME_TABLES.get(kind)
    }

    /// Parses the texts of `skills.txt`, `skilldesc.txt` and `charstats.txt`.
    pub fn parse(skills: &str, skilldesc: &str, charstats: &str) -> SkillsAndClasses {
        SkillsAndClasses {
            classes: parse_classes(charstats),
            ..parse_skills(skills, skilldesc)
        }
    }

    /// Skill `id`, `None` if unknown.
    pub fn skill(&self, id: i32) -> Option<&SkillDef> {
        self.skills.get(&id)
    }

    /// Skill named `name` (`skill`) whatever its case, `None` if unknown: `uniqueitems.txt`
    /// writes `feral rage` the skill `Feral Rage`.
    pub fn skill_named(&self, name: &str) -> Option<&SkillDef> {
        self.skill(*self.ids_by_name.get(&name.to_lowercase())?)
    }

    /// Identifiers of the skills of class `class_id` in the order of the save: sorted by
    /// identifier (the skills section of a `.d2s` holds one byte per skill of the class, in
    /// that order); empty for an unknown class.
    pub fn class_skill_ids(&self, class_id: u8) -> Vec<i32> {
        let mut ids: Vec<i32> = self
            .skills
            .values()
            .filter(|skill| skill.class_id == i32::from(class_id))
            .map(|skill| skill.id)
            .collect();
        ids.sort_unstable();
        ids
    }

    /// Skill tree of class `class_id`: its skills in the order of the save
    /// ([`SkillsAndClasses::class_skill_ids`]).
    pub fn class_skill_tree(&self, class_id: u8) -> Vec<SkillTreeCell> {
        self.class_skill_ids(class_id)
            .iter()
            .map(|id| self.cells[id].clone())
            .collect()
    }

    /// Name of skill `id` in `language`, `?` if the skill is unknown.
    pub fn skill_name(&self, strings: &StringTable, id: i32, language: Language) -> String {
        self.skill(id)
            .map_or("?", |skill| strings.get(&skill.name_key, language))
            .to_owned()
    }

    /// Key of the icon of skill `id` ([`SkillTreeCell::icon`]), empty if the skill is
    /// unknown.
    pub fn skill_icon(&self, id: i32) -> String {
        self.cells
            .get(&id)
            .map(|cell| cell.icon.clone())
            .unwrap_or_default()
    }

    /// Damage element of skill `id`, `None` for a skill without one or unknown.
    pub fn skill_element(&self, id: i32) -> Option<SkillElement> {
        self.skill(id)?.element
    }

    /// What skill `id` gives to the statistics, `None` if the skill is unknown.
    pub fn skill_effects(&self, id: i32) -> Option<&SkillEffects> {
        self.effects.get(&id)
    }

    /// What the character screen shows for skill `id`, `None` if the skill is unknown.
    pub fn skill_screen(&self, id: i32) -> Option<&SkillScreen> {
        self.screens.get(&id)
    }

    /// The lines of the description of skill `id`, none without a description.
    pub fn skill_description(&self, id: i32) -> &[DescriptionLine] {
        self.descriptions.get(&id).map_or(&[], Vec::as_slice)
    }

    /// How skill `id` uses the weapons of its wearer, `None` if the skill is unknown.
    pub fn skill_use(&self, id: i32) -> Option<&SkillUse> {
        self.uses.get(&id)
    }

    /// The buttons of the game that accept skill `id`, none if the skill is unknown.
    pub fn accepted_buttons(&self, id: i32) -> AcceptedButtons {
        self.buttons.get(&id).copied().unwrap_or_default()
    }

    /// Class `class_id`, `None` out of bounds.
    pub fn class_def(&self, class_id: i32) -> Option<&ClassDef> {
        self.classes.get(usize::try_from(class_id).ok()?)
    }
}

/// Skills by identifier, their identifiers by name, their places in the trees and their
/// effects, the last row of a duplicate winning; no class.
fn parse_skills(skills: &str, skilldesc: &str) -> SkillsAndClasses {
    let descriptions = TxtTable::parse(skilldesc);
    let rows: HashMap<&str, usize> = (0..descriptions.size())
        .map(|row| (descriptions.get(row, "skilldesc"), row))
        .collect();
    let table = TxtTable::parse(skills);
    // a row without `*Id` is a skill these tables do not have (the Warlock's skills in the
    // Expansion)
    let rows_with_id: Vec<usize> = (0..table.size())
        .filter(|&row| !table.get(row, "*Id").is_empty())
        .collect();
    let ids_by_name: HashMap<String, i32> = rows_with_id
        .iter()
        .map(|&row| {
            (
                table.get(row, "skill").to_lowercase(),
                table.get_int(row, "*Id"),
            )
        })
        .collect();
    let mut definitions = HashMap::new();
    let mut cells = HashMap::new();
    let mut effects = HashMap::new();
    let mut screens = HashMap::new();
    let mut description_texts = HashMap::new();
    let mut uses = HashMap::new();
    let mut buttons = HashMap::new();
    for &row in &rows_with_id {
        let id = table.get_int(row, "*Id");
        let description = rows.get(table.get(row, "skilldesc")).copied();
        let described = |column| description.map_or("", |line| descriptions.get(line, column));
        let name = table.get(row, "skill");
        let name_key = description.map_or(name, |_| described("str name"));
        let class_id = (0..)
            .zip(CLASS_CODES)
            .find(|&(_, code)| code == table.get(row, "charclass"))
            .map_or(-1, |(index, _)| index);
        let level_req = table.get_int(row, "reqlevel");
        let place = |column| description.map_or(0, |line| descriptions.get_number(line, column));
        let cell = SkillTreeCell {
            skill_id: id,
            page: place("SkillPage"),
            row: place("SkillRow"),
            column: place("SkillColumn"),
            required_level: level_req,
            requires: ["reqskill1", "reqskill2", "reqskill3"]
                .iter()
                .filter_map(|column| {
                    ids_by_name
                        .get(&table.get(row, column).to_lowercase())
                        .copied()
                })
                .collect(),
            icon: icon_key(name),
        };
        let skill = SkillDef {
            id,
            skill: name.to_owned(),
            name_key: name_key.to_owned(),
            class_id,
            level_req,
            element: element(table.get(row, "EType")),
        };
        definitions.insert(id, skill);
        cells.insert(id, cell);
        effects.insert(id, SkillEffects::read(&table, row));
        let screen = description.map(|line| SkillScreen::read(&descriptions, line));
        screens.insert(id, screen.unwrap_or_default());
        let lines = description.map(|line| description_lines(&descriptions, line));
        description_texts.insert(id, lines.unwrap_or_default());
        uses.insert(id, SkillUse::read(&table, row));
        buttons.insert(id, AcceptedButtons::read(&table, row));
    }
    SkillsAndClasses {
        skills: definitions,
        ids_by_name,
        cells,
        effects,
        screens,
        descriptions: description_texts,
        uses,
        buttons,
        classes: Vec::new(),
    }
}

/// Damage element of code `code` (`EType` of `skills.txt`), `None` for an empty code or a
/// code that is not a damage element (`stun`).
fn element(code: &str) -> Option<SkillElement> {
    match code {
        "fire" => Some(SkillElement::Fire),
        "cold" => Some(SkillElement::Cold),
        "ltng" => Some(SkillElement::Lightning),
        "pois" => Some(SkillElement::Poison),
        "mag" => Some(SkillElement::Magic),
        _ => None,
    }
}

/// Key of the icon of the skill named `name`: in lower case, without what is not an ASCII
/// letter or digit.
fn icon_key(name: &str) -> String {
    name.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|letter| letter.to_ascii_lowercase())
        .collect()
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
            to_hit_factor: table.get_int(row, "ToHitFactor"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::string_table::StringTable;
    use d2r_test_tag::tag;

    use super::{
        ClassDef, SkillDef, SkillElement, SkillTreeCell, SkillsAndClasses, class_name,
        element_skills_name, tree_name,
    };
    use crate::language::Language::{self, En, Fr};

    fn skills(skills: &str, skilldesc: &str) -> SkillsAndClasses {
        SkillsAndClasses::parse(skills, skilldesc, "")
    }

    #[tag(unit)]
    #[test]
    fn a_class_is_named_by_the_strings_of_the_game_and_an_unknown_class_by_a_question_mark() {
        let strings = StringTable::game();
        assert_eq!(class_name(strings, 0, En), "Amazon");
        assert_eq!(class_name(strings, 7, Fr), "Démoniste");
        assert_eq!(class_name(strings, 8, En), "?");
    }

    #[tag(unit)]
    #[test]
    fn the_trees_of_a_class_are_named_in_the_order_of_their_pages_by_the_strings_of_the_game() {
        let strings = StringTable::game();
        let trees = |class_id, language| {
            (1..=3)
                .map(|page| tree_name(strings, class_id, page, language))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            trees(0, En),
            ["Bow and Crossbow", "Passive and Magic", "Javelin and Spear"]
        );
        assert_eq!(
            trees(1, En),
            ["Fire Spells", "Lightning Spells", "Cold Spells"]
        );
        assert_eq!(trees(2, En), ["Curses", "Poison and Bone", "Summoning"]);
        assert_eq!(
            trees(3, En),
            ["Combat Skills", "Offensive Auras", "Defensive Auras"]
        );
        assert_eq!(
            trees(4, En),
            ["Combat Skills", "Combat Masteries", "Warcries"]
        );
        assert_eq!(trees(5, En), ["Summoning", "Shape Shifting", "Elemental"]);
        assert_eq!(
            trees(6, En),
            ["Traps", "Shadow Disciplines", "Martial Arts"]
        );
        assert_eq!(trees(7, En), ["Demon", "Eldritch", "Chaos"]);
        assert_eq!(
            trees(4, Fr),
            [
                "Compétences de combat",
                "Maîtrises de combat",
                "Cris de guerre"
            ]
        );
        assert_eq!(tree_name(strings, 0, 0, En), "?");
        assert_eq!(tree_name(strings, 0, 4, En), "?");
        assert_eq!(tree_name(strings, 8, 1, En), "?");
    }

    #[tag(unit)]
    #[test]
    fn a_skill_is_named_by_the_strings_of_the_game_and_an_unknown_skill_by_a_question_mark() {
        let tables = SkillsAndClasses::game(GameKind::Warlock);
        let strings = StringTable::game();
        assert_eq!(tables.skill_name(strings, 54, En), "Teleport");
        assert_eq!(tables.skill_name(strings, 382, Fr), "Lier un démon");
        assert_eq!(tables.skill_name(strings, -1, En), "?");
    }

    #[tag(unit)]
    #[test]
    fn the_icon_of_a_skill_of_any_class_is_its_key_and_an_unknown_skill_has_none() {
        let tables = SkillsAndClasses::game(GameKind::Warlock);
        assert_eq!(tables.skill_icon(54), "teleport");
        assert_eq!(tables.skill_icon(114), "holyfreeze");
        assert_eq!(tables.skill_icon(-1), "");
    }

    #[tag(unit)]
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
                skill: "Teleport".to_owned(),
                name_key: "skillname54".to_owned(),
                class_id: 1,
                level_req: 18,
                element: None,
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn a_bonus_to_the_skills_of_an_element_is_worded_as_the_game_words_it_without_its_value() {
        let strings = StringTable::game();
        assert_eq!(element_skills_name(strings, En), "to Fire Skills");
        assert_eq!(element_skills_name(strings, Fr), "aux compétences de Feu");
    }

    #[tag(unit)]
    #[test]
    fn an_element_is_known_by_its_row_in_elemtypes() {
        // `elemtypes.txt`: 0 none, 1 fire, 2 lightning, 3 magic, 4 cold, 5 poison
        assert_eq!(
            [
                SkillElement::Fire,
                SkillElement::Lightning,
                SkillElement::Magic,
                SkillElement::Cold,
                SkillElement::Poison,
            ]
            .map(SkillElement::elemtypes_row),
            [1, 2, 3, 4, 5]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_skill_is_found_by_its_name_in_the_table_whatever_the_case() {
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
        // Cerebus writes `feral rage` the skill `Feral Rage`
        assert_eq!(id("fire arrow"), Some(7));
        assert_eq!(id("Ice Arrow"), None);
        assert_eq!(id(""), None);
    }

    #[tag(unit)]
    #[test]
    fn no_two_skills_of_the_game_differ_by_the_case_of_their_name_only() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let tables = SkillsAndClasses::game(kind);
            for skill in tables.skills.values() {
                let named = tables.skill_named(&skill.skill).map(|named| named.id);
                assert_eq!(named, Some(skill.id), "{}", skill.skill);
            }
        }
    }

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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
                skill: "Second".to_owned(),
                name_key: "skillnameB".to_owned(),
                class_id: 1,
                level_req: 0,
                element: None,
            })
        );
        assert_eq!(
            tables.skill(8).map(|skill| skill.name_key.as_str()),
            Some("")
        );
        assert_eq!(tables.skill(9), None);
    }

    #[tag(unit)]
    #[test]
    fn the_skills_of_a_class_in_the_order_of_the_save_are_sorted_by_identifier() {
        let tables = skills(
            "skill\t*Id\tcharclass\n\
             Raven\t221\tdru\n\
             Jab\t10\tama\n\
             Magic Arrow\t6\tama\n\
             Attack\t0\t\n\
             Fire Arrow\t7\tama\n",
            "",
        );
        assert_eq!(tables.class_skill_ids(0), [6, 7, 10]);
        assert_eq!(tables.class_skill_ids(5), [221]);
        assert!(tables.class_skill_ids(1).is_empty());
    }

    #[tag(unit)]
    #[test]
    fn the_tree_of_a_class_places_its_skills_and_links_them_to_their_prerequisites() {
        let tables = skills(
            "skill\t*Id\tcharclass\tskilldesc\treqlevel\treqskill1\treqskill2\treqskill3\n\
             Multiple Shot\t12\tama\tmultiple shot\t6\tMagic Arrow\t\t\n\
             Magic Arrow\t6\tama\tmagic arrow\t1\t\t\t\n\
             Fire Bolt\t36\tsor\tfire bolt\t1\t\t\t\n\
             Exploding Arrow\t16\tama\texploding arrow\t12\tFire Arrow\tMultiple Shot\tMagic Arrow\n",
            "skilldesc\tSkillPage\tSkillRow\tSkillColumn\n\
             magic arrow\t1\t1\t2\n\
             multiple shot\t1\t2\t2\n\
             exploding arrow\t3\t3\t3\n",
        );
        let cell = |skill_id, (page, row, column), required_level, requires: &[i32], icon: &str| {
            SkillTreeCell {
                skill_id,
                page,
                row,
                column,
                required_level,
                requires: requires.to_vec(),
                icon: icon.to_owned(),
            }
        };
        assert_eq!(
            tables.class_skill_tree(0),
            [
                cell(6, (1, 1, 2), 1, &[], "magicarrow"),
                cell(12, (1, 2, 2), 6, &[6], "multipleshot"),
                // An unknown prerequisite (Fire Arrow) is left out.
                cell(16, (3, 3, 3), 12, &[12, 6], "explodingarrow"),
            ]
        );
        assert_eq!(tables.class_skill_tree(8), []);
    }

    #[tag(unit)]
    #[test]
    fn the_classes_in_order_without_the_expansion_separator_within_bounds() {
        let tables = SkillsAndClasses::parse(
            "",
            "",
            "class\tStrAllSkills\tStrSkillTab1\tStrSkillTab2\tStrSkillTab3\tStrClassOnly\t\
             LifePerVitality\tStaminaPerVitality\tManaPerMagic\tToHitFactor\n\
             Amazon\tModStr3a\tStrSklTabItem3\tStrSklTabItem2\tStrSklTabItem1\tAmaOnly\t12\t4\t6\t-7\n\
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
                to_hit_factor: -7,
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
    #[tag(unit)]
    #[test]
    fn skills_of_the_game() {
        let skill = |id| {
            SkillsAndClasses::game(GameKind::Warlock)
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

    /// Each playable class, the Warlock included, has 30 skills, each one at its own place of
    /// a 6 × 3 grid of one of the 3 trees, below or beside its prerequisites of the same tree
    /// (Skeleton Mastery follows Raise Skeleton on the same row), named in both languages;
    /// icon keys match the files of the mercenary card (`holyfreeze`, `blessedaim`).
    #[tag(unit)]
    #[test]
    fn skill_trees_of_the_game() {
        let tables = SkillsAndClasses::game(GameKind::Warlock);
        let strings = StringTable::game();
        for class_id in 0..8 {
            let tree = tables.class_skill_tree(class_id);
            assert_eq!(tree.len(), 30, "class {class_id}");
            let mut places: Vec<_> = tree
                .iter()
                .map(|cell| (cell.page, cell.row, cell.column))
                .collect();
            places.sort_unstable();
            places.dedup();
            assert_eq!(places.len(), 30, "class {class_id}");
            for cell in &tree {
                assert!((1..=3).contains(&cell.page), "{cell:?}");
                assert!((1..=6).contains(&cell.row), "{cell:?}");
                assert!((1..=3).contains(&cell.column), "{cell:?}");
                for required in &cell.requires {
                    let prerequisite = tree
                        .iter()
                        .find(|other| other.skill_id == *required)
                        .expect("prerequisite of the class");
                    assert_eq!(prerequisite.page, cell.page, "{cell:?}");
                    assert!(prerequisite.row <= cell.row, "{cell:?}");
                }
                let key = &tables.skill(cell.skill_id).unwrap().name_key;
                for language in Language::ALL {
                    assert!(
                        strings.find(key, language).is_some(),
                        "{cell:?} {language:?}"
                    );
                }
            }
        }
        assert!(tables.class_skill_tree(8).is_empty());
        let icon = |id| {
            tables
                .class_skill_tree(3)
                .into_iter()
                .find(|cell| cell.skill_id == id)
        };
        assert_eq!(
            icon(114).map(|cell| cell.icon),
            Some("holyfreeze".to_owned())
        );
        assert_eq!(
            icon(108).map(|cell| cell.icon),
            Some("blessedaim".to_owned())
        );
        assert_eq!(tables.class_skill_ids(7).first(), Some(&373));
        assert_eq!(tables.class_skill_ids(7).last(), Some(&402));
    }

    /// The damage element of skills of every class, the Warlock included, and of skills of
    /// no class, from `EType`: `stun` is no damage element.
    #[tag(unit)]
    #[test]
    fn damage_elements_of_the_game() {
        let tables = SkillsAndClasses::game(GameKind::Warlock);
        let cases = [
            ("Poison Javelin", Some(SkillElement::Poison)),
            ("Lightning Fury", Some(SkillElement::Lightning)),
            ("Fire Bolt", Some(SkillElement::Fire)),
            ("Frost Nova", Some(SkillElement::Cold)),
            ("Nova", Some(SkillElement::Lightning)),
            ("Teleport", None),
            ("Bone Spear", Some(SkillElement::Magic)),
            ("Poison Nova", Some(SkillElement::Poison)),
            ("Blessed Hammer", Some(SkillElement::Magic)),
            ("Holy Freeze", Some(SkillElement::Cold)),
            ("Bash", None),
            ("Stun", None),
            ("Armageddon", Some(SkillElement::Fire)),
            ("Psychic Hammer", Some(SkillElement::Magic)),
            ("Mind Blast", None),
            ("Eldritch Blast", Some(SkillElement::Magic)),
            ("Attack", None),
            ("DiabCold", Some(SkillElement::Magic)),
        ];
        for (name, element) in cases {
            let id = tables.skill_named(name).expect(name).id;
            assert_eq!(tables.skill_element(id), element, "{name}");
        }
        assert_eq!(tables.skill_element(-1), None);
    }

    #[tag(unit)]
    #[test]
    fn classes_of_the_game() {
        let class_only = |class_id| {
            SkillsAndClasses::game(GameKind::Warlock)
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
            SkillsAndClasses::game(GameKind::Warlock).class_def(7),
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
                to_hit_factor: 5,
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn the_to_hit_factor_of_each_class_of_the_game() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let factors: Vec<_> = (0..8)
                .filter_map(|class_id| SkillsAndClasses::game(kind).class_def(class_id))
                .map(|class| class.to_hit_factor)
                .collect();
            assert_eq!(factors, [5, -15, -10, 20, 20, 5, 15, 5], "{kind:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn each_kind_of_game_has_its_own_skills() {
        let expansion = SkillsAndClasses::game(GameKind::Expansion);
        let warlock = SkillsAndClasses::game(GameKind::Warlock);
        // Summon Tainted, a fire skill of the Warlock: the Expansion has no such skill
        let element = |tables: &SkillsAndClasses| tables.skill_element(376);
        assert_eq!(element(expansion), None);
        assert_eq!(element(warlock), Some(SkillElement::Fire));
        // the last skill of Reign of the Warlock
        assert!(expansion.skill(428).is_none());
        assert!(warlock.skill(428).is_some());
        // the classes of both have the same rates
        assert_eq!(expansion.class_def(0), warlock.class_def(0));
    }

    #[tag(unit)]
    #[test]
    fn a_row_without_an_identifier_is_an_unknown_skill() {
        // the Expansion keeps the rows of the Warlock's skills (373 to 426) without their
        // `*Id`: Summon Tainted (376) is unknown there, and Attack (0) stays Attack
        let expansion = SkillsAndClasses::game(GameKind::Expansion);
        assert!(expansion.skill(376).is_none());
        assert!(expansion.skill_named("Summon Tainted").is_none());
        assert_eq!(
            expansion.skill(0).map(|skill| skill.skill.as_str()),
            Some("Attack")
        );
        assert_eq!(
            expansion.skill_named("Attack").map(|skill| skill.id),
            Some(0)
        );
        assert!(expansion.class_skill_tree(7).is_empty());
    }
}
