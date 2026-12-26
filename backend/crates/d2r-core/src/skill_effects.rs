//! What a skill gives to the statistics (`skills.txt`): its parameters, and the statistics with
//! their formulas ([`skill_formulas`](crate::skill_formulas)).

use d2r_save::txt_table::TxtTable;

use crate::skill_formulas::{FormulaLevel, evaluate};

/// Number of the parameters of a skill (`Param1`, `Param2`…).
const PARAM_COUNT: usize = 20;
/// Number of the passive statistics of a skill (`passivestat1`, `passivestat2`…).
const PASSIVE_STAT_COUNT: usize = 14;
/// Number of the statistics of an aura (`aurastat1`, `aurastat2`…).
const AURA_STAT_COUNT: usize = 6;

/// What a skill gives to the statistics of the one who has it.
#[derive(Debug, PartialEq, Eq)]
pub struct SkillEffects {
    /// Its parameters (`Param1` to `Param20`), 0 for an empty one.
    pub params: Vec<i64>,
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
            params: (1..=PARAM_COUNT)
                .map(|number| table.get_number(row, &format!("Param{number}")))
                .collect(),
            passive: table.get(row, "passive") == "1",
            passive_state: table.get(row, "passivestate").to_owned(),
            passive_item_type: table.get(row, "passiveitype").to_owned(),
            passive_weapon_count: table.get_number(row, "passivereqweaponcount"),
            passive_stats: stats(table, row, "passivestat", "passivecalc", PASSIVE_STAT_COUNT),
            aura: table.get(row, "aura") == "1",
            aura_state: table.get(row, "aurastate").to_owned(),
            aura_filter: table.get_number(row, "aurafilter"),
            aura_stats: stats(table, row, "aurastat", "aurastatcalc", AURA_STAT_COUNT),
        }
    }
}

impl StatFormula {
    /// The value of the statistic for a skill of parameters `params` at `level`, `None` when its
    /// formula is not evaluated ([`evaluate`]).
    pub fn value(
        &self,
        params: &[i64],
        level: FormulaLevel,
        skill_level: &dyn Fn(&str) -> Option<FormulaLevel>,
    ) -> Option<i64> {
        evaluate(&self.formula, params, level, skill_level)
    }
}

/// The statistics of the columns `stat` 1 to `count` of row `row`, each one with the formula of
/// the column `formula` of the same number.
fn stats(
    table: &TxtTable,
    row: usize,
    stat: &str,
    formula: &str,
    count: usize,
) -> Vec<StatFormula> {
    (1..=count)
        .map(|number| StatFormula {
            stat: table.get(row, &format!("{stat}{number}")).to_owned(),
            formula: table
                .get(row, &format!("{formula}{number}"))
                .trim_matches('"')
                .to_owned(),
        })
        .filter(|line| !line.stat.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use d2r_save::txt_table::TxtTable;

    use super::{AURA_STAT_COUNT, PARAM_COUNT, PASSIVE_STAT_COUNT, SkillEffects, StatFormula};
    use crate::game_mode::GameKind;
    use crate::per_kind::excel;
    use crate::skill_formulas::{FormulaLevel, evaluate};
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

    #[test]
    fn the_parameters_of_a_skill_are_read_in_order_an_empty_one_being_zero() {
        let levitate = effects(GameKind::Warlock, "Levitate");
        assert_eq!(levitate.params.len(), 20);
        assert_eq!(levitate.params[..9], [0, 35, 25, 4, 40, 5, 2, 2, 0]);
        let throwing = effects(GameKind::Expansion, "Throwing Mastery");
        assert_eq!(
            throwing.params[..12],
            [44, 8, 28, 5, 0, 35, 0, 55, 0, 66, 1, 0]
        );
    }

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
                    line.value(&skill.params, level, &|_| None)
                })
                .collect()
        };
        let values = of_a_kind(kinds[0]);
        for &kind in kinds {
            assert_eq!(of_a_kind(kind), values, "{name} {kind:?}");
        }
        values
    }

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
            assert_eq!(count("passivestat"), PASSIVE_STAT_COUNT);
            assert_eq!(count("passivecalc"), PASSIVE_STAT_COUNT);
            assert_eq!(count("aurastat"), AURA_STAT_COUNT);
            assert_eq!(count("aurastatcalc"), AURA_STAT_COUNT);
        }
    }

    /// Every passive statistic of the passive skills of the classes, and every statistic of the
    /// Paladin's auras: the formulas left out, and the number of the others. A new formula of
    /// the game shows here.
    #[test]
    fn every_formula_of_the_passive_skills_and_of_the_auras_is_evaluated_but_these() {
        let expected = [
            // the damage and the attack rating of the skill itself (`EMin`, `EMax`, `ToHit`…)
            ("Prayer", "hitpoints", "edns"),
            ("Holy Fire", "firemindam", "enms*par5/256"),
            ("Holy Fire", "firemaxdam", "exms*par5/256"),
            ("Thorns", "item_attackertakesdamage", "edmn"),
            ("Cleansing", "hitpoints", "skill('Prayer'.edns)"),
            ("Holy Freeze", "coldmindam", "enms*par5/256"),
            ("Holy Freeze", "coldmaxdam", "exms*par5/256"),
            ("Holy Shock", "lightmaxdam", "exms*par5/256"),
            ("Meditation", "hitpoints", "skill('Prayer'.edns)"),
            ("Fanaticism", "item_tohit_percent", "toht"),
        ];
        let level = FormulaLevel {
            base: 1,
            with_items: 1,
        };
        for (kind, count) in [(GameKind::Expansion, 81), (GameKind::Warlock, 86)] {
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
                    match line.value(&effects.params, level, &known) {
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

    /// Every formula of the game, the unbalanced ones included, at low, high and absurd levels:
    /// it has a value or it is left out, it never stops the program.
    #[test]
    fn no_formula_of_the_game_stops_the_evaluation() {
        for text in TABLES {
            let table = TxtTable::parse(text);
            let formulas: Vec<&str> = columns(text)
                .into_iter()
                .filter(|column| !column.starts_with('*') && column.to_lowercase().contains("calc"))
                .flat_map(|column| (0..table.size()).map(move |row| (row, column)))
                .map(|(row, column)| table.get(row, column).trim_matches('"'))
                .filter(|formula| !formula.is_empty())
                .collect();
            for params in [[0; 20], [i64::MAX; 20]] {
                for with_items in [i64::MIN, -6, 0, 1, 99, i64::MAX] {
                    let level = FormulaLevel {
                        base: with_items,
                        with_items,
                    };
                    let evaluated = formulas
                        .iter()
                        .filter(|formula| {
                            evaluate(formula, &params, level, &|_| Some(level)).is_some()
                        })
                        .count();
                    assert!(evaluated < formulas.len());
                }
            }
        }
    }
}
