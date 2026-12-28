//! The lines of a detail in whole points, that add up to the value shown.
//!
//! The game rounds a value down once. Each line of its detail has an exact value, often with
//! decimals. The lines are rounded down, then the points that are missing go one by one to the
//! lines with the largest decimals, so that the lines add up to the value rounded down.
//!
//! The exact values are integers over a common denominator, the `unit`: nothing is rounded before.
//! Some calculations of the game round down at several steps. The lines are then shared at each
//! step, so that they add up to the value of the game after each one.

use std::cmp::Reverse;

use super::Source;

/// The whole points of the parts of exact values `exact` / `unit`: they add up to the sum of the
/// exact values, rounded down.
///
/// Each part is rounded down, toward −∞ for a negative one: −2.5 is −3 and has 0.5 as its decimal
/// part. The missing points, always fewer than the parts with decimals, then go one by one to the
/// largest decimal parts, the first part first when two are equal. A whole part never changes, and
/// the others are less than one point from their exact value.
pub(super) fn shared(exact: &[i64], unit: i64) -> Vec<i64> {
    let mut parts: Vec<i64> = exact.iter().map(|part| part.div_euclid(unit)).collect();
    let decimals = |index: usize| exact[index].rem_euclid(unit);
    let mut order: Vec<usize> = (0..exact.len()).collect();
    // a stable sort: the first of two equal decimals stays first
    order.sort_by_key(|&index| Reverse(decimals(index)));
    let missing = exact.iter().sum::<i64>().div_euclid(unit) - parts.iter().sum::<i64>();
    for (_, index) in (0..missing).zip(order) {
        parts[index] += 1;
    }
    parts
}

/// The lines `lines`, of exact values over `unit`, in whole points ([`shared`]).
pub(super) fn shared_lines(lines: Vec<(Source, i64)>, unit: i64) -> Vec<(Source, i64)> {
    let (sources, exact): (Vec<Source>, Vec<i64>) = lines.into_iter().unzip();
    sources.into_iter().zip(shared(&exact, unit)).collect()
}

/// The lines `lines` of a damage, of exact minimum and maximum over `unit`, in whole points: the
/// minimums and the maximums are shared separately ([`shared`]).
pub(super) fn shared_bounds(lines: Vec<(Source, i64, i64)>, unit: i64) -> Vec<(Source, i64, i64)> {
    let of = |bound: fn(&(Source, i64, i64)) -> i64| {
        shared(&lines.iter().map(bound).collect::<Vec<_>>(), unit)
    };
    let bounds = of(|line| line.1).into_iter().zip(of(|line| line.2));
    let sources = lines.iter().map(|(source, ..)| source.clone());
    let lines = sources.zip(bounds);
    lines
        .map(|(source, (min, max))| (source, min, max))
        .collect()
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{shared, shared_bounds, shared_lines};
    use crate::statistics::Source;

    /// A mercenary of base damage 56–64, with 185 % of strength and the 190 % of Might: 103.6 and
    /// 118.4, then 106.4 and 121.6. Its damage is 266–304.
    #[tag(unit)]
    #[test]
    fn the_missing_point_goes_to_the_largest_decimals_of_each_bound() {
        let line = |source: Source, percent: i64| (source, 56 * percent, 64 * percent);
        let lines = vec![
            line(Source::Base, 100),
            line(Source::Strength, 185),
            line(Source::Percent, 190),
        ];
        assert_eq!(
            shared_bounds(lines.clone(), 100),
            [
                (Source::Base, 56, 64),
                (Source::Strength, 104, 118),
                (Source::Percent, 106, 122),
            ]
        );
        // without Might, 159.6 and 182.4 are 159 and 182: no point is missing
        assert_eq!(
            shared_bounds(lines[..2].to_vec(), 100),
            [(Source::Base, 56, 64), (Source::Strength, 103, 118)]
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
}
