//! The read model of the Collection tab: the collection of the mode shown, read against the
//! catalogue of its kind of game and the items of the last scan. Each entry of the catalogue
//! is missing, owned (the scan sees a copy) or no longer owned; the entries are grouped in
//! four categories and their sub-groups; the statistics are the last finds and the progress
//! day by day.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};

use d2r_core::chronicle_sources::source_name;
use d2r_core::codec_tables::{Category, CodecTables, ItemBase, Tier};
use d2r_core::collection_catalogue::{Catalogue, CatalogueEntry, EntryKind, UniqueFamily};
use d2r_core::language::Language;
use d2r_core::search::sort_text;
use d2r_core::string_table::StringTable;
use d2r_core::translations::text;

use crate::collection::collection_dto::{
    CollectionCopy, CollectionEntry, CollectionGroup, CollectionState, CollectionView, EntryFind,
    EntryState, FindOrigin, OriginLabels, ProgressPoint, RecentFind,
};
use crate::collection::collection_service::with_socketed;
use crate::collection::collection_store::LoadedCollection;
use crate::collection::mode_collection::{Collection, Find, Origin};
use crate::scan::sets_and_uniques_dto::SetOwner;
use crate::scan::snapshot::Snapshot;
use crate::time::clock::Clock;

/// Number of last finds shown.
const LAST_FINDS: usize = 20;

/// The collection `loaded` of the mode of `snapshot`, with the items of `snapshot`, its days
/// counted on `clock`.
pub(crate) fn collection_view(
    loaded: &LoadedCollection,
    snapshot: &Snapshot,
    clock: &dyn Clock,
) -> CollectionView {
    let catalogue = Catalogue::game(snapshot.game_mode.game_kind);
    let view = CollectionView {
        game_mode: snapshot.game_mode,
        state: CollectionState::Unreadable,
        started_at: None,
        found: 0,
        total: 0,
        novelties: 0,
        origin_labels: origin_labels(snapshot.languages.ui),
        categories: Vec::new(),
        last_finds: Vec::new(),
        progress: Vec::new(),
    };
    match loaded {
        LoadedCollection::Unreadable { .. } => view,
        LoadedCollection::NotStarted => CollectionView {
            state: CollectionState::NotStarted,
            total: catalogue.entries().len(),
            categories: wall(catalogue, None, snapshot)
                .into_iter()
                .map(|category| CollectionGroup {
                    groups: Vec::new(),
                    entries: Vec::new(),
                    ..category
                })
                .collect(),
            ..view
        },
        LoadedCollection::Started(collection) => {
            let finds: Vec<(&CatalogueEntry, &Find)> = collection
                .finds()
                .filter_map(|(key, find)| Some((catalogue.entry(key)?, find)))
                .collect();
            let items = snapshot.languages.items;
            CollectionView {
                state: CollectionState::Started,
                started_at: Some(collection.started_at()),
                found: finds.len(),
                total: catalogue.entries().len(),
                novelties: collection.novelties(catalogue),
                categories: wall(catalogue, Some(collection), snapshot),
                last_finds: last_finds(&finds, items),
                progress: progress(&finds, clock),
                ..view
            }
        }
    }
}

/// Labels of the origins in `ui`.
fn origin_labels(ui: Language) -> OriginLabels {
    OriginLabels {
        chronicle: text(ui, "collection.origin.chronicle"),
        scan: text(ui, "collection.origin.scan"),
        found_before: text(ui, "collection.origin.foundBefore"),
    }
}

/// The entries of the catalogue, sorted into the places of the wall.
#[derive(Default)]
struct Wall<'a> {
    /// Each unique with its place.
    uniques: Vec<(Place, CollectionEntry)>,
    /// Each set item with the key and the name of its set.
    set_items: Vec<(&'a str, String, CollectionEntry)>,
    runes: Vec<CollectionEntry>,
    runewords: Vec<CollectionEntry>,
}

/// The four categories of the wall: every entry of `catalogue`, with its find in
/// `collection` and its copies in `snapshot`.
fn wall(
    catalogue: &'static Catalogue,
    collection: Option<&Collection>,
    snapshot: &Snapshot,
) -> Vec<CollectionGroup> {
    let languages = snapshot.languages;
    let codec = CodecTables::game(snapshot.game_mode.game_kind);
    let mut copies = copies(catalogue, snapshot);
    let mut wall = Wall::default();
    for entry in catalogue.entries() {
        let base = entry.code.as_deref().and_then(|code| codec.item(code));
        let category = base.map(|base| base.category);
        let find = collection.and_then(|collection| collection.find(&entry.key));
        let copies = match find {
            Some(_) => copies.remove(entry.key.as_str()).unwrap_or_default(),
            None => Vec::new(),
        };
        let state = match (find, copies.is_empty()) {
            (None, _) => EntryState::Missing,
            (Some(_), false) => EntryState::Owned,
            (Some(_), true) => EntryState::NotOwned,
        };
        let mut shown = CollectionEntry {
            key: entry.key.clone(),
            name: entry.name.text(languages.items).to_owned(),
            code: entry.code.clone(),
            category,
            unique_id: None,
            set_item_id: None,
            runes: Vec::new(),
            state,
            find: find.map(|find| entry_find(find, languages.items)),
            copies,
        };
        match &entry.kind {
            EntryKind::Unique { id, family, .. } => {
                shown.unique_id = Some(*id);
                wall.uniques.push((Place::of(*family, base), shown));
            }
            EntryKind::SetItem {
                id,
                set_key,
                set_name,
            } => {
                shown.set_item_id = Some(*id);
                let name = set_name.text(languages.items).to_owned();
                wall.set_items.push((set_key, name, shown));
            }
            EntryKind::Rune => wall.runes.push(shown),
            EntryKind::Runeword { runes, .. } => {
                shown.runes = runes.clone();
                wall.runewords.push(shown);
            }
        }
    }
    let ui = languages.ui;
    let set_groups = split_by(wall.set_items, |(key, _, _)| *key)
        .into_iter()
        .map(|(key, members)| {
            let label = members[0].1.clone();
            let entries = members.into_iter().map(|(_, _, entry)| entry).collect();
            group(key, label, Vec::new(), entries)
        })
        .collect();
    vec![
        group(
            "uniques",
            text(ui, "collection.category.uniques"),
            families(wall.uniques, ui),
            Vec::new(),
        ),
        group(
            "setItems",
            text(ui, "collection.category.setItems"),
            set_groups,
            Vec::new(),
        ),
        group(
            "runes",
            text(ui, "collection.category.runes"),
            Vec::new(),
            wall.runes,
        ),
        group(
            "runewords",
            text(ui, "collection.category.runewords"),
            Vec::new(),
            wall.runewords,
        ),
    ]
}

/// The families of the uniques, each split into its types, then each type into its tiers,
/// labelled in `ui`; families and types in the order their first entry comes.
fn families(uniques: Vec<(Place, CollectionEntry)>, ui: Language) -> Vec<CollectionGroup> {
    split_by(uniques, |(place, _)| place.family)
        .into_iter()
        .map(|(family, members)| {
            let (key, label) = family_key(family);
            let groups = split_by(members, |(place, _)| place.kind)
                .into_iter()
                .map(|(kind, members)| {
                    let (key, label) = kind.key_and_label(ui);
                    let (tiers, untiered) = tiers(
                        members
                            .into_iter()
                            .map(|(place, entry)| (place.tier, entry))
                            .collect(),
                        ui,
                    );
                    group(key, label, tiers, untiered)
                })
                .collect();
            group(key, text(ui, label), groups, Vec::new())
        })
        .collect()
}

/// `members` split into one group per tier, labelled in `ui`, normal then exceptional then
/// elite, each in the order of `members`; the members without tier come apart, in their order.
fn tiers(
    members: Vec<(Option<Tier>, CollectionEntry)>,
    ui: Language,
) -> (Vec<CollectionGroup>, Vec<CollectionEntry>) {
    let mut by_tier = split_by(members, |(tier, _)| *tier);
    by_tier.sort_by_key(|(tier, _)| *tier);
    let mut groups = Vec::new();
    let mut untiered = Vec::new();
    for (tier, members) in by_tier {
        let entries = members.into_iter().map(|(_, entry)| entry);
        match tier {
            Some(tier) => {
                let (key, label) = tier_key(tier);
                groups.push(group(key, text(ui, label), Vec::new(), entries.collect()));
            }
            None => untiered.extend(entries),
        }
    }
    (groups, untiered)
}

/// Key, and key of the label, of a tier.
fn tier_key(tier: Tier) -> (&'static str, &'static str) {
    match tier {
        Tier::Normal => ("normal", "tier.normal"),
        Tier::Exceptional => ("exceptional", "tier.exceptional"),
        Tier::Elite => ("elite", "tier.elite"),
    }
}

/// Place of a unique on the wall: its family, its type in the family and the tier of its base.
#[derive(Clone, Copy)]
struct Place {
    family: UniqueFamily,
    kind: Kind,
    tier: Option<Tier>,
}

impl Place {
    /// Place of a unique of `family` on `base`.
    fn of(family: UniqueFamily, base: Option<&'static ItemBase>) -> Place {
        let kind = match (family, base) {
            (UniqueFamily::Weapons | UniqueFamily::Armour, Some(base))
                if !base.ui_category.is_empty() =>
            {
                Kind::UiCategory(&base.ui_category)
            }
            _ => Kind::Category(base.map_or(Category::Misc, |base| base.category)),
        };
        Place {
            family,
            kind,
            tier: base.and_then(|base| base.tier),
        }
    }
}

/// Type of a unique in its family.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// A weapon or an armour, by the category of its item type in the interface of the game
    /// (`UICategory` of `itemtypes.txt`): `axes`, `helms`, `circl`…
    UiCategory(&'static str),
    /// Jewellery and charms, and a weapon or an armour whose item type has no interface
    /// category, by the category of their base.
    Category(Category),
}

/// Interface category of the body armour, labelled by the body armour category of the
/// application: the game names it "Armor", as the family that holds it.
const BODY_ARMOR: &str = "armor";

impl Kind {
    /// Key and label in `ui`.
    fn key_and_label(self, ui: Language) -> (&'static str, &'static str) {
        match self {
            Kind::UiCategory(BODY_ARMOR) => (BODY_ARMOR, Category::BodyArmor.label(ui)),
            Kind::UiCategory(ui_category) => {
                (ui_category, StringTable::game().get(ui_category, ui))
            }
            Kind::Category(category) => (category.code(), category.label(ui)),
        }
    }
}

/// Key, and key of the label, of a family of uniques.
fn family_key(family: UniqueFamily) -> (&'static str, &'static str) {
    match family {
        UniqueFamily::Weapons => ("weapons", "collection.family.weapons"),
        UniqueFamily::Armour => ("armour", "collection.family.armour"),
        UniqueFamily::JewelleryAndCharms => {
            ("jewelleryAndCharms", "collection.family.jewelleryAndCharms")
        }
    }
}

/// The group `key` labelled `label`, holding `groups` and `entries`, with their counts.
fn group(
    key: &str,
    label: impl Into<String>,
    groups: Vec<CollectionGroup>,
    entries: Vec<CollectionEntry>,
) -> CollectionGroup {
    let found = entries.iter().filter(|entry| entry.find.is_some()).count()
        + groups.iter().map(|group| group.found).sum::<usize>();
    let total = entries.len() + groups.iter().map(|group| group.total).sum::<usize>();
    CollectionGroup {
        key: key.to_owned(),
        label: label.into(),
        found,
        total,
        groups,
        entries,
    }
}

/// `items` split by `key`, in the order each key first appears.
fn split_by<T, K: PartialEq>(items: Vec<T>, key: impl Fn(&T) -> K) -> Vec<(K, Vec<T>)> {
    let mut groups: Vec<(K, Vec<T>)> = Vec::new();
    for item in items {
        let item_key = key(&item);
        match groups.iter_mut().find(|(group, _)| *group == item_key) {
            Some((_, members)) => members.push(item),
            None => groups.push((item_key, vec![item])),
        }
    }
    groups
}

/// The copies of each entry of `catalogue` held in `snapshot`, socketed ones included, by key:
/// active owners first, then by owner name.
fn copies(
    catalogue: &'static Catalogue,
    snapshot: &Snapshot,
) -> HashMap<&'static str, Vec<CollectionCopy>> {
    let mut copies: HashMap<&str, Vec<CollectionCopy>> = HashMap::new();
    for record in snapshot.items.iter().map(|indexed| &indexed.record) {
        for (depth, item) in with_socketed(&record.item).into_iter().enumerate() {
            let Some(key) = catalogue.key_of(item, snapshot.languages.items) else {
                continue;
            };
            copies.entry(key).or_default().push(CollectionCopy {
                owner: SetOwner {
                    item_id: record.id.clone(),
                    owner_type: record.owner_type,
                    owner_id: record.owner_id.clone(),
                    owner_name: record.owner_name.clone(),
                    owner_class: record.owner_class.clone(),
                    folder: record.folder.clone(),
                    archived: record.archived,
                    location: record.location,
                    location_label: record.location_label.clone(),
                },
                socketed_in: (depth > 0).then(|| record.item.name.clone()),
            });
        }
    }
    for held in copies.values_mut() {
        held.sort_by_cached_key(|copy| (copy.owner.archived, sort_text(&copy.owner.owner_name)));
    }
    copies
}

/// `find`, its source named in `items`.
fn entry_find(find: &Find, items: Language) -> EntryFind {
    let (origin, source) = origin(find, items);
    EntryFind {
        found_at: find.found_at,
        origin,
        source,
        novelty: find.novelty,
    }
}

/// The origin of `find` and the name of its source in `items`, when the Chronicle gives a
/// known one.
fn origin(find: &Find, items: Language) -> (FindOrigin, Option<String>) {
    match find.origin {
        Origin::Chronicle { source } => (
            FindOrigin::Chronicle,
            source
                .and_then(|source| source_name(source.get(), items))
                .map(str::to_owned),
        ),
        Origin::Scan => (FindOrigin::Scan, None),
        Origin::FoundBefore => (FindOrigin::FoundBefore, None),
    }
}

/// The [`LAST_FINDS`] most recent of `finds` from the Chronicle or a scan, most recent first,
/// then by key: the finds found before the collection began are left out.
fn last_finds(finds: &[(&CatalogueEntry, &Find)], items: Language) -> Vec<RecentFind> {
    let mut recent: Vec<_> = finds
        .iter()
        .filter(|(_, find)| find.origin != Origin::FoundBefore)
        .copied()
        .collect();
    recent.sort_by_key(|(entry, find)| (Reverse(find.found_at), &entry.key));
    recent
        .into_iter()
        .take(LAST_FINDS)
        .map(|(entry, find)| {
            let (origin, source) = origin(find, items);
            RecentFind {
                key: entry.key.clone(),
                name: entry.name.text(items).to_owned(),
                found_at: find.found_at,
                origin,
                source,
            }
        })
        .collect()
}

/// The number of `finds` by the end of each local day of `clock` holding one, oldest first.
fn progress(finds: &[(&CatalogueEntry, &Find)], clock: &dyn Clock) -> Vec<ProgressPoint> {
    let mut by_day: BTreeMap<(i64, i64, i64), usize> = BTreeMap::new();
    for (_, find) in finds {
        let date = clock.local_date_time(find.found_at);
        *by_day.entry((date.year, date.month, date.day)).or_default() += 1;
    }
    let mut found = 0;
    by_day
        .into_iter()
        .map(|((year, month, day), count)| {
            found += count;
            ProgressPoint {
                date: format!("{year:04}-{month:02}-{day:02}"),
                found,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::*;

    /// A base of `category` whose item type has the interface category `ui_category`.
    fn base(category: Category, ui_category: &str) -> &'static ItemBase {
        Box::leak(Box::new(ItemBase {
            code: "abc".to_owned(),
            name_key: "abc".to_owned(),
            category,
            type_code: "abc".to_owned(),
            ui_category: ui_category.to_owned(),
            tier: None,
            level_req: 0,
            required_strength: 0,
            required_dexterity: 0,
            two_handed: false,
            one_or_two_handed: false,
            one_hand_damage: (0, 0),
            two_hand_damage: (0, 0),
            throw_damage: (0, 0),
            strength_bonus: 0,
            dexterity_bonus: 0,
            charm: false,
            throwing_potion: false,
            misc_item: false,
            quest_item: false,
            inv_width: 1,
            inv_height: 1,
        }))
    }

    /// Key and English label of the type of a unique of `family` on `base`.
    fn kind(family: UniqueFamily, base: &'static ItemBase) -> (&'static str, &'static str) {
        Place::of(family, Some(base))
            .kind
            .key_and_label(Language::En)
    }

    #[tag(unit)]
    #[test]
    fn a_weapon_or_an_armour_whose_type_has_no_ui_category_goes_in_the_category_of_its_base() {
        assert_eq!(
            kind(UniqueFamily::Armour, base(Category::Helm, "circl")),
            ("circl", "Circlets")
        );
        assert_eq!(
            kind(UniqueFamily::Armour, base(Category::Helm, "")),
            ("helm", "Helms")
        );
        assert_eq!(
            kind(UniqueFamily::Weapons, base(Category::Weapon, "")),
            ("weap", "Weapons")
        );
    }

    #[tag(unit)]
    #[test]
    fn the_body_armour_is_labelled_by_the_body_armour_category_of_the_application() {
        let body_armour = Place::of(
            UniqueFamily::Armour,
            Some(base(Category::BodyArmor, "armor")),
        );
        assert_eq!(
            body_armour.kind.key_and_label(Language::Fr),
            ("armor", "Armures de corps")
        );
        assert_eq!(
            body_armour.kind.key_and_label(Language::En),
            ("armor", "Body armor")
        );
    }
}
