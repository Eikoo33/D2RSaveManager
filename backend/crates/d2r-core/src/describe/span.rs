//! Values a stat can take, from the lowest to the highest: a single one for the stat of a saved
//! item, all those the game picks from for a row of the tables.

use super::text_format::Arg;

/// Values from `min` to `max`, equal for a single value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Span {
    /// The lowest value.
    pub(super) min: i64,
    /// The highest value.
    pub(super) max: i64,
}

impl Span {
    /// The single value `value`.
    pub(super) fn fixed(value: impl Into<i64>) -> Span {
        let value = value.into();
        Span {
            min: value,
            max: value,
        }
    }

    /// The values `convert` gives for these, its result only growing or only decreasing from the
    /// lowest one to the highest one.
    pub(super) fn map(self, convert: impl Fn(i64) -> i64) -> Span {
        let (first, last) = (convert(self.min), convert(self.max));
        Span {
            min: first.min(last),
            max: first.max(last),
        }
    }

    /// The sums of one of these values and one of `other`.
    pub(super) fn plus(self, other: Span) -> Span {
        Span {
            min: self.min + other.min,
            max: self.max + other.max,
        }
    }

    /// The argument of a game text: a number, or a range.
    pub(super) fn arg(self) -> Arg<'static> {
        Arg::Range(self.min, self.max)
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{Arg, Span};

    const RANGE: Span = Span { min: -20, max: -10 };

    #[tag(unit)]
    #[test]
    fn a_single_value_is_its_two_ends() {
        assert_eq!(Span::fixed(7), Span { min: 7, max: 7 });
    }

    #[tag(unit)]
    #[test]
    fn the_ends_converted_stay_in_order() {
        assert_eq!(RANGE.map(|value| value * 2), Span { min: -40, max: -20 });
        assert_eq!(RANGE.map(i64::abs), Span { min: 10, max: 20 });
    }

    #[tag(unit)]
    #[test]
    fn a_sum_adds_each_end() {
        assert_eq!(
            RANGE.plus(Span { min: 1, max: 5 }),
            Span { min: -19, max: -5 }
        );
    }

    #[tag(unit)]
    #[test]
    fn the_argument_of_a_text_is_the_range_of_the_values() {
        assert_eq!(RANGE.arg(), Arg::Range(-20, -10));
    }
}
