//! The collection of one game mode: when it was started, and each entry of the catalogue found
//! at least once (a find), with the date of the first time, its origin and whether the user has
//! seen it yet. A find is never removed. No carrier is kept: neither a character nor a stash.
//! It also keeps the number of each rune its last recorded scan saw, to tell a rune picked up
//! from a rune made in the Horadric Cube.

use std::collections::BTreeMap;
use std::num::NonZeroU16;

use d2r_core::collection_catalogue::Catalogue;

use crate::collection::rune_counts::RuneCounts;
use crate::time::timestamp::Timestamp;

/// Milliseconds in a minute.
const MINUTE_MILLIS: i64 = 60_000;

/// Where a find comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The game's Chronicle (shared stash of Reign of the Warlock), with the identifier of the
    /// monster or chest that dropped the item, kept as the game writes it; none when the
    /// Chronicle gives 0.
    Chronicle {
        /// Identifier of the source, never 0.
        source: Option<NonZeroU16>,
    },
    /// Seen by a scan after the collection was started.
    Scan,
    /// Seen by the scan of the take-over of what exists, dated the take-over: found at some
    /// time before.
    FoundBefore,
}

/// An entry of the catalogue found at least once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Find {
    /// The first time it was found: the date of the Chronicle, otherwise the scan that saw it.
    pub found_at: Timestamp,
    /// Where the find comes from.
    pub origin: Origin,
    /// Recorded after the start and not seen by the user yet.
    pub novelty: bool,
}

/// An entry of the catalogue seen once: by the Chronicle, a scan or the take-over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sighting {
    key: String,
    at: Timestamp,
    origin: Origin,
}

impl Sighting {
    /// The find of the entry `key` given by the Chronicle: its `source` (0 for none) and its
    /// date, `minutes` since 1970-01-01 00:00 UTC.
    pub fn chronicle(key: impl Into<String>, source: u16, minutes: u32) -> Self {
        Self {
            key: key.into(),
            at: chronicle_date(minutes),
            origin: Origin::Chronicle {
                source: NonZeroU16::new(source),
            },
        }
    }

    /// The entry `key` seen by a scan at `at`.
    pub fn scan(key: impl Into<String>, at: Timestamp) -> Self {
        Self {
            key: key.into(),
            at,
            origin: Origin::Scan,
        }
    }

    /// When the entry was seen: the date of the Chronicle, otherwise of the scan.
    pub fn at(&self) -> Timestamp {
        self.at
    }

    /// The entry `key` seen by the scan of the take-over done at `at`.
    pub fn found_before(key: impl Into<String>, at: Timestamp) -> Self {
        Self {
            key: key.into(),
            at,
            origin: Origin::FoundBefore,
        }
    }
}

/// The instant of a date of the Chronicle, `minutes` since 1970-01-01 00:00 UTC.
pub fn chronicle_date(minutes: u32) -> Timestamp {
    Timestamp::from_millis(i64::from(minutes) * MINUTE_MILLIS)
}

/// Whether the finds a recording adds are novelties.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recording {
    /// A scan after the start: each new find is a novelty.
    AfterStart,
    /// The take-over of what exists, when the collection starts: no find is a novelty.
    TakeOver,
}

/// What a recording changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recorded {
    /// The entry was not found yet: it is now.
    New,
    /// The entry, found by a scan or the take-over, takes the date and source of the Chronicle.
    Updated,
    /// Nothing changed.
    Unchanged,
}

/// The collection of a game mode, once started.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Collection {
    started_at: Timestamp,
    finds: BTreeMap<String, Find>,
    rune_counts: Option<RuneCounts>,
}

impl Collection {
    /// A collection started at `at`, with nothing found yet.
    pub fn start(at: Timestamp) -> Self {
        Self {
            started_at: at,
            finds: BTreeMap::new(),
            rune_counts: None,
        }
    }

    /// The collection started at `started_at` holding `finds`, by key, and the number of each
    /// rune its last recorded scan saw (none when no scan was recorded with them), as a store
    /// kept them.
    pub fn restore(
        started_at: Timestamp,
        finds: BTreeMap<String, Find>,
        rune_counts: Option<RuneCounts>,
    ) -> Self {
        Self {
            started_at,
            finds,
            rune_counts,
        }
    }

    /// When the collection was started.
    pub fn started_at(&self) -> Timestamp {
        self.started_at
    }

    /// The find of the entry `key`, none when it was never found.
    pub fn find(&self, key: &str) -> Option<&Find> {
        self.finds.get(key)
    }

    /// Every find, by key.
    pub fn finds(&self) -> impl Iterator<Item = (&str, &Find)> {
        self.finds.iter().map(|(key, find)| (key.as_str(), find))
    }

    /// Whether nothing was ever found.
    pub fn is_empty(&self) -> bool {
        self.finds.is_empty()
    }

    /// The number of each rune the last recorded scan saw; none before the first one.
    pub fn rune_counts(&self) -> Option<&RuneCounts> {
        self.rune_counts.as_ref()
    }

    /// Keeps `counts` as the number of each rune the last recorded scan saw.
    pub fn keep_rune_counts(&mut self, counts: RuneCounts) {
        self.rune_counts = Some(counts);
    }

    /// Records `sighting`, as a novelty if it is new and `recording` is
    /// [`Recording::AfterStart`].
    pub fn record(&mut self, sighting: Sighting, recording: Recording) -> Recorded {
        match self.finds.get_mut(&sighting.key) {
            None => {
                let find = Find {
                    found_at: sighting.at,
                    origin: sighting.origin,
                    novelty: recording == Recording::AfterStart,
                };
                self.finds.insert(sighting.key, find);
                Recorded::New
            }
            Some(find) if takes_the_chronicle(find.origin, sighting.origin) => {
                find.found_at = sighting.at;
                find.origin = sighting.origin;
                Recorded::Updated
            }
            Some(_) => Recorded::Unchanged,
        }
    }

    /// Number of novelties among the entries of `catalogue`: a find whose key it no longer
    /// holds is not counted.
    pub fn novelties(&self, catalogue: &Catalogue) -> usize {
        self.finds()
            .filter(|(key, find)| find.novelty && catalogue.entry(key).is_some())
            .count()
    }

    /// Number of finds among the entries of `catalogue`: a find whose key it no longer holds
    /// is not counted, as on the wall.
    pub fn found(&self, catalogue: &Catalogue) -> usize {
        self.finds()
            .filter(|(key, _)| catalogue.entry(key).is_some())
            .count()
    }

    /// The user has seen the collection: no find is a novelty any more.
    pub fn clear_novelties(&mut self) {
        for find in self.finds.values_mut() {
            find.novelty = false;
        }
    }
}

/// Whether a find of origin `kept` takes the date and source of a sighting of origin `seen`:
/// the Chronicle is the reference for what it holds, and is never replaced.
fn takes_the_chronicle(kept: Origin, seen: Origin) -> bool {
    matches!(seen, Origin::Chronicle { .. }) && !matches!(kept, Origin::Chronicle { .. })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::num::NonZeroU16;

    use d2r_core::collection_catalogue::Catalogue;
    use d2r_game_data::game_kind::GameKind;
    use d2r_test_tag::tag;

    use super::{Collection, Find, Origin, Recorded, Recording, Sighting, chronicle_date};
    use crate::collection::rune_counts::RuneCounts;
    use crate::time::timestamp::Timestamp;

    /// One Gul and three Ist.
    fn rune_counts() -> RuneCounts {
        RuneCounts::restore(BTreeMap::from([
            ("r24".to_owned(), 3),
            ("r25".to_owned(), 1),
        ]))
    }

    /// The catalogue of Reign of the Warlock, which holds every key of these tests.
    fn catalogue() -> &'static Catalogue {
        Catalogue::game(GameKind::Warlock)
    }

    /// 2026-01-01T00:00:00Z.
    const NEW_YEAR: i64 = 1_767_225_600_000;

    fn at(minutes: i64) -> Timestamp {
        Timestamp::from_millis(NEW_YEAR + minutes * 60_000)
    }

    fn chronicle(source: u16) -> Origin {
        Origin::Chronicle {
            source: NonZeroU16::new(source),
        }
    }

    #[tag(unit)]
    #[test]
    fn a_chronicle_date_is_counted_in_minutes_since_1970_utc() {
        assert_eq!(chronicle_date(0), Timestamp::from_millis(0));
        assert_eq!(chronicle_date(29_453_760), Timestamp::from_millis(NEW_YEAR));
        assert_eq!(
            chronicle_date(u32::MAX),
            Timestamp::from_millis(i64::from(u32::MAX) * 60_000)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_new_collection_is_started_at_its_date_with_nothing_found() {
        let collection = Collection::start(at(0));
        assert_eq!(collection.started_at(), at(0));
        assert_eq!(collection.finds().count(), 0);
        assert!(collection.is_empty());
        assert_eq!(collection.find("rune:r01"), None);
        assert_eq!(collection.novelties(catalogue()), 0);
        assert_eq!(collection.rune_counts(), None);
    }

    #[tag(unit)]
    #[test]
    fn the_rune_counts_kept_replace_the_previous_ones() {
        let mut collection = Collection::start(at(0));
        collection.keep_rune_counts(RuneCounts::default());
        assert_eq!(collection.rune_counts(), Some(&RuneCounts::default()));
        collection.keep_rune_counts(rune_counts());
        assert_eq!(collection.rune_counts(), Some(&rune_counts()));
        assert_eq!(collection.finds().count(), 0);
    }

    #[tag(unit)]
    #[test]
    fn an_entry_seen_for_the_first_time_after_the_start_is_a_novelty() {
        let mut collection = Collection::start(at(0));
        let recorded = collection.record(Sighting::scan("rune:r30", at(5)), Recording::AfterStart);
        assert_eq!(recorded, Recorded::New);
        assert_eq!(
            collection.find("rune:r30"),
            Some(&Find {
                found_at: at(5),
                origin: Origin::Scan,
                novelty: true,
            })
        );
        assert!(!collection.is_empty());
        assert_eq!(collection.novelties(catalogue()), 1);
    }

    #[tag(unit)]
    #[test]
    fn a_chronicle_find_keeps_its_date_and_source() {
        let mut collection = Collection::start(at(0));
        let minutes = 29_453_760 + 90;
        collection.record(
            Sighting::chronicle("unique:122", 517, minutes),
            Recording::AfterStart,
        );
        collection.record(
            Sighting::chronicle("set:7", 0, minutes),
            Recording::AfterStart,
        );
        assert_eq!(
            collection.find("unique:122"),
            Some(&Find {
                found_at: at(90),
                origin: chronicle(517),
                novelty: true,
            })
        );
        assert_eq!(
            collection.find("set:7").map(|find| find.origin),
            Some(Origin::Chronicle { source: None })
        );
    }

    #[tag(unit)]
    #[test]
    fn the_take_over_records_its_finds_without_novelties() {
        let mut collection = Collection::start(at(0));
        let recorded = [
            collection.record(
                Sighting::found_before("rune:r01", at(0)),
                Recording::TakeOver,
            ),
            collection.record(
                Sighting::chronicle("unique:3", 12, 29_453_000),
                Recording::TakeOver,
            ),
        ];
        assert_eq!(recorded, [Recorded::New, Recorded::New]);
        assert_eq!(
            collection.find("rune:r01"),
            Some(&Find {
                found_at: at(0),
                origin: Origin::FoundBefore,
                novelty: false,
            })
        );
        assert_eq!(
            collection.find("unique:3").map(|find| find.novelty),
            Some(false)
        );
        assert_eq!(collection.novelties(catalogue()), 0);
    }

    #[tag(unit)]
    #[test]
    fn a_restored_collection_is_the_one_that_was_kept() {
        let mut kept = Collection::start(at(0));
        kept.record(
            Sighting::found_before("rune:r01", at(0)),
            Recording::TakeOver,
        );
        kept.record(
            Sighting::chronicle("unique:3", 12, 29_453_000),
            Recording::AfterStart,
        );
        kept.record(Sighting::scan("set:7", at(4)), Recording::AfterStart);
        let finds = kept
            .finds()
            .map(|(key, find)| (key.to_owned(), *find))
            .collect();
        let restored = Collection::restore(at(0), finds, None);
        assert_eq!(restored, kept);
        assert_eq!(restored.novelties(catalogue()), 2);
        assert_eq!(
            Collection::restore(at(7), BTreeMap::new(), None),
            Collection::start(at(7))
        );
        let mut counted = Collection::start(at(7));
        counted.keep_rune_counts(rune_counts());
        let restored = Collection::restore(at(7), BTreeMap::new(), Some(rune_counts()));
        assert_eq!(restored, counted);
        assert_eq!(restored.rune_counts(), Some(&rune_counts()));
    }

    #[tag(unit)]
    #[test]
    fn the_finds_are_listed_by_key() {
        let mut collection = Collection::start(at(0));
        for key in ["set:7", "rune:r01", "unique:3"] {
            collection.record(Sighting::scan(key, at(1)), Recording::AfterStart);
        }
        let keys: Vec<&str> = collection.finds().map(|(key, _)| key).collect();
        assert_eq!(keys, ["rune:r01", "set:7", "unique:3"]);
        assert_eq!(
            collection.finds().next().map(|(_, find)| find.origin),
            Some(Origin::Scan)
        );
    }

    #[tag(unit)]
    #[test]
    fn an_entry_seen_again_keeps_its_first_find() {
        let mut collection = Collection::start(at(0));
        collection.record(
            Sighting::found_before("rune:r01", at(0)),
            Recording::TakeOver,
        );
        collection.record(Sighting::scan("rune:r02", at(3)), Recording::AfterStart);
        let recorded = [
            collection.record(Sighting::scan("rune:r01", at(8)), Recording::AfterStart),
            collection.record(
                Sighting::found_before("rune:r02", at(9)),
                Recording::TakeOver,
            ),
            collection.record(Sighting::scan("rune:r02", at(3)), Recording::AfterStart),
        ];
        assert_eq!(recorded, [Recorded::Unchanged; 3]);
        assert_eq!(
            collection.find("rune:r01"),
            Some(&Find {
                found_at: at(0),
                origin: Origin::FoundBefore,
                novelty: false,
            })
        );
        assert_eq!(
            collection.find("rune:r02"),
            Some(&Find {
                found_at: at(3),
                origin: Origin::Scan,
                novelty: true,
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn the_chronicle_replaces_the_date_of_a_find_seen_by_a_scan_but_not_its_novelty() {
        let mut collection = Collection::start(at(0));
        collection.record(Sighting::scan("unique:3", at(50)), Recording::AfterStart);
        collection.record(Sighting::found_before("set:7", at(0)), Recording::TakeOver);
        let recorded = [
            collection.record(
                Sighting::chronicle("unique:3", 40, 29_453_760 + 45),
                Recording::AfterStart,
            ),
            collection.record(
                Sighting::chronicle("set:7", 0, 29_453_000),
                Recording::AfterStart,
            ),
        ];
        assert_eq!(recorded, [Recorded::Updated, Recorded::Updated]);
        assert_eq!(
            collection.find("unique:3"),
            Some(&Find {
                found_at: at(45),
                origin: chronicle(40),
                novelty: true,
            })
        );
        assert_eq!(
            collection.find("set:7"),
            Some(&Find {
                found_at: chronicle_date(29_453_000),
                origin: Origin::Chronicle { source: None },
                novelty: false,
            })
        );
        assert_eq!(collection.novelties(catalogue()), 1);
    }

    #[tag(unit)]
    #[test]
    fn a_chronicle_find_is_never_replaced() {
        let mut collection = Collection::start(at(0));
        collection.record(
            Sighting::chronicle("unique:3", 40, 29_453_760 + 45),
            Recording::TakeOver,
        );
        let before = collection.clone();
        let recorded = [
            collection.record(Sighting::scan("unique:3", at(60)), Recording::AfterStart),
            collection.record(
                Sighting::found_before("unique:3", at(0)),
                Recording::TakeOver,
            ),
            collection.record(
                Sighting::chronicle("unique:3", 41, 29_453_760 + 50),
                Recording::AfterStart,
            ),
            collection.record(
                Sighting::chronicle("unique:3", 40, 29_453_760 + 45),
                Recording::AfterStart,
            ),
        ];
        assert_eq!(recorded, [Recorded::Unchanged; 4]);
        assert_eq!(collection, before);
    }

    #[tag(unit)]
    #[test]
    fn clearing_the_novelties_keeps_every_find() {
        let mut collection = Collection::start(at(0));
        collection.record(
            Sighting::found_before("rune:r01", at(0)),
            Recording::TakeOver,
        );
        collection.record(Sighting::scan("rune:r02", at(1)), Recording::AfterStart);
        collection.record(Sighting::scan("rune:r03", at(2)), Recording::AfterStart);
        assert_eq!(collection.novelties(catalogue()), 2);
        collection.clear_novelties();
        assert_eq!(collection.novelties(catalogue()), 0);
        assert_eq!(collection.finds().count(), 3);
        assert_eq!(
            collection.find("rune:r03"),
            Some(&Find {
                found_at: at(2),
                origin: Origin::Scan,
                novelty: false,
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn only_the_finds_of_entries_of_the_catalogue_are_counted_found() {
        let mut collection = Collection::start(at(0));
        assert_eq!(collection.found(catalogue()), 0);
        collection.record(
            Sighting::found_before("rune:r01", at(0)),
            Recording::TakeOver,
        );
        collection.record(Sighting::scan("rune:r02", at(1)), Recording::AfterStart);
        collection.record(Sighting::scan("unique:99999", at(2)), Recording::AfterStart);
        assert_eq!(collection.finds().count(), 3);
        assert_eq!(collection.found(catalogue()), 2);
    }
}
