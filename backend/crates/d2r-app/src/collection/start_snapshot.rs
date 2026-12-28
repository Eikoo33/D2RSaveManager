//! What the saves of a game mode held when a dated collection started: the identity of each
//! item and the number of each rune. An item of the snapshot never enters the dated collection.

use std::collections::BTreeSet;

use crate::collection::rune_counts::RuneCounts;
use crate::scan::item_identity::ItemIdentity;

/// The items and the runes the saves of a game mode held at the start of a dated collection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartSnapshot {
    identities: BTreeSet<ItemIdentity>,
    runes: RuneCounts,
}

impl StartSnapshot {
    /// The snapshot of the items of identities `identities` (every item of the mode, catalogue
    /// entry or not, socketed items included) and of the runes `runes`.
    pub fn new(identities: impl IntoIterator<Item = ItemIdentity>, runes: RuneCounts) -> Self {
        Self {
            identities: identities.into_iter().collect(),
            runes,
        }
    }

    /// Whether an item of identity `identity` was held at the start.
    pub fn holds(&self, identity: ItemIdentity) -> bool {
        self.identities.contains(&identity)
    }

    /// The number of each rune held at the start.
    pub fn runes(&self) -> &RuneCounts {
        &self.runes
    }

    /// Adds the items of identities `identities` to the snapshot; how many it did not hold.
    pub fn add(&mut self, identities: impl IntoIterator<Item = ItemIdentity>) -> usize {
        identities
            .into_iter()
            .filter(|identity| self.identities.insert(*identity))
            .count()
    }

    /// The identity of each item held at the start, sorted, each once.
    pub fn identities(&self) -> impl Iterator<Item = ItemIdentity> + '_ {
        self.identities.iter().copied()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::num::NonZeroU32;

    use d2r_test_tag::tag;

    use super::StartSnapshot;
    use crate::collection::rune_counts::RuneCounts;
    use crate::scan::item_identity::ItemIdentity;

    fn id(identifier: u32) -> ItemIdentity {
        ItemIdentity::Id(NonZeroU32::new(identifier).expect("not zero"))
    }

    #[tag(unit)]
    #[test]
    fn the_snapshot_holds_the_items_it_was_taken_with() {
        let snapshot = StartSnapshot::new(
            [id(0xCAFE), ItemIdentity::Content(0xAB)],
            RuneCounts::default(),
        );
        assert!(snapshot.holds(id(0xCAFE)));
        assert!(snapshot.holds(ItemIdentity::Content(0xAB)));
        assert!(!snapshot.holds(id(0xBEEF)));
    }

    #[tag(unit)]
    #[test]
    fn an_item_of_identifier_zero_is_held_only_with_the_same_content() {
        let snapshot = StartSnapshot::new([ItemIdentity::Content(0xAB)], RuneCounts::default());
        assert!(!snapshot.holds(ItemIdentity::Content(0xAC)));
        assert!(!snapshot.holds(id(0xAB)));
    }

    #[tag(unit)]
    #[test]
    fn the_snapshot_gives_back_its_identities_sorted_each_once() {
        let snapshot = StartSnapshot::new(
            [
                ItemIdentity::Content(0xAB),
                id(0xCAFE),
                id(0x12),
                id(0xCAFE),
            ],
            RuneCounts::default(),
        );
        assert_eq!(
            snapshot.identities().collect::<Vec<_>>(),
            [id(0x12), id(0xCAFE), ItemIdentity::Content(0xAB)]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_items_added_to_the_snapshot_are_held_and_counted_once() {
        let mut snapshot = StartSnapshot::new([id(1)], RuneCounts::default());
        assert_eq!(snapshot.add([id(1), id(2), id(3), id(2)]), 2);
        assert!(snapshot.holds(id(2)));
        assert!(snapshot.holds(id(3)));
        assert_eq!(snapshot.identities().count(), 3);
    }

    #[tag(unit)]
    #[test]
    fn the_snapshot_keeps_the_number_of_each_rune() {
        let runes = RuneCounts::restore(BTreeMap::from([("r25".to_owned(), 2)]));
        assert_eq!(StartSnapshot::new([], runes.clone()).runes(), &runes);
    }
}
