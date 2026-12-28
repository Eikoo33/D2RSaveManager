//! The number of each rune the saves of a game mode hold, and what a rise of it means for the
//! collection: a rune picked up, or a rune made in the Horadric Cube from the runes of the rank
//! just below, which is not a find. A save holds neither an identifier nor an origin for a
//! rune: the two are told apart by comparing the numbers of two scans.

use std::collections::BTreeMap;

use d2r_core::rune_upgrades::cube_upgrade;

/// The number of each rune held, by code (`r01` … `r33`); a rune not held is not listed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RuneCounts(BTreeMap<String, u64>);

/// How a rune whose number rose between two scans came.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuneGain {
    /// At least one was picked up: the cube cannot have made them all.
    PickedUp,
    /// Every new one can have been made in the Horadric Cube from the runes lost just below.
    MadeInCube,
}

impl RuneCounts {
    /// The numbers `counts`, by code, as a store kept them.
    pub fn restore(counts: BTreeMap<String, u64>) -> Self {
        RuneCounts(counts)
    }

    /// Each rune held, by code, with its number.
    pub fn counts(&self) -> impl Iterator<Item = (&str, u64)> {
        self.0.iter().map(|(code, &count)| (code.as_str(), count))
    }

    /// Each rune more numerous in `self` than in `before`, by code, with how it came: made in
    /// the cube when the runes lost just below can have made every new one, picked up
    /// otherwise.
    pub fn gains(&self, before: &RuneCounts) -> Vec<(String, RuneGain)> {
        self.counts()
            .filter_map(|(code, now)| {
                let gained = now
                    .checked_sub(before.of(code))
                    .filter(|&gained| gained > 0)?;
                let how = if gained > made_in_cube(code, before, self) {
                    RuneGain::PickedUp
                } else {
                    RuneGain::MadeInCube
                };
                Some((code.to_owned(), how))
            })
            .collect()
    }

    /// The number of the rune `code` held, 0 when none.
    fn of(&self, code: &str) -> u64 {
        self.0.get(code).copied().unwrap_or(0)
    }
}

/// The most runes `code` the Horadric Cube can have made between `before` and `now`: the runes
/// of the rank just below that are gone, those the cube made included (runes upgraded in a row),
/// divided by the number one upgrade takes; 0 for El.
fn made_in_cube(code: &str, before: &RuneCounts, now: &RuneCounts) -> u64 {
    let Some((lower, quantity)) = cube_upgrade(code) else {
        return 0;
    };
    let supply = before.of(&lower) + made_in_cube(&lower, before, now);
    supply.saturating_sub(now.of(&lower)) / u64::from(quantity)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use d2r_test_tag::tag;

    use super::{RuneCounts, RuneGain};

    fn counts(held: &[(&str, u64)]) -> RuneCounts {
        RuneCounts::restore(
            held.iter()
                .map(|(code, count)| ((*code).to_owned(), *count))
                .collect::<BTreeMap<_, _>>(),
        )
    }

    fn gains(before: &[(&str, u64)], now: &[(&str, u64)]) -> Vec<(String, RuneGain)> {
        counts(now).gains(&counts(before))
    }

    fn gain(code: &str, how: RuneGain) -> (String, RuneGain) {
        (code.to_owned(), how)
    }

    #[tag(unit)]
    #[test]
    fn restored_numbers_are_listed_by_code() {
        let restored = counts(&[("r25", 1), ("r03", 4)]);
        assert_eq!(
            restored.counts().collect::<Vec<_>>(),
            [("r03", 4), ("r25", 1)]
        );
        assert_eq!(RuneCounts::default().counts().count(), 0);
    }

    #[tag(unit)]
    #[test]
    fn a_rune_that_appears_without_a_loss_below_is_picked_up() {
        assert_eq!(gains(&[], &[("r25", 1)]), [gain("r25", RuneGain::PickedUp)]);
        assert_eq!(
            gains(&[("r24", 2)], &[("r24", 2), ("r25", 1)]),
            [gain("r25", RuneGain::PickedUp)]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_rune_made_from_the_runes_lost_just_below_is_made_in_the_cube() {
        // 2 Ist make a Gul
        assert_eq!(
            gains(&[("r24", 2)], &[("r25", 1)]),
            [gain("r25", RuneGain::MadeInCube)]
        );
        // 3 El make an Eld, twice
        assert_eq!(
            gains(&[("r01", 7)], &[("r01", 1), ("r02", 2)]),
            [gain("r02", RuneGain::MadeInCube)]
        );
    }

    #[tag(unit)]
    #[test]
    fn more_new_runes_than_the_lost_ones_can_make_means_one_picked_up() {
        // 3 Ist lost make one Gul: the second one was picked up
        assert_eq!(
            gains(&[("r24", 3)], &[("r25", 2)]),
            [gain("r25", RuneGain::PickedUp)]
        );
        // 2 El lost cannot make an Eld
        assert_eq!(
            gains(&[("r01", 2)], &[("r02", 1)]),
            [gain("r02", RuneGain::PickedUp)]
        );
    }

    #[tag(unit)]
    #[test]
    fn runes_lost_further_below_make_a_rune_only_through_each_rank_between() {
        // 3 Mal make a single Ist, one short of a Gul
        assert_eq!(
            gains(&[("r23", 3)], &[("r25", 1)]),
            [gain("r25", RuneGain::PickedUp)]
        );
        // 4 Mal make 2 Ist, which make a Gul
        assert_eq!(
            gains(&[("r23", 4)], &[("r25", 1)]),
            [gain("r25", RuneGain::MadeInCube)]
        );
    }

    #[tag(unit)]
    #[test]
    fn el_is_never_made_in_the_cube() {
        assert_eq!(gains(&[], &[("r01", 3)]), [gain("r01", RuneGain::PickedUp)]);
    }

    #[tag(unit)]
    #[test]
    fn runes_upgraded_in_a_row_between_two_scans_are_made_in_the_cube() {
        // 9 El make 3 Eld, which make a Tir: the Eld never show
        assert_eq!(
            gains(&[("r01", 9)], &[("r03", 1)]),
            [gain("r03", RuneGain::MadeInCube)]
        );
        // 4 Ist make 2 Gul, one of which makes a Vex with a Gul held
        assert_eq!(
            gains(&[("r24", 4), ("r25", 1)], &[("r25", 1), ("r26", 1)]),
            [gain("r26", RuneGain::MadeInCube)]
        );
    }

    #[tag(unit)]
    #[test]
    fn runes_that_did_not_rise_are_not_listed() {
        assert_eq!(gains(&[("r10", 2), ("r11", 1)], &[("r10", 2)]), []);
        assert_eq!(gains(&[], &[]), []);
    }

    #[tag(unit)]
    #[test]
    fn several_runes_rising_are_listed_by_code() {
        assert_eq!(
            gains(&[("r24", 2)], &[("r25", 1), ("r30", 1)]),
            [
                gain("r25", RuneGain::MadeInCube),
                gain("r30", RuneGain::PickedUp)
            ]
        );
    }
}
