//! The auras that can act on a character, and those that can act on its mercenary: those of the
//! character, of its items, of its mercenary and of the items its mercenary wears, with the
//! statistics each one gives to it (`skills.txt`, read by
//! [`skill_effects`](d2r_game_data::skill_effects)).
//!
//! An aura gives its `aurastat…` to the allies it reaches. To its bearer, it also gives its
//! `passivestat…` while it is active, unless the skill keeps them when its aura is not active
//! (`passivestate` filled: Blessed Aim, the resistance auras): [`permanent_bonuses`] reads those.
//! Not counted here: the auras that only touch the enemies.

use std::collections::BTreeSet;

use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::skill_effects::{SkillEffects, StatFormula};
use d2r_game_data::skill_formulas::{FormulaLevel, evaluate_with_percent};
use d2r_game_data::skills_and_classes::SkillsAndClasses;
use d2r_save::character::Character;

use super::skill_bonuses::percent_of;
use super::skills::{CharacterSkill, CharacterSkills, mercenary_item_auras};
use super::spell_damage::mastery;
use super::timed_skills::{TimedSkillId, levels_with, mercenary_skills_with};
use super::with_skills::NOT_FOR_A_MERCENARY;
use super::{SkillLevel, Source};
use crate::placement::attributes::{StatTotals, WeaponSet, mercenary_level};

/// The statistics of the auras that the sheet has a value for. The others are left out: the
/// life of each pulse, the damage returned in percent, the chance of an
/// uninterruptible attack, the undead, and the poison length of Cleansing, whose formula does
/// not give the number that the game describes.
const SHEET_STATS: [&str; 22] = [
    "damagepercent",
    "item_tohit_percent",
    "skill_armor_percent",
    "fireresist",
    "coldresist",
    "lightresist",
    "maxfireresist",
    "maxcoldresist",
    "maxlightresist",
    "item_maxhp_percent",
    "skill_staminapercent",
    "staminarecoverybonus",
    "manarecoverybonus",
    "item_attackertakesdamage",
    "firemindam",
    "firemaxdam",
    "coldmindam",
    "coldmaxdam",
    "lightmindam",
    "lightmaxdam",
    "velocitypercent",
    "attackrate",
];

/// The bit of `aurafilter` that only the auras that help have. They are also those of
/// `srvdofunc` 65. Deduced from the tables.
const ALLIES: u32 = 0x1_0000;

/// A skill without a point nor a level.
pub(super) const NO_LEVEL: FormulaLevel = FormulaLevel {
    base: 0,
    with_items: 0,
};

/// Where an aura that acts on a character comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AuraOrigin {
    /// A skill that it has at level 1 or more, by its points or by the bonuses of its items.
    Own,
    /// Its active items (`item_aura`).
    Item,
    /// The skill of its mercenary (`Skill2` of `hireling.txt`).
    Mercenary,
    /// The items its mercenary wears.
    MercenaryItem,
}

impl AuraOrigin {
    /// Who bears an aura of this origin.
    fn bearer(self) -> Wearer {
        match self {
            AuraOrigin::Own | AuraOrigin::Item => Wearer::Character,
            AuraOrigin::Mercenary | AuraOrigin::MercenaryItem => Wearer::Mercenary,
        }
    }
}

/// An aura that can act on a character or on its mercenary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AvailableAura {
    /// Identifier of the skill (`*Id` of `skills.txt`).
    pub skill_id: i32,
    /// Where it comes from.
    pub origin: AuraOrigin,
    /// Its level. The items its detail names are those of the character for
    /// [`AuraOrigin::Own`] and [`AuraOrigin::Item`], and those of the mercenary otherwise.
    pub level: SkillLevel,
    /// The statistics it gives to the character, or to its mercenary, at least one.
    pub totals: StatTotals,
}

/// The auras that a user switches on. An origin has the same meaning for the character and for
/// its mercenary: [`AuraOrigin::Own`] is always the character.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AuraChoice {
    /// The aura of the character itself with its weapon set I, then with its weapon set II: it
    /// has one active at a time, that of one of its two skill buttons
    /// ([`own_aura`](super::button_choice::ChosenButtons::own_aura)).
    pub own: [Option<i32>; 2],
    /// The auras of the other origins, by origin and skill.
    pub others: BTreeSet<(AuraOrigin, i32)>,
    /// The skills with a duration that the user chose, by skill: one can have no effect, as when
    /// another one excludes it ([`timed_skills`](super::timed_skills)).
    pub timed: BTreeSet<TimedSkillId>,
    /// The skills that the items of the mercenary cast and that the user chose. They act on the
    /// mercenary alone.
    pub mercenary_timed: BTreeSet<TimedSkillId>,
}

impl AuraChoice {
    /// The choice of a user who has not chosen yet: no aura of the character itself is switched
    /// on, every aura of the other origins in `available` is.
    pub fn by_default(available: &[AvailableAura]) -> Self {
        let others = available
            .iter()
            .filter(|aura| aura.origin != AuraOrigin::Own);
        AuraChoice {
            own: [None; 2],
            others: others.map(|aura| (aura.origin, aura.skill_id)).collect(),
            timed: BTreeSet::new(),
            mercenary_timed: BTreeSet::new(),
        }
    }

    /// The active aura of the character itself with `weapon_set`.
    pub(super) fn own_with(&self, weapon_set: WeaponSet) -> Option<i32> {
        let [first, second] = self.own;
        match weapon_set {
            WeaponSet::First => first,
            WeaponSet::Second => second,
        }
    }
}

/// Who the auras act on.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Wearer {
    /// The character.
    Character,
    /// Its mercenary.
    Mercenary,
}

/// The auras that can act on `character` with its items of `weapon_set`, those of the items of
/// the other set left out: first its own ones, then those of its items, of its mercenary and of
/// the items of its mercenary. An aura that changes no value of the sheet is left out. The aura
/// of a dead mercenary is among them. The levels are those that count: Battle Command raises them
/// when `choice` makes it active.
pub fn available_auras(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
) -> Vec<AvailableAura> {
    let levels = levels_with(kind, character, weapon_set, choice);
    let hired = mercenary_skills_with(kind, character, weapon_set, choice);
    auras_at(
        Wearer::Character,
        kind,
        character,
        weapon_set,
        &levels,
        &hired,
    )
}

/// The auras that can act on the mercenary of `character`, dead or alive, like
/// [`available_auras`]: the same origins, but what it bears comes first and gives it what a
/// bearer gets. One that only gives values that the sheet of a mercenary does not have is left out
/// too (Meditation). None without a known mercenary. The auras of the character are those with its items of `weapon_set`.
pub fn available_mercenary_auras(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
) -> Vec<AvailableAura> {
    if mercenary_level(kind, character).is_none() {
        return Vec::new();
    }
    let levels = levels_with(kind, character, weapon_set, choice);
    let hired = mercenary_skills_with(kind, character, weapon_set, choice);
    let mut auras = auras_at(
        Wearer::Mercenary,
        kind,
        character,
        weapon_set,
        &levels,
        &hired,
    );
    let tables = CodecTables::game(kind);
    let mut shown = SHEET_STATS.to_vec();
    shown.retain(|stat| !NOT_FOR_A_MERCENARY.contains(stat));
    auras.retain(|aura| {
        let gives = |stat: &str| {
            aura.totals
                .get(tables.stat_id(stat).expect("a stat of the game"))
        };
        shown.iter().any(|stat| gives(stat) != 0)
    });
    auras
}

/// The auras that can act on `wearer`, those it bears first, then in the order of their origins,
/// for a `character` of skills `levels` with its items of `weapon_set`, whose mercenary has the skills `hired`.
pub(super) fn auras_at(
    wearer: Wearer,
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    levels: &CharacterSkills,
    hired: &[CharacterSkill],
) -> Vec<AvailableAura> {
    let skills = SkillsAndClasses::game(kind);
    let tables = CodecTables::game(kind);
    let level_of = |name: &str| character_level(skills, levels, name);
    let own = levels.class.iter().chain(&levels.items);
    let own = own.filter(|skill| skill.level.with_items > 0);
    let own = own.map(|skill| (AuraOrigin::Own, skill.skill_id, skill.level.clone()));
    let worn = levels.auras.iter();
    let worn = worn.map(|aura| (AuraOrigin::Item, aura.skill_id, aura.level.clone()));
    let hired = hired.iter();
    let hired = hired.map(|skill| (AuraOrigin::Mercenary, skill.skill_id, skill.level.clone()));
    let worn_by_the_mercenary = mercenary_item_auras(kind, character)
        .into_iter()
        .map(|aura| (AuraOrigin::MercenaryItem, aura.skill_id, aura.level));
    let mut auras: Vec<AvailableAura> = own
        .chain(worn)
        .chain(hired)
        .chain(worn_by_the_mercenary)
        .filter_map(|(origin, skill_id, level)| {
            let effects = skills
                .skill_effects(skill_id)
                .filter(|effects| effects.aura)?;
            let bearer = origin.bearer();
            // a mercenary has no point in another skill
            let skill_level: &dyn Fn(&str) -> Option<FormulaLevel> = match bearer {
                Wearer::Character => &level_of,
                Wearer::Mercenary => &|_| Some(NO_LEVEL),
            };
            // the percents of the element do not count for a mercenary
            let element = skills
                .skill_element(skill_id)
                .filter(|_| bearer == Wearer::Character);
            let percent = element.map_or(0, |element| {
                percent_of(kind, character, weapon_set, levels, mastery(element))
            });
            let totals = totals_of(
                tables,
                effects,
                &level,
                bearer == wearer,
                skill_level,
                percent,
            );
            (totals != StatTotals::default()).then_some(AvailableAura {
                skill_id,
                origin,
                level,
                totals,
            })
        })
        .collect();
    auras.sort_by_key(|aura| aura.origin.bearer() != wearer);
    auras
}

/// The auras of `available` that `choice` switches on with `weapon_set`, in their order. The same aura from two
/// origins acts once, at its highest level; at the same level, the first one is kept.
pub fn active_auras<'a>(
    available: &'a [AvailableAura],
    choice: &AuraChoice,
    weapon_set: WeaponSet,
) -> Vec<&'a AvailableAura> {
    let own = choice.own_with(weapon_set);
    let is_chosen = |aura: &AvailableAura| match aura.origin {
        AuraOrigin::Own => own == Some(aura.skill_id),
        origin => choice.others.contains(&(origin, aura.skill_id)),
    };
    let mut active: Vec<&AvailableAura> = Vec::new();
    for aura in available.iter().filter(|aura| is_chosen(aura)) {
        match active
            .iter_mut()
            .find(|kept| kept.skill_id == aura.skill_id)
        {
            Some(kept) if kept.level.with_items >= aura.level.with_items => {}
            Some(kept) => *kept = aura,
            None => active.push(aura),
        }
    }
    active
}

/// What the auras of `available` that `choice` switches on with `weapon_set` give, a source per
/// aura.
pub(super) fn aura_bonuses(
    available: &[AvailableAura],
    choice: &AuraChoice,
    weapon_set: WeaponSet,
) -> Vec<(Source, StatTotals)> {
    active_auras(available, choice, weapon_set)
        .into_iter()
        .map(|aura| {
            let source = Source::Aura {
                skill_id: aura.skill_id,
                level: aura.level.with_items,
                origin: aura.origin,
            };
            (source, aura.totals.clone())
        })
        .collect()
}

/// What the auras of a character of skills `levels` give to it when they are not active: the
/// passive statistics of its skills with a `passivestate` (Blessed Aim, the resistance auras), at
/// least one per source. The formulas of these auras only
/// read the points, so an aura without a point gives none. The three masteries that the table
/// marks as auras have a `passivestate` too: [`SHEET_STATS`] holds none of their statistics.
///
/// Checked in the game for Blessed Aim: the active aura replaces these statistics, it does not add
/// up with them. So the skills whose aura is among the `active` ones give nothing here.
pub(super) fn permanent_bonuses(
    tables: &CodecTables,
    skills: &SkillsAndClasses,
    levels: &CharacterSkills,
    active: &[(Source, StatTotals)],
) -> Vec<(Source, StatTotals)> {
    let level_of = |name: &str| character_level(skills, levels, name);
    let is_active = |skill: &&CharacterSkill| {
        active.iter().any(|(source, _)| {
            matches!(source, Source::Aura { skill_id, .. } if *skill_id == skill.skill_id)
        })
    };
    levels
        .class
        .iter()
        .filter(|skill| !is_active(skill))
        .filter_map(|skill| {
            let effects = skills
                .skill_effects(skill.skill_id)
                .filter(|effects| effects.aura && !effects.passive_state.is_empty())?;
            let lines = effects.passive_stats.iter();
            let totals = sheet_totals(tables, effects, lines, &skill.level, &level_of, 0);
            let source = Source::PassiveAura {
                skill_id: skill.skill_id,
                level: skill.level.with_items,
                points: skill.level.base,
            };
            (totals != StatTotals::default()).then_some((source, totals))
        })
        .collect()
}

/// What the aura of effects `effects` gives at `level`, with the percent `percent` of its element, to its
/// bearer, or to an ally, the levels of the other skills given by `skill_level`. A statistic that the bearer gets in its own way
/// replaces that of the allies (the damage of Fanaticism).
fn totals_of(
    tables: &CodecTables,
    effects: &SkillEffects,
    level: &SkillLevel,
    is_bearer: bool,
    skill_level: &dyn Fn(&str) -> Option<FormulaLevel>,
    percent: i64,
) -> StatTotals {
    let of_the_bearer = if is_bearer && effects.passive_state.is_empty() {
        &effects.passive_stats[..]
    } else {
        &[]
    };
    let of_the_allies = if helps_allies(effects) {
        &effects.aura_stats[..]
    } else {
        &[]
    };
    let lines = of_the_allies
        .iter()
        .filter(|line| of_the_bearer.iter().all(|own| own.stat != line.stat))
        .chain(of_the_bearer);
    sheet_totals(tables, effects, lines, level, skill_level, percent)
}

/// The values at `level`, with the percent `percent` of the element of the skill, of the statistics `lines` of the skill of effects `effects` that the
/// sheet has a value for ([`SHEET_STATS`]), those at 0 left out, the levels of the other skills
/// given by `skill_level`.
pub(super) fn sheet_totals<'a>(
    tables: &CodecTables,
    effects: &SkillEffects,
    lines: impl Iterator<Item = &'a StatFormula>,
    level: &SkillLevel,
    skill_level: &dyn Fn(&str) -> Option<FormulaLevel>,
    percent: i64,
) -> StatTotals {
    let level = FormulaLevel {
        base: level.base,
        with_items: level.with_items,
    };
    lines
        .filter(|line| SHEET_STATS.contains(&line.stat.as_str()))
        .filter_map(|line| {
            let id = tables.stat_id(&line.stat).expect("a stat of the game");
            let numbers = &effects.numbers;
            let value = evaluate_with_percent(&line.formula, numbers, level, skill_level, percent);
            Some((id, value?))
        })
        .filter(|&(_, value)| value != 0)
        .collect()
}

/// Whether the aura of effects `effects` gives its statistics to its bearer and to its allies,
/// not to the enemies.
fn helps_allies(effects: &SkillEffects) -> bool {
    effects.aura_filter & ALLIES != 0
}

/// The level of the skill named `name` in `levels`, 0 for a skill of `skills` that the character
/// does not have.
pub(super) fn character_level(
    skills: &SkillsAndClasses,
    levels: &CharacterSkills,
    name: &str,
) -> Option<FormulaLevel> {
    let id = skills.skill_named(name)?.id;
    let skill = levels.class.iter().find(|skill| skill.skill_id == id);
    Some(skill.map_or(NO_LEVEL, |skill| FormulaLevel {
        base: skill.level.base,
        with_items: skill.level.with_items,
    }))
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use d2r_game_data::codec_tables::CodecTables;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::language::Language;
    use d2r_game_data::mercenaries::Mercenaries;
    use d2r_game_data::skill_effects::SkillEffects;
    use d2r_game_data::skills_and_classes::SkillsAndClasses;
    use d2r_game_data::txt_table::TxtTable;
    use d2r_save::character::{Character, FIXED_POINT, read_d2s};
    use d2r_save::item;
    use d2r_test_tag::tag;

    use super::AuraOrigin::{Item, Mercenary, MercenaryItem, Own};
    use super::{
        AuraChoice, AuraOrigin, AvailableAura, SHEET_STATS, Wearer, active_auras, available_auras,
        available_mercenary_auras, character_level, helps_allies, permanent_bonuses, totals_of,
    };
    use crate::placement::attributes::{StatTotals, WeaponSet};
    use crate::statistics::skills::{CharacterSkill, CharacterSkills, character_skills};
    use crate::statistics::with_skills::{character_with_skills, mercenary_with_skills};
    use crate::statistics::{SkillLevel, Source};

    const MIGHT: i32 = 98;
    /// A barbarian of Harrogath (`hireling.txt`).
    const BARBARIAN_MERCENARY: u16 = 24;
    const RESIST_FIRE: i32 = 100;
    const RESIST_COLD: i32 = 105;
    const HOLY_FIRE: i32 = 102;
    const THORNS: i32 = 103;
    const DEFIANCE: i32 = 104;
    const BLESSED_AIM: i32 = 108;
    const RESIST_LIGHTNING: i32 = 110;
    const CONCENTRATION: i32 = 113;
    const HOLY_FREEZE: i32 = 114;
    const VIGOR: i32 = 115;
    const HOLY_SHOCK: i32 = 118;
    const MEDITATION: i32 = 120;
    const FANATICISM: i32 = 122;
    const SALVATION: i32 = 125;

    /// Identifier of `item_aura` (`itemstatcost.txt`), the skill in its parameter.
    const ITEM_AURA: i32 = 151;

    /// The reference saves (`backend/testdata/saves/`).
    macro_rules! reference {
        ($name:literal) => {
            read_d2s(include_bytes!(concat!(
                "../../../../testdata/saves/",
                $name,
                ".d2s"
            )))
            .expect("a reference save")
        };
    }

    /// The totals of the statistics named in `stats`.
    fn totals(stats: &[(&str, i64)]) -> StatTotals {
        let tables = CodecTables::game(GameKind::Warlock);
        let id = |stat| tables.stat_id(stat).expect("a stat of the game");
        stats
            .iter()
            .map(|&(stat, value)| (id(stat), value))
            .collect()
    }

    /// An aura as the tests read it: its skill, its origin, its level and what it gives.
    type Shown = (i32, AuraOrigin, i64, StatTotals);

    fn shown(auras: &[AvailableAura]) -> Vec<Shown> {
        auras
            .iter()
            .map(|aura| {
                (
                    aura.skill_id,
                    aura.origin,
                    aura.level.with_items,
                    aura.totals.clone(),
                )
            })
            .collect()
    }

    /// The auras that can act on `character` with `weapon_set`, the same in both kinds of
    /// game.
    fn available(character: &Character, weapon_set: WeaponSet) -> Vec<Shown> {
        let choice = AuraChoice::default();
        let auras = shown(&available_auras(
            GameKind::Warlock,
            character,
            weapon_set,
            &choice,
        ));
        assert_eq!(
            shown(&available_auras(
                GameKind::Expansion,
                character,
                weapon_set,
                &choice
            )),
            auras
        );
        auras
    }

    fn aura(skill_id: i32, origin: AuraOrigin, level: i64, stats: &[(&str, i64)]) -> Shown {
        (skill_id, origin, level, totals(stats))
    }

    /// Every row of `skills.txt` marked as an aura, by identifier.
    fn auras_of_the_game(kind: GameKind) -> Vec<(i32, &'static SkillEffects)> {
        let skills = SkillsAndClasses::game(kind);
        (0..1000)
            .filter_map(|id| Some((id, skills.skill_effects(id)?)))
            .filter(|(_, effects)| effects.aura)
            .collect()
    }

    /// A new aura of the game shows here.
    #[tag(integration)]
    #[test]
    fn the_auras_that_help_the_allies_are_these() {
        // the Paladin's, without Holy Fire, Holy Freeze, Holy Shock, Sanctuary, Conviction and
        // Redemption, then the spirits of the Druid
        let expansion = [
            98, 99, 100, 103, 104, 105, 108, 109, 110, 113, 115, 120, 122, 125, 296, 297, 298,
        ];
        // Tainted Resist Fire and HeraldThorns, of monsters
        let warlock = [&expansion[..], &[420, 428]].concat();
        for (kind, table, expected) in [
            (
                GameKind::Expansion,
                include_str!("../../../d2r-game-data/donnees/excel/expansion/skills.txt"),
                &expansion[..],
            ),
            (
                GameKind::Warlock,
                include_str!(
                    "../../../d2r-game-data/donnees/excel/reign-of-the-warlock/skills.txt"
                ),
                &warlock,
            ),
        ] {
            let helping: Vec<i32> = auras_of_the_game(kind)
                .into_iter()
                .filter(|(_, effects)| helps_allies(effects))
                .map(|(id, _)| id)
                .collect();
            assert_eq!(helping, expected, "{kind:?}");
            // the column `srvdofunc` tells the same auras apart
            let table = TxtTable::parse(table);
            let mut by_function: Vec<i32> = (0..table.size())
                .filter(|&row| table.get(row, "aura") == "1")
                .filter(|&row| table.get(row, "srvdofunc") == "65")
                .map(|row| table.get_int(row, "*Id"))
                .collect();
            by_function.sort_unstable();
            assert_eq!(by_function, expected, "{kind:?}");
        }
    }

    /// The statistics of the auras that no value of the sheet counts. A new one shows here.
    #[tag(unit)]
    #[test]
    fn the_statistics_of_the_auras_that_are_left_out_are_these() {
        for (kind, more) in [
            (GameKind::Expansion, &[][..]),
            (GameKind::Warlock, &[(428, "missile_thorns_percent")][..]),
        ] {
            let mut left_out = Vec::new();
            for (id, effects) in auras_of_the_game(kind) {
                let shared = effects.aura_stats.iter().filter(|_| helps_allies(effects));
                let own = effects
                    .passive_stats
                    .iter()
                    .filter(|_| effects.passive_state.is_empty());
                for line in shared.chain(own) {
                    if !SHEET_STATS.contains(&line.stat.as_str()) {
                        left_out.push((id, line.stat.as_str()));
                    }
                }
            }
            let expected = [
                (99, "hitpoints"),
                (103, "thorns_percent"),
                (109, "item_poisonlengthresist"),
                (109, "hitpoints"),
                (113, "skill_concentration"),
                (119, "item_undeaddamage_percent"),
                (119, "item_undead_tohit"),
                (119, "skill_bypass_undead"),
                (120, "hitpoints"),
            ];
            assert_eq!(left_out, [&expected[..], more].concat(), "{kind:?}");
        }
    }

    /// The code reads one skill of a mercenary, `Skill2`: no other one is an aura nor a passive
    /// skill. Iron Skin is the only passive skill.
    #[tag(integration)]
    #[test]
    fn the_aura_or_the_passive_skill_of_a_mercenary_is_always_its_second_skill() {
        for (kind, table) in [
            (
                GameKind::Expansion,
                include_str!("../../../d2r-game-data/donnees/excel/expansion/hireling.txt"),
            ),
            (
                GameKind::Warlock,
                include_str!(
                    "../../../d2r-game-data/donnees/excel/reign-of-the-warlock/hireling.txt"
                ),
            ),
        ] {
            let skills = SkillsAndClasses::game(kind);
            let effects_of = |name: &str| {
                let skill = skills.skill_named(name)?;
                skills.skill_effects(skill.id)
            };
            let is_aura = |name: &str| effects_of(name).is_some_and(|effects| effects.aura);
            let is_passive = |name: &str| effects_of(name).is_some_and(|effects| effects.passive);
            let table = TxtTable::parse(table);
            let with_an_aura: Vec<u8> = (1..=6)
                .filter(|number| {
                    let column = format!("Skill{number}");
                    (0..table.size()).any(|row| is_aura(table.get(row, &column)))
                })
                .collect();
            assert_eq!(with_an_aura, [2], "{kind:?}");
            let passives: BTreeSet<(u8, &str)> = (1..=6)
                .flat_map(|number| (0..table.size()).map(move |row| (number, row)))
                .map(|(number, row)| (number, table.get(row, &format!("Skill{number}"))))
                .filter(|(_, name)| is_passive(name))
                .collect();
            let passives: Vec<_> = passives.into_iter().collect();
            assert_eq!(passives, [(2, "Iron Skin")], "{kind:?}");
        }
    }

    /// Baltazar, a Paladin. His Prayer and his Cleansing of level 1 give nothing that the sheet
    /// shows, nor does the Holy Freeze of his mercenary.
    #[tag(integration)]
    #[test]
    fn the_auras_of_the_reference_paladin_baltazar() {
        for weapon_set in [WeaponSet::First, WeaponSet::Second] {
            assert_eq!(
                available(&reference!("Baltazar"), weapon_set),
                [
                    aura(MIGHT, Own, 1, &[("damagepercent", 40)]),
                    aura(DEFIANCE, Own, 1, &[("skill_armor_percent", 70)]),
                    // 75 + 19 × 15, without the 20 × 5 that he keeps under any aura
                    aura(BLESSED_AIM, Own, 20, &[("item_tohit_percent", 360)]),
                    // 60 + 19 × 15
                    aura(CONCENTRATION, Own, 20, &[("damagepercent", 345)]),
                    // 50 + 19 × 25
                    aura(
                        VIGOR,
                        Own,
                        20,
                        // 7 + 43 × 84 / 100
                        &[
                            ("staminarecoverybonus", 525),
                            ("skill_staminapercent", 525),
                            ("velocitypercent", 43)
                        ]
                    ),
                ]
            );
        }
    }

    /// Qarom, a Paladin with 20 points in Resist Fire and in Salvation: the synergies of Holy
    /// Fire, 20 × 21 + 20 × 10 = 620 %. His weapon set II raises his skills more than the set I.
    #[tag(integration)]
    #[test]
    fn the_auras_of_the_reference_paladin_qarom_with_his_weapon_set() {
        assert_eq!(
            available(&reference!("Qarom"), WeaponSet::Second),
            [
                // 40 + 11 × 10
                aura(MIGHT, Own, 12, &[("damagepercent", 150)]),
                // 35 + 115 × 88 / 100, and 1 per point for the maximum
                aura(
                    RESIST_FIRE,
                    Own,
                    25,
                    &[("fireresist", 136), ("maxfireresist", 20)]
                ),
                // 143 and 177 halves × 720 % × 6
                aura(
                    HOLY_FIRE,
                    Own,
                    31,
                    &[("firemindam", 3088), ("firemaxdam", 3823)]
                ),
                // 50 + 70 × 88 / 100
                aura(
                    SALVATION,
                    Own,
                    25,
                    &[
                        ("fireresist", 111),
                        ("coldresist", 111),
                        ("lightresist", 111)
                    ]
                ),
                // 40 + 15 × 10
                aura(MIGHT, Mercenary, 16, &[("damagepercent", 190)]),
            ]
        );
        let first = available(&reference!("Qarom"), WeaponSet::First);
        let levels: Vec<(i32, i64)> = first.iter().map(|aura| (aura.0, aura.2)).collect();
        assert_eq!(
            levels,
            [
                (MIGHT, 10),
                (RESIST_FIRE, 23),
                (HOLY_FIRE, 29),
                (SALVATION, 23),
                (MIGHT, 16)
            ]
        );
    }

    /// Clood, a Paladin with a point in most auras: Prayer, Cleansing, Sanctuary, Conviction
    /// and Redemption are not among them.
    #[tag(integration)]
    #[test]
    fn the_auras_of_the_reference_paladin_clood() {
        let auras = available(&reference!("Clood"), WeaponSet::First);
        let ids: Vec<i32> = auras.iter().map(|aura| aura.0).collect();
        assert_eq!(
            ids,
            [
                MIGHT,
                RESIST_FIRE,
                HOLY_FIRE,
                THORNS,
                DEFIANCE,
                RESIST_LIGHTNING,
                HOLY_FREEZE,
                VIGOR,
                HOLY_SHOCK
            ]
        );
        // level 3: 4 + 2 × 4
        assert_eq!(auras[3].3, totals(&[("item_attackertakesdamage", 12)]));
        // its slow of the enemies is not a statistic of the bearer: (2 + 2 × 1) × 5, (3 + 2 × 1)
        // × 5
        assert_eq!(
            auras[6].3,
            totals(&[("coldmindam", 20), ("coldmaxdam", 25)])
        );
        // 6 points in Resist Lightning: 176 × 172 % × 6
        assert_eq!(
            auras[8].3,
            totals(&[("lightmindam", 1), ("lightmaxdam", 1816)])
        );
    }

    /// Valhara, an Amazon: Fanaticism 1 on the weapon of her set II, the Might of her
    /// mercenary and the Concentration of its Pride.
    #[tag(integration)]
    #[test]
    fn the_auras_of_the_items_and_of_the_mercenary_of_the_reference_amazon_valhara() {
        let of_the_mercenary = [
            // 40 + 17 × 10
            aura(MIGHT, Mercenary, 18, &[("damagepercent", 210)]),
            aura(CONCENTRATION, MercenaryItem, 20, &[("damagepercent", 345)]),
        ];
        let valhara = reference!("Valhara");
        assert_eq!(available(&valhara, WeaponSet::First), of_the_mercenary);
        // the damage of the bearer, 50, not the one of the allies, 25, nor the sum of both
        let fanaticism = aura(
            FANATICISM,
            Item,
            1,
            // 10 + 30 × 15 / 100
            &[
                ("item_tohit_percent", 40),
                ("damagepercent", 50),
                ("attackrate", 14),
            ],
        );
        assert_eq!(
            available(&valhara, WeaponSet::Second),
            [&[fanaticism], &of_the_mercenary[..]].concat()
        );
    }

    /// The Prayer of the mercenary of Ilda is not offered, the Meditation of its Insight is.
    /// Lydia has the Might of her mercenary. Picsou, a Barbarian, has Blade Mastery, marked as
    /// an aura, and a mercenary with Holy Freeze.
    #[tag(integration)]
    #[test]
    fn the_auras_of_the_reference_characters_without_auras_of_their_own() {
        // 300 + 11 × 25
        assert_eq!(
            available(&reference!("Ilda"), WeaponSet::First),
            [aura(
                MEDITATION,
                MercenaryItem,
                12,
                &[("manarecoverybonus", 575)]
            )]
        );
        assert_eq!(
            available(&reference!("Lydia"), WeaponSet::First),
            [aura(MIGHT, Mercenary, 19, &[("damagepercent", 220)])]
        );
        assert_eq!(available(&reference!("Picsou"), WeaponSet::First), []);
        assert_eq!(available(&Character::default(), WeaponSet::First), []);
    }

    #[tag(integration)]
    #[test]
    fn the_level_of_an_aura_names_the_items_that_give_it() {
        let choice = AuraChoice::default();
        let valhara = reference!("Valhara");
        let auras = available_auras(GameKind::Warlock, &valhara, WeaponSet::Second, &choice);
        let sources: Vec<Vec<Source>> = auras
            .iter()
            .map(|aura| {
                let detail = aura.level.detail.iter();
                detail.map(|part| part.source.clone()).collect()
            })
            .collect();
        assert_eq!(
            sources,
            [
                vec![Source::Item { index: 40 }],
                vec![Source::Base],
                vec![Source::Item { index: 1 }]
            ]
        );
    }

    /// The Might of the mercenary of Lydia, level 19, and the one that a ring gives to her: an active
    /// Battle Command raises both, on her list and on that of her mercenary. It does not raise the
    /// aura of an item.
    #[tag(integration)]
    #[test]
    fn battle_command_raises_the_auras_that_come_from_a_skill() {
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        let command = skills.skill_named("Battle Command").expect("a skill").id;
        // `item_nonclassskill`
        const OTHER_SKILL: i32 = 97;
        let stat = |(id, layer, value)| ItemStat { id, layer, value };
        let given = [
            (OTHER_SKILL, command, 1),
            (OTHER_SKILL, MIGHT, 3),
            (ITEM_AURA, DEFIANCE, 5),
        ];
        let mut lydia = reference!("Lydia");
        lydia.items.push(item::Item {
            code: "rin".to_owned(),
            stats: given.map(stat).to_vec(),
            mode: item::Mode::Equipped,
            body_location: 6,
            ..item::Item::new(0)
        });
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let levels = |timed: &[i32]| {
                let choice = AuraChoice {
                    timed: timed.iter().copied().map(Into::into).collect(),
                    ..AuraChoice::default()
                };
                [
                    available_auras(kind, &lydia, WeaponSet::First, &choice),
                    available_mercenary_auras(kind, &lydia, WeaponSet::First, &choice),
                ]
                .map(|auras| {
                    let auras = auras.into_iter();
                    let levels = auras.map(|aura| (aura.origin, aura.level.with_items));
                    BTreeMap::from_iter(levels)
                })
            };
            let of = |own, item, mercenary| {
                let levels = [(Own, own), (Item, item), (Mercenary, mercenary)];
                [BTreeMap::from(levels), BTreeMap::from(levels)]
            };
            // the ring gives 3 levels, another of her items one
            assert_eq!(levels(&[]), of(4, 5, 19));
            assert_eq!(levels(&[command]), of(5, 5, 20));
        }
    }

    /// Every aura of the game, given by an item of the character then of its mercenary: it is among
    /// the auras of a wearer when it changes a value of its sheet, and only then. A wearer that has
    /// no sheet, the mercenary of a character without one, has no aura.
    #[tag(unit)]
    #[test]
    fn an_aura_is_available_to_a_wearer_when_it_changes_a_value_of_its_sheet() {
        const LEVEL: i32 = 20;
        let changing = |kind, bearer: AuraOrigin, wearer: Wearer, hired: bool| {
            let mut names = BTreeSet::new();
            for (skill_id, _) in auras_of_the_game(kind) {
                let ring = item::Item {
                    code: "rin".to_owned(),
                    stats: vec![ItemStat {
                        id: ITEM_AURA,
                        layer: skill_id,
                        value: LEVEL,
                    }],
                    mode: item::Mode::Equipped,
                    body_location: 6,
                    ..item::Item::new(0)
                };
                // a barbarian mercenary: it has no aura of its own
                let experience = Mercenaries::game(kind).level_experience(BARBARIAN_MERCENARY, 80);
                let mut character = Character {
                    level: 80,
                    dexterity: 100,
                    max_life: 500 * FIXED_POINT,
                    max_stamina: 500 * FIXED_POINT,
                    has_mercenary: hired,
                    mercenary_type: hired.then_some(BARBARIAN_MERCENARY),
                    mercenary_experience: experience
                        .filter(|_| hired)
                        .and_then(|points| u32::try_from(points).ok()),
                    ..Character::default()
                };
                match bearer {
                    Item => character.items.push(ring),
                    _ => character.merc_items.push(ring),
                }
                let set = WeaponSet::First;
                let choice = |others: &[(AuraOrigin, i32)]| AuraChoice {
                    others: others.iter().copied().collect(),
                    ..AuraChoice::default()
                };
                let values = |choice: &AuraChoice| match wearer {
                    Wearer::Character => {
                        character_with_skills(kind, &character, set, choice, Language::En)
                    }
                    Wearer::Mercenary => {
                        mercenary_with_skills(kind, &character, set, choice, Language::En)
                    }
                };
                let available = match wearer {
                    Wearer::Character => available_auras,
                    Wearer::Mercenary => available_mercenary_auras,
                }(kind, &character, set, &AuraChoice::default());
                let is_available = available.iter().any(|aura| aura.skill_id == skill_id);
                let changes = values(&choice(&[(bearer, skill_id)])) != values(&choice(&[]));
                let name = &SkillsAndClasses::game(kind)
                    .skill(skill_id)
                    .expect("named")
                    .skill;
                assert_eq!(is_available, changes, "{kind:?}, {name}, {bearer:?}");
                if changes {
                    names.insert(name.as_str());
                }
            }
            names
        };
        let without = |all: &BTreeSet<&'static str>, some: &BTreeSet<&'static str>| {
            Vec::from_iter(all.difference(some).copied())
        };
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            // the damage of these three auras is for their bearer alone, and a mercenary has no mana
            let of_the_bearer = [
                "Holy Fire",
                "Holy Freeze",
                "Holy Shock",
                "MonHolyFire",
                "MonHolyFreeze",
                "MonHolyShock",
            ];
            let character = changing(kind, Item, Wearer::Character, true);
            let mercenary = changing(kind, Item, Wearer::Mercenary, true);
            let mut only_the_character = without(&character, &mercenary);
            only_the_character.retain(|name| *name != "Meditation");
            assert_eq!(only_the_character, of_the_bearer);
            assert!(!mercenary.contains("Meditation"));
            assert_eq!(without(&mercenary, &character), [""; 0]);
            let mercenary = changing(kind, MercenaryItem, Wearer::Mercenary, true);
            let character = changing(kind, MercenaryItem, Wearer::Character, true);
            assert_eq!(without(&mercenary, &character), of_the_bearer);
            assert_eq!(without(&character, &mercenary), ["Meditation"]);
            let none = changing(kind, Item, Wearer::Mercenary, false);
            assert_eq!(none, BTreeSet::new());
        }
    }

    /// An aura that goes on a button counts, whoever has the skill: a scepter that raises
    /// Concentration gives it to a Paladin without a point in it, and an item can give it to
    /// another class.
    #[tag(unit)]
    #[test]
    fn an_aura_that_items_give_as_a_skill_is_an_aura_of_the_character() {
        // `item_nonclassskill` and `item_singleskill`
        const ANY_CLASS_SKILL: i32 = 97;
        const SINGLE_SKILL: i32 = 107;
        let with = |class_id, stat, skill_id| {
            let stat = ItemStat {
                id: stat,
                layer: skill_id,
                value: 3,
            };
            let ring = item::Item {
                code: "rin".to_owned(),
                stats: vec![stat],
                mode: item::Mode::Equipped,
                body_location: 6,
                ..item::Item::new(0)
            };
            let character = Character {
                class_id,
                level: 90,
                items: vec![ring],
                ..Character::default()
            };
            available(&character, WeaponSet::First)
        };
        // 60 + 2 × 15
        let concentration = [aura(CONCENTRATION, Own, 3, &[("damagepercent", 90)])];
        let [amazon, paladin] = [0, 3];
        assert_eq!(with(paladin, SINGLE_SKILL, CONCENTRATION), concentration);
        assert_eq!(with(amazon, ANY_CLASS_SKILL, CONCENTRATION), concentration);
        // the bonus to a skill of another class gives nothing
        assert_eq!(with(amazon, SINGLE_SKILL, CONCENTRATION), []);
    }

    /// A bearer gets the damage of its Holy aura and the full damage of its Fanaticism. An ally
    /// gets nothing of the first and half of the second.
    #[tag(unit)]
    #[test]
    fn an_aura_gives_more_to_its_bearer_than_to_its_allies() {
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        let given = |skill_id, is_bearer| {
            let effects = skills.skill_effects(skill_id).expect("a skill");
            totals_of(
                CodecTables::game(GameKind::Warlock),
                effects,
                &SkillLevel {
                    with_items: 1,
                    ..SkillLevel::default()
                },
                is_bearer,
                &|_| Some(super::NO_LEVEL),
                0,
            )
        };
        assert_eq!(
            given(HOLY_FIRE, true),
            totals(&[("firemindam", 6), ("firemaxdam", 18)])
        );
        assert_eq!(given(HOLY_FIRE, false), StatTotals::default());
        assert_eq!(
            given(FANATICISM, true),
            totals(&[
                ("item_tohit_percent", 40),
                ("damagepercent", 50),
                ("attackrate", 14)
            ])
        );
        assert_eq!(
            given(FANATICISM, false),
            totals(&[
                ("item_tohit_percent", 40),
                ("damagepercent", 25),
                ("attackrate", 14)
            ])
        );
        // without a point, the maximum resistance stays the same: no total at 0
        assert_eq!(given(RESIST_FIRE, true), totals(&[("fireresist", 52)]));
    }

    /// Qarom has 20 points in Resist Fire: they raise the maximum resistance of his own aura, not
    /// that of an aura on an item of his mercenary.
    #[tag(integration)]
    #[test]
    fn the_points_of_the_character_do_not_count_for_an_aura_of_its_mercenary() {
        let mut qarom = reference!("Qarom");
        qarom.merc_items = vec![item::Item {
            code: "cap".to_owned(),
            stats: vec![ItemStat {
                id: ITEM_AURA,
                layer: RESIST_FIRE,
                value: 20,
            }],
            mode: item::Mode::Equipped,
            body_location: 1,
            ..item::Item::new(0)
        }];
        // 35 + 115 × 84 / 100
        assert_eq!(
            available(&qarom, WeaponSet::First).last(),
            Some(&aura(
                RESIST_FIRE,
                MercenaryItem,
                20,
                &[("fireresist", 131)]
            ))
        );
    }

    /// Baltazar has 20 points in Blessed Aim, Qarom 20 in Resist Fire, Clood 6 in Resist
    /// Fire and in Resist Lightning. Valhara has none.
    #[tag(integration)]
    #[test]
    fn some_auras_give_a_statistic_all_the_time_by_the_points_of_the_character() {
        let given = |character: &Character| {
            let [first, other] = [GameKind::Warlock, GameKind::Expansion].map(|kind| {
                let skills = SkillsAndClasses::game(kind);
                let levels = character_skills(kind, skills, character, WeaponSet::First);
                permanent_bonuses(CodecTables::game(kind), skills, &levels, &[])
            });
            assert_eq!(first, other);
            first
        };
        let source = |skill_id, level, points| Source::PassiveAura {
            skill_id,
            level,
            points,
        };
        assert_eq!(
            given(&reference!("Baltazar")),
            [(
                source(BLESSED_AIM, 20, 20),
                totals(&[("item_tohit_percent", 100)])
            )]
        );
        // the items raise the level, not the points
        assert_eq!(
            given(&reference!("Qarom")),
            [(
                source(RESIST_FIRE, 23, 20),
                totals(&[("maxfireresist", 10)])
            )]
        );
        let mut clood = reference!("Clood");
        let lightning = (
            source(RESIST_LIGHTNING, 8, 6),
            totals(&[("maxlightresist", 3)]),
        );
        assert_eq!(
            given(&clood),
            [
                (source(RESIST_FIRE, 8, 6), totals(&[("maxfireresist", 3)])),
                lightning.clone()
            ]
        );
        // half a point of maximum resistance is nothing
        let ids = SkillsAndClasses::game(GameKind::Warlock).class_skill_ids(clood.class_id);
        let fire = ids.iter().position(|&id| id == RESIST_FIRE);
        clood.skills[fire.expect("a skill of the class")] = 1;
        assert_eq!(given(&clood), [lightning]);
        // Blade Mastery, marked as an aura too, is a passive skill
        for character in [reference!("Valhara"), reference!("Picsou")] {
            assert_eq!(given(&character), []);
        }
    }

    /// Read in the game, on the tooltips of the skills of Baltazar, Qarom and Clood: what an aura
    /// gives when it is active, then all the time, at a level reached with these points. The
    /// sheet of the game rounds a half point down.
    #[tag(unit)]
    #[test]
    fn the_auras_give_what_the_tooltips_of_the_game_show() {
        for (skill_id, points, level, active, passive) in [
            (
                BLESSED_AIM,
                20,
                20,
                totals(&[("item_tohit_percent", 360)]),
                totals(&[("item_tohit_percent", 100)]),
            ),
            (
                RESIST_FIRE,
                6,
                8,
                totals(&[("fireresist", 106), ("maxfireresist", 6)]),
                totals(&[("maxfireresist", 3)]),
            ),
            (
                RESIST_FIRE,
                20,
                23,
                totals(&[("fireresist", 135), ("maxfireresist", 20)]),
                totals(&[("maxfireresist", 10)]),
            ),
            (
                RESIST_LIGHTNING,
                6,
                8,
                totals(&[("lightresist", 106), ("maxlightresist", 6)]),
                totals(&[("maxlightresist", 3)]),
            ),
            // the maximum follows the points, not the level; the tooltip writes 3.5 and 0.5
            (
                RESIST_FIRE,
                6,
                9,
                totals(&[("fireresist", 110), ("maxfireresist", 6)]),
                totals(&[("maxfireresist", 3)]),
            ),
            (
                RESIST_FIRE,
                7,
                9,
                totals(&[("fireresist", 110), ("maxfireresist", 7)]),
                totals(&[("maxfireresist", 3)]),
            ),
            (
                RESIST_FIRE,
                7,
                10,
                totals(&[("fireresist", 113), ("maxfireresist", 7)]),
                totals(&[("maxfireresist", 3)]),
            ),
            (
                RESIST_COLD,
                1,
                1,
                totals(&[("coldresist", 52), ("maxcoldresist", 1)]),
                StatTotals::default(),
            ),
            (
                SALVATION,
                20,
                23,
                totals(&[
                    ("fireresist", 110),
                    ("coldresist", 110),
                    ("lightresist", 110),
                ]),
                StatTotals::default(),
            ),
        ] {
            let tables = CodecTables::game(GameKind::Warlock);
            let skills = SkillsAndClasses::game(GameKind::Warlock);
            let level = SkillLevel {
                base: points,
                with_items: level,
                detail: Vec::new(),
            };
            let levels = CharacterSkills {
                class: vec![CharacterSkill {
                    skill_id,
                    level: level.clone(),
                }],
                ..CharacterSkills::default()
            };
            let effects = skills.skill_effects(skill_id).expect("an aura");
            let level_of = |name: &str| character_level(skills, &levels, name);
            assert_eq!(
                totals_of(tables, effects, &level, true, &level_of, 0),
                active
            );
            let permanent = permanent_bonuses(tables, skills, &levels, &[]);
            let permanent: Vec<StatTotals> =
                permanent.into_iter().map(|(_, given)| given).collect();
            let expected: Vec<StatTotals> = (passive != StatTotals::default())
                .then_some(passive)
                .into_iter()
                .collect();
            assert_eq!(permanent, expected, "{skill_id}");
        }
    }

    /// An aura of `skill_id` at `level`, that gives `damage` in percent.
    fn made(skill_id: i32, origin: AuraOrigin, level: i64, damage: i64) -> AvailableAura {
        AvailableAura {
            skill_id,
            origin,
            level: SkillLevel {
                with_items: level,
                ..SkillLevel::default()
            },
            totals: totals(&[("damagepercent", damage)]),
        }
    }

    #[tag(unit)]
    #[test]
    fn only_the_auras_of_the_choice_are_active() {
        let auras = [
            made(MIGHT, Own, 1, 40),
            made(CONCENTRATION, Own, 1, 60),
            made(FANATICISM, Item, 1, 50),
            made(THORNS, MercenaryItem, 1, 1),
        ];
        let active = |own, others: &[(AuraOrigin, i32)]| {
            let choice = AuraChoice {
                own: [own, None],
                others: others.iter().copied().collect(),
                ..AuraChoice::default()
            };
            active_auras(&auras, &choice, WeaponSet::First)
                .iter()
                .map(|aura| (aura.origin, aura.skill_id))
                .collect::<Vec<_>>()
        };
        assert_eq!(active(None, &[]), []);
        assert_eq!(active(Some(CONCENTRATION), &[]), [(Own, CONCENTRATION)]);
        assert_eq!(
            active(Some(MIGHT), &[(MercenaryItem, THORNS), (Item, FANATICISM)]),
            [(Own, MIGHT), (Item, FANATICISM), (MercenaryItem, THORNS)]
        );
        // an own aura is only switched on as such, an aura nobody has does nothing
        assert_eq!(
            active(Some(VIGOR), &[(Own, MIGHT), (Mercenary, FANATICISM)]),
            []
        );
    }

    #[tag(unit)]
    #[test]
    fn each_weapon_set_has_its_own_aura_of_the_character_and_the_same_other_auras() {
        let auras = [
            made(MIGHT, Own, 1, 40),
            made(CONCENTRATION, Own, 1, 60),
            made(FANATICISM, Item, 1, 50),
        ];
        let choice = AuraChoice {
            own: [Some(CONCENTRATION), Some(MIGHT)],
            others: [(Item, FANATICISM)].into(),
            ..AuraChoice::default()
        };
        let active = |weapon_set| {
            let active = active_auras(&auras, &choice, weapon_set);
            active.iter().map(|aura| aura.skill_id).collect::<Vec<_>>()
        };
        assert_eq!(active(WeaponSet::First), [CONCENTRATION, FANATICISM]);
        assert_eq!(active(WeaponSet::Second), [MIGHT, FANATICISM]);
    }

    #[tag(unit)]
    #[test]
    fn by_default_every_aura_is_active_but_those_of_the_character_itself() {
        let auras = [
            made(MIGHT, Own, 1, 40),
            made(FANATICISM, Item, 1, 50),
            made(MIGHT, Mercenary, 16, 190),
            made(THORNS, MercenaryItem, 1, 1),
        ];
        let choice = AuraChoice {
            own: [None; 2],
            others: [
                (Item, FANATICISM),
                (Mercenary, MIGHT),
                (MercenaryItem, THORNS),
            ]
            .into(),
            ..AuraChoice::default()
        };
        assert_eq!(AuraChoice::by_default(&auras), choice);
        assert_eq!(AuraChoice::by_default(&auras[..1]), AuraChoice::default());
    }

    #[tag(unit)]
    #[test]
    fn the_same_aura_acts_once_at_its_highest_level() {
        let kept = |levels: [i64; 3]| {
            let auras = [
                made(MIGHT, Own, levels[0], 0),
                made(MIGHT, Mercenary, levels[1], 0),
                made(MIGHT, MercenaryItem, levels[2], 0),
            ];
            let choice = AuraChoice {
                own: [None, Some(MIGHT)],
                others: [(Mercenary, MIGHT), (MercenaryItem, MIGHT)].into(),
                ..AuraChoice::default()
            };
            active_auras(&auras, &choice, WeaponSet::Second)
                .iter()
                .map(|aura| (aura.origin, aura.level.with_items))
                .collect::<Vec<_>>()
        };
        assert_eq!(kept([1, 16, 3]), [(Mercenary, 16)]);
        assert_eq!(kept([20, 16, 3]), [(Own, 20)]);
        assert_eq!(kept([1, 16, 17]), [(MercenaryItem, 17)]);
        // at the same level, that of the bearer first
        assert_eq!(kept([16, 16, 16]), [(Own, 16)]);
    }
}
