//! The lines of a detail in whole points, that add up to the value shown.
//!
//! The game rounds a value down. Each line of its detail has an exact value, often with
//! decimals. The lines are rounded down, then the points that are missing go one by one to the
//! lines with the largest decimals, so that the lines add up to the value rounded down.
//!
//! The exact values are integers over a common denominator, the `unit`: nothing is rounded before.
//! Some calculations of the game round down at several steps ([`Steps`]).

use std::cmp::Reverse;

use super::Source;

/// The whole points of the parts of exact values `exact` / `unit`, that add up to `total`: each
/// part is rounded down, then the missing points go one by one to the largest decimal parts, the
/// first part first when two are equal. A whole part never changes, and the others are less than one
/// point from their exact value. `None` when no such parts add up to `total`.
///
/// Each part is rounded down, toward −∞ for a negative one: −2.5 is −3 and has 0.5 as its decimal
/// part.
fn shared_to(exact: &[i64], unit: i64, total: i64) -> Option<Vec<i64>> {
    shared_first(exact, unit, total, |_| false)
}

/// The same, the missing points going to the parts whose index `is_first` before the others.
fn shared_first(
    exact: &[i64],
    unit: i64,
    total: i64,
    is_first: impl Fn(usize) -> bool,
) -> Option<Vec<i64>> {
    let mut parts: Vec<i64> = exact.iter().map(|part| part.div_euclid(unit)).collect();
    let decimals = |index: usize| exact[index].rem_euclid(unit);
    let mut order: Vec<usize> = (0..exact.len()).collect();
    order.retain(|&index| decimals(index) != 0);
    // a stable sort: the first of two equal decimals stays first
    order.sort_by_key(|&index| (!is_first(index), Reverse(decimals(index))));
    let missing = usize::try_from(total - parts.iter().sum::<i64>()).ok()?;
    for &index in order.get(..missing)? {
        parts[index] += 1;
    }
    Some(parts)
}

/// The whole points of the parts of exact values `exact` / `unit`: they add up to the sum of the
/// exact values, rounded down ([`shared_to`]).
pub(super) fn shared(exact: &[i64], unit: i64) -> Vec<i64> {
    let total = exact.iter().sum::<i64>().div_euclid(unit);
    shared_to(exact, unit, total).expect("fewer missing points than parts with decimals")
}

/// The whole points of the ranges of exact bounds `exact` / `unit`, a minimum and a maximum that is
/// not below it: the minimums add up to their exact sum rounded down, and so do the maximums. No
/// minimum goes above its maximum.
///
/// A range whose two bounds have the same whole part is narrow. Its minimum gets a point after those
/// of the others. Its maximum then gets one before those of the others.
pub(super) fn shared_ranges(exact: &[[i64; 2]], unit: i64) -> Vec<[i64; 2]> {
    let floor = |index: usize, bound: usize| exact[index][bound].div_euclid(unit);
    let is_narrow = |index: usize| floor(index, 0) == floor(index, 1);
    let of = |bound: usize, is_first: &dyn Fn(usize) -> bool| {
        let parts: Vec<i64> = exact.iter().map(|range| range[bound]).collect();
        let total = parts.iter().sum::<i64>().div_euclid(unit);
        shared_first(&parts, unit, total, is_first)
            .expect("fewer missing points than parts with decimals")
    };
    let min = of(0, &|index| !is_narrow(index));
    let max = of(1, &|index| min[index] > floor(index, 1));
    min.iter().zip(max).map(|(&min, max)| [min, max]).collect()
}

/// The lines `lines`, of exact values over `unit`, in whole points ([`shared`]).
pub(super) fn shared_lines(lines: Vec<(Source, i64)>, unit: i64) -> Vec<(Source, i64)> {
    let (sources, exact): (Vec<Source>, Vec<i64>) = lines.into_iter().unzip();
    sources.into_iter().zip(shared(&exact, unit)).collect()
}

/// The lines of a value that the game computes in several steps, each one rounded down. The value
/// has `N` bounds, computed separately: the minimum and the maximum of a damage.
///
/// Each line keeps its exact value, never rounded, and its whole numbers after the last step, that
/// add up to the value of the game.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Steps<const N: usize> {
    lines: Vec<Line<N>>,
    /// The denominator of the exact values.
    unit: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Line<const N: usize> {
    source: Source,
    exact: [i64; N],
    whole: [i64; N],
}

impl<const N: usize> Steps<N> {
    /// A first step: the lines `lines`, of exact values over `unit`.
    pub(super) fn of(lines: Vec<(Source, [i64; N])>, unit: i64) -> Steps<N> {
        let (sources, exact): (Vec<Source>, Vec<[i64; N]>) = lines.into_iter().unzip();
        let whole = each_bound(&exact, |_, exact| shared(exact, unit));
        Steps::from_both(sources, exact.into_iter().zip(whole), unit)
    }

    /// The lines of `sources` with their exact value over `unit` and their whole numbers after the
    /// steps of the game.
    pub(super) fn from_both(
        sources: Vec<Source>,
        values: impl Iterator<Item = ([i64; N], [i64; N])>,
        unit: i64,
    ) -> Steps<N> {
        let lines = sources.into_iter().zip(values);
        let lines = lines.map(|(source, (exact, whole))| Line {
            source,
            exact,
            whole,
        });
        Steps {
            lines: lines.collect(),
            unit,
        }
    }

    /// The bounds of the value after the last step.
    pub(super) fn bounds(&self) -> [i64; N] {
        self.sums(|line| &line.whole)
    }

    /// The exact value of the bounds, over the unit that comes with them.
    pub(super) fn exact(&self) -> ([i64; N], i64) {
        (self.sums(|line| &line.exact), self.unit)
    }

    /// The same exact lines, the value of the game being `bounds`: less than one point from the
    /// exact value.
    pub(super) fn rounded_to(self, bounds: [i64; N]) -> Steps<N> {
        let exact: Vec<[i64; N]> = self.lines.iter().map(|line| line.exact).collect();
        let whole = each_bound(&exact, |bound, exact| {
            shared_to(exact, self.unit, bounds[bound]).expect("the exact value rounded")
        });
        let lines = self.lines.into_iter().zip(whole);
        Steps {
            lines: lines.map(|(line, whole)| Line { whole, ..line }).collect(),
            unit: self.unit,
        }
    }

    fn sums(&self, value: impl Fn(&Line<N>) -> &[i64; N]) -> [i64; N] {
        std::array::from_fn(|bound| self.lines.iter().map(|line| value(line)[bound]).sum())
    }

    /// One more step: each bound multiplied by its factor of `times`, then divided by `divisor`.
    pub(super) fn scaled(self, times: [i64; N], divisor: i64) -> Steps<N> {
        self.raised(times, Vec::new(), divisor)
    }

    /// One more step: each bound multiplied by its factor of `times`, then each line of `added`,
    /// that is its number of times the whole value, all divided by `divisor`.
    pub(super) fn raised(
        self,
        times: [i64; N],
        added: Vec<(Source, i64)>,
        divisor: i64,
    ) -> Steps<N> {
        let next = |value: fn(&Line<N>) -> &[i64; N]| -> Vec<[i64; N]> {
            let sums = self.sums(value);
            let lines = self.lines.iter().map(value);
            let lines = lines.map(|line| std::array::from_fn(|bound| line[bound] * times[bound]));
            let added = added
                .iter()
                .map(|&(_, factor)| sums.map(|sum| sum * factor));
            lines.chain(added).collect()
        };
        let exact = next(|line| &line.exact);
        let whole = each_bound(&next(|line| &line.whole), |_, whole| shared(whole, divisor));
        let sources = self.lines.iter().map(|line| line.source.clone());
        let sources = sources.chain(added.iter().map(|(source, _)| source.clone()));
        Steps::from_both(
            sources.collect(),
            exact.into_iter().zip(whole),
            self.unit * divisor,
        )
    }

    /// The lines of these steps and of `other`, whose values add up: one line for each source, at its
    /// first place. The empty ones are left out.
    pub(super) fn and(self, other: Steps<N>) -> Steps<N> {
        let over = |unit: i64| {
            move |line: Line<N>| Line {
                exact: line.exact.map(|value| value * unit),
                ..line
            }
        };
        let unit = self.unit * other.unit;
        let mut lines: Vec<Line<N>> = self.lines.into_iter().map(over(other.unit)).collect();
        for more in other.lines.into_iter().map(over(self.unit)) {
            match lines.iter_mut().find(|line| line.source == more.source) {
                Some(line) => {
                    for bound in 0..N {
                        line.exact[bound] += more.exact[bound];
                        line.whole[bound] += more.whole[bound];
                    }
                }
                None => lines.push(more),
            }
        }
        lines.retain(|line| line.exact != [0; N]);
        Steps { lines, unit }
    }

    /// The lines in whole points, that add up to the value of the game. They are shared once, from
    /// their exact values. When this cannot give the value, they are those of the steps, shared at
    /// each one.
    pub(super) fn shared(self) -> Vec<(Source, [i64; N])> {
        let value = self.bounds();
        let exact: Vec<[i64; N]> = self.lines.iter().map(|line| line.exact).collect();
        let lines = each_bound(&exact, |bound, exact| {
            let of_the_steps = || self.lines.iter().map(|line| line.whole[bound]).collect();
            shared_to(exact, self.unit, value[bound]).unwrap_or_else(of_the_steps)
        });
        let sources = self.lines.iter().map(|line| line.source.clone());
        sources.zip(lines).collect()
    }
}

/// The parts that `share` makes of the parts `parts`, each bound apart.
fn each_bound<const N: usize>(
    parts: &[[i64; N]],
    share: impl Fn(usize, &[i64]) -> Vec<i64>,
) -> Vec<[i64; N]> {
    let bounds: [Vec<i64>; N] = std::array::from_fn(|bound| {
        let parts: Vec<i64> = parts.iter().map(|part| part[bound]).collect();
        share(bound, &parts)
    });
    let lines = 0..parts.len();
    lines
        .map(|line| std::array::from_fn(|bound| bounds[bound][line]))
        .collect()
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{Steps, shared, shared_lines, shared_ranges};
    use crate::statistics::Source;

    /// A mercenary of base damage 56–64, with 185 % of strength and the 190 % of Might: 103.6 and
    /// 118.4, then 106.4 and 121.6. Its damage is 266–304.
    #[tag(unit)]
    #[test]
    fn the_missing_point_goes_to_the_largest_decimals_of_each_bound() {
        let line = |source: Source, percent: i64| (source, [56 * percent, 64 * percent]);
        let lines = vec![
            line(Source::Base, 100),
            line(Source::Strength, 185),
            line(Source::Percent, 190),
        ];
        assert_eq!(
            Steps::of(lines.clone(), 100).shared(),
            [
                (Source::Base, [56, 64]),
                (Source::Strength, [104, 118]),
                (Source::Percent, [106, 122]),
            ]
        );
        // without Might, 159.6 and 182.4 are 159 and 182: no point is missing
        assert_eq!(
            Steps::of(lines[..2].to_vec(), 100).shared(),
            [(Source::Base, [56, 64]), (Source::Strength, [103, 118])]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_first_of_two_equal_decimals_gets_the_point() {
        // 12.5 and 12.5 are 25
        assert_eq!(shared(&[25, 25], 2), [13, 12]);
        let lines = vec![(Source::Base, 25), (Source::Percent, 25)];
        assert_eq!(
            shared_lines(lines, 2),
            [(Source::Base, 13), (Source::Percent, 12)]
        );
        // 0.25, 0.75, 0.5, 0.75 and 0.75 are 3
        assert_eq!(shared(&[1, 3, 2, 3, 3], 4), [0, 1, 0, 1, 1]);
        // 0.75, 0.5, 0.75 and 0.5 are 2.5
        assert_eq!(shared(&[3, 2, 3, 2], 4), [1, 0, 1, 0]);
    }

    #[tag(unit)]
    #[test]
    fn a_whole_part_and_an_empty_one_never_change() {
        assert_eq!(shared(&[], 100), Vec::<i64>::new());
        assert_eq!(shared(&[300, -200, 0], 100), [3, -2, 0]);
        // 3, 0, 0.6 and 0.6 are 4.2
        assert_eq!(shared(&[300, 0, 60, 60], 100), [3, 0, 1, 0]);
        // 3 and 0.9 are 3.9
        assert_eq!(shared(&[300, 90], 100), [3, 0]);
    }

    /// 0.75 to 0.75, 0.25 to 1.75: the only point of the minimums goes to the second range, which
    /// has room for it.
    #[tag(unit)]
    #[test]
    fn a_minimum_that_is_rounded_up_never_goes_above_its_maximum() {
        assert_eq!(shared_ranges(&[[3, 3], [1, 7]], 4), [[0, 1], [1, 1]]);
        // 0.5 to 0.5, and 0.5 to 0.75: the first minimum gets the point, and its maximum too
        assert_eq!(shared_ranges(&[[2, 2], [2, 3]], 4), [[1, 1], [0, 0]]);
        assert_eq!(shared_ranges(&[], 4), Vec::<[i64; 2]>::new());
    }

    /// Every list of three ranges between 0 and 11 over the units 1 to 5.
    #[tag(unit)]
    #[test]
    fn the_ranges_add_up_and_stay_in_order_within_one_point_of_their_exact_bounds() {
        let ranges = (0..12).flat_map(|min| (min..12).map(move |max| [min, max]));
        let ranges: Vec<[i64; 2]> = ranges.collect();
        for unit in 1..=5 {
            for number in 0..ranges.len().pow(3) {
                let of = |rank| ranges[number / ranges.len().pow(rank) % ranges.len()];
                let exact = [of(0), of(1), of(2)];
                let whole = shared_ranges(&exact, unit);
                for bound in [0, 1] {
                    let sum: i64 = whole.iter().map(|range| range[bound]).sum();
                    let of_the_exact: i64 = exact.iter().map(|range| range[bound]).sum();
                    assert_eq!(sum, of_the_exact.div_euclid(unit), "{exact:?} {unit}");
                    let far = |(whole, exact): (&[i64; 2], [i64; 2])| {
                        (whole[bound] * unit - exact[bound]).abs() >= unit
                    };
                    assert!(!whole.iter().zip(exact).any(far), "{exact:?} {unit}");
                }
                assert!(
                    whole.iter().all(|[min, max]| min <= max),
                    "{exact:?} {unit}"
                );
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn the_lines_of_a_value_rounded_up_add_up_to_it() {
        // 1.5 and 0.75 are 2.25
        let steps = Steps::of(vec![(Source::Base, [6]), (Source::Percent, [3])], 4);
        assert_eq!((steps.exact(), steps.bounds()), (([9], 4), [2]));
        let rounded = steps.rounded_to([3]);
        assert_eq!((rounded.exact(), rounded.bounds()), (([9], 4), [3]));
        assert_eq!(
            rounded.shared(),
            [(Source::Base, [2]), (Source::Percent, [1])]
        );
    }

    /// Rounded down, −2.5 is −3, with 0.5 to share.
    #[tag(unit)]
    #[test]
    fn a_negative_part_is_rounded_toward_minus_infinity() {
        // 10 − 2.5 is 7.5
        assert_eq!(shared(&[1000, -250], 100), [10, -3]);
        // 10.75 − 2.5 is 8.25: the decimals are 0.75 and 0.5
        assert_eq!(shared(&[1075, -250], 100), [11, -3]);
        // 10.25 − 2.25 is 8: the decimals are 0.25 and 0.75
        assert_eq!(shared(&[1025, -225], 100), [10, -2]);
        // −1.5 and −1.5 are −3
        assert_eq!(shared(&[-150, -150], 100), [-1, -2]);
    }

    /// Every list of four parts from −12 to 12, over the units 1 to 7.
    #[tag(unit)]
    #[test]
    fn the_parts_add_up_and_stay_within_one_point_of_their_exact_value() {
        for unit in 1..=7 {
            for number in 0..25_i64.pow(4) {
                let exact = [0, 1, 2, 3].map(|rank| number / 25_i64.pow(rank) % 25 - 12);
                let parts = shared(&exact, unit);
                let sum: i64 = parts.iter().sum();
                assert_eq!(sum, exact.iter().sum::<i64>().div_euclid(unit), "{exact:?}");
                let far = |(part, exact): (&i64, i64)| (part * unit - exact).abs() >= unit;
                assert!(!parts.iter().zip(exact).any(far), "{exact:?} {unit}");
            }
        }
    }

    /// Holy Fire 29 of Qarom: 79.5, 333.9 and 159 are 572.4 for one hit, so 572, which counts
    /// twice. The minimum counts once.
    #[tag(unit)]
    #[test]
    fn the_lines_of_several_steps_are_shared_once_from_their_exact_values() {
        let lines = vec![
            (Source::Base, [795, 795]),
            (Source::Strength, [3339, 3339]),
            (Source::Percent, [1590, 1590]),
        ];
        let hit = Steps::of(lines, 10);
        assert_eq!(hit.bounds(), [572, 572]);
        let around = hit.scaled([1, 2], 1);
        assert_eq!(around.bounds(), [572, 1144]);
        assert_eq!(
            around.shared(),
            [
                (Source::Base, [79, 159]),
                (Source::Strength, [334, 667]),
                (Source::Percent, [159, 318]),
            ]
        );
    }

    /// Holy Shock of a reference save: 176 and 126.72 are 302.72 for one hit, so 302, then 604. The
    /// lines rounded down are already 352 and 253.
    #[tag(unit)]
    #[test]
    fn the_lines_are_shared_at_each_step_when_a_single_share_is_above_the_value() {
        let lines = vec![(Source::Base, [17600]), (Source::Percent, [12672])];
        let around = Steps::of(lines, 100).scaled([2], 1);
        assert_eq!(
            around.shared(),
            [(Source::Base, [352]), (Source::Percent, [252])]
        );
    }

    /// 10.5 with 50 %: 10 and 5 in the game. The exact values are 10.5 and 5.25.
    #[tag(unit)]
    #[test]
    fn a_line_added_by_a_step_is_a_part_of_the_whole_value() {
        let raised = Steps::of(vec![(Source::Base, [21, 42])], 2).raised(
            [100, 100],
            vec![(Source::Percent, 50)],
            100,
        );
        assert_eq!(raised.bounds(), [15, 31]);
        assert_eq!(
            raised.shared(),
            [(Source::Base, [10, 21]), (Source::Percent, [5, 10])]
        );
    }

    /// The game adds 1.5 + 0.5 = 2 and 2.5 + 0.5 = 3. The two parts of one source are 4. A source
    /// keeps the place of its first line, even an empty one.
    #[tag(unit)]
    #[test]
    fn a_source_of_two_values_has_one_line_shared_once() {
        let of = |lines: &[(Source, i64, i64)], unit| {
            let lines = lines.iter().cloned();
            Steps::of(
                lines
                    .map(|(source, min, max)| (source, [min, max]))
                    .collect(),
                unit,
            )
        };
        let weapon = [
            (Source::Dexterity, 0, 0),
            (Source::Strength, 0, 0),
            (Source::Percent, 3, 3),
            (Source::Base, 1, 1),
        ];
        let own = [
            (Source::Quest, 2, 1),
            (Source::Dexterity, 4, 4),
            (Source::Percent, 10, 10),
        ];
        let both = of(&weapon, 2).and(of(&own, 4));
        assert_eq!(both.bounds(), [6, 5]);
        assert_eq!(
            both.shared(),
            [
                (Source::Dexterity, [1, 1]),
                (Source::Percent, [4, 4]),
                (Source::Base, [1, 0]),
                (Source::Quest, [0, 0]),
            ]
        );
    }

    /// Two parts of 0 to 40 fourths of a point, multiplied by 1 to 4 after they are rounded down:
    /// the lines are those of a single share when one gives the value.
    #[tag(unit)]
    #[test]
    fn a_whole_line_never_changes_when_a_single_share_gives_the_value() {
        for number in 0..41 * 41 * 4 {
            let exact = [number / 4 % 41, number / 164];
            let times = number % 4 + 1;
            let lines = vec![(Source::Base, [exact[0]]), (Source::Percent, [exact[1]])];
            let steps = Steps::of(lines, 4).scaled([times], 1);
            let value = (exact[0] + exact[1]) / 4 * times;
            assert_eq!(steps.bounds(), [value]);
            let shared = steps.shared();
            assert_eq!(shared.iter().map(|(_, [part])| part).sum::<i64>(), value);
            let exact = exact.map(|part| part * times);
            let [floors, ceilings] = [0, 3].map(|up| exact.map(|part| (part + up) / 4));
            let sum = |parts: [i64; 2]| parts.iter().sum::<i64>();
            if (sum(floors)..=sum(ceilings)).contains(&value) {
                for (index, (_, [part])) in shared.iter().enumerate() {
                    let bounds = floors[index]..=ceilings[index];
                    assert!(bounds.contains(part), "{exact:?} {times}");
                }
            }
        }
    }
}
