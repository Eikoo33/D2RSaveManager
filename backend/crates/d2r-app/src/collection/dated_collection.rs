//! The dated collection of a game mode: only what is found after its start. A snapshot taken
//! at the start keeps out every item the saves held then. Complete at 100 %, it keeps its end
//! date and records nothing more: it becomes a trophy.

use d2r_core::collection_catalogue::Catalogue;

use crate::collection::item_identity::ItemIdentity;
use crate::collection::mode_collection::{Collection, Recorded, Recording, Sighting};
use crate::collection::rune_counts::{RuneCounts, RuneGain};
use crate::collection::start_snapshot::StartSnapshot;
use crate::time::timestamp::Timestamp;

/// An entry of the catalogue held by a complete item a scan saw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeenItem<'a> {
    /// Key of the entry of the catalogue.
    pub key: &'a str,
    /// Identity of the item that holds it.
    pub identity: ItemIdentity,
}

/// What a scan saw of a game mode, for its dated collection.
#[derive(Clone, Copy, Debug)]
pub struct SeenInMode<'a> {
    /// When the scan ended.
    pub at: Timestamp,
    /// The finds of the Chronicles of the mode ([`Sighting::chronicle`]).
    pub chronicle: &'a [Sighting],
    /// The entries of the catalogue held by complete items, socketed items included.
    pub items: &'a [SeenItem<'a>],
    /// The number of each rune held; none when a save of the mode could not be read.
    pub runes: Option<&'a RuneCounts>,
}

/// What a recording changed in a dated collection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DatedRecorded {
    /// Entries found for the first time.
    pub new_finds: usize,
    /// Finds of a scan that take the date and source of the Chronicle.
    pub updated: usize,
    /// The number of each rune held replaced the one kept.
    pub runes_counted: bool,
    /// The recording made the collection complete.
    pub completed: bool,
}

/// A dated collection, in progress or complete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatedCollection {
    collection: Collection,
    snapshot: StartSnapshot,
    ended_at: Option<Timestamp>,
}

impl DatedCollection {
    /// A dated collection started at `at`, with nothing found yet; `snapshot` is what the saves
    /// of the mode held then.
    pub fn start(at: Timestamp, snapshot: StartSnapshot) -> Self {
        let mut collection = Collection::start(at);
        collection.keep_rune_counts(snapshot.runes().clone());
        Self {
            collection,
            snapshot,
            ended_at: None,
        }
    }

    /// The dated collection holding the finds and rune numbers of `collection`, started with
    /// `snapshot`, complete at `ended_at` (none while in progress), as a store kept it.
    pub fn restore(
        collection: Collection,
        snapshot: StartSnapshot,
        ended_at: Option<Timestamp>,
    ) -> Self {
        Self {
            collection,
            snapshot,
            ended_at,
        }
    }

    /// When the collection was started.
    pub fn started_at(&self) -> Timestamp {
        self.collection.started_at()
    }

    /// What the saves of the mode held at the start.
    pub fn snapshot(&self) -> &StartSnapshot {
        &self.snapshot
    }

    /// When the collection was complete; none while it is in progress.
    pub fn ended_at(&self) -> Option<Timestamp> {
        self.ended_at
    }

    /// The finds of the collection, and the number of each rune its last recorded scan saw.
    pub fn collection(&self) -> &Collection {
        &self.collection
    }

    /// The user has seen the collection: none of its finds is a novelty any more.
    pub fn clear_novelties(&mut self) {
        self.collection.clear_novelties();
    }

    /// Records what a scan saw (`seen`), as novelties; `catalogue` is the catalogue of the
    /// mode. In order: the finds of the Chronicle dated from the start, the entries of the
    /// items the snapshot does not hold, then the runes picked up. A scan that finds the last
    /// entry of the catalogue ends the collection at its date. A complete collection records
    /// nothing.
    pub fn record(&mut self, seen: &SeenInMode<'_>, catalogue: &Catalogue) -> DatedRecorded {
        if self.ended_at.is_some() {
            return DatedRecorded::default();
        }
        let started_at = self.started_at();
        let chronicle = seen
            .chronicle
            .iter()
            .filter(|sighting| sighting.at() >= started_at)
            .cloned();
        let items = seen
            .items
            .iter()
            .filter(|item| !self.snapshot.holds(item.identity))
            .map(|item| Sighting::scan(item.key, seen.at));
        let picked_up = seen
            .runes
            .map_or_else(Vec::new, |held| self.picked_up(held, seen.at));
        let sightings: Vec<Sighting> = chronicle.chain(items).chain(picked_up).collect();
        let mut recorded = DatedRecorded::default();
        for sighting in sightings {
            match self.collection.record(sighting, Recording::AfterStart) {
                Recorded::New => recorded.new_finds += 1,
                Recorded::Updated => recorded.updated += 1,
                Recorded::Unchanged => {}
            }
        }
        if let Some(held) = seen.runes
            && self.collection.rune_counts() != Some(held)
        {
            self.collection.keep_rune_counts(held.clone());
            recorded.runes_counted = true;
        }
        if self.collection.found(catalogue) == catalogue.entries().len() {
            self.ended_at = Some(seen.at);
            recorded.completed = true;
        }
        recorded
    }

    /// A scan ended at `at` sighting each rune whose number rose since the last recorded scan
    /// (the snapshot, before the first one) because it was picked up, the numbers now being
    /// `held`. A rune the Horadric Cube can have made from the runes lost just below is not
    /// sighted.
    fn picked_up(&self, held: &RuneCounts, at: Timestamp) -> Vec<Sighting> {
        let before = self
            .collection
            .rune_counts()
            .unwrap_or(self.snapshot.runes());
        held.gains(before)
            .into_iter()
            .filter(|(_, gain)| *gain == RuneGain::PickedUp)
            .map(|(code, _)| Sighting::scan(format!("rune:{code}"), at))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::num::{NonZeroU16, NonZeroU32};

    use d2r_core::collection_catalogue::Catalogue;
    use d2r_core::game_mode::GameKind;

    use super::{DatedCollection, DatedRecorded, SeenInMode, SeenItem};
    use crate::collection::item_identity::ItemIdentity;
    use crate::collection::mode_collection::{Find, Origin, Sighting};
    use crate::collection::rune_counts::RuneCounts;
    use crate::collection::start_snapshot::StartSnapshot;
    use crate::time::timestamp::Timestamp;

    /// 2026-01-01T00:00:00Z.
    const NEW_YEAR: i64 = 1_767_225_600_000;

    fn at(minutes: i64) -> Timestamp {
        Timestamp::from_millis(NEW_YEAR + minutes * 60_000)
    }

    /// Two Ist and one Gul.
    fn runes() -> RuneCounts {
        RuneCounts::restore(BTreeMap::from([
            ("r24".to_owned(), 2),
            ("r25".to_owned(), 1),
        ]))
    }

    #[test]
    fn a_dated_collection_starts_with_nothing_found_and_the_runes_of_its_snapshot() {
        let dated = DatedCollection::start(at(0), StartSnapshot::new([], runes()));
        assert_eq!(dated.started_at(), at(0));
        assert_eq!(dated.ended_at(), None);
        assert_eq!(dated.collection().started_at(), at(0));
        assert_eq!(dated.collection().finds().count(), 0);
        assert_eq!(dated.collection().rune_counts(), Some(&runes()));
    }

    fn catalogue() -> &'static Catalogue {
        Catalogue::game(GameKind::Warlock)
    }

    fn id(identifier: u32) -> ItemIdentity {
        ItemIdentity::Id(NonZeroU32::new(identifier).expect("not zero"))
    }

    fn item(key: &str, identity: ItemIdentity) -> SeenItem<'_> {
        SeenItem { key, identity }
    }

    /// What a scan ended at `at` saw: `items`, and every save read, holding `runes()`.
    fn items_seen<'a>(at: Timestamp, items: &'a [SeenItem<'a>]) -> SeenInMode<'a> {
        static RUNES: std::sync::LazyLock<RuneCounts> = std::sync::LazyLock::new(runes);
        SeenInMode {
            at,
            chronicle: &[],
            items,
            runes: Some(&RUNES),
        }
    }

    fn scan_find(at: Timestamp) -> Find {
        Find {
            found_at: at,
            origin: Origin::Scan,
            novelty: true,
        }
    }

    #[test]
    fn an_item_not_held_at_the_start_is_a_new_find() {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([id(1)], runes()));
        let recorded = dated.record(&items_seen(at(5), &[item("unique:3", id(2))]), catalogue());
        assert_eq!(
            recorded,
            DatedRecorded {
                new_finds: 1,
                ..DatedRecorded::default()
            }
        );
        assert_eq!(dated.collection().find("unique:3"), Some(&scan_find(at(5))));
    }

    #[test]
    fn an_item_held_at_the_start_never_counts_whatever_it_became() {
        // the base of identifier 1 became a runeword after the start
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([id(1)], runes()));
        let recorded = dated.record(
            &items_seen(at(5), &[item("runeword:Spirit", id(1))]),
            catalogue(),
        );
        assert_eq!(recorded, DatedRecorded::default());
        assert_eq!(dated.collection().finds().count(), 0);
    }

    #[test]
    fn an_item_of_identifier_zero_is_old_only_with_the_content_of_the_snapshot() {
        let start = StartSnapshot::new([ItemIdentity::Content(0xAB)], runes());
        let mut dated = DatedCollection::start(at(0), start);
        let recorded = dated.record(
            &items_seen(
                at(5),
                &[
                    item("unique:3", ItemIdentity::Content(0xAB)),
                    item("set:7", ItemIdentity::Content(0xAC)),
                ],
            ),
            catalogue(),
        );
        assert_eq!(recorded.new_finds, 1);
        assert_eq!(dated.collection().find("unique:3"), None);
        assert_eq!(dated.collection().find("set:7"), Some(&scan_find(at(5))));
    }

    #[test]
    fn the_novelties_are_cleared_once_seen_and_the_finds_stay() {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([], runes()));
        dated.record(&items_seen(at(5), &[item("set:7", id(2))]), catalogue());
        assert_eq!(dated.collection().novelties(catalogue()), 1);
        dated.clear_novelties();
        assert_eq!(dated.collection().novelties(catalogue()), 0);
        assert_eq!(
            dated.collection().find("set:7"),
            Some(&Find {
                novelty: false,
                ..scan_find(at(5))
            })
        );
    }

    #[test]
    fn an_entry_found_again_keeps_its_first_find() {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([], runes()));
        dated.record(&items_seen(at(5), &[item("set:7", id(2))]), catalogue());
        let recorded = dated.record(&items_seen(at(9), &[item("set:7", id(3))]), catalogue());
        assert_eq!(recorded, DatedRecorded::default());
        assert_eq!(dated.collection().find("set:7"), Some(&scan_find(at(5))));
    }

    /// Minutes of the Chronicle of `at(minutes)`.
    const START_MINUTES: u32 = 29_453_760;

    fn chronicle_seen<'a>(at: Timestamp, chronicle: &'a [Sighting]) -> SeenInMode<'a> {
        SeenInMode {
            chronicle,
            ..items_seen(at, &[])
        }
    }

    #[test]
    fn a_chronicle_find_dated_from_the_start_enters_with_its_date_and_source() {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([], runes()));
        let chronicle = [
            Sighting::chronicle("unique:3", 517, START_MINUTES),
            Sighting::chronicle("set:7", 0, START_MINUTES + 30),
        ];
        let recorded = dated.record(&chronicle_seen(at(60), &chronicle), catalogue());
        assert_eq!(recorded.new_finds, 2);
        assert_eq!(
            dated.collection().find("unique:3"),
            Some(&Find {
                found_at: at(0),
                origin: Origin::Chronicle {
                    source: NonZeroU16::new(517),
                },
                novelty: true,
            })
        );
        assert_eq!(
            dated.collection().find("set:7").map(|find| find.found_at),
            Some(at(30))
        );
    }

    #[test]
    fn a_chronicle_find_dated_before_the_start_never_counts() {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([], runes()));
        let chronicle = [Sighting::chronicle("unique:3", 517, START_MINUTES - 1)];
        let recorded = dated.record(&chronicle_seen(at(60), &chronicle), catalogue());
        assert_eq!(recorded, DatedRecorded::default());
        assert_eq!(dated.collection().find("unique:3"), None);
    }

    #[test]
    fn the_chronicle_dates_an_entry_a_scan_found_first() {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([], runes()));
        dated.record(&items_seen(at(50), &[item("unique:3", id(2))]), catalogue());
        let chronicle = [Sighting::chronicle("unique:3", 0, START_MINUTES + 45)];
        let recorded = dated.record(&chronicle_seen(at(60), &chronicle), catalogue());
        assert_eq!(
            recorded,
            DatedRecorded {
                updated: 1,
                ..DatedRecorded::default()
            }
        );
        assert_eq!(
            dated
                .collection()
                .find("unique:3")
                .map(|find| find.found_at),
            Some(at(45))
        );
    }

    #[test]
    fn the_chronicle_is_recorded_before_the_items_of_the_same_scan() {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([], runes()));
        let chronicle = [Sighting::chronicle("unique:3", 0, START_MINUTES + 45)];
        let items = [item("unique:3", id(2))];
        let seen = SeenInMode {
            chronicle: &chronicle,
            ..items_seen(at(60), &items)
        };
        let recorded = dated.record(&seen, catalogue());
        assert_eq!(recorded.new_finds, 1);
        assert_eq!(recorded.updated, 0);
        assert_eq!(
            dated
                .collection()
                .find("unique:3")
                .map(|find| find.found_at),
            Some(at(45))
        );
    }

    fn counts(held: &[(&str, u64)]) -> RuneCounts {
        RuneCounts::restore(
            held.iter()
                .map(|(code, count)| ((*code).to_owned(), *count))
                .collect(),
        )
    }

    fn runes_seen(at: Timestamp, runes: Option<&RuneCounts>) -> SeenInMode<'_> {
        SeenInMode {
            runes,
            ..items_seen(at, &[])
        }
    }

    #[test]
    fn a_rune_picked_up_after_the_start_is_a_new_find() {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([], runes()));
        let held = counts(&[("r24", 2), ("r25", 1), ("r30", 1)]);
        let recorded = dated.record(&runes_seen(at(5), Some(&held)), catalogue());
        assert_eq!(
            recorded,
            DatedRecorded {
                new_finds: 1,
                runes_counted: true,
                ..DatedRecorded::default()
            }
        );
        assert_eq!(dated.collection().find("rune:r30"), Some(&scan_find(at(5))));
        assert_eq!(dated.collection().rune_counts(), Some(&held));
    }

    #[test]
    fn a_rune_made_in_the_cube_is_not_a_find() {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([], runes()));
        // 2 Ist make a Gul
        let held = counts(&[("r25", 2)]);
        let recorded = dated.record(&runes_seen(at(5), Some(&held)), catalogue());
        assert_eq!(
            recorded,
            DatedRecorded {
                runes_counted: true,
                ..DatedRecorded::default()
            }
        );
        assert_eq!(dated.collection().finds().count(), 0);
        assert_eq!(dated.collection().rune_counts(), Some(&held));
    }

    #[test]
    fn the_runes_held_at_the_start_are_not_finds() {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([], runes()));
        let recorded = dated.record(&runes_seen(at(5), Some(&runes())), catalogue());
        assert_eq!(recorded, DatedRecorded::default());
        assert_eq!(dated.collection().finds().count(), 0);
    }

    #[test]
    fn without_every_save_read_no_rune_is_recorded_and_the_numbers_are_kept() {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([], runes()));
        let recorded = dated.record(&runes_seen(at(5), None), catalogue());
        assert_eq!(recorded, DatedRecorded::default());
        assert_eq!(dated.collection().rune_counts(), Some(&runes()));
        let held = counts(&[("r24", 2), ("r25", 1), ("r30", 1)]);
        dated.record(&runes_seen(at(9), Some(&held)), catalogue());
        assert_eq!(dated.collection().find("rune:r30"), Some(&scan_find(at(9))));
    }

    /// An item of its own for each entry of the catalogue.
    fn every_entry() -> Vec<SeenItem<'static>> {
        (1..)
            .zip(catalogue().entries())
            .map(|(identifier, entry)| item(&entry.key, id(identifier)))
            .collect()
    }

    #[test]
    fn the_collection_is_complete_when_every_entry_of_the_catalogue_is_found() {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([], runes()));
        let every_entry = every_entry();
        let (last, others) = every_entry.split_last().expect("entries");
        let recorded = dated.record(&items_seen(at(5), others), catalogue());
        assert!(!recorded.completed);
        assert_eq!(dated.ended_at(), None);
        let recorded = dated.record(&items_seen(at(9), &[*last]), catalogue());
        assert_eq!(
            recorded,
            DatedRecorded {
                new_finds: 1,
                completed: true,
                ..DatedRecorded::default()
            }
        );
        assert_eq!(dated.ended_at(), Some(at(9)));
    }

    #[test]
    fn a_dated_collection_kept_by_a_store_is_restored_as_it_was() {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([id(1)], runes()));
        dated.record(&items_seen(at(5), &[item("unique:3", id(2))]), catalogue());
        let restored = DatedCollection::restore(
            dated.collection().clone(),
            dated.snapshot().clone(),
            dated.ended_at(),
        );
        assert_eq!(restored, dated);
        assert_eq!(dated.snapshot(), &StartSnapshot::new([id(1)], runes()));
        // the snapshot restored keeps the items of the start out
        let mut restored = restored;
        restored.record(&items_seen(at(7), &[item("unique:4", id(1))]), catalogue());
        assert_eq!(restored.collection().find("unique:4"), None);
    }

    #[test]
    fn a_complete_collection_kept_by_a_store_is_restored_complete() {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([], runes()));
        dated.record(&items_seen(at(5), &every_entry()), catalogue());
        let restored = DatedCollection::restore(
            dated.collection().clone(),
            dated.snapshot().clone(),
            Some(at(5)),
        );
        assert_eq!(restored, dated);
        assert_eq!(restored.ended_at(), Some(at(5)));
    }

    #[test]
    fn a_complete_collection_records_nothing_more() {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([], runes()));
        dated.record(&items_seen(at(5), &every_entry()), catalogue());
        let trophy = dated.clone();
        let chronicle = [Sighting::chronicle("unique:3", 0, START_MINUTES + 1)];
        let held = counts(&[("r30", 4)]);
        let seen = SeenInMode {
            chronicle: &chronicle,
            ..runes_seen(at(9), Some(&held))
        };
        assert_eq!(dated.record(&seen, catalogue()), DatedRecorded::default());
        assert_eq!(dated, trophy);
        assert_eq!(dated.ended_at(), Some(at(5)));
    }
}
