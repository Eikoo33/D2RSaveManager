//! What a skill gives to the statistics (`skills.txt`): its parameters, and the statistics with
//! their formulas ([`skill_formulas`](crate::skill_formulas)).

use d2r_save::txt_table::TxtTable;

use crate::skill_formulas::{DamageByLevel, ElementalDamage, FormulaLevel, SkillNumbers, evaluate};

/// Number of the parameters of a skill (`Param1`, `Param2`…).
const PARAM_COUNT: usize = 20;
/// Number of the formulas that the other formulas of a skill can use (`calc1`, `calc2`…).
const CALC_COUNT: usize = 10;
/// Number of the passive statistics of a skill (`passivestat1`, `passivestat2`…).
const PASSIVE_STAT_COUNT: usize = 14;
/// Number of the statistics of an aura (`aurastat1`, `aurastat2`…).
const AURA_STAT_COUNT: usize = 6;

/// What a skill gives to the statistics of the one who has it.
#[derive(Debug, PartialEq, Eq)]
pub struct SkillEffects {
    /// The numbers its formulas use, 0 for an empty cell: its parameters (`Param1` to
    /// `Param20`), its attack rating, its elemental damage and its numbered formulas (`calc1` to
    /// `calc10`).
    pub numbers: SkillNumbers,
    /// Whether it is a passive skill (`passive`).
    pub passive: bool,
    /// Its passive state (`passivestate`), empty without one.
    pub passive_state: String,
    /// The item type that its passive statistics ask for (`passiveitype`), empty for any.
    pub passive_item_type: String,
    /// The number of weapons that its passive statistics ask for (`passivereqweaponcount`), 0
    /// for any.
    pub passive_weapon_count: u32,
    /// Its passive statistics (`passivestat1` to `passivestat14`), in the order of the columns.
    pub passive_stats: Vec<StatFormula>,
    /// Whether the table marks it as an aura (`aura`). Three weapon masteries of the
    /// Barbarian and some skills of no class are marked too.
    pub aura: bool,
    /// The state of those its aura reaches (`aurastate`), empty without one.
    pub aura_state: String,
    /// The bits that tell whom its aura reaches (`aurafilter`), 0 if empty.
    pub aura_filter: u32,
    /// The statistics its aura gives (`aurastat1` to `aurastat6`), in the order of the columns.
    pub aura_stats: Vec<StatFormula>,
    /// Its physical damage, without the one of the weapon.
    pub physical: PhysicalDamage,
    /// The length of its elemental damage (`ELen`, `ELevLen1` to `ELevLen3`), in frames.
    pub element_length: DamageByLevel,
    /// The share of the damage of the weapon that it deals (`SrcDam`), in 128ths, 0 for a skill
    /// that does not use the weapon.
    pub weapon_share: i64,
}

/// The physical damage of a skill, in the unit of [`ElementalDamage::hit_shift`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PhysicalDamage {
    /// The minimum (`MinDam`, `MinLevDam1` to `MinLevDam5`).
    pub min: DamageByLevel,
    /// The maximum (`MaxDam`, `MaxLevDam1` to `MaxLevDam5`).
    pub max: DamageByLevel,
    /// The formula of the percentage that other skills add (`DmgSymPerCalc`), empty without one.
    pub synergy: String,
}

/// A statistic that a skill gives, with the formula of its value.
#[derive(Debug, PartialEq, Eq)]
pub struct StatFormula {
    /// The name of the statistic (`Stat` of `itemstatcost.txt`).
    pub stat: String,
    /// The formula of its value, without the double quotes the table may put around it. Empty
    /// when the table gives none.
    pub formula: String,
}

impl SkillEffects {
    /// Reads row `row` of `skills.txt`.
    pub(crate) fn read(table: &TxtTable, row: usize) -> SkillEffects {
        SkillEffects {
            numbers: SkillNumbers {
                params: (1..=PARAM_COUNT)
                    .map(|number| table.get_number(row, &format!("Param{number}")))
                    .collect(),
                to_hit: table.get(row, "ToHitCalc").is_empty().then(|| {
                    (
                        table.get_number(row, "ToHit"),
                        table.get_number(row, "LevToHit"),
                    )
                }),
                damage: ElementalDamage {
                    min: damage(table, row, "EMin", "EMinLev"),
                    max: damage(table, row, "EMax", "EMaxLev"),
                    hit_shift: table.get_number(row, "HitShift"),
                    synergy: formula(table, row, "EDmgSymPerCalc"),
                },
                calcs: (1..=CALC_COUNT)
                    .map(|number| formula(table, row, &format!("calc{number}")))
                    .collect(),
            },
            passive: table.get(row, "passive") == "1",
            passive_state: table.get(row, "passivestate").to_owned(),
            passive_item_type: table.get(row, "passiveitype").to_owned(),
            passive_weapon_count: table.get_number(row, "passivereqweaponcount"),
            passive_stats: stats(table, row, "passivestat", "passivecalc", PASSIVE_STAT_COUNT),
            aura: table.get(row, "aura") == "1",
            aura_state: table.get(row, "aurastate").to_owned(),
            aura_filter: table.get_number(row, "aurafilter"),
            aura_stats: stats(table, row, "aurastat", "aurastatcalc", AURA_STAT_COUNT),
            physical: PhysicalDamage {
                min: damage(table, row, "MinDam", "MinLevDam"),
                max: damage(table, row, "MaxDam", "MaxLevDam"),
                synergy: formula(table, row, "DmgSymPerCalc"),
            },
            // the third column counts from level 17 on, like the last three of a damage
            element_length: by_level(table, row, "ELen", "ELevLen", [1, 2, 3, 3, 3]),
            weapon_share: table.get_number(row, "SrcDam"),
        }
    }
}

impl StatFormula {
    /// The value of the statistic for a skill of numbers `numbers` at `level`, `None` when its
    /// formula is not evaluated ([`evaluate`]).
    pub fn value(
        &self,
        numbers: &SkillNumbers,
        level: FormulaLevel,
        skill_level: &dyn Fn(&str) -> Option<FormulaLevel>,
    ) -> Option<i64> {
        evaluate(&self.formula, numbers, level, skill_level)
    }
}

/// The damage of the column `first` and of the columns of its levels, `<step>1` to `<step>5`.
fn damage(table: &TxtTable, row: usize, first: &str, step: &str) -> DamageByLevel {
    by_level(table, row, first, step, [1, 2, 3, 4, 5])
}

/// The value of the column `first`, and what each level adds in each bracket of levels: the
/// column `step` of the numbers `columns`.
pub(crate) fn by_level(
    table: &TxtTable,
    row: usize,
    first: &str,
    step: &str,
    columns: [u8; 5],
) -> DamageByLevel {
    DamageByLevel {
        first: table.get_number(row, first),
        steps: columns.map(|number| table.get_number(row, &format!("{step}{number}"))),
    }
}

/// The formula of the column `column`, without the double quotes the table may put around it.
pub(crate) fn formula(table: &TxtTable, row: usize, column: &str) -> String {
    table.get(row, column).trim_matches('"').to_owned()
}

/// The statistics of the columns `stat` 1 to `count` of row `row`, each one with the formula of
/// the column `calc` of the same number.
fn stats(table: &TxtTable, row: usize, stat: &str, calc: &str, count: usize) -> Vec<StatFormula> {
    (1..=count)
        .map(|number| StatFormula {
            stat: table.get(row, &format!("{stat}{number}")).to_owned(),
            formula: formula(table, row, &format!("{calc}{number}")),
        })
        .filter(|line| !line.stat.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use d2r_save::txt_table::TxtTable;
    use d2r_test_tag::tag;

    use super::{
        AURA_STAT_COUNT, CALC_COUNT, PARAM_COUNT, PASSIVE_STAT_COUNT, PhysicalDamage, SkillEffects,
        StatFormula,
    };
    use crate::game_mode::GameKind;
    use crate::per_kind::excel;
    use crate::skill_formulas::{
        DamageByLevel, ElementalDamage, FormulaLevel, SkillNumbers, evaluate,
    };
    use crate::skills_and_classes::SkillsAndClasses;

    /// The effects of the skill named `name` in the game.
    fn effects(kind: GameKind, name: &str) -> &'static SkillEffects {
        let skills = SkillsAndClasses::game(kind);
        let id = skills.skill_named(name).expect(name).id;
        skills.skill_effects(id).expect(name)
    }

    fn stat(stat: &str, formula: &str) -> StatFormula {
        StatFormula {
            stat: stat.to_owned(),
            formula: formula.to_owned(),
        }
    }

    #[tag(unit)]
    #[test]
    fn the_parameters_of_a_skill_are_read_in_order_an_empty_one_being_zero() {
        let levitate = effects(GameKind::Warlock, "Levitate");
        assert_eq!(levitate.numbers.params.len(), 20);
        assert_eq!(levitate.numbers.params[..9], [0, 35, 25, 4, 40, 5, 2, 2, 0]);
        let throwing = effects(GameKind::Expansion, "Throwing Mastery");
        assert_eq!(
            throwing.numbers.params[..12],
            [44, 8, 28, 5, 0, 35, 0, 55, 0, 66, 1, 0]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_passive_skill_gives_statistics_under_the_weapons_it_asks_for() {
        let levitate = effects(GameKind::Warlock, "Levitate");
        assert!(levitate.passive);
        assert_eq!(levitate.passive_state, "levitate_mastery");
        assert_eq!(levitate.passive_item_type, "weap");
        assert_eq!(levitate.passive_weapon_count, 1);
        // the table puts double quotes around the second formula
        assert_eq!(
            levitate.passive_stats,
            [
                stat("passive_mastery_melee_crit", "dm12"),
                stat("passive_mastery_item_req_percent", "-1*min(ln78,50)"),
                stat("passive_mastery_melee_th", "ln56"),
                stat("passive_mastery_melee_dmg", "ln34"),
            ]
        );
        // an aura that also has a passive statistic is not a passive skill
        let blessed_aim = effects(GameKind::Expansion, "Blessed Aim");
        assert!(!blessed_aim.passive);
        assert_eq!(blessed_aim.passive_state, "penetrate");
        assert_eq!(blessed_aim.passive_item_type, "");
        assert_eq!(blessed_aim.passive_weapon_count, 0);
        assert_eq!(
            blessed_aim.passive_stats,
            [stat(
                "item_tohit_percent",
                "skill('Blessed Aim'.blvl) * par8"
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_physical_damage_of_a_skill_its_length_and_its_share_of_the_weapon_are_read() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let tornado = effects(kind, "Tornado");
            let expected = PhysicalDamage {
                min: DamageByLevel {
                    first: 25,
                    steps: [8, 14, 20, 24, 28],
                },
                max: DamageByLevel {
                    first: 35,
                    steps: [8, 15, 21, 25, 29],
                },
                synergy: concat!(
                    "(skill('Cyclone Armor'.blvl)+skill('Twister'.blvl)",
                    "+skill('Hurricane'.blvl))*par8"
                )
                .to_owned(),
            };
            assert_eq!(tornado.physical, expected);
            assert_eq!(tornado.weapon_share, 0);
            // the third length of the table counts from level 17 on
            let shiver_armor = effects(kind, "Shiver Armor");
            let length = DamageByLevel {
                first: 100,
                steps: [0, 25, 50, 50, 50],
            };
            assert_eq!(shiver_armor.element_length, length);
            assert_eq!(shiver_armor.physical, PhysicalDamage::default());
            assert_eq!(effects(kind, "Fire Arrow").weapon_share, 128);
            assert_eq!(effects(kind, "Blade Sentinel").weapon_share, 96);
        }
    }

    #[tag(unit)]
    #[test]
    fn an_aura_gives_statistics_to_those_it_reaches() {
        let concentration = effects(GameKind::Expansion, "Concentration");
        assert!(concentration.aura);
        assert_eq!(concentration.aura_state, "concentration");
        assert_eq!(concentration.aura_filter, 73731);
        assert_eq!(
            concentration.aura_stats,
            [
                stat("damagepercent", "ln34"),
                stat("skill_concentration", "par5"),
            ]
        );
        assert!(concentration.passive_stats.is_empty());
        let levitate = effects(GameKind::Warlock, "Levitate");
        assert!(!levitate.aura);
        assert_eq!(levitate.aura_state, "");
        assert_eq!(levitate.aura_filter, 0);
        assert!(levitate.aura_stats.is_empty());
        // a second formula of Holy Shield has no statistic: it is left out
        let holy_shield = effects(GameKind::Expansion, "Holy Shield");
        assert_eq!(holy_shield.aura_stats, [stat("toblock", "dm56")]);
    }

    /// The value of the statistic `stat` of the skill `name` in both kinds of game, at `level`
    /// with the items and without a point invested.
    fn values(kinds: &[GameKind], name: &str, stat: &str, levels: &[i64]) -> Vec<Option<i64>> {
        let of_a_kind = |kind| -> Vec<Option<i64>> {
            let skill = effects(kind, name);
            let mut lines = skill.passive_stats.iter().chain(&skill.aura_stats);
            let line = lines.find(|line| line.stat == stat).expect(stat);
            levels
                .iter()
                .map(|&with_items| {
                    let level = FormulaLevel {
                        base: 0,
                        with_items,
                    };
                    line.value(&skill.numbers, level, &|_| None)
                })
                .collect()
        };
        let values = of_a_kind(kinds[0]);
        for &kind in kinds {
            assert_eq!(of_a_kind(kind), values, "{name} {kind:?}");
        }
        values
    }

    #[tag(unit)]
    #[test]
    fn the_values_of_skills_of_the_game_at_some_levels() {
        let both = [GameKind::Expansion, GameKind::Warlock];
        // ln12 with 50 and 12: 50 + 28 × 12
        assert_eq!(
            values(&both, "Lightning Mastery", "passive_ltng_mastery", &[29]),
            [Some(386)]
        );
        // ln12 with 35 and 10: 35, 35 + 10, 35 + 7 × 10
        assert_eq!(
            values(&both, "Penetrate", "item_tohit_percent", &[1, 2, 8]),
            [Some(35), Some(45), Some(105)]
        );
        // dm12 with 0 and 80: 80 × 15 / 100, 80 × 27 / 100, 80 × 84 / 100
        assert_eq!(
            values(&both, "Natural Resistance", "fireresist", &[1, 2, 20]),
            [Some(12), Some(21), Some(67)]
        );
        // dm34 with 35 and 150: 35 + 115 × 15 / 100, 35 + 115 × 84 / 100, 35 + 115 × 103 / 100
        assert_eq!(
            values(&both, "Resist Fire", "fireresist", &[1, 20, 99]),
            [Some(52), Some(131), Some(153)]
        );
        // -1*min(ln78,50) with 2 and 2: -2, -(2 + 2), -min(2 + 29 × 2, 50)
        assert_eq!(
            values(
                &[GameKind::Warlock],
                "Levitate",
                "passive_mastery_item_req_percent",
                &[1, 2, 30]
            ),
            [Some(-2), Some(-4), Some(-50)]
        );
    }

    /// The value of the statistic `stat` of the aura `name` at levels 1, 20 and 31 with the
    /// items, the same in both kinds of game. The points invested in the other skills are
    /// `synergies`.
    fn aura_values(name: &str, stat: &str, synergies: &[(&str, i64)]) -> [i64; 3] {
        let of_a_kind = |kind| {
            let skill = effects(kind, name);
            let mut lines = skill.passive_stats.iter().chain(&skill.aura_stats);
            let line = lines.find(|line| line.stat == stat).expect(stat);
            let invested = |other: &str| {
                let points = synergies.iter().find(|(name, _)| *name == other);
                let points = points.map_or(0, |&(_, points)| points);
                Some(FormulaLevel {
                    base: points,
                    with_items: points,
                })
            };
            [1, 20, 31].map(|with_items| {
                let level = FormulaLevel {
                    base: 0,
                    with_items,
                };
                line.value(&skill.numbers, level, &invested).expect(name)
            })
        };
        let values = of_a_kind(GameKind::Expansion);
        assert_eq!(of_a_kind(GameKind::Warlock), values, "{name}");
        values
    }

    #[tag(unit)]
    #[test]
    fn fanaticism_gives_a_percentage_of_attack_rating() {
        // ToHit 40, LevToHit 5: 40 + 19 × 5, 40 + 30 × 5
        assert_eq!(
            aura_values("Fanaticism", "item_tohit_percent", &[]),
            [40, 135, 190]
        );
    }

    #[tag(unit)]
    #[test]
    fn thorns_returns_a_damage_in_whole_points() {
        // EMin 4, then 4, 8, 12, 16 and 20 per level, HitShift 8:
        // 4 + 7 × 4 + 8 × 8 + 4 × 12, 4 + 7 × 4 + 8 × 8 + 6 × 12 + 6 × 16 + 3 × 20
        assert_eq!(
            aura_values("Thorns", "item_attackertakesdamage", &[]),
            [4, 144, 324]
        );
    }

    #[tag(unit)]
    #[test]
    fn holy_fire_adds_fire_damage_to_the_attacks() {
        let damage = |synergies: &[(&str, i64)]| {
            ["firemindam", "firemaxdam"].map(|stat| aura_values("Holy Fire", stat, synergies))
        };
        // EMin 2, then 1, 4, 6, 7 and 8 per level: 2, 65, 143. EMax 6, then 2, 5, 7, 8 and 9:
        // 6, 88, 177. HitShift 7 (halves), Param5 6: 3 times these numbers
        assert_eq!(damage(&[]), [[6, 195, 429], [18, 264, 531]]);
        // Param8 21 per point of Resist Fire, Param7 10 per point of Salvation: 520 % more.
        // Level 1: 256 + 256 × 520 / 100 = 1587, 1587 × 6 / 256 = 37
        assert_eq!(
            damage(&[("Resist Fire", 20), ("Salvation", 10)]),
            [[37, 1209, 2659], [111, 1636, 3292]]
        );
        // The percentage applies to the 256ths, not to the whole points of the table:
        // 768 + 768 × 10 / 100 = 844, 844 × 6 / 256 = 19
        assert_eq!(damage(&[("Salvation", 1)])[1][0], 19);
    }

    #[tag(unit)]
    #[test]
    fn holy_freeze_adds_cold_damage_to_the_attacks() {
        let damage = |synergies: &[(&str, i64)]| {
            ["coldmindam", "coldmaxdam"].map(|stat| aura_values("Holy Freeze", stat, synergies))
        };
        // EMin 2, then 1, 2, 3, 4 and 5 per level: 2, 37, 82. EMax 1 more. HitShift 8, Param5 5:
        // 5 times these numbers
        assert_eq!(damage(&[]), [[10, 185, 410], [15, 190, 415]]);
        // Param8 15 per point of Resist Cold, Param7 7 per point of Salvation: 370 % more
        assert_eq!(
            damage(&[("Resist Cold", 20), ("Salvation", 10)]),
            [[46, 869, 1926], [70, 892, 1950]]
        );
    }

    #[tag(unit)]
    #[test]
    fn holy_shock_adds_lightning_damage_to_the_attacks() {
        let damage = |synergies: &[(&str, i64)]| {
            ["lightmindam", "lightmaxdam"].map(|stat| aura_values("Holy Shock", stat, synergies))
        };
        // the minimum is the formula `1`. EMax 10, then 6, 8, 10, 12 and 15 per level: 10, 156,
        // 293. HitShift 8, Param5 6: 6 times these numbers
        assert_eq!(damage(&[]), [[1, 1, 1], [60, 936, 1758]]);
        // Param8 12 per point of Resist Lightning, Param7 4 per point of Salvation: 280 % more
        assert_eq!(
            damage(&[("Resist Lightning", 20), ("Salvation", 10)]),
            [[1, 1, 1], [228, 3556, 6680]]
        );
    }

    /// Valkyrie has a `ToHitCalc` and no `ToHit`: its attack rating is unknown, not 0.
    #[tag(unit)]
    #[test]
    fn an_attack_rating_that_the_table_gives_by_a_formula_is_unknown() {
        let valkyrie = effects(GameKind::Expansion, "Valkyrie");
        assert_eq!(valkyrie.numbers.to_hit, None);
        let fanaticism = effects(GameKind::Expansion, "Fanaticism");
        assert_eq!(fanaticism.numbers.to_hit, Some((40, 5)));
    }

    /// `skills.txt` of each kind of game.
    const TABLES: [&str; 2] = [
        excel!("expansion", "skills"),
        excel!("reign-of-the-warlock", "skills"),
    ];

    /// The names of the columns of a table.
    fn columns(table: &str) -> Vec<&str> {
        let header = table.lines().next().expect("a header");
        header.split('\t').collect()
    }

    /// A column that a new version of the game adds must be read too.
    #[tag(unit)]
    #[test]
    fn every_numbered_column_of_the_tables_is_read() {
        for table in TABLES {
            let count = |prefix: &str| {
                let is_numbered = |column: &&str| {
                    let number = column.strip_prefix(prefix);
                    number.is_some_and(|number| number.parse::<u8>().is_ok())
                };
                columns(table).iter().copied().filter(is_numbered).count()
            };
            assert_eq!(count("Param"), PARAM_COUNT);
            assert_eq!(count("calc"), CALC_COUNT);
            assert_eq!(count("passivestat"), PASSIVE_STAT_COUNT);
            assert_eq!(count("passivecalc"), PASSIVE_STAT_COUNT);
            assert_eq!(count("aurastat"), AURA_STAT_COUNT);
            assert_eq!(count("aurastatcalc"), AURA_STAT_COUNT);
            assert_eq!(count("EMinLev"), DamageByLevel::default().steps.len());
            assert_eq!(count("EMaxLev"), DamageByLevel::default().steps.len());
            assert_eq!(count("MinLevDam"), DamageByLevel::default().steps.len());
            assert_eq!(count("MaxLevDam"), DamageByLevel::default().steps.len());
            assert_eq!(count("ELevLen"), 3);
        }
    }

    /// Every passive statistic of the passive skills of the classes, and every statistic of the
    /// Paladin's auras: the formulas left out, and the number of the others. A new formula of
    /// the game shows here.
    #[tag(unit)]
    #[test]
    fn every_formula_of_the_passive_skills_and_of_the_auras_is_evaluated_but_these() {
        let expected = [
            // the life that each pulse gives back: no number of the sheet
            ("Prayer", "hitpoints", "edns"),
            ("Cleansing", "hitpoints", "skill('Prayer'.edns)"),
            ("Meditation", "hitpoints", "skill('Prayer'.edns)"),
        ];
        let level = FormulaLevel {
            base: 1,
            with_items: 1,
        };
        for (kind, count) in [(GameKind::Expansion, 88), (GameKind::Warlock, 93)] {
            let skills = SkillsAndClasses::game(kind);
            let known = |name: &str| skills.skill_named(name).map(|_| level);
            let mut left_out = Vec::new();
            let mut evaluated = 0;
            for id in (0..8).flat_map(|class_id| skills.class_skill_ids(class_id)) {
                let skill = skills.skill(id).expect("a skill of a class");
                let effects = skills.skill_effects(id).expect("a skill of a class");
                let is_paladin_aura = effects.aura && skill.class_id == 3;
                let passive_stats = effects
                    .passive_stats
                    .iter()
                    .filter(|_| effects.passive || is_paladin_aura);
                let aura_stats = effects.aura_stats.iter().filter(|_| is_paladin_aura);
                for line in passive_stats.chain(aura_stats) {
                    match line.value(&effects.numbers, level, &known) {
                        Some(_) => evaluated += 1,
                        None => left_out.push((
                            skill.skill.as_str(),
                            line.stat.as_str(),
                            line.formula.as_str(),
                        )),
                    }
                }
            }
            assert_eq!(left_out, expected, "{kind:?}");
            assert_eq!(evaluated, count, "{kind:?}");
        }
    }

    /// Every statistic of every row marked as an aura, those of no class included (monsters,
    /// items): the formulas left out, and the number of the others.
    #[tag(unit)]
    #[test]
    fn every_formula_of_a_row_marked_as_an_aura_is_evaluated_but_these() {
        let expected = [
            // the life that each pulse gives back: no number of the sheet
            (99, "hitpoints", "edns"),
            (109, "hitpoints", "skill('Prayer'.edns)"),
            (120, "hitpoints", "skill('Prayer'.edns)"),
        ];
        let level = FormulaLevel {
            base: 1,
            with_items: 1,
        };
        for (kind, count) in [(GameKind::Expansion, 67), (GameKind::Warlock, 73)] {
            let skills = SkillsAndClasses::game(kind);
            let known = |name: &str| skills.skill_named(name).map(|_| level);
            let auras = (0..1000)
                .filter_map(|id| Some((id, skills.skill_effects(id)?)))
                .filter(|(_, effects)| effects.aura);
            let mut left_out = Vec::new();
            let mut evaluated = 0;
            for (id, effects) in auras {
                for line in effects.aura_stats.iter().chain(&effects.passive_stats) {
                    match line.value(&effects.numbers, level, &known) {
                        Some(_) => evaluated += 1,
                        None => left_out.push((id, line.stat.as_str(), line.formula.as_str())),
                    }
                }
            }
            assert_eq!(left_out, expected, "{kind:?}");
            assert_eq!(evaluated, count, "{kind:?}");
        }
    }

    /// Every formula of the game, the unbalanced ones included, at low, high and absurd levels:
    /// it has a value or it is left out, it never stops the program.
    #[tag(unit)]
    #[test]
    fn no_formula_of_the_game_stops_the_evaluation() {
        for text in TABLES {
            let table = TxtTable::parse(text);
            let columns: Vec<&str> = columns(text)
                .into_iter()
                .filter(|column| !column.starts_with('*') && column.to_lowercase().contains("calc"))
                .collect();
            let extreme = || DamageByLevel {
                first: i64::MAX,
                steps: [i64::MAX; 5],
            };
            let absurd = SkillNumbers {
                params: vec![i64::MAX; 20],
                to_hit: Some((i64::MAX, i64::MAX)),
                damage: ElementalDamage {
                    min: extreme(),
                    max: extreme(),
                    hit_shift: u32::MAX,
                    synergy: "par1".to_owned(),
                },
                // each one uses itself
                calcs: vec!["clc1+clc2+clc0".to_owned(); CALC_COUNT],
            };
            // each formula, with the numbers of its row
            let formulas: Vec<(&str, SkillNumbers)> = (0..table.size())
                .flat_map(|row| columns.iter().map(move |column| (row, column)))
                .map(|(row, column)| (row, table.get(row, column).trim_matches('"')))
                .filter(|(_, formula)| !formula.is_empty())
                .map(|(row, formula)| (formula, SkillEffects::read(&table, row).numbers))
                .collect();
            for with_items in [i64::MIN, -6, 0, 1, 99, i64::MAX] {
                let level = FormulaLevel {
                    base: with_items,
                    with_items,
                };
                let is_evaluated = |formula: &str, numbers: &SkillNumbers| {
                    evaluate(formula, numbers, level, &|_| Some(level)).is_some()
                };
                let evaluated = formulas
                    .iter()
                    .filter(|(formula, numbers)| {
                        is_evaluated(formula, &absurd) || is_evaluated(formula, numbers)
                    })
                    .count();
                assert!(evaluated < formulas.len());
            }
        }
    }
}
