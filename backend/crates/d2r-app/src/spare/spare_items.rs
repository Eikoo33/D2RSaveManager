//! The copies of each unique, set item and runeword that the saves hold, compared: those that can
//! be spared, and the stored ones better than those that are worn.

use std::collections::{HashMap, HashSet};

use d2r_core::scan_labels::Location;
use d2r_core::search::sort_text;
use d2r_core::spare_copies::{HeldCopy, Holding, SpareCopy, better_copies, spare_copies};
use d2r_game_data::codec_tables::{Category, CodecTables};

use crate::scan::item_key::ItemKey;
use crate::scan::item_keys::ItemKeys;
use crate::scan::item_search::copies_key;
use crate::scan::items_dto::ItemRecord;
use crate::scan::snapshot::Snapshot;
use crate::settings::mule_pattern::MulePattern;
use crate::spare::spare_dto::{BetterCopy, SpareItem, SpareItems};

/// A copy that can be compared to those of the same item.
struct PlacedCopy<'a> {
    record: &'a ItemRecord,
    /// Its place in the order of the scan.
    rank: usize,
    place: Place,
}

/// What a copy does where it lies.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    /// Worn by a character that is not a mule, or by its mercenary.
    Worn,
    /// A charm that acts on the character whose inventory holds it.
    ActingCharm,
    /// Only stored, like all that a mule holds, worn or not.
    Stored,
}

impl Place {
    fn holding(self) -> Holding {
        if self == Place::Stored {
            Holding::Stored
        } else {
            Holding::Needed
        }
    }
}

/// The spare copies of `snapshot`, every folder included, and its stored copies better than the
/// worn ones; `mules` tells the characters that are mules.
pub fn spare_items(snapshot: &Snapshot, mules: &MulePattern) -> SpareItems {
    let mut better = Vec::new();
    let mut spare = Vec::new();
    for copies in copies_of_each_item(snapshot, mules).into_values() {
        let better_copies = better_than_worn(&copies);
        spare.extend(spare_rows(&copies, &better_copies));
        better.extend(better_copies.into_iter().map(better_row));
    }
    let spare = in_order(spare);
    SpareItems {
        better: in_order(better),
        cells: spare.iter().map(|row: &SpareItem| row.cells).sum(),
        spare,
    }
}

/// The copies of each unique, set item and runeword of `snapshot`, by the key of their group;
/// in a group, those in use first, then the active ones, then in the order of the scan.
fn copies_of_each_item<'a>(
    snapshot: &'a Snapshot,
    mules: &MulePattern,
) -> HashMap<String, Vec<PlacedCopy<'a>>> {
    let tables = CodecTables::game(snapshot.game_mode.game_kind);
    let mut records = Vec::new();
    for (rank, indexed) in snapshot.items.iter().enumerate() {
        let record = &indexed.record;
        // some quest items are unique items of the tables: they serve their quest, not a wearer
        let quest_item = tables
            .item(&record.item.code)
            .is_some_and(|base| base.quest_item);
        if !quest_item && let Some(key) = copies_key(&record.item) {
            records.push((key, rank, record, place(record, mules)));
        }
    }
    // of the records of a same item, the first one alone counts, wherever it lies
    records.sort_by_key(|(_, _, record, place)| {
        let holding = place.map_or(Holding::Stored, Place::holding);
        (record.archived, holding)
    });
    let mut seen = HashSet::new();
    records.retain(|(_, _, record, _)| {
        identity(record, &snapshot.item_keys).is_none_or(|identity| seen.insert(identity))
    });
    let mut items: HashMap<String, Vec<PlacedCopy>> = HashMap::new();
    for (key, rank, record, place) in records {
        if let Some(place) = place {
            let copy = PlacedCopy {
                record,
                rank,
                place,
            };
            items.entry(key).or_default().push(copy);
        }
    }
    for copies in items.values_mut() {
        copies.sort_by_key(|copy| copy.place.holding());
    }
    items
}

/// What makes two records one item, seen twice: the game identifier of `record`, one of `keys`,
/// and its content; none without identifier.
fn identity(record: &ItemRecord, keys: &ItemKeys) -> Option<(u32, u64)> {
    let identifier = keys.identifier(&ItemKey::parse(&record.id)?)?;
    Some((identifier, record.content_hash.0))
}

/// What `record` does where it lies; none where it is neither used nor stored: held by the
/// cursor, on a corpse, turned into an iron golem.
fn place(record: &ItemRecord, mules: &MulePattern) -> Option<Place> {
    let in_use = match record.location {
        Location::Equipped(_) | Location::Mercenary => Some(Place::Worn),
        Location::Inventory if record.item.category == Category::Charm => Some(Place::ActingCharm),
        Location::Inventory | Location::Cube | Location::Stash | Location::StashTab(_) => None,
        _ => return None,
    };
    // a mule uses nothing: it only stores what it holds
    let in_use = in_use.filter(|_| !mules.is_mule(&record.owner_name));
    Some(in_use.unwrap_or(Place::Stored))
}

/// A row of the answer and its place: the name of the item, then the ranks of its copies.
type Ordered<R> = ((String, usize, usize), R);

/// `rows` in the order of their places.
fn in_order<R>(mut rows: Vec<Ordered<R>>) -> Vec<R> {
    rows.sort_by(|(one, _), (other, _)| one.cmp(other));
    rows.into_iter().map(|(_, row)| row).collect()
}

/// The place of a row on the copy `first`, then on the copy `second`.
fn row_place(first: &PlacedCopy, second: &PlacedCopy) -> (String, usize, usize) {
    (sort_text(&first.record.item.name), first.rank, second.rank)
}

/// A worn copy, then a stored one better than it.
type BetterThanWorn<'a> = (&'a PlacedCopy<'a>, &'a PlacedCopy<'a>);

/// The worn copies of `copies`, the copies of one item, each with the stored ones better than it.
fn better_than_worn<'a>(copies: &'a [PlacedCopy<'a>]) -> Vec<BetterThanWorn<'a>> {
    let at = |place| copies.iter().filter(move |copy| copy.place == place);
    let stored: Vec<&PlacedCopy> = at(Place::Stored).collect();
    let items: Vec<_> = stored.iter().map(|copy| &copy.record.item).collect();
    at(Place::Worn)
        .flat_map(|worn| {
            let stored = &stored;
            let better = better_copies(&worn.record.item, &items).into_iter();
            better.map(move |position| (worn, stored[position]))
        })
        .collect()
}

/// The row of a stored copy better than a worn one.
fn better_row((worn, stored): BetterThanWorn) -> Ordered<BetterCopy> {
    let row = BetterCopy {
        worn: worn.record.clone(),
        stored: stored.record.clone(),
    };
    (row_place(worn, stored), row)
}

/// The spare copies among `copies`, the copies of one item; those of `better`, better than a worn
/// one, are needed.
fn spare_rows(copies: &[PlacedCopy], better: &[BetterThanWorn]) -> Vec<Ordered<SpareItem>> {
    let held: Vec<HeldCopy> = copies
        .iter()
        .map(|copy| HeldCopy {
            item: &copy.record.item,
            holding: if better.iter().any(|(_, stored)| stored.rank == copy.rank) {
                Holding::Needed
            } else {
                copy.place.holding()
            },
        })
        .collect();
    spare_copies(&held)
        .into_iter()
        .map(|SpareCopy { copy, kept }| {
            let (copy, kept) = (&copies[copy], &copies[kept]);
            let row = SpareItem {
                copy: copy.record.clone(),
                kept: kept.record.clone(),
                cells: cells(copy.record),
            };
            (row_place(copy, kept), row)
        })
        .collect()
}

/// The number of cells of a grid that `record` takes: none when it is worn.
fn cells(record: &ItemRecord) -> u32 {
    match record.location {
        Location::Equipped(_) | Location::Mercenary => 0,
        _ => record.item.inv_width * record.item.inv_height,
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::game_mode::GameMode;
    use d2r_core::scan_labels::Location;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::language::Language::{En, Fr};
    use d2r_save::item::{FLAG_IDENTIFIED, Item, QualityData};
    use d2r_test_tag::tag;

    use super::spare_items;
    use crate::scan::item_id::OwnerId;
    use crate::scan::item_keys::ItemKeys;
    use crate::scan::items_dto::{ContentHash, ItemRecord, OwnerKind};
    use crate::scan::library::ScanSettings;
    use crate::scan::parse_cache::SaveCache;
    use crate::scan::search_index::IndexedItem;
    use crate::scan::snapshot::{Snapshot, scan_saves};
    use crate::scan::{Languages, MiscItems};
    use crate::settings::mule_pattern::MulePattern;
    use crate::spare::spare_dto::SpareItems;
    use crate::testing::clock::FakeClock;
    use crate::testing::save_store::{FakeStore, SAVES};

    const WORN: Location = Location::Equipped(1);

    /// Unique `row` of `uniqueitems.txt`, of the base `code`.
    fn unique(code: &str, row: u16) -> Item {
        Item {
            code: code.to_owned(),
            quality: QualityData::Unique { row },
            ..Item::new(FLAG_IDENTIFIED)
        }
    }

    /// Harlequin Crest of the defense `defense`: 4 cells.
    fn crest(defense: i32) -> Item {
        Item {
            defense: Some(defense),
            ..unique("uap", 248)
        }
    }

    /// The charm Flame Rift, whose roll goes from -90 to -70: 3 cells.
    fn flame_rift(value: i32) -> Item {
        let fire_resist = ItemStat {
            id: 39,
            layer: 0,
            value,
        };
        Item {
            stats: vec![fire_resist],
            ..unique("cm3", 402)
        }
    }

    /// `item`, of identifier `id`, held by `owner_id` (`<folder>/<name>`, a stash when the name
    /// ends with `.d2i`) at `location`.
    fn held(id: &str, owner_id: &str, location: Location, item: &Item) -> ItemRecord {
        let (folder, owner_name) = owner_id.split_once('/').expect("an owner identifier");
        ItemRecord {
            id: id.to_owned(),
            item: ItemDescriber::game(GameKind::Warlock).describe_item(item, 90, En),
            owner_type: if owner_id.ends_with(".d2i") {
                OwnerKind::Stash
            } else {
                OwnerKind::Character
            },
            owner_id: owner_id.to_owned(),
            owner_name: owner_name.to_owned(),
            owner_class: None,
            owner_class_id: None,
            folder: folder.to_owned(),
            archived: !folder.is_empty(),
            location,
            location_label: String::new(),
            x: 0,
            y: 0,
            content_hash: ContentHash(0),
            compact: false,
            duplicate_id: false,
        }
    }

    /// What a scan of saves holding `records` found.
    fn snapshot(records: Vec<ItemRecord>) -> Snapshot {
        let settings = ScanSettings {
            saves_dir: PathBuf::from(SAVES),
            languages: Languages { ui: Fr, items: En },
            misc_items: MiscItems::Listed,
            game_mode: GameMode::new(GameKind::Warlock, false),
        };
        let empty = scan_saves(
            &FakeStore::new(&[], &[]),
            &FakeClock::new(0, 0),
            &settings,
            &mut SaveCache::default(),
        );
        Snapshot {
            items: records.into_iter().map(IndexedItem::new).collect(),
            ..empty
        }
    }

    /// The spare items of `records`, the mules being those of the default setting.
    fn found(records: Vec<ItemRecord>) -> SpareItems {
        spare_items(&snapshot(records), &MulePattern::of("^(Mule|Toto)"))
    }

    /// The identifiers of the spare copies of `records`, each with that of the kept one.
    fn spare(records: Vec<ItemRecord>) -> Vec<(String, String)> {
        let spare = found(records).spare.into_iter();
        spare.map(|row| (row.copy.id, row.kept.id)).collect()
    }

    /// The identifiers of the worn copies of `records` with that of a better one.
    fn better(records: Vec<ItemRecord>) -> Vec<(String, String)> {
        let better = found(records).better.into_iter();
        better.map(|row| (row.worn.id, row.stored.id)).collect()
    }

    /// `pairs`, owned.
    fn pairs(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|&(one, other)| (one.to_owned(), other.to_owned()))
            .collect()
    }

    #[tag(unit)]
    #[test]
    fn a_spare_copy_is_served_with_the_kept_one_and_its_cells() {
        let low = held("low", "/MuleA", Location::Inventory, &crest(102));
        let high = held("high", "/Shared.d2i", Location::StashTab(1), &crest(141));
        let charm = |id| held(id, "/MuleA", Location::Stash, &flame_rift(-80));
        let found = found(vec![low.clone(), high.clone(), charm("a"), charm("b")]);
        assert_eq!((&found.spare[1].copy, &found.spare[1].kept), (&low, &high));
        let cells: Vec<u32> = found.spare.iter().map(|row| row.cells).collect();
        assert_eq!((cells, found.cells), (vec![3, 4], 7));
        assert_eq!(found.better, []);
    }

    #[tag(unit)]
    #[test]
    fn a_spare_copy_worn_by_a_mule_takes_no_cell() {
        let copy = |id, location| held(id, "/MuleA", location, &crest(102));
        let found = found(vec![
            held("best", "/Shared.d2i", Location::StashTab(1), &crest(141)),
            copy("equipped", WORN),
            copy("mercenary", Location::Mercenary),
            copy("stored", Location::Stash),
        ]);
        let cells: Vec<u32> = found.spare.iter().map(|row| row.cells).collect();
        assert_eq!((cells, found.cells), (vec![0, 0, 4], 4));
    }

    #[tag(unit)]
    #[test]
    fn a_copy_worn_by_a_character_that_is_no_mule_is_never_spare() {
        let high = || held("high", "/Shared.d2i", Location::StashTab(1), &crest(141));
        for location in [WORN, Location::Equipped(11), Location::Mercenary] {
            for owner in ["/Eikar", "Old/Eikar"] {
                let worn = |defense| held("worn", owner, location, &crest(defense));
                assert_eq!(spare(vec![worn(102), high()]), []);
                assert_eq!(better(vec![worn(102), high()]), pairs(&[("worn", "high")]));
                // it counts as a kept copy, even after the other one in the scan
                assert_eq!(spare(vec![high(), worn(141)]), pairs(&[("high", "worn")]));
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_copy_worn_by_a_mule_or_its_mercenary_is_spare_like_a_stored_one() {
        let best = || held("best", "/Shared.d2i", Location::StashTab(1), &crest(141));
        for location in [WORN, Location::Equipped(11), Location::Mercenary] {
            for owner in ["/MuleA", "Old/MuleA"] {
                let worn = held("worn", owner, location, &crest(102));
                assert_eq!(spare(vec![worn, best()]), pairs(&[("worn", "best")]));
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_copy_worn_by_a_mule_can_be_better_than_a_worn_one_and_nothing_is_better_than_it() {
        for location in [WORN, Location::Equipped(11), Location::Mercenary] {
            let on_mule = |defense| held("mule", "/MuleA", location, &crest(defense));
            let worn = held("worn", "/Eikar", WORN, &crest(102));
            let copies = vec![worn, on_mule(141)];
            assert_eq!(better(copies.clone()), pairs(&[("worn", "mule")]));
            // the wearer needs it
            assert_eq!(spare(copies), []);
            let best = held("best", "/Shared.d2i", Location::StashTab(1), &crest(141));
            assert_eq!(better(vec![on_mule(102), best]), []);
        }
    }

    #[tag(unit)]
    #[test]
    fn a_charm_of_the_inventory_is_spare_only_on_a_mule_or_in_a_store() {
        let best = || {
            held(
                "best",
                "/Shared.d2i",
                Location::StashTab(1),
                &flame_rift(-70),
            )
        };
        let charm = |owner, location, value| held("charm", owner, location, &flame_rift(value));
        let on = |owner, location| spare(vec![charm(owner, location, -80), best()]);
        assert_eq!(on("/Eikar", Location::Inventory), []);
        let spare_charm = pairs(&[("charm", "best")]);
        assert_eq!(on("/mule-3", Location::Inventory), spare_charm);
        assert_eq!(on("/Eikar", Location::Stash), spare_charm);
        // the charm that acts on its owner is kept, but not worn: nothing is better than it, and
        // it is never proposed to another wearer
        let acting = || charm("/Eikar", Location::Inventory, -70);
        assert_eq!(spare(vec![best(), acting()]), pairs(&[("best", "charm")]));
        assert_eq!(
            better(vec![charm("/Eikar", Location::Inventory, -80), best()]),
            []
        );
        // another item of the inventory is only stored there
        let crest = |id, defense| held(id, "/Eikar", Location::Inventory, &crest(defense));
        assert_eq!(
            spare(vec![crest("a", 102), crest("b", 141)]),
            pairs(&[("a", "b")])
        );
    }

    #[tag(unit)]
    #[test]
    fn the_cube_the_stash_and_the_shared_stash_are_stores_and_nothing_else_is_compared() {
        let worn = || held("worn", "/Eikar", WORN, &crest(102));
        let at = |location| held("held", "/Eikar", location, &crest(141));
        for location in [Location::Cube, Location::Stash, Location::StashTab(2)] {
            assert_eq!(
                better(vec![worn(), at(location)]),
                pairs(&[("worn", "held")])
            );
        }
        for location in [
            Location::Belt,
            Location::Cursor,
            Location::Corpse,
            Location::Golem,
            Location::Other,
        ] {
            let stored = held("stored", "/MuleA", Location::Stash, &crest(102));
            let copies = vec![worn(), at(location), stored];
            assert_eq!(better(copies.clone()), []);
            assert_eq!(spare(copies), pairs(&[("stored", "worn")]));
        }
    }

    #[tag(unit)]
    #[test]
    fn of_equal_copies_the_active_one_then_the_first_scanned_is_kept() {
        let copy = |id, owner| held(id, owner, Location::Stash, &crest(141));
        assert_eq!(
            spare(vec![
                copy("archived", "Old/MuleA"),
                copy("first", "/MuleB"),
                copy("second", "/MuleC"),
            ]),
            pairs(&[("archived", "first"), ("second", "first")])
        );
        // the same order chooses the better copy
        let worn = held("worn", "Old/Eikar", WORN, &crest(102));
        assert_eq!(
            better(vec![
                worn,
                copy("archived", "Old/MuleA"),
                copy("first", "/MuleB")
            ]),
            pairs(&[("worn", "first")])
        );
    }

    #[tag(unit)]
    #[test]
    fn two_wearers_of_the_same_item_have_a_row_each() {
        let worn = |id, owner| held(id, owner, WORN, &crest(102));
        let stored = held("stored", "/MuleA", Location::Stash, &crest(141));
        assert_eq!(
            better(vec![worn("b", "/Zed"), stored, worn("a", "/Eikar")]),
            pairs(&[("b", "stored"), ("a", "stored")])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_copy_better_than_a_worn_one_is_never_spare() {
        let worn = |id, owner, defense| held(id, owner, WORN, &crest(defense));
        let stored = |id, defense| held(id, "/MuleA", Location::Stash, &crest(defense));
        let wearers = || vec![worn("low", "/Eikar", 102), worn("high", "/Zed", 141)];
        // it is not as good as the copy of the second wearer, but the first one needs it
        let mut copies = wearers();
        copies.push(stored("middle", 130));
        assert_eq!(better(copies.clone()), pairs(&[("low", "middle")]));
        assert_eq!(spare(copies.clone()), []);
        assert_eq!(found(copies).cells, 0);
        // the copies it equals or beats are still spare, even when they improve a wearer too
        let mut copies = wearers();
        copies.extend([stored("lower", 120), stored("middle", 130)]);
        copies.push(stored("equal", 130));
        assert_eq!(better(copies.clone()), pairs(&[("low", "middle")]));
        assert_eq!(
            spare(copies),
            pairs(&[("lower", "high"), ("equal", "high")])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_copy_is_spare_behind_a_copy_better_than_a_worn_one() {
        let copy = |id, value| held(id, "/MuleA", Location::Stash, &crest(value));
        assert_eq!(
            spare(vec![
                held("worn", "/Eikar", WORN, &crest(102)),
                copy("lower", 120),
                copy("better", 130),
            ]),
            pairs(&[("lower", "better")])
        );
    }

    /// The item of game identifier `a1`, of the defense `defense` and of the content `content`,
    /// held by `owner` at `location`: a scan that sees that identifier several times names it by
    /// its owner too.
    fn seen(owner: &str, location: Location, defense: i32, content: u64) -> ItemRecord {
        ItemRecord {
            content_hash: ContentHash(content),
            ..held(
                &format!("{owner}#000000a1"),
                owner,
                location,
                &crest(defense),
            )
        }
    }

    #[tag(unit)]
    #[test]
    fn an_item_seen_twice_is_one_item_and_the_active_one_is_kept() {
        let archived = |location| seen("Old/Lydia", location, 120, 1);
        let active = |location| seen("/Lydia", location, 120, 1);
        // the copy of its save in an archive folder, before it in the scan
        let twice = vec![archived(Location::Stash), active(Location::Stash)];
        assert_eq!(spare(twice.clone()), []);
        // it is no longer worn: nothing is better than it, and it makes no copy spare as worn
        let best = || held("best", "/MuleA", Location::Stash, &crest(141));
        let copies = vec![archived(WORN), active(Location::Stash), best()];
        assert_eq!(better(copies.clone()), []);
        assert_eq!(spare(copies), pairs(&[("/Lydia#000000a1", "best")]));
        // it is worn, and no longer stored
        let copies = vec![archived(Location::Stash), active(WORN), best()];
        assert_eq!(
            better(copies.clone()),
            pairs(&[("/Lydia#000000a1", "best")])
        );
        assert_eq!(spare(copies), []);
        // nor better than what is worn twice
        let worn = held("worn", "/Eikar", WORN, &crest(102));
        let copies = [vec![worn], twice].concat();
        assert_eq!(better(copies), pairs(&[("worn", "/Lydia#000000a1")]));
        // the active one is left out where it lies, the archived one with it
        let copies = vec![archived(Location::Stash), active(Location::Corpse), best()];
        assert_eq!(spare(copies), []);
    }

    #[tag(unit)]
    #[test]
    fn of_an_item_seen_twice_in_the_active_saves_the_one_in_use_then_the_first_is_kept() {
        let on = |owner, location| seen(owner, location, 120, 1);
        let low = || held("low", "/MuleB", Location::Stash, &crest(98));
        let kept = |copies: Vec<ItemRecord>| spare([copies, vec![low()]].concat());
        assert_eq!(
            kept(vec![on("/MuleA", Location::Stash), on("/Eikar", WORN)]),
            pairs(&[("low", "/Eikar#000000a1")])
        );
        assert_eq!(
            kept(vec![
                on("/MuleC", Location::Stash),
                on("/MuleA", Location::Stash)
            ]),
            pairs(&[("low", "/MuleC#000000a1")])
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_held_twice_by_its_save_is_one_item() {
        // named by its number there: the scan alone knows its identifier
        let lydia = OwnerId {
            folder: String::new(),
            name: "Lydia".to_owned(),
        };
        let copy = |id| held(id, "/Lydia", Location::Stash, &crest(120));
        let scan = Snapshot {
            item_keys: ItemKeys::of(&[(lydia, vec![Some(0xa1), Some(0xa1)])]),
            ..snapshot(vec![copy("/Lydia#0"), copy("/Lydia#1")])
        };
        assert_eq!(spare_items(&scan, &MulePattern::of("")).spare, []);
    }

    #[tag(unit)]
    #[test]
    fn another_content_or_another_identifier_is_another_item() {
        // the archived copy is older: the item has changed since
        let archived = seen("Old/Lydia", Location::Stash, 110, 2);
        let active = seen("/Lydia", Location::Stash, 120, 1);
        assert_eq!(
            spare(vec![archived, active.clone()]),
            pairs(&[("Old/Lydia#000000a1", "/Lydia#000000a1")])
        );
        let other = ItemRecord {
            id: "000000a2".to_owned(),
            ..active.clone()
        };
        assert_eq!(
            spare(vec![active, other]),
            pairs(&[("000000a2", "/Lydia#000000a1")])
        );
    }

    #[tag(unit)]
    #[test]
    fn the_rows_follow_the_names_then_the_scan() {
        let copy = |id: &str, item: &Item| held(id, "/MuleA", Location::Stash, item);
        // the copy kept, the last one, is the best
        let mut records = vec![
            copy("crest-1", &crest(100)),
            copy("rift-1", &flame_rift(-90)),
            copy("crest-2", &crest(120)),
            copy("rift-2", &flame_rift(-80)),
            copy("crest-3", &crest(141)),
            copy("rift-3", &flame_rift(-70)),
        ];
        assert_eq!(
            spare(records.clone()),
            pairs(&[
                ("rift-1", "rift-3"),
                ("rift-2", "rift-3"),
                ("crest-1", "crest-3"),
                ("crest-2", "crest-3"),
            ])
        );
        records.push(held("worn-crest", "/Eikar", WORN, &crest(98)));
        records.push(held("worn-rift", "/Eikar", WORN, &flame_rift(-90)));
        assert_eq!(
            better(records),
            pairs(&[("worn-rift", "rift-3"), ("worn-crest", "crest-3")])
        );
    }

    #[tag(unit)]
    #[test]
    fn only_the_copies_of_a_same_unique_set_item_or_runeword_are_compared() {
        let copy = |id, item: &Item| held(id, "/MuleA", Location::Stash, item);
        // two plain runes, and two uniques of the same base
        let rune = Item {
            code: "r08".to_owned(),
            ..Item::new(FLAG_IDENTIFIED)
        };
        let other = Item {
            defense: Some(141),
            ..unique("uap", 9999)
        };
        assert_eq!(
            spare(vec![
                copy("a", &rune),
                copy("b", &rune),
                copy("c", &crest(141)),
                copy("d", &other),
            ]),
            []
        );
        // the same runeword on two families of bases
        let runeword = |id, category: &str| {
            let mut record = copy(id, &rune);
            record.item.runeword = true;
            record.item.name = "Spirit".to_owned();
            record.item.category = ItemDescriber::game(GameKind::Warlock)
                .describe_item(
                    &Item {
                        code: category.to_owned(),
                        ..Item::new(0)
                    },
                    1,
                    En,
                )
                .category;
            record
        };
        assert_eq!(
            spare(vec![runeword("sword", "lsd"), runeword("shield", "uit")]),
            []
        );
        assert_eq!(
            spare(vec![runeword("one", "uit"), runeword("two", "uit")]),
            pairs(&[("two", "one")])
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_in_a_socket_is_no_copy() {
        // the same unique jewel in the sockets of two helms, and one stored
        let jewel = unique("jew", 392);
        let helm = |id| {
            let helm = Item {
                code: "uap".to_owned(),
                total_sockets: 1,
                socketed: vec![jewel.clone()],
                ..Item::new(FLAG_IDENTIFIED)
            };
            held(id, "/MuleA", Location::Stash, &helm)
        };
        let stored = held("jewel", "/MuleA", Location::Stash, &jewel);
        assert_eq!(spare(vec![helm("a"), helm("b"), stored]), []);
    }

    #[tag(unit)]
    #[test]
    fn a_quest_item_is_never_compared() {
        // the Horadric Staff is a unique item of the tables
        let staff = |id| held(id, "/MuleA", Location::Stash, &unique("hst", 125));
        assert_eq!(spare(vec![staff("a"), staff("b")]), []);
    }

    #[tag(unit)]
    #[test]
    fn no_save_gives_no_row() {
        let none = SpareItems {
            better: Vec::new(),
            spare: Vec::new(),
            cells: 0,
        };
        assert_eq!(found(Vec::new()), none);
    }
}
