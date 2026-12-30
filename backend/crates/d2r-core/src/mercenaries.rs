//! Mercenaries of the game (`hireling.txt`): kind, equivalent class, act, difficulty, names,
//! variant, level, experience and base attributes of each mercenary type of an expansion
//! character, and the identity of the mercenary of a character (its name from
//! `mercenaries.json`).

use std::collections::HashMap;

use d2r_save::character::Character;
use d2r_save::txt_table::TxtTable;

use crate::game_mode::GameKind;
use crate::language::Language;
use crate::per_kind::{PerKind, excel};
use crate::skills_and_classes::{CLASS_CODES, SkillsAndClasses};
use crate::statistics::Elements;
use crate::string_table::StringTable;
use crate::translations::text;

/// Table of each kind of game, parsed on first use.
static GAME_TABLE: PerKind<Mercenaries> = PerKind::new(
    || Mercenaries::parse(excel!("expansion", "hireling")),
    || Mercenaries::parse(excel!("reign-of-the-warlock", "hireling")),
);

/// Kind of a mercenary, from its monster class (`Class`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MercenaryKind {
    /// Rogue of act 1 (`271`).
    Rogue,
    /// Desert mercenary of act 2 (`338`).
    Desert,
    /// Iron wolf of act 3 (`359`).
    IronWolf,
    /// Barbarian of act 5, two-handed (`561`) or one-handed (`560`) sword.
    Barbarian,
}

/// A mercenary type of `hireling.txt`.
#[derive(Debug, PartialEq)]
pub struct MercenaryDef {
    /// Kind of the mercenary.
    pub kind: MercenaryKind,
    /// Identifier of its equivalent character class (`equivalentcharclass`, an index of the
    /// class codes, like `Character.class_id`), `None` if empty or unknown.
    pub class_id: Option<u8>,
    /// Act where it is hired (`Act`).
    pub act: u8,
    /// Difficulty where it is hired (`Difficulty`: 1 Normal, 2 Nightmare, 3 Hell).
    pub difficulty: u8,
    /// Key of the first of its names in the strings of the game (`NameFirst`).
    pub name_first: String,
    /// Key of the last of its names (`NameLast`).
    pub name_last: String,
    /// Name (`skill` of `skills.txt`) of the skill that sets its variant apart (`Skill2`),
    /// empty if none.
    pub variant_skill: String,
    /// Names of its skills (`Skill1` to `Skill6`), empty where it has none.
    pub skills: [String; SKILLS],
}

/// The number of skills that a row of `hireling.txt` can give.
pub(crate) const SKILLS: usize = 6;

impl MercenaryDef {
    /// Key of the name number `number` (`Character.mercenary_name`) in the strings of the
    /// game: the key of [`MercenaryDef::name_first`] whose number is raised by `number`, at
    /// most [`MercenaryDef::name_last`]; `None` past the last name.
    pub fn name_key(&self, number: u16) -> Option<String> {
        let (prefix, width, first) = numbered_key(&self.name_first)?;
        let (_, _, last) = numbered_key(&self.name_last)?;
        let key = first + u32::from(number);
        (key <= last).then(|| format!("{prefix}{key:0width$}"))
    }
}

/// The prefix of `key`, the number of digits that end it and their value; `None` if it does
/// not end with digits.
fn numbered_key(key: &str) -> Option<(&str, usize, u32)> {
    let (prefix, digits) = key.split_at(key.trim_end_matches(|c: char| c.is_ascii_digit()).len());
    Some((prefix, digits.len(), digits.parse().ok()?))
}

/// Mercenary types of an expansion character.
pub struct Mercenaries {
    /// Mercenary types by identifier (`Id`).
    by_id: HashMap<i32, MercenaryDef>,
    /// Level steps of each mercenary type (`Id`), in the order of the table.
    steps_by_id: HashMap<i32, Vec<LevelStep>>,
}

/// A row of a mercenary type in `hireling.txt`: from its level on, the experience factor of
/// the next level and the base strength and dexterity.
struct LevelStep {
    /// First level of the row (`Level`).
    level: u8,
    /// Experience factor (`Exp/Lvl`).
    experience_per_level: u64,
    /// Strength at the level of the row (`Str`).
    strength: u32,
    /// Strength gained per level, in eighths (`Str/Lvl`).
    strength_per_level: u32,
    /// Dexterity at the level of the row (`Dex`).
    dexterity: u32,
    /// Dexterity gained per level, in eighths (`Dex/Lvl`).
    dexterity_per_level: u32,
    /// Life at the level of the row (`HP`).
    life: u32,
    /// Life gained per level (`HP/Lvl`).
    life_per_level: u32,
    /// Defense at the level of the row (`Defense`) and gained per level (`Def/Lvl`).
    defense: (u32, u32),
    /// Attack rating at the level of the row (`AR`) and gained per level (`AR/Lvl`).
    attack_rating: (u32, u32),
    /// Resistances at the level of the row (`ResistFire`, `ResistCold`, `ResistLightning`,
    /// `ResistPoison`) and gained per level, in quarters (`ResistFire/Lvl`...).
    resistances: Elements<(u32, u32)>,
    /// Level of each skill at the level of the row (`Level1`...) and gained per level, in
    /// thirty-seconds (`LvlPerLvl1`...).
    skill_levels: [(u32, u32); SKILLS],
    /// Minimum and maximum damage at the level of the row (`Dmg-Min`, `Dmg-Max`) and their gain
    /// per level, in eighths (`Dmg/Lvl`).
    damage: (u32, u32, u32),
}

impl LevelStep {
    /// The row of `steps` that applies at `level`: the last one whose `Level` is at most
    /// `level`, otherwise the first one.
    fn at(steps: &[LevelStep], level: u8) -> &LevelStep {
        steps
            .iter()
            .rfind(|step| step.level <= level)
            .unwrap_or(&steps[0])
    }

    /// Experience needed to reach `level`: `Exp/Lvl × level² × (level + 1)`, `Exp/Lvl` read in
    /// the row of the level before; 0 up to level 1.
    fn experience_of(steps: &[LevelStep], level: u8) -> u64 {
        if level <= 1 {
            return 0;
        }
        let step = LevelStep::at(steps, level - 1);
        let level = u64::from(level);
        step.experience_per_level * level * level * (level + 1)
    }
}

impl Mercenaries {
    /// Table of the kind of game `kind`, parsed on first use.
    pub fn game(kind: GameKind) -> &'static Mercenaries {
        GAME_TABLE.get(kind)
    }

    /// Parses the text of `hireling.txt`: only the expansion rows (`Version` 100) of a known
    /// monster class are kept, the first row of an identifier winning (the table has one row
    /// per level step).
    pub fn parse(hireling: &str) -> Mercenaries {
        let table = TxtTable::parse(hireling);
        let mut by_id = HashMap::new();
        let mut steps_by_id: HashMap<i32, Vec<LevelStep>> = HashMap::new();
        for row in 0..table.size() {
            if table.get_int(row, "Version") != EXPANSION {
                continue;
            }
            let Some(kind) = kind(table.get(row, "Class")) else {
                continue;
            };
            let id = table.get_int(row, "Id");
            let code = table.get(row, "equivalentcharclass");
            by_id.entry(id).or_insert_with(|| MercenaryDef {
                kind,
                class_id: class_id(code),
                act: table.get_number(row, "Act"),
                difficulty: table.get_number(row, "Difficulty"),
                name_first: table.get(row, "NameFirst").to_owned(),
                name_last: table.get(row, "NameLast").to_owned(),
                variant_skill: table.get(row, "Skill2").to_owned(),
                skills: std::array::from_fn(|position| {
                    table.get(row, &format!("Skill{}", position + 1)).to_owned()
                }),
            });
            steps_by_id.entry(id).or_default().push(LevelStep {
                level: table.get_number(row, "Level"),
                experience_per_level: table.get_number(row, "Exp/Lvl"),
                strength: table.get_number(row, "Str"),
                strength_per_level: table.get_number(row, "Str/Lvl"),
                dexterity: table.get_number(row, "Dex"),
                dexterity_per_level: table.get_number(row, "Dex/Lvl"),
                life: table.get_number(row, "HP"),
                life_per_level: table.get_number(row, "HP/Lvl"),
                defense: (
                    table.get_number(row, "Defense"),
                    table.get_number(row, "Def/Lvl"),
                ),
                attack_rating: growing(&table, row, "AR"),
                resistances: Elements {
                    fire: growing(&table, row, "ResistFire"),
                    cold: growing(&table, row, "ResistCold"),
                    lightning: growing(&table, row, "ResistLightning"),
                    poison: growing(&table, row, "ResistPoison"),
                },
                skill_levels: std::array::from_fn(|position| {
                    let number = position + 1;
                    (
                        table.get_number(row, &format!("Level{number}")),
                        table.get_number(row, &format!("LvlPerLvl{number}")),
                    )
                }),
                damage: (
                    table.get_number(row, "Dmg-Min"),
                    table.get_number(row, "Dmg-Max"),
                    table.get_number(row, "Dmg/Lvl"),
                ),
            });
        }
        Mercenaries { by_id, steps_by_id }
    }

    /// Mercenary type `mercenary_type` (`Character.mercenary_type`), `None` if unknown.
    pub fn mercenary(&self, mercenary_type: u16) -> Option<&MercenaryDef> {
        self.by_id.get(&i32::from(mercenary_type))
    }

    /// Level of a mercenary of type `mercenary_type` (`Character.mercenary_type`) that has
    /// `experience` (`Character.mercenary_experience`), `None` if the type is unknown.
    ///
    /// As in the game, a mercenary of level `L` reaches `L + 1` with
    /// `Exp/Lvl × (L + 1)² × (L + 2)` experience, `Exp/Lvl` read in the row of level `L` (the
    /// last row whose `Level` is at most `L`, otherwise the first one); the level stops at
    /// [`MAX_LEVEL`].
    pub fn level(&self, mercenary_type: u16, experience: u32) -> Option<u8> {
        let steps = self.steps_by_id.get(&i32::from(mercenary_type))?;
        let experience = u64::from(experience);
        // the first level whose next level is out of reach: a bounded search, never endless
        let level = (1..MAX_LEVEL)
            .find(|&level| experience < LevelStep::experience_of(steps, level + 1))
            .unwrap_or(MAX_LEVEL);
        Some(level)
    }

    /// Experience a mercenary of type `mercenary_type` needs to reach `level`, 0 up to level 1;
    /// `None` if the type is unknown or above [`MAX_LEVEL`]. See [`Mercenaries::level`].
    pub fn level_experience(&self, mercenary_type: u16, level: u8) -> Option<u64> {
        let steps = self.steps_by_id.get(&i32::from(mercenary_type))?;
        (level <= MAX_LEVEL).then(|| LevelStep::experience_of(steps, level))
    }

    /// The mercenary of `character` named in `language` by the strings `strings` and the
    /// skills `skills`; `None` without a mercenary or if its type is unknown.
    pub fn identity(
        &self,
        character: &Character,
        strings: &StringTable,
        skills: &SkillsAndClasses,
        language: Language,
    ) -> Option<MercenaryIdentity> {
        let mercenary_type = character.mercenary_type?;
        let mercenary = self.mercenary(mercenary_type)?;
        let experience = character.mercenary_experience?;
        let level = self.level(mercenary_type, experience)?;
        let name = mercenary.name_key(character.mercenary_name?).map_or_else(
            || "?".to_owned(),
            |key| strings.get(&key, language).to_owned(),
        );
        let variant = skills
            .skill_named(&mercenary.variant_skill)
            .map_or("", |skill| strings.get(&skill.name_key, language))
            .to_owned();
        Some(MercenaryIdentity {
            name,
            kind: kind_name(mercenary.kind, strings, language).to_owned(),
            act: mercenary.act,
            difficulty: mercenary.difficulty,
            variant,
            variant_skill: mercenary.variant_skill.clone(),
            dead: character.mercenary_dead?,
            level,
            experience,
            level_experience: self.level_experience(mercenary_type, level)?,
            next_level_experience: self.level_experience(mercenary_type, level + 1),
        })
    }

    /// Base strength, dexterity, life, resistances, skill levels, defense, attack rating
    /// and damage of a mercenary of type `mercenary_type` (`Character.mercenary_type`) at `level`, without the
    /// bonuses of its items, `None` if the type is unknown.
    ///
    /// As in the game, the row of `level` (the last row whose `Level` is at most `level`,
    /// otherwise the first one) gives `Str` and `Dex` at its level, raised by `Str/Lvl` and
    /// `Dex/Lvl` eighths per level above it, rounded down; the life `HP`, raised by `HP/Lvl`
    /// per level; the resistances `ResistFire`... raised by `ResistFire/Lvl`... quarters per
    /// level, rounded down (the rows of the table follow from each other so: the desert
    /// mercenary has 86 at level 43, 18 + 8 × 34 / 4); the level of each of its
    /// skills `Level1`..., raised by `LvlPerLvl1`... thirty-seconds per level, rounded down
    /// (deduced from the game); the defense `Defense`, raised by `Def/Lvl` per level (the rows follow from
    /// each other so: the desert mercenary has 419 at level 43, 45 + 11 × 34); the
    /// attack rating `AR`, raised by `AR/Lvl` per level (the rows follow from each other so:
    /// the rogue has 406 at level 36, 10 + 12 × 33); its damage
    /// `Dmg-Min` and `Dmg-Max`, both raised by `Dmg/Lvl` eighths per level, rounded down (the
    /// rows of the table follow from each other so: the desert mercenary has 24–31 at level
    /// 43, 7–14 + 4 × 34 / 8); below its first row, a mercenary has the values of that row.
    pub fn attributes(&self, mercenary_type: u16, level: u8) -> Option<MercenaryAttributes> {
        let steps = self.steps_by_id.get(&i32::from(mercenary_type))?;
        let step = LevelStep::at(steps, level);
        let levels = u32::from(level.saturating_sub(step.level));
        Some(MercenaryAttributes {
            strength: step.strength + step.strength_per_level * levels / 8,
            dexterity: step.dexterity + step.dexterity_per_level * levels / 8,
            life: step.life + step.life_per_level * levels,
            resistances: step
                .resistances
                .map(|(resistance, per_level)| resistance + per_level * levels / 4),
            skill_levels: step
                .skill_levels
                .map(|(skill_level, per_level)| skill_level + per_level * levels / 32),
            defense: step.defense.0 + step.defense.1 * levels,
            attack_rating: step.attack_rating.0 + step.attack_rating.1 * levels,
            damage: {
                let (min, max, per_level) = step.damage;
                let gain = per_level * levels / 8;
                (min + gain, max + gain)
            },
        })
    }
}

/// The mercenary of a character as the game names it, in a language.
#[derive(Debug, PartialEq)]
pub struct MercenaryIdentity {
    /// Its name, `?` if its name number is past the names of its type.
    pub name: String,
    /// Its kind: Rogue Scout, Desert Mercenary, Iron Wolf or Barbarian.
    pub kind: String,
    /// Act where it is hired, 1 to 5.
    pub act: u8,
    /// Difficulty where it is hired: 1 Normal, 2 Nightmare, 3 Hell.
    pub difficulty: u8,
    /// Name of the skill that sets its variant apart (Fire Arrow, Holy Freeze, Fire Ball…),
    /// empty if its type has none.
    pub variant: String,
    /// Language-independent identifier of that skill: its `skill` in `skills.txt`, the
    /// `Skill2` of its row of `hireling.txt` (Holy Freeze, Fire Arrow, Stun…), empty if its
    /// type has none.
    pub variant_skill: String,
    /// It is dead.
    pub dead: bool,
    /// Its level.
    pub level: u8,
    /// Its experience.
    pub experience: u32,
    /// Experience that reaches its level.
    pub level_experience: u64,
    /// Experience that reaches its next level, `None` at the highest level.
    pub next_level_experience: Option<u64>,
}

/// Base strength, dexterity, life, resistances, skill levels, defense, attack rating and
/// damage of a mercenary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MercenaryAttributes {
    /// Base strength.
    pub strength: u32,
    /// Base dexterity.
    pub dexterity: u32,
    /// Base maximum life.
    pub life: u32,
    /// Base resistances, before the penalty of the difficulty.
    pub resistances: Elements<u32>,
    /// Base level of each of its skills ([`MercenaryDef::skills`]), 0 where it has none.
    pub skill_levels: [u32; SKILLS],
    /// Base defense.
    pub defense: u32,
    /// Base attack rating, without the dexterity.
    pub attack_rating: u32,
    /// Base minimum and maximum damage, without a weapon.
    pub damage: (u32, u32),
}

/// Highest level of a mercenary: the highest level of a character (99) minus one.
const MAX_LEVEL: u8 = 98;

/// `Version` of the rows of an expansion character, the only one with an equipable mercenary.
const EXPANSION: i32 = 100;

/// The value of the column `column` of the row `row` and its gain per level (`<column>/Lvl`).
fn growing(table: &TxtTable, row: usize, column: &str) -> (u32, u32) {
    (
        table.get_number(row, column),
        table.get_number(row, &format!("{column}/Lvl")),
    )
}

/// Kind of the monster class `class` (`Class`), `None` if unknown.
fn kind(class: &str) -> Option<MercenaryKind> {
    match class {
        "271" => Some(MercenaryKind::Rogue),
        "338" => Some(MercenaryKind::Desert),
        "359" => Some(MercenaryKind::IronWolf),
        "560" | "561" => Some(MercenaryKind::Barbarian),
        _ => None,
    }
}

/// Name of the kind `kind` in `language`: the string of the game when `strings` has it
/// (`DesertMerc`, `Barbarian` of `ui.json`), otherwise a text of the application (the game
/// names the rogue and the iron wolf in `monsters.json`, which [`StringTable::game`] does not
/// read).
fn kind_name(kind: MercenaryKind, strings: &StringTable, language: Language) -> &str {
    match kind {
        MercenaryKind::Rogue => text(language, "mercenary.kind.rogueScout"),
        MercenaryKind::Desert => strings.get("DesertMerc", language),
        MercenaryKind::IronWolf => text(language, "mercenary.kind.ironWolf"),
        MercenaryKind::Barbarian => strings.get("Barbarian", language),
    }
}

/// Identifier of the class of code `code` (an index of the class codes), `None` if unknown.
fn class_id(code: &str) -> Option<u8> {
    (0..)
        .zip(CLASS_CODES)
        .find(|&(_, class)| class == code)
        .map(|(index, _)| index)
}

#[cfg(test)]
mod tests {
    use d2r_save::character::Character;
    use d2r_test_tag::tag;

    use super::{Mercenaries, MercenaryAttributes, MercenaryDef, MercenaryIdentity, MercenaryKind};
    use crate::game_mode::GameKind;
    use crate::language::Language::{En, Fr};
    use crate::skills_and_classes::SkillsAndClasses;
    use crate::statistics::Elements;
    use crate::string_table::StringTable;

    /// Header of the identity tests.
    const IDENTITY_HEADER: &str = "Hireling\tVersion\tId\tClass\tAct\tDifficulty\tLevel\t\
                                   Exp/Lvl\tNameFirst\tNameLast\tSkill1\tSkill2\n";

    /// A rogue (0), a desert mercenary (34), an iron wolf (15) and a barbarian (24), of
    /// `Exp/Lvl` 100, whose names go from `n01` to `n03`.
    fn identities() -> Mercenaries {
        Mercenaries::parse(&format!(
            "{IDENTITY_HEADER}\
             Rogue Scout\t100\t0\t271\t1\t1\t1\t100\tn01\tn03\tInner Sight\tFire Arrow\n\
             Desert Mercenary\t100\t34\t338\t2\t3\t1\t100\tn01\tn03\tJab\tHoly Freeze\n\
             Eastern Sorceror\t100\t15\t359\t3\t1\t1\t100\tn01\tn03\tFire Bolt\tFire Ball\n\
             Barbarian\t100\t24\t561\t5\t2\t1\t100\tn01\tn03\tBash\t\n"
        ))
    }

    /// Strings of the identity tests: the names `n01` to `n03`, the kinds of the game and the
    /// skill names.
    fn identity_strings() -> StringTable {
        StringTable::parse(&[r#"[
            {"id":1,"Key":"n01","enUS":"Aliza","frFR":"Aliza FR"},
            {"id":2,"Key":"n02","enUS":"Bianca","frFR":"Bianca FR"},
            {"id":3,"Key":"n03","enUS":"Kyoko","frFR":"Kyoko FR"},
            {"id":4,"Key":"DesertMerc","enUS":"Desert Mercenary","frFR":"Mercenaire du désert"},
            {"id":5,"Key":"Barbarian","enUS":"Barbarian","frFR":"Barbare"},
            {"id":6,"Key":"skillname7","enUS":"Fire Arrow","frFR":"Flèche de Feu"},
            {"id":7,"Key":"skillname114","enUS":"Holy Freeze","frFR":"Immobilisation sacrée"}
        ]"#])
    }

    /// Skills of the identity tests (Fire Ball has no description: its name is its key).
    fn identity_skills() -> SkillsAndClasses {
        SkillsAndClasses::parse(
            "skill\t*Id\tcharclass\tskilldesc\n\
             Fire Arrow\t7\tama\tfire arrow\n\
             Holy Freeze\t114\tpal\tholy freeze\n\
             Fire Ball\t47\tsor\t\n",
            "skilldesc\tstr name\n\
             fire arrow\tskillname7\n\
             holy freeze\tskillname114\n",
            "",
        )
    }

    /// A character whose mercenary has type `mercenary_type`, name number `name`, experience
    /// `experience` and is dead or not.
    fn hiring(mercenary_type: u16, name: u16, experience: u32, dead: bool) -> Character {
        Character {
            has_mercenary: true,
            mercenary_type: Some(mercenary_type),
            mercenary_name: Some(name),
            mercenary_experience: Some(experience),
            mercenary_dead: Some(dead),
            ..Character::default()
        }
    }

    #[tag(unit)]
    #[test]
    fn the_identity_of_a_mercenary_in_the_language() {
        let identity = |character: &Character, language| {
            identities().identity(character, &identity_strings(), &identity_skills(), language)
        };
        // level 3: 100 × 3² × 4 = 3600; level 4: 100 × 4² × 5 = 8000
        let desert = hiring(34, 1, 5000, true);
        assert_eq!(
            identity(&desert, Fr),
            Some(MercenaryIdentity {
                name: "Bianca FR".to_owned(),
                kind: "Mercenaire du désert".to_owned(),
                act: 2,
                difficulty: 3,
                variant: "Immobilisation sacrée".to_owned(),
                variant_skill: "Holy Freeze".to_owned(),
                dead: true,
                level: 3,
                experience: 5000,
                level_experience: 3600,
                next_level_experience: Some(8000),
            })
        );
        assert_eq!(
            identity(&hiring(0, 2, 0, false), En),
            Some(MercenaryIdentity {
                name: "Kyoko".to_owned(),
                kind: "Rogue Scout".to_owned(),
                act: 1,
                difficulty: 1,
                variant: "Fire Arrow".to_owned(),
                variant_skill: "Fire Arrow".to_owned(),
                dead: false,
                level: 1,
                experience: 0,
                level_experience: 0,
                next_level_experience: Some(1200),
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn the_kinds_of_mercenaries_in_both_languages() {
        let kind = |mercenary_type, language| {
            identities()
                .identity(
                    &hiring(mercenary_type, 0, 0, false),
                    &identity_strings(),
                    &identity_skills(),
                    language,
                )
                .map(|identity| identity.kind)
        };
        let kinds: Vec<_> = [0, 34, 15, 24]
            .into_iter()
            .map(|mercenary_type| (kind(mercenary_type, En), kind(mercenary_type, Fr)))
            .collect();
        let both = |en: &str, fr: &str| (Some(en.to_owned()), Some(fr.to_owned()));
        assert_eq!(
            kinds,
            [
                both("Rogue Scout", "Éclaireuse rogue"),
                both("Desert Mercenary", "Mercenaire du désert"),
                both("Iron Wolf", "Loup de fer"),
                both("Barbarian", "Barbare"),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_variant_is_its_skill_named_and_identified_and_empty_without_one() {
        let variant = |mercenary_type| {
            identities()
                .identity(
                    &hiring(mercenary_type, 0, 0, false),
                    &identity_strings(),
                    &identity_skills(),
                    En,
                )
                .map(|identity| (identity.variant, identity.variant_skill))
        };
        let both = |name: &str, skill: &str| Some((name.to_owned(), skill.to_owned()));
        // Fire Ball has no description: its key, its name in the table, is not in the strings
        assert_eq!(variant(15), both("Fire Ball", "Fire Ball"));
        assert_eq!(variant(24), both("", ""));
    }

    #[tag(unit)]
    #[test]
    fn a_name_past_the_names_of_the_type_is_a_question_mark() {
        let name = identities()
            .identity(
                &hiring(0, 3, 0, false),
                &identity_strings(),
                &identity_skills(),
                En,
            )
            .map(|identity| identity.name);
        assert_eq!(name.as_deref(), Some("?"));
    }

    #[tag(unit)]
    #[test]
    fn at_the_highest_level_there_is_no_next_level() {
        let identity = identities()
            .identity(
                &hiring(0, 0, u32::MAX, false),
                &identity_strings(),
                &identity_skills(),
                En,
            )
            .unwrap();
        // 100 × 98² × 99
        assert_eq!(
            (
                identity.level,
                identity.level_experience,
                identity.next_level_experience
            ),
            (98, 95_079_600, None)
        );
    }

    #[tag(unit)]
    #[test]
    fn no_identity_without_a_mercenary_or_of_an_unknown_type() {
        let identity = |character: &Character| {
            identities().identity(character, &identity_strings(), &identity_skills(), En)
        };
        assert_eq!(identity(&Character::default()), None);
        assert_eq!(identity(&hiring(1, 0, 0, false)), None);
    }

    const HEADER: &str = "Hireling\tVersion\tId\tClass\tequivalentcharclass\n";

    fn parse(rows: &str) -> Mercenaries {
        Mercenaries::parse(&format!("{HEADER}{rows}"))
    }

    fn definition(kind: MercenaryKind, class_id: Option<u8>) -> MercenaryDef {
        MercenaryDef {
            kind,
            class_id,
            act: 0,
            difficulty: 0,
            name_first: String::new(),
            name_last: String::new(),
            variant_skill: String::new(),
            skills: Default::default(),
        }
    }

    /// The skills `first` and `second` alone.
    fn skills(first: &str, second: &str) -> [String; 6] {
        [first, second, "", "", "", ""].map(str::to_owned)
    }

    #[tag(unit)]
    #[test]
    fn the_act_the_difficulty_the_names_and_the_skills_come_from_the_first_row() {
        let mercenaries = Mercenaries::parse(
            "Hireling\tVersion\tId\tClass\tAct\tDifficulty\tNameFirst\tNameLast\t\
             Skill1\tSkill2\n\
             Desert Mercenary\t100\t34\t338\t2\t3\tmerca201\tmerca221\tJab\tHoly Freeze\n\
             Desert Mercenary\t100\t34\t338\t1\t1\tmerc01\tmerc41\tJab\tMight\n\
             Barbarian\t100\t24\t561\t5\t1\tMercX101\tMercX167\tBash\t\n",
        );
        assert_eq!(
            mercenaries.mercenary(34),
            Some(&MercenaryDef {
                act: 2,
                difficulty: 3,
                name_first: "merca201".to_owned(),
                name_last: "merca221".to_owned(),
                variant_skill: "Holy Freeze".to_owned(),
                skills: skills("Jab", "Holy Freeze"),
                ..definition(MercenaryKind::Desert, None)
            })
        );
        assert_eq!(
            mercenaries.mercenary(24),
            Some(&MercenaryDef {
                act: 5,
                difficulty: 1,
                name_first: "MercX101".to_owned(),
                name_last: "MercX167".to_owned(),
                skills: skills("Bash", ""),
                ..definition(MercenaryKind::Barbarian, None)
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn the_kind_comes_from_the_monster_class_and_the_class_from_its_code() {
        let mercenaries = parse(
            "Rogue Scout\t100\t0\t271\tama\n\
             Desert Mercenary\t100\t6\t338\t\n\
             Eastern Sorceror\t100\t15\t359\t\n\
             Barbarian\t100\t24\t561\tbar\n\
             Barbarian\t100\t36\t560\tbar\n",
        );
        assert_eq!(
            mercenaries.mercenary(0),
            Some(&definition(MercenaryKind::Rogue, Some(0)))
        );
        assert_eq!(
            mercenaries.mercenary(6),
            Some(&definition(MercenaryKind::Desert, None))
        );
        assert_eq!(
            mercenaries.mercenary(15),
            Some(&definition(MercenaryKind::IronWolf, None))
        );
        assert_eq!(
            mercenaries.mercenary(24),
            Some(&definition(MercenaryKind::Barbarian, Some(4)))
        );
        assert_eq!(
            mercenaries.mercenary(36),
            Some(&definition(MercenaryKind::Barbarian, Some(4)))
        );
        assert_eq!(mercenaries.mercenary(1), None);
    }

    /// A mercenary whose names go from `first` to `last`.
    fn named(first: &str, last: &str) -> MercenaryDef {
        MercenaryDef {
            name_first: first.to_owned(),
            name_last: last.to_owned(),
            ..definition(MercenaryKind::Rogue, None)
        }
    }

    #[tag(unit)]
    #[test]
    fn the_name_number_counts_from_the_first_name_up_to_the_last() {
        let desert = named("merca201", "merca221");
        assert_eq!(desert.name_key(0).as_deref(), Some("merca201"));
        assert_eq!(desert.name_key(1).as_deref(), Some("merca202"));
        assert_eq!(desert.name_key(20).as_deref(), Some("merca221"));
        assert_eq!(desert.name_key(21), None);
        assert_eq!(desert.name_key(u16::MAX), None);
        // the digits keep their width
        let rogue = named("merc01", "merc41");
        assert_eq!(rogue.name_key(8).as_deref(), Some("merc09"));
        assert_eq!(rogue.name_key(9).as_deref(), Some("merc10"));
        assert_eq!(rogue.name_key(40).as_deref(), Some("merc41"));
        assert_eq!(rogue.name_key(41), None);
        assert_eq!(
            named("MercX101", "MercX167").name_key(66).as_deref(),
            Some("MercX167")
        );
    }

    #[tag(unit)]
    #[test]
    fn names_without_a_number_give_no_key() {
        assert_eq!(named("", "").name_key(0), None);
        assert_eq!(named("merca", "merca221").name_key(0), None);
        assert_eq!(named("merca201", "mercz").name_key(0), None);
    }

    #[tag(unit)]
    #[test]
    fn the_first_expansion_row_of_an_id_wins() {
        let mercenaries = parse(
            "Rogue Scout\t100\t3\t271\tama\n\
             Barbarian\t100\t3\t561\tbar\n",
        );
        assert_eq!(
            mercenaries.mercenary(3),
            Some(&definition(MercenaryKind::Rogue, Some(0)))
        );
    }

    #[tag(unit)]
    #[test]
    fn classic_rows_are_ignored() {
        let mercenaries = parse(
            "Rogue Scout\t0\t3\t271\tama\n\
             Barbarian\t100\t3\t561\tbar\n\
             Desert Mercenary\t0\t7\t338\t\n",
        );
        assert_eq!(
            mercenaries.mercenary(3),
            Some(&definition(MercenaryKind::Barbarian, Some(4)))
        );
        assert_eq!(mercenaries.mercenary(7), None);
    }

    #[tag(unit)]
    #[test]
    fn a_row_of_an_unknown_monster_class_is_ignored() {
        let mercenaries = parse(
            "Unknown\t100\t5\t999\tama\n\
             Rogue Scout\t100\t5\t271\tama\n\
             Unknown\t100\t8\t270\t\n",
        );
        assert_eq!(
            mercenaries.mercenary(5),
            Some(&definition(MercenaryKind::Rogue, Some(0)))
        );
        assert_eq!(mercenaries.mercenary(8), None);
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_class_code_gives_no_class() {
        let mercenaries = parse("Rogue Scout\t100\t2\t271\txyz\n");
        assert_eq!(
            mercenaries.mercenary(2),
            Some(&definition(MercenaryKind::Rogue, None))
        );
    }

    /// Header of the level tests: the columns that make the level.
    const LEVEL_HEADER: &str = "Hireling\tVersion\tId\tClass\tLevel\tExp/Lvl\n";

    /// A rogue (`Id` 0) whose `Exp/Lvl` is 100 from level 3, 110 from level 36 and 120 from
    /// level 67, like the first rogue of the game.
    fn rogue() -> Mercenaries {
        Mercenaries::parse(&format!(
            "{LEVEL_HEADER}\
             Rogue Scout\t100\t0\t271\t3\t100\n\
             Rogue Scout\t100\t0\t271\t36\t110\n\
             Rogue Scout\t100\t0\t271\t67\t120\n"
        ))
    }

    #[tag(unit)]
    #[test]
    fn a_mercenary_without_experience_is_level_one() {
        assert_eq!(rogue().level(0, 0), Some(1));
    }

    #[tag(unit)]
    #[test]
    fn a_level_is_reached_exactly_at_its_experience() {
        // below the first row (level 3), the first row gives Exp/Lvl: 100 × 2² × 3
        let rogue = rogue();
        assert_eq!(rogue.level(0, 1199), Some(1));
        assert_eq!(rogue.level(0, 1200), Some(2));
        // level 5 needs 100 × 5² × 6
        assert_eq!(rogue.level(0, 14_999), Some(4));
        assert_eq!(rogue.level(0, 15_000), Some(5));
    }

    #[tag(unit)]
    #[test]
    fn the_row_of_the_current_level_gives_the_experience_of_the_next() {
        let rogue = rogue();
        // level 36 is reached at level 35, with the row of level 3: 100 × 36² × 37
        assert_eq!(rogue.level(0, 4_795_199), Some(35));
        assert_eq!(rogue.level(0, 4_795_200), Some(36));
        // level 37 is reached at level 36, with the row of level 36: 110 × 37² × 38
        // (100 × 37² × 38 = 5 202 200 is not enough)
        assert_eq!(rogue.level(0, 5_202_200), Some(36));
        assert_eq!(rogue.level(0, 5_722_419), Some(36));
        assert_eq!(rogue.level(0, 5_722_420), Some(37));
        // level 71 is reached at level 70, with the last row at or below it (level 67):
        // 120 × 71² × 72 (110 × 71² × 72 = 39 924 720 only reaches level 68, as level 69
        // needs 120 × 69² × 70 = 39 992 400)
        assert_eq!(rogue.level(0, 39_924_720), Some(68));
        assert_eq!(rogue.level(0, 43_554_239), Some(70));
        assert_eq!(rogue.level(0, 43_554_240), Some(71));
    }

    #[tag(unit)]
    #[test]
    fn the_level_of_a_mercenary_stops_at_98() {
        let rogue = rogue();
        // level 98 needs 120 × 98² × 99
        assert_eq!(rogue.level(0, 114_095_519), Some(97));
        assert_eq!(rogue.level(0, 114_095_520), Some(98));
        // 120 × 99² × 100 would give level 99
        assert_eq!(rogue.level(0, 117_612_000), Some(98));
        assert_eq!(rogue.level(0, u32::MAX), Some(98));
    }

    #[tag(unit)]
    #[test]
    fn the_experience_of_a_level_is_the_one_that_reaches_it() {
        let rogue = rogue();
        assert_eq!(rogue.level_experience(0, 0), Some(0));
        assert_eq!(rogue.level_experience(0, 1), Some(0));
        // 100 × 2² × 3, with the first row below it
        assert_eq!(rogue.level_experience(0, 2), Some(1200));
        // the row of the level before: 100 × 36² × 37, then 110 × 37² × 38
        assert_eq!(rogue.level_experience(0, 36), Some(4_795_200));
        assert_eq!(rogue.level_experience(0, 37), Some(5_722_420));
        // 120 × 98² × 99; no level above 98
        assert_eq!(rogue.level_experience(0, 98), Some(114_095_520));
        assert_eq!(rogue.level_experience(0, 99), None);
        assert_eq!(rogue.level_experience(1, 2), None);
    }

    #[tag(unit)]
    #[test]
    fn only_the_expansion_rows_of_a_known_type_give_a_level() {
        let mercenaries = Mercenaries::parse(&format!(
            "{LEVEL_HEADER}\
             Rogue Scout\t0\t3\t271\t1\t200\n\
             Rogue Scout\t100\t3\t271\t1\t100\n\
             Rogue Scout\t0\t7\t271\t1\t100\n\
             Unknown\t100\t8\t270\t1\t100\n"
        ));
        // the classic row (200) is ignored: level 2 needs 100 × 2² × 3
        assert_eq!(mercenaries.level(3, 1200), Some(2));
        assert_eq!(mercenaries.level(7, 1200), None);
        assert_eq!(mercenaries.level(8, 1200), None);
        assert_eq!(mercenaries.level(1, 1200), None);
    }

    /// Header of the attribute tests: the columns that make the strength and dexterity.
    const ATTRIBUTES_HEADER: &str =
        "Hireling\tVersion\tId\tClass\tLevel\tStr\tStr/Lvl\tDex\tDex/Lvl\n";

    /// A rogue (`Id` 0) whose strength and dexterity are 35 (+10/8 per level) and 45 (+16/8)
    /// from level 3, 77 (+10/8) and 111 (+16/8) from level 36, like the first rogue of the
    /// game.
    fn rogue_attributes() -> Mercenaries {
        Mercenaries::parse(&format!(
            "{ATTRIBUTES_HEADER}\
             Rogue Scout\t100\t0\t271\t3\t35\t10\t45\t16\n\
             Rogue Scout\t100\t0\t271\t36\t77\t10\t111\t16\n"
        ))
    }

    /// Base attributes of a mercenary.
    fn attributes(strength: u32, dexterity: u32) -> Option<MercenaryAttributes> {
        Some(MercenaryAttributes {
            strength,
            dexterity,
            ..MercenaryAttributes::default()
        })
    }

    /// Header of the life and resistance tests.
    const LIFE_HEADER: &str = "Hireling\tVersion\tId\tClass\tLevel\tHP\tHP/Lvl\t\
                               ResistFire\tResistFire/Lvl\tResistCold\tResistCold/Lvl\t\
                               ResistLightning\tResistLightning/Lvl\t\
                               ResistPoison\tResistPoison/Lvl\n";

    /// Life and resistances of a mercenary of type 0 at `level`, from a row of level 3 (life
    /// 45 + 9 per level; resistances 10, 20, 30, 40, + 8, 7, 6, 5 quarters per level) and a
    /// row of level 36 (life 342 + 18 per level; resistances 66, 67, 68, 69, + 4 quarters).
    fn life_and_resistances(level: u8) -> Option<(u32, Elements<u32>)> {
        Mercenaries::parse(&format!(
            "{LIFE_HEADER}\
             Rogue Scout\t100\t0\t271\t3\t45\t9\t10\t8\t20\t7\t30\t6\t40\t5\n\
             Rogue Scout\t100\t0\t271\t36\t342\t18\t66\t4\t67\t4\t68\t4\t69\t4\n"
        ))
        .attributes(0, level)
        .map(|base| (base.life, base.resistances))
    }

    /// Resistances fire, cold, lightning and poison.
    fn elements(fire: u32, cold: u32, lightning: u32, poison: u32) -> Elements<u32> {
        Elements {
            fire,
            cold,
            lightning,
            poison,
        }
    }

    #[tag(unit)]
    #[test]
    fn the_life_grows_by_points_and_the_resistances_by_quarters_from_the_row() {
        // the level of the row gives its values
        assert_eq!(
            life_and_resistances(3),
            Some((45, elements(10, 20, 30, 40)))
        );
        // 45 + 9 × 5; 10 + 8 × 5 / 4 = 20, 20 + 7 × 5 / 4 = 28.75, 30 + 6 × 5 / 4 = 37.5,
        // 40 + 5 × 5 / 4 = 46.25, rounded down
        assert_eq!(
            life_and_resistances(8),
            Some((90, elements(20, 28, 37, 46)))
        );
        // the last row at or below the level: 342 + 18 × 10, 66 + 4 × 10 / 4
        assert_eq!(
            life_and_resistances(46),
            Some((522, elements(76, 77, 78, 79)))
        );
        // below the first row, the values of that row
        assert_eq!(
            life_and_resistances(1),
            Some((45, elements(10, 20, 30, 40)))
        );
    }

    /// Defense of a mercenary of type 0 at `level`, from a row of level 9 (defense 45 + 11 per
    /// level) and a row of level 43 (419 + 19 per level), like the first desert mercenary of
    /// the game.
    fn defense(level: u8) -> Option<u32> {
        Mercenaries::parse(
            "Hireling\tVersion\tId\tClass\tLevel\tDefense\tDef/Lvl\n\
             Desert Mercenary\t100\t0\t338\t9\t45\t11\n\
             Desert Mercenary\t100\t0\t338\t43\t419\t19\n",
        )
        .attributes(0, level)
        .map(|base| base.defense)
    }

    #[tag(unit)]
    #[test]
    fn the_defense_grows_by_points_from_its_row() {
        // the level of the row gives its value
        assert_eq!(defense(9), Some(45));
        // 45 + 11 × 5
        assert_eq!(defense(14), Some(100));
        // the last row at or below the level: 419 + 19 × 10
        assert_eq!(defense(53), Some(609));
        // below the first row, the value of that row
        assert_eq!(defense(1), Some(45));
    }

    /// Attack rating of a mercenary of type 0 at `level`, from a row of level 3 (10 + 12 per
    /// level) and a row of level 36 (406 + 24 per level), like the first rogue of the game.
    fn attack_rating(level: u8) -> Option<u32> {
        Mercenaries::parse(
            "Hireling\tVersion\tId\tClass\tLevel\tAR\tAR/Lvl\n\
             Rogue Scout\t100\t0\t271\t3\t10\t12\n\
             Rogue Scout\t100\t0\t271\t36\t406\t24\n",
        )
        .attributes(0, level)
        .map(|base| base.attack_rating)
    }

    #[tag(unit)]
    #[test]
    fn the_attack_rating_grows_by_points_from_its_row() {
        // the level of the row gives its value
        assert_eq!(attack_rating(3), Some(10));
        // 10 + 12 × 32, one row before 406
        assert_eq!(attack_rating(35), Some(394));
        // the last row at or below the level: 406 + 24 × 10
        assert_eq!(attack_rating(46), Some(646));
        // below the first row, the value of that row
        assert_eq!(attack_rating(1), Some(10));
    }

    #[tag(unit)]
    #[test]
    fn the_attributes_of_a_mercenary_grow_by_eighths_from_its_row() {
        let rogue = rogue_attributes();
        // the level of the row gives its values
        assert_eq!(rogue.attributes(0, 3), attributes(35, 45));
        // 35 + 10 × 4 / 8 = 40, 45 + 16 × 4 / 8 = 53
        assert_eq!(rogue.attributes(0, 7), attributes(40, 53));
        // the eighths are rounded down: 35 + 10 × 3 / 8 = 38.75
        assert_eq!(rogue.attributes(0, 6), attributes(38, 51));
        // the last row at or below the level: 77 + 10 × 10 / 8 = 89.5
        assert_eq!(rogue.attributes(0, 46), attributes(89, 131));
    }

    /// Base damage of a mercenary of type 0 at `level`, from a row of level 3 (1–3, + 2/8 per
    /// level) and a row of level 36 (9–11, + 4/8 per level), like the first rogue of the game.
    fn damage(level: u8) -> Option<(u32, u32)> {
        Mercenaries::parse(
            "Hireling\tVersion\tId\tClass\tLevel\tDmg-Min\tDmg-Max\tDmg/Lvl\n\
             Rogue Scout\t100\t0\t271\t3\t1\t3\t2\n\
             Rogue Scout\t100\t0\t271\t36\t9\t11\t4\n",
        )
        .attributes(0, level)
        .map(|base| base.damage)
    }

    #[tag(unit)]
    #[test]
    fn the_damage_grows_by_eighths_from_the_row() {
        // the level of the row gives its values
        assert_eq!(damage(3), Some((1, 3)));
        // 1 + 2 × 7 / 8 = 2.75, 3 + 2 × 7 / 8 = 4.75, rounded down
        assert_eq!(damage(10), Some((2, 4)));
        // the last row at or below the level: 9 + 4 × 10 / 8 = 14, 11 + 5
        assert_eq!(damage(46), Some((14, 16)));
    }

    /// Base level of the variant skill of a mercenary of the game of type `mercenary_type` at
    /// `level`.
    fn variant_skill_level(mercenary_type: u16, level: u8) -> Option<u32> {
        Mercenaries::game(GameKind::Warlock)
            .attributes(mercenary_type, level)
            .map(|base| base.skill_levels[1])
    }

    #[tag(unit)]
    #[test]
    fn the_variant_skill_level_grows_by_thirty_seconds_from_its_row() {
        // Might (type 11): 7 + 8/32 per level from level 43, 15 + 8/32 from level 75
        assert_eq!(variant_skill_level(11, 43), Some(7));
        // 7 + 7 × 8 / 32 = 8.75, rounded down
        assert_eq!(variant_skill_level(11, 50), Some(8));
        // the last row at or below the level: 15 + 19 × 8 / 32 = 19.75 (Lydia's, level 94)
        assert_eq!(variant_skill_level(11, 94), Some(19));
        // below its first row, the level of that row
        assert_eq!(variant_skill_level(11, 30), Some(7));
        // Holy Freeze in Hell (type 34, Eikar's): 16, without gain per level
        assert_eq!(variant_skill_level(34, 94), Some(16));
        // Fire Arrow (type 0): 12 + 10/32 per level from level 36: 12 + 30 × 10 / 32 = 21.4
        assert_eq!(variant_skill_level(0, 66), Some(21));
    }

    #[tag(unit)]
    #[test]
    fn below_its_first_row_a_mercenary_has_the_values_of_that_row() {
        assert_eq!(rogue_attributes().attributes(0, 1), attributes(35, 45));
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_mercenary_has_no_attributes() {
        assert_eq!(rogue_attributes().attributes(1, 10), None);
    }

    /// Base attributes of the act 2 mercenaries of the reference characters, level 94: from
    /// the row of level 75 of their type, Eikar's (34, Hell: strength 173 + 14 × 19 / 8,
    /// dexterity 139 + 12 × 19 / 8, life 1430 + 40 × 19, resistances 142 + 4 × 19 / 4) and
    /// Lydia's (11, Nightmare: same row); Jab 23, their auras, Holy Freeze 16 and
    /// Might 15 + 19 × 8 / 32; their defense 1027 + 28 × 19; their attack rating 1196 + 36 × 19.
    #[tag(unit)]
    #[test]
    fn attributes_of_the_mercenaries_of_the_game() {
        let game = Mercenaries::game(GameKind::Warlock);
        let expected = |jab, aura| {
            Some(MercenaryAttributes {
                strength: 206,
                dexterity: 167,
                life: 2190,
                resistances: elements(161, 161, 161, 161),
                skill_levels: [jab, aura, 0, 0, 0, 0],
                defense: 1559,
                attack_rating: 1880,
                damage: (67, 74),
            })
        };
        assert_eq!(game.attributes(34, 94), expected(23, 16));
        assert_eq!(game.attributes(11, 94), expected(23, 19));
    }

    /// Levels of the act 2 mercenaries of the reference characters, from their type and
    /// experience (`backend/testdata/saves/`): Eikar's (34, Exp/Lvl 130 from level 75) and
    /// Lydia's (11, Exp/Lvl 120 from level 43, 120 from level 75).
    #[tag(unit)]
    #[test]
    fn levels_of_the_mercenaries_of_the_game() {
        let game = Mercenaries::game(GameKind::Warlock);
        assert_eq!(game.level(34, 110_609_912), Some(94));
        assert_eq!(game.level(11, 100_734_770), Some(94));
        // first rogue of the game: 100, then 110 from level 36
        assert_eq!(game.level(0, 5_722_419), Some(36));
        assert_eq!(game.level(0, 5_722_420), Some(37));
        assert_eq!(game.level(39, u32::MAX), None);
    }

    /// Mercenary types of the game (3.4.95032): Eikar (34) is a desert mercenary of act 2 in
    /// Hell, Lydia (11) one of act 2 in Nightmare.
    #[tag(unit)]
    #[test]
    fn mercenaries_of_the_game() {
        use MercenaryKind::{Barbarian, Desert, IronWolf, Rogue};
        let game = Mercenaries::game(GameKind::Warlock);
        let all: Vec<_> = (0..=39)
            .map(|id| {
                game.mercenary(id)
                    .map(|mercenary| (mercenary.kind, mercenary.class_id))
            })
            .collect();
        let rogue = Some((Rogue, Some(0)));
        let desert = Some((Desert, None));
        let iron_wolf = Some((IronWolf, None));
        let barbarian = Some((Barbarian, Some(4)));
        let mut expected = vec![rogue; 6];
        expected.extend([desert; 9]);
        expected.extend([iron_wolf; 9]);
        expected.extend([barbarian; 6]);
        expected.extend([desert; 6]);
        expected.extend([barbarian; 3]);
        expected.push(None);
        assert_eq!(all, expected);
        assert_eq!(
            game.mercenary(34).map(|mercenary| mercenary.kind),
            Some(Desert)
        );
        assert_eq!(
            game.mercenary(11).map(|mercenary| mercenary.kind),
            Some(Desert)
        );
    }

    #[tag(unit)]
    #[test]
    fn each_kind_of_game_has_its_own_mercenaries() {
        let attributes = |kind| Mercenaries::game(kind).attributes(1, 50);
        assert!(attributes(GameKind::Warlock).is_some());
        assert_eq!(
            attributes(GameKind::Expansion),
            attributes(GameKind::Warlock)
        );
    }
}
