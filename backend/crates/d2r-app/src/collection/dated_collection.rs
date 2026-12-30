//! The dated collection of a game mode: only what is found after its start. A snapshot taken
//! at the start keeps out every item the saves held then. Complete at 100 %, it keeps its end
//! date and records nothing more: it becomes a trophy. While the dated collections are off, it
//! is paused: nothing found then ever counts.

use d2r_core::collection_catalogue::Catalogue;

use crate::collection::mode_collection::{Collection, Recorded, Recording, Sighting};
use crate::collection::rune_counts::{RuneCounts, RuneGain};
use crate::collection::start_snapshot::StartSnapshot;
use crate::scan::item_identities::SeenItem;
use crate::scan::item_identity::ItemIdentity;
use crate::time::timestamp::Timestamp;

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

/// A time while the dated collections were turned off: nothing found then counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pause {
    /// The first scan made while the dated collections were off.
    pub from: Timestamp,
    /// The scan that resumed the collection; none while the pause lasts.
    pub to: Option<Timestamp>,
}

/// A dated collection, in progress or complete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatedCollection {
    collection: Collection,
    snapshot: StartSnapshot,
    ended_at: Option<Timestamp>,
    pauses: Vec<Pause>,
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
            pauses: Vec::new(),
        }
    }

    /// The dated collection holding the finds and rune numbers of `collection`, started with
    /// `snapshot`, complete at `ended_at` (none while in progress), paused during `pauses` (the
    /// last one may last still), as a store kept it.
    pub fn restore(
        collection: Collection,
        snapshot: StartSnapshot,
        ended_at: Option<Timestamp>,
        pauses: Vec<Pause>,
    ) -> Self {
        Self {
            collection,
            snapshot,
            ended_at,
            pauses,
        }
    }

    /// The pauses of the collection, in order; the last one may last still.
    pub fn pauses(&self) -> &[Pause] {
        &self.pauses
    }

    /// Whether the collection is paused.
    pub fn paused(&self) -> bool {
        self.pauses.last().is_some_and(|pause| pause.to.is_none())
    }

    /// Pauses the collection from the scan ended at `at`: it records nothing until it is
    /// resumed. Whether it was paused now: a complete or paused collection stays as it is.
    pub fn pause(&mut self, at: Timestamp) -> bool {
        if self.ended_at.is_some() || self.paused() {
            return false;
        }
        self.pauses.push(Pause { from: at, to: None });
        true
    }

    /// Resumes the paused collection at the scan ended at `at`, which read every save of the
    /// mode: the items of identities `identities` the saves hold join the snapshot, and the
    /// numbers of runes kept become `runes`. Nothing of this scan is a find. The number of
    /// identities added to the snapshot; none when the collection was not paused.
    pub fn resume(
        &mut self,
        at: Timestamp,
        identities: impl IntoIterator<Item = ItemIdentity>,
        runes: RuneCounts,
    ) -> Option<usize> {
        let pause = self.pauses.last_mut().filter(|pause| pause.to.is_none())?;
        pause.to = Some(at);
        self.collection.keep_rune_counts(runes);
        Some(self.snapshot.add(identities))
    }

    /// Whether `at` falls in a pause of the collection, its ends included.
    fn in_pause(&self, at: Timestamp) -> bool {
        self.pauses
            .iter()
            .any(|pause| pause.from <= at && pause.to.is_none_or(|to| at <= to))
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
    /// mode. In order: the finds of the Chronicle dated from the start and out of every pause,
    /// the entries of the items the snapshot does not hold, then the runes picked up. A scan
    /// that finds the last entry of the catalogue ends the collection at its date. A complete
    /// or paused collection records nothing.
    pub fn record(&mut self, seen: &SeenInMode<'_>, catalogue: &Catalogue) -> DatedRecorded {
        if self.ended_at.is_some() || self.paused() {
            return DatedRecorded::default();
        }
        let started_at = self.started_at();
        let chronicle = seen
            .chronicle
            .iter()
            .filter(|sighting| sighting.at() >= started_at && !self.in_pause(sighting.at()))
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
    use d2r_game_data::game_kind::GameKind;
    use d2r_test_tag::tag;

    use super::{DatedCollection, DatedRecorded, Pause, SeenInMode};
    use crate::collection::mode_collection::{Find, Origin, Sighting};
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

    /// Two Ist and one Gul.
    fn runes() -> RuneCounts {
        RuneCounts::restore(BTreeMap::from([
            ("r24".to_owned(), 2),
            ("r25".to_owned(), 1),
        ]))
    }

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn a_chronicle_find_dated_before_the_start_never_counts() {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([], runes()));
        let chronicle = [Sighting::chronicle("unique:3", 517, START_MINUTES - 1)];
        let recorded = dated.record(&chronicle_seen(at(60), &chronicle), catalogue());
        assert_eq!(recorded, DatedRecorded::default());
        assert_eq!(dated.collection().find("unique:3"), None);
    }

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn the_runes_held_at_the_start_are_not_finds() {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([], runes()));
        let recorded = dated.record(&runes_seen(at(5), Some(&runes())), catalogue());
        assert_eq!(recorded, DatedRecorded::default());
        assert_eq!(dated.collection().finds().count(), 0);
    }

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn a_dated_collection_kept_by_a_store_is_restored_as_it_was() {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([id(1)], runes()));
        dated.record(&items_seen(at(5), &[item("unique:3", id(2))]), catalogue());
        let restored = DatedCollection::restore(
            dated.collection().clone(),
            dated.snapshot().clone(),
            dated.ended_at(),
            Vec::new(),
        );
        assert_eq!(restored, dated);
        assert_eq!(dated.snapshot(), &StartSnapshot::new([id(1)], runes()));
        // the snapshot restored keeps the items of the start out
        let mut restored = restored;
        restored.record(&items_seen(at(7), &[item("unique:4", id(1))]), catalogue());
        assert_eq!(restored.collection().find("unique:4"), None);
    }

    #[tag(unit)]
    #[test]
    fn a_complete_collection_kept_by_a_store_is_restored_complete() {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([], runes()));
        dated.record(&items_seen(at(5), &every_entry()), catalogue());
        let restored = DatedCollection::restore(
            dated.collection().clone(),
            dated.snapshot().clone(),
            Some(at(5)),
            Vec::new(),
        );
        assert_eq!(restored, dated);
        assert_eq!(restored.ended_at(), Some(at(5)));
    }

    #[tag(unit)]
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

    /// The collection started at `at(0)` holding `runes()`, paused at `at(10)`.
    fn paused() -> DatedCollection {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([id(1)], runes()));
        assert!(dated.pause(at(10)));
        dated
    }

    #[tag(unit)]
    #[test]
    fn a_paused_collection_records_nothing() {
        let mut dated = paused();
        assert!(dated.paused());
        assert_eq!(
            dated.pauses(),
            [Pause {
                from: at(10),
                to: None
            }]
        );
        let before = dated.clone();
        let chronicle = [Sighting::chronicle("unique:3", 0, START_MINUTES + 12)];
        let items = [item("set:7", id(2))];
        let held = counts(&[("r24", 2), ("r25", 1), ("r30", 1)]);
        let seen = SeenInMode {
            at: at(15),
            chronicle: &chronicle,
            items: &items,
            runes: Some(&held),
        };
        assert_eq!(dated.record(&seen, catalogue()), DatedRecorded::default());
        assert_eq!(dated, before);
    }

    #[tag(unit)]
    #[test]
    fn a_paused_or_complete_collection_is_not_paused_again() {
        let mut dated = paused();
        assert!(!dated.pause(at(20)));
        assert_eq!(dated.pauses().len(), 1);
        let mut complete = DatedCollection::start(at(0), StartSnapshot::new([], runes()));
        complete.record(&items_seen(at(5), &every_entry()), catalogue());
        assert!(!complete.pause(at(9)));
        assert!(!complete.paused());
        assert!(complete.pauses().is_empty());
    }

    #[tag(unit)]
    #[test]
    fn the_resume_adds_the_items_held_to_the_snapshot_and_keeps_the_runes_held() {
        let mut dated = paused();
        let held = counts(&[("r24", 2), ("r25", 1), ("r30", 1)]);
        assert_eq!(
            dated.resume(at(30), [id(1), id(2), id(3)], held.clone()),
            Some(2)
        );
        assert!(!dated.paused());
        assert_eq!(
            dated.pauses(),
            [Pause {
                from: at(10),
                to: Some(at(30))
            }]
        );
        assert!(dated.snapshot().holds(id(2)));
        assert_eq!(dated.collection().rune_counts(), Some(&held));
        assert_eq!(dated.collection().finds().count(), 0);
        // found during the pause: never a find; the Zod picked up during the pause neither
        let later = counts(&[("r24", 2), ("r25", 1), ("r30", 1), ("r33", 1)]);
        let items = [item("set:7", id(2)), item("unique:3", id(4))];
        let recorded = dated.record(
            &SeenInMode {
                runes: Some(&later),
                ..items_seen(at(40), &items)
            },
            catalogue(),
        );
        assert_eq!(recorded.new_finds, 2);
        assert_eq!(dated.collection().find("set:7"), None);
        assert_eq!(
            dated.collection().find("unique:3"),
            Some(&scan_find(at(40)))
        );
        assert_eq!(dated.collection().find("rune:r30"), None);
        assert_eq!(
            dated.collection().find("rune:r33"),
            Some(&scan_find(at(40)))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_collection_not_paused_is_not_resumed() {
        let mut dated = DatedCollection::start(at(0), StartSnapshot::new([], runes()));
        let before = dated.clone();
        assert_eq!(dated.resume(at(30), [id(2)], counts(&[])), None);
        assert_eq!(dated, before);
    }

    #[tag(unit)]
    #[test]
    fn a_chronicle_find_dated_in_a_pause_never_counts() {
        let mut dated = paused();
        dated.resume(at(30), [], runes());
        assert!(dated.pause(at(50)));
        dated.resume(at(60), [], runes());
        let chronicle = [
            Sighting::chronicle("unique:3", 0, START_MINUTES + 5),
            Sighting::chronicle("set:7", 0, START_MINUTES + 10),
            Sighting::chronicle("set:8", 0, START_MINUTES + 20),
            Sighting::chronicle("set:9", 0, START_MINUTES + 30),
            Sighting::chronicle("set:10", 0, START_MINUTES + 31),
            Sighting::chronicle("set:11", 0, START_MINUTES + 55),
            Sighting::chronicle("set:12", 0, START_MINUTES + 61),
        ];
        let recorded = dated.record(&chronicle_seen(at(70), &chronicle), catalogue());
        assert_eq!(recorded.new_finds, 3);
        let found: Vec<&str> = dated.collection().finds().map(|(key, _)| key).collect();
        assert_eq!(found, ["set:10", "set:12", "unique:3"]);
    }

    #[tag(unit)]
    #[test]
    fn a_collection_kept_paused_by_a_store_stays_paused() {
        let dated = paused();
        let restored = DatedCollection::restore(
            dated.collection().clone(),
            dated.snapshot().clone(),
            None,
            dated.pauses().to_vec(),
        );
        assert_eq!(restored, dated);
        assert!(restored.paused());
    }
}
