//! The two weapon sets of a character, numbered as the tabs I and II of the game, and the
//! slots of the save that hold them.
//!
//! A save does not number its hands by tab: its slots 4 and 5 are the hands of the set that was
//! in hand at the save, its slots 11 and 12 those of the other set. The header tells which tab
//! was in hand. So the two pairs of slots are exchanged for a character saved on the tab II, and
//! the same exchange gives the slot of the file back.

/// A weapon set of a character: a tab of the game, whichever was in hand at the save.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WeaponSet {
    /// Set I, the tab I of the game: the slots 4 and 5.
    #[default]
    First,
    /// Set II, the tab II of the game: the slots 11 and 12.
    Second,
}

/// Header field of a save whose tab II was in hand; 0 is the tab I.
const TAB_II_IN_HAND: u32 = 1;

impl WeaponSet {
    /// The set in hand of a save whose header field is `active_weapon`: any value but that of the
    /// tab II is read as the tab I.
    pub(crate) fn in_hand(active_weapon: u32) -> WeaponSet {
        if active_weapon == TAB_II_IN_HAND {
            WeaponSet::Second
        } else {
            WeaponSet::First
        }
    }

    /// The slot by tab of the slot `slot` of a file whose set in hand is this one, and the slot
    /// of that file of a slot by tab: the exchange is the same both ways.
    pub(crate) fn exchange_hands(self, slot: u8) -> u8 {
        match (self, slot) {
            (WeaponSet::Second, 4 | 5) => slot + 7,
            (WeaponSet::Second, 11 | 12) => slot - 7,
            _ => slot,
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::WeaponSet;

    #[tag(unit)]
    #[test]
    fn the_hands_are_exchanged_only_when_the_tab_ii_was_in_hand() {
        let exchanged = |in_hand: WeaponSet| (0..=15).map(move |slot| in_hand.exchange_hands(slot));
        assert!(exchanged(WeaponSet::First).eq(0..=15));
        assert_eq!(
            exchanged(WeaponSet::Second).collect::<Vec<u8>>(),
            [0, 1, 2, 3, 11, 12, 6, 7, 8, 9, 10, 4, 5, 13, 14, 15]
        );
    }
}
