//! The Collection tab: the collection of the game mode shown, its wall of entries in four
//! categories, where each entry owned lies, and its statistics.

use d2r_core::collection_catalogue::{CatalogueEntry, EntryKind};
use d2r_core::game_mode::GameMode;
use d2r_game_data::codec_tables::{Category, ItemBase};
use serde::Serialize;

use crate::scan::sets_and_uniques_dto::SetOwner;
use crate::time::timestamp::Timestamp;

/// The collection of the game mode shown.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionView {
    /// The mode shown, whose collection this is.
    pub game_mode: GameMode,
    /// Started, not started or unreadable.
    pub state: CollectionState,
    /// When the collection was started; none unless it is started.
    pub started_at: Option<Timestamp>,
    /// Entries of the catalogue found; 0 unless it is started.
    pub found: usize,
    /// Entries of the catalogue of the mode; 0 when the collection is unreadable.
    pub total: usize,
    /// Finds not seen by the user yet; 0 unless it is started.
    pub novelties: usize,
    /// Labels of the origins of a find, in the interface language.
    pub origin_labels: OriginLabels,
    /// The four categories: uniques, set items, runes, runewords. Not started: their totals
    /// alone, without sub-groups nor entries. Unreadable: none.
    pub categories: Vec<CollectionGroup>,
    /// The most recent finds, most recent first; empty unless it is started.
    pub last_finds: Vec<RecentFind>,
    /// Number of entries found by the end of each local day holding a find, oldest first;
    /// empty unless it is started.
    pub progress: Vec<ProgressPoint>,
}

/// State of the collection of a mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CollectionState {
    /// The user has not started it.
    NotStarted,
    /// Started, possibly with nothing found yet.
    Started,
    /// Kept in the data folder but cannot be read.
    Unreadable,
}

/// Labels of the origins of a find, in the interface language.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OriginLabels {
    /// The Chronicle of the game.
    pub chronicle: &'static str,
    /// A scan after the start.
    pub scan: &'static str,
    /// The take-over of what exists.
    pub found_before: &'static str,
}

/// A category of the wall, or one of its sub-groups: its entries, its own sub-groups, and
/// how many of the entries they hold are found.
#[derive(Debug, PartialEq, Serialize)]
pub struct CollectionGroup {
    /// Key: `uniques`, `setItems`, `runes`, `runewords`; a family of uniques (`weapons`,
    /// `armour`, `jewelleryAndCharms`), the category of a base (`helm`, `ring`…) or the key of
    /// a set.
    pub key: String,
    /// Label: in the interface language, the name of a set in the language of the items.
    pub label: String,
    /// Entries found, in this group and its sub-groups.
    pub found: usize,
    /// Entries, in this group and its sub-groups.
    pub total: usize,
    /// Its sub-groups.
    pub groups: Vec<CollectionGroup>,
    /// Its own entries, outside its sub-groups.
    pub entries: Vec<CollectionEntry>,
}

/// An entry of the wall: something to find, found or not.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionEntry {
    /// Key of the entry: `unique:<id>`, `set:<id>`, `rune:<code>`, `runeword:<name>`.
    pub key: String,
    /// Name, in the language of the items.
    pub name: String,
    /// What shows its picture.
    #[serde(flatten)]
    pub picture: EntryPicture,
    /// Missing, owned or no longer owned.
    pub state: EntryState,
    /// The find; none for a missing entry.
    pub find: Option<EntryFind>,
    /// The copies the last scan sees, active owners first, then by owner name; empty unless
    /// the entry is owned.
    pub copies: Vec<CollectionCopy>,
}

/// What shows the picture of an entry.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryPicture {
    /// Code of the base, for its picture; none for a runeword.
    pub code: Option<String>,
    /// Category of the base, for its pictogram; none for a runeword.
    pub category: Option<Category>,
    /// Identifier of a unique, for its own picture.
    pub unique_id: Option<i32>,
    /// Identifier of a set item, for its own picture.
    pub set_item_id: Option<i32>,
    /// Codes of the runes of a runeword, in the order they go into the item: its picture.
    /// Empty for the other entries.
    pub runes: Vec<String>,
}

impl EntryPicture {
    /// What shows the picture of `entry`, whose base is `base`.
    pub(crate) fn of(entry: &CatalogueEntry, base: Option<&ItemBase>) -> EntryPicture {
        let (unique_id, set_item_id, runes) = match &entry.kind {
            EntryKind::Unique { id, .. } => (Some(*id), None, Vec::new()),
            EntryKind::SetItem { id, .. } => (None, Some(*id), Vec::new()),
            EntryKind::Rune => (None, None, Vec::new()),
            EntryKind::Runeword { runes, .. } => (None, None, runes.clone()),
        };
        EntryPicture {
            code: entry.code.clone(),
            category: base.map(|base| base.category),
            unique_id,
            set_item_id,
            runes,
        }
    }
}

/// State of an entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum EntryState {
    /// Never found.
    Missing,
    /// Found, and at least one copy is in the last scan.
    Owned,
    /// Found, but no copy is in the last scan any more.
    NotOwned,
}

impl EntryState {
    /// State of an entry, `found` in the collection or not, whose last scan sees a copy or not
    /// (`held`).
    pub(crate) fn of(found: bool, held: bool) -> EntryState {
        match (found, held) {
            (false, _) => EntryState::Missing,
            (true, true) => EntryState::Owned,
            (true, false) => EntryState::NotOwned,
        }
    }
}

/// The find of an entry.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryFind {
    /// The first time it was found.
    pub found_at: Timestamp,
    /// Where the find comes from.
    pub origin: FindOrigin,
    /// Name of the monster or object that dropped it, in the language of the items, when the
    /// Chronicle gives one.
    pub source: Option<String>,
    /// Not seen by the user yet.
    pub novelty: bool,
}

/// Where a find comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FindOrigin {
    /// The Chronicle of the game.
    Chronicle,
    /// A scan after the start.
    Scan,
    /// The take-over of what exists: found at some time before.
    FoundBefore,
}

/// A copy of an entry owned: its owner and where it lies, as for a unique or a set item; a
/// copy in a socket is where the item that holds it lies.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionCopy {
    /// Owner, location and identifier of the item that lies there: the copy itself, or the
    /// item that holds it in a socket.
    #[serde(flatten)]
    pub owner: SetOwner,
    /// Name of the item that holds the copy in a socket, in the language of the items; none
    /// for a copy that is not socketed.
    pub socketed_in: Option<String>,
}

/// A recent find.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentFind {
    /// Key of the entry.
    pub key: String,
    /// Name of the entry, in the language of the items.
    pub name: String,
    /// When it was found.
    pub found_at: Timestamp,
    /// Where the find comes from.
    pub origin: FindOrigin,
    /// Name of the source the Chronicle gives, in the language of the items.
    pub source: Option<String>,
}

/// The number of entries found by the end of a local day.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct ProgressPoint {
    /// The day, `YYYY-MM-DD`, in local time.
    pub date: String,
    /// Entries found by the end of that day.
    pub found: usize,
}

/// A copy of the collection of the mode shown, made by a backup into its dated folder.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionBackup {
    /// Name of the dated folder, `YYYYMMDD-<suffix of the mode>`.
    pub day: String,
    /// Its date, `YYYY-MM-DD`.
    pub date: String,
    /// Whether the copy can be read: an unreadable copy is never restored.
    pub readable: bool,
    /// When the collection of the copy was started; none when the copy cannot be read.
    pub started_at: Option<Timestamp>,
    /// Entries of the catalogue the copy holds as found, counted as on the wall; none when the
    /// copy cannot be read.
    pub found: Option<usize>,
    /// When the dated collection the backup holds was started; none when it holds none or
    /// when it cannot be read.
    pub dated_started_at: Option<Timestamp>,
    /// The backup holds a dated collection that cannot be read: it is never put back.
    pub dated_unreadable: bool,
    /// Number of trophies the backup holds; none when they cannot be read.
    pub trophies: Option<usize>,
    /// A trophy of the backup has the start date of the dated collection in progress of its
    /// mode: that one was already won, so the restore sets it aside and ends it, without a
    /// choice.
    pub current_won_as_trophy: bool,
}

/// What a restore of a backup of the collection, or an import of the data, did with the dated
/// collection it brings for a game mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DatedOutcome {
    /// Nothing brought: the dated collection in progress, if any, stays.
    None,
    /// Put back: none was in progress, or the one in progress was already won as a trophy.
    Restored,
    /// The one in progress is kept, as the user chose.
    Kept,
    /// It replaced the one in progress, which was set aside first: it had the same start date,
    /// or the user chose it.
    Replaced,
    /// Not put back: a trophy of the mode has its start date.
    AlreadyTrophy,
    /// Not put back: it cannot be read.
    Unreadable,
}

/// The collection of the mode shown, restored from one of its copies.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionRestored {
    /// Name of the dated folder of the copy restored.
    pub day: String,
    /// When the collection restored was started.
    pub started_at: Timestamp,
    /// Entries of the catalogue it holds as found.
    pub found: usize,
    /// The file the collection replaced was set aside in, its full path as Windows writes it
    /// (`<data folder>\set-aside\YYYYMMDD\collection-<suffix>-HHMMSS.json`, numbered `-2`,
    /// `-3`… when that name is taken); none when the mode had no collection file.
    pub set_aside: Option<String>,
    /// What became of the dated collection the backup holds.
    pub dated: DatedOutcome,
    /// The file the dated collection replaced was set aside in, its full path as Windows writes
    /// it (`<data folder>\set-aside\YYYYMMDD\dated-collection-<suffix>-HHMMSS.json`, numbered
    /// `-2`, `-3`… when that name is taken); none when no dated collection was replaced nor
    /// ended.
    pub dated_set_aside: Option<String>,
    /// A trophy of the backup has the start date of the dated collection in progress: it was
    /// already won, so it was set aside then removed, or replaced by the one of the backup.
    pub dated_won_as_trophy: bool,
    /// Number of trophies of the backup added to those of the mode.
    pub trophies_added: usize,
}

#[cfg(test)]
mod tests {
    use d2r_core::game_mode::GameMode;
    use d2r_core::scan_labels::Location;
    use d2r_game_data::codec_tables::Category;
    use d2r_game_data::game_kind::GameKind;
    use d2r_test_tag::tag;

    use super::{
        CollectionBackup, CollectionCopy, CollectionEntry, CollectionGroup, CollectionRestored,
        CollectionState, CollectionView, DatedOutcome, EntryFind, EntryPicture, EntryState,
        FindOrigin, OriginLabels, ProgressPoint, RecentFind,
    };
    use crate::scan::items_dto::OwnerKind;
    use crate::scan::sets_and_uniques_dto::SetOwner;
    use crate::time::timestamp::Timestamp;

    fn json(value: &impl serde::Serialize) -> String {
        serde_json::to_string(value).expect("serializable")
    }

    fn socketed_copy() -> CollectionCopy {
        CollectionCopy {
            owner: SetOwner {
                item_id: "/Azula#3".to_owned(),
                owner_type: OwnerKind::Character,
                owner_id: "/Azula".to_owned(),
                owner_name: "Azula".to_owned(),
                owner_class: Some("Warlock".to_owned()),
                folder: String::new(),
                archived: false,
                location: Location::Equipped(4),
                location_label: "Equipped \u{2014} Right hand".to_owned(),
            },
            socketed_in: Some("Spirit".to_owned()),
        }
    }

    const SOCKETED_COPY: &str = r#"{"itemId":"/Azula#3","ownerType":"character","ownerId":"/Azula","ownerName":"Azula","ownerClass":"Warlock","folder":"","archived":false,"location":"equipped","locationLabel":"Equipped — Right hand","socketedIn":"Spirit"}"#;

    #[tag(unit)]
    #[test]
    fn a_copy_is_written_as_the_copy_of_a_unique_and_the_item_that_holds_it() {
        assert_eq!(json(&socketed_copy()), SOCKETED_COPY);
    }

    #[tag(unit)]
    #[test]
    fn the_states_and_origins_are_written_with_the_names_of_the_api() {
        assert_eq!(
            json(&[
                CollectionState::NotStarted,
                CollectionState::Started,
                CollectionState::Unreadable
            ]),
            r#"["notStarted","started","unreadable"]"#
        );
        assert_eq!(
            json(&[EntryState::Missing, EntryState::Owned, EntryState::NotOwned]),
            r#"["missing","owned","notOwned"]"#
        );
        assert_eq!(
            json(&[
                FindOrigin::Chronicle,
                FindOrigin::Scan,
                FindOrigin::FoundBefore
            ]),
            r#"["chronicle","scan","foundBefore"]"#
        );
    }

    #[tag(unit)]
    #[test]
    fn an_entry_is_written_with_the_names_of_the_api() {
        let owned = CollectionEntry {
            key: "rune:r07".to_owned(),
            name: "Tal Rune".to_owned(),
            picture: EntryPicture {
                code: Some("r07".to_owned()),
                category: Some(Category::Rune),
                unique_id: None,
                set_item_id: None,
                runes: Vec::new(),
            },
            state: EntryState::Owned,
            find: Some(EntryFind {
                found_at: Timestamp::from_millis(1_767_225_600_000),
                origin: FindOrigin::Chronicle,
                source: Some("Andariel".to_owned()),
                novelty: true,
            }),
            copies: vec![socketed_copy()],
        };
        assert_eq!(
            json(&owned),
            format!(
                r#"{{"key":"rune:r07","name":"Tal Rune","code":"r07","category":"rune","uniqueId":null,"setItemId":null,"runes":[],"state":"owned","find":{{"foundAt":1767225600000,"origin":"chronicle","source":"Andariel","novelty":true}},"copies":[{SOCKETED_COPY}]}}"#
            )
        );
        let missing = CollectionEntry {
            key: "runeword:spirit".to_owned(),
            name: "Spirit".to_owned(),
            picture: EntryPicture {
                code: None,
                category: None,
                unique_id: Some(3),
                set_item_id: Some(4),
                runes: vec!["r07".to_owned(), "r10".to_owned()],
            },
            state: EntryState::Missing,
            find: None,
            copies: Vec::new(),
        };
        assert_eq!(
            json(&missing),
            r#"{"key":"runeword:spirit","name":"Spirit","code":null,"category":null,"uniqueId":3,"setItemId":4,"runes":["r07","r10"],"state":"missing","find":null,"copies":[]}"#
        );
    }

    #[tag(unit)]
    #[test]
    fn a_view_is_written_with_the_names_of_the_api() {
        let view = CollectionView {
            game_mode: GameMode::new(GameKind::Warlock, false),
            state: CollectionState::Started,
            started_at: Some(Timestamp::from_millis(5)),
            found: 1,
            total: 2,
            novelties: 1,
            origin_labels: OriginLabels {
                chronicle: "Chronicle",
                scan: "Scan",
                found_before: "Found before",
            },
            categories: vec![CollectionGroup {
                key: "runes".to_owned(),
                label: "Runes".to_owned(),
                found: 1,
                total: 2,
                groups: Vec::new(),
                entries: Vec::new(),
            }],
            last_finds: vec![RecentFind {
                key: "rune:r01".to_owned(),
                name: "El Rune".to_owned(),
                found_at: Timestamp::from_millis(7),
                origin: FindOrigin::FoundBefore,
                source: None,
            }],
            progress: vec![ProgressPoint {
                date: "2026-12-19".to_owned(),
                found: 1,
            }],
        };
        assert_eq!(
            json(&view),
            r#"{"gameMode":{"gameKind":"rotw","hardcore":false},"state":"started","startedAt":5,"found":1,"total":2,"novelties":1,"originLabels":{"chronicle":"Chronicle","scan":"Scan","foundBefore":"Found before"},"categories":[{"key":"runes","label":"Runes","found":1,"total":2,"groups":[],"entries":[]}],"lastFinds":[{"key":"rune:r01","name":"El Rune","foundAt":7,"origin":"foundBefore","source":null}],"progress":[{"date":"2026-12-19","found":1}]}"#
        );
    }

    #[tag(unit)]
    #[test]
    fn the_copies_of_a_collection_and_a_restore_are_written_with_the_names_of_the_api() {
        let readable = CollectionBackup {
            day: "20261210-ROTW".to_owned(),
            date: "2026-12-10".to_owned(),
            readable: true,
            started_at: Some(Timestamp::from_millis(5)),
            found: Some(12),
            dated_started_at: Some(Timestamp::from_millis(6)),
            dated_unreadable: false,
            trophies: Some(2),
            current_won_as_trophy: false,
        };
        assert_eq!(
            json(&readable),
            r#"{"day":"20261210-ROTW","date":"2026-12-10","readable":true,"startedAt":5,"found":12,"datedStartedAt":6,"datedUnreadable":false,"trophies":2,"currentWonAsTrophy":false}"#
        );
        let unreadable = CollectionBackup {
            readable: false,
            started_at: None,
            found: None,
            dated_started_at: None,
            dated_unreadable: true,
            trophies: None,
            ..readable
        };
        assert_eq!(
            json(&unreadable),
            r#"{"day":"20261210-ROTW","date":"2026-12-10","readable":false,"startedAt":null,"found":null,"datedStartedAt":null,"datedUnreadable":true,"trophies":null,"currentWonAsTrophy":false}"#
        );
        let restored = CollectionRestored {
            day: "20261210-ROTW".to_owned(),
            started_at: Timestamp::from_millis(5),
            found: 12,
            set_aside: Some(r"C:\data\set-aside\20261216\collection-ROTW-143012.json".to_owned()),
            dated: DatedOutcome::AlreadyTrophy,
            dated_set_aside: None,
            dated_won_as_trophy: true,
            trophies_added: 2,
        };
        assert_eq!(
            json(&restored),
            r#"{"day":"20261210-ROTW","startedAt":5,"found":12,"setAside":"C:\\data\\set-aside\\20261216\\collection-ROTW-143012.json","dated":"alreadyTrophy","datedSetAside":null,"datedWonAsTrophy":true,"trophiesAdded":2}"#
        );
    }
}
