//! Formulas of the skills (the `…calc…` columns of `skills.txt`, `ddam calc1` and `ddam calc2` of
//! `skilldesc.txt`), evaluated for a level of the skill.
//!
//! Only the grammar of the passive skills, of the auras and of the damage of the active skills is
//! known: integers, `+ - * /`, `<`, `>`, `a ? b : c`, parentheses, `min(a,b)`, `max(a,b)`, the
//! parameters, the levels, the attack rating, the elemental damage and the numbered formulas of
//! the skill, and the parameters of a skill or of a missile that they name. Anything else is not
//! evaluated, the other values of a missile included.

/// The level of a skill, as its formulas read it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormulaLevel {
    /// The points invested in the skill.
    pub base: i64,
    /// The level with the items.
    pub with_items: i64,
}

impl FormulaLevel {
    /// The level that a formula names `word`.
    fn named(self, word: &str) -> Option<i64> {
        match word {
            "lvl" => Some(self.with_items),
            "blvl" => Some(self.base),
            _ => None,
        }
    }
}

/// The numbers of a skill that its formulas use, as `skills.txt` gives them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SkillNumbers {
    /// Its parameters, from `Param1`.
    pub params: Vec<i64>,
    /// Its attack rating at level 1 (`ToHit`), then what each level adds (`LevToHit`). `None`
    /// when the table gives a formula instead (`ToHitCalc`), which is not read.
    pub to_hit: Option<(i64, i64)>,
    /// Its elemental damage.
    pub damage: ElementalDamage,
    /// Its formulas `calc1` to `calc10`, that its other formulas can use.
    pub calcs: Vec<String>,
}

/// The elemental damage of a skill.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ElementalDamage {
    /// The minimum (`EMin`, `EMinLev1` to `EMinLev5`).
    pub min: DamageByLevel,
    /// The maximum (`EMax`, `EMaxLev1` to `EMaxLev5`).
    pub max: DamageByLevel,
    /// The power of two that multiplies the damage into 256ths of a point (`HitShift`): 8 for
    /// whole points, 7 for half points.
    pub hit_shift: u32,
    /// The formula of the percentage that other skills add (`EDmgSymPerCalc`), empty without
    /// one.
    pub synergy: String,
}

/// A damage that grows with the level of the skill.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DamageByLevel {
    /// The damage at level 1.
    pub first: i64,
    /// What each level adds, by bracket of levels: 2 to 8, 9 to 16, 17 to 22, 23 to 28, then
    /// 29 and above.
    pub steps: [i64; 5],
}

/// The last level before each bracket of [`DamageByLevel::steps`], and the last one of the
/// bracket.
const BRACKETS: [(i64, i64); 5] = [(1, 8), (8, 16), (16, 22), (22, 28), (28, i64::MAX)];

impl DamageByLevel {
    /// The damage at `level`, the one of level 1 below it.
    pub fn at(&self, level: i64) -> Option<i64> {
        BRACKETS
            .iter()
            .zip(self.steps)
            .try_fold(self.first, |damage, (&(before, last), step)| {
                let levels = level.clamp(before, last) - before;
                damage.checked_add(levels.checked_mul(step)?)
            })
    }

    /// The damage at `level` in 256ths of a point, for a table in units of 2 to the power of
    /// `hit_shift` 256ths ([`ElementalDamage::hit_shift`]).
    pub fn in_256ths(&self, hit_shift: u32, level: i64) -> Option<i64> {
        self.at(level)?.checked_mul(1_i64.checked_shl(hit_shift)?)
    }
}

/// The value of `formula` for a skill of numbers `numbers` at `level`,
/// `skill_level` giving the level of another skill by its name (`skill`), `None` for a skill the
/// caller does not know.
///
/// `None` when the formula holds something this module does not evaluate, or when its
/// calculation has no result (a division by zero). A formula says nothing of a skill of level 0:
/// it is the caller that leaves such a skill out.
pub fn evaluate(
    formula: &str,
    numbers: &SkillNumbers,
    level: FormulaLevel,
    skill_level: &dyn Fn(&str) -> Option<FormulaLevel>,
) -> Option<i64> {
    evaluate_with_params(formula, numbers, level, skill_level, &|_, _| None)
}

/// What a formula names to read one of its parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Named<'a> {
    /// A skill (`skill` of `skills.txt`).
    Skill(&'a str),
    /// A missile (`Missile` of `missiles.txt`).
    Missile(&'a str),
}

/// The value of `formula`, as [`evaluate`] gives it, for a formula that also reads the
/// parameters of a skill or of a missile that it names: `param` gives the one of a number, from
/// 1, `None` for what the caller does not know.
pub fn evaluate_with_params(
    formula: &str,
    numbers: &SkillNumbers,
    level: FormulaLevel,
    skill_level: &dyn Fn(&str) -> Option<FormulaLevel>,
    param: &dyn Fn(Named, usize) -> Option<i64>,
) -> Option<i64> {
    let reader = Reader {
        rest: formula,
        params: &numbers.params,
        numbers: Some(numbers),
        level,
        skill_level,
        named_param: param,
        element_percent: 0,
    };
    reader.whole()
}

/// The value of `formula`, as [`evaluate`] gives it, for one whose damage "with Elemental Mastery"
/// (`enms`, `exms`) counts `percent` % more: the sum of the percents of the element of the skill.
pub fn evaluate_with_percent(
    formula: &str,
    numbers: &SkillNumbers,
    level: FormulaLevel,
    skill_level: &dyn Fn(&str) -> Option<FormulaLevel>,
    percent: i64,
) -> Option<i64> {
    let reader = Reader {
        rest: formula,
        params: &numbers.params,
        numbers: Some(numbers),
        level,
        skill_level,
        named_param: &|_, _| None,
        element_percent: percent,
    };
    reader.whole()
}

/// Reads a formula from left to right, evaluating it on the way.
struct Reader<'a> {
    /// What is left to read.
    rest: &'a str,
    /// The parameters of the skill, from `Param1`.
    params: &'a [i64],
    /// The numbers of the skill, `None` for a formula that gives one of them: it must not
    /// depend on itself.
    numbers: Option<&'a SkillNumbers>,
    /// The level of the skill.
    level: FormulaLevel,
    /// The level of another skill, by its name.
    skill_level: &'a dyn Fn(&str) -> Option<FormulaLevel>,
    /// The parameter of a skill or of a missile, by its name and its number.
    named_param: &'a dyn Fn(Named, usize) -> Option<i64>,
    /// The percent of the element that `enms` and `exms` count.
    element_percent: i64,
}

impl<'a> Reader<'a> {
    /// The value of the formula, `None` when something is left after it.
    fn whole(mut self) -> Option<i64> {
        let value = self.choice()?;
        self.rest.trim().is_empty().then_some(value)
    }

    /// A comparison alone, or `<condition> ? <a> : <b>`: `a` when the condition is not 0, else
    /// `b`. Both are calculated: the one that is not chosen must have a value too.
    fn choice(&mut self) -> Option<i64> {
        let condition = self.comparison()?;
        if !self.takes('?') {
            return Some(condition);
        }
        let first = self.choice()?;
        self.expects(':')?;
        let second = self.choice()?;
        Some(if condition == 0 { second } else { first })
    }

    /// A sum alone, or two sums compared by `<` or `>`: 1 when the comparison is true, else 0.
    fn comparison(&mut self) -> Option<i64> {
        let first = self.sum()?;
        if self.takes('<') {
            return Some(i64::from(first < self.sum()?));
        }
        if self.takes('>') {
            return Some(i64::from(first > self.sum()?));
        }
        Some(first)
    }

    /// Terms added and subtracted from left to right.
    fn sum(&mut self) -> Option<i64> {
        let mut value = self.product()?;
        loop {
            if self.takes('+') {
                value = value.checked_add(self.product()?)?;
            } else if self.takes('-') {
                value = value.checked_sub(self.product()?)?;
            } else {
                return Some(value);
            }
        }
    }

    /// Operands multiplied and divided from left to right. A division drops the remainder.
    fn product(&mut self) -> Option<i64> {
        let mut value = self.operand()?;
        loop {
            if self.takes('*') {
                value = value.checked_mul(self.operand()?)?;
            } else if self.takes('/') {
                value = value.checked_div(self.operand()?)?;
            } else {
                return Some(value);
            }
        }
    }

    /// A number, a formula between parentheses, or an operand after a minus.
    fn operand(&mut self) -> Option<i64> {
        if self.takes('-') {
            return self.operand()?.checked_neg();
        }
        if self.takes('(') {
            let value = self.choice()?;
            // the end of the formula closes what is left open
            if !self.rest.trim().is_empty() {
                self.expects(')')?;
            }
            return Some(value);
        }
        match self.word() {
            "min" => self.pair().map(|(first, second)| first.min(second)),
            "max" => self.pair().map(|(first, second)| first.max(second)),
            "skill" => self.other_skill(),
            "miss" => self.missile(),
            word => word.parse().ok().or_else(|| self.symbol(word)),
        }
    }

    /// The value of the symbol `word`: a level of the skill, its attack rating (`toht`), its
    /// elemental damage in whole points (`edmn`) or in 256ths (`enms`, `exms`), a parameter
    /// (`par8`, `pa11`), a value that two of them give at its level (`ln12`, `dm12`) or another
    /// formula of the skill (`clc1`).
    fn symbol(&self, word: &str) -> Option<i64> {
        if let Some(level) = self.level.named(word) {
            return Some(level);
        }
        match word {
            "toht" => return self.attack_rating(),
            "edmn" => return Some(self.damage(|damage| &damage.min)? / 256),
            "enms" => return self.with_mastery(|damage| &damage.min),
            "exms" => return self.with_mastery(|damage| &damage.max),
            _ => {}
        }
        if let Some(pair) = word.strip_prefix("ln") {
            return self.linear(pair);
        }
        if let Some(pair) = word.strip_prefix("dm") {
            return self.diminishing(pair);
        }
        if let Some(number) = word.strip_prefix("clc") {
            return self.calc(number.parse().ok()?);
        }
        self.param(param_number(word)?)
    }

    /// The value of the formula `calc<number>` of the skill, 0 standing for `calc10`. It is
    /// calculated without that formula in the numbers: a formula that uses itself has no value.
    fn calc(&self, number: usize) -> Option<i64> {
        let mut numbers = self.numbers?.clone();
        let index = number.checked_sub(1).unwrap_or(9);
        let formula = std::mem::take(numbers.calcs.get_mut(index)?);
        evaluate_with_params(
            &formula,
            &numbers,
            self.level,
            self.skill_level,
            self.named_param,
        )
    }

    /// The attack rating of the skill at its level.
    fn attack_rating(&self) -> Option<i64> {
        self.growing(self.numbers?.to_hit?)
    }

    /// The elemental damage of the skill at its level, in 256ths of a point: the bound that
    /// `bound` chooses, shifted, then raised by the percentage of the other skills. The percent of
    /// the element is not added.
    fn damage(&self, bound: fn(&ElementalDamage) -> &DamageByLevel) -> Option<i64> {
        let damage = &self.numbers?.damage;
        let shifted = bound(damage).in_256ths(damage.hit_shift, self.level.with_items)?;
        let percentage = self.synergy(&damage.synergy)?;
        shifted.checked_add(shifted.checked_mul(percentage)? / 100)
    }

    /// The elemental damage of the skill, raised by the percent of the element.
    fn with_mastery(&self, bound: fn(&ElementalDamage) -> &DamageByLevel) -> Option<i64> {
        let percent = 100 + self.element_percent;
        Some(self.damage(bound)?.checked_mul(percent)? / 100)
    }

    /// The percentage that the formula `formula` gives from the levels of the other skills, 0
    /// without a formula.
    fn synergy(&self, formula: &str) -> Option<i64> {
        if formula.is_empty() {
            return Some(0);
        }
        let reader = Reader {
            rest: formula,
            params: self.params,
            numbers: None,
            level: self.level,
            skill_level: self.skill_level,
            named_param: self.named_param,
            element_percent: 0,
        };
        reader.whole()
    }

    /// `lnXY`: parameter X at level 1, then parameter Y more at each level.
    fn linear(&self, pair: &str) -> Option<i64> {
        self.growing(self.params_of(pair)?)
    }

    /// `first` at level 1, then `step` more at each level.
    fn growing(&self, (first, step): (i64, i64)) -> Option<i64> {
        growing_at(self.level.with_items, (first, step))
    }

    /// `dmXY`: from parameter X towards parameter Y, by a percentage that grows ever more slowly
    /// with the level (15 at level 1, 100 at level 60).
    fn diminishing(&self, pair: &str) -> Option<i64> {
        let (first, last) = self.params_of(pair)?;
        let level = self.level.with_items;
        let percentage = level.checked_mul(110)?.checked_div(level.checked_add(6)?)?;
        let part = last.checked_sub(first)?.checked_mul(percentage)?;
        first.checked_add(part / 100)
    }

    /// The two parameters that the digits `pair` name ([`first_of_pair`]).
    fn params_of(&self, pair: &str) -> Option<(i64, i64)> {
        let first = first_of_pair(pair)?;
        Some((self.param(first)?, self.param(first + 1)?))
    }

    /// Parameter `number` of the skill, from 1.
    fn param(&self, number: usize) -> Option<i64> {
        self.params.get(number.checked_sub(1)?).copied()
    }

    /// The two values between parentheses of `min` and `max`.
    fn pair(&mut self) -> Option<(i64, i64)> {
        self.expects('(')?;
        let first = self.choice()?;
        self.expects(',')?;
        let second = self.choice()?;
        self.expects(')')?;
        Some((first, second))
    }

    /// The level or a parameter of another skill, `('<name>'.lvl)`, `('<name>'.blvl)` or
    /// `('<name>'.par8)`, or what two of its parameters give at its level, `('<name>'.ln34)`,
    /// after `skill`. The last one is 0 for a skill of level 0.
    fn other_skill(&mut self) -> Option<i64> {
        let name = self.name()?;
        let word = self.word();
        let param = |number| (self.named_param)(Named::Skill(name), number);
        let value = if let Some(number) = param_number(word) {
            param(number)?
        } else if let Some(pair) = word.strip_prefix("ln") {
            let first = first_of_pair(pair)?;
            let growing = (param(first)?, param(first + 1)?);
            match (self.skill_level)(name)?.with_items {
                0 => 0,
                level => growing_at(level, growing)?,
            }
        } else {
            (self.skill_level)(name)?.named(word)?
        };
        self.expects(')')?;
        Some(value)
    }

    /// A parameter of a missile, `('<name>'.par1)`, after `miss`.
    fn missile(&mut self) -> Option<i64> {
        let name = self.name()?;
        let number = param_number(self.word())?;
        self.expects(')')?;
        (self.named_param)(Named::Missile(name), number)
    }

    /// The name that `('<name>'.` gives.
    fn name(&mut self) -> Option<&'a str> {
        self.expects('(')?;
        self.expects('\'')?;
        let (name, rest) = self.rest.split_once('\'')?;
        self.rest = rest;
        self.expects('.')?;
        Some(name)
    }

    /// Reads `symbol`, `None` if it does not come next.
    fn expects(&mut self, symbol: char) -> Option<()> {
        self.takes(symbol).then_some(())
    }

    /// Reads `symbol`, after spaces, if it comes next, and tells whether it did.
    fn takes(&mut self, symbol: char) -> bool {
        let rest = self.rest.trim_start().strip_prefix(symbol);
        self.rest = rest.unwrap_or(self.rest);
        rest.is_some()
    }

    /// The letters, digits and underscores that come next, after spaces, empty without any.
    fn word(&mut self) -> &'a str {
        let text = self.rest.trim_start();
        let end = text
            .find(|next: char| !next.is_ascii_alphanumeric() && next != '_')
            .unwrap_or(text.len());
        let (word, rest) = text.split_at(end);
        self.rest = rest;
        word
    }
}

/// The number of the first of the two parameters that the digits `pair` name. They follow each
/// other: `91` is 9 and 10, `21` is 11 and 12, `43` is 13 and 14.
fn first_of_pair(pair: &str) -> Option<usize> {
    match pair {
        "12" => Some(1),
        "34" => Some(3),
        "56" => Some(5),
        "78" => Some(7),
        "91" => Some(9),
        "21" => Some(11),
        "43" => Some(13),
        _ => None,
    }
}

/// `first` at level 1, then `step` more at each level, at `level`.
fn growing_at(level: i64, (first, step): (i64, i64)) -> Option<i64> {
    first.checked_add(level.checked_sub(1)?.checked_mul(step)?)
}

/// The number of the parameter that `word` names: `par8`, `pa11`.
fn param_number(word: &str) -> Option<usize> {
    let number = word
        .strip_prefix("par")
        .or_else(|| word.strip_prefix("pa"))?;
    number.parse().ok()
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{
        DamageByLevel, ElementalDamage, FormulaLevel, Named, SkillNumbers, evaluate,
        evaluate_with_params, evaluate_with_percent,
    };

    /// `Param1` to `Param14` of the skill of these tests: each one tells its number.
    const PARAMS: [i64; 14] = [
        1001, 1002, 1003, 1004, 1005, 1006, 1007, 1008, 1009, 1010, 1011, 1012, 1013, 1014,
    ];

    /// The numbers of a skill that only has the parameters `params`.
    fn with_params(params: &[i64]) -> SkillNumbers {
        SkillNumbers {
            params: params.to_vec(),
            ..SkillNumbers::default()
        }
    }

    /// The value of `formula` at level 12 with the items, 7 points being invested.
    fn value(formula: &str) -> Option<i64> {
        let level = FormulaLevel {
            base: 7,
            with_items: 12,
        };
        evaluate(formula, &with_params(&PARAMS), level, &skill_level)
    }

    /// The level of the only other skill of these tests.
    fn skill_level(name: &str) -> Option<FormulaLevel> {
        (name == "Blessed Aim").then_some(FormulaLevel {
            base: 3,
            with_items: 9,
        })
    }

    /// The value of `formula` for a skill of parameters `params` at `level` with the items,
    /// without a point invested.
    fn at_level(formula: &str, params: &[i64], level: i64) -> Option<i64> {
        let level = FormulaLevel {
            base: 0,
            with_items: level,
        };
        evaluate(formula, &with_params(params), level, &|_| None)
    }

    #[tag(unit)]
    #[test]
    fn a_number_is_its_own_value() {
        assert_eq!(value("1"), Some(1));
        assert_eq!(value("250"), Some(250));
    }

    #[tag(unit)]
    #[test]
    fn additions_and_subtractions_are_done_from_left_to_right() {
        assert_eq!(value("10+4"), Some(14));
        assert_eq!(value("10-4-3"), Some(3));
        assert_eq!(value("3-10+2"), Some(-5));
    }

    #[tag(unit)]
    #[test]
    fn multiplications_and_integer_divisions_come_before_additions_from_left_to_right() {
        assert_eq!(value("2+3*4"), Some(14));
        assert_eq!(value("20-7/2"), Some(17));
        assert_eq!(value("100/7/2"), Some(7));
        assert_eq!(value("7/2*2"), Some(6));
    }

    #[tag(unit)]
    #[test]
    fn a_minus_before_an_operand_changes_its_sign() {
        assert_eq!(value("-5"), Some(-5));
        assert_eq!(value("3*-2"), Some(-6));
        assert_eq!(value("-7/2"), Some(-3));
        assert_eq!(value("4--1"), Some(5));
    }

    #[tag(unit)]
    #[test]
    fn what_is_between_parentheses_is_done_first() {
        assert_eq!(value("(2+3)*4"), Some(20));
        assert_eq!(value("-(10-(4-3))"), Some(-9));
        assert_eq!(value("((7))"), Some(7));
    }

    /// The synergy of Fire Wall misses its last parenthesis in the table.
    #[tag(unit)]
    #[test]
    fn a_parenthesis_left_open_closes_at_the_end_of_the_formula() {
        assert_eq!(value("(par8+par7"), Some(2015));
        assert_eq!(value("(lvl*2+blvl*3 "), Some(45));
        // only at the end
        assert_eq!(value("(2+3*4"), Some(14));
        assert_eq!(value("2*(3+(4*5)"), Some(46));
    }

    #[tag(unit)]
    #[test]
    fn the_spaces_around_the_parts_of_a_formula_do_not_count() {
        assert_eq!(value(" 2 * ( 3 + 4 ) "), Some(14));
    }

    #[tag(unit)]
    #[test]
    fn min_and_max_keep_one_of_two_values() {
        assert_eq!(value("min(2+3,50)"), Some(5));
        assert_eq!(value("min(50, 5)"), Some(5));
        assert_eq!(value("max(2,50)"), Some(50));
        assert_eq!(value("max(50,2)*2"), Some(100));
        assert_eq!(value("-1*min(max(1,3),50)"), Some(-3));
    }

    #[tag(unit)]
    #[test]
    fn a_calculation_without_a_result_is_not_evaluated() {
        // divided by zero
        assert_eq!(value("5/0"), None);
        assert_eq!(value("5/(3-3)"), None);
        // outside 64-bit integers: a literal, a sum, a difference, a product, a division, a
        // change of sign
        let least = "(-9223372036854775807-1)";
        assert_eq!(value(least), Some(i64::MIN));
        assert_eq!(value("9223372036854775808"), None);
        assert_eq!(value("9223372036854775807+1"), None);
        assert_eq!(value("-9223372036854775807-2"), None);
        assert_eq!(value("9223372036854775807*2"), None);
        assert_eq!(value(&format!("{least}/-1")), None);
        assert_eq!(value(&format!("-{least}")), None);
    }

    #[tag(unit)]
    #[test]
    fn a_parameter_is_named_by_its_number() {
        assert_eq!(value("par1"), Some(1001));
        assert_eq!(value("par8*2"), Some(2016));
        assert_eq!(value("pa10"), Some(1010));
        assert_eq!(value("pa14"), Some(1014));
        // a parameter the skill does not have
        assert_eq!(value("par0"), None);
        assert_eq!(value("pa15"), None);
    }

    #[tag(unit)]
    #[test]
    fn the_level_is_read_with_the_items_or_as_the_points_invested() {
        assert_eq!(value("lvl"), Some(12));
        assert_eq!(value("blvl"), Some(7));
        assert_eq!(value("lvl*4-blvl"), Some(41));
    }

    /// `lnXY`: Param X + (level - 1) × Param Y.
    #[tag(unit)]
    #[test]
    fn a_linear_formula_adds_its_second_parameter_at_each_level_after_the_first() {
        let linear = |formula, level| at_level(formula, &[50, 12], level);
        assert_eq!(linear("ln12", 1), Some(50));
        assert_eq!(linear("ln12", 2), Some(62));
        // Lightning Mastery at level 29: 50 + 28 × 12
        assert_eq!(linear("ln12", 29), Some(386));
        // the same, 386, halved under a minus
        assert_eq!(linear("-ln12/2", 29), Some(-193));
    }

    /// The digits are not always the numbers: after 8 the pairs are `91`, `21` and `43`.
    #[tag(unit)]
    #[test]
    fn a_pair_of_digits_names_two_parameters_that_follow_each_other() {
        // at level 1, the first parameter of the pair alone; at level 2, the sum of both
        let pair = |formula| {
            [1, 2].map(|level| at_level(formula, &PARAMS, level).expect("a pair of parameters"))
        };
        assert_eq!(pair("ln12"), [1001, 1001 + 1002]);
        assert_eq!(pair("ln34"), [1003, 1003 + 1004]);
        assert_eq!(pair("ln56"), [1005, 1005 + 1006]);
        assert_eq!(pair("ln78"), [1007, 1007 + 1008]);
        assert_eq!(pair("ln91"), [1009, 1009 + 1010]);
        assert_eq!(pair("ln21"), [1011, 1011 + 1012]);
        assert_eq!(pair("ln43"), [1013, 1013 + 1014]);
        assert_eq!(value("ln13"), None);
        // a pair the skill does not have
        assert_eq!(at_level("ln34", &[1, 2, 3], 1), None);
    }

    /// `dmXY`: Param X + (Param Y - Param X) × floor(110 × level / (level + 6)) / 100.
    #[tag(unit)]
    #[test]
    fn a_diminishing_formula_goes_from_its_first_parameter_to_its_second_ever_more_slowly() {
        // the parameters of Natural Resistance, 0 and 80
        let natural = |level| at_level("dm12", &[0, 80], level);
        // 110 / 7 = 15, 80 × 15 / 100 = 12
        assert_eq!(natural(1), Some(12));
        // 220 / 8 = 27, 80 × 27 / 100 = 21.6; a single division, 80 × 220 / 800, would give 22
        assert_eq!(natural(2), Some(21));
        // 2200 / 26 = 84, 80 × 84 / 100 = 67.2
        assert_eq!(natural(20), Some(67));
        // 6600 / 66 = 100: the second parameter is reached
        assert_eq!(natural(60), Some(80));
        // 10890 / 105 = 103, 80 × 103 / 100 = 82.4: it is not a maximum
        assert_eq!(natural(99), Some(82));
        // the parameters of Vigor, 7 and 50: 7 + 43 × 15 / 100 = 7 + 6
        assert_eq!(at_level("dm12", &[7, 50], 1), Some(13));
        // divided by zero
        assert_eq!(natural(-6), None);
    }

    #[tag(unit)]
    #[test]
    fn the_level_of_another_skill_is_the_one_the_caller_gives() {
        assert_eq!(value("skill('Blessed Aim'.blvl)"), Some(3));
        assert_eq!(value("skill('Blessed Aim'.lvl) * 2"), Some(18));
        assert_eq!(value("( skill ( 'Blessed Aim' . blvl ) )/2"), Some(1));
        assert_eq!(value("skill('Teleport'.blvl)"), None);
        // only its levels are known, not its parameters nor its damage
        assert_eq!(value("skill('Blessed Aim'.ln12)"), None);
        assert_eq!(value("skill('Blessed Aim'.edns)"), None);
    }

    #[tag(unit)]
    #[test]
    fn a_formula_reads_the_parameters_of_the_skill_and_of_the_missile_that_it_names() {
        let level = FormulaLevel {
            base: 7,
            with_items: 12,
        };
        let param = |named: Named, number| match (named, number) {
            (Named::Skill("Abyss"), 7) => Some(3),
            (Named::Skill("Abyss"), 8) => Some(10),
            (Named::Skill("Blessed Aim"), 1 | 3) | (Named::Skill("Teleport"), 3) => Some(20),
            (Named::Skill("Blessed Aim" | "Teleport"), 4) => Some(5),
            (Named::Skill("Abyss"), 12) => Some(25),
            (Named::Missile("abysscenter"), 1) => Some(12),
            _ => None,
        };
        let numbers = SkillNumbers {
            calcs: vec!["miss('abysscenter'.par1)+1".to_owned()],
            ..damaging(0, "skill('Abyss'.par8)*10")
        };
        let skill_level = |name: &str| match name {
            "Abyss" => Some(FormulaLevel {
                base: 0,
                with_items: 0,
            }),
            name => skill_level(name),
        };
        let of = |formula| evaluate_with_params(formula, &numbers, level, &skill_level, &param);
        assert_eq!(of("skill('Abyss'.par8)"), Some(10));
        assert_eq!(of("skill('Abyss'.pa12)"), Some(25));
        assert_eq!(of("miss('abysscenter'.par1)*2"), Some(24));
        let synergy = "(skill('Blessed Aim'.blvl)+lvl)*(skill('Abyss'.par8))";
        assert_eq!(of(synergy), Some(150));
        // through another formula of the skill, and through its synergy: 7 × 200 %
        assert_eq!(of("clc1"), Some(13));
        let first = FormulaLevel {
            base: 1,
            with_items: 1,
        };
        let exms = evaluate_with_params("exms", &numbers, first, &skill_level, &param);
        assert_eq!(exms, Some(14));
        // 3 points, level 9 with the items: 20 + 8 × 5
        assert_eq!(of("skill('Blessed Aim'.ln34)"), Some(60));
        // a skill of level 0 gives nothing
        assert_eq!(of("skill('Abyss'.ln78)"), Some(0));
        for left_out in [
            "skill('Blessed Aim'.ln12)",
            "skill('Blessed Aim'.ln33)",
            "skill('Teleport'.ln34)",
            "skill('Abyss'.par9)",
            "skill('abysscenter'.par1)",
            "miss('Abyss'.par8)",
            // the other values of a missile, and what is not written like one
            "miss('abysscenter'.lvl)",
            "miss('abysscenter'.rad)",
            "miss('abysscenter'.parx)",
            "miss('abysscenter'.par1",
            "miss('abysscenter')",
            "miss('abysscenter.par1)",
            "miss(abysscenter.par1)",
            "miss",
        ] {
            assert_eq!(of(left_out), None, "{left_out}");
        }
    }

    /// The value of `formula` for a skill of numbers `numbers` at `level` with the items, 3
    /// points being invested in the skill Blessed Aim.
    fn of_numbers(formula: &str, numbers: &SkillNumbers, level: i64) -> Option<i64> {
        let level = FormulaLevel {
            base: 0,
            with_items: level,
        };
        evaluate(formula, numbers, level, &skill_level)
    }

    /// `toht`: ToHit + (level - 1) × LevToHit.
    #[tag(unit)]
    #[test]
    fn the_attack_rating_of_a_skill_grows_by_the_same_amount_at_each_level() {
        let of = |to_hit, level| {
            let numbers = SkillNumbers {
                to_hit,
                ..SkillNumbers::default()
            };
            of_numbers("toht", &numbers, level)
        };
        assert_eq!(of(Some((40, 5)), 1), Some(40));
        assert_eq!(of(Some((40, 5)), 2), Some(45));
        assert_eq!(of(Some((40, 5)), 20), Some(135));
        // the table gives a formula instead
        assert_eq!(of(None, 1), None);
        // outside 64-bit integers
        assert_eq!(of(Some((40, 5)), i64::MIN), None);
        assert_eq!(of(Some((40, i64::MAX)), 3), None);
        assert_eq!(of(Some((40, i64::MAX)), 2), None);
    }

    /// The numbers of a skill whose damage grows by another power of ten in each bracket.
    fn damaging(hit_shift: u32, synergy: &str) -> SkillNumbers {
        SkillNumbers {
            params: vec![50],
            damage: ElementalDamage {
                min: DamageByLevel {
                    first: 3,
                    steps: [10, 100, 1_000, 10_000, 100_000],
                },
                max: DamageByLevel {
                    first: 7,
                    steps: [20, 200, 2_000, 20_000, 200_000],
                },
                hit_shift,
                synergy: synergy.to_owned(),
            },
            ..SkillNumbers::default()
        }
    }

    #[tag(unit)]
    #[test]
    fn the_damage_of_a_skill_grows_by_another_amount_in_each_bracket_of_levels() {
        let whole = damaging(8, "");
        for (level, damage) in [
            (1, 3),
            (2, 13),
            (8, 73),
            (9, 173),
            (16, 873),
            (17, 1_873),
            (22, 6_873),
            (23, 16_873),
            (28, 66_873),
            (29, 166_873),
            (31, 366_873),
            // no level below 1
            (0, 3),
            (i64::MIN, 3),
        ] {
            assert_eq!(of_numbers("edmn", &whole, level), Some(damage), "{level}");
        }
        assert_eq!(of_numbers("edmn", &whole, i64::MAX), None);
    }

    /// `enms` and `exms` are in 256ths of a point, `edmn` in whole points.
    #[tag(unit)]
    #[test]
    fn the_damage_of_a_skill_is_counted_in_256ths_of_a_point_by_its_shift() {
        let of = |formula, hit_shift| of_numbers(formula, &damaging(hit_shift, ""), 2);
        // 3 + 10 and 7 + 20
        assert_eq!(of("enms", 8), Some(13 * 256));
        assert_eq!(of("exms", 8), Some(27 * 256));
        assert_eq!(of("enms", 7), Some(13 * 128));
        assert_eq!(of("exms", 0), Some(27));
        assert_eq!(of("edmn", 8), Some(13));
        // half points: 6.5
        assert_eq!(of("edmn", 7), Some(6));
        // outside 64-bit integers
        assert_eq!(of("enms", 63), None);
        assert_eq!(of("enms", 64), None);
    }

    #[tag(unit)]
    #[test]
    fn the_other_skills_add_a_percentage_to_the_damage_in_256ths() {
        let of = |formula, synergy| of_numbers(formula, &damaging(7, synergy), 1);
        // 3 points invested, 50 % each: 384 + 384 × 150 / 100, 896 + 896 × 150 / 100
        let synergy = "skill('Blessed Aim'.blvl)*par1";
        assert_eq!(of("enms", synergy), Some(960));
        assert_eq!(of("exms", synergy), Some(2240));
        // 960 / 256 = 3.75
        assert_eq!(of("edmn", synergy), Some(3));
        // 384 × 1 / 100 = 3.84
        assert_eq!(of("enms", "1"), Some(387));
        // a skill that the caller does not know
        assert_eq!(of("enms", "skill('Teleport'.blvl)*par1"), None);
        // the damage does not depend on itself
        assert_eq!(of("enms", "edmn"), None);
        assert_eq!(of("enms", "toht"), None);
        // outside 64-bit integers
        assert_eq!(of("enms", "9223372036854775807"), None);
    }

    #[tag(unit)]
    #[test]
    fn the_percent_of_the_element_raises_the_damage_with_elemental_mastery_alone() {
        let of = |formula, synergy, percent| {
            let level = FormulaLevel {
                base: 1,
                with_items: 1,
            };
            let numbers = damaging(7, synergy);
            evaluate_with_percent(formula, &numbers, level, &skill_level, percent)
        };
        // 3 and 7 points of 128: 384 + 50 %, 896 + 50 %
        assert_eq!(of("enms", "", 50), Some(576));
        assert_eq!(of("exms", "", 50), Some(1344));
        assert_eq!(of("enms", "", 0), Some(384));
        // after the percentage of the other skills: 384 + 150 % = 960, then 20 % more
        let synergy = "skill('Blessed Aim'.blvl)*par1";
        assert_eq!(of("enms", synergy, 20), Some(1152));
        // 387 × 150 / 100 = 580.5
        assert_eq!(of("enms", "1", 50), Some(580));
        // the damage without Elemental Mastery and the other values do not count it: 384 / 256
        assert_eq!(of("edmn", "", 200), Some(1));
        assert_eq!(of("par1+lvl", "", 200), Some(51));
        assert_eq!(of("unknown", "", 50), None);
    }

    #[tag(unit)]
    #[test]
    fn a_comparison_is_one_when_it_is_true_and_zero_when_it_is_not() {
        assert_eq!(
            ["4<5", "5<5", "6<5"].map(value),
            [Some(1), Some(0), Some(0)]
        );
        assert_eq!(
            ["4>5", "5>5", "6>5"].map(value),
            [Some(0), Some(0), Some(1)]
        );
        // after the additions, on both sides
        assert_eq!(value("lvl-8 < 2+3"), Some(1));
        assert_eq!(value("(lvl-8 > 2+3)"), Some(0));
    }

    #[tag(unit)]
    #[test]
    fn a_condition_chooses_between_two_values() {
        assert_eq!(value("(lvl < 13) ? 10 : 20"), Some(10));
        assert_eq!(value("(lvl < 12) ? 10 : 20"), Some(20));
        // any value but 0 is true
        assert_eq!(value("2?10:20"), Some(10));
        assert_eq!(value("-1?10:20"), Some(10));
        assert_eq!(value("0?10:20"), Some(20));
        // a condition in each branch, and as a part of a formula
        assert_eq!(value("(lvl>15)?1:((lvl>10)?2:3)"), Some(2));
        assert_eq!(value("lvl>15?1:lvl>13?2:3"), Some(3));
        assert_eq!(value("lvl>10?lvl>11?1:2:3"), Some(1));
        assert_eq!(value("((lvl<5)?0:(lvl-4)*2)+100"), Some(116));
        assert_eq!(value("min((lvl<5)?1:2,50)"), Some(2));
        // both values are calculated, the one that is not chosen too
        assert_eq!(value("1?10:5/0"), None);
        assert_eq!(value("0?5/0:20"), None);
        assert_eq!(value("(5/0)?10:20"), None);
    }

    #[tag(unit)]
    #[test]
    fn a_formula_can_use_the_numbered_formulas_of_its_skill() {
        let calcs = [
            "lvl*2",
            "clc1+par1",
            // it uses itself, alone or through another one
            "clc3+1",
            "clc5",
            "clc4",
            // no formula
            "",
            "clc1*clc2",
            "enms",
            "9",
            "10",
        ];
        let numbers = SkillNumbers {
            calcs: calcs.map(str::to_owned).to_vec(),
            ..damaging(0, "clc1")
        };
        let of = |formula| of_numbers(formula, &numbers, 12);
        assert_eq!(of("clc1"), Some(24));
        assert_eq!(of("clc2-1"), Some(73));
        // a formula used twice does not use itself
        assert_eq!(of("clc7+clc1"), Some(24 * 74 + 24));
        assert_eq!(of("clc9"), Some(9));
        // a single digit: 0 stands for 10
        assert_eq!(of("clc0"), Some(10));
        for left_out in ["clc3", "clc4", "clc5", "clc6", "clc11", "clc", "clcx"] {
            assert_eq!(of(left_out), None, "{left_out}");
        }
        // the percentage of the other skills does not read them
        assert_eq!(of("clc8"), None);
    }

    #[tag(unit)]
    #[test]
    fn a_formula_with_anything_unknown_is_not_evaluated() {
        let left_out = [
            // no formula, or only a part of one
            "",
            " ",
            "+",
            "5+",
            "*5",
            "-",
            "5 5",
            "lvl lvl",
            "Lvl",
            // parentheses and arguments that do not match
            "5)",
            "()",
            "(",
            "(5+",
            "(5 5",
            "min(5)",
            "min(5,6",
            "min 5,6)",
            "max(1,2,3)",
            "min(,5)",
            "skill('Blessed Aim'.blvl",
            "skill('Blessed Aim.blvl)",
            "skill(Blessed Aim.blvl)",
            "skill('Blessed Aim'blvl)",
            "skill 'Blessed Aim'.blvl)",
            "skill",
            // the values of a skill that are not its levels, the statistics, chance, conditions
            "edns",
            "edxs",
            "enma",
            "ulvl",
            "clc3",
            "m1en",
            "miss('abysscenter'.par1)",
            "stat('armorclass'.accr)",
            "rand(1,2)",
            "lvl >= 5",
            "lvl == 5",
            "1<2<3",
            "1<",
            "1>",
            "1<é",
            "é<1",
            "1?",
            "1?2",
            "1?2:",
            "1?:3",
            "1?2 3",
            "1:2",
            "lvl=5",
            // symbols that look like known ones
            "ln",
            "dm",
            "ln123",
            "dm13",
            "par",
            "parx",
            "pa",
            "12a",
            // text of any language, quotes
            "é",
            "5é",
            "ln12é",
            "\"5\"",
            "skill('é'.blvl)",
        ];
        for formula in left_out {
            assert_eq!(value(formula), None, "{formula:?}");
        }
    }
}
