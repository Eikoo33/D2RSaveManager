//! What the skills of a character, those with a duration that are active and the auras switched on
//! give to its values: the same bonuses for the sheet, for each of two weapons and for a selected
//! skill.

use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::missiles::Missiles;
use d2r_game_data::skills_and_classes::SkillsAndClasses;
use d2r_save::character::Character;

use super::Source;
use super::auras::{AuraChoice, Wearer, aura_bonuses, auras_at, permanent_bonuses};
use super::damage::Weapon;
use super::passives::{passive_bonuses, weapon_mastery};
use super::shapes::stays_with_the_shape;
use super::skills::CharacterSkills;
use super::timed_skills::{TimedCaster, levels_with, mercenary_skills_with};
use crate::placement::attributes::{StatTotals, WeaponSet, character_totals};

/// The bonuses of the skills of a character with its items of a weapon set.
pub(super) struct SkillBonuses {
    pub(super) tables: &'static CodecTables,
    pub(super) skills: &'static SkillsAndClasses,
    pub(super) missiles: &'static Missiles,
    /// The levels of its skills.
    pub(super) levels: CharacterSkills,
    /// What its passive skills that ask for no weapon give, then its auras that are not active.
    passives: Vec<(Source, StatTotals)>,
    /// What the auras switched on give, then the skills with a duration that are active.
    active: Vec<(Source, StatTotals)>,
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

/// The percent of the damage of an element, read in the statistic `stat`, that the items of
/// `weapon_set` and the passive skills of levels `levels` give to `character`.
pub(super) fn percent_of(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    levels: &CharacterSkills,
    stat: &str,
) -> i64 {
    let tables = CodecTables::game(kind);
    let id = tables.stat_id(stat).expect("a stat of the game");
    let passives = passive_bonuses(tables, SkillsAndClasses::game(kind), levels);
    let of_the_skills = passives.iter().map(|(_, totals)| totals.get(id));
    character_totals(kind, character, weapon_set).get(id) + of_the_skills.sum::<i64>()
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
        let levels = levels_with(kind, character, weapon_set, choice);
        let hired = mercenary_skills_with(kind, character, weapon_set, choice);
        let available = auras_at(
            Wearer::Character,
            kind,
            character,
            weapon_set,
            &levels,
            &hired,
        );
        let mut active = aura_bonuses(&available, choice, weapon_set);
        let mut passives = passive_bonuses(tables, skills, &levels);
        passives.extend(permanent_bonuses(tables, skills, &levels, &active));
        // most characters have no active skill: the items are read for one alone
        let percent = |stat: &str| percent_of(kind, character, weapon_set, &levels, stat);
        let caster = TimedCaster {
            kind,
            character,
            weapon_set,
            percent: &percent,
        };
        active.extend(caster.bonuses(choice));
        SkillBonuses {
            tables,
            skills,
            missiles: Missiles::game(kind),
            levels,
            passives,
            active,
            of_a_mercenary: false,
        }
    }

    /// The bonuses of the skills of the mercenary of `character` for its hits and its spells: the
    /// auras and the skills with a duration of `choice` that act on it, those of the character with
    /// its items of `weapon_set`.
    ///
    /// Its skills are not among those of a class: it has no point in them, so they are no synergy.
    pub(super) fn of_the_mercenary(
        kind: GameKind,
        character: &Character,
        weapon_set: WeaponSet,
        choice: &AuraChoice,
    ) -> SkillBonuses {
        let levels = levels_with(kind, character, weapon_set, choice);
        let hired = mercenary_skills_with(kind, character, weapon_set, choice);
        let available = auras_at(
            Wearer::Mercenary,
            kind,
            character,
            weapon_set,
            &levels,
            &hired,
        );
        let mut active = aura_bonuses(&available, choice, weapon_set);
        let caster = TimedCaster {
            kind,
            character,
            weapon_set,
            percent: &|_| 0,
        };
        active.extend(caster.bonuses_of_the_mercenary(choice));
        SkillBonuses {
            tables: CodecTables::game(kind),
            skills: SkillsAndClasses::game(kind),
            missiles: Missiles::game(kind),
            levels: CharacterSkills {
                items: hired,
                ..CharacterSkills::default()
            },
            passives: Vec::new(),
            active,
            of_a_mercenary: true,
        }
    }

    /// The bonuses that depend on no weapon.
    pub(super) fn without_weapon(&self) -> Vec<(Source, StatTotals)> {
        [&self.passives[..], &self.active].concat()
    }

    /// Those of the auras switched on and of the skills with a duration that are active.
    pub(super) fn active(&self) -> &[(Source, StatTotals)] {
        &self.active
    }

    /// Leaves out the active bonuses that a skill used in the shape that `shape` gives does not
    /// have, and the one of the shape itself, which counts apart.
    pub(super) fn keep_for_the_shape(&mut self, shape: &Source) {
        let skills = self.skills;
        self.active
            .retain(|(source, _)| stays_with_the_shape(skills, source, shape));
    }

    /// The bonuses that count for the hits with `weapon`, `None` for bare hands: those that depend
    /// on no weapon and the masteries of this one, before the auras.
    pub(super) fn with(&self, weapon: Option<&Weapon>) -> HitBonuses {
        let mastery = weapon
            .map(|weapon| weapon_mastery(self.tables, self.skills, &self.levels, weapon))
            .unwrap_or_default();
        HitBonuses {
            attack_rating: [&self.passives[..], &mastery.attack_rating, &self.active].concat(),
            damage: [&self.passives[..], &mastery.damage, &self.active].concat(),
        }
    }
}
