//! What the skills of a character and the auras switched on give to its values: the same bonuses
//! for the sheet, for each of two weapons and for a selected skill.

use d2r_save::character::Character;

use super::Source;
use super::auras::{
    AuraChoice, aura_bonuses, available_auras, available_mercenary_auras, permanent_bonuses,
};
use super::damage::Weapon;
use super::mercenary_skills::mercenary_skills;
use super::passives::{passive_bonuses, weapon_mastery};
use super::skills::{CharacterSkills, character_skills};
use crate::codec_tables::CodecTables;
use crate::game_mode::GameKind;
use crate::missiles::Missiles;
use crate::placement::attributes::{StatTotals, WeaponSet};
use crate::skills_and_classes::SkillsAndClasses;

/// The bonuses of the skills of a character with its items of a weapon set.
pub(super) struct SkillBonuses {
    pub(super) tables: &'static CodecTables,
    pub(super) skills: &'static SkillsAndClasses,
    pub(super) missiles: &'static Missiles,
    /// The levels of its skills.
    pub(super) levels: CharacterSkills,
    /// What its passive skills that ask for no weapon give, then its auras that are not active.
    passives: Vec<(Source, StatTotals)>,
    /// What the auras switched on give.
    auras: Vec<(Source, StatTotals)>,
    /// Whether they are those of a mercenary.
    pub(super) of_a_mercenary: bool,
}

/// The bonuses that count when a character hits with a weapon.
pub(super) struct HitBonuses {
    /// Those of the attack rating.
    pub(super) attack_rating: Vec<(Source, StatTotals)>,
    /// Those of the damages.
    pub(super) damage: Vec<(Source, StatTotals)>,
}

impl SkillBonuses {
    /// The bonuses of the skills of `character` with its items of `weapon_set`, the auras of
    /// `choice` switched on.
    pub(super) fn of(
        kind: GameKind,
        character: &Character,
        weapon_set: WeaponSet,
        choice: &AuraChoice,
    ) -> SkillBonuses {
        let tables = CodecTables::game(kind);
        let skills = SkillsAndClasses::game(kind);
        let levels = character_skills(kind, skills, character, weapon_set);
        let available = available_auras(kind, character, weapon_set);
        let auras = aura_bonuses(&available, choice, weapon_set);
        let mut passives = passive_bonuses(tables, skills, &levels);
        passives.extend(permanent_bonuses(tables, skills, &levels, &auras));
        SkillBonuses {
            tables,
            skills,
            missiles: Missiles::game(kind),
            levels,
            passives,
            auras,
            of_a_mercenary: false,
        }
    }

    /// The bonuses of the skills of the mercenary of `character` for its hits and its spells: the
    /// auras of `choice` that act on it, those of the character with its items of `weapon_set`.
    ///
    /// Its skills are not among those of a class: it has no point in them, so they are no synergy.
    pub(super) fn of_the_mercenary(
        kind: GameKind,
        character: &Character,
        weapon_set: WeaponSet,
        choice: &AuraChoice,
    ) -> SkillBonuses {
        let available = available_mercenary_auras(kind, character, weapon_set);
        SkillBonuses {
            tables: CodecTables::game(kind),
            skills: SkillsAndClasses::game(kind),
            missiles: Missiles::game(kind),
            levels: CharacterSkills {
                items: mercenary_skills(kind, character),
                ..CharacterSkills::default()
            },
            passives: Vec::new(),
            auras: aura_bonuses(&available, choice, weapon_set),
            of_a_mercenary: true,
        }
    }

    /// The bonuses that depend on no weapon.
    pub(super) fn without_weapon(&self) -> Vec<(Source, StatTotals)> {
        [&self.passives[..], &self.auras].concat()
    }

    /// The bonuses that count for the hits with `weapon`, `None` for bare hands: those that depend
    /// on no weapon and the masteries of this one, before the auras.
    pub(super) fn with(&self, weapon: Option<&Weapon>) -> HitBonuses {
        let mastery = weapon
            .map(|weapon| weapon_mastery(self.tables, self.skills, &self.levels, weapon))
            .unwrap_or_default();
        HitBonuses {
            attack_rating: [&self.passives[..], &mastery.attack_rating, &self.auras].concat(),
            damage: [&self.passives[..], &mastery.damage, &self.auras].concat(),
        }
    }
}
