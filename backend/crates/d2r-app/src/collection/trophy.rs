//! A trophy: a dated collection complete at 100 %, kept read-only once it ends. It keeps its
//! start date, its end date and its finds; neither the start snapshot nor the numbers of runes.

use std::collections::BTreeMap;

use crate::collection::dated_collection::DatedCollection;
use crate::collection::mode_collection::{Collection, Find};
use crate::time::timestamp::Timestamp;

/// A dated collection complete at 100 %.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trophy {
    collection: Collection,
    ended_at: Timestamp,
}

impl Trophy {
    /// The trophy of the complete collection `dated`; none while it is in progress.
    pub fn of(dated: &DatedCollection) -> Option<Self> {
        let ended_at = dated.ended_at()?;
        let finds = dated
            .collection()
            .finds()
            .map(|(key, find)| (key.to_owned(), *find))
            .collect();
        Some(Self::restore(dated.started_at(), ended_at, finds))
    }

    /// The trophy started at `started_at`, ended at `ended_at`, holding `finds` by key, as a
    /// store kept it.
    pub fn restore(
        started_at: Timestamp,
        ended_at: Timestamp,
        finds: BTreeMap<String, Find>,
    ) -> Self {
        Self {
            collection: Collection::restore(started_at, finds, None),
            ended_at,
        }
    }

    /// When the dated collection was started.
    pub fn started_at(&self) -> Timestamp {
        self.collection.started_at()
    }

    /// When the dated collection was complete.
    pub fn ended_at(&self) -> Timestamp {
        self.ended_at
    }

    /// The finds of the trophy.
    pub fn collection(&self) -> &Collection {
        &self.collection
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::num::NonZeroU32;

    use d2r_core::collection_catalogue::Catalogue;
    use d2r_game_data::game_kind::GameKind;
    use d2r_test_tag::tag;

    use super::Trophy;
    use crate::collection::dated_collection::{DatedCollection, SeenInMode};
    use crate::collection::mode_collection::Collection;
    use crate::collection::rune_counts::RuneCounts;
    use crate::collection::start_snapshot::StartSnapshot;
    use crate::scan::item_identities::SeenItem;
    use crate::scan::item_identity::ItemIdentity;
    use crate::time::timestamp::Timestamp;

    /// 2026-01-01T00:00:00Z.
    const NEW_YEAR: i64 = 1_767_225_600_000;

    fn at(minutes: i64) -> Timestamp {
        Timestamp::from_millis(NEW_YEAR + minutes * 60_000)
    }

    fn catalogue() -> &'static Catalogue {
        Catalogue::game(GameKind::Warlock)
    }

    /// A dated collection started at `at(0)` whose scan at `at(5)` saw `entries` entries of the
    /// catalogue, each in an item of its own, and one Gul.
    fn dated(entries: usize) -> DatedCollection {
        let runes = RuneCounts::restore(BTreeMap::from([("r25".to_owned(), 1)]));
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([], runes.clone()));
        let items: Vec<SeenItem<'_>> = (1..)
            .zip(catalogue().entries().iter().take(entries))
            .map(|(identifier, entry)| SeenItem {
                key: &entry.key,
                identity: ItemIdentity::Id(NonZeroU32::new(identifier).expect("not zero")),
            })
            .collect();
        let seen = SeenInMode {
            at: at(5),
            chronicle: &[],
            items: &items,
            runes: Some(&runes),
        };
        dated.record(&seen, catalogue());
        dated
    }

    #[tag(unit)]
    #[test]
    fn a_dated_collection_in_progress_is_no_trophy() {
        assert_eq!(Trophy::of(&dated(3)), None);
    }

    #[tag(unit)]
    #[test]
    fn a_complete_dated_collection_is_a_trophy_with_its_dates_and_finds_only() {
        let dated = dated(catalogue().entries().len());
        let trophy = Trophy::of(&dated).expect("complete");
        assert_eq!(trophy.started_at(), at(0));
        assert_eq!(trophy.ended_at(), at(5));
        let finds: BTreeMap<_, _> = dated
            .collection()
            .finds()
            .map(|(key, find)| (key.to_owned(), *find))
            .collect();
        assert_eq!(
            trophy.collection(),
            &Collection::restore(at(0), finds.clone(), None)
        );
        assert_eq!(trophy, Trophy::restore(at(0), at(5), finds));
    }
}
