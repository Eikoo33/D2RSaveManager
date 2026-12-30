//! The skills of a mercenary (`Skill1` to `Skill6` of `hireling.txt`), at their levels with the
//! items it wears.

use d2r_game_data::game_kind::GameKind;
use d2r_game_data::mercenaries::{Mercenaries, SKILLS};
use d2r_game_data::skills_and_classes::SkillsAndClasses;
use d2r_save::character::Character;

use super::skills::CharacterSkill;
use super::{SkillLevel, Source, detail};
use crate::placement::attributes::{mercenary_level, mercenary_skill_bonuses};

/// The skills of the mercenary of `character`, in the order of `hireling.txt`; none without a
/// mercenary, or when its type or its experience is unknown.
pub fn mercenary_skills(kind: GameKind, character: &Character) -> Vec<CharacterSkill> {
    let skills = SkillsAndClasses::game(kind);
    (0..SKILLS)
        .filter_map(|position| mercenary_skill_at(kind, skills, character, position))
        .collect()
}

/// The skill of the mercenary of `character` at `position` in its row of `hireling.txt`, named in
/// `skills`, at its level with the items it wears. `None` without a mercenary, when its type or its
/// experience is unknown, or when it has no skill there.
pub(super) fn mercenary_skill_at(
    kind: GameKind,
    skills: &SkillsAndClasses,
    character: &Character,
    position: usize,
) -> Option<CharacterSkill> {
    let mercenary = mercenary_level(kind, character)?;
    let (mercenary_type, level) = mercenary;
    let mercenaries = Mercenaries::game(kind);
    let named = &mercenaries.mercenary(mercenary_type)?.skills[position];
    let skill_id = skills.skill_named(named)?.id;
    let attributes = mercenaries.attributes(mercenary_type, level)?;
    let base = i64::from(attributes.skill_levels[position]);
    let bonuses = mercenary_skill_bonuses(kind, character, mercenary, skill_id);
    let bonuses = bonuses.into_iter();
    let lines: Vec<(Source, i64)> = std::iter::once((Source::Base, base))
        .chain(bonuses.map(|(source, value)| (Source::from(source), value)))
        .collect();
    Some(CharacterSkill {
        skill_id,
        level: SkillLevel {
            base,
            with_items: lines.iter().map(|(_, value)| value).sum(),
            detail: detail(lines),
        },
    })
}

/// The skills of a mercenary whose values the sheet shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShownMercenarySkills {
    /// The attack skill (`*Id` of `skills.txt`).
    pub attack: i32,
    /// The attack skill without a choice of the user.
    pub default_attack: i32,
    /// Its aura, always active; `None` without one.
    pub aura: Option<i32>,
}

impl ShownMercenarySkills {
    /// The skills shown for the mercenary of `character`, the attack skill being the one `asked`
    /// by a user. Without a choice, or with a skill that it does not have or that is an aura, it is
    /// the first one of its row that deals damage, whatever its weapon and its items, otherwise
    /// its first skill. The save tells no choice for a mercenary.
    ///
    /// `None` without a mercenary, or when its type or its experience is unknown.
    pub fn of(
        kind: GameKind,
        character: &Character,
        asked: Option<i32>,
    ) -> Option<ShownMercenarySkills> {
        let skills = SkillsAndClasses::game(kind);
        let is_aura = |skill_id: &i32| {
            let effects = skills.skill_effects(*skill_id);
            effects.is_some_and(|effects| effects.aura)
        };
        let known = mercenary_skills(kind, character);
        let known = known.iter().map(|skill| skill.skill_id);
        let (auras, attacks): (Vec<i32>, Vec<i32>) = known.partition(is_aura);
        let default_attack = default_attack(skills, &attacks)?;
        Some(ShownMercenarySkills {
            attack: asked
                .filter(|skill_id| attacks.contains(skill_id))
                .unwrap_or(default_attack),
            default_attack,
            aura: auras.first().copied(),
        })
    }
}

/// The default one among the skills `attacks` of a mercenary, in the order of its row: the first
/// that deals damage (`descdam` of `skilldesc.txt` is filled), otherwise the first.
fn default_attack(skills: &SkillsAndClasses, attacks: &[i32]) -> Option<i32> {
    let deals_damage = |skill_id: &&i32| {
        let screen = skills.skill_screen(**skill_id);
        screen.is_some_and(|screen| screen.damage.is_some())
    };
    let first = attacks.iter().find(deals_damage);
    first.or(attacks.first()).copied()
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::mercenaries::Mercenaries;
    use d2r_game_data::skills_and_classes::SkillsAndClasses;
    use d2r_save::character::Character;
    use d2r_save::item::{Item, Mode};
    use d2r_test_tag::tag;

    use super::{ShownMercenarySkills, default_attack, mercenary_skills};
    use crate::statistics::{Contribution, Source};

    /// `item_allskills` and `item_nonclassskill` (`itemstatcost.txt`).
    const ALL_SKILLS: i32 = 127;
    const ANY_CLASS_SKILL: i32 = 97;
    /// Skills of `skills.txt`.
    const JAB: i32 = 10;
    const INNER_SIGHT: i32 = 8;
    const FIRE_ARROW: i32 = 7;
    const EXPLODING_ARROW: i32 = 16;
    const HOLY_FREEZE: i32 = 114;
    const BASH: i32 = 126;
    const FRENZY: i32 = 147;
    const IRON_SKIN: i32 = 145;
    const FIRE_BOLT: i32 = 36;
    /// `passive_fire_mastery` (`itemstatcost.txt`).
    const FIRE_SKILL_DAMAGE: i32 = 329;
    /// A fire mercenary of act 3 (`Id` of `hireling.txt`).
    const FIRE_WOLF: u16 = 15;

    /// A character whose mercenary of type `mercenary_type` has the level `level` and wears a cap
    /// with `stats`: identifier, parameter and value.
    fn hiring(mercenary_type: u16, level: u8, stats: &[(i32, i32, i32)]) -> Character {
        let mercenaries = Mercenaries::game(GameKind::Warlock);
        let experience = mercenaries.level_experience(mercenary_type, level);
        let stats = stats
            .iter()
            .map(|&(id, layer, value)| ItemStat { id, layer, value });
        Character {
            has_mercenary: true,
            mercenary_type: Some(mercenary_type),
            mercenary_experience: experience.and_then(|points| u32::try_from(points).ok()),
            merc_items: vec![Item {
                code: "cap".to_owned(),
                mode: Mode::Equipped,
                body_location: 1,
                stats: stats.collect(),
                ..Item::new(0)
            }],
            ..Character::default()
        }
    }

    /// The names of the skills of the mercenary of `character`, their base levels and their levels
    /// with the items.
    fn levels(character: &Character) -> Vec<(&'static str, i64, i64)> {
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        mercenary_skills(GameKind::Warlock, character)
            .iter()
            .map(|skill| {
                let name = &skills.skill(skill.skill_id).expect("a skill").skill;
                (name.as_str(), skill.level.base, skill.level.with_items)
            })
            .collect()
    }

    /// Each skill has its own level and its own gain per level in `hireling.txt`.
    #[tag(unit)]
    #[test]
    fn a_mercenary_has_the_skills_of_its_row_at_its_level() {
        // Holy Freeze of Nightmare: 13 + 7 × 10 / 32 and 6 + 7 × 10 / 32 from level 43
        assert_eq!(
            levels(&hiring(10, 50, &[])),
            [("Jab", 15, 15), ("Holy Freeze", 8, 8)]
        );
        // fire rogue: 12, 12 and 7 at level 36, + 30 × 10 / 32 twice and + 30 × 5 / 32
        assert_eq!(
            levels(&hiring(0, 66, &[])),
            [
                ("Inner Sight", 21, 21),
                ("Fire Arrow", 21, 21),
                ("Exploding Arrow", 11, 11)
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_items_raise_every_skill_or_the_one_that_they_name() {
        let stats = [(ALL_SKILLS, 0, 2), (ANY_CLASS_SKILL, JAB, 3)];
        let character = hiring(34, 80, &stats);
        assert_eq!(
            levels(&character),
            [("Jab", 23, 28), ("Holy Freeze", 16, 18)]
        );
        let jab = &mercenary_skills(GameKind::Warlock, &character)[0];
        let part = |source, value| Contribution { source, value };
        assert_eq!(
            jab.level.detail,
            [part(Source::Base, 23), part(Source::Item { index: 0 }, 5)]
        );
    }

    #[tag(unit)]
    #[test]
    fn without_a_known_mercenary_there_is_no_skill() {
        assert_eq!(levels(&Character::default()), []);
        assert_eq!(levels(&hiring(39, 80, &[])), []);
    }

    /// Two or three skills for each type, that `skills.txt` has in both kinds of game.
    #[tag(unit)]
    #[test]
    fn every_skill_of_the_table_is_a_skill_of_the_game() {
        for kind in [GameKind::Warlock, GameKind::Expansion] {
            for mercenary_type in 0..39 {
                let named = Mercenaries::game(kind)
                    .mercenary(mercenary_type)
                    .expect("a type of the game");
                let named = named.skills.iter().filter(|name| !name.is_empty()).count();
                let skills = mercenary_skills(kind, &hiring(mercenary_type, 90, &[]));
                assert_eq!(skills.len(), named, "{mercenary_type}");
                assert!((2..=3).contains(&named), "{mercenary_type}");
            }
        }
    }

    /// The attack skill, the default one and the aura of the mercenary of `character`, `asked` by a
    /// user.
    fn shown(character: &Character, asked: Option<i32>) -> Option<(i32, i32, Option<i32>)> {
        ShownMercenarySkills::of(GameKind::Warlock, character, asked)
            .map(|shown| (shown.attack, shown.default_attack, shown.aura))
    }

    /// The mercenary of [`hiring`] that also holds the weapons `codes`, the right hand first.
    fn armed(mercenary_type: u16, codes: &[&str]) -> Character {
        let mut character = hiring(mercenary_type, 90, &[]);
        let weapons = codes.iter().zip(4..).map(|(code, slot)| Item {
            code: (*code).to_owned(),
            mode: Mode::Equipped,
            body_location: slot,
            ..Item::new(0)
        });
        character.merc_items.extend(weapons);
        character
    }

    /// Inner Sight, the first skill of a rogue, deals no damage.
    #[tag(unit)]
    #[test]
    fn the_first_skill_that_deals_damage_is_the_default_one() {
        assert_eq!(
            shown(&hiring(34, 90, &[]), None),
            Some((JAB, JAB, Some(HOLY_FREEZE)))
        );
        assert_eq!(
            shown(&armed(4, &["sbw"]), None),
            Some((FIRE_ARROW, FIRE_ARROW, None))
        );
        assert_eq!(shown(&armed(28, &["7gd"]), None), Some((BASH, BASH, None)));
    }

    /// The skill deals damage even when its values are not shown.
    #[tag(unit)]
    #[test]
    fn neither_the_weapon_nor_the_items_change_the_default_skill() {
        // no bow
        assert_eq!(
            shown(&hiring(4, 90, &[]), None),
            Some((FIRE_ARROW, FIRE_ARROW, None))
        );
        // one sword
        assert_eq!(
            shown(&armed(38, &["7ls"]), None),
            Some((FRENZY, FRENZY, None))
        );
        // a percent of the fire on the items leaves Fire Bolt without a damage
        let fire_wolf = hiring(FIRE_WOLF, 90, &[(FIRE_SKILL_DAMAGE, 0, 10)]);
        assert_eq!(shown(&fire_wolf, None), Some((FIRE_BOLT, FIRE_BOLT, None)));
    }

    /// No mercenary of the game is in this case.
    #[tag(unit)]
    #[test]
    fn without_a_skill_that_deals_damage_the_first_one_is_the_default_one() {
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        assert_eq!(
            default_attack(skills, &[IRON_SKIN, INNER_SIGHT]),
            Some(IRON_SKIN)
        );
        assert_eq!(default_attack(skills, &[]), None);
    }

    #[tag(unit)]
    #[test]
    fn a_user_chooses_among_the_attack_skills_of_the_mercenary() {
        let rogue = armed(4, &["sbw"]);
        let attack =
            |asked| shown(&rogue, Some(asked)).map(|(attack, default, _)| (attack, default));
        assert_eq!(attack(EXPLODING_ARROW), Some((EXPLODING_ARROW, FIRE_ARROW)));
        // a skill without a value can be chosen
        assert_eq!(attack(INNER_SIGHT), Some((INNER_SIGHT, FIRE_ARROW)));
        assert_eq!(attack(JAB), Some((FIRE_ARROW, FIRE_ARROW)));
        // Attack is not a skill of the mercenary
        assert_eq!(attack(0), Some((FIRE_ARROW, FIRE_ARROW)));
        assert_eq!(
            shown(&armed(38, &[]), Some(IRON_SKIN)),
            Some((IRON_SKIN, FRENZY, None))
        );
        // the aura is always active: it is not an attack
        assert_eq!(
            shown(&hiring(34, 90, &[]), Some(HOLY_FREEZE)),
            Some((JAB, JAB, Some(HOLY_FREEZE)))
        );
        assert_eq!(shown(&Character::default(), Some(JAB)), None);
    }

    /// Only the mercenaries of act 2 have an aura, their second skill.
    #[tag(unit)]
    #[test]
    fn only_a_desert_mercenary_has_an_aura() {
        let mercenaries = Mercenaries::game(GameKind::Warlock);
        for mercenary_type in 0..39 {
            let character = hiring(mercenary_type, 90, &[]);
            let act = mercenaries.mercenary(mercenary_type).map(|def| def.act);
            let second = mercenary_skills(GameKind::Warlock, &character)[1].skill_id;
            let (_, _, aura) = shown(&character, None).expect("its skills");
            assert_eq!(aura, (act == Some(2)).then_some(second), "{mercenary_type}");
        }
    }
}
