//! Who uses a selected skill: a character or its mercenary. The calculation of a skill is the same
//! for both ([`selected_skill`](super::selected_skill)): only the levels, the items, the weapons
//! and the own values of the wearer differ, and this module gives them.

use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::skill_formulas::FormulaLevel;
use d2r_save::character::Character;

use super::attack::{AttackRating, character_rating, mercenary_rating};
use super::auras::AuraChoice;
use super::damage::{
    DamageSteps, Weapon, Wearer, character_wearer, damages, held_weapons, mercenary_held_weapons,
    mercenary_wearer, raised_lines, sums,
};
use super::selected_skill::{learned_level, level_of};
use super::skill_bonuses::SkillBonuses;
use super::skills::CharacterSkills;
use super::{Bonuses, Source};
use crate::placement::attributes::{
    DetailedTotals, StatTotals, WeaponSet, character_detailed_totals, character_hit_totals,
    character_totals, mercenary_hit_totals, mercenary_items_detailed_totals,
    mercenary_items_totals,
};

/// The wearer that uses a skill.
pub(super) struct Attacker<'a> {
    pub(super) kind: GameKind,
    pub(super) character: &'a Character,
    /// The weapon set of the character.
    pub(super) weapon_set: WeaponSet,
    /// The type and the level of the mercenary that uses the skill, `None` for the character.
    pub(super) mercenary: Option<(u16, u8)>,
}

impl Attacker<'_> {
    /// The levels of its skills, and what they and the auras of `choice` give.
    pub(super) fn bonuses(&self, choice: &AuraChoice) -> SkillBonuses {
        let of = match self.mercenary {
            Some(_) => SkillBonuses::of_the_mercenary,
            None => SkillBonuses::of,
        };
        of(self.kind, self.character, self.weapon_set, choice)
    }

    /// The level of the skill `skill_id` among `levels`, its own, `None` for a skill that it does
    /// not have. The basic attacks, such as Throw, are not skills of a mercenary.
    pub(super) fn level_of(&self, levels: &CharacterSkills, skill_id: i32) -> Option<FormulaLevel> {
        match self.mercenary {
            Some(_) => learned_level(levels, skill_id),
            None => level_of(levels, skill_id),
        }
    }

    /// What its items give.
    pub(super) fn items(&self) -> StatTotals {
        match self.mercenary {
            Some(mercenary) => mercenary_items_totals(self.kind, self.character, mercenary),
            None => character_totals(self.kind, self.character, self.weapon_set),
        }
    }

    /// The weapon that it can use in its right hand and the one in its left hand.
    pub(super) fn weapons(&self) -> [Option<Weapon>; 2] {
        match self.mercenary {
            Some(mercenary) => mercenary_held_weapons(self.kind, self.character, mercenary),
            None => held_weapons(self.kind, self.character, self.weapon_set),
        }
    }

    /// What its items give to its hits with a weapon, the other hand holding the weapon `other`.
    pub(super) fn hit_totals(&self, other: Option<usize>) -> DetailedTotals {
        let Attacker {
            kind,
            character,
            weapon_set,
            mercenary,
        } = *self;
        match (mercenary, other) {
            (Some(mercenary), Some(other)) => {
                mercenary_hit_totals(kind, character, mercenary, other)
            }
            (Some(mercenary), None) => mercenary_items_detailed_totals(kind, character, mercenary),
            (None, Some(other)) => character_hit_totals(kind, character, weapon_set, other),
            (None, None) => character_detailed_totals(kind, character, weapon_set),
        }
    }

    /// Its attack rating with the bonuses `bonuses`.
    pub(super) fn rating(&self, bonuses: &Bonuses) -> AttackRating {
        match self.mercenary {
            Some(mercenary) => mercenary_rating(self.kind, mercenary, bonuses),
            None => character_rating(self.kind, self.character, bonuses),
        }
    }

    /// Its damages with `weapon`, `None` for bare hands, the bonuses that count for its hits being
    /// `totals` and what the skills give `skills`.
    pub(super) fn damage(
        &self,
        weapon: Option<&Weapon>,
        totals: &DetailedTotals,
        skills: &[(Source, StatTotals)],
    ) -> Vec<DamageSteps> {
        let wearer = self.wearer(weapon, skills);
        damages(CodecTables::game(self.kind), &wearer, totals)
    }

    /// The minimum and the maximum of its physical damage with `weapon` before the percents: the
    /// base damage of what hits and the flat damages of its items.
    pub(super) fn damage_before_percents(
        &self,
        weapon: Option<&Weapon>,
        totals: &DetailedTotals,
    ) -> (i64, i64) {
        let wearer = self.wearer(weapon, &[]);
        sums(&raised_lines(CodecTables::game(self.kind), &wearer, totals))
    }

    /// Its own values when it hits with `weapon`, with what the skills give `skills`.
    fn wearer<'s>(
        &self,
        weapon: Option<&Weapon>,
        skills: &'s [(Source, StatTotals)],
    ) -> Wearer<'s> {
        match self.mercenary {
            Some(mercenary) => mercenary_wearer(self.kind, mercenary, weapon, skills),
            None => character_wearer(self.character, weapon, skills),
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::language::Language;
    use d2r_game_data::mercenaries::Mercenaries;
    use d2r_save::character::Character;
    use d2r_save::item::{Item, Mode};
    use d2r_test_tag::tag;

    use crate::placement::attributes::WeaponSet;
    use crate::statistics::Source;
    use crate::statistics::auras::{AuraChoice, AuraOrigin};
    use crate::statistics::damage::{Damage, DamageKind, DamagePart, mercenary_damage};
    use crate::statistics::selected_skill::{
        SelectedSkill, SkillHit, SkillHits, mercenary_selected_skill,
    };
    use crate::statistics::two_weapons::mercenary_two_weapons;
    use crate::statistics::with_skills::mercenary_with_skills;

    const WARLOCK: GameKind = GameKind::Warlock;

    /// Skills of `skills.txt`.
    const ATTACK: i32 = 0;
    const INNER_SIGHT: i32 = 8;
    const JAB: i32 = 10;
    const FIRE_ARROW: i32 = 7;
    const FIRE_BOLT: i32 = 36;
    const THORNS: i32 = 103;
    const HOLY_FREEZE: i32 = 114;
    const BASH: i32 = 126;
    const FRENZY: i32 = 147;

    /// Statistics of `itemstatcost.txt`.
    const ALL_SKILLS: i32 = 127;
    const FIRE_SKILL_DAMAGE: i32 = 329;
    const COLD_SKILL_DAMAGE: i32 = 331;

    /// Item of base `code` worn on `slot` with `stats`.
    fn worn(code: &str, slot: u8, stats: &[(i32, i32)]) -> Item {
        let stats = stats.iter().map(|&(id, value)| ItemStat {
            id,
            layer: 0,
            value,
        });
        Item {
            code: code.to_owned(),
            mode: Mode::Equipped,
            body_location: slot,
            stats: stats.collect(),
            ..Item::new(0)
        }
    }

    /// A character whose mercenary of type `mercenary_type` has the level `level` and wears
    /// `merc_items`.
    fn hiring(mercenary_type: u16, level: u8, merc_items: Vec<Item>) -> Character {
        let mercenaries = Mercenaries::game(WARLOCK);
        let experience = mercenaries.level_experience(mercenary_type, level);
        Character {
            has_mercenary: true,
            mercenary_type: Some(mercenary_type),
            mercenary_experience: experience.and_then(|points| u32::try_from(points).ok()),
            merc_items,
            ..Character::default()
        }
    }

    /// The values of the skill `skill_id` of the mercenary of `character`, the auras of `choice`
    /// switched on.
    fn with_auras(
        character: &Character,
        choice: &AuraChoice,
        skill_id: i32,
    ) -> Option<SelectedSkill> {
        mercenary_selected_skill(WARLOCK, character, WeaponSet::First, choice, skill_id)
    }

    /// The same without any aura.
    fn selected(character: &Character, skill_id: i32) -> Option<SelectedSkill> {
        with_auras(character, &AuraChoice::default(), skill_id)
    }

    /// The hits of `selected`, none for a skill that does not hit.
    fn hits(selected: Option<SelectedSkill>) -> Vec<SkillHit> {
        match selected {
            Some(SelectedSkill::Hits(SkillHits { weapons, .. })) => weapons,
            _ => Vec::new(),
        }
    }

    /// The kind and the bounds of `damages`.
    fn bounds(damages: &[Damage]) -> Vec<(DamageKind, i64, i64)> {
        let damages = damages.iter();
        damages
            .map(|damage| (damage.kind, damage.min, damage.max))
            .collect()
    }

    /// The attack rating and the damages of each of `hits`.
    type Shown = (Option<i64>, Option<Vec<(DamageKind, i64, i64)>>);
    fn shown(hits: &[SkillHit]) -> Vec<Shown> {
        let hits = hits.iter();
        hits.map(|hit| {
            let rating = hit.attack_rating.as_ref().map(|rating| rating.value);
            (rating, hit.damage.as_deref().map(bounds))
        })
        .collect()
    }

    /// The bounds of the damages of a spell, none for a skill that is not a spell.
    fn spell(selected: Option<SelectedSkill>) -> Option<Vec<(DamageKind, i64, i64)>> {
        match selected {
            Some(SelectedSkill::Spell(damages)) => Some(bounds(&damages)),
            _ => None,
        }
    }

    /// The parts of `damages` that `is_kept`.
    fn parts(damages: &[Damage], is_kept: impl Fn(&Source) -> bool) -> Vec<DamagePart> {
        let parts = damages.iter().flat_map(|damage| &damage.detail);
        parts
            .filter(|part| is_kept(&part.source))
            .cloned()
            .collect()
    }

    /// A Voulge, 6–21 with 100 % for 100 points of strength. The table keeps it from Jab, which asks
    /// for a spear: a mercenary uses it all the same.
    fn voulge() -> Item {
        worn("vou", 4, &[])
    }

    #[tag(unit)]
    #[test]
    fn jab_raises_the_attack_of_the_mercenary() {
        // level 94: damage 67–74, strength 206, attack rating 1880 + 5 × (167 − 7) = 2680.
        // Jab 23: −15 + 22 × 3 = 51 % of damage, 10 + 22 × 9 = 208 % of attack rating
        let jab = hits(selected(&hiring(34, 94, vec![voulge()]), JAB));
        // 73 and 95 with 206 + 51 = 257 %
        let physical = vec![(DamageKind::Physical, 260, 339)];
        assert_eq!(shown(&jab), [(Some(8254), Some(physical))]);
        assert_eq!(jab[0].index, Some(0));
    }

    /// The types of the table do not bind a mercenary: 67–74 and 1–2 for its hands, with 257 %.
    #[tag(unit)]
    #[test]
    fn a_mercenary_without_a_weapon_uses_jab() {
        let jab = hits(selected(&hiring(34, 94, vec![]), JAB));
        let physical = vec![(DamageKind::Physical, 242, 271)];
        assert_eq!(shown(&jab), [(Some(8254), Some(physical))]);
        assert_eq!(jab[0].index, None);
    }

    /// The damage starts from the one of the sheet, with the same auras: only the line of the skill
    /// is new. The lines share the points that the new total misses.
    #[tag(unit)]
    #[test]
    fn jab_keeps_every_line_of_the_damage_of_the_mercenary() {
        let character = hiring(34, 94, vec![voulge()]);
        let choice = AuraChoice {
            others: [(AuraOrigin::Mercenary, HOLY_FREEZE)].into(),
            ..AuraChoice::default()
        };
        let sheet =
            mercenary_with_skills(WARLOCK, &character, WeaponSet::First, &choice, Language::En);
        let sheet = sheet.and_then(|sheet| sheet.damage).expect("a damage");
        assert_ne!(Some(&sheet), mercenary_damage(WARLOCK, &character).as_ref());
        let jab = hits(with_auras(&character, &choice, JAB));
        let jab = jab[0].damage.as_deref().expect("a damage");
        assert_eq!(bounds(jab)[1..], bounds(&sheet)[1..]);
        let is_jab = |source: &Source| matches!(source, Source::Skill { skill_id: JAB, .. });
        let mut lines = parts(&sheet, |_| true);
        let strength = lines
            .iter_mut()
            .find(|line| line.source == Source::Strength);
        let strength = strength.expect("a line of the strength");
        // 95 × 206 % = 195.7: 290.7 in all on the sheet, and 339.15 with the 48.45 of Jab
        assert_eq!(strength.max, 195);
        strength.max = 196;
        assert_eq!(parts(jab, |source| !is_jab(source)), lines);
        // 73 and 95 with 51 %
        let source = Source::Skill {
            skill_id: JAB,
            level: 23,
        };
        let added = DamagePart {
            source,
            min: 37,
            max: 48,
        };
        assert_eq!(parts(jab, is_jab), [added]);
    }

    /// The skill counts at its level with the items.
    #[tag(unit)]
    #[test]
    fn the_items_raise_the_skill_of_the_mercenary() {
        let cap = worn("cap", 1, &[(ALL_SKILLS, 2)]);
        let jab = hits(selected(&hiring(34, 94, vec![voulge(), cap]), JAB));
        // Jab 25: 57 % and 226 %: 73 and 95 with 263 %, 2680 with 226 %
        let physical = vec![(DamageKind::Physical, 264, 344)];
        assert_eq!(shown(&jab), [(Some(8736), Some(physical))]);
    }

    #[tag(unit)]
    #[test]
    fn a_mercenary_only_uses_its_own_skills() {
        let character = hiring(34, 94, vec![voulge()]);
        for skill_id in [ATTACK, BASH, THORNS, -1] {
            assert_eq!(selected(&character, skill_id), None, "{skill_id}");
        }
        assert_eq!(selected(&Character::default(), JAB), None);
    }

    #[tag(unit)]
    #[test]
    fn a_skill_without_a_damage_has_no_value() {
        let thorns = selected(&hiring(33, 94, vec![voulge()]), THORNS);
        assert_eq!(thorns, None);
        assert_eq!((hits(thorns.clone()), spell(thorns)), (Vec::new(), None));
        let bow = worn("sbw", 5, &[]);
        assert_eq!(selected(&hiring(4, 67, vec![bow]), INNER_SIGHT), None);
    }

    /// Bash 8 of a barbarian of level 28 with a Bastard Sword.
    #[tag(unit)]
    #[test]
    fn bash_adds_its_flat_damage_to_the_sword_of_the_mercenary() {
        let bash = hits(selected(&hiring(24, 28, vec![worn("bsd", 4, &[])]), BASH));
        // damage 16–20 of its type, 7–14 of the sword and 8 of the skill, with 101 % of strength and
        // 85 %; attack rating 150 + 5 × (63 − 7) = 430 with 55 %
        let physical = vec![(DamageKind::Physical, 88, 120)];
        assert_eq!(shown(&bash), [(Some(666), Some(physical))]);
    }

    #[tag(unit)]
    #[test]
    fn frenzy_hits_with_each_sword_of_the_mercenary_and_asks_for_both() {
        let right = worn("7ls", 4, &[]);
        let left = worn("7gd", 5, &[]);
        let one = hiring(38, 80, vec![right.clone()]);
        assert_eq!(
            selected(&one, FRENZY),
            Some(SelectedSkill::OtherWeaponNeeded)
        );
        let two = hiring(38, 80, vec![left, right]);
        let frenzy = hits(selected(&two, FRENZY));
        // Frenzy 13: 90 + 12 × 5 = 150 % of damage and 100 + 12 × 7 = 184 % of attack rating. The
        // type has 61–65, strength 200 and 1520 + 5 × (129 − 7) = 2130 of attack rating
        let physical = |min, max| Some(vec![(DamageKind::Physical, min, max)]);
        assert_eq!(
            shown(&frenzy),
            [
                (Some(6049), physical(297, 639)),
                (Some(6049), physical(387, 585))
            ]
        );
        let choice = AuraChoice::default();
        let sheet = mercenary_two_weapons(WARLOCK, &two, WeaponSet::First, &choice);
        let is_frenzy = |source: &Source| matches!(source, Source::Skill { .. });
        for (hit, sword) in frenzy.iter().zip(&sheet.expect("two swords")) {
            assert_eq!(hit.index, Some(sword.index));
            let damage = hit.damage.as_deref().expect("a damage");
            assert_eq!(
                parts(damage, |source| !is_frenzy(source)),
                parts(&sword.damage, |_| true)
            );
        }
    }

    /// Fire Arrow 22: 1 + 7 × 2 + 8 × 3 + 6 × 6 = 75 and 4 + 7 × 2 + 8 × 3 + 6 × 7 = 84 of fire. The
    /// rogue has Exploding Arrow too: it is no synergy.
    #[tag(unit)]
    #[test]
    fn an_arrow_adds_its_own_damage_to_the_bow_of_the_mercenary() {
        assert_eq!(
            selected(&hiring(4, 67, Vec::new()), FIRE_ARROW),
            Some(SelectedSkill::OtherWeaponNeeded)
        );
        let arrow = hits(selected(
            &hiring(4, 67, vec![worn("sbw", 5, &[])]),
            FIRE_ARROW,
        ));
        // 25 + 1 and 27 + 4 with 173 % of dexterity; 1150 + 5 × (173 − 7) = 1980 with 199 %
        let damage = vec![(DamageKind::Physical, 70, 84), (DamageKind::Fire, 75, 84)];
        assert_eq!(shown(&arrow), [(Some(5920), Some(damage))]);
    }

    /// Fire Bolt 6: 6 + 5 × 3 = 21 and 12 + 5 × 3 = 27 halves of a point. The iron wolf has Fire
    /// Ball too: it is no synergy. Fire Bolt 7: 24 and 30 halves.
    #[tag(unit)]
    #[test]
    fn a_spell_of_the_mercenary_has_its_own_damage_without_a_synergy() {
        let of = |stats| {
            let cap = worn("cap", 1, stats);
            spell(selected(&hiring(15, 15, vec![cap]), FIRE_BOLT))
        };
        assert_eq!(of(&[]), Some(vec![(DamageKind::Fire, 10, 13)]));
        let raised = of(&[(ALL_SKILLS, 1)]);
        assert_eq!(raised, Some(vec![(DamageKind::Fire, 12, 15)]));
    }

    /// The game does not count this percent for the damage of the items of a mercenary. Whether it
    /// counts for its skills is not known: no value is given.
    #[tag(unit)]
    #[test]
    fn a_percent_of_the_element_on_the_items_of_the_mercenary_leaves_its_skill_without_a_damage() {
        let with = |mercenary_type, level, weapon: &[Item], stat, skill_id| {
            let ring = worn("rin", 6, &[(stat, 10)]);
            let items = [weapon, &[ring]].concat();
            selected(&hiring(mercenary_type, level, items), skill_id)
        };
        assert_eq!(with(15, 15, &[], FIRE_SKILL_DAMAGE, FIRE_BOLT), None);
        assert_eq!(
            with(15, 15, &[], COLD_SKILL_DAMAGE, FIRE_BOLT),
            selected(&hiring(15, 15, Vec::new()), FIRE_BOLT)
        );
        // the arrow keeps its attack rating
        let bow = [worn("sbw", 5, &[])];
        let arrow = hits(with(4, 67, &bow, FIRE_SKILL_DAMAGE, FIRE_ARROW));
        assert_eq!(arrow.len(), 1);
        assert!(arrow[0].attack_rating.is_some());
        assert_eq!(arrow[0].damage, None);
    }

    /// Holy Freeze 16: 2 + 7 × 1 + 8 × 2 = 25 and 26, the maximum doubled.
    #[tag(unit)]
    #[test]
    fn the_aura_of_the_mercenary_has_a_damage_around_it() {
        assert_eq!(
            spell(selected(&hiring(34, 94, Vec::new()), HOLY_FREEZE)),
            Some(vec![(DamageKind::Cold, 25, 52)])
        );
    }
}
