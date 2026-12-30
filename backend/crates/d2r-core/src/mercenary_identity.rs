//! Identity of the mercenary of a character, in a language: its name (from `mercenaries.json`),
//! its kind, where it is hired, its variant, its level and its experience.

use d2r_game_data::language::Language;
use d2r_game_data::mercenaries::{Mercenaries, MercenaryKind};
use d2r_game_data::skills_and_classes::SkillsAndClasses;
use d2r_game_data::string_table::StringTable;
use d2r_save::character::Character;

use crate::translations::text;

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

/// The mercenary of `character`, its type read in `mercenaries`, named in `language` by the
/// strings `strings` and the skills `skills`; `None` without a mercenary or if its type is
/// unknown.
pub fn identity(
    mercenaries: &Mercenaries,
    character: &Character,
    strings: &StringTable,
    skills: &SkillsAndClasses,
    language: Language,
) -> Option<MercenaryIdentity> {
    let mercenary_type = character.mercenary_type?;
    let mercenary = mercenaries.mercenary(mercenary_type)?;
    let experience = character.mercenary_experience?;
    let level = mercenaries.level(mercenary_type, experience)?;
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
        level_experience: mercenaries.level_experience(mercenary_type, level)?,
        next_level_experience: mercenaries.level_experience(mercenary_type, level + 1),
    })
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

#[cfg(test)]
mod tests {
    use d2r_game_data::language::Language::{En, Fr};
    use d2r_game_data::mercenaries::Mercenaries;
    use d2r_game_data::skills_and_classes::SkillsAndClasses;
    use d2r_game_data::string_table::StringTable;
    use d2r_save::character::Character;
    use d2r_test_tag::tag;

    use super::{MercenaryIdentity, identity};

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
            identity(
                &identities(),
                character,
                &identity_strings(),
                &identity_skills(),
                language,
            )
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
            identity(
                &identities(),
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
            identity(
                &identities(),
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
        let name = identity(
            &identities(),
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
        let identity = identity(
            &identities(),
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
            identity(
                &identities(),
                character,
                &identity_strings(),
                &identity_skills(),
                En,
            )
        };
        assert_eq!(identity(&Character::default()), None);
        assert_eq!(identity(&hiring(1, 0, 0, false)), None);
    }
}
